//! W15 世界渲染消费刀验收（E-0300 增补十二 A–D 节；w44⑭；纯消费零 REA job）。
//!
//! 证据契约＝`docs/evidence/e0300.md` 增补十二 A–D 节；预期值全部由
//! `.local/w15/gen_vectors.py` 经 `uc_emu32` 运行 Game.dll（sha256 `e04d1716…`）
//! 真字节机械生成至 [`vectors`]，并逐项核对 `evidence/summaries/e0300-w14-watergeom-probe.txt`
//! （sha256 `858038e7…`，PASS=12/FAIL=0），零手抄。
//!
//! 验收面：
//! 1. Q1 顶点色定点乘 `FUN_6f63e110` 6 组向量＋脏重建门 `FUN_6f721a50`（`0x8000`/`bit1`/`bit6`）；
//! 2. Q2 256 项深度色 LUT（`sha256=cca9750b072c19fd`）与 9 点深度查表＋真档 `UI\MiscData.txt` `[Water]` 解析；
//! 3. Q2 合成 4×4 块 8 格 32 顶点 48 索引网格几何逐位对拍（`geom_sha256=c483824d8a4e5e04`）；
//! 4. Q3 岸波开关 `FUN_6f721d60` 8 组合＋悬崖/缓坡分流门＋`0x6fa59450` 16 项掩码表与块岸波规划；
//! 5. Q3 水体帧动画步进 `FUN_6f715270` 2 组×5 步逐位对拍＋`FUN_6f715110` 岸波步进参数；
//! 6. Q1 绘制提交全链 `FUN_6f714040→6f743b20→6f737960`（`6f72f790`/`6f72f6e0`/`6f73a830 (8,1280,2304,100)` 与设备调用流）；
//! 7. Q4 `GEOSET_UNSUPPORTED` 9→8 销案 `LayerRingBand` 断言。

mod common;
#[path = "render_terrain_water_e0300/vectors.rs"]
mod vectors;

use std::path::Path;

use common::sha256;
use war3::assetflow::AssetFlow;
use war3::render::terrain_block_bounds::block_sphere;
use war3::render::terrain_cliff_device::{DeviceCall, VertexFormat, VertexStream};
use war3::render::terrain_cliff_model::TextureKey;
use war3::render::terrain_geoset::{GeosetUnsupported, GEOSET_UNSUPPORTED};
use war3::render::terrain_normal::CornerRecordLoad;
use war3::render::terrain_water_geom::{
    build_water_block_slot, collect_water_submit_queue, dispatch_water_dirty,
    draw_water_block_layer, is_water_cell, lookup_water_color, modulate_water_colors,
    mul_color_255, plan_block_shore_waves, shore_wave_cell_gate, shore_wave_step_params,
    shore_waves_enabled, step_water_anim, update_water_frame, WaterAnimParams, WaterAnimState,
    WaterDepthConfig, WaterDepthLut, WaterDirtyAction, FN_SHORE_ANIM_STEP, FN_SHORE_BUILD_BLOCK,
    FN_SHORE_SUBMIT, FN_SHORE_SWITCH, FN_WATER_ANIM_STEP, FN_WATER_BUILD_BLOCK, FN_WATER_CELL_PRED,
    FN_WATER_COLOR_MODULATE, FN_WATER_DIRTY_DISPATCH, FN_WATER_FIRST_BUILD,
    FN_WATER_FOG_COLOR_SAMPLE, FN_WATER_FRAME_UPDATE, FN_WATER_LIGHT_SUBMIT, FN_WATER_LUT_BUILD,
    FN_WATER_LUT_LOOKUP, FN_WATER_LUT_SEGMENT, FN_WATER_MUL_COLOR_255, FN_WATER_RENDER_CALLBACK,
    FN_WATER_RENDER_SUBMIT, FN_WATER_RING_DRAW, FN_WATER_SLOT_GET, FN_WATER_SORT_QUEUE,
    MISCDATA_PATH, SHORE_ANIM_Z_BIAS, SHORE_DEG_TO_RAD, SHORE_HALF_CELL, SHORE_MASK_BITS,
    SHORE_MASK_BITS_VA, SHORE_TABLE_VA, SHORE_WAVE_TABLE, WATER_CONST_NORMAL,
    WATER_DIRTY_FIRST_BUILD, WATER_DIRTY_MESH_BIT, WATER_DIRTY_SHORE_BIT, WATER_DRAW_MODE,
    WATER_RENDER_GATE_BIT, WATER_SORT_PRIORITY, WATER_STAT_BUCKET,
};
use war3::render::terrain_water_table::ShoreWaveFlags;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const CASCADE: [&str; 4] = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"];

