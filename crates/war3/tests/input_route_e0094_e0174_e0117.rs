//! 输入环 → 四去向路由验收（P1 窗口与输入刀面，2026-11-16；纯消费零新取证）。
//!
//! 覆盖目标链（用户面）：
//! 1. **winit 窗口生命周期事件入环**（`WinitInputHost`）→ 页面相位排空
//!    （`drain_page`）→ TAB 焦点迁移；
//! 2. **Enter/Space press→release→click** 经路由层投递 → 槽7 激活 → 屏槽3
//!    case → 延迟切屏字段（E-0094④/E-0101④/E-0108④）；
//! 3. **ESC**：键码门单一源 `0x1B→0x200`（E-0174 D7）→ 槽21 逐屏分档
//!    （E-0167⑥）——不造 VK 映射表；
//! 4. **焦点迁移**：WM_ACTIVATE/WM_ACTIVATEAPP/WM_CAPTURECHANGED 三写方落到
//!    引擎输入状态（E-0174 D7）；
//! 5. **窗口关闭 → 离场链三段 → 回主菜单**（E-0177/E-0126/E-0213 面②）+
//!    重复关闭结构化拒绝；
//! 6. **会话相位**：TAB/ESC 注记、Space 命令对落会话（E-0094④/E-0213）；
//! 7. **窗口记录后端等价对拍**：`engine_input_wndproc` 记录环 →
//!    `normalize_ring`/`ring_key` ↔ winit 宿主构造器——两通道同归类同去向。
//!
//! 边界（勿越）：相位由调用方显式给（U-PHASE）；重复键/ESC 边沿侧未证
//! （U-REPEAT-*/U-ESC-EDGE）只断言注记形状；鼠标族无命令面（E-0101⑥）。
//! 语料门：war3.mpq 缺失即 panic（离场链测试必在）。

use std::path::{Path, PathBuf};

use war3::fdf::cframe::{DefNode, FrameId};
use war3::game_input::route::{
    apply_exit, apply_focus, FocusEffect, InputRouter, RouteContext, RouteRecord, RouteReject,
    Routed, EXIT_CHAIN_STAGES,
};
use war3::game_input::source::{
    host_close, host_focus, host_mouse_button, host_mouse_move, host_wheel, normalize_ring,
    ring_key, HostMouseButton, InputOrigin, NormalizedInput, WinitKeyInput,
};
use war3::game_input::winit_host::WinitInputHost;
use war3::game_input::{class_of_normalized, winit_key, GameInputPump, InputClass, KeyKind};
use war3::game_session::{self, CommandResult, LoadPolicy};
use war3::glue::cases;
use war3::glue::ctrlrt::{self, domain_a};
use war3::glue::evtrt::{
    ActivateGate, EscStatus, EventRuntime, KbdNavEvent, KbdNavInput, SiblingRow, ESC_KEY_CODE,
};
use war3::input_ring::InputRing;
use war3::mpq::{Archive, CryptTable};
use war3::window::input_wndproc::{engine_input_wndproc, EngineInputState, EngineWndprocIo};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 干净激活门（type=10 ∈ 激活路 {6,10,0x10,0x14}；E-0094④）。
const GATE_OPEN: ActivateGate = ActivateGate {
    flags: 0,
    obj_type: 10,
};
/// 分发器拦（flags 0x40）。
const GATE_BLOCKED: ActivateGate = ActivateGate {
    flags: 0x40,
    obj_type: 10,
};

fn vk_tab() -> u32 {
    0x09
}
fn vk_return() -> u32 {
    0x0D
}
fn vk_space() -> u32 {
    war3::glue::evtrt::VK_SPACE
}
fn vk_escape() -> u32 {
    0x1B
}

fn key_entry(vk: u32, kind: KeyKind) -> war3::input_ring::RingEntry {
    war3::input_ring::RingEntry {
        origin: InputOrigin::Host,
        normalized: NormalizedInput::Key {
            vk,
            kind,
            repeat: 0,
            engine_code: None,
        },
    }
}

// ---------------------------------------------------------------------------
// 屏装置（MainMenu 2 / Options 3；与 ctrlrt_kbdnav_e0094 同形）
// ---------------------------------------------------------------------------

