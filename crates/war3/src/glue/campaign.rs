//! Campaign 屏（屏 7）战役表装载、64 位解锁位掩码、难度回写与 3D 背景路径解析（E-0322 C1＋C4）。
//!
//! 证据：E-0322 事实①②（Unicorn 真字节对拍 Q1-E1..E8 / Q2-E1..E3 ＋ 真实 MPQ 语料 Q1-M1..M3 / Q2-M1）：
//! - 配置装载源：`UI\War3Skins.txt` `"CampaignFile_V%d"`（`V0=UI\CampaignStrings.txt`，
//!   `V1=UI\CampaignStrings_exp.txt`）；`Background` 键同走 `"%s_V%d"` 查 `UI\War3Skins.txt`；
//! - `[Index] CampaignList` 含空串分隔符，`FUN_6f2b0110`/`FUN_6f2b0070` 跳过空串按紧凑下标读写；
//! - 64 位战役存档位掩码：`bits 0..=58` 任务解锁（`>=64` 恒 0）、`bit 59 (0x08000000)` Mission0 自动启动、
//!   `bit 60 (0x10000000)` OpenCinematic 已播、`bit 61 (0x20000000)` EndCinematic 列表可见、
//!   `bit 62 (0x40000000)` OpenCinematic 列表可见、`bit 63 (0x80000000)` 战役已解锁；
//! - 新档案初值 `FUN_6f2199e0`：`DefaultOpen!=0 → 0xC8000000_00000001`、`==0 → 0x08000000_00000000`，
//!   存档节名 `FUN_6f215470`（V0=`"Campaign"`、V1=`"Campaign1"`），基础四键 `PlayerName`/`ShowScreen=0`/
//!   `TutorialCleared=0`/`Difficulty=1`；
//! - 难度回写 `FUN_6f2c09e0`：`DAT_6fbe5388` 非空走自定义战役读，空则 `DifficultySelect +0x1f0`
//!   `{0→1, 1→2, 2→3, _→1}` 写回 `"Difficulty"`。

use std::collections::BTreeMap;

use crate::glue::w3f::W3fHeader;

pub use crate::glue::campaign_profile::{
    campaigns_w3p_path, find_first_free_profile_slot, format_mask_i64_decimal,
    parse_mask_i64_decimal, profile_dir_path, profile_slot_name, CampaignProfileIni,
    ProfileWriteError, CAMPAIGNS_W3P_NAME, CAMPAIGNS_W3V_NAME, PROFILE_DIR_MAX_INDEX,
    PROFILE_NEEDDISKSPACE_KEY,
};

/// `CustomCampaign` 点 OK 无选中 `.w3n` 报错 UI 串表键（`0x6f9861dc`，E-0329②）。
pub const NETERROR_NOCAMPAIGNSELECTED_KEY: &str = "NETERROR_NOCAMPAIGNSELECTED";

/// `CustomCampaign` OK 写入全局槽 `[0x6fb69018]` 的自定义战役模式哨兵（`-3` / `0xFFFFFFFD`，E-0329②）。
pub const CUSTOM_CAMPAIGN_SENTINEL: u32 = (-3i32) as u32;

/// `UI\War3Skins.txt` 路径。
pub const WAR3_SKINS_PATH: &str = r"UI\War3Skins.txt";

/// 64 位战役存档位：战役已解锁（`FUN_6f214600` / `FUN_6f2aff10` / `FUN_6f229ce0`）。
pub const BIT_CAMPAIGN_UNLOCKED: u64 = 1u64 << 63;

/// 64 位战役存档位：OpenCinematic 在任务列表可见（`FUN_6f2151f0`）。
pub const BIT_OPEN_CINE_VISIBLE: u64 = 1u64 << 62;

/// 64 位战役存档位：EndCinematic 在任务列表可见（`FUN_6f2148b0`）。
pub const BIT_END_CINE_VISIBLE: u64 = 1u64 << 61;

/// 64 位战役存档位：OpenCinematic 已播放（`FUN_6f215210` / `FUN_6f22ba00`）。
pub const BIT_OPEN_CINE_PLAYED: u64 = 1u64 << 60;

/// 64 位战役存档位：Mission0 自动启动标（`FUN_6f214a00` / `FUN_6f22b540`）。
pub const BIT_MISSION0_AUTOSTART: u64 = 1u64 << 59;

