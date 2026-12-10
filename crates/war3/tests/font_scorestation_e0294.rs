//! E-0294 增补（FONT-EV2）建站方定谳面消费验收（FONT-W2 写码窗，2026-12-10；
//! FONT-EV2 取证窗 cff6a036 刚落库定谳的首个消费者——消费窗零 REA job 零
//! 运行期探针零视觉判读）。
//!
//! 权威面＝docs/evidence/e0294.md「增补（2026-12-10 FONT-EV2）」＋
//! evidence/summaries/e0294-station-builder.txt（断言 243/243，双跑同
//! sha256 钉入）。模型来源＝evidence/parsers/probe_e0294_station_builder.py
//! （零桥 capstone 探针）。钉值全部机械摘自摘要行（站址/体长/字节序/位型），
//! 期望值绝不取自本实现输出；行为模型期望值＝独立手工算术（资格门真值表/
//! 门矩阵/÷ 与加权积按位型独立预推）。
//!
//! 面＝①建站方主体 FUN_6f2c2790 定谳；②候选 B 撤销；③站记录全布局表；
//! ④资格门行为模型；⑤采集链＋写穿站全表；⑥六字段门控读矩阵；⑦÷ 魔数
//! （÷10 勘正候选）；⑧加权积；⑨尾段常量；⑩装配体 FUN_6f2e7b70；⑪建帧体
//! FUN_6f2e67f0＋尾写站记录模型；⑫负结论带界；⑬caller 全谱；⑭跨表单源
//! join（replay_saved_score/font/fdf/slot55/statecolor/audio）。
//!
//! feature 门＝无（纯静态常量与行为模型，零真档零渲染依赖——默认门可跑；
//! FONT-W2 验证按任务书另跑 `--features war3/fontraster` 通道复核）。

#![allow(dead_code)]

mod common;

use common::sha256;
use std::path::Path;

use war3::audio::chain::SCREEN_MUSIC_LOOKUP;
use war3::fdf::slot55::tables::SCORE_SCREEN_TABLE;
use war3::font::chain::SET_FONT_FN;
use war3::font::screen_root_chain::CTEXTFRAME_CREATE_FN;
use war3::font::statecolor::{SS_FONTCOLOR_TABLE_ADDR, SS_FONTCOLOR_ZERO_A};
use war3::glue::cases::replay_saved_score::{
    ss_tab3_col_source_index, SS_HOST_TABLE_OFFS, SS_PLAYER_ROW_LIMIT, SS_STATION_ACCESSOR_FN,
    SS_STATION_COL_VALUES_OFF, SS_STATION_DESC_ID_OFF, SS_STATION_FRAMES_OFF, SS_STATION_INDEX_OFF,
    SS_STATION_RECORD_STRIDE, SS_STATION_TAB1_VALUES_OFF, SS_STATION_TAB3_VALUES_OFF,
    SS_STATION_TABLE_OFF, SS_TAB_FILL_BODIES_ARE_CONSUMERS,
};
use war3::glue::cases::score_station::{
    ss_station_div_magic, ss_station_gated_six, ss_station_slot_qualified,
    ss_station_text_frame_writeback, ss_station_weighted_total, SsSlotTaggedStats,
    FN_GAMECREATE_WIDGET_BIND_FN, FN_GAMECREATE_WIDGET_BIND_SPAN, FN_SS_GAME_TYPE_TAIL,
    FN_SS_GLOBAL_SLOT_GET, FN_SS_HANDLE_ASSEMBLE, FN_SS_ROW_CONTAINER_CREATE, FN_SS_SET_SCALE,
    FN_SS_SHADOW_APPLY, GAMECREATE_BIND_BY_NAME_QUERIES, GAMECREATE_CC_PAD_START,
    SS_1A4_PSEUDO_CANDIDATES_EXCLUDED, SS_ACCESSOR_HOST_COUNT, SS_ACCESSOR_HOST_SITES,
    SS_ACCESSOR_SITE_COUNT, SS_ASSEMBLY_RET_SITE, SS_ASSEMBLY_SETNUMBER_SITE, SS_BAR_MODELS,
    SS_BAR_TOP_LOOKUP_SITE, SS_BAR_TOP_NAME, SS_BAR_TOP_NAME_VA, SS_BUILDER_GLOBAL_CTX_SITE,
    SS_BUILDER_RET_SITE, SS_COL4_COLLECTORS, SS_COLUMN_FRAME_CREATE_SITE, SS_COL_ARRAY_WRITES,
    SS_COL_DISP8_SS_BAND_WRITE_SITES, SS_CONTAINER_ALLOC_JOIN, SS_COUNT_FIELD_WRITE_SITE,
    SS_CTEXTFRAME_CREATE_JOIN, SS_DOMAIN_JOIN_FNS, SS_DOMAIN_JOIN_OFFSETS,
    SS_FONT_NAME_RESOLVE_JOIN, SS_FRAME_ASSEMBLY_CALL_SITE, SS_FRAME_ASSEMBLY_FN,
    SS_FRAME_ASSEMBLY_SPAN, SS_FRAME_CONTAINER_ALLOCS, SS_FRAME_CONTAINER_SIZE,
    SS_FRAME_PACKED_COLOR_BITS, SS_FRAME_VT_HIDE_OFF, SS_FRAME_VT_SHOW_OFF, SS_GAME_TYPE_LABELS,
    SS_HOST_ATTRIBUTION_RULE_PROLOGUE, SS_HOST_TABLE_1B0_WRITEBACK_SITE, SS_HOST_TABLE_OFFS_EV2,
    SS_ICON_FALLBACK_NAME, SS_ICON_FALLBACK_NAME_VA, SS_ICON_FALLBACK_SITE,
    SS_JUSTH_FORCE_ZERO_SITE, SS_LOOP2_ACCESSOR_SITE, SS_LOOP2_INDEX_WRITE_SITE,
    SS_LOOP2_SRC_READ_SITES, SS_MASTERFONT_LITERAL_VA, SS_METHOD_HOST_ASSERT_STR_VA,
    SS_METHOD_HOST_FNS, SS_NAME_FRAME_BUILDER_FN, SS_NORMAL_CONFIG_KEY_VA_JOIN,
    SS_POST_COLUMN_SORT_CALL, SS_POST_SOUND_FN_JOIN, SS_POST_SOUND_SITE, SS_POST_TAB_DISPATCH_CALL,
    SS_PRENUMBER_WRITE_SITE, SS_QUAL_GATE_SITES, SS_ROW_CONTAINER_CREATE_SITES,
    SS_ROW_FRAME_STORE_SITE, SS_SET_FONT_JOIN, SS_SHADOW_APPLY_SITES, SS_SHADOW_COLOR_HI_BITS,
    SS_SHADOW_COLOR_LO_BITS, SS_SLOT_INNER_FRAME_SITE, SS_SLOT_INNER_LOOP_BOUND,
    SS_SLOT_SETFONT_SITE, SS_SOUND_INDEX_TABLE_ADDR, SS_SRC_SLOT_FIELD_260_OFF,
    SS_SRC_SLOT_FIELD_264_OFF, SS_SRC_SLOT_FIELD_268_OFF, SS_SRC_SLOT_FIELD_270_OFF,
    SS_SRC_SLOT_FIELD_278_OFF, SS_SRC_SLOT_FIELD_30_BYTE_OFF, SS_SRC_SLOT_FIELD_COLOR_OFF,
    SS_SRC_SLOT_FIELD_QUERY_OFF, SS_SS_BAND_1A4_WRITE_SITES, SS_STATION_BAND_ALLOCATOR_LOCATED,
    SS_STATION_BUILDER_BODY_SPAN, SS_STATION_BUILDER_CALLER_SITE,
    SS_STATION_BUILDER_CANDIDATE_B_REVOKED, SS_STATION_BUILDER_FN,
    SS_STATION_BUILDER_HOST_SLOT55_JOIN, SS_STATION_COUNT_CAP_JOIN, SS_STATION_RECORD_LAYOUT,
    SS_SUB_BUILDER_FNS, SS_TAB1_COLLECTORS, SS_TAB2_COLLECTORS_1_3, SS_TAB2_DIV_MAGIC_BITS,
    SS_TAB2_DIV_MAGIC_SHIFT, SS_TAB2_PTR_LOAD_SITE, SS_TAB3_COL_SOURCES, SS_TAB_FILL_CONSUMER_JOIN,
    SS_TAGGED_OUT_COUNT_OFF, SS_TAGGED_OUT_TABLE_OFF, SS_TEXTFRAME_ALLOC_SITES,
    SS_TEXTFRAME_CONFIG_SITE, SS_TEXTFRAME_CPP_LINES, SS_TEXTFRAME_CTEXT_SITES,
    SS_TEXTFRAME_HOST_248_READ_SITE, SS_TEXTFRAME_HOST_SLOT_OFFS,
    SS_TEXTFRAME_HOST_WRITEBACK_SITES, SS_TEXTFRAME_MASTERFONT_SITES,
    SS_TEXTFRAME_NAME_FAMILY_SITE, SS_TEXTFRAME_PUSH_SITES, SS_TEXTFRAME_SETFONT_SITES,
    SS_TEXTFRAME_SETNUMBER_SITE, SS_TEXTFRAME_SETSCALE_SITE, SS_TEXTFRAME_SHOW_SITE,
    SS_TEXTFRAME_TAIL_WRITEBACK_SITES, SS_TEXT_FRAME_ARG_ORDER, SS_TEXT_FRAME_BUILDER_FN,
    SS_TEXT_FRAME_BUILDER_SPAN, SS_TEXT_FRAME_RET_BYTES,
};

