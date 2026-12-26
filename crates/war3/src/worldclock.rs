//! 世界时钟泵模型——`FUN_6f30ff00` 可执行转录（E-0231 事实D+i 增补汇编定谳）。
//!
//! 对应原版步骤：对局走时后每次帧驱动回调（thunk 0x6f30c8c0：TLS13→env→时间戳）调用的
//! 世界时钟泵——世界时间预算累加（真实增量×速度，cap 4000）、25ms/turn 消耗、每 turn 以
//! 5ms 子步派发 `CNetEventGameTick`（键 0x40090092），空闲补 IdleTick/AsyncIdleTick。
//!
//! 边界（勿越）：
//! - 本模块**不自驱**：时间戳与墙钟都是显式输入，无线程无循环泵；把 `advance` 挂上真实
//!   驱动（E-0231 事实C 的回调链）归集成窗。没有自主世界更新，不构成可玩或真实 Live。
//! - 派发下游（FUN_6f30ada0→FUN_6f3098d0→命令泵）与世界模拟本体（E-0231 未决①）由
//!   [`ClockHost::dispatch`] 承载，本模块只产出事件与状态变更。
//! - 未证语义的原版调用（提供者泵 FUN_6f312490/分块出站冲刷 FUN_6f312a40/速率因子
//!   FUN_6f2877b0·7c0）= host 钩，默认空实现，不猜；状态 5 尾钩 FUN_6f312740(6)
//!   已按 E-0231 事实F 入模（5→6 合法转移恒成立直写）。
//! - 累加分母 [env+0x22b8] 写方未证（E-0231 未决⑨）：原版 `DIV [esi+0x22b8]`
//!   （asm 0x6f310090）无零保护——门开且未暂停时遇 0 即 #DE。本转录不代写不吞错，
//!   持有方（[`crate::world_runtime`]）以前置检查显式拒绝。
//!
//! 落位：lib.rs 正式注册（2026-11-14 运行时班）；持有/推进对象=crate::world_runtime。
//!
//! 证据：E-0231（docs/evidence/e0231.md 事实C/D+增补段；raw e0231i 汇编全量、
//! out-20261112152312-e2219h 伪码全文、e0231i2 常量钉值）；字段域 canon 见 E-0213 面三。

/// 泵体与数据锚（Game.dll 1.27，sha256 e04d1716…）。
#[allow(dead_code)] // 锚表=文档面（lib pub 域无警；保留=tests `#[path]` 双编译消费方零警）
pub mod va {
    /// 世界时钟泵 FUN_6f30ff00（唯一引用站=未定义区 thunk 0x6f30c8c0）。
    pub const FN_CLOCK_PUMP: u32 = 0x6f30ff00;
    /// `CNetEventGameTick::vftable`（汇编直名）。
    pub const VT_GAME_TICK: u32 = 0x6f986aa0;
    /// `CNetEventIdleTick::vftable`。
    pub const VT_IDLE_TICK: u32 = 0x6f986aac;
    /// `CNetEventAsyncIdleTick::vftable`。
    pub const VT_ASYNC_IDLE_TICK: u32 = 0x6f986ab8;
    /// 速度七档表 DAT_6f987f14（字节钉值 {0.25,0.4,2/3,1.0,1.5,2.5,4.0}）。
    pub const SPEED_TABLE: u32 = 0x6f987f14;
    /// 速率表 DAT_6fb69460（int {3,4,5}，索引 [env+0x22a8]，写方 FUN_6f30f6e0 clamp 0..2）。
    pub const RATE_TABLE: u32 = 0x6fb69460;
    /// 绝对值伴随表（double ×2：{0.0, 2^32}——(double)x + (x<0?2^32:0)=|x|）。
    pub const ABS_PARTNER_TABLE: u32 = 0x6f9517c0;
    /// Idle/AsyncIdle 载荷乘子（0.001f=0x3A83126F）。
    pub const PAYLOAD_SCALE: u32 = 0x6f956678;
    /// GameTick 事件 float 载荷的运行期全局（映像初值 0）。
    pub const GAME_TICK_PAYLOAD_GLOBAL: u32 = 0x6fbe56e0;
    /// 墙钟取值 FUN_6f154d30（GetTickCount 包装，E-0216 同族）。
    pub const FN_WALL_NOW: u32 = 0x6f154d30;
}

