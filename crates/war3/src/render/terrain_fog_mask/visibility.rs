//! E-0300 投影窗口的视野目标、渐变及样点插值。

use crate::math::cvtt::cvttss2si_i32;
use crate::render::terrain_fog_lut::{FogDepth, FOG_SCALE_16BPP, FOG_SCALE_32BPP};
use crate::world_runtime::camera_fog::fog_map::{
    FogOfWarGrid, FOG_STATE_FOGGED, FOG_STATE_MASKED, FOG_STATE_VISIBLE,
};

use super::{MapShadowPixels, MASK_SIZE, SHADOW_PIXELS_PER_CELL};

impl MapShadowPixels {
    /// `6f7400f0` 的 `ctx+0x9b4` 写入段。`rect` 为 16 样点对齐的半开矩形，
    /// `target` 为全图行主序强度。`fog` 同时提供格和该视野对象的玩家掩码。
    pub fn write_visibility_targets(
        &self,
        rect: [usize; 4],
        target: &mut [u8],
        fog: Option<(&FogOfWarGrid, u16)>,
        terrain_fow_enabled: bool,
    ) -> Option<()> {
        let (stride, [x0, y0, x1, y1]) = self.visibility_cell_window(rect, target.len())?;
        let Some((fog, player_mask)) = fog.filter(|_| terrain_fow_enabled) else {
            for y in y0..y1 {
                target[y * stride + x0..y * stride + x1].fill(0);
            }
            return Some(());
        };
        let fog_len = fog.height.checked_mul(fog.stride)?;
        if fog.width == 0
            || fog.height == 0
            || fog.stride < fog.width
            || fog.visible_plane.len() < fog_len
            || fog.masked_plane.len() < fog_len
        {
            return None;
        }
        for y in y0..y1 {
            let fog_row = y.min(fog.height - 1) * fog.stride;
            for (x, dst) in (x0..x1).zip(&mut target[y * stride + x0..y * stride + x1]) {
                let i = fog_row + x.min(fog.width - 1);
                *dst = match fog.eval_state_words(
                    fog.visible_plane[i],
                    fog.masked_plane[i],
                    player_mask,
                ) {
                    FOG_STATE_MASKED => 255,
                    FOG_STATE_FOGGED => 128,
                    FOG_STATE_VISIBLE => 0,
                    _ => unreachable!("fog state matrix"),
                };
            }
        }
        Some(())
    }

    /// `6f73fc30` 的 `ctx+0x9c4` 更新段。两个缓冲均为全图行主序强度。
    /// 调用方供给该窗距上次更新的秒数，并负责块旗与时间戳。
    pub fn advance_visibility_window(
        &self,
        rect: [usize; 4],
        current: &mut [u8],
        target: &[u8],
        elapsed_secs: f32,
        depth: FogDepth,
    ) -> Option<()> {
        let (stride, [x0, y0, x1, y1]) = self.visibility_cell_window(rect, current.len())?;
        if target.len() != current.len() || elapsed_secs < 0.0 {
            return None;
        }
        let scale = match depth {
            FogDepth::Rgba8 => FOG_SCALE_32BPP,
            FogDepth::Argb4 => FOG_SCALE_16BPP,
        };
        let step = cvttss2si_i32(elapsed_secs * (255.0 / scale));
        if step < 0 {
            return None;
        }
        let step = step.clamp(1, 255) as i16;
        for y in y0..y1 {
            let row = y * stride + x0..y * stride + x1;
            for (current, &target) in current[row.clone()].iter_mut().zip(&target[row]) {
                let delta = i16::from(target) - i16::from(*current);
                *current = (i16::from(*current) + delta.clamp(-step, step)) as u8;
            }
        }
        Some(())
    }

