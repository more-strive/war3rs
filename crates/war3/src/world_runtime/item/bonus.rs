//! `CAbility vt+0x2d4` 绿字加成写入槽与 `Unit_CollectHeroBonuses` 汇总（E-0309
//! 契约 I5＋增补一 U-I2；闭合 E-0308 U-H5 物品三围侧；2026-12-02 I2-W 写码窗，
//! 纯消费零新取证）。
//!
//! 证据：`docs/evidence/e0309.md` Q4 与增补一 U-I2；`docs/evidence/e0308.md` Q3——
//! - 全镜像 499 个 `CAbility*`/`CItem*` TypeDescriptor：`vt+0x2d4` 槽共 16 个实现，
//!   464 类共用基类 `0x6f3fa600`（单指令 `ret 8` 空桩），其余 15 个非空覆写；
//! - `CAbilityAttributeBonus::vt+0x2d4`（`0x6f53d100`；`vt=0x6f9ef8ac`；`vt+0x1c` 返
//!   `'AIab'`＝`0x41496162`）：`buf1+0x50`(STR)=`[this+0x94]`、`+0x54`(AGI)=`[this+0x8c]`、
//!   `+0x58`(INT)=`[this+0x90]`（真字节 3/3）；
//! - `CAbilityAttributeModSkill::vt+0x2d4`（`0x6f53d510`；`vt=0x6f9f0020`；`vt+0x1c` 返
//!   `'Aamk'`＝`0x41616d6b`）：`+0x50`=`[this+0x88]`、`+0x54`=`[this+0x80]`、
//!   `+0x58`=`[this+0x84]`（真字节 3/3）；
//! - `CAbilityDefenseBonus`（`0x6f53d920`）：`buf+0x24`＝`[this+0x88]`；
//!   `CAbilityMoveSpeedBonus`（`0x6f53d960`）：`buf+0x28`＝`[this+0x88]`；
//!   `CAbilityAttackSpeedBonus`（`0x6f53d0c0`）：`buf+0x1c/+0x20`＝`[this+0x88]`
//!   （真字节 4/4）；`CAbilityAttackBonus`（`0x6f53d010`）：`buf+0x04/+0x08`
//!   （atk0/atk1）——仅静态，来源字段未记，不入本模块；
//! - `'AIab'` 装载（`CAbilityAttributeBonus::vt+0x80@0x6f53f5f0`）：`SStrPrintf("%s%d")`
//!   取 **`DataA1`**→`[+0x8c]`(AGI)、**`DataB1`**→`[+0x90]`(INT)、**`DataC1`**→
//!   `[+0x94]`(STR)，经 `0x6f68fe20`＋`0x6f052f30` 转整数；
//! - `Unit_CollectHeroBonuses@0x6f46f570`（E-0308 Q3）：遍历单位所有 `CAbility`
//!   （`vt+0x2d4`），汇总绿字加成 `buf1+0x50(STR)/+0x54(AGI)/+0x58(INT)`，
//!   `GetHeroStr/Agi/Int(includeBonuses=0)` 从 `total_*` 中减去。
//!
//! 边界：
//! - **`'Aamk'`（`CAbilityAttributeModSkill`）的装载字段未证（U-I10；U-I2 只闭
//!   `'AIab'` 的 `DataA1/B1/C1`）**——写入槽落码，数值由调用方显式给定；
//! - 汇总范围＝三围整数槽（E-0308 明确的「汇总绿字加成」面）；攻/防/移速/攻速
//!   四族的**单能力写入**已对拍，但多能力并存时的汇总方式与消费侧（施加到
//!   单位攻/防/移速/攻速域）未取证——[`collect_unit_bonuses`] 不汇总这四槽；
//! - `0x6f68fe20`（文本→浮点）实现未逐：产品＝IEEE 解析后过 `FUN_6f052f30`
//!   向零截断（整数值文本两者等价）；
//! - `level` 即 `SStrPrintf("%s%d")` 的等级实参（证据登记值为 `1`）；其余等级按
//!   同一字段名式取值。

