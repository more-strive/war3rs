//! 悬崖阴影投影呈现链与接缝逐点审计（E-0300 增补九/十/十一/二十三～四十消费；零新 REA job）。
//!
//! 验收面：
//! 1. DotA 真图：2,312 个特殊格仍全部进入既有特殊路径；悬崖主体（`FUN_6f736c20`）
//!    发射绘制数保持 2,233（`cliff_face_plan` 计数）。
//! 2. `ShadowProjection` 数据面：逐块计划（387 块；块矩形/quad UV 角序/节点 UV/掩码记录）
//!    与呈现状态分别断言：`data_present=true`、`presented=false`、`lighting_consumed=false`、
//!    `pending=shadow-pixel-grid-writer`；`ShadowMaskSource::Pending` 构造 GPU 结构化拒。
//! 3. 掩码显式供给验证链：16×16 RGBA8 掩码纹理、投影 sampler（LINEAR/LINEAR/ClampToEdge/单层）、
//!    投影 alpha-test 阈值 `0x3c808081` 与 blend；GPU 离屏双跑确定性。
//! 4. 掩码脏区更新：块级标脏恒整幅 `(0,0,16,16)`，像素矩形→块集。
//! 5. 接缝逐点审计：DotA 特殊格四角与最近悬崖节点顶点匹配，确定性摘要与零未匹配。
//! 6. 未闭合面不得标成已实现：裙边保持门 0 空操作；`lighting-consumed=no`。

mod common;

use std::path::{Path, PathBuf};

use common::sha256;
use war3::assetflow::AssetFlow;
use war3::mapload::{parse_w3e_terrain, MapArchive};
use war3::render::pollster;
use war3::render::terrain_cliff_band::{build_cliff_band, CliffBand, CliffBandCtx};
use war3::render::terrain_cliff_draw::{cliff_face_plan, plan_counts};
use war3::render::terrain_cliff_shadow::{
    block_rect, shadow_pass_plan, special_cell, CTX_FLAGS_CTOR, FLAG_PROJECTION_PASS,
};
use war3::render::terrain_cliff_types::CliffTypesTable;
use war3::render::terrain_fog_lut::{FogLutSet, FogOfWarColors, TABLE0_START_COLOR};
use war3::render::terrain_model_load::load_terrain_models;
use war3::render::terrain_normal::{full_z_pass, loadtail_normal_pass, CornerRecordLoad};
use war3::render::terrain_shadow_projection::{
    build_shadow_projection_plan, build_terrain_shadow_projection_plan, fill_mask_block,
    seam_audit, shadow_mask_sampler_descriptor, shadow_mask_upload_params, ProjectionGlStateSpec,
    ShadowMaskBlock, ShadowMaskSource, ShadowPending, ShadowProjectionBlock, ShadowProjectionError,
    ShadowProjectionGpu, ShadowProjectionPlan, ShadowProjectionStatus, MASK_FLAGS_16BPP,
    MASK_FLAGS_32BPP, MASK_RGBA8_BYTES, PROJECTION_ALPHA_THRESHOLD_BITS,
};
use war3::render::terrain_water_geom::MISCDATA_PATH;
use war3::render::wgpu;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const DOTA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/DotA v6.83d.w3x"
);
const CASCADE: [&str; 4] = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"];
const LAYER_CAP: u8 = 15;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn corpus_ready() -> bool {
    Path::new(DOTA).is_file() && CASCADE.iter().all(|n| Path::new(CORPUS).join(n).is_file())
}

fn asset_flow() -> Option<AssetFlow> {
    let paths: Vec<PathBuf> = CASCADE.iter().map(|n| Path::new(CORPUS).join(n)).collect();
    AssetFlow::open(&paths).ok()
}

