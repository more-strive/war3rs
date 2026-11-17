//! 输入环 → 四去向路由（P1 窗口与输入刀面，2026-11-16；纯消费零新取证）：
//! [`RingEntry`] 逐条判定**页面事件 / 会话命令 / 离场链 / 焦点效果**四去向，
//! 并在 `apply_*` 面把判定投递到对应消费方。
//!
//! # 为什么需要本层（既有面缺口）
//!
//! 环排空的既有两条路都只走「会话命令」一侧：`InputRing::drain` →
//! `SourcedInput::from_normalized` → `InputCommandBus::feed`（帧驱动步①）；
//! 而 glue **页面事件面**（`EventRuntime::tab_key/return_key/space_key/
//! escape_key`）此前只由 bin 侧直连 winit 键码驱动、不经环；关闭/焦点族在
//! `from_normalized` 里一律折叠成 `InputEvent::Unknown` 注记（「关闭面：退出
//! 链域」「效果域（掩码清零）」），**无任何去处**。本层补这两处：判定表在库、
//! 投递面在库，环内已有的信息不再在折叠处丢失。
//!
//! # 证据链（全部既有 E-ID，零复制）
//!
//! - **E-0094 ④**：键面只收已证 TAB/RETURN/SPACE/ESC（`evtrt::key_face`
//!   单一源）；激活链=**press→release→click**（释放才激活；重复键不构成新
//!   激活）；激活门 `flags 0x40` 位拦 + 跳表激活 type 集——
//!   **门判定不复制**：页面侧在 `EventRuntime::return_key/space_key` 内、
//!   会话侧在 `GameInputPump` 内，本层只按边沿投递；
//! - **E-0117 ④**：修饰键=消费期活读（`GetKeyState & 0xf000`），非事件流——
//!   `ModifierProbe` 记录只镜像进 [`InputRouter::modifiers`] 审计快照，不参
//!   任何门序；TAB 路由读数仍由调用方显式给（`KbdNavInput`）；
//! - **E-0174 D7**：键码门 `key_gate`（VK→引擎键码 48 行表，ESC 行
//!   `0x1B→0x200`）=ESC 键码域唯一来源；焦点三效果写方（WM_ACTIVATE→掩码
//!   清零 `DAT_6fbdaa30`／WM_ACTIVATEAPP→空闲门写 `DAT_6fb673ec`／
//!   WM_CAPTURECHANGED 守卫==0→掩码清）；WM_CLOSE 与 WM_SYSCOMMAND
//!   SC_CLOSE 入队=关闭请求两形；
//! - **E-0167 ⑥**：ESC=键码域 `0x200` → 键族分发器 → 槽21 派发
//!   （[`apply_page`] 投 `EventRuntime::escape_key`，逐屏分档由该面承载）；
//! - **E-0177 / E-0126 / E-0213 面②**：离场链三段（Ending→ScoreScreen→
//!   BackToGlue）=`SessionCommand::ExitToMenu` 单一门（[`apply_exit`]）；
//! - **E-0101 ⑥**：鼠标点击不走 hwnd 解析器——鼠标族无命令面（注记单一源
//!   =`source::no_session_note`）。
//!
//! # 相位（`RoutePhase`）=调用方上下文，不是引擎读数
//!
//! 原版「glue 屏按键走页面分发器、对局内按键走 MainPanel/命令面」的**相位门
//! 读点未在库**（未决 U-PHASE，见下），故本层**不自行判相位**：相位由调用方
//! 显式给（`Page`=glue 屏在位；`Session`=会话命令面）。给错相位的后果结构化
//! 可见（页面相位下 `SessionKey` 不投递、会话相位下 TAB/ESC 变注记），不静默。
//!
//! # 未决（登记不猜——真机运行期差异台账）
//!
//! - **U-PHASE**：相位门读点未证（原版按键进哪一侧由哪个全局/屏字段决定）。
//! - **U-REPEAT-TAB**：`WM_KEYDOWN` 自动重复对 TAB 步进的语义未证（E-0094 ④
//!   只证单次分发序）——本层**重复不步进**，登记为模型边界而非原版断言。
//! - **U-REPEAT-ACT**：激活键重复键在原版分发器逐消息处理未证（沿
//!   `GameInputPump` 同款模型：无 release 不构成新激活）。
//! - **U-ESC-EDGE**：ESC 在 KEYDOWN 还是 KEYUP 面路由未证（E-0167 ⑥ 只证键码
//!   域与槽21 派发）——本层按 KEYDOWN（与 TAB 同侧），释放/重复=注记。
//! - **U-ESC-LINK**：D7 键码门输出（`0x200`）到 glue 帧族键通道（`0x40060064`）
//!   的**物理接线**未证——本层以同值域接续（`key_gate(ESC)==ESC_KEY_CODE`），
//!   命中即投递、不命中即注记，不另有映射表。
//! - **U-FOCUS-WINIT**：焦点三效果是**引擎输入状态**（Win32 环域）的写方；
//!   winit 宿主域无同一状态实例——[`apply_focus`] 只在调用方持有
//!   [`EngineInputState`] 处执行，winit 路径保留效果判定（审计可见）而无写入。
//!   真机两路径是否等价=他机验收项（E-0204/E-0206 只读探针通道）。
//! - **U-CLOSE-SYS**：SC_CLOSE 与 WM_CLOSE 是否共用同一退出决策未证——两者
//!   都归 [`Routed::Exit`]（`sys` 区分），`apply_exit` 同门。

