//! 对局模式族与框选信号（E-0335 Q2 消费；纯核——模式 vt/事件臂三臂/0x1a0068
//! 布局/c9 按下主链形状）。
//!
//! # 证据链（E-0335 Q2）
//!
//! - **模式族 vt（RTTI 七跳直猎全闭，各 11 槽）**：CTargetMode=0x6f98be80、
//!   CDragSelectMode=0x6f98beb0、CDragScrollMode=0x6f98bee0、CSignalMode=
//!   0x6f98bf10；CSelectMode vt=0x6f98e0ec（slot3=0x6f3756a0＝键触发选择
//!   变更边：0x40060064 站→FUN_6f375ca0→FUN_6f379120）。基构 FUN_6f055c90
//!   写基表 vt=0x6f95651c（全引擎 ~200 个小模式基）。公共形状 {slot0=
//!   0x6f031fb0 AddRef, slot2=0x6f056af0 注册, slot3=事件臂, slot4/5=
//!   0x6f0562e0/0x6f056300, slot10=各模式（+0x28＝E-0328 取消框选槽）}。
//! - **CDragSelectMode slot3=0x6f39fd20 仅三臂**：`[事件+8]==0x1a0068`→
//!   0x6f3a6a70；`==0x400500c9`→0x6f3a4fe0；`==0x40060064`→0x6f3a1cb0；
//!   他码返 0。CDragScroll slot3=0x6f39fcd0（亦含 0x1a0068 比对）、
//!   CSignal slot3=0x6f3a0920、CTarget slot3=0x6f3a09b0。
//! - **c9 按下（`[事件+0x14]==1` 左键）→0x6f3a4fe0**：FUN_6f3ae4d0(1) 取拾取
//!   态对象→**FUN_6f373690**（点选拾取核）→命中则 FUN_6f398520（选择带公共
//!   助手）＋FUN_6f356e50。
//! - **FUN_6f373690**＝FUN_6f37a620(this,&this[0x24]) 光标下单位拾入数组
//!   （[this+0x38]=计数/[this+0x3c]=表）→逐项 TRefCnt→清 [+0x34/0x38/0x3c]→
//!   [+0x1c] 暂存→读 DAT_6fbb9e04/0c 鼠标缓存→尾段 FUN_6f379120（应用，
//!   与 [`super::selection::FN_SELECTION_APPLY`] 同址单一源）。
//! - **拖拽完成信号 0x1a0068**：发送方=CWorldFrameWar3 slot14（FUN_6f367c70，
//!   [`super::layout_anchors::wf_slots::SLOT14_SIGNAL_ASSEMBLY`]）——result==2
//!   臂构造事件（`[+0x10]=按键位、[+0x14]/[+0x1c]=矩形两角、[+0x24/+0x28]=
//!   坐标、[+0x30]`）经自家 vt slot4 注入模式链。**消费方=0x6f3a6a70**：
//!   `[事件+0x28]==1`（左键拖拽）→**FUN_6f373ac0**（[CGameUI+0x24c]
//!   CSelectionManager、&[事件+0x14]、&[事件+0x1c]、[事件+0x10]）→
//!   FUN_6f379120 应用框选。0x1a0068 dword 站恰 10（摘要 B 节）。
//! - **FUN_6f379120 六宿主**（E8 站恰 7）：0x6f372a90（空快照重选包装）、
//!   0x6f373690（点选/框选核）、0x6f375ca0（CSelectMode 键臂）、0x6f379560、
//!   0x6f379b40（组唤回，在档）、0x6f39a0e0。
//!
//! # 边界（未证不实现）
//!
//! - FUN_6f366950 光标类判定内层与 FUN_6f373ac0→FUN_6f373690 的矩形→单位
//!   过滤段（FUN_6f37a620 内层）＝增补 Q4 沿留（[`super::pickup`] 只承载
//!   已证谓词层）。
//! - slot5 链各模式注册序未逐（E-0335 沿留）——本面不建模注册序。
//! - CSignalMode/CTargetMode/CDragScrollMode 的 slot3 臂级逐句未取（仅 vt
//!   与 0x1a0068 比对在档）——三臂表只锁 CDragSelectMode。

