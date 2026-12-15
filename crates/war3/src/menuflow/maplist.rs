//! Skirmish 地图列表运行态接线与渲染／交互驱动（E-0316 C5＋E-0317 C1–C4，2026-12-02 M17/M18）。
//!
//! 职责：
//! - **C1 偏好装载与回落**：ctor 登记 Skirmish 偏好 id（`0x42+clamp(version,0,1)`→TFT `0x43`）；
//!   屏 5 首入场调 `load_from_pref`（`FUN_6f2a16f0`＋`FUN_6f29b820` 未命中回落选首非目录项）；
//! - **C2 行渲染叠加**：按 `MapListContainer` 布局矩形与行距 `0.02f` 生成可见行
//!   `MapListRowOverlay`（选中底框 `0x990000ff`、7 项行图标、玩家数角标、四色字色）；
//! - **C3 点击与导航**：`MapListContainer` 单击行命中选行触发 case8 联动；双击按
//!   `CMapList::vt[3]` 跳表分流（0..4→Play、5→下行、6→上行）；Backspace→`dir_up`；
//! - **C4 `MapInfoPane` 联动**：200ms 防抖 `set_map_path`/`tick`/`clear`＋`.w3i` 解析或
//!   `UNKNOWNMAP_*` 回退＋`AuthIcon`/`MaxPlayersIcon` 图标层。

use std::io;
use std::path::PathBuf;

use crate::fdf::cframe::FrameArena;
use crate::fdf::layout::{LayoutRect, UiScale};
use crate::fdf::tree::FrameTree;
use crate::glue::mapinfo::{
    argb_to_rgba_f32, hit_test_row, row_badge_text, row_effective_text_color, row_icon_for_type,
    MapInfoDisplay, MapInfoPaneState, WorldEditLookupTable, COLOR_ROW_BADGE,
    COLOR_SEL_HIGHLIGHT_BG, MAPINFO_DEBOUNCE_MS, ROW_BADGE_SHADOW_OFFSET_UI,
    ROW_NAME_SHADOW_OFFSET_UI,
};
use crate::glue::maplist::{
    listbox_layout, listbox_row_icon_rect_px_xy, FilterMode, MapEntry, MapListDoubleClickAction,
    SkirmishMapBrowser, ENTRY_TYPE_MAP, ENTRY_TYPE_MAP_UMS, FILE_LIST_CONTAINER_FRAME,
    MAP_INFO_PANE_CONTAINER_FRAME, MAP_LIST_CONTAINER_FRAME, ROW_HEIGHT_UI, ROW_ITEM_TEXT_GAP_UI,
};
use crate::glue::scroll::ListScrollState;
use crate::glue::sp_meta::{
    extract_w3g_metadata, extract_w3z_metadata, ReplayListMetadata, SavedGameListMetadata,
};
use crate::glue::teamsetup::{AdvancedOptionsState, SkirmishPanelMode};
use crate::glue::w3f::{parse_w3f_bytes, CampaignInfoDisplay, W3F_ARCHIVE_ENTRY};
use crate::prefs::RuntimePreferences;
use crate::render::frameui::{
    layout_px_rects_with_widgets_xy, shadow_offset_e0234_xy, MapInfoIconOverlay, MapListRowOverlay,
    WidgetRenderOverlay, SLOT9_GUARD_VISIBLE_MASK,
};

// ── 子模块注记：SkirmishMapListState 的 impl 按方法族分文件承载（2026-12-11 第三轮拆分班）——
// life（构造/装载器注入）、minimap（滚动窗/滚轮/小地图装填）、listing（列表/选中/地图信息/容器矩形）、
// render（渲染叠层）、input（点击/退格）；类型、注入器别名、装载辅助函数留根 ──
mod input;
mod life;
mod listing;
mod minimap;
mod render;

/// FS 扫描闭包形（`rel` 为 `\` 分隔相对根；返回 `(name, is_dir)` 列表）。
pub type MapScanFn = dyn Fn(&str) -> io::Result<Vec<(String, bool)>>;

/// `.w3i` 字节读取闭包形（给定地图相对路径，返回 `war3map.w3i` 原始字节或 `None`）。
pub type MapW3iFn = dyn Fn(&str) -> Option<Vec<u8>>;

/// 小地图预览条目存在性探针闭包形（给定 `(map_rel_path, archive_entry_name)` 返回是否存在）。
pub type MapMinimapProbeFn = dyn Fn(&str, &str) -> bool;

/// 小地图预览成员字节读取闭包形（给定 `(map_rel_path, archive_entry_name)` 返回原始字节；
/// E-0321③／E-0329④ 装载体输入，2026-12-08 R126）。
pub type MapMinimapReadFn = dyn Fn(&str, &str) -> Option<Vec<u8>>;

