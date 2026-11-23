//! 攻击执行链（E-0257 消费刀；纯消费零新取证，2026-11-18）。
//!
//! 可执行转录（e0257.md 事实A/C/F+全链契约）：伤害掷算 [`damage_roll`]
//! （FUN_6f678540+掷骰核 FUN_6f1ce740：`damage=base×(roll(dice,sides)+plus)`；
//! dice≤16 直加/「>16 正态近似臂=结构化」）×取值包装 [`get_damage_amount`]
//! （FUN_6f47b230：武器 i 槽四参+负值归零）×伤害包 flags（0x100 近战/
//! 0x180 远程——FUN_6f685690 上层站归 E-0240 承伤管线）×闪避总站
//! [`evasion_check`]（FUN_6f46f3a0 能力链 best-rate+EvadeAttack 门+
//! CAbilityEvasion 双门）×miss 三源 [`missed`]（FUN_6f6b7160：闪避→
//! 第二判定〔体未取=沿留③〕→ChanceToMiss+高低地）×七槽契约常量
//! （CAbility 基类三同体四覆写）。
//!
//! 复用面（不重证）：护甲减伤公式/负护甲表/DamageBonus 乘法表=
//! [`super::receive_damage`]（E-0240 消费侧同 asm）；RNG 核
//! FUN_6f199400=E-0253 域——抽签值=调用方显式供给（V2 他机输入）。
//!
//! 武器槽选择域（E-0257 增补三/四消费，2026-11-23 R27）：位掩码归一化
//! [`mask_normalize`]（FUN_6f68c7b0）×攻击条件位组装 [`attack_bits_assemble`]
//! （FUN_6f691240）×攻击允许瀑布门 [`attack_gate`]（FUN_6f68aa30）×自目标双旗
//! [`self_flag_a`]/[`self_flag_b`]（FUN_6f695270/6f6952b0）×武器槽有效体
//! [`weapon_slot_valid`]（FUN_6f47c060，E-0269）×武器槽选择体
//! [`weapon_slot_select`]（FUN_6f479450 全式）。

// ===== 常量锚（e0257.md 事实A/C/F） =====

/// CAbilityAttack vtable（RTTI 链 TD 0x6fb92804→COL 0x6fa90770）。
pub const VT_CABILITY_ATTACK: u32 = 0x6f9a_ddbc;
/// CAbilityMove vtable（七槽对照基准，E-0250 事实J）。
pub const VT_CABILITY_MOVE: u32 = 0x6fa3_4fd8;
/// 执行体（CAbilityAttack::Execute；`this+0x2b8` 武器索引+`[0xdc+i*4]`
/// switch）。
pub const FN_ATTACK_EXECUTE: u32 = 0x6f47_6f80;
/// 上游执行站（CUnit 掩码对取目标）。
pub const FN_ATTACK_DISPATCH: u32 = 0x6f47_ce80;
/// 取值包装（CAbilityAttack::GetDamageAmount）。
pub const FN_GET_DAMAGE_AMOUNT: u32 = 0x6f47_b230;
/// 掷算核（`base×(roll+plus)`）。
pub const FN_DAMAGE_ROLL: u32 = 0x6f67_8540;
/// 掷骰核（≤16 直加；>16 正态近似）。
pub const FN_DICE_ROLL: u32 = 0x6f1c_e740;
/// 闪避总站（能力链 best-rate+EvadeAttack）。
pub const FN_EVASION_TOTAL: u32 = 0x6f46_f3a0;
/// miss 三源判定（CMissile::Missed）。
pub const FN_MISSED: u32 = 0x6f6b_7160;
/// 伤害包 flags：近战（`param_3==0 → 0x100`）。
pub const FLAGS_MELEE: u32 = 0x100;
/// 伤害包 flags：远程（`param_3!=0 → 0x180`）。
pub const FLAGS_RANGED: u32 = 0x180;
/// 掷骰上限（≤16 直加臂）。
pub const DICE_DIRECT_CAP: i32 = 16;
/// "Bogus request to roll 0 dice" 告警串锚（FUN_6f18ce10(5,…)）。
pub const BOGUS_DICE_WARN: u32 = 0x6fa4_cf38;

/// 七槽契约（事实A 表：CAbility 基类三同体四覆写——攻击/移动互证）。
pub mod seven_slots {
    /// +0xa0 取当前订单 id——**同体**（恒 0：0x6f3f68c0）。
    pub const ORDER_ID_GETTER: u32 = 0x6f3f_68c0;
    /// +0x254 即时点推入基——**同体**（0x6f41dc90）。
    pub const INSTANT_POINT_BASE: u32 = 0x6f41_dc90;
    /// +0x268 队空谓词——**同体**（0x6f3fc090）。
    pub const QUEUE_EMPTY_PRED: u32 = 0x6f3f_c090;
    /// +0x25c 点单推入——攻击覆写（移动 0x6f5e2f00）。
    pub const ATTACK_POINT_PUSH: u32 = 0x6f48_1720;
    /// +0x264 立即推入——攻击覆写（移动 0x6f5e2f80）。
    pub const ATTACK_IMMEDIATE_PUSH: u32 = 0x6f48_17a0;
    /// +0x300 点单插队接受集——攻击覆写。
    pub const ATTACK_POINT_SET: u32 = 0x6f47_8ce0;
    /// +0x304 立即插队接受集——攻击覆写。
    pub const ATTACK_IMMEDIATE_SET: u32 = 0x6f47_8c60;
}

