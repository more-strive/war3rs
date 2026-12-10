//! 屏 11 `ChatScrollBar` 子件协议与滑块锚（E-0325 增补五事实⑬ 消费，
//! MENU-CHAT-SCROLLBAR-W，2026-12-10；证据契约见 [`super`] 档头）。
//!
//! ①定位：屏 11 `ChatTextArea` 的 `TextAreaScrollBar "ChatScrollBar"` 空体继承
//! `StandardScrollBarTemplate`（War3xLocal `StandardTemplates.fdf`）——继承树带来四个具名
//! 槽子件：`ControlBackdrop "StandardScrollBarBackdrop"`（BACKDROP 背板）＋
//! `ScrollBarIncButtonFrame "StandardScrollBarIncButton"`＋
//! `ScrollBarDecButtonFrame "StandardScrollBarDecButton"`（各 0.015×0.015）＋
//! `SliderThumbButtonFrame "StandardThumbButton"`（0.01×0.01）。本模块只做**定义树绑定**
//! 与滑块锚纯核：纹理名/尺寸全部从生效 FDF 节点读，零写死。
//!
//! ②证据锚：E-0325 增补五事实⑬（摘要 `evidence/summaries/e0325g-chatwrap-ev.txt`
//! 97/97 PASS、sha256 `bd94f5b6…0d783`）——四具名槽子件协议＋slot66 拇指重排
//! `FUN_6f0ab550`（垂直 `SetPoint(7 BOTTOM←滑条 7 BOTTOM, 0, pos)`）＋`vt[69]`
//! `FUN_6f0ab140` 位算；E-0315③（Thumb 公式与 0x40100064）；E-0053 事实⑥
//! （WITHCHILDREN 克隆）。
//!
//! ③机械转录：子件名→同名子定义（子树同名查找）→其 `ControlBackdrop` 背板纹理；
//! 滑块偏移直接委托 [`crate::glue::widgets::SliderState::thumb_offset`] 单源
//! （`t=(pos−lower)/(upper−lower)`、`(滑条长−滑块长)×t`），不另写第二式。
//!
//! ④未决（UNPROVEN，本窗不猜）：**增/减钮运行期定位站未取证**——FDF 只给尺寸、无
//! SetPoint；`CScrollBar` ctor `FUN_6f0ab630` 与 `slot66` 对两钮的布点站未在库，
//! [`ScrollBarParts::unplaced_buttons`] 显式返回两钮（绘制侧不得自造位置）；按钮点击
//! `0x40090064`/`0x40090067`、滚轮与自动重复站同归此缺口。

use crate::fdf::tree::{FrameTree, Node, NodeId};
use crate::fdf::Value;

use super::anchors::{
    ATTR_BACKDROP_BACKGROUND, ATTR_BACKDROP_EDGE_FILE, ATTR_CONTROL_BACKDROP,
    ATTR_SCROLLBAR_DEC_FRAME, ATTR_SCROLLBAR_INC_FRAME, ATTR_SLIDER_LAYOUT_VERTICAL,
    ATTR_SLIDER_THUMB_FRAME,
};
use super::ScrollBarState;

/// 子件角色（四具名槽）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollBarPartKind {
    /// `ControlBackdrop` 背板（宿主滚动条矩形）。
    Backdrop,
    /// `ScrollBarIncButtonFrame`（向上箭头按钮）。
    IncButton,
    /// `ScrollBarDecButtonFrame`（向下箭头按钮）。
    DecButton,
    /// `SliderThumbButtonFrame`（滑块）。
    Thumb,
}

/// 一件绑定产物（名字/尺寸/纹理源均自生效 FDF 节点读出）。
#[derive(Debug, Clone, PartialEq)]
pub struct ScrollBarPart {
    pub kind: ScrollBarPartKind,
    /// 定义树节点 id（绘制侧取 `BackdropFace` 用）。
    pub node: NodeId,
    /// 属性指向的子定义名（语料＝节点名）。
    pub name: String,
    /// `ControlBackdrop` 背板子帧的 `BackdropBackground`（按钮/滑块/背景贴图）。
    pub background: Option<String>,
    /// 背板 `BackdropEdgeFile`（仅背景背板语料带）。
    pub edge_file: Option<String>,
    /// 子帧 `Width`（UI 单位；背景背板无）。
    pub width: Option<f32>,
    /// 子帧 `Height`（UI 单位）。
    pub height: Option<f32>,
}

