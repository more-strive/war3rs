//! E-0324 可破坏物/装饰物/可跟踪物（33 名）＋ 声音/音乐（33/37 名）＋ 跨族（4 名）
//! 首批契约 D1–D5 验收套件（2026-12-03 D2-W 纯消费写码窗；零 REA job、零 War3.exe 启动）。
//!
//! 覆盖：
//! - E0：四份在档证据 LF SHA-256 钉值、自检行 `142/142` 与 `85/85`、6 个 `ROSTER_SHA1` 纯 Rust 复算互证；
//! - Q2（40/40 真字节向量）：A1–A6、B1–B5、C1–C7、D1–D7、E1–E4、F1–F6、G1–G5＋D1/D2 桥端到端；
//! - Q3（45/45 真字节向量，见子模块 `q3_vectors`）：A1–A5、B1–B7、C1–C7、D1–D8、E1–E10、F1–F8＋D3–D5 桥端到端；
//! - 全量 74 新增 ＋ 10 既有 ＝ 84 native JASS 桥空参全覆盖。

mod common;

#[path = "doodad_audio_e0324/q3_vectors.rs"]
mod q3_vectors;

use std::collections::BTreeMap;
use std::path::Path;

use war3::jass::{slot_kind, NATIVE_TABLE};
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::{TickExecCore, PLAYER_HANDLE_BASE};
use war3::world_runtime::doodad_audio::{
    clamp_scale, clamp_variation_unsigned, deg_to_rad_soft, filter_triggering_trackable,
    ground_z_tier, DestAnimOp, DestructableTypeInfo, DoodadAudioGroup, DoodadRecord,
    DoodadSoundEvent, DEST_ANIM_BIRTH, DEST_ANIM_STAND, DEST_FLAG_HIDDEN, DEST_FLAG_INVULNERABLE,
    DOODAD_AUDIO_NATIVES, DOODAD_FLAG_HIDDEN, EVENT_ORDER_TARGET_DEST_A, EVENT_ORDER_TARGET_DEST_B,
    EVENT_TRACKABLE_HIT, EVENT_TRACKABLE_TRACK, ROSTER_SHA1_AUDIO_33_COMMON,
    ROSTER_SHA1_AUDIO_37_FULL, ROSTER_SHA1_COMBINED_66, ROSTER_SHA1_COMBINED_70,
    ROSTER_SHA1_CROSS_4, ROSTER_SHA1_DOODAD_33,
};

const SHA_STATIC_SUMMARY: &str = "169ed4fd1fa8019028598d88b89095083abcdfff695faeabc6d90d8887e6db9a";
const SHA_EMU_SUMMARY: &str = "39dc4c2ba59dfa996f14723ec63aa55fe082c358af34015f8e5454ad46f1327a";
const SHA_STATIC_PROBE: &str = "d76a72d0c10dff8e25061eebccf099aaef6aa0d2654c1b6fef95fd22e210a26e";
const SHA_EMU_PROBE: &str = "cf75bece79d5e5dce110f4f131eb471069b497abf62981f295148cf217e483cd";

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

/// 标准 FIPS 180-4 SHA-1（用于离线复算 E-0324 6 个 `ROSTER_SHA1`）。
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
    let mut out = [0u8; 20];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    hex_bytes(&out)
}

pub(crate) fn slot_i(v: i32) -> Slot {
    Slot {
        kind: slot_kind::INTEGER,
        value: v,
    }
}

pub(crate) fn slot_r(v: f32) -> Slot {
    Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    }
}

pub(crate) fn slot_b(v: bool) -> Slot {
    Slot {
        kind: slot_kind::BOOLEAN,
        value: i32::from(v),
    }
}

pub(crate) fn slot_h(v: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: v,
    }
}

pub(crate) fn slot_s(v: i32) -> Slot {
    Slot {
        kind: slot_kind::STRING,
        value: v,
    }
}

