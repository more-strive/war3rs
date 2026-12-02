//! W19-W 纯消费写码窗主验收套件（E-0235 事实㊹–㊻ ＋ E-0300 增补十四 A–E ＋ E-0326 增补一；w44⑱）。
//!
//! 权威摘要锚：`evidence/summaries/e0300-w18-ribb-geoset-probe.txt`
//! （LF sha256 `4f780574d55ffd697edcd6ef5d77f24632ac74857c02d84b0f4c23a2d8e2f987`，`PASS=97 / FAIL=0`）。

mod common;

use std::path::Path;

use common::sha256;
use war3::model::{GenObject, RibbonEmitter as MdlxRibbonEmitter};
use war3::prefs::{
    particles_pref_switches, particles_scale, ParticlesPrefState, PARTICLE_DENSITY_UNAPPLIED_INIT,
};
use war3::render::particle2::{
    Particle2Desc, Particle2Emitter, Particle2FilterMode, Particle2HeadOrTail, Particle2Segment,
};
use war3::render::particles::{cone_endpoints, PremInputs, PremRing};
use war3::render::ribbon::{
    compute_ribbon_cell_uv, krco_preserve_alpha_exact, pack_ribbon_rgba_to_bgra, NodeMat3x4,
    RibbonConfig, RibbonDeviceOp, RibbonEmitter, RibbonMaterialLayer, RIBB_DEFAULT_UV_RECT,
};
use war3::render::scene_lights::{LightHeapItem, LightPriorityQueue};
use war3::render::terrain_blight_conv::{
    blight_cell_mask, blight_render_enabled, blight_variation_expand, blp_header_dims,
    build_blight_inline_band, convert_wireframe_indices, dispatch_indexed_draw,
    should_draw_blight_inline_band, tga_header_dims, tile_variant_flag_from_dims, wireframe_gate,
    BlightTextureState, BLIGHT_CORNER_BIT, BLIGHT_FALLBACK_ARGS, BLIGHT_SORTED_SKIP_SENTINEL,
    BLIGHT_TILE_ID, DRAW_MODE_LINES, DRAW_MODE_TRIANGLES, DRAW_MODE_TRIANGLE_STRIP,
    TERRAIN_CTX_DEFAULT_FLAGS, TERRAIN_FLAG_BLIGHT_BIT, TERRAIN_FLAG_WIREFRAME_BIT,
    TERRAIN_FLAG_WIREFRAME_SUPPRESS_BIT, VA_CONV_5090_CALLERS, VA_TEX_DIMS_6_CALLERS,
};
use war3::render::terrain_geoset::{GeosetUnsupported, GEOSET_UNSUPPORTED};
use war3::render::terrain_water_geom::anim_device::{
    apply_sprite_xform_flags, build_sprite_trs_matrix, forward_gx_vertex_stream, step_model_anim,
    GxMatShadowState, GxStreamCallerBoundary, GxVertexStreamInput, ModelAnimSeqDef,
    ModelAnimSeqState, ModelAnimState, ANIM_FLAG_EMITTERS_ACTIVE, CNULL_STATUS_GLOBAL_VA,
    CNULL_STATUS_VFT_VA, GX_STREAM_SENTINEL_COLOR, GX_STREAM_SENTINEL_COLOR_VA,
    GX_STREAM_SENTINEL_NORM, GX_STREAM_SENTINEL_NORM_VA, GX_STREAM_SENTINEL_UV_VA,
    SEQ_STATE_FLAG_FINISHED_ONCE, SPRITE_FLAG_NON_UNIT_SCALE,
};
use war3::render::terrain_water_geom::shore_sprite::{
    plan_shore_sprite_entry, ShoreEntryContainer, ShoreSpriteSlot,
};

const W18_SUMMARY_REL: &str = "../../evidence/summaries/e0300-w18-ribb-geoset-probe.txt";
const W18_SUMMARY_SHA256: &str = "4f780574d55ffd697edcd6ef5d77f24632ac74857c02d84b0f4c23a2d8e2f987";

fn hex_sha256(bytes: &[u8]) -> String {
    sha256(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>()
}

// ── 0. W18-EV 摘要完整性钉死 ──

#[test]
fn w18_summary_sha256_and_97_pass_pinned() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(W18_SUMMARY_REL);
    let raw = std::fs::read(&path).expect("应能读取 W18-EV 权威摘要");
    let text = String::from_utf8(raw)
        .expect("W18-EV 摘要应为 UTF-8")
        .replace("\r\n", "\n");
    assert_eq!(
        hex_sha256(text.as_bytes()),
        W18_SUMMARY_SHA256,
        "e0300-w18-ribb-geoset-probe.txt（LF）sha256 必须与登记值一致"
    );
    assert!(
        text.contains("SUMMARY: PASS=97 FAIL=0"),
        "W18-EV 摘要须含 SUMMARY: PASS=97 FAIL=0"
    );
}

