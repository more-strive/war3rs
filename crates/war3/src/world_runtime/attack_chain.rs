//! 攻击执行链——持续运行链接线刀（E-0257 消费刀二；纯消费零新取证，2026-11-18）。
//!
//! 定位：把已落码原语接入正式运行链——攻击绑定目标 → 已证时序（五通道
//! 重调度站）→ 命中站 [`execute_attack`]（FUN_6f476f80 caseD_1 全式转录）
//! → 伤害掷算（[`attack_exec`]）→ 承伤管线（[`receive_damage`]——单一源
//! 不复制）→ 死亡跨越（E-0247 0.1f 早警+阻死门，管线内置）→ 死亡处理器
//! 七步 [`death_process`]（FUN_6f656da0 全序模型+E-0264 面⑤ callee 级）→
//! 三键发射契约（E-0263 引擎序——真分发归 `tick_exec::emit_unit_death`
//! 单一源）。实体/脚本/呈现侧由 journal（[`AttackChainOp`]）+事件行
//! （[`AttackChainEvent`]）供给一致状态。
//!
//! 证据（全部在库）：E-0257 事实A/B/C/F+全链契约（`evidence/parsers/
//! _dump/e0257-atk/` 体级 dump）；E-0240 消费注记二（管线门序+终值形）；
//! E-0247+增补（死亡跨越/七步/赏金支/重复写零防线）；E-0263 消费注记
//! （三键发射引擎序 0x80214→0x80235→0x80259）；E-0264 面⑤（FUN_6f656da0
//! callee 级：赏金门 +0x19&0x800/资源支 &0x200/life 归零=FUN_6f03afb0 直写/
//! 订单队列移除 FUN_6f24bec0/腐化就绪位写方=死亡处理器侧）+`unit_decay`
//! 腐化链单一源；E-0250（七槽对照+订单 id 名表——取消/替换=沿留⑨）。
//!
//! 红线（勿越）：五通道语义名/列名对位不猜（E-0257 沿留①——字母承载；
//! **勘正 2026-11-20**：FUN_6f50afe0 族五体=属性加成换算非通道换算，
//! 见 [`ATTR_BONUS_KEYS`]）；武器类型 2/3/5/6/7/8 分支=效果派发骨架
//! （E-0257 增补一：六槽查询派发形状+深域结构化——装配/效果/回退三段
//! 体族未逐句不落行为）；弹道飞行积分不实现（沿留④）；距离门/追击不
//! 判定（站未证——移动接口归宿主）；应用门 FUN_6f6620e0=能力带第七槽
//! vt+0x154 查询派发（e0278e 定谳）读数显式输入；运行期常量（cap/DA/
//! DecayTime/赏金表/DamageBonus）全显式供给不伪造；stop/replace 订单=
//! [`OrderControlUnsupported`]。

use crate::script_runtime::trigger_events;
use crate::world_runtime::attack_exec::{
    self as atk, damage_flags, get_damage_amount, missed, EvasionAbility, RollOutcome,
    WeaponRollParams,
};
use crate::world_runtime::damage::{UnitRef, WidgetDamageData};
use crate::world_runtime::receive_damage::{
    self as rd, receive_damage as rd_receive_damage, DamageBlocked, DamageModifier, GamePlaySource,
    ReceiveDamageInputs, RuntimeGlobals, UnitDamageState,
};
use crate::world_runtime::unit_decay::{self as decay_mod, decay_trigger, DecayOp, DecayUnitState};

// ===== 常量锚（本刀新增；掷算/miss/七槽锚见 attack_exec，不重复） =====

/// 攻击链站点锚（E-0257 事实A/C/F；FUN_6f656da0 面=E-0247+E-0264 面⑤）。
pub mod chain_va {
    /// CAbilityAttack::Initialize（this+0x20|=0x2000→基类→时序 A 通道初始化
    /// FUN_6f50ccd0→订阅 0xd01c1→owner vt+8(0xd0166,0xd0166)）。
    pub const FN_ATTACK_INITIALIZE: u32 = 0x6f47_bc80;
    /// Miss 飘字体（FUN_6f6b7160 返真臂）。
    pub const FN_MISS_TEXT: u32 = 0x6f6b_8c00;
    /// 弹道生成体（fourCC 键+类型 1/2；飞行积分体 FUN_6f6ba5b0=沿留④）。
    pub const FN_MISSILE_SPAWN: u32 = 0x6f6b_a7b0;
    /// 应用门（caseD_1 承伤前置；体未档=显式输入——**是否改包未证**）。
    pub const FN_APPLY_GATE: u32 = 0x6f66_20e0;
    /// CUnit::ReceiveDamage（vt+0x120 目标槽；门序=receive_damage 单一源）。
    pub const FN_RECEIVE_DAMAGE: u32 = 0x6f67_dc40;
    /// 弹道键①（与 0x66697273 成对；FUN_6f66ea60(1)≠0→类型 2）。
    pub const MISSILE_KEY_ISPR: u32 = 0x7370_7269;
    /// 弹道键②（FUN_6f66ea60(1)==0 支覆写键；类型 1）。
    pub const MISSILE_KEY_ALT: u32 = 0x6368_6573;
    /// 死亡处理器全序体（七步模型=E-0247；callee 级=E-0264 面⑤）。
    pub const FN_DEATH_PROCESSOR: u32 = 0x6f65_6da0;
    /// 订单队列移除体（unit+0x2b0 计数/+0x2b4 数组）。
    pub const FN_ORDER_QUEUE_REMOVE: u32 = 0x6f24_bec0;
    /// 赏金哈希表读体（DAT_6fbec48c/0xc 步长桶；运行期值=显式输入）。
    pub const FN_BOUNTY_READ: u32 = 0x6f66_2900;
    /// 整数 stat 当前值读体（[FUN_6f037350()+0x78]）。
    pub const FN_STAT_READ: u32 = 0x6f03_9860;
    /// 整数 stat 差值写体（FUN_6f656da0 赏金支尾）。
    pub const FN_STAT_WRITE: u32 = 0x6f03_9900;
    /// life 归零直写体（E-0264 面⑤——非 vt+0x124 SetLife 路径）。
    pub const FN_LIFE_ZERO: u32 = 0x6f03_afb0;
    /// 造尸体体（FUN_6f65a140(…,0x502,1,0xffffffff)——CreateCorpse 真身）。
    pub const FN_CREATE_CORPSE: u32 = 0x6f63_0f20;
    /// 造尸 kind 码（E-0249 CreateUnit 工厂第 4 参同域）。
    pub const CORPSE_KIND: u32 = 0x502;
}

