//! 槽9 序帧树遍历 → DrawList：walk 族、布局矩形表与遍历上下文。

use super::layout::LayoutSolver;
use super::*;

/// 槽9 序帧树遍历（E-0216 ①）。
///
/// - `root`＝遍历根帧（渲染根，`FUN_6f09be30` → 渲染根槽9 的对象侧）；
///   其矩形取 `host_rect`（CILayer 宿主矩形模型，E-0216 ⑤；根自身布局
///   输入不再求值），像素换算基准同源。
/// - `ui_scale`＝偏移/宽高因子尺度（选型 6）。
/// - `texture_of`＝定义树节点 → 纹理资产路径（缺省取
///   [`backdrop_background`]）。
///
/// 槽9 序转录：守卫 → 槽46 边界 → 槽47 内衬（矩形相交）→ 翻转门 →
/// 绘制三元组（槽11 背景子件 quad＝E-0223②③ 调制/Insets/Tile 面；槽12
/// `CFrame` 基体空体——`CSimpleTop` 上槽11 `FUN_6f0b7e50` 重装链 2 投影
/// `FUN_6f190000`、槽12 `FUN_6f0b7c90` 编排批 flush `FUN_6f0c0260`，SIMPLE
/// 族槽12 为批提交入口〔RENDER-EV-84a/88/95〕；槽13 边框族＝E-0223④ 九宫
/// 发射）→ 子链递归 → 裁剪还原（局部变量自然还原）。
pub fn walk_screen(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host_rect: LayoutRect,
    ui_scale: f32,
    texture_of: impl Fn(&Node) -> Option<String>,
) -> DrawList {
    walk_screen_with_state(arena, tree, root, host_rect, ui_scale, texture_of, &[])
}

/// [`walk_screen`] 带控件禁用态入参（E-0209② 四态背板消费面+E-0166/E-0296
/// BN 门）：`disabled`＝禁用控件帧集（含子帧经父链继承判定）；禁用控件的
/// CONTROL 族绑定面自常态 `ControlBackdrop` 切换为 `ControlDisabledBackdrop`
/// （原版=四态预建背板切显隐——本层以同几何面帧换绑承载，纹理组即差量）。
pub fn walk_screen_with_state(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host_rect: LayoutRect,
    ui_scale: f32,
    texture_of: impl Fn(&Node) -> Option<String>,
    disabled: &[FrameId],
) -> DrawList {
    walk_screen_with_state_and_skin(
        arena, tree, root, host_rect, ui_scale, texture_of, disabled, None,
    )
}

/// [`walk_screen_with_state`] 叠加 `DecorateFileNames` 皮肤键回调（E-0306 增补二事实㉔）：
/// `skin_lookup` 对应全局装饰回调 `[0x6fbb9ca8] = FUN_6f2b7040`（查 `war3skins.txt`）。
/// 当节点声明 `DecorateFileNames` 且 `skin_lookup` 在场时，对 `BackdropBackground` 与
/// `BackdropEdgeFile` 先经皮肤表展开；未命中返回空串并按 `FUN_6f0932b0@0x6f0933c6` 跳过，
/// 不误补 `.blp`。
#[allow(clippy::too_many_arguments)]
pub fn walk_screen_with_state_and_skin(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host_rect: LayoutRect,
    ui_scale: f32,
    texture_of: impl Fn(&Node) -> Option<String>,
    disabled: &[FrameId],
    skin_lookup: Option<&dyn Fn(&str) -> Option<String>>,
) -> DrawList {
    walk_screen_with_widgets(
        arena,
        tree,
        root,
        host_rect,
        ui_scale,
        texture_of,
        disabled,
        skin_lookup,
        None,
    )
}

/// [`walk_screen_with_state_and_skin`] 叠加表单控件渲染与自适应文本布局（E-0315 C1–C5）：
/// 传入 `widgets` 时：
/// - 启用 `CTextFrame` 自适应宽高与 `SliderThumbButtonFrame`/`PopupMenu` 隐式锚点；
/// - `CCheckBox` 勾选态按启用/禁用叠加 `CheckBoxCheckHighlight`/`CheckBoxDisabledCheckHighlight`；
/// - 主帧树走查完毕后按序叠画展开中 `CPopupMenu` 的 `CMenu` 浮层、
///   以及 `COptionsConfirmDialog` `0xaa000000` 全屏暗幕（输入框光标＝`'|'` 字形，
///   归文字发射站）。
#[allow(clippy::too_many_arguments)]
pub fn walk_screen_with_widgets(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host_rect: LayoutRect,
    ui_scale: f32,
    texture_of: impl Fn(&Node) -> Option<String>,
    disabled: &[FrameId],
    skin_lookup: Option<&dyn Fn(&str) -> Option<String>>,
    widgets: Option<&WidgetRenderOverlay<'_>>,
) -> DrawList {
    walk_screen_with_widgets_xy(
        arena,
        tree,
        root,
        host_rect,
        UiScale::uniform(ui_scale),
        texture_of,
        disabled,
        skin_lookup,
        widgets,
    )
}

/// 分轴定标版 [`walk_screen_with_widgets`]（`ui_scale = (W/0.8, H/0.6)`；E-0297 / E-0313 / E-0223）：
/// 布局、九宫边框、内缩与背景平铺全部按 X/Y 分轴投影；`ui_scale.x == ui_scale.y` 时与单尺度版逐位等价。
#[allow(clippy::too_many_arguments)]
pub fn walk_screen_with_widgets_xy(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host_rect: LayoutRect,
    ui_scale: UiScale,
    texture_of: impl Fn(&Node) -> Option<String>,
    disabled: &[FrameId],
    skin_lookup: Option<&dyn Fn(&str) -> Option<String>>,
    widgets: Option<&WidgetRenderOverlay<'_>>,
) -> DrawList {
    walk_screen_with_control_state_xy(
        arena,
        tree,
        root,
        host_rect,
        ui_scale,
        texture_of,
        disabled,
        &[],
        &[],
        skin_lookup,
        widgets,
    )
}

