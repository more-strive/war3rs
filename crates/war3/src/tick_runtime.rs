//! 世界 tick 运行时——第一个可观察的 GameTick 消费链（E-0231 写码刀4）。
//!
//! 组合三个已登记模型成一条可审计链：
//! - [`crate::worldclock::advance`]（刀1/3：FUN_6f30ff00 时钟泵——产出
//!   GameTick/IdleTick/AsyncIdleTick，25ms turn/5ms 子步，PAUSING→PAUSED
//!   turn 边界写 env+0x278）；
//! - [`crate::netsession`]（刀3：CNetSession 状态机九站——env+0x278 走时门
//!   的唯一写方 SetGameState FUN_6f312740，暂停/恢复/存档/开跑站）；
//! - 本模块新增的**同一性桥**：E-0213 面三基址链 `env=[[TLS13]+0x10]+8`=
//!   玩家表基址、元素 stride 0x304——**env+0x278/+0x284 即槽 0 记录域**
//!   （E-0210 事实④访问形 `+0x278+player*0x304` 同源）。两模型各持一份
//!   字段副本，本运行时在站写入后 record→clock 落地、turn 尾写后经
//!   `set_game_state` clock→record 回落（原版该写即 FUN_6f312740(6) 本尊，
//!   回落路径=原版调用形状），双向均 journal 落档。
//!
//! # 可审计链（交付边界）
//! `drive(ts)` 输入时间戳 → 时钟泵消耗 turn（命令缓冲 25/25，补给=记录链
//! 推进钩）→ GameTick 5ms 子步派发（命令泵链钩+journal）→ turn 尾状态写
//! （PAUSING→PAUSED）经状态机落回会话记录 → HUD 快照刷新通知。journal
//! 逐条单调 seq 落档；测试断言「会话状态确实变化」，不止事件计数。
//!
//! # 下游消费者（刀6 接线，E-0231 事实G）
//! 三事件在 handler 注册面（`FUN_6f3551a0` 站，`register_tick_handlers`
//! 显式注册）之后进各自下游：GameTick → 定时器管理器域登记（收窄 Pending，
//! 族对业务不实现）；Idle/AsyncIdle → CGameUI 闲置累加器域（Closed，
//! [`TickConsumers`]）。门读数（CGameUI 在场/管理器位）经 WorldTickHost
//! 显式供给，默认关=未注册/缺席时零 journal 边（既有审计序不变）。
//! **订阅极性（E-0342 增补 B1）**：ECX!=0 注册只在 0x4009007f 一次性回调
//! `FUN_6f284b10/6f284c60`；ECX==0 注销在 `FUN_6f1c1f20`（开战提交内/拆除）
//! 与 `FUN_6f1c2a10`（终止提交）。产品未承载 0x4009007f 通道与两提交映射，
//! 注册/注销保持显式动作，禁止把 0x1c 到达/帧开始/暂停命令/世界初始化成功
//! 当作注册。
//!
//! # 边界（勿越）
//! - 不自驱：时间戳显式输入（原版驱动=事实C 回调链，归集成窗接线）。
//! - Pending/Unsupported 消费项见 [`crate::world_events`]（世界模拟本体=
//!   未决①；单位移动/寻路/战斗伤害/AI 无证据不实现）——Pending 项无
//!   可执行钩子，防空钩伪装消费。
//! - HUD 快照刷新通知=宿主契约（原版 HUD 刷新在渲染分链独立，E-0231
//!   事实E）——本钩非原版语义断言，接线归集成窗。
//! - 速度分子/分母（env+0x22b4/0x22b8）写方未证：宿主须在走时前初始化
//!   （den=0 时累加式除零=原版同样异常路径，本模型不静默兜底）。
//! - 命令缓冲信用（每次补给步的增量）=记录链到达节奏，引擎外域：由
//!   [`WorldTickHost::command_chain_step`] 供给，本运行时不猜数值。
//! - PAUSED 态本机槽==1 时 turn 净零回充，环靠命令缓冲枯竭退出（原版
//!   形态）——宿主信用供给须有限，否则 turn 环不退（如实转录）。
//!
//! 落位：lib.rs 正式注册（刀5 集成）；驱动接缝=crate::world_entry。

use crate::netsession;
use crate::tick_consumers::{self, TickConsumers};
use crate::world_events;
use crate::worldclock::{self, ClockEvent, ClockHost, WorldClock, STATE_PLAYING};

