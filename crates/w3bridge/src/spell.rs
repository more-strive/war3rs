//! 施法管线桥域（3.3）：世界施法状态机 ↔ VM 五相位触发器。
//!
//! 三件事：
//! - **画像注入**（[`ScriptedGame::with_abilities`]）：AbilityCatalog 逐级
//!   转成线上画像（秒 → tick 量化，ADR-0005 纪律；缺级字段按「无数据
//!   不限制」语义取缺省），经 trait 喂世界；
//! - **宿主驱动**（[`ScriptedGame::cast_ability`]）：VM 技能册等级闸 →
//!   世界 id 映射 → `order_cast`。ById 命令族路由（真图脚本施法）是
//!   余量——需 AbilityData 的 order 串映射；
//! - **相位回灌**（[`dispatch`]）：世界事件 → VM 句柄/相位映射 → 法力
//!   同步先行 + `fire_spell_event` 五相位分发。

use w3jassvm::{
    AbilityProfileWire, BuffEffectWire, BuffProfileWire, CritProfileWire, Handle, Interp, SpellCtx,
    SpellPhase, WorldSpell,
};
use w3objdata::AbilityCatalog;

use crate::ScriptedGame;

/// 一步的微秒数（ADR-0005：整微秒记账；画像量化 +0.5µs 舍入后 ceil 半步）
const MICROS_PER_TICK: u64 = 50_000;

fn ticks_of(seconds: f32) -> u32 {
    let micros = (f64::from(seconds) * 1_000_000.0 + 0.5) as u64;
    micros.div_ceil(MICROS_PER_TICK).min(u64::from(u32::MAX)) as u32
}

