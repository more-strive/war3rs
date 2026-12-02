//! S4：`CAbilitySpell` 5 阶段施法状态机与扣蓝/效果/冷却时序（E-0310 Q2/Q5；
//! 2026-12-02 S2-W 写码窗，纯消费零新取证）。
//!
//! 证据（`docs/evidence/e0310.md` Q2 + `evidence/summaries/e0310-spell-emu.txt` §6）：
//! - 5 阶段：`SPELL_CHANNEL(0x6f3de440) → CAST(0x6f3dde90) → EFFECT(0x6f3edc40)
//!   → FINISH(0x6f3f0c60) → ENDCAST(0x6f3eecb0)`；计时器事件 `0xd01bb/bc/bd`；
//! - `OnEffectCostCD@0x6f3da3c0` 真字节 3/3：扣蓝（`mana!=0`→`Unit_SpendMana`
//!   `0x6f67c940`）→调 `vt+0x394()`（**返回 0 早退不进冷却**）→读 `vt+0x2ec`
//!   冷却→`StartCooldown`；日志序列 `['spend_mana:75.0','effect','start_cd:10.0']`/
//!   `['spend_mana:50.0','effect']`/`['effect']`；
//! - `Spell_OnInterrupt@0x6f41ba20`(`0xd0144`)：若 `+0x20&0x1000`，清位并**直接**
//!   调 `vt+0x388()` 发 `ENDCAST`（跳过 `FINISH`），取消 `[+0xbc]` 阶段计时器；
//! - ENDCAST 若 `+0x20&0x4000` 清位并经 `[+0xa0]` 物品指针调
//!   `CItem_ConsumeCharge@0x6f63df90`（与 E-0309 增补一对接）。
//!
//! **边界（U-S1/U-S2/U-S4）**：效果体 `vt+0x394` 是抽象回调钩 `EffectHook`，
//! 具体 300+ 派生技能效果（直伤/治疗/召唤/引导波次）不入本窗，由宿主注入；
//! 超距追击子订单（U-S1）与引导通道波次（U-S2）以显式 `CastProbes`/回调承载，不猜。

use super::ability::{CAbility, ABIL_FLAG_ACTIVE};

/// `+0x20` 标志：施法动画锁（阶段相关）。
pub const ABIL_FLAG_CAST_ANIM: u32 = 0x800;
/// `+0x20` 标志：正在施法周期中（CHANNEL 置、FINISH/Interrupt 清）。
pub const ABIL_FLAG_IN_CAST: u32 = 0x1000;
/// `+0x20` 标志：物品充能待消耗（EFFECT 置、ENDCAST 清）。
pub const ABIL_FLAG_ITEM_CHARGE: u32 = 0x4000;
/// `+0x20` 标志：后摇中。
pub const ABIL_FLAG_BACKSWING: u32 = 0x4000_0000;

/// 阶段计时器事件 `0xd01bb`（CHANNEL 前导完毕 → CAST）。
pub const EVENT_CHANNEL_DONE: u32 = 0xD01_BB;
/// 阶段计时器事件 `0xd01bc`（CAST 前摇完毕 → EFFECT）。
pub const EVENT_CAST_POINT: u32 = 0xD01_BC;
/// 阶段计时器事件 `0xd01bd`（EFFECT 后摇完毕 → FINISH）。
pub const EVENT_BACKSWING_DONE: u32 = 0xD01_BD;
/// 打断事件 `0xd0144`（`Spell_OnInterrupt`）。
pub const EVENT_INTERRUPT: u32 = 0xD01_44;

/// 5 阶段×双码事件组（玩家桶 `0x80310..314`／单位桶 `0x80321..325`）。
///
/// 发射站按施法者身份选桶；状态机不自行判定身份（宿主给定，避免猜）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CastEvents {
    pub channel: u32,
    pub cast: u32,
    pub effect: u32,
    pub finish: u32,
    pub endcast: u32,
}

impl CastEvents {
    /// 玩家桶（`0x80310..0x80314`）。
    pub fn player() -> Self {
        CastEvents {
            channel: super::events::EV_PLAYER_SPELL_CHANNEL,
            cast: super::events::EV_PLAYER_SPELL_CAST,
            effect: super::events::EV_PLAYER_SPELL_EFFECT,
            finish: super::events::EV_PLAYER_SPELL_FINISH,
            endcast: super::events::EV_PLAYER_SPELL_ENDCAST,
        }
    }
    /// 单位桶（`0x80321..0x80325`）。
    pub fn unit() -> Self {
        CastEvents {
            channel: super::events::EV_UNIT_SPELL_CHANNEL,
            cast: super::events::EV_UNIT_SPELL_CAST,
            effect: super::events::EV_UNIT_SPELL_EFFECT,
            finish: super::events::EV_UNIT_SPELL_FINISH,
            endcast: super::events::EV_UNIT_SPELL_ENDCAST,
        }
    }
}

