//! E-0294 增补（FONT-EV2/FONT-EV3）建站方＋装配宿主定谳面消费验收
//! （FONT-W2/FONT-W3 写码窗，2026-12-10；两取证窗刚落库定谳的首个消费者
//! ——消费窗零 REA job 零运行期探针零视觉判读）。
//!
//! 权威面＝docs/evidence/e0294.md「增补（2026-12-10 FONT-EV2）」＋
//! evidence/summaries/e0294-station-builder.txt（断言 243/243，双跑同
//! sha256 钉入）＋「增补（2026-12-10 FONT-EV3）」＋
//! evidence/summaries/e0294-ss-ctor-alloc.txt（断言 167/167，双跑同
//! sha256 钉入）。模型来源＝evidence/parsers/probe_e0294_station_builder.py
//! ＋probe_e0294_ss_ctor_alloc.py（零桥 capstone 探针）。钉值全部机械摘自
//! 摘要行（站址/体长/字节序/位型/RTTI tag），期望值绝不取自本实现输出；
//! 行为模型期望值＝独立手工算术（资格门真值表/门矩阵/÷ 与加权积/薄壳双路/
//! 元素 ctor memset 字节按位型独立预推）。
//!
//! 面＝①建站方主体 FUN_6f2c2790 定谳；②候选 B 撤销；③站记录全布局表；
//! ④资格门行为模型；⑤采集链＋写穿站全表；⑥六字段门控读矩阵；⑦÷ 魔数
//! （÷10 勘正候选）；⑧加权积；⑨尾段常量；⑩装配体 FUN_6f2e7b70；⑪建帧体
//! FUN_6f2e67f0＋尾写站记录模型；⑫普查口径升级（FONT-EV3 面⑩——分配方
//! 已定位/带内 6 站/114 站全库）；⑬caller 全谱；⑭跨表单源 join；⑮ctor
//! 定谳面（FONT-EV3 面①②③⑧⑨——体界/薄壳/双 vtable/初值带/RTTI·COL·
//! CHD/次表九槽/槽55 族）；⑯分配方＝九容器构造期 grow（FONT-EV3 面④⑤⑥⑦
//! ——站带容器/grow helper/重分配体/预编号环/九容器全表/int 清零对）；
//! ⑰PlayerScoreData 元素 ctor（FONT-EV3 面⑪——零域/RCString/四三元组/
//! 初始化模型）。
//!
//! feature 门＝无（纯静态常量与行为模型，零真档零渲染依赖——默认门可跑；
//! 验证按任务书另跑 `--features war3/fontraster` 通道复核）。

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
use war3::glue::cases::score_station::{
    ss_station_record_array_init, ss_thin_shell_ret_site, FN_CTOR_TAIL_KEYBOARD_FOCUS,
    FN_SS_STATION_MOVE_FN, SS_1A4_DISP32_TOTAL_SITES, SS_1A4_IN_BAND_HOSTS, SS_1A4_IN_BAND_SITES,
    SS_BASE_CFRAME_CTOR_FN, SS_BASE_CFRAME_CTOR_SITE, SS_BASE_CHAIN_NAMES, SS_BASE_CHAIN_NCBS,
    SS_CHD, SS_CMODEL_CINEMATIC_COL, SS_CMODEL_CINEMATIC_PRIMARY, SS_CMODEL_CINEMATIC_SLOT0,
    SS_COL_PRIMARY, SS_COL_SECONDARY, SS_COL_SECONDARY_DISP, SS_CTOR_CONTAINER_GROWS,
    SS_CTOR_FIELD_INITS, SS_CTOR_HEAD_STASH_SITES, SS_CTOR_INT_TABLE_ZERO_PAIRS,
    SS_CTOR_OUTSIDE_FONT_EV2_BAND_JOIN, SS_CTOR_REGROW_BLOCK, SS_CTOR_RTTI_TAGS,
    SS_CTOR_VTABLE_PRIMARY_WRITE_SITE, SS_CTOR_VTABLE_SECONDARY_WRITE_SITE,
    SS_DISP8_MISS_MECHANISM_JOIN, SS_E0064_SECONDARY_COL_MISREAD, SS_FONT_EV2_SCAN_BAND_START,
    SS_FREE_STORM403_FN, SS_GROW_CBACKDROP_BASE_WRITE_SITE, SS_HOST_CTOR_COOKIE,
    SS_HOST_CTOR_COOKIE_SITE, SS_HOST_CTOR_FN, SS_HOST_CTOR_ONLY_E8_CALLER, SS_HOST_CTOR_RET_SITE,
    SS_HOST_CTOR_SPAN, SS_HOST_CTOR_TAIL_FOCUS_SITE, SS_HOST_TABLE_A_ZERO_COUNT_SITE,
    SS_INNER_GROWS, SS_REALLOC_STORM405_FN, SS_RECORD_ARRAY_ALLOC_FN, SS_RECORD_ARRAY_MEMSET_FN,
    SS_RECORD_ARRAY_TRIPLES, SS_RECORD_CTOR_CC_PAD_END, SS_RECORD_CTOR_FN, SS_RECORD_CTOR_RET_SITE,
    SS_RECORD_CTOR_SPAN, SS_RECORD_STR_ADDR_SITE, SS_RECORD_STR_CTOR_JOIN, SS_RECORD_STR_CTOR_SITE,
    SS_RECORD_STR_EMPTY_HEAD, SS_RECORD_STR_HEAD_WRITE_SITE, SS_RECORD_STR_OFF,
    SS_RECORD_ZERO_U32_COUNT, SS_RING_BACK_EDGE_SITE, SS_RING_BASE_READ_SITE, SS_RING_BOUND_SITE,
    SS_RING_PRENUMBER_OFF, SS_RING_PRENUMBER_SITE, SS_RING_QUAL_INIT_OFF, SS_RING_QUAL_INIT_SITE,
    SS_RING_STRIDE_SITE, SS_SECONDARY_TAIL_ADJACENT_DWORD_SITE, SS_SECONDARY_VTABLE_SLOTS,
    SS_SLOT55_BODY_E8_CALLERS, SS_STATION_BAND_CAP_HEAD_OFF, SS_STATION_BAND_COUNT_OFF,
    SS_STATION_BAND_GROW_ARG_SITE, SS_STATION_BAND_GROW_HEAD_SITE, SS_STATION_BAND_GROW_HELPER_FN,
    SS_STATION_BAND_GROW_HELPER_SPAN, SS_STATION_BAND_GROW_SITE, SS_STATION_BAND_RING_SPAN,
    SS_STATION_BAND_ZERO_BASE_SITE, SS_STATION_BAND_ZERO_COUNT_SITE,
    SS_STATION_GROW_COUNT_GATE_SITE, SS_STATION_GROW_COUNT_WRITE_SITE,
    SS_STATION_GROW_ELEM_CTOR_SITE, SS_STATION_GROW_RESERVE_SITE, SS_STATION_GROW_STRIDE_SITE,
    SS_STATION_HOST_SLOT55_VA, SS_STATION_REALLOC_BASE_WRITE_SITE, SS_STATION_REALLOC_BYTES_SITE,
    SS_STATION_REALLOC_CAP_WRITE_SITE, SS_STATION_REALLOC_FALLBACK_BASE_SITE,
    SS_STATION_REALLOC_FALLBACK_SITE, SS_STATION_REALLOC_FN, SS_STATION_REALLOC_FREE_READ_SITE,
    SS_STATION_REALLOC_FREE_SITES, SS_STATION_REALLOC_MAIN_SITE, SS_STATION_REALLOC_MOVE_SITE,
    SS_STATION_REALLOC_RET_SITE, SS_STATION_REALLOC_STR_DTOR_ADDR_SITE, SS_STATION_REALLOC_TAG,
    SS_STATION_REALLOC_TAG_PUSH_SITE, SS_STATION_REALLOC_TAG_VA,
    SS_THIN_SHELL_ALLOC_FAIL_GATE_SITE, SS_THIN_SHELL_ALLOC_SITE, SS_THIN_SHELL_ARG4_SITE,
    SS_THIN_SHELL_CTOR_CALL_SITE, SS_THIN_SHELL_FN, SS_THIN_SHELL_LINE, SS_THIN_SHELL_LINE_SITE,
    SS_THIN_SHELL_OBJ_SIZE, SS_THIN_SHELL_OBJ_SIZE_SITE, SS_THIN_SHELL_RET_FAIL_SITE,
    SS_THIN_SHELL_RET_OK_SITE, SS_THIN_SHELL_SPAN, SS_THIN_SHELL_SRC_ANCHOR_SITE,
    SS_THIN_SHELL_SRC_ANCHOR_TEXT, SS_THIN_SHELL_SRC_ANCHOR_VA, SS_TYPEDESC, SS_TYPEDESC_NAME,
    SS_VTABLE_PRIMARY, SS_VTABLE_SECONDARY, SS_VT_SLOT1, SS_VT_SLOT21, SS_VT_SLOT3,
};

