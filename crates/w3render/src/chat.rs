//! 聊天输入框纯状态机（真人聊天链的窗口半边）。
//!
//! 173 刀贯通的 `Order::Chat` 协议臂只差一个打字面：这里把「按键 →
//! 缓冲区 → 发送/关闭」的决策做成不依赖 bevy 的纯逻辑（默认特性可测，
//! [`crate::input`] 同款纪律），窗口层（`app/chat.rs`）只做
//! `KeyboardInput` 事件到 [`ChatKey`] 的机械映射与渲染。
//!
//! # v1 范围（已与用户确认）
//!
//! - 只做输入 + 本地回显 + 发送；收到别人聊天的下行广播另刀
//! - 只收 ASCII：内置字体 FiraMono 无 CJK 字形（写中文 = 豆腐块），
//!   且图命令（`-ap`/`-random`/`-repick`）全是 ASCII；中文输入
//!   （内嵌 CJK 字体 + IME 组合事件）记余量另刀

/// 一次可映射为聊天输入的按键（窗口层从 `KeyboardInput` 归约而来）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatKey {
    Enter,
    Escape,
    Backspace,
    Char(char),
}

/// [`ChatBuf::feed`] 的结果：窗口层据此决定输入行显隐与发送
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatAction {
    /// 字符入队/删除——输入行继续开着
    None,
    /// 关闭输入行（Esc，或空缓冲 Enter——空聊天不发送）
    Close,
    /// 关闭并发送（Enter 且缓冲非空）
    Send(String),
}

/// 输入上限（字节）——与 [`w3proto::Order::Chat`] 的 `buf[63]` 对齐：
/// 在打字侧就拒绝超长，玩家看得见（`Order::chat` 发送侧另有截断兜底）
pub const CHAT_MAX_BYTES: usize = 63;

/// 聊天输入缓冲。不变式：**仅 ASCII 可打印/空格、≤ [`CHAT_MAX_BYTES`] 字节**
/// （ASCII 下字符数 = 字节数，`line()` 的 ASCII 断言由测试锁）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChatBuf {
    buf: String,
}

impl ChatBuf {
    pub fn new() -> Self {
        Self::default()
    }

    /// 喂一个键，返回窗口层要执行的动作。
    ///
    /// - Enter：空缓冲只关不发（原版同款——空聊天没有意义）；
    ///   非空则取走缓冲为 `Send`
    /// - Escape：丢弃关闭
    /// - Backspace：弹掉末字符（空缓冲空转）
    /// - Char：过 ASCII 滤（IME 组合出的 CJK 字符静默丢弃）；
    ///   满上限拒收
    pub fn feed(&mut self, key: ChatKey) -> ChatAction {
        match key {
            ChatKey::Enter => {
                if self.buf.is_empty() {
                    ChatAction::Close
                } else {
                    ChatAction::Send(std::mem::take(&mut self.buf))
                }
            }
            ChatKey::Escape => {
                self.buf.clear();
                ChatAction::Close
            }
            ChatKey::Backspace => {
                self.buf.pop();
                ChatAction::None
            }
            ChatKey::Char(c) => {
                if (c.is_ascii_graphic() || c == ' ') && self.buf.len() < CHAT_MAX_BYTES {
                    self.buf.push(c);
                }
                ChatAction::None
            }
        }
    }

    /// 输入行的显示文本（`Say: ` 前缀 + 缓冲 + `_` 光标占位）。
    /// 与 HUD 其余文本同规：纯 ASCII，锁"无豆腐块"
    pub fn line(&self) -> String {
        format!("Say: {}_", self.buf)
    }

    /// 缓冲是否为空（调试/测试面）
    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(buf: &mut ChatBuf, s: &str) {
        for c in s.chars() {
            assert_eq!(buf.feed(ChatKey::Char(c)), ChatAction::None);
        }
    }

    #[test]
    fn typing_then_enter_sends_the_buffer() {
        let mut b = ChatBuf::new();
        typed(&mut b, "-ap");
        assert_eq!(b.feed(ChatKey::Enter), ChatAction::Send("-ap".into()));
        // 发送取走缓冲：输入行关掉后再开是干净的
        assert!(b.is_empty());
    }

    #[test]
    fn enter_on_empty_closes_without_sending() {
        let mut b = ChatBuf::new();
        assert_eq!(b.feed(ChatKey::Enter), ChatAction::Close);
    }

    #[test]
    fn escape_closes_and_discards() {
        let mut b = ChatBuf::new();
        typed(&mut b, "hi");
        assert_eq!(b.feed(ChatKey::Escape), ChatAction::Close);
        assert!(b.is_empty());
    }

    #[test]
    fn backspace_pops_and_is_noop_on_empty() {
        let mut b = ChatBuf::new();
        typed(&mut b, "ab");
        assert_eq!(b.feed(ChatKey::Backspace), ChatAction::None);
        assert_eq!(b.line(), "Say: a_");
        assert_eq!(b.feed(ChatKey::Backspace), ChatAction::None);
        assert_eq!(b.feed(ChatKey::Backspace), ChatAction::None);
        assert_eq!(b.line(), "Say: _");
    }

    #[test]
    fn non_ascii_is_silently_dropped() {
        let mut b = ChatBuf::new();
        // IME 组合出的 CJK 字符：协议面 UTF-8 直通，但渲染层无字形，
        // v1 在打字侧就拒收
        for c in ['中', '文', 'é'] {
            assert_eq!(b.feed(ChatKey::Char(c)), ChatAction::None);
        }
        assert!(b.is_empty());
    }

    #[test]
    fn control_characters_are_dropped_but_space_is_kept() {
        let mut b = ChatBuf::new();
        for c in ['\n', '\t', '\0'] {
            assert_eq!(b.feed(ChatKey::Char(c)), ChatAction::None);
        }
        assert!(b.is_empty());
        typed(&mut b, "a b");
        assert_eq!(b.line(), "Say: a b_");
    }

    #[test]
    fn cap_at_sixty_three_bytes_then_reject_until_backspace() {
        let mut b = ChatBuf::new();
        for _ in 0..CHAT_MAX_BYTES {
            assert_eq!(b.feed(ChatKey::Char('a')), ChatAction::None);
        }
        // 满上限：再敲拒收（不是截断——玩家看得到打不进去）
        assert_eq!(b.feed(ChatKey::Char('!')), ChatAction::None);
        assert_eq!(b.line().len(), "Say: ".len() + CHAT_MAX_BYTES + 1);
        // 删一个才能再进一个
        b.feed(ChatKey::Backspace);
        assert_eq!(b.feed(ChatKey::Char('!')), ChatAction::None);
        // 全长内容发送侧不再截断（Order::chat 的 63 截断是兜底不是常态）
        assert_eq!(
            b.feed(ChatKey::Enter),
            ChatAction::Send("a".repeat(CHAT_MAX_BYTES - 1) + "!")
        );
    }

    #[test]
    fn line_is_ascii_with_cursor() {
        let mut b = ChatBuf::new();
        typed(&mut b, "-random 2");
        let line = b.line();
        assert!(line.is_ascii());
        assert!(line.starts_with("Say: -random 2"));
        assert!(line.ends_with('_'));
    }
}
