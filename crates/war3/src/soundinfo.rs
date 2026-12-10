//! UI\SoundInfo 单位音效变体表（E-0279）：标签 → 变体文件表（逗号切分）
//! 与 DirectoryBase 全路径拼接——`FUN_6f3327a0`（E-0280 变体选择核）的
//! 变体表数据源消费面。
//!
//! 证据：E-0279（事实② UnitAckSounds.slk 15 列形态/1155 数据行/Peasant
//! 锚行+Flags 恒一值普查；事实① 12 路径串@0x6f989104..0x6f98948c 无
//! 扩展名+主指针数组 0x6f988698；事实③ 装载族 CSoundManagerI.cpp）+
//! E-0130（胜出档逐文件 SHA-256 主清单行——真档回放哈希门）。
//!
//! 产品语义分界（不猜原则）：
//! - 列名→索引按行 0 表头（语料惯例）；缺列=该列缺席（不默认）。
//! - 数值/旗标列（Volume/Pitch/Priority/Channel/Flags/…）**原文承载**
//!   （字符串格）——位域折算见 [`parse_flags`]（E-0283 事实① 已证，
//!   播放模式参数与 slk 静态旗标两域分立）。
//! - **标签查找大小写不敏感**（E-0283 增补事实⑤：`FUN_6f332c80` 命中判
//!   `Ordinal_590(标签)` 哈希〔E-0221=大写化归一〕∧ `Ordinal_509`
//!   〔E-0058 终裁=_strnicmp〕双验证——净语义=ASCII 大写折叠相等）。
//!   键与查询同走 [`fold_label`] 单一源；条目 `label` 保留档内原大小写。
//! - 全路径=DirectoryBase+FileName（Arthas 例锚）；FileNames 逗号切分
//!   空段忽略。
//! - 死亡音不在本表（E-0279 边界①：Peasant 死亡族零命中——走单位数据域）。
//! - 事件音效标签不在本表：模型 EVTS 的 `SNDX` 码经 AnimLookups 表解析成 SoundLabel
//!   （增补⑥⑦⑭；见子模块 [`animlookups`]），再由播放核按 SoundInfo 标签取名。
//! - SPL/FPT 贴花音不在本表：贴花名注册表（`TSHashTable<CSplatKeys>`）经
//!   `Splats\SplatData` 列映射承载（增补⑯②；见子模块 [`splatkeys`]）。

use std::collections::BTreeMap;

use crate::slk::parse_slk;

pub mod animlookups;
pub mod splatkeys;

/// 文本旗标→位值全表（E-0283 事实①：18 项 {名, +4 位值} 对
/// @0x6f98a138 stride 8，查表环 `FUN_6f32fbb0`+`Ordinal_509` token
/// 比对、caller `FUN_6f322960`=flags 列解析方）。**位值列权威非
/// `1<<索引`**：#9 SCALEPRIORITY=0x400 与 #10 NOECHODELAY=0x200 对调、
/// 0x10000 缺席（表序即档内序）。
pub const FLAG_BITS: [(&str, u32); 18] = [
    ("WANT3D", 0x1),
    ("CHANNELFULLPREEMPT", 0x2),
    ("CHANNELFULLPREEMPTOLDEST", 0x4),
    ("LISTFULLPREEMPT", 0x8),
    ("LISTFULLPREEMPTOLDEST", 0x10),
    ("NODUPLICATES", 0x20),
    ("DUPLICATEPREEMPT", 0x40),
    ("NODUPEUSERNAMES", 0x80),
    ("DUPUSERNAMEPREEMPT", 0x100),
    ("SCALEPRIORITY", 0x400),
    ("NOECHODELAY", 0x200),
    ("RANDOMPITCH", 0x1000),
    ("ZOOMEDINONLY", 0x2000),
    ("DYNAMICOCCLUSION", 0x4000),
    ("IGNOREUSERNAME", 0x8000),
    ("INGAMEONLY", 0x20000),
    ("CINEMATICSONLY", 0x40000),
    ("DONOTATTENUATE2D", 0x80000),
];

