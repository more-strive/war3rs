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
//! - R27（E-0257 增补三/四行为落码，2026-11-23）：武器槽选择域与效果装配族
//!   oracle 全部从 raw 伪码直算（不抄摘要）——raw=`evidence/raw/`
//!   out-20261119233702-e0257i-atk-effect-tail-tm5z.json（#0 公共尾/#1
//!   FUN_6f479450/#2..#6 前缀）、out-20261119234609-e0257j-atk-gates-8bse.json
//!   （#0 FUN_6f68aa30/#1,#2 双旗/#3 FUN_6f691240/#4 FUN_6f3ff2e0/#5
//!   FUN_6f68c7b0）、out-20261119232333-e0257h-atk-deep-5opf.json（#0
//!   FUN_6f4eded0/#5 FUN_6f3f8930/#6 FUN_6f3f6a50）、out-20261118013748-
//!   job-522c.json（E-0269：FUN_6f47c060）、out-20261117070331-e0258-h-events-
//!   twd7.json（FUN_6f667470=`return 0x2b773375`）、`evidence/parsers/_dump/
//!   e0257-atk/6f476f80.txt`（Execute case 臂 L144..L391）；机械转录 oracle=
//!   `.local/r27-attack-consume-20261123/oracle_r27.py`。

use war3::entity_store::DeathGateOutcome;
use war3::world_runtime::attack_chain::{
    assemble_effect, attack_due_launch, attr_bonus_anchor, begin_decay, death_process,
    effect_case_slot, effect_publish, effect_tail, execute_attack, resolve_target,
    AttackChainEvent, AttackChainOp, AttackCycleState, AttackExecuteInputs, AttackOutcome,
    AttackTargetFace, ChannelId, DeathProcessInputs, DeathProcessOp, DueLaunchOutcome,
    EffectAssemblyCall, EffectAssemblyInputs, EffectAssemblyPath, EffectAssemblyUnsupported,
    EffectFieldWrite, EffectObjectAssembly, EffectOwnerVia, EffectPublishInputs,
    EffectPublishOwner, EffectTailInputs, EffectTailResult, MissInputs, ReArmValues,
    TargetResolution, TimerObjectPresence, WeaponSlotInputs, APPLY_GATE_SLOT_154,
    ATTACK_GATE_DEAD_VARIANTS, ATTR_BONUS_KEYS, EFFECT_CASE_SLOTS, EXECUTE_CALLERS,
};
use war3::world_runtime::attack_exec::{
    ability_chain_any_vt_1a0, attack_bits_assemble, attack_gate, mask_normalize, self_flag_a,
    self_flag_b, weapon_slot_select, weapon_slot_valid, AttackBitsInputs, AttackGateInputs,
    AttackGateResult, SelfFlagInputs, WeaponGateSite, WeaponSlotFace, WeaponSlotOp,
    WeaponSlotSelectInputs, WeaponSlotSelectOutcome, WeaponSlotSelectReport, MASK_NORMALIZE_GROUPS,
    UNIT_CLASS_TYPE_ID,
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
        // R27：效果装配输入全零面（local_48=0→公共尾落 FUN_6f3f88b0 未支持臂）。
        effect: EffectAssemblyInputs::default(),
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

/// E-0257 增补四：瀑布门+位组装+码族锚。
#[test]
fn r6_gate_waterfall_anchors() {
    use war3::world_runtime::attack_chain::{
        ATTACK_GATE_CODES, FN_ATTACK_GATE_WATERFALL, FN_BITS_ASSEMBLER,
    };
    assert_eq!(FN_ATTACK_GATE_WATERFALL, 0x6f68_aa30);
    assert_eq!(FN_BITS_ASSEMBLER, 0x6f69_1240);
    // R27 勘正（raw e0257j #0 直算）：可达返回码族七值——原 R6 表把 param_1
    // 改写值 0xf、槽选择体码 0x36/0xbc 与不可达变体混入，且漏 0x98/0x74。
    assert_eq!(
        ATTACK_GATE_CODES,
        &[0x00, 0x5c, 0x72, 0x98, 0x9c, 0xcd, 0xdd]
    );
    assert_eq!(
        ATTACK_GATE_DEAD_VARIANTS,
        &[0x74, 0x96, 0x97, 0x9b, 0x9d, 0x9e]
    );
}

// ══ R27：E-0257 增补三/四行为落码（契约 G1..G10——任务档
// `.zcode/plans/battle-r27-attack-consume-20261123.md`）════════════════════
//
// 预期值全部由 raw 伪码机械转录（oracle_r27.py）直算；raw 文件名逐组标注。

// ── G1 归一化 FUN_6f68c7b0 ── raw out-20261119234609-e0257j-atk-gates-8bse.json #5 ──

#[test]
fn r27_g1_mask_normalize() {
    assert_eq!(MASK_NORMALIZE_GROUPS.len(), 8, "八段（摘要「九段」勘正）");
    // 八项 `(-(uint)((m&S)!=0)&M)+A` 相或：段空→补默认位。
    assert_eq!(mask_normalize(0), 0xfdd1_f00e);
    assert_eq!(mask_normalize(0xffff_ffff), 0xffff_ffff);
    assert_eq!(mask_normalize(0x1), 0xfdd1_f00f);
    assert_eq!(mask_normalize(0x400), 0xfdd1_f400);
    assert_eq!(mask_normalize(0x800), 0xfdd1_f80e);
    assert_eq!(mask_normalize(0x1000), 0xfdd0_100e);
    assert_eq!(mask_normalize(0x2_0000), 0xfdd3_f00e);
    assert_eq!(
        mask_normalize(0x10_0000),
        0xfdd1_f00e,
        "默认位自身不改变结果"
    );
    assert_eq!(mask_normalize(0x20_0000), 0xfde1_f00e);
    assert_eq!(mask_normalize(0x7ff0_0000), 0x7ff1_f00e);
    assert_eq!(mask_normalize(0xfff0_0ffe), 0xfff1_fffe);
    assert_eq!(mask_normalize(0x0000_0ffe), 0xfdd1_fffe);
    assert_eq!(mask_normalize(0xaaa5_5a5a), 0xaaa5_5a5a);
    assert_eq!(mask_normalize(0x1357_9bdf), 0xdf57_9bdf);
    // 性质（由同一式推出——瀑布门负观察的根据）：n(m)⊇m、幂等、八段全非空。
    let mut x: u32 = 0x1234_5678;
    for _ in 0..4096 {
        x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let n = mask_normalize(x);
        assert_eq!(n & x, x, "m={x:#010x}");
        assert_eq!(mask_normalize(n), n, "m={x:#010x}");
        for &(segment, _) in MASK_NORMALIZE_GROUPS.iter() {
            assert!(n & segment != 0, "m={x:#010x} segment={segment:#x}");
        }
    }
}

// ── G2 位组装 FUN_6f691240 ── raw …e0257j-atk-gates-8bse.json #3 ──

fn bits(obj_type_id: u32) -> AttackBitsInputs {
    AttackBitsInputs {
        obj_type_id,
        byte_20: 0,
        class_bits_248: 0,
        word_24c: 0,
        flags_5c: 0,
        first_letter_33: b'a',
        vt_114: 0,
        vt_13c: 0,
    }
}

#[test]
fn r27_g2_attack_bits_assemble() {
    // 大位串（对象=单位）：六段默认 0x1000000|0x100000|0x10000000|0x4000000|
    // 0x40000000|0x800000=0x55900000。
    assert_eq!(attack_bits_assemble(&bits(UNIT_CLASS_TYPE_ID)), 0x5590_0000);
    let with = |id: u32, f: fn(&mut AttackBitsInputs)| -> u32 {
        let mut b = bits(id);
        f(&mut b);
        attack_bits_assemble(&b)
    };
    assert_eq!(with(UNIT_CLASS_TYPE_ID, |b| b.byte_20 = 8), 0x55a0_0000);
    assert_eq!(
        with(UNIT_CLASS_TYPE_ID, |b| b.class_bits_248 = 8),
        0x5990_0000
    );
    assert_eq!(
        with(UNIT_CLASS_TYPE_ID, |b| b.class_bits_248 = 0x20),
        0x6590_0000
    );
    assert_eq!(
        with(UNIT_CLASS_TYPE_ID, |b| b.class_bits_248 = 0x80),
        0x9590_0000
    );
    assert_eq!(
        with(UNIT_CLASS_TYPE_ID, |b| b.flags_5c = 0x100),
        0x5690_0000
    );
    assert_eq!(
        with(UNIT_CLASS_TYPE_ID, |b| b.first_letter_33 = b'A'),
        0x5550_0000
    );
    assert_eq!(
        with(UNIT_CLASS_TYPE_ID, |b| b.first_letter_33 = b'Z'),
        0x5550_0000
    );
    assert_eq!(
        with(UNIT_CLASS_TYPE_ID, |b| b.first_letter_33 = b'@'),
        0x5590_0000
    );
    assert_eq!(
        with(UNIT_CLASS_TYPE_ID, |b| b.first_letter_33 = b'['),
        0x5590_0000
    );
    // `[+0x24c]` 整字原样或入（摘要漏记项）。
    assert_eq!(
        with(UNIT_CLASS_TYPE_ID, |b| b.word_24c = 0x000f_f801),
        0x559f_f801
    );
    assert_eq!(
        with(UNIT_CLASS_TYPE_ID, |b| {
            b.byte_20 = 8;
            b.class_bits_248 = 0xa8;
            b.word_24c = 0x1000;
            b.flags_5c = 0x300;
            b.first_letter_33 = b'H';
        }),
        0xaa60_1000
    );
    // 小位串（非单位）：`[+0x20]&8` 位 | vt+0x114() | (vt+0x13c()!=0 ?
    // 0x2000000 : 0x1000000)；`[+0x248]/[+0x24c]/[+0x5c]/[+0x33]` 不读。
    assert_eq!(
        with(0x1111_1111, |b| {
            b.class_bits_248 = 0xa8;
            b.word_24c = 0xffff_ffff;
            b.flags_5c = 0x100;
            b.first_letter_33 = b'A';
            b.vt_114 = 0x00f0_0002;
            b.vt_13c = 0;
        }),
        0x01f0_0002
    );
    assert_eq!(
        with(0x1111_1111, |b| {
            b.byte_20 = 8;
            b.vt_13c = 7;
        }),
        0x0220_0000
    );
}

// ── G3 瀑布门 FUN_6f68aa30 ── raw …e0257j-atk-gates-8bse.json #0 ──

/// 六段全非空的基掩码（bits 1..11 + 16..31）。
const GATE_FULL: u32 = 0xfff0_0ffe;

fn gate_with(mask: u32, f: fn(&mut AttackGateInputs)) -> AttackGateResult {
    attack_gate(&{
        let mut g = AttackGateInputs {
            mask,
            flags: 0,
            p1: -1,
            p2: 0,
            p2_byte_60_bit0: false,
            r_68a650: 0,
            r_470a60: 0,
            r_690dd0: 0,
        };
        f(&mut g);
        g
    })
}

fn code_of(mask: u32, f: fn(&mut AttackGateInputs)) -> i32 {
    gate_with(mask, f).code
}

#[test]
fn r27_g3_attack_gate_waterfall() {
    let plain = |mask: u32| code_of(mask, |_| {});
    // 全过→0；ECX bit0 / EDX bit0 / 无 0x7fe → 0xdd；EDX 仅 bit1 被读。
    assert_eq!(plain(GATE_FULL), 0);
    assert_eq!(plain(GATE_FULL | 1), 0xdd);
    assert_eq!(code_of(GATE_FULL, |g| g.flags = 1), 0xdd);
    assert_eq!(code_of(GATE_FULL, |g| g.flags = 2), 0);
    assert_eq!(plain(GATE_FULL & !0x7fe), 0xdd);
    assert_eq!(
        plain((GATE_FULL & !0x7fe) | 0x800),
        0xdd,
        "仅 bit11 仍无能力位"
    );
    // 六个「段空」基码（检查序=原文序）。
    assert_eq!(plain(GATE_FULL & !0x300_0000), 0x98);
    assert_eq!(plain(GATE_FULL & !0x30_0000), 0x5c);
    assert_eq!(plain(GATE_FULL & !0xc00_0000), 0x9c);
    assert_eq!(plain(GATE_FULL & !0xc0_0000), 0x72);
    assert_eq!(plain(GATE_FULL & !0x3000_0000), 0x5c);
    assert_eq!(plain(GATE_FULL & !0xc000_0000), 0x5c);
    // 各段仅一位=段非空→不触发。
    for one in [
        0x100_0000,
        0x200_0000,
        0x10_0000,
        0x20_0000,
        0x400_0000,
        0x800_0000,
        0x40_0000,
        0x80_0000,
        0x1000_0000,
        0x2000_0000,
        0x4000_0000,
        0x8000_0000,
    ] {
        assert_eq!(plain(GATE_FULL & !one), 0, "cleared bit {one:#x}");
    }
    // `m & 0x1e != 0` 门只包住 26-27/22-23/28-29/30-31 四段；24-25 与 20-21
    // 两段在门之前检查。
    assert_eq!(plain(GATE_FULL & !0x1e), 0, "块跳过");
    assert_eq!(plain(GATE_FULL & !0x1e & !0x300_0000), 0x98);
    assert_eq!(plain(GATE_FULL & !0x1e & !0x30_0000), 0x5c);
    assert_eq!(
        plain(GATE_FULL & !0x1e & !0xc00_0000 & !0xc0_0000 & !0x3000_0000 & !0xc000_0000),
        0,
        "块内四段全空仍 0"
    );
    assert_eq!(plain((GATE_FULL & !0x1e) | 0x10), 0);
    // FUN_6f68a650 直通臂：仅 param_1≠-1 且行至此处才被咨询。
    let pass = code_of(GATE_FULL, |g| {
        g.p1 = 0;
        g.r_68a650 = 0x77;
    });
    assert_eq!(pass, 0x77);
    assert!(gate_with(GATE_FULL, |g| g.p1 = 0).consulted_68a650);
    assert_eq!(
        code_of(GATE_FULL, |g| {
            g.p1 = 0;
            g.r_68a650 = 0;
        }),
        0
    );
    let skip = gate_with(GATE_FULL & !0xc00_0000, |g| {
        g.p1 = 0;
        g.r_68a650 = 0x77;
    });
    assert_eq!(skip.code, 0x9c, "26-27 段空先于 68a650");
    assert!(!skip.consulted_68a650);
    // `[param_2+0x60]&1` → param_1 改写 0xf（=-1 时亦咨询 68a650；非返回码）。
    let overridden = gate_with(GATE_FULL, |g| {
        g.p2 = 0x2000;
        g.p2_byte_60_bit0 = true;
        g.r_68a650 = 0x55;
    });
    assert_eq!(overridden.code, 0x55);
    assert!(overridden.consulted_68a650);
    let no_override = gate_with(GATE_FULL, |g| {
        g.p2 = 0x3000;
        g.r_68a650 = 0x55;
    });
    assert_eq!(no_override.code, 0);
    assert!(!no_override.consulted_68a650 && no_override.consulted_470a60);
    // 0xcd 臂：param_2≠0 ∧ FUN_6f470a60≠0 ∧ n(m)&0x400000==0（22-23 段仅
    // bit23）；bit22 在则不触发。
    let cd = gate_with(GATE_FULL & !0x40_0000, |g| {
        g.p2 = 0x3000;
        g.r_470a60 = 1;
    });
    assert_eq!(cd.code, 0xcd);
    assert!(cd.consulted_470a60 && !cd.consulted_68a650);
    assert_eq!(
        code_of(GATE_FULL & !0x40_0000, |g| {
            g.p2 = 0x3000;
            g.r_470a60 = 0;
        }),
        0
    );
    assert_eq!(
        code_of(GATE_FULL, |g| {
            g.p2 = 0x3000;
            g.r_470a60 = 1;
        }),
        0,
        "bit22 在位"
    );
    // 结构负观察扫描：可达字面码集外无值；FUN_6f690dd0 臂永不触达。
    let mut x: u32 = 0x2026_1123;
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..8192 {
        x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        for flags in [0u32, 1, 0x10] {
            let r = attack_gate(&AttackGateInputs {
                mask: x,
                flags,
                p1: -1,
                p2: 0,
                p2_byte_60_bit0: false,
                r_68a650: 0,
                r_470a60: 0,
                r_690dd0: 0x5a5a,
            });
            assert_ne!(r.code, 0x5a5a, "690dd0 臂不可达 m={x:#010x}");
            seen.insert(r.code);
        }
    }
    assert_eq!(
        seen.into_iter().collect::<Vec<_>>(),
        vec![0, 0x5c, 0x72, 0x98, 0x9c, 0xdd]
    );
}

// ── G4 自目标双旗 FUN_6f695270/6f6952b0 ── raw …e0257j-atk-gates-8bse.json #1/#2 ──

#[test]
fn r27_g4_self_flags() {
    // A：设置非零 ∧ ECX==4。
    assert!(!self_flag_a(false, 4));
    assert!(self_flag_a(true, 4));
    assert!(!self_flag_a(true, 0));
    assert!(!self_flag_a(true, 5));
    // B：设置非零 ∧ ECX∈{1,2,3,5,6}。
    assert!(!self_flag_b(false, 1));
    for ecx in [1u32, 2, 3, 5, 6] {
        assert!(self_flag_b(true, ecx), "ecx={ecx}");
    }
    for ecx in [0u32, 4, 7] {
        assert!(!self_flag_b(true, ecx), "ecx={ecx}");
    }
    // FUN_6f470a60 走查（raw out-20261118012914-e0269f-istype-wwr0.json #1）。
    assert!(!ability_chain_any_vt_1a0(true, &[true]));
    assert!(!ability_chain_any_vt_1a0(false, &[false, false]));
    assert!(!ability_chain_any_vt_1a0(false, &[]));
    assert!(ability_chain_any_vt_1a0(false, &[false, true]));
}

// ── G5 武器槽有效体 FUN_6f47c060 ── raw out-20261118013748-job-522c.json #0 ──

fn face(card: u32, weapon_type: i32) -> WeaponSlotFace {
    WeaponSlotFace {
        card,
        weapon_type,
        inhibit_47bfc0: 0,
        inhibit_39c990: 0,
    }
}

#[test]
fn r27_g5_weapon_slot_valid() {
    // 启用位 `0x80000<<slot`（bit 19/20——E-0269 摘要「1<<i」勘正）。
    assert!(!weapon_slot_valid(0, 0x10_0000, 0, 0, 0, &face(0x20, 2)));
    assert!(weapon_slot_valid(0, 0x18_0000, 0, 0, 0, &face(0x20, 2)));
    assert!(weapon_slot_valid(1, 0x10_0000, 0, 0, 0, &face(0x20, 2)));
    // `[+0x224]>0 ∧ 类型==1`：卡须属于 {1,0x40,0x80,0x100}。
    for card in [1u32, 0x40, 0x80, 0x100] {
        assert!(
            weapon_slot_valid(0, 0x18_0000, 1, 0, 0, &face(card, 1)),
            "{card:#x}"
        );
    }
    assert!(!weapon_slot_valid(0, 0x18_0000, 1, 0, 0, &face(7, 1)));
    assert!(weapon_slot_valid(0, 0x18_0000, 1, 0, 0, &face(7, 2)));
    assert!(weapon_slot_valid(0, 0x18_0000, 0, 0, 0, &face(7, 1)));
    assert!(weapon_slot_valid(0, 0x18_0000, -1, 0, 0, &face(7, 1)));
    // slot=-1：移位 `(byte)(-1)&0x1f`=31；二级门因 slot!=-1 假而跳过。
    assert!(!weapon_slot_valid(-1, 0x4000_0000, 1, 0, 0, &face(1, 1)));
    assert!(!weapon_slot_valid(-1, 0x18_0000, 1, 0, 0, &face(1, 1)));
    // 二级抑制检。
    let mut inh = face(0x20, 2);
    inh.inhibit_47bfc0 = 5;
    assert!(!weapon_slot_valid(0, 0x18_0000, 0, 1, 0, &inh));
    assert!(
        weapon_slot_valid(0, 0x18_0000, 0, 0, 0, &inh),
        "[+0x228]≤0 不读"
    );
    let mut inh = face(0x20, 2);
    inh.inhibit_39c990 = 9;
    assert!(!weapon_slot_valid(0, 0x18_0000, 0, 0, 1, &inh));
    assert!(weapon_slot_valid(0, 0x18_0000, 0, 0, 0, &inh));
}

// ── G6 武器槽选择体 FUN_6f479450 ── raw out-20261119233702-e0257i-atk-effect-tail-tm5z.json #1 ──

#[derive(Clone)]
struct SelSpec {
    flags_20: u32,
    c224: i32,
    c228: i32,
    c22c: i32,
    cards: [u32; 2],
    wtypes: [i32; 2],
    r47bfc0: [i32; 2],
    r39c990: [i32; 2],
    walker: bool,
    tft: bool,
    tgt_type: u32,
    t15c: i32,
    t158: i32,
    fa_setting: bool,
    fa_ecx: [u32; 2],
    fb_setting: bool,
    fb_ecx: [u32; 2],
}

impl Default for SelSpec {
    fn default() -> Self {
        SelSpec {
            flags_20: 0x18_0000,
            c224: 0,
            c228: 0,
            c22c: 0,
            cards: [0x20, 0x20],
            wtypes: [2, 2],
            r47bfc0: [0, 0],
            r39c990: [0, 0],
            walker: false,
            tft: false,
            tgt_type: UNIT_CLASS_TYPE_ID,
            t15c: 0,
            t158: 0,
            fa_setting: false,
            fa_ecx: [0, 0],
            fb_setting: false,
            fb_ecx: [0, 0],
        }
    }
}

/// 以脚本化门码流（按调用序消费，多用即 panic）跑选择体；返回
/// (产出, 门码调用序, journal)。
fn run_sel(s: &SelSpec, codes: &[i32]) -> (WeaponSlotSelectOutcome, Vec<i32>, Vec<WeaponSlotOp>) {
    let mut queue = codes.to_vec();
    let inputs = WeaponSlotSelectInputs {
        ability_flags_20: s.flags_20,
        count_224: s.c224,
        count_228: s.c228,
        count_22c: s.c22c,
        slots: [
            WeaponSlotFace {
                card: s.cards[0],
                weapon_type: s.wtypes[0],
                inhibit_47bfc0: s.r47bfc0[0],
                inhibit_39c990: s.r39c990[0],
            },
            WeaponSlotFace {
                card: s.cards[1],
                weapon_type: s.wtypes[1],
                inhibit_47bfc0: s.r47bfc0[1],
                inhibit_39c990: s.r39c990[1],
            },
        ],
        walker_first_nonnull: s.walker,
        tft_version_gate: s.tft,
        target_type_id: s.tgt_type,
        target_15c: s.t15c,
        target_158: s.t158,
        flag_a: SelfFlagInputs {
            setting_nonzero: s.fa_setting,
            ecx: s.fa_ecx,
        },
        flag_b: SelfFlagInputs {
            setting_nonzero: s.fb_setting,
            ecx: s.fb_ecx,
        },
        gate: &mut |_site: WeaponGateSite| queue.remove(0),
    };
    let report = weapon_slot_select(inputs);
    let gates = report
        .ops
        .iter()
        .filter_map(|op| match op {
            WeaponSlotOp::Gate { code, .. } => Some(*code),
            _ => None,
        })
        .collect();
    (report.outcome, gates, report.ops)
}

fn selected(slot: u32) -> WeaponSlotSelectOutcome {
    WeaponSlotSelectOutcome::Selected { slot }
}

fn failed(code: i32, evaluated: i32) -> WeaponSlotSelectOutcome {
    WeaponSlotSelectOutcome::Failed { code, evaluated }
}

/// 场景行：(名称, 输入, 门码流, 预期产出, 预期门调用序)。
type SelCase = (
    &'static str,
    SelSpec,
    Vec<i32>,
    WeaponSlotSelectOutcome,
    Vec<i32>,
);

#[test]
fn r27_g6_weapon_slot_select() {
    let spec = |f: fn(&mut SelSpec)| -> SelSpec {
        let mut s = SelSpec::default();
        f(&mut s);
        s
    };
    let cases: Vec<SelCase> = vec![
        (
            "a 槽0 过→选中",
            SelSpec::default(),
            vec![0],
            selected(0),
            vec![0],
        ),
        (
            "b 槽0 无效→槽1",
            spec(|s| s.flags_20 = 0x10_0000),
            vec![0],
            selected(1),
            vec![0],
        ),
        (
            "c 两槽败 0x98+末次复查",
            SelSpec::default(),
            vec![0x98; 3],
            failed(0x98, 2),
            vec![0x98; 3],
        ),
        (
            "d 全无效→0xdd 零门调",
            spec(|s| s.flags_20 = 0),
            vec![],
            failed(0xdd, 0),
            vec![],
        ),
        (
            "e 仅槽1 评估败（无末次复查）",
            spec(|s| s.flags_20 = 0x10_0000),
            vec![0x72],
            failed(0x72, 1),
            vec![0x72],
        ),
        (
            "f 旗 A 触发 0x36",
            spec(|s| {
                s.tft = true;
                s.t15c = 3;
                s.fa_setting = true;
                s.fa_ecx = [4, 4];
            }),
            vec![0, 0],
            failed(0x36, 2),
            vec![0, 0],
        ),
        (
            "g 旗 B 触发 0xbc",
            spec(|s| {
                s.tft = true;
                s.t158 = 1;
                s.fb_setting = true;
                s.fb_ecx = [6, 6];
            }),
            vec![0, 0],
            failed(0xbc, 2),
            vec![0, 0],
        ),
        (
            "h 槽0 触发 0x36 槽1 过→选中槽1",
            spec(|s| {
                s.tft = true;
                s.t15c = 1;
                s.fa_setting = true;
                s.fa_ecx = [4, 2];
            }),
            vec![0, 0],
            selected(1),
            vec![0, 0],
        ),
        (
            "i 走查非空∧类型∉2..8→跳过",
            spec(|s| {
                s.walker = true;
                s.wtypes = [1, 9];
            }),
            vec![],
            failed(0xdd, 0),
            vec![],
        ),
        (
            "i2 走查非空∧类型 4 卡 0x20→评估",
            spec(|s| {
                s.walker = true;
                s.wtypes = [1, 4];
            }),
            vec![0],
            selected(1),
            vec![0],
        ),
        (
            "j 走查非空∧卡∈{0x40,0x100}→跳过",
            spec(|s| {
                s.walker = true;
                s.cards = [0x40, 0x100];
            }),
            vec![],
            failed(0xdd, 0),
            vec![],
        ),
        (
            "k 卡==1 不评估",
            spec(|s| s.cards = [1, 1]),
            vec![],
            failed(0xdd, 0),
            vec![],
        ),
        (
            "l 门流 98,5c 末次 cd",
            SelSpec::default(),
            vec![0x98, 0x5c, 0xcd],
            failed(0xcd, 2),
            vec![0x98, 0x5c, 0xcd],
        ),
        (
            "m 门流 98,5c 末次 0→携带码 5c",
            SelSpec::default(),
            vec![0x98, 0x5c, 0],
            failed(0x5c, 2),
            vec![0x98, 0x5c, 0],
        ),
        (
            "n min(5c,98) 末次 0→5c",
            SelSpec::default(),
            vec![0x5c, 0x98, 0],
            failed(0x5c, 2),
            vec![0x5c, 0x98, 0],
        ),
        (
            "o 槽0 败 0x72 槽1 旗 B→0xbc",
            spec(|s| {
                s.tft = true;
                s.t158 = 2;
                s.fb_setting = true;
                s.fb_ecx = [1, 1];
            }),
            vec![0x72, 0],
            failed(0xbc, 2),
            vec![0x72, 0],
        ),
        (
            "p bVar2 置位旗 A 假∧bVar3 清→选中",
            spec(|s| {
                s.tft = true;
                s.t15c = 9;
                s.fa_setting = true;
                s.fa_ecx = [2, 2];
            }),
            vec![0],
            selected(0),
            vec![0],
        ),
        (
            "q bVar2 清∧bVar3 置位旗 B 设置关→选中",
            spec(|s| {
                s.tft = true;
                s.t158 = 9;
                s.fb_ecx = [6, 6];
            }),
            vec![0],
            selected(0),
            vec![0],
        ),
        (
            "r TFT 门开但目标非单位→双旗基清",
            spec(|s| {
                s.tft = true;
                s.tgt_type = 0x1111_1111;
                s.t15c = 1;
                s.t158 = 1;
                s.fa_setting = true;
                s.fa_ecx = [4, 4];
            }),
            vec![0],
            selected(0),
            vec![0],
        ),
        (
            "s 走查非空∧卡 5∉集合→评估",
            spec(|s| {
                s.walker = true;
                s.cards = [5, 0x80];
                s.wtypes = [3, 3];
            }),
            vec![0],
            selected(0),
            vec![0],
        ),
        (
            "t 两槽均旗 A 触发",
            spec(|s| {
                s.tft = true;
                s.t15c = 1;
                s.fa_setting = true;
                s.fa_ecx = [4, 4];
            }),
            vec![0, 0],
            failed(0x36, 2),
            vec![0, 0],
        ),
        (
            "u +0x15c/+0x158 负域→双旗基清",
            spec(|s| {
                s.tft = true;
                s.t15c = -1;
                s.t158 = -5;
                s.fa_setting = true;
                s.fa_ecx = [4, 4];
                s.fb_setting = true;
                s.fb_ecx = [6, 6];
            }),
            vec![0],
            selected(0),
            vec![0],
        ),
        (
            "v [+0x224] 门致槽0 无效",
            spec(|s| {
                s.c224 = 1;
                s.cards = [7, 0x20];
                s.wtypes = [1, 2];
            }),
            vec![0],
            selected(1),
            vec![0],
        ),
        (
            "w [+0x228] 抑制槽0",
            spec(|s| {
                s.c228 = 1;
                s.r47bfc0 = [1, 0];
            }),
            vec![0],
            selected(1),
            vec![0],
        ),
        (
            "x [+0x22c] 抑制槽1",
            spec(|s| {
                s.c22c = 1;
                s.r39c990 = [0, 1];
            }),
            vec![0],
            selected(0),
            vec![0],
        ),
        (
            "y 旗 A 假旗 B 真→0xbc",
            spec(|s| {
                s.tft = true;
                s.t15c = 1;
                s.t158 = 1;
                s.fa_setting = true;
                s.fa_ecx = [1, 1];
                s.fb_setting = true;
                s.fb_ecx = [3, 3];
            }),
            vec![0, 0],
            failed(0xbc, 2),
            vec![0, 0],
        ),
        (
            "z 槽0 败 0x9c 槽1 卡==1→单评估无复查",
            spec(|s| s.cards = [0x20, 1]),
            vec![0x9c],
            failed(0x9c, 1),
            vec![0x9c],
        ),
    ];
    for (name, s, codes, want, want_gates) in &cases {
        let (got, gates, ops) = run_sel(s, codes);
        assert_eq!(&got, want, "{name}");
        assert_eq!(&gates, want_gates, "{name}");
        assert_eq!(
            ops.first(),
            Some(&WeaponSlotOp::BitsAssembled),
            "{name} 入口位组装"
        );
        let evals = ops
            .iter()
            .filter(|op| matches!(op, WeaponSlotOp::Normalize))
            .count() as i32;
        if let WeaponSlotSelectOutcome::Failed { evaluated, .. } = got {
            assert_eq!(evals, evaluated, "{name} 评估计数（归一化行数）");
        }
    }
    // journal 全序（场景 h：旗 A 实参 [4,2]——槽0 触发 0x36、槽1 未触发→选中槽1）：
    // 入口位组装→槽有效→归一化→门→旗 A(真)→槽1 同序→旗 A(假)。
    let h = spec(|s| {
        s.tft = true;
        s.t15c = 1;
        s.fa_setting = true;
        s.fa_ecx = [4, 2];
    });
    let (got, _, ops) = run_sel(&h, &[0, 0]);
    assert_eq!(got, selected(1));
    assert_eq!(
        ops,
        vec![
            WeaponSlotOp::BitsAssembled,
            WeaponSlotOp::SlotValid {
                slot: 0,
                valid: true
            },
            WeaponSlotOp::Normalize,
            WeaponSlotOp::Gate {
                site: WeaponGateSite::SlotEval { slot: 0 },
                code: 0
            },
            WeaponSlotOp::SelfFlagA {
                slot: 0,
                tripped: true
            },
            WeaponSlotOp::SlotValid {
                slot: 1,
                valid: true
            },
            WeaponSlotOp::Normalize,
            WeaponSlotOp::Gate {
                site: WeaponGateSite::SlotEval { slot: 1 },
                code: 0
            },
            WeaponSlotOp::SelfFlagA {
                slot: 1,
                tripped: false
            },
        ]
    );
    // 末次复查臂的调用点=Final（场景 c）。
    let (_, _, ops) = run_sel(&SelSpec::default(), &[0x98, 0x98, 0x98]);
    assert_eq!(
        ops.last(),
        Some(&WeaponSlotOp::Gate {
            site: WeaponGateSite::Final,
            code: 0x98
        })
    );
}

// ── G6 随机对拍：槽选择体 oracle 转录 × 256 场景（LCG 种子 20261123） ──
// 输入由下方镜像生成器按固定抽取序复现；期望表=`oracle_r27.py` 的
// `slot_select` 输出（`.local/r27-attack-consume-20261123/gen_random_sel.py`）。

struct Lcg(u32);

impl Lcg {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.0
    }
}

