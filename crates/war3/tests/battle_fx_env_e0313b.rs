//! E-0313 增补（FXENV-EV2）落码契约 E7／E8／E9／E10 验收套件
//! （2026-12-06 FXENV-W 纯消费写码窗；零 REA job、零 War3.exe 启动）。
//!
//! 权威面：`docs/evidence/e0313.md`「增补（FXENV-EV2）」A／C／D／E 节＋G 节契约表；
//! 验收向量：`evidence/summaries/e0313b-fxenv-ev2-{emu,static}.txt`
//! （emu T1 19／T2 14／T3 4／T4 37；static 56；--check 74/74 双跑同哈希）。
//! T1/T2 的池与记录合成参数、T3 的几何模型（噪声/乘序/结合序）逐句转录自
//! `evidence/parsers/probe_e0313b_fxenv_ev2_emu.py`（引擎真字节 74/74 对拍过的
//! Python 模型）；RNG 步进核直接复用产品 `TableRng`（e0328 钉值锁）。

#![allow(dead_code)]

mod common;

use war3::script_runtime::jass_rng::TableRng;
use war3::world_runtime::fx_env::cvttss2si_i32;
use war3::world_runtime::fx_env::daynight::{DayNightState, FloatStatAttr};
use war3::world_runtime::fx_env::image_splat::{
    ImageSplatManager, UbersplatRecord, IMG_FLAG_OCCUPIED,
};
use war3::world_runtime::fx_env::lightning::{LightningManager, LightningRecord};
use war3::world_runtime::fx_env::texttag::{
    TextTagPool, TextTagRecord, TEXTTAG_FADE_CLAMP, TT_FLAG_ACTIVE, TT_FLAG_DESTROYED,
    TT_FLAG_SUSPENDED, TT_SKIP_MASK,
};
use war3::world_runtime::fx_env::FxEnvState;

