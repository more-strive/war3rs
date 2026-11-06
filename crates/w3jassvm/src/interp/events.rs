//! 单位事件域 native（Convert* 事件常量 + 单位/玩家单位事件注册 + 死亡
//! 同步触发 + 施法五相位分发）。
//!
//! 第十六刀：**施法五相位**（CHANNEL/CAST/EFFECT/FINISH/ENDCAST，单位级
//! 码 289-293、玩家单位级 272-276，patch_common.j:658-662/644-648——
//! **双通道都有**，与受击的单通道不同；同一相位两通道码不同）。真图
//! ~1270 调用点（GetSpellAbilityId×612/GetSpellTargetUnit×419/X/Y×63/
//! TargetLoc×80）。注册走既有 TriggerRegisterUnitEvent/PlayerUnitEvent
//! （码记账零改动）；点火 = 宿主施法管线调 [`Interp::fire_spell_event`]
//! （w3sim/桥接线时用，本刀先通管道）；GetSpell* 读 Firing.spell 槽，
//! 上下文外零值/null（constant native 语义）。
//!
//! 事件常量的真相（语料实证，patch_common.j:499-564）：EVENT_UNIT_* 不是
//! native，是 common.j 的**全局初始化式**——`constant unitevent
//! EVENT_UNIT_DEATH = ConvertUnitEvent(53)`。所以本域只实现 6 个 Convert*
//! 转换 native（每次调用产出新句柄 + 句柄→事件码记账），60 来个常量声明
//! 零特判全数成真句柄，且与引擎同构：两次 Convert(53) 产物不同、脚本比较
//! 用的是全局常量句柄。
//!
//! 语义锁（语料实证）：
//! - 事件码 = common.j Convert 调用的实参（单位死亡 53、玩家单位死亡 20
//!   ——引擎事件枚举值的书面锚点）；注册按码匹配，同码不同句柄等价；
//! - **GetTriggerEventId 返回注册所用的常量句柄**（Convert 的产物），不是
//!   Register 返回的 event 对象——脚本惯用法
//!   `GetTriggerEventId() == EVENT_UNIT_DEATH` 由此成立；
//! - 注册 natives 返回独立 event 对象句柄（与计时器事件注册同规）；
//! - GetSpellAbilityId/TargetX/Y（patch_common.j:1245-1253）读施法上下文。
//!
//! **假设而非实证**（记此处待定案，待探针地图定案）：
//! - KillUnit 在击杀调用栈内**同步**分发死亡事件（社区共识），嵌套击杀
//!   递归再入（燃料预算封顶失控）；
//! - 同一单位死亡的触发序：单位级注册先于玩家单位级、同级按注册序；
//! - 玩家单位事件的 filter 在**事件分发时**求值（非注册时），false 则整个
//!   触发器不跑；filter 内 GetTriggerUnit 可见、GetTriggeringTrigger 为 null；
//! - 单位级事件里 GetTriggerPlayer 答 null（玩家单位级才答注册玩家）；
//! - 已死单位再 KillUnit 不重发（存活→死亡迁移才发）；触发器销毁后注册
//!   悬挂空转（与计时器 expire 绑定同规，见 triggers 模块）；
//! - GetSpellTargetLoc 上下文外答 null、上下文内**每次调用产新 location**
//!   （脚本自行 DestroyLocation——引擎泄漏式惯用法）；GetSpellAbility
//!   答 null（无 ability 句柄域，真图 0 调用）；已移出表的单位点火空转。

use std::collections::HashMap;
use std::rc::Rc;

use crate::value::{Handle, Value};
use crate::ExecError;

/// 施法上下文（定义随 Firing 存储侧在 sched，门面在events 域）
pub use super::sched::SpellCtx;

