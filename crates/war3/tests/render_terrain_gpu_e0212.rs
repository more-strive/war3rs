//! E-0212 消费·w3e → 地形绘制输入 GPU 执行面验收（render/terrain_gpu）。
//!
//! 证据（全部既有，零新取证）：E-0212 刀15 定谳（tile 逐字段引擎处置）+
//! E-0135/ADR-0002 §3+审定点②（WARP 软件适配器确定性+字节级口径）+
//! S1 合成向量惯例（render_direct_e0216 program_texture 同源纪律——
//! 诊断编码=验证面，非地形视觉）。
//!
//! 等价承诺（验收输入/预期）：
//! 1. **精确向量**：手构 3×2 mesh（六 tile 属性互异）→ 离屏帧==CPU oracle
//!    逐字节全等，且锚点像素按手算值断言（oracle 自身防呆）。
//! 2. **语料 oracle 对拍**：三真实地图（BootyBay 193×97/LostTemple 161×161/
//!    DotA 129×129，与 render_terrain_e0212 同源）全帧 GPU==CPU oracle——
//!    传输面（打包/顶点拉取/光栅覆盖/read back）全链无漂移。
//! 3. **双 run 字节稳定**（WARP 确定性）：同 mesh 两跑逐位全等（sha256
//!    打印入测试记录）。
//! 4. **错误面**：绘制范围越界拒/空范围空操作/new() 校验传播（空地形）/
//!    离屏格式失配拒。
//!
//! 边界声明：本套件验证**结构化绘制输入的 GPU 传输与字节级稳定性**，
//! 不宣称 3D 对局地图渲染完成（纹理/相机/法线/光照证据不足，Pending
//! 登记在任务记录——诊断编码非原版地形外观）。

mod common;

use std::path::Path;

use war3::mapload::{self, parse_w3e_terrain, W3eTileV11};
use war3::mpq::{Archive, CryptTable};
use war3::render::pollster;
use war3::render::terrain::TerrainRenderData;
use war3::render::terrain_gpu::{
    diagnostic_encode_pixel, diagnostic_target_size, TerrainGpu, TerrainGpuError,
};
use war3::render::terrain_mesh::{build_terrain_mesh, cell_of_index, TerrainMesh, TileLayout};
use war3::render::wgpu;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

const CLEAR: wgpu::Color = wgpu::Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0.0,
};

// ── WARP 层（render_direct_e0216 同款门） ──

fn warp_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = war3::render::headless_instance();
    match pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::None,
        force_fallback_adapter: true,
        compatible_surface: None,
        apply_limit_buckets: false,
    })) {
        Ok(adapter) => {
            let info = adapter.get_info();
            assert_eq!(
                info.device_type,
                wgpu::DeviceType::Cpu,
                "无头验收要求软件适配器（ADR-0002 §3），枚举到 {info:?}"
            );
            let (device, queue) =
                pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                    .expect("request_device");
            Some((device, queue))
        }
        Err(e) => {
            // SKIP_ENV 前缀=可 grep 标记（render_direct_e0216 同款）：无适配器
            // 环境下本文件 WARP 测试空转绿，验收须 --nocapture 或日志 grep
            // 区分（WARP 激活配方=PATH 剥 Windows Kits，e0107 归因链在档）。
            eprintln!("SKIP_ENV: render_terrain_gpu WARP 测试空转绿——适配器不可得（{e:?}）");
            let msg = format!("{e:?}");
            assert!(!msg.is_empty(), "阻塞原因可观察");
            None
        }
    }
}

// ── 语料（render_terrain_e0212 同源三图） ──

struct Map {
    disp: &'static str,
    /// None = testdata 磁盘直读；Some((档名, 档内路径)) = MPQ 按名提取。
    src: Option<(&'static str, &'static str)>,
}

const MAPS: &[Map] = &[
    Map {
        disp: "roc-melee-2p-BootyBay",
        src: Some(("war3.mpq", "(2)BootyBay.w3m")),
    },
    Map {
        disp: "tft-melee-4p-LostTemple",
        src: Some(("War3x.mpq", "(4)LostTemple.w3x")),
    },
    Map {
        disp: "custom-DotA683d",
        src: None,
    },
];

