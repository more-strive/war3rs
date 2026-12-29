//! E-0307 事实⑦「修复契约候选」1–4 消费验收（2026-12-01 菜单写码窗 M10；先红后绿）。
//!
//! 证据契约＝`docs/evidence/e0307.md` 事实④⑤⑦（初值取样与首帧一致／脏门比较对象改已上传值／
//! `set_active_sequence` 触发全量重写）；关联 `e0306.md`（M9 `set_active_sequence`）、
//! `e0303.md`（契约 8 KMTA `layer_bytes` 更新语义）、`e0234.md`（事实 n1 `alpha_ref` 表）。
//!
//! 验收覆盖：
//! 1. 合成双序列模型（GEOA＋KMTA）：锁 `set_active_sequence` 切换后（含 `frame_t` 不变、首帧、
//!    不经 `animate` 立即渲染、切回 `0`）逐部件已上传帧 alpha 与 WARP 渲染像素，并确认 KMTA 语义不退化。
//! 2. 语料状态锁（`TopRightPanel-Expansion.mdx`）：`set_active_sequence(5)` 后 G[02]–G[06]/G[08]
//!    已上传帧 alpha 由 `0.0` 立刻刷新为 `1.0`（含 `frame_t` 不变与首帧场景），切回 `0` 再落回 `0.0`。
//! 3. 离屏 WARP 逐件渲染回归锁（参考 E-0307 事实⑤配方：真实 7 张语料纹理＋真骨架＋
//!    `ortho_e0233(0,0.8,0,0.6,500,-500)`＋`set_active_sequence(5)`）：断言 part#2–6、#8 均产生
//!    非零片元（修前恒 0），part#7（Stand 不可见负对照）仍为 0，既有 part#0/#1/#9–13 仍保持非零。
//!
//! 语料门：`testdata/WarcraftIIIFrozenThrone` 缺失＝skip-with-reason；WARP 适配器不可得＝SKIP_ENV。

use std::path::Path;

use war3::assetflow::decode_blp_bytes;
use war3::model::{
    Geoset, GeosetAnimation, KeyFrameF32, KeyTrackF32, Material, MaterialLayer, MdlxModel,
    Sequence, Texture,
};
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::anima::{resolve_vertex_nodes, Skeleton};
use war3::render::geoset_anim::visibility_byte;
use war3::render::model3d::{Model3dRenderer, ModelMesh, SceneCamera, TexturePayload};
use war3::render::{ndc_z_unit_range, ortho_e0233, rgba8_payload, wgpu};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const RIGHT: &str = "UI\\Glues\\SpriteLayers\\Expansion\\TopRightPanel-Expansion.mdx";
const MPQ_ORDER: [&str; 4] = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"];
const SEQ_STAND: usize = 5;
const GSEQ_NONE: u32 = 0xffff_ffff;
const PANEL_PARTS: [usize; 6] = [2, 3, 4, 5, 6, 8];
const ALWAYS_PARTS: [usize; 11] = [0, 1, 9, 10, 11, 12, 13, 20, 21, 22, 23];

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
            eprintln!("SKIP_ENV: menu_panel_alpha_fix_e0307 WARP 适配器不可得（{e:?}）");
            None
        }
    }
}

