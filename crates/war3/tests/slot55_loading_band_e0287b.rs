//! E-0287 增补二（MENU-E0287-EV2）屏 22 玩家槽带沿留清账产品锚＝落码合同
//! C-E0287B-1..7 验收套件（写码窗 MENU-E0287B-W，2026-12-09）。
//!
//! 证据权威面＝`docs/evidence/e0287.md` 增补二事实⑫–⑲＋落码合同 C-E0287B-1..7；
//! 本测试消费的摘要 `evidence/summaries/e0287ev2-band-residues.txt`
//! （探针 `evidence/parsers/probe_e0287ev2_band_residues.py` 186/186 PASS、双跑
//! 同哈希 `6fd8fb06…68e341`）；验收向量族＝摘要 §0（语料基座）／§1（静态锚）／
//! §2（QB2 槽号向量）／§3（race 键分派）／§4（队色下标）／§5（标题发射体）／
//! §6（逐槽填装直调形）／§7（带构造全链 S1–S8）。
//!
//! 钉值机械引用／模型逐句转录：事件键、带门位、+0x1e4 三写站、CEventTimer 族
//! VA、CKeyEvent 载荷偏移、种族字节表+跳表、队色下标式、可用宽/重锚 dx 位钉、
//! 旗式与三趟序、fmt/键流、f32 逐步累加高——全部按摘要字面与事实节；期望值取
//! 自探针字面与语料（桩参数化高度为算术输入，非期望值来源）。消费窗零 REA
//! job、零 War3.exe、零运行期探针、零视觉判读。
//!
//! 钩面口径注记：§7 keys 捕获＝探针 6f2e8a40 捕获钩旁路种族查串站后的
//! FUN_6f090b00 站序——产品 [`keys_flow`] 同口径（种族键单列
//! `FilledRow::race_key`/`race_code_masked`）。

mod common;

use common::sha256;
use std::path::Path;
use war3::fdf::cframe::{targets as cftargets, FrameArena, FrameId};
use war3::fdf::slot55::loading_band::{BandEvent, BandPass, HighlightSource, LoadingBand};
use war3::fdf::slot55::loading_band_fill::{
    fill_band, fill_row, BandFillParams, BandLobby, NameSource, SlotRecord, SlotTable, TeamTable,
    TitleSource, CONTAINER_HEIGHT_SETTER, FONT_HEIGHTS_BASE_KEY, LOADING_PLAYER_SLOT_HEIGHT,
    LOADING_TEAM_HEADER_HEIGHT, LOADING_TEAM_HEADER_KEY_VA, ROW_GAP, TITLE_COLOR_BASE_KEY,
    TITLE_FLAG_BITS, TITLE_INSET_NEGATIVE, TITLE_INSET_POSITIVE, TITLE_TEXT_ARGB,
};
use war3::fdf::slot55::loading_row_content::{
    ai_display_name, apply_level_state, lazy_player_name, level_from_row, level_query,
    name_available_width, race_code_to_key, team_color_index, LevelArm, MemberTable,
    LEVEL_REANCHOR_DX_WITH, LEVEL_REANCHOR_DX_WITHOUT, NAME_WIDTH_LEVEL_HIDDEN,
    NAME_WIDTH_LEVEL_SHOWN, RACE_BYTE_TABLE, RACE_JUMP_KEYS,
};
use war3::fdf::slot55::ready_route::{convert_ready_identifier, PumpRecordHashRow};
use war3::glue::loadingpump::{
    arm_wait, Case1FlapWalk, LoadingEvent, LoadingScreenRt, ARM_STATION_WINDOW, ARM_WAIT_SCREEN,
    BAND_CTOR_CALL, BAND_GATE_READ, CASE1_ARM_SITE_POSITIVE_DELAY, CASE1_ARM_SITE_ZERO_DELAY,
    CASE1_BUDGET_ARM, CASE1_REMAINING_GATE_ADDR, CASE2_COMPLETION, CKEV_DELAY_OFF, CKEV_EVENT_BASE,
    CKEV_TAG_OFF, CLOADING_MAIN_VT, CLOADING_SLOT3_VT_CELL, DISPATCH_JT_ARM23,
    EVENT_KEY_GAME_START, EVENT_KEY_PLAYER_READY, GAME_START_EVENT_CTOR,
    GAME_TYPE_FLAGS_SAVED_GAME, GATE_WRITER_CTOR, GATE_WRITER_SLOT55_CLEAR,
    GATE_WRITER_SLOT55_COND, MEDIA_PREHOOK, OBSERVER_REG_CALL, PLAYER_READY_EVENT_CTOR,
    PLAYER_READY_EVENT_VT, READY_OBSERVER_REG, READY_OBSERVER_UNREG, SLOT11_GATE, SLOT3_DISPATCH,
    TIMER_ARM, TIMER_CTOR, TIMER_DISARM, TIMER_DTOR, TIMER_EXPIRY_THUNK, TIMER_REARM,
};

const SUMMARY_SHA256: &str = "6fd8fb0643557ccb0d64b54d3588e7eb580e6cc0d8a49ae7e39f8f639168e341";

/// 生效档语料（摘要 §0.l10n_vals；War3Patch GlobalStrings.fdf）。
fn corpus() -> std::collections::BTreeMap<&'static str, &'static str> {
    [
        ("TEAM_FORMAT", "队伍%d"),
        ("COLON_REFEREES", "裁判："),
        ("COLON_OBSERVERS", "观看者："),
        ("REFEREE", "裁判"),
        ("OBSERVER", "观看者"),
        ("PLAYER", "玩家"),
        ("HUMAN", "人族"),
        ("ORC", "兽族"),
        ("UNDEAD", "不死族"),
        ("RANDOM", "随机"),
        ("UNKNOWN", "未知的"),
        ("NIGHT_ELF", "暗夜精灵"),
    ]
    .into_iter()
    .collect()
}

fn l10n_of<'a>(
    map: &'a std::collections::BTreeMap<&'static str, &'static str>,
) -> impl Fn(&str) -> Option<String> + 'a {
    move |k: &str| map.get(k).map(|v| (*v).to_string())
}

/// 单码点渲染宽替身（§5–§7 桩参数化口径：名串短于可用宽，不触发截断）。
const fn advance_stub(_: char) -> f32 {
    0.01
}