impl<'a> ScriptedGame<'a> {
    /// 挂技能目录（3.3）：逐级转换成施法画像注入世界（cast point 字段
    /// 未接线恒 0——即时施法，假设档见 w3sim::CastPhase 注）。应在
    /// config/main 前、`with_unit_data` 后调用；链式：`with_unit_data(..)
    /// .with_abilities(&catalog)`。VM 侧技能册（加减等级）不受影响——
    /// 本目录只供世界侧闸值
    pub fn with_abilities(mut self, catalog: &AbilityCatalog) -> Self {
        let mut profiles: Vec<AbilityProfileWire> = Vec::new();
        let mut mana_costs: std::collections::BTreeMap<(i32, u8), i32> = Default::default();
        // buff 画像（3.11c）：abuf × ahdu/adur 双轨——双轨时长都在桥侧
        // 量化（ticks_of 同链），轨的选择推迟到世界施加时刻按目标英雄性
        // 挑。任一轨缺席跳过该码（无时长数据不挂——假设档记档）
        let mut buff_profiles: Vec<BuffProfileWire> = Vec::new();
        for (code, a) in &catalog.abilities {
            let ability = i32::from_be_bytes(*code);
            for lv in 1..=u32::from(a.levels.max(1)) {
                // 耗魔快照（W2 法力门）：amcs 本征 int，round 无损；缺席
                // 列不记账（hero_mana_costs 查无答 0=免费不灰）
                if let Some(c) = a.mana_cost(lv) {
                    mana_costs.insert((ability, lv as u8), c.round() as i32);
                }
                let stat_bonus = a.item_stat_bonus(lv);
                profiles.push(AbilityProfileWire {
                    ability,
                    level: lv as u8,
                    // 施法前摇真值（acas → Cast1..4，106 刀）：无列 = 即时
                    //（56 刀「恒 0」假设档的数据兑现；倒计时/扣费在到达
                    // 时刻的机制自 56 刀已在，纯喂数值）
                    cast_point: a.cast_point(lv).map(ticks_of).unwrap_or(0),
                    mana_cost: a.mana_cost(lv).unwrap_or(0.0),
                    cooldown: a.cooldown(lv).map(ticks_of).unwrap_or(0),
                    range: a.cast_range(lv).unwrap_or(f32::MAX),
                    // 目标语表位集（112 刀 v1：世界侧只消费队伍面三族位；
                    // 缺席词表 = 空位集 = 不限制）
                    targets: a.targets(lv).0,
                    // 效果半径（126 刀 aare）：无列 = 0 = 单体（buff 只落
                    // 显式目标）；有值走世界 AoE 施加（尘 AItb=1050 语料锚）
                    area: a.area(lv).unwrap_or(0.0),
                    // 装备移速加成（第一百八十六刀）：AIms 族 DataA1 原值，
                    // 非该族恒 0（护甲/减速族的 DataA 语义不同，不得混用）
                    move_speed_bonus: a.item_speed_bonus(lv).unwrap_or(0.0),
                    // 装备属性四族（第一百八十九刀）：命中族才有值，其余 0
                    item_damage_bonus: stat_bonus.map_or(0.0, |b| b.damage),
                    item_armor_bonus: stat_bonus.map_or(0.0, |b| b.armor),
                    item_max_hp_bonus: stat_bonus.map_or(0.0, |b| b.max_hp),
                    item_max_mana_bonus: stat_bonus.map_or(0.0, |b| b.max_mana),
                    // 装备攻速（第一百九十二刀）：AIas 族 DataA1（IAS 小数
                    // 百分比），非该族恒 0——与 attack_factor 的保留系数
                    // 不同域，故走独立列
                    item_attack_speed: a.item_attack_speed(lv).unwrap_or(0.0),
                });
                let effects: Vec<BuffEffectWire> = a
                    .buff_ids(lv)
                    .iter()
                    .filter_map(|b| {
                        let normal = a.buff_duration(lv, false).map(ticks_of)?;
                        let hero = a.buff_duration(lv, true).map(ticks_of)?;
                        // 减速系数（减速刀 + 107 攻速侧）：分类判据 = ability
                        // 侧 order==slow（探针定案：DotA 自定义减速 33/36 改了
                        // buff 码，码白名单不适用）；系数随 buff 条目携带，
                        // 施加时刻进世界减速态
                        let is_slow = a.order.as_deref() == Some("slow");
                        // buff 临时隐身（110 刀）：判据 = ability 侧
                        // order==windwalk（探针：22 技码 14 自定义，白名单
                        // 不适用——slow 同款教训）
                        Some(BuffEffectWire {
                            buff: i32::from_be_bytes(*b),
                            normal_ticks: normal,
                            hero_ticks: hero,
                            move_factor: is_slow.then(|| a.move_factor(lv)).flatten(),
                            attack_factor: is_slow.then(|| a.attack_factor(lv)).flatten(),
                            invis: a.order.as_deref() == Some("windwalk"),
                        })
                    })
                    .collect();
                if !effects.is_empty() {
                    buff_profiles.push(BuffProfileWire {
                        ability,
                        level: lv as u8,
                        effects,
                    });
                }
            }
        }
        self.vm
            .with_sim_backend(|b| b.set_ability_profiles(profiles));
        // 真视半径（119 刀）：Adt1（Detect 被动）的 Rng1（aran 列——118
        // 考古：哨卫 oeye 图内 1100）。spawn 装配按单位 abilList 含 Adt1
        // 取用；缺 Adt1 行 = 0（无真视）
        let true_sight = catalog
            .abilities
            .get(b"Adt1")
            .and_then(|a| a.cast_range(1))
            .unwrap_or(0.0);
        self.vm
            .with_sim_backend(|b| b.set_true_sight_radius(true_sight));
        // 暴击画像（本刀→学习型刀，136 刀数据面的消费）：指纹门命中
        // **逐级**喂表——出生面取 1 级槽，学习面按册上等级取槽
        let mut crit_profiles: Vec<CritProfileWire> = Vec::new();
        for (code, a) in &catalog.abilities {
            for lv in 1..=u32::from(a.levels.max(1)) {
                if let Some((chance, multiplier)) = a.crit(lv) {
                    crit_profiles.push(CritProfileWire {
                        ability: i32::from_be_bytes(*code),
                        level: lv as u8,
                        chance,
                        multiplier,
                    });
                }
            }
        }
        self.vm
            .with_sim_backend(|b| b.set_crit_profiles(crit_profiles));
        self.vm
            .with_sim_backend(|b| b.set_buff_profiles(buff_profiles));
        // 变身画像（勘察切片③）：AEme 族逐级（UnitID/DataA 4CC 对 +
        // HeroDur 秒）——桥不解析定义（install 时按 UnitCatalog 现算，
        // 属性加成档随装配期一致）
        let morph_profiles: Vec<w3jassvm::MorphProfileWire> = {
            let mut out = Vec::new();
            for (code, a) in &catalog.abilities {
                for lv in 1..=u32::from(a.levels.max(1)) {
                    if let Some((units, dur)) = a.morph(lv) {
                        out.push(w3jassvm::MorphProfileWire {
                            ability: i32::from_be_bytes(*code),
                            level: lv as u8,
                            alt_typeid: i32::from_be_bytes(units.alt),
                            duration_ticks: ticks_of(dur),
                        });
                    }
                }
            }
            out
        };
        self.vm
            .with_sim_backend(|b| b.set_morph_profiles(morph_profiles));
        // 技能 order 串表（3.11b）：Issue*Order 字符串路由的技能匹配源
        // （aord=Order 真值，如 thunderbolt→AHtb）。VM 侧初始化参数
        let orders: Vec<(i32, String)> = catalog
            .abilities
            .iter()
            .filter_map(|(code, a)| {
                a.order
                    .as_ref()
                    .map(|o| (i32::from_be_bytes(*code), o.clone()))
            })
            .collect();
        self.vm.set_ability_orders(orders);
        // Aspb 容器表（279 刀）：UnitAdd/RemoveAbility 的展开源——
        // 图内 SLK code==Aspb 族 DataA1 逗号列表（DotA 485 行实证）
        let books: Vec<(i32, Vec<i32>)> = catalog
            .spellbooks
            .iter()
            .map(|(code, list)| {
                (
                    i32::from_be_bytes(*code),
                    list.iter().map(|&a| i32::from_be_bytes(a)).collect(),
                )
            })
            .collect();
        self.vm.set_spellbook_contents(books);
        // AOre 重生两表（G6 复活链 sim 腿）：直挂表（code==AOre 族
        // DataA1=重生秒，级 1 档——A29M=140/A2XL=180 真档锚）+ 壳透查
        // 表（Aspb 内含重生技 → 壳码映射同延迟；出生 abilList 直挂壳
        // 码场景如升级信使 e01H 的 A2XM）。死亡拍裁决见 reincarn.rs
        self.reincarnation_delays = catalog
            .abilities
            .iter()
            .filter_map(|(code, a)| {
                a.reincarnation_delay(1)
                    .map(|secs| (i32::from_be_bytes(*code), secs))
            })
            .collect();
        self.reincarnation_books = catalog
            .spellbooks
            .iter()
            .filter_map(|(book, list)| {
                list.iter()
                    .find_map(|&a| {
                        self.reincarnation_delays
                            .get(&i32::from_be_bytes(a))
                            .copied()
                    })
                    .map(|secs| (i32::from_be_bytes(*book), secs))
            })
            .collect();
        // 学技约束留档（学技能链）：levels/reqLevel 两列随目录留在桥侧——
        // VM 不持有 objdata，泵消费 learn 请求时把闸参数带入
        // `engine_learn_skill`。缺行 = 引擎侧答 false（缺数据不放开）
        self.learn_caps = catalog
            .abilities
            .iter()
            .map(|(code, a)| (i32::from_be_bytes(*code), (a.levels, a.req_level)))
            .collect();
        // 耗魔表归位（W2 法力门；循环内快照已在 profiles 构建段完成）
        self.mana_costs = mana_costs;
        // Aamk 族技能阶梯（属性加点刀）：`hero_stats` 侧表 → VM 逐级累计
        // 三围（空洞在目录层 hero_attribute_bonus 内插抹平——这里只做
        // 整级枚举搬运，1..=levels 全解）。`+` 按钮的学/忘/升降级三围
        // 重算按此表（set_unit_names 同构：VM 不持有 objdata）
        let ladders: Vec<w3jassvm::AbilityLadderEntry> = catalog
            .abilities
            .iter()
            .filter_map(|(code, a)| {
                let ladder: Vec<(i32, i32, i32)> = (1..=u32::from(a.levels.max(1)))
                    .filter_map(|lv| {
                        a.hero_attribute_bonus(lv)
                            .map(|b| (b.agility, b.intelligence, b.strength))
                    })
                    .collect();
                (!ladder.is_empty()).then(|| (i32::from_be_bytes(*code), ladder))
            })
            .collect();
        self.vm.set_ability_stats(ladders);
        self
    }

