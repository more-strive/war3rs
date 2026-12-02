//! E-0313 昼夜/天空・天气/闪电/特效・图像/贴花/漂浮文字首批契约 E1–E6 验收套件
//! （2026-12-02 E2-W 纯消费写码窗；零 REA job、零 War3.exe 启动）。

#![allow(dead_code)]

mod common;
mod fx_env_e0313;

use std::collections::BTreeSet;
use std::path::Path;

use war3::jass::slot_kind;
use war3::objdb::EffectChain;
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::TickExecCore;
use war3::world_runtime::fx_env::daynight::{
    DayNightConstants, DayNightState, FloatStatAttr, GameStateDispatchArm, EVT_BECOME_DAY,
    EVT_BECOME_NIGHT, EVT_DAYNIGHT_CHECK, EVT_TIME_WRAP,
};
use war3::world_runtime::fx_env::effect::{
    EffectDestroyAction, EffectDomainGate, EffectManager, EffectTypeArm, EFFECT_HANDLE_BASE,
};
use war3::world_runtime::fx_env::image_splat::UberSplatDataTable;
use war3::world_runtime::fx_env::lightning::{
    LightningDataRow, LightningDataTable, LightningManager,
};
use war3::world_runtime::fx_env::pack_argb_unclamped_f32;
use war3::world_runtime::fx_env::weather::WeatherDataTable;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

const E0313_NATIVES: [&str; 61] = [
    // E1 昼夜与天空（5）
    "GetTimeOfDayScale",
    "SetTimeOfDayScale",
    "SuspendTimeOfDay",
    "SetDayNightModels",
    "SetSkyModel",
    // E3 特效与技能特效（13）
    "AddSpecialEffect",
    "AddSpecialEffectLoc",
    "AddSpecialEffectTarget",
    "AddSpellEffect",
    "AddSpellEffectById",
    "AddSpellEffectByIdLoc",
    "AddSpellEffectLoc",
    "AddSpellEffectTarget",
    "AddSpellEffectTargetById",
    "DestroyEffect",
    "ConvertEffectType",
    "GetAbilityEffect",
    "GetAbilityEffectById",
    // E2 闪电（10）
    "AddLightning",
    "AddLightningEx",
    "DestroyLightning",
    "MoveLightning",
    "MoveLightningEx",
    "GetLightningColorA",
    "GetLightningColorR",
    "GetLightningColorG",
    "GetLightningColorB",
    "SetLightningColor",
    // E4 天气（3）
    "AddWeatherEffect",
    "EnableWeatherEffect",
    "RemoveWeatherEffect",
    // E5 图像（10）
    "CreateImage",
    "DestroyImage",
    "ShowImage",
    "SetImageConstantHeight",
    "SetImagePosition",
    "SetImageColor",
    "SetImageRender",
    "SetImageRenderAlways",
    "SetImageAboveWater",
    "SetImageType",
    // E5 地面贴花（7）
    "CreateUbersplat",
    "DestroyUbersplat",
    "ResetUbersplat",
    "FinishUbersplat",
    "ShowUbersplat",
    "SetUbersplatRender",
    "SetUbersplatRenderAlways",
    // E6 漂浮文字（13）
    "CreateTextTag",
    "DestroyTextTag",
    "SetTextTagText",
    "SetTextTagPos",
    "SetTextTagPosUnit",
    "SetTextTagColor",
    "SetTextTagVelocity",
    "SetTextTagVisibility",
    "SetTextTagSuspended",
    "SetTextTagPermanent",
    "SetTextTagAge",
    "SetTextTagLifespan",
    "SetTextTagFadepoint",
];

fn repo_root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_evidence(rel: &str) -> Vec<u8> {
    std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

fn hex32(d: &[u8; 32]) -> String {
    d.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256_lf(bytes: &[u8]) -> String {
    let lf: Vec<u8> = bytes.iter().copied().filter(|&b| b != b'\r').collect();
    hex32(&common::sha256(&lf))
}

fn slot_i(v: i32) -> Slot {
    Slot {
        kind: slot_kind::INTEGER,
        value: v,
    }
}

fn slot_r(v: f32) -> Slot {
    Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    }
}

fn slot_b(v: bool) -> Slot {
    Slot {
        kind: slot_kind::BOOLEAN,
        value: i32::from(v),
    }
}

fn slot_h(v: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: v,
    }
}

