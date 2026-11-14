//! 会话命令面（刀①：ExitState/SessionCommand/CommandResult）。
/// 退出终态（显式退出状态）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitState {
    /// 离场链闭环回到 glue 主菜单（E-0177 GOM → 结算屏 → E-0126 SS 退场族收尾）。
    BackToGlue,
}
use super::*;

/// 输入窗口可提交的会话命令（退出+暂停/恢复命令对；其余显式 Unsupported）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionCommand {
    /// 退出回主菜单（GOM 模态链）。
    ExitToMenu,
    /// 刀①：暂停（`CNetCommandPause` 命令码 0xa0001/状态字节 1，E-0213 面②）。
    ///
    /// 挂点=仲裁结论（655b8c0a 待仲裁件①，2026-11-13 编排窗移交）：
    /// **`game_session.submit`**——宿主编排序不复制进会话层，会话只透传
    /// 命令对发射（[`crate::camstate`] 刀19 宿主模型单一源，不并轨）。
    Pause,
    /// 刀①：恢复（`CNetCommandUnpause` 命令码 0xa0002/状态字节 2，E-0213 面②）。
    Unpause,
    /// 其它任何命令——占位显式拒绝，防误把未实现面当已支持。
    Other(&'static str),
}

/// 命令提交结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandResult {
    /// 退出链完成：本次新增的相位段（终态 BackToGlue）。
    Exited(Vec<Phase>),
    /// 刀①：暂停/恢复命令已发射（三元组单一源=glue::ingame `PAUSE_EMIT`/
    /// `RESUME_EMIT`〔canon=camstate 刀3 常量〕；`emit.cmd` 0xa0001/0xa0002
    /// 区分方向）。
    Emitted(PauseEmit),
    /// 未实现面（含 [`SessionCommand::Other`] 全集）。
    Unsupported(&'static str),
    /// 相位机违例（glue::ingame Violation 包装）。
    Rejected(&'static str),
}
