//! 覆盖层覆盖字节源验收（E-0298 消费刀①，2026-11-19）。
//!
//! 验收面：
//! 1. wpm 网格解码（magic/@4/@8/@12/@16 读序+截断拒绝）；
//! 2. 装载位映射（FUN_6f02f680 位→dword byte3 平面旗标 |= 表逐值）；
//! 3. 读方折叠 gate 语义（FUN_6f726960：位选平面+OR 折叠+0x40 特标
//!    剔 plane0）；
//! 4. 三图语料直读锚：wpm 维=(w3e w−1)×4×(h−1)×4 等式+16+w×h=文件长
//!    +非零/逐位计数+桶分布钉值；
//! 5. GPU（WARP）==CPU oracle 位级+双跑同哈希+跨图互异（子格域画布
//!    一子格一像素；桶纹理=纯色 spec，类=桶号%4 验证面选择——引擎
//!    类实参=E-0298 未决②沿留，颜色随类不随桶=纯色 spec 契约）。

mod common;

use std::path::{Path, PathBuf};

use war3::mapload::{parse_w3e_terrain, parse_wpm_grid};
use war3::render::terrain::TerrainRenderData;
use war3::render::terrain_overlay::{
    fold_coverage_byte, overlay_coverage_from_wpm, overlay_opaque_oracle, subgrid_corner_z,
    wpm_byte_pathing_flags, OverlayBucketTexture, OverlayCornerSources, OverlaySubgrid,
    OverlayTexturePlan, TerrainOverlayGpu, TerrainOverlayMesh, FN_COVERAGE_READER,
    FN_COVERAGE_WRITER, FN_WPM_LOADER, OVERLAY_BUCKET_COUNT,
};
use war3::render::world_scene::TerrainZModel;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 三图（E-0282 C7 同选——三 tileset 域）。
const MAPS: &[&str] = &["(2)BootyBay.w3m", "(12)IceCrown.w3m", "(3)Forestwalk.w3m"];

fn corpus_ready() -> bool {
    Path::new(CORPUS).join("war3.mpq").exists()
}

fn synth_wpm(version: u32, width: u32, height: u32, cells: &[u8]) -> Vec<u8> {
    let mut buf = b"MP3W".to_vec();
    buf.extend_from_slice(&version.to_le_bytes());
    buf.extend_from_slice(&width.to_le_bytes());
    buf.extend_from_slice(&height.to_le_bytes());
    buf.extend_from_slice(cells);
    buf
}

#[test]
fn wpm_grid_parse_roundtrip_and_errors() {
    let cells: Vec<u8> = (0..8u8).collect();
    let buf = synth_wpm(0, 4, 2, &cells);
    let g = parse_wpm_grid(&buf).expect("解码");
    assert_eq!((g.width, g.height), (4, 2));
    assert_eq!(g.version, 0);
    assert_eq!(g.cells, cells);
    // 截断（数据不足）=None。
    assert!(parse_wpm_grid(&buf[..19]).is_none());
    // 魔数失配=None。
    let mut bad = buf.clone();
    bad[0] = b'X';
    assert!(parse_wpm_grid(&bad).is_none());
    // 头不足=None。
    assert!(parse_wpm_grid(&buf[..12]).is_none());
    assert!(parse_wpm_grid(&synth_wpm(0, 0, 2, &[])).is_none());
    assert!(parse_wpm_grid(&synth_wpm(0, 4, 0, &[])).is_none());
}

#[test]
fn pathing_flags_mapping_table() {
    // FUN_6f02f680 位映射逐值（E-0298 事实⑥表）。
    assert_eq!(wpm_byte_pathing_flags(0x00), 0);
    assert_eq!(wpm_byte_pathing_flags(0x02), 0x1300_0000);
    assert_eq!(wpm_byte_pathing_flags(0x04), 0x0500_0000);
    assert_eq!(wpm_byte_pathing_flags(0x08), 0x0900_0000);
    assert_eq!(wpm_byte_pathing_flags(0x20), 0x2000_0000);
    assert_eq!(wpm_byte_pathing_flags(0x40), 0x4100_0000);
    assert_eq!(wpm_byte_pathing_flags(0x80), 0x8100_0000);
    // bit7∨(bit1∧bit6) 复合支：0x42=0x13|0x41|0x81（追加非替换）。
    assert_eq!(wpm_byte_pathing_flags(0x42), 0xd300_0000);
    // bit0 无映射位。
    assert_eq!(wpm_byte_pathing_flags(0x01), 0);
    assert_eq!(wpm_byte_pathing_flags(0x43), 0xd300_0000);
}

