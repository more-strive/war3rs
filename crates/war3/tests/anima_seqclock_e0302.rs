//! E-0302 落码契约消费验收（菜单台账第 55 轮·M 窗写码刀；零新取证）：序列钟——
//! 装载不选恒 SEQS[0]／「区间起点＋帧内时间」／循环真模回绕／非循环钳尾停活／
//! 首帧 dt=0／帧钟；骨架轨与相机轨以该时刻喂既有采样器。
//!
//! 面：
//! - 合成向量：`true_mod`（FUN_6f77be00 字面值）／`wrap_core`（FUN_6f77ba30）／
//!   `SeqClock`（首帧 dt=0／区间起点非零／负 dt 真模／非循环钳尾停活／时刻域不
//!   越段）。
//! - WARP 接线：`Model3dRenderer::render_animated_in_sequence` 与旧入口
//!   `render_animated` 的帧字节对合（区间起点=0 两入口同帧时刻逐位相同；区间
//!   起点≠0 时新入口＝旧入口在「区间起点＋帧内时间」处的帧）。
//! - 语料锚（`testdata/` 在场时执行；缺席=skip-with-reason 早退）：菜单 8 模型
//!   SEQS[0]＋背景 `_exp` 帧钟 300s 相机采样恒在 Stand 键值包络内。
//!
//! 边界（如实）：采样核的键范围构造已由 E-0302 第 57 轮落码契约消费（2026-11-27
//! 菜单第 58 轮刀②：`render/anima/sampler.rs`，验收在 `tests/anima_sampler_e0302.rs`）；
//! 本套件保留原三条语料约束锚作不变量（闭区间轨数计数／首帧两读法一致／`_exp`
//! Stand 内节点轨全非空）；`Skeleton::period_ms`（对局实体承载）只作不变锚。

use std::path::Path;

use war3::model::{
    BoneNode, GenObject, Geoset, KeyFrameF32, KeyTrackF32, Material, MaterialLayer, MdlxModel,
    Sequence, Texture,
};
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::anima::{
    build_palette_band, palette_transform_vertex, resolve_vertex_nodes, Skeleton, VertexNodeMap,
};
use war3::render::anima_seqclock::{true_mod, wrap_core};
use war3::render::model3d::{Model3dRenderer, ModelMesh, SceneCamera, TexturePayload};
use war3::render::{wgpu, SeqClock, SeqSample, SequenceSpan};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

fn span(start: u32, end: u32, looping: bool) -> SequenceSpan {
    SequenceSpan {
        start_ms: start,
        end_ms: end,
        looping,
    }
}

fn sample(delta_ms: i64, frame_ms: i64, ended: bool) -> SeqSample {
    SeqSample {
        delta_ms,
        frame_ms,
        t_abs_ms: frame_ms,
        ended,
    }
}

// ─────────────────────────
// 合成向量
// ─────────────────────────

/// FUN_6f77be00 字面值：len=0 返 0；t≥0 ⇒ t%len；否则 len−(−t)%len（t 为 len 的
/// 负整数倍时字面返 len）。
#[test]
fn true_mod_literal_values() {
    assert_eq!(true_mod(10, 33_333), 10);
    assert_eq!(true_mod(33_333, 33_333), 0);
    assert_eq!(true_mod(33_334, 33_333), 1);
    assert_eq!(true_mod(-1, 33_333), 33_332, "负数安全：len−(−t)%len");
    assert_eq!(true_mod(-33_334, 33_333), 33_332);
    assert_eq!(true_mod(-33_333, 33_333), 33_333, "字面：len−0");
    assert_eq!(true_mod(5, 0), 0, "len=0 返 0");
    assert_eq!(true_mod(-5, 0), 0, "len=0 返 0");
}

/// FUN_6f77ba30 回绕核：命界判定、停活位、循环真模／非循环钳尾。
#[test]
fn wrap_core_transcription() {
    let l = span(95_333, 128_667, true);
    assert_eq!(wrap_core(l, 0, true), (0, false));
    assert_eq!(wrap_core(l, 33_334, true), (0, false), "循环命界不停活");
    // 70000−2×33334=3332（预登记手算误记 36666=只减一次区间长，更正）。
    assert_eq!(wrap_core(l, 70_000, true), (3_332, false));
    assert_eq!(wrap_core(l, -1, true), (33_333, false), "负数安全");
    let n = span(0, 667, false);
    assert_eq!(wrap_core(n, 0, true), (0, false));
    assert_eq!(wrap_core(n, 666, true), (666, false));
    assert_eq!(
        wrap_core(n, 667, true),
        (667, true),
        "t≥区间长 命界⇒停活+钳尾"
    );
    assert_eq!(wrap_core(n, 5_000, true), (667, true));
    assert_eq!(
        wrap_core(n, -1, true),
        (0, false),
        "向前支 t<0 未命界：清停活、钳 0"
    );
    assert_eq!(wrap_core(n, -1, false), (0, true), "反向支 t<0 命界⇒停活");
    assert_eq!(
        wrap_core(span(5, 5, true), 7, true),
        (0, false),
        "零长循环区间"
    );
    assert_eq!(
        wrap_core(span(5, 5, false), 7, true),
        (0, true),
        "零长非循环区间"
    );
    assert_eq!(
        wrap_core(span(9, 5, true), 7, true),
        (0, false),
        "退化区间（终点≤起点）"
    );
}

