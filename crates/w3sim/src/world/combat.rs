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

use crate::entity::{Projectile, TargetRef, Windup};
use crate::{AttackType, EntityId, SimEvent, TYPE_MULTIPLIER};

use super::{dist, Act, World};

/// 一笔待结算伤害（弹道到达或近战出手；raw = 掷骰后未减免值）。
/// 目标可以是破坏物（普攻杀树，G2 攻击目标臂）——攻击类型字段对树
/// 无效（直扣口径），携带只为四元组同型
type Hit = (EntityId, TargetRef, u32, AttackType); // (攻击者, 目标, raw 伤害, 攻击类型)

/// 出手节奏除数（第一百九十二刀）：装备攻速加成 × 减速保留系数。
///
/// 两因子都只决定「动画/间隔多快」，故与 107 刀既有口径一致按**乘法**
/// 复合（`(1 + IAS) × 保留系数`）——原版引擎是 IAS 加法合成
/// （`1 + ΣIAS − Σ减速`），乘法口径对「同时有攻速装备与减速光环」的单位
/// 会略慢于原版，**假设档记于 acceptance 余量**（与 agi 攻速的出生缩放
/// 早已同乘，先例一致）。除数恒 > 0：IAS 在
/// [`crate::World::set_attack_speed_bonus`] 钳到 ≥ −0.8，保留系数取 (0,1]
fn swing_divisor(e: &crate::Entity) -> f64 {
    let slow = e
        .slow
        .and_then(|(_, a, _)| a)
        .map_or(1.0, |f| if f > 0.0 { f.min(1.0) } else { 1.0 });
    (1.0 + f64::from(e.attack_speed_bonus)) * f64::from(slow)
}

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
        let tref = world.projectiles[i].target;
        // 目标死亡或已被清理 → 消散（remove 保序：Vec 序 = 发射序 = 哈希序）；
        // 树目标同语义（树被砍倒/烧毁 = 消散无伤害），位置取静态表原值
        let tpos = match tref {
            TargetRef::Unit(tid) => world
                .entity(tid)
                .filter(|t| t.is_alive())
                .map(|t| (t.x, t.y)),
            TargetRef::Tree(d) => world
                .destructibles
                .get(d as usize)
                .filter(|t| t.alive)
                .map(|t| (t.x, t.y)),
        };
        let Some((tx, ty)) = tpos else {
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
            // 到达：raw 伤害与攻击类型用发射时快照（攻击者可能已不在场）
            let (sid, dmg, atk) = {
                let p = &world.projectiles[i];
                (p.source, p.damage, p.attack_type)
            };
            world.projectiles.remove(i);
            arrivals.push((sid, tref, dmg, atk));
            continue;
        }
        let p = &mut world.projectiles[i];
        p.x += dx / d * speed;
        p.y += dy / d * speed;
        i += 1;
    }
    arrivals
}

/// windup 起手/推进/出手。返回本 tick 的近战出手（远程已发射弹道，不入列）。
/// 树目标（`Act::AttackTreeAt`，普攻杀树）走同一状态机：起手/推进/重起
/// 语义与单位目标逐条同构，仅出手判定与结算路由分臂
fn advance_windups(world: &mut World, acts: &[Act]) -> Vec<Hit> {
    let mut melee: Vec<Hit> = Vec::new();
    for (i, act) in acts.iter().enumerate() {
        // 攻击意图的目标（单位下标或破坏物下标）；非攻击意图（目标出逃变
        // Follow / 死亡变 Stand / 新指令）= 取消挥击
        let unit_j = match *act {
            Act::AttackAt(j) => Some(j),
            Act::AttackTreeAt(_) => None,
            _ => {
                world.entities[i].windup = None;
                continue;
            }
        };
        let tree_k = match *act {
            Act::AttackTreeAt(k) => Some(k),
            _ => None,
        };
        let (both_alive, ready, tref, cur, attack_point) = {
            let e = &world.entities[i];
            // 起手 windup ÷ 出手节奏除数（107 刀减速 + 192 刀装备攻速，
            // 动画缩放口径——与 agi 攻速的出生缩放同向复合）
            let divisor = swing_divisor(e);
            let ap = ((f64::from(e.profile.attack_point) / divisor) + 0.5) as u32;
            match (unit_j, tree_k) {
                // 决策拍已过存活闸，此处再校一次（防御面：坏 act 不得炸世界）
                (Some(j), _) => {
                    let t = &world.entities[j];
                    (
                        e.is_alive() && t.is_alive(),
                        e.cooldown == 0,
                        TargetRef::Unit(t.id),
                        e.windup,
                        ap,
                    )
                }
                (_, Some(k)) => {
                    let tree_alive = world.destructibles.get(k).is_some_and(|d| d.alive);
                    (
                        e.is_alive() && tree_alive,
                        e.cooldown == 0,
                        TargetRef::Tree(k as u32),
                        e.windup,
                        ap,
                    )
                }
                _ => continue,
            }
        };
        if !both_alive || !ready {
            continue; // 冷却中不挥击（windup 与冷却互斥：出手即清 windup 设冷却）
        }
        match cur {
            // 同目标推进；目标变更（`_` 臂）= 重起，旧进度作废
            Some(w) if w.target == tref => {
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
                    target: tref,
                    remaining: attack_point,
                });
                if attack_point > 0 {
                    continue; // 本 tick 只起手
                }
            }
        }
        match (unit_j, tree_k) {
            (Some(j), _) => release(world, i, j, &mut melee),
            (_, Some(k)) => release_tree(world, i, k, &mut melee),
            _ => {}
        }
    }
    melee
}

