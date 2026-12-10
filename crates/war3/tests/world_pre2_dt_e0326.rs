//! E-0326 增补三 消费验收：PRE2 dt 生产轨录／序列钟／纹理施加语义（PRE2DT-W 写码窗
//! 2026-12-10，w44 第 55 轮；零 REA job、零 War3.exe 启动/attach、零视觉判读）。
//!
//! 向量源＝`docs/evidence/e0326.md` 增补三字节钉＋摘要 `evidence/summaries/
//! e0326x-pre2-res.txt`（272/272 PASS）＋本窗 `.local/pre2dt/a1e0_full.txt` 机械对拍
//! （`FUN_6f77a1e0` 线性反汇编 110 条，evidence/parsers/zero_disasm_func.py 复用）。
//! 期望值全部为证据常量与 IEEE／插值语义的手推值（f32 乘积与 ±0.5 偏置取整经
//! python struct 独立验证），**不取实现输出**。
//!
//! - **R-EV3-1**（dt 生产轨录）：`dt=(now−last)×scale`、bit5 squirt 一次性自清零支、
//!   bit3 步门（dt=0 且序列位清零）、写带门旗 bit7 内 ×0.001f（`0x3a83126f`）才入带、
//!   `[anim+0x4c]=now` 两支同走——t1 常量位型／t2 公式向量／t3 宿主钟驱步进。
//! - **R-EV3-2**（序列钟）：KPEV/KP2 采样时间＝序列带区间时间（`SeqTime` 载体，
//!   `FUN_6f77d350` 尾段链；激活面沿留）——t4。
//! - **R-EV3-3**（纹理施加语义）：24B 渲染态记录字单源（filter 附加旗标 `{0x8,0xa,
//!   0xa,0xa,0x0}`→Unshaded `or 1`→Unfogged `or 2`）、replaceable_id=`[record+0x210]`
//!   安装体 42 项读集零消费——t5。

use war3::model::{GenObject, KeyFrameF32, KeyTrackF32, MdlxModel, ParticleEmitter2, Texture};
use war3::render::anima::{frame_ranges, sample_scalar, SeqTime};
use war3::render::model3d::{Mat4, TexturePayload};
use war3::render::particle2::{
    AnimDtProducer, Particle2Desc, Particle2FilterMode, Particle2HeadOrTail, Particle2Segment,
    ScalarTrackSlot, ANIM_FLAG_DT_BAND, ANIM_FLAG_SQUIRT, ANIM_FLAG_STEP_GATE, DT_MS_TO_SECS_E0326,
    TIME_SCALE_E0326,
};
use war3::render::particle2_host::{HostEntry, Pre2Template, WorldParticleHosts};
use war3::render::wgpu;
use war3::world_entities::EntityId;

// ───────────────────────── t1 常量位型（Q3 摘要钉） ─────────────────────────

/// `Q3_const_0x001`＝`0x3a83126f`（0.001f）、`Q3_const_scale_1f32`＝上电 `1.0f`；
/// 位钉＝`0x6f77a1f6`(0x20)／`0x6f77a22a`(0x8)／`0x6f77a2bd`(0x80·push 0x80 独占)。
#[test]
fn t1_constants_bit_patterns() {
    assert_eq!(
        DT_MS_TO_SECS_E0326.to_bits(),
        0x3a83_126f,
        "0x6f956678=0.001f"
    );
    assert_eq!(
        TIME_SCALE_E0326.to_bits(),
        0x3f80_0000,
        "[0x6fb6a7a0] 上电初值 1.0f"
    );
    assert_eq!(ANIM_FLAG_SQUIRT, 0x20, "[anim+0x54] bit5 squirt");
    assert_eq!(ANIM_FLAG_STEP_GATE, 0x8, "[anim+0x54] bit3 步门");
    assert_eq!(
        ANIM_FLAG_DT_BAND, 0x80,
        "[anim+0x54] bit7 写带门旗（CAnimComplex_ 独占）"
    );
}

// ───────────────────────── t2 dt 公式向量（机械转录对拍） ─────────────────────────

