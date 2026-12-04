//! E-0303 第 70 轮「CULL 承载契约」＋增补事实 F 旗式验收（菜单 M4 写码窗，2026-11-30；纯消费，取证＝M3 零桥取证窗）。
//!
//! 证据契约：
//! - **CULL 承载契约**（`evidence/summaries/e0303-devstate-cull-ev.txt` v1.1，144/144；`e0303.md`「增补·设备态沿留闭证」）：
//!   有效剔除使能＝基态位 4（恒 1）∧ ¬组记录旗位 4；引擎不调 glFrontFace／glCullFace（缺省正面 CCW、剔除面 BACK）；
//!   正面判据——透视相机路 `dot((v1−v0)×(v2−v0), eye−v0) > 0`，正交路绕序法向 z 分量 `> 0`。
//! - **旗式**（增补事实 F，真实字节执行 297 例）：`旗 = (filter==2→8) | (filter∈3..=6→0xA) | (shading&0x10→0x10) |
//!   (0x20→2) | (0x40→4) | (0x80→8)`——深度写关闭位的 shading 来源＝位 7（0x80），不是 bit31。
//!
//! 产品 wgpu `FrontFace` 枚举由本套件的 WARP 验收向量数值钉死（契约第 4 条）：正面三角形开剔除后存活、背面三角形被剔除。
//! 语料锚：`MainMenu3D_exp`（`testdata/` 缺席＝skip-with-reason 早退；语料在场时开档／提取／解析失败硬红）。

use std::path::Path;

use war3::model::{Material, MaterialLayer, MdlxModel, Sequence, Texture};
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::anima::VertexNodeMap;
use war3::render::model3d::MenuMaterial;
use war3::render::wgpu;
use war3::render::{
    menu_effective_state, ortho_e0233, DepthCompare, Model3dRenderer, ModelMesh, PartDepthState,
    SceneCamera, TexturePayload,
};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GSEQ_NONE: u32 = 0xffff_ffff;

// ═════════════════════════
// 契约 A：有效态与旗式（纯函数）
// ═════════════════════════

/// 基态＝LEQUAL＋写深度＋剔除背面；旗位 4（TwoSided）关剔除；深度写位／比较位与剔除位独立。
#[test]
fn cull_bit_follows_two_sided_flag() {
    let on = PartDepthState {
        compare: DepthCompare::LessEqual,
        write: true,
        cull_back: true,
    };
    assert_eq!(menu_effective_state(0), on, "旗 0＝零覆盖＝基态");
    assert_eq!(menu_effective_state(0x1), on, "Unshaded 位不在深度/剔除域");
    assert_eq!(menu_effective_state(0x2), on, "Unfogged 位不在深度/剔除域");
    assert_eq!(
        menu_effective_state(0x8),
        PartDepthState { write: false, ..on },
        "filter 2／shading 位 7：关深度写，剔除不变"
    );
    assert_eq!(
        menu_effective_state(0x4),
        PartDepthState {
            compare: DepthCompare::Always,
            ..on
        },
        "shading 0x40：关深度比较，剔除不变"
    );
    assert_eq!(
        menu_effective_state(0xA),
        PartDepthState { write: false, ..on },
        "加色（filter 3..=6）：关深度写，比较仍 LEQUAL，剔除仍开"
    );
    assert_eq!(
        menu_effective_state(0x10),
        PartDepthState {
            cull_back: false,
            ..on
        },
        "TwoSided：关剔除"
    );
    assert_eq!(
        menu_effective_state(0x1A),
        PartDepthState {
            write: false,
            cull_back: false,
            ..on
        },
        "加色＋TwoSided：关深度写＋关剔除"
    );
    assert_eq!(
        menu_effective_state(0xC),
        PartDepthState {
            compare: DepthCompare::Always,
            write: false,
            ..on
        },
        "位独立组合"
    );
}

