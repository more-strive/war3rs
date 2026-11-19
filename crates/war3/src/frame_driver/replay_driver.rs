//! 录像回放固定帧驱动（`frame_driver::replay_driver`）——把 .w3g 命令流
//! 走查接到命令记录链/泵的确定性回放驱动面（2026-11-16 P2 录像回放刀，
//! 纯消费零新取证）。
//!
//! # 驱动模型（每帧固定序，[`PlaybackFrameReport`] 落档）
//!
//! ```text
//! ReplayPlayback::push_frame(ts, sender_of)
//!   ─▶ ①装载组走查 next_load_group（bac0 装载语义，E-0219 增补极性：
//!      装完一条 0x1f 含尾退出、非 0x1f 记录续读；typed 记录族
//!      〔0x10/0x19/0x1a/0x1b/0x1c/0x22/0x30/0x31/…〕逐型定界装载
//!      （typed 全表完备）；截断/cap 越限=结构化止步）
//!   ─▶ ②逐帧 ChainRecord::from_replay_frame 入链（FUN_6f30b940 装载锚）
//!      + 链步进（FUN_6f310f20 形→走查/计量/泵：批次→命令→fire/抑制；
//!      一帧一 push 一 step=流序保序，U5「一步一记录」承载同款）；
//!      非帧 typed 记录（0x22 缓存回声/0x10 游戏创建族）走查分派=98d0
//!      运行期域——本驱动计数入结算（typed 直方图），不伪造命令语义
//!   ─▶ ③暂停投影（fired 0x01/0x02 ↔ game_input::replay_command_toggle
//!      ——命令锚定视图，非 GAME_STATE 机）
//!   ─▶ ④journal 落档
//!   ─▶ 终态：Stopped（结构化止步）/Failed（泵流错误，结构化上抛不静默）/
//!      Exited（调用方显式）/Settled（流尽结算）
//! ```
//!
//! # 证据链（纯消费）
//!
//! - **E-0219 定谳①+增补（w36 判读刀）**（bac0 装载=typed 子码分派：帧路
//!   0x1e/0x1f=`[子码][N u16][载荷 N]` 维持、其余子码 typed 读器族逐型；
//!   **循环极性勘误：装完一条 0x1f 含尾退出、0x1e 与非 0x1f 记录续读**；
//!   止流 end+1〔截断与 cap 越限同哨兵〕）；事实①（FUN_6f30ff00 顶层帧泵
//!   param_1=时间戳帧驱动、+0x224c 帧增量——固定帧步进面；记录对象
//!   `{+8 数据,+0xc 长,+0x14 slot,+0x15 泵旗标}`）；事实③（录像回放=0x1f
//!   路驱动：走查体 case 0x1e→FUN_6f310c80(store,uVar5,0)/case 0x1f→(…,1)，
//!   uVar5=[env+0x610]）。
//! - **E-0210 刀G**（泵 param_2=玩家槽位透传，实参二源 {0, env+0x610}；
//!   槽 0=门控带、非零槽=全通；A 段记录布局+`uVar5=+0x15!=0?env+0x610:0`）
//!   × 刀E C 段（**录像态旗标 `env+0xbe4==1`**：uVar5==0 ∧ slot∈再串行化
//!   槽集 → FUN_6f311750 重写线上帧——录像流作为命令源的直接锚）。
//! - **E-0214 增补段/E-0230**（真档流形态：块=zlib 分段非记录边界跨块连续；
//!   主流 11B 周期 `[1f|02 00|6d/6e 00][22 04 ??×4]` 每条 0x1f 帧后必跟
//!   0x22 记录〔E 段 0x1f→CDataStoreCache<97> 缓存为 0x22 的文件侧形态〕
//!   ——**schema 已闭（E-0219 增补 typed 分派+增补二 u8 收口）全流装载**）。
//! - **E-0213 面②**（0x01/0x02 暂停命令对）× E-0231 事实F（PLAYING→
//!   PAUSING→PAUSED=世界域 GAME_STATE 机，**不在本驱动复刻**）。
//!
//! # 边界（勿越）
//!
//! 1. **暂停=命令锚定投影**：`paused` 只随 fired 0x01/0x02 翻转；回放期
//!    帧消费不因暂停停摆（引擎回放暂停行为未证不猜）。GAME_STATE 暂停机
//!    =`world_runtime` 域（E-0231）。
//! 2. **退出=调用方显式**（`request_exit`）；引擎离场链（game_session
//!    ExitToMenu 三段/E-0177 录像路六步）=下游会话域，本驱动只置终态。
//! 3. **结算=流尽**（bac0 止流/end）：[`PlaybackSummary`] 为回放会话结算
//!    面；世界侧结算（SS/ScoreScreen 链）=Pending 下游消费，不冒充。
//! 4. **发送者解析未证**（e0219 u3：FUN_6f30c590 批头键→发送者字节机制）
//!    ——`sender_of` 逐帧显式供给，驱动不内置映射。
//! 5. **泵槽路由**：装载态记录 `+0x15==0`（b940 第 5 参）⇒ 泵槽 0=门控带
//!    ——默认 [`crate::netcmd::PumpMode::Gated`] 与 [`crate::netcmd::
//!    ChainRecord::from_replay_frame`] 对合；他槽路由=宿主域显式构造。
//! 6. 帧拒绝面（终态后继续 push_frame）不 panic：no-op 报告行照常落档
//!    （FrameDriver 边界 4 同纪律）。

