//! E-0291 消费刀验收：flush/q2 walker/批式装配链消费端形状
//! （RENDER-TRENDHEAD-W 消费窗，2026-12-19，台账 R223；R227 RENDER-Q2WIRE-W
//! 扩展＝取证注记二消费：分派体真界/六臂跳表/case5 直字段直呼定谳/四体
//! own-body 静态面＋case1/case3 门语义；R230 RENDER-Q2REC-W 扩展＝取证
//! 注记三消费：类型 5 生产方域＋水层 pass＋转发壳承载＋比较器键符号性
//! 勘正对拍；R231 RENDER-BANDLIFE-W 扩展＝取证注记五消费：带生命周期
//! 注记对拍（q1/q2 带身份/拆卸链/登记链三源/五登记体 append 站序/k0
//! 繁路 q1 带生产方——母本 `evidence/summaries/render-q2band-ev2.txt`
//! B1–B6/C1–C8·479/479）。
//!
//! 权威面＝`docs/evidence/e0291.md` 事实①②③＋取证注记二（R225）＋取证
//! 注记三（R229·摘要 `evidence/summaries/render-q2rec-prod-ev.txt` 双跑同
//! 哈希 1dd9755b…4850）＋raw
//! `evidence/raw/out-20261119002526-e0291b-walkers-hl1x.json`
//! normalized_result（`FUN_6f138210`/`FUN_6f13a390` 伪码逐句＝本套件向量
//! 母本）＋raw `evidence/raw/out-20261118102644-e0274d-submit-sort-zb0y.json`
//! （`FUN_6f1378d0` 比较器伪码＝键符号性勘正母本）；色算/比较器/批可合判
//! =E-0274 既有消费面复用（`drawpass_e0274` 套件已锁）；`FUN_6f13ac00`
//! 定谳=E-0234 事实⑥（纯纹理通道装载器）。语料期望值取自既有语料机械解析
//! （菜单 8 模型单段域，E-0274 事实⑧），不取自本实现输出。消费窗零 REA
//! job。全量未跑（多窗口令）。

mod common;

use std::cmp::Ordering;
use std::path::Path;

use war3::model::MdlxModel;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::drawpass::batch::{
    batch_alpha_gate, batch_draw_plan, draw_path, first_visible_trip, q2_budget,
    q2_case1_value_gate, q2_case1_walk_plan, q2_case3_plan, q2_dispatch, q2_record_layout,
    q2_type5_produce, q2_walk_plan, trip_color_of, water_layer_submission_plan, BatchDrawPlan,
    BatchEmissionStep, DrawPath, Q2Case1EmissionStep, Q2Case1EmitterRecord, Q2Case3Plan,
    Q2CaseTail, Q2DrawCase, Q2RecordLayout, BAND_LIFE_ATEXIT_REG_STUBS, BAND_LIFE_LAZY_REG_SITES,
    BAND_LIFE_POOL_REG_STUBS, BAND_LIFE_REG_PUSH_SITES, BAND_LIFE_STUB_FARM, BAND_LIFE_STUB_SLOTS,
    BAND_LIFE_THUNK_BINDINGS, DYNAMIC_INIT_TABLE, FLUSH_CALLERS, FLUSH_RESET_COUNTERS,
    FLUSH_RESET_STA, FN_ATEXIT, FN_BAND_LAZY_HOST, FN_BATCH_DISPATCH, FN_BATCH_DRAW,
    FN_BATCH_STATE_RESET, FN_CELL_WORLD_POS, FN_IDX_SUBMIT, FN_IMMEDIATE_DRAW, FN_POOL_CTOR,
    FN_POSITION_TRANSFORM, FN_Q1_BAND_DTOR_STUB, FN_Q1_GROW_BAND, FN_Q1_GROW_QUERY,
    FN_Q1_PROD_GATE, FN_Q1_WALKER, FN_Q2_APPEND, FN_Q2_BAND_DTOR_STUB, FN_Q2_CASE4_TAIL_PRIM,
    FN_Q2_CMP, FN_Q2_GROW_BAND, FN_Q2_GROW_QUERY, FN_Q2_PROD_TYPE5, FN_Q2_REGISTER_BAND,
    FN_Q2_WALKER, FN_QSORT_IAT, FN_SEGMENT_TRIP_DRAW, FN_SLOT29_SUBMIT, FN_SPRITE_SUBMIT_HOST,
    FN_STREAM_SETUP, FN_TAIL_FLUSH, FN_TEX_CHANNEL_LOAD, FN_TRIP_COLOR, FN_TYPED_FREE_THUNK,
    FN_WATER_LAYER_DRAW, FN_WATER_LAYER_PASS, FN_WATER_LAYER_SHELL, MATERIAL_SLOT_OFF,
    MAT_TRIP_BASE_OFF, MAT_TRIP_COUNT_OFF, Q1_BAND_CAPACITY, Q1_BAND_COUNT, Q1_BAND_GRANULARITY,
    Q1_BAND_TAG, Q1_GROW_DEFAULT_GRANULARITY, Q1_PROD_CATEGORY_STRIDES, Q1_PROD_COUNT_INC_STA,
    Q1_PROD_SLOWPATH_STAS, Q1_PROD_STRIDE_LEA_STA, Q1_RECORD_BASE, Q1_RECORD_BASE_REFS,
    Q1_RECORD_STRIDE, Q1_WALKER_EXTENT, Q2_APPEND_CALLEES, Q2_APPEND_CALLERS, Q2_APPEND_EXTENT,
    Q2_APPEND_HOST_CALL_SITES, Q2_APPEND_ITER_HELPERS, Q2_APPEND_KEY_SOURCES,
    Q2_APPEND_KIND_SOURCES, Q2_APPEND_RET_STA, Q2_BAND_CAPACITY, Q2_BAND_GRANULARITY, Q2_BAND_TAG,
    Q2_BUDGET_MAX, Q2_CASE0_ARM_CALL_STA, Q2_CASE0_THIS_FROM_OFF, Q2_CASE1_CALL_STA,
    Q2_CASE1_EMIT_BASE_OFF, Q2_CASE1_EMIT_COUNT_OFF, Q2_CASE1_EMIT_INDEX_OFF, Q2_CASE1_EMIT_STRIDE,
    Q2_CASE1_REC_FIELD_OFF, Q2_CASE2_ANCHOR_STATIONS, Q2_CASE2_CALL_FAMILY, Q2_CASE2_CALL_SINGLES,
    Q2_CASE2_ONCE_GATE_FLAG, Q2_CASE2_ONES_FLOAT_POOL, Q2_CASE2_XMMWORD_BAND, Q2_CASE3_CALL_FAMILY,
    Q2_CASE3_NOSEG_OFFS, Q2_CASE3_RET_STAS, Q2_CASE4_CALL_STA, Q2_CASE4_OBJ_CALLTHIS_OFF,
    Q2_CASE4_OBJ_FNPTR_OFF, Q2_CASE4_OBJ_PUSHARG_OFF, Q2_CASE5_ARG_ECX_OFF, Q2_CASE5_ARG_EDX_OFF,
    Q2_CASE5_ARM_CALL_STA, Q2_CASE5_ARM_STA, Q2_CASE5_FN_OFF, Q2_CASE_BODIES, Q2_COUNT,
    Q2_DISPATCH_CMP_STA, Q2_DISPATCH_OOR_TAIL_STA, Q2_JUMP_TABLE_ARMS, Q2_JUMP_TABLE_BASE,
    Q2_PROD_KEY_STAGING_STA, Q2_PROD_KEY_WRITE_STA, Q2_PROD_TYPE5_CALLER_STA, Q2_PROD_TYPE5_EXTENT,
    Q2_PROD_TYPE5_RET_STA, Q2_PROD_TYPE5_WRITE_STAS, Q2_RECORD_BASE, Q2_RECORD_BASE_CENSUS_STA,
    Q2_RECORD_BASE_REFS, Q2_RECORD_STRIDE, Q2_REC_THIS_OFF, Q2_SAVED_BUDGET, Q2_TABLE_BASE,
    Q2_VIEWPOINT, Q2_WALKER_CALLER_STA, Q2_WALKER_EXTENT, Q2_WALKER_RET_STA, RO_IDX_STREAM_OFF,
    RO_SEG_COUNT_OFF, RO_SEG_TABLE_OFF, SPRITE_SUBMIT_HOST_EXTENT, TRIP_FRAME_OFF_FIELD,
    TRIP_SKIP_INT_STEP, TRIP_STRIDE, TYPED_FREE_IAT_SLOT, WATER_CELL_WATER_INSTANCE_OFF,
    WATER_LAYER_CELL_COUNT_OFF, WATER_LAYER_CELL_TABLE_OFF, WATER_LAYER_COUNT_OFF,
    WATER_LAYER_FN_PUSH_STA, WATER_LAYER_GATE_STA, WATER_LAYER_GETPOS_STA, WATER_LAYER_KEY,
    WATER_LAYER_KEY_STA, WATER_LAYER_PASS_EXTENT, WATER_LAYER_SHELL_EXTENT,
};
use war3::render::drawpass::{
    geoset_segments, q2_compare, ColorEntry, Q2Record, SegEntry, COLOR_ENTRY_DEFAULT,
    MENU_PASS_FRAME_BYTE_DEFAULT,
};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn extract(archive: &str, inner: &str, len: usize, sha16: &str) -> Option<MdlxModel> {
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
    assert_eq!(data.len(), len, "{inner} 解出长度");
    assert!(
        hex(&common::sha256(&data)).starts_with(sha16),
        "{inner} SHA-256 前 16 位"
    );
    match war3::model::parse(&data) {
        Ok(m) => Some(m),
        Err(e) => {
            eprintln!("skip-with-reason: parse failed: {e}");
            None
        }
    }
}