/// 事件码锚点：common.j Convert 调用的实参（引擎事件枚举值）
const UNIT_EVENT_DEATH: u32 = 53;
/// 受击（patch_common.j:550 `EVENT_UNIT_DAMAGED = ConvertUnitEvent(52)`）。
/// **语料铁证：common.j 无 EVENT_PLAYER_UNIT_DAMAGED——受击只有单位级通道**
/// （DotA 伤害检测系统逐单位注册之因）；分发在 damage 域
pub(crate) const UNIT_EVENT_DAMAGED: u32 = 52;
const PLAYER_UNIT_EVENT_DEATH: u32 = 20;
/// 施法五相位（patch_common.j:658-662 单位级 / 644-648 玩家单位级——
/// **双通道都有**，与受击的单通道不同；同一相位两通道码不同：
/// 单位级 289-293、玩家单位级 272-276，逐相位 +1）
const SPELL_PHASE_CODES: [(u32, u32); 5] = [
    (289, 272), // Channel
    (290, 273), // Cast
    (291, 274), // Effect
    (292, 275), // Finish
    (293, 276), // Endcast
];
/// 英雄升级（patch_common.j:589/531：`EVENT_UNIT_HERO_LEVEL =
/// ConvertUnitEvent(78)` / `EVENT_PLAYER_HERO_LEVEL =
/// ConvertPlayerUnitEvent(41)`——3.5 XP 管线点火，hero 域 settle 调）
pub(crate) const HERO_EVENT_LEVEL: u32 = 78;
pub(crate) const PLAYER_HERO_EVENT_LEVEL: u32 = 41;
/// 英雄学技（第二百零六刀，War3Patch common.j 实证：
/// `EVENT_UNIT_HERO_SKILL = ConvertUnitEvent(79)` /
/// `EVENT_PLAYER_HERO_SKILL = ConvertPlayerUnitEvent(42)`——紧邻 LEVEL
/// 的 78/41）。真图注册密集（UMI 多点）+ GetLearnedSkill ×111 消费；
/// 点火面 = 学技操作流（`SelectHeroSkill` native / `engine_learn_skill`
/// 真径），Inc/DecUnitAbilityLevel 直调不发（等级变化回调非学技回调，
/// 假设档记此）
pub(crate) const HERO_EVENT_SKILL: u32 = 79;
pub(crate) const PLAYER_HERO_EVENT_SKILL: u32 = 42;
/// 英雄复活完成（patch_common.j:595/538：ConvertUnitEvent(83) /
/// ConvertPlayerUnitEvent(46)）。START(81/44)/CANCEL(82/45) 是祭坛进度
/// 相位——ReviveHero 即时完成只点 FINISH（假设档：引擎真粒度未证）
pub(crate) const HERO_EVENT_REVIVE: u32 = 83;
pub(crate) const PLAYER_HERO_EVENT_REVIVE: u32 = 46;

/// 施法相位（桥/宿主施法管线点火用；码表见 SPELL_PHASE_CODES）
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpellPhase {
    Channel,
    Cast,
    Effect,
    Finish,
    Endcast,
}

impl SpellPhase {
    fn idx(self) -> usize {
        match self {
            SpellPhase::Channel => 0,
            SpellPhase::Cast => 1,
            SpellPhase::Effect => 2,
            SpellPhase::Finish => 3,
            SpellPhase::Endcast => 4,
        }
    }

    /// 单位级通道码（ConvertUnitEvent 实参）
    pub fn unit_code(self) -> u32 {
        SPELL_PHASE_CODES[self.idx()].0
    }

    /// 玩家单位级通道码（ConvertPlayerUnitEvent 实参）
    pub fn player_code(self) -> u32 {
        SPELL_PHASE_CODES[self.idx()].1
    }
}

pub(crate) struct UnitEventReg {
    pub(crate) trigger: Handle,
    pub(crate) unit: Handle,
    pub(crate) code: u32,
    /// 注册时的常量句柄（GetTriggerEventId 的应答值）
    pub(crate) event: Handle,
}