/// 镜像生成器（与 gen_random_sel.py `make_case` 逐字段同抽取序）。
fn random_sel_specs(count: usize, seed: u32) -> Vec<(SelSpec, Vec<i32>)> {
    const CARD_POOL: [u32; 7] = [1, 5, 0x40, 0x80, 0x100, 0x20, 0x81];
    const CODE_POOL: [i32; 9] = [0, 0, 0, 0x98, 0x5c, 0x9c, 0x72, 0xcd, 0xdd];
    let mut rng = Lcg(seed);
    let mut r = |k: u32| rng.next() % k;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let b19 = r(2);
        let b20 = r(2);
        let c224 = r(3) as i32 - 1;
        let c228 = r(2) as i32;
        let c22c = r(2) as i32;
        let cards = [CARD_POOL[r(7) as usize], CARD_POOL[r(7) as usize]];
        let wtypes = [r(10) as i32, r(10) as i32];
        let r47bfc0 = [r(2) as i32, r(2) as i32];
        let r39c990 = [r(2) as i32, r(2) as i32];
        let walker = r(2) != 0;
        let tft = r(4) != 0;
        let tgt_type = if r(4) != 0 {
            UNIT_CLASS_TYPE_ID
        } else {
            0x1111_1111
        };
        let t15c = r(4) as i32 - 1;
        let t158 = r(4) as i32 - 1;
        let fa_setting = r(4) != 0;
        let fa_ecx = [1 + r(7), 1 + r(7)];
        let fb_setting = r(4) != 0;
        let fb_ecx = [1 + r(7), 1 + r(7)];
        let codes: Vec<i32> = (0..3).map(|_| CODE_POOL[r(9) as usize]).collect();
        out.push((
            SelSpec {
                flags_20: b19 << 19 | b20 << 20,
                c224,
                c228,
                c22c,
                cards,
                wtypes,
                r47bfc0,
                r39c990,
                walker,
                tft,
                tgt_type,
                t15c,
                t158,
                fa_setting,
                fa_ecx,
                fb_setting,
                fb_ecx,
            },
            codes,
        ));
    }
    out
}

