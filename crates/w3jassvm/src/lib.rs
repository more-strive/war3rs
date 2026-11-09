//! # w3jassvm
//!
//! JASS 虚拟机：AST 解释器先行（字节码是后续优化，接口不变）。
//!
//! 验收基准与 w3jass 相同——官方语料（TFT 安装的 common.j / Blizzard.j /
//! common.ai）：[common.j+Blizzard.j] 全局初始化与 `InitBlizzardGlobals`
//! 必须零错误跑完，且两次执行的全局快照逐值相同（确定性）。
//!
//! 设计约束：
//! - **确定性**：handle 顺序分配、无哈希迭代参与执行——同一脚本同一结果
//!   （服务器跑不可信地图脚本进锁步录像的前提）；
//! - **有界性**：燃料预算封顶一切执行，对抗脚本的死循环只会得到
//!   [`ExecErrorKind::OutOfFuel`]，不会挂住服务器；
//! - native 注册表从 common.j/common.ai 声明签名自动生成，未实现者按
//!   返回类型给零值桩，真实现清单逐步扩充；
//! - **时间模型 = 宿主推进制**：解释器不自己走时间，宿主按固定步长泵
//!   [`Interp::advance_clock`]，计时器/触发器事件按 (到期时刻, 布防序)
//!   确定-触发（引擎"每循环每计时器至多一次"的粒度，见 interp::sched）。
//!   内部时间用整数微秒，入参就近量化，避免 real 秒累加导致 tick 边界漂移。

pub mod interp;
pub mod natives;
pub mod value;

pub use interp::classify::UnitClassification;
pub use interp::events::{SpellCtx, SpellPhase};
pub use interp::item::ItemInfo;
pub use interp::multiboard::BoardView;
pub use interp::players::{PlayerControl, SlotState};
pub use interp::sim::{
    AbilityProfileWire, AttributeBonusesWire, BuffEffectWire, BuffProfileWire, CritProfileWire,
    DestructibleSeedWire, DestructibleTemplateWire, DropItemWire, HeroSeed, MorphProfileWire,
    PathGridWire, PickupItemWire, SimBackend, StepEventWire, SwapItemSlotsWire, UnitInitialState,
    UseItemOnDestructableWire, UseItemRequestWire, WorldBuffEvent, WorldDeath, WorldOrderEvent,
    WorldSpell,
};
pub use interp::{
    AbilityLadderEntry, ExecError, ExecErrorKind, Interp, InterpStats, ARRAY_MAX_INDEX,
    DEFAULT_FUEL,
};
pub use natives::NativeTable;
pub use value::{Handle, Kind, Value, PLAYER_BASE};

#[cfg(test)]
mod tests {
    use super::*;

