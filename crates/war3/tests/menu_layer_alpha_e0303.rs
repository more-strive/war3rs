//! E-0303 契约 8（KMTA 层 alpha 动画）消费验收（菜单 M2 写码窗·刀④，2026-11-28；纯消费零 REA job）。
//!
//! 证据契约＝`docs/evidence/e0303.md`「落码契约（第 59 轮更新）」第 8 条「层 alpha 动画 KMTA（写全）」与「可直接落码清单
//! （第 59 轮）」1–3；事实⑯–⑱、㉒㉓。预期值由本套件**直接解析在档摘要**（引擎真实字节执行读数；不手抄）：
//! - `evidence/summaries/e0303-kmta-emu.txt` G 节 12 条（`WarCraftIIILogo`／`WarCraftIIILogo_exp` 层 0 的 KMTA 在 Birth 的
//!   t＝0／100／250／400／499／500 ⇒ 帧字节 0／75／165／228／254／255）与 D 节轨读数（lt3×7、键时刻与值）。
//!
//! 契约要点：带 KMTA 键轨的层逐帧 `帧字节[层序号] = quantize_byte(clamp[0,1](KMTA 采样))`（写方 `FUN_6f77c440`：采样器返 0
//! 则本帧不写该字节）；初值＝`quantize_byte(层静态 alpha)`；无 KMTA 的层初值永久有效；消费端合成 `out.A = 帧字节 × 基.A/255`
//! 不变。采样规则＝`e0302.md` 第 57 轮落码契约 3／5（产品 `sample_scalar`；线型 2／3 须带切线）。
//!
//! 合成例与 WARP 接线＝契约文字的直接推论（非引擎读数）。语料缺席=skip-with-reason 早退；语料在场时开档／提取／解析失败硬红。

mod common;

use std::path::Path;

use war3::model::{BoneNode, GenObject, Material, MaterialLayer, MdlxModel, Sequence, Texture};
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::anima::{resolve_vertex_nodes, SeqTime, Skeleton};
use war3::render::model3d::{Model3dRenderer, ModelMesh, SceneCamera, TexturePayload};
use war3::render::wgpu;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const SUMMARY: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0303-kmta-emu.txt"
);
const GSEQ_NONE: u32 = 0xffff_ffff;

/// (模型名, 档, 档内路径, 档内字节数, sha256 前 16)——E-0274 菜单 8 模型真档锚。
type ModelRow = (
    &'static str,
    &'static str,
    &'static str,
    usize,
    &'static str,
);
const LOGO: ModelRow = (
    "WarCraftIIILogo",
    "war3.mpq",
    "UI\\Glues\\MainMenu\\WarCraftIIILogo\\WarCraftIIILogo.mdx",
    1_820,
    "97f400788363da5e",
);
const LOGO_EXP: ModelRow = (
    "WarCraftIIILogo_exp",
    "War3x.mpq",
    "UI\\Glues\\MainMenu\\WarCraftIIILogo_exp\\WarCraftIIILogo_exp.mdx",
    1_820,
    "578245c64bc103b4",
);

