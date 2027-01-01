use std::collections::{BTreeMap, BTreeSet};

use crate::blp::{decode_bgra_mip, Pixels};
use crate::math::cvtt::cvttss2si_i32;
use crate::objdata::W3uFile;
use crate::objdb::{project_unit_field, FieldValue, UnitObjDb};
use crate::render::splat_pass::SHADOW_TEX_PREFIX;
use crate::render::terrain_model_load::{strip_extension, ModelSource};
use crate::tga::decode_engine;

use super::{encode_shadow_pixel, MapShadowPixels};

/// E-0264/E-0340 type fields used by the structure shadow branch.
#[derive(Debug, Default)]
pub(crate) struct StructureShadowTypes {
    names: BTreeMap<[u8; 4], Box<[u8]>>,
    buildings: BTreeSet<[u8; 4]>,
}

impl StructureShadowTypes {
    pub(crate) fn from_objdb(db: &UnitObjDb, map: Option<&W3uFile>) -> Self {
        let names =
            project_unit_field(
                db,
                map,
                "UnitUI",
                u32::from_le_bytes(*b"ushb"),
                |value| match value {
                    FieldValue::Str(name) if !matches!(name.as_ref(), b"_" | b"-") => {
                        Some(name.clone())
                    }
                    _ => None,
                },
            );
        let buildings = project_unit_field(
            db,
            map,
            "UnitBalance",
            u32::from_le_bytes(*b"ubdg"),
            |value| matches!(value, FieldValue::Int(flag) if *flag != 0).then_some(()),
        )
        .into_keys()
        .collect();
        Self { names, buildings }
    }

    pub(crate) fn fields(&self, id: &[u8; 4]) -> (bool, Option<&[u8]>) {
        (
            self.buildings.contains(id),
            self.names.get(id).map(Box::as_ref),
        )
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shadow_type_fields_apply_map_inheritance_and_overrides() {
        use crate::assetflow::corpus_path;
        use crate::objdata::{W3uMod, W3uRecord, W3uValue};
        use crate::objdb::EffectChain;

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