// ===== 伤害掷算（事实C） =====

/// 掷骰产出。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DiceRoll {
    /// `dice≤16` 直加臂：`Σ (u64draw_k × sides >> 32)`——各值 ∈[0,sides)。
    Direct(i64),
    /// `dice>16` 正态近似臂（均值 `(sides-1)*dice`；FUN_6f1b35d0 精化+
    /// 半值取整+上界夹取体未逐=**结构化不猜值**——沿留①）。
    NormalApproxUnclosed { dice: i32, sides: i32 },
}

/// 掷骰核（FUN_6f1ce740：dice≤0→0 告警臂归上层；≤16 直加；>16 结构化）。
/// `draws`=RNG 抽签流（FUN_6f199400 返值——E-0253 域显式供给；供给不足
/// =保守取尽臂停）。
pub fn dice_roll(dice: i32, sides: i32, draws: &mut dyn Iterator<Item = u64>) -> DiceRoll {
    if dice <= DICE_DIRECT_CAP {
        let mut sum: i64 = 0;
        for _ in 0..dice.max(0) {
            let d = draws.next().unwrap_or(0);
            sum += ((d as u128 * sides as u128) >> 32) as i64;
        }
        DiceRoll::Direct(sum)
    } else {
        DiceRoll::NormalApproxUnclosed { dice, sides }
    }
}

/// 掷算产出。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RollOutcome {
    /// dice≤0：返 0.0f+告警（FUN_6f18ce10(5,"Bogus request to roll 0
    /// dice")）。
    BogusZero,
    /// 正常：`damage = base × (roll(dice,sides) + plus)`；负值归零臂
    /// （与 0.0f 比较取大）由 [`get_damage_amount`] 承载。
    Rolled(f32),
    /// dice>16 正态近似臂未闭（结构化——不猜值）。
    NormalApproxUnclosed { dice: i32, sides: i32 },
}

/// 掷算核（FUN_6f678540：`base × (roll(dice,sides) + plus)`；调用方
/// base=1.0f〔DAT_6fbb81d8 运行期值——显式输入〕）。
pub fn damage_roll(
    dice: i32,
    sides: i32,
    plus: f32,
    base: f32,
    draws: &mut dyn Iterator<Item = u64>,
) -> RollOutcome {
    if dice <= 0 {
        return RollOutcome::BogusZero;
    }
    match dice_roll(dice, sides, draws) {
        DiceRoll::Direct(sum) => RollOutcome::Rolled(base * (sum as f32 + plus)),
        DiceRoll::NormalApproxUnclosed { dice, sides } => {
            RollOutcome::NormalApproxUnclosed { dice, sides }
        }
    }
}

/// 武器槽四参（FUN_6f47b230 实参形：i∈{0,1}）。
#[derive(Debug, Clone, Copy)]
pub struct WeaponRollParams {
    /// dice=`this[0x88+i*4]`。
    pub dice: i32,
    /// sides=`this[0x94+i*4]`。
    pub sides: i32,
    /// plus=`this[0xac+i*4]+this[0xa0+i*4]`（调用方预算和）。
    pub plus: f32,
}

/// 取值包装（FUN_6f47b230：掷算→负值归零（与 0.0f 取大）→`*out`）。
pub fn get_damage_amount(
    params: &WeaponRollParams,
    base: f32,
    draws: &mut dyn Iterator<Item = u64>,
) -> RollOutcome {
    match damage_roll(params.dice, params.sides, params.plus, base, draws) {
        RollOutcome::Rolled(v) => RollOutcome::Rolled(v.max(0.0)),
        other => other,
    }
}

/// 伤害包 flags（执行体：`param_3!=0 → 0x180 : 0x100`）。
pub fn damage_flags(ranged: bool) -> u32 {
    if ranged {
        FLAGS_RANGED
    } else {
        FLAGS_MELEE
    }
}

// ===== 武器槽选择域（E-0257 增补三/四消费，2026-11-23 R27） =====
//
// raw（库内只有伪码、无 asm）：e0257i #1=FUN_6f479450、#0..#5 前缀/公共尾；
// e0257j #0=FUN_6f68aa30、#1/#2=FUN_6f695270/6f6952b0、#3=FUN_6f691240、
// #5=FUN_6f68c7b0；E-0269 e0269h=FUN_6f47c060。oracle 全部从伪码直算——任务档
// `.zcode/plans/battle-r27-attack-consume-20261123.md` 契约 G1..G6。
//
// 红线：thiscall/fastcall 寄存器参（ECX/EDX）被反编译器折叠不可见——一律建模为
// 显式输入，**不推定来源、不假定逐调用点不变**。体未入库的被调（FUN_6f47bfc0/
// FUN_6f39c990/FUN_6f68a650/FUN_6f690dd0）以返值显式供给。