/// 内部键族（E-0257 Initialize/弹道存活；0xd019f 亦=死亡早警键=E-0247）。
pub mod chain_keys {
    /// 延迟伤害订阅键（Initialize+UnitDamagePoint 延迟域同键）。
    pub const KEY_DELAY: u32 = 0xd01c1;
    /// owner vt+8 注册键对（Initialize 尾；语义=E-0257 沿留⑧）。
    pub const KEY_OWNER_PAIR: u32 = 0xd0166;
    /// 弹道存活监视键（FUN_6f6b3550 "BulletDeathTime"；死亡早警同键）。
    pub const KEY_BULLET_LIFETIME: u32 = 0xd019f;
}

/// 门位（unit/ability 域）。
pub mod chain_gates {
    /// CAbilityAttack this+0x20 bit9（无目标继续门——Execute 首门）。
    pub const ABILITY_FLAG_0X200: u32 = 0x200;
    /// 掩码对关闭值（unit+0x6c&+0x70==0xffffffff=能力链关）。
    pub const MASK_CLOSED: u32 = 0xffff_ffff;
    /// 死亡旗标第二位（+0x5c|=0x100∪|=0x20）。
    pub const DEATH_FLAG_0X20: u32 = 0x20;
    /// 赏金门（unit+0x19 bit11）。
    pub const BOUNTY_GATE_0X800: u32 = 0x800;
    /// 资源支门（unit+0x19 bit9）。
    pub const RESOURCES_GATE_0X200: u32 = 0x200;
    /// +0x17 清位带（死亡处理器 ~0xc000）。
    pub const BYTE17_CLEAR_MASK: u8 = 0xc0;
}

// ===== 五通道计时域（E-0257 事实B；通道↔列名对位=沿留①不猜） =====

/// 通道字母承载（A..E；**语义命名未证**——dmgpt1/backSw1/cool1 对位=
/// E-0257 沿留①，本域不发明名字）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ChannelId {
    A,
    B,
    C,
    D,
    E,
}

impl ChannelId {
    /// 全通道（数组序）。
    pub const ALL: [ChannelId; 5] = [Self::A, Self::B, Self::C, Self::D, Self::E];

    /// 数组下标。
    pub fn index(self) -> usize {
        match self {
            ChannelId::A => 0,
            ChannelId::B => 1,
            ChannelId::C => 2,
            ChannelId::D => 3,
            ChannelId::E => 4,
        }
    }
}

/// 通道结构锚（值域/对象 vt 槽/setter VA——e0257.md 事实B 表逐格）。
pub const CHANNEL_ANCHORS: [(u32, u32, u32); 5] = [
    // (值域, 对象 vt 槽, setter)——A: 值 +0x9c/对象 +0x98/FUN_6f50ccd0
    (0x9c, 0x98, 0x6f50_ccd0),
    // B: +0xb0/+0xac/FUN_6f50cf20
    (0xb0, 0xac, 0x6f50_cf20),
    // C: +0xb8/+0xb4/FUN_6f50d390
    (0xb8, 0xb4, 0x6f50_d390),
    // D: +0xc0/+0xbc/FUN_6f50ceb0
    (0xc0, 0xbc, 0x6f50_ceb0),
    // E: +0xc8/+0xc4/FUN_6f50d1c0
    (0xc8, 0xc4, 0x6f50_d1c0),
];

/// 五通道计时域（每通道=due 时刻；`arm(now,value)`→due=now+value——
/// setter 换算体〔FUN_6f50afe0 族〕与取整步未档，**value=换算后值显式
/// 供给**；计时器本体（vt[0](value,1) 后的倒计时机械）=宿主时钟域）。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AttackTimers {
    due: [Option<f32>; 5],
    /// 最近一次 arm 的原始值（审计面——重臂值=运行期武器记录域）。
    last_value: [f32; 5],
}

impl AttackTimers {
    /// 布防（FUN_6f50ccd0 族共同形尾调 `(*obj_vt[0])(value,1)` 的机械面）。
    pub fn arm(&mut self, id: ChannelId, now: f32, value: f32) {
        self.due[id.index()] = Some(now + value);
        self.last_value[id.index()] = value;
    }

    /// 已布防值（None=未布防）。
    pub fn due(&self, id: ChannelId) -> Option<f32> {
        self.due[id.index()]
    }

    /// 最近 arm 原始值（审计面）。
    pub fn last_value(&self, id: ChannelId) -> f32 {
        self.last_value[id.index()]
    }

    /// 到期通道（due≤now；**序=字母序**——同刻多通道的引擎触发序未证，
    /// 宿主按证据自行排序；清布防=消费）。
    pub fn fire_due(&mut self, now: f32) -> Vec<ChannelId> {
        let mut fired = Vec::new();
        for id in ChannelId::ALL {
            if self.due[id.index()].is_some_and(|d| d <= now) {
                fired.push(id);
                self.due[id.index()] = None;
            }
        }
        fired
    }
}

// ===== 重调度站（E-0257 事实B「攻击发生→五通道重算」四体收口） =====

/// 重臂值供给（每通道换算后值——来源域=武器记录拷贝表 rec[0xb..0xd]/
/// [0x15..0x17]→值域；**逐通道对位未证=沿留①**，故按通道字母供给）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReArmValues {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
    pub e: f32,
}

impl ReArmValues {
    fn get(&self, id: ChannelId) -> f32 {
        match id {
            ChannelId::A => self.a,
            ChannelId::B => self.b,
            ChannelId::C => self.c,
            ChannelId::D => self.d,
            ChannelId::E => self.e,
        }
    }
}

/// 重调度站产出（journal 面）。
#[derive(Debug, Clone, PartialEq)]
pub struct RescheduleReport {
    /// 站体 VA。
    pub station: u32,
    /// 重臂通道（调用序）。
    pub armed: Vec<ChannelId>,
    /// 计数器/记账意图行（`+0xa8+=δ`/stat 读写/player 记录 +0x29c 域）。
    pub ledger: Vec<&'static str>,
}

/// 计时器对象在位门（owner+0x1e8=对象₁〔A/D 宿主〕/+0x1ec=对象₂〔C 宿主〕
/// ——FUN_6f509f90 族逐站判空后调 setter）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimerObjectPresence {
    /// owner+0x1e8（A/D 布防前置）。
    pub obj_1e8_present: bool,
    /// owner+0x1ec（C 布防前置）。
    pub obj_1ec_present: bool,
}

/// 攻击周期状态（单攻击者面；计数器=+0xa8/+0x94〔语义未证——偏移承载〕）。
#[derive(Debug, Clone, PartialEq)]
pub struct AttackCycleState {
    /// 五通道计时域。
    pub timers: AttackTimers,
    /// FUN_6f509f90 累计器（int += delta）。
    pub count_0xa8: i32,
    /// FUN_6f50a080 累计器（int += delta）。
    pub stat_0x94: i32,
    /// 停单旗（死亡处理器 vt+0x98 停单面—— halted 后命中站不再执行）。
    pub halted: bool,
    /// 攻击绑定目标（句柄/EntityId 整值；None=未绑定）。
    pub target: Option<u32>,
}

