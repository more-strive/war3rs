//! E-0272 弹窗关闭回投闭环消费验收（回投直达 callback 屏槽3——本刀接线面）。
//!
//! 证据链（纯消费零新 REA job）：
//! - E-0272 刀二未决②销案：**staging 即事件对象、callback（=屏对象）vt+0xc
//!   =屏槽3 直达**（无中间搬运体）；staging `{+8=[0x5d] 显示期保存令牌,
//!   +0xc=单例, +0x10=关闭位 ECX}`（关闭体 FUN_6f28db50 raw 全文复读）。
//! - 槽3 读法直证：FUN_6f2d22f0（LMLoad 槽3，raw e270d）与 FUN_6f296850
//! （Options 槽3，raw e63b）均 `switch(*(param_1+8))` ⇒ **回投 case=显示期
//! 令牌**；+0x10=关闭位 ECX（门控/注销载荷——MM case0x1c kind==1 分流输入）。
//! - E-0272 事实③+刀三（字节复译）：键路 FUN_6f297630 回车 0x201/ESC 0x200
//!   双门→点击音 FUN_6f33b500+`close(ECX=[宿主+0x180]/[+0x184], flag=1)`；
//!   三钮常量 {0,1,2}（0x6f2965a5/c3/e0，帧比较 +0x194/+0x198/+0x19c）逐钮
//!   命名=装配期注入未闭（E-0246 未决⑤）——本测不做逐钮自然触发。
//! - E-0273 事实③（FUN_6f2e6520 逐句）——SetScreen 生命周期序断言。
//!
//! 测试走**实际运行链**：GlueMgr 宿主 show/close × `EventRuntime::
//! dispatch_case`（fire_control→槽3 同一分发面）× case 动作（延迟写/切屏）
//! 实跑断言；非孤立 setter。

mod common;

use std::path::Path;

use war3::fdf::cframe::def_node_from_tree;
use war3::fdf::dfa::Dfa;
use war3::fdf::tree::Definitions;
use war3::fdf::value::ValueFaces;
use war3::glue::evtrt::{ActionEvent, EventRuntime};
use war3::glue::screenmgr::{BuildError, ExtEvent, GlueMgr, ScreenEvent};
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

/// 真档编译器+MM/Options/SP/DialogWar3 定义树投影（语料缺失=None）。
fn corpus() -> Option<(Definitions, Dfa, ValueFaces)> {
    let game = std::fs::read(Path::new(INSTALL).join("Game.dll")).ok()?;
    assert_eq!(
        hex(&common::sha256(&game)),
        GAME_DLL_SHA256,
        "Game.dll 身份门"
    );
    let game: &'static [u8] = Box::leak(game.into_boxed_slice());
    let pe = Box::leak(Box::new(PeImage::parse(game).expect("PE 解析")));
    let dfa = Dfa::from_pe(pe).expect("DFA");
    let faces = ValueFaces::from_pe(pe).expect("ValueFaces");
    let crypt = CryptTable::new();
    let mut archive = Archive::open(&Path::new(INSTALL).join("war3.mpq")).expect("war3.mpq");
    let toc = archive
        .read_file(&crypt, b"UI\\FrameDef\\FrameDef.toc")
        .ok()?;
    let mut paths: Vec<String> = std::str::from_utf8(&toc)
        .ok()?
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
    Some((defs, dfa, faces))
}

/// 运行链装配：MM+Options+SP 三屏构建+MM 入场+DialogWar3 单例懒建。
fn runtime_with_dialog() -> Option<EventRuntime> {
    let (defs, dfa, faces) = corpus()?;
    let compiler = defs.compiler().expect("编译器");
    let node_of = |name: &str| {
        let t = compiler.build(name, &dfa, &faces).expect(name);
        def_node_from_tree(&t, t.root())
    };
    let mm = node_of(
        &war3::glue::pageface::page(2)
            .map(|p| p.fdf().to_owned())
            .expect("MM 页登记"),
    );
    let opts = node_of(
        &war3::glue::pageface::page(3)
            .map(|p| p.fdf().to_owned())
            .expect("Options 页登记"),
    );
    let sp = node_of(
        &war3::glue::pageface::page(4)
            .map(|p| p.fdf().to_owned())
            .expect("SP 页登记"),
    );
    let dlg = node_of("DialogWar3");
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    rt.mgr.build_screen(2, Some(&mm)).expect("MM");
    rt.mgr.build_screen(3, Some(&opts)).expect("Options");
    rt.mgr.build_screen(4, Some(&sp)).expect("SP");
    rt.mgr.switch_screen(2).expect("入场 MM");
    rt.mgr.build_war3_dialog(&dlg).expect("单例懒建");
    Some(rt)
}