/// `FUN_6f2199e0` 新档案 `DefaultOpen != 0` 初始 64 位掩码（bit63|bit62|bit59|bit0）。
pub const DEFAULT_OPEN_INITIAL_MASK: u64 = 0xC800_0000_0000_0001;

/// `FUN_6f2199e0` 新档案 `DefaultOpen == 0` 初始 64 位掩码（仅 bit59）。
pub const DEFAULT_LOCKED_INITIAL_MASK: u64 = 0x0800_0000_0000_0000;

/// `CCampaignListBoxData` 条目类型（E-0160/E-0191/E-0322①）。
pub const ITEM_TYPE_CAMPAIGN: u32 = 0;
pub const ITEM_TYPE_MISSION_MAP: u32 = 1;
pub const ITEM_TYPE_CINEMATIC: u32 = 3;
pub const ITEM_TYPE_MODEL_CINEMATIC: u32 = 4;
pub const ITEM_TYPE_SEPARATOR: u32 = 6;

/// `FUN_6f2eac70`/`FUN_6f2eb500` 循环上限 `0x80`（128）。
pub const MAX_CAMPAIGN_LIST_ITEMS: usize = 0x80;

/// `UI\War3Skins.txt` 键值查找表（用于 `CampaignFile_V%d` 与 `<Background>_V%d`）。
#[derive(Debug, Clone, Default)]
pub struct War3SkinsLookup {
    entries: BTreeMap<String, String>,
}

impl War3SkinsLookup {
    pub fn parse(text: &str) -> Self {
        let mut entries = BTreeMap::new();
        for raw_line in text.lines() {
            let line = raw_line.trim_start_matches('\u{feff}').trim();
            if line.is_empty() || line.starts_with("//") || line.starts_with('[') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let key = k.trim().to_ascii_lowercase();
                let val = strip_quotes(v.trim()).to_string();
                entries.insert(key, val);
            }
        }
        Self { entries }
    }

    /// 按原版 `"%s_V%d"`（`FUN_6f324ad0`）解析版本化键。
    pub fn resolve_versioned(&self, base_key: &str, version: u32) -> Option<&str> {
        let key = format!("{base_key}_v{version}").to_ascii_lowercase();
        self.entries.get(&key).map(String::as_str)
    }

    /// 查 `CampaignFile_V%d`（`V0 = UI\CampaignStrings.txt`, `V1 = UI\CampaignStrings_exp.txt`）。
    pub fn campaign_file(&self, version: u32) -> Option<&str> {
        self.resolve_versioned("CampaignFile", version)
    }
}

/// 战役过场三元组（`IntroCinematic`/`OpenCinematic`/`EndCinematic`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CampaignCinematicEntry {
    pub header: String,
    pub name: String,
    pub path: String,
}

/// 战役任务条目（`Mission%d`：索引 0..3；索引 3 `default_unlocked != 0` 自动置位）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CampaignMissionEntry {
    pub mission_index: usize,
    pub header: String,
    pub name: String,
    pub path: String,
    pub default_unlocked: bool,
    /// `FUN_6f2eb500`：path 忽略大小写以 `.mdl`/`.mdx` 结尾 → `4`，否则 `1`。
    pub item_type: u32,
}

/// 战役背景雾与环境音配置（`FUN_6f2ce650` Background 段）。
#[derive(Debug, Clone, PartialEq)]
pub struct CampaignBackgroundSpec {
    pub background_key: String,
    pub fog_style: i32,
    pub fog_color_rgba: [u8; 4],
    pub fog_density: f32,
    pub fog_start: f32,
    pub fog_end: f32,
    pub cursor_race: i32,
    pub ambient_sound: String,
}

/// 单个战役节定义（来自 `CampaignStrings.txt` / `CampaignStrings_exp.txt`）。
#[derive(Debug, Clone, PartialEq)]
pub struct CampaignSection {
    pub section_name: String,
    pub compact_index: usize,
    pub header: String,
    pub name: String,
    pub default_open: bool,
    pub background: CampaignBackgroundSpec,
    pub intro_cinematic: Option<CampaignCinematicEntry>,
    pub open_cinematic: Option<CampaignCinematicEntry>,
    pub end_cinematic: Option<CampaignCinematicEntry>,
    pub missions: Vec<CampaignMissionEntry>,
}

