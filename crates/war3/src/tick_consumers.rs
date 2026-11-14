//! 三事件下游消费者——E-0231 事实G（取证班 2026-11-14 l-u）登记面的可执行
//! 消费模型（写码刀6，纯消费零新取证）。
//!
//! 事实G 定谳的三条下游链（全 .text 三键立即数扫描闭合——消费面仅此一组
//! handler，无第二注册）：
//!
//! - **注册/注销站 `FUN_6f3551a0`**（asm 定谳）：ECX!=0 注册支=三连通道注册
//!   体 `FUN_6f30ed20`（E-0229 事实M 同原语）——{0x6f34d430↔0x40090092}、
//!   {0x6f34d440↔0x40090093}、{0x6f34d3d0↔0x40090094}；ECX==0 注销支=
//!   `FUN_6f30f9a0`×3。callers={会话生命周期 FUN_6f1c1f20、终止提交
//!   FUN_6f1c2a10、暂停/ESC 恢复 UI 站 FUN_6f284b10/6f284c60}。
//! - **GameTick handler `FUN_6f34d430`**（未定义区 9B 桩：`ADD ECX,0x14; CALL
//!   0x6f02efc0; MOV EAX,1; RET`）→ `FUN_6f02efc0` 门
//!   `[DAT_6fbb82bc+0x38]==0` → **定时器管理器域四步**（walker
//!   FUN_6f0325c0/600/5e0/620 → 步进体 FUN_6f036e70/6f036fb0/6f036f10/6f037050
//!   同形：暂停位门/到期判定/推进/族对调用）。**族对业务语义未开**（取证班
//!   新沿留 1＝世界模拟本体同域）——本模型只记步进体调用形状，不实现行为。
//! - **IdleTick handler `FUN_6f34d440`**：CGameUI getter（FUN_6f34f3a0）门 →
//!   `FUN_6f361830`=`CGameUI+0x238 += 载荷`（闲置秒累加器）→
//!   `FUN_6f175cf0()==1` → `FUN_6f175d00()`（二跳体未开=沿留 4）。
//! - **AsyncIdle handler `FUN_6f34d3d0`**：CGameUI 门 → `FUN_6f3617d0`=
//!   `CGameUI+0x23c += 载荷` + `+0x384 += 载荷` + **>3.0 →
//!   `FUN_6f36ffb0([game+0x28] word)`+清零**（3 秒周期闲置回调）→
//!   `[CGameUI+0x258]==0` → `FUN_6f02eef0` 定时器到期批处理（门
//!   `[DAT_6fbb82bc+0x3c]==0`；批内族遍历=定时器管理器域，本体 Pending）。
//!
//! 消费闭合态（E-0231 三态表更新建议执行，登记单一源=[`crate::world_events`]）：
//! idle-observers **Closed**（累加算术+阈值/门求值）；GameTick 下游**收窄
//! Pending**（链全通至四步，族对业务=新子系统面）；命令缓冲信用 **Closed**
//! （事实H：信用=泵消费字节数，写入站 `FUN_6f310c80 [slot×0x304+0x284]`，
//! 供给三路——本仓供给侧=`crate::netcmd::CommandRecordChain`）。
//!
//! 边界（勿越）：引擎侧门读数（CGameUI 在场/0x258 位/管理器 +0x38/+0x3c 位/
//! [game+0x28] word）一律经 [`crate::tick_runtime::WorldTickHost`] 显式供给，
//! 本模块不冒充宿主读数；未开体（二跳/族对/批内遍历）只记调用形状不实现。

use crate::worldclock;