use std::collections::BTreeMap;

use crate::game_input::replay_command_toggle;
use crate::netcmd::chain::{ChainStepReport, CommandRecordChain};
use crate::netcmd::{ChainRecord, CommandPump, PumpError, SuppressReason};
use crate::replay::{next_load_group, PlaybackStop};

/// 回放状态机（终态一次性：Stopped/Failed/Exited/Settled 不回卷）。
#[derive(Debug, Clone, PartialEq)]
pub enum PlaybackState {
    /// 回放中（流未尽、无止步）。
    Running,
    /// 结构化止步（流尾截断或 cap 越限——引擎侧=止流非错误，产品面=
    /// 不可继续边界；typed 全表完备后无域外子码面）。
    Stopped(PlaybackStop),
    /// 泵流错误（StreamError/Decode——装配面畸形，结构化上抛不静默；
    /// `frame`=失败帧序）。
    Failed { error: PumpError, frame: u64 },
    /// 调用方显式退出（引擎离场链=下游会话域）。
    Exited,
    /// 流尽结算（回放会话终结面）。
    Settled,
}

/// 一帧回放报告（journal 行；帧序=驱动生命周期 1 起单调）。
#[derive(Debug, Clone, PartialEq)]
pub struct PlaybackFrameReport {
    pub frame: u64,
    /// 帧驱动时间戳（显式输入，无墙钟——FUN_6f30ff00 param_1 位）。
    pub ts_ms: i32,
    /// 本帧装载组帧数（0=空组：止步/流尽/no-op）。
    pub group_frames: usize,
    /// 组尾游标（全流偏移）。
    pub cursor: usize,
    /// 逐记录链步进报告（流序）。
    pub steps: Vec<ChainStepReport>,
    /// 命令锚定暂停投影（本帧后）。
    pub paused: bool,
    pub state_after: PlaybackState,
}

/// 回放结算摘要（Settled/任意态可取——确定性计数投影，双跑对拍面）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PlaybackSummary {
    /// 驱动帧数。
    pub frames: u64,
    /// 装载组数。
    pub groups: usize,
    /// 装载帧总数（0x1e/0x1f 记录）。
    pub stream_frames: usize,
    /// 非帧 typed 记录直方图（子码→计数；0x22 缓存回声/0x10 游戏创建族等，
    /// E-0219 增补 typed 分派——走查分派=98d0 运行期域，此处只计数审计）。
    pub typed_records: BTreeMap<u8, u32>,
    /// fire 命令计数（按命令名；COMMANDS 70 表名域）。
    pub fired: BTreeMap<&'static str, u32>,
    /// 抑制计数（按原因；泵门面结构化分类）。
    pub suppressed: BTreeMap<SuppressReason, u32>,
    /// 回合计数（[env+0x1c68] 域投影——FUN_6f310c80 泵槽 0 每记录 +1）。
    pub round_count: u32,
    /// 折叠哈希（[env+0x2258] 域投影——0x1f 帧 mode!=0 支）。
    pub fold_hash: u32,
    /// 槽 0 命令缓冲信用累计（env+0x284 域投影，E-0231 别名定谳）。
    pub credit_slot0: u64,
}