#[test]
fn r27_g6_random_cross_check() {
    // (返回码, `*param_2`, 门调用数, 评估槽数)——oracle 输出直录。
    const EXPECTED: [(u32, u32, usize, i32); 256] = [
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000000, 0x00000000, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000cd, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000cd, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 1, 1),
        (0x00000000, 0x00000000, 1, 1),
        (0x0000005c, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000072, 0xffffffff, 1, 1),
        (0x00000098, 0xffffffff, 1, 1),
        (0x00000072, 0xffffffff, 1, 1),
        (0x0000009c, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000000, 0x00000000, 1, 1),
        (0x0000009c, 0xffffffff, 1, 1),
        (0x00000000, 0x00000000, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000072, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000072, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000000, 0x00000000, 1, 1),
        (0x000000bc, 0xffffffff, 1, 1),
        (0x00000000, 0x00000000, 1, 1),
        (0x00000072, 0xffffffff, 1, 1),
        (0x00000000, 0x00000000, 1, 1),
        (0x000000cd, 0xffffffff, 1, 1),
        (0x00000072, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x0000009c, 0xffffffff, 1, 1),
        (0x00000000, 0x00000000, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000cd, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000000, 0x00000000, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000072, 0xffffffff, 1, 1),
        (0x00000072, 0xffffffff, 1, 1),
        (0x00000098, 0xffffffff, 1, 1),
        (0x00000000, 0x00000001, 1, 1),
        (0x00000000, 0x00000000, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000072, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000000, 0x00000000, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000cd, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000000, 0x00000000, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000000, 0x00000000, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000098, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000098, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000072, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000072, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000000, 0x00000001, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000072, 0xffffffff, 1, 1),
        (0x00000000, 0x00000000, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000dd, 0xffffffff, 1, 1),
        (0x00000098, 0xffffffff, 1, 1),
        (0x0000009c, 0xffffffff, 1, 1),
        (0x00000000, 0x00000000, 1, 1),
        (0x0000009c, 0xffffffff, 1, 1),
        (0x00000000, 0x00000000, 1, 1),
        (0x00000072, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000cd, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000000, 0x00000000, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x0000005c, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000098, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000000, 0x00000000, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000cd, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000098, 0xffffffff, 1, 1),
        (0x0000005c, 0xffffffff, 1, 1),
        (0x00000000, 0x00000000, 1, 1),
        (0x0000005c, 0xffffffff, 1, 1),
        (0x00000000, 0x00000000, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000098, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x0000005c, 0xffffffff, 1, 1),
        (0x0000005c, 0xffffffff, 1, 1),
        (0x0000009c, 0xffffffff, 1, 1),
        (0x00000000, 0x00000001, 1, 1),
        (0x000000cd, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000cd, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 1, 1),
        (0x000000cd, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000098, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000dd, 0xffffffff, 1, 1),
        (0x00000000, 0x00000001, 1, 1),
        (0x000000cd, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000072, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x0000005c, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000cd, 0xffffffff, 1, 1),
        (0x00000072, 0xffffffff, 1, 1),
        (0x0000009c, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000dd, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000000, 0x00000000, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x0000005c, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000098, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x0000005c, 0xffffffff, 1, 1),
        (0x00000098, 0xffffffff, 1, 1),
        (0x00000000, 0x00000001, 1, 1),
        (0x000000cd, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000000, 0x00000000, 1, 1),
        (0x00000098, 0xffffffff, 1, 1),
        (0x00000098, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000000, 0x00000000, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000098, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000098, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000dd, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000000, 0x00000000, 1, 1),
        (0x00000000, 0x00000001, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000098, 0xffffffff, 1, 1),
        (0x00000000, 0x00000000, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000cd, 0xffffffff, 1, 1),
        (0x00000098, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000098, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000cd, 0xffffffff, 1, 1),
        (0x00000072, 0xffffffff, 1, 1),
        (0x00000000, 0x00000000, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000000, 0x00000000, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000cd, 0xffffffff, 1, 1),
        (0x000000cd, 0xffffffff, 1, 1),
        (0x0000009c, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000cd, 0xffffffff, 1, 1),
        (0x0000005c, 0xffffffff, 1, 1),
        (0x00000000, 0x00000000, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000dd, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x0000005c, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000000, 0x00000000, 1, 1),
        (0x0000005c, 0xffffffff, 1, 1),
        (0x000000cd, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000000, 0x00000000, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000dd, 0xffffffff, 1, 1),
        (0x00000098, 0xffffffff, 1, 1),
        (0x00000000, 0x00000000, 1, 1),
        (0x0000005c, 0xffffffff, 1, 1),
        (0x00000000, 0x00000000, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000098, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x0000005c, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x0000009c, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x0000005c, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000098, 0xffffffff, 1, 1),
        (0x000000bc, 0xffffffff, 1, 1),
        (0x00000072, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000000, 0x00000000, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000000, 0x00000001, 1, 1),
        (0x0000005c, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000000, 0x00000000, 1, 1),
        (0x00000072, 0xffffffff, 1, 1),
        (0x0000005c, 0xffffffff, 1, 1),
        (0x0000005c, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x0000009c, 0xffffffff, 1, 1),
        (0x00000000, 0x00000000, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000098, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000098, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000000, 0x00000000, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000072, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000000, 0x00000000, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000cd, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000098, 0xffffffff, 1, 1),
        (0x000000cd, 0xffffffff, 1, 1),
        (0x0000009c, 0xffffffff, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x00000000, 0x00000000, 1, 1),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000dd, 0xffffffff, 0, 0),
        (0x000000cd, 0xffffffff, 1, 1),
        (0x0000005c, 0xffffffff, 1, 1),
    ];
    let specs = random_sel_specs(EXPECTED.len(), 20_261_123);
    for (i, ((spec, codes), want)) in specs.iter().zip(EXPECTED.iter()).enumerate() {
        let (got, gates, ops) = run_sel(spec, codes);
        let (ret, out) = match got {
            WeaponSlotSelectOutcome::Selected { slot } => (0, slot),
            WeaponSlotSelectOutcome::Failed { code, .. } => (code as u32, 0xffff_ffff),
        };
        let evaluated = ops
            .iter()
            .filter(|op| matches!(op, WeaponSlotOp::Normalize))
            .count() as i32;
        assert_eq!((ret, out, gates.len(), evaluated), *want, "case #{i}");
    }
}

