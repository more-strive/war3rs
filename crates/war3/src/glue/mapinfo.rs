//! Skirmish 地图列表行渲染（`CMapListBoxItem`）与地图信息面板（`CMapInfoPane`）（E-0317 契约 C2–C4，2026-12-02 M18）。
//!
//! 纯消费零新取证——全部与 `probe_e0317_maplist_ui_emu.py` 38/38 Unicorn 真字节对拍一致：
//! - **C2 `CMapListBoxItem`**：7 项行图标表（`0x6f9757fc`）、玩家数角标（仅 `type∈{0,1}`）、
//!   选中底框 `0x990000ff`（`DAT_6fb68ec0`）、四色字色（普通 `0xffffffff`／聚焦选中 `0xffffcc00`／
//!   上级目录 `0xffaaaaaa`／版本不符 `0xff666666`）、文本可用宽 `row_w - icon_w - 0.015f`；
//! - **C3 行命中**：`hit_test_row` 按行距 `0.02f`（E-0169⑦）与首可见行（E-0277④）映射点击行号；
//! - **C4 `CMapInfoPane`**：`SetMapPath`（200ms 防抖 `0xc8`）/`Tick`/`Clear`/`LoadMapInfo`
//!   （复用 `mapload::w3i::parse_w3i_info` 解析 `.w3i`；无档/失败回退 5 项 `UNKNOWNMAP_*`＋裸文件名；
//!   `MaxPlayersIcon`×3 `0x6f97b948`、`AuthIcon`×4 `0x6f97b954`）。

use std::collections::HashMap;

/// `CMapInfoPane` 布局写方纯数据面（E-0331 增补节逐句转录）。
pub mod layout_e0331;

use crate::glue::maplist::{
    MapEntry, ENTRY_TYPE_MAP, ENTRY_TYPE_MAP_UMS, ENTRY_TYPE_PARENT_DIR, ROW_ICON_TEXT_PAD_UI,
};
use crate::mapload::w3i::{parse_w3i_info, W3I_SEGMENTS_FULL};

/// `CMapInfoPane` 运行态 WorldEdit 配置档列表（E-0321③，`0x6fb6a310..0x6fb6a4d0` 中 `flag==1` 的 3 项）。
pub const WORLDEDIT_RUNTIME_CONFIG_FILES: [&str; 3] = [
    r"UI\MiscData.txt",
    r"UI\WorldEditData.txt",
    r"UI\WorldEditGameStrings.txt",
];

/// `MinimapImage` 隐藏或加载失败时的占位贴图路径（`0x6f975d14`，E-0321③ `FUN_6f29c760`）。
pub const MINIMAP_UNKNOWN_TEX: &str = r"UI\Widgets\Glues\Minimap-Unknown.blp";

/// `.w3i` 隐藏小地图预览旗标（`flags & 1 != 0`，E-0321③ `FUN_6f294f60` `[ebp-0x3444] & 1`）。
pub const MAP_FLAG_HIDE_MINIMAP: u32 = 0x1;

/// `MinimapImage` 预览加载文件候选优先级（`FUN_6f6e90d0("war3map", …)`；E-0321③＋E-0252⑤）：
/// Preview 支 `war3map`+`Preview.tga`（`0x6fa56d7c`）先于 Map 支 `war3map`+`Map.tga`（`0x6fa56d74`）；
/// 两支共用装载器 `FUN_6f6fe6d0` 的后缀循环表 `0x6fa53854 = {".tga", ".blp"}` ⇒ 档内 `.tga` 先试、
/// `.blp` 后试（E-0252⑤2/⑤3「引擎读取序定谳：`war3mapMap.tga` 先试 → `war3mapMap.blp` 后试」）。
///
/// **2026-12-08 R126 勘正**：旧承载把 `war3mapMap.blp` 排在 `war3mapMap.tga` 之前，与后缀循环序相反。
pub const MINIMAP_PREVIEW_CANDIDATES: [&str; 4] = [
    "war3mapPreview.tga",
    "war3mapPreview.blp",
    "war3mapMap.tga",
    "war3mapMap.blp",
];

/// Map 底图候选条目名前缀（`war3mapMap.*`；`FUN_6f6e90d0` Map 支）。
pub const MINIMAP_MAP_ENTRY_PREFIX: &str = "war3mapMap";

/// `war3map.mmp` 叠加条件（E-0252⑤1 链序＋E-0321③ 3）：`FUN_6f6ee3d0` 只挂在 Preview 支的失败回退族
/// （`FUN_6f6f0640 → FUN_6f6ef6b0 → FUN_6f6ee3d0`）内 ⇒ **只有 Map 底图叠 `.mmp`**，Preview 命中不叠
/// （预览图自带图标）。支旗==0 的 `FUN_6f6fe6d0` 直通支（世界装载 `FUN_6f76dbb0`）不在 `MinimapImage` 面。
pub fn minimap_entry_overlays_mmp(entry: &str) -> bool {
    entry
        .get(..MINIMAP_MAP_ENTRY_PREFIX.len())
        .is_some_and(|p| p.eq_ignore_ascii_case(MINIMAP_MAP_ENTRY_PREFIX))
}

/// `MinimapImage` 预览解析结果（`FUN_6f294f60`→`FUN_6f76e450`→`FUN_6f6e90d0`→`FUN_6f29c760`；E-0321③）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum MinimapPreviewSource {
    /// `path == None`：`FUN_6f0a3a10(0, -1, 0)` 清空贴图。
    #[default]
    Cleared,
    /// `MAP_HIDE_MINIMAP(flags&1)` / `force_unknown` / 归档内无预览：落 `MINIMAP_UNKNOWN_TEX`。
    UnknownPlaceholder,
    /// 命中地图归档内预览条目的文件名（按 `MINIMAP_PREVIEW_CANDIDATES` 优先级）。
    MapArchiveEntry(&'static str),
}

