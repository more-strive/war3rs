//! 按上限缩放支（E-0250 增补五事实 AE.1；落码契约 C15 消费，2026-11-30 B4
//! 写码窗，纯消费零新取证）。
//!
//! asm 权威＝`evidence/summaries/e0250g-agile-asm.txt`（九节 9.1 两体全文、
//! 十二节 12.1 软开方族三体全文与 12.2 锚、12.3 向量）：
//!
//! - **`FUN_6f10c3c0(&v, &cap)`**（46 条；`ecx=&v.x`，`[ebp+8]=&cap`）：
//!   `|v|²=软加(软乘(vy,vy), 软乘(vx,vx))`→`FUN_6f054380`→
//!   `k=软乘(cap, ·)`→`v={软乘(vx,k), 软乘(vy,k)}`。ce30 的
//!   `speed>[prov+0x88]` 支调用（`FUN_6f10ce30` 0x6f10cf0a..0x6f10cf0d）。
//! - **`FUN_6f054380`**（15 条）＝`*dst=rcp(软开方(*src))`；软开方
//!   `FUN_6f054290`、整数开方 `FUN_6f054340`、软倒数 `FUN_6f053ff0` 在
//!   [`super::softfloat`] 已按库内转储转录（`soft_sqrt`／`isqrt32`／
//!   `soft_rcp`），本模块复用、不另写第二份。
//! - 引擎自身近似：软开方对 IEEE 最大相对误差 2.04e-05（规格数采样 20 万点）
//!   ——不是模型误差；`|v|==cap` 一类等值断言在本算术族不可靠。
//!
//! 适用范围：施加核与 ce30 属**弹道／驱动体的运动步进**（事实 AD）。

use super::softfloat::{soft_add, soft_mul, soft_rcp, soft_sqrt};

// ===== VA 锚（事实AE.1） =====

/// 按上限缩放体（`v = v·(cap·rcp(|v|))`）。
pub const FN_SCALE_TO_CAP: u32 = 0x6f10_c3c0;
/// 模长倒数体（`*dst = rcp(sqrt(*src))`）。
pub const FN_RCP_SQRT: u32 = 0x6f05_4380;
/// 软开方体。
pub const FN_SOFT_SQRT: u32 = 0x6f05_4290;
/// 整数开方体（16 轮逐位恢复）。
pub const FN_ISQRT: u32 = 0x6f05_4340;
/// 软倒数体（查表 0x6f952fc0）。
pub const FN_SOFT_RCP: u32 = 0x6f05_3ff0;
/// 软开方奇次幂校正项（`0x3504f3/2^23≈√2−1`）。
pub const SQRT_ODD_CORRECTION: u32 = 0x3504_f3;

/// `FUN_6f054380`：`rcp(sqrt(x))`。
pub fn rcp_sqrt(x: f32) -> f32 {
    soft_rcp(soft_sqrt(x))
}

/// `FUN_6f10c3c0` 一步的产物（位型审计面）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScaleOutcome {
    /// `|v|²`（软加两软乘平方）。
    pub mag_sq: f32,
    /// `k=cap·rcp(软开方(|v|²))`。
    pub k: f32,
    /// `v'={vx·k, vy·k}`。
    pub scaled: [f32; 2],
}

/// `FUN_6f10c3c0`：`v = v·k`，`k=cap·rcp(软开方(vx²+vy²))`（全软乘）。
pub fn scale_to_cap(v: [f32; 2], cap: f32) -> ScaleOutcome {
    let mag_sq = soft_add(soft_mul(v[1], v[1]), soft_mul(v[0], v[0]));
    let k = soft_mul(cap, rcp_sqrt(mag_sq));
    ScaleOutcome {
        mag_sq,
        k,
        scaled: [soft_mul(v[0], k), soft_mul(v[1], k)],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rcp_sqrt_composes_in_library_primitives() {
        for x in [0.0f32, 0.25, 1.0, 2.0, 4.0, 25.0] {
            assert_eq!(rcp_sqrt(x).to_bits(), soft_rcp(soft_sqrt(x)).to_bits());
        }
        assert_eq!(rcp_sqrt(1.0).to_bits(), 0x3f80_0000);
    }
}
