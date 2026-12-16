//! U-S20 首批：雷击弹体命中/终局处理 `0x6f56b690`（转录级闭合）。
//!
//! **定位**：`CMissileThunderBolt` 虚表 `0x6fa02a10` slot47（`vt+0xbc`）＝E-0310 增补三
//! Q3 表 `AHtb`/`ANfb`（`vt+0x424=0x6f56e3f0` 发射）注记「Missile(DataA=dmg, Dur/HeroDur=
//! stun) → 0x6f56ea20」的单体追踪弹道命中侧宿主体。
//!
//! **证据锚**：
//! - E-0169 增补九（`docs/evidence/e0169.md`；ABILITY-HOST-NAMES-EV，R416 定谳①）；
//!   `evidence/summaries/ability-host-names-ev.txt` Q1–Q3/Q3b＋T1 全转录（78/78 PASS）；
//! - E-0169 增补十（ABILITY-TAIL-EV，R417 定谳③-5 二段转发薄壳 `0x6f46e090`、定谳③-6
//!   `'BPSE'` 键 AGILE 借出链 `0x6f483a10`、定谳③-7 就地构造 `0x6f3cdc00`、定谳⑤
//!   `'BPSE'` 键常量体 `0x6f511f10`）；`evidence/summaries/ability-tail-ev.txt` Q5–Q7/Q9；
//! - E-0310 增补四 9.4（Spell Shield 扫描体 `0x6f46e2a0`，`spell::shield` 同锚）；E-0310 Q1
//!   （`Unit_FindAbility@0x6f46f440`）。
//!
//! **转录说明**：逐句照 T1（extent `[0x6f56b690,0x6f56b7c3)` 307B），动作序＝真字节调用序。
//! 被调体结果一律显式输入（宿主供给），本模块只承载门序、分支与各调用的实参形。
//!
//! **显式未决**：两句柄对 `[this+0xa0/+0xa4]`（本档 `unit_a`）与 `[this+0x2c/+0x30]`
//! （本档 `unit_b`）的施法者/目标域归属（E-0169 R416 沿留②＝运行期他机；E-0250 延迟对象
//! `+0xa0` 目标 bind 同型仅为推定，本档不采）；`0x6f6b2450`（主效果路首调）、`this vt+0xa8`
//! （slot42 终局）、`vt+0x360`（slot216）/`vt+0x358`（slot214）、`0x6f46dd80`/`0x6f50fe30`
//! 的语义；单位 `vt+0x114`(slot69)/`vt+0x11c`(slot71) 业务名与 `byte [unit+0x20] & 8` 的位名；
//! 发射体 `0x6f56e3f0` 与弹道核 `0x6f56ea20` 体级。**零执行向量**（仅静态转录）。

/// 弹体命中/终局处理体入口（extent `[0x6f56b690,0x6f56b7c3)` 307B）。
pub const FN_MISSILE_HIT: u32 = 0x6F56_B690;
/// `CMissileThunderBolt` 虚表基址（RTTI `.?AVCMissileThunderBolt@@`）。
pub const MISSILE_THUNDER_BOLT_VT: u32 = 0x6FA0_2A10;
/// 命中体所在槽（slot47）。
pub const MISSILE_HIT_SLOT_OFF: u32 = 0xBC;
/// 句柄对解析体（`[this+0xa0/+0xa4] & -1 → 0`，非空尾跳 `0x6f044150`）。
pub const FN_RESOLVE_PAIR_A: u32 = 0x6F6B_4AA0;
/// Spell Shield 拦截体（`spell::shield` 同锚；E-0310 增补四 9.4）。
pub const FN_SPELL_SHIELD_SCAN: u32 = 0x6F46_E2A0;
/// 主效果路首调（语义沿留）。
pub const FN_PRE_MAIN: u32 = 0x6F6B_2450;
/// 句柄对解引用（E-0250 族「handle-pair-resolve」）。
pub const FN_HANDLE_RESOLVE: u32 = 0x6F04_4150;
/// 单位有效性门。
pub const FN_UNIT_GATE: u32 = 0x6F66_7A80;
/// `'BPSE'` 四CC键常量体（6B `mov eax,0x42505345; ret`）。
pub const FN_BPSE_KEY: u32 = 0x6F51_1F10;
/// `'BPSE'`（内存字节 `45 53 50 42`）。
pub const BPSE_FOURCC: u32 = 0x4250_5345;
/// `Unit_FindAbility`（E-0310 Q1；库称 GetOrAdd，`ret 0x14` 五栈参）。
pub const FN_FIND_ABILITY: u32 = 0x6F46_F440;
/// 就地构造体级（extent `[0x6f3cdc00,0x6f3cdd35)` 309B）。
pub const FN_INPLACE_CTOR: u32 = 0x6F3C_DC00;
/// `'BPSE'` 键 AGILE 借出链（借缺省记录）。
pub const FN_BORROW_BPSE: u32 = 0x6F48_3A10;
/// 二段转发薄壳（`0x6f46dd80` → `0x6f50fe30`）。
pub const FN_ADD_ABILITY: u32 = 0x6F46_E090;
/// 二段转发第一段（E-0310 Q1 `Unit_InsertAbil`）。
pub const FN_ADD_ABILITY_STAGE1: u32 = 0x6F46_DD80;
/// 二段转发第二段（以参为 this；语义沿留）。
pub const FN_ADD_ABILITY_STAGE2: u32 = 0x6F50_FE30;
/// 弹体终局槽（`this vt+0xa8`，slot42）。
pub const MISSILE_FINALIZE_SLOT_OFF: u32 = 0xA8;
/// 借出记录的能力槽（slot214）。
pub const BPSE_SLOT214_OFF: u32 = 0x358;
/// 就地构造记录的能力槽（slot216）。
pub const BPSE_SLOT216_OFF: u32 = 0x360;
/// 单位死亡位（`[unit+0x5c] & 0x100`；E-0310 V25）。
pub const UNIT_FLAG_DEAD: u32 = 0x100;
/// `byte [unit+0x20] & 8` 门位（位名沿留）。
pub const UNIT_FLAG_20_BIT3: u8 = 8;
/// `vt+0x114`(slot69) 返回 al 的过滤位。
pub const SLOT69_FILTER: u8 = 8;
/// `Unit_FindAbility` 五栈参：`('BPSE', 0, 0, 1, 1)`。
pub const FIND_ABILITY_ARGS: [u32; 5] = [BPSE_FOURCC, 0, 0, 1, 1];

