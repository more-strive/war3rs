//! SkirmishMapListState·列表/选中/地图信息/容器矩形（`impl SkirmishMapListState` 分文件承载，2026-11 随迁）。

use super::*;

impl SkirmishMapListState {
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
    /// 空偏好保留初始根目录并消费首帧重建旗（E-0320 Q2 / E-0169 slot11）。
    /// 非空时走 `load_dir`，回选未命中时尝试选首条非目录项。
    pub fn load_from_pref(&mut self, prefs: &mut RuntimePreferences) -> bool {
        let path = prefs.read_text(self.browser.pref_id).unwrap_or_default();
        let ok = if path.is_empty() {
            let ok = self.browser.reload_current(&*self.scan);
            println!(
                "MAPLIST-ROOT path={} ok={ok} dirs={} files={} (E-0320 Q2 / E-0169 slot11)",
                self.browser.current_dir, self.browser.dir_entries.len(), self.browser.file_entries.len()
            );
            ok
        } else {
            let ok = self.browser.load_dir(&path, &*self.scan);
            if ok && self.browser.selected.is_none() {
                let _ = self.browser.autoload_or_fallback(prefs, &*self.scan);
            }
            println!(
                "MAPLIST-LOAD path={path} ok={ok} dirs={} files={} selected={:?} (E-0316/E-0317 装载+回落+MapInfoPane)",
                self.browser.dir_entries.len(), self.browser.file_entries.len(), self.browser.selected
            );
            ok
        };
        self.loaded = true;
        // 同步触发 case8 联动并推进一次装载使首帧 MapInfoPane 即有数据
        self.on_selection_changed(0);
        let _ = self.tick_map_info(MAPINFO_DEBOUNCE_MS + 1);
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
    pub(super) fn extracted_row_title(&self, entry: &MapEntry) -> String {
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
}
