//! 英雄复活与玩家英雄排名缓存（E-0308 H5 / H6 / Q5）。
//!
//! 增补（2026-12-03 HERO-ITEM-W 消费窗）：H10 祭坛复活执行体与复活槽分配——
//! [`altar_revive`]＝`0x6f3e4a20(ecx=this)`（唯一调用站 `0x6f407b16`＝`ARev` 复活
//! 订单处理器）、[`allocate_revive_slot`]＝`0x6f23d960(ecx=player)`（E-0308 增补二
//! 事实三）。

use crate::world_runtime::hero::{
    is_hero_unit_id, HERO_FLAG_DEAD, HERO_FLAG_ILLUSION, HERO_FLAG_REVIVE_CLEAR_MASK,
};

/// `EVENT_PLAYER_HERO_REVIVE_START` (`0x8022c`, E-0308 Q5)。
pub const HERO_EVENT_PLAYER_REVIVE_START: u32 = 0x0008_022c;
/// `EVENT_UNIT_HERO_REVIVE_START` (`0x80251`, E-0308 Q5)。
pub const HERO_EVENT_UNIT_REVIVE_START: u32 = 0x0008_0251;
/// `EVENT_PLAYER_HERO_REVIVE_FINISH` (`0x8022e`, E-0308 Q5)。
pub const HERO_EVENT_PLAYER_REVIVE_FINISH: u32 = 0x0008_022e;
/// `EVENT_UNIT_HERO_REVIVE_FINISH` (`0x80253`, E-0308 Q5)。
pub const HERO_EVENT_UNIT_REVIVE_FINISH: u32 = 0x0008_0253;

/// `ReviveHero` 五道门控与初值上下文（`CUnit_ReviveHero @ 0x6f678380`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReviveGateContext {
    pub unit_handle: i32,
    pub unit_id: u32,
    pub flags_5c: u32,
    pub queued_for_revive: bool,
    pub unit_food_used: i32,
    pub player_food_used: i32,
    pub food_ceiling: i32,
    pub max_life: f32,
    pub mana0: f32,
}

/// `ReviveHero` 执行轨迹事件（与真字节 V6 序逐项对拍）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ReviveTraceEvent {
    Event(u32),
    Placed { x: f32, y: f32 },
    Finalized { life: f32, mana: f32 },
    Eyecandy,
}

/// `ReviveHero` 成功后的落定状态。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReviveOutcome {
    pub x: f32,
    pub y: f32,
    pub life: f32,
    pub mana: f32,
}

/// `CUnit_ReviveHero @ 0x6f678380`（E-0308 H5/Q5）：
/// 五道门控 → 待复活槽移出 → `REVIVE_START` 双事件 → 放置链回调（对接 E-0250 `FUN_6f03baf0`）
/// → 满血 + `mana0` & 清死旗 → 可选特效 → `REVIVE_FINISH` 双事件。
///
/// 注：祭坛/酒馆排队状态机、种族视觉特效与音效属 E-0308 `U-H4` 未闭边界，不猜测填补。
pub fn revive_hero<F>(
    ctx: &mut ReviveGateContext,
    x: f32,
    y: f32,
    do_eyecandy: bool,
    revivable_slots: &mut Vec<i32>,
    find_nearest_place: F,
    trace: &mut Vec<ReviveTraceEvent>,
) -> Option<ReviveOutcome>
where
    F: FnOnce(f32, f32) -> (f32, f32),
{
    // 门 1：非英雄
    if !is_hero_unit_id(ctx.unit_id) {
        return None;
    }
    // 门 2：幻象
    if (ctx.flags_5c & HERO_FLAG_ILLUSION) != 0 {
        return None;
    }
    // 门 3：未死亡
    if (ctx.flags_5c & HERO_FLAG_DEAD) == 0 {
        return None;
    }
    // 门 4：正在祭坛/酒馆排队复活
    if ctx.queued_for_revive {
        return None;
    }
    // 门 5：人口超限（FoodCeiling）
    if ctx.unit_food_used > 0 && ctx.player_food_used + ctx.unit_food_used > ctx.food_ceiling {
        return None;
    }

    // 1) 从玩家待复活槽移除
    if let Some(pos) = revivable_slots.iter().position(|&h| h == ctx.unit_handle) {
        revivable_slots.remove(pos);
    }

    // 2) 发射 REVIVE_START 双事件
    trace.push(ReviveTraceEvent::Event(HERO_EVENT_PLAYER_REVIVE_START));
    trace.push(ReviveTraceEvent::Event(HERO_EVENT_UNIT_REVIVE_START));

    // 3) 放置链邻位搜索回调
    let (px, py) = find_nearest_place(x, y);
    trace.push(ReviveTraceEvent::Placed { x: px, y: py });

    // 4) 复活落定（Unit_ReviveFinalize @ 0x6f677ef0, flags=0x502）：满血 + mana0，清死亡与尸体旗
    let life = if ctx.max_life.abs() < 0.001 {
        ctx.max_life
    } else {
        ctx.max_life.max(0.5)
    };
    let mana = ctx.mana0;
    ctx.flags_5c &= !HERO_FLAG_REVIVE_CLEAR_MASK;
    trace.push(ReviveTraceEvent::Finalized { life, mana });

    // 5) 可选特效标记（实体特效渲染属 U-H4 边界）
    if do_eyecandy {
        trace.push(ReviveTraceEvent::Eyecandy);
    }

    // 6) 发射 REVIVE_FINISH 双事件
    trace.push(ReviveTraceEvent::Event(HERO_EVENT_PLAYER_REVIVE_FINISH));
    trace.push(ReviveTraceEvent::Event(HERO_EVENT_UNIT_REVIVE_FINISH));

    Some(ReviveOutcome {
        x: px,
        y: py,
        life,
        mana,
    })
}

