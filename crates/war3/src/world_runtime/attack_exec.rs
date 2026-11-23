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
//! （CAbility 基类三同体四覆写）×攻击允许门（E-0257 增补四：
//! 位组装 [`assemble_attack_bits`] FUN_6f691240+归一化
//! [`normalize_attack_mask`] FUN_6f68c7b0+瀑布门 [`attack_gate_waterfall`]
//! FUN_6f68aa30+自目标双旗 [`self_target_flag_a4`]/[`self_target_flag_12356`]
//! ——武器槽选择体 FUN_6f479450 中游门族，槽选择全式行为=沿留）。
//!
//! 复用面（不重证）：护甲减伤公式/负护甲表/DamageBonus 乘法表=
//! [`super::receive_damage`]（E-0240 消费侧同 asm）；RNG 核
//! FUN_6f199400=E-0253 域——抽签值=调用方显式供给（V2 他机输入）。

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

// ===== 攻击允许门（E-0257 增补四：位组装 FUN_6f691240+归一化 =====
// ===== FUN_6f68c7b0+瀑布门 FUN_6f68aa30+自目标双旗；2026-11-23 消费刀） =====

/// 位掩码归一化体（FUN_6f68c7b0——瀑布门中游 callee；thiscall ECX=位串）。
pub const FN_MASK_NORMALIZE: u32 = 0x6f68_c7b0;
/// 自目标双旗判定体①（FUN_6f695270——槽选择 0x36 码驱动；
/// receive_damage 侧同体以布尔显式供给消费〔E-0240 域〕不重写）。
pub const FN_SELF_FLAG_A4: u32 = 0x6f69_5270;
/// 自目标双旗判定体②（FUN_6f6952b0——槽选择 0xbc 码驱动）。
pub const FN_SELF_FLAG_12356: u32 = 0x6f69_52b0;
/// 双旗体公共前置查询（FUN_6f02a380(0)——体未取，非零态=显式供给）。
pub const FN_FLAG_PREQUERY: u32 = 0x6f02_a380;

/// 瀑布门尾体三件（体未取证——返回值经 [`AttackGateInputs`] 显式输入承载）。
pub mod gate_tails {
    /// 下一门（归一交后 0x7fe 段空臂——结构不可达注记见
    /// [`super::attack_gate_waterfall`]）。
    pub const FN_NEXT_690DD0: u32 = 0x6f69_0dd0;
    /// 子门（param_1≠-1 时咨询；实参=param_2 目标+param_3/param_4 转发）。
    pub const FN_SUB_68A650: u32 = 0x6f68_a650;
    /// 资源门（目标在场时咨询；非零∧归一化位 0x400000 空→0xcd）。
    pub const FN_RES_470A60: u32 = 0x6f47_0a60;
}

/// 位掩码归一化体（FUN_6f68c7b0 逐句——八段「段空→补默认位形」饱和展开）。
///
/// raw 八项 select 惯用式 `(-(段非空) & m) + b`，m=−b（mod 2^32）⇒
/// **段非空贡献 m+b=0（2^32 截断）、段空贡献 b**；末项 `|原值`。
pub fn normalize_attack_mask(mask: u32) -> u32 {
    let mut out = mask;
    // (段, 段空补位) 序=raw 项序；m 值入注记备勘。
    if mask & 0x0300_0000 == 0 {
        out |= 0x0100_0000; // m=0xff000000
    }
    if mask & 0x0001_f000 == 0 {
        out |= 0x0001_f000; // m=0xfffe1000
    }
    if mask & 0xc000_0000 == 0 {
        out |= 0xc000_0000; // m=0x40000000
    }
    if mask & 0x0c00_0000 == 0 {
        out |= 0x0c00_0000; // m=0xf4000000
    }
    if mask & 0x3000_0000 == 0 {
        out |= 0x3000_0000; // m=0xd0000000
    }
    if mask & 0x0000_07fe == 0 {
        out |= 0x0000_000e; // m=0xfffffff2
    }
    if mask & 0x00c0_0000 == 0 {
        out |= 0x00c0_0000; // m=0xff400000
    }
    if mask & 0x0030_0000 == 0 {
        out |= 0x0010_0000; // m=0xfff00000
    }
    out
}

