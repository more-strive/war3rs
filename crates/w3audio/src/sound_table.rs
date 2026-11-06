//! 声音表（A3a）：`UI\SoundInfo\UnitAckSounds.slk` → 单位语音条目表。
//!
//! 这是 A3「事件接线」的**前置数据面**：引擎要知道「这只兵被打死该放哪个
//! 文件」，得先有一张「声音名 → 文件名列表 + 播放参数」的表。原版把这张表
//! 放在 `UI\SoundInfo\` 目录下，本模块只吃 SLK 字节（MPQ 抽取仍在 `w3cli`，
//! 与 [`crate::wav`]/[`crate::mp3`] 同一套纪律）。
//!
//! # 语料事实（四档级联，War3Patch 版 1 155 行，2026-11-06 实测）
//!
//! - **15 列**：`SoundName`（行键）/`FileNames`/`DirectoryBase`/`Volume`/
//!   `Pitch`/`PitchVariance`/`Priority`/`Channel`/`Flags`/`MinDistance`/
//!   `MaxDistance`/`DistanceCutoff`/`EAXFlags`/`InBeta`/`version`。
//! - **行名 100% = `<基名><后缀>`，后缀只 6 种**（合计 1 154 行）：
//!   `What` 302（选中应答）/`Yes` 204（命令确认）/`YesAttack` 192（攻击确认）/
//!   `Ready` 166（训练完成）/`Pissed` 155（连点）/`Warcry` 135（战吼）。
//!   基名 **303** 个，唯一不归属的是 `SheepRandomSounds`（绵羊环境音，
//!   本来就是「一条独立声音」而非某单位的某个事件）。
//! - **没有 `Death` 后缀**：单位死亡声不走这张表（走 `AnimSounds.slk` +
//!   `UnitCombatSounds.slk` 的动画→声音映射，另刀）。别在这里找死亡音。
//! - `Flags` 词汇只有 4 个：`WANT3D`/`NODUPEUSERNAMES`/`CHANNELFULLPREEMPT`/
//!   `RANDOMPITCH`（原文另存 [`SoundEntry::flags_text`]，出现新旗标不丢信息）。
//! - 3 150 条文件引用里 **1 条数据笔误**：`FrostWyrmPissed` 行写成
//!   `FrostwyrmPissed5,wav`（逗号当点）——按逗号切就拆出 `FrostwyrmPissed5`
//!   与 `wav` 两个非文件名 token。不静默修，[`SoundEntry::malformed_files`]
//!   如实报出，由调用方决定是否按「逗号→点」兜底（见 tests 的真语料锁）。
//!
//! # 为什么后缀表是「数据推导」而非写死猜测
//!
//! 事件后缀本身是原版约定，但**哪 6 种**必须由语料说话：本模块只内置一份
//! 候选后缀表（[`SoundEvent::ALL`]），行名归属不上时进
//! [`SoundTable::unclassified`]，由真语料锁把「恰好 1 条」钉住——若哪天出现
//! 第 7 种后缀，锁会失败并点名，而不是被静默吞进某个基名。

use std::collections::BTreeMap;

use w3formats::slk::{Cell, Slk};