/// 单位类 type id（FUN_6f667470 常量体 `return 0x2b773375`——raw e0258h 批内）。
pub const UNIT_CLASS_TYPE_ID: u32 = 0x2b77_3375;
/// 位掩码归一化体。
pub const FN_MASK_NORMALIZE: u32 = 0x6f68_c7b0;
/// 自目标旗 A（`ECX==4`）。
pub const FN_SELF_FLAG_A: u32 = 0x6f69_5270;
/// 自目标旗 B（`ECX∈{1,2,3,5,6}`）。
pub const FN_SELF_FLAG_B: u32 = 0x6f69_52b0;
/// 武器槽有效体（E-0269 补记六）。
pub const FN_WEAPON_SLOT_VALID: u32 = 0x6f47_c060;
/// 单位类 type id 常量体。
pub const FN_UNIT_CLASS_TYPE_ID: u32 = 0x6f66_7470;
/// 按键配置读体（双旗门 `FUN_6f02a380(0)`——键在 ECX/EDX 不可见）。
pub const FN_KEYED_SETTING_READ: u32 = 0x6f02_a380;
/// 能力链走查体（任一能力 `vt+0x1a0()`≠0——瀑布门 0xcd 臂）。
pub const FN_CHAIN_ANY_VT_1A0: u32 = 0x6f47_0a60;
/// 武器槽启用位基（`[this+0x20] & (0x80000 << slot)`——bit 19/20）。
pub const WEAPON_SLOT_ENABLE_BIT_BASE: u32 = 0x8_0000;
/// 武器槽选择体失败码：自目标旗 A 触发（`local_8 = 0x36`）。
pub const SLOT_SELECT_CODE_FLAG_A: i32 = 0x36;
/// 武器槽选择体失败码：自目标旗 B 触发（`local_8 = 0xbc`）。
pub const SLOT_SELECT_CODE_FLAG_B: i32 = 0xbc;
/// 武器槽选择体失败码：无槽进入评估（兼 local_c/local_8/iVar4 初值）。
pub const SLOT_SELECT_CODE_NO_EVAL: i32 = 0xdd;
/// 瀑布门返回码：`((ECX|EDX)&1)≠0 ∨ (ECX&0x7fe)==0`（无能力位）。
pub const GATE_CODE_NO_ABILITY_BITS: i32 = 0xdd;
/// 瀑布门 param_1 改写值（`param_2≠0 ∧ [param_2+0x60]&1` → param_1=0xf；非返回码）。
pub const GATE_P1_OVERRIDE: i32 = 0x0f;

/// 归一化八段（段掩码 → 段空时补入的默认位）。raw 每项形如
/// `(-(uint)((m&S)!=0) & M) + A`：条件成立时 `M+A≡0 (mod 2^32)` 项消失，否则
/// 贡献默认位 `A`——八项按 (S,M,A) 依次为 (0x3000000,0xff000000,0x1000000)、
/// (0x1f000,0xfffe1000,0x1f000)、(0xc0000000,0x40000000,0xc0000000)、
/// (0xc000000,0xf4000000,0xc000000)、(0x30000000,0xd0000000,0x30000000)、
/// (0x7fe,0xfffffff2,0xe)、(0xc00000,0xff400000,0xc00000)、
/// (0x300000,0xfff00000,0x100000)。
pub const MASK_NORMALIZE_GROUPS: [(u32, u32); 8] = [
    (0x0300_0000, 0x0100_0000),
    (0x0001_f000, 0x0001_f000),
    (0xc000_0000, 0xc000_0000),
    (0x0c00_0000, 0x0c00_0000),
    (0x3000_0000, 0x3000_0000),
    (0x0000_07fe, 0x0000_000e),
    (0x00c0_0000, 0x00c0_0000),
    (0x0030_0000, 0x0010_0000),
];

/// Ghidra 条件选择习语 `(-(uint)(cond) & mask) + add`（cond∈{0,1}；32 位回绕）。
fn sel(cond: bool, mask: u32, add: u32) -> u32 {
    (0u32.wrapping_sub(cond as u32) & mask).wrapping_add(add)
}

/// 位掩码归一化（FUN_6f68c7b0，ECX=掩码）：八段饱和展开——段空则补该段默认位，
/// 末项或入原值。恒有 `n(m) ⊇ m`、`n(n(m)) = n(m)`、八段全非空。
pub fn mask_normalize(mask: u32) -> u32 {
    let mut out = mask;
    for &(segment, default) in MASK_NORMALIZE_GROUPS.iter() {
        if mask & segment == 0 {
            out |= default;
        }
    }
    out
}

/// 攻击条件位组装输入（FUN_6f691240 的对象读面——对象=ECX，来源不可见=显式）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttackBitsInputs {
    /// `vt+0x1c()` 返值（对象 type id；==[`UNIT_CLASS_TYPE_ID`] 走大位串）。
    pub obj_type_id: u32,
    /// `[obj+0x20]` 低字节（bit3 分派 0x100000/0x200000）。
    pub byte_20: u8,
    /// `[obj+0x248]` 类位字（大位串三位段 26-27/28-29/30-31）。
    pub class_bits_248: u32,
    /// `[obj+0x24c]` 整字（大位串原样或入）。
    pub word_24c: u32,
    /// `[obj+0x5c]`（bit8 分派 0x1000000/0x2000000）。
    pub flags_5c: u32,
    /// `[obj+0x33]` 字节（∈`'A'..='Z'` → 0x400000，否则 0x800000）。
    pub first_letter_33: u8,
    /// `vt+0x114()` 返值（小位串原样或入）。
    pub vt_114: u32,
    /// `vt+0x13c()` 返值（≠0 → 0x2000000，否则 0x1000000）。
    pub vt_13c: i32,
}

