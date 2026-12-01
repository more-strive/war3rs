//! E-0270 事实⑤「消费指引」消费刀验收：CEventTimer 真实媒体时长＋墙钟到期驱动
//! （2026-12-01 菜单 M13 纯消费写码窗；先红后绿）。
//!
//! 权威契约：
//! - `docs/evidence/e0270.md` 事实②（`FUN_6f7c0480(delay, tag, obj, 0)`：`0.0 < delay` 建柄、
//!   先拆旧柄、`delay <= 0.0` 走缺席停摆臂）、事实⑤（真实媒体时长驱动、`0x13` 族显式 `+ 0.2s`、
//!   墙钟到期 `deadline <= now`）；
//! - `docs/evidence/e0306.md` 增补二事实㉓（全非联机核心屏 33 条请求真字节时长表：
//!   `TopLeftPanel-Expansion.mdx` / `TopRightPanel-Expansion.mdx` 返回 `1.000s` / `0.667s` / `0.666s`）。
//!
//! 语料门：`testdata/WarcraftIIIFrozenThrone` 缺失＝skip-with-reason。

mod common;

use common::sha256;
use std::path::Path;
use war3::fdf::cframe::{def_node_from_tree, FrameId};
use war3::fdf::dfa::Dfa;
use war3::fdf::tree::{Definitions, TreeCompiler};
use war3::fdf::value::ValueFaces;
use war3::glue::cases;
use war3::glue::evtrt::{ActionEvent, CaseTimer, EventRuntime, TIMER_TAG_013_EXTRA_SECS};
use war3::glue::seqreq::MediaSeqMeta;
use war3::menuflow::cornerseq::CornerSeqOrchestrator;
use war3::model::MdlxModel;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::pe::PeImage;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const LEFT_PANEL: &str = "UI\\Glues\\SpriteLayers\\Expansion\\TopLeftPanel-Expansion.mdx";
const RIGHT_PANEL: &str = "UI\\Glues\\SpriteLayers\\Expansion\\TopRightPanel-Expansion.mdx";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn load_model(archive: &str, path: &str) -> Option<MdlxModel> {
    let p = Path::new(INSTALL).join(archive);
    let Ok(mut arc) = Archive::open(&p) else {
        println!("SKIP menu_timer_wallclock_e0270: corpus missing ({INSTALL})");
        return None;
    };
    let crypt = CryptTable::new();
    let bytes = arc.read_file(&crypt, path.as_bytes()).expect("read mdx");
    Some(war3::model::parse(&bytes).expect("parse mdx"))
}

fn fdf_corpus() -> Option<(Dfa, ValueFaces, TreeCompiler)> {
    let game_path = Path::new(INSTALL).join("Game.dll");
    if !game_path.is_file() {
        println!("SKIP menu_timer_wallclock_e0270: corpus missing ({INSTALL})");
        return None;
    }
    let game = std::fs::read(&game_path).expect("read Game.dll");
    assert_eq!(hex(&sha256(&game)), GAME_DLL_SHA256, "Game.dll 哈希核对");
    let pe = PeImage::parse(&game).expect("PE 解析");
    let dfa = Dfa::from_pe(&pe).expect("DFA");
    let faces = ValueFaces::from_pe(&pe).expect("ValueFaces");
    let crypt = CryptTable::new();
    let mut archive = Archive::open(&Path::new(INSTALL).join("war3.mpq")).expect("war3.mpq");
    let toc = archive
        .read_file(&crypt, b"UI\\FrameDef\\FrameDef.toc")
        .expect("FrameDef.toc");
    let mut paths: Vec<String> = std::str::from_utf8(&toc)
        .expect("TOC UTF-8")
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    paths.extend(
        [
            "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
            "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
            "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
        ]
        .map(str::to_owned),
    );
    let defs = Definitions::from_archive(&mut archive, &crypt, &paths).expect("语料装载");
    let compiler = defs.compiler().expect("编译器");
    Some((dfa, faces, compiler))
}