const SUMMARY: &str = "evidence/summaries/e0294-station-builder.txt";
/// FONT-EV2 双跑同哈希（e0294-station-builder.txt；243 断言）。
const SUMMARY_SHA256: &str = "94c3d26dced7855be62dc533967aae59bfbac1374ef652de7c8740aac9188c4b";
/// 断言计数行（摘要尾「断言 243 / 失败 0」）。
const SUMMARY_ASSERTIONS: usize = 243;
/// FONT-EV3 ctor/分配方摘要（本窗新消费）。
const CTOR_SUMMARY: &str = "evidence/summaries/e0294-ss-ctor-alloc.txt";
/// FONT-EV3 双跑同哈希（e0294-ss-ctor-alloc.txt；167 断言）。
const CTOR_SUMMARY_SHA256: &str =
    "c67b699890e7122f62b8ea4e41d9fe8935359fcfb9d32925655bc3029994d16b";
/// FONT-EV3 断言计数行（摘要尾「断言 167 / 失败 0」）。
const CTOR_SUMMARY_ASSERTIONS: usize = 167;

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

fn read_ctor_summary() -> Vec<u8> {
    let p = repo_root().join(CTOR_SUMMARY);
    std::fs::read(&p).unwrap_or_else(|e| {
        panic!(
            "摘要缺失 {}：{}（语料/证据在库钉值，缺=红不跳）",
            CTOR_SUMMARY, e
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

/// FONT-EV3 ctor/分配方摘要钉值复读（机械摘自 e0294-ss-ctor-alloc.txt）。
#[test]
fn t01_ctor_summary_digest_and_count() {
    let data = read_ctor_summary();
    let got = sha256(&data);
    let got_hex: String = got.iter().map(|b| format!("{:02x}", b)).collect();
    assert_eq!(
        got_hex, CTOR_SUMMARY_SHA256,
        "e0294-ss-ctor-alloc.txt 摘要 sha256 钉值（FONT-EV3 双跑同哈希）"
    );
    let text = String::from_utf8_lossy(&data);
    // 摘要尾行为空行（trailing LF），取「断言」计数行复读。
    let count_line = text
        .lines()
        .find(|l| l.contains("断言") && l.contains("/ 失败"))
        .unwrap_or("");
    assert_eq!(
        count_line.trim(),
        format!("断言 {} / 失败 0", CTOR_SUMMARY_ASSERTIONS),
        "摘要断言计数行（167/167）"
    );
    // 关键体界行复读（机械摘自摘要）。
    assert!(
        text.contains("FUN_6f2a8440 体界 [0x6f2a8440,0x6f2a8a4a) len=1546"),
        "ctor 体界行"
    );
    assert!(
        text.contains("FUN_6f2e54e0 体界 [0x6f2e54e0,0x6f2e558d) len=173"),
        "站带 grow helper 体界行"
    );
    assert!(
        text.contains("FUN_6f2a9390 体界 [0x6f2a9390,0x6f2a9531) len=161"),
        "元素 ctor 体界行"
    );
    assert!(
        text.contains(".?AUPlayerScoreData@@"),
        "重分配类型标签 join 行在档"
    );
    assert!(
        text.contains("四数组 cap 序列 = 4/5/6/6"),
        "元素 ctor cap 序列行在档"
    );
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
// §11 普查口径升级（FONT-EV3 面⑩——FONT-W2 负结论带界就此收口）
//     ＋caller 全谱（面⑥）
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn t110_allocator_located_and_band_census() {
    // 分配方定位态升级：FONT-W2 false → FONT-EV3 true（ctor 定谳）。
    assert!(
        SS_STATION_BAND_ALLOCATOR_LOCATED,
        "站带基/宿主表指针分配方已定位（CScoreScreen ctor FUN_6f2a8440 定谳）"
    );
    assert_eq!(
        SS_1A4_DISP32_TOTAL_SITES, 114,
        "+0x1a4 disp32 全库普查 114 站（本窗口径 mod2 含 SIB；FONT-EV2 记 113=口径差）"
    );
    assert_eq!(
        SS_SS_BAND_1A4_WRITE_SITES, 6,
        "SS 带 +0x1a4 写站 6 站（FONT-EV2「零命中」表述勘误候选；值勘正）"
    );
    assert_eq!(
        SS_1A4_IN_BAND_SITES,
        [
            0x6f2b_bb8a,
            0x6f2b_d55c,
            0x6f2d_b717,
            0x6f2e_656c,
            0x6f2e_973f,
            0x6f2e_e6e9,
        ],
        "带内站逐值（摘要面⑩：0x6f2bbb8a 0x6f2bd55c 0x6f2db717 0x6f2e656c 0x6f2e973f 0x6f2ee6e9）"
    );
    // 带内宿主分类逐行（(站, 宿主) 对——注记文本面不钉）。
    let pairs: Vec<(u32, u32)> = SS_1A4_IN_BAND_HOSTS
        .iter()
        .map(|(s, h, _)| (*s, *h))
        .collect();
    assert_eq!(
        pairs,
        vec![
            (0x6f2b_d55c, 0x6f2b_d430),
            (0x6f2e_656c, 0x6f2e_6520),
            (0x6f2e_973f, 0x6f2e_9660),
            (0x6f2d_b717, 0x6f2d_b540),
            (0x6f2b_bb8a, 0x6f2b_baf0),
            (0x6f2e_e6e9, 0),
        ],
        "带内宿主分类（CLoading 槽55/换屏族/槽30 入场 thunk/他类 float/BN 邀请屏域/未解析）"
    );
    // FONT-EV2 负结论机理钉：ctor 带在扫描带起点之前。
    assert_eq!(
        SS_FONT_EV2_SCAN_BAND_START, 0x6f2b_0000,
        "FONT-EV2 扫描带起点"
    );
    assert!(
        SS_CTOR_OUTSIDE_FONT_EV2_BAND_JOIN,
        "ctor 0x6f2a8440 < 扫描带起点 0x6f2b0000（负结论带域未覆盖＝机理钉）"
    );
    // disp8 漏检机理 join（真基址写站=容器头 disp8 形）。
    assert!(
        SS_DISP8_MISS_MECHANISM_JOIN,
        "真基址写站=FUN_6f2dfd80 [ebx+8] @0x6f2dfe48＋FUN_6f2df630 同形 @0x6f2df657"
    );
    // 列值数组域 disp8 零命中口径沿守（FONT-EV3 未重扫该域）。
    assert_eq!(
        SS_COL_DISP8_SS_BAND_WRITE_SITES, 0,
        "SS 带 +0x44/+0x50/+0x5c/+0x68 disp8 写站零命中（FONT-W2 口径沿守）"
    );
    // 方法域四函数与伪候选清单沿守（FONT-EV3 不推翻）。
    assert_eq!(
        SS_METHOD_HOST_ASSERT_STR_VA, 0x6f98_5d20,
        "CScoreScreen.cpp 断言串 VA"
    );
    assert_eq!(
        SS_METHOD_HOST_FNS,
        [0x6f2e_4de0, 0x6f2e_67f0, 0x6f2e_7ed0, 0x6f2e_8ee0],
        "方法域宿主四函数（ctor 为构造体不在此列）"
    );
    assert_eq!(
        SS_1A4_PSEUDO_CANDIDATES_EXCLUDED,
        [0x6f2a_ebe0, 0x6f2e_6520, 0x6f2a_7660, 0x6f2b_baf0],
        "伪候选排除（0x6f2e6520/0x6f2bbaf0 与带内清单相容，排除结论不翻）"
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

// ─────────────────────────────────────────────────────────────────────────────
// §13 CScoreScreen ctor 定谳面（FONT-EV3 面①②③⑧⑨）
// ─────────────────────────────────────────────────────────────────────────────

/// ctor 体界/cookie/基类直派/唯一 caller/尾组/初值带/双 vtable 写站
/// （机械摘自摘要面①③）。
#[test]
fn t140_ctor_body_identity() {
    assert_eq!(
        SS_HOST_CTOR_FN, 0x6f2a_8440,
        "CScoreScreen ctor FUN_6f2a8440"
    );
    assert_eq!(SS_HOST_CTOR_SPAN, 1546, "ctor 体长 1546B");
    assert_eq!(SS_HOST_CTOR_COOKIE, 0x6fb6_a774, "/GS cookie DAT_6fb6a774");
    assert_eq!(SS_HOST_CTOR_COOKIE_SITE, 0x6f2a_8457, "cookie 读站");
    assert_eq!(SS_BASE_CFRAME_CTOR_FN, 0x6f0a_0b80, "基类 CFrame ctor");
    assert_eq!(
        SS_BASE_CFRAME_CTOR_SITE, 0x6f2a_8474,
        "基类直派站（E-0064① 对合）"
    );
    assert_eq!(SS_HOST_CTOR_RET_SITE, 0x6f2a_8a47, "ctor 尾 ret 4 站");
    assert_eq!(
        SS_HOST_CTOR_ONLY_E8_CALLER, 0x6f2a_3a32,
        "ctor 唯一 E8 caller＝薄壳站（== SS_THIN_SHELL_CTOR_CALL_SITE）"
    );
    assert_eq!(
        SS_HOST_CTOR_ONLY_E8_CALLER, SS_THIN_SHELL_CTOR_CALL_SITE,
        "caller 站两常量等值（薄壳 ctor 调用站同址）"
    );
    assert_eq!(SS_HOST_CTOR_TAIL_FOCUS_SITE, 0x6f2a_8a2f, "ctor 尾组收尾站");
    assert_eq!(
        FN_CTOR_TAIL_KEYBOARD_FOCUS, 0x6f09_98e0,
        "尾组体（E-0020 定名＝标志位+键盘焦点安装）"
    );
    // 字段初值带六枚（+0x184=1 与运行期写站＝双写方沿留①）。
    assert_eq!(
        SS_CTOR_FIELD_INITS,
        [
            (0x184, 1),
            (0x188, 0),
            (0x18c, 1),
            (0x1b4, 4),
            (0x1c8, 5),
            (0x1e0, 4)
        ],
        "ctor 字段初值带"
    );
    // 双 vtable 写站与表地址（E-0064 对合）。
    assert_eq!(
        SS_CTOR_VTABLE_PRIMARY_WRITE_SITE, 0x6f2a_8486,
        "主表写站 mov [esi],0x6f984aac"
    );
    assert_eq!(
        SS_CTOR_VTABLE_SECONDARY_WRITE_SITE, 0x6f2a_848c,
        "次表写站 mov [esi+0xb4],0x6f984b94"
    );
    assert_eq!(SS_VTABLE_PRIMARY, 0x6f98_4aac, "主表 vftable 地址");
    assert_eq!(SS_VTABLE_SECONDARY, 0x6f98_4b94, "次表 vftable 地址");
}

/// 薄壳构造包装（面②）：体界/参数四枚/Storm!401 分配站/失败门/ctor 站/
/// 双路 ret/行为模型（独立手工映射）。
#[test]
fn t141_thin_shell_and_paths() {
    assert_eq!(SS_THIN_SHELL_FN, 0x6f2a_39e0, "薄壳 FUN_6f2a39e0");
    assert_eq!(SS_THIN_SHELL_SPAN, 125, "薄壳体长 125B");
    assert_eq!(
        SS_THIN_SHELL_OBJ_SIZE, 0x290,
        "对象大小 0x290（E-0013 对合）"
    );
    assert_eq!(SS_THIN_SHELL_OBJ_SIZE_SITE, 0x6f2a_3a14, "0x290 压栈站");
    assert_eq!(SS_THIN_SHELL_SRC_ANCHOR_VA, 0x6f98_4a58, "源锚串 VA");
    assert_eq!(SS_THIN_SHELL_SRC_ANCHOR_SITE, 0x6f2a_3a0f, "源锚压栈站");
    assert_eq!(SS_THIN_SHELL_LINE, 0x141, "断言行 0x141=321（E-0011 对合）");
    assert_eq!(SS_THIN_SHELL_LINE_SITE, 0x6f2a_3a0a, "行号压栈站");
    assert_eq!(SS_THIN_SHELL_ARG4_SITE, 0x6f2a_3a08, "第四参 0 压栈站");
    assert_eq!(SS_THIN_SHELL_ALLOC_SITE, 0x6f2a_3a19, "Storm!401 分配站");
    assert_eq!(
        SS_THIN_SHELL_ALLOC_FAIL_GATE_SITE, 0x6f2a_3a2b,
        "分配失败门 test eax,eax"
    );
    assert_eq!(SS_THIN_SHELL_CTOR_CALL_SITE, 0x6f2a_3a32, "构造包装调用站");
    assert_eq!(SS_THIN_SHELL_RET_OK_SITE, 0x6f2a_3a46, "成功路 ret 4 站");
    assert_eq!(SS_THIN_SHELL_RET_FAIL_SITE, 0x6f2a_3a5a, "失败路 ret 4 站");
    assert_eq!(
        SS_THIN_SHELL_SRC_ANCHOR_TEXT,
        "d:\\buildserver\\3\\work-git\\warcraft3-repository\\war3\\source\\glue\\CScoreScreen.h",
        "源锚串字面（E-0002 PDB 对合）"
    );
    // 薄壳双路行为模型（显式输入分配成败→尾站；独立手工映射）。
    assert_eq!(
        ss_thin_shell_ret_site(true),
        0x6f2a_3a46,
        "模型：分配成功→成功路尾站"
    );
    assert_eq!(
        ss_thin_shell_ret_site(false),
        0x6f2a_3a5a,
        "模型：分配失败→失败路尾站"
    );
}

/// RTTI/COL/CHD 类身份辅助面与次表归属（面⑨）：COL/TD/CHD 六基链/次表九
/// 槽逐值/勘误候选机理钉/槽55 族。
#[test]
fn t142_rtti_col_chd_secondary() {
    assert_eq!(SS_COL_PRIMARY, 0x6fa8_1ac8, "主表 COL");
    assert_eq!(SS_COL_SECONDARY, 0x6fa8_1b24, "次表 COL");
    assert_eq!(
        SS_COL_SECONDARY_DISP, 0xb4,
        "次表 dwOffset（ctor 写站位移 join）"
    );
    assert_eq!(SS_TYPEDESC, 0x6fb8_a770, "TypeDescriptor（两 COL 同源）");
    assert_eq!(SS_TYPEDESC_NAME, ".?AVCScoreScreen@@", "TD 名");
    assert_eq!(SS_CHD, 0x6fa8_1adc, "CHD");
    assert_eq!(
        SS_BASE_CHAIN_NAMES,
        [
            "CScoreScreen",
            "CFrame",
            "CLayer",
            "CObserver",
            "TRefCnt",
            "CLayoutFrame"
        ],
        "六基链名序"
    );
    assert_eq!(
        SS_BASE_CHAIN_NCBS,
        [5, 4, 2, 1, 0, 0],
        "六基链 ncb 序（containedBases 对合）"
    );
    assert_eq!(
        SS_SECONDARY_VTABLE_SLOTS,
        [
            0x6f0a_1f00,
            0x6f0b_d240,
            0x6f2a_d032,
            0x6f0a_2730,
            0x6f0b_ce10,
            0x6f0a_26b0,
            0x6f0b_ce40,
            0x6f0b_cdf0,
            0x6f0a_1b70,
        ],
        "次表 9 槽逐值（CLayoutFrame 基类 vftable 真身）"
    );
    // 勘误候选机理钉（E-0064 摘要「次表 RTTI」＝邻接下表 COL 误取）。
    assert!(
        SS_E0064_SECONDARY_COL_MISREAD,
        "勘误候选登记（归归属窗，档内不改）"
    );
    assert_eq!(
        SS_SECONDARY_TAIL_ADJACENT_DWORD_SITE, 0x6f98_4bb8,
        "次表尾邻接 dword 站"
    );
    assert_eq!(
        SS_CMODEL_CINEMATIC_COL, 0x6fa8_00b8,
        "邻接 COL＝CModelCinematic"
    );
    assert_eq!(
        SS_CMODEL_CINEMATIC_PRIMARY, 0x6f98_4bbc,
        "CModelCinematic 主表真身"
    );
    assert_eq!(SS_CMODEL_CINEMATIC_SLOT0, 0x6f03_1fb0, "其 slot0");
    // 槽55 族：直值锚两路等值（fdf::slot55 join）＋槽1/3/21＋E8 caller=0。
    assert_eq!(SS_STATION_HOST_SLOT55_VA, 0x6f2b_ed30, "槽55 体 VA 直值锚");
    assert_eq!(
        SCORE_SCREEN_TABLE.slot55_va, SS_STATION_HOST_SLOT55_VA,
        "SCORE_SCREEN_TABLE.slot55_va==直值锚（两路等值）"
    );
    assert_eq!(SS_VT_SLOT1, 0x6f2a_e4e0, "主表槽1（E-0064 覆写行）");
    assert_eq!(SS_VT_SLOT3, 0x6f2d_2950, "主表槽3");
    assert_eq!(SS_VT_SLOT21, 0x6f2d_7970, "主表槽21");
    assert_eq!(
        SS_SLOT55_BODY_E8_CALLERS, 0,
        "槽55 体 E8 caller=0（纯虚表可达）"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// §14 分配方＝九容器构造期 grow（FONT-EV3 面④⑤⑥⑦）
// ─────────────────────────────────────────────────────────────────────────────

/// 站带容器头/grow 站/grow helper 五站（面④机械摘自摘要）。
#[test]
fn t150_station_band_container() {
    assert_eq!(SS_STATION_BAND_CAP_HEAD_OFF, 0x19c, "容器头（cap 域）偏移");
    assert_eq!(SS_STATION_BAND_COUNT_OFF, 0x1a0, "count 域偏移");
    // base 域=站表偏移 0x1a4（replay_saved_score 单源已由 §3 join 断言）。
    assert_eq!(
        SS_STATION_BAND_ZERO_BASE_SITE, 0x6f2a_84e7,
        "站带基零初始化站 mov [esi+0x1a4],0（disp32 C7 形带外站）"
    );
    assert_eq!(
        SS_STATION_BAND_ZERO_COUNT_SITE, 0x6f2a_84dd,
        "count 域零初始化站 mov [esi+0x1a0],0"
    );
    assert_eq!(
        SS_HOST_TABLE_A_ZERO_COUNT_SITE, 0x6f2a_84fb,
        "宿主表A count 零初始化站 mov [esi+0x1ac],0"
    );
    assert_eq!(
        SS_STATION_BAND_GROW_ARG_SITE, 0x6f2a_867e,
        "grow 实参 push 0xc 站"
    );
    assert_eq!(
        SS_STATION_BAND_GROW_HEAD_SITE, 0x6f2a_8680,
        "容器头取址 lea ecx,[esi+0x19c]"
    );
    assert_eq!(
        SS_STATION_BAND_GROW_SITE, 0x6f2a_8686,
        "grow 调用站（构造期）"
    );
    assert_eq!(
        SS_STATION_BAND_GROW_HELPER_FN, 0x6f2e_54e0,
        "站带 grow helper FUN_6f2e54e0"
    );
    assert_eq!(
        SS_STATION_BAND_GROW_HELPER_SPAN, 173,
        "grow helper 体长 173B"
    );
    assert_eq!(
        SS_STATION_GROW_COUNT_GATE_SITE, 0x6f2e_5510,
        "count 门 cmp n,[ebx+4]"
    );
    assert_eq!(
        SS_STATION_GROW_RESERVE_SITE, 0x6f2e_553b,
        "容量预留站 call FUN_6f2dfd80"
    );
    assert_eq!(
        SS_STATION_GROW_STRIDE_SITE, 0x6f2e_5550,
        "元素步长站 imul ecx,edi,0x6c"
    );
    assert_eq!(
        SS_STATION_GROW_ELEM_CTOR_SITE, 0x6f2e_5562,
        "逐槽构造站 call FUN_6f2a9390"
    );
    assert_eq!(
        SS_STATION_GROW_COUNT_WRITE_SITE, 0x6f2e_5576,
        "count 写站 mov [ebx+4],esi（disp8 形）"
    );
}

/// 重分配体 FUN_6f2dfd80（面⑤）：tag/字节数/容量写/Storm!405 主路/基址写
/// disp8/Storm!401 回落/旧站搬运/释放序五站。
#[test]
fn t151_realloc_body() {
    assert_eq!(SS_STATION_REALLOC_FN, 0x6f2d_fd80, "重分配体 FUN_6f2dfd80");
    assert_eq!(SS_STATION_REALLOC_TAG_VA, 0x6fb8_9d94, "类型标签 VA");
    assert_eq!(
        SS_STATION_REALLOC_TAG, ".?AUPlayerScoreData@@",
        "tag 字面（E-0060 108B 槽类型名 join）"
    );
    assert_eq!(SS_STATION_REALLOC_TAG_PUSH_SITE, 0x6f2d_fe3a, "tag push 站");
    assert_eq!(
        SS_STATION_REALLOC_BYTES_SITE, 0x6f2d_fe35,
        "字节数站 imul esi,eax,0x6c"
    );
    assert_eq!(
        SS_STATION_REALLOC_CAP_WRITE_SITE, 0x6f2d_fe3f,
        "容量写站 mov [ebx],eax（头第一域=capacity 定谳）"
    );
    assert_eq!(
        SS_REALLOC_STORM405_FN, 0x6f12_062e,
        "Storm!405 realloc（AUDIO-EV5 同族）"
    );
    assert_eq!(SS_STATION_REALLOC_MAIN_SITE, 0x6f2d_fe43, "扩容主路站");
    assert_eq!(
        SS_STATION_REALLOC_BASE_WRITE_SITE, 0x6f2d_fe48,
        "基址写站 mov [ebx+8],eax（disp8 漏检机理铁证）"
    );
    assert_eq!(
        SS_STATION_REALLOC_FALLBACK_SITE, 0x6f2d_fe5c,
        "失败回落 Storm!401 站"
    );
    assert_eq!(
        SS_STATION_REALLOC_FALLBACK_BASE_SITE, 0x6f2d_fe64,
        "回落基址写站"
    );
    assert_eq!(SS_STATION_REALLOC_MOVE_SITE, 0x6f2d_fea8, "旧站搬运站");
    assert_eq!(FN_SS_STATION_MOVE_FN, 0x6f2a_9250, "PlayerScoreData 复制体");
    assert_eq!(SS_STATION_REALLOC_RET_SITE, 0x6f2d_ff59, "尾 ret 4 站");
    assert_eq!(
        SS_FREE_STORM403_FN, 0x6f12_05ce,
        "Storm!403 释放（AUDIO-EV5 同族）"
    );
    assert_eq!(
        SS_STATION_REALLOC_FREE_SITES,
        [
            (0x6f2d_feb0, 0x68),
            (0x6f2d_fed1, 0x5c),
            (0x6f2d_feeb, 0x50),
            (0x6f2d_ff05, 0x44),
            (0x6f2d_ff24, 0x30),
        ],
        "释放序五站（+0x68/+0x5c/+0x50/+0x44 四指针＋+0x30 串）"
    );
    assert_eq!(
        SS_STATION_REALLOC_FREE_READ_SITE, 0x6f2d_feb0,
        "释放读站 mov eax,[edi+edx+0x68]"
    );
    assert_eq!(
        SS_STATION_REALLOC_STR_DTOR_ADDR_SITE, 0x6f2d_ff1f,
        "串析构取址 lea ecx,[edx+0x30]（RCString 成员）"
    );
}

/// 预编号环站表＋机械核算 12×0x6c==0x510（面⑥；独立算术预推）。
#[test]
fn t152_station_band_ring() {
    assert_eq!(
        SS_RING_BASE_READ_SITE, 0x6f2a_8870,
        "环基读站 mov eax,[esi+0x1a4]"
    );
    assert_eq!(
        SS_RING_QUAL_INIT_SITE, 0x6f2a_887e,
        "站+4=1 站（资格门初值域）"
    );
    assert_eq!(
        SS_RING_PRENUMBER_SITE, 0x6f2a_8885,
        "站+0x10=i+1 站（预编号）"
    );
    assert_eq!(SS_RING_QUAL_INIT_OFF, 0x4, "资格门初值域偏移");
    assert_eq!(SS_RING_PRENUMBER_OFF, 0x10, "预编号域偏移");
    assert_eq!(SS_RING_STRIDE_SITE, 0x6f2a_89c7, "步长站 add ecx,0x6c");
    assert_eq!(SS_RING_BOUND_SITE, 0x6f2a_8a21, "环界站 cmp ecx,0x510");
    assert_eq!(SS_RING_BACK_EDGE_SITE, 0x6f2a_8a27, "回边站 jl 0x6f2a8870");
    // 机械核算（独立算术）：12 站×0x6c=0x510。
    assert_eq!(
        SS_STATION_BAND_RING_SPAN, 0x510,
        "环域跨度 12×0x6c=0x510（环界 cmp 实参对合）"
    );
    assert_eq!(
        12u32.checked_mul(0x6c),
        Some(0x510),
        "12×0x6c 独立核算==0x510"
    );
    // 站内嵌套 grow 三站（3/3/5——业务语义沿留④）。
    assert_eq!(
        SS_INNER_GROWS,
        [
            (0x23c, 3, 0x6f2d_f630, 0x6f2a_88cb),
            (0x248, 3, 0x6f0b_50e0, 0x6f2a_88e9),
            (0x1b0, 5, 0x6f0b_50e0, 0x6f2a_89af),
        ],
        "站内嵌套 grow 三站（entry count 目标 3/3/5）"
    );
}

/// 九容器 grow 全表逐行对拍（面⑦体序如实——+0x204 先于 +0x1f8）＋RTTI
/// tag 六枚＋int 清零五对＋头暂存两站＋重锻块。
#[test]
fn t153_ctor_container_grows_full_table() {
    assert_eq!(SS_CTOR_CONTAINER_GROWS.len(), 9, "九容器全表 9 行");
    // (cap_head, count_off, base_off, tag_va, grow_fn, grow_site, arg_site, count_arg) 逐行。
    let want: [(u32, u32, u32, u32, u32, u32, u32, Option<u32>); 9] = [
        (
            0x190,
            0x194,
            0x198,
            0x6fb7_b868,
            0x6f06_0920,
            0x6f2a_8672,
            0x6f2a_866e,
            Some(5),
        ),
        (
            0x1a8,
            0x1ac,
            0x1b0,
            0x6fb8_9db4,
            0x6f2e_0440,
            0x6f2a_869f,
            0x6f2a_8698,
            None,
        ),
        (
            0x204,
            0x208,
            0x20c,
            0x6fb8_9de4,
            0x6f2d_f7e0,
            0x6f2a_86ff,
            0x6f2a_86f7,
            Some(0xc),
        ),
        (
            0x1f8,
            0x1fc,
            0x200,
            0x6fb7_d4e0,
            0x6f0b_50e0,
            0x6f2a_871a,
            0x6f2a_8712,
            Some(0xc),
        ),
        (
            0x210,
            0x214,
            0x218,
            0x6fb8_9e00,
            0x6f2d_f630,
            0x6f2a_8750,
            0x6f2a_8748,
            Some(0xc),
        ),
        (
            0x21c,
            0x220,
            0x224,
            0x6fb8_9e00,
            0x6f2d_f630,
            0x6f2a_876b,
            0x6f2a_8763,
            Some(0xc),
        ),
        (
            0x228,
            0x22c,
            0x230,
            0x6fb7_d4e0,
            0x6f0b_50e0,
            0x6f2a_8786,
            0x6f2a_877e,
            Some(0xc),
        ),
        (
            0x234,
            0x238,
            0x23c,
            0x6fb8_9e20,
            0x6f2e_02c0,
            0x6f2a_879a,
            0x6f2a_8796,
            Some(0xc),
        ),
        (
            0x240,
            0x244,
            0x248,
            0x6fb8_9db4,
            0x6f2e_0440,
            0x6f2a_87e4,
            0x6f2a_87dc,
            Some(0xc),
        ),
    ];
    for (i, (row, w)) in SS_CTOR_CONTAINER_GROWS.iter().zip(want.iter()).enumerate() {
        let got = (
            row.cap_head,
            row.count_off,
            row.base_off,
            row.tag_va,
            row.grow_fn,
            row.grow_site,
            row.arg_site,
            row.count_arg,
        );
        assert_eq!(got, *w, "九容器行 {}（头 {:#x}）", i, w.0);
        // 容器头 12B 布局自洽：count=cap_head+4、base=cap_head+8。
        assert_eq!(row.count_off, row.cap_head + 4, "行 {} count=头+4", i);
        assert_eq!(row.base_off, row.cap_head + 8, "行 {} base=头+8", i);
    }
    // 体序如实：行 2（+0x204）grow 站先于行 3（+0x1f8）（机械保序非偏移升序）。
    assert!(
        SS_CTOR_CONTAINER_GROWS[2].grow_site < SS_CTOR_CONTAINER_GROWS[3].grow_site,
        "体序：+0x204 行先于 +0x1f8 行落 grow"
    );
    // 六宿主表基址域（SS_HOST_TABLE_OFFS_EV2）与 +0x198/+0x218/+0x224 全在九表 base_off 集合。
    let base_offs: Vec<u32> = SS_CTOR_CONTAINER_GROWS.iter().map(|r| r.base_off).collect();
    for off in SS_HOST_TABLE_OFFS_EV2.iter() {
        assert!(
            base_offs.contains(off),
            "宿主表基址 {:#x} 在九容器 base_off 全谱",
            off
        );
    }
    for off in [0x198u32, 0x218, 0x224] {
        assert!(base_offs.contains(&off), "非宿主表基址 {:#x} 亦在全谱", off);
    }
    // RTTI tag 六枚逐值（E-0060 扩容族 join）。
    assert_eq!(
        SS_CTOR_RTTI_TAGS,
        [
            (0x6fb7_b868, ".I"),
            (0x6fb8_9db4, ".?AV?$TSFixedArray@PAVCTextFrame@@@@"),
            (0x6fb7_d4e0, ".PAVCTextFrame@@"),
            (0x6fb8_9de4, ".PAVCModelFrame@@"),
            (0x6fb8_9e00, ".PAVCBackdropFrame@@"),
            (0x6fb8_9e20, ".?AV?$TSFixedArray@PAVCBackdropFrame@@@@"),
        ],
        "RTTI tag 六枚"
    );
    // 表行 tag_va 与 tag 表逐行对应（VA∈tag 表集合）。
    let tag_vas: Vec<u32> = SS_CTOR_RTTI_TAGS.iter().map(|(v, _)| *v).collect();
    for row in SS_CTOR_CONTAINER_GROWS.iter() {
        assert!(
            tag_vas.contains(&row.tag_va),
            "行头 {:#x} tag_va {:#x} 在 tag 表",
            row.cap_head,
            row.tag_va
        );
    }
    // 头暂存两站＋重锻块＋int 清零五对。
    assert_eq!(
        SS_CTOR_HEAD_STASH_SITES,
        [(0x190, 0x6f2a_849b), (0x234, 0x6f2a_85cd)],
        "容器头暂存站（edi/ebx）"
    );
    assert_eq!(
        SS_CTOR_REGROW_BLOCK,
        (0x6f2a_872d, 0x6f2a_872f, 0x6f2a_8735),
        "+0x204 重复 grow 块（编译器输出形态）"
    );
    assert_eq!(
        SS_CTOR_INT_TABLE_ZERO_PAIRS,
        [
            (0x200, 0x6f2a_88f5, 0x6f2a_88fe),
            (0x20c, 0x6f2a_8905, 0x6f2a_890b),
            (0x218, 0x6f2a_8912, 0x6f2a_8918),
            (0x224, 0x6f2a_891f, 0x6f2a_8925),
            (0x230, 0x6f2a_892c, 0x6f2a_8932),
        ],
        "int 表清零对五站（组基 load+store）"
    );
    assert_eq!(
        SS_GROW_CBACKDROP_BASE_WRITE_SITE, 0x6f2d_f657,
        "FUN_6f2df630 基址写站（disp8 通用机理第二证）"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// §15 PlayerScoreData 站记录元素 ctor（FONT-EV3 面⑪）
// ─────────────────────────────────────────────────────────────────────────────

/// 元素 ctor 体界/零域/RCString 三站/四三元组全表逐行＋布局表对合＋初始化
/// 模型（独立手工预推 memset 字节）。
#[test]
fn t160_record_element_ctor() {
    assert_eq!(SS_RECORD_CTOR_FN, 0x6f2a_9390, "元素 ctor FUN_6f2a9390");
    assert_eq!(SS_RECORD_CTOR_SPAN, 161, "体长 161B");
    assert_eq!(
        SS_RECORD_CTOR_CC_PAD_END, 0x6f2a_9540,
        "尾 CC 填充带端（次函数起）"
    );
    assert_eq!(SS_RECORD_CTOR_RET_SITE, 0x6f2a_9530, "尾 ret 站");
    // 零初始化域带机械核算：+0x00..+0x2c 十二 u32（0x30=12×4）。
    assert_eq!(SS_RECORD_ZERO_U32_COUNT, 12, "零域 12 槽");
    assert_eq!(
        (SS_RECORD_ZERO_U32_COUNT as u32) * 4,
        SS_RECORD_STR_OFF,
        "12×4==0x30（零域带端==RCString 偏移，逐字节无隙）"
    );
    // RCString 空串三站（+0x30 名串由本 ctor 初始化、建站方后填——两窗闭合）。
    assert_eq!(SS_RECORD_STR_OFF, 0x30, "RCString 成员偏移");
    assert_eq!(
        SS_RECORD_STR_ADDR_SITE, 0x6f2a_93b7,
        "取址 lea ecx,[edi+0x30]"
    );
    assert_eq!(
        SS_RECORD_STR_HEAD_WRITE_SITE, 0x6f2a_9417,
        "空头写站 mov [ecx],0x6f952f7c"
    );
    assert_eq!(SS_RECORD_STR_EMPTY_HEAD, 0x6f95_2f7c, "RCString 空头");
    assert_eq!(SS_RECORD_STR_CTOR_SITE, 0x6f2a_9431, "空串构造站");
    assert!(
        SS_RECORD_STR_CTOR_JOIN,
        "空串构造体=worldstart::callee::F_6F051310 join（0x6f051310）"
    );
    // 四数组三元组全表逐行（cap 序列 4/5/6/6；三站址对）。
    assert_eq!(SS_RECORD_ARRAY_TRIPLES.len(), 4, "三元组表 4 行");
    let want: [(u32, u32, u32, u32, u32, u32); 4] = [
        (0x3c, 4, 0x44, 0x6f2a_9455, 0x6f2a_9450, 0x6f2a_9468),
        (0x48, 5, 0x50, 0x6f2a_948f, 0x6f2a_948a, 0x6f2a_94a2),
        (0x54, 6, 0x5c, 0x6f2a_94c9, 0x6f2a_94c4, 0x6f2a_94dc),
        (0x60, 6, 0x68, 0x6f2a_9503, 0x6f2a_94fe, 0x6f2a_9516),
    ];
    for (i, (row, w)) in SS_RECORD_ARRAY_TRIPLES.iter().zip(want.iter()).enumerate() {
        let got = (
            row.used_off,
            row.cap,
            row.ptr_off,
            row.cap_write_site,
            row.alloc_site,
            row.memset_site,
        );
        assert_eq!(got, *w, "三元组行 {}（ptr 域 {:#x}）", i, w.2);
        // 三元组布局自洽：used=ptr_off-8、cap=ptr_off-4（{used,cap,ptr} 密排）。
        assert_eq!(row.used_off, row.ptr_off - 8, "行 {} used=ptr-8", i);
        assert_eq!(
            row.cap_write_site - row.alloc_site,
            5,
            "行 {} alloc 站先于 cap 写站",
            i
        );
    }
    assert_eq!(
        SS_RECORD_ARRAY_ALLOC_FN, 0x6f0e_5c60,
        "容量分配体 FUN_6f0e5c60"
    );
    assert_eq!(
        SS_RECORD_ARRAY_MEMSET_FN, 0x6f77_16ba,
        "数组清零体 FUN_6f7716ba（memset）"
    );
    // ptr 四域与布局表 +0x44/+0x50/+0x5c/+0x68 逐位对合（FONT-EV2 勘正闭合）。
    let ptr_offs: Vec<u32> = SS_RECORD_ARRAY_TRIPLES.iter().map(|t| t.ptr_off).collect();
    let layout_offs: Vec<u32> = SS_STATION_RECORD_LAYOUT[13..17]
        .iter()
        .map(|f| f.off)
        .collect();
    assert_eq!(
        ptr_offs, layout_offs,
        "ptr 四域==布局表 [13..17] 偏移（int[4]/int[5]/值指针 int[5]/int[6]）"
    );
    let caps: Vec<u32> = SS_RECORD_ARRAY_TRIPLES.iter().map(|t| t.cap).collect();
    assert_eq!(caps, vec![4, 5, 6, 6], "cap 序列 4/5/6/6（E-0060 对合）");
    // 初始化行为模型（独立手工预推）：alloc(cap)→memset 字节=cap×4。
    let fake_base: u32 = 0x0077_0000;
    let alloc = |cap: u32| fake_base + cap * 4;
    let expect: [(u32, u32); 4] = [
        (fake_base + 16, 16),
        (fake_base + 20, 20),
        (fake_base + 24, 24),
        (fake_base + 24, 24),
    ];
    for (i, t) in SS_RECORD_ARRAY_TRIPLES.iter().enumerate() {
        let (ptr, bytes) = ss_station_record_array_init(t.cap, alloc);
        assert_eq!(
            (ptr, bytes),
            expect[i],
            "三元组行 {} 初始化模型（memset 字节独立预推）",
            i
        );
    }
}