/// 暂停旗标层锚（与状态机并行的另一层，E-0213 面二）。
#[allow(dead_code)] // 锚表=文档面
pub mod va {
    /// `FUN_6f30eb20`：`[env+0x22bc] = ([env+0x22bc]==0)` 异或形翻转。
    pub const FN_FLIP_PAUSE_FLAG: u32 = 0x6f30eb20;
    /// `FUN_6f30e3c0`：暂停旗标读取（门联动消费站）。
    pub const FN_READ_PAUSE_FLAG: u32 = 0x6f30e3c0;
}

/// JASS 会话挂点（登记面；E-0231 事实A 第 11 段双回调）。
///
/// **v..ad 勘正（四问②）**：双回调**非 tick 执行站**——回调 A=句柄 id 引用
/// 计数监视（表 [ctx+0x19c]）、回调 B=名查→[域+0x254]=值+[域+0x24c]=0x80268
/// →vt 槽4 虚调；调用方=解释器 FUN_6f7f1a20 case 0x11/0x12（**全局变量/数组
/// 写监视**）。**af..ai 配对定谳**：0x80268=GameState 事件固定键（订阅带
/// FUN_6f25c6f0←TriggerRegisterGameStateEvent native 0x6f1f9650〔193 号〕）
/// ——回调 B 激发→GameStateEvent 订阅族消费（与 TimerEvent 0x80204 同构）。
/// JASS tick 执行链=定时器域（TimerStart 双通道注册→四族→族1 fire vt 槽3→
/// 分发站，事实K），与本回调对分立——挂点登记语义不变。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScriptHook {
    /// 会话建立体 FUN_6f7e3200。
    pub session_va: u32,
    /// 回调 A FUN_6f2698b0（写监视：句柄 id 引用计数 ±）。
    pub callback_a_va: u32,
    /// 回调 B FUN_6f269860（写监视：名查→域写+vt 槽4）。
    pub callback_b_va: u32,
}

/// JASS 会话挂点 canon（单一源=world_events::va）。
pub const JASS_SESSION_HOOK: ScriptHook = ScriptHook {
    session_va: world_events::va::FN_JASS_SESSION,
    callback_a_va: world_events::va::FN_JASS_CB_A,
    callback_b_va: world_events::va::FN_JASS_CB_B,
};

/// HUD 快照刷新通知的当帧成因（宿主契约面；见模块头边界注记）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HudRefreshCause {
    /// 本帧派发的 GameTick 子步数。
    pub game_ticks: u32,
    /// 本帧是否派发 IdleTick。
    pub idle_tick: bool,
    /// 本帧是否派发 AsyncIdleTick。
    pub async_idle: bool,
}

/// 一次 GameTick 子步的**真实脚本执行**摘要（执行域车道在场时逐子步落档；
/// E-0231 事实G/J/K 执行链——门→四步→族1 fire→分发站→点火→动作环→JASS
/// 帧栈。执行域本体=[`crate::script_runtime::tick_exec::TickExecDomain`]，
/// 由宿主车道供给；本运行时不依赖其类型——journal 只承载摘要；**逐 fire
/// 明细与触发器事件逐边 journal=执行域侧**（`TickExecCore::trigger_journal`
/// ——注册/监听/fire/分发站/动作环单调 seq+回放面，刀16））。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ScriptTickSummary {
    /// 族1 fire 总数（JASS 面）。
    pub family1_fires: u32,
    /// 族2/3/4 fire 数（非 JASS 面——族2/3=执行位边＋委托登记零执行、族4=
    /// 变更旗位图分发真执行已接线〔GAME-TICK-W R226〕）。
    pub other_family_fires: u32,
    /// 触发器通路 fire 数（分发站 FUN_6f27b0b0 实走）。
    pub trigger_fires: u32,
    /// TimerStart 通路 fire 数（handlerFunc 直执行——E-0231 事实K 未决⑨）。
    pub timer_fires: u32,
    /// 动作环执行条数（进入字→帧栈执行）。
    pub actions_run: u32,
    /// 动作执行结构化失败数（VmError——含 `NativeUnsupported` 禁静默槽与
    /// P②/P③ 条件评估停）。
    pub action_errors: u32,
}

/// journal 行（可审计链载体；seq 单调）。
#[derive(Debug, Clone, PartialEq)]
pub struct JournalEntry {
    pub seq: u32,
    pub op: JournalOp,
}

