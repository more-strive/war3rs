//! E-0256 增补八（PO1）+ E-0257 增补七（A7-1..A7-3）+ E-0258 增补一（H1..H4）
//! 全量真字节向量对拍测试（TR-BATTLE 纯消费写码窗 PROD-ATK-GATH-W，2026-12-03）。
//!
//! 覆盖：
//! - T0：四份摘要文件 LF 归一化 SHA-256 钉值与 PASS 汇总行；
//! - T1（PO1）：S1 11 组 + S2 6 项断言、`OnEvent 0x6f4075b0` 链式分派、完成站 `0x6f3f0360`
//!   五类落点、排程站 `0x6f4184a0` START 三臂与人口门 3/7、取消站全额退款、11 键发射站表与 U-PO1..3；
//! - T2（A7-1..A7-3）：Q1 全部 36 组真字节向量（`hash_4cc` 6 组、双缓存表 6 组、`byte33` 8 组、
//!   `FUN_6f6bd110` 6 组、`0x6f47efd0/f220` 4 组 + 八臂表 + MiscData、`CGameState` 两联盟槽 6 组）；
//! - T3（H1..H4）：Q2 全部 46 组真字节向量（四种族 5 组、`Abgm` 5 组、`Aegm` 4 组、`Agld` 7 组、
//!   `IsFull`+`SetRate` 6 组、`OnGoldTick`+`TakeGold` 6 组 + 反召唤/死矿恢复 + 小精灵采木、
//!   `AddGoldCap/AddLumberCap` 4 组 + SLK/后摇锁、`Aaha`+树目标 9 组）。

mod common;

use std::path::PathBuf;

use war3::world_runtime::attack_exec::{
    attack_bits_assemble, cast_to_live_unit_6f667a80, launch_projectile_6f6bd110, AttackBitsInputs,
    OwnerAgileHandle, ProjectileLaunchInputs, FOURCC_AGILE_TAG, TARGET_HERO, TARGET_NONHERO,
    UNIT_CLASS_TYPE_ID,
};
use war3::world_runtime::attack_gate_hosts::{
    execute_arm_va, execute_post_efd0, execute_post_f220, misc_data_keys, AttackMiscData,
    ConsultChecks, ExecutePostEfd0Src, ExecuteSplashF220Src, EXECUTE_8_ARMS,
    FOUR_HOSTS_CALLER_COUNTS,
};
use war3::world_runtime::attack_gate_tail::{
    gate_consult, CGameStateAllianceTable, GateConsultArgs, GateConsultSide, ALLIANCE_TYPE_PASSIVE,
    ALLIANCE_TYPE_SHARED_SPELLS, GLOBAL_CGAMESTATE_6FBE4238,
};
use war3::world_runtime::attack_tail_slots::{
    hash_4cc, AbilityUIDefCache, UnitUIDefCache, ABILITY_UI_DEF_BUCKETS, HASH_4CC_LUT,
    UNIT_UI_DEF_BUCKETS,
};
use war3::world_runtime::economy::Economy;
use war3::world_runtime::harvest::{
    acolyte_check_target_6f3df040, add_gold_cap_6f3de190, add_lumber_cap_6f3de1c0,
    check_tree_target_6f3e1ec0, mine_check_ret, unit_race, DestructableTreeFace, GoldMineState,
    HarvestSlkData, HarvestUnit, MineDeathOutcome, PossessedGoldMineState, SetRateOutcome,
    UnitRaceTable, WispLumberHarvestState, FOURCC_EWSP, HARVEST_GOLDMINE_RTTI,
    PLAYER_NEUTRAL_PASSIVE, TARGET_TREE_BIT, TREE_NO_LUMBER_BIT,
};
use war3::world_runtime::production::{prod_events, prod_vtable_bounds, CostPair};
use war3::world_runtime::production_queue::{
    cancel_full_refund_6f3dd7e0, complete_station_6f3f0360, pred_base_build_vt324_6f3ff890,
    pred_const_true_6f3ff8b0, pred_flag_bit26_6f3ff8e0, pred_slot0_nonempty_6f3ff8c0,
    pred_timer_present_6f3ff8d0, queue_event_codes, queue_on_event_6f4075b0,
    schedule_station_6f4184a0, timer_restart_gate_6f415410, CompleteStationInputs,
    CompleteStationOutcome, ProdEventKind, QueueEventRoute, QueueItemFamily, QueueSlotStorage,
    QueueTimerSlot, ScheduleStartEvent, PO1_UNRESOLVED, UNIT_FLAGS_64_LANDED_MASK,
    VT32C_BUILDQUEUE_RET, VT32C_QUEUE_RET,
};

const SHA_PO1_STATIC: &str = "d52223e239c44f5945c60673ace2fdd5fc2867b6368edc041a11c3d177a1dafa";
const SHA_PO1_EMU: &str = "415b0e458bfb1e5f24463c0958bdf05d8a25c4d9dcc03ae266ea2b17b2a1e746";
const SHA_A7_H_STATIC: &str = "ef9817c0b3cfd563a8944404ce8bf5010039b1baed9f93ddd3e22d9a832fd4b6";
const SHA_A7_H_EMU: &str = "d9f6789bb5198eaf16261ed2c6ae6ba87e20ca5d7d10d1e8b5c9f54409efcd8c";

fn fourcc(s: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*s)
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn sha256_lf_hex(rel: &str) -> (String, String) {
    let bytes = std::fs::read(repo_root().join(rel)).expect("read summary");
    let lf: Vec<u8> = bytes.into_iter().filter(|&b| b != b'\r').collect();
    let digest = common::sha256(&lf);
    let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    let text = String::from_utf8(lf).expect("utf8");
    (hex, text)
}

