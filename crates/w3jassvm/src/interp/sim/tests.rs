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
    fn unit_initial_state(&mut self, typeid: i32) -> Option<crate::UnitInitialState> {
        // 'Hpal' 供英雄种子（大法师口径：14/17/19 + 1.8/1.0/3.2）
        (typeid == i32::from_be_bytes(*b"Hamg")).then_some(crate::UnitInitialState {
            max_life: 100.0,
            max_mana: 0.0,
            initial_mana: 0.0,
            class: crate::UnitClassification {
                is_hero: true,
                ..Default::default()
            },
            hero: Some(crate::HeroSeed {
                str: 14,
                agi: 17,
                int: 19,
                str_growth: 1.8,
                agi_growth: 1.0,
                int_growth: 3.2,
            }),
            native_abilities: Vec::new(),
            point_value: 0,
            stock_units: Vec::new(),
        })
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
native GetKillingUnit takes nothing returns unit
native GetHeroStr takes unit whichHero, boolean includeBonuses returns integer
native GetHeroInt takes unit whichHero, boolean includeBonuses returns integer
native AddHeroXP takes unit whichHero, integer xpToAdd, boolean showEyeCandy returns nothing
globals
integer deaths = 0
integer hero_str_at_birth = -1
integer hero_int_at_birth = -1
integer hero_str_after_xp = -1
integer hero_int_after_xp = -1
boolean killer_null = false
boolean killer_mapped = false
unit victim = null
unit bystander = null
endglobals
function OnDeath takes nothing returns nothing
    set deaths = deaths + 1
    set killer_null = GetKillingUnit() == null
    set killer_mapped = GetKillingUnit() == bystander
endfunction
function DoKill takes nothing returns nothing
    call KillUnit(victim)
endfunction
function DoRemove takes nothing returns nothing
    call RemoveUnit(victim)
endfunction
function main takes nothing returns nothing
    local trigger t = CreateTrigger()
    set victim = CreateUnit(Player(0), 'Hamg', 0.0, 0.0, 0.0)
    set bystander = CreateUnit(Player(0), 'hfoo', 32.0, 0.0, 0.0)
    call TriggerRegisterUnitEvent(t, victim, ConvertUnitEvent(53))
    call TriggerAddAction(t, function OnDeath)
    set hero_str_at_birth = GetHeroStr(victim, false)
    set hero_int_at_birth = GetHeroInt(victim, false)
endfunction
function GrowHero takes nothing returns nothing
    call AddHeroXP(victim, 100, false)
    set hero_str_after_xp = GetHeroStr(victim, false)
    set hero_int_after_xp = GetHeroInt(victim, false)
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

fn flag(it: &Interp<'_>, n: &str) -> bool {
    match it.global(n) {
        Some(Value::Bool(b)) => *b,
        o => panic!("{n} 应为布尔，实际 {o:?}"),
    }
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
    assert!(flag(&it, "killer_null"), "KillUnit 自杀路径无击杀者");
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
    assert!(flag(&it, "killer_null"), "无 killer 的世界死亡答 null");
    // 未映射的世界 id（未桥接/已清理）如实空转
    it.sync_world_deaths(vec![WorldDeath {
        victim: 999,
        killer: Some(1),
        grants: Vec::new(),
    }])
    .expect("sync 未映射");
    assert_eq!(int(&it, "deaths"), 1);
}

/// 三围急建档 + 小数成长累加器（3.5 提交 3）：出生即基值（目录经
/// unit_initial_state.hero 种子）；跨门槛升 1 级 → 1.8/3.2 成长按
/// floor 累计入账（+1/+3），未跨门槛的 agi(1.0) 也入（+1）
#[test]
fn hero_seed_grows_attributes_on_level_up() {
    let (mut it, _log) = bridged();
    assert_eq!(int(&it, "hero_str_at_birth"), 14, "急建档基值 STR");
    assert_eq!(int(&it, "hero_int_at_birth"), 19, "急建档基值 INT");
    it.call("GrowHero").expect("GrowHero");
    assert_eq!(int(&it, "hero_str_after_xp"), 15, "1.8 floor 累计 → +1");
    assert_eq!(int(&it, "hero_int_after_xp"), 22, "3.2 floor 累计 → +3");
}

/// 世界击杀带 killer（五十五刀）：killer 世界 id 经 handle_of 反查——
/// 死亡 handler 里 GetKillingUnit == 击杀者句柄（DotA 击杀记账的读面）
#[test]
fn world_death_maps_killer_handle() {
    let (mut it, _log) = bridged();
    it.sync_world_deaths(vec![WorldDeath {
        victim: 1,
        killer: Some(2), // bystander 的世界 id（Recorder 顺序分配）
        grants: Vec::new(),
    }])
    .expect("sync");
    assert_eq!(int(&it, "deaths"), 1);
    assert!(flag(&it, "killer_mapped"), "killer 反查到 bystander 句柄");
    assert!(!flag(&it, "killer_null"));
}

/// 3.4 UnitUseItem×3：物品 4CC 查名册首技能 → 世界施法闸（level=1、
/// 不经技能册闸）；Point 带点位、Target 带目标世界 id；无技能物品如实不施
#[test]
fn unit_use_item_routes_catalog_ability_into_cast_gate() {
    use crate::ItemInfo;
    use std::collections::HashMap;

    /// 施法记录后端：只记 cast_ability 调用面（unit, ability, level, target, point）。
    /// 类型别名拆层 = clippy type_complexity（六十五刀顺带修——提交时漏跑门禁的潜伏 lint）
    type CastLog = Vec<(u32, i32, u8, Option<u32>, Option<(f32, f32)>)>;
    struct CastRecorder {
        next_id: u32,
        log: Rc<RefCell<CastLog>>,
    }
    impl SimBackend for CastRecorder {
        fn advance(&mut self) {}
        fn spawn_unit(&mut self, _owner: u8, _typeid: i32, _x: f32, _y: f32, _face: f32) -> u32 {
            self.next_id += 1;
            self.next_id // 世界 id 顺序分配（对齐 Recorder 先例）
        }
        fn cast_ability(
            &mut self,
            unit: u32,
            ability: i32,
            level: u8,
            target: Option<u32>,
            point: Option<(f32, f32)>,
        ) -> bool {
            self.log
                .borrow_mut()
                .push((unit, ability, level, target, point));
            true
        }
    }

    let script = "
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native Player takes integer number returns player
native CreateItem takes integer itemid, real x, real y returns item
native UnitUseItem takes unit whichUnit, item itemToUse returns nothing
native UnitUseItemPoint takes unit whichUnit, item itemToUse, real x, real y returns nothing
native UnitUseItemTarget takes unit whichUnit, item itemToUse, widget target returns nothing
globals
    unit u1
    unit u2
    item wand
    item plain
endglobals
function main takes nothing returns nothing
    set u1 = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
    set u2 = CreateUnit(Player(1), 'hfoo', 100.0, 0.0, 0.0)
    set wand = CreateItem('dust', 0.0, 0.0)
    set plain = CreateItem('rat9', 0.0, 0.0)
endfunction
function use_plain takes nothing returns nothing
    call UnitUseItem(u1, plain)
endfunction
function use_no_target takes nothing returns nothing
    call UnitUseItem(u1, wand)
endfunction
function use_point takes nothing returns nothing
    call UnitUseItemPoint(u1, wand, 256.0, 512.0)
endfunction
function use_target takes nothing returns nothing
    call UnitUseItemTarget(u1, wand, u2)
endfunction";
    let prog = w3jass::parse(script).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut it = Interp::new();
    it.load(units);
    it.init_globals().expect("全局初始化");
    let log = Rc::new(RefCell::new(Vec::new()));
    it.set_sim_backend(Box::new(CastRecorder {
        next_id: 0,
        log: Rc::clone(&log),
    }));
    it.call("main").expect("main");
    let cc = |t: &str| u32::from_be_bytes(t.as_bytes().try_into().unwrap()) as i32;
    it.set_item_catalog(vec![
        (
            cc("dust"),
            ItemInfo {
                ability_ids: vec![cc("AIcd")],
                ..Default::default()
            },
        ),
        (cc("rat9"), ItemInfo::default()),
    ]);

    it.call("use_plain").expect("plain");
    assert!(log.borrow().is_empty(), "无技能物品如实不施");
    it.call("use_no_target").expect("no_target");
    it.call("use_point").expect("point");
    it.call("use_target").expect("target");
    let l = log.borrow();
    assert_eq!(l.len(), 3);
    assert_eq!(l[0], (1, cc("AIcd"), 1, None, None), "无目标形");
    assert_eq!(
        l[1],
        (1, cc("AIcd"), 1, None, Some((256.0, 512.0))),
        "点目标形"
    );
    assert_eq!(
        l[2],
        (1, cc("AIcd"), 1, Some(2), None),
        "单位目标形（世界 id 2）"
    );
    let _ = HashMap::<u8, u8>::new(); // 防 unused import 误加
}

/// 2.5 收官件：ConvertPathingType memo（同码同柄）+ IsTerrainPathable/
/// SetTerrainPathable 分发（码经 memo 反查路由到后端；Recorder 语义：
/// code==1 答 false、其余 true——锁 memo 反查不串码）
#[test]
fn pathing_dispatch_routes_via_memo() {
    use std::cell::RefCell;
    type PathReads = Rc<RefCell<Vec<(f32, f32, i32)>>>;
    type PathWrites = Rc<RefCell<Vec<(f32, f32, i32, bool)>>>;
    struct PathRecorder {
        reads: PathReads,
        writes: PathWrites,
    }
    impl SimBackend for PathRecorder {
        fn advance(&mut self) {}
        fn spawn_unit(&mut self, _o: u8, _t: i32, _x: f32, _y: f32, _f: f32) -> u32 {
            1
        }
        fn terrain_pathable(&mut self, x: f32, y: f32, code: i32) -> bool {
            self.reads.borrow_mut().push((x, y, code));
            code != 1
        }
        fn set_terrain_pathable(&mut self, x: f32, y: f32, code: i32, on: bool) {
            self.writes.borrow_mut().push((x, y, code, on));
        }
    }
    let script = "
native ConvertPathingType takes integer i returns pathingtype
native IsTerrainPathable takes real x, real y, pathingtype t returns boolean
native SetTerrainPathable takes real x, real y, pathingtype t, boolean flag returns nothing
globals
    pathingtype WALK = ConvertPathingType(1)
    pathingtype FLY = ConvertPathingType(2)
    boolean fly_read
    boolean walk_read
endglobals
function probe takes nothing returns nothing
    set fly_read = IsTerrainPathable(10.0, 20.0, FLY)
    set walk_read = IsTerrainPathable(10.0, 20.0, WALK)
    call SetTerrainPathable(30.0, 40.0, WALK, false)
endfunction
function main takes nothing returns nothing
endfunction";
    let prog = w3jass::parse(script).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut it = Interp::new();
    it.load(units);
    it.init_globals().expect("全局初始化");
    let reads = Rc::new(RefCell::new(Vec::new()));
    let writes = Rc::new(RefCell::new(Vec::new()));
    it.set_sim_backend(Box::new(PathRecorder {
        reads: Rc::clone(&reads),
        writes: Rc::clone(&writes),
    }));
    it.call("probe").expect("probe");
    // memo 反查正确：FLY(2) 答 true、WALK(1) 答 false
    let walk_read = matches!(it.global("walk_read"), Some(crate::Value::Bool(false)));
    let fly_read = matches!(it.global("fly_read"), Some(crate::Value::Bool(true)));
    assert!(
        walk_read,
        "WALKABILITY(1) 应路由为 code=1（Recorder 答 false）"
    );
    assert!(
        fly_read,
        "FLYABILITY(2) 应路由为 code=2（Recorder 答 true）"
    );
    assert_eq!(*reads.borrow(), vec![(10.0, 20.0, 2), (10.0, 20.0, 1)]);
    assert_eq!(*writes.borrow(), vec![(30.0, 40.0, 1, false)]);
}

/// 技能 order 串路由（3.11b）：已学技能 × 注入的 order 串表命中 → cast
/// （等级 = 技能册等级、目标/点按 Issue 变体）；未识串/空表 → false；
/// 基础命令四串（attack/move）仍优先——不落技能路由
#[test]
fn skill_order_strings_route_to_cast() {
    use std::cell::RefCell;
    use std::rc::Rc;

    type CastLog = Vec<(u32, i32, u8, Option<u32>, Option<(f32, f32)>)>;
    struct CastRecorder {
        next_id: u32,
        log: Rc<RefCell<CastLog>>,
    }
    impl SimBackend for CastRecorder {
        fn advance(&mut self) {}
        fn spawn_unit(&mut self, _o: u8, _t: i32, _x: f32, _y: f32, _f: f32) -> u32 {
            self.next_id += 1;
            self.next_id
        }
        fn cast_ability(
            &mut self,
            unit: u32,
            ability: i32,
            level: u8,
            target: Option<u32>,
            point: Option<(f32, f32)>,
        ) -> bool {
            self.log
                .borrow_mut()
                .push((unit, ability, level, target, point));
            true
        }
        // 基础命令默认 false：若攻击串误落技能路由，r_move 会变 true
        fn order_attack(&mut self, _u: u32, _t: u32) -> bool {
            false
        }
    }

    let script = "
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native Player takes integer number returns player
native UnitAddAbility takes unit u, integer a returns boolean
native IssueTargetOrder takes unit u, string o, widget t returns boolean
native IssueImmediateOrder takes unit u, string o returns boolean
native IssueTargetOrderById takes unit u, integer o, widget t returns boolean
globals
    unit u1
    unit u2
    boolean r_hit = false
    boolean r_miss = false
    boolean r_attack = true
    boolean r_imm = false
    boolean r_hit_id = false
endglobals
function main takes nothing returns nothing
    set u1 = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
    set u2 = CreateUnit(Player(1), 'hfoo', 100.0, 0.0, 0.0)
    call UnitAddAbility(u1, 'AHtb')
endfunction
function probe takes nothing returns nothing
    set r_hit = IssueTargetOrder(u1, \"thunderbolt\", u2)
    set r_miss = IssueTargetOrder(u1, \"frostnova\", u2)
    set r_attack = IssueTargetOrder(u1, \"attack\", u2)
    set r_imm = IssueImmediateOrder(u1, \"thunderbolt\")
    set r_hit_id = IssueTargetOrderById(u1, 852095, u2)
endfunction";
    let prog = w3jass::parse(script).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut it = Interp::new();
    it.load(units);
    it.init_globals().expect("全局初始化");
    let log = Rc::new(RefCell::new(Vec::new()));
    it.set_sim_backend(Box::new(CastRecorder {
        next_id: 0,
        log: Rc::clone(&log),
    }));
    it.call("main").expect("main");
    let ahtb = i32::from_be_bytes(*b"AHtb");
    it.set_ability_orders(vec![(ahtb, "thunderbolt".to_string())]);
    it.call("probe").expect("probe");

    let boolg = |n: &str| matches!(it.global(n), Some(crate::Value::Bool(true)));
    assert!(boolg("r_hit"), "order 串命中已学技能 → cast 成功");
    assert!(!boolg("r_miss"), "未识串（无对应技能）→ false");
    assert!(
        !boolg("r_attack"),
        "attack 走基础命令臂（Recorder 答 false）"
    );
    assert!(
        boolg("r_imm"),
        "ImmediateOrder 同串同样路由（target/point 皆 None）"
    );
    assert!(
        boolg("r_hit_id"),
        "ById 852095（thunderbolt，全表反查 277 刀翻真）→ cast 闭环"
    );
    let calls = log.borrow();
    assert_eq!(calls.len(), 3, "三次命中各一次 cast");
    assert_eq!(calls[0].1, ahtb, "命中技能 = AHtb");
    assert_eq!(calls[0].2, 1, "等级 = 技能册等级");
    assert!(calls[0].3.is_some(), "TargetOrder 带目标世界 id");
    assert!(calls[0].4.is_none(), "TargetOrder 无点");
    assert_eq!(calls[1].3, None, "Immediate 无目标");
    assert_eq!(calls[2].1, ahtb, "ById 与串形态同技同目标");
}

/// Issue\*OrderById 整型半边（3.11b）：id 经 OrderId2String 同源反查后
/// 复用串路由——基础命令段 0xD0000+动作码闭环（stop=851972/attack=851983/
/// move=851986）；无串 id 反查空 → 如实 false（FF4 宝石
/// `IssueImmediateOrderById(852625)`=AItb 显影尘，引擎内建表无串行
/// ——277 刀全表落定后该口径不变，「id→技能直连」归 aord 扩展另刀）；
/// Instant 四变体同径入令、instantTargetWidget 尾参 v1 忽略（队列差异
/// 记档余量）
#[test]
fn issue_order_by_id_routes_via_order_id_table() {
    struct OrderRecorder {
        next_id: u32,
        log: Rc<RefCell<Vec<&'static str>>>,
    }
    impl SimBackend for OrderRecorder {
        fn advance(&mut self) {}
        fn spawn_unit(&mut self, _o: u8, _t: i32, _x: f32, _y: f32, _f: f32) -> u32 {
            self.next_id += 1;
            self.next_id
        }
        fn order_stop(&mut self, _u: u32) -> bool {
            self.log.borrow_mut().push("stop");
            true
        }
        fn order_attack(&mut self, _u: u32, _t: u32) -> bool {
            self.log.borrow_mut().push("attack");
            true
        }
        fn order_move(&mut self, _u: u32, _x: f32, _y: f32) -> bool {
            self.log.borrow_mut().push("move");
            true
        }
        fn cast_ability(
            &mut self,
            _unit: u32,
            _ability: i32,
            _level: u8,
            _target: Option<u32>,
            _point: Option<(f32, f32)>,
        ) -> bool {
            self.log.borrow_mut().push("cast");
            true
        }
    }

    let script = "
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native Player takes integer number returns player
native IssueImmediateOrderById takes unit u, integer o returns boolean
native IssuePointOrderById takes unit u, integer o, real x, real y returns boolean
native IssueTargetOrderById takes unit u, integer o, widget t returns boolean
native IssueInstantTargetOrderById takes unit u, integer o, widget t, widget it returns boolean
native IssueInstantPointOrder takes unit u, string o, real x, real y, widget it returns boolean
globals
    unit u1
    unit u2
    boolean r_stop = false
    boolean r_atk = false
    boolean r_move = false
    boolean r_ff4_miss = true
    boolean r_inst_atk = false
    boolean r_inst_pt = false
endglobals
function main takes nothing returns nothing
    set u1 = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
    set u2 = CreateUnit(Player(1), 'hfoo', 100.0, 0.0, 0.0)
    set r_stop = IssueImmediateOrderById(u1, 851972)
    set r_atk = IssueTargetOrderById(u1, 851983, u2)
    set r_move = IssuePointOrderById(u1, 851986, 50.0, 60.0)
    set r_ff4_miss = IssueImmediateOrderById(u1, 852625)
    set r_inst_atk = IssueInstantTargetOrderById(u1, 851983, u2, u2)
    set r_inst_pt = IssueInstantPointOrder(u1, \"move\", 70.0, 80.0, u2)
endfunction";
    let prog = w3jass::parse(script).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut it = Interp::new();
    it.load(units);
    it.init_globals().expect("全局初始化");
    let log = Rc::new(RefCell::new(Vec::new()));
    it.set_sim_backend(Box::new(OrderRecorder {
        next_id: 0,
        log: Rc::clone(&log),
    }));
    it.call("main").expect("main");

    let boolg = |n: &str| matches!(it.global(n), Some(crate::Value::Bool(true)));
    assert!(
        boolg("r_stop"),
        "stop 段 id（0xD0000+4）反查命中 → order_stop"
    );
    assert!(boolg("r_atk"), "attack 段 id 反查命中 → order_attack");
    assert!(boolg("r_move"), "move 段 id 反查命中 → order_move");
    assert!(
        !boolg("r_ff4_miss"),
        "技能段 id（FF4 852625）反查空 → 如实 false"
    );
    assert!(
        boolg("r_inst_atk"),
        "InstantTargetOrderById 与 TargetOrderById 同径（尾参 instantTarget 忽略）"
    );
    assert!(
        boolg("r_inst_pt"),
        "InstantPointOrder 串形态直实参点（instantTargetWidget 尾参忽略）"
    );
    assert_eq!(
        *log.borrow(),
        vec!["stop", "attack", "move", "attack", "move"],
        "五次入令按序记账（cast 零命中——技能段 ById 反查空不走施法臂）"
    );
}

/// 无串 order id→技能直连（278 刀）：物品被动族（AItb 显影尘）的
/// ById 令不走串路由——引擎内表 id→ability + 技能册 code 命中即施，
/// **不依赖 aord 串注入**（AItb Profile 段无 Order= 键，勘察实证）。
/// FF4 宝石 `IssueImmediateOrderById(dummy, 852625)` 是真图调用点；
/// 防混淆：有串 id（852095）不落直连（走串路由）、未学者如实 false
#[test]
fn no_string_order_id_routes_direct_to_ability() {
    struct CastRecorder {
        next_id: u32,
        log: Rc<RefCell<Vec<i32>>>,
    }
    impl SimBackend for CastRecorder {
        fn advance(&mut self) {}
        fn spawn_unit(&mut self, _o: u8, _t: i32, _x: f32, _y: f32, _f: f32) -> u32 {
            self.next_id += 1;
            self.next_id
        }
        fn cast_ability(
            &mut self,
            _unit: u32,
            ability: i32,
            _level: u8,
            _target: Option<u32>,
            _point: Option<(f32, f32)>,
        ) -> bool {
            self.log.borrow_mut().push(ability);
            true
        }
    }

    let script = "
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native Player takes integer number returns player
native UnitAddAbility takes unit u, integer a returns boolean
native IssueImmediateOrderById takes unit u, integer o returns boolean
globals
    unit u1
    unit u2
    boolean r_hit = false
    boolean r_unlearned = true
    boolean r_stringed_miss = true
endglobals
function main takes nothing returns nothing
    set u1 = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
    set u2 = CreateUnit(Player(1), 'hfoo', 100.0, 0.0, 0.0)
    call UnitAddAbility(u1, 'AItb')
    set r_hit = IssueImmediateOrderById(u1, 852625)
    set r_unlearned = IssueImmediateOrderById(u2, 852625)
    set r_stringed_miss = IssueImmediateOrderById(u1, 852095)
endfunction";
    let prog = w3jass::parse(script).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut it = Interp::new();
    it.load(units);
    it.init_globals().expect("全局初始化");
    let log = Rc::new(RefCell::new(Vec::new()));
    it.set_sim_backend(Box::new(CastRecorder {
        next_id: 0,
        log: Rc::clone(&log),
    }));
    it.call("main").expect("main");

    let aitb = i32::from_be_bytes(*b"AItb");
    let boolg = |n: &str| matches!(it.global(n), Some(crate::Value::Bool(true)));
    assert!(boolg("r_hit"), "852625→AItb 直连命中（技能册 code 匹配）");
    assert!(
        !boolg("r_unlearned"),
        "u2 未学 AItb → 如实 false（直连要求技能册命中）"
    );
    assert!(
        !boolg("r_stringed_miss"),
        "有串 id（852095 thunderbolt）走串路由不误中直连——AItb 无 aord 串"
    );
    assert_eq!(*log.borrow(), vec![aitb], "恰一次 cast，命中 AItb");
}

/// 3.11c/3.8 余量：B 码世界 buff 对脚本可见 + `UnitRemoveAbility` 驱散。
/// 技能册 miss → `world_buff_level` 回退；Remove 两侧命中取或（技能册与
/// 世界 buff 各管各的）——真图显影尘 `GetUnitAbilityLevel(Bdet)` 轮询的语义面
#[test]
fn world_buff_level_fallback_and_dispel() {
    const BDET: i32 = i32::from_be_bytes(*b"Bdet");

    /// 世界 buff 假后端：预置 (unit 1, Bdet) 在身；驱散后查询归零
    struct BuffBackend {
        buffs: Vec<(u32, i32)>,
    }
    impl SimBackend for BuffBackend {
        fn spawn_unit(&mut self, _owner: u8, _typeid: i32, _x: f32, _y: f32, _face: f32) -> u32 {
            1
        }
        fn advance(&mut self) {}
        fn world_buff_level(&mut self, unit: u32, buff: i32) -> i32 {
            i32::from(self.buffs.contains(&(unit, buff)))
        }
        fn world_remove_buff(&mut self, unit: u32, buff: i32) -> bool {
            let before = self.buffs.len();
            self.buffs.retain(|&b| b != (unit, buff));
            self.buffs.len() != before
        }
    }

    let script = "
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native Player takes integer number returns player
native UnitAddAbility takes unit u, integer a returns boolean
native UnitRemoveAbility takes unit u, integer a returns boolean
native GetUnitAbilityLevel takes unit u, integer a returns integer
globals
    unit u
    integer lv_world = -1
    integer lv_after = -1
    boolean dispel_ok = false
    integer lv_register = 1
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'Hpal', 0.0, 0.0, 0.0)
    set lv_world = GetUnitAbilityLevel(u, 'Bdet')
    set dispel_ok = UnitRemoveAbility(u, 'Bdet')
    set lv_after = GetUnitAbilityLevel(u, 'Bdet')
    call UnitAddAbility(u, 'A000')
    set lv_register = GetUnitAbilityLevel(u, 'A000')
endfunction";
    let prog = w3jass::parse(script).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut it = Interp::new();
    it.load(units);
    it.init_globals().expect("全局初始化");
    it.set_sim_backend(Box::new(BuffBackend {
        buffs: vec![(1, BDET)],
    }));
    it.call("main").expect("main");
    let intg = |n: &str| match it.global(n) {
        Some(crate::Value::Int(v)) => *v,
        o => panic!("{n} 应为整数，实际 {o:?}"),
    };
    assert_eq!(intg("lv_world"), 1, "技能册 miss → 世界 buff 回退");
    assert!(
        matches!(it.global("dispel_ok"), Some(crate::Value::Bool(true))),
        "世界 buff 驱散命中（技能册无此码也返 true）"
    );
    assert_eq!(intg("lv_after"), 0, "驱散后世界查询答 0");
    assert_eq!(intg("lv_register"), 1, "技能册命中优先（学习技能等级）");
}

/// 幻象读回（幻象复制核刀）：假后端 illusion 位 → `IsUnitIllusion`
/// 真值；无桥接单位 false；create_illusion 钩返回新世界 id
#[test]
fn world_is_illusion_readback() {
    /// 幻象假后端：unit 1 是幻象；复制返回 2
    struct IllusionBackend {
        illusions: Vec<u32>,
        next: u32,
    }
    impl SimBackend for IllusionBackend {
        fn spawn_unit(&mut self, _owner: u8, _t: i32, _x: f32, _y: f32, _f: f32) -> u32 {
            let id = self.next;
            self.next += 1;
            id
        }
        fn advance(&mut self) {}
        fn world_is_illusion(&mut self, unit: u32) -> bool {
            self.illusions.contains(&unit)
        }
        fn world_create_illusion(
            &mut self,
            _source: u32,
            _lifetime: u32,
            _absorb: f32,
        ) -> Option<u32> {
            let id = self.next;
            self.next += 1;
            self.illusions.push(id);
            Some(id)
        }
    }

    let script = "
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native Player takes integer number returns player
native IsUnitIllusion takes unit whichUnit returns boolean
globals
    unit u
    unit ill
    boolean u_ill = true
    boolean ill_ill = false
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'H000', 0.0, 0.0, 0.0)
endfunction
";
    let prog = w3jass::parse(script).unwrap();
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut it = Interp::new();
    let backend = IllusionBackend {
        illusions: Vec::new(),
        next: 1,
    };
    it.set_sim_backend(Box::new(backend));
    it.load(units);
    it.init_globals().unwrap();
    it.call("main").unwrap();
    let u = match it.global("u") {
        Some(crate::Value::Handle(h)) => *h,
        o => panic!("u 应为单位句柄：{o:?}"),
    };
    // 源非幻象
    assert!(matches!(
        crate::interp::classify::native(&mut it, "IsUnitIllusion", &[crate::Value::Handle(u)], 0),
        Some(Ok(crate::Value::Bool(false)))
    ));
    // 经钩复制 → 幻象世界 id → 后端层真值 true（脚本侧句柄映射与
    // IsUnitIllusion(ill_handle) 真值归脚本消费刀——复制核只保证
    // 世界层标记与读回）
    let world = it.sim.world_of.get(&u.0).copied().unwrap();
    let ill_id = it
        .with_sim_backend(|b| b.world_create_illusion(world, 40, 0.5))
        .expect("复制应返回")
        .expect("后端应返回幻象 id");
    assert_ne!(ill_id, world, "新世界 id");
    assert!(
        it.with_sim_backend(|b| b.world_is_illusion(ill_id))
            .expect("在册"),
        "复制后幻象标记落位"
    );
    assert!(
        !it.with_sim_backend(|b| b.world_is_illusion(world))
            .expect("在册"),
        "源非幻象"
    );
}