fn make_target(device: &wgpu::Device, width: u32, height: u32) -> (wgpu::Texture, wgpu::Texture) {
    let extent = wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    let color = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("e0307-fix-color"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let depth = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("e0307-fix-depth"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth24Plus,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    (color, depth)
}

fn render_rgba(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Model3dRenderer,
    color: &wgpu::Texture,
    depth: &wgpu::Texture,
    width: u32,
    height: u32,
) -> Vec<u8> {
    let view = color.create_view(&wgpu::TextureViewDescriptor::default());
    let dview = depth.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("e0307-fix-enc"),
    });
    {
        let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("e0307-fix-clear"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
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
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
    }
    renderer.render(&mut encoder, &view, &dview);
    let padded = (width * 4).next_multiple_of(256);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("e0307-fix-readback"),
        size: u64::from(padded * height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: color,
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
            width,
            height,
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
    let mapped = slice.get_mapped_range().expect("map");
    let mut out = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height as usize {
        let row = &mapped[y * padded as usize..y * padded as usize + (width * 4) as usize];
        out.extend_from_slice(row);
    }
    drop(mapped);
    readback.unmap();
    out
}

fn step_track(keys: &[(u32, f32)]) -> KeyTrackF32 {
    KeyTrackF32 {
        line_type: 0,
        global_seq_id: GSEQ_NONE,
        frames: keys
            .iter()
            .map(|&(time, v)| KeyFrameF32 {
                time,
                values: vec![v],
                tangents: Vec::new(),
            })
            .collect(),
    }
}

fn seq(name: &str, interval: (u32, u32)) -> Sequence {
    Sequence {
        name: name.into(),
        interval,
        move_speed: 0.0,
        non_looping: 1,
        rarity: 0.0,
        sync_point: 0,
        extent: 0.0,
        bounds_min: [0.0; 3],
        bounds_max: [0.0; 3],
    }
}

fn make_quad_geoset(material_id: u32, x0: f32, x1: f32, y0: f32, y1: f32) -> Geoset {
    Geoset {
        positions: vec![
            [x0, y0, 498.0],
            [x1, y0, 498.0],
            [x1, y1, 498.0],
            [x0, y1, 498.0],
        ],
        indices: vec![0, 1, 2, 0, 2, 3],
        primitive_types: vec![4],
        primitive_counts: vec![6],
        uv_sets: vec![vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]],
        matrix_indices: vec![0; 4],
        matrix_group_counts: vec![1],
        matrix_nodes: vec![0],
        tail: ([material_id, 0, 0], 0.0, [0.0; 3], [0.0; 3]),
        ..Geoset::default()
    }
}

/// T1a（合成双序列模型，无语料依赖）：
/// - Part 0：SEQS[0]=Death 不可见（GEOA=0），SEQS[1]=Stand 可见（GEOA=1），无 KMTA，filter=2；
/// - Part 1：无 GEOA（恒 1），带 KMTA 轨（Death 0→0.0／250→1.0；Stand 600→0.5）。
/// 锁住 `set_active_sequence` 切换即刷新缓冲（即使 `frame_t` 不变或不经 `animate` 立刻渲染）、
/// 首帧同步、切回 `0` 回落 `0.0`，且 KMTA `layer_bytes` 语义保持不变。
#[test]
fn synthetic_sequence_switch_refreshes_uploaded_alpha_and_renders() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let mut m = MdlxModel::default();
    m.sequences = vec![seq("Death", (0, 500)), seq("Stand", (600, 1600))];
    // Part 0 覆盖正交域中心 [0.2,0.6]x[0.1,0.5]；Part 1 落右上角 [0.65,0.78]x[0.45,0.58] 互不遮挡。
    m.geosets.push(make_quad_geoset(0, 0.2, 0.6, 0.1, 0.5));
    m.geosets.push(make_quad_geoset(1, 0.65, 0.78, 0.45, 0.58));
    m.materials.push(Material {
        priority: 0,
        flags1: 0,
        layers: vec![MaterialLayer {
            filter_mode: 2,
            shading_flags: 1,
            texture_id: 0,
            uv_slot: GSEQ_NONE,
            alpha_u32: 0,
            alpha_f32: 1.0,
            flipbook: None,
            alpha_track: None,
        }],
    });
    m.materials.push(Material {
        priority: 0,
        flags1: 0,
        layers: vec![MaterialLayer {
            filter_mode: 2,
            shading_flags: 1,
            texture_id: 0,
            uv_slot: GSEQ_NONE,
            alpha_u32: 0,
            alpha_f32: 1.0,
            flipbook: None,
            alpha_track: Some(step_track(&[(0, 0.0), (250, 1.0), (600, 0.5)])),
        }],
    });
    m.geoset_animations.push(GeosetAnimation {
        alpha: 1.0,
        flags: 0,
        color: [1.0, 1.0, 1.0],
        geoset_id: 0,
        color_track: None,
        alpha_track: Some(step_track(&[(0, 0.0), (600, 1.0)])),
    });
    m.textures.push(Texture {
        replaceable: 0,
        path: "syn.blp".into(),
        flags: 3,
    });
    let mesh = ModelMesh::build_menu(&m);
    let cam = SceneCamera {
        eye: [0.0, 0.0, 499.0],
        at: [0.0, 0.0, 0.0],
        fov: 0.54,
        near: 1.0,
        far: 500.0,
    };
    let textures = [TexturePayload {
        width: 1,
        height: 1,
        rgba: vec![200, 0, 0, 255],
    }];
    let mut r = Model3dRenderer::with_menu_skeleton(
        &device,
        &queue,
        wgpu::TextureFormat::Rgba8Unorm,
        &mesh,
        &cam,
        &textures,
        None,
        Default::default(),
    );
    let ortho = ndc_z_unit_range(&ortho_e0233(0.0, 0.8, 0.0, 0.6, 500.0, -500.0));
    r.set_view_proj(&ortho, 1.0, 2.0);
    let (color, depth) = make_target(&device, 32, 32);
    let center = |rgba: &[u8]| -> [u8; 4] {
        let idx = (16 * 32 + 16) * 4;
        [rgba[idx], rgba[idx + 1], rgba[idx + 2], rgba[idx + 3]]
    };

    // 构造后：活动序列 0（Death），Part 0 帧 alpha=0.0、Part 1 静态初值 1.0。
    assert_eq!(r.active_sequence(), 0);
    assert_eq!(r.part_frame_alphas(), &[0.0, 1.0]);

    // 切到 Stand（seq=1），frame_t 不变且不先调 animate：缓冲立刻刷新，直接 render 即可出红像素。
    r.set_active_sequence(1);
    assert_eq!(r.active_sequence(), 1);
    let half_alpha = f32::from(visibility_byte(0.5)) / 255.0;
    assert_eq!(r.part_frame_alphas()[0], 1.0, "Part 0 切序后立刻刷新为 1.0");
    assert!(
        (r.part_frame_alphas()[1] - half_alpha).abs() < 1e-6,
        "Part 1 KMTA 切序同步到 Stand 的 0.5（{:?} vs {half_alpha}）",
        r.part_frame_alphas()[1]
    );
    let px_stand_imm = center(&render_rgba(&device, &queue, &r, &color, &depth, 32, 32));
    assert!(
        px_stand_imm[0] >= 180 && px_stand_imm[2] <= 20,
        "切序后同 frame_t 立即渲染应出红像素，实得 {px_stand_imm:?}"
    );

    // 首帧推进（同 frame_t=0）仍保持 1.0，不回退。
    r.render_animated_in_sequence(0, &[]);
    assert_eq!(r.part_frame_alphas()[0], 1.0);
    let px_stand_f0 = center(&render_rgba(&device, &queue, &r, &color, &depth, 32, 32));
    assert!(
        px_stand_f0[0] >= 180 && px_stand_f0[2] <= 20,
        "首帧 frame_t=0 推进后仍应出红像素，实得 {px_stand_f0:?}"
    );

    // 切回 Death（seq=0），frame_t 不变：Part 0 立刻落回 0.0，KMTA Part 1 落回 0.0，中心归清屏蓝。
    r.set_active_sequence(0);
    assert_eq!(r.active_sequence(), 0);
    assert_eq!(r.part_frame_alphas(), &[0.0, 0.0]);
    let px_death = center(&render_rgba(&device, &queue, &r, &color, &depth, 32, 32));
    assert_eq!(px_death, [0, 0, 255, 255], "切回 Death 后中心应回清屏蓝");

    // 同序列内 KMTA 变化（Death t=250 → 1.0）仍被脏门捕获，Part 0 维持 0.0。
    r.render_animated_in_sequence(250, &[]);
    assert_eq!(r.part_frame_alphas(), &[0.0, 1.0]);

    // 越界序列号拒绝且不破坏已上传值。
    r.set_active_sequence(999);
    assert_eq!(r.active_sequence(), 0);
    assert_eq!(r.part_frame_alphas(), &[0.0, 1.0]);
}

