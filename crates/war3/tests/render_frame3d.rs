//! frame3d 组合层验收（正式 RenderFrame 数据组合：Terrain→Model→HUD
//! 固定绘制序，单一 encoder/帧目标，结构化失败面）。
//!
//! 证据（全部既有，零新取证）：E-0212 刀15（terrain_gpu 诊断输入）+
//! E-0235 刀2/3/10（model3d 静态/纹理化/CPU 蒙皮）+ E-0216 事实①④
//! （呈现环 clear→内容序）+ E-0135/ADR-0002 §3+审定点②（WARP 离屏
//! 字节级口径）。
//!
//! 等价承诺（验收输入/预期）：
//! 1. **层间序=字节判别**：T+M==M-only（模型全覆盖→模型在地形后）；
//!    T+M+H==H-only（HUD 全覆盖→HUD 最后）；T+H 半屏直检（左半=HUD
//!    纯色字节、右半=地形诊断右半编码——全手工字节断言）。
//! 2. **地形过组合层==CPU oracle**：1×1 格网、目标=诊断尺寸 2×1，
//!    全帧==`diagnostic_encode_pixel` 逐字节。
//! 3. **双 run 字节稳定**（WARP 确定性）：全栈两跑逐位全等。
//! 4. **动画面经组合层**：合成骨架（1 骨 KGTR 0→1000ms 位移），t=0 与
//!    t=1000 帧字节互异、同 t 双跑全等、`anim_applied=Some(t)`。
//! 5. **失败面**：ModelMissing/ModelEmpty/ModelTextureMissing/Hud
//!    TextureMissing/LayerFormatMismatch(terrain·model)/TargetFormat
//!    Mismatch/空地形上游门（`TerrainGpu::new` Err 链演示）——全部
//!    CPU 前置检，失败帧零提交。
//! 6. **合法空帧**：三层全空+空 DrawList → Ok、全帧=clear 字节。
//!
//! 边界声明：诊断编码色=验证面编码，非原版地形/模型外观；相机/光照/
//! 剔除/材质混合语义未证=Pending（任务记录
//! `.zcode/plans/plan-frame3d-20261116.md`），本套件不宣称呈现还原。

mod common;

use war3::model::{BoneNode, GenObject, KeyFrameF32, KeyTrackF32, MdlxModel, Sequence};
use war3::render::frame3d::{
    Frame3d, Frame3dError, FrameLayer, FrameOutcome, ModelSlot, RenderFrame, TerrainLayer,
};
use war3::render::frame_splat::{SplatFrame, SplatStation};
use war3::render::frameui::{DrawList, DrawQuad};
use war3::render::model3d::{
    MenuMaterial, MeshPart, Model3dRenderer, ModelMesh, SceneCamera, TexturePayload,
};
use war3::render::pollster;
use war3::render::splat_draw::SplatColorInputs;
use war3::render::terrain_cliff_fallback::{
    FallbackObject, FallbackRegistry, CLASS_MARKER_2, CLASS_SELECTION_CIRCLE, CLASS_UBERSPLAT,
    CREATE_FLAGS, SLOT_GATE_40, SLOT_SHOWN, SLOT_VISIBLE,
};
use war3::render::terrain_gpu::{diagnostic_encode_pixel, TerrainGpu, TerrainGpuError};
use war3::render::terrain_mesh::{TerrainMesh, TerrainVertex, TileLayout};
use war3::render::wgpu;

const W: u32 = 16;
const H: u32 = 16;

const CLEAR: wgpu::Color = wgpu::Color {
    r: 0.2,
    g: 0.4,
    b: 0.6,
    a: 1.0,
};

// ── WARP 门（render_terrain_gpu_e0216 同款；激活配方=PATH 剥 Windows
// Kits，e0107 归因链） ──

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
            eprintln!("SKIP_ENV: render_frame3d WARP 测试空转绿——适配器不可得（{e:?}）");
            let msg = format!("{e:?}");
            assert!(!msg.is_empty(), "阻塞原因可观察");
            None
        }
    }
}

// ── 共用件 ──

fn make_target(
    device: &wgpu::Device,
    w: u32,
    h: u32,
    format: wgpu::TextureFormat,
) -> (wgpu::Texture, wgpu::TextureView) {
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("frame3d-test-target"),
        size: wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
    (tex, view)
}

/// 2×2 纯色纹理（模型/HUD 共用载荷面）。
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

/// 1×1 格网手构 mesh（全 NDC 覆盖单 tile；诊断编码=tile0 手算锚
/// 左=[0xBC,0x2A,0xC2,0x05]/右=[0x11,0x22,0x00,0xFF]）。
fn terrain_mesh_1x1() -> TerrainMesh {
    let v = |x: f32, y: f32| TerrainVertex {
        x,
        y,
        ground14: 0x2ABC,
        rec3_flags: 0x00C2,
        level_nibble: 0x05,
        byte9: 0x11,
        byte10: 0x22,
    };
    TerrainMesh {
        layout: TileLayout::RowMajor,
        width: 1,
        height: 1,
        vertices: vec![v(0.0, 0.0), v(1.0, 0.0), v(1.0, 1.0), v(0.0, 1.0)],
        indices: vec![0, 1, 2, 0, 2, 3],
    }
}

/// 过覆盖全视口模型网格：XZ 面 ±100 四边形 @y=0；相机 eye(0,-120,0)→
/// 原点（基右=+X/上=+Z/前向=+Y，非退化），fov=0.9/aspect=4:3 → 视口半
/// 宽/半高 @120≈77.4/58.0 <100——四角全越 NDC ±1，逐像素全覆盖。
fn full_cover_model_mesh() -> ModelMesh {
    let q = |x: f32, z: f32, u: f32, v: f32| [x, 0.0, z, u, v];
    ModelMesh {
        vertices: vec![
            q(-100.0, -100.0, 0.0, 0.0),
            q(100.0, -100.0, 1.0, 0.0),
            q(100.0, 100.0, 1.0, 1.0),
            q(-100.0, 100.0, 0.0, 1.0),
        ],
        indices: vec![0, 1, 2, 0, 2, 3],
        parts: vec![MeshPart {
            index_range: (0, 6),
            texture_slot: Some(0),
            texture_wrap: 3,
            filter_mode: 0,
            menu_material: Default::default(),
        }],
        texture_paths: vec!["frame3d://solid-red".into()],
        ..Default::default()
    }
}

/// 全覆盖相机（full_cover_model_mesh 配对——见该函数覆盖推导）。
fn cover_camera() -> SceneCamera {
    SceneCamera {
        eye: [0.0, -120.0, 0.0],
        at: [0.0, 0.0, 0.0],
        fov: 0.9,
        near: 1.0,
        far: 35000.0,
    }
}

fn model_textures() -> Vec<TexturePayload> {
    vec![TexturePayload {
        width: 2,
        height: 2,
        rgba: vec![200u8, 0, 0, 255].repeat(4),
    }]
}

#[test]
fn world_material_tint_modulates_rgb_and_preserves_alpha() {
    use war3::render::frame3d::{WorldModelDraw, WorldModels};

    let Some((device, queue)) = warp_device() else {
        return;
    };
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let (_target, view) = make_target(&device, W, H, format);
    let camera = cover_camera();
    let mesh = full_cover_model_mesh();
    let textures = [TexturePayload {
        width: 1,
        height: 1,
        rgba: vec![200, 150, 100, 230],
    }];
    let mut renderers = [Model3dRenderer::new(
        &device, &queue, format, &mesh, &camera, &textures,
    )];
    let draws = [WorldModelDraw {
        renderer: 0,
        world: war3::render::entity_binding::ModelTransform::identity().matrix(),
    }];
    let mut frame = Frame3d::new(&device, &queue, format);
    let hud = empty_hud();
    for (tint, expected) in [
        ([255; 3], [200, 150, 100, 230]),
        ([128, 85, 0], [100, 50, 0, 230]),
        ([255; 3], [200, 150, 100, 230]),
    ] {
        renderers[0].set_material_tint(tint);
        let mut input = RenderFrame::hud_only(&hud, &[]);
        input.world_models = Some(WorldModels {
            renderers: &mut renderers,
            draws: &draws,
            view_proj: Model3dRenderer::view_proj_of(&camera),
            anim_ms: Some(0.0),
            particles: None,
        });
        let (pixels, outcome) = read_frame(&mut frame, &device, &queue, &view, input).unwrap();
        assert_eq!(outcome.world_model_instances, 1);
        let center = ((H / 2 * W + W / 2) * 4) as usize;
        assert_eq!(pixels[center..center + 4], expected, "tint={tint:?}");
    }
}

/// 组合+read back（同 encoder 追加拷贝→提交→映射；render_terrain_gpu
/// 离屏面同款去行填充）。
fn read_frame(
    f3d: &mut Frame3d,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    view: &wgpu::TextureView,
    frame: RenderFrame<'_>,
) -> Result<(Vec<u8>, FrameOutcome), Frame3dError> {
    read_frame_with_clear(f3d, device, queue, view, frame, CLEAR)
}