/// IEEE 手推（python struct 独立验证）：1000×0.001f→1.0（0x3f800000）、
/// 500×0.001f→0.5（0x3f000000）、100×0.001f→0x3dcccccd（＝f32 0.1）、
/// 200×0.001f→0x3e4ccccd（＝f32 0.2）。
#[test]
fn t2_dt_formula_vectors() {
    let mut p = AnimDtProducer::new_complex();
    assert_eq!(
        p.flags, ANIM_FLAG_DT_BAND,
        "复杂体初态（FUN_6f7811a0 push 0x80）"
    );
    let s = p.produce(1000, 1.0);
    assert_eq!(s.raw_ms, 1000.0);
    assert_eq!(s.dt_secs.to_bits(), 0x3f80_0000, "1000ms×0.001f→1.0");
    assert_eq!(s.seq_pos, 0, "seq_step=0 ⇒ round(0×dt)=0");
    assert!(s.band_written && !s.squirt_consumed);
    assert_eq!(p.last_now_ms, 1000, "[anim+0x4c]=now 存新值");

    let s = p.produce(1500, 1.0);
    assert_eq!(s.dt_secs.to_bits(), 0x3f00_0000, "500ms→0.5");
    let s = p.produce(1600, 1.0);
    assert_eq!(s.dt_secs.to_bits(), 0x3dcc_cccd, "100ms→f32 0.1");

    // scale=[0x6fb6a7a0] 显式 0.5（setter 世界帧域，产品未接线面恒 1.0）
    let mut q = AnimDtProducer::new_complex();
    let s = q.produce(1000, 0.5);
    assert_eq!(s.raw_ms, 500.0, "(1000−0)×0.5");
    assert_eq!(s.dt_secs.to_bits(), 0x3f00_0000);
    let s = q.produce(1400, 0.5);
    assert_eq!(s.raw_ms, 200.0, "(1400−1000)×0.5");
    assert_eq!(s.dt_secs.to_bits(), 0x3e4c_cccd, "200ms×0.001f→f32 0.2");
}

/// bit5 squirt 支（机械对拍候选 1/2：`0x6f77a1fa and eax,0xffffffdf` 自清＋
/// `0x6f77a227` 存 now 两支同走）。
#[test]
fn t2_squirt_self_clear_and_store_both_paths() {
    let mut p = AnimDtProducer::new_complex();
    p.flags |= ANIM_FLAG_SQUIRT;
    let s = p.produce(2000, 1.0);
    assert!(s.squirt_consumed, "bit5 命中");
    assert_eq!(s.raw_ms, 0.0, "squirt 帧 dt=0");
    assert_eq!(s.dt_secs, 0.0, "带内 0（0×0.001f）");
    assert_eq!(s.seq_pos, 0, "seq_step×0→round(0)=0");
    assert!(s.band_written, "带写门旗独立于 squirt 支");
    assert_eq!(
        p.flags & ANIM_FLAG_SQUIRT,
        0,
        "bit5 一次性自清（0x6f77a1fa）"
    );
    assert_eq!(
        p.last_now_ms, 2000,
        "存 now 两支同走（0x6f77a227 在汇合点后）"
    );
    // 次帧自清后恢复常规公式：raw=(2500−2000)×1=500 → 0.5
    let s = p.produce(2500, 1.0);
    assert!(!s.squirt_consumed);
    assert_eq!(s.raw_ms, 500.0);
    assert_eq!(s.dt_secs.to_bits(), 0x3f00_0000);
}

/// bit3 步门支（`0x6f77a22e/a231`：dt=0 且序列位清零；raw 审计面保留门前原值
/// ——引擎 `[ebp+8]` 暂存态）。
#[test]
fn t2_step_gate_zeroes_dt_and_seq_pos() {
    let mut p = AnimDtProducer::new_complex();
    p.flags |= ANIM_FLAG_STEP_GATE;
    let s = p.produce(3000, 1.0);
    assert_eq!(s.raw_ms, 3000.0, "门前原始值照算（a211 先于 bit3 支）");
    assert_eq!(s.dt_secs, 0.0, "步门→dt=0");
    assert_eq!(s.seq_pos, 0, "步门→[anim+0x50]=0");
    assert!(s.band_written);
    assert_eq!(p.last_now_ms, 3000);
}

