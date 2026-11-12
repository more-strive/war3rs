//! 投递链残面产品化（`window::dispatch`，E-0094；零桥写码刀，纯消费在库证据）。
//!
//! 证据链：E-0094（`evidence/summaries/e0094-event-dispatch.txt` 104 断言 +
//! 五 raw `out-…-e94a…e94e` 伪码逐行）+ E-0059（57 槽语义表 +
//! `e0059-gluemgr-vtable.txt` 槽 27/28/29 体）+ E-0090（GLUEMGR_SLOTS/
//! 全局锚）+ `docs/matrix.md` 行 48 契约闭合段。六面：
//! - ① 广播族 31-33 逐槽体（事实②：守卫 +0x30/+0x34 float/+0x2c，
//!   槽33 消费接管者 `DAT_6fbb9d8c`）；
//! - ② 上冒对 34/35 → 父对象槽 52/53 可见位对（事实②；目标对即
//!   [`crate::glue::evtchain::PARENT_VISIBILITY_PAIR`]，不重复定义语义）；
//! - ③ 当前屏对 28/29 全局 `DAT_6fbba11c` 写读链（E-0059 槽 28/29/27 体）；
//! - ④ TAB 双链体 + 焦点门**体级模型**（事实④：`FUN_6f14b050` 焦点门、
//!   `FUN_6f14bca0` 列表内焦点步、`FUN_6f14d190` 兄弟序遍历、
//!   `FUN_6f14f1d0` 通知转发——pump.rs 已载锚级常量与分发器路由
//!   （`ui_dispatch`），本模块补体级分支；±1 环绕算法复用
//!   [`crate::window::input::tab_next_index`]，门判定复用
//!   [`crate::window::input::focus_gate_matches`]，不重复实现）；
//! - ⑤ 帧族槽 7/19/22/23 语义锚（激活/命中测试/焦点索引设/取；激活体级
//!   模型 = [`crate::glue::evtchain::activate`]，此处只对合不重写）；
//! - ⑥ 槽14 覆写三例「派生屏逐槽覆写+基体回退」机制（事实⑥；CLoading
//!   `+0x168` 装载态门 = E-0064 互证）。
//!
//! **未证不实现**（e0094.md 残留未决，取证面不属本刀）：① 槽14-24 逐槽号
//! 语义名（派生覆写普查沿 E-0064 raw，他刀）；④ `[0x6fbdab7c/78]` 退出对
//! 写侧（E-0087 遗留）；⑤ 槽19 命中测试实参（LPMSG）到点坐标换算逐参。
//! `FUN_6f367c70` 门后尾段（相机状态查 `FUN_6f34f3a0` 族）未在摘要登记，
//! 仅模型「基体先行 + this[200] 门短路」，尾段不猜。
//!
//! 勘精注记（活档字节钉死，非新取证）：E-0146 事实③把 TAB 方向探针写作
//! 「Ctrl」——分发器**路径**选择确为 Ctrl（`FUN_6f14e350` 路 `33 c9`=
//! 探针 sel 0），但**方向**选择探针实参为 sel 1（Shift：bca0 续体
//! `0x6f14bce4` 处 `b9 01 00 00 00`；d190 实参源 `0x6f14e477` 处
//! `8d 48 01`）。两探针并存，E-0146 标签混称路径选择器；±1 环绕算法
//! 两源一致，[`crate::window::input::tab_next_index`] 不受影响。

/// 残面 VA/字段/常量锚（raw 伪码 + 活档字节；已入库锚只交叉引用不重复声明）。
///
/// 复用锚：`pump::targets::{TAB_FOCUS_GATE, SIBLING_TAB_WALK, LIST_FOCUS_STEP,
/// MODIFIER_PROBE, PREFILTER_FOCUS_QUERY}`（E-0104）、
/// `input::anchor::{FOCUS_RESOLVER, INDEX_COUNT, TYPEA_ENABLE_PROBE,
/// ENABLE_MSG, HWND_SOURCE}`（E-0146）、
/// `gluemgr::{GLUEMGR_SLOTS, CURRENT_SCREEN_GLOBAL_VA,
/// BROADCAST_TAKEOVER_GLOBAL_VA}`（E-0090）、
/// `evtchain::PARENT_VISIBILITY_PAIR`（E-0101）。
pub mod targets {
    // ---- ① 广播族 31-33（E-0094 事实②；e94a raw 三体） ----
    /// 槽31 体（广播①：守卫 `*(int*)(this+0x30)==0` → 子链逐子调其槽31）。
    pub const SLOT31_BROADCAST_A: usize = 0x6F09_B8B0;
    /// 槽32 体（广播②：守卫 `*(float*)(this+0x34)<=0.0` → 子链逐子调其槽32）。
    pub const SLOT32_BROADCAST_B: usize = 0x6F09_B8E0;
    /// 槽33 体（广播③：守卫 `*(int*)(this+0x2c)==0` + 接管者消费）。
    pub const SLOT33_BROADCAST_C: usize = 0x6F09_B7F0;
    /// 槽31 虚表偏移（`child->vt+0x7C`）。
    pub const SLOT31_VT_OFFSET: usize = 0x7C;
    /// 槽32 虚表偏移（`child->vt+0x80`）。
    pub const SLOT32_VT_OFFSET: usize = 0x80;
    /// 槽33 虚表偏移（`child->vt+0x84`）。
    pub const SLOT33_VT_OFFSET: usize = 0x84;
    /// 槽31 守卫字段（int，==0 过）。
    pub const GUARD_FIELD_30: usize = 0x30;
    /// 槽32 守卫字段（float，<=0.0 过；活档 `f3 0f 10 41 34` movss）。
    pub const GUARD_FIELD_34F: usize = 0x34;
    /// 槽33 守卫字段（int，==0 过；同槽34 沿 +0x20 链查找的非零值字段）。
    pub const GUARD_FIELD_2C: usize = 0x2C;
    /// 子链头字段（`this+0x1c`；节点 next@+8 / 子对象@+0xc——E-0059 帧字段图）。
    pub const CHILD_CHAIN_FIELD: usize = 0x1C;
    /// 子链节点 next 字段。
    pub const CHILD_NODE_NEXT: usize = 0x8;
    /// 子链节点子对象字段。
    pub const CHILD_NODE_OBJ: usize = 0xC;

