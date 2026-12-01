//! E-0270/E-0271 消费刀集成测试：SP 定时器回投链、LAN 会话链最小模型、
//! LMLoad 八 case 表路由（2026-11-18 w19 写码窗）。
//!
//! 证据：E-0270（③ 布防站 case0x15/0x16 arm tag 0x1a、case0x14 arm 0x1b；
//! ② FUN_6f7c0480 布防原语）×E-0170（泵到期直调 obj 槽3 CKeyEvent{+8=tag}
//! ——tag 即 case 号）×E-0271（① MM case3 三段+失败投递 {5}→case0x15 kind=5；
//! ② FUN_6f2d8880 装载原语尾接）×E-0273⑥ D1（LMLoad 八 case 表+case1 延迟写
//! /case7 消费）×E-0063（CALLERS 0x6f2d23a1 行 [esi+0x178]）。
//!
//! 语料 `testdata/WarcraftIIIFrozenThrone`（动前核哈希：Game.dll
//! `e04d1716…`——与 p1_page_flow_state 同口径）。

mod common;

use common::sha256;
use std::path::Path;
use war3::fdf::cframe::{def_node_from_tree, FrameId};
use war3::fdf::dfa::Dfa;
use war3::fdf::tree::{Definitions, TreeCompiler};
use war3::fdf::value::ValueFaces;
use war3::glue::cases;
use war3::glue::evtrt::{ActionEvent, CaseTimer, EventRuntime};
use war3::glue::lansession;
use war3::glue::pageflow::{PageFlow, PagePhase};
use war3::glue::screenmgr as screenmanager;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::pe::PeImage;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn assert_hash(path: &str, expect: &str) -> Vec<u8> {
    let p = Path::new(INSTALL).join(path);
    assert!(p.exists(), "缺基准目标 {path}");
    let data = std::fs::read(&p).expect("读取失败");
    assert_eq!(hex(&sha256(&data)), expect, "{path} 哈希与登记不符");
    data
}

/// FDF 语料（war3.mpq TOC 63 项+三模板；与 p1_page_flow_state 同口径）。
fn corpus() -> (Dfa, ValueFaces, TreeCompiler) {
    let game = assert_hash("Game.dll", GAME_DLL_SHA256);
    let pe = PeImage::parse(&game).expect("Game.dll PE 解析");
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
    assert_eq!(paths.len(), 63, "E-0010 TOC identity");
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
    (dfa, faces, compiler)
}

/// 构建+注册一屏（FDF 通道；屏名取 builders 单一源）。
fn build_fdf_screen(
    rt: &mut EventRuntime,
    compiler: &TreeCompiler,
    dfa: &Dfa,
    faces: &ValueFaces,
    index: u8,
) -> FrameId {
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
    FrameId(root)
}

fn assert_clean(rt: &EventRuntime) -> PageFlow {
    let flow = PageFlow::of(rt);
    assert!(flow.clean(), "表外相位转换：{:?}", flow.violations);
    flow
}

fn has<T: PartialEq>(v: &[T], x: &T) -> bool {
    v.iter().any(|e| e == x)
}

// ─────────────────────────
// SP 定时器回投链（E-0270②③×E-0170）
// ─────────────────────────