pub(crate) struct PlayerUnitEventReg {
    pub(crate) trigger: Handle,
    pub(crate) player: Handle,
    pub(crate) code: u32,
    pub(crate) event: Handle,
    /// Filter 绑定的前置门（分发时求值；None = 无门）
    pub(crate) filter: Option<Rc<str>>,
}

/// 事件表：Convert* 产物记账 + 两条注册队列（注册序 = 触发序依据）。
/// **码表只查不遍历**（确定性纪律）；注册队列是 Vec，天然按注册序
pub(crate) struct EventTable {
    /// Convert* 产物：句柄 id → 事件码
    codes: HashMap<u32, u32>,
    unit_events: Vec<UnitEventReg>,
    player_unit_events: Vec<PlayerUnitEventReg>,
}

impl EventTable {
    pub(crate) fn new() -> Self {
        Self {
            codes: HashMap::new(),
            unit_events: Vec::new(),
            player_unit_events: Vec::new(),
        }
    }

    pub(crate) fn convert(&mut self, h: Handle, code: u32) {
        self.codes.insert(h.0, code);
    }

    pub(crate) fn code_of(&self, h: Handle) -> Option<u32> {
        self.codes.get(&h.0).copied()
    }

    pub(crate) fn add_unit_event(&mut self, reg: UnitEventReg) {
        self.unit_events.push(reg);
    }

    pub(crate) fn add_player_unit_event(&mut self, reg: PlayerUnitEventReg) {
        self.player_unit_events.push(reg);
    }

    /// 单位级注册快照（先快照后执行：回调里可再注册/销毁，不迭代活表）。
    /// (触发器, 常量句柄) 序列，按注册序；码任意（死亡 53/受击 52/施法 289-293…）
    pub(crate) fn unit_event_regs(&self, unit: Handle, code: u32) -> Vec<(Handle, Handle)> {
        self.unit_events
            .iter()
            .filter(|r| r.unit == unit && r.code == code)
            .map(|r| (r.trigger, r.event))
            .collect()
    }

    /// 玩家单位级注册快照（注册序）。(触发器, 常量句柄, filter) 序列
    pub(crate) fn player_unit_event_regs(
        &self,
        owner: Handle,
        code: u32,
    ) -> Vec<(Handle, Handle, Option<Rc<str>>)> {
        self.player_unit_events
            .iter()
            .filter(|r| r.player == owner && r.code == code)
            .map(|r| (r.trigger, r.event, r.filter.clone()))
            .collect()
    }
}

impl Default for EventTable {
    fn default() -> Self {
        Self::new()
    }
}

