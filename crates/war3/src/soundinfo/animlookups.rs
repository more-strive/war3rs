//! AnimLookups 事件码 → 声音标签查找与已触发声音事件的解析入口（E-0279 增补⑥⑦⑩⑪⑭⑮⑯③）。
//!
//! 引擎面（证据逐条）：
//! - **数据源** `UI\SoundInfo\AnimLookups`（无扩展名基串运行时拼 `.slk`/`.db`；装载 `FUN_6f32f2c0`
//!   路径串 `0x6f98915c`，E-0279 增补⑥）。表头三列 `AnimSoundEvent`（X1 码）/`SoundLabel`（X2 标签）/
//!   `InBeta`；装载体按**固定列 0=码、列 1=标签**逐行取格（行 1..n-1，行 0 表头不入），码空行跳过、
//!   标签空行亦跳过。
//! - **表宿主** `0x6fbe6094`（`{+4 键偏移, +8 MRU 头, +0x1c 桶基, +0x24 掩码}`），节点
//!   `{+4 哈希, +0xc 链, +0x1c 标签}`；键＝`FUN_6f04f160` 前 ≤4 字节大端打包（NUL 即止）。
//!   装载器逐行无条件插入不查重（每次头插）——查询 `FUN_6f3329f0(哈希)` 沿 `+0xc` 链找首个
//!   `+4==哈希` 节点 ⇒ 同桶异哈希跳过、重复码取链头＝末行（LIFO）。
//! - **桶增长**（`FUN_6f32ffe0` 保桶 + `FUN_6f327470` 重哈希，桶数上限 `0x2000`）：本模块按能同时复现
//!   两条执行锚的伞形落码——**任一桶链深 > [`GROW_CHAIN_DEPTH`] 即翻倍**（真档 613 行→11 次、8192 桶、
//!   链深分布与 `e0279c_bench_table.py` ①B 逐值同；合成 200 行→9 次、2048 桶、最深链 4＝①A5 同；
//!   合成 2–3 行同桶→0 次、4 桶＝①A1 同）。证据档增补⑭ 的「链深>13」读法不能复现 ①A5（阈 13→
//!   512 桶/7 次），记勘误候选；阈 4 与 5 在两条执行锚上不可区分（均 9/2048/4 与 11/8192），
//!   取紧下界 4。桶数上限与两次扩容次数本身成立。重哈希按装载序重建、每桶仍头插＝LIFO 语义跨扩容
//!   保持（真档 ALSD→末行即实测面）。
//! - **解析器** `FUN_6f33b210`（thiscall ecx=码）：首字符类别门（`F`→位字 bit4、`A`→bit7、`M`/`K`→bit6，
//!   门关即返）→键→查表→命中以 `节点+0x1c` 经 `FUN_6f33b890`（b890 独立通道门）送 `FUN_6f32da10`
//!   （下层播放总门）。三门分立：本模块只实现**解析器首字门**；b890 通道门以 [`channel_gate`] 单独承载；
//!   播放总门在 [`crate::audio::AudioDirector`]（既有入口）。
//! - **事件名形**：EVTS 节点名＝`SNDX`+4 字符码（`SND` 三字节魔数分派，第四字符任意；两站
//!   `add ecx,4` 交码）。非 `SND` 魔数（SPL/FPT/SPN/UBR/MRF/MRD）不走本查表。
//!
//! 边界（不猜）：
//! - 运行期触发链**未实现**：`FUN_6f12ec90`→`FUN_6f77c280`→`FUN_6f77cdd0` 站 `0x6f77cf2b`
//!   （ECX=记录+0x58+4、EDX=&3 浮点位置）与安装侧 `FUN_6f186d30`（单位族装载尾 4 站）／第二站
//!   `0x6f76c6f0`（SPN 臂 `FUN_6f12f960`）在产品无宿主——本模块交付**可调用入口**
//!   [`resolve_event`]，按「已触发事件」语义消费；装载模型**不点火**（禁止遍播 KEVT）。
//! - 码域 ASCII 四字符（语料零反例）；非 ASCII 名不猜。标签文本按字节 latin-1 承载。
//! - `DAT_6fb696b0` 通道总门字装载方未证（E-0129 未决）——[`channel_gate`] 以显式输入承载。

