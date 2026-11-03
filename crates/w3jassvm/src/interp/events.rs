//! 单位事件域 native（Convert* 事件常量 + 单位/玩家单位事件注册 + 死亡同步触发）。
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
//! - 注册 natives 返回独立 event 对象句柄（与计时器事件注册同规）。
//!
//! **假设而非实证**（记此处待定案，待探针地图定案）：
//! - KillUnit 在击杀调用栈内**同步**分发死亡事件（社区共识），嵌套击杀
//!   递归再入（燃料预算封顶失控）；
//! - 同一单位死亡的触发序：单位级注册先于玩家单位级、同级按注册序；
//! - 玩家单位事件的 filter 在**事件分发时**求值（非注册时），false 则整个
//!   触发器不跑；filter 内 GetTriggerUnit 可见、GetTriggeringTrigger 为 null；
//! - 单位级事件里 GetTriggerPlayer 答 null（玩家单位级才答注册玩家）；
//! - 已死单位再 KillUnit 不重发（存活→死亡迁移才发）；触发器销毁后注册
//!   悬挂空转（与计时器 expire 绑定同规，见 triggers 模块）。

use std::collections::HashMap;
use std::rc::Rc;

use crate::value::{Handle, Value};
use crate::ExecError;

/// 事件码锚点：common.j Convert 调用的实参（引擎事件枚举值）
const UNIT_EVENT_DEATH: u32 = 53;
const PLAYER_UNIT_EVENT_DEATH: u32 = 20;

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

    /// 死亡触发快照（先快照后执行：回调里可再注册/销毁，不迭代活表）。
    /// 返回 (触发器, 常量句柄) 序列，按注册序
    pub(crate) fn unit_death_regs(&self, unit: Handle) -> Vec<(Handle, Handle)> {
        self.unit_events
            .iter()
            .filter(|r| r.unit == unit && r.code == UNIT_EVENT_DEATH)
            .map(|r| (r.trigger, r.event))
            .collect()
    }

    /// (触发器, 常量句柄, filter) 序列，按注册序
    pub(crate) fn player_unit_death_regs(
        &self,
        owner: Handle,
    ) -> Vec<(Handle, Handle, Option<Rc<str>>)> {
        self.player_unit_events
            .iter()
            .filter(|r| r.player == owner && r.code == PLAYER_UNIT_EVENT_DEATH)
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
        _ => None,
    }
}

