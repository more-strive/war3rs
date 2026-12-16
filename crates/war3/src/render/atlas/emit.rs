//! 递归出字（槽9 序镜像）与 TEXT 帧字体参数提取。

use super::*;

/// 递归出字（槽9 序镜像：守卫→矩形→TEXT 帧发射→子链）。
pub(super) fn emit_frame(
    solver: &mut TextLayoutMirror<'_>,
    id: FrameId,
    host: LayoutRect,
    ui_scale: UiScale,
    y_scale: f32,
    provider: &AtlasGlyphProvider<'_>,
    hover: Option<FrameId>,
    pressed: Option<FrameId>,
    disabled: &[FrameId],
    out: &mut ScreenTextEmit,
) {
    let body = solver.arena.body(id);
    let flags = body.flags_c;
    if (flags & SLOT9_GUARD_VISIBLE_MASK) != 0 || (flags & SLOT9_GUARD_EXTRA_MASK) != 0 {
        return;
    }
    // TEXT 帧发射（矩形=帧全矩形，无内衬——文本不受 Backdrop Insets 面）。
    // TEXTBUTTON/GLUETEXTBUTTON 继承 TEXT；主菜单按钮标签使用这两个派生
    // 类型，不能只按基类精确匹配，否则整屏按钮会只剩背景 quad、没有文字。
    if is_text_frame_kind(solver.arena.body(id).fdf_kind.as_deref()) {
        match (solver.node_of_frame(id), solver.rect_of_frame(id)) {
            (Some(node), Some(rect)) => {
                // 文本源：运行期覆写（`SetText` 回写面，`WidgetRenderOverlay::runtime_text`）
                // 顶替编译期 `Node.text`；字体＝自有声明，缺则父链一跳（按钮 `FrameFont`）。
                let inherited_font = solver.inherited_frame_font(id, node);
                let params = match solver.runtime_text.and_then(|m| m.get(&id)) {
                    Some(rt) => text_params_runtime(node, inherited_font, rt, ui_scale.y, y_scale),
                    None => text_params(node, inherited_font, ui_scale.y, y_scale),
                };
                if let Some(params) = params {
                    // 三态色选择（E-0275⑤ 槽66 真值表——
                    // [`crate::font::statecolor::select_state_color`] 单源）：
                    // 域A=ACTIVE（激活域恒置——非激活面=控件使能域未建沿
                    // 留）+HOVER（悬停目标=本帧或祖先）；域B bit1=
                    // FontHighlightColor 声明在场（&4 支置位源）；旗标块=
                    // FDF FontFlags（0x200 HIGHLIGHTONMOUSEOVER）。按下位
                    // （域A bit2∧域B=按压高亮）=按压域未建沿留。
                    if params.highlight.is_some() || params.disabled.is_some() {
                        out.frames_hilite_declared += 1;
                    }
                    let a_cur = if disabled_frame(solver.arena, id, disabled) {
                        // 禁用控件=域A ACTIVE 清（E-0275⑤ 真值表非激活支；
                        // E-0166/E-0296 BN 门消费——灰化文字面）。
                        0
                    } else {
                        crate::glue::ctrlrt::domain_a::ACTIVE
                    } | if frame_under_hover(solver.arena, id, hover) {
                        crate::glue::ctrlrt::domain_a::HOVER
                    } else {
                        0
                    } | if frame_under_hover(solver.arena, id, pressed) {
                        crate::glue::ctrlrt::domain_a::PRESSED
                    } else {
                        0
                    };
                    let b_cur = if params.highlight.is_some() {
                        crate::font::statecolor::DOMAIN_B_CUSTOM_COLOR_PRESENT
                    } else {
                        0
                    };
                    let colors = crate::font::statecolor::TextRuntimeColors {
                        color: crate::font::statecolor::pack_argb(
                            params.color[0],
                            params.color[1],
                            params.color[2],
                            params.color[3],
                        ),
                        highlight: params
                            .highlight
                            .map(|c| crate::font::statecolor::pack_argb(c[0], c[1], c[2], c[3]))
                            .unwrap_or(
                                crate::font::statecolor::TextRuntimeColors::CTOR_DEFAULT.highlight,
                            ),
                        disabled: params
                            .disabled
                            .map(|c| crate::font::statecolor::pack_argb(c[0], c[1], c[2], c[3]))
                            .unwrap_or(
                                crate::font::statecolor::TextRuntimeColors::CTOR_DEFAULT.disabled,
                            ),
                    };
                    let selection = crate::font::statecolor::select_state_color(
                        a_cur,
                        b_cur,
                        params.font_flags,
                        &colors,
                    );
                    let color = match selection {
                        crate::font::statecolor::StateColorSelection::Highlight { argb }
                        | crate::font::statecolor::StateColorSelection::Normal { argb }
                        | crate::font::statecolor::StateColorSelection::Grayed { argb }
                        | crate::font::statecolor::StateColorSelection::Disabled { argb } => {
                            if matches!(
                                selection,
                                crate::font::statecolor::StateColorSelection::Highlight { .. }
                            ) {
                                out.frames_hover_hilite += 1;
                            }
                            let b = argb.to_le_bytes();
                            // ARGB 打包（R<<24|G<<16|B<<8|A——低字节=alpha）。
                            [
                                f32::from(b[3]) / 255.0,
                                f32::from(b[2]) / 255.0,
                                f32::from(b[1]) / 255.0,
                                f32::from(b[0]) / 255.0,
                            ]
                        }
                    };
                    // 字体名选择面（E-0236①恒等绑定+E-0275②名→实文件双真路：
                    // 名=装载文件（不分大小写）→Named；miss（语料 FrameFont
                    // 全注册键名/空名）→父链→CScreenFrame FRIZQT 默认档
                    // =DefaultFallback。**选择先于出字**（E-0275 消费序：
                    // 单 face 承载下分类先行，多 face 装载挂此点）。
                    let selection =
                        select_text_font(params.font_name.as_deref(), provider.font_file());
                    match selection {
                        TextFontSelection::Named => out.frames_named_font += 1,
                        TextFontSelection::DefaultFallback => out.frames_fallback_font += 1,
                        TextFontSelection::Unverified => out.frames_font_unverified += 1,
                    }
                    // CJK 接管门（用户令 2026-11-19 本机实测行为——运行期
                    // 字体钩机械重建：名非可装载文件→dfst face）。
                    let cjk = provider.cjk_takeover(params.font_name.as_deref());
                    if cjk {
                        out.frames_font_hooked += 1;
                    }
                    let face = provider.face_view(cjk);
                    let px = layout_to_px(&rect, &host);
                    // 对齐锚矩形（E-0339 C1）：帧矩形整体平移 FontJustificationOffset
                    // （x·sx 右移、y·sy 上移＝屏幕系 −）；宽高/折行预算仍取帧矩形。
                    let anchor_px =
                        justification_anchor_rect_e0339(px, params.just_offset, ui_scale);
                    // 按下文字位移（E-0255 取证增补二 事实⑥⑦⑧消费）：按压目标帧
                    // （本帧或祖先∈pressed 集）携 `ButtonPushedTextOffset x y`（语料
                    // EscMenuButtonTemplate=0.002f -0.002f）时锚矩形平移 [+x·sx, −y·sy]
                    // （FDF y-up→屏幕系 −，同 FontJustificationOffset 换算族）；宽高/
                    // 折行预算不动。菜单侧运行期消费站未定位＝事实⑦沿留（登记不猜），
                    // 产品按 attr 名义承载（`ButtonPushedTextOffset`＝引擎声明语义面
                    // ＋HUD 族 CSimpleButton ctor ±0.001/SetState 文本同步同形，E-0209）。
                    let anchor_px = match pressed_text_offset_px(solver, id, pressed, ui_scale) {
                        Some([dx, dy]) => [
                            anchor_px[0] + dx,
                            anchor_px[1] + dy,
                            anchor_px[2] + dx,
                            anchor_px[3] + dy,
                        ],
                        None => anchor_px,
                    };
                    // 折行预算＝帧宽＋工程容差（容差只进预算，不进帧矩形——
                    // 见 [`TEXT_WRAP_SLACK_PX`]）。
                    let max_width = (px[2] - px[0]).max(0.0) + TEXT_WRAP_SLACK_PX;
                    // 对齐锚（E-0224① db0c0 体：水平=左/中/右沿、垂直=JustV
                    // 三支首基线——模块声明 3；矩形=父帧矩形继承面既有回退，
                    // 不回退）。
                    let quads = text_markup_quads_e0224_anchored(
                        &params.text,
                        params.font_size,
                        params.font_flags,
                        params.align,
                        params.align_v,
                        max_width,
                        color,
                        anchor_px,
                        params.frame_height,
                        y_scale,
                        params.char_spacing,
                        &face,
                    );
                    // 阴影面（E-0234①：影先主后逐字形交织+影色单色+alpha=
                    // 基色；Δ=相对偏移×ui_scale 半元舍入，FDF y-up→屏幕
                    // y-down 翻 y）。
                    let quads = match params.shadow {
                        Some(sh) => {
                            let d = shadow_offset_e0234_xy(sh.offset, ui_scale);
                            let color = [sh.rgb[0], sh.rgb[1], sh.rgb[2], params.color[3]];
                            shadow_quads_e0234(&quads, [d[0], -d[1]], color)
                        }
                        None => quads,
                    };
                    out.frames_emitted += 1;
                    out.quads.extend(quads);
                } else {
                    out.frames_skipped += 1;
                }
            }
            _ => out.frames_skipped += 1,
        }
    }
    let children = solver.arena.children(id);
    for child in children {
        emit_frame(
            solver, child, host, ui_scale, y_scale, provider, hover, pressed, disabled, out,
        );
    }
}