fn text_btn(name: &str) -> DefNode {
    DefNode {
        fdf_kind: Some("GLUETEXTBUTTON".to_string()),
        tree_id: None,
        name: Some(name.to_string()),
        children: vec![],
    }
}

fn mm_defs() -> DefNode {
    DefNode {
        fdf_kind: None,
        tree_id: None,
        name: None,
        children: vec![
            text_btn("SinglePlayerButton"),
            text_btn("BattleNetButton"),
            text_btn("OptionsButton"),
        ],
    }
}

struct Ctx {
    rt: EventRuntime,
    ids: Vec<(String, u32)>,
}

fn boot(screen: u8, defs: &DefNode) -> Ctx {
    let mut rt = EventRuntime::new();
    rt.mgr.set_ready();
    let frame = rt.mgr.build_screen(screen, Some(defs)).expect("屏构建");
    rt.register_screen(screen, FrameId(frame)).expect("装载");
    let ids = rt.screens[screen as usize]
        .as_ref()
        .unwrap()
        .control_set
        .iter()
        .map(|n| (n.name.clone(), n.frame.0))
        .collect();
    Ctx { rt, ids }
}

fn id_of(ctx: &Ctx, name: &str) -> u32 {
    ctx.ids
        .iter()
        .find(|(n, _)| n == name)
        .unwrap_or_else(|| panic!("控件 {name} 不在注册集"))
        .1
}

fn focus_on(rt: &mut EventRuntime, frame: u32) {
    for s in rt.screens.iter_mut().flatten() {
        for node in s.control_set.iter_mut() {
            if let Some(c) = node.control.as_mut() {
                ctrlrt::slot67_focus(c, if node.frame.0 == frame { 1 } else { 0 });
            }
        }
    }
}

fn focused_ids(rt: &EventRuntime, screen: u8) -> Vec<u32> {
    rt.screens[screen as usize]
        .as_ref()
        .unwrap()
        .control_set
        .iter()
        .filter(|n| {
            n.control
                .as_ref()
                .is_some_and(|c| c.state.test_a(domain_a::FOCUS))
        })
        .map(|n| n.frame.0)
        .collect()
}

fn nav_input(ctx: &Ctx) -> KbdNavInput {
    KbdNavInput {
        mgr_hwnd: 77,
        foreground_hwnd: 77,
        ctrl_down: false,
        shift_down: false,
        alt_down: false,
        table_gate_open: true,
        rows: [
            ("SinglePlayerButton", 0, 1001u32),
            ("BattleNetButton", 1, 1002),
            ("OptionsButton", 2, 1003),
        ]
        .iter()
        .map(|(n, o, h)| SiblingRow {
            control: id_of(ctx, n),
            order: *o,
            enabled: true,
            visible: true,
            child_hwnd: *h,
        })
        .collect(),
        list: None,
    }
}

// ---------------------------------------------------------------------------
// ① winit 事件 → 环 → 页相位排空 → TAB 焦点迁移
// ---------------------------------------------------------------------------