/// 旗式＝引擎 `FUN_6f13ca00` 循环尾段的真实字节执行读数（filter 9 值×shading 11 值）。
#[test]
fn layer_flags_match_engine_formula() {
    const SHADINGS: [u32; 11] = [
        0x0,
        0x1,
        0x10,
        0x20,
        0x40,
        0x80,
        0x37,
        0x8000_0000,
        0x8000_0037,
        0x8000_0010,
        0x93,
    ];
    let mut cases = 0usize;
    for filter in 0..=8u32 {
        for &shading in &SHADINGS {
            let want = (if filter == 2 { 0x8 } else { 0 })
                | (if (3..=6).contains(&filter) { 0xA } else { 0 })
                | (if shading & 0x10 != 0 { 0x10 } else { 0 })
                | (if shading & 0x20 != 0 { 0x2 } else { 0 })
                | (if shading & 0x40 != 0 { 0x4 } else { 0 })
                | (if shading & 0x80 != 0 { 0x8 } else { 0 });
            let got = MenuMaterial::from_layer(filter, shading, 1.0).render_flags;
            assert_eq!(got, want, "filter={filter} shading={shading:#x}");
            cases += 1;
        }
    }
    assert_eq!(cases, 99);
    // 勘正点：深度写关闭位看 shading 位 7，不看 bit31。
    assert_eq!(
        MenuMaterial::from_layer(0, 0x8000_0000, 1.0).render_flags,
        0,
        "bit31 不进旗"
    );
    assert_eq!(
        MenuMaterial::from_layer(0, 0x80, 1.0).render_flags,
        0x8,
        "shading 位 7 关深度写"
    );
    assert_eq!(
        MenuMaterial::from_layer(0, 0x8000_0080, 1.0).render_flags,
        0x8
    );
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

fn layer(texture_id: u32) -> MaterialLayer {
    MaterialLayer {
        filter_mode: 0,
        shading_flags: 0,
        texture_id,
        uv_slot: GSEQ_NONE,
        alpha_u32: 0,
        alpha_f32: 1.0,
        flipbook: None,
        alpha_track: None,
    }
}

fn seq() -> Sequence {
    Sequence {
        name: "Stand".into(),
        interval: (0, 1000),
        move_speed: 0.0,
        non_looping: 0,
        rarity: 0.0,
        sync_point: 0,
        extent: 0.0,
        bounds_min: [0.0; 3],
        bounds_max: [0.0; 3],
    }
}

/// 每部件一个三角形（索引序＝顶点序，同引擎 PVTX 直送）；不透明单面材质。
fn tri_model(tris: Vec<[[f32; 3]; 3]>, colors: usize) -> MdlxModel {
    let mut m = MdlxModel::default();
    m.sequences = vec![seq()];
    m.textures = (0..colors).map(|i| tex(&format!("t{i}.blp"))).collect();
    for (mi, tri) in tris.into_iter().enumerate() {
        let mut gs = war3::model::Geoset::default();
        gs.positions = tri.to_vec();
        gs.indices = vec![0, 1, 2];
        gs.primitive_types = vec![4];
        gs.primitive_counts = vec![3];
        gs.uv_sets.push(vec![[0.0, 0.0]; 3]);
        gs.tail.0[0] = mi as u32;
        m.geosets.push(gs);
        m.materials.push(Material {
            priority: 0,
            flags1: 0,
            layers: vec![layer(mi as u32 % colors as u32)],
        });
    }
    m
}

const RED: [u8; 3] = [200, 40, 40];
const GREEN: [u8; 3] = [40, 200, 40];

fn solid(rgb: [u8; 3]) -> TexturePayload {
    TexturePayload {
        width: 2,
        height: 2,
        rgba: vec![rgb[0], rgb[1], rgb[2], 255].repeat(4),
    }
}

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
            eprintln!("SKIP_ENV: menu_cull_e0303 WARP 测试空转绿——适配器不可得（{e:?}）");
            None
        }
    }
}

const CLEAR: wgpu::Color = wgpu::Color {
    r: 0.0,
    g: 0.0,
    b: 1.0,
    a: 1.0,
};

