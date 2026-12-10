//! 屏 11 `ChatScrollBar` 子件协议、滑块锚与增/减钮定位/事件/自动重复（E-0325 增补五
//! 事实⑬ 消费〔MENU-CHAT-SCROLLBAR-W，2026-12-10〕＋增补六事实⑯–㉑ 消费
//! 〔MENU-SCROLLBTN-W，2026-12-10，R167〕；证据契约见 [`super`] 档头）。
//!
//! ①定位：屏 11 `ChatTextArea` 的 `TextAreaScrollBar "ChatScrollBar"` 空体继承
//! `StandardScrollBarTemplate`（War3xLocal `StandardTemplates.fdf`）——继承树带来四个具名
//! 槽子件：`ControlBackdrop "StandardScrollBarBackdrop"`（BACKDROP 背板）＋
//! `ScrollBarIncButtonFrame "StandardScrollBarIncButton"`＋
//! `ScrollBarDecButtonFrame "StandardScrollBarDecButton"`（各 0.015×0.015）＋
//! `SliderThumbButtonFrame "StandardThumbButton"`（0.01×0.01）。两枚增/减钮为
//! `CScrollBar` ctor `FUN_6f0ab630` 内建（非 FDF 独立帧）：钮 A/inc 落 `[+0x1fc]`
//! （token 0x40110064）、钮 B/dec 落 `[+0x200]`（token 0x40110065）；纹理/尺寸自生效
//! FDF 节点读，零写死。
//!
//! ②证据锚：增补五事实⑬（摘要 `evidence/summaries/e0325g-chatwrap-ev.txt` 97/97
//! PASS、sha256 `bd94f5b6…0d783`）——四具名槽子件协议＋slot66 拇指重排 `FUN_6f0ab550`
//! ＋`vt[69]` `FUN_6f0ab140` 位算；E-0315③（Thumb 公式与 0x40100064）；E-0053 事实⑥
//! （WITHCHILDREN 克隆）；**增补六**（摘要 `evidence/summaries/e0325h-scrollbar-ev.txt`
//! 219/219 PASS、sha256 `6bff7380…c111`）——事实⑯ 定位站 `FUN_6f0abbc0`（轴门
//! `cmp [+0x1e4],0`：垂直 inc `SetPoint(1 TOP←1 TOP,0,0,1)`／dec `SetPoint(7 BOTTOM←
//! 7 BOTTOM,0,0,1)`；水平 inc `5 RIGHT`／dec `3 LEFT`；偏移恒 (0,0)；重跑三态＝ctor/
//! apply[13]/轴 setter；slot66 只动拇指〔A10〕）＋事实⑰⑱ token 语义与自动重复＋
//! 事实⑲⑳ 滚轮/键盘臂＋事实㉑ step_size 三站；**增补七**（MENU-EV13，摘要
//! `evidence/summaries/e0325i-kbdraw-ev.txt` 140/140 PASS、sha256 `fbbbb4fb…65382`）——
//! 事实㉔ 子件绘制序逐证（D1–D7：槽9 基体体序＋挂链空表标记别名＋创建序＝拇指→inc→dec）
//! ＋事实㉒㉓ 键盘臂到达链/焦点域路径（屏 11 静态不可达定谳）＋事实㉕ 沿留扫尾。
//!
//! ③机械转录：子件名→同名子定义（子树同名查找）→其 `ControlBackdrop` 背板纹理；
//! 滑块偏移直接委托 [`crate::glue::widgets::SliderState::thumb_offset`] 单源
//! （`t=(pos−lower)/(upper−lower)`、`(滑条长−滑块长)×t`）；两钮定位＝锚点中心对齐纯核
//! [`button_anchor_rect_ui`]（轴入参＝运行期 `ScrollBarState::axis`）；slot3 token
//! 分派/武装/撤武装/重复体算术核见 [`super::ScrollBarState`] 与
//! [`super::TextAreaState::scrollbar_slot3`]。
//!
//! ④沿留（UNPROVEN/移交，本窗不猜）：①~~滚动条内子件绘制序原版未逐证~~ **已由增补七
//! 事实㉔闭合**（MENU-EV13，R170：槽9 基体 `FUN_6f099210` 四类共享无覆写——自渲染族
//! 槽11/12/13〔站 0x6f099446/44d/454〕先于子链环〔环头 0x6f09946d〕；挂链
//! `FUN_6f098390` 空表标记别名 `[M+4]≡[parent+0x1c]` ⇒ 渲染环自 `[+0x1c]` 最旧端起
//! ＝绘制序＝创建序〔三子件 ctor 实参全 (owner,0,0)、创建序拇指→inc→dec，D4/D5＋
//! 探针机械模拟 D6〕＝**背板→拇指→inc→dec**；R165「后建先画」头插序推定作废——
//! 发射序已按本序落码〔MENU-ORDER-W，2026-12-10，R172〕）；②runtime 实时输入接线
//! **已落码**（MENU-INPUT-W，2026-12-10，R169：屏 11 鼠标相位→slot3 token＝
//! `menuflow/lan.rs` 相位臂＋释放撤武装；滚轮 `menuflow/mouse.rs` `feed_wheel` 屏 11 臂
//! ——泵侧 case12 `FUN_6f05a0e0` 面在库〔E-0244①/E-0273 未决④/E-0277 滚动泵链全序〕，
//! sink 注册域沿留＝命中矩形工程承载；按住重复泵＝`menuflow/runtime.rs`
//! `pump_chat_scrollbar_repeat`〔slot11 `FUN_6f0abb20` 站〕。键盘臂到达链**已由增补七
//! 事实㉒㉓定谳＝屏 11 静态不可达**：焦点写站唯一 `FUN_6f09cca0`＋ChatTextArea 域B
//! bit7 置位〔slot55 站窗 0x6f2bcea5-b0 焦点改派旗〕⇒ 焦点舞步对文本区恒走改派路
//! 不自取；ChatTextArea 无 TabFocus FDF 属性〔增补一语料：仅 ChatEditBox 有
//! `TabFocusDefault; TabFocusNext`〕⇒ Tab 链不含文本区；模态哈希/键盘捕获无静态绑定
//! 站〔运行期域沿留〕⇒ 方向键/HOME/END/PgUp/PgDn 恒达 ChatEditBox（槽21 覆写
//! `0x6f0af7b0` 键码−2 跳表）——**不接线**（不拆不接），转录面
//! [`super::TextAreaState::keyboard_scroll`] 保留＝he/BN 域 textarea 或未来证据推翻时
//! 按本链接线）；③`FUN_6f0abbc0` 直调方 `0x6f0acec7`/`0x6f0b4484` 函数身份已由增补七
//! 事实㉕闭合（`FUN_6f0acdf0`/`FUN_6f0b4350` 内嵌滚动条装配体变体，caller 各恰一站；
//! 宿主类名沿留）；④`FUN_6f0b64b0` 屏带 4 站屏侧归属已由增补七事实㉕闭（`FUN_6f2b9990`
//! LAN 带／`FUN_6f2e8470` 帧树重建／`FUN_6f3940e0` 对局带大体；逐屏语义沿留）。R165
//! `ScrollBarParts::unplaced_buttons()` 缺位面经事实⑯定谳**退役**。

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

    /// 已绑定且**运行期位置已定谳**的增/减钮（增补六事实⑯：ctor 内建＋定位站
    /// `FUN_6f0abbc0` 轴门分支；R165 `unplaced_buttons` 缺位面就此退役——本访问器
    /// 只列两钮绑定在场性，矩形由 [`button_anchor_rect_ui`] 承载）。
    pub fn placed_buttons(&self) -> Vec<ScrollBarPartKind> {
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

/// CScrollBar slot3 `FUN_6f0aba60` 分派产物（增补六事实⑱；转录面
/// [`super::TextAreaState::scrollbar_slot3`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollBarSlot3Outcome {
    /// `0x40110064`：`SetPosition(pos+step, notify=1)`＋武装（G3/G8–G10/G12）。
    StepInc,
    /// `0x40110065`：`SetPosition(−step, 1)`＋武装（G1/G11/G13）。
    StepDec,
    /// 事件号 0：自身 `vt+0x4c` 转发（槽19 基座 `FUN_6f0beea0`→`FUN_6f0be530`
    /// 0x4009006b，含 `+0x2c` 域；G4/G5/E18/E22——投递归 runtime 通道，模型零副作用）。
    WheelForward,
    /// `0x40110066`：`FUN_6f0ab860` 撤武装（G14/G28/G29）。
    ReleaseNotify,
    /// default：尾跳 `FUN_6f0ab260` 拇指拖拽（G7；E-0315③ 既档）。
    ThumbDrag,
}

