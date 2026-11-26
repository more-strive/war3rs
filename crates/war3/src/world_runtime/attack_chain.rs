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
//! （E-0257 增补一：六槽查询派发形状；**增补三/四消费 2026-11-23 R27**：
//! 装配族〔两基体+五前缀〕+公共尾+发布体已逐句转录=[`assemble_effect`]，
//! 基体 B′ FUN_6f3f6a00/尾 FUN_6f3f88b0/记录表 FUN_6f3fa750/坐标合成
//! FUN_6f66edb0/owner 回退 FUN_6f038ae0 五体亦已转录（**R31**，e0257k #4..#8
//! asm）；效果带派发/回退两段仍未逐句）；到期发射体 [`attack_due_launch`]（FUN_6f4eded0：
//! owner+0x1e8 门→[`atk::weapon_slot_select`]→槽<3→Execute）；弹道飞行积分不实现（沿留④）；距离门/追击不
//! 判定（站未证——移动接口归宿主）；应用门 FUN_6f6620e0=能力带第七槽
//! vt+0x154 查询派发（e0278e 定谳）读数显式输入；运行期常量（cap/DA/
//! DecayTime/赏金表/DamageBonus）全显式供给不伪造；stop/replace 订单=
//! [`OrderControlUnsupported`]。

use crate::script_runtime::trigger_events;
use crate::world_runtime::attack_exec::{
    self as atk, damage_flags, get_damage_amount, missed, EvasionAbility, RollOutcome,
    WeaponRollParams,
};
use crate::world_runtime::attack_tail_slots::{tail_vt_slots, TailVtSlotsFace};
use crate::world_runtime::damage::{UnitRef, WidgetDamageData};
use crate::world_runtime::receive_damage::{
    self as rd, receive_damage as rd_receive_damage, DamageBlocked, DamageModifier, GamePlaySource,
    ReceiveDamageInputs, RuntimeGlobals, UnitDamageState,
};
use crate::world_runtime::softfloat::soft_add;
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
    /// 效果装配输入（case 2/3/5/6/7/8 臂：前缀→基体→公共尾→发布体——
    /// [`assemble_effect`]；引擎序先于能力带派发）。
    pub effect: EffectAssemblyInputs,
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
    /// 效果装配（case 2/3/5/6/7/8 臂：per-case 前缀→基体→公共尾→发布体——
    /// E-0257 增补三/四消费；引擎序在能力带派发之前；`writes`=效果对象域写
    /// 数；`unsupported`=库内无体面〔基体 B′/尾 FUN_6f3f88b0/owner 面缺省〕）。
    EffectAssembled {
        path: EffectAssemblyPath,
        writes: u32,
        unsupported: Option<EffectAssemblyUnsupported>,
    },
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
    /// 效果分支（case 2/3/5/6/7/8 骨架——伤害包已发、不进承伤；装配段已逐句
    /// （见 [`AttackChainOp::EffectAssembled`]），能力带派发/回退两段体族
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
            // 效果装配（E-0257 增补三/四：构造器→前缀→基体→公共尾→发布体——
            // dump 6f476f80 L146..L370 引擎序先于能力带派发 FUN_6f662xxx）。
            let assembly = assemble_effect(wtype, &inputs.effect);
            ops.push(AttackChainOp::EffectAssembled {
                path: assembly.path,
                writes: assembly.writes.len() as u32,
                unsupported: assembly.unsupported,
            });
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
/// 武器槽选择体（E-0257 增补三全式——行为落码 2026-11-23 R27：
/// [`atk::weapon_slot_select`]：两槽迭代〔E-0269 FUN_6f47c060 有效体
/// [`atk::weapon_slot_valid`]〕+TFT 版本门 DAT_6fb592f0+自目标双旗〔目标
/// vt+0x1c==FUN_6f667470→+0x15c/+0x158〕→武器卡≠1→FUN_6f68aa30 门→选中返
/// {slot,0}；失败码族 0xdd/0x36/0xbc+门体返码；R29 asm 勘正=门 ECX 取位组装
/// 〔ECX=目标〕返值、EDX=武器卡，复查门 EDX=归一化 OR 累积）。
pub const FN_WEAPON_SLOT_SELECT: u32 = 0x6f47_9450;
/// 效果装配公共尾（行为落码 [`effect_tail`]：owner 解析→四虚槽序 vt+0x2d0()→
/// vt+0x2cc(r1)→vt+0x2c4/vt+0x2c8〔栈弹跳出参区〕→FUN_6f3ff2e0〔六参
/// {owner,owner,B1,A1,r2,r1}——R33 增补六 C2 对位真算〕；四槽目标体
/// `0x6f47b870/b4d0/b4a0/b4f0`+三查表体 6f3256c0/670/6f0 转录=``attack_tail_slots``）。
pub const FN_EFFECT_TAIL: u32 = 0x6f3f_6cc0;
/// 装配族两基体（六 case 收敛——增补三定谳：FUN_6f3f8930 承
/// case2/5/6/7〔case5=直通/case6·7=+0x7c..0x88 前缀〕；
/// FUN_6f3f6a50·6f6a00 承 case3/8〔case8=+0x94..0x9c 三零元，
/// a/b=Execute 内 0x200 位分流对〕；6f6a00 已转录=R31 [`effect_base_b_prime`]）。
pub const EFFECT_ASSEMBLY_BASES: &[u32; 3] = &[0x6f3f_8930, 0x6f3f_6a50, 0x6f3f_6a00];
/// 效果发布体（行为落码 [`effect_publish`]）。
pub const FN_EFFECT_PUBLISH: u32 = 0x6f3f_f2e0;
/// 攻击允许位掩码瀑布门（E-0257 增补四：FUN_6f68aa30——行为落码
/// [`atk::attack_gate`]：ECX=位掩码〔寄存器参，Ghidra 渲染不可见〕→
/// FUN_6f68c7b0 归一化交→位段缺→返回码；全过=0；增补五 asm〔R29〕：归一化实参=
/// EDX 旗、交值=掩码∧n(旗)、`RET 0x10` 四栈参）。
pub const FN_ATTACK_GATE_WATERFALL: u32 = 0x6f68_aa30;
/// 攻击条件位组装体（FUN_6f691240——行为落码 [`atk::attack_bits_assemble`]：
/// 对象为单位〔vt+0x1c==0x2b773375〕大位串——`byte[+0x20]&8`/`[+0x5c]&0x100`/
/// `[+0x248]` 低字节 bit5/bit3/bit7 三位段/`byte[+0x33]` 两支（'Z' 分界）+
/// `[+0x24c]` 整字；否则 vt+0x114/+0x13c 小位串。R33 增补六 E 面 asm 全式
/// 复核：`byte[+0x33]` 只分两支且 `'A'..='Z'→0x400000`、其余→0x800000 维持
/// R27 判——**增补六摘要「≤'Z'→0x800000」极性与 asm 反向**（CMOVNZ 语义同
/// 段内 bit5/3/7 三处），勘正候选归 e0257.md 注记八）。
pub const FN_BITS_ASSEMBLER: u32 = 0x6f69_1240;
/// 瀑布门**可达**字面返回码族（raw e0257m #5 asm 直算——**增补五勘正 2026-11-24
/// R29**：归一化实参=EDX 旗，交值=掩码∧n(旗)，段空臂的变体值全部可达；R27
/// `ATTACK_GATE_DEAD_VARIANTS` 表撤销并入本表）。段 24-25 缺→0x98/0x74；20-21 缺→
/// 0x5c/0x96；26-27 缺→0x9c/0x9b；22-23 缺→0x72/0x97；28-29 缺→0x5c/0x9d；30-31
/// 缺→0x5c/0x9e（基码/原始掩码判定位在时的变体）；`[param_2+0x60]` 旗+
/// FUN_6f470a60≠0∧n(旗)&0x400000==0→0xcd；无能力位→0xdd；全过→0。另两臂直通
/// FUN_6f68a650/FUN_6f690dd0 返值（体在库未转录）。param_1 改写值 0xf、槽选择体码
/// 0x36/0xbc 非本门返回码。
pub const ATTACK_GATE_CODES: &[u32] = &[
    0x00, 0x5c, 0x72, 0x74, 0x96, 0x97, 0x98, 0x9b, 0x9c, 0x9d, 0x9e, 0xcd, 0xdd,
];