fn war3_segs(spec: &[(u32, u32)]) -> Vec<SegEntry> {
    spec.iter()
        .map(|&(mode, count)| SegEntry { mode, count })
        .collect()
}

// ─────────────────────────
// 事实①②③ 锚与计划
// ─────────────────────────

/// 事实①②③ 站址/域锚钉值（raw 伪码直录）。
#[test]
fn anchor_pins() {
    // 事实① flush 薄编排＋计数复位对＋帧驱动三站。
    assert_eq!(FLUSH_RESET_COUNTERS, [0x6fbc_6bac, 0x6fbc_6bbc]);
    assert_eq!(FLUSH_CALLERS, [0x6f1c_2c70, 0x6f36_81c0, 0x6f73_7690]);
    assert_eq!(war3::render::drawpass::batch::FN_FLUSH, 0x6f13_9800);
    assert_eq!(FN_BATCH_STATE_RESET, 0x6f13_a9b0);
    // 事实② walker 域锚。
    assert_eq!(FN_Q2_WALKER, 0x6f13_8210);
    assert_eq!(FN_Q2_CMP, 0x6f13_78d0);
    assert_eq!(Q2_BUDGET_MAX, 10000);
    assert_eq!(Q2_RECORD_STRIDE, 0x18);
    assert_eq!(Q2_TABLE_BASE, 0x6fbd_0828);
    assert_eq!(Q2_RECORD_BASE, 0x6fbc_6bc0);
    assert_eq!(Q2_SAVED_BUDGET, 0x6fbc_6ba4);
    assert_eq!(Q2_COUNT, 0x6fbc_6bbc);
    assert_eq!(
        Q2_REC_THIS_OFF, 0xc,
        "类型 1..4 记录 +0xC=this（R225 分域）"
    );
    assert_eq!(Q2_CASE5_FN_OFF, 0xc, "类型 5 记录 +0xC=函数指针");
    assert_eq!(Q2_CASE5_ARG_ECX_OFF, 0x10, "类型 5 +0x10=ecx 参");
    assert_eq!(Q2_CASE5_ARG_EDX_OFF, 0x14, "类型 5 +0x14=edx 参");
    // 六 case 分发体锚（case5=虚调无体锚）。
    assert_eq!(
        q2_dispatch(0).and_then(Q2DrawCase::fn_anchor),
        Some(0x6f13_a0e0)
    );
    assert_eq!(
        q2_dispatch(1).and_then(Q2DrawCase::fn_anchor),
        Some(0x6f19_8c00)
    );
    assert_eq!(
        q2_dispatch(2).and_then(Q2DrawCase::fn_anchor),
        Some(0x6f19_dff0)
    );
    assert_eq!(
        q2_dispatch(3).and_then(Q2DrawCase::fn_anchor),
        Some(0x6f19_bc20)
    );
    assert_eq!(
        q2_dispatch(4).and_then(Q2DrawCase::fn_anchor),
        Some(0x6f13_a0b0)
    );
    assert_eq!(q2_dispatch(5).and_then(Q2DrawCase::fn_anchor), None);
    // 事实③ 批式链站址＋域偏移（raw 伪码逐站直录）。
    assert_eq!(FN_BATCH_DISPATCH, 0x6f13_a140);
    assert_eq!(FN_BATCH_DRAW, 0x6f13_a390);
    assert_eq!(FN_IMMEDIATE_DRAW, 0x6f13_a180);
    assert_eq!(FN_TRIP_COLOR, 0x6f13_7bd0);
    assert_eq!(FN_TEX_CHANNEL_LOAD, 0x6f13_ac00);
    assert_eq!(FN_STREAM_SETUP, 0x6f13_8ee0);
    assert_eq!(FN_SEGMENT_TRIP_DRAW, 0x6f13_a830);
    assert_eq!(FN_IDX_SUBMIT, 0x6f0e_3550);
    assert_eq!(FN_SLOT29_SUBMIT, 0x6f0e_3640);
    assert_eq!(FN_TAIL_FLUSH, 0x6f0e_3670);
    assert_eq!(MATERIAL_SLOT_OFF, 0x38);
    assert_eq!(MAT_TRIP_COUNT_OFF, 0xc);
    assert_eq!(MAT_TRIP_BASE_OFF, 0x10);
    assert_eq!(RO_SEG_COUNT_OFF, 0xc8);
    assert_eq!(RO_SEG_TABLE_OFF, 0xcc);
    assert_eq!(RO_IDX_STREAM_OFF, 0xe0);
    assert_eq!(TRIP_STRIDE, 0x2c);
    assert_eq!(TRIP_FRAME_OFF_FIELD, 0x1c);
    assert_eq!(TRIP_SKIP_INT_STEP, 0xb, "0xb int 步=0x2c 字节");
}

/// 事实② q2 walk 计划：排序（键→视距²）＋预算截断（先截断后排序——
/// 引擎先建截断表再 qsort）＋越界类型码仍留步（switch 无 default 但复位
/// 尾恒调——`case=None`）。
#[test]
fn q2_walk_plan_order_budget_and_undispatched() {
    let mk = |i: usize, kind: u32, key: u32, dist: u32| Q2Record {
        kind,
        key,
        view_dist_sq: dist,
        object: i as u32,
    };
    // 键 1 组 {r3[d0 越界码], r1[d3], r4[d5], r2[d6]} 先于键 2 组 {r0[d9]}。
    let records = vec![
        mk(0, 0, 2, 9),
        mk(1, 5, 1, 3),
        mk(2, 0, 1, 6),
        mk(3, 9, 0, 0),
        mk(4, 2, 1, 5),
    ];
    let plan = q2_walk_plan(&records);
    assert_eq!(
        plan.iter().map(|s| s.record_index).collect::<Vec<_>>(),
        vec![3, 1, 4, 2, 0],
        "键升序→同键视距²升序（稳定）"
    );
    assert_eq!(
        plan[0].case, None,
        "越界类型码=不分发（复位尾仍由调用方施加）"
    );
    assert_eq!(plan[1].case, Some(Q2DrawCase::Case5FieldFnCall));
    assert_eq!(plan[2].case, Some(Q2DrawCase::Case2));
    assert_eq!(plan[3].case, Some(Q2DrawCase::Case0));
    assert_eq!(plan[4].case, Some(Q2DrawCase::Case0));

    // 预算截断：10001 条 → 计划恰 10000 步；下标 10000（key=0 最小）被
    // 截断剔除——截断集（0..10000）内键最小者=key=1=下标 9999（先截断后
    // 排序的机械后果）。
    let many: Vec<Q2Record> = (0..10_001)
        .map(|i| Q2Record {
            kind: (i % 6) as u32,
            key: (10_000 - i) as u32,
            view_dist_sq: i as u32,
            object: i as u32,
        })
        .collect();
    let plan = q2_walk_plan(&many);
    assert_eq!(plan.len(), 10_000, "预算截断");
    assert_eq!(plan[0].record_index, 9999, "截断集内键最小者");
    assert_eq!(q2_budget(10_001), 10_000);
}

// ─────────────────────────
// R225 消费（取证注记二）：分派形状/四体静态面/记录分域/门语义
// ─────────────────────────