use crate::fdf::cframe::FrameId;
use crate::game_input::source::{
    class_of_normalized, no_session_note, InputClass, InputOrigin, ModifierSnapshot,
};
use crate::game_input::KeyKind;
use crate::game_session::{CommandResult, GameSession, SessionCommand};
use crate::glue::cases::MainMenuSlot21Route;
use crate::glue::evtrt::{
    key_face, ActivateGate, EventRuntime, KbdNavEvent, KbdNavInput, KeyFace, ESC_KEY_CODE,
};
use crate::glue::mousehit::{candidates_from_layout, menu_button_click, ClickFire, TargetChain};
use crate::input_ring::RingEntry;
use crate::window::input_wndproc::{key_gate, EngineInputState};

// ===== 相位（调用方上下文） =====

/// 路由相位（**调用方显式给**；原版相位门读点未证=U-PHASE，本层不判）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoutePhase {
    /// glue 屏在位：键走页面事件面（焦点步进/激活/ESC 槽21）。
    Page,
    /// 会话命令面：激活键投会话命令（暂停/恢复族），TAB/ESC 无该相位语义。
    Session,
}

/// 路由上下文（相位 + 投递读数；读数全为宿主/引擎外域显式输入，沿
/// `evtrt` 惯例不冒充）。
#[derive(Debug, Clone, Copy)]
pub struct RouteContext<'a> {
    pub phase: RoutePhase,
    /// 激活门读数（`pump::ui_dispatch` ③ 消费字段；页面相位投递用）。
    pub gate: ActivateGate,
    /// TAB 读数（焦点门/修饰键/兄弟序表/列表步——`KbdNavInput` 单一源）。
    /// `None`=宿主未给：页面相位 TAB 按下 → [`RouteReject::TabReadingsMissing`]。
    pub nav: Option<&'a KbdNavInput>,
    /// MainMenu 槽21 四路分流宿主态（`None`=未给 → 该屏 `HostInputPending`）。
    pub esc_route: Option<MainMenuSlot21Route>,
}

impl<'a> RouteContext<'a> {
    /// 页面相位上下文。
    pub fn page(gate: ActivateGate, nav: &'a KbdNavInput) -> Self {
        RouteContext {
            phase: RoutePhase::Page,
            gate,
            nav: Some(nav),
            esc_route: None,
        }
    }

    /// 页面相位上下文（无 TAB 读数——TAB 按下将被结构化拒绝）。
    pub fn page_without_nav(gate: ActivateGate) -> Self {
        RouteContext {
            phase: RoutePhase::Page,
            gate,
            nav: None,
            esc_route: None,
        }
    }

    /// 会话相位上下文（`gate` 仅随行承载，供调用方喂 `from_normalized`）。
    pub fn session(gate: ActivateGate) -> Self {
        RouteContext {
            phase: RoutePhase::Session,
            gate,
            nav: None,
            esc_route: None,
        }
    }

    /// 附 MainMenu 槽21 分流宿主态。
    pub fn with_esc_route(mut self, route: MainMenuSlot21Route) -> Self {
        self.esc_route = Some(route);
        self
    }
}

// ===== 去向与拒绝 =====

/// 焦点族已证效果（E-0174 D7 三写方；[`apply_focus`] 执行）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusEffect {
    /// WM_ACTIVATE → 按键掩码清零（`DAT_6fbdaa30`）。
    ButtonMaskClear,
    /// WM_ACTIVATEAPP → 空闲门写（`DAT_6fb673ec=wParam`；泵空闲门同址）。
    IdleGateWrite { value: u32 },
    /// WM_CAPTURECHANGED（守卫==0）→ 掩码清（光标坐标入队=环内面不重入）。
    CaptureMaskClear,
}

/// 路由拒绝（结构化原因——不静默吞输入）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteReject {
    /// 释放无对应按下（press→release→click 链断裂，E-0094 ④）。
    ReleaseWithoutPress(KeyFace),
    /// 鼠标释放无同钮按下在册（同钮校验拒绝面——E-0244 槽15 事件+0x14==
    /// this+0x1dc 的路由层前半）。
    MouseReleaseWithoutPress { btn: u32 },
    /// 重复键无按下态（自动重复只在按住期）。
    RepeatWithoutPress(KeyFace),
    /// 页面相位 TAB 按下但宿主未给 `KbdNavInput`（焦点门/兄弟表读数缺）。
    TabReadingsMissing,
}

