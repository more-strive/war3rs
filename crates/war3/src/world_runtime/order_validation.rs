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

// ===== 探针面（FUN_6f0f5a10 派发壳+三臂+块探针；R-A/R-B1） =====

/// 探针结局（四态；引擎返 0/1 两值，链未定与未证臂=模型显式扩态）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbeOutcome {
    /// 探针返 1（全通过）。
    Pass,
    /// 探针返 0（阻挡/域外）。
    Blocked,
    /// 格项低 24 位链 id——连通域标注层运行期构造面，模型不解析
    /// （`pathing::WalkabilityOutcome::RegionChain` 透传）。
    Undetermined,
    /// 模式 0 臂 `FUN_6f0f5ba0` 体未 dump——结构化未证，不返伪布尔。
    ArmUnproven,
}

/// 探针后端（`FUN_6f0f5a10` 派发面模型：模式+方向位→格探针）。
///
/// 派发序（两体字面）：模式 0→`FUN_6f0f5ba0`（未证臂）；1/2/3→对应臂；
/// 其余→返 0（`FUN_6f115480` default 与 `FUN_6f0f5a10` default 同形）。
/// 点形（环扫体/重验证经 5a10）方向位恒 0→臂内 default=块探针；
/// 线扫形传方向位真值→臂内方向跨度组合。
pub trait ProbeBackend {
    fn probe(&mut self, mode: u16, direction_bits: u32, cell: (i64, i64)) -> ProbeOutcome;
}

/// 方向位（`FUN_6f114090` 逐值转录：ECX=&from、EDX=&to）。
///
/// `to.x < from.x`→8（−x）/`from.x < to.x`→2（+x）；
/// `from.y <= to.y`：`from.y < to.y`→|4（+y）返；否则 |1（−y）返。
pub fn direction_bits(from: &[f32; 2], to: &[f32; 2]) -> u32 {
    let mut bits = 0u32;
    if to[0] < from[0] {
        bits = 8;
    } else if from[0] < to[0] {
        bits = 2;
    }
    if from[1] <= to[1] {
        if from[1] < to[1] {
            bits |= 4;
        }
        return bits;
    }
    bits | 1
}

/// 模式阈链（`FUN_6f0f6940`/`FUN_6f11c7d0` 同构逐值）：
/// `v < t0`→0；`< t1`→1；`< t2`→2；否则 3。阈值=BSS 显式供给（N8）。
pub fn query_mode_from_threshold(value: f32, t0: f32, t1: f32, t2: f32) -> u16 {
    if t0 <= value {
        if t1 <= value {
            // 3 − (v < t2)：v<t2→2、v≥t2→3。
            if value < t2 {
                2
            } else {
                3
            }
        } else {
            1
        }
    } else {
        0
    }
}

/// `WalkabilityGrid` 探针后端（跨度/块原语=显式供给格面）。
///
/// 跨度壳枚举序=升序 count 格（`pathing` E-0250 面承载；壳内逐向枚举
/// 未逐句=模型承载位）。域外格=阻挡（引擎域外 0 形；
/// `pathing::query_ring8` 同口径先例）。
pub struct WalkabilityProbe<'g> {
    grid: &'g WalkabilityGrid,
    query_mask: u32,
}

impl<'g> WalkabilityProbe<'g> {
    pub fn new(grid: &'g WalkabilityGrid, query_mask: u32) -> Self {
        Self { grid, query_mask }
    }

    /// 单格布尔（域外=Blocked；链=Undetermined）。
    fn cell_pass(&self, col: i64, row: i64) -> ProbeOutcome {
        if col < 0 || row < 0 || col >= self.grid.width as i64 || row >= self.grid.height as i64 {
            return ProbeOutcome::Blocked;
        }
        match self
            .grid
            .query_point(col as u32, row as u32, self.query_mask)
        {
            Some(WalkabilityOutcome::Free) => ProbeOutcome::Pass,
            Some(WalkabilityOutcome::Blocked) => ProbeOutcome::Blocked,
            Some(WalkabilityOutcome::RegionChain { .. }) => ProbeOutcome::Undetermined,
            None => ProbeOutcome::Blocked,
        }
    }

    /// `FUN_6f0f53d0` 模型：横程 count 格（row=y，cols x..x+count−1）。
    fn span_h(&self, x: i64, y: i64, count: i64) -> ProbeOutcome {
        self.fold_span((0..count).map(|i| (x + i, y)))
    }

    /// `FUN_6f0f5540` 模型：纵程 count 格（col=x，rows y..y+count−1）。
    fn span_v(&self, x: i64, y: i64, count: i64) -> ProbeOutcome {
        self.fold_span((0..count).map(|i| (x, y + i)))
    }

    /// `FUN_6f0f5340` 模型：块探针（x..x+cx−1 × y..y+cy−1 全通）。
    fn block(&self, x: i64, y: i64, cx: i64, cy: i64) -> ProbeOutcome {
        self.fold_span((0..cy).flat_map(|r| (0..cx).map(move |c| (x + c, y + r))))
    }

    fn fold_span(&self, cells: impl Iterator<Item = (i64, i64)>) -> ProbeOutcome {
        let mut undetermined = false;
        for (c, r) in cells {
            match self.cell_pass(c, r) {
                ProbeOutcome::Pass => {}
                ProbeOutcome::Blocked => return ProbeOutcome::Blocked,
                ProbeOutcome::Undetermined => undetermined = true,
                ProbeOutcome::ArmUnproven => unreachable!("cell_pass 不产 ArmUnproven"),
            }
        }
        if undetermined {
            ProbeOutcome::Undetermined
        } else {
            ProbeOutcome::Pass
        }
    }

    /// 臂 1（`FUN_6f0f5d90` 逐值；2 格跨度族）。
    fn arm_1(&self, x: i64, y: i64, d: u32) -> ProbeOutcome {
        match d {
            1 => self.span_v(x - 1, y - 1, 2),
            2 => self.span_h(x, y - 1, 2),
            3 => {
                if self.span_v(x - 2, y - 1, 3) == ProbeOutcome::Blocked {
                    ProbeOutcome::Blocked
                } else {
                    self.span_h(x, y, 2)
                }
            }
            4 => self.span_v(x - 1, y, 2),
            6 => {
                if self.span_v(x - 2, y, 3) == ProbeOutcome::Blocked {
                    ProbeOutcome::Blocked
                } else {
                    self.span_h(x, y - 2, 2)
                }
            }
            8 => self.span_h(x - 1, y - 1, 2),
            9 => {
                if self.span_v(x - 1, y - 1, 3) == ProbeOutcome::Blocked {
                    ProbeOutcome::Blocked
                } else {
                    self.span_h(x - 1, y, 2)
                }
            }
            0xc => {
                if self.span_v(x - 1, y, 3) == ProbeOutcome::Blocked {
                    ProbeOutcome::Blocked
                } else {
                    self.span_h(x - 1, y - 2, 2)
                }
            }
            _ => self.block(x - 1, y - 1, 2, 2),
        }
    }