#[test]
fn winit_tab_press_migrates_focus_through_ring() {
    use winit::event::ElementState;
    use winit::keyboard::{KeyCode, PhysicalKey};

    let mut ctx = boot(2, &mm_defs());
    let sp = id_of(&ctx, "SinglePlayerButton");
    let bn = id_of(&ctx, "BattleNetButton");
    focus_on(&mut ctx.rt, sp);

    let mut host = WinitInputHost::new();
    host.on_key(
        PhysicalKey::Code(KeyCode::Tab),
        ElementState::Pressed,
        false,
    );
    assert_eq!(host.pending_len(), 1, "winit 键事件已入环");

    let nav = nav_input(&ctx);
    let route_ctx = RouteContext::page(GATE_OPEN, &nav);
    let mut router = InputRouter::new();
    let drained = host.drain_page(&mut router, &mut ctx.rt, 2, &route_ctx);
    assert_eq!(host.pending_len(), 0, "页面相位排空后环空（frame() 互斥）");
    assert_eq!(drained.len(), 1);
    let (rec, events) = &drained[0];
    assert_eq!(rec.origin, InputOrigin::Winit);
    assert_eq!(
        rec.class,
        InputClass::Key {
            vk: vk_tab(),
            kind: KeyKind::Press,
            engine_routed: true,
        }
    );
    assert_eq!(rec.routed, Routed::PageFocusStep);
    // 焦点迁移：SP → BN（兄弟序前向），域位终态单焦点。
    assert!(events.contains(&KbdNavEvent::FocusTransfer {
        control: sp,
        set: false
    }));
    assert!(events.contains(&KbdNavEvent::FocusTransfer {
        control: bn,
        set: true
    }));
    assert_eq!(focused_ids(&ctx.rt, 2), vec![bn]);

    // 释放键：无步进（TAB 语义在 KEYDOWN 侧），不重复迁移。
    host.on_key(
        PhysicalKey::Code(KeyCode::Tab),
        ElementState::Released,
        false,
    );
    let drained = host.drain_page(&mut router, &mut ctx.rt, 2, &route_ctx);
    assert!(matches!(drained[0].0.routed, Routed::Noted { note } if note.contains("TAB 释放")));
    assert!(drained[0].1.is_empty());
    assert_eq!(focused_ids(&ctx.rt, 2), vec![bn]);
}

/// TAB 无宿主读数=结构化拒绝（不静默）。
#[test]
fn tab_without_nav_readings_rejected() {
    let mut ctx = boot(2, &mm_defs());
    let ctx_route = RouteContext::page_without_nav(GATE_OPEN);
    let mut router = InputRouter::new();
    let rec = router.route(key_entry(vk_tab(), KeyKind::Press), &ctx_route);
    assert_eq!(
        rec.routed,
        Routed::Rejected(RouteReject::TabReadingsMissing)
    );
    assert!(war3::game_input::apply_page(&mut ctx.rt, 2, &rec, &ctx_route).is_empty());
}

// ---------------------------------------------------------------------------
// ② Enter 激活链（press→release→click）→ 槽7 → 槽3 case → 延迟切屏
// ---------------------------------------------------------------------------

#[test]
fn enter_press_release_activates_case_through_router() {
    let mut ctx = boot(2, &mm_defs());
    let sp = id_of(&ctx, "SinglePlayerButton");
    focus_on(&mut ctx.rt, sp);
    let nav = nav_input(&ctx);
    let route_ctx = RouteContext::page(GATE_OPEN, &nav);
    let mut router = InputRouter::new();

    // 按下：只登记（无动作）。
    let down = router.route(key_entry(vk_return(), KeyKind::Press), &route_ctx);
    assert_eq!(
        down.routed,
        Routed::Staged {
            face: war3::glue::evtrt::KeyFace::Return
        }
    );
    assert_eq!(router.down_state(), [true, false]);
    assert!(war3::game_input::apply_page(&mut ctx.rt, 2, &down, &route_ctx).is_empty());

    // 按住期重复：不构成新激活（U-REPEAT-ACT 注记）。
    let rep = router.route(key_entry(vk_return(), KeyKind::Repeat), &route_ctx);
    assert!(matches!(rep.routed, Routed::Noted { note } if note.contains("U-REPEAT-ACT")));

    // 释放：投递激活链（槽7 双侧通知 + press→release→click + fire→槽3）。
    let up = router.route(key_entry(vk_return(), KeyKind::Release), &route_ctx);
    assert_eq!(
        up.routed,
        Routed::PageActivate {
            face: war3::glue::evtrt::KeyFace::Return
        }
    );
    assert_eq!(router.down_state(), [false, false]);
    let events = war3::game_input::apply_page(&mut ctx.rt, 2, &up, &route_ctx);
    assert!(ctx.rt.log.iter().any(|e| matches!(
        e,
        war3::glue::evtrt::ActionEvent::Activated(
            war3::glue::evtchain::ActivationCall::GlobalSwitch { control }
        ) if *control == sp
    )));
    assert!(events.contains(&KbdNavEvent::Dispatched { screen: 2, case: 0 }));
    assert!(ctx.rt.log.iter().any(|e| matches!(
        e,
        war3::glue::evtrt::ActionEvent::DelayedWrite {
            screen: 2,
            value: 4
        }
    )));

    // 链断裂：二次释放无按下 → 结构化拒绝（不重放激活）。
    let broken = router.route(key_entry(vk_return(), KeyKind::Release), &route_ctx);
    assert_eq!(
        broken.routed,
        Routed::Rejected(RouteReject::ReleaseWithoutPress(
            war3::glue::evtrt::KeyFace::Return
        ))
    );
}

