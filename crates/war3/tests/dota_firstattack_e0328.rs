//! DotA v6.83d「首次攻击」世界态链核验（DOTA-FIRSTATTACK-W 续棒，2026-12-17）。
//!
//! 对应 `docs/DOTA_STATUS.md` §7 建议验证顺序第 3 步「完成首次攻击」：移动命令、
//! 路径、攻击目标、命中、生命值变化和事件回调。先例 `dota_buy_hero_e0328`；台架
//! `tests/dota_lane/mod.rs`（本地槽＝1）。
//!
//! # 证据契约（在库，零新取证）
//!
//! - **攻击执行链**：E-0257 消费刀二（`attack_chain` 模块头）——目标解析→掷算
//!   （FUN_6f47b230 `base×(roll(dice,sides)+plus)`，E-0269 base=DAT_6fbb81d8 运行期
//!   1.0f）→命中站 caseD_1（FUN_6f476f80）→伤害包（dt=0x10/flags 按远程位）→承伤
//!   管线（E-0240 `receive_damage` 单一源）→致死→死亡站七步（FUN_6f656da0 全序模型
//!   ＋E-0264 面⑤赏金门 +0x19&0x800）→三键发射契约（E-0263 引擎序
//!   0x80214→0x80235→0x80259，真分发归 `tick_exec::emit_unit_death` 单一源）。
//! - **攻击事件回调**：E-0328 增补二 Q1 消费——`emit_unit_interaction` 攻击族两键
//!   0x80212（玩家级）→0x8023e（单位级），玩家级窗把交互方（攻击者）写载荷对
//!   `[evt+0x38/+0x3c]`。
//! - **订单面**：E-0310 R4 名称查表 → 目标构造；E-0257 增补八追踪 widget。
//! - **脚本原文（原版文件解析数据）**：攻击事件经 `UMI(t,EVENT_PLAYER_UNIT_ATTACKED)`
//!   的 16 玩家登记（60 处调用，代表性块＝`LCO` L21615–21625）；逐单位死亡经
//!   `TriggerRegisterUnitEvent(t,SWI,EVENT_UNIT_DEATH)`（205 处，代表性块＝`U5I`
//!   L4235–4240）。
//!
//! # 验收输入/预期
//!
//! 输入全部是显式供给（与购买刀同口径）：两名英雄由测试经 `CreateUnit` 创建（玩家
//! 输入产物的替身）；武器槽/目标生命域/掷算种子全显式。预期由在库执行链与脚本原文
//! 推出：
//!
//! - 脚本对拍：LCO 块（UMI ATTACKED 登记形态）与 U5I 块（逐单位死亡登记形态）逐行
//!   等于钉值；脚本侧总量（UMI ATTACKED 60、逐单位死亡登记 205）作为运行期在册数的
//!   上界（60 处里模式函数/未执行分支不跑 main——在册 33＜60、202＜205）。
//! - 登记面：main 后键 0x80212 在册 33 行（3 触发器）、0x8023e 零行、0x80214 在册
//!   202 行（16 触发器）、0x80235 在册 45 行（45 触发器各 1 行）。
//! - 目标订单下发保留 widget，英雄追到对象数据射程内并停走。
//! - 攻击执行（显式替身）：caseD_1 全序九站 ops；非致死支生命 30→27（掷算种子固定
//!   ＝每骰 1）；致死支生命 30→0、死亡站七步（HaltOrders→StripBuffs→BountyAwarded
//!   100→107→LifeZeroed→CorpseCreated→DecayReadyBitSet→DeathFlagsSet→EmitUnitDeath
//!   契约三键）。
//! - 事件回调：攻击族发射把 0x80212 的 3 个在册触发器逐个真求值（0x8023e 零注册
//!   短路）；死亡三键发射把 0x80214 的 202 行逐触发器分发（DotA 死亡处理器动作真
//!   执行）。
//!
//! # 显式输入与已登记缺口
//!
//! - 追击子测由真图对象数据供给射程。命中与死亡子测独立显式供给武器和目标生命域。
//! - **死亡处理器拒点已解除（2026-12-17 DOTA-KILLSETTLE-W 翻面）**：0x80214 的
//!   DotA 死亡处理器动作真执行；原两处**在档**结构化拒点——`GetKillingUnit
//!   0x6f1e2dc0` 匹配臂（E-0318 增补 R444/R447 落码＝发射侧 killer 句柄直读）与
//!   `IsUnitType` case1 DEAD（E-0318 增补 R444 落码＝`flags_5c>>8&1`）——已落码，
//!   死亡发射窗零结构化拒（`dota_first_attack_callbacks_fire_script_triggers`
//!   拒因现状钉同刀翻面为零）。
//! - **生命值供给**：产品世界态 `UnitRecord` 不承载承伤管线生命域（attack_chain 的
//!   `UnitDamageState` 是执行链显式输入域）；本套件断言的是执行链产出的生命值变化，
//!   不宣称世界态单位记录同步。
//!
//! # 边界
//!
//! `--nocapture` 输出 `SCRIPT`、`REG`、`ORDER`、`EXEC`、
//! `CALLBACK` 行。

