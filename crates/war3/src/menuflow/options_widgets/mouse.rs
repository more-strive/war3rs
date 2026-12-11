//! OptionsWidgetsState·鼠标按下/移动/释放与分辨率确认弹窗（`impl OptionsWidgetsState` 分文件承载，E-0315 C1–C5）。

use super::*;

impl OptionsWidgetsState {
    /// 鼠标按下（负责滑条开始拖拽、展开菜单外点击关闭、或拦截确认弹窗）。
    #[allow(clippy::too_many_arguments)]
    pub fn handle_mouse_press(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: f32,
        x: f32,
        y: f32,
        now_secs: f64,
    ) -> Option<Vec<OptionsWidgetEffect>> {
        self.handle_mouse_press_xy(
            arena,
            tree,
            root,
            host,
            UiScale::uniform(ui_scale),
            x,
            y,
            now_secs,
        )
    }

    /// 分轴定标版 [`Self::handle_mouse_press`]。
    #[allow(clippy::too_many_arguments)]
    pub fn handle_mouse_press_xy(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: UiScale,
        x: f32,
        y: f32,
        now_secs: f64,
    ) -> Option<Vec<OptionsWidgetEffect>> {
        self.handle_mouse_press_impl(arena, tree, root, host, ui_scale, x, y, now_secs, false)
    }