fn read_frame_with_clear(
    f3d: &mut Frame3d,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    view: &wgpu::TextureView,
    frame: RenderFrame<'_>,
    clear: wgpu::Color,
) -> Result<(Vec<u8>, FrameOutcome), Frame3dError> {
    let (mut encoder, outcome) = f3d.encode_frame(device, queue, view, frame, clear)?;
    let size = view.texture().size();
    let bytes_per_row = size.width * 4;
    let padded = bytes_per_row.next_multiple_of(256);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("frame3d-test-readback"),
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
    Ok((out, outcome))
}

fn empty_hud() -> DrawList {
    DrawList {
        quads: vec![],
        textures: vec![],
        texture_flags: vec![],
        texture_modes: Vec::new(),
    }
}

fn hud_quad(dst: [f32; 4]) -> DrawQuad {
    DrawQuad {
        dst,
        uv: [0.0, 0.0, 1.0, 1.0],
        uv_corners: None,
        texture: 0,
        color: [1.0; 4],
        frame_alpha: 1.0,
        z: None,
    }
}

/// E-0193a / E-0333 / E-0268：只限制世界层。先验上下边界，再用
/// ConsoleUI.fdf 实发的 ALPHAKEY 面验证透明处清黑、非透明处仍绘制。
#[test]
fn world_viewport_keeps_console_and_black_clear_outside_world() {
    use war3::game_hud::{frame_chain::world_viewport, HudAssetContext, HudRuntime};
    use war3::game_session::{LoadPolicy, LoadSession, StartOutcome};
    use war3::render::{texture::rgba8_payload, upload_rgba8_mips, CLEAR_COLOR};

    let Some((device, queue)) = warp_device() else {
        return;
    };
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let (_target, view) = make_target(&device, 800, 600, format);
    let terrain = TerrainGpu::new(&device, &queue, &terrain_mesh_1x1(), format).unwrap();
    let mut f3d = Frame3d::new(&device, &queue, format);
    f3d.set_world_viewport(Some(world_viewport()));
    let mut draw = |layer, hud: &DrawList, textures: &[wgpu::Texture]| {
        let mut frame = RenderFrame::hud_only(hud, textures);
        frame.terrain = layer;
        read_frame_with_clear(&mut f3d, &device, &queue, &view, frame, CLEAR_COLOR)
            .unwrap()
            .0
    };
    let world = draw(TerrainLayer::Diagnostic(&terrain), &empty_hud(), &[]);
    let pixel = |bytes: &[u8], x: usize, y: usize| -> [u8; 4] {
        let i = 4 * (800 * y + x);
        bytes[i..i + 4].try_into().unwrap()
    };
    let black = [0, 0, 0, 255];
    for y in 0..600 {
        let expected = if (20..471).contains(&y) {
            [0x11, 0x22, 0, 255]
        } else {
            black
        };
        assert_eq!(pixel(&world, 625, y), expected, "world y={y}");
    }

    let corpus = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
    let map = corpus.join("DotA v6.83d.w3x");
    let policy = LoadPolicy {
        base_files: &["war3map.w3i"],
    };
    let StartOutcome::Started(session) = LoadSession::new(&map, policy).run() else {
        panic!("DotA session");
    };
    for skin in ["NightElf", "Undead", "Human", "Orc"] {
        let assets = HudAssetContext::new(corpus.join("WarcraftIIIFrozenThrone")).with_skin(skin);
        let mut runtime = HudRuntime::bind(&session, assets).unwrap();
        let (hud, _) = runtime.first_frame();
        let tile = format!("{skin}UITile02").to_ascii_lowercase();
        assert!(hud.textures.iter().any(|p| p.to_ascii_lowercase().contains(&tile)));
        let textures: Vec<_> = hud
            .textures
            .iter()
            .map(|path| {
                let raw = runtime.read_texture_bytes(path).unwrap();
                let surface = war3::assetflow::decode_blp_bytes(&raw, 0).unwrap();
                let rgba = rgba8_payload(&surface.pixels, 0).unwrap();
                upload_rgba8_mips(&device, &queue, surface.width, surface.height, &[(0, rgba)])
            })
            .collect();
        let ui = draw(TerrainLayer::None, &hud, &textures);
        let composite = draw(TerrainLayer::Diagnostic(&terrain), &hud, &textures);
        for (x, y) in [(400, 540), (625, 490), (627, 535), (650, 560)] {
            assert_eq!(pixel(&composite, x, y), black, "console ({x},{y})");
        }
        for rows in [0..20, 471..600] {
            let band = rows.start * 3200..rows.end * 3200;
            assert!(ui[band.clone()].chunks_exact(4).any(|px| px != black));
            assert!(ui[band.clone()] == composite[band], "HUD band {rows:?}");
        }
        // 顶栏正中的 FDF 留空处跨越世界上沿。
        assert_eq!(pixel(&composite, 405, 19), black);
        assert_eq!(pixel(&composite, 405, 20), pixel(&world, 405, 20));
        assert_eq!(pixel(&composite, 625, 300), pixel(&world, 625, 300));
    }
}

// ── 序=字节判别 ──

/// T+M == M-only（模型全覆盖：模型在地形后——地形不可见）且 T+M != T
/// （模型确实绘制）。
#[test]
fn order_model_over_terrain_full_coverage() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let (tex, view) = make_target(&device, W, H, wgpu::TextureFormat::Rgba8Unorm);
    let mesh = terrain_mesh_1x1();
    let terrain =
        TerrainGpu::new(&device, &queue, &mesh, wgpu::TextureFormat::Rgba8Unorm).expect("地形提交");
    let mut model = Model3dRenderer::new(
        &device,
        &queue,
        wgpu::TextureFormat::Rgba8Unorm,
        &full_cover_model_mesh(),
        &cover_camera(),
        &model_textures(),
    );
    let mut f3d = Frame3d::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let hud = empty_hud();
    let hud_tex: Vec<wgpu::Texture> = vec![];
    // T-only。
    let (t_only, out_t) = read_frame(
        &mut f3d,
        &device,
        &queue,
        &view,
        RenderFrame {
            terrain: TerrainLayer::Diagnostic(&terrain),
            model: ModelSlot::Absent,
            model_anim_ms: None,
            hud: &hud,
            hud_textures: &hud_tex,
            camera: None,
            world_models: None,
            splats: None,
        },
    )
    .expect("T-only 帧");
    assert!(out_t.terrain_drawn && !out_t.model_drawn && out_t.hud_quads == 0);
    // M-only。
    let (m_only, out_m) = read_frame(
        &mut f3d,
        &device,
        &queue,
        &view,
        RenderFrame {
            terrain: TerrainLayer::None,
            model: ModelSlot::Attached(&mut model),
            model_anim_ms: None,
            hud: &hud,
            hud_textures: &hud_tex,
            camera: None,
            world_models: None,
            splats: None,
        },
    )
    .expect("M-only 帧");
    assert!(!out_m.terrain_drawn && out_m.model_drawn && out_m.anim_applied.is_none());
    // T+M。
    let (tm, out_tm) = read_frame(
        &mut f3d,
        &device,
        &queue,
        &view,
        RenderFrame {
            terrain: TerrainLayer::Diagnostic(&terrain),
            model: ModelSlot::Attached(&mut model),
            model_anim_ms: None,
            hud: &hud,
            hud_textures: &hud_tex,
            camera: None,
            world_models: None,
            splats: None,
        },
    )
    .expect("T+M 帧");
    assert!(out_tm.terrain_drawn && out_tm.model_drawn);
    assert_eq!(tm, m_only, "T+M==M-only（模型全覆盖=模型在地形后）");
    assert_ne!(tm, t_only, "模型确实绘制（非退化前置）");
    drop(tex);
}

/// T+M+H == H-only（HUD 全覆盖：HUD 在模型后）且 T+M+H != T+M（HUD 确实
/// 绘制）。
#[test]
fn order_hud_over_all_full_coverage() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let (tex, view) = make_target(&device, W, H, wgpu::TextureFormat::Rgba8Unorm);
    let terrain = TerrainGpu::new(
        &device,
        &queue,
        &terrain_mesh_1x1(),
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .expect("地形提交");
    let mut model = Model3dRenderer::new(
        &device,
        &queue,
        wgpu::TextureFormat::Rgba8Unorm,
        &full_cover_model_mesh(),
        &cover_camera(),
        &model_textures(),
    );
    let hud_tex = vec![solid_texture(
        &device,
        &queue,
        [0, 200, 0, 255],
        "frame3d-hud-green",
    )];
    let full_hud = DrawList {
        quads: vec![hud_quad([0.0, 0.0, W as f32, H as f32])],
        textures: vec!["hud-green".into()],
        texture_flags: vec![0],
        texture_modes: Vec::new(),
    };
    let empty = empty_hud();
    let empty_tex: Vec<wgpu::Texture> = vec![];
    let mut f3d = Frame3d::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    // H-only。
    let (h_only, out_h) = read_frame(
        &mut f3d,
        &device,
        &queue,
        &view,
        RenderFrame::hud_only(&full_hud, &hud_tex),
    )
    .expect("H-only 帧");
    assert!(!out_h.terrain_drawn && !out_h.model_drawn && out_h.hud_quads == 1);
    // T+M（空 HUD）。
    let (tm, _) = read_frame(
        &mut f3d,
        &device,
        &queue,
        &view,
        RenderFrame {
            terrain: TerrainLayer::Diagnostic(&terrain),
            model: ModelSlot::Attached(&mut model),
            model_anim_ms: None,
            hud: &empty,
            hud_textures: &empty_tex,
            camera: None,
            world_models: None,
            splats: None,
        },
    )
    .expect("T+M 帧");
    // T+M+H。
    let (tmh, out_tmh) = read_frame(
        &mut f3d,
        &device,
        &queue,
        &view,
        RenderFrame {
            terrain: TerrainLayer::Diagnostic(&terrain),
            model: ModelSlot::Attached(&mut model),
            model_anim_ms: None,
            hud: &full_hud,
            hud_textures: &hud_tex,
            camera: None,
            world_models: None,
            splats: None,
        },
    )
    .expect("T+M+H 帧");
    assert!(out_tmh.terrain_drawn && out_tmh.model_drawn && out_tmh.hud_quads == 1);
    assert_eq!(tmh, h_only, "T+M+H==H-only（HUD 全覆盖=HUD 在最后）");
    assert_ne!(tmh, tm, "HUD 确实绘制（非退化前置）");
    drop(tex);
}

