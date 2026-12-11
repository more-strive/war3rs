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
}

impl SkirmishMapListState {
    /// 装配形（屏 5 Skirmish）：ctor 登记 Skirmish 偏好 id（version=1＝TFT → `0x42 + 1 = 0x43`，E-0317①）。
    pub fn new(gamedir: impl Into<PathBuf>) -> Self {
        let gamedir = gamedir.into();
        let root = gamedir.clone();
        let w3i_root = gamedir.clone();
        let w3f_root = gamedir.clone();
        let raw_root = gamedir.clone();
        let mm_root = gamedir.clone();
        let rd_root = gamedir.clone();
        let mut browser = SkirmishMapBrowser::default();
        browser.register_pref_id(1);
        Self {
            browser,
            map_info: MapInfoPaneState::default(),
            screen_id: 5,
            container_frame: MAP_LIST_CONTAINER_FRAME,
            ok_case: 0xb,
            loaded: false,
            first_visible: 0,
            scroll: ListScrollState::new(),
            focused: true,
            last_click: None,
            gamedir,
            scan: Box::new(move |rel: &str| {
                let dir = root.join(rel.replace('\\', "/"));
                let mut out = Vec::new();
                for entry in std::fs::read_dir(dir)? {
                    let entry = entry?;
                    let name = entry.file_name().to_string_lossy().into_owned();
                    let is_dir = entry.file_type()?.is_dir();
                    out.push((name, is_dir));
                }
                out.sort_by(|a, b| a.0.cmp(&b.0));
                Ok(out)
            }),
            w3i_loader: Box::new(move |rel: &str| {
                let path = w3i_root.join(rel.replace('\\', "/"));
                let mut arc = crate::mapload::MapArchive::open(&path).ok()?;
                arc.read(b"war3map.w3i").ok()
            }),
            w3f_loader: Box::new(move |rel: &str| {
                let path = w3f_root.join(rel.replace('\\', "/"));
                let mut arc = crate::mapload::MapArchive::open(&path).ok()?;
                arc.read(W3F_ARCHIVE_ENTRY.as_bytes()).ok()
            }),
            file_bytes_loader: Box::new(move |rel: &str| {
                let path = raw_root.join(rel.replace('\\', "/"));
                std::fs::read(path).ok()
            }),
            minimap_probe: Box::new(move |rel: &str, entry: &str| {
                let path = mm_root.join(rel.replace('\\', "/"));
                let Ok(mut arc) = crate::mapload::MapArchive::open(&path) else {
                    return false;
                };
                arc.read(entry.as_bytes()).is_ok()
            }),
            minimap_reader: Box::new(move |rel: &str, entry: &str| {
                let path = rd_root.join(rel.replace('\\', "/"));
                let mut arc = crate::mapload::MapArchive::open(&path).ok()?;
                arc.read(entry.as_bytes()).ok()
            }),
            minimap_art: crate::glue::mmp::MinimapIconArtCache::empty(),
            minimap_art_loaded: false,
            minimap_image: crate::menuflow::minimap::MinimapImageSource::Cleared,
            world_edit_table: None,
            display_name_cache: std::cell::RefCell::new(
                crate::glue::displayname::DisplayNameCache::new(),
            ),
            panel_mode: SkirmishPanelMode::MapInfo,
            adv_options: AdvancedOptionsState::for_skirmish(),
            custom_campaign_info: None,
            custom_campaign_blizzard_auth: false,
            last_replay_meta: None,
            last_saved_meta: None,
            needs_list_refresh: false,
            text_measurer: None,
        }
    }

    /// 装配形（屏 9 LocalMultiplayerCreate；E-0323③）：偏好 id `0x44 + 1 = 0x45`（TFT `lan_V1`）、
    /// 容器 `MapListContainer`、双击有效地图触发 `case 0`（PlayButton）、7 对高级选项全启用。
    pub fn new_lm_create(gamedir: impl Into<PathBuf>) -> Self {
        let mut s = Self::new(gamedir);
        s.screen_id = 9;
        s.container_frame = MAP_LIST_CONTAINER_FRAME;
        s.ok_case = 0;
        s.browser.register_pref_id_lm_create(1);
        s.adv_options = AdvancedOptionsState::for_lm_create();
        s
    }

    /// 装配形（单人三文件列表屏与局域网 LMLoad：6 / 10 / 13 / 14；E-0320②③ / E-0323④）：
    /// 走 `FUN_6f29e5b0(mode)` 模式根目录初始化、`pref_id=0x4f` 禁写偏好、宿主容器=`FileListFrame`、
    /// 双击文件触发 `case 0`（OKButton）。
    pub fn new_file_list(
        screen_id: u8,
        mode: FilterMode,
        gamedir: impl Into<PathBuf>,
        profile_name: Option<&str>,
    ) -> Self {
        let mut s = Self::new(gamedir);
        s.screen_id = screen_id;
        s.container_frame = FILE_LIST_CONTAINER_FRAME;
        s.ok_case = 0;
        s.browser.init_mode(mode, profile_name, false);
        s
    }

    /// 单人文件列表屏入场懒装载（屏 6/13/14：`load_mode_root`＋`count>1` 自动选下标 1＋MapInfoPane 同步）。
    pub fn load_from_root(&mut self) -> bool {
        let ok = self.browser.load_mode_root(&*self.scan, true);
        self.loaded = true;
        self.on_selection_changed(0);
        let _ = self.tick_map_info(MAPINFO_DEBOUNCE_MS + 1);
        println!(
            "FILELIST-LOAD screen={} root={} ok={ok} dirs={} files={} selected_row={:?} (E-0320 C2：FUN_6f29e5b0 模式根枚举)",
            self.screen_id,
            self.browser.current_dir,
            self.browser.dir_entries.len(),
            self.browser.file_entries.len(),
            self.browser.selected_row
        );
        ok
    }

