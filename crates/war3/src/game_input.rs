//! 输入事件 → 会话命令泵（消费刀·持续循环班：把输入事件接入
//! [`GameSession::submit`] 命令面）。
//!
//! 证据（全部在库，零新取证；证据契约表=[`INPUT_CONTRACT`]）：
//! - **E-0094**（线四键盘激活链：分发器激活门=flags 0x40 位拦 + 跳表
//!   type∈{6,10,0x10,0x14} 激活路 → 槽7 → **press→release→click** 顺序
//!   组合〔`ctrlrt::key_activate`〕→ fire → 屏槽3 case 分发；键面只收
//!   已证 TAB/RETURN/SPACE/ESC——`evtrt::key_face` 归类，不在库不造）；
//! - **E-0101**（fire 起源链：fire 入口=控件槽4 守卫 → 桶走查
//!   `FUN_6f056340` → 观察者槽3（载荷=槽55 注册事件号）；事实⑥ 鼠标
//!   路径反证——鼠标点击不走 hwnd 解析器，**本泵不建鼠标坐标面**）；
//! - **E-0210**（命令域：子码 0x01=Pause/0x02=Unpause ∈ 70 码全表；命令码
//!   =`0x000a0000|子码`；泵 case 表/实时门 {0x01,0x02,0x06} 惰门
//!   （`[env+0x2a8]` 封锁许可位，`RealtimeAdmit::WhenIdle`））；
//! - **E-0213**（面②暂停命令对：切换钮 `FUN_6f3a53b0` **`CMP [this+0x170],0`
//!   翻转二选一汇编定案**——0→栈构 Pause{+8=0xa0001,+0x14=1}调
//!   `FUN_6f27df60` / 非 0→栈构 Unpause{+8=0xa0002,+0x14=2}调
//!   `FUN_6f3496b0`；发送门/预算/构造形状全在 [`crate::camstate`] 刀3/19；
//!   面③平移 tick 链与面四三门链冻结锚=[`Family::CameraPanTick`] 节）；
//! - 相邻在库（引用不重复取证）：**E-0167⑤/⑥**（对局内 EscMenu 三 Panel
//!   case 表+MainPanel `0x40060064` 支=`FUN_6f3a1d30` ESC(0x200)/0x309
//!   状态机分流；ESC 三段接线=帧族键通道域）与 **E-0192**（MainPanel
//!   case0 `PauseButton` → `FUN_6f3a53b0`）经 [`crate::glue::cases`]
//!   `ESC_MAIN_CASES`/`ESC_ROUTE_BY_STATE` 单一源消费。
//!
//! 输入面边界（勿越）：
//! 1. 宿主/OS 读数（激活门 flags/type、+0x170 面板态、平移使能门等）一律
//!    **显式输入承载**（沿 `evtrt` 惯例），不冒充宿主读数；
//! 2. 鼠标坐标→命令面不建（E-0101⑥ 反证；任务禁猜鼠标坐标转换）；
//! 3. 单位选择/路径寻路（UnitOrder* 族 0x10-0x1e）不在本刀——输入起源
//!    未闭合（任务禁猜），不实现；
//! 4. 无会话命令面的输入（ESC/取消=对局内 UI 域操作）**不进 submit**，
//!    结构化记录去向+注记（[`InputReject::NoSessionCommand`]）。

use crate::camstate::{self, pause_vtables};
use crate::game_session::{CommandResult, GameSession, SessionCommand};
use crate::glue::evtrt::{key_face, ActivateGate, KeyFace};
use crate::netcmd::{self, RealtimeAdmit};
use crate::window::pump::{is_activate_type, targets::OBJ_FLAGS_NO_ACTIVATE};

// ===== 子模块（输入与命令域窗口·队列刀，2026-11-14） =====