fn open_corpus_archives() -> Option<Vec<Archive>> {
    let dir = Path::new(INSTALL);
    if !dir.join("War3Patch.mpq").exists() {
        println!("SKIP menu_panel_alpha_fix_e0307: 语料缺席（{INSTALL}）");
        return None;
    }
    let mut arcs = Vec::new();
    for name in MPQ_ORDER {
        let p = dir.join(name);
        if p.exists() {
            arcs.push(Archive::open(&p).unwrap_or_else(|e| panic!("开档失败 {name}: {e:?}")));
        }
    }
    Some(arcs)
}

fn read_mpq_chain(arcs: &mut [Archive], crypt: &CryptTable, inner: &str) -> Vec<u8> {
    for arc in arcs.iter_mut() {
        if let Ok(raw) = arc.read_file(crypt, inner.as_bytes()) {
            return raw;
        }
    }
    panic!("语料链缺失文件：{inner}");
}

/// T1b（语料状态锁）：`TopRightPanel-Expansion.mdx` 在 `set_active_sequence(5)` 后（含 `frame_t`
/// 不变与首帧场景）G[02]–G[06]/G[08] 上传帧 alpha 由 0.0 刷新为 1.0，切回 0 再落回 0.0。
#[test]
fn corpus_top_right_panel_set_active_sequence_refreshes_uploaded_alpha() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let Some(mut arcs) = open_corpus_archives() else {
        return;
    };
    let crypt = CryptTable::new();
    let raw = read_mpq_chain(&mut arcs, &crypt, RIGHT);
    let model = war3::model::parse(&raw).expect("解析 TopRightPanel-Expansion.mdx");
    let mesh = ModelMesh::build_menu(&model);
    assert_eq!(mesh.parts.len(), 57);
    let dummy_tex: Vec<TexturePayload> = (0..mesh.texture_paths.len())
        .map(|_| TexturePayload {
            width: 1,
            height: 1,
            rgba: vec![255, 255, 255, 255],
        })
        .collect();
    let cam = SceneCamera {
        eye: [0.0, 0.0, 499.0],
        at: [0.0, 0.0, 0.0],
        fov: 0.54,
        near: 1.0,
        far: 500.0,
    };
    let mut r = Model3dRenderer::with_menu_skeleton(
        &device,
        &queue,
        wgpu::TextureFormat::Rgba8Unorm,
        &mesh,
        &cam,
        &dummy_tex,
        None,
        Default::default(),
    );

    // 构造期（SEQS[0]=Death）：面板族 6 件 0.0，常显/Death 可见 11 件 1.0。
    assert_eq!(r.part_frame_alphas().len(), 57);
    for gi in PANEL_PARTS {
        assert_eq!(r.part_frame_alphas()[gi], 0.0, "构造期 G[{gi:02}] 应为 0.0");
    }
    for gi in ALWAYS_PARTS {
        assert_eq!(r.part_frame_alphas()[gi], 1.0, "构造期 G[{gi:02}] 应为 1.0");
    }

    // 切到 MainMenu Stand（seq=5），frame_t 不变、未调 animate：面板族立刻刷新为 1.0。
    r.set_active_sequence(SEQ_STAND);
    for gi in PANEL_PARTS {
        assert_eq!(
            r.part_frame_alphas()[gi],
            1.0,
            "set_active_sequence(5) 后 G[{gi:02}] 应立刻刷新为 1.0"
        );
    }
    for gi in ALWAYS_PARTS {
        assert_eq!(
            r.part_frame_alphas()[gi],
            1.0,
            "Stand 下 G[{gi:02}] 保持 1.0"
        );
    }
    assert_eq!(
        r.part_frame_alphas()[7],
        0.0,
        "G[07] 在 Stand 不可见仍为 0.0"
    );

    // 首帧 frame_t=0（同 frame_t）与 Stand 钳尾 frame_t=1000 均保持 1.0。
    for t in [0i64, 1000] {
        r.render_animated_in_sequence(t, &[]);
        for gi in PANEL_PARTS {
            assert_eq!(
                r.part_frame_alphas()[gi],
                1.0,
                "Stand t={t} 下 G[{gi:02}] 保持 1.0"
            );
        }
    }

    // 切回 Death（seq=0），frame_t 不变：面板族立刻落回 0.0。
    r.set_active_sequence(0);
    for gi in PANEL_PARTS {
        assert_eq!(
            r.part_frame_alphas()[gi],
            0.0,
            "切回 seq=0 后 G[{gi:02}] 应立刻落回 0.0"
        );
    }
    for gi in ALWAYS_PARTS {
        assert_eq!(
            r.part_frame_alphas()[gi],
            1.0,
            "切回 seq=0 后 G[{gi:02}] 仍为 1.0"
        );
    }
}

