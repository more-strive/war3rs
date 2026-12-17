//! DotA v6.83d 死亡旗标写方→世界态接线核验（DOTA-DEATHFLAG-W，2026-12-17）。
//!
//! 对应 E-0318 R449 沿留②「死亡旗标写方接线」消费：产品死亡处理器⑤腐化
//! 就位 `0x200`＋⑥旗标步 `0x100|0x20` 的写面（同 dword 单源——E-0247）由
//! 执行链显式输入域 `AttackTargetFace` 同步到脚本可读世界态
//! `UnitRecord.flags_5c`（本刀接线面＝`TickExecDomain::apply_death_chain_flags_5c`）。
//! 台架复用 `tests/dota_lane/mod.rs`＋`tests/dota_firstattack/harness.rs`
//! （攻击链显式驱动先例）；本地槽 1。
//!
//! # 证据契约（在库，零新取证——纯消费）
//!
//! - **死亡处理器写面**（E-0247；R449 套件钉值）：⑤腐化就位 `+0x5c|=0x200`
//!   ＋⑥旗标步 `+0x5c|=0x100|0x20`——同 dword 单源 OR 写；写面并集常量
//!   `DEATH_WRITE_FACE_5C=0x100|0x20|0x200`（attack_chain::death 单源）。
//! - **读侧 DEAD**（E-0318 增补 R444）：IsUnitType case1=叶体 `0x6f671fc0`
//!   `flags_5c>>8&1`（bit0x100）——R445 无派生类覆写分叉对全部单位有效。
//!   位选择性（R449 套件钉值）：仅 0x100→1·仅 0x20/仅 0x200→0。
//! - **死亡跨越判定站**（E-0247 证据驱动，`entity_store::death_gate_e0247`
//!   单源）：生命进入 0.4f+0.005f 容差带∧零阻死→Died（管线内置；
//!   `AttackChainOp::PipelineApplied.death` 三态）。
//! - **死亡发射窗**（E-0247 三键契约）：0x80214→0x80235→0x80259 引擎序；
//!   引擎序＝写面（⑤⑥）先于发射（⑦）。
//!
//! # 验收输入/预期
//!
//! 输入全部显式供给（先例口径）：两名英雄由测试经 CreateUnit 创建；武器/
//! 生命域/种子全显式（先例 firstattack 根套件同参数：致死 dice=9/sides=6/
//! 种子 0xFFFF_FFFF×9→掷算 46.0≥生命 30；非致死 dice=2/sides=6/
//! 0x2AAA_AAAB×2→3.0 落血 30→27）。预期：
//!
//! - 非致死承伤：死亡跨越不触发（death=None）→世界态零死亡写面、DEAD=0。
//! - 致死承伤：死亡链报告（journal 逐行）→产品同步（`|=` 保留既有位）
//!   →读侧 DEAD=1（脚本桥）；攻击者（未承伤）DEAD=0。
//! - OR 语义：世界态既有位（0x10 loaded——E-0318 域字段表）保留——产品面
//!   非覆写形（`set_unit_flags_5c` 全值覆写=测试/宿主供给面）。
//! - 同步后发射窗：三键序＋全量分发钉值（202/45）＋原两拒点（GetKillingUnit/
//!   IsUnitType DEAD）维持清空——引擎序写面先于发射。
//!
//! # 边界
//!
//! 只验死亡旗写方→世界态同步链：不验赏金数值链、不验腐化触发体
//! （FUN_6f67e8c0 独立后续站）、不验 KillUnit 轻路径（无七步——BATTLE_MODEL
//! 声明面）、不验 0x20/0x200 位的其他业务读方（IsUnitType 只读 bit8）。
//! `--nocapture` 输出 `DEATHFLAG` 行。

#![allow(dead_code)]

mod common;

#[path = "../src/bin/game_client/script_bootstrap.rs"]
mod script_bootstrap;

#[path = "dota_lane/mod.rs"]
mod dota_lane;

#[path = "dota_firstattack/harness.rs"]
mod harness;

#[path = "dota_killsettle/mod.rs"]
mod killsettle;

use war3::jass::slot_kind;
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::world_runtime::attack_chain::{DeathProcessOp, DEATH_WRITE_FACE_5C};

use harness::{lane_boot, open_gate, run_attack, two_heroes, Lane};