fn summary() -> String {
    std::fs::read_to_string(SUMMARY).unwrap_or_else(|e| panic!("在档摘要读入失败 {SUMMARY}: {e}"))
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 语料装载：只有 MPQ 缺席才 skip；开档／提取／解析失败硬红。
fn load(row: ModelRow) -> Option<MdlxModel> {
    let (name, archive, inner, bytes, sha16) = row;
    let path = Path::new(INSTALL).join(archive);
    if !path.exists() {
        eprintln!("skip-with-reason: corpus missing: {}", path.display());
        return None;
    }
    let crypt = CryptTable::new();
    let mut arch = Archive::open(&path).unwrap_or_else(|e| panic!("{name}: {archive} open {e:?}"));
    let data = arch
        .read_file(&crypt, inner.as_bytes())
        .unwrap_or_else(|e| panic!("{name}: {inner} extract {e:?}"));
    assert_eq!(data.len(), bytes, "{name} 档内字节数");
    assert!(
        hex(&common::sha256(&data)).starts_with(sha16),
        "{name} SHA-256 前 16 位"
    );
    Some(war3::model::parse(&data).unwrap_or_else(|e| panic!("{name}: {inner} parse {e}")))
}

fn ctx_at<'a>(t_abs: i64, durs: &'a [u32], times: &'a [u32]) -> SeqTime<'a> {
    SeqTime {
        seq: 0,
        t_abs,
        global_durs: durs,
        global_times: times,
    }
}

fn layer_alpha(mesh: &ModelMesh, t_abs: i64) -> Option<u8> {
    let empty: Vec<u32> = Vec::new();
    mesh.layer_anim
        .layer_alpha(0, &ctx_at(t_abs, &empty, &empty))
}

// ═════════════════════════
// 语料：Logo 两档 KMTA 层（D 节轨读数＋G 节 12 条）
// ═════════════════════════

/// D 节「层 0 KMTA：lt3×7 全局号=4294967295 键：0:0 500:1 …」⇒ (线型, 键数, 全局号, [(时刻, 值)])。
fn d_section_track(text: &str, model: &str) -> (u32, usize, u32, Vec<(u32, f32)>) {
    let head = text
        .lines()
        .position(|l| l.trim_start().starts_with(&format!("{model}（")) && l.contains("SEQS[0]="))
        .unwrap_or_else(|| panic!("D 节缺 {model} 行"));
    let line = text
        .lines()
        .skip(head)
        .find(|l| l.contains("KMTA：lt"))
        .unwrap_or_else(|| panic!("D 节缺 {model} 的 KMTA 轨行"));
    let lt: u32 = line
        .split("KMTA：lt")
        .nth(1)
        .unwrap()
        .split('×')
        .next()
        .unwrap()
        .parse()
        .unwrap();
    let n: usize = line
        .split("KMTA：lt")
        .nth(1)
        .unwrap()
        .split('×')
        .nth(1)
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap()
        .parse()
        .unwrap();
    let g: u32 = line
        .split("全局号=")
        .nth(1)
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap()
        .parse()
        .unwrap();
    let keys = line
        .split("键：")
        .nth(1)
        .unwrap()
        .split_whitespace()
        .map(|tok| {
            let (t, v) = tok.split_once(':').unwrap();
            (t.parse().unwrap(), v.parse().unwrap())
        })
        .collect();
    (lt, n, g, keys)
}

/// G 节 12 条（两档各 6 个时刻）：解析侧 KMTA 轨＝D 节读数（lt3×7 带切线的 Bezier），经 `ModelMesh::build_menu`→
/// `LayerAnimTable::layer_alpha`（`sample_scalar`＋`visibility_byte`）逐值相同。
#[test]
fn logo_parse_and_g_section_12_vectors() {
    let mut ran = 0usize;
    for (row, name) in [(LOGO, "WarCraftIIILogo"), (LOGO_EXP, "WarCraftIIILogo_exp")] {
        let Some(m) = load(row) else {
            continue;
        };
        ran += 1;
        let text = summary();
        let (lt, n, g, keys) = d_section_track(&text, name);
        // 语料锚（D 节行）：层 1、带 KMTA 层 1、带 KMTF 层 0；SEQS[0]＝Birth [0,500) non_loop=1。
        assert_eq!(m.materials.len(), 1, "{name} 单材质");
        assert_eq!(m.materials[0].layers.len(), 1, "{name} 单层");
        let layer = &m.materials[0].layers[0];
        let track = layer
            .alpha_track
            .as_ref()
            .unwrap_or_else(|| panic!("{name} 层 0 应解出 KMTA 轨"));
        assert!(layer.flipbook.is_none(), "{name} 带 KMTF 层 0");
        assert_eq!(track.line_type, lt);
        assert_eq!(track.global_seq_id, g);
        assert_eq!(track.global_seq_id, GSEQ_NONE);
        assert_eq!(track.frames.len(), n);
        let got: Vec<(u32, f32)> = track.frames.iter().map(|f| (f.time, f.values[0])).collect();
        assert_eq!(got, keys, "{name} KMTA 键");
        // 线型 3 ⇒ 每键带切线（in／out 连排）；Birth 内两键的切线＝事实㉓所记文件原值（4 位打印，容差 1e-4）。
        for f in &track.frames {
            assert_eq!(f.tangents.len(), 2, "{name} t={} 切线域", f.time);
        }
        let close = |a: f32, b: f32| (a - b).abs() <= 1e-4;
        assert!(
            close(track.frames[0].tangents[0], 0.0) && close(track.frames[0].tangents[1], 0.5333)
        );
        assert!(
            close(track.frames[1].tangents[0], 0.8667)
                && close(track.frames[1].tangents[1], 1.2222),
            "{:?} {:?}",
            track.frames[1].tangents,
            track.frames[0].tangents
        );
        assert_eq!(m.sequences[0].name, "Birth");
        assert_eq!(m.sequences[0].interval, (0, 500));
        assert_eq!(m.sequences[0].non_looping, 1);
        let mesh = ModelMesh::build_menu(&m);
        assert!(mesh.layer_anim.has_layer_alpha());
        // G 节：`<模型名> 层0 KMTA @t=100 ⇒ 帧字节 75`
        let mut hit = 0usize;
        for line in text.lines().map(str::trim) {
            let Some(rest) = line.strip_prefix(name) else {
                continue;
            };
            let Some(rest) = rest.strip_prefix(" 层0 KMTA @t=") else {
                continue;
            };
            let (t, byte) = rest.split_once(" ⇒ 帧字节 ").unwrap();
            let (t, byte): (i64, u8) = (t.parse().unwrap(), byte.parse().unwrap());
            assert_eq!(layer_alpha(&mesh, t), Some(byte), "{name} t={t}");
            hit += 1;
        }
        assert_eq!(hit, 6, "{name} G 节 6 条");
    }
    assert!(ran > 0 || Path::new(INSTALL).join("war3.mpq").exists());
    if ran == 0 {
        eprintln!("skip-with-reason: 全部语料缺席");
    }
}

// ═════════════════════════
// 合成例（契约 8 的直接推论）
// ═════════════════════════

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

fn alpha_track(
    line_type: u32,
    global_seq_id: u32,
    keys: &[(u32, f32)],
) -> war3::model::KeyTrackF32 {
    war3::model::KeyTrackF32 {
        line_type,
        global_seq_id,
        frames: keys
            .iter()
            .map(|&(time, v)| war3::model::KeyFrameF32 {
                time,
                values: vec![v],
                tangents: Vec::new(),
            })
            .collect(),
    }
}

fn one_layer_model(track: Option<war3::model::KeyTrackF32>, sequences: Vec<Sequence>) -> MdlxModel {
    let mut m = MdlxModel::default();
    m.sequences = sequences;
    let mut gs = war3::model::Geoset::default();
    gs.positions = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
    gs.indices = vec![0, 1, 2];
    gs.primitive_types = vec![4];
    gs.primitive_counts = vec![3];
    gs.uv_sets.push(vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]);
    gs.matrix_indices = vec![0; 3];
    gs.matrix_group_counts = vec![1];
    gs.matrix_nodes = vec![0];
    m.geosets.push(gs);
    m.materials.push(Material {
        priority: 0,
        flags1: 0,
        layers: vec![MaterialLayer {
            filter_mode: 0,
            shading_flags: 0,
            texture_id: 0,
            uv_slot: GSEQ_NONE,
            alpha_u32: 0,
            alpha_f32: 1.0,
            flipbook: None,
            alpha_track: track,
        }],
    });
    m.textures.push(Texture {
        replaceable: 0,
        path: "syn.blp".into(),
        flags: 3,
    });
    m
}

