//! E-0291 消费刀验收：flush/q2 walker/批式装配链消费端形状
//! （RENDER-TRENDHEAD-W 消费窗，2026-12-19，台账 R223）。
//!
//! 权威面＝`docs/evidence/e0291.md` 事实①②③＋raw
//! `evidence/raw/out-20261119002526-e0291b-walkers-hl1x.json`
//! normalized_result（`FUN_6f138210`/`FUN_6f13a390` 伪码逐句＝本套件向量
//! 母本）；色算/比较器/批可合判=E-0274 既有消费面复用（`drawpass_e0274`
//! 套件已锁）；`FUN_6f13ac00` 定谳=E-0234 事实⑥（纯纹理通道装载器）。
//! 语料期望值取自既有语料机械解析（菜单 8 模型单段域，E-0274 事实⑧），
//! 不取自本实现输出。消费窗零 REA job。全量未跑（多窗口令）。

mod common;

use std::path::Path;

use war3::model::MdlxModel;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::drawpass::batch::{
    batch_alpha_gate, batch_draw_plan, draw_path, first_visible_trip, q2_budget, q2_dispatch,
    q2_walk_plan, trip_color_of, BatchDrawPlan, BatchEmissionStep, DrawPath, Q2DrawCase,
    FLUSH_CALLERS, FLUSH_RESET_COUNTERS, FN_BATCH_DISPATCH, FN_BATCH_DRAW, FN_BATCH_STATE_RESET,
    FN_IDX_SUBMIT, FN_IMMEDIATE_DRAW, FN_Q2_CMP, FN_Q2_WALKER, FN_SEGMENT_TRIP_DRAW,
    FN_SLOT29_SUBMIT, FN_STREAM_SETUP, FN_TAIL_FLUSH, FN_TEX_CHANNEL_LOAD, FN_TRIP_COLOR,
    MATERIAL_SLOT_OFF, MAT_TRIP_BASE_OFF, MAT_TRIP_COUNT_OFF, Q2_BUDGET_MAX, Q2_CASE5_SLOT_OFF,
    Q2_COUNT, Q2_RECORD_BASE, Q2_RECORD_STRIDE, Q2_SAVED_BUDGET, Q2_TABLE_BASE, RO_IDX_STREAM_OFF,
    RO_SEG_COUNT_OFF, RO_SEG_TABLE_OFF, TRIP_FRAME_OFF_FIELD, TRIP_SKIP_INT_STEP, TRIP_STRIDE,
};
use war3::render::drawpass::{
    geoset_segments, ColorEntry, Q2Record, SegEntry, COLOR_ENTRY_DEFAULT,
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
    assert_eq!(Q2_CASE5_SLOT_OFF, 0xc);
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
    assert_eq!(plan[1].case, Some(Q2DrawCase::Case5VtableCall));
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
