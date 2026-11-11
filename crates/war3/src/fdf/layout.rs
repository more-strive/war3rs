//! FDF S2 布局求值层（E-0140+E-0143）——CFramePointRelative 锚点九宫求值原语、
//! CLayoutFrame 九槽静态契约、求解瀑布四分量求值器与失效环静态语义的纯函数转录。
//!
//! 证据链（docs/evidence/e0140.md、e0143.md；摘要 `evidence/summaries/
//! e0140-layout-bridge.txt`、`e0143-solver-quads.txt`；目标 Game.dll sha256
//! `e04d1716…7b09d0c3a`）：
//! - **E-0140 事实①**：CFramePointRelative（RTTI 链 → vtable `0x6f95d470`，四槽）
//!   ＝锚点坐标求值原语。对象 {+0 vtable, +4 相对帧, +8 锚点 id, +0xc offsetX,
//!   +0x10 offsetY}；槽1 `FUN_6f0ca6d0`(scale)＝X 求值：相对帧(this+4) 虚调
//!   vt+0x10（矩形 getter，成功填 {c0,c1,c2,c3}）→ 虚调 vt+0x20（Y 基线变换
//!   选项门）→ 九宫 switch：**列取 id%3**——case 0/3/6（左列）`offsetX×scale+c1`、
//!   case 1/4/7（中列）`(c3+c1)×0.5+offsetX×scale`、case 2/5/8（右列）
//!   `offsetX×scale+c3`；槽2 `FUN_6f0ca7d0`(scale)＝Y 求值：**行取 id/3**——
//!   case 0/1/2（首行）`offsetY×scale+c2`、case 3/4/5（中行）
//!   `(c2+c0)×0.5+offsetY×scale`、case 6/7/8（末行）`offsetY×scale+c0`。
//!   任一虚调失败或 id 出 0..8（switch 落穿）→ 哨兵 [`SENTINEL`]。
//! - **E-0140 事实②**：CLayoutFrame（RTTI 链 → vtable `0x6f95cb54`，九槽）＝
//!   布局帧接口：矩形四分量 +0x44..+0x50（c0/c1/c2/c3）、有效门 +0x54（0=待
//!   重算）、宽高因子 +0x58/+0x5c、尺度 +0x60、额外通知门 +0x64。槽0
//!   `FUN_6f0bd310` 矩形提交+FRAMENODE 位掩码失效分发（ε=2.3841858e-07）；
//!   槽4 `FUN_6f0bce10` 矩形 getter（+0x54==0 → 返回 0 不上报）＝
//!   CFramePointRelative vt+0x10 的目标体（0x10/4=槽4，槽位精确对合）；
//!   槽6/7 `FUN_6f0bce40`/`FUN_6f0bcdf0` 宽/高 getter＝scale(+0x60)×因子；
//!   槽8 `FUN_6f0b9740` 恒返 0＝vt+0x20 的基线实现（恒不变换）。
//! - **E-0140 事实③④ + E-0143 事实①②③**：装配体 `FUN_6f0bd750`（清锚点 →
//!   `FUN_6f0ca670(0,0)`×2 双默认锚挂 +8/+0x28 → `FUN_6f0bd520(this,0xf)`
//!   FRAMENODE 注册初始关心位 0xf → 条件立即失效）；`FUN_6f0bd630` 惰性插环
//!   （param≠0 且槽1 求值已成功 → 跳过）；求解瀑布 `FUN_6f0bc910`：param[1]=
//!   `FUN_6f0bcef0`(c1)、param[0]=`FUN_6f0bc840`(c0)、param[3]=`FUN_6f0bd6d0`(c3)、
//!   param[2]=`FUN_6f0bdaa0`(c2)，任一分量＝哨兵 → 整体 0（保持无效待重算）；
//!   四分量求值器四体同构：重入卫兵（this+0x2c 位：bit0=cef0/bit1=bdaa0/
//!   bit2=d6d0/bit3=bc840，已置位返哨兵，求值后清位——**布局环=重入检测失败**）
//!   + 锚点显式值优先（四静态锚点模板查显式锚，查到即用）+ 无显式锚 → 对侧
//!   ±宽高推导（X 对走槽6 宽 getter、Y 对走槽7 高 getter；SetAllPoints=四角
//!   显式锚全查中不走推导，部分锚=锚定边+尺寸补全）。求值触发＝**拉取式**：
//!   槽1（`FUN_6f0bd240`）callers=5 直调点 [`EVAL_TRIGGERS`]，无独立每帧遍历泵；
//!   `0x6f002e00`＝失效环静态初始化桩（环头尾互为按位取反哨兵 + CRT atexit
//!   注册，E-0143 ②对 E-0140「遍历方候选」的勘误），非遍历方。
//!
//! **四锚点模板内容物（E-0143 未决② 本刀零桥直读收口）**：模板为 0xc 间隔的
//! 3×dword 锚 id 组——`0x6f95cb90`={0,3,6}（cef0→c1，X 左列锚定边）、
//! `0x6f95cb9c`={0,1,2}（bdaa0→c2，Y 首行锚定边）、`0x6f95cba8`={2,5,8}
//! （d6d0→c3，X 右列锚定边）、`0x6f95cbb4`={6,7,8}（bc840→c0，Y 末行锚定边）；
//! 与九宫列/行分组、瀑布分量映射互证自洽。模板紧邻 CLayoutFrame vtable 之前
//! 另有两组同形模板（0x6f95cb78={1,4,7} 中列、0x6f95cb84={3,4,5} 中行，
//! 推测为未证新锚五体中正交轴合成体所消费——消费方归属未证，仅记录）。
//!
//! **未证不实现**（沿留未决，见 e0140/e0143 收口注记）：
//! - 新锚五体 `FUN_6f0bcd10/bcd80/bc9c0/bca40/bda10` 内部算术（E-0143 未决①）：
//!   显式锚查找到值的求值按九宫原语组合转录、对侧合成按调用形状 ±尺寸 的
//!   最小闭合式转录并显式标注；模板查找的扫描序（多命中取哪个）未证——按
//!   声明序首个命中建模；
//! - 锚对象 +8 id 的 SetPoint from/to 写方归属（E-0140 未决⑤）：按九宫用途
//!   （id 选择**相对帧**矩形九宫格分量）闭合为 SetPoint anchorTo 槽；
//! - +0x58/+0x5c 构造初值（尺寸缺省）：因子未提供时推导路径按不可求值（哨兵）
//!   处理，显式锚路径不受影响；
//! - vt+0x20 非基线实现（哪类帧覆写为真，E-0140 未决④）：仅转录基线实现与
//!   已证变换算术；
//! - c0..c3 端点语义的渲染坐标轴命名（E-0140 未决⑥）：本层按分量号命名。

