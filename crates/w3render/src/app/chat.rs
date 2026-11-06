//! 聊天输入框（真人聊天链的窗口面）：事件驱动打字 + 输入行渲染。
//!
//! 键盘事件（`KeyboardInput`，0.19 起自带 `text` 字段）归约成
//! [`ChatKey`] 喂 crate 级 [`crate::chat::ChatBuf`]（纯状态机，默认特性
//! 可测）；发送走 [`super::input::submit`] 唯一路径（与右键/热键同一条）。
//! 渲染是 shop/scoreboard 同款：setup 一次 spawn + 每帧按 Viewer 翻显隐。
//!
//! # 链序约定
//!
//! `chat_input` 排在 `handle_input` **之前**：同帧内先吃掉 Enter/Esc
//! （开/关/发送），`handle_input` 顶部的 typing 门才看得到最新状态；
//! 反过来则"打开聊天的那一帧"会被 Esc 退场/热键布防抢先。聊天开着时
//! `handle_input` 的键盘段全跳过，但**鼠标段照旧**——原版语义就是
//! 打字时仍可以点选/发令。

use bevy::input::keyboard::KeyboardInput;
use bevy::input::ButtonState;
use bevy::prelude::*;

use w3proto::Order;

use crate::chat::{ChatAction, ChatBuf, ChatKey};

use super::hud::BAR_HEIGHT;
use super::input::submit;
use super::Viewer;

/// 机械映射（纯函数，好测）：Enter/Esc/退格成键；带文本的键取首字符
/// （Windows 死键组合可能一击两字符——`ChatBuf` 的 ASCII 滤兜底，这里
/// 取首字符足够 v1）；无文本的功能键（方向/修饰/F 族）返回 `None`
fn chat_key(code: KeyCode, text: Option<&str>) -> Option<ChatKey> {
    match code {
        KeyCode::Enter | KeyCode::NumpadEnter => Some(ChatKey::Enter),
        KeyCode::Escape => Some(ChatKey::Escape),
        KeyCode::Backspace => Some(ChatKey::Backspace),
        _ => text.and_then(|t| t.chars().next()).map(ChatKey::Char),
    }
}

/// 打字系统（Update 链首，`handle_input` 之前）。
///
/// 关态：Enter 开输入行，其余键不归聊天（游戏热键照旧）。
/// 开态：逐事件喂 [`ChatBuf`]，发送/关闭即改 `Viewer.chat`。
pub(super) fn chat_input(mut viewer: NonSendMut<Viewer>, mut events: MessageReader<KeyboardInput>) {
    for ev in events.read() {
        if ev.state == ButtonState::Released {
            continue;
        }
        // 关态：Enter 开输入行（长按重发不算——否则刚打开就触发下一态）
        if viewer.chat.is_none() {
            if ev.key_code == KeyCode::Enter && !ev.repeat {
                viewer.chat = Some(ChatBuf::new());
            }
            continue;
        }
        // Enter 长按重发不当第二次发送：刚打开就"发空"是经典事故
        let key = if ev.repeat && matches!(ev.key_code, KeyCode::Enter | KeyCode::NumpadEnter) {
            None
        } else {
            chat_key(ev.key_code, ev.text.as_deref())
        };
        let Some(key) = key else { continue };
        // feed 的可变借用在本句结束；改 chat / 发令在其后（两段式，避开
        // match 借用与字段再借用的 NLL 纠缠）
        let action = viewer.chat.as_mut().map(|b| b.feed(key));
        match action {
            Some(ChatAction::None) | None => {}
            Some(ChatAction::Close) => viewer.chat = None,
            Some(ChatAction::Send(text)) => {
                viewer.chat = None;
                let Viewer {
                    renderer,
                    scene,
                    orders,
                    note,
                    orders_sent,
                    ..
                } = &mut *viewer;
                submit(
                    renderer,
                    scene.as_ref(),
                    orders,
                    note,
                    orders_sent,
                    Order::chat(&text),
                );
            }
        }
    }
}

// —— 输入行渲染（shop/scoreboard 同款：spawn 一次 + 每帧 refresh）———

#[derive(Component)]
pub(crate) struct ChatLine;

/// 生成输入行（setup 一次；初始隐藏）。贴在命令栏正上方——原版位置；
/// 与小地图同用 `BAR_HEIGHT` 锚
pub(crate) fn spawn_chat_line(commands: &mut Commands) {
    commands.spawn((
        ChatLine,
        Text::new("Say: "),
        TextFont {
            font_size: FontSize::Px(15.0),
            ..default()
        },
        TextColor(Color::srgb(0.95, 0.95, 0.82)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(10.0),
            bottom: Val::Px(BAR_HEIGHT + 8.0),
            display: Display::None,
            ..default()
        },
    ));
}

/// 每帧：开 → 显示并覆写行文本；关 → 隐藏
pub(super) fn refresh_chat(
    viewer: NonSend<Viewer>,
    mut q: Query<(&mut Node, &mut Text), With<ChatLine>>,
) {
    let Ok((mut node, mut text)) = q.single_mut() else {
        return;
    };
    match viewer.chat.as_ref() {
        Some(buf) => {
            node.display = Display::Flex;
            text.0 = buf.line();
        }
        None => node.display = Display::None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chat_key_maps_specials_and_text() {
        assert_eq!(chat_key(KeyCode::Enter, None), Some(ChatKey::Enter));
        assert_eq!(chat_key(KeyCode::NumpadEnter, None), Some(ChatKey::Enter));
        assert_eq!(chat_key(KeyCode::Escape, None), Some(ChatKey::Escape));
        assert_eq!(chat_key(KeyCode::Backspace, None), Some(ChatKey::Backspace));
        assert_eq!(
            chat_key(KeyCode::Minus, Some("-")),
            Some(ChatKey::Char('-'))
        );
        assert_eq!(chat_key(KeyCode::KeyQ, Some("q")), Some(ChatKey::Char('q')));
    }

    #[test]
    fn chat_key_ignores_keys_without_text() {
        // 方向/修饰等功能键没有 text：开态下敲它们不应打进缓冲
        assert_eq!(chat_key(KeyCode::ArrowLeft, None), None);
        assert_eq!(chat_key(KeyCode::ShiftLeft, None), None);
    }

    #[test]
    fn chat_key_takes_first_char_of_dead_key_pair() {
        // Windows 死键组合可能一击两字符：取首字符（ASCII 滤在 ChatBuf 侧）
        assert_eq!(
            chat_key(KeyCode::KeyA, Some("a^")),
            Some(ChatKey::Char('a'))
        );
    }
}