/// 命中体输入（`this`＝弹体；被调体结果由宿主显式供给）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MissileHitInput {
    /// `0x6f6b4aa0(this)`（`[this+0xa0/+0xa4]` 句柄对）解析值。
    pub pair_a: u32,
    /// `0x6f667a80(pair_a)` → `edi`（本档 `unit_a`）。
    pub unit_a: u32,
    /// `[this+0xb0]`（0 则跳过盾检）。
    pub field_b0: u32,
    /// `[this+0xac]`。
    pub field_ac: u32,
    /// `0x6f46e2a0(unit_a, [this+0xac], [this+0xb0], 0)` 返回值。
    pub spell_shield: u32,
    /// `[this+0x30] & [this+0x2c] != -1` 时的解析值（`0x6f044150`），否则 0。
    pub pair_b: u32,
    /// `0x6f667a80(pair_b)` → `[ebp-4]`（本档 `unit_b`）。
    pub unit_b: u32,
    /// `[unit_a+0x5c]`。
    pub unit_a_flags_5c: u32,
    /// `byte [unit_a+0x20]`。
    pub unit_a_flags_20: u8,
    /// `unit_a->vt+0x114`(slot69) 返回的 al。
    pub unit_a_slot69_al: u8,
    /// `unit_a->vt+0x11c`(slot71) 返回值。
    pub unit_a_slot71: u32,
    /// `0x6f46f440(unit_a; 'BPSE', 0, 0, 1, 1)` 返回值（0＝无此能力 → 借缺省记录）。
    pub bpse_ability: u32,
    /// `0x6f483a10()` 借出记录（仅 `bpse_ability == 0` 支被调）。
    pub borrowed_bpse: u32,
    /// `[this+0x94]`（以 `&[this+0x94]` 传入 slot214/216）。
    pub field_94: u32,
}

/// 命中体动作（顺序＝真字节调用序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MissileHitStep {
    /// `0x6f6b4aa0(this)` → `0x6f667a80` → `edi`。
    ResolveUnitA,
    /// `0x6f46e2a0(unit_a, [this+0xac], [this+0xb0], 0)`（Spell Shield 拦截）。
    SpellShieldCheck,
    /// `this->vt+0xa8(this)`（slot42 终局）。
    FinalizeSlot42,
    /// `0x6f6b2450(this)`（主效果路首调）。
    PreMain,
    /// `[this+0x2c/+0x30]` 句柄对 → `0x6f044150`/0 → `0x6f667a80` → `unit_b`。
    ResolveUnitB,
    /// `unit_a == 0` 门（0x6f56b709）之后的死亡位门 `[unit_a+0x5c] & 0x100`。
    FilterDead,
    /// `byte [unit_a+0x20] & 8` 门。
    FilterFlag20Bit3,
    /// `unit_a->vt+0x114`(slot69) `al & 8` 门。
    FilterSlot69,
    /// `unit_a->vt+0x11c`(slot71) 非零门。
    FilterSlot71,
    /// `0x6f511f10()` → `'BPSE'` → `0x6f46f440(unit_a; 'BPSE', 0, 0, 1, 1)`。
    FindBpse,
    /// `0x6f3cdc00(&local, bpse, 0)` →
    /// `bpse->vt+0x360(bpse, &local, &[this+0x94], unit_b)`（slot216）。
    InplaceCtorAndSlot216 {
        /// 就地构造的能力记录。
        ability: u32,
        /// 第 4 栈参。
        unit_b: u32,
    },
    /// `0x6f483a10()` 借缺省 `'BPSE'` 记录。
    BorrowDefault,
    /// `rec->vt+0x358(rec, unit_a, &[this+0x94], unit_b)`（slot214）。
    Slot214 {
        /// 借出记录。
        record: u32,
        /// 第 1 栈参。
        unit_a: u32,
        /// 第 3 栈参。
        unit_b: u32,
    },
    /// `0x6f46e090(unit_a, rec)`（二段转发）。
    AddAbility {
        /// 宿主单位。
        unit_a: u32,
        /// 能力记录。
        ability: u32,
    },
}

