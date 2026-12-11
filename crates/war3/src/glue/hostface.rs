//! 消息宿主面机制产品化（`glue::hostface`，E-0094 余面；零桥写码刀，
//! 〔E-0101 同窗二连刀〕）。
//!
//! 证据：`docs/evidence/e0094.md` 事实②③⑤⑥ + 事实①槽3 基线（投递链
//! 14-24→4→5 与观察者桶层、跳表 15 路已由 `window::pump`〔E-0104/0137〕
//! 与 `window::observer`〔E-0133〕消费，本模块不重复）。未决①③④⑤按
//! e0094.md 尾收口注记沿留。
//!
//! 面：
//! - [`targets`]：槽3 基线/广播三族 31-33/上冒对 34-35/槽9 面/常驻槽19
//!   walker/构建器装载路径/槽14 覆写三例的 VA/字段/全局锚；
//! - [`slot3_baseline_forwards`]：槽3 基线转发（this+0x20 当前屏→屏槽3）；
//! - [`BroadcastCall`]/[`broadcast`]：广播三族（守卫+子链递归虚调）；
//! - [`BubbleRoute`]/[`bubble_target`]：上冒对（父槽52/53 可见位对）；
//! - [`slot9_face`]：槽9 守卫/矩形对/翻转门（效果记录）；
//! - [`HitTestCall`]/[`hit_test_walk`]：槽19 命中测试谓词 walker；
//! - [`TemplateLookup`]/[`named_template_lookup`]：具名模板装载路径
//!   （哈希查→未中静态表）；
//! - [`slot14_overload_*`]：槽14 覆写三例（装载态门/渲染门/16B 事件
//!   构造虚派发槽4/LAYERNODE 焦点压栈）。
//!
//! **未证处不实现**：槽19 实参（WPMSG）到点写坐标换算未逐参（未决⑥）、
//! `[0x6fbdab7c/78]` 退出对写方（未决⑤=E-0087 遗留）、槽14-24 逐槽
//! 事件语义名=派生覆写普查（未决①，屏级事件号已归 E-0101/E-0102 线）。

/// 消息宿主面 VA/字段/全局锚（E-0094 详情档逐址；与既有模块同址锚注释标互证源）。
pub mod targets {
    // ---- 事实①（槽3 基线；投递链 14-24→4→5 归 window::pump） ----
    /// 槽3 基线体 `FUN_6f09b470`（== `super::overrides::SLOT3_BASELINE_VA`
    /// == `super::gluemgr::GLUEMGR_SLOTS[3]`）。
    pub const SLOT3_BASELINE: u32 = 0x6F09_B470;
    /// this+0x20：当前屏域（非空门）。
    pub const CURRENT_SCREEN_FIELD: usize = 0x20;
    /// 转发目标：当前屏 vt+0xC（屏槽3）。
    pub const SCREEN_SLOT3_VT: usize = 0xC;

    // ---- 事实②：广播三族（子链递归）+ 上冒对 ----
    /// 槽31 体 `FUN_6f09b8b0`（== `gluemgr::GLUEMGR_SLOTS[31]`）。
    pub const SLOT31_BROADCAST: u32 = 0x6F09_B8B0;
    /// 槽32 体 `FUN_6f09b8e0`。
    pub const SLOT32_BROADCAST: u32 = 0x6F09_B8E0;
    /// 槽33 体 `FUN_6f09b7f0`（焦点移交消费，E-0061）。
    pub const SLOT33_BROADCAST: u32 = 0x6F09_B7F0;
    /// 槽31 守卫：this+0x30 ==0 放行（非零抑制——早退），放行后走子链。
    pub const SLOT31_GUARD_FIELD: usize = 0x30;
    /// 槽32 守卫：`*(float*)(this+0x34) <= 0.0` 放行（正值抑制）。
    pub const SLOT32_GUARD_FIELD: usize = 0x34;
    /// 槽33 守卫：this+0x2c ==0 放行（+接管者全局==this 时 FUN_6f09cd50(param)）。
    pub const SLOT33_GUARD_FIELD: usize = 0x2C;
    /// 子链字段：+0x1c 首 / +8 next。
    pub const CHILD_FIRST_FIELD: usize = 0x1C;
    pub const CHILD_NEXT_FIELD: usize = 0x8;
    /// 三族子项虚调目标 vt 偏移（槽31→+0x7C / 32→+0x80 / 33→+0x84）。
    pub const SLOT31_CHILD_VT: usize = 0x7C;
    pub const SLOT32_CHILD_VT: usize = 0x80;
    pub const SLOT33_CHILD_VT: usize = 0x84;
    /// 接管者全局 `DAT_6fbb9d8c`（== `gluemgr::BROADCAST_TAKEOVER_GLOBAL_VA`）。
    pub const BROADCAST_TAKEOVER_GLOBAL: usize = 0x6FBB_9D8C;
    /// 槽33 消费的值传递 helper `FUN_6f09cd50`。
    pub const PASS_VALUE_HELPER: u32 = 0x6F09_CD50;

