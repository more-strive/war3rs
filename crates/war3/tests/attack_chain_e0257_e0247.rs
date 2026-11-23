//! 攻击执行链接线测试（E-0257/E-0240/E-0247/E-0263/E-0264 消费刀；
//! 纯消费零新取证，2026-11-18）。
//!
//! oracle 全部源自登记证据钉值，非实现表达式回抄：
//! - dt=0x10：FUN_6f476f80 caseD_1 伤害包构造实参 `uVar8=0x10` 字面量
//!   （`_dump/e0257-atk/6f476f80.txt` L137/L138）——**dt≠0x2 ⇒ 管线护甲支
//!   （`DT_BIT_ARMOR` 精确相等门）不进**（armor 不减伤=已登记管线行为）；
//! - flags 0x100/0x180：`param_3!=0 ? 0x180 : 0x100`（同 dump L130-133；
//!   param_3=`*(u16*)(unit+0x22)&1`——FUN_6f47ce80 L15）；
//! - 掷算：`base×(Σ(draw×sides>>32)+plus)`，draw=0x80000000→每骰
//!   =(2^31×6)>>32=3、draw=0xFFFFFFFF→每骰=5（乘积位移直算）；
//! - cap=DAT_6fbb81d8=1.0f 运行期值（E-0269 定谳）——同值兼掷算 base 与
//!   DamageBonus 直过门（b==cap 不乘）；
//! - 死亡跨越：0.1f 早警下界（DAT_6fb593e0）+阻死观察者（E-0247 增补）；
//! - 七步序+三键序：E-0247 FUN_6f656da0 全序×E-0263 引擎序
//!   0x80214→0x80235→0x80259；赏金门=+0x19&0x800（E-0264 面⑤）；
//! - 重调度站通道集：FUN_6f509f90→A,D,C,B（E 不动）/FUN_6f50a010→A,E
//!   （dump `_dump/e0257-atk/6f509f90.txt`/`6f50a010.txt` 逐站）。

use war3::entity_store::DeathGateOutcome;
use war3::world_runtime::attack_chain::{
    attr_bonus_anchor, begin_decay, death_process, effect_case_slot, execute_attack,
    resolve_target, AttackChainEvent, AttackChainOp, AttackCycleState, AttackExecuteInputs,
    AttackOutcome, AttackTargetFace, ChannelId, DeathProcessInputs, DeathProcessOp, MissInputs,
    ReArmValues, TargetResolution, TimerObjectPresence, WeaponSlotInputs, APPLY_GATE_SLOT_154,
    ATTR_BONUS_KEYS, EFFECT_CASE_SLOTS, EXECUTE_CALLERS,
};
use war3::world_runtime::receive_damage::{
    DamageModifier, GamePlaySource, ReceiveDamageInputs, RuntimeGlobals, UnitDamageState,
};
use war3::world_runtime::unit_decay::{DecayOp, DecayUnitState};

/// 固定对象数据（计划档「验收输入」）：攻击者 0x11/目标 0x22，武器槽
/// 2d6+plus_a=1（weapon_type=1 已证命中路径），目标 life band [0,30]。
const ATTACKER: u32 = 0x11;
const TARGET: u32 = 0x22;

/// DamageBonus/Ethereal 全 1.0 直过表（b==cap 不乘——cap=1.0 同值）。
struct Gp;
impl GamePlaySource for Gp {
    fn custom_table_present(&self) -> bool {
        false
    }
    fn custom_read(&self, _: &str, _: u32) -> Option<f32> {
        None
    }
    fn default_read(&self, _: &str, _: u32) -> Option<f32> {
        Some(1.0)
    }
}

fn weapon(wtype: i32) -> WeaponSlotInputs {
    WeaponSlotInputs {
        dice: 2,
        sides: 6,
        plus_a: 1.0,
        plus_b: 0.0,
        weapon_type: wtype,
        weapon_sound: 0x0a,
    }
}

fn target_face(life: f32) -> AttackTargetFace {
    AttackTargetFace {
        handle: TARGET,
        damage: UnitDamageState::new(
            0,
            0,
            0,
            5.0, // armor_e0——dt=0x10 不进护甲支（断言面）。
            0,
            0xffff_ffff,
            0xffff_ffff,
            war3::world_runtime::receive_damage::LifeStat::new(life, 0.0, 30.0),
        ),
        decay: DecayUnitState::default(),
    }
}

fn death_inputs() -> DeathProcessInputs {
    DeathProcessInputs {
        dying: TARGET,
        killer: Some(ATTACKER),
        flags_0x19: 0x800, // 赏金门开（E-0264 面⑤ +0x19&0x800）。
        bounty_gold: 7,
        bounty_stat_current: 100,
        dying_order_queue: 2,
    }
}

fn inputs<'a>(weapon: &'a WeaponSlotInputs) -> AttackExecuteInputs<'a> {
    AttackExecuteInputs {
        attacker: ATTACKER,
        ranged_bit: false,
        masks_closed: false,
        walker_target: Some(TARGET),
        ability_flag_0x200: false,
        weapon,
        weapon_index: 0,
        miss: MissInputs::default(),
        missile_flag: true,
        apply_gate_open: true,
        effect_band_handled: false,
        death: death_inputs(),
    }
}

fn rd_inputs() -> ReceiveDamageInputs {
    let mut i = ReceiveDamageInputs::none();
    // Execute 承伤调用实参 `(packet, 1, 0)`——param_3=attack 旗真。
    i.attack_flag = true;
    i
}