/// 序列位真式＝`round_half_away([anim+0x48]×dt)`（机械对拍候选 3：乘数是 dt 非
/// scale；±0.5 偏置截断 `0x6f7712e0`）。负值 dword 存储位型同引擎。每向量独立
/// producer（produce 推进 `[anim+0x4c]`，同刻复用＝raw 0·零步，引擎语义）。
#[test]
fn t2_seq_pos_round_half_away() {
    let mut p = AnimDtProducer::new_complex();
    p.seq_step = 100.5;
    assert_eq!(p.produce(1000, 1.0).seq_pos, 100500, "round(100.5×1000)");
    assert_eq!(p.produce(1500, 1.0).seq_pos, 50250, "round(100.5×500)");

    let mut q = AnimDtProducer::new_complex();
    q.seq_step = 0.0005;
    assert_eq!(
        q.produce(1000, 1.0).seq_pos,
        1,
        "0.5→trunc(1.0)=1（+0.5 偏置）"
    );
    let mut q2 = AnimDtProducer::new_complex();
    q2.seq_step = 0.0004;
    assert_eq!(q2.produce(1000, 1.0).seq_pos, 0, "0.4→trunc(0.9)=0");
    let mut q3 = AnimDtProducer::new_complex();
    q3.seq_step = 0.001;
    assert_eq!(q3.produce(1000, 1.0).seq_pos, 1, "1.0→trunc(1.5)=1");

    let mut n = AnimDtProducer::new_complex();
    n.seq_step = -1.0;
    let s = n.produce(1000, 1.0);
    assert_eq!(
        s.seq_pos, 0xFFFF_FC18,
        "−1000 的 dword 位型（neg eax 同构）"
    );
}

/// 写带门旗 bit7 清＝三带不写（`0x6f77a2bd je`）；bit7 在位＝`×0.001f` 入带。
#[test]
fn t2_band_gate() {
    let mut simple = AnimDtProducer {
        last_now_ms: 0,
        flags: 0,
        seq_step: 0.0,
    };
    let s = simple.produce(1000, 1.0);
    assert!(!s.band_written, "简单动画无带");
    assert_eq!(s.dt_secs, 0.0, "带不写＝无带值（审计面 0）");
    assert_eq!(s.raw_ms, 1000.0, "raw 照算");
    let mut complex_ = AnimDtProducer::new_complex();
    assert!(complex_.produce(1000, 1.0).band_written);
}

// ───────────────────────── 合成模板／宿主（t3/t4） ─────────────────────────

fn identity() -> Mat4 {
    [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ]
}

fn white_tex() -> TexturePayload {
    TexturePayload {
        width: 1,
        height: 1,
        rgba: vec![255, 255, 255, 255],
    }
}

/// 合成记录（`rate` 决定发射量、`lifespan` 决定回收期；段表随 lifespan 展开
/// 〔mid=0.5×lifespan〕——dt 大步时粒子不跨段回收，断言与 PRNG 无关；无 KPEV
/// 轨＝可见恒 1.0 缺省域）。
fn desc(idx: usize, rate: f32, lifespan: f32) -> Particle2Desc {
    let mid = 0.5 * lifespan;
    Particle2Desc {
        node_name: format!("P2{idx}"),
        node_object_id: idx as u32,
        pivot: [0.0; 3],
        speed: 10.0,
        variation: 0.0,
        latitude_deg: 0.0,
        gravity: 0.0,
        lifespan,
        emission_rate: rate,
        width: 80.0,
        length: 80.0,
        filter_mode: Particle2FilterMode::Blend,
        rows: 1,
        cols: 1,
        head_or_tail: Particle2HeadOrTail::Head,
        tail_length: 0.0,
        mid_time: 0.5,
        segments: [
            Particle2Segment::new(0.0, mid, 1, [255; 4], [255; 4], 1.0, 1.0, (0, 0), (0, 0)),
            Particle2Segment::new(
                mid,
                lifespan,
                1,
                [255; 4],
                [255; 4],
                1.0,
                1.0,
                (0, 0),
                (0, 0),
            ),
        ],
        texture_id: 0,
        texture_slot: Some(0),
        texture_wrap: 0,
        squirt: false,
        priority_plane: 0,
        unshaded: true,
        sort_far_z: false,
        line_emitter: false,
        unfogged: true,
        model_space: false,
        xy_quad: false,
        track_variation: None,
        track_latitude: None,
        track_emission_rate: None,
        track_gravity: None,
        track_length: None,
        track_speed: None,
        track_width: None,
        track_visibility: None,
    }
}

