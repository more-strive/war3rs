//! SkirmishMapListState·构造与装载器注入（`impl SkirmishMapListState` 分文件承载，2026-11 随迁）。

use super::*;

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
        browser.init_mode(FilterMode::Maps, None, false);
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
            subscreens: crate::menuflow::lan::LanSubScreens::default(),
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
}