fn warp_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = war3::render::headless_instance();
    match pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::None,
        force_fallback_adapter: true,
        compatible_surface: None,
        apply_limit_buckets: false,
    })) {
        Ok(adapter) => {
            assert_eq!(
                adapter.get_info().device_type,
                wgpu::DeviceType::Cpu,
                "要求 WARP 软件适配器"
            );
            let (device, queue) =
                pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                    .expect("request_device");
            Some((device, queue))
        }
        Err(e) => {
            eprintln!("SKIP_ENV: 投影 WARP 测试空转绿（{e:?}）");
            None
        }
    }
}

#[test]
fn shadow_projection_draws_vertices_after_the_u16_limit() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let make_block = |index, positions: Vec<[f32; 3]>| ShadowProjectionBlock {
        block: index,
        col: index as u32,
        row: 0,
        mask_index: 7 + index,
        rect: (0, 4, 0, 4),
        quad_uvs: vec![[0.5, 0.5]; positions.len()],
        quad_normals: vec![[0.0, 0.0, 1.0]; positions.len()],
        quad_positions: positions,
        quad_indices: vec![0, 1, 2],
        node_positions: vec![],
        node_normals: vec![],
        node_uvs: vec![],
        mask_record: None,
    };
    let plan = ShadowProjectionPlan {
        blocks: vec![
            make_block(0, vec![[2.0, 2.0, 0.5]; 65_536]),
            make_block(
                1,
                vec![[-0.8, -0.8, 0.5], [0.8, -0.8, 0.5], [0.0, 0.8, 0.5]],
            ),
        ],
        pass: shadow_pass_plan(CTX_FLAGS_CTOR, true, false, 0, &[Some(7), Some(8)], &[3, 3]),
        mask_count: 9,
    };
    let masks = ShadowMaskSource::Provided(
        (7..9)
            .map(|block| ShadowMaskBlock {
                block,
                pixels: [21, 70, 120, 255].repeat(MASK_RGBA8_BYTES / 4),
            })
            .collect(),
    );
    let view = [
        1.0, 0.0, 0.0, 0.0, //
        0.0, 1.0, 0.0, 0.0, //
        0.0, 0.0, 1.0, 0.0, //
        0.0, 0.0, 0.0, 1.0,
    ];
    let gpu = ShadowProjectionGpu::new(
        &device,
        &queue,
        &CliffBand::default(),
        &plan,
        &masks,
        wgpu::TextureFormat::Rgba8Unorm,
        &view,
        0,
    )
    .unwrap();
    let pixels = gpu
        .render_offscreen_rgba8(&device, &queue, 16, 16, wgpu::Color::TRANSPARENT)
        .unwrap();
    let center = (8 * 16 + 8) * 4;
    assert_eq!(&pixels[center..center + 4], &[21, 70, 120, 255]);
    assert_eq!(&pixels[..4], &[0; 4]);

    let colors = FogOfWarColors::from_miscdata(b"[FogOfWar]\nFoggedTerrain=255,120,70,21");
    let luts = FogLutSet::build(&colors, TABLE0_START_COLOR);
    let mut update = ShadowMaskBlock {
        block: 1,
        pixels: fill_mask_block(
            &luts,
            &[0; 256],
            &[128; 256],
            4,
            (0, 0, 16, 16),
            (0, 0),
            false,
            0,
        )
        .unwrap(),
    };
    assert_eq!(
        gpu.write_mask_block(&device, &queue, &update),
        Err(ShadowProjectionError::UnknownMaskRecord(1))
    );
    update.block = 8;
    gpu.write_mask_block(&device, &queue, &update).unwrap();
    update.pixels.pop();
    assert_eq!(
        gpu.write_mask_block(&device, &queue, &update),
        Err(ShadowProjectionError::MaskSizeInvalid {
            block: 1,
            mask_index: 8,
            bytes: MASK_RGBA8_BYTES - 1,
        })
    );
    let pixels = gpu
        .render_offscreen_rgba8(&device, &queue, 16, 16, wgpu::Color::TRANSPARENT)
        .unwrap();
    assert_eq!(&pixels[center..center + 4], &[120, 70, 21, 255]);
    assert_eq!(&pixels[..4], &[0; 4]);
}

