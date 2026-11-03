//! 战斗拍 —— 攻击时序状态机 + 弹道推进 + 同 tick 合并结算。
//!
//! v1 攻击循环三段（时序画像 [`crate::AttackProfile`]，默认即时近战 = v0 行为）：
//! - **起手**：决策拍给出 AttackAt 且冷却为 0 → 进入 windup，倒计时
//!   `attack_point` tick（0 = 即时出手）；挥击中单位止步（移动拍闸）。
//! - **出手**：倒计时归零那一刻判定目标存活且在射程 → 近战入 pending /
//!   远程发射弹道（速度/伤害发射时快照）；判定失败 = 取消，**不耗冷却**。
//! - **冷却**：自出手起算 BAT（timers 拍的逐 tick 递减不变）。
//!
//! **假设而非实证**（记此处待探针地图定案）：
//! - backswing 折叠进 cooldown——v1 无"取消后摇提前下一击"语义；
//! - 出手判定用出手时刻的位置（目标在 windup 期间逃出射程 → 取消）；
//! - 目标变更（新指令/索敌换目标）= 重起 windup，旧进度作废；
//! - 弹道追踪（homing）：每 tick 朝目标**当前位置**飞；途中目标死亡/被清理
//!   → 消散无伤害；攻击者死亡**不召回**（war3 同构）。
//!
//! 同 tick 的弹道到达 + 近战出手合并成一份 pending 统一结算——"同 tick 伤害
//! 同时生效"不变式与 v0 逐位同构（默认即时画像下事件序亦与 v0 相同：pending
//! 按攻击者 id 序入列）。顺序：先推进在飞弹道（消费移动后的位置），再处理
//! 本 tick 出手——本 tick 发射的弹道下一次弹道拍才开始移动。

use crate::entity::{Projectile, Windup};
use crate::{EntityId, SimEvent};

use super::{dist, Act, World};

/// 一笔待结算伤害（弹道到达或近战出手）
type Hit = (EntityId, EntityId, u32); // (攻击者, 目标, 伤害)

/// 战斗拍入口（[`World::step`] 移动拍之后调用）
pub(crate) fn resolve(world: &mut World, acts: &[Act], events: &mut Vec<SimEvent>) {
    let mut pending = advance_projectiles(world);
    pending.extend(advance_windups(world, acts));
    apply(world, &pending, events);
}

/// 弹道拍：逐弹道（发射序）追踪目标当前位置；到达收进 pending，目标亡则消散
fn advance_projectiles(world: &mut World) -> Vec<Hit> {
    let mut arrivals = Vec::new();
    let mut i = 0;
    while i < world.projectiles.len() {
        let tid = world.projectiles[i].target;
        // 目标死亡或已被清理 → 消散（remove 保序：Vec 序 = 发射序 = 哈希序）
        let Some((tx, ty)) = world
            .entity(tid)
            .filter(|t| t.is_alive())
            .map(|t| (t.x, t.y))
        else {
            world.projectiles.remove(i);
            continue;
        };
        let (px, py, speed) = {
            let p = &world.projectiles[i];
            (p.x, p.y, p.speed)
        };
        let (dx, dy) = (tx - px, ty - py);
        let d = (dx * dx + dy * dy).sqrt();
        if d <= speed {
            // 到达：伤害用发射时快照（攻击者可能已不在场）
            let (sid, dmg) = {
                let p = &world.projectiles[i];
                (p.source, p.damage)
            };
            world.projectiles.remove(i);
            arrivals.push((sid, tid, dmg));
            continue;
        }
        let p = &mut world.projectiles[i];
        p.x += dx / d * speed;
        p.y += dy / d * speed;
        i += 1;
    }
    arrivals
}

/// windup 起手/推进/出手。返回本 tick 的近战出手（远程已发射弹道，不入列）
fn advance_windups(world: &mut World, acts: &[Act]) -> Vec<Hit> {
    let mut melee: Vec<Hit> = Vec::new();
    for (i, act) in acts.iter().enumerate() {
        let Act::AttackAt(j) = *act else {
            // 无攻击意图（目标出逃变 Follow / 死亡变 Stand / 新指令）= 取消挥击
            world.entities[i].windup = None;
            continue;
        };
        let (both_alive, ready, tid, cur, attack_point) = {
            let e = &world.entities[i];
            let t = &world.entities[j];
            (
                e.is_alive() && t.is_alive(),
                e.cooldown == 0,
                t.id,
                e.windup,
                e.profile.attack_point,
            )
        };
        if !both_alive || !ready {
            continue; // 冷却中不挥击（windup 与冷却互斥：出手即清 windup 设冷却）
        }
        match cur {
            // 同目标推进；目标变更（`_` 臂）= 重起，旧进度作废
            Some(w) if w.target == tid => {
                if w.remaining > 0 {
                    let w = world.entities[i].windup.as_mut().expect("cur 为 Some");
                    w.remaining -= 1;
                    if w.remaining > 0 {
                        continue;
                    }
                }
            }
            _ => {
                world.entities[i].windup = Some(Windup {
                    target: tid,
                    remaining: attack_point,
                });
                if attack_point > 0 {
                    continue; // 本 tick 只起手
                }
            }
        }
        release(world, i, j, &mut melee);
    }
    melee
}

/// 出手：判定通过 → 近战入 pending / 远程发射弹道；判定失败 → 取消不耗冷却
fn release(world: &mut World, i: usize, j: usize, melee: &mut Vec<Hit>) {
    let (sid, tid, def, profile, ex, ey, ok) = {
        let e = &world.entities[i];
        let t = &world.entities[j];
        let ok = t.is_alive() && dist(e, t) <= e.definition().range;
        (e.id, t.id, e.definition(), e.profile, e.x, e.y, ok)
    };
    world.entities[i].windup = None;
    if !ok {
        return; // 出手判定失败：目标逃出射程/已亡——冷却不耗
    }
    world.entities[i].cooldown = def.cooldown; // BAT 自出手起算
                                               // 非正弹道速度按即时命中处理（防御面：坏数据不得令弹道永飞）
    match profile.projectile.filter(|&s| s > 0.0) {
        None => melee.push((sid, tid, def.damage)),
        Some(speed) => {
            let seq = world.next_projectile_seq;
            world.next_projectile_seq += 1;
            world.projectiles.push(Projectile {
                seq,
                source: sid,
                target: tid,
                x: ex,
                y: ey,
                speed,
                damage: def.damage,
            });
        }
    }
}

/// 合并结算：pending 内的伤害同 tick 同时生效（v0 语义原样：结算量按剩余血
/// 封顶、过量伤害不再发 Damage/Died、互杀双方都落地）
fn apply(world: &mut World, pending: &[Hit], events: &mut Vec<SimEvent>) {
    for &(sid, tid, dmg) in pending {
        let Some(t) = world.entity_mut(tid) else {
            continue;
        };
        let was_alive = t.is_alive();
        let amount = dmg.min(t.hp); // 结算量按剩余血封顶（事件与血量一致）
        t.hp = t.hp.saturating_sub(dmg);
        if amount > 0 {
            events.push(SimEvent::Damage {
                source: sid,
                target: tid,
                amount,
            });
        }
        if was_alive && t.hp == 0 {
            events.push(SimEvent::Died {
                unit: tid,
                killer: Some(sid),
            });
        }
    }
}

#[cfg(test)]
mod tests;