use crate::fdf::tree::LayoutInputs;

// ─────────────────────────
// 活档锚常量（vtable/模板/哨兵/失效环）
// ─────────────────────────

/// CFramePointRelative vtable VA（RTTI 链定位，E-0140 零桥）。
pub const POINTREL_VTABLE_VA: u32 = 0x6f95_d470;
/// CFramePointRelative 四槽槽值（E-0140 ①：槽0 析构下转 CFramePoint 基、
/// 槽1 X 求值、槽2 Y 求值、槽3 相对帧指针 getter）。
pub const POINTREL_VTABLE: [u32; 4] = [0x6f0c_a580, 0x6f0c_a6d0, 0x6f0c_a7d0, 0x6f0c_a620];

/// CLayoutFrame vtable VA（RTTI 链定位，E-0140 零桥）。
pub const LAYOUTFRAME_VTABLE_VA: u32 = 0x6f95_cb54;
/// CLayoutFrame 九槽槽值（E-0140 ②：槽0 矩形提交+位掩码失效分发、槽1 求值
/// 编排、槽2 析构、槽3 矩形提交 setter、槽4 矩形 getter、槽5 尺度 setter、
/// 槽6/7 宽/高 getter、槽8 Y 基线门基线实现恒 0）。
pub const LAYOUTFRAME_VTABLE: [u32; 9] = [
    0x6f0b_d310,
    0x6f0b_d240,
    0x6f0b_c7a0,
    0x6f0b_d920,
    0x6f0b_ce10,
    0x6f0b_d7e0,
    0x6f0b_ce40,
    0x6f0b_cdf0,
    0x6f0b_9740,
];