// ── 1. Q1：RIBB 五处勘误 + 6f19c140 256 字节表 + CGxuLight f32 堆序 ──

#[test]
fn q1_ribb_five_errata_and_krco_256_alpha_quirk() {
    // 1) MDX 0x168 静态色 (R,G,B) -> 0xAARRGGBB 与 KRCO (B,G,R) 通道序对拍
    let raw_mdx = MdlxRibbonEmitter {
        node: GenObject {
            name: "Rib0".to_string(),
            object_id: 1,
            parent_id: 0xffff_ffff,
            flags: 0x4000,
            translation: None,
            rotation: None,
            scale: None,
        },
        floats7: [12.0, 6.0, 1.0, 0.2, 0.5, 0.8, 0.1], // lifespan=0.1 将钳位至 0.25
        dwords4: [5, 20, 2, 4],                        // slot=5, rate=20, rows=2, cols=4
        dword5: 0,
        float8: 100.0,
        color: None,
        height_above: None,
        height_below: None,
        alpha: None,
        visibility: None,
        texture_slot: None,
    };
    let mats = vec![
        RibbonMaterialLayer {
            cgx_mat: [0x11, 0x22, 0x33, 0x44, 0x55, 0x66],
            texture_id: 1,
            unshaded: false,
        },
        RibbonMaterialLayer {
            cgx_mat: [0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff],
            texture_id: 2,
            unshaded: true,
        },
    ];
    let cfg = RibbonConfig::from_mdx_ribbon(&raw_mdx, mats);
    assert_eq!(cfg.color_bgra, pack_ribbon_rgba_to_bgra(0.2, 0.5, 0.8, 1.0));
    assert_eq!(cfg.color_bgra, 0xff33_80cc);
    let mut e = RibbonEmitter::new_cleared();
    e.configure(&cfg);
    assert_eq!(e.lifespan, 0.25);
    assert_eq!(e.inv_lifespan, 4.0);
    assert_eq!(e.du, 0.25);
    assert_eq!(e.dv, 0.5);
    assert_eq!(e.materials.len(), 2);

    // 2) FUN_6f19ade0 格 UV 边界 (Q1_emu_ribb_19ade0_slots: rows=2 cols=4 uv=(0.1,0.2,0.9,0.8))
    let du = (0.8f32 - 0.2f32) / 4.0f32;
    let dv = (0.9f32 - 0.1f32) / 2.0f32;
    for slot in [0u32, 3, 5, 7] {
        let got = compute_ribbon_cell_uv(slot, 4, 0.1, 0.2, dv, du);
        let r = slot / 4;
        let c = slot % 4;
        let cu0 = (c as f32) * du + 0.2f32;
        let cu1 = cu0 + du;
        let cv0 = (r as f32) * dv + 0.1f32;
        let cv1 = cv0 + dv;
        assert_eq!(
            [
                got[0].to_bits(),
                got[1].to_bits(),
                got[2].to_bits(),
                got[3].to_bits()
            ],
            [cv0.to_bits(), cu0.to_bits(), cv1.to_bits(), cu1.to_bits()]
        );
    }

    // 3) FUN_6f19c140 全 256 alpha 真字节对拍 (Q1_emu_ribb_19c140_alpha256: 63 奇数偏移，255->0)
    let mut shifted = Vec::new();
    for a in 0u16..=255 {
        let a_u8 = a as u8;
        e.color_bgra = ((a_u8 as u32) << 24) | 0x0011_2233;
        // 传入 MDX KRCO (B=0.8, G=0.5, R=0.2) -> 打包 R=51, G=128, B=204
        let out = e.set_color_krco_mdx_bgr([0.8, 0.5, 0.2]);
        let exp_a = krco_preserve_alpha_exact(a_u8);
        assert_eq!(out, ((exp_a as u32) << 24) | (51 << 16) | (128 << 8) | 204);
        if exp_a != a_u8 {
            shifted.push((a_u8, exp_a));
        }
    }
    assert_eq!(shifted.len(), 63);
    assert!(shifted.contains(&(255, 0)));
    assert!(shifted.contains(&(131, 132)));
    assert!(!shifted.iter().any(|&(a, _)| a < 131 || a % 2 == 0));

    // 4) FUN_6f19c3a0 -> 6f19ae90 -> 6f19b430 三次 Hermite (Q1_emu_ribb_basis_hermite_b430)
    let mut r2 = RibbonEmitter::new_cleared();
    r2.configure(&RibbonConfig {
        emission_rate: 20.0,
        lifespan: 0.5,
        color_bgra: 0xffff_ffff,
        uv_rect: RIBB_DEFAULT_UV_RECT,
        rows: 1,
        cols: 1,
        texture_slot: 0,
        heights: Some([12.0, 6.0]),
        gravity: 0.0,
        materials: vec![],
    });
    let mat0 = NodeMat3x4::from_flat([
        1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 10.0, 20.0, 30.0,
    ]);
    let mat1 = NodeMat3x4::from_flat([
        0.0, 0.8, -0.6, 0.0, 0.6, 0.8, 1.0, 0.0, 0.0, 13.0, 24.0, 30.0,
    ]);
    r2.set_node_matrix(&mat0);
    assert!(r2.has_prev);
    assert_eq!(r2.prev_pos, [10.0, 20.0, 30.0]);
    assert_eq!(r2.cur_pos, [10.0, 20.0, 30.0]);
    r2.set_node_matrix(&mat1);
    assert_eq!(r2.prev_pos, [10.0, 20.0, 30.0]);
    assert_eq!(r2.cur_pos, [13.0, 24.0, 30.0]);
    let hf = r2.prepare_hermite();
    assert!((hf.dist - 5.0).abs() < 1e-6);
    let edge = r2.emit_hermite_edge(-0.05, 0.5, true);
    assert_eq!(r2.head, 1);
    assert!((edge.v0.pos[0] - 10.25).abs() < 1e-4);
    assert!((edge.v0.pos[1] - 17.2).abs() < 1e-4);
    assert!((edge.v0.pos[2] - 28.85).abs() < 1e-4);
    assert!((edge.v1.pos[0] - 10.25).abs() < 1e-4);
    assert!((edge.v1.pos[1] - 31.6).abs() < 1e-4);
    assert!((edge.v1.pos[2] - 36.05).abs() < 1e-4);

    // 5) FUN_6f19c520 正号重力 + 老化 UV + 按材质层绑定 6f0e34b0 (Q1_emu_ribb_19c520_grav_uv)
    let mut r3 = RibbonEmitter::new_cleared();
    r3.configure(&RibbonConfig {
        emission_rate: 20.0,
        lifespan: 0.5,
        color_bgra: 0x80ff_0000,
        uv_rect: RIBB_DEFAULT_UV_RECT,
        rows: 2,
        cols: 2,
        texture_slot: 3, // slot 3 on 2x2: v0=0.5, u0=0.5, v1=1.0, u1=1.0
        heights: Some([5.0, 5.0]),
        gravity: 100.0,
        materials: vec![
            RibbonMaterialLayer {
                cgx_mat: [1, 2, 3, 4, 5, 6],
                texture_id: 10,
                unshaded: false,
            },
            RibbonMaterialLayer {
                cgx_mat: [7, 8, 9, 10, 11, 12],
                texture_id: 11,
                unshaded: true,
            },
        ],
    });
    r3.last_time_ms = 1000;
    let m_start =
        NodeMat3x4::from_flat([0.0, 0.0, -1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 10.0]);
    let m_end = NodeMat3x4::from_flat([
        0.0, 0.0, -1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 10.0, 0.0, 10.0,
    ]);
    r3.set_node_matrix(&m_start);
    let rep1 = r3.update_with_matrix(1100, &m_end);
    assert_eq!(rep1.active_segments, 2);
    let z1 = r3.edges[0].v0.pos[2];
    assert!((r3.ages[0] - 0.05).abs() < 1e-6);
    assert!((z1 - 10.0).abs() < 1e-5);
    let _rep2 = r3.update_with_matrix(1200, &m_end);
    let z2 = r3.edges[0].v0.pos[2];
    let age2 = r3.ages[0];
    let u2 = r3.edges[0].v0.uv[0];
    assert!((age2 - 0.15).abs() < 1e-6);
    assert!(((z2 - z1) - 2.0).abs() < 1e-5, "正号重力 dz=+2.0");
    assert!((u2 - 0.65).abs() < 1e-6, "老化 UV u=0.65");

    // 按材质层循环绑 6f0e34b0 与 unshaded 色槽分流
    let batch = r3.build_draw_batch().expect("应产出绘制批");
    assert_eq!(batch.material_layer_count, 2);
    let bind_ops: Vec<(usize, usize)> = batch
        .ops
        .iter()
        .filter_map(|op| match *op {
            RibbonDeviceOp::BindMaterial {
                layer_index,
                byte_offset,
                ..
            } => Some((layer_index, byte_offset)),
            _ => None,
        })
        .collect();
    assert_eq!(bind_ops, vec![(0, 0x00), (1, 0x18)]);
    let color_ops: Vec<(usize, bool, u32, u32)> = batch
        .ops
        .iter()
        .filter_map(|op| match *op {
            RibbonDeviceOp::SetLayerColor {
                layer_index,
                unshaded,
                slot1_color,
                slot2_color,
                ..
            } => Some((layer_index, unshaded, slot1_color, slot2_color)),
            _ => None,
        })
        .collect();
    assert_eq!(
        color_ops,
        vec![
            (0, false, 0x80ff_0000, 0x8000_0000),
            (1, true, 0, 0x80ff_0000),
        ]
    );
}