/// T+H 半屏直检（全手工字节）：HUD 盖左半=[0,200,0,255]（纯绿纹理×白
/// 顶点色、混合关），右半=地形诊断右半编码 [0x11,0x22,0x00,0xFF]
/// （1×1 格网 grid.x>0.5 域）。
#[test]
fn order_half_screen_direct_bytes() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let (tex, view) = make_target(&device, W, H, wgpu::TextureFormat::Rgba8Unorm);
    let terrain = TerrainGpu::new(
        &device,
        &queue,
        &terrain_mesh_1x1(),
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .expect("地形提交");
    let hud_tex = vec![solid_texture(
        &device,
        &queue,
        [0, 200, 0, 255],
        "frame3d-hud-green",
    )];
    let half_hud = DrawList {
        quads: vec![hud_quad([0.0, 0.0, W as f32 / 2.0, H as f32])],
        textures: vec!["hud-green".into()],
        texture_flags: vec![0],
        texture_modes: Vec::new(),
    };
    let mut f3d = Frame3d::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let (frame, out) = read_frame(
        &mut f3d,
        &device,
        &queue,
        &view,
        RenderFrame {
            terrain: TerrainLayer::Diagnostic(&terrain),
            model: ModelSlot::Absent,
            model_anim_ms: None,
            hud: &half_hud,
            hud_textures: &hud_tex,
            camera: None,
            world_models: None,
            splats: None,
        },
    )
    .expect("T+H 帧");
    assert!(out.terrain_drawn && out.hud_quads == 1 && !out.model_drawn);
    assert_eq!(frame.len(), (W * H * 4) as usize);
    for y in 0..H as usize {
        for x in 0..W as usize {
            let px = &frame[(y * W as usize + x) * 4..(y * W as usize + x) * 4 + 4];
            if x < W as usize / 2 {
                assert_eq!(px, &[0, 200, 0, 255], "左半=HUD 绿 @({x},{y})");
            } else {
                assert_eq!(
                    px,
                    &[0x11, 0x22, 0x00, 0xFF],
                    "右半=地形诊断右编码 @({x},{y})"
                );
            }
        }
    }
    drop(tex);
}

/// 地形过组合层==CPU oracle：1×1 格网、目标=诊断尺寸 2×1，全帧逐字节==
/// diagnostic_encode_pixel（terrain_gpu 离屏面同源锚经组合层复演）。
#[test]
fn terrain_matches_cpu_oracle_through_composition() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let (tex, view) = make_target(&device, 2, 1, wgpu::TextureFormat::Rgba8Unorm);
    let mesh = terrain_mesh_1x1();
    let terrain =
        TerrainGpu::new(&device, &queue, &mesh, wgpu::TextureFormat::Rgba8Unorm).expect("地形提交");
    let hud = empty_hud();
    let hud_tex: Vec<wgpu::Texture> = vec![];
    let mut f3d = Frame3d::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let (frame, _) = read_frame(
        &mut f3d,
        &device,
        &queue,
        &view,
        RenderFrame {
            terrain: TerrainLayer::Diagnostic(&terrain),
            model: ModelSlot::Absent,
            model_anim_ms: None,
            hud: &hud,
            hud_textures: &hud_tex,
            camera: None,
            world_models: None,
            splats: None,
        },
    )
    .expect("组合帧");
    let v = &mesh.vertices[0];
    let mut oracle = Vec::new();
    oracle.extend_from_slice(&diagnostic_encode_pixel(v, false));
    oracle.extend_from_slice(&diagnostic_encode_pixel(v, true));
    assert_eq!(frame, oracle, "组合层地形==CPU oracle 逐字节");
    drop(tex);
}

