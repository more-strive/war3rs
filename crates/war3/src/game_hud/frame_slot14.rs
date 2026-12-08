//! CFrame 槽14 事件派发机械（E-0333 增补（HUD-EV7）落码契约 G1 消费；HUD-W8
//! 纯消费写码窗，2026-12-08；零 REA job、零 War3.exe 启动/attach、零运行期
//! 探针）。
//!
//! 档位＝**站钉转录档**（static 摘要 §5 全站；FUN_6f09bb60 38 条体未全解码
//! ＝门极性/捕获链全序沿留，产品面只建模站序与选择面，不猜不冒充）。
//! 验收＝`tests/battle_hud_e0333h.rs`（e0333h 摘要 §5 逐站解析钉＋行为向量）。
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
//! 边界：掩码门极性、捕获帧在焦点链中的参与序、门闭支行为、树走查上游
//! 触发语境（R172 沿留）＝显式输入/沿留，不建模。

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

/// 单帧派发计划（[`DISPATCH_BODY_VA`] 站序转录；门闭支＝沿留不建模——
/// 建模前提＝掩码门开）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SingleDispatchPlan {
    /// 捕获帧槽7(1) 通知（站 0x6f09bb90；无捕获帧 ⇒ 不通知）。
    pub captured_notify: Option<u32>,
    /// 派发目标（站序：ecx=[FOCUS_FRAME_VA] 缺省载入→cmovne 取
    /// [FOCUS_PRIORITY_FRAME_VA] 优先；捕获帧在链中的参与序＝沿留）。
    pub dispatch_target: Option<u32>,
}

/// 单帧派发站序（门开前提）：捕获通知→焦点链选择→`push evt; call
/// [vt+0x38]`→恒返 1。
pub fn dispatch_single_plan(
    captured_frame: Option<u32>,
    focus_frame: Option<u32>,
    focus_priority_frame: Option<u32>,
) -> SingleDispatchPlan {
    SingleDispatchPlan {
        captured_notify: captured_frame,
        // 站序 0x6f09bb9e（缺省）→0x6f09bbac（cmovne 优先覆写）。
        dispatch_target: focus_priority_frame.or(focus_frame),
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
    /// 逐子帧派发序（`(子帧, 返回值)`；返非零断）。
    pub dispatched: Vec<(u32, u32)>,
    /// 命中帧（首个返非零子帧；环走完无命中 ⇒ None）。
    pub hit_frame: Option<u32>,
    /// `[host+0x16c]` 命中帧写站（0x6f0b8091）。
    pub hit_written: Option<u32>,
    /// 旧焦点 slot24 通知站（0x6f0b809d `[vt+0x60]`）。
    pub old_focus_notified: Option<u32>,
}

/// 树走查体转录（[`TREE_WALK_BODY_VA`] 站序；`handler`＝`call [child
/// vt+0x38]` 派发注入口——返非零断，`edi`＝命中帧）。
///
/// 站序：预处理→事件拷贝→`[+0x168]=1`→子帧环（返非零断）→命中帧写
/// `[+0x16c]`→旧焦点 slot24 通知（通知条件极性＝沿留：产品面＝有旧命中
/// 帧即登记通知站）。
pub fn tree_walk(host: &mut TreeWalkHost, mut handler: impl FnMut(u32) -> u32) -> TreeWalkLog {
    let mut log = TreeWalkLog {
        preprocessed: true,
        event_copied: true,
        flag_set: true,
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
    log.old_focus_notified = host.old_hit_frame;
    host.old_hit_frame = log.hit_frame.or(host.old_hit_frame);
    log
}
