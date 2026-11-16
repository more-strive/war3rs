//! 标记位 `0x01`：Storm 自适应 Huffman 解码（Faller-Gallager-Knuth 变体）。
//!
//! 证据锚：docs/evidence/e0237.md 事实①（算法体转录 + 语料验证）
//! 与 docs/evidence/e0182.md 事实②（入口 `FUN_15014980` / 建树 `0x14d20` / 解码核
//! `0x15410` / 插枝 `0x14b60` / 调权 `0x15a30` 的分工定案）。
//!
//! ## 位流形状
//!
//! 首字节 = **数据类型**（LSB-first 读 8 位；`& 0x0f` 索引 [`DISTRIBUTIONS`]，越界即失败），
//! 其后为 LSB-first 的 Huffman 位。读到 `0x100`（EOF）结束；读到 `0x101`（NYT）时紧跟
//! 8 位原字节，并把该字节插入树中。非 sparse（类型 ≠ 0）的**重复**符号不动权重，
//! 只有 NYT 新插入的叶更新（两次：插枝体内一次 + 解码核内一次）；sparse 每次更新。
//!
//! ## 与错版实现的分界（踩过的坑，记在此处防回归）
//!
//! 链表按权重**降序**（表头=最重=根，表尾=最轻）；`_fixup` 把新节点放到「权重 ≥ 自身」
//! 的**最后一个**之后（等权取末位），EOF/NYT 则**无条件**追加到最轻端（EOF 先、NYT 后）。
//! 若按「等权插最前」建树，真档会提前撞出 EOF：war3.mpq 的 `RainOfFireLoop1.wav` 首扇区
//! 只能解出 519 B（应为 2114 B），其余字节被误判成终止。
//!
//! 第二个坑：插枝（[`Tree::insert_new_branch`]）**照抄当前表尾节点的值与权重**，不能假定
//! 尾节点必是 NYT——多次调权后 EOF 叶会落到表尾，此时承接叶的标签就是 `0x100`。写死
//! `0x101` 会让该叶被当成逃逸符：同一文件第 3 扇区解满 2102 B 后本应读 EOF 收尾，却报
//! 「NYT 缺 8 位原字节」（体 `0x14b60`：`mov eax,[ecx+8]; mov [edi+8],eax`）。

mod distributions;

use distributions::DISTRIBUTIONS;

/// 数据类型表张数：类型字节 `& 0x0f` 后须 < 本值，否则建树失败（`0x14d20` 首判）。
pub const DATA_TYPE_COUNT: usize = 9;
/// 终止符（`0x100`）：流到此结束，不产出字节。
pub const SYM_EOF: u16 = 0x100;
/// 逃逸符（`0x101`）：其后跟 8 位原字节。
pub const SYM_NYT: u16 = 0x101;
/// 符号空间上界（`0x102`：256 字节 + EOF + NYT）。
const SYM_COUNT: usize = 0x102;

/// 节点池下标哨兵（无父/无子/未入链）。
const NIL: u32 = u32::MAX;
/// 环形链表的哨兵节点固定占用 0 号槽。
const HEAD: u32 = 0;

/// 树节点：链表（prev/next）+ 树（parent/lo）双链共用一池。
///
/// `lo == NIL` 即叶（`val` 有效）；否则为内节点（`val` 无意义）。
#[derive(Clone, Copy)]
struct Node {
    val: u16,
    weight: u32,
    prev: u32,
    next: u32,
    parent: u32,
    lo: u32,
}

/// LSB-first 位读取器（`FUN_15014980` 的位缓冲装配：首 dword 预取、其后按需补给）。
struct BitReader<'a> {
    buf: &'a [u8],
    acc: u32,
    bits: u32,
    pos: usize,
}

