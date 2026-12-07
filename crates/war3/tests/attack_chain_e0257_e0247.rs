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
//! - R29（E-0257 增补五消费，2026-11-24——门③臂勘正）：oracle=微型 x86 解释器**直接
//!   执行 raw asm listing**（不手算）——raw=`evidence/raw/`out-20261124043905-e0257m-
//!   atk-callsite-bodies-0x6z.json（#5 FUN_6f68aa30 门体 asm）、out-20261124042427-
//!   e0257k-atk-asm-8ypw.json（#1 FUN_6f479450 槽选择体 asm、#2 FUN_6f3f6cc0 公共尾
//!   asm、#9/#10 ④臂/咨询体 asm）；工具与输出=`.local/r29-attack-gate-consume-20261124/`
//!   （x86emu_r29.py / selftest_r29.py / oracle_r29.py / oracle_out.txt /
//!   expected_r29.json）；契约与验收=任务档
//!   `.zcode/plans/battle-r29-gate-consume-20261124.md`。
//! - R30（E-0257 增补五余面消费，2026-11-24——门尾两体转录+四调用站）：门④/⑦臂改真调
//!   `attack_gate_tail::gate_low_enum/gate_consult`，R29 的两脚本返值入参与 0x1557 哨兵撤销；
//!   扫描段/真门流/W1 预期值按 `.local/r30-attack-gate-rest-20261124/oracle_r30.py`
//!   （C/D/E/J 段）重导。门尾两体与四宿主的行为测试在 `tests/attack_gate_e0257.rs`。

use war3::entity_store::DeathGateOutcome;
use war3::world_runtime::attack_chain::{
    assemble_effect, attack_due_launch, attr_bonus_anchor, begin_decay, coords_66edb0,
    death_process, effect_case_slot, effect_publish, effect_tail, execute_attack,
    missile_art_6f3f88b0, owner_fallback_038ae0, record_entry_3fa750, resolve_6f037350,
    resolve_target, AbilityRecordFace, AttackChainEvent, AttackChainOp, AttackCycleState,
    AttackExecuteInputs, AttackOutcome, AttackTargetFace, ChannelId, DeathProcessInputs,
    DeathProcessOp, DueLaunchOutcome, EffectAssemblyCall, EffectAssemblyInputs, EffectAssemblyPath,
    EffectAssemblyUnsupported, EffectFieldWrite, EffectObjectAssembly, EffectOwnerVia,
    EffectPublishInputs, EffectPublishOwner, EffectTailInputs, EffectTailResult, HandleResolveFace,
    HandleSlot, MissInputs, MissileArtFace, MissileArtTable, OwnerFallback038ae0,
    OwnerFallbackObjFace, PublishCoordsInputs, ReArmValues, TargetResolution, TimerObjectPresence,
    WeaponSlotInputs, APPLY_GATE_SLOT_154, ATTR_BONUS_KEYS, EFFECT_CASE_SLOTS, EXECUTE_CALLERS,
};
use war3::world_runtime::attack_exec::{
    ability_chain_any_vt_1a0, attack_bits_assemble, attack_gate, mask_normalize, self_flag_a,
    self_flag_b, weapon_slot_select, weapon_slot_select_with, weapon_slot_valid, AttackBitsInputs,
    AttackGateInputs, AttackGateResult, GateConsultArgs, GateConsultSide, GateLowEnumArgs,
    SelfFlagInputs, WeaponGateCall, WeaponGateSite, WeaponSlotFace, WeaponSlotOp,
    WeaponSlotSelectInputs, WeaponSlotSelectOutcome, WeaponSlotSelectReport, FN_GATE_CONSULT,
    FN_GATE_LOW_ENUM, MASK_NORMALIZE_GROUPS, UNIT_CLASS_TYPE_ID,
};
use war3::world_runtime::attack_tail_slots::{PlayDataMissileFace, TailVtSlotsFace};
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
        // UANIM-W5：死亡站动画通道缺席＝纯七步既有形（引擎时序接线＝通道在场分支）。
        death_anim: None,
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
    inputs: &mut AttackExecuteInputs<'_>,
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
        &mut i,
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
        &mut i2,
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
            &mut inputs(&w),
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
        let report = run(
            &mut inputs(&w),
            &cycle,
            Some(&mut t),
            &mut std::iter::repeat(0),
        );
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
    let report = run(
        &mut inputs(&w),
        &cycle,
        Some(&mut t),
        &mut std::iter::repeat(0),
    );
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
        &mut i,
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
        &mut i3,
        &AttackCycleState::default(),
        Some(&mut t3),
        &mut std::iter::repeat(0),
    );
    assert_eq!(report3.outcome, AttackOutcome::Missed);
    // 等高（h_att≥h_def）→命中。
    i3.miss.defender_height = 5.0;
    let mut t3b = target_face(30.0);
    let report3b = run(
        &mut i3,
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
        &mut inputs(&w),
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
        &mut i,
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
        &mut inputs(&w),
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
        &mut inputs(&w),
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
        &mut inputs(&w),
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
        &mut i,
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
        &mut i3,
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
        &mut inputs(&w),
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
        &mut inputs(&w),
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
    let r1 = run(&mut inputs(&w), &cycle, Some(&mut t), &mut draws.by_ref());
    assert!(matches!(r1.outcome, AttackOutcome::Hit { applied, .. } if applied == 7.0));
    // 攻击发生→FUN_6f509f90 重调度。
    cycle.attack_happened(0.0, 1, &values, presence);
    assert_eq!(cycle.timers.due(ChannelId::A), Some(1.0));
    let r2 = run(&mut inputs(&w), &cycle, Some(&mut t), &mut draws.by_ref());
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
    let report = run(
        &mut inputs(&w),
        &cycle,
        Some(&mut t),
        &mut std::iter::repeat(0),
    );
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
                &mut inputs(&w),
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
        &mut i,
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
        &mut i4,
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
    let report = run(&mut i, &cycle, Some(&mut t), &mut std::iter::repeat(0));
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

/// E-0257 增补四/五：瀑布门+位组装+码族锚。
#[test]
fn r6_gate_waterfall_anchors() {
    use war3::world_runtime::attack_chain::{
        ATTACK_GATE_CODES, FN_ATTACK_GATE_WATERFALL, FN_BITS_ASSEMBLER,
    };
    assert_eq!(FN_ATTACK_GATE_WATERFALL, 0x6f68_aa30);
    assert_eq!(FN_BITS_ASSEMBLER, 0x6f69_1240);
    // R27 勘正+R29 增补五：可达字面码族十三值——变体 0x74/0x96/0x97/0x9b/0x9d/0x9e
    // 并入（raw e0257m #5 asm：归一化实参=EDX 旗 ⇒ 段空臂变体可达；R27
    // `ATTACK_GATE_DEAD_VARIANTS` 表撤销）。param_1 改写值 0xf、槽选择体码 0x36/0xbc
    // 非本门返回码。
    assert_eq!(
        ATTACK_GATE_CODES,
        &[0x00, 0x5c, 0x72, 0x74, 0x96, 0x97, 0x98, 0x9b, 0x9c, 0x9d, 0x9e, 0xcd, 0xdd]
    );
    // 门尾两体（e0257k #9/#10 asm；R30 已转录于 attack_gate_tail）。
    assert_eq!(FN_GATE_LOW_ENUM, 0x6f69_0dd0);
    assert_eq!(FN_GATE_CONSULT, 0x6f68_a650);
    // 槽选择体两站门栈参恒 (-1,0,0,-1)（raw e0257k #1：0x6f47954a..0x6f479550、
    // 0x6f4795f4..0x6f4795fa）。
    let st = WeaponGateCall::STACK;
    assert_eq!((st.p1, st.p2, st.p3, st.p4), (-1, 0, 0, 0xffff_ffff));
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
        byte_08: 0,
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
    assert_eq!(with(UNIT_CLASS_TYPE_ID, |b| b.byte_08 = 8), 0x55a0_0000);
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
            b.byte_08 = 8;
            b.class_bits_248 = 0xa8;
            b.word_24c = 0x1000;
            b.flags_5c = 0x300;
            b.first_letter_33 = b'H';
        }),
        0xaa60_1000
    );
    // 小位串（非单位）：`[+8]&8` 位 | vt+0x114() | (vt+0x13c()!=0 ?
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
            b.byte_08 = 8;
            b.vt_13c = 7;
        }),
        0x0220_0000
    );
}

// ── G3 瀑布门 FUN_6f68aa30 ── R29 重导：raw out-20261124043905-e0257m-atk-callsite-
// bodies-0x6z.json #5（asm 143 条）。预期值=解释器直接执行该 listing 的输出
// （oracle_r29.py A/A2/B/B2 段；任务档 V1/V2）。③臂归一化实参=EDX 旗（0x6f68aa69
// `MOV ECX,EDX`）⇒ 交值=掩码∧n(旗)，④臂与六段空变体臂可达。

/// 六段全非空的基掩码（bits 1..11 + 16..31）。
const GATE_FULL: u32 = 0xfff0_0ffe;
/// 旗低位=掩码低位 {bit9,bit10,bit11}（0x1e 块向量用）。
const LOW_BITS: u32 = 0xe00;

/// 门体缺省入参（p1=-1、p2=0：咨询体/走查体不触；咨询侧输入取缺省）。
fn gate_inputs(mask: u32, flags: u32) -> AttackGateInputs {
    AttackGateInputs {
        mask,
        flags,
        p1: -1,
        p2: 0,
        p3: 0,
        p4: 0,
        p2_byte_60_bit0: false,
        r_470a60: 0,
        consult: GateConsultSide::default(),
    }
}

fn gate_with(mask: u32, flags: u32, f: fn(&mut AttackGateInputs)) -> AttackGateResult {
    attack_gate(&{
        let mut g = gate_inputs(mask, flags);
        f(&mut g);
        g
    })
}

fn code_of(mask: u32, flags: u32) -> i32 {
    attack_gate(&gate_inputs(mask, flags)).code
}

/// FNV-1a 32 位，逐 u32 小端四字节喂入（与 oracle `fnv_words` 同构）。
struct Fnv(u32);

impl Fnv {
    fn new() -> Self {
        Fnv(0x811c_9dc5)
    }

    fn word(&mut self, w: u32) {
        for i in 0..4 {
            self.0 = (self.0 ^ ((w >> (8 * i)) & 0xff)).wrapping_mul(0x0100_0193);
        }
    }
}

/// LCG（与 oracle `Lcg` 同构：`x = x*1664525 + 1013904223 mod 2^32`）。
struct Lcg(u32);

