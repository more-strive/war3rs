//! 对局帧装配面验收（2026-11-16 渲染链窗）：真实地图首帧的**地形层+已证
//! 模型层** CPU 装配+GPU 就绪件+组合离屏帧。
//!
//! 证据（全部既有，零新取证）：
//! - **E-0212 刀15**：w3e 引擎读体（BootyBay 语料锚 v11/'L'/193×97，
//!   tests/game_session_e0212 + render_terrain_gpu_e0212 同源锚值）；
//! - **E-0235 语料锚二**：HeroArchMage.mdx（war3.mpq 档内
//!   `Units\Human\HeroArchMage\HeroArchMage.mdx`，182613B，sha256
//!   `693d6a43…`，tests/model_mdlx_e0235 在案）——解析核/骨架/纹理槽
//!   既有面；
//! - **E-0216①④ + E-0135/ADR-0002 §3**：组合序与 WARP 离屏确定性口径
//!   （render_frame3d 同款双跑逐位）。
//!
//! 边界声明（红线）：
//! - **本套件不宣称真实地图渲染完成**——地形=诊断编码（验证面编码非原版
//!   地形外观）；模型=显式声明已证语料档（HeroArchMage，**非真实对局实体
//!   驱动**——实体→模型路径解析源=U-ER-1 未证）；HUD=合成单 quad（结构
//!   承载，真实 HUD 链=game_client bin 面）。合成/结构面只验证结构。
//! - 相机回退承载/纹理灰回退/动画语义逐域未证=Pending（game_frame 档头
//!   声明），本套件不冒充原版观感。

mod common;

use std::path::{Path, PathBuf};

use common::sha256;
use war3::render::frame3d::{Frame3d, FrameOutcome, ModelSlot, RenderFrame, TerrainLayer};
use war3::render::frameui::{DrawList, DrawQuad};
use war3::render::game_frame::{
    ModelFace, ModelFaceError, SceneGpu, TerrainFace, PROVEN_MODEL_MPQ_PATH,
};
use war3::render::pollster;
use war3::render::terrain_mesh::TileLayout;
use war3::render::wgpu;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 组合帧目标尺寸（小目标足够承载层间判别；非诊断目标=Frame3d 帧）。
const TW: u32 = 256;
const TH: u32 = 192;

const CLEAR: wgpu::Color = wgpu::Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 1.0,
};

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 临时档名序号（套件内多测并行防同名竞速——render_terrain_gpu 同款）。
static TMP_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// war3.mpq 档内提取 Booty Bay → 临时容器路径（缺席=None skip-with-reason）。
fn booty_map() -> Option<PathBuf> {
    let src = Path::new(CORPUS).join("war3.mpq");
    if !src.exists() {
        eprintln!("SKIP_ENV: 缺基准语料 war3.mpq：{}", src.display());
        return None;
    }
    let mut archive = match war3::mpq::Archive::open(&src) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("SKIP_ENV: war3.mpq 打开失败：{e}");
            return None;
        }
    };
    let crypt = war3::mpq::CryptTable::new();
    let blob = match archive.read_file(&crypt, b"(2)BootyBay.w3m") {
        Ok(d) => d,
        Err(e) => {
            eprintln!("SKIP_ENV: BootyBay 提取失败：{e}");
            return None;
        }
    };
    let seq = TMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = std::env::temp_dir().join(format!("render_game_frame_booty_{seq}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    Some(tmp)
}

/// war3.mpq 档内读取闭包（ModelFace 注入口；None=语料缺席）。
fn mpq_reader() -> Option<impl FnMut(&str) -> std::io::Result<Vec<u8>>> {
    let src = Path::new(CORPUS).join("war3.mpq");
    if !src.exists() {
        eprintln!("SKIP_ENV: 缺基准语料 war3.mpq：{}", src.display());
        return None;
    }
    let mut archive = war3::mpq::Archive::open(&src).ok()?;
    let crypt = war3::mpq::CryptTable::new();
    Some(move |path: &str| archive.read_file(&crypt, path.as_bytes()))
}

/// 真档地形层（Booty Bay；语料缺席=None）。
fn booty_terrain() -> Option<TerrainFace> {
    let map = booty_map()?;
    let face = TerrainFace::from_map_file(&map, TileLayout::RowMajor)
        .unwrap_or_else(|e| panic!("BootyBay 地形层装配：{e}"));
    let _ = std::fs::remove_file(&map);
    Some(face)
}

/// 真档模型层（HeroArchMage；语料缺席=None）。
fn archmage_model() -> Option<ModelFace> {
    let mut read = mpq_reader()?;
    let face = ModelFace::from_reader(&mut read, PROVEN_MODEL_MPQ_PATH)
        .unwrap_or_else(|e| panic!("HeroArchMage 模型层装配：{e}"));
    Some(face)
}

// ── WARP 门（render_frame3d 同款；SKIP_ENV 不空转绿） ──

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
            eprintln!("SKIP_ENV: render_game_frame WARP 测试空转绿——适配器不可得（{e:?}）");
            let msg = format!("{e:?}");
            assert!(!msg.is_empty(), "阻塞原因可观察");
            None
        }
    }
}