#![allow(dead_code)]

mod common;

use war3::script_runtime::script_bootstrap;
use war3::script_runtime::stream_vm::NativeBridge;

#[path = "dota_lane/mod.rs"]
mod dota_lane;

#[path = "dota_firstattack/mod.rs"]
mod firstattack;

use dota_lane::{push_frame, read_dota_script, skip_or_fail, FRAME_MS};
use firstattack::harness::*;
use firstattack::pins::check_script;

/// 脚本对拍：攻击事件与逐单位死亡的代表性登记块＋脚本侧总量。
#[test]
fn dota_attack_event_registration_blocks_match_script() {
    let script = match read_dota_script() {
        Ok(s) => s,
        Err(missing) => {
            skip_or_fail(missing);
            return;
        }
    };
    check_script(&script);
}

/// 登记面：main 后四键在册行数/触发器数（上界＝脚本侧总量——模式函数未执行支）。
#[test]
fn dota_attack_and_death_event_registrations_at_main() {
    let mut lane = match lane_boot() {
        Some(l) => l,
        None => return,
    };
    open_gate(&mut lane);
    let readings = registration_readings(&mut lane);
    eprintln!(
        "REG main attacked_p={} /{} attacked_u={} death_p={} /{} death_u={} /{}",
        readings.attacked_player_rows,
        readings.attacked_player_triggers,
        readings.attacked_unit_rows,
        readings.death_player_rows,
        readings.death_player_triggers,
        readings.death_unit_rows,
        readings.death_unit_triggers
    );
    assert_eq!(readings.attacked_player_rows, 33, "0x80212 在册行");
    assert_eq!(readings.attacked_player_triggers, 3, "0x80212 在册触发器");
    assert_eq!(
        readings.attacked_unit_rows, 0,
        "0x8023e 在册行（4 处调用都在未执行分支）"
    );
    assert_eq!(readings.death_player_rows, 202, "0x80214 在册行");
    assert!(readings.death_player_triggers >= 16, "0x80214 触发器数下界");
    assert_eq!(readings.death_unit_rows, 45, "0x80235 在册行");
    assert_eq!(
        readings.death_unit_rows, readings.death_unit_triggers,
        "逐单位登记每触发器 1 行"
    );
    assert!(
        readings.script_umi_attacked == 60 && readings.script_unit_death_regs == 205,
        "脚本侧总量（上界）"
    );
}

#[test]
fn dota_attack_order_keeps_the_real_target() {
    let mut lane = match lane_boot() {
        Some(l) => l,
        None => return,
    };
    open_gate(&mut lane);
    let (attacker, target) = two_heroes(&mut lane);
    let issued = issue_target_order(&mut lane, attacker, target);
    eprintln!("ORDER issue={issued:?} attacker={attacker} target={target}");
    let (ret, rows) = issued;
    assert_eq!(ret, Some(true));
    assert_eq!(rows, vec![(0xd000f, target, true)]);
    let core = &mut lane.chain.script_exec_mut().unwrap().core;
    let attacker = slot(war3::jass::slot_kind::HANDLE, attacker);
    assert_eq!(core.try_call("GetUnitCurrentOrder", &[attacker]).unwrap().value, 0xd000f);
}