impl Lcg {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.0
    }

    fn r(&mut self, k: u32) -> u32 {
        self.next() % k
    }
}

/// 门体产出的规范字序列（code, ④臂?,ECX,EDX, 咨询?,ECX,EDX,s0,s1,s2, 走查?）。
fn gate_words(r: &AttackGateResult) -> Vec<u32> {
    let mut ws = vec![r.code as u32];
    match r.low_enum {
        Some(a) => ws.extend([1, a.ecx, a.edx]),
        None => ws.push(0),
    }
    match r.consult {
        Some(c) => ws.extend([
            1,
            c.args.ecx,
            c.args.edx as u32,
            c.args.stack[0],
            c.args.stack[1],
            c.args.stack[2],
        ]),
        None => ws.push(0),
    }
    ws.push(r.consulted_470a60 as u32);
    ws
}

// ── ③臂三类输入①：旗为 0（n(0)=0xfdd1f00e）──

#[test]
fn r29_g3_flag_zero() {
    // a1 各段默认位全在掩码内→全过。
    assert_eq!(code_of(GATE_FULL, 0), 0);
    // a2 掩码 24-25 段空→0x98。
    assert_eq!(code_of(GATE_FULL & !0x300_0000, 0), 0x98);
    // a3 掩码该段只有 bit25：n(0) 不含 bit25⇒交后段空、原始掩码 bit24 清→0x98。
    assert_eq!(code_of((GATE_FULL & !0x300_0000) | 0x200_0000, 0), 0x98);
    // c3 段内两位齐：旗缺位也不空。
    assert_eq!(code_of(GATE_FULL, 0x200_0000), 0);
    // a4 n(0)&0x7fe={bit1,bit2,bit3}，掩码低位只有 bit10⇒④臂
    // FUN_6f690dd0(0xfff00c00, 0xfdd1f00e)=0x93（oracle_r30 C 段 a4）。
    let r = gate_with((GATE_FULL & !0x7fe) | 0x400, 0, |_| {});
    assert_eq!(r.code, 0x93);
    assert_eq!(
        r.low_enum,
        Some(GateLowEnumArgs {
            ecx: 0xfff0_0c00,
            edx: 0xfdd1_f00e,
        })
    );
    // c4 头门：旗 bit0→0xdd。
    assert_eq!(code_of(GATE_FULL, 1), 0xdd);
}

// ── ③臂三类输入②：旗与掩码有交集——六段空变体臂各一条+六基码 ──

#[test]
fn r29_g3_six_variant_arms() {
    // 变体：n(旗) 在该段只留旗自有位，掩码该段只有另一位⇒段空，原始掩码判定位在
    // （变体式 NEG/SBB/AND/LEA 的 cond 真值=M+A）。
    assert_eq!(code_of(GATE_FULL & !0x200_0000, 0x200_0000), 0x74); // b1 24-25
    assert_eq!(code_of(GATE_FULL & !0x100_000, 0x100_000), 0x96); // b2 20-21
    assert_eq!(code_of(GATE_FULL & !0x400_0000, 0x400_0000), 0x9b); // b3 26-27
    assert_eq!(code_of(GATE_FULL & !0x800_000, 0x800_000), 0x97); // b4 22-23
    assert_eq!(code_of(GATE_FULL & !0x1000_0000, 0x1000_0000), 0x9d); // b5 28-29
    assert_eq!(code_of(GATE_FULL & !0x4000_0000, 0x4000_0000), 0x9e); // b6 30-31
                                                                      // 基码：同形但原始掩码判定位清。
    assert_eq!(code_of(GATE_FULL & !0x300_0000, 0x200_0000), 0x98);
    assert_eq!(code_of(GATE_FULL & !0x200_000, 0x200_000), 0x5c);
    assert_eq!(code_of(GATE_FULL & !0x800_0000, 0x800_0000), 0x9c);
    assert_eq!(code_of(GATE_FULL & !0x400_000, 0x400_000), 0x72);
    assert_eq!(code_of(GATE_FULL & !0x2000_0000, 0x2000_0000), 0x5c);
    assert_eq!(code_of(GATE_FULL & !0x8000_0000, 0x8000_0000), 0x5c);
    // c1 低位交集：旗 bit9 在掩码内→过④。
    assert_eq!(code_of((GATE_FULL & !0x7fe) | 0x200 | 0x400, 0x200), 0);
}

// ── ④臂：FUN_6f690dd0(ECX=原始掩码, EDX=n(旗)) ──

#[test]
fn r29_g3_low_enum_arm() {
    // c2 旗 bit9 不在掩码低位⇒交值 0x7fe 段空→④臂（0x6f68aa7f..0x6f68aa83）；
    // FUN_6f690dd0(0xfff00c00, 0xfdd1f200)=0x66（旗位 0x200 单例——oracle_r30 C 段 c2）。
    let r = gate_with((GATE_FULL & !0x7fe) | 0x400, 0x200, |_| {});
    assert_eq!(r.code, 0x66);
    assert_eq!(
        r.low_enum,
        Some(GateLowEnumArgs {
            ecx: 0xfff0_0c00,
            edx: 0xfdd1_f200,
        })
    );
    assert!(r.consult.is_none() && !r.consulted_470a60);
}

// ── 0xcd 臂：位测试=n(旗)&0x400000（0x6f68ab48）──

#[test]
fn r29_g3_cd_arm_tests_normalized_flag() {
    // d1 旗只带 bit23：n(旗) 无 0x400000、掩码 bit23 留下（22-23 段非空）→0xcd。
    let r = gate_with(GATE_FULL & !0x400_000, 0x800_000, |g| {
        g.p2 = 0x3000;
        g.r_470a60 = 1;
    });
    assert_eq!(r.code, 0xcd);
    assert!(r.consulted_470a60 && r.consult.is_none());
    // a5 旗=0：n(0) 含 0x400000⇒不触（R27 模型把归一化实参当掩码，此处会给 0xcd）。
    let r = gate_with(GATE_FULL & !0x400_000, 0, |g| {
        g.p2 = 0x3000;
        g.r_470a60 = 1;
    });
    assert_eq!((r.code, r.consulted_470a60), (0, true));
    // d2 旗含 0x400000⇒不触。
    let r = gate_with(GATE_FULL, 0x400_000, |g| {
        g.p2 = 0x3000;
        g.r_470a60 = 1;
    });
    assert_eq!((r.code, r.consulted_470a60), (0, true));
    // d3 旗含 0x400000 而掩码缺 bit22：22-23 段先空→0x72（走不到 0xcd 判定）。
    let r = gate_with(GATE_FULL & !0x400_000, 0x400_000, |g| {
        g.p2 = 0x3000;
        g.r_470a60 = 1;
    });
    assert_eq!((r.code, r.consulted_470a60), (0x72, false));
    // d4 走查=0→不触；d5 p2=0→走查体不被咨询。
    let r = gate_with(GATE_FULL & !0x400_000, 0x800_000, |g| {
        g.p2 = 0x3000;
        g.r_470a60 = 0;
    });
    assert_eq!((r.code, r.consulted_470a60), (0, true));
    let r = gate_with(GATE_FULL & !0x400_000, 0x800_000, |g| g.r_470a60 = 1);
    assert_eq!((r.code, r.consulted_470a60), (0, false));
}

// ── 咨询体实参 (n(旗), p1, p2, p3, p4) 与门尾真接（R30；oracle_r30 C 段 e1..e6）──

#[test]
fn r29_g3_consult_args() {
    // e1：ECX=n(旗)=n(0x5a5a)=0xfdd05a5a（旗自身在 0x7fe/0x1f000 段有位⇒该两段不补
    // 默认位；0x6f68ab02 `MOV ECX,EAX`）；EDX=p1；栈参=门的 p2,p3,p4。咨询体（R30 真调）：
    // EDI=vt+0xec(0x1111)=0xec2≠EDX → 检查一=0 → bit16 清 → 0x88。
    let r = gate_with(GATE_FULL, 0x5a5a, |g| {
        g.p1 = 0;
        g.p2 = 0x3000;
        g.p3 = 0x1111;
        g.p4 = 0x2222;
        g.consult = GateConsultSide {
            p3_vt_ec: 0xec2,
            ..GateConsultSide::default()
        };
    });
    assert_eq!(r.code, 0x88);
    assert_eq!(
        r.consult.map(|c| c.args),
        Some(GateConsultArgs {
            ecx: 0xfdd0_5a5a,
            edx: 0,
            stack: [0x3000, 0x1111, 0x2222],
        })
    );
    // e2 `[p2+0x60]&1`→p1 改写 0xf（0x6f68aa3d..0x6f68aa4a）：p1=-1 亦咨询，EDX=0xf。
    let r = gate_with(GATE_FULL, 0x5a5a, |g| {
        g.p1 = -1;
        g.p2 = 0x2000;
        g.p2_byte_60_bit0 = true;
        g.p3 = 0x1111;
        g.p4 = 0x2222;
        g.consult = GateConsultSide {
            p3_vt_ec: 0xec2,
            ..GateConsultSide::default()
        };
    });
    assert_eq!(
        (r.code, r.consult.map(|c| c.args)),
        (
            0x88,
            Some(GateConsultArgs {
                ecx: 0xfdd0_5a5a,
                edx: 0xf,
                stack: [0x2000, 0x1111, 0x2222],
            })
        )
    );
    // e3 p1=-1：不咨询；走查体照常。
    let r = gate_with(GATE_FULL, 0x5a5a, |g| {
        g.p1 = -1;
        g.p2 = 0x3000;
        g.p3 = 0x1111;
        g.p4 = 0x2222;
        g.r_470a60 = 1;
    });
    assert_eq!(
        (r.code, r.consult.is_none(), r.consulted_470a60),
        (0, true, true)
    );
    // e4 26-27 段空先于咨询（0x6f68aad9 在 0x6f68aaf8 之前）。
    let r = gate_with(GATE_FULL & !0xc000_000, 0x5a5a, |g| {
        g.p1 = 0;
        g.p2 = 0;
    });
    assert_eq!((r.code, r.consult.is_none()), (0x9c, true));
    // e5 自比较臂（p1==p2）∧bit12 清→0x85——R29 以脚本返 0 假定「咨询返 0 续行走查」；
    // 真咨询体对 p1==p2 出 0x85，门即返、不走查（先读 vt+0xec 再判自比较）。
    let r = gate_with(GATE_FULL, 0x2000, |g| {
        g.p1 = 0x3000;
        g.p2 = 0x3000;
        g.p3 = 0x3000;
        g.p4 = 0x2222;
        g.r_470a60 = 1;
        g.consult = GateConsultSide {
            p3_vt_ec: 0xec1,
            ..GateConsultSide::default()
        };
    });
    let consult = r.consult.as_ref().unwrap();
    assert_eq!(
        (
            r.code,
            r.consulted_470a60,
            consult.result.code,
            consult.result.vt_ec_read
        ),
        (0x85, false, 0x85, Some((0x3000, 0xec1)))
    );
    // e6 同形旗 bit12 在→咨询返 0→续行走查。
    let r = gate_with(GATE_FULL, 0x1000, |g| {
        g.p1 = 0x3000;
        g.p2 = 0x3000;
        g.p3 = 0x3000;
        g.p4 = 0x2222;
        g.r_470a60 = 1;
        g.consult = GateConsultSide {
            p3_vt_ec: 0xec1,
            ..GateConsultSide::default()
        };
    });
    assert_eq!(
        (r.code, r.consult.is_some(), r.consulted_470a60),
        (0, true, true)
    );
}

