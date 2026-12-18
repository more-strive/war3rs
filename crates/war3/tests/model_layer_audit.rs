//! 模型逐部件纹理绑定审计（E-0301 消费侧对拍——「贴图不对」刀历史诊断；
//! 现今 ModelMesh 逐材质层出部件（E-0274 事实⑦ 装载层环 / E-0303 事实⑤
//! 逐层趟记录形状）：每 geoset 的 LAYS 每层各一部件，层序＝文件序）。
//!
//! 证据契约：层表结构=FUN_6f828d40/FUN_6f828c60 体转录（crate::model
//! Material/MaterialLayer）；三源配对=E-0274 摘要（逐层配对 textureId/UV 集）。
//! 本测为**诊断/锚定件** + 多层建筑语料锚（Farm 两层材质）。

mod common;

use std::path::Path;

use war3::model::MdlxModel;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::model3d::TeamColorMeshInput;
use war3::render::ModelMesh;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

const BG: (&str, &str) = (
    "War3x.mpq",
    "UI\\Glues\\MainMenu\\MainMenu3D_exp\\MainMenu3D_exp.mdx",
);

fn extract(archive: &str, inner: &str) -> Option<MdlxModel> {
    let path = Path::new(INSTALL).join(archive);
    if !path.exists() {
        eprintln!("skip-with-reason: corpus missing: {}", path.display());
        return None;
    }
    let crypt = CryptTable::new();
    let Ok(mut arch) = Archive::open(&path) else {
        eprintln!("skip-with-reason: {archive} open failed");
        return None;
    };
    let Ok(data) = arch.read_file(&crypt, inner.as_bytes()) else {
        eprintln!("skip-with-reason: {inner} extract failed");
        return None;
    };
    match war3::model::parse(&data) {
        Ok(m) => Some(m),
        Err(e) => {
            eprintln!("skip-with-reason: parse failed: {e}");
            None
        }
    }
}

#[test]
fn bg_layer_table_audit() {
    let Some(model) = extract(BG.0, BG.1) else {
        return;
    };
    let mesh = ModelMesh::build(&model);

    let mut multi_layer = 0usize;
    let mut replaceable_bound = 0usize;
    println!("=== TEXS 表（{} 项）===", model.textures.len());
    for (i, t) in model.textures.iter().enumerate() {
        println!("  tex[{i}] replaceable={} path={}", t.replaceable, t.path);
    }
    println!("=== 材质层表（{} 材质）===", model.materials.len());
    for (mi, m) in model.materials.iter().enumerate() {
        if m.layers.len() > 1 {
            multi_layer += 1;
        }
        for (li, l) in m.layers.iter().enumerate() {
            let tex = model
                .textures
                .get(l.texture_id as usize)
                .map(|t| (t.replaceable, t.path.as_str()))
                .unwrap_or((u32::MAX, "<越界>"));
            println!(
                "  mat[{mi}].layer[{li}] filter={:#x} texid={} uv_slot={:#x} -> repl={} {}",
                l.filter_mode, l.texture_id, l.uv_slot, tex.0, tex.1
            );
        }
    }
    println!(
        "=== geoset 绑定（{} 非空 geoset → {} 部件）===",
        {
            let mut n = 0;
            for gs in &model.geosets {
                if !gs.positions.is_empty() && !gs.indices.is_empty() {
                    n += 1;
                }
            }
            n
        },
        mesh.parts.len()
    );
    let mut gi = 0usize;
    for gs in &model.geosets {
        if gs.positions.is_empty() || gs.indices.is_empty() {
            continue;
        }
        let mat = model.materials.get(gs.material_index() as usize);
        let layer0 = mat.and_then(|m| m.layers.first());
        let bound = mesh
            .parts
            .get(gi)
            .and_then(|p| p.texture_slot.map(|s| mesh.texture_paths[s].clone()))
            .unwrap_or_else(|| "<灰阶>".to_string());
        let layer0_desc = layer0
            .map(|l| {
                let tex = model
                    .textures
                    .get(l.texture_id as usize)
                    .map(|t| (t.replaceable, t.path.as_str()))
                    .unwrap_or((u32::MAX, "<越界>"));
                if tex.0 != 0 {
                    replaceable_bound += 1;
                }
                format!("texid={} repl={} {}", l.texture_id, tex.0, tex.1)
            })
            .unwrap_or_else(|| "<无层0>".to_owned());
        println!(
            "  gs[{gi}] mat={} 层数={} uv_sets={} uv_slot(层0)={:#x} 绑定=[{bound}] 层0=({layer0_desc})",
            gs.material_index(),
            mat.map(|m| m.layers.len()).unwrap_or(0),
            gs.uv_sets.len(),
            layer0.map(|l| l.uv_slot).unwrap_or(u32::MAX),
        );
        gi += 1;
    }
    println!(
        "AUDIT multi_layer_materials={multi_layer} replaceable_layer0_binds={replaceable_bound}"
    );

    // 结构锚（不随语料漂移的机械断言）：层表可解引用+绑定表与部件数一致
    // +勘误后每个部件消费真实 UV（非 [0,0] 全零流——2026-11-20 定谳的
    // 「贴图不对」平色根因回归锁）。
    assert_eq!(
        mesh.parts.len(),
        gi,
        "菜单 BG 全单层：部件数=非空 geoset 数（多层逐层出部件见 farm 锚）"
    );
    let mut parts_all_zero_uv = 0usize;
    let mut vertex_cursor = 0usize;
    for (pi, p) in mesh.parts.iter().enumerate() {
        let n = (p.index_range.1.max(1) as usize).min(mesh.vertices.len());
        let _ = n;
        // 逐部件顶点窗：按索引区间内出现的顶点号取 UV 判非全零。
        let (lo, hi) = p.index_range;
        let idx = &mesh.indices[lo as usize..hi as usize];
        let all_zero = idx.iter().all(|&vi| {
            mesh.vertices[vi as usize][3] == 0.0 && mesh.vertices[vi as usize][4] == 0.0
        });
        if all_zero {
            parts_all_zero_uv += 1;
            eprintln!("part[{pi}] UV 全零（平色根因形）");
        }
        let _ = vertex_cursor;
        vertex_cursor += 1;
    }
    assert_eq!(
        parts_all_zero_uv, 0,
        "勘误后零部件应全零 UV（-1→缺省首集消费）"
    );
}