/// 双击判定窗口（毫秒；工程承载，区分双击导航/Play 与单击选行）。
pub const DOUBLE_CLICK_WINDOW_MS: u32 = 400;

/// `CMapInfoPane::LoadMapInfo` 的产品装载体：`.w3i`＋`war3map.wts` 解析器＋小地图探针＋
/// WorldEdit 表 → `MapInfoDisplay`（无档/解析失败走 `UNKNOWNMAP_*` 回退；E-0321 增补 Q4）。
fn load_map_info_with(
    path: &str,
    loader: &MapW3iFn,
    member_reader: &MapMinimapReadFn,
    probe: &MapMinimapProbeFn,
    table: Option<&WorldEditLookupTable>,
) -> MapInfoDisplay {
    let w3i = loader(path);
    let wts = member_reader(path, "war3map.wts").map(|b| crate::mapload::wts::WtsTable::parse(&b));
    let has_entry = |entry: &str| probe(path, entry);
    crate::glue::mapinfo::parse_map_info_from_w3i_and_wts(
        path,
        w3i.as_deref(),
        wts.as_ref(),
        table,
        Some(&has_entry),
    )
}

/// `MinimapImage` 装载体审计行（结构化读数：命中条目/`.mmp` 记录与叠加数/贴图身份键）。
fn print_minimap_source(path: &str, source: &crate::menuflow::minimap::MinimapImageSource) {
    use crate::menuflow::minimap::MinimapImageSource as Src;
    match source {
        Src::Decoded(b) => println!(
            "MINIMAP-IMAGE path={path} entry={} dims={}x{} mmp_overlaid={} records={} applied={} key={} (E-0321③/E-0329④)",
            b.entry,
            b.width,
            b.height,
            b.mmp_overlaid,
            b.mmp_records,
            b.mmp_applied,
            b.texture_key()
        ),
        Src::Placeholder(tex) => {
            println!("MINIMAP-IMAGE path={path} placeholder={tex} (E-0321③ 占位支)");
        }
        Src::Cleared => println!("MINIMAP-IMAGE path={path} cleared (FUN_6f0a3a10 清贴图支)"),
    }
}

/// 鼠标点击 `MapListContainer` 后的分流结果（E-0317 契约 C3）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkirmishMapClickOutcome {
    /// 点击未落在 `MapListContainer` 内（交由屏内其他按钮路由）。
    NotHandled,
    /// 单击选中某行或双击进入/退出目录（事件已消费，需刷新屏面）。
    Consumed,
    /// 双击有效文件项（`type ∈ 0..=4`，触发 Skirmish case0xb Play）。
    PlayFile,
}

