//! E-0342 槽状态装填（`FUN_6f282510`）定向验收：9B 槽记录带 → 产品玩家读域。
//!
//! 覆盖：`SlotRecord9B` 原版 9B 记录向量、Open/Closed/已占用/人/AI/未匹配人/
//! 观察者分支、gate 拒零写、观察者尾覆盖逆序、无效句柄、`GetPlayerController`
//! 独立读写、资源数值表零溢写，以及 `PLAYING→LEFT` 的 `RemovePlayer` 写站与
//! 触发时点（fire/动作期间仍 PLAYING，站收尾写 2）。

#![allow(dead_code)]

#[path = "../src/script_runtime/compiler.rs"]
mod compiler;

use compiler::{compile_unit, CompileOptions, SourceFile};
use war3::glue::teamsetup::SlotRecord9B;
use war3::jass::stream::load_stream;
use war3::script_runtime::boot::{self, CompiledProgram};
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::{
    SlotRecordBand, SlotRecordBandApply, SlotRecordBandBranch, TickExecCore, TickExecDomain,
    PLAYER_HANDLE_BASE, PLAYER_ID_UNMATCHED, PLAYER_SLOT_STATE_EMPTY, PLAYER_SLOT_STATE_LEFT,
    PLAYER_SLOT_STATE_PLAYING,
};
use war3::script_runtime::trigger_events::KEY_PLAYER_DEFEAT;
use war3::world_runtime::player_trig_geom::clamp_handicap;

fn i(v: i32) -> Slot {
    Slot {
        kind: war3::jass::slot_kind::INTEGER,
        value: v,
    }
}

fn b(v: bool) -> Slot {
    Slot {
        kind: war3::jass::slot_kind::BOOLEAN,
        value: v as i32,
    }
}

fn player(slot: i32) -> Slot {
    i(PLAYER_HANDLE_BASE + slot)
}