#[test]
fn t0_four_summary_sha256_anchors() {
    let (h1, s1) = sha256_lf_hex("evidence/summaries/e0256-e0310-prod-order-static.txt");
    assert_eq!(h1, SHA_PO1_STATIC);
    assert!(s1.contains("TOTAL STATIC CHECKS: 158/158 PASS"));

    let (h2, s2) = sha256_lf_hex("evidence/summaries/e0256-e0310-prod-order-emu.txt");
    assert_eq!(h2, SHA_PO1_EMU);
    assert!(s2.contains("TOTAL EMU VECTORS: 78  PASS: 83  FAIL: 0"));

    let (h3, s3) = sha256_lf_hex("evidence/summaries/e0257-e0258-attack-gather-static.txt");
    assert_eq!(h3, SHA_A7_H_STATIC);
    assert!(s3.contains("SUMMARY: PASS=40 FAIL=0"));

    let (h4, s4) = sha256_lf_hex("evidence/summaries/e0257-e0258-attack-gather-emu.txt");
    assert_eq!(h4, SHA_A7_H_EMU);
    assert!(s4.contains("COUNTS: Q1=36 Q2=46 TOTAL_VECTORS=82"));
    assert!(s4.contains("SUMMARY: PASS=83 FAIL=0"));
}

