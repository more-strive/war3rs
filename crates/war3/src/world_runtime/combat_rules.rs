//! P2 战斗规则独立模型——战斗输入 × 生命周期 × Pending 事件（2026-11-16 刀面；
//! 纯消费零新取证）。
//!
//! 定位（任务边界）：**独立模型**——不接任何推进钩、**不含伤害施加面**（伤害/
//! 死亡数值面在 `entity_store::EntityStateLayer` 战斗子层与
//! `tick_consumers::BattleTickDomain`，双面并行分立；合一裁定归集成窗）。
//! 本模块只建三件事：
//! 1. **生命周期** [`LifecycleState`]（Alive/Dead/Removed）与**七类合法转移**
//!    [`LifecycleTransition`]（Spawn/Kill/TimedLifeExpire/Remove/RemoveCorpse/
//!    CorpseExpire/Resurrect）——全部显式输入施加；native 仅**注册锚**
//!    （体级行为零取证：死亡判定/移除时序/衰减时序/复活语义均不实现，见
//!    [`COMBAT_MODEL_DECLARATIONS`]）；
//! 2. **战斗意图** [`CombatIntent`]（生成/攻击绑定/解除/KillUnit 面/RemoveUnit
//!    面/UnitApplyTimedLife 装定与到期施加/衰减到期/复活）+ 结构化拒绝
//!    [`CombatRejection`]（目标缺失/对象无效/状态不允许/…）+ 事件 journal
//!    （seq 自 1 稠密单调——E-0231 刀16 journal 纪律同形）；
//! 3. **Pending 事件** [`PendingBattleEvent`]——死亡（TriggerRegisterDeathEvent
//!    注册族在档，E-0211 增补P）与移除（模型边界，无注册族对应）两族；
//!    **源侧激发未证（E-0231 未决①——世界模拟本体）⇒ 只登记不点火**；
//!    确定性回放=同意图带 ⇒ 同 journal/同 Pending 集
//!    （[`CombatRules::replay`]——刀16「同程序同带⇒同 journal」契约同形）。
//!
//! 证据（全部在库）：
//! - E-0211 刀6/14 NATIVE_TABLE（1291 表，`evidence/summaries/e0211-natives.txt`）：
//!   CreateUnit 0x6f1deef0/KillUnit 0x6f1efcd0/RemoveUnit 0x6f1f2f80/
//!   UnitApplyTimedLife 0x6f1fa950/UnitSuspendDecay 0x6f1fb3d0/
//!   GetDecayingUnit 0x6f1e1ed0/ReviveHero 0x6f1f3300——**注册锚，体未取证**；
//! - E-0211 增补T：Convert 恒等族——块 0x6f1db6d0..0x6f1db9f0 连续 44 体全域
//!   `return param_1`（sig `(I)H*;` 机械推导）；ConvertUnitState 0x6f1db990/
//!   ConvertAttackType 0x6f1db6f0/ConvertDamageType 0x6f1db720/
//!   ConvertWeaponType 0x6f1db9d0 全在块内 ⇒ 恒等 native（§「恒等 native」）；
//! - E-0231 事实F（SetGameState 合法转移表+拒绝=状态机纪律范式）/事实G
//!   （GameTick 消费链三键 handler）/未决①（世界模拟本体——战斗伤害
//!   Unsupported 红线在 `world_events` 在册）/刀16（journal+回放纪律）；
//! - E-0210 表1/表3：攻击命令=UnitOrderBasic 0xa0010 族，三 dword 语义
//!   UNPROVEN ⇒ 攻击目标绑定=显式输入，无获取规则。
//!
//! 红线（勿越）：不实现攻击间隔/伤害/护甲/技能/暴击/经验/死亡公式；不自动
//! 触发未经证实的战斗事件（Pending=登记面，触发器接线=显式消费方）。

use std::collections::BTreeMap;

