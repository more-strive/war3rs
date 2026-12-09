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

// ─────────────────────────
// 树走查触发链语境（H2＝HUD-EV8 ②定谳承载；e0333i 摘要 §2 站钉）
// ─────────────────────────

/// 触发槽体 FUN_6f0ba100（52 条；序言 `56 8b f1`＝push esi;mov esi,ecx 形
/// ——55 8b ec 回扫盲区；零 E8＋.rdata dword 引用 52 站＝52 张虚表共享的
/// vt 派发槽体）。
pub const TRIGGER_SLOT_BODY_VA: u32 = 0x6f0b_a100;
/// 触发槽体序言字节／条数／共享虚表数。
pub const TRIGGER_SLOT_PROLOGUE: [u8; 3] = [0x56, 0x8b, 0xf1];
pub const TRIGGER_SLOT_INSTR: usize = 52;
pub const TRIGGER_SLOT_SHARED_VTS: usize = 52;
/// 触发槽体门：〔+0x90〕旗门站（cmp [esi+0x90],0）／〔+0x94〕门槽。
pub const TRIGGER_SLOT_GATE90_SITE: u32 = 0x6f0b_a104;
pub const TRIGGER_SLOT_GATE90_OFF: usize = 0x90;
pub const TRIGGER_SLOT_GATE94_OFF: usize = 0x94;
/// 4 位层循环掩码槽〔esi+0x8c〕站（rol edi 逐位）。
pub const TRIGGER_SLOT_LAYERS_OFF: usize = 0x8c;
pub const TRIGGER_SLOT_LAYERS_SITE: u32 = 0x6f0b_a132;
/// 层循环体站（call 0x6f0b8580；实参 ecx=〔esi+0x68〕, esi, bit, −1）与体。
pub const TRIGGER_SLOT_LAYER_CALL_SITE: u32 = 0x6f0b_a141;
pub const TRIGGER_SLOT_LAYER_BODY_VA: u32 = 0x6f0b_8580;
/// 登记体（[`TREE_WALK_HOST_VA`]＝FUN_6f0b8470）唯一调用站（∈触发槽体；
/// 实参 ecx=〔parent+0x68〕子对象管理器, parent, 〔parent+0x84〕）。
pub const REGISTRY_BODY_CALL_SITE: u32 = 0x6f0b_a158;
/// 触发槽体尾槽站（call [eax+0x2c]＝vt slot11）。
pub const TRIGGER_SLOT_TAIL_SITE: u32 = 0x6f0b_a161;
pub const TRIGGER_SLOT_TAIL_VT_OFF: usize = 0x2c;
/// 0x6f0ba0f0 thunk：〔ecx+0x90〕=1（站 0x6f0ba0f0）→尾跳 [eax+0x68]＝
/// slot26（站 0x6f0ba0fc）。**K21 翻面**（e0333k S3.43）＝实测 **15 字节**
/// （[`SET_GATE90_THUNK_BYTES`]）＋1 字节 CC 填充——EV8②「13 字节」读法
/// 修正（勘误已由 EV10 定谳，本档随窗翻面）。
pub const SET_GATE90_THUNK_VA: u32 = 0x6f0b_a0f0;
pub const SET_GATE90_THUNK_TAIL_SITE: u32 = 0x6f0b_a0fc;
pub const SET_GATE90_SLOT26_VT_OFF: usize = 0x68;
/// thunk 全 15 字节（S3.43 字节钉 `c78190000000010000008b01ff6068`）＋
/// 尾随 1 CC（体长勘误 K21 已定谳）。
pub const SET_GATE90_THUNK_BYTES: [u8; 15] = [
    0xc7, 0x81, 0x90, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x8b, 0x01, 0xff, 0x60, 0x68,
];
/// 登记体门〔ebx+0x94〕≠0→FUN_6f0b8980（站 0x6f0b847e）与支体。
pub const REGISTRY_GATE94_SITE: u32 = 0x6f0b_847e;
pub const REGISTRY_BRANCH_BODY_VA: u32 = 0x6f0b_8980;
/// 登记体池节点链头插（池 0x6f04d150 tag −2、模板 0x6fb7cd20；节点域
/// [this+0x18c+12·idx]、idx=〔parent+0x84〕；站 0x6f0b84a4）。
pub const REGISTRY_POOL_VA: u32 = 0x6f04_d150;
pub const REGISTRY_POOL_TEMPLATE_VA: u32 = 0x6fb7_cd20;
pub const REGISTRY_POOL_NODE_OFF: usize = 0x18c;
pub const REGISTRY_POOL_IDX_OFF: usize = 0x84;
pub const REGISTRY_POOL_LEA_SITE: u32 = 0x6f0b_84a4;
/// parent 失效旗五连基（[parent+0x204+20·idx..+0x214]=1）站。
pub const REGISTRY_INVALIDATE_BASE: usize = 0x204;
pub const REGISTRY_INVALIDATE_SITE: u32 = 0x6f0b_8525;
/// 树走查门〔parent+0x168〕≠0（站 0x6f0b855c）／FUN_6f0b7fd0 实参装配站
/// （lea ecx,[esi+0x8d4]＝事件区、edx=parent；站 0x6f0b8565）。
pub const WALK_GATE_SITE: u32 = 0x6f0b_855c;
pub const WALK_ARG_SITE: u32 = 0x6f0b_8565;
/// 触发域定谳注记（EV8 ②）。
pub const TRIGGER_DOMAIN_NOTE: &str =
    "树走查触发域＝帧更新槽（FUN_6f0ba100 vt 派发槽体、52 类共享）而非事件泵 FUN_6f09b490";

// ─────────────────────────
// I1 层队列登记模型（HUD-EV9 ②；e0333j 摘要 §6 站钉）
// ─────────────────────────

/// 层队列登记体（40 条 `ret 0xc`；源串 [`LAYER_QUEUE_SOURCE_VA`]；
/// ＝[`TRIGGER_SLOT_LAYER_BODY_VA`] 同体，站 0x6f0ba141 调用）。
///
/// 签名 `(ecx=parent_top, frame=[ebp+8], layer=[ebp+0xc],
/// sub_layer=[ebp+0x10])`：定位层槽 `slot = ecx + 0x874 + layer*24`
/// （站 [`LAYER_SLOT_SITE`]）→ `sub_layer==-1` 时取 `[frame+0x84]` →
/// 记旧计数 `esi=[slot+0x10]` → Storm!401 分配 8B 节点 `{frame,
/// sub_layer}` 经 [`LAYER_ENQUEUE_VA`] 入队 → 原空（`esi==0`）调
/// [`LAYER_ACTIVATE_VA`](`layer`) 激活该层。
pub const LAYER_QUEUE_BODY_VA: u32 = 0x6f0b_8580;
pub const LAYER_QUEUE_INSTR: usize = 40;
pub const LAYER_QUEUE_RET_BYTES: u32 = 0xc;
/// 分配源串（`CSimpleTop.cpp`；摘要 S6.2 像内读数）。
pub const LAYER_QUEUE_SOURCE_VA: u32 = 0x6f95_c874;
/// 层槽基址偏移（`[top+0x874+layer*24]`）／步距／定位站。
pub const LAYER_SLOT_BASE_OFF: usize = 0x874;
pub const LAYER_SLOT_STRIDE: usize = 24;
pub const LAYER_SLOT_SITE: u32 = 0x6f0b_8596;
/// 层槽内旧计数槽 `[slot+0x10]`。
pub const LAYER_SLOT_COUNT_OFF: usize = 0x10;
/// `sub_layer==-1` ⇒ 转托读数槽 `[frame+0x84]`。
pub const SUB_LAYER_DEFAULT_OFF: usize = 0x84;
/// 入队体（节点链入队）与调用站。
pub const LAYER_ENQUEUE_VA: u32 = 0x6f0b_7670;
pub const LAYER_ENQUEUE_SITE: u32 = 0x6f0b_85cf;
/// 原空激活体（激活该层）与调用站。
pub const LAYER_ACTIVATE_VA: u32 = 0x6f0b_74c0;
pub const LAYER_ACTIVATE_SITE: u32 = 0x6f0b_85dc;
/// 队列节点字节数（Storm!401 分配 8B＝`{frame, sub_layer}`）。
pub const LAYER_NODE_BYTES: usize = 8;