/// 文本旗标串 → 位域（E-0283 事实① 查表环+增补事实④ 分词器消费面）：
/// **分隔符集 `" ,\r\t\n"`（空格/逗号/CR/TAB/LF）**——`FUN_6f322960` 体级
/// `Ordinal_504(state, buf, 0x104, " ,\r\t\n", 0)` 分词、token 逐个投
/// 查表环；命中 OR 位值；**未知名贡献 0**（查表环 miss 返 0 直过）；
/// 空 token 忽略（连续分隔符/首尾空白同形）。
pub fn parse_flags(text: &str) -> u32 {
    let mut bits = 0u32;
    for token in text.split([' ', ',', '\r', '\t', '\n']) {
        if token.is_empty() {
            continue;
        }
        if let Some(&(_, bit)) = FLAG_BITS.iter().find(|&&(name, _)| name == token) {
            bits |= bit;
        }
    }
    bits
}

/// 单位确认音表胜出档内路径（War3Patch.mpq）。
pub const UNIT_ACK_PATH: &str = "UI\\SoundInfo\\UnitAckSounds.slk";
/// 胜出档 sha256（E-0130 主清单行 = E-0279 探针同值）。
pub const UNIT_ACK_SHA256: &str =
    "1b9c0d2ccd6379a427a3b67f5816a749d9dd46dee561e5a9a31343e53d5732c7";
/// 数据行数（B;X15;Y1156 → 1155 数据行+1 表头）。
pub const UNIT_ACK_DATA_ROWS: usize = 1155;
/// UI 事件音表胜出档内路径（War3x.mpq——E-0130 主清单行）。
pub const UISOUNDS_PATH: &str = "UI\\SoundInfo\\UISounds.slk";
/// 胜出档 sha256（E-0130 主清单）。
pub const UISOUNDS_SHA256: &str =
    "6e9732d982610e16ad9b9e7f88f5444f7cb133cf6ab4ecf56c0185c40b1ceeff";
/// 对白音表胜出档内路径（War3Patch.mpq——E-0130 主清单行；**六列变体形**：
/// Flags 居 X5〔非 X9〕、旗标 `|` 分隔〔E-0283 分词器分隔符集外——token
/// 不中位值 0=引擎分词器机械输出〕、FileNames 值带 `;E` 公式残迹、
/// `Sound\Dialogue\…` .mp3 族）。
pub const DIALOG_SOUNDS_PATH: &str = "UI\\SoundInfo\\DialogSounds.slk";
/// 胜出档 sha256（E-0130 主清单）。
pub const DIALOG_SOUNDS_SHA256: &str =
    "96d3dbcea10b7bb3bc9dcc49df82022aebb71570072c049919bde82288aafb05";
/// 环境音表胜出档内路径（War3Patch.mpq——E-0130 主清单行；15 列同族）。
pub const AMBIENCE_SOUNDS_PATH: &str = "UI\\SoundInfo\\AmbienceSounds.slk";
/// 胜出档 sha256（E-0130 主清单）。
pub const AMBIENCE_SOUNDS_SHA256: &str =
    "22cfa5a88ee69210c3c7f3a8417d465286f507fcb93fd551015a9e4ad6f59d42";
/// 数据行数（B;X15;Y91 → 90 数据行）。
pub const AMBIENCE_SOUNDS_ROWS: usize = 90;
/// 动画音表胜出档内路径（War3Patch.mpq——**16 列声明**、名集=15 标准名；
/// 足步族、`Sound\Units\` 域）。
pub const ANIM_SOUNDS_PATH: &str = "UI\\SoundInfo\\AnimSounds.slk";
/// 胜出档 sha256（E-0130 主清单）。
pub const ANIM_SOUNDS_SHA256: &str =
    "0ed5fd475ff046e22a7455c77cda3fa39580bfeb0a63e5ce47c64ae9e549905a";
