// ===== R-B1 线扫验证体（FUN_6f115480 模型） =====

use super::*;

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
