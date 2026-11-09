//! AOre 重生域（⑪ G6 复活链 sim 腿，2026-11-09）：拥有 Reincarnation
//! 类技的单位死亡 → 延迟 N 秒（DataA1；A29M=140/A2XL=180 真档语料锁
//! 见 w3objdata tests/reincarn_corpus.rs）→ 原地满血满魔重生。
//!
//! 机制对齐原版：**复活动作在引擎侧**（技能行为），脚本只做 UI（DotA
//! 真图 BRO 纯 leaderboard 倒数 + BQO==2 挪尸——勘察定案见 GAMEPLAY
//! §四 G6 行）。分两账：
//! - `death_snapshots`：清理拍死者快照（**一律入账**——重生裁决权在
//!   桥：册里有 code==AOre 技即 start，否则 drop。世界零技能知识，
//!   「世界不拥有物品/技能册」纪律不动）。容量 64 挤最旧（英雄+信使
//!   量级远低；无桥裁决的纯 sim 局防积压）；
//! - `reincarnations`：重生台账（快照+剩余 tick），timers 拍递减，
//!   归零复活——**EntityId 复用**（「复活 id 不变」既有纪律，句柄/
//!   客户端投影零重映射），实体按 id 序插回（entities 升序纪律）。
//!
//! 复位口径（死亡快照 → 重生态）：hp/mana 拉满、life_offset/regen_acc
//! 清零、战斗态（attack/windup/backswing/cooldown/cast）清、移动令
//! （goal/path）与姿态（hold/patrol）清（引擎重生=站桩待命）、
//! buff 族（buffs/invis_buffs/slow）散、变身（morph）回归本体——
//! ability_cds **保留**（冷却不因死亡重置的引擎口径，假设档）。
//!
//! 挪尸钩（`set_death_position`）：DotA BRO 在倒数剩 2s 时
//! SetUnitPosition 挪尸至泉——桥侧 relocate 对已出表实体改写快照
//! 坐标，重生落位语义与原版一致（尸位重生）。
//!
//! v1 边界（假设档记档）：脚本 KillUnit/despawn 路径**不**入快照
//! （脚本显式移除非战斗死亡——重生只挂战斗击杀）；重生不触发死亡/
//! 出生事件族增量外的额外事件（下游差分自然携带——死亡拍发过 Died，
//! 重生拍实体复活进 units 差分）。真机终审项：重生后尸体消失时点/
//! 重生特效（XOre）归表现层。

use crate::entity::Entity;
use crate::EntityId;

use super::World;

/// 死亡快照账上限（挤最旧）
const SNAPSHOT_CAP: usize = 64;

impl World {
    /// 桥裁决入口：死者入重生台账（延迟 tick）。快照缺席（已被挤出/
    /// 非战斗死亡路径）如实 false。
    pub fn start_reincarnation(&mut self, id: EntityId, delay_ticks: u32) -> bool {
        let Some(snapshot) = self.death_snapshots.remove(&id) else {
            return false;
        };
        self.reincarnations.insert(id, (snapshot, delay_ticks));
        true
    }

    /// 桥裁决负档：无重生语义的死者释放快照（容量守卫的主动面）。
    pub fn drop_death_snapshot(&mut self, id: EntityId) {
        self.death_snapshots.remove(&id);
    }

    /// 挪尸钩：改写死者快照坐标（BRO 倒数剩 2s SetUnitPosition 同径）。
    /// 命中重生台账或快照账任一即生效（倒数中途脚本仍可挪）。
    pub fn set_death_position(&mut self, id: EntityId, x: f32, y: f32) -> bool {
        if let Some((snapshot, _)) = self.reincarnations.get_mut(&id) {
            snapshot.x = x;
            snapshot.y = y;
            return true;
        }
        if let Some(snapshot) = self.death_snapshots.get_mut(&id) {
            snapshot.x = x;
            snapshot.y = y;
            return true;
        }
        false
    }

    /// 重生台账只读面（观测/测试）
    pub fn reincarnation_of(&self, id: EntityId) -> Option<u32> {
        self.reincarnations.get(&id).map(|(_, r)| *r)
    }

    /// 清理拍调用（world.rs retain 段）：死者快照入账（容量挤最旧）
    pub(crate) fn snapshot_dead(&mut self, dead: Entity) {
        if self.death_snapshots.len() >= SNAPSHOT_CAP {
            if let Some(oldest) = self.death_snapshots.keys().next().copied() {
                self.death_snapshots.remove(&oldest);
            }
        }
        self.death_snapshots.insert(dead.id, dead);
    }

    /// 复活：复位战斗/姿态/buff 族后按 id 序插回实体表
    fn revive(snapshot: Entity) -> Entity {
        let mut e = snapshot;
        let def = e.definition();
        e.hp = def.max_hp;
        e.life_offset = 0.0;
        e.regen_acc = 0.0;
        e.mana = e.unit_definition.map_or(e.mana, |d| d.max_mana);
        e.attack = None;
        e.windup = None;
        e.backswing = 0;
        e.cooldown = 0;
        e.cast = None;
        e.goal = None;
        e.path.clear();
        e.hold = None;
        e.patrol = None;
        e.recloak = None;
        e.buffs.clear();
        e.invis_buffs.clear();
        e.invisible = e.invisible && !e.invis_buffs.is_empty();
        e.slow = None;
        // 变身死亡打断：回归本体定义（快照态的 revert 是施法前快照；
        // None = 本体无目录定义，保持现状定义）
        if let Some(m) = e.morph.take() {
            if let Some(revert) = m.revert {
                e.hp = revert.base.max_hp;
                e.unit_definition = Some(revert);
            }
        }
        e
    }
}

/// timers 拍（morph::tick 同段）：递减归零复活——按 id 序插回
pub(crate) fn tick(world: &mut World) {
    let due: Vec<EntityId> = world
        .reincarnations
        .iter_mut()
        .filter_map(|(id, (_, r))| {
            *r = r.saturating_sub(1);
            (*r == 0).then_some(*id)
        })
        .collect();
    for id in due {
        if let Some((snapshot, _)) = world.reincarnations.remove(&id) {
            let e = World::revive(snapshot);
            // entities 升序纪律：按 id 二分插回（复活 id 复用）
            let at = world.entities.partition_point(|x| x.id < id);
            world.entities.insert(at, e);
        }
    }
}