    /// 注入扫描源（测试承载；不改偏好 id 与浏览器态）。
    pub fn set_scan(&mut self, scan: Box<MapScanFn>) {
        self.scan = scan;
    }

    /// 注入 `.w3i` 字节源（测试承载）。
    pub fn set_w3i_loader(&mut self, loader: Box<MapW3iFn>) {
        self.w3i_loader = loader;
    }

    /// 注入 `.w3f` 字节源（屏 6 CustomCampaign 测试承载；E-0322 C2）。
    pub fn set_w3f_loader(&mut self, loader: Box<MapW3iFn>) {
        self.w3f_loader = loader;
    }

    /// 注入原始文件字节读取源（屏 13 `.w3g` / 屏 14 `.w3z` 测试承载；E-0329 C3）。
    pub fn set_file_bytes_loader(&mut self, loader: Box<MapW3iFn>) {
        self.file_bytes_loader = loader;
    }

    /// 同步 `CListBoxWar3` 滚动条窗口并回写 `first_visible`（E-0322 C3）。
    pub fn sync_scroll_window(&mut self, visible_cap: usize) {
        self.scroll
            .sync_window(self.browser.row_count(), visible_cap);
        self.first_visible = self.scroll.first_visible();
    }

    /// 按 `custom_campaign_info.show_difficulty_panel` 同步屏 6 `DifficultyPanel` 可见位（E-0322 C2）。
    pub fn sync_custom_campaign_difficulty_panel(&self, arena: &mut FrameArena) {
        let show = self
            .custom_campaign_info
            .as_ref()
            .is_some_and(|i| i.show_difficulty_panel);
        if let Some(fid) = arena.find_child("DifficultyPanel") {
            let body = arena.body_mut(fid);
            if show {
                body.flags_c &= !SLOT9_GUARD_VISIBLE_MASK;
            } else {
                body.flags_c |= 1;
            }
        }
    }

    /// E-0322 C3：处理屏 5/6/13/14 鼠标滚轮输入（`CListBoxWar3::vt[19]` `FUN_6f297b00`）。
    pub fn handle_wheel(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: crate::fdf::cframe::FrameId,
        host: LayoutRect,
        ui_scale: f32,
        delta: i32,
    ) -> bool {
        self.handle_wheel_xy(arena, tree, root, host, UiScale::uniform(ui_scale), delta)
    }

    /// 分轴定标版 [`Self::handle_wheel`]（行高/容器高度均按 `ui_scale.y`）。
    pub fn handle_wheel_xy(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: crate::fdf::cframe::FrameId,
        host: LayoutRect,
        ui_scale: UiScale,
        delta: i32,
    ) -> bool {
        let Some(lr) =
            self.container_rect_xy(arena, tree, root, host, ui_scale, self.container_frame)
        else {
            return false;
        };
        // 可见容量与行渲染同源（屏 9＝槽 72 钉面公式带四向内缩；他屏＝旧承载无内缩）。
        let visible_cap = if self.screen_id == 9 {
            let h_ui = (lr[3] - lr[1]) / ui_scale.y;
            crate::glue::maplist::listbox_layout::visible_cap_ui(h_ui)
        } else {
            let row_h = (ROW_HEIGHT_UI * ui_scale.y).max(1.0);
            (((lr[3] - lr[1]) / row_h).floor().max(0.0)) as usize
        };
        self.scroll
            .sync_window(self.browser.row_count(), visible_cap);
        let consumed = self.scroll.handle_wheel(delta);
        self.first_visible = self.scroll.first_visible();
        consumed
    }

    /// 注入真实 `UI\WorldEditData.txt` + `UI\WorldEditGameStrings.txt` 配置查找表（E-0321 C3）。
    pub fn set_world_edit_table(&mut self, table: WorldEditLookupTable) {
        self.world_edit_table = Some(table);
    }

    /// 注入小地图预览条目探针（测试承载；E-0321 C4）。
    pub fn set_minimap_probe(&mut self, probe: Box<MapMinimapProbeFn>) {
        self.minimap_probe = probe;
    }

    /// 注入小地图成员字节读取源（测试承载；E-0321③/E-0329④，R126）。
    pub fn set_minimap_reader(&mut self, reader: Box<MapMinimapReadFn>) {
        self.minimap_reader = reader;
    }

    /// 注入 `WorldEditArt` 五键图标缓存（测试/他屏承载；同时置「已尝试装载」位防再开链）。
    pub fn set_minimap_art(&mut self, art: crate::glue::mmp::MinimapIconArtCache) {
        self.minimap_art = art;
        self.minimap_art_loaded = true;
    }

    /// 屏 9 `MinimapImage` 解码产物（真图支）；`None`＝占位/清空。
    pub fn minimap_bitmap(&self) -> Option<&crate::menuflow::minimap::MinimapBitmap> {
        self.minimap_image.decoded()
    }

    /// 屏 9 `MinimapImage` 装载体结果（四路全景）。
    pub fn minimap_source(&self) -> &crate::menuflow::minimap::MinimapImageSource {
        &self.minimap_image
    }

