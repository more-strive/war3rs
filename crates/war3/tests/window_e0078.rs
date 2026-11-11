//! E-0078 窗口创建契约层测试：记录后端对 E-0012 证据锚逐项断言。
//!
//! 证据锚：evidence/summaries/e0012-devicechain-pseudo.txt（FUN_6f0e7d10 全档、
//! FUN_6f0e9db0 BlizPlay 段）+ ICON_TABLE 真档直读（0x6fb66a98 两槽）。

use war3::window::backend::{
    create_blizplay_window, create_main_window, BlizPlayState, CursorName,
};
use war3::window::contract::{
    decompose_ex_style, decompose_style, icon_slot, Mode, CLASS_BLIZPLAY, CLASS_MAIN,
    CLASS_STYLE_BLIZPLAY, CLASS_STYLE_MAIN, CURSOR_FILE, CW_USEDEFAULT, EX_BLIZPLAY, EX_FULLSCREEN,
    EX_WINDOWED, ICON_TABLE, IDC_ARROW, STYLE_BLIZPLAY, STYLE_FULLSCREEN, STYLE_WINDOWED,
    TITLE_BLIZPLAY, TITLE_MAIN, WNDPROC_BLIZPLAY, WNDPROC_MAIN,
};
use war3::window::recording::{Call, RecordingBackend};

/// 序列：主窗注册段（无光标失败）。
#[test]
fn main_window_registration_sequence() {
    let mut b = RecordingBackend::new();
    let hwnd = create_main_window(&mut b, 0, Mode::Windowed, 0x1234);
    assert_ne!(hwnd, 0);
    assert_eq!(
        b.calls,
        vec![
            Call::GetModuleHandle,
            Call::LoadImageIcon {
                name: "WAR3.ICO".into()
            },
            Call::LoadCursor {
                name: CursorName::File(CURSOR_FILE)
            },
            Call::RegisterClassEx {
                style: 0x20,
                wndproc: WNDPROC_MAIN,
                class: CLASS_MAIN.into(),
            },
            Call::CreateWindowEx {
                ex: EX_WINDOWED,
                class: CLASS_MAIN.into(),
                title: TITLE_MAIN.into(),
                style: STYLE_WINDOWED,
                x: CW_USEDEFAULT,
                y: CW_USEDEFAULT,
                w: CW_USEDEFAULT,
                h: CW_USEDEFAULT,
                param: 0x1234,
            },
        ]
    );
}

/// 光标失败回退：回退支仍带模块实例形状（资源号 0x7f00），且不中止注册。
#[test]
fn cursor_fallback_is_probed_and_registration_continues() {
    let mut b = RecordingBackend::new();
    b.cursor_fail = true;
    let hwnd = create_main_window(
        &mut b,
        1,
        Mode::Fullscreen {
            width: 1024,
            height: 768,
        },
        7,
    );
    assert_ne!(hwnd, 0);
    assert_eq!(
        b.calls[2],
        Call::LoadCursor {
            name: CursorName::File(CURSOR_FILE)
        }
    );
    assert_eq!(
        b.calls[3],
        Call::LoadCursor {
            name: CursorName::Id(IDC_ARROW)
        }
    );
    assert_eq!(
        b.calls[5],
        Call::CreateWindowEx {
            ex: EX_FULLSCREEN,
            class: CLASS_MAIN.into(),
            title: TITLE_MAIN.into(),
            style: STYLE_FULLSCREEN,
            x: 0,
            y: 0,
            w: 1024,
            h: 768,
            param: 7,
        }
    );
}

/// 注册失败即返：不发起创建，返回 0。
#[test]
fn register_failure_short_circuits() {
    let mut b = RecordingBackend::new();
    b.register_ex_fail = true;
    assert_eq!(create_main_window(&mut b, 0, Mode::Windowed, 0), 0);
    assert_eq!(b.calls.len(), 4); // 句柄+图标+光标(+回退未触发)+注册
    assert!(!matches!(b.calls[3], Call::CreateWindowEx { .. }));
}

/// 图标表索引钳位：`-(p<2)&p`——0/1 取本值，≥2 取 0。
#[test]
fn icon_slot_clamps_to_two_entries() {
    assert_eq!(icon_slot(0), 0);
    assert_eq!(icon_slot(1), 1);
    assert_eq!(icon_slot(2), 0);
    assert_eq!(icon_slot(5), 0);
    assert_eq!(icon_slot(0xFFFF_FFFF), 0); // 原式掩码语义：p≥2 一律槽 0
}