// ── 头门与 `TEST BL,0x1e` 块结构（R27 G3 结构向量按 asm 语义重导）──

#[test]
fn r29_g3_head_and_low_block_structure() {
    // 头门（0x6f68aa4d..0x6f68aa66）。
    assert_eq!(code_of(GATE_FULL | 1, 0), 0xdd);
    assert_eq!(code_of(GATE_FULL, 1), 0xdd);
    assert_eq!(code_of(GATE_FULL & !0x7fe, 0), 0xdd);
    assert_eq!(code_of((GATE_FULL & !0x7fe) | 0x800, 0), 0xdd);
    // `TEST BL,0x1e`（0x6f68aad0）读原始掩码 bits 1..4：全清→块跳过（24-25、20-21 在块前）。
    assert_eq!(code_of(GATE_FULL & !0x1e, LOW_BITS), 0);
    assert_eq!(code_of(GATE_FULL & !0x1e & !0x300_0000, LOW_BITS), 0x98);
    assert_eq!(code_of(GATE_FULL & !0x1e & !0x30_0000, LOW_BITS), 0x5c);
    assert_eq!(
        code_of(
            GATE_FULL & !0x1e & !0xc00_0000 & !0xc0_0000 & !0x3000_0000 & !0xc000_0000,
            LOW_BITS
        ),
        0
    );
    assert_eq!(code_of(GATE_FULL & !0x1e & !0xc00_0000, LOW_BITS), 0);
    // bit4 置→块进入：块内四段空→26-27 段空 0x9c。
    assert_eq!(
        code_of(
            ((GATE_FULL & !0x1e) | 0x10) & !0xc00_0000 & !0xc0_0000 & !0x3000_0000 & !0xc000_0000,
            LOW_BITS
        ),
        0x9c
    );
    // 各段清一位：n(旗) 在 24-25/20-21 段只留默认位 bit24/bit20——清掉默认位即段空
    // （R27 模型此处 12 条全 0；asm 语义下 bit24→0x98、bit20→0x96）。
    let ones = [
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
    ];
    let want = [0x98, 0, 0x96, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    for flags in [0, LOW_BITS] {
        for (one, want) in ones.into_iter().zip(want) {
            assert_eq!(
                code_of(GATE_FULL & !one, flags),
                want,
                "cleared bit {one:#x} flags={flags:#x}"
            );
        }
    }
}

// ── 门体随机扫描对拍（选择体无关；逐样本字序列 FNV）──

#[test]
fn r29_g3_scan_cross_check() {
    // oracle B：LCG 种子 20261124、4096 样本、p1=-1/p2=0；掩码/旗清 bit0（LCG 乘数
    // 加数皆奇⇒相邻输出奇偶交替，每轮首个抽取奇偶恒定的伪影）。
    let mut rng = Lcg(20_261_124);
    let mut hist = std::collections::BTreeMap::new();
    let mut h = Fnv::new();
    for i in 0..4096u32 {
        let (x, y) = (rng.next(), rng.next());
        let mask = (if i % 2 == 0 { x } else { x | 6 }) & 0xffff_fffe;
        let flags = y & 0xffff_fffe;
        let r = attack_gate(&gate_inputs(mask, flags));
        *hist.entry(r.code as u32).or_insert(0u32) += 1;
        for w in gate_words(&r) {
            h.word(w);
        }
    }
    // 六个「死变体」全部出现；④臂 64 次的码=低段枚举体真值 0x62..0x67/0x89（R30；R29 以
    // u32::MAX 键计 64 次——oracle_r30 D 段回归：④臂触达集合一致）。
    let want: Vec<(u32, u32)> = vec![
        (0, 195),
        (0x5c, 972),
        (0x62, 4),
        (0x63, 4),
        (0x64, 4),
        (0x65, 4),
        (0x66, 4),
        (0x67, 4),
        (0x72, 237),
        (0x74, 246),
        (0x89, 40),
        (0x96, 286),
        (0x97, 49),
        (0x98, 1547),
        (0x9b, 71),
        (0x9c, 389),
        (0x9d, 25),
        (0x9e, 15),
    ];
    assert_eq!(hist.into_iter().collect::<Vec<_>>(), want);
    assert_eq!(h.0, 0x5e64_af28);
}

#[test]
fn r29_g3_scan_full_arms_cross_check() {
    // oracle_r30 D 段 D2：LCG 种子 20261125；p1/p2/改写位/走查/咨询侧输入按 y 的位取
    // （`scan_b2_args`）。
    let mut rng = Lcg(20_261_125);
    let (mut h, mut low, mut con, mut walk, mut cd, mut dd) =
        (Fnv::new(), 0u32, 0u32, 0u32, 0u32, 0u32);
    let (mut vtec, mut cha, mut chb) = (0u32, 0u32, 0u32);
    for i in 0..4096u32 {
        let (x, y) = (rng.next(), rng.next());
        let mask = (if i % 2 == 0 { x } else { x | 6 }) & 0xffff_fffe;
        let flags = y & 0xffff_fffe;
        let r = attack_gate(&AttackGateInputs {
            mask,
            flags,
            p1: if y & 0x100 != 0 { 0 } else { -1 },
            p2: if y & 0x200 != 0 { 0x3000 } else { 0 },
            p3: if y & 0x1000 != 0 { 0x3000 } else { 0x1111 },
            p4: 0x2222,
            p2_byte_60_bit0: y & 0x400 != 0,
            r_470a60: if y & 0x800 != 0 { 1 } else { 0 },
            // 咨询体经门 param_3 读 `vt+0xec()`：p3=0x3000（y bit12）时取 0x3000 的面，
            // 否则取 0x1111 的面（恒 0）。
            consult: GateConsultSide {
                p3_vt_ec: if y & 0x1000 == 0 {
                    0
                } else if y & 0x2000 == 0 {
                    0xec1
                } else if y & 0x4000 == 0 {
                    0
                } else {
                    0xf
                },
                singleton: 0x6000_0000,
                check_a: (y & 0x8000 != 0) as i32,
                check_b: (y & 0x10000 != 0) as i32,
            },
        });
        low += r.low_enum.is_some() as u32;
        con += r.consult.is_some() as u32;
        walk += r.consulted_470a60 as u32;
        cd += (r.code == 0xcd) as u32;
        dd += (r.code == 0xdd) as u32;
        if let Some(c) = &r.consult {
            vtec += c.result.vt_ec_read.is_some() as u32;
            cha += c.result.check_a.is_some() as u32;
            chb += c.result.check_b.is_some() as u32;
        }
        for w in gate_words(&r) {
            h.word(w);
        }
    }
    assert_eq!((low, con, walk, cd, dd), (384, 450, 201, 12, 4));
    assert_eq!((vtec, cha, chb), (428, 150, 83));
    assert_eq!(h.0, 0x99a1_b73b);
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
        field_f4: 0,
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

// ── G6 武器槽选择体 FUN_6f479450 ── R29 重导：raw out-20261124042427-e0257k-atk-asm-
// 8ypw.json #1（asm 155 条）。预期值=解释器执行「选择体 listing+内嵌门体 listing」的
// 输出（oracle_r29.py C/D0/D/E 段；任务档 V3..V5）。生产路径门按 [`attack_gate`] 真接线
// （[`weapon_slot_select`]）；场景测试以脚本门码流注入（[`weapon_slot_select_with`]）。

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
    /// 目标对象读面（缺省=单位默认位串、`[+0x24c]=0` ⇒ 位组装 0x55900000）。
    target: AttackBitsInputs,
    t15c: i32,
    t158: i32,
    /// `[this+0xf4+slot*4]`——两旗共用的 ECX（0x6f47959f）。
    f4: [u32; 2],
    fa_setting: bool,
    fb_setting: bool,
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
            target: bits(UNIT_CLASS_TYPE_ID),
            t15c: 0,
            t158: 0,
            f4: [0, 0],
            fa_setting: false,
            fb_setting: false,
        }
    }
}

fn sel_inputs(s: &SelSpec) -> WeaponSlotSelectInputs {
    WeaponSlotSelectInputs {
        ability_flags_20: s.flags_20,
        count_224: s.c224,
        count_228: s.c228,
        count_22c: s.c22c,
        slots: [
            WeaponSlotFace {
                card: s.cards[0],
                weapon_type: s.wtypes[0],
                field_f4: s.f4[0],
                inhibit_47bfc0: s.r47bfc0[0],
                inhibit_39c990: s.r39c990[0],
            },
            WeaponSlotFace {
                card: s.cards[1],
                weapon_type: s.wtypes[1],
                field_f4: s.f4[1],
                inhibit_47bfc0: s.r47bfc0[1],
                inhibit_39c990: s.r39c990[1],
            },
        ],
        walker_first_nonnull: s.walker,
        tft_version_gate: s.tft,
        target: s.target,
        target_15c: s.t15c,
        target_158: s.t158,
        flag_a: SelfFlagInputs {
            setting_nonzero: s.fa_setting,
        },
        flag_b: SelfFlagInputs {
            setting_nonzero: s.fb_setting,
        },
    }
}