/// 激活门拦：门读数不改变路由判定（门在 `EventRuntime` 内执行），投递面
/// 如实产 `ActivateBlocked` 且零 case 分发（E-0094④ flags 0x40）。
#[test]
fn blocked_gate_still_routes_but_delivery_blocks() {
    let mut ctx = boot(2, &mm_defs());
    let sp = id_of(&ctx, "SinglePlayerButton");
    focus_on(&mut ctx.rt, sp);
    let nav = nav_input(&ctx);
    let route_ctx = RouteContext::page(GATE_BLOCKED, &nav);
    let mut router = InputRouter::new();
    router.route(key_entry(vk_return(), KeyKind::Press), &route_ctx);
    let up = router.route(key_entry(vk_return(), KeyKind::Release), &route_ctx);
    assert_eq!(
        up.routed,
        Routed::PageActivate {
            face: war3::glue::evtrt::KeyFace::Return
        }
    );
    let events = war3::game_input::apply_page(&mut ctx.rt, 2, &up, &route_ctx);
    assert!(matches!(
        events.first(),
        Some(KbdNavEvent::ActivateBlocked { reason, .. }) if reason.contains("0x40")
    ));
    assert!(!events
        .iter()
        .any(|e| matches!(e, KbdNavEvent::Dispatched { .. })));
}

// ---------------------------------------------------------------------------
// ③ ESC：键码门 → 0x200 → 槽21
// ---------------------------------------------------------------------------

#[test]
fn escape_vk_routes_through_key_gate_to_slot21() {
    let mut ctx = boot(
        3,
        &DefNode {
            fdf_kind: None,
            tree_id: None,
            name: None,
            children: vec![
                text_btn("GameplayButton"),
                text_btn("VideoButton"),
                text_btn("OKButton"),
                text_btn("CancelButton"),
            ],
        },
    );
    // ESC 面不消费 TAB 读数（`escape_key` 只收键码域与槽21 分流态）。
    let route_ctx = RouteContext::page_without_nav(GATE_OPEN);
    let mut router = InputRouter::new();

    let rec = router.route(key_entry(vk_escape(), KeyKind::Press), &route_ctx);
    assert_eq!(
        rec.routed,
        Routed::PageEscape {
            key_code: ESC_KEY_CODE
        },
        "ESC 键码域=键码门输出（E-0174 D7 0x1B→0x200），非另造映射"
    );
    let events = war3::game_input::apply_page(&mut ctx.rt, 3, &rec, &route_ctx);
    assert!(events.contains(&KbdNavEvent::EscRouted {
        screen: 3,
        handler_va: cases::SLOT21_OPTIONS_MENU,
        status: EscStatus::Executed,
    }));
    // 释放/重复=注记（U-ESC-EDGE）。
    let rel = router.route(key_entry(vk_escape(), KeyKind::Release), &route_ctx);
    assert!(matches!(rel.routed, Routed::Noted { note } if note.contains("U-ESC-EDGE")));
    // 非 ESC 键面绝不产 Esc 路由。
    let letter = router.route(key_entry(0x41, KeyKind::Press), &route_ctx);
    assert!(matches!(letter.routed, Routed::Noted { .. }));
}

// ---------------------------------------------------------------------------
// ④ 焦点迁移 → 引擎输入状态三写方（E-0174 D7）
// ---------------------------------------------------------------------------