/// 战斗面 native 注册锚（E-0211 刀6/14 NATIVE_TABLE；**体级行为全部未取证**——
/// 本表只锚注册面，不承载任何行为断言；与 `entity_store::battle_va` 并行分立
/// ——独立模型自含锚表，合一归集成窗）。
#[allow(dead_code)] // 锚表=文档面
pub mod combat_va {
    /// `CreateUnit(Hplayer;IRRR)Hunit`（表 375 号）——Spawn 转移注册锚。
    pub const CREATE_UNIT: u32 = 0x6f1d_eef0;
    /// `KillUnit(Hunit)V`（表 485 号）——Kill 转移注册锚。
    pub const KILL_UNIT: u32 = 0x6f1e_fcd0;
    /// `RemoveUnit(Hunit)V`（表 486 号）——Remove/RemoveCorpse 转移注册锚
    /// （同 native，两态输入分立成两类转移——模型分类，非行为断言）。
    pub const REMOVE_UNIT: u32 = 0x6f1f_2f80;
    /// `UnitApplyTimedLife(Hunit;IR)V`（表 529 号）——TimedLifeExpire 转移
    /// 注册锚（装定与到期施加均显式；到期时序未证）。
    pub const UNIT_APPLY_TIMED_LIFE: u32 = 0x6f1f_a950;
    /// `UnitSuspendDecay(Hunit;B)V`（表 513 号）——衰减域注册锚
    /// （CorpseExpire 转移；衰减时序零取证）。
    pub const UNIT_SUSPEND_DECAY: u32 = 0x6f1f_b3d0;
    /// `GetDecayingUnit()Hunit`（表 212 号）——衰减域伴生锚。
    pub const GET_DECAYING_UNIT: u32 = 0x6f1e_1ed0;
    /// `ReviveHero(Hunit;RRB)B`（表 457 号）——Resurrect 转移注册锚
    /// （Hero 族名=注册面事实；通用复活语义未取证）。
    pub const REVIVE_HERO: u32 = 0x6f1f_3300;
    /// Convert 恒等族块下界（E-0211 增补T：44 体连续 `return param_1`）。
    pub const CONVERT_BLOCK_LO: u32 = 0x6f1d_b6d0;
    /// Convert 恒等族块上界（排他界；块内体=恒等 native）。
    pub const CONVERT_BLOCK_HI: u32 = 0x6f1d_b9f0;
    /// `ConvertUnitState(I)Hunitstate`（表 34 号，fn_va=0x6f1db990 ∈ 块内）。
    pub const CONVERT_UNIT_STATE: u32 = 0x6f1d_b990;
    /// `ConvertAttackType(I)Hattacktype`（表 64 号，fn_va=0x6f1db6f0 ∈ 块内）。
    pub const CONVERT_ATTACK_TYPE: u32 = 0x6f1d_b6f0;
    /// `ConvertDamageType(I)Hdamagetype`（表 65 号，fn_va=0x6f1db720 ∈ 块内）。
    pub const CONVERT_DAMAGE_TYPE: u32 = 0x6f1d_b720;
    /// `ConvertWeaponType(I)Hweapontype`（表 66 号，fn_va=0x6f1db9d0 ∈ 块内）。
    pub const CONVERT_WEAPON_TYPE: u32 = 0x6f1d_b9d0;
}

/// 战斗模型层声明（非引擎断言；逐条可追溯「未取证」或「注册锚/恒等证据」）。
pub const COMBAT_MODEL_DECLARATIONS: &[&str] = &[
    "七类转移全部显式输入（native 仅注册锚——死亡判定/移除时序/衰减时序/复活语义零取证，不实现）",
    "伤害/攻击间隔/护甲/技能/暴击/经验/死亡公式零实现（本模型无伤害施加面——伤害面在 EntityStateLayer 战斗子层，双面分立）",
    "攻击目标绑定=显式输入（E-0210 表1/表3 攻击命令族三 dword UNPROVEN——无获取规则）",
    "死亡事件=TriggerRegisterDeathEvent 注册族在档（E-0211 增补P）；源侧激发未证（E-0231 未决①）⇒ 只产 Pending 不点火",
    "移除事件族=无注册族对应（模型边界产物，Pending reason 注记）",
    "复活/衰减到期不产 Pending（无事件注册族对应——不发明事件族）",
    "Removed=终态（再移除/复活均拒——对象无效；引擎移除后复用语义零取证）",
    "UnitApplyTimedLife 装定=原值承载（重复装定覆盖+各行落档；到期施加=显式意图，无时钟消费；死亡/移除随态清空装定与绑定=模型层收口规则）",
    "unitstate/damagetype/attacktype/weapontype=Convert 恒等族（E-0211 增补T 块界 0x6f1db6d0..0x6f1db9f0）",
];

