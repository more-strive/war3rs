//! 学技能全链（真人操作链第二刀验收件）：玩家 `LearnSkill` 令 → 世界
//! 旁路入队 → 桥泵消费 → `engine_learn_skill`（四闸：册内/上限/点数/
//! 习得门槛；`UnitModifySkillPoints(-1)` + `IncUnitAbilityLevel` 与脚本
//! 侧 native 同径）。观测面走 `hero_panels`（skill_points + 技能册——
//! 本刀同链下发面，面板读回即引擎记账真值）。能力效果语义不在本链
//! 验证范围；夹具与 useitem.rs 同款纪律（合成 4CC + 极简目录）。

use crate::backend::tests::data;
use crate::ScriptedGame;
use w3jassvm::Interp;
use w3objdata::UnitCatalog;
use w3sim::{Arena, Order, World};

const ALRN: i32 = i32::from_be_bytes(*b"ALrn");
/// 目录缺行探针：进技能册（UnitAddAbility）但**不**入 AbilityCatalog——
/// 泵的 learn_caps miss 路径（缺数据不放开）
const AMSX: i32 = i32::from_be_bytes(*b"Amsx");

/// 组装学技局：u（玩家 0，目录英雄——面板提取要过 is_hero 分类）册内
/// 预置 ALrn/Amsx 各 1 级；目录 levels=3 / reqLevel=1（首触建档即 1 级，
/// 门槛恒过——专测上限/点数/缺行三闸；levels=3 给出生点首学 1→2 后留
/// 消点升级空间，179 刀）。泄漏持有与 useitem.rs 同款纪律
fn learn_game() -> &'static mut ScriptedGame<'static> {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native UnitAddAbility takes unit whichUnit, integer abilityId returns boolean
native UnitModifySkillPoints takes unit whichHero, integer skillPointDelta returns boolean
native AddHeroXP takes unit whichHero, integer xpToAdd, boolean showEyeCandy returns nothing
globals
unit u
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
    call UnitAddAbility(u, 'ALrn')
    call UnitAddAbility(u, 'Amsx')
endfunction
function give2 takes nothing returns nothing
    call UnitModifySkillPoints(u, 2)
endfunction
function xp900 takes nothing returns nothing
    call AddHeroXP(u, 900, false)
endfunction

function to_l2 takes nothing returns nothing
    call SetUnitAbilityLevel(u, 'Aamk', 2)
endfunction
"#,
    )
    .unwrap();
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![program]));
    let mut vm = Interp::new();
    vm.load(units);
    vm.init_globals().unwrap();
    let mut catalog = UnitCatalog::default();
    // is_hero：世界分类 + hero 表播种（面板提取与 GetHeroSkillPoints 记账
    // 都以此为准）——合成目录里的最小英雄标记
    catalog.units.insert(
        *b"H000",
        w3objdata::UnitData {
            is_hero: true,
            ..data()
        },
    );
    let mut abils = w3objdata::AbilityCatalog::default();
    abils.abilities.insert(
        *b"ALrn",
        w3objdata::AbilityData {
            levels: 3,
            req_level: 1,
            ..Default::default()
        },
    );
    let game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    )
    .with_abilities(&abils);
    Box::leak(Box::new(game))
}

fn world_id(g: &ScriptedGame<'_>, name: &str) -> u32 {
    match g.vm().global(name).unwrap() {
        w3jassvm::Value::Handle(h) => g.vm().world_id_of(*h).unwrap(),
        _ => panic!("{name} 应为单位句柄"),
    }
}

/// 面板观测（本刀下发面）：`(技能点, [(4CC, 级)])`
fn panel(g: &mut ScriptedGame<'_>) -> (i32, Vec<(i32, u8)>) {
    let mut rows = g.hero_panels();
    assert_eq!(rows.len(), 1, "一英雄一面板");
    let r = rows.remove(0);
    (r.skill_points, r.abilities)
}

fn lvl(abilities: &[(i32, u8)], code: i32) -> i32 {
    abilities
        .iter()
        .find(|(c, _)| *c == code)
        .map(|(_, l)| i32::from(*l))
        .unwrap_or(0)
}