/// 路由去向。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Routed {
    /// 页面相位 TAB 步进（投递→`EventRuntime::tab_key`）。
    PageFocusStep,
    /// 页面相位激活键按下：登记（press→release→click 前半，无动作）。
    Staged { face: KeyFace },
    /// 页面相位激活键释放且链完整（投递→`return_key`/`space_key`；
    /// 激活门判定在该面内，本层不复制）。
    PageActivate { face: KeyFace },
    /// 页面相位 ESC（键码=`key_gate` 输出，须 `==0x200`；投递→`escape_key`）。
    PageEscape { key_code: u32 },
    /// 页面相位鼠标按下（press→release→click 前半，无动作——目标解析归
    /// 释放侧；`btn`=掩码位下标 0..8）。
    PageMousePress { btn: u32, x: i32, y: i32 },
    /// 页面相位鼠标释放且同钮链完整（press 坐标随行——命中判定+case
    /// 分发归 [`apply_page_mouse_click`] 消费面）。
    PageMouseClick {
        btn: u32,
        press: (i32, i32),
        release: (i32, i32),
    },
    /// 会话相位键事件（投递→`SourcedInput::from_normalized`→总线/泵）。
    SessionKey { vk: u32, kind: KeyKind },
    /// 关闭请求（WM_CLOSE / SC_CLOSE）→ 离场链（投递→[`apply_exit`]）。
    Exit { sys: bool },
    /// 焦点族已证效果（投递→[`apply_focus`]）。
    Focus(FocusEffect),
    /// 结构化注记（无去向面在证——零伪造动作，文案单一源）。
    Noted { note: &'static str },
    /// 拒绝（边沿断裂/读数缺失）。
    Rejected(RouteReject),
}

/// 一条路由记录（每输入恰一条；序号 1 起单调）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RouteRecord {
    pub seq: u32,
    pub origin: InputOrigin,
    pub class: InputClass,
    pub routed: Routed,
}

impl RouteRecord {
    /// 摘要行（日志/测试直用）。
    pub fn summary(&self) -> String {
        let seq = self.seq;
        let origin = self.origin.label();
        match &self.routed {
            Routed::PageFocusStep => format!("#{seq} [{origin}] 页面 TAB 步进"),
            Routed::Staged { face } => format!("#{seq} [{origin}] {face:?} 按下登记（激活待释放）"),
            Routed::PageActivate { face } => format!("#{seq} [{origin}] {face:?} 页面激活投递"),
            Routed::PageEscape { key_code } => {
                format!("#{seq} [{origin}] ESC 键码域 0x{key_code:x} → 槽21")
            }
            Routed::PageMousePress { btn, x, y } => {
                format!("#{seq} [{origin}] 鼠标键{btn} 按下登记（{x},{y}）")
            }
            Routed::PageMouseClick {
                btn,
                press,
                release,
            } => {
                format!(
                    "#{seq} [{origin}] 鼠标键{btn} 点击（{},{})→({},{})",
                    press.0, press.1, release.0, release.1
                )
            }
            Routed::SessionKey { vk, kind } => {
                format!("#{seq} [{origin}] 会话键 vk=0x{vk:02x} {kind:?}")
            }
            Routed::Exit { sys } => format!(
                "#{seq} [{origin}] 关闭请求（{}）→ 离场链",
                if *sys { "SC_CLOSE" } else { "WM_CLOSE" }
            ),
            Routed::Focus(e) => format!("#{seq} [{origin}] 焦点效果 {e:?}"),
            Routed::Noted { note } => format!("#{seq} [{origin}] 注记：{note}"),
            Routed::Rejected(r) => format!("#{seq} [{origin}] 拒绝：{r:?}"),
        }
    }
}

// ===== 注记文案（单一源；测试钉死） =====

/// TAB 在会话相位无命令面（E-0094 ④ TAB=焦点导航域）。
pub const NOTE_TAB_SESSION: &str = "TAB=焦点导航域（E-0094④ 双链）——会话相位无命令面";
/// TAB 自动重复不步进（U-REPEAT-TAB）。
pub const NOTE_TAB_REPEAT: &str = "TAB 自动重复步进语义未证（U-REPEAT-TAB）——不步进";
/// TAB 释放无步进（TAB 语义在 KEYDOWN 侧）。
pub const NOTE_TAB_RELEASE: &str = "TAB 释放无步进（TAB 语义在 KEYDOWN 侧）";
/// 会话相位鼠标无命令面（对局内鼠标族=GameTick 只读消费面域，
/// tick_read 单位族只登记）。
pub const NOTE_MOUSE_SESSION: &str =
    "鼠标面无会话命令（E-0101⑥ 反证：鼠标点击不走 hwnd 解析器；页面相位=     press→release→click 链——E-0244 消费）";
/// 掩码门后应为单比特（0/多位形不路由——门后形状注记）。
pub const NOTE_MOUSE_MASK_SHAPE: &str = "掩码门后非单比特（形状注记不路由）";
/// ESC 在会话相位无命令面（对局内 ESC=MainPanel 状态机显式读数面）。
pub const NOTE_ESC_SESSION: &str =
    "ESC 会话相位无会话命令（对局内 ESC=MainPanel 状态机，E-0167⑥ 读数走 InputEvent::Escape 显式面）";