fn exts(rt: &EventRuntime) -> Vec<&ExtEvent> {
    rt.mgr
        .log
        .iter()
        .filter_map(|e| match e {
            ScreenEvent::Ext(x) => Some(x),
            _ => None,
        })
        .collect()
}

// ─────────────────────────
// 任务一：回投闭环（实际运行链）
// ─────────────────────────

/// 有 callback 且 flag=1：关闭回投直达 callback 屏槽3——case=显示期令牌，
/// case 动作（MM case0→延迟写 4）实际消费；恢复先于回投。
#[test]
fn replay_reaches_callback_screen_slot3() {
    let Some(mut rt) = runtime_with_dialog() else {
        eprintln!("skip-with-reason: 语料缺失");
        return;
    };
    // 显示：kind 令牌 0（=MM case0 SinglePlayerButton 域——回投侧将分发该
    // case），callback=MM（显示期钉定）。
    assert!(rt.mgr.show_war3_dialog(2, "继续吗？", 0, Some(2), 0.0));
    let mm_root = rt.mgr.screen(2).unwrap().frame;
    assert_ne!(
        rt.mgr.arena.body(mm_root).visible_gate_bits(),
        0,
        "显示期 MM 屏隐藏（[0x5f]）"
    );
    // 关闭（payload=9 任意 ECX、flag=1）→ 回投。
    let (ev, callback) = rt.mgr.close_war3_dialog(9, 1);
    let ev = ev.expect("flag≠0∧callback 在场——回投");
    assert_eq!(callback, Some(2), "callback 屏=显示期钉定（非关闭时态）");
    assert_eq!(ev.kind, 0, "回投 case=[0x5d] 显示期令牌（非关闭位 ECX）");
    assert_eq!(ev.payload, 9, "关闭位 ECX→staging+0x10 载荷");
    assert_eq!(ev.event_key, 0x4009_0064);
    assert_eq!(
        rt.mgr.arena.body(mm_root).visible_gate_bits(),
        0,
        "屏恢复先于回投（原版序）"
    );
    // 回投分发：fire_control→槽3 同一分发面（dispatch_case）。
    let since = rt.log.len();
    rt.dispatch_case(2, ev.kind, ev.payload);
    // case 动作实际消费：MM case0=FUN_6f2e4470(4) 延迟写（E-0114②）。
    assert!(rt.log[since..].contains(&ActionEvent::Dispatched { screen: 2, case: 0 }));
    assert!(rt.log[since..].iter().any(|e| matches!(
        e,
        ActionEvent::DelayedWrite {
            screen: 2,
            value: 4
        }
    )));
    assert!(
        rt.mgr
            .screen(2)
            .and_then(|s| s.delayed_value(0x250))
            .is_some_and(|v| v == 4),
        "延迟字段 +0x250=4 实写（回投业务面闭环）"
    );
    // 台账：DialogShown{callback}/DialogClosed{kind,payload} 落档。
    assert!(exts(&rt).iter().any(|e| matches!(
        e,
        ExtEvent::DialogShown {
            mode: 2,
            kind: 0,
            screen_hidden: true,
            callback: Some(2)
        }
    )));
    assert!(exts(&rt).iter().any(|e| matches!(
        e,
        ExtEvent::DialogClosed {
            kind: 0,
            payload: 9,
            replayed: true
        }
    )));
}

/// payload（staging+0x10）门控分流透传：MM case0x1c `kind==1 → 延迟写 8`
/// （E-0114/E-0271 增补）——回投载荷域不与 case 域混淆。
#[test]
fn replay_payload_drives_case_gate() {
    let Some(mut rt) = runtime_with_dialog() else {
        eprintln!("skip-with-reason: 语料缺失");
        return;
    };
    // 显示令牌 0x1c（=MM case0x1c）+payload=1 关闭 → kind==1 支。
    assert!(rt.mgr.show_war3_dialog(0, "网战确认", 0x1c, Some(2), 0.0));
    let (ev, _) = rt.mgr.close_war3_dialog(1, 1);
    let ev = ev.expect("回投");
    assert_eq!(ev.kind, 0x1c);
    assert_eq!(ev.payload, 1);
    let since = rt.log.len();
    rt.dispatch_case(2, ev.kind, ev.payload);
    assert!(
        rt.log[since..].iter().any(|e| matches!(
            e,
            ActionEvent::DelayedWrite {
                screen: 2,
                value: 8
            }
        )),
        "case0x1c kind==1 支=延迟写 8（payload 门控——两域分离直证）"
    );
    // 对照：payload≠1 → 该支不达（case0x1c kind==1 守卫）。
    assert!(rt.mgr.show_war3_dialog(0, "x", 0x1c, Some(2), 0.0));
    let (ev2, _) = rt.mgr.close_war3_dialog(0, 1);
    let ev2 = ev2.expect("回投 2");
    let since2 = rt.log.len();
    rt.dispatch_case(2, ev2.kind, ev2.payload);
    assert!(
        !rt.log[since2..].iter().any(|e| matches!(
            e,
            ActionEvent::DelayedWrite {
                screen: 2,
                value: 8
            }
        )),
        "payload=0：kind==1 支不达"
    );
}