use crate::slk::SlkDoc;
use crate::world_runtime::hero::attrs::HeroAttrBonuses;
use crate::world_runtime::motion_angle::fixed_trunc;

/// `'AIab'`（`CAbilityAttributeBonus` 的 `vt+0x1c` 精确返回值）。
pub const FOURCC_AIAB: u32 = 0x4149_6162;
/// `'Aamk'`（`CAbilityAttributeModSkill` 的 `vt+0x1c` 精确返回值）。
pub const FOURCC_AAMK: u32 = 0x4161_6d6b;

/// `vt+0x2d4` 基类实现（单指令 `ret 8`；464 类共用）。
pub const FN_VT2D4_BASE: u32 = 0x6f3f_a600;
/// `CAbilityAttackBonus::vt+0x2d4`（来源字段未记——不入本模块）。
pub const FN_VT2D4_ATTACK_BONUS: u32 = 0x6f53_d010;
/// `CAbilityAttackSpeedBonus::vt+0x2d4`。
pub const FN_VT2D4_ATTACK_SPEED_BONUS: u32 = 0x6f53_d0c0;
/// `CAbilityAttributeBonus::vt+0x2d4`。
pub const FN_VT2D4_ATTRIBUTE_BONUS: u32 = 0x6f53_d100;
/// `CAbilityAttributeModSkill::vt+0x2d4`。
pub const FN_VT2D4_ATTRIBUTE_MOD_SKILL: u32 = 0x6f53_d510;
/// `CAbilityDefenseBonus::vt+0x2d4`。
pub const FN_VT2D4_DEFENSE_BONUS: u32 = 0x6f53_d920;
/// `CAbilityMoveSpeedBonus::vt+0x2d4`。
pub const FN_VT2D4_MOVE_SPEED_BONUS: u32 = 0x6f53_d960;

/// `CAbilityAttributeBonus` `vt+0x1c` 体（`mov eax, 'AIab'`）。
pub const FN_FOURCC_AIAB: u32 = 0x6f53_ebe0;
/// `CAbilityAttributeModSkill` `vt+0x1c` 体（`mov eax, 'Aamk'`）。
pub const FN_FOURCC_AAMK: u32 = 0x6f53_ec00;
/// `CAbilityAttributeBonus::vt+0x80`（`DataA1/B1/C1` 装载体）。
pub const FN_ABILITY_BONUS_LOAD: u32 = 0x6f53_f5f0;
/// `CAbilityAttributeBonus` vtable。
pub const VT_CABILITY_ATTRIBUTE_BONUS: u32 = 0x6f9e_f8ac;
/// `CAbilityAttributeModSkill` vtable。
pub const VT_CABILITY_ATTRIBUTE_MOD_SKILL: u32 = 0x6f9f_0020;

/// `buf1+0x04`（atk0——`CAbilityAttackBonus` 写入槽，未入本模块）。
pub const BONUS_OFF_ATK0: usize = 0x04;
/// `buf1+0x08`（atk1——同上）。
pub const BONUS_OFF_ATK1: usize = 0x08;
/// `buf1+0x1c`（攻速加成 0）。
pub const BONUS_OFF_ATTACK_SPEED0: usize = 0x1c;
/// `buf1+0x20`（攻速加成 1）。
pub const BONUS_OFF_ATTACK_SPEED1: usize = 0x20;
/// `buf1+0x24`（护甲加成）。
pub const BONUS_OFF_DEFENSE: usize = 0x24;
/// `buf1+0x28`（移速加成）。
pub const BONUS_OFF_MOVE_SPEED: usize = 0x28;
/// `buf1+0x50`（STR 绿字）。
pub const BONUS_OFF_STR: usize = 0x50;
/// `buf1+0x54`（AGI 绿字）。
pub const BONUS_OFF_AGI: usize = 0x54;
/// `buf1+0x58`（INT 绿字）。
pub const BONUS_OFF_INT: usize = 0x58;

