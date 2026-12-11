//! 控件事件号起源链产品化（`glue::evtchain`，E-0101；零桥写码刀）。
//!
//! 证据：`docs/evidence/e0101.md` 事实①-⑥ + 尾部收口注记所引 E-0102 事实⑤
//! （fire 链定案）。链路全序：
//!
//! ```text
//! 屏槽55 loader（glue::events 注册对全表，E-0136）
//!   └─ FUN_6f2922d0("控件名", 事件号)            ← 事实① 注册对三步链
//!       ├─ FUN_6f09ef40   查子控件（FDF 名 → 控件）
//!       ├─ FUN_6f7c0920   CControlSet 集挂链（节点/引用计数/可见门控）
//!       └─ FUN_6f0bf020   类别键族分流（模型 window::observer，E-0133）
//!           └─ 控件槽2 = FUN_6f056af0(0x40090064, 事件号, screen)   ← 事实②
//!               └─ AUObserverEventReg 节点：[1]=类别键 [2]=观察者 [3]=载荷
//! 用户输入 ─虚调→ CControl 槽4 = FUN_6f056300 引用计数守卫    ← E-0102 事实⑤
//!   └─ FUN_6f056340 桶走查（模型 observer::walk）
//!       └─ 命中：event+8 = 节点[3] 载荷覆写 → 观察者槽3（vt+0xC）   ← 事实③
//!           └─ 屏槽3 case 号 = 槽55 注册载荷（注册⊆case 断言面 glue::events）
//! ```
//!
//! 结构：
//! - [`targets`]：VA/全局/槽位锚（注册三步、fire 守卫、槽7 激活、槽66/67、
//!   鼠标路径反证）；
//! - [`CCONTROL_EXPECTED_SLOTS`]：CControl 主 vt 八槽活档期望值（E-0101
//!   活档直读面）；
//! - [`RegPairStep`]/[`reg_pair_steps`]：注册对三步链模型（事实①）；
//! - [`ControlFireState`]/[`FireCall`]/[`fire_chain`]：fire 守卫 + 派发全序
//!   模型（事实②③ + E-0102 事实⑤；派发体复用 [`crate::window::observer::walk`]）；
//! - [`ActiveControlGlobal`]/[`ActivationCall`]/[`activate`]：槽7 激活语义
//!   模型（事实④）；
//! - [`VisibilityPropagation`]/[`propagate`]：槽66 可见性传播模型（事实⑤）。
//!
//! **未证处不实现**（e0101.md 未决②③④⑥原样沿留）：槽36/37 通知体内容、
//! 槽65 体、AUObserverEventReg 摘链析构次序（observer.rs 布局级已承载）、
//! fire 的虚调用位枚举（鼠标点击→激活→fire 入口另寻，事实⑥）。槽67 param
//! 门极性未在档（仅二目标体 VA，不猜 A/B 映射）。
//!
//! # E-0094 零桥收口追加段（并行窗W2；撞面仲裁后独有面）
//!
//! 证据：`docs/evidence/e0094.md` 事实①②⑥ + 未决④⑤零桥收口注记 +
//! `evidence/summaries/e0094-event-dispatch.txt`（104 断言）+ raw e94a-e94e
//! 伪码逐行。广播三族/上冒对/槽3/槽9/构建器/覆写①②锚与模型归
//! `glue::hostface`（并行窗L 2a9fbf4）+ `window::dispatch`（并行窗J
//! b6ea9cb，含覆写③查询门/变换矩阵/内层结构派发），槽4/5 基体与观察者
//! 模型归 `window::pump`（E-0104）——本文件零重复。本段结构：
//!
//! - [`xrefs`]：探针 xref 组四计数产品化（157/1272/87+3/4）+ 基体三
//!   代码引用点 + cd50 四调用点；
//! - [`thunk_forms`]：槽14-24 别名 thunk 字节形态（标准形/槽17 变体）；
//! - [`layer_teardown`]：层拆解链尾段锚（全局释放四联/拆解事件键
//!   0x40070064/静态镜像 0x6fb66348）；
//! - [`slot19`]：未决⑤收口——真体查询门+静态镜像+槽4 派发（实参为
//!   事件结构非 LPMSG、无坐标换算）；
//! - [`pump_frame`]：未决④收口——泵外框头/尾、填充界唯一写点
//!   FUN_6f153651（环形压入体）、回绕 helper。
//!   FUN_6f153651（环形压入体）、回绕 helper。
//!   FUN_6f153651（环形压入体）、回绕 helper。

use crate::window::observer::{self, FamilyAction};
use crate::window::pump::GlueEvent;
use std::collections::VecDeque;