struct EnvGuard {
    key: &'static str,
    prev: Option<String>,
}

impl EnvGuard {
    fn set(key: &'static str, val: &str) -> Self {
        let prev = std::env::var(key).ok();
        std::env::set_var(key, val);
        Self { key, prev }
    }
}

impl Drop for EnvGuard {
    fn drop(&mut self) {
        match &self.prev {
            Some(v) => std::env::set_var(self.key, v),
            None => std::env::remove_var(self.key),
        }
    }
}

/// T2（离屏 WARP 逐件渲染回归锁，参考 E-0307 事实⑤配方）：
/// 真实语料 7 张纹理＋真骨架＋`ortho_e0233(0,0.8,0,0.6,500,-500)`＋`set_active_sequence(5)`
/// ＋`render_animated_in_sequence(1000, &[])`：断言 part#2–6、#8 全部产生非零片元（修前恒 0），
/// part#7（Stand 不可见负对照）仍为 0，且既有 part#0/#1/#9–13 仍保持非零。
#[test]
fn warp_top_right_panel_parts_render_nonzero_at_stand() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let Some(mut arcs) = open_corpus_archives() else {
        return;
    };
    let crypt = CryptTable::new();
    let raw = read_mpq_chain(&mut arcs, &crypt, RIGHT);
    let model = war3::model::parse(&raw).expect("解析 TopRightPanel-Expansion.mdx");
    let mesh = ModelMesh::build_menu(&model);
    assert_eq!(mesh.parts.len(), 57);
    assert_eq!(mesh.texture_paths.len(), 7);
    let gear_rail = &mesh.parts[13];
    assert_eq!(
        mesh.texture_paths[gear_rail.texture_slot.expect("part#13 应有纹理")],
        "Textures\\GlueScreen-Panel-GearRail.blp"
    );
    assert_eq!(gear_rail.texture_wrap, 0, "E-0303：GearRail 双轴 Clamp");
    let textures: Vec<TexturePayload> = mesh
        .texture_paths
        .iter()
        .map(|p| {
            let blp = read_mpq_chain(&mut arcs, &crypt, p);
            let surface =
                decode_blp_bytes(&blp, 0).unwrap_or_else(|e| panic!("BLP 解码 {p}: {e:?}"));
            let rgba = rgba8_payload(&surface.pixels, 0)
                .unwrap_or_else(|e| panic!("rgba8_payload {p}: {e:?}"));
            TexturePayload {
                width: surface.width,
                height: surface.height,
                rgba,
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
    let build_renderer = |mesh: &ModelMesh| {
        let sk = Skeleton::build(&model);
        let vn = resolve_vertex_nodes(&model, &sk).expect("TopRight 组链解析");
        let mut renderer = Model3dRenderer::with_menu_skeleton(
            &device,
            &queue,
            wgpu::TextureFormat::Rgba8Unorm,
            mesh,
            &cam,
            &textures,
            Some(sk),
            vn,
        );
        renderer.set_view_proj(&ortho, 1.0, 2.0);
        renderer.set_active_sequence(SEQ_STAND);
        renderer.render_animated_in_sequence(1000, &[]);
        renderer
    };
    let renderer = build_renderer(&mesh);

    let (w, h) = (800u32, 600u32);
    let (color, depth) = make_target(&device, w, h);
    let probe = |renderer: &Model3dRenderer, spec: &str| -> (usize, u32, u32, u32, u32) {
        let _guard = EnvGuard::set("WAR3_EXP_PART_TR", spec);
        let rgba = render_rgba(&device, &queue, renderer, &color, &depth, w, h);
        let mut nonclear = 0usize;
        let (mut x0, mut x1, mut y0, mut y1) = (u32::MAX, 0u32, u32::MAX, 0u32);
        for y in 0..h {
            for x in 0..w {
                let idx = ((y * w + x) * 4) as usize;
                let px = &rgba[idx..idx + 4];
                if px != [0, 0, 255, 255] {
                    nonclear += 1;
                    x0 = x0.min(x);
                    x1 = x1.max(x);
                    y0 = y0.min(y);
                    y1 = y1.max(y);
                }
            }
        }
        println!("WARP-PART spec={spec} nonclear={nonclear} bbox=x[{x0},{x1}] y[{y0},{y1}]");
        (nonclear, x0, x1, y0, y1)
    };

    // 空绘制集基线：0 像素。
    assert_eq!(probe(&renderer, "999").0, 0, "spec=999 应零片元");

    // 面板族 6 件（E-0307 事实⑤修前全 0）：修后全非零；part#2 落在 E-0307 事实①屏幕域内。
    for gi in PANEL_PARTS {
        let (n, x0, x1, y0, y1) = probe(&renderer, &gi.to_string());
        assert!(n > 0, "修后面板族 part#{gi} 应产生非零片元（修前为 0）");
        if gi == 2 {
            assert!(
                x0 >= 550 && x1 == 799 && y0 >= 90 && y1 <= 430,
                "part#2 包围盒 x[{x0},{x1}] y[{y0},{y1}] 应对齐 E-0307 事实① px x[557,800] y[98,423]"
            );
        }
    }

    // Stand 不可见负对照：part#7 仍为 0（GEOA 绘制门不被破坏）。
    assert_eq!(
        probe(&renderer, "7").0,
        0,
        "part#7 在 MainMenu Stand 不可见，应维持 0 片元"
    );

    // 菜单台账第 103 轮记录了 #9–11 的单像素适配器差和相同的部件边界。
    for (gi, expected) in [
        (0, 7200..=7200),
        (1, 7800..=7800),
        (9, 2990..=2991),
        (10, 1728..=1729),
        (11, 1791..=1792),
        (12, 3690..=3690),
    ] {
        let (n, _, _, _, _) = probe(&renderer, &gi.to_string());
        assert!(
            expected.contains(&n),
            "既有可见件 part#{gi} 像素数 {n} 应在 {expected:?} 内"
        );
    }

    // E-0303 的 Clamp 保持顶边透明。以同一适配器的 Repeat 作对照，锁定回绕增加的一行。
    let (clamp_count, x0, x1, y0, y1) = probe(&renderer, "13");
    assert_eq!((x0, x1, y0, y1), (693, 798, 519, 599));
    let mut repeat_mesh = mesh;
    repeat_mesh.parts[13].texture_wrap = 3;
    let (repeat_count, _, _, repeat_y0, _) = probe(&build_renderer(&repeat_mesh), "13");
    assert_eq!(repeat_y0, 518);
    assert_eq!(repeat_count, clamp_count + 115, "Repeat 应复现顶边回绕");
}