// ===== E-0257 增补三/四消费（2026-11-23 R27：效果装配族+公共尾+发布体+到期发射体） =====
//
// raw（库内只有伪码、无 asm）：e0257h #5=FUN_6f3f8930、#6=FUN_6f3f6a50、#0=
// FUN_6f4eded0；e0257i #0=FUN_6f3f6cc0、#2..#6=前缀五体；e0257j #4=
// FUN_6f3ff2e0；Execute case 臂=`evidence/parsers/_dump/e0257-atk/6f476f80.txt`
// L144..L391。契约 G7..G10 见任务档
// `.zcode/plans/battle-r27-attack-consume-20261123.md`。
//
// 红线：体不在库被调（6f3fac30/6f322c30/6f68edf0/6f66ed10/6f8826f0/6f4df530/
// 6f669be0/6f052b50 及四虚槽/发布体目标体）以读数显式供给、按地址命名，不发明
// 域语义；域语义未证=偏移承载不发明名字；DAT_6fbb81d4/81d8 等运行期值显式供给。
//
// R29（2026-11-24，增补五消费）：公共尾 FUN_6f3f6cc0 asm 在库（e0257k #2）——四虚槽
// 连调形与发布尾调实参按 asm 改正（见 [`effect_tail`]）。
//
// R31（2026-11-25，e0257k #4..#8 消费）：基体 B′ FUN_6f3f6a00、串句柄解析
// FUN_6f3f88b0、记录表取条目 FUN_6f3fa750、坐标合成 FUN_6f66edb0（软浮点加
// 6f0529d0=e0250-d1 dump 真算）、owner 回退 FUN_6f038ae0（+句柄解析 6f037350
// =e0211r #8）五体转录——结构化未支持面收窄至 owner 面缺省一项。

/// 效果对象域写（偏移承载；`value`=原始位型；序=引擎写序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectFieldWrite {
    pub offset: u32,
    pub value: u32,
}

/// 装配调用序行（引擎调用序 journal 面；虚槽/无体被调只记调用形状）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectAssemblyCall {
    /// 基体 B：`target vt+0xb8(&vec)`（EAX 返值被丢弃）。
    TargetVtB8,
    /// 基体 B：向量初始化 FUN_6f03b720→FUN_6f03d790（产物 x',y',DAT_6fbb81d4）。
    VecInit { vec: [u32; 3] },
    /// 公共尾 owner 回退 FUN_6f038ae0()（R31 转录=e0257k #8+e0211r #8 真算）。
    OwnerFallback,
    /// 公共尾 FUN_6f3f88b0(能力, 0)（param_2==0 臂；R31 转录=e0257k #5——返值
    /// 即发布体 EDX 串句柄，0x6f3f6ce4..0x6f3f6cec）。
    TailF3f88b0 { art: u32 },
    /// FUN_6f3fa750(能力, [能力+0x50]) 记录表取条目（R31 转录=e0257k #6；基体
    /// B/B′ 与 case6/7 前缀三消费站同源）。
    RecordEntry3fa750 { idx: u32, entry: u32 },
    /// [能力+0x54]==0 时的惰建 FUN_6f68edf0([能力+0x34], 0)（体不在库——读数
    /// 显式 `AbilityRecordFace::lazy_table`，0x6f3fa764..0x6f3fa76e）。
    LazyTable6f68edf0 { out: u32 },
    /// 公共尾能力虚槽 vt+0x2d0()（ECX=能力；返值 r1=attacktype 真算=下一槽栈参，
    /// 0x6f3f6cf2——R33 真算 [`attack_tail_slots::tail_vt_2d0`]）。
    TailVt2d0 { out: u32 },
    /// 公共尾能力虚槽 vt+0x2cc(this, r1)（返值 r2=rangeMissileHoming arr[] 真算，
    /// 0x6f3f6cfd/0x6f3f6d03——r1 幽灵栈参不清、驻发布体 param_6）。
    TailVt2cc { arg: u32, out: u32 },
    /// 公共尾能力虚槽 vt+0x2c4(this, &区₁)（区₁首字被 Arc 写入值覆写——`PUSH ECX;
    /// PUSH ESP`，0x6f3f6d06..0x6f3f6d0a；`out`=写回值 A1 真算=`missile_table_write_arc`）。
    TailVt2c4 { out: u32 },
    /// 公共尾能力虚槽 vt+0x2c8(this, &区₂)（`PUSH ECX; PUSH ESP`，0x6f3f6d12..
    /// 0x6f3f6d16；`out`=写回值 B1 真算=`missile_table_write_speed`，驻发布体 param_3）。
    TailVt2c8 { out: u32 },
    /// 发布体首动作 FUN_6f051310(EDX)：引用计数串赋值 `[this+8]`。
    PublishStringAssign { source: u32 },
    /// 发布体 owner `vt+0xb8()`→位置提供者。
    PublishOwnerVtB8,
    /// 发布体位置提供者 `vt+0x1c(&out)` 写回 float。
    PublishPosVt1c,
    /// 发布体 FUN_6f66edb0(&out) 坐标 vec3（R31 转录=e0257k #7——三分量软浮点加
    /// 6f0529d0 真算，读数显式 [`PublishCoordsInputs`]）。
    PublishCoords,
    /// 发布体缩放链 FUN_6f6a0ad0→FUN_6f185a40（=vt+0x44 转发壳）。
    PublishScale,
    /// 发布体 owner `vt+0xec()`。
    PublishOwnerVtEc,
}

