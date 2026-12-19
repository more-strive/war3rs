//! E-0270 增补·MENU-CAMPLOAD-EV（menu 台账 R513 取证闭）消费刀集成回归
//! （2026-12-20 MENU-CAMPFADE-W·menu 台账 R514）：屏 7 `SlidingDoors` 淡入淡出精灵
//! （`CCampaignMenu [+0x3d4]`＝`Campaign-Fade.mdx`）定时器时长源。
//!
//! 权威契约：
//! - `docs/evidence/e0270.md` 增补·MENU-CAMPLOAD-EV 事实⑥（槽身份/写方/站级序列请求/
//!   与 3D 背景链分立）；
//! - `docs/evidence/e0306.md` 事实③（胶合词表）⑦（`FUN_6f186590(精灵=ECX, EDX=&ids,
//!   栈=(个数, 旗))`）⑲（匹配核）⑭（返回值＝选中序列时长；**序列号≠胶合 id**）㉑
//!   （首候选时长）。
//!
//! 验收向量＝摘要件 `evidence/summaries/menu-campload-ev.txt`（117/117）＋探针
//! `evidence/parsers/probe_menu_campload_ev.py` PIN 表（`ASSET` 资产钉／站级 SEQ 读数）。
//! 钉值机械引用／模型逐句转录；消费窗零 REA job。
//!
//! 语料门：`testdata/WarcraftIIIFrozenThrone` 缺失＝skip-with-reason。

#![allow(dead_code)]

mod common;

use common::sha256;
use std::path::Path;
use war3::glue::evtrt::{
    self, ActionEvent, CampaignScenarioPending, CaseTimer, EventRuntime, TIMER_TAG_013_EXTRA_SECS,
};
use war3::menuflow::campfade::{
    request_duration, timer_durations, CampaignFadeSprite, CampaignFadeTimerDurations,
};
use war3::model::MdlxModel;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::pe::PeImage;
use war3::seqreq::{sequence_id_set, MediaSeqMeta, SequenceQueue, SpriteRng, GLUE_WORD_TABLE};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const EVIDENCE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../evidence");
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
/// 探针 PIN `ASSET.mdx_eff`：生效＝War3Patch.mpq 1752B。
const CAMPAIGN_FADE_MDX: &str = "UI\\Glues\\SinglePlayer\\Campaign-Fade\\Campaign-Fade.mdx";
const CAMPAIGN_FADE_MDX_SHA256: &str =
    "1d4df41b3d2ae0791501f73d3e27caf63c394c723da146f15e8c0c7fdf276c4f";
/// FDF `BackgroundArt` 字面（`.mdl` 名——探针 PIN `ASSET.mdl_chain` 四档全缺）。
const CAMPAIGN_FADE_MDL: &str = "UI\\Glues\\SinglePlayer\\Campaign-Fade\\Campaign-Fade.mdl";
/// 探针 PIN `ASSET.fdf_eff`：生效 CampaignMenu.fdf＝War3xLocal.mpq 3040B。
const CAMPAIGN_MENU_FDF: &str = "UI\\FrameDef\\Glue\\CampaignMenu.fdf";
const CAMPAIGN_MENU_FDF_EFFECTIVE_SHA256: &str =
    "64466afbcc55cfa1310c7651339ff74f8da1a095ce750c1df739f950de993334";
/// 探针 PIN `ASSET.fdf_base`：基档 war3.mpq 16778B。
const CAMPAIGN_MENU_FDF_BASE_SHA256: &str =
    "44c78b4e00bd05d6ac8ab0bd593c71ca324e0f3e6bb00de966e396d187d9b375";
/// 摘要身份钉（`docs/evidence/e0270.md` 增补节登记值；LF 归一 sha256）。
const SUMMARY: &str = "summaries/menu-campload-ev.txt";
const SUMMARY_SHA256: &str = "927571ab4182aa381cdadf672a67d94690527f02c97386286f711a02ac8584dc";
/// `SlidingDoors` 帧四行声明（探针 PIN `ASSET.fdf_eff_sliding`／`fdf_base_sliding` 逐行恒等）。
const SLIDING_DOORS_DECL: [&str; 4] = [
    "Frame \"SPRITE\" \"SlidingDoors\" {",
    "BackgroundArt \"UI\\Glues\\SinglePlayer\\Campaign-Fade\\Campaign-Fade.mdl\",",
    "SetAllPoints,",
    "}",
];

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256_lf(b: &[u8]) -> String {
    let mut lf = b.to_vec();
    lf.retain(|&c| c != b'\r');
    hex(&sha256(&lf))
}

