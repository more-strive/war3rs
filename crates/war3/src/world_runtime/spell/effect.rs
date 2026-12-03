//! S12：`vt+0x394` 通用提交门、`vt+0x3c0` 四路派发与派生效果核（`U-S4` 结清）。
//!
//! 证据（`docs/evidence/e0310.md` 增补三 事实三；`e0310-us1-us2-us4-static.txt` §3 40 条 +
//! `e0310-us1-us2-us4-emu.txt` Q3 V25–V38）。
//!
//! **关键勘正**：本档早期把 `vt+0x394` 当成「派生技能效果体」，实为**通用提交门**
//! `CanCommitEffect@0x6f3dccc0`——493 个 `CAbility*` 中 272 个 `CAbilitySpell` 派生类
//! **全部继承**该槽（0 覆盖），真正逐类分派在 `vt+0x3c0`（46 个类直接覆盖）。
//! `CAbilitySimpleSpell` 再由 `vt+0x3c0` 作**四路**分派（含 Spell Shield 先行拦截）：
//! `0x6f46e2a0` 盾检 → `vt+0x424`（单位）/ `0x420`（可破坏物）/ `0x41c`（物品）/
//! `0x418`（点）/ `0x428`（无目标）。
//!
//! 真字节要点：
//! - **提交门**（V25–V27）：施法者死亡位 `[+0x5c] & 0x100` → 拒；当前订单为空且非即时
//!   → 拒；即时或存在活动订单 → 过；
//! - **盾检优先**（V28/V29）：命中 Spell Shield 时只发生检查、不再进 `vt+0x424`；
//! - **八组目标位表**（V32/V33）：神圣之光 `0x6fa17da4 = [1,-1,1,0,0,-1,0,-1]`、
//!   死亡缠绕 `0x6fa17dc4 = [-1,1,0,1,-1,0,-1,0]`（`1`＝治疗向、`-1`＝伤害向、`0`＝不作用）；
//! - **治疗/伤害体**（V34–V36）：友方活体全额治疗（400）；虚无友方乘
//!   `Misc::EtherealHealBonus`（400×1.66＝664）；敌方亡灵**半额**伤害并带 `0x2000` 旗；
//! - **逐级参数**（V37/V38）：`AbilityDataLevel` 步长 `0x68`，越界等级读 0。
//!
//! **显式边界**：46 个 `vt+0x3c0` 直接覆盖类的各自效果体、以及 `vt+0x418/41c/420/424/428`
//! 的逐类落地未展开（本模块只承载派发骨架与代表表，`U-S20`）。

use super::data::{AbilityDefData, DEF_LEVEL_STRIDE};

/// 通用提交门 `CanCommitEffect@0x6f3dccc0`（272/272 继承、0 覆盖）。
pub const VT_394_CAN_COMMIT_EFFECT: u32 = 0x6F3D_CCC0;
/// `vt+0x3c0` 的基类实现（派生类未覆盖时共用）。
pub const VT_3C0_BASE: u32 = 0x6F3E_CB70;
/// Spell Shield 拦截体的入口（`CAbilitySimpleSpell` 四路派发先头）。
pub const SPELL_SHIELD_INTERCEPT: u32 = 0x6F46_E2A0;

/// `vt+0x3c0` 四路派发的槽位（真字节常量）。
pub mod dispatch_slot {
    /// 无目标。
    pub const NONE: u32 = 0x428;
    /// 点目标。
    pub const POINT: u32 = 0x418;
    /// 物品目标。
    pub const ITEM: u32 = 0x41C;
    /// 可破坏物目标。
    pub const DESTRUCTABLE: u32 = 0x420;
    /// 单位目标。
    pub const UNIT: u32 = 0x424;
}

/// 目标形（决定走哪一路）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SpellTarget {
    None,
    Point(f32, f32),
    Item(i32),
    Destructable(i32),
    Unit(i32),
}

impl SpellTarget {
    /// 对应派发槽（`0x6f46e2a0` 之后的 4 路 ＋ 无目标一路）。
    pub fn dispatch_slot(self) -> u32 {
        match self {
            SpellTarget::None => dispatch_slot::NONE,
            SpellTarget::Point(_, _) => dispatch_slot::POINT,
            SpellTarget::Item(_) => dispatch_slot::ITEM,
            SpellTarget::Destructable(_) => dispatch_slot::DESTRUCTABLE,
            SpellTarget::Unit(_) => dispatch_slot::UNIT,
        }
    }
}

