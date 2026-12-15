//! W13 世界渲染消费刀验收（E-0300 增补十一 F 节 1–5；w44⑫；纯消费零 REA job）。
//!
//! 证据契约＝`docs/evidence/e0300.md` 增补十一 A–G 节；预期值全部由
//! `evidence/parsers/e0300-w12-models.py` 经 `.local/w13/gen_vectors.py` 机械生成至
//! [`vectors`]，并逐行交叉核对 `evidence/summaries/e0300-w12-zbounds-predicates.txt`
//! （Game.dll 真字节 uc_emu32 对拍 PASS=42/FAIL=0，sha256 `56df3e65…6e5d`），零手抄。
//!
//! 验收面：
//! 1. Q1 块 z 界／AABB／包围球（`V1..V6` 6 组逐位对拍）；
//! 2. Q2 特殊格四路真算（6 定点支）＋`corner_is_high` `(1,1)` 反例（W12-2）＋625 随机格全链对拍；
//! 3. Q3 `DeviceState::fresh()` 上电初值与五步差量链＋`bit5` 差量门（W12-4）＋`0xa0` 首建/克隆两态与六类归属；
//! 4. Q4/Q5 `Water.slk`→`WaterLevelInfo` 映射向量与真档解析＋`BLEND`/`ALPHAREF` 6 项表界；
//! 5. `GEOSET_UNSUPPORTED` 11→9 销案与改述断言。

#[path = "render_terrain_w13_e0300/vectors.rs"]
mod vectors;

use std::path::Path;

use war3::assetflow::AssetFlow;
use war3::render::device::{BLEND_DST_E0234, BLEND_SRC_E0234};
use war3::render::terrain_block_bounds::{
    block_aabb, block_sphere, block_z_bounds, decode_water_raw_z, water_height_if_above,
    AABB_XY_PAD, BLOCK_EXTENT, FN_BLOCK_AABB, FN_BLOCK_SPHERE, FN_BLOCK_Z_BOUNDS,
    FN_WATER_HEIGHT_CHECK, HALF_BLOCK_EXTENT, WATER_FLAG_BIT, WATER_Z_OFFSET,
};
use war3::render::terrain_cliff_fallback::{
    FallbackRegistry, CLASS_MARKER_2, CLASS_MARKER_3, CLASS_MARKER_5, CLASS_SELECTION_CIRCLE,
    CLASS_SHADOW, CLASS_UBERSPLAT, CLONE_FLAGS, CREATE_FLAGS, FN_CREATE_SLOT, FN_GHOST_CLONE_VT24,
    FN_UBERSPLAT_CREATE, FN_UNIT_ASSIGN_UBERSPLAT, SLOT_ACTIVE, SLOT_MARKED, SLOT_SHOWN,
};
use war3::render::terrain_cliff_glstate::{
    alpha_ref, blend_calls, blend_dst, blend_src, fallback_class, DeviceState, GlCall,
    ALPHAREF_TABLE, BASE_INIT, BLEND_DST_TABLE, BLEND_MODE_COUNT, BLEND_SRC_TABLE, BLEND_TABLE,
    DEPTH_MASK_INIT, FN_BASE_CTOR, FN_GL_CTOR, FN_GL_REPLAY, FN_STATE_BLOCK_CTOR,
    FN_STATE_BLOCK_ZERO, GL_ALWAYS, GL_BACK, GL_CULL_FACE, GL_FOG, GL_FRONT, GL_LEQUAL,
    GL_LIGHTING, SHADOW_BASE_INIT,
};
use war3::render::terrain_cliff_model::TextureKey;
use war3::render::terrain_cliff_shadow::{
    cell_chars4, cell_has_layer_diff, cell_has_ramp_corner, cell_is_ramp_match,
    cell_ramp_upper_match, special_cell, FN_CELL_CHARS4, FN_CLIFF_LAYER_DIFF, FN_RAMP_UPPER_MATCH,
    FN_SPECIAL_CELL, FN_SPECIAL_DEPTH, FN_SPECIAL_DEPTH_TRUE, RAMP_LOWER_16, RAMP_TABLE_VA,
    RAMP_UPPER_16,
};
use war3::render::terrain_geoset::{GeosetUnsupported, GEOSET_UNSUPPORTED};
use war3::render::terrain_normal::{corner_is_high, CornerRecordLoad};
use war3::render::terrain_water_table::{
    has_water_corners, pack_fourcc_le, water_alpha_to_blend, water_id_for_tileset,
    water_lighting_to_state, ShoreWaveFlags, WaterLevelInfo, WaterSlkRow, WaterSlkTable,
    FN_FOURCC_LE, FN_SET_CLIFF_SHORE_WAVES, FN_SET_ROLLING_SHORE_WAVES, FN_SET_WAVES_ENABLED,
    FN_WATER_ALPHA_TO_BLEND, FN_WATER_ARRAY_GROW, FN_WATER_ARRAY_RESIZE, FN_WATER_DB_CTOR,
    FN_WATER_DB_GET_ROW, FN_WATER_DB_ROW_CTOR, FN_WATER_ELEM_CTOR, FN_WATER_ID_FOR_TILESET,
    FN_WATER_LAYER_INIT, FN_WATER_POPULATE, FN_WATER_RENDER_CALLBACK, FN_WATER_RENDER_SUBMIT,
    FN_WATER_RING_DRAW, WATER_DB_COLUMN_COUNT, WATER_FALLBACK_SOLID_COLOR, WATER_LEVEL_INFO_STRIDE,
    WATER_SLK_PATH, WATER_SORT_PRIORITY,
};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const CASCADE: [&str; 4] = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"];