/// 解析后的战役目录表（对应 `CCampaignMenu +0x408` PROFILE）。
#[derive(Debug, Clone, Default)]
pub struct CampaignCatalog {
    /// `[Index] CampaignList` 原序全部槽位（含空串视觉分隔符）。
    pub raw_list: Vec<String>,
    /// 跳过空串后的紧凑战役节表（下标 `0..N` 对应 `FUN_6f2b0110`/`FUN_6f2b0070`）。
    pub campaigns: Vec<CampaignSection>,
}

impl CampaignCatalog {
    pub fn parse(text: &str) -> Self {
        let mut sections: BTreeMap<String, BTreeMap<String, Vec<String>>> = BTreeMap::new();
        let mut cur_sec = String::new();
        for raw_line in text.lines() {
            let line = raw_line.trim_start_matches('\u{feff}').trim();
            if line.is_empty() || line.starts_with("//") {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                cur_sec = line[1..line.len() - 1].trim().to_ascii_lowercase();
                sections.entry(cur_sec.clone()).or_default();
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let key = k.trim().to_ascii_lowercase();
                let vals = split_csv_quoted(v.trim());
                sections
                    .entry(cur_sec.clone())
                    .or_default()
                    .insert(key, vals);
            }
        }

        let raw_list = sections
            .get("index")
            .and_then(|m| m.get("campaignlist"))
            .cloned()
            .unwrap_or_default();

        let mut campaigns = Vec::new();
        for entry in &raw_list {
            if entry.is_empty() {
                continue;
            }
            let sec_key = entry.to_ascii_lowercase();
            let Some(kv) = sections.get(&sec_key) else {
                continue;
            };
            let compact_index = campaigns.len();
            let get0 = |k: &str| {
                kv.get(k)
                    .and_then(|v| v.first())
                    .cloned()
                    .unwrap_or_default()
            };
            let default_open = get0("defaultopen").parse::<i32>().unwrap_or(0) != 0;
            let fog_color_rgba = kv
                .get("backgroundfogcolor")
                .map(|v| {
                    let mut c = [0u8; 4];
                    for (i, s) in v.iter().take(4).enumerate() {
                        c[i] = s.parse::<u32>().unwrap_or(0) as u8;
                    }
                    c
                })
                .unwrap_or([255, 0, 0, 0]);
            let background = CampaignBackgroundSpec {
                background_key: get0("background"),
                fog_style: get0("backgroundfogstyle").parse().unwrap_or(0),
                fog_color_rgba,
                fog_density: get0("backgroundfogdensity").parse().unwrap_or(0.0),
                fog_start: get0("backgroundfogstart").parse().unwrap_or(0.0),
                fog_end: get0("backgroundfogend").parse().unwrap_or(0.0),
                cursor_race: get0("cursor").parse().unwrap_or(0),
                ambient_sound: get0("ambientsound"),
            };

            let parse_cine = |k: &str| -> Option<CampaignCinematicEntry> {
                let v = kv.get(k)?;
                if v.len() == 3 && !v[2].is_empty() {
                    Some(CampaignCinematicEntry {
                        header: v[0].clone(),
                        name: v[1].clone(),
                        path: v[2].clone(),
                    })
                } else {
                    None
                }
            };

            let mut missions = Vec::new();
            for mi in 0..=MAX_CAMPAIGN_LIST_ITEMS {
                let mk = format!("mission{mi}");
                let Some(v) = kv.get(&mk) else {
                    break;
                };
                if v.len() < 3 {
                    break;
                }
                let default_unlocked =
                    v.get(3).and_then(|s| s.parse::<i32>().ok()).unwrap_or(0) != 0;
                let item_type = mission_item_type_for_path(&v[2]);
                missions.push(CampaignMissionEntry {
                    mission_index: mi,
                    header: v[0].clone(),
                    name: v[1].clone(),
                    path: v[2].clone(),
                    default_unlocked,
                    item_type,
                });
            }

            campaigns.push(CampaignSection {
                section_name: entry.clone(),
                compact_index,
                header: get0("header"),
                name: get0("name"),
                default_open,
                background,
                intro_cinematic: parse_cine("introcinematic"),
                open_cinematic: parse_cine("opencinematic"),
                end_cinematic: parse_cine("endcinematic"),
                missions,
            });
        }

        Self {
            raw_list,
            campaigns,
        }
    }

