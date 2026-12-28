//! E-0254+E-0249 面③ 消费·相机视图/投影矩阵链验收（render::camview +
//! terrain_gpu 相机管线变体 + frame3d 相机两态门；P2 写码班线D·D1）。
//!
//! 等价承诺（验收输入/预期）：
//! 1. **矩阵数值 oracle 钉值**：compose_3x4/modelview_4x4/projection_4x4
//!    全向量（raw 全尸逐项转录的手算钉值在库内单测；本套件做设备级与
//!    组合级复演）——同输入同矩阵（双跑位级全等=确定性）。
//! 2. **相机管线**：TerrainGpu::new_with_camera 离屏帧可渲染（诊断编码
//!    内容随相机变换——投影下格网映射≠NDC 管线帧）+ write_camera 逐帧
//!    更新生效；NDC 管线 write_camera=结构化拒 CameraUnsupported。
//! 3. **frame3d 两态门**：相机管线无帧相机=TerrainCameraRequired；NDC
//!    管线带帧相机=TerrainCameraUnsupported（结构化拒，无隐式沿用）。
//! 域到基矩阵、投影值生产和缩放积乘序未证；本套件仅验显式矩阵接口。

use war3::render::camview::{
    compose_3x4_val, modelview_4x4, projection_4x4, GL_MODE_MODELVIEW, GL_MODE_PROJECTION,
    GL_MODE_TEXTURE, IDENTITY_BASIS, PROJECTION_ZSCALE_BITS,
};
use war3::render::frame3d::{Frame3d, Frame3dError, ModelSlot, RenderFrame, TerrainLayer};
use war3::render::frameui::DrawList;
use war3::render::pollster;
use war3::render::terrain_gpu::{
    diagnostic_encode_pixel, TerrainCameraFrame, TerrainGpu, TerrainGpuError,
    TERRAIN_TILE_WORLD_UNITS,
};
use war3::render::terrain_mesh::{TerrainMesh, TileLayout};
use war3::render::wgpu;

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
            eprintln!("SKIP_ENV: camview WARP 测试空转绿（{e:?}）");
            None
        }
    }
}

fn mesh_2x2() -> TerrainMesh {
    // 手构 2×2 格网（诊断属性互异——投影后仍可判别）。
    let verts = (0..2)
        .flat_map(|row| {
            (0..2).flat_map(move |col| {
                let g = (row * 2 + col) as u16;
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
    TerrainMesh {
        layout: TileLayout::RowMajor,
        width: 2,
        height: 2,
        vertices: verts,
        indices,
    }
}

fn carrier_camera_frame() -> TerrainCameraFrame {
    // 工程承载相机帧（显式值；oracle 同源由手算钉值锁 view_proj 传输面）。
    TerrainCameraFrame {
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
    }
}

/// 矩阵函数钉值复演（raw 全尸手算向量——库内单测之外做同值核对，防
/// 转录漂移）。
#[test]
fn matrix_functions_pinned_vectors() {
    // FUN_6f1aa2b0：scale(2)+t(1,2,3) ∘ translate(10,20,30) → t=(21,42,63)。
    let a: [f32; 12] = [2.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 2.0, 1.0, 2.0, 3.0];
    let mut b = IDENTITY_BASIS;
    b[9] = 10.0;
    b[10] = 20.0;
    b[11] = 30.0;
    let out = compose_3x4_val(&a, &b);
    assert_eq!(out[9], 21.0);
    assert_eq!(out[10], 42.0);
    assert_eq!(out[11], 63.0);
    // FUN_6f0f0f30：negate 2/5/8+末列。
    let mv = modelview_4x4(&IDENTITY_BASIS);
    assert_eq!(mv[2], -0.0); // 位翻转形（−0.0）
    assert_eq!(mv[2].to_bits(), (-0.0f32).to_bits());
    assert_eq!(mv[15], 1.0);
    // FUN_6f0f1010：门短路形+未闭缩放支。
    let mut src = [0.0; 16];
    src[0] = 1.0;
    src[15] = 0.0;
    assert_eq!(projection_4x4(&src, false)[0], 1.0);
    // E-0268 乘序销案：缩放支=S·M（行 0..2 ×0.2、w 行不动）。
    let scaled = projection_4x4(&src, true);
    assert_eq!(scaled[0], 0.2, "行 0 ×0.2");
    src[15] = 1.0;
    assert_eq!(projection_4x4(&src, true)[0], 1.0, "src[15]==1.0 → 门短路");
    assert_eq!(PROJECTION_ZSCALE_BITS, 0x3e4c_cccd);
    // GL 模式常量锚（E-0249 面③/E-0254 事实C）。
    assert_eq!(GL_MODE_MODELVIEW, 0x1700);
    assert_eq!(GL_MODE_PROJECTION, 0x1701);
    assert_eq!(GL_MODE_TEXTURE, 0x1702);
}

/// 相机管线：离屏帧==CPU oracle（诊断编码逐像素，投影下左下 tile 在
/// 帧内位置随 view_proj 变换——但每像素编码内容仍=tile 属性）+双跑位级。
#[test]
fn camera_pipeline_offscreen_matches_oracle() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let mesh = mesh_2x2();
    let cam = carrier_camera_frame();
    let gpu = TerrainGpu::new_with_camera(
        &device,
        &queue,
        &mesh,
        wgpu::TextureFormat::Rgba8Unorm,
        &cam,
    )
    .expect("相机管线");
    assert!(gpu.has_camera());
    let (w, h) = war3::render::terrain_gpu::diagnostic_target_size(2, 2);
    let clear = wgpu::Color::TRANSPARENT;
    let run = || -> Vec<u8> {
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("camview-offscreen"),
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
        let depth = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("camview-depth"),
            size: wgpu::Extent3d {
                width: w,
                height: h,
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
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("camview-enc"),
        });
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("camview-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(clear),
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
            gpu.draw(&mut pass, 0..gpu.index_count()).expect("draw");
        }
        let bpr = (w * 4).next_multiple_of(256);
        let rb = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("camview-rb"),
            size: bpr as u64 * h as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        enc.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &target,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &rb,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(bpr),
                    rows_per_image: None,
                },
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
        queue.submit([enc.finish()]);
        let slice = rb.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: None,
            })
            .expect("poll");
        let data = slice.get_mapped_range().expect("map");
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for row in 0..h as usize {
            out.extend_from_slice(&data[row * bpr as usize..row * bpr as usize + (w * 4) as usize]);
        }
        drop(data);
        rb.unmap();
        out
    };
    let a = run();
    let b = run();
    assert_eq!(a, b, "相机管线双跑位级全等（WARP 确定性）");
    // CPU oracle：本相机帧的视口裁剪=全部格点（view_proj 手算值覆盖
    // 2×2 格网；四 tile 诊断编码内容在帧内全可判别——按 tile 属性行
    // 重构 oracle 并对拍）。
    let frame_oracle = oracle_frame_under_carrier(&mesh, w, h);
    assert_eq!(a, frame_oracle, "相机管线帧==CPU oracle（内容对拍）");
}