/// 表在 MPQ 里的路径（`w3cli` 抽取用；本模块只吃字节）
pub const SLK_PATH: &str = "UI\\SoundInfo\\UnitAckSounds.slk";

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("SLK 解析失败：{0}")]
    Slk(#[from] w3formats::FormatError),
    #[error("{path} 缺表头列 `{column}`")]
    MissingColumn {
        path: &'static str,
        column: &'static str,
    },
    #[error("声音表 {path} 的 `{row}` 行 `{column}` 不是数：{text}")]
    BadNumber {
        path: &'static str,
        row: String,
        column: &'static str,
        text: String,
    },
    #[error("{path} 没有数据行")]
    Empty { path: &'static str },
}

/// `Flags` 列的已知旗标位（语料只出现这 4 个）
///
/// 语义按原版播放器口径：`WANT3D` = 走 3D 声源（需要坐标，纯 2D 声不放）；
/// `NODUPEUSERNAMES` = 同名不重复播放；`CHANNELFULLPREEMPT` = 通道满时抢断；
/// `RANDOMPITCH` = 播放时按 [`SoundEntry::pitch_variance`] 随机化音高。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SoundFlags(u8);

impl SoundFlags {
    pub const WANT_3D: SoundFlags = SoundFlags(1 << 0);
    pub const NO_DUPE_USER_NAMES: SoundFlags = SoundFlags(1 << 1);
    pub const CHANNEL_FULL_PREEMPT: SoundFlags = SoundFlags(1 << 2);
    pub const RANDOM_PITCH: SoundFlags = SoundFlags(1 << 3);

    /// 空集（该行 `Flags` 为 `_`/空）
    pub const NONE: SoundFlags = SoundFlags(0);

    /// 位值（诊断/序列化用）
    pub fn bits(self) -> u8 {
        self.0
    }

    pub fn contains(self, other: SoundFlags) -> bool {
        self.0 & other.0 == other.0
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// 逗号分隔的旗标串 → 位集。未知旗标**忽略位**（原文由调用方另存）。
    pub fn from_text(text: &str) -> SoundFlags {
        let mut flags = SoundFlags::NONE;
        for token in text.split(',') {
            flags.0 |= match token.trim() {
                "WANT3D" => SoundFlags::WANT_3D.0,
                "NODUPEUSERNAMES" => SoundFlags::NO_DUPE_USER_NAMES.0,
                "CHANNELFULLPREEMPT" => SoundFlags::CHANNEL_FULL_PREEMPT.0,
                "RANDOMPITCH" => SoundFlags::RANDOM_PITCH.0,
                _ => 0,
            };
        }
        flags
    }
}

/// 单位语音事件 = 行名的后缀（语料实测只有这 6 种，见模块头）
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SoundEvent {
    /// 选中应答（「什么事？」）
    What,
    /// 命令确认（「马上」）
    Yes,
    /// 攻击确认（「为了洛丹伦！」）
    YesAttack,
    /// 训练/建造完成
    Ready,
    /// 连续点击（不耐烦台词）
    Pissed,
    /// 战吼（攻击起手/死亡前的吼声）
    Warcry,
}

impl SoundEvent {
    /// 全部候选后缀，**按长度降序**（`YesAttack` 必须先于 `Yes` 匹配，
    /// 否则 `FootmanYesAttack` 会被切成基名 `FootmanYes` + 事件 `Attack`）
    pub const ALL: [(SoundEvent, &'static str); 6] = [
        (SoundEvent::YesAttack, "YesAttack"),
        (SoundEvent::Warcry, "Warcry"),
        (SoundEvent::Pissed, "Pissed"),
        (SoundEvent::Ready, "Ready"),
        (SoundEvent::What, "What"),
        (SoundEvent::Yes, "Yes"),
    ];

    /// 本事件的行名后缀
    pub fn suffix(self) -> &'static str {
        match self {
            SoundEvent::What => "What",
            SoundEvent::Yes => "Yes",
            SoundEvent::YesAttack => "YesAttack",
            SoundEvent::Ready => "Ready",
            SoundEvent::Pissed => "Pissed",
            SoundEvent::Warcry => "Warcry",
        }
    }

    /// 后缀 → 事件（`None` = 不是已知事件后缀）
    pub fn from_suffix(suffix: &str) -> Option<SoundEvent> {
        SoundEvent::ALL
            .iter()
            .find(|(_, s)| *s == suffix)
            .map(|(e, _)| *e)
    }
}

/// 把行名切成（基名, 事件）。后缀按 [`SoundEvent::ALL`] 的降序试，
/// 都不匹配时基名 = 原名、事件 = `None`。
pub fn split_name(name: &str) -> (&str, Option<SoundEvent>) {
    for (event, suffix) in SoundEvent::ALL {
        if let Some(base) = name.strip_suffix(suffix) {
            if !base.is_empty() {
                return (base, Some(event));
            }
        }
    }
    (name, None)
}

/// 一条声音记录（`UnitAckSounds.slk` 的一行）
#[derive(Debug, Clone, PartialEq)]
pub struct SoundEntry {
    /// 行键 = 表里的 `SoundName`，形如 `FootmanWhat`
    pub name: String,
    /// 文件名列表（`FileNames` 按逗号切；**不修正笔误**，见模块头）
    pub files: Vec<String>,
    /// 目录前缀（原版多半以 `\` 结尾，拼接时直接相接）
    pub directory_base: String,
    /// 播放音量（0–127 量级，原版按设备音量再缩放）
    pub volume: i32,
    /// 基准音高倍数
    pub pitch: f64,
    /// 音高随机幅度（`RANDOMPITCH` 时按 ±variance 抖）
    pub pitch_variance: f64,
    /// 优先级（通道抢断用，越大越优先）
    pub priority: i32,
    /// 通道号（原版口径未定档，按原文记）
    pub channel: i32,
    /// `Flags` 位集（未知旗标被忽略，原文见 [`Self::flags_text`]）
    pub flags: SoundFlags,
    /// `Flags` 原文（前向兼容：出现新旗标时调用方仍看得到）
    pub flags_text: String,
    /// 3D 衰减起点
    pub min_distance: f64,
    /// 3D 衰减终点
    pub max_distance: f64,
    /// 超过此距离直接静音
    pub distance_cutoff: f64,
    /// `EAXFlags`（环境预设名；`_`/空 → `None`）
    pub eax_flags: Option<String>,
    /// `InBeta`（表内元数据，语料恒 0）
    pub in_beta: i32,
    /// `version`（表内元数据，语料恒 0）
    pub version: i32,
}

impl SoundEntry {
    /// 基名（去掉事件后缀；不归属时为原名本身）
    pub fn base(&self) -> &str {
        split_name(&self.name).0
    }

    /// 本行对应的事件（见 [`split_name`]）
    pub fn event(&self) -> Option<SoundEvent> {
        split_name(&self.name).1
    }

    /// 完整 MPQ 路径（`DirectoryBase` + 文件名，逐条；含笔误 token）
    ///
    /// **目录不总是以 `\` 结尾**：1 155 行里 29 行的 `DirectoryBase` 省了尾
    /// 分隔符（全部集中在 Tinker/Firelord/Alchemist/LavaSpawn/Clockwerk 与
    /// 三个复活节彩蛋小动物），1 行（`PocketFactoryWhat`）反而**多了前导
    /// 反斜杠**。直连拼会拼出 `Units\Creeps\HeroTinkerHeroTinkerWhat1.wav`
    /// 这种鬼路径——拼接必须自己补/剪分隔符，否则整组语音会被误判成
    /// 「素材缺席」。
    pub fn file_path(&self, file: &str) -> String {
        let dir = self.directory_base.trim_start_matches('\\');
        if dir.is_empty() {
            return file.to_string();
        }
        let mut out = String::with_capacity(dir.len() + 1 + file.len());
        out.push_str(dir);
        if !dir.ends_with('\\') {
            out.push('\\');
        }
        out.push_str(file);
        out
    }

    /// 全部完整路径（[`Self::file_path`] 的批量形）
    pub fn paths(&self) -> impl Iterator<Item = String> + '_ {
        self.files.iter().map(|f| self.file_path(f))
    }

    /// 不像文件名的 token（无扩展名 / 扩展名不是 2–4 位字母数字）
    ///
    /// 语料里恰好 1 行（`FrostWyrmPissed` 的 `FrostwyrmPissed5,wav`）。
    pub fn malformed_files(&self) -> impl Iterator<Item = &str> + '_ {
        self.files.iter().map(String::as_str).filter(|f| {
            !matches!(f.rsplit_once('.'), Some((stem, ext))
                if !stem.is_empty()
                    && (2..=4).contains(&ext.len())
                    && ext.chars().all(|c| c.is_ascii_alphanumeric()))
        })
    }

    /// 是否带 3D 声源旗标（走距离衰减/声道占比的前提）
    pub fn is_3d(&self) -> bool {
        self.flags.contains(SoundFlags::WANT_3D)
    }
}