/// R225 分派体真界＋六臂跳表＋qsort IAT＋caller 站（recon 伪界勘正后机读）。
#[test]
fn r225_dispatch_shape_pins() {
    assert_eq!(Q2_WALKER_EXTENT, (0x6f13_8210, 0x6f13_82cd), "真界勘正");
    assert_eq!(
        (Q2_WALKER_EXTENT.1 - Q2_WALKER_EXTENT.0) as usize,
        189,
        "真界 189B/56 条"
    );
    assert_eq!(Q2_WALKER_RET_STA, 0x6f13_82cc, "唯一 ret=真尾判据");
    assert!(Q2_WALKER_RET_STA < Q2_WALKER_EXTENT.1);
    assert_eq!(Q2_DISPATCH_CMP_STA, 0x6f13_826d, "cmp ecx,5 越界门站");
    assert_eq!(
        Q2_DISPATCH_OOR_TAIL_STA, 0x6f13_82bb,
        "ja 靶=越界共享尾（xor ecx,ecx＋call 复位）"
    );
    assert_eq!(Q2_JUMP_TABLE_BASE, 0x6f13_82d0, "jmp [ecx*4+基]");
    assert_eq!(Q2_JUMP_TABLE_ARMS.len(), 6, "六臂");
    for &arm in &Q2_JUMP_TABLE_ARMS {
        assert!(
            arm >= Q2_WALKER_EXTENT.0 && arm < Q2_WALKER_EXTENT.1,
            "六臂全落体内区间（数据带=真界外·R225 勘正）"
        );
    }
    assert_eq!(FN_QSORT_IAT, 0x6f94_e42c, "qsort IAT 槽（hint 0x0704）");
    assert_eq!(
        Q2_WALKER_CALLER_STA, 0x6f13_980f,
        "分派体唯一 caller∈FUN_6f139800 flush 链"
    );
}

/// R225 case0..4 五体静态面（extent/条数/尾形态/caller 站表＋臂 call 站
/// 包含性交叉核）。
#[test]
fn r225_case_bodies_static_face() {
    assert_eq!(Q2_CASE_BODIES.len(), 5, "case0..4；case5 无体=臂四站直呼");
    let expect_size = [89usize, 63, 469, 316, 40];
    let expect_insns = [34usize, 26, 109, 100, 18];
    for (i, body) in Q2_CASE_BODIES.iter().enumerate() {
        let case = q2_dispatch(i as u32).and_then(Q2DrawCase::fn_anchor);
        assert_eq!(Some(body.entry), case, "case{i} 静态面入口=分发体锚");
        assert_eq!(body.extent.0, body.entry);
        assert_eq!(
            (body.extent.1 - body.extent.0) as usize,
            expect_size[i],
            "case{i} 体内字节数（量纲=体内字节）"
        );
        assert_eq!(body.insns, expect_insns[i], "case{i} 指令条数");
        assert!(
            body.callers.windows(2).all(|w| w[0] < w[1]),
            "case{i} caller 站升序（IDX8 机读序）"
        );
        // 臂 call 站（首 caller）∈对应臂区间（跳表相邻臂界）。
        let arm = Q2_JUMP_TABLE_ARMS[i];
        let arm_end = if i + 1 < 6 {
            Q2_JUMP_TABLE_ARMS[i + 1]
        } else {
            Q2_WALKER_EXTENT.1
        };
        assert!(
            body.callers[0] >= arm && body.callers[0] < arm_end,
            "case{i} 臂 call 站∈[臂{arm:#x}, 次臂)"
        );
    }
    // 尾形态：case0..3 体内 ret；case4 尾跳出体（0x6f04f1a0 释放原语）。
    for body in &Q2_CASE_BODIES[..4] {
        assert_eq!(body.tail, Q2CaseTail::Ret);
    }
    assert_eq!(Q2_CASE_BODIES[4].tail, Q2CaseTail::JmpTail);
    assert_eq!(FN_Q2_CASE4_TAIL_PRIM, 0x6f04_f1a0);
    // caller 站表逐体对合（IDX8 机读——首站=分派臂内站、次站=登记带体内站）。
    let expect_callers: [&[u32]; 5] = [
        &[0x6f13_8281, 0x6f13_9664],
        &[0x6f13_828b, 0x6f13_9692],
        &[0x6f13_8295, 0x6f13_96b2, 0x6f74_69f2],
        &[0x6f13_829f, 0x6f13_96d2],
        &[0x6f13_82a9, 0x6f13_96f9],
    ];
    for (body, expect) in Q2_CASE_BODIES.iter().zip(expect_callers) {
        assert_eq!(body.callers, expect, "{} caller 站表", body.entry);
    }
    assert_eq!(FN_Q2_REGISTER_BAND, 0x6f13_9620, "登记带体（次站宿主）");
}

/// R225 记录布局分域：类型 1..4=this、类型 5=函数指针三域；类型 0 与越界
/// 码不在分域面。
#[test]
fn r225_record_layout_domain() {
    for kind in 1..=4 {
        assert_eq!(
            q2_record_layout(kind),
            Some(Q2RecordLayout::ThisAtC),
            "类型 {kind}：+0xC=this"
        );
    }
    assert_eq!(
        q2_record_layout(5),
        Some(Q2RecordLayout::FieldFnCall),
        "类型 5：+0xC fn/+0x10 ecx/+0x14 edx（寄存器传参无栈参）"
    );
    assert_eq!(
        q2_record_layout(0),
        None,
        "case0=E-0274 域不在 R225 分域面（臂前奏读形=对合候选）"
    );
    assert_eq!(q2_record_layout(6), None, "越界码不分发");
    assert_eq!(q2_record_layout(u32::MAX), None);
}

/// R225 case5 U2 定谳承载：臂四站 FFD0 直呼形——旧「vt 虚调」读形已废
/// （读法精化：间接深度 2 级内存 deref＝非虚表槽形）。
#[test]
fn r225_case5_field_fn_call_shape() {
    assert_eq!(Q2_CASE5_ARM_STA, 0x6f13_82b0, "跳表臂 5=直呼臂");
    assert_eq!(Q2_JUMP_TABLE_ARMS[5], Q2_CASE5_ARM_STA);
    assert_eq!(Q2_CASE5_ARM_CALL_STA, 0x6f13_82b9, "call eax（FFD0）");
    assert_eq!(
        q2_dispatch(5),
        Some(Q2DrawCase::Case5FieldFnCall),
        "case5=记录+0xC 直字段函数指针直呼"
    );
    assert_eq!(
        Q2DrawCase::Case5FieldFnCall.fn_anchor(),
        None,
        "直呼形无体锚（靶=记录字段值）"
    );
}

/// R225 各 case 门语义与站集钉值（SEQ 机读）。
#[test]
fn r225_case_semantics_pins() {
    // case0 臂前奏读形（对合候选·归属 E-0274 域）。
    assert_eq!(Q2_CASE0_ARM_CALL_STA, 0x6f13_8281);
    assert_eq!(Q2_CASE0_THIS_FROM_OFF, 0x14, "this=[对象+0x14]·edx=对象");
    // case1 发射器遍历门（计数→索引带→基×0x28→奇偶门 float!=0→+0x24→call）。
    assert_eq!(Q2_CASE1_EMIT_COUNT_OFF, 0x50);
    assert_eq!(Q2_CASE1_EMIT_INDEX_OFF, 0x48);
    assert_eq!(Q2_CASE1_EMIT_BASE_OFF, 0x38);
    assert_eq!(Q2_CASE1_EMIT_STRIDE, 0x28);
    assert_eq!(Q2_CASE1_REC_FIELD_OFF, 0x24);
    assert_eq!(Q2_CASE1_CALL_STA, 0x6f19_8c2e);
    assert_eq!(FN_Q2_REGISTER_BAND, 0x6f13_9620);
    // case2 装配/前态面（1.0f 常量池九站/一次门旗/xmmword 带/两站/14 calls）。
    assert_eq!(Q2_CASE2_ONES_FLOAT_POOL, 0x6f95_ac20, ".rdata 1.0f 机读");
    assert_eq!(Q2_CASE2_ONCE_GATE_FLAG, 0x6fbe_3fe8);
    assert_eq!(
        Q2_CASE2_XMMWORD_BAND,
        [0x6fbe_3fb8, 0x6fbe_3fc8, 0x6fbe_3fd8]
    );
    assert_eq!(
        Q2_CASE2_ANCHOR_STATIONS,
        [(0x6f19_e0eb, 0x6f1a_a2b0), (0x6f19_e191, 0x6f19_ebf0)]
    );
    assert_eq!(Q2_CASE2_CALL_FAMILY.len(), 9, "设备状态族九站");
    assert_eq!(Q2_CASE2_CALL_SINGLES.len(), 3);
    // case3 无段早退门＋双 ret 站＋14 站。
    assert_eq!(Q2_CASE3_NOSEG_OFFS, (0x10, 0x14), "[+0x14]==[+0x10]→返 0");
    assert_eq!(Q2_CASE3_RET_STAS, [0x6f19_bd55, 0x6f19_bd5b]);
    assert_eq!(Q2_CASE3_CALL_FAMILY.len(), 14);
    // case4 字段直呼族（case5 同族形：+0x1c this/+0x18 栈参/+0xc 函数指针）。
    assert_eq!(Q2_CASE4_CALL_STA, 0x6f13_a0ba);
    assert_eq!(Q2_CASE4_OBJ_CALLTHIS_OFF, 0x1c);
    assert_eq!(Q2_CASE4_OBJ_PUSHARG_OFF, 0x18);
    assert_eq!(Q2_CASE4_OBJ_FNPTR_OFF, 0xc);
}