/// §7 桩高度形：行高 0.02（探针 row_h 桩）、标题 0.013（语料）。
fn params_stub() -> BandFillParams {
    BandFillParams {
        row_scale: 1.0,
        row_height_factor: 0.02,
        title_scale: 1.0,
        title_font_height: LOADING_TEAM_HEADER_HEIGHT,
    }
}

fn container() -> (FrameArena, FrameId) {
    let mut arena = FrameArena::new();
    let c = arena.frame_new(
        None,
        0,
        0,
        cftargets::CFRAME_VT_MAIN,
        cftargets::CFRAME_VT_SUB,
        None,
    );
    (arena, c)
}

/// §7 场景装配（`run_band` 同构：队伍表/槽表/成员表/AI 门）。
struct Scene {
    teams: TeamTable,
    slots: SlotTable,
    member: MemberTable,
    ai: bool,
}

impl Scene {
    fn new(team_capacity: u32, team_present: usize) -> Self {
        Self {
            teams: TeamTable::first_n(team_capacity, team_present),
            slots: SlotTable::empty(),
            member: MemberTable::default(),
            ai: false,
        }
    }

    fn player(mut self, slot: usize, rec: SlotRecord) -> Self {
        self.slots.set(slot, rec);
        self
    }

    fn member_levels(mut self, map: &[(u8, u8)]) -> Self {
        self.member = MemberTable::from_low(map);
        self
    }

    fn ai_on(mut self) -> Self {
        self.ai = true;
        self
    }

    fn lobby(&self) -> BandLobby {
        BandLobby {
            teams: self.teams.clone(),
            slots: self.slots.clone(),
            member_row0: self.member.clone(),
            hash_row0: PumpRecordHashRow::uninitialized(true),
            ai_manager_present: self.ai,
        }
    }

    fn run(
        &self,
    ) -> (
        FrameArena,
        LoadingBand,
        war3::fdf::slot55::loading_band_fill::FillReport,
    ) {
        let l10n = corpus();
        let (mut arena, c) = container();
        let mut band = LoadingBand::new(Some(c));
        let report = fill_band(
            &mut arena,
            &mut band,
            &self.lobby(),
            &params_stub(),
            &l10n_of(&l10n),
            &advance_stub,
        );
        (arena, band, report)
    }
}

// ─────────────────────────
// 摘要活档对合（§0＋断言合计）
// ─────────────────────────

/// 摘要 sha256（LF 归一）＋186/186 合计行＋§0 语料基座行。
#[test]
fn summary_identity_and_corpus() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../evidence/summaries/e0287ev2-band-residues.txt");
    let text = std::fs::read_to_string(&path).expect("读 EV2 摘要活档（git 管理档，应在仓库内）");
    let text = text.replace("\r\n", "\n");
    assert_eq!(
        hex(&sha256(text.as_bytes())),
        SUMMARY_SHA256,
        "摘要双跑同哈希（e0287.md 增补二登记值）"
    );
    assert!(text.contains("PASS=186 FAIL=0"), "探针断言合计行");
    assert!(
        text.contains("TEAM_FORMAT='队伍%d'"),
        "§0.l10n_vals TEAM_FORMAT"
    );
    for needle in [
        "COLON_REFEREES='裁判：'",
        "COLON_OBSERVERS='观看者：'",
        "REFEREE='裁判'",
        "OBSERVER='观看者'",
        "PLAYER='玩家'",
        "HUMAN='人族'",
        "NIGHT_ELF='暗夜精灵'",
    ] {
        assert!(text.contains(needle), "§0.l10n_vals 缺 {needle}");
    }
    assert!(
        text.contains("[FontHeights] LoadingTeamHeader='0.013'"),
        "§0.font_header 标题字高源"
    );
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

// ─────────────────────────
// §1 静态锚（对象/门/事件链/计时器族）
// ─────────────────────────

/// 事件键/带门位/三写站/观察者注册站/事件构造站（§1 常量族；值源=摘要 §1 行）。
#[test]
fn s1_static_anchor_constants() {
    assert_eq!(EVENT_KEY_PLAYER_READY, 0x4009_007b, "evt_key 0x4009007b");
    assert_eq!(
        EVENT_KEY_GAME_START, 0x4009_007e,
        "start_evt_key 0x4009007e"
    );
    assert_eq!(
        GAME_TYPE_FLAGS_SAVED_GAME, 0x200,
        "game_type_flags bit9＝存档局位（E-0331 Q10b）"
    );
    assert_eq!(GATE_WRITER_CTOR, 0x6f2a_7b7d, "gate_w1 ctor 清零");
    assert_eq!(GATE_WRITER_SLOT55_CLEAR, 0x6f2b_d63b, "gate_w2 槽55 清零");
    assert_eq!(
        GATE_WRITER_SLOT55_COND, 0x6f2b_d664,
        "gate_w3 槽55 条件赋值"
    );
    assert_eq!(BAND_GATE_READ, 0x6f2b_d879, "band_game 门读站");
    assert_eq!(BAND_CTOR_CALL, 0x6f2b_d92b, "band_call FUN_6f2eb0a0");
    assert_eq!(OBSERVER_REG_CALL, 0x6f2b_d940, "obsreg_call FUN_6f2e1bb0");
    assert_eq!(READY_OBSERVER_REG, 0x6f2e_1bb0, "reg_ready");
    assert_eq!(READY_OBSERVER_UNREG, 0x6f2e_fab0, "unreg_ready");
    assert_eq!(
        PLAYER_READY_EVENT_CTOR, 0x6f2f_7ed0,
        "CNetEventPlayerReady 构造站"
    );
    assert_eq!(
        PLAYER_READY_EVENT_VT, 0x6f98_698c,
        "事件 vtable（RTTI 直证）"
    );
    assert_eq!(DISPATCH_JT_ARM23, 0x6f30_a30a, "跳表 0x6f30acd0[23] 臂");
    assert_eq!(GAME_START_EVENT_CTOR, 0x6f2f_7a40, "GameStart 构造站");
    assert_eq!(SLOT3_DISPATCH, 0x6f2d_1f00, "slot3 三分支");
    assert_eq!(SLOT11_GATE, 0x6f2d_82e0, "slot11 轮询门");
    assert_eq!(CASE1_BUDGET_ARM, 0x6f2d_58b0, "case1 预算臂");
    assert_eq!(CASE2_COMPLETION, 0x6f2c_dba0, "case2 完成体");
    assert_eq!(MEDIA_PREHOOK, 0x6f0a_3300, "case1 媒体预滚站");
}