/// 攻击执行链（显式替身）：caseD_1 全序九站；非致死支生命 30→27；致死支生命 30→0
/// ＋死亡站七步＋三键发射契约。
#[test]
fn dota_first_attack_executes_and_lands() {
    let mut lane = match lane_boot() {
        Some(l) => l,
        None => return,
    };
    open_gate(&mut lane);
    let (attacker, target) = two_heroes(&mut lane);

    // 非致死支：种子＝每骰 1（dice_roll=(d×sides)>>32；0x2AAA_AAAB×6>>32=1，
    // sum=2，base 1.0×(2+1)=3.0），生命 30→27。
    let nonlethal = run_attack(
        &mut lane,
        attacker,
        target,
        2,
        6,
        &[0x2AAA_AAAB, 0x2AAA_AAAB],
        30.0,
    );
    eprintln!(
        "EXEC nonlethal outcome={:?} life_after={}",
        nonlethal.report.outcome, nonlethal.life_after
    );
    assert_eq!(
        nonlethal.report.ops.iter().map(op_tag).collect::<Vec<_>>(),
        [
            "TargetResolved",
            "DamageRolled",
            "PacketBuilt",
            "WeaponSwitch",
            "MissGate",
            "MissileSpawn",
            "ApplyGate",
            "PipelineApplied"
        ],
        "caseD_1 全序站（非致死）"
    );
    assert_eq!(nonlethal.applied, 3.0, "掷算 1.0×(2+1)=3.0 落血");
    assert!((nonlethal.life_after - 27.0).to_bits() == 0, "生命 30→27");
    assert!(nonlethal.report.death.is_none(), "非致死无死亡站");

    // 致死支（独立新目标，生命 30）：dice=9/sides=6、种子＝每骰 5
    // （0xFFFF_FFFF×6>>32=5，sum=45，1.0×(45+1)=46.0≥30）。
    let (_, victim) = two_heroes(&mut lane);
    let lethal = run_attack(&mut lane, attacker, victim, 9, 6, &[0xFFFF_FFFF; 9], 30.0);
    eprintln!(
        "EXEC lethal outcome={:?} life_after={} death_ops={:?}",
        lethal.report.outcome,
        lethal.life_after,
        lethal.report.death.as_ref().map(|d| d.ops.len())
    );
    let death = lethal.report.death.as_ref().expect("致死支应有死亡站");
    assert_eq!(death.ops.len(), 8, "死亡站七步＋EmitUnitDeath 行");
    assert_eq!(
        death.emission.keys,
        [0x80214, 0x80235, 0x80259],
        "三键发射契约（引擎序）"
    );
    assert_eq!(death.emission.dying, victim as u32, "契约 dying＝目标");
    assert_eq!(
        death.emission.killer,
        Some(attacker as u32),
        "契约 killer＝攻击者"
    );
    let _ = lethal;
}

