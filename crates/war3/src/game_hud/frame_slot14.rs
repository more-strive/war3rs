//! CFrame 槽14 事件派发机械（E-0333 增补（HUD-EV7）落码契约 G1 消费＋
//! 增补（HUD-EV8）契约 H1/H2 消费；HUD-W8/W9 纯消费写码窗，2026-12-08；
//! 零 REA job、零 War3.exe 启动/attach、零运行期探针）。
//!
//! 档位＝**站钉转录档**（e0333h 摘要 §5 全站＋e0333i 摘要 §1/§2 全解码
//! 修面）。H1（HUD-EV8 ①）＝FUN_6f09bb60 38 条全解码定谳承载：门极性
//! （钮态位全在兴趣掩码内才派发）＋捕获通知三重门（F90==0 ∧ 钮态≠0 ∧
//! F8C≠0 ⇒ F8C slot7(1)、通知后 F90 重读参与目标选择）＋目标序
//! F80>F90>F8C（W8 沿留两件就此闭合＝[`dispatch_single_plan`] 修面）。
//! H2（HUD-EV8 ②）＝树走查上游触发语境定谳承载：触发域＝帧更新槽
//! （FUN_6f0ba100 vt 派发槽体、52 张虚表共享）而非事件泵。
//! 验收＝`tests/battle_hud_e0333h.rs`（e0333h/e0333i 两摘要逐站解析钉＋
//! 行为向量）。
//!
//! - **槽14 默认体**＝slot4 转发 thunk [`BASE_BODY_VA`]（5 条：
//!   `push ebp; mov ebp,esp; mov eax,[ecx]; pop ebp; jmp [eax+0x10]`）；
//!   .rdata 站恰 [`SHARED_VT_COUNT`]、CFrame 基表 [`CFRAME_BASE_VT`]；覆写
//!   类（CMinimap/CWorldFrameWar3）不在共享集（87 具名类共享默认体）。
//! - **thunk 带三形**（[`THUNK_BAND`]）：纯转发形／捕获覆盖形（`mov eax,
//!   [0x6fbb9d84]; test; cmovne ecx,eax`→jmp [vt+0x10]＝捕获帧重定向）／
//!   焦点链体 [`FOCUS_CHAIN_BODY_VA`]（28 条：[esi+0x2c] 门→FUN_6f09cd50→
//!   子链 [esi+0x1c] walk→call [vt+0x84]）。
//! - **覆写形**＝基体先行、返非零即出（E8 callers＝{minimap 按下体
//!   FUN_6f3a2e10@0x6f3a2e3d，CWorldFrameWar3 FUN_6f367c70 试转发}＝
//!   E-0094 事实⑥/e0335 L151 沿守）。
//! - **运行期进入形①单帧派发**：事件码泵 [`EVENT_PUMP_VA`]（282 条；派发体
//!   唯一调用站 [`PUMP_CALL_SITE`]）→派发体 [`DISPATCH_BODY_VA`]（38 条）：
//!   evt 掩码门 `[evt+0x14]×[evt+0x18]` not/test（0x6f09bb67/6d）→捕获帧
//!   `[CAPTURED_FRAME_VA]` 槽7(1) 通知（0x6f09bb90 `call [eax+0x1c]`）→
//!   焦点帧链 `[FOCUS_FRAME_VA]`（0x6f09bb9e）/`[FOCUS_PRIORITY_FRAME_VA]`
//!   cmovne 优先（0x6f09bbac）→`push evt; call [vt+0x38]`@0x6f09bbb6→
//!   **恒返 1**（0x6f09bbb9）。
//! - **运行期进入形②逐子帧树走查**：宿主 [`TREE_WALK_HOST_VA`]（唯一调用
//!   站 [`TREE_WALK_CALL_SITE`]）→走查体 [`TREE_WALK_BODY_VA`]（85 条）：
//!   事件预处理 FUN_6f058560(&[ebp-0x44], evt)（0x6f0b8006）→事件拷贝
//!   `[host+0x8d4..]`（0x6f0b801e movdqu）→`[host+0x168]=1`（0x6f0b8048）→
//!   **`[host+0x8ac]` 子帧数组 × `[host+0x8b4]` 计数环逐元素 `call [child
//!   vt+0x38]`**@0x6f0b8073、返非零断（edi=命中帧）→命中帧写
//!   `[host+0x16c]`（0x6f0b8091）＋旧焦点 `[vt+0x60]`（slot24）通知
//!   （0x6f0b809d）。
//! - **K14 改写**＝两形均经 `call [reg+0x38]` disp8（EV6「UI 帧域」界
//!   0x6f380000..0x6f3c0000 把 CFrame 域 0x6f09..0x6f0c 排除致界置错＝翻
//!   案；29 站全列表入摘要，HUD 带宿主恰 0）。命中面（槽10 基座）＝
//!   E-0244 在档。
//!
//! 边界：捕获通知体对 F90 的改写值（宿主显式供给重读值）＝显式输入，
//! 不建模。层队列体逐式与 52 张宿主虚表逐类身份＝EV9（I1）已定谳落码
//! （[`LAYER_QUEUE_BODY_VA`] 段＋[`SIMPLE_FRAME_SLOT26_VTS`]）；节点链
//! 遍历/出队消费侧＝EV10（C-EV10-1..3）已定谳落码（文件尾 EV10 段）。
//!
//! - **EV10 层队列容器/出队/八回调**（e0333k 摘要 §1–§3＋emu E1–E4；
//!   [`LAYER_SLOT_DOMAINS`] 六域槽＋`LayerSlotState::enqueue` 无序降序稳定
//!   插入＋[`layer_dequeue`] 全链＋[`LAYER_ARM_STATIONS`] 布防八站＋
//!   [`SCHEDULER_INSTALLERS`] 调度 id↔事件键全表＋[`LAYER_CALLBACKS`]
//!   八回调规范与合成事件（[`tree_walk`] 捕获帧记帐按 E4.9–E4.11 精化））。
//!   K21 翻面＝[`SET_GATE90_THUNK_VA`] 15 字节（EV8②「13 字节」读法修正）。

