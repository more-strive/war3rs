//! 输入通道声明（平台无关；FFI 实现见 `input`，仅 Windows）。

/// 输入回放通道。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Injector {
    /// 全局注入（用户真实路径，需目标窗前台）。
    SendInput,
    /// 定向投递到原版主窗（E-0078 类名契约定位）。
    PostMessage,
}

impl Injector {
    pub fn as_str(&self) -> &'static str {
        match self {
            Injector::SendInput => "sendinput",
            Injector::PostMessage => "postmessage",
        }
    }

    pub fn parse(s: &str) -> Option<Injector> {
        match s {
            "sendinput" => Some(Injector::SendInput),
            "postmessage" => Some(Injector::PostMessage),
            _ => None,
        }
    }
}
