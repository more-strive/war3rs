//! E-0303 事实⑲＋第 56 轮落码契约 9（提交带归属）＋E-0274 事实④／E-0291 事实①（刷新序）验收
//! （菜单 M2 追刀⑥，2026-11-28；纯消费零新取证）。
//!
//! 证据契约＝`docs/evidence/e0303.md`「事实⑲ 提交分拣门」「落码契约（第 56 轮更新）」第 9 条；`docs/evidence/e0274.md`
//! 「事实④ 双队列提交/排序」；`docs/evidence/e0291.md`「事实①（FUN_6f139800=flush 薄编排）」：
//! - 带归属门 `FUN_6f1387e0`：首可见趟 `槽条目+0x18`（fmt）< 2 → 逐趟带；否则 → 距离带；
//! - 刷新 `FUN_6f139800`：逐趟带 walker（`FUN_6f1380a0`）先于距离带 walker（`FUN_6f138210`）⇒ fmt<2 的件全部画完才画 fmt≥2 的件。
//!
//! **不在本套件**（证据不闭合，任务记录登记）：逐趟带带内序（比较器主键＝槽条目 +0x10 纹理对象指针，运行期堆地址）、
//! 距离带带内序（键 `[渲染对象+0x120]`）——带内保持登记序。
//!
//! 语料锚：`MainMenu3D_exp` 的逐趟带件 13 个（第 49 轮运行期 MM 相位逐趟带计数 13＝`evidence/experiments/menu49-runtime-probe.md`）。
//! `testdata/` 缺席=skip-with-reason 早退；语料在场时开档／提取／解析失败硬红。

use std::path::Path;

use war3::model::{Material, MaterialLayer, MdlxModel, Sequence, Texture};
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::anima::VertexNodeMap;
use war3::render::drawpass::{draw_order_bands, submit_band, SubmitBand};
use war3::render::wgpu;
use war3::render::{Model3dRenderer, ModelMesh, SceneCamera, TexturePayload};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GSEQ_NONE: u32 = 0xffff_ffff;

fn load_exp() -> Option<MdlxModel> {
    let path = Path::new(INSTALL).join("War3x.mpq");
    if !path.exists() {
        eprintln!("skip-with-reason: corpus missing: {}", path.display());
        return None;
    }
    let crypt = CryptTable::new();
    let mut arch = Archive::open(&path).expect("War3x.mpq open");
    let data = arch
        .read_file(
            &crypt,
            b"UI\\Glues\\MainMenu\\MainMenu3D_exp\\MainMenu3D_exp.mdx",
        )
        .expect("MainMenu3D_exp.mdx extract");
    assert_eq!(
        data.len(),
        798_240,
        "MainMenu3D_exp.mdx 档内字节数（E-0233 事实①）"
    );
    Some(war3::model::parse(&data).expect("MainMenu3D_exp.mdx parse"))
}

// ─────────────────────────
// 合成模型小工具
// ─────────────────────────

fn tex(path: &str) -> Texture {
    Texture {
        replaceable: 0,
        path: path.into(),
        flags: 3,
    }
}

/// 层：`filter`＝层 filter_mode；alpha 1.0；无键轨。
fn layer(texture_id: u32, filter: u32) -> MaterialLayer {
    MaterialLayer {
        filter_mode: filter,
        shading_flags: 0,
        texture_id,
        uv_slot: GSEQ_NONE,
        alpha_u32: 0,
        alpha_f32: 1.0,
        flipbook: None,
        alpha_track: None,
    }
}

fn seq(interval: (u32, u32)) -> Sequence {
    Sequence {
        name: "Stand".into(),
        interval,
        move_speed: 0.0,
        non_looping: 0,
        rarity: 0.0,
        sync_point: 0,
        extent: 0.0,
        bounds_min: [0.0; 3],
        bounds_max: [0.0; 3],
    }
}

