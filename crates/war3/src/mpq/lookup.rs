//! Storm 查档/查文件核心（0x1f850 / 0x20940 / 0x1f030 / 0x1f2f0 产品化）。
//!
//! 证据锚：docs/EVIDENCE.md E-0048（已验证；摘要
//! `evidence/summaries/e0048-storm-path-match.txt`，断言 93/93）+ E-0006
//! （`CryptTable`/`hash_string` 已实现并真档验证，逐项吻合 FUN_1501fa60）。
//!
//! 只实现读侧已闭合契约：
//! - FUN_15020940 hash 探查环：严格命中（name1+name2+locale word+platform
//!   byte 全等）立即返回；宽限链（entry locale==0 或 ==locale，且 entry
//!   platform==0 或 ==platform）记候选、后者覆盖前者；free=0xFFFFFFFF 空槽
//!   退出；deleted=0xFFFFFFFE 继续探查不参与匹配；环满回起点返回候选或哨兵
//!   （哨兵 0xFFFFFFFF）。摘要中 `cmp/or …,0xff` 字面均为 83 imm8 符号扩展
//!   （=0xFFFFFFFF），按既有解码坑口径解读。
//! - 0x1f850 读侧编排（逐节点）：+0x258 有符号>0 整节点跳过 → +0x154 前缀
//!   `#501` 三连拼（上限 0x104）→ 本地盘门（flags&3 且 volume 空或
//!   [volume+0x114]==0）→ 0x1f030 本地盘检查（命中 ret 2）→ 0x20940 探查 →
//!   block 门（bit31 跳检；flags bit2 且 blockflags&0x1FF00 非零 →
//!   SetLastError(0x3ee) ret 0）→ 命中 ret 1；链尽 SetLastError(2) ret 0。
//!   出参入口前置零（miss 时不写）。
//! - 0x1f030/0x1f2f0 本地盘：flags&2 basename 路先于 flags&1；flags&1 绝对形
//!   （首字节 `'\\'` 或含 `":\\"` / `"\\\\"`）原样检查（不走 _fullpath），否则
//!   gamedir+整名后 _fullpath 规范化；GetFileAttributesA 归一化
//!   shr4/not/and1 ≡ 存在且非目录。
//!
//! 不实现（证据未闭合）：268 三分支后续体（0x22df0.. 嵌套挂载段，属 268
//! 收口刀）；+0x150/+0x154/+0x114/+0x258 写方业务语义（E-0048 未决①-④）——
//! 本模块 [`Node`]/[`Volume`] 字段由装配层显式给值，不猜运行期对象；Storm
//! 内存 block 表 0x2C 步进内部布局（本仓沿用盘上 16B 条目，前 16B 字段
//! 同源）；[0x1504c44c]/[0x1504c2f0]/[0x1504c2f2] 运行期全局（查询 locale/
//! platform/缺省 flags 由调用方显式传入）。
//!
//! 平台注记：Windows 专用 API 以 std 等价物替代——GetFileAttributesA 归一化
//! ≡ `std::fs::metadata(..).map(|m| !m.is_dir())`；_fullpath 绝对化 ≡
//! `std::path::absolute`（「.」/「..」词法折叠未复刻：含相对段输入的出参串
//! 可能与 _fullpath 不同，命中/未命中判定不受影响；如实留档）；名称串按
//! ANSI（A 系列）口径以 UTF-8 lossy 转换，非 ASCII 语料行为未证。

use super::crypt::CryptTable;
use super::{Archive, HashEntry, HASH_ENTRY_DELETED, HASH_ENTRY_FREE};

/// 查询 locale/platform 键（0x20940 栈参 +8 word / +0xc byte；Storm 运行期
/// 取 [0x1504c2f0]/[0x1504c2f2] 缺省，成品由调用方显式传入）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocaleKey {
    pub locale: u16,
    pub platform: u8,
}

impl LocaleKey {
    /// 全零键（基准档缺省形态）。
    pub const NEUTRAL: Self = Self {
        locale: 0,
        platform: 0,
    };

    /// hash 条目 +8 dword 拆解：低 16 位 locale、+0xa 平台字节（FUN_15020940
    /// 以 word/byte 分取，E-0006/E-0048）。
    pub fn from_entry_word(word: u32) -> Self {
        Self {
            locale: (word & 0xffff) as u16,
            platform: ((word >> 16) & 0xff) as u8,
        }
    }