// ─────────────────────────
// R228 续笔（R227 沿留①②）：case1 遍历计划＋case3 双臂计划
// ─────────────────────────

/// R228 case1 奇偶门三值标志表（SEQ ucomiss 0.0＋lahf＋test ah,0x44＋jnp：
/// 非零→ah&0x44=0x00 popcount 0 偶→PF=1→跳过；零→0x40 奇→PF=0→call；
/// NaN→0x04 奇→PF=0→call——零值/NaN→登记、非零→跳过）。
#[test]
fn r228_case1_value_gate_flag_table() {
    assert!(!q2_case1_value_gate(1.0), "非零：ah&0x44=0x00→jnp 跳过");
    assert!(!q2_case1_value_gate(-2.5), "负非零同跳过支");
    assert!(q2_case1_value_gate(0.0), "零值：ah&0x44=0x40→call");
    assert!(
        q2_case1_value_gate(f32::NAN),
        "NaN：ah&0x44=0x04（unordered）→call（同 call 路）"
    );
}

/// R228 case1 遍历计划（SEQ 直转录：索引带→记录基+索引×0x28→门→
/// 逐合格记录发射步；索引/记录越界=断言承载）。
#[test]
fn r228_case1_walk_plan_seq() {
    let rec = |g: f32, h: u32| Q2Case1EmitterRecord {
        gate_value: g,
        register_handle: h,
    };
    let records = vec![rec(1.0, 0xa0), rec(0.0, 0xa1), rec(f32::NAN, 0xa2)];
    // 索引带=[2,0,1]：band_pos0→rec2(NaN→call)／pos1→rec0(1.0→跳过)／
    // pos2→rec1(0.0→call)。
    let plan = q2_case1_walk_plan(&[2, 0, 1], &records, 3);
    assert_eq!(
        plan,
        vec![
            (0, 2, 0xa2), //
            (2, 1, 0xa1),
        ]
        .into_iter()
        .map(
            |(band_pos, emitter_index, register_handle)| Q2Case1EmissionStep {
                band_pos,
                emitter_index,
                register_handle,
            }
        )
        .collect::<Vec<_>>(),
        "步序=索引带序·门过者留"
    );
    // count 门（SEQ 入口 jbe＋尾 jb＝恰 count 次）：count=2 截至前两带位。
    let plan2 = q2_case1_walk_plan(&[2, 0, 1], &records, 2);
    assert_eq!(plan2.len(), 1, "count=2 只走 band_pos 0..2");
    assert_eq!(plan2[0].band_pos, 0);
    // count=0→空。
    assert!(q2_case1_walk_plan(&[2, 0, 1], &records, 0).is_empty());
    // 记录域偏移钉值对合（R227 常量＋SEQ 读点）。
    assert_eq!(Q2_CASE1_EMIT_STRIDE, 0x28);
    assert_eq!(Q2_CASE1_REC_FIELD_OFF, 0x24);
    assert_eq!(Q2_CASE1_CALL_STA, 0x6f19_8c2e);
    assert_eq!(FN_Q2_REGISTER_BAND, 0x6f13_9620);
}

#[test]
#[should_panic(expected = "记录带越界")]
fn r228_case1_walk_plan_record_bounds() {
    let records = vec![Q2Case1EmitterRecord {
        gate_value: 0.0,
        register_handle: 1,
    }];
    let _ = q2_case1_walk_plan(&[5], &records, 1);
}

#[test]
#[should_panic(expected = "索引带越界")]
fn r228_case1_walk_plan_band_bounds() {
    let records = vec![Q2Case1EmitterRecord {
        gate_value: 0.0,
        register_handle: 1,
    }];
    let _ = q2_case1_walk_plan(&[0], &records, 3);
}

/// R228 case3 双臂计划（SEQ：[+0x14]==[+0x10]→早退臂返 0＝零提交；
/// ≠→主臂返 1）。
#[test]
fn r228_case3_plan_arms() {
    assert_eq!(q2_case3_plan(7, 7), Q2Case3Plan::NoSegment, "==→早退 0");
    assert_eq!(q2_case3_plan(0, 1), Q2Case3Plan::Submit, "≠→主臂 1");
    assert_eq!(q2_case3_plan(9, 4), Q2Case3Plan::Submit);
    // 偏移/ret 站常量对合（R227 常量组）。
    assert_eq!(Q2_CASE3_NOSEG_OFFS, (0x10, 0x14));
    assert_eq!(Q2_CASE3_RET_STAS, [0x6f19_bd55, 0x6f19_bd5b]);
}

// ─────────────────────────
// R229 续笔（取证注记三消费＝R228 沿留③）：类型 5 生产方域
// ─────────────────────────

/// R229 追加体＋五登记体锚钉值（R1–R3 机读直录；caller 源站配对=站级
/// kind 谱 {0,1,2,3,4}·无 5）。
#[test]
fn r229_append_body_pins() {
    assert_eq!(FN_Q2_APPEND, 0x6f13_7af0);
    assert_eq!(Q2_APPEND_EXTENT, (0x6f13_7af0, 0x6f13_7bb0), "真界 192B/57");
    assert_eq!(
        (Q2_APPEND_EXTENT.1 - Q2_APPEND_EXTENT.0) as usize,
        192,
        "体内字节数（量纲=体内字节）"
    );
    assert_eq!(Q2_APPEND_RET_STA, 0x6f13_7bad, "ret 8 真尾锚");
    assert!(Q2_APPEND_RET_STA < Q2_APPEND_EXTENT.1);
    // 锚四元组 {容量,计数,带基,粒度}（计数/带基两员=既档常量同员复用）。
    assert_eq!(Q2_BAND_CAPACITY, 0x6fbc_6bb8);
    assert_eq!(Q2_COUNT, 0x6fbc_6bbc, "计数锚同员");
    assert_eq!(Q2_RECORD_BASE, 0x6fbc_6bc0, "带基锚同员");
    assert_eq!(Q2_BAND_GRANULARITY, 0x6fbc_6bc4);
    assert_eq!(
        Q2_VIEWPOINT,
        [0x6fbc_6bd8, 0x6fbc_6bdc, 0x6fbc_6be0],
        "视点三 abs"
    );
    assert_eq!(FN_Q2_GROW_QUERY, 0x6f13_7870, "扩容支·粒度查询");
    assert_eq!(FN_Q2_GROW_BAND, 0x6f13_a020, "扩容支·扩带");
    // caller census E8 恰 5 站（升序）＋kind 源站谱 {0,1,2,3,4}·无 5。
    assert_eq!(Q2_APPEND_CALLERS.len(), 5);
    assert!(
        Q2_APPEND_CALLERS.windows(2).all(|w| w[0] < w[1]),
        "census 站升序（机读序）"
    );
    let mut kinds: Vec<u32> = Q2_APPEND_KIND_SOURCES.iter().map(|&(_, k)| k).collect();
    kinds.sort_unstable();
    assert_eq!(kinds, vec![0, 1, 2, 3, 4], "kind 谱无 5＝类型 5 独立生产体");
    // 源站→caller 站同体紧邻配对（mov edx,N 先行≤8B 内 call）。
    let pairs = [
        (0x6f13_7633, 0x6f13_7637),
        (0x6f13_759a, 0x6f13_75a1),
        (0x6f13_751e, 0x6f13_7524),
        (0x6f13_77ea, 0x6f13_77f1),
        (0x6f13_7498, 0x6f13_749f),
    ];
    for &(src, caller) in &pairs {
        assert!(
            Q2_APPEND_CALLERS.contains(&caller),
            "caller {caller:#x}∈census"
        );
        assert!(
            Q2_APPEND_KIND_SOURCES.iter().any(|&(s, _)| s == src),
            "源站 {src:#x} 在钉"
        );
        assert!(
            caller > src && caller - src <= 8,
            "源站先行紧邻（{src:#x}→{caller:#x}）"
        );
    }
    // 带基 abs 引用 census 恰 4 站（R9；末站=Q2BAND 域窗沿留另窗面）。
    assert_eq!(
        Q2_RECORD_BASE_REFS,
        [0x6f13_7b86, 0x6f13_8212, 0x6f13_9112, 0x6f94_49b0]
    );
}

