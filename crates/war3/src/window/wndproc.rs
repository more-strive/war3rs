//! 双 wndproc 消息处理契约层——主窗（`FUN_6f0e7e50`）与 BlizPlay（`FUN_6f0ea020`）
//! 按 raw 伪码逐行转录（E-0078 未决①收口，`window::wndproc`）。
//!
//! 证据链：E-0018 raw（`out-20261110044403-e17-semantics-t3wk.json` 内
//! `FUN_6f0e7e50` 伪码）+ E-0087 raw（`out-20261110133030-e61a-msg-xcheck-9u2f.json`
//! 内 `FUN_6f0ea020` 伪码）+ E-0022（`FUN_6f0e9720`=退出 gamma 恢复互证锚）+
//! E-0078（window/ 契约既有面）。
//!
//! **消费勘误**（raw 为准，摘要精化——登记 E-0099 详列）：
//! - E-0018 摘要四则：① WM_SIZE 存尺寸后**落入公共尾**（hook/DefWindowProc）；
//!   ② SETFOCUS 守卫实为三条件（`DAT_6fbc546c==0 ∧ FUN_6f0e51f0()==0 ∧
//!   this[0x160]==0`）、KILLFOCUS 两条件（无 0x160），失败路=**静默返回**非转发；
//!   ③ 输入钩子实参=(wparam,lparam)（无 msg/hwnd）；④ WM_ERASEBKGND(0x14)=静默返回。
//! - E-0087 摘要三则：① 退出序列实为**四触发**（KEYDOWN{0x0d,0x1b,0x20} +
//!   WM_LBUTTONUP + WM_RBUTTONUP + **WM_SYSCOMMAND SC_CLOSE=0xf060**，摘要漏 SC_CLOSE）；
//!   ② SYSCOMMAND 不过门控——`DAT_6fbc547c` 只由 WM_DESTROY 写 1、只被 WM_TIMER 读
//!   （gate==0 → `FUN_6f0e9780`+续 100ms 计时；非 0 → 静默）；③ 未记 WM_ACTIVATE(6)/
//!   WM_ACTIVATEAPP(0x1c) 失活(wparam==0)自发 WM_LBUTTONUP(0x202) 退出链、
//!   WM_CREATE SetTimer(100ms) 面、WM_PAINT 填充面（GetStockObject(4)+FillRect+
//!   `FUN_6f0e8c70`）、WM_DESTROY 资源清理面（DeleteObject(`DAT_6fbc55ac`)+
//!   `FUN_6f0e8bf0/6f0e8c20`）、msg 0x8001 面；「跳表 28 路」=switch 机制
//!   （`switchD_6f0ea05c`），枚举 case {1,2,6,0xf,0x1c}+default。
//!
//! **未证处不实现**：`FUN_6f0e51f0` 体（E-0018 读作最小化查询）、`this[0x160]`
//! 态标志语义（E-0018 未决「wndproc this 布局逐字段」）、`DAT_6fbc546c` 语义
//! （设备总装置 1，E-0018）、BlizPlay `FUN_6f0e8fb0/8ee0/9940/8bf0/8c20/8c70/
//!   9780/98b0` 各体——调用目标按锚记录，语义不猜。