/// 一次效果派发的结论。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EffectDispatch {
    /// 是否先跑了 Spell Shield 拦截体。
    pub shield_checked: bool,
    /// 实际进入的 `vt+0x3c0` 子槽；`None`＝被盾拦截、不再派发。
    pub slot: Option<u32>,
}

/// `CanCommitEffect@0x6f3dccc0`：通用提交门前置。
///
/// V25 死亡位拒；V26 无当前订单且非即时拒；V27 即时或活动订单过。
pub fn can_commit_effect(unit_flags_5c: u32, has_current_order: bool, instant: bool) -> bool {
    const UNIT_FLAG_DEAD: u32 = 0x100;
    if unit_flags_5c & UNIT_FLAG_DEAD != 0 {
        return false;
    }
    if !has_current_order && !instant {
        return false;
    }
    true
}

/// `vt+0x3c0` 四路派发（含 Spell Shield 先行拦截）。
pub fn dispatch_simple_spell(target: SpellTarget, shield_absorbed: bool) -> EffectDispatch {
    if shield_absorbed {
        // V29：仅盾检、不再进任何子槽。
        return EffectDispatch {
            shield_checked: true,
            slot: None,
        };
    }
    EffectDispatch {
        shield_checked: true,
        slot: Some(target.dispatch_slot()),
    }
}

/// `Spell::OnEffectCostCD` 的虚调用槽序（真字节 7 槽，`0x3d4` 先头）。
pub const ON_EFFECT_COST_CD_SLOTS: [u32; 7] = [0x3D4, 0x394, 0x2EC, 0x314, 0x3C0, 0x314, 0x3A4];

/// 神圣之光的目标位表（`0x6fa17da4`）。
pub const HOLY_BOLT_TABLE: [i32; 8] = [1, -1, 1, 0, 0, -1, 0, -1];
/// 死亡缠绕的目标位表（`0x6fa17dc4`）。
pub const DEATH_COIL_TABLE: [i32; 8] = [-1, 1, 0, 1, -1, 0, -1, 0];

/// 查八组目标位表（越界按「不作用」＝0）。
pub fn target_kind_entry(table: &[i32; 8], index: usize) -> i32 {
    table.get(index).copied().unwrap_or(0)
}

/// 效果落点（治疗/伤害/不作用）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EffectOp {
    /// 不作用。
    None,
    /// 治疗（含虚无加成后的量）。
    Heal(f32),
    /// 伤害（`flags`＝伤害旗，亡灵半额时带 `0x2000`）。
    Damage { amount: f32, flags: u32 },
}

/// 亡灵伤害旗 `0x2000`（V36）。
pub const DAMAGE_FLAG_UNDEAD: u32 = 0x2000;
/// 虚无治疗加成默认值（`Misc::EtherealHealBonus`；V35 用 1.66）。
pub const ETHEREAL_HEAL_BONUS_DEFAULT: f32 = 1.66;

/// 神圣之光的治疗/伤害体（V34–V36）。
///
/// `entry` 为表值：`1` 治疗向、`-1` 伤害向、`0` 不作用。
pub fn holy_bolt_apply(
    entry: i32,
    undead: bool,
    ethereal: bool,
    data_a: f32,
    ethereal_bonus: f32,
) -> EffectOp {
    match entry {
        1 => {
            let amount = if ethereal {
                data_a * ethereal_bonus
            } else {
                data_a
            };
            EffectOp::Heal(amount)
        }
        -1 => {
            if undead {
                EffectOp::Damage {
                    amount: data_a / 2.0,
                    flags: DAMAGE_FLAG_UNDEAD,
                }
            } else {
                EffectOp::Damage {
                    amount: data_a,
                    flags: 0,
                }
            }
        }
        _ => EffectOp::None,
    }
}

/// 逐级参数访问（步长 `0x68`，越界读 0；V37/V38 同源）。
pub fn level_stride() -> usize {
    DEF_LEVEL_STRIDE
}

/// 便捷：取某级 `DataA..DataI`（越界返 0.0）。
pub fn level_data(def: &AbilityDefData, level: i32, index: usize) -> f32 {
    def.data(level, index)
}

/// 代表派生类表（17 个 4CC；`vt+0x394` 全为 [`VT_394_CAN_COMMIT_EFFECT`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpellClassRep {
    /// 实例别名 fourCC。
    pub four_cc: &'static str,
    /// 类虚表基址。
    pub vt: u32,
    /// `vt+0x3c0` 实现（覆盖或继承）。
    pub vt_3c0: u32,
    /// 该类的效果分派槽（`0`＝直接覆盖 `vt+0x3c0`，无 4 路子槽）。
    pub dispatch_slot: u32,
    /// 分派实现址。
    pub dispatch_impl: u32,
    /// 结构要点（逐条对应静态探针 note）。
    pub note: &'static str,
}