/// R229 生产体＋水层 pass＋转发壳锚钉值（R4–R7 机读直录；体内站序交叉核）。
#[test]
fn r229_prod_water_pass_pins() {
    assert_eq!(FN_Q2_PROD_TYPE5, 0x6f13_90c0);
    assert_eq!(
        Q2_PROD_TYPE5_EXTENT,
        (0x6f13_90c0, 0x6f13_918c),
        "真界 204B/61"
    );
    assert_eq!(
        (Q2_PROD_TYPE5_EXTENT.1 - Q2_PROD_TYPE5_EXTENT.0) as usize,
        204,
        "体内字节数"
    );
    assert_eq!(Q2_PROD_TYPE5_RET_STA, 0x6f13_9189, "ret 0xc（3 栈参清栈）");
    assert!(Q2_PROD_TYPE5_RET_STA < Q2_PROD_TYPE5_EXTENT.1);
    assert_eq!(Q2_PROD_KEY_STAGING_STA, 0x6f13_90cb, "[ebp−4] 中转站");
    assert!(Q2_PROD_KEY_STAGING_STA < Q2_PROD_KEY_WRITE_STA, "中转先行");
    assert_eq!(Q2_PROD_KEY_WRITE_STA, 0x6f13_9124, "+4 写站");
    assert_eq!(
        Q2_PROD_TYPE5_WRITE_STAS,
        [
            (0x00, 0x6f13_916b),
            (0x08, 0x6f13_9180),
            (0x0c, 0x6f13_9155),
            (0x10, 0x6f13_9160),
            (0x14, 0x6f13_9176),
        ],
        "六域写站（+4 单独钉）"
    );
    let mut offs: Vec<u32> = Q2_PROD_TYPE5_WRITE_STAS.iter().map(|&(o, _)| o).collect();
    offs.push(0x04);
    offs.sort_unstable();
    assert_eq!(
        offs,
        vec![0, 4, 8, 0xc, 0x10, 0x14],
        "六域集＝R225 case5 消费面逐域闭环"
    );
    assert_eq!(Q2_PROD_TYPE5_CALLER_STA, 0x6f71_40ba, "prod caller E8 恰 1");
    // 水层 pass（161B/55·ret_cc15——ret 站不在机读面）。
    assert_eq!(FN_WATER_LAYER_PASS, 0x6f71_4040);
    assert_eq!(
        WATER_LAYER_PASS_EXTENT,
        (0x6f71_4040, 0x6f71_40e1),
        "161B/55"
    );
    assert_eq!(
        (WATER_LAYER_PASS_EXTENT.1 - WATER_LAYER_PASS_EXTENT.0) as usize,
        161
    );
    assert_eq!(WATER_LAYER_GATE_STA, 0x6f71_4049, "[ecx+0x970]&0x10 门");
    assert_eq!(WATER_LAYER_COUNT_OFF, 0x30c);
    assert_eq!(WATER_LAYER_CELL_COUNT_OFF, 0x110);
    assert_eq!(WATER_LAYER_CELL_TABLE_OFF, 0x114);
    assert_eq!(FN_CELL_WORLD_POS, 0x6f72_6500, "取世界位置体");
    assert_eq!(WATER_LAYER_GETPOS_STA, 0x6f71_40a4);
    assert_eq!(WATER_LAYER_KEY_STA, 0x6f71_40ac);
    assert_eq!(WATER_LAYER_KEY, 0xffff_ff9c, "键＝−100（有符号读）");
    assert_eq!(WATER_LAYER_FN_PUSH_STA, 0x6f71_40b5, "fn=0x6f743b20 push");
    // 体内站序：门→取位置→键→fn push→prod call。
    assert!(
        WATER_LAYER_GATE_STA < WATER_LAYER_GETPOS_STA
            && WATER_LAYER_GETPOS_STA < WATER_LAYER_KEY_STA
            && WATER_LAYER_KEY_STA < WATER_LAYER_FN_PUSH_STA
            && WATER_LAYER_FN_PUSH_STA < Q2_PROD_TYPE5_CALLER_STA,
        "水层 pass 体内站序（R6）"
    );
    // 转发壳（14B/5 条）＋内呼靶既档 join。
    assert_eq!(FN_WATER_LAYER_SHELL, 0x6f74_3b20);
    assert_eq!(
        WATER_LAYER_SHELL_EXTENT,
        (0x6f74_3b20, 0x6f74_3b2e),
        "14B/5 条"
    );
    assert_eq!(
        (WATER_LAYER_SHELL_EXTENT.1 - WATER_LAYER_SHELL_EXTENT.0) as usize,
        14
    );
    assert_eq!(
        WATER_CELL_WATER_INSTANCE_OFF, 0x90,
        "[cell+0x90] 水面实例域"
    );
    assert_eq!(FN_WATER_LAYER_DRAW, 0x6f73_7960, "e0300 事实④既档 join");
}

/// R229 类型 5 生产计划：六域写齐＋walker 4 dword 投影（+0xC=fn 直字段
/// 分域）。
#[test]
fn r229_type5_produce_plan() {
    let rec = q2_type5_produce(WATER_LAYER_KEY, 100, FN_WATER_LAYER_SHELL, 0xdead_c0de, 2);
    assert_eq!(rec.kind, 5, "+0=5 imm 硬编码");
    assert_eq!(rec.key, WATER_LAYER_KEY);
    assert_eq!(rec.view_dist_sq, 100, "视距²＝显式入参（xmm 机算域沿留）");
    assert_eq!(rec.fn_ptr, FN_WATER_LAYER_SHELL);
    assert_eq!(rec.arg_ecx, 0xdead_c0de);
    assert_eq!(rec.arg_edx, 2);
    let proj = rec.walker_projection();
    assert_eq!(
        proj,
        Q2Record {
            kind: 5,
            key: WATER_LAYER_KEY,
            view_dist_sq: 100,
            object: FN_WATER_LAYER_SHELL,
        },
        "walker 投影 {{kind,key,视距²,object=fn}}"
    );
    assert_eq!(
        q2_record_layout(proj.kind),
        Some(Q2RecordLayout::FieldFnCall),
        "类型 5 分域"
    );
    assert_eq!(
        q2_dispatch(proj.kind),
        Some(Q2DrawCase::Case5FieldFnCall),
        "case5 直字段直呼"
    );
}

/// R229 水层提交计划：旗门 None／层环倒计×cell 环／键−100／fn=转发壳／
/// ecx 参=cell·edx 参=层序。
#[test]
fn r229_water_layer_plan() {
    // 旗门不过→None（零提交·pass 体整体跳过）。
    assert_eq!(
        water_layer_submission_plan(0x00, 3, &[1, 2, 3], &[10, 20, 30]),
        None,
        "旗 0＝门不过"
    );
    assert_eq!(
        water_layer_submission_plan(0x0f, 3, &[1, 2, 3], &[10, 20, 30]),
        None,
        "0x10 位清＝门不过"
    );
    // 门过（0x10）·层计 3（倒计 2,1,0）×cell 2＝6 步。
    let plan =
        water_layer_submission_plan(0x10, 3, &[0xa11ce, 0xb0b], &[10, 20]).expect("门过⇒Some");
    assert_eq!(plan.len(), 6, "3 层×2 cell");
    let expect = [
        (2, 0xa11ce, 10),
        (2, 0xb0b, 20),
        (1, 0xa11ce, 10),
        (1, 0xb0b, 20),
        (0, 0xa11ce, 10),
        (0, 0xb0b, 20),
    ];
    for (step, &(order, cell, dist)) in plan.iter().zip(expect.iter()) {
        assert_eq!(step.layer_order, order, "层环倒计（js 退）");
        assert_eq!(step.cell, cell, "[ebx+0x114] 数组序");
        assert_eq!(step.record.kind, 5);
        assert_eq!(step.record.key, WATER_LAYER_KEY, "键恒 −100");
        assert_eq!(step.record.view_dist_sq, dist);
        assert_eq!(step.record.fn_ptr, FN_WATER_LAYER_SHELL, "fn=转发壳");
        assert_eq!(step.record.arg_ecx, cell, "ecx 参=cell");
        assert_eq!(step.record.arg_edx, order, "edx 参=层序");
    }
    // 零层（[ebp−4]=−1 首判 js 即退）→空；零 cell→空。
    assert_eq!(water_layer_submission_plan(0x10, 0, &[], &[]), Some(vec![]));
    assert_eq!(water_layer_submission_plan(0x10, 2, &[], &[]), Some(vec![]));
}