    /// 挂技能文本侧表（tooltip 刀下行）：AbilityStrings 级联表（238 刀）
    /// ——`ability_texts()` 供给的查表源。Arc 共享（930 段克隆贵）；缺席
    /// 调用 = 供给恒空（HUD 回退 4CC，238 前行为）。链式：serve 组装点
    /// `.with_abilities(..).with_ability_strings(&game_data.ability_strings())`
    pub fn with_ability_strings(mut self, strings: &w3objdata::AbilityStrings) -> Self {
        self.ability_strings = Some(std::sync::Arc::new(strings.clone()));
        self
    }

    /// 宿主驱动施法：VM 技能册等级闸（未学/册上等级 0 = false）→ 世界
    /// id 双向映射 → `order_cast` 五闸。返回 false = 拒绝（未学/未桥接/
    /// 世界闸任一）。Channel 相位在受令时即入事件流，下一泵回灌
    pub fn cast_ability(
        &mut self,
        unit: Handle,
        ability: i32,
        target: Option<Handle>,
        point: Option<(f32, f32)>,
    ) -> bool {
        let level = self.vm.ability_level(unit, ability);
        if level <= 0 {
            return false; // 未学不施（DotA 语义；假设档：不查 targets 词表）
        }
        let Some(w) = self.vm.world_id_of(unit) else {
            return false;
        };
        let t = target.and_then(|h| self.vm.world_id_of(h));
        self.vm
            .with_sim_backend(|b| {
                b.cast_ability(w, ability, level.min(i32::from(u8::MAX)) as u8, t, point)
            })
            .unwrap_or(false)
    }
}