/// 数据行数（B;X16;Y594 → 593 数据行）。
pub const ANIM_SOUNDS_ROWS: usize = 593;
/// 对白音表标签数（含无显式 X 子键的游标承接行；显式 X1 子集=2230）。
pub const DIALOG_SOUNDS_ROWS: usize = 2438;
/// 全体数据行 Flags 列恒一值（E-0279 事实② 普查）。
pub const UNIT_ACK_FLAGS_VALUE: &str = "WANT3D,NODUPEUSERNAMES,CHANNELFULLPREEMPT,RANDOMPITCH";

/// SoundInfo 主指针数组 + 装载链锚（2026-12-03 E-0279 增补③④：遍历体 /
/// `.slk`/`.db` 拼接体 / 死亡音边界；勘正「UnitAckSounds 索引 56」→**索引 50**）。
pub mod ptr_table {
    /// 主指针数组基址（`UI\SoundInfo\` 12 基串地址表；E-0279 事实①）。
    pub const MAIN_PTR_ARRAY: u32 = 0x6f98_8698;
    /// 表头 6 dword（`0x6f988680`，与槽数组相邻；`{1,3,-1,2,-1,0}` 真字节）。
    pub const HEADER_VA: u32 = 0x6f98_8680;
    /// 表头逐值（活档直读；E-0279 增补③）。
    pub const HEADER: [i32; 6] = [1, 3, -1, 2, -1, 0];
    /// 槽数组遍历区间宽度（`esi<0x1c` = 7 dword；`FUN_6f32fb20` 环界）。
    pub const TRAVERSAL_WIDTH_BYTES: u32 = 0x1c;
    /// 遍历槽数（7 = 槽 50..56）。
    pub const TRAVERSAL_SLOTS: usize = 7;
    /// `UnitAckSounds` 槽索引（**勘正**：0x6f988698＋4×50=0x6f988760；旧记
    /// 「索引 56」为计数口径误）。
    pub const SLOT_UNIT_ACK: u32 = 50;
    /// `UnitAckSounds` 槽地址（槽内=全路径基串「UI\SoundInfo\UnitAckSounds」）。
    pub const SLOT_UNIT_ACK_ADDR: u32 = 0x6f98_8760;
    /// 槽内 `UnitAckSounds` 基串 VA（活档直读指向）。
    pub const SLOT_UNIT_ACK_LABEL_VA: u32 = 0x6f98_93e8;
    /// 槽内基串（无扩展名；扩展运行期拼接）。
    pub const SLOT_UNIT_ACK_LABEL: &str = "UI\\SoundInfo\\UnitAckSounds";

    /// 主指针数组遍历体 `FUN_6f32fb20`（环 `[esi+0x6f988760]`，`esi<0x1c` →
    /// `FUN_6f32f820(path,this,1)`；E-0279 增补③）。
    pub const TRAVERSAL_BODY: u32 = 0x6f32_fb20;
    /// 遍历体逐项装载调用 `FUN_6f32f820(path, this, 1)`。
    pub const TRAVERSAL_CALL: u32 = 0x6f32_f820;

    /// `.slk`/`.db` 扩展名拼接体 `FUN_6f17c020`（E-0279 增补④）。
    pub const EXT_BUILDER: u32 = 0x6f17_c020;
    /// 默认扩展名 `.slk` 字面串 VA（`.rdata`；勘正 E-0279 事实①「零命中」——
    /// 字面在 0x6f9645ac）。
    pub const EXT_SLK_VA: u32 = 0x6f96_45ac;
    /// `.db` 扩展名字面串 VA（`edx≠0` 时 `cmovne` 取）。
    pub const EXT_DB_VA: u32 = 0x6f96_45b4;
    /// 两段路径拼接体 `FUN_6f120634`。
    pub const CONCAT: u32 = 0x6f12_0634;
    /// 拼接结果开库体 `FUN_6f048c10`（`"HDATABASE"`@0x6f9644cc）。
    pub const OPEN_DB: u32 = 0x6f04_8c10;
    /// `"HDATABASE"` 存档类型串 VA。
    pub const HDATABASE_VA: u32 = 0x6f96_44cc;
    /// `.slk` 库构造 `FUN_6f17ac40`。
    pub const SLK_CTOR: u32 = 0x6f17_ac40;
    /// `.db` 库构造 `FUN_6f17aa40`。
    pub const DB_CTOR: u32 = 0x6f17_aa40;
}