/// 增/减钮定位纯核（增补六事实⑯ C-SB2-2／V1/V2）：定位站 `FUN_6f0abbc0` 轴门分支的
/// 矩形承载。`scroll`＝滚动条已求值矩形 `{c0,c1,c2,c3}`（UI y-up）、`vertical`＝轴门
/// `[+0x1e4]≠0`、`slot`＝钮角色（仅 Inc/Dec）、`(w,h)`＝钮尺寸（自 FDF 件节点读）。
/// 点锚＝点中心对齐（拇指 BOTTOM 锚同制）：垂直 inc `TOP←TOP(1)`＝顶带、dec
/// `BOTTOM←BOTTOM(7)`＝底带；水平 inc `RIGHT←RIGHT(5)`＝右带、dec `LEFT←LEFT(3)`＝
/// 左带；偏移恒 (0,0)。返回 `None`＝非钮角色。
pub fn button_anchor_rect_ui(
    scroll: [f32; 4],
    vertical: bool,
    slot: ScrollBarPartKind,
    w: f32,
    h: f32,
) -> Option<[f32; 4]> {
    let cx = (scroll[1] + scroll[3]) * 0.5;
    let cy = (scroll[0] + scroll[2]) * 0.5;
    match (slot, vertical) {
        (ScrollBarPartKind::IncButton, true) => {
            Some([scroll[2] - h, cx - w * 0.5, scroll[2], cx + w * 0.5])
        }
        (ScrollBarPartKind::DecButton, true) => {
            Some([scroll[0], cx - w * 0.5, scroll[0] + h, cx + w * 0.5])
        }
        (ScrollBarPartKind::IncButton, false) => {
            Some([cy - h * 0.5, scroll[3] - w, cy + h * 0.5, scroll[3]])
        }
        (ScrollBarPartKind::DecButton, false) => {
            Some([cy - h * 0.5, scroll[1], cy + h * 0.5, scroll[1] + w])
        }
        _ => None,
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
    use crate::glue::textarea::{
        SB_ANCHOR_BOTTOM, SB_ANCHOR_LEFT, SB_ANCHOR_RIGHT, SB_ANCHOR_TOP, THUMB_ANCHOR_BOTTOM,
        THUMB_ANCHOR_LEFT,
    };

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

    #[test]
    fn button_placement_v1_vertical_v2_horizontal() {
        // V1 垂直：inc=顶带（TOP←TOP）、dec=底带（BOTTOM←BOTTOM），偏移恒 (0,0)、
        // 点锚中心对齐；屏 11 宿主矩形＋钮 0.015×0.015。
        let s = [-0.547_5_f32, 0.459_75, -0.453_125, 0.476_25];
        let (w, h) = (0.015_f32, 0.015_f32);
        let inc = button_anchor_rect_ui(s, true, ScrollBarPartKind::IncButton, w, h).unwrap();
        assert!(
            (inc[0] - (-0.453_125 - 0.015)).abs() < 1e-9
                && (inc[2] - (-0.453_125)).abs() < 1e-9
                && (inc[1] - 0.4605).abs() < 1e-9
                && (inc[3] - 0.4755).abs() < 1e-9,
            "垂直 inc 顶带 {inc:?}"
        );
        let dec = button_anchor_rect_ui(s, true, ScrollBarPartKind::DecButton, w, h).unwrap();
        assert!(
            (dec[0] - (-0.5475)).abs() < 1e-9
                && (dec[2] - (-0.5475 + 0.015)).abs() < 1e-9
                && (dec[1] - 0.4605).abs() < 1e-9
                && (dec[3] - 0.4755).abs() < 1e-9,
            "垂直 dec 底带 {dec:?}"
        );
        // V2 水平：inc=右带（RIGHT←RIGHT）、dec=左带（LEFT←LEFT）。
        let hinc = button_anchor_rect_ui(s, false, ScrollBarPartKind::IncButton, w, h).unwrap();
        assert!(
            (hinc[3] - 0.476_25).abs() < 1e-9
                && (hinc[1] - (0.476_25 - 0.015)).abs() < 1e-9
                && (hinc[0] - (-0.5475 + (0.094375 - 0.015) / 2.0)).abs() < 1e-6,
            "水平 inc 右带 {hinc:?}"
        );
        let hdec = button_anchor_rect_ui(s, false, ScrollBarPartKind::DecButton, w, h).unwrap();
        assert!(
            (hdec[1] - 0.459_75).abs() < 1e-9 && (hdec[3] - (0.459_75 + 0.015)).abs() < 1e-9,
            "水平 dec 左带 {hdec:?}"
        );
        // 非钮角色＝None；锚点 id 常量互证。
        assert_eq!(
            button_anchor_rect_ui(s, true, ScrollBarPartKind::Thumb, w, h),
            None
        );
        assert_eq!(SB_ANCHOR_TOP, THUMB_ANCHOR_BOTTOM - 6);
        assert_eq!(SB_ANCHOR_BOTTOM, 7);
        assert_eq!(SB_ANCHOR_LEFT, THUMB_ANCHOR_LEFT);
        assert_eq!(SB_ANCHOR_RIGHT, 5);
    }
}