/// 布防臂：case0x15/0x16→arm tag 0x1a（双站）；case0x14→arm 0x1b；重布防=
/// 拆旧替换（FUN_6f7c0420 形——同 (屏,tag) 不重复）；按 E-0270⑤ 消费指引注入真实媒体时长。
#[test]
fn sp_transition_cases_arm_timers() {
    let mut rt = EventRuntime::new();
    // E-0306 增补二真字节时长：MCP Death=0.667s（case0x15）、SP Death=0.666s（case0x16）、
    // SP Death Alternate=0.666s（case0x14）。
    rt.set_timer_media_duration(4, cases::SP_EXIT_CASE, 0.667);
    rt.set_timer_clock(0.0);
    rt.dispatch_case(4, 0x15, 0);
    assert!(
        has(
            &rt.log,
            &ActionEvent::TimerArmed {
                screen: 4,
                tag: 0x1a,
                site_va: cases::SP_ARM_015_HANDLER,
                armed_duration: 0.667,
                deadline: f64::from(0.667_f32),
            }
        ),
        "case0x15 布防 tag 0x1a（FUN_6f2c8e30 站，0.667s）"
    );
    rt.set_timer_media_duration(4, cases::SP_EXIT_CASE, 0.666);
    rt.set_timer_clock(0.2);
    rt.dispatch_case(4, 0x16, 0);
    let dl_16 = 0.2 + f64::from(0.666_f32);
    assert!(
        has(
            &rt.log,
            &ActionEvent::TimerArmed {
                screen: 4,
                tag: 0x1a,
                site_va: cases::SP_ARM_016_HANDLER,
                armed_duration: 0.666,
                deadline: dl_16,
            }
        ),
        "case0x16 同式布防 0x1a（FUN_6f2c8d60 站，0.666s）"
    );
    assert_eq!(
        rt.case_timers,
        vec![CaseTimer {
            screen: 4,
            tag: 0x1a,
            armed_duration: 0.666,
            deadline: dl_16,
        }],
        "同 (屏,tag) 重布防=拆旧替换非重复"
    );
    rt.set_timer_media_duration(4, 0x1b, 0.666);
    rt.dispatch_case(4, 0x14, 0);
    assert!(
        has(
            &rt.log,
            &ActionEvent::TimerArmed {
                screen: 4,
                tag: 0x1b,
                site_va: cases::SP_ARM_014_HANDLER,
                armed_duration: 0.666,
                deadline: dl_16,
            }
        ),
        "case0x14 退场侧布防 0x1b（屏重载，0.666s）"
    );
}

/// 布防站 VA 锚（E-0270③：0x6f2c8e30/0x6f2c8d60/0x6f2d94a0）。
#[test]
fn sp_arm_site_anchors_e0270() {
    assert_eq!(cases::SP_ARM_015_HANDLER, 0x6f2c_8e30);
    assert_eq!(cases::SP_ARM_016_HANDLER, 0x6f2c_8d60);
    assert_eq!(cases::SP_ARM_014_HANDLER, 0x6f2d_94a0);
}

/// 入场直达布防+墙钟到期回投（真档建屏面）：未写模式字段=FieldUnset 结构化
/// 跳过；写后推进墙钟至 deadline=SetScreen([+0x2c0]) 五模式屏自然进入。
#[test]
fn sp_entry_arm_pump_replay_and_skirmish_switch() {
    let (dfa, faces, compiler) = corpus();
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    build_fdf_screen(&mut rt, &compiler, &dfa, &faces, 4);
    build_fdf_screen(&mut rt, &compiler, &dfa, &faces, 5);
    rt.mgr.switch_screen(4).expect("入 SP");

    // 入场编排直达布防（E-0306 SP Death 0.666s @ t=1.0）。
    let dur: f32 = 0.666;
    let dl1 = 1.0 + f64::from(dur);
    assert!(rt.arm_single_player_entry(dur, 1.0));
    assert!(has(
        &rt.log,
        &ActionEvent::TimerArmed {
            screen: 4,
            tag: cases::SP_EXIT_CASE,
            site_va: cases::SP_ARM_016_HANDLER,
            armed_duration: dur,
            deadline: dl1,
        }
    ));

    // 未到期不触发；推进墙钟至 deadline 到期→case0x1a→字段未写=结构化跳过。
    assert_eq!(rt.pump_case_timers(1.5), 0);
    assert_eq!(rt.pump_case_timers(dl1), 1);
    assert!(has(
        &rt.log,
        &ActionEvent::TimerExpired {
            screen: 4,
            tag: 0x1a
        }
    ));
    assert!(has(
        &rt.log,
        &ActionEvent::Dispatched {
            screen: 4,
            case: 0x1a
        }
    ));
    assert!(
        rt.log.iter().any(|e| matches!(
            e,
            ActionEvent::Recorded { screen: 4, case: 0x1a, note, .. }
                if note.contains("模式字段 +0x2c0 未写")
        )),
        "字段未写=结构化跳过不猜初值"
    );
    assert_eq!(rt.mgr.current, Some(4), "未写不切屏");

    // 再布防（t=2.0）+点击 SkirmishButton（case3→+0x2c0=5）→推进墙钟至 deadline→切 5。
    let dl2 = 2.0 + f64::from(dur);
    assert!(rt.arm_single_player_entry(dur, 2.0));
    rt.dispatch_case(4, 0x03, 0);
    assert_eq!(rt.pump_case_timers(2.5), 0);
    assert_eq!(rt.mgr.current, Some(4), "未到期不切屏");
    assert_eq!(rt.pump_case_timers(dl2), 1);
    assert_eq!(
        rt.mgr.current,
        Some(5),
        "0x1a 到期→SetScreen([+0x2c0]=5) Skirmish"
    );
    assert!(has(
        &rt.log,
        &ActionEvent::ScreenSwitched {
            from: Some(4),
            to: 5
        }
    ));
    let flow = assert_clean(&rt);
    assert_eq!(flow.phase(4), PagePhase::Exited);
    assert_eq!(flow.phase(5), PagePhase::Active);
}