/// `materials` 每材质一几何集（全覆盖四边形，材质号＝下标）。
fn model_of(materials: Vec<Material>, sequences: Vec<Sequence>) -> MdlxModel {
    let mut m = MdlxModel::default();
    m.sequences = sequences;
    for (mi, mat) in materials.into_iter().enumerate() {
        let mut gs = war3::model::Geoset::default();
        gs.positions = vec![
            [-100.0, 0.0, -100.0],
            [100.0, 0.0, -100.0],
            [100.0, 0.0, 100.0],
            [-100.0, 0.0, 100.0],
        ];
        gs.indices = vec![0, 1, 2, 0, 2, 3];
        gs.primitive_types = vec![4];
        gs.primitive_counts = vec![6];
        gs.uv_sets
            .push(vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
        gs.tail.0[0] = mi as u32;
        m.geosets.push(gs);
        m.materials.push(mat);
    }
    m
}

fn mat(layers: Vec<MaterialLayer>) -> Material {
    Material {
        priority: 0,
        flags1: 0,
        layers,
    }
}

// ─────────────────────────
// 契约 1：带归属（纯函数）
// ─────────────────────────

/// 门 `FUN_6f1387e0`：`fmt < 2` 为真 ⇒ 逐趟带；2／3／4（距离带）。
#[test]
fn submit_band_fmt_gate() {
    assert_eq!(submit_band(0), SubmitBand::Pass);
    assert_eq!(submit_band(1), SubmitBand::Pass);
    assert_eq!(submit_band(2), SubmitBand::Distance);
    assert_eq!(submit_band(3), SubmitBand::Distance);
    assert_eq!(submit_band(4), SubmitBand::Distance);
}

/// 语料锚：`MainMenu3D_exp` 的逐趟带件 13 个（运行期计数 13）、距离带件＝加色 5 件（filter 3：gs6/7/8/12/13）。
#[test]
fn exp_band_membership() {
    let Some(m) = load_exp() else {
        return;
    };
    let mesh = ModelMesh::build_menu(&m);
    let mut pass = Vec::new();
    let mut distance = Vec::new();
    for (i, part) in mesh.parts.iter().enumerate() {
        assert_eq!(mesh.part_geoset[i], i as u32, "部件序＝几何集序");
        match submit_band(part.menu_material.blend_mode) {
            SubmitBand::Pass => pass.push(i),
            SubmitBand::Distance => distance.push(i),
        }
    }
    assert_eq!(
        pass,
        vec![0, 1, 2, 3, 4, 5, 9, 10, 11, 14, 15, 16, 17],
        "逐趟带件（fmt<2）"
    );
    assert_eq!(
        distance,
        vec![6, 7, 8, 12, 13],
        "距离带件（fmt≥2＝加色 5 件）"
    );
    for &i in &distance {
        let l = &m.materials[m.geosets[i].material_index() as usize].layers[0];
        assert_eq!(l.filter_mode, 3, "距离带件 filter_mode");
    }
    // 水面（gs2）与天穹（gs14）同在逐趟带 ⇒ 二者先后由带内序决定（本刀不落）。
    assert!(pass.contains(&2) && pass.contains(&14));
}

// ─────────────────────────
// 契约 2：刷新序下的绘制序（纯函数）
// ─────────────────────────

#[test]
fn draw_order_bands_contract() {
    // 档表＝语料形（压缩）：0 逐趟、3 距离；隐藏表混入两带各一件。
    let modes = [0u32, 3, 0, 0, 3, 0];
    let hidden = [false, false, true, false, false, true];
    assert_eq!(
        draw_order_bands(&modes, &hidden, false),
        vec![0, 1, 3, 4],
        "关闭＝登记序"
    );
    assert_eq!(
        draw_order_bands(&modes, &hidden, true),
        vec![0, 3, 1, 4],
        "开启＝逐趟带件（登记序）接距离带件（登记序）"
    );
    // 全同带：开关不改变结果。
    let same = [0u32, 0, 0];
    let none = [false; 3];
    assert_eq!(
        draw_order_bands(&same, &none, true),
        draw_order_bands(&same, &none, false)
    );
    // 档 1（alpha 测试）归逐趟带；档 2／4 归距离带。
    let mixed = [1u32, 2, 4];
    assert_eq!(draw_order_bands(&mixed, &none, true), vec![0, 1, 2]);
    assert_eq!(draw_order_bands(&[2u32, 1, 4], &none, true), vec![1, 0, 2]);
}

// ═════════════════════════
// WARP 接线
// ═════════════════════════

const SIZE: u32 = 32;
const CLEAR: wgpu::Color = wgpu::Color {
    r: 0.0,
    g: 0.0,
    b: 1.0,
    a: 1.0,
};
const OPAQUE: [u8; 3] = [64, 0, 0];
const ADDITIVE: [u8; 3] = [0, 200, 0];

fn warp_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = war3::render::headless_instance();
    match war3::render::pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::None,
        force_fallback_adapter: true,
        compatible_surface: None,
        apply_limit_buckets: false,
    })) {
        Ok(adapter) => {
            let (device, queue) = war3::render::pollster::block_on(
                adapter.request_device(&wgpu::DeviceDescriptor::default()),
            )
            .expect("request_device");
            Some((device, queue))
        }
        Err(e) => {
            eprintln!("SKIP_ENV: menu_queue_bands_e0303 WARP 测试空转绿——适配器不可得（{e:?}）");
            None
        }
    }
}

