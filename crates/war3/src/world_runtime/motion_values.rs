//! 运动域运行期 cell 的静态初值与常量锚（E-0250 增补四事实U／事实Y.8；落码
//! 契约 C1／C2 消费；2026-11-26 B2 写码窗，纯消费零新取证）。
//!
//! 七个 cell 都在 .data raw 数据之后（加载时清零），**每个 cell 恰有一处写站＝
//! .text 开头的静态初始化器 thunk**，同被函数指针表 [0x6f94eb54,0x6f950a94)
//! （2000 项，首项 NULL）收录，由 `MSVCR120!_initterm` 在 DLL_PROCESS_ATTACH 时
//! 逐项调用（启动链：PE 入口 0x6f77190a→0x6f77192d〔reason 1/2 支〕→
//! 0x6f771713〔仅 reason==1 继续；`[0x6fbfa62c]==0` 首次初始化〕→
//! 0x6f7718b4 `_initterm(0x6f94eb54,0x6f950a94)`）。全镜像出现点逐一定界后
//! 直接写站七 cell 合计 0——除 thunk 外无其他写方（分流范围与未闭见
//! e0250.md 增补四事实U）。
//!
//! 运行期值一概未读：下表位型＝DLL_PROCESS_ATTACH 时初始化器写入的静态推导值
//! （前提＝进程正常走 CRT 启动）。依据＝判读摘要
//! `evidence/summaries/e0250e-cells-dispatch.txt` 一节与机器产物
//! `e0250e-cells-scan.txt`；asm 为权威。

use super::softfloat::{int_to_f32, soft_div};

// ===== C1 cell 写站 thunk 与静态初值位型 =====

/// DAT_6fbb81d4 零元 cell 的初始化器 thunk（`xor edx,edx`；指针槽 0x6f94ebc8）。
pub const THUNK_ZERO_CELL: u32 = 0x6f00_1a30;
/// DAT_6fbb81d8 夹取减数 cell 的初始化器 thunk（`mov edx,1`；指针槽 0x6f94ebcc）。
pub const THUNK_CAP_SUBTRAHEND: u32 = 0x6f00_1b30;
/// DAT_6fbb8238 地图域余量 cell 的初始化器 thunk（`mov edx,0x20`；指针槽 0x6f94ec2c）。
pub const THUNK_MAP_MARGIN: u32 = 0x6f00_1c20;
/// DAT_6fbb8240 *p4 cell 的初始化器 thunk（`mov edx,0x3c`；指针槽 0x6f94ec34）。
pub const THUNK_P4: u32 = 0x6f00_1cc0;
/// DAT_6fbb82d4 泵步长 cell 的初始化器 thunk（`mov edx,0x12b`；指针槽 0x6f94eca8）。
pub const THUNK_QUANTUM: u32 = 0x6f00_1e20;
/// DAT_6fbc6a48 步进门 2 乘子的初始化器 thunk（软除(Float(1),Float(100))；指针槽 0x6f94ef68）。
pub const THUNK_STEP_GATE: u32 = 0x6f00_4650;
/// DAT_6fbc6a4c 尾乘窗 cell 的初始化器 thunk（`mov edx,0xfffffffc`；指针槽 0x6f94ef6c）。
pub const THUNK_TAIL_WINDOW: u32 = 0x6f00_4690;

/// 零元 cell 静态初值位型（Float(0)）。
pub const CELL_ZERO_CELL_BITS: u32 = 0x0000_0000;
/// 步进门 2 乘子静态初值位型（软除(1,100)＝mul(1,rcp(100))）——**≠ IEEE 0.01f
/// （0x3C23D70A），高 1 ulp**；常量窗另收 IEEE 0.01f（0x6fb5939c），二者并存。
pub const CELL_STEP_GATE_BITS: u32 = 0x3c23_d70b;
/// 尾乘窗静态初值位型（Float(−4)）。
pub const CELL_TAIL_WINDOW_BITS: u32 = 0xc080_0000;
/// 夹取减数静态初值位型（Float(1)；与 E-0269 增补段补记四的值级推断 1.0f
/// 对合——写站自此直证）。
pub const CELL_CAP_SUBTRAHEND_BITS: u32 = 0x3f80_0000;
/// 泵步长静态初值位型（Float(299)）。
pub const CELL_QUANTUM_BITS: u32 = 0x4395_8000;
/// 地图域余量静态初值位型（Float(32)）。
pub const CELL_MAP_MARGIN_BITS: u32 = 0x4200_0000;
/// *p4 静态初值位型（Float(60)）。
pub const CELL_P4_BITS: u32 = 0x4270_0000;