/// 致死种子（先例 firstattack 根套件：每骰 0xFFFF_FFFF×6>>32=5，sum=45，
/// 1.0×(45+1)=46.0≥生命 30）。
const LETHAL_DRAWS: [u64; 9] = [0xFFFF_FFFF; 9];
/// 非致死种子（先例同：每骰 0x2AAA_AAAB×6>>32=1，sum=2，1.0×(2+1)=3.0）。
const NONLETHAL_DRAWS: [u64; 2] = [0x2AAA_AAAB; 2];

fn slot(kind: u8, value: i32) -> Slot {
    Slot { kind, value }
}

fn real(value: f32) -> Slot {
    Slot {
        kind: slot_kind::REAL,
        value: value.to_bits() as i32,
    }
}

/// IsUnitType case1 DEAD 读侧（脚本桥——E-0318 R444 契约的产品读面）。
fn is_dead(lane: &mut Lane, h: i32) -> i32 {
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    exec.core
        .try_call(
            "IsUnitType",
            &[slot(slot_kind::HANDLE, h), slot(slot_kind::INTEGER, 1)],
        )
        .expect("IsUnitType 过桥")
        .value
}

/// 世界态记录旗域读面。
fn record_flags_5c(lane: &mut Lane, h: i32) -> u32 {
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    exec.core
        .units()
        .get(&h)
        .map(|r| r.flags_5c)
        .unwrap_or_else(|| panic!("单位 {h} 应有世界态记录"))
}

/// ①非致死承伤：死亡跨越不触发→世界态零死亡写面、DEAD=0。
#[test]
fn dota_deathflag_nonlethal_damage_leaves_world_state_alive() {
    let mut lane = match lane_boot() {
        Some(l) => l,
        None => return,
    };
    open_gate(&mut lane);
    let (attacker, victim) = two_heroes(&mut lane);
    let run = run_attack(&mut lane, attacker, victim, 2, 6, &NONLETHAL_DRAWS, 30.0);
    eprintln!(
        "DEATHFLAG nonlethal applied={} life_after={} death={:?}",
        run.applied,
        run.life_after,
        run.report.death.as_ref().map(|d| d.ops.len())
    );
    assert_eq!(run.applied, 3.0, "掷算 1.0×(2+1)=3.0 落血（先例钉值）");
    assert!(run.report.death.is_none(), "非致死→死亡链零产物");
    assert!(run.life_after > 0.0, "生命 30→27");
    assert_eq!(
        record_flags_5c(&mut lane, victim) & DEATH_WRITE_FACE_5C,
        0,
        "非致死→世界态零死亡写面"
    );
    assert_eq!(is_dead(&mut lane, victim), 0, "非致死 DEAD=0");
}

/// ②致死承伤→死亡链→产品同步→读侧翻面（端到端：写面三位齐＋DEAD=1）。
#[test]
fn dota_deathflag_lethal_chain_syncs_world_state() {
    let mut lane = match lane_boot() {
        Some(l) => l,
        None => return,
    };
    open_gate(&mut lane);
    let (attacker, victim) = two_heroes(&mut lane);
    let run = run_attack(&mut lane, attacker, victim, 9, 6, &LETHAL_DRAWS, 30.0);
    let report = run.report.death.expect("致死→死亡链报告");
    assert_eq!(report.emission.dying, victim as u32, "垂死句柄=事件源");
    assert_eq!(
        report.emission.keys,
        [0x80214, 0x80235, 0x80259],
        "三键发射契约（引擎序）"
    );
    // 写面单源常量对合（E-0247 ⑤⑥步并集）。
    assert_eq!(DEATH_WRITE_FACE_5C, 0x100 | 0x20 | 0x200, "写面并集=0x320");
    // journal 逐行面：⑤腐化就位＋⑥旗标步（链面终值含写面三位）。
    assert!(
        report
            .ops
            .iter()
            .any(|op| matches!(op, DeathProcessOp::DecayReadyBitSet)),
        "⑤腐化就位 journal 行"
    );
    let flags_set = report
        .ops
        .iter()
        .find_map(|op| match op {
            DeathProcessOp::DeathFlagsSet { flags_5c } => Some(*flags_5c),
            _ => None,
        })
        .expect("⑥旗标步 journal 行");
    assert_eq!(
        flags_set & DEATH_WRITE_FACE_5C,
        DEATH_WRITE_FACE_5C,
        "链面终值含写面三位"
    );
    // 产品同步（承伤/死亡链路→世界态——本刀接线面）。
    let face = {
        let exec = lane.chain.script_exec_mut().expect("车道在场");
        exec.apply_death_chain_flags_5c(&report)
            .expect("世界态记录同步")
    };
    assert_eq!(
        face & DEATH_WRITE_FACE_5C,
        DEATH_WRITE_FACE_5C,
        "世界态写面三位齐"
    );
    // 读侧翻面（脚本桥——E-0318 R444 读侧 bit8）＋未承伤面。
    assert_eq!(is_dead(&mut lane, victim), 1, "世界态 DEAD=1");
    assert_eq!(is_dead(&mut lane, attacker), 0, "攻击者（未承伤）DEAD=0");
    eprintln!("DEATHFLAG lethal sync ok face=0x{face:x}");
}