/// 事件回调：攻击族发射真求值 0x80212 在册触发器；死亡三键发射把 DotA 死亡处理器
/// 动作真执行。
#[test]
fn dota_first_attack_callbacks_fire_script_triggers() {
    let mut lane = match lane_boot() {
        Some(l) => l,
        None => return,
    };
    open_gate(&mut lane);
    let (attacker, target) = two_heroes(&mut lane);

    // 攻击族（0x80212→0x8023e）。
    let atk = emit_attack_event(&mut lane, target, attacker);
    eprintln!(
        "CALLBACK atk keys={:?}",
        atk.keys
            .iter()
            .map(|k| (
                k.key,
                k.gate_short_circuit,
                k.dispatched.len(),
                k.action_runs.len()
            ))
            .collect::<Vec<_>>()
    );
    assert_eq!(atk.keys.len(), 2, "攻击族两键");
    assert_eq!(atk.keys[0].key, 0x80212, "玩家级键");
    assert!(!atk.keys[0].gate_short_circuit, "0x80212 有在册（不短路）");
    let atk_rows = {
        let exec = lane.chain.script_exec_mut().expect("车道在场");
        exec.core
            .registry
            .registrations()
            .iter()
            .filter(|r| r.key == Some(0x80212))
            .count()
    };
    assert_eq!(
        atk.keys[0].dispatched.len(),
        atk_rows,
        "0x80212 按注册行全量分发"
    );
    assert!(
        atk.keys[0].dispatched.iter().all(|(_, o)| matches!(
            o,
            war3::script_runtime::trigger_events::DispatchOutcome::Fired(_)
        )),
        "0x80212 全部分发站点火"
    );
    assert_eq!(atk.keys[1].key, 0x8023e, "单位级键");
    assert!(atk.keys[1].gate_short_circuit, "0x8023e 零注册短路");

    // 死亡三键（先致死再发射；0x80214 的 DotA 死亡处理器动作真执行）。
    let (_, victim) = two_heroes(&mut lane);
    let lethal = run_attack(&mut lane, attacker, victim, 9, 6, &[0xFFFF_FFFF; 9], 30.0);
    assert!(lethal.report.death.is_some(), "致死支");
    let (death_emit, death_journal) = emit_death_events(&mut lane, victim, Some(attacker));
    eprintln!(
        "CALLBACK death keys={:?}",
        death_emit
            .keys
            .iter()
            .map(|k| (
                k.key,
                k.gate_short_circuit,
                k.dispatched.len(),
                k.action_runs.len()
            ))
            .collect::<Vec<_>>()
    );
    assert_eq!(death_emit.keys.len(), 3, "死亡三键");
    assert_eq!(death_emit.keys[0].key, 0x80214, "owner 玩家桶");
    assert!(!death_emit.keys[0].gate_short_circuit, "0x80214 有在册");
    assert_eq!(death_emit.keys[0].dispatched.len(), 202, "0x80214 全量分发");
    assert!(
        death_emit.keys[0].action_runs.len() >= 1,
        "0x80214 的 DotA 死亡处理器动作真执行"
    );
    // 拒因翻面（E-0318 R444/R447 落码，DOTA-KILLSETTLE-W 消费 2026-12-17）：
    // 两个在档结构化拒点（killer 归因读侧 GetKillingUnit 解析体未逐＝
    // event_context.rs；死亡判据 IsUnitType case1 DEAD＝vt+0x13c 虚调臂）已
    // 落码解除——死亡发射窗零结构化失败（原现状钉 expect=两拒因就此清空）。
    let rejects = failure_reasons(&death_journal);
    eprintln!("CALLBACK rejects {rejects:?}");
    let expect: Vec<(&str, String)> = vec![];
    assert_eq!(
        rejects, expect,
        "死亡发射窗零结构化拒（E-0318 R444 落码后翻面）"
    );
    assert_eq!(death_emit.keys[1].key, 0x80235, "单位自桶");
    assert_eq!(death_emit.keys[1].dispatched.len(), 45, "0x80235 全量分发");
    assert_eq!(death_emit.keys[2].key, 0x80259, "widget 面");
}

