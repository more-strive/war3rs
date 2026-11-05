//! 单位状态域 native（UNIT_STATE/limitop 常量族 + 生命/魔法阈值事件）。
//!
//! 常量真相与第八刀 EVENT_* 同构（语料实证）：UNIT_STATE_* 是 common.j
//! 全局初始化式 `= ConvertUnitState(0)`（patch_common.j:411-414，码 0..3
//! = LIFE/MAX_LIFE/MANA/MAX_MANA）；limitop 族 `= ConvertLimitOp(0)`
//! （670-675 行，码 0..5 = LESS_THAN..NOT_EQUAL）。只实现两个 Convert
//! 转换 native，八个状态常量 + 六个比较常量零特判全数成真句柄。
//!
//! 状态值本体在单位域（units::Unit 的四个槽），本域管：码记账、阈值注册、
//! **写入边沿分发**——SetUnitState 每次写值后对本注册集做
//! `!holds(old) && holds(new)` 判定，进入条件才触发（出条件不触发）。
//! 官方死亡判词 `GetUnitState(u, LIFE) <= 0`（Blizzard.j:3308）与
//! KillUnit 归零 life 在单位域对齐。
//!
//! **假设而非实证**（记此处待定案，待探针地图定案）：
//! - 边沿触发：同一次写从界内到界内（如 250→200，LIMIT 300）不重发；
//!   出界再入界重发。真引擎社区共识如此；
//! - 阈值事件只挂 SetUnitState 写路径——KillUnit 归零 life 不分发阈值
//!   （只发死亡事件）；引擎内伤/伤害管线接进来时再定案；
//! - SetUnitState 写非正生命给活单位 = 死亡迁移（单位域执行，先阈值
//!   后死亡的分发序在此假设）；
//! - 状态事件无 Convert 常量族（EVENT_UNIT_* 之外的事件对象），故
//!   GetTriggerEventId 答 null——与 region 事件同规；
//! - 状态初值全 0（对象数据未接线）：Blizzard.j:3741/3746 对
//!   MAX_LIFE/MANA `> 0` 自带守卫，官方包装对零值安全；
//! - null/未知码的注册与查询 = 空转/零值（防御性，类型检查过的脚本
//!   到不了）。

use std::collections::HashMap;

use crate::value::{Handle, Value};
use crate::ExecError;

/// 状态码锚点：common.j Convert 调用的实参（411-414 行）
pub(crate) const LIFE: u32 = 0;
pub(crate) const MAX_LIFE: u32 = 1;
pub(crate) const MANA: u32 = 2;
pub(crate) const MAX_MANA: u32 = 3;
/// 索敌范围（**内部借道码**，非 common.j 公开 UNIT_STATE 面——Convert
/// 实参只有 0..3）：Get/SetUnitAcquireRange 的世界通道，VM 台账在
/// units::Unit.acquire_range、权威真值在世界 Def.aggro（objdata
/// acquisition_range）。走 unit_state 通道是既有 scalar 读写的最短路径
/// （168 刀；CU2 塔系统注册门 GetUnitAcquireRange!=0 的读面）
pub(crate) const ACQUIRE_RANGE: u32 = 4;

/// limitop 码锚点（common.j:670-675）
const OP_LESS: u32 = 0;
const OP_LESS_EQ: u32 = 1;
const OP_EQUAL: u32 = 2;
const OP_GREATER_EQ: u32 = 3;
const OP_GREATER: u32 = 4;
const OP_NOT_EQUAL: u32 = 5;

pub(crate) struct StateReg {
    pub(crate) trigger: Handle,
    pub(crate) unit: Handle,
    pub(crate) state: u32,
    pub(crate) op: u32,
    pub(crate) limit: f32,
}

