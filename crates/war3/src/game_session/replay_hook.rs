//! 录像记录接点（刀C：E-0214 事实③ 记录链 × E-0219 外层格式——只加调用面）。
// ===== 录像记录接点（刀C；E-0214 事实③ 记录链 × E-0219 外层格式——只加调用面） =====
//
// 引擎链：FUN_6f3098d0 命令字节 0x1b ∧ 记录态 → FUN_6f2f3000("TempReplay.w3g",
// 魔数, 0x1b, 0x17ab|旗标) 开录 → 块追加（0x1e/0x1f 帧+泵批次链）→ 头落盘 →
// 落位 Replay\LastReplay.w3g（FUN_6f3122c0，挂于 CNetData 末段 FUN_6f311f50(0)）。
// 编排本体在 [`crate::replay::Recorder`]；本接点只透传调用面，不动既有结构。
use super::*;

impl GameSession {
    /// 录像记录：开录（步骤①②③）。触发门=命令字节 0x1b（玩家离开族，
    /// FUN_6f3098d0；不中即不开录）。`replay_dir`=None 纯内存；Some 则
    /// TempReplay.w3g/Replay\LastReplay.w3g 落盘于该目录（测试用临时目录）。
    pub fn start_replay_record(
        &mut self,
        trigger_command: u8,
        magic: u32,
        build_flag: bool,
        replay_dir: Option<PathBuf>,
    ) -> Result<(), crate::replay::RecordError> {
        let mut recorder = crate::replay::Recorder::new();
        recorder.begin(replay_dir.as_deref(), trigger_command, magic, build_flag)?;
        self.recorder = Some(recorder);
        Ok(())
    }

    /// 录像记录：提交一条命令批次记录（0x1e/0x1f 泵驱动帧；载荷=批次链
    /// [发送者键][命令流长][命令流]，E-0219 定谳②）。命令流字节作为输入，
    /// 命令域解析归 netcmd/E-0210 面，不在此消费。未开录=状态门错误。
    pub fn record_command_batch(
        &mut self,
        subcode: u8,
        sender_key: u8,
        commands: &[u8],
    ) -> Result<(), crate::replay::RecordError> {
        self.recorder
            .as_mut()
            .ok_or(crate::replay::RecordError::State(
                crate::replay::RecorderState::Idle,
            ))?
            .push_command_batch(
                subcode,
                &[crate::replay::BatchInput {
                    sender_key,
                    commands,
                }],
            )
    }

    /// 录像记录：结束落盘（步骤④⑤：头落盘→分片冲刷占位→LastReplay 落位
    /// +复位）。引擎挂于 CNetData 会话末段；产品面显式收口（不自动挂
    /// submit(ExitToMenu)）。产物经严格读侧自检（round-trip 面）。
    pub fn finish_replay_record(
        &mut self,
    ) -> Result<crate::replay::RecordOutcome, crate::replay::RecordError> {
        self.recorder
            .as_mut()
            .ok_or(crate::replay::RecordError::State(
                crate::replay::RecorderState::Idle,
            ))?
            .finish()
    }

    /// 录像记录器引用（状态/五步序留痕检查面）。
    pub fn replay_recorder(&self) -> Option<&crate::replay::Recorder> {
        self.recorder.as_ref()
    }
}
