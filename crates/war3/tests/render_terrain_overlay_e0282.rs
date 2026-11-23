//! 覆盖层 GPU 通道验收（E-0252 装配面+E-0282 R1′ 收口消费；C2 首刀，
//! 2026-11-19）。
//!
//! 验收面：
//! 1. 装配锚：桶分组（dword/脏区两版+替代支特桶+SKIP）、四角顶点
//!    （z=角点高度+2.0、attr 12B 直拷）、三角剖分
//!    {i,i+1,i+2, i+2,i+1,i+3}（E-0282 五期 M）、错误面双臂；
//! 2. wire24（PTYP=2 24B）位级 roundtrip；
//! 3. 桶纹理计划：纯色桶色/α 表钉值+越界拒绝；
//! 4. GPU（WARP CPU 适配器）==CPU oracle 位级+双跑同哈希+空计划差分。

mod common;

use war3::render::terrain_art::TerrainTexturePayload;
use war3::render::terrain_mesh::{cell_of_index, TerrainMesh, TerrainVertex, TileLayout};
use war3::render::terrain_overlay::{
    overlay_opaque_oracle, OverlayBucketTexture, OverlayCornerSources, OverlayCoverage,
    OverlayMeshError, OverlayTexturePlan, OverlayVertex, TerrainOverlayGpu, TerrainOverlayMesh,
    FN_BUCKET_GROUP, FN_BUCKET_TEX_TABLE, FN_GEOSET_REGISTER, FN_GROUND_MESH_PRODUCER,
    FN_GROUND_REBUILD, OVERLAY_BUCKET_COUNT,
};