/// CEventTimer 族六体 VA＋CKeyEvent 载荷偏移（§1.tmr_* 族锚）。
#[test]
fn s1_timer_family_constants() {
    assert_eq!(TIMER_CTOR, 0x6f7c_0290, "tmr_ctor");
    assert_eq!(TIMER_DTOR, 0x6f7c_02e0, "tmr_dtor（内嵌成员析构）");
    assert_eq!(TIMER_DISARM, 0x6f7c_0420, "tmr_unarm 拆布防");
    assert_eq!(TIMER_ARM, 0x6f7c_0480, "tmr_arm 起定时");
    assert_eq!(TIMER_REARM, 0x6f7c_0500, "tmr_rearm 重布防");
    assert_eq!(TIMER_EXPIRY_THUNK, 0x6f7c_0560, "tmr_thunk 到期 thunk");
    assert_eq!(CKEV_EVENT_BASE, 0x6fb6_a964, "CKeyEvent 事件对象基");
    assert_eq!(CKEV_TAG_OFF, 0x8, "CKeyEvent+8=tag");
    assert_eq!(CKEV_DELAY_OFF, 0x10, "CKeyEvent+0x10=delay");
    // case1 双 arm 站＋arm 站窗＋屏绑定钉值（R520 增补·SEQ-EV）。
    assert_eq!(
        CASE1_ARM_SITE_POSITIVE_DELAY, 0x6f2d_5954,
        "正延迟支（remaining>0.0f 门后·延迟=remaining）"
    );
    assert_eq!(
        CASE1_ARM_SITE_ZERO_DELAY, 0x6f2d_5996,
        "零延迟支（FUN_6f30e910()==0·三步链执行不建柄）"
    );
    assert_eq!(CASE1_REMAINING_GATE_ADDR, 0x6f95_0d84, "门常量址=0.0f");
    assert_eq!(
        ARM_STATION_WINDOW,
        (0x6f2e_da0c, 0x6f2e_da1d),
        "arm 站窗（实参 delay/tag=2/obj/param=0 栈构）"
    );
    assert_eq!(CLOADING_MAIN_VT, 0x6f98_36d0, "CLoading 主 vt");
    assert_eq!(CLOADING_SLOT3_VT_CELL, 0x6f98_36dc, "vt+0xc 槽3 存放位");
    assert_eq!(
        war3::glue::events::SCREEN_EVENTS[1].slot3_va,
        0x6f2d_1f00,
        "槽3 值＝SCREEN_EVENTS[1].slot3_va（obj 槽即屏跨源对合）"
    );
    assert_eq!(ARM_WAIT_SCREEN, 1, "屏绑定＝屏 1");
    // case1 起 tag2 定时（arm_wait 纯核 tag 钉）。
    let out = arm_wait(true, 0, 6.0, 4.0).expect("双门过");
    let t = out.timer.expect("remaining>0 起表");
    assert_eq!(t.screen, ARM_WAIT_SCREEN, "屏绑定随表（R520·SEQ-EV）");
    assert_eq!(t.tag, 2, "case1 起 tag2 定时（EV2 事实⑮）");
    assert_eq!(t.armed_duration, 6.0);
    assert_eq!(t.deadline, 10.0, "deadline=now+remaining（f64 合成）");
}

/// 标题发射体钉值族＋行高常量（§5.insets/§5.flags/§1.fill_gap/事实⑭）。
#[test]
fn s5_style_and_height_pins() {
    assert_eq!(TITLE_TEXT_ARGB, 0xff00_0000, "ARGB=ff000000");
    assert_eq!(TITLE_INSET_POSITIVE, 0x3a83_126f, "内缩 +0.001");
    assert_eq!(TITLE_INSET_NEGATIVE, 0xba83_126f, "内缩 −0.001");
    assert_eq!(TITLE_FLAG_BITS, 0xC, "文本旗位 0xC");
    assert_eq!(FONT_HEIGHTS_BASE_KEY, "FontHeights", "hdr_fhbase 基键");
    assert_eq!(TITLE_COLOR_BASE_KEY, "MasterFont", "hdr_color 基键");
    assert_eq!(LOADING_TEAM_HEADER_KEY_VA, 0x6f98_4f18, "hdr_fhkey VA");
    assert_eq!(LOADING_TEAM_HEADER_HEIGHT, 0.013, "标题字高（语料）");
    assert_eq!(LOADING_PLAYER_SLOT_HEIGHT, 0.032, "行根声明高（事实⑭）");
    assert_eq!(
        ROW_GAP.to_bits(),
        f32::from_bits(0x3af5_c28f).to_bits(),
        "0.001875=0x3af5c28f（0x6f986360）"
    );
    assert_eq!(CONTAINER_HEIGHT_SETTER, 0x6f0b_d7c0, "容器高 setter");
}

// ─────────────────────────
// §2 QB2 槽号向量（就绪流转换）
// ─────────────────────────

/// QB2-01..07＋nosession（期望值=探针字面）。
#[test]
fn s2_qb2_slot_vectors() {
    let rec1 = PumpRecordHashRow::initialized(true, &[(0, 3), (1, 5), (2, 7)]);
    let rec2 = PumpRecordHashRow::initialized(true, &[(0x81, 9)]);
    assert_eq!(convert_ready_identifier(&rec1, 0), 3, "QB2-01");
    assert_eq!(convert_ready_identifier(&rec1, 1), 5, "QB2-02");
    assert_eq!(convert_ready_identifier(&rec1, 2), 7, "QB2-03");
    assert_eq!(convert_ready_identifier(&rec1, 3), 0xff, "QB2-04 miss");
    assert_eq!(convert_ready_identifier(&rec2, 0x81), 9, "QB2-05");
    assert_eq!(convert_ready_identifier(&rec2, 0), 0xff, "QB2-06 miss");
    assert_eq!(convert_ready_identifier(&rec2, 1), 0xff, "QB2-07 miss");
    let nosession = PumpRecordHashRow::initialized(false, &[(0, 3)]);
    assert_eq!(
        convert_ready_identifier(&nosession, 0),
        0xff,
        "QB2-07-nosession"
    );
    // §7 等级链的恒等前提：未初始化行（记录行 0 形态）。
    let uninit = PumpRecordHashRow::uninitialized(true);
    assert_eq!(
        convert_ready_identifier(&uninit, 0),
        0,
        "未初始化行恒等（S1 lvl=3 前提）"
    );
}