fn read(rel: &str) -> Vec<u8> {
    let p = Path::new(EVIDENCE).join(rel);
    std::fs::read(&p)
        .unwrap_or_else(|e| panic!("证据件缺失（语料门不静默绿）：{} — {}", p.display(), e))
}

fn read_mpq(archive: &str, path: &str) -> Option<Vec<u8>> {
    let p = Path::new(INSTALL).join(archive);
    let mut arc = Archive::open(&p).ok()?;
    let crypt = CryptTable::new();
    arc.read_file(&crypt, path.as_bytes()).ok()
}

fn corpus_present() -> bool {
    Path::new(INSTALL).join("War3Patch.mpq").is_file()
}

fn game_image() -> PeImage<'static> {
    let path = Path::new(INSTALL).join("Game.dll");
    let data = std::fs::read(&path).expect("Game.dll 读取失败");
    assert_eq!(hex(&sha256(&data)), GAME_DLL_SHA256, "Game.dll 身份门");
    let leaked: &'static [u8] = Box::leak(data.into_boxed_slice());
    PeImage::parse(leaked).expect("PE 解析")
}

fn read_at(image: &PeImage<'_>, va: u32, len: usize) -> Vec<u8> {
    let rva = image
        .va_to_rva(va)
        .unwrap_or_else(|| panic!("VA {va:#x} 无映射"));
    image
        .read(rva, len)
        .unwrap_or_else(|| panic!("读 {va:#x}+{len} 失败"))
        .to_vec()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-6
}

fn trimmed_lines(blob: &[u8]) -> Vec<&str> {
    std::str::from_utf8(blob)
        .expect("FDF UTF-8")
        .lines()
        .map(str::trim)
        .collect()
}

// ─────────────────────────
// V1 语料钉：生效资产与 SEQS（探针 PIN `ASSET`）
// ─────────────────────────

#[test]
fn v1_asset_pins_effective_mdx_and_seqs() {
    if !corpus_present() {
        println!("SKIP menu_campfade_e0270b V1: corpus missing ({INSTALL})");
        return;
    }
    // 生效＝War3Patch.mpq 1752B（补丁档覆盖序首命中）。
    let blob = read_mpq("War3Patch.mpq", CAMPAIGN_FADE_MDX).expect("Campaign-Fade.mdx 生效档");
    assert_eq!(blob.len(), 1752, "探针 PIN ASSET.mdx_eff 字节数");
    assert_eq!(
        hex(&sha256(&blob)),
        CAMPAIGN_FADE_MDX_SHA256,
        "Campaign-Fade.mdx sha256（ASSET.mdx_eff）"
    );
    // `.mdl` 四档全缺（ASSET.mdl_chain）——FDF 直告 `.mdl` 名须扩展名切换。
    for archive in ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"] {
        assert!(
            read_mpq(archive, CAMPAIGN_FADE_MDL).is_none(),
            "{archive} 内 .mdl 应缺席"
        );
    }
    // 同名 .mdx 非生效两档 1944B（ASSET.mdx_chain War3x/war3 行）。
    for archive in ["War3x.mpq", "war3.mpq"] {
        let other = read_mpq(archive, CAMPAIGN_FADE_MDX).expect("非生效同名 .mdx");
        assert_eq!(other.len(), 1944, "{archive} 同名 .mdx＝非生效 1944B");
    }
    // SEQS 恰 3 条（ASSET.mdx_seqs：序号/名/区间起止逐字段）。
    let model = war3::model::parse(&blob).expect("parse Campaign-Fade.mdx");
    let seqs: Vec<(String, u32, u32)> = model
        .sequences
        .iter()
        .map(|s| (s.name.clone(), s.interval.0, s.interval.1))
        .collect();
    assert_eq!(seqs.len(), 3, "SEQS 恰 3 条");
    assert_eq!(
        seqs[0],
        ("Birth".to_string(), 0, 1000),
        "SEQS 序号 0＝Birth [0,1000]ms"
    );
    assert_eq!(
        seqs[1],
        ("Stand".to_string(), 1333, 1667),
        "SEQS 序号 1＝Stand [1333,1667]ms"
    );
    assert_eq!(
        seqs[2],
        ("Death".to_string(), 2000, 3000),
        "SEQS 序号 2＝Death [2000,3000]ms"
    );
}

