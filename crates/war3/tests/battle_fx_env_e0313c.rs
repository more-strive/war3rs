//! E-0313 增补（FXENV-EV3）落码契约 **E9b／E12** 验收套件
//! （2026-12-07 FXENV-W4 纯消费写码窗；零 REA job、零 War3.exe 启动/attach）。
//!
//! 权威面：`docs/evidence/e0313.md`「增补（FXENV-EV3）」A／B 节＋F 节契约表 E9b/E12 行
//! ＋「消费注记二」未决③⑤闭；验收向量：`evidence/summaries/e0313c-fxenv-ev3-emu.txt`
//! （S 4／F 5／U 16／M 2＝本窗相关 27 检；L/Q5/S2 非本窗面不消费）；
//! 静态字节钉 `evidence/summaries/e0313c-fxenv-ev3-static.txt` §3/§4 作文档锚。
//! 模型逐句转录自 `evidence/parsers/probe_e0313c_fxenv_ev3_emu.py`
//! （`rng_step_model`→产品 `TableRng`〔e0328 套件已锁核〕、`geo_points_model`、
//! `uv_pairs_model`、`blend_model`）；摘要钉值字面量逐条机械引用。

#![allow(dead_code)]

mod common;

use war3::script_runtime::jass_rng::TableRng;
use war3::world_runtime::fx_env::lightning::{LightningManager, LightningRecord};
use war3::world_runtime::fx_env::FxEnvState;