fn slot_s(v: i32) -> Slot {
    Slot {
        kind: slot_kind::STRING,
        value: v,
    }
}

#[test]
fn f0_evidence_pins_and_mpq_resources() {
    let st = read_evidence("evidence/summaries/e0313-fx-env-static.txt");
    assert_eq!(
        sha256_lf(&st),
        "910cbad652ec96638fe30e71048f154ead258493be080132dedc442b4a366835"
    );
    assert!(String::from_utf8_lossy(&st).contains("自检汇总：16 / 16"));

    let em = read_evidence("evidence/summaries/e0313-fx-env-emu.txt");
    assert_eq!(
        sha256_lf(&em),
        "1483ba5a8c2e05aa883f151534a1256e58c7f417b6445ef817652ab574a5aa1b"
    );
    assert!(String::from_utf8_lossy(&em).contains("checks: 90 / 90"));

    assert_eq!(
        sha256_lf(&read_evidence(
            "evidence/parsers/probe_e0313_fx_env_static.py"
        )),
        "d6f23e0b8d3b433d84f1a159df7d351225f6b8e9a86eeea038e99ff3532ae954"
    );
    assert_eq!(
        sha256_lf(&read_evidence("evidence/parsers/probe_e0313_fx_env_emu.py")),
        "340196c94f775e569ad43702def9096a66600ac6d6edf1537ee57008f6aaadb9"
    );

    let mut chain = EffectChain::open(Path::new(CORPUS)).expect("open MPQ chain");

    let misc = chain
        .read_effective(b"Units\\MiscData.txt")
        .expect("MiscData");
    assert_eq!(misc.bytes.len(), 2248);
    assert_eq!(
        hex32(&common::sha256(&misc.bytes)),
        "430bbacfba248704c26fa3c3174bc0d57e0b2719383caf0335871bb503450e68"
    );
    let consts = DayNightConstants::parse_misc_data(std::str::from_utf8(&misc.bytes).unwrap());
    assert_eq!(consts, DayNightConstants::default());

    let lt = chain
        .read_effective(b"Splats\\LightningData.slk")
        .expect("LightningData");
    assert_eq!(lt.bytes.len(), 3539);
    assert_eq!(
        hex32(&common::sha256(&lt.bytes)),
        "5583399165cde9505c0b9579bab60e0f56989b79ec0f6a189fcec4f5c2954ebe"
    );
    let ltab = LightningDataTable::from_slk_bytes(&lt.bytes).expect("parse LightningData");
    assert_eq!(ltab.len(), 15);
    let clpb = ltab.get("CLPB").expect("CLPB row");
    assert_eq!(
        clpb.texture_path.as_deref(),
        Some("ReplaceableTextures\\Weather\\Lightning.blp")
    );
    assert_eq!(
        (clpb.avg_seg_len, clpb.width, clpb.color),
        (100.0, 50.0, 0xFFFF_FFFF)
    );

    let wt = chain
        .read_effective(b"TerrainArt\\Weather.slk")
        .expect("Weather.slk");
    assert_eq!(wt.bytes.len(), 13095);
    assert_eq!(
        hex32(&common::sha256(&wt.bytes)),
        "9102c66f3693e4156a884711515a988cc901019ca119f08a38eeddd12988301e"
    );
    let wtab = WeatherDataTable::from_slk_bytes(&wt.bytes).expect("parse Weather");
    assert_eq!(wtab.len(), 21);
    let rahr = wtab
        .get(u32::from_le_bytes(*b"RAhr"))
        .expect("RAhr row in Weather.slk");
    assert_eq!(rahr.ambient_sound, "AmbientSoundRain");
    assert_eq!(
        wtab.ambient_sound(u32::from_le_bytes(*b"RAhr")),
        Some("AmbientSoundRain")
    );

    let ub = chain
        .read_effective(b"Splats\\UberSplatData.slk")
        .expect("UberSplatData");
    assert_eq!(ub.bytes.len(), 17926);
    assert_eq!(
        hex32(&common::sha256(&ub.bytes)),
        "eb54ec7249ee68858f2ec1e991d7bc8f9d29ae0952d349ddc3e5d1af8d58b2fb"
    );
    let utab = UberSplatDataTable::from_slk_bytes(&ub.bytes).expect("parse UberSplatData");
    assert_eq!(utab.len(), 53);
    assert_eq!(
        utab.get("TEST").expect("TEST row").texture_path,
        "ReplaceableTextures\\Splats\\TestUberSplat"
    );
}