fn to_records(raw: &[vectors::RawCorner]) -> Vec<CornerRecordLoad> {
    raw.iter()
        .map(|r| CornerRecordLoad {
            rec0: r.rec0,
            rec1: r.rec1,
            byte8: 0,
            byte9: 0,
            byte10: r.byte10,
            flags12: r.flags12,
        })
        .collect()
}

// ── 1. Q1 块 z 界／AABB／包围球（V1..V6 逐位对拍） ──

#[test]
fn q1_block_zbounds_aabb_sphere_6_vectors() {
    assert_eq!(FN_BLOCK_Z_BOUNDS, 0x6f71_f370);
    assert_eq!(FN_BLOCK_AABB, 0x6f72_6430);
    assert_eq!(FN_BLOCK_SPHERE, 0x6f72_6500);
    assert_eq!(FN_WATER_HEIGHT_CHECK, 0x6f72_e430);
    assert_eq!(HALF_BLOCK_EXTENT.to_bits(), 0x4380_0000);
    assert_eq!(BLOCK_EXTENT.to_bits(), 0x4400_0000);
    assert_eq!(AABB_XY_PAD.to_bits(), 0x4300_0000);
    assert_eq!(WATER_Z_OFFSET.to_bits(), 0x45c0_0000);
    assert_eq!(WATER_FLAG_BIT, 0x10);

    for case in vectors::Q1_CASES {
        let recs = to_records(case.grid);
        let lh = f32::from_bits(case.layer0_height_bits);
        let hmin0 = f32::from_bits(case.host_zmin0_bits);
        let hmax0 = f32::from_bits(case.host_zmax0_bits);
        let ox = f32::from_bits(case.ox_bits);
        let oy = f32::from_bits(case.oy_bits);

        let zb = block_z_bounds(
            &recs,
            case.w,
            case.h,
            case.bcol,
            case.brow,
            15,
            case.water_count,
            lh,
            hmin0,
            hmax0,
        );
        assert_eq!(zb.z_min.to_bits(), case.want_zmin, "{} +0x40", case.name);
        assert_eq!(zb.z_max.to_bits(), case.want_zmax, "{} +0x44", case.name);
        assert_eq!(
            zb.sphere_radius.to_bits(),
            case.want_rad,
            "{} +0x48",
            case.name
        );
        assert_eq!(
            zb.host_z_min.to_bits(),
            case.want_hmin,
            "{} host+0xd4",
            case.name
        );
        assert_eq!(
            zb.host_z_max.to_bits(),
            case.want_hmax,
            "{} host+0xd8",
            case.name
        );

        let aabb = block_aabb([ox, oy], zb.z_min, zb.z_max);
        assert_eq!(
            aabb.min.map(f32::to_bits),
            case.want_aabb_min,
            "{} AABB min",
            case.name
        );
        assert_eq!(
            aabb.max.map(f32::to_bits),
            case.want_aabb_max,
            "{} AABB max",
            case.name
        );

        let sph = block_sphere([ox, oy], zb.z_min, zb.z_max, zb.sphere_radius);
        assert_eq!(
            sph.center.map(f32::to_bits),
            case.want_sph_center,
            "{} sphere center",
            case.name
        );
        assert_eq!(
            sph.radius.to_bits(),
            case.want_sph_rad,
            "{} sphere radius",
            case.name
        );
    }

    // decode_water_raw_z 与 water_height_if_above 边界门检查。
    let dry = CornerRecordLoad {
        rec0: 0x2000,
        rec1: 0,
        byte8: 0,
        byte9: 0,
        byte10: 2,
        flags12: 0,
    };
    assert_eq!(decode_water_raw_z(0), -2048.0);
    assert_eq!(water_height_if_above(&dry, 0.0, 1, 0.0), None);
}

