//! 名字域 native（183 刀）：对象目录侧表 → `GetUnitName` / `GetObjectName`。
//!
//! 拆件理由（§4.1 职责切分）：`units.rs` 是单位身份/位置/状态面，名字是
//! 只读展示面——两张表来自对象目录（桥搬运），零模拟耦合、零回流（§5.5），
//! 与单位账本同表但不同关注点。`GetHeroProperName` 留在 hero 域（它读的
//! 是英雄名册，与英雄账本同域）。
//!
//! 语义：表缺席答空串——与接线前的零值桩同行为。「没装目录」不得让脚本
//! 看见差集（脚本侧 `if GetUnitName(u)==""` 这类判空在各图里都有）。

use std::rc::Rc;

use crate::value::Value;
use crate::ExecError;

/// 命中名字域 native → Some；None = 不是本域的
pub(crate) fn native(
    it: &mut super::super::Interp<'_>,
    name: &str,
    args: &[Value],
) -> Option<Result<Value, ExecError>> {
    let handle = |i: usize| args.get(i).and_then(Value::as_handle);
    let int = |i: usize| match args.get(i) {
        Some(Value::Int(v)) => *v,
        _ => 0,
    };
    let s = |v: Option<String>| {
        Some(Ok(Value::Str(match v {
            Some(v) => Rc::from(v.as_str()),
            None => Rc::from(""),
        })))
    };
    match name {
        // 单位名（显示名，非英雄专名）
        "GetUnitName" => {
            let n = handle(0)
                .and_then(|h| it.units.get(h).map(|u| u.typeid))
                .and_then(|t| it.units.name_of(t).map(str::to_string));
            s(n)
        }
        // 对象码通用名字：单位优先，物品次之（`GetObjectName` 的实参在
        // DotA 里两族混排——681 处调用含 'n09T' 类中立单位与物品码）。
        // 技能/可破坏物/装饰物名册尚未接（余量，记档）
        "GetObjectName" => {
            let id = int(0);
            let n = it
                .units
                .name_of(id)
                .map(str::to_string)
                .or_else(|| it.item.info_of(id).and_then(|i| i.name.clone()));
            s(n)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::{Interp, Value};

    const FULL_NATIVES: &str = "
native Player takes integer number returns player
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
constant native GetUnitName takes unit whichUnit returns string
constant native GetObjectName takes integer objectId returns string
native GetHeroProperName takes unit whichHero returns string
";

    /// 名字表注入版 load（与桥同序：set_unit_names 先于 config/main）
    fn load_named(src: &str, names: &[(i32, &str)], proper: &[(i32, &[&str])]) -> Interp<'static> {
        let prog = w3jass::parse(&format!("{FULL_NATIVES}\n{src}")).expect("语法");
        let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
        let mut it = Interp::new();
        it.set_unit_names(
            names.iter().map(|(k, v)| (*k, v.to_string())),
            proper
                .iter()
                .map(|(k, v)| (*k, v.iter().map(|s| s.to_string()).collect())),
        );
        it.load(units);
        it.init_globals().expect("全局初始化");
        it.call("main").expect("main");
        it
    }

    /// 名字三臂：GetUnitName/GetObjectName 取目录名字（两臂同源），
    /// GetHeroProperName 按该类型创建序轮取名册、用尽回绕
    #[test]
    fn names_resolve_from_catalog_and_cycle_proper_names() {
        let it = load_named(
            "
globals
unit a = null
unit b = null
unit c = null
string unit_name = \"\"
string obj_name = \"\"
string proper1 = \"\"
string proper2 = \"\"
string proper3 = \"\"
endglobals
function main takes nothing returns nothing
    set a = CreateUnit(Player(0), 'Hblm', 0.0, 0.0, 0.0)
    set unit_name = GetUnitName(a)
    set obj_name = GetObjectName('Hblm')
    set proper1 = GetHeroProperName(a)
    set b = CreateUnit(Player(0), 'Hblm', 10.0, 0.0, 0.0)
    set proper2 = GetHeroProperName(b)
    set c = CreateUnit(Player(0), 'Hblm', 20.0, 0.0, 0.0)
    set proper3 = GetHeroProperName(c)
endfunction",
            &[(0x4862_6C6D, "Keeper of the Light")],
            &[(0x4862_6C6D, &["Ezalor", "Gandalf"])],
        );
        let s = |n: &str| match it.global(n) {
            Some(Value::Str(v)) => v.to_string(),
            o => panic!("{n} 应为字符串，实际 {o:?}"),
        };
        assert_eq!(s("unit_name"), "Keeper of the Light");
        assert_eq!(s("obj_name"), "Keeper of the Light", "对象码同源");
        assert_eq!(s("proper1"), "Ezalor", "首只取首名");
        assert_eq!(s("proper2"), "Gandalf", "同类型第二只取第二名");
        assert_eq!(s("proper3"), "Ezalor", "名册用尽回绕首名");
    }

    /// 无名字表（独立 VM / 合成夹具）：三臂答空串——与旧零值桩同行为，
    /// 「没有目录」不得让脚本看见差集
    #[test]
    fn names_absent_answer_empty_string() {
        let prog = w3jass::parse(&format!(
            "{FULL_NATIVES}
globals
unit a = null
string unit_name = \"x\"
string obj_name = \"x\"
string proper = \"x\"
endglobals
function main takes nothing returns nothing
    set a = CreateUnit(Player(0), 'Hblm', 0.0, 0.0, 0.0)
    set unit_name = GetUnitName(a)
    set obj_name = GetObjectName('Hblm')
    set proper = GetHeroProperName(a)
endfunction"
        ))
        .expect("语法");
        let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
        let mut it = Interp::new();
        it.load(units);
        it.init_globals().expect("全局初始化");
        it.call("main").expect("main");
        for name in ["unit_name", "obj_name", "proper"] {
            assert_eq!(
                it.global(name),
                Some(&Value::Str(std::rc::Rc::from(""))),
                "{name} 无目录应答空串"
            );
        }
    }

    /// 名字表与数值面解耦：只给名字不给单位行，名字照样答得出
    #[test]
    fn names_survive_without_numeric_rows() {
        let it = load_named(
            "
globals
string obj_name = \"\"
endglobals
function main takes nothing returns nothing
    set obj_name = GetObjectName('H000')
endfunction",
            &[(0x4830_3030, "Custom Thing")],
            &[],
        );
        assert_eq!(
            it.global("obj_name"),
            Some(&Value::Str("Custom Thing".into())),
            "无 UnitData 行也答名字"
        );
    }
}