#[test]
fn focus_migration_writes_engine_state() {
    let mut st = EngineInputState {
        button_mask: 0x1f,
        idle_gate: 1,
        ..Default::default()
    };
    let ctx = RouteContext::session(GATE_OPEN);
    let mut router = InputRouter::new();

    // 失焦对：WM_ACTIVATE（掩码清零）+ WM_ACTIVATEAPP（空闲门=0）。
    for norm in host_focus(false) {
        let rec = router.route(
            war3::input_ring::RingEntry {
                origin: InputOrigin::Winit,
                normalized: norm,
            },
            &ctx,
        );
        match rec.routed {
            Routed::Focus(effect) => {
                assert!(!apply_focus(&mut st, effect).is_empty());
            }
            other => panic!("焦点族应投效果面：{other:?}"),
        }
    }
    assert_eq!(st.button_mask, 0);
    assert_eq!(st.idle_gate, 0, "WM_ACTIVATEAPP 写空闲门");

    // 得焦：空闲门回 1。
    for norm in host_focus(true) {
        if let Routed::Focus(effect) = router
            .route(
                war3::input_ring::RingEntry {
                    origin: InputOrigin::Winit,
                    normalized: norm,
                },
                &ctx,
            )
            .routed
        {
            apply_focus(&mut st, effect);
        }
    }
    assert_eq!(st.idle_gate, 1);

    // 捕获丢失（守卫==0 路）→ 掩码清。
    st.button_mask = 0x0f;
    let rec = router.route(
        war3::input_ring::RingEntry {
            origin: InputOrigin::Winit,
            normalized: NormalizedInput::CaptureLost { x: 5, y: 6 },
        },
        &ctx,
    );
    assert_eq!(rec.routed, Routed::Focus(FocusEffect::CaptureMaskClear));
    apply_focus(&mut st, FocusEffect::CaptureMaskClear);
    assert_eq!(st.button_mask, 0);

    // 鼠标/滚轮族：无命令面（E-0101⑥ 单一源文案）。
    for norm in [
        host_mouse_button(HostMouseButton::Left, true, 1, 2),
        host_mouse_move(10, 20),
        host_wheel(3, 120),
    ] {
        let class = class_of_normalized(&norm);
        assert!(matches!(class, InputClass::Mouse | InputClass::Wheel));
        let rec = router.route(
            war3::input_ring::RingEntry {
                origin: InputOrigin::Winit,
                normalized: norm,
            },
            &ctx,
        );
        assert!(
            matches!(rec.routed, Routed::Noted { note } if !note.is_empty()),
            "鼠标族零伪造命令：{:?}",
            rec.routed
        );
    }
}

// ---------------------------------------------------------------------------
// ⑤ 窗口记录后端等价对拍（E-0174 D7 环 → 归一化 ↔ winit 宿主构造器）
// ---------------------------------------------------------------------------

/// 记录 IO（OS 读数注入；环压入面只读断言用）。
#[derive(Default)]
struct RecIo {
    sink: usize,
}

impl EngineWndprocIo for RecIo {
    fn get_cursor_pos(&mut self) -> (i32, i32) {
        (0, 0)
    }
    fn screen_to_client(&mut self, _hwnd: u32, x: i32, y: i32) -> (i32, i32) {
        (x, y)
    }
    fn set_cursor_pos(&mut self, _x: i32, _y: i32) {}
    fn set_capture(&mut self, _hwnd: u32) {}
    fn release_capture(&mut self) {}
    fn focus_window_rect(&mut self) -> (i32, i32, i32, i32) {
        (0, 0, 1600, 1200)
    }
    fn get_acp(&mut self) -> u32 {
        1252
    }
    fn modifier_probe(&mut self) -> bool {
        false
    }
    fn input_sink(&mut self, _wparam: u32, _lparam: u32) -> u32 {
        self.sink += 1;
        0
    }
    fn def_window_proc(&mut self, _hwnd: u32, _msg: u32, _wparam: u32, _lparam: u32) -> u32 {
        0
    }
}

