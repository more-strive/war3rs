//! 「首次攻击」脚本侧钉值（DOTA-FIRSTATTACK-W 续棒，2026-12-17）：DotA v6.83d 攻击
//! 事件（`UMI` 16 玩家形）与逐单位死亡（`TriggerRegisterUnitEvent` 形）的代表性登记
//! 块逐行对拍＋脚本侧总量（运行期在册数的上界）。纯脚本对拍，不起会话。
//!
//! 行号、块归属与证据出处以根套件 `tests/dota_firstattack_e0328.rs` 模块头为准。

use super::harness::{function_owners, line_at};

/// 攻击事件登记块（`LCO`）：L21615–21625。
pub const LCO_BLOCK: std::ops::RangeInclusive<usize> = 21615..=21625;
/// 逐单位死亡登记块（`U5I`）：L4235–4240。
pub const U5I_BLOCK: std::ops::RangeInclusive<usize> = 4233..=4242;
/// `call UMI(t,EVENT_PLAYER_UNIT_ATTACKED)` 全脚本出现次数。
pub const SCRIPT_UMI_ATTACKED: usize = 60;
/// `TriggerRegisterUnitEvent(…,EVENT_UNIT_DEATH)` 全脚本出现次数。
pub const SCRIPT_UNIT_DEATH_REGS: usize = 205;

pub fn check_script(script: &str) {
    let lines: Vec<&str> = script.lines().collect();
    let owners = function_owners(script);

    // ① LCO 块：16 玩家攻击事件登记＋0.1s 周期计时器＋条件 LAO。
    let (from, to) = (*LCO_BLOCK.start(), *LCO_BLOCK.end());
    let want: Vec<(&str, &str)> = [
        ("set t=CreateTrigger()", "LCO"),
        ("set S5I=GetHandleId(t)", "LCO"),
        ("call SaveInteger(LY,(S5I),(34),(0))", "LCO"),
        ("call SaveUnitHandle(LY,(S5I),(2),(P7I))", "LCO"),
        ("call SaveBoolean(LY,(S5I),(671),(false))", "LCO"),
        (
            "call SaveEffectHandle(LY,(S5I),(32),(AddSpecialEffectTarget(\"war3mapImported\\\\SmokeOfDeceit.mdx\",P7I,\"chest\")))",
            "LCO",
        ),
        ("call SaveInteger(LY,(GetHandleId((P7I))),((4420)),(1))", "LCO"),
        ("call UMI(t,EVENT_PLAYER_UNIT_ATTACKED)", "LCO"),
        ("call TriggerRegisterTimerEvent(t,.1,true)", "LCO"),
        ("call TriggerAddCondition(t,Condition(function LAO))", "LCO"),
        ("set t=null", "LCO"),
    ]
    .to_vec();
    for (i, (text, owner)) in want.iter().enumerate() {
        let n = from + i;
        let (line, got) = line_at(&lines, &owners, n);
        assert_eq!(line.trim(), *text, "L{n} LCO 块");
        assert_eq!(got, *owner, "L{n} 所属函数");
    }
    assert_eq!(*LCO_BLOCK.end(), to, "LCO 块界");

    // ② U5I 块：逐单位死亡登记＋单发计时器＋条件 U4I。
    let want_u5i: Vec<(&str, &str)> = [
        (
            "function U5I takes string U2I,unit SWI,string U3I,real M5I returns nothing",
            "U5I",
        ),
        ("local effect fx=AddSpecialEffectTarget(U2I,SWI,U3I)", "U5I"),
        ("local trigger t=CreateTrigger()", "U5I"),
        ("local integer S5I=GetHandleId(t)", "U5I"),
        ("call SaveEffectHandle(LY,(S5I),(32),(fx))", "U5I"),
        (
            "call TriggerRegisterUnitEvent(t,SWI,EVENT_UNIT_DEATH)",
            "U5I",
        ),
        ("call TriggerRegisterTimerEvent(t,M5I,false)", "U5I"),
        ("call TriggerAddCondition(t,Condition(function U4I))", "U5I"),
        ("set fx=null", "U5I"),
        ("set t=null", "U5I"),
    ]
    .to_vec();
    for (i, (text, owner)) in want_u5i.iter().enumerate() {
        let n = *U5I_BLOCK.start() + i;
        let (line, got) = line_at(&lines, &owners, n);
        assert_eq!(line.trim(), *text, "L{n} U5I 块");
        assert_eq!(got, *owner, "L{n} 所属函数");
    }

    // ③ 脚本侧总量（运行期在册数的上界——模式函数/未执行分支不跑 main）。
    let umi_attacked = lines
        .iter()
        .filter(|l| l.trim() == "call UMI(t,EVENT_PLAYER_UNIT_ATTACKED)")
        .count();
    assert_eq!(umi_attacked, SCRIPT_UMI_ATTACKED, "UMI ATTACKED 调用总数");
    let unit_death_regs = lines
        .iter()
        .filter(|l| l.contains("TriggerRegisterUnitEvent") && l.contains("EVENT_UNIT_DEATH)"))
        .count();
    assert_eq!(
        unit_death_regs, SCRIPT_UNIT_DEATH_REGS,
        "逐单位死亡登记调用总数"
    );
    eprintln!(
        "SCRIPT umi_attacked={umi_attacked} unit_death_regs={unit_death_regs} lco=U5I blocks pinned"
    );
}
