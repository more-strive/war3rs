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
//!
//! **EV25 五带带铺收账（0x6f47 带＝attack/ability 订单域＋0x6f67 带＝击杀
//! 记功域；WSIM-W22 纯消费注记级 R299〔班中撞号让号＝OVL-BUCKET-EV 054a70af 占 R297＋CAM-OVLDOMAIN-EV 8c56c4fc 占 R298＝两度让号实取；首笔 1fdaebfb 陈旧基 BLOBFILE 静默删除 8c56c4fc 共享档增量＝订正笔重放〕，2026-12-13；单源＝
//! `docs/evidence/e0340.md` 增补十五①，零行为改动）**＝带铺总账见
//! `unit_attrs::mod` 头注⑳段，本档承载两带攻击域登记面：
//! 0x6f47 带（体级三体）：能力订单装载体 FUN_6f4765f0（715B/42blk；owner
//! 门 [+0x30]∨6f038ae0；复合缺省对 `[+0x2c0]&[+0x2bc]==-1`→6f044150
//! 〔同 6f67ead0/6f667900 形〕；订单记录组装 {owner,6f651900(0,0),
//! 6f47ad30 订单号,位置双读,DAT_6fbb81d4,param_2/3 回调,坐标,param_1,
//! 目标}；尾 vt+0xb8(0x1f)→vt+0xec(10,·)→**6f661060(回调
//! 6f476550|6f476580,&rec,0x11,·)＝订单发送核**〔e0210 域 join 候选〕）＝
//! 能力订单→发送核装载体登记。攻击发起核 FUN_6f477a50（1012B/48blk＝
//! e0263「能力/目标执行站」角色闭体级；'AttackHalfAngle' 在体坐实＝
//! 6f02a4b0+6f03e160 门；观察者对门→**6f673200→6f662bf0**（0xd0004 选区
//! 事件键 e0269 join）；**6f47ad70(&local,[+0x2b8] 武器索引槽)**→
//! DAT_6fbe79fc 上钳〔e0257 +0x2b8 join〕；共同核 6f03e3a0(&local_14,
//! vt+0xb8,1) 射程核；**6f65e830/6f65dbb0**＝e0263 0x8023d/0x80212+
//! 0x8023e 双线 join＋**6f03f870**＝e0261 callers join 三档全闭）＝攻击
//! 发起核体级登记。订单前置错误码分类体 FUN_6f4791b0（533B/37blk＝
//! 错误码族 {0xdd 缺省/0x53 可下/0xa9/0xaa 位分对/0xab/0x96→0xdd/
//! 0x8f,0x90,0x92 透传}；**0xa9/0xaa 单站机械序列** `8B 47 5C 24 10 0F B6
//! F0 F7 DE 1B F6 81 C6 AA 00 00 00`＝[解出容器+0x5c]&0x10 位 NEG/SBB/ADD
//! 双码发射（置位→0xa9/清零→0xaa）＝e0340 沿留「0xa9-0xaa 文案面」静态
//! 码源闭对〔文案运行期验证仍他机〕）＝错误码族分类登记。0x6f67 带：
//! 击杀记功体 FUN_6f67ead0（190B/11blk＝e0336 邻体闭体级；CUnit 五槽复合
//! 缺省门 `[+0x254]&[+0x250]==-1`〔同 6f667900 形＝lesson 61 CUnit 域数据
//! 点〕；记功链 6f044150→6f66e630 门→6f668890→**6f249390(容器,[+0x30]
//! owner)**；byte [+0x33] 'A'..'Z' 英雄门∧[+0x5c]&0x40000000==0→**INC
//! [容器+0x250] 英雄击杀计数**；[+0x5c]&0x40000000==0→6f64cf40/6f642dd0/
//! 6f646090 尸体广播族；尾 6f470a40 门→NEG/SBB→**6f656da0(±1)** 死亡
//! 处理器七步〔e0336 join＝本档 [`death_process`] 上游调用形〕）＝击杀
//! 记功→死亡处理器链登记。两带 10 引闭锚注（e0335×3/e0257×2 {6f476f80
//! Execute 八臂/6f47f380 来源拷贝表}/e0340×2 {6f6716b0/6f6760d0 getter 族
//! 五钉}/e0308 {6f677ef0 Unit_ReviveFinalize}/e0269 {6f67b5b0 owner 写
//! 原语}）在库引用即闭零重证。本节纯登记零行为。
//! **EV26 0x6f48/0x6f22 带收账（WSIM-W23 纯消费注记级 R301，2026-12-13；
//! 单源＝`docs/evidence/e0340.md` 增补十六①，零行为改动）**＝0x6f48 带
//! 攻击订单域两体：攻击订单可达/重定臂 FUN_6f480a00（624B/35blk；SEH 帧+
//! cookie；门六 {[%THIS+0x20]&0x4000、[rec+0x20]&0x200、[+0x220]≤0、
//! [+0x2bc]&[+0x2c0]==-1→FUN_6f044150 缺省访问器 join、FUN_6f40f820 目标查、
//! vt+0x13c}；FUN_6f1b9690(param_1[3]) 订单错误对象→FUN_6f66e870→vt+0xb8→
//! 6f47b720/6f47ad30→FUN_6f03e3a0 点等判→FUN_6f47adf0 射程→
//! FUN_6f651900(rec,1,0)→**DAT_6fbe79fc COMISS CMOVBE 上钳 join（EV25 攻击
//! 发起核同常量）**→FUN_6f475c40(&[+0x248],…)＋[+0x24c] 读站 0x6f480bbb→
//! vt+0xec<0xc 门→[+0x70]&[+0x6c]==-1→FUN_6f891520→尾链 {6f47e510,
//! 6f480c70,6f65daa0,6f476cc0}；−1 哨兵返值面＝攻击记录域对象〔类未定谳
//! 维持〕）；攻击重定位/武器索引臂 FUN_6f481000（306B/12blk；param+0xc→
//! {[EDX+0x38],[EDX+0x40]}→栈点；[+0x30] null→FUN_6f038ae0 惰取；
//! FUN_6f6a0ad0(rec,1,0x40000001)→**FUN_6f186d70(node,&栈四CC imm
//! 0x74757272)＝读法裁定 BE 'turr'**〔消费窗裁定＝'agl' tag 门 dword
//! 0x2b61676c＝BE "+agl" 同族读法先例＋e0318 在库 join＝FUN_6f186d70 系
//! SetUnitLookAt/ResetUnitLookAt 链原语（0x6f1f76e0→0x6f1f8680→0x6f186d70）；
//! 全名 'turret' 拼写与附着点语义归按需串表取证〕；FUN_6f67c310(rec,0,&p1,
//! &p2,[0x6fbb81d4])→[+0x20]|=0x4000000；FUN_6f476c20(this)→**[+0x2b8]
//! 武器索引槽 join**；FUN_6f47ad70→DAT_6fbe79fc CMOVBE 钳→6f47ad30；
//! FUN_6f03e260 点等判；[+0x20]&0x8000∧[+0x24c] 读站 0x6f4810dd 二次比较；
//! [+0x20]|=0x200＋FUN_6f47fa00(this,0x6fb593bc,0)〔0x6fb593bc=0.1f＝e0327
//! 在库浮点常量〕＋[rec+0x5c]&=0xfffffffe（bit0 清）＋[+0x20]|=0x4＝攻击
//! 记录域对象）＝0x6f22 带击杀/功勋分配域：FUN_6f22d6b0（147B/10blk；
//! vt+0xec→EBX<0xc 界；FUN_6f66ea60(this,1)→[EBP−0xc]；[+0x248]&0x10→
//! [EBP−0x8]（CUnit 位串域 bit4 站 0x6f22d6da）；FUN_6f667100→[EBP−0x4]；
//! 英雄门二件 {byte[+0x33]−0x41≤0x19（'A'..'Z'）∧[+0x5c]&0x40000000==0→
//! FUN_6f667a20(this) 加值＝E-0257 增补七 byte33 家族 join＋EV25 6f67ead0
//! 同极性 join}→分路 {[EBP−0x8]==0∧[EBP−0xc]==0→路A {+0x6c,+0x3c+4i}／
//! 否则→路B {+0x34,+0x4+4i}＝功勋/经验双表候选〔ESI 容器对象类沿留〕}）。
//! 本节纯登记零行为。
//! **EV27 'turret' 串表闭合收账（WSIM-W24 纯消费注记级 R306〔班中 CAM-PLACEMENT-W 2d85e989＋CAM-OVLEMPTY-W 80c8d8d4 两笔先落库占 R304/R305＝按「先落库保号、后到让号」让号〕，2026-12-13；
//! 单源＝`docs/evidence/e0340.md` 增补十七③，零行为改动）**＝上节
//! FUN_6f481000「全名 'turret' 拼写与附着点语义归按需串表取证」现态收口＝
//! Game.dll 全文件字节序列 `74 75 72 72 65 74` 唯一命中 @0x6fa503d1＝
//! "bone_turret" 字符串内子串（bone_ 前缀附着点族池 .rdata：bone_chest/
//! bone_foot/bone_hand/bone_head/bone_turret＋短形 chest/feet/hand/head/
//! origin/overhead/sprite/weapon/rear）；独立 "turret\0" 串全文件不存在＝
//! EV26/R301「BE 'turr' 采信」裁定串表兑现＝附着点名族前四字节，语义域＝
//! 模型炮塔/转塔附着点（FUN_6f186d70 SetUnitLookAt/ResetUnitLookAt 链
//! e0318 join 语境维持）。本节纯登记零行为。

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
mod death_guard;
mod due_launch;
mod effect_assembly;
mod effect_bodies;
mod effect_publish;
mod execute;
mod supplement_one;

pub use cycle::*;
pub use death::*;
pub use death_guard::*;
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