/// 临时档名序号（套件内多测并行防同名竞速——render_terrain_e0212 同款）。
static TMP_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn w3e_bytes(map: &Map) -> Vec<u8> {
    let blob = match map.src {
        None => {
            let p = Path::new(CORPUS).join("../DotA v6.83d.w3x");
            assert!(p.exists(), "缺基准语料 DotA v6.83d.w3x");
            std::fs::read(&p).unwrap_or_else(|e| panic!("{} 读取失败: {e}", map.disp))
        }
        Some((mpq_name, inner)) => {
            let p = Path::new(CORPUS).join(mpq_name);
            assert!(p.exists(), "缺基准语料 {mpq_name}");
            let mut archive =
                Archive::open(&p).unwrap_or_else(|e| panic!("{mpq_name} 打开失败: {e}"));
            let crypt = CryptTable::new();
            archive
                .read_file(&crypt, inner.as_bytes())
                .unwrap_or_else(|e| panic!("{} 提取失败: {e}", map.disp))
        }
    };
    let seq = TMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = std::env::temp_dir().join(format!("render_terrain_gpu_{}_{seq}.tmp", map.disp));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    let mut archive =
        mapload::MapArchive::open(&tmp).unwrap_or_else(|e| panic!("{} 开档失败: {e}", map.disp));
    let raw = archive
        .read(b"war3map.w3e")
        .unwrap_or_else(|e| panic!("{} w3e 提取失败: {e}", map.disp));
    let _ = std::fs::remove_file(&tmp);
    raw
}

fn corpus_mesh(map: &Map) -> TerrainMesh {
    let raw = w3e_bytes(map);
    let t = parse_w3e_terrain(&raw).unwrap_or_else(|e| panic!("{}: 解析: {e}", map.disp));
    let data = TerrainRenderData::from_w3e(&t, raw.len())
        .unwrap_or_else(|e| panic!("{}: 结构层: {e}", map.disp));
    build_terrain_mesh(&data, TileLayout::RowMajor)
        .unwrap_or_else(|e| panic!("{}: 网格: {e}", map.disp))
}

// ── 手构精确向量 ──

/// 3×2 六 tile 手构 mesh（tile 属性互异——oracle 可判别）。
fn hand_mesh() -> TerrainMesh {
    let tiles = vec![
        // (short_a, short_b, flag, byte9, byte10)；rec3 由引擎位重构。
        W3eTileV11 {
            short_a: 0x2ABC,
            short_b: 0x4001,
            flag_byte: 0x85,
            byte9: 0x11,
            byte10: 0x22,
        },
        W3eTileV11 {
            short_a: 0x0001,
            short_b: 0x0000,
            flag_byte: 0x00,
            byte9: 0xAB,
            byte10: 0xCD,
        },
        W3eTileV11 {
            short_a: 0x3FFF,
            short_b: 0x4000,
            flag_byte: 0xF0,
            byte9: 0x01,
            byte10: 0xFE,
        },
        W3eTileV11 {
            short_a: 0x0123,
            short_b: 0x0010,
            flag_byte: 0x37,
            byte9: 0x7F,
            byte10: 0x80,
        },
        W3eTileV11 {
            short_a: 0x2002,
            short_b: 0x4040,
            flag_byte: 0x59,
            byte9: 0xFF,
            byte10: 0x00,
        },
        W3eTileV11 {
            short_a: 0x0F0F,
            short_b: 0x0007,
            flag_byte: 0x6A,
            byte9: 0x33,
            byte10: 0x99,
        },
    ];
    let n = 3 * 2;
    let data = TerrainRenderData {
        version: 11,
        width: 3,
        height: 2,
        tileset_letter: b'L',
        tileset_flag: 0,
        tileset_ids: vec![],
        ref_ids: vec![],
        tail10: Some((0, 0)),
        tiles,
        tiles_offset: 69,
        source_len: 69 + 7 * n,
        source_consumed: 69 + 7 * n,
    };
    build_terrain_mesh(&data, TileLayout::RowMajor).expect("手构网格")
}

