//! 英雄称谓全链（E-0308 增补一／契约 H7）：native 六门 → 串返回体
//! `HeroProperName_Format@0x6f50b550` → 读取体 `HeroProperName_Read@0x6f325590`
//! → 索引分配器 `HeroProperName_Allocator@0x6f26c800`。
//!
//! 证据锚（`docs/evidence/e0308.md` 增补一 事实一–事实四）：
//! - 串返回体：`p = Read(typeId, idx)`；`Storm!#501 SStrCopy(dst, p ?: "The Unknown
//!   Hero", size)`；`suffix = [heroData+0xea]`，`suffix > 1` 时
//!   `0x6f31f1f0(suffix)` 生成序数文本 → `SStrCat(buf, " ")` → `SStrCat(buf, num)`。
//! - Storm 串原语真字节：`#501` 至多拷 `size−1` 字符并补 NUL（`size 4 → 'Ali'`、
//!   `size 1 → ''`、`size 0x7fffffff` 无界）；`#503` 先在 `dst[size−1]` 置 NUL 再接
//!   源串（`size==0x7fffffff` 不置）：`'Bob '+'II'` 在 `size 5 → 'Bob '`、
//!   `size 6 → 'Bob I'`、`size 7/8 → 'Bob II'`。
//! - 序数文本：`2..99` 为罗马数字（II/III/IV/IX/XIV/XL/XLIV/XCIX），`100..65535`
//!   为十进制，`0/1` 不追加；`0x10000` 截断为 0。
//! - 读取体：`[node+0xf4]==0` → 字面串 `"Default string"`；否则 `idx %= [node+0xf4]`
//!   （无符号除，**回绕**）→ `[[node+0xf8]+idx*4]`。
//! - 分配器：`n≤1` → 返 0 且**不抽随机数**；`min`＝该类型全部计数最小值；
//!   `r=(RNG_Next×n)>>32`，`count[r] > min` 则 `r=(r+1)%n` 顺延；`count[r]++`；
//!   返 `count[r]<<16 | r`（高 16＝后缀，低 16＝名下标）。
//!
//! 边界：native 栈缓冲 `0x400` 字节；`0x6f31f1f0` 内部对 CRT 的依赖（`_itoa`/
//! `isdigit`）未转录（`U-H7`）——本模块按证据向量实现十进制/罗马数字两条分支。
//! 名数取用体 `0x6f6743e0` 未逐（`U-H7`）——名数由 Profile 名表长度给定。

use crate::world_runtime::hero::profile::ProfileCache;

/// native 栈缓冲字节数（`GetHeroProperName@0x6f1e28d0` 的 `0x400`）。
pub const HERO_PROPER_NAME_BUF: usize = 0x400;

/// 读取体在无名表时返回的字面串（`0x6f9882dc`）。
pub const PROPER_NAME_DEFAULT: &str = "Default string";
/// 串返回体在 `Read` 返空指针时的回退字面串（`0x6f9e868c`；全部向量未触发）。
pub const PROPER_NAME_UNKNOWN: &str = "The Unknown Hero";

/// `Storm!#501 SStrCopy(dst, src, size)` 的缓冲语义：至多拷 `size−1` 字节。
///
/// `size==0` → 空；`size==0x7fffffff` → 无界（全拷）。
pub fn storm_str_copy(src: &str, size: usize) -> Vec<u8> {
    if size == 0 {
        return Vec::new();
    }
    let src = src.as_bytes();
    if size == u32::MAX as usize {
        return src.to_vec();
    }
    let cap = size - 1;
    src[..src.len().min(cap)].to_vec()
}

/// `Storm!#503 SStrCat(dst, src, size)`：先把 `dst` 截到 `size−1`（等价
/// `dst[size−1]=NUL`，其后的字节被丢弃），再追加 `src` 直到缓冲满。
pub fn storm_str_cat(dst: &mut Vec<u8>, src: &str, size: usize) {
    if size == u32::MAX as usize {
        dst.extend_from_slice(src.as_bytes());
        return;
    }
    if size == 0 {
        return;
    }
    let cap = size - 1;
    dst.truncate(cap);
    let room = cap - dst.len();
    let src = src.as_bytes();
    dst.extend_from_slice(&src[..src.len().min(room)]);
}

