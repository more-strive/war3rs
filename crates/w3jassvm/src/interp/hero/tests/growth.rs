//! hero 域测试：属性读写 / XP-等级双向重算 / Suspend 门 / 剥级 / 技能点

use super::*;

#[test]
fn growth_follows_backend_and_vm_state() {
    use std::cell::RefCell;
    use std::rc::Rc;
    // 假后端：hero_stats_changed 调用进共享日志；派生读数按
    // (max_life, max_mana) = (str×10, int×5) 映射——VM 侧同步算术可断言
    type StatsCall = (i32, f32, f32, f32); // (typeid, str, agi, int)
    struct StatsRecorder {
        log: Rc<RefCell<Vec<StatsCall>>>,
    }
    impl crate::SimBackend for StatsRecorder {
        fn spawn_unit(&mut self, _o: u8, _t: i32, _x: f32, _y: f32, _f: f32) -> u32 {
            1
        }
        fn advance(&mut self) {}
        fn unit_initial_state(&mut self, typeid: i32) -> Option<crate::UnitInitialState> {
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
        fn hero_stats_changed(
            &mut self,
            _w: u32,
            typeid: i32,
            s: f32,
            a: f32,
            i: f32,
        ) -> Option<(f32, f32)> {
            self.log.borrow_mut().push((typeid, s, a, i));
            Some((s * 10.0, i * 5.0))
        }
    }
    let src = "
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native AddHeroXP takes unit h, integer xp, boolean c returns nothing
native SetHeroStr takes unit h, integer s, boolean p returns nothing
native GetHeroStr takes unit h, boolean b returns integer
native GetHeroAgi takes unit h, boolean b returns integer
native GetHeroInt takes unit h, boolean b returns integer
native GetUnitState takes unit u, unitstate s returns real
native ConvertUnitState takes integer i returns unitstate
globals
unit h
unit plain
integer s0 = 0
integer s1 = 0
integer a1 = 0
integer i1 = 0
real life0 = 0.0
real life1 = 0.0
real max0 = 0.0
real max1 = 0.0
endglobals
function main takes nothing returns nothing
set h = CreateUnit(Player(0), 'Hamg', 0.0, 0.0, 0.0)
set plain = CreateUnit(Player(0), 'hfoo', 64.0, 64.0, 0.0)
set s0 = GetHeroStr(h, true)
set life0 = GetUnitState(h, ConvertUnitState(0))
set max0 = GetUnitState(h, ConvertUnitState(1))
call AddHeroXP(h, 1000, false)
set s1 = GetHeroStr(h, true)
set a1 = GetHeroAgi(h, true)
set i1 = GetHeroInt(h, true)
set life1 = GetUnitState(h, ConvertUnitState(0))
set max1 = GetUnitState(h, ConvertUnitState(1))
endfunction
function bump takes nothing returns nothing
call SetHeroStr(h, 30, true)
endfunction
";
    let prog = w3jass::parse(&format!("{NATIVES}\n{src}")).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut it = Interp::new();
    it.load(units);
    it.init_globals().expect("全局初始化");
    let log = Rc::new(RefCell::new(Vec::new()));
    it.set_sim_backend(Box::new(StatsRecorder { log: log.clone() }));
    it.call("main").expect("main");

    // 升级批 = 单次点火（三围为成长后终值）；非英雄 plain 无档案不点火
    assert_eq!(log.borrow().len(), 1, "AddHeroXP 一批一次（hfoo 不点）");
    let (tid, s, a, i) = log.borrow()[0];
    assert_eq!(tid, i32::from_be_bytes(*b"Hamg"));
    assert_eq!(
        (s as i32, a as i32, i as i32),
        (int(&it, "s1"), int(&it, "a1"), int(&it, "i1"))
    );
    assert!(
        int(&it, "s1") > int(&it, "s0"),
        "成长入账（14 → 14+⌊n×1.8⌋）"
    );

    // VM 读数同步：max = str×10（后端映射），当前随差量平移（出生满血 → 仍满血）
    assert_eq!(
        real(&it, "max1"),
        int(&it, "s1") as f32 * 10.0,
        "MAX_LIFE 换新"
    );
    assert_eq!(real(&it, "life1"), real(&it, "max1"), "满血单位升级仍满血");
    assert!(real(&it, "max1") > real(&it, "max0"));
    assert_eq!(real(&it, "life0"), 100.0, "出生 = 后端出生态 max");

    // SetHeroStr 直写 → 第二次点火（直写侧的世界同步由此闭环）
    it.call("bump").expect("bump");
    assert_eq!(log.borrow().len(), 2, "直写同样点火");
    assert_eq!(log.borrow()[1].1 as i32, 30, "直写值进钩");
}

/// revive 保成长（97 刀 seed 建档式）：升级 → 死 → 复活，三围/派生读数
/// 不回摆基值（此前 seed 覆写 = 抹回 14/17/19 的缝）
#[test]
fn revive_preserves_grown_stats() {
    struct Blank;
    impl crate::SimBackend for Blank {
        fn spawn_unit(&mut self, _o: u8, _t: i32, _x: f32, _y: f32, _f: f32) -> u32 {
            1
        }
        fn advance(&mut self) {}
        fn unit_initial_state(&mut self, typeid: i32) -> Option<crate::UnitInitialState> {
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
    let src = "
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native AddHeroXP takes unit h, integer xp, boolean c returns nothing
native GetHeroStr takes unit h, boolean b returns integer
native KillUnit takes unit u returns nothing
native ReviveHero takes unit h, real x, real y, boolean c returns boolean
globals
integer grown = 0
integer revived = 0
endglobals
function main takes nothing returns nothing
local unit h = CreateUnit(Player(0), 'Hamg', 0.0, 0.0, 0.0)
call AddHeroXP(h, 1000, false)
set grown = GetHeroStr(h, true)
call KillUnit(h)
if ReviveHero(h, 0.0, 0.0, true) then
set revived = GetHeroStr(h, true)
endif
endfunction
";
    let prog = w3jass::parse(&format!("{NATIVES}\n{src}")).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut it = Interp::new();
    it.load(units);
    it.init_globals().expect("全局初始化");
    it.set_sim_backend(Box::new(Blank));
    it.call("main").expect("main");
    assert!(int(&it, "grown") > 14, "升级成长入账");
    assert_eq!(
        int(&it, "revived"),
        int(&it, "grown"),
        "复活不回摆（seed 建档式 + on_hero_stats 覆回）"
    );
}

/// 第二百零六刀：`SelectHeroSkill`（触发器快速学习）——首学入册 1 级 +
/// HERO_SKILL 双通道点火（GetLearnedSkill 上下文可读）+ 在册幂等不升级；
/// `engine_learn_skill` 首学分叉（玩家 + 按钮径：消点 + 入册 + 点火 +
/// 满级闸）；GetLearnedSkill 上下文外零值
#[test]
fn select_hero_skill_learns_and_fires() {
    let src = "
native CreateTrigger takes nothing returns trigger
native TriggerRegisterPlayerUnitEvent takes trigger whichTrigger, player whichPlayer, playerunitevent whichEvent, boolexpr filter returns nothing
native TriggerAddAction takes trigger whichTrigger, code actionFunc returns triggeraction
native ConvertPlayerUnitEvent takes integer i returns playerunitevent
native GetLearnedSkill takes nothing returns integer
native SelectHeroSkill takes unit whichHero, integer abilcode returns nothing
native GetUnitAbilityLevel takes unit whichUnit, integer abilcode returns integer
native GetHeroSkillPoints takes unit whichHero returns integer
globals
integer fired = 0
integer learned_code = -1
integer lv1 = -1
integer lv2 = -1
integer outside = -1
integer points_before = -1
integer points_after = -1
unit hero_handle = null
endglobals
function on_skill takes nothing returns nothing
    set fired = fired + 1
    set learned_code = GetLearnedSkill()
endfunction
function read_pts takes nothing returns nothing
    set points_before = GetHeroSkillPoints(hero_handle)
endfunction
function read_pts_after takes nothing returns nothing
    set points_after = GetHeroSkillPoints(hero_handle)
endfunction
function main takes nothing returns nothing
    local trigger t = CreateTrigger()
    local unit h
    call TriggerRegisterPlayerUnitEvent(t, Player(0), ConvertPlayerUnitEvent(42), null)
    call TriggerAddAction(t, function on_skill)
    set h = CreateUnit(Player(0), 'Hpal', 0.0, 0.0, 0.0)
    call SelectHeroSkill(h, 'A000')
    set lv1 = GetUnitAbilityLevel(h, 'A000')
    call SelectHeroSkill(h, 'A000')
    set lv2 = GetUnitAbilityLevel(h, 'A000')
    set outside = GetLearnedSkill()
    set hero_handle = h
endfunction
";
    let mut it = load(src);
    assert_eq!(int(&it, "fired"), 1, "首学点火一次（幂等不重复）");
    assert_eq!(
        int(&it, "learned_code"),
        i32::from_be_bytes(*b"A000"),
        "GetLearnedSkill 事件内 = 技能码"
    );
    assert_eq!(int(&it, "lv1"), 1, "首学入册 1 级");
    assert_eq!(int(&it, "lv2"), 1, "在册幂等不升级（原版口径）");
    assert_eq!(int(&it, "outside"), 0, "上下文外零值");

    // engine 径（玩家 + 按钮）：首学入册 + 消点 + 点火；满级后拒。
    // 出生 1 点且 SelectHeroSkill 免费 → engine 首学前恰剩 1 点
    let h = match it.global("hero_handle") {
        Some(Value::Handle(h)) => *h,
        g => panic!("hero_handle：{g:?}"),
    };
    it.call("read_pts").unwrap();
    assert_eq!(int(&it, "points_before"), 1, "SelectHeroSkill 不消点");
    assert!(
        it.engine_learn_skill(h, i32::from_be_bytes(*b"A001"), 1, 1)
            .expect("engine_learn_skill"),
        "首学放行（cur=0 不再拒——realpush 根因修复）"
    );
    assert_eq!(int(&it, "fired"), 2, "engine 首学也点火");
    assert_eq!(
        int(&it, "learned_code"),
        i32::from_be_bytes(*b"A001"),
        "事件上下文是 engine 技能码"
    );
    it.call("read_pts_after").unwrap();
    assert_eq!(int(&it, "points_after"), 0, "engine 径消点");
    // 满级闸（max=1 已达）+ 无点闸（0 点）——拒且不再点火
    assert!(
        !it.engine_learn_skill(h, i32::from_be_bytes(*b"A001"), 1, 1)
            .expect("engine_learn_skill"),
        "已满级拒"
    );
    assert!(
        !it.engine_learn_skill(h, i32::from_be_bytes(*b"A002"), 1, 1)
            .expect("engine_learn_skill"),
        "无点拒（首学同样过点闸）"
    );
    assert_eq!(int(&it, "fired"), 2, "拒径不点火");
}

/// 技能三围层（属性加点刀）：Aamk 族阶梯随学/忘/升降级整表重算——
/// 五突变出口（Add/Remove/SetLevel/Inc|Dec + SelectHeroSkill 首学）、
/// 分臂不动（false 纯基值）、与装备层互不污染。
/// 阶梯注入序 = 生产序（config/main 前 set_ability_stats）
#[test]
fn skill_stats_layer_tracks_ladder_across_mutations() {
    let src = r#"
globals
unit h
integer base_s
integer after_add
integer after_set
integer after_dec
integer after_rm
integer after_sel
endglobals
function main takes nothing returns nothing
    set h = CreateUnit(Player(0), 'H000', 0.0, 0.0, 0.0)
    call SetHeroStr(h, 10, true)
    set base_s = GetHeroStr(h, false)
    call UnitAddAbility(h, 'Aamk')
    set after_add = GetHeroStr(h, true)
    call SetUnitAbilityLevel(h, 'Aamk', 3)
    set after_set = GetHeroStr(h, true)
    call DecUnitAbilityLevel(h, 'Aamk')
    set after_dec = GetHeroStr(h, true)
    call UnitRemoveAbility(h, 'Aamk')
    set after_rm = GetHeroStr(h, true)
    // SelectHeroSkill 首学出口（独立单位）：1 级阶梯
    set h = CreateUnit(Player(0), 'H001', 0.0, 0.0, 0.0)
    call SetHeroStr(h, 5, true)
    call SelectHeroSkill(h, 'Aamk')
    set after_sel = GetHeroStr(h, true)
endfunction
"#;
    let prog = w3jass::parse(&format!(
        "{NATIVES}
{src}"
    ))
    .expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut it = Interp::new();
    // Aamk 三级阶梯（agi,int,str——HeroAttributeBonus 字段序；本测只
    // 写 str 列，agi/int 恒 0 证「非本列不串」）
    it.set_ability_stats(vec![(
        i32::from_be_bytes(*b"Aamk"),
        vec![(0, 0, 3), (0, 0, 6), (0, 0, 9)],
    )]);
    it.load(units);
    it.init_globals().expect("全局初始化");
    it.call("main").expect("main");

    let g = |n: &str| match it.global(n) {
        Some(Value::Int(v)) => *v,
        o => panic!("{n} 应为整数，实际 {o:?}"),
    };
    assert_eq!(g("base_s"), 10, "分臂 false = 纯基值");
    assert_eq!(g("after_add"), 13, "Add 首学 1 级：基值+3");
    assert_eq!(g("after_set"), 19, "SetLevel 3 级：基值+9");
    assert_eq!(g("after_dec"), 16, "Dec 回 2 级：基值+6");
    assert_eq!(g("after_rm"), 10, "Remove 整表重算回退");
    assert_eq!(g("after_sel"), 8, "SelectHeroSkill 首学出口：5+3");
    // 合成读数（stats——世界派生链口径）同步三层
    let h2 = match it.global("h") {
        Some(Value::Handle(h)) => *h,
        _o => panic!("h 应为单位句柄"),
    };
    assert_eq!(
        it.hero_stats(h2).map(|s| s.0),
        Some(8),
        "stats() 三层合成含技能层"
    );
    assert_eq!(
        it.hero_base_stats(h2).map(|s| s.0),
        Some(5),
        "纯基值读回不含技能层"
    );
}