/// 四锚点模板 VA（E-0143 ①模板实参 + 未决② 内容物收口；序=[C1,C2,C3,C0]）。
pub const EDGE_TEMPLATE_VAS: [u32; 4] = [0x6f95_cb90, 0x6f95_cb9c, 0x6f95_cba8, 0x6f95_cbb4];
/// 四锚点模板内容物（0xc 间隔 3×dword 锚 id 组；序=[C1,C2,C3,C0]，与
/// [`EDGE_TEMPLATE_VAS`] 一一对应）。c1={0,3,6} 左列、c2={0,1,2} 首行、
/// c3={2,5,8} 右列、c0={6,7,8} 末行。
pub const EDGE_TEMPLATE_IDS: [[u32; 3]; 4] = [[0, 3, 6], [0, 1, 2], [2, 5, 8], [6, 7, 8]];

/// 求值失败哨兵 VA（`DAT_6fbba120`，E-0140 四处一致）。**活档复核（本刀）**：
/// 该 VA 落 .data 虚拟尾（RVA 0xbba120 超出 .data raw 区 0x5f000）＝运行时
/// 初始化槽，冻结像内无文件字节，证据库亦无值记录——**原哨兵数值未证**
/// （沿留未决，见 e0140 收口注记）。
pub const SENTINEL_VA: u32 = 0x6fbba120;
/// 求值失败哨兵的**移植取值**（自选可区别失败值 −∞，不冒充原版数值——
/// 原值为运行时初始化的 float，见 [`SENTINEL_VA`]）。语义面同构：求值
/// 失败/重入环/瀑布任一分量命中 → 失败标记，float 等值比较消费，哨兵值
/// 本身不参与算术。
pub const SENTINEL: f32 = f32::NEG_INFINITY;

/// 矩形提交 ε 比较阈（`FUN_6f0bd310`/`FUN_6f0bd7e0` 常数 2.3841858e-07＝2^-22；
/// E-0140 记「FLT_EPSILON」系原档措辞）。
pub const RECT_EPS: f32 = 2.384_185_8e-7;

// 对象字段偏移（E-0140 ①②③槽体反推布局）。
/// 锚点计数（装配体清锚点遍历 `this+4`，E-0140 ③）。
pub const OFF_ANCHOR_COUNT: u32 = 0x4;
/// 锚点数组首（..+0x28 跨 0x20=8 槽为跨度推断，槽数未证=E-0140 未决⑤）。
pub const OFF_ANCHOR_ARRAY: u32 = 0x8;
/// 四分量重入卫兵位标志（E-0143 ①：bit0=cef0/bit1=bdaa0/bit2=d6d0/bit3=bc840）。
pub const OFF_GUARD_BITS: u32 = 0x2c;
/// FRAMENODE 链对（+0x3c/+0x40；失效分发遍历头在 +0x40，E-0140 ②③）。
pub const OFF_FRAMENODE_HEAD: u32 = 0x40;
/// 当前矩形四分量首（c0/c1/c2/c3 → +0x44/+0x48/+0x4c/+0x50，E-0140 ②）。
pub const OFF_RECT: u32 = 0x44;
/// 布局有效标志（0=待重算；槽4 无效不上报、槽3 置 1，E-0140 ②）。
pub const OFF_VALID: u32 = 0x54;
/// 宽因子（槽6 `FUN_6f0bce40`＝scale×+0x58；构造初值未证）。
pub const OFF_WIDTH_FACTOR: u32 = 0x58;
/// 高因子（槽7 `FUN_6f0bcdf0`＝scale×+0x5c；构造初值未证）。
pub const OFF_HEIGHT_FACTOR: u32 = 0x5c;
/// 尺度（槽5 setter ε 内变化才失效+插环，E-0140 ②）。
pub const OFF_SCALE: u32 = 0x60;
/// 额外通知门（槽3 提交后 ≠0 时 `FUN_6f0bc8d0(1)`，体未证=E-0140 未决③）。
pub const OFF_NOTIFY_GATE: u32 = 0x64;