#[test]
fn q1_cgxulight_f32_priority_queue_exact_order() {
    // Q1_emu_light_pq_f32_order: 含方向光 +inf、同权 5.0 与负浮点 -1.0 > -2.5
    let mut pq = LightPriorityQueue::new();
    let specs = [
        ("P_lo", 1u32, -1.0f32),
        ("P_hi", 1, 5.0),
        ("D_a", 0, 2.0),
        ("P_tie1", 1, 5.0),
        ("P_neg2", 1, -2.5),
        ("D_inf", 0, f32::INFINITY),
    ];
    for (tag, light_type, weight) in specs {
        pq.push(LightHeapItem {
            payload: tag,
            light_type,
            weight,
        });
    }
    let mut popped = Vec::new();
    while let Some(item) = pq.pop() {
        popped.push(item.payload);
    }
    assert_eq!(
        popped,
        vec!["D_inf", "D_a", "P_hi", "P_tie1", "P_lo", "P_neg2"]
    );
}

// ── 2. Q2：岸波四体（6f77a360 / 6f12e120 / 6f0e34b0 / 6f0e35b0）与两勘误 ──

#[test]
fn q2_shore_anim_step_trs_errata_and_gx_stream_wrappers() {
    // 1) FUN_6f77a360 (Q2_emu_77a360_anim_step)
    let defs = [
        ModelAnimSeqDef {
            start_ms: 1000,
            end_ms: 2000,
            non_looping: false,
        },
        ModelAnimSeqDef {
            start_ms: 1000,
            end_ms: 2000,
            non_looping: true,
        },
    ];
    let mut states = [
        ModelAnimSeqState {
            cur_ms: 1800,
            state_flags: 1,
            per_seq_cb_id: 0,
            per_seq_ud: 0,
        },
        ModelAnimSeqState {
            cur_ms: 1800,
            state_flags: 1,
            per_seq_cb_id: 0,
            per_seq_ud: 0,
        },
    ];
    let mut anim = ModelAnimState {
        anim_cb_id: 0,
        anim_cb_ud: 0,
        speed: 1.0,
        clock_ms: 1000,
        last_scaled_dt: 0,
        flags: ANIM_FLAG_EMITTERS_ACTIVE,
        cur_seq: 0,
        prem_dt_secs: vec![0.0],
        pre2_dt_secs: vec![0.0],
        ribb_dt_secs: vec![0.0],
    };
    let ok_loop = step_model_anim(&mut anim, &defs, &mut states, 500, 1.0, false, |_, _| true);
    assert!(ok_loop);
    assert_eq!(states[0].cur_ms, 1300);
    assert!((anim.ribb_dt_secs[0] - 0.5).abs() < 1e-6);

    // 非循环 + 回调返回 false 早退（不写 RIBB +0x70）
    anim.cur_seq = 1;
    anim.anim_cb_id = 1;
    anim.ribb_dt_secs[0] = -1.0;
    let ok_nl = step_model_anim(&mut anim, &defs, &mut states, 500, 1.0, false, |_, _| false);
    assert!(!ok_nl);
    assert_eq!(states[1].cur_ms, 2000);
    assert_eq!(states[1].state_flags, SEQ_STATE_FLAG_FINISHED_ONCE | 1);
    assert_eq!(
        anim.ribb_dt_secs[0], -1.0,
        "回调早退必须跳过发射器 dt_sec 广播"
    );

    // 2) FUN_6f12e120 T·R·S (Q2_emu_12e120_trs) 与 FUN_6f12f0a0 缩放位
    let m_skip = build_sprite_trs_matrix([10.0, 20.0, 30.0], [0.0, 0.0, 1.0], 1e-7, 2.0);
    assert_eq!(
        m_skip.cols,
        [
            [2.0, 0.0, 0.0],
            [0.0, 2.0, 0.0],
            [0.0, 0.0, 2.0],
            [10.0, 20.0, 30.0]
        ]
    );
    let m_rot = build_sprite_trs_matrix(
        [10.0, 20.0, 30.0],
        [0.0, 0.0, 1.0],
        std::f32::consts::FRAC_PI_2,
        2.0,
    );
    assert!(m_rot.cols[0][0].abs() < 1e-5 && (m_rot.cols[0][1] - 2.0).abs() < 1e-5);
    assert!((m_rot.cols[1][0] + 2.0).abs() < 1e-5 && m_rot.cols[1][1].abs() < 1e-5);
    assert!(
        m_rot.cols[2][0].abs() < 1e-5
            && m_rot.cols[2][1].abs() < 1e-5
            && (m_rot.cols[2][2] - 2.0).abs() < 1e-5
    );
    assert_eq!(m_rot.cols[3], [10.0, 20.0, 30.0]);

    let mut sp_flags = 0u32;
    apply_sprite_xform_flags(&mut sp_flags, 2.0);
    assert_ne!(sp_flags & SPRITE_FLAG_NON_UNIT_SCALE, 0);
    apply_sprite_xform_flags(&mut sp_flags, 1.0);
    assert_eq!(sp_flags & SPRITE_FLAG_NON_UNIT_SCALE, 0);

    // 勘误①②：ShoreSpriteEntry.angle_rad 与 CNullStatus 0x6fb66e34 (vtbl 0x6f96176c)
    let mut slot = ShoreSpriteSlot {
        slot_id: 0,
        container: ShoreEntryContainer::new(1, 1),
    };
    let created = plan_shore_sprite_entry(
        &mut slot,
        "Doodads\\Terrain\\ShoreWave.mdl",
        7,
        0,
        10.0,
        std::f32::consts::FRAC_PI_4,
    )
    .expect("应成功规划");
    assert_eq!(created.model_path, "Doodads\\Terrain\\ShoreWave.mdl");
    assert_eq!(created.null_status_va, CNULL_STATUS_GLOBAL_VA);
    assert_eq!(created.null_status_vtbl_va, CNULL_STATUS_VFT_VA);
    assert_eq!(
        slot.container.active_entries()[0].angle_rad,
        std::f32::consts::FRAC_PI_4
    );

    // 3) FUN_6f0e34b0 / 6f0e5840 (Q2_emu_e5840_gxmat_dirty)
    let d6 = [
        0x1111_1111,
        0x2222_2222,
        0x3333_3333,
        0x4444_4444,
        0x5555_5555,
        0x6666_6666,
    ];
    let mut mat_shadow = GxMatShadowState {
        current: [0; 6],
        shadow: d6,
        dirty: 99,
    };
    assert_eq!(mat_shadow.apply(d6), 0);
    let mut d6_diff = d6;
    d6_diff[5] = 0x7777_7777;
    assert_eq!(mat_shadow.apply(d6_diff), 1);
    assert_eq!(mat_shadow.current, d6_diff);

    // 4) FUN_6f0e35b0 / 6f0f17a0 (Q2_emu_e35b0_null_stride_zero)
    let mut cnt = 10u32;
    let fwd = forward_gx_vertex_stream(
        &mut cnt,
        GxVertexStreamInput {
            vert_count: 8,
            pos_ptr: 0x1111,
            pos_stride: 12,
            norm_ptr: 0,
            norm_stride: 12,
            col_ptr: 0x2222,
            col_stride: 4,
            unk_ptr: 0,
            unk_stride: 8,
            uv0_ptr: 0x3333,
            uv0_stride: 8,
            uv1_ptr: 0,
            uv1_stride: 8,
        },
    );
    assert_eq!(fwd.batch_counter, 11);
    assert_eq!(
        fwd.args_13,
        [8, 0x1111, 12, 0, 0, 0x2222, 4, 0, 0, 0x3333, 8, 0, 0]
    );
    assert_eq!(fwd.resolved_norm_va, GX_STREAM_SENTINEL_NORM_VA);
    assert_eq!(GX_STREAM_SENTINEL_NORM, [0.0, 1.0, 0.0]);
    assert_eq!(GX_STREAM_SENTINEL_COLOR, 0xffff_ffff);
    assert_eq!(fwd.resolved_col_va, 0x2222);
    assert_eq!(fwd.resolved_uv1_va, GX_STREAM_SENTINEL_UV_VA);
    assert_ne!(GX_STREAM_SENTINEL_COLOR_VA, 0);
    assert_eq!(
        GxStreamCallerBoundary::Ground.expected_strides(),
        [12, 12, 0, 0, 8, 0]
    );
    assert_eq!(
        GxStreamCallerBoundary::Water.expected_strides(),
        [12, 0, 4, 0, 8, 0]
    );
    assert_eq!(
        GxStreamCallerBoundary::Ribbon.expected_strides(),
        [0x14, 0, 0, 0, 0x14, 0]
    );
}