impl Default for AttackCycleState {
    fn default() -> Self {
        AttackCycleState {
            timers: AttackTimers::default(),
            count_0xa8: 0,
            stat_0x94: 0,
            halted: false,
            target: None,
        }
    }
}

impl AttackCycleState {
    /// **FUN_6f509f90**（攻击发生站）：`+0xa8 += delta` → thunk →
    /// owner+0x1e8≠0→重臂 A、D；owner+0x1ec≠0→重臂 C；B 无条件重臂
    /// （FUN_6f50cf20 thiscall）。E 不在本站。
    pub fn attack_happened(
        &mut self,
        now: f32,
        delta: i32,
        values: &ReArmValues,
        presence: TimerObjectPresence,
    ) -> RescheduleReport {
        self.count_0xa8 = self.count_0xa8.wrapping_add(delta);
        let mut armed = Vec::new();
        if presence.obj_1e8_present {
            self.timers.arm(ChannelId::A, now, values.get(ChannelId::A));
            armed.push(ChannelId::A);
            self.timers.arm(ChannelId::D, now, values.get(ChannelId::D));
            armed.push(ChannelId::D);
        }
        if presence.obj_1ec_present {
            self.timers.arm(ChannelId::C, now, values.get(ChannelId::C));
            armed.push(ChannelId::C);
        }
        self.timers.arm(ChannelId::B, now, values.get(ChannelId::B));
        armed.push(ChannelId::B);
        RescheduleReport {
            station: 0x6f50_9f90,
            armed,
            ledger: vec!["+0xa8 += delta"],
        }
    }

    /// **FUN_6f50a010**（stat 写站）：FUN_6f039860 读→FUN_6f039900 写
    /// delta→owner+0x1e8≠0→重臂 A→E（FUN_6f50d1c0）→FUN_6f50d240 尾。
    pub fn stat_write_happened(
        &mut self,
        now: f32,
        delta: i32,
        values: &ReArmValues,
        presence: TimerObjectPresence,
    ) -> RescheduleReport {
        self.stat_0x94 = self.stat_0x94.wrapping_add(delta);
        let mut armed = Vec::new();
        if presence.obj_1e8_present {
            self.timers.arm(ChannelId::A, now, values.get(ChannelId::A));
            armed.push(ChannelId::A);
        }
        self.timers.arm(ChannelId::E, now, values.get(ChannelId::E));
        armed.push(ChannelId::E);
        RescheduleReport {
            station: 0x6f50_a010,
            armed,
            ledger: vec![
                "stat read+write (FUN_6f039860/6f039900)",
                "FUN_6f50d240 tail",
            ],
        }
    }

    /// **FUN_6f50a080**（+0x94 累计站）：`+0x94 += delta`→owner+0x1e8≠0→
    /// 重臂 A→FUN_6f668890 玩家记录 +0x29c 域（FUN_6f50d040/d0d0 意图）。
    pub fn count_0x94_added(
        &mut self,
        now: f32,
        delta: i32,
        values: &ReArmValues,
        presence: TimerObjectPresence,
    ) -> RescheduleReport {
        self.stat_0x94 = self.stat_0x94.wrapping_add(delta);
        let mut armed = Vec::new();
        if presence.obj_1e8_present {
            self.timers.arm(ChannelId::A, now, values.get(ChannelId::A));
            armed.push(ChannelId::A);
        }
        RescheduleReport {
            station: 0x6f50_a080,
            armed,
            ledger: vec!["+0x94 += delta", "player record +0x29c (FUN_6f50d040/d0d0)"],
        }
    }

    /// **FUN_6f50cfa0**（全通道站）：1e8→A、D；1ec→C；玩家记录域；
    /// B；E（FUN_6f50d1c0(1)）；FUN_6f50d240 尾。
    #[allow(clippy::too_many_arguments)]
    pub fn full_recompute(
        &mut self,
        now: f32,
        values: &ReArmValues,
        presence: TimerObjectPresence,
    ) -> RescheduleReport {
        let mut armed = Vec::new();
        if presence.obj_1e8_present {
            self.timers.arm(ChannelId::A, now, values.get(ChannelId::A));
            armed.push(ChannelId::A);
            self.timers.arm(ChannelId::D, now, values.get(ChannelId::D));
            armed.push(ChannelId::D);
        }
        if presence.obj_1ec_present {
            self.timers.arm(ChannelId::C, now, values.get(ChannelId::C));
            armed.push(ChannelId::C);
        }
        self.timers.arm(ChannelId::B, now, values.get(ChannelId::B));
        armed.push(ChannelId::B);
        self.timers.arm(ChannelId::E, now, values.get(ChannelId::E));
        armed.push(ChannelId::E);
        RescheduleReport {
            station: 0x6f50_cfa0,
            armed,
            ledger: vec![
                "player record +0x29c (FUN_6f50d040(1)/d0d0)",
                "FUN_6f50d240 tail",
            ],
        }
    }

    /// 时钟推进（暂停=宿主不给新 now；到期通道按字母序返回——同刻多通道
    /// 引擎触发序未证）。
    pub fn tick(&mut self, now: f32) -> Vec<ChannelId> {
        self.timers.fire_due(now)
    }

    /// 停单（死亡处理器第一步 vt+0x98 面——halted 后 [`execute_attack`]
    /// 拒绝执行）。
    pub fn halt(&mut self) {
        self.halted = true;
    }
}

// ===== 死亡处理（FUN_6f656da0 七步全序；callee 级=E-0264 面⑤） =====

/// 死亡处理输入（运行期域显式供给）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeathProcessInputs {
    /// 垂死单位（句柄/EntityId 整值——GetTriggerUnit/GetDyingUnit 源对象）。
    pub dying: u32,
    /// 击杀源（攻击者句柄；None=无归因）。
    pub killer: Option<u32>,
    /// unit+0x19 旗（0x800=赏金门/0x200=资源支门——E-0264 面⑤）。
    pub flags_0x19: u32,
    /// 赏金读值（FUN_6f662900 哈希表读——运行期值）。
    pub bounty_gold: i32,
    /// 玩家资源 stat 当前值（FUN_6f039860 读面——显式供给）。
    pub bounty_stat_current: i32,
    /// 垂死单位订单队列计数（FUN_6f24bec0 +0x2b0 面）。
    pub dying_order_queue: u32,
}