// ─────────────────────────
// 引擎锚（e0333h 摘要 §5 站钉）
// ─────────────────────────

/// 槽14 基体（slot4 转发 thunk；82 条 whole 含共享 int3 带顺延，体形取前 5 条）。
pub const BASE_BODY_VA: u32 = 0x6f09_ba20;
/// CFrame 基虚表（槽14 共享 87 表之首）。
pub const CFRAME_BASE_VT: u32 = 0x6f95_a760;
/// 槽14 共享虚表数（.rdata dword 引用站恰 87）。
pub const SHARED_VT_COUNT: usize = 87;
/// 基体转发虚槽（slot4＝`[vt+0x10]`）。
pub const SLOT4_VT_OFF: usize = 0x10;
/// 槽14 虚槽（`[vt+0x38]`；K14＝两进入形均经 call [reg+0x38] disp8）。
pub const SLOT14_VT_OFF: usize = 0x38;
/// thunk 带区间（三形所在；whole 线性解码共享 int3 带顺延）。
pub const THUNK_BAND: (u32, u32) = (0x6f09_b7e0, 0x6f09_ba90);
/// 捕获覆盖形重定向帧全局（`mov eax,[0x6fbb9d84]; test; cmovne ecx,eax`）。
pub const CAPTURED_OVERRIDE_FRAME_VA: u32 = 0x6fbb_9d84;
/// 焦点链体（28 条；非纯转发）。
pub const FOCUS_CHAIN_BODY_VA: u32 = 0x6f09_b7e0;
/// 焦点链体门槽 `[esi+0x2c]`／子链槽 `[esi+0x1c]`／子帧通知虚槽 `[vt+0x84]`。
pub const FOCUS_CHAIN_GATE_OFF: usize = 0x2c;
pub const FOCUS_CHAIN_LINK_OFF: usize = 0x1c;
pub const FOCUS_CHAIN_CHILD_VT_OFF: usize = 0x84;
/// 焦点链 walk 助手（体调；named 沿留）。
pub const FOCUS_CHAIN_WALK_VA: u32 = 0x6f09_cd50;
/// 事件码泵（282 条；0x400500c8/0x40040064/0x40040065 分派）。
pub const EVENT_PUMP_VA: u32 = 0x6f09_b490;
/// 派发体唯一调用站（泵体内）。
pub const PUMP_CALL_SITE: u32 = 0x6f09_b50d;
/// 单帧派发体（38 条钉）。
pub const DISPATCH_BODY_VA: u32 = 0x6f09_bb60;
/// evt 钮掩码槽 `[evt+0x14]`／配对掩码 `[evt+0x18]`（not/test 门）。
pub const EVT_MASK_OFF: usize = 0x14;
pub const EVT_MASK2_OFF: usize = 0x18;
/// 捕获帧全局（槽7(1) 通知；亦在焦点链参与序＝沿留）。
pub const CAPTURED_FRAME_VA: u32 = 0x6fbb_9d8c;
/// 焦点帧链①（缺省载入）／②（cmovne 优先）。
pub const FOCUS_FRAME_VA: u32 = 0x6fbb_9d80;
pub const FOCUS_PRIORITY_FRAME_VA: u32 = 0x6fbb_9d90;
/// 捕获帧通知虚槽（slot7＝`[vt+0x1c]`）。
pub const CAPTURED_NOTIFY_VT_OFF: usize = 0x1c;
/// 旧焦点通知虚槽（slot24＝`[vt+0x60]`）。
pub const OLD_FOCUS_NOTIFY_VT_OFF: usize = 0x60;
/// 派发体恒返值。
pub const DISPATCH_RETURN: u32 = 1;
/// 树走查宿主（唯一调用走查体）与走查体（85 条钉）。
pub const TREE_WALK_HOST_VA: u32 = 0x6f0b_8470;
pub const TREE_WALK_BODY_VA: u32 = 0x6f0b_7fd0;
/// 走查体唯一调用站（宿主体内）。
pub const TREE_WALK_CALL_SITE: u32 = 0x6f0b_856d;
/// 树走查：事件预处理体（`(&局部, evt)`）。
pub const TREE_WALK_PREPROCESS_VA: u32 = 0x6f05_8560;
/// 树走查宿主帧域：子帧数组 `[+0x8ac]`／计数 `[+0x8b4]`／事件拷贝
/// `[+0x8d4..]`／可见旗 `[+0x168]`／命中帧 `[+0x16c]`。
pub const CHILD_ARRAY_OFF: usize = 0x8ac;
pub const CHILD_COUNT_OFF: usize = 0x8b4;
pub const EVENT_COPY_OFF: usize = 0x8d4;
pub const WALK_FLAG_OFF: usize = 0x168;
pub const HIT_FRAME_OFF: usize = 0x16c;