#[test]
#[should_panic(expected = "视距²切片越界")]
fn r229_water_layer_plan_dist_bounds() {
    let _ = water_layer_submission_plan(0x10, 1, &[1, 2], &[10]);
}

/// R229 键序闭环（R6）：水层键 −100（有符号读）＜一般键 ⇒ 键升序下水层
/// 先提交——比较器符号性勘正（raw e0274d `*(int *)` 机读）端到端对拍。
#[test]
fn r229_water_key_orders_before_general_keys() {
    let mk = |key: u32, dist: u32| Q2Record {
        kind: 5,
        key,
        view_dist_sq: dist,
        object: 0,
    };
    let water = mk(WATER_LAYER_KEY, 1);
    // 比较器：−100 < 0/1/0x7fffffff；有符号域内 0x80000000（i32::MIN）最前；
    // 一般键（5）在水层之后＝旧无符号读形（水层居末）已废。
    assert_eq!(q2_compare(&water, &mk(0, 9)), Ordering::Less);
    assert_eq!(q2_compare(&water, &mk(1, 9)), Ordering::Less);
    assert_eq!(q2_compare(&water, &mk(0x7fff_ffff, 9)), Ordering::Less);
    assert_eq!(
        q2_compare(&mk(0x8000_0000, 9), &water),
        Ordering::Less,
        "i32::MIN 键最前（有符号域）"
    );
    assert_eq!(q2_compare(&mk(5, 9), &water), Ordering::Greater);
    // walk 计划端到端：水层提交记录（键 −100）在一般键之前。
    let records = vec![mk(0, 3), mk(4, 1), water, mk(2, 2)];
    let plan = q2_walk_plan(&records);
    assert_eq!(
        plan.iter().map(|s| s.record_index).collect::<Vec<_>>(),
        vec![2, 0, 3, 1],
        "−100 → 0 → 2 → 4（键升序）"
    );
    assert_eq!(plan[0].record_index, 2, "水层键最先");
    assert_eq!(plan[0].case, Some(Q2DrawCase::Case5FieldFnCall));
}

/// 事实③ 跳过环：首可见趟序；全不可见=None；越界偏移=断言。
#[test]
fn first_visible_trip_skip_loop() {
    let offsets = [0u32, 1, 2, 3];
    // 伪码 while(帧字节==0) i++：前两趟不可见→首可见=2。
    assert_eq!(first_visible_trip(&[0, 0, 7, 9], &offsets), Some(2));
    assert_eq!(first_visible_trip(&[5, 9], &offsets[..2]), Some(0));
    assert_eq!(
        first_visible_trip(&[0, 0, 0], &offsets[..3]),
        None,
        "全不可见=整体早退"
    );
    assert_eq!(first_visible_trip(&[], &[]), None, "零趟早退");
}

#[test]
#[should_panic(expected = "趟帧偏移越界")]
fn first_visible_trip_bounds_assert() {
    let _ = first_visible_trip(&[0xff], &[3]);
}

/// 事实③ 批式装配计划全链：段环游标（字节 ×2）＋发射序＋尾冲刷＋早退支。
#[test]
fn batch_draw_plan_emission_cursor_and_gates() {
    let entry = COLOR_ENTRY_DEFAULT;
    let offsets = [0u32, 1];
    let frame_bytes = [0u8, 0xff]; // 趟 0 不可见（跳过环命中趟 1）
    let segs = war3_segs(&[(4, 4), (4, 2)]);
    let plan =
        batch_draw_plan(&offsets, &frame_bytes, &entry, &segs, 100).expect("有可见趟＋门过⇒有计划");
    assert_eq!(plan.first_visible, 1, "跳过环：趟 0 帧字节 0 被跳过");
    // 首可见趟（序 1→帧字节 0xff）×缺省白条目：A=255×255/255=255。
    assert_eq!(plan.trip_color, [255, 255, 255, 255]);
    assert_eq!(
        plan.emission,
        vec![
            BatchEmissionStep::SubmitIndices { cursor_bytes: 100 },
            BatchEmissionStep::DrawVisibleTrips,
            BatchEmissionStep::Slot29Submit,
            BatchEmissionStep::SubmitIndices { cursor_bytes: 108 }, // 100 + count 4×2 = 108
            BatchEmissionStep::DrawVisibleTrips,
            BatchEmissionStep::Slot29Submit,
            BatchEmissionStep::TailFlush,
        ],
        "段环 {{提交→游标+=count×2→画→槽29}}＋尾冲刷"
    );
    assert!(batch_alpha_gate(plan.trip_color));

    // 早退支①：全不可见 → None。
    assert_eq!(
        batch_draw_plan(&offsets, &[0, 0], &entry, &segs, 0),
        None,
        "无可见趟=整体早退"
    );
    // 早退支②：alpha 门不过（基 A=0）→ None（静默，段环/尾冲刷不触）。
    let zero_a = ColorEntry {
        bgra: [0xff, 0xff, 0xff, 0],
        scalar_bgr: [0xff; 3],
    };
    assert_eq!(
        batch_draw_plan(&offsets, &[0xff, 0xff], &zero_a, &segs, 0),
        None,
        "local_8+3==0=静默早退"
    );
    // 早退支③：零段（段计数 0）→ 门过＋无发射＋尾冲刷（伪码 uVar3==0 跳环）。
    let plan0 = batch_draw_plan(&offsets, &[0xff, 0xff], &entry, &[], 0).expect("零段仍有计划");
    assert_eq!(plan0.emission, vec![BatchEmissionStep::TailFlush]);
}

/// 路径分派（FUN_6f13a140→batch_mergeable 复用）。
#[test]
fn draw_path_dispatch() {
    let mk = |uv_a: i32, frame: u8| war3::render::drawpass::PassFace {
        uv_a,
        uv_b: -1,
        frame_byte: frame,
        flag_bit0: false,
    };
    let batched = [mk(0, 0xff), mk(0, 0xff)];
    let immediate = [mk(0, 0xff), mk(1, 0xff), mk(1, 0xfe)];
    assert_eq!(draw_path(&batched), DrawPath::Batch);
    assert_eq!(draw_path(&immediate), DrawPath::Immediate);
}

// ─────────────────────────
// 语料锚（菜单 8 模型单段域）
// ─────────────────────────

/// 语料锚（E-0274 事实⑧直录：档案/内路径/字节数/sha256 前 16）。
const CORPUS: &[(&str, &str, usize, &str)] = &[
    (
        "war3.mpq",
        "UI\\Glues\\MainMenu\\MainMenu3d\\MainMenu3d.mdx",
        2_142_419,
        "cc2f5bc76ce3d0d4",
    ),
    (
        "War3x.mpq",
        "UI\\Glues\\MainMenu\\MainMenu3D_exp\\MainMenu3D_exp.mdx",
        798_240,
        "d974d4863220d6ef",
    ),
];

/// 每模型逐 geoset（PTYP=4 单段语料，E-0274 事实⑧）：批式装配计划=
/// 单段发射 {Submit{0}→Draw→Slot29→TailFlush}，首可见趟 0、帧字节全见
/// （菜单语料 KMTA=0/alpha≈1.0 ⇒ 帧字节=全见缺省承载值，E-0274 消费注记）。
/// 帧偏移=恒等下标（调用方域承载；趟记录 +0x1c 的引擎装载值=写方域未决，
/// 本套件以显式输入承载）。
#[test]
fn corpus_menu_single_segment_batch_plan() {
    for (archive, inner, len, sha16) in CORPUS {
        let Some(model) = extract(archive, inner, *len, sha16) else {
            continue;
        };
        let mut checked = 0usize;
        for gs in &model.geosets {
            if gs.positions.is_empty() || gs.indices.is_empty() {
                continue;
            }
            let segs = geoset_segments(gs);
            assert_eq!(
                segs.len(),
                1,
                "{inner} 语料单段域（PTYP 全 4/multi-segment=0，E-0274 事实⑧）"
            );
            let offsets = [0u32];
            let frame_bytes = [MENU_PASS_FRAME_BYTE_DEFAULT];
            let plan: BatchDrawPlan =
                batch_draw_plan(&offsets, &frame_bytes, &COLOR_ENTRY_DEFAULT, &segs, 0)
                    .unwrap_or_else(|| panic!("{inner} 缺省全见域应有计划"));
            assert_eq!(plan.first_visible, 0);
            assert_eq!(
                plan.trip_color,
                [255, 255, 255, MENU_PASS_FRAME_BYTE_DEFAULT],
                "缺省白×全见帧字节"
            );
            assert_eq!(
                plan.emission,
                vec![
                    BatchEmissionStep::SubmitIndices { cursor_bytes: 0 },
                    BatchEmissionStep::DrawVisibleTrips,
                    BatchEmissionStep::Slot29Submit,
                    BatchEmissionStep::TailFlush,
                ],
                "单段发射四步"
            );
            checked += 1;
        }
        assert!(checked > 0, "{inner} 至少一个可检 geoset");
        eprintln!("{inner}: {checked} geosets 单段批式计划全过");
    }
}