/// 死亡处理 journal 行（七步内子行；步序=`trigger_events::DEATH_CHAIN_STEPS`）。
#[derive(Debug, Clone, PartialEq)]
pub enum DeathProcessOp {
    /// ①停单（vt+0x98+FUN_6f24bec0 订单队列移除 +0x2b0/+0x2b4）。
    HaltOrders { queue_removed: u32 },
    /// ②剥离带（FUN_6f358af0/vt+0x1cc(0xffff,0)/FUN_6f4713d0——意图面）。
    StripBuffs,
    /// ③赏金门关（+0x19&0x800 清）。
    BountyGateClosed,
    /// ③赏金支（读→当前→差值写；0x248 峰值=E-0264 面⑤注记）。
    BountyAwarded {
        read: i32,
        current: i32,
        written: i32,
    },
    /// ③资源支（+0x19&0x200→FUN_6f662960+FUN_6f23dac0(-x)——意图行，
    /// 资源域不在本刀）。
    ResourcesIntent,
    /// ④life 归零（FUN_6f03afb0 直写——E-0264 面⑤；非 vt+0x124 路径）。
    LifeZeroed { old: f32 },
    /// ⑤造尸（FUN_6f630f20=FUN_6f65a140(…,0x502,1,0xffffffff)+vt+0x8c(4,0,0)）。
    CorpseCreated { kind: u32 },
    /// ⑤腐化就绪位（+0x5c|=0x200——写方=死亡处理器侧=E-0247 域；
    /// 腐化触发体 FUN_6f67e8c0 为独立后续站）。
    DecayReadyBitSet,
    /// ⑥旗标（+0x5c|=0x100∪|=0x20；+0x17&=~0xc000）。
    DeathFlagsSet { flags_5c: u32 },
    /// ⑦三键发射契约（引擎序 0x80214→0x80235→0x80259——真分发归
    /// `tick_exec::emit_unit_death` 单一源）。
    EmitUnitDeath { keys: [u32; 3], killer: Option<u32> },
}

/// 死亡处理产出。
#[derive(Debug, Clone, PartialEq)]
pub struct DeathProcessReport {
    pub ops: Vec<DeathProcessOp>,
    /// 三键发射契约（键序=引擎序）。
    pub emission: DeathEmissionContract,
}

/// 三键发射契约（E-0263 引擎序；调用方持契约走 script 层单一源分发）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeathEmissionContract {
    /// 引擎序键（0x80214 owner 玩家桶→0x80235 单位自桶→0x80259 widget 面）。
    pub keys: [u32; 3],
    /// 垂死单位（事件源对象——GetTriggerUnit/GetDyingUnit 面）。
    pub dying: u32,
    /// 击杀源（GetKillingUnit 面；击杀源玩家对 [evt+0x2c/0x30]=归因域）。
    pub killer: Option<u32>,
}

/// 死亡处理器转录（七步全序；`target.damage.life` 已由管线落血——本函数
/// ④步按 FUN_6f03afb0 直写归零）。
pub fn death_process(
    inputs: &DeathProcessInputs,
    target: &mut AttackTargetFace,
) -> DeathProcessReport {
    let mut ops = Vec::new();
    // ①停单（队列移除+本面 halt 由调用方对攻击周期施加）。
    ops.push(DeathProcessOp::HaltOrders {
        queue_removed: inputs.dying_order_queue,
    });
    // ②剥离带（意图面）。
    ops.push(DeathProcessOp::StripBuffs);
    // ③赏金/资源支（+0x19 双门）。
    if inputs.flags_0x19 & chain_gates::BOUNTY_GATE_0X800 != 0 {
        let written = inputs.bounty_stat_current.wrapping_add(inputs.bounty_gold);
        ops.push(DeathProcessOp::BountyAwarded {
            read: inputs.bounty_gold,
            current: inputs.bounty_stat_current,
            written,
        });
    } else {
        ops.push(DeathProcessOp::BountyGateClosed);
    }
    if inputs.flags_0x19 & chain_gates::RESOURCES_GATE_0X200 != 0 {
        ops.push(DeathProcessOp::ResourcesIntent);
    }
    // ④life 归零（FUN_6f03afb0 直写）。
    let old = target.damage.life.value_78;
    target.damage.life.value_78 = 0.0;
    ops.push(DeathProcessOp::LifeZeroed { old });
    // ⑤尸体+腐化就绪位（+0x5c|=0x200——写方=死亡处理器侧；与⑥旗标同
    // dword 单源=承伤域 flags_0x5c，腐化域只镜像）。
    ops.push(DeathProcessOp::CorpseCreated {
        kind: chain_va::CORPSE_KIND,
    });
    target.damage.flags_0x5c |= decay_mod::FLAG_READY_0x200;
    target.decay.flags_5c = target.damage.flags_0x5c;
    ops.push(DeathProcessOp::DecayReadyBitSet);
    // ⑥旗标（0x100|0x20；+0x17 清位带）。
    target.damage.flags_0x5c |= rd::gates::FLAG_DEAD | chain_gates::DEATH_FLAG_0X20;
    target.decay.flags_5c = target.damage.flags_0x5c;
    ops.push(DeathProcessOp::DeathFlagsSet {
        flags_5c: target.damage.flags_0x5c,
    });
    // ⑦三键发射契约（引擎序单一源引用）。
    let keys_arr = [
        *trigger_events::death_emission_keys(true).first().unwrap(),
        *trigger_events::death_emission_keys(true).get(1).unwrap(),
        *trigger_events::death_emission_keys(true).get(2).unwrap(),
    ];
    ops.push(DeathProcessOp::EmitUnitDeath {
        keys: keys_arr,
        killer: inputs.killer,
    });
    DeathProcessReport {
        ops,
        emission: DeathEmissionContract {
            keys: keys_arr,
            dying: inputs.dying,
            killer: inputs.killer,
        },
    }
}

/// 腐化触发站（FUN_6f67e8c0 独立后续站——死亡处理器只置就绪位；本包装=
/// `unit_decay::decay_trigger` 单一源直通，DecayTime 常量运行期值显式）。
pub fn begin_decay(
    target: &mut AttackTargetFace,
    decay_time_value: f32,
    vt_8c_return: f32,
    journal: &mut Vec<DecayOp>,
) -> bool {
    target.decay.flags_5c = target.damage.flags_0x5c;
    decay_trigger(&mut target.decay, decay_time_value, vt_8c_return, journal)
}

// ===== 命中站（FUN_6f476f80 caseD_1 全式转录） =====

/// 目标解析（FUN_6f47ce80：掩码对 0xffffffff=关→无目标；无目标∧
/// !flag0x200→静默返；flag0x200→带空目标继续）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TargetResolution {
    /// 静默返回（零伤害零 journal 伤害行）。
    SilentReturn,
    /// 无目标继续（flag0x200 置——命中路径走到应用门即止）。
    NoTargetContinue,
    /// 目标在场（FUN_6f044150 走查产物=显式输入）。
    Target(u32),
}

/// 目标解析纯函数。
pub fn resolve_target(
    masks_closed: bool,
    walker_target: Option<u32>,
    ability_flag_0x200: bool,
) -> TargetResolution {
    if masks_closed {
        // 掩码对==0xffffffff：走查体不被咨询。
        return if ability_flag_0x200 {
            TargetResolution::NoTargetContinue
        } else {
            TargetResolution::SilentReturn
        };
    }
    match walker_target {
        Some(t) => TargetResolution::Target(t),
        None => {
            if ability_flag_0x200 {
                TargetResolution::NoTargetContinue
            } else {
                TargetResolution::SilentReturn
            }
        }
    }
}

