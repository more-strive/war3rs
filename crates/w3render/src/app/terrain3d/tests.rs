//! 单元测试（随模块走房例：`foo.rs` + `foo/tests.rs`）。

use super::mat::quant_alpha;
use super::units::bar_center;
use super::Tint3d;

/// 血条像素坐标：视口中心翻转 + 头顶偏移
#[test]
fn bar_center_maps_pixels_with_y_flip() {
    let p = bar_center([400.0, 300.0], 64.0, [800.0, 600.0]);
    // x：屏幕 400 → 恒等相机 world 0；y：600/2 − 300 − (32+8) = −40
    assert!((p[0] - 0.0).abs() < 1e-4, "{p:?}");
    assert!((p[1] - (-40.0)).abs() < 1e-4, "{p:?}");
    // 左上角实体 → 左上方向
    let q = bar_center([100.0, 100.0], 32.0, [800.0, 600.0]);
    assert!(q[0] < 0.0 && q[1] > 0.0, "{q:?}");
}

/// 贴花 alpha 量化：1/16 步、界内钳制、确定性
#[test]
fn quant_alpha_steps() {
    assert_eq!(quant_alpha(0.0), 0);
    assert_eq!(quant_alpha(1.0), 16);
    assert_eq!(quant_alpha(0.75), 12);
    assert_eq!(quant_alpha(1.5), 16, "上界钳 1");
    assert_eq!(quant_alpha(-0.2), 0, "下界钳 0");
    assert_eq!(quant_alpha(0.30), 5, "0.30 → 4.8 → 5（四舍五入）");
}

/// Tint3d 三档与 2D 档常量一致（ghost 0.55 / 幻象 0.60）
#[test]
fn tint_matches_2d_constants() {
    assert_eq!(Tint3d::Plain.alpha(), 1.0);
    assert_eq!(Tint3d::Ghost.alpha(), 0.55);
    assert_eq!(Tint3d::Illusion.alpha(), 0.60);
}
