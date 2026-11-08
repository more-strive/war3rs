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
//! - MELEE|RANGED_ATTACKER = 武器三态（UnitWeapons.weapTp1：normal=近战/
//!   missile 等=远程/'-'与缺席=无武器双 false，objdata `attacks_melee/
//!   attacks_ranged`，一百七十二刀；生效层全量分布 249/298/289 零双 true。
//!   桥组装随 170 刀落库——全链通）；ATTACKS_FLYING/GROUND（码 5/6——
//!   common.j 实证**无 ATTACKS_AIR，是 FLYING**）= targ 列真值：targs1/2
//!   含 air/ground × weapsOn 生效位门控（objdata `attacks_flying()/
//!   attacks_ground()` 折算，hgyr 门控铁证；引擎谓词同否门控未逆向，
//!   假设档挂真机终审）；SUMMONED（召唤运行态）、SNARED/… buff 态——
//!   未接线者如实答 false，不猜；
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
/// 可对空/可对地攻击者码：common.j 常量块实证（模块头下方码序注释同源：
/// ATTACKS_FLYING=5 → ATTACKS_GROUND=6 → MELEE=7）
const T_ATTACKS_FLYING: u32 = 5;
const T_ATTACKS_GROUND: u32 = 6;
/// 近战/远程攻击者码：安装 patch_common.j 实证（L687-693 常量块：
/// ATTACKS_FLYING=5 → ATTACKS_GROUND=6 → MELEE=7 → RANGED=8 → GIANT=9
/// ——模块头旧序「ATTACKS_*」实为 FLYING/GROUND，无 ATTACKS_AIR），
/// tests `unittype_codes_anchored_in_common_j` 锁
const T_MELEE_ATTACKER: u32 = 7;
const T_RANGED_ATTACKER: u32 = 8;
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
    /// 近战/远程攻击者（UnitWeapons.weapTp1 三态；无武器双 false——
    /// 见模块注释）。独立于 `classes` 位域（objdata 侧同为专设布尔）
    pub attacks_melee: bool,
    pub attacks_ranged: bool,
    /// 可对空/对地攻击者（UnitWeapons.targs1/2 含 air/ground × weapsOn
    /// 生效位门控——objdata `attacks_flying()/attacks_ground()` 折算后的
    /// 真值，门控逻辑不在此层重复）
    pub attacks_flying: bool,
    pub attacks_ground: bool,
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
        // 武器三态（UnitWeapons.weapTp1；无武器双 false——模块注释）
        T_MELEE_ATTACKER => u.class.attacks_melee,
        T_RANGED_ATTACKER => u.class.attacks_ranged,
        // 可对空/对地攻击者（targs1/2 含 air/ground × weapsOn 生效位门控，
        // objdata 折算——hgyr 锚：weapsOn=1 仅攻击一，targs2 惰性不计数）
        T_ATTACKS_FLYING => u.class.attacks_flying,
        T_ATTACKS_GROUND => u.class.attacks_ground,
        // SUMMONED 是召唤运行态（引擎在召唤时置位）、SNARED/… 其余 buff 态
        // ——均未接线，如实 false（见模块注释）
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
        // 分类翻面（G6 信使引擎缺口补齐——真图 -courier 命令
        // Courier_Add/Remove 的引擎落点）：**只翻逗号表位八类**
        // （GIANT/UNDEAD/MECHANICAL/PEON/SAPPER/TOWNHALL/ANCIENT/
        // TAUREN——classes 位域 |=/&= 翻转，IsUnitType 既有位读自动
        // 联动）。专设五类（HERO/DEAD/STRUCTURE/FLYING/GROUND）不翻：
        // 它们的谓词读的是出生目录/生命周期布尔（is_hero/is_building/
        // moves_*），位域翻面与谓词读分离会撒谎——如实 false 记档。
        // type 句柄须是 Convert 产物（码记账表查不到如实 false——不猜
        // 码）；单位不在册同 false。返回值=是否实际翻动（原版语义：
        // 已是该类/原无该类如实 false）
        "UnitAddType" | "UnitRemoveType" => {
            const T_HERO: u32 = 0;
            const T_DEAD: u32 = 1;
            const T_STRUCTURE: u32 = 2;
            const T_FLYING: u32 = 3;
            const T_GROUND: u32 = 4;
            let code = handle(1).and_then(|t| it.classify.code_of(t));
            let flippable = code
                .is_some_and(|c| !matches!(c, T_HERO | T_DEAD | T_STRUCTURE | T_FLYING | T_GROUND));
            let hit = match (handle(0), code, flippable) {
                (Some(h), Some(code), true) => {
                    let bit = 1u32 << code;
                    let unit = it.units.get_mut(h);
                    match unit {
                        Some(u) => {
                            let before = u.class.classes;
                            match name {
                                "UnitAddType" => u.class.classes |= bit,
                                _ => u.class.classes &= !bit,
                            }
                            u.class.classes != before
                        }
                        None => false,
                    }
                }
                _ => false,
            };
            r(Value::Bool(hit))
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
        // 幻象判定（幻象复制核刀真值）：世界 `Entity.illusion` 位经
        // SimBackend 钩读回——无桥接/无幻象概念的后端回 false（桩行为
        // 保持，缺席链不破坏）
        "IsUnitIllusion" => {
            let v = handle(0)
                .and_then(|h| it.sim.world_of.get(&h.0).copied())
                .map(|world| {
                    it.with_sim_backend(|b| b.world_is_illusion(world))
                        .unwrap_or(false)
                })
                .unwrap_or(false);
            r(Value::Bool(v))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests;