/// 攻击条件位组装（FUN_6f691240）：对象为单位（`vt+0x1c()==0x2b773375`）→大位串
/// 六段+`[+0x24c]`；否则小位串=段 20-21+`vt+0x114()`+段 24-25。
pub fn attack_bits_assemble(i: &AttackBitsInputs) -> u32 {
    // 段 20-21：`*(byte *)(in_ECX + 8) & 8`。
    let seg_20_21 = if i.byte_20 & 0x8 != 0 {
        0x0020_0000
    } else {
        0x0010_0000
    };
    if i.obj_type_id != UNIT_CLASS_TYPE_ID {
        // 段 24-25：`(-(uint)(vt_13c != 0) & 0x1000000) + 0x1000000`。
        let seg_24_25 = sel(i.vt_13c != 0, 0x100_0000, 0x100_0000);
        return seg_20_21 | i.vt_114 | seg_24_25;
    }
    let c = i.class_bits_248;
    let seg_28_29 = if c & 0x20 != 0 {
        0x2000_0000
    } else {
        0x1000_0000
    };
    let seg_26_27 = if c & 0x8 != 0 {
        0x0800_0000
    } else {
        0x0400_0000
    };
    let seg_30_31 = if c & 0x80 != 0 {
        0x8000_0000
    } else {
        0x4000_0000
    };
    // `*(byte *)((int)in_ECX + 0x33) - 0x41 < 0x1a`。
    let seg_22_23 = if i.first_letter_33.wrapping_sub(0x41) < 0x1a {
        0x0040_0000
    } else {
        0x0080_0000
    };
    let seg_24_25 = sel(i.flags_5c & 0x100 != 0, 0x100_0000, 0x100_0000);
    seg_24_25 | seg_20_21 | i.word_24c | seg_28_29 | seg_26_27 | seg_30_31 | seg_22_23
}

/// 瀑布门输入（FUN_6f68aa30 的寄存器参+栈参+无体被调返值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttackGateInputs {
    /// ECX=攻击允许位掩码（来源不可见=显式；[`attack_bits_assemble`] 为其可见
    /// 产出面之一——低段 0x7fe/0x1f000 的生产方未证）。
    pub mask: u32,
    /// EDX=旗寄存器参（仅 bit0 被读；来源未证）。
    pub flags: u32,
    /// param_1（`-1` 时跳过 FUN_6f68a650 咨询；见 `p2_byte_60_bit0` 改写）。
    pub p1: i32,
    /// param_2 对象句柄（0=null）。
    pub p2: u32,
    /// `*(byte *)(param_2 + 0x60) & 1`（param_2≠0 才读；置位把 param_1 改写为 0xf）。
    pub p2_byte_60_bit0: bool,
    /// FUN_6f68a650(param_2,param_3,param_4) 返值（体未入库=显式；仅 param_1≠-1
    /// 时被读）。
    pub r_68a650: i32,
    /// FUN_6f470a60() 返值（体在库 e0269f——[`ability_chain_any_vt_1a0`]；ECX 绑定
    /// 未证=显式；仅 param_2≠0 时被读）。
    pub r_470a60: i32,
    /// FUN_6f690dd0() 返值（体未入库=显式；所在臂结构性不可达，见 [`attack_gate`]）。
    pub r_690dd0: i32,
}

/// 瀑布门产出（返回码+两无体/走查被调是否被咨询）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttackGateResult {
    /// 返回码（可达字面码集 0/0xdd/0x98/0x5c/0x9c/0x72/0xcd+直通返值）。
    pub code: i32,
    /// FUN_6f68a650 是否被咨询（param_1≠-1 臂）。
    pub consulted_68a650: bool,
    /// FUN_6f470a60 是否被咨询（param_2≠0 臂）。
    pub consulted_470a60: bool,
}

/// 攻击允许位掩码瀑布门（FUN_6f68aa30：ECX=掩码/EDX=旗；逐句转录）。
///
/// **结构负观察（保留勿清）**：归一化 [`mask_normalize`] 末项或入原值 ⇒ `n(m) ⊇ m`
/// ⇒ 下文 `uvar3 = m & n(m)` 恒等于 `m`。故 (a) `uvar3 & 0x7fe == 0` 臂不可达（入口
/// 已保证 `m & 0x7fe != 0`）；(b) 六个「段空」臂内判别位必为 0，各 `sel` 的变体值
/// ——24-25 段 0x74、20-21 段 0x96、26-27 段 0x9b、22-23 段 0x97、28-29 段 0x9d、
/// 30-31 段 0x9e——结构性不可达（基码依次 0x98/0x5c/0x9c/0x72/0x5c/0x5c）。共七臂
/// 死码；转录保留原式不化简。另：`m & 0x1e != 0` 门只包住 26-27/22-23/28-29/
/// 30-31 四段，24-25 与 20-21 两段在其之前检查。
pub fn attack_gate(i: &AttackGateInputs) -> AttackGateResult {
    let m = i.mask;
    let mut out = AttackGateResult {
        code: 0,
        consulted_68a650: false,
        consulted_470a60: false,
    };
    // `param_2 != 0 && *(byte *)(param_2 + 0x60) & 1` → param_1 = 0xf。
    let mut p1 = i.p1;
    if i.p2 != 0 && i.p2_byte_60_bit0 {
        p1 = GATE_P1_OVERRIDE;
    }
    if ((m | i.flags) & 1) != 0 || (m & 0x7fe) == 0 {
        out.code = GATE_CODE_NO_ABILITY_BITS;
        return out;
    }
    let normalized = mask_normalize(m);
    let uvar3 = m & normalized;
    if (uvar3 & 0x7fe) == 0 {
        // 结构性不可达（见函数注）。
        out.code = i.r_690dd0;
        return out;
    }
    if (uvar3 & 0x0300_0000) == 0 {
        out.code = sel(m & 0x0100_0000 != 0, 0xffff_ffdc, 0x98) as i32;
        return out;
    }
    if (uvar3 & 0x0030_0000) == 0 {
        out.code = sel(m & 0x0020_0000 != 0, 0x3a, 0x5c) as i32;
        return out;
    }
    if (m & 0x1e) != 0 {
        if (uvar3 & 0x0c00_0000) == 0 {
            out.code = 0x9c - (m & 0x0800_0000 != 0) as i32;
            return out;
        }
        if p1 != -1 {
            out.consulted_68a650 = true;
            if i.r_68a650 != 0 {
                out.code = i.r_68a650;
                return out;
            }
        }
        if (uvar3 & 0x00c0_0000) == 0 {
            out.code = sel(m & 0x0040_0000 != 0, 0x25, 0x72) as i32;
            return out;
        }
        if i.p2 != 0 {
            out.consulted_470a60 = true;
            if i.r_470a60 != 0 && (normalized & 0x0040_0000) == 0 {
                out.code = 0xcd;
                return out;
            }
        }
        if (uvar3 & 0x3000_0000) == 0 {
            out.code = sel(m & 0x2000_0000 != 0, 0x41, 0x5c) as i32;
            return out;
        }
        if (uvar3 & 0xc000_0000) == 0 {
            out.code = sel(m & 0x8000_0000 != 0, 0x42, 0x5c) as i32;
            return out;
        }
    }
    out.code = 0;
    out
}