    /// 严格命中谓词：locale word 与 platform byte 全等（0209c5..0209d1）。
    fn entry_matches_strict(self, word: u32) -> bool {
        let e = Self::from_entry_word(word);
        e.locale == self.locale && e.platform == self.platform
    }

    /// 宽限链谓词：entry locale==0 或 ==查询 locale，且 entry platform==0 或
    /// ==查询 platform（手解循环体 0209d3..0209e8：locale==0 短路跳过
    /// ==locale 比较，platform==0 短路跳过 ==platform 比较）。
    fn entry_matches_grace(self, word: u32) -> bool {
        let e = Self::from_entry_word(word);
        (e.locale == 0 || e.locale == self.locale)
            && (e.platform == 0 || e.platform == self.platform)
    }
}

/// 0x20940 探查结果分类：`Exact`=严格命中立即返回（020a0e）；`Grace`=环满/
/// 遇空槽退出时携带的宽限候选（020a03 返回 edi）；`None`=哨兵 0xFFFFFFFF
/// （无候选）。调用方 0x1f850 对 Exact/Grace 同样走 ret1 命中路径。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbeHit {
    Exact(usize),
    Grace(usize),
}

impl ProbeHit {
    /// 探查环槽位。
    pub fn slot(self) -> usize {
        match self {
            ProbeHit::Exact(s) | ProbeHit::Grace(s) => s,
        }
    }
}

/// FUN_15020940 转录：hash 探查环。
///
/// - `entries.len()` 须为 2 的幂（容量=[hdr+0x18] dec 得掩码）；0 或非 2 的幂
///   为表损坏形态，显式 miss 不猜。
/// - h0/h1/h2 = HashString(name, 0/1/2)：type0=探查索引（&容量-1）、type1=对
///   entry+0、type2=对 entry+4（E-0048 批 G）。折叠仅 toupper，无分隔符折叠
///   （批 H 负证据）。
pub fn probe_hashes(
    entries: &[HashEntry],
    h0: u32,
    h1: u32,
    h2: u32,
    key: LocaleKey,
) -> Option<ProbeHit> {
    let cap = entries.len();
    if cap == 0 || !cap.is_power_of_two() {
        return None;
    }
    let mask = (cap - 1) as usize;
    let start = (h0 as usize) & mask;
    // edi：宽限候选；哨兵语义=0xFFFFFFFF（无候选），以 None 表示。
    let mut candidate: Option<ProbeHit> = None;
    let mut idx = start;
    loop {
        let e = entries[idx];
        if e.block_index == HASH_ENTRY_FREE {
            return candidate;
        }
        // 名字双 hash 命中且非删除槽才进入严格/宽限判定（0209b3..0209c3：
        // 名字不匹配或删除槽均直接推进，删除槽不参与匹配）。
        if e.name1 == h1 && e.name2 == h2 && e.block_index != HASH_ENTRY_DELETED {
            if key.entry_matches_strict(e.locale_platform) {
                return Some(ProbeHit::Exact(idx));
            }
            if key.entry_matches_grace(e.locale_platform) {
                candidate = Some(ProbeHit::Grace(idx)); // 后者覆盖前者（0209e8）
            }
        }
        idx = (idx + 1) & mask;
        if idx == start {
            return candidate; // 环满（0209f4 → 020a03）
        }
    }
}

/// 便捷封装：按名三路 HashString 后探查。
pub fn probe(
    crypt: &CryptTable,
    entries: &[HashEntry],
    name: &[u8],
    key: LocaleKey,
) -> Option<ProbeHit> {
    probe_hashes(
        entries,
        crypt.hash_string(name, 0),
        crypt.hash_string(name, 1),
        crypt.hash_string(name, 2),
        key,
    )
}

/// 查询 flags bit2（0x1f850 flags 实参；268 调用点透传 a3）：置位时 block
/// 门拒收压缩族条目（0x1FF00）。
pub const QUERY_FLAG_STREAM: u32 = 0x4;
/// 本地盘检查位 bit0（0x1f030）：相对形——绝对形原样否则 gamedir+整名。
pub const LOCAL_CHECK_RELATIVE: u32 = 0x1;
/// 本地盘检查位 bit1（0x1f030）：basename 形——gamedir+strrchr `'\\'` 之后。
pub const LOCAL_CHECK_BASENAME: u32 = 0x2;

/// SetLastError 值（数值照录 E-0048；Windows 常量名未在证据内出现，不冒名）。
pub const LAST_ERROR_FILE_NOT_FOUND: u32 = 2;
/// block 门拒收（0x1f9fb 路 test byte[ebp+8],4 / test ecx,0x1ff00 / jne）。
pub const LAST_ERROR_BLOCK_REJECTED: u32 = 0x3ee;

