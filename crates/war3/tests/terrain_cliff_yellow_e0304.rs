//! 地形悬崖发黄核查（E-0130 / E-0300 / E-0305 / E-0304 增补四）定向套件。
//!
//! 覆盖：
//! - Cliff0/Cliff1 资源身份与 `AssetFlow::open_terrain(Some(b'C'))` 原始字节/解码 RGBA 固定哈希；
//! - BLP 头字段（E-0130/E-0305）：kind=0、256×256、tag=5、alpha_depth=0，alpha 通道恒 255；
//! - 逐块 8 槽选灯（E-0304 ③/㉓ v5）：无灯块、单方向光、点光+方向光混合、>8 候选、相邻块集合变化；
//! - 地形混合档与 alpha 阈值边界（E-0300 O 班／E-0234）。

mod common;

use common::sha256;
use std::path::{Path, PathBuf};
use war3::assetflow::{decode_blp_bytes, AssetFlow};
use war3::blp::Header;
use war3::render::device::submitband::{alpha_ref_e0234, BlendModeE0234};
use war3::render::scene_lights::*;
use war3::render::terrain_block_bounds::BlockSphere;
use war3::render::terrain_cliff_glstate::{alpha_ref, blend_src, blend_dst};
use war3::render::terrain_geoset::GeosetBlendPlan;
use war3::render::texture::rgba8_payload;

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn corpus_root() -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    assert!(root.join("War3x.mpq").is_file(), "缺基准语料 War3x.mpq");
    root
}

fn point(pos: [f32; 3], base: f32, intensity: f32) -> CgxuLight {
    CgxuLight {
        enabled: true,
        atten_gate: true,
        pos,
        unk_5: 0,
        unk_6: 0,
        base,
        intensity,
        weight: 0.0,
    }
}

fn directional(pos: [f32; 3], base: f32, intensity: f32) -> CgxuLight {
    CgxuLight {
        enabled: true,
        atten_gate: false,
        pos,
        unk_5: 0,
        unk_6: 0,
        base,
        intensity,
        weight: 0.0,
    }
}

fn sphere(center: [f32; 3]) -> BlockSphere {
    BlockSphere {
        center,
        radius: 362.0,
    }
}

fn assert_disabled_from(actions: &[SlotApply], from: usize) {
    assert_eq!(actions.len(), LIGHT_SLOT_COUNT_E0235);
    for (slot, action) in actions.iter().enumerate().skip(from) {
        assert_eq!(*action, SlotApply::Disable { slot });
    }
}

#[test]
fn cliff_textures_decode_from_tileset_archive_with_evidence_hashes() {
    // E-0130：DotA w3i tileset='C' 挂载 C.mpq；E-0305 通道/alpha 合同；
    // 固定哈希为 C.mpq 原始 BLP 经产品解码链的验收锚。
    let mut flow = AssetFlow::open_terrain(&corpus_root(), Some(b'C')).unwrap();
    for (name, raw_sha, rgba_sha) in [
        (
            "Cliff0",
            "aa0eef267f94241cb99aa07a959afde8606ad6aec7b6874dc07bd94ae95f9a8a",
            "78582602ad624ad15a536b12a5247930b678f686a4bb90b48c1ff1f73369b554",
        ),
        (
            "Cliff1",
            "92d71cade17d86bf653291d8bca3d6071a63702f8da4fbdd595efe45fc17a08a",
            "299c166fdfc6796d5d40aca04bcb084a83a29c785da97b2882a6b9bfe8f01ebd",
        ),
    ] {
        let path = format!(r"ReplaceableTextures\Cliff\{name}.blp");
        let bytes = flow.read_asset(&path).unwrap();
        assert_eq!(hex(&sha256(&bytes)), raw_sha, "{path} raw identity");
        let header = Header::parse(&bytes).unwrap();
        assert_eq!(
            (
                header.kind,
                header.width,
                header.height,
                header.tag,
                header.alpha_depth
            ),
            (0, 256, 256, 5, 0),
            "{path} E-0130/E-0305 header"
        );
        let surface = decode_blp_bytes(&bytes, 0).unwrap();
        assert_eq!((surface.width, surface.height), (256, 256));
        let rgba = rgba8_payload(&surface.pixels, 0).unwrap();
        assert_eq!(rgba.len(), 256 * 256 * 4, "{path} RGBA8 payload length");
        assert!(
            rgba.chunks_exact(4).all(|px| px[3] == 255),
            "{path} alpha_depth=0 四分量 raw c3=255 ⇒ 产品 A=255"
        );
        assert_eq!(hex(&sha256(&rgba)), rgba_sha, "{path} decoded RGBA hash");
    }

    // 不挂地形子卷（None）时仍读到通用 war3.mpq 同名件（旧棕黄来源），
    // 与地形集 C 版身份不同——说明“发黄”属资源来源而非通道序。
    let mut base = AssetFlow::open_terrain(&corpus_root(), None).unwrap();
    let base_bytes = base
        .read_asset(r"ReplaceableTextures\Cliff\Cliff0.blp")
        .unwrap();
    assert_eq!(
        hex(&sha256(&base_bytes)),
        "8aa48aaf1e492ef27986bc89269300c1fe1a0295326dfb29261eb3cbbf1f97f1"
    );
    let c_bytes = flow
        .read_asset(r"ReplaceableTextures\Cliff\Cliff0.blp")
        .unwrap();
    assert_ne!(hex(&sha256(&base_bytes)), hex(&sha256(&c_bytes)));
}

