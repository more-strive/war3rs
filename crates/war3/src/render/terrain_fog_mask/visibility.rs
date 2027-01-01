//! E-0300 `6f740500`: 从当前视野格强度生成活动窗的样点字节。

use super::{MapShadowPixels, MASK_SIZE, SHADOW_PIXELS_PER_CELL};

impl MapShadowPixels {
    /// 插值 `ctx+0x9c4` 当前视野格，再与全局静态影和结构影合成。
    /// `current_cells` 覆盖整张地图，按格的行主序排列。
    /// `rect` 是半开样点矩形，起点须与掩码块对齐。
    pub fn compose_visibility_window(
        &self,
        rect: [usize; 4],
        current_cells: &[u8],
    ) -> Option<Vec<u8>> {
        let [x0, y0, _, _] = rect;
        let mask_size = MASK_SIZE as usize;
        if x0 % mask_size != 0 || y0 % mask_size != 0 {
            return None;
        }
        let active = self.interpolate_visibility(rect, current_cells)?;
        self.compose_window(rect, &active)
    }

    fn interpolate_visibility(&self, rect: [usize; 4], cells: &[u8]) -> Option<Vec<u8>> {
        let (width, height) = self.window_size(rect)?;
        let step = SHADOW_PIXELS_PER_CELL;
        let map_cols = self.width / step;
        let map_rows = self.height / step;
        if cells.len() != map_cols * map_rows {
            return None;
        }

        let [x0, y0, x1, y1] = rect;
        let first_col = x0 / step;
        let first_row = y0 / step;
        let last_col = (x1 - 1) / step + 1;
        let last_row = (y1 - 1) / step + 1;
        let corner_stride = last_col - first_col + 1;
        let mut corners = Vec::with_capacity(corner_stride * (last_row - first_row + 1));
        for y in first_row..=last_row {
            let lower = y.saturating_sub(1) * map_cols;
            let upper = y.min(map_rows - 1) * map_cols;
            for x in first_col..=last_col {
                let left = x.saturating_sub(1);
                let right = x.min(map_cols - 1);
                let sum = u16::from(cells[lower + left])
                    + u16::from(cells[lower + right])
                    + u16::from(cells[upper + left])
                    + u16::from(cells[upper + right]);
                corners.push(sum / 4);
            }
        }

        let mut active = Vec::with_capacity(width * height);
        // 两级定点内插在写回前保留小数。四相位的权重和为 16。
        let weight = |sample: usize| {
            let phase = (sample % step) as u16;
            (step as u16 - phase, phase)
        };
        for y in y0..y1 {
            let row = (y / step - first_row) * corner_stride;
            let (wy0, wy1) = weight(y);
            for x in x0..x1 {
                let index = row + x / step - first_col;
                let (wx0, wx1) = weight(x);
                let left = corners[index] * wy0 + corners[index + corner_stride] * wy1;
                let right = corners[index + 1] * wy0 + corners[index + 1 + corner_stride] * wy1;
                active.push(((left * wx0 + right * wx1) / 16) as u8);
            }
        }
        Some(active)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visibility_matches_original_blocks_at_edge_and_interior() {
        let edge = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../evidence/raw/e0300-light-shadow-static-20261231/active-edge.txt"
        ));
        let interior = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../evidence/raw/e0300-light-shadow-static-20261231/active-interior.txt"
        ));
        for (width, height, rect, evidence) in [
            (8, 4, [16, 0, 32, 16], edge),
            (12, 12, [16, 16, 32, 32], interior),
        ] {
            let grid = MapShadowPixels::from_shd(width + 1, height + 1, None, |_| 0);
            let cells: Vec<u8> = (0..height)
                .flat_map(|y| (0..width).map(move |x| (31 * x + 83 * y + 27 * x * y) as u8))
                .collect();
            let expected: Vec<u8> = evidence
                .lines()
                .skip(5)
                .take(16)
                .flat_map(|line| line.split_ascii_whitespace())
                .map(|byte| u8::from_str_radix(byte, 16).unwrap())
                .collect();
            assert_eq!(expected.len(), 256);
            assert_eq!(
                grid.compose_visibility_window(rect, &cells).unwrap(),
                expected
            );
            assert!(grid.compose_visibility_window(rect, &cells[..2]).is_none());
        }
    }

    #[test]
    fn visibility_then_saturating_shadow_and_block_edge_mix() {
        let mut shd = [0; 32 * 16];
        shd[16] = 255;
        let grid = MapShadowPixels::from_shd(9, 5, Some(&shd), |_| 0);
        let cells = [200; 32];
        let out = grid
            .compose_visibility_window([0, 0, 32, 16], &cells)
            .unwrap();
        assert_eq!(&out[14..18], &[200, 227, 227, 200]);
        assert_eq!(&out[32 + 14..32 + 18], &[200; 4]);
        assert!(grid
            .compose_visibility_window([0, 0, 33, 16], &cells)
            .is_none());
        assert!(grid
            .compose_visibility_window([1, 0, 32, 16], &cells)
            .is_none());
    }
}