/// 战斗单位键（独立模型自含；值域=u32 整值，与 `world_entities::EntityId`
/// 值域对齐——换算归集成窗）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UnitId(u32);

impl UnitId {
    /// 构造（任意 u32——本模型不预设分配规则）。
    pub fn new(raw: u32) -> Self {
        UnitId(raw)
    }

    /// 原值。
    pub fn get(self) -> u32 {
        self.0
    }
}

// ── 恒等 native（E-0211 增补T Convert 族） ──────────────────────────────

/// unitstate 枚举句柄（整值恒等——状态面不解码）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UnitStateId(u32);

/// attacktype 枚举句柄（同恒等族）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AttackTypeId(u32);

/// damagetype 枚举句柄（同恒等族）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DamageTypeId(u32);

/// weapontype 枚举句柄（同恒等族）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WeaponTypeId(u32);

macro_rules! convert_identity {
    ($fn_name:ident, $ty:ident, $sig:expr) => {
        #[doc = $sig]
        ///
        /// 恒等（E-0211 增补T：块界内 44 体全域 `return param_1`——注册锚见
        /// [`combat_va`]；负值/超域照传不解释，引擎枚举值域映射未取证）。
        pub fn $fn_name(raw: i32) -> $ty {
            $ty(raw as u32)
        }

        impl $ty {
            /// 整值原样读回（恒等之逆——审计/测试面）。
            pub fn get(self) -> u32 {
                self.0
            }
        }
    };
}

convert_identity!(
    convert_unit_state,
    UnitStateId,
    "`ConvertUnitState(I)Hunitstate`（表 34 号，fn_va=0x6f1db990）。"
);
convert_identity!(
    convert_attack_type,
    AttackTypeId,
    "`ConvertAttackType(I)Hattacktype`（表 64 号，fn_va=0x6f1db6f0）。"
);
convert_identity!(
    convert_damage_type,
    DamageTypeId,
    "`ConvertDamageType(I)Hdamagetype`（表 65 号，fn_va=0x6f1db720）。"
);
convert_identity!(
    convert_weapon_type,
    WeaponTypeId,
    "`ConvertWeaponType(I)Hweapontype`（表 66 号，fn_va=0x6f1db9d0）。"
);

// ── 生命周期（模型层三态×七类转移） ────────────────────────────────────

/// 战斗生命周期三态（模型层；与 `entity_store::CombatLifecycle` 同名域分立）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LifecycleState {
    /// 在世（Spawn 后默认态）。
    Alive,
    /// 已死亡（Kill/TimedLifeExpire 面；引擎死亡判定体未取证）。
    Dead,
    /// 已移除（Remove/RemoveCorpse/CorpseExpire 面；**终态**——不再参与任何
    /// 战斗面）。
    Removed,
}

/// 七类合法转移（全部显式输入；`from → to` 真值表单一源=
/// [`Self::from_state`]/[`Self::to_state`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LifecycleTransition {
    /// ∅ → Alive（CreateUnit 注册锚 0x6f1deef0；分配规则未取证——单位键=显式输入）。
    Spawn,
    /// Alive → Dead（KillUnit 0x6f1efcd0；显式致死，无死亡公式）。
    Kill,
    /// Alive → Dead（UnitApplyTimedLife 0x6f1fa950；装定与到期施加均显式——
    /// 到期时序零取证，本模型无时钟消费）。
    TimedLifeExpire,
    /// Alive → Removed（RemoveUnit 0x6f1f2f80 在世态施加）。
    Remove,
    /// Dead → Removed（RemoveUnit 同 native 尸体态施加——模型分类）。
    RemoveCorpse,
    /// Dead → Removed（衰减到期；UnitSuspendDecay/GetDecayingUnit 衰减域锚——
    /// 衰减时序零取证，显式施加专属）。
    CorpseExpire,
    /// Dead → Alive（ReviveHero 0x6f1f3300 注册锚；通用复活语义未取证——
    /// 显式施加专属，不产 Pending）。
    Resurrect,
}

