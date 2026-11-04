//! sim 域测试：双向死亡同步链（3.5）——世界→VM 回灌翻死、VM→世界
//! despawn 与映射清理。backend 用共享日志的 Recorder 假实现（Rc 在装箱
//! 前共享，Box<dyn> 之后仍可断言调用面）

use std::cell::RefCell;
use std::rc::Rc;

use crate::{Interp, SimBackend, Value, WorldDeath};

/// 假后端：世界 id 顺序分配；despawn 调用进共享日志；死亡名单由测试预置
struct Recorder {
    next_id: u32,
    log: Rc<RefCell<Vec<u32>>>,
}

impl Recorder {
    fn new(log: Rc<RefCell<Vec<u32>>>) -> Self {
        Self { next_id: 1, log }
    }
}

impl SimBackend for Recorder {
    fn spawn_unit(&mut self, _owner: u8, _typeid: i32, _x: f32, _y: f32, _face: f32) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
    fn advance(&mut self) {}
    fn despawn_unit(&mut self, unit: u32) -> bool {
        self.log.borrow_mut().push(unit);
        true
    }
}

const SCRIPT: &str = "
native CreateTrigger takes nothing returns trigger
native ConvertUnitEvent takes integer i returns eventid
native TriggerRegisterUnitEvent takes trigger t, unit u, eventid e returns event
native TriggerAddAction takes trigger t, code handlerFunc returns triggeraction
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native Player takes integer i returns player
native KillUnit takes unit whichUnit returns nothing
native RemoveUnit takes unit whichUnit returns nothing
globals
integer deaths = 0
unit victim = null
unit bystander = null
endglobals
function OnDeath takes nothing returns nothing
    set deaths = deaths + 1
endfunction
function DoKill takes nothing returns nothing
    call KillUnit(victim)
endfunction
function DoRemove takes nothing returns nothing
    call RemoveUnit(victim)
endfunction
function main takes nothing returns nothing
    local trigger t = CreateTrigger()
    set victim = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
    set bystander = CreateUnit(Player(0), 'hfoo', 32.0, 0.0, 0.0)
    call TriggerRegisterUnitEvent(t, victim, ConvertUnitEvent(53))
    call TriggerAddAction(t, function OnDeath)
endfunction";

/// 装载 + 注入 backend 后执行 main（桥接后创建才落映射）
fn bridged() -> (Interp<'static>, Rc<RefCell<Vec<u32>>>) {
    let prog = w3jass::parse(SCRIPT).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut it = Interp::new();
    it.load(units);
    it.init_globals().expect("全局初始化");
    let log = Rc::new(RefCell::new(Vec::new()));
    it.set_sim_backend(Box::new(Recorder::new(Rc::clone(&log))));
    it.call("main").expect("main");
    (it, log)
}

fn int(it: &Interp<'_>, n: &str) -> i32 {
    match it.global(n) {
        Some(Value::Int(i)) => *i,
        o => panic!("{n} 应为整数，实际 {o:?}"),
    }
}

/// VM→世界腿：KillUnit 触发 despawn（世界 id 正确）+ 双向映射清理 +
/// 死亡事件照发（既有链不回归）
#[test]
fn kill_unit_despawns_world_side_and_cleans_mapping() {
    let (mut it, log) = bridged();
    assert_eq!(it.sim_bridged_units(), 2);
    it.call("DoKill").expect("DoKill");
    assert_eq!(*log.borrow(), vec![1], "首个创建单位的世界 id 是 1");
    assert_eq!(it.sim_bridged_units(), 1, "victim 映射应清理");
    assert_eq!(int(&it, "deaths"), 1, "死亡事件照发一次");
    // 已死再 Kill：不重发事件、不重复 despawn
    it.call("DoKill").expect("DoKill again");
    assert_eq!(int(&it, "deaths"), 1);
    assert_eq!(*log.borrow(), vec![1]);
}

/// VM→世界腿：RemoveUnit 同径（移除也清映射、despawn）
#[test]
fn remove_unit_despawns_world_side() {
    let (mut it, log) = bridged();
    it.call("DoRemove").expect("DoRemove");
    assert_eq!(*log.borrow(), vec![1]);
    assert_eq!(it.sim_bridged_units(), 1);
}

/// 世界→VM 腿：sync_world_deaths 翻死 victim + 点火死亡触发器；
/// 重复回灌（已死）空转不重发
#[test]
fn world_death_sync_flips_unit_and_fires_trigger() {
    let (mut it, _log) = bridged();
    it.sync_world_deaths(vec![WorldDeath {
        victim: 1,
        killer: None,
        grants: Vec::new(),
    }])
    .expect("sync");
    assert_eq!(int(&it, "deaths"), 1, "世界击杀点火单位级死亡注册");
    assert_eq!(it.sim_bridged_units(), 1, "victim 映射应清理");
    // 未映射的世界 id（未桥接/已清理）如实空转
    it.sync_world_deaths(vec![WorldDeath {
        victim: 999,
        killer: Some(1),
        grants: Vec::new(),
    }])
    .expect("sync 未映射");
    assert_eq!(int(&it, "deaths"), 1);
}
