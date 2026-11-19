//! 粒子发射器 1（PREM）求值域验收（E-0235 增补 aq..au 消费·w38：
//! `render/particles.rs`——更新核 FUN_6f19c520/发射体 FUN_6f19b430/锥端点
//! FUN_6f19ae90/环推进 FUN_6f19ad00 体级转录的机械锚+真档结构锚）。
//!
//! 语料锚：`Abilities\Spells\Demon\ReviveDemon\ReviveDemon.mdx`（war3.mpq，
//! 29924B，sha256 `9026ef88…5550`——e0235.md 刀10 第二/第三语料对同档）：
//! PREM 1 发射器 SuperSpray01（floats4=[144,0,π,1.0297]、路径
//! `SharedModels\Glow1_red.MDL` 大写形、KPEV 3 帧线性）。

mod common;

use std::path::Path;

use common::sha256;
use war3::model::parse;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::particles::{
    advance_cursor, cone_endpoints, xform_translation, PremInputs, PremRing,
};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const REVIVE_LEN: usize = 29_924;
const REVIVE_SHA256: &str = "9026ef8862fd65a7f1fdc04a0c4c83020f7e181499b7b146e441579b3baa5550";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn revive_from_mpq() -> Option<Vec<u8>> {
    let path = Path::new(INSTALL).join("war3.mpq");
    if !path.exists() {
        eprintln!("skip-with-reason: corpus missing: {}", path.display());
        return None;
    }
    let crypt = CryptTable::new();
    let mut arch = match Archive::open(&path) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("skip-with-reason: war3.mpq open failed: {e}");
            return None;
        }
    };
    let data = match arch.read_file(
        &crypt,
        b"Abilities\\Spells\\Demon\\ReviveDemon\\ReviveDemon.mdx",
    ) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("skip-with-reason: ReviveDemon.mdx extract failed: {e}");
            return None;
        }
    };
    assert_eq!(data.len(), REVIVE_LEN, "ReviveDemon.mdx 解出长度");
    assert_eq!(
        hex(&sha256(&data)),
        REVIVE_SHA256,
        "ReviveDemon.mdx SHA-256"
    );
    Some(data)
}