/// 命中事件域 native → Some；None = 不是本域的，交给下一层分发
pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    let handle = |i: usize| args.get(i).and_then(Value::as_handle);
    let int = |i: usize| match args.get(i) {
        Some(Value::Int(v)) => *v,
        _ => 0,
    };
    let r = |v: Value| Some(Ok(v));
    match name {
        // —— 事件常量工厂：每次调用新句柄 + 码记账（含暂无触发源的域，记账先行）——
        "ConvertGameEvent"
        | "ConvertPlayerEvent"
        | "ConvertPlayerUnitEvent"
        | "ConvertWidgetEvent"
        | "ConvertDialogEvent"
        | "ConvertUnitEvent" => {
            let h = it.alloc_handle();
            let code = int(0).max(0) as u32;
            it.events.convert(h, code);
            r(Value::Handle(h))
        }
        "TriggerRegisterUnitEvent" => {
            let (Some(t), Some(u), Some(ev)) = (handle(0), handle(1), handle(2)) else {
                return r(Value::Null); // null 参/已销毁触发器：不挂（防御）
            };
            let Some(code) = it.events.code_of(ev) else {
                return r(Value::Null); // 非 Convert 产物（含 null 事件）：不挂
            };
            if it.sched.trigger(t).is_none() {
                return r(Value::Null);
            }
            let e = it.alloc_handle();
            it.events.add_unit_event(UnitEventReg {
                trigger: t,
                unit: u,
                code,
                event: ev,
            });
            r(Value::Handle(e))
        }
        "TriggerRegisterPlayerUnitEvent" => {
            let (Some(t), Some(p), Some(ev)) = (handle(0), handle(1), handle(2)) else {
                return r(Value::Null);
            };
            let Some(code) = it.events.code_of(ev) else {
                return r(Value::Null);
            };
            if it.sched.trigger(t).is_none() {
                return r(Value::Null);
            }
            let filter = handle(3).and_then(|b| it.sched.boolexpr(b));
            let e = it.alloc_handle();
            it.events.add_player_unit_event(PlayerUnitEventReg {
                trigger: t,
                player: p,
                code,
                event: ev,
                filter,
            });
            r(Value::Handle(e))
        }
        // 事件上下文读栈顶（计时器/触发器事件里三者为 null/None 语义）
        "GetTriggerUnit" => r(it.sched.trigger_unit().map_or(Value::Null, Value::Handle)),
        "GetTriggerPlayer" => r(it.sched.trigger_player().map_or(Value::Null, Value::Handle)),
        "GetTriggerEventId" => r(it.sched.trigger_event().map_or(Value::Null, Value::Handle)),
        // 死亡事件的击杀者（五十五刀）：非死亡上下文/自杀路径答 null
        //（constant native 语义——无事件时读 null，与 GetTriggerUnit 同规）
        "GetKillingUnit" => r(it.sched.killing_unit().map_or(Value::Null, Value::Handle)),
        // 死亡事件临终单位（= 死亡通道当事单位；升级/复活/事件外读 null——
        // killer 五十五刀同构，生效版 constant native 实证）
        "GetDyingUnit" => r(it.sched.dying_unit().map_or(Value::Null, Value::Handle)),
        // 商店购物上下文（购买链刀）：非 SELL_ITEM 事件读 null——
        // GetBuyingUnit/GetSellingUnit/GetSoldItem 三件（271 事件应答）；
        // 卖单位事件（269，175 刀）复用 Buying/Selling 两件——先查 271 槽
        // 再落 269 槽（同一 handler 两事件混注时不串台：各事件的未用槽
        // 答各自 ctx，GetSoldItem/GetSoldUnit 严格分槽）
        "GetBuyingUnit" => r(if let Some(c) = it.sched.sell_ctx() {
            Value::Handle(c.buying)
        } else if let Some(c) = it.sched.sold_unit_ctx() {
            Value::Handle(c.buying)
        } else {
            Value::Null
        }),
        "GetSellingUnit" => r(if let Some(c) = it.sched.sell_ctx() {
            Value::Handle(c.selling)
        } else if let Some(c) = it.sched.sold_unit_ctx() {
            Value::Handle(c.selling)
        } else {
            Value::Null
        }),
        "GetSoldItem" => r(it
            .sched
            .sell_ctx()
            .map_or(Value::Null, |c| Value::Handle(c.sold_item))),
        // 卖单位上下文（175 刀）：GetSoldUnit（269 事件应答，DotA 选人链
        // 的核心件——真图 ×147）；非 269 事件读 null
        "GetSoldUnit" => r(it
            .sched
            .sold_unit_ctx()
            .map_or(Value::Null, |c| Value::Handle(c.sold_unit))),
        // 受击上下文（非受击事件读零值/null——constant native 语义）
        "GetEventDamage" => r(Value::Real(it.sched.event_damage())),
        "GetEventDamageSource" => r(it
            .sched
            .event_damage_source()
            .map_or(Value::Null, Value::Handle)),
        // —— 施法上下文（施法五相位事件内可见；其余读零值/null）——
        "GetSpellAbilityId" => r(Value::Int(it.sched.spell_ctx().map_or(0, |c| c.ability))),
        "GetSpellAbilityUnit" => r(it.sched.trigger_unit().map_or(Value::Null, Value::Handle)),
        // 学技上下文（第二百零六刀）：HERO_SKILL 事件内答技能码、
        // 其余读 0（constant native 语义）；真图 ×111 消费
        "GetLearnedSkill" => r(Value::Int(it.sched.learned_skill().unwrap_or(0))),
        // 无 ability 句柄域（4CC 整数即全貌）；真图 0 调用，如实答 null
        "GetSpellAbility" => r(Value::Null),
        "GetSpellTargetUnit" => r(it
            .sched
            .spell_ctx()
            .and_then(|c| c.target_unit)
            .map_or(Value::Null, Value::Handle)),
        "GetSpellTargetItem" => r(it
            .sched
            .spell_ctx()
            .and_then(|c| c.target_item)
            .map_or(Value::Null, Value::Handle)),
        "GetSpellTargetDestructable" => r(it
            .sched
            .spell_ctx()
            .and_then(|c| c.target_destructable)
            .map_or(Value::Null, Value::Handle)),
        "GetSpellTargetX" => r(Value::Real(it.sched.spell_ctx().map_or(0.0, |c| c.x))),
        "GetSpellTargetY" => r(Value::Real(it.sched.spell_ctx().map_or(0.0, |c| c.y))),
        // 每次调用产新 location（引擎同构：脚本自行 DestroyLocation）
        "GetSpellTargetLoc" => {
            let Some(c) = it.sched.spell_ctx() else {
                return r(Value::Null); // 施法上下文外答 null（假设档）
            };
            let h = it.alloc_handle();
            it.geom.loc_create(h, c.x, c.y);
            r(Value::Handle(h))
        }
        _ => None,
    }
}