/// 双 run 字节稳定（WARP 确定性，ADR-0002 审定点②）：全栈两跑逐位全等。
#[test]
fn double_run_byte_stability() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let (tex, view) = make_target(&device, W, H, wgpu::TextureFormat::Rgba8Unorm);
    let terrain = TerrainGpu::new(
        &device,
        &queue,
        &terrain_mesh_1x1(),
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .expect("地形提交");
    let mut model = Model3dRenderer::new(
        &device,
        &queue,
        wgpu::TextureFormat::Rgba8Unorm,
        &full_cover_model_mesh(),
        &cover_camera(),
        &model_textures(),
    );
    let hud_tex = vec![solid_texture(
        &device,
        &queue,
        [0, 200, 0, 255],
        "frame3d-hud-green",
    )];
    let hud = DrawList {
        quads: vec![hud_quad([0.0, 0.0, W as f32, H as f32])],
        textures: vec!["hud-green".into()],
        texture_flags: vec![0],
        texture_modes: Vec::new(),
    };
    let mut f3d = Frame3d::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let mut run = |model: &mut Model3dRenderer| {
        read_frame(
            &mut f3d,
            &device,
            &queue,
            &view,
            RenderFrame {
                terrain: TerrainLayer::Diagnostic(&terrain),
                model: ModelSlot::Attached(model),
                model_anim_ms: None,
                hud: &hud,
                hud_textures: &hud_tex,
                camera: None,
                world_models: None,
                splats: None,
            },
        )
        .expect("全栈帧")
    };
    let (a, _) = run(&mut model);
    let (b, _) = run(&mut model);
    assert_eq!(a, b, "双 run 逐位全等（WARP 确定性）");
    println!(
        "frame3d 全栈双跑稳定 {}×{} sha256={}",
        W,
        H,
        hex(&common::sha256(&a))
    );
    drop(tex);
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

// ── 动画面经组合层 ──

/// 合成骨架模型：1 骨（根）KGTR 位移 X 0→150 @0..2000ms，循环序列
/// [0,2000)。
fn synthetic_anim_model() -> MdlxModel {
    let mut m = MdlxModel::default();
    m.sequences.push(Sequence {
        name: "Stand".into(),
        interval: (0, 2000),
        move_speed: 0.0,
        non_looping: 0,
        rarity: 0.0,
        sync_point: 0,
        extent: 0.0,
        bounds_min: [0.0; 3],
        bounds_max: [0.0; 3],
    });
    m.bones.push(BoneNode {
        node: GenObject {
            name: "Bone_root".into(),
            object_id: 0,
            parent_id: 0xffff_ffff,
            flags: 0,
            translation: Some(KeyTrackF32 {
                // E-0276 事实①勘正后口径：1=线性（0/默认=帧A值保持——
                // 位移中段姿态可见走线性支）。
                line_type: 1,
                global_seq_id: 0xffff_ffff,
                frames: vec![
                    KeyFrameF32 {
                        time: 0,
                        values: vec![0.0, 0.0, 0.0],
                        tangents: vec![],
                    },
                    KeyFrameF32 {
                        time: 2000,
                        values: vec![150.0, 0.0, 0.0],
                        tangents: vec![],
                    },
                ],
            }),
            rotation: None,
            scale: None,
        },
        tail: [0xffff_ffff; 2],
    });
    m
}

/// t=0 与 t=1000 帧字节互异（骨架 X 位移过组合层可见）；同 t 双跑全等；
/// `anim_applied=Some(t)`。
#[test]
fn animation_flows_through_composition() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let (tex, view) = make_target(&device, W, H, wgpu::TextureFormat::Rgba8Unorm);
    let terrain = TerrainGpu::new(
        &device,
        &queue,
        &terrain_mesh_1x1(),
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .expect("地形提交");
    let sk = war3::render::anima::Skeleton::build(&synthetic_anim_model());
    assert_eq!(sk.node_count(), 1);
    // 组链解析产物（E-0260 ② 0x30 调色板蒙皮输入面+E-0276 事实④全员表）：
    // 4 顶点全挂组 0，组 0=单员 node0（带 0）——与旧 `vec![0u16; 4]` 骨表
    // 同语义。
    let vertex_nodes = war3::render::anima::VertexNodeMap {
        node_of_vertex: vec![0; 4],
        multi_group_vertices: 0,
        group_of_vertex: vec![0; 4],
        geoset_of_vertex: vec![0; 4],
        palette_members: vec![vec![vec![0]]],
    };
    let mut model = Model3dRenderer::with_skeleton(
        &device,
        &queue,
        wgpu::TextureFormat::Rgba8Unorm,
        &full_cover_model_mesh(),
        &cover_camera(),
        &model_textures(),
        Some(sk),
        vertex_nodes,
    );
    assert!(model.has_skeleton());
    let empty = empty_hud();
    let hud_tex: Vec<wgpu::Texture> = vec![];
    let mut f3d = Frame3d::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let mut run = |model: &mut Model3dRenderer, t: f32| {
        read_frame(
            &mut f3d,
            &device,
            &queue,
            &view,
            RenderFrame {
                terrain: TerrainLayer::Diagnostic(&terrain),
                model: ModelSlot::Attached(model),
                model_anim_ms: Some(t),
                hud: &empty,
                hud_textures: &hud_tex,
                camera: None,
                world_models: None,
                splats: None,
            },
        )
        .expect("动画帧")
    };
    let (a0, out0) = run(&mut model, 0.0);
    assert_eq!(out0.anim_applied, Some(0.0));
    let (a1000, out1000) = run(&mut model, 1000.0);
    assert_eq!(out1000.anim_applied, Some(1000.0));
    assert_ne!(a0, a1000, "t=0 与 t=1000 姿态不同（骨架位移过组合层可见）");
    // 同 t 双跑全等（动画确定性）。
    let (a0b, _) = run(&mut model, 0.0);
    assert_eq!(a0, a0b, "同 t 双跑逐位全等");
    drop(tex);
}

// ── 失败面（全部 CPU 前置检，失败帧零提交） ──

#[test]
fn failure_faces() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let (_, view) = make_target(&device, W, H, wgpu::TextureFormat::Rgba8Unorm);
    let mut f3d = Frame3d::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let empty = empty_hud();
    let hud_tex: Vec<wgpu::Texture> = vec![];
    // ① 缺模型：帧契约要求而在场渲染器缺席。
    let err = f3d
        .render_frame(
            &device,
            &queue,
            &view,
            RenderFrame {
                terrain: TerrainLayer::None,
                model: ModelSlot::RequiredMissing,
                model_anim_ms: None,
                hud: &empty,
                hud_textures: &hud_tex,
                camera: None,
                world_models: None,
                splats: None,
            },
            CLEAR,
        )
        .err()
        .expect("RequiredMissing 须拒");
    assert_eq!(err, Frame3dError::ModelMissing);
    // ② 空模型：挂接但零部件/零索引。
    let mut empty_model = Model3dRenderer::new(
        &device,
        &queue,
        wgpu::TextureFormat::Rgba8Unorm,
        &ModelMesh {
            vertices: vec![],
            indices: vec![],
            parts: vec![],
            texture_paths: vec![],
            ..Default::default()
        },
        &cover_camera(),
        &[],
    );
    let err = f3d
        .render_frame(
            &device,
            &queue,
            &view,
            RenderFrame {
                terrain: TerrainLayer::None,
                model: ModelSlot::Attached(&mut empty_model),
                model_anim_ms: None,
                hud: &empty,
                hud_textures: &hud_tex,
                camera: None,
                world_models: None,
                splats: None,
            },
            CLEAR,
        )
        .err()
        .expect("空模型须拒");
    assert_eq!(
        err,
        Frame3dError::ModelEmpty {
            vertices: 0,
            indices: 0
        }
    );
    // ③ 模型缺纹理：部件槽越界载荷表（不静默白贴图回退）。
    let mut missing_tex_mesh = full_cover_model_mesh();
    missing_tex_mesh.parts[0].texture_slot = Some(3);
    let mut missing_tex_model = Model3dRenderer::new(
        &device,
        &queue,
        wgpu::TextureFormat::Rgba8Unorm,
        &missing_tex_mesh,
        &cover_camera(),
        &model_textures(), // len=1 < slot 3
    );
    let err = f3d
        .render_frame(
            &device,
            &queue,
            &view,
            RenderFrame {
                terrain: TerrainLayer::None,
                model: ModelSlot::Attached(&mut missing_tex_model),
                model_anim_ms: None,
                hud: &empty,
                hud_textures: &hud_tex,
                camera: None,
                world_models: None,
                splats: None,
            },
            CLEAR,
        )
        .err()
        .expect("缺纹理须拒");
    assert_eq!(err, Frame3dError::ModelTextureMissing { part: 0, slot: 3 });
    // ④ HUD 缺纹理：quad 纹理下标越界（前置复检=gpu_ui 绑定面同款）。
    let bad_hud = DrawList {
        quads: vec![DrawQuad {
            dst: [0.0, 0.0, 4.0, 4.0],
            uv: [0.0, 0.0, 1.0, 1.0],
            uv_corners: None,
            texture: 5,
            color: [1.0; 4],
            frame_alpha: 1.0,
            z: None,
        }],
        textures: vec!["only".into()],
        texture_flags: vec![0],
        texture_modes: Vec::new(),
    };
    let one_tex = vec![solid_texture(
        &device,
        &queue,
        [9, 9, 9, 255],
        "frame3d-one",
    )];
    let err = f3d
        .render_frame(
            &device,
            &queue,
            &view,
            RenderFrame::hud_only(&bad_hud, &one_tex),
            CLEAR,
        )
        .err()
        .expect("HUD 缺纹理须拒");
    assert_eq!(err, Frame3dError::HudTextureMissing { index: 5 });
    // ⑤ 地形层格式失配：Bgra8 管线挂 Rgba8 帧。
    let terrain_bgra = TerrainGpu::new(
        &device,
        &queue,
        &terrain_mesh_1x1(),
        wgpu::TextureFormat::Bgra8Unorm,
    )
    .expect("Bgra8 地形管线可建");
    let err = f3d
        .render_frame(
            &device,
            &queue,
            &view,
            RenderFrame {
                terrain: TerrainLayer::Diagnostic(&terrain_bgra),
                model: ModelSlot::Absent,
                model_anim_ms: None,
                hud: &empty,
                hud_textures: &hud_tex,
                camera: None,
                world_models: None,
                splats: None,
            },
            CLEAR,
        )
        .err()
        .expect("地形格式失配须拒");
    assert_eq!(
        err,
        Frame3dError::LayerFormatMismatch {
            layer: FrameLayer::Terrain,
            pipeline: wgpu::TextureFormat::Bgra8Unorm,
            frame: wgpu::TextureFormat::Rgba8Unorm,
        }
    );
    // ⑥ 模型层格式失配：Bgra8 渲染器挂 Rgba8 帧。
    let mut model_bgra = Model3dRenderer::new(
        &device,
        &queue,
        wgpu::TextureFormat::Bgra8Unorm,
        &full_cover_model_mesh(),
        &cover_camera(),
        &model_textures(),
    );
    let err = f3d
        .render_frame(
            &device,
            &queue,
            &view,
            RenderFrame {
                terrain: TerrainLayer::None,
                model: ModelSlot::Attached(&mut model_bgra),
                model_anim_ms: None,
                hud: &empty,
                hud_textures: &hud_tex,
                camera: None,
                world_models: None,
                splats: None,
            },
            CLEAR,
        )
        .err()
        .expect("模型格式失配须拒");
    assert_eq!(
        err,
        Frame3dError::LayerFormatMismatch {
            layer: FrameLayer::Model,
            pipeline: wgpu::TextureFormat::Bgra8Unorm,
            frame: wgpu::TextureFormat::Rgba8Unorm,
        }
    );
    // ⑦ 帧目标格式失配：Bgra8 目标视图挂 Rgba8 组合器。
    let (_, bgra_view) = make_target(&device, W, H, wgpu::TextureFormat::Bgra8Unorm);
    let err = f3d
        .render_frame(
            &device,
            &queue,
            &bgra_view,
            RenderFrame::hud_only(&empty, &hud_tex),
            CLEAR,
        )
        .err()
        .expect("目标格式失配须拒");
    assert_eq!(
        err,
        Frame3dError::TargetFormatMismatch {
            target: wgpu::TextureFormat::Bgra8Unorm,
            frame: wgpu::TextureFormat::Rgba8Unorm,
        }
    );
    // ⑧ 空地形上游门：空 mesh 在 TerrainGpu::new 拒——组合层无从挂接
    // 空地形（结构化链演示）。
    let empty_mesh = TerrainMesh {
        layout: TileLayout::RowMajor,
        width: 2,
        height: 2,
        vertices: vec![],
        indices: vec![],
    };
    let err = TerrainGpu::new(
        &device,
        &queue,
        &empty_mesh,
        wgpu::TextureFormat::Rgba8Unorm,
    )
    .err()
    .expect("空 mesh 上游门须拒");
    assert_eq!(
        err,
        TerrainGpuError::EmptyTerrain {
            vertices: 0,
            indices: 0
        }
    );
}