/// 录像回放驱动器（headless 确定性：全输入显式、无墙钟、无宿主读数）。
pub struct ReplayPlayback {
    stream: Vec<u8>,
    cursor: usize,
    pump: CommandPump,
    chain: CommandRecordChain,
    local_slot: u8,
    state: PlaybackState,
    paused: bool,
    frames: u64,
    groups: usize,
    stream_frames: usize,
    typed_records: BTreeMap<u8, u32>,
    fired: BTreeMap<&'static str, u32>,
    suppressed: BTreeMap<SuppressReason, u32>,
    journal: Vec<PlaybackFrameReport>,
}

impl ReplayPlayback {
    /// 建回放器（`stream`=全流明文〔[`crate::replay::Replay::plaintext`]
    /// 跨块拼接〕；`pump`=命令泵——门控环境/模式/观察者由调用方构造，
    /// 默认建议 `PumpMode::Gated`〔装载态 +0x15==0 ⇒ 泵槽 0，边界 5〕；
    /// `local_slot`=本机槽读数〔[env+0x610] 域，E-0219 事实①〕）。
    pub fn new(stream: Vec<u8>, pump: CommandPump, local_slot: u8) -> Self {
        ReplayPlayback {
            stream,
            cursor: 0,
            pump,
            chain: CommandRecordChain::new(),
            local_slot,
            state: PlaybackState::Running,
            paused: false,
            frames: 0,
            groups: 0,
            stream_frames: 0,
            typed_records: BTreeMap::new(),
            fired: BTreeMap::new(),
            suppressed: BTreeMap::new(),
            journal: Vec::new(),
        }
    }

    /// 显式起始偏移（回放起点；装载链游标域——游戏信息记录区的装载侧
    /// 消费面未证〔E-0219 未决③〕，起点=调用方定界，驱动不猜）。
    pub fn with_start(mut self, pos: usize) -> Self {
        self.cursor = pos.min(self.stream.len());
        self
    }

    pub fn state(&self) -> &PlaybackState {
        &self.state
    }

    /// 命令锚定暂停投影（fired 0x01=true/0x02=false；抑制命令不翻转）。
    pub fn paused(&self) -> bool {
        self.paused
    }

    /// 全流游标（下一装载组起点）。
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// 命令记录链只读访问面（计量域/journal 审计）。
    pub fn chain(&self) -> &CommandRecordChain {
        &self.chain
    }

    /// 命令泵可变访问面（门控环境调整——[env+0x2a8] 等读数=宿主域）。
    pub fn pump_mut(&mut self) -> &mut CommandPump {
        &mut self.pump
    }

    /// 逐帧 journal（序=帧序）。
    pub fn journal(&self) -> &[PlaybackFrameReport] {
        &self.journal
    }

    /// 回放结算摘要（任意态可取；计数=驱动生命周期累计，确定性投影）。
    pub fn summary(&self) -> PlaybackSummary {
        PlaybackSummary {
            frames: self.frames,
            groups: self.groups,
            stream_frames: self.stream_frames,
            typed_records: self.typed_records.clone(),
            fired: self.fired.clone(),
            suppressed: self.suppressed.clone(),
            round_count: self.chain.metering().round_count,
            fold_hash: self.chain.metering().fold_hash,
            credit_slot0: self.chain.metering().credit_of(0),
        }
    }