/// 出手：判定通过 → 掷骰 → 近战入 pending / 远程发射弹道；判定失败 → 取消不耗冷却
fn release(world: &mut World, i: usize, j: usize, melee: &mut Vec<Hit>) {
    let (sid, tid, def, profile, ex, ey, ok, dice, sides, atk) = {
        let e = &world.entities[i];
        let t = &world.entities[j];
        let ok = t.is_attackable() && dist(e, t) <= e.definition().range;
        let (dice, sides) = e
            .unit_definition
            .map_or((0, 0), |d| (d.damage_dice, d.damage_sides));
        (
            e.id,
            t.id,
            e.definition(),
            e.profile,
            e.x,
            e.y,
            ok,
            dice,
            sides,
            e.attack_type(),
        )
    };
    world.entities[i].windup = None;
    if !ok {
        return; // 出手判定失败：目标逃出射程/已亡——冷却不耗、不掷骰
    }
    // 出手破隐（3.8 v1）：判定通过真正出手才暴露——挥击中止不破隐
    // （DotA 同构：取消攻击不破 invis）。破隐窗口内再出手 = 重置计时
    let recloak_ticks = world.recloak_ticks;
    let attacker = &mut world.entities[i];
    if attacker.invisible || attacker.recloak.is_some() {
        attacker.invisible = false;
        attacker.recloak = Some(recloak_ticks);
    }
    // 掷骰（原版 GetRandomInt(1,sides) 同映射逐骰真分布）：base.damage 已含
    // 骰数下限（min = base+骰数），故加 Σ(骰值-1)；无定义/无骰 = 恒定下限
    let raw = def.damage + (0..dice).map(|_| world.rng.die(sides) - 1).sum::<u32>();
    // 暴击掷骰（本刀，136 刀数据面的消费）：与伤害骰同点同消费序（攻击者
    // id 序——3.6a 纪律）。PRD 判定（连败计数加成），掷中 raw ×= multiplier
    // **在减免前**（引擎口径假设档）；掷骰只消耗在有暴击画像的单位上
    // （骰子同款——消费依赖世界态，同命令流必同序列）
    let raw = match def.crit {
        Some(c) => {
            let die = world.rng.die(1_000_000);
            let (proc, streak) = prd_roll(die, c.chance, world.entities[i].crit_streak);
            world.entities[i].crit_streak = streak;
            if proc {
                ((raw as f32) * c.multiplier).round().min(u32::MAX as f32) as u32
            } else {
                raw
            }
        }
        None => raw,
    };
    // 幻象输出率（幻象切片②）：源为幻象且倍率已设（>0）时缩放最终出手
    // 伤害——melee/弹道两路同源单点。倍率真值锚 = DotA mirror 族 DataB
    // （probe_mirror_data 定案，真值记 entity.rs 字段 doc）；0.0 = 未设
    // 不缩放。链位假设档：骰/暴击之后取链尾单乘（引擎幻象率与骰暴链序
    // 无实证；乘法可交换只差取整边沿——与暴击链取整口径同风格）
    let raw = {
        let a = &world.entities[i];
        if a.illusion && a.illus_dmg_mult > 0.0 {
            ((raw as f32 * a.illus_dmg_mult) + 0.5)
                .floor()
                .min(u32::MAX as f32) as u32
        } else {
            raw
        }
    };
    // BAT 自出手起算（攻速减速 107 刀 + 装备攻速 192 刀：÷ 出手节奏除数
    // ——出手间隔随减速拉长、随 IAS 缩短，与出生 agi 缩放同向复合；后摇
    // 同系数——动画整体缩放口径）
    let divisor = swing_divisor(&world.entities[i]);
    world.entities[i].cooldown = ((f64::from(def.cooldown) / divisor) + 0.5) as u32;
    world.entities[i].backswing = ((f64::from(profile.backswing_ticks) / divisor) + 0.5) as u32;
    // 非正弹道速度按即时命中处理（防御面：坏数据不得令弹道永飞）
    match profile.projectile.filter(|&s| s > 0.0) {
        None => melee.push((sid, TargetRef::Unit(tid), raw, atk)),
        Some(speed) => {
            let seq = world.next_projectile_seq;
            world.next_projectile_seq += 1;
            world.projectiles.push(Projectile {
                seq,
                source: sid,
                target: TargetRef::Unit(tid),
                x: ex,
                y: ey,
                speed,
                damage: raw,
                attack_type: atk,
            });
        }
    }
}

