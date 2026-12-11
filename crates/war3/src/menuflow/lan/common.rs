//! 局域网四屏·ChatKeyOutcome/ChatFaceHandles 与矩形查找/子屏测宽/编辑框光标出字辅助
//! （`menuflow::lan::common`；2026-12-11 自 `lan.rs` 外移；对外路径经根再导出零变更）。

use super::*;

/// 屏 11 聊天框键处理结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatKeyOutcome {
    Ignored,
    Consumed,
    Submitted,
}

/// 屏 11 聊天 face 句柄表：`FUN_6f099ac0(name, h, flags)`→`FUN_6f17f870` 惰性名键注册表的
/// `(face, 请求字号)` 键形（命中返原柄、miss 建新柄；键的 `%d`／`%f` 实参映射未取证
/// 〔E-0096 未决②〕，按请求字号承载）。
#[derive(Debug, Default)]
pub(super) struct ChatFaceHandles {
    entries: Vec<(String, f32, FontHandle)>,
    next_handle: u32,
}

impl ChatFaceHandles {
    pub(super) fn resolve(&mut self, face: &str, request_height: f32) -> FontHandle {
        if let Some((_, _, handle)) = self
            .entries
            .iter()
            .find(|(name, height, _)| name == face && *height == request_height)
        {
            return *handle;
        }
        self.next_handle += 1;
        let handle = FontHandle::new(self.next_handle);
        self.entries.push((face.to_owned(), request_height, handle));
        handle
    }
}

/// 在当前屏布局表按帧名找像素矩形。
pub(in crate::menuflow) fn find_rect_by_name(
    arena: &FrameArena,
    rects: &[(FrameId, [f32; 4])],
    name: &str,
) -> Option<[f32; 4]> {
    rects
        .iter()
        .find_map(|&(fid, r)| (arena.body(fid).fdf_name.as_deref() == Some(name)).then_some(r))
}

/// 屏 8/9/11 各自 `LanSubScreens` 持有的文本真测回调句柄（刷新期无状态上下文的叠层
/// 构造面——`runtime::refresh` 的 LAN 动态文字发射与子屏合成；第 106 轮 ②）。
pub(in crate::menuflow) fn lan_subscreen_measurer(
    screen: u8,
    lan_join: Option<&LanJoinState>,
    lan_create_extras: Option<&LanCreateExtras>,
    lan_chatroom: Option<&LanChatroomState>,
) -> Option<super::super::text_measurer::TextMeasurerHandle> {
    let subs = match screen {
        8 => lan_join.map(|s| &s.subscreens),
        9 => lan_create_extras.map(|s| &s.subscreens),
        11 => lan_chatroom.map(|s| &s.subscreens),
        _ => None,
    }?;
    subs.text_measurer
}

pub(super) fn point_in_rect(r: [f32; 4], x: f32, y: f32) -> bool {
    x >= r[0] && x <= r[2] && y >= r[1] && y <= r[3]
}

/// `CEditBox` 光标帧出字描述（`+0x258`＝`'|'` 字形帧；E-0315 C5 光标面收口）：
/// 光标帧隐藏（未聚焦／闪烁隐相）→ `None`；容器＝编辑框矩形按 `UpdateTextInset` 内缩；
/// 字体＝主文字帧同链（由调用方按屏根分支 2／`EditTextHeight` 分支 1／屏 11 `FUN_6f2bcd60`
/// `ChatroomChatEditBox=0.015` 求解传入，MENU-EV9 §A/§B）；色＝FDF `EditCursorColor`（缺省 ctor 白）。
/// `r`＝编辑框自身像素矩形，`frame_name`＝其帧名（取 FDF 节点读光标色）。
#[allow(dead_code)]
pub(in crate::menuflow) fn editbox_caret_overlay(
    eb: &EditBoxState,
    frame_name: &str,
    tree: &FrameTree,
    r: [f32; 4],
    ui_scale: f32,
    font_height_ui: f32,
) -> Option<EditBoxCaretOverlay> {
    editbox_caret_overlay_xy(
        eb,
        frame_name,
        tree,
        r,
        UiScale::uniform(ui_scale),
        font_height_ui,
    )
}

pub(in crate::menuflow) fn editbox_caret_overlay_xy(
    eb: &EditBoxState,
    frame_name: &str,
    tree: &FrameTree,
    r: [f32; 4],
    ui_scale: UiScale,
    font_height_ui: f32,
) -> Option<EditBoxCaretOverlay> {
    let node = tree
        .nodes()
        .iter()
        .find(|n| n.name.as_deref() == Some(frame_name));
    EditBoxCaretOverlay::new(
        eb.caret_visible,
        eb.text[..eb.cursor.min(eb.text.len())].to_string(),
        eb.container_rect_px_xy(r, ui_scale),
        font_height_ui,
        editbox_cursor_color(node),
    )
}

/// `CEditBox` 主文字帧 `+0x254` 出字描述（C10 滚动承载携出面；2026-12-06 M-TEXT-3；
/// 字号自 2026-12-08 MENU-FONT-W 按 MENU-EV9 §A/§B 传入：屏 8 `StandardFrameTemplate`
/// 分支 2 量化高、屏 11 `FontHeights\ChatroomChatEditBox=0.015` 分支 2 量化高）。
/// 色＝ctor 缺省白；容器＝`UpdateTextInset` 内缩矩形（同 [`editbox_caret_overlay`]）。
/// 滚动载体＝ctor 缺省种子（持久槽缺口登记——editbox.rs 模块注记）。消费面＝走查光标站
/// 滚动位移解析（`WidgetRenderOverlay::editbox_scroll`）与 runtime 局域网直发站主文字。
#[allow(dead_code)]
pub(in crate::menuflow) fn editbox_text_overlay_scroll(
    eb: &EditBoxState,
    r: [f32; 4],
    ui_scale: f32,
    font_height_ui: f32,
) -> EditBoxTextOverlay {
    editbox_text_overlay_scroll_xy(eb, r, UiScale::uniform(ui_scale), font_height_ui)
}

pub(in crate::menuflow) fn editbox_text_overlay_scroll_xy(
    eb: &EditBoxState,
    r: [f32; 4],
    ui_scale: UiScale,
    font_height_ui: f32,
) -> EditBoxTextOverlay {
    EditBoxTextOverlay {
        text: eb.text.clone(),
        container_px: eb.container_rect_px_xy(r, ui_scale),
        font_height_ui,
        color: [1.0; 4],
        scroll: Some(
            crate::render::frameui::editbox_scroll_e0334b::EditBoxScrollCarrier::from_editbox(
                eb.text.len(),
                eb.cursor,
            ),
        ),
    }
}
