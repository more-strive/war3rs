//! 常量色核 `FUN_6f7261d0` 与四通道 magic 除法 `FUN_6f63e110`（E-0300 增补（SPLAT-EV）G 节消费·
//! SPLAT-W 窗；**E-0300 增补十五 SPLAT-EV2 §C4c／§D.1 重大勘误采纳·SPLAT-W5 窗 2026-12-08**；
//! 执行台 E9＋V6b 位级对拍；零新 REA job）。
//!
//! # 证据契约（增补十五 §D.1 重大勘误定谳，旧证原文不动）
//!
//! - `FUN_6f7261d0(ecx=宿主, {&out, 槽})` ret 8：
//!   - 非影支（`image_type != 0`）：`out = [槽+0x48]` 原色直返；
//!   - 影支（`image_type == 0`）：**`0x6f7261da` 为 `lea edx, [esi + 0x48]`**（在本体内直接装入
//!     `&slot->color`，不存在旧注所谓「未定义调用方链载 `edx`」——E9 传未映射毒
//!     `edx=0xDEADBEEF` 零崩且精确返回 `slot.color × ShadowImageColor`），而
//!     `[CTerrain + 0x2fc]` 唯一写方 `FUN_6f70be00@0x6f70c8d1` 读 `UI\MiscData.txt`
//!     **`[FogOfWar] ShadowImageColor`**（基准语料 `170,0,0,0 = 0xaa000000`，非「雾色」）。
//!     ⇒ 影常量色恒为 `FUN_6f63e110(slot.color, ShadowImageColor)`（E9：`0xFF804020 × 0xAA000000
//!     → 0xaa000000`、`0xFF804020 × 0xAA804020 → 0xaa401004`；V6b 兼容验证
//!     `0xFF0000FF × 0xFF808080 → 0xff000080`）。
//! - `FUN_6f63e110(ecx=out, edx=&a, 栈=&b)`＝四通道 magic 除法（0x80808081 imul+add+sar 7
//!   习语）：每字节 `floor(a×b/255)`——`imul 0x80808081` 取高 32 位后 `sar 7` 即
//!   `q×ceil(2^39/255) >> 39`。微测定谳（`probe_splat_ev_emu.py` mul_oracle）：
//!   `(128,128)→64`、`(255,128)→128`、`(64,32)→8`、`(48,32)→6`。
//!
//! 消费注记（SPLAT-W5）：已退役虚假 `chain_edx` 参数与 `fog_color` 误名，正名为
//! `shadow_image_color`。

/// magic 乘数（`q × 0x80808081 >> 39 ＝ floor(q/255)`，q＝字节乘积 0..=65025）。
pub const MAGIC_MUL: u64 = 0x8080_8081;
/// `FUN_6f7261d0`。
pub const FN_CONSTANT_COLOR: u32 = 0x6f72_61d0;
/// `FUN_6f7261d0` 内装入 `&slot->color` 的 `lea edx, [esi + 0x48]` 站点（static C4c／D.1）。
pub const FN_CONSTANT_COLOR_LEA_EDX_VA: u32 = 0x6f72_61da;
/// `FUN_6f63e110`（四通道乘 oracle 体）。
pub const FN_MAGIC_MUL: u32 = 0x6f63_e110;
/// `[CTerrain + 0x2fc]` 字段偏移（`[FogOfWar] ShadowImageColor`，唯一写方 `FUN_6f70be00@0x6f70c8d1`）。
pub const HOST_SHADOW_IMAGE_COLOR_OFFSET: u32 = 0x2fc;
/// 基准语料 `UI\MiscData.txt` `[FogOfWar] ShadowImageColor = 170,0,0,0`（`0xAARRGGBB`）。
pub const SHADOW_IMAGE_COLOR_LOCAL: u32 = 0xaa00_0000;

/// 单通道 magic 除法：`floor(a×b/255)`。
#[inline]
pub fn magic_div_byte(a: u8, b: u8) -> u8 {
    ((a as u64 * b as u64).wrapping_mul(MAGIC_MUL) >> 39) as u8
}

/// 四通道（A·R·G·B 逐字节独立）magic 除法。
#[inline]
pub fn magic_div_argb(a: u32, b: u32) -> u32 {
    let byte = |v: u32, i: u8| ((v >> (8 * i)) & 0xff) as u8;
    let mut out = 0u32;
    for i in 0..4u8 {
        out |= (magic_div_byte(byte(a, i), byte(b, i)) as u32) << (8 * i);
    }
    out
}

/// `FUN_6f7261d0` 常量色核（采纳 D.1 勘误）：`image_type==0`（影）→
/// `magic_div_argb(slot_color, shadow_image_color)`（`lea edx,[esi+0x48]` × `[CTerrain+0x2fc]`）；
/// 否则 `[槽+0x48]` 原色直返。
#[inline]
pub fn constant_color(slot_color: u32, image_type: u32, shadow_image_color: u32) -> u32 {
    if image_type == 0 {
        magic_div_argb(slot_color, shadow_image_color)
    } else {
        slot_color
    }
}