/// 首帧 dt=0：Reset 置 last=now，与首个推进同帧钟值 ⇒ delta 0；之后=帧间差。
#[test]
fn seqclock_first_frame_dt_zero() {
    let mut c = SeqClock::reset(span(0, 33_333, true), 100);
    assert_eq!(c.frame_ms(), 0, "Reset：帧内时间 0");
    assert_eq!(c.t_abs_ms(), 0);
    let s0 = c.advance(100);
    assert_eq!(s0.delta_ms, 0, "首帧 dt=0");
    assert_eq!(s0, sample(0, 0, false));
    assert_eq!(c.advance(116).delta_ms, 16);
    assert_eq!(c.advance(150).frame_ms, 50);
    // 引擎机制（无强制清零门）：Reset 后隔帧才推进＝真实经过时间。
    let mut d = SeqClock::reset(span(0, 33_333, true), 100);
    assert_eq!(d.advance(131).delta_ms, 31);
    // 工程诊断初相（--time-offset）：首帧帧内时间=初相经回绕核折进区间。
    let mut p = SeqClock::reset_at_phase(span(0, 33_333, true), 100, 110_000);
    assert_eq!(p.advance(100).frame_ms, 110_000 % 33_333);
    let mut q = SeqClock::reset_at_phase(span(0, 667, false), 100, 5_000);
    assert_eq!(
        q.advance(100),
        sample(0, 667, true),
        "非循环初相越界=钳尾停活"
    );
}

/// 区间起点非零：每序列时间=区间起点＋帧内时间；回绕按区间长真模。
#[test]
fn seqclock_interval_start_nonzero() {
    let s = span(95_333, 128_667, true);
    let mut c = SeqClock::reset(s, 0);
    assert_eq!(c.t_abs_ms(), 95_333, "装载态=区间起点");
    assert_eq!(c.advance(0).t_abs_ms, 95_333);
    assert_eq!(c.advance(10).t_abs_ms, 95_343);
    // 10 + (128672−10) = 128672；128672 mod 33334 = 28670。
    let x = c.advance(128_672);
    assert_eq!((x.frame_ms, x.t_abs_ms), (28_670, 124_003));
    assert_eq!(c.span(), s);
}

/// 放置装饰克隆面（E-0302 事实①㉔）：Reset 清激活字且无置序列 ⇒ 每序列时间
/// 冻结在区间起点，全局序列钟仍按帧钟经模推进。
#[test]
fn seqclock_frozen_with_globals_holds_sequence_time() {
    let mut s = span(0, 3333, true);
    let start = s.start_ms;
    assert_eq!(start, 0);
    for now in [0_i64, 467, 1067, 20_000, 3333] {
        let c = SeqClock::frozen_with_globals(s, now, &[1067, 1967]);
        assert_eq!(c.t_abs_ms(), 0, "逐序列时间冻结在区间起点");
        assert_eq!(c.frame_ms(), 0);
        assert!(!c.ended());
        assert_eq!(
            c.global_times(),
            &[(now as u32) % 1067, (now as u32) % 1967],
            "全局序列钟按 now 取模（now={now}）"
        );
    }
    s = span(95_333, 128_667, true);
    let c = SeqClock::frozen_with_globals(s, 1_000, &[]);
    assert_eq!(c.t_abs_ms(), 95_333, "起点≠0 冻结在区间起点");
    assert!(c.global_times().is_empty());
}

/// 负 dt（帧钟回拨）：帧内时间经真模落回区间内。
#[test]
fn seqclock_negative_dt_true_mod() {
    let mut c = SeqClock::reset(span(0, 33_333, true), 1_000);
    assert_eq!(c.advance(1_000).frame_ms, 0);
    assert_eq!(c.advance(1_010).frame_ms, 10);
    assert_eq!(c.advance(1_005).frame_ms, 5);
    assert_eq!(c.advance(990).frame_ms, 33_323, "5−15=−10 ⇒ 33333−10");
    assert_eq!(c.t_abs_ms(), 33_323);
}

