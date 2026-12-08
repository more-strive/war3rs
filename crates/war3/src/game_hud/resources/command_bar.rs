//! 命令栏成本行域（E-0333 增补（HUD-EV6）落码契约 F3 消费；HUD-W7 纯消费
//! 写码窗，2026-12-07；零 REA job、零 War3.exe 启动/attach、零运行期探针）。
//!
//! 档位＝**整函数钉转录档**（四成本核 111／bar 分发 117／包装 31 条与登记
//! 摘要逐函数对拍；接收者与旗写站全表在钉）。验收＝`tests/
//! battle_hud_e0333g.rs`（e0333g 摘要 §5 站钉＋行为向量）。
//!
//! - **接收者**＝`[button+0x190]`（CCommandBar；站 0x6f3b504c
//!   `mov ecx,[esi+0x190]`）。成本槽四字 `[bar+0x58c/+0x590/+0x594/+0x598]`
//!   ＝EV5 未决⑤「静态可辨边界」的产品承载：直写站全 imm 初值形（8 宿主
//!   含 CMinimap ctor）、零运行期字段填充站（直写+lea 双通道定谳）——值域
//!   ＝构造域 imm 初值∪块拷贝域（后者静态不可辨＝沿留窄边）。
//! - **成本实参序（字节级）**：bar 四槽 → [`FOUR_COST_CORE_VA`] 四成本实参
//!   的映射＝`(+0x594, +0x58c, +0x590, +0x598)`（bar 分发体双支与
//!   [`PUSH_FACE_AC790`] 体内 0x6f3ac7e8/0x6f3ac855 两站同序）——
//!   `+0x594` 为**第一**成本实参（EV5 只记三槽的第四槽勘正消费）。
//! - **四成本核** [`four_cost_core`] `FUN_6f3aea90`（111 条钉；callers=
//!   {FUN_6f3ac790, FUN_6f3aec00, FUN_6f3b5010}；ret 0x1c）：行1 NULL ⇒
//!   全跳（仅尾段体）；旗参 ≠0 ⇒ `vt+0x78`（清行3旗）；渲染1 `[tip+0x128]`
//!   ←行1；逐成本 k：非零 ⇒ `wsprintf(buf 0x20, "%d"@0x6f952fb0)`→渲染
//!   `[tip+0x130+4·运行计数]`（**运行计数**＝此前非零成本数，跳过不推进，
//!   与终局布局「写方旗直写＋渲染打包」互补）→**旗写站全集 +0x164/+0x168/
//!   +0x16c/+0x170 直写 1**（EV3 三成本族旗域 +0x164+4(k−1) 的四成本版
//!   写满四旗＝旗域写方原语补全）；零 ⇒ 对应旗直写 0；尾调 `vt+0x6c`
//!   （终局布局）＋尾段体 `FUN_6f771125`（E-0255 沿留）。
//! - **包装** [`four_cost_wrap`] `FUN_6f3aec00`（31 条钉）：行1 NULL ⇒
//!   全跳零调；`vt+0x78`（**包装自跑 prep**——旗参恒转 0 给核）；行3 串
//!   门（NULL ∨ 首字节 0 ⇒ `[tip+0x184]=0`；非空 ⇒ 渲染3 `[tip+0x180]` ←
//!   串＋`[tip+0x184]=1`）；尾调核（行1, 成本1..4, **旗=0**, 尾参透传）。
//! - **bar 分发** [`bar_route`] `FUN_6f3b5010`（117 条钉；tooltip getter
//!   uber=`FUN_6f3997c0`/普通=`FUN_6f399720`）：`[button+0x190]==0` ⇒ 静；
//!   双支＝`[button+0x1b4]==0 ∧ [CGameUI+0x1d0]≠0` → uber 支、否则普通支；
//!   tooltip==0 ∨ `mode=[bar+0x28]==2` ⇒ 静；`vt+0x74(button)`（盖记录）
//!   先行；mode==1 ⇒ 四成本（uber 支经包装＝行3 串 `[bar+0x18c]`、普通支
//!   直调核＝旗参 1）；mode==0 ⇒ 三成本（uber 支 `FUN_6f3b3f40`＝既有
//!   行集包装模型、普通支 `FUN_6f3b3de0`＝既有行集核直调）；尾写
//!   `[button+0x188]=2`（uber 支）/`=1`（普通支）＋`[tip+0x90]=1`＋尾跳
//!   `tooltip vt+0x68`（显）。
//! - **K13 伪锚勘正（随本消费窗翻面）**：EV5 H⑧「FUN_6f3ac2c0 成本槽
//!   push ≥6（实测 12）」＝**FUN_6f3ac790 越界伪锚**（12 行全在
//!   0x6f3ac7d3..0x6f3ac87e＝FUN_6f3ac790 体；FUN_6f3ac2c0 本体
//!   [0x6f3ac2c0,0x6f3ac790) 零槽行）。真实 push 面＝[`PUSH_FACE_AC790`]
//!   （14 行）＋[`PUSH_FACE_3B5010`]（14 行，均含 +0x594 第四槽）。产品
//!   无旧读法残留（EV5 H⑧ 未曾消费）——本模块即勘正后的归属承载。
//!
//! 边界：`FUN_6f3997c0`/`FUN_6f399720`（tooltip getter）、`FUN_6f0c1020`
//! （渲染写原语）、`FUN_6f1205d4`（Storm!578 格式化）、`FUN_6f3b3f40`/
//! `FUN_6f3b3de0`（三成本行集链——既有 [`super::tooltip_frame`] 模型）、
//! `FUN_6f771125`（尾段体，E-0255 沿留）、成本槽块拷贝域宿主归属
//! （R164 未决③）＝依赖接口/显式输入沿留。