impl MinimapPreviewSource {
    /// 当解析结果为占位图时返回静态贴图路径；归档内条目由调用方从地图 MPQ 解码。
    pub fn placeholder_tex(&self) -> Option<&'static str> {
        match self {
            Self::UnknownPlaceholder => Some(MINIMAP_UNKNOWN_TEX),
            Self::Cleared | Self::MapArchiveEntry(_) => None,
        }
    }
}

/// 按 E-0321③ 优先级解析 `MinimapImage` 预览源（`FUN_6f294f60`→`FUN_6f6e90d0`→`FUN_6f29c760`）。
pub fn resolve_minimap_preview(
    path: Option<&str>,
    w3i_flags: Option<u32>,
    force_unknown: bool,
    has_entry: &dyn Fn(&str) -> bool,
) -> MinimapPreviewSource {
    let Some(p) = path else {
        return MinimapPreviewSource::Cleared;
    };
    if p.is_empty() || force_unknown {
        return MinimapPreviewSource::UnknownPlaceholder;
    }
    if w3i_flags.is_some_and(|f| (f & MAP_FLAG_HIDE_MINIMAP) != 0) {
        return MinimapPreviewSource::UnknownPlaceholder;
    }
    for &cand in &MINIMAP_PREVIEW_CANDIDATES {
        if has_entry(cand) {
            return MinimapPreviewSource::MapArchiveEntry(cand);
        }
    }
    MinimapPreviewSource::UnknownPlaceholder
}

/// `UI\WorldEditData.txt`（`[MapSizes]`/`[TileSets]`）＋`UI\WorldEditGameStrings.txt`（`WESTRING_*` 展开）
/// 真实配置查找表（E-0321③：`FUN_6f701fe0` / `FUN_6f702230` / `FUN_6f7002c0`）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WorldEditLookupTable {
    /// `[MapSizes]` 按 `Size00..Size{NumSizes-1}` 顺序存储 `(area_threshold, resolved_label)`。
    pub map_sizes: Vec<(u32, String)>,
    /// `[TileSets]` 按大写单字符 ASCII 键存储展开后的地貌名称。
    pub tilesets: HashMap<u8, String>,
    /// `WESTRING_UNKNOWN` 展开值（缺省保留键名 `"WESTRING_UNKNOWN"`）。
    pub unknown_label: String,
    /// `[WorldEditArt]` 键 → 贴图名（键统一小写；值原样，后缀补全由
    /// [`crate::glue::mmp::art_texture_candidates`] 承载）。E-0329 Q4-S2 五键即在本节
    /// （`0x6fa56d64`；本机语料解析：仅 `UI\WorldEditData.txt` 含本节）。
    pub world_edit_art: HashMap<String, String>,
}

impl WorldEditLookupTable {
    /// 解析 `UI\WorldEditData.txt` 与 `UI\WorldEditGameStrings.txt` 原始文本。
    pub fn parse(world_edit_data: &str, world_edit_game_strings: &str) -> Self {
        let mut strings: HashMap<String, String> = HashMap::new();
        for raw_line in world_edit_game_strings.lines() {
            let line = raw_line.trim_start_matches('\u{feff}').trim();
            if line.is_empty() || line.starts_with("//") || line.starts_with('[') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let key = k.trim();
                let val = strip_quotes(v.trim());
                if !key.is_empty() {
                    strings.insert(key.to_string(), val.to_string());
                }
            }
        }

        let expand = |raw: &str| -> String {
            let k = strip_quotes(raw.trim());
            strings.get(k).cloned().unwrap_or_else(|| k.to_string())
        };

        let mut section = String::new();
        let mut num_sizes: Option<usize> = None;
        let mut size_entries: HashMap<usize, (u32, String)> = HashMap::new();
        let mut tilesets: HashMap<u8, String> = HashMap::new();
        let mut world_edit_art: HashMap<String, String> = HashMap::new();

        for raw_line in world_edit_data.lines() {
            let line = raw_line.trim_start_matches('\u{feff}').trim();
            if line.is_empty() || line.starts_with("//") {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                section = line[1..line.len() - 1].trim().to_ascii_lowercase();
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let key = k.trim();
            let val = v.trim();
            match section.as_str() {
                "mapsizes" => {
                    if key.eq_ignore_ascii_case("NumSizes") {
                        if let Ok(n) = val.split(',').next().unwrap_or("").trim().parse::<usize>() {
                            num_sizes = Some(n);
                        }
                    } else if let Some(rest) = key
                        .strip_prefix("Size")
                        .or_else(|| key.strip_prefix("size"))
                    {
                        if let Ok(idx) = rest.parse::<usize>() {
                            let mut parts = val.splitn(2, ',');
                            let thresh = parts
                                .next()
                                .and_then(|s| s.trim().parse::<u32>().ok())
                                .unwrap_or(0);
                            let label_key = parts.next().unwrap_or("").trim();
                            size_entries.insert(idx, (thresh, expand(label_key)));
                        }
                    }
                }
                "tilesets" => {
                    if key.len() == 1 {
                        let b = key.as_bytes()[0].to_ascii_uppercase();
                        let first_field = val.split(',').next().unwrap_or("").trim();
                        if !first_field.is_empty() {
                            tilesets.insert(b, expand(first_field));
                        }
                    }
                }
                // `[WorldEditArt]`（E-0329 Q4-S2 五键所在节）：键区分大小写查询用，
                // 存盘统一小写；值＝贴图名（原样，不做引号外展开）。
                "worldeditart" => {
                    let art_key = strip_quotes(key).to_ascii_lowercase();
                    let art_val = strip_quotes(val);
                    if !art_key.is_empty() && !art_val.is_empty() {
                        world_edit_art.insert(art_key, art_val.to_string());
                    }
                }
                _ => {}
            }
        }

        let count = num_sizes.unwrap_or_else(|| {
            size_entries
                .keys()
                .copied()
                .max()
                .map(|m| m + 1)
                .unwrap_or(0)
        });
        let mut map_sizes = Vec::with_capacity(count);
        for i in 0..count {
            if let Some(entry) = size_entries.remove(&i) {
                map_sizes.push(entry);
            }
        }

        let unknown_label = expand("WESTRING_UNKNOWN");
        Self {
            map_sizes,
            tilesets,
            unknown_label,
            world_edit_art,
        }
    }