/// 以脚本化门码流（按调用序消费，多用即 panic）跑选择体；返回
/// (产出, 门码调用序, journal)。
fn run_sel(s: &SelSpec, codes: &[i32]) -> (WeaponSlotSelectOutcome, Vec<i32>, Vec<WeaponSlotOp>) {
    let mut queue = codes.to_vec();
    let report = weapon_slot_select_with(sel_inputs(s), |_: WeaponGateCall| queue.remove(0));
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

fn slot_eval(slot: u32, mask: u32, flags: u32) -> WeaponGateCall {
    WeaponGateCall {
        site: WeaponGateSite::SlotEval { slot },
        mask,
        flags,
    }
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
fn r29_g6_weapon_slot_select_scenarios() {
    // oracle D0：R27 G6 的 27 条定向场景经 asm 解释器复核（双旗 ECX 并为 f4 单域）。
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
                s.f4 = [4, 4];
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
                s.f4 = [6, 6];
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
                s.f4 = [4, 2];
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
                s.f4 = [1, 1];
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
                s.f4 = [2, 2];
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
                s.f4 = [6, 6];
            }),
            vec![0],
            selected(0),
            vec![0],
        ),
        (
            "r TFT 门开但目标非单位→双旗基清",
            spec(|s| {
                s.tft = true;
                s.target = bits(0x1111_1111);
                s.t15c = 1;
                s.t158 = 1;
                s.fa_setting = true;
                s.f4 = [4, 4];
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
                s.f4 = [4, 4];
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
                s.fb_setting = true;
                s.f4 = [0, 0];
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
            "y 旗 A 假旗 B 真→0xbc（两旗同 ECX=1）",
            spec(|s| {
                s.tft = true;
                s.t15c = 1;
                s.t158 = 1;
                s.fa_setting = true;
                s.fb_setting = true;
                s.f4 = [1, 1];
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
        // 入口位组装（ECX=目标对象）：单位默认位串 0x55900000；非单位（场景 r）小位串
        // 0x01100000。
        let want_mask = if s.target.obj_type_id == UNIT_CLASS_TYPE_ID {
            0x5590_0000
        } else {
            0x0110_0000
        };
        assert_eq!(
            ops.first(),
            Some(&WeaponSlotOp::BitsAssembled { mask: want_mask }),
            "{name} 入口位组装"
        );
        let evals = ops
            .iter()
            .filter(|op| matches!(op, WeaponSlotOp::Normalize { .. }))
            .count() as i32;
        if let WeaponSlotSelectOutcome::Failed { evaluated, .. } = got {
            assert_eq!(evals, evaluated, "{name} 评估计数（归一化行数）");
        }
    }
    // journal 全序（场景 h）：位组装→槽0 有效→归一化(卡 0x20)→门(EDX=卡)→旗 A
    // (ECX=4 触发)→槽1 同序→旗 A(ECX=2 未触发)。
    let h = spec(|s| {
        s.tft = true;
        s.t15c = 1;
        s.fa_setting = true;
        s.f4 = [4, 2];
    });
    let (got, _, ops) = run_sel(&h, &[0, 0]);
    assert_eq!(got, selected(1));
    assert_eq!(
        ops,
        vec![
            WeaponSlotOp::BitsAssembled { mask: 0x5590_0000 },
            WeaponSlotOp::SlotValid {
                slot: 0,
                valid: true
            },
            WeaponSlotOp::Normalize {
                card: 0x20,
                value: 0xfdd1_f020
            },
            WeaponSlotOp::Gate {
                call: slot_eval(0, 0x5590_0000, 0x20),
                code: 0
            },
            WeaponSlotOp::SelfFlagA {
                slot: 0,
                ecx: 4,
                tripped: true
            },
            WeaponSlotOp::SlotValid {
                slot: 1,
                valid: true
            },
            WeaponSlotOp::Normalize {
                card: 0x20,
                value: 0xfdd1_f020
            },
            WeaponSlotOp::Gate {
                call: slot_eval(1, 0x5590_0000, 0x20),
                code: 0
            },
            WeaponSlotOp::SelfFlagA {
                slot: 1,
                ecx: 2,
                tripped: false
            },
        ]
    );
    // 末次复查臂（场景 c）：站点=Final、EDX=逐槽归一化 OR 累积 n(0x20)。
    let (_, _, ops) = run_sel(&SelSpec::default(), &[0x98, 0x98, 0x98]);
    assert_eq!(
        ops.last(),
        Some(&WeaponSlotOp::Gate {
            call: WeaponGateCall {
                site: WeaponGateSite::Final,
                mask: 0x5590_0000,
                flags: 0xfdd1_f020,
            },
            code: 0x98
        })
    );
    // 场景 o：旗 A 基清→不调旗 A，直接旗 B（ECX=f4[1]=1 触发）。
    let (_, _, ops) = run_sel(
        &spec(|s| {
            s.tft = true;
            s.t158 = 2;
            s.fb_setting = true;
            s.f4 = [1, 1];
        }),
        &[0x72, 0],
    );
    assert_eq!(
        ops.last(),
        Some(&WeaponSlotOp::SelfFlagB {
            slot: 1,
            ecx: 1,
            tripped: true
        })
    );
    assert!(!ops
        .iter()
        .any(|op| matches!(op, WeaponSlotOp::SelfFlagA { .. })));
}

// ── 槽选择体四处接线（真门；oracle_r29 C 段 W1..W4、oracle_r30 J 段重导；任务档 V3）──

#[test]
fn r29_g6_selector_wiring_vectors() {
    // W1 位组装 ECX=目标对象、返值被捕获为门掩码（0x6f479482..0x6f47948b）：目标=
    // 非单位，小位串=`[+8]&8` 段 0x100000 | vt+0x114()=0x55d00106 | 24-25 段 0x1000000。
    // 槽0 卡 0x200→交值 0x7fe 段空→④臂 FUN_6f690dd0(0x55d00106, 0xfdd1f200)=0x66（旗位
    // 单例；oracle_r30 J 段 W1）；槽1 卡 2→门过→选中。
    let mut target = bits(0x1111_1111);
    target.vt_114 = 0x55d0_0106;
    let s = SelSpec {
        cards: [0x200, 2],
        target,
        ..SelSpec::default()
    };
    let r = weapon_slot_select(sel_inputs(&s));
    assert_eq!(r.outcome, selected(1));
    assert_eq!(
        r.ops,
        vec![
            WeaponSlotOp::BitsAssembled { mask: 0x55d0_0106 },
            WeaponSlotOp::SlotValid {
                slot: 0,
                valid: true
            },
            WeaponSlotOp::Normalize {
                card: 0x200,
                value: 0xfdd1_f200
            },
            WeaponSlotOp::Gate {
                call: slot_eval(0, 0x55d0_0106, 0x200),
                code: 0x66
            },
            WeaponSlotOp::SlotValid {
                slot: 1,
                valid: true
            },
            WeaponSlotOp::Normalize {
                card: 2,
                value: 0xfdd1_f002
            },
            WeaponSlotOp::Gate {
                call: slot_eval(1, 0x55d0_0106, 2),
                code: 0
            },
        ]
    );
    // W2 门 EDX=武器卡 [this+0x218+slot*4]（0x6f47953d）：目标单位默认位串+[0x24c]=6。
    // 槽0 卡 2→门过→旗 A(f4=4) 触发 0x36；槽1 卡 0x2000000→n 缺 bit24→24-25 空∧
    // 原始掩码 bit24 在→0x74（若槽1 误用槽0 的卡 2 则门码为 0）。
    let mut target = bits(UNIT_CLASS_TYPE_ID);
    target.word_24c = 6;
    let s = SelSpec {
        tft: true,
        t15c: 1,
        fa_setting: true,
        f4: [4, 0],
        cards: [2, 0x200_0000],
        target,
        ..SelSpec::default()
    };
    let r = weapon_slot_select(sel_inputs(&s));
    assert_eq!(r.outcome, failed(0x36, 2));
    let gates: Vec<_> = r
        .ops
        .iter()
        .filter_map(|op| match op {
            WeaponSlotOp::Gate { call, code } => Some((call.flags, *code)),
            _ => None,
        })
        .collect();
    assert_eq!(gates, vec![(2, 0), (0x200_0000, 0x74)]);
    // W3 归一化 ECX=武器卡、返值 OR 累积；复查门 EDX=累积（0x6f479529..0x6f479547、
    // 0x6f4795ee）：逐槽码 (0x74, 0x9c)、携带码 0x74；复查吃 n(0x2000000)|n(0x8000000)
    // =0xffd1f00e→0x72 覆写（用单卡复查只会得 0x74 或 0x9c）。
    let mut target = bits(0x1111_1111);
    target.vt_114 = 0x5530_0006;
    let s = SelSpec {
        cards: [0x200_0000, 0x800_0000],
        target,
        ..SelSpec::default()
    };
    let r = weapon_slot_select(sel_inputs(&s));
    assert_eq!(r.outcome, failed(0x72, 2));
    assert_eq!(
        r.ops,
        vec![
            WeaponSlotOp::BitsAssembled { mask: 0x5530_0006 },
            WeaponSlotOp::SlotValid {
                slot: 0,
                valid: true
            },
            WeaponSlotOp::Normalize {
                card: 0x200_0000,
                value: 0xfed1_f00e
            },
            WeaponSlotOp::Gate {
                call: slot_eval(0, 0x5530_0006, 0x200_0000),
                code: 0x74
            },
            WeaponSlotOp::SlotValid {
                slot: 1,
                valid: true
            },
            WeaponSlotOp::Normalize {
                card: 0x800_0000,
                value: 0xf9d1_f00e
            },
            WeaponSlotOp::Gate {
                call: slot_eval(1, 0x5530_0006, 0x800_0000),
                code: 0x9c
            },
            WeaponSlotOp::Gate {
                call: WeaponGateCall {
                    site: WeaponGateSite::Final,
                    mask: 0x5530_0006,
                    flags: 0xffd1_f00e,
                },
                code: 0x72
            },
        ]
    );
    // W4 双旗 ECX=[this+0xf4+slot*4]（0x6f47959f 无条件装入，两旗同源）：槽0 f4=4→
    // 旗 A 触发 0x36；槽1 f4=6→旗 A 不触发、旗 B 触发 0xbc（若两槽误用同一 ECX 则
    // 槽1 不会出现旗 B 行）。
    let mut target = bits(UNIT_CLASS_TYPE_ID);
    target.word_24c = 6;
    let s = SelSpec {
        tft: true,
        t15c: 1,
        t158: 1,
        fa_setting: true,
        fb_setting: true,
        f4: [4, 6],
        cards: [6, 6],
        target,
        ..SelSpec::default()
    };
    let r = weapon_slot_select(sel_inputs(&s));
    assert_eq!(r.outcome, failed(0xbc, 2));
    let flags: Vec<_> = r
        .ops
        .iter()
        .filter(|op| {
            matches!(
                op,
                WeaponSlotOp::SelfFlagA { .. } | WeaponSlotOp::SelfFlagB { .. }
            )
        })
        .collect();
    assert_eq!(
        flags,
        vec![
            &WeaponSlotOp::SelfFlagA {
                slot: 0,
                ecx: 4,
                tripped: true
            },
            &WeaponSlotOp::SelfFlagA {
                slot: 1,
                ecx: 6,
                tripped: false
            },
            &WeaponSlotOp::SelfFlagB {
                slot: 1,
                ecx: 6,
                tripped: true
            },
        ]
    );
}

// ── 脚本门码流 256 场景（LCG 种子 20261123；oracle D 段；任务档 V4）──
// 镜像生成器与 oracle `scripted_specs` 逐字段同抽取序（双旗 ECX=f4 单抽）。

const CARD_POOL: [u32; 7] = [1, 5, 0x40, 0x80, 0x100, 0x20, 0x81];
const CODE_POOL: [i32; 9] = [0, 0, 0, 0x98, 0x5c, 0x9c, 0x72, 0xcd, 0xdd];

fn random_sel_specs(count: usize, seed: u32) -> Vec<(SelSpec, Vec<i32>)> {
    let mut rng = Lcg(seed);
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let b19 = rng.r(2);
        let b20 = rng.r(2);
        let c224 = rng.r(3) as i32 - 1;
        let c228 = rng.r(2) as i32;
        let c22c = rng.r(2) as i32;
        let cards = [CARD_POOL[rng.r(7) as usize], CARD_POOL[rng.r(7) as usize]];
        let wtypes = [rng.r(10) as i32, rng.r(10) as i32];
        let r47bfc0 = [rng.r(2) as i32, rng.r(2) as i32];
        let r39c990 = [rng.r(2) as i32, rng.r(2) as i32];
        let walker = rng.r(2) != 0;
        let tft = rng.r(4) != 0;
        let target = AttackBitsInputs {
            obj_type_id: if rng.r(4) != 0 {
                UNIT_CLASS_TYPE_ID
            } else {
                0x1111_1111
            },
            ..bits(UNIT_CLASS_TYPE_ID)
        };
        let t15c = rng.r(4) as i32 - 1;
        let t158 = rng.r(4) as i32 - 1;
        let fa_setting = rng.r(4) != 0;
        let f4 = [1 + rng.r(7), 1 + rng.r(7)];
        let fb_setting = rng.r(4) != 0;
        let codes: Vec<i32> = (0..3).map(|_| CODE_POOL[rng.r(9) as usize]).collect();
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
                target,
                t15c,
                t158,
                f4,
                fa_setting,
                fb_setting,
            },
            codes,
        ));
    }
    out
}