impl<'a> BitReader<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self {
            buf,
            acc: 0,
            bits: 0,
            pos: 0,
        }
    }

    fn bit(&mut self) -> Option<u32> {
        if self.bits == 0 {
            self.acc = *self.buf.get(self.pos)? as u32;
            self.pos += 1;
            self.bits = 8;
        }
        let b = self.acc & 1;
        self.acc >>= 1;
        self.bits -= 1;
        Some(b)
    }

    fn byte(&mut self) -> Option<u8> {
        if self.bits < 8 {
            self.acc |= (*self.buf.get(self.pos)? as u32) << self.bits;
            self.pos += 1;
            self.bits += 8;
        }
        let v = (self.acc & 0xff) as u8;
        self.acc >>= 8;
        self.bits -= 8;
        Some(v)
    }
}

/// 自适应 Huffman 树（`0x14d20` 建树 / `0x15a30` 调权 / `0x14b60` 插枝）。
struct Tree {
    nodes: Vec<Node>,
    /// 符号 → 叶节点下标（`ItemsByByte[0x102]`）。
    by_sym: [u32; SYM_COUNT],
    /// 数据类型 0 走 sparse 更新律（每个符号都调权）。
    sparse: bool,
}

impl Tree {
    /// 按数据类型建树（`0x14d20`）：只插权重非零的字节叶，再在**最轻端**追加
    /// EOF(0x100)/NYT(0x101)（权重各 1），最后从表尾两两合并出内节点。
    fn new(dtype: u8) -> Option<Self> {
        let dtype = (dtype & 0x0f) as usize;
        if dtype >= DATA_TYPE_COUNT {
            return None;
        }
        let mut t = Self {
            // 节点上限 = 哨兵 1 + 叶 ≤258 + 内节点 ≤257 + NYT 插入每次 2（Storm 池 0x203 项）。
            nodes: Vec::with_capacity(2 * SYM_COUNT + 4),
            by_sym: [NIL; SYM_COUNT],
            sparse: dtype == 0,
        };
        t.nodes.push(Node {
            val: 0,
            weight: 0,
            prev: HEAD,
            next: HEAD,
            parent: NIL,
            lo: NIL,
        });
        let mut max_w = 0;
        for &(byte, weight) in DISTRIBUTIONS[dtype] {
            let leaf = t.create(byte as u16, weight as u32, false);
            t.by_sym[byte as usize] = leaf;
            max_w = t.fixup(leaf, max_w);
        }
        t.by_sym[SYM_EOF as usize] = t.create(SYM_EOF, 1, true);
        t.by_sym[SYM_NYT as usize] = t.create(SYM_NYT, 1, true);

        let mut lo = t.tail();
        while lo != HEAD {
            let hi = t.nodes[lo as usize].prev;
            if hi == HEAD {
                break;
            }
            let weight = t.nodes[hi as usize].weight + t.nodes[lo as usize].weight;
            let parent = t.create(0, weight, false);
            t.nodes[lo as usize].parent = parent;
            t.nodes[hi as usize].parent = parent;
            t.nodes[parent as usize].lo = lo;
            max_w = t.fixup(parent, max_w);
            lo = t.nodes[hi as usize].prev;
        }
        Some(t)
    }

    fn tail(&self) -> u32 {
        self.nodes[HEAD as usize].prev
    }

    fn create(&mut self, val: u16, weight: u32, at_tail: bool) -> u32 {
        let idx = self.nodes.len() as u32;
        self.nodes.push(Node {
            val,
            weight,
            prev: NIL,
            next: NIL,
            parent: NIL,
            lo: NIL,
        });
        let anchor = if at_tail {
            self.nodes[HEAD as usize].prev
        } else {
            HEAD
        };
        self.link_after(anchor, idx);
        idx
    }

    /// 把 `b` 挂到 `a` 之后（`LinkTwoItems`）。
    fn link_after(&mut self, a: u32, b: u32) {
        let an = self.nodes[a as usize].next;
        self.nodes[b as usize].next = an;
        self.nodes[b as usize].prev = a;
        self.nodes[an as usize].prev = b;
        self.nodes[a as usize].next = b;
    }