#[test]
fn t1_po1_production_complete_station_schedule_cancel_and_emitters() {
    // S1: vt+0x32c 与队列谓词小体 11 组真字节向量
    assert_eq!(VT32C_QUEUE_RET, 0x0210_0001);
    assert_eq!(VT32C_BUILDQUEUE_RET, 0);
    assert_eq!(pred_base_build_vt324_6f3ff890(), 0);
    assert_eq!(pred_const_true_6f3ff8b0(), 1);
    assert_eq!(pred_slot0_nonempty_6f3ff8c0(0), 0);
    assert_eq!(pred_slot0_nonempty_6f3ff8c0(0x6f65_0cb0), 1);
    assert_eq!(pred_timer_present_6f3ff8d0(0), 0);
    assert_eq!(pred_timer_present_6f3ff8d0(0x6f24_b900), 1);
    assert_eq!(pred_flag_bit26_6f3ff8e0(0x0400_0000), 1);
    assert_eq!(pred_flag_bit26_6f3ff8e0(0x0000_0000), 0);
    assert_eq!(pred_flag_bit26_6f3ff8e0(0x03ff_ffff), 0);

    // S2: 槽写入站 0x6f3da830 两次落槽 6 项真字节断言
    let mut st = QueueSlotStorage::default();
    assert!(st.write_slot_6f3da830(0x1111, 0, 0x2222, 0, 1));
    assert_eq!(st.slots_a4[0], 0x1111);
    assert_eq!(st.flags_9c, 1);
    assert_eq!(st.timer_reset_calls, 0);
    assert!(st.write_slot_6f3da830(0x3333, 1, 0x4444, 3, 0));
    assert_eq!(st.slots_a4[3], 0x3333);
    assert_eq!(st.second_slots_11c[3], 0x4444);
    assert_eq!(st.flags_9c, 1);
    assert_eq!(st.timer_reset_calls, 1);

    // OnEvent 0x6f4075b0 链式减法分派全路由
    assert_eq!(
        queue_on_event_6f4075b0(queue_event_codes::EV_COMPLETE_0XD01C4),
        (QueueEventRoute::CompleteStation0xd01c4, 1)
    );
    assert_eq!(
        queue_on_event_6f4075b0(queue_event_codes::EV_TIMER_RELEASE_0XD01C1),
        (QueueEventRoute::TimerReleaseVt360, 1)
    );
    assert_eq!(
        queue_on_event_6f4075b0(queue_event_codes::EV_0XD01A2),
        (QueueEventRoute::Arm0xd01a2, 1)
    );
    assert_eq!(
        queue_on_event_6f4075b0(queue_event_codes::EV_0XD01A1),
        (QueueEventRoute::Arm0xd01a1Vt358, 1)
    );
    assert_eq!(
        queue_on_event_6f4075b0(queue_event_codes::EV_0XD01A0),
        (QueueEventRoute::Arm0xd01a0Vt350, 1)
    );
    assert_eq!(
        queue_on_event_6f4075b0(queue_event_codes::EV_0XD0009),
        (QueueEventRoute::Arm0xd0009Or0aVt364, 1)
    );
    assert_eq!(
        queue_on_event_6f4075b0(queue_event_codes::EV_0XD000A),
        (QueueEventRoute::Arm0xd0009Or0aVt364, 1)
    );
    assert_eq!(
        queue_on_event_6f4075b0(queue_event_codes::EV_0X80261),
        (QueueEventRoute::Arm0x80261Vt35c, 1)
    );
    assert_eq!(
        queue_on_event_6f4075b0(0xdead),
        (QueueEventRoute::DefaultEnqueueOrFallback, 1)
    );

    // 完成站 0x6f3f0360 五类落点
    // 1) CGameState[+0x3e0] == 0 早退
    let mut q = QueueSlotStorage::default();
    q.slots_a4[0] = fourcc(b"hfoo");
    q.second_slots_11c[0] = 0x55;
    q.timers_c0[0] = QueueTimerSlot {
        handle_lo: 7,
        handle_hi: 8,
        extra_cc: 0,
    };
    let r1 = complete_station_6f3f0360(
        &mut q,
        &CompleteStationInputs {
            game_state_active_3e0: false,
            family: QueueItemFamily::Train,
            revive_target: None,
            spawn_result: Some(0x9001),
            spawned_unit_flags_64: 0,
            queue_nonempty_after: false,
            retry_remaining_s: 1.0,
        },
    );
    assert_eq!(r1.outcome, CompleteStationOutcome::EarlyExitInactiveGame);
    assert!(!r1.cleared_four_slots);
    assert_eq!(q.slots_a4[0], fourcc(b"hfoo"));
    assert!(r1.ui_refreshed_0x6f3e4860);

    // 2) 研究族 → 清四槽 + RESEARCH_FINISH (0x8024a)
    let mut q2 = q.clone();
    q2.slots_a4[0] = fourcc(b"Rhme");
    let r2 = complete_station_6f3f0360(
        &mut q2,
        &CompleteStationInputs {
            game_state_active_3e0: true,
            family: QueueItemFamily::Research,
            revive_target: None,
            spawn_result: None,
            spawned_unit_flags_64: 0,
            queue_nonempty_after: false,
            retry_remaining_s: 0.0,
        },
    );
    assert_eq!(
        r2.outcome,
        CompleteStationOutcome::ResearchFinished {
            item_id: fourcc(b"Rhme")
        }
    );
    assert_eq!(
        (
            q2.slots_a4[0],
            q2.second_slots_11c[0],
            q2.timers_c0[0].handle_lo,
            q2.timers_c0[0].handle_hi
        ),
        (0, 0, -1, -1)
    );
    assert_eq!(r2.emitted_event.unwrap().key, 0x8024a);
    assert_eq!(r2.emitted_event.unwrap().emitter_va, 0x6f65_ef60);
    assert!(r2.cleared_empty_slot_0x6f3e9500);

    // 3) 训练族落地 → +0x64 |= 0x300 + TRAIN_FINISH (0x80247)
    let mut q3 = q.clone();
    let r3 = complete_station_6f3f0360(
        &mut q3,
        &CompleteStationInputs {
            game_state_active_3e0: true,
            family: QueueItemFamily::Train,
            revive_target: None,
            spawn_result: Some(0x1001),
            spawned_unit_flags_64: 0x10,
            queue_nonempty_after: true,
            retry_remaining_s: 0.0,
        },
    );
    assert_eq!(
        r3.outcome,
        CompleteStationOutcome::TrainLanded {
            item_id: fourcc(b"hfoo"),
            unit_handle: 0x1001,
            unit_flags_64: 0x10 | UNIT_FLAGS_64_LANDED_MASK,
        }
    );
    assert_eq!(r3.emitted_event.unwrap().key, 0x80247);
    assert_eq!(r3.emitted_event.unwrap().emitter_va, 0x6f65_fed0);
    assert!(!r3.cleared_empty_slot_0x6f3e9500);

    // 4) 训练族复活臂 (esi != 0)
    let mut q4 = q.clone();
    q4.slots_a4[0] = fourcc(b"Hpal");
    let r4 = complete_station_6f3f0360(
        &mut q4,
        &CompleteStationInputs {
            game_state_active_3e0: true,
            family: QueueItemFamily::Train,
            revive_target: Some(0x7777),
            spawn_result: Some(0x7777),
            spawned_unit_flags_64: 0,
            queue_nonempty_after: false,
            retry_remaining_s: 0.0,
        },
    );
    assert_eq!(
        r4.outcome,
        CompleteStationOutcome::HeroRevived {
            item_id: fourcc(b"Hpal"),
            hero_handle: 0x7777,
            spawn_handle: 0x7777,
        }
    );

    // 5) 产出失败：不退款，保留槽0 并重排
    let mut q5 = q.clone();
    let r5 = complete_station_6f3f0360(
        &mut q5,
        &CompleteStationInputs {
            game_state_active_3e0: true,
            family: QueueItemFamily::Train,
            revive_target: None,
            spawn_result: None,
            spawned_unit_flags_64: 0,
            queue_nonempty_after: true,
            retry_remaining_s: 0.5,
        },
    );
    assert_eq!(
        r5.outcome,
        CompleteStationOutcome::SpawnFailedRescheduled {
            item_id: fourcc(b"hfoo"),
            timer_restarted: true,
        }
    );
    assert!(!r5.refunded);
    assert!(r5.rescheduled_next_0x6f4193c0);
    assert_eq!(q5.slots_a4[0], fourcc(b"hfoo"));
    assert!(!timer_restart_gate_6f415410(1.0e-7));
    assert!(timer_restart_gate_6f415410(1.0e-6));

    // 排程站 START 三臂 + 人口门 3/7
    let mut qs = QueueSlotStorage::default();
    let s_res = schedule_station_6f4184a0(
        &mut qs,
        QueueItemFamily::Research,
        false,
        0,
        10,
        100,
        30.0,
        0x11,
        0x22,
    );
    assert_eq!(
        (s_res.food_gate_code, s_res.start_event, s_res.event_key),
        (3, ScheduleStartEvent::ResearchStart, 0x80248)
    );
    let s_rev = schedule_station_6f4184a0(
        &mut qs,
        QueueItemFamily::Train,
        true,
        5,
        96,
        100,
        55.0,
        0x11,
        0x22,
    );
    assert_eq!(
        (s_rev.food_gate_code, s_rev.start_event, s_rev.event_key),
        (7, ScheduleStartEvent::HeroReviveStart, 0x80251)
    );
    let s_trn = schedule_station_6f4184a0(
        &mut qs,
        QueueItemFamily::Train,
        false,
        2,
        10,
        100,
        20.0,
        0x11,
        0x22,
    );
    assert_eq!(
        (s_trn.food_gate_code, s_trn.start_event, s_trn.event_key),
        (3, ScheduleStartEvent::TrainStart, 0x80245)
    );

    // 取消站全额退款 + 越界门
    let mut eco = Economy::default();
    eco.ledger(0).own_slot = 0;
    let mut eco_notes = Vec::new();
    let mut qc = QueueSlotStorage::default();
    qc.slots_a4[0] = fourcc(b"hfoo");
    assert!(cancel_full_refund_6f3dd7e0(
        &mut qc,
        7,
        QueueItemFamily::Train,
        true,
        CostPair {
            gold: 135,
            lumber: 0
        },
        0,
        &mut eco,
        &mut eco_notes,
    )
    .is_none());
    let cr = cancel_full_refund_6f3dd7e0(
        &mut qc,
        0,
        QueueItemFamily::Train,
        true,
        CostPair {
            gold: 135,
            lumber: 20,
        },
        0,
        &mut eco,
        &mut eco_notes,
    )
    .unwrap();
    assert_eq!((cr.refunded_gold, cr.refunded_lumber), (135, 20));
    assert_eq!(cr.emitted_event.unwrap().key, 0x80246);
    assert_eq!(eco.peek(0).unwrap().gold, 1350);
    assert_eq!(eco.peek(0).unwrap().lumber, 200);

    // 11 座生产事件发射站表 + 虚表长度 + U-PO1..3
    assert_eq!(prod_events::PROD_EVENT_EMITTERS.len(), 11);
    for e in prod_events::PROD_EVENT_EMITTERS {
        assert_eq!(e.key, prod_events::EVENT_KEY_BASE + e.enum_id);
        assert_eq!(
            prod_events::emitter_by_key(e.key).unwrap().emitter_va,
            e.emitter_va
        );
    }
    assert_eq!(ProdEventKind::TrainFinish.event_key(), Some(0x80247));
    assert_eq!(
        ProdEventKind::ResearchFinish.emitter_va(),
        Some(0x6f65_ef60)
    );
    assert_eq!(prod_vtable_bounds::VT_CABILITY_QUEUE_MIN_LEN, 0x368);
    assert_eq!(PO1_UNRESOLVED.len(), 3);
}