/// execute_attack 全参装配（固定 cap=DAT_6fbb81d8 运行期 1.0f——E-0269）。
fn run(
    inputs: &AttackExecuteInputs<'_>,
    cycle: &AttackCycleState,
    target: Option<&mut AttackTargetFace>,
    draws: &mut dyn Iterator<Item = u64>,
) -> war3::world_runtime::attack_chain::AttackExecuteReport {
    let mut globals = RuntimeGlobals::new(1.0);
    let mut empty: [&mut dyn DamageModifier; 0] = [];
    let rd = rd_inputs();
    execute_attack(
        inputs,
        cycle,
        target,
        &mut globals,
        &Gp,
        &rd,
        &mut empty,
        draws,
    )
}

// ── T1 目标解析（掩码对+flag0x200 门） ─────────────────────────────────

#[test]
fn t1_target_resolution_gates() {
    // 掩码对关闭 + flag0x200 清 → 静默返回（FUN_6f476f80 L88-92）。
    assert_eq!(
        resolve_target(true, None, false),
        TargetResolution::SilentReturn
    );
    // 掩码对关闭 + flag0x200 置 → 无目标继续。
    assert_eq!(
        resolve_target(true, None, true),
        TargetResolution::NoTargetContinue
    );
    // 掩码对开 + 走查无目标 + flag 清 → 静默返回。
    assert_eq!(
        resolve_target(false, None, false),
        TargetResolution::SilentReturn
    );
    // 走查有目标 → Target。
    assert_eq!(
        resolve_target(false, Some(TARGET), false),
        TargetResolution::Target(TARGET)
    );
    // 全链：掩码关+flag 清 → SilentReturn 零伤害行。
    let w = weapon(1);
    let mut i = inputs(&w);
    i.masks_closed = true;
    i.walker_target = None;
    let report = run(
        &i,
        &AttackCycleState::default(),
        None,
        &mut std::iter::repeat(0),
    );
    assert_eq!(report.outcome, AttackOutcome::SilentReturn);
    assert!(report.events.is_empty());
    // 无目标+flag0x200 置：命中路径走到应用门即止（零承伤）。
    let mut i2 = inputs(&w);
    i2.masks_closed = true;
    i2.ability_flag_0x200 = true;
    i2.walker_target = None;
    let report2 = run(
        &i2,
        &AttackCycleState::default(),
        None,
        &mut std::iter::repeat(0),
    );
    assert_eq!(report2.outcome, AttackOutcome::ApplyGateClosed);
    assert!(report2
        .ops
        .contains(&AttackChainOp::ApplyGate { open: false }));
}

// ── T2 武器 switch（{1,4} 命中/2..8 结构化 Unsupported/default 零动作） ──

#[test]
fn t2_weapon_switch_branches() {
    let cycle = AttackCycleState::default();
    for wtype in [1, 4] {
        let w = weapon(wtype);
        let mut t = target_face(30.0);
        let report = run(
            &inputs(&w),
            &cycle,
            Some(&mut t),
            &mut std::iter::repeat(0x8000_0000),
        );
        assert!(
            matches!(report.outcome, AttackOutcome::Hit { .. }),
            "wtype={wtype}"
        );
    }
    for wtype in [2, 3, 5, 6, 7, 8] {
        let w = weapon(wtype);
        let mut t = target_face(30.0);
        let report = run(&inputs(&w), &cycle, Some(&mut t), &mut std::iter::repeat(0));
        // E-0257 增补一：效果派发骨架（六槽表；handled=false 默认供给）。
        let slot = effect_case_slot(wtype).unwrap();
        assert_eq!(
            report.outcome,
            AttackOutcome::EffectBranch {
                wtype,
                slot,
                handled: false
            },
            "wtype={wtype}"
        );
        // 引擎序勘正：伤害包/掷算 op 在 switch 前恒发（效果 case 亦然）。
        let rolled = report
            .ops
            .iter()
            .any(|o| matches!(o, AttackChainOp::DamageRolled { .. }));
        let packet = report
            .ops
            .iter()
            .any(|o| matches!(o, AttackChainOp::PacketBuilt { .. }));
        assert!(rolled && packet, "wtype={wtype} 伤害包前置");
        assert_eq!(t.damage.life.value_78, 30.0, "效果分支零承伤（深域未证）");
    }
    // default（0）=已证零动作。
    let w = weapon(0);
    let mut t = target_face(30.0);
    let report = run(&inputs(&w), &cycle, Some(&mut t), &mut std::iter::repeat(0));
    assert_eq!(report.outcome, AttackOutcome::DefaultNoDamage { wtype: 0 });
    assert_eq!(t.damage.life.value_78, 30.0);
}

// ── T3 miss 三源（MissText 零承伤） ─────────────────────────────────────

#[test]
fn t3_miss_sources_and_zero_damage() {
    // ①闪避总站命中：rate=0.5+EvadeAttack 真。
    let w = weapon(1);
    let mut i = inputs(&w);
    i.miss.evasion_abilities = vec![war3::world_runtime::attack_exec::EvasionAbility {
        rate: 0.5,
        evade_attack: Some(true),
    }];
    let mut t = target_face(30.0);
    let report = run(
        &i,
        &AttackCycleState::default(),
        Some(&mut t),
        &mut std::iter::repeat(0),
    );
    assert_eq!(report.outcome, AttackOutcome::Missed);
    assert!(report.ops.contains(&AttackChainOp::MissText));
    assert_eq!(t.damage.life.value_78, 30.0, "miss 零承伤");
    assert_eq!(
        report.events,
        vec![AttackChainEvent::Missed {
            attacker: ATTACKER,
            target: TARGET
        }]
    );
    // ③ChanceToMiss 门开∧高低地（h_att<h_def）。
    let mut i3 = inputs(&w);
    i3.miss.chance_to_miss_draw_ge = true;
    i3.miss.attacker_height = 5.0;
    i3.miss.defender_height = 9.0;
    let mut t3 = target_face(30.0);
    let report3 = run(
        &i3,
        &AttackCycleState::default(),
        Some(&mut t3),
        &mut std::iter::repeat(0),
    );
    assert_eq!(report3.outcome, AttackOutcome::Missed);
    // 等高（h_att≥h_def）→命中。
    i3.miss.defender_height = 5.0;
    let mut t3b = target_face(30.0);
    let report3b = run(
        &i3,
        &AttackCycleState::default(),
        Some(&mut t3b),
        &mut std::iter::repeat(0x8000_0000),
    );
    assert!(matches!(report3b.outcome, AttackOutcome::Hit { .. }));
}