/// 事件键（会话命令通道键族 0x40090072..81 的对局带延伸，E-0229 §⑥ 邻接）。
#[allow(dead_code)] // 同 va 注
pub mod key {
    /// `CNetEventGameTick`。
    pub const GAME_TICK: u32 = 0x40090092;
    /// `CNetEventIdleTick`。
    pub const IDLE_TICK: u32 = 0x40090093;
    /// `CNetEventAsyncIdleTick`。
    pub const ASYNC_IDLE_TICK: u32 = 0x40090094;
}

/// env/会话状态对象域偏移（E-0231 事实C/D；判据族 canon=E-0213 面三）。
#[allow(dead_code)] // 同 va 注
pub mod field {
    /// 会话状态机（FUN_6f1cd500 setter；`<4` 本泵早退）。
    pub const STATE: u32 = 0x278;
    /// 子状态（==2 且本槽结果 ≥4 → 终局冲刷钩 FUN_6f312a40）。
    pub const SUB_STATE: u32 = 0x614;
    /// 本机槽/在局模式（两读法张力=E-0231 未决⑧；本泵两处消费：自适应速度门==0、状态 6 回充门==1）。
    pub const LOCAL_SLOT: u32 = 0x610;
    /// 暂停旗标（FUN_6f30eb20 异或翻转；==0 才累加预算）。
    pub const PAUSED: u32 = 0x22bc;
    /// 首帧门（非零→本次增量清零并清位）。
    pub const FIRST_FRAME: u32 = 0x2248;
    /// 上次时间戳。
    pub const PREV_TS: u32 = 0x224c;
    /// 世界时间预算（ms，无符号 min 上限 4000）。
    pub const BUDGET: u32 = 0x2250;
    /// 速度档浮速（本泵只写；观测面）。
    pub const SPEED: u32 = 0x22b0;
    /// 速度分子。
    pub const SPEED_NUM: u32 = 0x22b4;
    /// 速度分母。
    pub const SPEED_DEN: u32 = 0x22b8;
    /// 自适应档位分母（==0 → 恒 1.0 档；非零 → 拥塞折算选档）。
    pub const ADAPTIVE: u32 = 0x2258;
    /// 自适应输入 A。
    pub const ADAPT_A: u32 = 0x225c;
    /// 本机命令缓冲（ms 值；每 turn 消耗 25，补给=FUN_6f310f20）。
    pub const CMD_BUFFER: u32 = 0x284;
    /// 速率档索引（写方 FUN_6f30f6e0 clamp 0..2）。
    pub const RATE_IDX: u32 = 0x22a8;
    /// 速率档换算（|速率表[idx]|/5.0；写方 FUN_6f30f6e0，泵不读=观测面）。
    pub const RATE_SCALE: u32 = 0x22ac;
    /// 游戏毫秒计数（+5/子步）。
    pub const GAME_MS: u32 = 0x1c70;
    /// 子计数（+5/子步，>250 减 250）。
    pub const SUB_COUNTER: u32 = 0x22c0;
    /// 派发模式标记（1=GameTick 段、3=Idle 段；E-0210 +0x1c6x 带邻接）。
    pub const DISPATCH_MODE: u32 = 0x1c6c;
}

/// 速度七档表（DAT_6f987f14 字节钉值，位精确）。
pub const SPEED_TABLE: [f32; 7] = [
    f32::from_bits(0x3E80_0000), // 0.25
    f32::from_bits(0x3ECC_CCCD), // 0.4
    f32::from_bits(0x3F2B_851F), // 2/3 ≈ 0.6666667
    f32::from_bits(0x3F80_0000), // 1.0
    f32::from_bits(0x3FC0_0000), // 1.5
    f32::from_bits(0x4020_0000), // 2.5
    f32::from_bits(0x4080_0000), // 4.0
];

/// 速率表（DAT_6fb69460 = int {3,4,5}；每 turn 派发 `表[idx]×因子` 个 5ms 子步）。
pub const RATE_TABLE: [i32; 3] = [3, 4, 5];

