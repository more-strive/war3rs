//! 分类域测试：常量族经 ConvertUnitType 成真句柄、出生分类位（英雄/建筑/
//! 移动/逗号表位/武器三态）经 backend 流到 IsUnitType 谓词、生死迁移、
//! 防御面与安装 common.j 码锚。

use super::UnitClassification;
use crate::{Interp, SimBackend, UnitInitialState, Value};

// 声明面镜像 common.j（码锚点 = ConvertUnitType 实参，见模块头）
const NATIVES: &str = "
native ConvertUnitType takes integer i returns unittype
native IsUnitType takes unit whichUnit, unittype whichUnitType returns boolean
native UnitAddType takes unit whichUnit, unittype whichUnitType returns boolean
native UnitRemoveType takes unit whichUnit, unittype whichUnitType returns boolean
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native KillUnit takes unit whichUnit returns nothing
native RemoveUnit takes unit whichUnit returns nothing
native Player takes integer number returns player
native CreateGroup takes nothing returns group
native IsUnitIllusion takes unit whichUnit returns boolean
";

/// 测试后端：按 rawcode 给分类位（模拟 w3bridge 的目录映射）
struct ClassBackend;

fn class_of(typeid: i32) -> UnitClassification {
    match &typeid.to_be_bytes() {
        b"Hamg" => UnitClassification {
            is_hero: true,
            moves_ground: true,
            attacks_ranged: true, // 大法师 missile
            ..Default::default()
        },
        b"hfoo" => UnitClassification {
            moves_ground: true,
            attacks_melee: true,  // 步兵 normal
            attacks_ground: true, // targs1 含 ground、无 air
            ..Default::default()
        },
        b"hrif" => UnitClassification {
            moves_ground: true,
            attacks_ranged: true, // 步枪兵 missile
            ..Default::default()
        },
        b"hwtw" => UnitClassification {
            is_building: true, // 侦察塔：无攻击（weapTp1 缺席）双 false
            ..Default::default()
        },
        b"hhou" => UnitClassification {
            is_building: true,
            classes: 1 << 15, // Mechanical
            ..Default::default()
        },
        b"hgry" => UnitClassification {
            moves_flying: true,
            attacks_flying: true, // targs1=air（底表语料镜像）
            attacks_ground: true, // targs2=ground（weapsOn=3 双档全生效）
            ..Default::default()
        },
        b"uzig" => UnitClassification {
            is_building: true,
            classes: (1 << 14) | (1 << 15), // undead,Mechanical
            ..Default::default()
        },
        _ => UnitClassification::default(),
    }
}

impl SimBackend for ClassBackend {
    fn spawn_unit(&mut self, _owner: u8, _typeid: i32, _x: f32, _y: f32, _face: f32) -> u32 {
        0
    }
    fn advance(&mut self) {}
    fn unit_initial_state(&mut self, typeid: i32) -> Option<UnitInitialState> {
        Some(UnitInitialState {
            max_life: 100.0,
            max_mana: 0.0,
            initial_mana: 0.0,
            class: class_of(typeid),
            hero: None,
            native_abilities: Vec::new(),
            point_value: 0,
            stock_units: Vec::new(),
        })
    }
}

fn load(src: &str) -> Interp<'static> {
    let prog = w3jass::parse(&format!("{NATIVES}\n{src}")).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut it = Interp::new();
    it.set_sim_backend(Box::new(ClassBackend));
    it.load(units);
    it.init_globals().expect("全局初始化");
    it.call("main").expect("main");
    it
}

fn bool_global(it: &Interp<'_>, name: &str) -> bool {
    match it.global(name) {
        Some(Value::Bool(b)) => *b,
        o => panic!("{name} 应为布尔，实际 {o:?}"),
    }
}