fn template(rates: &[f32], lifespan: f32) -> Pre2Template {
    Pre2Template {
        descs: rates
            .iter()
            .enumerate()
            .map(|(i, r)| desc(i, *r, lifespan))
            .collect(),
        texture_paths: vec!["ReplaceableTextures\\Particles\\Particle.blp".into()],
        sequences: Vec::new(),
        global_durs: Vec::new(),
        textures: vec![white_tex()],
        tex_failed: Vec::new(),
    }
}

fn entry<'a>(
    entity: EntityId,
    model: usize,
    visible: bool,
    template: Option<&'a Pre2Template>,
) -> HostEntry<'a> {
    HostEntry {
        entity,
        model,
        renderer: 0,
        visible,
        placement: Some(identity()),
        template,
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
            eprintln!("skip-with-reason: WARP 适配器不可得（{e:?}）");
            None
        }
    }
}

/// t3（R-EV3-1 宿主面）：每实体 producer 独立（W2 克隆域）＋钟驱步进发射量
/// ＋`dt∈[0,0.5]` 钳制吸收（E-0322 事实④ `0x6f950d88`）。lifespan=4.0 使
/// 断言与 PRNG 无关（首帧粒两步后均存活）。
#[test]
fn t3_host_clock_stepping_placed() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let tpl_a = template(&[10.0], 4.0);
    let tpl_b = template(&[20.0], 4.0);
    let a = EntityId::new(9001);
    let b = EntityId::new(9002);
    let mut hosts = WorldParticleHosts::new();
    hosts.sync(
        &device,
        &queue,
        wgpu::TextureFormat::Rgba8Unorm,
        identity(),
        &[
            entry(a, 0, true, Some(&tpl_a)),
            entry(b, 1, true, Some(&tpl_b)),
        ],
    );
    // 首帧钟驱步进（producer 初值 last=0 → raw=1000 → dt=1.0）：发射器
    // `dt∈[0,0.5]` 钳制（E-0322 事实④）→ 发射量 rate×0.5（密度未应用 1.0f）。
    assert_eq!(hosts.step_all_from_clock_placed(1000, 1.0), 2);
    assert_eq!(hosts.alive_of(a), Some(5), "10×0.5");
    assert_eq!(hosts.alive_of(b), Some(10), "20×0.5");
    // 同刻独立生产（审计面各消费一帧；两实体 last 同步后同刻同值）。
    let sa = hosts.produce_dt_of(a, 6000, 1.0).expect("宿主 A");
    let sb = hosts.produce_dt_of(b, 6000, 1.0).expect("宿主 B");
    assert_eq!(sa, sb);
    assert_eq!(sa.raw_ms, 5000.0, "(6000−1000)×1.0");
    // 独立 last：A 再在 7000 生产（raw 1000）、B 在 9000 生产（raw 3000）。
    assert_eq!(hosts.produce_dt_of(a, 7000, 1.0).unwrap().raw_ms, 1000.0);
    assert_eq!(hosts.produce_dt_of(b, 9000, 1.0).unwrap().raw_ms, 3000.0);
    // 钳制吸收：A raw=93000/B raw=91000 → dt≈93/91 → `[0,0.5]` 钳 → 各自 +rate×0.5。
    assert_eq!(hosts.step_all_from_clock_placed(100_000, 1.0), 2);
    assert_eq!(hosts.alive_of(a), Some(10), "5（存活）+5＝rate×0.5");
    assert_eq!(hosts.alive_of(b), Some(20), "10+10");
}

// ───────────────────────── t4 序列钟（R-EV3-2） ─────────────────────────