impl LifecycleTransition {
    /// 起始态（Spawn=∅ → `None`）。
    pub fn from_state(self) -> Option<LifecycleState> {
        match self {
            LifecycleTransition::Spawn => None,
            LifecycleTransition::Kill
            | LifecycleTransition::TimedLifeExpire
            | LifecycleTransition::Remove => Some(LifecycleState::Alive),
            LifecycleTransition::RemoveCorpse
            | LifecycleTransition::CorpseExpire
            | LifecycleTransition::Resurrect => Some(LifecycleState::Dead),
        }
    }

    /// 目标态。
    pub fn to_state(self) -> LifecycleState {
        match self {
            LifecycleTransition::Spawn | LifecycleTransition::Resurrect => LifecycleState::Alive,
            LifecycleTransition::Kill | LifecycleTransition::TimedLifeExpire => {
                LifecycleState::Dead
            }
            LifecycleTransition::Remove
            | LifecycleTransition::RemoveCorpse
            | LifecycleTransition::CorpseExpire => LifecycleState::Removed,
        }
    }

    /// 注册锚（E-0211 NATIVE_TABLE；体未取证——锚面不承载行为断言）。
    pub fn native_anchor(self) -> u32 {
        match self {
            LifecycleTransition::Spawn => combat_va::CREATE_UNIT,
            LifecycleTransition::Kill => combat_va::KILL_UNIT,
            LifecycleTransition::TimedLifeExpire => combat_va::UNIT_APPLY_TIMED_LIFE,
            LifecycleTransition::Remove | LifecycleTransition::RemoveCorpse => {
                combat_va::REMOVE_UNIT
            }
            LifecycleTransition::CorpseExpire => combat_va::UNIT_SUSPEND_DECAY,
            LifecycleTransition::Resurrect => combat_va::REVIVE_HERO,
        }
    }

    /// 稳定名（journal/报告面）。
    pub fn name(self) -> &'static str {
        match self {
            LifecycleTransition::Spawn => "Spawn",
            LifecycleTransition::Kill => "Kill",
            LifecycleTransition::TimedLifeExpire => "TimedLifeExpire",
            LifecycleTransition::Remove => "Remove",
            LifecycleTransition::RemoveCorpse => "RemoveCorpse",
            LifecycleTransition::CorpseExpire => "CorpseExpire",
            LifecycleTransition::Resurrect => "Resurrect",
        }
    }
}

/// 合法转移真值表（`from` 态下该转移是否合法；Spawn 带外恒 false——其合法域
/// 是「单位不在册」，非状态函数）。E-0231 事实F SetGameState 转移表同形纪律。
pub fn transition_allowed(from: LifecycleState, transition: LifecycleTransition) -> bool {
    transition.from_state() == Some(from)
}

// ── 结构化拒绝 ────────────────────────────────────────────────────────

/// 战斗输入拒绝原因（结构化；拒绝=状态零变化，journal 记
/// [`CombatOp::Rejected`] 行）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CombatRejection {
    /// 目标缺失：单位键不在册（未 Spawn）。
    TargetMissing { unit: UnitId },
    /// 对象无效：单位在册但已 Removed（终态——不再参与任何战斗面）。
    InvalidObject { unit: UnitId, state: LifecycleState },
    /// 状态不允许：对象有效（Alive/Dead）但当前态不许可该操作
    /// （如 Kill 已死单位/复活在世单位/攻击绑定以死亡方为端点）。
    StateDisallowed {
        unit: UnitId,
        state: LifecycleState,
        op: &'static str,
    },
    /// 重复生成：单位键已在册（Spawn 合法域=不在册）。
    AlreadyPresent { unit: UnitId },
    /// 到期施加无装定（TimedLifeExpire 需先 ArmTimedLife）。
    TimedLifeNotArmed { unit: UnitId },
    /// 装定时长非有限值（模型门——NaN/∞ 会破坏确定性回放契约；引擎结算未取证）。
    InvalidDuration { value: f32 },
}

impl CombatRejection {
    /// 稳定名（journal/报告面）。
    pub fn name(self) -> &'static str {
        match self {
            CombatRejection::TargetMissing { .. } => "TargetMissing",
            CombatRejection::InvalidObject { .. } => "InvalidObject",
            CombatRejection::StateDisallowed { .. } => "StateDisallowed",
            CombatRejection::AlreadyPresent { .. } => "AlreadyPresent",
            CombatRejection::TimedLifeNotArmed { .. } => "TimedLifeNotArmed",
            CombatRejection::InvalidDuration { .. } => "InvalidDuration",
        }
    }
}

