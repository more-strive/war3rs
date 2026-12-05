//! 文本帧状态色（E-0333 ⑥／落码契约 H8；HUD-W 纯消费写码，2026-12-05）。
//!
//! CTextFrame 槽 vt+0x108 `FUN_6f0aa2d0` 前段（执行至 `0x6f0aa3c2` 止，取
//! `[ebp-4]` 色值）：
//! - 非 enabled（状态位 1 清）⇒ 定义标志 `[[+0x1f0]]&0x80` 置则取 `[+0x1fc]`，
//!   否则 `FUN_6f0a9700([+0x1f4])` 取灰度；
//! - enabled ⇒ (定义标志 &0x200 ∧ 状态位 0x10) ∨ (能力位 1 ∧ 状态位 2) 则取
//!   `[+0x1f8]`，否则 `[+0x1f4]`；
//! - 灰度＝字节 1×0x97、字节 2×0x4d、字节 0×0x1c 各 `>>8` 求和取低 8 位，
//!   三字节同值、字节 3 原样。
//!
//! 验收＝`tests/battle_hud_e0333.rs`（hudres-emu §12；hudres-static §3i）。

/// 定义标志指针字段 `[this+0x1f0]`。
pub const DEF_FLAGS_PTR_OFF: usize = 0x1f0;
/// 三色槽 `[+0x1f4]`（常态）／`[+0x1f8]`（高亮）／`[+0x1fc]`（禁用）。
pub const COLOR_OFF: [usize; 3] = [0x1f4, 0x1f8, 0x1fc];
/// 灰度体 `FUN_6f0a9700`。
pub const GRAYSCALE_VA: u32 = 0x6f0a_9700;
/// 色选择段止址（`movss xmm0,[esi+0x114]` 之前）。
pub const COLOR_SELECT_END_VA: u32 = 0x6f0a_a3c2;
/// 灰度三系数（字节 1／字节 2／字节 0）。
pub const GRAY_COEFS: [u32; 3] = [0x97, 0x4d, 0x1c];
/// 灰度三系数各自作用的字节位（字节 1／2／0）。
pub const GRAY_BYTE_ORDER: [u32; 3] = [1, 2, 0];
/// 定义标志 0x80：非 enabled 时取禁用色。
pub const DEF_FLAG_DISABLED_COLOR: u32 = 0x80;
/// 定义标志 0x200：enabled ∧ 状态位 0x10 时取高亮色。
pub const DEF_FLAG_HIGHLIGHT_STATE: u32 = 0x200;
/// 与定义标志 0x200 配对的状态位。
pub const FLAG_HIGHLIGHT_STATE: u32 = 0x10;
/// 能力位 1：状态位 2 置时取高亮色。
pub const CAP_HIGHLIGHT_COLOR: u32 = 1;
/// 与能力位 1 配对的状态位。
pub const FLAG_HIGHLIGHT_COLOR: u32 = 2;
/// 状态位 1（enabled）。
pub const FLAG_ENABLED: u32 = 1;

/// 字节 `i`（0＝最低位字节）。
const fn byte(x: u32, i: u32) -> u32 {
    (x >> (8 * i)) & 0xff
}

/// 灰度体 `FUN_6f0a9700`：`((字节1×0x97)>>8)+((字节2×0x4d)>>8)+
/// ((字节0×0x1c)>>8)` 取低 8 位写入字节 1／2／0，字节 3 原样。
pub const fn grayscale(x: u32) -> u32 {
    let mut luma = 0u32;
    let mut k = 0;
    while k < 3 {
        luma += (byte(x, GRAY_BYTE_ORDER[k]) * GRAY_COEFS[k]) >> 8;
        k += 1;
    }
    let luma = luma & 0xff;
    byte(x, 3) << 24 | luma << 16 | luma << 8 | luma
}

/// 色选择（`[ebp-4]`）：`normal`／`highlight`／`disabled`＝三色槽 `[+0x1f4]`／
/// `[+0x1f8]`／`[+0x1fc]` 的值。
pub const fn state_color(
    state: u32,
    caps: u32,
    def_flags: u32,
    normal: u32,
    highlight: u32,
    disabled: u32,
) -> u32 {
    if state & FLAG_ENABLED == 0 {
        if def_flags & DEF_FLAG_DISABLED_COLOR != 0 {
            disabled
        } else {
            grayscale(normal)
        }
    } else if (def_flags & DEF_FLAG_HIGHLIGHT_STATE != 0 && state & FLAG_HIGHLIGHT_STATE != 0)
        || (caps & CAP_HIGHLIGHT_COLOR != 0 && state & FLAG_HIGHLIGHT_COLOR != 0)
    {
        highlight
    } else {
        normal
    }
}