// ─────────────────────────
// V2 请求 id 语义：站级 `{N}`＝胶合词表 id（非媒体序列号）——E-0306 事实③⑭
// ＋探针站级 SEQ 字节锚
// ─────────────────────────

#[test]
fn v2_station_request_ids_are_glue_word_ids() {
    // 词表（E-0306 事实③）：birth=0／death=1／stand=2。
    let word = |id: u32| {
        GLUE_WORD_TABLE
            .iter()
            .find(|(_, i)| *i == id)
            .map(|(w, _)| *w)
    };
    assert_eq!(word(0), Some("birth"), "词表 id 0＝birth");
    assert_eq!(word(1), Some("death"), "词表 id 1＝death");
    assert_eq!(word(2), Some("stand"), "词表 id 2＝stand");
    // 序列名分词 id 集（事实⑲ B1）：Birth={0}／Death={1}／Stand={2}——与媒体序列号不重合。
    assert_eq!(sequence_id_set("Birth").as_deref(), Some(&[0u32][..]));
    assert_eq!(sequence_id_set("Death").as_deref(), Some(&[1u32][..]));
    assert_eq!(sequence_id_set("Stand").as_deref(), Some(&[2u32][..]));
    // 站级请求 id 常量＝探针站级 SEQ 读数（mov [ebp-X], N）。
    assert_eq!(
        evtrt::CAMPAIGN_FADE_REQ_DELAY_PATH,
        [0],
        "0x6f2ee968 [ebp-0x76c],0"
    );
    assert_eq!(
        evtrt::CAMPAIGN_FADE_REQ_BACK_TEARDOWN,
        [1],
        "0x6f2ce6ea [ebp-0xd48],1"
    );
    assert_eq!(
        evtrt::CAMPAIGN_FADE_REQ_MISSION_TAIL,
        [1],
        "0x6f2ced22 [ebp-0xd50],1"
    );
    assert_eq!(
        evtrt::CAMPAIGN_FADE_REQ_ENTRY_FOLLOWUP,
        [2],
        "0x6f2e26b6 [ebp-4],2"
    );
    // 入场跟进站 arm 0x13 的字面 0.001f。
    assert_eq!(
        evtrt::CAMPAIGN_ENTRY_ARM_DELAY_SECS.to_bits(),
        0x3a83_126f,
        "0x3a83126f＝f32 0.001s"
    );

    if !corpus_present() {
        println!("SKIP menu_campfade_e0270b V2 字节锚: corpus missing ({INSTALL})");
        return;
    }
    // Game.dll 站级字节锚（期望值＝探针 SEQ bytes 列逐字抄）：`mov [ebp-X],N`→
    // `lea edx,[ebp-X]`→`push 0`/`push 1`→`call 0x6f186590`。
    let image = game_image();
    // 四站共 21 枚站锚：入场跟进体 7／Back 拆卸支 5／进任务尾 6／延迟路 3。
    let pins: [(u32, &str, &str); 21] = [
        // 入场跟进体 FUN_6f2e2690：请求 {2}→时长弃→arm 0x13@0.001f。
        (0x6f2e_26b6, "c745fc02000000", "mov [ebp-4],2"),
        (0x6f2e_26c2, "6a00", "push 0（旗）"),
        (0x6f2e_26c4, "6a01", "push 1（个数）"),
        (0x6f2e_26c6, "8d55fc", "lea edx,[ebp-4]"),
        (0x6f2e_26cb, "e8c03eeaff", "call 0x6f186590"),
        (0x6f2e_26df, "ddd8", "fstp st(0)（时长弃）"),
        (0x6f2e_26f8, "c704246f12833a", "[esp]=0x3a83126f（0.001f）"),
        // Back 拆卸支 FUN_6f2ce650：请求 {1}→返回时长→arm 0x15。
        (0x6f2c_e6ea, "c785b8f2ffff01000000", "mov [ebp-0xd48],1"),
        (0x6f2c_e6fd, "8d95b8f2ffff", "lea edx,[ebp-0xd48]"),
        (0x6f2c_e705, "e8867eebff", "call 0x6f186590"),
        (0x6f2c_e70d, "6a15", "push 0x15"),
        (0x6f2c_e710, "d99db8f2ffff", "fstp [ebp-0xd48]（返回时长）"),
        // 进任务尾 FUN_6f2ce650：请求 {1}→返回时长→arm 0x14。
        (0x6f2c_ed22, "c785b0f2ffff01000000", "mov [ebp-0xd50],1"),
        (0x6f2c_ed35, "8d95b0f2ffff", "lea edx,[ebp-0xd50]"),
        (0x6f2c_ed3d, "e84e78ebff", "call 0x6f186590"),
        (0x6f2c_ed48, "d99db0f2ffff", "fstp [ebp-0xd50]（返回时长）"),
        (0x6f2c_ed83, "6a14", "push 0x14"),
        (0x6f2c_ed91, "e8ea164f00", "call 0x6f7c0480"),
        // 延迟路 FUN_6f2ee7a0：请求 {0}→返回时长+0.2f→arm 0x13。
        (0x6f2e_e968, "c78594f8ffff00000000", "mov [ebp-0x76c],0"),
        (0x6f2e_e97b, "8d9594f8ffff", "lea edx,[ebp-0x76c]"),
        (0x6f2e_e983, "e8087ce9ff", "call 0x6f186590"),
    ];
    for (va, want, what) in pins {
        let got = read_at(&image, va, want.len() / 2);
        assert_eq!(hex(&got), want, "{what} @{va:#x}");
    }
    // 延迟路加数：fadd [0x6f95179c]，常量＝0.2f（TIMER_TAG_013_EXTRA_SECS 位型）。
    let fadd_site = read_at(&image, 0x6f2e_e988, 6);
    assert_eq!(
        hex(&fadd_site),
        "d8059c17956f",
        "fadd [0x6f95179c] @0x6f2ee988"
    );
    let f02 = read_at(&image, 0x6f95_179c, 4);
    assert_eq!(
        f02,
        TIMER_TAG_013_EXTRA_SECS.to_le_bytes().to_vec(),
        "[0x6f95179c]＝0.2f"
    );
}

