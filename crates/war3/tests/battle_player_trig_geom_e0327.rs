//! E-0327 玩家（22/24）＋ 触发器/条件/事件（32）＋ 组/点/矩形/区域（25，含 2 名复用 E-0324 D5）
//! ＋ 计时器/时间（8）首批契约 P1–P5 验收套件（2026-12-03 P2-W 纯消费写码窗）。
//!
//! 覆盖：
//! - E0：双摘要 LF SHA-256 钉值、`199/199` 与 `93/93` 自检行、7 组入口 VA SHA-1 纯 Rust 复算；
//! - [A] Q2 玩家族 31 组真字节向量（A1–A10）＋ `SetPlayerName` / `GetTournamentFinishNowPlayer`；
//! - [B] Q3 触发器/条件/事件/协程 24 组真字节向量（B1–B11）＋ 清理/移除/DefeatCondition/SyncReady；
//! - [C] Q4 组/点/矩形/区域/荒地 19 组真字节向量（C1–C8）＋ 跨族 `VolumeGroup*` 交叉验收；
//! - [D] Q5 计时器/时间/限时生命 18 组真字节向量（D1–D4）；
//! - 89 名全量 JASS 桥空参覆盖核验。

mod common;

use std::collections::BTreeMap;
use std::path::Path;

use war3::jass::{slot_kind, NATIVE_TABLE};
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::{TickExecCore, PLAYER_HANDLE_BASE};
use war3::script_runtime::trigger_host::TrigObj;
use war3::world_runtime::camera_fog::FogOfWarGrid;
use war3::world_runtime::player_trig_geom::{
    E0327Family, TimedLifeEvent, ALL_87_VA_SHA1, ALL_89_VA_SHA1, CMD_SYNC_READY,
    E0327_EMU_SUMMARY_SHA256, E0327_NATIVES, E0327_STATIC_SUMMARY_SHA256, EVENT_TIMED_LIFE_EXPIRE,
    EVENT_TIMER_EXPIRE, FOURCC_BTLF, GEOM_GAP_25_VA_SHA1, PATHING_BIT_BLIGHT,
    PLAYER_GAP_22_VA_SHA1, PLAYER_GAP_24_VA_SHA1, TIMER_GAP_8_VA_SHA1, TRIG_GAP_32_VA_SHA1,
    UNIT_TYPE_SUMMONED_BIT,
};
use war3::world_runtime::terrain_widget::{TerrainDomain, WidgetKind, WidgetRecord};
use war3::world_runtime::unit_attrs::{unit_field_bits, UnitTypeDataFace};

fn repo_root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_evidence(rel: &str) -> Vec<u8> {
    std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

fn hex_bytes(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256_lf(bytes: &[u8]) -> String {
    let lf: Vec<u8> = bytes.iter().copied().filter(|&b| b != b'\r').collect();
    hex_bytes(&common::sha256(&lf))
}

fn sha1_hex(data: &[u8]) -> String {
    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64) * 8;
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    let mut h = [
        0x6745_2301_u32,
        0xEFCD_AB89,
        0x98BA_DCFE,
        0x1032_5476,
        0xC3D2_E1F0,
    ];
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let [mut a, mut b, mut c, mut d, mut e] = h;
        for (i, &wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A82_7999_u32),
                20..=39 => (b ^ c ^ d, 0x6ED9_EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDC),
                _ => (b ^ c ^ d, 0xCA62_C1D6),
            };
            let t = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = t;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    h.iter().map(|v| format!("{v:08x}")).collect()
}

fn sl_i(v: i32) -> Slot {
    Slot {
        kind: slot_kind::INTEGER,
        value: v,
    }
}

fn sl_b(v: bool) -> Slot {
    Slot {
        kind: slot_kind::BOOLEAN,
        value: i32::from(v),
    }
}

fn sl_r(v: f32) -> Slot {
    Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    }
}

fn sl_h(v: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: v,
    }
}

fn sl_s(id: i32) -> Slot {
    Slot {
        kind: slot_kind::STRING,
        value: id,
    }
}

fn call_ok(core: &mut TickExecCore, name: &str, args: &[Slot]) -> Slot {
    core.try_call(name, args)
        .unwrap_or_else(|e| panic!("native {name} 应成功，实际错误：{e:?}"))
}

fn as_f32(s: Slot) -> f32 {
    f32::from_bits(s.value as u32)
}

#[test]
fn e0327_evidence_anchors_and_7_va_sha1_hashes() {
    let st = read_evidence("evidence/summaries/e0327-player-trig-geom-timer-static.txt");
    let em = read_evidence("evidence/summaries/e0327-player-trig-geom-timer-emu.txt");
    assert_eq!(sha256_lf(&st), E0327_STATIC_SUMMARY_SHA256);
    assert_eq!(sha256_lf(&em), E0327_EMU_SUMMARY_SHA256);
    assert!(String::from_utf8_lossy(&st).contains("SUMMARY: PASS=199 FAIL=0"));
    assert!(String::from_utf8_lossy(&em).contains("SUMMARY: PASS=93 FAIL=0"));

    assert_eq!(E0327_NATIVES.len(), 89);
    let nt: BTreeMap<&str, (u32, &str)> = NATIVE_TABLE
        .iter()
        .map(|e| (e.name, (e.fn_va, e.sig)))
        .collect();
    for spec in E0327_NATIVES {
        let (va, _) = nt
            .get(spec.name)
            .unwrap_or_else(|| panic!("{} 缺于 NATIVE_TABLE", spec.name));
        assert_eq!(*va, spec.fn_va, "{} fn_va 漂移", spec.name);
    }

    let hash_specs = |mut names: Vec<&str>| -> String {
        let mut buf = String::new();
        for n in names.drain(..) {
            let (va, sig) = nt[n];
            buf.push_str(&format!("{n}|0x{va:08x}|{sig}\n"));
        }
        sha1_hex(buf.as_bytes())
    };
    let by_fam = |fam: E0327Family, cj_only: bool| -> Vec<&str> {
        E0327_NATIVES
            .iter()
            .filter(|s| s.family == fam && (!cj_only || s.in_common_j))
            .map(|s| s.name)
            .collect()
    };
    assert_eq!(
        hash_specs(by_fam(E0327Family::Player, false)),
        PLAYER_GAP_24_VA_SHA1
    );
    assert_eq!(
        hash_specs(by_fam(E0327Family::Player, true)),
        PLAYER_GAP_22_VA_SHA1
    );
    assert_eq!(
        hash_specs(by_fam(E0327Family::TriggerEvent, false)),
        TRIG_GAP_32_VA_SHA1
    );
    assert_eq!(
        hash_specs(by_fam(E0327Family::GeomRegion, false)),
        GEOM_GAP_25_VA_SHA1
    );
    assert_eq!(
        hash_specs(by_fam(E0327Family::TimerUnit, false)),
        TIMER_GAP_8_VA_SHA1
    );

    let mut all89: Vec<&str> = E0327_NATIVES.iter().map(|s| s.name).collect();
    all89.sort_unstable();
    assert_eq!(hash_specs(all89), ALL_89_VA_SHA1);

    let mut all87: Vec<&str> = E0327_NATIVES
        .iter()
        .filter(|s| s.in_common_j)
        .map(|s| s.name)
        .collect();
    all87.sort_unstable();
    assert_eq!(all87.len(), 87);
    assert_eq!(hash_specs(all87), ALL_87_VA_SHA1);
}

