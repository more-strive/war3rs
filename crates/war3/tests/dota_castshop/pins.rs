//! 「施法与购物」脚本侧钉值（DOTA-CASTSHOP-W 续棒 2，2026-12-17）：DotA v6.83d 施法
//! EFFECT（`FKO`）与物品（`FYO`）两代表登记块逐行对拍＋脚本侧 `UMI` 调用总量（运行
//! 期在册数的上界）。纯脚本对拍，不起会话。
//!
//! 行号、块归属与证据出处以根套件 `tests/dota_castshop_e0328.rs` 模块头为准。

use super::harness::{function_owners, line_at};

/// main 内施法 EFFECT 登记块（`FKO`）：L97129–97132。
pub const FKO_BLOCK: std::ops::RangeInclusive<usize> = 97129..=97132;
/// main 内物品登记块（`FYO`）：L97122–97127。
pub const FYO_BLOCK: std::ops::RangeInclusive<usize> = 97122..=97127;

/// `UMI(t,EVENT_PLAYER_UNIT_SPELL_*)` 全脚本调用数（键序 CHANNEL/CAST/EFFECT/
/// FINISH/ENDCAST）。
pub const SCRIPT_UMI_SPELL: [usize; 5] = [5, 49, 379, 5, 3];
/// `UMI(t,EVENT_PLAYER_UNIT_{DROP,PICKUP,USE,PAWN}_ITEM)` 全脚本调用数。
pub const SCRIPT_UMI_ITEM: [usize; 4] = [6, 12, 2, 3];

pub fn check_script(script: &str) {
    let lines: Vec<&str> = script.lines().collect();
    let owners = function_owners(script);

    // ① FKO 块：main 内施法 EFFECT 登记。
    let (from, to) = (*FKO_BLOCK.start(), *FKO_BLOCK.end());
    let want_fko: Vec<(&str, &str)> = [
        ("set t=CreateTrigger()", "main"),
        (
            "call TriggerAddCondition(t,Condition(function FKO))",
            "main",
        ),
        ("call UMI(t,EVENT_PLAYER_UNIT_SPELL_EFFECT)", "main"),
        ("set t=null", "main"),
    ]
    .to_vec();
    for (i, (text, owner)) in want_fko.iter().enumerate() {
        let n = from + i;
        let (line, got) = line_at(&lines, &owners, n);
        assert_eq!(line.trim(), *text, "L{n} FKO 块");
        assert_eq!(got, *owner, "L{n} 所属函数");
    }
    assert_eq!(to, 97132, "FKO 块界");

    // ② FYO 块：main 内物品三键登记＋条件＋句柄。
    let want_fyo: Vec<(&str, &str)> = [
        ("set t=CreateTrigger()", "main"),
        ("call UMI(t,EVENT_PLAYER_UNIT_PICKUP_ITEM)", "main"),
        ("call UMI(t,EVENT_PLAYER_UNIT_DROP_ITEM)", "main"),
        ("call UMI(t,EVENT_PLAYER_UNIT_PAWN_ITEM)", "main"),
        (
            "call TriggerAddCondition(t,Condition(function FYO))",
            "main",
        ),
        ("set LY0=t", "main"),
    ]
    .to_vec();
    for (i, (text, owner)) in want_fyo.iter().enumerate() {
        let n = *FYO_BLOCK.start() + i;
        let (line, got) = line_at(&lines, &owners, n);
        assert_eq!(line.trim(), *text, "L{n} FYO 块");
        assert_eq!(got, *owner, "L{n} 所属函数");
    }

    // ③ 脚本侧总量（运行期在册数的上界——模式函数/未执行支不跑 main）。
    let spell_events = [
        "EVENT_PLAYER_UNIT_SPELL_CHANNEL",
        "EVENT_PLAYER_UNIT_SPELL_CAST",
        "EVENT_PLAYER_UNIT_SPELL_EFFECT",
        "EVENT_PLAYER_UNIT_SPELL_FINISH",
        "EVENT_PLAYER_UNIT_SPELL_ENDCAST",
    ];
    for (ev, want) in spell_events.iter().zip(SCRIPT_UMI_SPELL.iter()) {
        let needle = format!("call UMI(t,{ev})");
        let got = lines.iter().filter(|l| l.trim() == needle).count();
        assert_eq!(got, *want, "脚本侧 {ev} UMI 调用总数");
    }
    let item_events = [
        "EVENT_PLAYER_UNIT_DROP_ITEM",
        "EVENT_PLAYER_UNIT_PICKUP_ITEM",
        "EVENT_PLAYER_UNIT_USE_ITEM",
        "EVENT_PLAYER_UNIT_PAWN_ITEM",
    ];
    for (ev, want) in item_events.iter().zip(SCRIPT_UMI_ITEM.iter()) {
        let needle = format!("call UMI(t,{ev})");
        let got = lines.iter().filter(|l| l.trim() == needle).count();
        assert_eq!(got, *want, "脚本侧 {ev} UMI 调用总数");
    }
    eprintln!(
        "SCRIPT fko/fyo blocks pinned spell={:?} item={:?}",
        SCRIPT_UMI_SPELL, SCRIPT_UMI_ITEM
    );
}