    /// 槽34 体 `FUN_6f09b830`（上冒→父槽53）。
    pub const SLOT34_BUBBLE: u32 = 0x6F09_B830;
    /// 槽35 体 `FUN_6f09b860`（上冒→父槽52）。
    pub const SLOT35_BUBBLE: u32 = 0x6F09_B860;
    /// 父域 this+0x38。
    pub const PARENT_FIELD: usize = 0x38;
    /// 父链搜索体 `FUN_6f099990`（沿 +0x20 链找最近 +0x2c 非零者）。
    pub const NEAREST_NONZERO_WALK: u32 = 0x6F09_9990;
    /// 槽34 父预取 helper `FUN_6f0985b0`；槽35 父预取 helper `FUN_6f09c880`。
    pub const SLOT34_PARENT_PREP: u32 = 0x6F09_85B0;
    pub const SLOT35_PARENT_PREP: u32 = 0x6F09_C880;
    /// 上冒目标：父 vt+0xD4（槽53 显示）/ vt+0xD0（槽52 隐藏）——可见位对
    /// （== `evtchain::targets::SLOT53_SHOW_VT/SLOT52_HIDE_VT`；**极性正名**
    /// 2026-12-11 MENU-FOCUS8-W：E-0177＋E-0325 增补十一事实㊵ 定谳〔E-0059
    /// 极性勘正候选采纳〕，旧名 `SLOT53_HIDE_VT`／`SLOT52_SHOW_VT`＝E-0059 旧极性
    /// 误名；值不变）。
    pub const SLOT52_HIDE_VT: usize = 0xD0;
    pub const SLOT53_SHOW_VT: usize = 0xD4;
    /// 三 helper 共用渲染状态机 `FUN_6f0ca010`/`FUN_6f0ca0f0`。
    pub const RENDER_STATE_A: u32 = 0x6F0C_A010;
    pub const RENDER_STATE_B: u32 = 0x6F0C_A0F0;

    // ---- 事实③：槽9 面 ----
    /// 槽9 体 `FUN_6f099210`（递归渲染/事件分发主槽）。
    pub const SLOT9_FACE: u32 = 0x6F09_9210;
    /// 守卫字段 this+0x2c（&3 子链非空族 / &0x20）。
    pub const SLOT9_GUARD_FIELD: usize = 0x2C;
    pub const SLOT9_GUARD_CHILD_MASK: u32 = 0x3;
    pub const SLOT9_GUARD_FLAG_MASK: u32 = 0x20;
    /// 翻转门：守卫 &4 与 &8 同时成立 → 翻转 `param_1[0xb]`（dword 索引
    /// =+0x2c）并换全局对 `DAT_6fbb9dfc`/`DAT_6fbb9e00`。
    pub const SLOT9_FLIP_MASK_A: u32 = 0x4;
    pub const SLOT9_FLIP_MASK_B: u32 = 0x8;
    pub const SLOT9_FLIP_PARAM_FIELD: usize = 0x2C;
    pub const SLOT9_SWAP_GLOBALS: [usize; 2] = [0x6FBB_9DFC, 0x6FBB_9E00];
    /// 矩形对：槽46 vt+0xB8 边界 / 槽47 vt+0xBC 内衬（E-0059 定名）。
    pub const SLOT46_BOUNDS_VT: usize = 0xB8;
    pub const SLOT47_INSET_VT: usize = 0xBC;
    /// 变换+绘制三体（`FUN_6f098690`/`FUN_6f78a1d0`/`FUN_6f0e3980`）。
    pub const SLOT9_TRANSFORMS: [u32; 3] = [0x6F09_8690, 0x6F78_A1D0, 0x6F0E_3980];