fn build_fdf_screen(
    rt: &mut EventRuntime,
    compiler: &TreeCompiler,
    dfa: &Dfa,
    faces: &ValueFaces,
    index: u8,
) {
    let name = war3::glue::builders::builder(index as usize)
        .map(|b| b.frame_def)
        .unwrap_or_default();
    let tree = compiler
        .build(name, dfa, faces)
        .unwrap_or_else(|e| panic!("屏 {index}（{name}）定义树：{e:?}"));
    let node = def_node_from_tree(&tree, tree.root());
    let root = rt
        .mgr
        .build_screen(index, Some(&node))
        .unwrap_or_else(|e| panic!("屏 {index} 构建：{e:?}"));
    if let Some(n) = rt.mgr.arena.body(FrameId(root)).fdf_name.clone() {
        rt.mgr.arena.register_child_name(&n, FrameId(root));
    }
    rt.register_screen(index, FrameId(root))
        .unwrap_or_else(|e| panic!("屏 {index} 注册：{e:?}"));
}

/// T1：`delay > 0.0` 未到期不触发→推进 `now >= deadline` 精确触发；同 `(screen, tag)` 重布防拆旧替换。
#[test]
fn t1_delay_positive_wallclock_expiry_and_rearm_replacement() {
    let mut rt = EventRuntime::new();
    let d1: f32 = 0.666;
    let t0: f64 = 1.0;
    let dl1 = t0 + f64::from(d1);

    assert!(rt.arm_case_timer(4, cases::SP_EXIT_CASE, cases::SP_ARM_016_HANDLER, d1, t0));
    assert_eq!(
        rt.case_timers,
        vec![CaseTimer {
            screen: 4,
            tag: cases::SP_EXIT_CASE,
            armed_duration: d1,
            deadline: dl1,
        }]
    );
    assert!(rt.log.contains(&ActionEvent::TimerArmed {
        screen: 4,
        tag: cases::SP_EXIT_CASE,
        site_va: cases::SP_ARM_016_HANDLER,
        armed_duration: d1,
        deadline: dl1,
    }));

    // 未到期（now < deadline）必须保留、零触发。
    assert_eq!(rt.pump_case_timers(1.0), 0);
    assert_eq!(rt.pump_case_timers(dl1 - 1e-4), 0);
    assert_eq!(rt.case_timers.len(), 1);
    assert!(!rt
        .log
        .iter()
        .any(|e| matches!(e, ActionEvent::TimerExpired { .. })));

    // 同 (screen, tag) 重布防：FUN_6f7c0420 拆旧替换，不重复。
    let d2: f32 = 0.667;
    let t1: f64 = 1.5;
    let dl2 = t1 + f64::from(d2);
    assert!(rt.arm_case_timer(4, cases::SP_EXIT_CASE, cases::SP_ARM_015_HANDLER, d2, t1));
    assert_eq!(
        rt.case_timers,
        vec![CaseTimer {
            screen: 4,
            tag: cases::SP_EXIT_CASE,
            armed_duration: d2,
            deadline: dl2,
        }]
    );

    // 超过旧 deadline 但未到新 deadline 仍不触发。
    assert_eq!(rt.pump_case_timers(dl1 + 0.05), 0);
    assert_eq!(rt.case_timers.len(), 1);

    // 精确推进至 now == deadline：立即弹出并派发。
    assert_eq!(rt.pump_case_timers(dl2), 1);
    assert!(rt.case_timers.is_empty());
    assert!(rt.log.contains(&ActionEvent::TimerExpired {
        screen: 4,
        tag: cases::SP_EXIT_CASE,
    }));
    assert!(rt.log.contains(&ActionEvent::Dispatched {
        screen: 4,
        case: cases::SP_EXIT_CASE,
    }));
}