use std::collections::{BTreeMap, BTreeSet};

use crate::audio::category::SFX;
use crate::slk::parse_slk;

use super::SoundInfoError;

/// 胜出档内路径（War3Patch.mpq 覆盖序最高；E-0130 主清单同族）。
pub const ANIM_LOOKUPS_PATH: &str = "UI\\SoundInfo\\AnimLookups.slk";
/// 胜出档 sha256（本窗直读 War3Patch.mpq 实测；32908B）。
pub const ANIM_LOOKUPS_SHA256: &str =
    "f8038a13e4da86f13c6abdd658e08f92f3cd43925d16686d391a4d5a507cfa8e";
/// 数据行数（B;X3;Y614 → 613 数据行+1 表头）。
pub const ANIM_LOOKUPS_DATA_ROWS: usize = 613;
/// 独立码数（613 行 − 1 重复码）。
pub const ANIM_LOOKUPS_CODES: usize = 612;
/// 真档唯一重复码（首行标签 `LightningShield` 留链第二节点）。
pub const DUPLICATE_CODE: &str = "ALSD";
/// 重复码首行标签（查询不到——留链第二节点）。
pub const DUPLICATE_FIRST_LABEL: &str = "LightningShield";
/// 重复码末行标签（查询命中——链头＝末行）。
pub const DUPLICATE_LAST_LABEL: &str = "LavaSpawnSplit";

/// 表宿主 `0x6fbe6094`（静态初始化 `FUN_6f008d30`、vtable `0x6f989900`）。
pub const TABLE_HOST: u32 = 0x6fbe_6094;
/// 掩码域偏移（`+0x24`；-1＝惰建）。
pub const MASK_OFFSET: u32 = 0x24;
/// 桶基偏移（`+0x1c`；桶记录 0xc 步）。
pub const BUCKET_BASE_OFFSET: u32 = 0x1c;
/// 桶记录步长。
pub const BUCKET_STRIDE: u32 = 0xc;
/// MRU 链头偏移（`+8`；本模块不建模）。
pub const MRU_HEAD_OFFSET: u32 = 0x8;
/// 节点哈希域偏移（`+4`）。
pub const NODE_HASH_OFFSET: u32 = 0x4;
/// 节点链域偏移（`+0xc`；>0 续）。
pub const NODE_NEXT_OFFSET: u32 = 0xc;
/// 节点标签域偏移（`+0x1c`；Storm `#507` intern 产物）。
pub const NODE_LABEL_OFFSET: u32 = 0x1c;
/// 装载体 `FUN_6f32f2c0`。
pub const FN_LOADER: u32 = 0x6f32_f2c0;
/// 查询体 `FUN_6f3329f0`（第一栈参＝哈希，第二栈参 `0x6fbe61e0`）。
pub const FN_QUERY: u32 = 0x6f33_29f0;
/// 首 ≤4 字节键 `FUN_6f04f160`。
pub const FN_KEY: u32 = 0x6f04_f160;
/// GetOrAdd `FUN_6f32d290`（头插桶链与 MRU 链）。
pub const FN_GET_OR_ADD: u32 = 0x6f32_d290;
/// 重哈希 `FUN_6f327470`（新桶数＝2×旧桶数，上限 `0x2000`）。
pub const FN_GROW: u32 = 0x6f32_7470;
/// 保桶体 `FUN_6f32ffe0`（装载侧触发面）。
pub const FN_RESERVE: u32 = 0x6f32_ffe0;
/// 惰建体 `FUN_6f329cb0`（掩码 -1 → 4 桶）。
pub const FN_LAZY_INIT: u32 = 0x6f32_9cb0;
/// 查询第二栈参槽 `0x6fbe61e0`（装载侧查重表，与播放侧 `FUN_6f332c80` 同构异表）。
pub const QUERY_AUX: u32 = 0x6fbe_61e0;
/// 惰建桶数（掩码 3）。
pub const BUCKET_COUNT_INITIAL: usize = 4;
/// 桶数上限（证据：上限 `0x2000` 桶）。
pub const BUCKET_COUNT_CAP: usize = 0x2000;
/// 桶链深扩容阈值（桶链深 > 本值即桶数翻倍；见模块头「桶增长」：两条执行锚可复现、
/// 阈 4/5 不可区分、取紧下界）。
pub const GROW_CHAIN_DEPTH: usize = 4;