/// 起源链 VA/全局/槽位锚（E-0101 详情档逐址；与既有模块同址的锚在注释标互证源）。
pub mod targets {
    // ---- 事实①：注册对三步链 ----
    /// 注册对助手 `FUN_6f2922d0("控件名", 事件号)`（屏槽55 loader 惯用入口；
    /// == `super::events::REG_HELPER_ORIGIN`，E-0102/E-0136 同址）。
    pub const REG_PAIR_HELPER: u32 = 0x6F29_22D0;
    /// 三步①：按名查子控件（名 → 控件指针，返 +0x18）。
    pub const FIND_CHILD: u32 = 0x6F09_EF40;
    /// 三步②：CControlSet 集挂链体（CControlSet.cpp:0x17）。
    pub const CONTROL_SET_ADD: u32 = 0x6F7C_0920;
    /// CControlSet 节点池尺寸类（0x14B）。
    pub const SET_NODE_SIZE: usize = 0x14B;
    /// 双向控件集链挂点（screen +4）。
    pub const SET_LINK_FIELD: usize = 0x4;
    /// 控件 +4 引用计数（集挂链 ++；fire 守卫 ++/-- 同域）。
    pub const CONTROL_REFCOUNT: usize = 0x4;
    /// 节点[3]（1 基）＝可见门控字段偏移。
    pub const SET_NODE_GATE: usize = 0xC;
    /// 可见门控取值：控件 +0xb0 & 3。
    pub const CONTROL_VISIBLE_FIELD: usize = 0xB0;
    pub const CONTROL_VISIBLE_MASK: u32 = 0x3;
    /// 三步③：类别键族分流 `FUN_6f0bf020(事件号, screen, 1)`
    /// （== `crate::window::observer::targets::FAMILY_ROUTER`，E-0133）。
    pub const FAMILY_ROUTER: u32 = 0x6F0B_F020;
    /// 正路径绑定：CControl 槽2 `FUN_6f056af0(0x40090064, 事件号, screen)`
    /// （== `observer::targets::SLOT2_WRAPPER`；0x40090064 类别键 ==
    /// `observer::targets::KEY_CONTROL` == `super::events::KEY_CONTROL_STANDARD`）。
    pub const CCONTROL_SLOT2: u32 = 0x6F05_6AF0;

    // ---- 事实②：观察者记录（节点/池布局归 window::observer，此处不重复） ----
    /// AUObserverEventReg 节点 AU 内存标记串
    /// （== `observer::targets::DEBUG_NAME_NODE`）。
    pub const AU_MARKER_STRING: usize = 0x6FB7_B5C0;

    // ---- E-0102 事实⑤：fire 入口守卫（收口注记接线） ----
    /// fire 公共入口＝CControl 槽4（vt+0x10）`FUN_6f056300`：引用计数守卫，
    /// 零直接调用方＝纯虚槽入口（== `super::bnet::SLOT5_FIRE_GUARD`）。
    pub const FIRE_ENTRY: u32 = 0x6F05_6300;
    /// fire 唯一下游＝桶走查 `FUN_6f056340`（模型
    /// [`crate::window::observer::walk`]；唯一调用边，E-0102 e102e 断言）。
    pub const FIRE_WALK: u32 = 0x6F05_6340;

    // ---- 事实④：槽7 激活语义 ----
    /// CControl 槽7 基体（活档槽值锚见 [`CCONTROL_EXPECTED_SLOTS`]）。
    pub const SLOT7_BASE: u32 = 0x6F09_D000;
    /// 槽7 体 `FUN_6f09cfd0`（this ≠ 全局活动控件时三步激活）。
    pub const SLOT7_BODY: u32 = 0x6F09_CFD0;
    /// 全局活动控件 `DAT_6fbb9d90`。
    pub const ACTIVE_CONTROL_GLOBAL: usize = 0x6FBB_9D90;
    /// 焦点持有者 `DAT_6fbb9d98`（E-0061/E-0094）——与活动控件为**两个不同
    /// 全局**（事实④辨析锚）。
    pub const FOCUS_HOLDER_GLOBAL: usize = 0x6FBB_9D98;
    /// 激活通知槽：this -> vt+0x90（槽36）。
    pub const SLOT36_ACTIVATE_VT: usize = 0x90;
    /// 失活通知槽：旧活动控件 -> vt+0x94（槽37）。
    pub const SLOT37_DEACTIVATE_VT: usize = 0x94;