/// 装配路径（Execute case 臂→per-case 前缀→基体）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectAssemblyPath {
    /// case 2：直调基体 A FUN_6f3f8930。
    Case2BaseA,
    /// case 5：直通壳 FUN_6f3f8790→基体 A。
    Case5Thunk8790,
    /// case 6：前缀 FUN_6f3f86f0（`+0x80←1`）→基体 A。
    Case6Prefix86f0,
    /// case 7：前缀 FUN_6f3f8740（`+0x80←DAT_6fbb81d4`）→基体 A。
    Case7Prefix8740,
    /// case 3：`[this+0x20]&0x200==0`→直调基体 B FUN_6f3f6a50。
    Case3BaseB,
    /// case 3：0x200 位置位→基体 B′ FUN_6f3f6a00（R31 转录）。
    Case3BaseBPrime6a00,
    /// case 8：0x200 位清→三零前缀 FUN_6f3f6750→基体 B。
    Case8Prefix6750,
    /// case 8：0x200 位置位→三零前缀 FUN_6f3f6720→基体 B′（R31 转录）。
    Case8Prefix6720BaseBPrime6a00,
}

impl EffectAssemblyPath {
    /// 武器类型→路径（非效果 case=None）。
    pub fn for_weapon(wtype: i32, ability_flag_0x200: bool) -> Option<Self> {
        match (wtype, ability_flag_0x200) {
            (2, _) => Some(Self::Case2BaseA),
            (5, _) => Some(Self::Case5Thunk8790),
            (6, _) => Some(Self::Case6Prefix86f0),
            (7, _) => Some(Self::Case7Prefix8740),
            (3, false) => Some(Self::Case3BaseB),
            (3, true) => Some(Self::Case3BaseBPrime6a00),
            (8, false) => Some(Self::Case8Prefix6750),
            (8, true) => Some(Self::Case8Prefix6720BaseBPrime6a00),
            _ => None,
        }
    }
}

/// 装配未支持面（输入缺省——结构化拒，不静默；R31 后仅此一项：五体已转录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectAssemblyUnsupported {
    /// owner 解析非空但 owner 面未供给（发布体 owner 虚调读数）。
    PublishOwnerFaceMissing,
}

/// 效果对象装配累积（写序+调用序）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EffectObjectAssembly {
    pub writes: Vec<EffectFieldWrite>,
    pub calls: Vec<EffectAssemblyCall>,
}

impl EffectObjectAssembly {
    fn store(&mut self, offset: u32, value: u32) {
        self.writes.push(EffectFieldWrite { offset, value });
    }

    /// 末次写入值（未写=None）。
    pub fn last_write(&self, offset: u32) -> Option<u32> {
        self.writes
            .iter()
            .rev()
            .find(|w| w.offset == offset)
            .map(|w| w.value)
    }
}

// ===== R31 五体转录（e0257k #4..#8 + e0211r #8 + e0250-d1 dump） =====

/// 记录表条目面（FUN_6f3fa750 输入；ECX=能力、栈参 idx、RET 4——asm 逐句）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AbilityRecordFace {
    /// [ability+0x50]（记录索引——基体 B/B′ 与 case6/7 前缀三消费站同源）。
    pub idx_50: u32,
    /// [ability+0x54] 缓存现值（0→惰建，0x6f3fa75e..62）。
    pub cache_54: u32,
    /// 惰建 FUN_6f68edf0([ability+0x34], 0) 返值（体不在库——读数显式；
    /// 0x6f3fa764..6e 存回 [ability+0x54]）。
    pub lazy_table: u32,
    /// 表域 [table+0x2c]（0x6f3fa778..7c 门）。
    pub t_2c: u32,
    /// 表域 [table+0x50]（记录数上界——idx 无符号小于才过，0x6f3fa77e..81）。
    pub t_50: u32,
    /// [[table+0x54]+i*0x68] 条目数组（步长 0x68 与 E-0257 事实B 武器记录带
    /// 同值——测试域上界 4）。
    pub entries: [u32; 4],
}

/// FUN_6f3fa750 记录表取条目（0x6f3fa750..0x6f3fa797）：idx<0（有符号）→0；
/// [能力+0x54]==0→惰建存回；表空/[表+0x2c]==0/[表+0x50]<=idx（无符号）→0；
/// 否则返 `[[表+0x54]+idx*0x68]`。返回 (条目, journal 调用行)。
pub fn record_entry_3fa750(face: &AbilityRecordFace) -> (u32, Vec<EffectAssemblyCall>) {
    let mut calls = Vec::new();
    let idx = face.idx_50 as i32;
    if idx < 0 {
        return (0, calls); // 0x6f3fa75c JS。
    }
    let table = if face.cache_54 == 0 {
        calls.push(EffectAssemblyCall::LazyTable6f68edf0 {
            out: face.lazy_table,
        });
        face.lazy_table
    } else {
        face.cache_54
    };
    if table == 0 || face.t_2c == 0 || (idx as u32) >= face.t_50 {
        return (0, calls); // 0x6f3fa776/7c/781 三门。
    }
    let entry = face.entries.get(idx as usize).copied().unwrap_or(0);
    calls.push(EffectAssemblyCall::RecordEntry3fa750 {
        idx: face.idx_50,
        entry,
    });
    (entry, calls)
}

/// 单张弹道艺术表（[表+0xec]=count、[[表+0xf0]+i*4]=数组——测试域上界 4）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MissileArtTable {
    pub count_ec: u32,
    pub arts: [u32; 4],
}

/// 默认弹道艺术串面（FUN_6f3f88b0 输入；ECX=能力、栈参 idx、RET 4）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MissileArtFace {
    /// FUN_6f3fac30(能力) 返值（主路表；体不在库——读数显式，0x6f3f88b7）。
    pub t_6f3fac30: u32,
    /// FUN_6f322c30([能力+0x34], 0x6f995f2c="CAbility::GetMissileArt") 返值
    /// （主路 0 时的回退表；体不在库——读数显式，0x6f3f88c2..ce）。
    pub t_6f322c30: u32,
    /// 主路表面（t_6f3fac30≠0 时用）。
    pub primary: MissileArtTable,
    /// 回退表面（t_6f3fac30==0 时用）。
    pub fallback: MissileArtTable,
}