/// journal 操作面（每条=一个可观察边）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum JournalOp {
    /// drive 入口快照（ts/状态/预算/缓冲）。
    DriveIn {
        ts: i32,
        state: i32,
        budget: i32,
        buffer: i32,
    },
    /// 走时门未开（state<PLAYING，本帧时钟早退）。
    GateClosed { state: i32 },
    /// 会话站调用（VA/名/前后状态；before==after=站内拒绝或空过）。
    Station {
        va: u32,
        name: &'static str,
        before: i32,
        after: i32,
    },
    /// 暂停旗标翻转（FUN_6f30eb20 形）。
    PauseFlagFlip { before: i32, after: i32 },
    /// 命令缓冲补给一步（FUN_6f310f20 记录链推进，信用=宿主供给）。
    BufferTopUp { credit: i32, buffer_after: i32 },
    /// 补给枯竭（记录链无记录可补=实际冻结通路，E-0231 增补段）。
    BufferDepleted,
    /// 事件经 FUN_6f30ada0 入记录链派发。
    EventDispatched { event: ClockEvent },
    /// GameTick 下游命令泵链通知（FUN_6f3098d0→FUN_6f310c80→FUN_6f3086a0）。
    CommandPumpFrame { event: ClockEvent },
    /// turn 尾状态写回落（clock→record 经 SetGameState；PAUSING→PAUSED）。
    StateWriteTurnTail { from: i32, to: i32 },
    /// 回落被状态机拒绝（模型误用；clock 拉回 record 保单源）。
    StateMirrorConflict { clock: i32, record: i32 },
    /// HUD 快照刷新通知（每 drive 一发；宿主契约）。
    HudRefresh { cause: HudRefreshCause },
    /// JASS 会话挂点登记（不执行；执行面=Pending）。
    ScriptHookRegistered { session_va: u32 },
    /// 三键 handler 注册站 FUN_6f3551a0（E-0231 事实G；会话生命周期侧显式动作）。
    HandlersRegistered { station_va: u32 },
    /// 三键 handler 注销站（同站 ECX==0 支）。
    HandlersUnregistered { station_va: u32 },
    /// 事件进 handler 链（注册面单一源=tick_consumers::THREE_KEY_HANDLERS）。
    HandlerChain { handler_va: u32, key: u32 },
    /// IdleTick 下游（CGameUI+0x238 累加+二跳门读数；事实G idle-observers）。
    IdleDownstream { secs_238: f32, second_hop: bool },
    /// AsyncIdleTick 下游（+0x23c/+0x384 累加+3s 周期+到期批处理门；事实G）。
    AsyncDownstream {
        secs_23c: f32,
        accum_384: f32,
        three_sec_cb: bool,
        expiry_batch: bool,
    },
    /// GameTick 下游定时器管理器域登记（链全通至四步；族对业务=Pending
    /// 不实现——只记门放行/拦截，E-0231 事实G+raw u）。
    TimerDomainTap { gate_open: bool },
    /// GameTick 下游**真实脚本执行**（执行域车道在场；定时器管理器域由执行
    /// 域单一推进——单例纪律，本运行时形状域不双步。摘要面=[
    /// `ScriptTickSummary`]；逐 fire 明细=车道侧 TickExecReport）。
    ScriptTick { summary: ScriptTickSummary },
    /// 定时器域 fire（事实J fire 体四变体形状；族1 回调=分发站调用形状
    /// ——trigger 评估不实现）。
    TimerFired {
        family: u8,
        rearmed: bool,
        freed_to_freelist: bool,
        dispatch_station_shape: bool,
    },
    /// 观察者→站分发体路由（FUN_6f354240 形状级，E-0231 事实L 解禁；执行面=
    /// world_entry 帧尾，见彼模块头偏移注记）。`body_ran`=CGameUI 在场门；
    /// `proceed`=判定支放行（false=拒绝支零写面）；`state_*`=站前后 GAME_STATE。
    ObserverDispatch {
        subcode: u8,
        sender: u8,
        body_ran: bool,
        proceed: bool,
        judgment: i32,
        station_called: bool,
        station_accepted: bool,
        state_before: i32,
        state_after: i32,
    },
    /// Save 观察者臂路由（FUN_6f251820 形状级，E-0231 事实L+e0231ad；
    /// `save_pause_ret`=存档暂停站返回 was_paused，`fallback`=(ret==0∧
    /// CGameUI 在场) 的分发体 (1,0xff,1,0,0) UI 本地回退）。
    ObserverSaveArm {
        sender: u8,
        proceed: bool,
        save_pause_ret: i32,
        fallback_ui_pause: bool,
        timer_emission: bool,
        session_gate_104: bool,
        sender_bookkeeping: bool,
        state_before: i32,
        state_after: i32,
    },
    /// 存档完成站（FUN_6f30b460；FUN_6f310c80 预算支归零触发，E-0231
    /// 事实 raw e2219f——`trigger_slot`=泵驱动 param_2 槽位，站体=slot 0
    /// 本机记录约定；CNetEventSaveComplete 0x40090096 经 host 钩派发）。
    SaveCompleteStation {
        trigger_slot: u8,
        state_before: i32,
        state_after: i32,
    },
}