/// 层队列登记结果（[`layer_register`] 产物；站序登记）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayerRegistration {
    /// 层槽偏移（`0x874 + layer*24`）。
    pub slot_offset: usize,
    /// 层槽地址（`top_base + slot_offset`＝引擎 `slot = ecx + 0x874 +
    /// layer*24` 算式产物）。
    pub slot_va: u32,
    /// 入队节点 `{frame, sub_layer}`（8B；`sub_layer==-1` 已转托
    /// `[frame+0x84]` 读数）。
    pub node: (u32, i32),
    /// 原空激活（旧计数 `esi==0` ⇒ [`LAYER_ACTIVATE_VA`](`layer`)）。
    pub layer_activated: bool,
}

/// 层队列登记模型（[`LAYER_QUEUE_BODY_VA`] 逐式；`top_base`＝parent_top
/// 接收者基址、`frame`＝[ebp+8]、`layer`＝[ebp+0xc]、`sub_layer_in`＝
/// [ebp+0x10] 实参读数、`frame_sub_layer_cell`＝`[frame+0x84]` 读数（
/// `sub_layer_in==-1` 时消费——显式输入）、`slot_old_count`＝`[slot+0x10]`
/// 旧计数（显式输入——节点链状态域））。
pub fn layer_register(
    top_base: u32,
    frame: u32,
    layer: u32,
    sub_layer_in: i32,
    frame_sub_layer_cell: u32,
    slot_old_count: u32,
) -> LayerRegistration {
    let sub_layer = if sub_layer_in == -1 {
        frame_sub_layer_cell as i32
    } else {
        sub_layer_in
    };
    LayerRegistration {
        slot_offset: LAYER_SLOT_BASE_OFF + layer as usize * LAYER_SLOT_STRIDE,
        slot_va: top_base + (LAYER_SLOT_BASE_OFF + layer as usize * LAYER_SLOT_STRIDE) as u32,
        node: (frame, sub_layer),
        layer_activated: slot_old_count == 0,
    }
}

// ─────────────────────────
// I1 CSimpleFrame 52 类 slot26 统一登记面（HUD-EV9 ②；e0333j 摘要 §5）
// ─────────────────────────

/// slot26 统一登记面条目（`(slot_va, vt, rtti)`；摘要 §5 清单逐项）。
///
/// 52/52 全 RTTI 命名（`CSimpleFrame` 体系：Simple 族／InfoPanel 族／
/// CommandBar／ResourceBar 等）且统一位于 `slot26`（`+0x68`）＝
/// [`TRIGGER_SLOT_SHARED_VTS`] 共享槽体 [`TRIGGER_SLOT_BODY_VA`] 的派发
/// 面；邻体 [`SET_GATE90_THUNK_VA`]（`[ecx+0x90]=1`→尾跳 slot26）自跳
/// slot26 严丝合缝。
pub const SIMPLE_FRAME_SLOT26_VTS: [(u32, u32, &str); 52] = [
    (0x6f95c90c, 0x6f95c8a4, ".?AVCSimpleFrame@@"),
    (0x6f95c990, 0x6f95c928, ".?AVCSimpleGrid@@"),
    (0x6f95ca0c, 0x6f95c9a4, ".?AVCSimpleButton@@"),
    (0x6f95ca98, 0x6f95ca30, ".?AVCSimpleCheckbox@@"),
    (0x6f95cb24, 0x6f95cabc, ".?AVCSimpleStatusBar@@"),
    (0x6f95cfa0, 0x6f95cf38, ".?AVCSimpleMessageFrame@@"),
    (0x6f9899a4, 0x6f98993c, ".?AVCSimpleFadeTimer@@"),
    (0x6f98b14c, 0x6f98b0e4, ".?AVCProgressIndicator@@"),
    (0x6f98efcc, 0x6f98ef64, ".?AVCUpperButtonBar@@"),
    (0x6f98f1b0, 0x6f98f148, ".?AVCBuffIndicator@@"),
    (0x6f98f250, 0x6f98f1e8, ".?AVCBuffBar@@"),
    (0x6f98f34c, 0x6f98f2e4, ".?AVCToolTipWar3@@"),
    (0x6f98f3cc, 0x6f98f364, ".?AVCUberToolTipWar3@@"),
    (0x6f98f4a0, 0x6f98f438, ".?AVCBuildTimeIndicator@@"),
    (0x6f98f594, 0x6f98f52c, ".?AVCStatBar@@"),
    (0x6f98f618, 0x6f98f5b0, ".?AVCShrinkingButton@@"),
    (0x6f98f690, 0x6f98f628, ".?AVCTrainableButton@@"),
    (0x6f98f710, 0x6f98f6a8, ".?AVCCommandButton@@"),
    (0x6f98f788, 0x6f98f720, ".?AVCCargoButton@@"),
    (0x6f98f7f8, 0x6f98f790, ".?AVCCargoGrid@@"),
    (0x6f990098, 0x6f990030, ".?AVCCommandBar@@"),
    (0x6f990eac, 0x6f990e44, ".?AVCHeroBarButton@@"),
    (0x6f990f40, 0x6f990ed8, ".?AVCHeroBar@@"),
    (0x6f991078, 0x6f991010, ".?AVCHeroLevelBar@@"),
    (0x6f991158, 0x6f9910f0, ".?AVCInfoPanel@@"),
    (0x6f9911d4, 0x6f99116c, ".?AVCInfoPanelBuildingDetail@@"),
    (0x6f991254, 0x6f9911ec, ".?AVCIconCover@@"),
    (0x6f9912c4, 0x6f99125c, ".?AVCInfoPanelIcon@@"),
    (0x6f991334, 0x6f9912cc, ".?AVCInfoPanelIconDamage@@"),
    (0x6f9913a8, 0x6f991340, ".?AVCInfoPanelIconArmor@@"),
    (0x6f99141c, 0x6f9913b4, ".?AVCInfoPanelIconRank@@"),
    (0x6f991490, 0x6f991428, ".?AVCInfoPanelIconFood@@"),
    (0x6f991504, 0x6f99149c, ".?AVCInfoPanelIconGold@@"),
    (0x6f991578, 0x6f991510, ".?AVCInfoPanelIconHero@@"),
    (0x6f9915ec, 0x6f991584, ".?AVCInfoPanelIconAlly@@"),
    (0x6f991660, 0x6f9915f8, ".?AVCInfoPanelUnitDetail@@"),
    (0x6f9916e0, 0x6f991678, ".?AVCInfoPanelCargoDetail@@"),
    (0x6f991760, 0x6f9916f8, ".?AVCInfoPanelItemDetail@@"),
    (0x6f9917e0, 0x6f991778, ".?AVCInfoPanelDestructableDetail@@"),
    (0x6f991860, 0x6f9917f8, ".?AVCInfoPanelGroupButton@@"),
    (0x6f9918d0, 0x6f991868, ".?AVCInfoPanelGroup@@"),
    (0x6f991968, 0x6f991900, ".?AVCInventoryBar@@"),
    (0x6f9919e4, 0x6f99197c, ".?AVCInfoBar@@"),
    (0x6f992cc8, 0x6f992c60, ".?AVCPeonBar@@"),
    (0x6f992dd0, 0x6f992d68, ".?AVCSimpleConsole@@"),
    (0x6f992fd0, 0x6f992f68, ".?AVCOccupGrid@@"),
    (0x6f993040, 0x6f992fd8, ".?AVCOccupUI@@"),
    (0x6f993b24, 0x6f993abc, ".?AVCReplayButton@@"),
    (0x6f993b9c, 0x6f993b34, ".?AVCReplayPanel@@"),
    (0x6f993e30, 0x6f993dc8, ".?AVCResourceCover@@"),
    (0x6f993ebc, 0x6f993e54, ".?AVCResourceBar@@"),
    (0x6f994a08, 0x6f9949a0, ".?AVCUnitTip@@"),
];