// ─────────────────────────
// §3 race 键分派＋§4 队色下标
// ─────────────────────────

/// §3 十九组码→键＋字节表/跳表身份＋0x41→人族（键→生效档文案）。
#[test]
fn s3_race_vectors() {
    let cases: [(u32, &str); 19] = [
        (0, "UNKNOWN"),
        (1, "HUMAN"),
        (2, "ORC"),
        (3, "UNKNOWN"),
        (4, "NIGHT_ELF"),
        (5, "UNKNOWN"),
        (6, "UNKNOWN"),
        (7, "UNKNOWN"),
        (8, "UNDEAD"),
        (9, "UNKNOWN"),
        (0x10, "UNKNOWN"),
        (0x1f, "UNKNOWN"),
        (0x20, "RANDOM"),
        (0x30, "UNKNOWN"),
        (0x41, "HUMAN"),
        (0x48, "UNDEAD"),
        (0x60, "RANDOM"),
        (0x24, "UNKNOWN"),
        (0x100, "UNKNOWN"),
    ];
    for (code, want) in cases {
        assert_eq!(race_code_to_key(code), want, "code={code:#x}");
    }
    assert_eq!(
        RACE_JUMP_KEYS,
        ["HUMAN", "ORC", "NIGHT_ELF", "UNDEAD", "RANDOM", "UNKNOWN"]
    );
    assert_eq!(RACE_BYTE_TABLE[0x00], 0, "字节表[0]→HUMAN 支");
    assert_eq!(RACE_BYTE_TABLE[0x1f], 4, "字节表[0x1f]→RANDOM 支");
    // race_text：code 0x41 → 人族（键→生效档文案直译）。
    let map = corpus();
    assert_eq!(
        map.get(race_code_to_key(0x41)),
        Some(&"人族"),
        "S3.race_text"
    );
}

/// §4 QB4-01..06（队色数=4；期望值=探针字面）。
#[test]
fn s4_color_vectors() {
    assert_eq!(team_color_index(0, -1, 4), 0, "QB4-01");
    assert_eq!(team_color_index(5, -1, 4), 1, "QB4-02");
    assert_eq!(team_color_index(0, 2, 4), 2, "QB4-03");
    assert_eq!(team_color_index(3, 7, 4), 3, "QB4-04");
    assert_eq!(team_color_index(0x10, -1, 4), 3, "QB4-05");
    assert_eq!(team_color_index(0x11, -1, 4), 3, "QB4-06");
}

// ─────────────────────────
// §5 标题发射体（y/acc 位型＋无扣减）
// ─────────────────────────

/// 标题 y/acc 逐步位型：y 0.5→0.487（f32）、acc 0.125→0.138（f32）、高=字高、
/// 无 0.001875 扣减（裁判局旗=1 支：标题先行于趟行）。
#[test]
fn s5_title_emitter_yacc() {
    let scene = Scene::new(1, 1)
        .player(0, SlotRecord::new(0).referee(true))
        .player(1, SlotRecord::new(1).referee(true))
        .member_levels(&[(0, 3)]);
    let l10n = corpus();
    let (mut arena, c) = container();
    let mut band = LoadingBand::new(Some(c));
    band.y = 0.5;
    band.height_acc = 0.125;
    let report = fill_band(
        &mut arena,
        &mut band,
        &scene.lobby(),
        &params_stub(),
        &l10n_of(&l10n),
        &advance_stub,
    );
    assert!(report.flag, "2 裁判≠1 队 → 旗=1");
    assert_eq!(report.titles.len(), 1, "裁判趟一次性标题");
    let t = &report.titles[0];
    assert_eq!(t.source, TitleSource::ColonReferees);
    assert_eq!(t.key, "COLON_REFEREES");
    assert_eq!(t.text, "裁判：");
    let h = LOADING_TEAM_HEADER_HEIGHT;
    assert_eq!(t.y_before, 0.5, "锚 y 实参=推进前值");
    assert_eq!(t.y_after.to_bits(), (0.5f32 - h).to_bits(), "y-=h");
    assert_eq!(
        t.y_after, 0.487_f32,
        "摘要 §5.yacc y 末值（0.4869999885559082）"
    );
    assert_eq!(0.125f32 + h, 0.138_f32, "acc+=h（摘要 0.1379999965429306）");
    // 高度=标题高，无 0.001875 扣减（S1.hdr_no18175）。
    assert_eq!(t.height, h);
    assert_ne!(t.height, h - ROW_GAP, "标题行无行距扣减");
    // 标题行不占行数组。
    assert_eq!(report.rows.len(), 2, "两裁判行");
}

// ─────────────────────────
// §6 逐槽填装直调形（FUN_6f2ddcc0 param_4 显式等级）
// ─────────────────────────

