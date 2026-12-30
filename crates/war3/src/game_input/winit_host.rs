//! winit 宿主输入适配面（P1 客户端窗口输入面，2026-11-16；零新取证）：
//! winit `WindowEvent` → [`crate::input_ring::InputRing`] 帧间采集的域适配
//! 层（e0174 消费注记沿留项「winit 鼠标/滚轮宿主适配」收口）。
//!
//! 两条排空去向（**同一环只排空一次**）：
//! - [`WinitInputHost::frame`]：对局相位 → `FrameInput`（帧驱动步①）；
//! - [`WinitInputHost::drain_page`]：页面相位 → [`crate::game_input::route`]
//!   四去向路由 → glue 页面事件（2026-11-16 P1 窗口与输入刀面；两相位并存
//!   时由调用方按屏相位选一，相位门读点未证=U-PHASE）。
//!
//! # 证据链（纯消费）
//!
//! - **E-0174 D7**：掩码位/键码域/移动双模式/滚轮/焦点对——全部经
//!   [`crate::game_input::source`] 宿主域构造器（同源表单一源），本模块
//!   只做 winit 类型→域形状的转写；
//! - **E-0117④**：修饰键=消费期活读非事件流——本层维护
//!   [`ModifierSnapshot`] 快照（winit 旗标/ModifiersChanged 的 bool 化），
//!   仅审计面，不参门序判定；
//! - **E-0101⑥**：鼠标无会话命令面（反证）——鼠标/滚轮族入环后经
//!   `from_normalized` → `InputEvent::Unknown` 结构化注记，零伪造命令；
//! - [`WINIT_UNADAPTED_FAMILIES`]：WM_CHAR/IME 族不适配（载体域不可复原）。
//!
//! # 边界（勿越）
//!
//! 1. **VK 转写面**：公开 SDK 恒等域（字母/数字/已证面孔 Tab/Return/
//!    Space/Escape+修饰键 VK 0x10/0x11/0x12）；其余 winit KeyCode→VK
//!    映射未登（不猜 OEM 布局）——`unrouted` 计数承载，不进环。
//! 2. **修饰键键事件照常入环**（键码门表含 0x10/0x11/0x12→引擎码
//!    0x000/0x001/0x002，E-0174 D7）——快照另册维护，两不混淆。
//! 3. **MouseInput 坐标**：winit 该事件不携坐标——以最近 `CursorMoved`
//!    客户域位置承载（宿主域近似：事件间坐标可能陈旧，注记不隐瞒）。
//! 4. **横向滚轮无入队面**（D7 表 0x20E 缺席、0x215=WM_CAPTURECHANGED 勘
//!    误）——`unsupported` 计数承载；PixelDelta 同（单位域不可复原）。

use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::keyboard::{KeyCode, PhysicalKey};

use crate::frame_driver::{FrameInput, OutboxFlushSpec};
use crate::game_input::route::{apply_page, InputRouter, RouteContext, RouteRecord};
use crate::game_input::source::{
    host_close, host_focus, host_mouse_button, host_mouse_move, host_wheel, winit_key,
    HostMouseButton, InputOrigin, ModifierSnapshot, NormalizedInput, WinitKeyInput,
};
use crate::glue::evtrt::{ActivateGate, EventRuntime, KbdNavEvent};
use crate::input_ring::InputRing;
use crate::netcmd::SendGateReadings;
use crate::window::pump::{targets as pump_targets, vk};

/// WM delta 域单位（公开 SDK：每档 ±WHEEL_DELTA=120）。
pub const WHEEL_DELTA_UNITS: f32 = 120.0;