/// slot26 虚槽偏移（52 表统一；＝[`SET_GATE90_SLOT26_VT_OFF`] 同槽）。
pub const SLOT26_VT_OFF: usize = SET_GATE90_SLOT26_VT_OFF;

// ─────────────────────────
// EV10 §A 层队列容器（C-EV10-1；e0333k 摘要 §1＋emu E1）
// ─────────────────────────

/// CSimpleTop ctor（86 条 ret 0xc，sha16 `5d2672b2c49b4f25`；尾站四层槽 eh
/// 向量构造）。
pub const CSIMPLE_TOP_CTOR_VA: u32 = 0x6f0b_6a00;
/// CSimpleTop dtor（双虚表写站 0x6f95c768/0x6f95c850 皆 `.?AVCSimpleTop@@`＋
/// eh 析构迭代器 FUN_6f771b16）。
pub const CSIMPLE_TOP_DTOR_VA: u32 = 0x6f0b_6d30;
/// 层槽 ctor（8 条：六 dword 清零＋返 this＝六域布局机械源）。
pub const LAYER_SLOT_CTOR_VA: u32 = 0x6f0b_6900;
/// 层槽 dtor（15 条；数据指针经 Storm!403 释放，池名 [`LAYER_POOL_NAME_VA`]）。
pub const LAYER_SLOT_DTOR_VA: u32 = 0x6f0b_6ba0;
/// eh 向量构造迭代器（站 0x6f0b6b1a；实参 dtor=[`LAYER_SLOT_DTOR_VA`]／
/// ctor=[`LAYER_SLOT_CTOR_VA`]／count=4／size=0x18／first=top+0x874）。
pub const EH_VECTOR_CTOR_ITER_VA: u32 = 0x6f77_1ab4;
/// eh 向量析构迭代器（dtor 对偶）。
pub const EH_VECTOR_DTOR_ITER_VA: u32 = 0x6f77_1b16;
/// 全局当前 top 槽（ctor 站 0x6f0b6b1f 写 `[0x6fbba0d0]=this`）。
pub const GLOBAL_TOP_SLOT_VA: u32 = 0x6fbb_a0d0;
/// ctor 清捕获帧站（0x6f0b6b2b `[top+0x16c]=0`；捕获帧槽＝[`HIT_FRAME_OFF`]
/// 同槽 0x16c）。
pub const TOP_CTOR_CLEAR_CAPTURED_SITE: u32 = 0x6f0b_6b2b;
/// ctor 清拖拽帧站（0x6f0b6b37 `[top+0x170]=0`）。
pub const TOP_CTOR_CLEAR_DRAG_SITE: u32 = 0x6f0b_6b37;
/// ctor 置层 4 汇总旗站（0x6f0b6b48 `[top+0x870]=1`）。
pub const TOP_CTOR_SET_SUMMARY_SITE: u32 = 0x6f0b_6b48;
/// 拖拽帧槽 `[top+0x170]`。
pub const DRAG_FRAME_OFF: usize = 0x170;
/// 层 4 汇总旗槽 `[top+0x870]`。
pub const SUMMARY_FLAG_OFF: usize = 0x870;
/// 层数组池名（0x6fb7d550=`.PAVFRAMEPRIORITY@@`；邻域 0x6fb7cd20=
/// SIMPLEFRAMENODE／0x6fb7d530=RENDERBATCHENTRY）。
pub const LAYER_POOL_NAME_VA: u32 = 0x6fb7_d550;

/// 层槽 24B 六域布局（`域名 → 槽内偏移`；S1.14 槽 ctor 六 dword 清零）。
pub const LAYER_SLOT_DOMAINS: [(&str, usize); 6] = [
    ("块容量", 0x00),
    ("提交", 0x04),
    ("数据指针", 0x08),
    ("粒度", 0x0c),
    ("计数", 0x10),
    ("预留", 0x14),
];
/// 层槽字节数（ctor 实参 size=0x18；层步＝[`LAYER_SLOT_STRIDE`] 同值）。
pub const LAYER_SLOT_BYTES: usize = 24;

/// 粒度缺省体（21 条，sha16 `c952debb0f6edf11`；S1.44）。
pub const LAYER_GRANULARITY_BODY_VA: u32 = 0x6f0b_70e0;
/// 粒度封顶值（n≥0x40 → 0x40 并写回槽粒度域）。
pub const LAYER_GRANULARITY_CAP: u32 = 0x40;
/// 扩容预留步（站 0x6f0b768a `add edi,8`）。
pub const RESERVE_EXPAND_STEP: u32 = 8;
/// 缩容步（[`LAYER_REMOVE_BODY_VA`] 内 −8＝对称扩容；S3.35）。
pub const RESERVE_SHRINK_STEP: u32 = 8;
/// 重分配体（52 条，sha16 `9499ce47374c156f`；Storm!405 重分配→失败兜底
/// 401＋拷贝＋403；站 0x6f0b76bd）。
pub const LAYER_REALLOC_BODY_VA: u32 = 0x6f0b_8280;
/// 入队排序键读站（0x6f0b767c `mov ebx,[ebx+4]`＝节点 +4 优先级）。
pub const ENQUEUE_KEY_SITE: u32 = 0x6f0b_767c;
/// 入队有序比较站（0x6f0b76d6 `cmp ebx,[eax+4]`）。
pub const ENQUEUE_CMP_SITE: u32 = 0x6f0b_76d6;
/// 严格大于定位站（0x6f0b76d9 `ja`＝无序比较：新键>现存键即定位其前、
/// 相等不定位＝登记序稳定——层内**降序**；emu E1.2 40 序列 1751 步定谳，
/// 手推「升序」被推翻）。
pub const ENQUEUE_JA_SITE: u32 = 0x6f0b_76d9;