/// 能力按钮事件臂与派发合同（E-0335 INPUT-EV2 增补 Q1 消费，2026-12-06
/// INPUT-W——CAbilityButton 基类语义＋键表走查＋刷新侧链锚）。
pub mod ability_button;
/// CAbilityButton 派生类 +0x340/+0x344 覆写（E-0335 INPUT-EV3 增补 Q8 消费，
/// 2026-12-07 INPUT-W3——92 派生类普查分型＋基 no-op＋Spell/Aura/InProgress
/// 三型 +0x340 逐句）。
pub mod ability_override;
/// 对局命令分发注册链（E-0335 INPUT-EV2 增补 Q2 消费，2026-12-06 INPUT-W
/// ——15 项注册表＋64 桶哈希＋包装观察者 thunk＋命令对象布局）。
pub mod cmd_dispatch;
/// 控制组键派发模型（E-0328 增补五十三定谳①／①-b／①-d／①-e 消费，
/// 2026-12-20 CTRLGROUP-W2——CSelectMode 0x40060064 事件总处理体
/// FUN_6f376360 数字键支：键码→支路纯函数＋跳表/字节表转录＋控制组
/// 写入契约常量面＋双击账两支；运行期接线沿留）。
pub mod ctrlgroup;
/// 光标屏幕 xy 源链契约（E-0213 增补⑥⑧ CAM-EDGE-EV R335 消费，2026-12-14
/// CAM-EDGE-W——WndProc 消息泵逐消息喂入模型＋IAT 站面＋鼠标缓存读者族
/// ＝相机域零读者负结论；devchain 锚「FUN_6f153710 逐消息面归泵面窗」本件
/// 落 ⑥ 已证路由面）。
pub mod cursor_source;
/// 注入链与 handler 栈（E-0335 INPUT-EV3 增补 Q1 消费，2026-12-07 INPUT-W3
/// ——0x1a0065 信号→CGameUI slot3 门→[0x1b4] 转发→模式臂→存档栈顶 slot3
/// 直调闭环；切换体主干序＋存档栈两原语＋注入体三臂逐句）。
pub mod handler_stack;
/// 热键清位体＋能力数据应用编排段级站序模型层（E-0335 增补
/// HOTKEYTRIG-EV3 R606 消费，2026-12-20 HOTKEYCLR-W——FUN_6f3a7960 清位
/// 复合体门序纯核＋FUN_6f3ab180 真界段 A–J 站序表＋真界勘正 extent 钉；
/// 模型层先落·670 条逐句不落·运行期接线沿留）。
pub mod hotkey_clear;
/// 热键字符→按钮触发码换算链模型层（E-0335 增补 HOTKEYTRIG-EV R603 消费，
/// 2026-12-20 HOTKEYCVT-W——slot3 0x40060064 臂换算分派体全链：数字键两级
/// 表（ctrlgroup 单源复用）＋尾段薄壳臂＋字母域克隆→12 卡槽热键查读（五支
/// 装配＋哨兵）→27 订单 id 对拍链→按钮动作子分派（255B 两级表）；模型层
/// 先落·运行期接线沿留）。
pub mod hotkey_convert;
/// +0x5ac 设键装载链模型层（E-0335 增补 HOTKEYTRIG-EV2 R605 消费，
/// 2026-12-20 HOTKEYLD-W——构造期注册装载链五体（wrapper→分派双臂→12 卡
/// 槽键值对查读→setter 两路写→tooltip 刷新闭环）＋record getter＋+0x5ac
/// 写方普查 16 站；模型层先落·运行期接线沿留）。
pub mod hotkey_load;
/// 输入三目标全局写站与 setter 纯核（E-0335 INPUT-EV3 增补 Q2 消费，
/// 2026-12-06 INPUT-W2——五全局 12 写站清单＋通知对显式输出；静态字节钉级，
/// 不接调用方不改读方）。
pub mod input_targets;
/// 对局输入域布局锚（E-0335＋INPUT-EV2 消费，2026-12-06 INPUT-W——四布局
/// 锚与键事件布局常量；字节形只进测试断言）。
pub mod layout_anchors;
/// 对局模式族与框选信号（E-0335 Q2 消费，2026-12-06 INPUT-W——四模式 vt/
/// slot3 三臂/0x1a0068 布局/c9 主链形状；E-0313 INPUT-FHDRV-EV2 C-EV2-3 补
/// 三模式 hover 注册/注销对称对）。
pub mod modes;
/// `CMouseEvent`（`vt 0x6f956574`）、`slot46`/`slot48` 157 类普查与 `0x6fb66308`
/// 52B 静态镜像域（E-0313 INPUT-FHDRV-EV2 C-EV2-4/C-EV2-5 消费，2026-12-08 INPUT-W5）。
pub mod mouse_event;
/// 命令错误码→串键显示面＋选集订单尝试聚合＋kind→发送码/光标映射纯核
/// （E-0213 增补 CTARGET-NAMES-EV R395/R396 消费，2026-12-16 ORDERERR-W）。
pub mod order_error;
/// 拾取谓词与光标前置门（E-0335 INPUT-EV2 增补 Q4 消费，2026-12-06
/// INPUT-W——点选谓词＋前置门链；INPUT-W2 补比较器真值＋NaN 分组）。
pub mod pickup;
/// 输入→镜头/命令队列总线（出站缓冲镜像+镜头暂存+总线 ledger）。
pub mod queue;
/// 输入环 → 四去向路由（页面事件/会话命令/离场链/焦点效果；P1 窗口与输入
/// 刀面 2026-11-16——E-0094④/E-0117④/E-0174 D7/E-0167⑥/E-0177 消费）。
pub mod route;
/// 对局鼠标/键路由分档（E-0335 Q3 消费，2026-12-06 INPUT-W——分档/总门/
/// 三级目标/c8..cd 五臂/键族臂；raw 逐句转录纯核）。
pub mod router_arms;
/// 对局选择域：选集存储/变更+控制组+选择族命令构造与 wire 序列化
/// （E-0262 消费刀，2026-11-17——选择命令数据链，不含输入起源）。
pub mod selection;
/// 选择提交原语 FUN_6f373c00 逐句模型（E-0335 INPUT-EV3 增补 Q5 消费，
/// 2026-12-07 INPUT-W3——九步控制流＋预算 0xc 消费点逐句；谓词/TRefCnt=
/// 显式输入）。
pub mod selection_commit;
/// 输入来源域与环记录/winit 归一化（E-0174 D7 × E-0117 ②④ × E-0094 ④）。
pub mod source;
/// 9d8c 接管者协议类族模型层（E-0335 增补 ABILACT-EV R592 消费，
/// 2026-12-20 TAKERPROT-W——slot33 广播递归＋slot34/35 通知协议行基类
/// 双件/CWorldFrameWar3 唯一覆写对逐句＋CControl 族 41 vt 名单＋拆除通知
/// 槽形；模型层先落·运行期接线沿留。setter 纯核单源仍在
/// [`input_targets`]）。
pub mod taker_prot;
/// 单位点击/订单确认音反馈纯核（E-0213 增补 R395⑤/R396①/R399/R398 消费，
/// 2026-12-16 UNITACK-W）。
pub mod unit_ack;
/// winit 宿主输入适配面（render 门——winit 为 render feature 依赖；P1
/// 客户端窗口输入面，2026-11-16：WindowEvent→InputRing 帧间采集）。
#[cfg(feature = "render")]
pub mod winit_host;
/// 世界射线拾取与 Hover 三路实体分流（E-0313 INPUT-FHDRV-EV2 C-EV2-2 消费，
/// 2026-12-08 INPUT-W5——`SpriteHit`/`TerrainHit`/`NoHit`＋`[wf+0x1c4]` 静默清旧门＋
/// `CTrackable::OnTrack` 勘正＋`FUN_6f36c240` 清旧 hover 纯核）。
pub mod world_pick;
/// 世界帧输入态机（E-0335 Q3 消费，2026-12-06 INPUT-W——slot9/10/11/12＋
/// 门翻转体 0x6f34ebd0 两向写）。
pub mod worldframe;