// ── G7..G10 效果装配族/公共尾/发布体/到期发射体 ──
// raw：out-20261119232333-e0257h-atk-deep-5opf.json（#0 FUN_6f4eded0/#5
// FUN_6f3f8930/#6 FUN_6f3f6a50）、out-20261119233702-e0257i-atk-effect-tail-tm5z.json
// （#0 FUN_6f3f6cc0/#2..#6 前缀）、out-20261119234609-e0257j-atk-gates-8bse.json
// （#4 FUN_6f3ff2e0）、`evidence/parsers/_dump/e0257-atk/6f476f80.txt`（case 臂）。

fn w(pairs: &[(u32, u32)]) -> Vec<EffectFieldWrite> {
    pairs
        .iter()
        .map(|&(offset, value)| EffectFieldWrite { offset, value })
        .collect()
}

/// 装配固定输入：target=0x3333、local_48=0x4444、param_1=0x1234、f3fa750=0x5a5a、
/// vec=(1.0f,2.0f,3.0f)、owner 槽=0x555、DAT_6fbb81d4=0。
fn asm_inputs() -> EffectAssemblyInputs {
    EffectAssemblyInputs {
        ability_flag_0x200: false,
        target: 0x3333,
        vec_init: [0x3f80_0000, 0x4000_0000, 0x4040_0000],
        f_3fa750: 0x5a5a,
        local_48: 0x4444,
        param_1_value: 0x1234,
        tail: EffectTailInputs {
            ability_owner_30: 0x555,
            fallback_owner_038ae0: 0x777,
            publish_p3: 0xaaaa,
            publish_p4: 0xbbbb,
            publish_p5: 0xcccc,
            publish_p6: 0xdddd,
            publish_string_edx: 0x31,
            vt_2c4_out: 0x2c4,
            vt_2c8_out: 0x2c8,
            owner_face: Some(EffectPublishOwner {
                pos_vt1c_out: 0x3fc0_0000,
                coords_66edb0: [0x3f80_0000, 0x4000_0000, 0x4040_0000],
                byte_280: 0,
                scale_vt44: 2.0,
                vt_ec: 9,
            }),
            dat_6fbb81d4: 0,
        },
    }
}