// ── 3. Q3：GEOSET_UNSUPPORTED 8→5 销案 + ConvPath / Blight 80 向量 / TileDims ──

#[test]
fn q3_geoset_8_to_5_and_conv_blight_80_vectors() {
    // 1) GEOSET_UNSUPPORTED 8 -> 5 销案验证
    assert_eq!(GEOSET_UNSUPPORTED.len(), 5);
    let keep = [
        GeosetUnsupported::NoGroundGateWriter,
        GeosetUnsupported::UvParamRuntime,
        GeosetUnsupported::SortedListPath,
        GeosetUnsupported::ShadowProjection,
        GeosetUnsupported::VisibilityOrder,
    ];
    for u in keep {
        assert!(GEOSET_UNSUPPORTED.contains(&u));
        assert!(!u.evidence().is_empty());
    }

    // 2) ConvPath: 6f73de40 门 + 6f705120 3 模式真字节对拍 (Q3_emu_705120_conv_modes)
    assert!(!wireframe_gate(TERRAIN_CTX_DEFAULT_FLAGS));
    assert!(wireframe_gate(
        TERRAIN_CTX_DEFAULT_FLAGS | TERRAIN_FLAG_WIREFRAME_BIT
    ));
    assert!(!wireframe_gate(
        TERRAIN_CTX_DEFAULT_FLAGS
            | TERRAIN_FLAG_WIREFRAME_BIT
            | TERRAIN_FLAG_WIREFRAME_SUPPRESS_BIT
    ));
    assert_eq!(VA_CONV_5090_CALLERS.len(), 5);
    assert_eq!(
        convert_wireframe_indices(DRAW_MODE_TRIANGLES, &[10, 20, 30]),
        (DRAW_MODE_LINES, vec![10, 20, 20, 30, 30, 10])
    );
    assert_eq!(
        convert_wireframe_indices(DRAW_MODE_TRIANGLE_STRIP, &[0, 1, 2, 3]),
        (DRAW_MODE_LINES, vec![0, 1, 1, 2, 2, 0, 2, 1, 1, 3, 3, 2])
    );
    assert_eq!(
        convert_wireframe_indices(DRAW_MODE_LINES, &[5, 6, 7, 8]),
        (DRAW_MODE_LINES, vec![5, 6, 7, 8])
    );
    let d_wire = dispatch_indexed_draw(DRAW_MODE_TRIANGLES, &[10, 20, 30], 1, true, 42);
    assert_eq!(d_wire.out_mode, DRAW_MODE_LINES);
    assert_eq!(d_wire.bound_wire_mat, Some(42));
    assert_eq!(d_wire.stat_update, None);
    let d_solid = dispatch_indexed_draw(DRAW_MODE_TRIANGLES, &[10, 20, 30], 1, false, -1);
    assert_eq!(d_solid.out_mode, DRAW_MODE_TRIANGLES);
    assert_eq!(d_solid.stat_update, Some((1, 1, 1)));

    // 3) InlineEntryBand: FUN_6f715510 4x20 = 80 组真字节对拍 (Q3_emu_715510_blight_variation)
    for v in [0u32, 1, 7, 15] {
        for seed in 0u32..20 {
            let got = blight_variation_expand(v, seed);
            let exp = if v != 0 && v != 15 {
                v | 0x100
            } else {
                match seed % 18 {
                    16 => 0x10f,
                    17 => 0x100,
                    rem => rem | 0x300,
                }
            };
            assert_eq!(got, exp, "FUN_6f715510 mismatch v={v} seed={seed}");
        }
    }
    assert!(blight_render_enabled(TERRAIN_CTX_DEFAULT_FLAGS));
    assert!(!blight_render_enabled(
        TERRAIN_CTX_DEFAULT_FLAGS & !TERRAIN_FLAG_BLIGHT_BIT
    ));
    assert_eq!(
        BlightTextureState::fallback().fallback_args(),
        Some(BLIGHT_FALLBACK_ARGS)
    );
    let tex = BlightTextureState::from_loaded(99, 512, 256);
    assert!(tex.extended_atlas);
    let band = build_blight_inline_band(
        tex,
        &[
            (0, 0, [0, 0, 0, 0]),
            (1, 0, [BLIGHT_CORNER_BIT; 4]),
            (2, 0, [BLIGHT_CORNER_BIT, 0, 0, 0]),
        ],
        |c, _r| if c == 1 { 16 } else { 3 },
    );
    assert_eq!(band.tile_id, BLIGHT_TILE_ID);
    assert_eq!(band.sentinel_byte, BLIGHT_TILE_ID);
    assert_eq!(band.cells.len(), 2);
    assert_eq!(band.cells[0].variation_code, 0x10f);
    assert_eq!(band.cells[1].variation_code, 0x101);
    assert_eq!(
        blight_cell_mask([BLIGHT_CORNER_BIT, 0, BLIGHT_CORNER_BIT, 0]),
        5
    );
    assert!(should_draw_blight_inline_band(
        TERRAIN_CTX_DEFAULT_FLAGS,
        &band,
        false
    ));
    assert!(should_draw_blight_inline_band(
        TERRAIN_CTX_DEFAULT_FLAGS,
        &band,
        true
    ));

    let empty_band = build_blight_inline_band(tex, &[(0, 0, [0; 4])], |_, _| 0);
    assert_eq!(empty_band.sentinel_byte, BLIGHT_SORTED_SKIP_SENTINEL);
    assert!(!should_draw_blight_inline_band(
        TERRAIN_CTX_DEFAULT_FLAGS,
        &empty_band,
        true
    ));

    // 4) TileVariantFlagSource: FUN_6f6fe930 W > H 与 TGA/BLP 头 (Q3_emu_6fe930_wh_order)
    assert_eq!(VA_TEX_DIMS_6_CALLERS.len(), 6);
    assert!(tile_variant_flag_from_dims(512, 256));
    assert!(!tile_variant_flag_from_dims(256, 256));
    let mut tga = [0u8; 18];
    tga[0x0c..0x0e].copy_from_slice(&512u16.to_le_bytes());
    tga[0x0e..0x10].copy_from_slice(&256u16.to_le_bytes());
    assert_eq!(tga_header_dims(&tga), Some((512, 256)));
    let mut blp = [0u8; 20];
    blp[0x0c..0x10].copy_from_slice(&256u32.to_le_bytes());
    blp[0x10..0x14].copy_from_slice(&256u32.to_le_bytes());
    assert_eq!(blp_header_dims(&blp), Some((256, 256)));
}