    // ---- 事实⑤：槽66 可见性传播 + 槽67 ----
    /// CControl 槽66 基体 `FUN_6f0bf4f0`。
    pub const SLOT66_BASE: u32 = 0x6F0B_F4F0;
    /// 位测试体 `FUN_6f0be380`（0x10/0x40/0x20 三路驱动）。
    pub const SLOT66_BIT_TEST: u32 = 0x6F0B_E380;
    /// 查询体 `FUN_6f0be360`（0x10 路以实参 2 调用）。
    pub const SLOT66_QUERY: u32 = 0x6F0B_E360;
    /// 槽65 子项获取（vt+0x104）。
    pub const SLOT65_CHILD_GETTER_VT: usize = 0x104;
    /// 父可见位对槽 52/53（vt+0xD0/0xD4；E-0094 上冒 34/35 同目标族）。
    /// **极性**（E-0177＋E-0325 增补十一事实㊵〔E-0059 极性勘正候选采纳〕＋
    /// 增补十二事实㊻ 消费谱）：槽52＝**隐藏**（`FUN_6f09a320` `or [this+0xb0],1`；
    /// 唯一直接 caller＝tooltip 创建体 `FUN_6f288840` 站 `0x6f2888aa`）／
    /// 槽53＝**显示**（`FUN_6f09d450` `and [this+0xb0],~1`；直接 E8＝0，E9 恰 1
    /// ∈`FUN_6f0a3ba0`）——2026-12-11 MENU-FOCUS8-W 正名（旧名 `SLOT52_SHOW_VT`／
    /// `SLOT53_HIDE_VT`＝E-0059 旧极性误名；值不变）。两槽直接 caller 谱＝
    /// 增补十二事实㊻（slot52 E8 恰 1＋E9 恰 1／slot53 E8 0＋E9 恰 1；各恰 85
    /// vtable 引用＝虚分派主导）。
    pub const SLOT52_HIDE_VT: usize = 0xD0;
    pub const SLOT53_SHOW_VT: usize = 0xD4;
    /// 槽54（vt+0xd8）：0x20 路卸载引用（实参 1）+ 计数回落自删。
    pub const SLOT54_UNLOAD_VT: usize = 0xD8;
    /// 0x20 路卸载引用字段对（this+0x1bc / this+0x1c0）。
    pub const UNLOAD_REF_FIELDS: [usize; 2] = [0x1BC, 0x1C0];
    /// CControl 槽67 基体 `FUN_6f0a95f0`（param 门）。
    pub const SLOT67_BASE: u32 = 0x6F0A_95F0;
    /// 槽67 param 门二目标体（E-0074 未决④薄件归位；**门极性未在档**，
    /// A/B 映射不猜）。
    pub const SLOT67_PARAM_BODIES: [u32; 2] = [0x6F0B_E2D0, 0x6F0B_F2F0];

    // ---- 事实⑥：鼠标路径反证 ----
    /// hwnd→命中控件解析器 `FUN_6f149710`（== `crate::window::pump::targets::HWND_RESOLVER`）。
    pub const HWND_RESOLVER: u32 = 0x6F14_9710;
    /// 键盘 UI 分发器 `FUN_6f14e350`（== `pump::targets::UI_DISPATCHER`；E-0094）。
    pub const KEYBOARD_DISPATCHER: u32 = 0x6F14_E350;
    /// TAB 取焦点 `FUN_6f149750`。
    pub const TAB_FOCUS: u32 = 0x6F14_9750;
    /// `FUN_6f149710` xref 池归属（事实⑥）：恰 4 处＝键盘分发器×3（E-0094
    /// 已解）+ TAB 取焦点×1——**鼠标点击不走 hwnd 解析器**。
    pub const HWND_RESOLVER_XREF_POOL: [(u32, u32); 2] = [(KEYBOARD_DISPATCHER, 3), (TAB_FOCUS, 1)];
}

/// CControl 主 vtable 八槽活档期望值（E-0101 活档直读；经
/// [`crate::rtti::read_vtable`] 逐槽校验，(槽号, 体 VA)）。
///
/// 槽2/3 与 `super::controls::behavior`/`super::overrides::SLOT3_BASELINE_VA`
/// 同址互证；槽60/61 为 E-0074 通知对基值；槽66/67 为事实⑤基体。
pub const CCONTROL_EXPECTED_SLOTS: [(usize, u32); 8] = [
    (2, 0x6F05_6AF0), // 绑定原语（事实②）
    (3, 0x6F09_B470), // 事件分发基线（转发 this+0x20 对象其表 +0xc）
    (7, 0x6F09_D000), // 激活基体（事实④）
    (19, 0x6F0B_EEA0),
    (60, 0x6F0B_EFD0), // E-0074 通知对
    (61, 0x6F0B_F010),
    (66, 0x6F0B_F4F0), // 可见性传播（事实⑤）
    (67, 0x6F0A_95F0),
];

/// 注册对三步链单步效果（事实①；`FUN_6f2922d0("控件名", 事件号)` 展开）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegPairStep {
    /// ① `FUN_6f09ef40`：按名查子控件（返回控件，模型以 id 承载）。
    FindChild { name: String, control: u32 },
    /// ② `FUN_6f7c0920`：0x14B 节点挂 screen+4 双向控件集链、控件 +4
    /// 引用计数 ++、节点[3]＝可见门控（控件 +0xb0 & 3）。
    SetAdd { control: u32, gate: u32 },
    /// ③ `FUN_6f0bf020(事件号, screen, 1)`：类别键族分流——正路径
    /// `slot2(0x40090064, 事件号, screen)`，负路径（观察者 0）＝注销
    /// `FUN_6f056e00(0x40090064, screen)`（模型
    /// [`observer::category_key_family`]）。
    FamilyRoute { action: FamilyAction },
}