/// KPEV 轨 keys=[(0,1.0),(1000,0.0),(2000,0.0)]、序列区间 (0,2000)：采样时间＝
/// 序列带区间时间（SeqTime.t_abs＝区间起点＋帧内时间）。插值语义含**回绕段**
/// （`locate`：`b=lo` 回绕、span 负则＋序列长——键轨在序列带内循环，引擎真式）：
/// 1500∈(1000,2000) 在 0.0→0.0 段＝0.0。lifespan=2.0 使回收断言与 PRNG 无关。
#[test]
fn t4_sequence_band_interval_time() {
    let sequences = [(0u32, 2000u32)];
    let track = KeyTrackF32 {
        line_type: 1,
        global_seq_id: 0xffff_ffff,
        frames: vec![
            KeyFrameF32 {
                time: 0,
                values: vec![1.0],
                tangents: vec![],
            },
            KeyFrameF32 {
                time: 1000,
                values: vec![0.0],
                tangents: vec![],
            },
            KeyFrameF32 {
                time: 2000,
                values: vec![0.0],
                tangents: vec![],
            },
        ],
    };
    let ranges = frame_ranges(&track.frames, &sequences);
    let ctx = |t: i64| SeqTime {
        seq: 0,
        t_abs: t,
        global_durs: &[],
        global_times: &[],
    };
    // 采样核向量（E-0302 事实④ 契约语义；线性 lineType 1＋回绕段真式）。
    assert_eq!(
        sample_scalar(&track, &ranges, &sequences, &ctx(500), 1.0),
        Some(0.5),
        "区间内线性插值"
    );
    assert_eq!(
        sample_scalar(&track, &ranges, &sequences, &ctx(0), 1.0),
        Some(1.0)
    );
    assert_eq!(
        sample_scalar(&track, &ranges, &sequences, &ctx(1500), 1.0),
        Some(0.0),
        "0.0→0.0 段（回绕域内）"
    );

    // 宿主面：带 KPEV 轨记录经 step_entity_placed_seq 透传 SeqTime——
    // t_abs=500 采样 0.5>0 可见发射（dt=1.0 钳 0.5→发射 5）；t_abs=1500 采样 0
    // 不可见零发射且粒子老尽（lifespan=1.0）。步间回收断言与 PRNG 无关
    // （step1 粒 age∈[0.5,1.0) 存活、step2 后 ≥1.0 全回收）。
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let mut tracked = desc(0, 10.0, 1.0);
    tracked.track_visibility = ScalarTrackSlot::from_opt(&Some(track), &sequences);
    let tpl = Pre2Template {
        descs: vec![tracked],
        texture_paths: vec!["ReplaceableTextures\\Particles\\Particle.blp".into()],
        sequences: sequences.to_vec(),
        global_durs: Vec::new(),
        textures: vec![white_tex()],
        tex_failed: Vec::new(),
    };
    let e = EntityId::new(9101);
    let mut hosts = WorldParticleHosts::new();
    hosts.sync(
        &device,
        &queue,
        wgpu::TextureFormat::Rgba8Unorm,
        identity(),
        &[entry(e, 0, true, Some(&tpl))],
    );
    assert!(
        hosts.step_entity_placed_seq(e, 1.0, Some(&ctx(500))),
        "命中宿主"
    );
    assert_eq!(
        hosts.alive_of(e),
        Some(5),
        "采样 0.5 可见 → rate×clamp(dt)＝10×0.5"
    );
    assert!(hosts.step_entity_placed_seq(e, 1.0, Some(&ctx(1500))));
    assert_eq!(
        hosts.alive_of(e),
        Some(0),
        "采样 0 不可见零发射＋age≥lifespan 全回收"
    );
    // None 形＝绝对轴域（与 step_entity_placed 等价）：t_abs=0 → 首键 1.0 发射。
    let f = EntityId::new(9102);
    hosts.sync(
        &device,
        &queue,
        wgpu::TextureFormat::Rgba8Unorm,
        identity(),
        &[entry(f, 0, true, Some(&tpl))],
    );
    assert!(hosts.step_entity_placed_seq(f, 1.0, None));
    assert_eq!(hosts.alive_of(f), Some(5), "None→绝对轴 t_abs=0→首键 1.0→5");
}