    /// `[WorldEditArt]` 键查贴图名（key 大小写不敏感；缺席＝`None`，不猜替代贴图）。
    pub fn world_edit_art_path(&self, key: &str) -> Option<&str> {
        self.world_edit_art
            .get(&key.to_ascii_lowercase())
            .map(String::as_str)
    }

    /// 精确复现 `FUN_6f701fe0(w, h)`：`area = w * h`，返回首个 `area <= Size%02d` 项的展开串；
    /// 全超界或表空返回 `WESTRING_UNKNOWN` 展开值。
    pub fn lookup_map_size(&self, w: u32, h: u32) -> &str {
        let area = w.saturating_mul(h);
        for (thresh, label) in &self.map_sizes {
            if area <= *thresh {
                return label.as_str();
            }
        }
        if self.unknown_label.is_empty() {
            "WESTRING_UNKNOWN"
        } else {
            &self.unknown_label
        }
    }

    /// 精确复现 `FUN_6f702230(tileset_char)`：查 `[TileSets]` 索引 0 并展开；未命中返 `unknown_label`。
    pub fn lookup_tileset(&self, code: u8) -> &str {
        let key = code.to_ascii_uppercase();
        self.tilesets
            .get(&key)
            .map(String::as_str)
            .unwrap_or_else(|| {
                if self.unknown_label.is_empty() {
                    "WESTRING_UNKNOWN"
                } else {
                    &self.unknown_label
                }
            })
    }
}

fn strip_quotes(s: &str) -> &str {
    s.strip_prefix('"')
        .and_then(|r| r.strip_suffix('"'))
        .unwrap_or(s)
}

/// `CMapListBoxItem` 7 项行图标表（`0x6f9757fc`，按 `entry.entry_type` 0..=6 索引；E-0317④）。
pub const ROW_ICON_TABLE: [&str; 7] = [
    r"ui\widgets\glues\icon-file-melee.blp",
    r"ui\widgets\glues\icon-file-ums.blp",
    r"ui\widgets\glues\icon-file-melee.blp",
    r"ui\widgets\glues\icon-file.blp",
    r"ui\widgets\glues\icon-file.blp",
    r"ui\widgets\glues\icon-folder.blp",
    r"ui\widgets\glues\icon-folder-up.blp",
];

/// 列表行选中高亮底框 ARGB（`DAT_6fb68ec0 = 0x990000ff`；E-0317④）。
pub const COLOR_SEL_HIGHLIGHT_BG: u32 = 0x9900_00ff;
/// 列表行**次级**高亮框 ARGB（`[0x6fb68ebc] = 0x228888ff`；E-0317 增补 S9ROWS-EV Q7
/// 构造站新钉）。**显示条件沿留**：`+0x1f4` 框何时 Show 不在库——本常量只登记色值
/// 与构造面，不发明悬停等行为。
pub const COLOR_ROW_HIGHLIGHT_SECONDARY: u32 = 0x2288_88ff;
/// 列表行普通文字 ARGB（`DAT_6fb68ec8 = 0xffffffff`；E-0317④）。
pub const COLOR_ROW_TEXT_NORMAL: u32 = 0xffff_ffff;
/// 列表行聚焦且选中文字 ARGB（`DAT_6fb68ed0 = 0xffffcc00`；E-0317④）。
pub const COLOR_ROW_TEXT_FOCUSED_SEL: u32 = 0xffff_cc00;
/// 列表行上级目录 `type==6` 文字 ARGB（`DAT_6fb68f5c = 0xffaaaaaa`；E-0317④）。
pub const COLOR_ROW_TEXT_PARENT_DIR: u32 = 0xffaa_aaaa;
/// 列表行版本/资料片不符文字 ARGB（`DAT_6fb68f60 = 0xff666666`；E-0317④）。
pub const COLOR_ROW_TEXT_VER_MISMATCH: u32 = 0xff66_6666;
/// 玩家数角标主色 ARGB（`FUN_6f0aa210(&0xFFFCD211)` 主色站＝金 (252,210,17)；
/// E-0317 增补 S9ROWS-EV Q7，与产品模板金色同值——事实④四色规则未含角标色的补钉）。
pub const COLOR_ROW_BADGE: u32 = 0xfffc_d211;
/// 行子件文字阴影色 ARGB（`FUN_6f0a9390` 影站首参 `0xff000000`；E-0317 增补
/// S9ROWS-EV Q7——显示名与角标两影同色）。
pub const COLOR_ROW_TEXT_SHADOW: u32 = 0xff00_0000;
/// 显示名阴影偏移 FDF UI 域（`{+0.002f, −0.002f}`＝`0x3b03126f`/`0xbb03126f`；
/// E-0317 增补 S9ROWS-EV Q7——事实④阴影偏移 0.002f 的字节钉；y-up 域，出字换算
/// 经 `shadow_offset_e0234`）。
pub const ROW_NAME_SHADOW_OFFSET_UI: [f32; 2] = [0.002, -0.002];
/// 玩家数角标阴影偏移 FDF UI 域（`{+0.001f, −0.001f}`＝`0x3a83126f`/`0xba83126f`；
/// E-0317 增补 S9ROWS-EV Q7；y-up 域）。
pub const ROW_BADGE_SHADOW_OFFSET_UI: [f32; 2] = [0.001, -0.001];
/// 版本兼容魔数（`0x1b` = 1.27 主版本；E-0317④ `cmp eax, 0x1b`）。
pub const MAP_VERSION_COMPAT: i32 = 0x1b;