/// 注册对三步链模型：给定控件名/事件号/观察者屏 id 与控件可见位
/// （+0xb0 原值），产出三步效果与末步分流动作。
///
/// 实例锚（事实①）：COptionsMenu 装载器 `GameplayButton=0 / VideoButton=1 /
/// SoundButton=2`，与该屏槽3 case 0/1/2 对合（`super::events::SCREEN_EVENTS`
/// OptionsMenu 注册对）。
pub fn reg_pair_steps(
    name: &str,
    event_no: u32,
    screen: u32,
    control: u32,
    visible_bits: u32,
) -> Vec<RegPairStep> {
    vec![
        RegPairStep::FindChild {
            name: name.to_string(),
            control,
        },
        RegPairStep::SetAdd {
            control,
            gate: visible_bits & targets::CONTROL_VISIBLE_MASK,
        },
        RegPairStep::FamilyRoute {
            action: observer::category_key_family(event_no, Some(screen), true),
        },
    ]
}

/// fire 守卫侧控件状态（E-0102 事实⑤：this+4 引用计数 / this+8 观察者
/// 真表宿主域有无）。
#[derive(Debug, Clone, Default)]
pub struct ControlFireState {
    /// 控件 +4 引用计数（fire 守卫 ++/--；集挂链 ++ 同域）。
    pub refcount: u32,
    /// this+8（观察者表宿主域）非空＝已注册过观察者。
    pub has_observer_table: bool,
}

/// fire 入口效果序（`FUN_6f056300`；CControl 槽4 纯虚入口）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FireCall {
    /// this+8 门（真表宿主域空＝无观察者，不进派发）。
    Gate(bool),
    /// this+4 引用计数 ++。
    RefInc,
    /// 派发 `FUN_6f056340`（唯一调用边；模型 [`observer::walk`]）。
    Walk,
    /// this+4 引用计数 --（携带回落后值）。
    RefDec(u32),
    /// 归零虚调 vt[0]（自删）。
    SelfDelete,
}

/// fire 链全序模型（事实②③ + E-0102 事实⑤）：
/// 守卫门 → 计数 ++ → 桶走查（命中节点[3] 载荷覆写 `event+8` → 节点[2]
/// 观察者槽3〔vt+0xC〕以事件结构调用，非 0 置 consumed——**屏槽3 就是
/// 观察者回调，槽3 case 号＝槽55 注册载荷**）→ 计数 -- → 归零自删。
///
/// `ev.key` 传入须为类别键（0x40090064——fire 键域）；命中后 `ev.key`
/// 被节点载荷覆写（回写先于回调，E-0115 事实②）。派发体零重实现，
/// 直用 [`observer::walk`]。
pub fn fire_chain(
    control: &mut ControlFireState,
    table: &mut observer::ObserverTable,
    pool: &mut observer::NodePool,
    ev: &mut GlueEvent,
    script: &mut VecDeque<observer::WalkOutcome>,
) -> Vec<FireCall> {
    let mut calls = Vec::new();
    if !control.has_observer_table {
        calls.push(FireCall::Gate(false));
        return calls;
    }
    calls.push(FireCall::Gate(true));
    calls.push(FireCall::RefInc);
    control.refcount = control.refcount.saturating_add(1);
    calls.push(FireCall::Walk);
    observer::walk(table, pool, ev.key, ev, script);
    control.refcount = control.refcount.saturating_sub(1);
    calls.push(FireCall::RefDec(control.refcount));
    if control.refcount == 0 {
        calls.push(FireCall::SelfDelete);
    }
    calls
}

/// 全局活动控件 `DAT_6fbb9d90` 模型（事实④）。
#[derive(Debug, Clone, Default)]
pub struct ActiveControlGlobal {
    pub current: Option<u32>,
}

/// 槽7 激活效果序（`FUN_6f09cfd0` 体语义）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivationCall {
    /// 旧活动控件 -> vt+0x94（槽37）失活通知。
    DeactivateOld { control: u32 },
    /// `DAT_6fbb9d90` 全局写 this。
    GlobalSwitch { control: u32 },
    /// this -> vt+0x90（槽36）激活通知。
    ActivateNew { control: u32 },
}