// ── 合法空帧 ──

/// 三层全空+空 DrawList → Ok（清屏帧）；全帧=clear 字节
/// [51,102,153,255]（0.2/0.4/0.6×255 无半途值，unorm 回程安全）；
/// outcome 全 false。
#[test]
fn empty_frame_clear_only() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let (tex, view) = make_target(&device, W, H, wgpu::TextureFormat::Rgba8Unorm);
    let mut f3d = Frame3d::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    let empty = empty_hud();
    let hud_tex: Vec<wgpu::Texture> = vec![];
    let (frame, out) = read_frame(
        &mut f3d,
        &device,
        &queue,
        &view,
        RenderFrame::hud_only(&empty, &hud_tex),
    )
    .expect("空帧合法");
    assert_eq!(
        out,
        FrameOutcome {
            terrain_drawn: false,
            terrain_textured: false,
            model_drawn: false,
            hud_quads: 0,
            anim_applied: None,
            world_model_instances: 0,
            world_material_draws: [0; 2],
            world_particle_batches: 0,
            splat_stations: Vec::new(),
            splat_draws: Vec::new(),
            splat_skips: Vec::new(),
            splat_gpu_draws: 0,
        }
    );
    let expect = [51u8, 102, 153, 255];
    for px in frame.chunks_exact(4) {
        assert_eq!(px, &expect, "空帧=清屏色");
    }
    drop(tex);
}

/// E-0303：在真正的菜单材质构造器、shader 和 RenderPass 上验证。
#[test]
fn menu_material_blend_alpha_depth_and_culling() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let (_tex, view) = make_target(&device, W, H, format);
    let mut frame = Frame3d::new(&device, &queue, format);
    let mut draw = |layers: &[(u32, u32, f32, f32, bool, [u8; 4])]| {
        let mut mesh = ModelMesh::default();
        let mut textures = Vec::new();
        for (i, &(filter, shading, alpha, depth, back, rgba)) in layers.iter().enumerate() {
            let start = mesh.indices.len() as u32;
            let base = mesh.vertices.len() as u32;
            // 两三角覆盖视口；back 切换原始绕序，不交换屏幕采样面。
            mesh.vertices.extend([
                [-1.0, -1.0, depth, 0.0, 0.0],
                [1.0, -1.0, depth, 0.0, 0.0],
                [1.0, 1.0, depth, 0.0, 0.0],
                [-1.0, 1.0, depth, 0.0, 0.0],
            ]);
            mesh.indices.extend(
                if back {
                    [0, 2, 1, 0, 3, 2]
                } else {
                    [0, 1, 2, 0, 2, 3]
                }
                .map(|j| j + base),
            );
            mesh.parts.push(MeshPart {
                index_range: (start, start + 6),
                texture_slot: Some(i),
                texture_wrap: 3,
                filter_mode: filter,
                menu_material: MenuMaterial::from_layer(filter, shading, alpha),
            });
            textures.push(TexturePayload {
                width: 1,
                height: 1,
                rgba: rgba.to_vec(),
            });
        }
        let mut model = Model3dRenderer::with_menu_skeleton(
            &device,
            &queue,
            format,
            &mesh,
            &cover_camera(),
            &textures,
            None,
            Default::default(),
        );
        model.set_view_proj(
            &[
                1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
            ],
            1.0,
            2.0,
        );
        let (bytes, _) = read_frame(
            &mut frame,
            &device,
            &queue,
            &view,
            RenderFrame {
                terrain: TerrainLayer::None,
                model: ModelSlot::Attached(&mut model),
                model_anim_ms: None,
                hud: &empty_hud(),
                hud_textures: &[],
                camera: None,
                world_models: None,
                splats: None,
            },
        )
        .expect("menu material draw");
        let px = ((W + 2) * 4) as usize;
        <[u8; 3]>::try_from(&bytes[px..px + 3]).unwrap()
    };
    let clear = [51, 102, 153];
    let red = [200, 0, 0, 255];
    let green = [0, 200, 0, 255];
    let blue = [0, 0, 200, 255];
    let add = draw(&[(3, 0, 0.5, 0.25, false, red)]);
    assert!(
        add[0].abs_diff(151) <= 1,
        "SRC_ALPHA/ONE + layer alpha: {add:?}"
    );
    assert_eq!(&add[1..], &clear[1..]);
    assert_eq!(
        draw(&[(3, 0, 0.01, 0.25, false, red)]),
        clear,
        "test alpha after modulation"
    );
    assert_eq!(
        draw(&[(1, 0, 0.5, 0.25, false, red)]),
        clear,
        "mode 1 keeps ref 192"
    );
    // 设备态极性（E-0303 事实⑭勘误，2026-11-28 M2 追刀⑦；`evidence/summaries/e0303-devstate-polarity.txt`）：
    // 有效态＝基态（LEQUAL＋写深度）∧ ¬槽条目 +0x04 旗——旗标是关闭掩码。深度=z（恒等视投）。
    assert_eq!(
        draw(&[
            (3, 0, 0.5, 0.25, false, red),
            (0, 0, 1.0, 0.5, false, green)
        ]),
        [0, 200, 0],
        "additive does not write depth; farther opaque passes LEQUAL"
    );
    assert_eq!(
        draw(&[
            (0, 0, 1.0, 0.25, false, red),
            (0, 0, 1.0, 0.5, false, green)
        ]),
        [200, 0, 0],
        "opaque writes depth; farther opaque fails LEQUAL"
    );
    assert_eq!(
        draw(&[
            (0, 0, 1.0, 0.25, false, red),
            (0, 0x40, 1.0, 0.5, false, green)
        ]),
        [0, 200, 0],
        "shading 0x40 turns depth compare off"
    );
    assert_eq!(
        draw(&[
            (0, 0, 1.0, 0.25, false, red),
            (0, 0x40, 1.0, 0.5, false, green),
            (0, 0, 1.0, 0.75, false, blue)
        ]),
        [0, 200, 0],
        "0x40 only turns compare off: the part still writes depth, farther plain opaque fails"
    );
    // 深度写关闭位的 shading 来源＝位 7（0x80），非 bit31（E-0303 第 70 轮增补事实 F，2026-11-30 M4 勘正）。
    assert_eq!(
        draw(&[
            (0, 0x80, 1.0, 0.25, false, red),
            (0, 0, 1.0, 0.5, false, green)
        ]),
        [0, 200, 0],
        "shading bit7 (0x80) turns depth write off"
    );
    assert_eq!(
        draw(&[
            (0, 0x8000_0000, 1.0, 0.25, false, red),
            (0, 0, 1.0, 0.5, false, green)
        ]),
        [200, 0, 0],
        "shading bit31 does not turn depth write off: nearer opaque writes depth, farther fails LEQUAL"
    );
    assert_eq!(
        draw(&[
            (2, 0, 1.0, 0.25, false, red),
            (0, 0, 1.0, 0.5, false, green)
        ]),
        [0, 200, 0],
        "filter 2 turns depth write off"
    );
    // 背面剔除（E-0303 第 70 轮 CULL 承载契约）：非 TwoSided 件剔除背面，TwoSided 件（0x10）两面都画。
    assert_eq!(
        draw(&[(0, 0x10, 1.0, 0.25, true, red)]),
        [200, 0, 0],
        "TwoSided (0x10) turns culling off: back face draws"
    );
    assert_eq!(
        draw(&[(0, 0x10, 1.0, 0.25, false, red)]),
        [200, 0, 0],
        "front face draws"
    );
    assert_eq!(
        draw(&[(0, 0, 1.0, 0.25, true, red)]),
        clear,
        "non-TwoSided part culls its back face (engine GL default CCW front / BACK cull)"
    );
}