    /// `FUN_6f2b0110(compact_idx)`：按紧凑下标取战役节名。
    pub fn section_name(&self, compact_idx: usize) -> Option<&str> {
        self.campaigns
            .get(compact_idx)
            .map(|c| c.section_name.as_str())
    }

    /// `FUN_6f2b0070(section_name)`：忽略大小写反查紧凑下标；空串或未命中返 `0`。
    pub fn find_compact_index(&self, section_name: &str) -> usize {
        if section_name.is_empty() {
            return 0;
        }
        self.campaigns
            .iter()
            .find(|c| c.section_name.eq_ignore_ascii_case(section_name))
            .map(|c| c.compact_index)
            .unwrap_or(0)
    }

    /// `FUN_6f2affd0(compact_idx)`：该战役是否配置非空 `OpenCinematic`。
    pub fn has_open_cinematic(&self, compact_idx: usize) -> bool {
        self.campaigns
            .get(compact_idx)
            .and_then(|c| c.open_cinematic.as_ref())
            .is_some()
    }

    /// `FUN_6f2aff30(compact_idx)`：该战役是否配置非空 `EndCinematic`。
    pub fn has_end_cinematic(&self, compact_idx: usize) -> bool {
        self.campaigns
            .get(compact_idx)
            .and_then(|c| c.end_cinematic.as_ref())
            .is_some()
    }

    /// `FUN_6f2ce650` Background 段：按 `"%s_V%d"` 解析该战役 3D 背景模型路径。
    pub fn resolve_background_model<'a>(
        &self,
        compact_idx: usize,
        version: u32,
        skins: &'a War3SkinsLookup,
    ) -> Option<&'a str> {
        let camp = self.campaigns.get(compact_idx)?;
        if camp.background.background_key.is_empty() {
            return None;
        }
        skins.resolve_versioned(&camp.background.background_key, version)
    }
}

/// `FUN_6f2eb500` 任务条目类型判定：路径尾忽略大小写为 `"mdl"` 或 `"mdx"` 判 `4`，否则 `1`。
pub fn mission_item_type_for_path(path: &str) -> u32 {
    let lower = path.to_ascii_lowercase();
    if lower.ends_with("mdl") || lower.ends_with("mdx") {
        ITEM_TYPE_MODEL_CINEMATIC
    } else {
        ITEM_TYPE_MISSION_MAP
    }
}

/// `FUN_6f215470(version)`：构造战役存档节名（`0 → "Campaign"`, `1 → "Campaign1"`）。
pub fn profile_campaign_section(version: u32) -> String {
    if version == 0 {
        "Campaign".to_string()
    } else {
        format!("Campaign{version:o}")
    }
}

/// 64 位战役存档进度状态机（`FUN_6f2199e0`/`FUN_6f214620`/`FUN_6f229d20`/`FUN_6f2c09e0`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CampaignProgress {
    pub player_name: String,
    pub section_name: String,
    pub show_screen: u32,
    pub tutorial_cleared: u32,
    pub difficulty: u32,
    /// 按紧凑战役下标存储的 64 位解锁/状态掩码。
    pub masks: Vec<u64>,
}

impl CampaignProgress {
    /// `FUN_6f2199e0(player_name)`：按战役目录的 `DefaultOpen` 初始化新档案进度。
    pub fn new_for_profile(
        player_name: impl Into<String>,
        version: u32,
        catalog: &CampaignCatalog,
    ) -> Self {
        let masks = catalog
            .campaigns
            .iter()
            .map(|c| {
                if c.default_open {
                    DEFAULT_OPEN_INITIAL_MASK
                } else {
                    DEFAULT_LOCKED_INITIAL_MASK
                }
            })
            .collect();
        Self {
            player_name: player_name.into(),
            section_name: profile_campaign_section(version),
            show_screen: 0,
            tutorial_cleared: 0,
            difficulty: 1, // NORMAL
            masks,
        }
    }

    #[inline]
    pub fn mask(&self, camp_idx: usize) -> u64 {
        self.masks.get(camp_idx).copied().unwrap_or(0)
    }