const SUMMARY: &str = "evidence/summaries/e0294-station-builder.txt";
/// FONT-EV2 双跑同哈希（e0294-station-builder.txt；243 断言）。
const SUMMARY_SHA256: &str = "94c3d26dced7855be62dc533967aae59bfbac1374ef652de7c8740aac9188c4b";
/// 断言计数行（摘要尾「断言 243 / 失败 0」）。
const SUMMARY_ASSERTIONS: usize = 243;

fn repo_root() -> std::path::PathBuf {
    let mut p = Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf();
    p.pop();
    p.pop();
    p
}

fn read_summary() -> Vec<u8> {
    let p = repo_root().join(SUMMARY);
    std::fs::read(&p).unwrap_or_else(|e| {
        panic!(
            "摘要缺失 {}：{}（语料/证据在库钉值，缺=红不跳）",
            SUMMARY, e
        )
    })
}

// ─────────────────────────────────────────────────────────────────────────────
// §0 摘要钉值复读
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn t00_summary_digest_and_count() {
    let data = read_summary();
    let got = sha256(&data);
    let got_hex: String = got.iter().map(|b| format!("{:02x}", b)).collect();
    assert_eq!(
        got_hex, SUMMARY_SHA256,
        "e0294-station-builder.txt 摘要 sha256 钉值（FONT-EV2 双跑同哈希）"
    );
    let text = String::from_utf8_lossy(&data);
    let tail = text.lines().last().unwrap_or("");
    assert_eq!(
        tail.trim(),
        format!("断言 {} / 失败 0", SUMMARY_ASSERTIONS),
        "摘要断言计数行（243/243）"
    );
    // 关键体界行复读（机械摘自摘要）。
    assert!(
        text.contains("FUN_6f2c2790 体界 [0x6f2c2790,0x6f2c2beb) len=1115"),
        "建站方主体体界行"
    );
    assert!(
        text.contains("FUN_6f2e7b70 体界 [0x6f2e7b70,0x6f2e7e79) len=777"),
        "装配体体界行"
    );
    assert!(text.contains("len=2016"), "建帧体 len=2016 勘正行在档");
}

// ─────────────────────────────────────────────────────────────────────────────
// §1 建站方主体定谳（面④）
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn t10_builder_body_identity() {
    assert_eq!(
        SS_STATION_BUILDER_FN, 0x6f2c_2790,
        "建站方主体 FUN_6f2c2790"
    );
    assert_eq!(SS_STATION_BUILDER_BODY_SPAN, 1115, "体长 1115B");
    assert_eq!(
        SS_STATION_BUILDER_CALLER_SITE, 0x6f2b_f5da,
        "唯一 E8 caller 站"
    );
    assert_eq!(
        SS_BUILDER_GLOBAL_CTX_SITE, 0x6f2c_27a3,
        "DAT_6fbe4238 全局上下文读站"
    );
    assert_eq!(SS_BUILDER_RET_SITE, 0x6f2c_2bea, "尾裸 ret 站（this 独参）");
    // 宿主＝CScoreScreen 槽55 FUN_6f2bed30——跨表 join（fdf::slot55 单源）。
    assert!(
        SS_STATION_BUILDER_HOST_SLOT55_JOIN,
        "建站方宿主=槽55 体 0x6f2bed30（SCORE_SCREEN_TABLE.slot55_va join）"
    );
    assert_eq!(SCORE_SCREEN_TABLE.slot55_va, 0x6f2b_ed30, "槽55 体 VA 单源");
    // tab 填充体负结论 join（建站方不在三体——FONT-EV 面④-b 收口）。
    assert!(SS_TAB_FILL_CONSUMER_JOIN, "tab 填充体=消费方负结论 join");
}