pub(crate) fn core_with_strings(strs: &[&str]) -> TickExecCore {
    let mut c = TickExecCore::new();
    c.set_literal_strings(&strs.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    c
}

#[test]
fn e0_evidence_pins_and_roster_sha1() {
    let st = read_evidence("evidence/summaries/e0324-doodad-audio-static.txt");
    assert_eq!(sha256_lf(&st), SHA_STATIC_SUMMARY, "static summary sha256");
    let st_s = String::from_utf8_lossy(&st);
    assert!(st_s.contains("142/142 PASS (FAIL=0)"));
    assert!(st_s.contains("e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"));

    let em = read_evidence("evidence/summaries/e0324-doodad-audio-emu.txt");
    assert_eq!(sha256_lf(&em), SHA_EMU_SUMMARY, "emu summary sha256");
    let em_s = String::from_utf8_lossy(&em);
    assert!(em_s.contains("Q2=40 组, Q3=45 组, 总计 85/85 PASS (FAIL=0)"));

    assert_eq!(
        sha256_lf(&read_evidence(
            "evidence/parsers/probe_e0324_doodad_audio_static.py"
        )),
        SHA_STATIC_PROBE
    );
    assert_eq!(
        sha256_lf(&read_evidence(
            "evidence/parsers/probe_e0324_doodad_audio_emu.py"
        )),
        SHA_EMU_PROBE
    );

    // 74 名权威表与 NATIVE_TABLE 逐名/逐 VA/逐签名三方互证，并复算 6 个 ROSTER_SHA1。
    let nt: BTreeMap<&str, (u32, &str)> = NATIVE_TABLE
        .iter()
        .map(|n| (n.name, (n.fn_va, n.sig)))
        .collect();
    for sp in DOODAD_AUDIO_NATIVES {
        let &(va, sig) = nt
            .get(sp.name)
            .unwrap_or_else(|| panic!("missing in NATIVE_TABLE: {}", sp.name));
        assert_eq!(va, sp.fn_va, "va mismatch for {}", sp.name);
        assert_eq!(sig, sp.sig, "sig mismatch for {}", sp.name);
    }

    let roster_hash = |groups: &[DoodadAudioGroup]| -> String {
        let lines: Vec<String> = DOODAD_AUDIO_NATIVES
            .iter()
            .filter(|s| groups.contains(&s.group))
            .map(|s| format!("{}|0x{:08x}|{}", s.name, s.fn_va, s.sig))
            .collect();
        sha1_hex(lines.join("\n").as_bytes())
    };
    assert_eq!(
        roster_hash(&[DoodadAudioGroup::DoodadGap]),
        ROSTER_SHA1_DOODAD_33
    );
    assert_eq!(
        roster_hash(&[DoodadAudioGroup::AudioCommonGap]),
        ROSTER_SHA1_AUDIO_33_COMMON
    );
    assert_eq!(
        roster_hash(&[
            DoodadAudioGroup::AudioCommonGap,
            DoodadAudioGroup::AudioNonCommonGap,
        ]),
        ROSTER_SHA1_AUDIO_37_FULL
    );
    assert_eq!(
        roster_hash(&[
            DoodadAudioGroup::DoodadGap,
            DoodadAudioGroup::AudioCommonGap
        ]),
        ROSTER_SHA1_COMBINED_66
    );
    assert_eq!(
        roster_hash(&[
            DoodadAudioGroup::DoodadGap,
            DoodadAudioGroup::AudioCommonGap,
            DoodadAudioGroup::AudioNonCommonGap,
        ]),
        ROSTER_SHA1_COMBINED_70
    );
    assert_eq!(
        roster_hash(&[DoodadAudioGroup::CrossExtra]),
        ROSTER_SHA1_CROSS_4
    );
}

#[test]
fn q2_all_40_vectors_and_d1_d2_bridge() {
    // --- Q2-A1..A6: 软浮点度转弧 ---
    for (deg, exp) in [
        (0.0, 0.0),
        (90.0, 1.570_796_4),
        (180.0, 3.141_592_7),
        (270.0, 4.712_389),
        (360.0, 6.283_185_5),
        (-45.0, -0.785_398_2),
    ] {
        let got = deg_to_rad_soft(deg);
        assert!((got - exp).abs() < 1e-4, "Q2-A deg={deg} got={got}");
    }

    // --- Q2-B1..B5: CDestructable_GetZ_2900 采样层号 ---
    for (r, exp) in [(0.0, -2), (0.0005, -2), (0.002, 0), (128.0, 1), (512.0, 3)] {
        assert_eq!(ground_z_tier(r), exp, "Q2-B r={r}");
    }

    // 缩放钳制 & 无符号 variation 回绕。
    assert_eq!(clamp_scale(0.01), 0.1);
    assert_eq!(clamp_scale(25.0), 10.0);
    assert_eq!(clamp_variation_unsigned(-1, 5), 4);
    assert_eq!(clamp_variation_unsigned(2, 5), 2);
    assert_eq!(clamp_variation_unsigned(99, 5), 4);

    // --- Q2-C1..C7 / Q2-D1..D7 / Q2-E1..E4 经 JASS 桥全链路 ---
    let mut c = core_with_strings(&[
        "",
        "SummerTreeWall",
        "stand alternate",
        "death",
        "soundon",
        "soundoff",
        "hide",
        "show",
        "death alternate",
        "stand",
        "Doodads\\Track.mdx",
    ]);
    let ltlt = u32::from_be_bytes(*b"LTlt");
    c.doodad_audio_mut().destructables.register_type(
        ltlt,
        DestructableTypeInfo {
            name: "SummerTreeWall".to_string(),
            max_life: 100.0,
            fixed_rot: 90.0, // fixedRot >= 0 覆写 face
            num_var: 6,
            radius: 128.0,
            occluder_height: 250.0,
            lightweight: false,
        },
    );
    let d = c
        .try_call(
            "CreateDestructable",
            &[
                slot_i(ltlt as i32),
                slot_r(100.0),
                slot_r(200.0),
                slot_r(15.0), // 被 fixedRot=90 覆写
                slot_r(50.0), // 钳至 10.0
                slot_i(-3),   // 无符号回绕至 5
            ],
        )
        .unwrap()
        .value;
    let rec = c.doodad_audio().destructables.get(d).unwrap();
    assert!((rec.face_rad - deg_to_rad_soft(90.0)).abs() < 1e-6);
    assert_eq!(rec.scale, 10.0);
    assert_eq!(rec.variation, 5);
    assert_eq!(rec.sampled_z_tier, Some(1));

    // Q2-C1 Show/Hide
    c.try_call("ShowDestructable", &[slot_h(d), slot_b(false)])
        .unwrap();
    assert_eq!(
        c.doodad_audio().destructables.get(d).unwrap().flags & DEST_FLAG_HIDDEN,
        DEST_FLAG_HIDDEN
    );
    c.try_call("ShowDestructable", &[slot_h(d), slot_b(true)])
        .unwrap();
    assert_eq!(
        c.doodad_audio().destructables.get(d).unwrap().flags & DEST_FLAG_HIDDEN,
        0
    );

    // Q2-C2 Invulnerable + null
    c.try_call("SetDestructableInvulnerable", &[slot_h(d), slot_b(true)])
        .unwrap();
    assert_eq!(
        c.try_call("IsDestructableInvulnerable", &[slot_h(d)])
            .unwrap()
            .value,
        1
    );
    assert_eq!(
        c.doodad_audio().destructables.get(d).unwrap().flags & DEST_FLAG_INVULNERABLE,
        DEST_FLAG_INVULNERABLE
    );
    c.try_call("SetDestructableInvulnerable", &[slot_h(d), slot_b(false)])
        .unwrap();
    assert_eq!(
        c.try_call("IsDestructableInvulnerable", &[slot_h(d)])
            .unwrap()
            .value,
        0
    );
    assert_eq!(
        c.try_call("IsDestructableInvulnerable", &[slot_h(0x999999)])
            .unwrap()
            .value,
        0
    );

    // Q2-C3 GetDestructableLife 活态 42.5 / 死态 -5.0 -> 0.0
    c.doodad_audio_mut().destructables.get_mut(d).unwrap().life = 42.5;
    assert_eq!(
        f32::from_bits(
            c.try_call("GetDestructableLife", &[slot_h(d)])
                .unwrap()
                .value as u32
        ),
        42.5
    );
    c.doodad_audio_mut().destructables.get_mut(d).unwrap().life = -5.0;
    assert_eq!(
        f32::from_bits(
            c.try_call("GetDestructableLife", &[slot_h(d)])
                .unwrap()
                .value as u32
        ),
        0.0
    );

    // Q2-C4..C7 MaxLife / TypeId / Name / X / Y / OccluderHeight / AnimationSpeed
    assert_eq!(
        f32::from_bits(
            c.try_call("GetDestructableMaxLife", &[slot_h(d)])
                .unwrap()
                .value as u32
        ),
        100.0
    );
    assert_eq!(
        c.try_call("GetDestructableTypeId", &[slot_h(d)])
            .unwrap()
            .value as u32,
        ltlt
    );
    assert_eq!(
        c.try_call("GetDestructableName", &[slot_h(d)]).unwrap(),
        slot_s(1)
    );
    assert_eq!(
        f32::from_bits(c.try_call("GetDestructableX", &[slot_h(d)]).unwrap().value as u32),
        100.0
    );
    assert_eq!(
        f32::from_bits(c.try_call("GetDestructableY", &[slot_h(d)]).unwrap().value as u32),
        200.0
    );
    assert_eq!(
        f32::from_bits(
            c.try_call("GetDestructableOccluderHeight", &[slot_h(d)])
                .unwrap()
                .value as u32
        ),
        250.0
    );
    assert_eq!(
        f32::from_bits(
            c.try_call("GetDestructableOccluderHeight", &[slot_h(0)])
                .unwrap()
                .value as u32
        ),
        0.0
    );
    c.try_call("SetDestructableOccluderHeight", &[slot_h(d), slot_r(512.0)])
        .unwrap();
    assert_eq!(
        f32::from_bits(
            c.try_call("GetDestructableOccluderHeight", &[slot_h(d)])
                .unwrap()
                .value as u32
        ),
        512.0
    );
    c.try_call("SetDestructableAnimationSpeed", &[slot_h(d), slot_r(2.25)])
        .unwrap();
    assert_eq!(
        c.doodad_audio().destructables.get(d).unwrap().anim_speed,
        2.25
    );

    // Set/QueueDestructableAnimation 空白分词
    c.try_call("SetDestructableAnimation", &[slot_h(d), slot_s(2)])
        .unwrap();
    c.try_call("QueueDestructableAnimation", &[slot_h(d), slot_s(3)])
        .unwrap();

    // Q2-D1..D7 DestructableRestoreLife + KillDestructable
    c.try_call("SetDestructableLife", &[slot_h(d), slot_r(10.0)])
        .unwrap();
    c.doodad_audio_mut()
        .destructables
        .get_mut(d)
        .unwrap()
        .anim_log
        .clear();
    c.try_call(
        "DestructableRestoreLife",
        &[slot_h(d), slot_r(50.0), slot_b(true)],
    )
    .unwrap();
    assert_eq!(
        f32::from_bits(
            c.try_call("GetDestructableLife", &[slot_h(d)])
                .unwrap()
                .value as u32
        ),
        10.0,
        "Q2-D1 alive no-op"
    );
    for (req, birth, exp_life, exp_ops) in [
        (
            0.0,
            true,
            100.0,
            vec![
                DestAnimOp::SetIdx(DEST_ANIM_BIRTH),
                DestAnimOp::QueueIdx(DEST_ANIM_STAND),
            ],
        ),
        (
            0.0005,
            false,
            100.0,
            vec![DestAnimOp::SetIdx(DEST_ANIM_STAND)],
        ),
        (0.002, false, 0.5, vec![DestAnimOp::SetIdx(DEST_ANIM_STAND)]),
        (
            0.5,
            true,
            0.5,
            vec![
                DestAnimOp::SetIdx(DEST_ANIM_BIRTH),
                DestAnimOp::QueueIdx(DEST_ANIM_STAND),
            ],
        ),
        (37.5, false, 37.5, vec![DestAnimOp::SetIdx(DEST_ANIM_STAND)]),
    ] {
        c.try_call("KillDestructable", &[slot_h(d)]).unwrap();
        assert_eq!(
            f32::from_bits(
                c.try_call("GetDestructableLife", &[slot_h(d)])
                    .unwrap()
                    .value as u32
            ),
            0.0,
            "Q2-D7 KillDestructable"
        );
        c.doodad_audio_mut()
            .destructables
            .get_mut(d)
            .unwrap()
            .anim_log
            .clear();
        c.try_call(
            "DestructableRestoreLife",
            &[slot_h(d), slot_r(req), slot_b(birth)],
        )
        .unwrap();
        let r = c.doodad_audio().destructables.get(d).unwrap();
        assert!((r.life - exp_life).abs() < 1e-5, "Q2-D req={req}");
        assert_eq!(r.anim_log, exp_ops);
    }

    // Q2-E1..E4 SetDestructableMaxLife
    for (cur_l, cur_m, new_m, exp_l, exp_m, exp_delta_calls) in [
        (50.0, 100.0, 200.0, 100.0, 200.0, 2),
        (1.0, 100.0, 10.0, 1.0, 10.0, 2),
        (0.0, 100.0, 200.0, 0.0, 200.0, 2),
        (50.0, 100.0, 100.0, 50.0, 100.0, 0),
    ] {
        {
            let r = c.doodad_audio_mut().destructables.get_mut(d).unwrap();
            r.life = cur_l;
            r.max_life = cur_m;
            r.life_write_calls = 0;
        }
        c.try_call("SetDestructableMaxLife", &[slot_h(d), slot_r(new_m)])
            .unwrap();
        let r = c.doodad_audio().destructables.get(d).unwrap();
        assert!((r.life - exp_l).abs() < 1e-4);
        assert!((r.max_life - exp_m).abs() < 1e-4);
        assert_eq!(r.life_write_calls, exp_delta_calls);
    }

    // Q2-F1..F6 装饰物动画（bswap32 / d^2 < r^2 / nearestOnly / 4 控制字面量 / death 前缀）
    c.doodad_audio_mut()
        .doodads
        .push_doodad(DoodadRecord::from_fourcc(ltlt, 10.0, 0.0));
    c.doodad_audio_mut()
        .doodads
        .push_doodad(DoodadRecord::from_fourcc(ltlt, 25.0, 0.0));
    for (s_idx, exp_flags, exp_log) in [
        (
            4,
            0,
            vec![DoodadSoundEvent {
                index: 0,
                enable: true,
            }],
        ),
        (
            5,
            0,
            vec![DoodadSoundEvent {
                index: 0,
                enable: false,
            }],
        ),
        (6, DOODAD_FLAG_HIDDEN, vec![]),
        (7, 0, vec![]),
        (
            8,
            0,
            vec![DoodadSoundEvent {
                index: 0,
                enable: false,
            }],
        ),
        (
            9,
            0,
            vec![DoodadSoundEvent {
                index: 0,
                enable: true,
            }],
        ),
    ] {
        c.doodad_audio_mut().doodads.sound_log.clear();
        c.try_call(
            "SetDoodadAnimation",
            &[
                slot_r(0.0),
                slot_r(0.0),
                slot_r(50.0),
                slot_i(ltlt as i32),
                slot_b(true), // nearestOnly -> 只中 0 号
                slot_s(s_idx),
                slot_b(false),
            ],
        )
        .unwrap();
        assert_eq!(c.doodad_audio().doodads.records[0].flags_84, exp_flags);
        assert_eq!(c.doodad_audio().doodads.sound_log, exp_log);
    }
    let rect = c
        .try_call(
            "Rect",
            &[slot_r(-10.0), slot_r(-10.0), slot_r(30.0), slot_r(10.0)],
        )
        .unwrap()
        .value;
    c.try_call(
        "SetDoodadAnimationRect",
        &[slot_h(rect), slot_i(-1), slot_s(6), slot_b(false)],
    )
    .unwrap();
    assert_eq!(
        c.doodad_audio().doodads.records[1].flags_84 & DOODAD_FLAG_HIDDEN,
        DOODAD_FLAG_HIDDEN
    );

    // EnumDestructablesInRect + 槽 9/12 嵌套栈 + OrderTarget + Rally + CreateTrackable + Q2-G1..G5
    let d_dead = c
        .try_call(
            "CreateDeadDestructableZ",
            &[
                slot_i(ltlt as i32),
                slot_r(5.0),
                slot_r(5.0),
                slot_r(12.0),
                slot_r(0.0),
                slot_r(1.0),
                slot_i(0),
            ],
        )
        .unwrap()
        .value;
    assert_eq!(
        f32::from_bits(
            c.try_call("GetDestructableLife", &[slot_h(d_dead)])
                .unwrap()
                .value as u32
        ),
        0.0
    );
    c.try_call(
        "EnumDestructablesInRect",
        &[slot_h(rect), slot_h(0), slot_i(0)],
    )
    .unwrap();
    assert_eq!(c.doodad_audio().events.enum_plans.len(), 1);
    assert_eq!(c.doodad_audio().events.enum_plans[0].snapshot, vec![d_dead]);

    c.doodad_audio_mut().events.push_filter(d);
    c.doodad_audio_mut().events.push_enum(d_dead);
    assert_eq!(c.try_call("GetFilterDestructable", &[]).unwrap().value, d);
    assert_eq!(
        c.try_call("GetEnumDestructable", &[]).unwrap().value,
        d_dead
    );
    c.doodad_audio_mut().events.pop_enum();
    c.doodad_audio_mut().events.pop_filter();
    assert_eq!(c.try_call("GetFilterDestructable", &[]).unwrap().value, 0);

    // GetOrderTargetDestructable (0x80228 / 0x8024d 门) & GetUnitRallyDestructable
    let u = c
        .try_call(
            "CreateUnit",
            &[
                slot_h(PLAYER_HANDLE_BASE),
                slot_i(u32::from_be_bytes(*b"hfoo") as i32),
                slot_r(0.0),
                slot_r(0.0),
                slot_r(0.0),
            ],
        )
        .unwrap()
        .value;
    c.doodad_audio_mut().events.order_target_dest = Some(d);
    c.doodad_audio_mut().events.order_event_id = 0x80200;
    assert_eq!(
        c.try_call("GetOrderTargetDestructable", &[]).unwrap().value,
        0
    );
    c.doodad_audio_mut().events.order_event_id = EVENT_ORDER_TARGET_DEST_A;
    assert_eq!(
        c.try_call("GetOrderTargetDestructable", &[]).unwrap().value,
        d
    );
    c.doodad_audio_mut().events.order_event_id = EVENT_ORDER_TARGET_DEST_B;
    assert_eq!(
        c.try_call("GetOrderTargetDestructable", &[]).unwrap().value,
        d
    );
    c.doodad_audio_mut().events.unit_rally_dest.insert(u, d);
    assert_eq!(
        c.try_call("GetUnitRallyDestructable", &[slot_h(u)])
            .unwrap()
            .value,
        d
    );

    // Q2-G1..G4 CreateTrackable & GetTriggeringTrackable
    let trk = c
        .try_call(
            "CreateTrackable",
            &[slot_s(10), slot_r(1.0), slot_r(2.0), slot_r(90.0)],
        )
        .unwrap()
        .value;
    assert_ne!(trk, 0);
    for (eid, exp) in [
        (6, 0),
        (7, trk),
        (8, trk),
        (9, 0),
        (EVENT_TRACKABLE_HIT, trk),
        (EVENT_TRACKABLE_TRACK, trk),
    ] {
        c.doodad_audio_mut().events.trackable_event_id = eid;
        c.doodad_audio_mut().events.triggering_trackable = trk;
        assert_eq!(
            c.try_call("GetTriggeringTrackable", &[]).unwrap().value,
            exp,
            "Q2-G eid={eid:#x}"
        );
        assert_eq!(filter_triggering_trackable(eid, trk), exp);
    }

    // Q2-G5 GetTriggerDestructable 活→句柄、RemoveDestructable 后→0（含 hashtable 存活门联动）
    let ht = c.try_call("InitHashtable", &[]).unwrap().value;
    assert_eq!(
        c.try_call(
            "SaveDestructableHandle",
            &[slot_h(ht), slot_i(1), slot_i(1), slot_h(d)]
        )
        .unwrap()
        .value,
        1
    );
    c.doodad_audio_mut().events.trigger_dest = Some(d);
    assert_eq!(c.try_call("GetTriggerDestructable", &[]).unwrap().value, d);
    c.try_call("RemoveDestructable", &[slot_h(d)]).unwrap();
    assert_eq!(c.try_call("GetTriggerDestructable", &[]).unwrap().value, 0);
    assert_eq!(
        c.try_call(
            "LoadDestructableHandle",
            &[slot_h(ht), slot_i(1), slot_i(1)]
        )
        .unwrap()
        .value,
        0
    );
}

#[test]
fn all_74_plus_10_natives_armed_on_bridge() {
    let mut c = TickExecCore::new();
    for sp in DOODAD_AUDIO_NATIVES {
        let res = c.try_call(sp.name, &[]);
        assert!(
            res.is_ok(),
            "E-0324 {} empty-args probe failed: {:?}",
            sp.name,
            res
        );
    }
    let already_armed_ok = [
        "ConvertSoundType",
        "CreateMIDISound",
        "CreateSoundFromLabel",
        "KillSoundWhenDone",
        "NewSoundEnvironment",
        "SetMapMusic",
        "StartSound",
        "StopSound",
    ];
    for name in already_armed_ok {
        let res = c.try_call(name, &[]);
        assert!(res.is_ok(), "already-armed {name} failed: {:?}", res);
    }
    for name in [
        "TriggerRegisterTrackableHitEvent",
        "TriggerRegisterTrackableTrackEvent",
    ] {
        if let Err(e) = c.try_call(name, &[]) {
            assert!(
                !e.what.contains("实现体未取证") && !e.what.contains("仅 AI 块注册"),
                "{name} fell through to TableUnsupported: {:?}",
                e
            );
        }
    }
}