/// 语料批式/立即式分派：菜单语料每 geoset 单层单趟 ⇒ 趟面单元素=批可合
/// （E-0274 事实⑦互证：每模型趟数=可见 geoset 数）。
#[test]
fn corpus_menu_draw_path_batched() {
    for (archive, inner, len, sha16) in CORPUS {
        let Some(model) = extract(archive, inner, *len, sha16) else {
            continue;
        };
        let table = war3::render::drawpass::build_menu_pass_table(&model);
        assert!(!table.passes.is_empty(), "{inner} 语料应构建出趟面");
        assert_eq!(
            draw_path(&table.passes),
            DrawPath::Batch,
            "{inner} 全模型单层语料：趟面全部同 UV 对（uv_a 同源层域/uv_b=-1）＋同帧字节"
        );
    }
}

/// 色算复用面（`trip_color_of`×`pass_color` 单一源）在缺省条目域与
/// E-0303 恒等白锚咬合。
#[test]
fn trip_color_default_entry_identity() {
    let c = trip_color_of(&COLOR_ENTRY_DEFAULT, 0xff);
    assert_eq!(c, [255, 255, 255, 255], "恒等白×帧 255（E-0303 事实①锚）");
    let c = trip_color_of(&COLOR_ENTRY_DEFAULT, 0x80);
    assert_eq!(c[3], 0x80, "帧 0x80⇒A=128（E-0274 事实③魔数除法域）");
    assert!(batch_alpha_gate(c));
}

// ─────────────────────────
// R231 带生命周期注记对拍（取证注记五 B1–B6/C1–C8·摘要
// render-q2band-ev2.txt 479/479 母本；纯常量钉值对拍零行为）
// ─────────────────────────

/// B1/B2/C5/C6 带身份定谳：q1＝COpaqueLayer 标签层记录带 0x14 步｜q2＝
/// CTransparentObject 标签距离带 0x18 步——typed-free tag 机读载体；
/// 拆卸桩对/tag/slot 同锚；Storm!#403 typed-free＝序号导入 0x80000193；
/// q1/q2 带锚四元组两两对偶。
#[test]
fn r231_band_identity() {
    assert_eq!(Q1_RECORD_STRIDE, 0x14);
    assert_eq!(Q2_RECORD_STRIDE, 0x18);
    assert_eq!(Q1_RECORD_BASE, 0x6fbc_6bb0);
    assert_eq!(Q1_BAND_TAG, 0x6fb8_03ac);
    assert_eq!(FN_Q1_BAND_DTOR_STUB, 0x6f94_4990);
    assert_eq!(Q2_RECORD_BASE, 0x6fbc_6bc0);
    assert_eq!(Q2_BAND_TAG, 0x6fb8_03c8);
    assert_eq!(FN_Q2_BAND_DTOR_STUB, 0x6f94_49b0);
    // B1 typed-free 形：FF25 thunk→IAT 槽（e0053 事实⑧ 站级复钉）。
    assert_eq!(FN_TYPED_FREE_THUNK, 0x6f12_05ce);
    assert_eq!(TYPED_FREE_IAT_SLOT, 0x6f94_e5c8);
    // C5/C6：带锚四元组对偶（容量/计数/基/粒度）。
    assert_eq!(Q1_BAND_CAPACITY, 0x6fbc_6ba8);
    assert_eq!(Q1_BAND_COUNT, 0x6fbc_6bac);
    assert_eq!(Q1_BAND_GRANULARITY, 0x6fbc_6bb4);
    assert_eq!(Q2_BAND_CAPACITY, 0x6fbc_6bb8);
    assert_eq!(Q2_COUNT, 0x6fbc_6bbc);
    assert_eq!(Q2_BAND_GRANULARITY, 0x6fbc_6bc4);
}

/// B3 农场带盘点：cc 界带 11 体（6 拆卸桩＋5 池 dtor thunk）slot/tag/绑定
/// 逐位；全部落带界内；q1/q2 双带拆卸对∈桩谱。
#[test]
fn r231_stub_farm_inventory() {
    assert_eq!(BAND_LIFE_STUB_FARM, (0x6f94_48d0, 0x6f94_49e0));
    let expect_slots = [
        (0x6f94_48d0_u32, 0x6fbc_6b60_u32, ".?AVC34Matrix@NTempest@@"),
        (0x6f94_4930, 0x6fbc_6b98, ".G"),
        (0x6f94_4950, 0x6fbc_6b88, ".?AUCGxVertexPNT0@@"),
        (0x6f94_4970, 0x6fbc_6bd0, ".?AVC34Matrix@NTempest@@"),
        (0x6f94_4990, 0x6fbc_6bb0, ".?AUCOpaqueLayer@@"),
        (0x6f94_49b0, 0x6fbc_6bc0, ".?AUCTransparentObject@@"),
    ];
    assert_eq!(BAND_LIFE_STUB_SLOTS, expect_slots);
    assert_eq!(
        BAND_LIFE_THUNK_BINDINGS,
        [
            (0x6f94_48f0_u32, 0x6fbc_6a8c_u32),
            (0x6f94_49d0, 0x6fbc_6a8c),
            (0x6f94_4900, 0x6fbc_6a78),
            (0x6f94_4910, 0x6fbc_6a64),
            (0x6f94_4920, 0x6fbc_6a50),
        ]
    );
    let band = BAND_LIFE_STUB_FARM;
    for (sta, _, _) in BAND_LIFE_STUB_SLOTS {
        assert!((band.0..band.1).contains(&sta), "桩 {sta:#x} 越带界");
    }
    for (sta, _) in BAND_LIFE_THUNK_BINDINGS {
        assert!((band.0..band.1).contains(&sta), "thunk {sta:#x} 越带界");
    }
    assert!(BAND_LIFE_STUB_SLOTS
        .iter()
        .any(|s| s.0 == FN_Q1_BAND_DTOR_STUB));
    assert!(BAND_LIFE_STUB_SLOTS
        .iter()
        .any(|s| s.0 == FN_Q2_BAND_DTOR_STUB));
}

/// B4/B5 登记链三源：push 站谱 1:1 对合（靶∈桩/thunk 谱）；atexit-only
/// 三桩（init 表 1999 项界＋连续三槽承载）；池构造登记桩两件死码候选；
/// 惰性注册对。
#[test]
fn r231_registration_chain() {
    assert_eq!(BAND_LIFE_REG_PUSH_SITES.len(), 11);
    for (sta, target) in BAND_LIFE_REG_PUSH_SITES {
        let hit = BAND_LIFE_STUB_SLOTS.iter().any(|s| s.0 == target)
            || BAND_LIFE_THUNK_BINDINGS.iter().any(|t| t.0 == target);
        assert!(hit, "B4 push 站 {sta:#x} 靶 {target:#x} 未落桩/thunk 谱");
    }
    assert_eq!(FN_ATEXIT, 0x6f77_121f);
    assert_eq!(
        BAND_LIFE_ATEXIT_REG_STUBS,
        [
            (0x6f00_4890_u32, 0x6f94_4970_u32),
            (0x6f00_48a0, 0x6f94_4990),
            (0x6f00_48b0, 0x6f94_49b0),
        ]
    );
    assert_eq!(DYNAMIC_INIT_TABLE, (0x6f94_eb58, 0x6f95_0a94));
    assert_eq!(FN_POOL_CTOR, 0x6f04_d0a0);
    assert_eq!(
        BAND_LIFE_POOL_REG_STUBS,
        [
            (
                0x6f00_4870_u32,
                0x200_u32,
                0x40_u32,
                0x6fbc_6a50_u32,
                0x6f94_4920_u32
            ),
            (0x6f00_48c0, 0x400, 0x18, 0x6fbc_6a8c, 0x6f94_49d0),
        ]
    );
    assert_eq!(
        BAND_LIFE_LAZY_REG_SITES,
        [
            (0x6f13_3f2a_u32, 0x6f94_4950_u32, 0x6f13_3f48_u32),
            (0x6f13_3f66, 0x6f94_4930, 0x6f13_3f84),
        ]
    );
}