/// 分类全链：常量族经 ConvertUnitType 成真句柄，出生分类位（英雄/建筑/
/// 飞行/地面/逗号表位）经 backend 流到 IsUnitType 谓词
#[test]
fn classification_flows_from_birth_state_through_predicates() {
    let it = load(
        "
globals
unittype T_HERO = ConvertUnitType(0)
unittype T_STRUCTURE = ConvertUnitType(2)
unittype T_FLYING = ConvertUnitType(3)
unittype T_GROUND = ConvertUnitType(4)
unittype T_UNDEAD = ConvertUnitType(14)
unittype T_MECHANICAL = ConvertUnitType(15)
boolean mage_hero = false
boolean mage_ground = false
boolean farm_structure = false
boolean farm_mech = false
boolean gryphon_fly = false
boolean gryphon_ground = false
boolean zigg_undead = false
boolean zigg_mech = false
endglobals
function main takes nothing returns nothing
set mage_hero = IsUnitType(CreateUnit(Player(0),'Hamg',0.,0.,0.), T_HERO)
set mage_ground = IsUnitType(CreateUnit(Player(0),'Hamg',1.,0.,0.), T_GROUND)
set farm_structure = IsUnitType(CreateUnit(Player(0),'hhou',0.,0.,0.), T_STRUCTURE)
set farm_mech = IsUnitType(CreateUnit(Player(0),'hhou',1.,0.,0.), T_MECHANICAL)
set gryphon_fly = IsUnitType(CreateUnit(Player(0),'hgry',0.,0.,0.), T_FLYING)
set gryphon_ground = IsUnitType(CreateUnit(Player(0),'hgry',1.,0.,0.), T_GROUND)
set zigg_undead = IsUnitType(CreateUnit(Player(0),'uzig',0.,0.,0.), T_UNDEAD)
set zigg_mech = IsUnitType(CreateUnit(Player(0),'uzig',1.,0.,0.), T_MECHANICAL)
endfunction",
    );
    assert!(bool_global(&it, "mage_hero"), "sort2 英雄位");
    assert!(bool_global(&it, "mage_ground"), "foot 移动 = 地面");
    assert!(bool_global(&it, "farm_structure"), "isbldg 建筑位");
    assert!(bool_global(&it, "farm_mech"), "type 表 Mechanical 位");
    assert!(bool_global(&it, "gryphon_fly"), "fly 移动 = 飞行");
    assert!(!bool_global(&it, "gryphon_ground"), "飞行非地面");
    assert!(bool_global(&it, "zigg_undead"), "逗号表 undead 位");
    assert!(bool_global(&it, "zigg_mech"), "逗号表多位并存");
}

/// DEAD 跟随生死迁移（纯 VM 面，无目录依赖）：活 false、KillUnit 后
/// true（尸体语义）、RemoveUnit 后 false（出表防御面）
#[test]
fn dead_follows_lifecycle() {
    let it = load(
        "
globals
unittype T_DEAD = ConvertUnitType(1)
unittype T_HERO = ConvertUnitType(0)
unit u = null
boolean alive_dead = true
boolean killed_dead = false
boolean removed_dead = true
endglobals
function main takes nothing returns nothing
set u = CreateUnit(Player(0),'hfoo',0.,0.,0.)
set alive_dead = IsUnitType(u, T_DEAD)
call KillUnit(u)
set killed_dead = IsUnitType(u, T_DEAD)
call RemoveUnit(u)
set removed_dead = IsUnitType(u, T_DEAD)
endfunction",
    );
    assert!(!bool_global(&it, "alive_dead"), "活单位不是 DEAD");
    assert!(bool_global(&it, "killed_dead"), "KillUnit 后 DEAD（尸体）");
    assert!(!bool_global(&it, "removed_dead"), "移除出表后答 false");
}

/// 防御面：null 单位 / 非 Convert 产物的 unittype（组句柄）/ 未接线码
/// （GIANT、SUMMONED 等运行态）——一律 false 不炸
#[test]
fn defensive_faces_answer_false() {
    let it = load(
        "
globals
unittype T_HERO = ConvertUnitType(0)
unittype T_GIANT = ConvertUnitType(9)
group g = null
boolean null_unit = true
boolean wrong_handle = true
boolean unwired_code = true
endglobals
function main takes nothing returns nothing
set g = CreateGroup()
set null_unit = IsUnitType(null, T_HERO)
set wrong_handle = IsUnitType(CreateUnit(Player(0),'hfoo',0.,0.,0.), g)
set unwired_code = IsUnitType(CreateUnit(Player(0),'hfoo',1.,0.,0.), T_GIANT)
endfunction",
    );
    assert!(!bool_global(&it, "null_unit"), "null 单位答 false");
    assert!(
        !bool_global(&it, "wrong_handle"),
        "非 unittype 句柄答 false"
    );
    assert!(
        !bool_global(&it, "unwired_code"),
        "无目录数据的码如实 false"
    );
}
/// 近战/远程攻击者谓词（UnitWeapons 接线刀）：武器三态经 backend
/// 出生状态流入——hfoo 近战 / hrif、Hamg 远程 / hwtw（侦察塔，无
/// 攻击）双 false。桥侧真目录组装已落（spawn.rs 172 刀收口）
#[test]
fn melee_ranged_attacker_predicates() {
    let it = load(
        "
globals
unittype T_MELEE = ConvertUnitType(7)
unittype T_RANGED = ConvertUnitType(8)
boolean foo_melee = false
boolean foo_ranged = true
boolean rif_melee = true
boolean rif_ranged = false
boolean mage_ranged = false
boolean tower_melee = true
boolean tower_ranged = true
endglobals
function main takes nothing returns nothing
set foo_melee = IsUnitType(CreateUnit(Player(0),'hfoo',0.,0.,0.), T_MELEE)
set foo_ranged = IsUnitType(CreateUnit(Player(0),'hfoo',1.,0.,0.), T_RANGED)
set rif_melee = IsUnitType(CreateUnit(Player(0),'hrif',0.,0.,0.), T_MELEE)
set rif_ranged = IsUnitType(CreateUnit(Player(0),'hrif',1.,0.,0.), T_RANGED)
set mage_ranged = IsUnitType(CreateUnit(Player(0),'Hamg',0.,0.,0.), T_RANGED)
set tower_melee = IsUnitType(CreateUnit(Player(0),'hwtw',0.,0.,0.), T_MELEE)
set tower_ranged = IsUnitType(CreateUnit(Player(0),'hwtw',1.,0.,0.), T_RANGED)
endfunction",
    );
    assert!(bool_global(&it, "foo_melee"), "步兵 weapTp1=normal");
    assert!(!bool_global(&it, "foo_ranged"), "近战非远程");
    assert!(!bool_global(&it, "rif_melee"), "远程非近战");
    assert!(bool_global(&it, "rif_ranged"), "步枪兵 missile");
    assert!(bool_global(&it, "mage_ranged"), "大法师 missile");
    assert!(!bool_global(&it, "tower_melee"), "无武器非近战攻击者");
    assert!(!bool_global(&it, "tower_ranged"), "无武器非远程攻击者");
}