/// miss 三源输入（闪避能力链+第二判定〔体未取=沿留③〕+ChanceToMiss 随机门
/// 抽签结果〔FUN_6f675f70 对常量比较=宿主供给布尔〕+双方地形高）。
#[derive(Debug, Clone, PartialEq)]
pub struct MissInputs {
    /// 受击方闪避能力链（`attack_exec::evasion_check` 单一源消费）。
    pub evasion_abilities: Vec<EvasionAbility>,
    /// 第二判定命中（FUN_6f46ef50 体未取——显式输入）。
    pub second_check_hit: bool,
    /// ChanceToMiss 随机门结果（rand<常量 比较的宿主侧布尔）。
    pub chance_to_miss_draw_ge: bool,
    /// 攻击方地形高（h1）。
    pub attacker_height: f32,
    /// 受击方地形高（h2）。
    pub defender_height: f32,
}

impl Default for MissInputs {
    fn default() -> Self {
        MissInputs {
            evasion_abilities: Vec::new(),
            second_check_hit: false,
            chance_to_miss_draw_ge: false,
            attacker_height: 0.0,
            defender_height: 0.0,
        }
    }
}

/// 攻击执行输入（E-0257 Execute 实参域+运行期显式供给）。
#[derive(Debug, Clone, PartialEq)]
pub struct AttackExecuteInputs<'a> {
    /// 攻击者（句柄/EntityId 整值——伤害包源对象）。
    pub attacker: u32,
    /// unit+0x22&1（远程位——flags 0x100/0x180 分派）。
    pub ranged_bit: bool,
    /// 掩码对关闭（unit+0x6c&+0x70==0xffffffff）。
    pub masks_closed: bool,
    /// 能力链走查目标（FUN_6f044150 产物——显式输入）。
    pub walker_target: Option<u32>,
    /// this+0x20&0x200（无目标继续门）。
    pub ability_flag_0x200: bool,
    /// 武器槽（+0x2b8 当前索引选——`weapon_index` 定槽）。
    pub weapon: &'a WeaponSlotInputs,
    /// 武器索引（this+0x2b8——Execute 暂存/还原面）。
    pub weapon_index: i32,
    /// miss 三源输入。
    pub miss: MissInputs,
    /// 投掷旗（caseD_1 param_1——弹道生成条件之一；case 4 恒真）。
    pub missile_flag: bool,
    /// 应用门读数（FUN_6f6620e0(target,packet)==0 才落承伤；体未档）。
    pub apply_gate_open: bool,
    /// 效果带应答态（case 2/3/5/6/7/8——FUN_6f662xxx 六槽查询派发带内
    /// 能力 vt+槽 应答；产品=显式输入）。
    pub effect_band_handled: bool,
    /// 死亡处理输入（致死时消费）。
    pub death: DeathProcessInputs,
}

/// 武器槽输入（E-0257 来源拷贝表 rec 索引钉定；i∈{0,1}）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeaponSlotInputs {
    /// dice（rec[0xe]→+0x88+i*4）。
    pub dice: i32,
    /// sides（rec[0xf]→+0x94+i*4）。
    pub sides: i32,
    /// plus 分量一（rec[0x10]→+0xa0+i*4）。
    pub plus_a: f32,
    /// plus 分量二（+0xac+i*4——**来源域未证=E-0257 沿留②**，显式供给）。
    pub plus_b: f32,
    /// 武器类型（rec[0x11]→+0xdc+i*4；{1,4}=已证命中路径）。
    pub weapon_type: i32,
    /// 武器声槽（rec[0x12]→+0xe8+i*4——伤害包 weapontype 域）。
    pub weapon_sound: u32,
}

impl WeaponSlotInputs {
    /// 掷算四参（`attack_exec::WeaponRollParams` 形）。
    pub fn roll_params(&self) -> WeaponRollParams {
        WeaponRollParams {
            dice: self.dice,
            sides: self.sides,
            plus: self.plus_a + self.plus_b,
        }
    }
}

/// 攻击目标面（承伤域+腐化域；flags_5c 双域同步=死亡处理内置）。
#[derive(Debug, Clone, PartialEq)]
pub struct AttackTargetFace {
    /// 目标句柄（事件行源对象）。
    pub handle: u32,
    /// 承伤域（`receive_damage` 单一源状态像）。
    pub damage: UnitDamageState,
    /// 腐化域（`unit_decay` 状态像——flags_5c 与承伤域同 dword）。
    pub decay: DecayUnitState,
}

/// 攻击链 journal 行。
#[derive(Debug, Clone, PartialEq)]
pub enum AttackChainOp {
    /// 静默返回（无目标∧!flag0x200）。
    SilentReturn,
    /// 目标解析产物。
    TargetResolved { resolution: TargetResolution },
    /// 掷算产物（FUN_6f47b230——负值归零后；引擎序=switch 前恒发）。
    DamageRolled { outcome: RollOutcome },
    /// 伤害包构造（FUN_6f685690：dt=0x10 字面量/attacktype=构造器 0；
    /// 引擎序=switch 前恒发〔E-0257 增补一 case dump 判读——default 分支
    /// 亦先发包后零动作〕）。
    PacketBuilt {
        flags: u32,
        dt: u32,
        weapon_type: u32,
        attack_type: u32,
    },
    /// 武器 switch 分派（`this[0xdc+i*4]`）。
    WeaponSwitch { wtype: i32 },
    /// 效果派发骨架（case 2/3/5/6/7/8——FUN_6f662xxx 六体=能力带
    /// 0x1b..0x29 六槽查询派发；handled=带内能力应答态，产品=显式
    /// 供给；false→回退〔FUN_6f479xxx=效果对象重挂+引用转移〕）。
    EffectDispatched {
        wtype: i32,
        slot: u32,
        handled: bool,
    },
    /// default 分支（0 等——已证零动作）。
    DefaultNoDamage { wtype: i32 },
    /// miss 三源判定（FUN_6f6b7160）。
    MissGate { missed: bool },
    /// Miss 飘字（FUN_6f6b8c00——missed 真臂；零承伤）。
    MissText,
    /// 弹道生成（FUN_6f6ba7b0——呈现逻辑面；飞行积分=沿留④；
    /// 键/类型=FUN_6f66ea60(1) 选择）。
    MissileSpawn { key: u32, mtype: u32 },
    /// 应用门（FUN_6f6620e0；闭=零承伤）。
    ApplyGate { open: bool },
    /// 承伤管线拒绝（`receive_damage` Err 面——含已死防线 DeadGate）。
    PipelineRefused { blocked: DamageBlocked },
    /// 承伤管线落血成功。
    PipelineApplied {
        applied: f32,
        final_amount: f32,
        life_after: f32,
        death: crate::entity_store::DeathGateOutcome,
    },
    /// 死亡处理七步（致死时）。
    DeathProcessed { ops: Vec<DeathProcessOp> },
}