/// 初始化器函数指针表区间（`_initterm(0x6f94eb54,0x6f950a94)`；2000 项）。
pub const INIT_TERM_TABLE_BEGIN: u32 = 0x6f94_eb54;
/// 初始化器函数指针表区间尾（exclusive）。
pub const INIT_TERM_TABLE_END: u32 = 0x6f95_0a94;

/// 七 thunk 在初始化器表内的指针槽（表项地址；事实U 表「指针槽」列）。
pub const INIT_SLOTS: [u32; 7] = [
    0x6f94_ebc8, // 零元（表内序号 29）
    0x6f94_ebcc, // 夹取减数（30）
    0x6f94_ec2c, // 地图域余量（54）
    0x6f94_ec34, // *p4（56——机器产物「含 1944 项」；判读表记 55=勘正候选）
    0x6f94_eca8, // 泵步长（85）
    0x6f94_ef68, // 步进门 2 乘子（261）
    0x6f94_ef6c, // 尾乘窗（262）
];
/// 上表七 thunk 地址（与 [`INIT_SLOTS`] 一一对应）。
pub const INIT_THUNKS: [u32; 7] = [
    THUNK_ZERO_CELL,
    THUNK_CAP_SUBTRAHEND,
    THUNK_MAP_MARGIN,
    THUNK_P4,
    THUNK_QUANTUM,
    THUNK_STEP_GATE,
    THUNK_TAIL_WINDOW,
];

/// Float(int) 构造器 FUN_6f053b90（`softfloat::int_to_f32` 同源转录）——
/// 六个整数 cell 的 thunk 被调体（dst=ECX=cell、v=EDX 有符号；上表整数均
/// ≤2²⁴，转换精确）。
pub fn thunk_float(v: i32) -> f32 {
    int_to_f32(v)
}

/// 步进门 2 乘子 thunk 体（0x6f004650）：`[ebp−8]=Float(1)`、`[ebp−4]=Float(100)`，
/// `FUN_6f052af0`（ECX=cell、EDX=&[ebp−8]、栈参=&[ebp−4]）——`soft_div`
/// （`*a==*b`→1.0f；否则 `mul(a, rcp(b))`）。
pub fn thunk_step_gate() -> f32 {
    soft_div(thunk_float(1), thunk_float(100))
}

// ===== C2 常量勘正（常量窗 0x6fb59390／0x6fb59440 起，按节映射直读） =====

/// DAT_6fb59394 外插 flush 阈／重臂下限（位型 ≈1e-4）。
pub const FLUSH_EPS_BITS: u32 = 0x38d1_b717;
/// DAT_6fb59398 吸附阈（位型＝0.00100000005；旧记 9.7656e-4＝勘正候选 2）。
pub const SNAP_EPS_BITS: u32 = 0x3a83_126f;
/// DAT_6fb5939c IEEE 0.01f（常量窗同值参照；步进门乘子另由软除得出，见上）。
pub const IEEE_0_01F_BITS: u32 = 0x3c23_d70a;
/// DAT_6fb59468 ce30 冲零阈（位型＝2.00000002e-07）。
pub const CE30_FLUSH_EPS_BITS: u32 = 0x3456_bf95;
/// DAT_6fb59470 walker 冲零容差（位型＝8.00000009e-07；旧记 ≈2.133e-6＝勘正候选 1）。
pub const WALKER_TOL_BITS: u32 = 0x3556_bf95;
/// DAT_6fb59478 FLT_MAX（速度装位三连实参）。
pub const FLT_MAX_CELL_BITS: u32 = 0x7f7f_ffff;