/// `HeroProperName_Read@0x6f325590`：名表空 → `"Default string"`；否则
/// `names[idx % count]`（无符号回绕）。
pub fn read_proper_name(names: &[String], idx: u16) -> &str {
    if names.is_empty() {
        return PROPER_NAME_DEFAULT;
    }
    let i = (idx as usize) % names.len();
    names[i].as_str()
}

/// `0x6f31f1f0(suffix)` 序数文本：`2..=99` 罗马数字、`100..=65535` 十进制、
/// `0/1` 空串（`0x10000` 已由 `u16` 截断为 0）。
pub fn ordinal_text(suffix: u16) -> String {
    match suffix {
        0 | 1 => String::new(),
        2..=99 => roman(suffix as u32),
        _ => suffix.to_string(),
    }
}

/// 1..=99 的罗马数字（减式记法）。
fn roman(mut n: u32) -> String {
    const TABLE: [(u32, &str); 8] = [
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut out = String::new();
    for (value, symbol) in TABLE {
        while n >= value {
            out.push_str(symbol);
            n -= value;
        }
    }
    out
}

/// `HeroProperName_Format@0x6f50b550(ecx=heroData; [buf, size])` 的产品面。
///
/// `names == None` 表示读取体返回空指针（引擎回退 `"The Unknown Hero"`）；
/// `Some(&[])`（类型已装载但无名表）走读取体 → `"Default string"`。
/// 返回缓冲内容（不含 NUL；调用方按首个 NUL 截断即得串）。
pub fn format_proper_name(names: Option<&[String]>, idx: u16, suffix: u16, size: usize) -> Vec<u8> {
    let base = match names {
        None => PROPER_NAME_UNKNOWN,
        Some(list) => read_proper_name(list, idx),
    };
    let mut buf = storm_str_copy(base, size);
    if suffix > 1 {
        let num = ordinal_text(suffix);
        storm_str_cat(&mut buf, " ", size);
        storm_str_cat(&mut buf, &num, size);
    }
    buf
}

/// 缓冲内容 → 串（引擎按首个 NUL 截断；非 UTF-8 字节按替换字符投影）。
pub fn buf_to_string(buf: &[u8]) -> String {
    let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    String::from_utf8_lossy(&buf[..end]).into_owned()
}

/// `GetHeroProperName@0x6f1e28d0` 的六道门输入（门序见 E-0308 增补一 事实一）。
///
/// ⑤ 种族字节（`byte[u+0x33]`）在产品面 `UnitRecord` 无对应字段（`tick_exec.rs`
/// 零触碰约束下不可加），故以 `Option<u8>` 表达：`None`＝该门未建模（视为通过并
/// 由宿主后续注入真值），`Some(b)` 按 `b'A'..=b'Z'` 判定。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProperNameGates {
    /// ① `HandleToAgent(unit)` 非空。
    pub unit_resolved: bool,
    /// ② `rec = 0x6f037350([u+0xc], [u+0x10])` 非空。
    pub record_present: bool,
    /// ③ `[rec+0xc] == 'lgal'`。
    pub record_tag_lgal: bool,
    /// ④ `[rec+0x20] == 0`。
    pub record_20_zero: bool,
    /// ⑤ `byte[u+0x33]`（`'@'`／`'['`／`'a'` 拒，`'Z'` 过）。
    pub race_byte: Option<u8>,
    /// ⑥ `[u+0x5c]`（幻象位 bit31 须为 0；仅 bit31 不影响其它位）。
    pub flags_5c: u32,
}

/// 幻象位（门 ⑥）。
pub const GATE_ILLUSION_BIT: u32 = 0x4000_0000;

/// 门综合判定（任一不过 → native 返 0）。
pub fn proper_name_gates_pass(g: &ProperNameGates) -> bool {
    if !g.unit_resolved || !g.record_present || !g.record_tag_lgal || !g.record_20_zero {
        return false;
    }
    if let Some(b) = g.race_byte {
        if b.wrapping_sub(b'A') > 0x19 {
            return false;
        }
    }
    g.flags_5c & GATE_ILLUSION_BIT == 0
}

