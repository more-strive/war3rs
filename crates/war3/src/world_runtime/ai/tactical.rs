//! AI6–AI8 战术深层面（E-0330 增补一消费面）。
//!
//! 依据 `docs/evidence/e0330.md` 增补一 Q1–Q3（选址放行门/扩张评估/野怪营地、
//! 队长战术与齐柏林运输链、周期心跳/守卫点/合并/敌基地/自杀）与
//! `evidence/summaries/e0330-ai-deep-{static,emu}.txt` 真字节向量 A/B/C/M/T/P/Z/S/E/W/G/D/R/X/L。
//!
//! **委派纪律**：所有未取证内部（评分核、寻路距离、编队执行、心跳深体）经
//! [`AiTacticalWorld`] 交接；本模块只实现**已证的门判定、字段写入与返回值**。

use crate::world_runtime::ai::player::{AiPlayerKey, AiPlayerState};
use crate::world_runtime::ai::{AiTacticalWorld, EVT_BASE};

/// `IsTowered` 扫描半径 `1200.0`（`0x4b0`；E-0330 Q4.3）。
pub const TOWER_RADIUS: f32 = 1200.0;
/// 野怪营地距离滞回下带 `0xc8`（200）。
pub const CREEP_DIST_HYSTERESIS_MIN: f32 = 0xc8 as f32;
/// 野怪营地距离滞回上带 `0x1388`（5000）。
pub const CREEP_DIST_HYSTERESIS_MAX: f32 = 0x1388 as f32;
/// `0x6f8a7de0` 阶段半径谓词阈值 `thr < 100` 分支（低于时用全局半径 `[0x6fbf1930]`）。
pub const STAGE_RADIUS_THRESHOLD: f32 = 100.0;

/// 心跳事件分发结果（`CAiPlayer` 事件 sink `0x6f89df90`；E-0330 增补一 Q3.1）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeartbeatEvent {
    /// case0：`0xd01a0`/`0xd01a2`/`0xd01a4` → `0x6f8a2050`。
    GroupCheck,
    /// case1：`0xd01bf` → `0x8953d0`（线程定时）。
    ThreadTimer,
    /// case2：`0xd01c1` → `0x6f8a1ad0`。
    TickC1,
    /// case3：`0xd01c2` → `0x6f89f5f0`（敌基地扫描）。
    EnemyBaseScan,
    /// case4：`0xd01c3` → `0x6f89ad00`（守卫点重排体）。
    GuardPostPass,
    /// case5：`0xd01c5` → `0x6f895620`。
    TownThreatCheck,
    /// default：`0xd01c4` 及越界 → **立即返 0、零分发**。
    Default,
}

impl HeartbeatEvent {
    /// 按事件 id 分类（`id - 0xd01a0` 无符号 `<= 0x25`；本节只覆盖已向量化的 6 个 case）。
    pub fn classify(id: u32) -> Self {
        if id.wrapping_sub(EVT_BASE) > 0x25 {
            return HeartbeatEvent::Default;
        }
        match id {
            0xD01A0 | 0xD01A2 | 0xD01A4 => HeartbeatEvent::GroupCheck,
            0xD01BF => HeartbeatEvent::ThreadTimer,
            0xD01C1 => HeartbeatEvent::TickC1,
            0xD01C2 => HeartbeatEvent::EnemyBaseScan,
            0xD01C3 => HeartbeatEvent::GuardPostPass,
            0xD01C5 => HeartbeatEvent::TownThreatCheck,
            _ => HeartbeatEvent::Default,
        }
    }

    /// 分发成功外层返 `1`，default 返 `0`（A01–A10）。
    pub fn dispatch_returns_one(self) -> bool {
        !matches!(self, HeartbeatEvent::Default)
    }
}