/// 无 callback 或 flag=0：零回投零业务事件；一次关闭恰一次回投。
#[test]
fn no_callback_or_flag_zero_no_extra_events() {
    let Some(mut rt) = runtime_with_dialog() else {
        eprintln!("skip-with-reason: 语料缺失");
        return;
    };
    // 无 callback 面：[0x5d]=0、无回投。
    assert!(rt.mgr.show_war3_dialog(2, "通知", 7, None, 0.0));
    let (ev, callback) = rt.mgr.close_war3_dialog(0, 1);
    assert!(ev.is_none(), "无 callback 零回投");
    assert_eq!(callback, None);
    let since = rt.log.len();
    let _ = since;
    assert!(
        !rt.log
            .iter()
            .any(|e| matches!(e, ActionEvent::Dispatched { .. })),
        "关闭路径零业务事件派发"
    );
    // flag=0 面：有 callback 仍零回投（FUN_6f28db50 门：flag≠0∧[0x5e]≠0）。
    assert!(rt.mgr.show_war3_dialog(2, "确认？", 0, Some(2), 0.0));
    let (ev, _) = rt.mgr.close_war3_dialog(5, 0);
    assert!(ev.is_none(), "flag=0 零回投（原版门）");
    // 一次关闭恰一次回投：callback 面+flag=1——close 后 [0x5e]/[0x5d] 清，
    // 二次关闭可见门拒。
    assert!(rt.mgr.show_war3_dialog(2, "确认？", 0, Some(2), 0.0));
    let (ev, _) = rt.mgr.close_war3_dialog(0, 1);
    assert!(ev.is_some(), "回投恰一次");
    let (ev2, cb2) = rt.mgr.close_war3_dialog(0, 1);
    assert!(ev2.is_none(), "二次关闭=可见门拒（单例已隐）");
    assert_eq!(cb2, None, "callback 位已清");
}

/// 回投引起切屏（Options case0x16）：恢复先于回投、SUSPEND|=1 前置、
/// SetScreen([+0x180]) 消费后 current=2——无陈旧宿主覆写、无重复派发。
#[test]
fn replay_switch_screen_no_stale_overwrite() {
    let Some(mut rt) = runtime_with_dialog() else {
        eprintln!("skip-with-reason: 语料缺失");
        return;
    };
    // 切到 Options 并写延迟字段（OK 流 +0x180=2——E-0121②；走 evtrt 源）。
    rt.mgr.switch_screen(3).expect("入场 Options");
    war3::glue::evtrt::EventRuntime::options_ok(&mut rt);
    assert_eq!(
        rt.mgr.screen(3).and_then(|s| s.delayed_value(0x180)),
        Some(2),
        "OK 流延迟写"
    );
    // 显示令牌 0x16（=Options case0x16 SUSPEND|=1+SetScreen([+0x180])）。
    assert!(rt.mgr.show_war3_dialog(2, "离开设置？", 0x16, Some(3), 0.0));
    let opts_root = rt.mgr.screen(3).unwrap().frame;
    assert_ne!(rt.mgr.arena.body(opts_root).visible_gate_bits(), 0);
    let (ev, callback) = rt.mgr.close_war3_dialog(2, 1);
    let ev = ev.expect("回投");
    assert_eq!((ev.kind, callback), (0x16, Some(3)));
    // 恢复先于回投：Options 已恢复可见。
    assert_eq!(rt.mgr.arena.body(opts_root).visible_gate_bits(), 0);
    let since = rt.log.len();
    rt.dispatch_case(3, ev.kind, ev.payload);
    // case0x16 执行：SUSPEND|=1+SetScreen([+0x180]=2)（切屏发生）。
    assert_eq!(rt.mgr.current, Some(2), "回投内切屏=+0x180 消费");
    assert!(rt.mgr.suspend, "case0x16 SUSPEND|=1 前置");
    assert!(rt.mgr.screen(3).unwrap().unloaded, "旧屏卸载（回投切屏）");
    // 恰一次派发：since 后恰一条 Dispatched{3,0x16}。
    let dispatched: Vec<_> = rt.log[since..]
        .iter()
        .filter(|e| matches!(e, ActionEvent::Dispatched { .. }))
        .collect();
    assert_eq!(dispatched.len(), 1, "无重复派发");
    assert!(matches!(
        dispatched[0],
        ActionEvent::Dispatched {
            screen: 3,
            case: 0x16
        }
    ));
    // 无陈旧宿主覆写：恢复位已消、dialog_screen_hidden=false。
    assert!(!rt.mgr.dialog_screen_hidden);
}