/// 17 个代表派生类（`docs/evidence/e0310.md` 增补三 代表表）。
pub const REPRESENTATIVE_SPELLS: &[SpellClassRep] = &[
    SpellClassRep {
        four_cc: "AHtb",
        vt: 0x6FA0_2BD0,
        vt_3c0: VT_3C0_BASE,
        dispatch_slot: dispatch_slot::UNIT,
        dispatch_impl: 0x6F56_E3F0,
        note: "Missile(DataA=dmg, Dur/HeroDur=stun) → 0x6f56ea20",
    },
    SpellClassRep {
        four_cc: "ANfb",
        vt: 0x6FA0_3458,
        vt_3c0: VT_3C0_BASE,
        dispatch_slot: dispatch_slot::UNIT,
        dispatch_impl: 0x6F56_E3F0,
        note: "共用 StormBolt 弹道骨架",
    },
    SpellClassRep {
        four_cc: "AHhb",
        vt: 0x6FA3_3E6C,
        vt_3c0: VT_3C0_BASE,
        dispatch_slot: dispatch_slot::UNIT,
        dispatch_impl: 0x6F5B_9FC0,
        note: "表 0x6fa17da4：+1 治疗（×EtherealHealBonus）/ -1 伤害（DataA/2, 0x2000）",
    },
    SpellClassRep {
        four_cc: "AUdc",
        vt: 0x6FA3_438C,
        vt_3c0: VT_3C0_BASE,
        dispatch_slot: dispatch_slot::UNIT,
        dispatch_impl: 0x6F5B_74B0,
        note: "表 0x6fa17dc4：+1 负治疗弹道 / -1 DataA/2 伤害弹道(0x40000)",
    },
    SpellClassRep {
        four_cc: "AOsh",
        vt: 0x6F9D_C610,
        vt_3c0: VT_3C0_BASE,
        dispatch_slot: dispatch_slot::POINT,
        dispatch_impl: 0x6F4E_DA00,
        note: "线波 0x6f4efba0（DataC=距离, Area=宽度；vt+0x424=0x6f4edac0 转发）",
    },
    SpellClassRep {
        four_cc: "AUcs",
        vt: 0x6F9C_5698,
        vt_3c0: VT_3C0_BASE,
        dispatch_slot: dispatch_slot::POINT,
        dispatch_impl: 0x6F4E_DA00,
        note: "共用冲击波锥/波核",
    },
    SpellClassRep {
        four_cc: "AOcl",
        vt: 0x6F9C_8D74,
        vt_3c0: VT_3C0_BASE,
        dispatch_slot: dispatch_slot::UNIT,
        dispatch_impl: 0x6F4A_C2E0,
        note: "多跳 0x6f4c4d00（DataA=dmg, 衰减 1-DataC, [+0x124]=跳序）",
    },
    SpellClassRep {
        four_cc: "AHtc",
        vt: 0x6FA0_40C8,
        vt_3c0: VT_3C0_BASE,
        dispatch_slot: dispatch_slot::NONE,
        dispatch_impl: 0x6F56_E410,
        note: "自身 AOE(0x6f56a7f0) + 镜头震 -50 + 减速 buff(vt+0x430)",
    },
    SpellClassRep {
        four_cc: "AOws",
        vt: 0x6FA0_4514,
        vt_3c0: VT_3C0_BASE,
        dispatch_slot: dispatch_slot::NONE,
        dispatch_impl: 0x6F56_E410,
        note: "自身 AOE ＋ 眩晕 buff(vt+0x430=0x6f561d10)",
    },
    SpellClassRep {
        four_cc: "AUfn",
        vt: 0x6FA0_390C,
        vt_3c0: VT_3C0_BASE,
        dispatch_slot: dispatch_slot::UNIT,
        dispatch_impl: 0x6F56_DA80,
        note: "单体 DataB 伤害(0x40) + AOE 0x6f56a7f0 + 冰霜 buff",
    },
    SpellClassRep {
        four_cc: "AEbl",
        vt: 0x6F9C_38D0,
        vt_3c0: VT_3C0_BASE,
        dispatch_slot: dispatch_slot::POINT,
        dispatch_impl: 0x6F4A_BE80,
        note: "取整/可走 0x6f634b40 → unit->vt+0x180 位移 + 迷雾/取消选中刷新",
    },
    SpellClassRep {
        four_cc: "AHwe",
        vt: 0x6F9D_8900,
        vt_3c0: 0x6F56_F460,
        dispatch_slot: 0,
        dispatch_impl: 0x6F56_F460,
        note: "**直接覆盖 vt+0x3c0**：DataA 数量、vt+0x3e8 单位 fourCC、Dur+[+0x9c] 定时生命",
    },
    SpellClassRep {
        four_cc: "AOsf",
        vt: 0x6F9E_5E88,
        vt_3c0: 0x6F4E_FA60,
        dispatch_slot: 0,
        dispatch_impl: 0x6F4E_FA60,
        note: "**直接覆盖 vt+0x3c0**：先杀旧狼(0x6f4f7de0)、DataB 数量、0x6f3fad70 单位 fourCC",
    },
    SpellClassRep {
        four_cc: "Ablo",
        vt: 0x6F9B_D6B4,
        vt_3c0: VT_3C0_BASE,
        dispatch_slot: dispatch_slot::UNIT,
        dispatch_impl: 0x6F4A_C020,
        note: "DataA=攻速, DataB=移速, vt+0x2b8=缩放, Dur/HeroDur → 0x6f49c530 buff",
    },
    SpellClassRep {
        four_cc: "Aply",
        vt: 0x6FA2_561C,
        vt_3c0: VT_3C0_BASE,
        dispatch_slot: dispatch_slot::UNIT,
        dispatch_impl: 0x6F61_2F50,
        note: "bit30(0x40000000) 秒杀幻象，否则 Dur/HeroDur → vt+0x43c 变形",
    },
    SpellClassRep {
        four_cc: "AHbz",
        vt: 0x6F9C_44C0,
        vt_3c0: VT_3C0_BASE,
        dispatch_slot: dispatch_slot::POINT,
        dispatch_impl: 0x6F4A_BF10,
        note: "引导波实体 0x6f4be2c0（DataA=波数, DataB=伤害, DataC=碎片, DataF=上限）",
    },
    SpellClassRep {
        four_cc: "AHfs",
        vt: 0x6FA2_EF0C,
        vt_3c0: VT_3C0_BASE,
        dispatch_slot: dispatch_slot::POINT,
        dispatch_impl: 0x6F5B_9850,
        note: "引导 0xd01b4(1.0f)；仅完成(arg==1)时在 vt+0x39c 落火区",
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world_runtime::spell::data::LevelRecord;

    #[test]
    fn can_commit_effect_vectors_v25_to_v27() {
        // V25：死亡位拒。
        assert!(!can_commit_effect(0x100, true, true));
        // V26：无当前订单且非即时拒。
        assert!(!can_commit_effect(0, false, false));
        // V27：即时或活动订单过。
        assert!(can_commit_effect(0, false, true));
        assert!(can_commit_effect(0, true, false));
    }

    #[test]
    fn simple_spell_dispatch_vectors_v28_to_v31() {
        // V28：单位目标 → 盾检（假）→ 0x424。
        let d = dispatch_simple_spell(SpellTarget::Unit(0x77), false);
        assert!(d.shield_checked);
        assert_eq!(d.slot, Some(dispatch_slot::UNIT));
        // V29：盾吸收 → 只有盾检、无子槽。
        let d = dispatch_simple_spell(SpellTarget::Unit(0x77), true);
        assert!(d.shield_checked);
        assert_eq!(d.slot, None);
        // V30：点目标 → 0x418。
        assert_eq!(
            dispatch_simple_spell(SpellTarget::Point(320.0, -140.0), false).slot,
            Some(dispatch_slot::POINT)
        );
        // V31：无目标 → 0x428。
        assert_eq!(
            dispatch_simple_spell(SpellTarget::None, false).slot,
            Some(dispatch_slot::NONE)
        );
        // 其余两路。
        assert_eq!(
            dispatch_simple_spell(SpellTarget::Item(1), false).slot,
            Some(dispatch_slot::ITEM)
        );
        assert_eq!(
            dispatch_simple_spell(SpellTarget::Destructable(1), false).slot,
            Some(dispatch_slot::DESTRUCTABLE)
        );
    }

    #[test]
    fn target_kind_tables_vectors_v32_v33() {
        assert_eq!(HOLY_BOLT_TABLE, [1, -1, 1, 0, 0, -1, 0, -1]);
        assert_eq!(DEATH_COIL_TABLE, [-1, 1, 0, 1, -1, 0, -1, 0]);
        for i in 0..8 {
            assert_eq!(target_kind_entry(&HOLY_BOLT_TABLE, i), HOLY_BOLT_TABLE[i]);
        }
        // 越界 → 0。
        assert_eq!(target_kind_entry(&HOLY_BOLT_TABLE, 8), 0);
    }

    #[test]
    fn holy_bolt_effect_vectors_v34_to_v36() {
        // V34：友方活体全额治疗。
        assert_eq!(
            holy_bolt_apply(1, false, false, 400.0, ETHEREAL_HEAL_BONUS_DEFAULT),
            EffectOp::Heal(400.0)
        );
        // V35：虚无友方 ×1.66。
        let op = holy_bolt_apply(1, false, true, 400.0, ETHEREAL_HEAL_BONUS_DEFAULT);
        match op {
            EffectOp::Heal(v) => assert!((v - 664.0).abs() < 0.01, "664 实测 {v}"),
            other => panic!("应为治疗，实得 {other:?}"),
        }
        // V36：敌方亡灵半额 + 0x2000。
        assert_eq!(
            holy_bolt_apply(-1, true, false, 400.0, ETHEREAL_HEAL_BONUS_DEFAULT),
            EffectOp::Damage {
                amount: 200.0,
                flags: DAMAGE_FLAG_UNDEAD
            }
        );
        // 非亡灵：全额、无旗。
        assert_eq!(
            holy_bolt_apply(-1, false, false, 400.0, ETHEREAL_HEAL_BONUS_DEFAULT),
            EffectOp::Damage {
                amount: 400.0,
                flags: 0
            }
        );
        // 0 → 不作用。
        assert_eq!(
            holy_bolt_apply(0, false, false, 400.0, ETHEREAL_HEAL_BONUS_DEFAULT),
            EffectOp::None
        );
    }

    #[test]
    fn ability_data_level_vectors_v37_v38() {
        // V37（逐位镜像探针 probe_e0310_us1_us2_us4_emu.py L673-706）：步长 0x68、
        // count=2（槽 0/1）、值埋槽 1、以 level=1 读九项与 UnitID——原版等级索引 0 基
        // （`level < 0 || level >= [+0x50]` 越界返 0）。
        assert_eq!(level_stride(), 0x68);
        let mut def = AbilityDefData::default();
        def.valid = true;
        def.levels = 2;
        def.records.push(LevelRecord::default());
        def.records.push(LevelRecord {
            data: [1.5, 12.0, 5.0, 9.0, 250.0, 650.0, 175.0, 50.0, 0.15],
            unit_id: 0x6877_6174,
            ..Default::default()
        });
        let want = [1.5, 12.0, 5.0, 9.0, 250.0, 650.0, 175.0, 50.0, 0.15];
        for (i, w) in want.iter().enumerate() {
            assert_eq!(
                level_data(&def, 1, i),
                *w,
                "Data[{}]",
                (b'A' + i as u8) as char
            );
        }
        assert_eq!(def.unit_id(1), 0x6877_6174);
        // V38：越界等级（level >= count）读 0。
        assert_eq!(level_data(&def, 2, 0), 0.0);
        assert_eq!(def.unit_id(2), 0);
    }

    #[test]
    fn representative_table_matches_true_bytes() {
        assert_eq!(REPRESENTATIVE_SPELLS.len(), 17, "17 个代表类");
        for rep in REPRESENTATIVE_SPELLS {
            assert_eq!(rep.four_cc.len(), 4);
            // 只有 AHwe/AOsf 直接覆盖 vt+0x3c0。
            if rep.dispatch_slot == 0 {
                assert!(
                    rep.four_cc == "AHwe" || rep.four_cc == "AOsf",
                    "{} 直接覆盖 vt+0x3c0",
                    rep.four_cc
                );
                assert_ne!(rep.vt_3c0, VT_3C0_BASE);
            } else {
                assert_eq!(rep.vt_3c0, VT_3C0_BASE, "{} 继承基类", rep.four_cc);
            }
        }
        // 抽查两条真字节锚。
        let ahbz = REPRESENTATIVE_SPELLS
            .iter()
            .find(|r| r.four_cc == "AHbz")
            .unwrap();
        assert_eq!(ahbz.vt, 0x6F9C_44C0);
        assert_eq!(ahbz.dispatch_impl, 0x6F4A_BF10);
        let ahhb = REPRESENTATIVE_SPELLS
            .iter()
            .find(|r| r.four_cc == "AHhb")
            .unwrap();
        assert_eq!(ahhb.dispatch_impl, 0x6F5B_9FC0);
    }
}