/// `CMapInfoPane` 防抖周期（毫秒，`0xc8 = 200ms`，E-0317⑤ `FUN_6f2e74c0`/`FUN_6f2d8330`）。
pub const MAPINFO_DEBOUNCE_MS: u32 = 200;

/// `CMapInfoPane` `MaxPlayersIcon` 3 项贴图表（`0x6f97b948`；E-0317⑤）。
pub const MAX_PLAYERS_ICON_TABLE: [&str; 3] = [
    r"ui\widgets\glues\icon-file-melee.blp",
    r"ui\widgets\glues\icon-file-ums.blp",
    r"ui\widgets\battlenet\chaticons\bnet-unknown.blp",
];

/// `CMapInfoPane` `AuthIcon` 4 项贴图表（`0x6f97b954`：`{kind, texture}`；E-0317⑤）。
pub const AUTH_ICON_TABLE: [(u32, &str); 4] = [
    (0, r"ui\widgets\glues\Icon-Map-Authenticated.blp"),
    (1, r"ui\widgets\glues\Icon-Map-Blizzard.blp"),
    (3, r"ui\widgets\glues\Icon-Map-Unknown.blp"),
    (4, r"ui\widgets\glues\Icon-Map-AuthentificationFail.blp"),
];

/// `CMapInfoPane::LoadMapInfo` 解析失败时的 5 项 UI 串表回退键（`FUN_6f2b35b0`；E-0317⑤）。
pub const UNKNOWNMAP_SUGGESTEDPLAYERS: &str = "UNKNOWNMAP_SUGGESTEDPLAYERS";
pub const UNKNOWNMAP_PLAYERCOUNT: &str = "UNKNOWNMAP_PLAYERCOUNT";
pub const UNKNOWNMAP_MAPSIZE: &str = "UNKNOWNMAP_MAPSIZE";
pub const UNKNOWNMAP_TILESET: &str = "UNKNOWNMAP_TILESET";
pub const UNKNOWNMAP_DESCRIPTION: &str = "UNKNOWNMAP_DESCRIPTION";

/// ARGB (`0xAARRGGBB`) → 归一化 `[r, g, b, a]`（DrawQuad 颜色形）。
pub fn argb_to_rgba_f32(argb: u32) -> [f32; 4] {
    let a = ((argb >> 24) & 0xff) as f32 / 255.0;
    let r = ((argb >> 16) & 0xff) as f32 / 255.0;
    let g = ((argb >> 8) & 0xff) as f32 / 255.0;
    let b = (argb & 0xff) as f32 / 255.0;
    [r, g, b, a]
}

/// 按 `entry.entry_type` 查 `CMapListBoxItem` 7 项图标表（越界夹至 type 0）。
pub fn row_icon_for_type(entry_type: u32) -> &'static str {
    ROW_ICON_TABLE
        .get(entry_type as usize)
        .copied()
        .unwrap_or(ROW_ICON_TABLE[0])
}

/// `CMapListBoxItem::vt[70]`（`0x6f2a1020`）文本可用宽度：`row_w - icon_w - 0.015f`。
pub fn row_avail_text_width_ui(row_w_ui: f32, icon_w_ui: f32) -> f32 {
    (row_w_ui - icon_w_ui - ROW_ICON_TEXT_PAD_UI).max(0.0)
}

/// `CMapListBoxItem::vt[70]` 玩家数角标显隐规则：仅 `type ∈ {0, 1}` 显示。
pub fn row_badge_text(entry: &MapEntry) -> Option<String> {
    if entry.entry_type == ENTRY_TYPE_MAP || entry.entry_type == ENTRY_TYPE_MAP_UMS {
        Some(entry.players.to_string())
    } else {
        None
    }
}

/// `CMapListBoxItem::vt[70]` 行基础字色（写入 `item+0x204`；E-0317④）。
pub fn row_base_text_color(entry: &MapEntry, expansion_ok: bool) -> u32 {
    if entry.entry_type == ENTRY_TYPE_PARENT_DIR {
        return COLOR_ROW_TEXT_PARENT_DIR;
    }
    let a_ok = entry.ver_a == -1 || entry.ver_a == MAP_VERSION_COMPAT;
    let b_ok = entry.ver_b == -1 || expansion_ok;
    if !a_ok || !b_ok {
        return COLOR_ROW_TEXT_VER_MISMATCH;
    }
    COLOR_ROW_TEXT_NORMAL
}

/// `CMapListBoxItem::vt[71]`（`0x6f29cf60`）行生效字色：选中且聚焦取金黄 `0xffffcc00`，
/// 否则经 `vt[72]` 取基础色 `item+0x204`。
pub fn row_effective_text_color(
    entry: &MapEntry,
    selected: bool,
    focused: bool,
    expansion_ok: bool,
) -> u32 {
    if selected && focused {
        COLOR_ROW_TEXT_FOCUSED_SEL
    } else {
        row_base_text_color(entry, expansion_ok)
    }
}

/// `CListBoxWar3::slot84` 行命中测试（像素矩形 `[x0, y0, x1, y1]` 内自顶向下按行高映射行号）。
pub fn hit_test_row(
    container_px: [f32; 4],
    row_h_px: f32,
    first_visible: usize,
    total_rows: usize,
    x: f32,
    y: f32,
) -> Option<usize> {
    if row_h_px <= 0.0 || total_rows == 0 {
        return None;
    }
    if x < container_px[0] || x > container_px[2] || y < container_px[1] || y > container_px[3] {
        return None;
    }
    let offset = ((y - container_px[1]) / row_h_px).floor() as usize;
    let row = first_visible.saturating_add(offset);
    if row < total_rows {
        Some(row)
    } else {
        None
    }
}