// ── 2. Q2 特殊格四路真算＋corner_is_high 反例＋625 格全链对拍 ──

#[test]
fn q2_special_cell_fixed_counterexample_and_625_random() {
    assert_eq!(FN_SPECIAL_CELL, 0x6f72_d060);
    assert_eq!(FN_SPECIAL_DEPTH, 0x6f72_e020);
    assert_eq!(FN_SPECIAL_DEPTH_TRUE, 0x6f73_2f20);
    assert_eq!(FN_CLIFF_LAYER_DIFF, 0x6f72_cf30);
    assert_eq!(FN_CELL_CHARS4, 0x6f72_6e20);
    assert_eq!(FN_RAMP_UPPER_MATCH, 0x6f73_3040);
    assert_eq!(RAMP_TABLE_VA, 0x6fa5_8408);
    assert_eq!(RAMP_UPPER_16.len(), 16);
    assert_eq!(RAMP_LOWER_16.len(), 16);
    assert_eq!(RAMP_UPPER_16[0], *b"HRAA");
    assert_eq!(RAMP_UPPER_16[15], *b"RABH");
    assert_eq!(RAMP_LOWER_16[0], *b"RLAA");
    assert_eq!(RAMP_LOWER_16[7], *b"LAAR");

    // 6 定点支全覆盖。
    for case in vectors::Q2_FIXED_CASES {
        let recs = to_records(case.grid);
        let stride = case.w as usize + 1;
        assert_eq!(
            cell_chars4(&recs, stride, case.col, case.row, 15),
            case.chars4,
            "{} chars4",
            case.label
        );
        assert_eq!(
            cell_has_ramp_corner(&recs, stride, case.col, case.row, 15),
            case.e020,
            "{} e020",
            case.label
        );
        assert_eq!(
            cell_ramp_upper_match(&recs, stride, case.col, case.row, 15),
            case.f3040,
            "{} 3040",
            case.label
        );
        assert_eq!(
            cell_is_ramp_match(&recs, stride, case.col, case.row, 15),
            case.f2f20,
            "{} 2f20",
            case.label
        );
        assert_eq!(
            cell_has_layer_diff(&recs, stride, case.col, case.row),
            case.cf30,
            "{} cf30",
            case.label
        );
        assert_eq!(
            special_cell(&recs, stride, case.col, case.row, 15),
            case.d060,
            "{} d060",
            case.label
        );
    }

    // W12-2 勘误反例 (1,1)：(1,1) 层 3+cliff、(2,2) 层 2+cliff、其余层 3 无 cliff；
    // 旧 1-角/格仅查 4 个邻格的左上角 {(1,1),(0,1),(1,0),(0,0)} 漏看 (2,2) 误返 false；
    // 真字节 FUN_6f72d1d0 查每邻格全部 4 角，在邻格 (1,1) 见到 (2,2) 层 2 => min=2 != max=3 => true。
    let mut ce = Vec::with_capacity(25);
    for r in 0..5usize {
        for c in 0..5usize {
            let (lv, flg) = if c == 1 && r == 1 {
                (3u8, 2u16)
            } else if c == 2 && r == 2 {
                (2u8, 2u16)
            } else {
                (3u8, 0u16)
            };
            ce.push(CornerRecordLoad {
                rec0: 0x2000,
                rec1: 0,
                byte8: 0,
                byte9: 0,
                byte10: lv,
                flags12: flg,
            });
        }
    }
    assert!(
        corner_is_high(&ce, 5, 1, 1, 15),
        "W12-2 反例 (1,1) 真字节 FUN_6f72d1d0=1"
    );

    // 625 随机格全链对拍（25×25，seed=0x20261201）。
    assert_eq!(vectors::Q2_RAND_GRIDS.len(), 25);
    assert_eq!(vectors::Q2_RAND_OLD_1CORNER_DIFFS, 134);
    for (gi, (corners, expected)) in vectors::Q2_RAND_GRIDS.iter().enumerate() {
        let recs: Vec<CornerRecordLoad> = corners
            .iter()
            .map(|&(byte10, flags12)| CornerRecordLoad {
                rec0: 0x2000,
                rec1: 0,
                byte8: 0,
                byte9: 0,
                byte10,
                flags12,
            })
            .collect();
        for r in 0..5usize {
            for c in 0..5usize {
                let (want_d060, want_hi) = expected[r * 5 + c];
                assert_eq!(
                    corner_is_high(&recs, 6, c, r, 15),
                    want_hi,
                    "grid {gi} ({c},{r}) corner_is_high"
                );
                assert_eq!(
                    special_cell(&recs, 6, c as u32, r as u32, 15),
                    want_d060,
                    "grid {gi} ({c},{r}) special_cell"
                );
            }
        }
    }
}

