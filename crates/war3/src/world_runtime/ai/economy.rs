//! AI 经济/采集/建造/训练/升级/计数/费用/城镇查询（AI4 消费面）。
//!
//! 依据 `docs/evidence/e0330.md` Q3（采集与停采、建造/训练/升级、单位计数/费用/
//! 建造时间与升级查询、城镇与金矿查询）与 `evidence/summaries/e0330-ai-natives-emu.txt`
//! D 组真字节向量 D01–D18。
//!
//! **世界反馈边界**：实际建筑选址、农民寻路采矿、训练/研究订单执行由
//! [`crate::world_runtime::ai::AiTacticalWorld`] 委派；静态单位成本/建造时间表
//! 由调用方从既有 SLK 数据库直读后注入。

use std::collections::BTreeMap;

use crate::world_runtime::ai::player::{AiPlayerState, AI_TOWN_SLOTS};

/// 英雄 4CC 判定起点：`((id >> 24) - 'A') <= 25`（E-0330 Q3.3）。
pub const FREE_HERO_START: u32 = b'A' as u32;
/// 金矿能力记录剩余金量格 `+0x6c`（`CAbilityGoldMine+0x6c`；E-0330 Q3.4）。
pub const GOLD_MINE_ABIL_LEFT_0X6C: &str = "CAbilityGoldMine+0x6c";

/// 单位成本/建造时间静态表（来源＝既有 SLK 数据库，`Units\*`；调用方注入）。
///
/// 键＝unit fourCC；值＝(gold, wood, build_time)。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CostBook {
    pub units: BTreeMap<u32, (i32, i32, i32)>,
    /// 英雄祭坛复活建造时间（与训练分立；`CAiPlayer::GetHeroBuildTime` 区分）。
    pub hero_altar_time: BTreeMap<u32, i32>,
}

impl CostBook {
    pub fn unit_gold(&self, id: u32) -> i32 {
        self.units.get(&id).map_or(0, |v| v.0)
    }
    pub fn unit_wood(&self, id: u32) -> i32 {
        self.units.get(&id).map_or(0, |v| v.1)
    }
    pub fn unit_build_time(&self, id: u32) -> i32 {
        self.units.get(&id).map_or(0, |v| v.2)
    }
}

/// 升级等级/费用簿（`GetUpgradeLevel`／`GetUpgrade*Cost` 的数据源）。
///
/// 原版 `GetUpgradeLevel = 已完成等级 + (正在研究 ? 1 : 0)`；
/// `GetUpgrade*Cost` 查 `next_lvl = GetUpgradeLevel(id) + 1`。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UpgradeLevelBook {
    /// 键＝upgrade fourCC；值＝已完成等级。
    pub completed: BTreeMap<u32, i32>,
    /// 键＝upgrade fourCC；值＝bool（正在研究）。
    pub researching: BTreeMap<u32, bool>,
    /// 键＝(upgrade fourCC, level)；值＝(gold, wood)。
    pub costs: BTreeMap<(u32, i32), (i32, i32)>,
}

impl UpgradeLevelBook {
    /// `GetUpgradeLevel`（在研 `+1`；D14）。
    pub fn level(&self, id: u32) -> i32 {
        let done = self.completed.get(&id).copied().unwrap_or(0);
        let inprog = i32::from(self.researching.get(&id).copied().unwrap_or(false));
        done + inprog
    }

    /// `GetUpgradeGoldCost`（查 `level + 1`；D14）。
    pub fn gold_cost(&self, id: u32) -> i32 {
        let next = self.level(id) + 1;
        self.costs.get(&(id, next)).map_or(0, |v| v.0)
    }

    /// `GetUpgradeWoodCost`（查 `level + 1`；D14）。
    pub fn wood_cost(&self, id: u32) -> i32 {
        let next = self.level(id) + 1;
        self.costs.get(&(id, next)).map_or(0, |v| v.1)
    }
}

/// 英雄 4CC 判定（`((id >> 24) - 'A') <= 25`；E-0330 Q3.3）。
pub fn is_hero_id(id: u32) -> bool {
    ((id >> 24).wrapping_sub(FREE_HERO_START)) <= 25
}

/// `GetUnitGoldCost`：英雄且免费英雄数 `>= 1` → 返 `0`，否则查基价（D08–D10）。
pub fn unit_gold_cost(cost: &CostBook, ai: &AiPlayerState, id: u32) -> i32 {
    unit_gold_cost_free(cost, ai.free_heroes, id)
}

/// 同上（显式 `free_heroes` 形，避免 `&mut ai` 借用冲突）。
pub fn unit_gold_cost_free(cost: &CostBook, free_heroes: i32, id: u32) -> i32 {
    if is_hero_id(id) && free_heroes >= 1 {
        return 0;
    }
    cost.unit_gold(id)
}

/// `GetUnitWoodCost`：同英雄免费槽门（D08–D10）。
pub fn unit_wood_cost(cost: &CostBook, ai: &AiPlayerState, id: u32) -> i32 {
    unit_wood_cost_free(cost, ai.free_heroes, id)
}

/// 同上（显式 `free_heroes` 形）。
pub fn unit_wood_cost_free(cost: &CostBook, free_heroes: i32, id: u32) -> i32 {
    if is_hero_id(id) && free_heroes >= 1 {
        return 0;
    }
    cost.unit_wood(id)
}

/// `GetUnitBuildTime`：非英雄查表；英雄走 `GetHeroBuildTime`（区分训练/祭坛复活）。
pub fn unit_build_time(cost: &CostBook, id: u32, altar: bool) -> i32 {
    if is_hero_id(id) && altar {
        cost.hero_altar_time.get(&id).copied().unwrap_or(0)
    } else {
        cost.unit_build_time(id)
    }
}

