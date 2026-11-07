//! 生命周期钩子：出生/移除/改主/三围变化/世界死亡回灌——VM 与世界的
//! 双向同步在此收口（units/hero 域只调这里，不直接碰 backend）。

use crate::value::{Handle, PLAYER_BASE};
use crate::{ExecError, Interp};

use super::wire::WorldDeath;
use super::NEUTRAL_SLOT;

/// 单位表落表后、region enter 前调用；创建、默认状态与双向映射在回调前就绪。
pub(crate) fn on_unit_created(it: &mut Interp<'_>, handle: Handle, seed_abilities: bool) {
    let Some(mut backend) = it.sim.backend.take() else {
        return;
    };
    let unit = it.units.get(handle).expect("创建后调用");
    let owner_slot = match unit.owner.0.checked_sub(PLAYER_BASE) {
        Some(slot) => slot.min(15) as u8,
        _ => NEUTRAL_SLOT,
    };
    let world_id = backend.spawn_unit(owner_slot, unit.typeid, unit.x, unit.y, unit.face);
    let initial = backend.unit_initial_state(unit.typeid);
    it.sim.backend = Some(backend);
    it.sim.world_of.insert(handle.0, world_id);
    it.sim.handle_of.insert(world_id, handle.0);
    if let Some(initial) = initial {
        if let Some(hero_seed) = initial.hero {
            super::super::hero::seed(it, handle, &hero_seed);
        }
        let unit = it.units.get_mut(handle).expect("创建后调用");
        unit.life = initial.max_life;
        unit.max_life = initial.max_life;
        unit.max_mana = initial.max_mana;
        unit.mana = initial.initial_mana.min(initial.max_mana);
        unit.class = initial.class;
        unit.point_value = initial.point_value;
        // 静态货架出生预置（180 刀）：AddUnitToStock 同一记账——脚本
        // RemoveUnitFromStock/SellUnits 惯用法对静态货架同样生效
        if !initial.stock_units.is_empty() {
            let table = it.cosmetic.stock_units.entry(handle).or_default();
            for (code, cur, max) in initial.stock_units {
                table.insert(
                    code,
                    super::super::cosmetic::StockEntry {
                        cur,
                        max,
                        restock: None,
                    },
                );
            }
        }
        // 出生自带技能入册（115 別）：level=1、同 UnitAddAbility 形
        //（permanent 假设档 false——引擎变身保留语义未证）
        for code in initial
            .native_abilities
            .into_iter()
            .filter(|_| seed_abilities)
        {
            if !unit.abilities.iter().any(|a| a.code == code) {
                unit.abilities.push(super::super::units::AbilityEntry {
                    code,
                    level: 1,
                    permanent: false,
                    book: 0,
                });
            }
        }
    }
    super::invulnerability::sync(it, handle);
}

/// 单位表 kill/remove 之后调用（3.5 双向死亡同步的 VM→世界腿）：
/// 世界实体移除 + 双向映射清理。世界侧可能已自行移除（世界击杀后
/// sync_world_deaths 先清过映射）——despawn 返 false 不视为错误。
/// backend 缺席 = 空转（独立 VM 行为不变）
pub(crate) fn on_unit_killed(it: &mut Interp<'_>, handle: Handle) {
    let Some(mut backend) = it.sim.backend.take() else {
        return;
    };
    if let Some(world_id) = it.sim.world_of.remove(&handle.0) {
        it.sim.handle_of.remove(&world_id);
        if it.units.get(handle).is_some_and(|u| !u.alive) {
            backend.kill_unit(world_id);
        } else {
            backend.despawn_unit(world_id);
        }
    }
    it.sim.backend = Some(backend);
}

/// VM 侧 SetUnitOwner 落世界（91 刀：DotA 选人归属链——ZO1 把十英雄
/// 逐个改主到玩家，此前零值桩吞掉令脚本世界所有权闸全关）。
/// backend 缺席/无世界映射 = 空转（VM 记账面仍已更新）
pub(crate) fn on_unit_owner(it: &mut Interp<'_>, handle: Handle, owner_slot: u8) {
    let Some(mut backend) = it.sim.backend.take() else {
        return;
    };
    if let Some(&world_id) = it.sim.world_of.get(&handle.0) {
        backend.set_unit_owner(world_id, owner_slot);
    }
    it.sim.backend = Some(backend);
}