// ─────────────────────────
// LAN 会话链（E-0271①）
// ─────────────────────────

/// 失败支全链（真档建屏面）：case3→对话框栈 push（首入清离场旗 bit0）→
/// 会话生成（门=Failed）→投递 {5}→MM case0x15 kind=5→弹窗请求（0x100）→
/// case0x1a 弹一收口。
#[test]
fn lan_case3_failure_branch_replays_to_case15() {
    let (dfa, faces, compiler) = corpus();
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    build_fdf_screen(&mut rt, &compiler, &dfa, &faces, 2);
    rt.mgr.switch_screen(2).expect("入 MM");
    rt.mgr.leave_flag |= 1; // 预置位1（首入清位可观察）
    rt.mgr.suspend = true;
    rt.lan_gate = lansession::LanGate::Failed;

    rt.dispatch_case(2, 0x03, 0);
    assert!(
        has(
            &rt.log,
            &ActionEvent::DialogStackPushed {
                screen: 2,
                depth: 1,
                first_entry: true
            }
        ),
        "段① 对话框栈 push（+0x4c4 深度 1、首入）"
    );
    assert_eq!(rt.mgr.leave_flag & 1, 0, "首入清离场旗 bit0（已执行）");
    assert!(!rt.mgr.suspend, "位0 同步 suspend 镜像清");
    assert!(has(
        &rt.log,
        &ActionEvent::LanSessionGen { attached: false }
    ));
    assert!(
        has(
            &rt.log,
            &ActionEvent::NetEventDelivered {
                screen: 2,
                case: 0x15,
                kind: 5
            }
        ),
        "失败投递 {{5}}（FUN_6f2fda50(1,{{5}},1) 形）落 MM case0x15 kind=5"
    );
    assert!(
        has(
            &rt.log,
            &ActionEvent::Dispatched {
                screen: 2,
                case: 0x15
            }
        ),
        "kind 分发到位（kind=event+0x14）"
    );
    assert!(
        rt.mgr.log.iter().any(|e| matches!(
            e,
            war3::glue::screenmgr::ScreenEvent::Ext(
                war3::glue::screenmgr::ExtEvent::PopupRequested {
                    screen: 2,
                    case: Some(0x15),
                    buffer_size: Some(0x100),
                    ..
                }
            )
        )),
        "取串 0x100+FUN_6f29e8f0 回退=弹窗请求（popupface 站点）"
    );
    assert_eq!(rt.mgr.current, Some(2), "失败支不切屏");
    assert!(rt.lan_session.generated && rt.lan_session.default_name);

    // case0x1a 弹一（push 的对偶 +0x4c4--）；清空后再入=首入。
    rt.dispatch_case(2, 0x1a, 0);
    assert_eq!(
        rt.mgr.screen(2).map(|s| s.dialog_depth),
        Some(0),
        "弹一后深度归零"
    );
    let (_, again_first) = rt.mgr.push_main_menu_dialog_stack();
    assert!(again_first, "清空后再入=首入（清位只发生一次的判据）");
    let _ = rt.mgr.push_main_menu_dialog_stack();
    let (_, not_first) = rt.mgr.push_main_menu_dialog_stack();
    assert!(!not_first, "二入非首入");
    let flow = assert_clean(&rt);
    assert_eq!(flow.phase(2), PagePhase::Active);
}