/// 非循环序列：达区间长后钳尾停活；帧钟回拨把时间推回区间内则清停活。
#[test]
fn seqclock_non_looping_clamps_and_holds() {
    let mut c = SeqClock::reset(span(0, 667, false), 0);
    assert!(!c.ended());
    assert_eq!(c.advance(0), sample(0, 0, false));
    assert_eq!(c.advance(300).frame_ms, 300);
    assert_eq!(c.advance(700), sample(400, 667, true));
    assert!(c.ended());
    assert_eq!(
        c.advance(5_000),
        sample(4_300, 667, true),
        "停活后恒钳区间长"
    );
    assert_eq!(
        c.advance(400),
        sample(-4_600, 0, false),
        "667−4600=−3933 ⇒ 未命界、清停活、钳 0"
    );
}

/// 跨段键不经过（时刻域，E-0302 事实④「序列区间外的键结构性不可达」）：帧钟长跑
/// 下每序列时间恒落 SEQS[0] 区间内。
#[test]
fn seqclock_time_domain_never_leaves_seq0() {
    for s in [
        span(0, 33_333, true),
        span(95_333, 128_667, true),
        span(0, 667, false),
    ] {
        let mut c = SeqClock::reset(s, 0);
        let mut reached_end = false;
        for now in (0..300_000).step_by(7) {
            let x = c.advance(now);
            assert!(x.t_abs_ms >= i64::from(s.start_ms), "now={now}");
            let hi = if s.looping {
                i64::from(s.end_ms)
            } else {
                i64::from(s.end_ms) + 1
            };
            assert!(x.t_abs_ms < hi, "now={now} t_abs={}", x.t_abs_ms);
            reached_end |= x.t_abs_ms == i64::from(s.end_ms);
        }
        assert_eq!(reached_end, !s.looping, "循环永不达终点；非循环钳在终点");
    }
}

// ─────────────────────────
// WARP 接线
// ─────────────────────────

const SIZE: u32 = 16;
const CLEAR: wgpu::Color = wgpu::Color {
    r: 0.2,
    g: 0.4,
    b: 0.6,
    a: 1.0,
};
const CLEAR_PX: [u8; 4] = [51, 102, 153, 255];
const MODEL_PX: [u8; 4] = [200, 0, 0, 255];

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
            eprintln!("SKIP_ENV: anima_seqclock_e0302 WARP 测试空转绿——适配器不可得（{e:?}）");
            None
        }
    }
}