// ── 战斗意图（显式输入） ───────────────────────────────────────────────

/// 一次 TimedLife 装定（UnitApplyTimedLife 数据面：整参+时长原值承载——
/// 语义未取证，本模型不消费时钟）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimedLifeOrder {
    /// `(Hunit;IR)V` 的 I 参（注册面签名原样承载）。
    pub buff_id: i32,
    /// R 参（时长原值；单位域未取证——不换算不比较）。
    pub duration: f32,
}

/// 战斗意图（显式输入；攻击间隔/伤害公式/目标获取规则零取证——不自动产生）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CombatIntent {
    /// 生成单位（Spawn 转移；键=显式输入——分配规则未取证）。
    Spawn { unit: UnitId },
    /// 绑定攻击目标（非生命周期转移；两端须 Alive；覆盖旧绑定）。
    Attack { attacker: UnitId, target: UnitId },
    /// 解除攻击绑定（幂等——无绑定零状态变化不落 journal）。
    StopAttack { attacker: UnitId },
    /// KillUnit 面（Kill 转移；source=致死方数据面承载，None=无输入）。
    Kill {
        unit: UnitId,
        source: Option<UnitId>,
    },
    /// RemoveUnit 面（按当前态走 Remove 或 RemoveCorpse 转移）。
    Remove { unit: UnitId },
    /// UnitApplyTimedLife 装定（原值承载；重复装定覆盖+各自落档）。
    ArmTimedLife {
        unit: UnitId,
        buff_id: i32,
        duration: f32,
    },
    /// 装定到期施加（TimedLifeExpire 转移；显式意图——无时钟自动到期）。
    ExpireTimedLife { unit: UnitId },
    /// 尸骸衰减到期施加（CorpseExpire 转移；衰减时序零取证——显式专属）。
    CorpseExpire { unit: UnitId },
    /// 复活施加（Resurrect 转移；ReviveHero 注册锚——语义未取证，显式专属）。
    Resurrect { unit: UnitId },
}

// ── journal 与 Pending 事件 ────────────────────────────────────────────

/// journal 操作（每条状态变化/装定/绑定一记录；拒绝也落行——seq 全序可对账）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CombatOp {
    /// Spawn 成功。
    Spawned { unit: UnitId },
    /// 攻击绑定（覆盖旧绑定也单行承载——旧值见前序行）。
    TargetBound { attacker: UnitId, target: UnitId },
    /// 攻击绑定解除（仅实际解绑时落行）。
    TargetCleared { attacker: UnitId },
    /// TimedLife 装定（覆盖重装定单行承载）。
    TimedLifeArmed {
        unit: UnitId,
        buff_id: i32,
        duration: f32,
    },
    /// 生命周期转移（七类唯一落行形状——from/to/转移类全承载）。
    LifecycleMoved {
        unit: UnitId,
        from: LifecycleState,
        to: LifecycleState,
        transition: LifecycleTransition,
    },
    /// 结构化拒绝（状态零变化；审计行）。
    Rejected {
        unit: Option<UnitId>,
        reason: CombatRejection,
    },
}

/// 战斗 journal 行（seq 自 1 稠密单调；独立模型自带 seq 空间——与
/// `EntityStateLayer` 审计/战斗 journal 的对账归集成窗）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CombatJournalEntry {
    pub seq: u32,
    pub op: CombatOp,
}

/// Pending 事件种类（引擎事件枚举值↔注册族映射：死亡族在档=E-0211 增补P；
/// 移除族无对应=模型边界——种类=模型面命名，不携带引擎键）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingBattleKind {
    /// 死亡（Kill/TimedLifeExpire 面；TriggerRegisterDeathEvent 注册族在档）。
    Death,
    /// 移除（Remove/RemoveCorpse/CorpseExpire 面；无注册族对应——模型边界）。
    Removed,
}