/// 预算上限（0xfa0，无符号 min）。
pub const BUDGET_CAP: u32 = 4000;
/// 每 turn 消耗/命令缓冲门槛（0x19）。
pub const TURN_MS: u32 = 25;
/// 子步毫秒。
pub const SUB_MS: i32 = 5;
/// 子计数环宽（0xfa）。
pub const SUB_COUNTER_MOD: u32 = 250;
/// 速度异常时防快进看门狗（0xc8，无符号比较）。
pub const WATCHDOG_MS: u32 = 200;
/// Idle/AsyncIdle 载荷乘子（DAT_6f956678=0.001f）。
pub const PAYLOAD_SCALE: f32 = f32::from_bits(0x3A83_126F);
/// 会话状态机走时门（`[env+0x278] >= PLAYING`；写方=CNetSession::SetGameState
/// FUN_6f312740，E-0231 事实F）。
///
/// **0x1c→PLAYING(4) 来源契约（E-0342 增补 D/R665）**：原版唯一生产上游＝
/// NetClient 全员装载链 `FUN_6f859e60`（全员 `[rec+0x80]&1` 就绪，callers
/// `6f860d70/6f8620e0`）→`FUN_6f850780(1)`→EvtSched 槽 0x18（`6f850ab0`）
/// →`FUN_6f30b8c0`→`FUN_6f30b940(type=0x1c)`→`FUN_6f310900→6f312740(4)`；
/// 与 `[env+0x614]` 子状态流路无关（本地恒 0，见 E-0342 事实 D1/D2）。
/// 误配契约：0x1c 载荷 <4B=ParseError 不回调；kind!=1 不写状态；源态非
/// STATE_3/PAUSING/PAUSED 时 `SetGameState` 拒绝，走时门保持关闭。
pub const STATE_PLAYING: i32 = 4;
/// GAME_STATE_PAUSING（turn 边界由本泵推进为 PAUSED=FUN_6f312740(6)）。
pub const STATE_PAUSING: i32 = 5;
/// GAME_STATE_PAUSED（本机槽==1 时预算回充，不派发）。
pub const STATE_PAUSED: i32 = 6;

/// 时钟泵产出的三事件（vtable/键/种类位与原版事件结构一一对应）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ClockEvent {
    /// `CNetEventGameTick`：每 5ms 子步一发，payload=运行期全局 DAT_6fbe56e0。
    GameTick { payload: f32 },
    /// `CNetEventIdleTick`：turn 环收尾，本趟派发子步毫秒合计→秒（|ms|×0.001f）。
    IdleTick { seconds: f32 },
    /// `CNetEventAsyncIdleTick`：真实帧增量非零时一发（|Δms|×0.001f）。
    AsyncIdleTick { seconds: f32 },
}

impl ClockEvent {
    /// 事件键（事件结构 +0x10 域）。
    pub fn key(self) -> u32 {
        match self {
            ClockEvent::GameTick { .. } => key::GAME_TICK,
            ClockEvent::IdleTick { .. } => key::IDLE_TICK,
            ClockEvent::AsyncIdleTick { .. } => key::ASYNC_IDLE_TICK,
        }
    }
    /// vtable（事件结构 +0 域）。
    pub fn vtable(self) -> u32 {
        match self {
            ClockEvent::GameTick { .. } => va::VT_GAME_TICK,
            ClockEvent::IdleTick { .. } => va::VT_IDLE_TICK,
            ClockEvent::AsyncIdleTick { .. } => va::VT_ASYNC_IDLE_TICK,
        }
    }
    /// 种类位（事件结构 +0x14 域：GameTick=0、Idle=1、AsyncIdle=2）。
    pub fn kind_tag(self) -> i32 {
        match self {
            ClockEvent::GameTick { .. } => 0,
            ClockEvent::IdleTick { .. } => 1,
            ClockEvent::AsyncIdleTick { .. } => 2,
        }
    }
}