/// winit 物理键 → VK（公开 SDK 恒等域：字母/数字+已证面孔+修饰键；
/// 未映射键=`None`→不进环）。
pub fn vk_of(code: KeyCode) -> Option<u32> {
    match code {
        KeyCode::Tab => Some(vk::TAB),
        KeyCode::Enter | KeyCode::NumpadEnter => Some(vk::RETURN),
        KeyCode::Escape => Some(vk::ESCAPE),
        KeyCode::Space => Some(0x20),
        KeyCode::ShiftLeft | KeyCode::ShiftRight => Some(pump_targets::MODIFIER_VK_SHIFT),
        KeyCode::ControlLeft | KeyCode::ControlRight => Some(pump_targets::MODIFIER_VK_CONTROL),
        KeyCode::AltLeft | KeyCode::AltRight => Some(pump_targets::MODIFIER_VK_MENU),
        // 字母/数字：公开 VK 恒等（键码门表「字母/数字直过」，E-0174 D7）。
        KeyCode::KeyA
        | KeyCode::KeyB
        | KeyCode::KeyC
        | KeyCode::KeyD
        | KeyCode::KeyE
        | KeyCode::KeyF
        | KeyCode::KeyG
        | KeyCode::KeyH
        | KeyCode::KeyI
        | KeyCode::KeyJ
        | KeyCode::KeyK
        | KeyCode::KeyL
        | KeyCode::KeyM
        | KeyCode::KeyN
        | KeyCode::KeyO
        | KeyCode::KeyP
        | KeyCode::KeyQ
        | KeyCode::KeyR
        | KeyCode::KeyS
        | KeyCode::KeyT
        | KeyCode::KeyU
        | KeyCode::KeyV
        | KeyCode::KeyW
        | KeyCode::KeyX
        | KeyCode::KeyY
        | KeyCode::KeyZ => {
            let ch = format!("{code:?}");
            ch.strip_prefix("Key")
                .and_then(|s| s.chars().next())
                .map(|c| c as u32)
        }
        KeyCode::Digit0
        | KeyCode::Digit1
        | KeyCode::Digit2
        | KeyCode::Digit3
        | KeyCode::Digit4
        | KeyCode::Digit5
        | KeyCode::Digit6
        | KeyCode::Digit7
        | KeyCode::Digit8
        | KeyCode::Digit9 => {
            let ch = format!("{code:?}");
            // ASCII 数字码位 == VK 数字（公开 SDK 恒等域）。
            ch.strip_prefix("Digit")
                .and_then(|s| s.chars().next())
                .map(|c| c as u32)
        }
        _ => None,
    }
}

/// winit 鼠标键 → 宿主域投影。
pub fn mouse_button_of(button: MouseButton) -> HostMouseButton {
    match button {
        MouseButton::Left => HostMouseButton::Left,
        MouseButton::Right => HostMouseButton::Right,
        MouseButton::Middle => HostMouseButton::Middle,
        MouseButton::Back => HostMouseButton::X1,
        MouseButton::Forward => HostMouseButton::X2,
        MouseButton::Other(_) => HostMouseButton::X1, // 未登键族：掩码门 X1 带承载
    }
}

/// winit 滚轮档位 → WM delta 域（公开 SDK 换算：档 ×WHEEL_DELTA；截断向零）。
pub fn wheel_delta_from_lines(lines: f32) -> i32 {
    (lines * WHEEL_DELTA_UNITS) as i32
}

/// 修饰键域内标（快照槽位；VK=0x10/0x11/0x12，E-0117② which 序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ModifierSlot {
    Ctrl,
    Shift,
    Alt,
}

fn modifier_slot(code: KeyCode) -> Option<(ModifierSlot, u32)> {
    match code {
        KeyCode::ControlLeft | KeyCode::ControlRight => {
            Some((ModifierSlot::Ctrl, pump_targets::MODIFIER_VK_CONTROL))
        }
        KeyCode::ShiftLeft | KeyCode::ShiftRight => {
            Some((ModifierSlot::Shift, pump_targets::MODIFIER_VK_SHIFT))
        }
        KeyCode::AltLeft | KeyCode::AltRight => {
            Some((ModifierSlot::Alt, pump_targets::MODIFIER_VK_MENU))
        }
        _ => None,
    }
}

/// winit 宿主输入采集器：帧间收集 `WindowEvent` → [`InputRing`]，帧时一次
/// 排空装配 [`FrameInput`]（`drain_frame` 单一源）。
#[derive(Debug, Default)]
pub struct WinitInputHost {
    ring: InputRing,
    modifiers: ModifierSnapshot,
    /// 最近客户域光标位置（MouseInput 坐标承载面，见模块头边界 3）。
    last_cursor: (i32, i32),
    /// 未映射键计数（零伪造：无 VK 转写面的键不进环）。
    unrouted: usize,
    /// 不支持宿主事件计数（横向滚轮/PixelDelta）。
    unsupported: usize,
}

