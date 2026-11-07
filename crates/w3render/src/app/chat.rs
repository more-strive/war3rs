//! 聊天输入框（真人聊天链的窗口面）：事件驱动打字 + 输入行渲染，
//! 以及下行广播的聊天日志显示（214 刀的下行半边）。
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

use std::collections::VecDeque;

use w3proto::Order;

use crate::chat::{ChatAction, ChatBuf, ChatKey};

use super::hud::BAR_HEIGHT;
use super::input::submit;
use super::minimap::{MM_MARGIN, MM_W};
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

// —— 聊天日志（下行广播的显示面）——
//
// `ClientView.chats` 的最近几行常驻显示在输入行上方：最新的在最下，
// 旧行往上推（原版堆叠方向）。行数固定 spawn、无行可显的槽隐藏——
// 与输入行/shop/scoreboard 同一套"spawn 一次 + 每帧 refresh"模式。

/// 显示的日志行数（`ClientView` 侧的环形缓冲留了余量，显示截断归这里）
pub(crate) const CHAT_LOG_LINES: usize = 5;

/// 行距（像素）：15px 字号 + 上下呼吸
const CHAT_LOG_STEP: f32 = 20.0;

/// 日志行左缘：小地图右侧（233 刀修复）——旧定位 left=10 与小地图面板
/// （left 10..186、不透明底、后生成=上层）完全重叠，五行日志自 214 起
/// 就被整片盖住不可见（4308808 整装冒烟「聊天行未显」疑案的真相；
/// 214 自家判读「不压小地图」失准）
const CHAT_LOG_LEFT: f32 = MM_MARGIN + MM_W + 12.0;

#[derive(Component)]
pub(crate) struct ChatLogLine(pub usize);

/// 纯函数（好测）：`from_bottom = 0` 是最新行。槽号照实前缀 `P{n}`——
/// 客户端没有玩家名册，原版"名字: 文本"的半边先给位号
fn log_line(chats: &VecDeque<(u8, String)>, from_bottom: usize) -> Option<String> {
    chats
        .len()
        .checked_sub(from_bottom + 1)
        .map(|i| format!("P{}: {}", chats[i].0, chats[i].1))
}

/// 生成日志行（setup 一次；初始全隐藏）。贴在输入行正上方往上叠——
/// 与输入行共用 `BAR_HEIGHT` 锚
pub(crate) fn spawn_chat_log(commands: &mut Commands) {
    for i in 0..CHAT_LOG_LINES {
        commands.spawn((
            ChatLogLine(i),
            Text::new(""),
            TextFont {
                font_size: FontSize::Px(15.0),
                ..default()
            },
            TextColor(Color::srgb(0.85, 0.85, 0.85)),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(CHAT_LOG_LEFT),
                bottom: Val::Px(BAR_HEIGHT + 8.0 + CHAT_LOG_STEP * (i as f32 + 1.0)),
                display: Display::None,
                ..default()
            },
        ));
    }
}

/// 每帧：按 [`Viewer`] 的聊天日志翻各行显隐与文本
pub(super) fn refresh_chat_log(
    viewer: NonSend<Viewer>,
    mut q: Query<(&ChatLogLine, &mut Node, &mut Text)>,
) {
    for (slot, mut node, mut text) in &mut q {
        match log_line(&viewer.view.chats, slot.0) {
            Some(line) => {
                node.display = Display::Flex;
                text.0 = line;
            }
            None => node.display = Display::None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::minimap::MM_H;

    #[test]
    fn chat_log_lines_never_overlap_minimap_panel() {
        // 233 修复锁：日志行矩形与小地图面板矩形零相交——旧定位
        // （left=10）五行全落小地图区内，被后生成的不透明底整片盖住
        // （4308808「聊天行未显」疑案真因；214 判读「不压小地图」失准）
        let (mm_x0, mm_x1) = (MM_MARGIN, MM_MARGIN + MM_W);
        let (mm_y0, mm_y1) = (BAR_HEIGHT + MM_MARGIN, BAR_HEIGHT + MM_MARGIN + MM_H);
        for i in 0..CHAT_LOG_LINES {
            let x0 = CHAT_LOG_LEFT;
            let y0 = BAR_HEIGHT + 8.0 + CHAT_LOG_STEP * (i as f32 + 1.0);
            let y1 = y0 + CHAT_LOG_STEP;
            assert!(
                x0 >= mm_x1 || y1 <= mm_y0 || y0 >= mm_y1,
                "日志行 {i} 与小地图重叠（行 x{x0} y{y0}..{y1} vs 图 x{mm_x0}..{mm_x1} y{mm_y0}..{mm_y1}）"
            );
        }
    }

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

    #[test]
    fn log_line_newest_at_bottom() {
        let chats: VecDeque<(u8, String)> = [(2u8, "-ap".into()), (4u8, "gl hf".into())].into();
        // from_bottom = 0 是最新行；往上逐行变旧
        assert_eq!(log_line(&chats, 0).as_deref(), Some("P4: gl hf"));
        assert_eq!(log_line(&chats, 1).as_deref(), Some("P2: -ap"));
        // 越过最旧行：该槽隐藏
        assert_eq!(log_line(&chats, 2), None);
        // 空日志：全隐藏
        assert_eq!(log_line(&VecDeque::new(), 0), None);
    }
}