/// 死亡音链锚（2026-12-03 E-0279 增补⑤：**标签由调用方参数承载，不经
/// SoundInfo 表**——`UnitAckSounds`/`UnitCombatSounds` 内死亡族零命中）
pub mod death_sound {
    /// 死亡音发射入口 `FUN_6f653150(arg2,arg1)`（E-0279 增补⑤：arg1=标签）。
    pub const ENTRY: u32 = 0x6f65_3150;
    /// 死亡音七跳链（`6f653150→6f6a0b10→6f187220→6f35a2f0→6f6a7730→
    /// 6f6a7760→6f6a7700→6f33def0`）。
    pub const CHAIN: [u32; 7] = [
        0x6f6a_0b10,
        0x6f18_7220,
        0x6f35_a2f0,
        0x6f6a_7730,
        0x6f6a_7760,
        0x6f6a_7700,
        0x6f33_def0,
    ];
    /// 转发壳终端（与 E-0279 事实③ `FUN_6f33def0` 三跳转发同址）。
    pub const CHAIN_TAIL: u32 = 0x6f33_def0;
}

/// 一行单位音效条目（15 列中消费侧承载列；数值列原文格）。
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SoundInfoEntry {
    /// X1 SoundName——变体表键（`FUN_6f3327a0` 消费的声音对象键）。
    pub label: String,
    /// X2 FileNames 逗号切分（顺序=档内行序，选择核按索引消费）。
    pub files: Vec<String>,
    /// X3 DirectoryBase（全路径前缀）。
    pub dir_base: String,
    /// X4 Volume（原文格）。
    pub volume: String,
    /// X5 Pitch（原文格）。
    pub pitch: String,
    /// X7 Priority（原文格；↔播放核 +0x38 基值读法=E-0279 事实② 对位假设面）。
    pub priority: String,
    /// X8 Channel（原文格）。
    pub channel: String,
    /// X9 Flags 文本旗标串（原文格）。
    pub flags: String,
    /// X9 文本旗标→位域折算值（[`parse_flags`]；E-0283 事实① 18 名位值表，
    /// 位值列权威非 `1<<索引`——SCALEPRIORITY=0x400/NOECHODELAY=0x200 对调）。
    pub flags_bits: u32,
    /// X12 DistanceCutoff（原文格；↔3D 裁剪上限 +0x50 对位假设面）。
    pub distance_cutoff: String,
}

impl SoundInfoEntry {
    /// 变体全路径表（DirectoryBase+FileName；Arthas 例锚：
    /// `Units\Human\Arthas\`+`ArthasWhat1.wav`）。
    pub fn variant_paths(&self) -> Vec<String> {
        self.files
            .iter()
            .map(|f| format!("{}{}", self.dir_base, f))
            .collect()
    }
}

/// 变体表装载错误面。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SoundInfoError {
    /// SLK 文法层错误（`slk::SlkError` 透传）。
    Slk(String),
    /// 表头缺列（列名清单在串）。
    MissingColumns(String),
}

impl std::fmt::Display for SoundInfoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Slk(d) => write!(f, "SoundInfo SLK 解析失败: {d}"),
            Self::MissingColumns(c) => write!(f, "SoundInfo 表头缺列: {c}"),
        }
    }
}

impl std::error::Error for SoundInfoError {}

/// 标签折叠键（E-0283 增补事实⑤ 播放侧查表净语义：`Ordinal_590` 大写化
/// 归一哈希 + `Ordinal_509`〔=strnicmp〕串双验证 ⇒ ASCII 大写折叠相等；
/// 斜杠归一属路径域，标签语料不含——不施加）。非 ASCII 折叠未证不猜。
fn fold_label(label: &str) -> String {
    label.chars().map(|c| c.to_ascii_uppercase()).collect()
}