/// 玩家单位选中事件（英雄进场链）：EVENT_PLAYER_UNIT_SELECTED
/// （ConvertPlayerUnitEvent(24)）——**玩家单位级单通道**（common.j 无
/// 单位级 selected 事件族），注册按序、带 filter 门。
/// 宿主（桥）模拟「玩家选中了单位」——DotA 选英雄的入口（6.83d 在
/// 选择圈单位上注册，条件 N1I 直通）
pub(crate) fn fire_player_unit_selected(
    it: &mut super::Interp<'_>,
    player: crate::value::Handle,
    unit: crate::value::Handle,
) -> Result<(), ExecError> {
    const PLAYER_UNIT_EVENT_SELECTED: u32 = 24;
    let player_regs = it
        .events
        .player_unit_event_regs(player, PLAYER_UNIT_EVENT_SELECTED);
    for (t, ev, filter) in player_regs {
        if let Some(f) = filter {
            it.sched.push_firing(super::Firing {
                unit: Some(unit),
                player: Some(player),
                event: Some(ev),
                ..Default::default()
            });
            let pass = it.call_code(&f, 0);
            it.sched.pop_firing();
            if !matches!(pass?, Value::Bool(true)) {
                continue;
            }
        }
        it.sched.push_firing(super::Firing {
            trigger: Some(t),
            unit: Some(unit),
            player: Some(player),
            event: Some(ev),
            ..Default::default()
        });
        let res = super::triggers::fire(it, t);
        it.sched.pop_firing();
        res?;
    }
    Ok(())
}

/// 死亡事件分发（KillUnit 调用栈内同步再入）：单位级注册先、玩家单位级后，
/// 各按注册序；每条注册 = filter 门（玩家单位级）→ enabled 门 → 条件 → 动作
pub(crate) fn fire_unit_death(
    it: &mut super::Interp<'_>,
    unit: Handle,
    killer: Option<Handle>,
) -> Result<(), ExecError> {
    fire_unit_event_pair(
        it,
        unit,
        UNIT_EVENT_DEATH,
        PLAYER_UNIT_EVENT_DEATH,
        killer,
        Some(unit),
        None,
    )
}