impl WinitInputHost {
    pub fn new() -> Self {
        Self::default()
    }

    /// 宿主域归一化注入（headless 脚本/测试同面；origin=Host）。
    pub fn push_host(&mut self, normalized: NormalizedInput) {
        self.ring.push(InputOrigin::Host, normalized);
    }

    /// winit 窗口事件采集（生命周期事件由调用方另行处理——本面只采集；
    /// 各分支=映射核薄委托，映射核可 headless 直驱〔winit 平台私有域
    /// `KeyEvent.platform_specific`/`DeviceId` 不可外构，见各核注记〕）。
    pub fn on_window_event(&mut self, event: &WindowEvent) {
        match event {
            WindowEvent::KeyboardInput { event, .. } => {
                self.on_key(event.physical_key, event.state, event.repeat)
            }
            WindowEvent::ModifiersChanged(mods) => self.on_modifiers(mods.state()),
            WindowEvent::MouseInput { state, button, .. } => self.on_mouse_input(*state, *button),
            WindowEvent::CursorMoved { position, .. } => {
                self.on_cursor_moved(position.x, position.y)
            }
            WindowEvent::MouseWheel { delta, .. } => self.on_mouse_wheel(*delta),
            WindowEvent::Focused(active) => self.on_focused(*active),
            WindowEvent::CloseRequested => self.on_close_requested(),
            _ => {}
        }
    }

    /// 键事件映射核（`KeyEvent` 字段拆解形——平台私有域不可外构，
    /// headless 测试面经本入口直驱；行为=「修饰键双写（入环+快照），未映射
    /// 键计数不进环」）。
    pub fn on_key(&mut self, physical_key: PhysicalKey, state: ElementState, repeat: bool) {
        let PhysicalKey::Code(code) = physical_key else {
            self.unrouted += 1;
            return;
        };
        let Some(vk) = vk_of(code) else {
            self.unrouted += 1;
            return;
        };
        // 修饰键快照另册（键事件照常入环——键码门表含修饰键行）。
        if let Some((slot, _)) = modifier_slot(code) {
            let down = state == ElementState::Pressed;
            match slot {
                ModifierSlot::Ctrl => self.modifiers.ctrl = down,
                ModifierSlot::Shift => self.modifiers.shift = down,
                ModifierSlot::Alt => self.modifiers.alt = down,
            }
        }
        let norm = winit_key(WinitKeyInput {
            vk,
            repeat,
            pressed: state == ElementState::Pressed,
        });
        self.ring.push(InputOrigin::Winit, norm);
    }

    /// 修饰键位图映射核（E-0117④ 活读的宿主 bool 化；权威位图=事件时
    /// ModifiersState——headless 测试面同入口直驱）。
    pub fn on_modifiers(&mut self, state: winit::keyboard::ModifiersState) {
        self.modifiers = ModifierSnapshot {
            ctrl: state.control_key(),
            shift: state.shift_key(),
            alt: state.alt_key(),
        };
    }

    /// 鼠标键映射核（坐标=最近 `CursorMoved` 客户域位置，模块头边界 3；
    /// **X 键族 f3=指示位**：WM_XBUTTON* 的 HIWORD 是 XBUTTON1/2 指示位
    /// 而非 y 坐标〔公开 SDK〕——winit 无坐标面按同位形供给指示位）。
    pub fn on_mouse_input(&mut self, state: ElementState, button: MouseButton) {
        let host_btn = mouse_button_of(button);
        let (x, y) = match host_btn {
            HostMouseButton::X1 => (self.last_cursor.0, 1),
            HostMouseButton::X2 => (self.last_cursor.0, 2),
            _ => self.last_cursor,
        };
        let norm = host_mouse_button(host_btn, state == ElementState::Pressed, x, y);
        self.ring.push(InputOrigin::Winit, norm);
    }

    /// 最近 `CursorMoved` 客户域物理像素位置（HUD-EMIT-W2 R344 命中域
    /// 读面——默认 (0,0)＝首帧未动如实）。
    pub fn last_cursor(&self) -> (i32, i32) {
        self.last_cursor
    }

