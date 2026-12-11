//! 局域网四屏·LanCreateExtras 与速度键表/滑条辅助（`menuflow::lan::create`；2026-12-11 自 `lan.rs` 外移；
//! E-0323③；私有方法升 `pub(super)`＝原 lan 内私有等价可见域）。

use super::*;

/// 屏 9 `LocalMultiplayerCreate` 附加控件态（`GameSpeedSlider` + 7 对高级选项点击；E-0323 C3）。
///
/// 不派生 `Clone`：[`Self::subscreens`] 持非 `Clone` 的独立帧池（E-0331 C1）。
///
/// 滑条面（LMCREATE-W，2026-12-06；E-0315 事实③＋契约 C3）：[`Self::new`] 取 `CSlider`
/// ctor 缺省，[`Self::apply_fdf_slider`] 读 FDF 属性（屏 9 语料 `0..=2`／步进 `1`／
/// `SliderInitialValue 2`／拇指 `0.016`）；入屏标签＝槽 55 入屏序内的 `FUN_6f2e6440`
/// （E-0331 事实①）。
#[derive(Debug)]
pub struct LanCreateExtras {
    /// `GameSpeedSlider`（值域/步进/初值来自 FDF apply）。
    pub speed_slider: SliderState,
    /// 当前速度档整数值（`0=SLOW / 1=NORMAL / 2=FAST`；键 `UNKNOWN` 时保持前值）。
    pub game_speed: u8,
    /// 当前速度本地化显示文本（`FUN_6f2e6440` 写入 `GameSpeedValue` 的串）。
    pub speed_label: String,
    /// 四键本地化文本表 `[SLOW, NORMAL, FAST, UNKNOWN]`（[`SPEED_KEY_TABLE`] 同序）。
    pub speed_labels: [String; 4],
    /// 滑条拖拽中。
    pub dragging_speed: bool,
    /// 拇指按钮帧沿滑条轴的长度（FDF UI 单位）：`SliderThumbButtonFrame` 指名帧的
    /// `Width`〔垂直取 `Height`〕；缺席回退 [`DEFAULT_THUMB_LEN_UI`]。
    pub thumb_len_ui: f32,
    /// 槽 55 三件子屏（`MapListBox`/`MapInfoPane`/`AdvancedOptionsPane`；E-0331 事实①）。
    pub subscreens: LanSubScreens,
}

/// `FUN_6f2e6440`（屏 9）／`FUN_6f2e6350`（屏 8）共用的四键表（E-0325 ③／E-0331 增补 a）：
/// 下标＝截断后的滑条值 `0/1/2`，其余 → `3`。
pub const SPEED_KEY_TABLE: [&str; 4] = ["SLOW", "NORMAL", "FAST", "UNKNOWN"];

/// 拇指帧宽缺席时的工程缺省（Options 屏 `build_render_overlay` 同值；按钮帧 ctor 缺省宽未取证）。
const DEFAULT_THUMB_LEN_UI: f32 = 0.016;
impl Default for LanCreateExtras {
    fn default() -> Self {
        Self::new(|k| k.to_string())
    }
}

impl LanCreateExtras {
    pub fn new(resolve_str: impl Fn(&str) -> String) -> Self {
        Self {
            // `CSlider` ctor 缺省（E-0315 事实③）：`+0x1ec=0.0f`／`+0x1f0=1.0f`／
            // `+0x1f4=0.0f`／`+0x1f8=0.01f`／`+0x1e4=0`（水平）＝`SliderState::default()`。
            speed_slider: SliderState::default(),
            game_speed: 0,
            speed_label: resolve_str(SPEED_KEY_TABLE[0]),
            speed_labels: SPEED_KEY_TABLE.map(|k| resolve_str(k)),
            dragging_speed: false,
            thumb_len_ui: DEFAULT_THUMB_LEN_UI,
            subscreens: LanSubScreens::default(),
        }
    }