/// S6a：普通行全序（id/等级 5/种族屏蔽码/懒名/键流/锚/推进/无高亮）。
#[test]
fn s6a_ordinary_row() {
    let l10n = corpus();
    let (mut arena, c) = container();
    let mut band = LoadingBand::new(Some(c));
    let mut y = 0.5f32;
    let mut acc = 0.1f32;
    let lobby = BandLobby {
        teams: TeamTable::first_n(1, 1),
        slots: SlotTable::empty(),
        member_row0: MemberTable::from_low(&[(0, 3)]),
        hash_row0: PumpRecordHashRow::uninitialized(true),
        ai_manager_present: false,
    };
    let rec = SlotRecord::new(0).race(0x41);
    let mut keys = Vec::new();
    let mut fmts = Vec::new();
    let (fr, evs) = fill_row(
        &mut arena,
        &mut band,
        &lobby,
        &l10n_of(&l10n),
        &advance_stub,
        &rec,
        BandPass::Ordinary,
        5, // param_4（§6a 直调形）
        &mut y,
        &mut acc,
        0.02,
        &mut keys,
        &mut fmts,
    );
    // push/id：行入数组，行 id=槽记录 +0x30。
    assert_eq!(band.rows.len(), 1, "S6a.push count=1");
    assert_eq!(band.rows[0].player_id, 0, "S6a.id [行+0x178]=0");
    // lvl：Level setter 接 param4=5（Shown 臂＋重锚 0.005）。
    assert_eq!(fr.level, 5, "S6a.lvl param4=5");
    assert_eq!(fr.level_arm, LevelArm::Shown);
    assert_eq!(
        fr.reanchor_dx.to_bits(),
        LEVEL_REANCHOR_DX_WITH.to_bits(),
        "dx=0.005"
    );
    // race：屏蔽码=0x41&~0x40=1 → HUMAN。
    assert_eq!(fr.race_code_masked, Some(1), "S6a.race 捕获位型");
    assert_eq!(fr.race_key, Some("HUMAN"));
    assert_eq!(fr.race_text.as_deref(), Some("人族"));
    // name/keys/fmt：懒名=PLAYER+" %d"(槽+1)。
    assert_eq!(fr.name, "玩家 1", "S6a.name 懒名");
    assert_eq!(fr.name_source, NameSource::Lazy { slot: 0 });
    assert_eq!(fr.key_flow, ["PLAYER"], "S6a.keys");
    assert_eq!(keys, ["PLAYER"]);
    assert_eq!(fr.fmt, vec![(" %d".to_string(), 1u32)], "S6a fmt 流");
    assert_eq!(fmts, vec![(" %d".to_string(), 1u32)]);
    // anchor/yacc：y−=(h−0.001875)；acc+=(h−0.001875)（真体 SSE 算术）。
    let d = 0.02f32 - ROW_GAP;
    assert_eq!(fr.y_before, 0.5, "S6a.anchor y 实参");
    assert_eq!(y.to_bits(), (0.5f32 - d).to_bits(), "S6a.yacc y");
    assert_eq!(acc.to_bits(), (0.1f32 + d).to_bits(), "S6a.yacc acc");
    // hl：+0x268=0 → 无就绪高亮。
    assert!(
        !evs.iter()
            .any(|e| matches!(e, BandEvent::ReadyHighlightShown { .. })),
        "S6a.hl 无就绪高亮"
    );
    assert!(!band.rows[0].highlight_visible);
    // 队色：slot0/无覆盖/12 色 → 0。
    assert_eq!(fr.color_index, Some(0));
}

/// S6b：+0x268==1 → FUN_6f2e8b10(1) 建时置显。
#[test]
fn s6b_build_ready_highlight() {
    let l10n = corpus();
    let (mut arena, c) = container();
    let mut band = LoadingBand::new(Some(c));
    let mut y = 0.0f32;
    let mut acc = 0.0f32;
    let lobby = BandLobby {
        teams: TeamTable::first_n(1, 1),
        slots: SlotTable::empty(),
        member_row0: MemberTable::default(),
        hash_row0: PumpRecordHashRow::uninitialized(true),
        ai_manager_present: false,
    };
    let rec = SlotRecord::new(0).ready_at_build(true);
    let mut keys = Vec::new();
    let mut fmts = Vec::new();
    let (_, evs) = fill_row(
        &mut arena,
        &mut band,
        &lobby,
        &l10n_of(&l10n),
        &advance_stub,
        &rec,
        BandPass::Ordinary,
        0,
        &mut y,
        &mut acc,
        0.02,
        &mut keys,
        &mut fmts,
    );
    assert!(
        evs.iter().any(|e| matches!(
            e,
            BandEvent::ReadyHighlightShown {
                source: HighlightSource::BuildReady,
                ..
            }
        )),
        "S6b.hl：+0x268==1 → 建时置显"
    );
    assert!(band.rows[0].highlight_visible);
}

/// S6c/S6d：裁判/观察者行名键（REFEREE/OBSERVER）；种族/队色支不走；等级 0
/// 隐藏臂（param_4=栈残）。
#[test]
fn s6c_s6d_referee_observer_rows() {
    let l10n = corpus();
    for (want_key, want_text) in [("REFEREE", "裁判"), ("OBSERVER", "观看者")] {
        let (mut arena, c) = container();
        let mut band = LoadingBand::new(Some(c));
        let mut y = 0.0f32;
        let mut acc = 0.0f32;
        let lobby = BandLobby {
            teams: TeamTable::first_n(1, 1),
            slots: SlotTable::empty(),
            member_row0: MemberTable::default(),
            hash_row0: PumpRecordHashRow::uninitialized(true),
            ai_manager_present: false,
        };
        let rec = if want_key == "REFEREE" {
            SlotRecord::new(0).referee(true)
        } else {
            SlotRecord::new(0).observer(true)
        };
        let mut keys = Vec::new();
        let mut fmts = Vec::new();
        let pass = if want_key == "REFEREE" {
            BandPass::Referee
        } else {
            BandPass::Observer
        };
        let (fr, _) = fill_row(
            &mut arena,
            &mut band,
            &lobby,
            &l10n_of(&l10n),
            &advance_stub,
            &rec,
            pass,
            0,
            &mut y,
            &mut acc,
            0.02,
            &mut keys,
            &mut fmts,
        );
        assert_eq!(fr.key_flow.last(), Some(&want_key), "行名键 {want_key}");
        assert_eq!(fr.race_text.as_deref(), Some(want_text), "行名文案");
        assert_eq!(fr.race_key, None, "race 捕获空（S6c）");
        assert_eq!(fr.race_code_masked, None);
        assert_eq!(fr.color_index, None, "队色支不走");
        assert_eq!(fr.level, 0, "裁判/观察者行不查等级");
        assert_eq!(fr.level_arm, LevelArm::Hidden, "Level 帧隐藏臂");
        assert_eq!(
            fr.reanchor_dx.to_bits(),
            LEVEL_REANCHOR_DX_WITHOUT.to_bits(),
            "dx=0.025"
        );
    }
}