/// 攻击链事件行（脚本/实体/呈现一致状态供给面）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AttackChainEvent {
    /// 命中（源=攻击者——GetEventDamageSource 面；量=管线 applied）。
    Damaged {
        attacker: u32,
        target: u32,
        amount: f32,
    },
    /// 未命中（零伤害）。
    Missed { attacker: u32, target: u32 },
    /// 死亡（垂死=GetTriggerUnit/GetDyingUnit 面；killer=GetKillingUnit 面；
    /// keys=三键引擎序）。
    Death {
        dying: u32,
        killer: Option<u32>,
        keys: [u32; 3],
    },
}

/// 命中站产出。
#[derive(Debug, Clone, PartialEq)]
pub enum AttackOutcome {
    /// 静默返回。
    SilentReturn,
    /// 效果分支（case 2/3/5/6/7/8 骨架——伤害包已发、不进承伤；深域=
    /// 装配/效果/回退三段 FUN_6f3f8xx/FUN_6f662xxx/FUN_6f479xxx 体族
    /// 未逐句，结构化不静默）。
    EffectBranch {
        wtype: i32,
        slot: u32,
        handled: bool,
    },
    /// default 分支零动作（已证——伤害包已发、零承伤）。
    DefaultNoDamage { wtype: i32 },
    /// miss（零承伤）。
    Missed,
    /// 应用门闭（含无目标+flag0x200 形——FUN_6f6620e0 拒）。
    ApplyGateClosed,
    /// 承伤管线拒绝（重复伤害/免疫/格挡等——`DamageBlocked` 面）。
    PipelineRefused { blocked: DamageBlocked },
    /// 命中落血（`death`=跨越三态）。
    Hit {
        applied: f32,
        life_after: f32,
        death: crate::entity_store::DeathGateOutcome,
    },
}

/// 命中站报告。
#[derive(Debug, Clone, PartialEq)]
pub struct AttackExecuteReport {
    pub ops: Vec<AttackChainOp>,
    pub events: Vec<AttackChainEvent>,
    pub outcome: AttackOutcome,
    /// 致死时的死亡处理产出（含三键发射契约）。
    pub death: Option<DeathProcessReport>,
}

/// 命中站（FUN_6f476f80 caseD_1 全式； halted 攻击者拒绝执行=停单面）。
///
/// 序：目标解析（掩码对+flag0x200 门）→武器 switch（{1,4}→命中路径/
/// 2/3/5/6/7/8→结构化 Unsupported/default→零动作）→miss 三源→
/// 〔missed→MissText 零承伤〕→弹道生成 journal→应用门→掷算→伤害包
/// （dt=0x10/attacktype=0/flags 按远程位/weapontype=武器声槽）→
/// 承伤管线（`receive_damage` 单一源）→致死→死亡处理七步。
#[allow(clippy::too_many_arguments)]
pub fn execute_attack(
    inputs: &AttackExecuteInputs<'_>,
    cycle: &AttackCycleState,
    target: Option<&mut AttackTargetFace>,
    globals: &mut RuntimeGlobals,
    gameplay: &dyn GamePlaySource,
    rd_inputs: &ReceiveDamageInputs,
    modifiers: &mut [&mut dyn DamageModifier],
    draws: &mut dyn Iterator<Item = u64>,
) -> AttackExecuteReport {
    let mut ops = Vec::new();
    let mut events = Vec::new();
    // 停单门（死亡处理器 vt+0x98 面——模型承载：halted 后不执行）。
    if cycle.halted {
        return AttackExecuteReport {
            ops,
            events,
            outcome: AttackOutcome::SilentReturn,
            death: None,
        };
    }
    // 目标解析（FUN_6f47ce80 掩码对+Execute 首门）。
    let resolution = resolve_target(
        inputs.masks_closed,
        inputs.walker_target,
        inputs.ability_flag_0x200,
    );
    ops.push(AttackChainOp::TargetResolved { resolution });
    match resolution {
        TargetResolution::SilentReturn => {
            ops.push(AttackChainOp::SilentReturn);
            return AttackExecuteReport {
                ops,
                events,
                outcome: AttackOutcome::SilentReturn,
                death: None,
            };
        }
        _ => {}
    }
    // 掷算+伤害包（FUN_6f47b230/FUN_6f685690——E-0257 增补一 case dump
    // 判读：引擎序=switch 前恒发；caseD_1 只做 miss/应用门/承伤）。
    let outcome_roll = get_damage_amount(&inputs.weapon.roll_params(), globals.cap_6fbb81d8, draws);
    ops.push(AttackChainOp::DamageRolled {
        outcome: outcome_roll,
    });
    let amount = match outcome_roll {
        RollOutcome::Rolled(v) => v,
        // dice≤0 告警臂/BogusZero 与 >16 结构化臂：零伤害面（不猜值）。
        RollOutcome::BogusZero => 0.0,
        RollOutcome::NormalApproxUnclosed { .. } => {
            // 结构化未闭合：不落承伤（零伤害+未支持注记=DamageRolled 行
            // 承载未闭合态）。
            return AttackExecuteReport {
                ops,
                events,
                outcome: AttackOutcome::ApplyGateClosed,
                death: None,
            };
        }
    };
    let flags = damage_flags(inputs.ranged_bit);
    ops.push(AttackChainOp::PacketBuilt {
        flags,
        dt: 0x10,
        weapon_type: inputs.weapon.weapon_sound,
        attack_type: 0,
    });
    // 武器 switch（this[0xdc+i*4]）。
    let wtype = inputs.weapon.weapon_type;
    ops.push(AttackChainOp::WeaponSwitch { wtype });
    match wtype {
        1 | 4 => {} // caseD_1 命中路径（case 4=param_1 恒 1 投掷旗）。
        2 | 3 | 5 | 6 | 7 | 8 => {
            // 效果派发骨架（FUN_6f662xxx 六槽查询派发；handled=带内能力
            // 应答显式供给；false→回退 FUN_6f479xxx 形）。
            let slot = effect_case_slot(wtype).expect("slot table");
            ops.push(AttackChainOp::EffectDispatched {
                wtype,
                slot,
                handled: inputs.effect_band_handled,
            });
            return AttackExecuteReport {
                ops,
                events,
                outcome: AttackOutcome::EffectBranch {
                    wtype,
                    slot,
                    handled: inputs.effect_band_handled,
                },
                death: None,
            };
        }
        _ => {
            // default 分支=已证零动作（伤害包已发、零承伤）。
            ops.push(AttackChainOp::DefaultNoDamage { wtype });
            return AttackExecuteReport {
                ops,
                events,
                outcome: AttackOutcome::DefaultNoDamage { wtype },
                death: None,
            };
        }
    }
    // miss 三源（FUN_6f6b7160——目标在场与否不影响判定序）。
    let evasion_hit = missed_precheck(&inputs.miss);
    let is_missed = missed(
        evasion_hit,
        inputs.miss.second_check_hit,
        inputs.miss.chance_to_miss_draw_ge,
        inputs.miss.attacker_height,
        inputs.miss.defender_height,
    );
    ops.push(AttackChainOp::MissGate { missed: is_missed });
    if is_missed {
        ops.push(AttackChainOp::MissText);
        if let Some(t) = &target {
            events.push(AttackChainEvent::Missed {
                attacker: inputs.attacker,
                target: t.handle,
            });
        }
        return AttackExecuteReport {
            ops,
            events,
            outcome: AttackOutcome::Missed,
            death: None,
        };
    }
    // 弹道生成（目标在场∧〔投掷旗∨case 4 恒投掷〕——呈现逻辑面；
    // FUN_6f66ea60(1) 类型选择；case 4=param_1 恒 1=E-0257 增补一
    // case dump 直证）。
    let missile_flag = inputs.missile_flag || wtype == 4;
    if missile_flag {
        if let Some(t) = &target {
            let (key, mtype) = if rd_inputs.q_66ea60_nonzero {
                (chain_va::MISSILE_KEY_ISPR, 2)
            } else {
                (chain_va::MISSILE_KEY_ALT, 1)
            };
            ops.push(AttackChainOp::MissileSpawn { key, mtype });
            let _ = t;
        }
    }
    // 应用门（FUN_6f6620e0=能力带第七槽 vt+0x154 查询派发——六效果槽
    // 0x13c..0x150 同族；无目标+flag0x200 形=门闭）。
    let gate_open = inputs.apply_gate_open && target.is_some();
    ops.push(AttackChainOp::ApplyGate { open: gate_open });
    if !gate_open {
        return AttackExecuteReport {
            ops,
            events,
            outcome: AttackOutcome::ApplyGateClosed,
            death: None,
        };
    }
    let target = target.unwrap();
    // 伤害包（FUN_6f685690：dt=0x10 字面量；attacktype=构造器 0——覆写站
    // 在 native 入口不在 Execute 路径；amount=switch 前掷算值）。
    let mut packet = WidgetDamageData::new(
        UnitRef::new(inputs.attacker),
        inputs.weapon.weapon_sound,
        flags,
        amount,
        0x10,
        0,
    );
    // 承伤管线（vt+0x120=CUnit::ReceiveDamage——单一源）。
    match rd_receive_damage(
        &mut target.damage,
        globals,
        gameplay,
        rd_inputs,
        modifiers,
        &mut packet,
    ) {
        Err(refused) => {
            ops.push(AttackChainOp::PipelineRefused {
                blocked: refused.blocked.clone(),
            });
            AttackExecuteReport {
                ops,
                events,
                outcome: AttackOutcome::PipelineRefused {
                    blocked: refused.blocked,
                },
                death: None,
            }
        }
        Ok(applied) => {
            ops.push(AttackChainOp::PipelineApplied {
                applied: applied.applied,
                final_amount: applied.final_amount,
                life_after: target.damage.life.value_78,
                death: applied.death,
            });
            events.push(AttackChainEvent::Damaged {
                attacker: inputs.attacker,
                target: target.handle,
                amount: applied.applied,
            });
            // 致死→死亡处理七步（E-0247 跨越 Died 支）。
            let death_report = if applied.death == crate::entity_store::DeathGateOutcome::Died {
                let report = death_process(&inputs.death, target);
                events.push(AttackChainEvent::Death {
                    dying: target.handle,
                    killer: inputs.death.killer,
                    keys: report.emission.keys,
                });
                ops.push(AttackChainOp::DeathProcessed {
                    ops: report.ops.clone(),
                });
                Some(report)
            } else {
                None
            };
            AttackExecuteReport {
                ops,
                events,
                outcome: AttackOutcome::Hit {
                    applied: applied.applied,
                    life_after: target.damage.life.value_78,
                    death: applied.death,
                },
                death: death_report,
            }
        }
    }
}