// ── 3. Q3 设备态上电初值、bit5 差量门与 0xa0 首建/克隆两态 ──

#[test]
fn q3_device_state_power_on_five_step_and_bit5() {
    assert_eq!(FN_GL_CTOR, 0x6f0e_8630);
    assert_eq!(FN_BASE_CTOR, 0x6f0e_3ee0);
    assert_eq!(FN_STATE_BLOCK_CTOR, 0x6f0e_4520);
    assert_eq!(FN_STATE_BLOCK_ZERO, 0x6f0e_44a0);
    assert_eq!(FN_GL_REPLAY, 0x6f0e_a500);
    assert_eq!(BASE_INIT, 0x7f);
    assert_eq!(SHADOW_BASE_INIT, 0x7f);
    assert!(DEPTH_MASK_INIT);

    // FUN_6f0ea500 建上下文重放：把 (0x7f, 0) 六位全量送进 GL。
    let replay = DeviceState::initial_replay_calls();
    assert_eq!(
        replay,
        [
            GlCall::Enable(GL_LIGHTING),
            GlCall::Enable(GL_FOG),
            GlCall::DepthFunc(GL_LEQUAL),
            GlCall::DepthMask(true),
            GlCall::Enable(GL_CULL_FACE),
            GlCall::DrawBuffer(GL_BACK),
        ]
    );

    // 摘要三节五步链：fresh(0x7f,0,0x7f,0,dm=1) → 0 → 0x8 → 0x9 → 0xd → 0。
    let mut st = DeviceState::fresh();
    assert_eq!(
        (
            st.base,
            st.record,
            st.shadow_base,
            st.shadow_record,
            st.depth_mask
        ),
        (0x7f, 0, 0x7f, 0, true)
    );
    assert!(st.at_rest());

    assert_eq!(st.apply_record(0x0), Vec::<GlCall>::new());
    assert_eq!(
        (st.shadow_base, st.shadow_record, st.depth_mask),
        (0x7f, 0x0, true)
    );

    assert_eq!(st.apply_record(0x8), [GlCall::DepthMask(false)]);
    assert_eq!(
        (st.shadow_base, st.shadow_record, st.depth_mask),
        (0x7f, 0x8, false)
    );

    assert_eq!(st.apply_record(0x9), [GlCall::Disable(GL_LIGHTING)]);
    assert_eq!(
        (st.shadow_base, st.shadow_record, st.depth_mask),
        (0x7f, 0x9, false)
    );

    assert_eq!(st.apply_record(0xd), [GlCall::DepthFunc(GL_ALWAYS)]);
    assert_eq!(
        (st.shadow_base, st.shadow_record, st.depth_mask),
        (0x7f, 0xd, false)
    );

    assert_eq!(
        st.apply_record(0x0),
        [
            GlCall::Enable(GL_LIGHTING),
            GlCall::DepthFunc(GL_LEQUAL),
            GlCall::DepthMask(true),
        ]
    );
    assert_eq!(
        (st.shadow_base, st.shadow_record, st.depth_mask),
        (0x7f, 0x0, true)
    );

    // W12-4 bit5 (glDrawBuffer) 差量门传 record=0, recordShadow=0：
    // 仅置 record bit5 (0x20) 不触发 glDrawBuffer；修改 base bit5 才触发 GL_FRONT / GL_BACK。
    let mut st_b5 = DeviceState::fresh();
    assert_eq!(
        st_b5.apply_record(0x20),
        Vec::<GlCall>::new(),
        "bit5 差量门忽略 record bit5"
    );
    st_b5.base = 0x5f; // 清 base bit5
    assert_eq!(st_b5.apply(), [GlCall::DrawBuffer(GL_FRONT)]);
    st_b5.base = 0x7f; // 恢复 base bit5（同时 record 仍含 0x20）
    assert_eq!(st_b5.apply(), [GlCall::DrawBuffer(GL_BACK)]);
}