/// S6e：AI 路径支——管理器在∧脚本查得→路径捕获与名字源切换（基名值面=
/// E-0319 在库语义，EV2 沿留④ 未重验）。
#[test]
fn s6e_ai_basename_source_switch() {
    let l10n = corpus();
    let (mut arena, c) = container();
    let mut band = LoadingBand::new(Some(c));
    let mut y = 0.0f32;
    let mut acc = 0.0f32;
    let lobby = BandLobby {
        teams: TeamTable::first_n(1, 1),
        slots: SlotTable::empty(),
        member_row0: MemberTable::default(),
        hash_row0: PumpRecordHashRow::uninitialized(true),
        ai_manager_present: true,
    };
    let rec = SlotRecord::new(0).ai_path("Maps\\AI\\imple.ai");
    let mut keys = Vec::new();
    let mut fmts = Vec::new();
    let (fr, _) = fill_row(
        &mut arena,
        &mut band,
        &lobby,
        &l10n_of(&l10n),
        &advance_stub,
        &rec,
        BandPass::Ordinary,
        0,
        &mut y,
        &mut acc,
        0.02,
        &mut keys,
        &mut fmts,
    );
    assert_eq!(
        fr.name_source,
        NameSource::AiBasename {
            path: "Maps\\AI\\imple.ai".to_string()
        },
        "S6e 路径捕获与名字源切换"
    );
    // 基名值面（E-0319 增补 Q8B-EV5 FUN_6f154050：末 `\`/`/` 后段；EV2 沿留④）。
    assert_eq!(
        ai_display_name(Some("Maps\\AI\\imple.ai")).as_deref(),
        Some("imple.ai")
    );
    // 懒名链先行：PLAYER 键与 fmt 仍查（§7.S7 keys 口径）。
    assert_eq!(keys, ["PLAYER"]);
    assert_eq!(fmts, vec![(" %d".to_string(), 1u32)]);
}

// ─────────────────────────
// §7 带构造全链（S1–S8）
// ─────────────────────────

/// f32 逐步累加（`acc_height` 同式：每步 f32 舍入）。
fn acc_height(caps: usize, rows: usize) -> f32 {
    let mut acc = 0.0f32;
    for _ in 0..caps {
        acc += LOADING_TEAM_HEADER_HEIGHT;
    }
    let step = 0.02f32 - ROW_GAP;
    for _ in 0..rows {
        acc += step;
    }
    acc
}

/// 摘要字面期望（f32 由 f64 渲染串回析——最近 f32 与算术结果同位型）。
macro_rules! assert_acc {
    ($got:expr, $lit:literal, $tag:literal) => {
        assert_eq!(
            $got,
            $lit as f32,
            "{} 累计高位型（摘要字面 {}）",
            $tag,
            stringify!($lit)
        );
    };
}

/// S1 单人单队：旗=0，无标题行。
#[test]
fn s7_s1_single_player_single_team() {
    let scene = Scene::new(1, 1)
        .player(0, SlotRecord::new(0).team(0))
        .member_levels(&[(0, 3)]);
    let (_, band, rep) = scene.run();
    assert!(!rep.flag, "S1 旗=0");
    assert_eq!(
        rep.rows.iter().map(|r| r.player_id).collect::<Vec<_>>(),
        [0],
        "S1 rows"
    );
    assert_eq!(rep.titles.len(), 0, "S1 settext=[]（旗=0 全无）");
    assert_eq!(
        rep.keys_flow,
        ["TEAM_FORMAT", "PLAYER"],
        "S1 keys（TEAM_FORMAT 装载在旗判定之前）"
    );
    assert_eq!(rep.fmt_flow, vec![(" %d".to_string(), 1u32)], "S1 fmt 流");
    assert_eq!(rep.rows[0].level, 3, "S1 lvl=[3]（记录行 0 成员分表）");
    assert_eq!(rep.rows[0].race_code_masked, Some(1), "S1 race=[1]");
    assert_acc!(rep.height_acc, 0.018_124_999_478_459_358, "S1");
    assert_acc!(band.height_acc, 0.018_124_999_478_459_358, "S1 带域同步");
    assert_eq!(
        rep.container_height, rep.height_acc,
        "容器高=FUN_6f0bd7c0 实参"
    );
    assert!(
        rep.band_events
            .iter()
            .any(|e| matches!(e, BandEvent::ConstructionReserved { target: 0xc })),
        "S8 共用：首建预留一站（计数+0xc）"
    );
}

/// S2 两队各一人：旗=0。
#[test]
fn s7_s2_two_teams() {
    let scene = Scene::new(2, 2)
        .player(0, SlotRecord::new(0).team(0))
        .player(1, SlotRecord::new(1).team(1))
        .member_levels(&[(0, 3), (1, 4)]);
    let (_, _, rep) = scene.run();
    assert!(!rep.flag);
    assert_eq!(
        rep.rows.iter().map(|r| r.player_id).collect::<Vec<_>>(),
        [0, 1]
    );
    assert_eq!(rep.titles.len(), 0);
    assert_eq!(rep.keys_flow, ["TEAM_FORMAT", "PLAYER", "PLAYER"]);
    assert_eq!(
        rep.fmt_flow,
        vec![(" %d".to_string(), 1u32), (" %d".to_string(), 2u32)]
    );
    let lvls: Vec<u8> = rep.rows.iter().map(|r| r.level).collect();
    assert_eq!(lvls, [3, 4], "S2 lvl=[3,4]");
    let races: Vec<Option<u32>> = rep.rows.iter().map(|r| r.race_code_masked).collect();
    assert_eq!(races, [Some(1), Some(1)], "S2 race=[1,1]");
    assert_acc!(rep.height_acc, 0.036_249_998_956_918_716, "S2");
}

/// S3 两观察者：旗=1（观察者>1）→ 队伍标题＋观看者标题（标题先于趟行）；
/// 观察者行不查等级（lvl=[3,0,0]）。
#[test]
fn s7_s3_observers() {
    let scene = Scene::new(1, 1)
        .player(0, SlotRecord::new(0).team(0))
        .player(1, SlotRecord::new(1).team(0).observer(true))
        .player(2, SlotRecord::new(2).team(0).observer(true))
        .member_levels(&[(0, 3), (1, 4), (2, 5)]);
    let (_, _, rep) = scene.run();
    assert!(rep.flag, "S3 观察者>1 → 旗=1");
    assert_eq!(
        rep.rows.iter().map(|r| r.player_id).collect::<Vec<_>>(),
        [0, 1, 2]
    );
    let texts: Vec<&str> = rep.titles.iter().map(|t| t.text.as_str()).collect();
    assert_eq!(texts, ["队伍1", "观看者："], "S3 settext 标题序");
    assert_eq!(
        rep.fmt_flow,
        vec![
            ("队伍%d".to_string(), 1u32),
            (" %d".to_string(), 1u32),
            (" %d".to_string(), 2u32),
            (" %d".to_string(), 3u32),
        ],
        "S3 fmt 流"
    );
    assert_eq!(
        rep.keys_flow,
        [
            "TEAM_FORMAT",
            "PLAYER",
            "COLON_OBSERVERS",
            "PLAYER",
            "OBSERVER",
            "PLAYER",
            "OBSERVER"
        ],
        "S3 keys"
    );
    // S3 racetext=探针 6f2e8b00 捕获钩面：普通行种族文本经 6f2e8a40 捕获钩
    // 旁路（§6 起换捕获钩），只收裁判/观察者趟文本；普通行文本在
    // FilledRow.race_text（模型全量）。
    let race_texts: Vec<&str> = rep
        .rows
        .iter()
        .filter(|r| r.pass != BandPass::Ordinary)
        .filter_map(|r| r.race_text.as_deref())
        .collect();
    assert_eq!(race_texts, ["观看者", "观看者"], "S3 racetext（钩面口径）");
    let lvls: Vec<u8> = rep.rows.iter().map(|r| r.level).collect();
    assert_eq!(lvls, [3, 0, 0], "S3 lvl=[3,0,0]（裁判/观察者行不查等级）");
    let masked: Vec<Option<u32>> = rep.rows.iter().map(|r| r.race_code_masked).collect();
    assert_eq!(masked, [Some(1), None, None], "S3 race=[1]（普通行仅一名）");
    assert_acc!(rep.height_acc, 0.080_374_993_383_884_43, "S3");
}

