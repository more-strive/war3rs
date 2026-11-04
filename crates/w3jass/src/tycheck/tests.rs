//! tycheck 回归（原内嵌测试随 §4.1 拆分迁出，行为零变化）。

use super::*;
use crate::parse;

fn diags(src: &str) -> Vec<Diagnostic> {
    check(&[parse(src).expect("语法应通过")])
}

fn clean(src: &str) {
    let d = diags(src);
    assert!(d.is_empty(), "应零诊断：{d:?}");
}

fn has(src: &str, needle: &str) {
    let d = diags(src);
    assert!(
        d.iter().any(|x| x.msg.contains(needle)),
        "应有诊断含 {needle:?}，实得 {d:?}"
    );
}

#[test]
fn clean_basics() {
    clean(
        "native N takes integer i returns nothing\n\
           function F takes integer i returns integer\n\
           local real r = i\n\
           local string s = \"a\" + \"b\"\n\
           set r = i * 2\n\
           if i == 1 and not (r > 2.0) then\n\
           call N(i)\n\
           endif\n\
           return i\n\
           endfunction",
    );
    // call 丢弃返回值合法（语料实证：call CreateUnit(...) 遍地都是）
    clean(
        "native U takes nothing returns handle\n\
           function F takes nothing returns nothing\n\
           call U()\n\
           endfunction",
    );
    // null → handle / string
    clean(
        "function F takes nothing returns string\n\
           local string s = null\n\
           return null\n\
           endfunction",
    );
    // 类型链：unit → widget → handle
    clean(
        "type widget extends handle\n\
           type unit extends widget\n\
           native Get takes nothing returns unit\n\
           function F takes handle h returns nothing\n\
           set h = Get()\n\
           endfunction",
    );
    // 先声明后使用：顺序对了就干净
    clean(
        "function F takes nothing returns integer\n\
           return 1\n\
           endfunction\n\
           function G takes nothing returns integer\n\
           return F()\n\
           endfunction",
    );
}

#[test]
fn conversions_pjass_parity() {
    // real → integer：赋值语境拒
    has(
        "function F takes integer i returns nothing\n\
         local real r = 1.0\n\
         set i = r\n\
         endfunction",
        "无法从",
    );
    // int → real：参数处收（隐式）
    clean(
        "native R takes real x returns nothing\n\
           function F takes nothing returns nothing\n\
           call R(1)\n\
           endfunction",
    );
    // 返回**类型**不查（war3 return bug 血统，1.24+ 运行时零化；
    // Blizzard.j:5042/5231 是随游戏发行的反例——pjass 默认拒，游戏不拒）
    clean(
        "function F takes nothing returns real\n\
           return 1\n\
           endfunction",
    );
    clean(
        "function F takes nothing returns integer\n\
           local real r = 1.0\n\
           return r\n\
           endfunction",
    );
    clean(
        "type widget extends handle\n\
           type destructable extends widget\n\
           native Get takes nothing returns widget\n\
           function F takes nothing returns destructable\n\
           return Get()\n\
           endfunction",
    );
    // 但结构错误仍拒：nothing 函数带值 / 值函数裸 return
    has(
        "function F takes nothing returns nothing\n\
         return 1\n\
         endfunction",
        "不能带返回值",
    );
    has(
        "function F takes nothing returns integer\n\
         return\n\
         endfunction",
        "裸 return",
    );
    // null → boolean 拒（赋值语境）
    has(
        "function F takes boolean b returns nothing\n\
         set b = null\n\
         endfunction",
        "无法从 null",
    );
    // null → integer 过（pjass 怪癖：war3 运行时会炸，检查器放行）
    clean(
        "function F takes integer i returns nothing\n\
           set i = null\n\
           endfunction",
    );
}

#[test]
fn arity_and_undeclared() {
    has(
        "native N takes integer i returns nothing\n\
         function F takes nothing returns nothing\n\
         call N()\n\
         endfunction",
        "参数不足",
    );
    has(
        "native N takes integer i returns nothing\n\
         function F takes nothing returns nothing\n\
         call N(1, 2)\n\
         endfunction",
        "参数过多",
    );
    has(
        "function F takes nothing returns nothing\n\
         call Nope()\n\
         endfunction",
        "未声明函数",
    );
    has(
        "function F takes nothing returns nothing\n\
         set x = 1\n\
         endfunction",
        "未声明变量",
    );
    has(
        "function F takes nothing returns nothing\n\
         local integer i = j\n\
         endfunction",
        "未声明变量",
    );
    // 后声明不可见（先声明后使用）
    has(
        "function F takes nothing returns integer\n\
         return F2()\n\
         endfunction\n\
         function F2 takes nothing returns integer\n\
         return 1\n\
         endfunction",
        "未声明函数",
    );
}