#[test]
fn q3_fallback_first_create_clone_and_six_classes() {
    assert_eq!(FN_CREATE_SLOT, 0x6f71_3250);
    assert_eq!(FN_UNIT_ASSIGN_UBERSPLAT, 0x6f65_a0f0);
    assert_eq!(FN_UBERSPLAT_CREATE, 0x6f72_90b0);
    assert_eq!(FN_GHOST_CLONE_VT24, 0x6f6b_d110);
    // SPLAT-W 改锚（依据＝增补（SPLAT-EV）A 节③–⑥＋V7 位级）：建站终态 flags=0xb
    // （1|2|8——ctor 2→装纹理|1→位置 setter|8），旧读法「首建 0x3」勘正。
    assert_eq!(CREATE_FLAGS, SLOT_ACTIVE | SLOT_SHOWN | SLOT_MARKED);
    assert_eq!(CREATE_FLAGS, 0xb);
    assert_eq!(CLONE_FLAGS, SLOT_ACTIVE | SLOT_MARKED);
    assert_eq!(CLONE_FLAGS, 0x9);

    // 六类归属总表（W12-4：class 0=影 state 0x9, class 4=UberSplat state 0x8）。
    assert_eq!(CLASS_SHADOW, 0);
    assert_eq!(CLASS_SELECTION_CIRCLE, 1);
    assert_eq!(CLASS_MARKER_2, 2);
    assert_eq!(CLASS_MARKER_3, 3);
    assert_eq!(CLASS_UBERSPLAT, 4);
    assert_eq!(CLASS_MARKER_5, 5);
    assert_eq!(fallback_class(CLASS_SHADOW, 0).unwrap().state, 0x9);
    assert_eq!(
        fallback_class(CLASS_SELECTION_CIRCLE, 0).unwrap().state,
        0x9
    );
    assert_eq!(fallback_class(CLASS_MARKER_2, 0).unwrap().state, 0xd);
    assert_eq!(fallback_class(CLASS_MARKER_3, 0).unwrap().state, 0xd);
    assert_eq!(fallback_class(CLASS_UBERSPLAT, 0).unwrap().state, 0x8);
    assert_eq!(fallback_class(CLASS_MARKER_5, 0).unwrap().state, 0xd);

    // 摘要 Q3b-E1（SPLAT-W 改锚，依据＝增补（SPLAT-EV）A 节＋V7/V11 位级）：
    // 首建 FUN_6f713250(imageType=4) -> slot0 (cls=4, flg=0xb〔1|2|8〕) →
    // 克隆 FUN_6f721e40(slot0) -> slot1 (cls=4, flg=0xb〔0xb|9〕), count=2。
    // 建站签名按 A 节五栈参（file/&size/&origin/&pos/imageType）重构，
    // 纹理安装以显式输入闭包承载（旧形参 vertex_count/index_count/constant_color
    // 是旧消费域模型的派生输入，索引数等现由索引体 FUN_6f7176c0 生成）。
    let mut reg = FallbackRegistry::new();
    let tex0 = TextureKey::Path("Splats\\Test.blp".to_string());
    let tex1 = TextureKey::Resolved("Splats\\Test.blp#clone".to_string());
    let mut install = |file: &str, _image_type: u32| -> Option<TextureKey> {
        Some(TextureKey::Path(file.to_string()))
    };
    let s0 = reg.create_slot(
        CLASS_UBERSPLAT,
        "Splats\\Test.blp",
        [64.0, 64.0],
        [32.0, 32.0],
        [0.0, 0.0, 0.0],
        &mut install,
    );
    assert_eq!(s0, Some(0));
    let slot0 = reg.slot(0).unwrap();
    assert_eq!((slot0.class, slot0.flags), (CLASS_UBERSPLAT, 0xb));
    assert_eq!(slot0.texture, Some(tex0));

    let s1 = reg.clone_slot(0, tex1.clone()).expect("克隆槽 0");
    assert_eq!(s1, 1);
    let slot1 = reg.slot(1).unwrap();
    assert_eq!((slot1.class, slot1.flags), (CLASS_UBERSPLAT, 0xb));
    assert_eq!(slot1.texture, Some(tex1));
    assert_eq!(reg.count(), 2);
}