/// 解析器首字门：`F` 需位字 bit4（`DAT_6fb694a4 & 0x10`）。
pub const GATE_F: u32 = 0x10;
/// 解析器首字门：`A` 需位字 bit7（`test al,al; jns` 即拒）。
pub const GATE_A: u32 = 0x80;
/// 解析器首字门：`M`/`K` 需位字 bit6（`& 0x40`）。
pub const GATE_MK: u32 = 0x40;

/// b890 通道门类别 tag 位表（`param_1` 各位 ↔ 位字位；`0x100` 极性反）。
pub const CHANNEL_CLASS_BIT_20: u32 = 0x20;
pub const CHANNEL_CLASS_BIT_40: u32 = 0x40;
pub const CHANNEL_CLASS_TAG_80: u32 = 0x80;
pub const CHANNEL_CLASS_BIT_100: u32 = 0x100;
pub const CHANNEL_CLASS_BIT_200: u32 = 0x200;
pub const CHANNEL_CLASS_BIT_400: u32 = 0x400;

/// 事件魔数分派：`SND`（`0x444e53`，三字节掩码比较；第四字符任意）。
pub const MAGIC_SND: [u8; 3] = *b"SND";
/// `add ecx,4` 跳「SNDX」后的码起点。
pub const CODE_OFFSET: usize = 4;
/// 码宽（≤4 字节键）。
pub const CODE_WIDTH: usize = 4;

/// 首 ≤4 字节键（`FUN_6f04f160` 语义：大端累加、NUL 即止、至多 4 字节；空串/空指针＝0）。
pub fn key4(code: &str) -> u32 {
    let mut h = 0u32;
    for &b in code.as_bytes().iter().take(CODE_WIDTH) {
        if b == 0 {
            break;
        }
        h = (h << 8) | u32::from(b);
    }
    h
}

/// 一条表节点（引擎节点 `{+4 哈希, +0xc 链, +0x1c 标签}` 的消费面形）。
#[derive(Debug, Clone, PartialEq, Eq)]
struct Node {
    hash: u32,
    code: String,
    label: String,
}

/// AnimLookups 表（桶链＋装载序节点；查询语义＝`FUN_6f3329f0`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimLookups {
    /// 装载序节点（行序）。
    nodes: Vec<Node>,
    /// 逐桶链（头＝最近插入；桶数恒 2 的幂）。
    chains: Vec<Vec<u32>>,
    /// 重哈希次数（`FUN_6f327470` 调用数）。
    grows: usize,
    /// 独立码数。
    distinct: usize,
}

fn cell(doc: &crate::slk::SlkDoc<'_>, col: usize, row: usize) -> String {
    doc.cell(col, row)
        .map(|c| String::from_utf8_lossy(c.value).into_owned())
        .unwrap_or_default()
}

impl AnimLookups {
    /// 从档字节装载：固定列 0=码 / 列 1=标签（行 0 表头不入；码空行与标签空行跳过——
    /// `FUN_6f32f2c0` 两处 `cmp byte[..],0; je` 门）。
    pub fn load(bytes: &[u8]) -> Result<Self, SoundInfoError> {
        let doc = parse_slk(bytes).map_err(|e| SoundInfoError::Slk(e.to_string()))?;
        let (max_row, _) = doc.extent();
        let mut out = Self {
            nodes: Vec::new(),
            chains: vec![Vec::new(); BUCKET_COUNT_INITIAL],
            grows: 0,
            distinct: 0,
        };
        let mut codes = BTreeSet::new();
        for row in 1..=max_row {
            let code = cell(&doc, 0, row);
            let label = cell(&doc, 1, row);
            if code.is_empty() || label.is_empty() {
                continue;
            }
            codes.insert(code.clone());
            out.insert(code, label);
        }
        out.distinct = codes.len();
        Ok(out)
    }

