//! SkirmishMapListState·点击/退格输入（`impl SkirmishMapListState` 分文件承载，2026-11 随迁）。

use super::*;

impl SkirmishMapListState {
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