fn make_target(device: &wgpu::Device) -> (wgpu::Texture, wgpu::TextureView) {
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("game-frame-test-target"),
        size: wgpu::Extent3d {
            width: TW,
            height: TH,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
    (tex, view)
}

/// 组合+read back（render_frame3d 同款：同 encoder 追加拷贝→提交→映射剥行）。
fn read_frame(
    f3d: &mut Frame3d,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    view: &wgpu::TextureView,
    frame: RenderFrame<'_>,
) -> (Vec<u8>, FrameOutcome) {
    let (mut encoder, outcome) = f3d
        .encode_frame(device, queue, view, frame, CLEAR)
        .unwrap_or_else(|e| panic!("组合帧编码：{e}"));
    let size = view.texture().size();
    let bytes_per_row = size.width * 4;
    let padded = bytes_per_row.next_multiple_of(256);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("game-frame-test-readback"),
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
        let start = row * padded as usize;
        out.extend_from_slice(&data[start..start + bytes_per_row as usize]);
    }
    drop(data);
    readback.unmap();
    (out, outcome)
}

// ── CPU 装配面 ──

/// 真实地图地形层：Booty Bay v11/'L'/193×97 锚+网格数锚+双建确定性。
#[test]
fn terrain_face_real_map_booty_bay() {
    let Some(face) = booty_terrain() else {
        return;
    };
    assert_eq!(face.data.version, 11, "w3e 版本锚");
    assert_eq!(face.data.tileset_letter, b'L', "tileset 字母锚");
    assert_eq!(face.data.width, 193, "w3e 宽锚（六图判读）");
    assert_eq!(face.data.height, 97, "w3e 高锚");
    assert_eq!(face.data.tile_count(), 193 * 97, "tile 数=宽×高");
    assert_eq!(face.mesh.width, 193, "网格宽透传");
    assert_eq!(face.mesh.height, 97, "网格高透传");
    assert_eq!(face.mesh.vertices.len(), 193 * 97 * 4, "顶点数锚");
    assert_eq!(face.mesh.indices.len(), 193 * 97 * 6, "索引数锚");
    // 双建确定性（纯函数链：同输入同输出）。
    let map = booty_map().expect("第二次提取");
    let again = TerrainFace::from_map_file(&map, TileLayout::RowMajor)
        .unwrap_or_else(|e| panic!("第二次装配：{e}"));
    let _ = std::fs::remove_file(&map);
    assert_eq!(face.data, again.data, "结构层双建相等");
    assert_eq!(face.mesh, again.mesh, "网格双建逐顶点相等");
    // 网格内容哈希（真档确定性锚——打印记录，指纹随实现面演进由本测守护）。
    let mut packed = Vec::with_capacity(face.mesh.vertices.len() * 16);
    war3::render::terrain_gpu::pack_terrain_vertices_into(&face.mesh.vertices, &mut packed);
    println!(
        "game-frame terrain booty-bay w3e_pack sha256={}",
        hex(&sha256(&packed))
    );
}