/// 清屏→模型绘制→回读整帧（packed RGBA）。
fn frame_of(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    size: u32,
    setup: impl FnOnce(&mut Model3dRenderer),
    m: &MdlxModel,
    camera: &SceneCamera,
    colors: &[[u8; 3]],
) -> Vec<u8> {
    let mesh = ModelMesh::build_menu(m);
    let textures: Vec<TexturePayload> = mesh
        .texture_paths
        .iter()
        .map(|p| {
            let i: usize = p
                .trim_start_matches('t')
                .trim_end_matches(".blp")
                .parse()
                .expect("贴图路径 t<N>.blp");
            solid(colors[i])
        })
        .collect();
    let mut r = Model3dRenderer::with_menu_skeleton(
        device,
        queue,
        wgpu::TextureFormat::Rgba8Unorm,
        &mesh,
        camera,
        &textures,
        None,
        VertexNodeMap::default(),
    );
    setup(&mut r);
    let extent = wgpu::Extent3d {
        width: size,
        height: size,
        depth_or_array_layers: 1,
    };
    let color = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("cull-target"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let depth = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("cull-depth"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth24Plus,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let view = color.create_view(&wgpu::TextureViewDescriptor::default());
    let dview = depth.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("cull-enc"),
    });
    {
        let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("cull-clear"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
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
    r.render(&mut encoder, &view, &dview);
    let padded = (size * 4).next_multiple_of(256);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("cull-readback"),
        size: u64::from(padded * size),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &color,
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
        extent,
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
    let stride = (size * 4) as usize;
    let mut out = Vec::with_capacity(stride * size as usize);
    for row in 0..size as usize {
        let s = row * padded as usize;
        out.extend_from_slice(&data[s..s + stride]);
    }
    out
}

fn px(frame: &[u8], size: u32, x: u32, y: u32) -> [u8; 4] {
    let s = (y * size + x) as usize * 4;
    [frame[s], frame[s + 1], frame[s + 2], frame[s + 3]]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn scale(a: [f64; 3], k: f64) -> [f64; 3] {
    [a[0] * k, a[1] * k, a[2] * k]
}

fn norm(a: [f64; 3]) -> [f64; 3] {
    scale(a, 1.0 / (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt())
}

fn f32s(a: [f64; 3]) -> [f32; 3] {
    [a[0] as f32, a[1] as f32, a[2] as f32]
}

// ═════════════════════════
// 契约 B：WARP 验收向量——透视相机路
// ═════════════════════════

/// 契约第 3 条透视路验收向量：菜单相机静态位（eye／at／up、fov 1.0465600490570068、aspect 800/600、近 331、远 70000）下，
/// 三角形 (c−e1−e2, c+e1−e2, c−e1+e2)（c＝eye+3000·f，e1＝300·s，e2＝300·u）右手叉积法向朝视点＝引擎正面
/// （NDC 有向面积 +0.284534），交换后两顶点＝背面。产品管线上：正面件开剔除后存活、背面件被剔除。
#[test]
fn warp_perspective_front_survives_back_culled() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let eye = [4204.580_078_125, 506.312_988_281_25, 414.756_988_525_390_6];
    let at = [
        -1802.130_004_882_812_5,
        349.022_003_173_828_1,
        940.455_993_652_343_8,
    ];
    let up = [0.0, 0.0, 1.0];
    let f = norm(sub(at, eye));
    let s = norm(cross(f, up));
    let u = cross(s, f);
    let c = add(eye, scale(f, 3000.0));
    let e1 = scale(s, 300.0);
    let e2 = scale(u, 300.0);
    let front = [
        f32s(sub(sub(c, e1), e2)),
        f32s(sub(add(c, e1), e2)),
        f32s(add(sub(c, e1), e2)),
    ];
    let back = [front[0], front[2], front[1]];
    let g = cross(
        sub(front[1].map(f64::from), front[0].map(f64::from)),
        sub(front[2].map(f64::from), front[0].map(f64::from)),
    );
    assert!(
        g.iter()
            .zip(sub(eye, front[0].map(f64::from)))
            .map(|(a, b)| a * b)
            .sum::<f64>()
            > 0.0,
        "合成三角形须满足引擎正面判据 dot(g, eye−v0)＞0"
    );
    let camera = SceneCamera {
        eye: f32s(eye),
        at: f32s(at),
        fov: 1.046_560_049_057_006_8,
        near: 331.0,
        far: 70000.0,
    };
    const SIZE: u32 = 32;
    // 样本像素＝三角形重心经产品菜单 MVP（bg_camera_mvp_e0295，列主序）投影后的像素格。三角形斜边过视轴
    // （点 c＝斜边中点），屏幕中心格压边不取。
    let centroid: [f64; 3] = scale(
        add(
            add(front[0].map(f64::from), front[1].map(f64::from)),
            front[2].map(f64::from),
        ),
        1.0 / 3.0,
    );
    let mvp = war3::render::model3d::bg_camera_mvp_e0295(&camera, 800.0 / 600.0);
    let v = [
        centroid[0] as f32,
        centroid[1] as f32,
        centroid[2] as f32,
        1.0,
    ];
    let clip: [f32; 4] = std::array::from_fn(|r| (0..4).map(|c| mvp[c * 4 + r] * v[c]).sum());
    assert!(clip[3] > 0.0, "重心在视点前 w＞0");
    let (xn, yn) = (clip[0] / clip[3], clip[1] / clip[3]);
    let (sx, sy) = (
        ((xn + 1.0) * 0.5 * SIZE as f32) as u32,
        ((1.0 - yn) * 0.5 * SIZE as f32) as u32,
    );
    assert_eq!((sx, sy), (14, 17), "重心像素格（NDC {xn:.4},{yn:.4}）");
    let only_front = frame_of(
        &device,
        &queue,
        SIZE,
        |_| {},
        &tri_model(vec![front], 1),
        &camera,
        &[RED],
    );
    assert_eq!(
        &px(&only_front, SIZE, sx, sy)[..3],
        &RED[..],
        "正面三角形开剔除后存活（像素 {sx},{sy}）"
    );
    let only_back = frame_of(
        &device,
        &queue,
        SIZE,
        |_| {},
        &tri_model(vec![back], 1),
        &camera,
        &[GREEN],
    );
    assert_eq!(
        &px(&only_back, SIZE, sx, sy)[..3],
        &[0, 0, 255],
        "背面三角形被剔除（像素 {sx},{sy}＝清屏色）"
    );
    // 等深度共面：背面件后画。剔除关（旧承载）时背面件经 LEQUAL 盖掉正面件；剔除开 ⇒ 正面件留存。
    let both = frame_of(
        &device,
        &queue,
        SIZE,
        |r| r.set_queue_bands(true),
        &tri_model(vec![front, back], 2),
        &camera,
        &[RED, GREEN],
    );
    assert_eq!(
        &px(&both, SIZE, sx, sy)[..3],
        &RED[..],
        "两件同画：背面件被剔除，正面件留存"
    );
}

// ═════════════════════════
// 契约 B：WARP 验收向量——正交路
// ═════════════════════════

/// 契约第 3 条正交路验收向量：恒等视图＋ortho(0,1,0,1,0,500)（角层带路径同参），
/// 三角形 (0.2,0.2,498)／(0.4,0.2,498)／(0.2,0.4,498) 绕序法向 +z＝引擎正面（NDC 有向面积 +0.16），交换后为背面。
#[test]
fn warp_ortho_front_survives_back_culled() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let a = [0.2, 0.2, 498.0];
    let b = [0.4, 0.2, 498.0];
    let c = [0.2, 0.4, 498.0];
    let g = cross(
        sub(b.map(f64::from), a.map(f64::from)),
        sub(c.map(f64::from), a.map(f64::from)),
    );
    assert!(g[2] > 0.0, "合成三角形绕序法向须 +z");
    let placeholder = SceneCamera {
        eye: [0.0, 0.0, 499.0],
        at: [0.0, 0.0, 0.0],
        fov: 0.54,
        near: 1.0,
        far: 500.0,
    };
    const SIZE: u32 = 64;
    // 样本点＝模型点 (0.26,0.26)（三角形内：x+y≤0.6）所在像素格：正交把 x/y∈[0,1] 映到 NDC [−1,1]（y 向上），
    // 帧缓冲列＝x·SIZE、行＝(1−y)·SIZE。
    let (sx, sy) = (
        (0.26 * f64::from(SIZE)) as u32,
        (0.74 * f64::from(SIZE)) as u32,
    );
    assert_eq!((sx, sy), (16, 47));
    let ortho = ortho_e0233(0.0, 1.0, 0.0, 1.0, 0.0, 500.0);
    let front = frame_of(
        &device,
        &queue,
        SIZE,
        |r| r.set_view_proj(&ortho, 1.0, 2.0),
        &tri_model(vec![[a, b, c]], 1),
        &placeholder,
        &[RED],
    );
    assert_eq!(
        &px(&front, SIZE, sx, sy)[..3],
        &RED[..],
        "正交路正面三角形存活（像素 {sx},{sy}）"
    );
    let back = frame_of(
        &device,
        &queue,
        SIZE,
        |r| r.set_view_proj(&ortho, 1.0, 2.0),
        &tri_model(vec![[a, c, b]], 1),
        &placeholder,
        &[GREEN],
    );
    assert_eq!(
        &px(&back, SIZE, sx, sy)[..3],
        &[0, 0, 255],
        "正交路背面三角形被剔除（像素 {sx},{sy}）"
    );
}

// ═════════════════════════
// 语料接线
// ═════════════════════════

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
    Some(war3::model::parse(&data).expect("MainMenu3D_exp.mdx parse"))
}

/// 语料接线：`MainMenu3D_exp` 菜单构造后逐部件剔除态——TwoSided 件 gs8／gs9／gs15 关，其余 15 件开（事实 C）。
#[test]
fn warp_corpus_cull_wiring() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let Some(m) = load_exp() else {
        return;
    };
    let mesh = ModelMesh::build_menu(&m);
    assert_eq!(mesh.parts.len(), 18);
    let colors: Vec<[u8; 3]> = vec![[200, 200, 200]; mesh.texture_paths.len()];
    let camera = SceneCamera {
        eye: [0.0, -120.0, 0.0],
        at: [0.0, 0.0, 0.0],
        fov: 0.9,
        near: 1.0,
        far: 35000.0,
    };
    let textures: Vec<TexturePayload> = colors.iter().map(|c| solid(*c)).collect();
    let r = Model3dRenderer::with_menu_skeleton(
        &device,
        &queue,
        wgpu::TextureFormat::Rgba8Unorm,
        &mesh,
        &camera,
        &textures,
        None,
        VertexNodeMap::default(),
    );
    let states = r.part_depth_states();
    for (i, st) in states.iter().enumerate() {
        let want_cull = !matches!(i, 8 | 9 | 15);
        assert_eq!(st.cull_back, want_cull, "gs{i}");
        assert_eq!(st.compare, DepthCompare::LessEqual, "gs{i} 比较");
        assert_eq!(st.write, !matches!(i, 6 | 7 | 8 | 12 | 13), "gs{i} 深度写");
    }
}