/// T2：`0x13` 族显式 `+ 0.2s` 偏移（E-0270 事实⑤ / E-0286 增补四 `FUN_6f2ee7a0`）。
#[test]
fn t2_tag_013_family_explicit_plus_0_2s_offset() {
    assert_eq!(TIMER_TAG_013_EXTRA_SECS.to_bits(), 0.2_f32.to_bits());

    // ① 显式正媒体时长 0.667s → 实效 0.667 + 0.2 = 0.867s。
    let mut rt = EventRuntime::new();
    let media: f32 = 0.667;
    let expected_dur: f32 = media + TIMER_TAG_013_EXTRA_SECS;
    let t0 = 2.0_f64;
    let dl = t0 + f64::from(expected_dur);

    assert!(rt.arm_case_timer_013(7, cases::skirmish::campaign_back::CALLEE, media, t0));
    assert_eq!(
        rt.case_timers,
        vec![CaseTimer {
            screen: 7,
            tag: 0x13,
            armed_duration: expected_dur,
            deadline: dl,
        }]
    );
    // 仅到裸媒体时长 2.667s 不触发；到 2.667+0.2s 精确触发。
    assert_eq!(rt.pump_case_timers(t0 + f64::from(media)), 0);
    assert_eq!(rt.pump_case_timers(dl - 1e-4), 0);
    assert_eq!(rt.pump_case_timers(dl), 1);
    assert!(rt.log.contains(&ActionEvent::TimerExpired {
        screen: 7,
        tag: 0x13,
    }));

    // ② 经 dispatch_case(7, 0x00, 0)（BackButton → FUN_6f2ee7a0(-1)）：
    //    媒体时长未登记（0.0）时，0.0 + 0.2 = 0.2s 仍按 FUN_6f2ee7a0 语义建柄。
    let mut rt2 = EventRuntime::new();
    rt2.set_timer_clock(5.0);
    rt2.dispatch_case(7, 0x00, 0);
    let dl_zero = 5.0 + f64::from(0.2_f32);
    assert_eq!(
        rt2.case_timers,
        vec![CaseTimer {
            screen: 7,
            tag: 0x13,
            armed_duration: 0.2_f32,
            deadline: dl_zero,
        }]
    );
    assert_eq!(rt2.pump_case_timers(5.19), 0);
    assert_eq!(rt2.pump_case_timers(dl_zero), 1);

    // ③ 登记媒体时长 1.0s 时，dispatch_case(7, 0x00, 0) 叠加为 1.2s。
    let mut rt3 = EventRuntime::new();
    rt3.set_timer_media_duration(7, 0x13, 1.0);
    rt3.set_timer_clock(10.0);
    rt3.dispatch_case(7, 0x00, 0);
    let want_dur = 1.0_f32 + TIMER_TAG_013_EXTRA_SECS;
    assert_eq!(
        rt3.case_timers,
        vec![CaseTimer {
            screen: 7,
            tag: 0x13,
            armed_duration: want_dur,
            deadline: 10.0 + f64::from(want_dur),
        }]
    );
}

/// T3：媒体缺席 `0.0` / 负值 / `NaN` 停摆臂（`FUN_6f7c0480` 先拆旧柄、`!(0.0 < delay)` 不建新柄）。
#[test]
fn t3_media_absent_stall_arm_disarms_and_never_fires() {
    let mut rt = EventRuntime::new();
    // 先布防一枚有效 timer，验证 0.0 停摆臂会拆掉旧柄（FUN_6f7c0420）。
    assert!(rt.arm_case_timer(4, cases::SP_EXIT_CASE, cases::SP_ARM_016_HANDLER, 1.0, 0.0));
    assert_eq!(rt.case_timers.len(), 1);

    assert!(!rt.arm_case_timer(4, cases::SP_EXIT_CASE, cases::SP_ARM_016_HANDLER, 0.0, 0.1));
    assert!(rt.case_timers.is_empty(), "0.0 停摆臂须拆旧且不建新柄");
    assert!(rt.log.contains(&ActionEvent::TimerMediaAbsent {
        screen: 4,
        tag: cases::SP_EXIT_CASE,
        site_va: cases::SP_ARM_016_HANDLER,
        delay_secs: 0.0,
    }));

    // 负数与 NaN 同样走停摆臂。
    assert!(!rt.arm_case_timer(4, 0x1b, cases::SP_ARM_014_HANDLER, -0.5, 0.2));
    assert!(!rt.arm_case_timer(4, 0x1b, cases::SP_ARM_014_HANDLER, f32::NAN, 0.3));
    assert!(rt.case_timers.is_empty());

    // 裸 EventRuntime 无媒体时长时，dispatch_case(4, 0x16, 0) 如实走缺席停摆臂（不伪造正延迟）。
    let before = rt.log.len();
    rt.dispatch_case(4, 0x16, 0);
    assert!(rt.case_timers.is_empty());
    assert!(rt.log[before..].iter().any(|e| matches!(
        e,
        ActionEvent::TimerMediaAbsent {
            screen: 4,
            tag: cases::SP_EXIT_CASE,
            site_va: cases::SP_ARM_016_HANDLER,
            delay_secs,
        } if *delay_secs == 0.0
    )));

    // 无论墙钟推进多远均不触发。
    assert_eq!(rt.pump_case_timers(9999.0), 0);
}