/// 全链五段：出生点首学（179 刀）→ 无点拒 → 消点升级 → 满级拒 →
/// 目录缺行跳过；末尾验旁路队列已清。拒均静默（无副作用、无 Err——
/// 拒因回执是 169 台账余量）
#[test]
fn learn_skill_order_pumps_into_engine_learn() {
    let game = learn_game();
    game.call("main").unwrap();
    let u = world_id(game, "u");
    let order = |ability: i32| Order::LearnSkill { unit: u, ability };

    // 出生点（179 刀）：册内 ALrn 1 级 + 出生 1 点 → 首学即成
    //（sp 1→0、级 1→2）
    game.world().apply(order(ALRN)).unwrap();
    game.step().unwrap();
    let (sp, ab) = panel(game);
    assert_eq!((sp, lvl(&ab, ALRN)), (0, 2), "出生点消点首学");

    // 无点：泵消费了令，引擎点数闸拒——级/点都不动
    game.world().apply(order(ALRN)).unwrap();
    game.step().unwrap();
    let (sp, ab) = panel(game);
    assert_eq!((sp, lvl(&ab, ALRN)), (0, 2), "无点静默拒");

    // 授点 2 → 学 ALrn：2→3 级、点 2→1（IncUnitAbilityLevel native 同径）
    game.call("give2").unwrap();
    game.world().apply(order(ALRN)).unwrap();
    game.step().unwrap();
    let (sp, ab) = panel(game);
    assert_eq!((sp, lvl(&ab, ALRN)), (1, 3), "消点 + 升级");

    // 满级：levels=3 已到顶，有点也不再升
    game.world().apply(order(ALRN)).unwrap();
    game.step().unwrap();
    let (sp, ab) = panel(game);
    assert_eq!((sp, lvl(&ab, ALRN)), (1, 3), "满级静默拒");

    // 目录缺行：Amsx 在册但 learn_caps 无此行——泵跳过（缺数据不放开）
    game.world().apply(order(AMSX)).unwrap();
    game.step().unwrap();
    let (sp, ab) = panel(game);
    assert_eq!((sp, lvl(&ab, AMSX)), (1, 1), "缺行跳过");

    assert!(
        game.world().drain_learn_requests().is_empty(),
        "泵已消费旁路队列"
    );
}

/// 升级赠点（179 刀）：AddHeroXP 升级批每级 +1，经 hero_panels 观测面
/// 下发（真人面板 = 引擎记账真值）；赠点花得出（消点升级同径）
#[test]
fn levelup_grants_points_visible_on_panel() {
    let game = learn_game();
    game.call("main").unwrap();
    let u = world_id(game, "u");
    let order = |ability: i32| Order::LearnSkill { unit: u, ability };

    // 出生点先消（首学 1→2）→ 0 点、级 2
    game.world().apply(order(ALRN)).unwrap();
    game.step().unwrap();
    let (sp, ab) = panel(game);
    assert_eq!((sp, lvl(&ab, ALRN)), (0, 2), "出生点已消");

    // +900 XP：级 1→4（默认门槛 100/300/600）→ 赠 3 点，面板同帧可见
    game.call("xp900").unwrap();
    let (sp, ab) = panel(game);
    assert_eq!((sp, lvl(&ab, ALRN)), (3, 2), "升级批赠 3 点（面板即真值）");

    // 赠点花得出：学 ALrn 2→3（消 1 点）
    game.world().apply(order(ALRN)).unwrap();
    game.step().unwrap();
    let (sp, ab) = panel(game);
    assert_eq!((sp, lvl(&ab, ALRN)), (2, 3), "赠点消点升级");
}