pub use ability_button::{
    alias_thunk, handle_event, slot4_forward, AbilityArmInputs, AbilityArmOutcome,
    DisabledDirectFireReadings, KeyTable, KeyTableNode, KeyTableRefs, RegisterOutcome,
    Slot3Handler, Slot5Host, WalkEvent, WalkReport,
};
pub use ability_override::{
    aura_press, base_press, base_release, inprogress_press, spell_press, OverrideKind, OverrideRow,
    SpellPressOutcome, OVERRIDE_CENSUS,
};
pub use cmd_dispatch::{wire_code, CommandObject, CommandRegistry, RegNode, REGISTRY_TABLE};
pub use cursor_source::{
    cache as cursor_cache, message_route, va as cursor_va, CursorFeed, MessageRoute, BUTTON_FAMILY,
    CACHE_WRITE_CALLERS, CAMERA_DOMAIN_ZERO_READERS, GETCURSORPOS_STATIONS,
    MOUSE_CACHE_READER_FAMILIES, SETCURSORPOS_STATIONS, WM_CAPTURECHANGED, WM_MOUSEMOVE,
    WM_MOUSEWHEEL, WNDPROC_FEED_STATIONS,
};
pub use handler_stack::{
    inject_scroll_press, key_dispatch_forward, restore_top, signal_press_arm, slot14_signal_arm,
    slot3_gate, switch_handler, ChainOutcome, CursorInfoFrame, DispatchOutcome, GameUiState,
    HandlerArchiveStack, HandlerOps, InjectOutcome, InjectReleaseRecord, KeyForwardOutcome,
    SignalArmRecord, SignalPressEvent, Slot14ArmInputs, Slot14Outcome, SwitchRecord,
};
pub use hotkey_clear::{
    clear_body, ClearStep, SegmentKind, BUSY_FIELD, CALLER_CENSUS, CLEAR_BODY_EXT,
    CLEAR_BODY_FACTS, CLEAR_BODY_SHA, CLEAR_CALLER_HOST, CLEAR_CALLER_SITE, CLEAR_STATIONS,
    CLEAR_VALUE, FLAG_FIELD_144, FLAG_FIELD_90, FN_DUAL_C1, FN_DUAL_C2, FN_GS_CHECK,
    FN_HANDLE_PARSE, LGA_TAG, NOISE_BODY_347665_EXT, NOISE_BODY_347665_FACTS,
    NOISE_BODY_347665_SHA, ORCH_BODY_EXT, ORCH_BODY_FACTS, ORCH_BODY_SHA, ORCH_STATIONS,
    REC_FIELD_190, REC_HOTKEY_OFF, RING_BASE_FIELD, RING_COUNT_FIELD, SEGMENT_CALLEES,
    SEWN_R605_BYTES, SEWN_R605_EXT, SEWN_R605_SHA, SITE_BUSY_GATE, SITE_CLEAR_WRITE, SITE_DUAL_C1,
    SITE_DUAL_C2, SITE_FLAG_144, SITE_FLAG_90, SITE_GATE_FAIL_EXIT, SITE_HANDLE_CALL, SITE_LGA_CMP,
    SITE_ORCH_APPLY_CALL, SITE_ORCH_BTN_CALLS, SITE_ORCH_CLEAR_CALL, SITE_ORCH_COOLDOWN_CALL,
    SITE_ORCH_GAMEUI_CALL, SITE_ORCH_GS_CALL, SITE_ORCH_KEYSTR_CALL, SITE_ORCH_PREFS_INIT,
    SITE_ORCH_PREFS_READ, SITE_ORCH_REFRESH_CALL, SITE_ORCH_TAIL_RET, SITE_ORCH_UNBIND_CALL,
    SITE_ORCH_WRITE_5AC, SITE_STATE_GATE, STATE_BIT, STATE_FIELD, TAG_FIELD, VT_NOTIFY_OFF,
    VT_THUNK_ABB30_EXT,
};
pub use hotkey_convert::{
    convert_head_route, convert_tail_route, hotkey_scan_12slots, order_id_chain_route,
    scan_outputs, slot3_arm_for_code, subdispatch_route, AbilityCodeRead, AbilityCodeReadMem,
    ConvertArm, ConvertGateInputs, EngineEvent, OrderChainOutcome, RecMemExt, RecModelExt, ScanArm,
    ScanOutputs, SubDispatchRoute, CLONE_VT_TRIPLE, CONVERT_DISPATCH_VA, CONV_CALLERS,
    CSELECTMODE_VT, CSELECTMODE_VT11, FN_CLONE_371760, FN_CONVERT_376360, FN_SCAN_39C5B0,
    FN_SLOT3_ARMTBL_3756A0, FN_SUBDISP_3752C0, FN_THIN_34E100, FN_THIN_34E180, ORDER_CMP_SITES,
    ORDER_ID_TABLE_27, ORDER_TABLE_ADDR, SCAN_CALLERS, SENTINEL_ADDR, SENTINEL_VALUE,
    SITE_SCAN_CALL, SITE_SCAN_HK_CMP, SITE_SLOT3_CONV_CALL, SITE_SUB_CALL, SLOT3_ARM_TABLE,
    SUB_BYTE_TABLE, SUB_BYTE_TABLE_ADDR, SUB_CALLERS, SUB_JUMP_TABLE,
};
pub use hotkey_load::{
    bind_dispatch, lookup_by_keypair, record_hotkey, set_wrap, wrapper_gate, BindOutcome,
    HotkeyWriteKind, HotkeyWriteSite, RecModel, SetWrapOutcome, HOTKEY_WRITE_SITES,
    SLOT_SCAN_ORDER,
};
pub use input_targets::{
    active_set, capture_cond_clear, capture_set, focus_cond, focus_set, key_broadcast_set,
    takeover_set, KeyBroadcastOutcome, NotifyCall, SetterOutcome, WriteForm, WriteStation,
    ACTIVE_WRITE_STATIONS, CAPTURE_WRITE_STATIONS, FOCUS_WRITE_STATIONS,
    KEY_BROADCAST_WRITE_STATIONS, TAKEOVER_WRITE_STATIONS,
};
pub use layout_anchors::{
    ABILITY_SENTINEL, ABILITY_SLOT_FAMILY_OFFSETS, ABILITY_SLOT_FAMILY_VALUES, CABILITYBUTTON_VT,
    CCOMMANDBAR_VT, CSELECTION_CTOR, CSELECTION_CTOR_STATIONS, CSELECTION_VT, CUNITSET_VT,
    CWORLDFRAME_CTOR, CWORLDFRAME_VT,
};
pub use modes::{
    dispatch_mode_arm, drag_select_slot3_dispatch, DragCompleteEvent, HoverModeLifecycle,
    HoverModeRegistrationSpec, ModeKind, CBUILD_MODE_VT, HOVER_MODE_REGISTRATIONS,
    SIG_BUTTON_PRESS, SIG_BUTTON_RELEASE, SIG_DRAG_COMPLETE,
};
pub use mouse_event::{
    clear_layout_out, scale_os_to_ui, CMouseEvent, MouseEventMirror, Slot46Kind, Slot48Kind,
};
pub use pickup::{
    comparator, cursor_class_gates, pick_nearest, CursorGateInputs, CursorGateOutcome,
    PickupOutcome, PickupScan, PickupUnit, SortStability, CURSOR_Y_THRESHOLD,
};
pub use queue::{
    BusLedgerRow, CameraCommandQueue, InputCommandBus, PanApply, QueuedPan, StampDisposition,
    StampedAuditRow, TickCommandRead, OUTBOUND_CHAIN_CONTRACT,
};
pub use route::{
    apply_exit, apply_focus, apply_page, ExitRoute, FocusEffect, InputRouter, RouteContext,
    RoutePhase, RouteRecord, RouteReject, Routed, EXIT_CHAIN_STAGES,
};
pub use router_arms::{
    resolve_target, route_key, route_mouse, InputEventSnapshot, InputTargets, KeyDispatch,
    KeyTargets, MouseDispatch,
};
pub use selection_commit::{
    commit, CommitInputs, CommitMember, CommitPath, CommitRefs, CommitReport, CommitSnapshot,
    MemberFacts, SlotValidBits,
};
pub use source::{
    class_of_event, class_of_normalized, host_close, host_focus, host_mouse_button,
    host_mouse_move, host_wheel, key_kind_from_ring, no_session_note, normalize_ring,
    pop_normalized, ring_key, winit_key, HostMouseButton, InputClass, InputOrigin,
    ModifierSnapshot, NormalizedInput, SourcedInput, StampedInput, WinitKeyInput,
    FOCUS_LOSS_EFFECTS, WINIT_UNADAPTED_FAMILIES,
};
pub use world_pick::{
    trackable_on_track, world_hover_clear, world_pick_hover_step, HoverEmit, HoverTrackState,
    HoveredEntity, PickEntityKind, TrackableFireEvent, WorldPickInput, WorldPickOutcome,
    WorldPickResult,
};
pub use worldframe::{
    cframe_slot10_rect_self_test, gate_flip, throttle_reset, world_pickup_dispatch,
    world_pickup_gate, GateFlip, GateFlipRecord, WorldFrameInputState, WorldPickupOutcome,
    WorldPickupPoint, WorldPickupRectGate, WorldPickupStep, THROTTLE_GATE_SECS,
};

// ===== 输入面 =====

/// 键事件三态（OS 键面：自动重复=按住期重复 KEYDOWN，无 KEYUP）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyKind {
    Press,
    Release,
    Repeat,
}

