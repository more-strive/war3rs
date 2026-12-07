//! 整合验收刀：世界帧+HUD 帧合帧出图（Frame3d 纹理地形层接线；
//! W2 写码班线E，纯消费零新取证零新 REA job）。
//!
//! 消费证据（全部既有 E-ID）：
//! - **E-0252**（纹理面）：Terrain.slk→tileset BLP 装载链（AssetFlow 覆盖
//!   序）+钳制+slot 重映射+契约采样器——[`TerrainTexturedGpu`]（NDC
//!   逐 tile 一像素验证编码）经 [`Frame3d`] pass1 纹理层进合帧；
//!   `textured_opaque_oracle` 为底面 CPU oracle（render_terrain_texture_
//!   e0252 同链同 plan）。
//! - **E-0254**（显式相机矩阵）：[`TerrainCameraFrame`] 承载矩阵经
//!   Frame3d 相机两态门→诊断相机管线 pass1——载承矩阵（render_camview_
//!   e0254 同值）合帧==手算 oracle 逐字节（矩阵数值 oracle 组合级复演；
//!   域→矩阵生产方未证=只验显式输入面）。
//! - **E-0216①④ + 908d13c1 口径**：合帧验收=三图全帧 GPU==CPU oracle
//!   逐字节+sha256 哈希对拍+真档双跑位级稳定。
//!
//! 等价承诺（验收输入/预期）：
//! 1. **三图纹理合帧 oracle**：BootyBay/LostTemple/DotA 真档链→纹理化
//!    地形层（wildcard 不透明单层）+HUD 合成实色 quad 两枚（混合关=
//!    实色替换）——合帧逐字节==`textured_opaque_oracle` 底面+HUD 像素
//!    中心覆盖覆写；逐图 sha256 打印入记录。
//! 2. **BootyBay 合帧双跑**位级全等（WARP 确定性，908d13c1 口径）。
//! 3. **相机矩阵合帧**：载承显式矩阵×2×2 诊断相机管线+HUD 半屏
//!    quad——帧==`diagnostic_encode_pixel` 逐 tile oracle+HUD 覆写
//!    （从像素中心反解 tile，不读 GPU 输出不借色反推）。
//! 4. **失败面**：纹理化层+帧相机=`TerrainTexturedCameraUnsupported`
//!    （结构化拒，无隐式丢弃）；纹理化层格式失配=`LayerFormatMismatch`。
//!
//! 边界声明（不冒充原版外观）：纹理化管线=NDC 逐 tile 一像素验证编码
//! （原版逐 tile UV=R-G1 沿留）；诊断编码色=验证面编码；HUD=合成实色
//! quad（生产面=frameui 域）。**不宣称原版地形/相机视觉已还原**；
//! 哈希对拍替代观感验收——全部门=字节级。

mod common;

use std::path::{Path, PathBuf};

use common::sha256;
use war3::assetflow::AssetFlow;
use war3::render::device::BlendModeE0234;
use war3::render::frame3d::{Frame3d, Frame3dError, ModelSlot, RenderFrame, TerrainLayer};
use war3::render::frameui::{DrawList, DrawQuad};
use war3::render::pollster;
use war3::render::terrain_blend::{clamp_texture_index, remap_corner_texture_nibbles};
use war3::render::terrain_gpu::{
    diagnostic_encode_pixel, diagnostic_target_size, TerrainCameraFrame, TerrainGpu,
    TERRAIN_TILE_WORLD_UNITS,
};
use war3::render::terrain_mesh::{TerrainMesh, TileLayout};
use war3::render::terrain_textured::{
    textured_opaque_oracle, textured_target_size, TerrainLayerPass, TerrainLayerPlan,
    TerrainTexturedGpu, LAYER_WILDCARD,
};
use war3::render::wgpu;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

fn corpus() -> PathBuf {
    Path::new(CORPUS).to_path_buf()
}