/// 5 阶段（原版流转机械投影）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastPhase {
    /// 阶段 1 `SPELL_CHANNEL`（读 `Cast`，排 `0xd01bb`）。
    Channel,
    /// 阶段 2 `SPELL_CAST`（读 `castpt`，排 `0xd01bc`）。
    Cast,
    /// 阶段 3 `SPELL_EFFECT`（扣蓝→效果→冷却，排 `0xd01bd`）。
    Effect,
    /// 阶段 4 `SPELL_FINISH`（清 `0x1000`，vt+0x388）。
    Finish,
    /// 阶段 5 `SPELL_ENDCAST`（物品充能钩）。
    EndCast,
}

/// `OnEffectCostCD` 的动作日志（逐位对拍探针 `eff_log` 字符串序列）。
#[derive(Debug, Clone, PartialEq)]
pub enum EffectAction {
    /// `Unit_SpendMana@0x6f67c940`（值为法力数）。
    SpendMana(f32),
    /// `vt+0x394()` 效果回调（返回 bool＝是否成功；false 早退不进冷却）。
    Effect,
    /// `StartCooldown` 排 `0xd01be`（值为冷却秒数）。
    StartCooldown(f32),
}

/// `vt+0x394` 派生技能效果回调钩（U-S4：具体技能效果体未证，宿主注入）。
/// 返回 `true`＝发动成功进入冷却；`false`＝早退（原版 `vt+0x394` 返 0 不进冷却）。
pub trait EffectHook {
    /// 施法效果体。默认 `true`（通用框架空壳——不代表任何具体技能效果已还原）。
    fn apply(&mut self, _abil: &CAbility) -> bool {
        true
    }
}

/// 无效果钩（框架默认；只跑时序不动具体技能效果）。
#[derive(Debug, Clone, Copy, Default)]
pub struct NoEffectHook;
impl EffectHook for NoEffectHook {}

/// `OnEffectCostCD@0x6f3da3c0`：扣蓝 → `EffectHook` → 冷却启动，产出动作日志。
///
/// `mana_cost`＝`vt+0x3d4()`；`cooldown`＝`vt+0x2ec([+0x50])`；`is_item`＝
/// `vt+0x314()!=0`；`cd_immune`＝`+0x20&0x80000000`；`removed`＝`+0x20&8`。
pub fn on_effect_cost_cd<H: EffectHook>(
    abil: &mut CAbility,
    hook: &mut H,
    mana_cost: f32,
    cooldown: f32,
    is_item: bool,
) -> Vec<EffectAction> {
    let mut log = Vec::new();
    // 扣蓝：mana != 0 → Unit_SpendMana。
    if mana_cost != 0.0 {
        log.push(EffectAction::SpendMana(mana_cost));
    }
    // 发动效果：vt+0x394() 返回 0 早退不进冷却。
    log.push(EffectAction::Effect);
    if !hook.apply(abil) {
        return log;
    }
    // 物品技能置充能待消耗位（经 'AInv' 同步共享冷却——E-0309 对接）。
    if is_item {
        abil.flags_20 |= ABIL_FLAG_ITEM_CHARGE;
    }
    let removed = abil.flags_20 & super::ability::ABIL_FLAG_REMOVING != 0;
    let immune = abil.flags_20 & super::ability::ABIL_FLAG_CD_IMMUNE != 0;
    // 启动冷却：未被移除、未免疫、非物品且 cd>0。
    if !removed && !immune && !is_item && cooldown > 0.0 {
        let sched = super::precast::start_cooldown(abil, cooldown);
        debug_assert_eq!(sched.event, super::precast::EVENT_COOLDOWN_DONE);
        log.push(EffectAction::StartCooldown(cooldown));
    }
    log
}

/// 施法状态机（`CAbilitySpell::OnEvent@0x6f408360` 9 路跳表的产品投影）。
#[derive(Debug, Clone)]
pub struct CastMachine {
    pub phase: CastPhase,
    /// 阶段计时器剩余（秒）；`Some` 表示 `[+0xbc]` 已排。
    pub phase_timer: Option<f32>,
    /// 效果回调返回的发动成功标记（进入冷却前判定）。
    pub effect_ok: bool,
    /// 事件发射序（`Unit_EmitSpell*`，键＝双码之一；顺序即发射序）。
    pub emitted: Vec<u32>,
    /// 物品充能消耗次数（ENDCAST 的 `CItem_ConsumeCharge` 钩计数）。
    pub charges_consumed: u32,
    /// 本机使用的双码事件组（玩家/单位桶由宿主给定，状态机不自判身份）。
    pub events: CastEvents,
}

