//! x86 截断换算原语（`cvttss2si` 语义）。
//!
//! 2026-12-07 架构刀 R3：自 `world_runtime/fx_env/mod.rs` 迁入本层，**实现逐字
//! 不变**。原位置保留 `pub use` 兼容，`fx_env` 内部 `super::cvttss2si_i32`
//! 用法零改动。
//!
//! 迁移原因＝`render/terrain_cliff_fallback`（`index_body`/`vertex_fill`/`walk`
//! 三处）消费它，使渲染层反向依赖世界层 `fx_env` 内部模块。该函数是纯算术，
//! 与 FX 环境语义无关。

/// x86 `cvttss2si` 语义（向零截断；NaN/Inf/越界 → `i32::MIN = 0x80000000`）。
#[inline]
pub fn cvttss2si_i32(v: f32) -> i32 {
    if !v.is_finite() {
        return i32::MIN;
    }
    let d = f64::from(v).trunc();
    if d < f64::from(i32::MIN) || d >= 2_147_483_648.0 {
        i32::MIN
    } else {
        d as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 位形锚：正常值截断、±0、NaN/±Inf/越界→`i32::MIN`（x86 无异常掩码形）。
    #[test]
    fn cvttss2si_semantics() {
        assert_eq!(cvttss2si_i32(1.0), 1);
        assert_eq!(cvttss2si_i32(-1.9), -1, "向零截断");
        assert_eq!(cvttss2si_i32(1.9), 1);
        assert_eq!(cvttss2si_i32(0.0), 0);
        assert_eq!(cvttss2si_i32(-0.0), 0);
        assert_eq!(cvttss2si_i32(f32::NAN), i32::MIN);
        assert_eq!(cvttss2si_i32(f32::INFINITY), i32::MIN);
        assert_eq!(cvttss2si_i32(f32::NEG_INFINITY), i32::MIN);
        // 2^31 已越上界（f32 精确表示）→ i32::MIN。
        assert_eq!(cvttss2si_i32(2_147_483_648.0), i32::MIN);
        // -2^31 恰在下界内（不是越界支），正常转换所得与越界形同值。
        assert_eq!(cvttss2si_i32(-2_147_483_648.0), i32::MIN);
    }
}