/// 事件门 `0x6f89e780`（E-0330 增补一 Q3.2 / A11）：
/// `[world+0x3e0] != 0` → 置 `ai.flags |= 0x100000` 并放行（返 `true`）；
/// 否则返 `!((flags >> 20) & 1)`——非运行且 bit20=0 也放行，bit20=1 阻断。
pub fn heartbeat_gate(world_running: bool, ai: &mut AiPlayerState) -> bool {
    const BIT_100000: u32 = 0x0010_0000;
    if world_running {
        ai.flags |= BIT_100000;
        true
    } else {
        (ai.flags >> 20) & 1 == 0
    }
}

/// 野怪营地过滤条件（`GetCreepCamp 0x6f88fad0 → 0x6f88f940`；E-0330 增补一 Q1.3）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CampFilter {
    pub min_level: i32,
    pub max_level: i32,
    /// `air` 参数（是否包含空中营地）。
    pub want_air: bool,
}

/// 单个营地的观测事实。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CreepCampFacts {
    pub level: i32,
    pub is_air: bool,
    /// 是否应忽略（`0x6f891140`）。
    pub ignored: bool,
    /// 是否有可解析单位（`0x6f88eb10` 返非空）。
    pub has_unit: bool,
    /// 距离（`0x6f03c310` 8 参）。
    pub distance: f32,
    /// 单位指针（句柄出生用 `0x6f2651d0(unit, 0)`）。
    pub unit: i32,
}

/// `GetCreepCamp` 选择核（E-0330 增补一 Q1.3 / G01–G03）：
///
/// 空表/全滤/超上限 → `None`（返 0）；命中 → `Some(unit)`（调用方建句柄）。
/// 过滤＝ignore 判定 + `min <= level <= max` + 空中旗匹配 + 距离滞回
/// `[0xc8, 0x1388]`。
pub fn select_creep_camp(camps: &[CreepCampFacts], filter: CampFilter) -> Option<i32> {
    if camps.is_empty() {
        return None;
    }
    let mut best: Option<&CreepCampFacts> = None;
    for c in camps {
        if c.ignored || !c.has_unit {
            continue;
        }
        if c.level < filter.min_level || c.level > filter.max_level {
            continue;
        }
        if c.is_air && !filter.want_air {
            continue;
        }
        if c.distance < CREEP_DIST_HYSTERESIS_MIN || c.distance > CREEP_DIST_HYSTERESIS_MAX {
            continue;
        }
        // 最佳＝距离最近（严格更小才替换，保持首命中优先）。
        if best.map_or(true, |b| c.distance < b.distance) {
            best = Some(c);
        }
    }
    best.map(|c| c.unit)
}

/// 建造放行门 `0x6f89e180` 结果（E-0330 增补一 Q1.1 / D01）：
/// 门真时 `0x6f8a06c0` **直接返 0 并跳过选址**。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildGate {
    /// 门放行 → 早退返 0，无选址。
    SkipSiteSearch,
    /// 门不放行 → 走选址链（评分核由世界层委派）。
    SearchSite,
}

/// 建造入口语义：门真 → `SkipSiteSearch`（返 `0` 且不建）；否则走选址。
pub fn place_building_gate(gate_true: bool) -> BuildGate {
    if gate_true {
        BuildGate::SkipSiteSearch
    } else {
        BuildGate::SearchSite
    }
}

/// 守卫点填充判定（`FillGuardPosts 0x6f89adf0`；E-0330 增补一 Q3.3 / B01–B03）。
///
/// 遍历 `+0x1c8` 链表：subagent 解析非空 → 跳过；`assigned > replacement_count`
/// → 跳过；否则 `AddProduce(unit_id, 0, -1)`。返回需下发的 unit_id 列表。
pub fn fill_guard_posts(posts: &[crate::world_runtime::ai::GuardPost], rep_count: i32) -> Vec<i32> {
    let mut out = Vec::new();
    for p in posts {
        if p.subagent.is_some() {
            continue;
        }
        if p.assigned > rep_count {
            continue;
        }
        out.push(p.unit_id);
    }
    out
}