#[test]
fn t2_a7_attack_36_true_byte_vectors() {
    // Q1_A1: FUN_6f17a710 hash_4cc 6 组真字节向量
    assert_eq!(HASH_4CC_LUT[0], 0x98aa_3d0c);
    assert_eq!(hash_4cc(fourcc(b"hfoo")), 0xa526_b637);
    assert_eq!(hash_4cc(fourcc(b"Hpal")), 0xfb0c_865b);
    assert_eq!(hash_4cc(fourcc(b"ewsp")), 0xe9f5_c761);
    assert_eq!(hash_4cc(fourcc(b"uaco")), 0x48e5_d3df);
    assert_eq!(hash_4cc(fourcc(b"Abgm")), 0x3d6b_4db1);
    assert_eq!(hash_4cc(0), 0x7fed_7fed);

    // Q1_A2: UnitUIDef(128) & AbilityUIDef(32) 仅以 4cc 查表 + 惰建 6 组
    let mut u_cache = UnitUIDefCache::<u32>::new();
    assert_eq!(u_cache.bucket_count(), UNIT_UI_DEF_BUCKETS);
    assert_eq!(
        u_cache.lookup_or_init(fourcc(b"hfoo"), |_| 0x1000_0070),
        (&0x1000_0070, true)
    );
    assert_eq!(
        u_cache.lookup_or_init(fourcc(b"hfoo"), |_| 0),
        (&0x1000_0070, false)
    );
    assert_eq!(
        u_cache.lookup_or_init(fourcc(b"Hpal"), |_| 0x1000_00b0),
        (&0x1000_00b0, true)
    );
    assert_eq!(u_cache.lazy_init_count(), 2);

    let mut a_cache = AbilityUIDefCache::<u32>::new();
    assert_eq!(a_cache.bucket_count(), ABILITY_UI_DEF_BUCKETS);
    assert_eq!(
        a_cache.lookup_or_init(fourcc(b"Abgm"), |_| 0x1000_0550),
        (&0x1000_0550, true)
    );
    assert_eq!(
        a_cache.lookup_or_init(fourcc(b"Abgm"), |_| 0),
        (&0x1000_0550, false)
    );
    assert_eq!(
        a_cache.lookup_or_init(fourcc(b"Aaha"), |_| 0x1000_0590),
        (&0x1000_0590, true)
    );
    assert_eq!(a_cache.lazy_init_count(), 2);

    // Q1_A3: byte33 极性 8 组真字节边界
    for (b33, exp_bits) in [
        (0x41u8, 0x5550_0000u32),
        (0x48, 0x5550_0000),
        (0x5a, 0x5550_0000),
        (0x40, 0x5590_0000),
        (0x5b, 0x5590_0000),
        (0x68, 0x5590_0000),
        (0x00, 0x5590_0000),
        (0xff, 0x5590_0000),
    ] {
        let bits = attack_bits_assemble(&AttackBitsInputs {
            obj_type_id: UNIT_CLASS_TYPE_ID,
            first_letter_33: b33,
            ..AttackBitsInputs::default()
        });
        assert_eq!(bits, exp_bits, "b33={b33:#x}");
        assert_eq!(
            bits & 0x00c0_0000,
            if matches!(b33, b'A'..=b'Z') {
                TARGET_HERO
            } else {
                TARGET_NONHERO
            }
        );
    }

    // Q1_A4: FUN_6f6bd110 弹道发射编排 6 组真字节向量
    let agl = OwnerAgileHandle {
        tag_0c: FOURCC_AGILE_TAG,
        weak_14: 0xaaaa_1111,
        weak_18: 0xbbbb_2222,
        hidden_20: 0,
    };
    assert!(cast_to_live_unit_6f667a80(FOURCC_AGILE_TAG, 0, true, true));
    assert!(!cast_to_live_unit_6f667a80(0x1234_5678, 0, true, true));

    let mk_bits = |b33: u8, dead: bool, is_unit: bool| AttackBitsInputs {
        obj_type_id: if is_unit {
            UNIT_CLASS_TYPE_ID
        } else {
            0x1111_1111
        },
        first_letter_33: b33,
        flags_5c: if dead { 0x100 } else { 0 },
        vt_114: 0x12,
        ..AttackBitsInputs::default()
    };

    let p1 = launch_projectile_6f6bd110(&ProjectileLaunchInputs {
        owner_obj: Some(agl),
        target_bits: mk_bits(b'H', false, true),
        target_is_cunit: true,
        target_owner_slot: 3,
        cunit_field_5c: 1,
        cunit_field_60: 2,
        non_unit_6f6364c0: 0x3344_5566,
        target_vt_170: -2,
        arg4_word_4a: 9,
    });
    assert_eq!(
        (p1.weak_handle_20, p1.weak_handle_24),
        (0xaaaa_1111, 0xbbbb_2222)
    );
    assert_eq!(p1.bits_58, 0x5550_0000);
    assert_eq!(p1.field_40, -2);
    assert_eq!(p1.dword_48() >> 16, 9);
    assert_eq!(p1.vt_40_launch_calls, 1);

    let p2 = launch_projectile_6f6bd110(&ProjectileLaunchInputs {
        owner_obj: Some(OwnerAgileHandle {
            tag_0c: 0x1234_5678,
            ..agl
        }),
        target_bits: mk_bits(b'h', false, true),
        target_is_cunit: true,
        target_owner_slot: 3,
        cunit_field_5c: 0,
        cunit_field_60: 0,
        non_unit_6f6364c0: 0x3344_5566,
        target_vt_170: 0,
        arg4_word_4a: 5,
    });
    assert_eq!(
        (p2.weak_handle_20, p2.weak_handle_24),
        (0xffff_ffff, 0xffff_ffff)
    );
    assert_eq!(p2.field_40, 1);

    let p3 = launch_projectile_6f6bd110(&ProjectileLaunchInputs {
        owner_obj: None,
        target_bits: mk_bits(b'h', false, true),
        target_is_cunit: true,
        target_owner_slot: 3,
        cunit_field_5c: 0,
        cunit_field_60: 0,
        non_unit_6f6364c0: 0x3344_5566,
        target_vt_170: -3,
        arg4_word_4a: 2,
    });
    assert_eq!(p3.weak_handle_20, 0xffff_ffff);
    assert_eq!(p3.bits_58, 0x5590_0000);
    assert_eq!(p3.field_40, -3);

    let p4 = launch_projectile_6f6bd110(&ProjectileLaunchInputs {
        owner_obj: Some(agl),
        target_bits: mk_bits(b'H', true, true),
        target_is_cunit: true,
        target_owner_slot: 3,
        cunit_field_5c: 0,
        cunit_field_60: 0,
        non_unit_6f6364c0: 0x3344_5566,
        target_vt_170: 5,
        arg4_word_4a: 3,
    });
    assert_eq!(p4.bits_58, 0x5550_0000);
    assert_eq!(p4.field_40, 1);

    let p5 = launch_projectile_6f6bd110(&ProjectileLaunchInputs {
        owner_obj: Some(agl),
        target_bits: mk_bits(b'h', false, false),
        target_is_cunit: false,
        target_owner_slot: 3,
        cunit_field_5c: 99,
        cunit_field_60: 99,
        non_unit_6f6364c0: 0x3344_5566,
        target_vt_170: 0,
        arg4_word_4a: 4,
    });
    assert_eq!(
        (p5.word_48_lo, p5.field_5c, p5.field_60),
        (0x0400, 0, 0x3344_5566)
    );

    let p6 = launch_projectile_6f6bd110(&ProjectileLaunchInputs {
        owner_obj: Some(agl),
        target_bits: mk_bits(b'Z', false, true),
        target_is_cunit: true,
        target_owner_slot: 3,
        cunit_field_5c: 0,
        cunit_field_60: 0,
        non_unit_6f6364c0: 0x3344_5566,
        target_vt_170: -2,
        arg4_word_4a: 11,
    });
    assert_eq!((p6.bits_58, p6.word_48_lo), (0x5550_0000, 3));

    // Q1_A5: 0x6f47efd0 & 0x6f47f220 4 组真字节向量 + 八臂表 + MiscData + 四宿主 29 站
    let efd1 = execute_post_efd0(&ExecutePostEfd0Src {
        field_0c: 0x11,
        val_10: 50.0,
        field_14: 0x22,
        val_18: 12.5,
        field_1c: 0x33,
        field_20: 0x44,
    });
    assert!((efd1.diff_44 - 37.5).abs() < 1e-4);
    assert_eq!(
        (efd1.field_3c, efd1.field_40, efd1.field_58, efd1.field_60),
        (0x22, 0x33, 0x44, 0x11)
    );
    assert!((efd1.val_48 - 12.5).abs() < 1e-4);
    let efd2 = execute_post_efd0(&ExecutePostEfd0Src {
        val_10: 10.0,
        val_18: 25.0,
        field_0c: 0,
        field_14: 0,
        field_1c: 0,
        field_20: 0,
    });
    assert!((efd2.diff_44 - (-15.0)).abs() < 1e-4);

    let sp1 = execute_post_f220(Some(&ExecuteSplashF220Src {
        flags_20: 0xaa55,
        area_full_28: 100.0,
        area_med_30: 200.0,
        area_small_38: 300.0,
        factor_med_40: 0.5,
        factor_small_48: 0.25,
    }));
    assert_eq!(sp1.flags_00, 0xaa55);
    assert_eq!(
        (
            sp1.area_full_0c,
            sp1.area_med_10,
            sp1.area_small_14,
            sp1.factor_med_04,
            sp1.factor_small_08
        ),
        (100.0, 200.0, 300.0, 0.5, 0.25)
    );
    let sp0 = execute_post_f220(None);
    assert_eq!(
        (
            sp0.flags_00,
            sp0.factor_med_04,
            sp0.factor_small_08,
            sp0.area_full_0c,
            sp0.area_med_10,
            sp0.area_small_14
        ),
        (0, 0.0, 0.0, 0.0, 0.0, 0.0)
    );
    assert_eq!(EXECUTE_8_ARMS.len(), 8);
    assert_eq!(execute_arm_va(5), Some(0x6f47_73c9));
    assert_eq!(
        FOUR_HOSTS_CALLER_COUNTS
            .iter()
            .map(|&(_, n)| n)
            .sum::<usize>(),
        29
    );

    let misc = AttackMiscData {
        magic_immunes_resist_damage: 1,
        allow_multi_bounce: 1,
        low_gold_amount: 1500,
    };
    assert_eq!(
        misc.read_int_6f02a380(
            misc_data_keys::SECTION_MISC,
            misc_data_keys::KEY_MAGIC_IMMUNES_RESIST_DAMAGE
        ),
        Some(1)
    );
    assert_eq!(
        misc.read_int_6f02a380(
            misc_data_keys::SECTION_MISC,
            misc_data_keys::KEY_ALLOW_MULTI_BOUNCE
        ),
        Some(1)
    );
    assert!(misc.magic_immunes_resist_damage_enabled() && misc.allow_multi_bounce_enabled());

    // Q1_A6: CGameState ALLIANCE_PASSIVE(+0x38) & ALLIANCE_SHARED_SPELLS(+0x78) 6 组解耦向量
    let mut al = CGameStateAllianceTable::default();
    al.set_passive(0, 1, true);
    al.set_shared_spells(1, 0, true);
    assert_eq!(al.check_alliance_passive_6f1c4fe0(0, 1), 1);
    assert_eq!(al.check_alliance_shared_spells_6f1ccfd0(0, 1), 0);
    assert_eq!(al.check_alliance_passive_6f1c4fe0(1, 0), 0);
    assert_eq!(al.check_alliance_shared_spells_6f1ccfd0(1, 0), 1);
    assert_eq!(al.check_alliance_passive_6f1c4fe0(0, 2), 0);
    assert_eq!(al.check_alliance_shared_spells_6f1ccfd0(1, 3), 0);
    assert!(al.get_player_alliance(0, 1, ALLIANCE_TYPE_PASSIVE));
    assert!(al.get_player_alliance(1, 0, ALLIANCE_TYPE_SHARED_SPELLS));

    let side = GateConsultSide::from_alliance_table(1, GLOBAL_CGAMESTATE_6FBE4238, &al, 0, 1);
    let checks = ConsultChecks::from_alliance_table(GLOBAL_CGAMESTATE_6FBE4238, &al, 0, 1);
    assert_eq!(
        (side.check_a, side.check_b),
        (checks.check_a, checks.check_b)
    );
    let call = gate_consult(
        &GateConsultArgs {
            ecx: 0,
            edx: 0,
            stack: [0, 0, 1],
        },
        &side,
    );
    assert_eq!(call.result.code, 0x87);
}