/// 合成四边形模型：1 骨（KGTR 位移 X 0→150 线性，键在 `keys`）×1 geoset 全覆盖
/// 四边形（GNDX 全 0）×1 序列 `seq`（循环）。
fn quad_model(seq: (u32, u32), keys: (u32, u32)) -> MdlxModel {
    let mut m = MdlxModel::default();
    m.sequences.push(Sequence {
        name: "Stand".into(),
        interval: seq,
        move_speed: 0.0,
        non_looping: 0,
        rarity: 0.0,
        sync_point: 0,
        extent: 0.0,
        bounds_min: [0.0; 3],
        bounds_max: [0.0; 3],
    });
    m.textures.push(Texture {
        replaceable: 0,
        path: "Textures\\X.blp".into(),
        flags: 3,
    });
    let key = |time: u32, x: f32| KeyFrameF32 {
        time,
        values: vec![x, 0.0, 0.0],
        tangents: vec![],
    };
    m.bones.push(BoneNode {
        node: GenObject {
            name: "Bone_root".into(),
            object_id: 0,
            parent_id: 0xffff_ffff,
            flags: 0,
            translation: Some(KeyTrackF32 {
                line_type: 1,
                global_seq_id: 0xffff_ffff,
                frames: vec![key(keys.0, 0.0), key(keys.1, 150.0)],
            }),
            rotation: None,
            scale: None,
        },
        tail: [0xffff_ffff; 2],
    });
    let mut gs = Geoset::default();
    gs.positions = vec![
        [-100.0, 0.0, -100.0],
        [100.0, 0.0, -100.0],
        [100.0, 0.0, 100.0],
        [-100.0, 0.0, 100.0],
    ];
    gs.indices = vec![0, 1, 2, 0, 2, 3];
    gs.primitive_types = vec![4];
    gs.primitive_counts = vec![6];
    gs.matrix_indices = vec![0; 4];
    gs.matrix_group_counts = vec![1];
    gs.matrix_nodes = vec![0];
    gs.uv_sets
        .push(vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
    m.geosets.push(gs);
    m.materials.push(Material {
        priority: 0,
        flags1: 0,
        layers: vec![MaterialLayer {
            filter_mode: 0,
            shading_flags: 0,
            texture_id: 0,
            uv_slot: 0,
            alpha_u32: 0,
            alpha_f32: 1.0,
            flipbook: None,
            alpha_track: None,
        }],
    });
    m
}

/// 清屏→模型绘制→回读（去行填充）。
fn draw(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Model3dRenderer,
    view: &wgpu::TextureView,
    depth: &wgpu::TextureView,
) -> Vec<u8> {
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("e0302-enc"),
    });
    {
        let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("e0302-clear"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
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
    renderer.render(&mut encoder, view, depth);
    let padded = (SIZE * 4).next_multiple_of(256);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("e0302-readback"),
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
    let mut out = Vec::with_capacity((SIZE * 4 * SIZE) as usize);
    for row in 0..SIZE as usize {
        let start = row * padded as usize;
        out.extend_from_slice(&data[start..start + SIZE as usize * 4]);
    }
    drop(data);
    readback.unmap();
    out
}

struct Rig {
    device: wgpu::Device,
    queue: wgpu::Queue,
    _target: wgpu::Texture,
    view: wgpu::TextureView,
    depth: wgpu::TextureView,
}

fn rig() -> Option<Rig> {
    let (device, queue) = warp_device()?;
    let extent = wgpu::Extent3d {
        width: SIZE,
        height: SIZE,
        depth_or_array_layers: 1,
    };
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("e0302-target"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let depth = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("e0302-depth"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth24Plus,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let depth_view = depth.create_view(&wgpu::TextureViewDescriptor::default());
    Some(Rig {
        device,
        queue,
        _target: target,
        view,
        depth: depth_view,
    })
}

fn renderer(rig: &Rig, model: &MdlxModel) -> Model3dRenderer {
    let mesh = ModelMesh::build(model);
    let camera = SceneCamera {
        eye: [0.0, -120.0, 0.0],
        at: [0.0, 0.0, 0.0],
        fov: 0.9,
        near: 1.0,
        far: 35000.0,
    };
    let textures = [TexturePayload {
        width: 2,
        height: 2,
        rgba: vec![200u8, 0, 0, 255].repeat(4),
    }];
    let n = mesh.vertices.len();
    let vertex_nodes = VertexNodeMap {
        node_of_vertex: vec![0; n],
        multi_group_vertices: 0,
        group_of_vertex: vec![0; n],
        geoset_of_vertex: vec![0; n],
        palette_members: vec![vec![vec![0]]],
    };
    let skeleton = Skeleton::build(model);
    Model3dRenderer::with_menu_skeleton(
        &rig.device,
        &rig.queue,
        wgpu::TextureFormat::Rgba8Unorm,
        &mesh,
        &camera,
        &textures,
        Some(skeleton),
        vertex_nodes,
    )
}

/// 区间起点=0（菜单背景语料形）：同帧时刻新旧入口帧字节逐位相同；动画随帧内
/// 时间流动（X 位移过画面可见）。
#[test]
fn warp_in_sequence_entry_equals_legacy_when_start_zero() {
    let Some(rig) = rig() else {
        return;
    };
    let model = quad_model((0, 2000), (0, 2000));
    assert_eq!(
        ModelMesh::build(&model).geoset_alpha.sequence_span(0),
        Some(span(0, 2000, true))
    );
    let mut r = renderer(&rig, &model);
    assert!(r.has_skeleton());
    assert_eq!(r.sequence_span(), Some(span(0, 2000, true)));
    let mut frames = Vec::new();
    for f in [0.0f32, 500.0, 1000.0, 1500.0] {
        let mut clock = SeqClock::reset(span(0, 2000, true), 0);
        let x = clock.advance(f as i64);
        assert_eq!(x.frame_ms as f32, f);
        r.render_animated_in_sequence(x.frame_ms, &[]);
        let a = draw(&rig.device, &rig.queue, &r, &rig.view, &rig.depth);
        r.render_animated(f);
        let b = draw(&rig.device, &rig.queue, &r, &rig.view, &rig.depth);
        assert_eq!(a, b, "帧内时间 {f}：新旧入口帧字节逐位相同");
        frames.push(a);
    }
    assert_eq!(
        frames[0],
        MODEL_PX.repeat((SIZE * SIZE) as usize),
        "X=0 全覆盖"
    );
    assert_ne!(frames[0], frames[1], "动画随帧内时间流动");
    assert_ne!(frames[1], frames[2]);
}

/// 区间起点≠0：新入口 frame=500 ⇒ 求值时刻 1000+500=1500（＝旧入口在 t=1500 的
/// 帧），≠旧入口在裸 t=500 的帧（区间前＝首键值保持）。
#[test]
fn warp_in_sequence_entry_adds_interval_start() {
    let Some(rig) = rig() else {
        return;
    };
    let model = quad_model((1000, 3000), (1000, 3000));
    assert_eq!(Skeleton::build(&model).period_ms, 2000, "对局承载不变");
    let mut r = renderer(&rig, &model);
    assert_eq!(r.sequence_span(), Some(span(1000, 3000, true)));
    r.render_animated_in_sequence(500, &[]);
    let new = draw(&rig.device, &rig.queue, &r, &rig.view, &rig.depth);
    r.render_animated(1500.0);
    let legacy_1500 = draw(&rig.device, &rig.queue, &r, &rig.view, &rig.depth);
    r.render_animated(500.0);
    let legacy_500 = draw(&rig.device, &rig.queue, &r, &rig.view, &rig.depth);
    assert_eq!(new, legacy_1500, "新入口=旧入口在「区间起点＋帧内时间」处");
    assert_ne!(new, legacy_500, "≠旧入口在裸帧内时间处");
    assert_eq!(
        legacy_500,
        MODEL_PX.repeat((SIZE * SIZE) as usize),
        "裸 t=500＝区间前首键值保持（全覆盖）"
    );
    let clear_cols = new
        .chunks(SIZE as usize * 4)
        .map(|row| row.chunks(4).filter(|px| *px == CLEAR_PX).count())
        .collect::<Vec<_>>();
    assert!(
        clear_cols.iter().all(|&c| c > 0 && c < SIZE as usize),
        "X=75 右移后左侧露出清屏色：{clear_cols:?}"
    );
}

// ─────────────────────────
// 语料锚
// ─────────────────────────

/// (archive, inner, bytes, 序列数, SEQS[0] 名, 区间, 循环, 现行 period_ms)
type ModelRow<'a> = (
    &'a str,
    &'a str,
    usize,
    usize,
    &'a str,
    (u32, u32),
    bool,
    u32,
);

const MENU_MODELS: &[ModelRow] = &[
    (
        "war3.mpq",
        "UI\\Glues\\MainMenu\\MainMenu3d\\MainMenu3d.mdx",
        2_142_419,
        4,
        "Stand",
        (0, 16_667),
        true,
        16_667,
    ),
    (
        "War3x.mpq",
        "UI\\Glues\\MainMenu\\MainMenu3D_exp\\MainMenu3D_exp.mdx",
        798_240,
        3,
        "Stand",
        (0, 33_333),
        true,
        33_333,
    ),
    (
        "War3x.mpq",
        "UI\\Glues\\SpriteLayers\\TopLeftPanel.mdx",
        344_228,
        62,
        "Death",
        (0, 667),
        false,
        0,
    ),
    (
        "War3x.mpq",
        "UI\\Glues\\SpriteLayers\\Expansion\\TopLeftPanel-Expansion.mdx",
        360_016,
        62,
        "Death",
        (0, 667),
        false,
        0,
    ),
    (
        "War3x.mpq",
        "UI\\Glues\\SpriteLayers\\TopRightPanel.mdx",
        319_376,
        62,
        "Death",
        (0, 667),
        false,
        0,
    ),
    (
        "War3Patch.mpq",
        "UI\\Glues\\SpriteLayers\\Expansion\\TopRightPanel-Expansion.mdx",
        339_976,
        62,
        "Death",
        (0, 667),
        false,
        0,
    ),
    (
        "war3.mpq",
        "UI\\Glues\\MainMenu\\WarCraftIIILogo\\WarCraftIIILogo.mdx",
        1_820,
        4,
        "Birth",
        (0, 500),
        false,
        55_000,
    ),
    (
        "War3x.mpq",
        "UI\\Glues\\MainMenu\\WarCraftIIILogo_exp\\WarCraftIIILogo_exp.mdx",
        1_820,
        4,
        "Birth",
        (0, 500),
        false,
        55_000,
    ),
];

fn extract(archive: &str, inner: &str, bytes: usize) -> Option<MdlxModel> {
    let path = Path::new(INSTALL).join(archive);
    if !path.exists() {
        eprintln!("skip-with-reason: corpus missing: {}", path.display());
        return None;
    }
    let crypt = CryptTable::new();
    let Ok(mut arch) = Archive::open(&path) else {
        eprintln!("skip-with-reason: {archive} open failed");
        return None;
    };
    let Ok(data) = arch.read_file(&crypt, inner.as_bytes()) else {
        eprintln!("skip-with-reason: {inner} extract failed");
        return None;
    };
    assert_eq!(data.len(), bytes, "{inner} 档内字节数");
    match war3::model::parse(&data) {
        Ok(m) => Some(m),
        Err(e) => {
            eprintln!("skip-with-reason: {inner} parse failed: {e}");
            None
        }
    }
}

/// 菜单 8 模型 SEQS[0]（装载态序列，E-0302 事实①）：名称/区间/循环位；渲染器
/// 钟参数源（`GeosetAlphaTable::sequence_span(0)`）与之同值；对局承载
/// `Skeleton::period_ms` 不变锚。
#[test]
fn corpus_menu_models_seqs0_anchor() {
    for &(archive, inner, bytes, seqs, name, interval, looping, period) in MENU_MODELS {
        let Some(m) = extract(archive, inner, bytes) else {
            continue;
        };
        let tag = format!("{archive}!{inner}");
        assert_eq!(m.sequences.len(), seqs, "序列数 {tag}");
        assert_eq!(m.sequences[0].name, name, "SEQS[0] 名 {tag}");
        assert_eq!(m.sequences[0].interval, interval, "SEQS[0] 区间 {tag}");
        assert_eq!(
            m.sequences[0].non_looping == 0,
            looping,
            "SEQS[0] 循环位 {tag}"
        );
        let s = SequenceSpan::from_sequence(&m.sequences[0]);
        assert_eq!(s, span(interval.0, interval.1, looping));
        assert_eq!(
            ModelMesh::build(&m).geoset_alpha.sequence_span(0),
            Some(s),
            "钟参数源 {tag}"
        );
        assert_eq!(
            Skeleton::build(&m).period_ms,
            period,
            "对局承载 period_ms {tag}"
        );
        // 装载态：首帧 dt=0，帧内时间 0。
        let mut c = SeqClock::reset(s, 0);
        assert_eq!(c.advance(0).t_abs_ms, i64::from(interval.0), "装载态 {tag}");
    }
}

/// 菜单背景 `_exp`（War3x.mpq；798,240 B——E-0276 探针锚）：帧钟 300s 下相机轨采样
/// 恒在 Stand 键值包络内（KCTR/KTTR Stand 段仅 1333ms 抖动键 0.015）——Stand
/// Alternate 与飞行段键（偏移量级 1e4）不经过。对照：旧路径裸时间 50000ms 落在
/// 飞行段（偏移>1000）。
#[test]
fn corpus_exp_camera_stays_in_stand() {
    let Some(m) = extract(
        "War3x.mpq",
        "UI\\Glues\\MainMenu\\MainMenu3D_exp\\MainMenu3D_exp.mdx",
        798_240,
    ) else {
        return;
    };
    let cam = m.cameras.first().expect("Camera02good");
    let s = SequenceSpan::from_sequence(&m.sequences[0]);
    assert_eq!(s, span(0, 33_333, true));
    let mut clock = SeqClock::reset(s, 0);
    let mut max_off = 0.0f32;
    let mut frames = 0usize;
    for step in 0..(300_000 / 16) {
        let x = clock.advance(step * 16);
        assert!((0..33_333).contains(&x.t_abs_ms));
        let (c, _) = SceneCamera::animated_from(cam, x.t_abs_ms as f32);
        for i in 0..3 {
            max_off = max_off.max((c.eye[i] - cam.position[i]).abs());
        }
        frames += 1;
    }
    assert_eq!(frames, 18_750);
    assert!(
        (0.005..=0.02).contains(&max_off),
        "Stand 键值包络（抖动键 0.015）: max_off={max_off}"
    );
    let (gone, _) = SceneCamera::animated_from(cam, 50_000.0);
    assert!(
        (gone.eye[0] - cam.position[0]).abs() > 1000.0,
        "旧路径裸时间 50000ms 离开 Stand（飞行段键）"
    );
}

// ─────────────────────────
// E-0302 未决④语料约束（e0302.md 消费注记「不落」一节数字的锚；普查 2026-11-26）
// ─────────────────────────

/// 普查节点集＝BONE＋HELP 两节的 gen 核（普查脚本同集）。
fn bone_helper_nodes(m: &MdlxModel) -> Vec<&GenObject> {
    m.bones
        .iter()
        .map(|b| &b.node)
        .chain(m.helpers.iter())
        .collect()
}

/// 闭区间 `[s0,e0]` 内是否至少一键。
fn has_key_in(k: &KeyTrackF32, s0: u32, e0: u32) -> bool {
    k.frames.iter().any(|f| f.time >= s0 && f.time <= e0)
}

/// 非全局轨在闭区间内的 (无键轨数, 有键轨数)。
fn count_non_global(
    nodes: &[&GenObject],
    pick: fn(&GenObject) -> &Option<KeyTrackF32>,
    s0: u32,
    e0: u32,
) -> (usize, usize) {
    let (mut empty, mut inside) = (0usize, 0usize);
    for n in nodes {
        if let Some(k) = pick(n) {
            if k.global_seq_id != 0xffff_ffff {
                continue;
            }
            if has_key_in(k, s0, e0) {
                inside += 1;
            } else {
                empty += 1;
            }
        }
    }
    (empty, inside)
}

/// 未决④约束一：菜单角层两生效模型 SEQS[0]=Death [0,667] 内**无键**的非全局节点轨
/// （KGTR／KGRT；首键严格晚于区间终点）远多于有键轨——「区间内无键→取缺省」读法
/// 在这些轨上生效，可见后果见下一测。
#[test]
fn corpus_unresolved4_corner_out_of_span_track_counts() {
    // (archive, inner, bytes, 名, KGTR(无键,有键), KGRT(无键,有键))
    const ROWS: &[(&str, &str, usize, &str, (usize, usize), (usize, usize))] = &[
        (
            "War3x.mpq",
            "UI\\Glues\\SpriteLayers\\Expansion\\TopLeftPanel-Expansion.mdx",
            360_016,
            "TopLeft",
            (15, 7),
            (66, 4),
        ),
        (
            "War3Patch.mpq",
            "UI\\Glues\\SpriteLayers\\Expansion\\TopRightPanel-Expansion.mdx",
            339_976,
            "TopRight",
            (10, 7),
            (51, 0),
        ),
    ];
    for &(archive, inner, bytes, name, kgtr, kgrt) in ROWS {
        let Some(m) = extract(archive, inner, bytes) else {
            continue;
        };
        assert_eq!(m.sequences[0].interval, (0, 667), "{name} Death [0,667)");
        let nodes = bone_helper_nodes(&m);
        assert_eq!(
            count_non_global(&nodes, |n| &n.translation, 0, 667),
            kgtr,
            "{name} KGTR (区间内无键, 有键)"
        );
        assert_eq!(
            count_non_global(&nodes, |n| &n.rotation, 0, 667),
            kgrt,
            "{name} KGRT (区间内无键, 有键)"
        );
    }
}

/// 把 SEQS[0] 闭区间内无键的非全局轨整条摘除＝「区间内无键→取缺省（位移 0／恒等）」
/// 读法的等价模型（骨/助手/光源/挂点四节）。
fn strip_out_of_span_tracks(mut m: MdlxModel) -> MdlxModel {
    let (s0, e0) = m.sequences[0].interval;
    let fix = |k: &mut Option<KeyTrackF32>| {
        if let Some(t) = k {
            if t.global_seq_id == 0xffff_ffff && !has_key_in(t, s0, e0) {
                *k = None;
            }
        }
    };
    let fix_node = |n: &mut GenObject| {
        fix(&mut n.translation);
        fix(&mut n.rotation);
        fix(&mut n.scale);
    };
    for b in &mut m.bones {
        fix_node(&mut b.node);
    }
    for h in &mut m.helpers {
        fix_node(h);
    }
    for l in &mut m.lights {
        fix_node(&mut l.node);
    }
    for a in &mut m.attachments {
        fix_node(&mut a.node);
    }
    m
}

/// CPU 蒙皮（与 `Model3dRenderer::animate` 同源：逐几何集调色板带→逐顶点直索引）。
fn skinned(mesh: &ModelMesh, vn: &VertexNodeMap, world: &[war3::render::Xform]) -> Vec<[f32; 3]> {
    let palette: Vec<Vec<war3::render::anima::PaletteEntry>> = vn
        .palette_members
        .iter()
        .map(|band| build_palette_band(band, world))
        .collect();
    mesh.vertices
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let e = vn
                .geoset_of_vertex
                .get(i)
                .and_then(|&s| palette.get(s))
                .and_then(|band| {
                    vn.group_of_vertex
                        .get(i)
                        .and_then(|&g| band.get(g as usize))
                });
            match e {
                Some(e) => palette_transform_vertex(e, [v[0], v[1], v[2]]),
                None => [v[0], v[1], v[2]],
            }
        })
        .collect()
}