// ── T4 命中数值+包字段全钉（dt=0x10/flags/weapontype/attack_type=0） ──

#[test]
fn t4_hit_amount_and_packet_fields() {
    let w = weapon(1);
    // 近战位（ranged=0→flags 0x100）：draw=0x80000000→每骰 3→2d6=6+plus 1=7。
    let mut t = target_face(30.0);
    let report = run(
        &inputs(&w),
        &AttackCycleState::default(),
        Some(&mut t),
        &mut std::iter::repeat(0x8000_0000),
    );
    let AttackOutcome::Hit {
        applied,
        life_after,
        death,
    } = report.outcome
    else {
        panic!("{:?}", report.outcome)
    };
    assert_eq!(applied, 7.0);
    assert_eq!(life_after, 23.0);
    assert_eq!(death, DeathGateOutcome::AboveEarlyWarn);
    assert!(report.ops.contains(&AttackChainOp::PacketBuilt {
        flags: 0x100,
        dt: 0x10,
        weapon_type: 0x0a,
        attack_type: 0,
    }));
    // 远程位（unit+0x22&1=1→flags 0x180）。
    let mut i = inputs(&w);
    i.ranged_bit = true;
    let mut t2 = target_face(30.0);
    let report2 = run(
        &i,
        &AttackCycleState::default(),
        Some(&mut t2),
        &mut std::iter::repeat(0x8000_0000),
    );
    assert!(report2.ops.contains(&AttackChainOp::PacketBuilt {
        flags: 0x180,
        dt: 0x10,
        weapon_type: 0x0a,
        attack_type: 0
    }));
    // draw=0xFFFFFFFF→每骰 5→2d6=10+1=11（掷算值域上界侧）。
    let mut t3 = target_face(30.0);
    let report3 = run(
        &inputs(&w),
        &AttackCycleState::default(),
        Some(&mut t3),
        &mut std::iter::repeat(0xFFFF_FFFF),
    );
    assert!(matches!(report3.outcome, AttackOutcome::Hit { applied, .. } if applied == 11.0));
}

// ── T5 dt 门与护甲边界（dt=0x10 不进护甲支——已登记管线行为） ──────────

#[test]
fn t5_dt_gate_armor_not_applied_for_attack_packets() {
    let w = weapon(1);
    let mut t = target_face(30.0); // armor_e0=5.0。
    let report = run(
        &inputs(&w),
        &AttackCycleState::default(),
        Some(&mut t),
        &mut std::iter::repeat(0x8000_0000),
    );
    // dt=0x10≠DT_BIT_ARMOR(0x2) ⇒ DefenseArmor 公式支不进：applied=原量 7
    //（护甲 5 未减伤；护甲对攻击的生效站=FUN_6f6620e0 体未档——计划档未决⑤）。
    assert!(matches!(report.outcome, AttackOutcome::Hit { applied, .. } if applied == 7.0));
    assert_eq!(t.damage.life.value_78, 23.0);
    // DamageBonus attack_type=0（构造器写 0）→Spells 组直过（b==cap 不乘）。
    assert!(report.ops.contains(&AttackChainOp::PipelineApplied {
        applied: 7.0,
        final_amount: 7.0,
        life_after: 23.0,
        death: DeathGateOutcome::AboveEarlyWarn
    }));
}

// ── T6 致死+七步全序+三键发射 ───────────────────────────────────────────

#[test]
fn t6_lethal_death_seven_steps_and_emission() {
    let w = weapon(1);
    let mut t = target_face(10.0); // draw=0xFFFFFFFF→amount 11→life 0。
    let report = run(
        &inputs(&w),
        &AttackCycleState::default(),
        Some(&mut t),
        &mut std::iter::repeat(0xFFFF_FFFF),
    );
    let AttackOutcome::Hit { applied, death, .. } = report.outcome else {
        panic!("{:?}", report.outcome)
    };
    // applied=实际移血量：life 10−11=−1→写终端夹带 [0,30]→written=0→
    // actual=−10（FUN_6f10e2c0 钳制——「伤害超出当前生命部分不落账」）。
    assert_eq!(applied, 10.0);
    assert_eq!(death, DeathGateOutcome::Died);
    // 七步 journal 全序（步序=DEATH_CHAIN_STEPS 引擎序）。
    let death_ops = report.death.as_ref().unwrap().ops.clone();
    let expected = vec![
        DeathProcessOp::HaltOrders { queue_removed: 2 },
        DeathProcessOp::StripBuffs,
        DeathProcessOp::BountyAwarded {
            read: 7,
            current: 100,
            written: 107,
        },
        DeathProcessOp::LifeZeroed { old: 0.0 },
        DeathProcessOp::CorpseCreated { kind: 0x502 },
        DeathProcessOp::DecayReadyBitSet,
        DeathProcessOp::DeathFlagsSet { flags_5c: 0x320 },
        DeathProcessOp::EmitUnitDeath {
            keys: [0x80214, 0x80235, 0x80259],
            killer: Some(ATTACKER),
        },
    ];
    assert_eq!(death_ops, expected, "七步全序+三键引擎序");
    // 状态面：life=0/flags 0x120/腐化就绪位。
    assert_eq!(t.damage.life.value_78, 0.0);
    // 0x320 = 腐化就绪 0x200|死亡 0x100|0x20（同 dword 单源序置位）。
    assert_eq!(t.damage.flags_0x5c, 0x320);
    assert_eq!(t.decay.flags_5c & 0x200, 0x200);
    // 事件行：Damaged→Death（源对象=攻击者/垂死=目标）。
    assert_eq!(
        report.events,
        vec![
            AttackChainEvent::Damaged {
                attacker: ATTACKER,
                target: TARGET,
                amount: 10.0
            },
            AttackChainEvent::Death {
                dying: TARGET,
                killer: Some(ATTACKER),
                keys: [0x80214, 0x80235, 0x80259]
            },
        ]
    );
    // 赏金门关支（+0x19&0x800 清→BountyGateClosed）。
    let mut i = inputs(&w);
    i.death.flags_0x19 = 0;
    let mut t2 = target_face(10.0);
    let report2 = run(
        &i,
        &AttackCycleState::default(),
        Some(&mut t2),
        &mut std::iter::repeat(0xFFFF_FFFF),
    );
    assert!(report2
        .death
        .as_ref()
        .unwrap()
        .ops
        .contains(&DeathProcessOp::BountyGateClosed));
    // 资源支门（+0x19&0x200→意图行）。
    let mut i3 = inputs(&w);
    i3.death.flags_0x19 = 0x200;
    let mut t3 = target_face(10.0);
    let report3 = run(
        &i3,
        &AttackCycleState::default(),
        Some(&mut t3),
        &mut std::iter::repeat(0xFFFF_FFFF),
    );
    assert!(report3
        .death
        .as_ref()
        .unwrap()
        .ops
        .contains(&DeathProcessOp::ResourcesIntent));
}