    /// FDF apply 面（E-0315 契约 C3；`OptionsWidgetsState::assemble` 同式）：读
    /// `GameSpeedSlider` 节点的 `SliderMinValue`/`SliderMaxValue`/`SliderStepSize`/
    /// `SliderInitialValue`/`SliderLayoutVertical` 与 `SliderThumbButtonFrame` 指名帧的
    /// 轴向长度，随后按入屏序刷新标签（E-0331 事实①）。返回是否找到滑条节点。
    pub fn apply_fdf_slider(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
    ) -> bool {
        let Some(sfid) =
            SkirmishMapListState::find_descendant_by_name(arena, root, "GameSpeedSlider")
        else {
            return false;
        };
        let Some(node) = node_of_frame(tree, arena.body(sfid).fdf_name.as_deref()) else {
            return false;
        };
        let st = &mut self.speed_slider;
        if let Some(mn) = node_f32_prop(node, "SliderMinValue") {
            st.min = mn;
        }
        if let Some(mx) = node_f32_prop(node, "SliderMaxValue") {
            st.max = mx;
        }
        if let Some(step) = node_f32_prop(node, "SliderStepSize") {
            st.set_step_size(step);
        }
        if let Some(init) = node_f32_prop(node, "SliderInitialValue") {
            let _ = st.set_value(init, false);
        }
        st.layout = if node
            .properties
            .iter()
            .any(|p| p.name == "SliderLayoutVertical")
        {
            SliderLayout::Vertical
        } else {
            SliderLayout::Horizontal
        };
        let vertical = st.layout == SliderLayout::Vertical;
        self.thumb_len_ui = slider_thumb_frame_name(node)
            .and_then(|tn| node_of_frame(tree, Some(tn)))
            .and_then(|tn| {
                if vertical {
                    tn.layout.height
                } else {
                    tn.layout.width
                }
            })
            .map(|v| v as f32)
            .unwrap_or(DEFAULT_THUMB_LEN_UI);
        self.sync_speed_from_slider();
        true
    }