    /// 臂 2（`FUN_6f0f60d0` 逐值；3 格跨度族）。
    fn arm_2(&self, x: i64, y: i64, d: u32) -> ProbeOutcome {
        match d {
            1 => self.span_v(x - 1, y - 1, 3),
            2 => self.span_h(x + 1, y - 1, 3),
            3 => {
                if self.span_v(x - 2, y - 1, 4) == ProbeOutcome::Blocked {
                    ProbeOutcome::Blocked
                } else {
                    self.span_h(x + 1, y, 3)
                }
            }
            4 => self.span_v(x - 1, y + 1, 3),
            6 => {
                if self.span_v(x - 2, y + 1, 4) == ProbeOutcome::Blocked {
                    ProbeOutcome::Blocked
                } else {
                    self.span_h(x + 1, y - 2, 3)
                }
            }
            8 => self.span_h(x - 1, y - 1, 3),
            9 => {
                if self.span_v(x - 1, y - 1, 4) == ProbeOutcome::Blocked {
                    ProbeOutcome::Blocked
                } else {
                    self.span_h(x - 1, y, 3)
                }
            }
            0xc => {
                if self.span_v(x - 1, y + 1, 4) == ProbeOutcome::Blocked {
                    ProbeOutcome::Blocked
                } else {
                    self.span_h(x - 1, y - 2, 3)
                }
            }
            _ => self.block(x - 1, y - 1, 3, 3),
        }
    }

    /// 臂 3（`FUN_6f0f6420` 逐值；4 格跨度族）。
    fn arm_3(&self, x: i64, y: i64, d: u32) -> ProbeOutcome {
        match d {
            1 => self.span_v(x - 2, y - 2, 4),
            2 => self.span_h(x + 1, y - 2, 4),
            3 => {
                if self.span_v(x - 3, y - 2, 5) == ProbeOutcome::Blocked {
                    ProbeOutcome::Blocked
                } else {
                    self.span_h(x + 1, y - 1, 4)
                }
            }
            4 => self.span_v(x - 2, y + 1, 4),
            6 => {
                if self.span_v(x - 3, y + 1, 5) == ProbeOutcome::Blocked {
                    ProbeOutcome::Blocked
                } else {
                    self.span_h(x + 1, y - 3, 4)
                }
            }
            8 => self.span_h(x - 2, y - 2, 4),
            9 => {
                if self.span_v(x - 2, y - 2, 5) == ProbeOutcome::Blocked {
                    ProbeOutcome::Blocked
                } else {
                    self.span_h(x - 2, y - 1, 4)
                }
            }
            0xc => {
                if self.span_v(x - 2, y + 1, 5) == ProbeOutcome::Blocked {
                    ProbeOutcome::Blocked
                } else {
                    self.span_h(x - 2, y - 3, 4)
                }
            }
            _ => self.block(x - 2, y - 2, 4, 4),
        }
    }
}

impl ProbeBackend for WalkabilityProbe<'_> {
    fn probe(&mut self, mode: u16, direction_bits: u32, cell: (i64, i64)) -> ProbeOutcome {
        let (x, y) = cell;
        match mode {
            0 => ProbeOutcome::ArmUnproven, // FUN_6f0f5ba0 体未 dump
            1 => self.arm_1(x, y, direction_bits),
            2 => self.arm_2(x, y, direction_bits),
            3 => self.arm_3(x, y, direction_bits),
            _ => ProbeOutcome::Blocked, // 两壳 default→返 0
        }
    }
}

/// 空探针后端（只重放探针几何不触格面；测试/审计用）。
#[derive(Default)]
pub struct RecordingProbe {
    /// 探针几何带（mode, dir_bits, cell, 结局）顺序追加。
    pub calls: Vec<(u16, u32, (i64, i64), ProbeOutcome)>,
    /// 逐格结局表（缺省=Blocked；键=(col,row)）。
    pub cell_results: std::collections::BTreeMap<(i64, i64), ProbeOutcome>,
    /// 探针级覆写表（键=探针点格；命中优先于块求值——访问序钉值脚本面）。
    pub probe_overrides: std::collections::BTreeMap<(i64, i64), ProbeOutcome>,
}

impl RecordingProbe {
    pub fn with_cells(cells: impl IntoIterator<Item = ((i64, i64), ProbeOutcome)>) -> Self {
        Self {
            calls: Vec::new(),
            cell_results: cells.into_iter().collect(),
            probe_overrides: std::collections::BTreeMap::new(),
        }
    }

    fn cell(&self, c: (i64, i64)) -> ProbeOutcome {
        self.cell_results
            .get(&c)
            .copied()
            .unwrap_or(ProbeOutcome::Blocked)
    }

    /// 跨度/块原语（供 RecordingProbe 重放臂几何；与 `WalkabilityProbe`
    /// 同映射）。
    fn span_probe(&self, x: i64, y: i64, count: i64, vertical: bool) -> ProbeOutcome {
        let mut out = ProbeOutcome::Pass;
        for i in 0..count {
            let c = if vertical { (x, y + i) } else { (x + i, y) };
            match self.cell(c) {
                ProbeOutcome::Pass => {}
                ProbeOutcome::Blocked => return ProbeOutcome::Blocked,
                _ => out = ProbeOutcome::Undetermined,
            }
        }
        out
    }

    fn block_probe(&self, x: i64, y: i64, cx: i64, cy: i64) -> ProbeOutcome {
        let mut out = ProbeOutcome::Pass;
        for r in 0..cy {
            for c in 0..cx {
                match self.cell((x + c, y + r)) {
                    ProbeOutcome::Pass => {}
                    ProbeOutcome::Blocked => return ProbeOutcome::Blocked,
                    _ => out = ProbeOutcome::Undetermined,
                }
            }
        }
        out
    }