/// `Player_GetHeroList @ 0x6f23de30` 排名项。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RankedHero {
    pub agent_id: u32,
    pub type_id: u32,
    pub level: i32,
    pub xp: i32,
    pub score: i64,
}

/// 玩家历史最佳英雄快照记录（`[player + 0x2e4..+0x2ec]` 12B `{type_id, level, xp}`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CachedHeroEntry {
    pub type_id: u32,
    pub level: i32,
    pub xp: i32,
}

/// 玩家最佳英雄单调快照容器（`CachePlayerHeroData @ 0x6f1da970 → 0x6f23e390`）。
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PlayerHeroCache {
    pub initialized: bool,
    pub entries: Vec<CachedHeroEntry>,
}

/// `CachePlayerHeroData` 排名与单调最优快照维护（E-0308 H5/Q5）：
/// - `score = (level * 100000 + xp) * 10 + Str(inc) + Int(inc) + Agi(inc)`
/// - 按 `score` 降序，同分按 `agent_id` (`[unit+0xc]`) 升序；
/// - 仅当首次缓存、英雄数增加或任一位 `level`/`xp` 超越旧快照时覆写。
pub fn cache_player_hero_data(
    cache: &mut PlayerHeroCache,
    heroes: &[(u32, u32, i32, i32, i32, i32, i32)], // (agent_id, type_id, level, xp, str, int, agi)
) -> Vec<RankedHero> {
    let mut ranked: Vec<RankedHero> = heroes
        .iter()
        .map(|&(agent_id, type_id, level, xp, s, i, a)| {
            let score = (level as i64 * 100_000 + xp as i64) * 10 + s as i64 + i as i64 + a as i64;
            RankedHero {
                agent_id,
                type_id,
                level,
                xp,
                score,
            }
        })
        .collect();
    ranked.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| a.agent_id.cmp(&b.agent_id))
    });

    let should_overwrite = !cache.initialized
        || ranked.len() > cache.entries.len()
        || ranked
            .iter()
            .zip(cache.entries.iter())
            .any(|(new, old)| new.level > old.level || (new.level == old.level && new.xp > old.xp));

    if should_overwrite {
        cache.initialized = true;
        cache.entries = ranked
            .iter()
            .map(|r| CachedHeroEntry {
                type_id: r.type_id,
                level: r.level,
                xp: r.xp,
            })
            .collect();
    }

    ranked
}

// ===== H10：祭坛复活执行体与复活槽分配（E-0308 增补二 事实三） =====

/// 祭坛复活执行体（`ARev` 订单处理器的被调核）。
pub const FN_ALTAR_REVIVE_EXEC: u32 = 0x6f3e_4a20;
/// 唯一调用站（`0x6f407b16`，位于 `ARev`/复活订单处理器体内）。
pub const CALL_SITE_ALTAR_REVIVE: u32 = 0x6f40_7b16;
/// 复活槽分配体。
pub const FN_REVIVE_SLOT_ALLOC: u32 = 0x6f23_d960;
/// `0x6f672a90(unit, this, 0)`（复活初始化）。
pub const FN_REVIVE_INIT: u32 = 0x6f67_2a90;
/// `0x6f3f8250(1, 1, 0, 0)` → 复活载体工厂。
pub const FN_REVIVE_CARRIER_FACTORY: u32 = 0x6f3f_8250;
/// `0x6f46f440(unit, that)`＝`Unit_FindAbility`（取复活载体）。
pub const FN_UNIT_FIND_ABILITY: u32 = 0x6f46_f440;
/// `0x6f3f9f00` 取偏移/朝向。
pub const FN_REVIVE_OFFSET: u32 = 0x6f3f_9f00;
/// 槽驱逐的两步：`0x6f35a220(slot, 1)`、`0x6f678740(slot)`。
pub const FN_REVIVE_SLOT_RELEASE: u32 = 0x6f35_a220;
pub const FN_REVIVE_SLOT_TAKE_HERO: u32 = 0x6f67_8740;
/// 四处调用者（`0x6f23d960` 的 call site）。
pub const REVIVE_SLOT_ALLOC_CALLERS: [u32; 4] =
    [0x6f3d_da55, 0x6f3d_dbfd, 0x6f50_c4be, 0x6f67_e764];

