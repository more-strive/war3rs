//! E-0099 证据检查：双 wndproc 消息处理契约 × E-0018/E-0087 raw 伪码逐行互证。
//!
//! 期望值取自已登记 raw 伪码（转录错位即红）：
//! - `evidence/raw/out-20261110044403-e17-semantics-t3wk.json`（E-0018：
//!   `FUN_6f0e7e50` 主窗 wndproc 逐行）
//! - `evidence/raw/out-20261110133030-e61a-msg-xcheck-9u2f.json`（E-0087 ③：
//!   `FUN_6f0ea020` BlizPlay wndproc 逐行）
//! - E-0022（`FUN_6f0e9720`=退出 gamma 恢复）；E-0078（window/ 契约既有 VA 锚）

use war3::window::wndproc::{
    blizplay_wndproc, main_wndproc, msg, targets, BlizPlayEffect, ExitTrigger, MainEffect,
    MainRuntime, BLIZPLAY_EXIT_KEYS,
};

/// 主窗运行时：设备标志未置/非最小化/态标志 0/this 与钩子齐备（重绑与转发全通路）。
fn rt_ok() -> MainRuntime {
    MainRuntime {
        this_present: true,
        hook_present: true,
        device_flag_set: false,
        minimized: false,
        state_0x160: 0,
    }
}

// ---------- 主窗（E-0018 raw 逐行） ----------

#[test]
fn main_wndproc_matches_raw() {
    // case 1：SetWindowLongA(GWL_USERDATA=-0x15, lparam) → 静默
    assert_eq!(
        main_wndproc(msg::WM_CREATE, 0, 0x1234, rt_ok()),
        MainEffect::StoreThis
    );
    assert_eq!(msg::GWL_USERDATA, -0x15, "GWL_USERDATA（raw -0x15）");
    // case 2：7910 → 7980(0) → ShowWindow(0)
    assert_eq!(
        main_wndproc(msg::WM_DESTROY, 0, 0, rt_ok()),
        MainEffect::DestroyTeardown
    );
    // case 5：尺寸入 [0x2fb]=高/[0x2fc]=宽 后**落入公共尾**（raw 无 break）
    assert_eq!(
        main_wndproc(msg::WM_SIZE, 0, (800 | (600 << 16)) as usize, rt_ok()),
        MainEffect::SizeStoreThenTail {
            width: 800,
            height: 600
        }
    );
    // case 7 守卫全过：7980(this+0x94) → 78b0 → 虚表+0x1c(time(1))
    assert_eq!(
        main_wndproc(msg::WM_SETFOCUS, 0, 0, rt_ok()),
        MainEffect::FocusRebind
    );
    // case 7 守卫失败路：静默（raw break→尾不转发——device_flag/minimized/0x160 三门逐一）
    assert_eq!(
        main_wndproc(
            msg::WM_SETFOCUS,
            0,
            0,
            MainRuntime {
                device_flag_set: true,
                ..rt_ok()
            }
        ),
        MainEffect::FocusSkipSilent
    );
    assert_eq!(
        main_wndproc(
            msg::WM_SETFOCUS,
            0,
            0,
            MainRuntime {
                minimized: true,
                ..rt_ok()
            }
        ),
        MainEffect::FocusSkipSilent
    );
    assert_eq!(
        main_wndproc(
            msg::WM_SETFOCUS,
            0,
            0,
            MainRuntime {
                state_0x160: 1,
                ..rt_ok()
            }
        ),
        MainEffect::FocusSkipSilent
    );
    // case 8 守卫两条件（无 0x160——raw 只查 6fbc546c 与 51f0）
    assert_eq!(
        main_wndproc(msg::WM_KILLFOCUS, 0, 0, rt_ok()),
        MainEffect::KillFocusTeardown
    );
    assert_eq!(
        main_wndproc(
            msg::WM_KILLFOCUS,
            0,
            0,
            MainRuntime {
                device_flag_set: true,
                ..rt_ok()
            }
        ),
        MainEffect::KillFocusSkipSilent
    );
    assert_eq!(
        main_wndproc(
            msg::WM_KILLFOCUS,
            0,
            0,
            MainRuntime {
                minimized: true,
                ..rt_ok()
            }
        ),
        MainEffect::KillFocusSkipSilent
    );
    // case 0xf：BeginPaint/EndPaint 空对
    assert_eq!(
        main_wndproc(msg::WM_PAINT, 0, 0, rt_ok()),
        MainEffect::PaintPair
    );
    // msg 0x14 WM_ERASEBKGND：静默（不进 switch 不转发）
    assert_eq!(
        main_wndproc(msg::WM_ERASEBKGND, 0, 0, rt_ok()),
        MainEffect::EraseBkgndSilent
    );
    // ≥0x15：SYSCOMMAND SC_SCREENSAVE/SC_MONITORPOWER 吞噬
    assert_eq!(
        main_wndproc(msg::WM_SYSCOMMAND, msg::SC_SCREENSAVE, 0, rt_ok()),
        MainEffect::SwallowScreenSave
    );
    assert_eq!(
        main_wndproc(msg::WM_SYSCOMMAND, msg::SC_MONITORPOWER, 0, rt_ok()),
        MainEffect::SwallowScreenSave
    );
    // SYSCOMMAND 其他 wparam → 公共尾（raw 非 0xf140/0xf170 goto 尾）
    assert_eq!(
        main_wndproc(msg::WM_SYSCOMMAND, 0xF100, 0, rt_ok()),
        MainEffect::TailHook {
            wparam: 0xF100,
            lparam: 0
        }
    );
    // 公共尾：this+钩子在 → 钩子(wparam,lparam)（raw 实参仅两参）
    assert_eq!(
        main_wndproc(0x99u32, 7, 9, rt_ok()),
        MainEffect::TailHook {
            wparam: 7,
            lparam: 9
        }
    );
    // 公共尾缺一：this 空或钩子空 → DefWindowProcA
    assert_eq!(
        main_wndproc(
            0x99,
            0,
            0,
            MainRuntime {
                this_present: false,
                ..rt_ok()
            }
        ),
        MainEffect::TailDefWindowProc
    );
    assert_eq!(
        main_wndproc(
            0x99,
            0,
            0,
            MainRuntime {
                hook_present: false,
                ..rt_ok()
            }
        ),
        MainEffect::TailDefWindowProc
    );
    // 0x15 边界（MAIN_SWITCH_BOUND）：raw `param_2 < 0x15` 走 switch/静默域，≥0x15 走尾
    assert_eq!(msg::MAIN_SWITCH_BOUND, 0x15);
}