/// 单人文件/地图列表运行态（屏 5 Skirmish 及屏 6/13/14 共享骨架；E-0316/E-0317/E-0320）。
pub struct SkirmishMapListState {
    pub browser: SkirmishMapBrowser,
    /// `CMapInfoPane` 运行态（200ms 防抖＋显示快照＋TeamSetup 可见态；E-0317 C4）。
    pub map_info: MapInfoPaneState,
    /// 宿主屏枚举（5=Skirmish、6=CustomCampaign、13=ViewReplay、14=LoadSaved）。
    pub screen_id: u8,
    /// 宿主列表容器名（屏 5=`MapListContainer`，屏 6/13/14=`FileListFrame`；E-0320③）。
    pub container_frame: &'static str,
    /// 双击有效文件触发的屏 case 号（屏 5=`0xb` Play，屏 6/13/14=`0` OK；E-0320③）。
    pub ok_case: u32,
    /// 懒装载旗（首入场装载一次）。
    pub loaded: bool,
    /// 可见窗口首行下标（`FUN_6f291b10` 承载位，与 `scroll.first_visible()` 保持同步）。
    pub first_visible: usize,
    /// `CListBoxWar3` 反向滚动条状态机（`FUN_6f291b10`/`FUN_6f297b00`/`FUN_6f29b710`；E-0322 C3）。
    pub scroll: ListScrollState,
    /// 列表是否获得键盘焦点（`vt[71]` 决定选中字色白 vs 金黄 `0xffffcc00`）。
    pub focused: bool,
    /// 最近一次单击记录 `(row, timestamp_ms)`，用于双击判定。
    pub last_click: Option<(usize, u32)>,
    /// 安装根（FS 扫描基准；E-0218 gamedir 形）。
    pub gamedir: PathBuf,
    /// FS 扫描源（生产＝散文件树；测试可注入合成闭包）。
    pub scan: Box<MapScanFn>,
    /// `.w3i` 读取源（生产＝从安装根开 MPQ 读 `war3map.w3i`；测试可注入）。
    pub w3i_loader: Box<MapW3iFn>,
    /// `.w3f` 读取源（屏 6 CustomCampaign：从 `.w3n` 开 MPQ 读 `war3campaign.w3f`；E-0322 C2）。
    pub w3f_loader: Box<MapW3iFn>,
    /// 原始文件字节读取源（屏 13 ViewReplay `.w3g` / 屏 14 LoadSaved `.w3z` 元数据直读；E-0329 C3）。
    pub file_bytes_loader: Box<MapW3iFn>,
    /// 小地图预览条目存在性探针（生产＝开地图 MPQ 探测 `war3mapPreview.tga`/`war3mapMap.blp`；E-0321 C4）。
    pub minimap_probe: Box<MapMinimapProbeFn>,
    /// 小地图预览成员字节读取源（生产＝开地图 MPQ 读成员；测试可注入；E-0321③/E-0329④，R126）。
    pub minimap_reader: Box<MapMinimapReadFn>,
    /// `WorldEditArt` 五键 `16×16` BGRA 图标缓存（`FUN_6f7082b0` 定性面；懒装载一次）。
    pub minimap_art: crate::glue::mmp::MinimapIconArtCache,
    /// 图标缓存是否已尝试装载（失败也不重试——防每帧重开 MPQ 链）。
    pub minimap_art_loaded: bool,
    /// 屏 9 `MinimapImage` 装载体结果（`FUN_6f294f60` 四路；E-0321③/E-0329④）。
    pub minimap_image: crate::menuflow::minimap::MinimapImageSource,
    /// 真实 `UI\WorldEditData.txt`＋`UI\WorldEditGameStrings.txt` 配置查找表（E-0321 C3）。
    pub world_edit_table: Option<WorldEditLookupTable>,
    /// 地图显示名提取缓存（`0x6fbee080` 承载；E-0316 增补 S9ROWS-EV 半边提取面，
    /// 2026-12-07 S9ROWS-W）——屏 9 行标题源：地图项（type 0/1）行标题＝提取成功
    /// w3i 名／失败回落 `title`（去目录文件名承载，E-0316 在档）。装载失败不缓存、
    /// 门败留缓存＝[`crate::glue::displayname`] 同语义。`RefCell`＝叠层构建面
    /// `&self` 借用承载（刷新链单线程）。
    pub display_name_cache: std::cell::RefCell<crate::glue::displayname::DisplayNameCache>,
    /// Skirmish 右侧子面板切换态（0=`MapInfoPanel` / 1=`AdvancedOptionsPanel`；E-0321 C1）。
    pub panel_mode: SkirmishPanelMode,
    /// `CAdvancedOptionsPane` 7 对控件运行态（Skirmish 默认旗标 `0x648`、禁用 3/5；E-0321 C1）。
    pub adv_options: AdvancedOptionsState,
    /// CustomCampaign（屏 6）`CampaignInfoPane` 显示快照（来自 `.w3n` 内 `war3campaign.w3f`；E-0322 C2）。
    pub custom_campaign_info: Option<CampaignInfoDisplay>,
    /// CustomCampaign RSA 认证结果承载（`true` → `Icon-Map-Blizzard.blp`，否则 `Authenticated`）。
    pub custom_campaign_blizzard_auth: bool,
    /// ViewReplay（屏 13）最近一次解析的 `.w3g` 元数据（E-0329 C3）。
    pub last_replay_meta: Option<ReplayListMetadata>,
    /// LoadSaved（屏 14）最近一次解析的 `.w3z` 元数据（E-0329 C3）。
    pub last_saved_meta: Option<SavedGameListMetadata>,
    /// LoadSaved（屏 14）读 `.w3z` 失败时按 `FUN_6f2dbb90` 标记需调 `list->vt+0x12c` 刷新列表（E-0329 C3）。
    pub needs_list_refresh: bool,
    /// 文本帧自适应尺寸真测回调句柄（E-0315 事实①；第 106 轮 ②——列表屏标签/标题帧
    /// 同源真测，命中面与渲染面同一测量器；装配期由 menuflow 接线，`None`＝内置估测回退）。
    pub text_measurer: Option<super::text_measurer::TextMeasurerHandle>,
    /// 列表框子屏（`MapListBox.fdf`：背板＋滚动条；槽 55 按名建帧的运行期承载，
    /// E-0317①/E-0320③/E-0323④——2026-12-15 R394 五屏承载刀；屏 8/9 同构先例
    /// ＝`lan::LanSubScreens`，槽 72 滚动条写站与底板批序同源）。
    pub subscreens: crate::menuflow::lan::LanSubScreens,
}