    #[inline]
    fn set_bit(&mut self, camp_idx: usize, bit: u64, on: bool) {
        if let Some(m) = self.masks.get_mut(camp_idx) {
            if on {
                *m |= bit;
            } else {
                *m &= !bit;
            }
        }
    }

    /// `FUN_6f214600` / `FUN_6f2aff10`：bit 63 战役是否已解锁。
    pub fn is_campaign_unlocked(&self, camp_idx: usize) -> bool {
        (self.mask(camp_idx) & BIT_CAMPAIGN_UNLOCKED) != 0
    }

    /// `FUN_6f229ce0`：写 bit 63 战役解锁状态。
    pub fn set_campaign_unlocked(&mut self, camp_idx: usize, unlocked: bool) {
        self.set_bit(camp_idx, BIT_CAMPAIGN_UNLOCKED, unlocked);
    }

    /// `FUN_6f2151f0`：bit 62 OpenCinematic 列表可见。
    pub fn is_open_cinematic_visible(&self, camp_idx: usize) -> bool {
        (self.mask(camp_idx) & BIT_OPEN_CINE_VISIBLE) != 0
    }

    /// `FUN_6f2148b0`：bit 61 EndCinematic 列表可见。
    pub fn is_end_cinematic_visible(&self, camp_idx: usize) -> bool {
        (self.mask(camp_idx) & BIT_END_CINE_VISIBLE) != 0
    }

    /// `FUN_6f215210`：bit 60 OpenCinematic 已播放。
    pub fn is_open_cinematic_played(&self, camp_idx: usize) -> bool {
        (self.mask(camp_idx) & BIT_OPEN_CINE_PLAYED) != 0
    }

    /// `FUN_6f22ba00`：写 bit 60 OpenCinematic 已播放标。
    pub fn set_open_cinematic_played(&mut self, camp_idx: usize, played: bool) {
        self.set_bit(camp_idx, BIT_OPEN_CINE_PLAYED, played);
    }

    /// `FUN_6f214a00`：bit 59 Mission0 自动启动标。
    pub fn is_mission0_autostart(&self, camp_idx: usize) -> bool {
        (self.mask(camp_idx) & BIT_MISSION0_AUTOSTART) != 0
    }

    /// `FUN_6f22b540`：写 bit 59 Mission0 自动启动标。
    pub fn set_mission0_autostart(&mut self, camp_idx: usize, auto: bool) {
        self.set_bit(camp_idx, BIT_MISSION0_AUTOSTART, auto);
    }

    /// `FUN_6f214fc0(camp_idx, mission_idx)`：测第 `mission_idx` 位（`>= 64` 恒返 `false`）。
    pub fn is_mission_unlocked(&self, camp_idx: usize, mission_idx: usize) -> bool {
        if mission_idx >= 64 {
            return false;
        }
        (self.mask(camp_idx) & (1u64 << mission_idx)) != 0
    }

    /// `FUN_6f22b930(camp_idx, mission_idx, flag)`：写第 `mission_idx` 位（`>= 64` 无操作）。
    pub fn set_mission_unlocked(&mut self, camp_idx: usize, mission_idx: usize, unlocked: bool) {
        if mission_idx >= 64 {
            return;
        }
        self.set_bit(camp_idx, 1u64 << mission_idx, unlocked);
    }

    /// `FUN_6f2c09e0()`：难度解析与回写。
    /// - `custom_campaign_path` 非空（`DAT_6fbe5388[0] != 0`）：直接返回自定义战役档案难度 `custom_diff`；
    /// - 官方战役：将 `DifficultySelect` 下标 `{0→1, 1→2, 2→3, _→1}` 写回 `self.difficulty` 并返回。
    pub fn resolve_difficulty_and_writeback(
        &mut self,
        custom_campaign_path: Option<&str>,
        popup_idx: usize,
        custom_diff: u32,
    ) -> u32 {
        if let Some(p) = custom_campaign_path {
            if !p.is_empty() {
                return custom_diff;
            }
        }
        let mapped = match popup_idx {
            0 => 1,
            1 => 2,
            2 => 3,
            _ => 1,
        };
        self.difficulty = mapped;
        mapped
    }

