use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::blp::{decode_bgra_mip, Pixels};
use crate::math::cvtt::cvttss2si_i32;
use crate::render::splat_pass::SHADOW_TEX_PREFIX;
use crate::render::terrain_model_load::{strip_extension, ModelSource};
use crate::render::unit_shadow::ShadowLifecycle;
use crate::tga::decode_engine;
use crate::world_runtime::motion_mapdomain::MapDomainRect;
use crate::world_runtime::motion_values::CELL_MAP_MARGIN_BITS;

use super::{encode_shadow_pixel, MapShadowPixels};

/// Map-scoped E-0264 shadow state. Each script lane starts from the loaded SHD
/// samples and shares the decoded buildingShadow masks.
#[derive(Debug, Clone)]
pub(crate) struct WorldStructureShadows {
    pub(crate) pixels: MapShadowPixels,
    bounds: MapDomainRect,
    masks: Arc<BTreeMap<String, StructureShadow>>,
    units: BTreeMap<i32, UnitStructureShadow>,
    dirty_blocks: BTreeSet<usize>,
}

#[derive(Debug, Clone)]
struct UnitStructureShadow {
    lifecycle: ShadowLifecycle,
    name: String,
    stamped_position: Option<[f32; 2]>,
}

impl WorldStructureShadows {
    pub(crate) fn load<'a>(
        pixels: &MapShadowPixels,
        bounds: MapDomainRect,
        names: impl Iterator<Item = &'a str>,
        source: &mut dyn ModelSource,
    ) -> Self {
        let masks = names
            .collect::<BTreeSet<_>>()
            .into_iter()
            .filter_map(|name| Some((name.to_owned(), StructureShadow::load(source, name)?)))
            .collect();
        Self {
            pixels: pixels.clone(),
            bounds,
            masks: Arc::new(masks),
            units: BTreeMap::new(),
            dirty_blocks: BTreeSet::new(),
        }
    }

    /// The show arm at 6f66d71f reads the position after initial placement.
    pub(crate) fn initialize_unit(
        &mut self,
        unit: i32,
        name: &str,
        flags_5c: u32,
        initial_aroo: bool,
        position: [f32; 2],
    ) {
        let mut state = ShadowLifecycle::reset();
        if state
            .show_structure(flags_5c, initial_aroo, Some(name))
            .is_some()
        {
            let position = self.clamp_position(position);
            self.units.insert(
                unit,
                UnitStructureShadow {
                    lifecycle: state,
                    name: name.to_owned(),
                    stamped_position: Some(position),
                },
            );
            self.stamp(unit, position, true);
        }
    }

    /// `6f67c700` hides the footprint at its stamped position and redraws it
    /// at the current unit position when the structure gate allows it.
    pub(crate) fn set_unit_visible(
        &mut self,
        unit: i32,
        show: bool,
        flags_5c: u32,
        live_aroo: bool,
        position: [f32; 2],
    ) {
        let position = self.clamp_position(position);
        let Some(shadow) = self.units.get_mut(&unit) else {
            return;
        };
        let op =
            shadow
                .lifecycle
                .set_structure_visible(show, flags_5c, live_aroo, Some(&shadow.name));
        if let Some(op) = op {
            let stamp_position = if op.show {
                shadow.stamped_position = Some(position);
                Some(position)
            } else {
                shadow.stamped_position.take()
            };
            if let Some(position) = stamp_position {
                self.stamp(unit, position, show);
            }
        }
    }

    /// Remove the footprint written into this grid by the unit's show arm.
    pub(crate) fn remove_unit(&mut self, unit: i32) {
        if let Some(shadow) = self.units.get_mut(&unit) {
            if let (true, Some(position)) = (
                shadow
                    .lifecycle
                    .clear_structure(Some(&shadow.name))
                    .is_some(),
                shadow.stamped_position,
            ) {
                self.stamp(unit, position, false);
            }
            self.units.remove(&unit);
        }
    }

    fn clamp_position(&self, position: [f32; 2]) -> [f32; 2] {
        self.bounds
            .clamp(position, f32::from_bits(CELL_MAP_MARGIN_BITS))
    }

    fn stamp(&mut self, unit: i32, position: [f32; 2], show: bool) {
        let name = &self.units[&unit].name;
        let Some(mask) = self.masks.get(name) else {
            return;
        };
        let b = self.bounds;
        let bounds = [b.x_min, b.y_min, b.x_max, b.y_max];
        if let Some(rect) = self
            .pixels
            .stamp_structure_shadow(mask, position, bounds, show)
        {
            self.dirty_blocks
                .extend(self.pixels.structure_shadow_dirty_blocks(rect));
        }
    }
}