    // ---- 事实⑤：常驻槽 ----
    /// 槽19 命中测试谓词 walker `FUN_6f149710`（== `window::pump::targets::HWND_RESOLVER`；
    /// 子表逐个 `child->vt+0x4C`）。
    pub const SLOT19_HIT_TEST_WALKER: u32 = 0x6F14_9710;
    /// 槽19 谓词虚调目标 vt+0x4C。
    pub const HIT_TEST_VT: usize = 0x4C;
    /// `FUN_6f0516f0` 体（this+8 引用对象 +0x1C——E-0053 体位确认）。
    pub const REF_EVAL_BODY: u32 = 0x6F05_16F0;
    pub const REF_EVAL_FIELD: usize = 0x1C;

    // ---- 事实⑤：构建器装载路径 ----
    /// 装载体 `FUN_6f090e30` → 具名模板查 `FUN_6f092050(name)`。
    pub const BUILDER_LOAD: u32 = 0x6F09_0E30;
    pub const NAMED_TEMPLATE_LOOKUP: u32 = 0x6F09_2050;
    /// 哈希查四元（Ordinal_590 名柄/键 +0x1C/掩码 +0x24/0xC 节点，
    /// Ordinal_508 串比较——与 E-0085 HASHLOOK 同构）。
    pub const TEMPLATE_KEY_FIELD: usize = 0x1C;
    pub const TEMPLATE_MASK_FIELD: usize = 0x24;
    pub const TEMPLATE_NODE_SIZE: usize = 0xC;
    /// 未中回落静态表 `DAT_6fb66230[idx]`。
    pub const TEMPLATE_STATIC_TABLE: usize = 0x6FB6_6230;

    // ---- 事实⑥：槽14 覆写三例 ----
    /// 覆写① `FUN_6f2d7b40`：this+0x168==1（装载态门，E-0064 CLoading
    /// 覆写互证）→ `FUN_6f2cdba0`；否则落基体 `FUN_6f09ba20`
    /// （== `gluemgr::GLUEMGR_SLOTS[14]` 尾跳族①）。
    pub const SLOT14_LOADING_OVERLOAD: u32 = 0x6F2D_7B40;
    pub const SLOT14_LOADING_GATE_FIELD: usize = 0x168;
    pub const SLOT14_LOADING_TARGET: u32 = 0x6F2C_DBA0;
    pub const SLOT14_BASE: u32 = 0x6F09_BA20;
    /// 覆写② `FUN_6f367c70`：基体先行 + this[200]（+0x320）门。
    pub const SLOT14_RENDER_OVERLOAD: u32 = 0x6F36_7C70;
    pub const SLOT14_RENDER_GATE_FIELD: usize = 0x320;
    /// 覆写③ `FUN_6f3a2e10`：基体先行 + `param+0x14` 掩码 & this[0x182]
    /// → this[0x183] + `FUN_6f0bc8d0(1)`；`+0x24/+0x28` float 组
    /// `this[0x1CB..0x1D2]` 变换后构 16B 事件结构虚派发槽4。
    pub const SLOT14_EVENT_OVERLOAD: u32 = 0x6F3A_2E10;
    pub const SLOT14_EVENT_MASK_PARAM_FIELD: usize = 0x14;
    pub const SLOT14_EVENT_FLAGS_INDEX: usize = 0x182; // dword 索引（+0x608）
    pub const SLOT14_EVENT_WRITE_INDEX: usize = 0x183; // dword 索引（+0x60C）
    pub const SLOT14_EVENT_NOTIFY: u32 = 0x6F0B_C8D0;
    pub const SLOT14_EVENT_FLOAT_FIELDS: [usize; 2] = [0x24, 0x28];
    pub const SLOT14_EVENT_SPAN: (usize, usize) = (0x1CB, 0x1D2); // dword 索引
    /// `FUN_6f098f50`：CLayer::LAYERNODE 层节点压栈消费焦点全局
    /// `DAT_6fbb9d98`（== `gluemgr::FOCUS_HOLDER_GLOBAL_VA`）。
    pub const SLOT14_LAYER_NODE_PUSH: u32 = 0x6F09_8F50;

    // ---- 事实①事件结构已知字段（16B 构造面，+0x24/+0x28 float 消费实证） ----
    /// 事件结构 +0x8 事件键（桶键）/+0xC 宿主/+0x14 掩码/+0x24/+0x28 float。
    pub const EVENT_KEY_FIELD: usize = 0x8;
    pub const EVENT_HOST_FIELD: usize = 0xC;
    pub const EVENT_MASK_FIELD: usize = 0x14;
    pub const EVENT_FLOAT_FIELDS: [usize; 2] = [0x24, 0x28];
}