/// 槽0 失效分发：分量变位掩码（序=[c0,c1,c2,c3]；E-0140 ②「{0x3 变/0x5/0xa/0xc}」
/// 按 `FUN_6f0bd310` 逐分量对齐：param[0]→0xc、param[1]→0x5、param[2]→0x3、
/// param[3]→0xa）。
pub const MASK_COMPONENT_CHANGE: [u32; 4] = [0xc, 0x5, 0x3, 0xa];
/// 槽0 失效分发：X 跨度（c3−c1）变位（原档标签「0x10 高变」——跨度↔宽高
/// 命名待渲染轴核对，E-0140 未决⑥）。
pub const MASK_SPAN_CHANGE_X: u32 = 0x10;
/// 槽0 失效分发：Y 跨度（c2−c0）变位（原档标签「0x20 宽变」）。
pub const MASK_SPAN_CHANGE_Y: u32 = 0x20;
/// 槽0 失效分发：宽或高（跨度）为 0 时的全分量失效位（|=0xf）。
pub const MASK_ZERO_SPAN: u32 = 0xf;
/// FRAMENODE 节点关心位字段偏移（`FUN_6f0bd310` 遍历 node+0x10 & 掩码）。
pub const FRAMENODE_FLAGS_OFF: u32 = 0x10;
/// FRAMENODE 链后继字段偏移（`FUN_6f0bd310` 遍历 node+8；头=帧 +0x40）。
pub const FRAMENODE_NEXT_OFF: u32 = 0x8;
/// 装配体 FRAMENODE 注册初始关心位（`FUN_6f0bd520(this,0xf)`，E-0140 ③）。
pub const FRAMENODE_INITIAL_CARE: u32 = 0xf;

/// 失效环头 VA（`PTR_LOOP_6fb6641c`；插环体 `FUN_6f0bd630` 头插，E-0140 ③）。
pub const LOOP_HEAD_VA: u32 = 0x6fb6_641c;
/// 失效环尾指针槽 VA（初始化桩写入 ~环头 哨兵，E-0143 ②）。
pub const LOOP_TAIL_VA: u32 = 0x6fb6_6420;
/// 插环体变基（`DAT_6fb66418 + ecx`，E-0140 ③）。
pub const LOOP_BASE_DAT_VA: u32 = 0x6fb6_6418;
/// 失效环静态初始化桩 VA（E-0143 ②勘误：**非遍历方**；环头尾互反哨兵 + CRT
/// atexit 注册；桩体 24 字节＝`mov eax,0x6fb6641c; not eax; push 0x6f943e70;
/// mov [0x6fb66420],eax; call <atexit>; pop ecx; ret`）。
pub const LOOP_INIT_STUB_VA: u32 = 0x6f00_2e00;
/// 初始化桩字节长。
pub const LOOP_INIT_STUB_LEN: usize = 24;
/// 桩内 atexit 族调用目标（`call rel32` 解码＝`0x6f77121f`）。
pub const LOOP_INIT_ATEXIT_VA: u32 = 0x6f77_121f;
/// 桩内 atexit 注册实参（指向 CRT 退出清理体 `0x6f943e70`）。
pub const LOOP_INIT_ATEXIT_ARG_VA: u32 = 0x6f94_3e70;

/// 拉取式求值触发面：槽1（`FUN_6f0bd240` 求值编排）5 个直接调用点
/// （E-0143 ③；帧族带即时求值触发，渲染/命中测试消费点先保证布局；
/// 逐体归属未证=未决③）。
pub const EVAL_TRIGGERS: [u32; 5] = [
    0x6f0a_43c0, 0x6f0a_6c70, 0x6f0a_dad0, 0x6f0b_4d70, 0x6f0b_6050,
];