/// 输入事件（headless 显式输入面）。
#[derive(Debug, Clone, Copy)]
pub enum InputEvent {
    /// 键盘事件（`vk`=虚拟键值；键面经 `evtrt::key_face` 归类——只收已证
    /// 键面。`gate`=聚焦控件激活门读数，调用方供给）。
    Key {
        vk: u32,
        kind: KeyKind,
        gate: ActivateGate,
    },
    /// 镜头平移周期 tick（0x8026a＝**CAgentTimer 周期键**，E-0250 增补十二③
    /// 勘误 c 裁定采纳——**无事件载荷**；旧「事件槽 `DAT_6fbb82c4` float 对
    /// 载荷 {x,y}」读法勘正＝0.03f 周期常量非事件槽〔勘误 a〕）。
    /// `x/y`＝`FUN_6f666d50(out,0)` **目标缓存读数**（`FUN_6f27d450` 重施加
    /// 取值源——显式输入承载，不做鼠标坐标转换）；**边缘判定生产体静态未
    /// 定位**＝E-0213 增补⑩七通道排除沿留，产品不造边缘检测输入源、不写
    /// 猜测回退。读数见 [`PanReadings`]；施加级模型=camstate::edge_pan
    /// 再导出面（[`crate::camstate::PanBand`]）。
    CameraPanTick {
        x: f32,
        y: f32,
        readings: PanReadings,
    },
    /// ESC 键（E-0167⑥ 三段接线——**键码域 0x200 帧族键通道**，非 VK 域）。
    /// 宿主读数显式供给：`leave_gate_open`=键族分发器离场旗门
    /// `DAT_6fb662e8&1`；`panel_state`=MainPanel `+0x168` 状态机值（逐态
    /// 业务名未证=未决②）；`panel_visible`=尾支位测试 `FUN_6f0be360(1)`
    /// 读数。ESC=对局面板逐状态关闭/回退（UI 域——无会话命令，不进 submit）。
    Escape {
        leave_gate_open: bool,
        panel_state: u32,
        panel_visible: bool,
    },
    /// 取消（E-0167⑤：MainPanel case0xe `ConfirmQuitCancelButton` →
    /// `FUN_6f39f340` 状态 6→2+退场）。输入=已完成点击事件（press→release→
    /// click 激活链完成态——上游激活门归调用方）。UI 域——无会话命令。
    CancelRequest,
    /// 未在库输入族（不造面——显式登记拒绝）。
    Unknown(&'static str),
}

/// 平移消费读数（`FUN_6f26b620` 使能门＋`FUN_6f27d450` 四臂门链宿主读数——
/// 各写方宿主读数显式供给不冒充；施加级全模型=[`crate::camstate::PanBand`]）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PanReadings {
    /// 使能门 `DAT_6fbe4fd0 != 0`（`FUN_6f26b620` 第二门）。
    pub pan_enabled: bool,
    /// `DAT_6fbe4fbc != 0`（占用户）——`FUN_6f27d450` 门链臂一。
    pub occupied_user: bool,
    /// `CGameUI+0x24c` 对象 `+0xa0==0`（quickpos 环头空）——门链臂三。
    pub quickpos_ring_empty: bool,
    /// `FUN_6f374ae0()`（CGameUI+0x84 getter）`==0`——门链臂四。
    pub obj84_getter_zero: bool,
}

// ===== 记录面（结构化命令记录与拒绝原因） =====

/// 命令族（记录分类面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    /// 暂停/恢复切换（MainPanel case0 PauseButton → `FUN_6f3a53b0`）。
    PauseToggle,
    /// 镜头平移 tick（事件键 0x8026a → 门链 → 0.5s tween）。
    CameraPanTick,
    /// ESC 键（键码域 0x200 → MainPanel 状态机逐状态关闭/回退）。
    EscapeKey,
    /// 取消（MainPanel case0xe ConfirmQuitCancelButton）。
    CancelRequest,
    /// 未在库输入。
    UnknownInput,
}

/// 切换方向（`FUN_6f3a53b0`：`CMP [this+0x170],0`——0→Pause / 非 0→Unpause）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToggleDirection {
    /// 暂停支（栈构 `{+8=0xa0001, +0x14=1}` → 发送核 `FUN_6f27df60`）。
    Pause,
    /// 恢复支（栈构 `{+8=0xa0002, +0x14=2}` → 发送核 `FUN_6f3496b0`）。
    Unpause,
}

/// 录像流命令 → 暂停切换族投影（回放侧命令源映射，2026-11-16 P2 录像回放刀）。
///
/// 证据锚（纯消费）：E-0213 面② 切换钮构造对（0x01 Pause{+8=0xa0001,
/// +0x14=1}/0x02 Unpause{+8=0xa0002,+0x14=2}）× E-0210 表2 RTTI 名
/// （`CNetCommandPause`/`CNetCommandUnpause`）——输入四契约族中**唯
/// PauseToggle 族有泵命令面对合**（本地输入面与网络命令面共享此二子码）。
/// 录像态作命令源的直接锚=E-0210 刀E C 段：`env+0xbe4==1`（录像态）时
/// `uVar5==0 ∧ slot∈{0x1c,0x1f,0x17,0x1e,0x20,0x21,0x23,0x2f}` 记录经
/// FUN_6f311750 再串行化重写线上帧。其余输入族无泵命令对合
/// （CameraPanTick=本地事件非 CNetCommand；Escape/Cancel=UI 域无会话
/// 命令，E-0101⑥ 反证）→ `None` 不造。
pub fn replay_command_toggle(subcode: u8) -> Option<ToggleDirection> {
    match subcode {
        0x01 => Some(ToggleDirection::Pause),
        0x02 => Some(ToggleDirection::Unpause),
        _ => None,
    }
}

/// 网络命令回显（E-0210 命令码域 × E-0213 面② 构造/发送对的记录面；
/// 全部字段查表单一源=netcmd/camstate，不复制字面——测试交叉钉死）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NetCommandEcho {
    /// 子码（0x01/0x02）。
    pub subcode: u8,
    /// 命令名（`netcmd::COMMANDS` 行）。
    pub name: &'static str,
    /// 命令码 dword（`netcmd::code(sub)`=对象 +8 域）。
    pub code: u32,
    /// 状态字节（对象 +0x14 域；1=暂停/2=恢复）。
    pub state_byte: u8,
    /// 构造体 VA（`FUN_6f27ed20`/`FUN_6f3011a0`）。
    pub ctor_va: u32,
    /// 发送核 VA（`FUN_6f27df60`/`FUN_6f3496b0`）。
    pub send_core_va: u32,
    /// 泵实时门（`netcmd::realtime_admit`：{0x01,0x02}=WhenIdle——
    /// `[env+0x2a8]` 封锁许可位非零时封锁发射）。
    pub realtime_admit: Option<RealtimeAdmit>,
    /// 键盘激活键面（Enter=0x40090069/param 0；Space=0x40060064/param 0x20）。
    pub key: u32,
    pub key_param: u32,
}