/// miss 前置（源①闪避总站——`atk::evasion_check` 单一源）。
fn missed_precheck(miss: &MissInputs) -> bool {
    atk::evasion_check(&miss.evasion_abilities)
}

/// 停止/替换订单控制（E-0250 沿留⑨——取消/替换/排队全形状未证：
/// 结构化拒面，不静默）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderControlUnsupported {
    /// stop（0xd0005 引擎特殊值——攻击域取消语义未证）。
    Stop,
    /// 替换订单（攻击中换目标/换订单的取消边界未证）。
    Replace,
}

impl OrderControlUnsupported {
    /// 稳定名（journal 面）。
    pub fn name(self) -> &'static str {
        match self {
            OrderControlUnsupported::Stop => "stop-order cancel semantics unproven (E-0250 沿留⑨)",
            OrderControlUnsupported::Replace => "order replace semantics unproven (E-0250 沿留⑨)",
        }
    }
}

/// 追击边界行（距离门站未证——本链不判定距离不产移动；追击=调用方经
/// 移动接口推进，`world_runtime::motion_exec` 单一源）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChaseGap {
    /// 攻击者。
    pub attacker: u32,
    /// 目标（失效=无目标解析产物时 None）。
    pub target: Option<u32>,
    /// 边界注记（恒定文案——距离门站未证）。
    pub note: &'static str,
}

impl ChaseGap {
    /// 恒定注记（不承载距离值——射程比较体未取证）。
    pub const NOTE: &'static str =
        "attack range gate station unproven — chase via motion interface (host-side)";
}

// ===== E-0257 增补一（2026-11-20 w43 R2：case dump 判读+e0257g 六批） =====

/// 效果 case→能力施加槽表（FUN_6f662xxx 六体同构唯一差异——case dump
/// 直证；每体=能力带 0x1b..0x29 迭代〔vt+0x138 kind 匹配→vt+槽
/// 施加(param_1,param_2)〕，FUN_6f044150 能力对象遍历+obj[10]&obj[9]
/// 失效检测；与 caseD_1 应用门 FUN_6f6620e0 的 vt+0x154 同族七槽）。
pub const EFFECT_CASE_SLOTS: &[(i32, u32)] = &[
    (2, 0x150), // FUN_6f6624a0
    (3, 0x140), // FUN_6f662220
    (5, 0x14c), // FUN_6f662400
    (6, 0x148), // FUN_6f6622c0
    (7, 0x144), // FUN_6f662360
    (8, 0x13c), // FUN_6f662180
];

/// caseD_1 应用门槽（FUN_6f6620e0——第七槽；e0278e 定谳能力带查询派发）。
pub const APPLY_GATE_SLOT_154: u32 = 0x154;

/// 效果 case 槽查询（表未含=非效果 case）。
pub fn effect_case_slot(wtype: i32) -> Option<u32> {
    EFFECT_CASE_SLOTS
        .iter()
        .find(|(w, _)| *w == wtype)
        .map(|(_, s)| *s)
}