#[test]
fn no_light_block_selects_none_and_zero_fills_eight_slots() {
    let mut selector = LightCellSelector::new(0.0, TILE_SCALE_E0235, 8);
    let coeffs = AttenCoeffs { a: 0.5, b: 0.25 };
    let mut none: Vec<CgxuLight> = Vec::new();
    let r = submit_block_center_lights(&mut selector, sphere([1280.0, 2304.0, 100.0]), &mut none, coeffs);
    assert!(r.selected_indices.is_empty());
    assert_disabled_from(&r.upload_actions, 0);

    // 全部禁用或为原位 (0,0,1) 点光：同样不参选并补零 8 槽。
    let mut selector = LightCellSelector::new(0.0, TILE_SCALE_E0235, 8);
    let mut skipped = vec![
        {
            let mut l = point([0.0, 0.0, 1.0], 10.0, 10.0);
            l.enabled = true; // 原位点光：skip
            l
        },
        {
            let mut l = directional([0.0, 0.0, 1.0], 10.0, 10.0);
            l.enabled = false; // 禁用方向光：skip
            l
        },
    ];
    let r = submit_block_center_lights(&mut selector, sphere([0.0, 0.0, 0.0]), &mut skipped, coeffs);
    assert!(r.selected_indices.is_empty());
    assert_disabled_from(&r.upload_actions, 0);
}

#[test]
fn one_directional_light_is_included_with_intensity_plus_base() {
    let mut lights = vec![directional([0.0, 0.0, 1.0], 2.0, 97.5)];
    let mut selector = LightCellSelector::new(0.0, TILE_SCALE_E0235, 8);
    let r = submit_block_center_lights(
        &mut selector,
        sphere([500.0, 500.0, 0.0]),
        &mut lights,
        AttenCoeffs { a: 0.5, b: 0.25 },
    );
    // 方向光（atten_gate=false）即便 pos=(0,0,1) 也不触发“原位点光”跳过。
    assert_eq!(lights[0].weight, 99.5);
    assert_eq!(r.selected_indices, vec![0]);
    assert_eq!(r.upload_actions[0], SlotApply::SetLight { slot: 0, light: 0 });
    assert_disabled_from(&r.upload_actions, 1);

    // 单独 evaluate_tile_intensity 同样按 intensity+base 写回。
    let mut l = directional([0.0, 0.0, 1.0], 2.0, 97.5);
    evaluate_tile_intensity(&mut l, [500.0, 500.0, 0.0], AttenCoeffs { a: 0.5, b: 0.25 });
    assert_eq!(l.weight, 99.5);
}

#[test]
fn point_and_directional_mix_prefers_directional_then_point_weight_order() {
    let center = [1280.0, 2304.0, 100.0];
    let coeffs = AttenCoeffs { a: 0.1, b: 0.5 };
    let mut lights = vec![
        point(center, 5.0, 120.0),                 // idx0: r=0 ⇒ 120/1+5 = 125
        directional([0.0, 0.0, 1.0], 0.0, 50.0),   // idx1: 方向光 50（类型 0 优先）
        point([0.0, 0.0, 1.0], 999.0, 999.0),      // idx2: 原位点光跳过
        point([1290.0, 2304.0, 100.0], 1.0, 100.0), // idx3: r=10 ⇒ 100/16+1 = 7.25
        {
            let mut l = directional([10.0, 20.0, 30.0], 0.0, 1000.0);
            l.enabled = false; // idx4: 禁用跳过
            l
        },
    ];
    let mut selector = LightCellSelector::new(0.0, TILE_SCALE_E0235, 8);
    let r = submit_block_center_lights(&mut selector, sphere(center), &mut lights, coeffs);
    assert_eq!(lights[0].weight, 125.0);
    assert_eq!(lights[1].weight, 50.0);
    assert_eq!(lights[2].weight, 0.0, "原位点光跳过不写 weight");
    assert_eq!(lights[3].weight, 7.25);
    assert_eq!(lights[4].weight, 0.0, "禁用灯不写 weight");
    assert_eq!(r.selected_indices, vec![1, 0, 3]);
    assert_eq!(
        r.upload_actions[..3],
        [
            SlotApply::SetLight { slot: 0, light: 1 },
            SlotApply::SetLight { slot: 1, light: 0 },
            SlotApply::SetLight { slot: 2, light: 3 },
        ]
    );
    assert_disabled_from(&r.upload_actions, 3);
}