    fn unlink(&mut self, i: u32) {
        if self.nodes[i as usize].next == NIL {
            return;
        }
        let (p, n) = (self.nodes[i as usize].prev, self.nodes[i as usize].next);
        self.nodes[p as usize].next = n;
        self.nodes[n as usize].prev = p;
        self.nodes[i as usize].prev = NIL;
        self.nodes[i as usize].next = NIL;
    }

    /// 从 `it` 起向表头找第一个权重 ≥ `weight` 的节点（`FindHigherOrEqualItem`）。
    fn find_ge(&self, mut it: u32, weight: u32) -> u32 {
        while it != HEAD {
            if self.nodes[it as usize].weight >= weight {
                return it;
            }
            it = self.nodes[it as usize].prev;
        }
        HEAD
    }

    /// 按权重归位（`FixupItemPosByWeight`）：放到「权重 ≥ 自身」的**最后一个**之后。
    ///
    /// 等权取末位（不是首位）——这是真档可解的关键，见模块头注。
    fn fixup(&mut self, it: u32, max_w: u32) -> u32 {
        let w = self.nodes[it as usize].weight;
        if w < max_w {
            let tail = self.nodes[HEAD as usize].prev;
            let hi = self.find_ge(tail, w);
            self.unlink(it);
            self.link_after(hi, it);
            max_w
        } else {
            w
        }
    }

    /// 权重递增并重平衡（`0x15a30`）：自叶上溯，逐级 +1、按权重归位、
    /// 与「同权重区间的下一个」对调父子关系。
    fn inc_weights(&mut self, start: u32) {
        let mut it = start;
        while it != NIL {
            self.nodes[it as usize].weight += 1;
            let w = self.nodes[it as usize].weight;
            let hi = self.find_ge(self.nodes[it as usize].prev, w);
            let chi = self.nodes[hi as usize].next;
            if chi != it {
                self.unlink(chi);
                self.link_after(it, chi);
                self.unlink(it);
                self.link_after(hi, it);
                // 与体一致：先取快照再改（兄弟节点对调时两个分支会互相影响，
                // 快照与重读的差别正是 E-0237 事实① 踩过的坑之一）。
                let chi_parent = self.nodes[chi as usize].parent;
                let lo_of_chi_parent = self.nodes[chi_parent as usize].lo;
                let par = self.nodes[it as usize].parent;
                if par != NIL && self.nodes[par as usize].lo == it {
                    self.nodes[par as usize].lo = chi;
                }
                if chi_parent != NIL && lo_of_chi_parent == chi {
                    self.nodes[chi_parent as usize].lo = it;
                }
                let p2 = self.nodes[it as usize].parent;
                self.nodes[it as usize].parent = self.nodes[chi as usize].parent;
                self.nodes[chi as usize].parent = p2;
            }
            it = self.nodes[it as usize].parent;
        }
    }

    /// NYT 逃逸插枝（`0x14b60`）：旧尾节点转内节点，挂「承接尾节点值的叶」与
    /// 「新字节叶（权重 0）」，两者置于最轻端相邻位置。
    ///
    /// **本体照抄尾节点的 `value`/`weight`**（`0x14c2f..: mov eax,[ecx+8]; mov [edi+8],eax`），
    /// 不假定尾节点必是 NYT：多次调权后 EOF(0x100) 叶完全可能落到表尾，此时新插的
    /// 「承接叶」标签就是 0x100。写死 `SYM_NYT` 会让该叶在解码时被当成逃逸符，
    /// 真档 `RainOfFireLoop1.wav` 第 3 扇区解满 2102 B 后本该收尾，却报「NYT 缺原字节」。
    /// 体同时把 `ItemsByByte[尾节点值]` 改指新节点（`0x14c41`），此处一并照抄。
    fn insert_new_branch(&mut self, new_byte: u8) {
        let last = self.nodes[HEAD as usize].prev;
        let v1 = self.nodes[last as usize].val;
        let w1 = self.nodes[last as usize].weight;
        let chi = self.create(v1, w1, true);
        self.nodes[chi as usize].parent = last;
        self.by_sym[v1 as usize] = chi;
        let clo = self.create(new_byte as u16, 0, true);
        self.nodes[clo as usize].parent = last;
        self.nodes[last as usize].lo = clo;
        self.by_sym[new_byte as usize] = clo;
        self.inc_weights(clo);
    }

