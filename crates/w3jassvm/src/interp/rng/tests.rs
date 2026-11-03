//! RNG 域测试：区间/覆盖 / 确定性与种子重置 / 退化边界 / R1O 惯用法回归

use crate::{Interp, Value};

const NATIVES: &str = "
native GetRandomInt takes integer lowBound, integer highBound returns integer
native GetRandomReal takes real lowBound, real highBound returns real
native SetRandomSeed takes integer seed returns nothing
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

fn real(it: &Interp<'_>, n: &str) -> f32 {
    match it.global(n) {
        Some(Value::Real(r)) => *r,
        o => panic!("{n} 应为实数，实际 {o:?}"),
    }
}

/// 区间闭边界 + 全值覆盖：[-3,7] 十一档每档都该命中（2 万掷，确定性下
/// 原版算法全覆盖无悬念——周期 8.97M 远大于样本量）
const RANGE_SRC: &str = "
globals
integer vmin = 1000
integer vmax = -1000
integer distinct = 0
integer array seen
integer i = 0
integer r = 0
endglobals
function main takes nothing returns nothing
    loop
    exitwhen i >= 20000
        set r = GetRandomInt(-3, 7)
        if r < vmin then
            set vmin = r
        endif
        if r > vmax then
            set vmax = r
        endif
        if seen[r + 3] == 0 then
            set distinct = distinct + 1
        endif
        set seen[r + 3] = seen[r + 3] + 1
        set i = i + 1
    endloop
endfunction";

#[test]
fn int_range_and_coverage() {
    let it = load(RANGE_SRC);
    assert_eq!(int(&it, "vmin"), -3, "下界应命中");
    assert_eq!(int(&it, "vmax"), 7, "上界应命中");
    assert_eq!(int(&it, "distinct"), 11, "十一档全命中");
}

/// 同脚本同结果（确定性纪律）；SetRandomSeed 重置后序列复现
const SEQ_SRC: &str = "
globals
integer a1 = 0
integer a2 = 0
integer b1 = 0
integer b2 = 0
integer c1 = 0
integer c2 = 0
endglobals
function main takes nothing returns nothing
    set a1 = GetRandomInt(0, 1000000)
    set a2 = GetRandomInt(0, 1000000)
    call SetRandomSeed(42)
    set b1 = GetRandomInt(0, 1000000)
    set b2 = GetRandomInt(0, 1000000)
    call SetRandomSeed(42)
    set c1 = GetRandomInt(0, 1000000)
    set c2 = GetRandomInt(0, 1000000)
endfunction";

#[test]
fn determinism_and_seed_reset() {
    let it1 = load(SEQ_SRC);
    let it2 = load(SEQ_SRC);
    // 双实例同种子流：逐位相同
    assert_eq!(int(&it1, "a1"), int(&it2, "a1"));
    assert_eq!(int(&it1, "a2"), int(&it2, "a2"));
    // 默认流与 42 号种子流应不同（避免退化为常数列）
    assert_ne!(int(&it1, "a1"), int(&it1, "b1"));
    // 重置同种子：序列复现
    assert_eq!(int(&it1, "b1"), int(&it1, "c1"));
    assert_eq!(int(&it1, "b2"), int(&it1, "c2"));
}

/// 退化边界：lo==hi 恒等；lo>hi **不交换**（原版 1.26 语义，ADR-0007：
/// 返回 lo + [0,|hi-lo|]，可越 hi——2.2b 修正旧「交换」假设档）；
/// 全 i32 跨度不惊慌
#[test]
fn degenerate_and_swapped_bounds() {
    let it = load(
        "
globals
integer k = 0
integer s = 0
integer wmin = 1000
integer wmax = -1000
integer r = 0
integer i = 0
endglobals
function main takes nothing returns nothing
    set k = GetRandomInt(5, 5)
    set s = GetRandomInt(7, 3)
    loop
    exitwhen i >= 1000
        set r = GetRandomInt(-2147483647, 2147483647)
        if r < wmin then
            set wmin = r
        endif
        if r > wmax then
            set wmax = r
        endif
        set i = i + 1
    endloop
endfunction",
    );
    assert_eq!(int(&it, "k"), 5, "lo==hi 恒等");
    let s = int(&it, "s");
    assert!(
        (7..=11).contains(&s),
        "lo>hi 原版不交换：7+[0,4]∈[7,11]：{s}"
    );
    assert!(
        int(&it, "wmin") <= 0 && int(&it, "wmax") >= 0,
        "全跨度千掷应跨零分布（min≤0≤max）"
    );
}

