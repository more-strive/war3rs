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
//!   `Misc::EtherealHealBonus`（400×1.66＝664）；`kind=-1` 伤害 `DataA/2`（200）并带
//!   `0x2000`（＝dt 位掩码位 13，见文末消费勘正 2）；
//! - **逐级参数**（V37/V38）：`AbilityDataLevel` 步长 `0x68`，越界等级读 0。
//!
//! **U-S20 首批消费（2026-12-17，DOTA-SPECEFF-W）**：
//! - **目标类判定** `0x6f5c5210(ecx=表, edx=施法者, target)`：三位下标
//!   `(enemy<<2)|(ally<<1)|undead`（V32/V33 八组合枚举序，[`target_kind`]；undead＝
//!   `CUnit+0x248` 分类位和的 `0x2` 位，E-0340 增补二词位表）；
//! - **神圣之光体** `0x6f5b9fc0`（V34–V36，[`holy_bolt_apply`]）：`+1` 治疗 `DataA`（目标
//!   虚无 `[+0x158]>0` 乘 `Misc::EtherealHealBonus`）、`-1` 伤害 `DataA/2.0f`——**伤害支
//!   不读亡灵位**（`kind` 已含）；
//! - 子模块 [`aoe_scan`]（扫圆核 `0x6f56a7f0`＋逐目标回调 `0x6f573b10`）与
//!   [`missile_hit`]（雷击弹体命中/终局处理 `0x6f56b690`）＝E-0169 增补九/十全转录的
//!   三个共享核（转录级，零执行向量）。
//! - **U-S20 续批消费（2026-12-17，DOTA-SPECEFF3-W）**：子模块 [`terrain_sample`]（地形高度
//!   采样器 `0x6f634b40`＝Q3 表 `AEbl` 行所引核，E-0264 增补十三⑦体级登记；幻术位门复用
//!   `motion_cluster::flush_div32` 单源，转录级零执行向量）。其余未落类在库只有槽址钉与
//!   注记串（零体级转录、零执行向量），逐类闭合状态与证据缺口见
//!   `.zcode/plans/dota-speceff3-w-20261217.md`。
//!
//! **消费勘正（登记于 `docs/evidence/e0310.md` 消费注记三，取证原文不翻）**：
//! 1. 旧 [`holy_bolt_apply`] 的「非亡灵全额、无旗」支无证据且与 V36 相抵——V36 真字节
//!    （`kind=-1`、目标 `+0x248=0` 非亡灵、非虚无）产 `DataA/2=200.0` 与构造器第 2 栈参
//!    `0x2000`，体内无亡灵分岔；
//! 2. E-0310 增补三记作「旗标 `0x2000`/`0x40000`」者＝`0x6f685690` 构造器**第 2 栈参
//!    dt 位掩码**（E-0240 班B 九域：`+0x14` dt 位掩码＝param_2；探针钩子读位 `a+4`），
//!    即位 13／位 18，不属 flags 域；[`EffectOp::Damage`] 字段随之更名 `dt_bitmask`。
//!
//! **U-S20 第六批消费（2026-12-17，DOTA-SPECEFF6-W）**：子模块 [`effect_body`]（E-0310
//! 增补六消费＝AUdc 死亡缠绕体 `0x6f5b74b0` 三支有符号量＋固定 dt `0x40000`、AUfn 霜冻
//! 新星体 `0x6f56da80` 谓词计数门→AOE 扫圆核间接调→构造器第 2 参＝`vt+0x42c` 返值
//! `0x200`、AHtc/AOws 共用体 `0x6f56e410` 大栈参 `0x6f770120` 形、AHtb/ANfb 发射体
//! `0x6f56e3f0`＋薄壳对＋弹道核关键站点形·勘正候选四裁定发射方向单向）与 [`flag_getters`]
//! （E-0310 增补八消费＝`vt+0x42c` 逐类取值器微体群七体＋Ablo 36B 特例（bit20 门＋事件
//! 订阅 `0xd01c2`）、槽值表 16 类、`vt+0x430` 挂 Buff 三体四形槽位矩阵）。转录级、零执行
//! 向量；余量（弹道核全转录、增补五 Renew 族/CL-HW 枚举形/ItemGiveGold/Exhume/FL-MB
//! 生命周期槽、增补七 12 体、执行向量）见 `e0310.md` 增补末节沿留。
//!
//! **消费勘正（增补六/八真字节，登记于 `docs/evidence/e0310.md` 勘正候选⑤）**：
//! 旧代表表 `AUfn` 行「单体 DataB 伤害(0x40)」的 `0x40`＝`vt+0x42c` 调用的旗参
//! （`push 0x40`），微体 `mov eax,0x200; ret` 不读栈参＝**被忽略**；构造器 `0x6f685690`
//! 第 2 参（dt 位掩码）＝`vt+0x42c` 返值 `0x200`。`AUdc` 行「-1 DataA/2」的真承载＝
//! `DataA / BSS 0x6fbb81dc` 除法（除数运行期常量非固定 2.0f）。
//!
//! **U-S20 第七批消费（2026-12-17，DOTA-SPECEFF6-W 续棒）**：子模块 [`class_effects`]
//! （E-0310 增补七消费＝AOcl 连锁闪电体 `0x6f4ac2e0` 跳数清零＋系数初始化＋双谓词
//! bit19/`[+0xec]` bit20 门＋跳链核双站单走、AEbl 闪烁体 `0x6f4abe80` 目标点地形高采样
//! （[`terrain_sample`] join）→owner `vt+0x180` 十参瞬移→bit23 置/清→双刷新体、AHwe/
//! AOsf 召唤双体（`vt+0x3e8` 单位类型→`Dur+[+0x9c]` 软加→召唤数截断→ucomiss 等值
//! 惯式动画 0x502/2→`vt+0x3e4` 限时挂接·能力侧挂接核 0x6f419c90/0x6f417f20 差一位
//! 对拍）＋'BOsf' 取值器（勘正候选②消费：清除语义在调用侧 `0x6f02f230`）、Ablo 嗜血体
//! `0x6f4ac020`＋通用 GetOrAdd 施加原语 `0x6f49c530`（勘正候选③消费＝语义泛化·既有
//! `vt+0x358` 缺第 2 栈参/新造 `vt+0x35c` 全传参差）、Aply 政变体 `0x6f612f50`（bit30
//! 幻象门→`vt+0x124(0.0f)` 瞬杀/`vt+0x43c` 变形四参））。转录级、零执行向量；直线波核
//! `0x6f4efba0`（1060B）与跳链核 `0x6f4c4d00`（659B）全转录留取证侧。
//!
//! **U-S20 第八批消费（2026-12-17，DOTA-SPECEFF8-W）**：[`class_effects`] 续段＝增补七
//! 沿留四体全转录承载——AOsh/AUcs 直线波核 `0x6f4efba0`（五列取值序 DataC→Area→
//! DataB→DataA→DataD〔DataD=`0x6f3f7530` 三列取值体族第四列首站〕＋`[+0x4c]` 旗字
//! 变换 `&0xffff0fff|0x10000` 复用写回 a1 槽＋双 `comiss/cmovbe` 选择链〔转录级选择
//! 语义〕＋栈对象 vtable `0x6f952f7c` join＋`vt+0x42c` getter 12 栈参（a1=&origin·
//! a2=&mins·a3=&datac…）＋`vt+0x430` 挂 Buff 5 栈参尾〔AOsh/AUcs 槽值 `0x6f4ebaf0`/
//! `0x6f4a9210`＝[`flag_getters::VT430_SLOT_TABLE`] join〕）、两壳 `0x6f4eda00/0x6f4edac0`
//! （固定参 `(a1,a2,0)` 转发／null 守卫→目标 `[vt+0xb8]`＋`0x6f03b720`→12B 拷贝→波核
//! 三参）、跳链核 `0x6f4c4d00`（跳槽记录补丁＝`abil+12*跳数` 域 `+0x134/0x138`〔'lga+'
//! `0x2b61676c` 缺省键解析·未命中 -1/-1〕→计数自增 `[+0x124]`→'Misc' 挂 Buff 门
//! （工厂返≠0∧对象≠0∧`[obj+0x158]>0`）→`vt+0x42c` 双站〔返≠0→累加值 `xor 0x80000000`
//! 取负；返 0/非 0→BSS `0x6fbb81d8/0x6fbb81dc` cmove 选择〕＋0.25f `0x6fb593d4`＋尾
//! `call [目标 vt+0xa4]` 8 栈参＋引用计数释放惯式三站）。转录级、零执行向量；波核外
//! 两站 `0x6f4eda61/0x6f4edab1`（邻体 `0x6f4eda20..0x6f4edac0`）、跳链核外站
//! `0x6f4c5474`、新登记面 callee 体级留沿留（见 `class_effects` 头注未决）。
//!
//! **显式边界**：46 个 `vt+0x3c0` 直接覆盖类的各自效果体、以及 `vt+0x418/41c/420/424/428`
//! 的逐类落地仍未展开（本模块承载派发骨架、代表表与上述闭合面）；逐类闭合状态与证据
//! 缺口见 `.zcode/plans/dota-speceff-w-20261217.md`（首批）、
//! `.zcode/plans/dota-speceff3-w-20261217.md`（续批复核）与本窗任务记录（第六/七批）。