/// 自目标旗 A（FUN_6f695270）：`FUN_6f02a380(0)==0 → false`，否则 `ECX == 4`。
/// 键名在寄存器不可见——`setting_nonzero` 为该读体返值≠0 的显式布尔。
pub fn self_flag_a(setting_nonzero: bool, ecx: u32) -> bool {
    setting_nonzero && ecx == 4
}

/// 自目标旗 B（FUN_6f6952b0）：`FUN_6f02a380(0)!=0 && ECX∈{1,2,3,5,6}`。
pub fn self_flag_b(setting_nonzero: bool, ecx: u32) -> bool {
    setting_nonzero && matches!(ecx, 1..=3 | 5 | 6)
}

/// 能力链走查（FUN_6f470a60——raw e0269f 批内）：掩码对 `+0x1dc&+0x1e0 ==
/// 0xffffffff`=链关→0；否则沿 FUN_6f044150 走查，任一能力 `vt+0x1a0()`≠0 → 1。
pub fn ability_chain_any_vt_1a0(chain_closed: bool, vt_1a0_results: &[bool]) -> bool {
    !chain_closed && vt_1a0_results.iter().any(|&hit| hit)
}

/// 武器卡是否属于 {1,0x40,0x80,0x100}（有效体二级门通过集；选择体走查非空支的
/// 跳过集——同一集合）。
fn weapon_card_in_set(card: u32) -> bool {
    matches!(card, 1 | 0x40 | 0x80 | 0x100)
}

/// 逐槽面（CAbilityAttack 武器槽域）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeaponSlotFace {
    /// 武器卡 `[this+0x218+slot*4]`。
    pub card: u32,
    /// 武器类型 `[this+0xdc+slot*4]`。
    pub weapon_type: i32,
    /// FUN_6f47bfc0(slot) 返值（体未入库=显式；`[this+0x228]>0` 才被读）。
    pub inhibit_47bfc0: i32,
    /// FUN_6f39c990(slot) 返值（库内仅元数据=显式；`[this+0x22c]>0` 才被读）。
    pub inhibit_39c990: i32,
}

/// 武器槽有效体（FUN_6f47c060，ECX=能力对象）：①`[this+0x20] & (0x80000<<slot)`
/// ==0 → 无效；②`[this+0x224]>0 ∧ slot!=-1 ∧ 类型==1` 时武器卡须属于
/// {1,0x40,0x80,0x100}；③`[this+0x228]>0 ∧ 47bfc0≠0` → 无效；④`[this+0x22c]>0 ∧
/// 39c990≠0` → 无效；⑤有效。
pub fn weapon_slot_valid(
    slot: i32,
    ability_flags_20: u32,
    count_224: i32,
    count_228: i32,
    count_22c: i32,
    face: &WeaponSlotFace,
) -> bool {
    // `0x80000 << ((byte)param_1 & 0x1f)`。
    let shift = slot as u32 & 0x1f;
    if ability_flags_20 & WEAPON_SLOT_ENABLE_BIT_BASE.wrapping_shl(shift) == 0 {
        return false;
    }
    if count_224 > 0 && slot != -1 && face.weapon_type == 1 && !weapon_card_in_set(face.card) {
        return false;
    }
    if count_228 > 0 && face.inhibit_47bfc0 != 0 {
        return false;
    }
    if count_22c > 0 && face.inhibit_39c990 != 0 {
        return false;
    }
    true
}

/// 自目标旗输入。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SelfFlagInputs {
    /// `FUN_6f02a380(0) != 0`（键在寄存器不可见=显式；两旗各自供给）。
    pub setting_nonzero: bool,
    /// 旗体 ECX 实参，逐槽（寄存器参不可见——不假定与槽无关）。
    pub ecx: [u32; 2],
}

