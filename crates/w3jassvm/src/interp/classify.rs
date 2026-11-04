//! 单位分类域（UNIT_TYPE 常量族 + IsUnitType 谓词）。
//!
//! 常量真相与第八刀 EVENT_*、第十一刀 UNIT_STATE_* 同构（语料实证）：
//! UNIT_TYPE_* 是 common.j 全局初始化式 `= ConvertUnitType(0)`（
//! patch_common.j:681-713，码 0..=26 共 27 个：HERO/DEAD/STRUCTURE/FLYING/
//! GROUND/ATTACKS_*/MELEE|RANGED_ATTACKER/GIANT/SUMMONED/STUNNED/PLAGUED/
//! SNARED/UNDEAD/MECHANICAL/PEON/SAPPER/TOWNHALL/ANCIENT/TAUREN/POISONED/
//! POLYMORPHED/SLEEPING/RESISTANT/ETHEREAL/MAGIC_IMMUNE）。只实现
//! ConvertUnitType 一个转换 native，27 个常量零特判全数成真句柄。
//!
//! 分类数据流（真值在对象目录，经 SimBackend 出生状态进 VM——同 3.1 数值
//! 接线管线）：w3objdata 从生效层 SLK 读 isbldg/type/movetp/sort2 →
//! w3bridge 组 [`UnitClassification`] → units::Unit 随身携带。本域只管
//! 码记账与谓词分发。
//!
//! **假设而非实证**（记此处待定案，待探针地图定案）：
//! - DEAD = 单位域 alive 位（KillUnit/写非正生命置死）——尸体也答 true，
//!   与"死单位仍可枚举"（第六刀）同一具尸体语义；
//! - HERO = sort2∈{uher,vher}（objdata 侧判据，88 个引擎英雄全中）；
//! - FLYING = movetp∈{fly,hover,float}、GROUND = movetp∈{foot,horse,amph}，
//!   建筑（"_"）两者皆非；
//! - ATTACKS_*/MELEE|RANGED_ATTACKER 要武器数据（UnitWeapons 接线后定案）、
//!   STUNNED/SNARED/…是 buff 运行态（buff 管线接线后定案）——当下如实答
//!   false，不猜；
//! - 自造 rawcode（无目录/未知 id）走默认对象语义：全 false——恰合 DotA
//!   小兵过滤惯用法 `IsUnitType(u,HERO)==false and IsUnitType(u,
//!   STRUCTURE)==false`（真图 1226 处 GetFilterUnit 全在此形状的过滤器里）；
//! - null/未入表单位、非 Convert 产物的 unittype 句柄 → false（防御面）。

use std::collections::HashMap;

use crate::value::{Handle, Value};
use crate::ExecError;

/// 码锚点：common.j Convert 调用的实参（patch_common.j:681-713）
const T_HERO: u32 = 0;
const T_DEAD: u32 = 1;
const T_STRUCTURE: u32 = 2;
const T_FLYING: u32 = 3;
const T_GROUND: u32 = 4;
const T_GIANT: u32 = 9;
/// STUNNED 码：由已锚序列依 patch_common.j 常量序内插（GIANT=9 →
/// SUMMONED=10 → STUNNED=11 → PLAGUED=12 → SNARED=13 → UNDEAD=14 已锚证）；
/// corpus 探针随刀实证锁（真 common.j 的 UNIT_TYPE_STUNNED 与
/// ConvertUnitType(11) 同码同柄）
const T_STUNNED: u32 = 11;
const T_UNDEAD: u32 = 14;
const T_MECHANICAL: u32 = 15;
const T_PEON: u32 = 16;
const T_SAPPER: u32 = 17;
const T_TOWNHALL: u32 = 18;
const T_ANCIENT: u32 = 19;
const T_TAUREN: u32 = 20;