/// 基体 A 域写（FUN_6f3f8930）。
const W_BASE_A: [(u32, u32); 4] = [(0x6c, 0x3333), (0x70, 0), (0x74, 0), (0x78, 0)];
/// 基体 B 域写（FUN_6f3f6a50）。
const W_BASE_B: [(u32, u32); 5] = [
    (0x6c, 0x3333),
    (0x7c, 0x5a5a),
    (0x70, 0x3f80_0000),
    (0x74, 0x4000_0000),
    (0x78, 0x1234),
];
/// 发布体 21 写（FUN_6f3ff2e0；尾调用形 owner=0x555 兼 param_2）。
const W_PUBLISH: [(u32, u32); 21] = [
    (0x38, 0x555),
    (0x4c, 0xaaaa),
    (0x50, 0xbbbb),
    (0x64, 0xcccc),
    (0x54, 0xdddd),
    (0x58, 0),
    (0x44, 0),
    (0x3c, 0x10),
    (0x48, 0),
    (0x40, 0),
    (0x5c, 0),
    (0x60, 0),
    (0x18, 0),
    (0x0c, 0x3fc0_0000),
    (0x68, 0),
    (0x00, 0x3f80_0000),
    (0x04, 0x4000_0000),
    (0x08, 0x4040_0000),
    (0x10, 0x3f80_0000),
    (0x14, 0xffff_ffff),
    (0x28, 9),
];
/// 公共尾四虚槽+发布体调用序（无缩放位；vt+0x2c4/0x2c8 出参=固定输入回显）。
fn tail_calls() -> Vec<EffectAssemblyCall> {
    vec![
        EffectAssemblyCall::TailVt2d0,
        EffectAssemblyCall::TailVt2cc,
        EffectAssemblyCall::TailVt2c4 { out: 0x2c4 },
        EffectAssemblyCall::TailVt2c8 { out: 0x2c8 },
        EffectAssemblyCall::PublishStringAssign { source: 0x31 },
        EffectAssemblyCall::PublishOwnerVtB8,
        EffectAssemblyCall::PublishPosVt1c,
        EffectAssemblyCall::PublishCoords,
        EffectAssemblyCall::PublishOwnerVtEc,
    ]
}