/// 三事件 handler 链锚（Game.dll 1.27，sha256 e04d1716…）。
#[allow(dead_code)] // 锚表=文档面
pub mod va {
    /// 注册/注销站 `FUN_6f3551a0`（asm 定谳；三键 handler 唯一注册面）。
    pub const FN_HANDLER_STATION: u32 = 0x6f3551a0;
    /// 通道注册体 `FUN_6f30ed20`（E-0229 事实M 同原语；站内三连调）。
    pub const FN_CHANNEL_REGISTER: u32 = 0x6f30ed20;
    /// 通道注销体 `FUN_6f30f9a0`（注销支三连调）。
    pub const FN_CHANNEL_UNREGISTER: u32 = 0x6f30f9a0;
    /// GameTick handler 桩 `FUN_6f34d430`（9B：载荷指针→FUN_6f02efc0）。
    pub const FN_HANDLER_GAME_TICK: u32 = 0x6f34d430;
    /// IdleTick handler `FUN_6f34d440`。
    pub const FN_HANDLER_IDLE: u32 = 0x6f34d440;
    /// AsyncIdle handler `FUN_6f34d3d0`。
    pub const FN_HANDLER_ASYNC_IDLE: u32 = 0x6f34d3d0;
    /// CGameUI getter 门 `FUN_6f34f3a0`（两 idle handler 头段）。
    pub const FN_CGAMEUI_GETTER: u32 = 0x6f34f3a0;
    /// CGameUI 闲置累加 `FUN_6f361830`（+0x238 += 载荷）。
    pub const FN_IDLE_ACCUM_238: u32 = 0x6f361830;
    /// CGameUI 异步闲置累加 `FUN_6f3617d0`（+0x23c/+0x384 += 载荷）。
    pub const FN_ASYNC_ACCUM_23C: u32 = 0x6f3617d0;
    /// IdleTick 二跳门 `FUN_6f175cf0`（==1 才走 `FUN_6f175d00`；两体未开）。
    pub const FN_IDLE_SECOND_HOP_GATE: u32 = 0x6f175cf0;
    /// IdleTick 二跳体 `FUN_6f175d00`。
    pub const FN_IDLE_SECOND_HOP: u32 = 0x6f175d00;
    /// 3 秒周期闲置回调 `FUN_6f36ffb0`（实参=[game+0x28] word）。
    pub const FN_THREE_SEC_IDLE_CB: u32 = 0x6f36ffb0;
    /// 定时器步进门 `FUN_6f02efc0`（[DAT_6fbb82bc+0x38]==0 放行）。
    pub const FN_TIMER_GATE: u32 = 0x6f02efc0;
    /// 定时器到期批处理 `FUN_6f02eef0`（[DAT_6fbb82bc+0x3c]==0 放行）。
    pub const FN_TIMER_EXPIRY_BATCH: u32 = 0x6f02eef0;
    /// 定时器管理器单例指针 `DAT_6fbb82bc`（xrefs 233 站）。
    pub const DAT_TIMER_MANAGER: u32 = 0x6fbb82bc;
    /// 族列表头 A `DAT_6fbb81d4`。
    pub const DAT_FAMILY_LIST_A: u32 = 0x6fbb81d4;
    /// 族列表头 B `DAT_6fbb82d4`。
    pub const DAT_FAMILY_LIST_B: u32 = 0x6fbb82d4;
}

/// GameTick 下游四步（walker → 步进体；事实G 同形族）。
#[allow(dead_code)] // 锚表=文档面
pub const TIMER_FOUR_STEPS: [(u32, u32); 4] = [
    (0x6f0325c0, 0x6f036e70),
    (0x6f032600, 0x6f036fb0),
    (0x6f0325e0, 0x6f036f10),
    (0x6f032620, 0x6f037050),
];

/// 四族族对（事实G；业务语义未开=取证班新沿留 1，锚表登记不实现）。
#[allow(dead_code)] // 锚表=文档面
pub const TIMER_FAMILY_PAIRS: [(u32, u32); 4] = [
    (0x6f035100, 0x6f034f90),
    (0x6f035150, 0x6f034fd0),
    (0x6f0351a0, 0x6f035010),
    (0x6f0351f0, 0x6f035050),
];

/// 三键 handler 表（FUN_6f3551a0 注册站的三连；键单一源=worldclock::key）。
pub const THREE_KEY_HANDLERS: [(u32, u32); 3] = [
    (worldclock::key::GAME_TICK, va::FN_HANDLER_GAME_TICK),
    (worldclock::key::IDLE_TICK, va::FN_HANDLER_IDLE),
    (worldclock::key::ASYNC_IDLE_TICK, va::FN_HANDLER_ASYNC_IDLE),
];

/// 按事件键查 handler VA（未注册/未知键=None）。
pub fn handler_for(handlers_registered: bool, key: u32) -> Option<u32> {
    if !handlers_registered {
        return None;
    }
    THREE_KEY_HANDLERS
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, va)| *va)
}

/// CGameUI 闲置累加器域（事实G idle-observers——Closed）。
///
/// 字段=引擎偏移注记；载荷单位=秒（时钟泵 Idle/AsyncIdle 事件载荷
/// `|ms|×0.001f`，worldclock::PAYLOAD_SCALE 单一源）。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct IdleUi {
    /// `[CGameUI+0x238]` 闲置秒累加器（FUN_6f361830）。
    pub idle_secs_238: f32,
    /// `[CGameUI+0x23c]` 异步闲置秒累加器（FUN_6f3617d0）。
    pub async_secs_23c: f32,
    /// `[CGameUI+0x384]` 3 秒周期累加器（>3.0 → 回调+清零）。
    pub period_accum_384: f32,
    /// `FUN_6f36ffb0` 3 秒周期回调触发计数。
    pub three_sec_callbacks: u32,
}

/// IdleTick 消费报告（FUN_6f34d440 链可观察面）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IdleTickDownstream {
    /// 累加后的 [CGameUI+0x238]。
    pub idle_secs_238: f32,
    /// 二跳调用形状（FUN_6f175cf0()==1 → FUN_6f175d00()；读数显式供给）。
    pub second_hop: bool,
}