// ─────────────────────────
// 锚点九宫求值原语（E-0140 ①，CFramePointRelative 槽1/槽2）
// ─────────────────────────

/// 布局矩形四分量（存储序 [c0,c1,c2,c3]＝帧 +0x44/+0x48/+0x4c/+0x50；求解瀑布
/// param 下标同序）。分量↔边绑定（模板内容物+九宫分组对合）：X 对 {c1,c3}
/// （c1=左列锚定边、c3=右列锚定边）、Y 对 {c0,c2}（c0=末行锚定边、c2=首行
/// 锚定边）；渲染坐标轴命名未证（E-0140 未决⑥）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayoutRect {
    pub c: [f32; 4],
}

/// 锚点坐标求值（X，槽1 `FUN_6f0ca6d0`）。
///
/// - `relative=None`：相对帧 vt+0x10 矩形 getter 失败（含槽4 有效门 0）→ 哨兵；
/// - `gate=None`：vt+0x20 门虚调失败 → 哨兵；`Some(false)`＝基线实现（恒 0，
///   不变换）；`Some(true)`＝非 0 门（按体反编译：X 对 {c1,c3} 做 −c1 平移，
///   即以 c1 为基线；非基线实现归属未证=E-0140 未决④）；
/// - 九宫：列取 `id%3`（0/3/6 左列→offsetX×scale+c1；1/4/7 中列→
///   (c3+c1)×0.5+offsetX×scale；2/5/8 右列→offsetX×scale+c3）；id 出 0..8
///   （switch 落穿）→ 哨兵。
pub fn anchor_x(
    id: u32,
    offset_x: f32,
    scale: f32,
    relative: Option<LayoutRect>,
    gate: Option<bool>,
) -> f32 {
    let Some(r) = relative else { return SENTINEL };
    let Some(shift) = gate else { return SENTINEL };
    let (lo, hi) = if shift {
        (0.0, r.c[3] - r.c[1])
    } else {
        (r.c[1], r.c[3])
    };
    if id > 8 {
        return SENTINEL;
    }
    match id % 3 {
        0 => offset_x * scale + lo,
        1 => (hi + lo) * 0.5 + offset_x * scale,
        _ => offset_x * scale + hi,
    }
}

/// 锚点坐标求值（Y，槽2 `FUN_6f0ca7d0`）。行取 `id/3`：0/1/2 首行→
/// offsetY×scale+c2；3/4/5 中行→(c2+c0)×0.5+offsetY×scale；6/7/8 末行→
/// offsetY×scale+c0。非 0 门对 Y 对 {c0,c2} 做 −c0 平移；其余哨兵条件同
/// [`anchor_x`]。
pub fn anchor_y(
    id: u32,
    offset_y: f32,
    scale: f32,
    relative: Option<LayoutRect>,
    gate: Option<bool>,
) -> f32 {
    let Some(r) = relative else { return SENTINEL };
    let Some(shift) = gate else { return SENTINEL };
    let (lo, hi) = if shift {
        (0.0, r.c[2] - r.c[0])
    } else {
        (r.c[0], r.c[2])
    };
    if id > 8 {
        return SENTINEL;
    }
    match id / 3 {
        0 => offset_y * scale + hi,
        1 => (hi + lo) * 0.5 + offset_y * scale,
        _ => offset_y * scale + lo,
    }
}

// ─────────────────────────
// CLayoutFrame 九槽契约的纯函数面（E-0140 ②）
// ─────────────────────────

/// 槽4 矩形 getter（`FUN_6f0bce10`）：+0x54==0（无效）→ `None`（原体返 0
/// 不上报）；有效 → 拷出四分量（原体返 1）。
pub fn rect_report(valid: bool, rect: &LayoutRect) -> Option<LayoutRect> {
    valid.then_some(*rect)
}

/// 槽6/7 宽/高 getter（`FUN_6f0bce40`/`FUN_6f0bcdf0`）：scale(+0x60)×因子
/// （+0x58/+0x5c）。
pub fn extent(scale: f32, factor: f32) -> f32 {
    scale * factor
}