fn synth_mesh(w: u32, h: u32) -> TerrainMesh {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for idx in 0..(w as usize * h as usize) {
        let (col, row) = cell_of_index(idx, w, h, TileLayout::RowMajor);
        let (x, y) = (col as f32, row as f32);
        let base = vertices.len() as u32;
        for (cx, cy) in [(x, y), (x + 1.0, y), (x + 1.0, y + 1.0), (x, y + 1.0)] {
            vertices.push(TerrainVertex {
                x: cx,
                y: cy,
                ground14: 0,
                rec3_flags: 0,
                level_nibble: 0,
                byte9: 0,
                byte10: 0,
            });
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    TerrainMesh {
        layout: TileLayout::RowMajor,
        width: w,
        height: h,
        vertices,
        indices,
    }
}

fn synth_corners(w: u32, h: u32) -> (Vec<f32>, Vec<[u8; 12]>) {
    let n = (w as usize + 1) * (h as usize + 1);
    let z = (0..n).map(|i| i as f32 * 0.25).collect();
    let attrs = (0..n).map(|i| [(i % 251) as u8; 12]).collect();
    (z, attrs)
}

#[test]
fn assembly_bucket_grouping_and_triangulation() {
    // 2×2 网格：byte→桶=dword 版位集 {bit0→4,bit1→2,bit2→1,bit3→8}。
    // 0x01→桶 4；0x03→桶 6；0x00→SKIP；0x80→特桶 0x10。
    let mesh = synth_mesh(2, 2);
    let (z, attrs) = synth_corners(2, 2);
    let coverage = OverlayCoverage {
        bytes: vec![0x01, 0x03, 0x00, 0x80],
        alternate: false,
        dirty_version: false,
    };
    let corners = OverlayCornerSources {
        z: &z,
        attrs: &attrs,
    };
    let ov = TerrainOverlayMesh::build(&mesh, &coverage, &corners).expect("装配");
    // tile 2（0x00）SKIP 不入组：顶点=3 tile×4。
    assert_eq!(ov.vertices.len(), 12);
    assert_eq!(ov.tile_buckets, vec![4, 6, u32::MAX, 0x10]);
    // 桶 4=tile0 六索引（E-0282 五期 M 三角剖分）。
    assert_eq!(ov.bucket_indices[4], vec![0, 1, 2, 2, 1, 3]);
    // 桶 6=tile1（base=4）。
    assert_eq!(ov.bucket_indices[6], vec![4, 5, 6, 6, 5, 7]);
    // 特桶 0x10=tile3（base=8）。
    assert_eq!(ov.bucket_indices[0x10], vec![8, 9, 10, 10, 9, 11]);
    assert_eq!(ov.index_count(), 18);
    // z=角点高度+2.0（角点寻址 row×(w+1)+col；tile0 角 (0,0)=z[0]）。
    assert_eq!(ov.vertices[0].pos, [0.0, 0.0, 2.0]);
    // 角序=角偏移表 DAT_6fa583c4/d4 序 TL,TR,BL,BR（E-0298 八期 X「四角环」
    // ——与三角剖分 {i,i+1,i+2, i+2,i+1,i+3} 配对铺满方格；2026-11-23
    // E-0300 消费刀勘正：原钉 BR,BL 互换序=左楔形漏画缺陷）。
    assert_eq!(ov.vertices[1].pos, [1.0, 0.0, 2.25]);
    assert_eq!(ov.vertices[2].pos, [0.0, 1.0, 2.75], "BL=cid 1*3+0");
    assert_eq!(ov.vertices[3].pos, [1.0, 1.0, 3.0], "BR=cid 1*3+1");
    // attr 直拷（角点 i 全 i%251）。
    assert_eq!(ov.vertices[0].corner_attr, [0u8; 12]);
    assert_eq!(ov.vertices[2].corner_attr, [3u8; 12]);
    assert_eq!(ov.vertices[3].corner_attr, [4u8; 12]);
}

#[test]
fn assembly_dirty_version_and_alternate() {
    let mesh = synth_mesh(2, 1);
    let (z, attrs) = synth_corners(2, 1);
    let corners = OverlayCornerSources {
        z: &z,
        attrs: &attrs,
    };
    // 脏区版常规支位集 {bit1→4,bit2→2,bit3→1,bit5→8}：0x02→桶 4。
    let cov = OverlayCoverage {
        bytes: vec![0x02, 0x08],
        alternate: false,
        dirty_version: true,
    };
    let ov = TerrainOverlayMesh::build(&mesh, &cov, &corners).expect("装配");
    assert_eq!(ov.tile_buckets, vec![4, 1]);
    // 替代支（dword 版）：bit4 门+bit5=桶 17/19；bit5-only=桶 18。
    let cov = OverlayCoverage {
        bytes: vec![0x10, 0x20],
        alternate: true,
        dirty_version: false,
    };
    let ov = TerrainOverlayMesh::build(&mesh, &cov, &corners).expect("装配");
    assert_eq!(ov.tile_buckets, vec![0x11, 0x12]);
}

#[test]
fn assembly_error_faces() {
    let mesh = synth_mesh(2, 1);
    let (z, attrs) = synth_corners(2, 1);
    // 覆盖字节长度不符。
    let cov = OverlayCoverage {
        bytes: vec![0x01],
        alternate: false,
        dirty_version: false,
    };
    let corners = OverlayCornerSources {
        z: &z,
        attrs: &attrs,
    };
    assert_eq!(
        TerrainOverlayMesh::build(&mesh, &cov, &corners),
        Err(OverlayMeshError::CoverageLen { got: 1, expect: 2 })
    );
    // 角点源长度不符（(2+1)×(1+1)=6；供给 5）。
    let bad = OverlayCornerSources {
        z: &z[..5],
        attrs: &attrs,
    };
    let cov = OverlayCoverage {
        bytes: vec![0x01, 0x01],
        alternate: false,
        dirty_version: false,
    };
    assert_eq!(
        TerrainOverlayMesh::build(&mesh, &cov, &bad),
        Err(OverlayMeshError::CornerLen { got: 5, expect: 6 })
    );
}

#[test]
fn wire24_roundtrip_ptyp2() {
    let v = OverlayVertex {
        pos: [1.5, -2.25, 3.0],
        corner_attr: [
            0x00, 0x00, 0x80, 0x3f, 0x00, 0x00, 0x80, 0xbf, 0x00, 0x00, 0x80, 0x3f,
        ],
    };
    let w = v.wire24();
    // pos3f。
    assert_eq!(&w[0..4], &1.5f32.to_le_bytes());
    assert_eq!(&w[4..8], &(-2.25f32).to_le_bytes());
    assert_eq!(&w[8..12], &3.0f32.to_le_bytes());
    // 三 dword（法线域直拷）。
    assert_eq!(&w[12..16], &1.0f32.to_le_bytes());
    assert_eq!(&w[16..20], &(-1.0f32).to_le_bytes());
    assert_eq!(&w[20..24], &1.0f32.to_le_bytes());
}

#[test]
fn bucket_texture_plan_pure_color_pinned() {
    // 色表 DAT_6fb6a558=[黑,白,ff0000,00ff00,…]/α 表 DAT_6fa54518 零桥
    // 钉值（LE 三字节+α 原值直存承载——通道序显示解释沿留）。
    assert_eq!(
        OverlayTexturePlan::pure_color_rgba(0x10, 0),
        Some([0x00, 0x00, 0x00, 0x40])
    );
    assert_eq!(
        OverlayTexturePlan::pure_color_rgba(0x10, 1),
        Some([0xff, 0xff, 0xff, 0x80])
    );
    assert_eq!(
        OverlayTexturePlan::pure_color_rgba(0x10, 2),
        Some([0x00, 0x00, 0xff, 0xc0])
    );
    assert_eq!(
        OverlayTexturePlan::pure_color_rgba(0x13, 3),
        Some([0x00, 0xff, 0x00, 0xff])
    );
    // 越界：桶 ≥0x14/类 ≥4。
    assert_eq!(OverlayTexturePlan::pure_color_rgba(0x14, 0), None);
    assert_eq!(OverlayTexturePlan::pure_color_rgba(0x10, 4), None);
    // 计划验证：tile 槽越界。
    let mut plan = OverlayTexturePlan::empty();
    plan.buckets[4] = Some(OverlayBucketTexture::TileSlot(2));
    assert!(plan.validate(3).is_ok());
    assert!(plan.validate(2).is_err());
    plan.buckets[0x10] = Some(OverlayBucketTexture::PureColor { class: 4 });
    assert!(plan.validate(3).is_err());
}

#[test]
fn opaque_oracle_center_texel_and_skip() {
    let mesh = synth_mesh(2, 1);
    let (z, attrs) = synth_corners(2, 1);
    let corners = OverlayCornerSources {
        z: &z,
        attrs: &attrs,
    };
    let cov = OverlayCoverage {
        bytes: vec![0x01, 0x00],
        alternate: false,
        dirty_version: false,
    };
    let ov = TerrainOverlayMesh::build(&mesh, &cov, &corners).expect("装配");
    let payloads = vec![
        synth_payload(0, [255, 0, 0, 255]),
        synth_payload(1, [0, 255, 0, 255]),
    ];
    let mut plan = OverlayTexturePlan::empty();
    plan.buckets[4] = Some(OverlayBucketTexture::TileSlot(0));
    plan.buckets[0x10] = Some(OverlayBucketTexture::PureColor { class: 2 });
    let oracle = overlay_opaque_oracle(&ov, &plan, &payloads).expect("oracle");
    // tile0=桶 4→槽 0 中心纹素红；tile1=SKIP→零色。
    assert_eq!(oracle, vec![255, 0, 0, 255, 0, 0, 0, 0]);
    // 未绑定桶（tile 入桶但该桶计划 None）=零色（绑定面=空桶 0x11 使
    // 画布非空——构造期拒绝面另测）。
    let mut plan_unbound = OverlayTexturePlan::empty();
    plan_unbound.buckets[0x11] = Some(OverlayBucketTexture::PureColor { class: 0 });
    let oracle = overlay_opaque_oracle(&ov, &plan_unbound, &payloads).expect("oracle");
    assert_eq!(oracle, vec![0u8; 8]);
}

fn synth_payload(slot: usize, color: [u8; 4]) -> TerrainTexturePayload {
    TerrainTexturePayload {
        slot,
        tile_id: format!("T{slot}"),
        blp_path: format!("none\\T{slot}.blp"),
        width: 2,
        height: 2,
        rgba: color.repeat(4),
    }
}

fn warp_device() -> Option<(war3::render::wgpu::Device, war3::render::wgpu::Queue)> {
    let instance = war3::render::headless_instance();
    match war3::render::pollster::block_on(instance.request_adapter(
        &war3::render::wgpu::RequestAdapterOptions {
            power_preference: war3::render::wgpu::PowerPreference::None,
            force_fallback_adapter: true,
            compatible_surface: None,
            apply_limit_buckets: false,
        },
    )) {
        Ok(adapter) => {
            let info = adapter.get_info();
            assert_eq!(
                info.device_type,
                war3::render::wgpu::DeviceType::Cpu,
                "无头验收要求软件适配器，枚举到 {info:?}"
            );
            let (device, queue) = war3::render::pollster::block_on(
                adapter.request_device(&war3::render::wgpu::DeviceDescriptor::default()),
            )
            .expect("request_device");
            Some((device, queue))
        }
        Err(e) => {
            eprintln!("skip-with-reason: WARP 适配器不可得（{e:?}）");
            None
        }
    }
}

#[test]
fn gpu_oracle_parity_and_determinism() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    // 3×2 网格：桶 4/桶 6/特桶 0x10/桶 1（脏区版）/SKIP 混布。
    let mesh = synth_mesh(3, 2);
    let (z, attrs) = synth_corners(3, 2);
    let corners = OverlayCornerSources {
        z: &z,
        attrs: &attrs,
    };
    let cov = OverlayCoverage {
        bytes: vec![0x01, 0x03, 0x00, 0x80, 0x02, 0x04],
        alternate: false,
        dirty_version: false,
    };
    let ov = TerrainOverlayMesh::build(&mesh, &cov, &corners).expect("装配");
    let payloads = vec![
        synth_payload(0, [255, 0, 0, 255]),
        synth_payload(1, [0, 255, 0, 255]),
    ];
    let mut plan = OverlayTexturePlan::empty();
    plan.buckets[4] = Some(OverlayBucketTexture::TileSlot(0));
    plan.buckets[6] = Some(OverlayBucketTexture::TileSlot(1));
    plan.buckets[1] = Some(OverlayBucketTexture::TileSlot(0));
    plan.buckets[0x10] = Some(OverlayBucketTexture::PureColor { class: 2 });

    let oracle = overlay_opaque_oracle(&ov, &plan, &payloads).expect("oracle");

    let render = |plan: &OverlayTexturePlan| -> Vec<u8> {
        let gpu = TerrainOverlayGpu::new(
            &device,
            &queue,
            &ov,
            war3::render::wgpu::TextureFormat::Rgba8Unorm,
            plan,
            &payloads,
            0x4e,
        )
        .expect("GPU 构造");
        gpu.render_offscreen_rgba8(&device, &queue, 3, 2, wgpu_clear_black())
            .expect("离屏渲染")
    };
    let a1 = render(&plan);
    let a2 = render(&plan);
    assert_eq!(
        common::sha256(&a1),
        common::sha256(&a2),
        "双跑同哈希（覆盖层通道确定性）"
    );
    assert_eq!(a1, oracle, "GPU==CPU oracle 位级");
    // 全解绑差分：绑定面=空桶 0x11（画布非空、零 tile 命中）→全零帧
    // （SKIP/未绑定桶=clear 黑；空计划=画布构造期拒绝，另测）。
    let mut plan_zero = OverlayTexturePlan::empty();
    plan_zero.buckets[0x11] = Some(OverlayBucketTexture::PureColor { class: 0 });
    let empty = render(&plan_zero);
    assert_ne!(
        common::sha256(&a1),
        common::sha256(&empty),
        "全解绑差分非零"
    );
    assert_eq!(empty, vec![0u8; 3 * 2 * 4]);
    // 空计划=构造期结构化拒绝（NoTextures 单源）。
    assert!(TerrainOverlayGpu::new(
        &device,
        &queue,
        &ov,
        war3::render::wgpu::TextureFormat::Rgba8Unorm,
        &OverlayTexturePlan::empty(),
        &payloads,
        0x4e,
    )
    .is_err());
}

fn wgpu_clear_black() -> war3::render::wgpu::Color {
    war3::render::wgpu::Color {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.0,
    }
}

#[test]
fn constants_pinned() {
    assert_eq!(FN_GROUND_REBUILD, 0x6f71_78d0);
    assert_eq!(FN_GROUND_MESH_PRODUCER, 0x6f71_8a70);
    assert_eq!(FN_BUCKET_GROUP, 0x6f77_1ab4);
    assert_eq!(FN_GEOSET_REGISTER, 0x6f12_a6a0);
    assert_eq!(FN_BUCKET_TEX_TABLE, 0x6f70_3410);
    assert_eq!(OVERLAY_BUCKET_COUNT, 20, "≤20 桶（E-0252 事实④）");
    // 两层 z 分离常量对（ground_pass 单源）。
    assert_eq!(war3::render::ground_pass::OVERLAY_Z_OFFSET, 2.0);
    assert_eq!(war3::render::ground_pass::CELL_Z_OFFSET, 2.5);
}