/// [A] Q2 玩家族 31 组真字节向量（A1–A10）＋ SetPlayerName / GetTournamentFinishNowPlayer。
#[test]
fn e0327_p1_player_suite_a1_to_a10() {
    let mut core = TickExecCore::new();
    core.set_literal_strings(&[String::new(), "Arthas".to_string()]);
    let p = |i: i32| PLAYER_HANDLE_BASE + i;

    // A1: Handicap/XP null -> 1.0f
    assert_eq!(
        as_f32(call_ok(&mut core, "GetPlayerHandicap", &[sl_h(0)])).to_bits(),
        1.0f32.to_bits()
    );
    assert_eq!(
        as_f32(call_ok(&mut core, "GetPlayerHandicapXP", &[sl_h(0)])).to_bits(),
        1.0f32.to_bits()
    );

    // A2: SetPlayerHandicap 早退门 |diff|<0.001 与 [0.01, 100.0] 钳位
    call_ok(&mut core, "SetPlayerHandicap", &[sl_h(p(0)), sl_r(1.0005)]);
    assert!(core
        .player_trig_geom()
        .players
        .handicap_callbacks
        .is_empty());
    assert_eq!(
        as_f32(call_ok(&mut core, "GetPlayerHandicap", &[sl_h(p(0))])),
        1.0
    );

    call_ok(&mut core, "SetPlayerHandicap", &[sl_h(p(0)), sl_r(-5.0)]);
    assert_eq!(core.player_trig_geom().players.handicap_callbacks.len(), 1);
    assert_eq!(
        as_f32(call_ok(&mut core, "GetPlayerHandicap", &[sl_h(p(0))])).to_bits(),
        0x3c23_d70a
    );

    call_ok(&mut core, "SetPlayerHandicap", &[sl_h(p(0)), sl_r(250.0)]);
    assert_eq!(
        as_f32(call_ok(&mut core, "GetPlayerHandicap", &[sl_h(p(0))])),
        100.0
    );

    call_ok(&mut core, "SetPlayerHandicap", &[sl_h(p(0)), sl_r(0.75)]);
    assert_eq!(
        as_f32(call_ok(&mut core, "GetPlayerHandicap", &[sl_h(p(0))])),
        0.75
    );

    // A3: SetPlayerHandicapXP 钳位 [0.01, 100.0]（无早退）
    call_ok(&mut core, "SetPlayerHandicapXP", &[sl_h(p(0)), sl_r(0.0)]);
    assert_eq!(
        as_f32(call_ok(&mut core, "GetPlayerHandicapXP", &[sl_h(p(0))])).to_bits(),
        0x3c23_d70a
    );
    call_ok(&mut core, "SetPlayerHandicapXP", &[sl_h(p(0)), sl_r(999.0)]);
    assert_eq!(
        as_f32(call_ok(&mut core, "GetPlayerHandicapXP", &[sl_h(p(0))])),
        100.0
    );
    call_ok(&mut core, "SetPlayerHandicapXP", &[sl_h(p(0)), sl_r(1.5)]);
    assert_eq!(
        as_f32(call_ok(&mut core, "GetPlayerHandicapXP", &[sl_h(p(0))])),
        1.5
    );

    // A4: GetPlayerStartLocationX/Y & ForcePlayerStartLocation
    for (idx, (sx, sy)) in [
        (100.5, -200.25),
        (-512.0, 768.0),
        (0.0, 1024.0),
        (333.0, -444.0),
    ]
    .into_iter()
    .enumerate()
    {
        call_ok(
            &mut core,
            "DefineStartLocation",
            &[sl_i(idx as i32), sl_r(sx), sl_r(sy)],
        );
    }
    call_ok(&mut core, "SetPlayerStartLocation", &[sl_h(p(1)), sl_i(1)]);
    assert_eq!(
        as_f32(call_ok(&mut core, "GetPlayerStartLocationX", &[sl_h(p(1))])),
        -512.0
    );
    assert_eq!(
        as_f32(call_ok(&mut core, "GetPlayerStartLocationY", &[sl_h(p(1))])),
        768.0
    );
    assert_eq!(
        as_f32(call_ok(&mut core, "GetPlayerStartLocationY", &[sl_h(0)])),
        0.0
    );
    call_ok(
        &mut core,
        "ForcePlayerStartLocation",
        &[sl_h(p(1)), sl_i(3)],
    );
    assert_eq!(
        as_f32(call_ok(&mut core, "GetPlayerStartLocationY", &[sl_h(p(1))])),
        -444.0
    );
    let sl3_flags = core.player_trig_geom().players.start_loc_flags[&3];
    assert!(sl3_flags.fixed_c4 && sl3_flags.used_d4);
    assert_eq!(
        core.player_trig_geom()
            .players
            .slot_or_default(1)
            .start_loc_state_d0,
        1
    );

    // A5: Color / Team / GetPlayers / OnScoreScreen / SetPlayerName / IsPlayerRacePrefSet
    call_ok(&mut core, "SetPlayerColor", &[sl_h(p(5)), sl_h(5)]);
    call_ok(&mut core, "SetPlayerTeam", &[sl_h(p(5)), sl_i(2)]);
    call_ok(&mut core, "SetPlayers", &[sl_i(12)]);
    assert_eq!(call_ok(&mut core, "GetPlayerColor", &[sl_h(p(5))]).value, 5);
    assert_eq!(call_ok(&mut core, "GetPlayerColor", &[sl_h(0)]).value, 0);
    assert_eq!(call_ok(&mut core, "GetPlayerTeam", &[sl_h(p(5))]).value, 2);
    assert_eq!(call_ok(&mut core, "GetPlayerTeam", &[sl_h(0)]).value, 0);
    assert_eq!(call_ok(&mut core, "GetPlayers", &[]).value, 12);
    call_ok(&mut core, "SetPlayerName", &[sl_h(p(0)), sl_s(1)]);
    assert_eq!(
        core.player_trig_geom().players.slot_or_default(0).name,
        "Arthas"
    );
    call_ok(
        &mut core,
        "SetPlayerOnScoreScreen",
        &[sl_h(p(0)), sl_b(false)],
    );
    assert!(
        !core
            .player_trig_geom()
            .players
            .slot_or_default(0)
            .on_score_screen
    );

    call_ok(
        &mut core,
        "SetPlayerRacePreference",
        &[sl_h(p(0)), sl_h(0x01)],
    );
    call_ok(
        &mut core,
        "SetPlayerRaceSelectable",
        &[sl_h(p(0)), sl_b(true)],
    );
    assert_eq!(
        call_ok(&mut core, "IsPlayerRacePrefSet", &[sl_h(p(0)), sl_h(0x40)]).value,
        0
    );
    assert_eq!(
        call_ok(&mut core, "IsPlayerRacePrefSet", &[sl_h(p(0)), sl_h(0x01)]).value,
        1
    );

    // A6: IsPlayerAlly / IsPlayerEnemy（空安全）
    call_ok(
        &mut core,
        "SetPlayerAlliance",
        &[sl_h(p(0)), sl_h(p(1)), sl_h(0), sl_b(true)],
    );
    assert_eq!(
        call_ok(&mut core, "IsPlayerAlly", &[sl_h(p(0)), sl_h(p(1))]).value,
        1
    );
    assert_eq!(
        call_ok(&mut core, "IsPlayerAlly", &[sl_h(p(0)), sl_h(p(2))]).value,
        0
    );
    assert_eq!(
        call_ok(&mut core, "IsPlayerEnemy", &[sl_h(p(0)), sl_h(p(1))]).value,
        0
    );
    assert_eq!(
        call_ok(&mut core, "IsPlayerEnemy", &[sl_h(p(0)), sl_h(p(2))]).value,
        1
    );
    assert_eq!(
        call_ok(&mut core, "IsPlayerEnemy", &[sl_h(0), sl_h(p(1))]).value,
        0
    );

    // A7: TaxRate 无符号夹 100 + 0x100 锁门
    core.map_host_mut().map_flags = Some(0);
    call_ok(
        &mut core,
        "SetPlayerTaxRate",
        &[sl_h(p(0)), sl_h(p(1)), sl_h(1), sl_i(35)],
    );
    call_ok(
        &mut core,
        "SetPlayerTaxRate",
        &[sl_h(p(0)), sl_h(p(1)), sl_h(2), sl_i(-1)],
    );
    call_ok(
        &mut core,
        "SetPlayerTaxRate",
        &[sl_h(p(0)), sl_h(p(1)), sl_h(3), sl_i(50)],
    );
    assert_eq!(
        call_ok(
            &mut core,
            "GetPlayerTaxRate",
            &[sl_h(p(0)), sl_h(p(1)), sl_h(1)]
        )
        .value,
        35
    );
    assert_eq!(
        call_ok(
            &mut core,
            "GetPlayerTaxRate",
            &[sl_h(p(0)), sl_h(p(1)), sl_h(2)]
        )
        .value,
        100
    );
    assert_eq!(
        call_ok(
            &mut core,
            "GetPlayerTaxRate",
            &[sl_h(p(0)), sl_h(p(1)), sl_h(3)]
        )
        .value,
        0
    );
    core.map_host_mut().map_flags = Some(0x100);
    call_ok(
        &mut core,
        "SetPlayerTaxRate",
        &[sl_h(p(0)), sl_h(p(1)), sl_h(1), sl_i(80)],
    );
    assert_eq!(
        call_ok(
            &mut core,
            "GetPlayerTaxRate",
            &[sl_h(p(0)), sl_h(p(1)), sl_h(1)]
        )
        .value,
        35
    );

    // A8: GetPlayerScore 25 臂
    {
        let sc = &mut core.player_trig_geom_mut().players.slot_mut(0).score;
        sc.direct_5_9 = [80, 52, 7, 13, 4];
        sc.gold_mined_upkeep_raw = 12345;
        sc.gold_lost_upkeep_raw = 2345;
        sc.gold_lost_tax_raw = 509;
        sc.gold_given = 300;
        sc.gold_received = 150;
        sc.lumber_total_raw = 8889;
        sc.lumber_lost_upkeep_raw = 1119;
        sc.lumber_lost_tax_raw = 99;
        sc.lumber_given = 75;
        sc.lumber_received = 40;
        sc.tech_table_21 = 100;
        sc.hero_score_22 = 250;
    }
    let direct: Vec<i32> = (5..10)
        .map(|k| call_ok(&mut core, "GetPlayerScore", &[sl_h(p(0)), sl_h(k)]).value)
        .collect();
    assert_eq!(direct, vec![80, 52, 7, 13, 4]);
    assert_eq!(
        call_ok(&mut core, "GetPlayerScore", &[sl_h(p(0)), sl_h(11)]).value,
        1234
    );
    assert_eq!(
        call_ok(&mut core, "GetPlayerScore", &[sl_h(p(0)), sl_h(12)]).value,
        234
    );
    assert_eq!(
        call_ok(&mut core, "GetPlayerScore", &[sl_h(p(0)), sl_h(10)]).value,
        1234 + 234
    );
    assert_eq!(
        call_ok(&mut core, "GetPlayerScore", &[sl_h(p(0)), sl_h(13)]).value,
        50
    );
    assert_eq!(
        call_ok(&mut core, "GetPlayerScore", &[sl_h(p(0)), sl_h(14)]).value,
        300
    );
    assert_eq!(
        call_ok(&mut core, "GetPlayerScore", &[sl_h(p(0)), sl_h(15)]).value,
        150
    );
    assert_eq!(
        call_ok(&mut core, "GetPlayerScore", &[sl_h(p(0)), sl_h(16)]).value,
        888
    );
    assert_eq!(
        call_ok(&mut core, "GetPlayerScore", &[sl_h(p(0)), sl_h(17)]).value,
        111
    );
    assert_eq!(
        call_ok(&mut core, "GetPlayerScore", &[sl_h(p(0)), sl_h(18)]).value,
        9
    );
    assert_eq!(
        call_ok(&mut core, "GetPlayerScore", &[sl_h(p(0)), sl_h(19)]).value,
        75
    );
    assert_eq!(
        call_ok(&mut core, "GetPlayerScore", &[sl_h(p(0)), sl_h(20)]).value,
        40
    );
    assert_eq!(
        call_ok(&mut core, "GetPlayerScore", &[sl_h(p(0)), sl_h(23)]).value,
        1234 + 888
    );
    assert_eq!(
        call_ok(&mut core, "GetPlayerScore", &[sl_h(p(0)), sl_h(24)]).value,
        250 + 1234 + 888 + 100
    );
    assert_eq!(
        call_ok(&mut core, "GetPlayerScore", &[sl_h(p(0)), sl_h(25)]).value,
        0
    );

    // A9: ForceEnumPlayersCounted（12 槽上界 + 独立计数 + 无符号比较，勘 E-0245 #1）
    for slot in [0, 1, 2, 3, 12] {
        core.map_host_mut().slot_states.insert(slot, 1);
    }
    let f = call_ok(&mut core, "CreateForce", &[]).value;
    call_ok(
        &mut core,
        "ForceEnumPlayersCounted",
        &[sl_h(f), sl_h(0), sl_i(2)],
    );
    assert_eq!(core.forces()[&f].mask, 0b0011);
    assert_eq!(core.player_trig_geom().players.force_counts[&f], 2);
    call_ok(
        &mut core,
        "ForceEnumPlayersCounted",
        &[sl_h(f), sl_h(0), sl_i(0)],
    );
    assert_eq!(core.forces()[&f].mask, 0);
    assert_eq!(core.player_trig_geom().players.force_counts[&f], 0);
    call_ok(
        &mut core,
        "ForceEnumPlayersCounted",
        &[sl_h(f), sl_h(0), sl_i(-1)],
    );
    assert_eq!(core.forces()[&f].mask, 0b1111); // slot 12 excluded!
    assert_eq!(core.player_trig_geom().players.force_counts[&f], 4);
    // E-0211 增补Z C7（旧锚「非空 filter 即拒」作废）：不可达 filter 句柄＝置空
    // 全过；含叶 filter（`Filter(code)` 建 CFilterFunc 叶）＝native 臂内同步嵌套
    // VM 调用＝无 VM 在场时结构化拒、零副作用（验收全集见
    // `battle_boolexpr_e0211::filter_stations`）。
    call_ok(
        &mut core,
        "ForceEnumPlayersCounted",
        &[sl_h(f), sl_h(99), sl_i(2)],
    );
    assert_eq!(core.forces()[&f].mask, 0b0011, "不可达 filter＝置空");
    assert_eq!(core.player_trig_geom().players.force_counts[&f], 2);
    let leaf = call_ok(&mut core, "Filter", &[sl_i(0x1000)]).value;
    let e = core
        .try_call("ForceEnumPlayersCounted", &[sl_h(f), sl_h(leaf), sl_i(2)])
        .expect_err("含叶 filter 应结构化拒");
    assert!(e.what.contains("boolexpr"), "{}", e.what);
    assert_eq!(core.forces()[&f].mask, 0b0011, "filter 拒零副作用");
    assert_eq!(core.player_trig_geom().players.force_counts[&f], 2);

    // A10: IsMaskedToPlayer & IsLocationMaskedToPlayer（复用 E-0323 迷雾核）
    *core.terrain_widget_mut().terrain.domain_mut() = TerrainDomain {
        min_x: -1024.0,
        min_y: -1024.0,
        max_x: 1024.0,
        max_y: 1024.0,
        margin: 32.0,
    };
    let mut grid = FogOfWarGrid::new(16, 16, -1024.0, -1024.0, 1.0 / 128.0, 1.0 / 128.0);
    grid.reset_planes(0, 0);
    let stride = grid.stride;
    grid.masked_plane[8 * stride + 8] = 0xffff; // (0, 0) masked
    grid.masked_plane[8 * stride + 9] = 0x0000; // (128, 0) unmasked
    core.camera_fog_mut().fog_map = grid;
    let loc0 = call_ok(&mut core, "Location", &[sl_r(0.0), sl_r(0.0)]).value;
    assert_eq!(
        call_ok(
            &mut core,
            "IsMaskedToPlayer",
            &[sl_r(0.0), sl_r(0.0), sl_h(p(0))]
        )
        .value,
        1
    );
    assert_eq!(
        call_ok(
            &mut core,
            "IsMaskedToPlayer",
            &[sl_r(128.0), sl_r(0.0), sl_h(p(0))]
        )
        .value,
        0
    );
    assert_eq!(
        call_ok(
            &mut core,
            "IsMaskedToPlayer",
            &[sl_r(0.0), sl_r(0.0), sl_h(p(12))]
        )
        .value,
        0
    );
    assert_eq!(
        call_ok(
            &mut core,
            "IsLocationMaskedToPlayer",
            &[sl_h(loc0), sl_h(p(0))]
        )
        .value,
        1
    );
    assert_eq!(
        call_ok(
            &mut core,
            "IsLocationMaskedToPlayer",
            &[sl_h(0), sl_h(p(0))]
        )
        .value,
        0
    );

    // GetTournamentFinishNowPlayer（0x80302 门控）
    {
        let ctx = &mut core.player_trig_geom_mut().triggers.event_ctx;
        ctx.slot6_event_id = Some(0x102);
        ctx.event_reg_present = true;
        ctx.event_data_present = true;
        ctx.tournament_finish_now_player_slot = Some(3);
    }
    assert_eq!(
        call_ok(&mut core, "GetTournamentFinishNowPlayer", &[]).value,
        p(3)
    );
    core.player_trig_geom_mut()
        .triggers
        .event_ctx
        .slot6_event_id = Some(0x101);
    assert_eq!(
        call_ok(&mut core, "GetTournamentFinishNowPlayer", &[]).value,
        0
    );
}