    // ---- ② 上冒对 34/35 + 渲染状态机 helper（E-0094 事实②；e94a/b raw） ----
    /// 槽34 体（上冒①：查值 → 渲染压栈 → 父对象槽53〔vt+0xD4〕）。
    pub const SLOT34_BUBBLE_UP: usize = 0x6F09_B830;
    /// 槽35 体（上冒②：零值 → 渲染压栈 → 父对象槽52〔vt+0xD0〕）。
    pub const SLOT35_BUBBLE_DOWN: usize = 0x6F09_B860;
    /// 父对象字段（`this+0x38`；空=无上冒）。
    pub const PARENT_FIELD: usize = 0x38;
    /// 委托链字段（`this+0x20`；`FUN_6f099990` 沿此上溯）。
    pub const DELEGATE_FIELD: usize = 0x20;
    /// 槽34 查值体 `FUN_6f099990`：沿 +0x20 链找最近 `+0x2c` 非零者。
    pub const WALK_2C_CHAIN: usize = 0x6F09_9990;
    /// 渲染压栈原语 `FUN_6f09cd50`（槽33/34/35 共用；e94b 体）。
    pub const RENDER_PUSH: usize = 0x6F09_CD50;
    /// 槽34 父态 helper `FUN_6f0985b0`（渲染状态机，无参）。
    pub const PARENT_STATE_A: usize = 0x6F09_85B0;
    /// 槽35 父态 helper `FUN_6f09c880`（渲染状态机，携带 param）。
    pub const PARENT_STATE_B: usize = 0x6F09_C880;
    /// 渲染状态机查询体（三 helper 共用首调）。
    pub const RENDER_STATE_QUERY: usize = 0x6F0C_A010;
    /// 渲染状态机推入体（三 helper 第二调，实参 (0,1)）。
    pub const RENDER_STATE_PUSH: usize = 0x6F0C_A0F0;
    /// 渲染状态机单例消费体（cd50 内 `FUN_6f0ca020(1)`）。
    pub const RENDER_SINGLETON: usize = 0x6F0C_A020;
    /// cd50 第三调 `FUN_6f0c9830`。
    pub const RENDER_TAIL_A: usize = 0x6F0C_9830;
    /// 85b0 第三调 `FUN_6f0c9a30`。
    pub const RENDER_TAIL_B: usize = 0x6F0C_9A30;
    /// c880 第三/四调 `FUN_6f0c9b40` + `FUN_6f09d2b0(this,0,1)`。
    pub const RENDER_TAIL_C: usize = 0x6F0C_9B40;
    pub const RENDER_TAIL_D: usize = 0x6F09_D2B0;

    // ---- ③ 当前屏对 28/29（E-0059 槽 28/29/27 体；e59a raw） ----
    /// 槽28 体（屏幕激活：`DAT_6fbba11c = this` → thiscall `this+0xb4` 上
    /// `FUN_6f0bd630(0)`——活档 `89 0d …` 直写 + `81 c1 b4 00 00 00`）。
    pub const SLOT28_SCREEN_ACTIVATE: usize = 0x6F0C_A310;
    /// 槽29 体（屏幕去激活：`DAT_6fbba11c = 0`——活档 `c7 05 … 00 00 00 00`）。
    pub const SLOT29_SCREEN_DEACTIVATE: usize = 0x6F0C_A330;
    /// 槽27 拆除体（基析后 `DAT_6fbba11c==this` 则清 0；声音句柄组释放归
    /// E-0059 槽27 面，本刀只取当前屏条件清）。
    pub const SLOT27_TEARDOWN: usize = 0x6F0C_A340;
    /// 槽28 激活侧效体（thiscall 宿主 = `this+0xb4` 子对象，实参 0）。
    pub const ACTIVATE_SIDE_EFFECT: usize = 0x6F0B_D630;
    /// 侧效体宿主子对象偏移。
    pub const ACTIVATE_SUBOBJECT: usize = 0xB4;