    /// 调用方显式退出（Running→Exited；终态不可逆，返回是否生效）。
    /// 引擎离场链=下游会话域（game_session ExitToMenu 三段/E-0177 录像路
    /// 六步），本驱动只置终态。
    pub fn request_exit(&mut self) -> bool {
        if self.state == PlaybackState::Running {
            self.state = PlaybackState::Exited;
            true
        } else {
            false
        }
    }

    /// 消费一帧（固定序见模块头；`sender_of`=批头键→发送者字节的宿主解析
    /// 面——机制未证 e0219 u3，逐帧显式供给）。终态后=no-op 报告行照常
    /// 落档（边界 6）。
    pub fn push_frame(&mut self, ts_ms: i32, sender_of: &dyn Fn(u8) -> u8) -> PlaybackFrameReport {
        let mut steps = Vec::new();
        let mut group_frames = 0usize;
        if self.state == PlaybackState::Running {
            // 装载组借用 self.stream；组内处理只借互斥不相交字段
            // （chain/pump/计数器），组尾数据（end/stop）先行拷出。
            let group = next_load_group(&self.stream, self.cursor);
            group_frames = group.frames.len();
            let group_end = group.end;
            let group_stop = group.stop;
            for other in &group.others {
                *self.typed_records.entry(other.subcode).or_insert(0) += 1;
            }
            for f in &group.frames {
                let record = ChainRecord::from_replay_frame(f.head.subcode, f.payload);
                self.chain.push(record);
                match self.chain.step(&mut self.pump, self.local_slot, sender_of) {
                    Ok(Some(report)) => {
                        Self::absorb_step(
                            (&mut self.fired, &mut self.suppressed),
                            &mut self.paused,
                            &report,
                        );
                        steps.push(report);
                    }
                    Ok(None) => {} // 不可达（push 后必非空——防御面零行）
                    Err(error) => {
                        // 结构化上抛不静默（chain.step 契约）：终态 Failed。
                        self.cursor = group_end;
                        self.state = PlaybackState::Failed {
                            error,
                            frame: self.frames + 1,
                        };
                        return self.finish_report(ts_ms, group_frames, steps);
                    }
                }
            }
            self.cursor = group_end;
            self.groups += 1;
            self.stream_frames += group_frames;
            // 终态判定：止步优先（组内帧已处理）；无止步且流尽=Settled。
            if let Some(stop) = group_stop {
                self.state = PlaybackState::Stopped(stop);
            } else if self.cursor >= self.stream.len() {
                self.state = PlaybackState::Settled;
            }
        }
        self.finish_report(ts_ms, group_frames, steps)
    }

    /// 吸收一步报告：计数器+暂停投影（fired 0x01/0x02——抑制命令不翻转；
    /// 静态形避开与装载组 stream 借用的 self 整体互斥）。
    fn absorb_step(
        (fired, suppressed): (
            &mut BTreeMap<&'static str, u32>,
            &mut BTreeMap<SuppressReason, u32>,
        ),
        paused: &mut bool,
        step: &ChainStepReport,
    ) {
        for event in &step.events {
            match event {
                crate::netcmd::DispatchEvent::Fired(d) => {
                    *fired.entry(d.name).or_insert(0) += 1;
                    match replay_command_toggle(d.subcode) {
                        Some(crate::game_input::ToggleDirection::Pause) => *paused = true,
                        Some(crate::game_input::ToggleDirection::Unpause) => *paused = false,
                        None => {}
                    }
                }
                crate::netcmd::DispatchEvent::Suppressed { reason, .. } => {
                    *suppressed.entry(*reason).or_insert(0) += 1;
                }
            }
        }
    }

    /// journal 收尾（帧序自增+行落档）。
    fn finish_report(
        &mut self,
        ts_ms: i32,
        group_frames: usize,
        steps: Vec<ChainStepReport>,
    ) -> PlaybackFrameReport {
        self.frames += 1;
        let report = PlaybackFrameReport {
            frame: self.frames,
            ts_ms,
            group_frames,
            cursor: self.cursor,
            steps,
            paused: self.paused,
            state_after: self.state.clone(),
        };
        self.journal.push(report.clone());
        report
    }
}