#[test]
fn recording_backend_matches_host_route() {
    let mut io = RecIo::default();
    let mut st = EngineInputState::default();
    // 引擎输入回调（E-0174 D7）：Space 按下/释放 → 环形记录。
    for (msg, lparam) in [(0x0100u32, 0u32), (0x0101, 0u32)] {
        let _ = engine_input_wndproc(&mut io, &mut st, 0x1234, msg, vk_space(), lparam);
    }
    let mut ring_records = Vec::new();
    while let Some(rec) = st.ring.pop() {
        ring_records.push(rec);
    }
    assert_eq!(ring_records.len(), 2, "键盘四消息各有入队形态（D7）");

    let nav_none = KbdNavInput::default();
    let page_ctx = RouteContext::page(GATE_OPEN, &nav_none);
    for (i, rec) in ring_records.iter().enumerate() {
        let from_ring = ring_key(vk_space(), rec);
        let from_norm = normalize_ring(rec);
        // 环归一化面 vs 宿主构造器面：逐字段相等（VK 由宿主二次供给）。
        let host = winit_key(WinitKeyInput {
            vk: vk_space(),
            pressed: i == 0,
            repeat: false,
        });
        assert_eq!(from_ring, host, "第 {i} 条：环域键事件 ≠ 宿主域键事件");
        assert_eq!(
            class_of_normalized(&from_norm),
            InputClass::Key {
                vk: 0,
                kind: if i == 0 {
                    KeyKind::Press
                } else {
                    KeyKind::Release
                },
                engine_routed: false, // 环记录无 VK（vk=0 占位）
            }
        );
        // 路由去向等价：两通道同键面同去向。
        let mut a = InputRouter::new();
        let mut b = InputRouter::new();
        if i == 0 {
            assert_eq!(
                a.route(
                    war3::input_ring::RingEntry {
                        origin: InputOrigin::Win32Ring,
                        normalized: from_ring
                    },
                    &page_ctx
                )
                .routed,
                b.route(
                    war3::input_ring::RingEntry {
                        origin: InputOrigin::Winit,
                        normalized: host
                    },
                    &page_ctx
                )
                .routed
            );
        }
    }
}

// ---------------------------------------------------------------------------
// ⑥ 会话相位：命令对 + 关闭→离场链三段（真档 Booty Bay）
// ---------------------------------------------------------------------------

