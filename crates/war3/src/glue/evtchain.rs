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
    pub const SLOT52_SHOW_VT: usize = 0xD0;
    pub const SLOT53_HIDE_VT: usize = 0xD4;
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