    fn arm(&self, mode: u16, x: i64, y: i64, d: u32) -> ProbeOutcome {
        // 臂几何三族（与 WalkabilityProbe 同表；此处只为几何重放）。
        match mode {
            1 => match d {
                1 => self.span_probe(x - 1, y - 1, 2, true),
                2 => self.span_probe(x, y - 1, 2, false),
                3 => {
                    if self.span_probe(x - 2, y - 1, 3, true) == ProbeOutcome::Blocked {
                        ProbeOutcome::Blocked
                    } else {
                        self.span_probe(x, y, 2, false)
                    }
                }
                4 => self.span_probe(x - 1, y, 2, true),
                6 => {
                    if self.span_probe(x - 2, y, 3, true) == ProbeOutcome::Blocked {
                        ProbeOutcome::Blocked
                    } else {
                        self.span_probe(x, y - 2, 2, false)
                    }
                }
                8 => self.span_probe(x - 1, y - 1, 2, false),
                9 => {
                    if self.span_probe(x - 1, y - 1, 3, true) == ProbeOutcome::Blocked {
                        ProbeOutcome::Blocked
                    } else {
                        self.span_probe(x - 1, y, 2, false)
                    }
                }
                0xc => {
                    if self.span_probe(x - 1, y, 3, true) == ProbeOutcome::Blocked {
                        ProbeOutcome::Blocked
                    } else {
                        self.span_probe(x - 1, y - 2, 2, false)
                    }
                }
                _ => self.block_probe(x - 1, y - 1, 2, 2),
            },
            2 => match d {
                1 => self.span_probe(x - 1, y - 1, 3, true),
                2 => self.span_probe(x + 1, y - 1, 3, false),
                3 => {
                    if self.span_probe(x - 2, y - 1, 4, true) == ProbeOutcome::Blocked {
                        ProbeOutcome::Blocked
                    } else {
                        self.span_probe(x + 1, y, 3, false)
                    }
                }
                4 => self.span_probe(x - 1, y + 1, 3, true),
                6 => {
                    if self.span_probe(x - 2, y + 1, 4, true) == ProbeOutcome::Blocked {
                        ProbeOutcome::Blocked
                    } else {
                        self.span_probe(x + 1, y - 2, 3, false)
                    }
                }
                8 => self.span_probe(x - 1, y - 1, 3, false),
                9 => {
                    if self.span_probe(x - 1, y - 1, 4, true) == ProbeOutcome::Blocked {
                        ProbeOutcome::Blocked
                    } else {
                        self.span_probe(x - 1, y, 3, false)
                    }
                }
                0xc => {
                    if self.span_probe(x - 1, y + 1, 4, true) == ProbeOutcome::Blocked {
                        ProbeOutcome::Blocked
                    } else {
                        self.span_probe(x - 1, y - 2, 3, false)
                    }
                }
                _ => self.block_probe(x - 1, y - 1, 3, 3),
            },
            3 => match d {
                1 => self.span_probe(x - 2, y - 2, 4, true),
                2 => self.span_probe(x + 1, y - 2, 4, false),
                3 => {
                    if self.span_probe(x - 3, y - 2, 5, true) == ProbeOutcome::Blocked {
                        ProbeOutcome::Blocked
                    } else {
                        self.span_probe(x + 1, y - 1, 4, false)
                    }
                }
                4 => self.span_probe(x - 2, y + 1, 4, true),
                6 => {
                    if self.span_probe(x - 3, y + 1, 5, true) == ProbeOutcome::Blocked {
                        ProbeOutcome::Blocked
                    } else {
                        self.span_probe(x + 1, y - 3, 4, false)
                    }
                }
                8 => self.span_probe(x - 2, y - 2, 4, false),
                9 => {
                    if self.span_probe(x - 2, y - 2, 5, true) == ProbeOutcome::Blocked {
                        ProbeOutcome::Blocked
                    } else {
                        self.span_probe(x - 2, y - 1, 4, false)
                    }
                }
                0xc => {
                    if self.span_probe(x - 2, y + 1, 5, true) == ProbeOutcome::Blocked {
                        ProbeOutcome::Blocked
                    } else {
                        self.span_probe(x - 2, y - 3, 4, false)
                    }
                }
                _ => self.block_probe(x - 2, y - 2, 4, 4),
            },
            _ => ProbeOutcome::Blocked,
        }
    }
}

impl ProbeBackend for RecordingProbe {
    fn probe(&mut self, mode: u16, direction_bits: u32, cell: (i64, i64)) -> ProbeOutcome {
        let outcome = if let Some(o) = self.probe_overrides.get(&cell) {
            *o
        } else {
            match mode {
                0 => ProbeOutcome::ArmUnproven,
                m @ (1 | 2 | 3) => self.arm(m, cell.0, cell.1, direction_bits),
                _ => ProbeOutcome::Blocked,
            }
        };
        self.calls.push((mode, direction_bits, cell, outcome));
        outcome
    }
}

// ===== R-B1 线扫验证体（FUN_6f115480 模型） =====

/// 线扫结局。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineScanOutcome {
    /// 返 1（全程无阻挡）。
    Pass,
    /// 返 0（跨越站探针阻挡）。
    Blocked,
    /// 跨越站格链未定（模型扩态）。
    Undetermined,
    /// 模式全局=0（`FUN_6f0f5ba0` 未证臂）——结构化未证。
    UnprovenArmMode0,
}

/// 线扫验证报告（结局+审计带）。
#[derive(Debug, Clone, PartialEq)]
pub struct LineScanReport {
    pub outcome: LineScanOutcome,
    /// 步进轮数（模型承载=N2）。
    pub rounds: usize,
    /// 跨越站探针格序（审计）。
    pub probed_cells: Vec<(i64, i64)>,
}

/// 线扫验证（`FUN_6f115480`(&起点,&终点,距离) 模型）。
///
/// 契约（R-B1 形状与门）：步长≥距离→不经循环返 1；否则累积点按方向×步长
/// 推进，格界跨越站按 `query_mode` 派发探针（方向位=前累积点→新累积点），
/// 探针 0→返 0；循环至覆盖→返 1。**N2 模型承载**：累积算术/终点终止/
/// 旧格种子逐指令未证（dump 零种子形+软浮点终止比较渲染丢失）——模型取
/// 终止=min(距离, |终点−起点|) 覆盖（终点先到即止）、旧格种子=起点格；
/// 测试钉值只取整除轴对齐用例。
pub fn line_scan_validate<B: ProbeBackend>(
    backend: &mut B,
    start: &[f32; 2],
    end: &[f32; 2],
    step: f32,
    distance: f32,
    query_mode: u16,
    to_cell: &impl Fn(f32, f32) -> Option<(i64, i64)>,
) -> LineScanReport {
    let mut report = LineScanReport {
        outcome: LineScanOutcome::Pass,
        rounds: 0,
        probed_cells: Vec::new(),
    };
    if !(step < distance) {
        // dump 门：`if (DAT_6fbb81d8 < param_3)` 不成立→跳过循环返 1。
        return report;
    }
    let dx = end[0] - start[0];
    let dy = end[1] - start[1];
    let len = (dx * dx + dy * dy).sqrt();
    if !(len > 0.0) || !(step > 0.0) {
        return report; // 零向量/零步长=无跨越站（模型承载；引擎形=N2）
    }
    let covered = if distance < len { distance } else { len };
    let ux = dx / len;
    let uy = dy / len;
    let mut cur = *start;
    let mut old_cell = to_cell(cur[0], cur[1]);
    let total_rounds = (covered / step).ceil() as usize;
    for _ in 0..total_rounds {
        report.rounds += 1;
        let prev = cur;
        cur[0] += ux * step;
        cur[1] += uy * step;
        let new_cell = to_cell(cur[0], cur[1]);
        if new_cell != old_cell {
            let (from_pt, to_pt) = (prev, cur);
            let d = direction_bits(&from_pt, &to_pt);
            let Some(cell) = new_cell else {
                report.outcome = LineScanOutcome::Blocked;
                return report; // 域外=0xffffffff 形→返 0
            };
            report.probed_cells.push(cell);
            match backend.probe(query_mode, d, cell) {
                ProbeOutcome::Pass => {}
                ProbeOutcome::Blocked => {
                    report.outcome = LineScanOutcome::Blocked;
                    return report;
                }
                ProbeOutcome::Undetermined => {
                    report.outcome = LineScanOutcome::Undetermined;
                    return report;
                }
                ProbeOutcome::ArmUnproven => {
                    report.outcome = LineScanOutcome::UnprovenArmMode0;
                    return report;
                }
            }
            old_cell = new_cell;
        }
    }
    report
}

// ===== R-B2/R-B3 航点链验证与截断（FUN_6f114340/FUN_6f1125b0 模型） =====

