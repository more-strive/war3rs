// ===== 死亡处理（FUN_6f656da0 七步全序；callee 级=E-0264 面⑤） =====

use super::*;

use crate::world_runtime::unit_anim::lifecycle::{DeathTransitionInputs, DeathTransitionOutcome};
use crate::world_runtime::unit_anim::media::UnitMedia;
use crate::world_runtime::unit_anim::UnitAnim;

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
    /// **E-0340EV2 ③ label 勘误候选**：FUN_6f662900＝record[0x18] 供给量读
    /// （读方格＝P+0x80 供给格）——「赏金」语义候选不成立，归 E-0247 归属窗
    /// 裁定（e0247.md 勘误注记二）；字段承载与行为面零改动。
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
    /// E-0340EV2 ③ join：写方 stat 格＝P+0x80 供给格、峰值＝
    /// **CPlayerWar3+0x248 食物供给历史峰值**（delta 源 FUN_6f662900＝
    /// record[0x18]；E-0333 ② 格 join）——「赏金」label 勘误候选见上。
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
    /// ⓪死亡转移一次（E-0336 增补（二）＝e0247.md「增补四（UANIM-EV3）」；仅
    /// [`death_process_with_death_transition`] 产生——`death_process` 既有调用序零变化）。
    /// **序＝引擎时序（R141/UANIM-EV4 §(二)）**：转移在七步**之前**（0xd019f 守卫
    /// FUN_6f65c480 内、先于 0xD0164→FUN_6f656da0 七步）——本 op 居 ops 首行。
    DeathTransitionDispatched { outcome: DeathTransitionOutcome },
}

/// 死亡处理器写面并集（E-0247 ⑤腐化就位 `0x200`＋⑥旗标步 `0x100|0x20`——
/// 同 dword 单源 OR 写；读侧 DEAD=bit8=0x100〔E-0318 R444 契约〕；位选择性
/// =R449 套件钉值：仅 0x100→1·仅 0x20/仅 0x200→0）。承伤/死亡链路→世界态
/// `UnitRecord.flags_5c` 同步的产品写面（E-0318 R449 沿留②消费面——
/// `TickExecDomain::apply_death_chain_flags_5c` 单源消费；步序 journal 内
/// 逐行承载）。
pub const DEATH_WRITE_FACE_5C: u32 =
    rd::gates::FLAG_DEAD | chain_gates::DEATH_FLAG_0X20 | decay_mod::FLAG_READY_0x200;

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

// ===== 死亡站的动画投递（E-0336 增补（二）＝e0247.md「增补四（UANIM-EV3）」；UANIM-W4 消费） =====

/// 死亡站的动画转移通道（调用方持有的单位面；引擎序＝转移**先于** `death_process` 七步——
/// UANIM-W5 改置，见 [`death_process_with_death_transition`]）。
#[derive(Debug)]
pub struct DeathAnimChannel<'a> {
    pub anim: &'a mut UnitAnim,
    pub media: &'a UnitMedia,
    /// `unit+0x5c`（调用方持有——死亡处理已置 `0x100|0x20|0x200` 的镜像由调用方带）。
    pub flags_5c: &'a mut u32,
    /// `unit+0x60` bit6（0xD0157 条件支的 edi；字段语义未取证——显式输入）。
    pub f60_bit6: bool,
    /// 树内外部调用读数（`FUN_6f46f040`／`FUN_6f631570`／`FUN_6f1e7af0`）。
    pub ext: DeathTransitionInputs,
}

/// 死亡站宿主侧包装＝**死亡转移一次（前置）＋死亡处理七步**。
///
/// 引擎时序（R141/UANIM-EV4 §(二) 定谳；E-0247 增补三/四复验）：HP 跨早警带→0xd019f→
/// FUN_6f65c480 守卫→**死亡转移 `FUN_6f65ab50(1,1)`（站 0x6f65c51a，守卫内）**→（后续路径）
/// 0xD0164→`FUN_6f656da0` 七步。本包装按引擎序：转移先于七步——
/// `DeathTransitionDispatched` 居 `report.ops` 首行（R124 尾行接线＝时序偏差，已按证据改置）。
///
/// 实参＝宿主侧站形 **(1,1)**（arg0=1／arg1=1——`FUN_6f65ab50` 恰 2 E8 方：`FUN_6f5c8a80(0,0)`
/// 解挂体与本站 (1,1)；R124 旧取 (0,0)＝解挂体形，非死亡站宿主）。行为差：arg1≠0 ⇒ 转移树尾
/// 投 0xD0155（MSG_DEATH——处理器经 [`UnitAnim::post_message`] 既有建模）；arg0≠0 ⇒ 无
/// `FUN_6f655ee0`/`FUN_6f6607d0` 调用记录。`ch.flags_5c`＝调用方持有的 `[unit+0x5c]` 镜像
/// （转移站读**死亡前**旗域——前置后七步置的 0x200/0x100/0x20 不在转移可见面）。
/// 死亡解挂体 `FUN_6f5c8a80` 的其余内部步骤与 `FUN_6f65c480` 体尾（0xD0153/0xD0178/0xD0144
/// ＋`FUN_6f675070(4)`＋尾跳 `FUN_6f6607d0`）未入本包装——见 e0247.md 增补三/四。
/// [`death_process`] 的既有签名与行为零变化（`execute.rs` 的 `None` 通道路径＝既有形）。
pub fn death_process_with_death_transition(
    inputs: &DeathProcessInputs,
    target: &mut AttackTargetFace,
    ch: DeathAnimChannel<'_>,
) -> DeathProcessReport {
    // 转移一次（前置——引擎 0xd019f 守卫内站 0x6f65c51a 的 (1,1) 形）。
    let outcome = ch
        .anim
        .death_transition(ch.media, ch.flags_5c, false, true, ch.f60_bit6, ch.ext);
    let mut report = death_process(inputs, target);
    report
        .ops
        .insert(0, DeathProcessOp::DeathTransitionDispatched { outcome });
    report
}