/// 原版 parity 金标准（ADR-0007 附录 B，真机 DisplayTimedTextToPlayer
/// 输出）：seed 12345 首三掷必须逐位一致——算法/常数表/播种位域任何
/// 一处转写走样，此锁即红
#[test]
fn original_parity_golden() {
    let it = load(
        "
globals
integer g1 = 0
integer g2 = 0
integer g3 = 0
endglobals
function main takes nothing returns nothing
    call SetRandomSeed(12345)
    set g1 = GetRandomInt(0, 1000000)
    set g2 = GetRandomInt(0, 1000000)
    set g3 = GetRandomInt(0, 1000000)
endfunction",
    );
    assert_eq!(int(&it, "g1"), 189832, "金标准 #1（ADR-0007 附录 B）");
    assert_eq!(int(&it, "g2"), 638801, "金标准 #2（ADR-0007 附录 B）");
    assert_eq!(int(&it, "g3"), 925099, "金标准 #3（ADR-0007 附录 B）");
}

/// real 侧软浮点位级金标准（ADR-0007 决策 3 收尾）：seed 12345 三掷后
/// 连续六抽（Hive 帖 r4/r4W/r5/r5W/r6/r6W 序列），期望位型 = 独立参考
/// 脚本逐位对拍 PyJASSPrng 的输出。**真机显示残差记录**：三位 R2S 显示
/// （2.566/1.568/-0.997）按四舍五入语义全吻合；9 位 R2SW 显示与参考差
/// ~1ulp——与作者 demo 自身输出同样不一致（游戏侧逐位取数显示链的截
/// 断累差），终审挂 4.3 真机探针
#[test]
fn real_softfloat_golden_bits() {
    let mut r = super::Rng::new();
    r.set_seed(12345);
    assert_eq!(r.int_in(0, 1000000), 189832);
    assert_eq!(r.int_in(0, 1000000), 638801);
    assert_eq!(r.int_in(0, 1000000), 925099);
    // (lo, hi, 期望位型, 帖内标签)。3.14 是帖内原参数值（非 π 拼写错）
    #[allow(clippy::approx_constant)]
    let pi_ish: f32 = 3.14;
    let cases: [(f32, f32, u32, &str); 6] = [
        (2.245, 6.532, 0x4024_339C, "r4"),
        (2.245, 6.532, 0x408C_F668, "r4W"),
        (1.1, 2.5, 0x3FC8_BE2C, "r5"),
        (1.1, 2.5, 0x3FA3_3FF6, "r5W"),
        (-2.1, pi_ish, 0xBF7F_47CC, "r6"),
        (-2.1, pi_ish, 0x3D12_A180, "r6W"),
    ];
    for (lo, hi, want, tag) in cases {
        let got = r.real_in(lo, hi).to_bits();
        assert_eq!(
            got, want,
            "{tag} 位型偏离参考（软浮点三件套或 real 路径转写走样）"
        );
    }
}

/// 实数区间：界内 + 非退化
#[test]
fn real_range() {
    let it = load(
        "
globals
real rmin = 1000.0
real rmax = -1000.0
real i = 0.0
endglobals
function main takes nothing returns nothing
    loop
    exitwhen i >= 10000.0
        set rmin = GetRandomReal(1.5, 3.5)
        if rmin > rmax then
            set rmax = rmin
        endif
        set i = i + 1.0
    endloop
endfunction",
    );
    assert!(
        real(&it, "rmin") >= 1.5 && real(&it, "rmin") <= 3.5,
        "下界样本界内"
    );
    assert!(
        real(&it, "rmax") >= 1.5 && real(&it, "rmax") <= 3.5,
        "上界样本界内"
    );
    assert!(real(&it, "rmax") > real(&it, "rmin"), "非退化（非恒等值）");
}

/// R1O 惯用法回归（1.0 根因的直击锁）：「掷骰直到与上次不同」在
/// 全局数组首值 0 上必须退出——零值桩时代此处死循环（燃料探针实证）。
/// 首调必出 [1,100]（≠0 即退出），限燃料防回归挂死测试进程
#[test]
fn reroll_until_different_exits() {
    let mut it = Interp::with_fuel(1_000_000);
    let prog = w3jass::parse(&format!(
        "{NATIVES}\n
globals
integer array S30
integer got = 0
endglobals
function R1O takes integer ROO,integer G0O,integer R2O returns integer
local integer R3O=S30[ROO]
local integer R4O=GetRandomInt(G0O,R2O)
loop
exitwhen R3O!=R4O
set R4O=GetRandomInt(G0O,R2O)
endloop
set S30[ROO]=R4O
return R4O
endfunction
function main takes nothing returns nothing
    set got = R1O(0, 1, 100)
endfunction"
    ))
    .expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    it.load(units);
    it.init_globals().expect("全局初始化");
    it.call("main")
        .expect("R1O 必须退出（零值桩时代此处死循环）");
    let got = int(&it, "got");
    assert!((1..=100).contains(&got), "首调应掷出 [1,100]：{got}");
}
