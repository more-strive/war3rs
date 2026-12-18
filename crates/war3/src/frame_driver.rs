//! 主链帧驱动（`frame_driver`）——headless 确定性持续帧驱动器（2026-11-16
//! 主链帧驱动班，纯消费零新取证）：把 [`crate::world_entry::WorldEntryChain`]
//! 从「显式测试调用」升级为**连续消费多帧输入**的正式驱动面。
//!
//! # 任务链（每帧固定序，[`FrameStep`] trace 机械可断言）
//!
//! ```text
//! FrameInput ─▶ ①输入采集（feed_input×N，三队列总线）
//!            ─▶ ②命令泵（出站缓冲环回装配 flush_outbox——记录链入队侧；
//!               泵消费侧在 ③ 内经 ChainHostBridge 信用直供，单一泵零复制）
//!            ─▶ ③WorldRuntime+TickRuntime（drive_tick 别名桥单泵——
//!               GameTick 5ms 子步/IdleTick/journal；两模型一站承载不拆假两步）
//!            ─▶ ④HUD 面刷新（hud_face 两域并列投影+drive 成因）
//!            ─▶ ⑤RenderFrame 通知（headless 机械 journal 行——真像素路径
//!               =render 域 Pending，不冒充渲染）
//!            ─▶ journal（FrameReport 落档；帧拒绝也落档=blocked 报告）
//! ```
//!
//! # 证据链（纯消费）
//!
//! - **E-0231**：事实A（begin_world）/事实C（帧驱动时间戳=显式输入，
//!   FUN_6f14cd40 体级未证——本驱动无墙钟）/事实D（时钟泵 25ms turn/5ms
//!   子步/预算 cap 无符号 min 怪癖——负预算经 cap 变 4000，时间倒退按
//!   机械转录断言不修复）/事实F（CNetSession 九站：NONE/JOINED/FAKED/
//!   STATE_3/PLAYING/PAUSING/PAUSED——`FrameReport::game_state` 逐帧投影
//!   =边界审计锚）/事实H（信用闭环：flush_outbox→记录链→泵）/事实I①
//!   （ctor 速度 1/1 初值）；
//! - E-0212/E-0228（装载链，Booty Bay 真档语料）；E-0213 面②（暂停/恢复
//!   命令对=输入泵域，与 GAME_STATE 暂停站两层分立）；
//! - E-0210/E-0219（命令泵门面/记录链批文法——`flush_outbox` 单一源）；
//! - E-0206/E-0104（Live 观测纪律，见下节）。
//!
//! # 边界（勿越）
//!
//! 1. **不把 WaitWorld 变 Live**：驱动不调 `advance_to_live`、不构造
//!    `LiveObservation`、不触碰会话相位机；[`FrameReport::session_phase`]
//!    逐帧落档=机械审计锚（Live 观测注入前恒 WaitWorld）。开跑站（F3 三站）
//!    触发源已闭合=记录流 0x1c GameReady（类键 0x4009007f）〔E-0231 沿留闭环〕——驱动不自动注入，`chain_mut()` 显式调用（world_entry
//!    接缝②同纪律）。
//! 2. **Pending 保留**：世界模拟本体/JASS tick 执行=Pending、单位移动/寻路/
//!    战斗/AI=Unsupported（`world_events` 登记单一源）——驱动只搬运既有链，
//!    [`crate::world_entry::WorldEntryChain::playability`] 恒假不随帧数翻真。
//! 3. **时间戳/门读数/信用全部显式输入**（[`FrameInput`]/调用方 host）；
//!    PAUSED 本机槽 1 回充形态要求宿主信用**有限**（tick_runtime 档头纪律
//!    ——无限信用宿主在 PAUSED 态 turn 环不退）。
//! 4. 帧拒绝（SessionExited/NotInGame/SpeedDenominatorZero）不中断驱动循环：
//!    拒绝帧照常落档（`blocked` 面），后续帧可继续供给——退出边界由调用方
//!    核 `chain_phase()==Exited` 判定。
//!
//! # 正式入口
//!
//! headless bin=`war3_game`（winit 真窗口入口未稳，先确定性 driver——任务
//! 记录 `.zcode/plans/plan-frame-driver-20261116.md`）；与 `runtime_host::
//! GameHost`（render 门）的组合根归后续装配窗，本模块不复制 HUD 真接口。

