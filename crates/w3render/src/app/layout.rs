//! FDF 画布换算：原版 800×600 坐标系 → Bevy 视口单位。
//!
//! 原版 UI 的 FDF 尺寸与偏移都是**画布比例**而非像素：宽 0.8、高 0.6 即
//! 满屏（800×600 基准）。此前 `app/console/native.rs`、`app/header.rs`、
//! `app/hud/resources.rs`、`app/hud/inventory_layout.rs` 四个模块各自手写
//! `x / 0.8 * 100.0`（`docs/UI_PARITY_PLAN.md` 阶段 3 记档的「各模块自算
//! Vw/Vh」），根框策略一变就得改四处——本模块是唯一换算入口。
//!
//! 边界：宽屏仍是客户端「等比铺满视口」的映射策略。原版引擎的宽屏换算
//! 公式尚未由 REA 定案（见 `docs/adr/0015-ui-layout-evidence.md`），因此
//! 这里不宣称像素一致。

use bevy::prelude::*;
use w3formats::fdf::layout::Anchor;

/// 原版画布：FDF 的 0.8 / 0.6 即满宽满高（与宿主解析层同源，不另立常量）。
pub(crate) const CANVAS: [f32; 2] = w3formats::fdf::layout::CANVAS;

/// 画布 x 轴单位 → 视口宽度百分比（宽、左右内缩、横向步距同用）。
/// 字体等需要裸数值的槽位用 [`x_pct`]。
pub(crate) fn x(units: f32) -> Val {
    Val::Vw(x_pct(units))
}

/// 画布 y 轴单位 → 视口高度百分比（高、上下内缩、纵向步距同用）。
pub(crate) fn y(units: f32) -> Val {
    Val::Vh(y_pct(units))
}

/// x 轴的裸百分比（`FontSize::Vw` 一类只吃 f32 的槽位）。
pub(crate) fn x_pct(units: f32) -> f32 {
    units / CANVAS[0] * 100.0
}

/// y 轴的裸百分比（`FontSize::Vh` 一类只吃 f32 的槽位）。
pub(crate) fn y_pct(units: f32) -> f32 {
    units / CANVAS[1] * 100.0
}

/// Reference 800x600 pixels to FDF canvas units, then to viewport width.
pub(crate) fn px_x(px: f32) -> Val {
    x(px / 800.0 * CANVAS[0])
}

/// Reference 800x600 pixels to FDF canvas units, then to viewport height.
pub(crate) fn px_y(px: f32) -> Val {
    y(px / 600.0 * CANVAS[1])
}

/// FDF 角锚点 + 偏移 → 绝对定位边（锚点求解的唯一入口）。
///
/// 偏移沿用 FDF 语义：`+x` 向右为正、`+y` 向上为正。所以右上、右下锚点
/// 的 `right` 内缩是 `-dx`，右上、左上锚点的 `top` 是 `-dy`。
///
/// 只收有 FDF 锚点声明的控件（ConsoleUI 九块底图）。根框位置尚无引擎
/// 证据的控件（header、资源栏）只借 [`x`]/[`y`] 换算，不在这里假装
/// 锚点已定案。
pub(crate) fn place(node: &mut Node, anchor: Anchor, offset: [f32; 2]) {
    let [dx, dy] = offset;
    match anchor {
        Anchor::TopLeft | Anchor::BottomLeft => node.left = x(dx),
        Anchor::TopRight | Anchor::BottomRight => node.right = x(-dx),
    }
    match anchor {
        Anchor::TopLeft | Anchor::TopRight => node.top = y(-dy),
        Anchor::BottomLeft | Anchor::BottomRight => node.bottom = y(dy),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pct(v: Val) -> f32 {
        match v {
            Val::Vw(p) | Val::Vh(p) | Val::Percent(p) => p,
            other => panic!("expected percentage unit, got {other:?}"),
        }
    }

    /// 画布边界：0.8 宽 / 0.6 高恰为满屏
    #[test]
    fn canvas_edges_are_full_viewport() {
        assert!((pct(x(0.8)) - 100.0).abs() < 0.0001);
        assert!((pct(y(0.6)) - 100.0).abs() < 0.0001);
        assert!((x_pct(0.4) - 50.0).abs() < 0.0001);
        assert!((y_pct(0.3) - 50.0).abs() < 0.0001);
    }

    /// 四角锚点：FDF 的 +y 向上 → top 取负、bottom 取正；右锚点 right 取 -dx
    #[test]
    fn corner_anchors_resolve_fdf_signs() {
        let mut node = Node::default();
        place(&mut node, Anchor::BottomRight, [-0.032, 0.01]);
        assert!((pct(node.right) - 4.0).abs() < 0.0001, "0.032/0.8 = 4%");
        assert!((pct(node.bottom) - (0.01 / 0.6 * 100.0)).abs() < 0.0001);
        assert!(node.left == Val::Auto && node.top == Val::Auto);

        let mut node = Node::default();
        place(&mut node, Anchor::TopLeft, [0.002, 0.005]);
        assert!((pct(node.left) - 0.25).abs() < 0.0001, "0.002/0.8 = 0.25%");
        assert!((pct(node.top) - -(0.005 / 0.6 * 100.0)).abs() < 0.0001);
        assert!(node.right == Val::Auto && node.bottom == Val::Auto);

        let mut node = Node::default();
        place(&mut node, Anchor::TopRight, [-0.032, 0.0]);
        assert!((pct(node.right) - 4.0).abs() < 0.0001);
        assert!((pct(node.top) - 0.0).abs() < 0.0001);

        let mut node = Node::default();
        place(&mut node, Anchor::BottomLeft, [0.0, 0.01]);
        assert!((pct(node.left) - 0.0).abs() < 0.0001);
        assert!((pct(node.bottom) - (0.01 / 0.6 * 100.0)).abs() < 0.0001);
    }
}