/// 武器槽选择体的门调用点（FUN_6f68aa30 在 FUN_6f479450 内的两类调用站）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponGateSite {
    /// 逐槽评估臂（`LAB_6f479529`；每评估一槽一次）。
    SlotEval { slot: u32 },
    /// 槽尽复查臂（评估计数≠1 且双旗未触发时再调一次）。
    Final,
}

/// 武器槽选择体可观察调用序（journal 面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponSlotOp {
    /// 入口无条件调用位组装体 FUN_6f691240（返值去向=寄存器流不可见）。
    BitsAssembled,
    /// 武器槽有效体 FUN_6f47c060(slot)。
    SlotValid { slot: u32, valid: bool },
    /// 归一化体 FUN_6f68c7b0（每次门调用之前；ECX/返值去向不可见）。
    Normalize,
    /// 瀑布门 FUN_6f68aa30(0xffffffff,0,0,0xffffffff)。
    Gate { site: WeaponGateSite, code: i32 },
    /// 自目标旗 A FUN_6f695270（仅 bVar2 置位且门过后被调）。
    SelfFlagA { slot: u32, tripped: bool },
    /// 自目标旗 B FUN_6f6952b0（仅 bVar3 置位且旗 A 未触发时被调）。
    SelfFlagB { slot: u32, tripped: bool },
}

/// 武器槽选择产出（FUN_6f479450 返回值+`*param_2` 出参）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponSlotSelectOutcome {
    /// 选中：返 0，`*param_2 = slot`。
    Selected { slot: u32 },
    /// 未选中：返失败码，`*param_2 = 0xffffffff`；`evaluated`=进入门评估的槽数
    /// （local_10）。失败码族 0xdd/0x36/0xbc+门体返码。
    Failed { code: i32, evaluated: i32 },
}

/// 武器槽选择报告。
#[derive(Debug, Clone, PartialEq)]
pub struct WeaponSlotSelectReport {
    pub outcome: WeaponSlotSelectOutcome,
    pub ops: Vec<WeaponSlotOp>,
}

/// 武器槽选择输入（FUN_6f479450）。
pub struct WeaponSlotSelectInputs<'a> {
    /// `[this+0x20]`（槽启用位 `0x80000<<slot` 在 bit 19/20）。
    pub ability_flags_20: u32,
    /// `[this+0x224]`。
    pub count_224: i32,
    /// `[this+0x228]`。
    pub count_228: i32,
    /// `[this+0x22c]`。
    pub count_22c: i32,
    /// 两武器槽（下标=槽号）。
    pub slots: [WeaponSlotFace; 2],
    /// local_18：`[this+0x2c0]&[this+0x2bc]≠0xffffffff` 时走查体 FUN_6f044150 首元素
    /// 非空（走查体 ECX 参不可见=显式布尔）。
    pub walker_first_nonnull: bool,
    /// TFT 版本门 `DAT_6fb592f0 != 0`（运行期值=显式）。
    pub tft_version_gate: bool,
    /// 目标 `vt+0x1c()` 返值（TFT 门开后才读）。
    pub target_type_id: u32,
    /// `[param_1+0x15c]`（有符号；`>0` → bVar2）。
    pub target_15c: i32,
    /// `[param_1+0x158]`（有符号；`>0` → bVar3）。
    pub target_158: i32,
    /// 自目标旗 A（驱动 0x36）。
    pub flag_a: SelfFlagInputs,
    /// 自目标旗 B（驱动 0xbc）。
    pub flag_b: SelfFlagInputs,
    /// 瀑布门逐调用点返回码（实参恒 `(0xffffffff,0,0,0xffffffff)`；ECX/EDX 来源
    /// 不可见——宿主以 [`attack_gate`] 按自家供给的位掩码/旗求值，不假定调用间
    /// 不变）。
    pub gate: &'a mut dyn FnMut(WeaponGateSite) -> i32,
}