struct Target {
    view: wgpu::TextureView,
    depth: wgpu::TextureView,
}

fn target(device: &wgpu::Device) -> Target {
    let extent = wgpu::Extent3d {
        width: SIZE,
        height: SIZE,
        depth_or_array_layers: 1,
    };
    let color = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("bands-target"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let depth = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("bands-depth"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth24Plus,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    Target {
        view: color.create_view(&wgpu::TextureViewDescriptor::default()),
        depth: depth.create_view(&wgpu::TextureViewDescriptor::default()),
    }
}

/// 清屏→模型绘制→回读中心像素。
fn center_pixel(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Model3dRenderer,
    target: &Target,
) -> [u8; 4] {
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("bands-enc"),
    });
    {
        let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("bands-clear"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &target.view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(CLEAR),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
    }
    renderer.render(&mut encoder, &target.view, &target.depth);
    let padded = (SIZE * 4).next_multiple_of(256);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("bands-readback"),
        size: u64::from(padded * SIZE),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: target.view.texture(),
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
            width: SIZE,
            height: SIZE,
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
    let row = (SIZE / 2) as usize;
    let col = (SIZE / 2) as usize;
    let start = row * padded as usize + col * 4;
    let px = [
        data[start],
        data[start + 1],
        data[start + 2],
        data[start + 3],
    ];
    drop(data);
    readback.unmap();
    px
}

fn solid(rgb: [u8; 3]) -> TexturePayload {
    TexturePayload {
        width: 2,
        height: 2,
        rgba: vec![rgb[0], rgb[1], rgb[2], 255].repeat(4),
    }
}

/// 载荷按 `ModelMesh::texture_paths` 的槽序配（登记序＝部件首次用到的贴图序，不是 TEXS 下标序）。
fn renderer_of(device: &wgpu::Device, queue: &wgpu::Queue, m: &MdlxModel) -> Model3dRenderer {
    let mesh = ModelMesh::build_menu(m);
    let camera = SceneCamera {
        eye: [0.0, -120.0, 0.0],
        at: [0.0, 0.0, 0.0],
        fov: 0.9,
        near: 1.0,
        far: 35000.0,
    };
    assert!(
        mesh.texture_paths
            .iter()
            .all(|p| p == "opaque.blp" || p == "additive.blp"),
        "贴图路径 {:?}",
        mesh.texture_paths
    );
    let textures: Vec<TexturePayload> = mesh
        .texture_paths
        .iter()
        .map(|p| match p.as_str() {
            "opaque.blp" => solid(OPAQUE),
            "additive.blp" => solid(ADDITIVE),
            other => panic!("未预期贴图路径 {other}"),
        })
        .collect();
    Model3dRenderer::with_menu_skeleton(
        device,
        queue,
        wgpu::TextureFormat::Rgba8Unorm,
        &mesh,
        &camera,
        &textures,
        None,
        VertexNodeMap::default(),
    )
}

/// 契约 2 接线：几何集 0＝加色（filter 3）、几何集 1＝不透明（filter 0）。两件深度态恒过 ⇒ 结果只由先后决定。
/// 登记序（缺省）＝加色先画、被后画的不透明件整片盖掉 ⇒ 中心＝不透明色；
/// 带序开启＝不透明先画、加色后加 ⇒ 中心＝不透明色＋加色贡献。
#[test]
fn warp_queue_bands_draw_pass_band_before_distance_band() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let mut m = model_of(
        vec![mat(vec![layer(1, 3)]), mat(vec![layer(0, 0)])],
        vec![seq((0, 1000))],
    );
    m.textures = vec![tex("opaque.blp"), tex("additive.blp")];
    let mut r = renderer_of(&device, &queue, &m);
    assert!(
        !r.queue_bands(),
        "构造缺省＝登记序（角层／对局路径不走带序）"
    );
    assert_eq!(r.part_blend_modes(), &[3, 0]);
    let t = target(&device);
    let px = center_pixel(&device, &queue, &r, &t);
    assert_eq!(
        &px[..3],
        &OPAQUE[..],
        "缺省（登记序）：加色件被后画的不透明件盖掉，中心 {:?}",
        &px[..3]
    );
    r.set_queue_bands(true);
    assert!(r.queue_bands());
    let px = center_pixel(&device, &queue, &r, &t);
    assert_eq!(px[0], OPAQUE[0], "不透明通道不变");
    assert!(
        (ADDITIVE[1] - 2..=ADDITIVE[1]).contains(&px[1]),
        "带序开启：中心 {:?} 应含加色贡献 {}",
        &px[..3],
        ADDITIVE[1]
    );
    assert_eq!(px[2], 0);
    assert_eq!(px[3], 255);
}