/// 成功支（门=Attached）：挂接+下载回调对、零投递零 case0x15 分发；kind==1
/// 后继（case0x1c→延迟 8→LMJoin）沿既有臂（E-0114 表消费面复验）。
#[test]
fn lan_attached_branch_and_kind1_join_path() {
    let (dfa, faces, compiler) = corpus();
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    build_fdf_screen(&mut rt, &compiler, &dfa, &faces, 2);
    build_fdf_screen(&mut rt, &compiler, &dfa, &faces, 8);
    rt.mgr.switch_screen(2).expect("入 MM");
    rt.lan_gate = lansession::LanGate::Attached;
    rt.dispatch_case(2, 0x03, 0);
    assert!(has(&rt.log, &ActionEvent::LanSessionGen { attached: true }));
    assert!(
        !has(
            &rt.log,
            &ActionEvent::Dispatched {
                screen: 2,
                case: 0x15
            }
        ),
        "成功支无失败投递"
    );
    assert!(rt
        .lan_session
        .attached
        .is_some_and(|a| a.download_callbacks));

    // 网络事件后继：case0x1c kind==1 → 延迟写 8 → case0x19 消费 → LMJoin
    // （E-0271① 后继链/E-0114 表）。
    rt.dispatch_case(2, 0x1c, 1);
    assert!(has(
        &rt.log,
        &ActionEvent::DelayedWrite {
            screen: 2,
            value: 8
        }
    ));
    rt.dispatch_case(2, 0x19, 0);
    assert_eq!(rt.mgr.current, Some(8), "kind==1→延迟 8→LMJoin");
    assert_clean(&rt);
}

// ─────────────────────────
// LMLoad 八 case 路由（E-0273⑥ D1×E-0063 CALLERS）
// ─────────────────────────

/// case1 延迟写 +0x178=8→case7 消费切 LMJoin；case4 退场旗；handler 逐行
/// 同址（真档建屏面）。
#[test]
fn lm_load_case_routing_delayed_consume() {
    let (dfa, faces, compiler) = corpus();
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    build_fdf_screen(&mut rt, &compiler, &dfa, &faces, 8);
    build_fdf_screen(&mut rt, &compiler, &dfa, &faces, 10);
    rt.mgr.switch_screen(8).expect("入 LMJoin");
    rt.mgr.switch_screen(10).expect("入 LMLoad");

    // case1=FUN_6f2e4410(8)：延迟写 +0x178=8。
    rt.mgr.route_case(10, 1).expect("case1 路由");
    assert_eq!(
        rt.mgr
            .screen(10)
            .and_then(|s| s.delayed_value(cases::LM_LOAD_DELAYED_FIELD)),
        Some(8),
        "延迟字段 +0x178=8 已写"
    );
    assert!(
        rt.mgr.log.iter().any(|e| matches!(
            e,
            war3::glue::screenmgr::ScreenEvent::DelayedWrite {
                screen: 10,
                field: 0x178,
                value: 8,
                ..
            }
        )),
        "DelayedWrite 事件在案"
    );
    assert_eq!(rt.mgr.current, Some(10), "case1 不即切（延迟族）");

    // case4：退场旗 |=1（inline）。
    rt.mgr.leave_flag = 0;
    rt.mgr.route_case(10, 4).expect("case4 路由");
    assert_eq!(rt.mgr.leave_flag & 1, 1, "case4 离场旗 bit0 置位");

    // case7：离场旗 |=1 + SetScreen([esi+0x178])=8 → 切 LMJoin。
    rt.mgr.route_case(10, 7).expect("case7 路由");
    assert_eq!(rt.mgr.current, Some(8), "case7 消费 +0x178→切 LMJoin");
    assert!(
        rt.mgr.log.iter().any(|e| matches!(
            e,
            war3::glue::screenmgr::ScreenEvent::CurrentScreenSet { index: 8 }
        )),
        "当前屏写 8 在案"
    );
    let flow = assert_clean(&rt);
    assert_eq!(flow.phase(10), PagePhase::Exited);
    assert_eq!(flow.phase(8), PagePhase::Active);
}