/// 命中体出口。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MissileHitExit {
    /// 盾拦截 → slot42 终局。
    Slot42Finalized,
    /// `unit_b` 门为 0。
    UnitBNull,
    /// `unit_a` 过滤链拒（`unit_a==0`／死亡位／`+0x20` bit3／slot69／slot71）。
    FilterRejected,
    /// 主效果路走完（slot216 或 slot214＋挂能力）。
    Done,
}

/// 命中体 `0x6f56b690(this)`：逐句照 T1。
pub fn missile_hit(input: &MissileHitInput) -> (Vec<MissileHitStep>, MissileHitExit) {
    let mut steps = vec![MissileHitStep::ResolveUnitA];
    let unit_a = input.unit_a;
    // 0x6f56b6a8：[this+0xb0]≠0 ∧ edi≠0 → Spell Shield 拦截；非零 → slot42 终局。
    if input.field_b0 != 0 && unit_a != 0 {
        steps.push(MissileHitStep::SpellShieldCheck);
        if input.spell_shield != 0 {
            steps.push(MissileHitStep::FinalizeSlot42);
            return (steps, MissileHitExit::Slot42Finalized);
        }
    }
    // 0x6f56b6da：主效果路首调；0x6f56b6e1..：句柄对 [this+0x2c/+0x30] → unit_b。
    steps.push(MissileHitStep::PreMain);
    steps.push(MissileHitStep::ResolveUnitB);
    if input.unit_b == 0 {
        return (steps, MissileHitExit::UnitBNull);
    }
    // 0x6f56b709..0x6f56b746：owner 过滤五连。
    if unit_a == 0 {
        return (steps, MissileHitExit::FilterRejected);
    }
    steps.push(MissileHitStep::FilterDead);
    if input.unit_a_flags_5c & UNIT_FLAG_DEAD != 0 {
        return (steps, MissileHitExit::FilterRejected);
    }
    steps.push(MissileHitStep::FilterFlag20Bit3);
    if input.unit_a_flags_20 & UNIT_FLAG_20_BIT3 != 0 {
        return (steps, MissileHitExit::FilterRejected);
    }
    steps.push(MissileHitStep::FilterSlot69);
    if input.unit_a_slot69_al & SLOT69_FILTER != 0 {
        return (steps, MissileHitExit::FilterRejected);
    }
    steps.push(MissileHitStep::FilterSlot71);
    if input.unit_a_slot71 != 0 {
        return (steps, MissileHitExit::FilterRejected);
    }
    // 0x6f56b748..0x6f56b75c：'BPSE' → Unit_FindAbility(unit_a; 五栈参)。
    steps.push(MissileHitStep::FindBpse);
    if input.bpse_ability != 0 {
        // 0x6f56b762..0x6f56b785：就地构造 → slot216。
        steps.push(MissileHitStep::InplaceCtorAndSlot216 {
            ability: input.bpse_ability,
            unit_b: input.unit_b,
        });
        return (steps, MissileHitExit::Done);
    }
    // 0x6f56b792..0x6f56b7b7：借缺省记录 → slot214 → 二段转发挂能力。
    steps.push(MissileHitStep::BorrowDefault);
    steps.push(MissileHitStep::Slot214 {
        record: input.borrowed_bpse,
        unit_a,
        unit_b: input.unit_b,
    });
    steps.push(MissileHitStep::AddAbility {
        unit_a,
        ability: input.borrowed_bpse,
    });
    (steps, MissileHitExit::Done)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> MissileHitInput {
        MissileHitInput {
            pair_a: 0x3000_0000,
            unit_a: 0x3000_0000,
            field_b0: 0x9000_0000,
            field_ac: 0x9100_0000,
            spell_shield: 0,
            pair_b: 0x4000_0000,
            unit_b: 0x4000_0000,
            unit_a_flags_5c: 0,
            unit_a_flags_20: 0,
            unit_a_slot69_al: 0,
            unit_a_slot71: 0,
            bpse_ability: 0x6000_0000,
            borrowed_bpse: 0x6100_0000,
            field_94: 0x1234,
        }
    }

    #[test]
    fn shield_intercept_finalizes_slot42() {
        let mut inp = base();
        inp.spell_shield = 1;
        let (steps, exit) = missile_hit(&inp);
        assert_eq!(exit, MissileHitExit::Slot42Finalized);
        assert_eq!(
            steps,
            vec![
                MissileHitStep::ResolveUnitA,
                MissileHitStep::SpellShieldCheck,
                MissileHitStep::FinalizeSlot42,
            ]
        );
        // [this+0xb0]==0 → 不查盾、不走终局，直接主效果路。
        let mut inp = base();
        inp.field_b0 = 0;
        inp.spell_shield = 1;
        let (steps, exit) = missile_hit(&inp);
        assert_eq!(exit, MissileHitExit::Done);
        assert!(!steps.contains(&MissileHitStep::SpellShieldCheck));
        assert!(!steps.contains(&MissileHitStep::FinalizeSlot42));
    }

    #[test]
    fn unit_b_null_exits_before_filters() {
        let mut inp = base();
        inp.unit_b = 0;
        let (steps, exit) = missile_hit(&inp);
        assert_eq!(exit, MissileHitExit::UnitBNull);
        assert_eq!(steps.last(), Some(&MissileHitStep::ResolveUnitB));
    }

    #[test]
    fn owner_filter_chain_order() {
        let full = |inp: &MissileHitInput| {
            let (steps, exit) = missile_hit(inp);
            (exit, steps.last().copied())
        };
        // 五连门各自出口；越靠前越先退。
        let mut inp = base();
        inp.unit_a = 0;
        assert_eq!(
            full(&inp),
            (
                MissileHitExit::FilterRejected,
                Some(MissileHitStep::ResolveUnitB)
            )
        );
        let mut inp = base();
        inp.unit_a_flags_5c = 0x100;
        assert_eq!(
            full(&inp),
            (
                MissileHitExit::FilterRejected,
                Some(MissileHitStep::FilterDead)
            )
        );
        let mut inp = base();
        inp.unit_a_flags_20 = 0x08;
        assert_eq!(
            full(&inp),
            (
                MissileHitExit::FilterRejected,
                Some(MissileHitStep::FilterFlag20Bit3)
            )
        );
        let mut inp = base();
        inp.unit_a_slot69_al = 0x08;
        assert_eq!(
            full(&inp),
            (
                MissileHitExit::FilterRejected,
                Some(MissileHitStep::FilterSlot69)
            )
        );
        let mut inp = base();
        inp.unit_a_slot71 = 1;
        assert_eq!(
            full(&inp),
            (
                MissileHitExit::FilterRejected,
                Some(MissileHitStep::FilterSlot71)
            )
        );
        // 其余位不触发对应门。
        let mut inp = base();
        inp.unit_a_flags_5c = 0x4000_0000;
        inp.unit_a_flags_20 = 0x07;
        inp.unit_a_slot69_al = 0xF7;
        assert_eq!(full(&inp).0, MissileHitExit::Done);
    }

    #[test]
    fn bpse_found_uses_slot216_missing_borrows() {
        let (steps, exit) = missile_hit(&base());
        assert_eq!(exit, MissileHitExit::Done);
        assert_eq!(
            *steps.last().unwrap(),
            MissileHitStep::InplaceCtorAndSlot216 {
                ability: 0x6000_0000,
                unit_b: 0x4000_0000,
            }
        );
        assert!(!steps.contains(&MissileHitStep::BorrowDefault));
        let mut inp = base();
        inp.bpse_ability = 0;
        let (steps, exit) = missile_hit(&inp);
        assert_eq!(exit, MissileHitExit::Done);
        assert_eq!(
            steps[steps.len() - 3..],
            [
                MissileHitStep::BorrowDefault,
                MissileHitStep::Slot214 {
                    record: 0x6100_0000,
                    unit_a: 0x3000_0000,
                    unit_b: 0x4000_0000,
                },
                MissileHitStep::AddAbility {
                    unit_a: 0x3000_0000,
                    ability: 0x6100_0000,
                },
            ]
        );
        assert_eq!(BPSE_FOURCC, 0x4250_5345);
        assert_eq!(FIND_ABILITY_ARGS, [BPSE_FOURCC, 0, 0, 1, 1]);
    }
}