fn is_text_frame_kind(kind: Option<&str>) -> bool {
    matches!(kind, Some("TEXT" | "TEXTBUTTON" | "GLUETEXTBUTTON"))
}

/// 按下文字位移对（像素；E-0255 取证增补二 事实⑥⑦⑧消费）：本帧或祖先∈
/// `pressed` 集时读该帧 `ButtonPushedTextOffset`（同名末次声明；缺两 float=
/// 无位移），换算 `[x·sx, −y·sy]`（FDF y-up→屏幕系 −）。非按压/无声明=None。
fn pressed_text_offset_px(
    solver: &TextLayoutMirror<'_>,
    id: FrameId,
    pressed: Option<FrameId>,
    ui_scale: UiScale,
) -> Option<[f32; 2]> {
    let target = pressed?;
    let mut cur = Some(id);
    while let Some(c) = cur {
        if c == target {
            let node = solver.node_of_frame(c)?;
            let v = node
                .properties
                .iter()
                .rev()
                .find(|p| p.name == "ButtonPushedTextOffset")?;
            let f = |i: usize| -> f32 { v.values.get(i).and_then(prop_value_f32).unwrap_or(0.0) };
            return Some([f(0) * ui_scale.x, -f(1) * ui_scale.y]);
        }
        cur = solver.arena.body(c).parent;
    }
    None
}

