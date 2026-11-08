//! 伤害域 native（UnitDamageTarget 单体伤害 + 受击事件分发 + 类型常量族）。
//!
//! 第十二刀：伤害是"扣血 → 受击事件 → 阈值 → 死亡"四连分发序的第一个
//! 引擎内伤害源，战斗语义的地基。第十三刀：UnitDamagePoint 落点伤害——
//! 圈内候选逐走单体链 + delay>0 的引擎侧延迟作业（native 侧定时作业
//! 首例，与计时器统一 (due, 布防序) 泵序）。语义锁（语料实证）：
//! - **受击只有单位级通道**：common.j 无 EVENT_PLAYER_UNIT_DAMAGED 常量
//!   （常量表全查无）——受击注册只走 TriggerRegisterUnitEvent + 码 52
//!   （patch_common.j:550），DotA 伤害检测系统逐单位注册之因；
//! - 目标参数是 `widget` 基型（common.j:1619——单位/可破坏物/物品共型）：
//!   本刀只有单位表，非单位 widget 答 false 不动表；
//! - GetEventDamage/GetEventDamageSource（common.j:1291/1292）读受击上下文。
//!
//! **假设而非实证**（记此处待定案，待探针地图定案）：
//! - 分发序：先扣血，再受击事件（handler 读到的 life 已是扣后值——
//!   "GetUnitState(t,LIFE)<=0 判击杀"惯用法成立），再阈值边沿（与
//!   SetUnitState 同判据），最后死亡迁移；
//! - 类型三元组（attacktype/damagetype/weapontype，码表 common.j:209-263）
//!   **透传不减免**——护甲/抗性表在对象数据侧，接线后按码减免；
//!   Convert*Type 三 native 只产身份句柄（无码记账：无分发需求，与
//!   事件/状态 Convert 族的差异如实记——那两族要按码匹配注册）；
//! - amount<=0 / 死亡或不在表的目标 / null 单位 → false 空转（引擎对
//!   无效伤害返回 false 的社区共识）；
//! - attack/ranged 布尔参透传（无攻击管线，语义位不消费）；
//! - UnitDamagePoint（common.j:1618；1.26 **无 UnitDamageArea**）：圈内
//!   候选 = in_range 判据（闭边界/平方距离/创建序）逐个走单体链；
//!   **delay>0 = 引擎侧延迟作业进时间泵**（与计时器同 (due, 布防序) 键
//!   统一排序——native 侧定时作业首例）；**快照在落地时取**（打的是落地
//!   瞬间在圈内的单位）；**圈内含来源单位**（引擎语义社区语焉不详，
//!   含之）——快照与含源两条都是假设档。

use crate::value::{Handle, Value};
use crate::ExecError;

/// 命中伤害域 native → Some；None = 不是本域的，交给下一层分发
pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    let handle = |i: usize| args.get(i).and_then(Value::as_handle);
    let num = |i: usize| args.get(i).map_or(0.0, Value::as_num);
    let r = |v: Value| Some(Ok(v));
    match name {
        // 类型常量工厂：纯身份句柄（码透明，见模块注释的透传档）
        "ConvertAttackType" | "ConvertDamageType" | "ConvertWeaponType" => {
            r(Value::Handle(it.alloc_handle()))
        }
        "UnitDamageTarget" => {
            let (Some(src), Some(tgt)) = (handle(0), handle(1)) else {
                return r(Value::Bool(false));
            };
            Some(apply_damage(it, src, tgt, num(2)).map(Value::Bool))
        }
        "UnitDamagePoint" => {
            // 实参序：unit, delay, radius, x, y, amount, attack, ranged, 三类型
            let Some(src) = handle(0) else {
                return r(Value::Bool(false));
            };
            let (delay, radius, x, y, amount) = (num(1), num(2), num(3), num(4), num(5));
            if it.units.get(src).is_none() || radius < 0.0 || amount <= 0.0 {
                return r(Value::Bool(false));
            }
            if delay > 0.0 {
                // 延迟落点：引擎侧作业进时间泵（与计时器同键同序），
                // 落地时才取圈快照（见模块注释的快照假设）
                it.sched.arm_damage(delay, src, x, y, radius, amount);
                return r(Value::Bool(true));
            }
            Some(apply_point(it, src, x, y, radius, amount).map(|_| Value::Bool(true)))
        }
        _ => None,
    }
}