use super::selection::FN_SELECTION_APPLY;

/// 拖拽完成信号码（0x1a0068）。
pub const SIG_DRAG_COMPLETE: u32 = 0x1a_0068;

/// 四模式族 vt（各 11 槽；顺序＝CTarget/CDragSelect/CDragScroll/CSignal）。
pub const MODE_VTS: [u32; 4] = [0x6f98_be80, 0x6f98_beb0, 0x6f98_bee0, 0x6f98_bf10];
/// CSelectMode vt（键触发选择变更边宿主）。
pub const CSELECT_MODE_VT: u32 = 0x6f98_e0ec;
/// 模式基构（FUN_6f055c90）与基表 vt（0x6f95651c；全引擎小模式基）。
pub const FN_MODE_BASE_CTOR: u32 = 0x6f05_5c90;
pub const MODE_BASE_VT: u32 = 0x6f956_51c;

/// 各模式 slot3 事件臂体（顺序对齐 [`MODE_VTS`]；CDragSelect 三臂表已闭）。
pub const MODE_SLOT3_ARMS: [u32; 4] = [0x6f3a_09b0, 0x6f39_fd20, 0x6f39_fcd0, 0x6f3a_0920];
/// CSelectMode slot3（0x6f3756a0）。
pub const CSELECT_SLOT3: u32 = 0x6f37_56a0;
/// CSelectMode 键臂中继（0x40060064 站→FUN_6f375ca0→FUN_6f379120）。
pub const FN_CSELECT_KEY_RELAY: u32 = 0x6f37_5ca0;

/// CDragSelectMode slot3 三臂（码→臂体；他码返 0=不消费）。
pub const DRAG_SELECT_SLOT3_BODY: u32 = 0x6f39_fd20;
/// CDragSelectMode vt[10]＝取消框选槽体（0x6f3908f0；E-0328 取消框选槽
/// +0x28 域）。
pub const DRAG_SELECT_SLOT10_CANCEL: u32 = 0x6f39_08f0;
pub const DRAG_SELECT_ARMS: [(u32, u32); 3] = [
    (SIG_DRAG_COMPLETE, 0x6f3a_6a70),
    (super::router_arms::mouse_codes::C9_PRESS, 0x6f3a_4fe0),
    (super::router_arms::key_codes::ESC_MAIN, 0x6f3a_1cb0),
];

/// c9 按下臂链锚（0x6f3a4fe0）。
pub const FN_C9_PRESS_ARM: u32 = 0x6f3a_4fe0;
/// 拾取态对象取用（FUN_6f3ae4d0(1)）。
pub const FN_PICK_STATE_FETCH: u32 = 0x6f3a_e4d0;
/// 点选拾取核（FUN_6f373690）。
pub const FN_POINT_SELECT_CORE: u32 = 0x6f37_3690;
/// 选择带公共助手（FUN_6f398520；E8 站 16 全在选择带）。
pub const FN_SELECT_BAND_HELPER: u32 = 0x6f39_8520;
/// 点选后副站（FUN_6f356e50）。
pub const FN_POINT_SELECT_AFTER: u32 = 0x6f35_6e50;
/// 框选应用宿主（FUN_6f373ac0；[CGameUI+0x24c] CSelectionManager 宿主域）。
pub const FN_DRAG_APPLY: u32 = 0x6f37_3ac0;
/// 拖拽完成消费臂（0x6f3a6a70）。
pub const FN_DRAG_COMPLETE_CONSUMER: u32 = 0x6f3a_6a70;
/// ESC 臂体（0x6f3a1cb0）。
pub const FN_ESC_ARM: u32 = 0x6f3a_1cb0;
/// 空快照重选包装（FUN_6f372a90；六宿主之一）。
pub const FN_EMPTY_SNAPSHOT_RESELECT: u32 = 0x6f37_2a90;

/// CSelectionManager 宿主域（[CGameUI+0x24c]；E-0193d 槽号×4 规则 +0x93）。
pub const CGAMEUI_SELECTION_FIELD: u32 = 0x24c;