/// TEXT 帧字体参数（E-0224② 运行侧参数面消费+E-0234① 阴影面；`None`=无
/// 文本/无字号——跳过计数承载）。属性同名取最后声明（frameui 选型 5 同口径）。
pub(super) struct TextParams {
    pub(super) text: String,
    pub(super) font_size: u16,
    /// 帧高链值入参（FIXEDSIZE=面像素高/y_scale 等价形、否则=字号×ui_scale）。
    pub(super) frame_height: f32,
    pub(super) font_flags: u32,
    /// FrameFont 首参＝字体名（E-0236① 恒等绑定输入；缺省 `None` → 默认档）。
    pub(super) font_name: Option<String>,
    align: crate::font::MarkupAlign,
    /// 垂直对齐（E-0224② FontJustificationV 三名表；缺省 Top=构造零值
    /// 推断级——模块声明 3）。
    align_v: MarkupVAlign,
    color: [f32; 4],
    /// FontHighlightColor 0x16e（E-0275④ &4 支=域B bit1 置位源——
    /// 声明在场即「自定义高亮色在场」）。
    highlight: Option<[f32; 4]>,
    /// FontDisabledColor（E-0275④ &0x100 支=旗标 0x80 置位源）。
    disabled: Option<[f32; 4]>,
    pub(super) char_spacing: f32,
    /// 整段文字原点位移对（E-0339 契约 C1：FDF `FontJustificationOffset x y` →
    /// `rt+0x208/+0x20c` → 槽66 文字块原点＝帧原点＋对×帧尺度；缺省 (0,0)）。
    pub(super) just_offset: [f32; 2],
    /// 阴影面（E-0234① 消费刀）：`Some`=`FontShadowColor` 声明在场（门=
    /// 槽66 `FUN_6f0a9490(4)` 位——位 4 写方已证＝APPLY `&0x90` 支
    /// `FUN_6f0a9390`〔影色 0x10 或 `FontShadowOffset` 0x80 任一声明即置，
    /// E-0339 事实②〕；**语料实证**主菜单按钮/RealmSelect 文本全带=color+offset
    /// 成对声明，无色无影无反例）；`rgb`=影色 RGB（**alpha 恒基色**=FUN_6f0dc380
    /// `CONCAT13(ctx+0x2f, ctx+0x30)`——声明 A 值〔语料 0.9〕不进此路，
    /// 6f0e06d0/6f0dfcd0 的 `+0x33=min(影,基)` 钳链消费端未见=登记沿留）；
    /// `offset`=FDF `FontShadowOffset` 相对两 float→`rt+0x210/+0x214`（E-0339
    /// 事实①②；缺省 (0,0)＝APPLY 支未声明时对取定义侧记录缺省值）。
    shadow: Option<ShadowFace>,
}