/// 已证语料模型层：资源身份锚（长度+SHA-256）+装配面锚+纹理载荷对齐。
#[test]
fn model_face_proven_corpus_archmage() {
    const LEN: usize = 182_613;
    const SHA: &str = "693d6a438cbe7620227e4bf1fb4b772cb956038d72efadeb025593f2b530baea";
    // 资源身份（真档字节级锚——tests/model_mdlx_e0235 同源）。
    let mut read = match mpq_reader() {
        Some(r) => r,
        None => return,
    };
    let raw = read(PROVEN_MODEL_MPQ_PATH).expect("真档读取");
    assert_eq!(raw.len(), LEN, "HeroArchMage.mdx 解出长度");
    assert_eq!(hex(&sha256(&raw)), SHA, "HeroArchMage.mdx SHA-256");
    // 装配面。
    let face = archmage_model().expect("装配");
    assert_eq!(face.path, PROVEN_MODEL_MPQ_PATH);
    assert!(!face.mesh.parts.is_empty(), "部件非空（真档 geosets）");
    assert!(
        face.mesh.vertices.len() > 0 && face.mesh.indices.len() > 0,
        "网格非空"
    );
    assert!(face.animated(), "真档带骨架（骨架+骨表齐备=动画路径）");
    assert_eq!(
        face.textures.len(),
        face.mesh.texture_paths.len(),
        "纹理载荷与 TEXS 路径下标严格对齐"
    );
    assert_eq!(
        face.tex_failed.len(),
        face.textures
            .iter()
            .filter(|t| t.width == 1 && t.height == 1 && t.rgba == vec![255, 255, 255, 255])
            .count(),
        "软记录数=白垫数（对齐守卫）"
    );
    assert!(
        !face.camera_from_model,
        "HeroArchMage 无 CAMS（工程回退承载面；若语料增相机此锚须复核）"
    );
    println!(
        "game-frame model archmage parts={} verts={} tris={} tex={} tex_fail={} nodes={} period_ms={} camera_from_model={}",
        face.mesh.parts.len(),
        face.mesh.vertices.len(),
        face.mesh.indices.len() / 3,
        face.textures.len(),
        face.tex_failed.len(),
        face.skeleton.as_ref().map(|s| s.node_count()).unwrap_or(0),
        face.skeleton.as_ref().map(|s| s.period_ms).unwrap_or(0),
        face.camera_from_model,
    );
}

/// 失败面：档内路径 miss=Read（结构化拒绝）；非模型字节=Parse。
#[test]
fn model_face_error_faces() {
    let mut read = match mpq_reader() {
        Some(r) => r,
        None => return,
    };
    let miss = ModelFace::from_reader(&mut read, "Units\\NoSuch\\Model.mdx");
    assert!(
        matches!(miss, Err(ModelFaceError::Read(_))),
        "路径 miss=Read 拒（非 Err(Read)=装配面失守）"
    );
    let junk = ModelFace::from_reader(&mut read, "(2)BootyBay.w3m");
    assert!(
        matches!(junk, Err(ModelFaceError::Parse(_))),
        "非模型字节=Parse 拒（魔数门；非 Err(Parse)=错误面失守）"
    );
}

// ── 组合离屏帧（地形+已证模型+HUD） ──

