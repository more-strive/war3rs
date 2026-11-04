//! 击杀 XP 授予域（3.5 提交 2，melee 口径）——授予表、分摊圈与
//! [`WorldBackend::xp_grants`]。测试随域走（白盒：出生信息表 +
//! 分摊名单直断）。

use super::WorldBackend;

/// melee 默认授予表（按被杀单位等级 1..=10，下标 0 基）。社区资料两说
/// （warcraft3.info 全表在图片里），25/40/65… 为主流记忆——**假设档**，
/// 终审挂 4.3 真机录像回归；>10 级用末值，0 级（无目录/占位）不授予
pub(crate) const XP_AWARD: [i32; 10] = [25, 40, 65, 105, 165, 260, 410, 640, 950, 1250];

/// 引擎分摊圈默认（warcraft3.info 文本实证：melee 默认 1200）
pub(crate) const DEFAULT_XP_RANGE: f32 = 1200.0;

fn xp_award(level: u32) -> i32 {
    if level == 0 {
        0
    } else {
        XP_AWARD[(level.min(10) - 1) as usize]
    }
}

impl WorldBackend {
    /// melee 分摊（3.5 击杀 XP）：被杀单位等级查授予表 → 击杀者玩家的
    /// 分摊圈内存活英雄均分（floor 均摊、余数逐个给世界 id 序最小者——
    /// 取整规则假设档）。圈半径 = xp_range（misc HeroExpRange 覆盖；
    /// DotA=0.0 即引擎分摊惰性——XP 分发是脚本系统的职责，引擎如实不掺和）
    pub(crate) fn xp_grants(
        &self,
        victim: u32,
        killer: Option<u32>,
        x: f32,
        y: f32,
    ) -> Vec<(u32, i32)> {
        let Some(killer) = killer else {
            return Vec::new();
        };
        let Some(ki) = self.info.get(&killer) else {
            return Vec::new();
        };
        let award = xp_award(self.info.get(&victim).map_or(0, |i| i.level));
        if award <= 0 {
            return Vec::new();
        }
        let r2 = self.xp_range * self.xp_range;
        let heroes: Vec<u32> = self
            .world()
            .entities
            .iter()
            .filter(|e| e.is_alive())
            .filter(|e| {
                self.info
                    .get(&e.id)
                    .is_some_and(|i| i.is_hero && i.owner_slot == ki.owner_slot)
            })
            .filter(|e| {
                let (dx, dy) = (e.x - x, e.y - y);
                dx * dx + dy * dy <= r2
            })
            .map(|e| e.id)
            .collect();
        if heroes.is_empty() {
            return Vec::new();
        }
        // entities Vec 序 = id 升序（next_id 单调递增）——余数归序最小者确定
        let n = heroes.len() as i32;
        let per = award / n;
        let mut rem = award % n;
        heroes
            .into_iter()
            .map(|id| {
                let grant = per + i32::from(rem > 0);
                rem -= i32::from(rem > 0);
                (id, grant)
            })
            .collect()
    }
}

// ---------------------------------------------------------------------------
// 测试：XP 分摊白盒（fixtures 与 backend::tests 共享）
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::super::tests::{backend_with_unit, data, weak_data};
    use super::*;
    use w3jassvm::SimBackend;
    use w3objdata::UnitData;
    use w3sim::Order;

    fn hero_data() -> UnitData {
        let mut d = data();
        d.is_hero = true;
        d.level = 1.0;
        d
    }

    fn hero_victim_backend() -> WorldBackend {
        let mut victim = weak_data();
        victim.level = 1.0; // 授予表行键：1 级 → 25 XP
        let mut b = backend_with_unit(b"hfoo", hero_data());
        b.units.units.insert(*b"hpea", victim);
        b
    }

    /// 独杀：击杀者英雄全额（1 级受害者 25 XP）；英雄性/等级经出生信息表
    #[test]
    fn xp_grants_full_award_to_solo_hero_killer() {
        let mut backend = hero_victim_backend();
        let hero = backend.spawn_unit(0, i32::from_be_bytes(*b"hfoo"), 128.0, 128.0, 0.0);
        let victim = backend.spawn_unit(5, i32::from_be_bytes(*b"hpea"), 160.0, 128.0, 0.0);
        backend
            .world_mut()
            .apply(Order::Attack {
                unit: hero,
                target: victim,
            })
            .unwrap();
        let mut found = None;
        for _ in 0..400 {
            let deaths = backend.advance_with_deaths();
            if !deaths.is_empty() {
                found = Some(deaths);
                break;
            }
        }
        let deaths = found.expect("400 步内应完成一杀");
        assert_eq!(deaths.len(), 1);
        assert_eq!(deaths[0].grants, vec![(hero, 25)], "独杀全额 25");
    }

    /// 双英雄同圈：floor 均摊 + 余数给世界 id 序最小者（25 → 13/12）；
    /// 第三家玩家英雄不沾（melee 只分给击杀者玩家）
    #[test]
    fn xp_grants_split_between_same_player_heroes() {
        let mut backend = hero_victim_backend();
        let killer = backend.spawn_unit(0, i32::from_be_bytes(*b"hfoo"), 128.0, 128.0, 0.0);
        let bystander = backend.spawn_unit(0, i32::from_be_bytes(*b"hfoo"), 144.0, 128.0, 0.0);
        let outsider = backend.spawn_unit(2, i32::from_be_bytes(*b"hfoo"), 136.0, 128.0, 0.0);
        let victim = backend.spawn_unit(5, i32::from_be_bytes(*b"hpea"), 160.0, 128.0, 0.0);
        backend
            .world_mut()
            .apply(Order::Attack {
                unit: killer,
                target: victim,
            })
            .unwrap();
        let mut found = None;
        for _ in 0..400 {
            let deaths = backend.advance_with_deaths();
            if !deaths.is_empty() {
                found = Some(deaths);
                break;
            }
        }
        let deaths = found.expect("400 步内应完成一杀");
        // 出局者（玩家 2）不在名单；圈内 25 → killer 13（id 序最小吃余数）+ bystander 12
        assert_eq!(deaths[0].grants, vec![(killer, 13), (bystander, 12)]);
        assert!(
            !deaths[0].grants.iter().any(|(id, _)| *id == outsider),
            "他人玩家英雄不分摊"
        );
    }

    /// DotA 口径：HeroExpRange=0.0 → 引擎分摊惰性（XP 归脚本系统，引擎不掺和）
    #[test]
    fn xp_grants_inert_with_zero_range() {
        let mut backend = hero_victim_backend();
        SimBackend::set_hero_xp_range(&mut backend, 0.0);
        let hero = backend.spawn_unit(0, i32::from_be_bytes(*b"hfoo"), 128.0, 128.0, 0.0);
        let victim = backend.spawn_unit(5, i32::from_be_bytes(*b"hpea"), 160.0, 128.0, 0.0);
        backend
            .world_mut()
            .apply(Order::Attack {
                unit: hero,
                target: victim,
            })
            .unwrap();
        let mut found = None;
        for _ in 0..400 {
            let deaths = backend.advance_with_deaths();
            if !deaths.is_empty() {
                found = Some(deaths);
                break;
            }
        }
        let deaths = found.expect("400 步内应完成一杀");
        assert!(deaths[0].grants.is_empty(), "圈 0 = 引擎不授予");
    }
}
