//! OptionsWidgetsState·渲染叠层/运行期文本（`impl OptionsWidgetsState` 分文件承载，E-0315 C1–C5）。

use super::*;

impl OptionsWidgetsState {
    /// 构造供 `frameui::walk_screen_with_widgets` 消费的 [`WidgetRenderOverlay`]。
    pub fn build_render_overlay(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: f32,
    ) -> WidgetRenderOverlay<'static> {
        self.build_render_overlay_xy(arena, tree, root, host, UiScale::uniform(ui_scale))
    }

    /// 分轴定标版 [`Self::build_render_overlay`]（`ui_scale = (W/0.8, H/0.6)`）。
    pub fn build_render_overlay_xy(
        &mut self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: UiScale,
    ) -> WidgetRenderOverlay<'static> {
        let mut node_by_name: HashMap<&str, &Node> = HashMap::new();
        for n in tree.nodes() {
            if let Some(nm) = n.name.as_deref() {
                node_by_name.insert(nm, n);
            }
        }

        let mut checked_frames = HashSet::new();
        for (&fid, (_, _, _, cb)) in &self.checkboxes {
            if cb.is_checked() {
                checked_frames.insert(fid);
            }
        }

        // 先用自适应文本布局求一遍基础矩形，算出各 Slider Thumb 精确 UI 偏移与展开菜单坐标。
        let base_overlay = WidgetRenderOverlay::adaptive(self.text_measurer.map(|h| h.0));
        let base_rects =
            layout_px_rects_with_widgets_xy(arena, tree, root, host, ui_scale, &base_overlay);
        let rect_map: HashMap<FrameId, [f32; 4]> = base_rects.into_iter().collect();

        let mut slider_thumbs = HashMap::new();
        for (&fid, (name, _, _, sl)) in &self.sliders {
            let Some(&sr) = rect_map.get(&fid) else {
                continue;
            };
            let is_vert = sl.layout == SliderLayout::Vertical;
            let slider_len_ui = if !is_vert {
                (sr[2] - sr[0]) / ui_scale.x
            } else {
                (sr[3] - sr[1]) / ui_scale.y
            };
            let thumb_len_ui = node_by_name
                .get(name.as_str())
                .and_then(|n| slider_thumb_frame_name(n))
                .and_then(|tn| node_by_name.get(tn))
                .and_then(|tn| {
                    if !is_vert {
                        tn.layout.width.map(|v| v as f32)
                    } else {
                        tn.layout.height.map(|v| v as f32)
                    }
                })
                .unwrap_or(0.016);
            let off_ui = sl.thumb_offset(slider_len_ui, thumb_len_ui);
            slider_thumbs.insert(fid, (is_vert, off_ui));
        }

        // 展开中 PopupMenu 的置顶几何（E-0315 事实④ `CMenu::Layout`）。
        let mut open_popup = None;
        self.last_open_popup_rect = None;
        if let Some(pfid) = self.open_popup {
            if let (Some(&pr), Some((pname, _, _, pm))) =
                (rect_map.get(&pfid), self.popups.get(&pfid))
            {
                if pm.open && !pm.items.is_empty() {
                    // 项宽估测口径沿留（项字号取 `MenuFontHeight`，缺省 0.011——
                    // 语料 `StandardPopupMenuMenuTemplate FrameFont "MasterFont",0.011`）。
                    let item_font = if pm.item_font_height > 0.0 {
                        pm.item_font_height
                    } else {
                        0.011
                    };
                    let item_ws: Vec<f32> = pm
                        .items
                        .iter()
                        .map(|s| (s.chars().count() as f32) * item_font * 0.6)
                        .collect();
                    let ml = pm.layout_menu(&item_ws);
                    let mw = ml.width * ui_scale.x;
                    let mh = ml.height * ui_scale.y;
                    let x0 = pr[0];
                    let y0 = pr[3]; // 紧贴 PopupMenu 底沿向下展开
                    let menu_px = [x0, y0, x0 + mw, y0 + mh];
                    let border_px_x = pm.border * ui_scale.x;
                    let border_px_y = pm.border * ui_scale.y;
                    let ih_px = pm.item_height * ui_scale.y;
                    let item_px: Vec<[f32; 4]> = (0..pm.items.len())
                        .map(|i| {
                            let iy0 = y0 + border_px_y + (i as f32) * ih_px;
                            [x0 + border_px_x, iy0, x0 + mw - border_px_x, iy0 + ih_px]
                        })
                        .collect();
                    // 展开菜单背板面＝CMenu 节点 `ControlBackdrop` 指向的**子
                    // BACKDROP 帧名**（E-0315 事实④ 模板链：
                    // `StandardPopupMenuMenuTemplate.ControlBackdrop`＝
                    // `StandardPopupMenuMenuBackdropTemplate` INHERITS
                    // `StandardBorderedButtonBackdropTemplate`——平铺背景
                    // `GlueScreen-Button1-BackdropBackground.blp`＋八向角旗
                    // `CornerSize 0.016`/`BackgroundSize 0.032`/`Insets 0.004×4`＋
                    // `EdgeFile` 九宫边；E-0223②③④ 九宫发射定谳，走查侧
                    // `emit_backdrop` 单源消费）。旧「从 MENU 节点直读
                    // `Backdrop*`」＝属性在 ControlBackdrop 子帧上恒缺席 ⇒
                    // 实心深色错面（2026-12-11 用户报障对版窗废止）。
                    let backdrop_frame = node_by_name
                        .get(pname.as_str())
                        .and_then(|n| popup_menu_frame_name(n))
                        .and_then(|mn| node_by_name.get(mn))
                        .and_then(|menu_node| node_str_prop(menu_node, "ControlBackdrop"))
                        .map(str::to_string);
                    self.last_open_popup_rect = Some((menu_px, item_px.clone()));
                    // C11 改接（2026-12-06 M-TEXT-3；被改旧行为注记）：悬停 quad
                    // 色通道＝高亮子件活动色——悬停 `[+0x240]`／非悬停 `[+0x244]`
                    // （e0334 增补 C 节色选站，纯核 `listbox_highlight_e0334b`）。
                    // 两色写方＝apply[15] `FUN_6f093ef0`（定义侧色块 def+0x1fc..
                    // +0x208 ×255 打包）——语料菜单两色恒 0（第二 ctor 清零站
                    // 0x6f0ac8b7/c1、四个独立 setter 全档零引用死体），且语料
                    // `MenuItem` 定义无该色块 ⇒ 恒 0＝证据值；FDF 读站（apply[15]
                    // 属性名未取证）登记沿留。子件色 0 ⇒ walk.rs 不画悬停 quad；
                    // 可见高亮仍走 `+0x1f8` 文字色通道（`highlight_argb`＝`+0x204`
                    // 既有 C5 承载，本结构不再携带展包）。
                    let (color_hover, color_rest) = (0u32, 0u32);
                    let highlight_child_color = if pm.hover_index.is_some() {
                        color_hover
                    } else {
                        color_rest
                    };
                    open_popup = Some(OpenPopupOverlay {
                        popup_frame: pfid,
                        menu_px,
                        item_px,
                        hover_index: pm.hover_index,
                        backdrop_frame,
                        highlight_child_color,
                        texts: pm.items.clone(),
                        item_font_height: pm.item_font_height,
                        highlight_argb: pm.highlight_argb,
                    });
                }
            }
        }

        // 可见中的 `CEditBox` 光标帧（`+0x258`＝`'|'` 字形帧；E-0315 C5 光标面收口）。
        // MENU-EV9 §A（契约 MF-1）：`OptionsMenu` 继承 `StandardFrameTemplate`（`MasterFont 0.015`）
        // ⇒ `GamePortEditBox` 字号走屏根分支 2 量化回算高（Y=600 `0x3c75c290` / 15px，
        // Y=768 `0x3c733334` / 19px），若 `EditTextHeight > 0` 则分支 1 压倒父链。
        let viewport_y = host.c[2] - host.c[0];
        let editbox_caret = self.focused_editbox.and_then(|efid| {
            let r = rect_map.get(&efid)?;
            let (name, _, eb) = self.editboxes.get(&efid)?;
            let font_h = resolve_editbox_font_height_in_tree(eb, tree, name, viewport_y);
            editbox_caret_overlay_xy(eb, name, tree, *r, ui_scale, font_h)
        });

        // 可见中的 `CEditBox` 主文字帧 `+0x254`（E-0334 C1/C4 ＋ 增补 MENU-EV9 §A 契约 MF-1：
        // 屏 3 `GamePortEditBox` 正文与光标共用屏根分支 2 量化字号／`EditTextHeight` 分支 1 压倒门）。
        // 可见门＝编辑框所在面板为当前 tab（走查叠层不读帧可见守卫）。
        let editbox_text = self.editbox_text_overlay(tree, &rect_map, ui_scale, viewport_y);

        let confirm_scrim = self.confirm.open.then(|| {
            let a = ((OPTIONS_CONFIRM_SCRIM_ARGB >> 24) & 0xff) as f32 / 255.0;
            [0.0, 0.0, 0.0, a]
        });

        let mut ov = WidgetRenderOverlay::adaptive(self.text_measurer.map(|h| h.0));
        ov.checked_frames = checked_frames;
        ov.slider_thumbs = slider_thumbs;
        ov.open_popup = open_popup;
        ov.confirm_scrim = confirm_scrim;
        ov.editbox_caret = editbox_caret;
        ov.editbox_text = editbox_text;
        // 下拉框标题文字（`SetText` 回写面——出字器消费）。
        ov.runtime_text = self.popup_title_runtime_text(arena, tree);
        ov
    }

    /// `GamePortEditBox` 主文字帧 `+0x254` 出字描述（E-0334 C1／C4 ＋ MENU-EV9 §A 契约 MF-1）。
    /// 字号＝`EditTextHeight` >0 取之（分支 1 压倒父链高），否则沿 `OptionsMenu` 屏根
    /// `StandardFrameTemplate` 继承链走分支 2 句柄量化回算高（Y=600 `0x3c75c290`/15px，
    /// Y=768 `0x3c733334`/19px；裸根才退缺省槽 0 `0.012f`）；色＝FDF `EditTextColor`
    /// （C2 位 4，ctor 白缺省）；旗标＝ctor `0x3008`（出字器固定，C1）。
    /// 所在面板非当前 tab ⇒ `None`（编辑框随面板隐藏）。
    pub(super) fn editbox_text_overlay(
        &self,
        tree: &FrameTree,
        rect_map: &HashMap<FrameId, [f32; 4]>,
        ui_scale: UiScale,
        viewport_y: f32,
    ) -> Option<EditBoxTextOverlay> {
        let (fid, (_, _, eb)) = self.editboxes.iter().next()?;
        let r = *rect_map.get(fid)?;
        // 面板可见门：沿 FDF 树父链找编辑框所属面板（OPTIONS_PANEL_NAMES 之一），
        // 恰当前 tab 面板可见。父链上无面板＝全屏直挂（不过门）。
        if let Some(node) = tree
            .nodes()
            .iter()
            .find(|n| n.name.as_deref() == Some("GamePortEditBox"))
        {
            let mut cur = node.parent;
            let mut panel_tab: Option<u8> = None;
            while let Some(pid) = cur {
                let p = &tree.nodes()[pid.index()];
                if let Some(idx) = OPTIONS_PANEL_NAMES
                    .iter()
                    .position(|nm| Some(*nm) == p.name.as_deref())
                {
                    panel_tab = Some(idx as u8);
                    break;
                }
                cur = p.parent;
            }
            if let Some(tab) = panel_tab {
                if self.active_tab != Some(tab) {
                    return None;
                }
            }
        }
        let node = tree
            .nodes()
            .iter()
            .find(|n| n.name.as_deref() == Some("GamePortEditBox"));
        let font_height_ui =
            resolve_editbox_font_height_in_tree(eb, tree, "GamePortEditBox", viewport_y);
        // 主色（C2 `EditTextColor` 位 4 → `+0x254` 与 `+0x258` 同写——此处主文字
        // 帧 `+0x254` 面；ctor 缺省白）。
        let color = node
            .and_then(|n| {
                n.properties
                    .iter()
                    .rev()
                    .find(|p| p.name == "EditTextColor")
            })
            .map(|prop| {
                let comp = |i: usize| prop.values.get(i).and_then(val_f32).unwrap_or(1.0);
                [
                    comp(0),
                    comp(1),
                    comp(2),
                    if prop.values.len() >= 4 { comp(3) } else { 1.0 },
                ]
            })
            .unwrap_or([1.0; 4]);
        Some(EditBoxTextOverlay {
            text: eb.text.clone(),
            container_px: eb.container_rect_px_xy(r, ui_scale),
            font_height_ui,
            color,
            // C10 槽 66 滚动承载（2026-12-06 M-TEXT-3）：正文/光标共用；无槽 66
            // 持久态槽位（+0x22c/+0x168 对应字段未建）⇒ ctor 缺省种子＝工程承载
            // 近似（当前产品编辑框正文全文适配视口，scroll≡0 行为不变）——
            // 持久槽登记归后续窗（editbox.rs 模块注记）。
            scroll: Some(
                crate::render::frameui::editbox_scroll_e0334b::EditBoxScrollCarrier::from_editbox(
                    eb.text.len(),
                    eb.cursor,
                ),
            ),
        })
    }

    /// 各下拉框标题文字的运行期覆写表（E-0315 事实④：标题＝选中项文本——
    /// `FUN_6f0b41a0` 选中即 `SetText(FUN_6f0b2470(标题按钮), 项文本)`〔域 B `0x100` 未置〕，
    /// `AddItem` 首项回写同形）。落点＝标题按钮的 **TEXT 子帧**（`FUN_6f0b2470`＝
    /// `return [ECX+0x1e4]` 取字帧；按钮帧自身无文本）。垂直对齐＝MIDDLE：`CPopupMenu` ctor
    /// `0x6f0b38c0..0x6f0b38cf` 对该帧调 `FUN_6f0aa2b0(1)`（`rt+0x21c` 写＋脏 `+0x224`）。
    /// 字体经父链取按钮 `FrameFont`（出字器承载）。
    ///
    /// 编辑框 `GamePortEditBox` 文字不在本表（它不是按钮 TEXT 子帧）——其主文字
    /// 帧 `+0x254` ctor 终态已由 E-0334 事实①闭合（柄 0／字号 0／JustV 2／JustH 0／
    /// 白／旗标 0x3008），经 [`Self::editbox_text_overlay`] 通道出字
    /// （2026-12-05 M-TEXT-2）。
    pub(super) fn popup_title_runtime_text(
        &self,
        arena: &FrameArena,
        tree: &FrameTree,
    ) -> RuntimeTextMap {
        let mut out = RuntimeTextMap::new();
        for (&pfid, (pname, _, _, pm)) in &self.popups {
            let title = pm.title_text();
            if title.is_empty() {
                continue;
            }
            if let Some(tfid) = popup_title_text_frame(arena, tree, pfid, pname) {
                out.insert(
                    tfid,
                    RuntimeText {
                        text: title.to_string(),
                        valign: Some(MarkupVAlign::Middle),
                    },
                );
            }
        }
        out
    }
}