#[test]
fn fold_gate_semantics() {
    // gate 位选平面：plane0=0x03/plane1=0x05/plane2=0x09/plane3=0x13。
    let d = 0x1309_0503;
    assert_eq!(fold_coverage_byte(d, 0x1), 0x03);
    assert_eq!(fold_coverage_byte(d, 0x2), 0x05);
    assert_eq!(fold_coverage_byte(d, 0x4), 0x09);
    assert_eq!(fold_coverage_byte(d, 0x8), 0x13);
    // OR 折叠（全平面）。
    assert_eq!(fold_coverage_byte(d, 0xf), 0x03 | 0x05 | 0x09 | 0x13);
    // 组合 gate=3（plane0|1——wpm 存档导出同 gate 值）。
    assert_eq!(fold_coverage_byte(d, 0x3), 0x03 | 0x05);
    // 0x40 特标：任一选中平面 bit0x40→plane0 剔除（其余平面保留）。
    let s = 0x1300_4000; // plane1=0x40（特标）、plane3=0x13。
    assert_eq!(
        fold_coverage_byte(s, 0xf),
        0x40 | 0x13,
        "plane0（零）不影响折叠"
    );
    assert_eq!(fold_coverage_byte(s, 0x2), 0x40, "单平面读不受剔除非选");
    // plane0 非零+他平面特标：plane0 贡献被剔除。
    let s0 = 0x0000_4002; // plane0=0x02、plane1=0x40。
    assert_eq!(
        fold_coverage_byte(s0, 0xf),
        0x40,
        "plane0 剔除（0x02 不入折叠）"
    );
    assert_eq!(
        fold_coverage_byte(s0, 0x1),
        0x02,
        "无特标平面时 plane0 保留"
    );
    // plane0 自身 0x40：gate=1 时被剔除（选中平面特标→plane0=0）。
    assert_eq!(fold_coverage_byte(0x0000_0040, 0x1), 0);
    // plane3 特标位（0x41/0x81 装载旗标）同样触发剔除。
    let s3 = 0x4100_0003;
    assert_eq!(fold_coverage_byte(s3, 0xf), 0x41, "plane0 剔除+plane3 保留");
}

#[test]
fn coverage_from_wpm_bucket_routing() {
    // 合成 wpm 4×2：0x02/0x04/0x00/0x08/0x40/0x80/0x42/0x20。
    let cells = [0x02u8, 0x04, 0x00, 0x08, 0x40, 0x80, 0x42, 0x20];
    let buf = synth_wpm(0, 4, 2, &cells);
    let grid = parse_wpm_grid(&buf).unwrap();
    let cov = overlay_coverage_from_wpm(&grid, 0xf, false, false);
    // 装载态 plane0..2=0：gate 全平面==plane3-only。
    let cov_p3 = overlay_coverage_from_wpm(&grid, 0x8, false, false);
    assert_eq!(cov.bytes, cov_p3.bytes);
    // dword plane3 字节=折叠字节（装载态 plane0..2=0）。
    let expect: Vec<u8> = cells
        .iter()
        .map(|&b| (wpm_byte_pathing_flags(b) >> 24) as u8)
        .collect();
    assert_eq!(cov.bytes, expect);
    // 常规支桶判别（bucket_of_coverage_byte 单源消费）：
    // 0x13→bits{0,1}→桶 6；0x05→bits{0,2}→桶 5；0x00→SKIP；
    // 0x09→bits{0,3}→桶 12；0x41→bits{0,6}（0x41 含 bit0 基础旗）→桶 4；
    // 0x81→bit7→桶 16；0xd3→bit7 先决→桶 16；0x20→bit5→SKIP（非替代支）。
    let buckets: Vec<u32> = (0..8).map(|i| cov.bucket_of(i)).collect();
    assert_eq!(buckets, vec![6, 5, u32::MAX, 12, 4, 0x10, 0x10, u32::MAX]);
}