/// 0x1a0068 事件布局域偏移（发送方 slot14 result==2 臂构造形）。
pub mod sig_layout {
    /// `[+0x10]`＝按键位。
    pub const KEY_BIT_OFF: u32 = 0x10;
    /// `[+0x14]`＝矩形角 A（x）。
    pub const RECT_A_OFF: u32 = 0x14;
    /// `[+0x1c]`＝矩形角 B。
    pub const RECT_B_OFF: u32 = 0x1c;
    /// `[+0x24]/[+0x28]`＝坐标 (x,y)。
    pub const PT_OFF: u32 = 0x24;
    /// `[+0x30]`＝尾字（业务语义未证，按域承载）。
    pub const TAIL_OFF: u32 = 0x30;
}

/// 0x1a0068 事件快照（构造域显式承载——发送方 slot14 的 result==2 臂产物；
/// f32 域按值读写）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DragCompleteEvent {
    /// `[+0x10]` 按键位（==1＝左键拖拽）。
    pub key_bit: u32,
    /// `[+0x14]` 矩形角 A (x,y)。
    pub rect_a: (f32, f32),
    /// `[+0x1c]` 矩形角 B (x,y)。
    pub rect_b: (f32, f32),
    /// `[+0x24]/[+0x28]` 坐标 (x,y)。
    pub pt: (f32, f32),
    /// `[+0x30]` 尾字。
    pub tail: u32,
}

impl DragCompleteEvent {
    /// 消费门（0x6f3a6a70 臂）：`[事件+0x28]==1`（坐标 y 位型==1.0 拖拽）。
    pub fn consumer_gate(&self) -> bool {
        self.pt.1 == 1.0
    }

    /// 消费链形状（门过→FUN_6f373ac0（selmgr、&rect_a、&rect_b、按键位）→
    /// FUN_6f379120）；门不过=不消费（返 None）。selmgr=宿主显式输入。
    pub fn consume(&self, selmgr: u32) -> Option<DragApplyRecord> {
        if !self.consumer_gate() {
            return None;
        }
        Some(DragApplyRecord {
            selmgr,
            rect_a: self.rect_a,
            rect_b: self.rect_b,
            key_bit: self.key_bit,
            apply_fn: FN_DRAG_APPLY,
            selection_apply: FN_SELECTION_APPLY,
        })
    }
}

/// FUN_6f373ac0 调用形状账（实参序＝(selmgr, &[+0x14], &[+0x1c], [+0x10])）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DragApplyRecord {
    pub selmgr: u32,
    pub rect_a: (f32, f32),
    pub rect_b: (f32, f32),
    pub key_bit: u32,
    pub apply_fn: u32,
    pub selection_apply: u32,
}

/// c9 按下臂形状（0x6f3a4fe0）：`[事件+0x14]==1`（左键）才走拾取核。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PressArmShape {
    /// `[事件+0x14]` 钮掩码。
    pub bits: u32,
}

impl PressArmShape {
    /// 左键按下判定（==1）。
    pub fn is_left_press(&self) -> bool {
        self.bits == 1
    }

    /// 按下链形状账（FUN_6f3ae4d0(1)→FUN_6f373690→命中→FUN_6f398520+
    /// FUN_6f356e50）；命中=FUN_6f373690 拾取核产出（[`super::pickup`]
    /// 消费）——此处只记链边不判命中。
    pub fn chain(&self) -> Option<PressChainRecord> {
        if !self.is_left_press() {
            return None;
        }
        Some(PressChainRecord {
            pick_state_fetch: FN_PICK_STATE_FETCH,
            point_select_core: FN_POINT_SELECT_CORE,
            band_helper: FN_SELECT_BAND_HELPER,
            after: FN_POINT_SELECT_AFTER,
            selection_apply: FN_SELECTION_APPLY,
        })
    }
}

/// c9 按下链边账。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PressChainRecord {
    pub pick_state_fetch: u32,
    pub point_select_core: u32,
    pub band_helper: u32,
    pub after: u32,
    pub selection_apply: u32,
}