/// 拒绝/未接原因（结构化）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputReject {
    /// 键面未在库（`KeyFace::Unrouted`——E-0094④ 只收已证键面，不造）。
    KeyFaceUnrouted(u32),
    /// 释放无对应按下（press→release→click 链断裂——E-0094④ 激活序）。
    ReleaseWithoutPress(KeyFace),
    /// 重复键无按下态（自动重复只在意料中的按住期）。
    RepeatWithoutPress(KeyFace),
    /// 激活门拦（flags 0x40 / type 非激活路——分发器落默认尾）。
    ActivateBlocked { face: KeyFace, reason: &'static str },
    /// 会话命令被拒（`GameSession::submit` → `Rejected`；载荷=违例说明）。
    SessionRejected {
        direction: ToggleDirection,
        reason: &'static str,
    },
    /// 无会话命令面（UI/glue 域输入——不进 submit；载荷=去向注记）。
    NoSessionCommand { note: &'static str },
}

/// 单次输入的处理结果。
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// 按下登记（无命令发射——激活链需 release 完成）。
    KeyDown { face: KeyFace },
    /// 重复键登记（无新激活——激活序要求 release 完成才发 click）。
    KeyRepeat { face: KeyFace },
    /// 切换命令已提交会话（submit 结果透传；回显=命令码域记录）。
    ToggleSubmitted {
        direction: ToggleDirection,
        echo: NetCommandEcho,
        result: CommandResult,
    },
    /// 平移命令已施加（本地相机操作面——**非 CNetCommand**，无命令码/
    /// 不进 submit；E-0213 面③ 事件观察者链）。
    PanCommand(PanCommandRecord),
    /// 平移冻结（E-0213 面四三门链任一断即冻结——暂停冻结锚）。
    PanFrozen(PanFreeze),
    /// ESC 已路由（帧族键通道→MainPanel 状态机；UI 域操作——无会话命令，
    /// 不进 submit。`route=None`=离场旗门关，不派发）。
    EscRouted {
        leave_gate_open: bool,
        route: Option<EscRouteRecord>,
    },
    /// 取消已路由（MainPanel case0xe 体；UI 域——无会话命令）。
    CancelRouted { va: u32, note: &'static str },
    /// 拒绝（结构化原因）。
    Rejected(InputReject),
}

/// ESC 分流路由记录（MainPanel `FUN_6f3a1d30` 的 `+0x168` 状态机 → case 体；
/// 路由表单一源=[`crate::glue::cases::ESC_ROUTE_BY_STATE`]，case 名/语义
/// 与 `ESC_MAIN_CASES` 按 handler VA 反查联表）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EscRouteRecord {
    /// `+0x168` 状态值（逐态业务名未证=E-0167 未决②）。
    pub state: u32,
    /// 转发目标 case 体 VA（0=尾支可见位测不中，零效果）。
    pub target_va: u32,
    /// 联表 case 名（`ESC_MAIN_CASES.source` Fdf 名；None=非 FDF 通道）。
    pub case_name: Option<&'static str>,
    /// 语义注记（联表 case 行 summary）。
    pub note: &'static str,
}

/// ESC 分流路由（E-0167⑤：`FUN_6f3a1d30` 按 `+0x168` 态转发 case 体；
/// 尾支=位测试(1) 可见→case8 体 `FUN_6f3a59d0`，不中零效果）。
pub fn esc_state_route(panel_state: u32, panel_visible: bool) -> EscRouteRecord {
    use crate::glue::cases::{esc_main_case, ESC_ROUTE_BY_STATE};
    let join = |va: u32| -> (u32, Option<&'static str>, &'static str) {
        // 按 handler VA 反查 ESC_MAIN_CASES（case9/0xe/0xf/0x10/8 体联表）。
        for code in [0x09u32, 0x0e, 0x0f, 0x10, 0x08] {
            if let Some(e) = esc_main_case(code) {
                if e.handler_va == va {
                    let name = match e.source {
                        crate::glue::cases::CaseSource::Fdf(n) => Some(n),
                        _ => None,
                    };
                    return (va, name, e.summary);
                }
            }
        }
        (va, None, "case 体不在 ESC_MAIN_CASES 联表域")
    };
    if let Some(&(_, va)) = ESC_ROUTE_BY_STATE.iter().find(|(s, _)| *s == panel_state) {
        let (target_va, case_name, note) = join(va);
        return EscRouteRecord {
            state: panel_state,
            target_va,
            case_name,
            note,
        };
    }
    // 尾支：FUN_6f0be360(1) 可见位测（E-0163 读谓词；读数供给）→case8 体。
    if panel_visible {
        let (target_va, case_name, note) = join(0x6f3a_59d0);
        EscRouteRecord {
            state: panel_state,
            target_va,
            case_name,
            note,
        }
    } else {
        EscRouteRecord {
            state: panel_state,
            target_va: 0,
            case_name: None,
            note: "尾支：可见位测 FUN_6f0be360(1) 不中——零效果",
        }
    }
}

/// 平移冻结原因（面四三门链序：在局门 `FUN_6f30e9a0` → 未暂停门
/// `[gs+0x20]==0` → 使能门 `DAT_6fbe4fd0`；任一断即冻结）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanFreeze {
    /// 在局门断（`FUN_6f30e9a0()==0`——非对局不平移）。
    NotInGame,
    /// 未暂停门断（`[gs+0x20]!=0`——**暂停冻结锚①**）。
    Paused,
    /// 使能门断（`DAT_6fbe4fd0==0`）。
    Disabled,
}

/// 平移施加路由（`FUN_6f27d450` 门链 → tween 重施加 / 备用时长；raw 形状
/// 转录，四臂业务极性未证〔E-0213 未决④〕——谓词单源=
/// [`crate::camstate::pan_apply_tween`]）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PanRoute {
    /// 0.5s tween 平移重施加（`FUN_6f344750(x,y,0.5f,0,0)`；x/y=目标缓存读数）。
    Tween { va: u32, secs: f32 },
    /// 备用时长（落 `DAT_6fbb81cc`——值未在档，只记 VA）。
    FallbackDuration { dat_va: u32 },
}

/// 平移命令记录（目标缓存读数直通＋累加器步值＋路由）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PanCommandRecord {
    /// 目标缓存读数直通（`FUN_6f666d50(out,0)`——**无载荷钳**：钳语义在
    /// 累加器 `DAT_6fbe4fc4` min 0.5f，E-0254 事实⑥/E-0250 十二③ a）。
    pub x: f32,
    pub y: f32,
    /// 步后累加器值（`acc1=min(acc1+0.03,0.5)`；门败=备用时长源覆盖）。
    pub acc1: f32,
    pub route: PanRoute,
}

/// 一条结构化命令记录（成功/失败/登记皆留痕）。
#[derive(Debug, Clone, PartialEq)]
pub struct CommandRecord {
    /// 会话内序号（1 起）。
    pub seq: u32,
    pub family: Family,
    pub outcome: Outcome,
}