/// 英雄三围变化落两侧（升级成长跟随，97 刀）：世界定义换装（桥按当前
/// 三围重算派生位/回复/攻速全链）+ VM 读数同步（max 随差量平移当前值）。
/// 点火面：advance_levels（升级成长后、英雄升级事件前——handler 读到的
/// MAX_LIFE 已含本级成长）/ Set 三围写侧 / revive（世界重生按基值重套后
/// 以成长值覆回）。建档缺席（非英雄/未播种）或未桥接 = 空转
pub(crate) fn on_hero_stats(it: &mut Interp<'_>, handle: Handle) {
    let Some((str, agi, int)) = super::super::hero::stats(it, handle) else {
        return;
    };
    let Some(unit) = it.units.get(handle) else {
        return;
    };
    let typeid = unit.typeid;
    let Some(mut backend) = it.sim.backend.take() else {
        return;
    };
    let derived = it.sim.world_of.get(&handle.0).and_then(|&world_id| {
        backend.hero_stats_changed(world_id, typeid, str as f32, agi as f32, int as f32)
    });
    it.sim.backend = Some(backend);
    let Some((max_life, max_mana)) = derived else {
        return;
    };
    let Some(u) = it.units.get_mut(handle) else {
        return;
    };
    // VM 读数同步：与世界侧 apply_hero_growth 同语义——上限涨则当前随涨
    // （war3 升级手感）、缩则钳；死亡只换上限不涨当前（复活全额重套）
    let d_hp = max_life - u.max_life;
    u.max_life = max_life;
    if u.alive {
        u.life = if d_hp >= 0.0 {
            (u.life + d_hp).min(max_life)
        } else {
            u.life.min(max_life)
        };
    } else {
        u.life = u.life.min(max_life);
    }
    let d_mp = max_mana - u.max_mana;
    u.max_mana = max_mana;
    if u.alive {
        u.mana = if d_mp >= 0.0 {
            (u.mana + d_mp).min(max_mana).max(0.0)
        } else {
            u.mana.min(max_mana)
        };
    } else {
        u.mana = u.mana.min(max_mana);
    }
}

/// 世界死亡同步（世界→VM 腿，宿主泵在 advance_with_deaths 后经
/// [`crate::Interp::sync_world_deaths`] 调）：victim 经反向映射翻死 VM
/// 单位——走 units::kill + fire_unit_death 既有链（DotA 死亡系统的
/// 点火面自此看到世界击杀）；随后逐条应用 grants（击杀 XP：hero 域
/// grant_xp——Suspend 门/重算/升级点火与 AddHeroXP 同径）。未映射
/// （未桥接/已移除）或已死 = 空转；按回报序应用（世界事件序确定）
pub(crate) fn sync_world_deaths(
    it: &mut Interp<'_>,
    deaths: Vec<WorldDeath>,
) -> Result<(), ExecError> {
    for d in deaths {
        let Some(&h) = it.sim.handle_of.get(&d.victim) else {
            continue;
        };
        let h = Handle(h);
        if it.units.kill(h) {
            // 世界击杀的击杀者：killer 世界 id 经反向映射取句柄（击杀者
            // 已被同步清理/未桥接 → None，GetKillingUnit 答 null——如实）
            let killer_handle = d
                .killer
                .and_then(|k| it.sim.handle_of.get(&k))
                .copied()
                .map(Handle);
            // 世界侧实体已在 step 清理拍移除——despawn 返 false 属预期，
            // 这里复用同一钩子做映射清理，与 KillUnit 路径同构
            on_unit_killed(it, h);
            super::super::events::fire_unit_death(it, h, killer_handle)?;
        }
        for (hero_id, xp) in d.grants {
            if let Some(&hh) = it.sim.handle_of.get(&hero_id) {
                super::super::hero::grant_xp(it, Handle(hh), xp)?;
            }
        }
    }
    Ok(())
}