/// 通用双通道单位事件分发（3.5 抽出：死亡/英雄升级/复活同构）。
/// 单位级注册先、玩家单位级后各按注册序（序假设档见 fire_unit_death）；
/// 玩家单位级带 filter 门与注册玩家上下文；killer/dying 仅死亡事件带
/// （GetKillingUnit/GetDyingUnit 的应答——其余事件 None）、learned 仅
/// 学技事件带（GetLearnedSkill 的应答——第二百零六刀）
pub(crate) fn fire_unit_event_pair(
    it: &mut super::Interp<'_>,
    unit: Handle,
    unit_code: u32,
    player_code: u32,
    killer: Option<Handle>,
    dying: Option<Handle>,
    learned: Option<i32>,
) -> Result<(), ExecError> {
    let Some(owner) = it.units.get(unit).map(|u| u.owner) else {
        return Ok(()); // 已移出表：无主可发（单位级也不发——与死亡同规）
    };
    let unit_regs = it.events.unit_event_regs(unit, unit_code);
    let player_regs = it.events.player_unit_event_regs(owner, player_code);
    for (t, ev) in unit_regs {
        it.sched.push_firing(super::Firing {
            trigger: Some(t),
            unit: Some(unit),
            event: Some(ev),
            killer,
            dying,
            learned,
            ..Default::default()
        });
        let res = super::triggers::fire(it, t);
        it.sched.pop_firing();
        res?;
    }
    for (t, ev, filter) in player_regs {
        if let Some(f) = filter {
            it.sched.push_firing(super::Firing {
                unit: Some(unit), // filter 在触发器外：GetTriggeringTrigger 为 null
                player: Some(owner),
                event: Some(ev),
                killer,
                dying,
                learned,
                ..Default::default()
            });
            let pass = it.call_code(&f, 0);
            it.sched.pop_firing();
            if !matches!(pass?, Value::Bool(true)) {
                continue;
            }
        }
        it.sched.push_firing(super::Firing {
            trigger: Some(t),
            unit: Some(unit),
            player: Some(owner),
            event: Some(ev),
            killer,
            dying,
            learned,
            ..Default::default()
        });
        let res = super::triggers::fire(it, t);
        it.sched.pop_firing();
        res?;
    }
    Ok(())
}

/// 施法五相位事件分发（宿主施法管线调 [`Interp::fire_spell_event`]）：
/// 单位级先、玩家单位级后各按注册序（与死亡分发同序假设档）；
/// 玩家单位级带 filter 门与注册玩家上下文；施法上下文全程可见
/// 商店购物事件分发（购买链刀，宿主购买管线入口——`Interp::engine_buy_item`
/// 在完成金/库存/入包后调）：EVENT_PLAYER_UNIT_SELL_ITEM = 271
/// （War3Patch common.j 实证），**玩家单位级单通道**（单位级 SELL_ITEM
/// 码未证——common.j 的 EVENT_UNIT_SELL_ITEM 存在但真图零注册，v1 不发
/// 记假设档）。当事单位 = 售出商店（其主的触发器命中）；动作内
/// GetBuyingUnit/GetSellingUnit/GetSoldItem/GetTriggerUnit 全可见
pub(crate) fn fire_unit_sell_item(
    it: &mut super::Interp<'_>,
    shop: Handle,
    ctx: super::sched::SellCtx,
) -> Result<(), ExecError> {
    let Some(owner) = it.units.get(shop).map(|u| u.owner) else {
        return Ok(()); // 已移出表：无主可发（fire_unit_spell 同规）
    };
    let player_regs = it.events.player_unit_event_regs(owner, 271);
    for (t, ev, filter) in player_regs {
        if let Some(f) = filter {
            it.sched.push_firing(super::Firing {
                unit: Some(shop),
                player: Some(owner),
                event: Some(ev),
                sell: Some(ctx),
                ..Default::default()
            });
            let pass = it.call_code(&f, 0);
            it.sched.pop_firing();
            if !matches!(pass?, Value::Bool(true)) {
                continue;
            }
        }
        it.sched.push_firing(super::Firing {
            trigger: Some(t),
            unit: Some(shop),
            player: Some(owner),
            event: Some(ev),
            sell: Some(ctx),
            ..Default::default()
        });
        let res = super::triggers::fire(it, t);
        it.sched.pop_firing();
        res?;
    }
    Ok(())
}