fn asset_flow() -> Option<AssetFlow> {
    let paths = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]
        .iter()
        .map(|n| corpus().join(n))
        .collect::<Vec<_>>();
    if paths.iter().any(|p| !p.exists()) {
        eprintln!("SKIP_ENV: 基准 MPQ 级联不完整：{}", corpus().display());
        return None;
    }
    match AssetFlow::open(&paths) {
        Ok(f) => Some(f),
        Err(e) => {
            eprintln!("SKIP_ENV: MPQ 级联打开失败：{e}");
            None
        }
    }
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
            let info = adapter.get_info();
            assert_eq!(
                info.device_type,
                wgpu::DeviceType::Cpu,
                "要求 WARP 软件适配器"
            );
            let (device, queue) =
                pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                    .expect("request_device");
            Some((device, queue))
        }
        Err(e) => {
            eprintln!("SKIP_ENV: 合帧 oracle WARP 测试空转绿（{e:?}）");
            None
        }
    }
}

/// 地图容器来源（render_terrain_gpu_e0212/render_terrain_texture_e0252
/// 同源三分：War3x/war3 MPQ 提取+DotA 磁盘直读）。
enum MapSrc {
    Mpq(&'static str, &'static str),
    Disk(&'static str),
}

static TMP_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// 地图容器落盘（→临时档）。
fn extract_map(disp: &str, src: &MapSrc) -> Option<PathBuf> {
    let blob = match src {
        MapSrc::Mpq(mpq_name, inner) => {
            let p = corpus().join(mpq_name);
            if !p.exists() {
                eprintln!("SKIP_ENV: 缺基准语料 {mpq_name}");
                return None;
            }
            let mut archive =
                war3::mpq::Archive::open(&p).unwrap_or_else(|e| panic!("{mpq_name} 打开失败: {e}"));
            let crypt = war3::mpq::CryptTable::new();
            match archive.read_file(&crypt, inner.as_bytes()) {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("SKIP_ENV: {disp} 提取失败（{mpq_name}:{inner}）：{e}");
                    return None;
                }
            }
        }
        MapSrc::Disk(rel) => {
            let p = corpus().join(rel);
            if !p.exists() {
                eprintln!("SKIP_ENV: 缺基准语料 {rel}");
                return None;
            }
            std::fs::read(&p).unwrap_or_else(|e| panic!("{rel} 读取失败: {e}"))
        }
    };
    let seq = TMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = std::env::temp_dir().join(format!("e0252_comb_{disp}_{seq}.tmp"));
    std::fs::write(&tmp, &blob).expect("落盘");
    Some(tmp)
}

/// 逐 tile 槽链（钳制→重映射；render_terrain_texture_e0252 `remapped_mesh`
/// 同序：恒等装载形 slot 表、mesh 承载钳前值先钳后映）。
fn remapped_mesh(face: &war3::render::game_frame::TerrainFace) -> TerrainMesh {
    let count = face.data.tileset_ids.len();
    assert!((1..=16).contains(&count), "tileset 数域（w3e 头≤16）");
    let mut slot_table = vec![-1i32; 16];
    for (i, slot) in slot_table.iter_mut().enumerate().take(count) {
        *slot = i as i32; // 恒等装载形（全量装配=逐 id 在位）。
    }
    let mut mesh = face.mesh.clone();
    for v in &mut mesh.vertices {
        v.level_nibble = clamp_texture_index(v.level_nibble, count);
    }
    let mut nibbles: Vec<u8> = mesh.vertices.iter().map(|v| v.level_nibble).collect();
    remap_corner_texture_nibbles(&mut nibbles, &slot_table, count).expect("恒等表覆盖 0..15 读域");
    for (v, n) in mesh.vertices.iter_mut().zip(&nibbles) {
        v.level_nibble = *n;
    }
    mesh
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// 2×2 实色纹理（HUD quad 载荷；混合关+实色纹理+白顶点色=实色替换，
/// render_frame3d `solid_texture` 同形）。
fn solid_texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    rgba: [u8; 4],
    label: &str,
) -> wgpu::Texture {
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: 2,
            height: 2,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &tex,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &rgba.repeat(4),
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(8),
            rows_per_image: Some(2),
        },
        wgpu::Extent3d {
            width: 2,
            height: 2,
            depth_or_array_layers: 1,
        },
    );
    tex
}