/// FUN_6f373690 点选核的域读点（raw 字面偏移；拾取数组域）。
pub mod point_select_layout {
    /// `[this+0x34]`（清零域之一/暂存邻域）。
    pub const SCRATCH_OFF: u32 = 0x34;
    /// `[this+0x38]`＝拾取数组计数。
    pub const COUNT_OFF: u32 = 0x38;
    /// `[this+0x3c]`＝拾取数组表。
    pub const TABLE_OFF: u32 = 0x3c;
    /// `[this+0x1c]`＝暂存域。
    pub const STASH_OFF: u32 = 0x1c;
    /// `[this+0x24]`＝FUN_6f37a620 出参基址（&this[0x24]＝字节 +0x90）。
    pub const PICKUP_OUT_BASE: u32 = 0x24;
    /// 光标缓存读点（DAT_6fbb9e04/0c——ca 臂坐标缓存同源）。
    pub const CURSOR_CACHE: u32 = 0x6fbb_9e04;
}

/// FUN_6f379120 六宿主清单（E8 站恰 7 的宿主域；审计面）。
pub const SELECTION_APPLY_HOSTS: [u32; 6] = [
    0x6f37_2a90, // 空快照重选包装
    0x6f37_3690, // 点选/框选核
    0x6f37_5ca0, // CSelectMode 键臂中继
    0x6f37_9560,
    0x6f37_9b40, // 组唤回（在档）
    0x6f39_a0e0,
];

/// 模式 slot3 分派核（CDragSelectMode 形：三臂表逐项对拍，他码返 None）。
/// `code`=[事件+8]。
pub fn drag_select_slot3_dispatch(code: u32) -> Option<u32> {
    DRAG_SELECT_ARMS
        .iter()
        .find(|(c, _)| *c == code)
        .map(|&(_, body)| body)
}

// ─────────────────────────
// 三模式 slot3 臂表（INPUT-EV3 Q1 消费，2026-12-07 INPUT-W3）
// ─────────────────────────

/// 信号抬起码（0x1a0064；`CSpriteClickEvent`，slot14 `result==1` 非 `'+wgh'` 分支；
/// 常量名沿 INPUT-W3 旧名保留以兼容既有消费方，语义按 E-0313 INPUT-FHDRV-EV2 §E 勘正）。
pub const SIG_BUTTON_RELEASE: u32 = 0x1a_0064;
/// 信号按键码（0x1a0065；`CGhostSpriteClickEvent`，slot14 `result==1` 经 `FUN_6f1fdaa0('+wgh')`
/// 分流由 ctor `0x6f35edb0` `@0x6f367f6e` 构造；旧注释「命令卡按钮按下信号」已按
/// E-0313 INPUT-FHDRV-EV2 §B/§E/§G 勘正，常量名保留兼容 [`super::handler_stack`]）。
pub const SIG_BUTTON_PRESS: u32 = 0x1a_0065;

/// CDragScrollMode slot3（0x6f39fcd0）臂表（INPUT-EV3 Q1 逐项；**档面标
/// 「五臂」而列名恰四——第五臂未转录＝登记**，表按列名四项落）。
pub const DRAG_SCROLL_ARMS: [(u32, u32); 4] = [
    (SIG_BUTTON_RELEASE, 0x6f3a_5da0),
    (SIG_BUTTON_PRESS, 0x6f3a_0f50),
    (SIG_DRAG_COMPLETE, 0x6f3a_6a00),
    (super::router_arms::mouse_codes::C9_PRESS, 0x6f3a_4fa0),
];

/// CSignalMode slot3（0x6f3a0920）臂表（五项；0x10064/0x40060064 为档面
/// 字面码原样）。
pub const SIGNAL_ARMS: [(u32, u32); 5] = [
    (SIG_BUTTON_RELEASE, 0x6f3a_5df0),
    (0x0001_0064, 0x6f3a_4aa0),
    (SIG_BUTTON_PRESS, 0x6f3a_0fa0),
    (SIG_DRAG_COMPLETE, 0x6f3a_0250),
    (super::router_arms::key_codes::ESC_MAIN, 0x6f3a_1f00),
];

