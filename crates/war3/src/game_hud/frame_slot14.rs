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
//! 遍历/出队消费侧＝沿留。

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
/// 0x6f0ba0f0 13 字节 thunk：〔ecx+0x90〕=1（站 0x6f0ba0f0）→尾跳
/// [eax+0x68]＝slot26（站 0x6f0ba0fc）。
pub const SET_GATE90_THUNK_VA: u32 = 0x6f0b_a0f0;
pub const SET_GATE90_THUNK_TAIL_SITE: u32 = 0x6f0b_a0fc;
pub const SET_GATE90_SLOT26_VT_OFF: usize = 0x68;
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