/// 向下取 2 的幂（[`LAYER_GRANULARITY_BODY_VA`] 否则臂；最小 1）。
/// n==0 → 0（emu E1.1 80 点未覆盖边＝显式，不产值）。
pub fn granularity_floor_pow2(n: u32) -> u32 {
    if n == 0 {
        return 0;
    }
    1 << (31 - n.leading_zeros())
}

/// 块容量圆整（`roundup(reserve, gran)`）。
pub fn round_up(value: u32, gran: u32) -> u32 {
    if gran == 0 {
        return value;
    }
    value.div_ceil(gran) * gran
}

/// 有状态层槽（六域镜像；`data`＝数据指针域宿主侧镜像，8B 节点
/// `{+0 frame, +4 优先级}` 存储序＝遍历序）。
///
/// 界内细化沿留显式：`committed` 域在粒度非 8 整除预留带与缩容抖动窗的
/// 更新边＝emu E1 未钉（E1.3 末态钉 (72,72,新块,8,66,72) 恒成立）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LayerSlotState {
    /// +0 块容量。
    pub block_capacity: u32,
    /// +4 提交（当前已分配元素数）。
    pub committed: u32,
    /// +0xc 粒度（域零 ⇒ 缺省体可调并写回）。
    pub granularity: u32,
    /// +0x10 计数。
    pub count: u32,
    /// +0x14 预留。
    pub reserved: u32,
    /// +8 数据指针域宿主镜像（节点存储序）。
    pub data: Vec<(u32, i32)>,
    /// 重分配事件计数（[`LAYER_REALLOC_BODY_VA`] 换数据块次数）。
    pub reallocs: usize,
}

impl LayerSlotState {
    /// 入队（[`LAYER_ENQUEUE_VA`] 逐式）：`count==committed` 时扩容带
    /// （预留 +8 → 粒度域零则缺省体算并写回 → 块容量 roundup → 越块容量
    /// 才重分配＝E1.3 64→72 越块容量 64→圆整 72 恰一次换块）→ 无序降序
    /// 稳定插入（比较按 32 位无序 `ja`＝[`ENQUEUE_JA_SITE`]，节点键＝
    /// 登记体已解析值）→ 计数自增。
    pub fn enqueue(&mut self, frame: u32, priority: i32) {
        if self.count == self.committed {
            self.reserved += RESERVE_EXPAND_STEP;
            if self.granularity == 0 {
                self.granularity = granularity_default(self.reserved);
            }
            let needed = round_up(self.reserved, self.granularity);
            if needed > self.block_capacity {
                self.block_capacity = needed;
                self.reallocs += 1; // FUN_6f0b8280 换数据块
            }
            self.committed = needed.min(self.block_capacity);
        }
        let key = priority as u32;
        let mut pos = 0usize;
        while pos < self.data.len() && !(key > self.data[pos].1 as u32) {
            pos += 1;
        }
        self.data.insert(pos, (frame, priority));
        self.count += 1;
    }

    /// 按下标移除（[`LAYER_REMOVE_BODY_VA`] 逐式）：下移环（`Vec::remove`
    /// 同序）＋计数自减＋预留 −8（对称扩容）＋缩容重分配（roundup<
    /// committed 才换块；缩容抖动窗＝emu 未钉边显式沿留）。
    pub fn remove_at(&mut self, idx: usize) -> (u32, i32) {
        let node = self.data.remove(idx);
        self.count = self.count.saturating_sub(1);
        if self.reserved >= RESERVE_SHRINK_STEP {
            self.reserved -= RESERVE_SHRINK_STEP;
        }
        if self.granularity != 0 {
            let needed = round_up(self.reserved, self.granularity);
            if needed < self.committed {
                self.block_capacity = needed;
                self.committed = needed;
                self.reallocs += 1;
            }
        }
        node
    }

    /// 按 frame 线性查首匹配下标（出队体 0x6f0b8ab2 比较站语义；未登记 ⇒
    /// None＝零副作用）。
    pub fn index_of_frame(&self, frame: u32) -> Option<usize> {
        self.data.iter().position(|n| n.0 == frame)
    }
}

/// 粒度缺省算式（[`LAYER_GRANULARITY_BODY_VA`] 逐式；粒度域零才被调，
/// 算得值写回域——E1.3 末态粒度 8<0x40 仍在域＝两臂皆写回的机械证据）。
pub fn granularity_default(reserve: u32) -> u32 {
    if reserve >= LAYER_GRANULARITY_CAP {
        LAYER_GRANULARITY_CAP
    } else {
        granularity_floor_pow2(reserve)
    }
}

// ─────────────────────────
// EV10 §A/§C CSimpleTop 状态镜像与出队全链（C-EV10-2 前半；emu E2）
// ─────────────────────────

/// 出队体（60 条 ret 8，sha16 `37ef589ca53cc57a`；S3.19）。
pub const LAYER_DEQUEUE_VA: u32 = 0x6f0b_8a80;
/// 按下标移除体（57 条，sha16 `465aa72b33d47ec1`；下移环＋计数自减＋预留
/// −8＋重分配；E8 站恰 1＝出队体）。
pub const LAYER_REMOVE_BODY_VA: u32 = 0x6f0b_86a0;
/// 出队取旧计数站（0x6f0b8a8e `[ecx+eax*8+0x884]`＝层步 24 的计数域）。
pub const DEQUEUE_COUNT_SITE: u32 = 0x6f0b_8a8e;
/// 出队取层数据指针站（0x6f0b8aa3 `[edx+0x87c]`）。
pub const DEQUEUE_DATA_SITE: u32 = 0x6f0b_8aa3;
/// 出队线性查首匹配比较站（0x6f0b8ab2 `cmp [ebx],ecx`＝node.frame）。
pub const DEQUEUE_FIND_SITE: u32 = 0x6f0b_8ab2;
/// 出队移除调用站（0x6f0b8ace；接收者＝层槽 lea ecx,[edx+0x874]）。
pub const DEQUEUE_REMOVE_SITE: u32 = 0x6f0b_8ace;
/// 节点释放名串（0x6f950b70=`delete`）与 Storm!403 释放站（0x6f0b8add）。
pub const DEALLOC_NAME_VA: u32 = 0x6f95_0b70;
pub const DEALLOC_SITE: u32 = 0x6f0b_8add;
/// 出队捕获帧判读站（0x6f0b8ae8 `cmp ecx,[ebx+0x16c]`）。
pub const DEQUEUE_CAPTURED_CMP_SITE: u32 = 0x6f0b_8ae8;
/// 出队捕获帧 slot24 通知站（0x6f0b8af2 `[eax+0x60]`）。
pub const DEQUEUE_CAPTURED_NOTIFY_SITE: u32 = 0x6f0b_8af2;
/// 出队清捕获帧站（0x6f0b8af5）。
pub const DEQUEUE_CAPTURED_CLEAR_SITE: u32 = 0x6f0b_8af5;
/// 出队末节点判站（0x6f0b8aff 下标<旧计数／0x6f0b8b03 旧计数==1）。
pub const DEQUEUE_LAST_CHECK_SITE: u32 = 0x6f0b_8aff;
pub const DEQUEUE_LAST_COUNT_SITE: u32 = 0x6f0b_8b03;
/// 出队末节点注销层站（0x6f0b8b0d `call FUN_6f0b73b0`）。
pub const DEQUEUE_DEACTIVATE_SITE: u32 = 0x6f0b_8b0d;