/// 阴影参数面（E-0234①）。
#[derive(Debug, Clone, Copy, PartialEq)]
struct ShadowFace {
    rgb: [f32; 3],
    offset: [f32; 2],
}

/// 属性取值（同名最后声明）。
fn last_prop<'a>(node: &'a Node, name: &str) -> Option<&'a [crate::fdf::Value]> {
    node.properties
        .iter()
        .rev()
        .find(|p| p.name == name)
        .map(|p| p.values.as_slice())
}

/// 帧自有无字体声明（`FrameFont`/`FontHeight` 任一在场）。
pub(super) fn has_own_font(node: &Node) -> bool {
    last_prop(node, "FrameFont").is_some() || last_prop(node, "FontHeight").is_some()
}

/// 按钮帧的 `FrameFont`（父链字体一跳的供体：仅 `TEXTBUTTON`/`GLUETEXTBUTTON`——
/// FDF `ButtonText` 子帧自身无字体声明时字号/字体名取自外层按钮，如
/// `StandardPopupMenuTitleTextTemplate` ← `StandardPopupMenuTitleTemplate`）。
pub(super) fn button_frame_font(parent_node: &Node) -> Option<&[crate::fdf::Value]> {
    if !matches!(
        node_frame_type(parent_node),
        Some("TEXTBUTTON" | "GLUETEXTBUTTON")
    ) {
        return None;
    }
    last_prop(parent_node, "FrameFont")
}

/// 属性浮点（Num 字面解析；非数=None）。
fn prop_f32(values: &[crate::fdf::Value]) -> Option<f32> {
    values.first().and_then(|v| match v {
        crate::fdf::Value::Num(s) => s.parse::<f32>().ok(),
        _ => None,
    })
}

/// TEXT 帧字体参数提取（模块声明 2 换算承载；语料形状=E-0103 36 字体属性族：
/// FrameFont `[名,高,串]`/FontColor `R G B[,A]`/FontFlags "名"/JustificationH
/// 名/FontHeight 单值）。`y_scale`=全局 Y 分辨率缩放（FIXEDSIZE 行高源
/// 面像素高/y_scale——E-0224① FUN_6f0cf000 等价形）。编译期 `Node.text` 源。
pub(super) fn text_params(
    node: &Node,
    inherited_font: Option<&[crate::fdf::Value]>,
    ui_scale: f32,
    y_scale: f32,
) -> Option<TextParams> {
    // 文本（编译期字符串域已解析——Node.text；空文本跳过）。
    let text_node = node.text.as_ref()?;
    if text_node.value.is_empty() {
        return None;
    }
    text_params_for(
        node,
        inherited_font,
        &text_node.value,
        None,
        ui_scale,
        y_scale,
    )
}

/// [`text_params`] 的运行期覆写形：`rt.text` 顶替编译期文本（`SetText` 写 `rt+0x1e8`；
/// 空串＝无字形，跳过），`rt.valign` 在场即顶替 FDF `FontJustificationV`（代码置位
/// `FUN_6f0aa2b0` 后写胜声明）。
pub(super) fn text_params_runtime(
    node: &Node,
    inherited_font: Option<&[crate::fdf::Value]>,
    rt: &RuntimeText,
    ui_scale: f32,
    y_scale: f32,
) -> Option<TextParams> {
    if rt.text.is_empty() {
        return None;
    }
    text_params_for(node, inherited_font, &rt.text, rt.valign, ui_scale, y_scale)
}

