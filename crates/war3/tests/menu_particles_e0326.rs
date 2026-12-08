//! E-0322 契约 C1–C5 消费验收：`CParticleEmitter2` / `CPlaneParticleEmitter`（PRE2）模拟与 GPU 渲染。
//!
//! 证据来源：`docs/evidence/e0322.md`、零桥探针 `evidence/parsers/probe_e0322_pre2_particles.py`（80/80 PASS）、
//! 摘要 `evidence/summaries/e0322-pre2-particles.txt`（双跑同 sha256 `e72e7ed4…88a806`）。
//!
//! 验收覆盖：
//! - C1：`Particle2FilterMode` 5 档映射与状态旗、`PRE2` 171B 解码（width=floats8[6], length=floats8[7], RGB 序）。
//! - C2：61 词 Storm PRNG 位级 oracle（seed=0x12345678 四步精确匹配）、零步门 `2^-22`、`dt` 上限 `0.5s`、
//!   节点矩阵右乘 `R_z(+π/2)`、LineEmitter `longitude=0`、重力积分与 Squirt 上升沿突发门。
//! - C3：双生命段 `u=u_raw*0.99+0.005` 颜色/缩放/正反向 UV 重复、`SortPrimitivesFarZ` 远→近顺序、
//!   Billboard / XYQuad / Tail 三类四边形在 `Face::Back` 剔除下均为正面 CCW。
//! - C4/C5：真实 `MainMenu3d_exp.mdx` 33 发射器全量解析与 BLP 贴图解码零失败、5 秒稳态存活粒子与网格发射、
//!   以及 WARP 离屏 GPU 实测（含三类四边形光栅化与主菜单开关粒子像素差——覆盖雪带与水面雾带）。

mod common;

use std::path::Path;

use war3::model::{
    GenObject, KeyFrameF32, KeyTrackF32, MdlxModel, ParticleEmitter2, Sequence, Texture,
};
use war3::mpq::chain::ArchiveChain;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::anima::{resolve_vertex_nodes, Facing, Skeleton, IDENTITY};
use war3::render::model3d::{
    look_at_d3d_z_up, ndc_z_unit_range, perspective_e0295, Model3dRenderer, ModelMesh, SceneCamera,
    TexturePayload,
};
use war3::render::model_shading::SceneFog;
use war3::render::particle2::{
    Particle2Desc, Particle2Emitter, Particle2FilterMode, Particle2HeadOrTail, Particle2Segment,
    Particle2System, StormRng, DT_CAP_SECS, EPS_2_NEG_22, PRE2_FLAG_LINE_EMITTER,
    PRE2_FLAG_SORT_PRIMITIVES_FAR_Z, PRE2_FLAG_UNFOGGED, PRE2_FLAG_UNSHADED, PRE2_FLAG_XY_QUAD,
    RNG_TABLE_E0322,
};
use war3::render::wgpu;
use war3::render::SeqClock;

use war3::glue::evtrt::{ActionEvent, EventRuntime};
use war3::menuflow::window::BackgroundParticlesPref;
use war3::prefs::{particles_scale, PARTICLES_PREF_ID, PARTICLE_DENSITY_UNAPPLIED_INIT};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn mpq_file(archive: &str, inner: &str, bytes: usize, sha16: &str) -> Option<Vec<u8>> {
    let path = Path::new(INSTALL).join(archive);
    if !path.exists() {
        eprintln!("skip-with-reason: corpus missing: {}", path.display());
        return None;
    }
    let crypt = CryptTable::new();
    let mut arch = Archive::open(&path).unwrap_or_else(|e| panic!("{archive} open {e:?}"));
    let data = arch
        .read_file(&crypt, inner.as_bytes())
        .unwrap_or_else(|e| panic!("{archive}!{inner} extract {e:?}"));
    assert_eq!(data.len(), bytes, "{archive}!{inner} 档内字节数");
    assert!(
        hex(&common::sha256(&data)).starts_with(sha16),
        "{archive}!{inner} SHA-256 前 16 位"
    );
    Some(data)
}

fn menu_model() -> Option<MdlxModel> {
    let data = mpq_file(
        "War3x.mpq",
        "UI\\Glues\\MainMenu\\MainMenu3d_exp\\MainMenu3d_exp.mdx",
        798_240,
        "d974d4863220d6ef",
    )?;
    Some(war3::model::parse(&data).expect("MainMenu3d_exp parse"))
}

fn dummy_emitter_raw(flags: u32, head_or_tail: u32) -> ParticleEmitter2 {
    ParticleEmitter2 {
        node: GenObject {
            name: "TestEmitter".into(),
            object_id: 0,
            parent_id: 0xffff_ffff,
            flags,
            translation: None,
            rotation: None,
            scale: None,
        },
        floats8: [
            100.0, // speed
            0.0,   // variation
            0.0,   // latitude_deg
            0.0,   // gravity
            2.0,   // lifespan
            10.0,  // emission_rate
            20.0,  // width
            40.0,  // length
        ],
        dwords4: [
            0,            // filter_mode: Blend
            1,            // rows
            1,            // cols
            head_or_tail, // 0=Head, 1=Tail, 2=Both
        ],
        floats11: [
            1.0, // tail_length
            0.5, // mid_time
            1.0, 0.5, 0.25, // seg0 RGB
            0.5, 1.0, 0.5, // seg1 RGB
            0.25, 0.5, 1.0, // seg2 RGB
        ],
        bytes3: [255, 200, 0],
        floats3: [10.0, 20.0, 30.0],
        dwords12: [0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1],
        dwords4b: [0, 0, 0, 0],
        variation: None,
        latitude: None,
        emission_rate: None,
        gravity: None,
        length: None,
        speed: None,
        width: None,
        visibility: None,
    }
}