/// 卖单位事件分发（175 刀卖单位链，`Interp::engine_buy_unit` 完成金/
/// 库存/创建后调）：EVENT_PLAYER_UNIT_SELL = 269（patch_common.j 探针
/// 实证；SELL_ITEM=271 的姊妹码）。与 271 同构：**玩家单位级单通道**
/// （单位级码未证真图零注册不发，假设档同 271）；当事单位 = 售出商店
/// （DotA 酒馆 = 中立主，UMI 全 16 槽注册由商店主槽命中）；动作内
/// GetBuyingUnit/GetSellingUnit/GetSoldUnit/GetTriggerUnit 全可见
pub(crate) fn fire_unit_sell(
    it: &mut super::Interp<'_>,
    shop: Handle,
    ctx: super::sched::SoldUnitCtx,
) -> Result<(), ExecError> {
    let Some(owner) = it.units.get(shop).map(|u| u.owner) else {
        return Ok(()); // 已移出表：无主可发（fire_unit_sell_item 同规）
    };
    let player_regs = it.events.player_unit_event_regs(owner, 269);
    for (t, ev, filter) in player_regs {
        if let Some(f) = filter {
            it.sched.push_firing(super::Firing {
                unit: Some(shop),
                player: Some(owner),
                event: Some(ev),
                sold_unit: Some(ctx),
                ..Default::default()
            });
            let pass = it.call_code(&f, 0);
            it.sched.pop_firing();
            if !matches!(pass?, Value::Bool(true)) {
                continue;
            }
        }
        it.sched.push_firing(super::Firing {
            trigger: Some(t),
            unit: Some(shop),
            player: Some(owner),
            event: Some(ev),
            sold_unit: Some(ctx),
            ..Default::default()
        });
        let res = super::triggers::fire(it, t);
        it.sched.pop_firing();
        res?;
    }
    Ok(())
}

pub(crate) fn fire_unit_spell(
    it: &mut super::Interp<'_>,
    unit: Handle,
    phase: SpellPhase,
    ctx: SpellCtx,
) -> Result<(), ExecError> {
    let Some(owner) = it.units.get(unit).map(|u| u.owner) else {
        return Ok(()); // 已移出表：无主可发（单位级也不发——与死亡同规）
    };
    let unit_regs = it.events.unit_event_regs(unit, phase.unit_code());
    let player_regs = it.events.player_unit_event_regs(owner, phase.player_code());
    for (t, ev) in unit_regs {
        it.sched.push_firing(super::Firing {
            trigger: Some(t),
            unit: Some(unit),
            event: Some(ev),
            spell: Some(ctx),
            ..Default::default()
        });
        let res = super::triggers::fire(it, t);
        it.sched.pop_firing();
        res?;
    }
    for (t, ev, filter) in player_regs {
        if let Some(f) = filter {
            it.sched.push_firing(super::Firing {
                unit: Some(unit), // filter 在触发器外：GetTriggeringTrigger 为 null
                player: Some(owner),
                event: Some(ev),
                spell: Some(ctx),
                ..Default::default()
            });
            let pass = it.call_code(&f, 0);
            it.sched.pop_firing();
            if !matches!(pass?, Value::Bool(true)) {
                continue;
            }
        }
        it.sched.push_firing(super::Firing {
            trigger: Some(t),
            unit: Some(unit),
            player: Some(owner),
            event: Some(ev),
            spell: Some(ctx),
            ..Default::default()
        });
        let res = super::triggers::fire(it, t);
        it.sched.pop_firing();
        res?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