/// 一张声音表（行键 → 条目）
#[derive(Debug, Clone, Default)]
pub struct SoundTable {
    entries: BTreeMap<String, SoundEntry>,
    /// 小写行名 → 规范行名（**大小写不敏感查找的索引**，见 [`SoundTable::get_ci`]）
    lower_index: BTreeMap<String, String>,
}

impl SoundTable {
    /// 从 SLK 字节解析（列名以表头为准，不按列号硬编码）
    pub fn from_slk(data: &[u8]) -> Result<SoundTable, Error> {
        SoundTable::from_slk_at(SLK_PATH, data)
    }

    /// 同 schema 的其它声音表（`UnitCombatSounds.slk`）也用这条管线——
    /// 错误信息带**实际**路径，别让战斗表的报错指着 UnitAckSounds
    pub fn from_slk_at(path: &'static str, data: &[u8]) -> Result<SoundTable, Error> {
        let slk = Slk::parse(data)?;
        let headers: Vec<String> = slk.header().into_iter().map(|(_, n)| n).collect();
        // 只强校验行键列：值列缺失按「全表同一默认」处理（防御未来裁剪版表）
        if !headers.iter().any(|h| h == "SoundName") {
            return Err(Error::MissingColumn {
                path,
                column: "SoundName",
            });
        }
        let mut table = SoundTable::default();
        for (name, row) in slk.by_key() {
            // 小写索引：先到者为准（同表里只差大小写的两个行名不存在，防御性约定）
            table
                .lower_index
                .entry(name.to_lowercase())
                .or_insert_with(|| name.clone());
            table
                .entries
                .insert(name.clone(), SoundEntry::from_row(path, name, &row)?);
        }
        if table.entries.is_empty() {
            return Err(Error::Empty { path });
        }
        Ok(table)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// 按行名精确查（`FootmanWhat`）
    pub fn get(&self, name: &str) -> Option<&SoundEntry> {
        self.entries.get(name)
    }

    /// 按（基名, 事件）查——引擎事件接线的正门
    pub fn get_event(&self, base: &str, event: SoundEvent) -> Option<&SoundEntry> {
        self.get(&format!("{base}{}", event.suffix()))
    }

    /// 大小写不敏感查行（精确命中优先）
    ///
    /// **语料需要它**：`unitUI.slk` 的 `unitSound` 与 `UnitAckSounds` 的行键
    /// 大小写并不一致——`AltarofKings`/`AltarOfKings`、`WolfRider`/`Wolfrider`、
    /// `murloc`/`Murloc`、`Pitlord`/`PitLord` 等 **19 个声音集**只差大小写。
    /// 按精确查会把这 19 组（含狼骑、憎恶、树妖这类真会说话的单位）当成
    /// 「没有语音」，是 A3b 实测抓到的真坑，不是假想。
    pub fn get_ci(&self, name: &str) -> Option<&SoundEntry> {
        if let Some(hit) = self.get(name) {
            return Some(hit);
        }
        let canonical = self.lower_index.get(&name.to_lowercase())?;
        self.get(canonical)
    }

    /// 大小写不敏感的事件查（`unitSound` 绑定的正门）
    pub fn get_event_ci(&self, base: &str, event: SoundEvent) -> Option<&SoundEntry> {
        self.get_ci(&format!("{base}{}", event.suffix()))
    }

    /// 大小写不敏感的「某基名下有哪些事件」
    pub fn events_ci(&self, base: &str) -> Vec<(SoundEvent, &SoundEntry)> {
        let mut out: Vec<(SoundEvent, &SoundEntry)> = SoundEvent::ALL
            .iter()
            .filter_map(|(event, _)| self.get_event_ci(base, *event).map(|e| (*event, e)))
            .collect();
        out.sort_by_key(|(event, _)| *event);
        out
    }

    /// 全部条目（行名升序，确定性输出）
    pub fn iter(&self) -> impl Iterator<Item = &SoundEntry> {
        self.entries.values()
    }

    /// 某基名下实际存在的事件（升序；缺的事件不出现）
    pub fn events(&self, base: &str) -> Vec<(SoundEvent, &SoundEntry)> {
        let mut out: Vec<(SoundEvent, &SoundEntry)> = SoundEvent::ALL
            .iter()
            .filter_map(|(event, _)| self.get_event(base, *event).map(|entry| (*event, entry)))
            .collect();
        out.sort_by_key(|(event, _)| *event);
        out
    }

    /// 全部基名 → 可用事件（原版 303 个基名）
    pub fn bases(&self) -> BTreeMap<&str, Vec<SoundEvent>> {
        let mut out: BTreeMap<&str, Vec<SoundEvent>> = BTreeMap::new();
        for entry in self.iter() {
            let (base, event) = split_name(&entry.name);
            let slot = out.entry(base).or_default();
            if let Some(event) = event {
                slot.push(event);
            }
        }
        for events in out.values_mut() {
            events.sort();
        }
        out
    }

    /// 后缀不归属任何 [`SoundEvent`] 的行（语料恰好 1 条：`SheepRandomSounds`）
    pub fn unclassified(&self) -> Vec<&SoundEntry> {
        self.iter().filter(|e| e.event().is_none()).collect()
    }

    /// 文件引用总数（含笔误 token）
    pub fn total_files(&self) -> usize {
        self.entries.values().map(|e| e.files.len()).sum()
    }
}

impl SoundEntry {
    fn from_row(
        path: &'static str,
        name: String,
        row: &BTreeMap<String, Cell>,
    ) -> Result<SoundEntry, Error> {
        let text = |column: &'static str| -> Option<String> {
            row.get(column).map(|cell| cell.as_str().to_string())
        };
        let num = |column: &'static str, default: f64| -> Result<f64, Error> {
            match row.get(column) {
                // `_` 注释格 parse 不存，故缺格 = 默认值
                None => Ok(default),
                Some(cell) => cell.as_f64().ok_or_else(|| Error::BadNumber {
                    path,
                    row: name.clone(),
                    column,
                    text: cell.as_str().to_string(),
                }),
            }
        };