fn dummy_model_with_emitter(e: ParticleEmitter2) -> MdlxModel {
    let mut m = MdlxModel::default();
    m.sequences.push(Sequence {
        name: "Stand".into(),
        interval: (0, 10_000),
        move_speed: 0.0,
        non_looping: 0,
        rarity: 0.0,
        sync_point: 0,
        extent: 100.0,
        bounds_min: [-100.0; 3],
        bounds_max: [100.0; 3],
    });
    m.textures.push(Texture {
        replaceable: 0,
        path: "Textures\\White.blp".into(),
        flags: 0,
    });
    m.pivots.push([0.0, 0.0, 0.0]);
    m.particle_emitters2.push(e);
    m
}

// ═════════════════════════
// C2: 61 词 Storm PRNG 位级对拍
// ═════════════════════════

#[test]
fn storm_rng_bit_exact_oracle_e0322() {
    // 244B 静态表 sha256 与探针 Section G 逐位一致。
    let mut raw = Vec::with_capacity(RNG_TABLE_E0322.len() * 4);
    for &w in &RNG_TABLE_E0322 {
        raw.extend_from_slice(&w.to_le_bytes());
    }
    assert_eq!(
        hex(&common::sha256(&raw)),
        "6f63efe3b2f5671f17cdaf261b0696182ded0927e787a30ab2da6e2ca1e67eed",
        "0x6f964e48 61 词静态表 sha256"
    );

    let mut rng = StormRng::new(0x1234_5678);
    assert_eq!(rng.idx_packed, 0x7c74_6084, "0x6f1ae7e0 init_idx");
    let got = [
        rng.next_u32(),
        rng.next_u32(),
        rng.next_u32(),
        rng.next_u32(),
    ];
    assert_eq!(
        got,
        [0x28ea_c7b8, 0xccbc_2deb, 0x2889_ad69, 0x0e71_8081],
        "0x6f199400 四步参考序列"
    );

    for _ in 0..1000 {
        let r01 = rng.rand01();
        assert!((0.0..1.0).contains(&r01), "rand01 越界: {r01}");
        let rm1 = rng.rand_m1_p1();
        assert!((-1.0..=1.0).contains(&rm1), "rand_m1_p1 越界: {rm1}");
    }
}

// ═════════════════════════
// C1: FilterMode 与 171B 字段解码
// ═════════════════════════

#[test]
fn filter_mode_and_field_mapping_e0322() {
    let expected = [
        (0, Particle2FilterMode::Blend, 2, 0x8, false, true),
        (1, Particle2FilterMode::Additive, 3, 0xa, false, false),
        (2, Particle2FilterMode::Modulate, 4, 0xa, false, false),
        (3, Particle2FilterMode::Modulate2x, 5, 0xa, false, false),
        (4, Particle2FilterMode::AlphaKey, 1, 0x0, true, true),
    ];
    for (raw, mode, dev_blend, sflags, dw, fog) in expected {
        let m = Particle2FilterMode::from_raw(raw);
        assert_eq!(m, mode);
        assert_eq!(m.device_blend_mode(), dev_blend);
        assert_eq!(m.state_flags(), sflags);
        assert_eq!(m.depth_write(), dw);
        assert_eq!(m.fog_allowed(), fog);
    }

    let raw = dummy_emitter_raw(
        PRE2_FLAG_UNSHADED | PRE2_FLAG_SORT_PRIMITIVES_FAR_Z | PRE2_FLAG_UNFOGGED,
        2,
    );
    let model = dummy_model_with_emitter(raw);
    let mut paths = Vec::new();
    let desc = Particle2Desc::from_model_emitter(&model.particle_emitters2[0], &model, &mut paths);
    assert_eq!(desc.width, 20.0, "floats8[6] = width (+0x150)");
    assert_eq!(desc.length, 40.0, "floats8[7] = length (+0x134)");
    assert_eq!(desc.head_or_tail, Particle2HeadOrTail::Both);
    assert!(desc.unshaded && desc.sort_far_z && desc.unfogged);
    assert!(!desc.receives_fog(), "Unfogged 位应关闭雾");
    // 文件域 segmentColor 为 RGB 序 → c0 = (255, 127, 63, 255)
    assert_eq!(desc.segments[0].color_start, [255, 127, 63, 255]);
    assert_eq!(desc.segments[1].color_end, [63, 127, 255, 0]);
    assert_eq!(desc.texture_slot, Some(0));
    assert_eq!(paths, vec!["Textures\\White.blp"]);
}

// ═════════════════════════
// C3: 双生命段插值（0x6f1a1040）
// ═════════════════════════

#[test]
fn segment_interpolation_and_uv_repeat_e0322() {
    // 正向 UV (0..=3) × repeat=2
    let seg_fwd = Particle2Segment::new(
        0.0,
        2.0,
        2,
        [0, 100, 200, 255],
        [200, 100, 0, 55],
        10.0,
        30.0,
        (0, 3),
        (3, 0),
    );
    // age=0 => u = 0*0.99 + 0.005 = 0.005
    let s0 = seg_fwd.eval(0.0);
    assert!((s0.scale - (10.0 + 20.0 * 0.005)).abs() < 1e-5);
    assert_eq!(s0.rgba, [1, 100, 199, 254]);
    assert_eq!(s0.head_cell, 0);
    assert_eq!(s0.tail_cell, 3);

    // age=1.0 => u = 0.5*0.99 + 0.005 = 0.5 => repeat=2 => u_uv = 0.0 => cell 回到起点
    let s_mid = seg_fwd.eval(1.0);
    assert!((s_mid.scale - 20.0).abs() < 1e-5);
    assert_eq!(s_mid.rgba, [100, 100, 100, 155]);
    assert_eq!(s_mid.head_cell, 0, "repeat=2 半程应回绕到起格");
    assert_eq!(s_mid.tail_cell, 3, "反向段 repeat=2 半程应回绕到起格 3");

    // 单次无重复：age=1.999 逼近尾格
    let seg_once = Particle2Segment::new(0.0, 2.0, 1, [255; 4], [255; 4], 1.0, 1.0, (0, 3), (3, 0));
    let s_end = seg_once.eval(2.0);
    assert_eq!(s_end.head_cell, 3);
    assert_eq!(s_end.tail_cell, 0);
}