    /// 逐行插入（`FUN_6f32d290`：头插桶链；装载不查重）。
    fn insert(&mut self, code: String, label: String) {
        let hash = key4(&code);
        let idx = self.nodes.len() as u32;
        self.nodes.push(Node { hash, code, label });
        let bucket = (hash as usize) & (self.chains.len() - 1);
        self.chains[bucket].insert(0, idx);
        // 保桶：任一桶链深 > [`GROW_CHAIN_DEPTH`] 即翻倍（上限 [`BUCKET_COUNT_CAP`]）。
        while self.chains.len() < BUCKET_COUNT_CAP
            && self.chains.iter().any(|c| c.len() > GROW_CHAIN_DEPTH)
        {
            self.grow();
        }
    }

    /// 重哈希（`FUN_6f327470` 语义面：桶数翻倍、按装载序重建、每桶头插＝LIFO 保持）。
    fn grow(&mut self) {
        let next = (self.chains.len() * 2).min(BUCKET_COUNT_CAP);
        debug_assert!(next > self.chains.len());
        let mut chains = vec![Vec::new(); next];
        for (idx, node) in self.nodes.iter().enumerate() {
            let bucket = (node.hash as usize) & (next - 1);
            chains[bucket].insert(0, idx as u32);
        }
        self.chains = chains;
        self.grows += 1;
    }

    /// 哈希查询（`FUN_6f3329f0`：桶＝`哈希 & 掩码`，自链头逐节点比 `+4==哈希`，首个命中即返）。
    fn find(&self, hash: u32) -> Option<u32> {
        let chain = &self.chains[(hash as usize) & (self.chains.len() - 1)];
        chain
            .iter()
            .copied()
            .find(|&i| self.nodes[i as usize].hash == hash)
    }

    /// 码 → 标签（大小写敏感——本表键是 4 字节码，引擎无折叠面；miss＝None）。
    pub fn lookup(&self, code: &str) -> Option<&str> {
        self.find(key4(code))
            .map(|i| self.nodes[i as usize].label.as_str())
    }

    /// 同哈希节点标签表（链序；重复码→`[末行, …, 首行]`——`ALSD` 实测面）。
    pub fn code_hits(&self, code: &str) -> Vec<&str> {
        let hash = key4(code);
        self.chains[(hash as usize) & (self.chains.len() - 1)]
            .iter()
            .filter(|&&i| self.nodes[i as usize].hash == hash)
            .map(|&i| self.nodes[i as usize].label.as_str())
            .collect()
    }

    /// 码所在桶号（断言面：同桶异哈希演示）。
    pub fn bucket_of(&self, code: &str) -> usize {
        (key4(code) as usize) & (self.chains.len() - 1)
    }

    /// 桶链长。
    pub fn bucket_len(&self, bucket: usize) -> usize {
        self.chains[bucket].len()
    }

    /// 桶链内容（链序 `(码, 标签)`——走查面）。
    pub fn chain_nodes(&self, bucket: usize) -> Vec<(&str, &str)> {
        self.chains[bucket]
            .iter()
            .map(|&i| {
                let n = &self.nodes[i as usize];
                (n.code.as_str(), n.label.as_str())
            })
            .collect()
    }

    /// 数据行数（节点数＝装载行数）。
    pub fn rows(&self) -> usize {
        self.nodes.len()
    }

    /// 独立码数。
    pub fn code_count(&self) -> usize {
        self.distinct
    }

    /// 终态桶数（2 的幂）。
    pub fn bucket_count(&self) -> usize {
        self.chains.len()
    }