/// 树目标出手（普攻杀树，G2 攻击目标臂）：判定/掷骰/冷却与单位侧同管道，
/// 分臂点只有三处——判定读破坏物表（存活 + 距离）、**暴击 PRD 不掷**
/// （假设档：暴击是单位对单位的暴击画像语义；掷与不掷都由世界态唯一
/// 决定，序列确定性不变）、结算 raw 直扣（见 `apply` 树臂）
fn release_tree(world: &mut World, i: usize, k: usize, melee: &mut Vec<Hit>) {
    let (sid, def, profile, ex, ey, ok, dice, sides) = {
        let e = &world.entities[i];
        // 距离走平方比较（§5.5 无 sqrt，apply_area 半径同款）——出手时刻
        // 攻击者位置对树（固定点）的射程判定；口径与单位侧 dist() 的
        // sqrt 比较在边界 ulp 上可能相异，**树/单位各自决策拍与出手拍
        // 同口径**（本函数与决策拍树分支同为平方）即无自体不一致
        let ok = world.destructibles.get(k).is_some_and(|d| {
            let (dx, dy) = (d.x - e.x, d.y - e.y);
            let r = e.definition().range;
            d.alive && dx * dx + dy * dy <= r * r
        });
        let (dice, sides) = e
            .unit_definition
            .map_or((0, 0), |d| (d.damage_dice, d.damage_sides));
        (e.id, e.definition(), e.profile, e.x, e.y, ok, dice, sides)
    };
    world.entities[i].windup = None;
    if !ok {
        return; // 出手判定失败：树已倒/逃出射程——冷却不耗、不掷骰
    }
    // 出手破隐（与单位目标同语义：攻击任何目标都暴露）
    let recloak_ticks = world.recloak_ticks;
    let attacker = &mut world.entities[i];
    if attacker.invisible || attacker.recloak.is_some() {
        attacker.invisible = false;
        attacker.recloak = Some(recloak_ticks);
    }
    // 掷骰（单位侧同款映射）+ 幻象缩放置走（伤害口径与目标类型无关）；
    // 暴击 PRD 对树不掷（见函数 doc 假设档）
    let raw = def.damage + (0..dice).map(|_| world.rng.die(sides) - 1).sum::<u32>();
    let raw = {
        let a = &world.entities[i];
        if a.illusion && a.illus_dmg_mult > 0.0 {
            ((raw as f32 * a.illus_dmg_mult) + 0.5)
                .floor()
                .min(u32::MAX as f32) as u32
        } else {
            raw
        }
    };
    // 冷却/后摇与单位侧同管道（树不打折——BAT 是攻击者属性）
    let divisor = swing_divisor(&world.entities[i]);
    world.entities[i].cooldown = ((f64::from(def.cooldown) / divisor) + 0.5) as u32;
    world.entities[i].backswing = ((f64::from(profile.backswing_ticks) / divisor) + 0.5) as u32;
    // 弹道/近战分臂同单位侧；树在飞弹道追踪固定点，树倒即消散
    let tref = TargetRef::Tree(k as u32);
    match profile.projectile.filter(|&s| s > 0.0) {
        None => melee.push((sid, tref, raw, world.entities[i].attack_type())),
        Some(speed) => {
            let seq = world.next_projectile_seq;
            world.next_projectile_seq += 1;
            let atk = world.entities[i].attack_type();
            world.projectiles.push(Projectile {
                seq,
                source: sid,
                target: tref,
                x: ex,
                y: ey,
                speed,
                damage: raw,
                attack_type: atk,
            });
        }
    }
}