/// `CAbilityAttributeBonus+0x8c`（AGI＝`DataA{n}`）。
pub const ATTR_BONUS_OFF_AGI: u32 = 0x8c;
/// `CAbilityAttributeBonus+0x90`（INT＝`DataB{n}`）。
pub const ATTR_BONUS_OFF_INT: u32 = 0x90;
/// `CAbilityAttributeBonus+0x94`（STR＝`DataC{n}`）。
pub const ATTR_BONUS_OFF_STR: u32 = 0x94;
/// `CAbilityAttributeModSkill+0x80`（AGI）。
pub const ATTR_MOD_OFF_AGI: u32 = 0x80;
/// `CAbilityAttributeModSkill+0x84`（INT）。
pub const ATTR_MOD_OFF_INT: u32 = 0x84;
/// `CAbilityAttributeModSkill+0x88`（STR）。
pub const ATTR_MOD_OFF_STR: u32 = 0x88;
/// Defense／MoveSpeed／AttackSpeed 三族共用的取值字段 `+0x88`。
pub const SINGLE_OFF_88: u32 = 0x88;

/// `Unit_CollectHeroBonuses` 的汇总缓冲（原版 `buf1`；字段名后缀＝偏移）。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct UnitBonusBuffer {
    pub atk0_04: i32,
    pub atk1_08: i32,
    pub attack_speed_1c: f32,
    pub attack_speed_20: f32,
    pub defense_24: f32,
    pub move_speed_28: f32,
    pub str_50: i32,
    pub agi_54: i32,
    pub int_58: i32,
}

/// `CAbilityAttributeBonus`（'AIab'）数值槽。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct AttributeBonusState {
    pub agi_8c: i32,
    pub int_90: i32,
    pub str_94: i32,
}

/// `CAbilityAttributeModSkill`（'Aamk'）数值槽（装载字段未证＝U-I10）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct AttributeModSkillState {
    pub agi_80: i32,
    pub int_84: i32,
    pub str_88: i32,
}

/// `CAbilityDefenseBonus` 数值槽。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct DefenseBonusState {
    pub value_88: f32,
}

/// `CAbilityMoveSpeedBonus` 数值槽。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct MoveSpeedBonusState {
    pub value_88: f32,
}

/// `CAbilityAttackSpeedBonus` 数值槽。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct AttackSpeedBonusState {
    pub value_88: f32,
}

/// 有 `vt+0x2d4` 覆写（或基类空桩）的能力面——`Unit_CollectHeroBonuses` 的遍历项。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BonusAbility {
    /// 基类 `0x6f3fa600`（`ret 8`，不写任何槽）。
    Base,
    AttributeBonus(AttributeBonusState),
    AttributeModSkill(AttributeModSkillState),
    DefenseBonus(DefenseBonusState),
    MoveSpeedBonus(MoveSpeedBonusState),
    AttackSpeedBonus(AttackSpeedBonusState),
}

impl BonusAbility {
    /// `vt+0x2d4` 体地址。
    pub const fn body_va(&self) -> u32 {
        match self {
            BonusAbility::Base => FN_VT2D4_BASE,
            BonusAbility::AttributeBonus(_) => FN_VT2D4_ATTRIBUTE_BONUS,
            BonusAbility::AttributeModSkill(_) => FN_VT2D4_ATTRIBUTE_MOD_SKILL,
            BonusAbility::DefenseBonus(_) => FN_VT2D4_DEFENSE_BONUS,
            BonusAbility::MoveSpeedBonus(_) => FN_VT2D4_MOVE_SPEED_BONUS,
            BonusAbility::AttackSpeedBonus(_) => FN_VT2D4_ATTACK_SPEED_BONUS,
        }
    }