/// 攻击条件位组装体输入（FUN_6f691240 实参域；this=CAbilityAttack——
/// 虚槽读值与 this 域值=宿主显式供给）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AttackBitsInputs {
    /// vt+0x1c() 返回（目标域查询——与自域常量比较定分支）。
    pub domain_query: i32,
    /// FUN_6f667470() 返回（自目标域常量——运行期值显式供给）。
    pub self_domain_constant: i32,
    /// [this+8] 字节（bit3→0x200000/否则 0x100000——两支共用）。
    pub byte_08: u8,
    /// [this+0x248] dword（三位段旗源 0x20/0x8/0x80）。
    pub dword_248: u32,
    /// [this+0x33] 字节（'A'..'Z' 域检测）。
    pub byte_33: u8,
    /// [this+0x5c] dword（bit8=0x100→0x1000000 族）。
    pub dword_5c: u32,
    /// [this+0x24c] dword（自目标支原样 OR）。
    pub dword_24c: u32,
    /// vt+0x114() 返回（非自目标支原样 OR）。
    pub vt_114_value: u32,
    /// vt+0x13c() 返回（非自目标支非零检测→0x1000000 族）。
    pub vt_13c_value: i32,
}

/// 攻击条件位组装体（FUN_6f691240 逐句——自目标大位串/非自目标小位串）。
pub fn assemble_attack_bits(inputs: &AttackBitsInputs) -> u32 {
    // [this+8]&8（两支共用）。
    let bits_08 = if inputs.byte_08 & 8 != 0 {
        0x0020_0000
    } else {
        0x0010_0000
    };
    if inputs.domain_query == inputs.self_domain_constant {
        // 自目标支：[this+0x248] 三位段。
        let seg = inputs.dword_248;
        let t_0x20 = if seg & 0x20 != 0 {
            0x2000_0000
        } else {
            0x1000_0000
        };
        let t_08 = if seg & 8 != 0 {
            0x0800_0000
        } else {
            0x0400_0000
        };
        let t_80 = if seg & 0x80 != 0 {
            0x8000_0000
        } else {
            0x4000_0000
        };
        // [this+0x33]∈'A'..'Z'（无符号域检——raw 有符号渲染按摘要 A..Z 判读）。
        let az = if (0x41..=0x5A).contains(&inputs.byte_33) {
            0x0040_0000
        } else {
            0x0080_0000
        };
        // [this+0x5c]&0x100→真值 0x2000000/否则 0x1000000（select 惯用式
        // m=0x1000000/b=0x1000000——摘要漏 0x2000000 变体，勘正②）。
        let m_5c = if inputs.dword_5c & 0x100 != 0 {
            0x0200_0000
        } else {
            0x0100_0000
        };
        m_5c | bits_08 | inputs.dword_24c | t_0x20 | t_08 | t_80 | az
    } else {
        // 非自目标支：vt+0x114 原样 OR+vt+0x13c 非零→真值 0x2000000
        // （同形 select——勘正③）。
        let m_13c = if inputs.vt_13c_value != 0 {
            0x0200_0000
        } else {
            0x0100_0000
        };
        bits_08 | inputs.vt_114_value | m_13c
    }
}

/// 瀑布门目标面（param_2——[+0x60]&1 覆写门；句柄域不参判）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AttackGateTarget {
    /// [target+0x60] 字节 bit0（置→param_1 覆写 0xf）。
    pub byte60_bit0: bool,
}

/// 攻击允许位掩码瀑布门输入（FUN_6f68aa30——ECX/EDX 寄存器参+param_1..4
/// 栈参；尾体三件体未取=返回值显式供给）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AttackGateInputs {
    /// ECX=位组装产物（FUN_6f691240 返回——寄存器参，Ghidra cdecl 渲染
    /// 不可见=E-0251 方学说）。
    pub mask: u32,
    /// EDX=旗（调用站来源未证——bit0 参与头门）。
    pub flag_edx: u32,
    /// param_1 目标族（-1=无族；目标旗覆写后=0xf——子门咨询门）。
    pub family: i32,
    /// param_2 目标（None=空——0xf 覆写门+子门转发+0xcd 前置）。
    pub target: Option<AttackGateTarget>,
    /// param_3/param_4（子门 FUN_6f68a650 转发实参——不透明承载）。
    pub subgate_p3: u32,
    pub subgate_p4: u32,
    /// FUN_6f690dd0 返回值（下一门——结构不可达注记见函数文档）。
    pub next_gate_6f690dd0: i32,
    /// FUN_6f68a650 返回值（子门——family≠-1 时被咨询，非零即返）。
    pub subgate_6f68a650: i32,
    /// FUN_6f470a60 返回值（资源门——目标在场时被咨询）。
    pub res_gate_6f470a60: i32,
}