/// T4：多 timer 按 `deadline` 升序独立触发，同 deadline 保持布防序，回调内新布防不抢跑。
#[test]
fn t4_multiple_timers_fire_in_deadline_order_and_reentrant_arm_waits() {
    let mut rt = EventRuntime::new();
    // 乱序布防 4 枚 timer（含跨屏同 deadline 0.3s）。
    assert!(rt.arm_case_timer(4, 0x1a, cases::SP_ARM_016_HANDLER, 1.0, 0.0));
    assert!(rt.arm_case_timer(3, 0x11, 0x6f28_c790, 0.3, 0.0));
    assert!(rt.arm_case_timer_013(7, cases::skirmish::campaign_back::CALLEE, 0.4, 0.0)); // 0.6s
    assert!(rt.arm_case_timer(4, 0x1b, cases::SP_ARM_014_HANDLER, 0.3, 0.0));

    assert_eq!(rt.pump_case_timers(0.29), 0);
    assert_eq!(rt.case_timers.len(), 4);

    // 推进到 0.35：仅两枚 0.3s 到期，且按布防序 (3,0x11) 先于 (4,0x1b)。
    let log0 = rt.log.len();
    assert_eq!(rt.pump_case_timers(0.35), 2);
    let fired_035: Vec<(u8, u32)> = rt.log[log0..]
        .iter()
        .filter_map(|e| match e {
            ActionEvent::TimerExpired { screen, tag } => Some((*screen, *tag)),
            _ => None,
        })
        .collect();
    assert_eq!(fired_035, vec![(3, 0x11), (4, 0x1b)]);
    assert_eq!(rt.case_timers.len(), 2);

    // 一次性推进到 1.5：剩余两枚严格按 deadline 升序 (7,0x13 @ 0.6) → (4,0x1a @ 1.0) 触发。
    let log1 = rt.log.len();
    assert_eq!(rt.pump_case_timers(1.5), 2);
    let fired_15: Vec<(u8, u32)> = rt.log[log1..]
        .iter()
        .filter_map(|e| match e {
            ActionEvent::TimerExpired { screen, tag } => Some((*screen, *tag)),
            _ => None,
        })
        .collect();
    assert_eq!(fired_15, vec![(7, 0x13), (4, 0x1a)]);
    assert!(rt.case_timers.is_empty());

    // 回调内新布防验证：Campaign case0x00 → tag0x13 (0.2s) 到期于 t=0.25 时
    // 在拆卸支新布防 tag0x15 (0.667s) → deadline = 0.25 + 0.667 = 0.917s，本泵不抢跑。
    let mut rt_camp = EventRuntime::new();
    rt_camp.set_timer_media_duration(7, 0x15, 0.667);
    rt_camp.set_timer_clock(0.0);
    rt_camp.dispatch_case(7, 0x00, 0);
    assert_eq!(rt_camp.pump_case_timers(0.25), 1);
    let expected_15_dl = 0.25 + f64::from(0.667_f32);
    assert_eq!(
        rt_camp.case_timers,
        vec![CaseTimer {
            screen: 7,
            tag: 0x15,
            armed_duration: 0.667,
            deadline: expected_15_dl,
        }]
    );
    assert_eq!(rt_camp.pump_case_timers(expected_15_dl - 1e-4), 0);
    assert_eq!(rt_camp.pump_case_timers(expected_15_dl), 1);
    assert!(rt_camp.case_timers.is_empty());
}