/// env/会话状态对象的世界时钟域（字段名=语义，注释=偏移）。
///
/// `Default`＝映像/CRT 零初值；走时需要 `state_0278>=4`（开战提交后写入）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorldClock {
    /// [env+0x278] 会话状态机。
    pub state_0278: i32,
    /// [env+0x614] 子状态（终局冲刷门 ==2）。
    pub sub_state_0614: i32,
    /// [env+0x610] 本机槽/在局模式（两读法张力=E-0231 未决⑧）。
    pub local_slot_0610: i32,
    /// [env+0x22bc] 暂停旗标（==0 走累加）。
    pub paused_22bc: i32,
    /// [env+0x2248] 首帧门。
    pub first_frame_2248: i32,
    /// [env+0x224c] 上次时间戳。
    pub prev_ts_224c: i32,
    /// [env+0x2250] 世界时间预算（ms）。
    pub budget_2250: i32,
    /// [env+0x22b0] 速度档浮速（观测面）。
    pub speed_22b0: f32,
    /// [env+0x22b4] 速度分子。
    pub speed_num_22b4: i32,
    /// [env+0x22b8] 速度分母。
    pub speed_den_22b8: i32,
    /// [env+0x2258] 自适应档位分母。
    pub adaptive_2258: i32,
    /// [env+0x225c] 自适应输入 A。
    pub adapt_a_225c: i32,
    /// [env+0x284] 本机命令缓冲（ms 值）。
    pub cmd_buffer_0284: i32,
    /// [env+0x22a8] 速率档索引。
    pub rate_idx_22a8: i32,
    /// [env+0x22ac] 速率档换算（|速率表[idx]|/5.0；写方 FUN_6f30f6e0，泵不读）。
    pub rate_scale_22ac: f32,
    /// [env+0x1c70] 游戏毫秒计数。
    pub game_ms_1c70: i32,
    /// [env+0x22c0] 子计数（模 250）。
    pub sub_counter_22c0: u32,
    /// [env+0x1c6c] 派发模式标记（1=GameTick 段、3=Idle 段、0=空闲）。
    pub dispatch_mode_1c6c: i32,
    /// [env+0x2ec] 自适应空闲域 A（非零=空闲；asm 0x6f30ffd8 定谳，见 `advance`）。
    pub busy_a_02ec: u32,
    /// [env+0x2f4] 自适应空闲域 B（非零=空闲；同上）。
    pub busy_b_02f4: i32,
    /// [env+0x13fc/0x139c/0x13c4/0x13bc/0x13b8] 五计数和输入（非零→选档支；
    /// 全零且空闲域全零→denom==0 支恒 1.0 档/带符号直传）。
    pub busy_counters: [i32; 5],
}

/// 未证/外域调用的 host 承载。默认实现=空/常值，消费方按证据接线。
#[allow(unused_variables)]
pub trait ClockHost {
    /// FUN_6f30ade0(env, 0)：泵首的记录链走查（E-0219 事实①）。
    fn walk_records(&mut self, clock: &mut WorldClock) {}
    /// 本槽对局结果 `[env + 0x610*0x304 + 0x278]`（终局冲刷门输入；玩家表 stride 0x304
    /// canon=E-0213 面三）。默认 0=门恒关。
    fn slot_result(&mut self, clock: &mut WorldClock) -> i32 {
        0
    }
    /// FUN_6f310f20(env)：命令缓冲补给（体=FUN_6f30ade0(1)→FUN_6f30bac0→FUN_6f30ade0(1)；
    /// 返回 0=无记录可补）。原版语义：缓冲枯竭时 turn 环退出——暂停冻结经此间接达成。
    fn top_up_command_buffer(&mut self, clock: &mut WorldClock) -> bool {
        false
    }
    /// FUN_6f312490(env)：提供者泵（E-0231 F4 定谳：会话活〔tag∉{POOL,NONE}〕→
    /// [env+0x1c78] vt+0x1c，否则 FUN_6f310f50；体已录 raw e0231j）。
    fn provider_pump(&mut self, clock: &mut WorldClock) {}
    /// FUN_6f312a40(env)：分块出站冲刷（E-0231 F4 定谳：[env+0xad4]<5 且
    /// [env+0xacc]<[env+0x628]→≤0x3fd 字节块发送；门=子状态==2 且本槽结果 ≥PLAYING）。
    fn outbound_flush(&mut self, clock: &mut WorldClock) {}
    /// FUN_6f2877b0()!=0 → FUN_6f2877c0() 否则 1（速率因子；两体=薄尾调 FUN_6f282080/6f2874f0，未消费）。
    fn rate_factor(&mut self, clock: &mut WorldClock) -> i32 {
        1
    }
    /// DAT_6fbe56e0：GameTick 事件 float 载荷（运行期全局，映像零）。
    fn game_tick_payload(&self, clock: &WorldClock) -> f32 {
        0.0
    }
    /// FUN_6f154d30：墙钟（GetTickCount 包装），看门狗用；每趟至多两读（起点/校验）。
    fn now_wall(&mut self, clock: &mut WorldClock) -> u32 {
        0
    }
    /// FUN_6f30ada0(env+8, &event)：事件派发（记录链→FUN_6f3098d0→命令泵，E-0219 事实①）。
    fn dispatch(&mut self, clock: &WorldClock, event: ClockEvent);
}