/// CTargetMode slot3（0x6f3a09b0）臂表（六项；0x10064/0x30064/0x30065 为
/// 档面字面码原样）。
pub const TARGET_ARMS: [(u32, u32); 6] = [
    (0x0001_0064, 0x6f3a_4af0),
    (0x0003_0064, 0x6f39_f3e0),
    (0x0003_0065, 0x6f3a_1aa0),
    (super::router_arms::mouse_codes::C9_PRESS, 0x6f3a_5530),
    (super::router_arms::mouse_codes::CA_MOVE, 0x6f3a_1920),
    (SIG_BUTTON_RELEASE, 0x6f3a_0a14),
];

/// 模式身份（臂表选择键；与 [`MODE_SLOT3_ARMS`] 位序对齐）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModeKind {
    Target,
    DragSelect,
    DragScroll,
    Signal,
}

/// 模式对象 slot3 分派（三模式臂表查臂；他码返 None＝不消费返 0 形）。
/// CDragSelect 走 [`drag_select_slot3_dispatch`] 同表。
pub fn dispatch_mode_arm(kind: ModeKind, code: u32) -> Option<u32> {
    let table: &[(u32, u32)] = match kind {
        ModeKind::Target => &TARGET_ARMS,
        ModeKind::DragSelect => &DRAG_SELECT_ARMS,
        ModeKind::DragScroll => &DRAG_SCROLL_ARMS,
        ModeKind::Signal => &SIGNAL_ARMS,
    };
    table
        .iter()
        .find(|(c, _)| *c == code)
        .map(|&(_, body)| body)
}

// ─────────────────────────
// 三模式 Hover 事件注册/注销对称对（E-0313 INPUT-FHDRV-EV2 C-EV2-3 消费）
// ─────────────────────────

/// `CBuildMode` vt（`0x6f99556c`）。
pub const CBUILD_MODE_VT: u32 = 0x6f99_556c;
/// `CGameUI` ctor 初始为 `CSelectMode` 注册 `0x1a0066`/`0x1a0067` 的站址（`0x6f349fa0`）。
pub const CGAMEUI_CTOR_INIT_HOVER_REG: (u32, u32, u32) = (0x6f34_9fa0, 0x6f34_b6af, 0x6f34_b6ca);
/// 缓存坐标重跑拾取体（`FUN_6f36f210`，由 `CSelectMode::slot9` 尾部 `@0x6f372611` 调用）。
pub const FN_REPICK_CACHED_CURSOR: u32 = 0x6f36_f210;

/// 单个模式的 hover 事件注册/注销对称对与 `slot3` 跳表锚。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HoverModeRegistrationSpec {
    pub mode_name: &'static str,
    pub vt: u32,
    pub activate_fn: u32,
    pub deactivate_fn: u32,
    pub slot3_jumptable: u32,
    pub handler_sprite_track: u32,
    pub handler_ghost_track: u32,
    /// `CTargetMode::slot9` 激活时兼置 `[wf+0x1c4]=1`。
    pub sets_wf_f1c4_on_activate: bool,
    /// `CSelectMode::slot9` 激活尾部经 `FUN_6f36f210` 按缓存坐标重跑拾取。
    pub repicks_on_activate: bool,
}

/// 三模式 hover 事件注册/注销对称对静态表（`CSelectMode` / `CTargetMode` / `CBuildMode`）。
pub const HOVER_MODE_REGISTRATIONS: [HoverModeRegistrationSpec; 3] = [
    HoverModeRegistrationSpec {
        mode_name: "CSelectMode",
        vt: CSELECT_MODE_VT,
        activate_fn: 0x6f37_2590,
        deactivate_fn: 0x6f37_3400,
        slot3_jumptable: 0x6f37_57ec,
        handler_sprite_track: 0x6f37_75c0,
        handler_ghost_track: 0x6f37_5a60,
        sets_wf_f1c4_on_activate: false,
        repicks_on_activate: true,
    },
    HoverModeRegistrationSpec {
        mode_name: "CTargetMode",
        vt: MODE_VTS[0],
        activate_fn: 0x6f38_c070,
        deactivate_fn: 0x6f39_0c40,
        slot3_jumptable: 0x6f3a_0a80,
        handler_sprite_track: 0x6f3a_5e40,
        handler_ghost_track: 0x6f3a_1620,
        sets_wf_f1c4_on_activate: true,
        repicks_on_activate: false,
    },
    HoverModeRegistrationSpec {
        mode_name: "CBuildMode",
        vt: CBUILD_MODE_VT,
        activate_fn: 0x6f3c_33e0,
        deactivate_fn: 0x6f3c_2a90,
        slot3_jumptable: 0x6f3c_2cfc,
        handler_sprite_track: 0x6f3c_3210,
        handler_ghost_track: 0x6f3c_2e80,
        sets_wf_f1c4_on_activate: false,
        repicks_on_activate: false,
    },
];