/// 攻击允许位掩码瀑布门（FUN_6f68aa30 逐句；返回 0=允许）。
///
/// 头门：目标旗→family 覆写 0xf；(ECX|EDX)&1≠0 或 ECX&0x7fe==0→0xdd。
/// 中游：`uVar3 = ECX ∧ 归一化`——归一化末项 `|原值` ⇒ **uVar3≡ECX 恒等**
/// ⇒ 尾体 6f690dd0 臂与全部七个位段的变体值（0x74/0x96/0x9b/0x97/0x9d/
/// 0x9e——变体判定位皆属其位段〔段 0x3000000=bits 24,25 含判定位
/// 0x1000000=bit24〕）结构不可达，逐句保留（0x74=raw `(-c&0xffffffdc)
/// +0x98`=−36+152=116——勘正①）；可达返回族=0/0xdd/0x98/0x5c/0x9c/
/// 0x72/0xcd/子门值。位段序：0x3000000→0x300000→(ECX&0x1e 内进：
/// 0xc000000→子门→0xc00000→0xcd→0x30000000→0xc0000000)→0。
pub fn attack_gate_waterfall(inputs: &AttackGateInputs) -> i32 {
    let mut family = inputs.family;
    let mask = inputs.mask;
    // [param_2+0x60]&1 → param_1=0xf。
    if let Some(t) = inputs.target {
        if t.byte60_bit0 {
            family = 0xf;
        }
    }
    // 头门（0xdd=无攻击能力位）。
    if ((mask | inputs.flag_edx) & 1) != 0 || (mask & 0x7fe) == 0 {
        return 0xdd;
    }
    let normalized = normalize_attack_mask(mask);
    let u_var3 = mask & normalized;
    // 下一门臂（结构不可达：头门已滤 0x7fe 空 ∧ uVar3≡mask）。
    if (u_var3 & 0x7fe) == 0 {
        return inputs.next_gate_6f690dd0;
    }
    // 位段一（0x3000000）。
    if (u_var3 & 0x0300_0000) == 0 {
        return if (mask & 0x0100_0000) != 0 {
            0x74
        } else {
            0x98
        };
    }
    // 位段二（0x300000）。
    if (u_var3 & 0x0030_0000) == 0 {
        return if (mask & 0x0020_0000) != 0 {
            0x96
        } else {
            0x5c
        };
    }
    if (mask & 0x1e) != 0 {
        // 位段三（0xc000000）。
        if (u_var3 & 0x0c00_0000) == 0 {
            return if (mask & 0x0800_0000) != 0 {
                0x9b
            } else {
                0x9c
            };
        }
        // 子门（family≠-1——0xf 覆写后亦≠-1；非零即返）。
        if family != -1 {
            let v = inputs.subgate_6f68a650;
            if v != 0 {
                return v;
            }
        }
        // 位段四（0xc00000）。
        if (u_var3 & 0x00c0_0000) == 0 {
            return if (mask & 0x0040_0000) != 0 {
                0x97
            } else {
                0x72
            };
        }
        // 资源门 0xcd（判据=归一化〔非 uVar3〕位 0x400000 空）。
        if inputs.target.is_some()
            && inputs.res_gate_6f470a60 != 0
            && (normalized & 0x0040_0000) == 0
        {
            return 0xcd;
        }
        // 位段六（0x30000000）。
        if (u_var3 & 0x3000_0000) == 0 {
            return if (mask & 0x2000_0000) != 0 {
                0x9d
            } else {
                0x5c
            };
        }
        // 位段七（0xc0000000）。
        if (u_var3 & 0xc000_0000) == 0 {
            return if (mask & 0x8000_0000) != 0 {
                0x9e
            } else {
                0x5c
            };
        }
    }
    0
}

/// 自目标双旗判定体①（FUN_6f695270 逐句：前置查询非零∧ECX==4）。
pub fn self_target_flag_a4(prequery_nonzero: bool, ecx: u32) -> bool {
    prequery_nonzero && ecx == 4
}

/// 自目标双旗判定体②（FUN_6f6952b0 逐句：前置查询非零∧ECX∈{1,2,3,5,6}）。
pub fn self_target_flag_12356(prequery_nonzero: bool, ecx: u32) -> bool {
    prequery_nonzero && matches!(ecx, 1 | 2 | 3 | 5 | 6)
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