    /// 解一个符号（`0x15290` 树下降；7 位 quick-link 只是加速，语义等价，此处不复刻）。
    fn decode_symbol(&self, r: &mut BitReader<'_>) -> Option<u16> {
        let mut it = self.nodes[HEAD as usize].next;
        if it == HEAD {
            return None;
        }
        while self.nodes[it as usize].lo != NIL {
            let bit = r.bit()?;
            let lo = self.nodes[it as usize].lo;
            it = if bit == 1 {
                self.nodes[lo as usize].prev
            } else {
                lo
            };
        }
        Some(self.nodes[it as usize].val)
    }
}

/// 解压一段 `0x01` 载荷（标记字节之后的字节），最多产出 `limit` 字节。
///
/// 返回长度 ≤ `limit`：满则提前收（`Decompress` 的 `cbOutLength` 语义），
/// 遇到 EOF 也收。流被截断（位读尽）返回错误而不是静默截短。
pub fn decompress(payload: &[u8], limit: usize) -> Result<Vec<u8>, String> {
    let mut r = BitReader::new(payload);
    let dtype = r
        .byte()
        .ok_or_else(|| "Huffman 载荷为空：读不出数据类型字节".to_string())?;
    let mut tree = Tree::new(dtype)
        .ok_or_else(|| format!("Huffman 数据类型 {dtype:#x} 超出 {DATA_TYPE_COUNT} 张表"))?;
    let mut out = Vec::with_capacity(limit.min(1 << 16));
    while out.len() < limit {
        let sym = tree
            .decode_symbol(&mut r)
            .ok_or_else(|| "Huffman 位流截断（未到 EOF 即读尽）".to_string())?;
        if sym == SYM_EOF {
            break;
        }
        if sym == SYM_NYT {
            let byte = r
                .byte()
                .ok_or_else(|| "Huffman NYT 逃逸缺 8 位原字节".to_string())?;
            tree.insert_new_branch(byte);
            if !tree.sparse {
                let leaf = tree.by_sym[byte as usize];
                tree.inc_weights(leaf);
            }
            out.push(byte);
            if tree.sparse {
                let leaf = tree.by_sym[byte as usize];
                tree.inc_weights(leaf);
            }
            continue;
        }
        if sym as usize >= 0x100 {
            return Err(format!("Huffman 解出域外符号 {sym:#x}"));
        }
        out.push(sym as u8);
        if tree.sparse {
            let leaf = tree.by_sym[sym as usize];
            tree.inc_weights(leaf);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distribution_shape_matches_storm_dll() {
        // 非零项数逐表钉死（E-0237 事实①：0x150421b8 起步长 0x102 的 dump）。
        let want = [2usize, 256, 98, 256, 16, 64, 18, 34, 66];
        for (i, w) in want.iter().enumerate() {
            assert_eq!(DISTRIBUTIONS[i].len(), *w, "第 {i} 张表非零项数");
        }
        // 0 号稀疏表 = {0x00:10, 0xff:2}（StormLib DataDistribution_Sparse 同形）。
        assert_eq!(DISTRIBUTIONS[0], &[(0x00, 10), (0xff, 2)]);
        // 4 号 ADPCM_4 表 = 0x00..=0x0f 十六项（4-bit 半字节先验）。
        assert_eq!(DISTRIBUTIONS[4].len(), 16);
        assert_eq!(DISTRIBUTIONS[4][15].0, 0x0f);
        // 各表字节升序、权重非零。
        for t in DISTRIBUTIONS {
            let mut last = None;
            for &(b, w) in t {
                assert!(w != 0, "表内零权重项 {b:#x}");
                if let Some(l) = last {
                    assert!(b > l, "表未按字节升序");
                }
                last = Some(b);
            }
        }
    }

    #[test]
    fn tree_leaf_count_and_root_weight() {
        // 建树后：叶 = 非零项 + EOF + NYT；根权重 = 全部权重和（合并守恒）。
        for (dtype, table) in DISTRIBUTIONS.iter().enumerate() {
            let t = Tree::new(dtype as u8).expect("建树");
            // 0 号槽是链表哨兵（`lo == NIL` 但不是叶），计数时排除。
            let leaves = t
                .nodes
                .iter()
                .enumerate()
                .filter(|(i, n)| *i as u32 != HEAD && n.lo == NIL)
                .count();
            assert_eq!(leaves, table.len() + 2, "类型 {dtype} 叶数");
            let sum: u32 = table.iter().map(|&(_, w)| w as u32).sum::<u32>() + 2;
            // 根 = 表头后第一个节点。
            let root = t.nodes[HEAD as usize].next;
            assert_eq!(t.nodes[root as usize].weight, sum, "类型 {dtype} 根权重");
            // 根必须是内节点（除极小的表外，两两合并后必然合并成单根）。
            assert_ne!(t.nodes[root as usize].lo, NIL, "类型 {dtype} 根为叶");
        }
    }

    /// 插枝照抄**尾节点的值**（`0x14b60` 体：`0x14c2f mov eax,[ecx+8]; mov [edi+8],eax`）。
    ///
    /// 真档会走到「尾节点不是 NYT 而是 EOF」的状态：多次调权后 EOF(0x100) 叶落到表尾，
    /// 此时插枝产生的新叶标签是 0x100 而非 0x101。写死 NYT 会让它在解码时被当成逃逸符
    /// ——`RainOfFireLoop1.wav` 第 3 扇区解满 2102 B 后必须读到 EOF 收尾，否则误报
    /// 「NYT 缺 8 位原字节」。此处人工把尾节点改成 EOF 叶来钉这个性质。
    #[test]
    fn insert_new_branch_copies_tail_value() {
        let mut t = Tree::new(0).expect("建树");
        let tail = t.nodes[HEAD as usize].prev;
        t.nodes[tail as usize].val = SYM_EOF; // 体在真档上自然产生的形态
        t.by_sym[SYM_EOF as usize] = tail;
        let old_weight = t.nodes[tail as usize].weight;

        t.insert_new_branch(0x42);

        let chi = t.by_sym[SYM_EOF as usize];
        assert_ne!(chi, tail, "by_sym[尾节点值] 须改指新节点（体 0x14c41）");
        assert_eq!(
            t.nodes[chi as usize].val, SYM_EOF,
            "承接叶的标签 = 尾节点的值"
        );
        assert_eq!(
            t.nodes[chi as usize].weight, old_weight,
            "承接叶原样照抄旧尾权重"
        );
        assert_eq!(t.nodes[chi as usize].parent, tail, "承接叶之父 = 旧尾节点");
        let clo = t.by_sym[0x42];
        assert_eq!(t.nodes[clo as usize].val, 0x42);
        assert_eq!(t.nodes[tail as usize].lo, clo, "旧尾节点的 lo 指向新字节叶");
        assert_ne!(t.nodes[tail as usize].lo, NIL, "旧尾节点已转内节点");
    }

    #[test]
    fn rejects_out_of_range_data_type() {
        assert!(decompress(&[0x09], 16).is_err(), "类型 9 越界应报错");
        assert!(decompress(&[0x0f], 16).is_err(), "类型 15 越界应报错");
        assert!(decompress(&[], 16).is_err(), "空载荷应报错");
    }

    #[test]
    fn empty_payload_and_truncation_are_errors() {
        // 类型合法但位流立刻读完：必须报截断，不得静默返回空。
        let err = decompress(&[0x01], 64).unwrap_err();
        assert!(err.contains("截断"), "got {err}");
    }
}