/// [B] Q3 触发器/条件/事件/协程 24 组真字节向量（B1–B11）＋ 清理/移除/DefeatCondition/SyncReady。
#[test]
fn e0327_p2_p3_trigger_event_coroutine_suite_b1_to_b11() {
    let mut core = TickExecCore::new();
    core.set_literal_strings(&[
        String::new(),
        "-apem".to_string(),
        "-ap".to_string(),
        "Defeat all foes".to_string(),
    ]);

    // B1: Trigger 开关/计数/复位/WaitOnSleeps + null 门
    let trig = call_ok(&mut core, "CreateTrigger", &[]).value;
    assert_eq!(
        call_ok(&mut core, "IsTriggerEnabled", &[sl_h(trig)]).value,
        1
    );
    assert_eq!(call_ok(&mut core, "IsTriggerEnabled", &[sl_h(0)]).value, 0);
    call_ok(&mut core, "DisableTrigger", &[sl_h(trig)]);
    assert_eq!(
        call_ok(&mut core, "IsTriggerEnabled", &[sl_h(trig)]).value,
        0
    );
    call_ok(&mut core, "EnableTrigger", &[sl_h(trig)]);
    assert_eq!(
        call_ok(&mut core, "IsTriggerEnabled", &[sl_h(trig)]).value,
        1
    );

    if let Some(TrigObj::Trigger {
        eval_count_058,
        exec_count_05c,
        ..
    }) = core.host.trigger_mut(trig)
    {
        *eval_count_058 = 7;
        *exec_count_05c = 3;
    }
    assert_eq!(
        call_ok(&mut core, "GetTriggerEvalCount", &[sl_h(trig)]).value,
        7
    );
    assert_eq!(
        call_ok(&mut core, "GetTriggerExecCount", &[sl_h(trig)]).value,
        3
    );
    assert_eq!(
        call_ok(&mut core, "GetTriggerEvalCount", &[sl_h(0)]).value,
        0
    );
    assert_eq!(
        call_ok(&mut core, "GetTriggerExecCount", &[sl_h(0)]).value,
        0
    );
    call_ok(&mut core, "ResetTrigger", &[sl_h(trig)]);
    assert_eq!(
        call_ok(&mut core, "GetTriggerEvalCount", &[sl_h(trig)]).value,
        0
    );
    assert_eq!(
        call_ok(&mut core, "GetTriggerExecCount", &[sl_h(trig)]).value,
        0
    );

    call_ok(&mut core, "TriggerWaitOnSleeps", &[sl_h(trig), sl_b(true)]);
    assert_eq!(
        call_ok(&mut core, "IsTriggerWaitOnSleeps", &[sl_h(trig)]).value,
        1
    );
    assert_eq!(
        call_ok(&mut core, "IsTriggerWaitOnSleeps", &[sl_h(0)]).value,
        0
    );

    // Condition / BoolExpr / Action 卸载与 DefeatCondition 生命周期
    let c1 = call_ok(&mut core, "Condition", &[sl_i(101)]).value;
    let c2 = call_ok(&mut core, "Condition", &[sl_i(102)]).value;
    let tc1 = call_ok(&mut core, "TriggerAddCondition", &[sl_h(trig), sl_h(c1)]).value;
    let _tc2 = call_ok(&mut core, "TriggerAddCondition", &[sl_h(trig), sl_h(c2)]).value;
    let ta1 = call_ok(&mut core, "TriggerAddAction", &[sl_h(trig), sl_i(201)]).value;
    let _ta2 = call_ok(&mut core, "TriggerAddAction", &[sl_h(trig), sl_i(202)]).value;
    call_ok(
        &mut core,
        "TriggerRemoveCondition",
        &[sl_h(trig), sl_h(tc1)],
    );
    call_ok(&mut core, "TriggerRemoveAction", &[sl_h(trig), sl_h(ta1)]);
    if let Some(TrigObj::Trigger {
        conditions,
        actions,
        ..
    }) = core.host.object(trig)
    {
        assert_eq!(conditions, &[c2]);
        assert_eq!(actions, &[202]);
    } else {
        panic!("应命中触发器");
    }
    call_ok(&mut core, "TriggerClearConditions", &[sl_h(trig)]);
    if let Some(TrigObj::Trigger { conditions, .. }) = core.host.object(trig) {
        assert!(conditions.is_empty());
    }
    call_ok(&mut core, "DestroyBoolExpr", &[sl_h(c1)]);
    call_ok(&mut core, "DestroyCondition", &[sl_h(c2)]);
    assert!(core
        .player_trig_geom()
        .triggers
        .destroyed_boolexprs
        .contains(&c1));
    assert!(core
        .player_trig_geom()
        .triggers
        .destroyed_conditions
        .contains(&c2));

    let dfc = call_ok(&mut core, "CreateDefeatCondition", &[]).value;
    assert_ne!(dfc, 0);
    call_ok(
        &mut core,
        "DefeatConditionSetDescription",
        &[sl_h(dfc), sl_s(3)],
    );
    assert_eq!(
        core.player_trig_geom().triggers.defeat_conditions[&dfc].description,
        "Defeat all foes"
    );
    call_ok(&mut core, "DestroyDefeatCondition", &[sl_h(dfc)]);
    assert!(core.player_trig_geom().triggers.defeat_conditions[&dfc].destroyed);

    // B2: 上下文直接槽读（slot1 / slot2 / slot8，勘 E-0245 #2）
    {
        let ctx = &mut core.player_trig_geom_mut().triggers.event_ctx;
        ctx.slot1_trigger_widget = 0x40001;
        ctx.slot2_triggering_trigger = 0x50001;
        ctx.slot8_filter_player = 0x10003;
        ctx.event_reg_present = true;
        ctx.event_data_present = true;
        ctx.event_damage = 42.5;
        ctx.event_damage_source = 0x90003;
        ctx.event_detecting_player_raw = 0x90004;
        ctx.triggering_region = 0x90001;
        ctx.event_target_unit = 0x90002;
    }
    assert_eq!(call_ok(&mut core, "GetTriggerWidget", &[]).value, 0x40001);
    assert_eq!(
        call_ok(&mut core, "GetTriggeringTrigger", &[]).value,
        0x50001
    );
    assert_eq!(call_ok(&mut core, "GetFilterPlayer", &[]).value, 0x10003);

    // B3: GetEventDamage / GetEventDamageSource（无事件码门控！）
    core.player_trig_geom_mut()
        .triggers
        .event_ctx
        .slot6_event_id = Some(999);
    assert_eq!(as_f32(call_ok(&mut core, "GetEventDamage", &[])), 42.5);
    assert_eq!(
        call_ok(&mut core, "GetEventDamageSource", &[]).value,
        0x90003
    );
    core.player_trig_geom_mut()
        .triggers
        .event_ctx
        .event_damage_source = -1;
    assert_eq!(call_ok(&mut core, "GetEventDamageSource", &[]).value, 0);

    // B4: GetEventDetectingPlayer 原版 1.27 恒返 0 bug
    core.player_trig_geom_mut()
        .triggers
        .event_ctx
        .slot6_event_id = Some(0x37);
    assert_eq!(call_ok(&mut core, "GetEventDetectingPlayer", &[]).value, 0);
    core.player_trig_geom_mut()
        .triggers
        .event_ctx
        .event_detecting_player_raw = 0;
    assert_eq!(call_ok(&mut core, "GetEventDetectingPlayer", &[]).value, 0);

    // B5: GetEventGameState (0x80203, <3)
    core.player_trig_geom_mut()
        .triggers
        .event_ctx
        .slot6_event_id = Some(3);
    core.player_trig_geom_mut()
        .triggers
        .event_ctx
        .event_game_state = 2;
    assert_eq!(call_ok(&mut core, "GetEventGameState", &[]).value, 2);
    core.player_trig_geom_mut()
        .triggers
        .event_ctx
        .event_game_state = 3;
    assert_eq!(call_ok(&mut core, "GetEventGameState", &[]).value, 0);
    core.player_trig_geom_mut()
        .triggers
        .event_ctx
        .slot6_event_id = Some(4);
    core.player_trig_geom_mut()
        .triggers
        .event_ctx
        .event_game_state = 1;
    assert_eq!(call_ok(&mut core, "GetEventGameState", &[]).value, 0);

    // B6: GetEventPlayerState (0x8020b, <26)
    core.player_trig_geom_mut()
        .triggers
        .event_ctx
        .slot6_event_id = Some(0x0b);
    core.player_trig_geom_mut()
        .triggers
        .event_ctx
        .event_player_state = 25;
    assert_eq!(call_ok(&mut core, "GetEventPlayerState", &[]).value, 25);
    core.player_trig_geom_mut()
        .triggers
        .event_ctx
        .event_player_state = 26;
    assert_eq!(call_ok(&mut core, "GetEventPlayerState", &[]).value, 0);

    // B7: GetEventUnitState (0x8023b, <4)
    core.player_trig_geom_mut()
        .triggers
        .event_ctx
        .slot6_event_id = Some(0x3b);
    core.player_trig_geom_mut()
        .triggers
        .event_ctx
        .event_unit_state = 3;
    assert_eq!(call_ok(&mut core, "GetEventUnitState", &[]).value, 3);
    core.player_trig_geom_mut()
        .triggers
        .event_ctx
        .event_unit_state = 4;
    assert_eq!(call_ok(&mut core, "GetEventUnitState", &[]).value, 0);

    // B8: GetEventTargetUnit ({60, 61} vs 62)
    core.player_trig_geom_mut()
        .triggers
        .event_ctx
        .slot6_event_id = Some(60);
    assert_eq!(call_ok(&mut core, "GetEventTargetUnit", &[]).value, 0x90002);
    core.player_trig_geom_mut()
        .triggers
        .event_ctx
        .slot6_event_id = Some(61);
    assert_eq!(call_ok(&mut core, "GetEventTargetUnit", &[]).value, 0x90002);
    core.player_trig_geom_mut()
        .triggers
        .event_ctx
        .slot6_event_id = Some(62);
    assert_eq!(call_ok(&mut core, "GetEventTargetUnit", &[]).value, 0);

    // B9: GetTriggeringRegion ({5, 6} vs 7) & GetWinningPlayer (0 vs 1)
    core.player_trig_geom_mut()
        .triggers
        .event_ctx
        .slot6_event_id = Some(5);
    assert_eq!(
        call_ok(&mut core, "GetTriggeringRegion", &[]).value,
        0x90001
    );
    core.player_trig_geom_mut()
        .triggers
        .event_ctx
        .slot6_event_id = Some(6);
    assert_eq!(
        call_ok(&mut core, "GetTriggeringRegion", &[]).value,
        0x90001
    );
    core.player_trig_geom_mut()
        .triggers
        .event_ctx
        .slot6_event_id = Some(7);
    assert_eq!(call_ok(&mut core, "GetTriggeringRegion", &[]).value, 0);

    core.set_ctx_slot3(0x10002);
    core.player_trig_geom_mut()
        .triggers
        .event_ctx
        .slot6_event_id = Some(0);
    assert_eq!(call_ok(&mut core, "GetWinningPlayer", &[]).value, 0x10002);
    assert_eq!(call_ok(&mut core, "GetTriggerEventId", &[]).value, 0);
    core.player_trig_geom_mut()
        .triggers
        .event_ctx
        .slot6_event_id = Some(1);
    assert_eq!(call_ok(&mut core, "GetWinningPlayer", &[]).value, 0);

    // B10: ChatString* 门控 0x80260（拒绝外部 0x80210！）
    {
        let ctx = &mut core.player_trig_geom_mut().triggers.event_ctx;
        ctx.slot6_event_id = Some(0x10); // 0x80210 -> REJECT!
        ctx.chat_string = "-apem".to_string();
        ctx.chat_string_id = 1;
        ctx.chat_string_matched = "-ap".to_string();
        ctx.chat_string_matched_id = 2;
    }
    assert_eq!(call_ok(&mut core, "GetEventPlayerChatString", &[]).value, 0);
    assert_eq!(
        call_ok(&mut core, "GetEventPlayerChatStringMatched", &[]).value,
        0
    );
    assert!(core
        .player_trig_geom_mut()
        .triggers
        .event_ctx
        .forward_player_chat_0x80260("-apem", 1, "-ap", 2, false));
    assert_eq!(call_ok(&mut core, "GetTriggerEventId", &[]).value, 0x60);
    assert_eq!(call_ok(&mut core, "GetEventPlayerChatString", &[]).value, 1);
    assert_eq!(
        call_ok(&mut core, "GetEventPlayerChatStringMatched", &[]).value,
        2
    );

    // B11 + TriggerSyncReady: 协程帧 +0x34/+0x38/+0x3c/+0x40 与 0xa0063 屏障
    call_ok(&mut core, "TriggerSleepAction", &[sl_r(2.5)]);
    call_ok(&mut core, "TriggerSyncStart", &[]);
    let fr = core.player_trig_geom().coroutine.active_frame;
    assert_eq!(
        (fr.state_34, fr.wait_obj_38, fr.syncing_3c, fr.duration_40),
        (1, 0, 1, 2.5)
    );
    assert_eq!(core.doodad_audio().wait_sound_frame.unwrap().offset, 2.5);
    assert!(!core.player_trig_geom_mut().coroutine.advance_sleep(1.0));
    assert!(core.player_trig_geom_mut().coroutine.advance_sleep(1.5));
    assert_eq!(core.player_trig_geom().coroutine.active_frame.state_34, 0);

    call_ok(&mut core, "TriggerSyncReady", &[]);
    let barriers = &core.player_trig_geom().coroutine.sync_barriers;
    assert_eq!(barriers.len(), 1);
    assert_eq!(barriers[0].cmd_id, CMD_SYNC_READY);
    let bid = barriers[0].barrier_id;
    assert_eq!(
        core.player_trig_geom().coroutine.active_frame.wait_obj_38,
        bid
    );
    assert!(core
        .player_trig_geom_mut()
        .coroutine
        .acknowledge_sync_barrier(bid));
    assert_eq!(core.player_trig_geom().coroutine.active_frame.state_34, 0);
}