impl CommandRecord {
    /// 摘要行（日志/测试输出直用）。
    pub fn summary(&self) -> String {
        let seq = self.seq;
        match &self.outcome {
            Outcome::KeyDown { face } => {
                format!("#{seq} [{:?}] KeyDown {face:?}（登记，无命令）", self.family)
            }
            Outcome::KeyRepeat { face } => {
                format!("#{seq} [{:?}] KeyRepeat {face:?}（无新激活）", self.family)
            }
            Outcome::ToggleSubmitted {
                direction,
                echo,
                result,
            } => format!(
                "#{seq} [{:?}] toggle→{direction:?} cmd=0x{:06x}({}) state={} 发送核=0x{:08x} submit={:?}",
                self.family, echo.code, echo.name, echo.state_byte, echo.send_core_va, result
            ),
            Outcome::PanCommand(p) => format!(
                "#{seq} [{:?}] pan=({},{}) acc1={} route={:?}（目标缓存读数直通；本地相机操作，非 CNetCommand）",
                self.family, p.x, p.y, p.acc1, p.route
            ),
            Outcome::PanFrozen(r) => {
                format!("#{seq} [{:?}] 平移冻结：{r:?}（面四三门链）", self.family)
            }
            Outcome::EscRouted {
                leave_gate_open,
                route,
            } => match route {
                Some(r) => format!(
                    "#{seq} [{:?}] ESC 路由：态 {}→case 体 0x{:08x}（{}；UI 域无会话命令；门开={leave_gate_open}）",
                    self.family, r.state, r.target_va, r.note
                ),
                None => format!(
                    "#{seq} [{:?}] ESC 不派发：离场旗门关（DAT_6fb662e8&1=0 读数）",
                    self.family
                ),
            },
            Outcome::CancelRouted { va, note } => format!(
                "#{seq} [{:?}] 取消路由：case0xe 体 0x{va:08x}（{note}；UI 域无会话命令）",
                self.family
            ),
            Outcome::Rejected(r) => format!("#{seq} [{:?}] 拒绝：{r:?}", self.family),
        }
    }
}

// ===== 证据契约表（输入事件→命令码锚链；测试机械核对） =====

/// 一行契约（族 → 消费 E-ID → 链节点）。
pub struct ContractRow {
    pub family: Family,
    pub evidence: &'static [&'static str],
    /// 链节点（标签, VA/常量值）。
    pub chain: &'static [(&'static str, u32)],
}

/// 暂停/恢复切换族契约链（VA 全部引既有模块常量——单一源不复制）。
pub const PAUSE_TOGGLE_CONTRACT: ContractRow = ContractRow {
    family: Family::PauseToggle,
    evidence: &["E-0094", "E-0101", "E-0210", "E-0213", "E-0167", "E-0192"],
    chain: &[
        (
            "激活门：分发器跳表（type∈{6,10,0x10,0x14}→槽7；flags 0x40 拦）",
            crate::window::pump::targets::JUMPTABLE_INDEX_TABLE as u32,
        ),
        (
            "激活链 press→release→click（按下位 set 体）",
            crate::glue::ctrlrt::targets::PRESS_SET,
        ),
        (
            "fire 链（槽4 守卫→桶走查→观察者槽3，载荷=槽55 注册事件号）",
            0x6f05_6340,
        ),
        (
            "MainPanel case0 PauseButton → 切换钮（CMP [this+0x170],0 翻转）",
            pause_vtables::FN_UI_TOGGLE,
        ),
        (
            "Pause 支构造体（+8=0xa0001/+0x14=1）",
            pause_vtables::FN_CTOR_PAUSE,
        ),
        ("Pause 支发送核", pause_vtables::FN_SEND_PAUSE),
        (
            "Unpause 支构造体（+8=0xa0002/+0x14=2）",
            pause_vtables::FN_CTOR_UNPAUSE,
        ),
        ("Unpause 支发送核", pause_vtables::FN_SEND_UNPAUSE),
    ],
};

/// 镜头平移 tick 族契约链（E-0213 面③/面四；VA 全引 [`crate::camstate`]
/// 常量——单一源不复制）。
pub const CAMERA_PAN_CONTRACT: ContractRow = ContractRow {
    family: Family::CameraPanTick,
    evidence: &["E-0213"],
    chain: &[
        (
            "平移 tick 事件键 0x8026a（注册对 FUN_6f26de60，分发器 FUN_6f26b550）",
            camstate::EVT_PAN_TICK,
        ),
        (
            "tick 门 FUN_6f26b620（在局门 FUN_6f30e9a0==0 即返 + 使能 DAT_6fbe4fd0）",
            camstate::pan_gates::FN_PAN_TICK_GATE,
        ),
        (
            "平移施加 FUN_6f27d450（事件槽 float 读+钳 DAT_6fb593ec+四臂门链）",
            camstate::pan_gates::FN_PAN_APPLY,
        ),
        (
            "0.5s tween（FUN_6f344750(x,y,0.5f,0,0)）",
            camstate::cam_mgr::FN_PAN_TIMED,
        ),
        (
            "第二平移/跟随级 FUN_6f27d6e0（tick 门通过后同调）",
            camstate::pan_gates::FN_PAN_SECOND,
        ),
    ],
};

/// ESC 键族契约链（E-0167⑥ 三段接线；帧族键通道域——与 E-0146 OS 输入链
/// ESC 二段为两条独立 ESC 通路，域分流不混用）。
pub const ESC_KEY_CONTRACT: ContractRow = ContractRow {
    family: Family::EscapeKey,
    evidence: &["E-0167", "E-0162", "E-0094"],
    chain: &[
        (
            "键码域 0x200（事件 +0x10 域=ESC；帧族键通道 0x40060064 入场）",
            crate::glue::evtrt::ESC_KEY_CODE,
        ),
        (
            "键族分发器 FUN_6f09b490（DAT_6fb662e8&1 离场旗门——读数供给）",
            0x6f09_b490,
        ),
        (
            "键注册对象查找 FUN_6f099b30(0x200) → vt+0x54=槽21 派发",
            0x6f09_9b30,
        ),
        (
            "MainPanel 0x40060064 支=ESC(0x200)/0x309 分流体",
            0x6f3a_1d30,
        ),
        (
            "+0x168 状态机转发（ESC=逐状态关闭/回退；表=ESC_ROUTE_BY_STATE）",
            crate::glue::cases::ESC_ROUTE_BY_STATE[0].1,
        ),
        (
            "尾支可见位测（FUN_6f0be360(1) 读谓词）→case8 体",
            crate::glue::ctrlrt::targets::DOM_A_TEST,
        ),
    ],
};

/// 取消族契约链（E-0167⑤：MainPanel case0xe=ConfirmQuitCancelButton）。
pub const CANCEL_CONTRACT: ContractRow = ContractRow {
    family: Family::CancelRequest,
    evidence: &["E-0167", "E-0094"],
    chain: &[
        (
            "MainPanel case0xe ConfirmQuitCancelButton（FDF 名直映）",
            0x6f39_f340,
        ),
        (
            "状态 setter FUN_6f3b1ea0（6→2 退场；ESC 分流态 3 支同体）",
            0x6f3b_1ea0,
        ),
        ("槽3 分发链（fire→屏槽3；与暂停切换钮同链）", 0x6f05_6340),
    ],
};