/// 航点链验证（`FUN_6f114340` 模型；返回段号/0=全通）。
///
/// 逐值：`n=[comp+0x74]`；`n−1 != 0` 时自 `i=n−1` **降序**至 `i=1`：
/// 航点=`[comp+0x40]+i*8−8`（下标 i−1），`FUN_6f115480(&起点,&航点,距离)`，
/// 返 0→返回 i；循环尽→返 0。`[mgr+0xa4]=[comp+0x9c]` 置点与 +0xa0 引用
/// 计数守卫=宿主域审计（模型不承载 mgr 单例）。链验证距离实参来自
/// `FUN_6f1149d0` 查询上下文（未逐句）=本模型显式输入。
///
/// 前置契约：`segment_count == waypoints.len()`（引擎读 raw 数；不一致=
/// 结构化 None 由截断器承载）。
pub fn waypoint_chain_validate<B: ProbeBackend>(
    comp: &WaypointChainComponent,
    start: &[f32; 2],
    distance: f32,
    step: f32,
    query_mode: u16,
    backend: &mut B,
    to_cell: &impl Fn(f32, f32) -> Option<(i64, i64)>,
) -> u32 {
    let n = comp.segment_count;
    if n == 0 || comp.waypoints.len() < n as usize {
        // 段数超出数组=引擎 OOB 读形；模型结构化短路（合同违约）。
        return 0;
    }
    let mut i = n.wrapping_sub(1);
    if i != 0 {
        loop {
            let wp = comp.waypoints[(i - 1) as usize]; // +i*8−8
            let report =
                line_scan_validate(backend, start, &wp, step, distance, query_mode, to_cell);
            if report.outcome != LineScanOutcome::Pass {
                return i; // 任一段返 0→返回剩余段号
            }
            i -= 1;
            if i == 0 {
                break;
            }
        }
    }
    0
}

/// 航点链截断（`FUN_6f1125b0` 模型）：验证结果写回 `[comp+0x74]`，
/// 输出 `[comp+0x40]+result*8` 处航点（**无 −8 偏移**，全通=航点[0]）。
///
/// `result >= waypoints.len()`（OOB 形）→ `None` 结构化，不写回。
pub fn waypoint_truncate<B: ProbeBackend>(
    comp: &mut WaypointChainComponent,
    start: &[f32; 2],
    distance: f32,
    step: f32,
    query_mode: u16,
    backend: &mut B,
    to_cell: &impl Fn(f32, f32) -> Option<(i64, i64)>,
) -> Option<[f32; 2]> {
    let result = waypoint_chain_validate(comp, start, distance, step, query_mode, backend, to_cell);
    let wp = comp.waypoints.get(result as usize).copied()?;
    comp.segment_count = result;
    Some(wp)
}

// ===== R-B4 环形最近可走点回退核（FUN_6f0f6940 模型） =====

/// 回退核输入（`FUN_6f0f6940` 形参域；BSS/宿主域=显式供给）。
pub struct RingFallbackArgs<'p> {
    /// param_2[0]/[1] 目标点。
    pub target: [f32; 2],
    /// param_2[2]/[3] 目标形界两域（直查门 `target ≤ 界`；显式供给）。
    pub target_bounds_max: [f32; 2],
    /// param_3 环扫体选择（0..3；其余=整轮不探针循环至预算尽）。
    pub body_mode: u32,
    /// *param_4 速度形（阈链输入）。
    pub speed_form: f32,
    /// 阈链 `[DAT_6fb593f0, DAT_6fbb81d8, DAT_6fb59418]`（BSS 显式供给，N8）。
    pub thresholds: [f32; 3],
    /// param_6 预算（直查败与每轮各递减 1；环顶=0→放弃站）。
    pub budget: u32,
    /// param_7 谓词（None=直查/命中免谓词）。
    pub predicate: Option<&'p dyn Fn() -> bool>,
    /// param_9 输出形：0=贴墙偏移常量对合成/≠0=环上格点。
    pub output_form: u32,
    /// `DAT_6fb593ec` 邻域合成对（BSS 显式供给，N8；输出形 0 用）。
    pub wall_offset_pair: [f32; 2],
}

/// 回退核结局。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RingFallbackResult {
    /// 目标格直查通过∧谓词过→输出目标点返 1。
    TargetDirect([f32; 2]),
    /// 环扫命中→输出环上格点（命中探针格）。
    RingPoint([f32; 2]),
    /// 环扫命中且输出形 0→贴墙偏移常量对（值=N8 显式供给）。
    WallOffset([f32; 2]),
    /// 预算耗尽→恢复查询旗返 0（放弃站）。
    GiveUp,
    /// 环扫遇模式 0 未证臂（`FUN_6f0f5ba0` 体未 dump）——结构化终止，不伪
    /// 放弃/命中（模型扩态；引擎取真布尔）。
    UnprovenArm,
}

/// 单向环扫（骨架 A：y=q2−1 固定，x 自 q3−2 降至 q1；守卫 q1 ≤ q3−2）。
fn sweep_a(
    q: &[i64; 4],
    predicate: Option<&dyn Fn() -> bool>,
    probe_cell: &mut dyn FnMut(i64, i64) -> ProbeOutcome,
) -> Option<(i64, i64)> {
    if q[1] <= q[3] - 2 {
        let mut x = q[3] - 2;
        loop {
            if probe_cell(x, q[2] - 1) == ProbeOutcome::Pass && predicate.map_or(true, |p| p()) {
                return Some((x, q[2] - 1));
            }
            let next = x - 1;
            if q[1] > next {
                break;
            }
            x = next;
        }
    }
    None
}

/// 单向环扫（骨架 B：x=q1 固定，y 自 q2−2 降至 q0；守卫 q0 ≤ q2−2）。
fn sweep_b(
    q: &[i64; 4],
    predicate: Option<&dyn Fn() -> bool>,
    probe_cell: &mut dyn FnMut(i64, i64) -> ProbeOutcome,
) -> Option<(i64, i64)> {
    if q[0] <= q[2] - 2 {
        let mut y = q[2] - 2;
        loop {
            if probe_cell(q[1], y) == ProbeOutcome::Pass && predicate.map_or(true, |p| p()) {
                return Some((q[1], y));
            }
            let next = y - 1;
            if q[0] > next {
                break;
            }
            y = next;
        }
    }
    None
}

/// 单向环扫（骨架 C：y=q0 固定，x 自 q1+1 升至 q3−1；守卫 q1+1 < q3）。
fn sweep_c(
    q: &[i64; 4],
    predicate: Option<&dyn Fn() -> bool>,
    probe_cell: &mut dyn FnMut(i64, i64) -> ProbeOutcome,
) -> Option<(i64, i64)> {
    if q[1] + 1 < q[3] {
        let mut x = q[1] + 1;
        loop {
            if probe_cell(x, q[0]) == ProbeOutcome::Pass && predicate.map_or(true, |p| p()) {
                return Some((x, q[0]));
            }
            x += 1;
            if x >= q[3] {
                break;
            }
        }
    }
    None
}

/// 单向环扫（骨架 D：x=q3−1 固定，y 自 q0+1 升至 q2−1；守卫 q0+1 < q2）。
fn sweep_d(
    q: &[i64; 4],
    predicate: Option<&dyn Fn() -> bool>,
    probe_cell: &mut dyn FnMut(i64, i64) -> ProbeOutcome,
) -> Option<(i64, i64)> {
    if q[0] + 1 < q[2] {
        let mut y = q[0] + 1;
        loop {
            if probe_cell(q[3] - 1, y) == ProbeOutcome::Pass && predicate.map_or(true, |p| p()) {
                return Some((q[3] - 1, y));
            }
            y += 1;
            if y >= q[2] {
                break;
            }
        }
    }
    None
}