fn bytes_of(m: &MdlxModel, durs: &[u32], times: &[u32], ts: &[i64]) -> Vec<Option<u8>> {
    let mesh = ModelMesh::build_menu(m);
    ts.iter()
        .map(|&t| mesh.layer_anim.layer_alpha(0, &ctx_at(t, durs, times)))
        .collect()
}

/// 阶跃轨（lt0）：域内取帧 A 键值；末键后回绕（跨度＝序列长时帧 A 仍为末键）；域内无键而轨有键 ⇒ 写缺省 1.0（255）；
/// 值越出 [0,1] 钳位；零键轨／无轨 ⇒ 不写（`None`＝沿留上一帧字节）。
#[test]
fn synthetic_step_default_clamp_and_keep() {
    let empty: Vec<u32> = Vec::new();
    // 0:0 → 500:1，序列 [0,1000)。
    let m = one_layer_model(
        Some(alpha_track(0, GSEQ_NONE, &[(0, 0.0), (500, 1.0)])),
        vec![seq((0, 1000))],
    );
    assert_eq!(
        bytes_of(&m, &empty, &empty, &[0, 499, 500, 999, 1000]),
        [Some(0), Some(0), Some(255), Some(255), Some(255)]
    );
    // 域内无键（键全在序列区间之后）⇒ 缺省 1.0。
    let m = one_layer_model(
        Some(alpha_track(0, GSEQ_NONE, &[(7000, 0.0)])),
        vec![seq((0, 1000))],
    );
    assert_eq!(
        bytes_of(&m, &empty, &empty, &[0, 999]),
        [Some(255), Some(255)]
    );
    // 钳位：2.0 ⇒ 255；−1.0 ⇒ 0。
    let m = one_layer_model(
        Some(alpha_track(0, GSEQ_NONE, &[(0, 2.0), (500, -1.0)])),
        vec![seq((0, 1000))],
    );
    assert_eq!(
        bytes_of(&m, &empty, &empty, &[0, 500]),
        [Some(255), Some(0)]
    );
    // 零键轨／无轨 ⇒ 不写。
    let m = one_layer_model(Some(alpha_track(0, GSEQ_NONE, &[])), vec![seq((0, 1000))]);
    assert!(!ModelMesh::build_menu(&m).layer_anim.has_layer_alpha());
    assert_eq!(bytes_of(&m, &empty, &empty, &[0, 500]), [None, None]);
    let m = one_layer_model(None, vec![seq((0, 1000))]);
    assert_eq!(bytes_of(&m, &empty, &empty, &[0, 500]), [None, None]);
}