fn unit_cone() -> war3::render::particles::ConeGeometry {
    // node_pos=(0,0,0)、target=(0,0,-1)（dist=1）、axis1=y、axis2_off=y、
    // axis2/axis3=z 单位基轴；w_near=0.5、w_far=1.0。
    cone_endpoints(
        [0.0, 0.0, 0.0],
        [0.0, 0.0, -1.0],
        [0.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
        0.5,
        1.0,
    )
}

fn inputs_for_test(rate: f32, lifetime: f32, gravity: f32) -> PremInputs {
    PremInputs {
        rate,
        lifetime,
        gravity,
        speed: 10.0,
        speed_scale: 1.0,
        base: 100.0,
        domain64: 3.0,
        domain6c: 4.0,
        emit_enabled: true,
        cone: unit_cone(),
    }
}

/// ae90 锥端点构造：四端点=位置/目标 ∓ 轴×半宽；速度轴=基轴×距离。
#[test]
fn cone_endpoint_algebra() {
    let g = unit_cone();
    // h_a = node_pos − axis1·w_near = (0,−0.5,0)。
    assert_eq!(g.h_a, [0.0, -0.5, 0.0]);
    // e_a = target − axis2_off·w_near = (0,−0.5,−1)。
    assert_eq!(g.e_a, [0.0, -0.5, -1.0]);
    // h_b = node_pos + axis1·w_far = (0,1,0)。
    assert_eq!(g.h_b, [0.0, 1.0, 0.0]);
    // e_b = target + axis2_off·w_far = (0,1,−1)。
    assert_eq!(g.e_b, [0.0, 1.0, -1.0]);
    // dist = |node_pos − target| = 1 → 速度轴=基轴。
    assert_eq!(g.axis_v, [0.0, 0.0, 1.0]);
    assert_eq!(g.axis_w, [0.0, 0.0, 1.0]);
    // 距离缩放例：target=(0,0,-3) → dist=3 → 速度轴 z=3。
    let g3 = cone_endpoints(
        [0.0, 0.0, 0.0],
        [0.0, 0.0, -3.0],
        [0.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
        0.5,
        1.0,
    );
    assert_eq!(g3.axis_v, [0.0, 0.0, 3.0]);
}

/// b430 发射插值六公式（t=0/t=1 端点闭合+轴对换在位）。
#[test]
fn emit_interpolation_endpoints() {
    let cone = unit_cone();
    let mut ring = PremRing::new(4);
    let inp = inputs_for_test(0.0, 10.0, 0.0);
    // t=1（末粒）：mix=(E−W·0)·1+(H+V·1)·0 = E。
    ring.emit(&cone, inp.domain64, 0.0, 1.0, 0);
    let p = &ring.particles[0];
    // pos_a = (domain64, e_a.y, e_a.z) = (3,−0.5,−1)。
    assert_eq!(p.pos_a, [3.0, -0.5, -1.0]);
    // pos_b = (e_b.y, e_b.x, e_b.z) = (1,0,−1)（x/y 轴对换——y 分量取
    // e_b.x=0 非 e_b.y）。
    assert_eq!(p.pos_b, [1.0, 0.0, -1.0]);
    assert_eq!(ring.head, 0, "末粒不推进 head");
    // t=0：mix=(E−W·1)·0+(H+0)·1 = H。
    let mut ring2 = PremRing::new(4);
    ring2.emit(&cone, inp.domain64, 0.0, 0.0, 1);
    let q = &ring2.particles[0];
    assert_eq!(
        q.pos_a,
        [0.0, -0.5, 0.0],
        "t=0 → H_a（node_pos−axis1·w_near=h_a）"
    );
    assert_eq!(ring2.head, 1);
}

/// c520 更新核：发射率累积溢流+步进重力抛物线+超龄回收。
#[test]
fn update_rate_overflow_and_gravity() {
    // rate=10/s、dt=100ms → 每帧恰 1 溢流粒+1 末粒；lifetime=0.35s。
    let mut inp = inputs_for_test(10.0, 0.35, 0.0);
    inp.gravity = -10.0;
    inp.speed = 0.0; // 隔离 u=base 恒定
    let mut ring = PremRing::new(16);
    let r1 = ring.update(&inp, 100);
    // dt=0.1、rate·dt=1.0 → acc=1.0 恰触门（≥1.0）：floor(1−1)=0 → 1 溢流
    // 粒（t=1/1=1.0）+末粒（不推进）→ head=1、spawned=2。
    assert_eq!(r1.spawned, 2);
    assert_eq!(ring.head, 1);
    assert_eq!(r1.alive, 1);
    // 溢流粒出生年龄=−(t·dt)=−0.1，帧内步进（含出生偏移）后归 0。
    assert!((ring.ages[0] - 0.0).abs() < 1e-6);
    // 末粒（t=1 不推进 head）：年龄 0、未入步进环（head 停留槽 1）。
    assert_eq!(ring.ages[1], 0.0);
    // 重力抛物线：g=−10、步进时 age=−0.1、dt=0.1 →
    // Δz = −10·2·(−0.1)·0.1 + (−10)·0.01 = 0.2 − 0.1 = 0.1；
    // 发射位 z=e_a.z=−1 → 步进后 −0.9。
    assert!((ring.particles[0].pos_a[2] - -0.9).abs() < 1e-5);
    // u = age·scale·speed + base = base（speed=0）。
    assert!((ring.particles[0].u - 100.0).abs() < 1e-4);

    // 第二帧：acc 自 0.0 再积 1.0 → 再 2 粒。
    let r2 = ring.update(&inp, 100);
    assert_eq!(r2.spawned, 2);
    assert_eq!(r2.died, 0);
    assert_eq!(r2.alive, 2);

    // 连推至超龄：粒 0 出生于第一帧（绝对年龄≈0.2s@第3帧）——四帧后
    // （绝对年龄 0.3s+）仍 < 0.35；五帧后 0.4s ≥ 0.35−0.1 → 回收。
    ring.update(&inp, 100);
    ring.update(&inp, 100);
    let r5 = ring.update(&inp, 100);
    assert!(r5.died >= 1, "第一代粒子超龄回收（died={}）", r5.died);
}

/// 生命界整环重置（lifetime ≤ dt）与负 dt 钳 0。
#[test]
fn update_lifetime_reset_and_negative_dt() {
    let inp = inputs_for_test(10.0, 0.05, 0.0);
    let mut ring = PremRing::new(8);
    let r1 = ring.update(&inp, 10);
    // dt=0.01、rate·dt=0.1<1 无溢流 → 仅末粒（不推进 head）。
    assert_eq!(r1.spawned, 1);
    assert_eq!(ring.head, 0);
    let r2 = ring.update(&inp, 50); // dt=0.05 ≥ lifetime → 整环重置
    assert!(r2.reset);
    assert_eq!(ring.head, 0);
    assert_eq!(ring.tail, 0);
    assert_eq!(ring.rate_acc, 0.0);
    // 负帧差：钳 0、零步进（无发射无死亡）。
    let mut ring3 = PremRing::new(8);
    let r3 = ring3.update(&inp, -500);
    assert_eq!(r3.spawned, 1, "dt=0 仍发末粒支（rate·0+0<1 不溢流）");
    assert_eq!(r3.died, 0);
}

/// ad00 环推进：越容量单次回绕。
#[test]
fn cursor_wraparound() {
    let mut p = 7u32;
    advance_cursor(&mut p, 1, 8);
    assert_eq!(p, 0);
    let mut q = 6u32;
    advance_cursor(&mut q, 1, 8);
    assert_eq!(q, 7);
}

/// xform_translation：列主序平移列。
#[test]
fn translation_column() {
    let mut m = [0.0f32; 16];
    m[0] = 1.0;
    m[5] = 1.0;
    m[10] = 1.0;
    m[15] = 1.0;
    m[12] = 1.5;
    m[13] = -2.0;
    m[14] = 3.25;
    assert_eq!(xform_translation(&m), [1.5, -2.0, 3.25]);
}

/// 真档结构锚：ReviveDemon PREM SuperSpray01 全域（刀10 语料对）+
/// 显式输入驱动的确定性双跑。
#[test]
fn revive_demon_prem_corpus_anchor() {
    let Some(data) = revive_from_mpq() else {
        return;
    };
    let model = parse(&data).expect("ReviveDemon 解析");
    assert_eq!(model.particle_emitters1.len(), 1, "PREM 1 发射器");
    let prem = &model.particle_emitters1[0];
    assert_eq!(prem.node.name, "SuperSpray01");
    // floats4=[144,0,π,1.0297]（刀10 锚）。
    assert!((prem.floats4[0] - 144.0).abs() < 1e-3);
    assert_eq!(prem.floats4[1], 0.0);
    assert!((prem.floats4[2] - std::f32::consts::PI).abs() < 1e-4);
    assert!((prem.floats4[3] - 1.0297).abs() < 1e-3);
    // 路径大写 .MDL 形（E-0183 改写输入面语料实证）。
    assert_eq!(prem.path, "SharedModels\\Glow1_red.MDL");
    // KPEV 3 帧、lineType=0（None 型——刀10「线性」口径勘正：帧时序描述
    // 非 lt 值；MainMenu3d Omni05boom KLAV lt0 同族）。
    let kev = prem.visibility.as_ref().expect("KPEV 在档");
    assert_eq!(kev.frames.len(), 3);
    assert_eq!(kev.line_type, 0);
    // 双跑确定性：同输入两环逐字段全等。
    let inp = inputs_for_test(8.0, 0.5, -9.8);
    let run = |mut ring: PremRing| -> Vec<(u32, f32, f32, [f32; 3])> {
        let mut out = Vec::new();
        for ms in [16i64, 16, 17, 16, 17, 17, 16, 17] {
            let r = ring.update(&inp, ms);
            out.push((
                r.spawned,
                r.alive as f32,
                r.rate_acc,
                ring.particles[(ring.tail as usize) % 16].pos_a,
            ));
        }
        out
    };
    let a = run(PremRing::new(16));
    let b = run(PremRing::new(16));
    assert_eq!(a, b, "双跑逐帧全等（确定性）");
}