// ── 4. Q4/Q5 水层表装载映射＋BLEND/ALPHAREF 6 项收紧 ──

#[test]
fn q4_water_table_mapping_and_real_slk() {
    assert_eq!(FN_WATER_LAYER_INIT, 0x6f72_b160);
    assert_eq!(FN_WATER_ARRAY_GROW, 0x6f73_bc40);
    assert_eq!(FN_WATER_ARRAY_RESIZE, 0x6f73_5030);
    assert_eq!(FN_WATER_ELEM_CTOR, 0x6f70_e1a0);
    assert_eq!(FN_WATER_ID_FOR_TILESET, 0x6f74_3ec0);
    assert_eq!(FN_WATER_DB_GET_ROW, 0x6f72_7df0);
    assert_eq!(FN_WATER_DB_ROW_CTOR, 0x6f71_9230);
    assert_eq!(FN_WATER_DB_CTOR, 0x6f6c_0810);
    assert_eq!(FN_WATER_ALPHA_TO_BLEND, 0x6f6c_6130);
    assert_eq!(FN_FOURCC_LE, 0x6f6c_8d20);
    assert_eq!(FN_WATER_POPULATE, 0x6f74_3420);
    assert_eq!(FN_WATER_RENDER_SUBMIT, 0x6f71_4040);
    assert_eq!(FN_WATER_RENDER_CALLBACK, 0x6f74_3b20);
    assert_eq!(FN_WATER_RING_DRAW, 0x6f73_7960);
    assert_eq!(FN_SET_WAVES_ENABLED, 0x6f72_2210);
    assert_eq!(FN_SET_CLIFF_SHORE_WAVES, 0x6f72_2100);
    assert_eq!(FN_SET_ROLLING_SHORE_WAVES, 0x6f72_21e0);
    assert_eq!(WATER_SLK_PATH, "TerrainArt\\Water.slk");
    assert_eq!(WATER_LEVEL_INFO_STRIDE, 0x17c);
    assert_eq!(WATER_FALLBACK_SOLID_COLOR, 0x4000_00c0);
    assert_eq!(WATER_SORT_PRIORITY, -100);
    assert_eq!(WATER_DB_COLUMN_COUNT, 49);

    // FUN_6f6c6130 alphaMode 0..=7。
    for (am, &want) in vectors::WATER_ALPHA_TO_BLEND.iter().enumerate() {
        assert_eq!(water_alpha_to_blend(am as u32), want, "alphaMode={am}");
    }
    assert_eq!(water_lighting_to_state(1), 8);
    assert_eq!(water_lighting_to_state(2), 8);
    assert_eq!(water_lighting_to_state(0), 9);

    // W12-5 little-endian 4CC (FUN_6f6c8d20 / FUN_6f743ec0)。
    assert_eq!(pack_fourcc_le(*b"LSha"), 0x6168_534c);
    for &(tc, mode, want_id) in vectors::WATER_4CC_VECTORS {
        assert_eq!(water_id_for_tileset(tc, mode), want_id);
    }

    // ctx+0x964/968/96c 岸波旗（w3i_flags bit11 / bit12）。
    let f0 = ShoreWaveFlags::from_w3i_flags(0);
    assert_eq!(
        (
            f0.waves_enabled,
            f0.cliff_shore_waves,
            f0.rolling_shore_waves
        ),
        (true, false, false)
    );
    let f1 = ShoreWaveFlags::from_w3i_flags(1 << 11);
    assert_eq!(
        (
            f1.waves_enabled,
            f1.cliff_shore_waves,
            f1.rolling_shore_waves
        ),
        (true, true, false)
    );
    let f2 = ShoreWaveFlags::from_w3i_flags((1 << 11) | (1 << 12));
    assert_eq!(
        (
            f2.waves_enabled,
            f2.cliff_shore_waves,
            f2.rolling_shore_waves
        ),
        (true, true, true)
    );

    // FUN_6f743420 两组逐位对拍向量（摘要四节）。
    for case in vectors::WATER_POP_CASES {
        let row = WaterSlkRow {
            water_id: *b"LSha",
            height: f32::from_bits(case.height_slk_bits),
            tex_file: "ReplaceableTextures\\Water\\W".to_string(),
            num_tex: case.num_tex,
            tex_rate: 20.0,
            tex_offset: 1,
            alpha_mode: case.alpha_mode_raw,
            lighting: case.lighting,
            cells: case.cells,
            min_xyz: [-10.0, -20.0, -5.0],
            max_xyz: [10.0, 20.0, 5.0],
            rate_xyz: [4.0, 8.0, 2.0],
            // 存量红补齐（TERRAIN-WATER-TABLE-W 2026-12-16）：s/d 四色列＝747180ef
            // 引入、rev 旗＝598019ff(R319) 引入后本套件未跟进；两域不参与本组
            // FUN_6f743420 断言（WaterLevelInfo::from_row 不读），rev 取语料全行值
            // 1（AUDIO-EV23⑤）、四色显式 0。
            rev_x: true,
            rev_y: true,
            s_min_argb: 0,
            s_max_argb: 0,
            d_min_argb: 0,
            d_max_argb: 0,
        };
        let info = WaterLevelInfo::from_row(&row);
        assert_eq!(info.height_world.to_bits(), case.want_height_world_bits);
        assert_eq!(info.cells, case.cells);
        assert_eq!(info.num_tex, case.num_tex);
        assert_eq!(info.blend_mode, case.want_blend);
        assert_eq!(info.record_mask, case.want_state);
        assert_eq!(info.min_xyz.map(f32::to_bits), case.want_min_xyz);
        assert_eq!(info.max_xyz.map(f32::to_bits), case.want_max_xyz);
        assert_eq!(info.rate_xyz.map(f32::to_bits), case.want_rate_xyz);
        assert_eq!(info.texture_names.len(), case.num_tex as usize);
        assert_eq!(info.texture_names[0], "ReplaceableTextures\\Water\\W00");
        assert_eq!(
            info.texture_names[case.num_tex as usize - 1],
            format!("ReplaceableTextures\\Water\\W{:02}", case.num_tex - 1)
        );
    }

    // has_water_corners (FUN_6f72b160)。
    let dry = CornerRecordLoad {
        rec0: 0,
        rec1: 0,
        byte8: 0,
        byte9: 0,
        byte10: 0,
        flags12: 0,
    };
    let wet = CornerRecordLoad {
        flags12: 0x10,
        ..dry
    };
    assert!(!has_water_corners(&[dry, dry]));
    assert!(has_water_corners(&[dry, wet]));

    // 真档语料 TerrainArt\Water.slk 装载映射验收（缺语料时 skip）。
    let mpq_paths: Vec<_> = CASCADE.iter().map(|n| Path::new(CORPUS).join(n)).collect();
    if mpq_paths.iter().any(|p| !p.exists()) {
        eprintln!("SKIP_ENV: 缺基准 MPQ 级联，跳过 Water.slk 真档测试");
        return;
    }
    let mut flow = AssetFlow::open(&mpq_paths).expect("打开 MPQ 级联");
    let raw = flow.read_asset(WATER_SLK_PATH).expect("读取 Water.slk");
    let table = WaterSlkTable::parse(&raw).expect("解析 Water.slk");
    assert!(!table.is_empty(), "Water.slk 非空");
    // LSha / ZSha 真档存在，且未知 tileset '?' 按 FUN_6f743ec0 回落 'L'。
    let l_sha = table.lookup_with_fallback(b'L', 1).expect("LSha");
    assert_eq!(l_sha.water_id, *b"LSha");
    let fb = table.lookup_with_fallback(b'?', 1).expect("fallback LSha");
    assert_eq!(fb.water_id, *b"LSha");
    let info = WaterLevelInfo::from_row(l_sha);
    assert!(info.blend_mode < BLEND_MODE_COUNT as u32);
    assert!(info.record_mask == 8 || info.record_mask == 9);
    assert_eq!(info.texture_names.len(), info.num_tex as usize);
    // 所有行映射出的 blend_mode 均落入 6 档合法域 0..=5。
    for row in table.rows() {
        let wi = WaterLevelInfo::from_row(row);
        assert!(
            wi.blend_mode < BLEND_MODE_COUNT as u32,
            "{:?} blend_mode={} 越 6 档界",
            std::str::from_utf8(&row.water_id),
            wi.blend_mode
        );
        assert!(wi.record_mask == 8 || wi.record_mask == 9);
    }
}