/// 单体伤害全链（UnitDamageTarget 与区域伤害的落地作业共用）：
/// 校验 → 扣血 → 受击 → 阈值 → 死亡。false = 无效或不可伤（空转零事件）
fn apply_damage(
    it: &mut super::Interp<'_>,
    source: Handle,
    target: Handle,
    amount: f32,
) -> Result<bool, ExecError> {
    // 活着的单位目标才可伤（widget 其余基型走破坏物半杀链，其余如实 false）
    let Some(u) = it.units.get(target) else {
        return apply_destruct_damage(it, target, amount);
    };
    if !u.alive || !amount.is_finite() || amount <= 0.0 {
        return Ok(false);
    }
    if super::sim::invulnerability::read(it, target) {
        return Ok(false);
    }
    let old = super::sim::vitals::read(it, target, super::states::LIFE);
    let applied = super::sim::vitals::damage(it, source, target, amount);
    let new = applied.unwrap_or_else(|| (old - amount).max(0.0));
    if applied.is_some() && new >= old {
        return Ok(false); // 后端未落地伤害：不得伪造受伤/阈值事件
    }
    it.units.get_mut(target).expect("已检查").life = new;
    // 受击事件先行（handler 读扣后 life，见模块注释的分发序假设）
    fire_unit_damaged(it, source, target, amount)?;
    // 阈值边沿（与 SetUnitState 写路径同判据同通道）
    super::states::on_state_changed(it, target, super::states::LIFE, old, new)?;
    // 打空 = 死亡迁移（kill 归零 life，与 KillUnit 同规）
    if new <= 0.0 && it.units.kill(target) {
        // 世界侧同步移除 + 映射清理（3.5 双向死亡同步，与 KillUnit 同径）
        super::sim::on_unit_killed(it, target);
        // 伤害链击杀的击杀者 = 伤害来源（GetKillingUnit 答它——五十五刀）
        super::events::fire_unit_death(it, target, Some(source))?;
    }
    Ok(true)
}

/// 破坏物伤害半边（widget 臂解树——G2 余量「伤害半杀链」，G3 续刀）：
/// 树真值在世界（GetWidgetLife 同解析径），VM 无树态；hp 递减→≤0 走
/// 杀树单源（死亡集/遮挡迁出随流）。无世界映射（null/物品/未知）或无
/// 后端如实 false——诚实缺位优于伪伤（GetWidgetLife 同律）。树无受伤/
/// 阈值事件面（引擎同构：不 fire_unit_damaged）
fn apply_destruct_damage(
    it: &mut super::Interp<'_>,
    target: Handle,
    amount: f32,
) -> Result<bool, ExecError> {
    if !amount.is_finite() || amount <= 0.0 {
        return Ok(false);
    }
    let Some(world_id) = it.sim.destruct_of.get(&target.0).copied() else {
        return Ok(false);
    };
    let mut backend = it.sim.backend.take();
    let applied = backend
        .as_mut()
        .is_some_and(|b| b.damage_destructible(world_id, amount));
    it.sim.backend = backend;
    Ok(applied)
}

/// 区域伤害：圈内候选（in_range 闭边界/平方距离/创建序）逐个走单体链。
/// **快照在落地时取**（延迟作业打的是落地瞬间在圈内的单位）；**圈内含
/// 来源单位**——两条都是假设档，见模块注释
pub(crate) fn apply_point(
    it: &mut super::Interp<'_>,
    source: Handle,
    x: f32,
    y: f32,
    radius: f32,
    amount: f32,
) -> Result<(), ExecError> {
    for tgt in it.units.in_range(x, y, radius) {
        apply_damage(it, source, tgt, amount)?;
    }
    Ok(())
}

