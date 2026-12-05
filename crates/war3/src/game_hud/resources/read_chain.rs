//! 玩家状态格读数链（E-0333 ①／落码契约 H1；HUD-W 纯消费写码，2026-12-05）。
//!
//! 状态格＝`容器+0x40+idx×16`（idx＝common.j `PLAYER_STATE`）；格读原语
//! `FUN_6f039860(ecx=&格)`＝句柄对→对象→`+0x78` 原值。
//! - 黄金／木材读原语 `FUN_6f247d30`／`FUN_6f248080`＝原值 `/10` 向零截断
//!   （hudres-emu §1 十二例，含 −1／−10／INT_MIN）；
//! - 食物占用读原语 `FUN_6f247d20`＝`容器+0x90` 格原值（不 `/10`）；
//! - 格读取壳 `FUN_6f1c3360(容器, idx)`＝取格后 **idx∈{1,2} 时再 `/10`，其余
//!   idx 原值**（7 idx × 9 raw 全等）——非「单调转发」（E-0333 勘误候选 K1）。
//!
//! 验收＝`tests/battle_hud_e0333.rs`（hudres-emu §1、hudres-static §3a／§7）。

/// 状态格首偏移（格＝容器 + [`CELL_BASE_OFF`] + idx × [`CELL_STRIDE`]）。
pub const CELL_BASE_OFF: usize = 0x40;
/// 状态格步长。
pub const CELL_STRIDE: usize = 16;
/// 格读原语 `FUN_6f039860`（`edx=[ecx+0xc]; ecx=[ecx+8]; call FUN_6f037350;
/// eax=[eax+0x78]`）。
pub const CELL_READ_VA: u32 = 0x6f03_9860;
/// 格读取壳 `FUN_6f1c3360`。
pub const CELL_DIV_VA: u32 = 0x6f1c_3360;
/// 食物占用读原语 `FUN_6f247d20` 所读格（＝idx 5 的格）。
pub const FOOD_USED_CELL_OFF: usize = 0x90;

/// common.j `PLAYER_STATE_GAME_RESULT`。
pub const PS_GAME_RESULT: i32 = 0;
/// common.j `PLAYER_STATE_RESOURCE_GOLD`（×10 编码域）。
pub const PS_GOLD: i32 = 1;
/// common.j `PLAYER_STATE_RESOURCE_LUMBER`（×10 编码域）。
pub const PS_LUMBER: i32 = 2;
/// common.j `PLAYER_STATE_FOOD_CAP`。
pub const PS_FOOD_CAP: i32 = 4;
/// common.j `PLAYER_STATE_FOOD_USED`。
pub const PS_FOOD_USED: i32 = 5;
/// common.j `PLAYER_STATE_FOOD_CAP_CEILING`。
pub const PS_FOOD_CAP_CEILING: i32 = 6;
/// common.j `PLAYER_STATE_ALLIED_VICTORY`。
pub const PS_ALLIED_VICTORY: i32 = 8;
/// common.j `PLAYER_STATE_OBSERVER`（读数站门＝本机容器此格）。
pub const PS_OBSERVER: i32 = 11;
/// common.j `PLAYER_STATE_GOLD_UPKEEP_RATE`。
pub const PS_GOLD_UPKEEP_RATE: i32 = 13;
/// common.j `PLAYER_STATE_LUMBER_UPKEEP_RATE`。
pub const PS_LUMBER_UPKEEP_RATE: i32 = 14;

/// E-0333 ① 十个已证 idx 及其 common.j 名（其余 idx 的名与行为未取证）。
const NAMED: [(i32, &str); 10] = [
    (PS_GAME_RESULT, "GAME_RESULT"),
    (PS_GOLD, "RESOURCE_GOLD"),
    (PS_LUMBER, "RESOURCE_LUMBER"),
    (PS_FOOD_CAP, "FOOD_CAP"),
    (PS_FOOD_USED, "FOOD_USED"),
    (PS_FOOD_CAP_CEILING, "FOOD_CAP_CEILING"),
    (PS_ALLIED_VICTORY, "ALLIED_VICTORY"),
    (PS_OBSERVER, "OBSERVER"),
    (PS_GOLD_UPKEEP_RATE, "GOLD_UPKEEP_RATE"),
    (PS_LUMBER_UPKEEP_RATE, "LUMBER_UPKEEP_RATE"),
];

/// idx 的 common.j `PLAYER_STATE` 名（未取证 idx ⇒ `None`）。
pub const fn player_state_name(idx: i32) -> Option<&'static str> {
    let mut k = 0;
    while k < NAMED.len() {
        if NAMED[k].0 == idx {
            return Some(NAMED[k].1);
        }
        k += 1;
    }
    None
}

/// 状态格字节偏移＝`容器+0x40+idx×16`。
pub const fn cell_offset(idx: i32) -> usize {
    (CELL_BASE_OFF as isize + CELL_STRIDE as isize * idx as isize) as usize
}

/// `/10` 向零截断（x86 `idiv`；INT_MIN／10 无溢出）。
pub const fn trunc_div10(raw: i32) -> i32 {
    raw / 10
}

/// 格读取壳 `FUN_6f1c3360(容器, idx)` 的值域：格原值经 idx∈{1,2} 时 `/10`
/// （向零截断），其余 idx 原值。`raw`＝该格经 [`CELL_READ_VA`] 的原值。
pub const fn cell_value(raw: i32, idx: i32) -> i32 {
    if idx == PS_GOLD || idx == PS_LUMBER {
        trunc_div10(raw)
    } else {
        raw
    }
}

/// 黄金读原语 `FUN_6f247d30`（黄金格原值 `/10`）。
pub const fn read_gold(raw: i32) -> i32 {
    trunc_div10(raw)
}

/// 木材读原语 `FUN_6f248080`（木材格原值 `/10`）。
pub const fn read_lumber(raw: i32) -> i32 {
    trunc_div10(raw)
}

/// 食物占用读原语 `FUN_6f247d20`（`容器+0x90` 格原值，不 `/10`）。
pub const fn read_food_used(raw: i32) -> i32 {
    raw
}