/// 槽7 激活语义模型（事实④）：this ≠ 全局活动控件时三步
/// （旧失活通知 → 全局写 this → 新激活通知＝**双侧通知**）；相等时无效果。
///
/// E-0094 VK_RETURN types 6/10/0x10/0x14 的落点即本槽；活动控件全局
/// [`targets::ACTIVE_CONTROL_GLOBAL`] 与焦点持有者
/// [`targets::FOCUS_HOLDER_GLOBAL`]（E-0061/E-0094）为两个不同全局。
pub fn activate(global: &mut ActiveControlGlobal, this_control: u32) -> Vec<ActivationCall> {
    if global.current == Some(this_control) {
        return Vec::new();
    }
    let mut calls = Vec::with_capacity(3);
    if let Some(old) = global.current.take() {
        calls.push(ActivationCall::DeactivateOld { control: old });
    }
    global.current = Some(this_control);
    calls.push(ActivationCall::GlobalSwitch {
        control: this_control,
    });
    calls.push(ActivationCall::ActivateNew {
        control: this_control,
    });
    calls
}

/// 槽66 可见性传播路（事实⑤；`FUN_6f0be380` 位测试三分支）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VisibilityPropagation {
    /// 位 0x10：槽65（vt+0x104）取子项(0) → 按 `FUN_6f0be360(2)` 查询结果
    /// 走父槽 52/53 可见位对。
    ChildVisible { child_index: u32, query_arg: u32 },
    /// 位 0x40：子项(1) → 门控（1|0x10）走父槽 52/53。
    ChildState { child_index: u32, gate_mask: u32 },
    /// 位 0x20：卸载 this+0x1bc/+0x1c0 引用——槽54（vt+0xd8）(1) + 计数
    /// 回落自删。
    UnloadRefs,
}

/// 父可见位对目标（槽 52/53，E-0059 命名族；与 E-0094 上冒 34/35 同目标）。
pub const PARENT_VISIBILITY_PAIR: (usize, usize) = (52, 53);

/// 槽66 可见性传播模型：按位测试（0x10 → 0x40 → 0x20 证据分支序）产出
/// 各路效果。无证据位（其余位组合）不产生效果——组合序未在档，不猜。
pub fn propagate(bits: u32) -> Vec<VisibilityPropagation> {
    let mut out = Vec::new();
    if bits & 0x10 != 0 {
        out.push(VisibilityPropagation::ChildVisible {
            child_index: 0,
            query_arg: 2,
        });
    }
    if bits & 0x40 != 0 {
        out.push(VisibilityPropagation::ChildState {
            child_index: 1,
            gate_mask: 1 | 0x10,
        });
    }
    if bits & 0x20 != 0 {
        out.push(VisibilityPropagation::UnloadRefs);
    }
    out
}

// ---------------------------------------------------------------------------
// E-0094 零桥收口追加段（并行窗W2；撞面仲裁后独有面）。
//
// 撞面仲裁存证：本窗开工基 1ad53ed 上 E-0094 余面尚未产品化；运行中并行窗L
// 先落并提交 `glue::hostface`（2a9fbf4：事实②③⑤⑥+①槽3 锚族与模型）、
// 并行窗J 再落并提交 `window::dispatch`（b6ea9cb：广播守卫族/上冒对/
// 当前屏对/TAB 双链/覆写三例模型含查询门·第二掩码·变换矩阵·内层结构
// 派发·清除），两窗双模块并存共面互证（TRACKS 4d84d78 在案）。按最小
// 面原则，本段全部撤出与 L/J 重复的广播/上冒/覆写三例锚与模型，仅保留
// 本窗零桥取得的**独有面**：
// - [`xrefs`]：探针 xref 组四计数产品化（157/1272/87+3/4）+ 基体三代码
//   引用点 + cd50 四调用点（活档字节复验在测试）；
// - [`thunk_forms`]：槽14-24 别名 thunk 字节形态（10 标准形 9 字节 +
//   槽17 DAT_6fbb9d84 重定向变体——L/J 均未落字节形）；
// - [`layer_teardown`]：层拆解链 `FUN_6f098f50` 尾段锚——全局释放四联
//   （DAT_6fbb9d88/8c/90/94 → vt+0x74/0x8C/0x94/0xA0 通知并清）、焦点
//   全局清、拆解事件键 0x40070064/静态镜像 0x6fb66348 槽4 派发（L 仅落
//   「LAYERNODE 压栈」一锚，J 未触）；
// - [`slot19`]：**未决⑤收口**——CControl 槽19 真体（薄壳 0x6f0beea0→
//   真体 0x6f0be530：查询门 0x4009006b + 静态镜像 0x6fb66488 + 槽4
//   派发），实参为事件结构**非 LPMSG、无坐标换算**（L 落 walker=解析器
//   面，J 注记未决⑤沿留）；
// - [`pump_frame`]：**未决④收口**——泵外框头/尾边界、填充界
//   [0x6fbdab78] 唯一写点=环形压入体 FUN_6f153651、回绕 helper、退出对
//   立即数计数 13/10、外框恰 2 调用点（L/J 均注记未决④沿留）。
// 覆写例三深场面（查询门 0x10064/第二掩码 this[0x181]/渲染前置三链/
// 2×2 变换/内层结构+派发+清除）已由 J `window::dispatch` 双覆盖，本文件
// 不重复落。