/// ③OR 语义：世界态既有位保留（同 dword 单源——非覆写形）。
#[test]
fn dota_deathflag_write_face_preserves_existing_bits() {
    let mut lane = match lane_boot() {
        Some(l) => l,
        None => return,
    };
    open_gate(&mut lane);
    let (attacker, victim) = two_heroes(&mut lane);
    // 既有位供给（宿主/测试显式面——0x10 loaded 位=E-0318 域字段表）。
    {
        let exec = lane.chain.script_exec_mut().expect("车道在场");
        exec.core.set_unit_flags_5c(victim, 0x10);
    }
    let run = run_attack(&mut lane, attacker, victim, 9, 6, &LETHAL_DRAWS, 30.0);
    let report = run.report.death.expect("致死→死亡链报告");
    let face = {
        let exec = lane.chain.script_exec_mut().expect("车道在场");
        exec.apply_death_chain_flags_5c(&report)
            .expect("世界态记录同步")
    };
    assert_eq!(
        face,
        0x10 | DEATH_WRITE_FACE_5C,
        "既有位 0x10 保留＋写面三位齐（|= 语义）"
    );
    assert_eq!(
        record_flags_5c(&mut lane, victim),
        0x10 | DEATH_WRITE_FACE_5C,
        "记录面同值"
    );
    assert_eq!(is_dead(&mut lane, victim), 1, "DEAD=1（读侧只看 bit8）");
}

/// ④同步后死亡发射窗：三键序＋全量分发钉值＋原两拒点维持清空（引擎序＝
/// 写面先于发射——`apply_death_chain_flags_5c` 后 `emit_unit_death`）。
#[test]
fn dota_deathflag_emission_window_after_sync_reject_points_clear() {
    let mut lane = match lane_boot() {
        Some(l) => l,
        None => return,
    };
    open_gate(&mut lane);
    let (attacker, victim) = two_heroes(&mut lane);
    // 产品链：致死承伤→死亡链→世界态同步（⑤⑥）→发射窗（⑦）。
    let run = run_attack(&mut lane, attacker, victim, 9, 6, &LETHAL_DRAWS, 30.0);
    let report = run.report.death.expect("致死→死亡链报告");
    {
        let exec = lane.chain.script_exec_mut().expect("车道在场");
        exec.apply_death_chain_flags_5c(&report)
            .expect("世界态记录同步");
    }
    assert_eq!(
        is_dead(&mut lane, victim),
        1,
        "发射前世界态 DEAD=1（写面先于发射）"
    );
    let (emit, journal) = harness::emit_death_events(&mut lane, victim, Some(attacker));
    eprintln!(
        "DEATHFLAG emit-after-sync keys={:?}",
        emit.keys
            .iter()
            .map(|k| (k.key, k.dispatched.len(), k.action_runs.len()))
            .collect::<Vec<_>>()
    );
    assert_eq!(emit.keys.len(), 3, "死亡三键");
    assert_eq!(emit.keys[0].key, 0x80214, "owner 玩家桶");
    assert_eq!(emit.keys[0].dispatched.len(), 202, "0x80214 全量分发");
    assert_eq!(emit.keys[1].key, 0x80235, "单位自桶");
    assert_eq!(emit.keys[2].key, 0x80259, "widget 面");
    let rejects = killsettle::failure_reasons(&journal);
    eprintln!(
        "DEATHFLAG emit-after-sync rejects={rejects:?} verbose={:?}",
        killsettle::failure_reasons_verbose(&journal)
    );
    assert!(
        rejects
            .iter()
            .all(|(name, _)| *name != "GetKillingUnit" && *name != "IsUnitType"),
        "原两拒点（GetKillingUnit/IsUnitType DEAD）维持清空——E-0318 R444 落码面"
    );
}