#[test]
fn over_eight_candidates_upload_eight_slots_and_cap_uses_min_cap_k() {
    let center = [1280.0, 2304.0, 100.0];
    let mut lights: Vec<CgxuLight> = (1..=10)
        .map(|i| point(center, 0.0, (i as f32) * 10.0))
        .collect();
    let coeffs = AttenCoeffs { a: 0.5, b: 0.25 };

    // cap=8, k=10 ⇒ n=min(8,10)=8，权重降序取前 8。
    let mut selector = LightCellSelector::new(0.0, TILE_SCALE_E0235, 8);
    let r = submit_block_center_lights(&mut selector, sphere(center), &mut lights, coeffs);
    assert_eq!(r.selected_indices, vec![9, 8, 7, 6, 5, 4, 3, 2]);
    assert_eq!(r.upload_actions.len(), 8);
    assert!(
        r.upload_actions
            .iter()
            .all(|a| matches!(a, SlotApply::SetLight { .. })),
        "k>=8 时 8 槽全为 SetLight"
    );
    for (slot, &light) in r.selected_indices.iter().enumerate() {
        assert_eq!(
            r.upload_actions[slot],
            SlotApply::SetLight { slot, light }
        );
    }

    // cap=4, k=10 ⇒ n=min(4,10)=4（E-0304 ㉓；非旧读数 cap-1=3），余 4 槽补零。
    let mut lights_low: Vec<CgxuLight> = (1..=10)
        .map(|i| point(center, 0.0, (i as f32) * 10.0))
        .collect();
    let mut selector = LightCellSelector::new(0.0, TILE_SCALE_E0235, 4);
    let r = submit_block_center_lights(&mut selector, sphere(center), &mut lights_low, coeffs);
    assert_eq!(r.selected_indices, vec![9, 8, 7, 6]);
    assert_eq!(r.upload_actions[0], SlotApply::SetLight { slot: 0, light: 9 });
    assert_eq!(r.upload_actions[3], SlotApply::SetLight { slot: 3, light: 6 });
    assert_disabled_from(&r.upload_actions, 4);
}

#[test]
fn adjacent_block_light_set_changes_and_cell_cache_reuses_same_block() {
    let coeffs = AttenCoeffs { a: 0.1, b: 0.5 };
    let mut lights = vec![
        point([100.0, 100.0, 0.0], 0.0, 100.0),   // 块 A 近灯
        point([1200.0, 1200.0, 0.0], 0.0, 80.0),  // 块 B 近灯
    ];
    // 上限设置 1 ⇒ cap=min(req=8,1)=1，最近块切换会改变选灯集合。
    let mut selector = LightCellSelector::new(0.0, TILE_SCALE_E0235, 1);
    let block_a = sphere([100.0, 100.0, 0.0]);
    let block_b = sphere([1200.0, 1200.0, 0.0]);

    let ra = submit_block_center_lights(&mut selector, block_a, &mut lights, coeffs);
    assert_eq!(ra.key, 0);
    assert_eq!(ra.selected_indices, vec![0]);
    assert_eq!(ra.upload_actions[0], SlotApply::SetLight { slot: 0, light: 0 });
    assert_disabled_from(&ra.upload_actions, 1);

    let rb = submit_block_center_lights(&mut selector, block_b, &mut lights, coeffs);
    assert_eq!(rb.key, (1u32 << 16) | 1);
    assert_ne!(rb.key, ra.key);
    assert!(!rb.short_circuited);
    assert_eq!(rb.selected_indices, vec![1]);
    assert_eq!(rb.upload_actions[0], SlotApply::SetLight { slot: 0, light: 1 });
    assert_disabled_from(&rb.upload_actions, 1);

    // 同帧回查块 A：格缓存命中复用选灯结果，仍走 8 槽上传（不短路）。
    let ra2 = submit_block_center_lights(&mut selector, block_a, &mut lights, coeffs);
    assert!(!ra2.short_circuited);
    assert!(ra2.cell_cache_hit);
    assert_eq!(ra2.selected_indices, vec![0]);
    assert_eq!(ra2.upload_actions[0], SlotApply::SetLight { slot: 0, light: 0 });
    assert_disabled_from(&ra2.upload_actions, 1);
}

#[test]
fn terrain_blend_plan_and_alpha_boundary_match_e0300_e0234() {
    let plan = GeosetBlendPlan::e0300_o();
    assert_eq!(plan.fmt0, BlendModeE0234::Opaque);
    assert_eq!(plan.fmt2, BlendModeE0234::Alpha);
    assert!(!plan.is_opaque());

    // fmt=2：SRC_ALPHA / ONE_MINUS_SRC_ALPHA + GEQUAL(ALPHAREF[2]/255=4/255)
    assert_eq!(blend_src(2), Some(0x302));
    assert_eq!(blend_dst(2), Some(0x303));
    assert_eq!(alpha_ref(2), Some(4));
    assert_eq!(alpha_ref_e0234(2), Ok(4));

    // GPU 片元阈值位型 0x3c80_8081（4/255），α=3/255 被丢弃、α=4/255 过阈。
    let threshold = f32::from_bits(0x3c80_8081);
    assert_eq!((4.0f32 / 255.0).to_bits(), 0x3c80_8081);
    assert!(3.0f32 / 255.0 < threshold);
    assert!(4.0f32 / 255.0 >= threshold);
}