/// 选择体产出的规范字序列：[ret, out] 逐事件 [tag, …]——位组装 0、槽有效 1、
/// 归一化 2、门 3、旗 A 4、旗 B 5（与 oracle `select_words` 同构）。
fn select_words(report: &WeaponSlotSelectReport) -> Vec<u32> {
    let (ret, out) = match report.outcome {
        WeaponSlotSelectOutcome::Selected { slot } => (0u32, slot),
        WeaponSlotSelectOutcome::Failed { code, .. } => (code as u32, u32::MAX),
    };
    let mut ws = vec![ret, out];
    for op in &report.ops {
        match *op {
            WeaponSlotOp::BitsAssembled { mask } => ws.extend([0, mask]),
            WeaponSlotOp::SlotValid { slot, valid } => ws.extend([1, slot, valid as u32]),
            WeaponSlotOp::Normalize { card, value } => ws.extend([2, card, value]),
            WeaponSlotOp::Gate { call, code } => ws.extend([3, call.mask, call.flags, code as u32]),
            WeaponSlotOp::SelfFlagA { slot, ecx, tripped } => {
                ws.extend([4, slot, ecx, tripped as u32])
            }
            WeaponSlotOp::SelfFlagB { slot, ecx, tripped } => {
                ws.extend([5, slot, ecx, tripped as u32])
            }
        }
    }
    ws
}

/// oracle D 段输出直录：(返回码, `*param_2`, 门调用数, 评估槽数)×256。
const SCRIPTED256: [(u32, u32, usize, i32); 256] = [
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000000, 0x00000000, 1, 1),
    (0x000000bc, 0xffffffff, 1, 1),
    (0x00000000, 0x00000000, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000cd, 0xffffffff, 1, 1),
    (0x0000005c, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000072, 0xffffffff, 1, 1),
    (0x00000098, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000cd, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000098, 0xffffffff, 1, 1),
    (0x0000009c, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000072, 0xffffffff, 1, 1),
    (0x000000bc, 0xffffffff, 1, 1),
    (0x000000cd, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 1, 1),
    (0x00000000, 0x00000000, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000000, 0x00000000, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000000, 0x00000000, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000098, 0xffffffff, 1, 1),
    (0x00000000, 0x00000001, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 1, 1),
    (0x0000005c, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000000, 0x00000000, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x0000009c, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000000, 0x00000000, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x0000005c, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000072, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000000, 0x00000000, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x0000005c, 0xffffffff, 1, 1),
    (0x00000072, 0xffffffff, 1, 1),
    (0x000000cd, 0xffffffff, 1, 1),
    (0x000000bc, 0xffffffff, 1, 1),
    (0x0000005c, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000098, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000098, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000000, 0x00000000, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x0000005c, 0xffffffff, 1, 1),
    (0x00000000, 0x00000000, 1, 1),
    (0x000000bc, 0xffffffff, 1, 1),
    (0x00000000, 0x00000000, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000072, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 1, 1),
    (0x0000005c, 0xffffffff, 1, 1),
    (0x00000000, 0x00000000, 1, 1),
    (0x0000005c, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000000, 0x00000000, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000cd, 0xffffffff, 1, 1),
    (0x00000000, 0x00000001, 1, 1),
    (0x000000cd, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x0000009c, 0xffffffff, 1, 1),
    (0x00000000, 0x00000000, 1, 1),
    (0x00000072, 0xffffffff, 1, 1),
    (0x0000009c, 0xffffffff, 1, 1),
    (0x000000cd, 0xffffffff, 1, 1),
    (0x00000000, 0x00000000, 1, 1),
    (0x00000098, 0xffffffff, 1, 1),
    (0x0000005c, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000000, 0x00000000, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x0000005c, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000072, 0xffffffff, 1, 1),
    (0x00000000, 0x00000000, 1, 1),
    (0x000000dd, 0xffffffff, 1, 1),
    (0x000000cd, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000098, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x0000009c, 0xffffffff, 1, 1),
    (0x0000005c, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x0000009c, 0xffffffff, 1, 1),
    (0x00000098, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000098, 0xffffffff, 1, 1),
    (0x00000000, 0x00000000, 1, 1),
    (0x000000cd, 0xffffffff, 1, 1),
    (0x00000000, 0x00000000, 1, 1),
    (0x0000009c, 0xffffffff, 1, 1),
    (0x0000009c, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000000, 0x00000000, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000cd, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x0000005c, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x0000009c, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x0000005c, 0xffffffff, 1, 1),
    (0x000000bc, 0xffffffff, 1, 1),
    (0x00000000, 0x00000000, 1, 1),
    (0x0000009c, 0xffffffff, 1, 1),
    (0x000000cd, 0xffffffff, 1, 1),
    (0x0000005c, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x0000005c, 0xffffffff, 1, 1),
    (0x000000cd, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000000, 0x00000000, 1, 1),
    (0x000000dd, 0xffffffff, 1, 1),
    (0x00000072, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x0000005c, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000000, 0x00000000, 1, 1),
    (0x0000005c, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000072, 0xffffffff, 1, 1),
    (0x000000cd, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000cd, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000cd, 0xffffffff, 1, 1),
    (0x00000098, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x0000009c, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000072, 0xffffffff, 1, 1),
    (0x00000072, 0xffffffff, 1, 1),
    (0x0000009c, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000000, 0x00000000, 1, 1),
    (0x0000005c, 0xffffffff, 1, 1),
    (0x00000000, 0x00000000, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x0000005c, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000cd, 0xffffffff, 1, 1),
    (0x00000000, 0x00000001, 1, 1),
    (0x000000cd, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 1, 1),
    (0x00000072, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000072, 0xffffffff, 1, 1),
    (0x00000000, 0x00000001, 1, 1),
    (0x000000dd, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000cd, 0xffffffff, 1, 1),
    (0x000000cd, 0xffffffff, 1, 1),
    (0x00000000, 0x00000000, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000000, 0x00000000, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000000, 0x00000000, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000cd, 0xffffffff, 1, 1),
    (0x00000000, 0x00000001, 1, 1),
    (0x0000009c, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000072, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000072, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000000, 0x00000001, 1, 1),
    (0x000000cd, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000000, 0x00000000, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000000, 0x00000000, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000072, 0xffffffff, 1, 1),
    (0x0000005c, 0xffffffff, 1, 1),
    (0x0000009c, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x0000005c, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000000, 0x00000000, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000000, 0x00000000, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x00000000, 0x00000000, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000bc, 0xffffffff, 1, 1),
    (0x0000009c, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000cd, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000cd, 0xffffffff, 1, 1),
    (0x00000098, 0xffffffff, 1, 1),
    (0x00000000, 0x00000000, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000cd, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000cd, 0xffffffff, 1, 1),
    (0x00000098, 0xffffffff, 1, 1),
    (0x0000005c, 0xffffffff, 1, 1),
    (0x000000dd, 0xffffffff, 0, 0),
    (0x000000cd, 0xffffffff, 1, 1),
    (0x00000098, 0xffffffff, 1, 1),
    (0x0000009c, 0xffffffff, 1, 1),
];

#[test]
fn r29_g6_scripted_random_cross_check() {
    let specs = random_sel_specs(SCRIPTED256.len(), 20_261_123);
    let mut h = Fnv::new();
    for (i, ((spec, codes), want)) in specs.iter().zip(SCRIPTED256.iter()).enumerate() {
        let mut queue = codes.clone();
        let report = weapon_slot_select_with(sel_inputs(spec), |_: WeaponGateCall| queue.remove(0));
        let gates = report
            .ops
            .iter()
            .filter(|op| matches!(op, WeaponSlotOp::Gate { .. }))
            .count();
        let evaluated = report
            .ops
            .iter()
            .filter(|op| matches!(op, WeaponSlotOp::Normalize { .. }))
            .count() as i32;
        let got = match report.outcome {
            WeaponSlotSelectOutcome::Selected { slot } => (0, slot, gates, evaluated),
            WeaponSlotSelectOutcome::Failed { code, .. } => {
                (code as u32, u32::MAX, gates, evaluated)
            }
        };
        assert_eq!(got, *want, "case #{i}");
        for w in select_words(&report) {
            h.word(w);
        }
    }
    // 全轨迹（ret/out+逐 journal 事件）FNV。
    assert_eq!(h.0, 0xb22a_5436);
}