/// 环扫体序（模式轮转；字面）：
/// 0→A,B,C,D；1→B,C,D,A；2→C,D,A,B；3→D,A,B,C；其余=空轮（整轮不探针）。
fn ring_body_scan(
    body_mode: u32,
    q: &[i64; 4],
    predicate: Option<&dyn Fn() -> bool>,
    probe_cell: &mut dyn FnMut(i64, i64) -> ProbeOutcome,
) -> Option<(i64, i64)> {
    match body_mode {
        0 => sweep_a(q, predicate, probe_cell)
            .or_else(|| sweep_b(q, predicate, probe_cell))
            .or_else(|| sweep_c(q, predicate, probe_cell))
            .or_else(|| sweep_d(q, predicate, probe_cell)),
        1 => sweep_b(q, predicate, probe_cell)
            .or_else(|| sweep_c(q, predicate, probe_cell))
            .or_else(|| sweep_d(q, predicate, probe_cell))
            .or_else(|| sweep_a(q, predicate, probe_cell)),
        2 => sweep_c(q, predicate, probe_cell)
            .or_else(|| sweep_d(q, predicate, probe_cell))
            .or_else(|| sweep_a(q, predicate, probe_cell))
            .or_else(|| sweep_b(q, predicate, probe_cell)),
        3 => sweep_d(q, predicate, probe_cell)
            .or_else(|| sweep_a(q, predicate, probe_cell))
            .or_else(|| sweep_b(q, predicate, probe_cell))
            .or_else(|| sweep_c(q, predicate, probe_cell)),
        _ => None,
    }
}

/// 环形最近可走点回退（`FUN_6f0f6940` 模型）。
///
/// 序：`[mgr+0xd4]` 旗保存置 1→阈链取派生模式→①目标格直查（仅
/// `target ≤ 界` 时执行；过∧谓词→输出目标点；败则预算−1）→②
/// `FUN_6f041c60` 格坐标化→环外扩（环顶预算=0→恢复旗返 0 放弃站；每轮
/// q0−1/q1−1/半径对+1/预算−1；体模式界外=整轮不探针）→③输出两形→恢复旗。
/// 格坐标化失败（域外非有限形）=结构化 GiveUp（登记：`FUN_6f041c60` 产出
/// 形未逐句，域外探针=阻挡自然归放弃站）。
pub fn ring_fallback<B: ProbeBackend>(
    args: &RingFallbackArgs<'_>,
    mgr_query_flag: &mut u32,
    backend: &mut B,
    to_cell: &impl Fn(f32, f32) -> Option<(i64, i64)>,
) -> RingFallbackResult {
    let saved = *mgr_query_flag;
    *mgr_query_flag = 1;
    let derived_mode = query_mode_from_threshold(
        args.speed_form,
        args.thresholds[0],
        args.thresholds[1],
        args.thresholds[2],
    );
    let mut budget = args.budget;
    let direct_gate =
        args.target[0] <= args.target_bounds_max[0] && args.target[1] <= args.target_bounds_max[1];
    let mut direct_hit = false;
    if direct_gate {
        if let Some(cell) = to_cell(args.target[0], args.target[1]) {
            let outcome = backend.probe(derived_mode, 0, cell);
            if outcome == ProbeOutcome::Pass && args.predicate.map_or(true, |p| p()) {
                direct_hit = true;
            }
            if matches!(outcome, ProbeOutcome::ArmUnproven) {
                *mgr_query_flag = saved;
                return RingFallbackResult::UnprovenArm;
            }
        }
        if !direct_hit {
            budget = budget.wrapping_sub(1);
        }
    }
    let outcome = if direct_hit {
        RingFallbackResult::TargetDirect(args.target)
    } else {
        // ②③ 环外扩（直查败/门未过共用）。
        let unproven = std::cell::Cell::new(false);
        let Some(base) = to_cell(args.target[0], args.target[1]) else {
            *mgr_query_flag = saved;
            return RingFallbackResult::GiveUp;
        };
        let mut q = [base.0, base.1, 0i64, 0i64];
        let r = loop {
            if budget == 0 {
                break RingFallbackResult::GiveUp; // 放弃站
            }
            q[0] -= 1;
            q[1] -= 1;
            q[2] += 1;
            q[3] += 1;
            budget -= 1;
            let mut probe_cell = |x: i64, y: i64| {
                let o = backend.probe(derived_mode, 0, (x, y));
                if o == ProbeOutcome::ArmUnproven {
                    unproven.set(true);
                }
                o
            };
            if let Some((x, y)) =
                ring_body_scan(args.body_mode, &q, args.predicate, &mut probe_cell)
            {
                // ③ 输出两形（命中输出槽=伪码渲染歧义位；契约=环上格点）。
                break if args.output_form == 0 {
                    RingFallbackResult::WallOffset(args.wall_offset_pair)
                } else {
                    RingFallbackResult::RingPoint([x as f32, y as f32])
                };
            }
            if unproven.get() {
                break RingFallbackResult::UnprovenArm; // 模式 0 臂未证=结构化终止
            }
        };
        r
    };
    *mgr_query_flag = saved;
    outcome
}

// ===== R-B5 单点重验证（FUN_6f11c7d0 模型） =====

/// 单点重验证结局。
#[derive(Debug, Clone, PartialEq)]
pub struct RevalidateOutcome {
    /// true=目标探针返 0（阻挡）→回退站执行（返 1 形）；false=目标可走（返 0）。
    pub was_blocked: bool,
    /// 直查探针结局（审计披露：未证臂/链未定在非阻挡语义面直通=模型扩态）。
    pub direct_probe: ProbeOutcome,
    /// 回退核结局（阻挡时存在）。
    pub fallback: Option<RingFallbackResult>,
    /// `FUN_6f03f640(&现位,1)` 写站是否执行（回退命中时 true；吸附位=输出形 0
    /// 时为贴墙偏移对）。
    pub wrote_position: bool,
    /// 写入位（写站执行时；形 0=贴墙偏移对/形≠0=环上格点）。
    pub written_position: Option<[f32; 2]>,
}

