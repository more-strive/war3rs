//! 屏 11 `GameChatroom` 局名行文本契约（`menuflow::lan::gamename`；E-0331 增补
//! GAMENAME-EV 消费面，2026-12-15 用户报障「大厅游戏名字排版不对」修复窗）。
//!
//! 原版 `CGameChatroom::slot55`（`FUN_6f2bcd60`；raw＝`evidence/raw/
//! out-20261116152158-ev-p0-pagebind-a-asm-o5cu.json` Ghidra `procedure_assembly`）
//! 尾步（`0x6f2bd145..0x6f2bd218`）：
//! - `GameNameLabel (+0x204)`：`FUN_6f0a99e0(label, buf, 0x80, 0)` 取运行期文本 →
//!   `FUN_6f17fb90(label 字体, 文本, len, 字高, &w)` 单行宽 `w_lbl` → `vt+0x18` 标签
//!   帧宽 `w_frame` ⇒ **`max_w = w_frame − w_lbl`**（`0x6f2bd1b6 fsub`）；
//! - `GameNameValue (+0x208)`：`FUN_6f2a2540(局名, 值字体, max_w, 值字高, buf, 0x20)`
//!   （`0x6f2bd1cf push 0x20`＝目标缓冲上限；statString 解码失败支 `0x6f2bd1d1 cmovz`
//!   空串）→ `0x6f2bd213 FUN_6f0aa130` `SetText`。
//!
//! FDF（War3xLocal `UI\FrameDef\Glue\GameChatroom.fdf`，sha256 `7e804da8…1a3fd`）：
//! 两帧同宽 `0.234375`；`GameNameLabel` `BOTTOM←MapInfoPaneContainer TOP (0.0, 0.008)`、
//! `Text "COLON_GAME_NAME"`；`GameNameValue` `TOPLEFT←GameNameLabel TOPLEFT (0.0, 0.0)`、
//! `FontJustificationH JUSTIFYRIGHT`。模板（`StandardTemplates.fdf`）：
//! `StandardLabelTextTemplate`（`MasterFont 0.013`、`JUSTIFYLEFT`、金 `0.99 0.827 0.0705`）
//! ／`StandardValueTextTemplate`（白 `1 1 1 1`），均 `JUSTIFYMIDDLE`、`FIXEDSIZE`、
//! 影 `0.001 -0.001`。
//!
//! 承载：值帧文本走 [`WidgetRenderOverlay::runtime_text`]（`SetText` 回写面——屏 9
//! `GameSpeedValue` 同款，`LanCreateExtras::apply_to_overlay_xy` 先例）：字体／色／
//! 对齐／阴影全取帧自身 FDF，出字由通用帧文本路径发射（运行期文本自适应高 ⇒ 与
//! 标签同行、贴行右缘）；本模块只算文本。旧直发站（左对齐、`0.011` 白字、取空文本帧
//! 矩形垂直居中 ⇒ 压到标签上一行）自 `runtime::refresh` 摘除。
//!
//! **机械差异（登记）**：
//! - 原版 slot55 入屏一次性求值；产品每刷新幕重算（幂等）；
//! - `advance`＝单码点真测宽（`TextSizeFn` 同源，无字对 kern）／无测量器＝屏 8 同款
//!   估测（ASCII `0.55×字高`、宽字符 `1.0×字高`）——`FUN_6f17fa90` 整数像素预算与
//!   真字体三元组接线点沿留（E-0334 C8/C12）；
//! - 局名字节链：原版创局名＝31 原始字节（模板 `Ordinal_501` cap−1 截断去 `)`＋`#578`
//!   原始字节截断出残尾，见 e0331.md 增补 GAMENAME-EV），适配环不计残尾；产品
//!   `String` 局名按码点边界回落（[`crate::glue::lansession::format_lan_game_name`]）
//!   ——zh-CN 默认局名原版显示「当地局域网内的游...」、产品显示全串，字节串承载沿留。

use crate::fdf::cframe::{FrameArena, FrameId};
use crate::fdf::layout::UiScale;
use crate::fdf::tree::{FrameTree, Node, TextValue};
use crate::glue::lansession::lmjoin_sel_e0331::fit_text_ellipsis;
use crate::render::frameui::{
    default_text_extent_ui, text_font_height_ui, RuntimeText, TextSizeFn, WidgetRenderOverlay,
};

use super::{find_rect_by_name, LanChatroomState};

/// 标签帧名（`0x6f983260`）。
pub const GAME_NAME_LABEL: &str = "GameNameLabel";
/// 值帧名（`0x6f983270`）。
pub const GAME_NAME_VALUE: &str = "GameNameValue";
/// `FUN_6f2a2540` 目标缓冲上限（`0x6f2bd1cf push 0x20`）。
pub const GAME_NAME_DST_CAP: usize = 0x20;

/// `vt+0x18` 标签帧宽（UI 域 x 单位）——走查布局矩形宽 `/ ui_scale.x`。
fn frame_width_ui(rect: [f32; 4], ui_scale: UiScale) -> f32 {
    (rect[2] - rect[0]) / ui_scale.x
}

