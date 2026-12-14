//! E-0274 事实④ 逐趟带带内序＋E-0303 事实⑭极性勘误验收（菜单 M2 追刀⑦，2026-11-28；纯消费，取证＝查库＋零桥）。
//!
//! 证据契约：
//! - **设备态极性**（`evidence/summaries/e0303-devstate-polarity.txt`，82/82）：CGxDeviceOpenGl 逐 draw 渲染态＝
//!   基态 `[ctx+0x388]`（构造 0x7f：深度比较/深度写/剔除全开，位 2/3/4 无改写站）∧ ¬材质记录首 dword（槽条目 +0x04
//!   旗标）。旗标是**关闭掩码**：旗 0＝零覆盖＝LEQUAL＋写深度；旗 0x8 关深度写；旗 0x4 关深度比较；旗 0x10 关剔除。
//! - **逐趟带带内序**（`evidence/summaries/e0274-menu49-q1-texorder.txt`，62/62）：比较器 `FUN_6f137d50` 非 bit1 组按
//!   纹理对象指针升序；第 49 轮跑 3 运行期对合＝纹理对象地址≡基址＋TEXS 下标×0x40 ⇒ 文件域代理＝TEXS 下标升序。
//!
//! 剔除位（2026-11-30 M4 消费，E-0303 第 70 轮「CULL 承载契约」）：基态开背面剔除（引擎不调 glFrontFace／
//! glCullFace，缺省 CCW／BACK），TwoSided 件（旗 0x10）关；验收向量与产品 `FrontFace` 枚举钉值见 `menu_cull_e0303.rs`。
//! 语料锚：`MainMenu3D_exp`（`testdata/` 缺席=skip-with-reason 早退；语料在场时开档／提取／解析失败硬红）。

use std::path::Path;

use war3::model::{Material, MaterialLayer, MdlxModel, Sequence, Texture};
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::anima::VertexNodeMap;
use war3::render::drawpass::{
    draw_order_bands, draw_order_bands_sorted, q1_compare, q1_proxy_record, submit_band, SubmitBand,
};
use war3::render::wgpu;
use war3::render::{
    menu_effective_state, DepthCompare, Model3dRenderer, ModelMesh, PartDepthState, SceneCamera,
    TexturePayload,
};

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

fn mat(layers: Vec<MaterialLayer>) -> Material {
    Material {
        priority: 0,
        flags1: 0,
        layers,
    }
}

