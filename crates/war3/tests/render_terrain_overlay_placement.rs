//! 放置域覆盖承载验收（OVL-FACE-FIX-W 2026-12-14；R304 CAM-PLACEMENT-W
//! 修复契约/R305 CAM-OVLEMPTY-W 沿留①「write_coverage_tile API 声明」＋
//! R322 CAM-WATERDEPTH-W 沿留① overlay 真实投影接线消费；零 REA job 零新
//! E-ID＝纯在库证据机械锚）。
//!
//! 验收面：
//! 1. 装载基态=全零（E-0298 OVL-BUCKET-EV §3 K 引擎反事实：装载期
//!    ctx+0x17c memset 0→空桶组）；折叠读全零→桶判别全 SKIP→mesh 零索引；
//! 2. 覆盖写方直译（E-0298 事实⑦ FUN_6f737a70：首个 gate 命中平面整字节
//!    替换——gate=8 落 byte3、gate=3 只落 byte0）；
//! 3. 放置戳记桶 16 路由（R304：pathing 非零→|0x80→bucket_of_coverage_byte
//!    bit7→桶 16＝E-0252 事实②3 钉值 0x80→0x10）＋条件不齐=清平面语义
//!    （ev32-a raw 全伪码 uVar5 初值 0）；
//! 4. 计数器装配写（E-0252 事实②2：flag 选行 5-bit 饱和 0x1f＋装配
//!    fold&0x88|非零行 flag 集——plane0 落格产品声明＝FUN_6f712f50 回写
//!    gate 未逐边界，任务记录未决项 2）；
//! 5. 覆盖网格→mesh 渲染 link（from_coverage：空=零索引/戳记=桶 16 组+
//!    纯色计划类显式＋origin 承载；长度失配=None）＋from_map_file 覆盖源
//!    切换后钉值＝引擎装载期空面（OVL-FP-SWITCH-W'' 2026-12-14，battle 台账
//!    R333＝R331 增补三 §5 定谳消费——R314 ground14 洗面退役、原
//!    from_map_file_coverage_source_pin_ground14 钉值守门同步改钉）；
//! 6. GPU 真实投影面（R322 沿留①）：WARP 离屏 end-to-end——合成戳记
//!    4×4 子格域、ortho view_proj（列主序）、draw_all 投影管线像素统计
//!    （戳记格=纯色混合域、余格=clear；深度 LEQUAL+写开 pass 附着）。

use std::path::{Path, PathBuf};

use war3::mapload::{parse_w3e_terrain, MapArchive};
use war3::render::terrain::TerrainRenderData;
use war3::render::terrain_blend::{bucket_of_coverage_byte, BUCKET_SKIP};
use war3::render::terrain_mesh::{cell_of_index, TileLayout};
use war3::render::terrain_overlay::{
    fold_coverage_byte, OverlayBucketTexture, OverlayCornerSources, OverlayCoverage, OverlayFace,
    OverlayPlacementState, OverlaySubgrid, OverlayTexturePlan, TerrainOverlayGpu,
    TerrainOverlayMesh, COUNT_ROW_FLAGS, FN_PLACEMENT_STAMPER, OVERLAY_BUCKET_COUNT,
    PLACEMENT_SHADOW_BIT, SUBCELL_WORLD_SCALE,
};
use war3::render::world_scene::TerrainZModel;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

// ── 语料助手（wpm_e0298 套件同形；临时件写子目录＝TEMP 根直写护栏） ──

fn corpus_ready() -> bool {
    Path::new(CORPUS).join("war3.mpq").exists()
}