/// 查 `AuthIcon` 4 项表（`0x6f97b954`）。
pub fn auth_icon_for_kind(kind: u32) -> Option<&'static str> {
    AUTH_ICON_TABLE
        .iter()
        .find_map(|&(k, tex)| (k == kind).then_some(tex))
}

/// `CMapInfoPane` 14 帧呈现数据快照（E-0317⑤＋E-0321③）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapInfoDisplay {
    pub map_name: String,
    pub max_players: String,
    pub suggested_players: String,
    pub map_size: String,
    pub map_tileset: String,
    pub map_desc: String,
    pub max_players_icon: Option<&'static str>,
    pub auth_icon: Option<&'static str>,
    pub is_fallback: bool,
    /// 认证类别 kind（`LoadMapInfo` 选站输入；`[面板+0x18c]` 缓存域，E-0317 增补
    /// S9ROWS-EV Q5）。**值源沿留**：kind 在 WorldLoad 解析域的填充内环未取证——
    /// 显式输入，缺省 [`AUTH_KIND_UNKNOWN_DEFAULT`]＝显式 Unknown（消费注记一在档
    /// 声明）；`auth_icon`＝表 [`AUTH_ICON_TABLE`] 线性搜（kind==2＝不在表＝无图标）。
    pub auth_kind: u32,
    /// `.w3i` 地图旗标（`bit0 = MAP_HIDE_MINIMAP`，E-0321③）。
    pub w3i_flags: Option<u32>,
    /// `MinimapImage` 预览解析源（E-0321③）。
    pub minimap_source: MinimapPreviewSource,
}

/// 认证类别显式缺省（kind=3＝表内 `Icon-Map-Unknown`；kind 值填充内环沿留的显式
/// 输入声明，E-0317 消费注记一在档）。
pub const AUTH_KIND_UNKNOWN_DEFAULT: u32 = 3;

/// 从路径提取裸文件名（去目录与扩展名；对应 `FUN_6f154050` 回退名形）。
pub fn bare_map_filename(path: &str) -> String {
    let fname = path.rsplit(['\\', '/']).next().unwrap_or(path);
    match fname.rfind('.') {
        Some(dot) if dot > 0 => fname[..dot].to_string(),
        _ => fname.to_string(),
    }
}

/// `[MapSizes]` 面积分档映射（`FUN_6f701fe0`；E-0321③ 勘正：只从真实 `WorldEditLookupTable`
/// 查询，未装载配置表时诚实返 `WESTRING_UNKNOWN`，不再使用手写近似表）。
pub fn map_size_label<'a>(w: u32, h: u32, table: Option<&'a WorldEditLookupTable>) -> &'a str {
    match table {
        Some(t) => t.lookup_map_size(w, h),
        None => "WESTRING_UNKNOWN",
    }
}

/// `[TileSets]` 单字符地貌映射（`FUN_6f702230`；E-0321③ 勘正：只从真实 `WorldEditLookupTable`
/// 查询，未装载配置表时诚实返 `WESTRING_UNKNOWN`，不再使用手写近似表）。
pub fn tileset_label<'a>(code: u8, table: Option<&'a WorldEditLookupTable>) -> &'a str {
    match table {
        Some(t) => t.lookup_tileset(code),
        None => "WESTRING_UNKNOWN",
    }
}

/// 由 `.w3i` 字节与真实 `WorldEditLookupTable` 构建 `MapInfoDisplay`（复用 `mapload::w3i::parse_w3i_info`）；
/// `w3i` 为 `None` 或解析失败时走 `FUN_6f2b35b0` 回退支（裸文件名＋5 项 `UNKNOWNMAP_*`＋两图标隐藏＋占位小地图）。
///
/// `wts` 为 `Some` 时按 `FUN_6f76e060 → FUN_6f6f0860 → FUN_6f6c9280`（E-0321 增补 Q4）原地展开
/// `cstr_08`（地图名）、`cstr_75`（建议玩家）、`cstr_107`（地图描述）中的 `TRIGSTR_` 键。
pub fn parse_map_info_from_w3i_and_wts(
    path: &str,
    w3i: Option<&[u8]>,
    wts: Option<&crate::mapload::wts::WtsTable>,
    table: Option<&WorldEditLookupTable>,
    has_minimap_entry: Option<&dyn Fn(&str) -> bool>,
) -> MapInfoDisplay {
    let Some(buf) = w3i else {
        return fallback_map_info(path);
    };
    let Ok(info) = parse_w3i_info(buf, W3I_SEGMENTS_FULL) else {
        return fallback_map_info(path);
    };
    let expand = |raw: String| -> String {
        match wts {
            Some(t) => t.expand_in_place(&raw),
            None => raw,
        }
    };
    let name = expand(decode_w3i_str(&info.cstr_08));
    let map_name = if name.is_empty() {
        bare_map_filename(path)
    } else {
        name
    };
    let suggested_players = info
        .cstr_75
        .as_deref()
        .map(decode_w3i_str)
        .map(&expand)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| UNKNOWNMAP_SUGGESTEDPLAYERS.to_string());
    let map_desc = {
        let d = expand(decode_w3i_str(&info.cstr_107));
        if d.is_empty() {
            UNKNOWNMAP_DESCRIPTION.to_string()
        } else {
            d
        }
    };
    let human_count = info
        .segments
        .players
        .items
        .iter()
        .filter(|p| p.fields_a[1] == Some(1))
        .count();
    let max_players = if human_count > 0 {
        human_count.to_string()
    } else {
        UNKNOWNMAP_PLAYERCOUNT.to_string()
    };
    let map_size = match info.pre_408 {
        Some([Some(w), Some(h)]) => map_size_label(w, h, table).to_string(),
        _ => UNKNOWNMAP_MAPSIZE.to_string(),
    };
    let map_tileset = info
        .byte_444
        .map(|b| tileset_label(b, table).to_string())
        .unwrap_or_else(|| UNKNOWNMAP_TILESET.to_string());
    // Melee 旗标位 0x04（E-0212/W3I 标准 flags）；否则 UMS
    let max_players_icon = if (info.flags & 0x4) != 0 {
        Some(MAX_PLAYERS_ICON_TABLE[0])
    } else {
        Some(MAX_PLAYERS_ICON_TABLE[1])
    };
    // 认证 kind 值源沿留（E-0317 增补 S9ROWS-EV Q5 闭选站分支；填充内环沿留）→
    // 显式缺省 Unknown (kind=3)，图标＝表线性搜（kind==2＝不在表＝无图标）。
    let auth_kind = AUTH_KIND_UNKNOWN_DEFAULT;
    let auth_icon = auth_icon_for_kind(auth_kind);
    let minimap_source = match has_minimap_entry {
        Some(probe) => resolve_minimap_preview(Some(path), Some(info.flags), false, probe),
        None => resolve_minimap_preview(Some(path), Some(info.flags), false, &|_| false),
    };
    MapInfoDisplay {
        map_name,
        max_players,
        suggested_players,
        map_size,
        map_tileset,
        map_desc,
        max_players_icon,
        auth_icon,
        is_fallback: false,
        auth_kind,
        w3i_flags: Some(info.flags),
        minimap_source,
    }
}