/// 槽5 尺度 setter（`FUN_6f0bd7e0`）的 ε 变化门：ε ≤ |new−old| 才失效+插环。
pub fn scale_changed(old: f32, new: f32) -> bool {
    RECT_EPS <= (new - old).abs()
}

/// 槽0 矩形提交的位掩码失效分发（`FUN_6f0bd310` 逐分量 ε 比较）。
///
/// 掩码位（与 [`MASK_COMPONENT_CHANGE`]/[`MASK_SPAN_CHANGE_X`]/
/// [`MASK_SPAN_CHANGE_Y`]/[`MASK_ZERO_SPAN`] 对应）：分量 c2/c1/c3/c0 变 →
/// 0x3/0x5/0xa/0xc；X 跨度（c3−c1）变 → 0x10；Y 跨度（c2−c0）变 → 0x20；
/// 旧跨度任一为 0 → |=0xf。
pub fn invalidation_mask(old: &LayoutRect, new: &LayoutRect) -> u32 {
    let old_span_y = old.c[2] - old.c[0];
    let old_span_x = old.c[3] - old.c[1];
    let mut mask = 0u32;
    if RECT_EPS <= (new.c[2] - old.c[2]).abs() {
        mask |= MASK_COMPONENT_CHANGE[2];
    }
    if RECT_EPS <= (new.c[1] - old.c[1]).abs() {
        mask |= MASK_COMPONENT_CHANGE[1];
    }
    if RECT_EPS <= (new.c[3] - old.c[3]).abs() {
        mask |= MASK_COMPONENT_CHANGE[3];
    }
    if RECT_EPS <= (new.c[0] - old.c[0]).abs() {
        mask |= MASK_COMPONENT_CHANGE[0];
    }
    if RECT_EPS <= ((new.c[2] - new.c[0]) - old_span_y).abs() {
        mask |= MASK_SPAN_CHANGE_Y;
    }
    if RECT_EPS <= ((new.c[3] - new.c[1]) - old_span_x).abs() {
        mask |= MASK_SPAN_CHANGE_X;
    }
    if old_span_x == 0.0 || old_span_y == 0.0 {
        mask |= MASK_ZERO_SPAN;
    }
    mask
}

/// 槽0 尾部 FRAMENODE 位掩码失效分发遍历（`for n=+0x40; n>0; n=*(n+8)`，
/// `node+0x10 关心位 & 掩码` 命中 → 对该子帧插失效环）：返回命中子帧下标
/// （链序）。侵入式链形状见 [`FRAMENODE_NEXT_OFF`]/[`FRAMENODE_FLAGS_OFF`]，
/// 此处以关心位序列承载链内容。
pub fn framende_hits(child_care_flags: &[u32], mask: u32) -> impl Iterator<Item = usize> + '_ {
    child_care_flags
        .iter()
        .enumerate()
        .filter(move |&(_, &care)| (care & mask) != 0)
        .map(|(i, _)| i)
}

// ─────────────────────────
// 四分量求值器（E-0143 ①，求解瀑布 `FUN_6f0bc910` 的被调四体）
// ─────────────────────────

/// 四分量键：分量/模板/卫兵位/求值体四位一体绑定。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuadEdge {
    /// c1（rect[1]）：X 左列锚定边。模板 `0x6f95cb90`={0,3,6}；卫兵 bit0；
    /// 求值体 `FUN_6f0bcef0`；无显式锚 → c3 −宽（对侧 `C3`，实参 −w）。
    C1,
    /// c2（rect[2]）：Y 首行锚定边。模板 `0x6f95cb9c`={0,1,2}；卫兵 bit1；
    /// 求值体 `FUN_6f0bdaa0`；无显式锚 → c0 +高（对侧 `C0`，实参 +h）。
    C2,
    /// c3（rect[3]）：X 右列锚定边。模板 `0x6f95cba8`={2,5,8}；卫兵 bit2；
    /// 求值体 `FUN_6f0bd6d0`；无显式锚 → c1 +宽（对侧 `C1`，实参 +w）。
    C3,
    /// c0（rect[0]）：Y 末行锚定边。模板 `0x6f95cbb4`={6,7,8}；卫兵 bit3；
    /// 求值体 `FUN_6f0bc840`；无显式锚 → c2 −高（对侧 `C2`，实参 −h）。
    C0,
}