/// CPU oracle 帧（与 WGSL fs 逐值同源的镜像编码；mesh 构造不变量＝同 tile
/// 四角属性一致，取首角）。
fn oracle_frame(mesh: &TerrainMesh) -> Vec<u8> {
    let (tw, th) = diagnostic_target_size(mesh.width, mesh.height);
    let mut out = vec![0u8; (tw * th * 4) as usize];
    for (idx, corners) in mesh.vertices.chunks_exact(4).enumerate() {
        let (col, row) = cell_of_index(idx, mesh.width, mesh.height, mesh.layout);
        for half in 0..2usize {
            let px = col as usize * 2 + half;
            let py = row as usize;
            let off = (py * tw as usize + px) * 4;
            out[off..off + 4].copy_from_slice(&diagnostic_encode_pixel(&corners[0], half == 1));
        }
    }
    out
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

// ── WARP 验收层 ──

/// 精确向量：手构 3×2 mesh 离屏帧==oracle 逐字节全等；锚点像素手算断言
/// （oracle 自身防呆）+六 tile 编码互异（判别力前置）。
#[test]
fn offscreen_exact_vector_matches_oracle() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let mesh = hand_mesh();
    // 判别力前置：六 tile 左/右编码对互异。
    let pairs: std::collections::HashSet<[u8; 8]> = mesh
        .vertices
        .chunks_exact(4)
        .map(|c| {
            let l = diagnostic_encode_pixel(&c[0], false);
            let r = diagnostic_encode_pixel(&c[0], true);
            [l[0], l[1], l[2], l[3], r[0], r[1], r[2], r[3]]
        })
        .collect();
    assert_eq!(pairs.len(), 6, "六 tile 编码互异（oracle 可判别）");
    let gpu = TerrainGpu::new(&device, &queue, &mesh, wgpu::TextureFormat::Rgba8Unorm)
        .expect("手构 mesh 提交");
    assert_eq!(gpu.grid_dims(), (3, 2));
    let frame = gpu
        .render_offscreen_rgba8(&device, &queue, CLEAR)
        .expect("离屏渲染");
    assert_eq!(frame.len(), 6 * 2 * 4, "诊断目标 2w×h=6×2");
    // 锚点像素手算（tile0：ground14=0x2ABC→左=[0xBC,0x2A]；rec3=bit14(0x80)
    // |flag0x85 bit7(0x40)=0xC0；level=5；右=[0x11,0x22,0,0xFF]）。
    assert_eq!(&frame[0..4], &[0xBC, 0x2A, 0xC0, 0x05], "tile0 左半像素");
    assert_eq!(&frame[4..8], &[0x11, 0x22, 0x00, 0xFF], "tile0 右半像素");
    // 全帧==oracle。
    let oracle = oracle_frame(&mesh);
    assert_eq!(frame, oracle, "精确向量全帧 GPU==CPU oracle");
}

/// 语料 oracle 对拍：三真实地图全帧 GPU==CPU oracle（E-0212 刀15 已证字段
/// 经 GPU 传输全链无漂移；BootyBay 非方阵=行/列绑定判别面在帧面同样承载）。
#[test]
fn offscreen_corpus_matches_cpu_oracle() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    for m in MAPS {
        let mesh = corpus_mesh(m);
        let gpu = TerrainGpu::new(&device, &queue, &mesh, wgpu::TextureFormat::Rgba8Unorm)
            .unwrap_or_else(|e| panic!("{}: 提交: {e}", m.disp));
        let frame = gpu
            .render_offscreen_rgba8(&device, &queue, CLEAR)
            .unwrap_or_else(|e| panic!("{}: 离屏: {e}", m.disp));
        let oracle = oracle_frame(&mesh);
        assert_eq!(frame.len(), oracle.len(), "{}: 帧长", m.disp);
        assert_eq!(frame, oracle, "{}: 全帧 GPU==CPU oracle", m.disp);
        println!(
            "terrain-gpu oracle 对拍 {}: {}×{} 格→{}×{} 帧 sha256={}",
            m.disp,
            mesh.width,
            mesh.height,
            diagnostic_target_size(mesh.width, mesh.height).0,
            diagnostic_target_size(mesh.width, mesh.height).1,
            hex(&common::sha256(&frame))
        );
    }
}