// ─────────────────────────
// 基体与 thunk 带三形
// ─────────────────────────

/// 基体 5 条 thunk 转录（`jmp [vt+0x10]`＝slot4 转发；产品面＝转发落点）。
pub const BASE_BODY_THUNK: [&str; 5] = [
    "push ebp",
    "mov ebp, esp",
    "mov eax, dword ptr [ecx]",
    "pop ebp",
    "jmp dword ptr [eax + 0x10]",
];

/// thunk 带三形。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThunkForm {
    /// 纯转发形（直跳 [vt+0x10]）。
    PureForward,
    /// 捕获覆盖形：`[CAPTURED_OVERRIDE_FRAME_VA]` 非零 ⇒ 接收者改写后转发。
    CapturedOverride,
    /// 焦点链体（[esi+0x2c] 门→walk→[child vt+0x84]）。
    FocusChain,
}

/// 覆写形语义：基体先行、返非零即出（引擎覆写体先 `call BASE_BODY_VA`）。
///
/// 产品面：`base_result`＝基体返回（显式输入）；非零 ⇒ 基体已处理（覆写体
/// 短路），零 ⇒ 覆写体继续（返回值由覆写体决定＝显式输入）。
pub fn override_form_base_first(base_result: u32, override_result: u32) -> u32 {
    if base_result != 0 {
        base_result
    } else {
        override_result
    }
}

// ─────────────────────────
// 运行期进入形①单帧派发
// ─────────────────────────

