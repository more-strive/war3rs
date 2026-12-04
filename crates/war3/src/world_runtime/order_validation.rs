//! 订单验证层（E-0261 事实A/R-A/R-B 消费；W2 写码班线C，2026-11-17，纯消费
//! 零新取证）。
//!
//! 运动带 0x6f11 存在与步进链（`unit_orders`，E-0250 事实H/L/M）**平行**的
//! 订单验证层四站族（E-0261 定谳总纲）——原版移动=直线走+到不了点则吸附最近
//! 可走点，**非路径规划**：
//!
//! 1. **线扫验证体** `FUN_6f115480`（&起点,&终点,距离）：步长初值
//!    `DAT_6fbb81d8`，累积推进+格界跨越判定，跨越站按模式全局
//!    `DAT_6fbc5fe8` 四值开关派发探针；任一探针返 0→返 0，全程通过→1
//!    （唯一 caller=`FUN_6f114340`）；
//! 2. **航点链验证体** `FUN_6f114340`（this=验证组件）：段数 `[comp+0x74]−1`
//!    起逐段**降序**验证（航点 `[comp+0x40]+i*8−8`，stride 8={x,y} f32 对），
//!    任一段返 0→返该段号，全通→0（唯一 caller=`FUN_6f1125b0`）；
//! 3. **航点链截断器** `FUN_6f1125b0`：验证结果写回 `[comp+0x74]`，输出
//!    `[comp+0x40]+result*8` 处航点（**无 −8 偏移**）；
//! 4. **环形最近可走点回退核** `FUN_6f0f6940`：目标格先查→环外扩迭代
//!    （每轮 q0−1/q1−1/半径对+1、预算 `param_6` 递减，耗尽=恢复查询旗→返 0
//!    放弃站），按 `param_3` 四向环扫体取首个通过格；输出两形：
//!    `param_9==0`→`DAT_6fb593ec` 偏移常量对合成（贴墙近似点形）/
//!    `≠0`→环上格点；
//! 5. **单点重验证** `FUN_6f11c7d0`：模式阈链←`[comp+0x90]`，现位读链同源
//!    E-0250 事实B（`FUN_6f10d790`/`FUN_6f03ebf0`），目标探针返 0→回退核
//!    （输出形 0=贴墙偏移）命中→`FUN_6f03f640(&现位,1)` 写吸附位；返 0→
//!    无动作。
//!
//! **A\*/图搜索体=未见（调用面穷尽级负结论，E-0261）**——本模块只落已证
//! 四站行为，零搜索体；寻路主算法登记见
//! [`crate::world_runtime::pathing::PATHFINDING_MAIN_ALGORITHM`]。
//!
//! 模型承载位（登记，不冒充位级）：
//! - **N2** 线扫累积算术逐指令（软浮点原语 ABI 内联形，Ghidra x87 渲染丢失
//!   终止比较）——模型以归一化方向 f32 步进承载，终点轮数=ceil(距离/步长)；
//!   测试只用整除轴对齐用例（任何合理舍入同跨越序）；
//! - 跨越站的格换算=E-0250 事实D `FUN_6f7231a0` 映射（模型选择，扫描内层
//!   换算体独立直证边未铺）；
//! - 跨越站方向位取「前累积点→新累积点」（`FUN_6f114090` 实参对=Ghidra
//!   隐匿 ECX/EDX，来源对未逐句）；
//! - 跨度壳 `FUN_6f0f53d0`/`FUN_6f0f5540` 内部枚举序（E-0250 查询壳语义沿
//!   `pathing` 面=升序 count 格）；
//! - 环扫 q 四元组={格列−k, 格行−k, 半径对}（`FUN_6f041c60` 四输出初值
//!   渲染歧义，半径对自 0 起模型承载）；回退命中输出槽=伪码 local_28/24
//!   渲染歧义位，按登记契约取「环上格点」（命中探针格）；
//! - `FUN_6f11c7d0` 目标形四元组的界两域=显式供给（Ghidra soft-float 洗写）；
//! - BSS 运行期值（`DAT_6fbb81d8` 步长/`DAT_6fb593f0`·`6fbb81d8`·
//!   `6fb59418` 阈链/`DAT_6fb593ec` 贴墙偏移对）零镜像警示沿用 E-0240
//!   口径=显式供给不入常量（N8）。
//!
//! 沿留（E-0261 N1..N9）：航点数组写方（N1）/collision 槽 +0x3f8 运行期读方
//! （N3）/验证层入口全集 `FUN_6f112230` 再上游（N5）/12 槽阵恒等（N7）均不在
//! 本面；`FUN_6f11b410` 延迟条目表与 `FUN_6f11b5d0` 链式重验证=结构锚登记，
//! 行为体未逐句不落码。

use crate::world_runtime::pathing::{WalkabilityGrid, WalkabilityOutcome};

// ── 子模块注记：探针面、链验证族与回退/重验证族各自成文件；VA 锚与组件域留根 ──
mod fallback;
mod probe;
mod validate;

pub use fallback::*;
pub use probe::*;
pub use validate::*;
// ===== VA/常量锚（E-0261 raw 钉值；只锚证据面） =====