// ─────────────────────────
// 引擎锚（e0333g 摘要 §5 站钉）
// ─────────────────────────

/// 四成本核 `FUN_6f3aea90`（111 条钉）。
pub const FOUR_COST_CORE_VA: u32 = 0x6f3a_ea90;
/// bar 分发体 `FUN_6f3b5010`（117 条钉）。
pub const BAR_DISPATCH_VA: u32 = 0x6f3b_5010;
/// 四成本包装 `FUN_6f3aec00`（31 条钉）。
pub const FOUR_COST_WRAP_VA: u32 = 0x6f3a_ec00;
/// push 面 body 甲 `FUN_6f3ac790`（14 槽行；EV5 H⑧ 伪锚真身）。
pub const PUSH_FACE_AC790: (u32, usize) = (0x6f3a_c790, 14);
/// push 面 body 乙 `FUN_6f3b5010`（14 槽行；与 [`BAR_DISPATCH_VA`] 同体）。
pub const PUSH_FACE_3B5010: (u32, usize) = (0x6f3b_5010, 14);
/// K13 伪锚体 `FUN_6f3ac2c0`——本体 [0x6f3ac2c0,0x6f3ac790) **零槽行**
/// （tooltip 构建体身份不变，见 [`super::tooltip`]）。
pub const K13_ZERO_ROWS_VA: u32 = 0x6f3a_c2c0;
/// CCommandBar 槽（接收者 `[button+0x190]`）。
pub const BAR_SLOT_OFF: usize = 0x190;
/// bar 分支旗 `[button+0x1b4]`。
pub const BAR_BRANCH_OFF: usize = 0x1b4;
/// CGameUI 分支门 `[CGameUI+0x1d0]`。
pub const CGAMEUI_BRANCH_OFF: usize = 0x1d0;
/// bar 模式槽 `[bar+0x28]`。
pub const BAR_MODE_OFF: usize = 0x28;
/// bar 行1 串槽基 `[bar+0x2c]`／行2 `[bar+0x8c]`／行3 `[bar+0x18c]`。
pub const BAR_ROW1_OFF: usize = 0x2c;
pub const BAR_ROW2_OFF: usize = 0x8c;
pub const BAR_ROW3_OFF: usize = 0x18c;
/// bar 尾写槽 `[button+0x188]`（uber=2／普通=1）。
pub const BAR_TAIL_TAG_OFF: usize = 0x188;
/// tip 旗域基 `[tip+0x164]`（四旗直写 +0x164/+0x168/+0x16c/+0x170）。
pub const TIP_FLAG_BASE_OFF: usize = 0x164;
/// tip 渲染槽基 `[tip+0x130]`（四 dword +0x130/+0x134/+0x138/+0x13c）。
pub const TIP_COST_RENDER_BASE_OFF: usize = 0x130;
/// tip 渲染1 `[tip+0x128]`／渲染3 `[tip+0x180]`／行3 旗 `[tip+0x184]`。
pub const TIP_RENDER1_OFF: usize = 0x128;
pub const TIP_RENDER3_OFF: usize = 0x180;
pub const TIP_ROW3_FLAG_OFF: usize = 0x184;
/// tip 显旗 `[tip+0x90]`（分发尾写 1）。
pub const TIP_SHOW_FLAG_OFF: usize = 0x90;
/// 成本格式串 `"%d"`（`0x6f952fb0` 实测 `'%%d'` 转义形＝字面 `%d`）。
pub const COST_FORMAT_VA: u32 = 0x6f95_2fb0;
/// 格式化原语 Storm!578（`FUN_6f1205d4`）与缓冲 0x20。
pub const FORMAT_FN_VA: u32 = 0x6f12_05d4;
pub const FORMAT_BUF: usize = 0x20;
/// 渲染写原语 `FUN_6f0c1020`。
pub const RENDER_SET_VA: u32 = 0x6f0c_1020;
/// tooltip getter uber/普通。
pub const GETTER_UBER_VA: u32 = 0x6f39_97c0;
pub const GETTER_NORMAL_VA: u32 = 0x6f39_9720;