    /// `FUN_6f2e6440`（E-0325 ③）：截断滑条值查四键表→写标签。入屏站＝槽 55 序内调用
    /// （E-0331 事实①），交互站＝`0x40100064`→`case 4`。
    pub fn sync_speed_from_slider(&mut self) -> &'static str {
        let idx = speed_key_index(self.speed_slider.value);
        if idx < 3 {
            self.game_speed = idx as u8;
        }
        self.speed_label = self.speed_labels[idx].clone();
        SPEED_KEY_TABLE[idx]
    }

    /// 整档设值：`CSlider::SetValue`（`0x6f0ab3b0`，钳 `[min,max]`）→`FUN_6f2e6440` 键表。
    pub fn set_speed(&mut self, speed: u8) -> &'static str {
        let _ = self.speed_slider.set_value(f32::from(speed), false);
        self.sync_speed_from_slider()
    }

    /// 处理屏 9 鼠标左键按下：`GameSpeedSlider` 设值 / `AdvancedOptionsPanel` 5 个复选框与 2 个下拉循环切换。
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
        adv_visible: bool,
        adv: &mut AdvancedOptionsState,
    ) -> bool {
        self.handle_mouse_press_xy(
            arena,
            tree,
            root,
            host,
            UiScale::uniform(ui_scale),
            x,
            y,
            adv_visible,
            adv,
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
        adv_visible: bool,
        adv: &mut AdvancedOptionsState,
    ) -> bool {
        let base_ov = WidgetRenderOverlay::adaptive(self.subscreens.text_measurer.map(|h| h.0));
        let rects = layout_px_rects_with_widgets_xy(arena, tree, root, host, ui_scale, &base_ov);
        if let Some(sr) = find_rect_by_name(arena, &rects, "GameSpeedSlider") {
            if point_in_rect(sr, x, y) {
                self.dragging_speed = true;
                self.update_speed_from_x(sr, x, ui_scale.x);
                return true;
            }
        }
        if adv_visible {
            // E-0331 C3：七对控件在 `AdvancedOptionsPane` 子屏（独立帧池，不在宿主屏树）——
            // 命中域＝子屏布局表平移到屏像素系；对序＝`ADV_OPT_PAIRS`（事实⑥ +0x168+4i/+0x184+4i）。
            let mut hit_pair: Option<usize> = None;
            if let Some(inst) = self.subscreens.get(subscreen::ADV_OPTIONS_PANE) {
                let sub_rects = inst.screen_rects_xy(arena, tree, root, host, ui_scale, &base_ov);
                for (idx, &(_, ctrl_name)) in ADV_OPT_PAIRS.iter().enumerate() {
                    if !adv.pair_enabled[idx] {
                        continue;
                    }
                    if inst
                        .rect_of(&sub_rects, ctrl_name)
                        .is_some_and(|cr| point_in_rect(cr, x, y))
                    {
                        hit_pair = Some(idx);
                        break;
                    }
                }
            }
            if let Some(idx) = hit_pair {
                match idx {
                    0 => adv.lock_teams = !adv.lock_teams,
                    1 => adv.teams_together = !adv.teams_together,
                    2 => adv.adv_shared_control = !adv.adv_shared_control,
                    3 => adv.random_races = !adv.random_races,
                    4 => adv.random_hero = !adv.random_hero,
                    5 => adv.observers_menu = (adv.observers_menu + 1) % 3,
                    6 => adv.map_visibility_menu = (adv.map_visibility_menu + 1) % 4,
                    _ => {}
                }
                println!(
                    "LMCREATE-ADVOPT-TOGGLE pair={idx} ctrl={} flags={:#x} (E-0323 C3 FUN_6f2c1510；E-0331 C3 子屏命中域)",
                    ADV_OPT_PAIRS[idx].1,
                    adv.pack_flags()
                );
                return true;
            }
        }
        false
    }

    /// 鼠标移动拖拽速度滑条。
    #[allow(clippy::too_many_arguments)]
    pub fn handle_mouse_move(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: f32,
        x: f32,
    ) -> bool {
        self.handle_mouse_move_xy(arena, tree, root, host, UiScale::uniform(ui_scale), x)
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
    ) -> bool {
        if !self.dragging_speed {
            return false;
        }
        let base_ov = WidgetRenderOverlay::adaptive(self.subscreens.text_measurer.map(|h| h.0));
        let rects = layout_px_rects_with_widgets_xy(arena, tree, root, host, ui_scale, &base_ov);
        if let Some(sr) = find_rect_by_name(arena, &rects, "GameSpeedSlider") {
            self.update_speed_from_x(sr, x, ui_scale.x);
            return true;
        }
        false
    }

    pub fn handle_mouse_release(&mut self) -> bool {
        if self.dragging_speed {
            self.dragging_speed = false;
            return true;
        }
        false
    }

    /// `FUN_6f0ab440`（E-0315 事实③；`SliderState::set_value_from_coord` 承载，Options 屏
    /// `update_slider_from_px` 同式）：`coord`＝相对滑条左沿的水平 UI 坐标，轨道长＝
    /// `sliderW−thumbW`——步进量化与钳制后查 `FUN_6f2e6440` 键表。
    pub(super) fn update_speed_from_x(&mut self, sr: [f32; 4], x: f32, ui_scale_x: f32) {
        let slider_len_ui = (sr[2] - sr[0]) / ui_scale_x;
        let coord_ui = (x - sr[0]) / ui_scale_x;
        self.speed_slider
            .set_value_from_coord(coord_ui, 0.0, slider_len_ui, self.thumb_len_ui);
        let key = self.sync_speed_from_slider();
        println!(
            "LMCREATE-SPEED-CHANGED speed={} key={key} label={} (E-0325 ③ FUN_6f2e6440；E-0315 ③ FUN_6f0ab440)",
            self.game_speed, self.speed_label
        );
    }

    /// 将滑条拇指位置、速度值文本与已勾选高级选项注入屏 9 `WidgetRenderOverlay`。
    ///
    /// - 拇指偏移＝`vt[69] 0x6f0ab140`（E-0315 事实③）：`pos=(sliderW−thumbW)×(value−min)/(max−min)`，
    ///   滑条矩形取拇指偏移注入前的自适应基础布局（Options 屏同式）。
    /// - 速度值文本＝`FUN_6f2e6440` 写 `GameSpeedValue (+0x1d8)`（E-0325 ③）＝`CTextFrame::SetText`
    ///   （E-0275 ④）→ 运行期文本覆写（第 106 轮 M-TEXT-W 承载）：字体/色/对齐/阴影取帧自身
    ///   模板，`valign: None`＝沿用 FDF `FontJustificationV`。
    #[allow(clippy::too_many_arguments)]
    pub fn apply_to_overlay(
        &self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: f32,
        adv: &AdvancedOptionsState,
        ov: &mut WidgetRenderOverlay<'_>,
    ) {
        self.apply_to_overlay_xy(arena, tree, root, host, UiScale::uniform(ui_scale), adv, ov);
    }

    /// 分轴定标版 [`Self::apply_to_overlay`]。
    #[allow(clippy::too_many_arguments)]
    pub fn apply_to_overlay_xy(
        &self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: UiScale,
        adv: &AdvancedOptionsState,
        ov: &mut WidgetRenderOverlay<'_>,
    ) {
        if let Some(sfid) =
            SkirmishMapListState::find_descendant_by_name(arena, root, "GameSpeedSlider")
        {
            let measurer = ov.text_measurer;
            let base = WidgetRenderOverlay::adaptive(measurer);
            let rects = layout_px_rects_with_widgets_xy(arena, tree, root, host, ui_scale, &base);
            if let Some(sr) = find_rect_by_name(arena, &rects, "GameSpeedSlider") {
                let vertical = self.speed_slider.layout == SliderLayout::Vertical;
                let slider_len_ui = if vertical {
                    (sr[3] - sr[1]) / ui_scale.y
                } else {
                    (sr[2] - sr[0]) / ui_scale.x
                };
                let off_ui = self
                    .speed_slider
                    .thumb_offset(slider_len_ui, self.thumb_len_ui);
                ov.slider_thumbs.insert(sfid, (vertical, off_ui));
            }
        }
        if let Some(vfid) =
            SkirmishMapListState::find_descendant_by_name(arena, root, "GameSpeedValue")
        {
            ov.runtime_text.insert(
                vfid,
                RuntimeText {
                    text: self.speed_label.clone(),
                    valign: None,
                },
            );
        }
        for (name, checked) in adv_checks(adv) {
            if checked {
                if let Some(fid) = SkirmishMapListState::find_descendant_by_name(arena, root, name)
                {
                    ov.checked_frames.insert(fid);
                }
            }
        }
    }

    /// E-0331 C3：`AdvancedOptionsPane` 子屏走查的已勾选复选框帧集——句柄取子屏
    /// **独立帧池**（宿主屏树无这些帧，`find_descendant_by_name` 查不到）。
    pub fn adv_checked_frames(
        &self,
        adv: &AdvancedOptionsState,
    ) -> std::collections::HashSet<FrameId> {
        let mut out = std::collections::HashSet::new();
        let Some(inst) = self.subscreens.get(subscreen::ADV_OPTIONS_PANE) else {
            return out;
        };
        for (name, checked) in adv_checks(adv) {
            if checked {
                if let Some(fid) = inst.frame(name) {
                    out.insert(fid);
                }
            }
        }
        out
    }
}

/// 5 个复选框对的 (控件帧名, 勾选态)；序＝`ADV_OPT_PAIRS` 前五对。
fn adv_checks(adv: &AdvancedOptionsState) -> [(&'static str, bool); 5] {
    [
        (ADV_OPT_PAIRS[0].1, adv.lock_teams),
        (ADV_OPT_PAIRS[1].1, adv.teams_together),
        (ADV_OPT_PAIRS[2].1, adv.adv_shared_control),
        (ADV_OPT_PAIRS[3].1, adv.random_races),
        (ADV_OPT_PAIRS[4].1, adv.random_hero),
    ]
}