    // ---- ④ TAB 双链体（E-0094 事实④；e94a/c raw + 活档勘精） ----
    /// 方向探针实参 sel=1（Shift；活档 `0x6f14bce4` 处 `b9 01 00 00 00`；
    /// 见模块文档勘精注记——E-0146「Ctrl」为分发器路径选择器 sel 0）。
    pub const DIRECTION_PROBE_SELECTOR: u32 = 1;
    /// 列表步计数查询消息（`FUN_6f149fe0`：`SendMessageA(this+0x14, 0x1304,
    /// 0, 0)`；活档 `68 04 13 00 00` push 0x1304）。
    pub const COUNT_QUERY_MSG: u32 = 0x1304;
    /// 兄弟门（使能）`FUN_6f14afe0` = `IsWindowEnabled(*(this+0x14))`。
    pub const GATE_ENABLED: usize = 0x6F14_AFE0;
    /// 兄弟门（可见）`FUN_6f14b1a0` = `IsWindowVisible(*(this+0x14))`。
    pub const GATE_VISIBLE: usize = 0x6F14_B1A0;
    /// 通知转发体 `FUN_6f14f1d0(p1,p2)`（e94c 体：门 `this+0x2c`〔int 视图
    /// `this[0xb]`〕==0 → vt+8 槽2 `(this[3],p1,p2)`；非 0 返 1；否则
    /// `this[2]!=0` → `FUN_6f14c5f0(this[3],p1,p2)` 返其值）。
    pub const NOTIFY_FORWARD: usize = 0x6F14_F1D0;
    /// 通知门字段（int 视图 `this[0xb]` = 字节 +0x2c；活档 `83 7e 2c 00`）。
    pub const NOTIFY_GATE_FIELD: usize = 0x2C;
    /// 通知槽2 虚表偏移（vt+8）。
    pub const NOTIFY_VT_OFFSET: usize = 0x8;
    /// 通知 ESC 回调转发体（`FUN_6f14c5f0`；E-0094 事实④）。
    pub const NOTIFY_ESC_RELAY: usize = 0x6F14_C5F0;
    /// 列表步通知实参对（`FUN_6f14f1d0(2,0)`；活档 `6a 00 6a 02` 逆序压栈）。
    pub const NOTIFY_ARGS: (u32, u32) = (2, 0);
    /// 兄弟遍历投递消息号（`PostMessageA(this+4, 0x28, 项+0x14, 1)`；
    /// 0x28 为引擎自定义消息，语义未证不命名）。
    pub const SIBLING_POST_MSG: u32 = 0x28;
    /// 兄弟遍历表门字段（`this+0x60`；活档 `83 7f 60 00`，==0 返 0）。
    pub const SIBLING_TABLE_GATE: usize = 0x60;
    /// 兄弟序字段（项 `+0x30`；`-1`=不参与）。
    pub const SIBLING_ORDER_FIELD: usize = 0x30;
    /// 兄弟项子窗字段（项 `+0x14`；投递 wparam）。
    pub const SIBLING_CHILD_HWND: usize = 0x14;
    /// 兄弟遍历投递 lparam 固定值 1。
    pub const SIBLING_POST_LPARAM: usize = 1;

    // ---- ⑤ 帧族槽语义锚（E-0094 事实④⑤；体级交叉不重写） ----
    /// 槽7（激活/默认动作）虚表偏移（跳表激活路 `child->vt+0x1C`；
    /// 体级模型 = `evtchain::activate`）。
    pub const SLOT7_ACTIVATE_VT: usize = 0x1C;
    /// 槽19（命中测试谓词）虚表偏移（`FUN_6f149710` walker `vt+0x4C`）。
    pub const SLOT19_HITTEST_VT: usize = 0x4C;
    /// 槽22（焦点索引设）虚表偏移（`vt+0x58`）。
    pub const SLOT22_SET_INDEX_VT: usize = 0x58;
    /// 槽23（焦点索引取）虚表偏移（`vt+0x5C`）。
    pub const SLOT23_GET_INDEX_VT: usize = 0x5C;
    /// 列表步 type-0xF 项字段（项 `+0x10`==0xF；E-0146 事实③）。
    pub const TAB_ITEM_TYPE_FIELD: usize = 0x10;
    /// 列表步 type-0xF 类型值。
    pub const TAB_ITEM_TYPE: u32 = 0xF;

    // ---- ⑥ 槽14 覆写三例（E-0094 事实⑥；e94d raw） ----
    /// 覆写例一 `FUN_6f2d7b40`（装载态门）。
    pub const OVR_LOADING: usize = 0x6F2D_7B40;
    /// 装载态门字段（`*(int*)(this+0x168)==1`；活档 `83 b9 68 01 00 00 01`；
    /// E-0064 CLoading 互证）。
    pub const OVR_LOADING_FIELD: usize = 0x168;
    /// 装载态门通过路 `FUN_6f2cdba0`（活档 rel32 `e8 4f 60 ff ff`）。
    pub const OVR_LOADING_SPECIALIZED: usize = 0x6F2C_DBA0;
    /// 覆写例二 `FUN_6f367c70`（基体先行 + this[200] 门短路；尾段未登记
    /// 不实现）。
    pub const OVR_RETARGET: usize = 0x6F36_7C70;
    /// 例二门字段（int 视图 `this[200]` = 字节 +0x320；非 0 → 返 1）。
    pub const OVR_RETARGET_FIELD: usize = 0x320;
    /// 覆写例三 `FUN_6f3a2e10`（基体先行 + 掩码闩 + 观察者门 + 槽4 派发）。
    pub const OVR_MASK: usize = 0x6F3A_2E10;
    /// 例三掩码允许数组（int 视图 `this[0x182]`）。
    pub const OVR_MASK_ENABLE_INDEX: usize = 0x182;
    /// 例三掩码闩（int 视图 `this[0x183]`；写=param+0x14，派发返 1 清 0）。
    pub const OVR_MASK_LATCH_INDEX: usize = 0x183;
    /// 例三第二门数组（int 视图 `this[0x181]`）。
    pub const OVR_MASK_SECOND_INDEX: usize = 0x181;
    /// 例三闩通知体（`FUN_6f0bc8d0(1)` 置 / `(0)` 清）。
    pub const OVR_MASK_NOTIFY: usize = 0x6F0B_C8D0;
    /// 例三观察者存在查询（`FUN_6f0566d0(0x10064)`）。
    pub const OVR_MASK_OBSERVER_PROBE: usize = 0x6F05_66D0;
    /// 例三观察者查询键。
    pub const OVR_MASK_OBSERVER_KEY: u32 = 0x1_0064;
    /// 例三变换矩阵（int/float 视图 `this[0x1cb..=0x1d2]` 六分量）。
    pub const OVR_MASK_MATRIX: [usize; 6] = [0x1CB, 0x1CC, 0x1CE, 0x1CF, 0x1D1, 0x1D2];
}