    /// `WorldEditArt` 五键图标缓存懒装载（`FUN_6f7082b0` 定性面；失败也置位不重试）。
    ///
    /// 生效链＝安装根基线覆盖序（E-0003/E-0130 `loader::baseline`）；配置源＝装配期
    /// 已喂入的 [`WorldEditLookupTable`]（`[WorldEditArt]` 节，E-0329 Q4-S2）。
    fn ensure_minimap_art(&mut self) {
        if self.minimap_art_loaded {
            return;
        }
        self.minimap_art_loaded = true;
        // 生效链入参＝`--datadir` gamedir 规范形（绝对＋反斜杠＋尾杠；E-0218 形，
        // 与装配期 `open_root_with_chain` 同源，不另造路径形）。
        let raw = self.gamedir.to_string_lossy().into_owned();
        let Ok(root) = crate::menuflow::assemble::normalize_gamedir(&raw) else {
            println!("MINIMAP-ART-ERROR reason=gamedir-not-dir raw={raw}");
            return;
        };
        let mut chain = crate::mpq::chain::ArchiveChain::new();
        let opened = match crate::loader::installroot::open_install_root_default(&root, &mut chain)
        {
            Ok(o) => o,
            Err(e) => {
                println!("MINIMAP-ART-ERROR reason=install-root err={e:?} root={root}");
                return;
            }
        };
        let base = PathBuf::from(opened.root.base());
        self.minimap_art = crate::menuflow::minimap::load_icon_art(
            &mut chain,
            &base,
            self.world_edit_table.as_ref(),
        );
        println!(
            "MINIMAP-ART slots={} pending_scaling={} (E-0329④ FUN_6f7082b0 定性面：16×16 恒等装载，缩放体级沿留)",
            self.minimap_art.loaded_count(),
            self.minimap_art.pending_scaling_count()
        );
    }

    /// 按当前选中地图重算 `MinimapImage` 装载体（`FUN_6f294f60` 全式产品承载；R126）。
    ///
    /// 只在屏 9 装载（本窗核证调用面）；未选中/已清空 → [`MinimapImageSource::Cleared`]。
    fn refresh_minimap_image(&mut self) {
        if self.screen_id != 9 {
            self.minimap_image = crate::menuflow::minimap::MinimapImageSource::Cleared;
            return;
        }
        let Some(disp) = self.map_info.display.as_ref() else {
            self.minimap_image = crate::menuflow::minimap::MinimapImageSource::Cleared;
            return;
        };
        let flags = disp.w3i_flags;
        let path = self.map_info.active_path.clone();
        if path.is_empty() {
            self.minimap_image = crate::menuflow::minimap::MinimapImageSource::Cleared;
            return;
        }
        self.ensure_minimap_art();
        let reader = &*self.minimap_reader;
        let art = &self.minimap_art;
        let read = |entry: &str| reader(&path, entry);
        let source =
            crate::menuflow::minimap::resolve_minimap_image(Some(&path), flags, false, &read, art);
        print_minimap_source(&path, &source);
        self.minimap_image = source;
    }

    /// 在指定屏根子树内按 FDF 名查找后代帧（避免 16 屏共享同一 `FrameArena` 时全局 `find_child` 跨屏串线）。
    pub fn find_descendant_by_name(
        arena: &FrameArena,
        root: crate::fdf::cframe::FrameId,
        name: &str,
    ) -> Option<crate::fdf::cframe::FrameId> {
        let mut stack = vec![root];
        while let Some(fid) = stack.pop() {
            if arena.body(fid).fdf_name.as_deref() == Some(name) {
                return Some(fid);
            }
            for child in arena.children(fid) {
                stack.push(child);
            }
        }
        None
    }

    /// 按 `panel_mode` 同步指定屏（Skirmish 5 或 LMCreate 9）的 `MapInfoPanel` / `AdvancedOptionsPanel` 可见位（E-0321 C1 / E-0323 C3）。
    pub fn sync_panel_visibility_for_root(
        &self,
        arena: &mut FrameArena,
        root: crate::fdf::cframe::FrameId,
    ) {
        let pairs = [
            (
                "MapInfoPanel",
                self.panel_mode == SkirmishPanelMode::MapInfo,
            ),
            (
                "AdvancedOptionsPanel",
                self.panel_mode == SkirmishPanelMode::AdvancedOptions,
            ),
        ];
        for (name, visible) in pairs {
            if let Some(fid) = Self::find_descendant_by_name(arena, root, name) {
                let body = arena.body_mut(fid);
                if visible {
                    body.flags_c &= !SLOT9_GUARD_VISIBLE_MASK;
                } else {
                    body.flags_c |= 1;
                }
            }
        }
    }

    /// 按 `panel_mode` 同步 Skirmish 屏 `MapInfoPanel` / `AdvancedOptionsPanel` 可见位（E-0321 C1）。
    pub fn sync_skirmish_panel_visibility(&self, arena: &mut FrameArena) {
        let pairs = [
            (
                "MapInfoPanel",
                self.panel_mode == SkirmishPanelMode::MapInfo,
            ),
            (
                "AdvancedOptionsPanel",
                self.panel_mode == SkirmishPanelMode::AdvancedOptions,
            ),
        ];
        for (name, visible) in pairs {
            if let Some(fid) = arena.find_child(name) {
                let body = arena.body_mut(fid);
                if visible {
                    body.flags_c &= !SLOT9_GUARD_VISIBLE_MASK;
                } else {
                    body.flags_c |= 1;
                }
            }
        }
    }