/// SPLAT-W2（E-0268 增补 A/B）：叠层带站发射清单入 `FrameOutcome::splat_stations`
/// （同帧绘制序观察面；无 GPU 栅格化管线＝带不入呈现——全帧字节不受带影响）。
#[test]
fn splat_band_station_order_in_outcome() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let (_tex, view) = make_target(&device, W, H, format);
    let mut f3d = Frame3d::new(&device, &queue, format);
    let empty = empty_hud();
    let hud_tex: Vec<wgpu::Texture> = vec![];

    // 三类槽各一（全过门 ACTIVE|SHOWN|VISIBLE|0x40）；类 3 门关（缺席面）＋单槽站关
    let mk = |class: u32| FallbackObject {
        class,
        flags: war3::render::terrain_cliff_fallback::SLOT_ACTIVE
            | war3::render::terrain_cliff_fallback::SLOT_SHOWN
            | war3::render::terrain_cliff_fallback::SLOT_VISIBLE
            | SLOT_GATE_40,
        texture: Some(war3::render::terrain_cliff_model::TextureKey::DefaultBucket),
        vertex_count: 9,
        index_count: 36,
        color_count: 9,
        ..FallbackObject::default()
    };
    let mut reg = FallbackRegistry::new();
    let i4 = reg.clone_append(&mk(CLASS_UBERSPLAT));
    let i2 = reg.clone_append(&mk(CLASS_MARKER_2));
    let i1 = reg.clone_append(&mk(CLASS_SELECTION_CIRCLE));
    let frame = RenderFrame {
        terrain: TerrainLayer::None,
        model: ModelSlot::Absent,
        world_models: None,
        model_anim_ms: None,
        hud: &empty,
        hud_textures: &hud_tex,
        camera: None,
        splats: Some(SplatFrame {
            registry: &reg,
            load_flag: false,
            ubersplat_gate: true,
            shadow_fallback_gate: true,
            class3_enabled: false,
            single_slot: Some(i4),
            single_slot_enabled: true,
            colors: SplatColorInputs::default(),
            gpu: None,
        }),
    };
    let (_, out) = f3d
        .encode_frame(&device, &queue, &view, frame, CLEAR)
        .expect("叠层带帧合法");
    // 站序＝e0268 增补 B：19(UberSplat)→3(sub1，无类0槽=空站)→8(类2)→[17 门关缺席]
    // →4(sub2，空站)→7(选圈)→21(单槽)
    assert_eq!(
        out.splat_stations,
        vec![
            (SplatStation::UberSplatClass4, vec![i4]),
            (SplatStation::ShadowFallbackSub1, vec![]),
            (SplatStation::MarkerClass2, vec![i2]),
            (SplatStation::ShadowFallbackSub2Water, vec![]),
            (SplatStation::SelectionClass1, vec![i1]),
            (SplatStation::SingleSlot, vec![i4]),
        ],
        "同帧站发射序（含空站；类 3 门关整站缺席）"
    );
    // 层缺席（None）＝空表（组合点缺省面）
    let (_, out_none) = f3d
        .encode_frame(
            &device,
            &queue,
            &view,
            RenderFrame::hud_only(&empty, &hud_tex),
            CLEAR,
        )
        .expect("无带帧合法");
    assert!(out_none.splat_stations.is_empty(), "splats=None ⇒ 空站清单");
}

/// SELPOOL-W：池建槽（选圈类 1）→`FrameOutcome::splat_stations` 站序下游验证。
/// 走查器六步/显式地形向＝`render_splat_w_e0300` 套件域（此处位2 以显式可视输入预设
/// ＝走查器已证输出形态）；池契约与未决边界＝`render/selection_circle/pool.rs` 模块头。
#[test]
fn selection_pool_slot_in_frame_outcome() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let (_tex, view) = make_target(&device, W, H, format);
    let mut f3d = Frame3d::new(&device, &queue, format);
    let empty = empty_hud();
    let hud_tex: Vec<wgpu::Texture> = vec![];

    // 池提交：生命周期 entry→class 1 槽（呈色零脏位/Dotted 面＝selection_circle 套件域）。
    let config = war3::render::selection_circle::SelectionCircleConfig {
        num_sizes: 1,
        textures: vec![(
            0,
            "ReplaceableTextures\\Selection\\SelectionCircleMed".to_string(),
        )],
        ..Default::default()
    };
    let profile = config.shape_profile();
    let mut circles = war3::render::selection_circle::SelectionCircles::new();
    let mut pool = war3::render::selection_circle::SelectionCirclePool::new();
    let mut reg = FallbackRegistry::new();
    let mut install = |file: &str, _t: u32| {
        Some(war3::render::terrain_cliff_model::TextureKey::Path(
            file.to_string(),
        ))
    };
    let entry = circles
        .show(
            1,
            &war3::render::selection_circle::ShowInput {
                gate_29c: true,
                gate_30e9a0_zero: true,
                friend_fallback_gate_18: false,
                local: true,
                color: war3::render::selection_circle::CircleColor::Neutral,
                size: [100.0, 100.0],
                pos: [10.0, 10.0, 0.0],
                profile,
            },
        )
        .expect("生命周期建圈");
    let colors = war3::render::selection_circle::RelationColors {
        friend: 0x0A11_2201,
        neutral: 0x0102_0304,
        enemy: 0x0506_0708,
    };
    let idx = pool
        .submit(&mut reg, &config, &entry, &colors, &mut install)
        .expect("建槽（档 0：num_sizes=1 全不超→末档 0）");
    assert_eq!(reg.slot(idx).unwrap().flags, CREATE_FLAGS);
    // 走查器位2＝本帧可视（walk::refresh 已证输出；此处显式预设走站序面）。
    reg.slot_mut(idx).unwrap().flags |= SLOT_VISIBLE;

    // 收尾备注（2026-12-07 架构窗代收尾）：原为捕获 `empty`/`hud_tex` 的闭包，
    // 返回类型需同时带 `reg` 与捕获值的生命周期，闭包无法表达 HRTB，故改局部
    // `fn` 并把两者显式传入。
    fn frame<'a>(
        reg: &'a FallbackRegistry,
        hud: &'a DrawList,
        hud_tex: &'a [wgpu::Texture],
    ) -> RenderFrame<'a> {
        RenderFrame {
            terrain: TerrainLayer::None,
            model: ModelSlot::Absent,
            world_models: None,
            model_anim_ms: None,
            hud,
            hud_textures: hud_tex,
            camera: None,
            splats: Some(SplatFrame {
                registry: reg,
                // load_flag＝回退门第二析取项显式输入（运行期值沿留；见 render_splat_w_e0300）。
                load_flag: true,
                ubersplat_gate: false,
                shadow_fallback_gate: true,
                class3_enabled: false,
                single_slot: None,
                single_slot_enabled: false,
                colors: SplatColorInputs::default(),
                gpu: None,
            }),
        }
    }
    let (_, out) = f3d
        .encode_frame(&device, &queue, &view, frame(&reg, &empty, &hud_tex), CLEAR)
        .expect("叠层带帧合法");
    // 站序＝e0268 增补 B 叠层段：19/17/21 门关缺席；3/8/4 空站；7（选圈类 1）＝池槽。
    assert_eq!(
        out.splat_stations,
        vec![
            (SplatStation::ShadowFallbackSub1, vec![]),
            (SplatStation::MarkerClass2, vec![]),
            (SplatStation::ShadowFallbackSub2Water, vec![]),
            (SplatStation::SelectionClass1, vec![idx]),
        ],
        "池建槽经 FrameOutcome 站序输出（下游验证面）"
    );

    // 显隐消费（E-0264 增补四 A）：取消→只清 bit1；走查器②随后清位2 → 站 7 空列。
    assert!(pool.set_shown(&mut reg, 1, false));
    assert_eq!(
        reg.slot(idx).unwrap().flags,
        (CREATE_FLAGS & !SLOT_SHOWN) | SLOT_VISIBLE
    );
    reg.slot_mut(idx).unwrap().flags &= !SLOT_VISIBLE; // 走查器②输出形态（walk::refresh 已证）
    let (_, out) = f3d
        .encode_frame(&device, &queue, &view, frame(&reg, &empty, &hud_tex), CLEAR)
        .expect("隐藏帧合法");
    assert_eq!(
        out.splat_stations
            .iter()
            .find(|(s, _)| *s == SplatStation::SelectionClass1)
            .map(|(_, slots)| slots.clone()),
        Some(vec![]),
        "隐藏槽不出站 7（位2 门 f&4）"
    );

    // 再显示（重检未命中支＝ColorNeutral＋bit1；位2 由走查器复算）→ 站 7 回列。
    assert!(pool.set_shown(&mut reg, 1, true));
    reg.slot_mut(idx).unwrap().flags |= SLOT_VISIBLE;
    let (_, out) = f3d
        .encode_frame(&device, &queue, &view, frame(&reg, &empty, &hud_tex), CLEAR)
        .expect("再显示帧合法");
    assert_eq!(
        out.splat_stations
            .iter()
            .find(|(s, _)| *s == SplatStation::SelectionClass1)
            .map(|(_, slots)| slots.clone()),
        Some(vec![idx]),
        "再显示回列站 7"
    );
}