/// 由 `.w3i` 字节与真实 `WorldEditLookupTable` 构建 `MapInfoDisplay`（无 `.wts` 兼容形）。
pub fn parse_map_info_from_w3i_bytes_with_table(
    path: &str,
    w3i: Option<&[u8]>,
    table: Option<&WorldEditLookupTable>,
    has_minimap_entry: Option<&dyn Fn(&str) -> bool>,
) -> MapInfoDisplay {
    parse_map_info_from_w3i_and_wts(path, w3i, None, table, has_minimap_entry)
}

/// 屏 11 `GameChatroom` 大厅用的地图势力与初始槽位元数据（自 `.w3i`＋`.wts` 解析；
/// E-0212 A13 / E-0321 增补 Q2·Q4）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MapLobbyMeta {
    /// `.w3i flags & 0x40 != 0`（自定义势力，对应 `FUN_6f282ad0`/`FUN_6f282ae0`）。
    pub is_custom_forces: bool,
    /// `.w3i flags & 0x20 != 0`（固定玩家设置）。
    pub fixed_player_settings: bool,
    /// 各势力名（`WEForceData`，已按 `war3map.wts` 展开 `TRIGSTR_`）。
    pub force_names: Vec<String>,
    /// 初始槽位 9B 记录（人类/电脑玩家槽，已按 `.w3i` 势力掩码与种族设置初始化）。
    pub initial_slots: Vec<crate::glue::teamsetup::SlotRecord9B>,
    /// 逐槽是否为自定义势力固定电脑槽（供 `FUN_6f282960` `slot_fixed_player` 判定）。
    pub slot_fixed_player: Vec<bool>,
    /// 可选队伍数（自定义势力＝势力数；自由分组＝槽数上限 12）。
    pub team_count: u8,
}

/// 自 `.w3i` 与可选 `.wts` 构造 [`MapLobbyMeta`]（供屏 9→屏 11 创房初始化 `TeamSetup`）。
pub fn parse_map_lobby_meta(
    w3i: &[u8],
    wts: Option<&crate::mapload::wts::WtsTable>,
) -> Option<MapLobbyMeta> {
    let info = parse_w3i_info(w3i, W3I_SEGMENTS_FULL).ok()?;
    let is_custom_forces = (info.flags & 0x40) != 0;
    let fixed_player_settings = (info.flags & 0x20) != 0;
    let expand = |raw: String| -> String {
        match wts {
            Some(t) => t.expand_in_place(&raw),
            None => raw,
        }
    };
    let force_names: Vec<String> = info
        .segments
        .forces
        .items
        .iter()
        .map(|f| expand(decode_w3i_str(&f.name)))
        .collect();

    let mut initial_slots = Vec::new();
    let mut slot_fixed_player = Vec::new();

    for p in &info.segments.players.items {
        let ptype = p.fields_a[1].unwrap_or(0);
        // 1=Human, 2=Computer（3=Neutral, 4=Rescuable 不进大厅玩家槽）
        if !matches!(ptype, 1 | 2) {
            continue;
        }
        let pnum = p.fields_a[0].unwrap_or(initial_slots.len() as u32) as u8;
        let team = if is_custom_forces {
            info.segments
                .forces
                .items
                .iter()
                .position(|f| {
                    let mask = f.fields[1].unwrap_or(0);
                    pnum < 32 && ((mask >> pnum) & 1) != 0
                })
                .unwrap_or(0) as u8
        } else {
            (initial_slots.len() % 2) as u8
        };
        // `.w3i` 玩家 race 枚举（1=Human, 2=Orc, 3=Undead, 4=NightElf）→ 槽记录位码域
        // {1, 2, 8=Undead, 4=NightElf, 0x20=Random}（`glue::teamsetup::RACE_MENU_KEYS` 注：
        // 位码↔族名由 `RacePopupMenuMenu` MenuItem 序＋载入屏字节表钉）。旧承载 3→4/4→8
        // 把不死/暗夜写反（2026-12-14 勘正）。
        // 初始槽位推导对齐（E-0287 增补 F 事实㉘㉙/E-0321 消费注记七·SLOTREBUILD-W
        // R428 消费）：`.w3i` 玩家号（fields_a[0]）＝0 基（语料三样本 DotA v6.83d
        // {1,2,3,4,5,7,8,9,10,11}／(4)LostTemple {0..3}／(8)Battleground {0..7}）；
        // 初始槽色＝0 基玩家号直写（REBUILD 值源链＝槽序→GS+0x44 中继→槽对象 +0x264
        // ＝0 基玩家号·pnum−1 候选否决）＝`color: pnum.min(11)` 维持；残障初值
        // 100＝REBUILD 缺省支 byte 0x64 对合；player_id=0＝缺省支 word 0xff00 的
        // rec[0] 域对合（玩家号由会话路径写·R403 事实㉟）。
        let race_base: u8 = match p.fields_a[2].unwrap_or(0) {
            1 => 1, // Human
            2 => 2, // Orc
            3 => 8, // Undead
            4 => 4, // NightElf
            _ => 0x20,
        };
        let race = if fixed_player_settings {
            race_base
        } else {
            race_base | 0x40 // bit6 = race_selectable (E-0329 Q5)
        };
        let is_comp = u8::from(ptype == 2);
        let slot_status = if is_comp != 0 { 2 } else { 0 };
        initial_slots.push(crate::glue::teamsetup::SlotRecord9B {
            player_id: 0,
            download_percent: 100,
            slot_status,
            is_computer: is_comp,
            team,
            color: pnum.min(11),
            race,
            ai_difficulty: 1,
            handicap: 100,
        });
        // 自定义势力中的固定电脑槽不可由 NameMenu 改成人类/关闭
        slot_fixed_player.push(is_custom_forces && is_comp != 0);
        if initial_slots.len() >= 12 {
            break;
        }
    }

    if initial_slots.is_empty() {
        return None;
    }

    let team_count = if is_custom_forces && !force_names.is_empty() {
        force_names.len().min(12) as u8
    } else {
        initial_slots.len().clamp(2, 12) as u8
    };

    Some(MapLobbyMeta {
        is_custom_forces,
        fixed_player_settings,
        force_names,
        initial_slots,
        slot_fixed_player,
        team_count,
    })
}