// ---------------------------------------------------------------------------
// ① 广播族 31-33 逐槽体（E-0094 事实②：FUN_6f09b8b0/6f09b8e0/6f09b7f0）
// ---------------------------------------------------------------------------

/// 广播族成员（槽31/32/33）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BroadcastFamily {
    /// 槽31（守卫 `+0x30==0`；子调 `vt+0x7C`）。
    A,
    /// 槽32（守卫 `*(float*)(+0x34)<=0.0`；子调 `vt+0x80`）。
    B,
    /// 槽33（守卫 `+0x2c==0` + 接管者消费；子调 `vt+0x84`）。
    C,
}

impl BroadcastFamily {
    /// 主 vtable 槽号。
    pub fn slot(self) -> u16 {
        match self {
            BroadcastFamily::A => 31,
            BroadcastFamily::B => 32,
            BroadcastFamily::C => 33,
        }
    }

    /// 子链递归调用目标虚表偏移。
    pub fn child_vt_offset(self) -> usize {
        match self {
            BroadcastFamily::A => targets::SLOT31_VT_OFFSET,
            BroadcastFamily::B => targets::SLOT32_VT_OFFSET,
            BroadcastFamily::C => targets::SLOT33_VT_OFFSET,
        }
    }
}

/// 广播守卫读数（三守卫字段 + 接管者全局比对结果）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BroadcastGuards {
    /// `*(int*)(this+0x30)`（槽31 守卫，==0 过）。
    pub field_30: i32,
    /// `*(float*)(this+0x34)`（槽32 守卫，<=0.0 过）。
    pub field_34: f32,
    /// `*(int*)(this+0x2c)`（槽33 守卫，==0 过）。
    pub field_2c: i32,
    /// `DAT_6fbb9d8c == this`（槽33 接管者消费门）。
    pub takeover_is_self: bool,
}

/// 广播效果序（断言面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BroadcastCall {
    /// 守卫结果（false=整槽空转，无任何子调用）。
    Guard(bool),
    /// 槽33 专属：接管者命中时渲染压栈 `FUN_6f09cd50(param)`（值=实参）。
    TakeoverPush(u32),
    /// 子链逐子同槽递归（子对象 id）。
    Child(usize),
}

/// 广播族基体（e94a raw 三体逐行）：守卫 →〔槽33：接管者消费〕→
/// 子链（`this+0x1c` 首、节点 next@+8）逐子调**其同槽**。
///
/// 槽33 门序：守卫 `+0x2c==0` → 接管者 `DAT_6fbb9d8c==this` 时
/// `FUN_6f09cd50(param_1)` **先于**子链（raw 次序）。
pub fn broadcast_base(
    family: BroadcastFamily,
    guards: &BroadcastGuards,
    children: &[usize],
    param: u32,
) -> Vec<BroadcastCall> {
    let ok = match family {
        BroadcastFamily::A => guards.field_30 == 0,
        BroadcastFamily::B => guards.field_34 <= 0.0,
        BroadcastFamily::C => guards.field_2c == 0,
    };
    let mut calls = vec![BroadcastCall::Guard(ok)];
    if !ok {
        return calls;
    }
    if family == BroadcastFamily::C && guards.takeover_is_self {
        calls.push(BroadcastCall::TakeoverPush(param));
    }
    calls.extend(children.iter().map(|c| BroadcastCall::Child(*c)));
    calls
}

// ---------------------------------------------------------------------------
// ② 上冒对 34/35（E-0094 事实②：FUN_6f09b830/6f09b860 → 父槽 52/53）
// ---------------------------------------------------------------------------

/// 上冒方向（槽34=带值上冒 / 槽35=零值上冒）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BubbleKind {
    /// 槽34：`FUN_6f099990()` 查值 → `FUN_6f09cd50(值)` → 父
    /// `FUN_6f0985b0` → 尾跳父 `vt+0xD4`（槽53）。
    Up,
    /// 槽35：`FUN_6f09cd50(0)` → 父 `FUN_6f09c880` → 尾跳父 `vt+0xD0`
    /// （槽52）。
    Down,
}