#[test]
fn r27_g7_assemble_effect_cases() {
    // case 2：直调基体 A(obj,target,local_48,0)。
    let r = assemble_effect(2, &asm_inputs());
    assert_eq!(r.path, EffectAssemblyPath::Case2BaseA);
    assert_eq!(r.unsupported, None);
    let mut want = w(&W_BASE_A);
    want.extend(w(&W_PUBLISH));
    assert_eq!(r.writes, want);
    assert_eq!(r.calls, tail_calls());
    assert_eq!(
        r.owner,
        Some(EffectTailResult {
            owner: 0x555,
            owner_via: EffectOwnerVia::AbilitySlot30,
        })
    );
    // case 5：直通壳 FUN_6f3f8790——域写与 case 2 全同。
    let r5 = assemble_effect(5, &asm_inputs());
    assert_eq!(r5.path, EffectAssemblyPath::Case5Thunk8790);
    assert_eq!(r5.writes, want, "case 5 直通");
    // case 6：前缀 FUN_6f3f86f0（+0x80←1）→基体 A。
    let r6 = assemble_effect(6, &asm_inputs());
    assert_eq!(r6.path, EffectAssemblyPath::Case6Prefix86f0);
    let mut want6 = w(&[(0x7c, 0x5a5a), (0x80, 1), (0x84, 0), (0x88, 0)]);
    want6.extend(w(&W_BASE_A));
    want6.extend(w(&W_PUBLISH));
    assert_eq!(r6.writes, want6);
    assert_eq!(r6.calls, tail_calls());
    // case 7：前缀 FUN_6f3f8740（+0x80←DAT）→基体 A。
    let r7 = assemble_effect(7, &asm_inputs());
    assert_eq!(r7.path, EffectAssemblyPath::Case7Prefix8740);
    let mut want7 = w(&[(0x7c, 0x5a5a), (0x80, 0), (0x84, 0), (0x88, 0)]);
    want7.extend(w(&W_BASE_A));
    want7.extend(w(&W_PUBLISH));
    assert_eq!(r7.writes, want7);
    // case 3：基体 B(obj,target,&param_1,local_48,0)。
    let r3 = assemble_effect(3, &asm_inputs());
    assert_eq!(r3.path, EffectAssemblyPath::Case3BaseB);
    let mut want3 = w(&W_BASE_B);
    want3.extend(w(&W_PUBLISH));
    assert_eq!(r3.writes, want3);
    let mut calls3 = vec![
        EffectAssemblyCall::TargetVtB8,
        EffectAssemblyCall::VecInit {
            vec: [0x3f80_0000, 0x4000_0000, 0x4040_0000],
        },
    ];
    calls3.extend(tail_calls());
    assert_eq!(r3.calls, calls3);
    // case 8：三零前缀 FUN_6f3f6750（+0x94..+0x9c）→基体 B。
    let r8 = assemble_effect(8, &asm_inputs());
    assert_eq!(r8.path, EffectAssemblyPath::Case8Prefix6750);
    let mut want8 = w(&[(0x94, 0), (0x98, 0), (0x9c, 0)]);
    want8.extend(w(&W_BASE_B));
    want8.extend(w(&W_PUBLISH));
    assert_eq!(r8.writes, want8);
    assert_eq!(r8.calls, calls3);
    // 0x200 位置位→基体 B′ FUN_6f3f6a00：库内无体=结构化未支持。
    let mut flagged = asm_inputs();
    flagged.ability_flag_0x200 = true;
    let r3f = assemble_effect(3, &flagged);
    assert_eq!(r3f.path, EffectAssemblyPath::Case3BaseBPrime6a00);
    assert_eq!(
        r3f.unsupported,
        Some(EffectAssemblyUnsupported::BaseBPrime6a00)
    );
    assert!(r3f.writes.is_empty(), "case 3 B′ 分支零域写");
    assert_eq!(r3f.owner, None);
    let r8f = assemble_effect(8, &flagged);
    assert_eq!(r8f.path, EffectAssemblyPath::Case8Prefix6720BaseBPrime6a00);
    assert_eq!(
        r8f.unsupported,
        Some(EffectAssemblyUnsupported::BaseBPrime6a00)
    );
    assert_eq!(
        r8f.writes,
        w(&[(0x94, 0), (0x98, 0), (0x9c, 0)]),
        "三零元已写"
    );
    // 路径表：非效果 case=None。
    for wtype in [0, 1, 4, 9] {
        assert_eq!(EffectAssemblyPath::for_weapon(wtype, false), None);
    }
}