/// 武器槽选择体（FUN_6f479450；到期发射体中游——逐句转录）。
///
/// 序：入口位组装（返值不可见）→TFT 门∧目标为单位→`bVar2=[+0x15c]>0`、
/// `bVar3=[+0x158]>0`→两槽循环：槽有效 ∧〔走查空→评估｜走查非空∧类型∈2..8：
/// 卡∉{1,0x40,0x80,0x100}→评估，否则跳过｜其余跳过〕→评估（卡≠1）：计数++、
/// 归一化、门；门=0→`bVar2∧旗A`→0x36，否则 `!bVar3∨旗B==0`→`{slot,0}` 选中，
/// 否则 0xbc；门≠0→`best=min(携带码,门码)`→槽尽：`*out=0xffffffff`；
/// `local_8==0xdd`→取携带码，计数≠1：计数==0→0xdd，否则再调门一次≠0 则覆写。
pub fn weapon_slot_select(inputs: WeaponSlotSelectInputs<'_>) -> WeaponSlotSelectReport {
    let mut ops = vec![WeaponSlotOp::BitsAssembled];
    // local_10 / local_c / local_8。
    let mut evaluated: i32 = 0;
    let mut best: i32 = SLOT_SELECT_CODE_NO_EVAL;
    let mut result_code: i32 = SLOT_SELECT_CODE_NO_EVAL;
    // TFT 版本门 → 自目标双旗基（bVar2 / bVar3）。
    let (mut flag_a_base, mut flag_b_base) = (false, false);
    if inputs.tft_version_gate && inputs.target_type_id == UNIT_CLASS_TYPE_ID {
        flag_a_base = inputs.target_15c > 0;
        flag_b_base = inputs.target_158 > 0;
    }
    // iVar4：上一轮携带码。
    let mut carried: i32 = SLOT_SELECT_CODE_NO_EVAL;
    let mut slot: u32 = 0;
    loop {
        let face = &inputs.slots[slot as usize];
        let valid = weapon_slot_valid(
            slot as i32,
            inputs.ability_flags_20,
            inputs.count_224,
            inputs.count_228,
            inputs.count_22c,
            face,
        );
        ops.push(WeaponSlotOp::SlotValid { slot, valid });
        // iVar5。
        let mut cur = carried;
        let mut evaluate = false;
        if valid {
            if !inputs.walker_first_nonnull {
                evaluate = true;
            } else if (face.weapon_type as u32).wrapping_sub(2) < 7 {
                // 走查非空 ∧ 类型∈2..8：卡∈{1,0x80}→跳过；卡∈{0x40,0x100}→跳过；
                // 其余→评估。
                evaluate = !weapon_card_in_set(face.card);
            }
        }
        if evaluate && face.card != 1 {
            evaluated = evaluated.wrapping_add(1);
            ops.push(WeaponSlotOp::Normalize);
            let site = WeaponGateSite::SlotEval { slot };
            let code = (inputs.gate)(site);
            ops.push(WeaponSlotOp::Gate { site, code });
            if code == 0 {
                cur = best;
                let idx = slot as usize;
                let trip_a = flag_a_base
                    && self_flag_a(inputs.flag_a.setting_nonzero, inputs.flag_a.ecx[idx]);
                if flag_a_base {
                    ops.push(WeaponSlotOp::SelfFlagA {
                        slot,
                        tripped: trip_a,
                    });
                }
                if trip_a {
                    result_code = SLOT_SELECT_CODE_FLAG_A;
                } else {
                    let trip_b = flag_b_base
                        && self_flag_b(inputs.flag_b.setting_nonzero, inputs.flag_b.ecx[idx]);
                    if flag_b_base {
                        ops.push(WeaponSlotOp::SelfFlagB {
                            slot,
                            tripped: trip_b,
                        });
                    }
                    if !trip_b {
                        return WeaponSlotSelectReport {
                            outcome: WeaponSlotSelectOutcome::Selected { slot },
                            ops,
                        };
                    }
                    result_code = SLOT_SELECT_CODE_FLAG_B;
                }
            } else {
                best = code;
                if carried < code {
                    cur = carried;
                    best = carried;
                } else {
                    cur = code;
                }
            }
        }
        carried = cur;
        slot += 1;
        if slot > 1 {
            if result_code == 0xdd {
                result_code = carried;
                if evaluated != 1 {
                    if evaluated == 0 {
                        return WeaponSlotSelectReport {
                            outcome: WeaponSlotSelectOutcome::Failed {
                                code: SLOT_SELECT_CODE_NO_EVAL,
                                evaluated,
                            },
                            ops,
                        };
                    }
                    let code = (inputs.gate)(WeaponGateSite::Final);
                    ops.push(WeaponSlotOp::Gate {
                        site: WeaponGateSite::Final,
                        code,
                    });
                    if code != 0 {
                        result_code = code;
                    }
                }
            }
            return WeaponSlotSelectReport {
                outcome: WeaponSlotSelectOutcome::Failed {
                    code: result_code,
                    evaluated,
                },
                ops,
            };
        }
    }
}

// ===== 闪避与 miss（事实F） =====

/// 一条闪避能力读数（能力链成员——`vt+0x158` 写回率值+`vt+0x164`
/// EvadeAttack 判定的调用方供给面）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EvasionAbility {
    /// `vt+0x158` 写回率值（CAbilityEvasion 双门后值：`[0xf]<1` 或
    /// 队空谓词假 → 0.0f）。
    pub rate: f32,
    /// `vt+0x164` EvadeAttack 结果（None=该能力无实装=不参选）。
    pub evade_attack: Option<bool>,
}

/// 闪避总站（FUN_6f46f3a0：能力链 best-rate 遍历→bestAb 的
/// EvadeAttack≠0→返 1）。
pub fn evasion_check(abilities: &[EvasionAbility]) -> bool {
    let mut best: Option<(f32, bool)> = None;
    for ab in abilities {
        // best<rate 更新（asm `if (best < rate)`）。
        let better = match best {
            None => ab.rate > f32::NEG_INFINITY,
            Some((b, _)) => b < ab.rate,
        };
        if better {
            best = Some((ab.rate, ab.evade_attack.unwrap_or(false)));
        }
    }
    matches!(best, Some((_, true)))
}