/// 上冒效果序。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BubbleCall {
    /// 槽34 查值 `FUN_6f099990`（结果值；0=链上无 `+0x2c` 非零者）。
    WalkValue(u32),
    /// 渲染压栈 `FUN_6f09cd50`（实参值）。
    RenderPush(u32),
    /// 父对象渲染状态机 helper（A=`FUN_6f0985b0`〔槽34〕/
    /// B=`FUN_6f09c880`〔槽35〕）。
    ParentState(BubbleKind),
    /// 尾跳父对象可见位对槽（52/53——见
    /// [`crate::glue::evtchain::PARENT_VISIBILITY_PAIR`]）。
    ParentSlot(u16),
}

/// 上冒对基体（e94a raw 两体逐行）。`walk_value` 仅槽34 消费
/// （槽35 固定压 0）；`parent=None` 时无父调用（raw 早退，压栈照发）。
pub fn bubble_base(kind: BubbleKind, walk_value: u32, parent: Option<usize>) -> Vec<BubbleCall> {
    let mut calls = Vec::new();
    match kind {
        BubbleKind::Up => {
            calls.push(BubbleCall::WalkValue(walk_value));
            calls.push(BubbleCall::RenderPush(walk_value));
        }
        BubbleKind::Down => {
            calls.push(BubbleCall::RenderPush(0));
        }
    }
    if let Some(_p) = parent {
        calls.push(BubbleCall::ParentState(kind));
        calls.push(BubbleCall::ParentSlot(match kind {
            BubbleKind::Up => 53,
            BubbleKind::Down => 52,
        }));
    }
    calls
}

// ---------------------------------------------------------------------------
// ③ 当前屏对 28/29（E-0059：FUN_6f0ca310/6f0ca330/6f0ca340 条件清）
// ---------------------------------------------------------------------------

/// 当前屏全局 `DAT_6fbba11c` 模型（槽28/29 写清、槽27 条件清读）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CurrentScreenGlobal {
    /// 当前屏对象（None=0）。
    pub current: Option<usize>,
}

/// 当前屏对效果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenPairCall {
    /// 槽28：全局写 this。
    WriteThis,
    /// 槽28 侧效：thiscall `this+0xb4` 上 `FUN_6f0bd630(0)`。
    ActivateSideEffect,
    /// 槽29：全局写 0。
    WriteZero,
}

/// 槽28 屏幕激活（E-0059 槽28 体：`DAT_6fbba11c = this` →
/// thiscall `this+0xb4` 上 `FUN_6f0bd630(0)`）。
pub fn screen_activate(global: &mut CurrentScreenGlobal, this: usize) -> Vec<ScreenPairCall> {
    global.current = Some(this);
    vec![
        ScreenPairCall::WriteThis,
        ScreenPairCall::ActivateSideEffect,
    ]
}

/// 槽29 屏幕去激活（`DAT_6fbba11c = 0`）。
pub fn screen_deactivate(global: &mut CurrentScreenGlobal) -> Vec<ScreenPairCall> {
    global.current = None;
    vec![ScreenPairCall::WriteZero]
}

/// 槽27 拆除条件清（`DAT_6fbba11c == this` 则清 0；返回是否清除）。
pub fn teardown_conditional_clear(global: &mut CurrentScreenGlobal, this: usize) -> bool {
    if global.current == Some(this) {
        global.current = None;
        return true;
    }
    false
}

// ---------------------------------------------------------------------------
// ④ TAB 双链体 + 焦点门体级模型（E-0094 事实④）
// ---------------------------------------------------------------------------

/// 焦点门体级形状（`FUN_6f14b050`：`mov esi,[ecx+4]; mov ecx,2; call
/// FUN_6f14d670; cmp; sete`）——判定复用
/// [`crate::window::input::focus_gate_matches`]（this+4 vs 取值器 sel2
/// 前台窗），此处仅文档化体形不重写。
///
/// 列表项表项投影（`this+0x18` 计数 / `this+0x1c` 数组；项判
/// `+0x10 == 0xF`）。`Some(child)`=命中项（type 0xF），`None`=空槽或
/// 非 0xF（扫描跳过）。
pub type TabItemRow = Option<usize>;

/// 列表内焦点步效果序（`FUN_6f14bca0` 体级）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListStepCall {
    /// 扫描命中（首个 type-0xF 项索引+对象）；无命中=空表（raw 返 0）。
    ScanFound(usize),
    /// 方向探针（sel=1 Shift；true=倒退）。
    DirectionProbe(bool),
    /// 槽23（vt+0x5C）取当前索引。
    GetIndex(i32),
    /// 计数查询 `FUN_6f149fe0`（`SendMessageA(项+0x14, 0x1304, 0, 0)`）。
    CountQuery(i32),
    /// 环绕后目标索引。
    WrappedIndex(i32),
    /// 槽22（vt+0x58）设索引。
    SetIndex(i32),
    /// 通知转发 `FUN_6f14f1d0(2, 0)`。
    Notify,
}