    /// `FUN_6f22bcf0(v)`：写 `"TutorialCleared"`。
    pub fn set_tutorial_cleared(&mut self, cleared: bool) {
        self.tutorial_cleared = u32::from(cleared);
    }
}

/// `CampaignListBox` 单条展示项（`CCampaignListBoxData`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CampaignListItem {
    pub item_type: u32,
    pub header: String,
    pub name: String,
    pub target: String,
}

/// 屏 7 两级列表当前视图（`[+0x40c]`: `0 = Campaigns`, `1 = Missions`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CampaignViewMode {
    Campaigns,
    Missions(String),
}

/// `FUN_6f2eac70`：按 `[Index] CampaignList` 原序构建战役列表（含空串分隔符与 bit 63 门）。
pub fn build_campaign_select_items(
    catalog: &CampaignCatalog,
    progress: &CampaignProgress,
) -> Vec<CampaignListItem> {
    let mut items = Vec::new();
    let mut compact_idx = 0usize;
    let total_raw = catalog.raw_list.len();
    for entry in &catalog.raw_list {
        if entry.is_empty() {
            items.push(CampaignListItem {
                item_type: ITEM_TYPE_SEPARATOR,
                header: String::new(),
                name: String::new(),
                target: String::new(),
            });
            continue;
        }
        if let Some(camp) = catalog
            .campaigns
            .iter()
            .find(|c| c.section_name.eq_ignore_ascii_case(entry))
        {
            if progress.is_campaign_unlocked(compact_idx) {
                items.push(CampaignListItem {
                    item_type: ITEM_TYPE_CAMPAIGN,
                    header: camp.header.clone(),
                    name: camp.name.clone(),
                    target: camp.section_name.clone(),
                });
                if compact_idx + 1 != total_raw {
                    items.push(CampaignListItem {
                        item_type: ITEM_TYPE_SEPARATOR,
                        header: String::new(),
                        name: String::new(),
                        target: String::new(),
                    });
                }
                if compact_idx == MAX_CAMPAIGN_LIST_ITEMS {
                    break;
                }
            }
            compact_idx += 1;
        }
    }
    items
}

/// `FUN_6f2eb500(section)`：构建指定战役的任务列表，并按 `Mission%d` 第 4 值自动置位解锁。
pub fn build_mission_select_items(
    catalog: &CampaignCatalog,
    progress: &mut CampaignProgress,
    section_name: &str,
) -> Option<(String, String, Vec<CampaignListItem>)> {
    let camp = catalog
        .campaigns
        .iter()
        .find(|c| c.section_name.eq_ignore_ascii_case(section_name))?;
    let cidx = camp.compact_index;
    let mut items = Vec::new();

    if let Some(intro) = &camp.intro_cinematic {
        items.push(CampaignListItem {
            item_type: ITEM_TYPE_CINEMATIC,
            header: intro.header.clone(),
            name: intro.name.clone(),
            target: intro.path.clone(),
        });
        items.push(CampaignListItem {
            item_type: ITEM_TYPE_SEPARATOR,
            header: String::new(),
            name: String::new(),
            target: String::new(),
        });
    }

    if let Some(open) = &camp.open_cinematic {
        if progress.is_open_cinematic_visible(cidx) {
            items.push(CampaignListItem {
                item_type: ITEM_TYPE_CINEMATIC,
                header: open.header.clone(),
                name: open.name.clone(),
                target: open.path.clone(),
            });
        }
    }

    for m in &camp.missions {
        let unlocked = if m.default_unlocked {
            if !progress.is_mission_unlocked(cidx, m.mission_index) {
                progress.set_mission_unlocked(cidx, m.mission_index, true);
            }
            true
        } else {
            progress.is_mission_unlocked(cidx, m.mission_index)
        };
        if unlocked {
            items.push(CampaignListItem {
                item_type: m.item_type,
                header: m.header.clone(),
                name: m.name.clone(),
                target: m.path.clone(),
            });
        }
    }

    if let Some(end) = &camp.end_cinematic {
        if progress.is_end_cinematic_visible(cidx) {
            items.push(CampaignListItem {
                item_type: ITEM_TYPE_CINEMATIC,
                header: end.header.clone(),
                name: end.name.clone(),
                target: end.path.clone(),
            });
        }
    }

    Some((camp.header.clone(), camp.name.clone(), items))
}