// ── T7 死亡后再命中（已死防线=重复写零） ───────────────────────────────

#[test]
fn t7_dead_gate_blocks_repeat_hits() {
    let w = weapon(1);
    let mut t = target_face(10.0);
    let r1 = run(
        &inputs(&w),
        &AttackCycleState::default(),
        Some(&mut t),
        &mut std::iter::repeat(0xFFFF_FFFF),
    );
    assert_eq!(
        r1.outcome,
        AttackOutcome::Hit {
            applied: 10.0,
            life_after: 0.0,
            death: DeathGateOutcome::Died
        }
    );
    // 第二击：+0x5c&0x100 已死门→管线 DeadGate 拒（E-0247 重复写零防线）。
    let r2 = run(
        &inputs(&w),
        &AttackCycleState::default(),
        Some(&mut t),
        &mut std::iter::repeat(0xFFFF_FFFF),
    );
    assert!(matches!(
        r2.outcome,
        AttackOutcome::PipelineRefused {
            blocked: war3::world_runtime::receive_damage::DamageBlocked::DeadGate
        }
    ));
    assert_eq!(t.damage.life.value_78, 0.0, "已死零落血");
    assert!(r2.events.is_empty(), "拒绝零事件行");
}

// ── T8 重调度站通道集（FUN_6f509f90/6f50a010 逐站） ────────────────────

#[test]
fn t8_reschedule_station_channel_sets() {
    let mut cycle = AttackCycleState::default();
    let values = ReArmValues {
        a: 1.0,
        b: 2.0,
        c: 3.0,
        d: 4.0,
        e: 5.0,
    };
    let presence = TimerObjectPresence {
        obj_1e8_present: true,
        obj_1ec_present: true,
    };
    // FUN_6f509f90：+0xa8+=δ→A,D,C,B（E 不动）。
    let r = cycle.attack_happened(0.0, 3, &values, presence);
    assert_eq!(r.station, 0x6f50_9f90);
    assert_eq!(
        r.armed,
        vec![ChannelId::A, ChannelId::D, ChannelId::C, ChannelId::B]
    );
    assert_eq!(cycle.count_0xa8, 3);
    assert_eq!(cycle.timers.due(ChannelId::A), Some(1.0));
    assert_eq!(cycle.timers.due(ChannelId::B), Some(2.0));
    assert_eq!(cycle.timers.due(ChannelId::C), Some(3.0));
    assert_eq!(cycle.timers.due(ChannelId::D), Some(4.0));
    assert_eq!(cycle.timers.due(ChannelId::E), None, "E 不在 509f90 站");
    // 对象缺位：1e8 缺→A/D 不臂；1ec 缺→C 不臂；B 无条件。
    let mut c2 = AttackCycleState::default();
    let r2 = c2.attack_happened(
        0.0,
        0,
        &values,
        TimerObjectPresence {
            obj_1e8_present: false,
            obj_1ec_present: false,
        },
    );
    assert_eq!(r2.armed, vec![ChannelId::B]);
    assert_eq!(c2.timers.due(ChannelId::A), None);
    // FUN_6f50a010：stat 读+写→A,E。
    let r3 = cycle.stat_write_happened(0.0, 1, &values, presence);
    assert_eq!(r3.station, 0x6f50_a010);
    assert_eq!(r3.armed, vec![ChannelId::A, ChannelId::E]);
    assert_eq!(cycle.stat_0x94, 1);
    assert_eq!(cycle.timers.due(ChannelId::E), Some(5.0));
}

// ── T9 连击+RNG 流推进+攻击后重调度接线 ─────────────────────────────────