/// 线性轨（lt1）与全局轨：线性 0:0 → 1000:1 在 t=250／500／999 ⇒ floor(255t/1000)＝63／127／254；全局轨取累加钟。
#[test]
fn synthetic_linear_and_global_track() {
    let empty: Vec<u32> = Vec::new();
    let m = one_layer_model(
        Some(alpha_track(1, GSEQ_NONE, &[(0, 0.0), (1000, 1.0)])),
        vec![seq((0, 2000))],
    );
    assert_eq!(
        bytes_of(&m, &empty, &empty, &[250, 500, 999]),
        [Some(63), Some(127), Some(254)]
    );
    let mut m = one_layer_model(
        Some(alpha_track(1, 0, &[(0, 0.0), (1000, 1.0)])),
        vec![seq((0, 2000))],
    );
    m.global_sequences = vec![1000];
    let (durs, times) = (vec![1000u32], vec![250u32]);
    assert_eq!(
        bytes_of(&m, &durs, &times, &[0, 12345]),
        [Some(63), Some(63)]
    );
}

// ═════════════════════════
// WARP 接线：渲染器逐帧写部件层字节
// ═════════════════════════

const SIZE: u32 = 32;
const RED: [u8; 3] = [200, 0, 0];
const CLEAR: [u8; 4] = [0, 0, 255, 255];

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
            eprintln!("SKIP_ENV: menu_layer_alpha_e0303 WARP 测试空转绿——适配器不可得（{e:?}）");
            None
        }
    }
}