pub mod aoe_scan;
pub mod class_effects;
pub mod effect_body;
pub mod flag_getters;
pub mod missile_hit;
pub mod terrain_sample;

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

/// 目标类判定体（`CAbilityHolyBolt`/`CAbilityDeathCoil` 的 `vt+0x424` 体内首调）。
pub const FN_TARGET_KIND: u32 = 0x6F5C_5210;
/// `CUnit+0x248` 单位分类位和的 undead 位（E-0340 增补二词位表；V32/V33 探针置
/// `[target+0x248]=2`）。
pub const UNIT_CLASS_UNDEAD: u32 = 0x2;

/// 查八组目标位表（越界按「不作用」＝0）。
pub fn target_kind_entry(table: &[i32; 8], index: usize) -> i32 {
    table.get(index).copied().unwrap_or(0)
}

/// 目标类判定三位下标：`(enemy << 2) | (ally << 1) | undead`（V32/V33 的八组合枚举序）。
pub fn target_kind_index(enemy: bool, ally: bool, undead: bool) -> usize {
    (enemy as usize) << 2 | (ally as usize) << 1 | undead as usize
}

/// `0x6f5c5210(ecx=表, edx=施法者, target)`：三位查表（V32/V33 真字节，两表各八组合）。
///
/// **适用范围**：探针以 `0x6f66e630`→enemy、`0x6f67c450`→ally 两谓词挂桩、
/// `0x6f668e40`（GetUnitRace 核，E-0318）恒返 0 跑通；**种族返非 0 的支未取向量**，
/// 两谓词真体与 undead 位以外的输入不在此承载。
pub fn target_kind(table: &[i32; 8], enemy: bool, ally: bool, undead: bool) -> i32 {
    target_kind_entry(table, target_kind_index(enemy, ally, undead))
}