/// ret1 block 门：blockflags bit31 置位跳过全部检查；否则 flags bit2 置位且
/// blockflags&0x1FF00 非零 → 拒收（真档锚：block_table[0].flags=0x30200 拒收、
/// FrameDef.toc 0x8000_0200 因 bit31 跳过，E-0006 登记）。
pub fn block_access_rejected(query_flags: u32, block_flags: u32) -> bool {
    if block_flags & 0x8000_0000 != 0 {
        return false;
    }
    (query_flags & QUERY_FLAG_STREAM != 0) && (block_flags & 0x0001_ff00 != 0)
}

/// 截 C 串（HashString/SStrCopy 均按 NUL 终止读）。
fn cstr(name: &[u8]) -> &[u8] {
    match name.iter().position(|&b| b == 0) {
        Some(p) => &name[..p],
        None => name,
    }
}

/// GetFileAttributesA 归一化 shr4/not/and1 ≡ 存在且非目录（属性 0x10=目录
/// → 0；INVALID 全 1 → 0）。
fn attr_hit(path: &str) -> bool {
    std::fs::metadata(path)
        .map(|m| !m.is_dir())
        .unwrap_or(false)
}

/// 0x1f2f0 绝对化替代：`std::path::absolute`（见模块注记的折叠差异）。
fn fullpath(path: &str) -> String {
    match std::path::absolute(path) {
        Ok(p) => p.to_string_lossy().into_owned(),
        Err(_) => path.to_string(),
    }
}

/// 0x1f2f0 mode=1：gamedir + basename（strrchr `'\\'` 之后；无分隔符取整名
/// ——strrchr NULL 守卫读法，批 F）。
pub fn local_basename_path(name: &str, gamedir: &str) -> String {
    let base = match name.rfind('\\') {
        Some(p) => &name[p + 1..],
        None => name,
    };
    format!("{}{}", gamedir, base)
}

/// 0x1f030 flags&1 绝对形判定：首字节 `'\\'` 或含 `":\\"` / `"\\\\"`。
fn is_absolute_shape(name: &str) -> bool {
    name.starts_with('\\') || name.contains(":\\") || name.contains("\\\\")
}

/// 0x1f030 全序列：flags&3==0 不做本地检查（直接 miss）；flags&2 basename 路
/// 先跑，flags&1 相对/绝对路后跑，先命中先赢；出参=命中路径（绝对形原样，
/// 拼接路经绝对化）。gamedir 须带尾分隔符（Storm 懒建缓存 [0x1504c330] =
/// 宿主 exe 目录截名 + `'\\'`）。
pub fn resolve_local(name: &[u8], flags: u32, gamedir: &str) -> Option<String> {
    if flags & 0x3 == 0 {
        return None;
    }
    let name = String::from_utf8_lossy(cstr(name)).into_owned();
    if flags & LOCAL_CHECK_BASENAME != 0 {
        let cand = fullpath(&local_basename_path(&name, gamedir));
        if attr_hit(&cand) {
            return Some(cand);
        }
    }
    if flags & LOCAL_CHECK_RELATIVE != 0 {
        let cand = if is_absolute_shape(&name) {
            name.clone() // 原样 #501 拷贝，不做 _fullpath（01f09d..01f0a4）
        } else {
            fullpath(&format!("{}{}", gamedir, name))
        };
        if attr_hit(&cand) {
            return Some(cand);
        }
    }
    None
}

/// volume 视图（0x1f850：ebx=node->+0x150 非零时间接，空则节点自身）。
pub struct Volume<'a> {
    pub archive: &'a Archive,
    /// volume 对象 +0x114：非零 → 该 volume 禁本地盘回退（写方语义未决③，
    /// 装配层显式给值）。
    pub local_fallback_blocked: bool,
}

/// 链节点读侧视图（+0x150/+0x154/+0x258 写方业务语义未决①②④，装配层显式
/// 给值）。
pub struct Node<'a> {
    /// +0x150：volume 间接；None = 节点无 volume（本地盘门视同 volume 空，
    /// MPQ 探查跳过）。
    pub volume: Option<Volume<'a>>,
    /// +0x154：内联前缀串；首字节非 0 时待查名 = prefix + `'\\'` + name
    /// （`#501` 三连拼上限 0x104 截断）。首字节为 0 等价 None（0x1f8e6）。
    pub prefix: Option<&'a [u8]>,
    /// +0x258 有符号 >0 → 整节点跳过（0x1f8c8 jg）。
    pub skip: bool,
}