// ═════════════════════════
// C2: 模拟门、+90° Z 变换、重力与 Squirt
// ═════════════════════════

#[test]
fn plane_emitter_gates_rz90_gravity_and_squirt_e0322() {
    // 1. 零步门 |dt| < 2^-22 与 +90° Z 旋转（length=100, width=0 => 局部 X 映射到世界 +Y）
    let mut raw = dummy_emitter_raw(PRE2_FLAG_LINE_EMITTER, 0);
    raw.floats8[0] = 0.0; // speed=0
    raw.floats8[3] = 200.0; // gravity=200
    raw.floats8[4] = 4.0; // lifespan=4s
    raw.floats8[5] = 100.0; // emission_rate=100/s
    raw.floats8[6] = 0.0; // width=0
    raw.floats8[7] = 100.0; // length=100
    let model = dummy_model_with_emitter(raw);
    let mut paths = Vec::new();
    let desc = Particle2Desc::from_model_emitter(&model.particle_emitters2[0], &model, &mut paths);
    let mut em = Particle2Emitter::new(desc, 0x1234_5678);
    assert_eq!(em.longitude_rad, 0.0, "LineEmitter longitude=0");

    // |dt| < 2^-22 不发射
    em.step(EPS_2_NEG_22 * 0.5, &IDENTITY, 0.0, &[(0, 10_000)], None);
    assert!(em.particles.is_empty(), "零步门下不应发射");

    // 步进 dt=0.1s（rate=100 => 发射 10 颗；局部 X∈[-50,50], Y=0 经 R_z(+90°) 映到世界 X=0, Y∈[-50,50]）
    em.step(0.1, &IDENTITY, 100.0, &[(0, 10_000)], None);
    assert_eq!(em.particles.len(), 10);
    for p in &em.particles {
        assert!(
            p.pos[0].abs() < 1e-4,
            "R_z(+90°) 应使 world.x≈0，实得 {}",
            p.pos[0]
        );
        assert!(
            p.pos[1].abs() <= 50.0 + 1e-3,
            "world.y 应在 [-50,50]，实得 {}",
            p.pos[1]
        );
        // 重力步：pos.z = -0.5 * 200 * 0.1^2 = -1.0, vel.z = -20.0
        assert!((p.pos[2] - (-1.0)).abs() < 1e-4, "重力位移 -0.5*g*dt^2");
        assert!((p.vel[2] - (-20.0)).abs() < 1e-4, "重力速度 -g*dt");
    }

    // 2. dt 钳位 0.5s：步进 5.0s 只按 DT_CAP_SECS(0.5s) 推进，粒子仍存活（age < 4.0s）
    let prev_z = em.particles[0].pos[2];
    let prev_vz = em.particles[0].vel[2];
    em.step(5.0, &IDENTITY, 5100.0, &[(0, 10_000)], None);
    let expected_z = prev_z + prev_vz * DT_CAP_SECS - 0.5 * 200.0 * DT_CAP_SECS * DT_CAP_SECS;
    assert!(
        (em.particles[0].pos[2] - expected_z).abs() < 1e-3,
        "dt 应钳制到 0.5s"
    );

    // 3. Squirt 上升沿突发门
    let mut sq = dummy_emitter_raw(0, 0);
    sq.dwords4b[1] = 1; // squirt = true
    sq.floats8[5] = 0.0;
    sq.emission_rate = Some(KeyTrackF32 {
        line_type: 0,
        global_seq_id: 0xffff_ffff,
        frames: vec![
            KeyFrameF32 {
                time: 0,
                values: vec![0.0],
                tangents: vec![],
            },
            KeyFrameF32 {
                time: 100,
                values: vec![7.0],
                tangents: vec![],
            },
            KeyFrameF32 {
                time: 200,
                values: vec![7.0],
                tangents: vec![],
            },
        ],
    });
    let sq_model = dummy_model_with_emitter(sq);
    let mut p2 = Vec::new();
    let sq_desc =
        Particle2Desc::from_model_emitter(&sq_model.particle_emitters2[0], &sq_model, &mut p2);
    let mut sq_em = Particle2Emitter::new(sq_desc, 1);
    let sq_seq0 = war3::render::anima::SeqTime {
        seq: 0,
        t_abs: 0,
        global_durs: &[],
        global_times: &[],
    };
    let sq_seq1 = war3::render::anima::SeqTime {
        seq: 0,
        t_abs: 100,
        global_durs: &[],
        global_times: &[],
    };
    let sq_seq2 = war3::render::anima::SeqTime {
        seq: 0,
        t_abs: 200,
        global_durs: &[],
        global_times: &[],
    };
    sq_em.step(0.05, &IDENTITY, 0.0, &[(0, 10_000)], Some(&sq_seq0));
    assert_eq!(sq_em.particles.len(), 0, "t=0 rate=0 不触发 squirt");
    sq_em.step(0.05, &IDENTITY, 100.0, &[(0, 10_000)], Some(&sq_seq1));
    assert_eq!(sq_em.particles.len(), 7, "0→7 上升沿应突发 7 颗");
    sq_em.step(0.05, &IDENTITY, 200.0, &[(0, 10_000)], Some(&sq_seq2));
    assert_eq!(sq_em.particles.len(), 7, "维持 7 不重复触发，也不连续发射");
}

// ═════════════════════════
// C3: SortPrimitivesFarZ + 三类四边形正面绕序验证
// ═════════════════════════