/// 兼容无配置表调用形（透传 `table=None`，尺寸/地貌回退 `WESTRING_UNKNOWN`）。
pub fn parse_map_info_from_w3i_bytes(path: &str, w3i: Option<&[u8]>) -> MapInfoDisplay {
    parse_map_info_from_w3i_bytes_with_table(path, w3i, None, None)
}

// ─────────────────────────
// `MapDescValue` 多行折行/截断（E-0331 增补 S9ROWS-EV 闭未决 b：`FUN_6f2a23d0` 全式，
// 2026-12-07 S9ROWS-W 消费；向量＝`evidence/summaries/s9rows-ev-static.txt` Q6 段）
// ─────────────────────────

/// 逐行拷贝字节上限（`FUN_6f120634` 拷入 0x200 局部；站 0x6f2a24ee/f5）。
pub const MAP_DESC_LINE_CAP_BYTES: usize = 0x200;

/// `FUN_6f2a23d0` 产品承载：`MapDescValue` 的显示文本（折行截断面）。
///
/// - `A`＝`[pane+0x180]` 最大高（屏 5=0.0625／屏 9=0.10625，`slot55` 尾写；调用站
///   0x6f2b3b8b/bf5 门：**非零 ⇒ 本式截断、零 ⇒ SStrCopy 原样拷入**）；
/// - `row_height_ui`＝B 行高（度量链出值承载：`MapDescValue` 帧 FrameFont 字号 UI）；
/// - `line_width_ui`＝C 行宽（`Layout` w1＝纵排 pane 宽）；
/// - `measure`＝行宽度量闭包（E-0334 C9 测宽承载或内置估测——折行体内环
///   `FUN_6f17fda0` 行布局沿留，E-0165 增补在档，产品承载＝0x20 空格贪心折行）。
///
/// 全式（E-0331 增补 S9ROWS-EV）：`max_lines=(int)(A/B)`（站 0x6f2a240f＋`0x6f7712e0`
/// 取整）→ 折行 → 行数 0→空串；行数 1→整串；否则 `N=min(折行数, max_lines)`
/// （cmovb 0x6f2a24be）取前 N 行；逐行 0x200 字节上限；拼接（站 0x6f2a2517——原体
/// 逐行 strcpy/strcat 无分隔钉，产品多行出字面以 `'\n'` 分隔承载）；**无省略号**
/// （负结论字节钉——体零 `FUN_6f2a2540` 调用）。
pub fn map_desc_display_text(
    desc: &str,
    max_height_ui: f32,
    row_height_ui: f32,
    line_width_ui: f32,
    measure: &dyn Fn(&str) -> f32,
) -> String {
    // A==0（屏 8/11 未写）⇒ 原样拷入支（SStrCopy）。
    if max_height_ui <= 0.0 {
        return desc.to_string();
    }
    let max_lines = (max_height_ui / row_height_ui) as usize;
    // 0x20 空格贪心折行（承载）：行串测宽 ≤ C 并词、超宽另起；单词超行宽独占一行；
    // 空串/全空白 ⇒ 折行数 0。
    let mut lines: Vec<(usize, usize)> = Vec::new();
    let bytes = desc.as_bytes();
    let mut idx = 0usize;
    while idx < bytes.len() {
        while idx < bytes.len() && bytes[idx] == b' ' {
            idx += 1;
        }
        if idx >= bytes.len() {
            break;
        }
        let start = idx;
        while idx < bytes.len() && bytes[idx] != b' ' {
            idx += 1;
        }
        let word_end = idx;
        match lines.last_mut() {
            Some(last) if measure(&desc[last.0..word_end]) <= line_width_ui => last.1 = word_end,
            _ => lines.push((start, word_end)),
        }
    }
    match lines.len() {
        0 => String::new(),
        // 行数 1 ⇒ 整串拷贝（原文原样）。
        1 => desc.to_string(),
        _ => {
            let take = lines.len().min(max_lines);
            let mut out = String::new();
            for (k, &(ls, le)) in lines[..take].iter().enumerate() {
                if k > 0 {
                    out.push('\n');
                }
                let line = &desc[ls..le];
                let capped = line.len().min(MAP_DESC_LINE_CAP_BYTES);
                let mut end = capped;
                while end > 0 && !line.is_char_boundary(end) {
                    end -= 1;
                }
                out.push_str(&line[..end]);
            }
            out
        }
    }
}