/// 标签文本单行宽 `w_lbl`（`FUN_6f17fb90(label 字体, 文本, 字高)`；UI 域 x 单位）：
/// 有测量器＝真字形串宽；无＝内置估测×纵横比（屏 8 `fit_game_creator_text_xy` 同式）。
fn label_text_width_ui(label: &Node, ui_scale: UiScale, measurer: Option<&TextSizeFn<'_>>) -> f32 {
    let aspect = if ui_scale.x > 0.0 {
        ui_scale.y / ui_scale.x
    } else {
        1.0
    };
    match measurer {
        Some(m) => m(label)[0].unwrap_or(0.0),
        // 无测量器＝内置估测读**已解析**文本（`label.text.value`＝GlobalStrings 展开后的
        // 「游戏名字：」；`default_text_extent_ui(node, None)` 走 `node_str_prop("Text")`
        // 取的是原始键名 `COLON_GAME_NAME`，与 FDF 词面不同）。
        None => {
            let resolved = label.text.as_ref().map(|t| t.value.as_str());
            default_text_extent_ui(label, resolved)[0].unwrap_or(0.0) * aspect
        }
    }
}

/// 局名显示文本＝`FUN_6f2a2540(局名, max_w = 标签帧宽 − 标签文宽, cap 0x20)`
/// （[`fit_text_ellipsis`] 字节精确承载）。`game_name` 空 ⇒ 空（`cmovz` 空串支同果）。
pub fn game_name_display_text(
    game_name: &str,
    label_frame_w_ui: f32,
    label_text_w_ui: f32,
    ui_scale: UiScale,
    value_node: &Node,
    measurer: Option<&TextSizeFn<'_>>,
) -> String {
    if game_name.is_empty() {
        return String::new();
    }
    let font_h = text_font_height_ui(value_node);
    let aspect = if ui_scale.x > 0.0 {
        ui_scale.y / ui_scale.x
    } else {
        1.0
    };
    let advance: Box<dyn Fn(char) -> f32> = match measurer {
        // 值字体单码点真测宽（scratch 节点＝值帧节点换文本；`MapDescValue` 折行量宽同法）。
        Some(m) => {
            let base = value_node.clone();
            Box::new(move |ch: char| {
                let mut scratch = base.clone();
                scratch.text = Some(TextValue {
                    source: String::new(),
                    value: ch.to_string(),
                });
                m(&scratch)[0].unwrap_or(0.0)
            })
        }
        None => Box::new(move |ch: char| {
            let base = if ch.is_ascii() { font_h * 0.55 } else { font_h };
            base * aspect
        }),
    };
    fit_text_ellipsis(
        game_name,
        label_frame_w_ui - label_text_w_ui,
        GAME_NAME_DST_CAP,
        &*advance,
    )
}

/// 把局名行写进屏 11 叠层（slot55 尾步承载）：`GameNameValue` 运行期文本＝截断后的
/// 局名（恒写——`SetText` 无条件；空串＝无字形）。`rects`＝本幕走查布局表。
pub(in crate::menuflow) fn apply_game_name_runtime_text(
    arena: &FrameArena,
    tree: &FrameTree,
    rects: &[(FrameId, [f32; 4])],
    ui_scale: UiScale,
    game_name: &str,
    measurer: Option<&TextSizeFn<'_>>,
    ov: &mut WidgetRenderOverlay<'_>,
) {
    let (value_id, _) = match rects
        .iter()
        .find(|(fid, _)| arena.body(*fid).fdf_name.as_deref() == Some(GAME_NAME_VALUE))
    {
        Some(&pair) => pair,
        None => return,
    };
    let Some(label_rect) = find_rect_by_name(arena, rects, GAME_NAME_LABEL) else {
        return;
    };
    let node_of = |name: &str| {
        tree.nodes()
            .iter()
            .find(|n| n.name.as_deref() == Some(name))
    };
    let (Some(label), Some(value)) = (node_of(GAME_NAME_LABEL), node_of(GAME_NAME_VALUE)) else {
        return;
    };
    let text = game_name_display_text(
        game_name,
        frame_width_ui(label_rect, ui_scale),
        label_text_width_ui(label, ui_scale, measurer),
        ui_scale,
        value,
        measurer,
    );
    ov.runtime_text
        .insert(value_id, RuntimeText { text, valign: None });
}

impl LanChatroomState {
    /// 局名行叠层接线（[`apply_game_name_runtime_text`]；`rects`＝调用方本幕布局表）。
    pub(in crate::menuflow) fn apply_game_name_overlay(
        &self,
        arena: &FrameArena,
        tree: &FrameTree,
        rects: &[(FrameId, [f32; 4])],
        ui_scale: UiScale,
        ov: &mut WidgetRenderOverlay<'_>,
    ) {
        let measurer = ov.text_measurer;
        apply_game_name_runtime_text(arena, tree, rects, ui_scale, &self.game_name, measurer, ov);
    }
}