/// 战斗 Pending 事件（模型边界产物：引擎事件源侧 walker 未取证——**不自动
/// 点火**；触发器/观察者接线=显式消费方取走）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PendingBattleEvent {
    /// 领域事件序（=产出它的 journal seq——对账单一源）。
    pub journal_seq: u32,
    pub kind: PendingBattleKind,
    pub unit: UnitId,
    /// 致死方数据面（死亡事件承载；None=无输入）。
    pub source: Option<UnitId>,
    /// Pending 原因（结构化单一文案）。
    pub reason: &'static str,
}

/// 生命周期计数（审计面）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CombatCounts {
    pub alive: usize,
    pub dead: usize,
    pub removed: usize,
}

/// 逐单位战斗记录（模型层；独立于 `EntityStateLayer::BattleUnitState`——
/// 无生命值域，本模型不承载伤害面）。
#[derive(Debug, Clone, Copy, PartialEq)]
struct UnitRecord {
    lifecycle: LifecycleState,
    attack_target: Option<UnitId>,
    timed_life: Option<TimedLifeOrder>,
}

/// 战斗规则模型（单位表+journal+Pending 池；全部输入显式——无时钟、无自主
/// 推进、无自动事件）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CombatRules {
    units: BTreeMap<UnitId, UnitRecord>,
    journal: Vec<CombatJournalEntry>,
    /// 末次已分配 seq（0=空）。
    seq: u32,
    pending: Vec<PendingBattleEvent>,
}

impl CombatRules {
    /// 空模型。
    pub fn new() -> Self {
        CombatRules::default()
    }

    /// 单位生命周期（不在册=None）。
    pub fn state(&self, unit: UnitId) -> Option<LifecycleState> {
        self.units.get(&unit).map(|r| r.lifecycle)
    }

    /// 攻击绑定（外层 None=单位不在册；内层 None=未绑定）。
    pub fn attack_target(&self, attacker: UnitId) -> Option<Option<UnitId>> {
        self.units.get(&attacker).map(|r| r.attack_target)
    }

    /// TimedLife 装定（不在册/未装定=None）。
    pub fn timed_life(&self, unit: UnitId) -> Option<&TimedLifeOrder> {
        self.units.get(&unit).and_then(|r| r.timed_life.as_ref())
    }

    /// journal（装配后为空；seq 稠密单调）。
    pub fn journal(&self) -> &[CombatJournalEntry] {
        &self.journal
    }

    /// 未消费 Pending 事件（顺序=产出序=journal_seq 序）。
    pub fn pending(&self) -> &[PendingBattleEvent] {
        &self.pending
    }

    /// 取走全部 Pending 事件（触发器/观察者消费面）。
    pub fn take_pending(&mut self) -> Vec<PendingBattleEvent> {
        std::mem::take(&mut self.pending)
    }

    /// 生命周期计数（审计面）。
    pub fn counts(&self) -> CombatCounts {
        let mut c = CombatCounts::default();
        for r in self.units.values() {
            match r.lifecycle {
                LifecycleState::Alive => c.alive += 1,
                LifecycleState::Dead => c.dead += 1,
                LifecycleState::Removed => c.removed += 1,
            }
        }
        c
    }

    /// 确定性回放：空模型+意图带逐条 [`Self::submit`]（拒绝照常落行——意图带
    /// 完整承载输入；同意图带 ⇒ 同 journal/同 Pending/同单位表）。
    pub fn replay(tape: &[CombatIntent]) -> CombatRules {
        let mut model = CombatRules::new();
        for intent in tape {
            // 拒绝照常落行（Replayed journal 行承载）——Result 不分支。
            let _ = model.submit(*intent);
        }
        model
    }

    /// 提交一条战斗意图（成功=状态转移/装定/绑定+journal 行；失败=结构化拒绝
    /// +Rejected journal 行，**状态零变化**）。
    pub fn submit(&mut self, intent: CombatIntent) -> Result<(), CombatRejection> {
        match intent {
            CombatIntent::Spawn { unit } => self.op_spawn(unit),
            CombatIntent::Attack { attacker, target } => self.op_attack(attacker, target),
            CombatIntent::StopAttack { attacker } => self.op_stop_attack(attacker),
            CombatIntent::Kill { unit, source } => self.op_kill(unit, source),
            CombatIntent::Remove { unit } => self.op_remove(unit),
            CombatIntent::ArmTimedLife {
                unit,
                buff_id,
                duration,
            } => self.op_arm_timed_life(unit, buff_id, duration),
            CombatIntent::ExpireTimedLife { unit } => self.op_expire_timed_life(unit),
            CombatIntent::CorpseExpire { unit } => self.op_corpse_expire(unit),
            CombatIntent::Resurrect { unit } => self.op_resurrect(unit),
        }
    }