/// 调用目标 VA/地址锚（E-0018/E-0087 raw 伪码逐值；契约常量，不做 FFI）。
pub mod targets {
    /// 主窗 wndproc（E-0018；与 contract::WNDPROC_MAIN 同值）。
    pub const MAIN_WNDPROC: usize = 0x6F0E_7E50;
    /// BlizPlay wndproc（E-0087 ③；与 contract::WNDPROC_BLIZPLAY 同值）。
    pub const BLIZPLAY_WNDPROC: usize = 0x6F0E_A020;
    /// `FUN_6f0e7910`：gamma 恢复/应用体（DESTROY/KILLFOCUS 首调）。
    pub const GAMMA_RESTORE_DEVICE: usize = 0x6F0E_7910;
    /// `FUN_6f0e7980`：显示模式应用（0=让出全屏；this+0x94=int*+0x25 模式结构）。
    pub const DISPLAY_MODE: usize = 0x6F0E_7980;
    /// `FUN_6f0e78b0`：GL 设备初始化/重绑（SETFOCUS 重绑序列）。
    pub const GL_REBIND: usize = 0x6F0E_78B0;
    /// `FUN_6f0e5000`：时间源（实参 1 → 虚表 +0x1c 渲染回调）。
    pub const TIME_SOURCE: usize = 0x6F0E_5000;
    /// `FUN_6f0e51f0`：焦点守卫查询（E-0018 读作最小化查询，体未证）。
    pub const FOCUS_GUARD_QUERY: usize = 0x6F0E_51F0;
    /// `DAT_6fbc5450`：输入转发钩子全局（总装 param_1 写入；实参 wparam,lparam）。
    pub const INPUT_HOOK: usize = 0x6FBC_5450;
    /// `DAT_6fbc546c`：设备总装标志（总装置 1；SETFOCUS/KILLFOCUS 守卫读 ==0）。
    pub const DEVICE_ASSEMBLED_FLAG: usize = 0x6FBC_546C;
    /// `DAT_6fbc547c`：BlizPlay 计时门控（WM_DESTROY 写 1；WM_TIMER 读 ==0 续工作）。
    pub const BLIZPLAY_TIMER_GATE: usize = 0x6FBC_547C;
    /// `DAT_6fbc55ac`：BlizPlay WM_DESTROY 释放的 GDI 对象全局。
    pub const BLIZPLAY_GDI_OBJECT: usize = 0x6FBC_55AC;
    /// BlizPlay switch 跳表机制锚 `switchD_6f0ea05c`（E-0087 摘要「跳表 0x6f0ea24c/
    /// 索引表 0x6f0ea260」=此 switch 的跳转机制）。
    pub const BLIZPLAY_SWITCH: usize = 0x6F0E_A05C;
    /// BlizPlay WM_CREATE 序：`FUN_6f0e8fb0`。
    pub const BLIZPLAY_CREATE_A: usize = 0x6F0E_8FB0;
    /// BlizPlay WM_CREATE 序（非零分支）：`FUN_6f0e8ee0`。
    pub const BLIZPLAY_CREATE_B: usize = 0x6F0E_8EE0;
    /// BlizPlay WM_CREATE 序：`FUN_6f0e9940`。
    pub const BLIZPLAY_CREATE_C: usize = 0x6F0E_9940;
    /// BlizPlay WM_DESTROY 序：`FUN_6f0e8bf0`。
    pub const BLIZPLAY_DESTROY_A: usize = 0x6F0E_8BF0;
    /// BlizPlay WM_DESTROY 序：`FUN_6f0e8c20`。
    pub const BLIZPLAY_DESTROY_B: usize = 0x6F0E_8C20;
    /// BlizPlay WM_PAINT 序：`FUN_6f0e8c70`。
    pub const BLIZPLAY_PAINT_C: usize = 0x6F0E_8C70;
    /// BlizPlay WM_TIMER（gate==0）工作体：`FUN_6f0e9780`。
    pub const BLIZPLAY_TIMER_WORK: usize = 0x6F0E_9780;
    /// BlizPlay msg 0x8001 处理体：`FUN_6f0e98b0`。
    pub const BLIZPLAY_MSG_8001: usize = 0x6F0E_98B0;
    /// BlizPlay 退出序列键动作体：`FUN_6f0e9c90`。
    pub const BLIZPLAY_KEY_ACTION: usize = 0x6F0E_9C90;
    /// BlizPlay 退出序列 gamma 恢复体：`FUN_6f0e9720`（E-0022 已证）。
    pub const GAMMA_RESTORE_BLIZPLAY: usize = 0x6F0E_9720;
    /// /GS cookie 校验尾（两 wndproc 各 return 点共用体 `FUN_6f771125`）。
    pub const COOKIE_CHECK: usize = 0x6F77_1125;
    /// 主窗 this 字段：WM_SIZE 尺寸落点（int 槽 0x2f9..0x2fc，E-0018）。
    pub const MAIN_SIZE_SLOT: usize = 0x2F9;
    /// BlizPlay WM_TIMER 工作周期（SetTimer 周期 100ms，raw 字面）。
    pub const BLIZPLAY_TIMER_PERIOD_MS: u32 = 100;
    /// BlizPlay 计时器 id（SetTimer 实参 0）。
    pub const BLIZPLAY_TIMER_ID: usize = 0;
    /// GetStockObject 实参（WM_PAINT 填充刷，stock 4）。
    pub const BLIZPLAY_STOCK_BRUSH: usize = 4;
}