/// 分配器返回值打包：高 16＝后缀（递增后的使用次数）、低 16＝名下标。
#[inline]
pub fn pack_name_fields(packed: u32) -> (u16, u16) {
    ((packed & 0xffff) as u16, (packed >> 16) as u16)
}

/// `HeroProperName_Allocator@0x6f26c800`：最少使用优先＋随机起点＋冲突顺延。
///
/// `counts` 为该 `type_id` 的 `u16[n]` 计数数组（长度须 `>= n`）；`rand` 为一次
/// `RNG_Next` 取值（`n<=1` 时不消费）。返回打包值（见 [`pack_name_fields`]）。
pub fn allocate_name(counts: &mut [u16], n: usize, rand: u32) -> u32 {
    if n <= 1 || counts.len() < n {
        return 0;
    }
    let min = counts[..n].iter().copied().min().unwrap_or(0);
    let mut r = (((rand as u64) * (n as u64)) >> 32) as usize;
    // 顺延直到命中最小计数（min 定义保证至少一个槽等值，环回必终止）。
    let mut guard = 0usize;
    while counts[r] > min && guard < n {
        r = (r + 1) % n;
        guard += 1;
    }
    counts[r] = counts[r].saturating_add(1);
    ((counts[r] as u32) << 16) | (r as u32)
}