    // ── 内部：journal/pending 原语 ──────────────────────────────────

    /// 落 journal 行（seq 前进 1；返回行 seq）。
    fn journal_push(&mut self, op: CombatOp) -> u32 {
        self.seq += 1;
        let seq = self.seq;
        self.journal.push(CombatJournalEntry { seq, op });
        seq
    }

    /// 落拒绝行并返回该拒绝（状态零变化的审计承载）。
    fn reject(&mut self, unit: Option<UnitId>, reason: CombatRejection) -> CombatRejection {
        self.journal_push(CombatOp::Rejected { unit, reason });
        reason
    }

    /// 登记一枚 Pending 事件（journal_seq=产出行 seq——对账单一源）。
    fn emit_pending(
        &mut self,
        journal_seq: u32,
        kind: PendingBattleKind,
        unit: UnitId,
        source: Option<UnitId>,
    ) {
        let reason = match kind {
            PendingBattleKind::Death => {
                "death-event registration family on file (E-0211 P); source-side \
                 fire unproven (E-0231 open-1) — model pending"
            }
            PendingBattleKind::Removed => {
                "no engine registration family counterpart — model boundary pending"
            }
        };
        self.pending.push(PendingBattleEvent {
            journal_seq,
            kind,
            unit,
            source,
            reason,
        });
    }

    /// 执行一次合法生命周期转移（调用方已验合法）。随态收口（模型层规则，
    /// 见 [`COMBAT_MODEL_DECLARATIONS`]）：入 Removed 清攻击绑定；离 Alive
    /// 清 TimedLife 装定。`death_source`：Kill 面携带致死方数据。
    fn lifecycle_move(
        &mut self,
        unit: UnitId,
        transition: LifecycleTransition,
        death_source: Option<UnitId>,
    ) -> u32 {
        let record = self.units.get_mut(&unit).expect("validated before move");
        let from = record.lifecycle;
        let to = transition.to_state();
        record.lifecycle = to;
        if to == LifecycleState::Removed {
            record.attack_target = None;
        }
        if to != LifecycleState::Alive {
            record.timed_life = None;
        }
        let seq = self.journal_push(CombatOp::LifecycleMoved {
            unit,
            from,
            to,
            transition,
        });
        match to {
            LifecycleState::Dead => {
                self.emit_pending(seq, PendingBattleKind::Death, unit, death_source);
            }
            LifecycleState::Removed => {
                self.emit_pending(seq, PendingBattleKind::Removed, unit, None);
            }
            LifecycleState::Alive => {} // Resurrect：无注册族对应——不产 Pending。
        }
        seq
    }

    // ── 内部：逐意图实现 ────────────────────────────────────────────

    fn op_spawn(&mut self, unit: UnitId) -> Result<(), CombatRejection> {
        if self.units.contains_key(&unit) {
            return Err(self.reject(Some(unit), CombatRejection::AlreadyPresent { unit }));
        }
        self.units.insert(
            unit,
            UnitRecord {
                lifecycle: LifecycleState::Alive,
                attack_target: None,
                timed_life: None,
            },
        );
        self.journal_push(CombatOp::Spawned { unit });
        Ok(())
    }

    fn op_attack(&mut self, attacker: UnitId, target: UnitId) -> Result<(), CombatRejection> {
        self.require_state(attacker, LifecycleState::Alive, "Attack")?;
        self.require_state(target, LifecycleState::Alive, "Attack")?;
        let record = self
            .units
            .get_mut(&attacker)
            .expect("require_state validated");
        record.attack_target = Some(target);
        self.journal_push(CombatOp::TargetBound { attacker, target });
        Ok(())
    }