/// 槽3 基线转发（事实①）：this+0x20 当前屏非空 → 尾跳当前屏 vt+0xC
/// （屏槽3）；空则直落（无转发）。CGlueMgr 槽3=向当前屏转发的基线。
pub fn slot3_baseline_forwards(current_screen_present: bool) -> bool {
    current_screen_present
}

/// 广播三族单步效果（事实②）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BroadcastCall {
    /// 守卫通过（族内递归进入子链）。
    GuardPassed,
    /// 子链逐个虚调（child id，目标 vt 偏移由族决定）。
    ChildNotify { child: u32 },
}

/// 广播族参数（守卫语义+子项虚调目标）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BroadcastFamily {
    /// 槽31：守卫 this+0x30==0 跳过；子项 vt+0x7C（槽31 递归）。
    Slot31,
    /// 槽32：守卫 `*(float*)(+0x34)<=0.0` 跳过；子项 vt+0x80。
    Slot32,
    /// 槽33：守卫 +0x2c==0；接管者全局==this 时先 FUN_6f09cd50(param)；
    /// 子项 vt+0x84。
    Slot33 { takeover_is_this: bool },
}

impl BroadcastFamily {
    /// 守卫是否放行（族语义「条件成立→广播」：非零/正值为抑制位）：
    /// 槽31/33＝字段 ==0 放行；槽32＝float ≤0.0 放行（位形按 f32 解）。
    pub fn guard_passes(self, guard_value: u32) -> bool {
        match self {
            BroadcastFamily::Slot31 | BroadcastFamily::Slot33 { .. } => guard_value == 0,
            BroadcastFamily::Slot32 => f32::from_bits(guard_value) <= 0.0,
        }
    }

    /// 子项虚调目标 vt 偏移。
    pub fn child_vt(self) -> usize {
        match self {
            BroadcastFamily::Slot31 => targets::SLOT31_CHILD_VT,
            BroadcastFamily::Slot32 => targets::SLOT32_CHILD_VT,
            BroadcastFamily::Slot33 { .. } => targets::SLOT33_CHILD_VT,
        }
    }
}

/// 广播族模型：守卫门 → 子链（+0x1c 首/+8 next，注册序）逐个虚调同族槽。
pub fn broadcast(
    family: BroadcastFamily,
    guard_value: u32,
    children: &[u32],
) -> Vec<BroadcastCall> {
    if !family.guard_passes(guard_value) {
        return Vec::new();
    }
    let mut out = vec![BroadcastCall::GuardPassed];
    out.extend(
        children
            .iter()
            .map(|&c| BroadcastCall::ChildNotify { child: c }),
    );
    out
}

/// 上冒对路（事实②尾）：槽34/35 → 父可见位对。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BubbleRoute {
    /// 槽34：`FUN_6f099990` 找最近 +0x2c 非零者 → FUN_6f09cd50(值) →
    /// 父 +0x38 → FUN_6f0985b0(父) → 尾跳父 vt+0xD4（槽53）。
    Slot34,
    /// 槽35：FUN_6f09cd50(0) → FUN_6f09c880(父) → 尾跳父 vt+0xD0（槽52）。
    Slot35,
}

impl BubbleRoute {
    /// 尾跳目标 vt 偏移（父可见位对 52/53）。
    pub fn target_vt(self) -> usize {
        match self {
            BubbleRoute::Slot34 => targets::SLOT53_SHOW_VT,
            BubbleRoute::Slot35 => targets::SLOT52_HIDE_VT,
        }
    }

    /// 父预取 helper（FUN_6f0985b0 / FUN_6f09c880）。
    pub fn parent_prep(self) -> u32 {
        match self {
            BubbleRoute::Slot34 => targets::SLOT34_PARENT_PREP,
            BubbleRoute::Slot35 => targets::SLOT35_PARENT_PREP,
        }
    }
}