// ───────────────────────── t5 渲染态记录字／replaceable（R-EV3-3） ─────────────────────────

/// 组态序（事实②⑤）：filter 附加旗标 `{0x8,0xa,0xa,0xa,0x0}`→Unshaded `or 1`
/// （`0x6f13e3e8/e3f0`）→Unfogged `or 2`（`0x6f13e3f6/e3fe`）。
#[test]
fn t5_render_state_record_composition() {
    let mut d = desc(0, 10.0, 1.0);
    d.filter_mode = Particle2FilterMode::Blend;
    d.unshaded = false;
    d.unfogged = false;
    assert_eq!(d.render_state_record(), 0x8, "Blend→0x8");
    d.unshaded = true;
    assert_eq!(d.render_state_record(), 0x9, "Unshaded or1");
    d.unfogged = true;
    assert_eq!(d.render_state_record(), 0xb, "+Unfogged or2");
    d.filter_mode = Particle2FilterMode::Additive;
    d.unshaded = false;
    d.unfogged = false;
    assert_eq!(d.render_state_record(), 0xa, "Additive→0xa（bit1+bit3）");
    assert!(!d.receives_fog(), "记录 bit1＝关雾（加色档）");
    d.filter_mode = Particle2FilterMode::AlphaKey;
    assert_eq!(d.render_state_record(), 0x0, "AlphaKey→0x0");
    assert!(d.receives_fog());
    d.unfogged = true;
    assert_eq!(d.render_state_record(), 0x2, "AlphaKey+Unfogged→or2");
    assert!(!d.receives_fog(), "记录级关雾含 Unfogged 位");
    d.filter_mode = Particle2FilterMode::Modulate2x;
    d.unshaded = true;
    d.unfogged = false;
    assert_eq!(d.render_state_record(), 0xb, "Modulate2x(0xa)+Unshaded(1)");
    assert!(!d.receives_fog());
    // 深度写视面（bit3）：记录字单源与 filter 级视面同值。
    assert_eq!(
        d.render_state_record() & 0x8 == 0,
        d.filter_mode.depth_write()
    );
}

/// replaceable_id=`[record+0x210]`（安装体 `[ebx+0x150]`）零消费（摘要
/// `Q4_replaceable_150_zero_reads`＝安装体全 `[ebx+disp]` 读集 42 项零命中）：
/// 两份仅 dwords4b[3] 不同的记录解码产物逐字段全等。
#[test]
fn t5_replaceable_id_zero_install_participation() {
    let model = MdlxModel {
        textures: vec![Texture {
            replaceable: 0,
            path: "Texture\\Particle.blp".into(),
            flags: 3,
        }],
        ..Default::default()
    };
    let raw = |replaceable: u32| ParticleEmitter2 {
        node: GenObject {
            name: "P2".into(),
            object_id: 0x4c,
            parent_id: 0xffff_ffff,
            flags: 0x19000,
            translation: None,
            rotation: None,
            scale: None,
        },
        floats8: [100.0, 0.72, 5.0, 0.0, 1.5, 20.0, 200.0, 200.0],
        dwords4: [0, 1, 1, 0],
        floats11: [1.0, 0.5, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0],
        bytes3: [255, 255, 255],
        floats3: [1.0, 1.0, 1.0],
        dwords12: [0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1],
        dwords4b: [3, 0, 0, replaceable],
        variation: None,
        latitude: None,
        emission_rate: None,
        gravity: None,
        length: None,
        speed: None,
        width: None,
        visibility: None,
    };
    let mut paths_a = Vec::new();
    let mut paths_b = Vec::new();
    let da = Particle2Desc::from_model_emitter(&raw(0), &model, &mut paths_a);
    let db = Particle2Desc::from_model_emitter(&raw(0x2), &model, &mut paths_b);
    assert_eq!(
        da.texture_id, db.texture_id,
        "texture_id=[record+0x204] 同源"
    );
    assert_eq!(
        da.texture_slot, db.texture_slot,
        "模板贴图仅 texture_id→TEXS"
    );
    assert_eq!(
        format!("{da:?}"),
        format!("{db:?}"),
        "replaceable_id 零参与安装"
    );
    assert_eq!(paths_a, paths_b);
}