    fn op_stop_attack(&mut self, attacker: UnitId) -> Result<(), CombatRejection> {
        // 解除=非终态面（Alive/Dead 均可清——死亡态绑定沿保留为审计面；
        // Removed=对象无效）。幂等：无绑定零状态变化不落 journal。
        match self.state(attacker) {
            None => {
                return Err(self.reject(
                    Some(attacker),
                    CombatRejection::TargetMissing { unit: attacker },
                ));
            }
            Some(state) if state == LifecycleState::Removed => {
                return Err(self.reject(
                    Some(attacker),
                    CombatRejection::InvalidObject {
                        unit: attacker,
                        state,
                    },
                ));
            }
            Some(_) => {}
        }
        let record = self
            .units
            .get_mut(&attacker)
            .expect("state validated above");
        if record.attack_target.take().is_some() {
            self.journal_push(CombatOp::TargetCleared { attacker });
        }
        Ok(())
    }

    fn op_kill(&mut self, unit: UnitId, source: Option<UnitId>) -> Result<(), CombatRejection> {
        self.require_state(unit, LifecycleState::Alive, "Kill")?;
        self.lifecycle_move(unit, LifecycleTransition::Kill, source);
        Ok(())
    }

    fn op_remove(&mut self, unit: UnitId) -> Result<(), CombatRejection> {
        // 按当前态分派：Alive→Remove、Dead→RemoveCorpse（同 native 两类）。
        let state = match self.state(unit) {
            None => {
                return Err(self.reject(Some(unit), CombatRejection::TargetMissing { unit }));
            }
            Some(state) => state,
        };
        if state == LifecycleState::Removed {
            return Err(self.reject(Some(unit), CombatRejection::InvalidObject { unit, state }));
        }
        let transition = if state == LifecycleState::Alive {
            LifecycleTransition::Remove
        } else {
            LifecycleTransition::RemoveCorpse
        };
        self.lifecycle_move(unit, transition, None);
        Ok(())
    }

    fn op_arm_timed_life(
        &mut self,
        unit: UnitId,
        buff_id: i32,
        duration: f32,
    ) -> Result<(), CombatRejection> {
        if !duration.is_finite() {
            return Err(self.reject(
                Some(unit),
                CombatRejection::InvalidDuration { value: duration },
            ));
        }
        self.require_state(unit, LifecycleState::Alive, "ArmTimedLife")?;
        let record = self.units.get_mut(&unit).expect("require_state validated");
        record.timed_life = Some(TimedLifeOrder { buff_id, duration });
        self.journal_push(CombatOp::TimedLifeArmed {
            unit,
            buff_id,
            duration,
        });
        Ok(())
    }

    fn op_expire_timed_life(&mut self, unit: UnitId) -> Result<(), CombatRejection> {
        self.require_state(unit, LifecycleState::Alive, "ExpireTimedLife")?;
        if self.timed_life(unit).is_none() {
            return Err(self.reject(Some(unit), CombatRejection::TimedLifeNotArmed { unit }));
        }
        self.lifecycle_move(unit, LifecycleTransition::TimedLifeExpire, None);
        Ok(())
    }

    fn op_corpse_expire(&mut self, unit: UnitId) -> Result<(), CombatRejection> {
        self.require_state(unit, LifecycleState::Dead, "CorpseExpire")?;
        self.lifecycle_move(unit, LifecycleTransition::CorpseExpire, None);
        Ok(())
    }

    fn op_resurrect(&mut self, unit: UnitId) -> Result<(), CombatRejection> {
        self.require_state(unit, LifecycleState::Dead, "Resurrect")?;
        self.lifecycle_move(unit, LifecycleTransition::Resurrect, None);
        Ok(())
    }

    // ── 内部：校验原语（拒绝即落行返回 Err） ────────────────────────

    /// 单位在册且非终态且处于指定态（否则按缺失/无效/不允许三分拒绝）。
    fn require_state(
        &mut self,
        unit: UnitId,
        expected: LifecycleState,
        op: &'static str,
    ) -> Result<(), CombatRejection> {
        match self.state(unit) {
            None => Err(self.reject(Some(unit), CombatRejection::TargetMissing { unit })),
            Some(LifecycleState::Removed) => Err(self.reject(
                Some(unit),
                CombatRejection::InvalidObject {
                    unit,
                    state: LifecycleState::Removed,
                },
            )),
            Some(state) if state != expected => Err(self.reject(
                Some(unit),
                CombatRejection::StateDisallowed { unit, state, op },
            )),
            Some(_) => Ok(()),
        }
    }
}