/// 未决④约束二（2026-11-27 第 58 轮刀①后改写，原名
/// `corpus_unresolved4_default_reading_displaces_visible_parts`）：第 55 轮登记的「把区间内无键的节点轨按
/// 『取缺省』处理 ⇒ 可见部件顶点位移 0.22（TopLeft）／1.67（TopRight）」不是面板位移——是旧产品把齿轮骨
/// Death 内无键的 KGRT 首键 (0,0,0,1) 按 wxyz 读成绕 z 180° 的指纹（E-0302 事实⑨＋第 57 轮语料对合 (a)）。
/// 四元数按 (x,y,z,w) 读后，旧整轨读法在首帧可见件上与「取缺省」读法逐位一致。
#[test]
fn corpus_unresolved4_default_reading_equals_whole_track_at_first_frame() {
    // (archive, inner, bytes, 名, 可见部件数)
    const ROWS: &[(&str, &str, usize, &str, usize)] = &[
        (
            "War3x.mpq",
            "UI\\Glues\\SpriteLayers\\Expansion\\TopLeftPanel-Expansion.mdx",
            360_016,
            "TopLeft",
            7,
        ),
        (
            "War3Patch.mpq",
            "UI\\Glues\\SpriteLayers\\Expansion\\TopRightPanel-Expansion.mdx",
            339_976,
            "TopRight",
            11,
        ),
    ];
    for &(archive, inner, bytes, name, visible_n) in ROWS {
        let Some(m) = extract(archive, inner, bytes) else {
            continue;
        };
        let mesh = ModelMesh::build(&m);
        let visible: Vec<usize> = (0..mesh.parts.len())
            .filter(|&i| mesh.geoset_alpha.visible(i, 0, 0, &[]))
            .collect();
        assert_eq!(visible.len(), visible_n, "{name} 首帧可见件数");
        let sk_cur = Skeleton::build(&m);
        let vn_cur = resolve_vertex_nodes(&m, &sk_cur).expect("组链（现行）");
        let m2 = strip_out_of_span_tracks(m);
        let sk_new = Skeleton::build(&m2);
        let vn_new = resolve_vertex_nodes(&m2, &sk_new).expect("组链（缺省读法）");
        let cur = skinned(&mesh, &vn_cur, &sk_cur.evaluate(0.0));
        let dflt = skinned(&mesh, &vn_new, &sk_new.evaluate(0.0));
        let mut per_geoset: std::collections::BTreeMap<usize, f32> = Default::default();
        for (&g, (a, b)) in vn_cur
            .geoset_of_vertex
            .iter()
            .zip(cur.iter().zip(dflt.iter()))
        {
            let d = ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
            let e = per_geoset.entry(g).or_insert(0.0);
            *e = e.max(d);
        }
        let mut max = 0.0f32;
        for pi in &visible {
            if let Some(&d) = per_geoset.get(&(mesh.part_geoset[*pi] as usize)) {
                max = max.max(d);
            }
        }
        println!("{name}: Death 首帧可见件「整轨读法」对「区间内无键→取缺省」读法的顶点位移 max={max:.7}");
        assert!(
            max < 1e-6,
            "{name}: 可见部件位移 {max:.7}——两读法在首帧可见件上应逐位一致（齿轮骨恒等首键不再被读成绕 z 180°）"
        );
    }
}