/// FUN_6f3f88b0 默认弹道艺术串（0x6f3f88b0..0x6f3f88f2）：主路 0→回退；
/// count=[表+0xec]==0→0；否则 `idx=min(idx,count-1)`（无符号夹取，CMOVC
/// 0x6f3f88e5）→返 `[[表+0xf0]+idx*4]`。
pub fn missile_art_6f3f88b0(face: &MissileArtFace, idx: u32) -> u32 {
    let (count, arts) = if face.t_6f3fac30 != 0 {
        (face.primary.count_ec, &face.primary.arts)
    } else {
        (face.fallback.count_ec, &face.fallback.arts)
    };
    if count == 0 {
        return 0; // 0x6f3f88d7..db。
    }
    let clamped = idx.min(count - 1);
    arts.get(clamped as usize).copied().unwrap_or(0)
}

/// 句柄表槽（步 8：`[i]`=-2 有效、`[i+4]`=对象；`[obj+0x18]`=校验域）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HandleSlot {
    pub tag: u32,
    pub obj_18: u32,
    pub obj: u32,
}

/// 句柄解析表面（FUN_6f037350——引擎级共用原语 xrefs 3048 站；全局
/// [0x6fbe40a8] 读数显式；主/副条目数组测试域上界 4）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HandleResolveFace {
    /// [table+0x1c]（主界——handle 无符号小于才查）。
    pub bound_1c: u32,
    /// [table+0xc] 主条目数组。
    pub main_slots: [HandleSlot; 4],
    /// [table+0x3c]（副界——handle bit31 置位时，索引=handle&0x7fffffff）。
    pub bound_3c: u32,
    /// [table+0x2c] 副条目数组。
    pub alt_slots: [HandleSlot; 4],
}

/// FUN_6f037350 句柄解析（0x6f037350..0x6f037bd，e0211r #8 asm 逐句——ev-r2h
/// #7 同文复核）：bit31 清→主表（界 [表+0x1c]、数组 [表+0xc]）；置→副表
/// （handle&0x7fffffff，界 [表+0x3c]、数组 [表+0x2c]）；界外或条目≠-2→0；
/// 否则取 `[数组+idx*8+4]` 对象，`[obj+0x18]==check`（CMOVZ）才返对象。
pub fn resolve_6f037350(face: &HandleResolveFace, handle: u32, check: u32) -> u32 {
    let (bound, slots, idx) = if handle & 0x8000_0000 == 0 {
        (face.bound_1c, &face.main_slots, handle)
    } else {
        (face.bound_3c, &face.alt_slots, handle & 0x7fff_ffff)
    };
    if idx >= bound {
        return 0; // 0x6f037364..67 / 0x6f037380..83（JNC/JBE 界门）。
    }
    let slot = match slots.get(idx as usize) {
        Some(s) => s,
        None => return 0,
    };
    if slot.tag != 0xffff_fffe {
        return 0; // 0x6f03736c..70（==−2 才走提取）。
    }
    if slot.obj_18 != check {
        return 0; // 0x6f0373a3/3b6 CMOVZ。
    }
    slot.obj
}

/// 6f037350 命中对象的域面（None=解析必返 0——域读数不被消费）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct OwnerFallbackObjFace {
    /// [obj+0xc]（fourCC 类型——须 0x2b61676c "lga+"）。
    pub type_c: u32,
    /// [obj+0x30]（内层对象指针）。
    pub field_30: u32,
    /// [[obj+0x30]+0x20]（非 0→返 0）。
    pub f30_20: u32,
    /// [[obj+0x30]+0x54]（终值）。
    pub f30_54: u32,
}

/// owner 回退面（FUN_6f038ae0 输入；ECX=能力、零栈参、裸 RET）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct OwnerFallback038ae0 {
    /// [ability+0xc]（→6f037350 的 ECX handle）。
    pub handle_c: u32,
    /// [ability+0x10]（→6f037350 的 EDX 校验值）。
    pub check_10: u32,
    /// 全局句柄表面（[0x6fbe40a8] 读数）。
    pub resolve: HandleResolveFace,
    /// 命中对象域面。
    pub resolved: Option<OwnerFallbackObjFace>,
}

/// FUN_6f038ae0 owner 回退原语（0x6f038ae0..0x6f038b10 asm 逐句）：
/// `EDX=[能力+0x10]、ECX=[能力+0xc]→6f037350`→对象 0 或 `[obj+0xc]!=
/// 0x2b61676c`→0（asm 对 EAX=0 的 `[+0x30]` 为未防护读——按登记判读以返 0
/// 承载，见 e0257.md 增补五 §三.5）→`[obj+0x30]` 0→0→`[+0x20]!=0`→0→返
/// `[+0x54]`。
pub fn owner_fallback_038ae0(i: &OwnerFallback038ae0) -> u32 {
    let obj = resolve_6f037350(&i.resolve, i.handle_c, i.check_10);
    let face = match (obj, &i.resolved) {
        (0, _) | (_, None) => return 0,
        (_, Some(f)) => f,
    };
    if face.type_c != 0x2b61_676c {
        return 0; // 0x6f038af3..fa CMOVZ。
    }
    if face.field_30 == 0 || face.f30_20 != 0 {
        return 0; // 0x6f038b00..08。
    }
    face.f30_54
}

/// 发布体坐标合成输入（FUN_6f66edb0 的无体被调读数——显式供给；体本身
/// R31 转录，三分量软浮点加真算）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PublishCoordsInputs {
    /// FUN_6f66ed10(owner, &base) 写出的基准（体不在库——读数显式；只被
    /// 6f4df530 消费，0x6f3f66edb9..c4）。
    pub base_6f66ed10: [u32; 3],
    /// owner `vt+0xb8()`→位置提供者 `vt+0x1c(&h)` 写回的 h 位型（虚槽读数；
    /// 0x6f66edd9..e9——与发布体自己的 vt+0x1c float 出参为两次独立调用）。
    pub h_vt1c: u32,
    /// FUN_6f8826f0(&t, &h, &v, 1) 写出（体不在库——读数显式，0x6f66edec..fd）。
    pub t_6f8826f0: [u32; 3],
    /// FUN_6f4df530(&v, &base, &t) 返值 12B（体不在库——读数显式；
    /// 0x6f66ee00..07 返回后被 12 字节拷入基准位，即 soft_add 的基准侧）。
    pub r_6f4df530: [u32; 3],
    /// FUN_6f669be0(owner, &v, 1, -1, 0) 附件点三浮点位型（体不在库——读数
    /// 显式，0x6f66ee0e..27；体内 `param_2≠0→owner vt+0xe4(&v,p3,p4,0)` 返
    /// float10→out[2]——**vt+0xe4=附件高度查询槽**，R33 增补六余量面注记）。
    pub attach_6f669be0: [u32; 3],
    /// DAT_6fbb81d4 运行期值（位型；默认向量 {D, D, DAT_6fbb81d8} 的前两元）。
    pub dat_6fbb81d4: u32,
    /// DAT_6fbb81d8 运行期值（位型；默认向量第三元）。
    pub dat_6fbb81d8: u32,
}