#[test]
fn sort_far_z_and_three_quad_modes_winding_e0322() {
    let cam = SceneCamera {
        eye: [0.0, -300.0, 200.0],
        at: [0.0, 0.0, 0.0],
        fov: 0.78,
        near: 10.0,
        far: 5000.0,
    };
    let view = look_at_d3d_z_up(cam.eye, cam.at);
    let proj = ndc_z_unit_range(&perspective_e0295(
        cam.fov,
        800.0 / 600.0,
        cam.near,
        cam.far,
    ));

    let project_ndc = |p: [f32; 3]| -> [f32; 3] {
        let x = proj[0] * p[0] + proj[4] * p[1] + proj[8] * p[2] + proj[12];
        let y = proj[1] * p[0] + proj[5] * p[1] + proj[9] * p[2] + proj[13];
        let z = proj[2] * p[0] + proj[6] * p[1] + proj[10] * p[2] + proj[14];
        let w = proj[3] * p[0] + proj[7] * p[1] + proj[11] * p[2] + proj[15];
        [x / w, y / w, z / w]
    };

    let signed_area2 = |a: [f32; 3], b: [f32; 3], c: [f32; 3]| -> f32 {
        (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    };

    for (label, flags, hot) in [
        ("Billboard", PRE2_FLAG_SORT_PRIMITIVES_FAR_Z, 0),
        ("XYQuad", PRE2_FLAG_XY_QUAD, 0),
        ("Tail", 0, 1),
    ] {
        let raw = dummy_emitter_raw(flags, hot);
        let model = dummy_model_with_emitter(raw);
        let mut paths = Vec::new();
        let desc =
            Particle2Desc::from_model_emitter(&model.particle_emitters2[0], &model, &mut paths);
        let mut em = Particle2Emitter::new(desc, 42);
        // 放两颗明确远近的粒子（y=+100 更远，y=-100 更近）
        em.particles
            .push(war3::render::particle2::Particle2Instance {
                pos: [0.0, -100.0, 0.0],
                seg_index: 0,
                vel: [30.0, 40.0, 50.0],
                age: 0.2,
            });
        em.particles
            .push(war3::render::particle2::Particle2Instance {
                pos: [0.0, 100.0, 0.0],
                seg_index: 0,
                vel: [30.0, 40.0, 50.0],
                age: 0.2,
            });
        let mut verts = Vec::new();
        let mut indices = Vec::new();
        em.build_mesh(&view, &[], false, &mut verts, &mut indices);
        assert_eq!(verts.len(), 8, "{label} 2 颗粒子 = 8 顶点");
        assert_eq!(indices.len(), 12, "{label} 2 颗粒子 = 12 索引");

        if flags & PRE2_FLAG_SORT_PRIMITIVES_FAR_Z != 0 {
            // 第一颗发射的应是更远者（view_z 更大）
            assert!(
                verts[0].pos[2] > verts[4].pos[2],
                "SortPrimitivesFarZ 应先画更远粒子（z={} > {}）",
                verts[0].pos[2],
                verts[4].pos[2]
            );
        }

        // 每个三角形在 NDC 下均为正有向面积（CCW 正面，不会被 Face::Back 剔除）
        for tri in indices.chunks_exact(3) {
            let a = project_ndc(verts[tri[0] as usize].pos);
            let b = project_ndc(verts[tri[1] as usize].pos);
            let c = project_ndc(verts[tri[2] as usize].pos);
            let area = signed_area2(a, b, c);
            assert!(
                area > 1e-6,
                "{label} 三角形 {:?} NDC 有向面积应 > 0（CCW 正面），实得 {area}",
                tri
            );
        }
    }
}

// ═════════════════════════
// C4/C5: 真实 MainMenu3d_exp.mdx 33 发射器语料 + 稳态 + WARP 离屏像素实测
// ═════════════════════════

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
            eprintln!("SKIP_ENV: menu_particles_e0322 WARP 适配器不可得（{e:?}）");
            None
        }
    }
}