/// 受击事件分发（单位级单通道，注册序）：Firing 带伤害量/来源/当事单位/
/// 注册常量句柄——动作内 GetEventDamage/GetEventDamageSource/
/// GetTriggerUnit/GetTriggerEventId 全可见
pub(crate) fn fire_unit_damaged(
    it: &mut super::Interp<'_>,
    source: Handle,
    target: Handle,
    amount: f32,
) -> Result<(), ExecError> {
    for (t, ev) in it
        .events
        .unit_event_regs(target, super::events::UNIT_EVENT_DAMAGED)
    {
        it.sched.push_firing(super::Firing {
            trigger: Some(t),
            unit: Some(target),
            event: Some(ev),
            damage: Some(amount),
            damage_source: Some(source),
            ..Default::default()
        });
        let res = super::triggers::fire(it, t);
        it.sched.pop_firing();
        res?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::{Interp, Value};

    const NATIVES: &str = "
constant native ConvertUnitEvent takes integer i returns unitevent
constant native ConvertAttackType takes integer i returns attacktype
constant native ConvertDamageType takes integer i returns damagetype
constant native ConvertWeaponType takes integer i returns weapontype
native UnitDamageTarget takes unit whichUnit, widget target, real amount, boolean attack, boolean ranged, attacktype attackType, damagetype damageType, weapontype weaponType returns boolean
native UnitDamagePoint takes unit whichUnit, real delay, real radius, real x, real y, real amount, boolean attack, boolean ranged, attacktype attackType, damagetype damageType, weapontype weaponType returns boolean
native SetUnitX takes unit whichUnit, real newX returns nothing
constant native ConvertUnitState takes integer i returns unitstate
constant native ConvertLimitOp takes integer i returns limitop
native TriggerRegisterUnitStateEvent takes trigger whichTrigger, unit whichUnit, unitstate whichState, limitop opcode, real limitval returns event
native KillUnit takes unit whichUnit returns nothing
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native CreateTrigger takes nothing returns trigger
native TriggerAddAction takes trigger whichTrigger, code actionFunc returns triggeraction
native TriggerRegisterUnitEvent takes trigger whichTrigger, unit whichUnit, unitevent whichEvent returns event
constant native GetTriggerUnit takes nothing returns unit
constant native GetTriggerEventId takes nothing returns eventid
constant native GetEventDamage takes nothing returns real
constant native GetEventDamageSource takes nothing returns unit
constant native GetUnitState takes unit whichUnit, unitstate whichUnitState returns real
native SetUnitState takes unit whichUnit, unitstate whichUnitState, real newVal returns nothing
native Player takes integer number returns player
native I2S takes integer i returns string
";

    fn load(src: &str) -> Interp<'static> {
        let prog = w3jass::parse(&format!("{NATIVES}\n{src}")).expect("语法");
        let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
        let mut it = Interp::new();
        it.load(units);
        it.init_globals().expect("全局初始化");
        it.call("main").expect("main");
        it
    }

    fn int(it: &Interp<'_>, n: &str) -> i32 {
        match it.global(n) {
            Some(Value::Int(i)) => *i,
            o => panic!("{n} 应为整数，实际 {o:?}"),
        }
    }

    fn real(it: &Interp<'_>, n: &str) -> f32 {
        match it.global(n) {
            Some(Value::Real(v)) => *v,
            o => panic!("{n} 应为实数，实际 {o:?}"),
        }
    }

    /// 受击全链：真码 52 注册 → 伤害 → 事件触发一次，动作内四上下文
    /// （伤害量/来源/当事单位/事件常量句柄）+ 读到扣后 life
    #[test]
    fn damaged_fires_with_full_context() {
        let it = load(
            "
globals
unitstate US_LIFE = null
unit u = null
unit src = null
unitevent EVT_DAMAGED = null
integer hits = 0
boolean amount_ok = false
boolean source_ok = false
boolean target_ok = false
boolean event_ok = false
real life_seen = -1.0
endglobals
function OnDamaged takes nothing returns nothing
    set hits = hits + 1
    set amount_ok = GetEventDamage() == 50.5
    set source_ok = GetEventDamageSource() == src
    set target_ok = GetTriggerUnit() == u
    set event_ok = GetTriggerEventId() == EVT_DAMAGED
    set life_seen = GetUnitState(u, US_LIFE)
endfunction
function main takes nothing returns nothing
    local trigger t = CreateTrigger()
    set US_LIFE = ConvertUnitState(0)
    set EVT_DAMAGED = ConvertUnitEvent(52)
    set u = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
    set src = CreateUnit(Player(1), 'orkn', 5.0, 5.0, 0.0)
    call SetUnitState(u, US_LIFE, 100.0)
    call TriggerRegisterUnitEvent(t, u, EVT_DAMAGED)
    call TriggerAddAction(t, function OnDamaged)
    call UnitDamageTarget(src, u, 50.5, true, false, ConvertAttackType(0), ConvertDamageType(4), ConvertWeaponType(0))
endfunction",
        );
        assert_eq!(int(&it, "hits"), 1);
        assert!(
            matches!(it.global("amount_ok"), Some(Value::Bool(true))),
            "GetEventDamage = 伤害量"
        );
        assert!(
            matches!(it.global("source_ok"), Some(Value::Bool(true))),
            "GetEventDamageSource = 攻击方"
        );
        assert!(
            matches!(it.global("target_ok"), Some(Value::Bool(true))),
            "GetTriggerUnit = 受击方"
        );
        assert!(
            matches!(it.global("event_ok"), Some(Value::Bool(true))),
            "GetTriggerEventId = 注册常量句柄"
        );
        assert!(
            matches!(it.global("life_seen"), Some(Value::Real(49.5))),
            "handler 读扣后 life（100 − 50.5）"
        );
    }

    /// 四连分发序（受击 → 阈值 → 死亡）+ 打空迁移；同一刀内嵌套伤害可再入
    #[test]
    fn damage_chain_order_and_lethal() {
        let it = load(
            "
globals
unitstate US_LIFE = null
unit u = null
string log = \"\"
integer deaths = 0
boolean dmg_ok = false
endglobals
function OnDamaged takes nothing returns nothing
    set log = log + \"D\"
endfunction
function OnLow takes nothing returns nothing
    set log = log + \"T\"
endfunction
function OnDeath takes nothing returns nothing
    set deaths = deaths + 1
    set log = log + \"K\"
endfunction
function main takes nothing returns nothing
    local trigger t1 = CreateTrigger()
    local trigger t2 = CreateTrigger()
    local trigger t3 = CreateTrigger()
    set US_LIFE = ConvertUnitState(0)
    set u = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
    call SetUnitState(u, US_LIFE, 80.0)
    call TriggerRegisterUnitEvent(t1, u, ConvertUnitEvent(52))
    call TriggerAddAction(t1, function OnDamaged)
    call TriggerRegisterUnitStateEvent(t2, u, US_LIFE, ConvertLimitOp(0), 30.0)
    call TriggerAddAction(t2, function OnLow)
    call TriggerRegisterUnitEvent(t3, u, ConvertUnitEvent(53))
    call TriggerAddAction(t3, function OnDeath)
    set dmg_ok = UnitDamageTarget(u, u, 100.0, false, false, ConvertAttackType(0), ConvertDamageType(4), ConvertWeaponType(0))
    call UnitDamageTarget(u, u, 50.0, false, false, ConvertAttackType(0), ConvertDamageType(4), ConvertWeaponType(0))
endfunction",
        );
        assert_eq!(
            match it.global("log") {
                Some(Value::Str(s)) => s.to_string(),
                o => panic!("{o:?}"),
            },
            "DTK",
            "受击 → 阈值（80→0 过 30 线）→ 死亡的分发序；死单位再伤零事件"
        );
        assert_eq!(int(&it, "deaths"), 1, "打空迁移死亡一次");
        assert!(
            matches!(it.global("dmg_ok"), Some(Value::Bool(true))),
            "有效伤害答 true"
        );
    }

    /// 防御面：amount<=0 / 死亡目标 / null 单位都答 false 且零事件
    #[test]
    fn invalid_damage_is_false_and_silent() {
        let it = load(
            "
globals
unit u = null
integer hits = 0
boolean r_zero = true
boolean r_neg = true
boolean r_dead = true
boolean r_null = true
endglobals
function OnDamaged takes nothing returns nothing
    set hits = hits + 1
endfunction
function main takes nothing returns nothing
    local trigger t = CreateTrigger()
    set u = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
    call TriggerRegisterUnitEvent(t, u, ConvertUnitEvent(52))
    call TriggerAddAction(t, function OnDamaged)
    set r_zero = UnitDamageTarget(u, u, 0.0, false, false, ConvertAttackType(0), ConvertDamageType(4), ConvertWeaponType(0))
    set r_neg = UnitDamageTarget(u, u, -10.0, false, false, ConvertAttackType(0), ConvertDamageType(4), ConvertWeaponType(0))
    call KillUnit(u)
    set r_dead = UnitDamageTarget(u, u, 5.0, false, false, ConvertAttackType(0), ConvertDamageType(4), ConvertWeaponType(0))
    set r_null = UnitDamageTarget(null, u, 5.0, false, false, ConvertAttackType(0), ConvertDamageType(4), ConvertWeaponType(0))
endfunction",
        );
        assert_eq!(int(&it, "hits"), 0, "无效伤害零事件");
        for k in ["r_zero", "r_neg", "r_dead", "r_null"] {
            assert!(
                matches!(it.global(k), Some(Value::Bool(false))),
                "{k} 应为 false"
            );
        }
    }

    /// 即时落点伤害：圈内（闭边界）逐个走单体链，圈外单位不动——
    /// 边界等号与 in_range/rect 枚举同规
    #[test]
    fn point_damage_immediate_closed_boundary() {
        let it = load(
            "
globals
unit s = null
unit a = null
unit b = null
integer hits = 0
real life_a = -1.0
real life_b = -1.0
real life_s = -1.0
endglobals
function OnDamaged takes nothing returns nothing
    set hits = hits + 1
endfunction
function main takes nothing returns nothing
    local trigger t = CreateTrigger()
    set s = CreateUnit(Player(0), 'hfoo', 100.0, 0.0, 0.0)
    set a = CreateUnit(Player(0), 'hfoo', 5.0, 0.0, 0.0)
    set b = CreateUnit(Player(0), 'hfoo', 20.0, 0.0, 0.0)
    call SetUnitState(s, ConvertUnitState(0), 100.0)
    call SetUnitState(a, ConvertUnitState(0), 100.0)
    call SetUnitState(b, ConvertUnitState(0), 100.0)
    call TriggerRegisterUnitEvent(t, s, ConvertUnitEvent(52))
    call TriggerRegisterUnitEvent(t, a, ConvertUnitEvent(52))
    call TriggerRegisterUnitEvent(t, b, ConvertUnitEvent(52))
    call TriggerAddAction(t, function OnDamaged)
    call UnitDamagePoint(s, 0.0, 20.0, 0.0, 0.0, 30.0, false, false, ConvertAttackType(0), ConvertDamageType(4), ConvertWeaponType(0))
    set life_a = GetUnitState(a, ConvertUnitState(0))
    set life_b = GetUnitState(b, ConvertUnitState(0))
    set life_s = GetUnitState(s, ConvertUnitState(0))
endfunction",
        );
        assert_eq!(int(&it, "hits"), 2, "圈内两个单位各受击一次");
        assert_eq!(real(&it, "life_a"), 70.0, "圈内（距离 5）");
        assert_eq!(
            real(&it, "life_b"),
            70.0,
            "恰好落界（距离 20 = 半径，闭边界）"
        );
        assert_eq!(real(&it, "life_s"), 100.0, "圈外来源不动");
    }

    /// 延迟落点伤害：布防即返 true 不落伤；**快照在落地时取**——
    /// 布防后在圈内/圈外对调的两个单位，打的是落地瞬间的圈内者
    #[test]
    fn point_damage_delayed_snapshot_at_impact() {
        let mut it = load(
            "
globals
unit s = null
unit a = null
unit b = null
boolean armed_ok = false
real life_a_pre = -1.0
real life_a = -1.0
real life_b = -1.0
real life_s = -1.0
endglobals
function Walk takes nothing returns nothing
    call SetUnitX(a, 100.0)
    call SetUnitX(b, 10.0)
endfunction
function Read takes nothing returns nothing
    set life_a = GetUnitState(a, ConvertUnitState(0))
    set life_b = GetUnitState(b, ConvertUnitState(0))
    set life_s = GetUnitState(s, ConvertUnitState(0))
endfunction
function main takes nothing returns nothing
    set s = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
    set a = CreateUnit(Player(0), 'hfoo', 10.0, 0.0, 0.0)
    set b = CreateUnit(Player(0), 'hfoo', 100.0, 0.0, 0.0)
    call SetUnitState(s, ConvertUnitState(0), 100.0)
    call SetUnitState(a, ConvertUnitState(0), 100.0)
    call SetUnitState(b, ConvertUnitState(0), 100.0)
    set armed_ok = UnitDamagePoint(s, 0.5, 20.0, 0.0, 0.0, 30.0, false, false, ConvertAttackType(0), ConvertDamageType(4), ConvertWeaponType(0))
    set life_a_pre = GetUnitState(a, ConvertUnitState(0))
endfunction",
        );
        assert!(
            matches!(it.global("armed_ok"), Some(Value::Bool(true))),
            "布防即返 true"
        );
        assert_eq!(real(&it, "life_a_pre"), 100.0, "布防时伤害未落地");
        it.advance_clock(0.25).expect("半程泵");
        it.call("Walk").expect("Walk");
        it.advance_clock(0.25).expect("到点泵");
        it.call("Read").expect("Read");
        assert_eq!(
            real(&it, "life_a"),
            100.0,
            "布防时在圈内、落地时已出圈 → 不打"
        );
        assert_eq!(real(&it, "life_b"), 70.0, "布防时在圈外、落地时入圈 → 打");
        assert_eq!(real(&it, "life_s"), 70.0, "圆心来源在圈内（含源假设）");
    }

    /// 含源假设独立锁：圈内只有来源自己，即时落点伤害照打自己
    #[test]
    fn point_damage_includes_source() {
        let it = load(
            "
globals
unit u = null
integer hits = 0
real life_u = -1.0
endglobals
function OnDamaged takes nothing returns nothing
    set hits = hits + 1
endfunction
function main takes nothing returns nothing
    local trigger t = CreateTrigger()
    set u = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
    call SetUnitState(u, ConvertUnitState(0), 100.0)
    call TriggerRegisterUnitEvent(t, u, ConvertUnitEvent(52))
    call TriggerAddAction(t, function OnDamaged)
    call UnitDamagePoint(u, 0.0, 10.0, 0.0, 0.0, 25.0, false, false, ConvertAttackType(0), ConvertDamageType(4), ConvertWeaponType(0))
    set life_u = GetUnitState(u, ConvertUnitState(0))
endfunction",
        );
        assert_eq!(int(&it, "hits"), 1, "含源：自己受击一次");
        assert_eq!(real(&it, "life_u"), 75.0);
    }

    /// 破坏物伤害半边 e2e（G3 续刀——widget 臂解树，G2 余量「伤害半杀
    /// 链」）：CreateDestructable→UnitDamageTarget 递减读回→致死走杀树
    /// 单源（GetWidgetLife 0）→死树再伤如实 false。真值全在世界（VM 无
    /// 树态）；量化口径假设档见 destructs.rs
    #[test]
    fn unit_damage_target_resolves_destructable_targets() {
        use crate::interp::sim::{DestructibleSeedWire, DestructibleTemplateWire, SimBackend};

        /// 桩后端：模板表 + 树 hp 台账（伤害/读回/出生全走世界侧语义）
        struct TreeBackend {
            hp: std::collections::BTreeMap<u32, i32>,
        }
        impl SimBackend for TreeBackend {
            fn spawn_unit(&mut self, _: u8, _: i32, _: f32, _: f32, _: f32) -> u32 {
                0
            }
            fn advance(&mut self) {}
            fn destructible_template(&mut self, kind: [u8; 4]) -> Option<DestructibleTemplateWire> {
                (kind == *b"ATtr").then_some(DestructibleTemplateWire {
                    hp: 50,
                    blocks_path: true,
                    is_tree: true,
                })
            }
            fn spawn_destructible(&mut self, seed: DestructibleSeedWire) -> Option<u32> {
                let id = self.hp.len() as u32;
                self.hp.insert(id, seed.hp);
                Some(id)
            }
            fn damage_destructible(&mut self, id: u32, amount: f32) -> bool {
                let Some(hp) = self.hp.get_mut(&id) else {
                    return false;
                };
                if *hp == 0 {
                    return false; // 死树再伤如实拒（本测 603 行断言面）
                }
                let next = *hp - amount.round() as i32;
                *hp = next.max(0);
                true // 致死伤也算落地（真实现：≤0 路由杀树单源返 true）
            }
            fn destructible_life(&mut self, id: u32) -> Option<f32> {
                self.hp.get(&id).map(|&h| h as f32)
            }
        }

        let prog = w3jass::parse(&format!(
            "{}
native GetWidgetLife takes widget whichWidget returns real
native CreateDestructable takes integer objectid, real x, real y, real face, real scale, real variation returns destructable
globals
unit src = null
destructable tree = null
boolean hit_ok = false
boolean kill_ok = false
boolean dead_ok = false
real life_after_hit = -1.0
real life_after_kill = -1.0
endglobals
function main takes nothing returns nothing
    set src = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
    set tree = CreateDestructable('ATtr', 64.0, 64.0, 0.0, 1.0, 0)
    set hit_ok = UnitDamageTarget(src, tree, 20.0, true, false, ConvertAttackType(0), ConvertDamageType(4), ConvertWeaponType(0))
    set life_after_hit = GetWidgetLife(tree)
    set kill_ok = UnitDamageTarget(src, tree, 100.0, true, false, ConvertAttackType(0), ConvertDamageType(4), ConvertWeaponType(0))
    set life_after_kill = GetWidgetLife(tree)
    set dead_ok = UnitDamageTarget(src, tree, 5.0, true, false, ConvertAttackType(0), ConvertDamageType(4), ConvertWeaponType(0))
endfunction",
            NATIVES
        ))
        .expect("语法");
        let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
        let mut it = Interp::new();
        it.set_sim_backend(Box::new(TreeBackend {
            hp: Default::default(),
        }));
        it.load(units);
        it.init_globals().expect("全局初始化");
        it.call("main").expect("main");
        assert!(
            matches!(it.global("hit_ok"), Some(Value::Bool(true))),
            "活树可伤"
        );
        assert_eq!(real(&it, "life_after_hit"), 30.0, "50−20 递减读回");
        assert!(
            matches!(it.global("kill_ok"), Some(Value::Bool(true))),
            "致死伤成立"
        );
        assert_eq!(real(&it, "life_after_kill"), 0.0, "致死读回 0");
        assert!(
            matches!(it.global("dead_ok"), Some(Value::Bool(false))),
            "死树再伤如实拒"
        );
    }
}