struct DotaScene {
    band: CliffBand,
    records: Vec<CornerRecordLoad>,
    normals: Vec<[f32; 3]>,
    z_full: Vec<f32>,
    width: usize,
    height: usize,
}

fn dota_scene() -> Option<DotaScene> {
    if !corpus_ready() {
        return None;
    }
    let mut flow = asset_flow()?;
    let cslk = flow
        .read_asset(war3::render::terrain_cliff_types::CLIFF_TYPES_SLK_PATH)
        .ok()?;
    let cliff_types = CliffTypesTable::parse(&cslk).ok()?;
    let mut archive = MapArchive::open(Path::new(DOTA)).ok()?;
    let raw = archive.read(b"war3map.w3e").ok()?;
    let parsed = parse_w3e_terrain(&raw).ok()?;
    let refs = cliff_types.ref_rows(&parsed.ref_ids).ok()?;
    let (a, b) = parsed.tail10?;
    let origin = (f32::from_bits(a), f32::from_bits(b));
    let width = parsed.width as usize;
    let records = parsed
        .tiles
        .iter()
        .enumerate()
        .map(|(i, t)| CornerRecordLoad::from_w3e(i as u32, parsed.width, t, origin))
        .collect::<Vec<_>>();
    let normals = loadtail_normal_pass(&records, width, parsed.height as usize, LAYER_CAP);
    let ctx = CliffBandCtx::new(
        &records,
        &normals,
        parsed.width,
        parsed.height,
        origin,
        u32::from(LAYER_CAP),
    )
    .ok()?;
    let mut src = |p: &str| flow.read_asset(p);
    let (scan, pool, _cache) = load_terrain_models(
        &records,
        parsed.width,
        parsed.height,
        &refs,
        LAYER_CAP,
        &mut src,
    );
    let band = build_cliff_band(&ctx, &scan, &pool, &refs, &mut src);
    let z_full = full_z_pass(&records, width, LAYER_CAP);
    Some(DotaScene {
        band,
        records,
        normals,
        z_full,
        width,
        height: parsed.height as usize,
    })
}

/// 1) DotA 2312 特殊格 + 2233 悬崖主体发射计数（既有诊断基线）。
#[test]
fn dota_special_cells_and_cliff_body_counts_hold() {
    let Some(scene) = dota_scene() else {
        eprintln!("SKIP_ENV: 缺 DotA 或安装档");
        return;
    };
    // 特殊格 (FUN_6f72d060 四路真值)：DotA 2312 格。
    let w_cells = scene.width - 1;
    let h_cells = scene.height - 1;
    let mut special = 0usize;
    for row in 0..h_cells {
        for col in 0..w_cells {
            if special_cell(
                &scene.records,
                scene.width,
                col as u32,
                row as u32,
                LAYER_CAP,
            ) {
                special += 1;
            }
        }
    }
    assert_eq!(special, 2312, "DotA 特殊格诊断基线");
    // 悬崖主体发射（FUN_6f736c20）：draws 保持 2233。
    let face = cliff_face_plan(&scene.band);
    let counts = plan_counts(&face);
    assert_eq!(counts.draws, 2233, "DotA 悬崖主体提交计数基线");
    assert_eq!(counts.emits, 2233);
    // 裙边保持门 0 空操作（不发射实体；只留调用点）。
    let skirt = face
        .iter()
        .filter(|op| {
            matches!(
                op,
                war3::render::terrain_cliff_draw::CliffDrawOp::Skirt { gate: 0, .. }
            )
        })
        .count();
    assert_eq!(skirt, scene.band.entries().count(), "裙边门=0 恒早退");
    assert_eq!(scene.band.blocks.len(), 387, "DotA 块数基线");
}