/// 守卫：登记序已是「不透明先、加色后」时，带序开关不改变结果；两件同带时亦然。
#[test]
fn warp_queue_bands_guard_unchanged_cases() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    // 几何集 0＝不透明、几何集 1＝加色：登记序＝带序。
    let mut m = model_of(
        vec![mat(vec![layer(0, 0)]), mat(vec![layer(1, 3)])],
        vec![seq((0, 1000))],
    );
    m.textures = vec![tex("opaque.blp"), tex("additive.blp")];
    let mut r = renderer_of(&device, &queue, &m);
    let t = target(&device);
    let off = center_pixel(&device, &queue, &r, &t);
    r.set_queue_bands(true);
    let on = center_pixel(&device, &queue, &r, &t);
    assert_eq!(off, on, "登记序已是带序 ⇒ 逐通道相同（{:?}）", off);
    assert_eq!(off[0], OPAQUE[0]);
    assert!(
        (ADDITIVE[1] - 2..=ADDITIVE[1]).contains(&off[1]),
        "{:?}",
        off
    );

    // 两件同为不透明：同一带，开关不改变结果（后画的几何集 1 留存）。
    let mut m = model_of(
        vec![mat(vec![layer(0, 0)]), mat(vec![layer(0, 0)])],
        vec![seq((0, 1000))],
    );
    m.textures = vec![tex("opaque.blp"), tex("additive.blp")];
    let mut r = renderer_of(&device, &queue, &m);
    let t = target(&device);
    let off = center_pixel(&device, &queue, &r, &t);
    r.set_queue_bands(true);
    let on = center_pixel(&device, &queue, &r, &t);
    assert_eq!(off, on);
    assert_eq!(&off[..3], &OPAQUE[..]);
}