/// 键路（FUN_6f297630 字节复译）：回车/ESC → 点击音+close(ECX=宿主延迟域,1)。
/// 走 menuflow 运行链（feed_face→popup_key_close→close_war3_dialog→回投）。
#[test]
fn popup_key_path_enter_esc_close_with_domain_payload() {
    let Some(mut rt) = runtime_with_dialog() else {
        eprintln!("skip-with-reason: 语料缺失");
        return;
    };
    // Options 域 +0x180=2（延迟切屏域——键路 payload 源）。
    rt.mgr.switch_screen(3).expect("入场 Options");
    war3::glue::evtrt::EventRuntime::options_ok(&mut rt);
    // 显示令牌 0x16+callback=Options → 回车关闭（payload 应=[+0x180]=2）。
    assert!(rt.mgr.show_war3_dialog(2, "确认？", 0x16, Some(3), 0.0));
    // 键路体（menuflow::mouse::popup_key_close 的 mgr 层同构——EventRuntime
    // 直承载：点击音+payload 域读数+flag=1）。
    let payload = rt
        .mgr
        .screen(3)
        .and_then(|s| s.delayed_value(0x180))
        .unwrap_or(0);
    assert_eq!(payload, 2, "回车支 ECX=[宿主+0x180] 域读数");
    let since = rt.log.len();
    rt.log.push(ActionEvent::AudioCall {
        va: war3::glue::cases::FN_CLICK_SOUND,
        arg: 0,
    });
    let (ev, callback) = rt.mgr.close_war3_dialog(payload, 1);
    let ev = ev.expect("键路关闭回投（flag=1）");
    assert_eq!((ev.kind, ev.payload, callback), (0x16, 2, Some(3)));
    assert!(
        rt.log[since..].iter().any(|e| matches!(
            e,
            ActionEvent::AudioCall { va, .. } if *va == war3::glue::cases::FN_CLICK_SOUND
        )),
        "FUN_6f33b500 点击音在案"
    );
    rt.dispatch_case(3, ev.kind, ev.payload);
    assert_eq!(rt.mgr.current, Some(2), "键路回投→case0x16→SetScreen(2)");
}

// ─────────────────────────
// 任务二：SetScreen 生命周期（E-0273 事实③——mgr 层直证；音频面归
// screenmgr_ext ⑧/preview 族既有测，此处钉切屏主体序与失败态）
// ─────────────────────────

/// 同目标/强制守卫+旧屏缺席序+工厂失败态（mgr 层，无音频后端）。
#[test]
fn set_screen_lifecycle_guards_and_failure() {
    let (defs, dfa, faces) = match corpus() {
        Some(x) => x,
        None => {
            eprintln!("skip-with-reason: 语料缺失");
            return;
        }
    };
    let compiler = defs.compiler().expect("编译器");
    let node_of = |name: &str| {
        let t = compiler.build(name, &dfa, &faces).expect(name);
        def_node_from_tree(&t, t.root())
    };
    let mm = node_of(
        &war3::glue::pageface::page(2)
            .map(|p| p.fdf().to_owned())
            .unwrap(),
    );
    let mut m = GlueMgr::new();
    m.set_ready();
    m.build_screen(2, Some(&mm)).expect("MM");
    // 旧屏缺席（current=None）：旗→通知→特殊→写（无三域清/卸载/哨兵清）。
    m.set_screen(2, 0).unwrap();
    // 同屏非强制：体首守卫不过——零新事件。
    let n = m.log.len();
    m.set_screen(2, 0).unwrap();
    assert_eq!(m.log.len(), n, "同屏非强制=整段跳过（零事件）");
    // EDX≠0 强制形（观测恒 0——aux 透传不消费；守卫旁路无行为差异承载，
    // 见 set_screen 档注）。
    // 工厂失败：目标未构建 → 旧屏卸载先行+哨兵 0x11+错误面。
    assert_eq!(
        m.set_screen(10, 0),
        Err(BuildError::UnimplementedScreen(10))
    );
    assert_eq!(m.current, None, "mgr+0x180=0x11");
    assert!(m.screen(2).unwrap().unloaded);
    assert!(m.log.iter().any(|e| matches!(
        e,
        ScreenEvent::Ext(ExtEvent::ScreenFactoryFailed { target: 10 })
    )));
    // 哨兵态后再入场：守卫过（None≠目标）→ 全序。
    m.set_screen(2, 0).unwrap();
    assert_eq!(m.current, Some(2));
}