/// [C] Q4 组/点/矩形/区域/荒地 19 组真字节向量（C1–C8）＋ 跨族 VolumeGroup* 交叉验收。
#[test]
fn e0327_p4_geom_region_blight_suite_c1_to_c8() {
    let mut core = TickExecCore::new();
    let p0 = PLAYER_HANDLE_BASE;
    *core.terrain_widget_mut().terrain.domain_mut() = TerrainDomain {
        min_x: -1024.0,
        min_y: -512.0,
        max_x: 1024.0,
        max_y: 512.0,
        margin: 32.0,
    };

    // C1: FirstOfGroup & GroupClear
    let g = call_ok(&mut core, "CreateGroup", &[]).value;
    let u1 = call_ok(
        &mut core,
        "CreateUnit",
        &[sl_h(p0), sl_i(0x6866_6f6f), sl_r(0.0), sl_r(0.0), sl_r(0.0)],
    )
    .value;
    call_ok(&mut core, "GroupAddUnit", &[sl_h(g), sl_h(u1)]);
    assert_eq!(call_ok(&mut core, "FirstOfGroup", &[sl_h(g)]).value, u1);
    call_ok(&mut core, "GroupClear", &[sl_h(g)]);
    assert_eq!(call_ok(&mut core, "FirstOfGroup", &[sl_h(g)]).value, 0);
    assert_eq!(call_ok(&mut core, "FirstOfGroup", &[sl_h(0)]).value, 0);

    // C2: MoveLocation & DefineStartLocationLoc
    let loc1 = call_ok(&mut core, "Location", &[sl_r(1500.0), sl_r(-800.0)]).value;
    let loc2 = call_ok(&mut core, "Location", &[sl_r(-1500.0), sl_r(900.0)]).value;
    let loc3 = call_ok(&mut core, "Location", &[sl_r(50.0), sl_r(-25.0)]).value;
    call_ok(
        &mut core,
        "MoveLocation",
        &[sl_h(loc3), sl_r(123.5), sl_r(-456.25)],
    );
    assert_eq!(
        as_f32(call_ok(&mut core, "GetLocationX", &[sl_h(loc3)])),
        123.5
    );
    assert_eq!(
        as_f32(call_ok(&mut core, "GetLocationY", &[sl_h(loc3)])),
        -456.25
    );
    call_ok(&mut core, "DefineStartLocationLoc", &[sl_i(2), sl_h(loc3)]);
    let sl2 = &core.map_host().start_locations[&2];
    assert_eq!((sl2.x, sl2.y, sl2.defined), (123.5, -456.25, true));

    // C3: GetLocationZ = max(terrain, walkable)
    core.player_trig_geom_mut().geom.default_terrain_z = Some(100.0);
    core.player_trig_geom_mut().geom.default_walkable_z = Some(180.0);
    assert_eq!(
        as_f32(call_ok(&mut core, "GetLocationZ", &[sl_h(loc3)])),
        180.0
    );
    core.player_trig_geom_mut().geom.default_walkable_z = Some(50.0);
    assert_eq!(
        as_f32(call_ok(&mut core, "GetLocationZ", &[sl_h(loc3)])),
        100.0
    );
    core.player_trig_geom_mut().geom.default_walkable_z = None;
    assert_eq!(
        as_f32(call_ok(&mut core, "GetLocationZ", &[sl_h(loc3)])),
        100.0
    );
    assert_eq!(as_f32(call_ok(&mut core, "GetLocationZ", &[sl_h(0)])), 0.0);

    // C4: GetRectCenterX / Y
    let r = call_ok(
        &mut core,
        "Rect",
        &[sl_r(200.0), sl_r(-100.0), sl_r(600.0), sl_r(300.0)],
    )
    .value;
    assert_eq!(
        as_f32(call_ok(&mut core, "GetRectCenterX", &[sl_h(r)])),
        400.0
    );
    assert_eq!(
        as_f32(call_ok(&mut core, "GetRectCenterY", &[sl_h(r)])),
        100.0
    );
    assert_eq!(
        as_f32(call_ok(&mut core, "GetRectCenterX", &[sl_h(0)])),
        0.0
    );
    assert_eq!(
        as_f32(call_ok(&mut core, "GetRectCenterY", &[sl_h(0)])),
        0.0
    );

    // C5: MoveRectTo / MoveRectToLoc（不钳制地图域！）
    call_ok(
        &mut core,
        "MoveRectTo",
        &[sl_h(r), sl_r(5000.0), sl_r(-4000.0)],
    );
    let moved = core.rects()[&r];
    assert_eq!(
        (moved.min_y, moved.min_x, moved.max_y, moved.max_x),
        (-4200.0, 4800.0, -3800.0, 5200.0)
    );
    call_ok(&mut core, "MoveRectToLoc", &[sl_h(r), sl_h(loc3)]);
    assert_eq!(
        as_f32(call_ok(&mut core, "GetRectCenterX", &[sl_h(r)])),
        123.5
    );
    assert_eq!(
        as_f32(call_ok(&mut core, "GetRectCenterY", &[sl_h(r)])),
        -456.25
    );

    // C6: SetRect / SetRectFromLoc / RectFromLoc（钳至 [-1024,992]×[-512,480] 并折叠）
    call_ok(
        &mut core,
        "SetRect",
        &[
            sl_h(r),
            sl_r(2000.0),
            sl_r(800.0),
            sl_r(-2000.0),
            sl_r(-900.0),
        ],
    );
    let clamped = core.rects()[&r];
    assert_eq!(
        (clamped.min_y, clamped.min_x, clamped.max_y, clamped.max_x),
        (-512.0, -1024.0, 480.0, 992.0)
    );
    call_ok(
        &mut core,
        "SetRectFromLoc",
        &[sl_h(r), sl_h(loc1), sl_h(loc2)],
    );
    let clamped2 = core.rects()[&r];
    assert_eq!(
        (
            clamped2.min_y,
            clamped2.min_x,
            clamped2.max_y,
            clamped2.max_x
        ),
        (-512.0, -1024.0, 480.0, 992.0)
    );
    let rfl = call_ok(&mut core, "RectFromLoc", &[sl_h(loc1), sl_h(loc2)]).value;
    let clamped3 = core.rects()[&rfl];
    assert_eq!(
        (
            clamped3.min_y,
            clamped3.min_x,
            clamped3.max_y,
            clamped3.max_x
        ),
        (-512.0, -1024.0, 480.0, 992.0)
    );
    assert_eq!(
        call_ok(&mut core, "RectFromLoc", &[sl_h(0), sl_h(loc2)]).value,
        0
    );

    // C7: Region 格量化（/32 + floor）与矩形 max+1 闭区间
    let reg = call_ok(&mut core, "CreateRegion", &[]).value;
    call_ok(
        &mut core,
        "RegionAddCell",
        &[sl_h(reg), sl_r(-1024.0 + 191.9), sl_r(-512.0 + 96.1)],
    );
    assert!(core.player_trig_geom().geom.regions[&reg]
        .cells
        .contains(&(5, 3)));
    assert_eq!(
        call_ok(
            &mut core,
            "IsPointInRegion",
            &[sl_h(reg), sl_r(-1024.0 + 160.0), sl_r(-512.0 + 127.9)]
        )
        .value,
        1
    );
    assert_eq!(
        call_ok(
            &mut core,
            "IsPointInRegion",
            &[sl_h(reg), sl_r(-1024.0 + 192.0), sl_r(-512.0 + 96.0)]
        )
        .value,
        0
    );
    let loc_hit = call_ok(
        &mut core,
        "Location",
        &[sl_r(-1024.0 + 165.0), sl_r(-512.0 + 100.0)],
    )
    .value;
    assert_eq!(
        call_ok(&mut core, "IsLocationInRegion", &[sl_h(reg), sl_h(loc_hit)]).value,
        1
    );
    call_ok(
        &mut core,
        "RegionClearCellAtLoc",
        &[sl_h(reg), sl_h(loc_hit)],
    );
    assert_eq!(
        call_ok(&mut core, "IsLocationInRegion", &[sl_h(reg), sl_h(loc_hit)]).value,
        0
    );
    call_ok(&mut core, "RegionAddCellAtLoc", &[sl_h(reg), sl_h(loc_hit)]);
    assert_eq!(
        call_ok(&mut core, "IsLocationInRegion", &[sl_h(reg), sl_h(loc_hit)]).value,
        1
    );
    call_ok(
        &mut core,
        "RegionClearCell",
        &[sl_h(reg), sl_r(-1024.0 + 160.0), sl_r(-512.0 + 96.0)],
    );
    assert!(core.player_trig_geom().geom.regions[&reg].cells.is_empty());

    let r_box = call_ok(
        &mut core,
        "Rect",
        &[
            sl_r(-1024.0),
            sl_r(-512.0),
            sl_r(-1024.0 + 64.0),
            sl_r(-512.0 + 32.0),
        ],
    )
    .value;
    call_ok(&mut core, "RegionAddRect", &[sl_h(reg), sl_h(r_box)]);
    let got_rc: Vec<(i32, i32)> = core.player_trig_geom().geom.regions[&reg]
        .cells
        .iter()
        .copied()
        .collect();
    assert_eq!(got_rc, vec![(0, 0), (0, 1), (1, 0), (1, 1), (2, 0), (2, 1)]);
    call_ok(&mut core, "RegionClearRect", &[sl_h(reg), sl_h(r_box)]);
    assert!(core.player_trig_geom().geom.regions[&reg].cells.is_empty());
    call_ok(&mut core, "RemoveRegion", &[sl_h(reg)]);
    assert!(core.player_trig_geom().geom.regions[&reg].destroy_requested);

    // C8: SetBlightRect 128 格对齐 [-190,-65,63,193] -> [-128,-128,0,256] & pathbit 0x20
    let r_bl = call_ok(
        &mut core,
        "Rect",
        &[sl_r(-65.0), sl_r(-190.0), sl_r(193.0), sl_r(63.0)],
    )
    .value;
    call_ok(
        &mut core,
        "SetBlightRect",
        &[sl_h(p0), sl_h(r_bl), sl_b(true)],
    );
    let bw = core
        .player_trig_geom()
        .geom
        .blight_log
        .last()
        .copied()
        .unwrap();
    assert_eq!(bw.aligned_rect, [-128.0, -128.0, 0.0, 256.0]);
    assert_eq!(bw.path_bit, PATHING_BIT_BLIGHT);
    assert!(bw.add_blight);
    // 验证寻路格网已写 0x20 位（PATHING_TYPE_BLIGHTPATHING = 5 -> 阻挡返 true）
    assert_eq!(
        call_ok(
            &mut core,
            "IsTerrainPathable",
            &[sl_r(-64.0), sl_r(-64.0), sl_h(5)]
        )
        .value,
        1
    );

    // 跨族复用 E-0324 D5 VolumeGroup* 交叉核验
    call_ok(&mut core, "VolumeGroupSetVolume", &[sl_h(2), sl_r(0.4)]);
    assert_eq!(core.doodad_audio().volume_groups.fades[2].target_vol, 0.4);
    call_ok(&mut core, "VolumeGroupReset", &[]);
    assert_eq!(core.doodad_audio().volume_groups.fades[2].target_vol, 1.0);
}