    fn visibility_cell_window(
        &self,
        rect: [usize; 4],
        cells: usize,
    ) -> Option<(usize, [usize; 4])> {
        self.window_size(rect)?;
        let stride = self.width / SHADOW_PIXELS_PER_CELL;
        let rows = self.height / SHADOW_PIXELS_PER_CELL;
        if cells != stride * rows || rect.iter().any(|p| p % MASK_SIZE as usize != 0) {
            return None;
        }
        Some((stride, rect.map(|p| p / SHADOW_PIXELS_PER_CELL)))
    }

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
    fn visibility_targets_use_player_mask_and_clamp_both_axes() {
        let shadow = MapShadowPixels::from_shd(13, 5, None, |_| 0);
        let mut fog = FogOfWarGrid::new(5, 3, 0., 0., 1., 1.);
        assert_eq!(fog.stride, 8);
        fog.visible_plane[4] = 2;
        fog.masked_plane[8 + 4] &= !1;
        fog.visible_plane[2 * 8 + 5] = 3;
        let rect = [16, 0, 48, 16];
        let mut targets = [42; 12 * 4];
        shadow
            .write_visibility_targets(rect, &mut targets, Some((&fog, 3)), true)
            .unwrap();
        for (row, value) in targets.chunks_exact(12).zip([0, 128, 255, 255]) {
            assert_eq!(&row[..4], &[42; 4]);
            assert_eq!(&row[4..], &[value; 8]);
        }
        for (input, enabled, value) in [
            (Some((&fog, 4)), true, 255),
            (Some((&fog, 0x1000)), true, 0),
            (Some((&fog, 4)), false, 0),
            (None, true, 0),
        ] {
            shadow
                .write_visibility_targets(rect, &mut targets, input, enabled)
                .unwrap();
            for row in targets.chunks_exact(12) {
                assert_eq!(&row[..4], &[42; 4]);
                assert_eq!(&row[4..], &[value; 8]);
            }
        }
        fog.visible_plane.clear();
        assert!(shadow
            .write_visibility_targets(rect, &mut targets, Some((&fog, 3)), true)
            .is_none());
        assert!(shadow
            .write_visibility_targets([4, 0, 48, 16], &mut targets, None, true)
            .is_none());
    }

    #[test]
    fn visibility_fades_towards_target_with_depth_specific_step() {
        let shadow = MapShadowPixels::from_shd(9, 5, None, |_| 0);
        let rect = [16, 0, 32, 16];
        let mut initial = [42; 32];
        let mut targets = [17; 32];
        initial[4..8].copy_from_slice(&[0, 200, 127, 250]);
        targets[4..8].copy_from_slice(&[255, 20, 128, 250]);
        for (elapsed, depth, first_row, other_rows) in [
            (0.0, FogDepth::Rgba8, [1, 199, 128, 250], 41),
            (0.25, FogDepth::Rgba8, [51, 149, 128, 250], 17),
            (0.0625, FogDepth::Argb4, [106, 94, 128, 250], 17),
            (2.0, FogDepth::Rgba8, [255, 20, 128, 250], 17),
        ] {
            let mut current = initial;
            shadow
                .advance_visibility_window(rect, &mut current, &targets, elapsed, depth)
                .unwrap();
            for (index, row) in current.chunks_exact(8).enumerate() {
                assert_eq!(&row[..4], &[42; 4]);
                let expected = if index == 0 {
                    first_row
                } else {
                    [other_rows; 4]
                };
                assert_eq!(&row[4..], &expected);
            }
        }
        for elapsed in [-0.001, f32::NAN, f32::INFINITY, f32::MAX] {
            let mut current = initial;
            assert!(shadow
                .advance_visibility_window(rect, &mut current, &targets, elapsed, FogDepth::Rgba8)
                .is_none());
            assert_eq!(current, initial);
        }
        assert!(shadow
            .advance_visibility_window(rect, &mut initial, &targets[..31], 0.0, FogDepth::Rgba8)
            .is_none());
    }

    #[test]
    fn visibility_target_and_fade_feed_projection_upload() {
        use crate::render::terrain_fog_lut::{FogLutSet, FogOfWarColors, TABLE0_START_COLOR};
        use crate::render::terrain_shadow_projection::fill_visibility_mask_window;

        let shadow = MapShadowPixels::from_shd(5, 5, None, |_| 0);
        let fog = FogOfWarGrid::new(4, 4, 0., 0., 1., 1.);
        let mut target = [0; 16];
        let mut current = target;
        let rect = [0, 0, 16, 16];
        shadow
            .write_visibility_targets(rect, &mut target, Some((&fog, 1)), true)
            .unwrap();
        shadow
            .advance_visibility_window(rect, &mut current, &target, 1.25, FogDepth::Rgba8)
            .unwrap();
        let luts = FogLutSet::build(&FogOfWarColors::MISCDATA_LOCAL, TABLE0_START_COLOR);
        let masks = fill_visibility_mask_window(&shadow, &current, rect, &luts, false, 0).unwrap();
        assert_eq!(masks[0].block, 0);
        assert!(masks[0]
            .pixels
            .chunks_exact(4)
            .all(|rgba| rgba == [0, 0, 0, 255]));
    }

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