/// 合并结算：pending 内的伤害同 tick 同时生效（v0 语义原样：结算量按剩余血
/// 封顶、过量伤害不再发 Damage/Died、互杀双方都落地）；结算前先过减免。
/// 树目标（普攻杀树）**raw 直扣**不走减免——假设档：破坏物无甲/类型
/// 乘数面（`UnitDamageTarget` widget 臂 amount 直扣先例；树 hp 50 任意
/// 英雄普攻一击即倒与 DotA 体感一致），REA/真机定案前记档；死亡迁移/
/// 死亡集/寻路翻格全由 [`World::damage_destructible`] 单源处理，不发
/// 单位侧 Damage/Died 事件（树倒下行由 server kill 台账随流，G3）
fn apply(world: &mut World, pending: &[Hit], events: &mut Vec<SimEvent>) {
    for &(sid, tref, raw, atk) in pending {
        match tref {
            TargetRef::Tree(d) => {
                let _ = world.damage_destructible(d, raw as f32);
            }
            TargetRef::Unit(tid) => {
                let Some(t) = world.entity(tid) else {
                    continue;
                };
                // impact 时刻取目标现甲（buff 改甲在飞行途中生效——war3 同构）
                let (armor, armor_type) = (t.armor_value(), t.armor_type());
                let dmg = reduce(raw, atk, armor, armor_type);
                events.extend(world.damage_unit(sid, tid, dmg as f32));
            }
        }
    }
}

/// 减免结算：round(raw × 类型乘数 × 护甲值乘数)，raw ≥ 1 时下限 1。
/// **假设而非实证**（记此处待真机探针定案）：取整方向取 round-half-up、
/// 下限 1 钳制——社区口径只说「取整到整数」，方向未指明。
fn reduce(raw: u32, atk: AttackType, armor: f32, armor_type: crate::ArmorType) -> u32 {
    if raw == 0 {
        return 0;
    }
    let tm = TYPE_MULTIPLIER[atk.tag() as usize][armor_type.tag() as usize];
    let f = raw as f32 * tm * armor_multiplier(armor);
    let r = (f + 0.5).floor().max(1.0);
    r as u32
}

/// 护甲值乘数（社区定案公式）：A ≥ 0 → 1 - 0.06A/(1+0.06A)；A < 0 →
/// 2 - 0.94^(-A)。负甲指数**迭代乘法**（powf/powi 在 §5.5 禁用清单）；
/// 指数 = ceil(-A) 封顶 2000（0.94^2000 已下溢饱和，防病态循环——假设档）
fn armor_multiplier(armor: f32) -> f32 {
    if armor >= 0.0 {
        let x = 0.06 * armor;
        1.0 - x / (1.0 + x)
    } else {
        let k = ((-armor).ceil() as u32).min(2000);
        let mut pow = 1.0f32;
        for _ in 0..k {
            pow *= 0.94;
        }
        2.0 - pow
    }
}

#[cfg(test)]
mod tests;

// —— 暴击 PRD（本刀；数据半边 136 刀：w3objdata 暴击族指纹门 × crit(lv)）——

/// PRD 常数表（社区广引值——war3 伪随机分布分析口径；**假设档**：表值
/// 与「名义概率向上取最近 5% 档」的取档方式均未真机实证，挂真机终审）。
/// 序 = 5%,10%,…,100% 共 20 档；第 k 次尝试（自上次触发起）的瞬时概率
/// = min(1, C × k)——连败越久越容易触发，长程期望回到名义概率
const PRD_C: [f32; 20] = [
    0.00380, 0.01475, 0.03221, 0.05570, 0.08475, 0.11895, 0.15801, 0.20155, 0.24892, 0.30210,
    0.36040, 0.42265, 0.48113, 0.57143, 0.66667, 0.75000, 0.87500, 0.90000, 0.95000, 1.0,
];

/// 名义概率 → 档位常数 C（0 以下 = 永不触发；>1 钳 100%）
fn prd_c(chance: f32) -> f32 {
    if chance <= 0.0 {
        return 0.0;
    }
    let idx = (chance * 20.0).ceil().clamp(1.0, 20.0) as usize - 1;
    PRD_C[idx]
}

/// 一次暴击判定（纯函数——确定性单测的靶面）：
/// `die` = rng.die(1_000_000)（1..=1e6），`streak` = 连败计数。
/// 触发 → (true, 0)；未触发 → (false, min(streak+1, 1000))
pub(crate) fn prd_roll(die: u32, chance: f32, streak: u16) -> (bool, u16) {
    let k = u32::from(streak) + 1;
    let threshold = (prd_c(chance) * k as f32).min(1.0) * 1_000_000.0;
    if die <= threshold as u32 {
        (true, 0)
    } else {
        (false, (streak + 1).min(1000))
    }
}