// ─────────────────────────
// V3 时长核：站级请求 id × 真实生效模型 → 首候选时长
// ─────────────────────────

#[test]
fn v3_station_request_durations_on_effective_model() {
    if !corpus_present() {
        println!("SKIP menu_campfade_e0270b V3: corpus missing ({INSTALL})");
        return;
    }
    let blob = read_mpq("War3Patch.mpq", CAMPAIGN_FADE_MDX).expect("Campaign-Fade.mdx");
    let model: MdlxModel = war3::model::parse(&blob).expect("parse Campaign-Fade.mdx");
    let meta = MediaSeqMeta::from_model(&model);
    // 请求 {birth}/{death} → Birth [0,1000]／Death [2000,3000]＝1.000s；
    // 请求 {stand} → Stand [1333,1667]＝0.334s。
    assert!(
        near(request_duration(&meta, &[0]), 1.0),
        "请求 0（birth）→ Birth 1.000s"
    );
    assert!(
        near(request_duration(&meta, &[1]), 1.0),
        "请求 1（death）→ Death 1.000s"
    );
    assert!(
        near(request_duration(&meta, &[2]), 0.334),
        "请求 2（stand）→ Stand 0.334s"
    );
    // 词表外/零匹配 id ＝ 0.0。
    assert_eq!(request_duration(&meta, &[0x19]), 0.0, "零匹配＝0.0");
    // 命中的是媒体序列号 2（Death）而非 1——请求 id≠媒体序列号（E-0306 事实⑭）。
    let mut queue = SequenceQueue::new();
    let mut rng = SpriteRng::default();
    let outcome = queue.submit(
        &evtrt::CAMPAIGN_FADE_REQ_BACK_TEARDOWN,
        war3::seqreq::FLAG_REPLACE,
        &meta,
        &mut rng,
    );
    assert!(
        matches!(outcome, war3::seqreq::SubmitOutcome::Submitted { .. }),
        "Back 拆卸支请求应 Submitted"
    );
    let candidates = queue.records()[0].candidates.clone();
    assert_eq!(candidates, [2], "请求 1（death）命中媒体序列号 2（Death）");
    // 三站时长表。
    let sprite = CampaignFadeSprite {
        art: CAMPAIGN_FADE_MDL.to_string(),
        open_path: CAMPAIGN_FADE_MDX.to_string(),
        sequences: model.sequences.iter().map(|s| s.name.clone()).collect(),
        seq_meta: meta,
    };
    assert_eq!(
        timer_durations(Some(&sprite)),
        CampaignFadeTimerDurations {
            delay_path_013: 1.0,
            back_teardown_015: 1.0,
            mission_tail_014: 1.0,
        },
        "(7,0x13)/(7,0x15)/(7,0x14)＝Birth/Death/Death 时长"
    );
    // 模型缺席＝全 0.0。
    assert_eq!(timer_durations(None), CampaignFadeTimerDurations::ABSENT);
}