/// 模式激活/退栈在 `CWorldFrameWar3` 事件表上维护的 hover 监听状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HoverModeLifecycle {
    pub sprite_track_registered: bool,
    pub ghost_track_registered: bool,
    pub wf_f1c4: bool,
    pub repick_requested: bool,
    pub cleared_hover_on_zero_f1c0: bool,
}

impl HoverModeLifecycle {
    /// 激活指定模式：注册 `0x1a0066`/`0x1a0067`；`CSelectMode` 按 `[wf+0x1c0]` 门决定是否清
    /// 旧 hover（`FUN_6f36c240`）并在尾部触发 `FUN_6f36f210` 重拾取；`CTargetMode` 兼置
    /// `[wf+0x1c4]=1`。
    pub fn activate(&mut self, spec: &HoverModeRegistrationSpec, wf_f1c0: u32) {
        self.cleared_hover_on_zero_f1c0 = spec.vt == CSELECT_MODE_VT && wf_f1c0 == 0;
        self.sprite_track_registered = true;
        self.ghost_track_registered = true;
        if spec.sets_wf_f1c4_on_activate {
            self.wf_f1c4 = true;
        }
        self.repick_requested = spec.repicks_on_activate;
    }

    /// 退栈/注销指定模式：从 `wf` 事件表对称注销 `0x1a0066`/`0x1a0067`。
    pub fn deactivate(&mut self, _spec: &HoverModeRegistrationSpec) {
        self.sprite_track_registered = false;
        self.ghost_track_registered = false;
        self.repick_requested = false;
        self.cleared_hover_on_zero_f1c0 = false;
    }
}

// ─────────────────────────
// CSelectMode slot3 臂表（E-0213 全表机读·CTRLGROUP-W2 R583 消费＝
// 组唤回运行期接线·事件管线面）
// ─────────────────────────

/// CSelectMode slot3 事件路由器（FUN_6f3756a0·vt 0x6f98e0ec·
/// .?AVCSelectMode@@·COL 0x6fa87248·[0x6f3756a0,0x6f375808) 360B/150 条）。
pub const SELECT_MODE_ROUTER: u32 = 0x6f37_56a0;
/// 前置门（FUN_6f30df40(0)＝观察槽发起者字节读〔slot×0x304+0x2dd〕·
/// e0231 在档语义·返 al==0xff 才分发，否则路由器返 1 不分发）。
pub const SELECT_MODE_GATE: u32 = 0x6f30_df40;
/// 前置门通过值（al==0xff＝UI 本地槽·e0231ad「0xff=UI 本地」join）。
pub const SELECT_MODE_GATE_PASS: u8 = 0xff;
/// 直臂 9 项（事件 id→臂体·e0213 路由全表逐项）。
pub const SELECT_MODE_ARMS: [(u32, u32); 9] = [
    (0x0001_0064, 0x6f37_6d70),
    (0x0003_0064, 0x6f37_5500),
    (0x0003_0065, 0x6f37_6170),
    (0x0003_0066, 0x6f37_7c80),
    (0x0003_0067, 0x6f37_5220),
    (0x0005_0065, 0x6f37_5ca0),
    (0x0005_006e, 0x6f37_7cf0),
    // 事件总处理体（super::ctrlgroup::FN_CSELECT_EVENT_HANDLER 同体）。
    (0x4006_0064, 0x6f37_6360),
    (0x4006_0066, 0x6f37_6c60),
];
/// 跳表段基址（@0x6f3757ec·键 0x1a0064..0x1a0068 五项线性）。
pub const SELECT_MODE_JT_BASE: u32 = 0x6f37_57ec;
/// 跳表段五项（0x1a0064..0x1a0068→臂体·逐项）。
pub const SELECT_MODE_JT_ARMS: [(u32, u32); 5] = [
    (0x001a_0064, 0x6f37_7400),
    (0x001a_0065, 0x6f37_5810),
    (0x001a_0066, 0x6f37_75c0),
    (0x001a_0067, 0x6f37_5a60),
    (0x001a_0068, 0x6f37_7b90),
];
/// 缺省臂（其余事件 id 落点·e0333:288 相机移动体同体）。
pub const SELECT_MODE_DEFAULT_ARM: u32 = 0x6f3a_0250;

