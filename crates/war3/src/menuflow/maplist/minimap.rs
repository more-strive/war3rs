//! SkirmishMapListState·滚动窗/滚轮/小地图装填（`impl SkirmishMapListState` 分文件承载，2026-11 随迁）。

use super::*;

impl SkirmishMapListState {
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
    pub(super) fn ensure_minimap_art(&mut self) {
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
        let install_root =
            match crate::loader::installroot::InstallRoot::locate_from_exe_path(&root) {
                Ok(r) => r,
                Err(e) => {
                    println!("MINIMAP-ART-ERROR reason=install-root err={e:?} root={root}");
                    return;
                }
            };
        if let Err(e) = crate::loader::installroot::open_archive_chain(&mut chain, &install_root) {
            println!("MINIMAP-ART-ERROR reason=archive-chain err={e:?} root={root}");
            return;
        }
        let base = PathBuf::from(install_root.base());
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
    pub(super) fn refresh_minimap_image(&mut self) {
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
}