fn target(device: &wgpu::Device) -> (wgpu::TextureView, wgpu::TextureView) {
    let extent = wgpu::Extent3d {
        width: SIZE,
        height: SIZE,
        depth_or_array_layers: 1,
    };
    let color = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("layer-alpha-target"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let depth = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("layer-alpha-depth"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth24Plus,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    (
        color.create_view(&wgpu::TextureViewDescriptor::default()),
        depth.create_view(&wgpu::TextureViewDescriptor::default()),
    )
}

/// 清屏（蓝）→模型绘制→回读中心像素。
fn center_pixel(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Model3dRenderer,
    view: &wgpu::TextureView,
    depth: &wgpu::TextureView,
) -> [u8; 4] {
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("layer-alpha-enc"),
    });
    {
        let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("layer-alpha-clear"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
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
    renderer.render(&mut encoder, view, depth);
    let padded = (SIZE * 4).next_multiple_of(256);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("layer-alpha-readback"),
        size: u64::from(padded * SIZE),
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
    let start = (SIZE / 2) as usize * padded as usize + (SIZE / 2) as usize * 4;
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

/// 四边形（x-z 平面，混合档 1＝α 混合）；层 KMTA 阶跃轨 0:0 → 500:1 ⇒ t<500 层字节 0（全透明＝清屏色）、t≥500 层字节 255
/// （贴图色）；时刻回退再现（无跨帧状态）。无骨架／有骨架两路都验：层字节的逐帧写入不挂在 `animate` 的无骨架提前返回之后。
#[test]
fn warp_renderer_writes_layer_alpha_per_frame() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let mut m = one_layer_model(
        Some(alpha_track(0, GSEQ_NONE, &[(0, 0.0), (500, 1.0)])),
        vec![seq((0, 1000))],
    );
    m.geosets[0].positions = vec![
        [-100.0, 0.0, -100.0],
        [100.0, 0.0, -100.0],
        [100.0, 0.0, 100.0],
        [-100.0, 0.0, 100.0],
    ];
    m.geosets[0].indices = vec![0, 1, 2, 0, 2, 3];
    m.geosets[0].primitive_counts = vec![6];
    m.geosets[0].uv_sets = vec![vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]];
    m.geosets[0].matrix_indices = vec![0; 4];
    // 混合档 1（α 混合）：片元 alpha＝层字节 × KGAO 字节 / 255。
    m.materials[0].layers[0].filter_mode = 1;
    m.pivots = vec![[0.0, 0.0, 0.0]];
    let camera = SceneCamera {
        eye: [0.0, -120.0, 0.0],
        at: [0.0, 0.0, 0.0],
        fov: 0.9,
        near: 1.0,
        far: 35000.0,
    };
    let textures = [TexturePayload {
        width: 1,
        height: 1,
        rgba: vec![RED[0], RED[1], RED[2], 255],
    }];
    let empty: Vec<u32> = Vec::new();
    let plain = m.clone();
    for with_skeleton in [false, true] {
        // 骨架：单骨、零轨（恒等姿态）。
        let mut m = plain.clone();
        if with_skeleton {
            m.bones.push(BoneNode {
                node: GenObject {
                    name: "Bone_root".into(),
                    object_id: 0,
                    parent_id: GSEQ_NONE,
                    flags: 0x100,
                    translation: None,
                    rotation: None,
                    scale: None,
                },
                tail: [GSEQ_NONE; 2],
            });
        }
        let (skeleton, vertex_nodes) = if with_skeleton {
            let sk = Skeleton::build(&m);
            let vn = resolve_vertex_nodes(&m, &sk).expect("组链解析");
            (Some(sk), vn)
        } else {
            (None, Default::default())
        };
        let mesh = ModelMesh::build_menu(&m);
        let mut r = Model3dRenderer::with_menu_skeleton(
            &device,
            &queue,
            wgpu::TextureFormat::Rgba8Unorm,
            &mesh,
            &camera,
            &textures,
            skeleton,
            vertex_nodes,
        );
        assert_eq!(r.has_skeleton(), with_skeleton);
        let (view, depth) = target(&device);
        for (frame_ms, visible, label) in [
            (0i64, false, "t=0 层字节 0"),
            (499, false, "t=499 层字节 0"),
            (500, true, "t=500 层字节 255"),
            (999, true, "t=999 层字节 255"),
            (100, false, "时刻回退 t=100 层字节 0"),
        ] {
            r.render_animated_in_sequence(frame_ms, &empty);
            let px = center_pixel(&device, &queue, &r, &view, &depth);
            if visible {
                assert_eq!(px[3], 255, "骨架={with_skeleton} {label} alpha");
                for c in 0..3 {
                    assert!(
                        (i32::from(px[c]) - i32::from(RED[c])).abs() <= 12,
                        "骨架={with_skeleton} {label}：中心像素 {:?} 应为贴图主色 {RED:?}",
                        &px[..3]
                    );
                }
            } else {
                assert_eq!(
                    px, CLEAR,
                    "骨架={with_skeleton} {label}：中心像素应保持清屏色"
                );
            }
        }
    }
}