// ── 子模块注记：WorldTickHost 宿主契约 trait 成文件（显式 `#[path]`：`tick_runtime_e0231` 套件以 `#[path]` 双编译本模块）；脚本挂点/journal 类型、TickRuntime 泵与两桥留根 ──
#[path = "tick_runtime/host.rs"]
mod host;

pub use host::*;
/// 世界 tick 运行时（env 时钟域 + 槽 0 会话记录 + 下游消费者 + journal）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TickRuntime {
    /// env 世界时钟域（E-0231 事实D 字段）。
    pub clock: WorldClock,
    /// 槽 0 会话记录（E-0231 事实F；env 基=玩家表基→记录域即 env 域）。
    pub record: netsession::SessionRecord,
    /// JASS 会话挂点（登记面；执行=Pending 不承载）。
    pub script_hook: Option<ScriptHook>,
    /// 三事件下游消费者（E-0231 事实G；默认未注册——注册站=显式动作）。
    pub consumers: TickConsumers,
    /// 可审计 journal（seq 单调）。
    journal: Vec<JournalEntry>,
}

impl TickRuntime {
    pub fn new() -> Self {
        Self::default()
    }

    /// 三键 handler 注册站 `FUN_6f3551a0`（ECX!=0 支：三连 FUN_6f30ed20；
    /// 0x40090092/93/94 ↔ 0x6f34d430/6f34d440/6f34d3d0）。
    ///
    /// 原版注册仅 `FUN_6f284b10`/`FUN_6f284c60`（0x4009007f 一次性回调在
    /// 自注销、事件门、会话复位之后 ECX=1；E-0342 增补 B1）。产品未承载
    /// 0x4009007f 通道，本面=显式动作；重复调用逐次落档（保留重复安装语义，
    /// 三键表单一源不产生重复 handler）。
    pub fn register_tick_handlers(&mut self) {
        self.consumers.handlers_registered = true;
        push(
            &mut self.journal,
            JournalOp::HandlersRegistered {
                station_va: tick_consumers::va::FN_HANDLER_STATION,
            },
        );
    }

    /// 三键 handler 注销站（同站 ECX==0 支：FUN_6f30f9a0×3）。
    /// 原版注销=`FUN_6f1c1f20`（开战提交 `FUN_6f1c2330` 内/拆除 `FUN_6f1c1cb0`）
    /// 与 `FUN_6f1c2a10`（终止提交）；重复调用逐次落档。
    pub fn unregister_tick_handlers(&mut self) {
        self.consumers.handlers_registered = false;
        push(
            &mut self.journal,
            JournalOp::HandlersUnregistered {
                station_va: tick_consumers::va::FN_HANDLER_STATION,
            },
        );
    }