/// 技能三围层桥转换（属性加点刀）：`with_abilities` 把目录 `hero_stats`
/// 阶梯**整级枚举搬运**进 VM（空洞在目录层 hero_attribute_bonus 内插
/// 抹平）。夹具：合成 4 级阶梯、L2 挖洞（L1=3 / L3=9 → 内插 L2=6），
/// UnitAddAbility 首学即得内插后的 1 级值；无 hero_stats 的普通行
/// 不产生条目（另一单位对照组合成不动）。
#[test]
fn ability_ladder_conversion_feeds_skill_stats_layer() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native UnitAddAbility takes unit whichUnit, integer abilityId returns boolean
native SetHeroStr takes unit whichHero, integer newStr, boolean permanent returns nothing
native GetHeroStr takes unit whichHero, boolean includeBonuses returns integer
globals
unit u
unit v
integer s0
integer s1
integer v0
integer v1
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
    set v = CreateUnit(Player(0), 'H001', 160.0, 128.0, 0.0)
    call SetHeroStr(u, 7, true)
    call SetHeroStr(v, 7, true)
    set s0 = GetHeroStr(u, true)
    set v0 = GetHeroStr(v, true)
    call UnitAddAbility(u, 'Aamk')
    call UnitAddAbility(v, 'ALrn')
    set s1 = GetHeroStr(u, true)
    set v1 = GetHeroStr(v, true)
endfunction

function to_l2 takes nothing returns nothing
    call SetUnitAbilityLevel(u, 'Aamk', 2)
endfunction
"#,
    )
    .unwrap();
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![program]));
    let mut vm = Interp::new();
    vm.load(units);
    vm.init_globals().unwrap();

    // 目录：Aamk 4 级阶梯 L2 挖洞（L1 str=3 / L3 str=9 → 桥整级枚举时
    // 目录内插 L2=6）；ALrn 无 hero_stats（对照组）
    let mut catalog = w3objdata::AbilityCatalog::default();
    let aamk = catalog.abilities.entry(*b"Aamk").or_default();
    aamk.levels = 4;
    aamk.hero_stats = Some(Box::new(w3objdata::HeroStatLadder {
        cumulative: vec![
            (Some(0), Some(0), Some(3)),
            (None, None, None),
            (Some(0), Some(0), Some(9)),
            (Some(0), Some(0), Some(12)),
        ],
    }));
    catalog
        .abilities
        .insert(*b"ALrn", w3objdata::AbilityData::default());

    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        UnitCatalog::default(),
    )
    .with_abilities(&catalog);
    game.call("main").unwrap();

    let g = |n: &str| match game.vm().global(n) {
        Some(w3jassvm::Value::Int(v)) => *v,
        o => panic!("{n} 应为整数，实际 {o:?}"),
    };
    assert_eq!(g("s0"), 7, "学前合成 = 基值");
    assert_eq!(g("s1"), 10, "Aamk 首学 1 级：7 + 3（桥搬运的阶梯）");
    assert_eq!(g("v0"), 7);
    assert_eq!(g("v1"), 7, "无 hero_stats 行不产生条目（对照不动）");
    // 内插面（L2 空洞）由目录层 hero_attribute_bonus 单测锁
    // （lookup_interpolates_holes——桥整级枚举必经它）；本测锁搬运链。
}

/// 技能文本供给（tooltip 刀）：with_ability_strings 挂表 → 在册英雄
/// Aamk 查表（Name/Tip/Ubertip 按级）→ 增量（已发键不再报）→ 升级
/// 换级号补发新级；未挂表恒空。
#[test]
fn ability_texts_supply_incremental_by_level() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native UnitAddAbility takes unit whichUnit, integer abilityId returns boolean
native SetUnitAbilityLevel takes unit whichUnit, integer abilcode, integer level returns integer
globals
unit u
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
    call UnitAddAbility(u, 'Aamk')
endfunction

function to_l2 takes nothing returns nothing
    call SetUnitAbilityLevel(u, 'Aamk', 2)