    /// 屏 9 LMCreate 入场懒装载（E-0323③）：优先读偏好 `0x45`（`lan_V1`）；偏好为空时从 `Maps\` 根目录枚举并自动选首项。
    pub fn load_from_pref_or_maps_root(&mut self, prefs: &mut RuntimePreferences) -> bool {
        let path = prefs.read_text(self.browser.pref_id).unwrap_or_default();
        if !path.is_empty() {
            return self.load_from_pref(prefs);
        }
        let ok = self.browser.load_dir("Maps\\", &*self.scan);
        if ok && self.browser.selected.is_none() {
            let _ = self.browser.autoload_or_fallback(prefs, &*self.scan);
        }
        self.loaded = true;
        self.on_selection_changed(0);
        let _ = self.tick_map_info(MAPINFO_DEBOUNCE_MS + 1);
        println!(
            "MAPLIST-LOAD screen={} path=Maps\\ (pref-empty-root) ok={ok} dirs={} files={} selected={:?} (E-0323 C3)",
            self.screen_id,
            self.browser.dir_entries.len(),
            self.browser.file_entries.len(),
            self.browser.selected
        );
        ok
    }

    /// 屏 5 入场懒装载（`FUN_6f2a16f0`＋`FUN_6f29b820`）：
    /// 偏好串空时若列表尚空则结构化跳过；非空时走 `load_dir`，若回选未命中且目录内有文件则回落选首条非目录项。
    pub fn load_from_pref(&mut self, prefs: &mut RuntimePreferences) -> bool {
        let path = prefs.read_text(self.browser.pref_id).unwrap_or_default();
        if path.is_empty() {
            println!(
                "MAPLIST-SKIP reason=pref-empty id={:#x} (FUN_6f2a16f0 空串早退返 1 形——列表留空待导航，不猜缺省)",
                self.browser.pref_id
            );
            return false;
        }
        let ok = self.browser.load_dir(&path, &*self.scan);
        if ok && self.browser.selected.is_none() {
            let _ = self.browser.autoload_or_fallback(prefs, &*self.scan);
        }
        self.loaded = true;
        // 同步触发 case8 联动并推进一次装载使首帧 MapInfoPane 即有数据
        self.on_selection_changed(0);
        let _ = self.tick_map_info(MAPINFO_DEBOUNCE_MS + 1);
        println!(
            "MAPLIST-LOAD path={path} ok={ok} dirs={} files={} selected={:?} (E-0316/E-0317 装载+回落+MapInfoPane)",
            self.browser.dir_entries.len(),
            self.browser.file_entries.len(),
            self.browser.selected
        );
        ok
    }

    /// Skirmish case8 / CustomCampaign·ViewReplay·LoadSaved case2 选中联动
    /// （`FUN_6f2d9970` / `FUN_6f2db540` / `FUN_6f2dc0a0` / `FUN_6f2dbb90`；E-0317②＋E-0322②③＋E-0329③）：
    /// - 屏 13 ViewReplay：解 `.w3g` 提取地图路径传 `MapInfoPane::set_map_path` 并写玩家数 `"%d"` 到 `NumPlayersValue`；
    /// - 屏 14 LoadSaved：解 `.w3z` 提取存档摘要、地图路径与 6×u32 版本字段，解析失败标记 `needs_list_refresh`；
    /// - 屏 6 CustomCampaign：读 `.w3f` 填 `custom_campaign_info`；
    /// - 其余屏（5/9/10）：有效地图→`MapInfoPane::set_map_path`；目录/无选中→`MapInfoPane::clear`。
    pub fn on_selection_changed(&mut self, now_ms: u32) {
        if let Some(sel_row) = self.browser.selected_row {
            self.scroll.align_selected(sel_row);
            self.first_visible = self.scroll.first_visible();
        }
        self.needs_list_refresh = false;
        if self.browser.has_valid_map_selection() {
            if let Some(path) = self.browser.selected_path().map(str::to_string) {
                match self.screen_id {
                    13 => {
                        self.last_saved_meta = None;
                        let meta = (self.file_bytes_loader)(&path)
                            .as_deref()
                            .and_then(extract_w3g_metadata);
                        if let Some(m) = meta {
                            self.map_info.set_map_path(&m.map_path, now_ms);
                            self.map_info.num_players_value = m.format_num_players();
                            self.last_replay_meta = Some(m);
                        } else {
                            self.map_info.clear();
                            self.last_replay_meta = None;
                        }
                        return;
                    }
                    14 => {
                        self.last_replay_meta = None;
                        let meta = (self.file_bytes_loader)(&path)
                            .as_deref()
                            .and_then(extract_w3z_metadata);
                        if let Some(m) = meta {
                            self.map_info.save_summary = Some(m.summary.clone());
                            self.map_info.save_version_words = m.version_words;
                            self.map_info.set_map_path(&m.map_path, now_ms);
                            self.last_saved_meta = Some(m);
                        } else {
                            self.map_info.clear();
                            self.last_saved_meta = None;
                            self.needs_list_refresh = true;
                        }
                        return;
                    }
                    6 => {
                        self.map_info.set_map_path(&path, now_ms);
                        let raw = (self.w3f_loader)(&path);
                        self.custom_campaign_info = raw
                            .as_deref()
                            .and_then(|b| parse_w3f_bytes(b, 2))
                            .map(|hdr| {
                                CampaignInfoDisplay::from_w3f(
                                    &hdr,
                                    self.custom_campaign_blizzard_auth,
                                    &|k| k.to_string(),
                                )
                            });
                        return;
                    }
                    _ => {
                        self.map_info.set_map_path(&path, now_ms);
                        return;
                    }
                }
            }
        }
        self.map_info.clear();
        self.custom_campaign_info = None;
        self.last_replay_meta = None;
        self.last_saved_meta = None;
        // 清空面同拍清小地图装载体（`Clear` 语义：零叠层；R126）。
        self.minimap_image = crate::menuflow::minimap::MinimapImageSource::Cleared;
    }