/// 单帧派发计划（[`DISPATCH_BODY_VA`] 38 条全解码转录＝H1 修面；门闭 ⇒
/// 无通知无派发）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SingleDispatchPlan {
    /// 捕获帧 slot7(1) 通知（站 0x6f09bb90；三重门未开 ⇒ None）。
    pub captured_notify: Option<u32>,
    /// 派发目标（目标序 F80>F90>F8C＝站 0x6f09bb9e/0x6f09bbaa/0x6f09bbac；
    /// 三帧全空 ⇒ None＝直返 1）。
    pub dispatch_target: Option<u32>,
}

/// 门极性（站 0x6f09bb67..0x6f09bb71＝not+test 门；HUD-EV8 ①定谳）：钮态
/// 位全在兴趣掩码内 ⇒ 门开（通知/派发照站序）；钮态存在掩码外位 ⇒ 早退
/// 直返 1（不通知不派发）。
pub fn mask_gate_open(interest_mask: u32, button_state: u32) -> bool {
    button_state & !interest_mask == 0
}

/// 单帧派发计划（38 条全解码；`interest_mask`/`button_state`＝evt 域
/// 〔`[evt+0x14]`/`[evt+0x18]`〕显式输入；`focus_priority_pre`＝F90 通知
/// 前读数、`focus_priority_post`＝通知后重读（通知体可置 F90＝宿主显式
/// 供给，无通知时同 pre）；帧值 0/缺位＝None）。
pub fn dispatch_single_plan(
    interest_mask: u32,
    button_state: u32,
    focus_frame: Option<u32>,
    focus_priority_pre: Option<u32>,
    focus_priority_post: Option<u32>,
    captured_frame: Option<u32>,
) -> SingleDispatchPlan {
    if !mask_gate_open(interest_mask, button_state) {
        // 0x6f09bb71 jne 早退支：直返 1。
        return SingleDispatchPlan {
            captured_notify: None,
            dispatch_target: None,
        };
    }
    // 捕获通知三重门（0x6f09bb7a/7e/88）：F90==0 ∧ 钮态≠0 ∧ F8C≠0 ⇒
    // push 1; call [F8C vt+0x1c]（slot7(1)）。
    let captured_notify = match (focus_priority_pre, captured_frame) {
        (None, Some(f8c)) if button_state != 0 => Some(f8c),
        _ => None,
    };
    // 通知后 F90 重读（0x6f09bb93）参与目标选择。
    let f90 = focus_priority_post.or(focus_priority_pre);
    // 目标序（0x6f09bb9e F80 直派发；0x6f09bbaa 缺省 F8C；0x6f09bbac
    // cmovne＝F90 非零优先）。
    let dispatch_target = focus_frame.or(f90).or(captured_frame);
    SingleDispatchPlan {
        captured_notify,
        dispatch_target,
    }
}

// ─────────────────────────
// 运行期进入形②逐子帧树走查
// ─────────────────────────

/// 树走查宿主帧域显式输入。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TreeWalkHost {
    /// `[+0x8ac]` 子帧数组（按 `[+0x8b4]` 计数截取）。
    pub children: Vec<u32>,
    /// `[+0x16c]` 旧命中帧（显式输入）。
    pub old_hit_frame: Option<u32>,
}

/// 树走查可观察面（站序登记）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TreeWalkLog {
    /// 预处理站（0x6f0b8006；恒走一次）。
    pub preprocessed: bool,
    /// 事件拷贝站（0x6f0b801e → `[host+0x8d4..]`）。
    pub event_copied: bool,
    /// `[host+0x168]=1` 站（0x6f0b8048）。
    pub flag_set: bool,
    /// 源事件 36B 存档站（0x6f0b801e→`[top+0x8d4..0x8f4]`；EV10 §C 定谳
    /// ＝拷贝与存档同站）。
    pub event_archived: bool,
    /// 逐子帧派发序（`(子帧, 返回值)`；返非零断）。
    pub dispatched: Vec<(u32, u32)>,
    /// 命中帧（首个返非零子帧；环走完无命中 ⇒ None）。
    pub hit_frame: Option<u32>,
    /// `[host+0x16c]` 命中帧写站（0x6f0b8091）。
    pub hit_written: Option<u32>,
    /// 旧捕获帧 slot24 通知站（0x6f0b809d `[vt+0x60]`；仅**命中≠旧捕获 ∨
    /// 未命中**才通知——同帧再命中零通知＝E4.11）。
    pub old_focus_notified: Option<u32>,
    /// 新捕获帧 slot23 通知站（`[vt+0x5c]`；命中≠旧捕获时恰 1＝E4.9）。
    pub new_captured_notified: Option<u32>,
    /// 捕获帧记帐终值（命中→Some(命中)；未命中→None＝清零 E4.10；同帧
    /// 再命中→不变 E4.11）。
    pub captured_after: Option<u32>,
    /// 同帧再命中（零通知旗＝E4.11）。
    pub same_frame_no_notify: bool,
}