/// S4 裁判局：旗=1（2 人≠1 队）→ 队伍标题＋裁判标题＋裁判行名；裁判趟不查
/// 等级（lvl=[3,0]）。
#[test]
fn s7_s4_referees() {
    let scene = Scene::new(1, 1)
        .player(0, SlotRecord::new(0).team(0))
        .player(1, SlotRecord::new(1).team(0).referee(true))
        .member_levels(&[(0, 3), (1, 4)]);
    let (_, _, rep) = scene.run();
    assert!(rep.flag, "S4 2 人≠1 队 → 旗=1");
    assert_eq!(
        rep.rows.iter().map(|r| r.player_id).collect::<Vec<_>>(),
        [0, 1]
    );
    let texts: Vec<&str> = rep.titles.iter().map(|t| t.text.as_str()).collect();
    assert_eq!(texts, ["队伍1", "裁判："]);
    assert_eq!(
        rep.fmt_flow,
        vec![
            ("队伍%d".to_string(), 1u32),
            (" %d".to_string(), 1u32),
            (" %d".to_string(), 2u32),
        ]
    );
    assert_eq!(
        rep.keys_flow,
        [
            "TEAM_FORMAT",
            "PLAYER",
            "COLON_REFEREES",
            "PLAYER",
            "REFEREE"
        ]
    );
    let race_texts: Vec<&str> = rep
        .rows
        .iter()
        .filter(|r| r.pass != BandPass::Ordinary)
        .filter_map(|r| r.race_text.as_deref())
        .collect();
    assert_eq!(race_texts, ["裁判"], "S4 racetext（钩面口径同 S3）");
    let lvls: Vec<u8> = rep.rows.iter().map(|r| r.level).collect();
    assert_eq!(lvls, [3, 0], "S4 lvl=[3,0]");
    assert_acc!(rep.height_acc, 0.062_249_995_768_070_22, "S4");
}

/// S5 异队多人：旗=1（3 人≠2 队）→ 两队标题（模板装载单次，标题按队格式化）。
#[test]
fn s7_s5_multi_team() {
    let scene = Scene::new(2, 2)
        .player(0, SlotRecord::new(0).team(0))
        .player(1, SlotRecord::new(1).team(1))
        .player(2, SlotRecord::new(2).team(1))
        .member_levels(&[(0, 3), (1, 4), (2, 5)]);
    let (_, _, rep) = scene.run();
    assert!(rep.flag);
    assert_eq!(
        rep.rows.iter().map(|r| r.player_id).collect::<Vec<_>>(),
        [0, 1, 2]
    );
    let texts: Vec<&str> = rep.titles.iter().map(|t| t.text.as_str()).collect();
    assert_eq!(texts, ["队伍1", "队伍2"]);
    assert_eq!(
        rep.fmt_flow,
        vec![
            ("队伍%d".to_string(), 1u32),
            (" %d".to_string(), 1u32),
            ("队伍%d".to_string(), 2u32),
            (" %d".to_string(), 2u32),
            (" %d".to_string(), 3u32),
        ],
        "S5 fmt 流（每队首行前格式化）"
    );
    assert_eq!(
        rep.keys_flow,
        ["TEAM_FORMAT", "PLAYER", "PLAYER", "PLAYER"],
        "S5 keys（模板装载单出）"
    );
    // S5 lvl 未向量——按 S1/S2 已证机制（恒等转换+记录行 0 成员分表）推导。
    let lvls: Vec<u8> = rep.rows.iter().map(|r| r.level).collect();
    assert_eq!(lvls, [3, 4, 5], "S5 lvl（机制推导，探针 lvl=None 未核对）");
    assert_acc!(rep.height_acc, 0.080_374_993_383_884_43, "S5");
}

/// S6 建时即就绪：+0x268==1 → 高亮置显（hl=[1]）。
#[test]
fn s7_s6_build_ready() {
    let scene = Scene::new(1, 1)
        .player(0, SlotRecord::new(0).team(0).ready_at_build(true))
        .member_levels(&[(0, 3)]);
    let (_, _, rep) = scene.run();
    assert_eq!(
        rep.rows.iter().map(|r| r.player_id).collect::<Vec<_>>(),
        [0]
    );
    assert_eq!(rep.titles.len(), 0);
    assert_eq!(rep.keys_flow, ["TEAM_FORMAT", "PLAYER"]);
    assert!(
        rep.band_events.iter().any(|e| matches!(
            e,
            BandEvent::ReadyHighlightShown {
                source: HighlightSource::BuildReady,
                ..
            }
        )),
        "S6 hl=[1]"
    );
    assert_acc!(rep.height_acc, 0.018_124_999_478_459_358, "S6");
}

/// S7 AI 脚本名：管理器在+路径查得 → 路径捕获；懒名链先行（keys 仍含 PLAYER）。
#[test]
fn s7_s7_ai_name() {
    let scene = Scene::new(1, 1)
        .player(0, SlotRecord::new(0).team(0).ai_path("Maps\\AI\\imple.ai"))
        .member_levels(&[(0, 3)])
        .ai_on();
    let (_, _, rep) = scene.run();
    assert_eq!(
        rep.rows.iter().map(|r| r.player_id).collect::<Vec<_>>(),
        [0]
    );
    assert_eq!(rep.keys_flow, ["TEAM_FORMAT", "PLAYER"], "S7 keys");
    assert_eq!(rep.fmt_flow, vec![(" %d".to_string(), 1u32)]);
    assert_eq!(
        rep.rows[0].name_source,
        NameSource::AiBasename {
            path: "Maps\\AI\\imple.ai".to_string()
        },
        "S7 paths 捕获"
    );
    assert_acc!(rep.height_acc, 0.018_124_999_478_459_358, "S7");
}