/// BlizPlay：仅一次注册守卫 + 创建/ShowWindow 参数 + 二次调用不再注册。
#[test]
fn blizplay_once_guard_and_creation() {
    let mut b = RecordingBackend::new();
    let mut st = BlizPlayState::new();
    create_blizplay_window(&mut b, &mut st, 640, 480, 9);
    assert_ne!(st.hwnd(), 0);
    assert_eq!(
        b.calls,
        vec![
            Call::RegisterClass {
                style: CLASS_STYLE_BLIZPLAY,
                wndproc: WNDPROC_BLIZPLAY,
                class: CLASS_BLIZPLAY.into(),
            },
            Call::CreateWindowEx {
                ex: EX_BLIZPLAY,
                class: CLASS_BLIZPLAY.into(),
                title: TITLE_BLIZPLAY.into(),
                style: STYLE_BLIZPLAY,
                x: 0,
                y: 0,
                w: 640,
                h: 480,
                param: 9,
            },
            Call::ShowWindow {
                hwnd: st.hwnd(),
                cmd: 1
            },
        ]
    );
    b.calls.clear();
    create_blizplay_window(&mut b, &mut st, 800, 600, 0);
    assert_eq!(b.calls.len(), 2); // 只创建+显示——守卫生效（DAT_6fbc5dd4 语义）
    assert_eq!(
        b.calls[0],
        Call::CreateWindowEx {
            ex: EX_BLIZPLAY,
            class: CLASS_BLIZPLAY.into(),
            title: TITLE_BLIZPLAY.into(),
            style: STYLE_BLIZPLAY,
            x: 0,
            y: 0,
            w: 800,
            h: 600,
            param: 0,
        }
    );
}

/// BlizPlay 注册失败即返：不创建、守卫不置位。
#[test]
fn blizplay_register_failure_keeps_guard_clear() {
    let mut b = RecordingBackend::new();
    b.register_fail = true;
    let mut st = BlizPlayState::new();
    create_blizplay_window(&mut b, &mut st, 640, 480, 0);
    assert_eq!(st.hwnd(), 0);
    assert_eq!(b.calls.len(), 1);
    // 守卫未置：修复失败位后再调会重新注册
    b.register_fail = false;
    b.calls.clear();
    create_blizplay_window(&mut b, &mut st, 640, 480, 0);
    assert!(matches!(b.calls[0], Call::RegisterClass { .. }));
}

/// 常量身份锚：与 E-0012 登记值逐项相等。
#[test]
fn evidence_constant_anchors() {
    assert_eq!(CLASS_MAIN, "Warcraft III");
    assert_eq!(TITLE_MAIN, "Warcraft III");
    assert_eq!(CLASS_BLIZPLAY, "BlizPlay");
    assert_eq!(TITLE_BLIZPLAY, "Blizzard Player");
    assert_eq!(CURSOR_FILE, "BlizzardCursor.cur");
    assert_eq!(IDC_ARROW, 0x7F00);
    assert_eq!(CLASS_STYLE_MAIN, 0x20);
    assert_eq!(CLASS_STYLE_BLIZPLAY, 0);
    assert_eq!(ICON_TABLE, ["WAR3.ICO", "WAR3X.ICO"]);
    assert_eq!(EX_WINDOWED, 0x40000);
    assert_eq!(EX_FULLSCREEN, 0x40100);
    assert_eq!(EX_BLIZPLAY, 8);
    assert_eq!(STYLE_WINDOWED, 0x6cf0000);
    assert_eq!(STYLE_FULLSCREEN, 0x87000000);
    assert_eq!(STYLE_BLIZPLAY, 0x82000000);
    assert_eq!(CW_USEDEFAULT, -0x8000_0000i32);
    assert_eq!(WNDPROC_MAIN, 0x6f0e7e50);
    assert_eq!(WNDPROC_BLIZPLAY, 0x6f0ea020);
}

/// 样式位分解：公开 SDK 值对照（口径同 E-0056 GL 常量）。
#[test]
fn style_decomposition_against_public_sdk_values() {
    // 0x6cf0000 = WS_CLIPSIBLINGS|WS_CLIPCHILDREN|WS_CAPTION|WS_SYSMENU|
    //            WS_THICKFRAME|WS_MINIMIZEBOX|WS_MAXIMIZEBOX（=OVERLAPPEDWINDOW 位并）
    let d = decompose_style(STYLE_WINDOWED);
    for name in [
        "WS_CLIPSIBLINGS",
        "WS_CLIPCHILDREN",
        "WS_CAPTION",
        "WS_SYSMENU",
        "WS_THICKFRAME",
        "WS_MINIMIZEBOX",
        "WS_MAXIMIZEBOX",
    ] {
        assert!(d.contains(&name), "0x6cf0000 缺 {name}");
    }
    // 0x87000000 = WS_POPUP|WS_CLIPSIBLINGS|WS_CLIPCHILDREN + 位 0x0100_0000
    // （0x0100_0000 不在公开 WinUser WS_ 位表——按「未命中留空不命名」纪律留空）
    let f = decompose_style(STYLE_FULLSCREEN);
    assert!(f.contains(&"WS_POPUP"));
    assert!(f.contains(&"WS_CLIPSIBLINGS"));
    assert!(f.contains(&"WS_CLIPCHILDREN"));
    assert_eq!(f.len(), 3); // 0x0100_0000 不命名
                            // 0x82000000 = WS_POPUP|WS_CLIPCHILDREN
    let p = decompose_style(STYLE_BLIZPLAY);
    assert!(p.contains(&"WS_POPUP") && p.contains(&"WS_CLIPCHILDREN"));
    assert_eq!(p.len(), 2);
    // 扩展样式
    let e1 = decompose_ex_style(EX_WINDOWED);
    assert_eq!(e1, vec!["WS_EX_APPWINDOW"]);
    let e2 = decompose_ex_style(EX_FULLSCREEN);
    assert_eq!(e2, vec!["WS_EX_APPWINDOW", "WS_EX_WINDOWEDGE"]);
    let e3 = decompose_ex_style(EX_BLIZPLAY);
    assert_eq!(e3, vec!["WS_EX_TOPMOST"]);
}