    /// 泄漏式装载（单测专用）：Interp 借住 'static 单元，可自由返回
    fn load_leaked(src: &str) -> Interp<'static> {
        let prog = w3jass::parse(src).expect("语法");
        let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
        let mut it = Interp::new();
        it.load(units);
        it
    }

    /// 解析 → 装载 → 初始化全局 → 执行 main
    fn run(src: &str) -> Interp<'static> {
        let mut it = load_leaked(src);
        it.init_globals().expect("全局初始化");
        it.call("main").expect("main 执行");
        it
    }

    fn int(it: &Interp<'_>, name: &str) -> i32 {
        match it.global(name) {
            Some(Value::Int(i)) => *i,
            other => panic!("全局 {name} 应为整数，实际 {other:?}"),
        }
    }

    fn real(it: &Interp<'_>, name: &str) -> f32 {
        match it.global(name) {
            Some(Value::Real(r)) => *r,
            other => panic!("全局 {name} 应为实数，实际 {other:?}"),
        }
    }

    fn str_of(it: &Interp<'_>, name: &str) -> String {
        match it.global(name) {
            Some(Value::Str(s)) => s.to_string(),
            other => panic!("全局 {name} 应为字符串，实际 {other:?}"),
        }
    }

    #[test]
    fn arithmetic_int_semantics() {
        let it = run(
            "globals\ninteger a = 7 / 2\ninteger b = -7 / 2\ninteger c = 2147483647 + 1\nendglobals\nfunction main takes nothing returns nothing\nendfunction",
        );
        assert_eq!(int(&it, "a"), 3); // 截断
        assert_eq!(int(&it, "b"), -3);
        assert_eq!(int(&it, "c"), -2147483648); // 32 位回绕
    }

    #[test]
    fn real_and_mixed_arithmetic() {
        let it = run(
            "globals\nreal a = 1 + 0.5\nreal b = 3 * 0.5\nreal c = 1.0 / 4\nendglobals\nfunction main takes nothing returns nothing\nendfunction",
        );
        assert_eq!(real(&it, "a"), 1.5);
        assert_eq!(real(&it, "b"), 1.5);
        assert_eq!(real(&it, "c"), 0.25);
    }

    #[test]
    fn string_concat_and_compare() {
        let it = run(
            "globals\nstring s = \"ab\" + \"cd\"\nboolean e = \"ab\" == \"ab\"\nendglobals\nfunction main takes nothing returns nothing\nendfunction",
        );
        assert_eq!(str_of(&it, "s"), "abcd");
        assert_eq!(it.global("e"), Some(&Value::Bool(true)));
    }

    #[test]
    fn control_flow_if_elseif_loop() {
        let it = run("
globals
integer r1 = 0
integer r2 = 0
integer sum = 0
integer i = 1
endglobals
function classify takes integer x returns integer
    if x < 0 then
        return -1
    elseif x == 0 then
        return 0
    else
        return 1
    endif
endfunction
function main takes nothing returns nothing
    set r1 = classify(5)
    set r2 = classify(-5)
    loop
    exitwhen i > 10
        set sum = sum + i
        set i = i + 1
    endloop
endfunction");
        assert_eq!(int(&it, "r1"), 1);
        assert_eq!(int(&it, "r2"), -1);
        assert_eq!(int(&it, "sum"), 55);
    }

    #[test]
    fn arrays_default_write_read_bounds() {
        let it = run("
globals
integer array a
string array s
integer d1 = 0
string d2 = \"x\"
integer w = 0
endglobals
function main takes nothing returns nothing
    set d1 = a[7]
    set d2 = s[2]
    set a[3] = 9
    set w = a[3]
endfunction");
        // 未写槽 = 声明类型零值
        assert_eq!(int(&it, "d1"), 0);
        assert_eq!(str_of(&it, "d2"), "");
        assert_eq!(int(&it, "w"), 9);

        // 越界（上限 8191 / 负值）= 1.24+ 运行时错误
        let mut it = load_leaked(
            "globals\ninteger array a\nendglobals\nfunction main takes nothing returns nothing\nset a[8192] = 1\nendfunction",
        );
        it.init_globals().unwrap();
        assert_eq!(
            it.call("main").unwrap_err().kind,
            ExecErrorKind::BadIndex(8192)
        );

        let mut it = load_leaked(
            "globals\ninteger array a\nendglobals\nfunction main takes nothing returns nothing\nset a[-1] = 1\nendfunction",
        );
        it.init_globals().unwrap();
        assert_eq!(
            it.call("main").unwrap_err().kind,
            ExecErrorKind::BadIndex(-1)
        );
    }

    #[test]
    fn return_zero_on_mismatch_124_rule() {
        let it = run("
globals
integer z = 0
real r = 0.0
endglobals
function BadInt takes nothing returns integer
    return 2.5
endfunction
function OkReal takes nothing returns real
    return 3
endfunction
function main takes nothing returns nothing
    set z = BadInt()
    set r = OkReal()
endfunction");
        // 1.24+：real→int 错型返回零化；int→real 合法隐转真转值
        assert_eq!(int(&it, "z"), 0);
        assert_eq!(real(&it, "r"), 3.0);
    }

    #[test]
    fn short_circuit_evaluation() {
        let it = run("
globals
integer hits = 0
boolean r1 = false
boolean r2 = false
endglobals
function bump takes nothing returns boolean
    set hits = hits + 1
    return true
endfunction
function main takes nothing returns nothing
    set r1 = false and bump()
    set r2 = true or bump()
endfunction");
        // 短路：两次都未求值右操作数
        assert_eq!(int(&it, "hits"), 0);
        assert_eq!(it.global("r1"), Some(&Value::Bool(false)));
        assert_eq!(it.global("r2"), Some(&Value::Bool(true)));
    }

    #[test]
    fn fuel_exhaustion_not_hang() {
        // 限量解释器：空 loop 每 Iter 耗 1 燃料，1000 步内必须以 OutOfFuel 收场
        let prog = w3jass::parse(
            "function main takes nothing returns nothing\nloop\nendloop\nendfunction",
        )
        .expect("语法");
        let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
        let mut it = Interp::with_fuel(1000);
        it.load(units);
        let err = it.call("main").unwrap_err();
        assert_eq!(err.kind, ExecErrorKind::OutOfFuel);
    }

    #[test]
    fn runtime_errors() {
        // 整数除零
        let mut it =
            load_leaked("function main takes nothing returns integer\nreturn 1 / 0\nendfunction");
        assert_eq!(it.call("main").unwrap_err().kind, ExecErrorKind::DivByZero);
        // 实数除零不报错（f32 语义 → inf）
        let mut it =
            load_leaked("function main takes nothing returns real\nreturn 1.0 / 0.0\nendfunction");
        match it.call("main").unwrap() {
            Value::Real(r) => assert!(r.is_infinite()),
            other => panic!("{other:?}"),
        }
        // exitwhen 逃出函数
        let mut it =
            load_leaked("function main takes nothing returns nothing\nexitwhen true\nendfunction");
        assert_eq!(
            it.call("main").unwrap_err().kind,
            ExecErrorKind::ExitOutsideLoop
        );
        // 未声明函数
        let mut it =
            load_leaked("function main takes nothing returns nothing\ncall Nope()\nendfunction");
        assert_eq!(
            it.call("main").unwrap_err().kind,
            ExecErrorKind::UnknownFunction("Nope".into())
        );
    }

    #[test]
    fn native_stubs_conversions_creators() {
        let it = run("
native I2S takes integer i returns string
native R2S takes real r returns string
native S2I takes string s returns integer
native B2S takes boolean b returns string
native CreateTimer takes nothing returns timer
native Player takes integer i returns player
native Unimplemented takes integer x returns boolean
globals
string a = I2S(42)
string b = R2S(1.0)
integer c = S2I(\"17x\")
string d = B2S(true)
timer t1 = CreateTimer()
timer t2 = CreateTimer()
player p0 = Player(0)
player p1 = Player(1)
boolean stub = false
endglobals
function main takes nothing returns nothing
    set stub = Unimplemented(3)
endfunction");
        assert_eq!(str_of(&it, "a"), "42");
        assert_eq!(str_of(&it, "b"), "1.000"); // 引擎固定 3 位小数
        assert_eq!(int(&it, "c"), 17); // C atoi 前缀解析
        assert_eq!(str_of(&it, "d"), "true");
        // 签名驱动零值桩：boolean 返回 → false
        assert_eq!(it.global("stub"), Some(&Value::Bool(false)));
        // creator：两次调用不同柄
        assert_ne!(it.global("t1"), it.global("t2"));
        // Player：稳定柄，从 0x10000001 起
        assert_eq!(it.global("p0"), Some(&Value::Handle(Handle(PLAYER_BASE))));
        assert_ne!(it.global("p0"), it.global("p1"));
    }

    #[test]
    fn determinism_two_runs_same_snapshot() {
        let prog = w3jass::parse(
            "
native CreateTimer takes nothing returns timer
native CreateGroup takes nothing returns group
native Player takes integer i returns player
globals
timer a = CreateTimer()
group g = CreateGroup()
player p = Player(3)
timer b = CreateTimer()
endglobals
function main takes nothing returns nothing
endfunction",
        )
        .expect("语法");
        let units = vec![prog];
        let run_once = |units: &[w3jass::Program]| {
            let mut it = Interp::new();
            it.load(units);
            it.init_globals().unwrap();
            it.call("main").unwrap();
            it.global_snapshot()
        };
        let s1 = run_once(&units);
        let s2 = run_once(&units);
        assert_eq!(s1, s2);
        // 且句柄确实在分配（不是全 null）
        assert!(matches!(
            s1.iter().find(|(k, _)| k == "a"),
            Some((_, Value::Handle(_)))
        ));
    }
}