/// `FUN_6f20e230` 去 `.w3n` 扩展名取 basename stem：从尾寻 `.` 遇 `\`/`/` 止（E-0329②）。
pub fn w3n_stem(path: &str) -> &str {
    let fname = path.rsplit(['\\', '/']).next().unwrap_or(path);
    match fname.rfind('.') {
        Some(dot) => &fname[..dot],
        None => fname,
    }
}

/// `FUN_6f20e230` 构造自定义战役 64 位进度归属键：`"%s_%s"`（`profile_name + "_" + w3n_stem`，E-0329②）。
pub fn custom_campaign_progress_key(profile_name: &str, w3n_path: &str) -> String {
    format!("{}_{}", profile_name, w3n_stem(w3n_path))
}

/// 单个自定义战役（`.w3n`）的 64 位进度与版本/难度条目（`FUN_6f20e230`/`FUN_6f229da0`/`FUN_6f22b4a0`，E-0329②）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomCampaignProgressEntry {
    pub save_count: u32,
    pub difficulty: u32,
    pub mask: u64,
}

impl Default for CustomCampaignProgressEntry {
    fn default() -> Self {
        Self {
            save_count: 0,
            difficulty: 1,
            mask: 0,
        }
    }
}

impl CustomCampaignProgressEntry {
    /// `FUN_6f214490(btn_idx)`：检测自定义战役第 `btn_idx` 项任务按钮解锁位（`>= 64` 恒返 `false`）。
    pub fn is_button_unlocked(&self, btn_idx: usize) -> bool {
        if btn_idx >= 64 {
            return false;
        }
        (self.mask & (1u64 << btn_idx)) != 0
    }

    /// 置/清自定义战役第 `btn_idx` 项任务按钮解锁位（`>= 64` 无操作）。
    pub fn set_button_unlocked(&mut self, btn_idx: usize, unlocked: bool) {
        if btn_idx >= 64 {
            return;
        }
        let bit = 1u64 << btn_idx;
        if unlocked {
            self.mask |= bit;
        } else {
            self.mask &= !bit;
        }
    }
}

/// `FUN_6f2eae90(&DAT_6fbe5388)`：从 `.w3f` 按钮数组与自定义战役进度构造屏 7 任务列表（E-0329②）。
///
/// 对 `w3f.buttons` 逐项判定 `progress.is_button_unlocked(idx) || (btn.is_visible_initially & 1) != 0`，
/// 满足者以 `ITEM_TYPE_MISSION_MAP (type = 1)` 构造 `{chapter, title, map_filename}` 插入列表。
pub fn build_custom_campaign_mission_items(
    w3f: &W3fHeader,
    progress: &CustomCampaignProgressEntry,
) -> Vec<CampaignListItem> {
    let mut items = Vec::new();
    for (idx, btn) in w3f.buttons.iter().enumerate() {
        let visible = progress.is_button_unlocked(idx) || (btn.is_visible_initially & 1) != 0;
        if visible {
            items.push(CampaignListItem {
                item_type: ITEM_TYPE_MISSION_MAP,
                header: btn.chapter.clone(),
                name: btn.title.clone(),
                target: btn.map_filename.clone(),
            });
        }
    }
    items
}

/// 屏 7 Cancel 返回路由分叉公式（E-0123③＋E-0329②）：`(DAT_6fbe5388[0] != 0) * 2 + 4`。
///
/// - 自定义战役路径非空 → 返 **屏 6（`CustomCampaign`）**；
/// - 官方战役（路径空）→ 返 **屏 4（`SinglePlayer`）**。
pub fn campaign_cancel_target(custom_campaign_path: Option<&str>) -> u8 {
    let has_custom = custom_campaign_path.is_some_and(|s| !s.is_empty());
    u8::from(has_custom) * 2 + 4
}

fn strip_quotes(s: &str) -> &str {
    s.strip_prefix('"')
        .and_then(|t| t.strip_suffix('"'))
        .unwrap_or(s)
}

fn split_csv_quoted(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    for ch in s.chars() {
        match ch {
            '"' => in_quotes = !in_quotes,
            ',' if !in_quotes => {
                out.push(cur.trim().to_string());
                cur.clear();
            }
            _ => cur.push(ch),
        }
    }
    out.push(cur.trim().to_string());
    out
}