/// B6 惰性宿主锚＋其惰性注册两桩落桩谱（双带惰性初始化/尺寸更新体；
/// e0147 既档 join）。
#[test]
fn r231_lazy_host() {
    assert_eq!(FN_BAND_LAZY_HOST, 0x6f13_3f00);
    for (_, stub, _) in BAND_LIFE_LAZY_REG_SITES {
        assert!(BAND_LIFE_STUB_SLOTS.iter().any(|s| s.0 == stub));
    }
}

/// C2/C3/C4 append 站序：附加键栈参源站五站（k0=[esi+0x120] 渲染对象键·
/// k2=[eax+0x38] 唯一非零附加键·k1/k3/k4 push 0）；callee 全表 append 站
/// 与 [`Q2_APPEND_CALLERS`] 对合；k0 慢路两 callee＋四体迭代 helper 首站；
/// caller 闭包＝精灵渲染树提交体唯一消费者。
#[test]
fn r231_append_stations() {
    assert_eq!(
        Q2_APPEND_KEY_SOURCES,
        [
            (0x6f13_75c0_u32, 0x6f13_761a_u32, 0x120_u32),
            (0x6f13_7540, 0x6f13_7588, 0),
            (0x6f13_74c0, 0x6f13_7510, 0x38),
            (0x6f13_7790, 0x6f13_77d8, 0),
            (0x6f13_7460, 0x6f13_7487, 0),
        ]
    );
    // C2/C3 对合：五体 callee 表 append 站（靶=FN_Q2_APPEND）恰 5 站，站址
    // 升序并集＝Q2_APPEND_CALLERS（R229 census 站址升序＝体址序
    // {k4,k2,k1,k0,k3}，与本表 kind 序不对应——集合级对合非逐位）。
    let append_stas: Vec<u32> = Q2_APPEND_CALLEES
        .iter()
        .flat_map(|c| {
            c.iter()
                .filter(|(_, tgt)| *tgt == FN_Q2_APPEND)
                .map(|(sta, _)| *sta)
        })
        .collect();
    assert_eq!(append_stas.len(), 5);
    let mut sorted = append_stas.clone();
    sorted.sort_unstable();
    assert_eq!(sorted, Q2_APPEND_CALLERS.to_vec());
    // C3：k0 慢路新钉两 callee＋门体直呼站唯一；四体迭代 helper 首站对合。
    let k0 = Q2_APPEND_CALLEES[0];
    assert!(k0.contains(&(0x6f13_7611, FN_Q1_PROD_GATE)));
    assert!(k0.contains(&(0x6f13_76b0, FN_Q1_GROW_QUERY)));
    assert!(k0.contains(&(0x6f13_76cb, FN_Q1_GROW_BAND)));
    assert_eq!(Q2_APPEND_CALLEES[1][0].1, Q2_APPEND_ITER_HELPERS[1]);
    assert_eq!(Q2_APPEND_CALLEES[2][0].1, Q2_APPEND_ITER_HELPERS[0]);
    assert_eq!(Q2_APPEND_CALLEES[3][0].1, Q2_APPEND_ITER_HELPERS[2]);
    // C4：caller 闭包（五站全∈提交体 extent·体入口与 C2 源站表一致）。
    assert_eq!(FN_SPRITE_SUBMIT_HOST, 0x6f13_9190);
    assert_eq!(SPRITE_SUBMIT_HOST_EXTENT, (0x6f13_9190, 0x6f13_9293));
    for &(body, caller_sta) in Q2_APPEND_HOST_CALL_SITES.iter() {
        assert!(
            (SPRITE_SUBMIT_HOST_EXTENT.0..SPRITE_SUBMIT_HOST_EXTENT.1).contains(&caller_sta),
            "caller 站 {caller_sta:#x} 越宿主体界"
        );
        assert!(Q2_APPEND_KEY_SOURCES.iter().any(|&(b, _, _)| b == body));
    }
}

/// C5 k0 繁路＝q1 带生产方站级走查锚：站序单调＋0x14 步 lea/计数自增站
/// 界内；对偶扩容族两带零共享；粒度缺省 0xc；C8 五类步长谱既档命名。
#[test]
fn r231_q1_producer_slowpath() {
    assert_eq!(
        Q1_PROD_SLOWPATH_STAS,
        [
            0x6f13_768f_u32,
            0x6f13_7698,
            0x6f13_76a0,
            0x6f13_76b0,
            0x6f13_76cb,
            0x6f13_76d6,
            0x6f13_76ee,
        ]
    );
    let mut prev = 0;
    for &sta in Q1_PROD_SLOWPATH_STAS.iter() {
        assert!(sta > prev, "站序单调（走查锚）");
        prev = sta;
    }
    assert!(Q1_PROD_STRIDE_LEA_STA > Q1_PROD_SLOWPATH_STAS[5]);
    assert!(Q1_PROD_STRIDE_LEA_STA < Q1_PROD_SLOWPATH_STAS[6]);
    assert!(Q1_PROD_COUNT_INC_STA > Q1_PROD_STRIDE_LEA_STA);
    // 对偶扩容族：q1 {7830,9f90} vs q2 {7870,a020}。
    assert_eq!(FN_Q1_GROW_QUERY, 0x6f13_7830);
    assert_eq!(FN_Q1_GROW_BAND, 0x6f13_9f90);
    assert_eq!(FN_Q2_GROW_QUERY, 0x6f13_7870);
    assert_eq!(FN_Q2_GROW_BAND, 0x6f13_a020);
    assert_eq!(Q1_GROW_DEFAULT_GRANULARITY, 0xc);
    // C8：五类子对象带（类 0 主带不在步长面）。
    assert_eq!(
        Q1_PROD_CATEGORY_STRIDES,
        [(1, 0x68), (2, 0x4), (3, 0x164), (4, 0x24)]
    );
}

/// C6/C7 带锚 census＋上下文体 extent：q1 带基恰 3 站/q2 带基恰 4 站
/// （insn 起点统一形·旧表 walker 元素=场址形 +2 量纲注记）；flush 复位对
/// 站级（q1/q2 双带同体复位）；q1 walker extent（C6 读站∈体）；三迭代
/// helper 孪生锚；门体/位置变换锚。
#[test]
fn r231_band_anchors_and_context() {
    assert_eq!(Q1_RECORD_BASE_REFS, [0x6f13_76d6, 0x6f13_80b3, 0x6f94_4990]);
    assert_eq!(
        Q2_RECORD_BASE_CENSUS_STA,
        [0x6f13_7b86, 0x6f13_8210, 0x6f13_9112, 0x6f94_49b0]
    );
    assert_eq!(Q2_RECORD_BASE_REFS[0], Q2_RECORD_BASE_CENSUS_STA[0]);
    assert_eq!(Q2_RECORD_BASE_REFS[2], Q2_RECORD_BASE_CENSUS_STA[2]);
    assert_eq!(Q2_RECORD_BASE_REFS[3], Q2_RECORD_BASE_CENSUS_STA[3]);
    assert_eq!(
        Q2_RECORD_BASE_REFS[1],
        Q2_RECORD_BASE_CENSUS_STA[1] + 2,
        "场址形=insn+2"
    );
    assert_eq!(Q2_WALKER_EXTENT.0, Q2_RECORD_BASE_CENSUS_STA[1]);
    assert_eq!(
        FLUSH_RESET_STA,
        [(0x6f13_981e, 0x6fbc_6bac), (0x6f13_9828, 0x6fbc_6bbc)]
    );
    assert_eq!(FLUSH_RESET_STA[0].1, FLUSH_RESET_COUNTERS[0]);
    assert_eq!(FLUSH_RESET_STA[1].1, FLUSH_RESET_COUNTERS[1]);
    assert_eq!(FLUSH_RESET_STA[1].1, Q2_COUNT);
    assert_eq!(FN_Q1_WALKER, 0x6f13_80a0);
    assert_eq!(Q1_WALKER_EXTENT, (0x6f13_80a0, 0x6f13_8209));
    assert!((Q1_WALKER_EXTENT.0..Q1_WALKER_EXTENT.1).contains(&Q1_RECORD_BASE_REFS[1]));
    assert_eq!(
        Q2_APPEND_ITER_HELPERS,
        [0x6f77_7cc0, 0x6f77_7d00, 0x6f77_7d80]
    );
    assert_eq!(FN_Q1_PROD_GATE, 0x6f13_87e0);
    assert_eq!(FN_POSITION_TRANSFORM, 0x6f1a_a530);
}