        let files = text("FileNames")
            .map(|s| {
                s.split(',')
                    .map(str::trim)
                    .filter(|t| !t.is_empty())
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let flags_text = text("Flags").unwrap_or_default();
        let eax_flags = text("EAXFlags").filter(|s| !s.is_empty());
        // 数值列先取完（闭包借用 `name` 报错时给行名，故 move 名字放在最后）
        let volume = num("Volume", 127.0)? as i32;
        let pitch = num("Pitch", 1.0)?;
        let pitch_variance = num("PitchVariance", 0.0)?;
        let priority = num("Priority", 0.0)? as i32;
        let channel = num("Channel", 0.0)? as i32;
        let min_distance = num("MinDistance", 0.0)?;
        let max_distance = num("MaxDistance", 0.0)?;
        let distance_cutoff = num("DistanceCutoff", 0.0)?;
        let in_beta = num("InBeta", 0.0)? as i32;
        let version = num("version", 0.0)? as i32;

        Ok(SoundEntry {
            name,
            files,
            directory_base: text("DirectoryBase").unwrap_or_default(),
            volume,
            pitch,
            pitch_variance,
            priority,
            channel,
            flags: SoundFlags::from_text(&flags_text),
            flags_text,
            min_distance,
            max_distance,
            distance_cutoff,
            eax_flags,
            in_beta,
            version,
        })
    }
}

#[cfg(test)]
mod tests;