// ---------- BlizPlay（E-0087 raw 逐行） ----------

#[test]
fn blizplay_wndproc_matches_raw() {
    // case 1：8fb0 →(非零) 8ee0 → 9940 → SetTimer(0,100) → 静默
    assert_eq!(
        blizplay_wndproc(msg::WM_CREATE, 0, false),
        BlizPlayEffect::CreateTimer
    );
    // case 2：DeleteObject(6fbc55ac)清柄 → 8bf0 → 8c20 → 门控置 1
    assert_eq!(
        blizplay_wndproc(msg::WM_DESTROY, 0, false),
        BlizPlayEffect::DestroySetGate
    );
    // case 6/0x1c：失活自发 WM_LBUTTONUP；激活静默
    assert_eq!(
        blizplay_wndproc(msg::WM_ACTIVATE, 0, false),
        BlizPlayEffect::DeactivateSelfClose
    );
    assert_eq!(
        blizplay_wndproc(msg::WM_ACTIVATEAPP, 0, false),
        BlizPlayEffect::DeactivateSelfClose
    );
    assert_eq!(
        blizplay_wndproc(msg::WM_ACTIVATE, 1, false),
        BlizPlayEffect::ActivateSilent
    );
    // case 0xf：BeginPaint → GetStockObject(4) 填充 → 8c70 → EndPaint
    assert_eq!(
        blizplay_wndproc(msg::WM_PAINT, 0, false),
        BlizPlayEffect::PaintFill
    );
    // WM_KEYDOWN 三退出键 → 退出序列；其余静默（raw goto LAB，不经 DefWindowProc）
    for key in BLIZPLAY_EXIT_KEYS {
        assert_eq!(
            blizplay_wndproc(msg::WM_KEYDOWN, key, false),
            BlizPlayEffect::ExitSequence {
                trigger: ExitTrigger::Key(key)
            }
        );
    }
    assert_eq!(
        BLIZPLAY_EXIT_KEYS,
        [0x0D, 0x1B, 0x20],
        "退出键集 RETURN/ESC/SPACE"
    );
    assert_eq!(
        blizplay_wndproc(msg::WM_KEYDOWN, 0x41, false),
        BlizPlayEffect::SilentReturn,
        "非退出键 → 静默（raw goto LAB_6f0ea18a）"
    );
    // 0x202/0x205 → 退出序列（触发源区分）
    assert_eq!(
        blizplay_wndproc(msg::WM_LBUTTONUP, 0, false),
        BlizPlayEffect::ExitSequence {
            trigger: ExitTrigger::LButtonUp
        }
    );
    assert_eq!(
        blizplay_wndproc(msg::WM_RBUTTONUP, 0, false),
        BlizPlayEffect::ExitSequence {
            trigger: ExitTrigger::RButtonUp
        }
    );
    // WM_SYSCOMMAND：唯 SC_CLOSE(0xf060) 落退出序列，其余静默吞（**不过门控**）
    assert_eq!(
        blizplay_wndproc(msg::WM_SYSCOMMAND, msg::SC_CLOSE, false),
        BlizPlayEffect::ExitSequence {
            trigger: ExitTrigger::SysClose
        }
    );
    assert_eq!(
        blizplay_wndproc(msg::WM_SYSCOMMAND, 0xF100, true),
        BlizPlayEffect::SysCommandSwallow
    );
    // WM_TIMER：门控==0 → 9780+SetTimer(100) 续约；非 0 → 静默（6fbc547c 只此处读）
    assert_eq!(
        blizplay_wndproc(msg::WM_TIMER, 0, false),
        BlizPlayEffect::TimerContinue
    );
    assert_eq!(
        blizplay_wndproc(msg::WM_TIMER, 0, true),
        BlizPlayEffect::TimerSkipSilent
    );
    // msg 0x8001 → 98b0
    assert_eq!(
        blizplay_wndproc(msg::BLIZPLAY_MSG_8001, 0, false),
        BlizPlayEffect::Msg8001
    );
    // default：DefWindowProcA（switch 外未列消息）
    assert_eq!(
        blizplay_wndproc(0x30, 0, false),
        BlizPlayEffect::DefWindowProc
    );
    assert_eq!(
        blizplay_wndproc(0x1FF, 0, false),
        BlizPlayEffect::DefWindowProc
    );
}

