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

// ── 子模块注记：五通道计时、死亡处理、命中站、增补一锚表、效果装配族（装配/五体转录/发布与公共尾）与到期发射体各自成文件；常量锚与订单控制拒面留根 ──
mod cycle;
mod death;
mod due_launch;
mod effect_assembly;
mod effect_bodies;
mod effect_publish;
mod execute;
mod supplement_one;

pub use cycle::*;
pub use death::*;
pub use due_launch::*;
pub use effect_assembly::*;
pub use effect_bodies::*;
pub use effect_publish::*;
pub use execute::*;
pub use supplement_one::*;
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
    /// **E-0340EV2 ③ label 勘误候选**：asm 证实 FUN_6f662900＝record[0x18]
    /// 供给量读（读方格＝P+0x80 供给格——E-0333 ② join）——「赏金」语义
    /// 不成立，候选登记归 E-0247 归属窗裁定（`docs/evidence/e0247.md`
    /// 勘误注记二）；本行为面零改动。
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