/// 列表内焦点步（`FUN_6f14bca0` 全体转录）：
///
/// 1. 扫描项表首个非空 type-0xF 项（重读槽位判空——raw 二次读）；
/// 2. 方向探针 sel=1（Shift；true → `-1`，false → `+1`）；
/// 3. 槽23 取当前索引 → 计数查询 → ±1 → 负回绕 `count-1`、越界回 0
///    （环绕算法复用 [`crate::window::input::tab_next_index`]）；
/// 4. 槽22 设新索引 → `FUN_6f14f1d0(2, 0)` → 返 1。
///
/// 无命中项 → `None`（raw 返 0，零副作用）。`current_index`/`count` 为
/// 槽23/计数查询读数（由调用方供给；越界输入行为原版未定义，本模型沿
/// `tab_next_index` 约定 `0 <= current < count`）。
pub fn list_focus_step(
    items: &[TabItemRow],
    current_index: i32,
    count: i32,
    shift_down: bool,
) -> Option<Vec<ListStepCall>> {
    let hit = items.iter().position(|r| r.is_some())?;
    let child = items[hit];
    let mut calls = vec![ListStepCall::ScanFound(child.expect("position 保证 Some"))];
    calls.push(ListStepCall::DirectionProbe(shift_down));
    calls.push(ListStepCall::GetIndex(current_index));
    calls.push(ListStepCall::CountQuery(count));
    let next = crate::window::input::tab_next_index(current_index, count, shift_down);
    calls.push(ListStepCall::WrappedIndex(next));
    calls.push(ListStepCall::SetIndex(next));
    calls.push(ListStepCall::Notify);
    Some(calls)
}

/// 兄弟遍历项投影（`FUN_6f14d190` 表项消费字段）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SiblingEntry {
    /// 项 id。
    pub id: usize,
    /// `+0x30` 序（`-1`=不参与）。
    pub order: i32,
    /// 门一 `FUN_6f14afe0`（IsWindowEnabled，项 +0x14）。
    pub enabled: bool,
    /// 门二 `FUN_6f14b1a0`（IsWindowVisible，项 +0x14）。
    pub visible: bool,
    /// 投递目标字段（项 `+0x14` 子窗句柄读数）。
    pub child_hwnd: u32,
}

/// 兄弟遍历效果序（`FUN_6f14d190` 体级）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SiblingWalkCall {
    /// 表门 `this+0x60`（false=直接返 0）。
    TableGate(bool),
    /// 解析当前焦点项序（`FUN_6f149750` = GetFocus → `FUN_6f149710`；
    /// None=焦点不在表内 → 当前序 -1）。
    FocusedOrder(Option<i32>),
    /// 单项双门结果（参与=enabled∧visible∧order!=-1）。
    EntryGate(usize, bool),
    /// 全表参与项的最小/最大序对（回绕目标候选）。
    Extremes(i32, i32),
    /// 方向选中的目标项（id, 序）。
    Target(usize, i32),
    /// 无更优项时的回绕选择（id, 序）。
    WrapTarget(usize, i32),
    /// `PostMessageA(this+4, 0x28, 项+0x14, 1)`。
    PostMessage(u32),
}

/// 兄弟序遍历（`FUN_6f14d190` 全体转录）：
///
/// 1. 表门 `this+0x60 == 0` → 返 0；
/// 2. 焦点解析（GetFocus → 解析器）→ 当前序（无焦点/不在表内 = -1）；
/// 3. 全表扫描：跳过空/序 -1/禁用/不可见项；维护参与项的最小/最大序；
///    前向（`shift=false`，实参 0）选**大于当前序的最小序**项，
///    倒退（`shift=true`）选**小于当前序的最大序**项；
/// 4. 无更优项 → 回绕（前向→最小序项，倒退→最大序项）；
/// 5. `PostMessageA(this+4, 0x28, 目标项+0x14, 1)` → 返 1；
///    表全空（回绕目标也无）→ 返 0。
///
/// `backward` = 方向探针 sel=1（Shift）结果（分发器 `0x6f14e477`
/// `8d 48 01` 供给 d190 实参）。
pub fn sibling_walk(
    table_gate_open: bool,
    focused_order: Option<i32>,
    entries: &[SiblingEntry],
    backward: bool,
) -> Option<Vec<SiblingWalkCall>> {
    let mut calls = vec![SiblingWalkCall::TableGate(table_gate_open)];
    if !table_gate_open {
        return None;
    }
    let current = focused_order.unwrap_or(-1);
    calls.push(SiblingWalkCall::FocusedOrder(focused_order));
    let mut min_order = i32::MAX;
    let mut max_order = i32::MIN;
    let mut min_entry: Option<usize> = None;
    let mut max_entry: Option<usize> = None;
    let mut target: Option<(usize, i32)> = None;
    for e in entries {
        let participate = e.order != -1 && e.enabled && e.visible;
        calls.push(SiblingWalkCall::EntryGate(e.id, participate));
        if !participate {
            continue;
        }
        if e.order < min_order {
            min_order = e.order;
            min_entry = Some(e.id);
        }
        if e.order > max_order {
            max_order = e.order;
            max_entry = Some(e.id);
        }
        let better = if backward {
            // 倒退：小于当前序，且序大于已选候选（取最大者）
            e.order < current && target.is_none_or(|(_, o)| e.order > o)
        } else {
            // 前向：大于当前序，且序小于已选候选（取最小者）
            e.order > current && target.is_none_or(|(_, o)| e.order < o)
        };
        if better {
            target = Some((e.id, e.order));
        }
    }
    if min_entry.is_some() {
        calls.push(SiblingWalkCall::Extremes(min_order, max_order));
    }
    let (chosen, wrapped) = match target {
        Some(t) => (t, false),
        None => {
            // 回绕：前向→最小序项；倒退→最大序项；两态皆无参与项 → 返 0
            let w = if backward { max_entry } else { min_entry };
            let w = w?;
            let o = if backward { max_order } else { min_order };
            ((w, o), true)
        }
    };
    if wrapped {
        calls.push(SiblingWalkCall::WrapTarget(chosen.0, chosen.1));
    } else {
        calls.push(SiblingWalkCall::Target(chosen.0, chosen.1));
    }
    let hwnd = entries
        .iter()
        .find(|e| e.id == chosen.0)
        .map(|e| e.child_hwnd)
        .expect("目标项必在表内");
    calls.push(SiblingWalkCall::PostMessage(hwnd));
    Some(calls)
}