    /// Store the current client position without emitting an input record.
    pub fn set_cursor_position(&mut self, x: f64, y: f64) {
        self.last_cursor = (x as i32, y as i32);
    }

    /// 鼠标移动映射核（物理像素客户坐标；winit 位置=窗口客户域）。
    pub fn on_cursor_moved(&mut self, x: f64, y: f64) {
        self.set_cursor_position(x, y);
        let (x, y) = self.last_cursor;
        self.ring.push(InputOrigin::Winit, host_mouse_move(x, y));
    }

    /// 滚轮映射核（LineDelta 档→WM delta；横向档/PixelDelta=unsupported
    /// 计数——模块头边界 4）。
    pub fn on_mouse_wheel(&mut self, delta: MouseScrollDelta) {
        match delta {
            MouseScrollDelta::LineDelta(x, y) => {
                if x != 0.0 {
                    // 横向滚轮无 D7 入队面（0x20E 缺席）。
                    self.unsupported += 1;
                }
                let delta = wheel_delta_from_lines(y);
                if delta != 0 {
                    let (x, _) = self.last_cursor;
                    self.ring.push(InputOrigin::Winit, host_wheel(x, delta));
                }
            }
            MouseScrollDelta::PixelDelta(_) => self.unsupported += 1,
        }
    }

    /// 焦点映射核（WM_ACTIVATE+WM_ACTIVATEAPP 共发对）。
    pub fn on_focused(&mut self, active: bool) {
        for norm in host_focus(active) {
            self.ring.push(InputOrigin::Winit, norm);
        }
    }

    /// 关闭请求映射核（WM_CLOSE 形态；退出决策归调用方）。
    pub fn on_close_requested(&mut self) {
        self.ring.push(InputOrigin::Winit, host_close());
    }

    /// 帧装配（`InputRing::drain_frame` 单一源；`gate`=帧时激活门读数）。
    pub fn frame(
        &mut self,
        ts_ms: i32,
        gate: ActivateGate,
        send_readings: SendGateReadings,
        outbox_flush: Option<OutboxFlushSpec>,
    ) -> FrameInput {
        self.ring
            .drain_frame(ts_ms, gate, send_readings, outbox_flush)
    }

    /// 页面相位排空面（winit `WindowEvent` → 环 → 四去向路由 → 页面事件）。
    ///
    /// **与 [`Self::frame`] 互斥**：同一条环只能排空一次——页面相位（glue 屏
    /// 在位）用本面，对局相位用 `frame()`；两相位并存时由调用方按屏相位选一
    /// （相位门读点未证=U-PHASE，不自行判定）。
    ///
    /// 返回逐条（路由记录, 页面事件）；会话命令/离场链/焦点效果去向的记录同样
    /// 在返回值内（页面事件为空表），由调用方投递——本面不越权调用会话面。
    pub fn drain_page(
        &mut self,
        router: &mut InputRouter,
        rt: &mut EventRuntime,
        index: u8,
        ctx: &RouteContext,
    ) -> Vec<(RouteRecord, Vec<KbdNavEvent>)> {
        let entries = self.ring.drain_entries();
        entries
            .into_iter()
            .map(|entry| {
                let rec = router.route(entry, ctx);
                let events = apply_page(rt, index, &rec, ctx);
                (rec, events)
            })
            .collect()
    }

    /// 待排空条目数（审计面）。
    pub fn pending_len(&self) -> usize {
        self.ring.len()
    }

    /// 待排空只读视图（审计面，不消费；透传 [`InputRing::pending`]）。
    pub fn pending(&self) -> &[crate::input_ring::RingEntry] {
        self.ring.pending()
    }

    /// 修饰键快照（审计面；E-0117④ 活读 bool 化，不参门序）。
    pub fn modifiers(&self) -> ModifierSnapshot {
        self.modifiers
    }

    /// 未映射键计数。
    pub fn unrouted_count(&self) -> usize {
        self.unrouted
    }

    /// 不支持宿主事件计数。
    pub fn unsupported_count(&self) -> usize {
        self.unsupported
    }
}