#[test]
fn t9_multi_attack_stream_with_reschedule() {
    let w = weapon(1);
    let mut cycle = AttackCycleState::default();
    let values = ReArmValues {
        a: 1.0,
        b: 1.0,
        c: 1.0,
        d: 1.0,
        e: 1.0,
    };
    let presence = TimerObjectPresence {
        obj_1e8_present: true,
        obj_1ec_present: true,
    };
    let mut t = target_face(30.0);
    // draws 流：第一击 0x80000000（7.0）、第二击 0xFFFFFFFF（11.0）。
    let mut draws = [0x8000_0000u64, 0xFFFF_FFFFu64]
        .into_iter()
        .flat_map(|d| [d, d]);
    let r1 = run(&inputs(&w), &cycle, Some(&mut t), &mut draws.by_ref());
    assert!(matches!(r1.outcome, AttackOutcome::Hit { applied, .. } if applied == 7.0));
    // 攻击发生→FUN_6f509f90 重调度。
    cycle.attack_happened(0.0, 1, &values, presence);
    assert_eq!(cycle.timers.due(ChannelId::A), Some(1.0));
    let r2 = run(&inputs(&w), &cycle, Some(&mut t), &mut draws.by_ref());
    assert!(matches!(r2.outcome, AttackOutcome::Hit { applied, .. } if applied == 11.0));
    assert_eq!(t.damage.life.value_78, 30.0 - 7.0 - 11.0);
    // 两击一次死亡皆无。
    assert!(r1.death.is_none() && r2.death.is_none());
    assert_eq!(
        r2.events,
        vec![AttackChainEvent::Damaged {
            attacker: ATTACKER,
            target: TARGET,
            amount: 11.0
        }]
    );
}

// ── T10 攻击者死亡停单边界 ──────────────────────────────────────────────

#[test]
fn t10_attacker_halted_blocks_execution() {
    let w = weapon(1);
    let mut cycle = AttackCycleState::default();
    cycle.halt(); // 死亡处理器第一步 vt+0x98 停单面。
    let mut t = target_face(30.0);
    let report = run(&inputs(&w), &cycle, Some(&mut t), &mut std::iter::repeat(0));
    assert_eq!(report.outcome, AttackOutcome::SilentReturn);
    assert!(report.ops.is_empty());
    assert_eq!(t.damage.life.value_78, 30.0, "停单攻击者零伤害");
}

// ── T11 时序推进与暂停（机械面） ────────────────────────────────────────

#[test]
fn t11_timer_advance_and_pause() {
    let mut cycle = AttackCycleState::default();
    let values = ReArmValues {
        a: 5.0,
        b: 1.0,
        c: 0.0,
        d: 2.0,
        e: 0.0,
    };
    cycle.attack_happened(
        0.0,
        0,
        &values,
        TimerObjectPresence {
            obj_1e8_present: true,
            obj_1ec_present: false,
        },
    );
    // A(5)/D(2)/B(1)：t=4 到期 B、D（字母序）；t=5 到期 A。
    assert_eq!(cycle.tick(4.0), vec![ChannelId::B, ChannelId::D]);
    assert_eq!(cycle.tick(5.0), vec![ChannelId::A]);
    assert_eq!(cycle.timers.due(ChannelId::A), None, "fire 即消费");
    // 二臂走 stat 站（FUN_6f50a080——仅 A）：A due=10。
    cycle.count_0x94_added(
        5.0,
        0,
        &values,
        TimerObjectPresence {
            obj_1e8_present: true,
            obj_1ec_present: false,
        },
    );
    // 暂停=宿主不给新 now：重复同刻 tick 零 fire。
    assert!(cycle.tick(5.0).is_empty());
    assert!(cycle.tick(5.0).is_empty());
    assert_eq!(cycle.tick(10.0), vec![ChannelId::A], "恢复后按 due 触发");
}

// ── T12 确定性重放（同输入+同 draws⇒同 journal/状态） ──────────────────

#[test]
fn t12_deterministic_replay() {
    let w = weapon(1);
    let run_once = |life: f32| {
        let mut t = target_face(life);
        let draws_vec = vec![0x8000_0000u64, 0x8000_0000];
        let mut draws = draws_vec.into_iter();
        (
            run(
                &inputs(&w),
                &AttackCycleState::default(),
                Some(&mut t),
                &mut draws.by_ref(),
            ),
            t,
        )
    };
    let (r1, t1) = run_once(12.0);
    let (r2, t2) = run_once(12.0);
    assert_eq!(r1, r2);
    assert_eq!(t1, t2);
}

// ── T13 边界拒面（stop/replace=结构化；追击=信息面不判距离） ────────────

#[test]
fn t13_order_control_and_chase_boundaries() {
    use war3::world_runtime::attack_chain::{ChaseGap, OrderControlUnsupported};
    // stop/replace：E-0250 沿留⑨ 未证——结构化拒面（不静默）。
    assert!(OrderControlUnsupported::Stop.name().contains("unproven"));
    assert!(OrderControlUnsupported::Replace.name().contains("unproven"));
    // 追击边界行：距离门站未证——不承载距离值。
    let gap = ChaseGap {
        attacker: ATTACKER,
        target: Some(TARGET),
        note: ChaseGap::NOTE,
    };
    assert_eq!(gap.note, ChaseGap::NOTE);
    assert!(ChaseGap::NOTE.contains("range gate station unproven"));
}

// ── 增补：死亡处理直调（免命中路径）+腐化触发站 ─────────────────────────

#[test]
fn death_process_direct_and_decay_begin() {
    let mut t = target_face(3.0);
    t.damage.life.value_78 = 0.5; // 管线后低血像。
    let report = death_process(&death_inputs(), &mut t);
    assert_eq!(report.emission.keys, [0x80214, 0x80235, 0x80259]);
    assert_eq!(report.emission.dying, TARGET);
    assert_eq!(report.emission.killer, Some(ATTACKER));
    // ④life 归零（FUN_6f03afb0 直写）。
    assert_eq!(t.damage.life.value_78, 0.0);
    // 腐化触发站（死亡处理器只置就绪位；FUN_6f67e8c0=独立后续站）。
    let mut journal = Vec::new();
    let fired = begin_decay(&mut t, 60.0, 30.0, &mut journal);
    assert!(fired);
    assert!(journal.contains(&DecayOp::DecayingBitSet));
    assert!(journal
        .iter()
        .any(|op| matches!(op, DecayOp::Armed(a) if a.timer_key_armed)));
    assert_eq!(t.decay.flags_5c & 0x400, 0x400, "腐化中位");
}