// ── G8 公共尾 FUN_6f3f6cc0 ── raw …e0257i-atk-effect-tail-tm5z.json #0 ──

#[test]
fn r27_g8_effect_tail() {
    // p3≠0：直取（不读能力槽、不调回退）。
    let t = asm_inputs().tail;
    let mut out = EffectObjectAssembly::default();
    let (res, stopped) = effect_tail(0x4444, 0x999, &t, &mut out);
    assert_eq!(
        res,
        EffectTailResult {
            owner: 0x999,
            owner_via: EffectOwnerVia::Param3
        }
    );
    assert_eq!(stopped, None);
    assert_eq!(out.calls, tail_calls());
    assert_eq!(out.last_write(0x38), Some(0x999), "发布体 param_2=owner");
    assert_eq!(out.last_write(0x0c), Some(0x3fc0_0000));
    assert_eq!(out.last_write(0x28), Some(9));
    // p3==0 ∧ 槽=0 → FUN_6f038ae0 回退（显式 0x777）。
    let mut out = EffectObjectAssembly::default();
    let t0 = EffectTailInputs {
        ability_owner_30: 0,
        ..t
    };
    let (res, stopped) = effect_tail(0x4444, 0, &t0, &mut out);
    assert_eq!(res.owner, 0x777);
    assert_eq!(res.owner_via, EffectOwnerVia::Fallback038ae0);
    assert_eq!(stopped, None);
    assert_eq!(out.calls.first(), Some(&EffectAssemblyCall::OwnerFallback));
    assert_eq!(out.last_write(0x38), Some(0x777));
    // p2==0 → FUN_6f3f88b0（库内无体）：记后即止，零虚槽/发布写。
    let mut out = EffectObjectAssembly::default();
    let (res, stopped) = effect_tail(0, 0x999, &t, &mut out);
    assert_eq!(stopped, Some(EffectAssemblyUnsupported::TailF3f88b0));
    assert_eq!(res.owner, 0x999);
    assert_eq!(out.calls, vec![EffectAssemblyCall::TailF3f88b0]);
    assert!(out.writes.is_empty());
    // owner 解析非空但 owner 面未供给 → 发布体 owner 虚调读数缺省=未支持。
    let mut out = EffectObjectAssembly::default();
    let t_no_face = EffectTailInputs {
        owner_face: None,
        ..t
    };
    let (_, stopped) = effect_tail(0x4444, 0x999, &t_no_face, &mut out);
    assert_eq!(
        stopped,
        Some(EffectAssemblyUnsupported::PublishOwnerFaceMissing)
    );
    assert_eq!(out.writes.len(), 12, "发布体前 12 域已写");
    // 装配入口：local_48=0 → 基体前缀写保留、止于 FUN_6f3f88b0。
    let mut i = asm_inputs();
    i.local_48 = 0;
    let r = assemble_effect(2, &i);
    assert_eq!(r.writes, w(&W_BASE_A));
    assert_eq!(r.calls, vec![EffectAssemblyCall::TailF3f88b0]);
    assert_eq!(r.unsupported, Some(EffectAssemblyUnsupported::TailF3f88b0));
    let r3 = assemble_effect(3, &i);
    assert_eq!(r3.writes, w(&W_BASE_B));
    assert_eq!(
        r3.calls,
        vec![
            EffectAssemblyCall::TargetVtB8,
            EffectAssemblyCall::VecInit {
                vec: [0x3f80_0000, 0x4000_0000, 0x4040_0000]
            },
            EffectAssemblyCall::TailF3f88b0,
        ]
    );
}

// ── G9 发布体 FUN_6f3ff2e0 ── raw …e0257j-atk-gates-8bse.json #4 ──

#[test]
fn r27_g9_effect_publish() {
    let base = EffectPublishInputs {
        p2: 0x3f00_0000,
        p3: 0x1111_1111,
        p4: 0x2222_2222,
        p5: 0x3333_3333,
        p6: 0x4444_4444,
        owner: 0,
        owner_face: None,
        string_edx: 0,
        dat_6fbb81d4: 0,
    };
    // owner 空：`[0x0c]=D`、坐标三零、缩放 1.0f、`[0x28]=0xf`；仅换串一调。
    let mut out = EffectObjectAssembly::default();
    assert_eq!(effect_publish(&base, &mut out), Ok(()));
    assert_eq!(
        out.writes,
        w(&[
            (0x38, 0x3f00_0000),
            (0x4c, 0x1111_1111),
            (0x50, 0x2222_2222),
            (0x64, 0x3333_3333),
            (0x54, 0x4444_4444),
            (0x58, 0),
            (0x44, 0),
            (0x3c, 0x10),
            (0x48, 0),
            (0x40, 0),
            (0x5c, 0),
            (0x60, 0),
            (0x18, 0),
            (0x0c, 0),
            (0x68, 0),
            (0x00, 0),
            (0x04, 0),
            (0x08, 0),
            (0x10, 0x3f80_0000),
            (0x14, 0xffff_ffff),
            (0x28, 0xf),
        ])
    );
    assert_eq!(
        out.calls,
        vec![EffectAssemblyCall::PublishStringAssign { source: 0 }]
    );
    // owner 在位、`[owner+0x280]&0x10==0`：缩放 1.0f；调用序
    // 换串→vt+b8→vt+1c→66edb0→vt+ec。
    let owner_face = EffectPublishOwner {
        pos_vt1c_out: 0x40f0_0000,
        coords_66edb0: [1, 2, 3],
        byte_280: 0,
        scale_vt44: 2.0,
        vt_ec: 5,
    };
    let with_owner = EffectPublishInputs {
        owner: 0xabc,
        owner_face: Some(owner_face),
        ..base
    };
    let mut out = EffectObjectAssembly::default();
    assert_eq!(effect_publish(&with_owner, &mut out), Ok(()));
    let tail12 = w(&[
        (0x38, 0x3f00_0000),
        (0x4c, 0x1111_1111),
        (0x50, 0x2222_2222),
        (0x64, 0x3333_3333),
        (0x54, 0x4444_4444),
        (0x58, 0),
        (0x44, 0),
        (0x3c, 0x10),
        (0x48, 0),
        (0x40, 0),
        (0x5c, 0),
        (0x60, 0),
    ]);
    let mut want = tail12.clone();
    want.extend(w(&[
        (0x18, 0),
        (0x0c, 0x40f0_0000),
        (0x68, 0),
        (0x00, 1),
        (0x04, 2),
        (0x08, 3),
        (0x10, 0x3f80_0000),
        (0x14, 0xffff_ffff),
        (0x28, 5),
    ]));
    assert_eq!(out.writes, want);
    assert_eq!(
        out.calls,
        vec![
            EffectAssemblyCall::PublishStringAssign { source: 0 },
            EffectAssemblyCall::PublishOwnerVtB8,
            EffectAssemblyCall::PublishPosVt1c,
            EffectAssemblyCall::PublishCoords,
            EffectAssemblyCall::PublishOwnerVtEc,
        ]
    );
    // 缩放位置位：DAT_6fbb81d4=1.0f 时 `[0x44]/[0x48]=D`、缩放链
    // `[0x10]=0.25f`（`[0x0c]`=位置读数非缩放）；调用序在坐标与 vt+ec
    // 之间多一缩放项。
    let scaled = EffectPublishInputs {
        owner: 0xabc,
        owner_face: Some(EffectPublishOwner {
            byte_280: 0x10,
            scale_vt44: 0.25,
            ..owner_face
        }),
        dat_6fbb81d4: 0x3f80_0000,
        ..base
    };
    let mut out = EffectObjectAssembly::default();
    assert_eq!(effect_publish(&scaled, &mut out), Ok(()));
    assert_eq!(
        out.writes,
        w(&[
            (0x38, 0x3f00_0000),
            (0x4c, 0x1111_1111),
            (0x50, 0x2222_2222),
            (0x64, 0x3333_3333),
            (0x54, 0x4444_4444),
            (0x58, 0),
            (0x44, 0x3f80_0000),
            (0x3c, 0x10),
            (0x48, 0x3f80_0000),
            (0x40, 0),
            (0x5c, 0),
            (0x60, 0),
            (0x18, 0),
            (0x0c, 0x40f0_0000),
            (0x68, 0),
            (0x00, 1),
            (0x04, 2),
            (0x08, 3),
            (0x10, 0x3e80_0000),
            (0x14, 0xffff_ffff),
            (0x28, 5),
        ])
    );
    assert_eq!(
        out.calls,
        vec![
            EffectAssemblyCall::PublishStringAssign { source: 0 },
            EffectAssemblyCall::PublishOwnerVtB8,
            EffectAssemblyCall::PublishPosVt1c,
            EffectAssemblyCall::PublishCoords,
            EffectAssemblyCall::PublishScale,
            EffectAssemblyCall::PublishOwnerVtEc,
        ]
    );
    // owner 非空但 owner 面未供给：前 12 域已写后拒绝。
    let mut out = EffectObjectAssembly::default();
    let bare = EffectPublishInputs {
        owner: 0xabc,
        ..base
    };
    assert_eq!(
        effect_publish(&bare, &mut out),
        Err(EffectAssemblyUnsupported::PublishOwnerFaceMissing)
    );
    assert_eq!(out.writes.len(), 12);
}