/// 全部输入族契约表。
pub const INPUT_CONTRACT: [&ContractRow; 4] = [
    &PAUSE_TOGGLE_CONTRACT,
    &CAMERA_PAN_CONTRACT,
    &ESC_KEY_CONTRACT,
    &CANCEL_CONTRACT,
];

// ===== 泵 =====

/// 输入泵：把输入事件转成会话命令并产结构化记录。
///
/// 键按下态镜像（Return/Space 各一槽）：激活链=**press→release→click**
/// 顺序组合（E-0094④，`ctrlrt::key_activate`）——重复 KEYDOWN 无 release
/// 不构成新激活（模型推论：激活序要求 release 完成才发 click；引擎分发器
/// 对自动重复键的逐消息处理未证沿留）。
#[derive(Debug, Default)]
pub struct GameInputPump {
    seq: u32,
    /// 按下态镜像（[0]=Return / [1]=Space）。
    down: [bool; 2],
    records: Vec<CommandRecord>,
    /// 平移带状态镜像（`DAT_6fbe4fbc/fc0/fc4/fc8/fd0`——施加级
    /// `FUN_6f27d450` 累加器步进承载；单源=camstate::edge_pan [`PanBand`]）。
    pan_band: camstate::PanBand,
}

/// 干净激活门（type=6 激活路、flags=0——测试/调用方便捷常量；真实读数
/// 由调用方供给）。
pub const ACTIVATE_GATE_OPEN: ActivateGate = ActivateGate {
    flags: 0,
    obj_type: 6,
};

impl GameInputPump {
    pub fn new() -> Self {
        Self::default()
    }

    /// 全部记录（保序）。
    pub fn records(&self) -> &[CommandRecord] {
        &self.records
    }

    /// 喂入一条输入事件，返回该事件的命令记录（同时留痕）。
    pub fn feed(&mut self, session: &mut GameSession, ev: InputEvent) -> CommandRecord {
        let outcome = match ev {
            InputEvent::Key { vk, kind, gate } => self.key_event(session, vk, kind, &gate),
            InputEvent::CameraPanTick { x, y, readings } => self.pan_tick(session, x, y, &readings),
            InputEvent::Escape {
                leave_gate_open,
                panel_state,
                panel_visible,
            } => {
                // 门关不派发（离场旗门读数关——FUN_6f09b490 头段按门开承载，
                // evtrt 沿留④同口径）；门开走状态机路由。
                let route = if leave_gate_open {
                    Some(esc_state_route(panel_state, panel_visible))
                } else {
                    None
                };
                Outcome::EscRouted {
                    leave_gate_open,
                    route,
                }
            }
            InputEvent::CancelRequest => {
                // 查表单一源=cases::esc_main_case(0x0e)。
                let entry =
                    crate::glue::cases::esc_main_case(0x0e).expect("case0xe 在 ESC_MAIN_CASES 表");
                Outcome::CancelRouted {
                    va: entry.handler_va,
                    note: entry.summary,
                }
            }
            InputEvent::Unknown(what) => {
                Outcome::Rejected(InputReject::NoSessionCommand { note: what })
            }
        };
        self.seq += 1;
        let rec = CommandRecord {
            seq: self.seq,
            family: match &outcome {
                Outcome::Rejected(InputReject::KeyFaceUnrouted(_)) => Family::UnknownInput,
                Outcome::Rejected(InputReject::NoSessionCommand { .. }) => Family::UnknownInput,
                Outcome::PanCommand(_) | Outcome::PanFrozen(_) => Family::CameraPanTick,
                Outcome::EscRouted { .. } => Family::EscapeKey,
                Outcome::CancelRouted { .. } => Family::CancelRequest,
                _ => Family::PauseToggle,
            },
            outcome,
        };
        self.records.push(rec.clone());
        rec
    }

    /// 平移周期 tick（0x8026a→`FUN_6f26b620` 门→`FUN_6f27d450` 施加级，
    /// E-0213 面③/增补②③ R335 体级）：三门链冻结（在局→未暂停→使能，
    /// 面四模型级锚）→**累加器步进** `acc1=min(acc1+0.03f,0.5f)`（E-0254
    /// 事实⑥站序）→四臂 OR 定路由（tween 重施加 / 备用时长——谓词单源
    /// [`crate::camstate::pan_apply_tween`]）。**无载荷钳**：x/y=目标缓存
    /// 读数直通（旧对称钳退役＝钳语义在累加器，E-0250 十二③ a）。
    /// **本地相机操作面，非 CNetCommand**——不进 submit（无命令码）。
    fn pan_tick(&mut self, session: &mut GameSession, x: f32, y: f32, r: &PanReadings) -> Outcome {
        // 三门链序=面四（在局门→未暂停门→使能门；模型级冻结锚，运行期未证）。
        if !session.phase().is_in_game() {
            return Outcome::PanFrozen(PanFreeze::NotInGame);
        }
        if session.lifecycle().paused() {
            return Outcome::PanFrozen(PanFreeze::Paused);
        }
        if !r.pan_enabled {
            return Outcome::PanFrozen(PanFreeze::Disabled);
        }
        // 施加级步（FUN_6f27d450 单源）：累加器 min 钳 + 四臂门链。
        // 会话臂=三门链已过→恒真（泵路径）。
        let applied = self.pan_band.apply(
            &camstate::ApplyGates {
                occupied_user: r.occupied_user,
                session_live_not_paused: true,
                quickpos_ring_empty: r.quickpos_ring_empty,
                obj84_getter_zero: r.obj84_getter_zero,
            },
            (x, y),
        );
        let route = match applied.route {
            camstate::ApplyRoute::TweenReapply { .. } => PanRoute::Tween {
                va: camstate::cam_mgr::FN_PAN_TIMED,
                secs: camstate::PAN_TWEEN_SECS,
            },
            camstate::ApplyRoute::BackupDuration => PanRoute::FallbackDuration {
                dat_va: camstate::band::DAT_BACKUP_6FBB81CC,
            },
        };
        Outcome::PanCommand(PanCommandRecord {
            x,
            y,
            acc1: applied.acc1,
            route,
        })
    }

    fn key_event(
        &mut self,
        session: &mut GameSession,
        vk: u32,
        kind: KeyKind,
        gate: &ActivateGate,
    ) -> Outcome {
        match key_face(vk) {
            face @ (KeyFace::Return | KeyFace::Space) => {
                self.activation_face(session, face, kind, gate)
            }
            KeyFace::Escape => Outcome::Rejected(InputReject::NoSessionCommand { note:
                "ESC 键面经 0x200 键码域帧族键通道（E-0167⑥；与 E-0146 OS 链域分流）——VK 域不造映射" }),
            KeyFace::Tab => Outcome::Rejected(InputReject::NoSessionCommand {
                note: "TAB=焦点导航域（E-0094④ 双链）——无会话命令面",
            }),
            KeyFace::Unrouted => Outcome::Rejected(InputReject::KeyFaceUnrouted(vk)),
        }
    }