/// 属性加成换算名表（FUN_6f50afe0 族五体——E-0257 沿留①勘正：非计时
/// 通道换算，=英雄属性→战斗数值加成；名串引擎原文）。
pub const ATTR_BONUS_KEYS: &[(&str, u32, &[&str])] = &[
    /// FUN_6f50afe0（"StrAttackBonus"——力量→攻击加成；FUN_6f50b4c0
    /// 中间体）。
    ("力量→攻击", 0x6f50_afe0, &["StrAttackBonus"]),
    /// FUN_6f50b030（敏捷→攻击速度加成；域 [this+0xe4]→FUN_6f039860
    /// 代理解析）。
    ("敏捷→攻速", 0x6f50_b030, &["AgiAttackSpeedBonus"]),
    /// FUN_6f50b0b0（敏捷→防御=基础+加成两名串连读）。
    (
        "敏捷→防御",
        0x6f50_b0b0,
        &["AgiDefenseBase", "AgiDefenseBonus"],
    ),
    /// FUN_6f50b3c0（敏捷→移动加成）。
    ("敏捷→移动", 0x6f50_b3c0, &["AgiMoveBonus"]),
    /// FUN_6f50b2a0（智力→魔法加成；域 [this+0xdc] 双读）。
    ("智力→魔法", 0x6f50_b2a0, &["IntManaBonus"]),
];

/// 属性加成名→体锚查询（换算骨架：按名查=FUN_6f02a4b0 Profile 域，
/// 数值=运行期面显式供给——不伪造）。
pub fn attr_bonus_anchor(name: &str) -> Option<u32> {
    ATTR_BONUS_KEYS
        .iter()
        .find(|(_, _, names)| names.contains(&name))
        .map(|(_, va, _)| *va)
}

/// Execute 上游两站（procedure_callers 直证）。
pub const EXECUTE_CALLERS: &[u32] = &[0x6f47_ce80, 0x6f4e_ded0];

/// 攻击到期发射体（E-0257 增补二定谳：[this+0x30] owner 惰建→
/// [owner+0x1e8]≠0 门→FUN_6f479450 武器槽选择→槽<3→
/// Execute(p1,slot,**1**,0,0,0)——param_3=1=远程 flags 0x180 支）。
pub const FN_ATK_DUE_LAUNCHER: u32 = 0x6f4e_ded0;
/// 订单 id 分发器（FUN_6f47cec0：[param_1+8]∈0xd0002..0xd02a4→
/// 30+ 臂各处理器返 1/default 返 0；**callers=[]**=间接调用〔vt/生成
/// 器——E-0256 12 事件类同判〕；上游沿留）。
pub const FN_ORDER_DISPATCH: u32 = 0x6f47_cec0;
/// 分发器攻击臂（0xd01b1→FUN_6f47ce80〔远程位判定〕→Execute——
/// 与 FN_ATK_DUE_LAUNCHER 并立的双进入路径之一；0xd0196 运动键
/// 〔E-0250/E-0284 G7〕→FUN_6f47bbe0(1) 邻臂互证）。
pub const ORDER_DISPATCH_ATK_ARM: u32 = 0xd01b1;
/// 武器槽选择体（E-0257 增补三全式：两槽迭代〔E-0269 FUN_6f47c060
/// 有效体复用〕+TFT 版本门 DAT_6fb592f0+自目标双旗〔目标 vt+0x1c==
/// FUN_6f667470→+0x15c/+0x158〕→武器卡≠1→FUN_6f68aa30 门→选中返
/// {slot,0}；失败码族 0xdd/0x36/0xbc——门体四体沿留显式输入）。
pub const FN_WEAPON_SLOT_SELECT: u32 = 0x6f47_9450;
/// 效果装配公共尾（owner 解析→vt+0x2c4/0x2c8/0x2cc/0x2d0 四虚槽
/// 连调→FUN_6f3ff2e0(owner,owner,&out)）。
pub const FN_EFFECT_TAIL: u32 = 0x6f3f_6cc0;
/// 装配族两基体（六 case 收敛——增补三定谳：FUN_6f3f8930 承
/// case2/5/6/7〔case5=直通/case6·7=+0x7c..0x88 前缀〕；
/// FUN_6f3f6a50·6f6a00 承 case3/8〔case8=+0x94..0x9c 三零元，
/// a/b=Execute 内 0x200 位分流对〕）。
pub const EFFECT_ASSEMBLY_BASES: &[u32; 3] = &[0x6f3f_8930, 0x6f3f_6a50, 0x6f3f_6a00];
/// 攻击允许位掩码瀑布门（E-0257 增补四：FUN_6f68aa30——ECX=
/// [`FN_BITS_ASSEMBLER`] 组装位串〔寄存器参，Ghidra cdecl 渲染不可
/// 见〕→FUN_6f68c7b0 归一化交→位段缺→返回码族；全过=0。行为转录=
/// `attack_exec::attack_gate_waterfall`；尾体三件体未取=显式输入）。
pub const FN_ATTACK_GATE_WATERFALL: u32 = 0x6f68_aa30;
/// 攻击条件位组装体（FUN_6f691240：自目标大位串——[this+0x248]
/// 三位段〔0x20→0x20000000/8→0x8000000/0x80→0x80000000〕+
/// [this+0x33]∈A..Z→0x400000+0x1000000 族〔真值 0x1000000/0x2000000
/// ——select 惯用式直算，勘正②③〕；非自目标→vt+0x114/0x13c 小位串。
/// 行为转录=`attack_exec::assemble_attack_bits`）。
pub const FN_BITS_ASSEMBLER: u32 = 0x6f69_1240;
/// 瀑布门返回码族（FUN_6f68aa30 全臂字面量，raw 直算：0=允许/0xdd
/// 无能力位/0xcd 资源门/0x72/0x5c/0x96/0x97/0x98/0x9b/0x9c/0x9d/0x9e
/// 位段缺族；0x74=位段一变体臂字面量〔raw `(-c&0xffffffdc)+0x98`=
/// −36+152=116——e0257j 摘要 0x9c 为判读笔误，勘正①〕。0x74/0x96/
/// 0x9b/0x97/0x9d/0x9e=变体臂字面量〔uVar3≡mask 恒等+变体判定位皆属
/// 其位段⇒结构不可达，可达族=0/0xdd/0x98/0x5c/0x9c/0x72/0xcd/子门值——
/// 见 `attack_exec::attack_gate_waterfall`〕。0x36/0xbc=槽选择体双旗码/
/// 0xf=目标旗覆写值——非本门返回）。
pub const ATTACK_GATE_CODES: &[u32] = &[
    0x00, 0x5c, 0x72, 0x74, 0x96, 0x97, 0x98, 0x9b, 0x9c, 0x9d, 0x9e, 0xcd, 0xdd,
];