/// 效果落点（治疗/伤害/不作用）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EffectOp {
    /// 不作用。
    None,
    /// 治疗（含虚无加成后的量）。
    Heal(f32),
    /// 伤害：`amount`＝`0x6f685690` 构造器第 1 栈参所指之值；`dt_bitmask`＝第 2 栈参
    /// （`WidgetDamageData +0x14`，E-0240 班B）。
    Damage { amount: f32, dt_bitmask: u32 },
}

/// 神圣之光伤害支的 dt 位掩码（位 13；V36 构造器第 2 栈参）。
pub const HOLY_BOLT_DT_BITMASK: u32 = 0x2000;
/// 虚无治疗加成默认值（`Misc::EtherealHealBonus`；V35 用 1.66）。
pub const ETHEREAL_HEAL_BONUS_DEFAULT: f32 = 1.66;

/// 神圣之光 `vt+0x424@0x6f5b9fc0` 的治疗/伤害体（V34–V36 真字节）。
///
/// `kind`＝[`target_kind`] 查表值：`1` 治疗 `DataA`（`ethereal` 时乘 `ethereal_bonus`）；
/// `-1` 伤害 `DataA/2.0f` 带 dt 位掩码位 13。伤害支**不读亡灵位**——V36 以非亡灵目标
/// （`+0x248=0`）实跑仍产 `DataA/2` 与 `0x2000`。`0` 支未取向量，按表值语义不作用
/// （既有承载，未证）。魔免门（`vt+0x11c`）与 `vt+0x42c` 返非 0 支由上游显式承载。
pub fn holy_bolt_apply(kind: i32, ethereal: bool, data_a: f32, ethereal_bonus: f32) -> EffectOp {
    match kind {
        1 => {
            let amount = if ethereal {
                data_a * ethereal_bonus
            } else {
                data_a
            };
            EffectOp::Heal(amount)
        }
        -1 => EffectOp::Damage {
            amount: data_a / 2.0,
            dt_bitmask: HOLY_BOLT_DT_BITMASK,
        },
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
        note: "发射面 0x6f56e3f0(等级核 0x6f5e38f0)→弹道核 0x6f56ea20 单向；DataA=dmg, Dur+[+0x9c]=stun",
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
        note: "表 0x6fa17dc4：-1=DataA/BSS 0x6fbb81dc 除法·+1=取负(虚无乘 bonus)·dt=0x40000 三支共用",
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
        note: "谓词计数门→AOE 0x6f56a7f0 经 vt+0x434；0x40 旗参被 vt+0x42c 微体忽略·dt=返值 0x200（勘正⑤）",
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
    fn target_kind_vectors_v32_v33() {
        assert_eq!(HOLY_BOLT_TABLE, [1, -1, 1, 0, 0, -1, 0, -1]);
        assert_eq!(DEATH_COIL_TABLE, [-1, 1, 0, 1, -1, 0, -1, 0]);
        for i in 0..8 {
            assert_eq!(target_kind_entry(&HOLY_BOLT_TABLE, i), HOLY_BOLT_TABLE[i]);
        }
        // 越界 → 0。
        assert_eq!(target_kind_entry(&HOLY_BOLT_TABLE, 8), 0);
        // V32/V33：三位下标 (enemy<<2)|(ally<<1)|undead 的八组合枚举序。
        for i in 0..8 {
            let (enemy, ally, undead) = (i & 4 != 0, i & 2 != 0, i & 1 != 0);
            assert_eq!(target_kind_index(enemy, ally, undead), i);
            assert_eq!(
                target_kind(&HOLY_BOLT_TABLE, enemy, ally, undead),
                HOLY_BOLT_TABLE[i]
            );
            assert_eq!(
                target_kind(&DEATH_COIL_TABLE, enemy, ally, undead),
                DEATH_COIL_TABLE[i]
            );
        }
        // 具名组合（V32/V33 表值）：非敌非友亡灵（下标 1）＝神圣之光 -1／死亡缠绕 +1；
        // 敌方亡灵（下标 5）＝神圣之光 -1／死亡缠绕 0；敌方非亡灵（下标 4）＝神圣之光 0／
        // 死亡缠绕 -1。
        assert_eq!(target_kind(&HOLY_BOLT_TABLE, false, false, true), -1);
        assert_eq!(target_kind(&DEATH_COIL_TABLE, false, false, true), 1);
        assert_eq!(target_kind(&HOLY_BOLT_TABLE, true, false, true), -1);
        assert_eq!(target_kind(&DEATH_COIL_TABLE, true, false, true), 0);
        assert_eq!(target_kind(&HOLY_BOLT_TABLE, true, false, false), 0);
        assert_eq!(target_kind(&DEATH_COIL_TABLE, true, false, false), -1);
    }

    #[test]
    fn holy_bolt_effect_vectors_v34_to_v36() {
        // V34：友方活体全额治疗。
        assert_eq!(
            holy_bolt_apply(1, false, 400.0, ETHEREAL_HEAL_BONUS_DEFAULT),
            EffectOp::Heal(400.0)
        );
        // V35：虚无友方 ×1.66。
        let op = holy_bolt_apply(1, true, 400.0, ETHEREAL_HEAL_BONUS_DEFAULT);
        match op {
            EffectOp::Heal(v) => assert!((v - 664.0).abs() < 0.01, "664 实测 {v}"),
            other => panic!("应为治疗，实得 {other:?}"),
        }
        // V36：kind=-1 → DataA/2＝200 与构造器第 2 栈参 0x2000（dt 位掩码位 13）。
        // 探针目标 `+0x248=0`（非亡灵）、`+0x158=0`（非虚无）——伤害支不读亡灵位。
        assert_eq!(
            holy_bolt_apply(-1, false, 400.0, ETHEREAL_HEAL_BONUS_DEFAULT),
            EffectOp::Damage {
                amount: 200.0,
                dt_bitmask: HOLY_BOLT_DT_BITMASK
            }
        );
        assert_eq!(HOLY_BOLT_DT_BITMASK, 1 << 13);
        // 0 → 不作用（未取向量，既有承载）。
        assert_eq!(
            holy_bolt_apply(0, false, 400.0, ETHEREAL_HEAL_BONUS_DEFAULT),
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