/// 可对空/对地攻击者谓词（码 5/6，武器目标刀）：targ 位经 backend
/// 出生状态流入——hfoo 对地不对空（targs1 无 air）/ hgry 石像鬼双真
/// （targs1=air + targs2=ground，底表语料镜像）。数据侧真值与 weapsOn
/// 门控折算锁在 objdata unit_data corpus 测试，此处只证谓词分发
#[test]
fn attacks_flying_ground_predicates() {
    let it = load(
        "
globals
unittype T_AFLY = ConvertUnitType(5)
unittype T_AGRD = ConvertUnitType(6)
boolean foo_fly = true
boolean foo_gnd = false
boolean gry_fly = false
boolean gry_gnd = false
boolean tower_fly = true
endglobals
function main takes nothing returns nothing
set foo_fly = IsUnitType(CreateUnit(Player(0),'hfoo',0.,0.,0.), T_AFLY)
set foo_gnd = IsUnitType(CreateUnit(Player(0),'hfoo',1.,0.,0.), T_AGRD)
set gry_fly = IsUnitType(CreateUnit(Player(0),'hgry',0.,0.,0.), T_AFLY)
set gry_gnd = IsUnitType(CreateUnit(Player(0),'hgry',1.,0.,0.), T_AGRD)
set tower_fly = IsUnitType(CreateUnit(Player(0),'hwtw',0.,0.,0.), T_AFLY)
endfunction",
    );
    assert!(!bool_global(&it, "foo_fly"), "步兵 targs1 无 air");
    assert!(bool_global(&it, "foo_gnd"), "步兵 targs1 含 ground");
    assert!(bool_global(&it, "gry_fly"), "石像鬼 targs1=air");
    assert!(bool_global(&it, "gry_gnd"), "石像鬼 targs2=ground");
    assert!(!bool_global(&it, "tower_fly"), "无武器不可对空");
}

/// 码 7/8 实证锚：安装 patch_common.j 的常量族初始化式（装载序
/// 补丁包优先，与 corpus 同链）。GIANT=9 是本域既有锚——顺带防串位；
/// ATTACKS_*=5/6 谓词已接 targ 列（武器目标刀）。语料缺席整组跳过
#[test]
fn unittype_codes_anchored_in_common_j() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone");
    if !root.join("war3.mpq").is_file() {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    }
    let mut src = None;
    for m in ["War3Patch.mpq", "war3xlocal.mpq", "war3x.mpq", "war3.mpq"] {
        if src.is_some() {
            break;
        }
        if let Ok(a) = w3mpq::Archive::open(root.join(m)) {
            if let Ok(d) = a.read("Scripts\\common.j") {
                src = Some(d);
            }
        }
    }
    let src = src.expect("MPQ 链上应有 common.j");
    let text = String::from_utf8_lossy(&src);
    // 常量名 → 同行内 `= ConvertUnitType(<码>)`（首个命中即定义行）
    let code_of = |name: &str| -> u32 {
        let mut from = 0;
        loop {
            let i = text[from..]
                .find(name)
                .unwrap_or_else(|| panic!("{name} 应在 common.j"));
            let line_end = text[i..].find('\n').unwrap_or(text.len() - i) + i;
            if let Some(j) = text[i..line_end].find("ConvertUnitType(") {
                let start = i + j + "ConvertUnitType(".len();
                let digits: String = text[start..line_end]
                    .chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect();
                return digits
                    .parse()
                    .unwrap_or_else(|_| panic!("{name} 的码应可解析"));
            }
            from = i + name.len();
        }
    };
    assert_eq!(code_of("UNIT_TYPE_MELEE_ATTACKER"), 7);
    assert_eq!(code_of("UNIT_TYPE_RANGED_ATTACKER"), 8);
    assert_eq!(code_of("UNIT_TYPE_GIANT"), 9, "既有锚防串位");
    assert_eq!(code_of("UNIT_TYPE_ATTACKS_FLYING"), 5, "记档未实现");
    assert_eq!(code_of("UNIT_TYPE_ATTACKS_GROUND"), 6, "记档未实现");
}