/// 合帧+read back（encode_frame 同 encoder 追加拷贝——render_frame3d
/// `read_frame` 同形）。
fn read_frame(
    f3d: &mut Frame3d,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    view: &wgpu::TextureView,
    frame: RenderFrame<'_>,
) -> (Vec<u8>, war3::render::frame3d::FrameOutcome) {
    let (mut encoder, outcome) = f3d
        .encode_frame(device, queue, view, frame, wgpu::Color::TRANSPARENT)
        .expect("合帧编码");
    let size = view.texture().size();
    let bytes_per_row = size.width * 4;
    let padded = bytes_per_row.next_multiple_of(256);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("world-hud-combined-readback"),
        size: padded as u64 * size.height as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: view.texture(),
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: None,
            },
        },
        wgpu::Extent3d {
            width: size.width,
            height: size.height,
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
        .expect("poll");
    let data = slice.get_mapped_range().expect("map");
    let mut out = Vec::with_capacity((bytes_per_row * size.height) as usize);
    for row in 0..size.height as usize {
        out.extend_from_slice(
            &data[row * padded as usize..row * padded as usize + bytes_per_row as usize],
        );
    }
    drop(data);
    readback.unmap();
    (out, outcome)
}

/// 合帧 CPU oracle 上层：HUD quad 像素中心覆盖覆写（混合关+实色纹理=
/// 实色替换；中心判定与光栅边缘规则一致——整数边+半像素中心永不压边）。
/// 从声明 quad/纹理独立求预期，不读 GPU 输出不借色反推。
fn hud_overwrite_oracle(base: &[u8], w: u32, h: u32, quads: &[([f32; 4], [u8; 4])]) -> Vec<u8> {
    let mut out = base.to_vec();
    for (dst, rgba) in quads {
        for py in 0..h {
            for px in 0..w {
                let cx = px as f32 + 0.5;
                let cy = py as f32 + 0.5;
                if cx >= dst[0] && cx < dst[2] && cy >= dst[1] && cy < dst[3] {
                    let i = ((py * w + px) * 4) as usize;
                    out[i..i + 4].copy_from_slice(rgba);
                }
            }
        }
    }
    out
}

/// 合帧 HUD 面：左半屏实色 quad+右下角小块 quad（两纹理两 quad——
/// 声明序=绘制序，后写覆盖前写域重叠区）。
fn combined_hud(w: u32, h: u32) -> (DrawList, Vec<[u8; 4]>) {
    let colors: Vec<[u8; 4]> = vec![[200, 30, 30, 255], [30, 200, 30, 255]];
    let list = DrawList {
        quads: vec![
            DrawQuad {
                dst: [0.0, 0.0, w as f32 / 2.0, h as f32],
                uv: [0.0, 0.0, 1.0, 1.0],
                uv_corners: None,
                texture: 0,
                color: [1.0; 4],
                frame_alpha: 1.0,
                z: None,
            },
            DrawQuad {
                dst: [
                    w as f32 * 0.75,
                    h as f32 * 0.75,
                    w as f32 * 0.75 + 16.0,
                    h as f32 * 0.75 + 16.0,
                ],
                uv: [0.0, 0.0, 1.0, 1.0],
                uv_corners: None,
                texture: 1,
                color: [1.0; 4],
                frame_alpha: 1.0,
                z: None,
            },
        ],
        textures: vec!["combined://hud-red".into(), "combined://hud-green".into()],
        texture_flags: vec![0, 0],
        texture_modes: Vec::new(),
    };
    (list, colors)
}