#[test]
fn e1_daynight_scale_suspend_rate_dispatch_models() {
    // A1: 7 组钳制与差报
    let a1_cases: [(f32, f32, f32, f32, f32, u32, u32); 7] = [
        (1.0, 0.0, 0.0, -f32::MAX, f32::MAX, 0x3F80_0000, 0x3FC0_0000),
        (0.5, 0.0, 0.0, -f32::MAX, f32::MAX, 0x3F00_0000, 0x4000_0000),
        (10.0, 0.0, 0.0, 0.0, 1.0, 0x3F80_0000, 0x3FC0_0000),
        (-3.0, 0.0, 0.0, 0.0, 1.0, 0x0000_0000, 0x4020_0000),
        (0.25, 2.0, 0.5, 0.0, 1.0, 0x3F80_0000, 0x3FC0_0000),
        (0.25, 2.0, 0.5, 0.0, 0.75, 0x3F40_0000, 0x3FE0_0000),
        (0.1, -1.0, 0.05, 0.0, 1.0, 0x3D4C_CCCD, 0x401C_CCCC),
    ];
    for (base, vel, eval, lo, hi, want_read, want_diff) in a1_cases {
        let mut dn = DayNightState::new();
        dn.scale_attr = FloatStatAttr {
            base,
            vel,
            eval,
            lo,
            hi,
        };
        assert_eq!(dn.get_time_of_day_scale().to_bits(), want_read);
        let diff = dn.set_time_of_day_scale(2.5);
        assert_eq!(diff.to_bits(), want_diff);
        assert_eq!(dn.rearm_count, 1);
    }

    // A2: 8 分支
    let mut dn = DayNightState::new();
    dn.rearm_clock();
    dn.rearm_count = 0;
    dn.suspend_time_of_day(true);
    assert_eq!(
        (
            dn.suspend_flags,
            dn.last_token_vcalls.as_slice(),
            dn.rearm_count
        ),
        (1, &[8, 0][..], 0)
    );
    dn.rearm_clock();
    dn.driver_token.as_mut().unwrap().refcount = 2;
    dn.suspend_time_of_day(true);
    assert_eq!(dn.last_token_vcalls, vec![8]);
    dn.suspend_time_of_day(true);
    assert!(dn.last_token_vcalls.is_empty());
    dn.rearm_count = 0;
    dn.suspend_time_of_day(false);
    assert_eq!((dn.suspend_flags, dn.rearm_count), (0, 1));
    dn.suspend_time_of_day(false);
    assert_eq!(dn.rearm_count, 2);
    dn.suspend_flags = 5;
    dn.suspend_time_of_day(false);
    assert_eq!((dn.suspend_flags, dn.rearm_count), (4, 2));
    dn.suspend_flags = 0;
    dn.set_time_of_day_scale(0.0);
    assert_eq!(dn.rearm_count, 3);
    dn.suspend_flags = 1;
    dn.set_time_of_day_scale(0.0);
    assert_eq!(dn.rearm_count, 3);

    // A3: 12 组软浮点推进率逐位 + 门①/门②
    let a3_cases: [(f32, f32, f32, u32); 12] = [
        (1.0, 24.0, 480.0, 0x3D4C_CCCD),
        (0.5, 24.0, 480.0, 0x3CCC_CCCD),
        (0.0, 24.0, 480.0, 0x0000_0000),
        (2.0, 24.0, 480.0, 0x3DCC_CCCD),
        (10.0, 24.0, 480.0, 0x3F00_0000),
        (0.1, 24.0, 480.0, 0x3BA3_D70A),
        (1.0, 24.0, 240.0, 0x3DCC_CCCD),
        (3.0, 12.0, 600.0, 0x3D75_C290),
        (0.333, 24.0, 480.0, 0x3C88_6595),
        (-1.0, 24.0, 480.0, 0xBD4C_CCCD),
        (0.07, 24.0, 480.0, 0x3B65_6041),
        (1.0, 24.0, 1440.0, 0x3C88_8888),
    ];
    for (s, h, l, want) in a3_cases {
        assert_eq!(DayNightState::compute_rate(s, h, l).to_bits(), want);
    }

    // A4: 19 键跳表 + Wrap 差报 c0f00000 (from 7.5)
    assert_eq!(
        DayNightState::classify_event_key(0x80261),
        GameStateDispatchArm::Ret1
    );
    assert_eq!(
        DayNightState::classify_event_key(EVT_TIME_WRAP),
        GameStateDispatchArm::Wrap
    );
    assert_eq!(
        DayNightState::classify_event_key(EVT_DAYNIGHT_CHECK),
        GameStateDispatchArm::DayNight
    );
    assert_eq!(
        DayNightState::classify_event_key(0x80267),
        GameStateDispatchArm::ArmB3f0
    );
    assert_eq!(
        DayNightState::classify_event_key(0x80269),
        GameStateDispatchArm::ArmDe20
    );
    assert_eq!(
        DayNightState::classify_event_key(0x8026A),
        GameStateDispatchArm::ArmB620
    );
    assert_eq!(
        DayNightState::classify_event_key(0x80271),
        GameStateDispatchArm::ArmB540
    );
    assert_eq!(
        DayNightState::classify_event_key(0x80272),
        GameStateDispatchArm::Ret1
    );
    assert_eq!(
        DayNightState::classify_event_key(0),
        GameStateDispatchArm::Ret1
    );
    dn.time_of_day = 7.5;
    dn.dispatch_event(EVT_TIME_WRAP);
    assert_eq!(dn.last_diff_bits, 0xC0F0_0000);
    assert_eq!(dn.time_of_day, 0.0);

    // A5: 16 组昼夜判别
    for t in [0.0f32, 5.99, 6.0, 6.01, 12.0, 17.99, 18.0, 23.99] {
        for old in [0i32, 1] {
            let mut s = DayNightState::new();
            s.time_of_day = t;
            s.is_day = old;
            let ev = s.classify_day_night();
            let want_day = i32::from((6.0..18.0).contains(&t));
            assert_eq!(s.is_day, want_day);
            if t < 6.0 {
                assert_eq!(s.dawn_monitor.unwrap().limit.to_bits(), 0x40C0_51EB);
                assert!(s.dusk_monitor.is_none());
            } else if t < 18.0 {
                assert_eq!(s.dawn_monitor.unwrap().limit.to_bits(), 0x40BF_AE14);
                assert_eq!(s.dusk_monitor.unwrap().limit.to_bits(), 0x4190_147A);
            } else {
                assert!(s.dawn_monitor.is_none());
                assert_eq!(s.dusk_monitor.unwrap().limit.to_bits(), 0x418F_EB85);
            }
            if want_day != old {
                let e = ev.expect("transition event");
                assert_eq!(
                    e.event_key,
                    if want_day == 1 {
                        EVT_BECOME_DAY
                    } else {
                        EVT_BECOME_NIGHT
                    }
                );
                assert_eq!(e.callback_va, 0x6F26_6010);
            } else {
                assert!(ev.is_none());
            }
        }
    }

    // A6: CGameUI 为空零动作；DayNight 惰建复用 vs Sky 先释重建
    let mut s = DayNightState::new();
    s.game_ui_alive = false;
    s.set_day_night_models(Some("d1"), Some("n1"));
    s.set_sky_model(Some("sky1"));
    assert!(s.light.day_slot.is_none() && s.light.sky_slot.is_none());
    s.game_ui_alive = true;
    s.set_day_night_models(Some("d1"), Some("n1"));
    let (d_id, n_id) = (
        s.light.day_slot.as_ref().unwrap().object_id,
        s.light.night_slot.as_ref().unwrap().object_id,
    );
    s.set_day_night_models(None, Some("n2"));
    assert_eq!(s.light.day_slot.as_ref().unwrap().object_id, d_id);
    assert_eq!(s.light.night_slot.as_ref().unwrap().object_id, n_id);
    assert_eq!(s.light.night_slot.as_ref().unwrap().load_requests, 2);
    s.set_sky_model(Some("sky1"));
    let sk1 = s.light.sky_slot.as_ref().unwrap().object_id;
    s.set_sky_model(Some("sky2"));
    assert_eq!(s.light.sky_releases, 1);
    assert_ne!(s.light.sky_slot.as_ref().unwrap().object_id, sk1);
    s.set_sky_model(None);
    assert_eq!(s.light.sky_releases, 2);
    assert!(s.light.sky_slot.is_none() && s.light.sky_rc_path.is_none());
}