/// 滚动条四件绑定产物。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ScrollBarParts {
    /// 滚动条自身 `Width`（屏 11＝模板 0.0165）。
    pub width: Option<f32>,
    /// `SliderLayoutVertical` 在否（模板在；垂直轴门 `+0x1e4=1`）。
    pub vertical: bool,
    pub backdrop: Option<ScrollBarPart>,
    pub inc: Option<ScrollBarPart>,
    pub dec: Option<ScrollBarPart>,
    pub thumb: Option<ScrollBarPart>,
}

/// 定义树属性读串（`Str`/`Ident` 两形；同名取最后声明——与节点名字面一致）。
fn prop_str<'a>(node: &'a Node, name: &str) -> Option<&'a str> {
    node.properties
        .iter()
        .rev()
        .find(|p| p.name == name)
        .and_then(|p| p.values.first())
        .and_then(|v| match v {
            Value::Str(s) | Value::Ident(s) => Some(s.as_str()),
            _ => None,
        })
}

/// 帧类型串（`FRAME`/`SCROLLBAR`/`BUTTON`/`BACKDROP`…）。
fn frame_type(node: &Node) -> Option<&str> {
    match &node.kind {
        crate::fdf::tree::NodeKind::Frame { frame_type } => Some(frame_type.as_str()),
        _ => None,
    }
}

/// `node` 子树按名找节点（广度优先，序不影响同名唯一命中）。
fn descendant_named<'a>(tree: &'a FrameTree, node: &'a Node, name: &str) -> Option<&'a Node> {
    let mut queue: std::collections::VecDeque<NodeId> = node.children.iter().copied().collect();
    while let Some(id) = queue.pop_front() {
        let Some(n) = tree.node(id) else { continue };
        if n.name.as_deref() == Some(name) {
            return Some(n);
        }
        queue.extend(n.children.iter().copied());
    }
    None
}

/// 件的纹理源：自身为 `BACKDROP` 直读，否则按 `ControlBackdrop` 绑定名找背板子帧
/// （屏 11 按钮/滑块形）。返回 `(background, edge_file)`。
fn backdrop_source(tree: &FrameTree, node: &Node) -> (Option<String>, Option<String>) {
    let target = if frame_type(node) == Some("BACKDROP") {
        Some(node)
    } else {
        prop_str(node, ATTR_CONTROL_BACKDROP).and_then(|nm| descendant_named(tree, node, nm))
    };
    match target {
        Some(t) => (
            prop_str(t, ATTR_BACKDROP_BACKGROUND).map(str::to_owned),
            prop_str(t, ATTR_BACKDROP_EDGE_FILE).map(str::to_owned),
        ),
        None => (None, None),
    }
}

fn part_of(tree: &FrameTree, target: &Node, kind: ScrollBarPartKind) -> ScrollBarPart {
    let (background, edge_file) = backdrop_source(tree, target);
    ScrollBarPart {
        kind,
        node: target.id,
        name: target.name.clone().unwrap_or_default(),
        background,
        edge_file,
        width: target.layout.width.map(|v| v as f32),
        height: target.layout.height.map(|v| v as f32),
    }
}

impl ScrollBarParts {
    /// 生效 FDF 树上滚动条节点 → 四件绑定（`ControlBackdrop`／`ScrollBarIncButtonFrame`／
    /// `ScrollBarDecButtonFrame`／`SliderThumbButtonFrame` 属性→子树同名子定义）。
    pub fn bind(tree: &FrameTree, scrollbar: &Node) -> Self {
        // 属性名 → 子树同名子定义 → 件（角色即属性所指数；`part_of` 按传入角色落 `kind`）。
        let bound_part = |attr: &str, kind: ScrollBarPartKind| -> Option<ScrollBarPart> {
            let name = prop_str(scrollbar, attr)?;
            let target = descendant_named(tree, scrollbar, name)?;
            Some(part_of(tree, target, kind))
        };
        let backdrop = bound_part(ATTR_CONTROL_BACKDROP, ScrollBarPartKind::Backdrop);
        Self {
            width: scrollbar.layout.width.map(|v| v as f32),
            vertical: scrollbar
                .properties
                .iter()
                .any(|p| p.name == ATTR_SLIDER_LAYOUT_VERTICAL),
            backdrop,
            inc: bound_part(ATTR_SCROLLBAR_INC_FRAME, ScrollBarPartKind::IncButton),
            dec: bound_part(ATTR_SCROLLBAR_DEC_FRAME, ScrollBarPartKind::DecButton),
            thumb: bound_part(ATTR_SLIDER_THUMB_FRAME, ScrollBarPartKind::Thumb),
        }
    }