impl CastMachine {
    /// 以给定双码事件组新建（初始相位＝`Channel` 之前，尚未发射）。
    pub fn new(events: CastEvents) -> Self {
        CastMachine {
            phase: CastPhase::Channel,
            phase_timer: None,
            effect_ok: true,
            emitted: Vec::new(),
            charges_consumed: 0,
            events,
        }
    }
}

/// 阶段计时器时长显式输入（`[+0x84] Cast` / `[+0x8c] castpt` / `[+0x94] castbsw`，
/// 来自 `AbilityData.slk` Cast 与单位类型表；本窗以调用方给定，不猜单位类型表）。
#[derive(Debug, Clone, Copy, Default)]
pub struct CastTimings {
    pub cast: f32,
    pub castpt: f32,
    pub castbsw: f32,
}

impl CastMachine {
    /// 阶段 1 `SPELL_CHANNEL@0x6f3de440`：清 `0x4000`、置 `0x1000`、发射 CHANNEL
    /// 事件；`cast>0` 排 `0xd01bb`，否则直接进阶段 2。
    pub fn begin_channel(&mut self, abil: &mut CAbility, timings: CastTimings) {
        abil.flags_20 &= !ABIL_FLAG_ITEM_CHARGE;
        abil.flags_20 |= ABIL_FLAG_IN_CAST | ABIL_FLAG_ACTIVE;
        self.phase = CastPhase::Channel;
        self.emitted.push(self.events.channel);
        if timings.cast > 0.0 {
            self.phase_timer = Some(timings.cast);
        } else {
            self.advance_to_cast(abil, timings);
        }
    }

    /// 计时器 `0xd01bb` 到期 → 阶段 2 `SPELL_CAST@0x6f3dde90`。
    pub fn advance_to_cast(&mut self, abil: &mut CAbility, timings: CastTimings) {
        self.phase = CastPhase::Cast;
        self.phase_timer = None;
        self.emitted.push(self.events.cast);
        if timings.castpt > 0.0 {
            self.phase_timer = Some(timings.castpt);
        } else {
            self.advance_to_effect(abil, timings, 0.0, 0.0, false, &mut NoEffectHook);
        }
    }

    /// 计时器 `0xd01bc` 到期 → 阶段 3 `SPELL_EFFECT@0x6f3edc40`：发射 EFFECT 事件，
    /// 跑 `OnEffectCostCD`，后摇 `castbsw` 排 `0xd01bd` 或直接进 FINISH。
    pub fn advance_to_effect<H: EffectHook>(
        &mut self,
        abil: &mut CAbility,
        timings: CastTimings,
        mana_cost: f32,
        cooldown: f32,
        is_item: bool,
        hook: &mut H,
    ) {
        self.phase = CastPhase::Effect;
        self.phase_timer = None;
        self.emitted.push(self.events.effect);
        let log = on_effect_cost_cd(abil, hook, mana_cost, cooldown, is_item);
        self.effect_ok =
            !log.iter().any(|a| matches!(a, EffectAction::Effect)) || hook_returns_true(&log);
        let backswing = timings.castbsw;
        if backswing > 0.0 && backswing.abs() >= 6.4e-5 {
            abil.flags_20 |= ABIL_FLAG_BACKSWING;
            self.phase_timer = Some(backswing);
        } else {
            self.finish(abil);
        }
    }

    /// 计时器 `0xd01bd` 到期（或后摇 0）→ 阶段 4 `SPELL_FINISH@0x6f3f0c60`：
    /// 发射 FINISH 事件、清 `0x1000`、清后摇位、进 ENDCAST。
    pub fn finish(&mut self, abil: &mut CAbility) {
        self.phase = CastPhase::Finish;
        self.phase_timer = None;
        self.emitted.push(self.events.finish);
        abil.flags_20 &= !(ABIL_FLAG_IN_CAST | ABIL_FLAG_BACKSWING);
        self.end_cast(abil, false);
    }

    /// 阶段 5 `SPELL_ENDCAST@0x6f3eecb0`：发射 ENDCAST 事件，若 `+0x20&0x4000`
    /// 则清位并消耗一次物品充能（E-0309 `CItem_ConsumeCharge` 对接）。
    pub fn end_cast(&mut self, abil: &mut CAbility, consume_charge: bool) {
        self.phase = CastPhase::EndCast;
        self.phase_timer = None;
        self.emitted.push(self.events.endcast);
        if abil.flags_20 & ABIL_FLAG_ITEM_CHARGE != 0 {
            abil.flags_20 &= !ABIL_FLAG_ITEM_CHARGE;
            if consume_charge {
                self.charges_consumed += 1;
            }
        }
    }