/// 0x1f850 出口（ret 0/1/2）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// ret 1：MPQ 命中（*argB=volume、*argC=block 表项）。
    Archive {
        /// 命中节点下标。
        node: usize,
        /// 0x20940 返回的探查环槽位。
        slot: usize,
        /// hash 条目 +0xC（block 表索引）。
        block_index: u32,
    },
    /// ret 2：本地盘命中（*argD=规范化路径，#501 拷贝上限 0x104）。
    Local { path: String },
    /// ret 0：未命中。last_error=2（链尽/环尽）或 0x3ee（block 拒收，
    /// 整链立即终止）。
    Miss { last_error: u32 },
}

/// 前缀三连拼（`#501` 三次调用上限均 0x104：前缀 + `'\\'` + 名，顺序截断）。
fn join_prefix(prefix: &[u8], name: &[u8]) -> Vec<u8> {
    const CAP: usize = 0x104;
    let mut out = Vec::with_capacity(CAP);
    out.extend_from_slice(&prefix[..prefix.len().min(CAP)]);
    out.truncate(CAP);
    if out.len() < CAP {
        out.push(b'\\');
        out.truncate(CAP);
    }
    let room = CAP - out.len();
    out.extend_from_slice(&name[..name.len().min(room)]);
    out
}

/// 0x1f850 读侧编排（ECX=起始档案节点 / EDX=待查名 / flags / 三出参）。
///
/// `start`：None=自链头起（ECX=0）；Some(i)=「自指定档案起查」（0x1f8b8 沿链
/// 跳过到该节点为止）。逐节点：skip → 前缀拼 → 本地盘门（先于 MPQ 探查）→
/// 探查 → block 门 → 命中返回；miss 推进下一节点，链尽 SetLastError(2)。
pub fn lookup(
    nodes: &[Node],
    start: Option<usize>,
    name: &[u8],
    flags: u32,
    key: LocaleKey,
    gamedir: &str,
    crypt: &CryptTable,
) -> Outcome {
    let begin = start.unwrap_or(0);
    for (i, node) in nodes.iter().enumerate().skip(begin) {
        if node.skip {
            continue;
        }
        let path: Vec<u8> = match node.prefix {
            Some(p) if !p.is_empty() && p[0] != 0 => join_prefix(cstr(p), cstr(name)),
            _ => cstr(name).to_vec(),
        };
        // 本地盘门序：flags&3==0 跳过；volume 非空且 +0x114!=0 跳过（批 D）。
        let local_ok = match &node.volume {
            None => true,
            Some(v) => !v.local_fallback_blocked,
        };
        if flags & 0x3 != 0 && local_ok {
            if let Some(p) = resolve_local(&path, flags, gamedir) {
                return Outcome::Local { path: p };
            }
        }
        if let Some(v) = &node.volume {
            if let Some(hit) = probe(crypt, &v.archive.hash_table, &path, key) {
                let slot = hit.slot();
                let block_index = v.archive.hash_table[slot].block_index;
                let block = v.archive.block_table[block_index as usize];
                if block_access_rejected(flags, block.flags) {
                    return Outcome::Miss {
                        last_error: LAST_ERROR_BLOCK_REJECTED,
                    };
                }
                return Outcome::Archive {
                    node: i,
                    slot,
                    block_index,
                };
            }
        }
    }
    Outcome::Miss {
        last_error: LAST_ERROR_FILE_NOT_FOUND,
    }
}

/// Storm!288 形（0x22250）：存在性查询——出参三 NULL，仅命中布尔。flags
/// 缺省由运行期全局 [0x1504c44c] bit0/1 派生（写方未登记），成品显式传参。
pub fn query_exists(
    nodes: &[Node],
    name: &[u8],
    flags: u32,
    key: LocaleKey,
    gamedir: &str,
    crypt: &CryptTable,
) -> bool {
    !matches!(
        lookup(nodes, None, name, flags, key, gamedir, crypt),
        Outcome::Miss { .. }
    )
}

impl Archive {
    /// 本档探查（0x20940 对已开档案）：按名三路 hash 后走探查环。
    pub fn lookup_slot(&self, crypt: &CryptTable, name: &[u8], key: LocaleKey) -> Option<ProbeHit> {
        probe(crypt, &self.hash_table, name, key)
    }
}