/// ESC 重复/释放（U-ESC-EDGE）。
pub const NOTE_ESC_NON_PRESS: &str =
    "ESC 释放/重复无新路由（U-ESC-EDGE：原版边沿侧未证，本层按 KEYDOWN）";
/// ESC 键码门不一致（域不符——不造映射）。
pub const NOTE_ESC_CODE_UNMAPPED: &str =
    "ESC 键码门无 0x200 输出（键面与键码门域不一致——不造映射）";
/// 未在库键面（E-0094 ④ 只收已证四键面）。
pub const NOTE_KEY_UNROUTED: &str = "未在库键面（E-0094④ 只收 TAB/RETURN/SPACE/ESC——不造映射）";
/// 激活键按住期重复（U-REPEAT-ACT）。
pub const NOTE_ACT_REPEAT: &str =
    "激活键重复不构成新激活（E-0094④ 激活序要求 release 完成；U-REPEAT-ACT）";
/// 修饰键探针记录（E-0117 ④ 活读非事件流）。
pub const NOTE_MODIFIER_PROBE: &str =
    "修饰键探针记录（E-0117④ 消费期活读；仅入审计快照，不参门序）";

// ===== 路由判定 =====

/// 输入路由面：持有页面相位激活键边沿态 + 修饰键审计快照 + journal。
///
/// 边沿态**只在页面相位维护**（会话相位的按下镜像=`GameInputPump` 自有，
/// 本层不二次判定——同相位只用一侧，避免双镜像漂移）。
#[derive(Debug, Default)]
pub struct InputRouter {
    seq: u32,
    /// 页面相位激活键按下态（[0]=Return / [1]=Space）。
    down: [bool; 2],
    /// 页面相位鼠标按下坐标（per-钮 0..8——同钮校验链前半；`None`=未按）。
    mouse_down: [Option<(i32, i32)>; 8],
    modifiers: ModifierSnapshot,
    journal: Vec<RouteRecord>,
}

impl InputRouter {
    pub fn new() -> Self {
        Self::default()
    }

    /// 全部路由记录（保序）。
    pub fn journal(&self) -> &[RouteRecord] {
        &self.journal
    }

    /// 修饰键审计快照（`ModifierProbe` 记录镜像；E-0117 ④ 活读 bool 化，
    /// 不参门序判定）。
    pub fn modifiers(&self) -> ModifierSnapshot {
        self.modifiers
    }

    /// 页面相位激活键按下态（审计面：release 后归零）。
    pub fn down_state(&self) -> [bool; 2] {
        self.down
    }

    /// 路由一条采集条目（判定+留痕；投递由 `apply_*` 面执行）。
    pub fn route(&mut self, entry: RingEntry, ctx: &RouteContext) -> RouteRecord {
        let class = class_of_normalized(&entry.normalized);
        let routed = self.decide(&entry, ctx);
        self.seq += 1;
        let rec = RouteRecord {
            seq: self.seq,
            origin: entry.origin,
            class,
            routed,
        };
        self.journal.push(rec);
        rec
    }

    /// 批量路由（保序；返回同序记录副本）。
    pub fn route_all(&mut self, entries: Vec<RingEntry>, ctx: &RouteContext) -> Vec<RouteRecord> {
        entries.into_iter().map(|e| self.route(e, ctx)).collect()
    }

    /// 判定核（无副作用面仅修饰键镜像与边沿态）。
    fn decide(&mut self, entry: &RingEntry, ctx: &RouteContext) -> Routed {
        use crate::game_input::source::NormalizedInput as N;
        match &entry.normalized {
            N::Key { vk, kind, .. } => self.key_route(*vk, *kind, ctx),
            N::Close { sys } => Routed::Exit { sys: *sys },
            N::FocusChange => Routed::Focus(FocusEffect::ButtonMaskClear),
            N::FocusApp { idle_gate } => {
                Routed::Focus(FocusEffect::IdleGateWrite { value: *idle_gate })
            }
            N::CaptureLost { .. } => Routed::Focus(FocusEffect::CaptureMaskClear),
            N::ModifierProbe { which, down, .. } => {
                match which {
                    0 => self.modifiers.ctrl = *down,
                    1 => self.modifiers.shift = *down,
                    2 => self.modifiers.alt = *down,
                    // which 域外（E-0117 两段体只证 0/1/2）：不写快照。
                    _ => {}
                }
                Routed::Noted {
                    note: NOTE_MODIFIER_PROBE,
                }
            }
            N::MouseButton {
                mask,
                pressed,
                x,
                y,
            } => self.mouse_route(*mask, *pressed, *x, *y, ctx),
            other => Routed::Noted {
                note: no_session_note(other),
            },
        }
    }

