//! 常量色核 `FUN_6f7261d0` 与四通道 magic 除法 `FUN_6f63e110`（E-0300 增补（SPLAT-EV）
//! G 节消费·SPLAT-W 窗；执行台 V6b 位级对拍；零新 REA job）。
//!
//! # 证据契约
//!
//! - `FUN_6f7261d0(ecx=宿主, {&out, 槽})` ret 8：非影支 `out ＝ [槽+0x48]` 原色直返
//!   （V6b：直返 `0xff0000ff`）；imageType==0（影）支 `out ＝ FUN_6f63e110(edx, [宿主+0x2fc] 雾色)`
//!   （V6b：`0xFF0000FF × 雾 0xFF808080 → 0xff000080`）。
//! - **edx 字节事实**（只登记不解释）：影支的 edx 是调用方链携带的未定义寄存器——
//!   `FUN_6f737400` 在 call `FUN_6f737310` 前零 edx 写（0x6f737400..0x6f737458 扫描钉，
//!   static S3）；本核以显式入参 `chain_edx` 承载该未定义输入，不赋语义。
//! - `FUN_6f63e110(ecx=out, edx=&a, 栈=&b)`＝四通道 magic 除法（0x80808081 imul+add+sar 7
//!   习语）：每字节 `floor(a×b/255)`——`imul 0x80808081` 取高 32 位后 `sar 7` 即
//!   `q×ceil(2^39/255) >> 39`。微测定谳（探针 `probe_splat_ev_emu.py` mul_oracle 注记，
//!   FUN_6f63e110 真字节为 oracle）：`(128,128)→64`、`(255,128)→128`、`(64,32)→8`、
//!   `(48,32)→6`＝exact 多重精确、非 exact floor 形。
//!
//! 消费注记（SPLAT-W）：stride 0 色支的常量色值即本核出参；`DeviceCall::EmitVertexStream`
//! 只记步长不记色值（既有设备边界形），值面由本核承载。

/// magic 乘数（`q × 0x80808081 >> 39 ＝ floor(q/255)`，q＝字节乘积 0..=65025）。
pub const MAGIC_MUL: u64 = 0x8080_8081;
/// `FUN_6f7261d0`。
pub const FN_CONSTANT_COLOR: u32 = 0x6f72_61d0;
/// `FUN_6f63e110`（四通道乘 oracle 体）。
pub const FN_MAGIC_MUL: u32 = 0x6f63_e110;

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

/// `FUN_6f7261d0` 常量色核：`image_type==0`（影）→ `magic_div_argb(chain_edx, fog)`
/// （edx＝调用方链携带，字节事实入参化）；否则 `[槽+0x48]` 原色直返。
#[inline]
pub fn constant_color(slot_color: u32, image_type: u32, fog: u32, chain_edx: u32) -> u32 {
    if image_type == 0 {
        magic_div_argb(chain_edx, fog)
    } else {
        slot_color
    }
}