// ── E-0257 增补一（2026-11-20 w43 R2：case 判读+e0257g 消费） ──────────

/// 六效果槽表+第七槽+属性名表+挂接锚（e0257g raw 直证）。
#[test]
fn effect_slots_attr_table_callers() {
    // 六 case 槽表（FUN_6f662xxx 六体同构唯一差异）。
    assert_eq!(
        EFFECT_CASE_SLOTS,
        &[
            (2, 0x150),
            (3, 0x140),
            (5, 0x14c),
            (6, 0x148),
            (7, 0x144),
            (8, 0x13c)
        ]
    );
    for (w, s) in EFFECT_CASE_SLOTS {
        assert_eq!(effect_case_slot(*w), Some(*s));
    }
    assert_eq!(effect_case_slot(1), None, "case 1/4 走 caseD_1 非效果槽");
    assert_eq!(effect_case_slot(4), None);
    // caseD_1 应用门=第七槽 0x154（e0278e 定谳互证）。
    assert_eq!(APPLY_GATE_SLOT_154, 0x154);
    // 属性加成名表（五体名串引擎原文；沿留①勘正）。
    assert_eq!(attr_bonus_anchor("StrAttackBonus"), Some(0x6f50_afe0));
    assert_eq!(attr_bonus_anchor("AgiAttackSpeedBonus"), Some(0x6f50_b030));
    assert_eq!(attr_bonus_anchor("AgiDefenseBase"), Some(0x6f50_b0b0));
    assert_eq!(attr_bonus_anchor("AgiDefenseBonus"), Some(0x6f50_b0b0));
    assert_eq!(attr_bonus_anchor("AgiMoveBonus"), Some(0x6f50_b3c0));
    assert_eq!(attr_bonus_anchor("IntManaBonus"), Some(0x6f50_b2a0));
    assert_eq!(ATTR_BONUS_KEYS.len(), 5);
    // Execute 上游两站（procedure_callers 直证）。
    assert_eq!(EXECUTE_CALLERS, &[0x6f47_ce80, 0x6f4e_ded0]);
}

/// case 4 恒投掷（param_1=0x1——case dump 直证）与投掷旗门。
#[test]
fn case4_forced_missile_and_flag_gate() {
    let cycle = AttackCycleState::default();
    // case 1 + missile_flag=false：无弹道行。
    let w = weapon(1);
    let mut i = inputs(&w);
    i.missile_flag = false;
    let mut t = target_face(30.0);
    let report = run(
        &i,
        &cycle,
        Some(&mut t),
        &mut std::iter::repeat(0x8000_0000),
    );
    assert!(matches!(report.outcome, AttackOutcome::Hit { .. }));
    assert!(
        !report
            .ops
            .iter()
            .any(|o| matches!(o, AttackChainOp::MissileSpawn { .. })),
        "case 1 无投掷旗→零弹道"
    );
    // case 4 + missile_flag=false：弹道恒发。
    let w4 = weapon(4);
    let mut i4 = inputs(&w4);
    i4.missile_flag = false;
    let mut t4 = target_face(30.0);
    let report4 = run(
        &i4,
        &cycle,
        Some(&mut t4),
        &mut std::iter::repeat(0x8000_0000),
    );
    assert!(matches!(report4.outcome, AttackOutcome::Hit { .. }));
    assert!(
        report4
            .ops
            .iter()
            .any(|o| matches!(o, AttackChainOp::MissileSpawn { .. })),
        "case 4 param_1 恒 1→弹道恒发"
    );
}

/// 效果带应答 handled=true 供给臂（骨架行承载；深域不落行为）。
#[test]
fn effect_band_handled_arm() {
    let cycle = AttackCycleState::default();
    let w = weapon(6);
    let mut i = inputs(&w);
    i.effect_band_handled = true;
    let mut t = target_face(30.0);
    let report = run(&i, &cycle, Some(&mut t), &mut std::iter::repeat(0));
    assert_eq!(
        report.outcome,
        AttackOutcome::EffectBranch {
            wtype: 6,
            slot: 0x148,
            handled: true
        }
    );
    assert_eq!(
        t.damage.life.value_78, 30.0,
        "handled 臂仍零承伤（深域未证）"
    );
}

/// E-0257 增补二：挂接链三锚（到期发射体/订单分发器/攻击臂）。
#[test]
fn r4_hook_chain_anchors() {
    use war3::world_runtime::attack_chain::{
        FN_ATK_DUE_LAUNCHER, FN_ORDER_DISPATCH, ORDER_DISPATCH_ATK_ARM,
    };
    assert_eq!(FN_ATK_DUE_LAUNCHER, 0x6f4e_ded0);
    assert_eq!(FN_ORDER_DISPATCH, 0x6f47_cec0);
    assert_eq!(ORDER_DISPATCH_ATK_ARM, 0xd01b1);
    assert!(EXECUTE_CALLERS.contains(&FN_ATK_DUE_LAUNCHER));
}

/// E-0257 增补三：武器槽选择+装配族收敛锚。
#[test]
fn r5_slot_select_assembly_bases() {
    use war3::world_runtime::attack_chain::{
        EFFECT_ASSEMBLY_BASES, FN_EFFECT_TAIL, FN_WEAPON_SLOT_SELECT,
    };
    assert_eq!(FN_WEAPON_SLOT_SELECT, 0x6f47_9450);
    assert_eq!(FN_EFFECT_TAIL, 0x6f3f_6cc0);
    assert_eq!(
        EFFECT_ASSEMBLY_BASES,
        &[0x6f3f_8930, 0x6f3f_6a50, 0x6f3f_6a00]
    );
}