use crate::game_input::source::SourcedInput;
use crate::glue::ingame::Phase;
use crate::netcmd::SendGateReadings;
use crate::tick_runtime::{DriveReport, WorldTickHost};
use crate::world_entry::{ChainPhase, FrameBlocked, WorldEntryChain};

/// 录像回放固定帧驱动（P2 录像回放刀，2026-11-16：.w3g 命令流走查×命令
/// 记录链/泵的确定性回放面——装载组/暂停投影/退出/结算）。
pub mod replay_driver;
pub use replay_driver::{PlaybackFrameReport, PlaybackState, PlaybackSummary, ReplayPlayback};

/// 一帧的显式输入（无墙钟：`ts_ms` 由调用方给定——E-0231 事实C 体级未证）。
#[derive(Debug, Clone)]
pub struct FrameInput {
    /// 帧驱动时间戳（ms；进入时钟泵 delta=ts−prev）。
    pub ts_ms: i32,
    /// 本帧输入采集序列（来源化输入，经总线进三队列——顺序=发生序）。
    pub inputs: Vec<SourcedInput>,
    /// 发送门读数（引擎外域显式供给；默认 [`SendGateReadings::OPEN`]）。
    pub send_readings: SendGateReadings,
    /// 命令泵出站环回装配（None=本帧不装配；装配语义=`flush_outbox` 单一源）。
    pub outbox_flush: Option<OutboxFlushSpec>,
}

impl FrameInput {
    /// 最小帧（仅时间戳，零输入零装配）。
    pub fn tick(ts_ms: i32) -> Self {
        FrameInput {
            ts_ms,
            inputs: Vec::new(),
            send_readings: SendGateReadings::OPEN,
            outbox_flush: None,
        }
    }

    /// 附加输入采集序列。
    pub fn with_inputs(mut self, inputs: Vec<SourcedInput>) -> Self {
        self.inputs = inputs;
        self
    }

    /// 附加出站环回装配。
    pub fn with_outbox_flush(mut self, spec: OutboxFlushSpec) -> Self {
        self.outbox_flush = Some(spec);
        self
    }
}

/// 出站环回装配参数（[`crate::world_entry::WorldEntryChain::flush_outbox`]
/// 形参直传；发送者键解析机制未证=e0219 u3，调用方解析本驱动只透传）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutboxFlushSpec {
    /// 帧子码（0x1e/0x1f）。
    pub frame: u8,
    /// 批头键字节（记录载荷内）。
    pub sender_key: u8,
    /// 发送者字节（调用方解析产物）。
    pub sender: u8,
    /// 记录 `+0x15` 泵旗标。
    pub pump_flag: bool,
}

/// 一帧固定序的机械步骤 trace（序=执行序；整体可断言）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameStep {
    /// ①输入采集完成（count=本帧喂入条数）。
    InputsCollected { count: usize },
    /// ②命令泵出站装配完成（None=本帧无装配；消化产物=链记录摘要）。
    CommandPumped { outbound: Option<OutboundDigest> },
    /// ③WorldRuntime+TickRuntime 别名桥单泵完成（拒绝面=None+blocked 承载）。
    WorldTickDriven { drive: Option<DriveReport> },
    /// ④HUD 面刷新（两域并列投影快照：GAME_STATE/[env+0x1c70] 游戏毫秒）。
    HudUpdated { game_state: i32, game_ms: i32 },
    /// ⑤RenderFrame 通知（headless 机械行——真像素路径=render 域 Pending）。
    RenderNotified,
}