// ─────────────────────────
// V4 evtrt 布防链（登记三值后）：Back 两跳＋背景装配支 0x14 建柄＋入场跟进字面 0.001f
// ─────────────────────────

#[test]
fn v4_evtrt_arm_chain_with_registered_station_durations() {
    let one = 1.0_f32;
    let delay_013 = one + TIMER_TAG_013_EXTRA_SECS;
    // ① Back → 延迟路 arm 0x13（时长+0.2）→ 拆卸支 arm 0x15（Death 时长）。
    let mut rt = EventRuntime::new();
    rt.set_timer_media_duration(7, 0x13, one);
    rt.set_timer_media_duration(7, 0x15, one);
    rt.set_timer_media_duration(7, 0x14, one);
    let t0 = 10.0_f64;
    rt.set_timer_clock(t0);
    rt.dispatch_case(7, 0x00, 0);
    assert_eq!(
        rt.case_timers,
        vec![CaseTimer {
            screen: 7,
            tag: 0x13,
            armed_duration: delay_013,
            deadline: t0 + f64::from(delay_013),
        }],
        "Back：arm 0x13 delay＝Birth 1.000s＋0.2"
    );
    assert_eq!(rt.pump_case_timers(t0 + 1.19), 0, "未到 1.2s 不回投");
    let t1 = t0 + f64::from(delay_013);
    assert_eq!(rt.pump_case_timers(t1), 1, "0x13 到期→拆卸支");
    assert_eq!(
        rt.case_timers,
        vec![CaseTimer {
            screen: 7,
            tag: 0x15,
            armed_duration: one,
            deadline: t1 + f64::from(one),
        }],
        "拆卸支：arm 0x15 delay＝Death 1.000s"
    );
    assert!(!rt.campaign_back_armed, "mode 域已清（拆卸支消费）");
    // ② 背景装配支尾 arm 0x14 建柄（U5「(7,0x14) 媒体时长未登记→停摆臂」闭合）。
    let mut rt2 = EventRuntime::new();
    rt2.set_timer_media_duration(7, 0x14, one);
    rt2.set_timer_clock(20.0);
    rt2.campaign_scenario_pending = Some(CampaignScenarioPending {
        mode: 2,
        open_cine_present: false,
        open_cine_played: false,
        mission0_autostart: false,
        custom_w3f_parsed: true,
        mission_load_ok: true,
        open_cine_path: None,
        mission0_path: None,
        difficulty_select_idx: 0,
    });
    rt2.dispatch_case(7, 0x13, 0);
    assert_eq!(
        rt2.case_timers,
        vec![CaseTimer {
            screen: 7,
            tag: 0x14,
            armed_duration: one,
            deadline: 20.0 + f64::from(one),
        }],
        "背景装配支：arm 0x14 delay＝Death 1.000s（建柄非停摆）"
    );
    assert!(
        !rt2.log.iter().any(|e| matches!(
            e,
            ActionEvent::TimerMediaAbsent {
                screen: 7,
                tag: 0x14,
                ..
            }
        )),
        "0x14 不再走停摆臂"
    );
    // ③ 入场跟进站 arm 0x13 取字面 0.001f（不读媒体表）。
    let mut rt3 = EventRuntime::new();
    rt3.set_timer_media_duration(7, 0x13, one);
    rt3.set_timer_clock(30.0);
    assert!(rt3.arm_case_timer(
        7,
        0x13,
        evtrt::FN_CAMPAIGN_ENTRY_FOLLOWUP,
        evtrt::CAMPAIGN_ENTRY_ARM_DELAY_SECS,
        30.0,
    ));
    assert_eq!(
        rt3.case_timers[0].armed_duration.to_bits(),
        evtrt::CAMPAIGN_ENTRY_ARM_DELAY_SECS.to_bits(),
        "入场跟进站 armed＝字面 0.001f"
    );
    assert_eq!(
        rt3.timer_media_duration(7, 0x13),
        one,
        "媒体表登记值对该站无影响"
    );
}