/// CSimpleTop 状态镜像（层槽×4＋捕获帧／拖拽帧／汇总旗＋布防登记）。
///
/// 捕获/拖拽/汇总三域偏移＝[`HIT_FRAME_OFF`]/[`DRAG_FRAME_OFF`]/
/// [`SUMMARY_FLAG_OFF`]；`armed`＝布防原语登记序（`(调度 id, 回调体 VA)`）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SimpleTopState {
    pub layers: [LayerSlotState; 4],
    pub captured_frame: Option<u32>,
    pub drag_frame: Option<u32>,
    pub summary_flag: bool,
    pub armed: Vec<(u32, u32)>,
    /// 注销登记（`(调度 id, 回调体 VA)`；E3.7/E3.8 形）。
    pub disarmed: Vec<(u32, u32)>,
}

/// 出队可观察面（E2.3–E2.6 断言域）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DequeueOutcome {
    /// 首匹配命中并移除。
    pub removed: bool,
    /// 节点 Storm!403 释放（'delete'）。
    pub node_freed: bool,
    /// 被删帧==捕获帧 ⇒ 其 slot24 通知恰 1（E2.4）。
    pub captured_notified: Option<u32>,
    /// 捕获帧槽清零。
    pub captured_cleared: bool,
    /// 删后旧计数==1 ⇒ 注销层（[`LAYER_DEACTIVATE_VA`]）恰 1（E2.5）。
    pub layer_deactivated: Option<u32>,
}

/// 出队全链（[`LAYER_DEQUEUE_VA`] 逐式；`layer`∈0..4）：按 frame 线性查
/// 首匹配→[`LAYER_REMOVE_BODY_VA`] 移除→节点释放→被删帧==捕获帧
/// `[top+0x16c]` ⇒ slot24 通知＋清零→删后旧计数==1 ⇒ [`layer_deactivate`]
/// 注销层；未登记帧/空层＝零副作用（E2.6）。
pub fn layer_dequeue(top: &mut SimpleTopState, frame: u32, layer: u8) -> DequeueOutcome {
    let mut out = DequeueOutcome::default();
    let old_count = top.layers[layer as usize].count;
    let idx = match top.layers[layer as usize].index_of_frame(frame) {
        Some(i) => i,
        None => return out, // 未登记帧/空层＝零分配零释放零注销
    };
    let _node = top.layers[layer as usize].remove_at(idx);
    out.removed = true;
    out.node_freed = true;
    if top.captured_frame == Some(frame) {
        out.captured_notified = Some(frame); // slot24（0x6f0b8af2）
        top.captured_frame = None; // 0x6f0b8af5 清零
        out.captured_cleared = true;
    }
    if old_count == 1 {
        // 0x6f0b8b03 旧计数==1 ⇒ 0x6f0b8b0d 注销层。
        layer_deactivate(top, layer as u32);
        out.layer_deactivated = Some(layer as u32);
    }
    out
}

// ─────────────────────────
// EV10 §B 激活＝调度布防与调度 id↔事件键（C-EV10-2 后半；S2＋emu E3）
// ─────────────────────────

/// 激活体条数（91 条，四臂各 ret 4；跳表 [`ACTIVATE_JUMP_TABLE_VA`]；S2.1）。
pub const LAYER_ACTIVATE_FULL_INSTR: usize = 91;
/// 注销体条数（83 条，四臂各 ret 4；跳表 [`DEACTIVATE_JUMP_TABLE_VA`]；S2.2）。
pub const LAYER_DEACTIVATE_INSTR: usize = 83;
/// 激活臂跳表（0x6f0b75f0；层 0..3 臂入口）。
pub const ACTIVATE_JUMP_TABLE_VA: u32 = 0x6f0b_75f0;
pub const ACTIVATE_LAYER_ARMS: [u32; 4] = [0x6f0b_751c, 0x6f0b_7539, 0x6f0b_7586, 0x6f0b_75d3];
/// 注销臂跳表（0x6f0b74b0；对偶）。
pub const DEACTIVATE_JUMP_TABLE_VA: u32 = 0x6f0b_74b0;
pub const DEACTIVATE_LAYER_ARMS: [u32; 4] = [0x6f0b_740c, 0x6f0b_7423, 0x6f0b_745e, 0x6f0b_7499];
/// 布防原语（实参形 `(id, cb, ctx=top, 周期 1.0f)`；S2.13）。
pub const ARM_PRIMITIVE_VA: u32 = 0x6f05_7a90;
/// 对偶注销原语（实参形 `(id, cb, top, −1)`；S2.14）。
pub const DISARM_PRIMITIVE_VA: u32 = 0x6f05_8060;
/// 布防周期位型（1.0f＝`0x3f800000`；E3.1–E3.4 栈参）。
pub const ARM_PERIOD_BITS: u32 = 0x3f80_0000;
/// 层 4 特判站（0x6f0b74c9 `cmp eax,4`）。
pub const ACTIVATE_LAYER4_CMP_SITE: u32 = 0x6f0b_74c9;
/// 层 4 汇总旗判站（0x6f0b74ce `[ebx+0x870]`）／置旗站（0x6f0b74fd）。
pub const ACTIVATE_SUMMARY_FLAG_SITE: u32 = 0x6f0b_74ce;
pub const ACTIVATE_SET_SUMMARY_SITE: u32 = 0x6f0b_74fd;
/// 层 4 环基址站（0x6f0b74df `[ebx+0x884]`＝四槽计数域）／环步站
/// （0x6f0b74f3 `add edi,0x18`）。
pub const ACTIVATE_L4_LOOP_BASE_SITE: u32 = 0x6f0b_74df;
pub const ACTIVATE_L4_LOOP_STEP_SITE: u32 = 0x6f0b_74f3;
/// 注销清汇总旗站（0x6f0b73ed）。
pub const DEACTIVATE_CLEAR_SUMMARY_SITE: u32 = 0x6f0b_73ed;
/// 布防八站表（`(层, 调度 id, 回调体 VA)`；布防站序＝S2.5–S2.12＝
/// emu E3.1–E3.4 观察序：层1＝(8,9,0xa)／层2＝(0xc,0xb,0xe)）。
pub const LAYER_ARM_STATIONS: [(u8, u32, u32); 8] = [
    (0, 0x1, 0x6f0b_79a0),
    (1, 0x8, 0x6f0b_7a50),
    (1, 0x9, 0x6f0b_7bd0),
    (1, 0xa, 0x6f0b_7b10),
    (2, 0xc, 0x6f0b_7fd0),
    (2, 0xb, 0x6f0b_7f40),
    (2, 0xe, 0x6f0b_80d0),
    (3, 0x10, 0x6f0b_8160),
];
/// 布防/对偶注销站址表（`(层, id, cb, 激活布防站, 注销站)`；S2.5–S2.12）。
pub const LAYER_ARM_STATION_SITES: [(u8, u32, u32, u32, u32); 8] = [
    (0, 0x1, 0x6f0b_79a0, 0x6f0b_752f, 0x6f0b_7419),
    (1, 0x8, 0x6f0b_7a50, 0x6f0b_754c, 0x6f0b_7430),
    (1, 0x9, 0x6f0b_7bd0, 0x6f0b_7564, 0x6f0b_7442),
    (1, 0xa, 0x6f0b_7b10, 0x6f0b_757c, 0x6f0b_7454),
    (2, 0xc, 0x6f0b_7fd0, 0x6f0b_7599, 0x6f0b_746b),
    (2, 0xb, 0x6f0b_7f40, 0x6f0b_75b1, 0x6f0b_747d),
    (2, 0xe, 0x6f0b_80d0, 0x6f0b_75c9, 0x6f0b_748f),
    (3, 0x10, 0x6f0b_8160, 0x6f0b_75e6, 0x6f0b_74a6),
];