/// 链记录摘要（`ChainRecord` 载荷不复制，审计字段投影）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutboundDigest {
    /// 帧子码。
    pub frame: u8,
    /// 归一后 slot（记录 `+0x14`）。
    pub slot: u8,
    /// 泵旗标（记录 `+0x15`）。
    pub pump_flag: bool,
    /// 载荷字节数。
    pub len: usize,
}

/// 一帧的报告（journal 行；帧序=驱动生命周期内 1 起单调）。
#[derive(Debug, Clone, PartialEq)]
pub struct FrameReport {
    /// 帧序（驱动生命周期单调，跨会话不重置=审计面）。
    pub frame: u64,
    /// 本帧时间戳（显式输入原样）。
    pub ts_ms: i32,
    /// 帧前入口链相位（两域派生只读投影）。
    pub chain_phase_before: ChainPhase,
    /// 帧后入口链相位。
    pub chain_phase_after: ChainPhase,
    /// 会话相位（glue 相位机只读投影——Live 纪律锚：观测注入前恒 WaitWorld）。
    pub session_phase: Phase,
    /// 世界域 GAME_STATE（=slot0 记录 +0x278；NONE/JOINED/…/PAUSED 边界锚）。
    pub game_state: i32,
    /// [env+0x1c70] 游戏毫秒（HUD 面投影）。
    pub game_ms: i32,
    /// 固定序步骤 trace（①..⑤，机械可断言）。
    pub steps: Vec<FrameStep>,
    /// 世界域驱动报告（③产物；拒绝帧=None）。
    pub drive: Option<DriveReport>,
    /// 帧拒绝面（SessionExited/NotInGame/SpeedDenominatorZero——照常落档）。
    pub blocked: Option<FrameBlocked>,
}

/// headless 确定性帧驱动器（组合持有：入口链+调用方 host；H=信用/门读数/
/// 消费面钩的显式供给方，[`WorldTickHost`] 单一源）。
pub struct FrameDriver<H: WorldTickHost> {
    chain: WorldEntryChain,
    host: H,
    frames: u64,
    journal: Vec<FrameReport>,
}

impl<H: WorldTickHost> FrameDriver<H> {
    /// 建驱动器（链采纳已装载会话=调用方职责，`WorldEntryChain::new` 单一源）。
    pub fn new(chain: WorldEntryChain, host: H) -> Self {
        FrameDriver {
            chain,
            host,
            frames: 0,
            journal: Vec::new(),
        }
    }

    /// 入口链只读访问面。
    pub fn chain(&self) -> &WorldEntryChain {
        &self.chain
    }

    /// 入口链可变访问面（显式站体动作：begin_world/F3 三站/暂停恢复站/
    /// 退出提交——F3 三站触发源已闭合=记录流 0x1c GameReady（类键 0x4009007f·
    /// E-0231 沿留闭环），站体显式注入纪律沿守，接缝②同纪律）。
    pub fn chain_mut(&mut self) -> &mut WorldEntryChain {
        &mut self.chain
    }

    /// host 访问面（信用配额/门读数调整）。
    pub fn host(&self) -> &H {
        &self.host
    }

    /// host 可变访问面。
    pub fn host_mut(&mut self) -> &mut H {
        &mut self.host
    }

    /// 显式站体动作面（chain+host 两柄同时在手）：F3 三站/暂停恢复站等站体
    /// 调用形=`(chain, host)` 双参——驱动内解构供给，站体显式注入纪律不变
    /// （F3 三站触发源已闭合=记录流 0x1c GameReady 类键 0x4009007f〔E-0231 沿留
    /// 闭环〕；world_entry 接缝②同源）。
    pub fn act<R>(&mut self, f: impl FnOnce(&mut WorldEntryChain, &mut H) -> R) -> R {
        let Self { chain, host, .. } = self;
        f(chain, host)
    }

    /// 累计帧数（驱动生命周期单调）。
    pub fn frames(&self) -> u64 {
        self.frames
    }

    /// 逐帧 journal（序=帧序）。
    pub fn reports(&self) -> &[FrameReport] {
        &self.journal
    }