    /// 鼠标路由（E-0244 消费×E-0174 D7 归一化面）：页面相位 press→release→
    /// click 同钮链（槽15 同钮校验的路由层前半——按下坐标随行至释放侧）；
    /// 会话相位鼠标无命令面（对局内鼠标族=GameTick 只读消费面域）。
    fn mouse_route(
        &mut self,
        mask: u32,
        pressed: bool,
        x: i32,
        y: i32,
        ctx: &RouteContext,
    ) -> Routed {
        if ctx.phase != RoutePhase::Page {
            return Routed::Noted {
                note: NOTE_MOUSE_SESSION,
            };
        }
        // 掩码位已过 mouse_button_gate（单比特；0/多位形=注记不路由）。
        if mask == 0 || mask.count_ones() != 1 {
            return Routed::Noted {
                note: NOTE_MOUSE_MASK_SHAPE,
            };
        }
        let btn = mask.trailing_zeros();
        match (
            pressed,
            self.mouse_down.get(btn as usize).copied().flatten(),
        ) {
            (true, _) => {
                self.mouse_down[btn as usize] = Some((x, y));
                Routed::PageMousePress { btn, x, y }
            }
            (false, Some(press)) => {
                self.mouse_down[btn as usize] = None;
                Routed::PageMouseClick {
                    btn,
                    press,
                    release: (x, y),
                }
            }
            (false, None) => Routed::Rejected(RouteReject::MouseReleaseWithoutPress { btn }),
        }
    }

    fn key_route(&mut self, vk: u32, kind: KeyKind, ctx: &RouteContext) -> Routed {
        let face = key_face(vk);
        if face == KeyFace::Unrouted {
            return Routed::Noted {
                note: NOTE_KEY_UNROUTED,
            };
        }
        match ctx.phase {
            RoutePhase::Session => match face {
                KeyFace::Tab => Routed::Noted {
                    note: NOTE_TAB_SESSION,
                },
                KeyFace::Escape => Routed::Noted {
                    note: NOTE_ESC_SESSION,
                },
                // Return/Space：投会话命令面（边沿判定在泵内）。
                _ => Routed::SessionKey { vk, kind },
            },
            RoutePhase::Page => match face {
                KeyFace::Tab => match kind {
                    KeyKind::Press => {
                        if ctx.nav.is_some() {
                            Routed::PageFocusStep
                        } else {
                            Routed::Rejected(RouteReject::TabReadingsMissing)
                        }
                    }
                    KeyKind::Repeat => Routed::Noted {
                        note: NOTE_TAB_REPEAT,
                    },
                    KeyKind::Release => Routed::Noted {
                        note: NOTE_TAB_RELEASE,
                    },
                },
                KeyFace::Return | KeyFace::Space => self.activation_edge(face, kind),
                KeyFace::Escape => match kind {
                    KeyKind::Press => match key_gate(vk) {
                        // 键码门输出须落在 E-0167⑥ 键码域（同值域接续）；
                        // 物理接线未证=U-ESC-LINK。
                        Some(code) if code == ESC_KEY_CODE => Routed::PageEscape { key_code: code },
                        _ => Routed::Noted {
                            note: NOTE_ESC_CODE_UNMAPPED,
                        },
                    },
                    _ => Routed::Noted {
                        note: NOTE_ESC_NON_PRESS,
                    },
                },
                KeyFace::Unrouted => unreachable!("上段已短路"),
            },
        }
    }

    /// 激活键边沿（press 登记 → release 投递；E-0094 ④ press→release→click）。
    fn activation_edge(&mut self, face: KeyFace, kind: KeyKind) -> Routed {
        let idx = match face {
            KeyFace::Return => 0,
            KeyFace::Space => 1,
            _ => unreachable!("activation_edge 只收 Return/Space"),
        };
        match kind {
            KeyKind::Press => {
                self.down[idx] = true;
                Routed::Staged { face }
            }
            KeyKind::Repeat => {
                if self.down[idx] {
                    Routed::Noted {
                        note: NOTE_ACT_REPEAT,
                    }
                } else {
                    Routed::Rejected(RouteReject::RepeatWithoutPress(face))
                }
            }
            KeyKind::Release => {
                if self.down[idx] {
                    self.down[idx] = false;
                    Routed::PageActivate { face }
                } else {
                    Routed::Rejected(RouteReject::ReleaseWithoutPress(face))
                }
            }
        }
    }
}

// ===== 投递面（判定 → 消费方；各面零重实现） =====

/// 页面事件投递：`PageFocusStep`→`tab_key`、`PageActivate`→`return_key`/
/// `space_key`、`PageEscape`→`escape_key`；其余去向零动作（返回空表）。
///
/// 激活门（flags 0x40/type 集）与 ESC 槽21 逐屏分档的执行面全在
/// `EventRuntime` 内——本面不复制判定。
pub fn apply_page(
    rt: &mut EventRuntime,
    index: u8,
    rec: &RouteRecord,
    ctx: &RouteContext,
) -> Vec<KbdNavEvent> {
    match rec.routed {
        Routed::PageFocusStep => match ctx.nav {
            Some(nav) => rt.tab_key(index, nav),
            // 判定面已拒（TabReadingsMissing）；此处防御性零动作。
            None => Vec::new(),
        },
        Routed::PageActivate {
            face: KeyFace::Return,
        } => rt.return_key(index, &ctx.gate),
        Routed::PageActivate {
            face: KeyFace::Space,
        } => rt.space_key(index, &ctx.gate),
        Routed::PageEscape { key_code } => rt.escape_key(index, key_code, ctx.esc_route),
        _ => Vec::new(),
    }
}