    /// `CMapInfoPane::Tick`（`FUN_6f2d8330`，200ms 防抖门；E-0317⑤＋E-0321 C3/C4）。
    pub fn tick_map_info(&mut self, now_ms: u32) -> bool {
        // 字段分借（装载器只借四源，`map_info` 独占可变）。
        let loader = &*self.w3i_loader;
        let reader = &*self.minimap_reader;
        let probe = &*self.minimap_probe;
        let table = self.world_edit_table.as_ref();
        let changed = self.map_info.tick(now_ms, &|path: &str| -> MapInfoDisplay {
            load_map_info_with(path, loader, reader, probe, table)
        });
        if changed {
            // 装载体随 `LoadMapInfo` 同拍重算（`FUN_6f294f60` 在 `FUN_6f76e450` 后贴帧；R126）：
            // 屏 9＝归档真图/`.mmp` 叠加，他屏＝`Cleared`（零行为变化）。
            self.refresh_minimap_image();
        }
        changed
    }

    /// 本列表的地图信息装载闭包（`LoadMapInfo` 的产品承载：`.w3i`＋`.wts` 解析器＋小地图探针＋WorldEdit 表；
    /// 供他屏的 `MapInfoPaneState::tick` 复用同一装载源，E-0331 增补 C4 屏 8 选中联动）。
    pub fn map_info_loader(&self) -> impl Fn(&str) -> MapInfoDisplay + '_ {
        let loader = &*self.w3i_loader;
        let reader = &*self.minimap_reader;
        let probe = &*self.minimap_probe;
        let table = self.world_edit_table.as_ref();
        move |path: &str| load_map_info_with(path, loader, reader, probe, table)
    }

    /// 读取指定地图路径的 [`crate::glue::mapinfo::MapLobbyMeta`]（`.w3i`＋`.wts` 势力与初始玩家槽；
    /// 供屏 9→屏 11 创房或客机入房初始化 `TeamSetup`）。
    pub fn load_lobby_meta_for(&self, path: &str) -> Option<crate::glue::mapinfo::MapLobbyMeta> {
        let w3i = (self.w3i_loader)(path)?;
        let wts = (self.minimap_reader)(path, "war3map.wts")
            .map(|b| crate::mapload::wts::WtsTable::parse(&b));
        crate::glue::mapinfo::parse_map_lobby_meta(&w3i, wts.as_ref())
    }

    /// 为指定地图路径解析小地图归档真图（供屏 11 客机入房等非当前选中项复用 R126 同源解码链）。
    pub fn resolve_minimap_for(
        &mut self,
        path: &str,
        w3i_flags: Option<u32>,
    ) -> crate::menuflow::minimap::MinimapImageSource {
        self.ensure_minimap_art();
        let reader = &*self.minimap_reader;
        let art = &self.minimap_art;
        let read = |entry: &str| reader(path, entry);
        crate::menuflow::minimap::resolve_minimap_image(Some(path), w3i_flags, false, &read, art)
    }

    /// 屏 9 行标题源（E-0316 增补 S9ROWS-EV 闭未决2 半边：`FUN_6f76dfc0` 提取面，
    /// 2026-12-07 S9ROWS-W；E-0321 增补 Q4 补接 `war3map.wts` `TRIGSTR_` 展开）：
    /// 地图项（`type∈{0,1}`）经缓存提取，装载失败/空名回落 `title`；目录/他类项原样 `title`。
    fn extracted_row_title(&self, entry: &MapEntry) -> String {
        let is_map = entry.entry_type == ENTRY_TYPE_MAP || entry.entry_type == ENTRY_TYPE_MAP_UMS;
        if !is_map {
            return entry.title.clone();
        }
        let w3i = &*self.w3i_loader;
        let reader = &*self.minimap_reader;
        let load = move |p: &str| -> Option<(Vec<u8>, u32)> {
            let bytes = w3i(p)?;
            let info =
                crate::mapload::w3i::parse_w3i_info(&bytes, crate::mapload::w3i::W3I_SEGMENTS_FULL)
                    .ok()?;
            if info.cstr_08.is_empty() {
                return None;
            }
            let raw_name = String::from_utf8_lossy(&info.cstr_08).into_owned();
            let expanded = match reader(p, "war3map.wts") {
                Some(wb) => crate::mapload::wts::WtsTable::parse(&wb).expand_in_place(&raw_name),
                None => raw_name,
            };
            if expanded.is_empty() {
                None
            } else {
                Some((expanded.into_bytes(), 0))
            }
        };
        self.display_name_cache
            .borrow_mut()
            .extract(&entry.name, load, |_| true)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| entry.title.clone())
    }

    /// 选中地图全路径（Play 链装载请求行承载源；`FUN_6f29be90` 面）。
    pub fn selected_map_path(&self) -> Option<&str> {
        self.browser.selected_path()
    }

    /// 查找指定名帧在当前屏树内的像素矩形（启用 E-0315 自适应文本布局，防锚定于无显式尺寸 TEXT 的容器丢解）。
    /// 内置估测形（无测量器——测试/无字体档）；运行期命中面走 [`Self::container_rect`]。
    pub fn find_container_rect(
        arena: &FrameArena,
        tree: &FrameTree,
        root: crate::fdf::cframe::FrameId,
        host: LayoutRect,
        ui_scale: f32,
        frame_name: &str,
    ) -> Option<[f32; 4]> {
        Self::find_container_rect_with_xy(
            arena,
            tree,
            root,
            host,
            UiScale::uniform(ui_scale),
            frame_name,
            None,
        )
    }

    /// 分轴定标版 [`Self::find_container_rect`]。
    pub fn find_container_rect_xy(
        arena: &FrameArena,
        tree: &FrameTree,
        root: crate::fdf::cframe::FrameId,
        host: LayoutRect,
        ui_scale: UiScale,
        frame_name: &str,
    ) -> Option<[f32; 4]> {
        Self::find_container_rect_with_xy(arena, tree, root, host, ui_scale, frame_name, None)
    }

    /// [`Self::find_container_rect`] 带测量器形（`measurer`＝文本真测回调，`None`＝估测）。
    pub fn find_container_rect_with(
        arena: &FrameArena,
        tree: &FrameTree,
        root: crate::fdf::cframe::FrameId,
        host: LayoutRect,
        ui_scale: f32,
        frame_name: &str,
        measurer: Option<&crate::render::frameui::widgets::TextSizeFn<'_>>,
    ) -> Option<[f32; 4]> {
        Self::find_container_rect_with_xy(
            arena,
            tree,
            root,
            host,
            UiScale::uniform(ui_scale),
            frame_name,
            measurer,
        )
    }

    /// 分轴定标版 [`Self::find_container_rect_with`]。
    pub fn find_container_rect_with_xy(
        arena: &FrameArena,
        tree: &FrameTree,
        root: crate::fdf::cframe::FrameId,
        host: LayoutRect,
        ui_scale: UiScale,
        frame_name: &str,
        measurer: Option<&crate::render::frameui::widgets::TextSizeFn<'_>>,
    ) -> Option<[f32; 4]> {
        let adaptive = WidgetRenderOverlay::adaptive(measurer);
        let rects = layout_px_rects_with_widgets_xy(arena, tree, root, host, ui_scale, &adaptive);
        rects.into_iter().find_map(|(fid, r)| {
            (arena.body(fid).fdf_name.as_deref() == Some(frame_name)).then_some(r)
        })
    }

    /// 本列表的容器像素矩形（自适应文本布局＋本状态体持有的真测回调——与
    /// [`Self::build_render_overlay`] 渲染面同一测量器，第 106 轮 ②）。
    pub fn container_rect(
        &self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: crate::fdf::cframe::FrameId,
        host: LayoutRect,
        ui_scale: f32,
        frame_name: &str,
    ) -> Option<[f32; 4]> {
        self.container_rect_xy(
            arena,
            tree,
            root,
            host,
            UiScale::uniform(ui_scale),
            frame_name,
        )
    }

    /// 分轴定标版 [`Self::container_rect`]。
    pub fn container_rect_xy(
        &self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: crate::fdf::cframe::FrameId,
        host: LayoutRect,
        ui_scale: UiScale,
        frame_name: &str,
    ) -> Option<[f32; 4]> {
        Self::find_container_rect_with_xy(
            arena,
            tree,
            root,
            host,
            ui_scale,
            frame_name,
            self.text_measurer.map(|h| h.0),
        )
    }

    /// E-0317/E-0320：构建单人文件列表屏渲染叠加层（列表容器可见行＋`MapInfoPaneContainer` 图标）。
    pub fn build_render_overlay(
        &self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: crate::fdf::cframe::FrameId,
        host: LayoutRect,
        ui_scale: f32,
    ) -> WidgetRenderOverlay<'static> {
        self.build_render_overlay_xy(arena, tree, root, host, UiScale::uniform(ui_scale))
    }

    /// 分轴定标版 [`Self::build_render_overlay`]。
    pub fn build_render_overlay_xy(
        &self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: crate::fdf::cframe::FrameId,
        host: LayoutRect,
        ui_scale: UiScale,
    ) -> WidgetRenderOverlay<'static> {
        let mut overlay = WidgetRenderOverlay::adaptive(self.text_measurer.map(|h| h.0));
        let rects = layout_px_rects_with_widgets_xy(arena, tree, root, host, ui_scale, &overlay);
        let list_rect = rects.iter().find_map(|&(fid, r)| {
            (arena.body(fid).fdf_name.as_deref() == Some(self.container_frame)).then_some(r)
        });
        let info_rect = rects.iter().find_map(|&(fid, r)| {
            (arena.body(fid).fdf_name.as_deref() == Some(MAP_INFO_PANE_CONTAINER_FRAME))
                .then_some(r)
        });

        if let Some(lr) = list_rect {
            // 屏 9＝`CListBoxWar3` 槽 72 钉面（E-0169 增补 S9ROWS-EV Q1/Q2＋E-0317 增补
            // S9ROWS-EV Q7 行子件；2026-12-07 S9ROWS-W）；他屏＝旧承载零变化。
            let pinned = self.screen_id == 9;
            let row_h = (ROW_HEIGHT_UI * ui_scale.y).max(1.0);
            let visible_cap = if pinned {
                listbox_layout::visible_cap_ui((lr[3] - lr[1]) / ui_scale.y)
            } else {
                (((lr[3] - lr[1]) / row_h).floor().max(0.0)) as usize
            };
            let total = self.browser.row_count();
            let sel_bg = argb_to_rgba_f32(COLOR_SEL_HIGHLIGHT_BG);
            // 影偏移换算（E-0234① 承载＋y 翻转；emit.rs 同式）。
            let to_screen_delta = |off: [f32; 2]| -> [f32; 2] {
                let d = shadow_offset_e0234_xy(off, ui_scale);
                [d[0], -d[1]]
            };
            let name_shadow = to_screen_delta(ROW_NAME_SHADOW_OFFSET_UI);
            let badge_shadow = to_screen_delta(ROW_BADGE_SHADOW_OFFSET_UI);
            for slot_i in 0..visible_cap {
                let row_idx = self.first_visible + slot_i;
                if row_idx >= total {
                    break;
                }
                let Some(entry) = self.browser.entry_at(row_idx) else {
                    break;
                };
                let (row_px, icon_px) = if pinned {
                    let rp = listbox_layout::row_rect_px_xy(lr, ui_scale, slot_i);
                    (rp, listbox_row_icon_rect_px_xy(rp, ui_scale))
                } else {
                    let y0 = lr[1] + slot_i as f32 * row_h;
                    let y1 = (y0 + row_h).min(lr[3]);
                    let icon_w = (ROW_HEIGHT_UI * ui_scale.x).max(1.0);
                    (
                        [lr[0], y0, lr[2], y1],
                        [lr[0], y0, (lr[0] + icon_w).min(lr[2]), y1],
                    )
                };
                let selected = self.browser.selected_row == Some(row_idx);
                let text_col = argb_to_rgba_f32(row_effective_text_color(
                    entry,
                    selected,
                    self.focused,
                    true,
                ));
                // 屏 9 行标题＝显示名提取面（地图项）；他屏＝`title` 承载原样。
                let text = if pinned {
                    self.extracted_row_title(entry)
                } else {
                    entry.title.clone()
                };
                let (text_pad_px, badge_color, text_shadow_delta_px, badge_shadow_delta_px) =
                    if pinned {
                        (
                            Some(ROW_ITEM_TEXT_GAP_UI * ui_scale.x),
                            Some(argb_to_rgba_f32(COLOR_ROW_BADGE)),
                            Some(name_shadow),
                            Some(badge_shadow),
                        )
                    } else {
                        (None, None, None, None)
                    };
                overlay.map_list_rows.push(MapListRowOverlay {
                    row_px,
                    icon_px,
                    icon_tex: row_icon_for_type(entry.entry_type),
                    selected,
                    sel_bg_color: sel_bg,
                    text,
                    text_color: text_col,
                    badge: row_badge_text(entry),
                    text_pad_px,
                    badge_color,
                    text_shadow_delta_px,
                    badge_shadow_delta_px,
                });
            }
        }

        if let (Some(ir), Some(disp)) = (info_rect, self.map_info.display.as_ref()) {
            let icon_w = (ROW_HEIGHT_UI * ui_scale.x).max(12.0);
            let icon_h = (ROW_HEIGHT_UI * ui_scale.y).max(12.0);
            let mut x_cursor = ir[0] + 4.0;
            let y0 = ir[1] + 4.0;
            // E-0331 C2′：屏 9 顶行三帧（`MaxPlayersIcon`/`MapNameValue`/`AuthIcon`）自本刀起由
            // `MapInfoPane` 子屏承载（`LoadMapInfo` 顶行居中定位＋FDF 静态链），本面的左上角
            // 启发式摆位不再叠画，防双画。
            let host_icons = self.screen_id != 9;
            if let (true, Some(tex)) = (host_icons, disp.auth_icon) {
                overlay.map_info_icons.push(MapInfoIconOverlay {
                    dst_px: [x_cursor, y0, x_cursor + icon_w, y0 + icon_h],
                    tex,
                });
                x_cursor += icon_w + 4.0;
            }
            if let (true, Some(tex)) = (host_icons, disp.max_players_icon) {
                overlay.map_info_icons.push(MapInfoIconOverlay {
                    dst_px: [x_cursor, y0, x_cursor + icon_w, y0 + icon_h],
                    tex,
                });
            }
            // E-0321 C4：`MinimapImage` 占位贴图叠层（`Minimap-Unknown.blp`；归档内 TGA/BLP 解码沿留）。
            // 屏 9 自 E-0331 C2 起由 `MapInfoPane` 子屏承载（`MinimapImage` 帧位＝`Layout`
            // 写序列），本面不再叠占位图，防双画。
            if let (true, Some(mm_tex)) =
                (self.screen_id != 9, disp.minimap_source.placeholder_tex())
            {
                let mm_rect = rects
                    .iter()
                    .find_map(|&(fid, r)| {
                        (arena.body(fid).fdf_name.as_deref() == Some("MinimapImage")).then_some(r)
                    })
                    .unwrap_or_else(|| {
                        let side = (ir[2] - ir[0]).min(ir[3] - ir[1]).min(128.0).max(32.0);
                        [
                            ir[2] - side - 4.0,
                            ir[1] + 4.0,
                            ir[2] - 4.0,
                            ir[1] + 4.0 + side,
                        ]
                    });
                overlay.map_info_icons.push(MapInfoIconOverlay {
                    dst_px: mm_rect,
                    tex: mm_tex,
                });
            }
        }

        if self.screen_id == 6 {
            if let Some(cinfo) = self.custom_campaign_info.as_ref() {
                let camp_info_rect = rects.iter().find_map(|&(fid, r)| {
                    matches!(
                        arena.body(fid).fdf_name.as_deref(),
                        Some("CampaignInfoPane")
                            | Some("CampaignInfoPaneContainer")
                            | Some("CampaignInfoPanel")
                            | Some("MapInfoPaneContainer")
                    )
                    .then_some(r)
                });
                let icon_w = (ROW_HEIGHT_UI * ui_scale.x).max(12.0);
                let icon_h = (ROW_HEIGHT_UI * ui_scale.y).max(12.0);
                let auth_rect = rects
                    .iter()
                    .find_map(|&(fid, r)| {
                        (arena.body(fid).fdf_name.as_deref() == Some("AuthIcon")).then_some(r)
                    })
                    .or_else(|| {
                        camp_info_rect.map(|ir| {
                            [
                                ir[0] + 4.0,
                                ir[1] + 4.0,
                                ir[0] + 4.0 + icon_w,
                                ir[1] + 4.0 + icon_h,
                            ]
                        })
                    });
                if let Some(auth_r) = auth_rect {
                    overlay.map_info_icons.push(MapInfoIconOverlay {
                        dst_px: auth_r,
                        tex: cinfo.auth_icon,
                    });
                }
                if let Some(mm_tex) = cinfo.minimap_source.placeholder_tex() {
                    let mm_rect = rects
                        .iter()
                        .find_map(|&(fid, r)| {
                            (arena.body(fid).fdf_name.as_deref() == Some("MinimapImage"))
                                .then_some(r)
                        })
                        .or_else(|| {
                            camp_info_rect.map(|ir| {
                                let side = (ir[2] - ir[0]).min(ir[3] - ir[1]).min(128.0).max(32.0);
                                [
                                    ir[2] - side - 4.0,
                                    ir[1] + 4.0,
                                    ir[2] - 4.0,
                                    ir[1] + 4.0 + side,
                                ]
                            })
                        });
                    if let Some(mm_r) = mm_rect {
                        overlay.map_info_icons.push(MapInfoIconOverlay {
                            dst_px: mm_r,
                            tex: mm_tex,
                        });
                    }
                }
            }
        }

        overlay
    }

    /// E-0317 C3：处理屏 5 鼠标左键点击（`MapListContainer` 行命中→单击选行/双击导航或 Play）。
    #[allow(clippy::too_many_arguments)]
    #[allow(clippy::too_many_arguments)]
    pub fn handle_click(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: crate::fdf::cframe::FrameId,
        host: LayoutRect,
        ui_scale: f32,
        x: f32,
        y: f32,
        now_ms: u32,
        prefs: &mut RuntimePreferences,
    ) -> SkirmishMapClickOutcome {
        self.handle_click_xy(
            arena,
            tree,
            root,
            host,
            UiScale::uniform(ui_scale),
            x,
            y,
            now_ms,
            prefs,
        )
    }

    /// 分轴定标版 [`Self::handle_click`]。
    #[allow(clippy::too_many_arguments)]
    pub fn handle_click_xy(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: crate::fdf::cframe::FrameId,
        host: LayoutRect,
        ui_scale: UiScale,
        x: f32,
        y: f32,
        now_ms: u32,
        prefs: &mut RuntimePreferences,
    ) -> SkirmishMapClickOutcome {
        let Some(lr) =
            self.container_rect_xy(arena, tree, root, host, ui_scale, self.container_frame)
        else {
            return SkirmishMapClickOutcome::NotHandled;
        };
        if x < lr[0] || x > lr[2] || y < lr[1] || y > lr[3] {
            return SkirmishMapClickOutcome::NotHandled;
        }
        let row_h = (ROW_HEIGHT_UI * ui_scale.y).max(1.0);
        // 屏 9＝槽 72 钉面行带（四向内缩 0.013125f 按分轴换算）；他屏＝旧承载容器全域。
        let hit_band = if self.screen_id == 9 {
            let inset_x = crate::glue::maplist::LIST_BOX_INSET_UI * ui_scale.x;
            let inset_y = crate::glue::maplist::LIST_BOX_INSET_UI * ui_scale.y;
            [
                lr[0] + inset_x,
                lr[1] + inset_y,
                lr[2] - inset_x,
                lr[3] - inset_y,
            ]
        } else {
            lr
        };
        let Some(row) = hit_test_row(
            hit_band,
            row_h,
            self.first_visible,
            self.browser.row_count(),
            x,
            y,
        ) else {
            return SkirmishMapClickOutcome::Consumed;
        };
        self.focused = true;
        let is_double = self.last_click.is_some_and(|(prev_row, prev_ms)| {
            prev_row == row && now_ms.saturating_sub(prev_ms) <= DOUBLE_CLICK_WINDOW_MS
        });
        self.last_click = Some((row, now_ms));

        let _ = self.browser.select_row(row, prefs);
        self.on_selection_changed(now_ms);

        if is_double {
            self.last_click = None;
            match self.browser.double_click_action() {
                MapListDoubleClickAction::PlayFile => {
                    println!(
                        "MAPLIST-DBLCLICK action=play path={:?} (E-0317③ CMapList::vt[3] type 0..4→Play)",
                        self.selected_map_path()
                    );
                    return SkirmishMapClickOutcome::PlayFile;
                }
                MapListDoubleClickAction::DescendDir(dir_name) => {
                    self.browser.descend_token(&dir_name);
                    let ok = self.browser.reload_current(&*self.scan);
                    self.scroll.reset_to_top();
                    self.first_visible = 0;
                    self.on_selection_changed(now_ms);
                    println!(
                        "MAPLIST-DBLCLICK action=descend dir={dir_name} ok={ok} (E-0317③ type=5→FUN_6f2920f0)"
                    );
                }
                MapListDoubleClickAction::DirUp => {
                    let _ = self.handle_backspace(now_ms);
                }
                MapListDoubleClickAction::None => {}
            }
        }
        SkirmishMapClickOutcome::Consumed
    }

    /// E-0317 C3：Backspace（`key == 8` / `0x202`）触发 `FUN_6f292190` 目录上行＋重建列表。
    pub fn handle_backspace(&mut self, now_ms: u32) -> bool {
        if !self.browser.dir_up() {
            return false;
        }
        let ok = self.browser.reload_current(&*self.scan);
        self.scroll.reset_to_top();
        self.first_visible = 0;
        self.on_selection_changed(now_ms);
        println!(
            "MAPLIST-DIRUP depth={} sub={} ok={ok} (E-0317③ FUN_6f292190)",
            self.browser.dir_depth, self.browser.sub_path
        );
        true
    }
}