/// 双 run 字节稳定（WARP 确定性，ADR-0002 审定点②逐位口径）：BootyBay
/// 74,884 顶点/112,326 索引同 mesh 两跑逐位全等。
#[test]
fn offscreen_double_run_stability_corpus() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let mesh = corpus_mesh(&MAPS[0]);
    assert_eq!(mesh.vertices.len(), 193 * 97 * 4, "BootyBay 顶点数锚");
    assert_eq!(mesh.indices.len(), 193 * 97 * 6, "BootyBay 索引数锚");
    let gpu =
        TerrainGpu::new(&device, &queue, &mesh, wgpu::TextureFormat::Rgba8Unorm).expect("提交");
    let a = gpu
        .render_offscreen_rgba8(&device, &queue, CLEAR)
        .expect("run A");
    let b = gpu
        .render_offscreen_rgba8(&device, &queue, CLEAR)
        .expect("run B");
    assert_eq!(a, b, "双 run 逐位全等（WARP 确定性）");
    println!(
        "terrain-gpu 双跑稳定 BootyBay sha256={}",
        hex(&common::sha256(&a))
    );
}

/// 错误面：绘制范围越界拒/空范围空操作/new() 校验传播（空地形）/
/// 离屏格式失配拒。
#[test]
fn draw_range_and_error_faces() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let mesh = hand_mesh();
    let gpu =
        TerrainGpu::new(&device, &queue, &mesh, wgpu::TextureFormat::Rgba8Unorm).expect("提交");
    let count = mesh.indices.len() as u32;
    assert_eq!(gpu.index_count(), count);
    // 哑目标 pass：全范围 OK → 越界拒（无 GPU 调用，pass 可续用）→ 空范围 OK。
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("terrain-gpu-dummy-target"),
        size: wgpu::Extent3d {
            width: 4,
            height: 4,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let depth = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("terrain-gpu-dummy-depth"),
        size: wgpu::Extent3d {
            width: 4,
            height: 4,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth24Plus,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let depth_view = depth.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("terrain-gpu-draw-range-enc"),
    });
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("terrain-gpu-draw-range-pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(CLEAR),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &depth_view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        gpu.draw(&mut pass, 0..count).expect("全范围绘制");
        assert_eq!(
            gpu.draw(&mut pass, 0..count + 1),
            Err(TerrainGpuError::DrawRangeExceeded {
                end: count + 1,
                index_count: count
            }),
            "范围终点越界拒"
        );
        gpu.draw(&mut pass, 3..3).expect("空范围=合法空操作");
    }
    queue.submit(Some(encoder.finish()));
    // new() 校验传播：空地形（顶点/索引皆空）。
    let empty = TerrainMesh {
        layout: TileLayout::RowMajor,
        width: 2,
        height: 2,
        vertices: vec![],
        indices: vec![],
    };
    let err = TerrainGpu::new(&device, &queue, &empty, wgpu::TextureFormat::Rgba8Unorm)
        .err()
        .expect("new() 空地形须拒");
    assert_eq!(
        err,
        TerrainGpuError::EmptyTerrain {
            vertices: 0,
            indices: 0
        },
        "new() 空地形拒"
    );
    // 离屏验证面格式失配：Bgra8 管线 → Rgba8 离屏目标拒。
    let bgra = TerrainGpu::new(&device, &queue, &mesh, wgpu::TextureFormat::Bgra8Unorm)
        .expect("Bgra8 管线可建（draw 面格式自由）");
    assert_eq!(bgra.format(), wgpu::TextureFormat::Bgra8Unorm);
    assert_eq!(
        bgra.render_offscreen_rgba8(&device, &queue, CLEAR),
        Err(TerrainGpuError::FormatMismatch {
            pipeline: wgpu::TextureFormat::Bgra8Unorm,
            target: wgpu::TextureFormat::Rgba8Unorm
        }),
        "格式失配拒"
    );
}