/// Win32 消息/常量（公开 SDK 值对照）。
pub mod msg {
    pub const WM_CREATE: u32 = 0x0001;
    pub const WM_DESTROY: u32 = 0x0002;
    pub const WM_SIZE: u32 = 0x0005;
    pub const WM_ACTIVATE: u32 = 0x0006;
    pub const WM_SETFOCUS: u32 = 0x0007;
    pub const WM_KILLFOCUS: u32 = 0x0008;
    pub const WM_PAINT: u32 = 0x000F;
    pub const WM_ERASEBKGND: u32 = 0x0014;
    pub const WM_ACTIVATEAPP: u32 = 0x001C;
    pub const WM_KEYDOWN: u32 = 0x0100;
    pub const WM_SYSCOMMAND: u32 = 0x0112;
    pub const WM_TIMER: u32 = 0x0113;
    pub const WM_LBUTTONUP: u32 = 0x0202;
    pub const WM_RBUTTONUP: u32 = 0x0205;
    /// BlizPlay 自定消息（E-0087 raw case 0x8001）。
    pub const BLIZPLAY_MSG_8001: u32 = 0x8001;
    pub const SC_SCREENSAVE: usize = 0xF140;
    pub const SC_MONITORPOWER: usize = 0xF170;
    /// SC_CLOSE（BlizPlay SYSCOMMAND 唯一有效值 → 退出序列；raw 0xf060）。
    pub const SC_CLOSE: usize = 0xF060;
    /// GWL_USERDATA（SetWindowLongA/GetWindowLongA 索引，raw -0x15=-21）。
    pub const GWL_USERDATA: i32 = -0x15;
    /// 主窗 switch 上界（raw `param_2 < 0x15`；0x14 单独静默）。
    pub const MAIN_SWITCH_BOUND: u32 = 0x15;
    /// BlizPlay switch 上界（raw `param_2 < 0x101`）。
    pub const BLIZPLAY_SWITCH_BOUND: u32 = 0x101;
}

/// BlizPlay 退出键集（raw `param_3 != 0xd && != 0x1b && != 0x20` 判否）。
pub const BLIZPLAY_EXIT_KEYS: [usize; 3] = [0x0D, 0x1B, 0x20];

/// 主窗运行时读数（dispatch 入参；语义名按 E-0018 登记口径，未证字段不解释）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MainRuntime {
    /// this 非空（GetWindowLongA(GWL_USERDATA) 读回值非 0——公共尾 hook 门条件）。
    pub this_present: bool,
    /// 输入钩子已装配（DAT_6fbc5450 非 0——总装 param_1 写入）。
    pub hook_present: bool,
    /// `DAT_6fbc546c` 非 0（设备总装已置位——SETFOCUS/KILLFOCUS 守卫要求 ==0）。
    pub device_flag_set: bool,
    /// `FUN_6f0e51f0()` 返回非 0（E-0018 读作最小化；守卫要求返回 0）。
    pub minimized: bool,
    /// this[0x160] 态标志（SETFOCUS 守卫要求 ==0；语义未证）。
    pub state_0x160: u32,
}