fn fallback_map_info(path: &str) -> MapInfoDisplay {
    MapInfoDisplay {
        map_name: bare_map_filename(path),
        max_players: UNKNOWNMAP_PLAYERCOUNT.to_string(),
        suggested_players: UNKNOWNMAP_SUGGESTEDPLAYERS.to_string(),
        map_size: UNKNOWNMAP_MAPSIZE.to_string(),
        map_tileset: UNKNOWNMAP_TILESET.to_string(),
        map_desc: UNKNOWNMAP_DESCRIPTION.to_string(),
        max_players_icon: None,
        auth_icon: None,
        is_fallback: true,
        auth_kind: AUTH_KIND_UNKNOWN_DEFAULT,
        w3i_flags: None,
        minimap_source: if path.is_empty() {
            MinimapPreviewSource::Cleared
        } else {
            MinimapPreviewSource::UnknownPlaceholder
        },
    }
}

fn decode_w3i_str(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).into_owned()
}

/// `CMapInfoPane::SetMapPath`（`FUN_6f2e74c0`）路径缓冲上限（`0x104` 含 NUL → 259 字节有效负载，E-0329③）。
pub const MAPINFO_PATH_MAX_LEN: usize = 0x104 - 1;

pub use crate::glue::mmp::{
    mmp_art_key, overlay_mmp_icons_bgra, parse_mmp_bytes, tint_bgra_u32, MmpFile, MmpIconRecord,
    MMP_ARCHIVE_ENTRY, MMP_ICON_ART_KEYS, MMP_ICON_DIM, MMP_ICON_PIXELS, MMP_WHITE_COLOR,
    MMP_WORLD_EDIT_ART_SECTION,
};

/// `CMapInfoPane` 运行期状态机（200ms 防抖脏标＋清空＋TeamSetup 显隐＋ViewReplay/LoadSaved 元数据；E-0317②⑤＋E-0329③）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MapInfoPaneState {
    /// 待装载路径（`+0x198`，cap `0x104`）。
    pub pending_path: String,
    /// 当前已装载路径（`+0x29c`）。
    pub active_path: String,
    /// 最近时间戳（`+0x3b8`，`GetTickCount` 毫秒）。
    pub last_set_ms: u32,
    /// 延迟装载脏标（`+0x3a4`）。
    pub dirty: bool,
    /// 当前显示的地图信息（`None` = 已清空）。
    pub display: Option<MapInfoDisplay>,
    /// `TeamSetup` 可见态（case8 无效选中隐藏 `vt+0xd0`；有效选中恢复显示）。
    pub team_setup_visible: bool,
    /// `ViewReplay` 屏 13 `NumPlayersValue (+0x2f8)` 格式化文本（`"%d"` 或空串 `""`；E-0329③）。
    pub num_players_value: String,
    /// `LoadSaved` 屏 14 存档摘要（`FUN_6f1bfba0 → FUN_6f2e4ff0`；E-0329③）。
    pub save_summary: Option<String>,
    /// `LoadSaved` 屏 14 `this+0x2f8..+0x30c` 6×u32 版本/构建号字段（E-0329③）。
    pub save_version_words: [u32; 6],
}

impl MapInfoPaneState {
    /// `CMapInfoPane::SetMapPath`（`FUN_6f2e74c0`）：写 `+0x198`（cap `0x104`）；若 `now <= last + 200`
    /// 刷新 `+0x3b8 = now`；置 `+0x3a4 = 1`。
    pub fn set_map_path(&mut self, path: &str, now_ms: u32) {
        if path.is_empty() {
            return;
        }
        let clipped: String = if path.len() > MAPINFO_PATH_MAX_LEN {
            path.chars()
                .scan(0usize, |acc, c| {
                    *acc += c.len_utf8();
                    (*acc <= MAPINFO_PATH_MAX_LEN).then_some(c)
                })
                .collect()
        } else {
            path.to_string()
        };
        self.pending_path = clipped;
        if now_ms <= self.last_set_ms.saturating_add(MAPINFO_DEBOUNCE_MS) {
            self.last_set_ms = now_ms;
        }
        self.dirty = true;
    }

    /// `CMapInfoPane::SetMapPath(NULL | path)` 可空入口（E-0329③：`None`/空串清空面板）。
    pub fn set_map_path_opt(&mut self, path: Option<&str>, now_ms: u32) {
        match path {
            Some(p) if !p.is_empty() => self.set_map_path(p, now_ms),
            _ => self.clear(),
        }
    }

    /// `CMapInfoPane::Clear`（`FUN_6f2b1530`）：清两路径、清显示态与图标、隐藏 `TeamSetup`、
    /// 清 `NumPlayersValue` 与存档摘要/版本字段。
    pub fn clear(&mut self) {
        self.pending_path.clear();
        self.active_path.clear();
        self.dirty = false;
        self.display = None;
        self.team_setup_visible = false;
        self.num_players_value.clear();
        self.save_summary = None;
        self.save_version_words = [0; 6];
    }

    /// `CMapInfoPane::Tick`（`FUN_6f2d8330`）：`dirty && now > last + 200` 触发装载。
    pub fn tick(&mut self, now_ms: u32, load_fn: &dyn Fn(&str) -> MapInfoDisplay) -> bool {
        if !self.dirty || now_ms <= self.last_set_ms.saturating_add(MAPINFO_DEBOUNCE_MS) {
            return false;
        }
        self.last_set_ms = now_ms;
        self.dirty = false;
        if self.pending_path.is_empty() {
            self.clear();
            return true;
        }
        let info = load_fn(&self.pending_path);
        self.active_path = self.pending_path.clone();
        self.display = Some(info);
        self.team_setup_visible = true;
        true
    }
}