/// FUN_6f66edb0 发布体坐标合成（0x6f66edb0..0x6f66ee75 asm 逐句）：
/// `6f66ed10(owner,&base)`→v={DAT_6fbb81d4, DAT_6fbb81d4, DAT_6fbb81d8}→
/// `owner vt+0xb8()`（位置提供器同槽 E-0250 事实B）→`provider vt+0x1c(&h)`→
/// `6f8826f0(&t,&h,&v,1)`→`6f4df530(&v,&base,&t)` 取 12B 拷入基准→
/// `6f669be0(owner,&v,1,-1,0)` 附件点→三分量 `6f0529d0` 软浮点加（基准+附件，
/// `softfloat::soft_add` 真算）写 out vec3。
pub fn coords_66edb0(i: &PublishCoordsInputs) -> [u32; 3] {
    let add = |a: u32, b: u32| soft_add(f32::from_bits(a), f32::from_bits(b)).to_bits();
    [
        add(i.r_6f4df530[0], i.attach_6f669be0[0]),
        add(i.r_6f4df530[1], i.attach_6f669be0[1]),
        add(i.r_6f4df530[2], i.attach_6f669be0[2]),
    ]
}

/// 发布体 owner 面（owner 非空时的虚调/无体读数——显式供给）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EffectPublishOwner {
    /// owner `vt+0xb8()`→位置提供者 `vt+0x1c(&out)` 写回的 float 位型。
    pub pos_vt1c_out: u32,
    /// FUN_6f66edb0(&out) 坐标 vec3 输入面（R31 转录——真算 [`coords_66edb0`]）。
    pub coords: PublishCoordsInputs,
    /// `[owner+0x280]` 字节（bit4=缩放链门）。
    pub byte_280: u8,
    /// 缩放链 `FUN_6f6a0ad0→FUN_6f185a40`（=vt+0x44 转发）float10→float。
    pub scale_vt44: f32,
    /// owner `vt+0xec()` 返值。
    pub vt_ec: u32,
}

/// 发布体输入（FUN_6f3ff2e0 的栈参+寄存器参——R33 六参对位后 param_3..6=四虚槽
/// 真算值 B1/A1/r2/r1，经 [`effect_tail`] 供给）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EffectPublishInputs {
    /// param_2 位型（→`[this+0x38]`；owner 非空时该栈槽复用作 vt+0x1c 输出缓冲、
    /// 覆写后值再入 `[this+0x0c]`——0x6f3ff355 `LEA ECX,[EBP+0xc]`）。
    pub p2: u32,
    /// param_3=B1（vt+0x2c8 出参区写入值——rangeMissileSpeed arr[]）→`[this+0x4c]`。
    pub p3: u32,
    /// param_4=A1（vt+0x2c4 出参区写入值——rangeMissileArc arr[]）→`[this+0x50]`。
    pub p4: u32,
    /// param_5=r2（vt+0x2cc 返值——rangeMissileHoming arr[]）→`[this+0x64]`。
    pub p5: u32,
    /// param_6=r1（vt+0x2d0 返值——attacktype；2cc 不清驻栈至此）→`[this+0x54]`。
    pub p6: u32,
    /// param_1 owner（0=null）。
    pub owner: u32,
    /// owner 面（owner≠0 时必须已供给）。
    pub owner_face: Option<EffectPublishOwner>,
    /// EDX 串句柄（FUN_6f051310 换串源；0=空串单例）。
    pub string_edx: u32,
    /// DAT_6fbb81d4 运行期值（位型；三处）。
    pub dat_6fbb81d4: u32,
}

/// 效果发布体（FUN_6f3ff2e0；ECX=效果对象、EDX=串句柄——逐句转录）。
///
/// 序：换串→12 域（`[0x38]=p2,[0x4c]=p3,[0x50]=p4,[0x64]=p5,[0x54]=p6,
/// [0x58]=0,[0x44]=D,[0x3c]=0x10,[0x48]=D,[0x40]=0,[0x5c]=0,[0x60]=0`）→
/// owner 空 `p2'=D`，否则 `vt+0xb8()→vt+0x1c(&p2)`→`[0x18]=0,[0x0c]=p2',
/// [0x68]=0`（合 15 域）→坐标 vec3→`[0x00..0x08]`→缩放（owner 空或
/// `[owner+0x280]&0x10==0`→1.0f，否则缩放链）`[0x10]`、`[0x14]=-1`→
/// `[0x28]=owner 空?0xf:vt+0xec()`。共 21 写。
pub fn effect_publish(
    inp: &EffectPublishInputs,
    out: &mut EffectObjectAssembly,
) -> Result<(), EffectAssemblyUnsupported> {
    // FUN_6f051310(in_EDX)：[this+8] 引用计数串赋值（库内有体——记为调用）。
    out.calls.push(EffectAssemblyCall::PublishStringAssign {
        source: inp.string_edx,
    });
    out.store(0x38, inp.p2);
    out.store(0x4c, inp.p3);
    out.store(0x50, inp.p4);
    out.store(0x64, inp.p5);
    out.store(0x54, inp.p6);
    out.store(0x58, 0);
    out.store(0x44, inp.dat_6fbb81d4);
    out.store(0x3c, 0x10);
    out.store(0x48, inp.dat_6fbb81d4);
    out.store(0x40, 0);
    out.store(0x5c, 0);
    out.store(0x60, 0);
    // owner 空→p2'=D；否则 `vt+0xb8()→vt+0x1c(&p2)` 写回。
    let (p2, face) = if inp.owner == 0 {
        (inp.dat_6fbb81d4, None)
    } else {
        let face = inp
            .owner_face
            .ok_or(EffectAssemblyUnsupported::PublishOwnerFaceMissing)?;
        out.calls.push(EffectAssemblyCall::PublishOwnerVtB8);
        out.calls.push(EffectAssemblyCall::PublishPosVt1c);
        (face.pos_vt1c_out, Some(face))
    };
    out.store(0x18, 0);
    out.store(0x0c, p2);
    out.store(0x68, 0);
    let coords = match face {
        Some(f) => {
            out.calls.push(EffectAssemblyCall::PublishCoords);
            coords_66edb0(&f.coords)
        }
        None => [0; 3],
    };
    out.store(0x00, coords[0]);
    out.store(0x04, coords[1]);
    out.store(0x08, coords[2]);
    let scale = match face {
        Some(f) if f.byte_280 & 0x10 != 0 => {
            out.calls.push(EffectAssemblyCall::PublishScale);
            f.scale_vt44
        }
        _ => 1.0,
    };
    out.store(0x10, scale.to_bits());
    out.store(0x14, 0xffff_ffff);
    match face {
        Some(f) => {
            out.calls.push(EffectAssemblyCall::PublishOwnerVtEc);
            out.store(0x28, f.vt_ec);
        }
        None => out.store(0x28, 0xf),
    }
    Ok(())
}