/// 幻象判定（五十四刀）：无幻象系统，如实恒 false——真值挂幻象位落地
#[test]
fn is_unit_illusion_honest_false() {
    let it = load(
        "globals
boolean ill = true
endglobals
function main takes nothing returns nothing
local unit h = CreateUnit(Player(0), 'Hamg', 0.0, 0.0, 0.0)
set ill = IsUnitIllusion(h)
endfunction",
    );
    assert_eq!(it.global("ill"), Some(&Value::Bool(false)));
}

/// 眩晕谓词（3.11c buff 回灌面）：未回灌默认 false；码 11 与其余
/// 未接线 buff 态（SNARED=13）互不串台。真值翻转（set_world_stunned
/// 写入后翻真/清位回假）经 bridge e2e 锁（game/tests.rs）
#[test]
fn stunned_defaults_false_and_codes_dont_bleed() {
    let it = load(
        "native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native Player takes integer i returns player
globals
boolean stunned = true
boolean snared = true
endglobals
function main takes nothing returns nothing
local unit h = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
set stunned = IsUnitType(h, ConvertUnitType(11))
set snared = IsUnitType(h, ConvertUnitType(13))
endfunction",
    );
    assert_eq!(
        it.global("stunned"),
        Some(&Value::Bool(false)),
        "未回灌默认 false"
    );
    assert_eq!(
        it.global("snared"),
        Some(&Value::Bool(false)),
        "SNARED 未接线"
    );
}

/// 分类翻面（G6 信使引擎缺口补齐——真图 -courier 命令 Courier_Add/Remove
/// 的引擎落点）：UnitAddType/UnitRemoveType classes 位域翻转 +
/// IsUnitType 联动；重复翻面如实 false（原版语义）；非 Convert 产物
/// type 句柄如实 false
#[test]
fn unit_add_remove_type_flips_bits_and_reports() {
    let it = load(
        "
globals
unittype T_PEON = ConvertUnitType(16)
unittype T_HERO = ConvertUnitType(0)
unit c = null
boolean added = false
boolean added_twice = false
boolean is_peon_after = false
boolean removed = false
boolean removed_twice = false
boolean is_peon_after_remove = false
boolean bad_type = false
boolean add_self_hero = false
endglobals
function main takes nothing returns nothing
set c = CreateUnit(Player(0),'H000',0.,0.,0.)
set added = UnitAddType(c, T_PEON)
set added_twice = UnitAddType(c, T_PEON)
set is_peon_after = IsUnitType(c, T_PEON)
set removed = UnitRemoveType(c, T_PEON)
set removed_twice = UnitRemoveType(c, T_PEON)
set is_peon_after_remove = IsUnitType(c, T_PEON)
set bad_type = UnitAddType(c, CreateUnit(Player(0),'H000',1.,0.,0.))
set add_self_hero = UnitAddType(c, T_HERO)
endfunction",
    );
    assert!(bool_global(&it, "added"), "首加翻面成功");
    assert!(!bool_global(&it, "added_twice"), "重复加如实 false");
    assert!(bool_global(&it, "is_peon_after"), "IsUnitType 联动位读");
    assert!(bool_global(&it, "removed"), "首删翻面成功");
    assert!(!bool_global(&it, "removed_twice"), "重复删如实 false");
    assert!(
        !bool_global(&it, "is_peon_after_remove"),
        "删后谓词联动回 false"
    );
    assert!(
        !bool_global(&it, "bad_type"),
        "非 Convert 产物 type 句柄如实 false"
    );
    assert!(
        !bool_global(&it, "add_self_hero"),
        "英雄加 T_HERO=原位在，如实 false"
    );
}