/// S8 reserve 原语：首建触发预留一站（计数+0xc 固定余量）。
#[test]
fn s7_s8_reserve_once() {
    let scene = Scene::new(1, 1)
        .player(0, SlotRecord::new(0).team(0))
        .member_levels(&[(0, 3)]);
    let (_, band, rep) = scene.run();
    let reserves: Vec<_> = rep
        .band_events
        .iter()
        .filter(|e| matches!(e, BandEvent::ConstructionReserved { .. }))
        .collect();
    assert_eq!(reserves.len(), 1, "S8 扩容一站");
    assert_eq!(band.capacity, 0xc, "目标=计数+0xc（0 槽起=12）");
    assert_eq!(rep.rows.len(), 1);
}

// ─────────────────────────
// C-3/4/5 面级（泵门/带门/触发源三臂）
// ─────────────────────────

/// 带门（C-4）：bit9 存档局位拒建＋观察者注册态同门；轮询路门（`+0x1e4==0`）。
#[test]
fn c3_c4_gates() {
    let mut rt = LoadingScreenRt::new(3.0);
    // 带门：存档局拒建。
    assert!(!rt.attach_band_gated(None, GAME_TYPE_FLAGS_SAVED_GAME));
    assert!(rt.band.is_none() && !rt.ready_observer_armed);
    // 新对局域：建带+注册观察者态。
    let (_arena, c) = container();
    assert!(rt.attach_band_gated(Some(c), 0));
    assert!(rt.band.is_some() && rt.ready_observer_armed);
    // 观察者路 append＋投递（case0 全序面级）。
    let route = PumpRecordHashRow::initialized(true, &[(0, 3), (1, 5), (2, 7)]);
    assert!(rt.player_ready_event(0, &route));
    {
        let band = rt.band.as_ref().unwrap();
        assert_eq!(band.ready_count(), 1, "换槽号后 append");
        assert_eq!(band.cursor, 1, "case0 即投递（FUN_6f2e7960）");
    }
    // 轮询路：门开 append 不投递；门关结构化拒绝。
    assert!(rt.poll_ready_route(&[5], &route));
    {
        let band = rt.band.as_ref().unwrap();
        assert_eq!(band.ready_count(), 2);
        assert_eq!(band.cursor, 1, "轮询路无即时投递");
    }
    rt.loading_active = true;
    assert!(!rt.poll_ready_route(&[9], &route), "+0x1e4!=0 门关");
}

/// 触发源三臂（C-5）：case2 到期=重布防→CKeyEvent{tag,delay}→完成体；
/// case1 等 waiting 支见 lib 测试（budget_tick_branches）。到期形按 R520·SEQ-EV
/// 勘正承载：机读 param=+0xc=0（this 是 obj 槽 +0x8）⇒ thunk `cmp [edx+0xc],0`
/// ==0→FUN_6f7c0420 拆支＝单发（零重布防）→事件投递→完成体。
#[test]
fn c5_case2_expiry_chain() {
    let mut rt = LoadingScreenRt::new(10.0);
    rt.last_time = 0.0;
    rt.loading_active = true;
    rt.pump_case1(4.0, 0, Case1FlapWalk::stable(rt.loading_active, true));
    let t = rt.budget_timer.expect("case1 等待支起 tag2 定时");
    assert_eq!(t.tag, 2);
    assert!(
        !t.param_nonzero,
        "机读 param=+0xc=0（R520·SEQ-EV 勘正：单发形）"
    );
    // session_loading=true＝到期时刻会话活读数（完成体 mode 门显式输入，
    // R522·SEQ-EV2 tcomplete 门序）。
    rt.budget_timer_expired(true);
    let idx = rt
        .log
        .iter()
        .position(|e| matches!(e, LoadingEvent::TimerDisarmed))
        .expect("thunk 拆支记录（param=0 单发）");
    assert!(matches!(
        rt.log[idx + 1],
        LoadingEvent::KeyEventDelivered { tag: 2, .. }
    ));
    assert!(
        !rt.log
            .iter()
            .any(|e| matches!(e, LoadingEvent::TimerRearmed { .. })),
        "param=0⇒零重布防（勘正：M-MISC-W1 旧读法反转）"
    );
    assert!(rt.completed);
    assert_eq!(rt.budget_timer, None, "完成体拆布防");
}

/// 名字链与等级源补面（C-6/C-7 常量位钉＋查不到=0）。
#[test]
fn c6_c7_name_level_pins() {
    assert_eq!(lazy_player_name("玩家", 0), "玩家 1");
    assert_eq!(NAME_WIDTH_LEVEL_HIDDEN.to_bits(), 0x3e3a_3d71, "0.181875");
    assert_eq!(NAME_WIDTH_LEVEL_SHOWN.to_bits(), 0x3e2c_0831, "0.168");
    assert_eq!(name_available_width(true).to_bits(), 0x3e3a_3d71);
    assert_eq!(name_available_width(false).to_bits(), 0x3e2c_0831);
    assert_eq!(LEVEL_REANCHOR_DX_WITH.to_bits(), 0x3b4c_cccd, "0.005");
    assert_eq!(LEVEL_REANCHOR_DX_WITHOUT.to_bits(), 0x3cc4_9ba6, "0.025");
    assert_eq!(
        apply_level_state(0),
        (LevelArm::Hidden, LEVEL_REANCHOR_DX_WITHOUT)
    );
    let member = MemberTable::from_low(&[(0, 3), (1, 4), (2, 5)]);
    let uninit = PumpRecordHashRow::uninitialized(true);
    assert_eq!(level_query(&member, &uninit, 0), 3, "恒等转换→member[0]");
    assert_eq!(level_query(&member, &uninit, 9), 0, "查不到=0");
    assert_eq!(level_from_row(&member, 0xff), 0, "高位表 miss=0");
    // 队色 12 色缺省（fill_row 消费形）。
    assert_eq!(team_color_index(5, -1, 12), 5);
}