/// 单点重验证（`FUN_6f11c7d0` 模型）。
///
/// 序：模式阈链←`comp_mode_source`（[comp+0x90]）→现位读（E-0250 事实B 读链
/// 同源=`current` 显式供给）→`FUN_6f0f5ad0(&现位,&目标,模式)` 探针（点形
/// 派发，查询点=目标写 `[mgr+0xa4]`）→返 0→`FUN_6f0f6940(&现位,&目标形,
/// switch=body_mode, 速度形=&mode_source, 预算, 谓词, ctx, 输出形 0)`，
/// 命中→`FUN_6f03f640(&现位,1)` 写吸附位；返 1→无动作。返回 1 形=阻挡
/// （回退执行与否皆返 1，asm `uVar3=1` 在命中判定外）。
///
/// 目标形界两域（回退核 param_2[2]/[3]）=Ghidra soft-float 洗写位=显式供给。
pub fn revalidate_target<B: ProbeBackend>(
    comp_mode_source: f32,
    thresholds: &[f32; 3],
    current: &[f32; 2],
    target: &[f32; 2],
    target_bounds_max: [f32; 2],
    body_mode: u32,
    budget: u32,
    predicate: Option<&dyn Fn() -> bool>,
    wall_offset_pair: [f32; 2],
    mgr_query_flag: &mut u32,
    backend: &mut B,
    to_cell: &impl Fn(f32, f32) -> Option<(i64, i64)>,
    mut position_write: impl FnMut([f32; 2]),
) -> RevalidateOutcome {
    let mode = query_mode_from_threshold(
        comp_mode_source,
        thresholds[0],
        thresholds[1],
        thresholds[2],
    );
    // 直查：现位格点形探针（FUN_6f0f5ad0→FUN_6f0f5a10）。
    let direct = match to_cell(current[0], current[1]) {
        Some(cell) => backend.probe(mode, 0, cell),
        None => ProbeOutcome::Blocked,
    };
    if direct != ProbeOutcome::Blocked {
        // 返非 0→无动作返 0（asm uVar3=0）；未证臂/链未定结局以 direct_probe
        // 披露（模型扩态：引擎取真布尔）。
        return RevalidateOutcome {
            was_blocked: false,
            direct_probe: direct,
            fallback: None,
            wrote_position: false,
            written_position: None,
        };
    }
    // 返 0→回退（输出形 0=贴墙偏移形；switch=body_mode；速度形=&mode_source）。
    let args = RingFallbackArgs {
        target: *target,
        target_bounds_max,
        body_mode,
        speed_form: comp_mode_source,
        thresholds: *thresholds,
        budget,
        predicate,
        output_form: 0,
        wall_offset_pair,
    };
    let fallback = ring_fallback(&args, mgr_query_flag, backend, to_cell);
    let wrote = !matches!(
        fallback,
        RingFallbackResult::GiveUp | RingFallbackResult::UnprovenArm
    );
    let written = match &fallback {
        RingFallbackResult::TargetDirect(p)
        | RingFallbackResult::RingPoint(p)
        | RingFallbackResult::WallOffset(p) => Some(*p),
        RingFallbackResult::GiveUp | RingFallbackResult::UnprovenArm => None,
    };
    if let Some(p) = written {
        position_write(p);
    }
    RevalidateOutcome {
        was_blocked: true,
        direct_probe: direct,
        fallback: Some(fallback),
        wrote_position: wrote,
        written_position: written,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 全通格面（6×5；域外=Blocked 由 cell_pass 承载）。
    ///
    /// 6 列：模式 1 臂 +x 探针 span_h(x, y−1, 2) 在格行 1 的跨越站探 (x,0)
    /// 与 (x+1,0)——终点格 (4,1) 的臂探针及 (5,0)，故须 6 列域内。
    fn open_grid() -> WalkabilityGrid {
        WalkabilityGrid::new(6, 5, vec![0x00ff_ffff; 30])
    }

    /// 阻挡一格（row 行 col 列，0x02 位面）。
    fn block_cell(grid: &mut WalkabilityGrid, col: u32, row: u32) {
        grid.cells[(row * 6 + col) as usize] = 0x0200_0000 | 0x00ff_ffff;
    }

    fn to_cell_128(x0: f32, y0: f32) -> impl Fn(f32, f32) -> Option<(i64, i64)> {
        move |x: f32, y: f32| {
            // E-0250 事实D 映射（1 格=128.0；模型用 i64 域免 u32 回卷）。
            // 注意 f32::round=半值远离零（0.5→1），域原点即 (1,1) 形。
            let c = ((x - x0) * (1.0 / 128.0) + 0.5).round();
            let r = ((y - y0) * (1.0 / 128.0) + 0.5).round();
            if !c.is_finite() || !r.is_finite() {
                return None;
            }
            Some((c as i64, r as i64))
        }
    }

    #[test]
    fn direction_bits_match_fun_6f114090() {
        // 8=−x/2=+x/4=+y/1=−y；组合 3/6/9/0xc。
        assert_eq!(direction_bits(&[10.0, 10.0], &[4.0, 10.0]), 8);
        assert_eq!(direction_bits(&[10.0, 10.0], &[16.0, 10.0]), 2);
        assert_eq!(direction_bits(&[10.0, 10.0], &[10.0, 16.0]), 4);
        assert_eq!(direction_bits(&[10.0, 10.0], &[10.0, 4.0]), 1);
        assert_eq!(direction_bits(&[10.0, 10.0], &[16.0, 16.0]), 6); // +x+y
        assert_eq!(direction_bits(&[10.0, 10.0], &[4.0, 4.0]), 9); // −x−y
        assert_eq!(direction_bits(&[10.0, 10.0], &[16.0, 4.0]), 3); // +x−y
        assert_eq!(direction_bits(&[10.0, 10.0], &[4.0, 16.0]), 12); // −x+y
    }

    #[test]
    fn threshold_chain_matches_shape() {
        let (t0, t1, t2) = (1.0, 2.0, 3.0);
        assert_eq!(query_mode_from_threshold(0.5, t0, t1, t2), 0);
        assert_eq!(query_mode_from_threshold(1.5, t0, t1, t2), 1);
        assert_eq!(query_mode_from_threshold(2.5, t0, t1, t2), 2);
        assert_eq!(query_mode_from_threshold(3.5, t0, t1, t2), 3);
        // 边界：≤t0→非 0（asm `t0 <= v` 门）。
        assert_eq!(query_mode_from_threshold(1.0, t0, t1, t2), 1);
        assert_eq!(query_mode_from_threshold(3.0, t0, t1, t2), 3);
    }

    #[test]
    fn line_scan_passes_open_grid_axis_aligned() {
        // 轴对齐整除用例（N2 模型承载；只钉形状与门）。
        // (0,64)→格(1,1)；(448,64)→格(4,1)。跨越站 (2,1)(3,1)(4,1)；臂 1
        // +x=span_h(x, y−1, 2)→行 0 跨度 (2,0)(3,0)/(3,0)(4,0)/(4,0)(5,0)。
        let grid = open_grid();
        let mut probe = WalkabilityProbe::new(&grid, 0x02);
        let cell = to_cell_128(0.0, 0.0);
        let r = line_scan_validate(
            &mut probe,
            &[0.0, 64.0],
            &[448.0, 64.0],
            64.0,
            448.0,
            1,
            &cell,
        );
        assert_eq!(r.outcome, LineScanOutcome::Pass);
        assert_eq!(r.rounds, 7);
        assert_eq!(r.probed_cells, vec![(2, 1), (3, 1), (4, 1)]);
    }

    #[test]
    fn line_scan_blocks_on_probe_fail() {
        let mut grid = open_grid();
        block_cell(&mut grid, 2, 0); // 臂探针跨度格（行 0 col2）
        let mut probe = WalkabilityProbe::new(&grid, 0x02);
        let cell = to_cell_128(0.0, 0.0);
        let r = line_scan_validate(
            &mut probe,
            &[0.0, 64.0],
            &[448.0, 64.0],
            64.0,
            448.0,
            1,
            &cell,
        );
        assert_eq!(r.outcome, LineScanOutcome::Blocked);
        assert_eq!(r.probed_cells, vec![(2, 1)], "首跨越站臂探针即阻");
    }

    #[test]
    fn line_scan_step_ge_distance_is_auto_pass() {
        let grid = open_grid();
        let mut probe = WalkabilityProbe::new(&grid, 0x02);
        let cell = to_cell_128(0.0, 0.0);
        // 步长≥距离→不经循环返 1（dump 门形）。
        let r = line_scan_validate(
            &mut probe,
            &[0.0, 64.0],
            &[448.0, 64.0],
            448.0,
            448.0,
            1,
            &cell,
        );
        assert_eq!(r.outcome, LineScanOutcome::Pass);
        assert_eq!(r.rounds, 0);
        let r = line_scan_validate(
            &mut probe,
            &[0.0, 64.0],
            &[448.0, 64.0],
            600.0,
            448.0,
            1,
            &cell,
        );
        assert_eq!(r.rounds, 0);
    }

    #[test]
    fn line_scan_mode0_is_structured_unproven() {
        let grid = open_grid();
        let mut probe = WalkabilityProbe::new(&grid, 0x02);
        let cell = to_cell_128(0.0, 0.0);
        let r = line_scan_validate(
            &mut probe,
            &[0.0, 64.0],
            &[448.0, 64.0],
            64.0,
            448.0,
            0,
            &cell,
        );
        assert_eq!(r.outcome, LineScanOutcome::UnprovenArmMode0);
        // 界外模式→default=Blocked（两壳 default 同形）。
        let r = line_scan_validate(
            &mut probe,
            &[0.0, 64.0],
            &[448.0, 64.0],
            64.0,
            448.0,
            7,
            &cell,
        );
        assert_eq!(r.outcome, LineScanOutcome::Blocked);
    }

    #[test]
    fn waypoint_chain_validate_descends_and_pins_segment() {
        // 链 [wp0..wp3]；起点 (0,64)→格(1,1)；wp2=(384,64) 线跨 (2,1)(3,1)(4,1)。
        let comp = WaypointChainComponent::new(
            vec![[128.0, 64.0], [256.0, 64.0], [384.0, 64.0], [512.0, 64.0]],
            [0.0, 0.0],
            2.0,
        );
        let grid = open_grid();
        let cell = to_cell_128(0.0, 0.0);
        // 全通→0（降序 i=3→1 逐段验证）。
        let mut probe = WalkabilityProbe::new(&grid, 0x02);
        assert_eq!(
            waypoint_chain_validate(&comp, &[0.0, 64.0], 512.0, 64.0, 1, &mut probe, &cell),
            0
        );
        // (2,0) 阻挡：降序首验段 i=3（wp2 线首跨 (2,1) 臂探 (2,0)(3,0)）即阻→返 3。
        let mut grid2 = open_grid();
        block_cell(&mut grid2, 2, 0);
        let mut probe2 = WalkabilityProbe::new(&grid2, 0x02);
        assert_eq!(
            waypoint_chain_validate(&comp, &[0.0, 64.0], 512.0, 64.0, 1, &mut probe2, &cell),
            3
        );
    }

    #[test]
    fn waypoint_truncate_writes_back_and_outputs() {
        // 全通→段数写回 0，输出=航点[0]（无 −8 偏移面）。
        let mut comp = WaypointChainComponent::new(
            vec![[128.0, 64.0], [256.0, 64.0], [512.0, 64.0]],
            [0.0, 0.0],
            2.0,
        );
        let grid = open_grid();
        let mut probe = WalkabilityProbe::new(&grid, 0x02);
        let cell = to_cell_128(0.0, 0.0);
        let out = waypoint_truncate(&mut comp, &[0.0, 64.0], 512.0, 64.0, 1, &mut probe, &cell);
        assert_eq!(out, Some([128.0, 64.0]));
        assert_eq!(comp.segment_count, 0);
        // 段 i=2（wp1=(256,64) 线跨 (2,1)(3,1)）臂探 (3,0) 阻→写回段号 2，
        // 输出=航点[2]=(512,64)（降序首验段即该段）。
        let mut grid2 = open_grid();
        block_cell(&mut grid2, 3, 0);
        let mut comp2 = WaypointChainComponent::new(
            vec![[128.0, 64.0], [256.0, 64.0], [512.0, 64.0]],
            [0.0, 0.0],
            2.0,
        );
        let mut probe2 = WalkabilityProbe::new(&grid2, 0x02);
        let out2 = waypoint_truncate(&mut comp2, &[0.0, 64.0], 512.0, 64.0, 1, &mut probe2, &cell);
        assert_eq!(comp2.segment_count, 2);
        assert_eq!(out2, Some([512.0, 64.0]));
    }

    /// 目标 (256,64)→格 (3,1)（round-half-away：2.5→3）。环扫探针=点形派发
    /// →模式 2 default 臂=3×3 块探针（每探针查 (x−1,y−1)..(x+1,y+1)）。
    #[test]
    fn ring_fallback_probes_target_first_then_ring() {
        // 目标格通→TargetDirect（直查=点形派发 dir=0+派生模式 2=块探针）。
        let args = || RingFallbackArgs {
            target: [256.0, 64.0],
            target_bounds_max: [1024.0, 1024.0],
            body_mode: 0,
            speed_form: 2.0,
            thresholds: [1.0, 2.0, 3.0],
            budget: 8,
            predicate: None,
            output_form: 1,
            wall_offset_pair: [7.0, 9.0],
        };
        let mut probe = RecordingProbe::default();
        for c in 2..5i64 {
            for r in 0..3i64 {
                probe.cell_results.insert((c, r), ProbeOutcome::Pass);
            }
        }
        let mut flag = 0u32;
        let cell = to_cell_128(0.0, 0.0);
        let r = ring_fallback(&args(), &mut flag, &mut probe, &cell);
        assert_eq!(r, RingFallbackResult::TargetDirect([256.0, 64.0]));
        assert_eq!(flag, 0, "旗恢复");
        assert_eq!(
            probe.calls[0],
            (2, 0, (3, 1), ProbeOutcome::Pass),
            "直查=点形派发（dir=0）+派生模式 2（块探针臂 (2,0)..(4,2)）"
        );

        // 目标格块阻→环扫命中 (1,0)（探针级脚本钉序：每探针点覆写结局）。
        let mut probe2 = RecordingProbe::default();
        for (c, o) in [
            ((0i64, 1i64), ProbeOutcome::Blocked),
            ((-1, 1), ProbeOutcome::Blocked),
            ((1, 1), ProbeOutcome::Blocked),
            ((1, 2), ProbeOutcome::Blocked),
            ((0, 2), ProbeOutcome::Blocked),
            ((-1, 2), ProbeOutcome::Blocked),
            ((-2, 2), ProbeOutcome::Blocked),
            ((-2, 1), ProbeOutcome::Blocked),
            ((-2, 0), ProbeOutcome::Blocked),
            ((-1, 0), ProbeOutcome::Blocked),
            ((0, 0), ProbeOutcome::Blocked),
            ((1, 0), ProbeOutcome::Pass),
        ] {
            probe2.probe_overrides.insert(c, o);
        }
        let mut flag2 = 5u32;
        let r2 = ring_fallback(&args(), &mut flag2, &mut probe2, &cell);
        assert_eq!(r2, RingFallbackResult::RingPoint([1.0, 0.0]));
        assert_eq!(flag2, 5, "旗恢复");
        // 访问序钉值（体 0=A,B,C,D 轮转；q=base−k/半径对）：
        // 首轮 q=[2,0,1,1] 四守卫全败=零探针；次轮 q=[1,−1,2,2]：
        // A 扫 y=1 x:0,−1 → B 败守卫 → C 扫 y=q0=1 x:0,(1)；
        // 三轮 q=[0,−2,3,3]：A 扫 y=2 x:1..−2 → B 扫 x=−2 y:1,0 →
        // C 扫 y=0 x:−1..(1) 命中。
        assert_eq!(
            probe2.calls.iter().map(|c| c.2).collect::<Vec<_>>(),
            vec![
                (3, 1),
                (0, 1),
                (-1, 1),
                (0, 1),
                (1, 1),
                (1, 2),
                (0, 2),
                (-1, 2),
                (-2, 2),
                (-2, 1),
                (-2, 0),
                (-1, 0),
                (0, 0),
                (1, 0)
            ]
        );
    }

    #[test]
    fn ring_body_rotation_changes_first_sweep() {
        // 体 1=B,C,D,A：首轮 q=[2,0,1,1] 四守卫全败；次轮 q=[1,−1,2,2]：
        // B 败守卫→C 先扫 (0,1),(1,1)→D 败→A 扫 (0,1),(−1,1)——体 0 的 A
        // 先行，序差=模式轮转直证。三轮 B 先扫 (−2,1)。
        let mut probe_b = RecordingProbe::default();
        for (c, o) in [
            ((0i64, 1i64), ProbeOutcome::Blocked),
            ((1, 1), ProbeOutcome::Blocked),
            ((-1, 1), ProbeOutcome::Blocked),
            ((-2, 1), ProbeOutcome::Blocked),
            ((-2, 0), ProbeOutcome::Blocked),
            ((-1, 0), ProbeOutcome::Blocked),
            ((0, 0), ProbeOutcome::Blocked),
            ((1, 0), ProbeOutcome::Pass),
        ] {
            probe_b.probe_overrides.insert(c, o);
        }
        let mut flag = 0u32;
        let args = RingFallbackArgs {
            target: [256.0, 64.0],
            target_bounds_max: [1024.0, 1024.0],
            body_mode: 1,
            speed_form: 2.0,
            thresholds: [1.0, 2.0, 3.0],
            budget: 8,
            predicate: None,
            output_form: 1,
            wall_offset_pair: [7.0, 9.0],
        };
        let cell = to_cell_128(0.0, 0.0);
        let r = ring_fallback(&args, &mut flag, &mut probe_b, &cell);
        assert_eq!(r, RingFallbackResult::RingPoint([1.0, 0.0]));
        assert_eq!(
            probe_b.calls.iter().map(|c| c.2).collect::<Vec<_>>(),
            vec![
                (3, 1),
                (0, 1),
                (1, 1),
                (0, 1),
                (-1, 1),
                (-2, 1),
                (-2, 0),
                (-1, 0),
                (0, 0),
                (1, 0)
            ]
        );
    }

    #[test]
    fn ring_fallback_gives_up_on_budget_exhaustion() {
        let mut probe = RecordingProbe::default(); // 全阻挡
        let mut flag = 3u32;
        let args = RingFallbackArgs {
            target: [256.0, 64.0],
            target_bounds_max: [1024.0, 1024.0],
            body_mode: 0,
            speed_form: 2.0,
            thresholds: [1.0, 2.0, 3.0],
            budget: 3,
            predicate: None,
            output_form: 1,
            wall_offset_pair: [7.0, 9.0],
        };
        let cell = to_cell_128(0.0, 0.0);
        let r = ring_fallback(&args, &mut flag, &mut probe, &cell);
        assert_eq!(r, RingFallbackResult::GiveUp);
        assert_eq!(flag, 3, "放弃站恢复旗");
        // 预算 3：直查败 −1（1 调用）；环轮 1（q=[2,0,1,1] 零探针）−1；
        // 环轮 2（q=[1,−1,2,2] 四探针：A×2+C×2）−1；环轮 3 顶=0 放弃。
        assert_eq!(probe.calls.len(), 5);
    }

    #[test]
    fn revalidate_blocked_snaps_via_wall_offset_form() {
        // 直查探针=现位格块探针（FUN_6f11c7d0 逐值：FUN_6f0f5ad0(&现位,…)
        // 现位 (64,64)→格(1,1)，模式 2 点形=块探针 (0,0)..(2,2)）。
        let open_block = || {
            let mut p = RecordingProbe::default();
            for c in 0..3i64 {
                for r in 0..3i64 {
                    p.cell_results.insert((c, r), ProbeOutcome::Pass);
                }
            }
            p
        };
        let cell = to_cell_128(0.0, 0.0);
        // 现位块通→直查过→返 0 无动作（目标不入直查）。
        let mut probe = open_block();
        let mut flag = 1u32;
        let mut writes: Vec<[f32; 2]> = Vec::new();
        let o1 = revalidate_target(
            2.0,
            &[1.0, 2.0, 3.0],
            &[64.0, 64.0],
            &[256.0, 64.0],
            [1024.0, 1024.0],
            0,
            8,
            None,
            [7.0, 9.0],
            &mut flag,
            &mut probe,
            &cell,
            |p| writes.push(p),
        );
        assert!(!o1.was_blocked);
        assert_eq!(o1.direct_probe, ProbeOutcome::Pass);
        assert!(writes.is_empty());
        // 现位块阻+预算 1→直查败 −1→环顶=0 放弃（(0,0)→格(1,1) 九格块阻）。
        let mut probe2 = RecordingProbe::default();
        let mut flag2 = 2u32;
        let mut writes2: Vec<[f32; 2]> = Vec::new();
        let o2 = revalidate_target(
            2.0,
            &[1.0, 2.0, 3.0],
            &[0.0, 0.0],
            &[256.0, 64.0],
            [1024.0, 1024.0],
            0,
            1,
            None,
            [7.0, 9.0],
            &mut flag2,
            &mut probe2,
            &cell,
            |p| writes2.push(p),
        );
        assert!(o2.was_blocked);
        assert_eq!(o2.fallback, Some(RingFallbackResult::GiveUp));
        assert!(!o2.wrote_position);
        assert!(writes2.is_empty());
        assert_eq!(flag2, 2, "放弃站恢复旗");
        // 现位块阻+环扫命中（形 0）→写站=贴墙偏移对（N8 显式供给）。
        // 回退基格=目标 (256,64)→(3,1)；环扫探针脚本：轮 2 A 扫首探 (0,1) 命中。
        let mut probe3 = RecordingProbe::default();
        probe3.probe_overrides.insert((0, 1), ProbeOutcome::Pass);
        let mut flag3 = 0u32;
        let mut writes3: Vec<[f32; 2]> = Vec::new();
        let o3 = revalidate_target(
            2.0,
            &[1.0, 2.0, 3.0],
            &[0.0, 0.0],
            &[256.0, 64.0],
            [1024.0, 1024.0],
            0,
            8,
            None,
            [7.0, 9.0],
            &mut flag3,
            &mut probe3,
            &cell,
            |p| writes3.push(p),
        );
        assert!(o3.was_blocked);
        assert!(o3.wrote_position);
        assert_eq!(
            o3.written_position,
            Some([7.0, 9.0]),
            "形 0=贴墙偏移对（显式供给）"
        );
        assert_eq!(writes3, vec![[7.0, 9.0]]);
    }
}