/// 祭坛复活执行结果（`0x6f3e4a20` 的产品面：目标单位＋载体＋偏移三段）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AltarReviveOutcome {
    /// 解析出的目标单位（`0x6f044150` 解句柄）。
    pub unit: i32,
    /// `0x6f46f440(unit, that)` 是否取到复活载体。
    pub carrier_found: bool,
    /// `0x6f3f9f00` 是否取到偏移/朝向。
    pub offset_found: bool,
}

/// `0x6f3e4a20(ecx=this)`：`[this+0xa0]`/`[this+0xa4]` 句柄对 `and` 后 `== -1`
/// 判空（空则直接返回）→ `0x6f044150` 解目标单位（空则返回）→ `0x6f672a90(unit,this,0)`
/// → owner／位置 → `0x6f46f440` 取复活载体 → `0x6f3f9f00` 取偏移。
pub fn altar_revive(
    handle_a: i32,
    handle_b: i32,
    resolved_unit: Option<i32>,
    carrier_found: bool,
    offset_found: bool,
) -> Option<AltarReviveOutcome> {
    if (handle_a & handle_b) == -1 {
        return None;
    }
    let unit = resolved_unit?;
    Some(AltarReviveOutcome {
        unit,
        carrier_found,
        offset_found,
    })
}

/// 玩家复活槽表（`[player+0x2b0]` 槽数、`[player+0x2b4][i]` 槽指针数组、
/// `[player+0x2c4][i]` 优先级）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReviveSlotTable {
    /// 槽内英雄句柄（`None`＝空槽）。
    pub slots: Vec<Option<i32>>,
    /// 槽优先级（`0x6f23d960` 取**最大者**作为满槽驱逐目标）。
    pub priority: Vec<i32>,
}

impl ReviveSlotTable {
    pub fn new(size: usize) -> Self {
        ReviveSlotTable {
            slots: vec![None; size],
            priority: vec![0; size],
        }
    }
}

/// 分配结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReviveSlotAlloc {
    /// 落槽下标。
    pub slot: usize,
    /// 满槽驱逐出的英雄句柄（`0x6f678740(slot)` 的返回；未驱逐＝None）。
    pub evicted: Option<i32>,
}

/// `0x6f23d960(ecx=player)`：遍历槽数——记**首个空槽**、取**最大优先级槽**；
/// 首个空槽越界（满槽）⇒ 取最大优先级槽并 `0x6f35a220(slot,1)`＋`0x6f678740(slot)`
/// 驱逐（证据档记「驱逐最低优先级英雄」——与「取最大者」同指一槽，即优先级字段
/// 为代价量、值大者先出）。
pub fn allocate_revive_slot(t: &mut ReviveSlotTable) -> Option<ReviveSlotAlloc> {
    let n = t.slots.len().min(t.priority.len());
    if n == 0 {
        return None;
    }
    let first_empty = (0..n).find(|&i| t.slots[i].is_none());
    let mut max_prio = 0usize;
    for i in 1..n {
        if t.priority[i] > t.priority[max_prio] {
            max_prio = i;
        }
    }
    match first_empty {
        Some(slot) => Some(ReviveSlotAlloc {
            slot,
            evicted: None,
        }),
        None => Some(ReviveSlotAlloc {
            slot: max_prio,
            evicted: t.slots[max_prio].take(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn altar_revive_null_pair_and_missing_unit() {
        // `(a & b) == -1` → 空句柄对，直接返回。
        assert_eq!(altar_revive(-1, -1, Some(7), true, true), None);
        assert_eq!(
            altar_revive(0xffff_ffffu32 as i32, -1, Some(7), true, true),
            None
        );
        // 解不出单位 → 返回。
        assert_eq!(altar_revive(1, 3, None, true, true), None);
        let out = altar_revive(1, 3, Some(7), true, false).expect("outcome");
        assert_eq!(out.unit, 7);
        assert!(out.carrier_found);
        assert!(!out.offset_found);
    }

    #[test]
    fn revive_slot_alloc_prefers_first_empty() {
        let mut t = ReviveSlotTable::new(3);
        t.priority = vec![5, 9, 1];
        let a = allocate_revive_slot(&mut t).expect("alloc");
        assert_eq!(a.slot, 0, "首个空槽 0");
        assert_eq!(a.evicted, None);
        t.slots[0] = Some(100);
        let a = allocate_revive_slot(&mut t).expect("alloc");
        assert_eq!(a.slot, 1);
        t.slots[1] = Some(101);
        t.slots[2] = Some(102);
        // 满槽 → 取最大优先级槽（idx1，prio 9）并驱逐。
        let a = allocate_revive_slot(&mut t).expect("alloc");
        assert_eq!(a.slot, 1);
        assert_eq!(a.evicted, Some(101));
        assert_eq!(t.slots[1], None, "驱逐后该槽为空");
        // 空表 → None。
        assert_eq!(allocate_revive_slot(&mut ReviveSlotTable::default()), None);
    }
}