/// E-0257 增补四：瀑布门+位组装+码族锚（r26 勘正后=raw 直算面）。
#[test]
fn r6_gate_waterfall_anchors() {
    use war3::world_runtime::attack_chain::{
        ATTACK_GATE_CODES, FN_ATTACK_GATE_WATERFALL, FN_BITS_ASSEMBLER,
    };
    assert_eq!(FN_ATTACK_GATE_WATERFALL, 0x6f68_aa30);
    assert_eq!(FN_BITS_ASSEMBLER, 0x6f69_1240);
    // 码族=本门全臂字面量（0xf/0x36/0xbc 非本门返回——0x74/0x98 勘正①入族）。
    assert_eq!(ATTACK_GATE_CODES.len(), 13);
    assert!(
        ATTACK_GATE_CODES.contains(&0xdd)
            && ATTACK_GATE_CODES.contains(&0)
            && ATTACK_GATE_CODES.contains(&0xcd)
    );
    assert!(ATTACK_GATE_CODES.contains(&0x74) && ATTACK_GATE_CODES.contains(&0x98));
    assert!(!ATTACK_GATE_CODES.contains(&0x0f));
}

// ── E-0257 增补四消费（2026-11-23 写码窗：位组装+归一化+瀑布门+双旗） ──

/// 归一化体（FUN_6f68c7b0）——oracle=raw 八项 select 惯用式手算：
/// 段非空贡献 m+b=0（m=−b，2^32 截断）、段空贡献 b、末项 |原值。
#[test]
fn r26_mask_normalize_segments() {
    use war3::world_runtime::attack_exec::normalize_attack_mask;
    // mask=0：八段全空→八项默认位形全补。
    // 0x01000000|0x0001f000|0xc0000000|0x0c000000|0x30000000
    // |0x0e|0x00c00000|0x00100000：byte3=0x01|0xc0|0x0c|0x30=0xFD ⇒
    // 0xFDD1F00E。
    assert_eq!(normalize_attack_mask(0), 0xFDD1_F00E);
    // 仅 0x7fe 段满：其余七段全补（0x7fe 并入）。
    assert_eq!(normalize_attack_mask(0x7FE), 0xFDD1_F7FE);
    // 全默认并集=不动点。
    assert_eq!(normalize_attack_mask(0xFDD1_F00E), 0xFDD1_F00E);
    // 逐段例（段 0x3000000=bits 24,25/段 0x300000=bits 20,21——补位
    // 0x1000000/0x100000 各属其段，仅对侧位可观察「不补」）：
    // 仅 bit25（段 0x3000000 非空）→不补 bit24。
    assert_eq!(normalize_attack_mask(0x0230_07FE) & 0x0100_0000, 0);
    // 仅 bit21（段 0x300000 非空）→不补 bit20；段 0xc00000 空→补全段。
    let n2 = normalize_attack_mask(0x0220_07FE);
    assert_eq!(n2 & 0x0010_0000, 0);
    assert_eq!(n2 & 0x00c0_0000, 0x00c0_0000);
    // 超集恒等（末项 |原值——瀑布门 uVar3≡mask 的结构前提）。
    for x in [0u32, 0x7FE, 0x0220_07FE, 0xFDD1_F00E, 0xFFFF_FFFF] {
        assert_eq!(normalize_attack_mask(x) & x, x, "x={x:#010x}");
    }
}

/// 位组装体（FUN_6f691240）——oracle=raw 逐位手算。
#[test]
fn r26_assemble_bits_self_and_nonself() {
    use war3::world_runtime::attack_exec::{assemble_attack_bits, AttackBitsInputs};
    let base = AttackBitsInputs {
        domain_query: 7,
        self_domain_constant: 7, // 自目标支（vt+0x1c()==FUN_6f667470()）。
        byte_08: 0,
        dword_248: 0,
        byte_33: b'A',
        dword_5c: 0,
        dword_24c: 0,
        vt_114_value: 0,
        vt_13c_value: 0,
    };
    // 自目标最小像：0x100000|0x10000000|0x4000000|0x40000000|0x400000
    // |0x1000000 = 0x55500000。
    assert_eq!(assemble_attack_bits(&base), 0x5550_0000);
    // 满置像：[this+8]&8→0x200000；0x248 三段全置（0x20|8|0x80→
    // 0x20000000|0x8000000|0x80000000）；'Z'→0x400000；[this+0x5c]&0x100
    // →**0x2000000**（勘正②——摘要漏变体）；0x24c=0x30 原样 OR。
    let full = AttackBitsInputs {
        byte_08: 8,
        dword_248: 0x20 | 8 | 0x80,
        byte_33: b'Z',
        dword_5c: 0x100,
        dword_24c: 0x30,
        ..base
    };
    assert_eq!(assemble_attack_bits(&full), 0xAA60_0030);
    // A..Z 域边界（0x41/0x5A 内→0x400000；0x40/0x5B 外→0x800000）。
    let mut edge = base;
    edge.byte_33 = 0x40;
    assert_eq!(assemble_attack_bits(&edge), 0x5590_0000);
    edge.byte_33 = 0x5B;
    assert_eq!(assemble_attack_bits(&edge), 0x5590_0000);
    edge.byte_33 = 0x5A;
    assert_eq!(assemble_attack_bits(&edge), 0x5550_0000);
    // 非自目标支：0x100000|vt114|（vt13c≠0→**0x2000000**〔勘正③〕）。
    let mut non = base;
    non.domain_query = 8;
    non.vt_114_value = 0x0008_0000;
    non.vt_13c_value = 5;
    assert_eq!(assemble_attack_bits(&non), 0x0218_0000);
    non.vt_13c_value = 0;
    assert_eq!(assemble_attack_bits(&non), 0x0118_0000);
    non.byte_08 = 8;
    assert_eq!(assemble_attack_bits(&non), 0x0128_0000);
}