/// 探针 xref 归属组产品化（E-0094 摘要 §六；104 断言之 xref 组）。
pub mod xrefs {
    /// 槽4 体 `0x6f0991f0` 引用总数 157（全落 vtable 数据区
    /// [0x6f950000,0x6f9A0000)——帧族 vtable 全景；活档字节复验：全文件
    /// 4 字节模式恰 157）。
    pub const SLOT4_REF_COUNT: usize = 157;
    /// 槽5 体 `0x6f056300` 引用总数 1272（几乎每个帧族 vtable 均含）。
    pub const SLOT5_REF_COUNT: usize = 1272;
    /// 槽14 基体 `0x6f09ba20` 数据引用（活档字节恰 87；探针总数 90 =
    /// 数据 87 + 代码 3）。
    pub const SLOT14_DATA_REF_COUNT: usize = 87;
    /// 槽14 基体代码引用恰 3 = 覆写三例基体直调（E8 0x6f367ca1〔例二〕/
    /// 0x6f3a2e3d〔例三〕+ E9 0x6f2d7b5b〔例一尾跳〕）。
    pub const SLOT14_CODE_REF_COUNT: usize = 3;
    pub const SLOT14_CODE_REF_SITES: [u32; 3] = [0x6F36_7CA1, 0x6F3A_2E3D, 0x6F2D_7B5B];
    /// `FUN_6f09cd50` 恰 4 引用（全 E8 调用：槽33/34/35 体 + 0x6f0c1904；
    /// 活档字节模式 0——全为 rel32 编码，故以调用点 VA 集承载）。
    pub const CD50_REF_SITES: [u32; 4] = [0x6F09_B809, 0x6F09_B83B, 0x6F09_B865, 0x6F0C_1904];
    /// `FUN_6f09cd50`（== `hostface::targets::PASS_VALUE_HELPER`）。
    pub const RENDER_INVALIDATE: u32 = 0x6F09_CD50;
}

/// 槽14-24 别名 thunk 字节形态（E-0094 事实①；本窗活档直读定案）。
///
/// 10 个标准形槽体 = 9 字节 `push ebp; mov ebp,esp; mov eax,[ecx]; pop ebp;
/// jmp [eax+0x10]` + int3 对齐填充；槽17 = 重定向变体（`mov eax,
/// [0x6fbb9d84]; test eax,eax; cmovne ecx,eax` 后同尾跳）。槽值 VA 表 =
/// `gluemgr::GLUEMGR_SLOTS[14..=24]`（E-0059）。
pub mod thunk_forms {
    /// 标准形 9 字节（10 槽：14/15/16/18/19/20/21/22/23/24）。
    pub const STANDARD: [u8; 9] = [0x55, 0x8B, 0xEC, 0x8B, 0x01, 0x5D, 0xFF, 0x60, 0x10];
    /// 槽17 重定向变体 19 字节（DAT_6fbb9d84 非零时替换 this）。
    pub const SLOT17_REDIRECT: [u8; 19] = [
        0x55, 0x8B, 0xEC, 0xA1, 0x84, 0x9D, 0xBB, 0x6F, 0x85, 0xC0, 0x0F, 0x45, 0xC8, 0x8B, 0x01,
        0x5D, 0xFF, 0x60, 0x10,
    ];
    /// 重定向槽号。
    pub const REDIRECT_SLOT: usize = 17;
    /// 标准形尾随 int3 填充（活档至少 3 字节）。
    pub const TAIL_PADDING: [u8; 3] = [0xCC, 0xCC, 0xCC];
    /// 槽17 重定向全局（== `gluemgr::SLOT17_REDIRECT_GLOBAL_VA`，E-0059）。
    pub const SLOT17_GLOBAL: usize = 0x6FBB_9D84;
}