// ── 4. Q4：全局粒子密度偏好三档 + 伴随 4 开关 + PRE2/PREM 接入 + RIBB 零消费 ──

#[test]
fn q4_particles_pref_tiers_switches_and_ribb_zero_consumption() {
    // 1) 三档与非法值精准位形 (Q4_emu_pref11_all_tiers)
    assert_eq!(particles_scale(0).to_bits(), 0x3e80_0000); // 0.25f
    assert_eq!(particles_scale(1).to_bits(), 0x3f00_0000); // 0.50f
    assert_eq!(particles_scale(2).to_bits(), 0x3f66_6666); // 0.90f (非 1.0f!)
    assert_eq!(particles_scale(3).to_bits(), 0x3f80_0000); // 1.00f
    assert_eq!(particles_scale(-1).to_bits(), 0x3f80_0000); // 1.00f

    let mut st = ParticlesPrefState::new_unapplied();
    assert_eq!(st.density_scale, PARTICLE_DENSITY_UNAPPLIED_INIT);
    assert!(!st.pref_applied);

    // FUN_6f19a2c0 范围校验 [0.0, 1.0] (Q4_emu_19a2c0_range_guard)
    assert!(st.set_density_checked(0.5));
    assert!(!st.set_density_checked(-0.1));
    assert_eq!(st.density_scale.to_bits(), 0x3f00_0000);
    assert!(!st.set_density_checked(1.1));
    assert_eq!(st.density_scale.to_bits(), 0x3f00_0000);
    assert!(st.set_density_checked(0.75));
    assert_eq!(st.density_scale.to_bits(), 0x3f40_0000);

    // 4 伴随开关 + 天气发射数
    for (val, exp_bits, exp_hi, exp_nz) in [
        (0, 0x3e80_0000u32, false, false),
        (1, 0x3f00_0000, false, true),
        (2, 0x3f66_6666, true, true),
        (3, 0x3f80_0000, true, true),
        (-1, 0x3f80_0000, true, true),
    ] {
        st.apply_particles_pref(val);
        assert!(st.pref_applied);
        assert!(st.weather_dirty);
        assert_eq!(st.density_scale.to_bits(), exp_bits);
        assert_eq!(st.weather_density.to_bits(), exp_bits);
        let sw = particles_pref_switches(val);
        assert_eq!(st.switches, sw);
        assert_eq!(sw.high_detail_bit11, exp_hi);
        assert_eq!(sw.weather_bit13, exp_nz);
        assert_eq!(sw.shore_waves_964, exp_nz);
        assert_eq!(sw.aux_bit12, exp_nz);
    }
    st.apply_particles_pref(0);
    assert_eq!(st.weather_emit_count(), 0, "Low 档关闭天气开关");
    st.apply_particles_pref(2);
    assert_eq!(st.weather_emit_count(), 900, "High 档 0.90f -> trunc(900)");

    // 2) PRE2 接入 density_scale（初值 1.0f，切到 Low 0.25f 发射减至 1/4）
    let seg0 = Particle2Segment::new(0.0, 0.5, 1, [255; 4], [255; 4], 1.0, 1.0, (0, 0), (0, 0));
    let seg1 = Particle2Segment::new(0.5, 1.0, 1, [255; 4], [255; 4], 1.0, 1.0, (0, 0), (0, 0));
    let desc = Particle2Desc {
        node_name: "P2".to_string(),
        node_object_id: 0,
        pivot: [0.0; 3],
        speed: 10.0,
        variation: 0.0,
        latitude_deg: 0.0,
        gravity: 0.0,
        lifespan: 1.0,
        emission_rate: 100.0,
        width: 1.0,
        length: 1.0,
        filter_mode: Particle2FilterMode::Blend,
        rows: 1,
        cols: 1,
        head_or_tail: Particle2HeadOrTail::Head,
        tail_length: 0.0,
        mid_time: 0.5,
        segments: [seg0, seg1],
        texture_id: 0,
        texture_slot: None,
        texture_wrap: 0,
        squirt: false,
        priority_plane: 0,
        unshaded: true,
        sort_far_z: false,
        line_emitter: false,
        unfogged: true,
        model_space: false,
        xy_quad: false,
        track_variation: None,
        track_latitude: None,
        track_emission_rate: None,
        track_gravity: None,
        track_length: None,
        track_speed: None,
        track_width: None,
        track_visibility: None,
    };
    let id_xform = [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ];
    let mut p2_full = Particle2Emitter::new(desc.clone(), 0x1234_5678);
    assert_eq!(p2_full.density_scale, 1.0);
    p2_full.step(0.1, &id_xform, 0.0, &[], None);
    assert_eq!(p2_full.particles.len(), 10);

    let mut p2_low = Particle2Emitter::new(desc, 0x1234_5678);
    assert!(!p2_low.set_density_scale(1.5));
    assert!(p2_low.set_density_scale(particles_scale(0))); // 0.25f
    p2_low.step(0.1, &id_xform, 0.0, &[], None);
    assert_eq!(p2_low.particles.len(), 2); // floor(0.25 * 100 * 0.1) = 2

    // 3) PREM 接入 density_scale (0x6f1991d8)
    let cone = cone_endpoints(
        [0.0, 0.0, 0.0],
        [10.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
        1.0,
        1.0,
    );
    let inp = PremInputs {
        rate: 40.0,
        lifetime: 1.0,
        gravity: 0.0,
        speed: 1.0,
        speed_scale: 1.0,
        base: 0.0,
        domain64: 0.0,
        domain6c: 0.0,
        emit_enabled: true,
        cone,
    };
    let mut prem_full = PremRing::new(32);
    let rep_full = prem_full.update(&inp, 100); // 40*0.1 = 4 + 1 末粒 = 5
    let mut prem_low = PremRing::new(32);
    let rep_low = prem_low.update_with_density(&inp, 100, particles_scale(0)); // 40*0.25*0.1 = 1 + 1 末粒 = 2
    assert_eq!(rep_full.spawned, 5);
    assert_eq!(rep_low.spawned, 2);

    // 4) RIBB 零消费契约：RibbonEmitter 无 density_scale，无论 ParticlesPrefState 如何切换均发射同数边
    let mut rib = RibbonEmitter::new_cleared();
    rib.configure(&RibbonConfig {
        emission_rate: 20.0,
        lifespan: 0.5,
        color_bgra: 0xffff_ffff,
        uv_rect: RIBB_DEFAULT_UV_RECT,
        rows: 1,
        cols: 1,
        texture_slot: 0,
        heights: None,
        gravity: 0.0,
        materials: vec![],
    });
    let m0 = NodeMat3x4::from_translation([0.0, 0.0, 0.0]);
    let m1 = NodeMat3x4::from_translation([10.0, 0.0, 0.0]);
    rib.set_node_matrix(&m0);
    st.apply_particles_pref(0); // 切至 Low 0.25f 不得影响 RIBB
    let r_rep = rib.update_with_matrix(100, &m1);
    assert_eq!(
        r_rep.emitted, 2,
        "RIBB 必须严格按 20*0.1=2 发射，不受 particles=Low 影响"
    );
}
