//! Inventory geometry from Game.dll CInventoryBar (0x6f381bf0).
//! Uses the shared [`crate::app::layout`] 0.8 x 0.6 canvas mapping, so the
//! cell size and strides move with the rest of the FDF console.
//! Parent positioning and widescreen parity remain separate evidence work.
use bevy::prelude::*;

use crate::app::layout;

const CELL: f32 = 0.03125;
const STEP_X: f32 = 0.04;
const STEP_Y: f32 = 0.038125;

pub(super) fn grid() -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: layout::y(STEP_Y - CELL),
        flex_shrink: 0.0,
        ..default()
    }
}

pub(super) fn row() -> Node {
    Node {
        column_gap: layout::x(STEP_X - CELL),
        flex_shrink: 0.0,
        ..default()
    }
}

pub(super) fn size_slot(node: &mut Node) {
    node.width = layout::x(CELL);
    node.height = layout::y(CELL);
    node.margin = UiRect::ZERO;
    node.flex_shrink = 0.0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inventory_fits_three_rows_and_preserves_original_spacing() {
        // Original 800x600 coordinate mapping: 31.25 cells, 40/38.125 strides.
        let mut cell = Node::default();
        size_slot(&mut cell);
        let Val::Vw(w) = cell.width else {
            panic!("viewport width")
        };
        let Val::Vh(h) = cell.height else {
            panic!("viewport height")
        };
        let Val::Vw(dx) = row().column_gap else {
            panic!("column gap")
        };
        let Val::Vh(dy) = grid().row_gap else {
            panic!("row gap")
        };
        assert!((w * 8.0 - 31.25).abs() < 0.0001);
        assert!((h * 6.0 + dy * 6.0 - 38.125).abs() < 0.0001);
        assert!((w * 8.0 + dx * 8.0 - 40.0).abs() < 0.0001);
        assert!((3.0 * h * 6.0 + 2.0 * dy * 6.0 - 107.5).abs() < 0.0001);
    }
}