    /// 事件派发入记录链（FUN_6f30ada0 形）+ 下游 handler 链（事实G；注册面
    /// 单一源=tick_consumers::THREE_KEY_HANDLERS）：
    /// - GameTick → 命令泵链通知（既有）+ 定时器管理器域登记（门读数供给；
    ///   族对业务=Pending 不实现）；
    /// - Idle/AsyncIdle → CGameUI 闲置累加器域（Closed；门读数供给）。
    fn dispatch_event(
        host: &mut dyn WorldTickHost,
        journal: &mut Vec<JournalEntry>,
        consumers: &mut TickConsumers,
        event: ClockEvent,
        game_ms: i32,
    ) {
        push(journal, JournalOp::EventDispatched { event });
        let key = event.key();
        if let Some(handler_va) = consumers.handler_for(key) {
            push(journal, JournalOp::HandlerChain { handler_va, key });
            match event {
                ClockEvent::GameTick { .. } => {
                    // GameTick handler 桩 FUN_6f34d430→FUN_6f02efc0 门→四步
                    // （门读数单一：tap 先行，两车道共用）。
                    let tap = consumers.timer_tap.on_game_tick(host.timer_gate_38());
                    push(
                        journal,
                        JournalOp::TimerDomainTap {
                            gate_open: tap.gate_open,
                        },
                    );
                    if tap.gate_open {
                        // 读数供给（暂停位/值源）——两车道同源。
                        let paused = host.timer_pause_bit_04c();
                        let now = host.timer_game_tick_now(game_ms);
                        if let Some(summary) = host.script_game_tick(paused, now) {
                            // 执行域车道（E-0231 事实G/J/K 执行链）：定时器
                            // 管理器域由执行域单一推进（DAT_6fbb82bc 单例纪律
                            // ——形状域不双步）；journal 只承载摘要，逐 fire
                            // 明细=车道侧 TickExecReport。
                            push(journal, JournalOp::ScriptTick { summary });
                        } else {
                            // 形状车道（无执行域）：四族步进+fire 形状记账
                            // （事实J 步进体同形；默认读数=空转零 fire）。
                            for family in 0..4usize {
                                let report =
                                    consumers.timer_domain.step_family(family, paused, now);
                                for f in report.fired {
                                    // 使能门拦截（callback=None）=零可观察 fire，不落边。
                                    if let Some(cb) = f.callback {
                                        push(
                                            journal,
                                            JournalOp::TimerFired {
                                                family: family as u8,
                                                rearmed: f.rearmed,
                                                freed_to_freelist: f.freed_to_freelist,
                                                dispatch_station_shape: cb
                                                    == tick_consumers::FamilyCallback::DispatchStation,
                                            },
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
                ClockEvent::IdleTick { seconds } => {
                    if host.cgameui_present() {
                        let r = consumers
                            .idle_ui
                            .on_idle_tick(seconds, host.idle_second_hop_armed());
                        push(
                            journal,
                            JournalOp::IdleDownstream {
                                secs_238: r.idle_secs_238,
                                second_hop: r.second_hop,
                            },
                        );
                    }
                }
                ClockEvent::AsyncIdleTick { seconds } => {
                    if host.cgameui_present() {
                        let batch_open = host.cgameui_258_zero() && host.timer_batch_gate_3c();
                        // 运动到期批处理（FUN_6f02eef0）：门开即驱动（与
                        // 闲置累加的体内相对序未证——产品取累加后驱动）。
                        if batch_open {
                            host.motion_due_batch(seconds);
                        }
                        let r = consumers.idle_ui.on_async_idle(
                            seconds,
                            batch_open,
                            host.game_word_028(),
                        );
                        push(
                            journal,
                            JournalOp::AsyncDownstream {
                                secs_23c: r.async_secs_23c,
                                accum_384: r.period_accum_384,
                                three_sec_cb: r.three_sec_callback,
                                expiry_batch: r.timer_expiry_batch,
                            },
                        );
                    }
                }
            }
        }
        if matches!(event, ClockEvent::GameTick { .. }) {
            host.command_pump(event);
            push(journal, JournalOp::CommandPumpFrame { event });
        }
    }

    /// 一次帧驱动：ts 输入 → 时钟泵 → turn 尾状态回落 → HUD 刷新通知。
    ///
    /// 返回本帧报告。走时门未开（state<PLAYING）时时钟早退但通知照发
    /// （HUD 刷新=每帧契约，非走时门函数）。
    pub fn drive(&mut self, host: &mut dyn WorldTickHost, ts_ms: i32) -> DriveReport {
        push(
            &mut self.journal,
            JournalOp::DriveIn {
                ts: ts_ms,
                state: self.record.state_0278,
                budget: self.clock.budget_2250,
                buffer: self.record.cmd_buffer_0284,
            },
        );
        // 同一性桥（record→clock）：站写入落地 env 域。
        self.clock.state_0278 = self.record.state_0278;
        self.clock.cmd_buffer_0284 = self.record.cmd_buffer_0284;
        let gate_open = self.clock.state_0278 >= STATE_PLAYING;
        if !gate_open {
            push(
                &mut self.journal,
                JournalOp::GateClosed {
                    state: self.clock.state_0278,
                },
            );
        }

        let (cause_parts, top_up_grants) = {
            let TickRuntime {
                clock,
                journal,
                consumers,
                ..
            } = self;
            let mut bridge = ClockBridge {
                host: &mut *host,
                journal,
                consumers,
                cause: HudRefreshCause::default(),
                top_up_grants: 0,
            };
            worldclock::advance(clock, &mut bridge, ts_ms);
            (bridge.cause, bridge.top_up_grants)
        };
        let HudRefreshCause {
            game_ticks,
            idle_tick,
            async_idle,
        } = cause_parts;

        // 同一性桥（clock→record）：turn 尾状态写经状态机回落（原版=泵内
        // 直调 FUN_6f312740(6)，本路径=同一调用形状）。
        if self.clock.state_0278 != self.record.state_0278 {
            let from = self.record.state_0278;
            let to = self.clock.state_0278;
            let mut sbridge = SessionBridge { host };
            if netsession::set_game_state(&mut self.record, &mut sbridge, to) {
                push(
                    &mut self.journal,
                    JournalOp::StateWriteTurnTail { from, to },
                );
            } else {
                push(
                    &mut self.journal,
                    JournalOp::StateMirrorConflict {
                        clock: self.clock.state_0278,
                        record: self.record.state_0278,
                    },
                );
                self.clock.state_0278 = self.record.state_0278;
            }
        }
        self.record.cmd_buffer_0284 = self.clock.cmd_buffer_0284;

        let cause = HudRefreshCause {
            game_ticks,
            idle_tick,
            async_idle,
        };
        host.hud_refresh(cause);
        push(&mut self.journal, JournalOp::HudRefresh { cause });
        DriveReport {
            gate_open,
            cause,
            top_up_grants,
        }
    }

    // ── 会话站（包装 netsession；站后镜像落地 env 门并 journal） ──────

    /// 加入站 FUN_6f3107d0/6f310870（双形；E-0231 F3）。
    pub fn join(
        &mut self,
        host: &mut dyn WorldTickHost,
        event_kind: i32,
        full: bool,
        descriptor: &[u32; netsession::DESCRIPTOR_DWORDS],
        net_a: u8,
        net_b: u32,
    ) -> bool {
        self.station(host, netsession::va::FN_JOIN_FULL, "join", |rec, s| {
            netsession::join(rec, s, event_kind, full, descriptor, net_a, net_b)
        })
    }

    /// 状态 3 站 FUN_6f310990。
    pub fn on_event_state3(&mut self, host: &mut dyn WorldTickHost, event_kind: i32) -> bool {
        self.station(host, netsession::va::FN_EVENT_STATE3, "state3", |rec, s| {
            netsession::on_event_state3(rec, s, event_kind)
        })
    }

    /// 开跑站 FUN_6f310900（回调 kind==1 置 PLAYING=走时门打开；E-0231 F3）。
    pub fn on_event_playing(&mut self, host: &mut dyn WorldTickHost, event_kind: i32) -> bool {
        self.station(
            host,
            netsession::va::FN_EVENT_PLAYING,
            "playing",
            |rec, s| netsession::on_event_playing(rec, s, event_kind),
        )
    }

    /// 暂停站 FUN_6f30d880（→PAUSING；turn 边界由时钟泵推进 PAUSED）。
    pub fn pause_request(&mut self, host: &mut dyn WorldTickHost, who: u8, count: bool) -> bool {
        self.station(host, netsession::va::FN_PAUSE, "pause", |rec, s| {
            netsession::pause_request(rec, s, who, count)
        })
    }

    /// 恢复站 FUN_6f30d910（存档预算非零挡恢复）。
    pub fn unpause(&mut self, host: &mut dyn WorldTickHost) -> bool {
        self.station(host, netsession::va::FN_UNPAUSE, "unpause", |rec, s| {
            netsession::unpause(rec, s)
        })
    }

    /// 存档暂停站 FUN_6f30ef30（预算 8000ms+恢复旗）。
    pub fn save_pause(&mut self, host: &mut dyn WorldTickHost, who: u8) -> i32 {
        let before = self.record.state_0278;
        let out = self.station_raw(host, |rec, s| netsession::save_pause(rec, s, who));
        self.finish_station(netsession::va::FN_SAVE_PAUSE, "save_pause", before);
        out
    }

    /// 存档完成站 FUN_6f30b460（派发 CNetEventSaveComplete）。
    pub fn save_complete(&mut self, host: &mut dyn WorldTickHost, slot: i32, param: u32) {
        let before = self.record.state_0278;
        self.station_raw(host, |rec, s| {
            netsession::save_complete(rec, s, slot, param)
        });
        self.finish_station(netsession::va::FN_SAVE_COMPLETE, "save_complete", before);
    }

    /// 记录复位站 FUN_6f311d30（→NONE）。
    pub fn reset(&mut self, host: &mut dyn WorldTickHost) {
        let before = self.record.state_0278;
        self.station_raw(host, |rec, s| netsession::reset(rec, s));
        self.finish_station(netsession::va::FN_RESET, "reset", before);
    }

    fn station(
        &mut self,
        host: &mut dyn WorldTickHost,
        va: u32,
        name: &'static str,
        f: impl FnOnce(&mut netsession::SessionRecord, &mut dyn netsession::SessionHost) -> bool,
    ) -> bool {
        let before = self.record.state_0278;
        let out = self.station_raw(host, f);
        self.finish_station(va, name, before);
        out
    }

    fn station_raw<R>(
        &mut self,
        host: &mut dyn WorldTickHost,
        f: impl FnOnce(&mut netsession::SessionRecord, &mut dyn netsession::SessionHost) -> R,
    ) -> R {
        let mut sbridge = SessionBridge { host };
        f(&mut self.record, &mut sbridge)
    }

    /// 站后收口：journal + 镜像落地 env 门（env 域=记录域同一性）。
    fn finish_station(&mut self, va: u32, name: &'static str, before: i32) {
        let after = self.record.state_0278;
        push(
            &mut self.journal,
            JournalOp::Station {
                va,
                name,
                before,
                after,
            },
        );
        self.clock.state_0278 = after;
    }

    // ── 暂停旗标层（与状态机并行的另一层，E-0213 面二/E-0231 勘正③） ──

    /// FUN_6f30eb20：`[env+0x22bc] = ([env+0x22bc]==0)` 异或形翻转（单副本
    /// 自读自翻——独立持有 TickRuntime 时的原版调用形状）。
    pub fn flip_pause_flag(&mut self) {
        let before = self.clock.paused_22bc;
        self.clock.paused_22bc = i32::from(before == 0);
        push(
            &mut self.journal,
            JournalOp::PauseFlagFlip {
                before,
                after: self.clock.paused_22bc,
            },
        );
    }

    /// 链级直供形（[`crate::world_entry::WorldEntryChain`] 用）：翻转值由
    /// **持久源**（world.clock——链的帧间持有副本）计算。链内本对象的
    /// clock 副本是 `drive_tick` 帧内草稿（入口被持久源对齐覆盖），草稿
    /// 滞后于持久源时直读本副本翻转会得出错误极性；本形落 journal+草稿
    /// 对齐，极性恒以持久源为准。
    pub fn apply_pause_flag(&mut self, before: i32, after: i32) {
        self.clock.paused_22bc = after;
        push(
            &mut self.journal,
            JournalOp::PauseFlagFlip { before, after },
        );
    }

    /// 暂停旗标查询（FUN_6f30e3c0 对应面）。
    pub fn pause_flag(&self) -> i32 {
        self.clock.paused_22bc
    }

    // ── JASS 会话挂点登记（不执行；执行面=Pending） ──────────────────

    /// 登记挂点（重复登记=后到覆盖；journal 落档）。
    pub fn set_script_hook(&mut self, hook: ScriptHook) {
        self.script_hook = Some(hook);
        push(
            &mut self.journal,
            JournalOp::ScriptHookRegistered {
                session_va: hook.session_va,
            },
        );
    }

    /// Save 观察者臂路由落档（FUN_6f251820 形状级；纯 journal 追加——
    /// 状态写由执行面〔world_entry〕承载：save_pause 站+game.timer_03e8 清零）。
    #[allow(clippy::too_many_arguments)]
    pub fn note_observer_save_arm(
        &mut self,
        sender: u8,
        proceed: bool,
        save_pause_ret: i32,
        fallback_ui_pause: bool,
        timer_emission: bool,
        session_gate_104: bool,
        sender_bookkeeping: bool,
        state_before: i32,
        state_after: i32,
    ) {
        push(
            &mut self.journal,
            JournalOp::ObserverSaveArm {
                sender,
                proceed,
                save_pause_ret,
                fallback_ui_pause,
                timer_emission,
                session_gate_104,
                sender_bookkeeping,
                state_before,
                state_after,
            },
        );
    }

    /// 观察者→站分发体路由落档（E-0231 事实L 解禁；纯 journal 追加——
    /// 状态写由执行面〔world_entry〕经 SessionRuntime 承载，本对象不复制）。
    #[allow(clippy::too_many_arguments)]
    pub fn note_observer_dispatch(
        &mut self,
        subcode: u8,
        sender: u8,
        body_ran: bool,
        proceed: bool,
        judgment: i32,
        station_called: bool,
        station_accepted: bool,
        state_before: i32,
        state_after: i32,
    ) {
        push(
            &mut self.journal,
            JournalOp::ObserverDispatch {
                subcode,
                sender,
                body_ran,
                proceed,
                judgment,
                station_called,
                station_accepted,
                state_before,
                state_after,
            },
        );
    }

    /// 存档完成站落档（FUN_6f30b460；预算支归零触发面=world_entry 帧尾
    /// 排空——纯 journal 追加，站体状态写由执行面经 SessionRuntime 承载，
    /// 本对象不复制；CNetEventSaveComplete 派发=host `dispatch_save_complete`
    /// 钩，宿主自行记账）。
    pub fn note_save_complete(&mut self, trigger_slot: u8, state_before: i32, state_after: i32) {
        push(
            &mut self.journal,
            JournalOp::SaveCompleteStation {
                trigger_slot,
                state_before,
                state_after,
            },
        );
    }

    // ── 观测面 ──────────────────────────────────────────────────────

    /// 不变量：两份状态/缓冲副本一致（公共操作后恒成立）。
    pub fn states_agree(&self) -> bool {
        self.clock.state_0278 == self.record.state_0278
            && self.clock.cmd_buffer_0284 == self.record.cmd_buffer_0284
    }

    /// journal 只读视图。
    pub fn journal(&self) -> &[JournalEntry] {
        &self.journal
    }

    /// 清空 journal（长跑压面用；状态域不动）。
    pub fn clear_journal(&mut self) {
        self.journal.clear();
    }
}

/// 一次 drive 的报告。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DriveReport {
    /// 走时门是否开启（入口状态 ≥PLAYING）。
    pub gate_open: bool,
    /// 本帧事件成因。
    pub cause: HudRefreshCause,
    /// 补给步发放次数（FUN_6f310f20 成功步）。
    pub top_up_grants: u32,
}

fn push(journal: &mut Vec<JournalEntry>, op: JournalOp) {
    let seq = journal.len() as u32 + 1;
    journal.push(JournalEntry { seq, op });
}

/// ClockHost 桥：把时钟泵外域调用路由到 WorldTickHost 并记 journal（缓冲
/// 单域写 clock 副本，record 由 drive 收口回落；三事件派发同时路由进下游
/// 消费者=tick_consumers 事实G 链）。
struct ClockBridge<'a> {
    host: &'a mut dyn WorldTickHost,
    journal: &'a mut Vec<JournalEntry>,
    consumers: &'a mut TickConsumers,
    cause: HudRefreshCause,
    top_up_grants: u32,
}

impl ClockHost for ClockBridge<'_> {
    fn walk_records(&mut self, _clock: &mut WorldClock) {
        self.host.record_walk();
    }
    fn slot_result(&mut self, _clock: &mut WorldClock) -> i32 {
        self.host.slot_result()
    }
    fn top_up_command_buffer(&mut self, clock: &mut WorldClock) -> bool {
        match self.host.command_chain_step() {
            Some(credit) => {
                // FUN_6f310f20 补 [env+0x284]——单域：turn 消耗发生在 clock 副本
                // （advance 内直减），补给同写 clock；record 副本由 drive 收口
                // 统一回落（同一性桥两个同步点，勿在补给处累加 record）。
                clock.cmd_buffer_0284 = clock.cmd_buffer_0284.wrapping_add(credit);
                self.top_up_grants += 1;
                push(
                    self.journal,
                    JournalOp::BufferTopUp {
                        credit,
                        buffer_after: clock.cmd_buffer_0284,
                    },
                );
                true
            }
            None => {
                push(self.journal, JournalOp::BufferDepleted);
                false
            }
        }
    }
    fn provider_pump(&mut self, _clock: &mut WorldClock) {
        self.host.provider_pump();
    }
    fn outbound_flush(&mut self, _clock: &mut WorldClock) {
        self.host.outbound_flush();
    }
    fn rate_factor(&mut self, _clock: &mut WorldClock) -> i32 {
        self.host.rate_factor()
    }
    fn game_tick_payload(&self, _clock: &WorldClock) -> f32 {
        self.host.game_tick_payload()
    }
    fn now_wall(&mut self, _clock: &mut WorldClock) -> u32 {
        self.host.now_wall()
    }
    fn dispatch(&mut self, clock: &WorldClock, event: ClockEvent) {
        match event {
            ClockEvent::GameTick { .. } => self.cause.game_ticks += 1,
            ClockEvent::IdleTick { .. } => self.cause.idle_tick = true,
            ClockEvent::AsyncIdleTick { .. } => self.cause.async_idle = true,
        }
        TickRuntime::dispatch_event(
            self.host,
            self.journal,
            self.consumers,
            event,
            clock.game_ms_1c70,
        );
    }
}

/// SessionHost 桥：会话站外域调用路由到 WorldTickHost。
struct SessionBridge<'a> {
    host: &'a mut dyn WorldTickHost,
}

impl netsession::SessionHost for SessionBridge<'_> {
    fn can_pause(&mut self, who: u8) -> bool {
        self.host.can_pause(who)
    }
    fn bump_pause_counter(&mut self, who: u8) {
        self.host.bump_pause_counter(who);
    }
    fn net_slot(&mut self, a: u8, b: u32) -> u8 {
        self.host.net_slot(a, b)
    }
    fn state3_prelude(&mut self) {
        self.host.state3_prelude();
    }
    fn clear_pending_arrays(&mut self) {
        self.host.clear_pending_arrays();
    }
    fn dispatch_save_complete(&mut self, slot: i32, param: u32, resumed: i32) {
        self.host.dispatch_save_complete(slot, param, resumed);
    }
    fn reject_log(&mut self, from: i32, to: i32) {
        self.host.reject_log(from, to);
    }
    fn event_else(&mut self) {
        self.host.event_else();
    }
    fn reset_tail(&mut self) {
        self.host.reset_tail();
    }
}