/// 线扫验证体（R-B1）。
pub const FUN_LINE_SCAN: u32 = 0x6f11_5480;
/// 航点链验证体（R-B2）。
pub const FUN_WAYPOINT_CHAIN_VALIDATE: u32 = 0x6f11_4340;
/// 航点链截断器（R-B3）。
pub const FUN_WAYPOINT_TRUNCATE: u32 = 0x6f11_25b0;
/// 环形最近可走点回退核（R-B4）。
pub const FUN_RING_FALLBACK: u32 = 0x6f0f_6940;
/// 单点重验证（R-B5）。
pub const FUN_REVALIDATE_SINGLE: u32 = 0x6f11_c7d0;
/// 链式重验证（R-B5；查询点自 [组件+0xa8]+0x9c 单位回链）。
pub const FUN_REVALIDATE_CHAIN: u32 = 0x6f11_b5d0;
/// 探针派发壳（置点 `[mgr+0xa4]`+四模式派发；R-A）。
pub const FUN_PROBE_DISPATCH: u32 = 0x6f0f_5a10;
/// 方向位体（8=−x/2=+x/4=+y/1=−y；R-B1）。
pub const FUN_DIRECTION_BITS: u32 = 0x6f11_4090;
/// 探针臂 1（`FUN_6f0f5d90`；2 格跨度族）。
pub const FUN_PROBE_ARM_1: u32 = 0x6f0f_5d90;
/// 探针臂 2（`FUN_6f0f60d0`；3 格跨度族）。
pub const FUN_PROBE_ARM_2: u32 = 0x6f0f_60d0;
/// 探针臂 3（`FUN_6f0f6420`；4 格跨度族）。
pub const FUN_PROBE_ARM_3: u32 = 0x6f0f_6420;
/// 方向多格探针（模式 0 臂；体未 dump=ArmUnproven 承载）。
pub const FUN_PROBE_ARM_0: u32 = 0x6f0f_5ba0;
/// 块探针（方向位 0/default 臂；`FUN_6f0f5340`）。
pub const FUN_BLOCK_PROBE: u32 = 0x6f0f_5340;
/// 横程全通查壳（E-0250 面；`pathing::query_span_horizontal` 承载）。
pub const FUN_SPAN_HORIZONTAL: u32 = 0x6f0f_53d0;
/// 纵程全通查壳（E-0250 面；`pathing::query_span_vertical` 承载）。
pub const FUN_SPAN_VERTICAL: u32 = 0x6f0f_5540;
/// 模式全局 `DAT_6fbc5fe8`（四值开关；写站 6 处全在验证簇，E-0261 事实A1）。
pub const DAT_QUERY_MODE_GLOBAL: u32 = 0x6fbc_5fe8;
/// 步长全局 `DAT_6fbb81d8`（BSS；N8=显式供给）。
pub const DAT_STEP_LENGTH: u32 = 0x6fbb_81d8;
/// 贴墙偏移常量对 `DAT_6fb593ec`（BSS；N8=显式供给）。
pub const DAT_WALL_OFFSET_PAIR: u32 = 0x6fb5_93ec;
/// 可走性管理器查询旗槽 [mgr+0xd4]（E-0250 事实E 同槽互证）。
pub const MGR_QUERY_FLAG_SLOT: u32 = 0xd4;
/// 可走性管理器查询点槽 [mgr+0xa4]（置点站）。
pub const MGR_QUERY_POINT_SLOT: u32 = 0xa4;

/// 验证层组件域（E-0261 事实A2：`FUN_6f114340` this 形；字段名=偏移）。
///
/// 与 `unit_orders::MovementComponent`（E-0250 施加域候选字段）**恒等未证**
/// ——两对象并存分立建模（E-0250 沿留⑩候选级 vs E-0261 +0x40/+0x74 定谳），
/// 不合并（若同体则 E-0250 +0x40/44「现位镜像」读法候选让位，登记未决）。
#[derive(Debug, Clone, PartialEq)]
pub struct WaypointChainComponent {
    /// +0x40 航点数组（stride 8={x,y} f32 对）。
    pub waypoints: Vec<[f32; 2]>,
    /// +0x74 段数（截断器写回面）。
    pub segment_count: u32,
    /// +0x9c 查询点域（`[mgr+0xa4]` 写源）。
    pub query_point_slot: [f32; 2],
    /// +0x90 模式阈链源（单点重验证模式输入）。
    pub mode_source: f32,
    // +0xa0 引用计数对象/+0xa8 单位回链=宿主域句柄（模型不承载；守卫语义
    // 已证=进站 ++/出站 --，E-0261 事实A2）。
}

impl WaypointChainComponent {
    /// 构造（航点数组与段数一致性=调用方契约，与引擎 `[comp+0x74]` 同源）。
    pub fn new(waypoints: Vec<[f32; 2]>, query_point_slot: [f32; 2], mode_source: f32) -> Self {
        let segment_count = waypoints.len() as u32;
        Self {
            waypoints,
            segment_count,
            query_point_slot,
            mode_source,
        }
    }
}

#[cfg(test)]
mod tests;