fn call(core: &mut TickExecCore, name: &str, args: &[Slot]) -> Slot {
    core.try_call(name, args).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn int(core: &mut TickExecCore, name: &str, args: &[Slot]) -> i32 {
    call(core, name, args).value
}

fn real_bits(core: &mut TickExecCore, name: &str, args: &[Slot]) -> u32 {
    call(core, name, args).value as u32
}

/// 原版 9 字节槽记录字段序：player_id, download_percent, slot_status,
/// is_computer, team, color, race, ai_difficulty, handicap。
fn rec(
    player_id: u8,
    slot_status: u8,
    is_computer: u8,
    team: u8,
    color: u8,
    race: u8,
    ai_difficulty: u8,
    handicap: u8,
) -> SlotRecord9B {
    SlotRecord9B {
        player_id,
        download_percent: 0xff,
        slot_status,
        is_computer,
        team,
        color,
        race,
        ai_difficulty,
        handicap,
    }
}

#[test]
fn slot_record_9b_original_field_vector() {
    // E-0321 原始 9B 字段序：decode/encode 逐字节往返；rec[4]==0x0c 为观战哨兵。
    let raw = [7, 100, 2, 0, 1, 3, 0x42, 0, 75];
    let record = SlotRecord9B::decode(raw);
    assert_eq!(record.player_id, 7);
    assert_eq!(record.download_percent, 100);
    assert_eq!(record.slot_status, 2);
    assert_eq!(record.is_computer, 0);
    assert_eq!(record.team, 1);
    assert_eq!(record.color, 3);
    assert_eq!(record.race, 0x42);
    assert_eq!(record.ai_difficulty, 0);
    assert_eq!(record.handicap, 75);
    assert_eq!(record.encode(), raw);
    assert!(!record.is_observer_slot());

    let observer = SlotRecord9B::decode([3, 0xff, 2, 1, 0x0c, 2, 0x40, 1, 90]);
    assert!(observer.is_observer_slot());
    assert_eq!(observer.encode(), [3, 0xff, 2, 1, 0x0c, 2, 0x40, 1, 90]);
}

#[test]
fn slot_record_band_projects_all_branches_into_existing_player_reads() {
    let mut core = TickExecCore::new();
    // 资源数值表（GetPlayerState/SetPlayerState）先有值：投影后必须原样保留，
    // 且不新增任何资源格（TickExecCore.player_states 不是槽状态承载）。
    call(&mut core, "SetPlayerState", &[player(2), i(1), i(500)]);
    assert_eq!(core.player_states().len(), 1);

    // slot4 预置可读属性 + 旧桶，用于验证未匹配人 EMPTY 只写状态/摘桶。
    {
        let state = core.map_host_mut().players_state.entry(4).or_default();
        state.controller = 2;
        state.color = 4;
        state.race_flags = 0x08;
        state.team = Some(1);
    }
    core.map_host_mut().ai_difficulties.insert(4, 1);
    core.player_trig_geom_mut().players.slot_mut(4).handicap = 0.5;
    // slot2 预置 bit6（USER_SELECTABLE）：非空写 race 时 bit6 保留旧值。
    call(&mut core, "SetPlayerRaceSelectable", &[player(2), b(true)]);

    let band = SlotRecordBand {
        records: vec![
            // k0 slot0 Open（status=0，即使 lookup 命中也是 EMPTY）
            rec(1, 0, 0, 0, 1, 1, 0, 100),
            // k1 slot1 Closed（status=1）
            rec(2, 1, 0, 1, 2, 2, 1, 100),
            // k2 slot2 Occupied 人（matched=2），race=0x42（余位+bit6）
            rec(3, 2, 0, 1, 5, 0x42, 0, 85),
            // k3 slot3 Occupied AI（不查玩家表），难度 INSANE=2，handicap=0→钳 0.01
            rec(99, 2, 1, 2, 7, 4, 2, 0),
            // k4 slot4 Occupied 人但 player_lookup 未匹配（无 7）→ EMPTY
            rec(7, 2, 0, 1, 4, 8, 1, 100),
            // k5 slot5 Occupied 观察者（team=0x0c）
            rec(4, 2, 0, 0x0c, 3, 0x20, 1, 100),
        ],
        slots: vec![0, 1, 2, 3, 4, 5],
        active_count: 6,
        capacity: 6,
        band_count: 6,
        player_lookup: [(1, 0), (2, 1), (3, 2), (4, 3)].into_iter().collect(),
    };
    let report = core.apply_slot_record_band(&band);
    assert!(report.applied);
    let branches: Vec<SlotRecordBandBranch> =
        report.entries.iter().map(|e| e.branch).collect();
    use SlotRecordBandBranch::*;
    assert_eq!(
        branches,
        vec![Empty, Empty, Playing, Playing, Empty, ObserverOverride]
    );
    assert_eq!(
        report
            .entries
            .iter()
            .map(|e| (e.record_index, e.slot, e.slot_state))
            .collect::<Vec<_>>(),
        vec![
            (0, 0, PLAYER_SLOT_STATE_EMPTY),
            (1, 1, PLAYER_SLOT_STATE_EMPTY),
            (2, 2, PLAYER_SLOT_STATE_PLAYING),
            (3, 3, PLAYER_SLOT_STATE_PLAYING),
            (4, 4, PLAYER_SLOT_STATE_EMPTY),
            (5, 5, PLAYER_SLOT_STATE_LEFT),
        ]
    );
    assert_eq!(report.observer_override_order, vec![5]);

    // —— slot0/slot1：Open/Closed → EMPTY，未写属性域（controller 缺省 5）。——
    for slot in [0, 1] {
        assert_eq!(
            int(&mut core, "GetPlayerSlotState", &[player(slot)]),
            PLAYER_SLOT_STATE_EMPTY
        );
        assert_eq!(int(&mut core, "GetPlayerController", &[player(slot)]), 5);
        assert_eq!(int(&mut core, "GetPlayerColor", &[player(slot)]), 0);
        assert_eq!(int(&mut core, "GetAIDifficulty", &[player(slot)]), 0);
        assert_eq!(
            real_bits(&mut core, "GetPlayerHandicap", &[player(slot)]),
            1.0f32.to_bits()
        );
        assert!(!core.player_observer(slot));
    }

    // —— slot2：已占用人（matched）→ PLAYING + 全属性。——
    assert_eq!(
        int(&mut core, "GetPlayerSlotState", &[player(2)]),
        PLAYER_SLOT_STATE_PLAYING
    );
    assert_eq!(int(&mut core, "GetPlayerController", &[player(2)]), 0);
    assert_eq!(int(&mut core, "GetPlayerColor", &[player(2)]), 5);
    assert_eq!(int(&mut core, "GetPlayerTeam", &[player(2)]), 1);
    assert_eq!(int(&mut core, "GetAIDifficulty", &[player(2)]), 0);
    // race_flags：bit6 取旧值保留（预置 1），余位=rec[6]=0x42 → 0x42。
    assert_eq!(core.map_host().players_state[&2].race_flags, 0x42);
    assert_eq!(int(&mut core, "IsPlayerRacePrefSet", &[player(2), i(2)]), 1);
    assert_eq!(int(&mut core, "IsPlayerRacePrefSet", &[player(2), i(4)]), 0);
    let expect_handicap = clamp_handicap(85.0f32 * 0.01f32);
    assert_eq!(
        real_bits(&mut core, "GetPlayerHandicap", &[player(2)]),
        expect_handicap.to_bits()
    );
    assert!(core.player_trig_geom().players.slot_or_default(2).on_score_screen);

    // —— slot3：AI（lookup 未含 99 也非 EMPTY）→ controller=1 + 难度 2。——
    assert_eq!(
        int(&mut core, "GetPlayerSlotState", &[player(3)]),
        PLAYER_SLOT_STATE_PLAYING
    );
    assert_eq!(int(&mut core, "GetPlayerController", &[player(3)]), 1);
    assert_eq!(int(&mut core, "GetPlayerColor", &[player(3)]), 7);
    assert_eq!(int(&mut core, "GetPlayerTeam", &[player(3)]), 2);
    assert_eq!(int(&mut core, "GetAIDifficulty", &[player(3)]), 2);
    // 旧 race_flags=0 → (0^4)&0x40^4 = 4。
    assert_eq!(core.map_host().players_state[&3].race_flags, 0x04);
    assert_eq!(
        real_bits(&mut core, "GetPlayerHandicap", &[player(3)]),
        clamp_handicap(0.0f32 * 0.01f32).to_bits(),
        "rec[8]=0→0.0 钳到下界 0.01"
    );

    // —— slot4：未匹配人 → EMPTY；只写状态/摘桶，不写其余属性。——
    assert_eq!(
        int(&mut core, "GetPlayerSlotState", &[player(4)]),
        PLAYER_SLOT_STATE_EMPTY
    );
    assert_eq!(int(&mut core, "GetPlayerController", &[player(4)]), 2);
    assert_eq!(int(&mut core, "GetPlayerColor", &[player(4)]), 4);
    assert_eq!(int(&mut core, "GetPlayerTeam", &[player(4)]), 0, "旧桶摘除");
    assert_eq!(core.map_host().players_state[&4].race_flags, 0x08);
    assert_eq!(int(&mut core, "GetAIDifficulty", &[player(4)]), 1);
    assert_eq!(
        real_bits(&mut core, "GetPlayerHandicap", &[player(4)]),
        0.5f32.to_bits()
    );

    // —— slot5：观察者 → 记录循环先写 PLAYING，尾段逆序覆盖 LEFT(2)。——
    assert_eq!(
        int(&mut core, "GetPlayerSlotState", &[player(5)]),
        PLAYER_SLOT_STATE_LEFT
    );
    assert_eq!(int(&mut core, "GetPlayerController", &[player(5)]), 0);
    assert_eq!(int(&mut core, "GetPlayerColor", &[player(5)]), 3);
    assert_eq!(int(&mut core, "GetPlayerTeam", &[player(5)]), 0, "观察者不归桶");
    assert_eq!(int(&mut core, "GetAIDifficulty", &[player(5)]), 1);
    assert_eq!(
        real_bits(&mut core, "GetPlayerHandicap", &[player(5)]),
        1.0f32.to_bits()
    );
    assert_eq!(int(&mut core, "IsPlayerObserver", &[player(5)]), 1);
    assert!(!core
        .player_trig_geom()
        .players
        .slot_or_default(5)
        .on_score_screen);

    // —— 资源数值表零溢写：唯一格 (2,1) 值保持 500（内部 5000），其余未建。——
    assert_eq!(core.player_states().len(), 1);
    assert_eq!(core.player_state(2, 1), Some(5000));
    assert_eq!(
        int(&mut core, "GetPlayerState", &[player(2), i(1)]),
        500
    );
    assert_eq!(int(&mut core, "GetPlayerState", &[player(0), i(1)]), 0);

    // —— 无效句柄（非 PLAYER_HANDLE_BASE 域）返回 0/5。——
    assert_eq!(int(&mut core, "GetPlayerSlotState", &[i(0x99)]), 0);
    assert_eq!(int(&mut core, "GetPlayerController", &[i(0x99)]), 5);
    assert_eq!(int(&mut core, "IsPlayerObserver", &[i(0x99)]), 0);
}

#[test]
fn slot_record_band_controller_independent_read_write() {
    let mut core = TickExecCore::new();
    let band = SlotRecordBand {
        records: vec![rec(1, 2, 0, 1, 2, 1, 0, 100)],
        slots: vec![1],
        active_count: 1,
        capacity: 1,
        band_count: 1,
        player_lookup: [(1, 0)].into_iter().collect(),
    };
    assert!(core.apply_slot_record_band(&band).applied);
    assert_eq!(int(&mut core, "GetPlayerSlotState", &[player(1)]), 1);
    assert_eq!(int(&mut core, "GetPlayerController", &[player(1)]), 0);

    // 无 players_state 记录的槽走 session_controllers 注入面（缺省 5）。
    core.map_host_mut().session_controllers.insert(9, 3);
    assert_eq!(int(&mut core, "GetPlayerController", &[player(9)]), 3);
    // 投影写入 players_state 记录 → 覆盖同槽 session_controllers 注入。
    core.map_host_mut().session_controllers.insert(1, 3);
    assert_eq!(int(&mut core, "GetPlayerController", &[player(1)]), 0);
    let band2 = SlotRecordBand {
        records: vec![rec(1, 2, 1, 1, 2, 1, 0, 100)],
        slots: vec![1],
        active_count: 1,
        capacity: 1,
        band_count: 1,
        player_lookup: [(1, 0)].into_iter().collect(),
    };
    assert!(core.apply_slot_record_band(&band2).applied);
    assert_eq!(int(&mut core, "GetPlayerController", &[player(1)]), 1);

    // SetPlayerController 后写覆盖 controller 记录；槽状态独立不变。
    call(&mut core, "SetPlayerController", &[player(1), i(2)]);
    assert_eq!(int(&mut core, "GetPlayerController", &[player(1)]), 2);
    assert_eq!(int(&mut core, "GetPlayerSlotState", &[player(1)]), 1);

    // 工程上也验证未供给/空表查找的常量与哨兵。
    assert_eq!(PLAYER_ID_UNMATCHED, 0xff);
    assert_eq!(PLAYER_SLOT_STATE_EMPTY, 0);
    assert_eq!(PLAYER_SLOT_STATE_LEFT, 2);
}

#[test]
fn slot_record_band_gate_rejection_writes_nothing() {
    let mut core = TickExecCore::new();
    core.map_host_mut().slot_states.insert(0, 1);
    {
        let s = core.map_host_mut().players_state.entry(0).or_default();
        s.controller = 4;
        s.color = 8;
        s.team = Some(3);
    }
    core.map_host_mut().ai_difficulties.insert(0, 2);
    core.player_trig_geom_mut().players.slot_mut(0).handicap = 0.75;
    core.player_trig_geom_mut().players.slot_mut(0).on_score_screen = true;
    core.map_host_mut().session_controllers.insert(0, 1);

    let base_records = vec![rec(1, 2, 0, 0x0c, 6, 0x10, 1, 50)];
    let cases = [
        // active_count != capacity
        SlotRecordBand {
            records: base_records.clone(),
            slots: vec![0],
            active_count: 2,
            capacity: 1,
            band_count: 1,
            player_lookup: [(1, 0)].into_iter().collect(),
        },
        // band_count != 记录数
        SlotRecordBand {
            records: base_records.clone(),
            slots: vec![0],
            active_count: 1,
            capacity: 1,
            band_count: 2,
            player_lookup: [(1, 0)].into_iter().collect(),
        },
        // 槽序数组越界（12 不属 0..12）
        SlotRecordBand {
            records: base_records.clone(),
            slots: vec![12],
            active_count: 1,
            capacity: 1,
            band_count: 1,
            player_lookup: [(1, 0)].into_iter().collect(),
        },
        // records/slots 不等长
        SlotRecordBand {
            records: base_records,
            slots: vec![0, 1],
            active_count: 1,
            capacity: 1,
            band_count: 1,
            player_lookup: [(1, 0)].into_iter().collect(),
        },
    ];
    for band in &cases {
        let report = core.apply_slot_record_band(band);
        assert_eq!(report, SlotRecordBandApply::default());
        assert!(!report.applied);
    }
    assert_eq!(core.map_host().slot_states.get(&0).copied(), Some(1));
    let s = core.map_host().players_state[&0];
    assert_eq!(s.controller, 4);
    assert_eq!(s.color, 8);
    assert_eq!(s.team, Some(3));
    assert_eq!(core.map_host().ai_difficulties.get(&0).copied(), Some(2));
    assert_eq!(
        core.player_trig_geom().players.slot_or_default(0).handicap,
        0.75
    );
    assert!(core
        .player_trig_geom()
        .players
        .slot_or_default(0)
        .on_score_screen);
    assert!(!core.player_observer(0));
}

#[test]
fn slot_record_band_gate_rejection_after_valid_apply_writes_nothing() {
    // #15 核心层边界：先过 gate 装入有效 A，再施加仅改一处 gate 字段的 B，
    // 验证 B 的 `applied=false` 与当前执行域的 A 读值零改动（与链级缓存策略
    // 正交；链级无效带是否覆盖缓存无确立合同，不在本套件固化）。
    let valid = SlotRecordBand {
        records: vec![
            rec(1, 2, 0, 1, 5, 1, 0, 85),
            rec(2, 2, 1, 0x0c, 2, 1, 1, 100),
        ],
        slots: vec![0, 1],
        active_count: 2,
        capacity: 2,
        band_count: 2,
        player_lookup: [(1, 0)].into_iter().collect(),
    };
    let mut core = TickExecCore::new();
    assert!(core.apply_slot_record_band(&valid).applied);

    // 期望值由 A 的 9B 字段与 E-0342 增补 G 写入合同直接给出。
    let expect = [
        ("GetPlayerSlotState", player(0), 1),
        ("GetPlayerController", player(0), 0),
        ("GetPlayerTeam", player(0), 1),
        ("GetPlayerColor", player(0), 5),
        ("GetAIDifficulty", player(0), 0),
        ("GetPlayerSlotState", player(1), 2),
        ("IsPlayerObserver", player(1), 1),
        ("GetPlayerController", player(1), 1),
        ("GetPlayerColor", player(1), 2),
        ("GetAIDifficulty", player(1), 1),
        ("GetPlayerTeam", player(1), 0),
    ];
    let expect_handicap = clamp_handicap(85.0_f32 * 0.01_f32).to_bits();
    assert_eq!(
        real_bits(&mut core, "GetPlayerHandicap", &[player(0)]),
        expect_handicap
    );

    let invalid = [
        // 仅记录计数不符（band_count=3 vs records.len()=2）
        SlotRecordBand {
            band_count: 3,
            ..valid.clone()
        },
        // 仅槽下标越界（slots[1]=12 不属 0..12）
        SlotRecordBand {
            slots: vec![0, 12],
            ..valid.clone()
        },
    ];
    for band in &invalid {
        let report = core.apply_slot_record_band(band);
        assert_eq!(report, SlotRecordBandApply::default());
        assert!(!report.applied);
        for &(name, arg, expected) in &expect {
            assert_eq!(
                int(&mut core, name, &[arg]),
                expected,
                "{name} 应被 gate 零写保留"
            );
        }
        assert_eq!(
            real_bits(&mut core, "GetPlayerHandicap", &[player(0)]),
            expect_handicap
        );
        assert_eq!(core.player_states().len(), 0, "资源数值表零溢写");
    }
}

// ===== #15 补：A→B→重装/首次装入路径（只断已确立合同）=====
const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// Booty Bay 真档会话宿主（与 `world_entry_script_e0231::booty_path` 同法；
/// `tests/common/` 无对应公共 helper，序号唯一防并行互踩）。
fn chain_host(tag: &str) -> war3::world_entry::WorldEntryChain {
    use std::num::NonZeroUsize;
    use std::sync::atomic::{AtomicU32, Ordering};
    use war3::game_session::{self, LoadPolicy, StartOutcome};
    use war3::mpq::{Archive, CryptTable};
    static SEQ: AtomicU32 = AtomicU32::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let src = std::path::Path::new(CORPUS).join("war3.mpq");
    assert!(src.exists(), "缺基准语料 war3.mpq");
    let mut archive = Archive::open(&src).expect("war3.mpq 打开失败");
    let blob = archive
        .read_file(&CryptTable::new(), b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp = std::env::temp_dir().join(format!("jass_slot_state_{tag}_{seq}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    let out = game_session::LoadSession::new(&tmp, LoadPolicy::default()).run();
    let _ = std::fs::remove_file(&tmp);
    match out {
        StartOutcome::Started(s) => {
            war3::world_entry::WorldEntryChain::new(s, NonZeroUsize::new(2).unwrap(), 1)
        }
        other => panic!("Booty Bay 应成功入会话，得 {other:?}"),
    }
}

/// 有效供给 A（与 `world_entry_script_e0231::slot_band_a` 同向量）：
/// slot0 人 PLAYING（controller=0/color=5/team=1/race=1/ai=0/handicap=85），
/// slot1 观察者（LEFT(2)/observer=true/controller=1/color=2/ai=1）。
fn valid_band_a() -> SlotRecordBand {
    SlotRecordBand {
        records: vec![
            rec(1, 2, 0, 1, 5, 1, 0, 85),
            rec(2, 2, 1, 0x0c, 2, 1, 1, 100),
        ],
        slots: vec![0, 1],
        active_count: 2,
        capacity: 2,
        band_count: 2,
        player_lookup: [(1, 0)].into_iter().collect(),
    }
}

/// A 已覆盖槽的读值断言（9B 字段 + E-0342 增补 G 写入合同）；
/// slot2..11 未覆盖，无清空合同，不推定其应清空。
fn assert_valid_a_core_reads(core: &mut TickExecCore) {
    let expect = [
        ("GetPlayerSlotState", player(0), 1),
        ("GetPlayerController", player(0), 0),
        ("GetPlayerTeam", player(0), 1),
        ("GetPlayerColor", player(0), 5),
        ("GetPlayerSlotState", player(1), 2),
        ("IsPlayerObserver", player(1), 1),
        ("GetPlayerController", player(1), 1),
        ("GetPlayerColor", player(1), 2),
        ("GetAIDifficulty", player(1), 1),
        ("GetPlayerTeam", player(1), 0),
    ];
    for &(name, arg, expected) in &expect {
        assert_eq!(int(core, name, &[arg]), expected, "{name} 应读 A");
    }
    assert_eq!(
        real_bits(core, "GetPlayerHandicap", &[player(0)]),
        clamp_handicap(85.0_f32 * 0.01_f32).to_bits()
    );
    assert_eq!(core.player_states().len(), 0, "资源数值表零溢写");
}

/// 仅观察记录，不写固定期望：链级缓存策略无确立合同，读数对照
/// `.zcode/plans/15-slot-reload.md` 观察表，交脚本接口维护者裁定。
fn observe_core_reads(core: &mut TickExecCore) -> [i32; 7] {
    [
        int(core, "GetPlayerSlotState", &[player(0)]),
        int(core, "GetPlayerController", &[player(0)]),
        int(core, "GetPlayerColor", &[player(0)]),
        real_bits(core, "GetPlayerHandicap", &[player(0)]) as i32,
        int(core, "GetPlayerSlotState", &[player(1)]),
        int(core, "IsPlayerObserver", &[player(1)]),
        int(core, "GetPlayerColor", &[player(1)]),
    ]
}

#[test]
fn slot_record_band_chain_reinstall_after_gate_rejection_preserves_current_domain() {
    // 已确立合同：①`FUN_6f282510` gate 拒（`applied=false`）对当前执行域零写；
    // ②`install_script_lane` 从链级供给在新建执行域重放。
    // 未确立合同：A→无效 B→重装/首次装入后链级缓存与读值（缓存策略原版无对应概念），
    // 故该段只观察记录，不固化现状、不写会失败的期望。
    let out = compile("function noop takes nothing returns nothing\nendfunction\n");
    let a = valid_band_a();
    let invalid = [
        (
            "band_count",
            SlotRecordBand {
                band_count: 3,
                ..a.clone()
            },
        ),
        (
            "slot_index",
            SlotRecordBand {
                slots: vec![0, 12],
                ..a.clone()
            },
        ),
    ];

    for (why, b) in &invalid {
        for first_install in [false, true] {
            let mut chain = chain_host("e0342_chain_reinstall");
            if !first_install {
                chain
                    .install_script_lane(out.words.clone(), out.symbol_names.clone())
                    .expect("装载遍");
            }
            chain.install_slot_record_band(a.clone());
            if !first_install {
                assert_valid_a_core_reads(&mut chain.script_exec_mut().expect("车道在场").core);
            }

            // 同输入在独立核上钉死 gate 拒零写（B 仅一处 gate 字段偏离 A）。
            let mut probe = TickExecCore::new();
            assert!(probe.apply_slot_record_band(&a).applied);
            let report = probe.apply_slot_record_band(b);
            assert_eq!(report, SlotRecordBandApply::default(), "{why}");
            assert!(!report.applied, "{why}");
            assert_valid_a_core_reads(&mut probe);

            chain.install_slot_record_band(b.clone());
            if !first_install {
                // 运行中当前执行域保留 A（gate 拒零写合同）。
                assert_valid_a_core_reads(&mut chain.script_exec_mut().expect("车道在场").core);
            }

            chain
                .install_script_lane(out.words.clone(), out.symbol_names.clone())
                .expect("重装/首次装入");
            let _observed = observe_core_reads(&mut chain.script_exec_mut().expect("车道在场").core);
            assert_eq!(
                chain
                    .script_exec_mut()
                    .expect("车道在场")
                    .core
                    .player_states()
                    .len(),
                0,
                "重装/首次装入后资源数值表零溢写"
            );
        }
    }
}

#[test]
fn slot_record_band_observer_tail_overrides_in_reverse_stack_order() {
    let mut core = TickExecCore::new();
    let band = SlotRecordBand {
        records: vec![
            rec(1, 2, 1, 0x0c, 1, 1, 0, 100),
            rec(2, 2, 1, 0x0c, 2, 2, 1, 90),
        ],
        slots: vec![0, 2],
        active_count: 2,
        capacity: 2,
        band_count: 2,
        player_lookup: Default::default(),
    };
    let report = core.apply_slot_record_band(&band);
    assert!(report.applied);
    assert_eq!(
        report.observer_override_order,
        vec![2, 0],
        "观察者栈逆序出栈"
    );
    assert_eq!(report.entries.len(), 2);
    assert!(report
        .entries
        .iter()
        .all(|e| e.branch == SlotRecordBandBranch::ObserverOverride && e.slot_state == 2));
    for slot in [0, 2] {
        assert_eq!(
            int(&mut core, "GetPlayerSlotState", &[player(slot)]),
            PLAYER_SLOT_STATE_LEFT
        );
        assert_eq!(int(&mut core, "IsPlayerObserver", &[player(slot)]), 1);
        assert!(!core
            .player_trig_geom()
            .players
            .slot_or_default(slot)
            .on_score_screen);
    }
}

// ===== RemovePlayer：PLAYING→LEFT(2) 写站与触发时点 =====

const SRC: &str = "\
type trigger extends handle
type player extends handle
globals
    integer seen_state = -1
endglobals
function ActDefeat takes nothing returns nothing
    set seen_state = GetPlayerSlotState(Player(0))
endfunction
function Setup takes nothing returns nothing
    local trigger t = CreateTrigger()
    call TriggerRegisterPlayerEvent(t, Player(0), 13)
    call TriggerAddAction(t, function ActDefeat)
endfunction
function main takes nothing returns nothing
    call RemovePlayer(Player(0), 1)
endfunction";

struct Assembled<'a> {
    loaded: war3::jass::stream::LoadedStream,
    words: &'a [u32],
    symbols: &'a [String],
}

impl Assembled<'_> {
    fn program(&self) -> CompiledProgram<'_> {
        CompiledProgram {
            words: self.words,
            loaded: &self.loaded,
            symbol_names: self.symbols,
        }
    }
}

fn compile(src: &str) -> compiler::CompileOutput {
    let opts = CompileOptions {
        is_native: &|n| war3::jass::native(n).is_some(),
    };
    let out = compile_unit(
        &[SourceFile {
            name: "t.j",
            text: src,
        }],
        &opts,
    )
    .unwrap();
    assert!(out.unsupported.is_empty(), "{:?}", out.unsupported);
    out
}

fn assemble(out: &compiler::CompileOutput) -> Assembled<'_> {
    let loaded =
        load_stream(&out.words, &|k| out.symbol_names.get(k as usize).cloned()).expect("装载遍");
    Assembled {
        loaded,
        words: &out.words,
        symbols: &out.symbol_names,
    }
}