/// bar 成本槽线性序（+0x58c/+0x590/+0x594/+0x598 → 下标 0..3）。
pub const BAR_COST_SLOT_OFFS: [usize; 4] = [0x58c, 0x590, 0x594, 0x598];
/// 成本实参序（字节级）：核的成本1..4 ← 槽下标 {2, 0, 1, 3}。
pub const FOUR_COST_ARG_ORDER: [usize; 4] = [2, 0, 1, 3];

// ─────────────────────────
// 状态带（显式输入模型）
// ─────────────────────────

/// tooltip 侧四成本可见状态（引擎槽的模型承载；既有
/// [`super::tooltip_frame::TipFrame`] 的成本旗/渲染槽域独立视图）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TipCostState {
    /// 渲染1 `[tip+0x128]`（行1）。
    pub render1: Option<String>,
    /// 渲染槽 `[tip+0x130+4k]`（k=0..3；打包游标承载）。
    pub render_slots: [Option<String>; 4],
    /// 旗域 `[tip+0x164+4k]`（k=0..3）。
    pub flags: [u32; 4],
    /// 渲染3 `[tip+0x180]`（包装面）。
    pub render3: Option<String>,
    /// 行3 旗 `[tip+0x184]`。
    pub row3_flag: u32,
    /// 显旗 `[tip+0x90]`。
    pub show_flag: u32,
}

/// bar 侧读数（显式输入）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BarState {
    /// `[button+0x190]` 非 0（接收者在）。
    pub bar_present: bool,
    /// `[button+0x1b4]` == 0（uber 支第一门）。
    pub branch_a: bool,
    /// `[CGameUI+0x1d0]` ≠ 0（uber 支第二门）。
    pub cgameui_gate: bool,
    /// `[bar+0x28]` 模式。
    pub mode: u32,
    /// 成本槽四字（线性序 +0x58c/+0x590/+0x594/+0x598）。
    pub cost_slots: [i32; 4],
    /// 行3 串槽（`[bar+0x18c]` 的 C 串读——uber 支包装消费）。
    pub row3_text: Option<String>,
}

/// 四成本核出口记录（站级对拍面）。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CoreOutcome {
    /// 行1 NULL ⇒ 全跳（prep/layout 全不调、旗域不动）。
    pub skipped_all: bool,
    /// `vt+0x78` 是否被调（旗参 ≠0 时）。
    pub prep_called: bool,
    /// `vt+0x6c` 是否被调（行1 非空时）。
    pub layout_called: bool,
    /// 尾段体 `FUN_6f771125`（两路都调）。
    pub tail_called: bool,
}

/// `wsprintf(buf 0x20, "%d", v)` 承载（i32 十进制；0x40 缓冲界＝模型不裁
/// 剪沿守 [`super::tooltip_frame`] 口径）。
pub fn format_cost(v: i32) -> String {
    v.to_string()
}

/// 四成本核 `FUN_6f3aea90`（111 条钉逐站转录；`tip`＝状态带，`tail`＝
/// `vt+0x6c` 尾参透传值登记）。
pub fn four_cost_core(
    tip: &mut TipCostState,
    row1: Option<&str>,
    costs: &[Option<i32>; 4],
    prep_flag: u32,
    tail: u32,
) -> CoreOutcome {
    let _ = tail; // 透传登记面（引擎 push [ebp-0x28]→vt+0x6c）
    let mut out = CoreOutcome::default();
    let Some(row1) = row1 else {
        out.skipped_all = true;
        out.tail_called = true; // 共享尾：0x6f3aebef 两路都过
        return out;
    };
    out.prep_called = prep_flag != 0; // 0x6f3aeab5..0x6f3aeabd
    tip.render1 = Some(row1.to_string()); // 0x6f3aeac0..0x6f3aeac8
    let mut cursor = 0usize; // ebx 运行计数
    for (k, cost) in costs.iter().enumerate() {
        match cost {
            Some(v) => {
                let text = format_cost(*v);
                tip.render_slots[cursor] = Some(text); // [edi+ebx*4+0x130]
                tip.flags[k] = 1; // +0x164+4k 直写（0x6f3aeafb/3f/83/c7 站）
                cursor += 1;
            }
            None => {
                tip.flags[k] = 0; // ebx 直写（0x6f3aeb0c/4c/90/d3 站）
            }
        }
    }
    out.layout_called = true; // vt+0x6c（0x6f3aebe1..0x6f3aebe4）
    out.tail_called = true;
    out
}