/// 三图纹理合帧全帧 GPU==CPU oracle（908d13c1 口径扩展到合帧面；
/// 真档链+字节级+sha256 哈希对拍打印）。
#[test]
fn three_maps_textured_hud_combined_matches_oracle() {
    let Some(mut flow) = asset_flow() else { return };
    let Some((device, queue)) = warp_device() else {
        return;
    };
    const MAPS: &[(&str, MapSrc, u32, u32)] = &[
        ("booty", MapSrc::Mpq("war3.mpq", "(2)BootyBay.w3m"), 193, 97),
        (
            "losttemple",
            MapSrc::Mpq("War3x.mpq", "(4)LostTemple.w3x"),
            161,
            161,
        ),
        ("dota", MapSrc::Disk("../DotA v6.83d.w3x"), 129, 129),
    ];
    for (disp, src, want_w, want_h) in MAPS {
        let Some(map) = extract_map(disp, src) else {
            continue;
        };
        let face = war3::render::game_frame::TerrainFace::from_map_file(&map, TileLayout::RowMajor)
            .unwrap_or_else(|e| panic!("{disp} 地形装配失败：{e:?}"));
        let _ = std::fs::remove_file(&map);
        assert_eq!((face.mesh.width, face.mesh.height), (*want_w, *want_h));
        // 纹理装配（E-0252 ① 链：Terrain.slk→BLP；覆盖序=AssetFlow）。
        let asm = war3::render::terrain_art::TerrainTextureAssembly::from_reader(
            &face.data,
            &mut |name| flow.read_asset(name),
        );
        assert!(
            asm.is_complete(),
            "{disp} tileset 装配应完整：{:?}",
            asm.errors()
        );
        let payloads = asm.uploadable();
        assert_eq!(payloads.len(), face.data.tileset_ids.len());
        let mesh = remapped_mesh(&face);
        let plan = TerrainLayerPlan::new(vec![TerrainLayerPass {
            layer: LAYER_WILDCARD,
            texture_slot_override: None,
            blend: BlendModeE0234::Opaque,
        }]);
        let gpu = TerrainTexturedGpu::new(
            &device,
            &queue,
            &mesh,
            wgpu::TextureFormat::Rgba8Unorm,
            &payloads,
            &plan,
            0,
        )
        .unwrap_or_else(|e| panic!("{disp} 纹理化管线：{e}"));
        let (w, h) = textured_target_size(mesh.width, mesh.height);
        // 合帧 HUD 面（两实色 quad；纹理 GPU 上传）。
        let (hud, colors) = combined_hud(w, h);
        let hud_tex: Vec<wgpu::Texture> = colors
            .iter()
            .enumerate()
            .map(|(i, c)| {
                solid_texture(&device, &queue, *c, &format!("combined-hud-tex-{disp}-{i}"))
            })
            .collect();
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("combined-target"),
            size: wgpu::Extent3d {
                width: w,
                height: h,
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
        let mut f3d = Frame3d::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
        let (frame, outcome) = read_frame(
            &mut f3d,
            &device,
            &queue,
            &view,
            RenderFrame {
                terrain: TerrainLayer::Textured(&gpu),
                model: ModelSlot::Absent,
                model_anim_ms: None,
                hud: &hud,
                hud_textures: &hud_tex,
                camera: None,
                world_models: None,
                splats: None,
            },
        );
        // 层在场性观察面：纹理地形层在场+HUD 两 quad+模型缺席。
        assert!(outcome.terrain_drawn && outcome.terrain_textured);
        assert!(!outcome.model_drawn && outcome.hud_quads == 2);
        // oracle：底面=逐 tile 槽中心纹素（textured_opaque_oracle）+HUD
        // 覆写（声明 quad 独立求预期）。
        let base = textured_opaque_oracle(&mesh, &payloads, &plan)
            .unwrap_or_else(|| panic!("{disp} 底面 oracle"));
        let expect = hud_overwrite_oracle(
            &base,
            w,
            h,
            &[(hud.quads[0].dst, colors[0]), (hud.quads[1].dst, colors[1])],
        );
        assert_eq!(frame.len(), expect.len(), "{disp}: 帧长");
        assert_eq!(
            frame, expect,
            "{disp}: 合帧 GPU==CPU oracle（纹理地形+HUD）"
        );
        eprintln!(
            "COMBINED-ORACLE-REPRO {} {}x{} slots={} hud_quads=2 frame_sha256={}",
            disp,
            w,
            h,
            payloads.len(),
            hex(&sha256(&frame))
        );
    }
}

/// BootyBay 合帧双跑位级稳定（WARP 确定性；真档+哈希对拍）。
#[test]
fn bootybay_combined_double_run_stability() {
    let Some(mut flow) = asset_flow() else { return };
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let Some(map) = extract_map("booty", &MapSrc::Mpq("war3.mpq", "(2)BootyBay.w3m")) else {
        return;
    };
    let face = war3::render::game_frame::TerrainFace::from_map_file(&map, TileLayout::RowMajor)
        .expect("BootyBay 装配");
    let _ = std::fs::remove_file(&map);
    let asm =
        war3::render::terrain_art::TerrainTextureAssembly::from_reader(&face.data, &mut |name| {
            flow.read_asset(name)
        });
    assert!(asm.is_complete());
    let payloads = asm.uploadable();
    let mesh = remapped_mesh(&face);
    let plan = TerrainLayerPlan::new(vec![TerrainLayerPass {
        layer: LAYER_WILDCARD,
        texture_slot_override: None,
        blend: BlendModeE0234::Opaque,
    }]);
    let gpu = TerrainTexturedGpu::new(
        &device,
        &queue,
        &mesh,
        wgpu::TextureFormat::Rgba8Unorm,
        &payloads,
        &plan,
        0,
    )
    .expect("管线");
    let (w, h) = textured_target_size(mesh.width, mesh.height);
    let (hud, colors) = combined_hud(w, h);
    let hud_tex: Vec<wgpu::Texture> = colors
        .iter()
        .enumerate()
        .map(|(i, c)| solid_texture(&device, &queue, *c, &format!("dr-hud-{i}")))
        .collect();
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("dr-target"),
        size: wgpu::Extent3d {
            width: w,
            height: h,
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
    let run = || {
        let mut f3d = Frame3d::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
        read_frame(
            &mut f3d,
            &device,
            &queue,
            &view,
            RenderFrame {
                terrain: TerrainLayer::Textured(&gpu),
                model: ModelSlot::Absent,
                model_anim_ms: None,
                hud: &hud,
                hud_textures: &hud_tex,
                camera: None,
                world_models: None,
                splats: None,
            },
        )
        .0
    };
    let a = run();
    let b = run();
    assert_eq!(a, b, "真档合帧双 run 逐位全等（WARP 确定性）");
    eprintln!(
        "COMBINED-DOUBLE-RUN-REPRO booty {}x{} sha256={}",
        w,
        h,
        hex(&sha256(&a))
    );
}

/// 相机矩阵合帧 oracle（E-0254 显式矩阵经组合层：载承矩阵诊断相机管线
/// +HUD 半屏 quad——帧==逐 tile 诊断 oracle+HUD 覆写，字节级）。
#[test]
fn camera_matrix_combined_frame_matches_oracle() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    // 2×2 格网手构（render_camview_e0254 `mesh_2x2` 同源：诊断属性互异）。
    let verts = (0..2u16)
        .flat_map(|row| {
            (0..2u16).flat_map(move |col| {
                let g = row * 2 + col;
                [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
                    .into_iter()
                    .map(move |(dx, dy)| war3::render::terrain_mesh::TerrainVertex {
                        x: col as f32 + dx,
                        y: row as f32 + dy,
                        ground14: g * 0x111,
                        rec3_flags: 0,
                        level_nibble: g as u8,
                        byte9: g as u8 * 3,
                        byte10: g as u8 * 5,
                    })
            })
        })
        .collect::<Vec<_>>();
    let mut indices = Vec::new();
    for cell in 0..4u32 {
        let base = cell * 4;
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    let mesh = TerrainMesh {
        layout: TileLayout::RowMajor,
        width: 2,
        height: 2,
        vertices: verts,
        indices,
    };
    // 载承显式矩阵（render_camview_e0254 `carrier_camera_frame` 同值；
    // world=origin+grid×128 → NDC 全覆盖）。
    let cam = TerrainCameraFrame {
        view_proj: [
            1.0 / 128.0,
            0.0,
            0.0,
            0.0, //
            0.0,
            1.0 / 128.0,
            0.0,
            0.0, //
            0.0,
            0.0,
            0.0,
            0.0, //
            -1.0,
            -1.0,
            0.5,
            1.0,
        ],
        world_origin: [0.0, 0.0],
        world_scale: TERRAIN_TILE_WORLD_UNITS,
    };
    let gpu = TerrainGpu::new_with_camera(
        &device,
        &queue,
        &mesh,
        wgpu::TextureFormat::Rgba8Unorm,
        &cam,
    )
    .expect("相机管线");
    assert!(gpu.has_camera());
    let (w, h) = diagnostic_target_size(2, 2);
    assert_eq!((w, h), (4, 2));
    // HUD：左半屏一块实色 quad。
    let green = [0u8, 200, 0, 255];
    let hud = DrawList {
        quads: vec![DrawQuad {
            dst: [0.0, 0.0, w as f32 / 2.0, h as f32],
            uv: [0.0, 0.0, 1.0, 1.0],
            uv_corners: None,
            texture: 0,
            color: [1.0; 4],
            frame_alpha: 1.0,
            z: None,
        }],
        textures: vec!["combined://hud-green-half".into()],
        texture_flags: vec![0],
        texture_modes: Vec::new(),
    };
    let hud_tex = vec![solid_texture(&device, &queue, green, "combined-cam-hud")];
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("combined-cam-target"),
        size: wgpu::Extent3d {
            width: w,
            height: h,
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
    let mut f3d = Frame3d::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let (frame, outcome) = read_frame(
        &mut f3d,
        &device,
        &queue,
        &view,
        RenderFrame {
            terrain: TerrainLayer::Diagnostic(&gpu),
            model: ModelSlot::Absent,
            model_anim_ms: None,
            hud: &hud,
            hud_textures: &hud_tex,
            camera: Some(&cam),
            world_models: None,
            splats: None,
        },
    );
    assert!(outcome.terrain_drawn && !outcome.terrain_textured);
    assert_eq!(outcome.hud_quads, 1);
    // oracle：显式矩阵把 2×2 tile 覆盖整个 4×2 目标（每 tile 两像素）；
    // 从像素中心反解行列（render_camview_e0254 `oracle_frame_under_carrier`
    // 同构，不读 GPU 输出），再 HUD 覆写左半。
    let mut base = Vec::new();
    for y in 0..h {
        let row = h - 1 - y;
        for x in 0..w {
            let cell = (row * 2 + x / 2) as usize;
            base.extend_from_slice(&diagnostic_encode_pixel(
                &mesh.vertices[cell * 4],
                x % 2 == 1,
            ));
        }
    }
    let expect = hud_overwrite_oracle(&base, w, h, &[(hud.quads[0].dst, green)]);
    assert_eq!(
        frame, expect,
        "相机矩阵合帧==CPU oracle（诊断地形+HUD 覆写）"
    );
    eprintln!(
        "COMBINED-CAM-REPRO {}x{} sha256={}",
        w,
        h,
        hex(&sha256(&frame))
    );
}

/// 纹理化地形层失败面（结构化拒，无隐式丢弃/沿用）：
/// 纹理化层+帧相机=`TerrainTexturedCameraUnsupported`；纹理化层格式
/// 失配=`LayerFormatMismatch{Terrain}`。
#[test]
fn textured_layer_failure_faces() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    // 1×1 实色单槽最小管线两份：Rgba8（相机拒支——格式门先行，相机门
    // 需同格式管线到达）/Bgra8（格式失配支）。
    let payloads = vec![war3::render::terrain_art::TerrainTexturePayload {
        slot: 0,
        tile_id: "T0".into(),
        blp_path: "none\\T0.blp".into(),
        width: 2,
        height: 2,
        rgba: [255u8, 0, 0, 255].repeat(4),
    }];
    let v = |x: f32, y: f32| war3::render::terrain_mesh::TerrainVertex {
        x,
        y,
        ground14: 0,
        rec3_flags: 0,
        level_nibble: 0,
        byte9: 0,
        byte10: 0,
    };
    let mesh = TerrainMesh {
        layout: TileLayout::RowMajor,
        width: 1,
        height: 1,
        vertices: vec![v(0.0, 0.0), v(1.0, 0.0), v(1.0, 1.0), v(0.0, 1.0)],
        indices: vec![0, 1, 2, 0, 2, 3],
    };
    let plan = TerrainLayerPlan::new(vec![TerrainLayerPass {
        layer: LAYER_WILDCARD,
        texture_slot_override: None,
        blend: BlendModeE0234::Opaque,
    }]);
    let build = |format| {
        TerrainTexturedGpu::new(&device, &queue, &mesh, format, &payloads, &plan, 0)
            .expect("纹理化管线")
    };
    let gpu = build(wgpu::TextureFormat::Rgba8Unorm);
    let gpu_bgra = build(wgpu::TextureFormat::Bgra8Unorm);
    let cam = TerrainCameraFrame {
        view_proj: [
            1.0, 0.0, 0.0, 0.0, //
            0.0, 1.0, 0.0, 0.0, //
            0.0, 0.0, 1.0, 0.0, //
            0.0, 0.0, 0.0, 1.0,
        ],
        world_origin: [0.0, 0.0],
        world_scale: 1.0,
    };
    let hud = DrawList::default();
    let hud_tex: Vec<wgpu::Texture> = vec![];
    let mut f3d = Frame3d::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    // 纹理化层+帧相机 → 结构化拒（纹理化管线无相机 uniform）。
    let err = f3d
        .encode_frame(
            &device,
            &queue,
            &make_view(&device),
            RenderFrame {
                terrain: TerrainLayer::Textured(&gpu),
                model: ModelSlot::Absent,
                model_anim_ms: None,
                hud: &hud,
                hud_textures: &hud_tex,
                camera: Some(&cam),
                world_models: None,
                splats: None,
            },
            wgpu::Color::TRANSPARENT,
        )
        .unwrap_err();
    assert_eq!(err, Frame3dError::TerrainTexturedCameraUnsupported);
    // 纹理化层格式失配（Bgra8 管线 vs Rgba8 帧）→ LayerFormatMismatch。
    let err = f3d
        .encode_frame(
            &device,
            &queue,
            &make_view(&device),
            RenderFrame {
                terrain: TerrainLayer::Textured(&gpu_bgra),
                model: ModelSlot::Absent,
                model_anim_ms: None,
                hud: &hud,
                hud_textures: &hud_tex,
                camera: None,
                world_models: None,
                splats: None,
            },
            wgpu::Color::TRANSPARENT,
        )
        .unwrap_err();
    assert_eq!(
        err,
        Frame3dError::LayerFormatMismatch {
            layer: war3::render::frame3d::FrameLayer::Terrain,
            pipeline: wgpu::TextureFormat::Bgra8Unorm,
            frame: wgpu::TextureFormat::Rgba8Unorm,
        }
    );
}

fn make_view(device: &wgpu::Device) -> wgpu::TextureView {
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("combined-fail-target"),
        size: wgpu::Extent3d {
            width: 8,
            height: 8,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    tex.create_view(&wgpu::TextureViewDescriptor::default())
}