/// 守卫点回归判定（`ReturnGuardPosts 0x6f89ef90`；E0330 增补一 Q3.4 / C01/C02）：
/// subagent 有效且 `[unit+0x194] == 0` → 下发 `0x6f895a00(subagent, unit)`。
///
/// 返回需回单的 `(subagent, unit_id)` 列表。
pub fn return_guard_posts(posts: &[(i32, i32, i32)]) -> Vec<(i32, i32)> {
    // 输入元组：(node_unit_id, subagent, unit_194)
    let mut out = Vec::new();
    for &(unit_id, subagent, u194) in posts {
        if subagent != 0 && u194 == 0 {
            out.push((subagent, unit_id));
        }
    }
    out
}

/// `MergeUnits` 门（`0x6f891f20`；E-0330 增补一 Q3.5 / M01–M04）。
///
/// 门：`CountMerging(a) + GetTechCount(result, 0x36) >= qty` → 直接返 `true`；
/// 否则要求 `GetTechCount(a,0x30) >= 1 && GetTechCount(b,0x30) >= 1` 才调 worker。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MergeDecision {
    /// 已满足：直接返 1，不调 worker。
    Satisfied,
    /// 不满足合并总量门：返 0，不调 worker。
    Insufficient,
    /// 双科技门均过：调 worker `0x6f89d930`。
    SpawnWorker,
}

/// `MergeUnits` 门判定。
pub fn merge_units_gate(
    count_merging: i32,
    tech_result_0x36: i32,
    qty: i32,
    tech_a_0x30: i32,
    tech_b_0x30: i32,
) -> MergeDecision {
    if count_merging + tech_result_0x36 >= qty {
        return MergeDecision::Satisfied;
    }
    if tech_a_0x30 >= 1 && tech_b_0x30 >= 1 {
        MergeDecision::SpawnWorker
    } else {
        MergeDecision::Insufficient
    }
}

/// `SuicidePlayer 0x6f8ac150` 旗位与目标写入（E-0330 增补一 Q3.8 / S01/S02）。
///
/// `arg3 == 0`：置 `0x6c |= 0x80`、清 `0x4`；`arg3 != 0`：置 `0x4`、清 `0x80`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SuicidePlan {
    pub target: i32,
    pub set_bit: u32,
    pub clear_bit: u32,
}

/// `SuicidePlayer` 旗位计算。
pub fn suicide_plan(target: i32, arg3: i32) -> SuicidePlan {
    if arg3 == 0 {
        SuicidePlan {
            target,
            set_bit: 0x80,
            clear_bit: 0x4,
        }
    } else {
        SuicidePlan {
            target,
            set_bit: 0x4,
            clear_bit: 0x80,
        }
    }
}

/// `LoadZepWave` 空组短路口（`0x6f8a8910`；E-0330 增补一 Q2.5 / L01）：
/// 组指针空或组空 → 返 **`-1`**，不发单不广播。
pub fn load_zep_wave_guard(has_group: bool, group_nonempty: bool) -> bool {
    has_group && group_nonempty
}

/// `PurchaseZeppelin` 的构造实参序（`0x6f661060`；E-0330 增补一 Q2.4 / Z01）。
///
/// `[0, 0, 0x10, offset_68, 0xc, &offset_44, offset_34, 0xd, 0x1388, 0x1c, 'ngad', 0x1f]`
/// —— 注意 `offset_34` 在 `0xd` **之前**。
pub fn zeppelin_factory_args(offset_68: i32, offset_44_ptr: i32, offset_34: i32) -> [i32; 12] {
    [
        0,
        0,
        0x10,
        offset_68,
        0xC,
        offset_44_ptr,
        offset_34,
        0xD,
        0x1388,
        0x1C,
        crate::world_runtime::ai::FOURCC_ZEPPELIN_CREATE,
        0x1F,
    ]
}