#[test]
fn e2_lightning_color_handles_order_slk() {
    // B1: 9 组无钳制颜色打包
    let b1: [(f32, f32, f32, f32, u32); 9] = [
        (1.0, 1.0, 1.0, 1.0, 0xFFFF_FFFF),
        (0.0, 0.0, 0.0, 0.0, 0x0000_0000),
        (0.5, 0.25, 0.75, 1.0, 0xFF7F_3FBF),
        (1.5, 2.0, -0.5, -1.0, 0x017E_FE81),
        (255.0, 256.5, 1e10, f32::NAN, 0x0001_7F00),
        (f32::INFINITY, 0.003, 0.004, -0.004, 0xFF00_0001),
        (0.1, 0.2, 0.3, 0.4, 0x6619_334C),
        (0.996, 0.99, 1.004, 2.55, 0x8AFD_FC00),
        (-0.0039, 8_388_610.0, 1e-40, -0.0, 0x0000_0000),
    ];
    for (r, g, b, a, want) in b1 {
        assert_eq!(pack_argb_unclamped_f32(r, g, b, a), want);
    }

    // B2: 7 组 × 4 通道软浮点读取
    let mut lm = LightningManager::new();
    lm.table.insert_row(LightningDataRow {
        name: "CLPB".into(),
        comment: String::new(),
        dir: "Textures".into(),
        file: "CLPB.blp".into(),
        texture_path: Some("Textures\\CLPB.blp".into()),
        avg_seg_len: 0.1,
        width: 100.0,
        color: 0xFFAA_2CFF,
        noise_scale: 0.2,
        tex_coord_scale: 3.5,
        duration: 0.75,
        valid: true,
    });
    lm.table.insert_row(LightningDataRow {
        name: "EMPTYDIR".into(),
        comment: String::new(),
        dir: String::new(),
        file: "D.blp".into(),
        texture_path: Some("\\D.blp".into()),
        avg_seg_len: 0.0,
        width: 0.0,
        color: 0x0102_0304,
        noise_scale: 0.0,
        tex_coord_scale: 0.0,
        duration: 0.0,
        valid: true,
    });
    let h1 = lm.add_lightning_ex(
        Some("CLPB"),
        false,
        0.0,
        0.0,
        0.0,
        10.0,
        20.0,
        30.0,
        |_, _| true,
    );
    assert_eq!(h1, 1);
    let b2: [(u32, [u32; 4]); 7] = [
        (0xFFFF_FFFF, [0x3F80_0000; 4]),
        (0x0000_0000, [0x0000_0000; 4]),
        (
            0x8040_C020,
            [0x3F00_8081, 0x3E80_8081, 0x3F40_C0C1, 0x3E00_8081],
        ),
        (
            0x01FF_FE80,
            [0x3B80_8081, 0x3F80_0000, 0x3F7E_FEFF, 0x3F00_8081],
        ),
        (0x7F7F_7F7F, [0x3EFE_FEFF; 4]),
        (
            0x1234_5678,
            [0x3D90_9091, 0x3E50_D0D1, 0x3EAC_ACAD, 0x3EF0_F0F1],
        ),
        (
            0xFE10_0000,
            [0x3F7E_FEFF, 0x3D80_8081, 0x0000_0000, 0x0000_0000],
        ),
    ];
    for (col, [wa, wr, wg, wb]) in b2 {
        lm.records[0].color = col;
        assert_eq!(lm.get_lightning_color_a(1).to_bits(), wa);
        assert_eq!(lm.get_lightning_color_r(1).to_bits(), wr);
        assert_eq!(lm.get_lightning_color_g(1).to_bits(), wg);
        assert_eq!(lm.get_lightning_color_b(1).to_bits(), wb);
    }
    assert_eq!(lm.get_lightning_color_a(0), 0.0);
    assert!(!lm.set_lightning_color(0, 1.0, 1.0, 1.0, 1.0));

    // B3: 地面高先终点后起点；可见性短路先起点后终点；双销别名怪癖
    lm.ground_z_log.clear();
    let h2 = lm.add_lightning(
        Some("CLPB"),
        false,
        10.0,
        20.0,
        30.0,
        40.0,
        |x, y| 100.0 + 0.001 * x + 0.002 * y,
        |_, _| true,
    );
    assert_eq!(h2, 2);
    assert_eq!(lm.ground_z_log, vec![(30.0, 40.0), (10.0, 20.0)]);

    lm.visibility_log.clear();
    let h3 = lm.add_lightning_ex(Some("CLPB"), true, 1.0, 2.0, 0.0, 3.0, 4.0, 0.0, |x, _| {
        x == 1.0
    });
    assert_eq!(h3, 3);
    assert_eq!(lm.visibility_log, vec![(1.0, 2.0)]);
    let h4 = lm.add_lightning_ex(Some("CLPB"), true, 1.0, 2.0, 0.0, 3.0, 4.0, 0.0, |_, _| {
        false
    });
    assert_eq!(h4, 0);

    // 双销别名：连销两次 h3 → 后两次 AddLightning 得同一句柄
    assert!(lm.destroy_lightning(h3));
    assert!(lm.destroy_lightning(h3));
    let ha = lm.add_lightning_ex(
        Some("EMPTYDIR"),
        false,
        0.0,
        0.0,
        0.0,
        1.0,
        1.0,
        0.0,
        |_, _| true,
    );
    let hb = lm.add_lightning_ex(
        Some("EMPTYDIR"),
        false,
        0.0,
        0.0,
        0.0,
        2.0,
        2.0,
        0.0,
        |_, _| true,
    );
    assert_eq!((ha, hb), (h3, h3));
    assert_eq!(lm.get(ha).unwrap().texture_path.as_deref(), Some("\\D.blp"));
}