fn repo_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_evidence(rel: &str) -> Vec<u8> {
    std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

/// EV3 A 节 U 向量参数（探针 `run_u` 逐项）：非对角 A/B、ASL=20、NS=0.5、TCS=2.0、dur=3.0。
const U_A: [f32; 3] = [10.0, 20.0, 30.0];
const U_B: [f32; 3] = [110.0, 120.0, 30.0];
const U_ASL: f32 = 20.0;
const U_NS: f32 = 0.5;
const U_TCS: f32 = 2.0;
const U_DUR: f32 = 3.0;
/// E-0322 init 钉值（emu U 节 RNG 初态）。
const RNG0: (u32, u32) = (0x1234_5678, 0x7C74_6084);

/// EV3 U 向量记录合成（探针 `make_lightning_rec`：color=0xFF804020、dirty 参数化、
/// 各向量/相位清零）。`dirty=false` 变体由调用方改写。
fn ev3_record(dirty: bool) -> LightningRecord {
    LightningRecord {
        start: U_A,
        end: U_B,
        avg_seg_len: U_ASL,
        width: 10.0,
        color: 0xFF80_4020,
        noise_scale: U_NS,
        tex_coord_scale: U_TCS,
        duration: U_DUR,
        dirty,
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
    }
}

/// 生成核模型（探针 `geo_points_model` 逐句转录；EV3 非对角确认版：噪声幅度＝NS×len、
/// 基向量＝A+(d×i)×inv 先存、噪声原地逐分量加；乘序两步 f32）。
/// RNG 步进直接复用产品 [`TableRng`]（＝探针 `rng_step_model`，e0328 套件锁核）。
fn geo_points_model(rng: &mut TableRng) -> Vec<[f32; 3]> {
    let d = [U_B[0] - U_A[0], U_B[1] - U_A[1], U_B[2] - U_A[2]];
    let l2 = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
    let len = (f64::from(l2).sqrt()) as f32;
    let n = war3::world_runtime::fx_env::cvttss2si_i32(len / U_ASL + 2.0) + 1;
    let inv = 1.0f32 / ((n - 1) as f32);
    let nsl = U_NS * len;
    let mut pts = Vec::new();
    for i in 0..n as usize {
        if i == 0 {
            pts.push(U_A);
            continue;
        }
        if i == n as usize - 1 {
            pts.push(U_B);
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
        let bx = (d[0] * fi) * inv + U_A[0];
        let by = (d[1] * fi) * inv + U_A[1];
        let bz = (d[2] * fi) * inv + U_A[2];
        pts.push([bx + nz[0] * nsl, by + nz[1] * nsl, bz + nz[2] * nsl]);
    }
    pts
}

/// 混合模型（探针 `blend_model`：各自乘先行、加合成，两步 f32）。
fn blend_component(rec_v: f32, buf_v: f32) -> f32 {
    rec_v * 0.75 + buf_v * 0.25
}

/// UV/索引装配模型（探针 `uv_pairs_model`：内点 u=(float)edx×inv、v=0/1 交替；
/// 尾段常量覆写 4 对 (0,0.5)×2、(1.0,0.5)×2）。
fn uv_pairs_model(n: usize) -> Vec<[f32; 2]> {
    let inv = 1.0f32 / ((2 * n - 2) as f32);
    let mut pairs = vec![[0.0f32; 2]; 2 * n];
    for k in 0..n {
        let edx = 2 * k;
        let u = (edx as f32) * inv;
        pairs[edx] = [u, 0.0];
        pairs[edx + 1] = [u, 1.0];
    }
    pairs[0] = [0.0, 0.5];
    pairs[1] = [0.0, 0.5];
    pairs[2 * n - 2] = [1.0, 0.5];
    pairs[2 * n - 1] = [1.0, 0.5];
    pairs
}

// ══════════════════════════ E12（emu S 4/4）════════════════════════════════

/// S 节：专用 RNG 槽开局 {0,0}（播种站 FUN_019200 init(0)＝BSS 零态）＋T3 残留复现。
#[test]
fn e12_rng_initial_state_and_t3_contamination() {
    // 摘要 S 节四读数机械引用
    let emu = String::from_utf8_lossy(&read_evidence(
        "evidence/summaries/e0313c-fxenv-ev3-emu.txt",
    ))
    .into_owned();
    assert!(emu.contains("S.pre-init 初始化前槽=[0, 0]"));
    assert!(
        emu.contains("S.post-crt-init CRT 初始化（0x6f944720 全表）后槽={0x00000000, 0x00000000}")
    );
    assert!(emu.contains(
        "S.init0-model init(0) 模型={0x00000000, 0x00000000}（种子站 0x6f019200 push 0）"
    ));
    assert!(emu.contains(
        "S.t3-contamination {0x12345678,0x7c746084} 步进 18 次={0xee721ed6, 0x34708874}"
    ));

    // 开局默认＝{0,0}（消费注记二「不设默认」口径被 EV3 B 裁决取代）
    let mgr = LightningManager::new();
    let r = mgr.segment_rng.expect("E12 开局默认已播种");
    assert_eq!(
        (r.value, r.index_word),
        (0x0000_0000, 0x0000_0000),
        "开局 {{0,0}}＝播种站 FUN_6f019200 init(0)（BSS 零态）"
    );
    // init(0) 公式（E-0253 增补二·5）亦给 {0,0}
    let init0 = TableRng::from_seed(0);
    assert_eq!((init0.value, init0.index_word), (0, 0), "init(0)={{0,0}}");

    // S.t3-contamination：{0x12345678,0x7c746084} 步进 18 次＝旧 T4 geo.rng-slot-value 门值
    // （T3 单代 3×(n−2)=3×6=18 步；EV2 T4 记录值是同台复用残留的勘误定谳）
    let mut st = TableRng::from_state(RNG0.0, RNG0.1);
    for _ in 0..18 {
        st.next_u32();
    }
    assert_eq!(
        (st.value, st.index_word),
        (0xEE72_1ED6, 0x3470_8874),
        "18 步末态 {{0xee721ed6, 0x34708874}}（emu S.t3-contamination）"
    );
}

// ══════════════════════════ E9b 步① fmod 相位（emu F 5/5）═════════════════════

/// 经管理器壳跑每帧体，只读相位（dirty=0、点向量预置 2 点＝探针 `phase_vec` 形态）。
fn phase_after_advance(scale: f32, dt: f32, phase0: f32) -> u32 {
    let mut mgr = LightningManager::new();
    let mut rec = ev3_record(false);
    rec.tex_coord_scale = scale;
    rec.start = [0.0, 0.0, 0.0];
    rec.end = [1.0, 0.0, 0.0];
    rec.points = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
    rec.uv_phase = phase0;
    mgr.records.push(rec);
    mgr.advance(dt);
    mgr.records[0].uv_phase.to_bits()
}

#[test]
fn e9b_phase_vectors_f() {
    // F.v1：scale=2.0 dt=0.3 phase0=0.5 → 0x3f4ccccd（模型同值）
    let v = phase_after_advance(2.0, 0.3, 0.5);
    assert_eq!(v, 0x3F4C_CCCD, "F.v1-scale2");
    // F.v1b：wrap 向量 dt=0.6 phase0=1.7 → 0x3e9999a0
    let v = phase_after_advance(2.0, 0.6, 1.7);
    assert_eq!(v, 0x3E99_99A0, "F.v1b-wrap");
    // F.v2：scale=0 → 清 0（ucomiss 相等支，±0 同判）
    let v = phase_after_advance(0.0, 0.5, 0.75);
    assert_eq!(v, 0, "F.v2-zero-clear");
    // F.v3：scale=NaN → 走 fmod 支，结果 NaN
    let v = phase_after_advance(f32::NAN, 0.5, 0.25);
    assert_eq!(v & 0x7F80_0000, 0x7F80_0000, "F.v3-nan-fmod 指数全 1");
    assert_ne!(v & 0x007F_FFFF, 0, "F.v3-nan-fmod 尾数非零");
    // F.v4：负 dt → fmod 保号 0xbe99999a（无钳制）
    let v = phase_after_advance(2.0, -0.5, 0.2);
    assert_eq!(v, 0xBE99_999A, "F.v4-neg-dt");
}

// ════════════════ E9b 步②③ 每帧链路（emu U 16/16，三帧）══════════════════

#[test]
fn e9b_perframe_chain_u() {
    // 摘要 U 节读数机械引用
    let emu = String::from_utf8_lossy(&read_evidence(
        "evidence/summaries/e0313c-fxenv-ev3-emu.txt",
    ))
    .into_owned();
    for pin in [
        "U.frame1-rng RNG 末态 {0xd050bd26, 0x78b07c08}",
        "U.frame2-rng RNG 末态 {0x05e9f8ce, 0x18641444}",
        "U.cache-hit-uv 缓存命中（2n==[+0x68]）→ UV 不重建（canary 保留）",
        "U.vecB-zero 向量 B（+0x58）= 2·n×12B 全零",
    ] {
        assert!(emu.contains(pin), "摘要钉值缺失: {pin}");
    }

    let mut mgr = LightningManager::new();
    mgr.set_segment_rng_state(RNG0.0, RNG0.1);
    mgr.records.push(ev3_record(true));
    let n = 10usize; // trunc(100/20+2)+1（|d|=sqrt(100²+100²)≈141.42，141.42/20≈7.07→9+1）

    // ── 帧一（dirty=1）：gen1 重生成 → UV 装配 → 清脏 → gen2 缓冲 → blend ──
    mgr.advance(0.1);
    let mut model_rng = TableRng::from_state(RNG0.0, RNG0.1);
    let pts1 = geo_points_model(&mut model_rng);
    let pts2 = geo_points_model(&mut model_rng); // 同流继续＝gen2
    assert_eq!(pts1.len(), n, "n=10（探针 U.frame1-count 同参数）");

    let rec = &mgr.records[0];
    // 点列逐位：[0]=A 原值（锚定），i≥1＝blend(pts1, pts2)
    assert_eq!(rec.points[0], U_A, "U.point0-anchored 点 0=A 原值");
    for i in 1..n {
        for c in 0..3 {
            let want = blend_component(pts1[i][c], pts2[i][c]);
            assert_eq!(
                rec.points[i][c].to_bits(),
                want.to_bits(),
                "U.frame1-points [{i}][{c}]"
            );
        }
    }
    assert_eq!(rec.points.len(), n, "U.frame1-count count=cap=n");
    // RNG 末态（每代 3×(n−2)=24 步，两代 48 步；模型同流。摘要行注释「3×(n−2)=9 步」
    // 为笔误——钉值本身与 48 步全链一致，勘误候选归 E-0313 取证归属窗）
    assert_eq!(
        (
            mgr.segment_rng.as_ref().unwrap().value,
            mgr.segment_rng.as_ref().unwrap().index_word
        ),
        (model_rng.value, model_rng.index_word),
        "RNG 与模型同流"
    );
    assert_eq!(
        (
            mgr.segment_rng.as_ref().unwrap().value,
            mgr.segment_rng.as_ref().unwrap().index_word
        ),
        (0xD050_BD26, 0x78B0_7C08),
        "U.frame1-rng {{0xd050bd26, 0x78b07c08}}"
    );
    // UV 对逐位（20 对）＋缓存字段
    let want_uv = uv_pairs_model(n);
    assert_eq!(rec.uv.len(), 2 * n, "U.uv-cache count=cap=2n");
    for k in 0..2 * n {
        assert_eq!(
            (rec.uv[k][0].to_bits(), rec.uv[k][1].to_bits()),
            (want_uv[k][0].to_bits(), want_uv[k][1].to_bits()),
            "U.uv-pairs pair[{k}]"
        );
    }
    // 索引字身份序 0..2n−1
    assert_eq!(
        rec.index_words,
        (0..(2 * n) as u16).collect::<Vec<_>>(),
        "U.idx-words 索引字=身份序"
    );
    // 向量 B（+0x58）：2n 项全零（resize 零填充，本帧体不写值）
    assert_eq!(rec.verts_b.len(), 2 * n, "U.vecB-zero count=2n");
    assert!(
        rec.verts_b.iter().all(|v| v == &[0.0f32; 3]),
        "U.vecB-zero 全零"
    );
    assert!(!rec.dirty, "U.dirty-cleared 帧尾脏位清 0");
    // 全局缓冲惰初始化（产品＝首用分配；U.buf-init cap=n）
    assert_eq!(mgr.blend_buffer.len(), n, "U.buf-init 缓冲 cap=n");

    // ── 帧二（dirty=0）：仅 gen3+blend（逐帧抖动）──
    mgr.advance(0.1);
    let pts3 = geo_points_model(&mut model_rng);
    let rec = &mgr.records[0];
    let prev: Vec<[f32; 3]> = {
        // 帧一预期点列（blend 后）作为帧二基线
        (0..n)
            .map(|i| {
                if i == 0 {
                    U_A
                } else {
                    [
                        blend_component(pts1[i][0], pts2[i][0]),
                        blend_component(pts1[i][1], pts2[i][1]),
                        blend_component(pts1[i][2], pts2[i][2]),
                    ]
                }
            })
            .collect()
    };
    for i in 0..n {
        for c in 0..3 {
            let want = if i == 0 {
                prev[i][c]
            } else {
                blend_component(prev[i][c], pts3[i][c])
            };
            assert_eq!(
                rec.points[i][c].to_bits(),
                want.to_bits(),
                "U.frame2-points [{i}][{c}]"
            );
        }
    }
    assert_eq!(
        (
            mgr.segment_rng.as_ref().unwrap().value,
            mgr.segment_rng.as_ref().unwrap().index_word
        ),
        (0x05E9_F8CE, 0x1864_1444),
        "U.frame2-rng {{0x05e9f8ce, 0x18641444}}（仅一代）"
    );

    // ── 帧三（置脏＋UV canary）：缓存命中 → UV 不重建、点仍抖动（genR→genB）──
    mgr.records[0].dirty = true;
    mgr.records[0].uv[3] = [7.0, 8.0]; // canary（探针 U.cache-hit-uv 同位）
    mgr.advance(0.1);
    let pts_r = geo_points_model(&mut model_rng); // 重生成 rec 点（genR）
    let pts_b = geo_points_model(&mut model_rng); // 缓冲二次生成（genB）
    let rec = &mgr.records[0];
    assert_eq!(rec.uv[3], [7.0, 8.0], "U.cache-hit-uv canary 保留");
    for i in 0..n {
        for c in 0..3 {
            let want = if i == 0 {
                U_A[c]
            } else {
                blend_component(pts_r[i][c], pts_b[i][c])
            };
            assert_eq!(
                rec.points[i][c].to_bits(),
                want.to_bits(),
                "U.cache-hit-points [{i}][{c}]"
            );
        }
    }
    assert!(!rec.dirty, "U.cache-hit-dirty 脏位清 0");
}

// ════════════════ E9b 壳逆序遍历与旗跳过（emu M 2/2）════════════════════════

#[test]
fn e9b_shell_reverse_order_m() {
    // 摘要 M 节读数机械引用
    let emu = String::from_utf8_lossy(&read_evidence(
        "evidence/summaries/e0313c-fxenv-ev3-emu.txt",
    ))
    .into_owned();
    assert!(emu.contains("M.order 处理序=[slot2, slot0]"));
    assert!(emu.contains("M.dt-value dt 以值传参进每帧体"));

    let mut mgr = LightningManager::new();
    // 三记录，旗表 [1,0,1]（slot1 inactive）；相位 0、TCS=2.0、点列空（dirty=0）
    for i in 0..3usize {
        let mut rec = ev3_record(false);
        rec.active = i != 1;
        rec.start = [0.0, 0.0, 0.0];
        rec.end = [1.0, 0.0, 0.0];
        rec.points = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
        mgr.records.push(rec);
    }
    mgr.advance(0.25);
    // M.order：逆序 dec 遍历 count−1→0，旗 0 跳过 → 处理序 [slot2, slot0]
    assert_eq!(
        mgr.advance_order_log,
        vec![2, 0],
        "M.order 处理序=[slot2, slot0]"
    );
    // M.dt-value：dt 值传参同值 → 两处理记录相位均 f32(0.25) 位型 0x3e800000
    let want = (0.25f32).to_bits();
    assert_eq!(mgr.records[2].uv_phase.to_bits(), want, "M.dt-value slot2");
    assert_eq!(mgr.records[0].uv_phase.to_bits(), want, "M.dt-value slot0");
    // 跳过记录整帧不参与（含相位推进）
    assert_eq!(mgr.records[1].uv_phase.to_bits(), 0, "slot1 旗=0 相位不动");
}

// ════════════════ 置脏站图与 Duration 读站约束（EV3 A/静态 §3）═══════════════

#[test]
fn e9b_dirty_station_map_and_duration_readonly() {
    let mut mgr = LightningManager::new();
    mgr.table
        .insert_row(war3::world_runtime::fx_env::lightning::LightningDataRow {
            name: "CLPB".into(),
            comment: String::new(),
            dir: "ReplaceableTextures\\Weather".into(),
            file: "Lightning.blp".into(),
            texture_path: Some("ReplaceableTextures\\Weather\\Lightning.blp".into()),
            avg_seg_len: 20.0,
            width: 10.0,
            color: 0xFFFF_FFFF,
            noise_scale: 0.5,
            tex_coord_scale: 2.0,
            duration: 3.0,
            valid: true,
        });
    let h = mgr.add_lightning_ex(
        Some("CLPB"),
        false,
        0.0,
        0.0,
        0.0,
        100.0,
        0.0,
        0.0,
        |_, _| true,
    );
    assert_eq!(h, 1);
    // Create（ctor 0x6f879f6f＋装填体三站）置脏
    assert!(mgr.records[0].dirty, "Create 置脏站");
    mgr.advance(0.1);
    assert!(!mgr.records[0].dirty, "每帧体重生成后清脏");
    let dur0 = mgr.records[0].duration.to_bits();
    // Move（端点写后两站 0x6f87a813/a836）置脏
    assert!(mgr.move_lightning_ex(h, false, 5.0, 5.0, 0.0, 105.0, 5.0, 0.0, |_, _| true));
    assert!(mgr.records[0].dirty, "Move 置脏站");
    mgr.advance(0.1);
    assert!(!mgr.records[0].dirty);
    // SetColor 核（FUN_6f87b1e0 仅写 [+0x38]）不置脏
    assert!(mgr.set_lightning_color(h, 1.0, 0.5, 0.25, 1.0));
    assert!(
        !mgr.records[0].dirty,
        "SetColor 不置脏（静态 §3 12 站无 SetColor 站）"
    );
    // Duration 无逐帧消费：多帧后位型不变
    mgr.advance(0.1);
    mgr.advance(0.1);
    assert_eq!(
        mgr.records[0].duration.to_bits(),
        dur0,
        "Duration(+0x44) 无逐帧消费"
    );
    // Destroy → active=false → advance 跳过（旗表 0）；账目轨迹为累计审计，验「不再增长」
    assert!(mgr.destroy_lightning(h));
    let logged = mgr.advance_order_log.len();
    mgr.advance(0.1);
    assert_eq!(mgr.advance_order_log.len(), logged, "销毁记录整帧不参与");
    let phase = mgr.records[0].uv_phase.to_bits();
    mgr.advance(0.1);
    assert_eq!(mgr.records[0].uv_phase.to_bits(), phase, "跳过记录相位不动");
}

// ════════════════ (d) 入口联动：advance_frame 含闪电尾段 ════════════════════

#[test]
fn d_advance_frame_includes_lightning_tail() {
    let mut fx = FxEnvState::default();
    fx.lightning.records.push(ev3_record(true));
    fx.advance_frame(0.1);
    // 环境总推进 FUN_6f770670 内序：贴花链（本例空）→ 闪电尾段 0x6f770705
    assert_eq!(fx.lightning.advance_order_log, vec![0], "壳处理了记录 0");
    let rec = &fx.lightning.records[0];
    assert_eq!(rec.points.len(), 10, "重生成 n=10");
    assert_eq!(rec.uv.len(), 20, "UV 装配 2n");
    assert!(!rec.dirty, "帧尾清脏");
    assert_eq!(fx.lightning.blend_buffer.len(), 10, "全局缓冲已填充");
}
