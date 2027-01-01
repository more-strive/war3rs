//! E-0300 活动窗合成、逐块查色及上传前的像素格式转换。

use super::ShadowMaskBlock;
use crate::render::terrain_fog_lut::{FogDepth, FogLutSet};
use crate::render::terrain_fog_mask::{
    fill_mask, row_convert_argb4, row_convert_rgba8, MapShadowPixels, MASK_SIZE,
    SHADOW_PIXELS_PER_CELL,
};

const EDGE: usize = MASK_SIZE as usize;

/// 将对齐到整块的半开样点窗转换为 RGBA8 纹理。
/// `current_cells` 为全图行主序当前强度。每块像素依据整窗合成结果，保留跨块羽化。
/// 完整块以外的地图尾部暂不支持。无效矩形或格输入返回 `None`。
pub fn fill_visibility_mask_window(
    shadow: &MapShadowPixels,
    current_cells: &[u8],
    window: [usize; 4],
    luts: &FogLutSet,
    boundary: bool,
    depth_setting: u32,
) -> Option<Vec<ShadowMaskBlock>> {
    let (width, height) = shadow.dimensions();
    if [width, height]
        .into_iter()
        .chain(window)
        .any(|v| v % EDGE != 0)
    {
        return None;
    }
    let combined = shadow.compose_visibility_window(window, current_cells)?;
    let [x0, y0, x1, y1] = window;
    let window = (
        i32::try_from(x0).ok()?,
        i32::try_from(y0).ok()?,
        i32::try_from(x1).ok()?,
        i32::try_from(y1).ok()?,
    );
    let fill = MaskFill {
        depth: FogDepth::from_setting(depth_setting),
        rgba: luts.inline_rgba(),
        argb4: luts.inline_argb4(),
        grid: shadow.bytes(),
        dirty_window: &combined,
        width_cells: u32::try_from(width / SHADOW_PIXELS_PER_CELL).ok()?,
        window,
        boundary,
    };
    let block_rows = height / EDGE;
    let mut masks = Vec::with_capacity(((x1 - x0) / EDGE) * ((y1 - y0) / EDGE));
    for col in x0 / EDGE..x1 / EDGE {
        for row in y0 / EDGE..y1 / EDGE {
            masks.push(ShadowMaskBlock {
                block: u32::try_from(col * block_rows + row).ok()?,
                pixels: fill.block((col as u32, row as u32))?,
            });
        }
    }
    Some(masks)
}

/// 用显式 A/B 网格生成单块 RGBA8 上传像素。
#[allow(clippy::too_many_arguments)]
pub fn fill_mask_block(
    luts: &FogLutSet,
    grid: &[u8],
    dirty_window: &[u8],
    width_cells: u32,
    window: (i32, i32, i32, i32),
    block: (u32, u32),
    boundary: bool,
    depth_setting: u32,
) -> Option<Vec<u8>> {
    MaskFill {
        depth: FogDepth::from_setting(depth_setting),
        rgba: luts.inline_rgba(),
        argb4: luts.inline_argb4(),
        grid,
        dirty_window,
        width_cells,
        window,
        boundary,
    }
    .block(block)
}

struct MaskFill<'a> {
    depth: FogDepth,
    rgba: Vec<u32>,
    argb4: Vec<u16>,
    grid: &'a [u8],
    dirty_window: &'a [u8],
    width_cells: u32,
    window: (i32, i32, i32, i32),
    boundary: bool,
}

impl MaskFill<'_> {
    fn block(&self, block: (u32, u32)) -> Option<Vec<u8>> {
        let pixels = fill_mask(
            self.depth,
            &self.rgba,
            &self.argb4,
            self.grid,
            self.dirty_window,
            self.width_cells,
            self.window,
            block,
            self.boundary,
            false,
        )
        .ok()?
        .pixels?;
        Some(match self.depth {
            FogDepth::Rgba8 => row_convert_rgba8(&pixels, EDGE, EDGE, EDGE),
            FogDepth::Argb4 => row_convert_argb4(&pixels, EDGE, EDGE),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::terrain_fog_lut::{FogOfWarColors, TABLE0_START_COLOR};
    use crate::render::terrain_shadow_projection::MASK_RGBA8_BYTES;

    #[test]
    fn activity_window_feathers_across_blocks_before_rgba_upload() {
        let mut shd = [0; 48 * 32];
        shd[32] = 255;
        let shadow =
            MapShadowPixels::from_shd(
                13,
                9,
                Some(&shd),
                |i| {
                    if i == 2 * 13 + 5 {
                        0x40
                    } else {
                        0
                    }
                },
            );
        let colors = FogOfWarColors {
            fogged_boundary_terrain: 0x88_55_44_11,
            ..FogOfWarColors::MISCDATA_LOCAL
        };
        let luts = FogLutSet::build(&colors, TABLE0_START_COLOR);
        let cells = [128; 12 * 8];
        let window = [16, 0, 48, 32];
        let masks = fill_visibility_mask_window(&shadow, &cells, window, &luts, true, 0).unwrap();
        assert_eq!(
            masks.iter().map(|mask| mask.block).collect::<Vec<_>>(),
            [2, 3, 4, 5]
        );
        assert!(masks
            .iter()
            .all(|mask| mask.pixels.len() == MASK_RGBA8_BYTES));
        assert_eq!(&masks[0].pixels[..4], &[16, 16, 32, 170]);
        assert_eq!(&masks[0].pixels[15 * 4..16 * 4], &[9, 9, 19, 202]);
        assert_eq!(&masks[2].pixels[..4], &[9, 9, 19, 202]);
        let boundary = (8 * 16 + 4) * 4;
        assert_eq!(&masks[0].pixels[boundary..boundary + 4], &[74, 59, 14, 150]);

        let masks = fill_visibility_mask_window(&shadow, &cells, window, &luts, true, 1).unwrap();
        assert_eq!(&masks[0].pixels[boundary..boundary + 4], &[80, 64, 16, 144]);
        let masks = fill_visibility_mask_window(&shadow, &cells, window, &luts, false, 0).unwrap();
        assert_eq!(&masks[0].pixels[boundary..boundary + 4], &[13, 13, 27, 180]);

        for invalid in [[16, 0, 47, 32], [16, 0, 64, 32], [32, 0, 16, 32]] {
            assert!(
                fill_visibility_mask_window(&shadow, &cells, invalid, &luts, false, 0).is_none()
            );
        }
        assert!(
            fill_visibility_mask_window(&shadow, &cells[..95], window, &luts, false, 0).is_none()
        );
        let partial = MapShadowPixels::from_shd(14, 9, None, |_| 0);
        assert!(
            fill_visibility_mask_window(&partial, &[128; 13 * 8], window, &luts, false, 0)
                .is_none()
        );
    }
}