/// 原版结构影图（E-0264，`FUN_6f72f200`），掩码保留源纹理的行序。
#[derive(Debug, PartialEq, Eq)]
pub struct StructureShadow {
    width: i32,
    height: i32,
    anchor: [i32; 2],
    mask: Vec<bool>,
}

impl StructureShadow {
    /// Load a resolved E-0264 shadow name through E-0046's TGA/BLP lookup.
    pub fn load(source: &mut dyn ModelSource, name: &str) -> Option<Self> {
        let base = format!("{SHADOW_TEX_PREFIX}{}", strip_extension(name));
        let tga = source
            .read(&format!("{base}.tga"))
            .ok()
            .and_then(|bytes| decode_engine(&bytes).ok())
            .and_then(|image| {
                Self::from_bgra(image.width.into(), image.height.into(), &image.bgra)
            });
        tga.or_else(|| Self::from_blp(&source.read(&format!("{base}.blp")).ok()?))
    }

    /// 结构影装载请求 BLP 的 BGRA8888 mip 0（E-0046）。
    pub fn from_blp(bytes: &[u8]) -> Option<Self> {
        let mip = decode_bgra_mip(bytes, 0).ok()?;
        let Pixels::Bgra(pixels) = mip.pixels else {
            return None;
        };
        Self::from_bgra(mip.width, mip.height, &pixels)
    }

    /// 取源 BGRA 红道作为锚标记，取 alpha > 0x80 的像素作为贴印掩码。
    /// 源像素按从下到上、从左到右的顺序找最后一个锚标记。
    pub fn from_bgra(width: u32, height: u32, bgra: &[u8]) -> Option<Self> {
        let width = i32::try_from(width).ok()?;
        let height = i32::try_from(height).ok()?;
        let row_bytes = (width as usize).checked_mul(4)?;
        if width == 0 || height == 0 || row_bytes.checked_mul(height as usize)? != bgra.len() {
            return None;
        }

        let mut anchor = [0, 0];
        let mut mask = vec![false; bgra.len() / 4];
        let mask_rows = mask.chunks_exact_mut(width as usize).rev();
        for (y, (row, mask_row)) in bgra
            .chunks_exact(row_bytes)
            .rev()
            .zip(mask_rows)
            .enumerate()
        {
            for (x, (pixel, masked)) in row.chunks_exact(4).zip(mask_row).enumerate() {
                if pixel[2] != 0 {
                    anchor = [x as i32, y as i32];
                }
                *masked = pixel[3] > 0x80;
            }
        }
        Some(Self {
            width,
            height,
            anchor,
            mask,
        })
    }
}

impl MapShadowPixels {
    /// `FUN_6f713920` 的贴印：显示增加结构影计数，清除减少计数。
    /// `bounds` 为 `[min_x, min_y, max_x, max_y]`，返回图内半开矩形 `[x0, y0, x1, y1]`。
    pub fn stamp_structure_shadow(
        &mut self,
        shadow: &StructureShadow,
        position: [f32; 2],
        bounds: [f32; 4],
        show: bool,
    ) -> Option<[i32; 4]> {
        let width = i32::try_from(self.width).ok()?;
        let height = i32::try_from(self.height).ok()?;
        let [min_x, min_y, max_x, max_y] = bounds;
        let x = cvttss2si_i32((position[0] - min_x) * width as f32 / (max_x - min_x));
        let y = cvttss2si_i32((position[1] - min_y) * height as f32 / (max_y - min_y));
        let left = x.wrapping_sub(shadow.anchor[0]);
        let bottom = y.wrapping_sub(shadow.anchor[1]);
        let x0 = left.max(0);
        let y0 = bottom.max(0);
        let x1 = left.wrapping_add(shadow.width).min(width);
        let y1 = bottom.wrapping_add(shadow.height).min(height);
        if x0 >= x1 || y0 >= y1 {
            return None;
        }

        let delta = if show { 1 } else { -1 };
        for y in y0..y1 {
            let source_row = shadow.height - 1 - (y - bottom);
            for x in x0..x1 {
                let source = source_row as usize * shadow.width as usize + (x - left) as usize;
                if !shadow.mask[source] {
                    continue;
                }
                let pixel = &mut self.bytes[y as usize * self.width + x as usize];
                let next_count = ((*pixel >> 1) & 7) as i32 + delta;
                if (0..=7).contains(&next_count) {
                    *pixel = encode_shadow_pixel((*pixel & 0x11) | ((next_count as u8) << 1));
                }
            }
        }
        Some([x0, y0, x1, y1])
    }

