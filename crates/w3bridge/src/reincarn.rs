//! AOre 重生裁决域（⑪ G6 复活链 sim 腿，2026-11-09）：世界死亡拍 →
//! 桥查死者 VM 技能册 → 有 code==AOre 技（直挂或壳透查）则世界入
//! 重生台账（DataA1 秒 × 20 tick），否则释放死亡快照。
//!
//! 裁决时序：`step()` 里 `advance_with_deaths` 返回后、
//! `sync_world_deaths` **之前**——此刻 world id → VM 句柄映射尚未清
//! （sync 才清），册可查；世界侧清理拍已存快照（一律入账，裁决权在
//! 桥——「世界零技能知识」纪律）。
//!
//! 册码三来源皆命中：UnitAddAbility 直挂（IA1 同径）、spellbook 展开
//! 入册（279 刀——挂壳时内含技已在册）、出生 abilList 直挂（hooks
//! 不展开——壳码本体在册，走 [`ScriptedGame::reincarnation_books`]
//! 透查表）。多级重生技按级 1 档（A29M/A2XL 均 levels=1；A01Y 类
//! 多级档的逐级精化记余量）。

use crate::ScriptedGame;

impl<'a> ScriptedGame<'a> {
    /// 死亡拍重生裁决（step 泵序第三拍内、sync_world_deaths 前）。
    /// 命中即入台账并占住快照；未命中释放快照（容量守卫的主动面）。
    pub(crate) fn resolve_reincarnations(&mut self, deaths: &[w3jassvm::WorldDeath]) {
        for death in deaths {
            let world_id = death.victim;
            let delay = self.vm.handle_of_world(world_id).and_then(|h| {
                self.vm
                    .ability_book(h)
                    .iter()
                    .find_map(|&(code, _)| self.reincarnation_delay_of(code))
            });
            match delay {
                Some(secs) => {
                    let ticks = secs.saturating_mul(20);
                    self.world
                        .lock()
                        .unwrap()
                        .start_reincarnation(world_id, ticks);
                }
                None => self.world.lock().unwrap().drop_death_snapshot(world_id),
            }
        }
    }

    /// 册码 → 重生秒（直挂表优先，壳透查表兜底）
    fn reincarnation_delay_of(&self, code: i32) -> Option<u32> {
        self.reincarnation_delays
            .get(&code)
            .or_else(|| self.reincarnation_books.get(&code))
            .copied()
    }
}

#[cfg(test)]
mod tests;