/// SPLAT-W3（E-0300 增补（SPLAT-EV）F/G×增补十 A/B）：层 7／case 9／class 1 提交数据
/// 经**正常 `render_frame` 入口**出帧结果——断言层号、槽序、顶点与索引数、色带选择、
/// 纹理身份、设备态与空槽跳过；同帧字节与无叠层带逐位相同＝交付面为**提交数据**，
/// 采样面未闭故无 GPU 栅格化 pass（缺口与原版地址见 `render/splat_draw.rs` 模块头）。
#[test]
fn splat_class1_submission_through_render_frame() {
    use war3::render::splat_draw::{SplatColorBand, SplatSkipReason};
    use war3::render::terrain_cliff_fallback::{
        index_body, vertex_color, vertex_fill, walk, CLASS_SELECTION_CIRCLE, SLOT_ACTIVE,
    };
    use war3::render::terrain_cliff_model::TextureKey;

    let Some((device, queue)) = warp_device() else {
        return;
    };
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let (_tex, view) = make_target(&device, W, H, format);
    let mut f3d = Frame3d::new(&device, &queue, format);
    let empty = empty_hud();
    let hud_tex: Vec<wgpu::Texture> = vec![];

    // 真实结构：两枚 class 1 槽走建站全契约（A 节）＋一枚纹理未装槽（跳过面）。
    let mut reg = FallbackRegistry::new();
    let mut install =
        |file: &str, _t: u32| -> Option<TextureKey> { Some(TextureKey::Path(file.to_string())) };
    let idx0 = reg
        .create_slot(
            CLASS_SELECTION_CIRCLE,
            "ReplaceableTextures\\Selection\\SelectionCircleMed",
            [100.0, 100.0],
            [50.0, 50.0],
            [10.0, 10.0, 0.0],
            &mut install,
        )
        .expect("首槽建站");
    let idx1 = reg
        .create_slot(
            CLASS_SELECTION_CIRCLE,
            "ReplaceableTextures\\Selection\\SelectionCircleMedDotted",
            [100.0, 100.0],
            [50.0, 50.0],
            [266.0, 10.0, 0.0],
            &mut install,
        )
        .expect("次槽建站");
    assert_eq!((idx0, idx1), (0, 1));
    let mut bare = FallbackObject {
        class: CLASS_SELECTION_CIRCLE,
        // bit1 置：走查器②隐藏支会清位2（f&4 绘制门）——跳过面须走到「合法槽但纹理未装」。
        flags: SLOT_ACTIVE | SLOT_SHOWN | SLOT_GATE_40,
        pos: [10.0, 10.0, 0.0],
        origin_xy: [50.0, 50.0],
        size_xy: [100.0, 100.0],
        ..FallbackObject::default()
    };
    index_body::build(&mut bare);
    let bare_idx = reg.clone_append(&bare);

    // 帧前更新（走查器六步）：显式地形（16×16 零高网格）＋可见输入。
    let grid = {
        let (cols, rows) = (16u32, 16u32);
        let mut corners = Vec::new();
        for _ in 0..=(rows as usize) {
            for _ in 0..=(cols as usize) {
                corners.push(vertex_fill::TerrainCorner {
                    height: 0.0,
                    water_bits: 0,
                    special: 0,
                    normal: [0.0, 0.0, 1.0],
                });
            }
        }
        vertex_fill::TerrainGrid {
            cols,
            rows,
            x_min: -1024.0,
            y_min: -1024.0,
            corners,
        }
    };
    let inputs = walk::WalkInputs {
        view: walk::SplatView {
            x0: -2000.0,
            y0: -2000.0,
            x1: 2000.0,
            y1: 2000.0,
        },
        grid: &grid,
        water_level: None,
        color: vertex_color::ColorInputs {
            shadow_image_color: 0xff80_8080,
            fog_at: &|_| 0,
            water_lut_at: &|_| 0,
        },
        block_visible: &|_| true,
        frustum: &|_| true,
    };
    walk::refresh(&mut reg, &inputs);
    assert_eq!(
        reg.slot(idx0).unwrap().flags,
        (CREATE_FLAGS & !war3::render::terrain_cliff_fallback::SLOT_MARKED) | SLOT_VISIBLE,
        "走查器：填充清脏＋位2 本帧可视"
    );

    fn frame<'a>(
        reg: &'a FallbackRegistry,
        hud: &'a DrawList,
        hud_tex: &'a [wgpu::Texture],
    ) -> RenderFrame<'a> {
        RenderFrame {
            terrain: TerrainLayer::None,
            model: ModelSlot::Absent,
            world_models: None,
            model_anim_ms: None,
            hud,
            hud_textures: hud_tex,
            camera: None,
            splats: Some(SplatFrame {
                registry: reg,
                // load_flag＝回退门第二析取项显式输入（运行期值沿留）。
                load_flag: true,
                ubersplat_gate: false,
                shadow_fallback_gate: true,
                class3_enabled: false,
                single_slot: None,
                single_slot_enabled: false,
                colors: SplatColorInputs::default(),
                gpu: None,
            }),
        }
    }

    // 正常入口（提交面）：render_frame＝encode＋submit。
    let out = f3d
        .render_frame(&device, &queue, &view, frame(&reg, &empty, &hud_tex), CLEAR)
        .expect("叠层提交帧合法");
    assert_eq!(
        out.splat_draws
            .iter()
            .map(|d| (d.layer, d.slot))
            .collect::<Vec<_>>(),
        vec![(7, idx0), (7, idx1)],
        "层号 7（case9 选圈类 1）＋槽序＝引擎逐槽序"
    );
    for (k, d) in out.splat_draws.iter().enumerate() {
        assert_eq!(d.class, CLASS_SELECTION_CIRCLE);
        assert_eq!(d.vertex_count, 9, "subdiv 2×2 ⇒ 9 顶点");
        assert_eq!(d.index_count, 16, "V2b 索引数 16");
        assert_eq!(
            d.color_band,
            SplatColorBand::Constant(0xffff_ffff),
            "无 bit10 ⇒ 常量色＝建站 [+0x48] 初值 0xffffffff（零脏位未被上色站改写）"
        );
        assert_eq!(d.device.state, 0x9, "class 1 state=0x9");
        assert_eq!(d.device.fmt, 2);
        assert_eq!((d.device.blend_src, d.device.blend_dst), (0x302, 0x303));
        assert_eq!(d.device.alpha_ref, 4);
        assert_eq!(d.device.draw_mode, 4);
        assert!(!d.device.lighting && d.device.fog);
        assert!(d.device.depth_lequal && !d.device.depth_write);
        assert!(d.device.cull_face && d.device.draw_buffer_back);
        let want = if k == 0 {
            "ReplaceableTextures\\Selection\\SelectionCircleMed"
        } else {
            "ReplaceableTextures\\Selection\\SelectionCircleMedDotted"
        };
        assert_eq!(
            d.texture,
            TextureKey::Path(want.to_string()),
            "纹理身份＝建站分档键"
        );
    }
    // 空槽跳过：纹理未装槽不进提交。
    assert_eq!(out.splat_skips.len(), 1);
    assert_eq!(
        (out.splat_skips[0].layer, out.splat_skips[0].slot),
        (7, bare_idx)
    );
    assert_eq!(
        out.splat_skips[0].reason,
        SplatSkipReason::TextureMissing,
        "纹理未装＝跳过（不静默造空提交）"
    );

    // 交付面＝提交数据：同帧带/不带叠层带逐位相同（无 GPU 栅格化 pass）。
    let (with_band, _) = read_frame(
        &mut f3d,
        &device,
        &queue,
        &view,
        frame(&reg, &empty, &hud_tex),
    )
    .expect("带帧读回");
    let (without_band, _) = read_frame(
        &mut f3d,
        &device,
        &queue,
        &view,
        RenderFrame::hud_only(&empty, &hud_tex),
    )
    .expect("无带帧读回");
    assert_eq!(
        with_band, without_band,
        "叠层提交数据不入 GPU 呈现（采样/单元模式/色序/雾参数未闭）"
    );
}