/// 按名解析帧像素矩形（SELINFO-PORTRAIT-W 信息栏文本发射面，2026-12-21；
/// 纯消费零新取证）：**真布局解算器单源**——[`LayoutSolver`] 与
/// [`walk_screen_with_widgets_xy`] 同一求值（`atlas::frame_rect_px_xy` 为
/// 镜像对拍面，本函数=装配侧同源）；矩形换算＝`layout_to_px` 同式
/// （顶行在上）。名字查＝`arena.find_child` 平面域（跨树同名由调用方限定
/// root——信息栏 Detail 子树单树承载）。
pub fn resolve_frame_rect_px_xy(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host_rect: LayoutRect,
    ui_scale: UiScale,
    name: &str,
) -> Option<PxRect> {
    let mut solver = LayoutSolver::new_xy(arena, tree, ui_scale);
    // 根矩形＝宿主矩形（不再求值根自身布局输入；walk 同式）。
    solver.solved.insert(root, Some(host_rect));
    let frame = arena.find_child(name)?;
    solver
        .rect_of_frame(frame)
        .map(|r| layout_to_px(&r, &host_rect))
}

/// [`walk_screen_with_widgets_xy`] 叠加按钮悬停/按压态帧集（E-0255 取证增补二
/// 事实⑤ 消费）：`hover`＝悬停控件帧集、`pressed`＝按压控件帧集（本帧或
/// 祖先∈集判定，同 `disabled` 域）——
/// - CONTROL 族绑定面按四态选板换绑（enabled∧pushed→`ControlPushedBackdrop`、
///   ¬enabled∧pushed→`ControlDisabledPushedBackdrop`；原版=槽66 `FUN_6f0bf4f0`
///   能力位 0x20 臂四象限 [+0x1bc..+0x1c8] 预建背板切显隐，本层=同几何面换绑）；
/// - 悬停∧启用时发射槽五 `ControlMouseOverHighlight` HIGHLIGHT 面＝单 quad
///   填满宿主矩形（原版=槽65 惰性建 CHighlightFrame child1 [+0x1b4] bd750
///   SetAllPoints＋门=域A enabled(1)∧悬停(0x10)；纹理=`HighlightAlphaFile`
///   经 `DecorateFileNames` 皮肤键解析、混合=`HighlightAlphaMode`（语料 ADD=3））。
#[allow(clippy::too_many_arguments)]
pub fn walk_screen_with_control_state_xy(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host_rect: LayoutRect,
    ui_scale: UiScale,
    texture_of: impl Fn(&Node) -> Option<String>,
    disabled: &[FrameId],
    hover: &[FrameId],
    pressed: &[FrameId],
    skin_lookup: Option<&dyn Fn(&str) -> Option<String>>,
    widgets: Option<&WidgetRenderOverlay<'_>>,
) -> DrawList {
    let mut solver = LayoutSolver::new_xy(arena, tree, ui_scale);
    if let Some(w) = widgets {
        solver = solver.with_widgets(w);
    }
    // 根矩形＝宿主矩形（不再求值根自身布局输入）。
    solver.solved.insert(root, Some(host_rect));
    let mut out = DrawList::default();
    let clip = layout_to_px(&host_rect, &host_rect); // 全屏裁剪
    let mut walker = FrameWalker {
        solver: &mut solver,
        host: host_rect,
        texture_of: &texture_of,
        out: &mut out,
        disabled,
        hover,
        pressed,
        skin_lookup,
        widgets,
    };
    walker.frame(root, clip);
    if let Some(w) = widgets {
        walker.emit_overlays(w, clip);
    }
    out
}

/// 展开中 `CPopupMenu` 置顶层浮层的**后置发射**（背板＋悬停 quad）。契约＝
/// 菜单背板画在一切屏内文字**之后**：`walk_screen_with_widgets*` 不再发射
/// popup 臂（两段式承载下走查先于屏文字发射段，先发＝被盖行标题文字穿透
/// 背板，2026-12-11 用户报障修复）；消费侧在屏文字发射段之后调用本站，再接
/// `popup_items::popup_item_text_quads_xy` 项文字——发射序：屏文字 → 光标/
/// 编辑框主文字 → **菜单背板** → 菜单项文字。几何＝`WidgetRenderOverlay`
/// 携出的 `menu_px`/`item_px`（`OptionsWidgetsState::build_render_overlay*`
/// 同一求值源）；面节点按名解析（fresh solver 仅作名查，无布局求值）。
#[allow(clippy::too_many_arguments)]
pub fn emit_open_popup_overlay_after_text_xy(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host_rect: LayoutRect,
    ui_scale: UiScale,
    texture_of: impl Fn(&Node) -> Option<String>,
    disabled: &[FrameId],
    skin_lookup: Option<&dyn Fn(&str) -> Option<String>>,
    widgets: &WidgetRenderOverlay<'_>,
    out: &mut DrawList,
) {
    let Some(popup) = widgets.open_popup.as_ref() else {
        return;
    };
    let mut solver = LayoutSolver::new_xy(arena, tree, ui_scale);
    solver.solved.insert(root, Some(host_rect));
    let clip = layout_to_px(&host_rect, &host_rect); // 全屏裁剪
    let mut walker = FrameWalker {
        solver: &mut solver,
        host: host_rect,
        texture_of: &texture_of,
        out,
        disabled,
        hover: &[],
        pressed: &[],
        skin_lookup,
        widgets: Some(widgets),
    };
    walker.emit_open_popup(popup, clip);
}