/// AsyncIdleTick 消费报告（FUN_6f34d3d0 链可观察面）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AsyncIdleDownstream {
    pub async_secs_23c: f32,
    pub period_accum_384: f32,
    /// 本次是否触发 3 秒周期回调（FUN_6f36ffb0([game+0x28] word)+清零）。
    pub three_sec_callback: bool,
    /// 本次回调实参（[game+0x28] word 读数；未触发=无意义零值）。
    pub three_sec_arg_028: u16,
    /// 定时器到期批处理调用形状（[CGameUI+0x258]==0 ∧ [管理器+0x3c]==0 →
    /// FUN_6f02eef0；批内族遍历=定时器管理器域本体 Pending，不实现）。
    pub timer_expiry_batch: bool,
}

/// 3 秒周期阈值（事实G：>3.0）。
pub const THREE_SEC_THRESHOLD: f32 = 3.0;

impl IdleUi {
    /// IdleTick 消费（FUN_6f34d440 → FUN_6f361830 → 二跳门）。
    ///
    /// `second_hop_armed`＝FUN_6f175cf0() 读数==1（体未开=沿留 4——读数显式
    /// 供给，本模型不判）。二跳体 FUN_6f175d00 语义未开——只记调用形状。
    pub fn on_idle_tick(&mut self, seconds: f32, second_hop_armed: bool) -> IdleTickDownstream {
        self.idle_secs_238 += seconds;
        IdleTickDownstream {
            idle_secs_238: self.idle_secs_238,
            second_hop: second_hop_armed,
        }
    }

    /// AsyncIdleTick 消费（FUN_6f34d3d0 → FUN_6f3617d0 → 3s 周期 → 批处理门）。
    ///
    /// `batch_gate_open`＝`[CGameUI+0x258]==0 ∧ [DAT_6fbb82bc+0x3c]==0` 两读数
    /// 的合取（调用方合成——两门读数同源供给）；`game_word_028`＝回调实参读数。
    pub fn on_async_idle(
        &mut self,
        seconds: f32,
        batch_gate_open: bool,
        game_word_028: u16,
    ) -> AsyncIdleDownstream {
        self.async_secs_23c += seconds;
        self.period_accum_384 += seconds;
        let mut cb = false;
        if self.period_accum_384 > THREE_SEC_THRESHOLD {
            self.period_accum_384 = 0.0;
            self.three_sec_callbacks += 1;
            cb = true;
        }
        AsyncIdleDownstream {
            async_secs_23c: self.async_secs_23c,
            period_accum_384: self.period_accum_384,
            three_sec_callback: cb,
            three_sec_arg_028: if cb { game_word_028 } else { 0 },
            timer_expiry_batch: batch_gate_open,
        }
    }
}

/// 定时器管理器域登记面（GameTick 下游——收窄 Pending）。
///
/// 链已全通（桩→门→四步同形）但族对业务语义未开（取证班新沿留 1＝世界
/// 模拟本体）：本结构只记**调用形状计数**，无任何行为；族列表内容=运行期
/// 状态未建模，族对调用次数不可知（恒 0 记账）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TimerDomainTap {
    /// `FUN_6f02efc0` 门放行次数（每 GameTick 子步至多一次）。
    pub gate_passes: u32,
    /// 门拦截次数（[DAT_6fbb82bc+0x38]!=0）。
    pub gate_blocks: u32,
    /// 四步步进体调用形状计数（每放行=4 walker+4 步进体）。
    pub step_shapes: u32,
}

/// GameTick 下游消费报告（FUN_6f34d430 桩 → FUN_6f02efc0 门）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameTickDownstream {
    /// 门是否放行。
    pub gate_open: bool,
}

impl TimerDomainTap {
    /// GameTick 子步消费（门读数显式供给；步进体=调用形状登记）。
    pub fn on_game_tick(&mut self, gate_open: bool) -> GameTickDownstream {
        if gate_open {
            self.gate_passes += 1;
            self.step_shapes += TIMER_FOUR_STEPS.len() as u32;
        } else {
            self.gate_blocks += 1;
        }
        GameTickDownstream { gate_open }
    }
}

/// 三事件下游消费者聚合（[`crate::tick_runtime::TickRuntime`] 持有）。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TickConsumers {
    /// 三键 handler 是否已注册（FUN_6f3551a0 注册站翻转；默认未注册=会话
    /// 生命周期编排 FUN_6f1c1f20 侧的显式动作）。
    pub handlers_registered: bool,
    /// CGameUI 闲置累加器域（idle-observers——Closed）。
    pub idle_ui: IdleUi,
    /// 定时器管理器域登记面（GameTick 下游——收窄 Pending）。
    pub timer_tap: TimerDomainTap,
}

impl TickConsumers {
    /// 事件键 → handler VA（未注册=None；FUN_6f3551a0 注册面单一源）。
    pub fn handler_for(&self, key: u32) -> Option<u32> {
        handler_for(self.handlers_registered, key)
    }
}