#[test]
fn t11_candidate_b_revoked() {
    assert!(
        SS_STATION_BUILDER_CANDIDATE_B_REVOKED,
        "候选 B（0x6f2b7160 计数带写方读法）撤销＝定谳"
    );
    assert_eq!(
        FN_GAMECREATE_WIDGET_BIND_FN, 0x6f2b_7180,
        "真宿主 FUN_6f2b7180＝游戏创建屏控件按名绑定初始化体"
    );
    assert_eq!(FN_GAMECREATE_WIDGET_BIND_SPAN, 652, "真宿主体长 652B");
    assert_eq!(
        GAMECREATE_BIND_BY_NAME_QUERIES, 15,
        "按名查 ×15（8 Label＋7 CheckBox/Menu）"
    );
    assert_eq!(
        GAMECREATE_CC_PAD_START, 0x6f2b_717c,
        "CC 填充带起（候选 B 地址在带前＝体中点）"
    );
    // 方法论注：序言 56 8b f1（非 55 8b ec 形——普查漏检根因）；归因规则=最近
    // 55 8B EC 序言＋线性解码覆盖。
    assert_eq!(
        SS_HOST_ATTRIBUTION_RULE_PROLOGUE,
        [0x55, 0x8b, 0xec],
        "宿主归因规则序言字节"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// §2 Loop1 资格门（面④）
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn t20_qual_gate_sites_and_slots() {
    assert_eq!(
        SS_QUAL_GATE_SITES,
        [0x6f2c_27cd, 0x6f2c_27d6, 0x6f2c_27df],
        "资格门三 cmp 站"
    );
    assert_eq!(SS_SRC_SLOT_FIELD_QUERY_OFF, 0x31c, "资格旗域");
    assert_eq!(SS_SRC_SLOT_FIELD_270_OFF, 0x270, "资格域 0x270");
    assert_eq!(SS_SRC_SLOT_FIELD_268_OFF, 0x268, "资格域 0x268（==3 支）");
    assert_eq!(SS_SRC_SLOT_FIELD_260_OFF, 0x260, "Loop2 源域 +0x4 源");
    assert_eq!(SS_SRC_SLOT_FIELD_30_BYTE_OFF, 0x30, "Loop2 源域字节");
    assert_eq!(SS_SRC_SLOT_FIELD_264_OFF, 0x264, "Loop2 源域 +0xc 源");
    assert_eq!(SS_SRC_SLOT_FIELD_278_OFF, 0x278, "Loop2 源域 +0x10 源");
    assert_eq!(SS_SRC_SLOT_FIELD_COLOR_OFF, 0x40, "色源谓词对象域");
    assert_eq!(
        FN_SS_GLOBAL_SLOT_GET, 0x6f1c_3330,
        "全局玩家槽获取体（FUN_6f1c3330 join）"
    );
    assert_eq!(
        SS_STATION_COUNT_CAP_JOIN, SS_PLAYER_ROW_LIMIT,
        "站数上界 12（cmp edi,0xc ↔ SS_PLAYER_ROW_LIMIT join）"
    );
    assert_eq!(SS_PRENUMBER_WRITE_SITE, 0x6f2c_27f0, "Loop1 +0 预编号写站");
    assert_eq!(SS_FRAME_ASSEMBLY_CALL_SITE, 0x6f2c_2802, "装配体调用站");
    assert_eq!(SS_LOOP2_ACCESSOR_SITE, 0x6f2c_2863, "Loop2 站取器站");
    assert_eq!(SS_LOOP2_INDEX_WRITE_SITE, 0x6f2c_286c, "Loop2 +0 重写站");
    assert_eq!(
        SS_LOOP2_SRC_READ_SITES,
        [
            0x6f2c_2874,
            0x6f2c_2877,
            0x6f2c_287b,
            0x6f2c_2884,
            0x6f2c_288f
        ],
        "Loop2 源域读站五枚"
    );
}

/// 资格门真值表（独立手工预推：f31c!=0 ∧ (f270!=0 ∨ f268==3)）。
#[test]
fn t21_qual_gate_truth_table() {
    // f31c==0 → 一律不合格（门首位）。
    assert!(!ss_station_slot_qualified(0, 5, 3), "f31c=0 → 假");
    assert!(!ss_station_slot_qualified(0, 0, 3), "f31c=0∧f268==3 → 假");
    // f31c!=0：f270!=0 支（∨ 短路）。
    assert!(
        ss_station_slot_qualified(1, 7, 0),
        "f31c≠0∧f270≠0 → 真（f268 任意）"
    );
    assert!(
        ss_station_slot_qualified(1, 1, 1),
        "f31c≠0∧f270≠0∧f268≠3 → 真"
    );
    // f31c!=0：f270==0 → f268==3 支。
    assert!(
        ss_station_slot_qualified(1, 0, 3),
        "f31c≠0∧f270=0∧f268==3 → 真"
    );
    assert!(
        !ss_station_slot_qualified(1, 0, 0),
        "f31c≠0∧f270=0∧f268=0 → 假"
    );
    assert!(
        !ss_station_slot_qualified(1, 0, 2),
        "f31c≠0∧f270=0∧f268=2 → 假"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// §3 站记录全字段布局表（0x6cB 带未决③收口）
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn t30_station_record_layout() {
    assert_eq!(SS_STATION_RECORD_LAYOUT.len(), 17, "布局表 17 域");
    // 逐域偏移与形态名（机械摘自面④）。
    let want_offs: [u32; 17] = [
        0x0, 0x4, 0x8, 0xc, 0x10, 0x14, 0x18, 0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30, 0x44, 0x50, 0x5c,
        0x68,
    ];
    let got_offs: Vec<u32> = SS_STATION_RECORD_LAYOUT.iter().map(|f| f.off).collect();
    assert_eq!(got_offs, want_offs, "布局表域偏移全列");
    assert_eq!(
        SS_STATION_RECORD_LAYOUT[0].name, "描述符 id／站序号",
        "+0 双写定性（Loop1 预编号＋Loop2 重写）"
    );
    assert_eq!(
        SS_STATION_RECORD_LAYOUT[4].name, "序号（==-1 隐藏）",
        "+0x10 序号域（源 [slot+0x278]）"
    );
    assert_eq!(SS_STATION_RECORD_LAYOUT[12].name, "名串", "+0x30 名串域");
    assert_eq!(
        SS_STATION_RECORD_LAYOUT[15].kind, "ptr→int[5]",
        "+0x5c 值指针定性（旧「帧指针[5]」勘正）"
    );
    assert_eq!(
        SS_STATION_RECORD_LAYOUT[16].kind, "int[6] 经已备指针",
        "+0x68 tab3 列"
    );
    // 旧消费面偏移 join（replay_saved_score 原登记不动）。
    assert!(
        SS_DOMAIN_JOIN_OFFSETS,
        "站记录域偏移跨表 join（0x1a4/0x6c/0x0/0x10/0x2c/0x5c/0x44/0x50/0x68）"
    );
    assert_eq!(SS_STATION_DESC_ID_OFF, 0x0);
    assert_eq!(SS_STATION_INDEX_OFF, 0x10);
    assert_eq!(SS_STATION_FRAMES_OFF, 0x5c);
    assert_eq!(SS_STATION_COL_VALUES_OFF, 0x44);
    assert_eq!(SS_STATION_TAB1_VALUES_OFF, 0x50);
    assert_eq!(SS_STATION_TAB3_VALUES_OFF, 0x68);
    assert_eq!(SS_STATION_TABLE_OFF, 0x1a4);
    assert_eq!(SS_STATION_RECORD_STRIDE, 0x6c);
    assert_eq!(SS_STATION_ACCESSOR_FN, 0x6f2c_1740, "站取器单源");
}

// ─────────────────────────────────────────────────────────────────────────────
// §4 四列值数组采集链与写穿站全表（面④）
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn t40_collector_chains() {
    assert_eq!(
        SS_COL4_COLLECTORS,
        [0x6f24_d680, 0x6f24_8bb0, 0x6f24_c0d0],
        "+0x44 int[4] 三采集（arr[3]=前三和）"
    );
    assert_eq!(
        SS_TAB1_COLLECTORS,
        [
            0x6f24_d6a0,
            0x6f24_d690,
            0x6f24_d570,
            0x6f24_d560,
            0x6f24_8e80
        ],
        "+0x50 int[5] 顺序五采集"
    );
    assert_eq!(
        SS_TAB2_COLLECTORS_1_3,
        [0x6f24_8ba0, 0x6f24_9340, 0x6f24_a520],
        "+0x5c 元素 [1..3] 三采集"
    );
    // tab3 六列源（含两和列＋float 截断列；列 2↔索引 5 置换消费侧 join）。
    let elems: Vec<usize> = SS_TAB3_COL_SOURCES.iter().map(|c| c.elem).collect();
    assert_eq!(elems, vec![0, 1, 2, 3, 4, 5], "tab3 列源覆盖全六元素");
    assert_eq!(
        SS_TAB3_COL_SOURCES[2].fns,
        &[0x6f24_87a0, 0x6f24_a4a0][..],
        "elem2＝FUN_6f2487a0+FUN_6f24a4a0 和列"
    );
    assert_eq!(
        SS_TAB3_COL_SOURCES[3].fns,
        &[0x6f24_d590, 0x6f77_12e0][..],
        "elem3＝FUN_6f24d590 float→FUN_6f7712e0 截断"
    );
    assert_eq!(
        SS_TAB3_COL_SOURCES[5].fns,
        &[0x6f24_87b0, 0x6f24_a4b0][..],
        "elem5＝FUN_6f2487b0+FUN_6f24a4b0 和列（列 2 显示源）"
    );
    assert_eq!(
        ss_tab3_col_source_index(2),
        5,
        "列 2↔索引 5 置换消费侧 join"
    );
    assert_eq!(ss_tab3_col_source_index(4), 4, "非列 2 恒等");
    // 出参对象获取体与域偏移。
    assert_eq!(
        war3::glue::cases::score_station::FN_SS_TAGGED_STATS_SOURCE,
        0x6f24_7c00,
        "六字段出参对象获取体 FUN_6f247c00"
    );
    assert_eq!(SS_TAGGED_OUT_COUNT_OFF, 0x4, "出参计数域 [edx+4]");
    assert_eq!(SS_TAGGED_OUT_TABLE_OFF, 0x8, "出参表域 [edx+8]");
    assert_eq!(SS_TAB2_PTR_LOAD_SITE, 0x6f2c_29a6, "+0x5c 首 LOAD 站");
}

/// 写穿站全表 20 行逐行对拍（体序如实——+0x68 段 elem5 先于 elem3/4 落写）。
#[test]
fn t41_col_array_writes_full_table() {
    assert_eq!(SS_COL_ARRAY_WRITES.len(), 20, "写穿站 20 行（4+5+5+6）");
    let want: [(u32, usize, u32, u32); 20] = [
        (0x44, 0, 0x00, 0x6f2c_28cb),
        (0x44, 1, 0x04, 0x6f2c_28d6),
        (0x44, 2, 0x08, 0x6f2c_28e3),
        (0x44, 3, 0x0c, 0x6f2c_28f1),
        (0x50, 0, 0x00, 0x6f2c_28fe),
        (0x50, 1, 0x04, 0x6f2c_290a),
        (0x50, 2, 0x08, 0x6f2c_2917),
        (0x50, 3, 0x0c, 0x6f2c_2924),
        (0x50, 4, 0x10, 0x6f2c_2933),
        (0x5c, 1, 0x04, 0x6f2c_29b3),
        (0x5c, 2, 0x08, 0x6f2c_29c0),
        (0x5c, 3, 0x0c, 0x6f2c_29cd),
        (0x5c, 4, 0x10, 0x6f2c_29e1),
        (0x5c, 5, 0x14, 0x6f2c_29f7),
        (0x68, 0, 0x00, 0x6f2c_2a04),
        (0x68, 1, 0x04, 0x6f2c_2a16),
        (0x68, 2, 0x08, 0x6f2c_2a36),
        (0x68, 5, 0x14, 0x6f2c_2a5c),
        (0x68, 3, 0x0c, 0x6f2c_2a71),
        (0x68, 4, 0x10, 0x6f2c_2a8a),
    ];
    for (i, (w, row)) in want.iter().zip(SS_COL_ARRAY_WRITES.iter()).enumerate() {
        assert_eq!(
            (row.arr_off, row.elem, row.elem_off, row.site),
            *w,
            "写穿站行 {}（域 {:#x} 元素 {}）",
            i,
            w.0,
            w.1
        );
    }
    // +0x5c 无 elem0 行（建站方只写 [1..5]——[0] 写方不在本体沿留）。
    assert!(
        SS_COL_ARRAY_WRITES
            .iter()
            .all(|w| w.arr_off != 0x5c || w.elem != 0),
        "+0x5c 无元素 0 写行"
    );
    // elem_off == elem*4 位级自洽（写穿元素偏移机械对拍）。
    for w in SS_COL_ARRAY_WRITES.iter() {
        assert_eq!(
            w.elem_off,
            (w.elem as u32) * 4,
            "域 {:#x} 元素 {} 偏移=元素×4",
            w.arr_off,
            w.elem
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// §5 六字段门控读行为矩阵（面④；门站本窗机械对拍复核）
// ─────────────────────────────────────────────────────────────────────────────

/// 门矩阵（独立手工预推）：[0]/[1] 计数≠0；[2]/[3] 计数>1；[6]/[7] 计数>2；
/// 门失败路=0。
#[test]
fn t50_gated_six_matrix() {
    let mk = |count: u32, table: [i32; 8]| SsSlotTaggedStats { count, table };
    let full = [10, 11, 12, 13, 14, 15, 16, 17];
    // count=0 → 全零（xor eax,eax 路）。
    assert_eq!(
        ss_station_gated_six(&mk(0, full)),
        [0, 0, 0, 0, 0, 0],
        "count=0 → 六域全零"
    );
    // count=1 → [0]/[1] 取值，余零。
    assert_eq!(
        ss_station_gated_six(&mk(1, full)),
        [10, 11, 0, 0, 0, 0],
        "count=1 → 仅 [0]/[1]"
    );
    // count=2 → [0..3] 取值，[6]/[7] 零。
    assert_eq!(
        ss_station_gated_six(&mk(2, full)),
        [10, 11, 12, 13, 0, 0],
        "count=2 → 加 [2]/[3]"
    );
    // count=3 → 全六取值（[6]/[7] 门开）。
    assert_eq!(
        ss_station_gated_six(&mk(3, full)),
        [10, 11, 12, 13, 16, 17],
        "count=3 → [6]/[7]（表下标跳过 [4]/[5]）"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// §6 ÷ 魔数机器语义（面④；÷10 勘正候选——证据标签 ÷12 不改档如实登记）
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn t60_div_magic_machine_semantics() {
    assert_eq!(
        SS_TAB2_DIV_MAGIC_BITS, 0xcccc_cccd,
        "魔数位型（b8 cd cc cc cc @0x6f2c29d0）"
    );
    assert_eq!(SS_TAB2_DIV_MAGIC_SHIFT, 3, "shr edx,3");
    // 机械对拍（独立算术预推——mul 高 32 位 + shr3）：
    //   x=24 → 2（÷10 与 ÷12 同值，不判别）；x=120 → 12（÷10；÷12 应为 10）；
    //   x=240 → 24（÷10；÷12 应为 20）；x=1200 → 120。
    assert_eq!(ss_station_div_magic(24), 2, "x=24（两读同值不判别）");
    assert_eq!(
        ss_station_div_magic(120),
        12,
        "x=120 → ÷10（÷12 标签判别点）"
    );
    assert_eq!(ss_station_div_magic(240), 24, "x=240 → ÷10");
    assert_eq!(ss_station_div_magic(1200), 120, "x=1200 → ÷10");
    // 勘正候选对照：÷12 编译器魔数应为 0xaaaaaaab（2^35/12 向上取整）——
    // 若证据标签成立，本断言的 12/24 应分别为 10/20；字节序为准，标签列勘
    // 正候选归 E-0294 归属窗复核。
    let div12_magic: u64 = 0xaaaa_aaab;
    let div12 = |x: u32| (((div12_magic * x as u64) >> 32) as u32) >> 3;
    assert_eq!(div12(120), 10, "对照：真 ÷12 魔数对 x=120 产出 10");
    assert_ne!(
        ss_station_div_magic(120),
        div12(120),
        "字节序产出≠÷12 语义——÷12 标签为误标的算术证据"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// §7 加权积（面④）
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn t70_weighted_total() {
    // (a+b+c)×base，独立算术预推；imul 环绕语义。
    assert_eq!(ss_station_weighted_total(1, 2, 3, 10), 60, "(1+2+3)×10");
    assert_eq!(ss_station_weighted_total(0, 0, 0, 999), 0, "全零基");
    // 环绕：i32::MAX 单边溢出保持 wrapping。
    assert_eq!(
        ss_station_weighted_total(1, 0, 0, i32::MAX),
        i32::MAX,
        "(1+0+0)×i32::MAX 环绕"
    );
    assert_eq!(
        ss_station_weighted_total(2, 0, 0, i32::MAX),
        -2,
        "(2+0+0)×i32::MAX 环绕为 -2"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// §8 尾段常量（面④）
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn t80_tail_constants() {
    assert_eq!(
        SS_SUB_BUILDER_FNS,
        [
            (0x6f2e_4de0, 0x2c),
            (0x6f2e_8ee0, 0x4),
            (0x6f2e_9d40, 0x10),
            (0x6f2e_5240, 0xc),
        ],
        "四子建器（值源域序 +0x2c/+4/+0x10/+0xc）"
    );
    assert_eq!(
        SS_TEXTFRAME_PUSH_SITES,
        [
            (0x6f2c_2abd, 0x24),
            (0x6f2c_2ac0, 0x28),
            (0x6f2c_2ac3, 0x1c),
            (0x6f2c_2ac6, 0x20),
            (0x6f2c_2acb, 0x14),
            (0x6f2c_2ace, 0x18),
        ],
        "FUN_6f2e67f0 六压栈站（右→左；第 1 栈参=站 idx 前段压入）"
    );
    assert_eq!(SS_NAME_FRAME_BUILDER_FN, 0x6f2e_7b20, "名帧子建器");
    assert_eq!(
        SS_POST_COLUMN_SORT_CALL,
        (0x6f2c_2b44, 3, 0),
        "列排序 (this,3,0)"
    );
    assert_eq!(
        SS_POST_TAB_DISPATCH_CALL,
        (0x6f2c_2b4d, 0),
        "tab 派发 (this,0)"
    );
    assert_eq!(SS_POST_SOUND_SITE, 0x6f2c_2b6b, "音效站");
    assert_eq!(
        SS_SOUND_INDEX_TABLE_ADDR, 0x6fb6_8fe8,
        "音效索引表 [ecx*4+表]"
    );
    assert!(
        SS_POST_SOUND_FN_JOIN,
        "音效体=audio::chain::SCREEN_MUSIC_LOOKUP join"
    );
    assert_eq!(SCREEN_MUSIC_LOOKUP, 0x6f33_b540, "SCREEN_MUSIC_LOOKUP 单源");
    // 游戏类型三串（字面/VA/站）。
    let labels: Vec<&str> = SS_GAME_TYPE_LABELS.iter().map(|l| l.0).collect();
    assert_eq!(
        labels,
        vec!["Tournament", "Multiplayer", "Custom"],
        "三串字面"
    );
    assert_eq!(SS_GAME_TYPE_LABELS[0].1, 0x6f98_5c44, "Tournament 串 VA");
    assert_eq!(SS_GAME_TYPE_LABELS[1].1, 0x6f98_5c50, "Multiplayer 串 VA");
    assert_eq!(SS_GAME_TYPE_LABELS[2].1, 0x6f95_0b68, "Custom 串 VA");
    assert_eq!(SS_GAME_TYPE_LABELS[0].2, 0x6f2c_2ba5, "Tournament push 站");
    assert_eq!(SS_GAME_TYPE_LABELS[1].2, 0x6f2c_2bb5, "Multiplayer push 站");
    assert_eq!(SS_GAME_TYPE_LABELS[2].2, 0x6f2c_2bbc, "Custom push 站");
    assert_eq!(
        FN_SS_GAME_TYPE_TAIL, 0x6f2b_2230,
        "游戏类型收尾体（e0215 对合）"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// §9 行/列文本帧装配体 FUN_6f2e7b70（面⑤）
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn t90_frame_assembly_constants() {
    assert_eq!(SS_FRAME_ASSEMBLY_FN, 0x6f2e_7b70, "装配体");
    assert_eq!(SS_FRAME_ASSEMBLY_SPAN, 777, "体长 777B");
    assert_eq!(
        SS_COUNT_FIELD_WRITE_SITE, 0x6f2e_7b85,
        "[this+0x184]=count 真写方站（候选 B 读法撤销后的真身）"
    );
    assert_eq!(SS_BAR_TOP_NAME, "ScoreScreenBarTop");
    assert_eq!(SS_BAR_TOP_NAME_VA, 0x6f98_5df8, "名串 VA");
    assert_eq!(
        SS_BAR_TOP_LOOKUP_SITE, 0x6f2e_7b8b,
        "按名查站→[this+0x20c][0]"
    );
    assert_eq!(
        SS_BAR_MODELS,
        [
            (0x6f98_5e10, "ScoreScreen-CenterBar.mdl"),
            (0x6f98_5e58, "ScoreScreen-BottomBar.mdl"),
        ],
        "中带/底带模型串"
    );
    assert_eq!(FN_SS_ROW_CONTAINER_CREATE, 0x6f0a_40f0, "行容器创建体");
    assert_eq!(
        SS_ROW_CONTAINER_CREATE_SITES,
        [0x6f2e_7bb6, 0x6f2e_7c21],
        "行容器创建×2（中带/底带）"
    );
    assert_eq!(SS_ROW_FRAME_STORE_SITE, 0x6f2e_7ca6, "行帧落位站");
    assert_eq!(SS_COLUMN_FRAME_CREATE_SITE, 0x6f2e_7cbe, "列帧惰性创建站");
    assert!(
        SS_CTEXTFRAME_CREATE_JOIN,
        "CTextFrame 创建体 join（0x6f0a9560）"
    );
    assert_eq!(CTEXTFRAME_CREATE_FN, 0x6f0a_9560, "CTextFrame 创建体单源");
    assert_eq!(
        war3::glue::cases::score_station::FN_SS_STATION_Y_CALC,
        0x6f2c_16f0,
        "站 y 位置计算体"
    );
    assert_eq!(SS_SLOT_INNER_FRAME_SITE, 0x6f2e_7d26, "槽内帧创建站");
    assert_eq!(SS_SLOT_INNER_LOOP_BOUND, 0x14, "5 槽内环界（cmp ecx,0x14）");
    assert_eq!(SS_SLOT_SETFONT_SITE, 0x6f2e_7dde, "槽内 SetFont 站");
    assert!(
        SS_SET_FONT_JOIN && SET_FONT_FN == 0x6f09_ce60,
        "SetFont 体 join"
    );
    assert_eq!(SS_JUSTH_FORCE_ZERO_SITE, 0x6f2e_7e08, "JustH 强制 0 站");
    assert_eq!(SS_SHADOW_COLOR_HI_BITS, 0x3b03_126f, "影色高位型");
    assert_eq!(SS_SHADOW_COLOR_LO_BITS, 0xbb03_126f, "影色低位型");
    assert_eq!(SS_FRAME_PACKED_COLOR_BITS, 0xff00_0000, "打包主色位型");
    assert_eq!(
        war3::glue::cases::score_station::SS_FAMILY_2C_READ_ADDR,
        SS_FONTCOLOR_TABLE_ADDR + 0xc,
        "0x2c 成员地址=族表+0xc（单源派生）"
    );
    assert_eq!(SS_FONTCOLOR_TABLE_ADDR, 0x6fb6_9420, "族表基址单源");
    assert_eq!(SS_FONTCOLOR_ZERO_A, 0xff00_0000, "0x2c 成员值域 join");
    assert_eq!(FN_SS_SHADOW_APPLY, 0x6f0a_9390, "影色施加体");
    assert_eq!(
        SS_SHADOW_APPLY_SITES,
        [0x6f2e_7e2b, 0x6f2e_6a66, 0x6f2e_6cca, 0x6f2e_6f15],
        "影色施加四站（装配体一站＋建帧体三站）"
    );
    assert_eq!(
        SS_ASSEMBLY_SETNUMBER_SITE, 0x6f2e_7e36,
        "装配体 SetNumber 站"
    );
    assert_eq!(
        SS_HOST_TABLE_1B0_WRITEBACK_SITE, 0x6f2e_7e4b,
        "帧槽回写站（[this+0x1b0]）"
    );
    assert_eq!(SS_ASSEMBLY_RET_SITE, 0x6f2e_7e76, "装配体尾 ret 4 站");
}

// ─────────────────────────────────────────────────────────────────────────────
// §10 站文本帧惰性建帧体 FUN_6f2e67f0（面③）
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn t100_text_frame_builder_constants() {
    assert_eq!(SS_TEXT_FRAME_BUILDER_FN, 0x6f2e_67f0, "建帧体");
    assert_eq!(SS_TEXT_FRAME_BUILDER_SPAN, 2016, "体长 2016B（勘正）");
    assert_eq!(SS_TEXT_FRAME_RET_BYTES, 0x1c, "ret 0x1c＝七栈参");
    assert_eq!(
        SS_TEXT_FRAME_ARG_ORDER,
        [
            "station_idx",
            "+0x18",
            "+0x14",
            "+0x20",
            "+0x1c",
            "+0x28",
            "+0x24"
        ],
        "栈参序（FUN_6f2c2790 传站字段）"
    );
    // 0x1dc×3 分配（行 0x5f6/0x638/0x678——FONT-EV「×2」勘正）。
    assert_eq!(SS_FRAME_CONTAINER_SIZE, 0x1dc, "容器尺寸");
    assert_eq!(SS_FRAME_CONTAINER_ALLOCS, 3, "分配×3（勘正）");
    assert_eq!(SS_TEXTFRAME_CPP_LINES, [0x5f6, 0x638, 0x678], "行号三枚");
    let alloc_rows: Vec<(u32, u32)> = SS_TEXTFRAME_ALLOC_SITES
        .iter()
        .map(|r| (r.0, r.1))
        .collect();
    assert_eq!(
        alloc_rows,
        vec![
            (0x6f2e_6886, 0x6f2e_6890),
            (0x6f2e_6b04, 0x6f2e_6b0e),
            (0x6f2e_6d69, 0x6f2e_6d73)
        ],
        "三组（push 行号, push 0x1dc）站"
    );
    let alloc_cores: Vec<u32> = SS_TEXTFRAME_ALLOC_SITES.iter().map(|r| r.2).collect();
    assert_eq!(
        alloc_cores,
        vec![0x6f2e_6895, 0x6f2e_6b13, 0x6f2e_6d78],
        "分配核三站（体 join HFACE_POOL_ALLOC_THUNK_FN）"
    );
    assert!(
        SS_CONTAINER_ALLOC_JOIN,
        "容器分配核=font::face_load 池分配 thunk join"
    );
    assert!(
        SS_FONT_NAME_RESOLVE_JOIN,
        "版本化名解析体 join（0x6f324ad0）"
    );
    assert_eq!(
        SS_TEXTFRAME_CTEXT_SITES,
        [0x6f2e_6995, 0x6f2e_6bf9, 0x6f2e_6e45],
        "CTextFrame 创建三站（menu-ev9 对合）"
    );
    assert_eq!(SS_MASTERFONT_LITERAL_VA, 0x6f97_756c, "MasterFont 字面 VA");
    assert_eq!(
        SS_TEXTFRAME_MASTERFONT_SITES,
        [0x6f2e_69ff, 0x6f2e_6c63, 0x6f2e_6eaf],
        "MasterFont 三站"
    );
    assert_eq!(
        SS_TEXTFRAME_SETFONT_SITES,
        [0x6f2e_6a12, 0x6f2e_6c76, 0x6f2e_6ec2],
        "SetFont 三站（menu-ev10 对合）"
    );
    assert_eq!(
        SS_TEXTFRAME_CONFIG_SITE, 0x6f2e_6a24,
        "'ScoreScreenNormal' config 读站"
    );
    assert!(
        SS_NORMAL_CONFIG_KEY_VA_JOIN,
        "config 键 VA 单源 join（0x6f985de4）"
    );
    assert_eq!(SS_TEXTFRAME_SETSCALE_SITE, 0x6f2e_6a2f, "SetScale 站");
    assert_eq!(FN_SS_SET_SCALE, 0x6f0b_d7c0, "SetScale 体");
    assert_eq!(SS_TEXTFRAME_NAME_FAMILY_SITE, 0x6f2e_6aa8, "名族装配站");
    assert_eq!(FN_SS_HANDLE_ASSEMBLE, 0x6f0a_62a0, "名族装配体");
    assert_eq!(SS_TEXTFRAME_SETNUMBER_SITE, 0x6f2e_6ab3, "SetNumber 站");
    assert_eq!(SS_TEXTFRAME_SHOW_SITE, 0x6f2e_6ac2, "vt+0xd4 显站");
    assert_eq!(SS_FRAME_VT_SHOW_OFF, 0xd4, "显虚槽偏移（E-0059 极性）");
    assert_eq!(SS_FRAME_VT_HIDE_OFF, 0xd0, "隐虚槽偏移");
    assert_eq!(SS_ICON_FALLBACK_NAME_VA, 0x6f98_5cdc, "图标回退名 VA");
    assert_eq!(
        SS_ICON_FALLBACK_NAME, "UI\\Glues\\ScoreScreen\\scorescreen-hero-archmage.blp",
        "图标回退名字面"
    );
    assert_eq!(SS_ICON_FALLBACK_SITE, 0x6f2e_6a9b, "图标回退名站");
    assert_eq!(
        SS_TEXTFRAME_HOST_WRITEBACK_SITES,
        [0x6f2e_6972, 0x6f2e_6bd4, 0x6f2e_6e23, 0x6f2e_6f2c],
        "宿主表回写四站（0x23c 三数组＋0x248 表支）"
    );
    assert_eq!(
        SS_TEXTFRAME_HOST_248_READ_SITE, 0x6f2e_6979,
        "0x248 判空读站"
    );
    assert_eq!(
        SS_TEXTFRAME_HOST_SLOT_OFFS,
        [0x0, 0x4, 0x8],
        "三数组帧槽偏移"
    );
    assert_eq!(
        SS_HOST_TABLE_OFFS_EV2,
        [0x1b0, 0x200, 0x20c, 0x230, 0x23c, 0x248],
        "宿主表指针全谱（FONT-EV2 沿留面六枚）"
    );
    assert_eq!(
        SS_HOST_TABLE_OFFS,
        [0x1b0, 0x230, 0x23c, 0x248],
        "旧四域表（子集，钉值不动）"
    );
}

/// 尾写站记录模型（面③「传入值往返」）：六域各写回自身值；写序与站表对合。
#[test]
fn t101_text_frame_writeback_model() {
    let got = ss_station_text_frame_writeback(101, 202, 303, 404, 505, 606);
    assert_eq!(
        got,
        [
            (0x14, 101),
            (0x18, 202),
            (0x1c, 303),
            (0x20, 404),
            (0x24, 505),
            (0x28, 606),
        ],
        "传入值往返（域序=体序 +0x14..+0x28）"
    );
    // 站表与写回域序逐站对合。
    let offs: Vec<u32> = SS_TEXTFRAME_TAIL_WRITEBACK_SITES
        .iter()
        .map(|(o, _)| *o)
        .collect();
    assert_eq!(offs, vec![0x14, 0x18, 0x1c, 0x20, 0x24, 0x28], "尾写站域序");
    let sites: Vec<u32> = SS_TEXTFRAME_TAIL_WRITEBACK_SITES
        .iter()
        .map(|(_, s)| *s)
        .collect();
    assert_eq!(
        sites,
        vec![
            0x6f2e_6f9b,
            0x6f2e_6fa1,
            0x6f2e_6fa7,
            0x6f2e_6fad,
            0x6f2e_6fb3,
            0x6f2e_6fb9,
        ],
        "尾写站 VA 六枚"
    );
    // 模型域序==写回域序（+0x14 起步）。
    let model_offs: Vec<u32> = ss_station_text_frame_writeback(0, 0, 0, 0, 0, 0)
        .iter()
        .map(|(o, _)| *o)
        .collect();
    assert_eq!(model_offs, offs, "模型写序==站表域序");
}

// ─────────────────────────────────────────────────────────────────────────────
// §11 负结论带界（面⑦）＋caller 全谱（面⑥）
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn t110_negative_findings() {
    assert!(
        !SS_STATION_BAND_ALLOCATOR_LOCATED,
        "站带基/宿主表指针分配方未定位（CScoreScreen ctor 沿留）"
    );
    assert_eq!(SS_SS_BAND_1A4_WRITE_SITES, 0, "SS 带 +0x1a4 写站零命中");
    assert_eq!(
        SS_COL_DISP8_SS_BAND_WRITE_SITES, 0,
        "SS 带 +0x44/+0x50/+0x5c/+0x68 disp8 写站零命中"
    );
    assert_eq!(
        SS_METHOD_HOST_ASSERT_STR_VA, 0x6f98_5d20,
        "CScoreScreen.cpp 断言串 VA"
    );
    assert_eq!(
        SS_METHOD_HOST_FNS,
        [0x6f2e_4de0, 0x6f2e_67f0, 0x6f2e_7ed0, 0x6f2e_8ee0],
        "方法域宿主四函数（断言串引用恰 4）"
    );
    assert_eq!(
        SS_1A4_PSEUDO_CANDIDATES_EXCLUDED,
        [0x6f2a_ebe0, 0x6f2e_6520, 0x6f2a_7660, 0x6f2b_baf0],
        "伪候选排除（换屏族/BN 邀请屏 +0x1a4 他类字段）"
    );
}

#[test]
fn t120_accessor_host_census() {
    assert_eq!(SS_ACCESSOR_HOST_COUNT, 22, "宿主数 22");
    assert_eq!(SS_ACCESSOR_SITE_COUNT, 29, "E8 站数 29");
    assert_eq!(SS_ACCESSOR_HOST_SITES.len(), 22, "全谱表 22 行");
    let total: usize = SS_ACCESSOR_HOST_SITES.iter().map(|(_, s)| s.len()).sum();
    assert_eq!(total, 29, "全谱站数合计 29");
    // 本体双站（Loop1/Loop2）。
    let self_row = SS_ACCESSOR_HOST_SITES
        .iter()
        .find(|(h, _)| *h == 0x6f2c_2790)
        .expect("本体在谱");
    assert_eq!(
        self_row.1,
        &[0x6f2c_27eb, 0x6f2c_2863][..],
        "本体双站（Loop1 预编号/Loop2 填充）"
    );
    // 抽查：tab0 填充体双站＋建帧体单站。
    let tab0 = SS_ACCESSOR_HOST_SITES
        .iter()
        .find(|(h, _)| *h == 0x6f2b_5d60)
        .expect("tab0 体在谱");
    assert_eq!(tab0.1, &[0x6f2b_5de3, 0x6f2b_5e53][..], "tab0 体双站");
    let tfb = SS_ACCESSOR_HOST_SITES
        .iter()
        .find(|(h, _)| *h == 0x6f2e_67f0)
        .expect("建帧体在谱");
    assert_eq!(tfb.1, &[0x6f2e_681d][..], "建帧体单站");
    // 三站宿主（FUN_6f2ed400 面⑥记 3 站）。
    let d400 = SS_ACCESSOR_HOST_SITES
        .iter()
        .find(|(h, _)| *h == 0x6f2e_d400)
        .expect("0x6f2ed400 在谱");
    assert_eq!(d400.1.len(), 3, "0x6f2ed400 三站宿主");
}

// ─────────────────────────────────────────────────────────────────────────────
// §12 跨域单源 join 汇总
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn t130_domain_joins() {
    assert!(SS_DOMAIN_JOIN_FNS, "SS 域四体单源 join");
    assert!(SS_DOMAIN_JOIN_OFFSETS, "站记录域偏移 join");
    assert!(SS_NORMAL_CONFIG_KEY_VA_JOIN, "config 键 VA join");
    assert!(SS_CONTAINER_ALLOC_JOIN, "容器分配核 join");
    assert!(SS_FONT_NAME_RESOLVE_JOIN, "版本化名解析体 join");
    assert!(SS_CTEXTFRAME_CREATE_JOIN, "CTextFrame 创建体 join");
    assert!(SS_SET_FONT_JOIN, "SetFont 体 join");
    assert!(SS_POST_SOUND_FN_JOIN, "音效体 join");
    assert!(SS_STATION_BUILDER_HOST_SLOT55_JOIN, "槽55 宿主 join");
    assert!(SS_TAB_FILL_CONSUMER_JOIN, "tab 填充体负结论 join");
}