/// 包装 `FUN_6f3aec00`（31 条钉转录；行3 串门＝NULL ∨ 首字节 0）。
pub fn four_cost_wrap(
    tip: &mut TipCostState,
    row1: Option<&str>,
    row3: Option<&str>,
    costs: &[Option<i32>; 4],
    tail: u32,
) -> CoreOutcome {
    let Some(row1) = row1 else {
        // 行1 NULL ⇒ 全跳零调（0x6f3aec0a..0x6f3aec5a 直退；prep/渲染3/核
        // 全不跑——与核自身行1 门叠加）。
        return CoreOutcome {
            skipped_all: true,
            ..CoreOutcome::default()
        };
    };
    let prep_called = true; // vt+0x78（0x6f3aec0c..0x6f3aec0e）
    match row3 {
        Some(s) if !s.is_empty() => {
            tip.render3 = Some(s.to_string()); // [esi+0x180] ←串
            tip.row3_flag = 1; // [esi+0x184]=1
        }
        _ => tip.row3_flag = 0, // [esi+0x184]=0
    }
    let mut out = four_cost_core(tip, Some(row1), costs, 0, tail); // 旗参恒 0
    out.prep_called = prep_called;
    out
}

/// bar 分发路由（`FUN_6f3b5010` 门序；不含 tooltip/三成本链深体——见
/// 模块头边界）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarRoute {
    /// 静（`[button+0x190]==0` ∨ tooltip 空 ∨ mode==2）。
    Quiet,
    /// uber 支＋mode 1 → 包装（行3 串=`[bar+0x18c]`、旗参=1 经包装转 0）。
    UberFourCost,
    /// uber 支＋mode 0 → 三成本行集包装 `FUN_6f3b3f40`（既有模型）。
    UberThreeCost,
    /// 普通支＋mode 1 → 核直调（旗参=1）。
    NormalFourCost,
    /// 普通支＋mode 0 → 行集核 `FUN_6f3b3de0` 直调（既有模型）。
    NormalThreeCost,
}

/// bar 分发门序（0x6f3b5013..0x6f3b5119 站序）。
pub fn bar_route(bar: &BarState) -> BarRoute {
    if !bar.bar_present {
        return BarRoute::Quiet;
    }
    let uber = bar.branch_a && bar.cgameui_gate; // 0x6f3b502b..0x6f3b503f
    if bar.mode == 2 {
        return BarRoute::Quiet; // 0x6f3b505f..0x6f3b5062／0x6f3b5116..19
    }
    match (uber, bar.mode) {
        (true, 1) => BarRoute::UberFourCost,
        (true, _) => BarRoute::UberThreeCost,
        (false, 1) => BarRoute::NormalFourCost,
        (false, _) => BarRoute::NormalThreeCost,
    }
}

/// bar 成本槽 → 核四成本实参（[`FOUR_COST_ARG_ORDER`] 字节级映射）。
pub fn bar_cost_args(cost_slots: &[i32; 4]) -> [Option<i32>; 4] {
    let mut args = [None; 4];
    for (arg, &slot) in args.iter_mut().zip(FOUR_COST_ARG_ORDER.iter()) {
        let v = cost_slots[slot];
        // 引擎按 dword 值直传、核内 test !=0 门——0 成本＝旗 0（None）。
        *arg = if v != 0 { Some(v) } else { None };
    }
    args
}

/// bar 分发尾写（`[button+0x188]`＝uber 2/普通 1；`[tip+0x90]`=1；显尾跳
/// `vt+0x68` 登记为 [`BarRoute`] 消费方的收尾义务）。
pub fn bar_tail_writes(tip: &mut TipCostState, uber: bool) -> u32 {
    tip.show_flag = 1; // 0x6f3b50ec／0x6f3b5199
    if uber {
        2 // 0x6f3b50de
    } else {
        1 // 0x6f3b518b
    }
}