/// 公共尾 owner 解析来源。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectOwnerVia {
    /// param_3 直取。
    Param3,
    /// param_3==0→能力对象 `[this+0x30]`。
    AbilitySlot30,
    /// 两处皆 0→FUN_6f038ae0() 返值（R31 真算 [`owner_fallback_038ae0`]）。
    Fallback038ae0,
}

/// 公共尾产出。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectTailResult {
    pub owner: u32,
    pub owner_via: EffectOwnerVia,
}

/// 公共尾输入（能力对象面+四虚槽真算面——R33 增补六消费）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EffectTailInputs {
    /// 能力对象 `[this+0x30]`（ECX=能力对象；param_3==0 时第一回退；亦为槽族
    /// owner 解析第一取）。
    pub ability_owner_30: u32,
    /// FUN_6f038ae0() 真算面（R31 转录——两处皆 0 时第二回退）。
    pub fallback_038ae0: OwnerFallback038ae0,
    /// 默认弹道艺术串面（param_2==0 臂 FUN_6f3f88b0 真算——R31 转录）。
    pub missile_art: MissileArtFace,
    /// 四虚槽真算面（R33——E-0257 增补六 C1/C2：attacktype 直读+rangeMissile
    /// 三表；产出 r1/r2/A1/B1 即发布体 param_6/5/4/3）。
    pub slots: TailVtSlotsFace,
    /// owner 面（owner 解析非空时发布体需要）。
    pub owner_face: Option<EffectPublishOwner>,
    /// DAT_6fbb81d4 运行期值（位型）。
    pub dat_6fbb81d4: u32,
}

impl Default for EffectTailInputs {
    /// 全零面（owner 解析必落回退值 0=null owner；四虚槽产出全 0）。
    fn default() -> Self {
        EffectTailInputs {
            ability_owner_30: 0,
            fallback_038ae0: OwnerFallback038ae0::default(),
            missile_art: MissileArtFace::default(),
            slots: TailVtSlotsFace::default(),
            owner_face: None,
            dat_6fbb81d4: 0,
        }
    }
}

/// 效果装配公共尾（FUN_6f3f6cc0；thiscall+3 栈参 `RET 0xc`，ECX=能力对象——raw
/// e0257k #2 asm 逐句转录；R29 按增补五改正四虚槽连调形与发布尾调实参；R31
/// owner 回退/串句柄解析两臂真算；**R33 增补六 C1/C2 四虚槽真算+发布体六参对位**）。
///
/// 序：owner 解析（p3→`[this+0x30]`→FUN_6f038ae0〔ECX=能力，0x6f3f6cd6——真算
/// [`owner_fallback_038ae0`]〕）→`p2==0`→FUN_6f3f88b0(能力, 0)→EBX=返值（真算
/// [`missile_art_6f3f88b0`]，此后 **EBX=p2∨默认串**=发布体 EDX——0x6f3f6d1f
/// `MOV EDX,EBX` 直证）→四虚槽
/// `vt+0x2d0()`→r1；`PUSH r1`→`vt+0x2cc(this, r1)`→r2；`PUSH r2; PUSH ECX; PUSH ESP`
/// →`vt+0x2c4(this, &区₁)`；`PUSH ECX; PUSH ESP`→`vt+0x2c8(this, &区₂)`→发布尾调
/// （`MOV ECX,[EBP+8]`、`MOV EDX,EBX`、`PUSH EDI`×2、`CALL 6f3ff2e0`）。
///
/// **发布体六参对位（R32 增补六栈平衡机械直证+本班 asm 复核；R29/R31 两处判读
/// 翻案）**：被调侧读六栈参 `RET 0x18`——param_1=param_2=两次 `PUSH EDI`（owner）；
/// param_3=**B1**（vt+0x2c8 出参区写入值=rangeMissileSpeed arr[]）、param_4=**A1**
/// （vt+0x2c4 出参区写入值=rangeMissileArc arr[]）、param_5=**r2**（rangeMissileHoming
/// arr[]）、param_6=**r1**（attacktype）。PUSH ECX 压的寄存器残值槽恰为出参区首址、
/// 被写入值覆写——R29「{this,r2} 压栈」半翻案（r2 驻 param_5 ✓、「this」✗）；
/// R31「发布体清 5 参/r1 已被 2cc 清不驻栈」翻案（2cc 尾跳 6f3256c0 裸 RET 不清
/// r1、驻 param_6）。四虚槽产出经 [`tail_vt_slots`] 真算（attacktype 带+三查表面
/// 显式——查表核 6f327020 哈希层沿留）。
pub fn effect_tail(
    p2: u32,
    p3: u32,
    t: &EffectTailInputs,
    out: &mut EffectObjectAssembly,
) -> (EffectTailResult, Option<EffectAssemblyUnsupported>) {
    let (mut owner, mut via) = (p3, EffectOwnerVia::Param3);
    if p3 == 0 {
        owner = t.ability_owner_30;
        via = EffectOwnerVia::AbilitySlot30;
        if owner == 0 {
            out.calls.push(EffectAssemblyCall::OwnerFallback);
            owner = owner_fallback_038ae0(&t.fallback_038ae0);
            via = EffectOwnerVia::Fallback038ae0;
        }
    }
    let string_edx = if p2 == 0 {
        // 0x6f3f6ce4..0x6f3f6cec：PUSH EBX(0)、CALL 6f3f88b0 → EBX=EAX。
        let art = missile_art_6f3f88b0(&t.missile_art, 0);
        out.calls.push(EffectAssemblyCall::TailF3f88b0 { art });
        art
    } else {
        p2
    };
    // 四虚槽（0x6f3f6cee..0x6f3f6d16）真算（R33——槽族 owner 解析独立于 p3）：
    // r1=attacktype；r2=Homing arr[]；A1=Arc 写出参；B1=Speed 写出参。
    let slots = tail_vt_slots(
        &t.slots,
        t.ability_owner_30,
        &t.fallback_038ae0,
        t.dat_6fbb81d4,
    );
    out.calls
        .push(EffectAssemblyCall::TailVt2d0 { out: slots.r1 });
    out.calls.push(EffectAssemblyCall::TailVt2cc {
        arg: slots.r1,
        out: slots.r2,
    });
    out.calls
        .push(EffectAssemblyCall::TailVt2c4 { out: slots.a1 });
    out.calls
        .push(EffectAssemblyCall::TailVt2c8 { out: slots.b1 });
    // 发布尾调（0x6f3f6d1c..0x6f3f6d23）：六参真值 {owner, owner, B1, A1, r2, r1}。
    let unsupported = effect_publish(
        &EffectPublishInputs {
            p2: owner,
            p3: slots.b1,
            p4: slots.a1,
            p5: slots.r2,
            p6: slots.r1,
            owner,
            owner_face: t.owner_face,
            string_edx,
            dat_6fbb81d4: t.dat_6fbb81d4,
        },
        out,
    )
    .err();
    (
        EffectTailResult {
            owner,
            owner_via: via,
        },
        unsupported,
    )
}