/// 分配器产品面：按 `type_id` 取名表与计数（同一 typeId 复用同节点，计数彼此独立）。
///
/// 返回 `(idx, suffix)`；`counts` 缺省（未装载行）时按名表长度补零数组。
pub fn allocate_for_type(cache: &mut ProfileCache, type_id: u32, rand: u32) -> Option<(u16, u16)> {
    let n = cache.proper_names(type_id).len();
    if n == 0 {
        return None;
    }
    // 未装载/短计数表：按名数补零（引擎新建记录时 `0x6f0f1b80` 建 `n` 项清零）。
    if cache
        .name_counts
        .get(&type_id)
        .map_or(true, |c| c.len() < n)
    {
        cache.name_counts.insert(type_id, vec![0u16; n]);
    }
    let counts = cache.name_counts.get_mut(&type_id)?;
    Some(pack_name_fields(allocate_name(counts, n, rand)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn storm_copy_and_cat_sizes() {
        // #501：size 4 → 'Ali'、size 1 → ''、无界全拷、size 0 空。
        assert_eq!(storm_str_copy("Alice", 4), b"Ali".to_vec());
        assert_eq!(storm_str_copy("Alice", 1), Vec::<u8>::new());
        assert_eq!(storm_str_copy("Alice", 0), Vec::<u8>::new());
        assert_eq!(
            storm_str_copy("Alice", u32::MAX as usize),
            b"Alice".to_vec()
        );
        assert_eq!(storm_str_copy("Alice", 6), b"Alice".to_vec());
        // #503：'Bob ' + 'II' 逐 size。
        for (size, want) in [(5usize, "Bob "), (6, "Bob I"), (7, "Bob II"), (8, "Bob II")] {
            let mut buf = storm_str_copy("Bob ", size);
            storm_str_cat(&mut buf, "II", size);
            assert_eq!(String::from_utf8(buf).unwrap(), want, "size={size}");
        }
    }

    #[test]
    fn read_wraps_and_empty_is_default_string() {
        assert_eq!(read_proper_name(&[], 0), PROPER_NAME_DEFAULT);
        let n = names(&["Alice", "Bob", "Carl"]);
        assert_eq!(read_proper_name(&n, 0), "Alice");
        assert_eq!(read_proper_name(&n, 2), "Carl");
        assert_eq!(read_proper_name(&n, 3), "Alice", "3%3=0");
        assert_eq!(read_proper_name(&n, 7), "Bob", "7%3=1");
        assert_eq!(read_proper_name(&n, 0xffff), "Alice", "0xffff%3=0");
    }

    #[test]
    fn roman_and_decimal_ordinals() {
        let cases = [
            (0u16, ""),
            (1, ""),
            (2, "II"),
            (3, "III"),
            (4, "IV"),
            (9, "IX"),
            (14, "XIV"),
            (40, "XL"),
            (44, "XLIV"),
            (49, "XLIX"),
            (90, "XC"),
            (99, "XCIX"),
            (100, "100"),
            (65535, "65535"),
        ];
        for (n, want) in cases {
            assert_eq!(ordinal_text(n), want, "suffix={n}");
        }
    }

    #[test]
    fn format_vectors_from_evidence() {
        let n = names(&["Alice", "Bob", "Carl"]);
        assert_eq!(
            buf_to_string(&format_proper_name(Some(&n), 0, 0, 0x400)),
            "Alice"
        );
        assert_eq!(
            buf_to_string(&format_proper_name(Some(&n), 1, 2, 0x400)),
            "Bob II"
        );
        assert_eq!(
            buf_to_string(&format_proper_name(Some(&n), 2, 0, 0x400)),
            "Carl"
        );
        assert_eq!(
            buf_to_string(&format_proper_name(Some(&n), 0, 1, 0x400)),
            "Alice",
            "suffix 0/1 不追加"
        );
        assert_eq!(
            buf_to_string(&format_proper_name(Some(&[]), 0, 0, 0x400)),
            PROPER_NAME_DEFAULT
        );
        assert_eq!(
            buf_to_string(&format_proper_name(Some(&[]), 0, 5, 0x400)),
            "Default string V",
            "无名表 + 后缀"
        );
        assert_eq!(
            buf_to_string(&format_proper_name(None, 0, 0, 0x400)),
            PROPER_NAME_UNKNOWN
        );
        // idx 回绕（名表三名，idx 5 → 第 2 名）。
        assert_eq!(
            buf_to_string(&format_proper_name(Some(&n), 5, 0, 0x400)),
            "Carl"
        );
        // 缓冲截断：size 7 下 'Alice'+suffix 99 → 'Alice '（名占满、后缀被截）。
        assert_eq!(
            buf_to_string(&format_proper_name(Some(&n), 0, 99, 7)),
            "Alice "
        );
    }

    #[test]
    fn allocator_least_used_random_start_then_forward() {
        // 两名表 A15 向量：rand 0 → Alice、rand 0 → Bob、rand 0xffffffff → Bob II、
        // rand 0 → Alice II、rand 0x55555555 → Alice III。
        let mut counts = [0u16; 2];
        let a = pack_name_fields(allocate_name(&mut counts, 2, 0));
        assert_eq!(a, (0, 1), "rand 0 → 名 0、后缀 1");
        let b = pack_name_fields(allocate_name(&mut counts, 2, 0));
        assert_eq!(b, (1, 1), "count[0]=1>min=0 → 顺延到名 1");
        let c = pack_name_fields(allocate_name(&mut counts, 2, u32::MAX));
        assert_eq!(c, (1, 2), "rand 0xffffffff → 名 1 起点、count 1→2");
        let d = pack_name_fields(allocate_name(&mut counts, 2, 0));
        assert_eq!(d, (0, 2), "名 0 后缀 2");
        let e = pack_name_fields(allocate_name(&mut counts, 2, 0x5555_5555));
        assert_eq!(e, (0, 3), "rand 0x55555555 → 名 0、后缀 3");
        assert_eq!(counts, [3, 2]);
    }

    #[test]
    fn allocator_single_name_takes_no_draw() {
        // n<=1 → 0 且不抽随机数（rand 取任何值同结果）。
        let mut counts = [0u16; 1];
        for rand in [0u32, 0x1234_5678, u32::MAX] {
            assert_eq!(allocate_name(&mut counts, 1, rand), 0);
        }
        assert_eq!(counts, [0], "计数不动");
    }

    #[test]
    fn allocate_for_type_uses_profile_names() {
        use crate::world_runtime::hero::profile::{ProfileCache, UnitProfile};
        let mut cache = ProfileCache::new();
        assert_eq!(
            allocate_for_type(&mut cache, 0x4861_6d67, 0),
            None,
            "无名表"
        );
        let mut p = UnitProfile::new(0x4861_6d67);
        p.set_list("Propernames", names(&["Alice", "Bob"]));
        cache.install(p);
        assert_eq!(allocate_for_type(&mut cache, 0x4861_6d67, 0), Some((0, 1)));
        assert_eq!(allocate_for_type(&mut cache, 0x4861_6d67, 0), Some((1, 1)));
        assert_eq!(
            cache.name_counts_mut(0x4861_6d67).map(|c| c.clone()),
            Some(vec![1, 1])
        );
    }
}
