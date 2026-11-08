//! 单元测试（随模块走房例：`foo.rs` + `foo/tests.rs`）。

use super::frame::{alive_instances, dead_sig};
use super::mat::quant_alpha;
use super::units::bar_center;
use super::Tint3d;
use w3proto::{ClientView, DestructibleEntry};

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

/// 活体过滤（G3 渲染腿）：None=装饰恒画；Some 查册——缺席视作活、
/// alive=false 摘
#[test]
fn alive_instances_filters_by_view_destructibles() {
    let mut view = ClientView::new();
    let entry = |id: u32, alive: bool| DestructibleEntry {
        id,
        kind: i32::from_be_bytes(*b"ATtr"),
        variation: 0,
        x: 0,
        y: 0,
        z: 0,
        hp: 50,
        alive,
    };
    view.destructibles.insert(3, entry(3, true));
    view.destructibles.insert(7, entry(7, false));
    let inst = |d: Option<u32>| super::frame::tests_inst(d);
    let got: Vec<Option<u32>> = alive_instances(
        &[inst(Some(1)), inst(Some(3)), inst(Some(7)), inst(None)],
        &view,
    )
    .iter()
    .map(|i| i.destructible)
    .collect();
    assert_eq!(
        got,
        vec![Some(1), Some(3), None],
        "死树(7)摘、缺席(1)活、装饰(None)恒画"
    );
}

/// 死亡签名：活集稳定同值；死集变化即翻——重烘触发面的机器可判定形式
#[test]
fn dead_sig_tracks_alive_set_changes() {
    let mut view = ClientView::new();
    let entry = |id: u32| DestructibleEntry {
        id,
        kind: 0,
        variation: 0,
        x: 0,
        y: 0,
        z: 0,
        hp: 50,
        alive: true,
    };
    view.destructibles.insert(1, entry(1));
    view.destructibles.insert(2, entry(2));
    let s0 = dead_sig(&view);
    view.destructibles.get_mut(&2).unwrap().alive = false;
    let s1 = dead_sig(&view);
    assert_ne!(s0, s1, "杀树翻签名");
    // 幂等：同一死集再算同值（重烘触发无抖动）
    assert_eq!(s1, dead_sig(&view));
}