/// 主窗效果（raw 逐行转录；名称按语义，未证语义不命名）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MainEffect {
    /// case 1 WM_CREATE：SetWindowLongA(GWL_USERDATA, lparam) → **静默返回**。
    StoreThis,
    /// case 2 WM_DESTROY：gamma 恢复(7910) → 显示模式(0) → ShowWindow(0)。
    DestroyTeardown,
    /// case 5 WM_SIZE：尺寸存 this[0x2fb]/[0x2fc]（高/低 16 位），[0x2f9]/[0x2fa]
    /// 清零——**后落入公共尾**（raw 无 break）。
    SizeStoreThenTail { width: u32, height: u32 },
    /// case 7 WM_SETFOCUS 守卫全过：显示模式(this+0x94) → GL 重绑 → 虚表+0x1c
    /// 渲染回调（时间源(1)）。
    FocusRebind,
    /// case 7 守卫任一失败：**静默返回**（raw break→尾，非转发）。
    FocusSkipSilent,
    /// case 8 WM_KILLFOCUS 守卫过：gamma 恢复 → 显示模式(0)。
    KillFocusTeardown,
    /// case 8 守卫失败：静默返回。
    KillFocusSkipSilent,
    /// case 0xf WM_PAINT：BeginPaint/EndPaint 空对。
    PaintPair,
    /// msg 0x14 WM_ERASEBKGND：静默返回（不进 switch、不转发）。
    EraseBkgndSilent,
    /// WM_SYSCOMMAND 且 wparam∈{SC_SCREENSAVE, SC_MONITORPOWER}：吞噬。
    SwallowScreenSave,
    /// 公共尾（default/≥0x15 非 SC_*/SIZE 落入）：钩子在 → 钩子(wparam,lparam)。
    TailHook { wparam: usize, lparam: usize },
    /// 公共尾但 this 空或钩子空：DefWindowProcA。
    TailDefWindowProc,
}

/// 主窗 wndproc 分派（`FUN_6f0e7e50` raw 转录）。
pub fn main_wndproc(msg: u32, wparam: usize, lparam: usize, rt: MainRuntime) -> MainEffect {
    let tail = || {
        if rt.this_present && rt.hook_present {
            MainEffect::TailHook { wparam, lparam }
        } else {
            MainEffect::TailDefWindowProc
        }
    };
    if msg >= msg::MAIN_SWITCH_BOUND {
        // ≥0x15：SYSCOMMAND 的 SC_SCREENSAVE/SC_MONITORPOWER 吞噬；其余公共尾
        if msg == msg::WM_SYSCOMMAND
            && (wparam == msg::SC_SCREENSAVE || wparam == msg::SC_MONITORPOWER)
        {
            return MainEffect::SwallowScreenSave;
        }
        return tail();
    }
    if msg == msg::WM_ERASEBKGND {
        return MainEffect::EraseBkgndSilent;
    }
    match msg {
        msg::WM_CREATE => MainEffect::StoreThis,
        msg::WM_DESTROY => MainEffect::DestroyTeardown,
        msg::WM_SIZE => MainEffect::SizeStoreThenTail {
            // raw：[0x2fb]=lparam>>16（高 16 位）、[0x2fc]=lparam&0xffff（低 16 位）
            width: (lparam & 0xFFFF) as u32,
            height: ((lparam >> 16) & 0xFFFF) as u32,
        },
        msg::WM_SETFOCUS => {
            let _ = wparam;
            if !rt.device_flag_set && !rt.minimized && rt.state_0x160 == 0 {
                MainEffect::FocusRebind
            } else {
                MainEffect::FocusSkipSilent
            }
        }
        msg::WM_KILLFOCUS => {
            let _ = wparam;
            if !rt.device_flag_set && !rt.minimized {
                MainEffect::KillFocusTeardown
            } else {
                MainEffect::KillFocusSkipSilent
            }
        }
        msg::WM_PAINT => MainEffect::PaintPair,
        _ => tail(),
    }
}

/// BlizPlay 退出序列触发源（raw 四路汇聚 `6f0e9c90+6f0e9720+DestroyWindow`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitTrigger {
    /// WM_KEYDOWN 且 wParam∈[`BLIZPLAY_EXIT_KEYS`]。
    Key(usize),
    /// WM_LBUTTONUP（0x202；含 WM_ACTIVATE/ACTIVATEAPP 失活自发路）。
    LButtonUp,
    /// WM_RBUTTONUP（0x205）。
    RButtonUp,
    /// WM_SYSCOMMAND wparam==SC_CLOSE(0xf060)。
    SysClose,
}