/// 未决④约束三：菜单背景 `_exp` 的 Stand [0,33333] 内节点轨全非空、端点键（33333）值
/// 同前一内键——三读法在背景上取值相同（不落不影响菜单背景姿态）。
#[test]
fn corpus_unresolved4_exp_node_tracks_full_in_stand() {
    let Some(m) = extract(
        "War3x.mpq",
        "UI\\Glues\\MainMenu\\MainMenu3D_exp\\MainMenu3D_exp.mdx",
        798_240,
    ) else {
        return;
    };
    assert_eq!(m.sequences[0].interval, (0, 33_333));
    let nodes = bone_helper_nodes(&m);
    let picks: &[(&str, fn(&GenObject) -> &Option<KeyTrackF32>)] = &[
        ("KGTR", |n| &n.translation),
        ("KGRT", |n| &n.rotation),
        ("KGSC", |n| &n.scale),
    ];
    for (kind, pick) in picks {
        let tracks: Vec<&KeyTrackF32> = nodes.iter().filter_map(|n| pick(n).as_ref()).collect();
        let expected: (&str, usize) = match *kind {
            "KGTR" => ("KGTR", 103),
            "KGRT" => ("KGRT", 157),
            _ => ("KGSC", 6),
        };
        assert_eq!((*kind, tracks.len()), expected, "轨数（普查 2026-11-26）");
        let mut end_key_tracks = 0usize;
        for k in &tracks {
            assert!(
                has_key_in(k, 0, 33_333),
                "{kind} 轨在 Stand 闭区间内零键（语料变了？）"
            );
            if let Some(i) = k.frames.iter().position(|f| f.time == 33_333) {
                if i > 0 {
                    end_key_tracks += 1;
                    let (a, b) = (&k.frames[i - 1].values, &k.frames[i].values);
                    for c in 0..a.len().min(b.len()) {
                        assert!((a[c] - b[c]).abs() < 1e-6, "{kind} 端点键值异于前一内键");
                    }
                }
            }
        }
        assert_eq!(end_key_tracks, if *kind == "KGSC" { 0 } else { 1 });
    }
}