/// `GetUnitCount = CountQueued(id) + GetTechCount(id, 0x36)`（D11）。
pub fn unit_count(queued: i32, tech_0x36: i32) -> i32 {
    queued + tech_0x36
}

/// `GetUnitCountDone = GetTechCount(id, 0x30)`（D12）。
pub fn unit_count_done(tech_0x30: i32) -> i32 {
    tech_0x30
}

/// `GetPlayerUnitTypeCount`：玩家无效 → `0`，否则 `GetTechCount(id, 0x36)`（D13）。
pub fn player_unit_type_count(player_valid: bool, tech_0x36: i32) -> i32 {
    if player_valid {
        tech_0x36
    } else {
        0
    }
}

/// `GetTownUnitCount = CountQueued(id) + CountTownUnits(id, town, only_done)`（E-0330 Q3.3）。
pub fn town_unit_count(queued: i32, town_units: i32) -> i32 {
    queued + town_units
}

/// `TownHasHall`／`TownHasMine` 的城镇索引门（`town <= 3` **无符号**；D15/D16）。
pub fn town_in_range(town: i32) -> bool {
    (town as u32) < AI_TOWN_SLOTS as u32
}

/// `SetProduce` 三路分流（`AddProduce` 内部分派）：`peon != 0` → 扩张（town=-1）；
/// `IsBuilding(id)` → 建造；否则训练（E-0330 Q3.2）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProduceRoute {
    /// 扩张（`SetExpansion`，`town = -1`）。
    Expansion,
    /// 建筑（`0x6f8a06c0` 放建筑入口）。
    Build,
    /// 训练（`0x6f8a0430`）。
    Train,
}

/// `AddProduce` 三路分流判定。
pub fn produce_route(peon: i32, is_building: bool) -> ProduceRoute {
    if peon != 0 {
        ProduceRoute::Expansion
    } else if is_building {
        ProduceRoute::Build
    } else {
        ProduceRoute::Train
    }
}

/// `HarvestGold`／`HarvestWood` 的 `peons <= 0` 早退门（D05）。
///
/// 返回 `Some((town, peons, is_gold))`＝应下发 `AddHarvest`；`None`＝早退。
pub fn harvest_gate(town: i32, peons: i32, is_gold: bool) -> Option<(i32, i32, u32)> {
    if peons <= 0 {
        None
    } else {
        Some((town, peons, u32::from(is_gold)))
    }
}

/// `AddHarvest` 的城镇上界门（`town > 3` 无符号早退；E-0330 Q3.1）。
pub fn add_harvest_town_ok(town: i32) -> bool {
    town_in_range(town)
}

/// `SetProduce` 循环语义：`qty == 0` 立即返 `1`；否则循环 `qty` 次任一返 `0`
/// 短路返 `0`，全过返 `1`（D01–D03）。
///
/// `add_produce` 返回该次 `AddProduce` 的布尔结果。
pub fn set_produce(qty: i32, mut add_produce: impl FnMut() -> bool) -> bool {
    if qty == 0 {
        return true;
    }
    for _ in 0..qty {
        if !add_produce() {
            return false;
        }
    }
    true
}

/// `SetUpgrade`：派单后**恒返 `false`**（外层丢弃 `AddUpgrade` 的 `eax`；
/// E-0330 Q3.2 / D04）。
pub fn set_upgrade(add_upgrade: impl FnOnce() -> bool) -> bool {
    let _ = add_upgrade();
    false
}

/// `TownWithMine` 种族分流（`[CPlayerWar3+0x260]`；E-0330 Q3.4 / D18）。
///
/// 返回命中城镇索引，或 `-1`。判定需要城镇/矿的存活与非建造位。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TownMineProbe {
    pub hall_alive: bool,
    /// 大厅 `+0x5c & 0x2000000`（建造中）。
    pub hall_building: bool,
    pub mine_alive: bool,
    pub mine_building: bool,
    /// 主金矿 fourCC。
    pub mine_id: u32,
}

/// 种族码（`[CPlayerWar3+0x260]`）：1 Human / 2 Orc / 3 Undead / 4 NightElf。
pub fn town_with_mine(race: i32, towns: &[Option<TownMineProbe>]) -> i32 {
    for (i, probe) in towns.iter().enumerate().take(AI_TOWN_SLOTS) {
        let Some(p) = probe else { continue };
        if !p.mine_alive || p.mine_building {
            continue;
        }
        let ok = match race {
            1 | 2 => p.hall_alive && !p.hall_building,
            4 => p.mine_id == crate::world_runtime::ai::FOURCC_ENTANGLED_GOLD_MINE,
            3 => true,
            _ => false,
        };
        if ok {
            return i as i32;
        }
    }
    -1
}

/// `GetMinesOwned`／`GetGoldOwned` 汇总（全部 4 城 × 2 矿槽；D17）。
///
/// `mines` 每项＝(是否非空, 剩余金量)。
pub fn mines_and_gold(towns: &[[Option<i32>; 2]]) -> (i32, i32) {
    let mut mines = 0;
    let mut gold = 0;
    for t in towns {
        for m in t {
            if let Some(left) = m {
                mines += 1;
                gold += left;
            }
        }
    }
    (mines, gold)
}

/// `GetExpansionX/Y`：无扩张返 `-1`（`0x6fbb81d0 = -1.0f` 转整）；否则读坐标
/// （E-0330 Q3.4）。
pub fn expansion_xy(spot: Option<(f32, f32)>) -> (i32, i32) {
    match spot {
        Some((x, y)) => (x as i32, y as i32),
        None => (-1, -1),
    }
}