/// [D] Q5 计时器/时间/限时生命 18 组真字节向量（D1–D4）。
#[test]
fn e0327_p5_timer_unit_timed_life_suite_d1_to_d4() {
    let mut core = TickExecCore::new();
    let p0 = PLAYER_HANDLE_BASE;

    // D1: TimerGetTimeout / TimerGetRemaining / PauseTimer / ResumeTimer
    let t = call_ok(&mut core, "CreateTimer", &[]).value;
    call_ok(
        &mut core,
        "TimerStart",
        &[sl_h(t), sl_r(10.0), sl_b(true), sl_i(0)],
    );
    assert_eq!(
        as_f32(call_ok(&mut core, "TimerGetTimeout", &[sl_h(t)])),
        10.0
    );
    assert_eq!(
        as_f32(call_ok(&mut core, "TimerGetTimeout", &[sl_h(0)])),
        0.0
    );

    core.player_trig_geom_mut()
        .timers_units
        .timer_ext
        .get_mut(&t)
        .unwrap()
        .live_remaining_override = Some(3.25);
    assert_eq!(
        as_f32(call_ok(&mut core, "TimerGetRemaining", &[sl_h(t)])),
        3.25
    );
    assert_eq!(
        core.player_trig_geom().timers_units.timer_ext[&t].elapsed(0.0),
        6.75
    );
    // D1.3: 运行态调 ResumeTimer 为 no-op
    call_ok(&mut core, "ResumeTimer", &[sl_h(t)]);
    assert!(core.player_trig_geom().timers_units.arm_log.is_empty());
    // D1.4: PauseTimer 保存 3.25 -> +0x50 & stop_count++
    call_ok(&mut core, "PauseTimer", &[sl_h(t)]);
    assert_eq!(
        core.player_trig_geom().timers_units.timer_ext[&t].paused_remaining,
        3.25
    );
    assert_eq!(core.player_trig_geom().timers_units.stop_count, 1);
    // D1.5: 暂停态 Remaining == 3.25 & Elapsed == 6.75
    assert_eq!(
        as_f32(call_ok(&mut core, "TimerGetRemaining", &[sl_h(t)])),
        3.25
    );
    assert_eq!(
        core.player_trig_geom().timers_units.timer_ext[&t].elapsed(0.0),
        6.75
    );
    // D1.6: 暂停态 ResumeTimer 以 (3.25, 0x80272, periodic=true) 重挂
    call_ok(&mut core, "ResumeTimer", &[sl_h(t)]);
    let arm = core.player_trig_geom().timers_units.arm_log[0];
    assert_eq!(
        (arm.handle, arm.duration, arm.event_id, arm.periodic),
        (t, 3.25, EVENT_TIMER_EXPIRE, true)
    );

    // D2: SetUnitBlendTime & SetUnitTimeScale
    let u = call_ok(
        &mut core,
        "CreateUnit",
        &[sl_h(p0), sl_i(0x6866_6f6f), sl_r(0.0), sl_r(0.0), sl_r(0.0)],
    )
    .value;
    for v in [-0.5f32, 0.0, 1e-8, 0.25, 1.0, 3.0] {
        call_ok(&mut core, "SetUnitBlendTime", &[sl_h(u), sl_r(v)]);
    }
    let blend_en: Vec<bool> = core
        .player_trig_geom()
        .timers_units
        .blend_log
        .iter()
        .map(|e| e.enabled)
        .collect();
    let blend_val: Vec<f32> = core
        .player_trig_geom()
        .timers_units
        .blend_log
        .iter()
        .filter_map(|e| e.written_value)
        .collect();
    assert_eq!(blend_en, vec![false, false, false, true, true, true]);
    assert_eq!(blend_val, vec![0.25, 1.0, 1.0]);

    call_ok(&mut core, "SetUnitTimeScale", &[sl_h(u), sl_r(2.5)]);
    call_ok(&mut core, "PauseUnit", &[sl_h(u), sl_b(true)]);
    call_ok(&mut core, "SetUnitTimeScale", &[sl_h(u), sl_r(0.0)]);
    assert_eq!(
        core.player_trig_geom().timers_units.unit_time_face[&u].time_scale_300,
        0.0
    );
    assert_eq!(
        core.player_trig_geom().timers_units.sprite_time_scale_log,
        vec![(u, 2.5)]
    );

    // D3: SetUnitFacingTimed（<=0.1f 转发 SetUnitFacing；0.3s 步长角速率；同角 <2e-7 早退）
    call_ok(
        &mut core,
        "SetUnitFacingTimed",
        &[sl_h(u), sl_r(90.0), sl_r(0.1)],
    );
    assert_eq!(core.units()[&u].face, 90.0);
    assert!(core
        .player_trig_geom()
        .timers_units
        .facing_timed_log
        .is_empty());
    call_ok(
        &mut core,
        "SetUnitFacingTimed",
        &[sl_h(u), sl_r(90.0), sl_r(-1.0)],
    );
    assert!(core
        .player_trig_geom()
        .timers_units
        .facing_timed_log
        .is_empty());

    // 复位朝向为 0 rad，测 90deg / 0.3s -> target ≈ pi/2, rate ≈ (pi/2)/10
    call_ok(&mut core, "SetUnitFacing", &[sl_h(u), sl_r(0.0)]);
    call_ok(
        &mut core,
        "SetUnitFacingTimed",
        &[sl_h(u), sl_r(90.0), sl_r(0.3)],
    );
    let log = &core.player_trig_geom().timers_units.facing_timed_log;
    assert_eq!(log.len(), 1);
    assert!((log[0].target_rad - std::f32::consts::FRAC_PI_2).abs() < 1e-4);
    assert!((log[0].rate - std::f32::consts::FRAC_PI_2 / 10.0).abs() < 1e-4);
    // 同朝向 delta=0 -> <2e-7 早退
    call_ok(&mut core, "SetUnitFacing", &[sl_h(u), sl_r(90.0)]);
    call_ok(
        &mut core,
        "SetUnitFacingTimed",
        &[sl_h(u), sl_r(90.0), sl_r(0.3)],
    );
    assert_eq!(
        core.player_trig_geom().timers_units.facing_timed_log.len(),
        1
    );

    // D4: UnitApplyTimedLife（7+1 族 4CC + 人口退还防重退 + dur<=0 跳过）& UnitPauseTimedLife & 到期致死
    core.unit_attrs_mut().register_type_data(
        0x6866_6f6f,
        UnitTypeDataFace {
            food_used: 3,
            ..UnitTypeDataFace::default()
        },
    );
    core.unit_attrs_mut().record_or_default_mut(u).flags_64 = unit_field_bits::FLAGS_64_FOOD_MASK;
    core.terrain_widget_mut().register_widget(
        u,
        WidgetRecord::new(
            WidgetKind::Unit,
            100.0,
            0.0,
            100.0,
            0.0,
            (0.0, 0.0),
            (0.0, 0.0),
        ),
    );
    call_ok(&mut core, "SetPlayerState", &[sl_h(p0), sl_h(5), sl_i(10)]); // FOOD_USED = 10
    core.player_trig_geom_mut().timers_units.arm_log.clear();

    // D4.1 & D4.2: 'BHwe' + 15.0s -> 路由 BHwe + SUMMONED(4) + bit80 + 挂 0xd01c4 + 退 -3 人口并清 0x300
    call_ok(
        &mut core,
        "UnitApplyTimedLife",
        &[sl_h(u), sl_i(0x4248_7765), sl_r(15.0)],
    );
    let tl = core.player_trig_geom().timers_units.timed_lives[&u];
    assert_eq!(tl.buff_id, 0x4248_7765);
    assert_eq!(
        core.units()[&u].class_bits_248 & UNIT_TYPE_SUMMONED_BIT,
        UNIT_TYPE_SUMMONED_BIT
    );
    assert_eq!(tl.flags_20 & 0x80, 0x80);
    let last_arm = *core.player_trig_geom().timers_units.arm_log.last().unwrap();
    assert_eq!(
        (last_arm.duration, last_arm.event_id, last_arm.periodic),
        (15.0, EVENT_TIMED_LIFE_EXPIRE, false)
    );
    assert_eq!(core.player_state(0, 5), Some(7)); // 10 - 3
    assert_eq!(core.unit_attrs().record(u).unwrap().flags_64 & 0x300, 0);

    // D4.3 & D4.4: 未知 4CC 回落 BTLF；dur<=0 不置 bit80、不挂表；不重复退人口
    core.player_trig_geom_mut().timers_units.arm_log.clear();
    call_ok(
        &mut core,
        "UnitApplyTimedLife",
        &[sl_h(u), sl_i(0x5858_5858), sl_r(0.0)],
    );
    let tl2 = core.player_trig_geom().timers_units.timed_lives[&u];
    assert_eq!(tl2.buff_id, FOURCC_BTLF);
    assert_eq!(tl2.flags_20 & 0x80, 0);
    assert!(core.player_trig_geom().timers_units.arm_log.is_empty());
    assert_eq!(core.player_state(0, 5), Some(7)); // no double refund!
    let refund_count = core
        .player_trig_geom()
        .timers_units
        .timed_life_log
        .iter()
        .filter(|e| matches!(e, TimedLifeEvent::FoodRefunded { .. }))
        .count();
    assert_eq!(refund_count, 1);

    // D4.5 & D4.6: 重挂 10s 后暂停（存 3.25/+0xac 与 6.75/+0xa4 并停表）再恢复（重挂 3.25 并清 +0xac）
    call_ok(
        &mut core,
        "UnitApplyTimedLife",
        &[sl_h(u), sl_i(FOURCC_BTLF as i32), sl_r(10.0)],
    );
    {
        let st = core
            .player_trig_geom_mut()
            .timers_units
            .timed_lives
            .get_mut(&u)
            .unwrap();
        st.live_rem_override = Some(3.25);
        st.live_elapsed_override = Some(6.75);
    }
    let stops_before = core.player_trig_geom().timers_units.stop_count;
    call_ok(&mut core, "UnitPauseTimedLife", &[sl_h(u), sl_b(true)]);
    let st_p = core.player_trig_geom().timers_units.timed_lives[&u];
    assert_eq!(
        (st_p.remaining_ac, st_p.elapsed_a4, st_p.timer_armed),
        (3.25, 6.75, false)
    );
    assert_eq!(
        core.player_trig_geom().timers_units.stop_count,
        stops_before + 1
    );

    core.player_trig_geom_mut().timers_units.arm_log.clear();
    call_ok(&mut core, "UnitPauseTimedLife", &[sl_h(u), sl_b(false)]);
    let st_u = core.player_trig_geom().timers_units.timed_lives[&u];
    assert_eq!(st_u.remaining_ac, 0.0);
    assert!(st_u.timer_armed);
    let rearm = *core.player_trig_geom().timers_units.arm_log.last().unwrap();
    assert_eq!(
        (rearm.duration, rearm.event_id),
        (3.25, EVENT_TIMED_LIFE_EXPIRE)
    );

    // D4.7: 到期致死（bit80=1 -> SetWidgetLife(0.0f)）
    assert!(core.expire_unit_timed_life(u));
    assert_eq!(core.units()[&u].states.get(&0).copied(), Some(0.0));
    assert_eq!(core.terrain_widget().widgets[&u].get_life(), 0.0);
}