/// 死亡事件分发（KillUnit 调用栈内同步再入）：单位级注册先、玩家单位级后，
/// 各按注册序；每条注册 = filter 门（玩家单位级）→ enabled 门 → 条件 → 动作
pub(crate) fn fire_unit_death(it: &mut super::Interp<'_>, unit: Handle) -> Result<(), ExecError> {
    let Some(owner) = it.units.get(unit).map(|u| u.owner) else {
        return Ok(()); // 已移出表：无主可发
    };
    let unit_regs = it.events.unit_death_regs(unit);
    let player_regs = it.events.player_unit_death_regs(owner);
    for (t, ev) in unit_regs {
        it.sched.push_firing(super::Firing {
            timer: None,
            trigger: Some(t),
            unit: Some(unit),
            player: None,
            event: Some(ev),
            region: None,
        });
        let res = super::triggers::fire(it, t);
        it.sched.pop_firing();
        res?;
    }
    for (t, ev, filter) in player_regs {
        if let Some(f) = filter {
            it.sched.push_firing(super::Firing {
                timer: None,
                trigger: None, // filter 在触发器外：GetTriggeringTrigger 为 null
                unit: Some(unit),
                player: Some(owner),
                event: Some(ev),
                region: None,
            });
            let pass = it.call_code(&f, 0);
            it.sched.pop_firing();
            if !matches!(pass?, Value::Bool(true)) {
                continue;
            }
        }
        it.sched.push_firing(super::Firing {
            timer: None,
            trigger: Some(t),
            unit: Some(unit),
            player: Some(owner),
            event: Some(ev),
            region: None,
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
constant native ConvertPlayerUnitEvent takes integer i returns playerunitevent
native CreateTrigger takes nothing returns trigger
native DestroyTrigger takes trigger whichTrigger returns nothing
native DisableTrigger takes trigger whichTrigger returns nothing
native TriggerAddAction takes trigger whichTrigger, code actionFunc returns triggeraction
native TriggerRegisterUnitEvent takes trigger whichTrigger, unit whichUnit, unitevent whichEvent returns event
native TriggerRegisterPlayerUnitEvent takes trigger whichTrigger, player whichPlayer, playerunitevent whichPlayerUnitEvent, boolexpr filter returns event
constant native GetTriggerUnit takes nothing returns unit
constant native GetTriggerPlayer takes nothing returns player
constant native GetTriggerEventId takes nothing returns eventid
native Filter takes code func returns filterfunc
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native KillUnit takes unit whichUnit returns nothing
native RemoveUnit takes unit whichUnit returns nothing
native Player takes integer number returns player
native GetPlayerId takes player whichPlayer returns integer
constant native GetOwningPlayer takes unit whichUnit returns player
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

    fn flag(it: &Interp<'_>, n: &str) -> bool {
        match it.global(n) {
            Some(Value::Bool(b)) => *b,
            o => panic!("{n} 应为布尔，实际 {o:?}"),
        }
    }

    /// 双通道注册齐发：单位级 + 玩家单位级各触发一次，上下文逐项对表——
    /// GetTriggerUnit / GetTriggerEventId（= 注册常量句柄）/ 单位级
    /// GetTriggerPlayer 为 null / filter 内可见当事单位 / 触发序 1→2
    #[test]
    fn death_fires_both_channels_with_context() {
        let it = load(
            "
globals
unit u = null
unitevent EVT_DEATH = null
playerunitevent PEVT_DEATH = null
integer unit_hits = 0
integer player_hits = 0
integer order = 0
boolean unit_ok = false
boolean unit_event_ok = false
boolean unit_player_null = false
boolean player_event_ok = false
integer owner_id = -1
boolean filter_saw_unit = false
endglobals
function DeathFilter takes nothing returns boolean
    set filter_saw_unit = GetTriggerUnit() == u
    return true
endfunction
function OnUnitDeath takes nothing returns nothing
    set unit_hits = unit_hits + 1
    set order = order * 10 + 1
    set unit_ok = GetTriggerUnit() == u
    set unit_event_ok = GetTriggerEventId() == EVT_DEATH
    set unit_player_null = GetTriggerPlayer() == null
endfunction
function OnPlayerUnitDeath takes nothing returns nothing
    set player_hits = player_hits + 1
    set order = order * 10 + 2
    set player_event_ok = GetTriggerEventId() == PEVT_DEATH
    set owner_id = GetPlayerId(GetTriggerPlayer())
endfunction
function main takes nothing returns nothing
    local trigger t1 = CreateTrigger()
    local trigger t2 = CreateTrigger()
    set u = CreateUnit(Player(2), 'hfoo', 0.0, 0.0, 0.0)
    set EVT_DEATH = ConvertUnitEvent(53)
    set PEVT_DEATH = ConvertPlayerUnitEvent(20)
    call TriggerRegisterUnitEvent(t1, u, EVT_DEATH)
    call TriggerAddAction(t1, function OnUnitDeath)
    call TriggerRegisterPlayerUnitEvent(t2, Player(2), PEVT_DEATH, Filter(function DeathFilter))
    call TriggerAddAction(t2, function OnPlayerUnitDeath)
    call KillUnit(u)
endfunction",
        );
        assert_eq!(int(&it, "unit_hits"), 1);
        assert_eq!(int(&it, "player_hits"), 1);
        assert_eq!(int(&it, "order"), 12, "单位级先于玩家单位级（假设档）");
        assert!(flag(&it, "unit_ok"), "GetTriggerUnit = 当事单位");
        // GetTriggerEventId = 注册所用常量句柄（脚本惯用法：与全局常量 == 成立）
        assert!(
            flag(&it, "unit_event_ok"),
            "GetTriggerEventId = 注册常量句柄"
        );
        assert!(
            flag(&it, "unit_player_null"),
            "单位级事件 GetTriggerPlayer 为 null"
        );
        assert!(flag(&it, "player_event_ok"));
        assert_eq!(int(&it, "owner_id"), 2, "玩家单位级答注册玩家");
        assert!(flag(&it, "filter_saw_unit"), "filter 内可见当事单位");
    }

    /// 三道门各自拦住：filter false 整体不跑、disabled 触发器不发、
    /// 他人玩家的注册不接本主单位
    #[test]
    fn gates_block_firing() {
        let it = load(
            "
globals
integer hits = 0
integer other_hits = 0
endglobals
function Hit takes nothing returns nothing
    set hits = hits + 1
endfunction
function OtherHit takes nothing returns nothing
    set other_hits = other_hits + 1
endfunction
function NoPass takes nothing returns boolean
    return false
endfunction
function main takes nothing returns nothing
    local unit u = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
    local trigger t1 = CreateTrigger()
    local trigger t2 = CreateTrigger()
    local trigger t3 = CreateTrigger()
    call TriggerRegisterPlayerUnitEvent(t1, Player(0), ConvertPlayerUnitEvent(20), Filter(function NoPass))
    call TriggerAddAction(t1, function Hit)
    call TriggerRegisterUnitEvent(t2, u, ConvertUnitEvent(53))
    call TriggerAddAction(t2, function Hit)
    call DisableTrigger(t2)
    call TriggerRegisterPlayerUnitEvent(t3, Player(1), ConvertPlayerUnitEvent(20), null)
    call TriggerAddAction(t3, function OtherHit)
    call KillUnit(u)
endfunction",
        );
        assert_eq!(int(&it, "hits"), 0, "filter false 与 disabled 都拦住");
        assert_eq!(
            int(&it, "other_hits"),
            0,
            "Player(1) 的注册不接 Player(0) 的单位"
        );
    }

    /// 只发一次：已死再 Kill 不重发；非死亡码注册无源不发；RemoveUnit 不是死亡
    #[test]
    fn death_fires_once_and_only_on_transition() {
        let it = load(
            "
globals
integer hits = 0
endglobals
function Hit takes nothing returns nothing
    set hits = hits + 1
endfunction
function main takes nothing returns nothing
    local unit u = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
    local unit v = CreateUnit(Player(0), 'hfoo', 1.0, 1.0, 0.0)
    local trigger t = CreateTrigger()
    local trigger td = CreateTrigger()
    call TriggerRegisterUnitEvent(t, u, ConvertUnitEvent(53))
    call TriggerAddAction(t, function Hit)
    call TriggerRegisterUnitEvent(td, u, ConvertUnitEvent(52))
    call TriggerAddAction(td, function Hit)
    call KillUnit(u)
    call KillUnit(u)
    call TriggerRegisterUnitEvent(t, v, ConvertUnitEvent(53))
    call RemoveUnit(v)
endfunction",
        );
        assert_eq!(
            int(&it, "hits"),
            1,
            "死亡一次；重复 Kill 不重发；码 52（DAMAGED）无源不发；Remove 不发"
        );
    }

    /// 嵌套击杀在当前回调内同步再入（快照制：迭代中改表不炸，序可推）
    #[test]
    fn nested_kill_reenters_synchronously() {
        let it = load(
            "
globals
unit u = null
unit other = null
integer hits = 0
string log = \"\"
endglobals
function OnDeath takes nothing returns nothing
    set hits = hits + 1
    set log = log + I2S(hits)
    if GetTriggerUnit() == u then
        call KillUnit(other)
    endif
endfunction
function main takes nothing returns nothing
    local trigger t = CreateTrigger()
    set u = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
    set other = CreateUnit(Player(0), 'hfoo', 5.0, 5.0, 0.0)
    call TriggerRegisterUnitEvent(t, u, ConvertUnitEvent(53))
    call TriggerRegisterUnitEvent(t, other, ConvertUnitEvent(53))
    call TriggerAddAction(t, function OnDeath)
    call KillUnit(u)
endfunction",
        );
        assert_eq!(int(&it, "hits"), 2, "嵌套击杀同步再入");
        assert_eq!(
            match it.global("log") {
                Some(Value::Str(s)) => s.to_string(),
                o => panic!("{o:?}"),
            },
            "12",
            "外层先记账 1，嵌套层 2——调用栈深度优先"
        );
    }
}