/// CSelectMode slot3 路由（FUN_6f3756a0 形·与四模式 `dispatch_mode_arm`
/// 「他码返 None」形不同——CSelectMode 其余码走缺省臂）：
/// `gate_passed`=前置门读数（FUN_6f30df40(0)==0xff）显式承载；未过→
/// `None`＝路由器返 1 不分发形；直臂/跳表段查表命中→`Some(臂体)`；
/// 其余→`Some(SELECT_MODE_DEFAULT_ARM)`。
pub fn select_mode_route(gate_passed: bool, code: u32) -> Option<u32> {
    if !gate_passed {
        return None;
    }
    if let Some((_, body)) = SELECT_MODE_ARMS.iter().find(|(c, _)| *c == code) {
        return Some(*body);
    }
    if let Some((_, body)) = SELECT_MODE_JT_ARMS.iter().find(|(c, _)| *c == code) {
        return Some(*body);
    }
    Some(SELECT_MODE_DEFAULT_ARM)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// CDragSelectMode slot3 三臂（0x1a0068/0x400500c9/0x40060064）与他码零。
    #[test]
    fn drag_select_three_arms() {
        assert_eq!(
            drag_select_slot3_dispatch(SIG_DRAG_COMPLETE),
            Some(0x6f3a_6a70)
        );
        assert_eq!(
            drag_select_slot3_dispatch(crate::game_input::router_arms::mouse_codes::C9_PRESS),
            Some(0x6f3a_4fe0)
        );
        assert_eq!(
            drag_select_slot3_dispatch(crate::game_input::router_arms::key_codes::ESC_MAIN),
            Some(0x6f3a_1cb0)
        );
        assert_eq!(drag_select_slot3_dispatch(0x4005_00cc), None, "他码返 0");
        assert_eq!(drag_select_slot3_dispatch(0), None);
    }

    /// 0x1a0068 消费门（[事件+0x28]==1）与消费链形状。
    #[test]
    fn drag_complete_consumer_gate_and_chain() {
        let hit = DragCompleteEvent {
            key_bit: 1,
            rect_a: (10.0, 20.0),
            rect_b: (30.0, 40.0),
            pt: (1.5, 1.0),
            tail: 0,
        };
        assert!(hit.consumer_gate());
        let rec = hit.consume(0x24C0).expect("门过");
        assert_eq!(rec.selmgr, 0x24C0);
        assert_eq!(rec.rect_a, (10.0, 20.0));
        assert_eq!(rec.rect_b, (30.0, 40.0));
        assert_eq!(rec.apply_fn, FN_DRAG_APPLY);
        // 选择应用体=selection 域单一源（不复制锚）。
        assert_eq!(rec.selection_apply, FN_SELECTION_APPLY);
        // 门不过（y 位型≠1.0）。
        let miss = DragCompleteEvent {
            pt: (1.5, 2.0),
            ..hit
        };
        assert!(!miss.consumer_gate());
        assert!(miss.consume(0x24C0).is_none());
    }

    /// c9 按下臂形状（[事件+0x14]==1 才走链）。
    #[test]
    fn press_arm_left_gate() {
        let left = PressArmShape { bits: 1 };
        assert!(left.is_left_press());
        let chain = left.chain().expect("左键出链");
        assert_eq!(chain.point_select_core, FN_POINT_SELECT_CORE);
        assert_eq!(chain.selection_apply, FN_SELECTION_APPLY);
        let right = PressArmShape { bits: 2 };
        assert!(!right.is_left_press());
        assert!(right.chain().is_none());
        let none = PressArmShape { bits: 0 };
        assert!(none.chain().is_none());
    }

    /// 模式族锚自洽：四 vt 各异、slot3 臂表位序对齐、选择应用宿主含点选核。
    #[test]
    fn mode_anchors_shape() {
        assert_eq!(MODE_VTS.len(), 4);
        assert_eq!(MODE_SLOT3_ARMS.len(), 4);
        // 四 vt 互异。
        for i in 0..MODE_VTS.len() {
            for j in (i + 1)..MODE_VTS.len() {
                assert_ne!(MODE_VTS[i], MODE_VTS[j]);
            }
        }
        // CDragSelectMode slot3（位序 1）＝三臂表宿主。
        assert_eq!(MODE_SLOT3_ARMS[1], DRAG_SELECT_SLOT3_BODY);
        // 六宿主含点选核与组唤回（组唤回=selection 域在档锚）。
        assert!(SELECTION_APPLY_HOSTS.contains(&FN_POINT_SELECT_CORE));
        assert!(SELECTION_APPLY_HOSTS.contains(&crate::game_input::selection::FN_GROUP_RECALL_UI));
        assert_eq!(SELECTION_APPLY_HOSTS.len(), 6);
    }

    /// 三模式臂表（INPUT-EV3 Q1 逐项）：0x1a0065 注入臂归属、字面码原样、
    /// 他码返 None。
    #[test]
    fn mode_arm_tables_ev3() {
        use crate::game_input::router_arms::{key_codes, mouse_codes};
        // CDragScroll 四臂（档面「五臂」列名四——登记注记在常量上）。
        assert_eq!(DRAG_SCROLL_ARMS.len(), 4);
        assert_eq!(
            dispatch_mode_arm(ModeKind::DragScroll, SIG_BUTTON_PRESS),
            Some(0x6f3a_0f50)
        );
        assert_eq!(
            dispatch_mode_arm(ModeKind::DragScroll, SIG_BUTTON_RELEASE),
            Some(0x6f3a_5da0)
        );
        assert_eq!(
            dispatch_mode_arm(ModeKind::DragScroll, SIG_DRAG_COMPLETE),
            Some(0x6f3a_6a00)
        );
        assert_eq!(
            dispatch_mode_arm(ModeKind::DragScroll, mouse_codes::C9_PRESS),
            Some(0x6f3a_4fa0)
        );
        // CSignal 五臂。
        assert_eq!(SIGNAL_ARMS.len(), 5);
        assert_eq!(
            dispatch_mode_arm(ModeKind::Signal, SIG_BUTTON_PRESS),
            Some(0x6f3a_0fa0)
        );
        assert_eq!(
            dispatch_mode_arm(ModeKind::Signal, 0x0001_0064),
            Some(0x6f3a_4aa0)
        );
        assert_eq!(dispatch_mode_arm(ModeKind::Signal, 0x0003_0064), None);
        // CTarget 六臂。
        assert_eq!(TARGET_ARMS.len(), 6);
        assert_eq!(
            dispatch_mode_arm(ModeKind::Target, 0x0003_0065),
            Some(0x6f3a_1aa0)
        );
        assert_eq!(
            dispatch_mode_arm(ModeKind::Target, mouse_codes::CA_MOVE),
            Some(0x6f3a_1920)
        );
        assert_eq!(
            dispatch_mode_arm(ModeKind::Target, SIG_BUTTON_RELEASE),
            Some(0x6f3a_0a14)
        );
        assert_eq!(
            dispatch_mode_arm(ModeKind::Target, key_codes::ESC_MAIN),
            None,
            "CTarget 无 ESC 臂（档面列名六项不含）"
        );
        // 两信号码互异且与拖拽码不撞。
        assert_ne!(SIG_BUTTON_PRESS, SIG_BUTTON_RELEASE);
        assert_ne!(SIG_BUTTON_PRESS, SIG_DRAG_COMPLETE);
    }
}