/// 单位音效变体表（标签 → 条目；键= [`fold_label`] 折叠键——同一标签的
/// 大小写变体=同一实例（单节点语义）；**同折叠键后行覆写前行**——SLK
/// 行键索引惯例，objdb 同法）。
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SoundInfoTable {
    entries: BTreeMap<String, SoundInfoEntry>,
}

fn cell_str(doc: &crate::slk::SlkDoc<'_>, col: usize, row: usize) -> String {
    doc.cell(col, row)
        .map(|c| String::from_utf8_lossy(c.value).into_owned())
        .unwrap_or_default()
}

impl SoundInfoTable {
    /// 从档字节装载（解析=`slk::parse_slk`；列按行 0 表头名索引；行 0
    /// 表头不入条目）。SoundName/FileNames/DirectoryBase 三列必备
    /// （缺=显式错误——本表消费下限）。
    pub fn load(bytes: &[u8]) -> Result<Self, SoundInfoError> {
        let doc = parse_slk(bytes).map_err(|e| SoundInfoError::Slk(e.to_string()))?;
        let (max_row, max_col) = doc.extent();
        let col = |name: &str| -> Option<usize> {
            (0..=max_col).find(|&c| doc.column_name(c) == Some(name.as_bytes()))
        };
        let c_label = col("SoundName")
            .ok_or_else(|| SoundInfoError::MissingColumns("SoundName".to_string()))?;
        let c_files = col("FileNames")
            .ok_or_else(|| SoundInfoError::MissingColumns("FileNames".to_string()))?;
        let c_dir = col("DirectoryBase")
            .ok_or_else(|| SoundInfoError::MissingColumns("DirectoryBase".to_string()))?;
        let (c_vol, c_pitch, c_prio, c_chan, c_flags, c_cut) = (
            col("Volume").unwrap_or(usize::MAX),
            col("Pitch").unwrap_or(usize::MAX),
            col("Priority").unwrap_or(usize::MAX),
            col("Channel").unwrap_or(usize::MAX),
            col("Flags").unwrap_or(usize::MAX),
            col("DistanceCutoff").unwrap_or(usize::MAX),
        );
        let mut entries = BTreeMap::new();
        for r in 1..=max_row {
            let label = cell_str(&doc, c_label, r);
            if label.is_empty() {
                continue;
            }
            let files: Vec<String> = cell_str(&doc, c_files, r)
                .split(',')
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect();
            let pick = |c: usize| -> String {
                if c == usize::MAX {
                    String::new()
                } else {
                    cell_str(&doc, c, r)
                }
            };
            let entry = SoundInfoEntry {
                label: label.clone(),
                files,
                dir_base: cell_str(&doc, c_dir, r),
                volume: pick(c_vol),
                pitch: pick(c_pitch),
                priority: pick(c_prio),
                channel: pick(c_chan),
                flags: pick(c_flags),
                flags_bits: parse_flags(&pick(c_flags)),
                distance_cutoff: pick(c_cut),
            };
            entries.insert(fold_label(&label), entry);
        }
        Ok(Self { entries })
    }

    /// 标签查询（**大小写不敏感**——`fold_label` 单一源；miss=None——
    /// 引擎查表 miss 同形，即 `FUN_6f332c80` 哈希+串双验证不中返 0）。
    pub fn entry(&self, label: &str) -> Option<&SoundInfoEntry> {
        self.entries.get(&fold_label(label))
    }

    /// 条目数（断言面）。
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// 空表判。
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// 标签清单（断言/诊断面；档内原大小写——键为折叠键不外泄）。
    pub fn labels(&self) -> Vec<&str> {
        self.entries.values().map(|e| e.label.as_str()).collect()
    }

    /// 全体条目位域折算值迭代（普查断言面）。
    pub fn flags_bits_iter(&self) -> impl Iterator<Item = u32> + '_ {
        self.entries.values().map(|e| e.flags_bits)
    }
}