/// 单位分类位（对象目录真值，出生时随单位入表）。
/// `classes` 的 bit = 1 << UNIT_TYPE 码，与 w3objdata::units::CLASS_* 同值
/// 对应（桥接原样拷贝，双 crate 各自常量化——构建图不许 VM 依赖 objdata）
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct UnitClassification {
    pub is_hero: bool,
    pub is_building: bool,
    pub moves_ground: bool,
    pub moves_flying: bool,
    pub classes: u32,
}

/// unittype 码表：Convert 产物记账（只查不遍历——确定性纪律同 events 域）
pub(crate) struct ClassifyTable {
    codes: HashMap<u32, u32>,
}

impl ClassifyTable {
    pub(crate) fn new() -> Self {
        Self {
            codes: HashMap::new(),
        }
    }

    pub(crate) fn convert(&mut self, h: Handle, code: u32) {
        self.codes.insert(h.0, code);
    }

    /// 句柄 → UNIT_TYPE 码；非 Convert 产物（含 null=0）答 None
    pub(crate) fn code_of(&self, h: Handle) -> Option<u32> {
        self.codes.get(&h.0).copied()
    }
}

impl Default for ClassifyTable {
    fn default() -> Self {
        Self::new()
    }
}

/// 谓词分发。调用方已保证 unit 在表、code 是记账过的码
pub(crate) fn is_unit_type(u: &super::units::Unit, code: u32) -> bool {
    match code {
        T_HERO => u.class.is_hero,
        T_DEAD => !u.alive,
        T_STRUCTURE => u.class.is_building,
        T_FLYING => u.class.moves_flying,
        T_GROUND => u.class.moves_ground,
        // 逗号分类表位（bit = 1 << 码，见 UnitClassification 注释）
        T_GIANT | T_UNDEAD | T_MECHANICAL | T_PEON | T_SAPPER | T_TOWNHALL | T_ANCIENT
        | T_TAUREN => u.class.classes & (1 << code) != 0,
        // 眩晕运行态（3.11c buff 回灌面）：世界 BuffEvent → set_world_stunned
        T_STUNNED => u.stunned,
        // SUMMONED 是召唤运行态（引擎在召唤时置位）、ATTACKS_*/MELEE|RANGED
        // 要武器表、SNARED/… 其余 buff 态——均未接线，如实 false（见模块注释）
        _ => false,
    }
}

/// 命中分类域 native → Some；None = 不是本域的，交给下一层分发
pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    let handle = |i: usize| args.get(i).and_then(Value::as_handle);
    let r = |v: Value| Some(Ok(v));
    match name {
        // 常量工厂：每次调用新句柄 + 码记账（与 events 域 Convert* 同制）
        "ConvertUnitType" => {
            let h = it.alloc_handle();
            let code = match args.first() {
                Some(Value::Int(v)) => (*v).max(0) as u32,
                _ => 0,
            };
            it.classify.convert(h, code);
            r(Value::Handle(h))
        }
        "IsUnitType" => {
            let hit = match (handle(0), handle(1)) {
                (Some(u), Some(t)) => it.units.get(u).is_some_and(|unit| {
                    it.classify
                        .code_of(t)
                        .is_some_and(|code| is_unit_type(unit, code))
                }),
                _ => false,
            };
            r(Value::Bool(hit))
        }
        // 幻象判定（桩首 ×3198，3.4/3.5 后复报）：无幻象系统（镜像/幻影
        // 是技能效果，3.3 起的 buff 面）——如实恒 false 出桩册，真值挂
        // 幻象位落地（w3sim Entity 的 invisible 同族先例）
        "IsUnitIllusion" => r(Value::Bool(false)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::UnitClassification;
    use crate::{Interp, SimBackend, UnitInitialState, Value};

    // 声明面镜像 common.j（码锚点 = ConvertUnitType 实参，见模块头）
    const NATIVES: &str = "
native ConvertUnitType takes integer i returns unittype
native IsUnitType takes unit whichUnit, unittype whichUnitType returns boolean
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
                ..Default::default()
            },
            b"hhou" => UnitClassification {
                is_building: true,
                classes: 1 << 15, // Mechanical
                ..Default::default()
            },
            b"hgry" => UnitClassification {
                moves_flying: true,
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
}