impl QuadEdge {
    /// 显式锚查找模板（锚 id 三元组，内容物收口见 [`EDGE_TEMPLATE_IDS`]）。
    pub fn template(self) -> [u32; 3] {
        EDGE_TEMPLATE_IDS[self as usize]
    }

    /// 模板 VA。
    pub fn template_va(self) -> u32 {
        EDGE_TEMPLATE_VAS[self as usize]
    }

    /// 重入卫兵位（this+0x2c）。
    pub fn guard_bit(self) -> u32 {
        match self {
            QuadEdge::C1 => 1 << 0,
            QuadEdge::C2 => 1 << 1,
            QuadEdge::C3 => 1 << 2,
            QuadEdge::C0 => 1 << 3,
        }
    }

    /// 轴：true=X（对侧推导走槽6 宽 getter）、false=Y（槽7 高 getter）。
    pub fn is_x(self) -> bool {
        matches!(self, QuadEdge::C1 | QuadEdge::C3)
    }

    /// 对侧分量（推导对偶；X 对 {C1,C3}、Y 对 {C0,C2}）。
    pub fn opposite(self) -> QuadEdge {
        match self {
            QuadEdge::C1 => QuadEdge::C3,
            QuadEdge::C2 => QuadEdge::C0,
            QuadEdge::C3 => QuadEdge::C1,
            QuadEdge::C0 => QuadEdge::C2,
        }
    }

    /// 无显式锚时的对侧合成符号（求值体实参形状：cef0=−w、d6d0=+w、
    /// bdaa0=+h、bc840=−h；合成内部算术未证=E-0143 未决①，取最小闭合式）。
    pub fn derive_sign(self) -> f32 {
        match self {
            QuadEdge::C1 | QuadEdge::C0 => -1.0,
            QuadEdge::C3 | QuadEdge::C2 => 1.0,
        }
    }
}

/// 显式锚点（CFramePointRelative 转录模型：{+8 锚位 id, +0xc/+0x10 偏移,
/// +4 相对帧}）。`anchor` 为**相对帧**九宫格锚位（id 选择相对矩形分量——按
/// 九宫用途闭合为 SetPoint anchorTo 槽，写方未证=E-0140 未决⑤）；
/// `relative`＝相对帧槽4 矩形 getter 结果（`None`=无效/失败→该锚求值=哨兵）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnchorBinding {
    pub anchor: u32,
    pub offset: [f32; 2],
    pub relative: Option<LayoutRect>,
}

/// 四分量求值输入（最小充分模型）：显式锚点表 + 宽高因子（+0x58/+0x5c，
/// 构造初值未证故 `Option`——`None` 时该轴推导不可求值）+ 尺度（+0x60）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuadEval {
    pub anchors: Vec<AnchorBinding>,
    pub width_factor: Option<f32>,
    pub height_factor: Option<f32>,
    pub scale: f32,
}

impl QuadEval {
    /// 从 E-0116 定义树布局输入构造：SetPoint 序列按声明序入锚点表（锚位取
    /// anchor_to、偏移取 x/y——f64→f32，原对象 +0xc/+0x10 为 float；名字由
    /// `resolve` 解析为相对帧矩形，名字作用域解析未证（E-0116 未决），只做
    /// 字面映射）。`set_all_points` 旗标不在此层消费：声明→四角锚的施加侧
    /// 写方未证（E-0140 未决⑤），四角全查中的求值侧优先级由锚点表自身表达。
    pub fn from_layout_inputs(
        inputs: &LayoutInputs,
        scale: f32,
        resolve: impl Fn(&str) -> Option<LayoutRect>,
    ) -> Self {
        let anchors = inputs
            .points
            .iter()
            .map(|p| AnchorBinding {
                anchor: p.anchor_to as u32,
                offset: [p.x as f32, p.y as f32],
                relative: resolve(&p.name),
            })
            .collect();
        Self {
            anchors,
            width_factor: inputs.width.map(|v| v as f32),
            height_factor: inputs.height.map(|v| v as f32),
            scale,
        }
    }