#[test]
fn t3_h1_h4_harvest_46_true_byte_vectors() {
    assert_eq!(HARVEST_GOLDMINE_RTTI.len(), 12);

    // Q2_B1: FUN_6f668e40 单位种族查表 5 组
    let races = UnitRaceTable::with_standard_workers();
    assert_eq!(races.lookup_6f668e40(fourcc(b"hpea")), unit_race::HUMAN);
    assert_eq!(races.lookup_6f668e40(fourcc(b"opeo")), unit_race::ORC);
    assert_eq!(races.lookup_6f668e40(fourcc(b"uaco")), unit_race::UNDEAD);
    assert_eq!(races.lookup_6f668e40(fourcc(b"ewsp")), unit_race::NIGHT_ELF);
    assert_eq!(races.lookup_6f668e40(fourcc(b"xxxx")), unit_race::UNKNOWN);

    // Q2_B2: CAbilityBlightedGoldMine::vt+0x2f4 (0x6f4a0440) 5 组
    let mut abgm = PossessedGoldMineState::new_blighted(2, 5, 12_500, 10, 1.0, Some(0x8801));
    assert_eq!(
        abgm.can_harvest_blighted_6f4a0440(unit_race::HUMAN, 2),
        mine_check_ret::NOT_UNDEAD
    );
    assert_eq!(
        abgm.can_harvest_blighted_6f4a0440(unit_race::UNDEAD, 5),
        mine_check_ret::NOT_OWNER_OR_ALLY
    );
    abgm.unsummoning = true;
    assert_eq!(
        abgm.can_harvest_blighted_6f4a0440(unit_race::UNDEAD, 2),
        mine_check_ret::UNSUMMONING
    );
    abgm.unsummoning = false;
    assert_eq!(
        abgm.can_harvest_blighted_6f4a0440(unit_race::UNDEAD, 2),
        mine_check_ret::OK
    );
    abgm.silenced_count_3c = 1;
    assert_eq!(
        abgm.can_harvest_blighted_6f4a0440(unit_race::UNDEAD, 2),
        mine_check_ret::OK
    );

    // Q2_B3: CAbilityEntangledGoldMine::vt+0x2f4 (0x6f528100) 4 组
    let aegm = PossessedGoldMineState::new_entangled(2, 5, 12_500, 10, 1.0, Some(0x8802));
    assert_eq!(
        aegm.can_harvest_entangled_6f528100(unit_race::HUMAN, fourcc(b"hpea"), 2),
        0x21
    );
    assert_eq!(
        aegm.can_harvest_entangled_6f528100(unit_race::NIGHT_ELF, fourcc(b"earc"), 2),
        0x23
    );
    assert_eq!(
        aegm.can_harvest_entangled_6f528100(unit_race::NIGHT_ELF, FOURCC_EWSP, 5),
        0x2b
    );
    assert_eq!(
        aegm.can_harvest_entangled_6f528100(unit_race::NIGHT_ELF, FOURCC_EWSP, 2),
        0
    );

    // Q2_B4: CAbilityGoldMine::vt+0x2f4 (0x6f5ac320) 7 组
    let mut agld = GoldMineState::default();
    agld.under_construction = true;
    assert_eq!(agld.check_harvester_6f5ac320(1, |_, _| false, |_| 0), 0x31);
    agld.under_construction = false;
    agld.silenced_count_3c = 1;
    assert_eq!(agld.check_harvester_6f5ac320(1, |_, _| false, |_| 0), 0xdd);
    agld.silenced_count_3c = 0;
    agld.occupier_slot_ac = PLAYER_NEUTRAL_PASSIVE;
    assert_eq!(agld.check_harvester_6f5ac320(1, |_, _| false, |_| 0), 0);
    agld.occupier_slot_ac = 2;
    assert_eq!(
        agld.check_harvester_6f5ac320(PLAYER_NEUTRAL_PASSIVE, |_, _| false, |_| 0),
        0
    );
    assert_eq!(
        agld.check_harvester_6f5ac320(3, |a, b| (a == 2 && b == 3) || (a == 3 && b == 2), |_| 0),
        0
    );
    assert_eq!(
        agld.check_harvester_6f5ac320(3, |a, b| a == 2 && b == 3, |_| 0),
        0x2b
    );
    agld.possessing_mine = Some(0x9001);
    assert_eq!(
        agld.check_harvester_6f5ac320(3, |_, _| false, |_| 0x77),
        0x77
    );

    // Q2_B5: IsFull & SetRate 5 槽（含 min(slk, 8) 钳位 + 1/5 软浮点精确 5.0000005）6 组
    assert_eq!(
        PossessedGoldMineState::new_blighted(2, 12, 1000, 10, 1.0, None).max_miners,
        8
    );
    let mut pm = PossessedGoldMineState::new_blighted(2, 5, 12_500, 10, 1.0, Some(0x9002));
    for uid in 1..=4 {
        assert!(pm.add_miner(uid).is_some());
    }
    assert!(!pm.is_full_6f4cc0e0());
    assert!(pm.add_miner(5).is_some());
    assert!(pm.is_full_6f4cc0e0());
    assert_eq!(pm.set_rate_6f4cbe90(0.0), SetRateOutcome::Stopped);
    match pm.set_rate_6f4cbe90(0.2) {
        SetRateOutcome::Armed {
            effective_interval_s,
        } => {
            assert!((effective_interval_s - 5.0).abs() < 1e-4);
            assert_eq!(effective_interval_s, f32::from_bits(0x40a0_0001));
        }
        other => panic!("unexpected {other:?}"),
    }
    assert_eq!(
        pm.set_rate_6f4cbe90(1.0),
        SetRateOutcome::Armed {
            effective_interval_s: 1.0
        }
    );
    pm.gold_remaining = 0;
    assert_eq!(pm.set_rate_6f4cbe90(1.0), SetRateOutcome::DepletedNoop);

    // Q2_B6: OnGoldTick + TakeGold 6 组 + 反召唤驱逐 + 死矿恢复 + 小精灵采木
    let mut eco = Economy::default();
    eco.ledger(2).own_slot = 2;
    let mut en = Vec::new();
    let mut pm2 = PossessedGoldMineState::new_blighted(2, 5, 12_500, 10, 1.0, Some(0x7001));
    let t1 = pm2.on_gold_tick_6f4d22f0(1500, false, &mut eco, &mut en);
    assert_eq!(
        (
            t1.gold_remaining,
            t1.credited_gold,
            t1.rearmed,
            t1.low_gold_alert_0xdf
        ),
        (12_490, 10, true, false)
    );
    assert_eq!(eco.peek(2).unwrap().gold, 100);

    pm2.gold_remaining = 1505;
    let t2 = pm2.on_gold_tick_6f4d22f0(1500, false, &mut eco, &mut en);
    assert_eq!(
        (t2.gold_remaining, t2.low_gold_alert_0xdf, t2.credited_gold),
        (1495, true, 10)
    );

    // 反召唤驱逐 + 有残金死矿恢复原矿
    pm2.add_miner(101);
    pm2.add_miner(102);
    assert_eq!(pm2.on_unsummon_buns_6f49d090(), vec![101, 102]);
    assert_eq!(
        pm2.on_mine_death_6f4ab0b0(),
        MineDeathOutcome::UnderlyingRestored {
            unit_id: 0x7001,
            remaining_gold: 1495
        }
    );

    // 矿尽 0xde + 'Buns' 爆矿 + 同步摧毁原矿
    pm2.gold_remaining = 10;
    let t3 = pm2.on_gold_tick_6f4d22f0(1500, false, &mut eco, &mut en);
    assert_eq!(
        (
            t3.gold_remaining,
            t3.depleted_alert_0xde,
            t3.collapsed,
            t3.collapse_unsummon_buns,
            t3.stopped_timer
        ),
        (0, true, true, true, true)
    );
    assert_eq!(
        pm2.on_mine_death_6f4ab0b0(),
        MineDeathOutcome::UnderlyingDestroyed { unit_id: 0x7001 }
    );

    // 中立 0xf 跳过
    let mut pm_neu =
        PossessedGoldMineState::new_blighted(PLAYER_NEUTRAL_PASSIVE, 5, 5000, 10, 1.0, None);
    let tn = pm_neu.on_gold_tick_6f4d22f0(1500, false, &mut eco, &mut en);
    assert!((tn.skipped_neutral, tn.credited_gold, tn.gold_remaining) == (true, 0, 5000));

    // 普通金矿 TakeGold 钳位与归零杀矿
    let mut gm = GoldMineState {
        gold_remaining: 100,
        ..GoldMineState::default()
    };
    let tk1 = gm.take_gold_6f5c8d80(10);
    assert_eq!((tk1.taken, tk1.remaining, tk1.mine_killed), (10, 90, false));
    gm.gold_remaining = 7;
    let tk2 = gm.take_gold_6f5c8d80(10);
    assert_eq!((tk2.taken, tk2.remaining, tk2.mine_killed), (7, 0, true));

    // H2: NE 小精灵周期直入木、不伤树、不返城
    let mut wisp = WispLumberHarvestState {
        owner: 2,
        lumber_per_tick_1a4: 5,
        duration_s: 8.0,
        range: 128.0,
        target_tree: Some(0x3001),
        timer_armed_0xd01c1: false,
    };
    let wr = wisp.on_lumber_tick_6f592140(&mut eco, &mut en);
    assert_eq!(
        (
            wr.credited_lumber,
            wr.tree_damaged,
            wr.returned_to_hall,
            wr.rearmed_0xd01c1
        ),
        (5, false, false, true)
    );
    assert_eq!(eco.peek(2).unwrap().lumber, 50);

    // Q2_B7: AddGoldCap/AddLumberCap 非零门 4 组 + SLK 装载 + 0x40000000 后摇锁
    let (mut gc, mut lc) = (10, 10);
    assert!(add_gold_cap_6f3de190(&mut gc, 5) && gc == 15);
    assert!(add_lumber_cap_6f3de1c0(&mut lc, 10) && lc == 20);
    let (mut gc0, mut lc0) = (0, 0);
    assert!(!add_gold_cap_6f3de190(&mut gc0, 5) && gc0 == 0);
    assert!(!add_lumber_cap_6f3de1c0(&mut lc0, 10) && lc0 == 0);

    let mut hu = HarvestUnit::default();
    hu.apply_slk_load_data(&HarvestSlkData {
        data_a_tree_dmg: 1,
        data_b_lumber_cap: 10,
        data_c_gold_cap: 10,
        area_18c: 900.0,
        dur_1d4: 1.1,
        rng: 128.0,
    });
    assert!(hu.add_lumber_cap(10) && hu.lumber_cap == 20);
    assert!(hu.can_switch_target());
    hu.lock_backswing_0x40000000();
    assert!(!hu.can_switch_target());
    hu.unlock_backswing_0x40000000();
    assert!(hu.can_switch_target());

    // Q2_B8: AcolyteHarvest::CheckTarget 5 组 + CheckTreeTarget 4 组
    assert_eq!(
        acolyte_check_target_6f3df040(false, 0, true, false, false),
        0xdd
    );
    assert_eq!(
        acolyte_check_target_6f3df040(true, 0, false, false, false),
        0x28
    );
    assert_eq!(
        acolyte_check_target_6f3df040(true, 0, true, false, true),
        0x2a
    );
    assert_eq!(
        acolyte_check_target_6f3df040(true, 0, true, false, false),
        0
    );
    assert_eq!(
        acolyte_check_target_6f3df040(true, 0, true, true, false),
        0xb0
    );

    assert_eq!(
        check_tree_target_6f3e1ec0(&DestructableTreeFace {
            target_bits_114: 0,
            is_dead_13c: false,
            flags_20: 0,
            filter_ret: 0
        }),
        0xdd
    );
    assert_eq!(
        check_tree_target_6f3e1ec0(&DestructableTreeFace {
            target_bits_114: TARGET_TREE_BIT,
            is_dead_13c: true,
            flags_20: 0,
            filter_ret: 0
        }),
        0xdd
    );
    assert_eq!(
        check_tree_target_6f3e1ec0(&DestructableTreeFace {
            target_bits_114: TARGET_TREE_BIT,
            is_dead_13c: false,
            flags_20: TREE_NO_LUMBER_BIT,
            filter_ret: 0
        }),
        0x2e
    );
    assert_eq!(
        check_tree_target_6f3e1ec0(&DestructableTreeFace {
            target_bits_114: TARGET_TREE_BIT,
            is_dead_13c: false,
            flags_20: 0,
            filter_ret: 0
        }),
        0
    );
}