/// 某层布防站清单（布防站序；[`LAYER_ARM_STATIONS`] 过滤）。
pub fn arm_stations_of_layer(layer: u32) -> Vec<(u32, u32)> {
    LAYER_ARM_STATIONS
        .iter()
        .filter(|(l, _, _)| *l as u32 == layer)
        .map(|&(_, id, cb)| (id, cb))
        .collect()
}

/// 激活（[`LAYER_ACTIVATE_VA`]＝FUN_6f0b74c0 逐式）：层<4 ⇒ 布防站序登记；
/// 层 4 汇总臂＝旗已置 ⇒ 零布防（E3.5）、旗清 ⇒ 逐非空层布防＋置旗
/// （E3.6，层 0..3 序各 [`arm_stations_of_layer`]）。
pub fn layer_activate(top: &mut SimpleTopState, layer: u32) -> Vec<(u32, u32)> {
    if layer == 4 {
        if top.summary_flag {
            return Vec::new(); // 汇总旗已置 ⇒ 零布防
        }
        let mut armed = Vec::new();
        for l in 0..4u32 {
            if top.layers[l as usize].count > 0 {
                armed.extend(arm_stations_of_layer(l));
            }
        }
        top.summary_flag = true; // 0x6f0b74fd 置旗
        top.armed.extend(armed.iter().copied());
        return armed;
    }
    let armed = arm_stations_of_layer(layer);
    top.armed.extend(armed.iter().copied());
    armed
}

/// 注销（[`LAYER_DEACTIVATE_VA`]＝FUN_6f0b73b0 对偶逐式）：层<4 ⇒ 站序对偶
/// 注销登记（实参形 −1）；层 4 ⇒ 逐非空层对偶注销＋清旗（E3.7/E3.8）。
pub fn layer_deactivate(top: &mut SimpleTopState, layer: u32) -> Vec<(u32, u32)> {
    if layer == 4 {
        let mut disarmed = Vec::new();
        for l in 0..4u32 {
            if top.layers[l as usize].count > 0 {
                disarmed.extend(arm_stations_of_layer(l));
            }
        }
        top.summary_flag = false; // 0x6f0b73ed 清旗
        top.disarmed.extend(disarmed.iter().copied());
        return disarmed;
    }
    let disarmed = arm_stations_of_layer(layer);
    top.disarmed.extend(disarmed.iter().copied());
    disarmed
}

/// 调度安装器→（事件键，调度 id）全表（十三安装器 0x6f0590c0..0x6f059480
/// 指令级复读＝S2.23；E-0164/E-0170⑤ 键域在档、id 列 EV10 新增）。
pub const SCHEDULER_INSTALLERS: [(u32, u32, u32); 13] = [
    (0x6f05_90c0, 0x4006_0067, 0x1),
    (0x6f05_9110, 0x4006_0068, 0x1b),
    (0x6f05_9160, 0x4006_0064, 0x8),
    (0x6f05_91b0, 0x4006_0065, 0xa),
    (0x6f05_9200, 0x4006_0066, 0x9),
    (0x6f05_9250, 0x4005_00c8, 0xb),
    (0x6f05_92a0, 0x4005_00cc, 0xf),
    (0x6f05_92f0, 0x4005_00ca, 0xc),
    (0x6f05_9340, 0x4005_00cb, 0xd),
    (0x6f05_9390, 0x4005_00c9, 0xe),
    (0x6f05_93e0, 0x4005_00cd, 0x10),
    (0x6f05_9430, 0x4004_0065, 0x2),
    (0x6f05_9480, 0x4004_0064, 0x1c),
];

/// 调度 id→安装键（[`SCHEDULER_INSTALLERS`] 查表；层布防八 id 键全等＝
/// S2.24）。
pub fn scheduler_key_for_id(id: u32) -> Option<u32> {
    SCHEDULER_INSTALLERS
        .iter()
        .find(|(_, _, i)| *i == id)
        .map(|&(_, k, _)| k)
}

// ─────────────────────────
// EV10 §C 八回调遍历消费体（C-EV10-3；S3＋emu E4）
// ─────────────────────────

/// 合成事件类虚表（S3.1：`0x6f95655c`=CCharEvent／`0x6f956550`=CKeyEvent／
/// `0x6f956574`=CMouseEvent（拷贝 ctor [`MOUSE_COPY_CTOR_VA`] 写表））。
pub const CHAR_EVENT_VT: u32 = 0x6f95_655c;
pub const KEY_EVENT_VT: u32 = 0x6f95_6550;
pub const MOUSE_EVENT_VT: u32 = 0x6f95_6574;
/// 鼠标拷贝 ctor（＝[`TREE_WALK_PREPROCESS_VA`] 同体；E-0313 FHDRV-EV5④
/// 互逆常数同体消费）。
pub const MOUSE_COPY_CTOR_VA: u32 = 0x6f05_8560;
/// 拷贝产物字节数（0x34B＝emu E4.8 真产物）。
pub const MOUSE_EVENT_BYTES: usize = 0x34b;
/// 源坐标缩放常数位型与 VA（`[0x6f97b49c]=0x3f4ccccd`=0.8f／
/// `[0x6f97b498]=0x3f19999a`=0.6f；E-0313 在档字节钉，施加于源 +0x14/+0x18）。
pub const MOUSE_COORD_SCALE_X_BITS: u32 = 0x3f4c_cccd;
pub const MOUSE_COORD_SCALE_Y_BITS: u32 = 0x3f19_999a;
pub const MOUSE_COORD_SCALE_X_VA: u32 = 0x6f97_b49c;
pub const MOUSE_COORD_SCALE_Y_VA: u32 = 0x6f97_b498;
/// 源事件 36B 存档槽字节数（`[top+0x8d4..0x8f4]`；＝[`EVENT_COPY_OFF`] 同槽）。
pub const TREE_ARCHIVE_BYTES: usize = 36;

