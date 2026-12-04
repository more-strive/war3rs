// ── 护甲双模式（FUN_6f64fbf0 转录） ─────────────────────────────────────

use super::*;

/// 数值域未闭合拒绝（结构化；不吞调用不假定通过）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NumericRefusal {
    /// 负护甲表 DAT_6fbec2f8 未供给（运行期初始化域，写方未证=E-0240 未决②）。
    NegativeArmorTableNotSupplied,
    /// NaN 护甲：原版走负支、trunc→INT_MIN、`i≠−0x14 ∧ −i>19` 双不命中→
    /// `DAT_6fbec2f8[INT_MIN]` 野表索引=不可转录 UB→结构化拒绝。
    NanArmorWildTableIndex,
    /// 护甲取负夹取后仍出表带（如 −∞ 护甲；原版野读域）。
    NegativeArmorIndexOutOfRange { index: i32 },
    /// DamageBonus 查表索引越出平坦 56 项带（armor_idx 无界运行期值；原版野读域）。
    DamageBonusIndexOutOfRange { index: i64 },
    /// 友伤域切换分支触发而 DAT_6fbb8248 未供给。
    FriendlyMultiplierNotSupplied,
}

/// FUN_6f64fbf0（DefenseArmor 双模式；返回=承伤乘数）。
///
/// - `armor ≥ 0.0`（含 −0.0；NaN 比较不取≤）：`engine_div(1.0, 1.0 + armor×DA)`
///   （乘/加=宿主 f32 增补N 注册口径；除=FUN_6f052af0 位保留；DA=两级 getter
///   「DefenseArmor」index 0；+1.0 操作数=链序推导 R-RD-4）。
/// - `armor < 0`（或 NaN）：`i = −trunc(armor)`；`trunc≠−0x14 ∧ i>0x13 → i=0x14`
///   （trunc==−20 时例外不夹——两路同落表[20]，例外语义冗余如实转录）；NaN→
///   trunc=INT_MIN 野索引=拒绝；出带→拒绝。
pub fn defense_armor_multiplier(
    armor: f32,
    globals: &RuntimeGlobals,
    gameplay: &dyn GamePlaySource,
) -> Result<f32, NumericRefusal> {
    if 0.0f32 <= armor {
        // 正支：乘/加/除三连（班I 伪码 FUN_6f0527e0→FUN_6f0529d0→FUN_6f052af0）。
        let da = gameplay_constant(gameplay, "DefenseArmor", 0);
        let prod = armor * da;
        let sum = 1.0f32 + prod;
        Ok(engine_div_6f052af0(1.0, sum))
    } else {
        // 负支（含 NaN）。
        if armor.is_nan() {
            return Err(NumericRefusal::NanArmorWildTableIndex);
        }
        let table = globals
            .negative_armor_table
            .as_ref()
            .ok_or(NumericRefusal::NegativeArmorTableNotSupplied)?;
        let trunc = armor as i32; // FUN_6f052f30=C cast 截断（in-range 同形）
        let mut idx = trunc.wrapping_neg();
        // 班I 伪码：`if (iVar2 != -0x14 && 0x13 < iVar3) iVar3 = 0x14;`
        if trunc != -0x14 && idx > 0x13 {
            idx = 0x14;
        }
        if idx < 0 || idx > 0x14 as i32 {
            return Err(NumericRefusal::NegativeArmorIndexOutOfRange { index: idx });
        }
        Ok(table[idx as usize])
    }
}
