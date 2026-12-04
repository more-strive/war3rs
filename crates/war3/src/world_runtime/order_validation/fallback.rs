// ===== R-B4 环形最近可走点回退核（FUN_6f0f6940 模型） =====

use super::*;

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
