//! MDX `TEXS.flags` 逐部件寻址（`0x6f13c250`＋`FUN_6f0eb600`）回归验收：
//!
//! - 证据：`Game.dll` `0x6f13c250`（`TEXS+0x108 & 1 → flags|=4` WrapWidth/U Repeat，
//!   `& 2 → flags|=8` WrapHeight/V Repeat）＋ `FUN_6f0eb600`（E-0046/E-0112/E-0223/E-0300：
//!   bit2/bit3 置位取 `GL_REPEAT`，缺位取 `GL_CLAMP_TO_EDGE`）。
//! - 缺陷归因：`TopLeftPanel-Expansion.mdx` `GEOS[6]`（屏幕 `x=[2..119], y=[514.5..604]`，
//!   `u=[0,1], v=[0,1]`）引用 `TEXS[3] Textures\GlueScreen-Panel-GearRail.blp`（`flags=0x0`＝双轴 CLAMP）；
//!   旧渲染器一律硬编码 `AddressMode::Repeat`，导致 `v≈0` 顶边（`y=515`）双线性回绕采到底行不透明暗边，
//!   在左下角链条上方画出一条横贯 `x=2..119` 的水平黑线。

#![cfg(feature = "render")]

use std::path::Path;

use war3::assetflow::decode_blp_bytes;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::anima::{resolve_vertex_nodes, Skeleton};
use war3::render::model3d::{Model3dRenderer, ModelMesh, SceneCamera, TexturePayload};
use war3::render::{ndc_z_unit_range, ortho_e0233, pollster, rgba8_payload, wgpu};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const TOP_LEFT: &str = r"UI\Glues\SpriteLayers\Expansion\TopLeftPanel-Expansion.mdx";
const SEQ_MAIN_MENU_STAND: usize = 5;

fn open_corpus_archives() -> Option<Vec<Archive>> {
    let root = Path::new(INSTALL);
    if !root.join("war3.mpq").exists() {
        println!("skip-with-reason: missing testdata/WarcraftIIIFrozenThrone");
        return None;
    }
    let mut out = Vec::new();
    for name in ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"] {
        let p = root.join(name);
        if p.exists() {
            out.push(Archive::open(&p).expect(name));
        }
    }
    Some(out)
}

fn read_mpq_chain(arcs: &mut [Archive], crypt: &CryptTable, path: &str) -> Vec<u8> {
    for arc in arcs.iter_mut() {
        if let Ok(b) = arc.read_file(crypt, path.as_bytes()) {
            return b;
        }
    }
    panic!("asset missing in MPQ chain: {path}");
}

fn warp_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = war3::render::headless_instance();
    let Ok(adapter) = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::None,
        force_fallback_adapter: true,
        compatible_surface: None,
        apply_limit_buckets: false,
    })) else {
        println!("skip-with-reason: no WARP adapter");
        return None;
    };
    let (device, queue) =
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
            .expect("request_device");
    Some((device, queue))
}

fn render_rgba(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    r: &Model3dRenderer,
    w: u32,
    h: u32,
) -> Vec<u8> {
    let color = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("texs-wrap-color"),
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
    let depth = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("texs-wrap-depth"),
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
    let cv = color.create_view(&wgpu::TextureViewDescriptor::default());
    let dv = depth.create_view(&wgpu::TextureViewDescriptor::default());
    let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    {
        let _pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("texs-wrap-clear"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &cv,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.0,
                        g: 0.0,
                        b: 1.0,
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &dv,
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
    }
    r.render(&mut enc, &cv, &dv);
    let bpr = (w * 4).div_ceil(256) * 256;
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("texs-wrap-rb"),
        size: (bpr * h) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    enc.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &color,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buf,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bpr),
                rows_per_image: Some(h),
            },
        },
        wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(Some(enc.finish()));
    let slice = buf.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    let data = slice.get_mapped_range().expect("mapped range");
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        let s = (y * bpr) as usize;
        out.extend_from_slice(&data[s..s + (w * 4) as usize]);
    }
    drop(data);
    buf.unmap();
    out
}