/// 世界时钟泵一次驱动（FUN_6f30ff00(env, ts) 全语义转录；恒返 true=原版返回值）。
///
/// 输入：`ts_ms`=帧驱动时间戳（原版经 thunk 的 FUN_6f14cd40 值，E-0231 事实C）；
/// 状态变更：预算/速度/游戏毫秒/子计数/首帧位/上次时间戳/派发模式；副作用：host 派发。
pub fn advance(clock: &mut WorldClock, host: &mut dyn ClockHost, ts_ms: i32) -> bool {
    host.walk_records(clock);
    if clock.sub_state_0614 == 2 && host.slot_result(clock) >= STATE_PLAYING {
        host.outbound_flush(clock);
    }
    if clock.state_0278 < STATE_PLAYING {
        return true;
    }
    host.provider_pump(clock);

    // 帧增量：首帧门置位时清零并清位（0x6f30ff7e..0x6f30ffa2）。
    let prev = clock.prev_ts_224c;
    clock.prev_ts_224c = ts_ms;
    let delta = if clock.first_frame_2248 != 0 {
        clock.first_frame_2248 = 0;
        0
    } else {
        ts_ms.wrapping_sub(prev)
    };

    // 自适应速度支（本机槽==0 才走；0x6f30ffa6..0x6f31007c）。
    let mut incr = delta;
    if clock.local_slot_0610 == 0 {
        let sum: i32 = clock.busy_counters.iter().sum();
        // 汇编定谳（e0231i 0x6f30ffd8..0x6f310003）：空闲域 A/B 全零（或五计数和≠0）
        // → 选档支；任一空闲域非零且和==0 → 速度 0、增量 0。
        // （勘正：先转录极性反——「使能非零=活跃」不实，全零默认 env 走 1.0 档。）
        let select = (clock.busy_a_02ec == 0 && clock.busy_b_02f4 == 0) || sum != 0;
        if select {
            let denom = clock.adaptive_2258;
            if denom == 0 {
                clock.speed_22b0 = 1.0;
                // incr 保持带符号 delta（汇编 0x6f310072 支无缩放）。
            } else {
                // idx = clamp(((adapt_a + buffer) - budget - trunc(3*denom/2) - delta)/denom + 3, 0, 6)
                let base = clock
                    .adapt_a_225c
                    .wrapping_add(clock.cmd_buffer_0284)
                    .wrapping_sub(clock.budget_2250)
                    .wrapping_sub(denom.wrapping_mul(3) / 2)
                    .wrapping_sub(delta);
                let mut idx = base.wrapping_div(denom).wrapping_add(3);
                if idx < 0 {
                    idx = 0;
                }
                if (idx as u32) >= SPEED_TABLE.len() as u32 {
                    idx = SPEED_TABLE.len() as i32 - 1;
                }
                let speed = SPEED_TABLE[idx as usize];
                clock.speed_22b0 = speed;
                // 汇编定谳（e0231i）：|delta|(double→f32)×speed→ftol 截断。
                incr = (((delta.unsigned_abs() as f64) as f32) * speed) as i32;
            }
        } else {
            clock.speed_22b0 = 0.0;
            incr = 0;
        }
    }

    // 累加（未暂停门；分子×增量/分母，无符号除，EDX 清零形=低 32 位无符号商）。
    if clock.paused_22bc == 0 {
        let prod = clock.speed_num_22b4.wrapping_mul(incr);
        let add = ((prod as u32) / (clock.speed_den_22b8 as u32)) as i32;
        clock.budget_2250 = clock.budget_2250.wrapping_add(add);
    }
    // cap：无符号 min——负预算经此变 4000（原版怪癖，如实转录）。
    clock.budget_2250 = (clock.budget_2250 as u32).min(BUDGET_CAP) as i32;

    let speed_abnormal = 1u32 < clock.speed_num_22b4 as u32;
    let wall_start = if speed_abnormal {
        host.now_wall(clock)
    } else {
        0
    };
    let mut rate_idx = clock.rate_idx_22a8;
    let mut emitted_sub_ms: i32 = 0;

    // turn 环（0x6f3100e7..0x6f31026a）：预算 ≥25 且命令缓冲可补足才走。
    while (clock.budget_2250 as u32) >= TURN_MS {
        if (clock.cmd_buffer_0284 as u32) < TURN_MS {
            loop {
                if !host.top_up_command_buffer(clock) {
                    break;
                }
                rate_idx = clock.rate_idx_22a8;
                if (clock.cmd_buffer_0284 as u32) >= TURN_MS {
                    break;
                }
            }
            if (clock.cmd_buffer_0284 as u32) < TURN_MS {
                break;
            }
        }
        clock.cmd_buffer_0284 = clock.cmd_buffer_0284.wrapping_sub(TURN_MS as i32);
        clock.budget_2250 = clock.budget_2250.wrapping_sub(TURN_MS as i32);

        match clock.state_0278 {
            STATE_PLAYING | STATE_PAUSING => {
                debug_assert!(
                    (0..=RATE_TABLE.len() as i32).contains(&rate_idx),
                    "rate_idx 写方 FUN_6f30f6e0 clamp 0..2（E-0231 事实A 第 12 段）"
                );
                let factor = host.rate_factor(clock);
                let rate = RATE_TABLE[rate_idx.clamp(0, 2) as usize].wrapping_mul(factor);
                clock.dispatch_mode_1c6c = 1;
                if rate != 0 {
                    emitted_sub_ms = emitted_sub_ms.wrapping_add(rate * SUB_MS);
                    let payload = host.game_tick_payload(clock);
                    for _ in 0..rate {
                        clock.game_ms_1c70 = clock.game_ms_1c70.wrapping_add(SUB_MS);
                        host.dispatch(clock, ClockEvent::GameTick { payload });
                        clock.sub_counter_22c0 = clock.sub_counter_22c0.wrapping_add(SUB_MS as u32);
                        if clock.sub_counter_22c0 > SUB_COUNTER_MOD {
                            clock.sub_counter_22c0 -= SUB_COUNTER_MOD;
                        }
                    }
                }
                clock.dispatch_mode_1c6c = 0;
                if clock.state_0278 == STATE_PAUSING {
                    // FUN_6f312740(PAUSED)：5→6 合法转移恒成立，直写（E-0231 F1/F4）。
                    clock.state_0278 = STATE_PAUSED;
                }
            }
            STATE_PAUSED if clock.local_slot_0610 == 1 => {
                // PAUSED 回充：本 turn 净零，环靠命令缓冲枯竭退出（原版形态）。
                clock.budget_2250 = clock.budget_2250.wrapping_add(TURN_MS as i32);
            }
            _ => {}
        }

        if speed_abnormal && host.now_wall(clock).wrapping_sub(wall_start) > WATCHDOG_MS {
            clock.budget_2250 = 0;
        }
    }

    if emitted_sub_ms != 0 {
        clock.dispatch_mode_1c6c = 3;
        let seconds = ((emitted_sub_ms.unsigned_abs() as f64) as f32) * PAYLOAD_SCALE;
        host.dispatch(clock, ClockEvent::IdleTick { seconds });
        clock.dispatch_mode_1c6c = 0;
    }
    if delta != 0 {
        clock.dispatch_mode_1c6c = 3;
        let seconds = ((delta.unsigned_abs() as f64) as f32) * PAYLOAD_SCALE;
        host.dispatch(clock, ClockEvent::AsyncIdleTick { seconds });
        clock.dispatch_mode_1c6c = 0;
    }
    true
}

/// 速率档写方 `FUN_6f30f6e0`（世界启动编排第 12 段 callee；体=e0231a raw）：
/// `idx=min(ECX,2)`（无符号）→ 恒等掩码 `-(idx!=0)&idx`（如实转录，零仍零）→
/// 写 [env+0x22a8]=idx、[env+0x22ac]=|速率表[idx]|/5.0（f64 除后收窄 f32；
/// 绝对值经伴随表 ABS_PARTNER_TABLE 形态）。
pub fn set_rate_tier(clock: &mut WorldClock, ecx: u32) {
    let mut idx = ecx.min(2);
    idx &= u32::from(idx != 0).wrapping_neg(); // -(idx!=0)&idx（恒等，原版形态）
    clock.rate_idx_22a8 = idx as i32;
    let v = RATE_TABLE[idx as usize] as f64;
    let partner = if v < 0.0 { 4294967296.0 } else { 0.0 }; // |v| 的伴随表路径
    clock.rate_scale_22ac = ((v + partner) / 5.0) as f32;
}