/// miss 三源序（FUN_6f6b7160：①闪避总站→②第二判定〔FUN_6f46ef50 体
/// 未取=沿留③——显式输入〕→③ChanceToMiss 随机门+高低地比对〔双方
/// 地形高显式输入；`h1<h2` 高地攻击低地不利形〕）。任一命中=true。
pub fn missed(
    evasion_hit: bool,
    second_check_hit: bool,
    chance_to_miss_draw_ge: bool,
    attacker_height: f32,
    defender_height: f32,
) -> bool {
    if evasion_hit || second_check_hit {
        return true;
    }
    // 源③：随机门（FUN_6f675f70 随机值对 ChanceToMiss 常量的比较=
    // 调用方供给布尔）∧高低地比对 h1<h2。
    chance_to_miss_draw_ge && attacker_height < defender_height
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draws(v: u64) -> impl Iterator<Item = u64> {
        std::iter::repeat(v)
    }

    #[test]
    fn dice_roll_direct_and_bounds() {
        // draw=0xFFFFFFFF（≈1.0）：每骰=(0xFFFFFFFF×sides)>>32=sides−1
        // （sides 2^32 边界内）——3d2 恒 3（=3×(2−1)）。
        let mut d = draws(0xFFFF_FFFF);
        assert_eq!(dice_roll(3, 2, &mut d), DiceRoll::Direct(3));
        // draw=0：恒 0。
        let mut z = draws(0);
        assert_eq!(dice_roll(3, 6, &mut z), DiceRoll::Direct(0));
        // 值域：V2 [0, dice*(sides-1)]。
        let mut half = draws(0x8000_0000);
        let r = dice_roll(2, 10, &mut half);
        assert!(matches!(r, DiceRoll::Direct(v) if (0..=2 * 9).contains(&v)));
        // >16：结构化臂。
        let mut d17 = draws(0);
        assert_eq!(
            dice_roll(17, 6, &mut d17),
            DiceRoll::NormalApproxUnclosed { dice: 17, sides: 6 }
        );
    }

    #[test]
    fn damage_roll_formula_and_bogus() {
        // base×(roll+plus)：roll=5、plus=2、base=1 → 7。
        let mut d = std::iter::once(0x8000_0000_0000_0000u64 >> 32).chain(draws(0));
        // 供 1 骰：draw 高 32=0x80000000 → 1d6=(0x80000000×6)>>32=3。
        let mut one = draws(0x8000_0000_0000_0000u64 >> 32 | 0);
        let _ = &mut one;
        let mut dd = std::iter::repeat(0x8000_0000);
        let r = damage_roll(1, 6, 2.0, 1.0, &mut dd);
        assert!(
            matches!(r, RollOutcome::Rolled(v) if (v - 5.0).abs() < 1e-3),
            "{r:?}"
        );
        // dice≤0：BogusZero。
        let mut z = draws(0);
        assert_eq!(damage_roll(0, 6, 1.0, 1.0, &mut z), RollOutcome::BogusZero);
        let _ = &mut d;
    }

    #[test]
    fn get_damage_amount_clamps_negative() {
        // roll=0+plus=−5 → 负值归零。
        let mut z = draws(0);
        let r = get_damage_amount(
            &WeaponRollParams {
                dice: 1,
                sides: 6,
                plus: -5.0,
            },
            1.0,
            &mut z,
        );
        assert_eq!(r, RollOutcome::Rolled(0.0));
        // flags 两态。
        assert_eq!(damage_flags(false), 0x100);
        assert_eq!(damage_flags(true), 0x180);
    }

    #[test]
    fn evasion_best_rate_and_gate() {
        // 链空=不闪避。
        assert!(!evasion_check(&[]));
        // best-rate 更新：rate 0.3（gate false）>rate 0.1（gate true）——
        // bestAb=0.3 者 → EvadeAttack false=不闪避。
        let abs = [
            EvasionAbility {
                rate: 0.1,
                evade_attack: Some(true),
            },
            EvasionAbility {
                rate: 0.3,
                evade_attack: Some(false),
            },
        ];
        assert!(!evasion_check(&abs), "best-rate 能力 gate 败");
        // 顺序反转同判（best 与序无关）。
        let rev: Vec<_> = abs.iter().rev().copied().collect();
        assert!(!evasion_check(&rev));
        // 双门零率能力（V5 锚：`[0xf]<1`/队空→率 0.0 永不闪避）不参选。
        let gated = [
            EvasionAbility {
                rate: 0.0,
                evade_attack: Some(true),
            },
            EvasionAbility {
                rate: 0.2,
                evade_attack: Some(true),
            },
        ];
        assert!(evasion_check(&gated), "best=0.2 者 gate 过");
    }

    #[test]
    fn missed_three_sources() {
        // ①闪避命中即 true。
        assert!(missed(true, false, false, 10.0, 10.0));
        // ②第二判定。
        assert!(missed(false, true, false, 10.0, 10.0));
        // ③随机门+高低地：门开且 h1<h2。
        assert!(missed(false, false, true, 5.0, 9.0));
        assert!(!missed(false, false, true, 9.0, 5.0), "高地攻低地不 miss");
        assert!(!missed(false, false, false, 5.0, 9.0), "随机门关");
        // 全败=false。
        assert!(!missed(false, false, false, 10.0, 10.0));
    }

    #[test]
    fn seven_slot_contract_pinned() {
        // V1：三同体+四覆写（攻击≠移动）。
        assert_eq!(seven_slots::ORDER_ID_GETTER, 0x6f3f_68c0);
        assert_ne!(seven_slots::ATTACK_POINT_PUSH, 0x6f5e_2f00);
        assert_ne!(seven_slots::ATTACK_IMMEDIATE_PUSH, 0x6f5e_2f80);
        assert_ne!(seven_slots::ATTACK_POINT_SET, 0x6f5d_e360);
        assert_ne!(seven_slots::ATTACK_IMMEDIATE_SET, 0x6f5d_e320);
        assert_eq!(VT_CABILITY_ATTACK, 0x6f9a_ddbc);
    }
}