/// 多层建筑语料锚：Farm（War3.mpq）mat2 两层 [TeamColor(0 opaque, shading 0x1),
/// House.blp(2 blend)]——旧「只取层0」令建筑盖面只见队色平色，修复后逐层出部件：
/// gs0/gs2 各两部件共享索引区间/顶点窗，层1 真实贴图登记并按 filter 2 建 blend 管线态。
#[test]
fn farm_building_multi_layer_parts() {
    let Some(model) = extract("War3.mpq", r"buildings\Human\Farm\Farm.mdx") else {
        return;
    };
    // 语料锚：mat2 = [TeamColor(filter0/shading1), House.blp(filter2/shading0)]，UV 集一致。
    let mat = &model.materials[2];
    assert_eq!(mat.layers.len(), 2);
    assert_eq!(mat.layers[0].filter_mode, 0);
    assert_eq!(mat.layers[0].shading_flags, 0x1);
    assert_eq!(mat.layers[1].filter_mode, 2);
    assert_eq!(mat.layers[1].shading_flags, 0);
    assert_eq!(
        model.textures[mat.layers[0].texture_id as usize].replaceable,
        1
    );
    assert_eq!(
        model.textures[mat.layers[1].texture_id as usize].path,
        r"buildings\Human\Farm\House.blp"
    );
    let color_path = r"ReplaceableTextures\TeamColor\TeamColor00.blp";
    let glow_path = r"ReplaceableTextures\TeamGlow\TeamGlow00.blp";
    let mesh = ModelMesh::build_with_team(
        &model,
        &TeamColorMeshInput {
            index: 0,
            color_path: color_path.into(),
            glow_path: glow_path.into(),
        },
    );
    // 逐层出部件数 = Σ非空 geoset 的 max(层数,1)：Farm 14 非空 geoset、gs0/gs2 双层→16。
    let expected: usize = model
        .geosets
        .iter()
        .filter(|gs| !gs.positions.is_empty() && !gs.indices.is_empty())
        .map(|gs| {
            model
                .materials
                .get(gs.material_index() as usize)
                .map(|m| m.layers.len().max(1))
                .unwrap_or(1)
        })
        .sum();
    assert_eq!(expected, 16);
    assert_eq!(mesh.parts.len(), 16, "双层 geoset 各出两部件");
    assert_eq!(mesh.part_geoset.len(), 16);
    assert_eq!(mesh.part_vertex_range.len(), 16);
    assert_eq!(mesh.geoset_alpha.len(), 16, "GEOA 表逐部件对齐");
    // gs0（mat2）两部件：part0=层0 TeamColor 平色、part1=层1 House 贴图 blend。
    assert_eq!(
        mesh.parts[0].texture_slot,
        Some(0),
        "层0 replaceable 1→队色槽 0"
    );
    assert_eq!(mesh.texture_paths[0], color_path);
    assert_eq!(mesh.texture_paths[1], glow_path);
    assert_eq!(mesh.parts[0].filter_mode, 0);
    assert_eq!(mesh.parts[0].menu_material.blend_mode, 0);
    assert!(mesh.parts[0].menu_material.unshaded, "层0 shading bit0");
    let house_slot = mesh
        .texture_paths
        .iter()
        .position(|p| p == r"buildings\Human\Farm\House.blp")
        .expect("层1 贴图已登记");
    assert_eq!(mesh.parts[1].texture_slot, Some(house_slot));
    assert_eq!(mesh.parts[1].filter_mode, 2);
    assert_eq!(
        mesh.parts[1].menu_material.blend_mode, 2,
        "filter 2→blend 2"
    );
    assert_eq!(
        mesh.parts[1].menu_material.render_flags & 0x8,
        0x8,
        "filter 2 关深度写（E-0303 事实 F）"
    );
    assert!(!mesh.parts[1].menu_material.unshaded);
    assert_eq!(
        mesh.parts[0].index_range, mesh.parts[1].index_range,
        "同 geoset 两层共享索引区间"
    );
    assert_eq!(mesh.part_geoset[0], mesh.part_geoset[1]);
    assert_eq!(mesh.part_vertex_range[0], mesh.part_vertex_range[1]);
    assert!(mesh.parts[0].index_range.1 > mesh.parts[0].index_range.0);
    // gs2（mat2）两部件位于 part3/part4：层0 队色、层1 同 House 贴图槽。
    assert_eq!(mesh.part_geoset[3], 2);
    assert_eq!(mesh.part_geoset[4], 2);
    assert_eq!(mesh.parts[3].filter_mode, 0);
    assert_eq!(mesh.parts[3].texture_slot, Some(0), "gs2 层0 队色槽");
    assert_eq!(mesh.parts[4].filter_mode, 2);
    assert_eq!(mesh.parts[4].texture_slot, Some(house_slot));
    // 无队色输入：层0 灰阶，层1 真实贴图仍绑定（建筑贴图不依赖队色输入）。
    let plain = ModelMesh::build(&model);
    assert_eq!(plain.parts.len(), 16);
    assert_eq!(plain.parts[0].texture_slot, None);
    let plain_house = plain
        .texture_paths
        .iter()
        .position(|p| p == r"buildings\Human\Farm\House.blp")
        .expect("无队色亦登记层1贴图");
    assert_eq!(plain.parts[1].texture_slot, Some(plain_house));
    assert_eq!(plain.parts[1].filter_mode, 2);
}