/// 真实语料 `TopLeftPanel-Expansion.mdx` 在 `MainMenu Stand` 下的对照回归：
/// - `GEOS[6]`（`TEXS[3] GearRail.blp`, `flags=0`）顶边 `y=515, x=25..118`：
///   - 负对照（把 `GEOS[6].texture_wrap` 强置为旧行为 `3`=REPEAT）：产生水平黑线回绕像素；
///   - 真值（`TEXS.flags=0`→双轴 CLAMP）：该带零黑线回绕（全透明 `alpha==0`）。
#[test]
fn warp_top_left_panel_geos6_clamp_eliminates_black_line() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let Some(mut arcs) = open_corpus_archives() else {
        return;
    };
    let crypt = CryptTable::new();
    let raw = read_mpq_chain(&mut arcs, &crypt, TOP_LEFT);
    let model = war3::model::parse(&raw).expect("TopLeftPanel-Expansion.mdx");
    let mesh = ModelMesh::build_menu(&model);
    assert_eq!(
        mesh.parts[4].texture_wrap, 0,
        "GEOS[4] TEXS[1] Rail flags=0"
    );
    assert_eq!(
        mesh.parts[5].texture_wrap, 3,
        "GEOS[5] TEXS[2] Rail flags=3"
    );
    assert_eq!(
        mesh.parts[6].texture_wrap, 0,
        "GEOS[6] TEXS[3] GearRail flags=0"
    );

    let textures: Vec<TexturePayload> = mesh
        .texture_paths
        .iter()
        .map(|p| {
            let blp = read_mpq_chain(&mut arcs, &crypt, p);
            let surf = decode_blp_bytes(&blp, 0).expect(p);
            TexturePayload {
                width: surf.width,
                height: surf.height,
                rgba: rgba8_payload(&surf.pixels, 0).expect("rgba"),
            }
        })
        .collect();

    let cam = SceneCamera {
        eye: [0.0, 0.0, 499.0],
        at: [0.0, 0.0, 0.0],
        fov: 0.54,
        near: 1.0,
        far: 500.0,
    };
    let ortho = ndc_z_unit_range(&ortho_e0233(0.0, 0.8, 0.0, 0.6, 500.0, -500.0));

    let render_with = |m: &ModelMesh| -> Vec<u8> {
        let sk = Skeleton::build(&model);
        let vn = resolve_vertex_nodes(&model, &sk).expect("vn");
        let mut r = Model3dRenderer::with_menu_skeleton(
            &device,
            &queue,
            wgpu::TextureFormat::Rgba8Unorm,
            m,
            &cam,
            &textures,
            Some(sk),
            vn,
        );
        r.set_view_proj(&ortho, 1.0, 2.0);
        r.set_active_sequence(SEQ_MAIN_MENU_STAND);
        r.render_animated_in_sequence(1000, &[]);
        render_rgba(&device, &queue, &r, 800, 600)
    };

    // 真值（CLAMP）：y=514..=516, x=25..=118 全部应保持清屏蓝（无顶边黑线回绕）。
    let fixed = render_with(&mesh);
    let mut fixed_line_px = 0usize;
    for y in 514..=516u32 {
        for x in 25..=118u32 {
            let o = ((y * 800 + x) * 4) as usize;
            if &fixed[o..o + 4] != [0, 0, 255, 255] {
                fixed_line_px += 1;
            }
        }
    }

    // 负对照（强置 GEOS[6] 为旧行为 REPEAT=3）：复现顶边水平黑线回绕。
    let mut buggy_mesh = ModelMesh::build_menu(&model);
    buggy_mesh.parts[6].texture_wrap = 3;
    let buggy = render_with(&buggy_mesh);
    let mut buggy_line_px = 0usize;
    for y in 514..=516u32 {
        for x in 25..=118u32 {
            let o = ((y * 800 + x) * 4) as usize;
            if &buggy[o..o + 4] != [0, 0, 255, 255] {
                buggy_line_px += 1;
            }
        }
    }

    println!("TOPLEFT-GEOS6-LINE buggy_repeat_px={buggy_line_px} fixed_clamp_px={fixed_line_px}");
    assert!(
        buggy_line_px >= 80,
        "负对照 REPEAT 应复现顶边黑线（实测 {buggy_line_px} px）"
    );
    assert_eq!(
        fixed_line_px, 0,
        "CLAMP 修复后 y=514..516 x=25..118 顶边黑线应彻底消失（实测 {fixed_line_px} px）"
    );
}
