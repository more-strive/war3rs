//! 画像注入与事件取走域（§4.1 拆分自 backend.rs，141 刀）：世界闸在
//! w3sim——本块只做直通/换形。trait impl 不可分块（crit.rs 同款先例），
//! backend.rs 以一行委托接入。

use super::WorldBackend;
use w3jassvm::{AbilityProfileWire, WorldSpell};
use w3objdata::id_lookup;

impl WorldBackend {
    pub(crate) fn drain_spell_events(&mut self) -> Vec<WorldSpell> {
        self.world_mut()
            .drain_spell_events()
            .into_iter()
            .map(|e| WorldSpell {
                caster: e.caster,
                ability: e.ability,
                phase: e.phase.tag() as u8,
                target: e.target,
                x: e.x,
                y: e.y,
                mana_after: e.mana_after,
            })
            .collect()
    }

    pub(crate) fn install_ability_profiles(&mut self, profiles: Vec<AbilityProfileWire>) {
        for p in profiles {
            // 装备能力表（第一百八十六/一百八十七/一百八十九/一百九十二刀）：
            // 只收 1 级槽——装备授予恒 1 级；六族全零（普通技能）不入表
            if p.level == 1 {
                let bonus = super::ItemAbilityBonus {
                    speed: p.move_speed_bonus,
                    damage: p.item_damage_bonus,
                    armor: p.item_armor_bonus,
                    max_hp: p.item_max_hp_bonus,
                    max_mana: p.item_max_mana_bonus,
                    attack_speed: p.item_attack_speed,
                };
                if !bonus.is_zero() {
                    self.item_bonuses.insert(p.ability, bonus);
                }
            }
            self.world_mut().register_spell_profile(
                p.ability,
                p.level,
                w3sim::SpellProfile {
                    cast_point: p.cast_point,
                    mana_cost: p.mana_cost,
                    cooldown: p.cooldown,
                    range: p.range,
                    targets: p.targets,
                    area: p.area,
                },
            );
        }
    }

    pub(crate) fn install_buff_profiles(&mut self, profiles: Vec<w3jassvm::BuffProfileWire>) {
        for p in profiles {
            self.world_mut().register_buff_profile(
                p.ability,
                p.level,
                p.effects
                    .into_iter()
                    .map(|e| w3sim::BuffEffect {
                        buff: e.buff,
                        normal_ticks: e.normal_ticks,
                        hero_ticks: e.hero_ticks,
                        move_factor: e.move_factor,
                        attack_factor: e.attack_factor,
                        invis: e.invis,
                    })
                    .collect(),
            );
        }
    }

    /// 变身画像安装（勘察切片③）：alt_typeid 经 UnitCatalog 解析成
    /// UnitDefinition 后注册世界。目录缺席如实跳过（记档——6.83d 的
    /// AEme 形单位 Edmm/H00F 全在图内目录，缺席 = 坏数据）。跨源查表
    /// 走 id_lookup（morph alt 脚本 rawcode 小写 × 怪癖族目录键）
    pub(crate) fn install_morph_profiles(&mut self, profiles: Vec<w3jassvm::MorphProfileWire>) {
        for p in profiles {
            let Some(data) = id_lookup(&self.units.units, &p.alt_typeid.to_be_bytes()).copied()
            else {
                continue;
            };
            let def = crate::definition::definition(p.alt_typeid, &data, &self.attr_bonuses);
            self.world_mut().register_morph_profile(
                p.ability,
                p.level,
                w3sim::MorphProfile {
                    def,
                    duration: p.duration_ticks,
                },
            );
        }
    }

    pub(crate) fn drain_order_events(&mut self) -> Vec<w3jassvm::WorldOrderEvent> {
        self.world_mut()
            .drain_order_events()
            .into_iter()
            .map(|e| w3jassvm::WorldOrderEvent {
                unit: e.unit,
                kind: match e.kind {
                    w3sim::OrderEventKind::Move => 0,
                    w3sim::OrderEventKind::AttackMove => 1,
                    w3sim::OrderEventKind::Attack => 2,
                    w3sim::OrderEventKind::Stop => 3,
                    w3sim::OrderEventKind::Hold => 4,
                    w3sim::OrderEventKind::Patrol => 5,
                    w3sim::OrderEventKind::AttackTree => 6,
                },
                x: e.x,
                y: e.y,
                target: e.target,
                destructible: e.destructible,
                phase: match e.phase {
                    w3sim::OrderEventPhase::Issue => 0,
                    w3sim::OrderEventPhase::QueuedIssue => 1,
                    w3sim::OrderEventPhase::PopExec => 2,
                },
            })
            .collect()
    }

    pub(crate) fn drain_buff_events(&mut self) -> Vec<w3jassvm::WorldBuffEvent> {
        self.world_mut()
            .drain_buff_events()
            .into_iter()
            .map(|e| w3jassvm::WorldBuffEvent {
                unit: e.unit,
                buff: e.buff,
                gained: e.gained,
            })
            .collect()
    }

    pub(crate) fn drain_step_events(&mut self) -> Vec<w3jassvm::StepEventWire> {
        std::mem::take(&mut self.step_events)
            .into_iter()
            .map(|e| match e {
                w3sim::SimEvent::Damage {
                    source,
                    target,
                    amount,
                } => w3jassvm::StepEventWire {
                    kind: 0,
                    source,
                    target,
                    amount,
                    x: 0.0,
                    y: 0.0,
                },
                w3sim::SimEvent::Died { unit, killer, x, y } => w3jassvm::StepEventWire {
                    kind: 1,
                    source: unit,
                    target: killer.unwrap_or(0),
                    amount: 0,
                    x,
                    y,
                },
            })
            .collect()
    }
}