/// 状态表：Convert 产物记账（两张码表只查不遍历）+ 阈值注册队列
/// （注册序 = 触发序依据，Vec 确定性纪律）
pub(crate) struct StateTable {
    state_codes: HashMap<u32, u32>,
    limitop_codes: HashMap<u32, u32>,
    regs: Vec<StateReg>,
}

/// limitop 判据（码 → 比较）。未知码防御性走不等（脚本侧到不了）
fn holds(op: u32, v: f32, limit: f32) -> bool {
    match op {
        OP_LESS => v < limit,
        OP_LESS_EQ => v <= limit,
        OP_EQUAL => v == limit,
        OP_GREATER_EQ => v >= limit,
        OP_GREATER => v > limit,
        _ => v != limit,
    }
}

impl StateTable {
    pub(crate) fn new() -> Self {
        Self {
            state_codes: HashMap::new(),
            limitop_codes: HashMap::new(),
            regs: Vec::new(),
        }
    }

    pub(crate) fn convert_state(&mut self, h: Handle, code: u32) {
        self.state_codes.insert(h.0, code);
    }

    pub(crate) fn convert_limitop(&mut self, h: Handle, code: u32) {
        self.limitop_codes.insert(h.0, code);
    }

    /// unitstate 句柄 → 状态码（单位域 Get/SetUnitState 共用）
    pub(crate) fn state_code(&self, h: Handle) -> Option<u32> {
        self.state_codes.get(&h.0).copied()
    }

    /// limitop 句柄 → 码（注册校验用）
    fn limitop_code(&self, h: Handle) -> Option<u32> {
        self.limitop_codes.get(&h.0).copied()
    }

    /// (unit, state) 的阈值注册快照（注册序）：(触发器, op 码, 阈值)
    fn regs_of(&self, unit: Handle, state: u32) -> Vec<(Handle, u32, f32)> {
        self.regs
            .iter()
            .filter(|r| r.unit == unit && r.state == state)
            .map(|r| (r.trigger, r.op, r.limit))
            .collect()
    }
}

impl Default for StateTable {
    fn default() -> Self {
        Self::new()
    }
}

/// 命中状态域 native → Some；None = 不是本域的，交给下一层分发
pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    let handle = |i: usize| args.get(i).and_then(Value::as_handle);
    let num = |i: usize| args.get(i).map_or(0.0, Value::as_num);
    let int = |i: usize| match args.get(i) {
        Some(Value::Int(v)) => *v,
        _ => 0,
    };
    let r = |v: Value| Some(Ok(v));
    match name {
        // 两个转换 native：新句柄 + 码记账（与事件域 Convert* 同规）
        "ConvertUnitState" => {
            let h = it.alloc_handle();
            it.states.convert_state(h, int(0).max(0) as u32);
            r(Value::Handle(h))
        }
        "ConvertLimitOp" => {
            let h = it.alloc_handle();
            it.states.convert_limitop(h, int(0).max(0) as u32);
            r(Value::Handle(h))
        }
        "TriggerRegisterUnitStateEvent" => {
            let (Some(t), Some(u), Some(s), Some(o)) = (handle(0), handle(1), handle(2), handle(3))
            else {
                return r(Value::Null);
            };
            // 四元校验：触发器/单位在场 + 状态码/limitop 码已知，缺一空转
            if it.sched.trigger(t).is_none()
                || it.units.get(u).is_none()
                || it.states.state_code(s).is_none()
                || it.states.limitop_code(o).is_none()
            {
                return r(Value::Null);
            }
            it.states.regs.push(StateReg {
                trigger: t,
                unit: u,
                state: it.states.state_code(s).unwrap_or(MAX_MANA),
                op: it.states.limitop_code(o).unwrap_or(OP_NOT_EQUAL),
                limit: num(4),
            });
            // 注册返回独立 event 对象（与事件域注册同规；无常量族 →
            // GetTriggerEventId 答 null，见模块注释）
            r(Value::Handle(it.alloc_handle()))
        }
        _ => None,
    }
}