/// 相位线上值 → VM 相位枚举（0..=4 之外防御性归 Endcast——世界契约
/// 内不该出现，出现也不 panic：no-panic 契约对任意世界状态成立）
fn to_phase(p: u8) -> SpellPhase {
    match p {
        0 => SpellPhase::Channel,
        1 => SpellPhase::Cast,
        2 => SpellPhase::Effect,
        3 => SpellPhase::Finish,
        _ => SpellPhase::Endcast,
    }
}

/// 相位回灌（`ScriptedGame::step` 第四拍调用）：法力同步**先行**——
/// handler 里 GetUnitState(MANA) 读到的是扣费后的世界真值；随后单位级
/// 先、玩家单位级后（events 域分发序）逐相位点火。 caster 已出映射
/// （被脚本移除）= 该事件空转跳过
pub(super) fn dispatch(
    vm: &mut Interp<'_>,
    events: Vec<WorldSpell>,
) -> Result<(), w3jassvm::ExecError> {
    for ev in events {
        vm.set_world_mana(ev.caster, ev.mana_after);
        let Some(h) = vm.handle_of_world(ev.caster) else {
            continue;
        };
        let ctx = SpellCtx {
            ability: ev.ability,
            target_unit: ev.target.and_then(|t| vm.handle_of_world(t)),
            target_item: None,
            target_destructable: None,
            x: ev.x,
            y: ev.y,
        };
        vm.fire_spell_event(h, to_phase(ev.phase), ctx)?;
    }
    Ok(())
}