fn boot_domain(program: &CompiledProgram<'_>) -> TickExecDomain {
    let mut domain = TickExecDomain::new();
    match domain.run_named(program, "<init>") {
        boot::RunOutcome::Ran { .. } => {}
        other => panic!("{other:?}"),
    }
    domain
}

fn run_named(domain: &mut TickExecDomain, program: &CompiledProgram<'_>, name: &str) {
    match domain.run_named(program, name) {
        boot::RunOutcome::Ran { result, .. } => {
            result.expect("vm err");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn slot_record_band_remove_player_writes_left_after_fires() {
    use war3::script_runtime::tick_exec::TriggerJournalOp;

    let out = compile(SRC);
    let assembled = assemble(&out);
    let program = assembled.program();
    let mut domain = boot_domain(&program);

    // 经 6f282510 产品投影得到 PLAYING（槽0 已占用人，lookup 命中）。
    let band = SlotRecordBand {
        records: vec![rec(1, 2, 0, 1, 2, 1, 0, 100)],
        slots: vec![0],
        active_count: 1,
        capacity: 1,
        band_count: 1,
        player_lookup: [(1, 0)].into_iter().collect(),
    };
    assert!(domain.core.apply_slot_record_band(&band).applied);
    assert_eq!(
        int(&mut domain.core, "GetPlayerSlotState", &[player(0)]),
        1
    );

    run_named(&mut domain, &program, "Setup");
    run_named(&mut domain, &program, "main");

    // 站收尾时点：RemovePlayer 的 fire 分发（dispatch_post 入队动作）后、
    // 嵌套动作在 0x15 尾实际执行前，PlayerResultStation::finish 已写 +0x270=2
    // （E-0211 增补Z U1 既有帧架构）；故动作内读到的已是 LEFT(2)。
    assert_eq!(
        domain.global("seen_state").unwrap().value,
        2,
        "fire 分发→站收尾写 LEFT→动作在 0x15 尾执行"
    );
    // 写方：PlayerResultStation::finish（VM 在场）/ 非 VM 主支末步，均写 slot_states=2。
    assert_eq!(
        domain.core.map_host().slot_states.get(&0).copied(),
        Some(2),
        "RemovePlayer 收尾写 PLAYING→LEFT"
    );
    assert_eq!(
        int(&mut domain.core, "GetPlayerSlotState", &[player(0)]),
        PLAYER_SLOT_STATE_LEFT
    );
    assert_eq!(domain.core.player_state(0, 0), Some(1));
    assert!(domain.core.verdict_cell(0));
    let seq: String = domain
        .core
        .trigger_journal()
        .iter()
        .filter_map(|e| match &e.op {
            TriggerJournalOp::PlayerResultEmitted { .. } => Some('E'),
            TriggerJournalOp::PlayerResultFireCore { .. } => Some('F'),
            TriggerJournalOp::Dispatched { key, .. } if *key == KEY_PLAYER_DEFEAT => Some('D'),
            _ => None,
        })
        .collect();
    assert_eq!(seq, "EFD", "发射→fire 核→分发（动作在 fire 内执行）");
}