    /// 求解瀑布（`FUN_6f0bc910`）：c1←cef0、c0←bc840、c3←d6d0、c2←bdaa0
    /// （调用序照录）；任一分量＝哨兵 → `None`（整体 0，保持无效待重算）。
    pub fn solve(&self) -> Option<LayoutRect> {
        let mut guard = 0u32;
        let c1 = self.eval_edge(&mut guard, QuadEdge::C1);
        if c1 == SENTINEL {
            return None;
        }
        let c0 = self.eval_edge(&mut guard, QuadEdge::C0);
        if c0 == SENTINEL {
            return None;
        }
        let c3 = self.eval_edge(&mut guard, QuadEdge::C3);
        if c3 == SENTINEL {
            return None;
        }
        let c2 = self.eval_edge(&mut guard, QuadEdge::C2);
        if c2 == SENTINEL {
            return None;
        }
        Some(LayoutRect { c: [c0, c1, c2, c3] })
    }

    /// 单分量求值（四体可独立调用；卫兵状态独立起算）。
    pub fn evaluate(&self, edge: QuadEdge) -> f32 {
        let mut guard = 0u32;
        self.eval_edge(&mut guard, edge)
    }

    /// 四分量求值器单体转录（`FUN_6f0bcef0`/`bc840`/`bd6d0`/`bdaa0` 同构）：
    /// ① 重入卫兵——已置位返哨兵，置位进入；② 显式锚查找（模板 id 组命中
    /// 即用，按九宫原语求值；求值失败=哨兵，与未中同形走推导）；③ 无显式锚
    /// →对侧±尺寸推导（槽6/7 getter；对侧=哨兵〔含对侧再入本分量=布局环〕
    /// 则哨兵）；④ 清位返回。
    fn eval_edge(&self, guard: &mut u32, edge: QuadEdge) -> f32 {
        let bit = edge.guard_bit();
        if (*guard & bit) != 0 {
            return SENTINEL;
        }
        *guard |= bit;
        let mut value = self.explicit_anchor(edge);
        if value == SENTINEL {
            let factor = if edge.is_x() {
                self.width_factor
            } else {
                self.height_factor
            };
            // 因子未提供（+0x58/+0x5c 构造初值未证）＝该轴推导不可求值。
            let Some(factor) = factor else {
                *guard &= !bit;
                return SENTINEL;
            };
            let size = extent(self.scale, factor);
            let opposite = self.eval_edge(guard, edge.opposite());
            value = if opposite == SENTINEL {
                SENTINEL
            } else {
                opposite + edge.derive_sign() * size
            };
        }
        *guard &= !bit;
        value
    }

    /// 显式锚查找（`FUN_6f0bcd10`/`FUN_6f0bcd80` 契约面：`(&模板,3)` 按模板
    /// id 组在锚点数组中查显式锚点值）。扫描序未证——按声明序首个命中建模
    /// （E-0143 未决①沿留）；求值：X 分量走 [`anchor_x`]、Y 分量走
    /// [`anchor_y`]，门=基线实现（槽8 恒 0，`Some(false)`），scale 传帧自身
    /// +0x60（传值方在未取证五体内，最小闭合选择）。
    fn explicit_anchor(&self, edge: QuadEdge) -> f32 {
        for a in &self.anchors {
            if edge.template().contains(&a.anchor) {
                return if edge.is_x() {
                    anchor_x(
                        a.anchor,
                        a.offset[0],
                        self.scale,
                        a.relative,
                        Some(false),
                    )
                } else {
                    anchor_y(
                        a.anchor,
                        a.offset[1],
                        self.scale,
                        a.relative,
                        Some(false),
                    )
                };
            }
        }
        SENTINEL
    }
}