/// 效果装配输入（Execute case 2/3/5/6/7/8 臂实参面）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EffectAssemblyInputs {
    /// this+0x20&0x200（case 3/8 基体 B↔B′ 分流）。
    pub ability_flag_0x200: bool,
    /// Execute param_1（目标）。
    pub target: u32,
    /// 向量初始化产物 FUN_6f03b720→FUN_6f03d790=(x',y',z')（基体 B；内部读数
    /// 不可见=显式）。
    pub vec_init: [u32; 3],
    /// 能力记录表面（FUN_6f3fa750 真算——R31 转录；基体 B/B′ 与 case6/7 前缀
    /// 三消费站同源 `[能力+0x50]`）。
    pub ability_records: AbilityRecordFace,
    /// local_48=FUN_6f3246d0() 返值（基体 param_3/param_4→公共尾 param_2；0
    /// 时公共尾走 FUN_6f3f88b0 默认串臂——R31 真算）。
    pub local_48: u32,
    /// case 3/8 `&param_1` 现值（FUN_6f475ca0()!=0→DAT_6fbb81d4，否则 0；→
    /// `[obj+0x78]`——基体 B 的 `*p` 与 B′ 的 `*p4` 同源）。
    pub param_1_value: u32,
    /// B′ 前两坐标 `*p2/*p3`（Execute 栈局部=&local_20/&param_3——外部源
    /// FUN_6f67ef60() 返值对象的 +0x38/+0x40 两域；体不在库=读数显式）。
    pub b_prime_source_67ef60: [u32; 2],
    pub tail: EffectTailInputs,
}

impl Default for EffectAssemblyInputs {
    /// 全零面（0x200 位清；记录表面全零→三消费站取 0）。
    fn default() -> Self {
        EffectAssemblyInputs {
            ability_flag_0x200: false,
            target: 0,
            vec_init: [0; 3],
            ability_records: AbilityRecordFace::default(),
            local_48: 0,
            param_1_value: 0,
            b_prime_source_67ef60: [0; 2],
            tail: EffectTailInputs::default(),
        }
    }
}

/// 效果装配报告。
#[derive(Debug, Clone, PartialEq)]
pub struct EffectAssemblyReport {
    pub path: EffectAssemblyPath,
    pub writes: Vec<EffectFieldWrite>,
    pub calls: Vec<EffectAssemblyCall>,
    /// 公共尾 owner 解析（未达公共尾=None）。
    pub owner: Option<EffectTailResult>,
    /// 未支持面（None=全链落定）。
    pub unsupported: Option<EffectAssemblyUnsupported>,
}

/// 基体 A（FUN_6f3f8930：`[0x6c]=p2,[0x70]=D,[0x74]=D,[0x78]=0`→尾(p3,p4)）。
fn effect_base_a(
    p2: u32,
    p3: u32,
    p4: u32,
    i: &EffectAssemblyInputs,
    out: &mut EffectObjectAssembly,
) -> (EffectTailResult, Option<EffectAssemblyUnsupported>) {
    out.store(0x6c, p2);
    out.store(0x70, i.tail.dat_6fbb81d4);
    out.store(0x74, i.tail.dat_6fbb81d4);
    out.store(0x78, 0);
    effect_tail(p3, p4, &i.tail, out)
}

/// 基体 B（FUN_6f3f6a50：`target vt+0xb8(&vec)`→向量初始化→`[0x6c]=target,
/// [0x7c]=f3fa750([this+0x50]),[0x70]=x',[0x74]=y',[0x78]=*p`→尾(p4,p5)）。
fn effect_base_b(
    target: u32,
    p_p: u32,
    p4: u32,
    p5: u32,
    i: &EffectAssemblyInputs,
    out: &mut EffectObjectAssembly,
) -> (EffectTailResult, Option<EffectAssemblyUnsupported>) {
    out.calls.push(EffectAssemblyCall::TargetVtB8);
    out.calls
        .push(EffectAssemblyCall::VecInit { vec: i.vec_init });
    let (entry, mut calls) = record_entry_3fa750(&i.ability_records);
    out.calls.append(&mut calls);
    out.store(0x6c, target);
    out.store(0x7c, entry);
    out.store(0x70, i.vec_init[0]);
    out.store(0x74, i.vec_init[1]);
    out.store(0x78, p_p);
    effect_tail(p4, p5, &i.tail, out)
}

/// 基体 B′（FUN_6f3f6a00——R31 转录，e0257k #4 asm 逐句：`[obj+0x6c]=0`(6a0a)
/// →CALL 6f3fa750(ECX=能力, [能力+0x50])(6a11..14)→`[obj+0x7c]=EAX`(6a1c)→
/// `[obj+0x70]=*p2/[0x74]=*p3/[0x78]=*p4` 三指针解引用写坐标（6a21..3a，无空检
/// ——Execute 站三坐标=FUN_6f67ef60()+0x38/+0x40+`&param_1` 现值）→CALL
/// 6f3f6cc0(ECX=EDI=能力, 栈=obj,p5,p6)(6a3d)）。
fn effect_base_b_prime(
    i: &EffectAssemblyInputs,
    out: &mut EffectObjectAssembly,
) -> (EffectTailResult, Option<EffectAssemblyUnsupported>) {
    out.store(0x6c, 0);
    let (entry, mut calls) = record_entry_3fa750(&i.ability_records);
    out.calls.append(&mut calls);
    out.store(0x7c, entry);
    out.store(0x70, i.b_prime_source_67ef60[0]);
    out.store(0x74, i.b_prime_source_67ef60[1]);
    out.store(0x78, i.param_1_value);
    effect_tail(i.local_48, 0, &i.tail, out)
}