#[test]
fn e3_effects_jump_table_name_gates_destroy() {
    // 6+1 跳表 VA
    let expected = [
        (0, 0x6F32_3C60u32),
        (1, 0x6F32_65E0),
        (2, 0x6F32_3430),
        (3, 0x6F32_6340),
        (4, 0x6F32_2E60),
        (5, 0x6F32_4730),
        (6, 0x6F32_44A0),
        (7, 0x6F32_3C60),
        (-1, 0x6F32_3C60),
    ];
    for (t, va) in expected {
        assert_eq!(EffectTypeArm::from_effect_type(t).target_va(), va);
    }

    let mut em = EffectManager::new();
    // path=None 照建
    let h0 = em.add_special_effect(None, 10.0, 20.0, 3.0);
    assert_eq!(h0, EFFECT_HANDLE_BASE);
    // 域门失败返 0
    em.default_domain.flags_20 = 1;
    assert_eq!(em.add_special_effect(Some("m.mdx"), 0.0, 0.0, 0.0), 0);
    em.default_domain.flags_20 = 0;

    // AddSpecialEffectTarget: 空 attach 返 0；空格切段 + 部件附加名表
    em.widget_extra_attaches
        .insert(77, vec!["SpriteExtra".into()]);
    assert_eq!(
        em.add_special_effect_target(Some("m.mdx"), 77, true, "   "),
        0
    );
    let ht = em.add_special_effect_target(Some("m.mdx"), 77, true, "hand left");
    assert_eq!(
        em.records[&ht].attach_tokens,
        vec!["hand", "left", "SpriteExtra"]
    );

    // 名称变体门 + AddSpellEffectTarget 未知名码 0 例外
    em.ability_effects.paths.insert(
        (0, EffectTypeArm::Arm1Target0x6f3265e0, 0),
        "zero.mdx".into(),
    );
    assert_eq!(em.get_ability_effect("Unknown", 1, 0), None);
    assert_eq!(em.add_spell_effect("Unknown", 1, 0.0, 0.0, 0.0), 0);
    let h_quirk = em.add_spell_effect_target("Unknown", 1, 77, true, "origin");
    assert_ne!(
        h_quirk, 0,
        "AddSpellEffectTarget 门比较 -1，未知名以码 0 进入取值臂"
    );

    // DestroyEffect 8 组 (dur, hostDead) 矩阵 + Fogged 通知链 + 句柄门
    assert_eq!(em.destroy_effect(0, 5.0), EffectDestroyAction::Ignored);
    assert_eq!(
        em.destroy_effect(0x000F_FFFF, 5.0),
        EffectDestroyAction::Ignored
    );
    for dur in [0.0f32, 0.5, -1.0, f32::NAN] {
        for dead in [false, true] {
            let h = em.add_special_effect(Some("x.mdx"), 0.0, 0.0, 0.0);
            let rec = em.records.get_mut(&h).unwrap();
            rec.death_anim_duration = dur;
            rec.domain.state_14 = if dead { 0x8000_0000 } else { 0 };
            rec.fogged_host_keys = Some((1, u32::MAX));
            let act = em.destroy_effect(h, 5.0);
            assert!(em.records[&h].fogged_host_notified);
            match (dead, dur == 0.0) {
                (true, true) => assert_eq!(act, EffectDestroyAction::ImmediateDestroy),
                (true, false) => assert!(matches!(
                    act,
                    EffectDestroyAction::TimedDeathAnim { flag: 1, .. }
                )),
                (false, _) => assert_eq!(
                    act,
                    EffectDestroyAction::TimedEffectDeath {
                        duration: 5.0,
                        flag: 0
                    }
                ),
            }
        }
    }
    // Fogged 宿主键 (-1, -1) 跳过通知
    let hf = em.add_special_effect(Some("f.mdx"), 0.0, 0.0, 0.0);
    em.records.get_mut(&hf).unwrap().fogged_host_keys = Some((u32::MAX, u32::MAX));
    em.records.get_mut(&hf).unwrap().fogged_host_domain = EffectDomainGate::default();
    let _ = em.destroy_effect(hf, 5.0);
    assert!(!em.records[&hf].fogged_host_notified);
}