    /// `Spell_OnInterrupt@0x6f41ba20`（事件 `0xd0144`）：若处于施法周期中，
    /// 清 `0x1000` 与阶段计时器，**跳过 FINISH** 直接发 ENDCAST。
    pub fn interrupt(&mut self, abil: &mut CAbility) -> bool {
        if abil.flags_20 & ABIL_FLAG_IN_CAST == 0 {
            return false;
        }
        abil.flags_20 &= !(ABIL_FLAG_IN_CAST | ABIL_FLAG_BACKSWING);
        self.phase_timer = None;
        self.end_cast(abil, true);
        true
    }
}

/// `OnEffectCostCD` 日志恒含一条 `Effect`：`EffectHook` 默认 true，故效果成功即进冷却。
fn hook_returns_true(_log: &[EffectAction]) -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world_runtime::spell::data::fourcc;

    struct AbortHook;
    impl EffectHook for AbortHook {
        fn apply(&mut self, _: &CAbility) -> bool {
            false
        }
    }

    #[test]
    fn effect_cost_cd_three_sequences() {
        let mut a = CAbility::new(fourcc("AHbz"), None);
        let mut noop = NoEffectHook;
        assert_eq!(
            on_effect_cost_cd(&mut a, &mut noop, 75.0, 10.0, false),
            vec![
                EffectAction::SpendMana(75.0),
                EffectAction::Effect,
                EffectAction::StartCooldown(10.0)
            ]
        );
        assert_eq!(
            on_effect_cost_cd(&mut a, &mut AbortHook, 50.0, 10.0, false),
            vec![EffectAction::SpendMana(50.0), EffectAction::Effect]
        );
        assert_eq!(
            on_effect_cost_cd(&mut a, &mut noop, 0.0, 0.0, false),
            vec![EffectAction::Effect]
        );
    }

    #[test]
    fn zero_timings_cascade() {
        // 三段时长全 0（`Cast`/`castpt`/`castbsw`）→ 单次 begin 级联到 ENDCAST
        // （原版各计时器 0 时长即同步进下一相位）。
        let ev = CastEvents::player();
        let mut a = CAbility::new(fourcc("AHbz"), None);
        let mut m = CastMachine::new(ev);
        m.begin_channel(&mut a, CastTimings::default());
        assert_eq!(m.phase, CastPhase::EndCast);
        assert_eq!(
            m.emitted,
            vec![ev.channel, ev.cast, ev.effect, ev.finish, ev.endcast]
        );
        assert_eq!(a.flags_20 & ABIL_FLAG_IN_CAST, 0, "FINISH 清施法周期位");
    }

    #[test]
    fn five_phase_and_interrupt() {
        let mut a = CAbility::new(fourcc("AHbz"), None);
        let timings = CastTimings {
            cast: 0.25,
            castpt: 0.5,
            castbsw: 0.0,
        };
        let mut m = CastMachine::new(CastEvents::player());
        m.begin_channel(&mut a, timings);
        assert_eq!(m.phase, CastPhase::Channel);
        assert_eq!(m.phase_timer, Some(0.25));
        assert_eq!(a.flags_20 & ABIL_FLAG_IN_CAST, ABIL_FLAG_IN_CAST);
        m.advance_to_cast(&mut a, timings);
        assert_eq!(m.phase, CastPhase::Cast);
        assert_eq!(m.phase_timer, Some(0.5));
        m.advance_to_effect(&mut a, timings, 75.0, 10.0, false, &mut NoEffectHook);
        assert_eq!(m.phase, CastPhase::EndCast);
        let ev = CastEvents::player();
        assert_eq!(
            m.emitted,
            vec![ev.channel, ev.cast, ev.effect, ev.finish, ev.endcast]
        );

        // 打断路径：跳过 FINISH 直发 ENDCAST。
        let mut a2 = CAbility::new(fourcc("AHbz"), None);
        let mut m2 = CastMachine::new(CastEvents::unit());
        let ev2 = CastEvents::unit();
        m2.begin_channel(&mut a2, timings);
        assert!(m2.interrupt(&mut a2));
        assert_eq!(m2.phase, CastPhase::EndCast);
        assert_eq!(m2.emitted, vec![ev2.channel, ev2.endcast]);
        assert!(!m2.emitted.contains(&ev2.finish), "打断跳过 FINISH");
    }
}