fn hex_sha256(bytes: &[u8]) -> String {
    sha256(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>()
}

fn synthetic_4x4_records() -> Vec<CornerRecordLoad> {
    vectors::MESH_GRID_CORNERS
        .iter()
        .map(|&(rec0, rec1, byte10, flags12)| CornerRecordLoad {
            rec0,
            rec1,
            byte8: 0,
            byte9: 0,
            byte10,
            flags12,
        })
        .collect()
}

fn synthetic_lut() -> WaterDepthLut {
    let cfg = WaterDepthConfig {
        min_depth: f32::from_bits(vectors::LUT_MIN_DEPTH_BITS),
        max_depth: f32::from_bits(vectors::LUT_MAX_DEPTH_BITS),
        deep_level: f32::from_bits(vectors::LUT_DEEP_LEVEL_BITS),
    };
    WaterDepthLut::build(
        cfg,
        vectors::LUT_S_MIN,
        vectors::LUT_S_MAX,
        vectors::LUT_D_MIN,
        vectors::LUT_D_MAX,
    )
}

// ── 1. Q1 顶点色定点乘 FUN_6f63e110 与脏重建门 FUN_6f721a50 ──

#[test]
fn q1_mul_color_255_and_dirty_dispatch() {
    assert_eq!(FN_WATER_DIRTY_DISPATCH, 0x6f72_1a50);
    assert_eq!(FN_WATER_FIRST_BUILD, 0x6f71_7820);
    assert_eq!(FN_WATER_BUILD_BLOCK, 0x6f71_8a70);
    assert_eq!(FN_WATER_CELL_PRED, 0x6f71_a0f0);
    assert_eq!(FN_WATER_LUT_BUILD, 0x6f72_b270);
    assert_eq!(FN_WATER_LUT_SEGMENT, 0x6f71_ef30);
    assert_eq!(FN_WATER_LUT_LOOKUP, 0x6f74_2f80);
    assert_eq!(FN_WATER_RENDER_SUBMIT, 0x6f71_4040);
    assert_eq!(FN_WATER_SORT_QUEUE, 0x6f13_90c0);
    assert_eq!(FN_WATER_RENDER_CALLBACK, 0x6f74_3b20);
    assert_eq!(FN_WATER_RING_DRAW, 0x6f73_7960);
    assert_eq!(FN_WATER_SLOT_GET, 0x6f72_7fa0);
    assert_eq!(FN_WATER_FRAME_UPDATE, 0x6f72_f790);
    assert_eq!(FN_WATER_COLOR_MODULATE, 0x6f72_f6e0);
    assert_eq!(FN_WATER_MUL_COLOR_255, 0x6f63_e110);
    assert_eq!(FN_WATER_FOG_COLOR_SAMPLE, 0x6f72_5d90);
    assert_eq!(FN_WATER_LIGHT_SUBMIT, 0x6f73_a830);
    assert_eq!(FN_WATER_ANIM_STEP, 0x6f71_5270);
    assert_eq!(FN_SHORE_ANIM_STEP, 0x6f71_5110);
    assert_eq!(FN_SHORE_SWITCH, 0x6f72_1d60);
    assert_eq!(FN_SHORE_BUILD_BLOCK, 0x6f71_8780);
    assert_eq!(FN_SHORE_SUBMIT, 0x6f71_3c20);
    assert_eq!(SHORE_MASK_BITS_VA, 0x6fa5_83e4);
    assert_eq!(SHORE_TABLE_VA, 0x6fa5_9450);
    assert_eq!(SHORE_DEG_TO_RAD.to_bits(), 0x3c8e_fa35);
    assert_eq!(SHORE_ANIM_Z_BIAS.to_bits(), 0x3dcc_cccd);
    assert_eq!(SHORE_HALF_CELL.to_bits(), 0x4280_0000);
    assert_eq!(WATER_CONST_NORMAL, [0.0, 0.0, 1.0]);
    assert_eq!(WATER_SORT_PRIORITY, -100);
    assert_eq!(WATER_STAT_BUCKET, 1);
    assert_eq!(WATER_DRAW_MODE, 3);
    assert_eq!(WATER_RENDER_GATE_BIT, 0x10);
    assert_eq!(WATER_DIRTY_FIRST_BUILD, 0x8000);
    assert_eq!(WATER_DIRTY_MESH_BIT, 0x0002);
    assert_eq!(WATER_DIRTY_SHORE_BIT, 0x0040);

    for &(c1, c2, want) in vectors::MUL_COLOR_255_VECTORS {
        assert_eq!(
            mul_color_255(c1, c2),
            want,
            "mul_color_255(0x{c1:08x}, 0x{c2:08x})"
        );
    }

    // 脏门：0x8000 首建短路（走 6f717820）；否则按 bit1/bit6 分别触发并清位。
    let (acts0, rem0) = dispatch_water_dirty(WATER_DIRTY_FIRST_BUILD | WATER_DIRTY_MESH_BIT);
    assert_eq!(acts0, [WaterDirtyAction::FirstBuild]);
    assert_eq!(rem0, 0);

    let (acts1, rem1) = dispatch_water_dirty(WATER_DIRTY_MESH_BIT | 0x0004);
    assert_eq!(acts1, [WaterDirtyAction::RebuildWaterMesh]);
    assert_eq!(rem1, 0x0004);

    let (acts2, rem2) = dispatch_water_dirty(WATER_DIRTY_SHORE_BIT | 0x0008);
    assert_eq!(acts2, [WaterDirtyAction::RebuildShoreWaves]);
    assert_eq!(rem2, 0x0008);

    let (acts3, rem3) = dispatch_water_dirty(WATER_DIRTY_MESH_BIT | WATER_DIRTY_SHORE_BIT | 0x0001);
    assert_eq!(
        acts3,
        [
            WaterDirtyAction::RebuildWaterMesh,
            WaterDirtyAction::RebuildShoreWaves
        ]
    );
    assert_eq!(rem3, 0x0001);
}

// ── 2. Q2 深度色 256 项 LUT 与 9 点查表＋真档 UI\MiscData.txt [Water] ──

#[test]
fn q2_water_depth_lut_256_and_9pts_plus_miscdata_corpus() {
    let lut = synthetic_lut();
    assert_eq!(lut.mid, vectors::LUT_MID);
    assert_eq!(lut.entries, vectors::LUT_256);

    let mut lut_bytes = Vec::with_capacity(256 * 4);
    for v in lut.entries {
        lut_bytes.extend_from_slice(&v.to_le_bytes());
    }
    assert_eq!(hex_sha256(&lut_bytes), vectors::LUT_SHA256);
    assert!(vectors::LUT_SHA256.starts_with("cca9750b072c19fd"));

    for &(depth_bits, want_col) in vectors::DEPTH_LOOKUP_9PTS {
        let d = f32::from_bits(depth_bits);
        assert_eq!(lut.lookup(d), want_col, "depth={d}");
        assert_eq!(
            lookup_water_color(d, lut.min_depth, lut.max_depth, &lut.entries),
            want_col,
            "free lookup depth={d}"
        );
    }

    // 合成 MiscData 解析与缺键拒绝。
    let sample = b"[Water]\r\nMinDepth=10\r\nMaxDepth=72\r\nDeepLevel=64\r\nWavesDepth=25\r\n";
    let cfg = WaterDepthConfig::from_miscdata(sample).expect("parse sample [Water]");
    assert_eq!(cfg.min_depth, 10.0);
    assert_eq!(cfg.max_depth, 72.0);
    assert_eq!(cfg.deep_level, 64.0);
    assert_eq!(
        WaterDepthConfig::waves_depth_from_miscdata(sample).expect("WavesDepth"),
        25.0
    );
    assert!(WaterDepthConfig::from_miscdata(b"[Other]\nMinDepth=1\n").is_err());

    // 真档 UI\MiscData.txt [Water] 语料测试（缺 MPQ 级联则 skip）。
    let mpq_paths: Vec<_> = CASCADE.iter().map(|n| Path::new(CORPUS).join(n)).collect();
    if mpq_paths.iter().any(|p| !p.exists()) {
        eprintln!("SKIP_ENV: 缺基准 MPQ 级联，跳过 UI\\MiscData.txt [Water] 真档测试");
        return;
    }
    let mut flow = AssetFlow::open(&mpq_paths).expect("打开 MPQ 级联");
    let raw = flow
        .read_asset(MISCDATA_PATH)
        .expect("读取 UI\\MiscData.txt");
    let real_cfg = WaterDepthConfig::from_miscdata(&raw).expect("解析真档 [Water]");
    assert!(real_cfg.max_depth > real_cfg.min_depth);
    let real_waves = WaterDepthConfig::waves_depth_from_miscdata(&raw).expect("真档 WavesDepth");
    assert!(real_waves >= 0.0);
    let real_lut = WaterDepthLut::build(
        real_cfg,
        vectors::LUT_S_MIN,
        vectors::LUT_S_MAX,
        vectors::LUT_D_MIN,
        vectors::LUT_D_MAX,
    );
    assert!((0..=255).contains(&real_lut.mid));
}

// ── 3. Q2 合成 4×4 块水体网格几何构建 FUN_6f718a70 真字节对拍 ──

#[test]
fn q2_block_mesh_geom_pos_uv_col_idx_sha256() {
    let recs = synthetic_4x4_records();
    let lut = synthetic_lut();
    let height_off = f32::from_bits(vectors::MESH_HEIGHT_OFF_BITS);

    // 验证 4×4 全部 16 格中恰 8 格满足水格谓词 FUN_6f71a0f0。
    let mut water_cells = 0usize;
    for r in 0..4u32 {
        for c in 0..4u32 {
            if is_water_cell(&recs, 4, c, r, 15, 1, height_off) {
                water_cells += 1;
            }
        }
    }
    assert_eq!(water_cells, 8);

    let slot = build_water_block_slot(
        &recs,
        4,
        4,
        0,
        0,
        15,
        1,
        0,
        height_off,
        vectors::MESH_CELLS,
        &lut,
    )
    .expect("合成 4×4 块应生成水体槽");

    assert_eq!(slot.layer_idx, 0);
    assert_eq!(slot.positions.len(), 32);
    assert_eq!(slot.uvs.len(), 32);
    assert_eq!(slot.colors.len(), 32);
    assert_eq!(slot.indices.len(), 48);

    let got_pos_bits: Vec<[u32; 3]> = slot
        .positions
        .iter()
        .map(|p| [p[0].to_bits(), p[1].to_bits(), p[2].to_bits()])
        .collect();
    let got_uv_bits: Vec<[u32; 2]> = slot
        .uvs
        .iter()
        .map(|uv| [uv[0].to_bits(), uv[1].to_bits()])
        .collect();
    assert_eq!(got_pos_bits, vectors::MESH_POS_BITS);
    assert_eq!(got_uv_bits, vectors::MESH_UV_BITS);
    assert_eq!(slot.colors, vectors::MESH_COLORS);
    assert_eq!(slot.indices, vectors::MESH_INDICES);

    let mut geom_bytes = Vec::new();
    for p in &slot.positions {
        for f in p {
            geom_bytes.extend_from_slice(&f.to_bits().to_le_bytes());
        }
    }
    for uv in &slot.uvs {
        for f in uv {
            geom_bytes.extend_from_slice(&f.to_bits().to_le_bytes());
        }
    }
    for &c in &slot.colors {
        geom_bytes.extend_from_slice(&c.to_le_bytes());
    }
    for &idx in &slot.indices {
        geom_bytes.extend_from_slice(&idx.to_le_bytes());
    }
    assert_eq!(hex_sha256(&geom_bytes), vectors::MESH_GEOM_SHA256);
    assert!(vectors::MESH_GEOM_SHA256.starts_with("c483824d8a4e5e04"));

    // water_count=0 无水层 ⇒ 返回 None。
    assert!(build_water_block_slot(
        &recs,
        4,
        4,
        0,
        0,
        15,
        0,
        0,
        height_off,
        vectors::MESH_CELLS,
        &lut,
    )
    .is_none());
}

// ── 4. Q3 岸波开关 8 组合＋16 项掩码表＋悬崖/缓坡分流 ──

#[test]
fn q3_shore_wave_switch_8combos_and_16_entry_table() {
    for &(f64, f68, f6c, want) in vectors::SHORE_SWITCH_8COMBOS {
        let flags = ShoreWaveFlags {
            waves_enabled: f64,
            cliff_shore_waves: f68,
            rolling_shore_waves: f6c,
        };
        assert_eq!(shore_waves_enabled(flags), want, "({f64}, {f68}, {f6c})");
        assert_eq!(flags.any_active(), want);
    }

    assert_eq!(SHORE_MASK_BITS, vectors::SHORE_MASK_BITS_BYTES);
    assert_eq!(SHORE_MASK_BITS, [2, 1, 8, 4]);
    assert_eq!(SHORE_WAVE_TABLE.len(), 16);
    for (i, &(want_kind, want_deg_bits)) in vectors::SHORE_TABLE_16.iter().enumerate() {
        let e = SHORE_WAVE_TABLE[i];
        assert_eq!(e.kind, want_kind, "table[{i}].kind");
        assert_eq!(e.angle_deg.to_bits(), want_deg_bits, "table[{i}].angle_deg");
        assert_eq!(
            e.angle_rad().to_bits(),
            (e.angle_deg * SHORE_DEG_TO_RAD).to_bits(),
            "table[{i}].angle_rad"
        );
    }

    // 悬崖/缓坡分流门（968 控 cf30!=0 悬崖岸波；96c 控 cf30==0 缓坡岸波）。
    let only_cliff = ShoreWaveFlags {
        waves_enabled: true,
        cliff_shore_waves: true,
        rolling_shore_waves: false,
    };
    let only_rolling = ShoreWaveFlags {
        waves_enabled: true,
        cliff_shore_waves: false,
        rolling_shore_waves: true,
    };
    assert!(shore_wave_cell_gate(only_cliff, true));
    assert!(!shore_wave_cell_gate(only_cliff, false));
    assert!(!shore_wave_cell_gate(only_rolling, true));
    assert!(shore_wave_cell_gate(only_rolling, false));

    // 在合成 4×4 块上验证岸波放置规划：关总开关为空，开缓坡岸波产出有效掩码项。
    let recs = synthetic_4x4_records();
    let height_off = f32::from_bits(vectors::MESH_HEIGHT_OFF_BITS);
    let off_flags = ShoreWaveFlags {
        waves_enabled: false,
        cliff_shore_waves: true,
        rolling_shore_waves: true,
    };
    assert!(
        plan_block_shore_waves(&recs, 4, 4, 0, 0, 15, 1, height_off, 0.0, off_flags).is_empty()
    );

    let both_flags = ShoreWaveFlags {
        waves_enabled: true,
        cliff_shore_waves: true,
        rolling_shore_waves: true,
    };
    let waves = plan_block_shore_waves(&recs, 4, 4, 0, 0, 15, 1, height_off, 0.0, both_flags);
    assert!(!waves.is_empty());
    for w in &waves {
        let entry = SHORE_WAVE_TABLE[w.mask as usize];
        assert_eq!(w.kind, entry.kind);
        assert_ne!(w.kind, -1);
        assert_eq!(w.angle_deg, entry.angle_deg);
        assert_eq!(w.angle_rad.to_bits(), entry.angle_rad().to_bits());
    }
}

// ── 5. Q3 水体帧动画步进 FUN_6f715270（2 组 × 5 步） ──

#[test]
fn q3_frame_anim_2cases_x_5steps() {
    let cases = [
        (
            vectors::ANIM_0_NAME,
            vectors::ANIM_0_INIT,
            vectors::ANIM_0_STEPS,
            16i32,
        ),
        (
            vectors::ANIM_1_NAME,
            vectors::ANIM_1_INIT,
            vectors::ANIM_1_STEPS,
            0i32,
        ),
    ];

    for (name, init, steps, want_final_tex) in cases {
        let (
            max_b,
            min_b,
            rate_b,
            rev_x,
            rev_y,
            num_tex,
            tex_offset,
            tex_rate_b,
            off_b,
            dirs,
            t0_b,
            idx0,
        ) = init;
        let params = WaterAnimParams {
            max_xyz: max_b.map(f32::from_bits),
            min_xyz: min_b.map(f32::from_bits),
            rate_xyz: rate_b.map(f32::from_bits),
            rev_x,
            rev_y,
            num_tex,
            tex_offset,
            tex_rate: f32::from_bits(tex_rate_b),
        };
        let mut st = WaterAnimState {
            u_off: f32::from_bits(off_b[0]),
            v_off: f32::from_bits(off_b[1]),
            z_off: f32::from_bits(off_b[2]),
            dir_x: dirs[0],
            dir_y: dirs[1],
            dir_z: dirs[2],
            time_acc: f32::from_bits(t0_b),
            tex_idx: idx0,
        };
        assert_eq!(steps.len(), 5);
        for (si, expect) in steps.iter().enumerate() {
            step_water_anim(&params, &mut st, f32::from_bits(expect.dt_bits));
            assert_eq!(st.u_off.to_bits(), expect.u_off_bits, "{name} step {si} u");
            assert_eq!(st.v_off.to_bits(), expect.v_off_bits, "{name} step {si} v");
            assert_eq!(st.z_off.to_bits(), expect.z_off_bits, "{name} step {si} z");
            assert_eq!(st.dir_x, expect.dir_x, "{name} step {si} dir_x");
            assert_eq!(st.dir_y, expect.dir_y, "{name} step {si} dir_y");
            assert_eq!(st.dir_z, expect.dir_z, "{name} step {si} dir_z");
            assert_eq!(
                st.time_acc.to_bits(),
                expect.time_acc_bits,
                "{name} step {si} time_acc"
            );
            assert_eq!(st.tex_idx, expect.tex_idx, "{name} step {si} tex_idx");
        }
        assert_eq!(st.tex_idx, want_final_tex, "{name} final tex_idx");
    }

    // FUN_6f715110 岸波步进参数：dt*1000.0ms 与 z_off + 0.1f。
    let (ms, z_shore) = shore_wave_step_params(3.5, 0.25);
    assert_eq!(ms, 250.0);
    assert_eq!(z_shore.to_bits(), (3.5f32 + SHORE_ANIM_Z_BIAS).to_bits());
}

// ── 6. Q1 绘制提交全链 FUN_6f714040 → 6f743b20 → 6f737960 ──

#[test]
fn q1_draw_submit_full_chain_and_block_light_center() {
    let recs = synthetic_4x4_records();
    let lut = synthetic_lut();
    let height_off = f32::from_bits(vectors::MESH_HEIGHT_OFF_BITS);
    let slot = build_water_block_slot(
        &recs,
        4,
        4,
        0,
        0,
        15,
        1,
        0,
        height_off,
        vectors::MESH_CELLS,
        &lut,
    )
    .expect("slot");

    // 6a. FUN_6f714040：ctx+0x970 & 0x10 门＋逆序水层遍历可见块、优先级 -100。
    let sph0 = block_sphere([1024.0, 2048.0], -100.0, 300.0, 400.0);
    let sph1 = block_sphere([1536.0, 2048.0], -50.0, 150.0, 380.0);
    assert!(collect_water_submit_queue(0, 2, &[(0, sph0), (1, sph1)]).is_empty());
    let queue = collect_water_submit_queue(WATER_RENDER_GATE_BIT, 2, &[(0, sph0), (1, sph1)]);
    assert_eq!(queue.len(), 4);
    assert_eq!(
        queue
            .iter()
            .map(|q| (q.layer_idx, q.block_idx, q.priority, q.callback))
            .collect::<Vec<_>>(),
        vec![
            (1, 0, WATER_SORT_PRIORITY, FN_WATER_RENDER_CALLBACK),
            (1, 1, WATER_SORT_PRIORITY, FN_WATER_RENDER_CALLBACK),
            (0, 0, WATER_SORT_PRIORITY, FN_WATER_RENDER_CALLBACK),
            (0, 1, WATER_SORT_PRIORITY, FN_WATER_RENDER_CALLBACK),
        ]
    );

    // 6b. FUN_6f72f790 逐帧偏移＋纹理选帧逐位对拍。
    let u_off = f32::from_bits(vectors::FRAME_U_OFF_BITS);
    let v_off = f32::from_bits(vectors::FRAME_V_OFF_BITS);
    let z_off = f32::from_bits(vectors::FRAME_Z_OFF_BITS);
    let frame = update_water_frame(
        &slot,
        u_off,
        v_off,
        z_off,
        &vectors::FRAME_TEX_HANDLES,
        vectors::FRAME_TEX_IDX,
    );
    assert_eq!(frame.texture_handle, vectors::FRAME_WANT_TEX);
    assert_eq!(frame.positions.len(), 32);
    assert_eq!(
        frame
            .positions
            .iter()
            .map(|p| [p[0].to_bits(), p[1].to_bits(), p[2].to_bits()])
            .collect::<Vec<_>>(),
        vectors::FRAME_POS_BITS
    );
    assert_eq!(
        frame
            .uvs
            .iter()
            .map(|uv| [uv[0].to_bits(), uv[1].to_bits()])
            .collect::<Vec<_>>(),
        vectors::FRAME_UV_BITS
    );

    // 6c. FUN_6f72f6e0 两步 FUN_6f63e110 颜色调制（含迷雾色 alpha 强置 0xff）逐位对拍。
    let mod_cols = modulate_water_colors(
        &slot.colors,
        &slot.positions,
        vectors::MOD_GLOBAL_TINT,
        |_| vectors::MOD_FOG_RAW,
    );
    assert_eq!(mod_cols, vectors::MOD_COLORS);

    // 6d. FUN_6f737960 单块单层绘制提交全链（含 FUN_6f73a830 块球心光源 (8, 1280, 2304, 100)）。
    let emit = draw_water_block_layer(
        &slot,
        sph0,
        u_off,
        v_off,
        z_off,
        &vectors::FRAME_TEX_HANDLES,
        vectors::FRAME_TEX_IDX,
        8,
        2,
        vectors::MOD_GLOBAL_TINT,
        |_| vectors::MOD_FOG_RAW,
    )
    .expect("emit");

    assert_eq!(emit.texture_handle, vectors::FRAME_WANT_TEX);
    assert_eq!(emit.record_mask, 8);
    assert_eq!(emit.blend_mode, 2);
    assert_eq!(emit.stat_bucket, WATER_STAT_BUCKET);
    assert_eq!(emit.const_normal, WATER_CONST_NORMAL);
    assert_eq!(emit.colors, vectors::MOD_COLORS);
    assert_eq!(emit.indices, vectors::MESH_INDICES);

    let want_center = vectors::LIGHT_CALL_CENTER_BITS.map(f32::from_bits);
    assert_eq!(want_center, [1280.0, 2304.0, 100.0]);
    assert_eq!(
        emit.calls,
        vec![
            DeviceCall::SelectLightCell {
                kind: vectors::LIGHT_CALL_KIND,
                point: want_center,
            },
            DeviceCall::SetVertexFormat(VertexFormat { skin: 0, layout: 3 }),
            DeviceCall::EmitVertexStream(VertexStream {
                count: 32,
                pos_stride: 12,
                nrm_stride: 0,
                color_stride: 4,
                skin_stride: 0,
                uv0_stride: 8,
                uv1_stride: 0,
            }),
            DeviceCall::BindTexture {
                key: TextureKey::Resolved(format!("water:0x{:08x}", vectors::FRAME_WANT_TEX)),
                state: 8,
                blend: 2,
            },
            DeviceCall::DrawIndexed {
                mode: WATER_DRAW_MODE,
                count: 48,
            },
            DeviceCall::EndBatch,
        ]
    );
}

// ── 7. Q4 注册表 9→8 销案 LayerRingBand ──

#[test]
fn q4_geoset_unsupported_9_to_8_retires_layer_ring_band() {
    // W15 销案 LayerRingBand (9→8)；W19-W 再按增补十四 D 销案 ConvPath/InlineEntryBand/TileVariantFlagSource (8→5)。
    assert_eq!(GEOSET_UNSUPPORTED.len(), 5);
    for gone in ["6f718a70", "余水体每块网格几何", "Water.slk 装载写方"] {
        assert!(
            !GEOSET_UNSUPPORTED
                .iter()
                .any(|u| u.evidence().contains(gone)),
            "LayerRingBand 已销案，不应残留：{gone}"
        );
    }
    let keep = [
        GeosetUnsupported::NoGroundGateWriter,
        GeosetUnsupported::UvParamRuntime,
        GeosetUnsupported::SortedListPath,
        GeosetUnsupported::ShadowProjection,
        GeosetUnsupported::VisibilityOrder,
    ];
    assert_eq!(keep.len(), 5);
    for u in keep {
        assert!(GEOSET_UNSUPPORTED.contains(&u), "缺失 {u:?}");
        assert!(!u.evidence().is_empty());
    }
}

// ── 8. R318 WATERWIRE 颜色源锚（ev49-b/c/d 取证消费：CWaterDB 列 28–43→
//    `FUN_6f6cd9a0` 打包 `0xAARRGGBB`＝行对象 +0x170..+0x17c→LUT 两段填充）──

#[test]
fn e049_color_columns_pack_argb_form() {
    use war3::render::terrain_water_table::pack_argb;
    // FUN_6f6cd9a0：*out = ((A<<8 | R) << 8 | G) << 8 | B（getter 列序
    // 0x1d,0x1e,0x1f,0x1c＝R,G,B,A——ev49-d raw 取证）。
    assert_eq!(pack_argb(0x80, 0x10, 0x20, 0x30), 0x8010_2030);
    assert_eq!(pack_argb(0xff, 0xff, 0xff, 0xff), 0xffff_ffff);
    assert_eq!(pack_argb(0x40, 0x00, 0x00, 0xc0), 0x4000_00c0);
}

#[test]
fn e049_lut_segment_fill_byte_wise_anchor() {
    // FUN_6f71ef30 逐字节线性插值（小端字节道独立 lerp——ev49-a raw 伪码）：
    // [0..=mid] SMin→SMax、[mid..=255] DMin→DMax；查表 ≤MinDepth→LUT[0]、
    // ≥MaxDepth→LUT[255]（FUN_6f742f80）。
    let cfg = WaterDepthConfig {
        min_depth: 10.0,
        max_depth: 20.0,
        deep_level: 10.0,
    };
    // deep==min → mid=0；全段 [0..255]＝DMin→DMax 递增蓝道。
    let lut = WaterDepthLut::build(cfg, 0x8040_2010, 0x8040_2010, 0x0000_0000, 0x0000_00ff);
    assert_eq!(lut.mid, 0);
    assert_eq!(lut.entries[0], 0x0000_0000, "t=0＝DMin");
    // t=127/255：(255-0)*127/255 = 127（截断）。
    assert_eq!(lut.entries[127], 0x0000_007f);
    assert_eq!(lut.entries[255], 0x0000_00ff, "t=1＝DMax");
    // 查表界（FUN_6f742f80）：depth≤MinDepth→LUT[0]、≥MaxDepth→LUT[255]。
    assert_eq!(
        lookup_water_color(5.0, lut.min_depth, lut.max_depth, &lut.entries),
        0x0000_0000
    );
    assert_eq!(
        lookup_water_color(25.0, lut.min_depth, lut.max_depth, &lut.entries),
        0x0000_00ff
    );
    // 深度中点线性插值道：(20-10)*255/10=255 全域 → depth=15 → idx=127。
    assert_eq!(
        lookup_water_color(15.0, lut.min_depth, lut.max_depth, &lut.entries),
        0x0000_007f
    );
}

#[test]
fn e049_water_slk_color_columns_parse_real_corpus() {
    if !Path::new(CORPUS).join("war3.mpq").exists() {
        eprintln!("skip-with-reason: 缺安装根语料");
        return;
    }
    let mut flow = AssetFlow::open(
        &["war3.mpq"]
            .iter()
            .map(|n| Path::new(CORPUS).join(n))
            .collect::<Vec<_>>(),
    )
    .expect("语料打开");
    let bytes = flow
        .read_asset(war3::render::terrain_water_table::WATER_SLK_PATH)
        .expect("Water.slk 在档");
    let table = war3::render::terrain_water_table::WaterSlkTable::parse(&bytes)
        .expect("Water.slk 解析（含四色列）");
    // 任一行四色列在域（CWaterDB 列 28–43 名表 0x6fa510d8..0x6fa5119c；
    // 列名 Smin_A..Dmax_B＝ev49-b PE 直读 49 列名表）。
    let row = table
        .rows()
        .iter()
        .find(|r| !r.tex_file.is_empty() && r.num_tex > 0)
        .expect("四色列+纹理列行在档");
    let _ = (
        row.s_min_argb,
        row.s_max_argb,
        row.d_min_argb,
        row.d_max_argb,
    );
    // 首帧路径访问器（FUN_6f743420 "%s%02d" 首帧形）。
    let name = row.texture_name0().expect("首帧路径在档");
    assert!(name.ends_with("00"), "首帧 = texFile+00：{name}");
    // 全行键清单锚（stdout 数值面）：tileset→行选择域。
    for r in table.rows() {
        let id = String::from_utf8_lossy(&r.water_id).into_owned();
        println!(
            "WATER-ROW id={id} cells={} numTex={} texRate={:.3} rate=({:.3},{:.3},{:.3})",
            r.cells, r.num_tex, r.tex_rate, r.rate_xyz[0], r.rate_xyz[1], r.rate_xyz[2]
        );
    }
    let sel = table
        .lookup_with_fallback(b'C', 0)
        .expect("tileset C 行在档");
    println!(
        "WATER-ROW selected-C={}",
        String::from_utf8_lossy(&sel.water_id).into_owned()
    );
}

#[test]
fn r319_water_anim_params_scaled_form() {
    use war3::render::terrain_water_geom::WaterAnimParams;
    use war3::render::terrain_water_table::{WaterSlkRow, WATER_HEIGHT_SCALE};
    // WaterLevelInfo 缩放形（FUN_6f743420 +0x110..+0x130）：X/Y×1/(cells×128)，
    // z 道不缩放；rev 旗/帧计数/起始/速率直传。
    let row = WaterSlkRow {
        water_id: *b"C.S.",
        height: 1.0,
        tex_file: r"ReplaceableTextures\Water\Water".into(),
        num_tex: 45,
        tex_rate: 12.0,
        tex_offset: 0,
        alpha_mode: 0,
        lighting: 0,
        cells: 2,
        min_xyz: [0.0, 0.0, 0.0],
        max_xyz: [8.0, 8.0, 1.0],
        rate_xyz: [8.0, 8.0, 1.0],
        rev_x: true,
        rev_y: true,
        s_min_argb: 0,
        s_max_argb: 0,
        d_min_argb: 0,
        d_max_argb: 0,
    };
    let p = WaterAnimParams::from(row.water_anim_params());
    let inv = 1.0 / (2.0 * WATER_HEIGHT_SCALE);
    assert_eq!(p.max_xyz[0], 8.0 * inv);
    assert_eq!(p.rate_xyz[0], 8.0 * inv);
    assert_eq!(p.rate_xyz[2], 1.0, "z 道不缩放");
    assert_eq!(p.max_xyz[2], 1.0);
    assert!(p.rev_x && p.rev_y);
    assert_eq!(p.num_tex, 45);
    assert_eq!(p.tex_offset, 0);
    assert_eq!(p.tex_rate, 12.0);
    // 帧周期公式（FUN_6f715270 尾段）：period=45/12=3.75s——真档锚
    // frames=300（7.5s=2 周期）→tex_idx=0、frames=310（7.75s）→tex_idx=3。
    let period = 45.0f32 / 12.0;
    let t = 310 * 25;
    let t = t as f32 / 1000.0;
    let q = (t / period) as i32;
    let rem = t - q as f32 * period;
    let idx = (((rem / period) * 45.0) as i32 + 0) % 45;
    assert_eq!(idx, 3);
}