/// 槽9 面效果（事实③；守卫+矩形对+翻转门，体级以效果记录承载）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Slot9Call {
    /// 守卫门（&3 子链族 / &0x20）通过与否。
    Guard { child_family: bool, flag: bool },
    /// 矩形对获取（槽46 边界 / 槽47 内衬，实参组 param_1[2..5]）。
    RectPair,
    /// 翻转门触发（&4∧&8）：翻转 param_1[0xb]（+0x2c）并换全局对。
    FlipParamSwapGlobals,
    /// 变换+绘制（FUN_6f098690/6f78a1d0/6f0e3980）。
    TransformDraw,
}

/// 槽9 面模型：`FUN_6f099210` 守卫 → 槽46/47 矩形对 →（&4∧&8 时翻转+
/// 换全局对）→ 变换绘制。
pub fn slot9_face(guard_bits: u32) -> Vec<Slot9Call> {
    let child_family = guard_bits & targets::SLOT9_GUARD_CHILD_MASK != 0;
    let flag = guard_bits & targets::SLOT9_GUARD_FLAG_MASK != 0;
    let mut out = vec![Slot9Call::Guard { child_family, flag }];
    out.push(Slot9Call::RectPair);
    let flip_a = guard_bits & targets::SLOT9_FLIP_MASK_A != 0;
    let flip_b = guard_bits & targets::SLOT9_FLIP_MASK_B != 0;
    if flip_a && flip_b {
        out.push(Slot9Call::FlipParamSwapGlobals);
    }
    out.push(Slot9Call::TransformDraw);
    out
}

/// 槽19 命中测试 walker 效果（事实⑤）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitTestCall {
    /// 子表逐个谓词虚调（child id，vt+0x4C）。
    Probe { child: u32 },
}

/// `FUN_6f149710`（hwnd→命中控件解析器）：子表逐个 `child->vt+0x4C`
/// （槽19=命中测试谓词）。
pub fn hit_test_walk(children: &[u32]) -> Vec<HitTestCall> {
    children
        .iter()
        .map(|&c| HitTestCall::Probe { child: c })
        .collect()
}

/// 具名模板装载结果（事实⑤构建器路径）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemplateLookup {
    /// 哈希查命中：`*out=+0x1C`（模板指针）、返 +0x18（宿主）。
    Hit { template: u32, owner: u32 },
    /// 未中：静态表 `DAT_6fb66230[idx]` 回落。
    Miss { static_index: usize },
}

/// `FUN_6f092050(name)` 具名模板查（Ordinal_590 名柄/键 +0x1C/掩码 +0x24/
/// 0xC 节点/Ordinal_508 串比较——E-0085 HASHLOOK 同构）：命中→
/// `*out=+0x1C`/返 +0x18；未中→静态表按 idx 回落。
pub fn named_template_lookup(
    hash_hit: bool,
    template: u32,
    owner: u32,
    static_index: usize,
) -> TemplateLookup {
    if hash_hit {
        TemplateLookup::Hit { template, owner }
    } else {
        TemplateLookup::Miss { static_index }
    }
}

/// 槽14 覆写路（事实⑥：装载态门/渲染门/16B 事件构造三例 + LAYERNODE 压栈）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot14Overload {
    /// 覆写① `FUN_6f2d7b40`：+0x168==1（装载态门）→ FUN_6f2cdba0。
    LoadingGate { loading: bool },
    /// 覆写② `FUN_6f367c70`：基体先行 + this[200]（+0x320）门。
    RenderGate { gate_open: bool },
    /// 覆写③ `FUN_6f3a2e10`：基体先行 + 掩码位写 + 16B 事件结构虚派发槽4
    /// （float 组 +0x24/+0x28 经 this[0x1CB..0x1D2] 变换后入事件）。
    EventFabricate { mask_hit: bool },
    /// `FUN_6f098f50`：CLayer::LAYERNODE 层节点压栈焦点全局。
    LayerNodePush,
}

/// 覆写① `FUN_6f2d7b40` 分支（+0x168 装载态门，E-0064 CLoading 互证）。
pub fn slot14_overload_loading(loading_state: u32) -> Slot14Overload {
    Slot14Overload::LoadingGate {
        loading: loading_state == 1,
    }
}

/// 覆写③ `FUN_6f3a2e10` 掩码位门（`param+0x14 & this[0x182]` → 写
/// `this[0x183]` + FUN_6f0bc8d0(1)，随后 16B 事件构造虚派发槽4）。
pub fn slot14_overload_event(param_mask: u32, flags_word: u32) -> Slot14Overload {
    Slot14Overload::EventFabricate {
        mask_hit: param_mask & flags_word != 0,
    }
}