// ---------- 锚面（raw 逐值；防漂移） ----------

#[test]
fn target_anchors_match_registry() {
    assert_eq!(targets::MAIN_WNDPROC, 0x6F0E_7E50);
    assert_eq!(targets::BLIZPLAY_WNDPROC, 0x6F0E_A020);
    assert_eq!(targets::GAMMA_RESTORE_DEVICE, 0x6F0E_7910);
    assert_eq!(targets::DISPLAY_MODE, 0x6F0E_7980);
    assert_eq!(targets::GL_REBIND, 0x6F0E_78B0);
    assert_eq!(targets::TIME_SOURCE, 0x6F0E_5000);
    assert_eq!(targets::FOCUS_GUARD_QUERY, 0x6F0E_51F0);
    assert_eq!(targets::INPUT_HOOK, 0x6FBC_5450);
    assert_eq!(targets::DEVICE_ASSEMBLED_FLAG, 0x6FBC_546C);
    assert_eq!(targets::BLIZPLAY_TIMER_GATE, 0x6FBC_547C);
    assert_eq!(targets::BLIZPLAY_GDI_OBJECT, 0x6FBC_55AC);
    assert_eq!(targets::BLIZPLAY_SWITCH, 0x6F0E_A05C);
    assert_eq!(targets::BLIZPLAY_CREATE_A, 0x6F0E_8FB0);
    assert_eq!(targets::BLIZPLAY_CREATE_B, 0x6F0E_8EE0);
    assert_eq!(targets::BLIZPLAY_CREATE_C, 0x6F0E_9940);
    assert_eq!(targets::BLIZPLAY_DESTROY_A, 0x6F0E_8BF0);
    assert_eq!(targets::BLIZPLAY_DESTROY_B, 0x6F0E_8C20);
    assert_eq!(targets::BLIZPLAY_PAINT_C, 0x6F0E_8C70);
    assert_eq!(targets::BLIZPLAY_TIMER_WORK, 0x6F0E_9780);
    assert_eq!(targets::BLIZPLAY_MSG_8001, 0x6F0E_98B0);
    assert_eq!(targets::BLIZPLAY_KEY_ACTION, 0x6F0E_9C90);
    assert_eq!(targets::GAMMA_RESTORE_BLIZPLAY, 0x6F0E_9720);
    assert_eq!(targets::COOKIE_CHECK, 0x6F77_1125);
    assert_eq!(targets::MAIN_SIZE_SLOT, 0x2F9);
    assert_eq!(targets::BLIZPLAY_TIMER_PERIOD_MS, 100);
    assert_eq!(targets::BLIZPLAY_TIMER_ID, 0);
    assert_eq!(
        targets::BLIZPLAY_STOCK_BRUSH,
        4,
        "WM_PAINT GetStockObject 实参（raw 4）"
    );
    // E-0078 既有锚一致（contract::WNDPROC_* 同值不漂移）
    assert_eq!(
        targets::MAIN_WNDPROC,
        war3::window::contract::WNDPROC_MAIN,
        "与 E-0078 主窗 wndproc 锚同值"
    );
    assert_eq!(
        targets::BLIZPLAY_WNDPROC,
        war3::window::contract::WNDPROC_BLIZPLAY,
        "与 E-0078 BlizPlay wndproc 锚同值"
    );
}