/// case7 字段未写分支：ExitSwitchUnconsumed 结构化跳过（不猜初值）。
#[test]
fn lm_load_case7_unset_field_structured_skip() {
    let (dfa, faces, compiler) = corpus();
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    build_fdf_screen(&mut rt, &compiler, &dfa, &faces, 10);
    rt.mgr.switch_screen(10).expect("入 LMLoad");
    rt.mgr.route_case(10, 7).expect("case7 路由（未写分支）");
    assert_eq!(rt.mgr.current, Some(10), "字段未写不切屏");
    assert!(
        rt.mgr.log.iter().any(|e| matches!(
            e,
            war3::glue::screenmgr::ScreenEvent::Ext(
                war3::glue::screenmgr::ExtEvent::ExitSwitchUnconsumed {
                    screen: 10,
                    code: 7,
                    arg_field: 0x178
                }
            )
        )),
        "ExitSwitchUnconsumed 结构化行在案"
    );
    assert_clean(&rt);
}

/// 屏域联动：LMLoad 入支持域/路由域，批次算术闭合；槽21 N 表互证。
#[test]
fn lm_load_domain_arithmetic() {
    assert!(screenmanager::SUPPORTED_SCREENS.contains(&10));
    assert!(!screenmanager::UNSUPPORTED_SCREENS.contains(&10));
    assert!(screenmanager::ROUTE_SCREENS.contains(&10));
    assert_eq!(screenmanager::SUPPORTED_SCREENS.len(), 16);
    assert_eq!(screenmanager::UNSUPPORTED_SCREENS.len(), 8);
    assert_eq!(
        screenmanager::SUPPORTED_SCREENS.len(),
        screenmanager::FIRST_BATCH.len()
            + screenmanager::EXTENDED_BATCH.len()
            + screenmanager::LOADING_BATCH.len()
            + screenmanager::BNET_MAIN_BATCH.len()
            + screenmanager::LM_LOAD_BATCH.len()
    );
    assert!(war3::glue::overrides::CANCEL_TARGETS.contains(&(10, 8)));
}

/// 装载路常量（E-0271②③④）：FUN_6f2d8880 尾接同会话生成尾；CLoading 槽3
/// 三分支；投递原语族。
#[test]
fn loading_path_constants_e0271() {
    assert_eq!(lansession::FN_GENERIC_LOAD, 0x6f2d_8880);
    assert_eq!(lansession::FN_LAN_SESSION_GEN, 0x6f30_e610);
    assert_eq!(lansession::FN_NET_DELIVERY, 0x6f2f_da50);
    assert_eq!(lansession::FN_NET_QUEUE, 0x6f30_ba60);
    assert_eq!(lansession::FN_DIALOG_STACK_PUSH, 0x6f2b_3110);
    assert_eq!(lansession::DOWNLOAD_CALLBACK_PATH, "Maps\\Download\\");
    assert_eq!(lansession::DOWNLOAD_CALLBACKS, [0x6f30_eae0, 0x6f30_eb00]);
    assert_eq!(lansession::LOADING_DISPATCH, 0x6f2d_1f00);
    assert_eq!(lansession::SESSION_ATTACH_FIELDS, [0x2288, 0x228c, 0x2264]);
}