endfunction
"#,
    )
    .unwrap();
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![program]));
    let mut vm = Interp::new();
    vm.load(units);
    vm.init_globals().unwrap();
    let mut catalog = UnitCatalog::default();
    catalog.units.insert(
        *b"H000",
        w3objdata::UnitData {
            is_hero: true,
            ..data()
        },
    );
    // 合成文本表：Aamk 两级（Tip/Ubertip 逐级）+ 热键（S6 依赖#3 下行）
    let strings = w3objdata::AbilityStrings::default();
    let mut table_text = String::from(
        "[Aamk]
Name=Attribute Bonus
Hotkey=R
",
    );
    table_text.push_str(
        "Tip=\"L1 tip\",\"L2 tip\"
",
    );
    table_text.push_str(
        "Ubertip=\"one point\",\"two points\"
",
    );
    // 直灌 FuncTables 不可得（pub(crate)）——走 profile::parse 的
    // pub 面？AbilityStrings::default() 后无注入面。改经 load：
    let loaded = w3objdata::ability_strings::load(|p| {
        (p == r"Units\HumanAbilityStrings.txt").then(|| table_text.clone().into_bytes())
    });
    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    )
    .with_ability_strings(&loaded);
    game.call("main").unwrap();

    // 首调：L1 条目（全文本三串 + 热键）
    let first = game.ability_texts();
    assert_eq!(first.len(), 1, "首调报 L1：{first:?}");
    assert_eq!(first[0].code, i32::from_be_bytes(*b"Aamk"));
    assert_eq!(first[0].level, 1);
    assert_eq!(first[0].name, "Attribute Bonus");
    assert_eq!(first[0].ubertip, "one point");
    assert_eq!(first[0].hotkey, "R", "热键随条目下行（等级无关）");
    // 增量：已发键不再报
    assert!(game.ability_texts().is_empty(), "增量抑制");
    // 升级 L2：新级号补发
    game.call("to_l2").unwrap();
    let second = game.ability_texts();
    assert_eq!(second.len(), 1, "新级号补发：{second:?}");
    assert_eq!(second[0].level, 2);
    assert_eq!(second[0].ubertip, "two points");
    assert_eq!(second[0].hotkey, "R");
    let _ = strings;
}

/// 幻象复制核世界链（幻象刀，勘察切片①）：vm 经后端钩复制 → 世界
/// 层 is_illusion 真值 → 寿命走真 tick 消散（timers 拍）→ IsUnitIllusion
/// 桩真值（脚本侧）
#[test]
fn illusion_core_world_chain() {
    let program = w3jass::parse(
        r#"
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
globals
unit u
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'H000', 128.0, 128.0, 0.0)
endfunction
"#,
    )
    .unwrap();
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![program]));
    let mut vm = Interp::new();
    vm.load(units);
    vm.init_globals().unwrap();
    let mut catalog = UnitCatalog::default();
    catalog.units.insert(
        *b"H000",
        w3objdata::UnitData {
            is_hero: true,
            ..data()
        },
    );
    let mut game = ScriptedGame::with_unit_data(
        vm,
        World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64])),
        None,
        catalog,
    );
    game.call("main").unwrap();
    let u = match game.vm().global("u") {
        Some(w3jassvm::Value::Handle(h)) => *h,
        o => panic!("u 应为单位句柄：{o:?}"),
    };
    let src_w = game.vm().world_id_of(u).expect("源已桥接");

    // 复制 → 世界层标记
    let ill_w = game
        .vm_mut()
        .world_create_illusion_via_backend(src_w, 3, 0.5);
    assert_ne!(ill_w, Some(src_w), "新世界 id");
    let ill_w = ill_w.expect("复制应返回");
    {
        let w = game.world();
        assert!(w.is_illusion(ill_w));
        assert!(!w.is_illusion(src_w));
        let e = w.entity(ill_w).unwrap();
        assert_eq!(e.illus_life, Some(3));
        assert!((e.illus_dmg_mult - 0.5).abs() < f32::EPSILON);
        assert_eq!(e.hp, w.entity(src_w).unwrap().hp, "继承当前 HP");
    }

    // 寿命走真 tick：3 拍后消散
    for _ in 0..3 {
        game.step().unwrap();
    }
    {
        let w = game.world();
        assert!(w.entity(ill_w).is_none(), "寿命到消散");
        assert!(w.entity(src_w).is_some(), "源不受影响");
    }
}