// ── G10 到期发射体 FUN_6f4eded0 ── raw out-20261119232333-e0257h-atk-deep-5opf.json #0 ──

#[test]
fn r27_g10_attack_due_launch() {
    // `[owner+0x1e8]==0`：选择体不被调用（select 闭包未被取用）。
    let r = attack_due_launch(0x555, 0x777, 0, || -> WeaponSlotSelectReport {
        panic!("owner 门关时不得调用选择体")
    });
    assert_eq!(r.owner, 0x555);
    assert!(r.select.is_none());
    assert_eq!(r.outcome, DueLaunchOutcome::OwnerGateClosed);
    // 选中槽 1 → `槽<3` → Execute(target,1,1,0,0,0)。
    let spec = SelSpec {
        flags_20: 0x10_0000,
        ..SelSpec::default()
    };
    let r = attack_due_launch(0x555, 0x777, 1, || run_sel_report(&spec, &[0]));
    assert_eq!(
        r.outcome,
        DueLaunchOutcome::Launch { slot: 1 },
        "选择体返回码被丢弃，只读槽出参"
    );
    assert!(r.select.is_some());
    // 未选中：出参 0xffffffff（无符号不 <3）→不发射。
    let r = attack_due_launch(0x555, 0x777, 1, || {
        run_sel_report(&SelSpec::default(), &[0x98, 0x98, 0x98])
    });
    assert_eq!(r.outcome, DueLaunchOutcome::NoLaunch);
    // owner 槽 0 → 回退 FUN_6f038ae0；门值负数亦≠0（有符号比较）。
    let spec0 = SelSpec::default();
    let r = attack_due_launch(0, 0x777, -1, || run_sel_report(&spec0, &[0]));
    assert_eq!(r.owner, 0x777);
    assert_eq!(r.outcome, DueLaunchOutcome::Launch { slot: 0 });
}

/// 跑选择体（门码流脚本化），只取报告。
fn run_sel_report(s: &SelSpec, codes: &[i32]) -> WeaponSlotSelectReport {
    let mut queue = codes.to_vec();
    let inputs = WeaponSlotSelectInputs {
        ability_flags_20: s.flags_20,
        count_224: s.c224,
        count_228: s.c228,
        count_22c: s.c22c,
        slots: [
            WeaponSlotFace {
                card: s.cards[0],
                weapon_type: s.wtypes[0],
                inhibit_47bfc0: s.r47bfc0[0],
                inhibit_39c990: s.r39c990[0],
            },
            WeaponSlotFace {
                card: s.cards[1],
                weapon_type: s.wtypes[1],
                inhibit_47bfc0: s.r47bfc0[1],
                inhibit_39c990: s.r39c990[1],
            },
        ],
        walker_first_nonnull: s.walker,
        tft_version_gate: s.tft,
        target_type_id: s.tgt_type,
        target_15c: s.t15c,
        target_158: s.t158,
        flag_a: SelfFlagInputs {
            setting_nonzero: s.fa_setting,
            ecx: s.fa_ecx,
        },
        flag_b: SelfFlagInputs {
            setting_nonzero: s.fb_setting,
            ecx: s.fb_ecx,
        },
        gate: &mut |_site: WeaponGateSite| queue.remove(0),
    };
    weapon_slot_select(inputs)
}

// ── 接线：execute_attack 效果臂 → EffectAssembled 行（引擎序先于能力带派发） ──

#[test]
fn r27_execute_wires_effect_assembly() {
    let cycle = AttackCycleState::default();
    // case 6 + 全链供给：前缀 4+基体 A 4+发布 21=29 域写，零未支持。
    let w = weapon(6);
    let mut i = inputs(&w);
    i.effect = asm_inputs();
    let mut t = target_face(30.0);
    let report = run(&i, &cycle, Some(&mut t), &mut std::iter::repeat(0));
    let assembled: Vec<_> = report
        .ops
        .iter()
        .filter(|op| matches!(op, AttackChainOp::EffectAssembled { .. }))
        .collect();
    assert_eq!(
        assembled,
        vec![&AttackChainOp::EffectAssembled {
            path: EffectAssemblyPath::Case6Prefix86f0,
            writes: 29,
            unsupported: None,
        }]
    );
    // 引擎序：…WeaponSwitch→EffectAssembled→EffectDispatched（末行）。
    let names: Vec<&str> = report
        .ops
        .iter()
        .map(|op| match op {
            AttackChainOp::WeaponSwitch { .. } => "switch",
            AttackChainOp::EffectAssembled { .. } => "assembled",
            AttackChainOp::EffectDispatched { .. } => "dispatched",
            _ => "other",
        })
        .collect();
    assert_eq!(
        &names[..],
        &[
            "other",
            "other",
            "other",
            "switch",
            "assembled",
            "dispatched"
        ]
    );
    assert_eq!(t.damage.life.value_78, 30.0, "效果分支零承伤");
    // switch 前三行（既有锚：目标在场〔0x200 位不改变有目标解析〕/掷算
    // 2d6+1=1.0/近战包 dt=0x10）。
    let prefix = || {
        vec![
            AttackChainOp::TargetResolved {
                resolution: TargetResolution::Target(TARGET),
            },
            AttackChainOp::DamageRolled {
                outcome: war3::world_runtime::attack_exec::RollOutcome::Rolled(1.0),
            },
            AttackChainOp::PacketBuilt {
                flags: 0x100,
                dt: 0x10,
                weapon_type: 0x0a,
                attack_type: 0,
            },
        ]
    };
    // 缺省面（local_48=0）：前缀+基体写保留、止于 FUN_6f3f88b0。
    for (wtype, path, writes) in [
        (2, EffectAssemblyPath::Case2BaseA, 4),
        (5, EffectAssemblyPath::Case5Thunk8790, 4),
        (6, EffectAssemblyPath::Case6Prefix86f0, 8),
        (7, EffectAssemblyPath::Case7Prefix8740, 8),
        (3, EffectAssemblyPath::Case3BaseB, 5),
        (8, EffectAssemblyPath::Case8Prefix6750, 8),
    ] {
        let w = weapon(wtype);
        let mut t = target_face(30.0);
        let report = run(&inputs(&w), &cycle, Some(&mut t), &mut std::iter::repeat(0));
        let mut want = prefix();
        want.extend([
            AttackChainOp::WeaponSwitch { wtype },
            AttackChainOp::EffectAssembled {
                path,
                writes,
                unsupported: Some(EffectAssemblyUnsupported::TailF3f88b0),
            },
            AttackChainOp::EffectDispatched {
                wtype,
                slot: effect_case_slot(wtype).unwrap(),
                handled: false,
            },
        ]);
        assert_eq!(report.ops, want, "wtype={wtype}");
    }
    // 0x200 位置位：case 3 → 基体 B′（零写）；case 8 → 三零元后止。
    for (wtype, path, writes) in [
        (3, EffectAssemblyPath::Case3BaseBPrime6a00, 0),
        (8, EffectAssemblyPath::Case8Prefix6720BaseBPrime6a00, 3),
    ] {
        let w = weapon(wtype);
        let mut i = inputs(&w);
        i.ability_flag_0x200 = true;
        i.effect.ability_flag_0x200 = true;
        let mut t = target_face(30.0);
        let report = run(&i, &cycle, Some(&mut t), &mut std::iter::repeat(0));
        let mut want = prefix();
        want.extend([
            AttackChainOp::WeaponSwitch { wtype },
            AttackChainOp::EffectAssembled {
                path,
                writes,
                unsupported: Some(EffectAssemblyUnsupported::BaseBPrime6a00),
            },
            AttackChainOp::EffectDispatched {
                wtype,
                slot: effect_case_slot(wtype).unwrap(),
                handled: false,
            },
        ]);
        assert_eq!(report.ops, want, "wtype={wtype} 0x200 置位");
    }
}