    /// 窗口和无头路由提供成对边沿，分辨率标题在抬起时激活。
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn route_mouse_press_xy(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: UiScale,
        x: f32,
        y: f32,
        now_secs: f64,
    ) -> Option<Vec<OptionsWidgetEffect>> {
        self.handle_mouse_press_impl(arena, tree, root, host, ui_scale, x, y, now_secs, true)
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn handle_mouse_press_impl(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: UiScale,
        x: f32,
        y: f32,
        now_secs: f64,
        defer_resolution_title: bool,
    ) -> Option<Vec<OptionsWidgetEffect>> {
        self.resolution_release = None;
        // 1. 若确认弹窗打开：模态拦截（外部按键由 confirm_click 处理）。
        if self.confirm.open {
            return Some(Vec::new());
        }
        // 2. 若有展开的下拉菜单：优先处理菜单项点击或菜单外关闭。
        if let Some(pfid) = self.open_popup {
            if defer_resolution_title
                && self
                    .popups
                    .get(&pfid)
                    .is_some_and(|p| p.0 == "ResolutionMenu")
            {
                self.consume_resolution_release();
            }
            if let Some((menu_px, item_px)) = self.last_open_popup_rect.clone() {
                if point_in_rect(menu_px, x, y) {
                    if let Some(idx) = item_px.iter().position(|r| point_in_rect(*r, x, y)) {
                        return Some(self.apply_popup_pick(pfid, idx, now_secs));
                    }
                    return Some(vec![OptionsWidgetEffect::VisualOnly]);
                }
            }
            if let Some((_, _, _, pm)) = self.popups.get_mut(&pfid) {
                pm.close_menu();
            }
            self.open_popup = None;
            self.last_open_popup_rect = None;
            return Some(vec![OptionsWidgetEffect::VisualOnly]);
        }

        let overlay = self.build_render_overlay_xy(arena, tree, root, host, ui_scale);
        let rects = layout_px_rects_with_widgets_xy(arena, tree, root, host, ui_scale, &overlay);
        let rect_map: HashMap<FrameId, [f32; 4]> = rects.iter().copied().collect();

        // 3. 命中 Slider（轨道或 Thumb）→ 立即按 FUN_6f0ab440 算值并进入拖拽态。
        for (&sfid, (sname, pref_id, case, sl)) in &mut self.sliders {
            let Some(&sr) = rect_map.get(&sfid) else {
                continue;
            };
            if !point_in_rect(sr, x, y) {
                continue;
            }
            let thumb_len_ui = tree
                .nodes()
                .iter()
                .find(|n| n.name.as_deref() == Some(sname.as_str()))
                .and_then(|n| slider_thumb_frame_name(n))
                .and_then(|tn| tree.nodes().iter().find(|n| n.name.as_deref() == Some(tn)))
                .and_then(|tn| {
                    if sl.layout == SliderLayout::Horizontal {
                        tn.layout.width.map(|v| v as f32)
                    } else {
                        tn.layout.height.map(|v| v as f32)
                    }
                })
                .unwrap_or(0.016);
            let ev = update_slider_from_px(sl, sr, thumb_len_ui, ui_scale, x, y);
            self.dragging_slider = Some(sfid);
            // 焦点舞步对合（MENU-FOCUS2-W；E-0244④ 槽14 基座门＋E-0325 增补六事实㉓）：
            // CSlider ctor 拇指＋滑条自身各 `push 0x80`（站 `0x6f0aaf41/0x6f0aaf86`＝
            // 域B bit7 置位站普查三类之一）⇒ 槽14 基座门（`0x6f0bec20`）→焦点舞步
            // `FUN_6f09cca0`→槽43 试接 `0x6f0beed0` 域B bit7 阻断→改派路＝环走查
            // 查得帧→`FUN_6f09cca0(查得,1,…)` 移交／查不得→ret 0 自拒＝零焦点写
            // （E-0325 增补九事实㉞＝查得帧＝焦点环链上从起点沿链步进的第一个
            // `(+0xb0)&3==0` 帧〔Tab 序号环序〕，非串边即时解析；屏 3 串环全按钮
            // ＝查得支落点域为按钮＝产品无按钮焦点面⇒可见面等价于编辑框失焦，
            // 查不得支＝编辑框保持——两支之界＝TABFOCUSNODE 环成员资格与逐帧
            // 低位态〔增补九沿留2/4 运行期展布沿留，MENU-FOCUS4-W R181 登记〕）
            // →旧焦点（编辑框）槽44 失焦＝`FUN_6f0b0260(0)` 光标隐。产品窄承载
            // ＝编辑框失焦（按查得支对合承载）。
            blur_focused_editbox(&mut self.editboxes, &mut self.focused_editbox);
            return Some(vec![OptionsWidgetEffect::PrefEdited {
                pref_id: *pref_id,
                value: ev.value.round() as i32,
                case: *case,
            }]);
        }

        // 4. 命中 CheckBox → 按 CCheckBox::slot59 翻转并通知。
        for (&cfid, (_, pref_id, case, cb)) in &mut self.checkboxes {
            let Some(&cr) = rect_map.get(&cfid) else {
                continue;
            };
            if point_in_rect(cr, x, y) {
                // 焦点舞步对合（MENU-FOCUS2-W）：CGlueCheckBoxWar3 ctor 无域B bit7 站
                // （置位站普查恰三类＝CSlider 拇指+滑条／CScrollBar inc+dec／屏 11
                // ChatTextArea，E-0325 增补六事实㉓）∧域A bit0 全控件 ctor 缺省 1
                // （站 `0x6f0bde98`）⇒ 槽14 舞步→槽43 试接接受（域A|=2）→焦点移交
                // 复选框→旧焦点槽44 失焦。
                blur_focused_editbox(&mut self.editboxes, &mut self.focused_editbox);
                if let Some(ev) = cb.click_toggle() {
                    return Some(vec![OptionsWidgetEffect::PrefEdited {
                        pref_id: *pref_id,
                        value: i32::from(ev.checked),
                        case: *case,
                    }]);
                }
                return Some(Vec::new());
            }
        }

        // 5. 命中 PopupMenu → 展开 CMenu（E-0315 事实④ slot3 接标题按钮
        // 0x40090064→`OpenMenu 0x6f0b4020`＝写 `min_width(+0x20c)` 并 Show；
        // 命中域＝CPopupMenu 控件矩形——可见蓝底 Backdrop 是装饰帧非控件）。
        for (&pfid, (pname, _, _, pm)) in &mut self.popups {
            let Some(&pr) = rect_map.get(&pfid) else {
                continue;
            };
            if point_in_rect(pr, x, y) {
                // 焦点舞步对合（MENU-FOCUS2-W）：CPopupMenu ctor 无域B bit7 站（普查恰
                // 三类外，E-0325 增补六事实㉓）⇒ 槽14 舞步→槽43 试接接受→焦点移交
                // 下拉控件→旧焦点槽44 失焦。
                blur_focused_editbox(&mut self.editboxes, &mut self.focused_editbox);
                if defer_resolution_title && pname == "ResolutionMenu" {
                    self.resolution_release = Some(ResolutionRelease::Title(pfid));
                    return Some(Vec::new());
                }
                let w_ui = (pr[2] - pr[0]) / ui_scale.x;
                let (items, enabled) = (pm.items.len(), pm.enabled);
                pm.open_menu(w_ui);
                println!(
                    "OPTIONS-POPUP-HIT tab={:?} name={pname} frame={} at=({x},{y}) rect={pr:?} enabled={enabled} items={items} open={}",
                    self.active_tab, pfid.0, pm.open
                );
                if pm.open {
                    self.open_popup = Some(pfid);
                }
                return Some(vec![OptionsWidgetEffect::VisualOnly]);
            }
        }

        // 6. 命中 EditBox → 获焦。
        for (&efid, (_, _, eb)) in &mut self.editboxes {
            let Some(&er) = rect_map.get(&efid) else {
                continue;
            };
            if point_in_rect(er, x, y) {
                // 命中按下＝槽 14 `FUN_6f0afa70` → `FUN_6f0b0260(编辑框, 1)`（光标立显、闪烁相位归零）。
                eb.set_focused(true);
                eb.move_end();
                self.focused_editbox = Some(efid);
                return Some(vec![OptionsWidgetEffect::VisualOnly]);
            }
        }
        // 焦点舞步形（MENU-FOCUS2-W；E-0244④）：非命中（空白处）零焦点写——屏根按下
        // ＝CSimpleFrame 槽14 `0x6f0b9b50` rect 自测（无子命中无舞步）／CScreenFrame
        // thunk 族尾跳 fire 重派发（E-0244④），均不变焦点；R169「屏 3 空白处点击焦点
        // 面」粗模型 `blur_editbox()` 撤销（R174 沿留项清账）。命中注册按钮/列表行的
        // 焦点移交由 `consume_click` 注册控件命中支承载（相位近似，`mouse.rs`）。
        None
    }

    /// 焦点编辑框失焦（`FUN_6f0b0260(编辑框, 0)`：光标帧隐、闪烁使能清零）。
    pub(super) fn blur_editbox(&mut self) {
        blur_focused_editbox(&mut self.editboxes, &mut self.focused_editbox);
    }

    /// `consume_click` 注册控件命中支承载（MENU-FOCUS2-W）：屏 3 widget 层未命中落回
    /// 常规按钮链后，命中注册控件（按钮 ctor 无域B bit7 站＝E-0169④ ctor 站普查／
    /// E-0325 增补六事实㉓）⇒ 槽14 舞步焦点移交该控件→旧焦点槽44 失焦。相位近似＝
    /// 槽14 按下舞步以 click 配对承载（单响等价；drag-out 按下坐标同判，`mouse.rs`）。
    pub(crate) fn blur_editbox_for_control_click(&mut self) {
        blur_focused_editbox(&mut self.editboxes, &mut self.focused_editbox);
    }

    /// 鼠标移动（拖拽滑条实时改值、展开菜单项悬停高亮）。
    #[allow(clippy::too_many_arguments)]
    pub fn handle_mouse_move(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: f32,
        x: f32,
        y: f32,
    ) -> Option<Vec<OptionsWidgetEffect>> {
        self.handle_mouse_move_xy(arena, tree, root, host, UiScale::uniform(ui_scale), x, y)
    }

    /// 分轴定标版 [`Self::handle_mouse_move`]。
    #[allow(clippy::too_many_arguments)]
    pub fn handle_mouse_move_xy(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: UiScale,
        x: f32,
        y: f32,
    ) -> Option<Vec<OptionsWidgetEffect>> {
        if let Some(sfid) = self.dragging_slider {
            let overlay = self.build_render_overlay_xy(arena, tree, root, host, ui_scale);
            let rects =
                layout_px_rects_with_widgets_xy(arena, tree, root, host, ui_scale, &overlay);
            if let Some(&(_, sr)) = rects.iter().find(|(id, _)| *id == sfid) {
                if let Some((sname, pref_id, case, sl)) = self.sliders.get_mut(&sfid) {
                    let thumb_len_ui = tree
                        .nodes()
                        .iter()
                        .find(|n| n.name.as_deref() == Some(sname.as_str()))
                        .and_then(|n| slider_thumb_frame_name(n))
                        .and_then(|tn| tree.nodes().iter().find(|n| n.name.as_deref() == Some(tn)))
                        .and_then(|tn| {
                            if sl.layout == SliderLayout::Horizontal {
                                tn.layout.width.map(|v| v as f32)
                            } else {
                                tn.layout.height.map(|v| v as f32)
                            }
                        })
                        .unwrap_or(0.016);
                    let prev = sl.value;
                    let ev = update_slider_from_px(sl, sr, thumb_len_ui, ui_scale, x, y);
                    if ev.value.to_bits() != prev.to_bits() {
                        return Some(vec![OptionsWidgetEffect::PrefEdited {
                            pref_id: *pref_id,
                            value: ev.value.round() as i32,
                            case: *case,
                        }]);
                    }
                }
            }
            return Some(Vec::new());
        }
        if let Some(pfid) = self.open_popup {
            if let Some((_, item_px)) = &self.last_open_popup_rect {
                let next_hover = item_px.iter().position(|r| point_in_rect(*r, x, y));
                if let Some((_, _, _, pm)) = self.popups.get_mut(&pfid) {
                    if pm.hover_index != next_hover {
                        pm.hover_index = next_hover;
                        return Some(vec![OptionsWidgetEffect::VisualOnly]);
                    }
                }
            }
        }
        None
    }

    /// 鼠标抬起结束滑条拖拽。
    pub fn handle_mouse_release(&mut self) -> bool {
        self.dragging_slider.take().is_some()
    }

    /// 已处理项目或确认框按下，抬起归同一控件。
    pub(crate) fn consume_resolution_release(&mut self) {
        self.resolution_release = Some(ResolutionRelease::Consumed);
    }

    /// E-0315④：标题按钮完成一次同框点击后发 0x40090064。
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn handle_resolution_release(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: UiScale,
        x: f32,
        y: f32,
    ) -> Option<Vec<OptionsWidgetEffect>> {
        let ResolutionRelease::Title(frame) = self.resolution_release.take()? else {
            return Some(Vec::new());
        };
        if self.active_tab != Some(1) {
            return Some(Vec::new());
        }
        let overlay = self.build_render_overlay_xy(arena, tree, root, host, ui_scale);
        let rects = layout_px_rects_with_widgets_xy(arena, tree, root, host, ui_scale, &overlay);
        let Some((_, rect)) = rects
            .into_iter()
            .find(|&(id, r)| id == frame && point_in_rect(r, x, y))
        else {
            return Some(Vec::new());
        };
        let (_, _, _, popup) = self.popups.get_mut(&frame)?;
        popup.open_menu((rect[2] - rect[0]) / ui_scale.x);
        println!(
            "OPTIONS-RESOLUTION-HIT tab={:?} frame={} at=({x},{y}) rect={rect:?} enabled={} items={} open={}",
            self.active_tab, frame.0, popup.enabled, popup.items.len(), popup.open
        );
        if popup.open {
            self.open_popup = Some(frame);
        }
        Some(vec![OptionsWidgetEffect::VisualOnly])
    }
}