    /// `vt+0x2d4` 体转录：只写本体的槽（覆写语义——真字节体为 `mov [buf+off], [this+off]`）。
    pub fn write_2d4(&self, buf: &mut UnitBonusBuffer) {
        match self {
            BonusAbility::Base => {}
            BonusAbility::AttributeBonus(s) => {
                buf.str_50 = s.str_94;
                buf.agi_54 = s.agi_8c;
                buf.int_58 = s.int_90;
            }
            BonusAbility::AttributeModSkill(s) => {
                buf.str_50 = s.str_88;
                buf.agi_54 = s.agi_80;
                buf.int_58 = s.int_84;
            }
            BonusAbility::DefenseBonus(s) => buf.defense_24 = s.value_88,
            BonusAbility::MoveSpeedBonus(s) => buf.move_speed_28 = s.value_88,
            BonusAbility::AttackSpeedBonus(s) => {
                buf.attack_speed_1c = s.value_88;
                buf.attack_speed_20 = s.value_88;
            }
        }
    }
}

/// `Unit_CollectHeroBonuses@0x6f46f570`：逐能力调 `vt+0x2d4`，**汇总三围绿字**
/// （`buf1+0x50/+0x54/+0x58`，整数相加）。攻/防/移速/攻速四槽的多能力汇总方式
/// 未取证——不汇总（保持 0）。
pub fn collect_unit_bonuses<'a>(
    abilities: impl IntoIterator<Item = &'a BonusAbility>,
) -> UnitBonusBuffer {
    let mut sum = UnitBonusBuffer::default();
    for ability in abilities {
        let one = {
            let mut one = UnitBonusBuffer::default();
            ability.write_2d4(&mut one);
            one
        };
        sum.str_50 = sum.str_50.wrapping_add(one.str_50);
        sum.agi_54 = sum.agi_54.wrapping_add(one.agi_54);
        sum.int_58 = sum.int_58.wrapping_add(one.int_58);
    }
    sum
}

impl UnitBonusBuffer {
    /// 三围绿字（`buf1+0x50/+0x54/+0x58` → 英雄域 [`HeroAttrBonuses`]）。
    pub const fn attr_bonuses(&self) -> HeroAttrBonuses {
        HeroAttrBonuses {
            str_bonus: self.str_50,
            agi_bonus: self.agi_54,
            int_bonus: self.int_58,
        }
    }
}

/// `'AIab'` 的等级字段名（`SStrPrintf("%s%d", "DataA", level)`）。
pub fn ability_bonus_field_name(letter: char, level: u32) -> String {
    format!("Data{letter}{level}")
}

/// `CAbilityAttributeBonus::vt+0x80@0x6f53f5f0`：`DataA{level}`→`+0x8c`(AGI)、
/// `DataB{level}`→`+0x90`(INT)、`DataC{level}`→`+0x94`(STR)，经 `0x6f052f30` 向零
/// 截断转整数。`field`＝按字段名取浮点值（`None`＝字段缺失→整体不装载）。
pub fn load_attribute_bonus(
    field: impl Fn(&str) -> Option<f32>,
    level: u32,
) -> Option<AttributeBonusState> {
    Some(AttributeBonusState {
        agi_8c: fixed_trunc(field(&ability_bonus_field_name('A', level))?),
        int_90: fixed_trunc(field(&ability_bonus_field_name('B', level))?),
        str_94: fixed_trunc(field(&ability_bonus_field_name('C', level))?),
    })
}

fn slk_row_of(doc: &SlkDoc<'_>, row_key: &[u8]) -> Option<usize> {
    let (max_row, _) = doc.extent();
    (1..=max_row).find(|&r| doc.row_key(r) == Some(row_key))
}

fn slk_col_of(doc: &SlkDoc<'_>, col_name: &[u8]) -> Option<usize> {
    let (_, max_col) = doc.extent();
    (0..=max_col).find(|&c| doc.column_name(c) == Some(col_name))
}