/// SPLAT-W4（E-0300 增补十 A/B/E＋增补（SPLAT-EV）F/G/H×E-0268 增补 A/B）：
/// 全七站（19 UberSplat／3 影回退 sub1／8 类 2／17 类 3／4 影回退 sub2 水上／7 选圈类 1／
/// 21 单槽站）经**正常 `render_frame` 入口**统一出 `splat_stations`／`splat_draws`／`splat_skips`；
/// 校验站序、设备态差量、影常量色与水上逐顶点色、单槽直绘、门关裁切及零 GPU 呈现。
#[test]
fn splat_all_seven_stations_submission_through_render_frame() {
    use war3::render::frame_splat::{
        LAYER_MARKER_CLASS2, LAYER_MARKER_CLASS3, LAYER_SELECTION_CLASS1,
        LAYER_SHADOW_FALLBACK_SUB1, LAYER_SHADOW_FALLBACK_SUB2_WATER, LAYER_SINGLE_SLOT,
        LAYER_UBERSPLAT_CLASS4,
    };
    use war3::render::splat_draw::{SplatColorBand, SplatDrawSkip, SplatSkipReason};
    use war3::render::terrain_cliff_fallback::{
        index_body, vertex_color, vertex_fill, walk, CLASS_MARKER_3, CLASS_MARKER_5, CLASS_SHADOW,
        SLOT_ACTIVE, SLOT_SUB200, SLOT_WATER_ALPHA,
    };
    use war3::render::terrain_cliff_model::TextureKey;

    let Some((device, queue)) = warp_device() else {
        return;
    };
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let (_tex, view) = make_target(&device, W, H, format);
    let mut f3d = Frame3d::new(&device, &queue, format);
    let empty = empty_hud();
    let hud_tex: Vec<wgpu::Texture> = vec![];

    let mut reg = FallbackRegistry::new();
    let mut install =
        |file: &str, _t: u32| -> Option<TextureKey> { Some(TextureKey::Path(file.to_string())) };
    let mut add = |reg: &mut FallbackRegistry, class: u32, file: &str, color: u32, extra: u32| {
        let idx = reg
            .create_slot(
                class,
                file,
                [100.0, 100.0],
                [50.0, 50.0],
                [10.0, 10.0, 0.0],
                &mut install,
            )
            .expect("建站");
        let s = reg.slot_mut(idx).unwrap();
        s.color = color;
        s.flags |= extra;
        idx
    };
    let i4 = add(
        &mut reg,
        CLASS_UBERSPLAT,
        "Splats\\Uber.blp",
        0xffaa_bbcc,
        SLOT_GATE_40,
    );
    let i0 = add(
        &mut reg,
        CLASS_SHADOW,
        "ShadowGround.blp",
        0xff11_2233,
        SLOT_GATE_40,
    );
    let i2 = add(
        &mut reg,
        CLASS_MARKER_2,
        "Splats\\Mark2.blp",
        0xff22_3344,
        SLOT_GATE_40,
    );
    let i3 = add(
        &mut reg,
        CLASS_MARKER_3,
        "Splats\\Mark3.blp",
        0xff33_4455,
        SLOT_GATE_40,
    );
    let i0w = add(
        &mut reg,
        CLASS_SHADOW,
        "ShadowWater.blp",
        0xff00_00ff,
        SLOT_GATE_40 | SLOT_SUB200 | SLOT_WATER_ALPHA,
    );
    let i1 = add(
        &mut reg,
        CLASS_SELECTION_CIRCLE,
        "ReplaceableTextures\\Selection\\SelectionCircleMed",
        0xff44_5566,
        SLOT_GATE_40,
    );
    // 站 21 单槽目标：class 5，清 SLOT_SHOWN 不进 iter_gate，由 force_refresh 强刷。
    let i5 = add(
        &mut reg,
        CLASS_MARKER_5,
        "Splats\\Single5.blp",
        0xff55_6677,
        0,
    );
    reg.slot_mut(i5).unwrap().flags &= !SLOT_SHOWN;
    // 站 17 无纹理裸槽：验证非层 7 站同样记录结构化跳过。
    let mut bare3 = FallbackObject {
        class: CLASS_MARKER_3,
        flags: SLOT_ACTIVE | SLOT_SHOWN | SLOT_GATE_40,
        pos: [10.0, 10.0, 0.0],
        origin_xy: [50.0, 50.0],
        size_xy: [100.0, 100.0],
        ..FallbackObject::default()
    };
    index_body::build(&mut bare3);
    let bare3_idx = reg.clone_append(&bare3);

    let grid = {
        let (cols, rows) = (16u32, 16u32);
        let corners = vec![
            vertex_fill::TerrainCorner {
                height: 0.0,
                water_bits: 0,
                special: 0,
                normal: [0.0, 0.0, 1.0],
            };
            (rows as usize + 1) * (cols as usize + 1)
        ];
        vertex_fill::TerrainGrid {
            cols,
            rows,
            x_min: -1024.0,
            y_min: -1024.0,
            corners,
        }
    };
    let walk_inputs = walk::WalkInputs {
        view: walk::SplatView {
            x0: -2000.0,
            y0: -2000.0,
            x1: 2000.0,
            y1: 2000.0,
        },
        grid: &grid,
        water_level: None,
        color: vertex_color::ColorInputs {
            shadow_image_color: 0xff80_8080,
            fog_at: &|_| 0,
            water_lut_at: &|_| 0x8010_2030,
        },
        block_visible: &|_| true,
        frustum: &|_| true,
    };
    walk::refresh(&mut reg, &walk_inputs);
    assert!(walk::force_refresh(&mut reg, i5, &grid, None, None));

    fn make_frame<'a>(
        reg: &'a FallbackRegistry,
        hud: &'a DrawList,
        hud_tex: &'a [wgpu::Texture],
        shadow_fallback_gate: bool,
        single_slot: usize,
    ) -> RenderFrame<'a> {
        RenderFrame {
            terrain: TerrainLayer::None,
            model: ModelSlot::Absent,
            world_models: None,
            model_anim_ms: None,
            hud,
            hud_textures: hud_tex,
            camera: None,
            splats: Some(SplatFrame {
                registry: reg,
                load_flag: false,
                ubersplat_gate: true,
                shadow_fallback_gate,
                class3_enabled: true,
                single_slot: Some(single_slot),
                single_slot_enabled: true,
                colors: SplatColorInputs::new(0xff80_8080),
                gpu: None,
            }),
        }
    }

    // 1. 全七站门开：正常 render_frame 入口产出全部七站提交数据与站 17 跳过。
    let out = f3d
        .render_frame(
            &device,
            &queue,
            &view,
            make_frame(&reg, &empty, &hud_tex, true, i5),
            CLEAR,
        )
        .expect("全七站叠层帧合法");
    assert_eq!(
        out.splat_stations,
        vec![
            (SplatStation::UberSplatClass4, vec![i4]),
            (SplatStation::ShadowFallbackSub1, vec![i0]),
            (SplatStation::MarkerClass2, vec![i2]),
            (SplatStation::MarkerClass3, vec![i3, bare3_idx]),
            (SplatStation::ShadowFallbackSub2Water, vec![i0w]),
            (SplatStation::SelectionClass1, vec![i1]),
            (SplatStation::SingleSlot, vec![i5]),
        ],
        "七站发射序与槽清单同源"
    );
    assert_eq!(
        out.splat_draws
            .iter()
            .map(|d| (d.layer, d.slot, d.class, d.device.state))
            .collect::<Vec<_>>(),
        vec![
            (LAYER_UBERSPLAT_CLASS4, i4, CLASS_UBERSPLAT, 0x8),
            (LAYER_SHADOW_FALLBACK_SUB1, i0, CLASS_SHADOW, 0x9),
            (LAYER_MARKER_CLASS2, i2, CLASS_MARKER_2, 0xd),
            (LAYER_MARKER_CLASS3, i3, CLASS_MARKER_3, 0xd),
            (LAYER_SHADOW_FALLBACK_SUB2_WATER, i0w, CLASS_SHADOW, 0x9),
            (LAYER_SELECTION_CLASS1, i1, CLASS_SELECTION_CIRCLE, 0x9),
            (LAYER_SINGLE_SLOT, i5, CLASS_MARKER_5, 0xd),
        ],
        "全七站层号／槽序／类号／设备态 record 掩码"
    );
    assert_eq!(
        out.splat_draws
            .iter()
            .map(|d| d.color_band)
            .collect::<Vec<_>>(),
        vec![
            SplatColorBand::Constant(0xffaa_bbcc),
            // D.1 勘误定谳：影支 = slot.color(0xff11_2233) × shadow_image_color(0xff80_8080)
            // = 0xff08_1119（旧断言 0xff00_0080 源自虚假 chain_edx=0xff00_00ff）。
            SplatColorBand::Constant(0xff08_1119),
            SplatColorBand::Constant(0xff22_3344),
            SplatColorBand::Constant(0xff33_4455),
            SplatColorBand::PerVertex,
            SplatColorBand::Constant(0xff44_5566),
            SplatColorBand::Constant(0xff55_6677),
        ],
        "全七站色带（含影常量色 D.1 勘误后真值与水上逐顶点色）"
    );
    for d in &out.splat_draws {
        assert_eq!((d.vertex_count, d.index_count), (9, 16));
        assert_eq!(
            (d.device.fmt, d.device.blend, d.device.alpha_ref),
            (2, 2, 4)
        );
        assert!(!d.device.depth_write);
        assert_eq!(d.device.lighting, d.layer == LAYER_UBERSPLAT_CLASS4);
        assert_eq!(
            d.device.depth_lequal,
            !matches!(
                d.layer,
                LAYER_MARKER_CLASS2 | LAYER_MARKER_CLASS3 | LAYER_SINGLE_SLOT
            )
        );
    }
    assert_eq!(
        out.splat_skips,
        vec![SplatDrawSkip {
            layer: LAYER_MARKER_CLASS3,
            slot: bare3_idx,
            reason: SplatSkipReason::TextureMissing,
        }]
    );

    // 2. shadow_fallback_gate=false：站 3/4 从 splat_stations 与 splat_draws 同源剔除。
    let out_no_shadow = f3d
        .render_frame(
            &device,
            &queue,
            &view,
            make_frame(&reg, &empty, &hud_tex, false, i5),
            CLEAR,
        )
        .expect("关影门帧合法");
    assert_eq!(
        out_no_shadow
            .splat_draws
            .iter()
            .map(|d| d.layer)
            .collect::<Vec<_>>(),
        vec![
            LAYER_UBERSPLAT_CLASS4,
            LAYER_MARKER_CLASS2,
            LAYER_MARKER_CLASS3,
            LAYER_SELECTION_CLASS1,
            LAYER_SINGLE_SLOT,
        ]
    );

    // 3. 仍无 GPU 栅格化 pass：带全七站与无叠层带 read_frame 逐位相同。
    let (with_all, _) = read_frame(
        &mut f3d,
        &device,
        &queue,
        &view,
        make_frame(&reg, &empty, &hud_tex, true, i5),
    )
    .expect("全七站读回");
    let (without_band, _) = read_frame(
        &mut f3d,
        &device,
        &queue,
        &view,
        RenderFrame::hud_only(&empty, &hud_tex),
    )
    .expect("无带读回");
    assert_eq!(
        with_all, without_band,
        "全七站提交数据仍不入 GPU 呈现（采样/单元模式/色序/雾参数未闭）"
    );
}
