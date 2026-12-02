//! E-0324 Q3 全部 45 组真字节向量对拍（A1–A5、B1–B7、C1–C7、D1–D8、E1–E10、F1–F8）与
//! D3/D4/D5 JASS 桥端到端验证。

use war3::script_runtime::stream_vm::NativeBridge;
use war3::script_runtime::tick_exec::PLAYER_HANDLE_BASE;
use war3::world_runtime::doodad_audio::{
    calc_3d_channel_vol, clamp_fade_rates_unsigned, convert_slk_flags_to_miles, vol_clamp_or_map,
    AbilitySoundEntry, SndChanState, SndDef, SoundWaitFrame, DUR_FLAG_LOCKED, DUR_FLAG_SET,
    SLK_FLAG_RANDOMPITCH, SLK_FLAG_WANT3D, SND_DIRTY_CONE_ORIENT, SND_DIRTY_DISTANCES,
    SND_DIRTY_POSITION, SND_DIRTY_VELOCITY, THEMATIC_MUSIC_FLAGS,
};

use super::{core_with_strings, slot_b, slot_h, slot_i, slot_r, slot_s};

#[test]
fn q3_all_45_vectors_and_d3_d4_d5_bridge() {
    // --- Q3-A1..A5: SndDef 默认值 & Snd_FadeRates 无符号夹取 ---
    let def = SndDef::default();
    assert_eq!(def.volume, 127);
    assert_eq!(def.pitch, 1.0);
    assert_eq!(def.pitch_var, 0.0);
    assert_eq!(def.priority, 100);
    assert_eq!(def.channel, 0);
    assert_eq!(def.flags, 0);
    assert_eq!(def.min_dist, 1000.0);
    assert_eq!(def.max_dist, 10000.0);
    assert_eq!(def.dist_cutoff, 1000.0);
    assert_eq!(def.dist_cutoff_sq, 1_000_000.0);
    assert_eq!(def.cone_outside_vol, 127);
    assert_eq!(def.last_var_idx, -1);

    for (fi, fo, efi, efo) in [
        (0, 0, 1u32, 1u32),
        (1, 1, 1, 1),
        (10, 25, 10, 25),
        (-5, 0, 0xFFFF_FFFB, 1),
    ] {
        assert_eq!(clamp_fade_rates_unsigned(fi, fo), (efi, efo));
    }

    // --- Q3-B1..B7: Snd_FlagsConvert 11 位映射 ---
    for (fl, exp) in [
        (0x0, 0x2000),
        (0x1, 0x2002),
        (0x2, 0x2004),
        (0x8, 0x2010),
        (0x200, 0x0000),
        (0x1000, 0x2000),
        (0x8828B, 0x28416),
    ] {
        assert_eq!(convert_slk_flags_to_miles(fl), exp, "Q3-B fl={fl:#x}");
    }

    // --- Q3-C1..C7: 四大创建桥旗标分派（全走 TickExecCore::try_call） ---
    let mut c = core_with_strings(&[
        "",
        "Sound\\Test.wav",
        "FootmanYes1",
        "DefaultEAXON",
        "TrackA;TrackB",
        "BossTheme.mp3",
        "AHbz",
        "BlizzardEffect",
        "BlizzardLoop",
        "EnvCrickets",
    ]);
    // 注入标签模板与技能音效表、文件时长表
    c.doodad_audio_mut().sounds.label_defs.insert(
        "FootmanYes1".to_string(),
        SndDef {
            volume: 90,
            channel: 4,
            flags: 0x0008, // 不含 WANT3D bit0，用于检验 SetSoundParamsFromLabel 保留原 bit0
            min_dist: 800.0,
            ..SndDef::default()
        },
    );
    c.doodad_audio_mut()
        .sounds
        .file_durations_ms
        .insert("Sound\\Test.wav".to_string(), 4567);
    c.doodad_audio_mut().ability_sounds.insert(
        u32::from_be_bytes(*b"AHbz"),
        AbilitySoundEntry {
            effect_sound: "BlizzardEffect".to_string(),
            effect_sound_looped: "BlizzardLoop".to_string(),
        },
    );

    let s_c1 = c
        .try_call(
            "CreateSound",
            &[
                slot_s(1),
                slot_b(false),
                slot_b(true),
                slot_b(false),
                slot_i(10),
                slot_i(10),
                slot_s(3),
            ],
        )
        .unwrap()
        .value;
    let s_c2 = c
        .try_call(
            "CreateSound",
            &[
                slot_s(1),
                slot_b(true),
                slot_b(true),
                slot_b(true),
                slot_i(10),
                slot_i(10),
                slot_s(3),
            ],
        )
        .unwrap()
        .value;
    let s_c3 = c
        .try_call(
            "CreateSoundFromLabel",
            &[
                slot_s(2),
                slot_b(false),
                slot_b(false),
                slot_b(false),
                slot_i(10),
                slot_i(10),
            ],
        )
        .unwrap()
        .value;
    let s_c4 = c
        .try_call(
            "CreateSoundFromLabel",
            &[
                slot_s(2),
                slot_b(false),
                slot_b(true),
                slot_b(true),
                slot_i(10),
                slot_i(10),
            ],
        )
        .unwrap()
        .value;
    let s_c5 = c
        .try_call(
            "CreateSoundFilenameWithLabel",
            &[
                slot_s(1),
                slot_b(false),
                slot_b(true),
                slot_b(true),
                slot_i(10),
                slot_i(10),
                slot_s(2),
            ],
        )
        .unwrap()
        .value;
    let s_c6 = c
        .try_call(
            "CreateSoundFilenameWithLabel",
            &[
                slot_s(1),
                slot_b(false),
                slot_b(false),
                slot_b(false),
                slot_i(10),
                slot_i(10),
                slot_s(0), // 空标签回落 CreateSoundFromLabel
            ],
        )
        .unwrap()
        .value;
    let s_c7 = c
        .try_call("CreateMIDISound", &[slot_s(2), slot_i(20), slot_i(30)])
        .unwrap()
        .value;

    assert_eq!(
        c.doodad_audio().sounds.get(s_c1).unwrap().create_flags,
        0x0001
    );
    assert_eq!(
        c.doodad_audio().sounds.get(s_c2).unwrap().create_flags,
        0x0101
    );
    assert_eq!(
        c.doodad_audio().sounds.get(s_c3).unwrap().create_flags,
        0x0000
    );
    assert_eq!(
        c.doodad_audio().sounds.get(s_c4).unwrap().create_flags,
        0x0100
    );
    assert_eq!(
        c.doodad_audio().sounds.get(s_c5).unwrap().create_flags,
        0x1101
    );
    assert_eq!(
        c.doodad_audio().sounds.get(s_c6).unwrap().create_flags,
        0x0000
    );
    let midi = c.doodad_audio().sounds.get(s_c7).unwrap();
    assert!(midi.looping && !midi.is_3d && midi.fade_in == 20 && midi.fade_out == 30);

    // --- Q3-D1..D8: 独占门 [+0x13c] & 全部属性 setter ---
    // Q3-D1..D4 on own=true (s_c1)
    c.try_call("SetSoundChannel", &[slot_h(s_c1), slot_i(5)])
        .unwrap();
    assert_eq!(c.doodad_audio().sounds.get(s_c1).unwrap().def.channel, 5);
    c.try_call("SetSoundChannel", &[slot_h(s_c1), slot_i(15)])
        .unwrap();
    assert_eq!(c.doodad_audio().sounds.get(s_c1).unwrap().def.channel, 15);
    c.try_call("SetSoundChannel", &[slot_h(s_c1), slot_i(16)])
        .unwrap();
    assert_eq!(c.doodad_audio().sounds.get(s_c1).unwrap().def.channel, 15);
    c.try_call("SetSoundChannel", &[slot_h(s_c1), slot_i(-1)])
        .unwrap();
    assert_eq!(c.doodad_audio().sounds.get(s_c1).unwrap().def.channel, 15);
    // Q3-D5 on shared own=false (s_c3) -> 拒写（保持模板 channel=4）
    c.try_call("SetSoundChannel", &[slot_h(s_c3), slot_i(2)])
        .unwrap();
    assert_eq!(c.doodad_audio().sounds.get(s_c3).unwrap().def.channel, 4);

    // Q3-D6 SetSoundDistanceCutoff 预存 cutoff^2 + 共享拒写
    c.try_call("SetSoundDistanceCutoff", &[slot_h(s_c1), slot_r(2500.0)])
        .unwrap();
    let sc1 = c.doodad_audio().sounds.get(s_c1).unwrap();
    assert_eq!(
        (sc1.def.dist_cutoff, sc1.def.dist_cutoff_sq),
        (2500.0, 6_250_000.0)
    );
    c.try_call("SetSoundDistanceCutoff", &[slot_h(s_c3), slot_r(999.0)])
        .unwrap();
    assert_eq!(
        c.doodad_audio().sounds.get(s_c3).unwrap().def.dist_cutoff,
        1000.0
    );

    // Q3-D7 SetSoundDistances
    c.try_call(
        "SetSoundDistances",
        &[slot_h(s_c1), slot_r(600.0), slot_r(4800.0)],
    )
    .unwrap();
    let sc1 = c.doodad_audio().sounds.get(s_c1).unwrap();
    assert_eq!(sc1.dirty_flags & SND_DIRTY_DISTANCES, SND_DIRTY_DISTANCES);
    assert_eq!(
        (sc1.override_min_dist, sc1.override_max_dist),
        (600.0, 4800.0)
    );

    // SetSoundConeAngles & SetSoundParamsFromLabel 保留 WANT3D bit0
    c.try_call(
        "SetSoundConeAngles",
        &[slot_h(s_c1), slot_r(30.0), slot_r(60.0), slot_i(80)],
    )
    .unwrap();
    assert_eq!(
        c.doodad_audio()
            .sounds
            .get(s_c1)
            .unwrap()
            .def
            .cone_outside_vol,
        80
    );
    c.try_call("SetSoundParamsFromLabel", &[slot_h(s_c1), slot_s(2)])
        .unwrap();
    let sc1 = c.doodad_audio().sounds.get(s_c1).unwrap();
    assert_eq!(sc1.def.volume, 90);
    assert_eq!(
        sc1.def.flags & SLK_FLAG_WANT3D,
        SLK_FLAG_WANT3D,
        "SetSoundParamsFromLabel must preserve WANT3D bit0"
    );

    // Q3-D8 AttachSoundToUnit + SetSoundPosition 解绑单位 + Orient/Vel 脏位 0x16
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
    c.doodad_audio_mut()
        .sounds
        .get_mut(s_c1)
        .unwrap()
        .dirty_flags = 0;
    c.try_call("AttachSoundToUnit", &[slot_h(s_c1), slot_h(u)])
        .unwrap();
    assert_eq!(
        c.doodad_audio().sounds.get(s_c1).unwrap().attached_unit,
        Some(u)
    );
    c.try_call(
        "SetSoundPosition",
        &[slot_h(s_c1), slot_r(10.0), slot_r(20.0), slot_r(30.0)],
    )
    .unwrap();
    c.try_call(
        "SetSoundConeOrientation",
        &[slot_h(s_c1), slot_r(1.0), slot_r(0.0), slot_r(0.0)],
    )
    .unwrap();
    c.try_call(
        "SetSoundVelocity",
        &[slot_h(s_c1), slot_r(3.0), slot_r(4.0), slot_r(5.0)],
    )
    .unwrap();
    let sc1 = c.doodad_audio().sounds.get(s_c1).unwrap();
    assert_eq!(sc1.attached_unit, None);
    assert_eq!(sc1.detach_count, 1);
    assert_eq!(
        sc1.dirty_flags,
        SND_DIRTY_POSITION | SND_DIRTY_VELOCITY | SND_DIRTY_CONE_ORIENT
    );
    assert_eq!(
        (sc1.position[0], sc1.velocity[0], sc1.cone_orientation[0]),
        (10.0, 3.0, 1.0)
    );

    // --- Q3-E1..E10: 音量曲线 / SetMusicVolume / 3D 衰减 28 / Pitch 1.0f no-op / CalcPitch ---
    let mut curve = [0u32; 128];
    for (i, slot) in curve.iter_mut().enumerate() {
        *slot = (i as u32) * 10 + 1;
    }
    assert_eq!(vol_clamp_or_map(200, true, &curve), 200);
    assert_eq!(vol_clamp_or_map(0, false, &curve), 1);
    assert_eq!(vol_clamp_or_map(64, false, &curve), 641);
    assert_eq!(vol_clamp_or_map(200, false, &curve), 1271);
    assert_eq!(vol_clamp_or_map(-1, false, &curve), 1271);

    // Q3-E2..E4 SetMusicVolume
    for (v_in, exp) in [(0x50, 80), (0xc8, 127), (-1, 127)] {
        c.try_call("SetMusicVolume", &[slot_i(v_in)]).unwrap();
        assert_eq!(c.doodad_audio().music.volume, exp);
    }

    // Q3-E5 SndChan_SetVol: 128 * 0.5 * floor(100/1.5^2) / 100 = 28; muted = 0
    assert_eq!(
        calc_3d_channel_vol(
            128,
            true,
            &curve,
            true,
            true,
            0.5,
            1.0,
            true,
            [0.0, 0.0, 0.0],
            [0.0, 3000.0, 0.0],
            1000.0
        ),
        28
    );
    assert_eq!(
        calc_3d_channel_vol(
            128,
            true,
            &curve,
            false,
            true,
            0.5,
            1.0,
            true,
            [0.0, 0.0, 0.0],
            [0.0, 3000.0, 0.0],
            1000.0
        ),
        0
    );

    // Q3-E6..E8 SetSoundPitch (经桥 + SndChanState)
    c.try_call("SetSoundPitch", &[slot_h(s_c1), slot_r(1.0)])
        .unwrap();
    let ch = &c.doodad_audio().sounds.get(s_c1).unwrap().chan;
    assert_eq!(ch.pitch_calls, 0, "Q3-E6 SetSoundPitch(1.0) no-op quirk");
    assert_eq!(ch.applied_pitch, 0.0);
    c.try_call("SetSoundPitch", &[slot_h(s_c1), slot_r(0.0001)])
        .unwrap();
    let ch = &c.doodad_audio().sounds.get(s_c1).unwrap().chan;
    assert!((ch.applied_pitch - 0.001).abs() < 1e-6 && ch.last_rate == Some(44));
    let mut ch_direct = SndChanState::default();
    assert_eq!(ch_direct.set_pitch(1.5, 44_100), Some(66_150));
    assert_eq!(ch_direct.set_pitch(1.5, 44_100), None);
    assert_eq!(ch_direct.pitch_calls, 1);

    // Q3-E9..E10 SndDef_CalcPitch
    let mut pdef = SndDef {
        pitch: 1.2,
        pitch_var: 0.25,
        flags: 0,
        ..SndDef::default()
    };
    assert!((pdef.calc_pitch(0x0040_0000) - 1.2).abs() < 1e-6);
    pdef.flags = SLK_FLAG_RANDOMPITCH;
    assert!((pdef.calc_pitch(0x0040_0000) - 1.075).abs() < 1e-5);
    assert!((pdef.calc_pitch(0x8040_0000) - 1.325).abs() < 1e-5);

    // --- Q3-F1..F8 ---
    // Q3-F1 GetSoundDuration / SetSoundDuration + GetSoundFileDuration + IsLoading/IsPlaying + PlayPos
    assert_eq!(
        c.try_call("GetSoundFileDuration", &[slot_s(1)])
            .unwrap()
            .value,
        4567
    );
    assert_eq!(
        c.try_call("GetSoundDuration", &[slot_h(s_c1)])
            .unwrap()
            .value,
        4567
    );
    assert_eq!(
        c.doodad_audio().sounds.get(s_c1).unwrap().duration_flags,
        DUR_FLAG_SET | DUR_FLAG_LOCKED
    );
    c.try_call("SetSoundDuration", &[slot_h(s_c1), slot_i(3200)])
        .unwrap();
    assert_eq!(
        c.try_call("GetSoundDuration", &[slot_h(s_c1)])
            .unwrap()
            .value,
        3200
    );
    assert_eq!(
        c.try_call("GetSoundIsLoading", &[slot_h(s_c1)])
            .unwrap()
            .value,
        0
    );
    c.try_call("StartSound", &[slot_h(s_c1)]).unwrap();
    assert_eq!(
        c.try_call("GetSoundIsPlaying", &[slot_h(s_c1)])
            .unwrap()
            .value,
        1
    );
    c.try_call("SetSoundPlayPosition", &[slot_h(s_c1), slot_i(1200)])
        .unwrap();
    assert_eq!(
        c.doodad_audio().sounds.get(s_c1).unwrap().play_position_ms,
        1200
    );
    c.try_call("SetSoundVolume", &[slot_h(s_c1), slot_i(200)])
        .unwrap();
    assert_eq!(c.doodad_audio().sounds.get(s_c1).unwrap().def.volume, 127);

    // 堆叠音 6 名（含 4 名非 common.j 原语）
    c.try_call(
        "RegisterStackedSound",
        &[slot_h(s_c1), slot_b(true), slot_r(64.0), slot_r(64.0)],
    )
    .unwrap();
    assert_eq!(c.doodad_audio().stacked_sounds.entries.len(), 1);
    c.try_call(
        "UnregisterStackedSound",
        &[slot_h(s_c1), slot_b(true), slot_r(64.0), slot_r(64.0)],
    )
    .unwrap();
    assert!(c.doodad_audio().stacked_sounds.entries.is_empty());
    c.try_call("SetStackedSound", &[slot_s(9), slot_r(10.0), slot_r(20.0)])
        .unwrap();
    assert_eq!(c.doodad_audio().stacked_sounds.entries.len(), 1);
    c.try_call(
        "ClearStackedSound",
        &[slot_s(9), slot_r(10.0), slot_r(20.0)],
    )
    .unwrap();
    assert!(c.doodad_audio().stacked_sounds.entries.is_empty());
    let rect = c
        .try_call(
            "Rect",
            &[slot_r(0.0), slot_r(0.0), slot_r(100.0), slot_r(100.0)],
        )
        .unwrap()
        .value;
    c.try_call("SetStackedSoundRect", &[slot_s(9), slot_h(rect)])
        .unwrap();
    assert_eq!(c.doodad_audio().stacked_sounds.entries.len(), 1);
    c.try_call("ClearStackedSoundRect", &[slot_s(9), slot_h(rect)])
        .unwrap();
    assert!(c.doodad_audio().stacked_sounds.entries.is_empty());

    // Q3-F2 音乐曲目栈 + ClearMapMusic + ThematicMusic
    c.try_call("PlayMusicEx", &[slot_s(4), slot_i(50), slot_i(100)])
        .unwrap();
    assert_eq!(c.doodad_audio().music.playlist, vec!["TrackA", "TrackB"]);
    c.try_call("SetMusicPlayPosition", &[slot_i(900)]).unwrap();
    assert_eq!(c.doodad_audio().music.play_position_ms, 900);
    c.try_call("PlayThematicMusicEx", &[slot_s(5), slot_i(250)])
        .unwrap();
    assert!(
        c.doodad_audio().music.thematic_active
            && c.doodad_audio().music.thematic_flags == THEMATIC_MUSIC_FLAGS
    );
    c.try_call("SetThematicMusicPlayPosition", &[slot_i(400)])
        .unwrap();
    assert_eq!(c.doodad_audio().music.thematic_position_ms, 400);
    c.try_call("EndThematicMusic", &[]).unwrap();
    assert!(!c.doodad_audio().music.thematic_active && c.doodad_audio().music.resume_calls == 1);
    c.try_call("StopMusic", &[slot_b(true)]).unwrap();
    assert!(!c.doodad_audio().music.playing);
    c.try_call("ResumeMusic", &[]).unwrap();
    assert!(c.doodad_audio().music.playing);
    c.try_call("ClearMapMusic", &[]).unwrap();
    assert_eq!(c.doodad_audio().music.current_index, -1);
    assert_eq!(c.doodad_audio().music.name_buf_first_byte, 0);

    // Q3-F3..F4 VolumeGroupSetVolume + VolumeGroupReset
    c.doodad_audio_mut().volume_groups.clock_ms = 77_777;
    c.doodad_audio_mut().volume_groups.current[3] = 0.8;
    c.try_call("VolumeGroupSetVolume", &[slot_i(3), slot_r(0.25)])
        .unwrap();
    let f3 = c.doodad_audio().volume_groups.fades[3];
    assert!(f3.active && (f3.start_vol - 0.8).abs() < 1e-6 && (f3.target_vol - 0.25).abs() < 1e-6);
    assert_eq!((f3.start_time_ms, f3.duration_ms), (77_777, 1000));
    c.try_call("VolumeGroupReset", &[]).unwrap();
    let actives: Vec<bool> = c
        .doodad_audio()
        .volume_groups
        .fades
        .iter()
        .map(|f| f.active)
        .collect();
    assert_eq!(
        actives,
        vec![false, false, false, true, false, false, false, false]
    );
    assert_eq!(c.doodad_audio().volume_groups.fades[3].target_vol, 1.0);

    // Q3-F5..F7 GetAbilitySound / GetAbilitySoundById
    let ahbz = u32::from_be_bytes(*b"AHbz") as i32;
    assert_eq!(
        c.try_call("GetAbilitySoundById", &[slot_i(ahbz), slot_i(0)])
            .unwrap(),
        slot_s(7)
    );
    assert_eq!(
        c.try_call("GetAbilitySoundById", &[slot_i(ahbz), slot_i(1)])
            .unwrap(),
        slot_s(8)
    );
    assert_eq!(
        c.try_call("GetAbilitySoundById", &[slot_i(ahbz), slot_i(2)])
            .unwrap(),
        slot_s(7)
    );
    assert_eq!(
        c.try_call("GetAbilitySound", &[slot_s(6), slot_i(1)])
            .unwrap(),
        slot_s(8)
    );

    // Q3-F8 TriggerWaitForSound
    c.try_call("TriggerWaitForSound", &[slot_h(0x00CA_FE99), slot_r(0.75)])
        .unwrap();
    assert_eq!(
        c.doodad_audio().wait_sound_frame,
        Some(SoundWaitFrame {
            state: 1,
            sound: 0x00CA_FE99,
            offset: 0.75,
        })
    );
}