/// 层拆解链尾段锚（E-0094 事实⑥尾；本窗 raw e94d 逐行 + 活档字节定案）。
///
/// `FUN_6f098f50` = 层节点拆解序列：LAYERNODE 压栈（hostface
/// `SLOT14_LAYER_NODE_PUSH` 一锚在案）之后为父卸载、全局释放四联、通用
/// 拆解通知与拆解事件派发——此尾段锚为本窗独有登记。
pub mod layer_teardown {
    /// 层节点拆解链体（== `hostface::targets::SLOT14_LAYER_NODE_PUSH`）。
    pub const LAYER_TEARDOWN: u32 = 0x6F09_8F50;
    /// 层节点 AU 标记串（活档 ".?AULAYERNODE@CLayer@@"，22B+NUL+垫；Ghidra
    /// 符号名 `s___AULAYERNODE_CLayer___`）。
    pub const AU_MARKER_LAYER: usize = 0x6FB7_CC00;
    /// 层节点侵入链表头全局 `PTR_LOOP_6fb66300`。
    pub const LAYER_LIST_HEAD: usize = 0x6FB6_6300;
    /// 节点分配 `FUN_6f04d150(1, 标记, 0xfffffffe)`（观察者节点池同族）。
    pub const LAYER_NODE_ALLOC: u32 = 0x6F04_D150;
    /// 拆解事件键 0x40070064（层/拆解域；编形 0x40XX00YY 同 E-0102/E-0108
    /// 类别键族）。
    pub const TEARDOWN_EVENT_KEY: u32 = 0x4007_0064;
    /// 拆解事件静态镜像 `PTR_vftable_6fb66348`（键写镜像 +0x8=
    /// `_DAT_6fb66350`；同槽19/CScreenFrame 槽11 的「静态镜像+槽4 派发」
    /// 族，E-0108）。
    pub const TEARDOWN_EVENT_MIRROR: usize = 0x6FB6_6348;
    /// 全局释放四联（`this == DAT_x` 时 `vt+{0x74,0x8C,0x94,0xA0}` 通知并
    /// 清全局）：DAT_6fbb9d88 / DAT_6fbb9d8c（接管者）/ DAT_6fbb9d90（活动
    /// 控件，E-0101 `targets::ACTIVE_CONTROL_GLOBAL`）/ DAT_6fbb9d94。
    pub const RELEASE_GLOBALS: [(usize, usize); 4] = [
        (0x6FBB_9D88, 0x74),
        (0x6FBB_9D8C, 0x8C),
        (0x6FBB_9D90, 0x94),
        (0x6FBB_9D94, 0xA0),
    ];
    /// 焦点持有者全局（== `targets::FOCUS_HOLDER_GLOBAL`；`==this` 清零）。
    pub const FOCUS_GLOBAL: usize = 0x6FBB_9D98;
    /// 父对象卸载槽（`this[0xe]`=+0x38 父 → `vt+0xD8`(1)；==
    /// `targets::SLOT54_UNLOAD_VT`）。
    pub const PARENT_UNLOAD_VT: usize = 0xD8;
}

/// 槽19 命中测试谓词收口锚（E-0094 未决⑤零桥收口；本窗活档字节定案）。
///
/// hostface 落 walker 面（`FUN_6f149710` 解析器逐子虚调）、J 注记未决⑤
/// 沿留；此处收口 CControl 槽19 **真体**：薄壳 0x6f0beea0（`push [ebp+8];
/// call 真体; mov eax,1`——真体返回值被丢弃）→ 真体 0x6f0be530。
pub mod slot19 {
    /// CControl 槽19 薄壳（== E-0101 `CCONTROL_EXPECTED_SLOTS` 槽19）。
    pub const SLOT19_SHIM: u32 = 0x6F0B_EEA0;
    /// 真体 `FUN_6f0be530`：查询门 → 静态镜像拷贝 → 槽4 派发。
    pub const SLOT19_BODY: u32 = 0x6F0B_E530;
    /// 查询门 `FUN_6f0566d0(0x4009006b)`（观察者哈希查询，E-0102 事实④；
    /// 键 == `super::events::KEY_TEAM_COLOR`，TeamColorList 通道——帧族
    /// 槽19 = TeamColor 键域事件入口）。
    pub const QUERY_KEY: u32 = 0x4009_006B;
    /// 查询门体（== J `window::dispatch` 观察者门同体；此处作槽19 首步锚）。
    pub const OBSERVER_QUERY: u32 = 0x6F05_66D0;
    /// 静态事件镜像基址（.data）。
    pub const MIRROR_BASE: usize = 0x6FB6_6488;
    /// 镜像键槽（镜像 +0x8 写 0x4009006b；== 事件结构键字段
    /// `pump::targets::EVENT_KEY_FIELD` 布位）。
    pub const MIRROR_KEY_FIELD: usize = 0x8;
    /// 入参→镜像拷贝集（偏移直拷）：+0x10/+0x14/+0x18（u32 三连）+
    /// +0x24/+0x28（float 坐标，movss）+ +0x2c（u32）——**实参为事件结构
    /// 非 LPMSG，无坐标换算**（未决⑤定案）。
    pub const MIRROR_COPY_FIELDS: [usize; 6] = [0x10, 0x14, 0x18, 0x24, 0x28, 0x2C];
    /// 镜像各字段绝对 VA（`MIRROR_BASE+偏移`）。
    pub const MIRROR_FIELD_VAS: [usize; 6] = [
        0x6FB6_6498,
        0x6FB6_649C,
        0x6FB6_64A0,
        0x6FB6_64AC,
        0x6FB6_64B0,
        0x6FB6_64B4,
    ];
    /// 派发虚表偏移（`call [eax+0x10]` = 槽4）。
    pub const DISPATCH_VT_OFFSET: usize = 0x10;
}