#[test]
fn bg_texture_content_brightness() {
    let crypt = CryptTable::new();
    let mpq = Path::new(INSTALL).join("War3x.mpq");
    let mut arch = Archive::open(&mpq).expect("mpq");
    for inner in [
        r"UI\Glues\MainMenu\MainMenu3D_exp\SKY2.blp",
        r"UI\Glues\MainMenu\MainMenu3D_exp\Iceberg_New.blp",
        r"UI\Glues\MainMenu\MainMenu3D_exp\SnowyRocksdull2.blp",
        r"UI\Glues\MainMenu\MainMenu3D_exp\ocean_h.01.blp",
        r"Textures\Blue_Glow2.blp",
        r"Textures\lensflare1Ax.blp",
        r"Textures\grad1.blp",
    ] {
        let Ok(data) = arch.read_file(&crypt, inner.as_bytes()) else {
            println!("{inner}: EXTRACT-FAIL");
            continue;
        };
        let m = war3::blp::decode_palette_mip(&data, 0)
            .or_else(|_| war3::blp::decode_jpeg_mip(&data, 0));
        let Ok(m) = m else {
            println!("{inner}: DECODE-FAIL");
            continue;
        };
        // 逐变体取 RGB（Bgra=4B/px BGRX；U16=LE u16 流按格式展开）。
        let n = m.width as usize * m.height as usize;
        let get = |i: usize| -> Option<(u8, u8, u8)> {
            match &m.pixels {
                war3::blp::Pixels::Bgra(px) => Some((px[i * 4 + 2], px[i * 4 + 1], px[i * 4])),
                war3::blp::Pixels::U16(fmt, px) => {
                    let v = u32::from(u16::from_le_bytes([px[i * 2], px[i * 2 + 1]]));
                    Some(match fmt {
                        war3::blp::U16Format::Rgb565 => (
                            (((v >> 11) & 0x1f) * 255 / 31) as u8,
                            (((v >> 5) & 0x3f) * 255 / 63) as u8,
                            ((v & 0x1f) * 255 / 31) as u8,
                        ),
                        war3::blp::U16Format::Rgb555 => (
                            (((v >> 10) & 0x1f) * 255 / 31) as u8,
                            (((v >> 5) & 0x1f) * 255 / 31) as u8,
                            ((v & 0x1f) * 255 / 31) as u8,
                        ),
                        war3::blp::U16Format::Argb4444 => (
                            (((v >> 8) & 0xf) * 255 / 15) as u8,
                            (((v >> 4) & 0xf) * 255 / 15) as u8,
                            ((v & 0xf) * 255 / 15) as u8,
                        ),
                    })
                }
                war3::blp::Pixels::FourChannel(px) => {
                    Some((px[i * 4], px[i * 4 + 1], px[i * 4 + 2]))
                }
            }
        };
        // alpha 遮罩占比（argb4444/四通道面；rgb555 恒不透明）。
        let alpha_stats = |px: &[u8], bpp: usize| -> (usize, usize) {
            let mut trans = 0usize;
            let mut tot = 0usize;
            for i in 0..(px.len() / bpp) {
                let a = if bpp == 2 {
                    ((u16::from_le_bytes([px[i * 2], px[i * 2 + 1]]) >> 12) & 0xf) as usize * 17
                } else {
                    px[i * bpp + 3] as usize
                };
                if a < 16 {
                    trans += 1;
                }
                tot += 1;
            }
            (trans, tot)
        };
        let (trans, tot) = match &m.pixels {
            war3::blp::Pixels::U16(war3::blp::U16Format::Argb4444, v) => alpha_stats(v, 2),
            war3::blp::Pixels::FourChannel(v) => alpha_stats(v, 4),
            _ => (0, 1),
        };
        println!("{inner}: alpha-transparent={trans}/{tot}");
        let count = match &m.pixels {
            war3::blp::Pixels::Bgra(v) | war3::blp::Pixels::FourChannel(v) => v.len() / 4,
            war3::blp::Pixels::U16(_, v) => v.len() / 2,
        };
        let (mut r, mut g, mut b) = (0u64, 0u64, 0u64);
        for i in 0..count.min(n) {
            if let Some((cr, cg, cb)) = get(i) {
                r += cr as u64;
                g += cg as u64;
                b += cb as u64;
            }
        }
        let k = count.min(n) as u64;
        let (t00, tc) = (get(0), get(n / 2));
        println!(
            "{inner}: {}x{} fmt={} avg=({},{},{}) texel00={:?} center={:?}",
            m.width,
            m.height,
            match &m.pixels {
                war3::blp::Pixels::Bgra(_) => "bgra",
                war3::blp::Pixels::FourChannel(_) => "4ch",
                war3::blp::Pixels::U16(f, _) => match f {
                    war3::blp::U16Format::Rgb555 => "rgb555",
                    war3::blp::U16Format::Argb4444 => "argb4444",
                    war3::blp::U16Format::Rgb565 => "rgb565",
                },
            },
            r / k,
            g / k,
            b / k,
            t00,
            tc,
        );
    }
}
