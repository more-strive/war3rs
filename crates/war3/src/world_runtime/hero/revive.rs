//! 英雄复活与玩家英雄排名缓存（E-0308 H5 / H6 / Q5）。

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
