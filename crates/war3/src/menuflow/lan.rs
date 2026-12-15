//! 局域网四屏界面与交互运行态（`menuflow::lan`，E-0323 C1–C5，2026-12-02）。
//!
//! 职责边界：
//! - **屏 8 `LocalMultiplayerJoin`（[`LanJoinState`]）**：`PlayerNameEditBox`（max 15 字节、偏好 `0x41` 读/写、
//!   聚焦键盘输入与光标渲染）、`GameListContainer` 本地局列表展示/选中、空名与空选局校验键；
//! - **屏 9 `LocalMultiplayerCreate`（[`LanCreateExtras`]）**：`GameSpeedSlider`（0..=2 鼠标点选/拖拽→
//!   `SLOW`/`NORMAL`/`FAST` 实时写 `GameSpeedValue`）与 7 对 `AdvancedOptionsPane` 复选框交互；
//! - **屏 11 `GameChatroom`（[`LanChatroomState`]）**：局名（`"GAMENAME"` 展开）、地图信息与小地图、
//!   房主本地玩家 `TeamSetup` 9B 槽带、`ChatTextArea`＋`ChatEditBox`（max 254 字节、回车 `case 5`
//!   `|CFFFED312%s:|R %s` 回显并清空输入）、`DAT_6fb69028` 退房返回屏号（8 或 10，退房重置 `0x11`）。

use std::collections::BTreeMap;

pub mod advopt_display;
// E-0325 增补三消费刀（2026-12-09 MENU-CHAT-HIST-W）：屏 11 `ChatTextArea` 行框发射。
pub mod chat_area;
// E-0341 消费刀（2026-12-12 COUNTDOWN-W，台账 R204）：屏 11 对局开始倒计时承载
// （case6 武装＋case2 tick 链 `FUN_6f2dd3d0` 转录面；TIMER_COUNTDOWN/ChatroomTimerTick 语料锚）。
pub mod countdown;
// E-0331 增补 GAMENAME-EV 消费刀（2026-12-15 用户报障「大厅游戏名字排版不对」）：屏 11
// 局名行（`GameNameLabel`/`GameNameValue`）文本契约——slot55 尾步截断写承载。
pub mod gamename;
pub mod lmjoin_summary;
pub mod mapinfo_pane;
pub mod subscreen;
pub mod teamsetup_ui;
pub use subscreen::LanSubScreens;

use crate::fdf::cframe::{FrameArena, FrameId};
use crate::fdf::layout::{LayoutRect, UiScale};
use crate::fdf::tree::FrameTree;
use crate::font::chain::FontHandle;
use crate::font::misc_ui::{
    resolve_chat_font_6f2a1f40, MiscUiConfig, SCREEN11_CHAT_EDITBOX_HEIGHT_UI,
};
use crate::font::screen_root_chain::screen_root_quantized_height_ui;
use crate::font::WAR3SKINS_DFST_PATH;
use crate::glue::lansession::{
    format_chat_line, format_lan_game_name, game_speed_key, sanitize_chat_message,
    CHAT_EDIT_MAX_CHARS, LAN_PLAYER_NAME_MAX_CHARS, LAN_PLAYER_NAME_PREF_ID,
};
use crate::glue::mapinfo::{
    argb_to_rgba_f32, hit_test_row, MapInfoDisplay, MapInfoPaneState, COLOR_ROW_TEXT_FOCUSED_SEL,
    COLOR_ROW_TEXT_NORMAL, COLOR_SEL_HIGHLIGHT_BG,
};
use crate::glue::maplist::{listbox_layout, LIST_BOX_INSET_UI, ROW_HEIGHT_UI};
use crate::glue::scroll::ListScrollState;
use crate::glue::teamsetup::{
    format_team_label, handicap_of_option, race_code_of_option, AdvancedOptionsState, SlotRecord9B,
    ADV_OPT_PAIRS,
};
use crate::glue::textarea::{
    ScrollBarPartKind, ScrollBarSubDef, TextAreaDef, TextAreaState, ATTR_INSET, ATTR_LINE_GAP,
    ATTR_LINE_HEIGHT, ATTR_MAX_LINES, ATTR_SCROLL_BAR, BTN_TOKEN_DEC, BTN_TOKEN_INC,
    BTN_TOKEN_RELEASE,
};
use crate::glue::widgets::{EditBoxState, SliderLayout, SliderState};
use crate::prefs::RuntimePreferences;
use crate::render::frameui::{
    editbox_cursor_color, layout_px_rects_with_widgets_xy, node_f32_prop, node_frame_type,
    node_str_prop, resolve_editbox_font_height_in_tree, slider_thumb_frame_name,
    EditBoxCaretOverlay, EditBoxTextOverlay, MapListRowOverlay, RuntimeText, WidgetRenderOverlay,
};

use super::maplist::SkirmishMapListState;

// ── 子模块注记：局域网四屏状态按会话角色分文件承载（2026-12-11 第三轮拆分班补刀）——
// join（LanGameEntry/LanJoinState）、create（LanCreateExtras＋速度键表/滑条辅助）、
// chatroom（LanChatroomState）、common（ChatKeyOutcome/ChatFaceHandles 与矩形/测宽/编辑框光标辅助）；
// 帧节点查找小工具留根（三域共用）；对外路径经再导出零变更 ──
mod chatroom;
mod common;
mod create;
mod join;

pub use chatroom::*;
pub use common::*;
pub(in crate::menuflow) use common::{
    editbox_caret_overlay_xy, editbox_text_overlay_scroll_xy, find_rect_by_name,
    lan_subscreen_measurer,
};
pub use create::*;
pub use join::*;
/// 帧树按名取节点（`FrameTree::nodes` 线性查）。
fn node_of_frame<'a>(
    tree: &'a FrameTree,
    name: Option<&str>,
) -> Option<&'a crate::fdf::tree::Node> {
    let name = name?;
    tree.nodes()
        .iter()
        .find(|n| n.name.as_deref() == Some(name))
}

/// 定义树内 `node` 子树按名找节点（绑定趟 `FUN_6f08cff0` 的 `+0x44` 子链同名匹配形；
/// 增补四事实⑥）。
fn find_child_node_named<'a>(
    tree: &'a FrameTree,
    node: &'a crate::fdf::tree::Node,
    name: &str,
) -> Option<&'a crate::fdf::tree::Node> {
    let mut stack: Vec<_> = node.children.iter().copied().collect();
    while let Some(id) = stack.pop() {
        let Some(n) = tree.node(id) else {
            continue;
        };
        if n.name.as_deref() == Some(name) {
            return Some(n);
        }
        stack.extend(n.children.iter().copied());
    }
    None
}

/// `FUN_6f2e6440` 键表下标：截断滑条值 → `0/1/2`，其余 → `3`（`UNKNOWN`）。
fn speed_key_index(value: f32) -> usize {
    match value.trunc() as i32 {
        0 => 0,
        1 => 1,
        2 => 2,
        _ => 3,
    }
}

#[cfg(test)]
mod tests;