/// 通知转发门读数（`FUN_6f14f1d0` 消费字段，int 视图）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotifyGateState {
    /// `this[0xb]`（字节 +0x2c）主门：非 0 → 整体返 0。
    pub gate_2c: u32,
    /// `this[2]`（字节 +8）次门：主门内槽2 未命中时非 0 才走 ESC 转发。
    pub gate_8: u32,
    /// `this[3]`（字节 +0xC）转发实参对象。
    pub forward_arg: usize,
}

/// 通知转发效果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotifyForwardCall {
    /// 主门通过 → 槽2（vt+8）`(this[3], p1, p2)`（返回值）。
    Slot2(bool),
    /// 次门通过 → `FUN_6f14c5f0(this[3], p1, p2)`（返回值）。
    EscRelay(bool),
}

/// 通知转发体（`FUN_6f14f1d0` 全体转录）：
///
/// `this[0xb]==0` → 槽2 `(this[3],p1,p2)`；非 0 返 1；为 0 且
/// `this[2]!=0` → ESC 转发返其值；否则 0。`slot2_result`/`esc_result`
/// 为两次调用的返回值读数。
pub fn notify_forward(
    state: &NotifyGateState,
    p1: u32,
    p2: u32,
    slot2_result: bool,
    esc_result: bool,
) -> (Vec<NotifyForwardCall>, bool) {
    let _ = (p1, p2);
    let mut calls = Vec::new();
    if state.gate_2c != 0 {
        return (calls, false);
    }
    calls.push(NotifyForwardCall::Slot2(slot2_result));
    if slot2_result {
        return (calls, true);
    }
    if state.gate_8 != 0 {
        calls.push(NotifyForwardCall::EscRelay(esc_result));
        return (calls, esc_result);
    }
    (calls, false)
}

// ---------------------------------------------------------------------------
// ⑤ 帧族槽语义锚 + 命中测试 walker（E-0094 事实⑤）
// ---------------------------------------------------------------------------

/// 帧族语义槽四锚（槽号, 虚表偏移, 语义）——E-0094 事实④⑤定案；
/// 激活体级模型见 [`crate::glue::evtchain::activate`]（槽7），walker
/// 消费面见 [`crate::window::pump::UiDispatchIo::resolve`]（槽19）。
pub const FRAME_SEMANTIC_SLOTS: [(u16, usize, &str); 4] = [
    (7, targets::SLOT7_ACTIVATE_VT, "激活/默认动作（跳表激活路）"),
    (
        19,
        targets::SLOT19_HITTEST_VT,
        "命中测试谓词（hwnd 解析 walker）",
    ),
    (22, targets::SLOT22_SET_INDEX_VT, "焦点索引设（TAB 列表步）"),
    (23, targets::SLOT23_GET_INDEX_VT, "焦点索引取（TAB 列表步）"),
];

/// 命中测试 walker（`FUN_6f149710` 体）：子表（`this+0x18` 计数 /
/// `this+0x1c` 数组）逐项调其槽19（`vt+0x4C`）(msg)，返回**首个命中**
/// 子对象；全不中返空。
///
/// `hit_results` = 各项槽19 谓词结果（`Some(id)`=命中且返回该子对象，
/// `None`=未中）。raw 以谓词返回值非 0 为命中，模型直接给对象 id。
pub fn hit_test_first_hit(hit_results: &[Option<usize>]) -> Option<usize> {
    hit_results.iter().flatten().copied().next()
}

// ---------------------------------------------------------------------------
// ⑥ 槽14 覆写三例（E-0094 事实⑥：「派生屏逐槽覆写+基体回退」）
// ---------------------------------------------------------------------------

/// 装载态覆写路由（`FUN_6f2d7b40`：`*(int*)(this+0x168)==1` → 专用体，
/// 否则落基体别名 thunk `FUN_6f09ba20`〔=槽14 基值，尾跳槽4〕）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadingOverrideRoute {
    /// `+0x168 == 1`：`FUN_6f2cdba0`（装载态专用路，返 1）。
    Specialized,
    /// 基体回退（`FUN_6f09ba20` → 尾跳本对象槽4）。
    Base,
}

/// 装载态覆写路由判定（E-0064 CLoading 槽14 装载态门互证）。
pub fn loading_override_route(field_168: i32) -> LoadingOverrideRoute {
    if field_168 == 1 {
        LoadingOverrideRoute::Specialized
    } else {
        LoadingOverrideRoute::Base
    }
}

/// 例二效果序（`FUN_6f367c70` 已登记段：基体先行 + this[200] 门短路；
/// 门后尾段未在摘要登记，不实现——e0094.md 适用范围面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetargetCall {
    /// 基体先行（`FUN_6f09ba20(param, cookie)`；cookie=GS 异或值，模型
    /// 不承载）。
    BaseFirst,
    /// 基体非 0 → 返 1（不进后续段）。
    BaseConsumed,
    /// `this[200]`（+0x320）门非 0 → 短路返 1。
    GateShortCircuit,
    /// 门 0 → 落尾段（未登记不实现；效果以本标记占位）。
    TailUnregistered,
}