#[test]
fn recursion_banned() {
    has(
        "function F takes nothing returns nothing\n\
         call F()\n\
         endfunction",
        "递归",
    );
    // 局部初始化里的自调用同样算
    has(
        "function F takes nothing returns nothing\n\
         local integer i = F()\n\
         endfunction",
        "递归",
    );
}

#[test]
fn missing_return_flow() {
    has(
        "function F takes nothing returns integer\n\
         endfunction",
        "不返回的路径",
    );
    // if 无 else：穿透路径存在 → 报
    has(
        "function F takes nothing returns integer\n\
         if true then\n\
         return 1\n\
         endif\n\
         endfunction",
        "不返回的路径",
    );
    // 穿透但有兜底 return → 净
    clean(
        "function F takes nothing returns integer\n\
           if true then\n\
           return 1\n\
           endif\n\
           return 2\n\
           endfunction",
    );
    // if/else 全返回 → 净
    clean(
        "function F takes nothing returns integer\n\
           if true then\n\
           return 1\n\
           else\n\
           return 2\n\
           endif\n\
           endfunction",
    );
    // returns nothing 不查 missing return
    clean(
        "function F takes nothing returns nothing\n\
           endfunction",
    );
}

#[test]
fn statement_rules() {
    // 常量赋值拒
    has(
        "globals\n\
         constant integer C = 1\n\
         endglobals\n\
         function F takes nothing returns nothing\n\
         set C = 2\n\
         endfunction",
        "常量",
    );
    // 条件须 boolean
    has(
        "function F takes nothing returns nothing\n\
         if 1 then\n\
         endif\n\
         endfunction",
        "转换到 boolean",
    );
    // 数组元素赋值类型
    has(
        "function F takes nothing returns nothing\n\
         local integer array a\n\
         set a[0] = 1.5\n\
         endfunction",
        "无法从 real",
    );
    has(
        "function F takes nothing returns nothing\n\
         local integer i\n\
         set i[0] = 1\n\
         endfunction",
        "不是数组",
    );
    has(
        "globals\n\
         integer array g\n\
         endglobals\n\
         function F takes nothing returns nothing\n\
         set g = 1\n\
         endfunction",
        "缺索引",
    );
    // code 数组拒
    has(
        "function F takes nothing returns nothing\n\
         local code array c\n\
         endfunction",
        "code 数组",
    );
    // exitwhen 须在 loop 内
    has(
        "function F takes nothing returns nothing\n\
         exitwhen true\n\
         endfunction",
        "不在 loop",
    );
    // native 在函数之后
    has(
        "function F takes nothing returns nothing\n\
         endfunction\n\
         native N takes nothing returns nothing",
        "之后",
    );
    // 未知类型
    has(
        "function F takes mystuff m returns nothing\n\
         endfunction",
        "未知类型",
    );
    // 函数与全局撞名
    has(
        "globals\n\
         integer F\n\
         endglobals\n\
         function F takes nothing returns nothing\n\
         endfunction",
        "已被定义",
    );
    // 函数名当变量
    has(
        "function F takes nothing returns nothing\n\
         endfunction\n\
         function G takes nothing returns nothing\n\
         set F = 1\n\
         endfunction",
        "当变量",
    );
    // 比较大小只数值；字符串相等比较 OK
    has(
        "function F takes string a, string b returns boolean\n\
         return a > b\n\
         endfunction",
        "只适用",
    );
    clean(
        "function F takes string a, string b returns boolean\n\
           return a == b\n\
           endfunction",
    );
    // 数组初始化器拒
    has(
        "function F takes nothing returns nothing\n\
         local integer array a = 1\n\
         endfunction",
        "初始化器",
    );
}

#[test]
fn operator_typing() {
    clean(
        "function F takes integer a, integer b returns integer\n\
           return a + b\n\
           endfunction",
    );
    clean(
        "function F takes integer a, real b returns real\n\
           return a + b\n\
           endfunction",
    );
    clean(
        "function F takes string a returns string\n\
           return a + \"x\"\n\
           endfunction",
    );
    has(
        "function F takes string a returns string\n\
         return a + 1\n\
         endfunction",
        "二元算术",
    );
    has(
        "function F takes integer a returns boolean\n\
         return a and true\n\
         endfunction",
        "转换到 boolean",
    );
    clean(
        "function F takes real r returns real\n\
           return -r\n\
           endfunction",
    );
}

#[test]
fn prelude_units_order() {
    // 引擎装载顺序：prelude 的 native 对主脚本可见，反过来不可
    let prelude = parse("native N takes integer i returns nothing\n").unwrap();
    let main_ok =
        parse("function F takes nothing returns nothing\n    call N(1)\nendfunction\n").unwrap();
    assert!(check(&[prelude.clone(), main_ok]).is_empty());
    let main_bad =
        parse("function F takes nothing returns nothing\n    call N(1)\nendfunction\n").unwrap();
    assert!(!check(&[main_bad, prelude]).is_empty());
}