/// 树走查体转录（[`TREE_WALK_BODY_VA`] 站序；`handler`＝`call [child
/// vt+0x38]` 派发注入口——返非零断，`edi`＝命中帧）。
///
/// 站序：预处理→事件拷贝＋36B 存档→`[+0x168]=1`→子帧环（返非零断）→
/// 命中帧写 `[+0x16c]`→捕获帧换座（EV10 E4.9–E4.11 定谳：命中≠旧捕获 ⇒
/// 旧捕获 slot24 通知→写新捕获→新捕获 slot23 通知；未命中 ⇒ 旧捕获
/// slot24 通知后 `[+0x16c]` 清零、无 slot23；同帧再命中 ⇒ 零通知）。
///
/// **触发语境（H2＝HUD-EV8 ②定谳承载）**：宿主 [`TREE_WALK_HOST_VA`] 的
/// 唯一调用站 [`REGISTRY_BODY_CALL_SITE`] ∈ [`TRIGGER_SLOT_BODY_VA`]（52
/// 张虚表共享的 vt 派发槽体）——树走查触发域＝**帧更新槽**而非事件泵
/// [`EVENT_PUMP_VA`]（单帧派发域）；链序＝触发槽体两门→4 位层循环→登记
/// 体→[`WALK_FLAG_OFF`] 门→本走查体（常量面见 [`TRIGGER_SLOT_BODY_VA`]
/// 段）。
pub fn tree_walk(host: &mut TreeWalkHost, mut handler: impl FnMut(u32) -> u32) -> TreeWalkLog {
    let mut log = TreeWalkLog {
        preprocessed: true,
        event_copied: true,
        flag_set: true,
        event_archived: true,
        ..TreeWalkLog::default()
    };
    for &child in &host.children {
        let r = handler(child);
        log.dispatched.push((child, r));
        if r != 0 {
            log.hit_frame = Some(child);
            break; // 返非零断（edi=命中帧；非断环＝pass1 点环注记属 Draw 域）
        }
    }
    if let Some(hit) = log.hit_frame {
        log.hit_written = Some(hit);
    }
    // 捕获帧换座（EV10 E4.9–E4.11）：同帧零通知；命中≠旧 ⇒ 旧 slot24→
    // 写新→新 slot23；未命中 ⇒ 旧 slot24→清零（无 slot23）。
    let old = host.old_hit_frame;
    match log.hit_frame {
        Some(hit) if old == Some(hit) => {
            log.same_frame_no_notify = true;
        }
        hit_state => {
            if let Some(o) = old {
                log.old_focus_notified = Some(o); // slot24（0x6f0b809d）
            }
            host.old_hit_frame = hit_state; // 命中→写 [+0x16c]；未命中→清零
            if let Some(h) = hit_state {
                log.new_captured_notified = Some(h); // slot23（[vt+0x5c]）
            }
        }
    }
    log.captured_after = host.old_hit_frame;
    log
}

// ── 子模块注记：CFrame 槽14 事件派发机械按职责分文件承载（2026-12-11 第三轮拆分班）——
// layer（树走查触发调度链/注册池/层队列/入队与出队/激活与去激活/调度器）、
// event（合成事件族/层回调规范/层遍历/捕获与拖放步进/帧层进入离开/拆挂关闭锚）；
// 焦点链/事件泵/派发计划/树走查面留根；对外路径经 glob 再导出零变更 ──
mod event;
mod layer;

pub use event::*;
pub use layer::*;