/// T5：结合真实 `TopLeft/TopRightPanel-Expansion.mdx` 返回时长（`1.000s`/`0.667s`/`0.666s`）
/// 的多屏＋切屏端到端墙钟测试。
#[test]
fn t5_real_corner_mdx_durations_end_to_end_wallclock() {
    let Some(left) = load_model("War3x.mpq", LEFT_PANEL) else {
        return;
    };
    let Some(right) = load_model("War3Patch.mpq", RIGHT_PANEL) else {
        return;
    };
    let Some((dfa, faces, compiler)) = fdf_corpus() else {
        return;
    };

    let mut orch = CornerSeqOrchestrator::new(
        MediaSeqMeta::from_model(&left),
        MediaSeqMeta::from_model(&right),
    );
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    for idx in [2u8, 3, 4, 5, 7] {
        build_fdf_screen(&mut rt, &compiler, &dfa, &faces, idx);
    }

    // 核对真实角层模型通过 SequenceQueue::submit 返回的秒时长（E-0306 摘要 E6 表）。
    let realm_open_dur = orch.set_main_menu_realm_select(true);
    let realm_close_dur = orch.set_main_menu_realm_select(false);
    let opt_open_dur = orch.set_options_tab_open(true);
    let opt_close_dur = orch.set_options_tab_open(false);
    let sp_015_dur = orch.leave_single_player_case(0x15);
    let sp_016_dur = orch.leave_single_player_case(0x16);
    let camp_birth_dur = orch.campaign_leave_back();

    assert!(
        (realm_open_dur - 1.000).abs() < 1e-4,
        "RealmSel open=1.000s"
    );
    assert!(
        (realm_close_dur - 0.667).abs() < 1e-4,
        "RealmSel close=0.667s"
    );
    assert!(
        (opt_open_dur - 1.000).abs() < 1e-4,
        "Options tab open=1.000s"
    );
    assert!(
        (opt_close_dur - 0.667).abs() < 1e-4,
        "Options tab close=0.667s"
    );
    assert!(
        (sp_015_dur - 0.667).abs() < 1e-4,
        "SP case0x15 MCP Death=0.667s"
    );
    assert!(
        (sp_016_dur - 0.666).abs() < 1e-4,
        "SP case0x16 SP Death=0.666s"
    );
    assert!(
        (camp_birth_dur - 0.667).abs() < 1e-4,
        "Campaign Back Birth=0.667s"
    );

    // 场景 A：SP(4) 选 Skirmish(5) + 真实 sp_016_dur (0.666s) 墙钟切屏。
    rt.mgr.switch_screen(4).expect("入 SP");
    rt.set_timer_media_duration(4, cases::SP_EXIT_CASE, sp_016_dur);
    rt.set_timer_clock(10.0);
    rt.dispatch_case(4, 0x03, 0); // +0x2c0 = 5
    rt.dispatch_case(4, 0x16, 0); // FUN_6f2c8d60 布防 0x1a @ 10.666
    assert_eq!(rt.mgr.current, Some(4));
    assert_eq!(rt.pump_case_timers(10.665), 0);
    assert_eq!(rt.mgr.current, Some(4), "未到 10.666s 不切屏");
    assert_eq!(rt.pump_case_timers(10.0 + f64::from(sp_016_dur)), 1);
    assert_eq!(rt.mgr.current, Some(5), "到期后精确切至 Skirmish(5)");

    // 场景 B：Options Tab 开 (1.000s, tag 0x11) 与 MainMenu RealmSel 关 (0.667s, tag 0xf)
    // 同刻布防，严格按各自真实媒体时长独立到期。
    assert!(rt.arm_case_timer(3, 0x11, 0x6f28_c790, opt_open_dur, 20.0));
    assert!(rt.arm_case_timer(2, 0x0f, 0x6f2a_f360, realm_close_dur, 20.0));
    assert_eq!(rt.pump_case_timers(20.666), 0);
    assert_eq!(rt.pump_case_timers(20.0 + f64::from(realm_close_dur)), 1);
    assert_eq!(rt.case_timers.len(), 1);
    assert_eq!(rt.case_timers[0].screen, 3);
    assert_eq!(rt.case_timers[0].tag, 0x11);
    assert_eq!(rt.pump_case_timers(20.0 + f64::from(opt_open_dur)), 1);
    assert!(rt.case_timers.is_empty());

    // 场景 C：Campaign(7) BackButton 两跳墙钟全链（0x13 +0.2s → 0x15 0.667s → SP 4）。
    rt.mgr.switch_screen(7).expect("入 Campaign");
    rt.set_timer_media_duration(7, 0x15, camp_birth_dur);
    rt.set_timer_clock(30.0);
    rt.dispatch_case(7, 0x00, 0); // BackButton → arm 0x13 (0.0 + 0.2 = 0.2s)
    assert_eq!(rt.mgr.current, Some(7));
    assert_eq!(rt.pump_case_timers(30.19), 0);
    assert_eq!(rt.pump_case_timers(30.0 + f64::from(0.2_f32)), 1);
    assert_eq!(
        rt.mgr.current,
        Some(7),
        "第一跳 0x13 拆卸支只布防 0x15 不直切"
    );
    let dl15 = 30.0 + f64::from(0.2_f32) + f64::from(camp_birth_dur);
    assert_eq!(rt.pump_case_timers(dl15 - 1e-4), 0);
    assert_eq!(rt.mgr.current, Some(7));
    assert_eq!(rt.pump_case_timers(dl15), 1);
    assert_eq!(rt.mgr.current, Some(4), "第二跳 0x15 到期切回 SP(4)");
}