/// 参数提取本体（两文本源共用）：`text`＝生效文本；`valign`＝垂直对齐覆写（`None`＝
/// FDF 声明/构造缺省）；`inherited_font`＝帧自有声明缺席时的父链字体一跳
/// （[`button_frame_font`]——E-0275② `FUN_6f0999d0`「自有 `+0x34>0` 直取否则父链」）。
pub(super) fn text_params_for(
    node: &Node,
    inherited_font: Option<&[crate::fdf::Value]>,
    text: &str,
    valign: Option<MarkupVAlign>,
    ui_scale: f32,
    y_scale: f32,
) -> Option<TextParams> {
    // 字号：FRAME 型 FrameFont 高（values[1]）优先、FontHeight 单值次之
    // （E-0224②：FrameFont 0x17d→def+0x8c=高、FontHeight 0x16d→def+0x194）；
    // 两者皆缺＝取父链字体一跳（仍缺 ⇒ 无字号，跳过计数承载）——`inherited_font`
    // 由调用方保证「自身两类声明皆缺」时才在场（`TextLayoutMirror::inherited_frame_font`）。
    let frame_font = last_prop(node, "FrameFont").or(inherited_font);
    let font_height = last_prop(node, "FontHeight");
    let rel = match (frame_font, font_height) {
        (Some(v), _) if v.len() >= 2 => match &v[1] {
            crate::fdf::Value::Num(s) => s.parse::<f32>().ok(),
            _ => None,
        },
        (None, Some(v)) => prop_f32(v),
        _ => None,
    }?;
    // 字号链（模块声明 2）：请求=相对高 × ui_scale（工程承载）→
    // font_pixel_height_e0224（FUN_6f0e1200 体：max(请求,2.0/Y缩放)→round→
    // min(…,32)）。
    let font_size = font_pixel_height_e0224(rel * ui_scale, y_scale);
    let px_height = font_size as f32;
    // 旗标（FDF 位面——markup_walk 内两级映射；"名" 串按空白逐名查八名表）。
    let font_flags = last_prop(node, "FontFlags")
        .and_then(|v| v.first())
        .and_then(|v| match v {
            crate::fdf::Value::Str(s) => Some(s),
            _ => None,
        })
        .map(|s| {
            s.split_whitespace()
                .filter_map(crate::font::fontflags_flag)
                .fold(0u32, |acc, b| acc | b)
        })
        .unwrap_or(0);
    // 字体名（E-0236①：FrameFont 首参＝名，恒等绑定后即开档名候选；名不可装载
    // 时引擎走「柄 0 → 父链 → 默认档」——本面在 provider 已声明文件时计数回退）。
    let font_name = frame_font.and_then(|v| v.first()).and_then(|v| match v {
        crate::fdf::Value::Str(s) => Some(s.clone()),
        _ => None,
    });
    // 行高源（E-0236③：引擎位 4=FIXEDSIZE ∧ ¬(ctx+0x70 & 0x80 斜体)——斜体位在
    // FDF 驱动链静态不可达（E-0220 静态无写方），故 ctx 旗标取 0）。
    let source = line_height_source(font_flags, 0);
    let frame_height = ctx_line_height(source, px_height, px_height, y_scale);
    // 水平对齐（三名表 0/1/2；缺省左=构造零值面）。
    let align = last_prop(node, "FontJustificationH")
        .and_then(|v| v.first())
        .map(|v| match v {
            crate::fdf::Value::Ident(s) => match s.as_str() {
                "JUSTIFYCENTER" => crate::font::MarkupAlign::Center,
                "JUSTIFYRIGHT" => crate::font::MarkupAlign::Right,
                _ => crate::font::MarkupAlign::Left,
            },
            crate::fdf::Value::Num(s) => match s.parse::<i32>().unwrap_or(0) {
                1 => crate::font::MarkupAlign::Center,
                2 => crate::font::MarkupAlign::Right,
                _ => crate::font::MarkupAlign::Left,
            },
            _ => crate::font::MarkupAlign::Left,
        })
        .unwrap_or(crate::font::MarkupAlign::Left);
    // 垂直对齐（E-0224② FontJustificationV 三名表 0x175/0x176/0x177→
    // JUSTIFYTOP/MIDDLE/BOTTOM；缺省 Top=构造零值推断级——模块声明 3）。
    let align_v = last_prop(node, "FontJustificationV")
        .and_then(|v| v.first())
        .map(|v| match v {
            crate::fdf::Value::Ident(s) => match s.as_str() {
                "JUSTIFYMIDDLE" => MarkupVAlign::Middle,
                "JUSTIFYBOTTOM" => MarkupVAlign::Bottom,
                _ => MarkupVAlign::Top,
            },
            crate::fdf::Value::Num(s) => match s.parse::<i32>().unwrap_or(0) {
                1 => MarkupVAlign::Middle,
                2 => MarkupVAlign::Bottom,
                _ => MarkupVAlign::Top,
            },
            _ => MarkupVAlign::Top,
        })
        .unwrap_or(MarkupVAlign::Top);
    // 运行期覆写在场即胜（`FUN_6f0aa2b0` 代码置位后写）。
    let align_v = valign.unwrap_or(align_v);
    // 颜色（FontColor R G B[,A]；缺省 A=1.0——E-0224② setter 缺省面）。
    let color = last_prop(node, "FontColor")
        .map(|v| {
            let f = |i: usize| -> f32 {
                v.get(i)
                    .and_then(|x| match x {
                        crate::fdf::Value::Num(s) => s.parse::<f32>().ok(),
                        _ => None,
                    })
                    .unwrap_or(1.0)
            };
            [f(0), f(1), f(2), if v.len() >= 4 { f(3) } else { 1.0 }]
        })
        .unwrap_or([1.0; 4]);
    // 字符间距（FontCharSpacing 0x17c 单 float；槽66 路径恒 0=缺省）。
    let char_spacing = last_prop(node, "FontCharSpacing")
        .and_then(prop_f32)
        .unwrap_or(0.0);
    // 整段文字原点位移（E-0339 C1：FontJustificationOffset → rt+0x208/+0x20c →
    // 槽66 origin＝帧原点＋对×帧尺度；位移只进文字块原点，不进帧矩形/折行预算）。
    let just_offset = justification_offset_e0339(node);
    // 阴影面（E-0234①）：FontShadowColor 0x173 颜色文法 R G B A（RGB 消费，
    // alpha 恒基色——见 TextParams.shadow 注记）+ FontShadowOffset 0x174 两
    // float（MASK_SET2×2=E-0224② def+0x1e0/+0x1e4 对）。缺 offset=零位移
    // 承载（ctor float 对 ±1/64 消费面未证——语料色/偏移恒成对无反例）。
    let shadow = last_prop(node, "FontShadowColor").map(|v| {
        let f = |i: usize| -> f32 {
            v.get(i)
                .and_then(|x| match x {
                    crate::fdf::Value::Num(s) => s.parse::<f32>().ok(),
                    _ => None,
                })
                .unwrap_or(0.0)
        };
        ShadowFace {
            rgb: [f(0), f(1), f(2)],
            offset: last_prop(node, "FontShadowOffset")
                .map(|v| {
                    [
                        prop_f32(v).unwrap_or(0.0),
                        v.get(1).and_then(prop_value_f32).unwrap_or(0.0),
                    ]
                })
                .unwrap_or([0.0, 0.0]),
        }
    });
    // 高亮/禁用色（E-0275④ 文法 NUM×4；缺席=None——运行色域用 ctor 缺省）。
    let rgba4 = |name: &str| -> Option<[f32; 4]> {
        last_prop(node, name).map(|v| {
            let f = |i: usize| -> f32 {
                v.get(i)
                    .and_then(|x| match x {
                        crate::fdf::Value::Num(st) => st.parse::<f32>().ok(),
                        _ => None,
                    })
                    .unwrap_or(1.0)
            };
            [f(0), f(1), f(2), if v.len() >= 4 { f(3) } else { 1.0 }]
        })
    };
    Some(TextParams {
        text: text.to_string(),
        font_size,
        frame_height,
        font_flags,
        font_name,
        align,
        align_v,
        color,
        highlight: rgba4("FontHighlightColor"),
        disabled: rgba4("FontDisabledColor"),
        char_spacing,
        just_offset,
        shadow,
    })
}

/// 单值→f32（FontShadowOffset 第二分量复用）。
fn prop_value_f32(v: &crate::fdf::Value) -> Option<f32> {
    match v {
        crate::fdf::Value::Num(s) => s.parse::<f32>().ok(),
        _ => None,
    }
}