/// 槽19 模型（未决⑤收口）：查询门关=零效果；开=镜像六字段+键覆写→槽4
/// 派发（薄壳无条件返 1——「命中」恒真，命中判定被委托给观察者链）。
#[derive(Debug, Clone, PartialEq)]
pub enum Slot19Outcome {
    /// 查询门关：无构造无派发（薄壳仍返 1）。
    QueryClosed,
    /// 门开：镜像拷贝六字段 + 键覆写 + 槽4 派发。
    MirrorAndDispatch { copied_fields: [usize; 6], key: u32 },
}

/// 槽19 命中测试模型。
pub fn slot19_hit_test(query_hit: bool) -> Slot19Outcome {
    if !query_hit {
        return Slot19Outcome::QueryClosed;
    }
    Slot19Outcome::MirrorAndDispatch {
        copied_fields: slot19::MIRROR_COPY_FIELDS,
        key: slot19::QUERY_KEY,
    }
}

/// 泵外框与退出对写侧收口锚（E-0094 未决④零桥收口；E-0087 遗留。
/// hostface/window::dispatch 均注记此未决沿留；泵环体/尾序/环形队列机械层
/// 已归 `window::pump`〔E-0104/E-0117〕，此处只落外框边界与写点）。
pub mod pump_frame {
    /// 第二泵外框头 `FUN_6f1532b0`（thiscall：ecx=this 态槽宿主、edx→
    /// [ebp-4]、三栈参 [ebp+8/0xc/0x10] 透传弹出体；`ret 0xc`）。
    pub const OUTER_FRAME_HEAD: u32 = 0x6F15_32B0;
    /// 外框头部态槽初始化值（`mov [edi],-1`，edi=this）。
    pub const STATE_INIT: i32 = -1;
    /// 外框首次门全局 `[0x6fbdaa1c]`（==0 → 直跳尾段查退出对，不进泵环）。
    pub const FRAME_GATE_GLOBAL: usize = 0x6FBD_AA1C;
    /// 外框尾段起点 `0x6f153346`（`mov eax,[0x6fbdab7c]; cmp eax,
    /// [0x6fbdab78]; je 泵环头`——失配→弹记录〔FUN_6f1535a0 三帧参〕→
    /// 返 1；相等→回泵环继续帧循环）。
    pub const OUTER_FRAME_TAIL: usize = 0x6F15_3346;
    /// 泵环头（== `window::pump::targets::PUMP_LOOP`；je 目标）。
    pub const PUMP_LOOP: usize = 0x6F15_336E;
    /// **填充界 `[0x6fbdab78]` 唯一写点** = 环形记录压入体 `FUN_6f153651`
    /// （thiscall+edx+三栈参=五入参 → 写槽五字段 → `mov [0x6fbdab78],edi`
    /// 〔0x6f1536a1，edi=wrap_or_inc 后新界〕；满环时先推进读游标〔覆盖
    /// 丢弃〕）。**全文件无静态引用**（E8/E9/VA 模式皆 0）——调用机制
    /// 未证（动态指针候选），不猜。
    pub const RING_FILL_WRITER: u32 = 0x6F15_3651;
    /// 压入体槽基（== `pump::targets::RING_LOG_BASE`；五字段写：+0/4/8/
    /// 0xC/0x10 = {this(ecx), edx, [ebp+8], [ebp+0xc], [ebp+0x10]}）。
    pub const RING_SLOT_BASE: usize = 0x6FBD_AA38;
    /// 回绕或递增 helper `0x6f153640`（`ecx==0xf→0` 否则 `ecx+1`；独立
    /// 12 字节体，同样无静态引用——压入体内联同形展开）。
    pub const WRAP_OR_INC: usize = 0x6F15_3640;
    /// 退出对立即数全档计数（E-0117 全扫 + 本窗字节复验一致）：
    /// 读游标 13 / 填充界 10。
    pub const READ_CURSOR_IMM_COUNT: usize = 13;
    pub const FILL_BOUND_IMM_COUNT: usize = 10;
    /// 外框调用点恰 2（E8：0x6f059b48/0x6f059b77，同属宿主 0x6f059b05）。
    pub const OUTER_FRAME_CALL_SITES: [u32; 2] = [0x6F05_9B48, 0x6F05_9B77];
    /// 槽基立即数引用恰 2（读=弹出体 0x6f1535c3 / 写=压入体 0x6f153693）。
    pub const RING_BASE_IMM_SITES: [usize; 2] = [0x6F15_35C3, 0x6F15_3693];
}