#[test]
fn e7_jass_bridge_61_natives_end_to_end() {
    let uniq: BTreeSet<&str> = E0313_NATIVES.iter().copied().collect();
    assert_eq!(uniq.len(), 61, "61 名主目标去重无重名");

    let mut core = TickExecCore::new();
    for name in E0313_NATIVES {
        let res = core.try_call(name, &[]);
        assert!(
            res.is_ok(),
            "E-0313 native {name} 空参应 ArmedOk，实得 {res:?}"
        );
    }

    // 端到端链路抽检：SetFloatGameState(2, 12.0) 同步 daynight.time_of_day
    core.try_call("SetFloatGameState", &[slot_i(2), slot_r(12.0)])
        .unwrap();
    assert_eq!(core.fx_env().daynight.time_of_day, 12.0);
    core.set_literal_strings(&[
        "SkyModel.mdx".into(),
        "ReplaceableTextures\\Splats\\Force01".into(),
        "Hello".into(),
    ]);
    core.try_call("SetSkyModel", &[slot_s(0)]).unwrap();
    assert_eq!(
        core.fx_env().daynight.light.sky_rc_path.as_deref(),
        Some("SkyModel.mdx")
    );

    let img = core
        .try_call(
            "CreateImage",
            &[
                slot_s(1),
                slot_r(128.0),
                slot_r(128.0),
                slot_r(0.0),
                slot_r(1.0),
                slot_r(2.0),
                slot_r(3.0),
                slot_r(0.0),
                slot_r(0.0),
                slot_r(0.0),
                slot_i(2),
            ],
        )
        .unwrap();
    core.try_call("SetImageAboveWater", &[slot_h(img.value), slot_b(true)])
        .unwrap();
    let flags = core.fx_env().image_splat.image(img.value).unwrap().flags;
    assert_eq!(flags & 0x600, 0x200, "U-5: JASS 桥默认 bit10=0");

    let r = core
        .try_call(
            "Rect",
            &[slot_r(0.0), slot_r(0.0), slot_r(512.0), slot_r(512.0)],
        )
        .unwrap();
    let wh = core
        .try_call("AddWeatherEffect", &[slot_h(r.value), slot_i(0x526C_6169)])
        .unwrap();
    core.try_call("EnableWeatherEffect", &[slot_h(wh.value), slot_b(true)])
        .unwrap();
    assert!(core.fx_env().weather.get(wh.value as u32).unwrap().enabled);

    let tt = core.try_call("CreateTextTag", &[]).unwrap();
    core.try_call(
        "SetTextTagText",
        &[slot_h(tt.value), slot_s(2), slot_r(0.023)],
    )
    .unwrap();
    assert_eq!(core.fx_env().texttags.get(tt.value).unwrap().text, "Hello");
}