/// 2) 投影数据面 vs 呈现状态分开断言。
#[test]
fn shadow_projection_data_plane_and_status_are_separate() {
    let Some(scene) = dota_scene() else {
        eprintln!("SKIP_ENV: 缺 DotA 或安装档");
        return;
    };
    let plan = build_shadow_projection_plan(
        &scene.band,
        &scene.records,
        &scene.z_full,
        &scene.normals,
        scene.width as u32,
        LAYER_CAP,
        CTX_FLAGS_CTOR,
        0,
    )
    .expect("DotA 投影计划");
    // 数据面断言：387 块全部有条目；块表 1024 条掩码记录；pass 门开。
    assert_eq!(plan.blocks.len(), 387, "投影块数=带块数");
    assert_eq!(plan.mask_count, 1024, "全块表 32×32=1024 掩码记录");
    assert!(plan.pass.runs, "FUN_6f737620 门 ctx+0x970&0x80 ∧ visible");
    assert_eq!(
        CTX_FLAGS_CTOR & FLAG_PROJECTION_PASS,
        FLAG_PROJECTION_PASS,
        "构造旗项目标位 7 恒 1"
    );
    assert_eq!(plan.pass.fallback, Some((0, 0)), "主 pass 回退调用 (0,0)");
    // 逐块检查：矩形、quad UV/索引/掩码记录；UV 与角序 TL,TR,BL,BR 一致。
    let mut quad_draw_blocks = 0usize;
    for b in &plan.blocks {
        let (lo30, hi30, lo34, hi34) = b.rect;
        let _ = (lo30, hi30, lo34, hi34);
        assert_eq!(
            b.rect,
            block_rect(
                (scene.width - 1) as u32,
                (scene.height - 1) as u32,
                b.col,
                b.row
            ),
            "块矩形=FUN_6f725030"
        );
        let cells = ((hi34 - lo34) * (hi30 - lo30)) as usize;
        assert_eq!(b.quad_positions.len(), cells * 4, "块级 quad 顶点数=4×格数");
        assert_eq!(b.quad_uvs.len(), cells * 4, "块级 UV 与位置逐点对应");
        assert!(
            b.quad_indices.len() <= cells * 6 && b.quad_indices.len() % 6 == 0,
            "块级索引=非特殊格六索引"
        );
        assert!(b.mask_record.is_some(), "块表内掩码记录在位");
        let mr = b.mask_record.unwrap();
        assert_eq!(mr.col, b.col);
        assert_eq!(mr.row, b.row);
        assert_eq!((mr.texture.width, mr.texture.height), (16, 16));
        assert_eq!(mr.texture.flags, MASK_FLAGS_32BPP);
        // UV 首格角序：(U0,V0),(U1,V0),(U0,V1),(U1,V1)。
        assert!(b.quad_uvs[1][0] > b.quad_uvs[0][0]);
        assert!(b.quad_uvs[2][1] > b.quad_uvs[0][1]);
        if !b.quad_indices.is_empty() {
            quad_draw_blocks += 1;
            // 节点 UV 与节点工作位置逐点对应。
            for (ni, node_pos) in b.node_positions.iter().enumerate() {
                assert_eq!(b.node_uvs[ni].len(), node_pos.len());
                assert_eq!(b.node_normals[ni].len(), node_pos.len());
            }
        }
    }
    assert!(quad_draw_blocks > 0, "DotA 应有块级 quad 段");
    let terrain_plan = build_terrain_shadow_projection_plan(
        &scene.band,
        &scene.records,
        &scene.z_full,
        &scene.normals,
        scene.width as u32,
        LAYER_CAP,
        CTX_FLAGS_CTOR,
        0,
    )
    .expect("DotA 全图投影计划");
    assert_eq!(terrain_plan.blocks.len(), 1024);
    assert_eq!(terrain_plan.mask_count, 1024);
    assert!(terrain_plan.pass.runs);
    assert_eq!(terrain_plan.pass.fallback, None);
    assert_eq!(terrain_plan.pass.blocks.len(), 1024);
    let mut full_ground_blocks = 0;
    for (mask_index, block) in terrain_plan.blocks.iter().enumerate() {
        assert_eq!(block.mask_index, mask_index);
        if block.block == scene.band.blocks.len() {
            let (col0, col1, row0, row1) = block.rect;
            let ground_cells = (row0..row1)
                .flat_map(|row| (col0..col1).map(move |col| (col, row)))
                .filter(|&(col, row)| {
                    !special_cell(&scene.records, scene.width, col, row, LAYER_CAP)
                })
                .count();
            assert_eq!(block.quad_indices.len(), ground_cells * 6);
            full_ground_blocks += usize::from(ground_cells == 16);
            assert!(block.node_positions.is_empty());
        } else {
            let mut actual = block.clone();
            let mut expected = plan.blocks[block.block].clone();
            // Real cliff normals can contain NaNs. Compare their stored bits.
            let actual_normals = std::mem::take(&mut actual.node_normals);
            let expected_normals = std::mem::take(&mut expected.node_normals);
            assert_eq!(actual_normals.len(), expected_normals.len());
            for (actual, expected) in actual_normals.iter().zip(&expected_normals) {
                assert_eq!(actual.len(), expected.len());
                for (&actual, &expected) in actual.iter().zip(expected) {
                    assert_eq!(actual.map(f32::to_bits), expected.map(f32::to_bits));
                }
            }
            assert_eq!(actual, expected);
        }
    }
    assert!(full_ground_blocks > 0);
    // 掩码脏区更新：块级标脏恒整幅 (0,0,16,16)。
    let mut masks = war3::render::terrain_fog_mask::MaskSet::new();
    let all: Vec<(u32, u32)> = (0..32).flat_map(|c| (0..32).map(move |r| (c, r))).collect();
    masks.rebuild(&all, 0);
    assert_eq!(masks.len(), 1024);
    masks.mark_block(7);
    let up = masks.upload(7).expect("标脏后可上传");
    assert_eq!(up.rect, Some([0, 0, 16, 16]), "块级标脏恒整幅");
    let hit = masks.mark_rect([16, 32, 48, 64], 129);
    assert_eq!(
        hit,
        war3::render::terrain_fog_mask::dirty_blocks_for_rect([16, 32, 48, 64], 129)
    );
    // 呈现状态：数据面在、呈现不在、光照未消费、未决面明确。
    let st = ShadowProjectionStatus::from_plan(Some(&plan));
    assert!(st.data_present);
    assert!(!st.presented, "掩码像素源未闭：不得宣称呈现");
    assert!(!st.lighting_consumed, "地形/悬崖法线光照施加站未闭");
    assert_eq!(st.pending, Some(ShadowPending::ShadowPixelGridWriter));
    assert_eq!(
        st.audit_fields(),
        "shadow-data-present=yes shadow-presented=no lighting-consumed=no shadow-pending=shadow-pixel-grid-writer"
    );
    // Pending 源构造 GPU：结构化拒，不造默认掩码。
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let vp = [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ];
    let err = ShadowProjectionGpu::new(
        &device,
        &queue,
        &scene.band,
        &plan,
        &ShadowMaskSource::Pending(ShadowPending::ShadowPixelGridWriter),
        wgpu::TextureFormat::Rgba8Unorm,
        &vp,
        0,
    )
    .err()
    .expect("Pending 掩码源必须拒绝");
    assert!(matches!(
        err,
        ShadowProjectionError::MaskPending(ShadowPending::ShadowPixelGridWriter)
    ));
}