fn booty_session(tag: &str) -> game_session::GameSession {
    let src = Path::new(CORPUS).join("war3.mpq");
    assert!(src.exists(), "缺基准语料 war3.mpq");
    let mut archive = Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp: PathBuf = std::env::temp_dir().join(format!("input_route_e0_booty_{tag}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    match game_session::LoadSession::new(tmp, LoadPolicy::default()).run() {
        game_session::StartOutcome::Started(s) => s,
        other => panic!("Booty Bay 起会话失败：{other:?}"),
    }
}

#[test]
fn session_phase_pause_pair_and_exit_chain() {
    let mut session = booty_session("route");
    let ctx = RouteContext::session(GATE_OPEN);
    let mut router = InputRouter::new();

    // 会话相位：TAB/ESC 无命令面（注记），Space 对=会话键。
    let tab = router.route(key_entry(vk_tab(), KeyKind::Press), &ctx);
    assert!(matches!(tab.routed, Routed::Noted { note } if note.contains("会话相位无命令面")));
    let esc = router.route(key_entry(vk_escape(), KeyKind::Press), &ctx);
    assert!(matches!(esc.routed, Routed::Noted { note } if note.contains("会话相位无会话命令")));

    let mut pump = GameInputPump::new();
    let mut submitted = Vec::new();
    for kind in [KeyKind::Press, KeyKind::Release] {
        let rec = router.route(key_entry(vk_space(), kind), &ctx);
        assert_eq!(
            rec.routed,
            Routed::SessionKey {
                vk: vk_space(),
                kind
            }
        );
        // 投递=既有折叠面（单一源）：SourcedInput::from_normalized → 泵。
        let src = war3::game_input::SourcedInput::from_normalized(
            InputOrigin::Winit,
            NormalizedInput::Key {
                vk: vk_space(),
                kind,
                repeat: 0,
                engine_code: None,
            },
            ctx.gate,
        );
        submitted.push(pump.feed(&mut session, src.event));
    }
    match &submitted[1].outcome {
        war3::game_input::Outcome::ToggleSubmitted {
            direction, result, ..
        } => {
            assert_eq!(*direction, war3::game_input::ToggleDirection::Pause);
            assert!(matches!(result, CommandResult::Emitted(_)));
        }
        other => panic!("Space 释放应提交暂停命令：{other:?}"),
    }
    assert!(session.lifecycle().paused());

    // 窗口关闭 → 离场链三段（Ending→ScoreScreen→BackToGlue）。
    let close = router.route(
        war3::input_ring::RingEntry {
            origin: InputOrigin::Winit,
            normalized: host_close(),
        },
        &ctx,
    );
    assert_eq!(close.routed, Routed::Exit { sys: false });
    let exit = apply_exit(&mut session, &close).expect("关闭记录应有离场投递");
    match &exit.result {
        CommandResult::Exited(phases) => {
            assert_eq!(phases.len(), 3, "离场链三段原子序");
            assert_eq!(
                *phases.last().unwrap(),
                war3::glue::ingame::Phase::BackToGlue
            );
        }
        other => panic!("离场链应完成：{other:?}"),
    }
    assert_eq!(EXIT_CHAIN_STAGES.len(), 3);
    assert!(exit.summary().contains("BackToGlue"));

    // 重复关闭：每会话一次的离场链 → 结构化拒绝（不重复走段）。
    let again = router.route(
        war3::input_ring::RingEntry {
            origin: InputOrigin::Host,
            normalized: host_close(),
        },
        &ctx,
    );
    let second = apply_exit(&mut session, &again).expect("仍应投递（结构化拒绝）");
    assert!(
        matches!(&second.result, CommandResult::Rejected(reason) if reason.contains("已退出")),
        "重复关闭应拒：{:?}",
        second.result
    );
}

/// SC_CLOSE（WM_SYSCOMMAND）与 WM_CLOSE 同归离场去向（`sys` 区分；U-CLOSE-SYS）。
#[test]
fn sys_close_routes_as_exit() {
    let ctx = RouteContext::session(GATE_OPEN);
    let mut router = InputRouter::new();
    let rec = router.route(
        war3::input_ring::RingEntry {
            origin: InputOrigin::Win32Ring,
            normalized: NormalizedInput::Close { sys: true },
        },
        &ctx,
    );
    assert_eq!(rec.routed, Routed::Exit { sys: true });
    assert!(rec.summary().contains("SC_CLOSE"));
}

// ---------------------------------------------------------------------------
// ⑦ 审计面：记录保序、序号单调、journal 与返回值同源
// ---------------------------------------------------------------------------

#[test]
fn journal_is_ordered_and_shared_with_records() {
    let ctx = RouteContext::session(GATE_OPEN);
    let mut router = InputRouter::new();
    let mut ring = InputRing::new();
    ring.push(InputOrigin::Host, host_close());
    ring.push(InputOrigin::Winit, host_mouse_move(1, 2));
    ring.push_winit_key(WinitKeyInput {
        vk: vk_space(),
        repeat: false,
        pressed: true,
    });
    let recs: Vec<RouteRecord> = router.route_all(ring.drain_entries(), &ctx);
    assert_eq!(recs.len(), 3);
    assert!(ring.is_empty());
    assert_eq!(recs[0].seq, 1);
    assert_eq!(recs[2].seq, 3);
    assert_eq!(router.journal(), recs.as_slice(), "journal=返回值同源保序");
    assert!(recs.iter().map(|r| r.summary()).all(|s| !s.is_empty()));
    // 离场链投递=会话单一门：首投三段完成，二投结构化拒绝（每会话一次）。
    let mut session = booty_session("journal");
    match apply_exit(&mut session, &recs[0]).expect("关闭记录可投递") {
        war3::game_input::ExitRoute { sys: false, result } => {
            assert!(matches!(result, CommandResult::Exited(ref p) if p.len() == 3));
        }
        other => panic!("关闭记录形态错：{other:?}"),
    }
    match apply_exit(&mut session, &recs[0]).expect("仍可投递") {
        war3::game_input::ExitRoute { result, .. } => {
            assert!(matches!(result, CommandResult::Rejected(_)));
        }
    }
    // 非关闭记录零投递（不越权）。
    assert_eq!(apply_exit(&mut session, &recs[1]), None);
}