/// 事件类（[`LAYER_CALLBACKS`] 规范域）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventClass {
    /// 层0：CCharEvent 合成（源前三 dword）。
    Char,
    /// 层1：CKeyEvent 合成（源前四 dword）。
    Key,
    /// 层2：树走查布防侧（36B 存档＋捕获帧换座）。
    TreeWalk,
    /// 层2：捕获帧布防臂（slot20）。
    CaptureArm,
    /// 层2：拖拽释放臂（slot21）。
    DragRelease,
    /// 层3：CMouseEvent 拷贝（0x34B＋键改写＋坐标缩放）。
    Mouse,
}

/// 八回调规范（层／体 VA／条数／帧侧虚槽偏移／事件键／事件类；条数＝
/// S3.2–S3.9 钉、虚槽＝S3.11–S3.18 站 `call [eax+off]`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayerCallbackSpec {
    pub layer: u8,
    pub body_va: u32,
    pub instr: usize,
    pub slot_vt_off: usize,
    pub key: u32,
    pub event: EventClass,
}

/// 八回调全表（布防站序）。
pub const LAYER_CALLBACKS: [LayerCallbackSpec; 8] = [
    LayerCallbackSpec {
        layer: 0,
        body_va: 0x6f0b_79a0,
        instr: 62,
        slot_vt_off: 0x40,
        key: 0x4006_0067,
        event: EventClass::Char,
    },
    LayerCallbackSpec {
        layer: 1,
        body_va: 0x6f0b_7a50,
        instr: 65,
        slot_vt_off: 0x44,
        key: 0x4006_0064,
        event: EventClass::Key,
    },
    LayerCallbackSpec {
        layer: 1,
        body_va: 0x6f0b_7b10,
        instr: 65,
        slot_vt_off: 0x48,
        key: 0x4006_0065,
        event: EventClass::Key,
    },
    LayerCallbackSpec {
        layer: 1,
        body_va: 0x6f0b_7bd0,
        instr: 65,
        slot_vt_off: 0x4c,
        key: 0x4006_0066,
        event: EventClass::Key,
    },
    LayerCallbackSpec {
        layer: 2,
        body_va: 0x6f0b_7fd0,
        instr: 85,
        slot_vt_off: 0x38,
        key: 0x4005_00ca,
        event: EventClass::TreeWalk,
    },
    LayerCallbackSpec {
        layer: 2,
        body_va: 0x6f0b_7f40,
        instr: 48,
        slot_vt_off: 0x50,
        key: 0x4005_00c8,
        event: EventClass::CaptureArm,
    },
    LayerCallbackSpec {
        layer: 2,
        body_va: 0x6f0b_80d0,
        instr: 48,
        slot_vt_off: 0x54,
        key: 0x4005_00c9,
        event: EventClass::DragRelease,
    },
    LayerCallbackSpec {
        layer: 3,
        body_va: 0x6f0b_8160,
        instr: 56,
        slot_vt_off: 0x58,
        key: 0x4005_00cd,
        event: EventClass::Mouse,
    },
];

/// 层0 合成 CCharEvent（0x20B 头域；E4.1 逐域）：`+0` vt／`+4` 0／`+8` 键
/// 0x40060067／`+0xc` 0／`+0x10..+0x20`＝源事件前三 dword。
pub fn synth_char_event(source: &[u32; 3]) -> [u32; 8] {
    [
        CHAR_EVENT_VT,
        0,
        0x4006_0067,
        0,
        source[0],
        source[1],
        source[2],
        0,
    ]
}

/// 层1 合成 CKeyEvent（0x24B 头域；E4.5–E4.7 逐域）：`+0` vt／`+4` 0／
/// `+8` 键／`+0xc` 0／`+0x10..+0x24`＝源前四 dword。
pub fn synth_key_event(key: u32, source: &[u32; 4]) -> [u32; 10] {
    [
        KEY_EVENT_VT,
        0,
        key,
        0,
        source[0],
        source[1],
        source[2],
        source[3],
        0,
        0,
    ]
}

/// CMouseEvent 拷贝（[`MOUSE_COPY_CTOR_VA`] 真产物 0x34B；`source`＝源事件
/// 字节 ≥[`MOUSE_EVENT_BYTES`]，不足 ⇒ None＝引擎界内读取、产品不越界
/// 产值）。头域重建（E4.8 逐域）：`+0` vt／`+4` 0／`+8` 键改写 0x400500cd／
/// `+0xc` 0／`+0x10..+0x24`＝**源头 5 dword**（源 `+0x0..+0x14` 平移）／
/// `+0x24`/`+0x28`＝源 `+0x14`/`+0x18` ×(0.8f,0.6f)（f32 位型施加；位级
/// 权威＝emu E4.8 模型逐字节相等在档）／`+0x2c/+0x30`＝源 `+0x1c/+0x20`
/// 平移／尾段 `+0x34..`＝源 `+0x34..` 平拷。
pub fn mouse_copy_event(key: u32, source: &[u8]) -> Option<Vec<u8>> {
    if source.len() < MOUSE_EVENT_BYTES {
        return None;
    }
    let mut out = vec![0u8; MOUSE_EVENT_BYTES];
    out[0..4].copy_from_slice(&MOUSE_EVENT_VT.to_le_bytes());
    out[8..12].copy_from_slice(&key.to_le_bytes());
    out[0x10..0x24].copy_from_slice(&source[0x00..0x14]);
    let sx = f32::from_bits(MOUSE_COORD_SCALE_X_BITS);
    let sy = f32::from_bits(MOUSE_COORD_SCALE_Y_BITS);
    let ox = f32::from_le_bytes(source[0x14..0x18].try_into().ok()?);
    let oy = f32::from_le_bytes(source[0x18..0x1c].try_into().ok()?);
    out[0x24..0x28].copy_from_slice(&(ox * sx).to_le_bytes());
    out[0x28..0x2c].copy_from_slice(&(oy * sy).to_le_bytes());
    out[0x2c..0x34].copy_from_slice(&source[0x1c..0x24]);
    out[0x34..].copy_from_slice(&source[0x34..]);
    Some(out)
}

/// 层槽遍历回调（层0/1/3 形；[`LAYER_CALLBACKS`] 规范；E4.1–E4.8）：按
/// 槽存储序逐帧调 `handler`（帧侧 `call [vt+slot]` 注入口），**首非零
/// 断链**；返回 `!handled`（`sete al`：有处理返 0／全零或空层返 1）。
pub fn layer_traverse(slot: &LayerSlotState, mut handler: impl FnMut(u32) -> u32) -> u32 {
    let mut handled = false;
    for node in &slot.data {
        if handler(node.0) != 0 {
            handled = true;
            break;
        }
    }
    if handled {
        0
    } else {
        1
    }
}