fn slk_cell_f32(doc: &SlkDoc<'_>, row: usize, col: usize) -> Option<f32> {
    let cell = doc.cell(col, row)?;
    std::str::from_utf8(cell.value)
        .ok()
        .and_then(|s| s.trim_start().parse::<f32>().ok())
}

/// 从 `AbilityData.slk` 行装载 `'AIab'` 数值（行键＝`ability_id`；`War3Patch.mpq`
/// 生效，E-0310 Q1）。`level`＝字段名等级后缀。
pub fn load_attribute_bonus_from_slk(
    doc: &SlkDoc<'_>,
    ability_id: &[u8],
    level: u32,
) -> Option<AttributeBonusState> {
    let row = slk_row_of(doc, ability_id)?;
    load_attribute_bonus(
        |name| {
            let col = slk_col_of(doc, name.as_bytes())?;
            slk_cell_f32(doc, row, col)
        },
        level,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_writes_nothing_and_offsets_pinned() {
        let mut buf = UnitBonusBuffer::default();
        BonusAbility::Base.write_2d4(&mut buf);
        assert_eq!(buf, UnitBonusBuffer::default());
        assert_eq!(BonusAbility::Base.body_va(), 0x6f3f_a600);
        assert_eq!(
            (
                BONUS_OFF_STR,
                BONUS_OFF_AGI,
                BONUS_OFF_INT,
                BONUS_OFF_DEFENSE,
                BONUS_OFF_MOVE_SPEED,
                BONUS_OFF_ATTACK_SPEED0,
                BONUS_OFF_ATTACK_SPEED1,
            ),
            (0x50, 0x54, 0x58, 0x24, 0x28, 0x1c, 0x20)
        );
        assert_eq!(
            (
                ATTR_BONUS_OFF_AGI,
                ATTR_BONUS_OFF_INT,
                ATTR_BONUS_OFF_STR,
                ATTR_MOD_OFF_AGI,
                ATTR_MOD_OFF_INT,
                ATTR_MOD_OFF_STR,
            ),
            (0x8c, 0x90, 0x94, 0x80, 0x84, 0x88)
        );
    }

    #[test]
    fn collect_sums_str_agi_int_only() {
        let abilities = [
            BonusAbility::AttributeBonus(AttributeBonusState {
                agi_8c: 5,
                int_90: 7,
                str_94: 11,
            }),
            BonusAbility::AttributeModSkill(AttributeModSkillState {
                agi_80: 2,
                int_84: 4,
                str_88: 6,
            }),
            BonusAbility::DefenseBonus(DefenseBonusState { value_88: 5.0 }),
            BonusAbility::Base,
        ];
        let sum = collect_unit_bonuses(&abilities);
        assert_eq!(
            sum.attr_bonuses(),
            HeroAttrBonuses {
                str_bonus: 17,
                agi_bonus: 7,
                int_bonus: 11
            }
        );
        assert_eq!(sum.defense_24, 0.0, "四族浮点槽汇总方式未证——不汇总");
    }

    #[test]
    fn aiab_load_uses_data_a_b_c_by_level_and_truncates() {
        let fields = |name: &str| match name {
            "DataA1" => Some(2.0),
            "DataB1" => Some(3.0),
            "DataC1" => Some(5.0),
            "DataA2" => Some(2.9),
            "DataB2" => Some(-0.5),
            "DataC2" => Some(6.0),
            _ => None,
        };
        assert_eq!(
            load_attribute_bonus(fields, 1),
            Some(AttributeBonusState {
                agi_8c: 2,
                int_90: 3,
                str_94: 5
            })
        );
        // 向零截断（FUN_6f052f30）：2.9→2、-0.5→0。
        assert_eq!(
            load_attribute_bonus(fields, 2),
            Some(AttributeBonusState {
                agi_8c: 2,
                int_90: 0,
                str_94: 6
            })
        );
        assert_eq!(load_attribute_bonus(fields, 3), None, "字段缺失→不装载");
    }
}