#[test]
fn e0327_all_89_natives_bridge_smoke_ok() {
    let mut core = TickExecCore::new();
    for spec in E0327_NATIVES {
        let res = core.try_call(spec.name, &[]);
        assert!(
            res.is_ok(),
            "E-0327 {} 空参桥调用应 Ok，实际：{res:?}",
            spec.name
        );
    }
}

/// `TriggerClearActions`（`0x6f1f90a0`→`FUN_6f278dc0`，E-0245 增补 JGAP-EV Q2）
/// 的清链与动作包装同步：壳 null 支静默 void、类型门拒零副作用、只清 `+0x44`
/// 动作链（条件／计数保持）、旧 triggeraction 包装句柄不得误删清空后同 code
/// 入口的新动作。`TriggerRemoveAction` 对照面＝`0x6f1fa420`→`0x6f27b7b0`。
#[test]
fn e0327_trigger_clear_actions_wrapper_sync() {
    let mut core = TickExecCore::new();
    let t1 = call_ok(&mut core, "CreateTrigger", &[]).value;
    let t2 = call_ok(&mut core, "CreateTrigger", &[]).value;
    let cond = call_ok(&mut core, "Condition", &[sl_i(700)]).value;
    let tc = call_ok(&mut core, "TriggerAddCondition", &[sl_h(t1), sl_h(cond)]).value;
    let w1 = call_ok(&mut core, "TriggerAddAction", &[sl_h(t1), sl_i(901)]).value;
    let w2 = call_ok(&mut core, "TriggerAddAction", &[sl_h(t1), sl_i(902)]).value;
    let w_other = call_ok(&mut core, "TriggerAddAction", &[sl_h(t2), sl_i(903)]).value;
    assert!(w1 != 0 && w2 != 0 && w_other != 0);
    if let Some(TrigObj::Trigger {
        eval_count_058,
        exec_count_05c,
        gate_kind_064,
        last_result_074,
        ..
    }) = core.host.trigger_mut(t1)
    {
        *eval_count_058 = 5;
        *exec_count_05c = 2;
        *gate_kind_064 = 3;
        *last_result_074 = 1;
    }

    // 句柄无效 / 类型不符（条件包装 tc）：静默 void，包装表与动作链均不变。
    assert!(core.try_call("TriggerClearActions", &[]).is_ok());
    assert!(core.try_call("TriggerClearActions", &[sl_h(0)]).is_ok());
    assert!(core.try_call("TriggerClearActions", &[sl_h(tc)]).is_ok());
    assert_eq!(core.player_trig_geom().triggers.action_wrappers.len(), 3);

    // 命中：清 t1 动作链；条件、计数、另一触发器与 t2 的包装全保持。
    call_ok(&mut core, "TriggerClearActions", &[sl_h(t1)]);
    if let Some(TrigObj::Trigger {
        actions,
        conditions,
        eval_count_058,
        exec_count_05c,
        gate_kind_064,
        last_result_074,
        ..
    }) = core.host.object(t1)
    {
        assert!(actions.is_empty(), "动作链应清空");
        assert_eq!(conditions, &[cond], "条件链保留");
        assert_eq!(
            (
                *eval_count_058,
                *exec_count_05c,
                *gate_kind_064,
                *last_result_074
            ),
            (5, 2, 3, 1),
            "计数/裸值保留"
        );
    } else {
        panic!("应命中触发器");
    }
    if let Some(TrigObj::Trigger { actions, .. }) = core.host.object(t2) {
        assert_eq!(actions, &[903], "另一触发器不受影响");
    } else {
        panic!("应命中 t2");
    }
    {
        let wrappers = &core.player_trig_geom().triggers.action_wrappers;
        assert!(!wrappers.contains_key(&w1), "清链后旧包装 {w1} 应失效");
        assert!(!wrappers.contains_key(&w2), "清链后旧包装 {w2} 应失效");
        assert_eq!(wrappers.get(&w_other), Some(&(t2, 903)));
    }

    // 旧包装句柄对 TriggerRemoveAction 为 no-op：不误删清空后同入口的新动作。
    let w3 = call_ok(&mut core, "TriggerAddAction", &[sl_h(t1), sl_i(901)]).value;
    assert_ne!(w3, 0);
    call_ok(&mut core, "TriggerRemoveAction", &[sl_h(t1), sl_h(w1)]);
    call_ok(&mut core, "TriggerRemoveAction", &[sl_h(t1), sl_h(w2)]);
    if let Some(TrigObj::Trigger { actions, .. }) = core.host.object(t1) {
        assert_eq!(actions, &[901], "旧包装误删了新动作");
    } else {
        panic!("应命中触发器");
    }

    // 新包装仍可精确摘除。
    call_ok(&mut core, "TriggerRemoveAction", &[sl_h(t1), sl_h(w3)]);
    if let Some(TrigObj::Trigger { actions, .. }) = core.host.object(t1) {
        assert!(actions.is_empty());
    } else {
        panic!("应命中触发器");
    }

    // 重复清空＝空链静默 void。
    call_ok(&mut core, "TriggerClearActions", &[sl_h(t1)]);
    call_ok(&mut core, "TriggerClearActions", &[sl_h(t1)]);
}