/// 状态写入的边沿分发（单位域 SetUnitState 改完后调用）：进入判据的注册
/// 按注册序触发（Firing 带 unit 上下文 → 动作内 GetTriggerUnit 可见）
pub(crate) fn on_state_changed(
    it: &mut super::Interp<'_>,
    unit: Handle,
    code: u32,
    old: f32,
    new: f32,
) -> Result<(), ExecError> {
    for (t, op, limit) in it.states.regs_of(unit, code) {
        if !holds(op, old, limit) && holds(op, new, limit) {
            it.sched.push_firing(super::Firing {
                trigger: Some(t),
                unit: Some(unit),
                ..Default::default()
            });
            let res = super::triggers::fire(it, t);
            it.sched.pop_firing();
            res?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::{Interp, Value};

    const NATIVES: &str = "
native ConvertUnitState takes integer i returns unitstate
native ConvertLimitOp takes integer i returns limitop
native TriggerRegisterUnitStateEvent takes trigger whichTrigger, unit whichUnit, unitstate whichState, limitop opcode, real limitval returns event
native GetUnitState takes unit whichUnit, unitstate whichUnitState returns real
native SetUnitState takes unit whichUnit, unitstate whichUnitState, real newVal returns nothing
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native KillUnit takes unit whichUnit returns nothing
native CreateTrigger takes nothing returns trigger
native TriggerAddAction takes trigger whichTrigger, code actionFunc returns triggeraction
native TriggerRegisterUnitEvent takes trigger whichTrigger, unit whichUnit, unitevent whichEvent returns event
native ConvertUnitEvent takes integer i returns unitevent
constant native GetTriggerUnit takes nothing returns unit
native Player takes integer number returns player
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

    /// 生命阈值边沿触发（官方常量链：ConvertUnitState/ConvertLimitOp 产物
    /// 当全局存）：升入不触发（初值 0 已在判据内）→ 降入触发 → 界内续降
    /// 不重发 → 出界 → 再入重发；动作内 GetTriggerUnit 可见
    #[test]
    fn life_threshold_edge_trigger() {
        let it = load(
            "
globals
unitstate US_LIFE = null
limitop OP_LT = null
unit u = null
integer alarms = 0
boolean unit_ok = false
endglobals
function OnLow takes nothing returns nothing
    set alarms = alarms + 1
    set unit_ok = GetTriggerUnit() == u
endfunction
function main takes nothing returns nothing
    local trigger t = CreateTrigger()
    set US_LIFE = ConvertUnitState(0)
    set OP_LT = ConvertLimitOp(0)
    set u = CreateUnit(Player(1), 'hfoo', 0.0, 0.0, 0.0)
    call SetUnitState(u, US_LIFE, 500.0)
    call TriggerRegisterUnitStateEvent(t, u, US_LIFE, OP_LT, 300.0)
    call TriggerAddAction(t, function OnLow)
    call SetUnitState(u, US_LIFE, 250.0)
    call SetUnitState(u, US_LIFE, 200.0)
    call SetUnitState(u, US_LIFE, 400.0)
    call SetUnitState(u, US_LIFE, 250.0)
endfunction",
        );
        assert_eq!(int(&it, "alarms"), 2, "入界两次各发一次，界内续降/出界不发");
        assert!(
            matches!(it.global("unit_ok"), Some(Value::Bool(true))),
            "动作内 GetTriggerUnit = 当事单位"
        );
    }

    /// 判据族：EQUAL 恰命中（含 old==new 已在判据内不重发、离开再回重发）；
    /// MAX_MANA 等 max 槽也是普通可写状态槽
    #[test]
    fn equality_and_max_slots() {
        let it = load(
            "
globals
unitstate US_MANA = null
unitstate US_MAX_MANA = null
limitop OP_EQ = null
integer hits = 0
integer max_hits = 0
real max_after = -1.0
endglobals
function OnMana takes nothing returns nothing
    set hits = hits + 1
endfunction
function OnMax takes nothing returns nothing
    set max_hits = max_hits + 1
endfunction
function main takes nothing returns nothing
    local trigger t1 = CreateTrigger()
    local trigger t2 = CreateTrigger()
    local unit u = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
    set US_MANA = ConvertUnitState(2)
    set US_MAX_MANA = ConvertUnitState(3)
    set OP_EQ = ConvertLimitOp(2)
    call TriggerRegisterUnitStateEvent(t1, u, US_MANA, OP_EQ, 100.0)
    call TriggerAddAction(t1, function OnMana)
    call TriggerRegisterUnitStateEvent(t2, u, US_MAX_MANA, OP_EQ, 400.0)
    call TriggerAddAction(t2, function OnMax)
    call SetUnitState(u, US_MANA, 100.0)
    call SetUnitState(u, US_MANA, 100.0)
    call SetUnitState(u, US_MANA, 50.0)
    call SetUnitState(u, US_MANA, 100.0)
    call SetUnitState(u, US_MAX_MANA, 400.0)
    set max_after = GetUnitState(u, US_MAX_MANA)
endfunction",
        );
        assert_eq!(
            int(&it, "hits"),
            2,
            "恰命中两次：0→100 与 50→100；100→100 无边沿"
        );
        assert_eq!(int(&it, "max_hits"), 1, "max 槽同为普通状态槽");
        assert!(
            matches!(it.global("max_after"), Some(Value::Real(400.0))),
            "GetUnitState 读回写入值"
        );
    }

    /// 写非正生命 = 死亡迁移（先阈值后死亡的分发序）：阈值先响、死亡一次；
    /// 已死再写零不重发；KillUnit 归零 life（官方判词 LIFE<=0 自洽）
    #[test]
    fn zero_life_kills_after_thresholds() {
        let it = load(
            "
globals
unitstate US_LIFE = null
limitop OP_LT = null
unit a = null
unit b = null
integer alarms = 0
integer deaths = 0
real a_life = -1.0
real b_life = -1.0
endglobals
function OnLow takes nothing returns nothing
    set alarms = alarms + 1
endfunction
function OnDeath takes nothing returns nothing
    set deaths = deaths + 1
endfunction
function main takes nothing returns nothing
    local trigger t1 = CreateTrigger()
    local trigger t2 = CreateTrigger()
    set US_LIFE = ConvertUnitState(0)
    set OP_LT = ConvertLimitOp(0)
    set a = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
    call SetUnitState(a, US_LIFE, 500.0)
    call TriggerRegisterUnitStateEvent(t1, a, US_LIFE, OP_LT, 100.0)
    call TriggerAddAction(t1, function OnLow)
    call TriggerRegisterUnitEvent(t2, a, ConvertUnitEvent(53))
    call TriggerAddAction(t2, function OnDeath)
    call SetUnitState(a, US_LIFE, 0.0)
    set a_life = GetUnitState(a, US_LIFE)
    call SetUnitState(a, US_LIFE, 0.0)
    set b = CreateUnit(Player(0), 'hfoo', 1.0, 1.0, 0.0)
    call SetUnitState(b, US_LIFE, 777.0)
    call KillUnit(b)
    set b_life = GetUnitState(b, US_LIFE)
endfunction",
        );
        assert_eq!(
            int(&it, "alarms"),
            1,
            "500→0 入判据一次（0→0 已在判据内不发）"
        );
        assert_eq!(int(&it, "deaths"), 1, "写零迁移死亡一次；已死再写零不重发");
        assert!(
            matches!(it.global("a_life"), Some(Value::Real(0.0))),
            "写零死亡后 life = 0"
        );
        assert!(
            matches!(it.global("b_life"), Some(Value::Real(0.0))),
            "KillUnit 归零 life（777 → 0，官方判词自洽）"
        );
    }
}