/// BlizPlay 效果（raw 逐行转录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlizPlayEffect {
    /// case 1 WM_CREATE：8fb0→(非零)8ee0→9940→SetTimer(0,100ms)→静默返回。
    CreateTimer,
    /// case 2 WM_DESTROY：DeleteObject(DAT_6fbc55ac)清柄 → 8bf0 → 8c20 →
    /// 门控置 1 → 静默返回。
    DestroySetGate,
    /// case 6/0x1c 激活（wparam!=0）：静默返回。
    ActivateSilent,
    /// case 6/0x1c 失活（wparam==0）：PostMessageA(自身, WM_LBUTTONUP,0,0)
    /// ——自发关闭路。
    DeactivateSelfClose,
    /// case 0xf WM_PAINT：BeginPaint → GetStockObject(4) 填充 → 8c70 → EndPaint。
    PaintFill,
    /// WM_TIMER 且门控==0：9780 → SetTimer(0,100ms) 续约。
    TimerContinue,
    /// WM_TIMER 但门控非 0：静默返回。
    TimerSkipSilent,
    /// WM_SYSCOMMAND 且 wparam!=SC_CLOSE：静默吞（不转发不退出）。
    SysCommandSwallow,
    /// 退出序列（四触发汇聚）：9c90 → 9720(gamma 恢复) → DestroyWindow。
    ExitSequence { trigger: ExitTrigger },
    /// msg 0x8001：98b0。
    Msg8001,
    /// 静默返回（raw goto LAB_6f0ea18a：KEYDOWN 非退出键等，不经 DefWindowProc）。
    SilentReturn,
    /// default：DefWindowProcA。
    DefWindowProc,
}

/// BlizPlay wndproc 分派（`FUN_6f0ea020` raw 转录）。
///
/// `timer_gate` = `DAT_6fbc547c` 当前值（WM_DESTROY 写 1；写侧业务语义未证）。
pub fn blizplay_wndproc(msg: u32, wparam: usize, timer_gate: bool) -> BlizPlayEffect {
    if msg < msg::BLIZPLAY_SWITCH_BOUND {
        if msg != msg::WM_KEYDOWN {
            return match msg {
                msg::WM_CREATE => BlizPlayEffect::CreateTimer,
                msg::WM_DESTROY => BlizPlayEffect::DestroySetGate,
                msg::WM_ACTIVATE | msg::WM_ACTIVATEAPP => {
                    if wparam == 0 {
                        BlizPlayEffect::DeactivateSelfClose
                    } else {
                        BlizPlayEffect::ActivateSilent
                    }
                }
                msg::WM_PAINT => BlizPlayEffect::PaintFill,
                _ => BlizPlayEffect::DefWindowProc,
            };
        }
        // WM_KEYDOWN：仅三退出键落入退出序列，其余静默（raw goto LAB_6f0ea18a）
        if BLIZPLAY_EXIT_KEYS.contains(&wparam) {
            return BlizPlayEffect::ExitSequence {
                trigger: ExitTrigger::Key(wparam),
            };
        }
        return BlizPlayEffect::SilentReturn;
    }
    if msg < msg::WM_RBUTTONUP {
        // 0x101..0x202
        if msg != msg::WM_LBUTTONUP {
            if msg != msg::WM_SYSCOMMAND {
                if msg == msg::WM_TIMER {
                    return if timer_gate {
                        BlizPlayEffect::TimerSkipSilent
                    } else {
                        BlizPlayEffect::TimerContinue
                    };
                }
                return BlizPlayEffect::DefWindowProc;
            }
            if wparam != msg::SC_CLOSE {
                return BlizPlayEffect::SysCommandSwallow;
            }
            return BlizPlayEffect::ExitSequence {
                trigger: ExitTrigger::SysClose,
            };
        }
        return BlizPlayEffect::ExitSequence {
            trigger: ExitTrigger::LButtonUp,
        };
    }
    if msg != msg::WM_RBUTTONUP {
        if msg == msg::BLIZPLAY_MSG_8001 {
            return BlizPlayEffect::Msg8001;
        }
        return BlizPlayEffect::DefWindowProc;
    }
    BlizPlayEffect::ExitSequence {
        trigger: ExitTrigger::RButtonUp,
    }
}