/// `specs` 每项＝(材质, 平面 y)：全覆盖四边形（xz∈[−100,100]²，垂直于相机视轴），材质号＝下标。
fn model_at(specs: Vec<(Material, f32)>, textures: Vec<Texture>) -> MdlxModel {
    let mut m = MdlxModel::default();
    m.sequences = vec![seq()];
    m.textures = textures;
    for (mi, (material, y)) in specs.into_iter().enumerate() {
        let mut gs = war3::model::Geoset::default();
        gs.positions = vec![
            [-100.0, y, -100.0],
            [100.0, y, -100.0],
            [100.0, y, 100.0],
            [-100.0, y, 100.0],
        ];
        gs.indices = vec![0, 1, 2, 0, 2, 3];
        gs.primitive_types = vec![4];
        gs.primitive_counts = vec![6];
        gs.uv_sets
            .push(vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
        gs.tail.0[0] = mi as u32;
        m.geosets.push(gs);
        m.materials.push(material);
    }
    m
}

// ═════════════════════════
// 契约 A：设备态极性
// ═════════════════════════

/// 旗标＝关闭掩码：旗 0（及只含光照/雾位的旗）走基态；0x8 关深度写；0x4 关深度比较；加色 0xA 关深度写、比较仍开；
/// 0x10 关剔除（基态剔除开——E-0303 第 70 轮 CULL 承载契约）。
#[test]
fn depth_state_polarity_table() {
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
        "filter 2／shading 位 7：关深度写"
    );
    assert_eq!(
        menu_effective_state(0x4),
        PartDepthState {
            compare: DepthCompare::Always,
            ..on
        },
        "shading 0x40：关深度比较"
    );
    assert_eq!(
        menu_effective_state(0xA),
        PartDepthState { write: false, ..on },
        "加色（filter 3..6）：关深度写，比较仍 LEQUAL"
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
        menu_effective_state(0x10),
        PartDepthState {
            cull_back: false,
            ..on
        },
        "TwoSided：关剔除"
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

/// 语料锚：逐趟带 13 件比较＝LessEqual、写深度；距离带 5 件加色比较＝LessEqual、不写深度；
/// 全 18 件剔除背面，TwoSided 件 gs8／gs9／gs15 除外（E-0303 第 70 轮增补事实 C）。
#[test]
fn exp_depth_states_from_corpus() {
    let Some(m) = load_exp() else {
        return;
    };
    let mesh = ModelMesh::build_menu(&m);
    assert_eq!(mesh.parts.len(), 18);
    for (i, part) in mesh.parts.iter().enumerate() {
        let want = PartDepthState {
            compare: DepthCompare::LessEqual,
            write: !matches!(i, 6 | 7 | 8 | 12 | 13),
            cull_back: !matches!(i, 8 | 9 | 15),
        };
        assert_eq!(
            menu_effective_state(part.menu_material.render_flags),
            want,
            "gs{i}"
        );
    }
}

// ═════════════════════════
// 契约 B：逐趟带带内序（纯函数）
// ═════════════════════════

/// 键升序、同键登记序、逐趟带先于距离带、隐藏件不入序；键表缺项按 0。
#[test]
fn draw_order_bands_sorted_pure() {
    let modes = [0u32, 3, 0, 0, 3, 0];
    let hidden = [false, false, true, false, false, true];
    let keys = [5u32, 0, 1, 0, 9, 9];
    assert_eq!(
        draw_order_bands(&modes, &hidden, true),
        vec![0, 3, 1, 4],
        "登记序形（对照：逐趟带件 0/3 接距离带件 1/4）"
    );
    assert_eq!(
        draw_order_bands_sorted(&modes, &hidden, &keys),
        vec![3, 0, 1, 4],
        "逐趟带件按 TEXS 键升序（件 3 键 0 先于件 0 键 5）接距离带件"
    );
    // 同键保持登记序（含同材质复用件）。
    let ties = [7u32, 7, 7, 7];
    assert_eq!(
        draw_order_bands_sorted(&[0, 0, 0, 0], &[false; 4], &ties),
        vec![0, 1, 2, 3]
    );
    // 键表缺项按 0 ⇒ 缺键件排到最前。
    assert_eq!(
        draw_order_bands_sorted(&[0, 0], &[false, false], &[9]),
        vec![1, 0]
    );
    // 代理记录走比较器非 bit1 组：纹理键 → 登记序。
    assert_eq!(
        q1_compare(&q1_proxy_record(3, 5), &q1_proxy_record(0, 9)),
        std::cmp::Ordering::Less
    );
    assert_eq!(
        q1_compare(&q1_proxy_record(3, 5), &q1_proxy_record(1, 5)),
        std::cmp::Ordering::Greater
    );
}

/// 第 49 轮跑 3 运行期采样的 13 条逐趟带记录（child 下标, 槽条目 +0x10 纹理对象指针；
/// `evidence/summaries/e0274-menu49-q1-texorder.txt` §D）。
const RUN3: [(usize, u32); 13] = [
    (0, 0x24bf_0450),
    (1, 0x24bf_0250),
    (2, 0x24bf_0a50),
    (3, 0x24bf_0250),
    (4, 0x24bf_0110),
    (5, 0x24bf_0150),
    (9, 0x24bf_03d0),
    (10, 0x24bf_0410),
    (11, 0x24bf_0490),
    (14, 0x24bf_0510),
    (15, 0x24bf_03d0),
    (16, 0x24bf_0110),
    (17, 0x24bf_0150),
];

/// 采样按指针升序（同指针按 child）＝产品 TEXS 代理序；指针≡基址＋TEXS 下标×0x40（水面当时格点 37）。
#[test]
fn runtime_sample_order_matches_texs_proxy() {
    let Some(m) = load_exp() else {
        return;
    };
    let mesh = ModelMesh::build_menu(&m);
    let texs_of = |k: usize| -> u32 {
        let mat = m.geosets[k].material_index() as usize;
        m.materials[mat].layers[0].texture_id
    };
    // 水面（gs2）的层静态纹理号＝0（Iceberg_New）；运行期由 KMTF 翻页采样覆盖（18..47）。
    assert_eq!(texs_of(2), 0, "gs2 层静态纹理号");
    let base = 0x24bf_0110u32;
    let mut keys: Vec<u32> = (0..mesh.parts.len())
        .map(|i| mesh.layer_anim.static_texture_id(i))
        .collect();
    for &(k, ptr) in &RUN3 {
        assert_eq!(texs_of(k), keys[k], "gs{k} 静态 TEXS 与层动画表一致");
        if k == 2 {
            assert_eq!(
                ptr - base,
                37 * 0x40,
                "水面当时帧格点 37＝TEXS 37（ocean_h.20）"
            );
            keys[2] = 37;
        } else {
            assert_eq!(
                ptr,
                base + texs_of(k) * 0x40,
                "gs{k} 纹理对象格点＝TEXS 下标"
            );
        }
    }
    let mut sampled = RUN3.to_vec();
    sampled.sort_by_key(|&(k, ptr)| (ptr, k));
    let sampled_order: Vec<usize> = sampled.iter().map(|&(k, _)| k).collect();
    let order = draw_order_bands_sorted(&mesh_part_modes(&mesh), &[], &keys);
    assert_eq!(
        &order[..13],
        sampled_order.as_slice(),
        "采样指针序＝TEXS 代理序"
    );
    assert_eq!(
        &order[..13],
        &[4, 16, 5, 17, 1, 3, 9, 15, 10, 0, 11, 14, 2],
        "水面格点 37 下的逐趟带序"
    );
}

/// KMTF 30 键逐个作为水面有效纹理 ⇒ 水面恒为逐趟带末位、恒后于 gs14；其余件序不变。
#[test]
fn exp_band_order_flipbook_invariant() {
    let Some(m) = load_exp() else {
        return;
    };
    let mesh = ModelMesh::build_menu(&m);
    let mat2 = m.geosets[2].material_index() as usize;
    let flip: Vec<u32> = m.materials[mat2].layers[0]
        .flipbook
        .as_ref()
        .expect("gs2 层0 带 KMTF 轨")
        .keys
        .iter()
        .map(|k| k.value)
        .collect();
    assert_eq!(
        flip,
        (18..=47).collect::<Vec<u32>>(),
        "KMTF 30 键＝TEXS 18..47"
    );
    let modes = mesh_part_modes(&mesh);
    let mut keys: Vec<u32> = (0..mesh.parts.len())
        .map(|i| mesh.layer_anim.static_texture_id(i))
        .collect();
    keys[2] = flip[0];
    let reference = draw_order_bands_sorted(&modes, &[], &keys);
    assert_eq!(reference.len(), 18);
    assert_eq!(
        &reference[12..],
        &[2, 6, 7, 8, 12, 13],
        "逐趟带末位接距离带登记序"
    );
    for id in flip {
        let mut k = keys.clone();
        k[2] = id;
        let order = draw_order_bands_sorted(&modes, &[], &k);
        assert_eq!(order[12], 2, "水面（TEXS {id}）恒为逐趟带末位：{order:?}");
        let pos = |g: usize| order.iter().position(|&x| x == g).expect("in order");
        assert!(pos(2) > pos(14), "水面恒后于天穹：{order:?}");
        assert_eq!(order[..12], reference[..12], "其余逐趟带件序不变");
        assert_eq!(order[13..], reference[13..], "距离带件序不变");
    }
}

fn mesh_part_modes(mesh: &ModelMesh) -> Vec<u32> {
    mesh.parts
        .iter()
        .map(|p| p.menu_material.blend_mode)
        .collect()
}

/// 语料锚：水面取采样帧格点（TEXS 37）时全 18 件绘制序＝第 49 轮运行期指针序接距离带登记序。
#[test]
fn exp_band_order_corpus() {
    let Some(m) = load_exp() else {
        return;
    };
    let mesh = ModelMesh::build_menu(&m);
    assert_eq!(mesh.part_geoset.len(), 18);
    // 几何集 → 层0 TEXS 下标（档内重导；与 Python 摘要转写表 GEOS 逐一相等）。
    let texs: Vec<u32> = (0..18)
        .map(|k| {
            let mat = m.geosets[k].material_index() as usize;
            m.materials[mat].layers[0].texture_id
        })
        .collect();
    assert_eq!(
        texs,
        vec![13, 5, 0, 5, 0, 1, 2, 8, 10, 11, 12, 14, 15, 15, 16, 11, 0, 1]
    );
    let keys: Vec<u32> = (0..mesh.parts.len())
        .map(|i| mesh.layer_anim.static_texture_id(i))
        .collect();
    assert_eq!(keys, texs, "层动画表静态纹理号＝层0 TEXS 下标");
    let modes = mesh_part_modes(&mesh);
    let (pass, distance): (Vec<usize>, Vec<usize>) =
        (0..18).partition(|&i| submit_band(modes[i]) == SubmitBand::Pass);
    assert_eq!(pass, vec![0, 1, 2, 3, 4, 5, 9, 10, 11, 14, 15, 16, 17]);
    assert_eq!(distance, vec![6, 7, 8, 12, 13]);
    // 静态键（水面未被翻页覆盖）下水面与 gs4/gs16 同键 0、登记序在前——运行期不走此态（翻页采样覆盖）。
    assert_eq!(
        &draw_order_bands_sorted(&modes, &[], &keys)[..3],
        &[2, 4, 16],
        "静态键形（仅说明：非运行期序）"
    );
    let mut k = keys.clone();
    k[2] = 37;
    assert_eq!(
        draw_order_bands_sorted(&modes, &[], &k),
        vec![4, 16, 5, 17, 1, 3, 9, 15, 10, 0, 11, 14, 2, 6, 7, 8, 12, 13]
    );
    assert_eq!(
        draw_order_bands(&modes, &[], false),
        (0..18).collect::<Vec<usize>>(),
        "开关关闭＝登记序"
    );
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
const A: [u8; 3] = [200, 40, 40];
const B: [u8; 3] = [40, 200, 40];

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
            eprintln!("SKIP_ENV: menu_band_order_e0274 WARP 测试空转绿——适配器不可得（{e:?}）");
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
        label: Some("order-target"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let depth = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("order-depth"),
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
        label: Some("order-enc"),
    });
    {
        let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("order-clear"),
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
        label: Some("order-readback"),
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

/// 菜单构造器渲染器；`colors`＝贴图路径→纯色载荷（载荷按 `ModelMesh::texture_paths` 槽序配）。
fn renderer_of(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    m: &MdlxModel,
    colors: &[(&str, [u8; 3])],
) -> Model3dRenderer {
    let mesh = ModelMesh::build_menu(m);
    let camera = SceneCamera {
        eye: [0.0, -120.0, 0.0],
        at: [0.0, 0.0, 0.0],
        fov: 0.9,
        near: 1.0,
        far: 35000.0,
    };
    let textures: Vec<TexturePayload> = mesh
        .texture_paths
        .iter()
        .map(|p| {
            let (_, rgb) = colors
                .iter()
                .find(|(name, _)| name == p)
                .unwrap_or_else(|| panic!("未预期贴图路径 {p}"));
            solid(*rgb)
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

/// 契约 A 接线：两件不透明，几何集 0 在前（y=0）、几何集 1 在后（y=100），登记序先 0 后 1。
/// 深度态恒过不写（旧承载）⇒ 后画的远件整片盖掉近件，中心＝B；基态 LEQUAL＋写深度 ⇒ 近件留存，中心＝A。
#[test]
fn warp_depth_test_keeps_near_part() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let m = model_at(
        vec![
            (mat(vec![layer(0, 0)]), 0.0),
            (mat(vec![layer(1, 0)]), 100.0),
        ],
        vec![tex("a.blp"), tex("b.blp")],
    );
    let mut r = renderer_of(&device, &queue, &m, &[("a.blp", A), ("b.blp", B)]);
    assert_eq!(
        r.part_depth_states(),
        vec![
            PartDepthState {
                compare: DepthCompare::LessEqual,
                write: true,
                cull_back: true
            };
            2
        ],
        "两件不透明：LEQUAL＋写深度＋剔除背面"
    );
    let t = target(&device);
    let px = center_pixel(&device, &queue, &r, &t);
    assert_eq!(
        &px[..3],
        &A[..],
        "近件（几何集 0）留存，中心 {:?}",
        &px[..3]
    );
    r.set_queue_bands(true);
    let px = center_pixel(&device, &queue, &r, &t);
    assert_eq!(
        &px[..3],
        &A[..],
        "带序开启不改变几何序结果，中心 {:?}",
        &px[..3]
    );
}

/// 契约 A 接线：加色件（filter 3）比较仍 LEQUAL、不写深度；TwoSided 件（shading 0x10）不剔除；其余件剔除背面。
#[test]
fn warp_depth_states_additive_and_two_sided() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let mut two_sided = layer(0, 1);
    two_sided.shading_flags = 0x10;
    let m = model_at(
        vec![
            (mat(vec![layer(0, 3)]), 0.0),
            (mat(vec![two_sided]), 0.0),
            (mat(vec![layer(0, 2)]), 0.0),
        ],
        vec![tex("a.blp")],
    );
    let r = renderer_of(&device, &queue, &m, &[("a.blp", A)]);
    let tested = PartDepthState {
        compare: DepthCompare::LessEqual,
        write: false,
        cull_back: true,
    };
    assert_eq!(
        r.part_depth_states(),
        vec![
            tested,
            PartDepthState {
                write: true,
                cull_back: false,
                ..tested
            },
            tested
        ],
        "加色／TwoSided／filter 2 的管线态"
    );
}

/// 契约 B 接线：两件不透明共面四边形，几何集 0 用高 TEXS 贴图（b）、几何集 1 用低 TEXS 贴图（a）。
/// 共面件等深度通过 ⇒ 结果只由先后决定：带序关闭＝登记序（后画的几何集 1 留存＝A）；
/// 开启＝TEXS 升序（几何集 1 先画、几何集 0 留存＝B）。
#[test]
fn warp_band_order_sorts_by_texs() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let m = model_at(
        vec![(mat(vec![layer(1, 0)]), 0.0), (mat(vec![layer(0, 0)]), 0.0)],
        vec![tex("a.blp"), tex("b.blp")],
    );
    let mut r = renderer_of(&device, &queue, &m, &[("a.blp", A), ("b.blp", B)]);
    assert!(!r.queue_bands(), "构造缺省＝登记序");
    assert_eq!(r.part_texture_ids(), &[1, 0], "静态 TEXS 键");
    let t = target(&device);
    let px = center_pixel(&device, &queue, &r, &t);
    assert_eq!(
        &px[..3],
        &A[..],
        "缺省（登记序）：后画的几何集 1 留存，中心 {:?}",
        &px[..3]
    );
    r.set_queue_bands(true);
    let px = center_pixel(&device, &queue, &r, &t);
    assert_eq!(
        &px[..3],
        &B[..],
        "带序开启：TEXS 升序，几何集 0 后画留存，中心 {:?}",
        &px[..3]
    );
}

/// 语料接线：渲染器管线态＝旗标→有效态逐件对合；TEXS 键表＝静态纹理号。
#[test]
fn warp_corpus_depth_states_wired() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let Some(m) = load_exp() else {
        return;
    };
    let mesh = ModelMesh::build_menu(&m);
    let expected: Vec<PartDepthState> = mesh
        .parts
        .iter()
        .map(|p| menu_effective_state(p.menu_material.render_flags))
        .collect();
    let colors: Vec<(&str, [u8; 3])> = mesh
        .texture_paths
        .iter()
        .map(|p| (p.as_str(), [200, 200, 200]))
        .collect();
    let r = renderer_of(&device, &queue, &m, &colors);
    assert_eq!(r.part_depth_states(), expected, "渲染器管线态＝旗标→有效态");
    let keys: Vec<u32> = (0..mesh.parts.len())
        .map(|i| mesh.layer_anim.static_texture_id(i))
        .collect();
    assert_eq!(
        r.part_texture_ids(),
        keys.as_slice(),
        "构造期键＝静态纹理号"
    );
    // 推进一帧动画后：水面键由 KMTF 翻页采样覆盖进 TEXS 18..47（带内序排序键的运行期来源）。
    let mut r = r;
    r.render_animated_in_sequence(0, &vec![0u32; m.global_sequences.len()]);
    let ids = r.part_texture_ids();
    assert!(
        (18..=47).contains(&ids[2]),
        "动画推进后水面键＝翻页帧 TEXS，得 {}",
        ids[2]
    );
    assert_eq!(&ids[..2], &keys[..2]);
    assert_eq!(&ids[3..], &keys[3..], "其余件键不变");
}

/// 对局管线（非菜单构造）深度态（HUD-CONSOLEFIX 2026-12-14 R329 改写）。
///
/// 原为第 66 轮作用域守卫 `warp_guard_non_menu_pipeline_unchanged`（钉「对局管线
/// 不变＝Less＋写深度＋不剔除」＝无证据出处的旧工程值，只锁「本窗没碰」）。对局支
/// 自 R329 起按 E-0303 勘误·事实㊻–㊽ 落引擎式（深度比较/写两位＝基态 ∧ ¬旗，
/// CULL 沿留关），守卫对象不存在 ⇒ 改写为契约断言：同一夹具 `(filter 3, filter 0)`
/// 期望＝加色件 LEQUAL＋**不写深度**、不透明件 LEQUAL＋写深度，两者 CULL 均关。
/// 对局路径极性全表验收见 `tests/world_material_r327.rs`。
#[test]
fn warp_guard_non_menu_pipeline_unchanged() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let m = model_at(
        vec![(mat(vec![layer(0, 3)]), 0.0), (mat(vec![layer(0, 0)]), 0.0)],
        vec![tex("a.blp")],
    );
    let mesh = ModelMesh::build(&m);
    let camera = SceneCamera {
        eye: [0.0, -120.0, 0.0],
        at: [0.0, 0.0, 0.0],
        fov: 0.9,
        near: 1.0,
        far: 35000.0,
    };
    let r = Model3dRenderer::new(
        &device,
        &queue,
        wgpu::TextureFormat::Rgba8Unorm,
        &mesh,
        &camera,
        &[solid(A)],
    );
    assert_eq!(
        r.part_depth_states(),
        vec![
            PartDepthState {
                compare: DepthCompare::LessEqual,
                write: false,
                cull_back: false
            },
            PartDepthState {
                compare: DepthCompare::LessEqual,
                write: true,
                cull_back: false
            },
        ],
        "对局管线态＝引擎式（E-0303 事实㊻–㊽；加色件关深度写）∧ CULL 沿留关"
    );
    assert!(!r.queue_bands(), "对局构造不启带刷新序（沿守）");
}