/// 效果装配族（Execute case 2/3/5/6/7/8 臂：per-case 前缀→基体→公共尾→发布体
/// ——逐句转录；dump 6f476f80 L144..L391）。
///
/// case 2 `A(obj,target,local_48,0)`；case 5 经直通壳同形；case 6 前缀
/// `+0x7c=f3fa750,[+0x80]=1,+0x84/+0x88=D`→A；case 7 前缀同但 `+0x80=D`→A；
/// case 3 `B(obj,target,&param_1,local_48,0)`／0x200 位置位→B′（R31 转录）；
/// case 8 三零前缀 `+0x94..+0x9c=D`→B／0x200 位置位→三零前缀 FUN_6f3f6720→B′。
pub fn assemble_effect(wtype: i32, i: &EffectAssemblyInputs) -> EffectAssemblyReport {
    let path = EffectAssemblyPath::for_weapon(wtype, i.ability_flag_0x200)
        .expect("effect case weapon type");
    let mut out = EffectObjectAssembly::default();
    let (owner, unsupported): (Option<EffectTailResult>, Option<EffectAssemblyUnsupported>) =
        match path {
            EffectAssemblyPath::Case3BaseBPrime6a00 => {
                let (reached, stopped) = effect_base_b_prime(i, &mut out);
                (Some(reached), stopped)
            }
            EffectAssemblyPath::Case8Prefix6720BaseBPrime6a00 => {
                // FUN_6f3f6720：三零元已写→FUN_6f3f6a00。
                for offset in [0x94u32, 0x98, 0x9c] {
                    out.store(offset, i.tail.dat_6fbb81d4);
                }
                let (reached, stopped) = effect_base_b_prime(i, &mut out);
                (Some(reached), stopped)
            }
            base_a @ (EffectAssemblyPath::Case2BaseA
            | EffectAssemblyPath::Case5Thunk8790
            | EffectAssemblyPath::Case6Prefix86f0
            | EffectAssemblyPath::Case7Prefix8740) => {
                // case 5=FUN_6f3f8790 纯转发（零域写）；case 6/7=per-case 前缀。
                match base_a {
                    EffectAssemblyPath::Case6Prefix86f0 => {
                        // FUN_6f3f86f0：`[p1+0x7c]=f3fa750,[p1+0x80]=1,
                        // [p1+0x84]=D,[p1+0x88]=D`。
                        let (entry, mut calls) = record_entry_3fa750(&i.ability_records);
                        out.calls.append(&mut calls);
                        out.store(0x7c, entry);
                        out.store(0x80, 1);
                        out.store(0x84, i.tail.dat_6fbb81d4);
                        out.store(0x88, i.tail.dat_6fbb81d4);
                    }
                    EffectAssemblyPath::Case7Prefix8740 => {
                        // FUN_6f3f8740：同 case 6 头但 `+0x80/+0x84/+0x88=D`。
                        let (entry, mut calls) = record_entry_3fa750(&i.ability_records);
                        out.calls.append(&mut calls);
                        out.store(0x7c, entry);
                        out.store(0x80, i.tail.dat_6fbb81d4);
                        out.store(0x84, i.tail.dat_6fbb81d4);
                        out.store(0x88, i.tail.dat_6fbb81d4);
                    }
                    _ => {}
                }
                // FUN_6f3f8930(obj,target,local_48,0)。
                let (reached, stopped) = effect_base_a(i.target, i.local_48, 0, i, &mut out);
                (Some(reached), stopped)
            }
            base_b @ (EffectAssemblyPath::Case3BaseB | EffectAssemblyPath::Case8Prefix6750) => {
                if matches!(base_b, EffectAssemblyPath::Case8Prefix6750) {
                    // FUN_6f3f6750：`[p1+0x94..0x9c]=D×3`→基体 B（实参透传）。
                    for offset in [0x94u32, 0x98, 0x9c] {
                        out.store(offset, i.tail.dat_6fbb81d4);
                    }
                }
                // FUN_6f3f6a50(obj,target,&param_1,local_48,0)。
                let (reached, stopped) =
                    effect_base_b(i.target, i.param_1_value, i.local_48, 0, i, &mut out);
                (Some(reached), stopped)
            }
        };
    EffectAssemblyReport {
        path,
        writes: out.writes,
        calls: out.calls,
        owner,
        unsupported,
    }
}

/// 到期发射产出（FUN_6f4eded0）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DueLaunchOutcome {
    /// `[owner+0x1e8]==0`：选择体不被调用。
    OwnerGateClosed,
    /// 选择体出参 `<3`→`Execute(target,slot,1,0,0,0)`（param_3=1=远程 flags
    /// 0x180 支；选择体**返回码被丢弃**，只读槽出参）。
    Launch { slot: u32 },
    /// 选择体出参 0xffffffff（未选中）：不发射。
    NoLaunch,
}

/// 到期发射报告。
#[derive(Debug, Clone, PartialEq)]
pub struct DueLaunchReport {
    /// owner（`[this+0x30]`，0→FUN_6f038ae0()）。
    pub owner: u32,
    /// 武器槽选择报告（owner 门关=None）。
    pub select: Option<atk::WeaponSlotSelectReport>,
    pub outcome: DueLaunchOutcome,
}

/// 攻击到期发射体（FUN_6f4eded0：owner=`[this+0x30]`∨FUN_6f038ae0（R31 真算
/// [`owner_fallback_038ae0`]）；`[owner+0x1e8]!=0`→[`atk::weapon_slot_select`]→
/// `槽<3`→Execute）。`select` 仅在 owner
/// 门开后被调用一次（=E-0231 `TimerObjectPresence::obj_1e8_present` 同一门）。
pub fn attack_due_launch<F>(
    owner_30: u32,
    fallback_038ae0: &OwnerFallback038ae0,
    owner_1e8: i32,
    mut select: F,
) -> DueLaunchReport
where
    F: FnMut() -> atk::WeaponSlotSelectReport,
{
    let owner = if owner_30 != 0 {
        owner_30
    } else {
        owner_fallback_038ae0(fallback_038ae0)
    };
    if owner_1e8 == 0 {
        return DueLaunchReport {
            owner,
            select: None,
            outcome: DueLaunchOutcome::OwnerGateClosed,
        };
    }
    let report = select();
    // `local_8 = *param_2`：选中=槽号，未选中=0xffffffff；`local_8 < 3`（无符号）。
    let out_slot = match report.outcome {
        atk::WeaponSlotSelectOutcome::Selected { slot } => slot,
        atk::WeaponSlotSelectOutcome::Failed { .. } => 0xffff_ffff,
    };
    let outcome = if out_slot < 3 {
        DueLaunchOutcome::Launch { slot: out_slot }
    } else {
        DueLaunchOutcome::NoLaunch
    };
    DueLaunchReport {
        owner,
        select: Some(report),
        outcome,
    }
}