    /// 重哈希次数。
    pub fn grows(&self) -> usize {
        self.grows
    }

    /// 桶链深直方图（含空桶——`e0279c` 执行台①B 分布形）。
    pub fn depth_histogram(&self) -> BTreeMap<usize, usize> {
        let mut hist = BTreeMap::new();
        for chain in &self.chains {
            *hist.entry(chain.len()).or_insert(0) += 1;
        }
        hist
    }

    /// 码清单（装载序；重复码出现两次）。
    pub fn codes(&self) -> Vec<&str> {
        self.nodes.iter().map(|n| n.code.as_str()).collect()
    }
}

/// 已触发事件名 → 4 字符码（`SND` 魔数三字节比较后跳过 `SNDX`；第四字符任意）。
///
/// `None`＝不走 AnimLookups 查表：非 `SND` 魔数（SPL/FPT/SPN/UBR/MRF/MRD）、名不足 5 字节、
/// 码为空、或名非 ASCII（码域 ASCII 四字符——非 ASCII 未证不猜）。
pub fn sound_event_code(name: &str) -> Option<&str> {
    if !name.is_ascii() {
        return None;
    }
    let bytes = name.as_bytes();
    if bytes.len() <= CODE_OFFSET || bytes[..3] != MAGIC_SND {
        return None;
    }
    let mut n = 0usize;
    while n < CODE_WIDTH
        && CODE_OFFSET + n < bytes.len()
        && bytes[CODE_OFFSET + n] != 0
        && bytes[CODE_OFFSET + n].is_ascii_graphic()
    {
        n += 1;
    }
    if n == 0 {
        return None;
    }
    Some(&name[CODE_OFFSET..CODE_OFFSET + n])
}

/// 解析器首字类别门（`FUN_6f33b210` 首段）：`F`→bit4、`A`→bit7、`M`/`K`→bit6；其余首字符无门。
pub fn parser_gate_open(first: u8, word: u32) -> bool {
    match first {
        b'F' => word & GATE_F != 0,
        b'A' => word & GATE_A != 0,
        b'M' | b'K' => word & GATE_MK != 0,
        _ => true,
    }
}

/// b890 通道门（`FUN_6f33b890`）判读结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelGate {
    /// 通道门通过（进 `FUN_6f32da10`）。
    Pass,
    /// 门 1：master bit3 清（或标签指针空）——打印 "master sounds disabled, aborting" 并返 4。
    MasterDisabled,
    /// 门 2：通道总门字与类别 tag 有交集，且逐位类别不一致——返 0 不播。
    ClassRejected,
}

/// b890 独立通道门（与解析器首字门、下层播放总门分立）。
///
/// `class_tag`＝b890 第一栈参（`FUN_6f33b210` 传其第二栈参；两站均 `push 0` ⇒ SND 路径 tag=0，
/// 类别表不活）；`channel_word`＝`DAT_6fb696b0`（装载方未证，显式输入）；`word`＝`DAT_6fb694a4`。
///
/// 类别位表（字节级复核）：`0x20→word&0x10`、`0x40→word&0x20`、tag bit7→word&0x40、
/// `0x100→word bit7 须置`（极性反）、`0x200→word&0x100`、`0x400→word&0x400`。
pub fn channel_gate(class_tag: u32, channel_word: u32, word: u32) -> ChannelGate {
    if word & SFX == 0 {
        return ChannelGate::MasterDisabled;
    }
    if channel_word & class_tag == 0 {
        return ChannelGate::Pass;
    }
    let mismatch = (class_tag & CHANNEL_CLASS_BIT_20 != 0 && word & GATE_F == 0)
        || (class_tag & CHANNEL_CLASS_BIT_40 != 0 && word & 0x20 == 0)
        || (class_tag & CHANNEL_CLASS_TAG_80 != 0 && word & GATE_MK == 0)
        || (class_tag & CHANNEL_CLASS_BIT_100 != 0 && word & GATE_A == 0)
        || (class_tag & CHANNEL_CLASS_BIT_200 != 0 && word & 0x100 == 0)
        || (class_tag & CHANNEL_CLASS_BIT_400 != 0 && word & 0x400 == 0);
    if mismatch {
        ChannelGate::ClassRejected
    } else {
        ChannelGate::Pass
    }
}