#[test]
fn q5_blend_and_alpharef_tightened_to_6_entries() {
    assert_eq!(BLEND_MODE_COUNT, 6);
    assert_eq!(BLEND_SRC_TABLE, vectors::BLEND_SRC_6);
    assert_eq!(BLEND_DST_TABLE, vectors::BLEND_DST_6);
    assert_eq!(ALPHAREF_TABLE, vectors::ALPHAREF_6);
    // 与 device/submitband.rs E-0234 6 档表逐值一致。
    assert_eq!(BLEND_SRC_TABLE, BLEND_SRC_E0234);
    assert_eq!(BLEND_DST_TABLE, BLEND_DST_E0234);
    assert_eq!(BLEND_TABLE.len(), 6);
    for mode in 0..6u32 {
        assert_eq!(
            BLEND_TABLE[mode as usize],
            (
                BLEND_SRC_TABLE[mode as usize],
                BLEND_DST_TABLE[mode as usize]
            )
        );
        assert_eq!(blend_src(mode), Some(vectors::BLEND_SRC_6[mode as usize]));
        assert_eq!(blend_dst(mode), Some(vectors::BLEND_DST_6[mode as usize]));
        assert_eq!(alpha_ref(mode), Some(vectors::ALPHAREF_6[mode as usize]));
    }
    // mode >= 6（原版越界读 FOG_MODE / 全局色深 0x20）全部返回 None / 空调用。
    for oob in [6u32, 7, 8, 99] {
        assert_eq!(blend_src(oob), None, "mode={oob}");
        assert_eq!(blend_dst(oob), None, "mode={oob}");
        assert_eq!(alpha_ref(oob), None, "mode={oob}");
        assert!(blend_calls(oob).is_empty(), "mode={oob}");
    }
}