/// 页面鼠标点击投递（E-0244×E-0174×E-0222 消费闭环：布局候选→topmost
/// 命中→`menu_button_click`（槽14 门/槽15 同钮校验）→fire 0x40090064/钮→
/// 帧名反查槽55 注册事件 id→`dispatch_case`=屏槽3 case 分发）。
///
/// 候选矩形=调用方供给（`render::layout_px_rects` 单一源——FrameTree 在
/// 调用方）；`enabled`=运行期 CControl 使能位（+0x1d4 bit0 无 FDF 面——
/// 显式输入）；目标=按下点 topmost 命中候选（三级目标链的调用方派生形，
/// 引擎游走体未证〔E-0244 未决①〕）；接受钮集=左键 0b1（菜单控件已证域）。
/// fire 帧无注册事件 id（裸行）→不入候选域（仅注册控件可承接）。
pub fn apply_page_mouse_click(
    rt: &mut EventRuntime,
    rec: &RouteRecord,
    rects: &[(FrameId, [f32; 4])],
    enabled: bool,
) -> Option<MouseClickOutcome> {
    let Routed::PageMouseClick {
        btn,
        press,
        release,
    } = rec.routed
    else {
        return None;
    };
    let screen = rt.mgr.current?;
    // 候选域=**槽55 注册控件帧**（普通菜单按钮面——E-0244 事实⑦：fire 经
    // 注册对到屏槽3，仅注册控件可承接；容器/装饰帧不入候选域）。
    let table = crate::fdf::slot55::bind_table_for(screen)?;
    let registered: std::collections::HashMap<&str, u32> = table
        .rows
        .iter()
        .filter_map(|r| match r {
            crate::fdf::slot55::BindRow::Fixed {
                name,
                event: Some(e),
                ..
            } => Some((*name, *e)),
            _ => None,
        })
        .collect();
    let frame_event = |frame: FrameId| -> Option<u32> {
        let name = rt.mgr.arena.body(frame).fdf_name.as_deref()?;
        registered.get(name).copied()
    };
    let candidates: Vec<_> = candidates_from_layout(rects, 0b1, enabled)
        .into_iter()
        .filter(|c| frame_event(c.frame).is_some())
        .collect();
    // 目标派生：按下点 topmost 命中（倒 painter 序首命中=调用方派生形）。
    let target = candidates
        .iter()
        .find(|c| crate::glue::mousehit::rect_contains(&c.rect, press.0 as f32, press.1 as f32))?
        .frame;
    let targets = TargetChain {
        active: Some(target),
        ..Default::default()
    };
    let fire = menu_button_click(
        &candidates,
        &targets,
        (press.0 as f32, press.1 as f32),
        (release.0 as f32, release.1 as f32),
        btn as u8,
    )?;
    let event_id = frame_event(fire.frame);
    if let Some(case) = event_id {
        rt.dispatch_case(screen, case, 0);
    }
    Some(MouseClickOutcome {
        fire,
        screen,
        case_dispatched: event_id,
    })
}

/// 鼠标点击投递结果（fire 载荷+分发账）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MouseClickOutcome {
    /// fire 载荷（事件键 0x40090064/钮/帧）。
    pub fire: ClickFire,
    /// 当前屏（分发域）。
    pub screen: u8,
    /// 已投递的屏槽3 case（None=fire 帧无注册事件 id——裸行如实）。
    pub case_dispatched: Option<u32>,
}

/// 焦点效果投递（E-0174 D7 三写方；仅调用方持有引擎输入状态时执行——
/// winit 宿主域无该状态=U-FOCUS-WINIT）。返回写入点标签（审计/测试直用）。
pub fn apply_focus(st: &mut EngineInputState, effect: FocusEffect) -> &'static str {
    match effect {
        FocusEffect::ButtonMaskClear => {
            st.button_mask = 0;
            "WM_ACTIVATE→button_mask=0（DAT_6fbdaa30）"
        }
        FocusEffect::IdleGateWrite { value } => {
            st.idle_gate = value;
            "WM_ACTIVATEAPP→idle_gate=wParam（DAT_6fb673ec）"
        }
        FocusEffect::CaptureMaskClear => {
            st.button_mask = 0;
            "WM_CAPTURECHANGED(守卫==0)→button_mask=0"
        }
    }
}

/// 离场链三段标签（E-0177 GOM 触发 → E-0126 结算屏 → 回 glue；三步原子序）。
pub const EXIT_CHAIN_STAGES: [&str; 3] = [
    "Ending（GOM 触发）",
    "ScoreScreen（SetScreen 0xc）",
    "BackToGlue（E-0126 退场族收尾）",
];

/// 离场链投递结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExitRoute {
    /// 关闭形态（true=SC_CLOSE / false=WM_CLOSE）。
    pub sys: bool,
    /// 会话提交结果（`Exited`=三段完成；`Rejected`=相位违例或已退出）。
    pub result: CommandResult,
}