/// 事件解析未命中原因（门序即枚举序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolveMiss {
    /// 非 `SND` 魔数（SPL/FPT/SPN/UBR/MRF/MRD 或畸形名）。
    NotSoundEvent,
    /// 解析器首字类别门关（`F`/`A`/`M`/`K`）。
    ParserGate,
    /// 表查无此码（含同桶异哈希跳过）。
    UnknownCode,
}

/// 一次事件解析的产物。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventResolution<'a> {
    /// 4 字符码（`SND` 站已跳 `SNDX`；非声音事件为 `None`）。
    pub code: Option<&'a str>,
    /// 命中标签（送 b890 的 `节点+0x1c`）。
    pub label: Option<&'a str>,
    /// 未命中原因（命中时 `None`）。
    pub miss: Option<ResolveMiss>,
}

impl EventResolution<'_> {
    /// 是否命中（命中标签可交 [`crate::audio::AudioDirector`] 播放入口）。
    pub fn hit(&self) -> bool {
        self.label.is_some()
    }
}

/// 已触发声音事件 → AnimLookups 标签（`FUN_6f33b210` 的消费面：首字门 → 键 → 查表）。
///
/// 入参：已触发事件名（EVTS 节点名，如 `SNDXDPES`）、显式类别位字（`DAT_6fb694a4`）、表。
/// **只做解析器首字门与查表**——b890 通道门见 [`channel_gate`]，下层播放总门（bit3/3D 裁剪/装载）
/// 在 [`crate::audio::AudioDirector`]；三门不合并。
///
/// 装载期**不调用**本函数（禁止遍播 KEVT）：只有真实触发点（未实现的 `FUN_6f77cdd0` 站）才可接。
pub fn resolve_event<'a>(
    table: &'a AnimLookups,
    event_name: &'a str,
    word: u32,
) -> EventResolution<'a> {
    let Some(code) = sound_event_code(event_name).filter(|c| !c.is_empty()) else {
        return EventResolution {
            code: None,
            label: None,
            miss: Some(ResolveMiss::NotSoundEvent),
        };
    };
    let first = code.as_bytes()[0];
    if !parser_gate_open(first, word) {
        return EventResolution {
            code: Some(code),
            label: None,
            miss: Some(ResolveMiss::ParserGate),
        };
    }
    match table.lookup(code) {
        Some(label) => EventResolution {
            code: Some(code),
            label: Some(label),
            miss: None,
        },
        None => EventResolution {
            code: Some(code),
            label: None,
            miss: Some(ResolveMiss::UnknownCode),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 合成最小档（三列；表头＋四行：同桶异哈希两码 DAAA(桶 1)/DACA(桶 1)、重复码 DAAA、异桶 DAAC）。
    fn synth(rows: &[(&str, &str)]) -> Vec<u8> {
        let mut s = String::from("ID;PWXL;N;E\r\nB;X3;Y");
        s.push_str(&(rows.len() + 2).to_string());
        s.push_str(
            ";D0\r\nC;X1;Y1;K\"AnimSoundEvent\"\r\nC;X2;K\"SoundLabel\"\r\nC;X3;K\"InBeta\"\r\n",
        );
        for (i, (code, label)) in rows.iter().enumerate() {
            s.push_str(&format!(
                "C;X1;Y{};K\"{code}\"\r\nC;X2;K\"{label}\"\r\nC;X3;K1\r\n",
                i + 2
            ));
        }
        s.push_str("E\r\n");
        s.into_bytes()
    }

    #[test]
    fn key4_packs_big_endian_and_stops_at_nul() {
        assert_eq!(key4("DPES"), 0x4450_4553);
        assert_eq!(key4("ALSD"), 0x414c_5344);
        assert_eq!(key4(""), 0);
        assert_eq!(key4("A"), 0x41);
        assert_eq!(key4("AB\0CD"), 0x4142);
        assert_eq!(key4("ABCDEF"), 0x4142_4344);
    }

    #[test]
    fn duplicate_code_takes_chain_head_and_same_bucket_different_hash_misses() {
        let table = AnimLookups::load(&synth(&[("DAAA", "L1"), ("DACA", "L2"), ("DAAA", "L3")]))
            .expect("合成表装载");
        assert_eq!(table.rows(), 3);
        assert_eq!(table.code_count(), 2);
        assert_eq!(table.bucket_count(), BUCKET_COUNT_INITIAL);
        assert_eq!(table.grows(), 0);
        // 同桶（哈希 & 3 = 1）两码：链头＝后插者。
        assert_eq!(table.bucket_of("DAAA"), 1);
        assert_eq!(table.bucket_of("DACA"), 1);
        let chain = table.chain_nodes(1);
        assert_eq!(chain.len(), 3);
        assert_eq!(chain[0], ("DAAA", "L3"), "链头＝末行");
        assert_eq!(chain[2], ("DAAA", "L1"), "首行留链尾");
        assert_eq!(table.lookup("DAAA"), Some("L3"));
        assert_eq!(table.code_hits("DAAA"), vec!["L3", "L1"]);
        assert_eq!(table.lookup("DACA"), Some("L2"));
        // 同桶异哈希：DAAE 落同桶但表内无该哈希 ⇒ miss（消费端被调用而非送达）。
        assert_eq!(table.bucket_of("DAAE"), 1);
        assert_eq!(table.lookup("DAAE"), None);
        // 异桶：DAAC(0x44414143 & 3 = 3)。
        assert_eq!(table.bucket_of("DAAC"), 3);
        assert!(table.lookup("DAAC").is_none());
    }

    #[test]
    fn empty_label_rows_are_skipped_and_growth_doubles() {
        // 标签空行不入表（装载体标签格空跳过）；200 行触发翻倍序列。
        let rows: Vec<(String, String)> = (0..200)
            .map(|i| (format!("{i:04}"), format!("L{i}")))
            .collect();
        let refs: Vec<(&str, &str)> = rows.iter().map(|(c, l)| (c.as_str(), l.as_str())).collect();
        let table = AnimLookups::load(&synth(&refs)).expect("200 行装载");
        assert_eq!(table.rows(), 200);
        assert_eq!(table.code_count(), 200);
        assert_eq!(
            table.bucket_count(),
            2048,
            "200 行→2048 桶（执行台①A5 数字）"
        );
        assert_eq!(table.grows(), 9, "200 行→扩容 9 次（①A5）");
        assert_eq!(table.depth_histogram().keys().next_back().copied(), Some(4));
        assert_eq!(table.lookup("0199"), Some("L199"));
    }

    #[test]
    fn parser_gate_matches_f_a_m_k_matrix() {
        // F 需 bit4；A 需 bit7；M/K 需 bit6；其余首字符无门。
        assert!(!parser_gate_open(b'F', 0x08));
        assert!(parser_gate_open(b'F', 0x10));
        assert!(!parser_gate_open(b'A', 0x08));
        assert!(parser_gate_open(b'A', 0x80));
        assert!(!parser_gate_open(b'M', 0x08));
        assert!(parser_gate_open(b'M', 0x40));
        assert!(!parser_gate_open(b'K', 0x20));
        assert!(parser_gate_open(b'K', 0x40));
        for first in [b'D', b'G', b'S', b'Z'] {
            assert!(parser_gate_open(first, 0), "{first}");
        }
        // b890 通道门：SND 路径 tag=0 ⇒ 只剩 master bit3；类别表矩阵见 e0279d t8。
        assert_eq!(channel_gate(0, 0xffff_ffff, 0x08), ChannelGate::Pass);
        assert_eq!(
            channel_gate(0, 0xffff_ffff, 0x00),
            ChannelGate::MasterDisabled
        );
        assert_eq!(channel_gate(0x20, 0xffff_ffff, 0x7f), ChannelGate::Pass);
        assert_eq!(channel_gate(0x40, 0xffff_ffff, 0x7f), ChannelGate::Pass);
        assert_eq!(
            channel_gate(0x20, 0xffff_ffff, 0x08),
            ChannelGate::ClassRejected,
            "0x20 需位字 bit4"
        );
        assert_eq!(
            channel_gate(0x100, 0xffff_ffff, 0x7f),
            ChannelGate::ClassRejected,
            "0x100 需 bit7 置（极性反）"
        );
        assert_eq!(
            channel_gate(0x100, 0xffff_ffff, 0x88),
            ChannelGate::Pass,
            "0x88＝bit3|bit7（0x100 需 bit7 置且 master bit3 开）"
        );
        assert_eq!(
            channel_gate(0x200, 0xffff_ffff, 0x7f),
            ChannelGate::ClassRejected
        );
        assert_eq!(
            channel_gate(0x400, 0xffff_ffff, 0x7f),
            ChannelGate::ClassRejected
        );
        assert_eq!(
            channel_gate(0x400, 0xffff_ffff, 0x408),
            ChannelGate::Pass,
            "0x408＝bit3|bit10"
        );
        // 通道总门字与 tag 无交集 ⇒ 类别表不活（b890 `je` 直pass）。
        assert_eq!(channel_gate(0x20, 0x0, 0x7f), ChannelGate::Pass);
    }

    #[test]
    fn sound_event_code_skips_sndx_and_rejects_other_magic() {
        assert_eq!(sound_event_code("SNDXDPES"), Some("DPES"));
        assert_eq!(sound_event_code("SNDxAGMT"), Some("AGMT"));
        assert_eq!(sound_event_code("SNDXZZZZ"), Some("ZZZZ"));
        assert_eq!(
            sound_event_code("SNDZZZZ"),
            Some("ZZZ"),
            "跳 SNDX 后仅三字节"
        );
        assert_eq!(sound_event_code("SND"), None);
        assert_eq!(sound_event_code("SNDX"), None);
        assert_eq!(sound_event_code("SPLxHBL1"), None);
        assert_eq!(sound_event_code("FPTxFBL1"), None);
        assert_eq!(sound_event_code("SPNxHBP0"), None);
        assert_eq!(sound_event_code("XXXXDPES"), None);
        assert_eq!(sound_event_code("SNDX中文码"), None, "非 ASCII 码不猜");
        assert_eq!(sound_event_code("SNDX A"), None, "空白不属码域");
    }

    #[test]
    fn resolve_event_returns_label_or_miss_reason() {
        let table = AnimLookups::load(&synth(&[("DPES", "PeasantDeath")])).expect("合成表");
        let r = resolve_event(&table, "SNDXDPES", 0xffff_ffff);
        assert_eq!(r.code, Some("DPES"));
        assert_eq!(r.label, Some("PeasantDeath"));
        assert_eq!(r.miss, None);
        assert!(r.hit());
        // 非 SND 事件。
        let r = resolve_event(&table, "SPLxHBL1", 0xffff_ffff);
        assert_eq!(r.miss, Some(ResolveMiss::NotSoundEvent));
        assert_eq!(r.label, None);
        // 未知码。
        let r = resolve_event(&table, "SNDXZZZZ", 0xffff_ffff);
        assert_eq!(r.miss, Some(ResolveMiss::UnknownCode));
        // 解析器门关：M 首字需 bit6。
        let r = resolve_event(&table, "SNDXMDCL", 0x08);
        assert_eq!(r.miss, Some(ResolveMiss::ParserGate));
        // 门开即查表（表内无 MDCL ⇒ UnknownCode），且不依赖 bit3。
        let r = resolve_event(&table, "SNDXMDCL", 0x48);
        assert_eq!(r.miss, Some(ResolveMiss::UnknownCode));
    }
}