#[test]
fn constants_pinned() {
    assert_eq!(FN_WPM_LOADER, 0x6f02_f680);
    assert_eq!(FN_COVERAGE_READER, 0x6f72_6960);
    assert_eq!(FN_COVERAGE_WRITER, 0x6f73_7a70);
    assert_eq!(OVERLAY_BUCKET_COUNT, 20);
}

// ── 三图语料（wpm 直读锚+GPU 帧哈希） ──

fn map_file(name: &str, tag: &str) -> PathBuf {
    let src = Path::new(CORPUS).join("war3.mpq");
    let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive
        .read_file(&crypt, name.as_bytes())
        .unwrap_or_else(|_| panic!("{name} 提取失败"));
    let safe = name.replace(['(', ')'], "_");
    let tmp = std::env::temp_dir().join(format!("wpmov_{tag}_{safe}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

struct MapTerrain {
    w3e_w: u32,
    w3e_h: u32,
    origin: (f32, f32),
    z_model: TerrainZModel,
    wpm_raw: Vec<u8>,
}

fn load_map_terrain(name: &str, tag: &str) -> MapTerrain {
    let tmp = map_file(name, tag);
    let mut map = war3::mapload::MapArchive::open(&tmp).expect("容器开档");
    let w3e_raw = map.read(b"war3map.w3e").expect("w3e 读取");
    let wpm_raw = map.read(b"war3map.wpm").expect("wpm 读取");
    let parsed = parse_w3e_terrain(&w3e_raw).expect("w3e 解析");
    let data = TerrainRenderData::from_w3e(&parsed, w3e_raw.len()).expect("结构层");
    let origin = data
        .tail10
        .map(|(a, b)| (f32::from_bits(a), f32::from_bits(b)))
        .expect("v>10 原点");
    let z_model = TerrainZModel::from_terrain_data(&data).expect("z 模型");
    MapTerrain {
        w3e_w: data.width,
        w3e_h: data.height,
        origin,
        z_model,
        wpm_raw,
    }
}

/// 三图锚（首跑实测后钉值；变动=语料或映射变更须复核）。
#[test]
fn three_maps_wpm_direct_read_anchors() {
    if !corpus_ready() {
        return;
    }
    // (名, wpm 文件长, 非零子格数, wpm bit1 计数, bit2, bit3, bit5, bit6, bit7,
    //  SKIP 子格数, 非空桶数)
    let expect: &[(
        &str,
        usize,
        usize,
        usize,
        usize,
        usize,
        usize,
        usize,
        usize,
        usize,
        usize,
    )] = &[
        (
            "(2)BootyBay.w3m",
            294928,
            294912,
            186264,
            123856,
            193028,
            0,
            254364,
            150952,
            0,
            4,
        ),
        (
            "(12)IceCrown.w3m",
            589840,
            589824,
            165012,
            71424,
            356724,
            0,
            379676,
            119756,
            0,
            4,
        ),
        (
            "(3)Forestwalk.w3m",
            409616,
            409600,
            237780,
            194304,
            273352,
            0,
            358252,
            198540,
            0,
            4,
        ),
    ];
    for &(name, file_len, nonzero, b1, b2, b3, b5, b6, b7, skip, buckets) in expect {
        let mt = load_map_terrain(name, "anchor");
        let grid = parse_wpm_grid(&mt.wpm_raw).expect("wpm 网格");
        // 维度等式：wpm =(w3e 宽−1)×4 ×（高−1）×4（E-0298 事实⑥/E-0212 对合）。
        let sub = OverlaySubgrid::from_w3e_dims(mt.w3e_w, mt.w3e_h);
        assert_eq!(
            (grid.width, grid.height),
            (sub.width, sub.height),
            "{name} wpm 维=w3e 子格域"
        );
        // 尺寸等式：16+w×h=文件长（FUN_6f02f680 读序全消费）。
        assert_eq!(
            mt.wpm_raw.len(),
            16 + grid.width as usize * grid.height as usize,
            "{name} wpm 尺寸等式"
        );
        // 实测值（先打印后断言——锚钉定单跑收集）。
        let pop = |bit: u8| grid.cells.iter().filter(|&&c| c & bit != 0).count();
        let got_nonzero = grid.cells.iter().filter(|&&c| c != 0).count();
        let (g1, g2, g3, g5, g6, g7) = (
            pop(0x02),
            pop(0x04),
            pop(0x08),
            pop(0x20),
            pop(0x40),
            pop(0x80),
        );
        let cov = overlay_coverage_from_wpm(&grid, 0xf, false, false);
        let g_skip = cov.bytes.iter().filter(|&&b| b == 0).count();
        let active = cov
            .bytes
            .iter()
            .filter(|&&b| b != 0)
            .map(|&b| war3::render::terrain_blend::bucket_of_coverage_byte(b, false))
            .filter(|&b| b != u32::MAX)
            .collect::<std::collections::BTreeSet<_>>();
        println!(
            "{name}: len={} dims={}x{} nonzero={} bits=({g1},{g2},{g3},{g5},{g6},{g7}) skip={g_skip} buckets={:?}",
            mt.wpm_raw.len(),
            grid.width,
            grid.height,
            got_nonzero,
            active
        );
        assert_eq!(mt.wpm_raw.len(), file_len, "{name} 文件长锚");
        assert_eq!(got_nonzero, nonzero, "{name} 非零");
        assert_eq!(g1, b1, "{name} bit1");
        assert_eq!(g2, b2, "{name} bit2");
        assert_eq!(g3, b3, "{name} bit3");
        assert_eq!(g5, b5, "{name} bit5");
        assert_eq!(g6, b6, "{name} bit6");
        assert_eq!(g7, b7, "{name} bit7");
        assert_eq!(g_skip, skip, "{name} SKIP 子格");
        assert_eq!(active.len(), buckets, "{name} 非空桶数");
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

/// 三图 GPU 帧哈希（双跑同值+跨图互异+oracle 位级）。
#[test]
fn three_maps_gpu_frame_oracle() {
    if !corpus_ready() {
        return;
    }
    let Some((device, queue)) = warp_device() else {
        eprintln!("WARP 不可用：跳过（语料锚测试仍有效）");
        return;
    };
    let clear = war3::render::wgpu::Color {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.0,
    };
    let mut hashes: Vec<String> = Vec::new();
    for name in MAPS {
        let mt = load_map_terrain(name, "gpu");
        let grid = parse_wpm_grid(&mt.wpm_raw).expect("wpm 网格");
        let sub = OverlaySubgrid::from_w3e_dims(mt.w3e_w, mt.w3e_h);
        assert_eq!((grid.width, grid.height), (sub.width, sub.height));
        // 覆盖字节（gate 全平面=装载态 plane3-only 同值）。
        let cov = overlay_coverage_from_wpm(&grid, 0xf, false, false);
        // 子格角点 z（flat+level 支采样；+2.0 偏移由装配侧施加）+attr 零
        // （装载期初值域——R3′-asm 沿留）。
        let z = subgrid_corner_z(&mt.z_model, mt.origin, sub);
        let attrs = vec![[0u8; 12]; z.len()];
        let corners = OverlayCornerSources {
            z: &z,
            attrs: &attrs,
        };
        let ov = TerrainOverlayMesh::build_subgrid(sub, &cov, &corners).expect("子格装配");
        assert!(ov.index_count() > 0, "{name} 覆盖层非空");
        // 桶纹理计划：非空桶全绑定纯色（类=桶号%4 验证面——路由敏感性）。
        let mut plan = OverlayTexturePlan::empty();
        let mut active = [false; OVERLAY_BUCKET_COUNT];
        for &b in &ov.tile_buckets {
            if (b as usize) < OVERLAY_BUCKET_COUNT {
                active[b as usize] = true;
            }
        }
        for (b, &on) in active.iter().enumerate() {
            if on {
                plan.buckets[b] = Some(OverlayBucketTexture::PureColor {
                    class: (b % 4) as u8,
                });
            }
        }
        let oracle = overlay_opaque_oracle(&ov, &plan, &[]).expect("oracle");
        let render = || -> Vec<u8> {
            let gpu = TerrainOverlayGpu::new(
                &device,
                &queue,
                &ov,
                war3::render::wgpu::TextureFormat::Rgba8Unorm,
                &plan,
                &[],
                0x4e,
            )
            .expect("GPU 构造");
            gpu.render_offscreen_rgba8(&device, &queue, sub.width, sub.height, clear)
                .expect("离屏渲染")
        };
        let a1 = render();
        let a2 = render();
        assert_eq!(
            common::sha256(&a1),
            common::sha256(&a2),
            "{name} 双跑同哈希"
        );
        assert_eq!(a1.len(), sub.width as usize * sub.height as usize * 4);
        assert_eq!(a1, oracle, "{name} GPU==CPU oracle 位级");
        let h = common::sha256(&a1);
        let hex: String = h.iter().map(|b| format!("{b:02x}")).collect();
        println!(
            "{name}: frame sha256={hex} dims={}x{}",
            sub.width, sub.height
        );
        hashes.push(hex);
    }
    // 跨图互异。
    for i in 0..hashes.len() {
        for j in i + 1..hashes.len() {
            assert_ne!(hashes[i], hashes[j], "跨图帧哈希互异 {i}<->{j}");
        }
    }
}

/// 合帧接线（E-0298 消费刀②）：Frame3d 地形槽 Overlay 四态——在场绘制
/// +相机门结构化拒（NDC 验证面无相机 uniform）。
#[test]
fn frame3d_overlay_layer_gate_and_draw() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    use war3::render::frame3d::{Frame3d, Frame3dError, ModelSlot, RenderFrame, TerrainLayer};
    use war3::render::terrain_gpu::TerrainCameraFrame;
    use war3::render::DrawList;

    let sub = OverlaySubgrid {
        width: 3,
        height: 2,
    };
    let cov = war3::render::terrain_overlay::OverlayCoverage {
        bytes: vec![0x13, 0x05, 0x00, 0x09, 0x41, 0x81],
        alternate: false,
        dirty_version: false,
    };
    let z = vec![0.0f32; (sub.width as usize + 1) * (sub.height as usize + 1)];
    let attrs = vec![[0u8; 12]; z.len()];
    let corners = OverlayCornerSources {
        z: &z,
        attrs: &attrs,
    };
    let ov = TerrainOverlayMesh::build_subgrid(sub, &cov, &corners).expect("装配");
    let mut plan = OverlayTexturePlan::empty();
    for &b in &ov.tile_buckets {
        let b = b as usize;
        if b < OVERLAY_BUCKET_COUNT && plan.buckets[b].is_none() {
            plan.buckets[b] = Some(OverlayBucketTexture::PureColor {
                class: (b % 4) as u8,
            });
        }
    }
    let gpu = TerrainOverlayGpu::new(
        &device,
        &queue,
        &ov,
        war3::render::wgpu::TextureFormat::Rgba8Unorm,
        &plan,
        &[],
        0x4e,
    )
    .expect("GPU 构造");
    let mut frame3d = Frame3d::new(
        &device,
        &queue,
        war3::render::wgpu::TextureFormat::Rgba8Unorm,
    );
    let target = device.create_texture(&war3::render::wgpu::TextureDescriptor {
        label: Some("overlay-frame3d-target"),
        size: war3::render::wgpu::Extent3d {
            width: sub.width,
            height: sub.height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: war3::render::wgpu::TextureDimension::D2,
        format: war3::render::wgpu::TextureFormat::Rgba8Unorm,
        usage: war3::render::wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let view = target.create_view(&war3::render::wgpu::TextureViewDescriptor::default());
    let hud = DrawList::default();
    let frame = RenderFrame {
        terrain: TerrainLayer::Overlay(&gpu),
        model: ModelSlot::Absent,
        world_models: None,
        model_anim_ms: None,
        hud: &hud,
        hud_textures: &[],
        camera: None,
        splats: None,
    };
    let clear = war3::render::wgpu::Color {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.0,
    };
    let outcome = frame3d
        .render_frame(&device, &queue, &view, frame, clear)
        .expect("合帧绘制");
    assert!(outcome.terrain_drawn, "覆盖层在场绘制");
    // 相机门：NDC 验证面不收相机帧（结构化拒——不沿用不隐式丢弃）。
    let cam = TerrainCameraFrame {
        view_proj: [1.0; 16],
        world_origin: [0.0; 2],
        world_scale: 128.0,
    };
    let frame_cam = RenderFrame {
        terrain: TerrainLayer::Overlay(&gpu),
        model: ModelSlot::Absent,
        world_models: None,
        model_anim_ms: None,
        hud: &hud,
        hud_textures: &[],
        camera: Some(&cam),
        splats: None,
    };
    let err = frame3d
        .render_frame(&device, &queue, &view, frame_cam, clear)
        .expect_err("相机门必拒");
    assert!(matches!(err, Frame3dError::TerrainOverlayCameraUnsupported));
}