    /// 激活键面状态机（Return/Space）：press 登记 → repeat 无新激活 →
    /// release 过激活门后走切换钮。
    fn activation_face(
        &mut self,
        session: &mut GameSession,
        face: KeyFace,
        kind: KeyKind,
        gate: &ActivateGate,
    ) -> Outcome {
        let idx = match face {
            KeyFace::Return => 0,
            KeyFace::Space => 1,
            _ => unreachable!("activation_face 只收 Return/Space"),
        };
        match kind {
            KeyKind::Press => {
                self.down[idx] = true;
                Outcome::KeyDown { face }
            }
            KeyKind::Repeat => {
                if self.down[idx] {
                    Outcome::KeyRepeat { face }
                } else {
                    Outcome::Rejected(InputReject::RepeatWithoutPress(face))
                }
            }
            KeyKind::Release => {
                if !self.down[idx] {
                    return Outcome::Rejected(InputReject::ReleaseWithoutPress(face));
                }
                self.down[idx] = false;
                // 激活门（E-0094④ 分发器 ③：flags 0x40 位拦 + 跳表激活 type 集）。
                if gate.flags & OBJ_FLAGS_NO_ACTIVATE != 0 {
                    return Outcome::Rejected(InputReject::ActivateBlocked {
                        face,
                        reason: "flags 0x40（RETURN 不激活位）",
                    });
                }
                if !is_activate_type(gate.obj_type) {
                    return Outcome::Rejected(InputReject::ActivateBlocked {
                        face,
                        reason: "type 非激活路（跳表字节非 0，落默认尾）",
                    });
                }
                // 激活链完成（press→release→click）→ fire → 屏槽3 case0 →
                // 切换钮 FUN_6f3a53b0。
                self.pause_toggle(session, face)
            }
        }
    }

    /// 切换钮（`FUN_6f3a53b0`）：`CMP [this+0x170],0` 翻转二选一。
    ///
    /// `+0x170` **写方未证**（E-0213 面②沿留；ingame 刀B Violation 注记：
    /// 「切换钮按 +0x170 二选一，不连续同向——按配对语义建模」）——本泵以
    /// 会话暂停旗镜像承载方向（0=未暂停→Pause 支 / 非 0=已暂停→Unpause 支，
    /// 与 `camstate::toggle_branch` 同式），派生命令恒配对，泵路径上
    /// AlreadyPaused/NotPaused 违例不可达（配对语义的模型推论）。
    fn pause_toggle(&mut self, session: &mut GameSession, face: KeyFace) -> Outcome {
        let panel_state = u32::from(session.lifecycle().paused());
        let (direction, echo) = if panel_state == 0 {
            (
                ToggleDirection::Pause,
                toggle_echo(ToggleDirection::Pause, face),
            )
        } else {
            (
                ToggleDirection::Unpause,
                toggle_echo(ToggleDirection::Unpause, face),
            )
        };
        let cmd = match direction {
            ToggleDirection::Pause => SessionCommand::Pause,
            ToggleDirection::Unpause => SessionCommand::Unpause,
        };
        let result = session.submit(cmd);
        match result {
            CommandResult::Rejected(reason) => {
                Outcome::Rejected(InputReject::SessionRejected { direction, reason })
            }
            result => Outcome::ToggleSubmitted {
                direction,
                echo,
                result,
            },
        }
    }
}

/// 切换方向的命令回显（查表单一源：netcmd/camstate/ctrlrt 常量）。
fn toggle_echo(direction: ToggleDirection, face: KeyFace) -> NetCommandEcho {
    let (sub, state, ctor, send) = match direction {
        ToggleDirection::Pause => (
            0x01,
            camstate::PAUSE_STATE_PAUSE,
            pause_vtables::FN_CTOR_PAUSE,
            pause_vtables::FN_SEND_PAUSE,
        ),
        ToggleDirection::Unpause => (
            0x02,
            camstate::PAUSE_STATE_RESUME,
            pause_vtables::FN_CTOR_UNPAUSE,
            pause_vtables::FN_SEND_UNPAUSE,
        ),
    };
    let (key, key_param) = match face {
        KeyFace::Return => (crate::glue::ctrlrt::targets::CLICK_KEY_ACTIVATE, 0),
        KeyFace::Space => (
            crate::glue::ctrlrt::targets::CLICK_KEY_SELF,
            crate::glue::ctrlrt::SPACE_PAYLOAD,
        ),
        _ => (0, 0),
    };
    NetCommandEcho {
        subcode: sub,
        name: netcmd::command_name(sub).expect("0x01/0x02 ∈ COMMANDS 全表"),
        code: netcmd::code(sub),
        state_byte: state,
        ctor_va: ctor,
        send_core_va: send,
        realtime_admit: netcmd::realtime_admit(sub),
        key,
        key_param,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn echo_pairs_match_canon_sources() {
        // 回显与 canon 单一源逐字段对合（camstate 刀3/netcmd 刀4/ingame 刀B）。
        let p = toggle_echo(ToggleDirection::Pause, KeyFace::Return);
        assert_eq!(p.code, camstate::CMD_PAUSE);
        assert_eq!(p.code, crate::glue::ingame::PAUSE_EMIT.cmd);
        assert_eq!(p.state_byte, crate::glue::ingame::PAUSE_EMIT.state_byte);
        assert_eq!(p.send_core_va, crate::glue::ingame::PAUSE_EMIT.send_core_va);
        let u = toggle_echo(ToggleDirection::Unpause, KeyFace::Space);
        assert_eq!(u.code, camstate::CMD_UNPAUSE);
        assert_eq!(u.code, crate::glue::ingame::RESUME_EMIT.cmd);
        assert_eq!(u.state_byte, crate::glue::ingame::RESUME_EMIT.state_byte);
        assert_eq!(
            u.send_core_va,
            crate::glue::ingame::RESUME_EMIT.send_core_va
        );
        // 键面（E-0108④/ctrlrt targets）。
        assert_eq!(p.key, crate::glue::ctrlrt::targets::CLICK_KEY_ACTIVATE);
        assert_eq!(u.key, crate::glue::ctrlrt::targets::CLICK_KEY_SELF);
        assert_eq!(u.key_param, crate::glue::ctrlrt::SPACE_PAYLOAD);
        // 实时门（E-0210：{0x01,0x02}=WhenIdle 惰门）。
        assert_eq!(p.realtime_admit, Some(RealtimeAdmit::WhenIdle));
        assert_eq!(u.realtime_admit, Some(RealtimeAdmit::WhenIdle));
    }

    #[test]
    fn contract_row_anchors_cross_modules() {
        let row = &INPUT_CONTRACT[0];
        assert_eq!(row.family, Family::PauseToggle);
        // MainPanel case0 PauseButton → 切换钮（cases 单一源）。
        let case0 = crate::glue::cases::esc_main_case(0).expect("case0 在表");
        assert_eq!(case0.handler_va, pause_vtables::FN_UI_TOGGLE);
        assert!(row
            .chain
            .iter()
            .any(|(_, va)| *va == pause_vtables::FN_UI_TOGGLE));
        // fire 桶走查（E-0101③ 定案 VA）。
        assert!(row.chain.iter().any(|(_, va)| *va == 0x6f05_6340));
    }
}