fn repo_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_evidence(rel: &str) -> Vec<u8> {
    std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

fn hex32(d: &[u8; 32]) -> String {
    d.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256_lf(bytes: &[u8]) -> String {
    let lf: Vec<u8> = bytes.iter().copied().filter(|&b| b != b'\r').collect();
    hex32(&common::sha256(&lf))
}

/// 探针 `build_pool` 的记录合成（缺省值与 Python 字面量一致：lsp=100、fp=90、a27/a28=0xFF、
/// flags=0x9、frame=0、color=0xffffffff）。`frame` 测试面给非零以镜像「vt+4 删 UI 帧被调」审计。
fn mk_rec(
    flags: u32,
    age: f32,
    lsp: f32,
    fp: f32,
    a27: u32,
    a28: u32,
    frame: u32,
) -> TextTagRecord {
    let mut r = TextTagRecord {
        pos: [0.0; 3],
        vel: [0.0; 3],
        age,
        lifespan: lsp,
        fadepoint: fp,
        color: 0xFFFF_FFFF,
        alpha_aux_28: a28 & 0xFF,
        frame_id: frame,
        flags,
        text: String::new(),
        text_height: 0.0,
    };
    r.color = (r.color & 0x00FF_FFFF) | ((a27 & 0xFF) << 24);
    r
}

/// 探针 `build_splat` 的记录合成（`rec+0` world 指针在产品模型无对应槽，不建占位）。
fn mk_ubersplat(
    phase_start_tick: i32,
    total_ticks: i32,
    image_slot: i32,
    birth_ticks: i32,
    paused_ticks: i32,
    paused_flag_48: bool,
    phase_4c: u32,
) -> UbersplatRecord {
    UbersplatRecord {
        phase_start_tick,
        total_ticks,
        delta1_argb: [0; 4],
        delta2_argb: [0; 4],
        image_slot,
        start_color: 0xFF00_00FF,
        current_color: 0xFF00_00FF,
        end_color: 0xFF00_FF00,
        birth_ticks,
        paused_ticks,
        decay_ticks: 0,
        paused_flag_48,
        phase_4c,
    }
}

// ══════════════════════════════ f0 摘要钉值 ══════════════════════════════

#[test]
fn f0_e0313b_summary_pins() {
    let emu = read_evidence("evidence/summaries/e0313b-fxenv-ev2-emu.txt");
    assert_eq!(
        sha256_lf(&emu),
        "fe32a30f0dd00b958e072dff611041c941c131361c728152776ed10fe9b7a571"
    );
    let emu = String::from_utf8_lossy(&emu).into_owned();
    assert!(emu.contains("checks: 74 / 74"));
    for (section, total) in [
        ("T1 合计 19/19", 19),
        ("T2 合计 14/14", 14),
        ("T3 合计 4/4", 4),
        ("T4 合计 37/37", 37),
    ] {
        assert!(emu.contains(section), "missing: {section}");
        let _ = total;
    }

    let stat = read_evidence("evidence/summaries/e0313b-fxenv-ev2-static.txt");
    assert_eq!(
        sha256_lf(&stat),
        "49fd60859055ccb70d33eec35c836a96fc63526c637627c15b68022dfc202853"
    );
    let stat = String::from_utf8_lossy(&stat).into_owned();
    assert!(stat.contains("checks: 56 / 56"));
    // §3 常量钉值（E7/E8/E9 消费面）
    assert!(stat.contains("[0x6f964d88] = 0x3f7d70a4"), "淡出钳 0.99f");
    assert!(stat.contains("[0x6f994ed0] = 0x43800000"), "贴花 ×256");
    assert!(
        stat.contains("[0x6f95be14] = 0x3b800000"),
        "贴花 dt 门 2^-8"
    );
    assert!(stat.contains("[0x6f9517a0] = 0x3e800000"), "抖动 0.25f");
    assert!(stat.contains("[0x6f9654a0] = 0x3f400000"), "抖动 0.75f");
    assert!(stat.contains("[0x6f95ad98] = 0x40000000"), "+2.0f");
    // §5 专用 RNG 槽：文件无映射（开局状态＝证据洞，消费注记二登记）
    assert!(stat.contains("0x6fbf16a0 文件映射=无"));
    assert!(stat.contains("0x6f019203"), "imm32 引用四站之一未定性");
    // 钳制常量按值定义、位型只在此断言
    assert_eq!(TEXTTAG_FADE_CLAMP.to_bits(), 0x3F7D_70A4);
    assert_eq!(0.003_906_25f32.to_bits(), 0x3B80_0000);
    assert_eq!(256.0f32.to_bits(), 0x4380_0000);
}

// ══════════════════════════════ E7 (a) TextTag 逐帧推进 ══════════════════════════════

/// T1 池向量：合成 5 记录池（其余 95 槽保持 destroyed=0x10，与引擎 100 槽走同一 0x12 跳过门），
/// 两轮推进 dt=5.0／15.0，逐条对拍 emu 摘要 T1 的 19 检读数。
#[test]
fn e7_texttag_advance_pool_vectors() {
    let mut pool = TextTagPool::new();
    pool.free_stack.clear(); // 探针池空闲 vector 初空（与真实池差异＝消费注记二的池级注记）
    pool.slots[0] = mk_rec(0x19, 0.0, 100.0, 90.0, 0xAA, 0xFF, 0); // 已销毁（0x1|0x8|0x10）
    pool.slots[1] = mk_rec(0x9, 10.0, 100.0, 90.0, 0xAA, 0xFF, 1); // Permanent
    pool.slots[2] = mk_rec(0x1, 85.0, 100.0, 90.0, 200, 200, 2); // 淡出（恰等 fadepoint）
    pool.slots[3] = mk_rec(0x1, 100.0, 100.0, 90.0, 0x55, 0xFF, 3); // 越 lifespan → 销毁
    pool.slots[4] = mk_rec(0x1, 99.9, 100.0, 90.0, 0x80, 0x80, 4); // 边界销毁
    pool.active_count = 4; // 探针 mgr+0x14＝非 bit4 计数

    // 第一轮 dt=5
    pool.advance(5.0);
    assert_eq!(
        pool.slots[0].age.to_bits(),
        0.0f32.to_bits(),
        "T1.skip-destroyed 已销毁槽不推进"
    );
    assert_eq!(
        pool.slots[1].age, 15.0,
        "T1.permanent.age rec1 自身 10+5=15"
    );
    assert_eq!(
        (pool.slots[1].color >> 24) & 0xFF,
        0xFF,
        "T1.permanent.alpha +0x27←+0x28"
    );
    assert_eq!(pool.slots[2].age, 90.0, "T1.fade.eq-fp-age 85+5=90");
    assert_eq!(
        (pool.slots[2].color >> 24) & 0xFF,
        200,
        "T1.fade.eq-fp-noalpha age==fadepoint → comiss jbe 跳过，不淡出"
    );
    assert_ne!(
        pool.slots[3].flags & TT_FLAG_DESTROYED,
        0,
        "T1.destroy.bit4（首轮 105≥100）"
    );
    assert_ne!(
        pool.slots[4].flags & TT_FLAG_DESTROYED,
        0,
        "rec4 首轮 104.9≥100 同销"
    );
    assert_eq!(pool.free_stack, vec![3, 4], "首轮销毁压序（esi 升序遍历）");

    // 第二轮 dt=15：rec2（90+15=105≥100）销毁
    pool.advance(15.0);
    assert_eq!(
        pool.active_count, 1,
        "T1.destroy.active 初值 4，销毁 rec2/3/4 −3"
    );
    assert_eq!(
        pool.free_stack,
        vec![3, 4, 2],
        "T1.destroy.freelist 空闲表=[3, 4, 2]（LIFO 尾插）"
    );
    assert_eq!(
        pool.frame_delete_count, 3,
        "T1.destroy.dtor vt+4 析构被调 3 次（frame 非零镜像）"
    );

    // T1.destroy.double 双销拦截
    let (free_before, active_before) = (pool.free_stack.len(), pool.active_count);
    assert!(!pool.destroy_text_tag(3));
    assert_eq!(pool.free_stack.len(), free_before);
    assert_eq!(pool.active_count, active_before);

    // T1.lookup.h100：h≥100 → 0
    assert!(
        pool.get(100).is_none(),
        "FUN_6f8770e0(100)=0（cmp eax,0x64 jb）"
    );
}

/// T1.fade 独立向量：淡出核 FUN_6f878260 直接对拍（rec 形参；六组读数全部机械取自 emu 摘要）。
#[test]
fn e7_texttag_fade_core_vectors() {
    // (tag, age, fp, lsp, base, expect)——expect 与摘要「got=N expect=N」逐字对齐
    let cases: [(&str, f32, f32, f32, u32, u32); 6] = [
        ("eq-fp", 90.0, 90.0, 100.0, 200, 90), // age==fp → jbe 跳过，alpha 不变（初 0x5A=90）
        ("just-over", 90.001953125, 90.0, 100.0, 200, 198), // t≈0.9998 → clamp 0.99 → trunc(200×0.99)
        ("near-end", 99.90625, 90.0, 100.0, 128, 1),        // t=0.009375 → trunc(128×0.009375)=1
        ("crossed-lsp", 105.0, 90.0, 100.0, 255, 0),        // t<0 → clamp 0
        ("neg-span", 25.0, 20.0, 10.0, 200, 198),           // fp>lsp：t=1.5 → clamp 0.99 → 198
        ("nan-age", f32::NAN, 90.0, 100.0, 200, 90),        // NaN 无序 → jbe 跳过，不变
    ];
    for (tag, age, fp, lsp, base, expect) in cases {
        let mut rec = mk_rec(TT_FLAG_ACTIVE, age, lsp, fp, 0x5A, base, 0);
        TextTagRecord::fade_core(&mut rec);
        assert_eq!((rec.color >> 24) & 0xFF, expect, "T1.fade.{tag}");
    }
    // 隐藏位（bit2）不进跳过门：隐藏的照常老化
    let rec = mk_rec(TT_FLAG_ACTIVE | 0x4, 0.0, 100.0, 90.0, 0xAA, 0xFF, 0);
    let mut pool = TextTagPool::new();
    pool.slots[0] = rec;
    pool.advance(5.0);
    assert_eq!(
        pool.slots[0].age, 5.0,
        "bit2 隐藏不跳过（0x12 门不含 bit2）"
    );
    // Suspended（bit1）跳过
    let mut pool2 = TextTagPool::new();
    pool2.slots[0] = mk_rec(
        TT_FLAG_ACTIVE | TT_FLAG_SUSPENDED,
        0.0,
        100.0,
        90.0,
        0xAA,
        0xFF,
        0,
    );
    pool2.advance(5.0);
    assert_eq!(
        pool2.slots[0].age.to_bits(),
        0.0f32.to_bits(),
        "bit1 Suspended 跳过"
    );
    assert_eq!(TT_SKIP_MASK, TT_FLAG_SUSPENDED | TT_FLAG_DESTROYED);
}

// ══════════════════════════════ E8 (b) 贴花相位推进 ══════════════════════════════

/// T2 全量向量：V1 两帧 0→1／V2 暂停钳／V3 切换帧不连推／V4 单帧完结链／V5 dt 恰等门／
/// V6 一 tick／V7 无图像门／tick 模型组（读数逐条机械取自 emu 摘要 T2）。
#[test]
fn e8_ubersplat_phase_advance_vectors() {
    let mut mgr = ImageSplatManager::new();

    // V1 相位 0→1（两帧各 1s；birth=512 paused=256）
    mgr.ubersplats
        .push(mk_ubersplat(0, 0, 5, 512, 256, false, 0));
    assert!(mgr.advance_ubersplat(0, 1.0), "V1.mid ret=1");
    assert_eq!(mgr.ubersplats[0].phase_start_tick, 256, "V1.mid +4=256");
    assert_eq!(mgr.ubersplats[0].phase_4c, 0, "V1.mid 相位=0");
    assert!(mgr.advance_ubersplat(0, 1.0), "V1.flip ret=1");
    assert_eq!(mgr.ubersplats[0].phase_start_tick, 512, "V1.flip +4=512");
    assert_eq!(mgr.ubersplats[0].phase_4c, 1, "V1.flip 相位=1");

    // V2 相位 1 暂停支：+4 钳到 birth
    mgr.ubersplats
        .push(mk_ubersplat(256, 0, 5, 512, 256, true, 1));
    assert!(mgr.advance_ubersplat(1, 1.0), "V2.paused ret=1");
    assert_eq!(
        mgr.ubersplats[1].phase_start_tick, 512,
        "V2.paused +4=512（钳到 birth）"
    );
    assert_eq!(mgr.ubersplats[1].phase_4c, 1, "V2.paused 相位=1");

    // V3 相位 1→2（非暂停，一帧跨过；切换帧 jmp ⇒ 不连推 decay，total=1024 仅保险）
    mgr.ubersplats
        .push(mk_ubersplat(256, 1024, 5, 256, 256, false, 1));
    assert!(mgr.advance_ubersplat(2, 2.0), "V3.to2 ret=1");
    assert_eq!(
        mgr.ubersplats[2].phase_start_tick, 768,
        "V3.to2 +4=768（256+512=768）"
    );
    assert_eq!(mgr.ubersplats[2].phase_4c, 2, "V3.to2 相位=2");

    // V4 相位 2 完结（DestroyImage 事件＋复位＋返 0）；内建图像槽给真图像以镜像销毁链
    let img = mgr.create_image(
        "ReplaceableTextures\\Splats\\Force01",
        4.0,
        4.0,
        0.0,
        0.0,
        0.0,
        0.0,
        2.0,
        2.0,
        0.0,
        4,
    );
    assert_ne!(img, -1);
    mgr.ubersplats
        .push(mk_ubersplat(768, 1024, img, 0, 0, false, 2));
    let img_flags_before = mgr.image(img).unwrap().flags;
    assert_ne!(img_flags_before & IMG_FLAG_OCCUPIED, 0);
    let releases_before = mgr.tex_release_count;
    assert!(!mgr.advance_ubersplat(3, 1.0), "V4.done ret=0");
    assert_eq!(mgr.ubersplats[3].image_slot, -1, "V4.done img=0xffffffff");
    assert_eq!(mgr.ubersplats[3].phase_start_tick, 0, "V4.done +4=0");
    assert_eq!(
        mgr.image(img).unwrap().flags & IMG_FLAG_OCCUPIED,
        0,
        "V4.destroyimg DestroyImage(rec+0x2c=5) 清 bit0"
    );
    assert_eq!(
        mgr.tex_release_count,
        releases_before + 1,
        "完结站释纹理引用"
    );

    // V5 dt 门（恰等 2^-8 → 跳过）
    mgr.ubersplats
        .push(mk_ubersplat(100, 0, 5, 512, 0, false, 0));
    assert!(mgr.advance_ubersplat(4, 0.003_906_25), "V5.gate-eq ret=1");
    assert_eq!(
        mgr.ubersplats[4].phase_start_tick, 100,
        "V5.gate-eq +4=100（dt≤2^-8 不推进）"
    );

    // V6 小 dt 一 tick
    assert!(mgr.advance_ubersplat(4, 0.005), "V6.one-tick ret=1");
    assert_eq!(
        mgr.ubersplats[4].phase_start_tick, 101,
        "V6.one-tick +4=101（tick=trunc(0.005×256)=1）"
    );

    // V7 无内建图像（+0x2c==−1）→ 门拦
    mgr.ubersplats
        .push(mk_ubersplat(100, 0, -1, 512, 0, false, 0));
    assert!(mgr.advance_ubersplat(5, 1.0), "V7.no-img ret=1");
    assert_eq!(
        mgr.ubersplats[5].phase_start_tick, 100,
        "V7.no-img +4=100（门 [rec+0x2c]!=-1 不过）"
    );

    // 模型对拍：tick 换算（T2.tick 模型组）
    for (dt, expect) in [
        (0.005f32, 1),
        (0.003_906_25, 1),
        (1.0, 256),
        (2.0, 512),
        (0.0039, 0),
    ] {
        assert_eq!(
            cvttss2si_i32(dt * 256.0),
            expect,
            "T2.tick.{dt}（×256 截断）"
        );
    }
}

/// 宿主链：集合推进 FUN_6f7426d0——**逆序** `count-1..0` 遍历（E-0300 增补十五 §A.1／
/// 增补十六 C8；2026-12-09 FHDECAL-W 按 E-0313 增补（FXENV-EV3）E13 翻面——原「按记录序
/// 遍历」只对单条完结成立）、完结记录下标压 ubersplat_free（E5 D2 已载同一张 LIFO 空闲表
/// 的弹出序与 DestroyUbersplat 入表序）。同帧多条完结的压尾序见
/// `battle_fx_env_e0313e` V-E13-11。
#[test]
fn e8_ubersplat_collection_completion_reuse() {
    let mut mgr = ImageSplatManager::new();
    // rec0：phase=2、image_slot=5（非 −1 过门①；images 空表 destroy_image 缺槽早退＝安全面），
    // 一帧即完结；rec1：未完结
    mgr.ubersplats
        .push(mk_ubersplat(1024, 1024, 5, 0, 0, false, 2));
    mgr.ubersplats
        .push(mk_ubersplat(0, 4096, 5, 512, 0, false, 0));
    mgr.advance_ubersplats(1.0);
    assert_eq!(mgr.ubersplats[0].phase_start_tick, 0, "完结记录复位 +4=0");
    assert_eq!(mgr.ubersplats[0].image_slot, -1, "完结记录 img=−1");
    assert_eq!(
        mgr.ubersplat_free,
        vec![0],
        "完结下标压复用表（E5 D2 LIFO 空闲表同体）"
    );
    // 复用表弹出：下一条 CreateUbersplat 复用槽 0（既有 create 路径，非本刀新增）
    mgr.ubersplat_table
        .insert_row(war3::world_runtime::fx_env::image_splat::UberSplatDataRow {
            name: "T".into(),
            comment: String::new(),
            dir: String::new(),
            file: "x".into(),
            texture_path: "x".into(),
            scale: 1.0,
            birth_time: 0.0,
            pause_time: 0.0,
            decay: 1.0,
            blend_mode: 0,
            start_color: 0,
            middle_color: 0,
            end_color: 0,
            sound: String::new(),
        });
    let h = mgr.create_ubersplat(0.0, 0.0, "T", 0, 0, 0, 0, false, false);
    assert_eq!(h, 0, "完结槽经空闲表复用");
    assert!(mgr.ubersplat_free.is_empty());
}

// ══════════════════════════════ E9 (e) 闪电几何生成 ══════════════════════════════

/// T3 模型（Python 逐句转录）：引擎真字节 74/74 对拍过的预期值机械来源——
/// `probe_e0313b_fxenv_ev2_emu.py::run_t3`。乘序＝d×i 先、×inv 后两步 f32；
/// 结合序＝先 A 加基向量、再原地逐分量加噪声（契约 D 节文字，向量只钉 A=0 对角支）。
fn geo3_expected_points() -> Vec<[f32; 3]> {
    let mut rng = TableRng::from_seed(0x1234_5678);
    let (ax, ay, az) = (0.0f32, 0.0f32, 0.0f32);
    let (bx, _by, _bz) = (100.0f32, 0.0f32, 0.0f32);
    let avg_seg_len = 20.0f32;
    let noise_scale = 0.5f32;
    let dx = bx - ax;
    let dy = 0.0f32 - ay;
    let dz = 0.0f32 - az;
    let l2 = dx * dx + dy * dy + dz * dz;
    let len = (f64::from(l2).sqrt()) as f32;
    let n = cvttss2si_i32(len / avg_seg_len + 2.0f32) + 1;
    let inv = 1.0f32 / ((n - 1) as f32);
    let nsl = noise_scale * len;
    let mut pts = Vec::new();
    for i in 0..n {
        if i == 0 {
            pts.push([ax, ay, az]);
            continue;
        }
        if i == n - 1 {
            pts.push([bx, 0.0, 0.0]);
            continue;
        }
        let mut nz = [0.0f32; 3];
        for v in &mut nz {
            let r = rng.next_u32();
            let f = f32::from_bits((r & 0x007F_FFFF) | 0x3F80_0000);
            *v = if r & 0x8000_0000 != 0 {
                2.0f32 - f
            } else {
                f - 2.0f32
            };
        }
        let fi = i as f32;
        let mut p = [ax + dx * fi * inv, ay + dy * fi * inv, az + dz * fi * inv];
        p[0] += nz[0] * nsl;
        p[1] += nz[1] * nsl;
        p[2] += nz[2] * nsl;
        pts.push(p);
    }
    pts
}

/// T3 4/4：段点数 8／8 点逐位（含噪声）／RNG 末状态 {0xee721ed6, 0x34708874}／步进 3×(n−2)。
#[test]
fn e9_lightning_geometry_vectors() {
    // 摘要 T3 三读数机械引用
    let emu = String::from_utf8_lossy(&read_evidence(
        "evidence/summaries/e0313b-fxenv-ev2-emu.txt",
    ))
    .into_owned();
    assert!(emu.contains("T3.count 段点数=8（模型 trunc(100/20+2)+1=8）"));
    assert!(emu.contains("T3.rng-state 末状态 {0xee721ed6, 0x34708874}"));
    assert!(emu.contains("T3.rng-steps 步进 3×6 次"));

    let mut mgr = LightningManager::new();
    let rec = LightningRecord {
        start: [0.0, 0.0, 0.0],
        end: [100.0, 0.0, 0.0],
        avg_seg_len: 20.0,
        width: 10.0,
        color: 0xFF80_4020,
        noise_scale: 0.5,
        tex_coord_scale: 2.0,
        duration: 3.0,
        dirty: true,
        points: Vec::new(),
        verts_b: Vec::new(),
        uv: Vec::new(),
        index_words: Vec::new(),
        uv_phase: 0.0,
        texture_path: None,
        active: true,
        strip_slot80: 0,
        strip_callback: 0,
        strip_callback_ctx: 0,
    };
    mgr.records.push(rec.clone());
    // 专用 RNG＝显式输入（不设开局默认；E-0322 init 钉值 0x12345678）
    mgr.seed_segment_rng(0x1234_5678);
    let rng0 = mgr.segment_rng.expect("seeded");
    assert_eq!(
        (rng0.value, rng0.index_word),
        (0x1234_5678, 0x7C74_6084),
        "init(0x12345678) 钉值（E-0322；emu T3 头注）"
    );

    let pts = mgr.generate_geometry(1).expect("generated");
    // T3.count
    assert_eq!(pts.len(), 8, "段点数=8（模型 trunc(100/20+2)+1=8）");
    // T3.points：8 点逐位一致（含噪声扰动）
    let expect = geo3_expected_points();
    assert_eq!(expect.len(), 8);
    for i in 0..8 {
        for c in 0..3 {
            assert_eq!(
                pts[i][c].to_bits(),
                expect[i][c].to_bits(),
                "T3.pt{i}[{c}] 逐位（got={} expect={}）",
                pts[i][c],
                expect[i][c]
            );
        }
    }
    assert_eq!(pts[0], [0.0, 0.0, 0.0], "pts[0]=A");
    assert_eq!(pts[7], [100.0, 0.0, 0.0], "pts[n−1]=B");
    // T3.rng-state＋步进 3×(n−2)=18
    let rng1 = mgr.segment_rng.expect("still seeded");
    assert_eq!(
        (rng1.value, rng1.index_word),
        (0xEE72_1ED6, 0x3470_8874),
        "末状态 {{0xee721ed6, 0x34708874}}"
    );

    // E12（EV3 B 节定谳，取代本窗原「未播种返 None」段）：专用 RNG 槽开局 {0,0}
    // ＝播种站 FUN_6f019200 init(0)、CRT 表 0x6f9509c8 注册＝BSS 零态。
    let mut mgr2 = LightningManager::new();
    let r0 = mgr2.segment_rng.expect("E12 开局默认已播种");
    assert_eq!(
        (r0.value, r0.index_word),
        (0x0000_0000, 0x0000_0000),
        "开局 {{0,0}}（emu S.pre-init/post-crt-init/init0-model）"
    );
    mgr2.records.push(rec);
    assert!(mgr2.generate_geometry(1).is_some(), "默认开局可生成");
}

// ══════════════════════════════ E10 (c) ctor 初值与写核注记 ══════════════════════════════

/// T4 ctor 九站机械解析＋引擎钉值断言＋产品零初始化一致性（U-8）。
/// 产品 `FloatStatAttr::default()` 与 `write_diff` 行为面**保持不动**（见消费注记二）。
#[test]
fn e10_ctor_pins_and_product_parity() {
    // T4 九站 [PASS] 机械解析（emu 摘要 T4 节逐行）
    let emu = String::from_utf8_lossy(&read_evidence(
        "evidence/summaries/e0313b-fxenv-ev2-emu.txt",
    ))
    .into_owned();
    for gate in [
        "ctor.scale-vt",
        "ctor.scale-base0",
        "ctor.scale-veleval",
        "ctor.isday-vt",
        "ctor.isday-base0",
        "ctor.isday-veleval",
        "ctor.tod-elemctor-arg",
        "ctor.pool-embed",
        "tod-elemctor",
    ] {
        let line = format!("[PASS] {gate}");
        assert!(emu.contains(&line), "missing T4 gate: {gate}");
    }

    // 引擎钉值：三属性对象 ctor 初值 {base 0, vel −1, eval −1}（E 节；位型只在此断言）
    assert_eq!((-1.0f32).to_bits(), 0xBF80_0000, "vel/eval = −1 位型");
    assert_eq!(0.0f32.to_bits(), 0x0000_0000, "base = 0 位型");
    // TIME_OF_DAY 格元素 ctor {0.0, −1, −1} ⇒ 开局 0.0；is_day {0, −1, −1} ⇒ 开局 0
    // U-8 闭：与产品零初始化一致
    let dn = DayNightState::new();
    assert_eq!(
        dn.time_of_day.to_bits(),
        0.0f32.to_bits(),
        "TIME_OF_DAY 开局 0.0"
    );
    assert_eq!(dn.is_day, 0, "is_day 开局 0");

    // 产品等价约定保持不动：FloatStatAttr::default() = {1.0, 0, 0}
    // （引擎 {0,−1,−1} 开局读数未取证＝消费注记二新未决项；不得改成 {0,−1,−1}）
    let dflt = FloatStatAttr::default();
    assert_eq!((dflt.base, dflt.vel, dflt.eval), (1.0, 0.0, 0.0));
    // A1 向量方向：diff = 新−旧（target − cur）——行为面以机器向量为准保持
    let mut attr = FloatStatAttr {
        base: 1.0,
        vel: 0.0,
        eval: 0.0,
        lo: -f32::MAX,
        hi: f32::MAX,
    };
    let diff = attr.write_diff(2.5);
    assert_eq!(
        diff.to_bits(),
        0x3FC0_0000,
        "A1 行 1：写 2.5 差报 diff=1.5（新−旧）"
    );
    assert_eq!((attr.base, attr.vel, attr.eval), (2.5, 0.0, 0.0));
}

// ══════════════════════════════ (d) 帧推进入口 ══════════════════════════════

/// FxEnvState::advance_frame：中段序＝先池₁ TextTag 推进、再贴花相位推进；
/// 接线（dt=IdleTick 累计＋帧尾清零）不在本刀（消费注记二未接项）。
#[test]
fn d0_fx_env_advance_frame_entry() {
    let mut fx = FxEnvState::default();
    // TextTag：一轮内同时老化并淡出
    let h = fx.texttags.create_text_tag();
    assert_eq!(h, 99, "池逆序 99→0 首弹");
    fx.texttags.set_permanent(h, false);
    fx.texttags.set_age(h, 95.0);
    fx.texttags.set_lifespan(h, 100.0);
    fx.texttags.set_fadepoint(h, 90.0);
    // 贴花：birth=256（1s），一帧 1s 推进半程
    fx.image_splat
        .ubersplats
        .push(mk_ubersplat(0, 4096, 5, 256, 0, false, 0));

    fx.advance_frame(1.0);
    let rec = fx.texttags.get(h).unwrap();
    assert_eq!(rec.age, 96.0, "TextTag age += dt");
    assert_eq!((rec.color >> 24) & 0xFF, 102, "淡出 trunc(255×0.4)=102");
    assert_eq!(
        fx.image_splat.ubersplats[0].phase_start_tick, 256,
        "贴花 +4 += tick"
    );
    assert_eq!(fx.image_splat.ubersplats[0].phase_4c, 1, "贴花相位 0→1");
    // 昼夜状态不受帧推进触碰（本入口只覆盖 TextTag＋贴花）
    assert_eq!(fx.daynight.time_of_day.to_bits(), 0.0f32.to_bits());
}