// ── 5. F.5 注册表同步（11 → 9；后由 W14/W15 E-0300 增补十二 D 销案 LayerRingBand → 8） ──

#[test]
fn f5_geoset_unsupported_registry_11_to_9() {
    // 依据 W15 销案 LayerRingBand (9→8) 与 W19-W 增补十四 D 销案 ConvPath/InlineEntryBand/TileVariantFlagSource (8→5)。
    assert_eq!(GEOSET_UNSUPPORTED.len(), 5);
    // 销案：BindBlockB08、LayerTableLoad（W13）与 LayerRingBand（W15）不再在册。
    for gone in [
        "6f0c44a0",
        "余=+0x154/+0x158 装载写方",
        "余水体每块网格几何",
    ] {
        assert!(
            !GEOSET_UNSUPPORTED
                .iter()
                .any(|v| v.evidence().contains(gone)),
            "已销案项残留：{gone}"
        );
    }
    // 改述：ShadowProjection 同步 W10/W11（静态 GL 站已落码闭合、残余仅 J6 他机像素）。
    let sp = GeosetUnsupported::ShadowProjection.evidence();
    assert!(
        sp.contains("GL 站")
            && sp.contains("J6")
            && !sp.contains("设备状态（混合、纹理环境、深度）未取证"),
        "ShadowProjection 文案须同步：{sp}"
    );
    // 维持剩余 5 项运行期/非静态边界在册。
    for keep in [
        GeosetUnsupported::NoGroundGateWriter,
        GeosetUnsupported::UvParamRuntime,
        GeosetUnsupported::SortedListPath,
        GeosetUnsupported::ShadowProjection,
        GeosetUnsupported::VisibilityOrder,
    ] {
        assert!(GEOSET_UNSUPPORTED.contains(&keep), "{keep:?}");
        assert!(!keep.evidence().is_empty());
    }
}