// ── 真门随机对拍（选择体×门体一体；LCG 种子 20261124；oracle_r30 E 段；任务档 V5）──
// 镜像生成器与 oracle `real_specs` 逐字段同抽取序；位组装/旗清 bit0（LCG 奇偶交替伪影）。

#[test]
fn r29_g6_real_gate_cross_check() {
    const CARD_POOL2: [u32; 14] = [
        1, 5, 0x40, 0x80, 0x100, 0x20, 0x2, 0x6, 0x100_000, 0x200_0000, 0x400_000, 0x800_000, 0x81,
        0x3,
    ];
    const LETTER_POOL: [u8; 4] = [b'A', b'Z', b'[', b'0'];
    let mut rng = Lcg(20_261_124);
    let mut h = Fnv::new();
    let mut hist = std::collections::BTreeMap::new();
    for _ in 0..4096 {
        let b19 = rng.r(2);
        let b20 = rng.r(2);
        let c224 = rng.r(3) as i32 - 1;
        let c228 = rng.r(2) as i32;
        let c22c = rng.r(2) as i32;
        let cards = [
            CARD_POOL2[rng.r(14) as usize],
            CARD_POOL2[rng.r(14) as usize],
        ];
        let wtypes = [rng.r(10) as i32, rng.r(10) as i32];
        let r47bfc0 = [rng.r(2) as i32, rng.r(2) as i32];
        let r39c990 = [rng.r(2) as i32, rng.r(2) as i32];
        let walker = rng.r(2) != 0;
        let tft = rng.r(4) != 0;
        let obj_type_id = if rng.r(4) != 0 {
            UNIT_CLASS_TYPE_ID
        } else {
            0x1111_1111
        };
        let t15c = rng.r(4) as i32 - 1;
        let t158 = rng.r(4) as i32 - 1;
        let fa_setting = rng.r(4) != 0;
        let f4 = [1 + rng.r(7), 1 + rng.r(7)];
        let fb_setting = rng.r(4) != 0;
        let byte_08 = (rng.r(2) * 8) as u8;
        let class_bits_248 = rng.r(256);
        let word_24c = rng.next() & 0x07ff_fffe;
        let flags_5c = rng.r(2) * 0x100;
        let first_letter_33 = LETTER_POOL[rng.r(4) as usize];
        let vt_114 = rng.next() & 0x03ff_fffe;
        let vt_13c = (rng.r(2) * 7) as i32;
        let spec = SelSpec {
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
            target: AttackBitsInputs {
                obj_type_id,
                byte_08,
                class_bits_248,
                word_24c,
                flags_5c,
                first_letter_33,
                vt_114,
                vt_13c,
            },
            t15c,
            t158,
            f4,
            fa_setting,
            fb_setting,
        };
        let report = weapon_slot_select(sel_inputs(&spec));
        let key = match report.outcome {
            WeaponSlotSelectOutcome::Selected { slot } => (0u32, slot),
            WeaponSlotSelectOutcome::Failed { code, .. } => (code as u32, u32::MAX),
        };
        *hist.entry(key).or_insert(0u32) += 1;
        for w in select_words(&report) {
            h.word(w);
        }
    }
    // 产出直方图 (ret,out)→场景数。
    assert_eq!(
        hist.into_iter().collect::<Vec<_>>(),
        vec![
            ((0, 0), 158),
            ((0, 1), 195),
            ((0x5e, u32::MAX), 94),
            ((0x63, u32::MAX), 152),
            ((0x65, u32::MAX), 159),
            ((0x72, u32::MAX), 55),
            ((0x8c, u32::MAX), 203),
            ((0x8d, u32::MAX), 199),
            ((0x8e, u32::MAX), 57),
            ((0x8f, u32::MAX), 17),
            ((0x90, u32::MAX), 6),
            ((0x91, u32::MAX), 6),
            ((0x92, u32::MAX), 4),
            ((0x93, u32::MAX), 1),
            ((0x96, u32::MAX), 284),
            ((0x98, u32::MAX), 445),
            ((0x9c, u32::MAX), 92),
            ((0xbc, u32::MAX), 47),
            ((0xdd, u32::MAX), 1922),
        ]
    );
    // 全轨迹 FNV（ret/out+逐 journal 事件）。
    assert_eq!(h.0, 0xe9fe_34d5);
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

/// 装配固定输入：target=0x3333、local_48=0x4444、param_1=0x1234、记录条目=
/// 0x5a5a（idx_50=0）、vec=(1.0f,2.0f,3.0f)、owner 槽=0x555、owner 回退面真算
/// =0x777、DAT_6fbb81d4=0（R31：3fa750/038ae0/88b0/66edb0 真算面）。
fn asm_inputs() -> EffectAssemblyInputs {
    EffectAssemblyInputs {
        ability_flag_0x200: false,
        target: 0x3333,
        vec_init: [0x3f80_0000, 0x4000_0000, 0x4040_0000],
        ability_records: AbilityRecordFace {
            idx_50: 0,
            cache_54: 1,
            lazy_table: 0,
            t_2c: 1,
            t_50: 4,
            entries: [0x5a5a, 0, 0, 0],
        },
        local_48: 0x4444,
        param_1_value: 0x1234,
        b_prime_source_67ef60: [0x4130_0000, 0x41b0_0000],
        tail: EffectTailInputs {
            ability_owner_30: 0x555,
            fallback_038ae0: OwnerFallback038ae0 {
                handle_c: 0,
                check_10: 0x1234,
                resolve: HandleResolveFace {
                    bound_1c: 1,
                    main_slots: {
                        let mut a = [HandleSlot::default(); 4];
                        a[0] = HandleSlot {
                            tag: 0xffff_fffe,
                            obj_18: 0x1234,
                            obj: 0x2b00_0000,
                        };
                        a
                    },
                    ..HandleResolveFace::default()
                },
                resolved: Some(OwnerFallbackObjFace {
                    type_c: 0x2b61_676c,
                    field_30: 0x2b10_0000,
                    f30_20: 0,
                    f30_54: 0x777,
                }),
            },
            missile_art: MissileArtFace::default(),
            // 四虚槽真算面（R33 增补六 C1/C2）：attacktype 带 [0x11,·]+idx 0→r1=0x11；
            // 三表各 count=1/首元 {0x22, 0x2c4, 0x2c8}→r2/A1/B1（发布体
            // param_5/4/3——与 W_PUBLISH 四字对位）。
            slots: TailVtSlotsFace {
                weapon_idx_2b8: 0,
                attacktype_band_e8: [0x11, 0],
                owner_field_30: 0x585,
                homing: PlayDataMissileFace {
                    entry: 1,
                    count: 1,
                    array: [0x22, 0, 0, 0],
                },
                arc: PlayDataMissileFace {
                    entry: 1,
                    count: 1,
                    array: [0x2c4, 0, 0, 0],
                },
                speed: PlayDataMissileFace {
                    entry: 1,
                    count: 1,
                    array: [0x2c8, 0, 0, 0],
                },
                dat_6fbe617c: 0,
            },
            owner_face: Some(EffectPublishOwner {
                pos_vt1c_out: 0x3fc0_0000,
                coords: PublishCoordsInputs {
                    r_6f4df530: [0x3f80_0000, 0x4000_0000, 0x4040_0000],
                    attach_6f669be0: [0; 3],
                    ..PublishCoordsInputs::default()
                },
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
/// 基体 B′ 域写（FUN_6f3f6a00——R31 转录；坐标=11.0f/22.0f+param_1 现值）。
const W_BASE_BP: [(u32, u32); 5] = [
    (0x6c, 0),
    (0x7c, 0x5a5a),
    (0x70, 0x4130_0000),
    (0x74, 0x41b0_0000),
    (0x78, 0x1234),
];
/// 发布体 21 写（FUN_6f3ff2e0；尾调用形 owner=0x555 兼 param_2；param_3..6=
/// 四虚槽真算 {B1=0x2c8, A1=0x2c4, r2=0x22, r1=0x11}——R33 增补六 C2 对位）。
const W_PUBLISH: [(u32, u32); 21] = [
    (0x38, 0x555),
    (0x4c, 0x2c8),
    (0x50, 0x2c4),
    (0x64, 0x22),
    (0x54, 0x11),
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
/// 公共尾四虚槽+发布体调用序（无缩放位；vt+0x2d0/0x2cc/0x2c4/0x2c8 返值=固定输入
/// 回显——r1=vt+0x2cc 的栈参）。
fn tail_calls_src(src: u32) -> Vec<EffectAssemblyCall> {
    let mut v = tail_calls();
    v[4] = EffectAssemblyCall::PublishStringAssign { source: src };
    v
}

fn tail_calls() -> Vec<EffectAssemblyCall> {
    vec![
        EffectAssemblyCall::TailVt2d0 { out: 0x11 },
        EffectAssemblyCall::TailVt2cc {
            arg: 0x11,
            out: 0x22,
        },
        EffectAssemblyCall::TailVt2c4 { out: 0x2c4 },
        EffectAssemblyCall::TailVt2c8 { out: 0x2c8 },
        EffectAssemblyCall::PublishStringAssign { source: 0x4444 },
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
    let mut calls6 = vec![EffectAssemblyCall::RecordEntry3fa750 {
        idx: 0,
        entry: 0x5a5a,
    }];
    calls6.extend(tail_calls());
    assert_eq!(r6.calls, calls6);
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
        EffectAssemblyCall::RecordEntry3fa750 {
            idx: 0,
            entry: 0x5a5a,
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
    // 0x200 位置位→基体 B′ FUN_6f3f6a00（R31 转录）：[0x6c]=0、[0x7c]=条目、
    // [0x70/74]=FUN_6f67ef60()+0x38/+0x40 两坐标、[0x78]=param_1 现值→尾→发布。
    let mut flagged = asm_inputs();
    flagged.ability_flag_0x200 = true;
    let r3f = assemble_effect(3, &flagged);
    assert_eq!(r3f.path, EffectAssemblyPath::Case3BaseBPrime6a00);
    assert_eq!(r3f.unsupported, None);
    let mut want3f = w(&W_BASE_BP);
    want3f.extend(w(&W_PUBLISH));
    assert_eq!(r3f.writes, want3f);
    let mut calls3f = vec![EffectAssemblyCall::RecordEntry3fa750 {
        idx: 0,
        entry: 0x5a5a,
    }];
    calls3f.extend(tail_calls());
    assert_eq!(r3f.calls, calls3f);
    assert_eq!(
        r3f.owner,
        Some(EffectTailResult {
            owner: 0x555,
            owner_via: EffectOwnerVia::AbilitySlot30,
        })
    );
    let r8f = assemble_effect(8, &flagged);
    assert_eq!(r8f.path, EffectAssemblyPath::Case8Prefix6720BaseBPrime6a00);
    assert_eq!(r8f.unsupported, None);
    let mut want8f = w(&[(0x94, 0), (0x98, 0), (0x9c, 0)]);
    want8f.extend(w(&W_BASE_BP));
    want8f.extend(w(&W_PUBLISH));
    assert_eq!(r8f.writes, want8f, "三零元已写+B′ 全链");
    assert_eq!(r8f.calls, calls3f);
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
    // 发布体 param_3..6=四虚槽真算 {B1,A1,r2,r1}（R33 增补六 C2 对位）：直落
    // [0x4c]/[0x50]/[0x64]/[0x54]。
    assert_eq!(
        (
            out.last_write(0x4c),
            out.last_write(0x50),
            out.last_write(0x64),
            out.last_write(0x54),
        ),
        (Some(0x2c8), Some(0x2c4), Some(0x22), Some(0x11))
    );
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
    // p2==0 → FUN_6f3f88b0(能力,0)（R31 转录）→EBX=串句柄（面空=0）→四虚槽+
    // 发布（EDX=0）。不终止。
    let mut out = EffectObjectAssembly::default();
    let (res, stopped) = effect_tail(0, 0x999, &t, &mut out);
    assert_eq!(stopped, None);
    assert_eq!(res.owner, 0x999);
    let mut calls88b0 = vec![EffectAssemblyCall::TailF3f88b0 { art: 0 }];
    calls88b0.extend(tail_calls_src(0));
    assert_eq!(out.calls, calls88b0);
    assert_eq!(out.last_write(0x38), Some(0x999), "发布体 param_2=owner");
    assert_eq!(out.last_write(0x0c), Some(0x3fc0_0000));
    assert_eq!(out.last_write(0x28), Some(9));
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
    // 装配入口：local_48=0 → 基体域写保留、公共尾走 88b0 默认串臂（面空=0）。
    let mut i = asm_inputs();
    i.local_48 = 0;
    let r = assemble_effect(2, &i);
    let mut want = w(&W_BASE_A);
    want.extend(w(&W_PUBLISH));
    assert_eq!(r.writes, want);
    let mut calls = vec![EffectAssemblyCall::TailF3f88b0 { art: 0 }];
    calls.extend(tail_calls_src(0));
    assert_eq!(r.calls, calls);
    assert_eq!(r.unsupported, None);
    let r3 = assemble_effect(3, &i);
    let mut want3 = w(&W_BASE_B);
    want3.extend(w(&W_PUBLISH));
    assert_eq!(r3.writes, want3);
    let mut calls3 = vec![
        EffectAssemblyCall::TargetVtB8,
        EffectAssemblyCall::VecInit {
            vec: [0x3f80_0000, 0x4000_0000, 0x4040_0000],
        },
        EffectAssemblyCall::RecordEntry3fa750 {
            idx: 0,
            entry: 0x5a5a,
        },
        EffectAssemblyCall::TailF3f88b0 { art: 0 },
    ];
    calls3.extend(tail_calls_src(0));
    assert_eq!(r3.calls, calls3);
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
    // 换串→vt+b8→vt+1c→66edb0→vt+ec。坐标=R31 真算（基准 [1,2,3]+附件 [0,0,0]）。
    let owner_face = EffectPublishOwner {
        pos_vt1c_out: 0x40f0_0000,
        coords: PublishCoordsInputs {
            r_6f4df530: [0x3f80_0000, 0x4000_0000, 0x4040_0000],
            attach_6f669be0: [0; 3],
            ..PublishCoordsInputs::default()
        },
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
        (0x00, 0x3f80_0000),
        (0x04, 0x4000_0000),
        (0x08, 0x4040_0000),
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
            (0x00, 0x3f80_0000),
            (0x04, 0x4000_0000),
            (0x08, 0x4040_0000),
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
    let fb = &asm_inputs().tail.fallback_038ae0; // 真算面 → 0x777
                                                 // `[owner+0x1e8]==0`：选择体不被调用（select 闭包未被取用）。
    let r = attack_due_launch(0x555, fb, 0, || -> WeaponSlotSelectReport {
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
    let r = attack_due_launch(0x555, fb, 1, || run_sel_report(&spec, &[0]));
    assert_eq!(
        r.outcome,
        DueLaunchOutcome::Launch { slot: 1 },
        "选择体返回码被丢弃，只读槽出参"
    );
    assert!(r.select.is_some());
    // 未选中：出参 0xffffffff（无符号不 <3）→不发射。
    let r = attack_due_launch(0x555, fb, 1, || {
        run_sel_report(&SelSpec::default(), &[0x98, 0x98, 0x98])
    });
    assert_eq!(r.outcome, DueLaunchOutcome::NoLaunch);
    // owner 槽 0 → 回退 FUN_6f038ae0（R31 真算）；门值负数亦≠0（有符号比较）。
    let spec0 = SelSpec::default();
    let r = attack_due_launch(0, fb, -1, || run_sel_report(&spec0, &[0]));
    assert_eq!(r.owner, 0x777);
    assert_eq!(r.outcome, DueLaunchOutcome::Launch { slot: 0 });
}

/// 跑选择体（门码流脚本化），只取报告。
fn run_sel_report(s: &SelSpec, codes: &[i32]) -> WeaponSlotSelectReport {
    let mut queue = codes.to_vec();
    weapon_slot_select_with(sel_inputs(s), |_: WeaponGateCall| queue.remove(0))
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
    let report = run(&mut i, &cycle, Some(&mut t), &mut std::iter::repeat(0));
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
    // 缺省面（local_48=0）：88b0 臂 R31 真算走通（面空→EDX=0）——前缀+基体+
    // 发布全链（owner 空：fallback 真算 0）。
    for (wtype, path, writes) in [
        (2, EffectAssemblyPath::Case2BaseA, 25),
        (5, EffectAssemblyPath::Case5Thunk8790, 25),
        (6, EffectAssemblyPath::Case6Prefix86f0, 29),
        (7, EffectAssemblyPath::Case7Prefix8740, 29),
        (3, EffectAssemblyPath::Case3BaseB, 26),
        (8, EffectAssemblyPath::Case8Prefix6750, 29),
    ] {
        let w = weapon(wtype);
        let mut t = target_face(30.0);
        let report = run(
            &mut inputs(&w),
            &cycle,
            Some(&mut t),
            &mut std::iter::repeat(0),
        );
        let mut want = prefix();
        want.extend([
            AttackChainOp::WeaponSwitch { wtype },
            AttackChainOp::EffectAssembled {
                path,
                writes,
                unsupported: None,
            },
            AttackChainOp::EffectDispatched {
                wtype,
                slot: effect_case_slot(wtype).unwrap(),
                handled: false,
            },
        ]);
        assert_eq!(report.ops, want, "wtype={wtype}");
    }
    // 0x200 位置位：基体 B′ 全链（R31 转录——同走发布）。
    for (wtype, path, writes) in [
        (3, EffectAssemblyPath::Case3BaseBPrime6a00, 26),
        (8, EffectAssemblyPath::Case8Prefix6720BaseBPrime6a00, 29),
    ] {
        let w = weapon(wtype);
        let mut i = inputs(&w);
        i.ability_flag_0x200 = true;
        i.effect.ability_flag_0x200 = true;
        let mut t = target_face(30.0);
        let report = run(&mut i, &cycle, Some(&mut t), &mut std::iter::repeat(0));
        let mut want = prefix();
        want.extend([
            AttackChainOp::WeaponSwitch { wtype },
            AttackChainOp::EffectAssembled {
                path,
                writes,
                unsupported: None,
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

// ── R31：效果装配族五体转录（e0257k #4..#8+e0211r #8+e0250-d1 dump）──
// 预期值全部由解释器 oracle 直算（.local/r31-attack-assembly-20261125/gen_r31.txt
// ——B1..B5/C/D 段），不手算。

/// B1：FUN_6f3f88b0 默认弹道艺术串（主/回退×count/idx 六向量）。
#[test]
fn r31_b1_missile_art_6f3f88b0() {
    let mk = |primary: bool, count: u32, arts: [u32; 4]| MissileArtFace {
        t_6f3fac30: if primary { 0x2800_0000 } else { 0 },
        t_6f322c30: 0x2900_0000,
        primary: MissileArtTable {
            count_ec: if primary { count } else { 0 },
            arts: if primary { arts } else { [0; 4] },
        },
        fallback: MissileArtTable {
            count_ec: if primary { 0 } else { count },
            arts: if primary { [0; 4] } else { arts },
        },
    };
    // 主路 idx=5 count=3 → min(5,2)=2 → arts[2]。
    assert_eq!(
        missile_art_6f3f88b0(&mk(true, 3, [0x1111, 0x2222, 0x3333, 0]), 5),
        0x3333
    );
    assert_eq!(
        missile_art_6f3f88b0(&mk(true, 2, [0x91, 0x92, 0, 0]), 0),
        0x91
    );
    assert_eq!(
        missile_art_6f3f88b0(&mk(true, 0, [7, 7, 7, 7]), 0),
        0,
        "count=0"
    );
    // 回退路（主路返 0）：idx 夹取。
    assert_eq!(
        missile_art_6f3f88b0(&mk(false, 2, [0xa1, 0xa2, 0, 0]), 7),
        0xa2
    );
    assert_eq!(
        missile_art_6f3f88b0(&mk(false, 1, [0xb1, 0, 0, 0]), 0),
        0xb1
    );
    assert_eq!(
        missile_art_6f3f88b0(&MissileArtFace::default(), 3),
        0,
        "两路皆空"
    );
}

/// B2：FUN_6f3fa750 记录表取条目（门序六向量：惰建/缓存/负界/上界/表门/表空）。
#[test]
fn r31_b2_record_entry_3fa750() {
    let face = |cache: u32, lazy: u32, t_2c: u32| AbilityRecordFace {
        idx_50: 0,
        cache_54: cache,
        lazy_table: lazy,
        t_2c,
        t_50: 4,
        entries: [0x1111_1111, 0x2222_2222, 0, 0],
    };
    // 命中 idx=1（cache=0→惰建行+条目行）。
    let (e, c) = record_entry_3fa750(&AbilityRecordFace {
        idx_50: 1,
        ..face(0, 0x2700_0000, 1)
    });
    assert_eq!(e, 0x2222_2222);
    assert_eq!(
        c,
        vec![
            EffectAssemblyCall::LazyTable6f68edf0 { out: 0x2700_0000 },
            EffectAssemblyCall::RecordEntry3fa750 {
                idx: 1,
                entry: 0x2222_2222
            },
        ]
    );
    // 命中 idx=0（缓存直取：仅条目行）。
    let (e, c) = record_entry_3fa750(&face(0x2700_0000, 0, 1));
    assert_eq!(e, 0x1111_1111);
    assert_eq!(
        c,
        vec![EffectAssemblyCall::RecordEntry3fa750 {
            idx: 0,
            entry: 0x1111_1111
        }]
    );
    let mut bad_idx = face(0x2700_0000, 0, 1);
    bad_idx.idx_50 = 0xffff_ff9c;
    let mut bad_bound = face(0x2700_0000, 0, 1);
    bad_bound.idx_50 = 4;
    for (name, f) in [
        ("idx<0（有符号）", bad_idx),
        ("idx>=t_50（无符号）", bad_bound),
        ("t_2c=0", face(0x2700_0000, 0, 0)),
        ("表空（惰建 0）", face(0, 0, 1)),
    ] {
        let (e, c) = record_entry_3fa750(&f);
        assert_eq!(e, 0, "{name}");
        let expect_lazy = name == "表空（惰建 0）";
        assert_eq!(
            c.len(),
            if expect_lazy { 1 } else { 0 },
            "{name}——惰建行仅在 cache==0"
        );
    }
}

/// B3：FUN_6f037350 句柄解析（主/副×界/tag/校验六向量）。
#[test]
fn r31_b3_resolve_6f037350() {
    fn one_slot(s: Option<(u32, u32, u32)>) -> [HandleSlot; 4] {
        let mut a = [HandleSlot::default(); 4];
        if let Some((tag, o18, obj)) = s {
            a[0] = HandleSlot {
                tag,
                obj_18: o18,
                obj,
            };
        }
        a
    }
    let face = |main: Option<(u32, u32, u32)>, alt: Option<(u32, u32, u32)>| HandleResolveFace {
        bound_1c: if main.is_some() { 1 } else { 0 },
        main_slots: one_slot(main),
        bound_3c: if alt.is_some() { 1 } else { 0 },
        alt_slots: one_slot(alt),
    };
    let obj = 0x2b00_0000;
    let good = (0xffff_fffe, 0x1234, obj);
    assert_eq!(
        resolve_6f037350(&face(Some(good), None), 0, 0x1234),
        obj,
        "主表命中"
    );
    assert_eq!(
        resolve_6f037350(&face(Some(good), None), 1, 0x1234),
        0,
        "主表界外"
    );
    assert_eq!(
        resolve_6f037350(&face(Some((0xffff_fffd, 0x1234, obj)), None), 0, 0x1234),
        0,
        "tag≠-2"
    );
    assert_eq!(
        resolve_6f037350(&face(Some(good), None), 0, 0x9999),
        0,
        "校验不符"
    );
    assert_eq!(
        resolve_6f037350(
            &face(None, Some((0xffff_fffe, 0x77, obj))),
            0x8000_0000,
            0x77
        ),
        obj,
        "副表命中（bit31 置+0x7fffffff 索引）"
    );
    assert_eq!(
        resolve_6f037350(
            &face(None, Some((0xffff_fffe, 0x77, obj))),
            0x8000_0001,
            0x77
        ),
        0,
        "副表界外"
    );
}

/// B4：FUN_6f038ae0 owner 回退原语（五臂；未防护读按登记判读以返 0 承载）。
#[test]
fn r31_b4_owner_fallback_038ae0() {
    let mut f = OwnerFallback038ae0 {
        handle_c: 0,
        check_10: 0x1234,
        resolve: HandleResolveFace {
            bound_1c: 1,
            main_slots: {
                let mut a = [HandleSlot::default(); 4];
                a[0] = HandleSlot {
                    tag: 0xffff_fffe,
                    obj_18: 0x1234,
                    obj: 0x2b00_0000,
                };
                a
            },
            ..HandleResolveFace::default()
        },
        resolved: Some(OwnerFallbackObjFace {
            type_c: 0x2b61_676c,
            field_30: 0x2b10_0000,
            f30_20: 0,
            f30_54: 0x777,
        }),
    };
    assert_eq!(owner_fallback_038ae0(&f), 0x777, "命中→[+0x54]");
    let mut alt = f;
    alt.handle_c = 0x8000_0000;
    alt.check_10 = 0x999;
    alt.resolve.bound_1c = 0;
    alt.resolve.bound_3c = 1;
    alt.resolve.main_slots = [HandleSlot::default(); 4];
    alt.resolve.alt_slots = {
        let mut a = [HandleSlot::default(); 4];
        a[0] = HandleSlot {
            tag: 0xffff_fffe,
            obj_18: 0x999,
            obj: 0x2b00_0000,
        };
        a
    };
    alt.resolved.as_mut().unwrap().f30_54 = 0x778;
    assert_eq!(owner_fallback_038ae0(&alt), 0x778, "副表命中");
    let mut bad_type = f;
    bad_type.resolved.as_mut().unwrap().type_c = 0x1111_1111;
    assert_eq!(owner_fallback_038ae0(&bad_type), 0, "类型≠lga+");
    let mut gate20 = f;
    gate20.resolved.as_mut().unwrap().f30_20 = 5;
    assert_eq!(owner_fallback_038ae0(&gate20), 0, "[+0x20]≠0");
    let mut null30 = f;
    null30.resolved.as_mut().unwrap().field_30 = 0;
    assert_eq!(owner_fallback_038ae0(&null30), 0, "[obj+0x30]=0");
    let mut none = f;
    none.resolved = None;
    assert_eq!(owner_fallback_038ae0(&none), 0, "无命中槽");
}

/// B5：FUN_6f66edb0 坐标合成（软浮点加真算两条向量——oracle 逐位直出）。
#[test]
fn r31_b5_coords_66edb0() {
    let b = |f: f32| f.to_bits();
    let v1 = coords_66edb0(&PublishCoordsInputs {
        r_6f4df530: [b(100.0), b(20.0), b(3.0)],
        attach_6f669be0: [b(0.5), b(0.25), b(-1.0)],
        ..PublishCoordsInputs::default()
    });
    assert_eq!(v1, [b(100.5), b(20.25), b(2.0)], "v1 常规量级");
    let v2 = coords_66edb0(&PublishCoordsInputs {
        base_6f66ed10: [1, 2, 3],
        h_vt1c: 0x999,
        t_6f8826f0: [4, 5, 6],
        r_6f4df530: [b(-0.5), b(1048576.0), b(1e-30)],
        attach_6f669be0: [b(0.5), b(1.0), b(1e30)],
        dat_6fbb81d4: b(2.0),
        dat_6fbb81d8: b(3.0),
    });
    // oracle v2 = [0x0, 0x49800008, 0x7149f2ca]（−0.5+0.5 冲零、大值末位截断、
    // 次正规+巨值对阶吞并——软浮点截断族特征）。
    assert_eq!(v2, [0x0, 0x4980_0008, 0x7149_f2ca], "v2 极端量级");
}

/// C+D：B′ 全链与公共尾 p2==0 臂（oracle：6a00 域写/惰建/发布 owner·EDX）。
#[test]
fn r31_cd_base_b_prime_and_tail() {
    // C：基体 B′ 全链（g7 的 case3 flagged 形=oracle C 段同面）——惰建行、
    // idx_50=1 取条目、发布 owner=0x555/EDX=local_48。
    let mut i = asm_inputs();
    i.ability_flag_0x200 = true;
    i.ability_records = AbilityRecordFace {
        idx_50: 1,
        cache_54: 0,
        lazy_table: 0x2700_0000,
        t_2c: 1,
        t_50: 4,
        entries: [0x1111_1111, 0x2222_2222, 0, 0],
    };
    let r = assemble_effect(3, &i);
    assert_eq!(r.unsupported, None);
    assert_eq!(
        r.writes.last().map(|w| (w.offset, w.value)),
        Some((0x28, 9))
    );
    assert_eq!(
        r.calls.first(),
        Some(&EffectAssemblyCall::LazyTable6f68edf0 { out: 0x2700_0000 })
    );
    assert_eq!(
        r.writes.iter().find(|w| w.offset == 0x7c).map(|w| w.value),
        Some(0x2222_2222),
        "idx_50=1 惰建后取条目"
    );
    // D：公共尾 p2==0——面空 EDX=0；主路命中 EDX=arts[0]（oracle D/D2）。
    let mut t = EffectTailInputs::default();
    t.ability_owner_30 = 0x555;
    t.owner_face = asm_inputs().tail.owner_face;
    let mut out = EffectObjectAssembly::default();
    let (res, stopped) = effect_tail(0, 0, &t, &mut out);
    assert_eq!(stopped, None);
    assert_eq!(res.owner, 0x555);
    assert_eq!(
        out.calls.first(),
        Some(&EffectAssemblyCall::TailF3f88b0 { art: 0 }),
        "D：两路皆空 EDX=0"
    );
    assert_eq!(
        out.calls
            .iter()
            .find(|c| matches!(c, EffectAssemblyCall::PublishStringAssign { .. })),
        Some(&EffectAssemblyCall::PublishStringAssign { source: 0 })
    );
    let mut t2 = t;
    t2.ability_owner_30 = 0;
    t2.missile_art.t_6f3fac30 = 0x2800_0000;
    t2.missile_art.primary = MissileArtTable {
        count_ec: 3,
        arts: [0x1111, 0x2222, 0x3333, 0],
    };
    t2.fallback_038ae0 = asm_inputs().tail.fallback_038ae0; // 真算 0x777
    t2.owner_face = asm_inputs().tail.owner_face; // 发布 owner 虚调读数面
    let mut out = EffectObjectAssembly::default();
    let (res, stopped) = effect_tail(0, 0, &t2, &mut out);
    assert_eq!(stopped, None);
    assert_eq!(res.owner, 0x777, "D2：038ae0 回退");
    assert_eq!(
        out.calls
            .iter()
            .find(|c| matches!(c, EffectAssemblyCall::PublishStringAssign { .. })),
        Some(&EffectAssemblyCall::PublishStringAssign { source: 0x1111 }),
        "D2：EDX=88b0 主路 arts[0]"
    );
}