/// 捕获帧布防臂（FUN_6f0b7f40 逐式；E4.12–E4.14）：捕获帧存在 ∧ 无拖拽帧
/// ⇒ 捕获帧 slot20（键 0x400500c8）→ `[top+0x170]`=捕获帧、返 0；拖拽帧
/// 已存在 ⇒ 零调用返 1；无捕获帧 ⇒ 零调用返 1。
pub fn capture_arm_step(top: &mut SimpleTopState, handler: impl FnOnce(u32) -> u32) -> u32 {
    match (top.captured_frame, top.drag_frame) {
        (Some(cap), None) => {
            let _ = handler(cap);
            top.drag_frame = Some(cap);
            0
        }
        _ => 1,
    }
}

/// 拖拽释放臂（FUN_6f0b80d0 逐式；E4.15–E4.16）：拖拽帧存在 ⇒ 其 slot21
/// （键 0x400500c9）→ `[top+0x170]` 清零、返 0；空 ⇒ 零调用返 1。
pub fn drag_release_step(top: &mut SimpleTopState, handler: impl FnOnce(u32) -> u32) -> u32 {
    match top.drag_frame.take() {
        Some(drag) => {
            let _ = handler(drag);
            0
        }
        None => 1,
    }
}

// ─────────────────────────
// EV10 §C 帧侧进出层与 slot25/26 成对（S3.37–S3.46）
// ─────────────────────────

/// 帧进层（FUN_6f0b95d0 22 条 ret 8；S3.38）：位 `[frame+0x8c]` 未置 ∧
/// 已挂 top `[frame+0x94]` → 登记（[`LAYER_QUEUE_BODY_VA`]）→ 置位。
pub const FRAME_ENTER_LAYER_VA: u32 = 0x6f0b_95d0;
/// 帧离层（FUN_6f0b9570 22 条 ret 4 对偶出队清位；S3.39）。
pub const FRAME_LEAVE_LAYER_VA: u32 = 0x6f0b_9570;
/// 帧层兴趣位槽 `[frame+0x8c]`（＝[`TRIGGER_SLOT_LAYERS_OFF`] 同槽）。
pub const FRAME_LAYER_BITS_OFF: usize = 0x8c;
/// 挂接旗槽 `[frame+0x94]`（＝[`TRIGGER_SLOT_GATE94_OFF`] 同槽）。
pub const FRAME_ATTACHED_OFF: usize = 0x94;
/// 帧侧进出层 E8 宿主站（S3.41 在档 8 处；业务语义＝EV10 移交沿留）。
pub const FRAME_LAYER_HOST_SITES: [u32; 8] = [
    0x6f0b_b38d,
    0x6f0c_18b0,
    0x6f37_ec52,
    0x6f38_0e3f,
    0x6f38_0f19,
    0x6f38_3d92,
    0x6f38_4d22,
    0x6f39_221d,
];

/// 帧层位域（[`FRAME_LAYER_BITS_OFF`]/[`FRAME_ATTACHED_OFF`] 宿主侧镜像）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FrameLayerBits {
    pub layer_bits: u32,
    pub attached: bool,
}

/// 帧进层（真值＝已登记）；未挂 top／位已置 ⇒ 零副作用返 false。
pub fn frame_enter_layer(frame: &mut FrameLayerBits, layer: u8, register: impl FnOnce()) -> bool {
    if frame.attached && frame.layer_bits & (1 << layer) == 0 {
        register();
        frame.layer_bits |= 1 << layer;
        true
    } else {
        false
    }
}

/// 帧离层（真值＝已出队清位）；未挂 top／位未置 ⇒ 零副作用返 false。
pub fn frame_leave_layer(frame: &mut FrameLayerBits, layer: u8, dequeue: impl FnOnce()) -> bool {
    if frame.attached && frame.layer_bits & (1 << layer) != 0 {
        dequeue();
        frame.layer_bits &= !(1 << layer);
        true
    } else {
        false
    }
}

/// 摘离 top 槽体 slot25（FUN_6f0b96b0 42 条两出口各 ret，sha16
/// `d0319f4719c0c0a3`；四层位环出队→[`DETACH_CHILD_HELPER_VA`] 摘子对象→
/// slot12→挂接旗清零→子帧 slot25 级联→恒返 1；slot25 E8 零站＝S3.44）。
pub const DETACH_TOP_BODY_VA: u32 = 0x6f0b_96b0;
pub const DETACH_TOP_INSTR: usize = 42;
/// 摘子对象体（调用站钉＝EV10 移交沿留：体级未转录）。
pub const DETACH_CHILD_HELPER_VA: u32 = 0x6f0b_8980;
/// slot25 虚槽偏移（`[vt+0x64]`；52 表与 slot26 成对＝S3.45）。
pub const SLOT25_VT_OFF: usize = 0x64;
/// slot25/slot26 成对计数（52 张 RTTI 具名虚表 `[vt+0x64]`=
/// [`DETACH_TOP_BODY_VA`] ∧ `[vt+0x68]`=[`TRIGGER_SLOT_BODY_VA`]＝S3.45；
/// ＝[`SIMPLE_FRAME_SLOT26_VTS`] 同集）。
pub const SLOT25_26_PAIRED_VT_COUNT: usize = 52;
/// 新捕获帧通知虚槽（slot23＝`[vt+0x5c]`；树走查换座站 0x6f0b80a8）。
pub const NEW_CAPTURED_NOTIFY_VT_OFF: usize = 0x5c;
/// CSimpleFrame 关停体（0x6f0b8f30；写表 [`SHUTDOWN_FRAME_VT`]=
/// `.?AVCSimpleFrame@@`→四层位环出队→摘子对象→摘 +0x178 链→
/// `[frame+0x68]`=0；S3.46）。
pub const SIMPLE_FRAME_SHUTDOWN_BODY_VA: u32 = 0x6f0b_8f30;
pub const SHUTDOWN_FRAME_VT: u32 = 0x6f95_c8a4;
pub const SHUTDOWN_CHAIN_OFF: usize = 0x178;
pub const SHUTDOWN_ENABLED_OFF: usize = 0x68;
/// 挂 top 槽体（FUN_6f0ba100）挂接旗写站（0x6f0ba164 `[frame+0x94]=1`）；
/// 四层位环登记站＝[`TRIGGER_SLOT_LAYER_CALL_SITE`] 同站 0x6f0ba141。
pub const ATTACH_FLAG_SITE: u32 = 0x6f0b_a164;

/// 挂 top 体逐式（S3.42）：四层位环逐位以优先级 −1 重登记→挂接旗
/// `[frame+0x94]`=1。体条数两读并存：EV9 e0333j 形 [`TRIGGER_SLOT_INSTR`]
/// =52／EV10 e0333k S3.42 形 n=34（sha16 `a5027005040ef64d`）＝回扫边界
/// 判据差异，勘误候选归归属窗（两读并存不互删）。
pub const ATTACH_TOP_BODY_INSTR_E0333K: usize = 34;
pub const ATTACH_TOP_BODY_SHA16_E0333K: &str = "a5027005040ef64d";