/// 例二门序模型：基体非 0 或 `this[200]!=0` 均返 1；两者皆过才落尾段。
pub fn retarget_override(base_result: i32, gate_320: u32) -> (Vec<RetargetCall>, u32) {
    let mut calls = vec![RetargetCall::BaseFirst];
    if base_result != 0 {
        calls.push(RetargetCall::BaseConsumed);
        return (calls, 1);
    }
    if gate_320 != 0 {
        calls.push(RetargetCall::GateShortCircuit);
        return (calls, 1);
    }
    calls.push(RetargetCall::TailUnregistered);
    (calls, 0)
}

/// 例三变换矩阵（`this[0x1cb..=0x1d2]` 六 float：行主 [a,b,c;d,e,f]）。
///
/// 派生公式（e94d raw FUN_6f3a2e10 逐行）：
/// `a' = m[0x1cb]*x + m[0x1ce]*y + m[0x1d1]`、
/// `b' = m[0x1cc]*x + m[0x1cf]*y + m[0x1d2]`。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaskMatrix {
    pub m_1cb: f32,
    pub m_1cc: f32,
    pub m_1ce: f32,
    pub m_1cf: f32,
    pub m_1d1: f32,
    pub m_1d2: f32,
}

impl MaskMatrix {
    /// 事件坐标变换（`param+0x24/+0x28` float 对）。
    pub fn transform(&self, x: f32, y: f32) -> (f32, f32) {
        (
            self.m_1cb * x + self.m_1ce * y + self.m_1d1,
            self.m_1cc * x + self.m_1cf * y + self.m_1d2,
        )
    }
}

/// 例三效果序（`FUN_6f3a2e10` 全体转录）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MaskOverrideCall {
    /// 基体先行（非 0 → 返 1，不进段二）。
    BaseFirst,
    BaseConsumed,
    /// `this[0x182] & param.mask` 命中 → 闩 `this[0x183]=mask` +
    /// `FUN_6f0bc8d0(1)`。
    LatchMask(u32),
    /// 观察者门（`FUN_6f0566d0(0x10064) != 0 && param.mask & this[0x181]`）。
    ObserverGate(bool),
    /// 相机路门（`FUN_6f343250()==0` 才派发；模型给读数）。
    CameraGate(bool),
    /// 变换后构造局部事件结构虚派发本对象槽4（vt+0x10；携带变换坐标对）。
    DispatchSlot4(f32, f32),
    /// 派发返 1 → 闩清 `this[0x183]=0` + `FUN_6f0bc8d0(0)`。
    LatchClear,
}

/// 例三读数面（`this` 侧 + `param` 侧 + 三门读数）。
#[derive(Debug, Clone, Copy)]
pub struct MaskOverrideInputs<'a> {
    /// 基体 `FUN_6f09ba20` 返回值读数。
    pub base_result: i32,
    /// `param+0x14` 掩码。
    pub mask: u32,
    /// `this[0x182]` 允许数组。
    pub enable_bits: u32,
    /// `this[0x181]` 第二门数组。
    pub second_bits: u32,
    /// `FUN_6f0566d0(0x10064)` 观察者存在读数。
    pub observer_present: bool,
    /// `FUN_6f343250()` 相机路读数（0 才派发）。
    pub camera_mode: i32,
    /// `param+0x24/+0x28` float 坐标。
    pub x: f32,
    pub y: f32,
    /// 变换矩阵。
    pub matrix: &'a MaskMatrix,
    /// 槽4 派发返回值读数。
    pub dispatch_result: i32,
}

/// 例三门序模型（e94d raw 逐行）：基体先行（非 0 返 1）→ 掩码闩
/// （命中写闩+通知 1）→ 观察者门∧第二门 → 相机门（`==0` 过）→
/// 坐标经矩阵变换后构造局部事件结构虚派发槽4 → 派发返 1 时闩清+通知 0。
/// 返回 (效果序, raw 返回值)。
pub fn mask_override_sequence(inputs: &MaskOverrideInputs<'_>) -> (Vec<MaskOverrideCall>, i32) {
    let mut calls = vec![MaskOverrideCall::BaseFirst];
    if inputs.base_result != 0 {
        calls.push(MaskOverrideCall::BaseConsumed);
        return (calls, 1);
    }
    if inputs.enable_bits & inputs.mask != 0 {
        calls.push(MaskOverrideCall::LatchMask(inputs.mask));
    }
    let observer_gate = inputs.observer_present && (inputs.mask & inputs.second_bits) != 0;
    calls.push(MaskOverrideCall::ObserverGate(observer_gate));
    if !observer_gate {
        return (calls, 0);
    }
    let camera_ok = inputs.camera_mode == 0;
    calls.push(MaskOverrideCall::CameraGate(camera_ok));
    if !camera_ok {
        return (calls, 0);
    }
    let (a, b) = inputs.matrix.transform(inputs.x, inputs.y);
    calls.push(MaskOverrideCall::DispatchSlot4(a, b));
    if inputs.dispatch_result == 1 {
        calls.push(MaskOverrideCall::LatchClear);
    }
    (calls, inputs.dispatch_result)
}