fn readback_rgba(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    tex: &wgpu::Texture,
    width: u32,
    height: u32,
) -> Vec<u8> {
    let bpr = (width * 4).div_ceil(256) * 256;
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("p2-readback"),
        size: u64::from(bpr) * u64::from(height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    enc.copy_texture_to_buffer(
        tex.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buf,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bpr),
                rows_per_image: Some(height),
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(Some(enc.finish()));
    let slice = buf.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    let mapped = slice.get_mapped_range().expect("get_mapped_range");
    let mut out = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height as usize {
        let row = &mapped[y * bpr as usize..y * bpr as usize + (width * 4) as usize];
        out.extend_from_slice(row);
    }
    drop(mapped);
    buf.unmap();
    out
}

fn load_blps_from_install(paths: &[String]) -> Vec<TexturePayload> {
    let gamedir = Path::new(INSTALL);
    let mut chain = ArchiveChain::new();
    for (name, prio) in [
        ("War3.mpq", 0),
        ("War3x.mpq", 1),
        ("War3xLocal.mpq", 2),
        ("War3Patch.mpq", 3),
    ] {
        let p = gamedir.join(name);
        if p.exists() {
            let _ = chain.open_archive(p.to_string_lossy().as_bytes(), prio, 0);
        }
    }
    let mut out = Vec::with_capacity(paths.len());
    for path in paths {
        let opened = chain
            .open_file(path.as_bytes(), 0, gamedir)
            .unwrap_or_else(|e| panic!("open {path} failed: {e:?}"));
        let fid = match opened {
            war3::mpq::chain::OpenedFile::ArchiveHit {
                filerec: Some(fid), ..
            } => fid,
            other => panic!("open {path} unexpected: {other:?}"),
        };
        let real = chain.files[fid].block.as_ref().unwrap().entry.real_size as usize;
        let mut raw = vec![0u8; real];
        let mut done = 0;
        while done < real {
            let n = chain
                .read_file_rec(fid, done as u64, &mut raw[done..])
                .unwrap();
            assert!(n > 0);
            done += n;
        }
        let surface = war3::assetflow::decode_blp_bytes(&raw, 0)
            .unwrap_or_else(|e| panic!("decode_blp {path} failed: {e:?}"));
        let rgba = war3::render::rgba8_payload(&surface.pixels, 0)
            .unwrap_or_else(|e| panic!("rgba8_payload {path} failed: {e:?}"));
        out.push(TexturePayload {
            width: surface.width,
            height: surface.height,
            rgba,
        });
    }
    out
}

#[test]
fn mainmenu3d_exp_33_emitters_corpus_and_steady_state_e0322() {
    let Some(m) = menu_model() else {
        return;
    };
    let mut sys = Particle2System::from_model(&m);
    assert_eq!(sys.emitters.len(), 33, "MainMenu3d_exp PRE2 应有 33 发射器");
    assert!(
        !sys.texture_paths.is_empty(),
        "MainMenu3d_exp 粒子应引用真实 BLP 贴图"
    );
    // 全部粒子贴图均须成功解码
    let p2_tex = load_blps_from_install(&sys.texture_paths);
    assert_eq!(p2_tex.len(), sys.texture_paths.len());

    // 推进 5.0 秒（100×50ms）至稳态
    let sk = Skeleton::build(&m);
    let span = war3::render::SequenceSpan {
        start_ms: m.sequences[0].interval.0,
        end_ms: m.sequences[0].interval.1,
        looping: m.sequences[0].non_looping == 0,
    };
    let mut clock = SeqClock::reset_at_phase_with_globals(span, 0, 0, &m.global_sequences);
    let cam_node = m.cameras.first().expect("MainMenu3d_exp CAMS[0]");
    let mut last_cam = SceneCamera::from_first(cam_node);
    for step in 1..=100i64 {
        let s = clock.advance(step * 50);
        let (c, _) = SceneCamera::animated_from(cam_node, s.t_abs_ms as f32);
        last_cam = c;
        let ctx = war3::render::anima::SeqTime {
            seq: 0,
            t_abs: s.t_abs_ms,
            global_durs: &m.global_sequences,
            global_times: clock.global_times(),
        };
        let world = sk.evaluate_facing(&ctx, &Facing::camera(last_cam.eye, last_cam.at));
        sys.step_all(0.05, s.t_abs_ms as f32, Some(&ctx), |obj_id| {
            let idx = sk.band_ids().binary_search(&obj_id).ok()?;
            world.get(idx).copied()
        });
    }

    let alive = sys.total_alive();
    assert!(alive >= 80, "5 秒稳态存活粒子应充足，实得 {alive}");
    // 按真实 BLP 贴图路径核验四族粒子均已发射存活：
    // - 水面雾（Clouds8x8Fade.blp）：PRE2[1/26/27]
    // - 飘雪（snowflake.blp）：PRE2[29/30]
    // - 塔顶光柱（Blue_Glow2.blp）：PRE2[32]
    // - 浪花（White_64_Foam1.blp / Dust5A.blp）：PRE2[2..25]
    let alive_by_tex = |needle: &str| -> usize {
        sys.emitters
            .iter()
            .filter(|e| {
                e.desc
                    .texture_slot
                    .and_then(|s| sys.texture_paths.get(s))
                    .is_some_and(|p| p.to_ascii_lowercase().contains(needle))
            })
            .map(|e| e.particles.len())
            .sum()
    };
    let fog_alive = alive_by_tex("clouds8x8fade");
    let snow_alive = alive_by_tex("snowflake");
    let rays_alive = alive_by_tex("blue_glow2");
    let splash_alive = alive_by_tex("foam") + alive_by_tex("dust5a");
    assert!(
        fog_alive >= 20,
        "水面雾（Clouds8x8Fade.blp）5 秒存活应≥20，实得 {fog_alive}"
    );
    assert!(
        snow_alive >= 200,
        "飘雪（snowflake.blp）5 秒存活应≥200，实得 {snow_alive}"
    );
    assert!(
        rays_alive >= 5,
        "塔顶光柱（Blue_Glow2.blp）5 秒存活应≥5，实得 {rays_alive}"
    );
    assert!(
        splash_alive >= 10,
        "浪花（Foam/Dust5A）5 秒存活应≥10，实得 {splash_alive}"
    );

    let view = look_at_d3d_z_up(last_cam.eye, last_cam.at);
    let proj = ndc_z_unit_range(&perspective_e0295(
        last_cam.fov,
        800.0 / 600.0,
        last_cam.near,
        last_cam.far,
    ));
    let (verts, indices, batches) = sys.build_frame(&view, &[], false);
    assert!(!verts.is_empty() && !indices.is_empty() && !batches.is_empty());

    // 核验每一族粒子在真实主菜单相机投影后均存在位于 NDC 视锥内且正面 CCW 的可见三角形。
    let project_ndc = |p: [f32; 3]| -> Option<[f32; 3]> {
        let w = proj[3] * p[0] + proj[7] * p[1] + proj[11] * p[2] + proj[15];
        if w <= 1e-4 {
            return None;
        }
        let x = (proj[0] * p[0] + proj[4] * p[1] + proj[8] * p[2] + proj[12]) / w;
        let y = (proj[1] * p[0] + proj[5] * p[1] + proj[9] * p[2] + proj[13]) / w;
        let z = (proj[2] * p[0] + proj[6] * p[1] + proj[10] * p[2] + proj[14]) / w;
        Some([x, y, z])
    };
    let visible_tris = |needle: &str| -> usize {
        let mut count = 0usize;
        for b in &batches {
            let e = &sys.emitters[b.emitter_index];
            let matched = e
                .desc
                .texture_slot
                .and_then(|s| sys.texture_paths.get(s))
                .is_some_and(|p| p.to_ascii_lowercase().contains(needle));
            if !matched {
                continue;
            }
            let slice = &indices[b.index_start as usize..(b.index_start + b.index_count) as usize];
            for tri in slice.chunks_exact(3) {
                let (Some(a), Some(b_), Some(c)) = (
                    project_ndc(verts[tri[0] as usize].pos),
                    project_ndc(verts[tri[1] as usize].pos),
                    project_ndc(verts[tri[2] as usize].pos),
                ) else {
                    continue;
                };
                let area = (b_[0] - a[0]) * (c[1] - a[1]) - (b_[1] - a[1]) * (c[0] - a[0]);
                let in_view = [a, b_, c]
                    .iter()
                    .any(|p| p[0].abs() <= 1.0 && p[1].abs() <= 1.0 && (0.0..=1.0).contains(&p[2]));
                if area > 0.0 && in_view {
                    count += 1;
                }
            }
        }
        count
    };
    assert!(
        visible_tris("clouds8x8fade") > 0,
        "水面雾在主菜单相机视锥内须有正面可见三角形"
    );
    assert!(
        visible_tris("snowflake") > 0,
        "飘雪在主菜单相机视锥内须有正面可见三角形"
    );
    assert!(
        visible_tris("blue_glow2") > 0,
        "塔顶光柱在主菜单相机视锥内须有正面可见三角形"
    );
    assert!(
        visible_tris("foam") + visible_tris("dust5a") > 0,
        "浪花在主菜单相机视锥内须有正面可见三角形"
    );
}

#[test]
fn warp_gpu_mainmenu_particles_visible_pixel_diff_e0322() {
    let Some(m) = menu_model() else {
        return;
    };
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let Some(misc_bytes) = mpq_file(
        "War3Patch.mpq",
        "UI\\MiscData.txt",
        9_954,
        "d097d3cbb4a03719",
    ) else {
        return;
    };
    let fog = SceneFog::from_miscdata(&misc_bytes, "MenuZFog", 1).expect("MenuZFog 第 2 组");

    let mesh = ModelMesh::build_menu(&m);
    let mesh_tex = load_blps_from_install(&mesh.texture_paths);
    let p2_sys = Particle2System::from_model(&m);
    let p2_tex = load_blps_from_install(&p2_sys.texture_paths);
    let sk = Skeleton::build(&m);
    let vn = resolve_vertex_nodes(&m, &sk).expect("resolve_vertex_nodes");
    let cam_node = m.cameras.first().expect("CAMS[0]");
    let init_cam = SceneCamera::from_first(cam_node);

    let (w, h) = (400u32, 300u32);
    let fmt = wgpu::TextureFormat::Rgba8Unorm;
    let render_once = |with_particles: bool| -> (Vec<u8>, usize) {
        let mut r = Model3dRenderer::with_menu_skeleton(
            &device,
            &queue,
            fmt,
            &mesh,
            &init_cam,
            &mesh_tex,
            Some(sk.clone()),
            vn.clone(),
        );
        r.set_queue_bands(true);
        r.set_scene_shading(Some(fog));
        if with_particles {
            r.attach_particles2(p2_sys.clone(), &p2_tex);
        }
        let span = r.sequence_span().expect("SEQS[0]");
        let mut clock = SeqClock::reset_at_phase_with_globals(span, 0, 0, r.global_sequences());
        let mut cur_cam = SceneCamera::from_first(cam_node);
        for step in 1..=100i64 {
            let s = clock.advance(step * 50);
            let (c, _) = SceneCamera::animated_from(cam_node, s.t_abs_ms as f32);
            cur_cam = c;
            r.set_facing(Facing::camera(cur_cam.eye, cur_cam.at));
            r.render_animated_in_sequence(s.frame_ms, clock.global_times());
            if with_particles {
                r.step_particles2_cpu(0.05);
            }
        }
        r.set_camera(&cur_cam, 800.0 / 600.0);
        if with_particles {
            r.upload_particles2();
        }
        let batches = r.particles2_batch_count();

        let color_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("p2-color"),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: fmt,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let depth_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("p2-depth"),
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
        let cv = color_tex.create_view(&wgpu::TextureViewDescriptor::default());
        let dv = depth_tex.create_view(&wgpu::TextureViewDescriptor::default());
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        {
            let _clear = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("clear"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &cv,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        }
        r.render(&mut enc, &cv, &dv);
        queue.submit(Some(enc.finish()));
        (readback_rgba(&device, &queue, &color_tex, w, h), batches)
    };

    let (off_px, off_batches) = render_once(false);
    let (on_px, on_batches) = render_once(true);
    assert_eq!(off_batches, 0);
    assert!(
        on_batches >= 5,
        "稳态应有多个活跃粒子绘制批，实得 {on_batches}"
    );

    let mut total_diff = 0usize;
    let mut upper_diff = 0usize;
    let mut lower_diff = 0usize;
    for y in 0..h as usize {
        for x in 0..w as usize {
            let idx = (y * w as usize + x) * 4;
            let dr = (i32::from(on_px[idx]) - i32::from(off_px[idx])).abs();
            let dg = (i32::from(on_px[idx + 1]) - i32::from(off_px[idx + 1])).abs();
            let db = (i32::from(on_px[idx + 2]) - i32::from(off_px[idx + 2])).abs();
            if dr + dg + db >= 3 {
                total_diff += 1;
                if y < (h as usize) / 2 {
                    upper_diff += 1;
                } else {
                    lower_diff += 1;
                }
            }
        }
    }
    assert!(
        total_diff > 2_000,
        "开启 PRE2 粒子后 400×300 帧应有大面积可见变化（雪＋水面雾＋光柱），实得 {total_diff}"
    );
    assert!(
        upper_diff > 200 && lower_diff > 500,
        "上半屏（飘雪/塔顶光柱={upper_diff}）与下半屏（水面雾/浪花={lower_diff}）均须有粒子像素变化"
    );
}

#[test]
fn warp_gpu_billboard_xyquad_tail_rasterize_front_facing_e0322() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let cam = SceneCamera {
        eye: [0.0, -300.0, 200.0],
        at: [0.0, 0.0, 0.0],
        fov: 0.78,
        near: 10.0,
        far: 5000.0,
    };
    let view = look_at_d3d_z_up(cam.eye, cam.at);
    let proj = ndc_z_unit_range(&perspective_e0295(
        cam.fov,
        800.0 / 600.0,
        cam.near,
        cam.far,
    ));
    let (w, h) = (64u32, 64u32);
    let fmt = wgpu::TextureFormat::Rgba8Unorm;
    let white = TexturePayload {
        width: 1,
        height: 1,
        rgba: vec![255, 255, 255, 255],
    };

    for (label, flags, hot) in [
        ("Billboard", PRE2_FLAG_UNSHADED, 0),
        ("XYQuad", PRE2_FLAG_UNSHADED | PRE2_FLAG_XY_QUAD, 0),
        ("Tail", PRE2_FLAG_UNSHADED, 1),
    ] {
        let mut raw = dummy_emitter_raw(flags, hot);
        raw.floats3 = [80.0, 80.0, 80.0];
        let model = dummy_model_with_emitter(raw);
        let mut sys = Particle2System::from_model(&model);
        sys.emitters[0]
            .particles
            .push(war3::render::particle2::Particle2Instance {
                pos: [0.0, 0.0, 0.0],
                seg_index: 0,
                vel: [80.0, 40.0, 60.0],
                age: 0.1,
            });
        let mut gpu = war3::render::particle2::Particle2Gpu::new(
            &device,
            &queue,
            fmt,
            sys,
            std::slice::from_ref(&white),
            proj,
            None,
            false,
        );
        gpu.upload_frame(&view, &[]);

        let color_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("p2-mode-color"),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: fmt,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let depth_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("p2-mode-depth"),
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
        let cv = color_tex.create_view(&wgpu::TextureViewDescriptor::default());
        let dv = depth_tex.create_view(&wgpu::TextureViewDescriptor::default());
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("p2-mode-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &cv,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &dv,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            gpu.draw(&mut pass);
        }
        queue.submit(Some(enc.finish()));
        let px = readback_rgba(&device, &queue, &color_tex, w, h);
        let lit_px = px
            .chunks_exact(4)
            .filter(|c| c[0] > 10 || c[1] > 10 || c[2] > 10)
            .count();
        assert!(
            lit_px >= 100,
            "{label} 在 Face::Back 剔除下应正面光栅化≥100 像素，实得 {lit_px}"
        );
    }
}

// ═════════════════════════
// E-0326 消费：窗口侧应用时机（BackgroundParticlesPref）
//   证据：增补一 事实⑥⑦（全局密度初值 1.0f / 四档映射 / RIBB 零消费）、
//   E-0121 事实④（0x0b 不在 OK 写集与 Cancel 回滚集）、E-0272 增补·刀二
//   （OK 流差异检测 11 对 +0x248↔0x0b）、E-0289 事实⑤（装载只作列表选择）。
//   事件形取自 glue::evtrt 真实发射站（options_ok/options_cancel/
//   ScreenSwitched），期望值取自 E-0127 逐 id 0x0b 表与 E-0326 事实⑥。
// ═════════════════════════

/// Options 运行态替身：进入屏 3 的切屏事件 + 控件初值（`ok_values[0x0b]`；
/// 装载侧 ListSelected 写点 E-0289⑤）。
fn options_rt_enter(initial: i32) -> EventRuntime {
    let mut rt = EventRuntime::new();
    rt.ok_values.insert(PARTICLES_PREF_ID, initial);
    rt.log.push(ActionEvent::ScreenSwitched {
        from: Some(2),
        to: 3,
    });
    rt
}

#[test]
fn window_particles_pref_initial_edit_confirm_cancel_e0326() {
    // 初始未应用：渲染器全局初值 1.0f（E-0326 增补一 事实⑥）。
    let mut bg = BackgroundParticlesPref::new(0);
    assert_eq!(bg.applied(), None);
    assert_eq!(
        PARTICLE_DENSITY_UNAPPLIED_INIT.to_bits(),
        0x3f80_0000,
        "从未应用=1.0f 全局初值"
    );

    // 初次读取（进入 Options 装载）：只作列表选择，零施加（E-0289⑤）。
    let mut rt = options_rt_enter(1);
    assert_eq!(bg.observe(&rt.log, Some(1)), None, "装载读取不施加");

    // 临时编辑：只写控件态/偏好缓存，无确认边沿 ⇒ 不改变发射率。
    rt.ok_values.insert(PARTICLES_PREF_ID, 0);
    rt.prefs.write_int(PARTICLES_PREF_ID, 0);
    assert_eq!(bg.observe(&rt.log, Some(0)), None, "临时编辑零施加");
    assert_eq!(bg.applied(), None);

    // 确认（OK）：差异检测（控件 0 ≠ 进入初值 1）⇒ 应用 0 档。
    rt.options_ok();
    assert_eq!(
        bg.observe(&rt.log, Some(0)),
        Some(0),
        "OK 确认边沿施加差异值"
    );
    assert_eq!(bg.applied(), Some(0));
    assert_eq!(particles_scale(0).to_bits(), 0x3e80_0000, "0 档=0.25f");

    // 同值再确认幂等（不重复施加）。
    rt.options_ok();
    assert_eq!(bg.observe(&rt.log, Some(0)), None, "同值确认幂等");

    // Cancel：控件被改但取消 ⇒ 不改变发射率（0x0b 不在回滚集但也不施加）。
    let mut bg2 = BackgroundParticlesPref::new(0);
    let mut rt2 = options_rt_enter(1);
    assert_eq!(bg2.observe(&rt2.log, Some(1)), None);
    rt2.ok_values.insert(PARTICLES_PREF_ID, 2);
    rt2.prefs.write_int(PARTICLES_PREF_ID, 2);
    rt2.options_cancel();
    assert_eq!(bg2.observe(&rt2.log, Some(2)), None, "Cancel 零施加");
    assert_eq!(bg2.applied(), None);

    // 无差异确认：控件值=进入初值 ⇒ 差异检测判等，零施加（E-0272 刀二）。
    rt2.log.push(ActionEvent::ScreenSwitched {
        from: Some(2),
        to: 3,
    });
    assert_eq!(bg2.observe(&rt2.log, Some(2)), None);
    rt2.options_ok();
    assert_eq!(bg2.observe(&rt2.log, Some(2)), None, "无差异确认零施加");
    assert_eq!(bg2.applied(), None);
}

#[test]
fn window_particles_pref_four_tiers_and_mount_rebuild_e0326() {
    let model = dummy_model_with_emitter(dummy_emitter_raw(0, 0));
    for (val, bits) in [
        (0i32, 0x3e80_0000u32),
        (1, 0x3f00_0000),
        (2, 0x3f66_6666),
        (3, 0x3f80_0000),
        (-1, 0x3f80_0000),
    ] {
        // 进入初值取与目标档不同的值，确保走确认差异支。
        let baseline = if val == 1 { 0 } else { 1 };
        let mut bg = BackgroundParticlesPref::new(0);
        let mut rt = options_rt_enter(baseline);
        assert_eq!(bg.observe(&rt.log, Some(baseline)), None);

        rt.ok_values.insert(PARTICLES_PREF_ID, val);
        rt.options_ok();
        let applied = bg.observe(&rt.log, Some(val)).expect("OK 确认施加");
        assert_eq!(applied, val);
        assert_eq!(bg.applied(), Some(val));

        // 现有挂载 PRE2 路径：同一 apply_particles_pref 核作用于全部发射器。
        let mut sys = Particle2System::from_model(&model);
        assert_eq!(
            sys.emitters[0].density_scale.to_bits(),
            PARTICLE_DENSITY_UNAPPLIED_INIT.to_bits(),
            "新挂载初始未应用=1.0f"
        );
        let scale = sys.apply_particles_pref(bg.applied().unwrap());
        assert_eq!(scale.to_bits(), bits, "档 {val} 密度位型");
        assert!(
            sys.emitters
                .iter()
                .all(|e| e.density_scale.to_bits() == bits),
            "档 {val} 作用于全部发射器"
        );

        // 重建保持：新挂载按最近确认档恢复（窗口侧 applied 承载）。
        let mut rebuilt = Particle2System::from_model(&model);
        rebuilt.apply_particles_pref(bg.applied().unwrap());
        assert_eq!(
            rebuilt.emitters[0].density_scale.to_bits(),
            bits,
            "重建保持"
        );
    }
}

#[test]
fn warp_renderer_particles_pref_confirm_cancel_rebuild_e0326() {
    let Some(m) = menu_model() else {
        return;
    };
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let mesh = ModelMesh::build_menu(&m);
    let mesh_tex = load_blps_from_install(&mesh.texture_paths);
    let p2_sys = Particle2System::from_model(&m);
    let p2_tex = load_blps_from_install(&p2_sys.texture_paths);
    let sk = Skeleton::build(&m);
    let vn = resolve_vertex_nodes(&m, &sk).expect("resolve_vertex_nodes");
    let init_cam = SceneCamera::from_first(m.cameras.first().expect("CAMS[0]"));
    let fmt = wgpu::TextureFormat::Rgba8Unorm;
    let build = || {
        let mut r = Model3dRenderer::with_menu_skeleton(
            &device,
            &queue,
            fmt,
            &mesh,
            &init_cam,
            &mesh_tex,
            Some(sk.clone()),
            vn.clone(),
        );
        r.attach_particles2(p2_sys.clone(), &p2_tex);
        r
    };

    // 初始未应用：挂载后密度保持全局初值 1.0f。
    let r0 = build();
    assert_eq!(
        r0.particles2_density_scale().expect("已挂载").to_bits(),
        PARTICLE_DENSITY_UNAPPLIED_INIT.to_bits(),
        "首次挂载未应用=1.0f"
    );

    // 临时编辑零施加。
    let mut bg = BackgroundParticlesPref::new(0);
    let mut rt = options_rt_enter(1);
    assert_eq!(bg.observe(&rt.log, Some(1)), None);
    rt.ok_values.insert(PARTICLES_PREF_ID, 0);
    rt.prefs.write_int(PARTICLES_PREF_ID, 0);
    assert_eq!(bg.observe(&rt.log, Some(0)), None);
    assert_eq!(
        r0.particles2_density_scale().unwrap().to_bits(),
        PARTICLE_DENSITY_UNAPPLIED_INIT.to_bits()
    );

    // 确认后生效：渲染器施加 0 档=0.25f。
    rt.options_ok();
    let applied = bg.observe(&rt.log, Some(0)).expect("OK 确认施加");
    let mut r1 = build();
    let scale = r1.apply_particles_pref(applied).expect("已挂载");
    assert_eq!(scale.to_bits(), 0x3e80_0000);
    assert_eq!(
        r1.particles2_density_scale().unwrap().to_bits(),
        0x3e80_0000
    );

    // Cancel：不改变发射率。
    rt.ok_values.insert(PARTICLES_PREF_ID, 2);
    rt.options_cancel();
    assert_eq!(bg.observe(&rt.log, Some(2)), None);
    assert_eq!(
        r1.particles2_density_scale().unwrap().to_bits(),
        0x3e80_0000,
        "Cancel 后密度保持已应用档"
    );

    // 重建保持：surface/渲染器重建后按已应用档恢复。
    let mut r2 = build();
    r2.apply_particles_pref(bg.applied().expect("已应用"));
    assert_eq!(
        r2.particles2_density_scale().unwrap().to_bits(),
        0x3e80_0000,
        "重建按已应用档恢复"
    );
}
