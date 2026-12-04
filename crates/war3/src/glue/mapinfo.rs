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

/// `MinimapImage` 预览加载文件候选优先级（`FUN_6f6e90d0("war3map", 1)`：`Preview.tga` > `Map.tga`，
/// 通用贴图加载器兼容 `.blp`/`.tga`；E-0321③）。
pub const MINIMAP_PREVIEW_CANDIDATES: [&str; 4] = [
    "war3mapPreview.tga",
    "war3mapPreview.blp",
    "war3mapMap.blp",
    "war3mapMap.tga",
];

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
        }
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
/// 列表行普通文字 ARGB（`DAT_6fb68ec8 = 0xffffffff`；E-0317④）。
pub const COLOR_ROW_TEXT_NORMAL: u32 = 0xffff_ffff;
/// 列表行聚焦且选中文字 ARGB（`DAT_6fb68ed0 = 0xffffcc00`；E-0317④）。
pub const COLOR_ROW_TEXT_FOCUSED_SEL: u32 = 0xffff_cc00;
/// 列表行上级目录 `type==6` 文字 ARGB（`DAT_6fb68f5c = 0xffaaaaaa`；E-0317④）。
pub const COLOR_ROW_TEXT_PARENT_DIR: u32 = 0xffaa_aaaa;
/// 列表行版本/资料片不符文字 ARGB（`DAT_6fb68f60 = 0xff666666`；E-0317④）。
pub const COLOR_ROW_TEXT_VER_MISMATCH: u32 = 0xff66_6666;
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
    /// `.w3i` 地图旗标（`bit0 = MAP_HIDE_MINIMAP`，E-0321③）。
    pub w3i_flags: Option<u32>,
    /// `MinimapImage` 预览解析源（E-0321③）。
    pub minimap_source: MinimapPreviewSource,
}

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
pub fn parse_map_info_from_w3i_bytes_with_table(
    path: &str,
    w3i: Option<&[u8]>,
    table: Option<&WorldEditLookupTable>,
    has_minimap_entry: Option<&dyn Fn(&str) -> bool>,
) -> MapInfoDisplay {
    let Some(buf) = w3i else {
        return fallback_map_info(path);
    };
    let Ok(info) = parse_w3i_info(buf, W3I_SEGMENTS_FULL) else {
        return fallback_map_info(path);
    };
    let name = decode_w3i_str(&info.cstr_08);
    let map_name = if name.is_empty() {
        bare_map_filename(path)
    } else {
        name
    };
    let suggested_players = info
        .cstr_75
        .as_deref()
        .map(decode_w3i_str)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| UNKNOWNMAP_SUGGESTEDPLAYERS.to_string());
    let map_desc = {
        let d = decode_w3i_str(&info.cstr_107);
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
    // 认证状态未解析（E-0317 未决②）→ 显式 Unknown (kind=3)
    let auth_icon = auth_icon_for_kind(3);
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
        w3i_flags: Some(info.flags),
        minimap_source,
    }
}

/// 兼容无配置表调用形（透传 `table=None`，尺寸/地貌回退 `WESTRING_UNKNOWN`）。
pub fn parse_map_info_from_w3i_bytes(path: &str, w3i: Option<&[u8]>) -> MapInfoDisplay {
    parse_map_info_from_w3i_bytes_with_table(path, w3i, None, None)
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