/// 真实地图首帧组合：三层次序观察面+双跑逐位稳定+层间差分判别。
///
/// 层间差分判别（诊断地形全帧铺满前提下的三体差）：
/// 1. T+M+H != T+M（HUD 确实绘制——后置层差分）；
/// 2. T+M+H != T+H（模型确实绘制——中层差分）；
/// 3. T+M+H != T（模型+HUD 联合确实绘制）。
#[test]
fn composite_real_first_frame_terrain_model_hud() {
    let Some(terrain) = booty_terrain() else {
        return;
    };
    let Some(model) = archmage_model() else {
        return;
    };
    let Some((device, queue)) = warp_device() else {
        return;
    };
    // HUD 层（合成单 quad；2×2 纯绿纹理——结构承载）。
    let green_tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("game-frame-hud-green"),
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
            texture: &green_tex,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &[0, 200, 0, 255].repeat(4),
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
    let hud = DrawList {
        quads: vec![DrawQuad {
            dst: [0.0, 0.0, 80.0, 60.0],
            uv: [0.0, 0.0, 1.0, 1.0],
            uv_corners: None,
            texture: 0,
            color: [1.0; 4],
            frame_alpha: 1.0,
            z: None,
        }],
        textures: vec!["game-frame://hud-green".into()],
        texture_flags: vec![0],
        texture_modes: Vec::new(),
    };
    let hud_textures = vec![green_tex];
    let empty = DrawList {
        quads: vec![],
        textures: vec![],
        texture_flags: vec![],
        texture_modes: Vec::new(),
    };
    let empty_tex: Vec<wgpu::Texture> = vec![];

    // Run A：四体组合帧（T / T+M / T+H / T+M+H）。
    let mut scene = SceneGpu::new(
        &device,
        &queue,
        wgpu::TextureFormat::Rgba8Unorm,
        &terrain,
        &model,
    );
    let mut f3d = Frame3d::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let (tex, view) = make_target(&device);
    let (t_only, out_t) = read_frame(
        &mut f3d,
        &device,
        &queue,
        &view,
        RenderFrame {
            terrain: TerrainLayer::Diagnostic(&scene.terrain),
            model: ModelSlot::Absent,
            model_anim_ms: None,
            hud: &empty,
            hud_textures: &empty_tex,
            camera: None,
            world_models: None,
            splats: None,
        },
    );
    assert!(out_t.terrain_drawn && !out_t.model_drawn);
    let (tm, out_tm) = read_frame(
        &mut f3d,
        &device,
        &queue,
        &view,
        RenderFrame {
            terrain: TerrainLayer::Diagnostic(&scene.terrain),
            model: ModelSlot::Attached(&mut scene.model),
            model_anim_ms: Some(0.0),
            hud: &empty,
            hud_textures: &empty_tex,
            camera: None,
            world_models: None,
            splats: None,
        },
    );
    assert!(out_tm.terrain_drawn && out_tm.model_drawn);
    assert_eq!(out_tm.anim_applied, Some(0.0), "显式动画时刻透传");
    let (th, _) = read_frame(
        &mut f3d,
        &device,
        &queue,
        &view,
        RenderFrame {
            terrain: TerrainLayer::Diagnostic(&scene.terrain),
            model: ModelSlot::Absent,
            model_anim_ms: None,
            hud: &hud,
            hud_textures: &hud_textures,
            camera: None,
            world_models: None,
            splats: None,
        },
    );
    let (full, out_full) = read_frame(
        &mut f3d,
        &device,
        &queue,
        &view,
        RenderFrame {
            terrain: TerrainLayer::Diagnostic(&scene.terrain),
            model: ModelSlot::Attached(&mut scene.model),
            model_anim_ms: Some(0.0),
            hud: &hud,
            hud_textures: &hud_textures,
            camera: None,
            world_models: None,
            splats: None,
        },
    );
    assert_eq!(out_full.hud_quads, 1, "HUD 层 quad 计数");
    assert!(
        out_full.terrain_drawn && out_full.model_drawn,
        "地形+模型层在场（真实地图首帧三体组合）"
    );
    // 层间差分判别。
    assert_ne!(full, tm, "HUD 确实绘制（T+M+H≠T+M）");
    assert_ne!(full, th, "模型确实绘制（T+M+H≠T+H）");
    assert_ne!(full, t_only, "模型+HUD 联合确实绘制（≠T）");
    assert_ne!(tm, t_only, "模型在中层确实绘制（T+M≠T）");
    // 诊断地形全帧铺满（非退化）：帧非纯 clear 色。
    let px = [0.0f32, 0.0, 0.0, 1.0];
    let clear_bytes = [
        (px[0] * 255.0) as u8,
        (px[1] * 255.0) as u8,
        (px[2] * 255.0) as u8,
        255,
    ];
    assert!(
        full.chunks_exact(4).any(|c| c != clear_bytes),
        "地形诊断编码铺满（非纯 clear 帧）"
    );
    println!(
        "game-frame composite booty+archmage+hud sha256={} bytes={}",
        hex(&sha256(&full)),
        full.len()
    );
    drop(tex);

    // Run B：全新 SceneGpu（独立 GPU 资源）+同输入 → 双跑逐位全等
    // （WARP 确定性口径，ADR-0002 审定点②）。
    let scene_b = SceneGpu::new(
        &device,
        &queue,
        wgpu::TextureFormat::Rgba8Unorm,
        &terrain,
        &model,
    );
    let mut model_b = scene_b.model;
    let terrain_b = &scene_b.terrain;
    let mut f3d_b = Frame3d::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let (tex_b, view_b) = make_target(&device);
    let (full_b, _) = read_frame(
        &mut f3d_b,
        &device,
        &queue,
        &view_b,
        RenderFrame {
            terrain: TerrainLayer::Diagnostic(terrain_b),
            model: ModelSlot::Attached(&mut model_b),
            model_anim_ms: Some(0.0),
            hud: &hud,
            hud_textures: &hud_textures,
            camera: None,
            world_models: None,
            splats: None,
        },
    );
    assert_eq!(full, full_b, "双跑逐位全等（独立 GPU 资源同输入）");
    drop(tex_b);
}