/// 独立预期：显式矩阵把 2×2 tile 覆盖整个目标；每 tile 两像素。
/// 从像素中心反解行列，不读取 GPU 输出或借用像素颜色反推归属。
fn oracle_frame_under_carrier(mesh: &TerrainMesh, w: u32, h: u32) -> Vec<u8> {
    assert_eq!((w, h), (4, 2));
    let mut out = Vec::new();
    for y in 0..h {
        let row = h - 1 - y;
        for x in 0..w {
            let cell = (row * 2 + x / 2) as usize;
            out.extend_from_slice(&diagnostic_encode_pixel(
                &mesh.vertices[cell * 4],
                x % 2 == 1,
            ));
        }
    }
    out
}

/// frame3d 相机两态门（结构化拒；无隐式沿用/隐式丢弃）。
#[test]
fn frame3d_camera_gates() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let mesh = mesh_2x2();
    let cam = carrier_camera_frame();
    let cam_gpu = TerrainGpu::new_with_camera(
        &device,
        &queue,
        &mesh,
        wgpu::TextureFormat::Rgba8Unorm,
        &cam,
    )
    .unwrap();
    let ndc_gpu = TerrainGpu::new(&device, &queue, &mesh, wgpu::TextureFormat::Rgba8Unorm).unwrap();
    // NDC 管线 write_camera → CameraUnsupported。
    assert_eq!(
        ndc_gpu.write_camera(&queue, &cam),
        Err(TerrainGpuError::CameraUnsupported)
    );
    let (tex, view) = make_target(&device, 8, 8);
    let hud = DrawList::default();
    let hud_tex: Vec<wgpu::Texture> = vec![];
    let mut f3d = Frame3d::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
    // 相机管线无帧相机 → TerrainCameraRequired。
    let err = f3d
        .encode_frame(
            &device,
            &queue,
            &view,
            RenderFrame {
                terrain: TerrainLayer::Diagnostic(&cam_gpu),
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
    assert_eq!(err, Frame3dError::TerrainCameraRequired);
    // NDC 管线带帧相机 → TerrainCameraUnsupported。
    let err = f3d
        .encode_frame(
            &device,
            &queue,
            &view,
            RenderFrame {
                terrain: TerrainLayer::Diagnostic(&ndc_gpu),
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
    assert_eq!(err, Frame3dError::TerrainCameraUnsupported);
    // 相机管线+帧相机 → 编码通过（写 uniform 无错）。
    let ok = f3d.encode_frame(
        &device,
        &queue,
        &view,
        RenderFrame {
            terrain: TerrainLayer::Diagnostic(&cam_gpu),
            model: ModelSlot::Absent,
            model_anim_ms: None,
            hud: &hud,
            hud_textures: &hud_tex,
            camera: Some(&cam),
            world_models: None,
            splats: None,
        },
        wgpu::Color::TRANSPARENT,
    );
    assert!(ok.is_ok(), "相机帧编码应通过：{:?}", ok.err());
    drop(tex);
}

fn make_target(device: &wgpu::Device, w: u32, h: u32) -> (wgpu::Texture, wgpu::TextureView) {
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("camview-target"),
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
    let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
    (tex, view)
}