/// 瀑布门（FUN_6f68aa30）全梯——oracle=raw 位段序直算（勘正①=0x74 锚）。
#[test]
fn r26_gate_waterfall_full_ladder() {
    use war3::world_runtime::attack_exec::{
        attack_gate_waterfall, AttackGateInputs, AttackGateTarget,
    };
    let g = |mask: u32,
             flag: u32,
             family: i32,
             target: Option<AttackGateTarget>,
             sub: i32,
             res: i32| {
        attack_gate_waterfall(&AttackGateInputs {
            mask,
            flag_edx: flag,
            family,
            target,
            subgate_p3: 0,
            subgate_p4: 0xffff_ffff,
            next_gate_6f690dd0: 0xEE,
            subgate_6f68a650: sub,
            res_gate_6f470a60: res,
        })
    };
    let no_target = || None;
    let plain_target = || Some(AttackGateTarget { byte60_bit0: false });
    // 头门 0xdd：bit0（ECX|EDX）或 0x7fe 段空。
    assert_eq!(g(0x0100_0000, 0, -1, no_target(), 0, 0), 0xdd, "0x7fe 段空");
    assert_eq!(g(0x7FF, 0, -1, no_target(), 0, 0), 0xdd, "ECX bit0");
    assert_eq!(g(0x7FE, 1, -1, no_target(), 0, 0), 0xdd, "EDX bit0");
    // 位段一（0x3000000=bits 24,25 空）→0x98；变体判定位 bit24∈段 ⇒
    // 0x74=结构死臂字面量（值锚在 ATTACK_GATE_CODES/r6——位段序证伪向量：
    // bit24 置位=段非空→位段一不触发，落位段二）。
    assert_eq!(g(0x7FE, 0, -1, no_target(), 0, 0), 0x98);
    assert_eq!(g(0x7FE | 0x0100_0000, 0, -1, no_target(), 0, 0), 0x5c);
    // 位段二（0x300000 空）→0x5c（0x96=死臂字面量）。
    assert_eq!(g(0x7FE | 0x0200_0000, 0, -1, no_target(), 0, 0), 0x5c);
    // (ECX&0x1e)==0 → 内块整体跳过→全段过=0（0x7E0=0x7fe 减 bits1..4）。
    assert_eq!(g(0xFFF0_07E0, 0, -1, no_target(), 0, 0), 0);
    // 位段三（0xc000000 空，bits26/27 清）→0x9c（0x9b=死臂）。
    assert_eq!(g(0xF230_07FE, 0, -1, no_target(), 0, 0), 0x9c);
    // 子门：family≠-1 时咨询、非零即返；-1 不咨询。
    let full = 0xFFF0_07FE;
    assert_eq!(g(full, 0, 0, no_target(), 0x77, 0), 0x77);
    assert_eq!(g(full, 0, 0, no_target(), 0, 0), 0, "子门零→续走全过");
    assert_eq!(g(full, 0, -1, no_target(), 0x77, 0), 0, "family=-1 不咨询");
    // 0xf 覆写：目标 [+0x60]&1→family=0xf≠-1→子门咨询。
    assert_eq!(
        g(
            full,
            0,
            -1,
            Some(AttackGateTarget { byte60_bit0: true }),
            0x55,
            0
        ),
        0x55
    );
    // 位段四（0xc00000 空，bits22/23 清）→0x72（0x97=死臂）。
    assert_eq!(g(0xFF30_07FE, 0, -1, no_target(), 0, 0), 0x72);
    // 资源门 0xcd：目标在场∧资源门非零∧**归一化** bit22 空（byte2=0xB0：
    // bits 20,21 置过位段二+bit23 置段 0xc00000 非空→T7 零贡献→bit22 维持空）。
    assert_eq!(g(0xFFB0_07FE, 0, -1, plain_target(), 0, 1), 0xcd);
    // 反例：mask bit22 置（byte2=0xF0）→归一化 bit22 置→0xcd 关→全段过。
    assert_eq!(g(0xFFF0_07FE, 0, -1, plain_target(), 0, 1), 0);
    // 反例：资源门零。
    assert_eq!(g(0xFFB0_07FE, 0, -1, plain_target(), 0, 0), 0);
    // 反例：目标缺席。
    assert_eq!(g(0xFFB0_07FE, 0, -1, no_target(), 0, 1), 0);
    // 位段六（0x30000000 空）→0x5c（0x9d=死臂）。
    assert_eq!(g(0xCFF0_07FE, 0, -1, no_target(), 0, 0), 0x5c);
    // 位段七（0xc0000000 空）→0x5c（0x9e=死臂）。
    assert_eq!(g(0x3FF0_07FE, 0, -1, no_target(), 0, 0), 0x5c);
    // 全段过=0。
    assert_eq!(g(0xFFF0_07FE, 0, -1, no_target(), 0, 0), 0);
}

/// 自目标双旗判定体（FUN_6f695270/6f6952b0）。
#[test]
fn r26_self_target_flags() {
    use war3::world_runtime::attack_exec::{self_target_flag_12356, self_target_flag_a4};
    assert!(self_target_flag_a4(true, 4));
    assert!(!self_target_flag_a4(false, 4), "前置查询零→false");
    assert!(!self_target_flag_a4(true, 5), "ECX≠4");
    assert!(self_target_flag_12356(true, 1));
    assert!(self_target_flag_12356(true, 2));
    assert!(self_target_flag_12356(true, 3));
    assert!(self_target_flag_12356(true, 5));
    assert!(self_target_flag_12356(true, 6));
    assert!(!self_target_flag_12356(true, 4), "4 归 a4 体");
    assert!(!self_target_flag_12356(false, 1));
}