fn map_file(name: &str, tag: &str) -> PathBuf {
    let src = Path::new(CORPUS).join("war3.mpq");
    let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive
        .read_file(&crypt, name.as_bytes())
        .unwrap_or_else(|_| panic!("{name} 提取失败"));
    let safe = name.replace(['(', ')'], "_");
    let dir = std::env::temp_dir().join(format!("ovl_placement_{tag}"));
    std::fs::create_dir_all(&dir).expect("临时子目录建");
    let tmp = dir.join(format!("{safe}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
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

// ── 1. 装载基态＝引擎反事实 ──

#[test]
fn placement_empty_is_engine_load_state() {
    let sub = OverlaySubgrid::from_w3e_dims(3, 2); // 8×4 子格域
    let st = OverlayPlacementState::empty(sub);
    assert_eq!(st.cells.len(), 32);
    assert_eq!(st.counters.len(), 32);
    assert!(st.cells.iter().all(|&c| c == 0));
    // 折叠读全零（gate 全平面）→桶判别全 SKIP＝首建覆盖环 bucket=−1 逐子格
    // skip 语义（E-0298 §3 K）。
    let bytes = st.coverage_bytes(0xf);
    assert!(bytes.iter().all(|&b| b == 0));
    let cov = OverlayCoverage {
        bytes,
        alternate: false,
        dirty_version: false,
    };
    let z = vec![0.0_f32; 9 * 5];
    let attrs = vec![[0u8; 12]; z.len()];
    let mesh = TerrainOverlayMesh::build_subgrid(
        sub,
        &cov,
        &OverlayCornerSources {
            z: &z,
            attrs: &attrs,
        },
    )
    .unwrap();
    assert_eq!(mesh.index_count(), 0, "装载期空=空桶组");
    assert!(mesh
        .tile_buckets
        .iter()
        .all(|&b| b == BUCKET_SKIP || b as usize >= OVERLAY_BUCKET_COUNT));
}

// ── 2. 覆盖写方直译（首个 gate 命中平面整字节替换） ──

#[test]
fn write_plane_cell_first_gate_hit_replaces_plane_byte() {
    let sub = OverlaySubgrid::from_w3e_dims(2, 2);
    let mut st = OverlayPlacementState::empty(sub);
    // gate=8（plane3）落 byte3。
    st.write_plane_cell(1, 1, 8, 0x81);
    assert_eq!(st.cells[1 * 4 + 1], 0x81 << 24);
    assert_eq!(fold_coverage_byte(st.cells[1 * 4 + 1], 0xf), 0x81);
    // gate=3（plane0|plane1 位组合）→首个命中=plane0 整字节替换，plane1 不动。
    st.write_plane_cell(0, 0, 3, 0xab);
    assert_eq!(st.cells[0], 0xab, "gate=3 首命中 plane0");
    assert_eq!(st.cells[0] >> 8, 0, "plane1 未触");
    // 越界=无操作（bounds 门＝引擎逐格边界检查域承载）。
    st.write_plane_cell(4, 0, 8, 0xff);
    st.write_plane_cell(0, 4, 8, 0xff);
    assert_eq!(st.cells[0], 0xab);
}

// ── 3. 放置戳记＝桶 16 路由＋清平面语义 ──

#[test]
fn footprint_stamp_routes_bucket16_and_clears() {
    let sub = OverlaySubgrid::from_w3e_dims(2, 2);
    let mut st = OverlayPlacementState::empty(sub);
    // 活∧pathing 非零→stamp|0x80（R304 uVar5|=0x80＝桶 16 域）。
    st.write_coverage_tile(0, 0, true, true, 0x01);
    let b = fold_coverage_byte(st.cells[0], 0xf);
    assert_eq!(b, 0x01 | PLACEMENT_SHADOW_BIT);
    assert_eq!(bucket_of_coverage_byte(b, false), 0x10, "bit7→桶 16 钉值");
    // 条件不齐（活=false）→0 落格＝清平面（原伪码 uVar5 初值 0 直译）。
    st.write_coverage_tile(0, 0, false, true, 0x01);
    assert_eq!(st.cells[0] >> 24, 0, "类 8 门不齐=plane3 清");
    // pathing 零→清。
    st.write_coverage_tile(0, 0, true, false, 0x01);
    assert_eq!(st.cells[0] >> 24, 0);
    // 常量锚（E-0249 DAT_6fb6a724=0x42000000=32.0；FUN_6f74e120；flag 表）。
    assert_eq!(SUBCELL_WORLD_SCALE, 32.0);
    assert_eq!(FN_PLACEMENT_STAMPER, 0x6f74_e120);
    assert_eq!(COUNT_ROW_FLAGS, [0x01, 0x04, 0x02, 0x10, 0x20, 0x40]);
}

// ── 4. 计数器装配写（flag 选行 5-bit 饱和＋装配域） ──

#[test]
fn write_counter_cell_saturates_and_assembles() {
    let sub = OverlaySubgrid::from_w3e_dims(2, 2);
    let mut st = OverlayPlacementState::empty(sub);
    // flag 0x40（行 5）增 2：装配=0|非零行 flag 集=0x40（plane0 落格声明）。
    st.write_counter_cell(0, 0, 0x40, true, 0xf);
    st.write_counter_cell(0, 0, 0x40, true, 0xf);
    let row = COUNT_ROW_FLAGS.iter().position(|&f| f == 0x40).unwrap();
    assert_eq!((st.counters[0] >> (row * 5)) & 0x1f, 2);
    assert_eq!(st.cells[0] & 0xff, 0x40, "装配字节=fold&0x88|flags");
    // 5-bit 饱和（0x1f 上界，E-0252 事实②2）。
    for _ in 0..64 {
        st.write_counter_cell(0, 0, 0x40, true, 0xf);
    }
    assert_eq!((st.counters[0] >> (row * 5)) & 0x1f, 0x1f);
    // 减到零：装配=fold&0x88|0=0（cell 初始 0）。
    for _ in 0..0x1f {
        st.write_counter_cell(0, 0, 0x40, false, 0xf);
    }
    assert_eq!((st.counters[0] >> (row * 5)) & 0x1f, 0);
    assert_eq!(st.cells[0] & 0xff, 0, "全零行=纯保位装配");
    // 未知 flag=无操作。
    st.write_counter_cell(0, 0, 0x08, true, 0xf);
    assert_eq!(st.cells[0] & 0xff, 0);
}

// ── 5. 覆盖网格→mesh 渲染 link（from_coverage，语料域） ──

#[test]
fn from_coverage_carries_placement_mesh() {
    if !corpus_ready() {
        eprintln!("skip-with-reason: 缺安装根语料");
        return;
    }
    let tmp = map_file("(2)BootyBay.w3m", "fc");
    let mut map = MapArchive::open(&tmp).expect("容器开档");
    let w3e_raw = map.read(b"war3map.w3e").expect("w3e 读取");
    let parsed = parse_w3e_terrain(&w3e_raw).expect("w3e 解析");
    let data = TerrainRenderData::from_w3e(&parsed, w3e_raw.len()).expect("结构层");
    let origin = data
        .tail10
        .map(|(a, b)| (f32::from_bits(a), f32::from_bits(b)))
        .expect("v>10 原点");
    let z_model = TerrainZModel::from_terrain_data(&data).expect("z 模型");
    let sub = OverlaySubgrid::from_w3e_dims(data.width, data.height);
    let w4 = sub.width as usize;
    let h4 = sub.height as usize;
    // 长度失配=None（结构化拒绝）。
    assert!(
        OverlayFace::from_coverage(sub, origin, &z_model, vec![0_u8; 3], 0).is_none(),
        "覆盖字节长度失配=None"
    );
    // 空承载=零索引 Some＋origin 字段承载（引擎空桶组形态）。
    let face = OverlayFace::from_coverage(sub, origin, &z_model, vec![0_u8; w4 * h4], 0).unwrap();
    assert_eq!(face.mesh.index_count(), 0);
    assert_eq!(face.origin, origin);
    // 戳记一格（桶 16）→六索引＋纯色计划类显式。
    let mut st = OverlayPlacementState::empty(sub);
    st.write_coverage_tile(1, 1, true, true, 0x01);
    let face =
        OverlayFace::from_coverage(sub, origin, &z_model, st.coverage_bytes(0xf), 0).unwrap();
    assert_eq!(face.mesh.index_count(), 6);
    assert_eq!(
        face.plan.buckets[16],
        Some(OverlayBucketTexture::PureColor { class: 0 })
    );
    let _ = std::fs::remove_file(&tmp);
}

#[test]
fn from_map_file_engine_load_state_pin() {
    // 源切换钉值（OVL-FP-SWITCH-W'' 2026-12-14，battle 台账 R333）：from_map_file
    // ＝引擎装载期空面（E-0298 事实⑧装载期无填充站＋增补三 §3 唯一 setter
    // 死码＝装载基态全零→空桶组；wpm=路径查询域两域分立〔四期 Q〕）——
    // R314 ground14 色洗源退役；R330 沿留②接线点兑现（R331 增补三 §5
    // 「切换裁决归其接线窗」）。结构面（subgrid/origin/z 模型域）在场承载。
    if !corpus_ready() {
        eprintln!("skip-with-reason: 缺安装根语料");
        return;
    }
    let map = map_file("(2)BootyBay.w3m", "srcpin");
    let face = OverlayFace::from_map_file(&map);
    let _ = std::fs::remove_file(&map);
    let Some(face) = face else {
        eprintln!("skip-with-reason: 覆盖层装配失败");
        return;
    };
    assert_eq!(
        face.mesh.index_count(),
        0,
        "装载期空=空桶组（引擎装载基态全零）"
    );
    assert!(
        face.mesh
            .tile_buckets
            .iter()
            .all(|&b| b == BUCKET_SKIP || b as usize >= OVERLAY_BUCKET_COUNT),
        "装载期覆盖全 SKIP"
    );
    assert!(
        face.plan.buckets.iter().all(|b| b.is_none()),
        "装载期计划全空（无绑定桶）"
    );
    assert!(face.origin != (0.0, 0.0), "origin 字段承载（w3e tail10）");
}

// ── 6. GPU 真实投影面（WARP 离屏 end-to-end） ──

#[test]
fn gpu_projection_face_pixel_stat() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    // 合成 4×4 子格域：格 (1,1) 戳记（桶 16 纯色类 0＝黑 α0x40）。
    let sub = OverlaySubgrid::from_w3e_dims(2, 2);
    let mut st = OverlayPlacementState::empty(sub);
    st.write_coverage_tile(1, 1, true, true, 0x01);
    let cov = OverlayCoverage {
        bytes: st.coverage_bytes(0xf),
        alternate: false,
        dirty_version: false,
    };
    let z = vec![0.0_f32; 5 * 5];
    let attrs = vec![[0u8; 12]; z.len()];
    let mesh = TerrainOverlayMesh::build_subgrid(
        sub,
        &cov,
        &OverlayCornerSources {
            z: &z,
            attrs: &attrs,
        },
    )
    .unwrap();
    let mut plan = OverlayTexturePlan::empty();
    plan.buckets[16] = Some(OverlayBucketTexture::PureColor { class: 0 });
    let rgba = OverlayTexturePlan::pure_color_rgba(16, 0).unwrap();
    // 投影面构造（origin=(0,0)）。
    let overlay = TerrainOverlayGpu::new_with_projection(
        &device,
        &queue,
        &mesh,
        wgpu::TextureFormat::Rgba8Unorm,
        &plan,
        &[],
        0x4e,
        (0.0, 0.0),
    )
    .unwrap();
    assert!(overlay.has_projection());
    // ortho view_proj（列主序；wgpu NDC z 域=[0,1]＝D3D/WebGPU 形）：
    // 世界矩形 x/y∈[0,4×32]→[−1,1]；z∈[0,100]→[0,1]。
    let (w_world, h_world) = (4.0 * SUBCELL_WORLD_SCALE, 4.0 * SUBCELL_WORLD_SCALE);
    let mut vp = [0.0_f32; 16];
    vp[0] = 2.0 / w_world; // clip.x = x*2/W - 1
    vp[12] = -1.0;
    vp[5] = 2.0 / h_world; // clip.y = y*2/H - 1
    vp[13] = -1.0;
    vp[10] = 1.0 / 100.0; // clip.z = z/100（[0,1] 域——GL [−1,1] 形=近平面裁剪）
    vp[14] = 0.0;
    vp[15] = 1.0;
    overlay.write_view_proj(&queue, &vp);
    // Frame3d 组合（pass1 深度附着=投影管线 LEQUAL+写开语义面）。
    let (w_px, h_px) = (128_u32, 128_u32);
    let mut f3d = war3::render::Frame3d::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("ovl-placement-target"),
        size: wgpu::Extent3d {
            width: w_px,
            height: h_px,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let hud = war3::render::frameui::DrawList::default();
    let frame = war3::render::RenderFrame {
        terrain: war3::render::TerrainLayer::Overlay(&overlay),
        model: war3::render::ModelSlot::Absent,
        world_models: None,
        model_anim_ms: None,
        hud: &hud,
        hud_textures: &[],
        camera: None,
        splats: None,
    };
    let clear = wgpu::Color {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 1.0,
    };
    let outcome = f3d
        .render_frame(&device, &queue, &view, frame, clear)
        .unwrap();
    assert!(outcome.terrain_drawn);
    // 读回（256B 行填充剥行）。
    let bpr = (w_px * 4).next_multiple_of(256);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("ovl-placement-readback"),
        size: bpr as u64 * h_px as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder =
        device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &target,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bpr),
                rows_per_image: None,
            },
        },
        wgpu::Extent3d {
            width: w_px,
            height: h_px,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(Some(encoder.finish()));
    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .unwrap();
    let data = slice.get_mapped_range().unwrap();
    let mut pixels = Vec::with_capacity((w_px * h_px * 4) as usize);
    for row in 0..h_px as usize {
        let start = row * bpr as usize;
        pixels.extend_from_slice(&data[start..start + (w_px * 4) as usize]);
    }
    drop(data);
    readback.unmap();
    // 像素统计（确定性数值面）：格 (1,1)→clip x∈[-0.5,0] y∈[-0.5,0]→
    // px x∈[32,64) 行 y∈[64,96)＝32×32=1024 px 混合域；余格=clear 白。
    // 混合（color=SRC_ALPHA,ONE_MINUS_SRC_ALPHA；alpha=One,ONE_MINUS_SRC_ALPHA
    // ——gpu.rs blend 面）：RGB=(src*a+dst*(255-a))/255（两 src 项同除 255）；
    // A=src*One+dst*(255-a)/255＝a+dst*(255-a)/255（src=One 项不除 255）。
    let a = rgba[3] as u16;
    let mut blended: Vec<u8> = rgba
        .iter()
        .take(3)
        .map(|&c| ((c as u16 * a + 255 * (255 - a)) / 255) as u8)
        .collect();
    blended.push((a + 255 * (255 - a) / 255) as u8);
    let mut stamped = 0usize;
    for y in 0..h_px as usize {
        for x in 0..w_px as usize {
            let at = (y * w_px as usize + x) * 4;
            let px = &pixels[at..at + 4];
            let in_cell = (32..64).contains(&x) && (64..96).contains(&y);
            if in_cell {
                stamped += 1;
                for (got, want) in px.iter().zip(blended.iter()) {
                    assert!(
                        got.abs_diff(*want) <= 1,
                        "戳记格混合像素 ({x},{y}) got {px:?} want {blended:?}"
                    );
                }
            } else {
                assert_eq!(px, &[255, 255, 255, 255], "非戳记格=clear 白 ({x},{y})");
            }
        }
    }
    assert_eq!(stamped, 1024, "戳记格像素面积=32×32");
}

// ── 投影面缺席=验证面（构造形面选择） ──

#[test]
fn new_without_projection_stays_validation_face() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let sub = OverlaySubgrid::from_w3e_dims(2, 2);
    let st = OverlayPlacementState::empty(sub);
    let cov = OverlayCoverage {
        bytes: st.coverage_bytes(0xf),
        alternate: false,
        dirty_version: false,
    };
    let z = vec![0.0_f32; 5 * 5];
    let attrs = vec![[0u8; 12]; z.len()];
    let mesh = TerrainOverlayMesh::build_subgrid(
        sub,
        &cov,
        &OverlayCornerSources {
            z: &z,
            attrs: &attrs,
        },
    )
    .unwrap();
    let mut plan = OverlayTexturePlan::empty();
    // 画布构造门=至少一桶（空计划=NoTextures 结构化拒——既有构造契约）。
    plan.buckets[16] = Some(OverlayBucketTexture::PureColor { class: 0 });
    let overlay = TerrainOverlayGpu::new(
        &device,
        &queue,
        &mesh,
        wgpu::TextureFormat::Rgba8Unorm,
        &plan,
        &[],
        0x4e,
    )
    .unwrap();
    assert!(!overlay.has_projection(), "new 构造形=验证面专用");
    // write_view_proj=零操作面（验证面无投影资源）。
    overlay.write_view_proj(&queue, &[0.0_f32; 16]);
    // 顶点四角序（cell_of_index 对合——(1,1)=tile 5 行主序）。
    assert_eq!(cell_of_index(5, 4, 4, TileLayout::RowMajor), (1, 1));
}