// ─────────────────────────
// V5 摘要钉复读（身份＋行级 token）
// ─────────────────────────

#[test]
fn v5_summary_identity_and_line_tokens() {
    let blob = read(SUMMARY);
    assert_eq!(sha256_lf(&blob), SUMMARY_SHA256, "摘要身份钉 {SUMMARY}");
    let text = String::from_utf8(blob).expect("摘要 UTF-8");
    assert!(text.contains("checks=117 pass=117 fail=0"));
    assert!(text.contains(
        "Campaign-Fade.mdx SEQS：{0}=Birth [0,1000]ms｜{1}=Stand [1333,1667]ms｜{2}=Death [2000,3000]ms"
    ));
    assert!(text.contains("序列 {2}·时长弃(fstp st0)·arm 0x13@字面 0.001f（0x3a83126f）"));
}

// ─────────────────────────
// V6 FDF 生效档/基档 `SlidingDoors` 帧四行声明（装配源）
// ─────────────────────────

#[test]
fn v6_fdf_sliding_doors_declaration_effective_and_base() {
    if !corpus_present() {
        println!("SKIP menu_campfade_e0270b V6: corpus missing ({INSTALL})");
        return;
    }
    let eff = read_mpq("War3xLocal.mpq", CAMPAIGN_MENU_FDF).expect("生效 CampaignMenu.fdf");
    assert_eq!(
        eff.len(),
        3040,
        "生效 CampaignMenu.fdf 3040B（ASSET.fdf_eff）"
    );
    assert_eq!(
        hex(&sha256(&eff)),
        CAMPAIGN_MENU_FDF_EFFECTIVE_SHA256,
        "生效 CampaignMenu.fdf sha256"
    );
    let base = read_mpq("war3.mpq", CAMPAIGN_MENU_FDF).expect("基档 CampaignMenu.fdf");
    assert_eq!(
        base.len(),
        16778,
        "基档 CampaignMenu.fdf 16778B（ASSET.fdf_base）"
    );
    assert_eq!(
        hex(&sha256(&base)),
        CAMPAIGN_MENU_FDF_BASE_SHA256,
        "基档 CampaignMenu.fdf sha256"
    );
    // 两档 SlidingDoors 帧四行声明逐行恒等。
    for (label, doc) in [
        ("生效档", trimmed_lines(&eff)),
        ("基档", trimmed_lines(&base)),
    ] {
        let start = doc
            .iter()
            .position(|l| *l == SLIDING_DOORS_DECL[0])
            .unwrap_or_else(|| panic!("{label} 缺 SlidingDoors 帧头"));
        assert_eq!(
            &doc[start..start + SLIDING_DOORS_DECL.len()],
            &SLIDING_DOORS_DECL[..],
            "{label} SlidingDoors 帧四行声明"
        );
    }
}