#[test]
fn dota_attack_order_drives_attacker_to_target() {
    let map = dota_lane::dota_path();
    let booted = match dota_lane::boot_dota_lane_with(war3::game_session::LoadPolicy {
        base_files: dota_lane::TERRAIN_BASE_FILES,
    }) {
        Ok(booted) => booted,
        Err(missing) => {
            skip_or_fail(missing);
            return;
        }
    };
    let mut lane = Lane {
        chain: booted.chain,
        host: booted.host,
        program: LaneProgram::compile(&map),
    };
    let mut archives = war3::objdb::EffectChain::open(std::path::Path::new(dota_lane::CORPUS)).unwrap();
    let db = war3::objdb::UnitObjDb::load_effective(&mut archives, Some(&map)).unwrap();
    assert_eq!(war3::objinfo::enabled_weapon_slots(b"Hmbr", &db), 1);
    lane.chain.install_unit_object_db(&db);
    open_gate(&mut lane);
    lane.host.motion_enabled = true;
    let (attacker, target, at_target) = two_heroes_distinct(&mut lane);
    assert_eq!(issue_target_order(&mut lane, attacker, target).0, Some(true));
    for i in 1..=120 {
        push_frame(&mut lane.chain, &mut lane.host, i * FRAME_MS);
    }
    let (at_attacker, _) = attacker_state(&mut lane, attacker);
    eprintln!("ORDER drive at_target={at_target:?} at_attacker={at_attacker:?}");
    let dx = at_attacker[0] - at_target[0];
    let dy = at_attacker[1] - at_target[1];
    let distance = dx.hypot(dy);
    assert!((300.0..=350.0).contains(&distance), "Hmbr range 350: {distance}");
    for i in 121..=144 {
        push_frame(&mut lane.chain, &mut lane.host, i * FRAME_MS);
    }
    assert_eq!(attacker_state(&mut lane, attacker).0, at_attacker);

    let issue_move = |lane: &mut Lane, unit, destination: [f32; 2]| {
        let core = &mut lane.chain.script_exec_mut().unwrap().core;
        let accepted = core.try_call("IssuePointOrderById", &[
            slot(war3::jass::slot_kind::HANDLE, unit),
            slot(war3::jass::slot_kind::INTEGER, 0xd0012),
            real(destination[0]),
            real(destination[1]),
        ]).unwrap();
        assert_eq!(accepted.value, 1);
    };
    let moved_target = [at_target[0] + 400.0, at_target[1]];
    issue_move(&mut lane, target, moved_target);
    for i in 145..=265 {
        push_frame(&mut lane.chain, &mut lane.host, i * FRAME_MS);
    }
    let (target_after_move, _) = attacker_state(&mut lane, target);
    let (pursued_again, _) = attacker_state(&mut lane, attacker);
    assert!(target_after_move[0] > at_target[0] + 300.0, "target did not move: {target_after_move:?}");
    assert!(pursued_again[0] > at_attacker[0] + 250.0, "attacker did not resume: {pursued_again:?}");
    assert!((pursued_again[0] - target_after_move[0]).hypot(pursued_again[1] - target_after_move[1]) <= 350.0);

    issue_move(&mut lane, attacker, at_attacker);
    for i in 266..=385 {
        push_frame(&mut lane.chain, &mut lane.host, i * FRAME_MS);
    }
    let (replaced, _) = attacker_state(&mut lane, attacker);
    assert!((replaced[0] - target_after_move[0]).hypot(replaced[1] - target_after_move[1]) > 500.0,
        "replacement move left pursuit active: {replaced:?}");

    assert_eq!(issue_target_order(&mut lane, attacker, target).0, Some(true));
    for i in 386..=393 {
        push_frame(&mut lane.chain, &mut lane.host, i * FRAME_MS);
    }
    let unit = slot(war3::jass::slot_kind::HANDLE, attacker);
    let core = &mut lane.chain.script_exec_mut().unwrap().core;
    let stop = core.intern_string("stop");
    assert_eq!(core.try_call("IssueImmediateOrder", &[
        unit, slot(war3::jass::slot_kind::STRING, stop),
    ]).unwrap().value, 1);
    let stopped_at = attacker_state(&mut lane, attacker).0;
    assert!(stopped_at[0] > replaced[0], "pursuit did not restart");
    for i in 394..=425 {
        push_frame(&mut lane.chain, &mut lane.host, i * FRAME_MS);
    }
    assert_eq!(attacker_state(&mut lane, attacker).0, stopped_at);

    assert_eq!(issue_target_order(&mut lane, attacker, target).0, Some(true));
    for i in 426..=433 {
        push_frame(&mut lane.chain, &mut lane.host, i * FRAME_MS);
    }
    let held_at = attacker_state(&mut lane, attacker).0;
    assert!(held_at[0] > stopped_at[0]);
    let core = &mut lane.chain.script_exec_mut().unwrap().core;
    assert_eq!(core.try_call("IssueImmediateOrderById", &[
        unit, slot(war3::jass::slot_kind::INTEGER, 0xd0019),
    ]).unwrap().value, 1);
    for i in 434..=465 {
        push_frame(&mut lane.chain, &mut lane.host, i * FRAME_MS);
    }
    assert_eq!(attacker_state(&mut lane, attacker).0, held_at);

    assert_eq!(issue_target_order(&mut lane, attacker, target).0, Some(true));
    for i in 466..=473 {
        push_frame(&mut lane.chain, &mut lane.host, i * FRAME_MS);
    }
    let (before_removal, _) = attacker_state(&mut lane, attacker);
    assert!(before_removal[0] > held_at[0], "pursuit did not restart");
    lane.chain.script_exec_mut().unwrap().core.try_call(
        "RemoveUnit", &[slot(war3::jass::slot_kind::HANDLE, target)],
    ).unwrap();
    for i in 474..=505 {
        push_frame(&mut lane.chain, &mut lane.host, i * FRAME_MS);
    }
    assert_eq!(attacker_state(&mut lane, attacker).0, before_removal);
}