    /// 已绑定但**运行期位置未取证**的件（当前恒为增/减钮；绘制侧不得自造位置）。
    pub fn unplaced_buttons(&self) -> Vec<ScrollBarPartKind> {
        let mut out = Vec::new();
        if self.inc.is_some() {
            out.push(ScrollBarPartKind::IncButton);
        }
        if self.dec.is_some() {
            out.push(ScrollBarPartKind::DecButton);
        }
        out
    }
}

/// 垂直滑块偏移（`vt[69] FUN_6f0ab140`＋E-0315③ 公式单源委托；单位＝UI）。
/// `slider_len`＝滚动条高（施加高＝内高）、`thumb_len`＝滑块高（模板 0.01）。
pub fn thumb_offset_ui(scrollbar: &ScrollBarState, slider_len: f32, thumb_len: f32) -> f32 {
    let slider = crate::glue::widgets::SliderState {
        min: scrollbar.lower,
        max: scrollbar.upper,
        value: scrollbar.pos,
        ..Default::default()
    };
    slider.thumb_offset(slider_len, thumb_len)
}

/// 滑块已求值矩形 `{c0 下, c1 左, c2 上, c3 右}`（UI y-up）：垂直 `slot66`
/// `SetPoint(BOTTOM(7)←滑条 BOTTOM(7), 0, pos)`——底边中点对齐、`pos` 自滚动条底边
/// 向上；`offset` ＝ [`thumb_offset_ui`] 产物。
pub fn thumb_anchor_rect_ui(
    scroll_rect: [f32; 4],
    thumb_w: f32,
    thumb_h: f32,
    offset: f32,
) -> [f32; 4] {
    let cx = (scroll_rect[1] + scroll_rect[3]) * 0.5;
    let bottom = scroll_rect[0] + offset;
    [
        bottom,
        cx - thumb_w * 0.5,
        bottom + thumb_h,
        cx + thumb_w * 0.5,
    ]
}

/// `0x40100064` 是否为 `CTextArea` 重填行事件的类别键（`FUN_6f0b6000` 首判）。
/// `0x4009006b`（GameListDelete）不走本槽——ctor 第二注册原语是 `FUN_6f0bf290`。
pub fn event_triggers_refill(event_id: u32) -> bool {
    event_id == super::anchors::SCROLL_CHILD_EVENT
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glue::textarea::geometry::scroll_rect;
    use crate::glue::textarea::row_layout;

    fn screen11_rect() -> [f32; 4] {
        let c1 = 0.014_375_f32;
        let c2 = -0.453_125_f32;
        [c2 - 0.094_375, c1, c2, c1 + 0.461_875]
    }

    #[test]
    fn thumb_offsets_top_middle_bottom() {
        let sb = ScrollBarState {
            lower: 0.0,
            upper: 2.0,
            pos: 0.0,
            ..ScrollBarState::new()
        };
        let len = 0.094_375_f32;
        let thumb = 0.01_f32;
        let g = row_layout(screen11_rect(), 0.0165, 0.01, 0.0015, 0.0);
        let s = scroll_rect(screen11_rect(), 0.0, g.inner_height, 0.0165);
        assert_eq!(s[0].to_bits(), (-0.547_5_f32).to_bits());
        // 底/最新：pos 0 → 偏移 0。
        let r0 = thumb_anchor_rect_ui(s, thumb, thumb, thumb_offset_ui(&sb, len, thumb));
        assert!((r0[0] - (-0.547_5)).abs() < 1e-7);
        assert!((r0[2] - (-0.537_5)).abs() < 1e-7);
        // 顶/最旧：t=1 → (0.094375−0.01)=0.084375。
        let mut top = sb;
        top.pos = 2.0;
        let r2 = thumb_anchor_rect_ui(s, thumb, thumb, thumb_offset_ui(&top, len, thumb));
        assert!((r2[0] - (-0.463_125)).abs() < 1e-7);
        assert!((r2[2] - (-0.453_125)).abs() < 1e-7);
        // 底边中点对齐：滚动条中心 0.468，滑块 ±0.005。
        assert!((r2[1] - 0.463).abs() < 1e-7 && (r2[3] - 0.473).abs() < 1e-7);
    }

    #[test]
    fn event_classifier_only_scroll_value_event() {
        assert!(event_triggers_refill(0x4010_0064));
        assert!(!event_triggers_refill(
            crate::glue::textarea::anchors::SCROLL_GAMELIST_EVENT
        ));
        assert!(!event_triggers_refill(0x4009_007b));
    }
}