    /// 消费一帧（固定序见模块头；拒绝帧照常落档不中断循环）。
    pub fn push_frame(&mut self, input: FrameInput) -> FrameReport {
        let chain_phase_before = self.chain.chain_phase();
        let mut steps = Vec::with_capacity(5);

        // ①输入采集：来源化输入逐条经总线（三队列+ledger，单一链零改动）。
        for src in &input.inputs {
            self.chain.feed_input(*src, &input.send_readings);
        }
        steps.push(FrameStep::InputsCollected {
            count: input.inputs.len(),
        });

        // ②命令泵（入队侧）：出站缓冲环回装配为一条链记录。
        let outbound = input.outbox_flush.and_then(|spec| {
            self.chain
                .flush_outbox(spec.frame, spec.sender_key, spec.sender, spec.pump_flag)
                .map(|r| OutboundDigest {
                    frame: r.frame,
                    slot: r.slot,
                    pump_flag: r.pump_flag,
                    len: r.data.len(),
                })
        });
        steps.push(FrameStep::CommandPumped { outbound });

        // ③WorldRuntime+TickRuntime：别名桥单泵（消费侧命令泵在泵内经
        // ChainHostBridge 信用直供——世界推进/事件/turn 尾/journal 单一源）。
        let frame_result = self.chain.frame(&mut self.host, input.ts_ms);
        let (drive, blocked) = match frame_result {
            Ok(report) => (Some(report), None),
            Err(e) => (None, Some(e)),
        };
        steps.push(FrameStep::WorldTickDriven { drive });

        // ④HUD 面刷新（两域并列投影；drive 成因已在 ③ 报告内）。
        let face = self.chain.hud_face();
        steps.push(FrameStep::HudUpdated {
            game_state: face.game_state,
            game_ms: face.game_ms,
        });

        // ⑤RenderFrame 通知（headless 机械行；真像素=render 域 Pending）。
        steps.push(FrameStep::RenderNotified);

        // journal：落档（会话相位只读投影=Live 纪律锚）。
        self.frames += 1;
        let report = FrameReport {
            frame: self.frames,
            ts_ms: input.ts_ms,
            chain_phase_after: self.chain.chain_phase(),
            session_phase: self.chain.session().phase(),
            game_state: face.game_state,
            game_ms: face.game_ms,
            steps,
            drive,
            blocked,
            chain_phase_before,
        };
        self.journal.push(report.clone());
        report
    }

    /// 连续消费多帧（正式持续帧驱动面；返回本批报告切片起点）。
    pub fn run(&mut self, inputs: impl IntoIterator<Item = FrameInput>) -> usize {
        let first = self.journal.len();
        for input in inputs {
            self.push_frame(input);
        }
        first
    }
}

/// 固定节拍帧序列生成（确定性 headless 供给：`start` 起每帧 `step_ms`——
/// 与墙钟无关；负 delta/回退时间由调用方自造序列承载，本助手恒前进）。
pub fn fixed_cadence(start_ms: i32, step_ms: i32, frames: u64) -> Vec<FrameInput> {
    (0..frames)
        .map(|i| FrameInput::tick(start_ms + step_ms * i as i32))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_cadence_advances_by_step() {
        let frames = fixed_cadence(1000, 25, 4);
        let ts: Vec<i32> = frames.iter().map(|f| f.ts_ms).collect();
        assert_eq!(ts, vec![1000, 1025, 1050, 1075]);
        assert!(frames
            .iter()
            .all(|f| f.inputs.is_empty() && f.outbox_flush.is_none()));
    }

    #[test]
    fn frame_input_builders() {
        let base = FrameInput::tick(50);
        assert_eq!(base.send_readings, SendGateReadings::OPEN);
        let with = base.with_inputs(vec![]).with_outbox_flush(OutboxFlushSpec {
            frame: 0x1e,
            sender_key: 0,
            sender: 1,
            pump_flag: true,
        });
        assert_eq!(with.outbox_flush.map(|s| s.frame), Some(0x1e));
    }
}
