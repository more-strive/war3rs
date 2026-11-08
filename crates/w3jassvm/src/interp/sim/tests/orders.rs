//! 命令路由簇（285 拆分刀自 tests.rs 迁入）：路径 memo 分发、技能串路由、
//! ById 表路由与无串直连——278/279 刀命令面。夹具（MockBackend/bridged）
//! 与断言助手在 `super`。

use super::*;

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

/// 即时分岔路由（ADR-0017 分刀 2）：`Instant*` 家族走 *_instant 后端法
/// （stub override 后可分辨），非即时家族照旧走原法——默认委派只保
/// 缺席链路，路由面由此测试锁定
#[test]
fn instant_family_routes_to_instant_backend_methods() {
    use std::cell::RefCell;
    use std::rc::Rc;

    struct SplitRecorder {
        next_id: u32,
        log: Rc<RefCell<Vec<&'static str>>>,
    }
    impl SimBackend for SplitRecorder {
        fn advance(&mut self) {}
        fn spawn_unit(&mut self, _o: u8, _t: i32, _x: f32, _y: f32, _f: f32) -> u32 {
            self.next_id += 1;
            self.next_id
        }
        fn order_attack(&mut self, _u: u32, _t: u32) -> bool {
            self.log.borrow_mut().push("attack");
            true
        }
        fn order_move(&mut self, _u: u32, _x: f32, _y: f32) -> bool {
            self.log.borrow_mut().push("move");
            true
        }
        fn order_instant_attack(&mut self, _u: u32, _t: u32) -> bool {
            self.log.borrow_mut().push("i_attack");
            true
        }
        fn order_instant_move(&mut self, _u: u32, _x: f32, _y: f32) -> bool {
            self.log.borrow_mut().push("i_move");
            true
        }
    }

    let script = "
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native Player takes integer number returns player
native IssueTargetOrderById takes unit u, integer o, widget t returns boolean
native IssuePointOrderById takes unit u, integer o, real x, real y returns boolean
native IssueInstantTargetOrderById takes unit u, integer o, widget t, widget it returns boolean
native IssueInstantPointOrder takes unit u, string o, real x, real y, widget it returns boolean
globals
    unit u1
    unit u2
    boolean r_atk = false
    boolean r_move = false
    boolean r_iatk = false
    boolean r_imove = false
endglobals
function main takes nothing returns nothing
    set u1 = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
    set u2 = CreateUnit(Player(1), 'hfoo', 100.0, 0.0, 0.0)
    set r_atk = IssueTargetOrderById(u1, 851983, u2)
    set r_move = IssuePointOrderById(u1, 851986, 50.0, 60.0)
    set r_iatk = IssueInstantTargetOrderById(u1, 851983, u2, u2)
    set r_imove = IssueInstantPointOrder(u1, \"move\", 70.0, 80.0, u2)
endfunction";
    let prog = w3jass::parse(script).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut it = Interp::new();
    it.load(units);
    it.init_globals().expect("全局初始化");
    let log = Rc::new(RefCell::new(Vec::new()));
    it.set_sim_backend(Box::new(SplitRecorder {
        next_id: 0,
        log: Rc::clone(&log),
    }));
    it.call("main").expect("main");

    let boolg = |n: &str| matches!(it.global(n), Some(crate::Value::Bool(true)));
    assert!(boolg("r_atk") && boolg("r_move"));
    assert!(boolg("r_iatk") && boolg("r_imove"), "Instant 四变体全受理");
    assert_eq!(
        *log.borrow(),
        vec!["attack", "move", "i_attack", "i_move"],
        "Instant* 分岔到 instant 法、非即时照旧（受理序=脚本序）"
    );
}