/// 3) 掩码显式供给验证链：GPU 构建、双跑确定性、投影状态表与采样器契约。
#[test]
fn shadow_projection_gpu_explicit_mask_chain_is_deterministic() {
    let Some(scene) = dota_scene() else {
        eprintln!("SKIP_ENV: 缺 DotA 或安装档");
        return;
    };
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let plan = build_shadow_projection_plan(
        &scene.band,
        &scene.records,
        &scene.z_full,
        &scene.normals,
        scene.width as u32,
        LAYER_CAP,
        CTX_FLAGS_CTOR,
        0,
    )
    .expect("DotA 投影计划");
    // 只用首块构建验证 GPU 链（其余块数据面已在上测覆盖）。
    let small = ShadowProjectionPlan {
        blocks: plan.blocks[..1].to_vec(),
        pass: plan.pass.clone(),
        mask_count: plan.mask_count,
    };
    let mask_index = small.blocks[0].mask_index as u32;
    // 显式 16×16 掩码：中心 alpha=255，边缘 alpha=0（测试 alpha-test discard）。
    let mut pixels = vec![0u8; MASK_RGBA8_BYTES];
    for y in 4..12 {
        for x in 4..12 {
            let at = (y * 16 + x) * 4;
            pixels[at..at + 4].copy_from_slice(&[200, 150, 100, 255]);
        }
    }
    let masks = ShadowMaskSource::Provided(vec![ShadowMaskBlock {
        block: mask_index,
        pixels: pixels.clone(),
    }]);
    // 视图矩阵：首块原点映射到 NDC 原点附近（仅用于覆盖 draw 路径）。
    let rect = small.blocks[0].rect;
    let ox = rect.0 as f32 * 128.0;
    let oy = rect.2 as f32 * 128.0;
    let sx = 2.0 / 512.0;
    let sy = -2.0 / 512.0;
    // 列主序：x' = sx*(x-ox), y' = sy*(y-oy)
    let vp = [
        sx,
        0.0,
        0.0,
        0.0, //
        0.0,
        sy,
        0.0,
        0.0, //
        0.0,
        0.0,
        0.0,
        0.0, //
        -(sx * ox) - 1.0,
        -(sy * oy) + 1.0,
        0.0,
        1.0,
    ];
    let build = || {
        ShadowProjectionGpu::new(
            &device,
            &queue,
            &scene.band,
            &small,
            &masks,
            wgpu::TextureFormat::Rgba8Unorm,
            &vp,
            0,
        )
        .expect("显式掩码投影管线")
    };
    let gpu = build();
    assert!(gpu.draw_count() > 0, "应含块级 quad 与节点组绘制项");
    let run = || {
        gpu.render_offscreen_rgba8(
            &device,
            &queue,
            32,
            32,
            wgpu::Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.0,
            },
        )
        .expect("离屏渲染")
    };
    let a = run();
    let b = run();
    assert_eq!(a, b, "投影 GPU 双跑逐位确定");
    assert_eq!(a.len(), 32 * 32 * 4);
    // 投影状态表（E-0300 增补十 B）：record 0 / unit 1 / blend 2 / alpha 4/255 / six bits。
    let spec = ProjectionGlStateSpec::from_tables().expect("投影状态表");
    assert_eq!(spec.blend_mode, 2);
    assert_eq!(spec.blend_factors, (0x0302, 0x0303));
    assert_eq!(spec.unit_mode, 1);
    assert_eq!(spec.alpha_ref, 4);
    assert_eq!(spec.alpha_threshold_bits, PROJECTION_ALPHA_THRESHOLD_BITS);
    assert_eq!(spec.effective, [true; 6]);
    assert_eq!(spec.depth_compare, wgpu::CompareFunction::LessEqual);
    assert!(spec.depth_write);
    assert_eq!(spec.cull_mode, Some(wgpu::Face::Back));
    // 掩码采样器：LINEAR/LINEAR、CLAMP_TO_EDGE、单层；32bpp/16bpp 上传参数相同。
    let s = shadow_mask_sampler_descriptor(0);
    assert_eq!(s.mag_filter, wgpu::FilterMode::Linear);
    assert_eq!(s.min_filter, wgpu::FilterMode::Linear);
    assert_eq!(s.mipmap_filter, wgpu::MipmapFilterMode::Nearest);
    assert_eq!(s.address_mode_u, wgpu::AddressMode::ClampToEdge);
    assert_eq!(s.address_mode_v, wgpu::AddressMode::ClampToEdge);
    assert_eq!(s.lod_max_clamp, 0.0);
    assert_eq!(shadow_mask_upload_params(0), Some((0x2601, 0x2601, 1)));
    assert_eq!(shadow_mask_upload_params(1), Some((0x2601, 0x2601, 1)));
    // 验证面：32bpp 掩码填充由显式 A/B 网格推导 16×16 RGBA8 字节。
    let miscdata = asset_flow()
        .expect("安装档生效链")
        .read_asset(MISCDATA_PATH)
        .expect("生效 UI MiscData");
    let colors = FogOfWarColors::from_miscdata(&miscdata);
    let luts = FogLutSet::build(&colors, TABLE0_START_COLOR);
    let grid = vec![0x00u8; 16 * 16 * 4]; // 4 格宽 × 4 格高 ShadowPixel 网格
    let dirty = vec![128u8; 16 * 16]; // 查表中点 FoggedTerrain
    let filled = fill_mask_block(&luts, &grid, &dirty, 4, (0, 0, 16, 16), (0, 0), false, 0)
        .expect("掩码填充");
    assert_eq!(filled.len(), MASK_RGBA8_BYTES);
    assert_eq!(&filled[..4], &[16, 16, 32, 170]);
    assert_eq!(MASK_FLAGS_16BPP, 0x21);
    // 16bpp 掩码也展开为 16×16 RGBA8。
    let filled16 = fill_mask_block(&luts, &grid, &dirty, 4, (0, 0, 16, 16), (0, 0), false, 1)
        .expect("16bpp 掩码填充");
    assert_eq!(filled16.len(), MASK_RGBA8_BYTES);
}

