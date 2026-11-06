//! hero 域测试：属性读写 / XP-等级双向重算 / Suspend 门 / 剥级 / 技能点

use super::super::*;

use crate::{Interp, Value};

const NATIVES: &str = "
native Player takes integer number returns player
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native GetHeroStr takes unit whichHero, boolean includeBonuses returns integer
native SetHeroStr takes unit whichHero, integer newStr, boolean permanent returns nothing
native GetHeroAgi takes unit whichHero, boolean includeBonuses returns integer
native SetHeroAgi takes unit whichHero, integer newAgi, boolean permanent returns nothing
native GetHeroInt takes unit whichHero, boolean includeBonuses returns integer
native SetHeroInt takes unit whichHero, integer newInt, boolean permanent returns nothing
native GetHeroXP takes unit whichHero returns integer
native SetHeroXP takes unit whichHero, integer newXpVal, boolean showEyeCandy returns nothing
native AddHeroXP takes unit whichHero, integer xpToAdd, boolean showEyeCandy returns nothing
native SuspendHeroXP takes unit whichHero, boolean flag returns nothing
native IsSuspendedXP takes unit whichHero returns boolean
native SetHeroLevel takes unit whichHero, integer level, boolean showEyeCandy returns nothing
native GetHeroLevel takes unit whichHero returns integer
native UnitStripHeroLevel takes unit whichHero, integer howManyLevels returns boolean
native GetHeroSkillPoints takes unit whichHero returns integer
native UnitModifySkillPoints takes unit whichHero, integer skillPointDelta returns boolean
native GetHeroProperName takes unit whichHero returns string
native UnitAddAbility takes unit whichUnit, integer abilityId returns boolean
native UnitRemoveAbility takes unit whichUnit, integer abilityId returns boolean
native SetUnitAbilityLevel takes unit whichUnit, integer abilcode, integer level returns integer
native IncUnitAbilityLevel takes unit whichUnit, integer abilcode returns integer
native DecUnitAbilityLevel takes unit whichUnit, integer abilcode returns integer
native SelectHeroSkill takes unit whichHero, integer abilcode returns nothing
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

fn bool(it: &Interp<'_>, n: &str) -> bool {
    match it.global(n) {
        Some(Value::Bool(b)) => *b,
        o => panic!("{n} 应为布尔，实际 {o:?}"),
    }
}

fn string(it: &Interp<'_>, n: &str) -> String {
    match it.global(n) {
        Some(Value::Str(s)) => s.to_string(),
        o => panic!("{n} 应为字符串，实际 {o:?}"),
    }
}

fn real(it: &Interp<'_>, n: &str) -> f32 {
    match it.global(n) {
        Some(Value::Real(v)) => *v,
        o => panic!("{n} 应为实数，实际 {o:?}"),
    }
}
// 按域拆模块（第二百四十刀，game/tests 先例）：共享 helper 留壳、
// 测试随域走——测试名与断言零改动
mod events;
mod growth;
mod ladder;