/// 单尺度版 [`emit_open_popup_overlay_after_text_xy`]。
#[allow(clippy::too_many_arguments)]
pub fn emit_open_popup_overlay_after_text(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host_rect: LayoutRect,
    ui_scale: f32,
    texture_of: impl Fn(&Node) -> Option<String>,
    disabled: &[FrameId],
    skin_lookup: Option<&dyn Fn(&str) -> Option<String>>,
    widgets: &WidgetRenderOverlay<'_>,
    out: &mut DrawList,
) {
    emit_open_popup_overlay_after_text_xy(
        arena,
        tree,
        root,
        host_rect,
        UiScale::uniform(ui_scale),
        texture_of,
        disabled,
        skin_lookup,
        widgets,
        out,
    )
}

/// [`layout_px_rects`] 叠加 E-0315 表单控件与自适应文本布局（`CTextFrame::sub[6/7]`＋
/// `SliderThumbButtonFrame`＋`PopupTitleFrame`/`PopupArrowFrame`）。
pub fn layout_px_rects_with_widgets(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host_rect: LayoutRect,
    ui_scale: f32,
    widgets: &WidgetRenderOverlay<'_>,
) -> Vec<(FrameId, [f32; 4])> {
    layout_px_rects_with_widgets_xy(
        arena,
        tree,
        root,
        host_rect,
        UiScale::uniform(ui_scale),
        widgets,
    )
}

/// 分轴定标版 [`layout_px_rects_with_widgets`]（`ui_scale = (W/0.8, H/0.6)`）。
pub fn layout_px_rects_with_widgets_xy(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host_rect: LayoutRect,
    ui_scale: UiScale,
    widgets: &WidgetRenderOverlay<'_>,
) -> Vec<(FrameId, [f32; 4])> {
    let mut solver = LayoutSolver::new_xy(arena, tree, ui_scale).with_widgets(widgets);
    solver.solved.insert(root, Some(host_rect));
    let mut out = Vec::new();
    collect_rects(arena, &mut solver, root, host_rect, &mut out);
    out
}

/// 布局求值矩形表（E-0244 接线面：`walk_screen` 同一求解器/同一遍历序的
/// 无发射变体）——逐帧 `(FrameId, 像素矩形 [x0,y0,x1,y1])`。
///
/// 序＝槽9 子链 painter 序（后项绘于上）；**命中优先序归调用方**（引擎逐子
/// 游走体未证〔E-0244 未决①〕——topmost-first=倒序为显式承载）。不可见
/// （守卫位）帧不入表；布局未解帧（SlotQuadEval 哨兵）不入表。像素空间=
/// [`walk_screen`] 同选型 3（`layout_to_px`：c1=左/c3=右、c2=上/c0=下，Y
/// 向上布局→顶行在上像素空间，相对宿主原点）。
pub fn layout_px_rects(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host_rect: LayoutRect,
    ui_scale: f32,
) -> Vec<(FrameId, [f32; 4])> {
    layout_px_rects_xy(arena, tree, root, host_rect, UiScale::uniform(ui_scale))
}

/// 分轴定标版 [`layout_px_rects`]（`ui_scale = (W/0.8, H/0.6)`）。
pub fn layout_px_rects_xy(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host_rect: LayoutRect,
    ui_scale: UiScale,
) -> Vec<(FrameId, [f32; 4])> {
    let mut solver = LayoutSolver::new_xy(arena, tree, ui_scale);
    solver.solved.insert(root, Some(host_rect));
    let mut out = Vec::new();
    collect_rects(arena, &mut solver, root, host_rect, &mut out);
    out
}

/// `layout_px_rects` 递归体（`FrameWalker::frame` 同序：守卫→矩形→子链）。
fn collect_rects(
    arena: &FrameArena,
    solver: &mut LayoutSolver<'_>,
    id: FrameId,
    host: LayoutRect,
    out: &mut Vec<(FrameId, [f32; 4])>,
) {
    let flags = arena.body(id).flags_c;
    if (flags & SLOT9_GUARD_VISIBLE_MASK) != 0 || (flags & SLOT9_GUARD_EXTRA_MASK) != 0 {
        return;
    }
    if let Some(r) = solver.rect_of_frame(id) {
        out.push((id, layout_to_px(&r, &host)));
    }
    for child in arena.children(id) {
        collect_rects(arena, solver, child, host, out);
    }
}

/// 遍历上下文（宿主矩形/纹理解析/输出沿树线程传递）。
struct FrameWalker<'a, 'b, F> {
    solver: &'a mut LayoutSolver<'b>,
    host: LayoutRect,
    texture_of: &'a F,
    out: &'a mut DrawList,
    /// 禁用控件帧集（E-0209② 四态背板消费面——CONTROL 绑定面按态换绑）。
    disabled: &'a [FrameId],
    /// 悬停控件帧集（E-0255 取证增补二 事实⑤ child1 门=enabled∧悬停——
    /// HIGHLIGHT 面发射输入；本帧或祖先∈集判定）。
    hover: &'a [FrameId],
    /// 按压控件帧集（事实⑤ 四态选板 pushed 位——Pushed 绑定面换绑输入）。
    pressed: &'a [FrameId],
    /// `DecorateFileNames` 皮肤键解析回调（E-0306 增补二事实㉔，`[0x6fbb9ca8] = FUN_6f2b7040`）。
    skin_lookup: Option<&'a dyn Fn(&str) -> Option<String>>,
    /// 表单控件运行期叠加态（E-0315 C1–C5）。
    widgets: Option<&'a WidgetRenderOverlay<'a>>,
}