impl ExitRoute {
    /// 摘要行。
    pub fn summary(&self) -> String {
        format!(
            "关闭（{}）→ 离场链三段：{:?} 结果={:?}",
            if self.sys { "SC_CLOSE" } else { "WM_CLOSE" },
            EXIT_CHAIN_STAGES,
            self.result
        )
    }
}

/// 关闭请求投递：`submit(ExitToMenu)` 单一门（离场链三段原子序在
/// `GameSession::exit_to_menu` 内，本层零重实现；每会话一次，重复关闭=
/// `Rejected("已退出…")` 结构化透传）。
pub fn apply_exit(session: &mut GameSession, rec: &RouteRecord) -> Option<ExitRoute> {
    match rec.routed {
        Routed::Exit { sys } => Some(ExitRoute {
            sys,
            result: session.submit(SessionCommand::ExitToMenu),
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_input::source::{host_close, host_focus, host_mouse_button, HostMouseButton};
    use crate::game_input::InputEvent;
    use crate::window::pump::targets::OBJ_FLAGS_NO_ACTIVATE;

    const OPEN_GATE: ActivateGate = ActivateGate {
        flags: 0,
        obj_type: 10,
    };
    const BLOCKED: ActivateGate = ActivateGate {
        flags: OBJ_FLAGS_NO_ACTIVATE,
        obj_type: 10,
    };

    fn entry(norm: crate::game_input::source::NormalizedInput) -> RingEntry {
        RingEntry {
            origin: InputOrigin::Host,
            normalized: norm,
        }
    }

    fn key(vk: u32, kind: KeyKind) -> RingEntry {
        entry(crate::game_input::source::NormalizedInput::Key {
            vk,
            kind,
            repeat: 0,
            engine_code: None,
        })
    }

    fn nav() -> KbdNavInput {
        KbdNavInput::default()
    }

    /// 键面表：四类已证键面 × 相位 × 三态——无一被静默吞（Noted 必带文案，
    /// Rejected 必带原因），且去向与相位一致。
    #[test]
    fn face_table_covers_phase_and_kind() {
        let n = nav();
        let page = RouteContext::page(OPEN_GATE, &n);
        let session = RouteContext::session(OPEN_GATE);
        for (face, vk) in [
            (KeyFace::Tab, 0x09u32),
            (KeyFace::Return, 0x0D),
            (KeyFace::Space, 0x20),
            (KeyFace::Escape, 0x1B),
        ] {
            for kind in [KeyKind::Press, KeyKind::Repeat, KeyKind::Release] {
                let mut r = InputRouter::new();
                let rec = r.route(key(vk, kind), &page);
                match rec.routed {
                    Routed::Noted { note } => assert!(!note.is_empty(), "{face:?}/{kind:?} 注记空"),
                    Routed::Rejected(_) => {}
                    Routed::PageFocusStep
                    | Routed::PageActivate { .. }
                    | Routed::PageEscape { .. }
                    // 鼠标族不入键盘遍历面（专测=input_mouse_click 套件）。
                    | Routed::PageMousePress { .. }
                    | Routed::PageMouseClick { .. } => assert_eq!(
                        rec.routed,
                        match (face, kind) {
                            (KeyFace::Tab, KeyKind::Press) => Routed::PageFocusStep,
                            (KeyFace::Return | KeyFace::Space, KeyKind::Press) => {
                                Routed::Staged { face }
                            }
                            (KeyFace::Return | KeyFace::Space, KeyKind::Release) => {
                                Routed::PageActivate { face }
                            }
                            (KeyFace::Escape, KeyKind::Press) =>
                                Routed::PageEscape { key_code: 0x200 },
                            other => panic!("意外去向 {other:?}"),
                        },
                        "{face:?}/{kind:?}"
                    ),
                    Routed::Staged { .. } | Routed::SessionKey { .. } => {}
                    Routed::Exit { .. } | Routed::Focus(_) => {
                        panic!("键输入不该产 {:?}", rec.routed)
                    }
                }
                // 会话相位：只有 Return/Space（含按下）投会话键，TAB/ESC 注记。
                let mut r = InputRouter::new();
                let rec = r.route(key(vk, kind), &session);
                match face {
                    KeyFace::Tab | KeyFace::Escape => assert!(
                        matches!(rec.routed, Routed::Noted { .. }),
                        "{face:?} 会话相位应注记：{:?}",
                        rec.routed
                    ),
                    _ => assert!(matches!(rec.routed, Routed::SessionKey { .. })),
                }
            }
        }
    }

    /// TAB 按下无读数 → 结构化拒绝（不静默 no-op）。
    #[test]
    fn tab_without_readings_is_rejected() {
        let mut r = InputRouter::new();
        let ctx = RouteContext::page_without_nav(OPEN_GATE);
        let rec = r.route(key(0x09, KeyKind::Press), &ctx);
        assert_eq!(
            rec.routed,
            Routed::Rejected(RouteReject::TabReadingsMissing)
        );
    }

    /// 激活门读数不参与页面判定（门在 `EventRuntime`/泵内）——同门态同去向。
    #[test]
    fn gate_reading_does_not_change_decision() {
        let n = nav();
        for gate in [OPEN_GATE, BLOCKED] {
            let ctx = RouteContext::page(gate, &n);
            let mut a = InputRouter::new();
            let mut b = InputRouter::new();
            assert_eq!(
                a.route(key(0x0D, KeyKind::Press), &ctx).routed,
                b.route(key(0x0D, KeyKind::Press), &ctx).routed
            );
        }
    }

    /// 焦点族三效果 + 鼠标族注记（单一源文案）。
    #[test]
    fn focus_and_pointer_families() {
        let mut r = InputRouter::new();
        let ctx = RouteContext::session(OPEN_GATE);
        let [act, app] = host_focus(false);
        assert_eq!(
            r.route(entry(act), &ctx).routed,
            Routed::Focus(FocusEffect::ButtonMaskClear)
        );
        assert_eq!(
            r.route(entry(app), &ctx).routed,
            Routed::Focus(FocusEffect::IdleGateWrite { value: 0 })
        );
        assert_eq!(
            r.route(entry(host_close()), &ctx).routed,
            Routed::Exit { sys: false }
        );
        let mouse = r.route(
            entry(host_mouse_button(HostMouseButton::Left, true, 3, 4)),
            &ctx,
        );
        assert!(matches!(mouse.routed, Routed::Noted { note } if note.contains("E-0101⑥")));
    }

    /// 修饰键探针只镜像快照（E-0117 ④ 活读），不参门序。
    #[test]
    fn modifier_probe_mirrors_snapshot_only() {
        let mut r = InputRouter::new();
        let ctx = RouteContext::session(OPEN_GATE);
        let probe = |which, vk, down| {
            entry(crate::game_input::source::NormalizedInput::ModifierProbe { which, vk, down })
        };
        r.route(probe(0, 0x11, true), &ctx);
        r.route(probe(1, 0x10, true), &ctx);
        r.route(probe(2, 0x12, false), &ctx);
        assert_eq!(
            r.modifiers(),
            ModifierSnapshot {
                ctrl: true,
                shift: true,
                alt: false
            }
        );
        r.route(probe(0, 0x11, false), &ctx);
        assert!(!r.modifiers().ctrl);
    }

    /// 焦点效果落到引擎输入状态（E-0174 D7 三写方）。
    #[test]
    fn focus_effects_write_engine_state() {
        let mut st = EngineInputState {
            button_mask: 0x1f,
            idle_gate: 1,
            ..Default::default()
        };
        apply_focus(&mut st, FocusEffect::ButtonMaskClear);
        assert_eq!(st.button_mask, 0);
        st.idle_gate = 0;
        apply_focus(&mut st, FocusEffect::IdleGateWrite { value: 1 });
        assert_eq!(st.idle_gate, 1);
        st.button_mask = 0x0f;
        apply_focus(&mut st, FocusEffect::CaptureMaskClear);
        assert_eq!(st.button_mask, 0);
    }

    /// ESC 键码接续=键码门单一源（`0x1B→0x200`），非 ESC 键不产 PageEscape。
    #[test]
    fn escape_uses_key_gate_single_source() {
        assert_eq!(key_gate(0x1B), Some(ESC_KEY_CODE));
        let n = nav();
        let ctx = RouteContext::page(OPEN_GATE, &n);
        let mut r = InputRouter::new();
        assert_eq!(
            r.route(key(0x1B, KeyKind::Press), &ctx).routed,
            Routed::PageEscape { key_code: 0x200 }
        );
        // 非 ESC 键面（字母）→ 未在库注记，绝不产 Esc 路由。
        let rec = r.route(key(0x41, KeyKind::Press), &ctx);
        assert!(matches!(rec.routed, Routed::Noted { .. }));
    }

    /// 队列折叠面与判定面一致：`drain_entries` 保序且够用（`drain` 同源）。
    #[test]
    fn ring_entries_feed_router_in_order() {
        use crate::input_ring::InputRing;
        let mut ring = InputRing::new();
        ring.push(InputOrigin::Host, host_close());
        ring.push_winit_key(crate::game_input::source::WinitKeyInput {
            vk: 0x0D,
            repeat: false,
            pressed: true,
        });
        let entries = ring.drain_entries();
        assert!(ring.is_empty());
        let n = nav();
        let ctx = RouteContext::page(OPEN_GATE, &n);
        let mut r = InputRouter::new();
        let recs = r.route_all(entries, &ctx);
        assert_eq!(recs.len(), 2);
        assert_eq!(recs[0].origin, InputOrigin::Host);
        assert_eq!(recs[1].origin, InputOrigin::Winit);
        assert!(matches!(recs[0].routed, Routed::Exit { .. }));
        assert_eq!(
            recs[1].routed,
            Routed::Staged {
                face: KeyFace::Return
            }
        );
        // 关闭与键面在页相位同样成立（去向与相位正交）。
        assert!(matches!(
            crate::game_input::source::class_of_event(&InputEvent::CancelRequest),
            InputClass::CancelRequest
        ));
    }
}