    /// `6f72fa40`: row-major terrain blocks whose +0x4e bit 2 is set after a stamp.
    /// The input uses the sample rectangle returned by `stamp_structure_shadow`.
    pub fn structure_shadow_dirty_blocks(&self, [x0, y0, x1, y1]: [i32; 4]) -> Vec<usize> {
        if x0 >= x1 || y0 >= y1 {
            return Vec::new();
        }
        let cols = self.width / 16;
        let rows = self.height / 16;
        let x_blocks = (x0.max(0) as usize / 16)..(x1.max(0) as usize).div_ceil(16).min(cols);
        let y_blocks = (y0.max(0) as usize / 16)..(y1.max(0) as usize).div_ceil(16).min(rows);
        y_blocks
            .flat_map(|y| x_blocks.clone().map(move |x| y * cols + x))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shadow_type_fields_apply_map_inheritance_and_overrides() {
        use crate::assetflow::corpus_path;
        use crate::objdata::{W3uFile, W3uMod, W3uRecord, W3uValue};
        use crate::objdb::{EffectChain, StructureShadowTypes, UnitObjDb};

        let archive = corpus_path("War3Patch.mpq");
        if !archive.is_file() {
            eprintln!("SKIP_ENV: {}", archive.display());
            return;
        }
        let mut chain = EffectChain::open(archive.parent().unwrap()).unwrap();
        let db = UnitObjDb::load(&mut chain).unwrap();
        let base = u32::from_le_bytes(*b"uzig");
        let mut map = W3uFile {
            version: 2,
            original: Vec::new(),
            custom: vec![
                W3uRecord {
                    obj_id: base,
                    level: u32::from_le_bytes(*b"u001"),
                    mods: vec![W3uMod {
                        id: u32::from_le_bytes(*b"ubdg"),
                        vtype: 0,
                        aux: None,
                        value: W3uValue::Int(0),
                        tail: None,
                    }],
                },
                W3uRecord {
                    obj_id: base,
                    level: u32::from_le_bytes(*b"u002"),
                    mods: vec![W3uMod {
                        id: u32::from_le_bytes(*b"ushb"),
                        vtype: 3,
                        aux: None,
                        value: W3uValue::Str("-".into()),
                        tail: None,
                    }],
                },
            ],
        };
        let types = StructureShadowTypes::from_objdb(&db, Some(&map));
        let ziggurat = Some(b"ShadowZiggurat".as_slice());
        assert_eq!(types.fields(b"uzig"), (true, ziggurat));
        assert_eq!(types.fields(b"u001"), (false, ziggurat));
        assert_eq!(types.fields(b"u002"), (true, None));
        map.original.push(W3uRecord {
            obj_id: base,
            level: 0,
            mods: vec![W3uMod {
                id: u32::from_le_bytes(*b"ushb"),
                vtype: 3,
                aux: None,
                value: W3uValue::Str("_".into()),
                tail: None,
            }],
        });
        let types = StructureShadowTypes::from_objdb(&db, Some(&map));
        assert_eq!(types.fields(b"uzig"), (true, None));
        assert_eq!(types.fields(b"u001"), (false, None));
    }

    #[test]
    fn structure_shadow_loader_tries_tga_before_blp() {
        let mut tga = vec![0; 18];
        tga[2] = 2; // Uncompressed true color.
        tga[12] = 2;
        tga[14] = 1;
        tga[16] = 32;
        tga[17] = 0x28;
        tga.extend([99, 0, 0, 129, 0, 0, 4, 128]);

        let expected_tga = r"ReplaceableTextures\Shadows\custom.1\building.tga";
        let expected_blp = r"ReplaceableTextures\Shadows\custom.1\building.blp";
        let mut reads = Vec::new();
        let shadow = StructureShadow::load(
            &mut |path: &str| {
                reads.push(path.to_owned());
                Ok(tga.clone())
            },
            r"custom.1\building.blp",
        )
        .unwrap();
        assert_eq!(reads, [expected_tga]);
        assert_eq!(shadow.anchor, [1, 0]);
        assert_eq!(shadow.mask, [true, false]);

        reads.clear();
        let missing = StructureShadow::load(
            &mut |path: &str| {
                reads.push(path.to_owned());
                Err(std::io::ErrorKind::NotFound.into())
            },
            r"custom.1\building",
        );
        assert_eq!(reads, [expected_tga, expected_blp]);
        assert!(missing.is_none());
    }

    #[test]
    fn structure_shadow_uses_red_anchor_and_strict_alpha_threshold() {
        let bgra = [
            99, 0, 0, 255, 0, 0, 9, 128, 0, 0, 4, 129, 0, 0, 8, 128, 99, 0, 0, 255, 0, 0, 0, 0,
        ];
        let shadow = StructureShadow::from_bgra(3, 2, &bgra).unwrap();
        assert_eq!(shadow.anchor, [2, 1]);
        assert_eq!(shadow.mask, [true, false, true, false, true, false]);
        assert!(StructureShadow::from_bgra(2, 2, &bgra).is_none());
        assert!(StructureShadow::from_bgra(3, 0, &[]).is_none());
        let without_red = StructureShadow::from_bgra(1, 1, &[30, 0, 0, 255]).unwrap();
        assert_eq!(without_red.anchor, [0, 0]);
    }

    #[test]
    fn structure_shadow_flips_rows_and_clips_in_world_coordinates() {
        let bgra = [0, 0, 0, 129, 0, 0, 20, 128, 0, 0, 0, 0, 0, 0, 0, 255];
        let shadow = StructureShadow::from_bgra(2, 2, &bgra).unwrap();
        let mut grid = MapShadowPixels::from_shd(2, 2, None, |_| 0);
        let bounds = [10., 20., 30., 60.];
        assert_eq!(
            grid.stamp_structure_shadow(&shadow, [8., 30.], bounds, true),
            Some([0, 0, 1, 2])
        );
        // X maps to -0.4, so the anchor lands at x=0. The source's bottom row
        // contributes at y=0 after horizontal clipping.
        assert_eq!(
            grid.bytes(),
            &[0x62, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        );
        assert_eq!(
            grid.stamp_structure_shadow(&shadow, [35., 30.], bounds, true),
            None
        );
    }

    #[test]
    fn structure_shadow_overlap_restores_static_and_boundary_bits() {
        let mut grid = MapShadowPixels::from_shd(2, 2, Some(&[255; 16]), |_| 0xc0);
        let shadow = StructureShadow::from_bgra(1, 1, &[0, 0, 0, 255]).unwrap();
        let bounds = [0., 0., 4., 4.];
        for expected in [0x93, 0xb5, 0xd7, 0xf9, 0xfb, 0xfd, 0xff, 0xff] {
            grid.stamp_structure_shadow(&shadow, [3., 3.], bounds, true);
            assert_eq!(grid.bytes()[15], expected);
        }
        for _ in 0..8 {
            grid.stamp_structure_shadow(&shadow, [3., 3.], bounds, false);
        }
        assert_eq!(grid.bytes(), &[0x71; 16]);
    }

    #[test]
    fn structure_shadow_lifecycle_keeps_overlapping_stamps_and_marks_terrain_blocks() {
        use crate::game_input::unit_ack::CUNIT_FLAGS_BIT7;
        use crate::render::unit_shadow::{ShadowLifecycle, ShadowState, StructureShadowOp};
        use crate::world_runtime::unit_attrs::unit_flags_5c::{ROOTED, STRUCTURE};

        // 13×9 terrain cells -> 52×36 samples, with 3×2 full blocks.
        let mut grid = MapShadowPixels::from_shd(14, 10, None, |_| 0);
        let old_shadow = StructureShadow::from_bgra(2, 2, &[255; 16]).unwrap();
        let new_shadow = StructureShadow::from_bgra(1, 1, &[0, 0, 0, 255]).unwrap();
        let bounds = [0., 0., 52., 36.];
        let pos = [32., 16.];
        let old = Some("BuildingShadowSmall");
        let new = Some("ShadowZiggurat");
        let mut building = ShadowLifecycle::default();
        let mut neighbor = ShadowLifecycle::default();

        let stamp = |grid: &mut MapShadowPixels, op: StructureShadowOp<'_>| {
            let shadow = match op.name {
                "BuildingShadowSmall" => &old_shadow,
                "ShadowZiggurat" => &new_shadow,
                name => panic!("unexpected shadow {name}"),
            };
            grid.stamp_structure_shadow(shadow, pos, bounds, op.show)
                .unwrap()
        };
        assert!(building.show_structure(0, false, old).is_none());
        assert!(building.show_structure(STRUCTURE, true, old).is_none());
        assert!(building
            .show_structure(STRUCTURE | CUNIT_FLAGS_BIT7, false, old)
            .is_none());
        assert!(building
            .show_structure(STRUCTURE, false, Some(""))
            .is_none());
        assert_eq!(building.primary.to_raw(), -1);

        let op = building
            .show_structure(STRUCTURE | ROOTED, true, old)
            .unwrap();
        let rect = stamp(&mut grid, op);
        assert_eq!(rect, [31, 15, 33, 17]);
        assert_eq!(grid.structure_shadow_dirty_blocks(rect), [1, 2, 4, 5]);
        assert_eq!(grid.structure_shadow_dirty_blocks([47, 31, 52, 36]), [5]);
        assert!(grid
            .structure_shadow_dirty_blocks([48, 32, 52, 36])
            .is_empty());

        stamp(
            &mut grid,
            neighbor.show_structure(STRUCTURE, false, old).unwrap(),
        );
        let pixel = |grid: &MapShadowPixels| grid.bytes()[15 * 52 + 31];
        assert_eq!(pixel(&grid), 0x84);
        let op = building
            .set_structure_visible(false, STRUCTURE | ROOTED, true, old)
            .unwrap();
        stamp(&mut grid, op);
        assert_eq!(pixel(&grid), 0x62);
        assert_eq!(building.primary.to_raw(), -3);
        assert!(!building.visible);
        assert!(building
            .set_structure_visible(false, STRUCTURE | ROOTED, true, old)
            .is_none());

        let op = building
            .set_structure_visible(true, STRUCTURE | ROOTED, true, old)
            .unwrap();
        stamp(&mut grid, op);
        assert_eq!(pixel(&grid), 0x84);
        assert_eq!(building.primary.to_raw(), -2);
        assert!(building.visible);
        assert!(building
            .set_structure_visible(true, STRUCTURE | ROOTED, true, old)
            .is_none());

        // Swap the old mask for the new one, preserving the neighbor's four samples.
        stamp(&mut grid, building.clear_structure(old).unwrap());
        stamp(
            &mut grid,
            building.show_structure(STRUCTURE, false, new).unwrap(),
        );
        assert_eq!(pixel(&grid), 0x62);
        assert_eq!(grid.bytes()[16 * 52 + 32], 0x84);
        stamp(
            &mut grid,
            building
                .set_structure_visible(false, STRUCTURE, false, new)
                .unwrap(),
        );
        assert!(building.clear_structure(new).is_none());
        assert_eq!(building.primary.to_raw(), -1);
        stamp(&mut grid, neighbor.clear_structure(old).unwrap());
        assert!(grid.bytes().iter().all(|&byte| byte == 0));

        building.primary = ShadowState::StructureHidden;
        assert!(building
            .set_structure_visible(true, STRUCTURE, true, old)
            .is_none());
        assert_eq!(building.primary.to_raw(), -2);
    }

    #[test]
    fn structure_shadow_stamps_original_building_masks() {
        use crate::assetflow::corpus_path;
        use crate::mpq::{crypt::CryptTable, Archive};

        let path = corpus_path("war3.mpq");
        if !path.exists() {
            eprintln!("SKIP_ENV: {}", path.display());
            return;
        }
        let mut archive = Archive::open(&path).unwrap();
        let crypt = CryptTable::new();
        for (name, size, count) in [
            ("BuildingShadowSmall", 9, 24),
            ("ShadowAncientProtector", 13, 46),
            ("ShadowZiggurat", 13, 57),
        ] {
            let mut paths = Vec::new();
            let mut source = |path: &str| {
                paths.push(path.to_owned());
                if path.ends_with(".tga") {
                    return Ok(vec![0; 4]); // A readable file with an invalid header.
                }
                archive.read_file(&crypt, path.as_bytes())
            };
            let shadow =
                StructureShadow::load(&mut source, name).unwrap_or_else(|| panic!("{name}"));
            assert_eq!(
                paths,
                [
                    format!("{SHADOW_TEX_PREFIX}{name}.tga"),
                    format!("{SHADOW_TEX_PREFIX}{name}.blp"),
                ]
            );
            assert_eq!((shadow.width, shadow.height), (size, size), "{name}");
            let mut grid = MapShadowPixels::from_shd(9, 9, None, |_| 0);
            let bounds = [0., 0., 32., 32.];
            grid.stamp_structure_shadow(&shadow, [16., 16.], bounds, true);
            assert_eq!(
                grid.bytes().iter().filter(|&&pixel| pixel == 0x62).count(),
                count,
                "{name}"
            );
            grid.stamp_structure_shadow(&shadow, [16., 16.], bounds, false);
            assert_eq!(grid.bytes(), &[0; 32 * 32], "{name}");
        }
    }
}