impl<'a, 'b, F: Fn(&Node) -> Option<String>> FrameWalker<'a, 'b, F> {
    /// 消费 `DecorateFileNames`（E-0306 增补二事实㉔ `FUN_6f0932b0@0x6f09330c–0x6f0933a2`）：
    /// 仅当节点声明 `DecorateFileNames` 且 `skin_lookup` 在场时经 `war3skins.txt` 展开；
    /// 未命中或展开为空串 ⇒ 返回 `None`（原版 `FUN_6f2b7040` 清零首字节→空串以 0 传入 `0x6f0a62a0`）。
    fn decorate_path<'p>(&self, node: &Node, raw: &'p str) -> Option<Cow<'p, str>> {
        if raw.is_empty() {
            return None;
        }
        if has_decorate_file_names(node) {
            if let Some(lookup) = self.skin_lookup {
                return lookup(raw).filter(|s| !s.is_empty()).map(Cow::Owned);
            }
        }
        Some(Cow::Borrowed(raw))
    }
    /// 纹理去重入表（路径+生产端 flags 同下标；首见写入，flags 后见不覆
    /// ——同一贴图异 flags 共用属未证面，登记沿留）。入表前名字完成：
    /// **名缺 `.` 补 `.blp`**（E-0223⑤ `FUN_6f0c11e0` 名字完成端锚——
    /// HTEXTURE 注册查建的前置面；含点路径原样，引擎完成面仅无点形态）。
    fn texture_index(&mut self, path: &str, flags: u8) -> u32 {
        self.texture_index_mode(path, flags, 0)
    }

    /// 纹理去重入表（模式形；CAM-CONSOLE 2026-12-12：CSimpleTexture 面按
    /// `AlphaMode` 名落 [`DrawList::texture_modes`]〔E-0085⑤ 六名全表
    /// 〔E-0100 收口〕：DISABLE=0/ALPHAKEY=1/BLEND=2/ADD=3/MODULATE=4/
    /// MODULATE2X=5〕——`texture_modes` 与 textures/flags 同下标
    /// 对齐，既有调用=显式 0（缺省不透明，语义不变）；首见写入，后见不覆
    /// 〔同贴图异模式共用=未证面，登记沿留〕）。
    fn texture_index_mode(&mut self, path: &str, flags: u8, mode: u8) -> u32 {
        let completed;
        let path =
            if path.contains('.') || path.starts_with("builtin://") || path.starts_with("atlas://")
            {
                path
            } else {
                completed = format!("{path}.blp");
                completed.as_str()
            };
        match self.out.textures.iter().position(|p| p == path) {
            Some(i) => i as u32,
            None => {
                self.out.textures.push(path.to_owned());
                self.out.texture_flags.push(flags);
                self.out.texture_modes.push(mode);
                (self.out.textures.len() - 1) as u32
            }
        }
    }

    /// CSimpleTexture 面发射（CAM-CONSOLE 2026-12-12；`fdf_kind=="Texture"`
    /// 元素帧专用——E-0333 (e) 沿留清单「Texture 语句（CSimpleTexture 族）」
    /// 解封＋CAM-EV3 ⑦ 语料定谳＝帧定义声明侧。几何=本帧矩形∩裁剪；UV=
    /// `TexCoord` 四值窗（缺席=全矩形）；色=E-0223② 调制形（宿主 alpha×自
    /// alpha，rgb 无字面=白）；AlphaMode 缺席=DISABLE 0）。
    fn emit_texture_face(&mut self, node: &Node, frame: PxRect, inset: PxRect, alpha: f32) {
        let Some(raw_path) = super::texture_face_file(node) else {
            return;
        };
        let Some(path) = self.decorate_path(node, raw_path) else {
            return;
        };
        let Some(dst) = intersect_px(inset, frame) else {
            return;
        };
        let uv = super::texture_face_texcoord(node).unwrap_or([0.0, 0.0, 1.0, 1.0]);
        // E-0223 事实⑦（FUN_6f096610）：*(node+0x50)(u1) > 1.0 || *(node+0x4c)(v1) > 1.0
        // 时以 tile=1 传给 FUN_6f0c11e0 → flags = 0x11 | 0xC；否则 0x11（双轴 CLAMP）。
        let tile = uv[2] > 1.0 || uv[3] > 1.0;
        let mode = super::texture_face_alpha_mode(node);
        let index = self.texture_index_mode(&path, ui_texture_flags(tile), mode);
        let color = modulated_white_color(alpha, 1.0, None);
        self.out.quads.push(DrawQuad {
            dst,
            uv,
            uv_corners: None,
            texture: index,
            color,
            frame_alpha: alpha,
            z: None,
        });
    }

    /// 背景片+边框九宫发射（槽11 段共用面）：`node`＝属性承载帧（owner
    /// 自身或 [`control_backdrop`] 绑定面帧），`frame`＝几何承载帧矩形
    /// （px 空间）。发射序=背景→UL→UR→BL→BR→L→R→T→B（E-0223 2026-12-01 勘误增补）。
    fn emit_backdrop(&mut self, node: &Node, frame: PxRect, inset: PxRect, alpha: f32, flip: bool) {
        let face = BackdropFace::of(node);
        let scale = self.solver.scale;
        // E-0223 2026-12-01 勘误增补（0x6f0a4726/0x6f093636..674/0x6f0a4ddb..e3a）：
        // +0x1b8 = BackdropCornerSize（默认 0.025）驱动边框九宫厚度与边片 repeat；
        // +0x1bc = BackdropBackgroundSize（默认 0.0）仅驱动背景平铺，缺席/0 回落 +0x1b8。
        let corner_val = face
            .corner_size
            .map(|v| v as f32)
            .filter(|v| v.is_finite() && *v > 0.0)
            .unwrap_or(DEFAULT_BACKDROP_CORNER_SIZE);
        let corner_px = {
            let sx = corner_val * scale.x;
            let sy = corner_val * scale.y;
            (sx.is_finite() && sy.is_finite() && sx > 0.0 && sy > 0.0).then_some((sx, sy))
        };
        let bg_tile_val = face
            .background_size
            .map(|v| v as f32)
            .filter(|v| v.is_finite() && *v > 0.0)
            .unwrap_or(corner_val);
        let bg_tile_px = {
            let sx = bg_tile_val * scale.x;
            let sy = bg_tile_val * scale.y;
            (sx.is_finite() && sy.is_finite() && sx > 0.0 && sy > 0.0).then_some((sx, sy))
        };
        // 背景片：几何=Insets 内缩∩裁剪；UV=Tile 平铺倍数（帧宽/bg_tile_x × 帧高/bg_tile_y）
        // ／Mirrored 水平翻转／常态全矩形+翻转门；颜色=宿主 alpha×自 alpha 调制（E-0223②）。
        if let Some(raw_path) = (self.texture_of)(node) {
            if let Some(path) = self.decorate_path(node, &raw_path) {
                let dst = intersect_px(inset, inset_px(frame, face.insets_px_xy(scale)));
                if let Some(dst) = dst {
                    let base_uv = match (face.tile, bg_tile_px) {
                        (true, Some((sx, sy))) => [
                            0.0,
                            0.0,
                            (frame[2] - frame[0]) / sx,
                            (frame[3] - frame[1]) / sy,
                        ],
                        _ if face.mirrored => [1.0, 0.0, 0.0, 1.0],
                        _ => [0.0, 0.0, 1.0, 1.0],
                    };
                    let uv = if flip { flip_uv_gate(base_uv) } else { base_uv };
                    // 注（RENDER-EV-90-C/96-C 承载差候选，只登记零行为）：此处经
                    // `texture_index` 传 mode 0；引擎直发轨逐片 fmt 受 `BlendAll`
                    // 布尔 {false→0, true→2} 控制（RENDER-EV-85 事实③），沿留后续裁定。
                    let index = self.texture_index(&path, ui_texture_flags(face.tile));
                    self.out.quads.push(DrawQuad {
                        dst,
                        uv,
                        uv_corners: None,
                        texture: index,
                        color: modulated_white_color(alpha, 1.0, None),
                        frame_alpha: alpha,
                        z: None, // 常态 2D UI record[0]=0xf→GL_ALWAYS 与无深度等价（RENDER-EV-95 事实①②）
                    });
                }
            }
        }
        // 边框九宫（E-0223 2026-12-01 勘误增补：边厚按 X/Y 分轴；片元∩裁剪无效即跳）。
        if let Some((sx, sy)) = corner_px {
            if let Some(edge_file_mode) = face.border_mode() {
                let decorated_edge: Option<String> = if edge_file_mode {
                    face.edge_file
                        .as_deref()
                        .and_then(|raw| self.decorate_path(node, raw).map(Cow::into_owned))
                } else {
                    None
                };
                for spec in
                    backdrop_border_pieces_xy(frame, sx, sy, edge_file_mode, face.half_sides)
                {
                    if !face.piece_enabled(spec.piece) {
                        continue;
                    }
                    let path = if edge_file_mode {
                        decorated_edge.as_deref()
                    } else {
                        face.split_file_path(spec.piece)
                    };
                    let Some(path) = path else {
                        continue; // 分文件缺贴图或 DecorateFileNames 皮肤键未命中=该片不发射
                    };
                    let Some(dst) = intersect_px(inset, spec.dst) else {
                        continue;
                    };
                    // 边贴图 repeat 伸缩消费面定谳（`FUN_6f0a62dd`: `push 1` → 平铺位
                    // 0xC = REPEAT）。
                    let index = self.texture_index(path, ui_texture_flags(true));
                    self.out.quads.push(DrawQuad {
                        dst,
                        uv: spec.uv,
                        uv_corners: spec.uv_corners,
                        texture: index,
                        color: [1.0; 4], // 直发轨恒 0xFFFFFFFF（E-0223②(b)）
                        frame_alpha: alpha,
                        z: None,
                    });
                }
            }
        }
    }

    /// CONTROL 族绑定面帧（E-0069③ 绑定+E-0223④⑥ 几何；态选择=E-0255
    /// 取证增补二 事实⑤ 四态选板消费）：owner 的背景面＝属性名引用的
    /// **子帧**（FDF 子帧形态不承载布局——原版侧背景面非独立布局帧：
    /// 片元工厂四锚对宿主 `bd8a0`/insets、直发轨 `FUN_6f0a4cd0` 宿主矩形
    /// 尺寸驱动，几何恒取宿主帧矩形）。四象限换绑（原版=槽66
    /// `FUN_6f0bf4f0` 能力位 0x20 臂：FUN_6f0be5a0 四态预建背板切显隐
    /// [+0x1bc..+0x1c8]；本层同几何面换绑承载——纹理组即差量）：
    /// enabled∧¬pushed→`ControlBackdrop`／enabled∧pushed→`ControlPushedBackdrop`／
    /// ¬enabled∧¬pushed→`ControlDisabledBackdrop`／¬enabled∧pushed→
    /// `ControlDisabledPushedBackdrop`（enabled/pressed＝本帧或祖先∉/∈
    /// `disabled`/`pressed` 集）。面帧自身布局可解的罕见形由其自身走查
    /// 发射（既有通例），此处只补无布局面帧——防双重发射。
    fn control_backdrop_face_node(&mut self, id: FrameId) -> Option<&'b Node> {
        let arena = self.solver.arena;
        let enabled = !frame_in_set(arena, id, self.disabled);
        let pushed = frame_in_set(arena, id, self.pressed);
        let name = self
            .solver
            .node_of_frame(id)
            .and_then(|n| {
                // 四态选板（E-0255 取证增补二 事实⑤）；绑定缺席回落＝原版
                // 「空槽不换面」（标准按钮链无 `ControlDisabledPushedBackdrop`
                // 绑定——语料实测——按选板体 `[+0x1c8]==0 → 不切，当前面维持
                // ＝禁用面）以两态 pick 承载。
                control_state_backdrop4(n, enabled, pushed)
                    .or_else(|| control_state_backdrop(n, !enabled))
            })
            .map(str::to_owned)?;
        let face_frame = arena
            .children(id)
            .into_iter()
            .find(|c| arena.body(*c).fdf_name.as_deref() == Some(name.as_str()))?;
        if self.solver.rect_of_frame(face_frame).is_some() {
            return None;
        }
        self.solver.node_of_frame(face_frame)
    }

    /// 槽五 HIGHLIGHT 面发射（E-0255 取证增补二 事实④⑤ 消费）：门=
    /// **enabled∧hover**（原版=槽66 `FUN_6f0bf4f0` 能力位 0x40 臂 child1
    /// [+0x1b4] 显门=域A 值 1∧值 0x10；隐支=vt+0xd0——本层=门不过即不
    /// 发射）。面=槽五 `ControlMouseOverHighlight` 绑定的 HIGHLIGHT 型子帧
    /// （0x12 型门↔型名对合）；几何=**单 quad 填满宿主矩形**（原版=槽65
    /// 惰性建 CHighlightFrame bd750 SetAllPoints＋单 quad 直发体 rect 域
    /// E-0223 84a；本层=宿主矩形∩裁剪）；纹理=`HighlightAlphaFile` 经
    /// `DecorateFileNames` 皮肤键解析（E-0306 链，同背板装饰面）；混合=
    /// `HighlightAlphaMode`（E-0085⑤ 六名表；语料 EscMenu 按钮恒 ADD=3，
    /// 走 `texture_modes` 档 3 管线＝E-0223 消费注记九已落）。面帧自身
    /// 布局可解的罕见形由其自身走查发射（同背板通例，防双发）。
    fn emit_control_highlight(&mut self, id: FrameId, frame: PxRect, inset: PxRect, alpha: f32) {
        let arena = self.solver.arena;
        if frame_in_set(arena, id, self.disabled) {
            return; // 门=enabled∧hover：禁用臂原版恒 vt+0xd0 隐。
        }
        if !frame_in_set(arena, id, self.hover) {
            return;
        }
        let Some(name) = self
            .solver
            .node_of_frame(id)
            .and_then(control_mouse_over_highlight)
            .map(str::to_owned)
        else {
            return;
        };
        let face_frame = arena
            .children(id)
            .into_iter()
            .find(|c| arena.body(*c).fdf_name.as_deref() == Some(name.as_str()));
        let Some(face_frame) = face_frame else {
            return;
        };
        if self.solver.rect_of_frame(face_frame).is_some() {
            return; // 自带布局的 HIGHLIGHT 帧由自身走查发射（防双发）。
        }
        let Some(face_node) = self.solver.node_of_frame(face_frame) else {
            return;
        };
        let Some(raw_path) = highlight_alpha_file(face_node) else {
            return;
        };
        let Some(path) = self.decorate_path(face_node, raw_path) else {
            return;
        };
        let Some(dst) = intersect_px(inset, frame) else {
            return;
        };
        let mode = highlight_alpha_mode(face_node);
        let index = self.texture_index_mode(&path, ui_texture_flags(false), mode);
        self.out.quads.push(DrawQuad {
            dst,
            uv: [0.0, 0.0, 1.0, 1.0],
            uv_corners: None,
            texture: index,
            color: modulated_white_color(alpha, 1.0, None),
            frame_alpha: alpha,
            z: None,
        });
    }

    fn frame(&mut self, id: FrameId, clip: PxRect) {
        // 借用值先拷出（flags/alpha 为 Copy；Node 引用经 'b 独立存活）。
        let arena = self.solver.arena;
        let body = arena.body(id);
        let flags = body.flags_c; // this+0xb0 门控 dword 的模型承载（cframe）
        let alpha = body.alpha();
        // 守卫（E-0216 ①；极性＝模块文档选型 1）。
        if (flags & SLOT9_GUARD_VISIBLE_MASK) != 0 || (flags & SLOT9_GUARD_EXTRA_MASK) != 0 {
            return;
        }
        // 槽46 边界矩形 → 槽47 内衬（矩形相交承载，选型 2）。
        let bounds = self.solver.rect_of_frame(id);
        let inset = bounds
            .map(|r| intersect_px(clip, layout_to_px(&r, &self.host)))
            .flatten()
            .unwrap_or(clip);
        // 翻转门（flags&4 ∧ flags&8，E-0216 ①/⑧）。
        let flip = (flags & SLOT9_FLIP_U_BIT) != 0 && (flags & SLOT9_FLIP_V_BIT) != 0;
        // 绘制三元组门（flags&3==0；守卫已保证到此处 &3==0，条件照录）。
        if (flags & SLOT9_GUARD_VISIBLE_MASK) == 0 {
            // 槽11 背景子件（FUN_6f18f030 → CSimpleTexture 族派发）+槽13/直发
            // 轨边框九宫（E-0223②③④ 收口）；随后 CONTROL 族 ControlBackdrop
            // 绑定面（E-0223②：CBackdropFrame 槽11 覆写=先 CFrame 槽11 全行为
            // +背景片——绑定面随宿主绘制段发射）。
            if let Some(frame) = bounds.map(|r| layout_to_px(&r, &self.host)) {
                if let Some(node) = self.solver.node_of_frame(id) {
                    // CSimpleTexture 语句面（CAM-CONSOLE 2026-12-12：Texture
                    // 元素帧专用——与本路互斥：resolver 已并 File 读，背板路
                    // 对 Texture 帧跳过防双发）。
                    if arena.body(id).fdf_kind.as_deref() == Some("Texture") {
                        self.emit_texture_face(node, frame, inset, alpha);
                    } else {
                        self.emit_backdrop(node, frame, inset, alpha, flip);
                    }
                }
                if let Some(face_node) = self.control_backdrop_face_node(id) {
                    self.emit_backdrop(face_node, frame, inset, alpha, flip);
                }
                // 槽五 HIGHLIGHT 面（E-0255 取证增补二 事实④⑤：门=enabled∧hover，
                // 单 quad 填满宿主＋HighlightAlphaMode 管线档）。
                self.emit_control_highlight(id, frame, inset, alpha);
                // C2（E-0315 事实②）：CCheckBox 勾选高亮叠加（启用→CheckBoxCheckHighlight，
                // 禁用→CheckBoxDisabledCheckHighlight；SetAllPoints 填满控件矩形）。
                self.emit_checkbox_highlight(id, frame, inset, alpha, flip);
            }
            // 槽12 基体=空体（FUN_6f09bac0 return）。
        }
        // 子链遍历（this+0x1c 头 → node+8 兄弟；arena children Vec 序＝头插序）。
        let children = arena.children(id);
        for child in children {
            self.frame(child, inset);
        }
        // 裁剪还原：inset 为局部变量，递归返回即还原（槽9 尾部语义）。
    }

    fn emit_checkbox_highlight(
        &mut self,
        id: FrameId,
        frame: PxRect,
        inset: PxRect,
        alpha: f32,
        flip: bool,
    ) {
        let Some(widgets) = self.widgets else {
            return;
        };
        if !widgets.checked_frames.contains(&id) {
            return;
        }
        let arena = self.solver.arena;
        let disabled = frame_in_set(arena, id, self.disabled);
        let Some(node) = self.solver.node_of_frame(id) else {
            return;
        };
        let Some(hi_name) = checkbox_highlight_frame_name(node, disabled) else {
            return;
        };
        let hi_node = arena
            .children(id)
            .into_iter()
            .find(|c| arena.body(*c).fdf_name.as_deref() == Some(hi_name))
            .and_then(|c| self.solver.node_of_frame(c));
        let Some(hi_node) = hi_node else {
            return;
        };
        let Some(raw_path) = highlight_alpha_file(hi_node) else {
            return;
        };
        let Some(path) = self.decorate_path(hi_node, raw_path) else {
            return;
        };
        let Some(dst) = intersect_px(inset, frame) else {
            return;
        };
        let uv = if flip {
            flip_uv_gate([0.0, 0.0, 1.0, 1.0])
        } else {
            [0.0, 0.0, 1.0, 1.0]
        };
        let index = self.texture_index(&path, UI_TEXTURE_FLAGS_BASE);
        self.out.quads.push(DrawQuad {
            dst,
            uv,
            uv_corners: None,
            texture: index,
            color: [1.0; 4],
            frame_alpha: alpha,
            z: None,
        });
    }

    /// 展开中 `CPopupMenu` 置顶层背板＋悬停 quad（几何/面节点解析＝E-0315 事实④
    /// `CMenu` 模板链＋E-0223②③④ [`Self::emit_backdrop`] 单源；旧 emit_overlays
    /// popup 臂原样外移）。发射时点＝屏文字发射段**之后**（见
    /// [`emit_open_popup_overlay_after_text_xy`]）——置顶菜单背板盖住一切屏内
    /// 文字，仅菜单项文字（[`super::popup_items::popup_item_text_quads_xy`]）
    /// 在其上。旧「随 emit_overlays 先于屏文字发射」＝两段式承载（quad 走查先、
    /// 字形发射后）下被盖行的标题文字穿透背板（2026-12-11 用户报障「下拉菜单
    /// 没有把下面的选项盖住」修复；QUAD 实证：背板 #143–150、穿透字形 #174）。
    fn emit_open_popup(&mut self, popup: &OpenPopupOverlay, clip: PxRect) {
        if let Some(dst) = intersect_px(clip, popup.menu_px) {
            // 展开菜单背板＝CMenu `ControlBackdrop` 绑定面帧（E-0315 事实④
            // 模板链；几何＝宿主帧矩形，E-0223④⑥）——走查侧
            // [`Self::emit_backdrop`] 单源发射（背景片 Tile/Insets/调制＋
            // 边框九宫，E-0223 2026-12-01 勘误增补语义；面节点按名解析＝
            // 同名模板实例共享同一继承面）。旧「整贴拉伸／无面实心深色」
            // 工程承载废止（2026-12-11 用户报障对版窗）。
            if let Some(name) = popup.backdrop_frame.as_deref() {
                if let Some(node) = self.solver.node_of_name(name) {
                    self.emit_backdrop(node, popup.menu_px, dst, 1.0, false);
                }
            }
            if let Some(hi) = popup
                .hover_index
                .and_then(|i| popup.item_px.get(i).copied())
            {
                // C11 改接（2026-12-06 M-TEXT-3；被改旧行为注记）：悬停高亮
                // quad＝高亮子件色通道（项 +0x240/+0x244 色选→子件 +0x28c，
                // E-0334 增补 C 节绘制站；色＝ARGB 打包）。语料菜单两色恒 0
                // （第二 ctor 清零站 0x6f0ac8b7/c1、apply[15] 无语料定义色块）
                // ⇒ 子件色 0 时不得画工程承载色（增补契约 C11）——旧 +0x204
                // 展包 quad 承载废止；可见高亮仍走 +0x1f8 文字色通道（C5 既有
                // statecolor 承载不变）。
                if popup.highlight_child_color != 0 {
                    if let Some(hdst) = intersect_px(clip, hi) {
                        let widx = self.texture_index(SOLID_WHITE_TEX_KEY, UI_TEXTURE_FLAGS_BASE);
                        self.out.quads.push(DrawQuad {
                            dst: hdst,
                            uv: [0.0, 0.0, 1.0, 1.0],
                            uv_corners: None,
                            texture: widx,
                            color: crate::render::frameui::listbox_highlight_e0334b::unpack_argb_e0334b(
                                popup.highlight_child_color,
                            ),
                            frame_alpha: 1.0,
                            z: None,
                        });
                    }
                }
            }
        }
    }

    /// 发射主帧树之上的表单控件浮层（E-0315 C4/C5：确认暗幕）。
    /// 展开中 `CPopupMenu` 背板**不在本站**（置顶层后置站发射，见
    /// [`Self::emit_open_popup`]／[`emit_open_popup_overlay_after_text_xy`]）。
    /// `CEditBox` 光标不在此发射——它是光标帧的 `'|'` 字形（`EditBoxCaretOverlay`），
    /// 由文字发射站出字（[`super::editbox::editbox_caret_quads`]）。
    fn emit_overlays(&mut self, w: &WidgetRenderOverlay<'_>, clip: PxRect) {
        // E-0317 C2：Skirmish MapListBox 可见行（选中底框 0x990000ff＋行图标 BLP）。
        for row in &w.map_list_rows {
            if row.selected {
                if let Some(mut dst) = intersect_px(clip, row.row_px) {
                    // 高亮右界裁剪（`highlight_clip_x1_px`）：滚动条帧带内不发射
                    // ＝「高亮画在滚动条之下」的等价可见结果（字段文档载机制链）。
                    if let Some(cx1) = row.highlight_clip_x1_px {
                        dst[2] = dst[2].min(cx1);
                    }
                    if dst[2] > dst[0] {
                        let widx = self.texture_index(SOLID_WHITE_TEX_KEY, UI_TEXTURE_FLAGS_BASE);
                        self.out.quads.push(DrawQuad {
                            dst,
                            uv: [0.0, 0.0, 1.0, 1.0],
                            uv_corners: None,
                            texture: widx,
                            color: row.sel_bg_color,
                            frame_alpha: 1.0,
                            z: None,
                        });
                    }
                }
            }
            if let Some(dst) = intersect_px(clip, row.icon_px) {
                let tidx = self.texture_index(row.icon_tex, UI_TEXTURE_FLAGS_BASE);
                self.out.quads.push(DrawQuad {
                    dst,
                    uv: [0.0, 0.0, 1.0, 1.0],
                    uv_corners: None,
                    texture: tidx,
                    color: [1.0; 4],
                    frame_alpha: 1.0,
                    z: None,
                });
            }
        }
        // E-0317 C4：MapInfoPane 图标（AuthIcon / MaxPlayersIcon）。
        for ico in &w.map_info_icons {
            if let Some(dst) = intersect_px(clip, ico.dst_px) {
                let tidx = self.texture_index(ico.tex, UI_TEXTURE_FLAGS_BASE);
                self.out.quads.push(DrawQuad {
                    dst,
                    uv: [0.0, 0.0, 1.0, 1.0],
                    uv_corners: None,
                    texture: tidx,
                    color: [1.0; 4],
                    frame_alpha: 1.0,
                    z: None,
                });
            }
        }
        // E-0321③/E-0329④（2026-12-08 R126）：`MinimapImage` 归档真图叠层——贴图键＝
        // 解码产物身份键（载荷由合成侧按同键插入缓存；与占位图标层同序后发）。
        for mm in &w.map_minimap {
            if let Some(dst) = intersect_px(clip, mm.dst_px) {
                let tidx = self.texture_index(&mm.tex_key, UI_TEXTURE_FLAGS_BASE);
                self.out.quads.push(DrawQuad {
                    dst,
                    uv: [0.0, 0.0, 1.0, 1.0],
                    uv_corners: None,
                    texture: tidx,
                    color: [1.0; 4],
                    frame_alpha: 1.0,
                    z: None,
                });
            }
        }
        if let Some(scrim_color) = w.confirm_scrim {
            let idx = self.texture_index(SOLID_WHITE_TEX_KEY, UI_TEXTURE_FLAGS_BASE);
            self.out.quads.push(DrawQuad {
                dst: clip,
                uv: [0.0, 0.0, 1.0, 1.0],
                uv_corners: None,
                texture: idx,
                color: scrim_color,
                frame_alpha: 1.0,
                z: None,
            });
        }
    }
}