/// 4) 接缝逐点审计：特殊格四角最近悬崖顶点、确定性摘要、未匹配数。
#[test]
fn seam_audit_is_deterministic_and_reports_boundary_differences() {
    let Some(scene) = dota_scene() else {
        eprintln!("SKIP_ENV: 缺 DotA 或安装档");
        return;
    };
    let a = seam_audit(
        &scene.band,
        &scene.records,
        &scene.z_full,
        scene.width as u32,
        LAYER_CAP,
        4.0,
    );
    let b = seam_audit(
        &scene.band,
        &scene.records,
        &scene.z_full,
        scene.width as u32,
        LAYER_CAP,
        4.0,
    );
    assert_eq!(a, b, "接缝审计确定性");
    assert_eq!(a.special_cells, 2312, "特殊格计数=诊断基线");
    assert_eq!(a.points.len(), 2312 * 4, "逐格四角逐点输出");
    assert_eq!(a.unmatched, 0, "每个特殊格角附近都有悬崖节点顶点");
    assert!(a.max_distance.is_finite());
    // 规范行与摘要确定性。
    let lines = a.lines();
    assert_eq!(lines.len(), a.points.len());
    assert!(lines[0].starts_with("S "));
    let joined = lines.join("\n");
    assert_eq!(hex(&sha256(joined.as_bytes())).len(), 64);
    assert_eq!(a.digest.len(), 64);
    let s = a.summary();
    assert!(s.contains(&format!("seam-special={}", a.special_cells)));
    assert!(s.contains(&format!("seam-points={}", a.points.len())));
    assert!(s.contains(&format!("seam-unmatched={}", a.unmatched)));
    assert!(s.contains(&format!("seam-sha={}", a.digest)));
    // 逐点字段：角号 0..4、地表坐标有限、阈值标记一致。
    for p in &a.points {
        assert!(p.corner < 4);
        assert!(p.ground.iter().all(|v| v.is_finite()));
        assert_eq!(p.beyond_threshold, p.distance > a.threshold);
        if let Some(c) = p.cliff {
            let d = ((p.ground[0] - c[0]).powi(2)
                + (p.ground[1] - c[1]).powi(2)
                + (p.ground[2] - c[2]).powi(2))
            .sqrt();
            assert!((d - p.distance).abs() < 1e-4, "最近点距离与坐标一致");
        }
    }
}