/// 阶段半径谓词（`0x6f8a7de0`；E-0330 增补一 Q2.6 / R01）：
/// `thr < 100` 用全局半径（探针置 `60.0`）比距离；`thr >= 100` 走 sqrt 路径（沿留）。
///
/// 返回 `true`＝在半径内。`global_radius`＝`[0x6fbf1930]` 运行期值。
pub fn stage_radius_hit(
    threshold: f32,
    global_radius: f32,
    distance: f32,
    world: &mut dyn AiTacticalWorld,
    ai: AiPlayerKey,
) -> bool {
    if threshold < STAGE_RADIUS_THRESHOLD {
        distance <= global_radius
    } else {
        // thr >= 100 的 sqrt 路径未向量化（沿留）：经世界层判定，未接则 false。
        world
            .creep_camp_distance(ai, 0.0, 0.0, distance, 0.0)
            .is_some()
    }
}

/// `IsTowered`（`0x6f8912e0`；E-0330 Q4.3）：半径 `1200.0` 内可攻击建筑计数
/// `>= 2` 返真。
pub fn is_towered(attackable_buildings_within_radius: i32) -> bool {
    attackable_buildings_within_radius >= 2
}

/// `UnitAlive`（`0x6f8958d0`；E-0330 Q4.3 / D19）：句柄有效且 `([unit+0x5c] & 0x100) == 0`。
pub fn unit_alive(handle_valid: bool, flags_5c: u32) -> bool {
    handle_valid && (flags_5c & 0x100) == 0
}

/// `UnitInvis`（`0x6f895930`）：视野可见核结果取反。
pub fn unit_invis(visible: bool) -> bool {
    !visible
}

/// `GetHeroLevelAI`（`0x6f88fe50`；E-0330 Q4.3 / D26）：`hero_level + 1 - unspent + 1`
/// ＝正在学习的技能等级。
pub fn hero_level_ai(hero_level: i32, unspent_skill_pts: i32) -> i32 {
    hero_level + 1 - unspent_skill_pts + 1
}

/// `GetHeroId`（`0x6f88fdd0`）：若变形中（`+0x190` 匹配）返原始英雄 4CC `+0x18c`，
/// 否则返 `cur_hero` 类型 4CC。
pub fn hero_id(cur_hero_type: u32, morph_matches: bool, original_hero: u32) -> u32 {
    if morph_matches {
        original_hero
    } else {
        cur_hero_type
    }
}

/// 敌基地扫描回调适配（`StartGetEnemyBase 0x6f8a14d0`；E-0330 增补一 Q3.6 / E01）：
/// 清候选表、`+0x2ec = 1`、槽复位、挂 `0xd01c2` 定时。实际扫描经世界层委派。
pub fn start_get_enemy_base(
    ai: &mut AiPlayerState,
    world: &mut dyn AiTacticalWorld,
) -> Option<i32> {
    ai.enemy_base_list = 0;
    ai.reset_enemy_base_slots();
    let key = ai.slot;
    // 优先让世界层立即给最佳基地；否则留待 0xd01c2 周期扫描。
    let best = world.scan_enemy_base(key);
    if let Some(b) = best {
        ai.enemy_base_best = b;
        ai.enemy_base_searching = 0;
    }
    best
}

/// 心跳分发（`0x6f89df90`）：门 + 分类。返回 `(外层返值, 事件类)`。
pub fn heartbeat_dispatch(
    event_id: u32,
    world_running: bool,
    ai: &mut AiPlayerState,
) -> (i32, HeartbeatEvent) {
    if !heartbeat_gate(world_running, ai) {
        // 门阻断：不分类、不动作，但外层仍返 1（A11：eax=1 且 case_log 空）。
        return (1, HeartbeatEvent::Default);
    }
    let ev = HeartbeatEvent::classify(event_id);
    (i32::from(ev.dispatch_returns_one()), ev)
}
