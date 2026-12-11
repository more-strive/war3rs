//! 声音/音乐/跨族 native 分派 match（E-0324 D4–D5；2026-12-11 自 `doodad_audio_natives.rs` 外移，
//! 单 match 整段随迁、函数体零改动）。

use super::*;

/// D3/D4/D5：声音对象＋堆叠音＋音乐栈＋音量组＋技能音效＋脚本等待（37 ＋ 4 ＝ 41 名）。
pub(super) fn dispatch_audio_and_cross(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    match name {
        "CreateSound" => {
            let file_name = match text_arg(core, name, args, 0) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            let looping = bool_arg(args, 1);
            let is_3d = bool_arg(args, 2);
            let stop_out = bool_arg(args, 3);
            let fade_in = int_arg(args, 4);
            let fade_out = int_arg(args, 5);
            let eax = match text_arg(core, name, args, 6) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            let flags = calc_create_flags(stop_out, true, false);
            let h = core.alloc_sound_handle(
                false,
                int_arg(args, 0),
                looping,
                is_3d,
                stop_out,
                fade_in,
                fade_out,
            );
            let inst = SoundInstance::new(
                h,
                file_name,
                String::new(),
                eax,
                looping,
                is_3d,
                stop_out,
                false,
                fade_in,
                fade_out,
                flags,
                true,
                SndDef::default(),
            );
            core.doodad_audio.sounds.instances.insert(h, inst);
            Some(Ok(handle_slot(h)))
        }
        "CreateSoundFilenameWithLabel" => {
            let file_name = match text_arg(core, name, args, 0) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            let looping = bool_arg(args, 1);
            let is_3d = bool_arg(args, 2);
            let stop_out = bool_arg(args, 3);
            let fade_in = int_arg(args, 4);
            let fade_out = int_arg(args, 5);
            let label = match text_arg(core, name, args, 6) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            let has_label = !label.is_empty();
            let flags = if has_label {
                calc_create_flags(stop_out, true, true)
            } else {
                calc_create_flags(stop_out, false, false)
            };
            let own_def = has_label;
            let def = if has_label {
                core.doodad_audio
                    .sounds
                    .label_defs
                    .get(&label)
                    .cloned()
                    .unwrap_or_default()
            } else {
                SndDef::default()
            };
            let h = core.alloc_sound_handle(
                false,
                int_arg(args, 6),
                looping,
                is_3d,
                stop_out,
                fade_in,
                fade_out,
            );
            let inst = SoundInstance::new(
                h,
                file_name,
                label,
                String::new(),
                looping,
                is_3d,
                stop_out,
                false,
                fade_in,
                fade_out,
                flags,
                own_def,
                def,
            );
            core.doodad_audio.sounds.instances.insert(h, inst);
            Some(Ok(handle_slot(h)))
        }
        "AttachSoundToUnit" => {
            let snd_h = int_arg(args, 0);
            let unit_h = int_arg(args, 1);
            let unit_alive = core.units().get(&unit_h).is_some_and(|u| !u.removed);
            if unit_alive {
                if let Some(s) = core.doodad_audio.sounds.get_mut(snd_h) {
                    s.attach_to_unit(unit_h);
                }
            }
            Some(Ok(null_slot()))
        }
        "SetSoundChannel" => {
            let snd_h = int_arg(args, 0);
            let ch = int_arg(args, 1);
            if let Some(s) = core.doodad_audio.sounds.get_mut(snd_h) {
                s.set_channel(ch);
            }
            Some(Ok(null_slot()))
        }
        "SetSoundDistanceCutoff" => {
            let snd_h = int_arg(args, 0);
            let cutoff = real_arg(args, 1);
            if let Some(s) = core.doodad_audio.sounds.get_mut(snd_h) {
                s.set_distance_cutoff(cutoff);
            }
            Some(Ok(null_slot()))
        }
        "SetSoundDistances" => {
            let snd_h = int_arg(args, 0);
            let min_d = real_arg(args, 1);
            let max_d = real_arg(args, 2);
            if let Some(s) = core.doodad_audio.sounds.get_mut(snd_h) {
                s.set_distances(min_d, max_d);
            }
            Some(Ok(null_slot()))
        }
        "SetSoundConeAngles" => {
            let snd_h = int_arg(args, 0);
            let inside = real_arg(args, 1);
            let outside = real_arg(args, 2);
            let outside_vol = int_arg(args, 3);
            if let Some(s) = core.doodad_audio.sounds.get_mut(snd_h) {
                s.set_cone_angles(inside, outside, outside_vol);
            }
            Some(Ok(null_slot()))
        }
        "SetSoundConeOrientation" => {
            let snd_h = int_arg(args, 0);
            if let Some(s) = core.doodad_audio.sounds.get_mut(snd_h) {
                s.set_cone_orientation(real_arg(args, 1), real_arg(args, 2), real_arg(args, 3));
            }
            Some(Ok(null_slot()))
        }
        "SetSoundParamsFromLabel" => {
            let snd_h = int_arg(args, 0);
            let label = match text_arg(core, name, args, 1) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            if let Some(tpl) = core.doodad_audio.sounds.label_defs.get(&label).cloned() {
                if let Some(s) = core.doodad_audio.sounds.get_mut(snd_h) {
                    s.set_params_from_label(&tpl);
                }
            }
            Some(Ok(null_slot()))
        }
        "SetSoundPosition" => {
            let snd_h = int_arg(args, 0);
            if let Some(s) = core.doodad_audio.sounds.get_mut(snd_h) {
                s.set_position(real_arg(args, 1), real_arg(args, 2), real_arg(args, 3));
            }
            Some(Ok(null_slot()))
        }
        "SetSoundVelocity" => {
            let snd_h = int_arg(args, 0);
            if let Some(s) = core.doodad_audio.sounds.get_mut(snd_h) {
                s.set_velocity(real_arg(args, 1), real_arg(args, 2), real_arg(args, 3));
            }
            Some(Ok(null_slot()))
        }
        "SetSoundVolume" => {
            let snd_h = int_arg(args, 0);
            let vol = int_arg(args, 1);
            if let Some(s) = core.doodad_audio.sounds.get_mut(snd_h) {
                s.volume_override = Some(vol);
                s.def.volume = (vol as u32).min(127);
            }
            Some(Ok(null_slot()))
        }
        "SetSoundPitch" => {
            let snd_h = int_arg(args, 0);
            let pitch = real_arg(args, 1);
            let base_rate = core.doodad_audio.sounds.default_base_rate;
            if let Some(s) = core.doodad_audio.sounds.get_mut(snd_h) {
                s.chan.set_pitch(pitch, base_rate);
            }
            Some(Ok(null_slot()))
        }
        "SetSoundDuration" => {
            let snd_h = int_arg(args, 0);
            let dur = int_arg(args, 1);
            if let Some(s) = core.doodad_audio.sounds.get_mut(snd_h) {
                s.set_duration(dur, false);
            }
            Some(Ok(null_slot()))
        }
        "GetSoundDuration" => {
            let snd_h = int_arg(args, 0);
            let fname = core
                .doodad_audio
                .sounds
                .get(snd_h)
                .map(|s| s.file_name.clone());
            let dur = if let Some(fname) = fname {
                let meta = core.doodad_audio.sounds.file_duration_ms(&fname);
                core.doodad_audio
                    .sounds
                    .get_mut(snd_h)
                    .map_or(0, |s| s.get_duration(|_| meta))
            } else {
                0
            };
            Some(Ok(int_slot(dur)))
        }
        "GetSoundFileDuration" => {
            let fname = match text_arg(core, name, args, 0) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            let dur = core.doodad_audio.sounds.file_duration_ms(&fname);
            Some(Ok(int_slot(dur)))
        }
        "GetSoundIsLoading" => {
            let v = core
                .doodad_audio
                .sounds
                .get(int_arg(args, 0))
                .is_some_and(|s| s.loading);
            Some(Ok(bool_slot(v)))
        }
        "GetSoundIsPlaying" => {
            let v = core
                .doodad_audio
                .sounds
                .get(int_arg(args, 0))
                .is_some_and(|s| s.playing);
            Some(Ok(bool_slot(v)))
        }
        "SetSoundPlayPosition" => {
            let snd_h = int_arg(args, 0);
            let ms = int_arg(args, 1);
            if let Some(s) = core.doodad_audio.sounds.get_mut(snd_h) {
                s.play_position_ms = ms;
            }
            Some(Ok(null_slot()))
        }
        "RegisterStackedSound" => {
            let snd_h = int_arg(args, 0);
            if core.doodad_audio.sounds.get(snd_h).is_some() {
                core.doodad_audio.stacked_sounds.register_sound(
                    snd_h,
                    bool_arg(args, 1),
                    real_arg(args, 2),
                    real_arg(args, 3),
                );
            }
            Some(Ok(null_slot()))
        }
        "UnregisterStackedSound" => {
            let snd_h = int_arg(args, 0);
            if core.doodad_audio.sounds.get(snd_h).is_some() {
                core.doodad_audio.stacked_sounds.unregister_sound(
                    snd_h,
                    bool_arg(args, 1),
                    real_arg(args, 2),
                    real_arg(args, 3),
                );
            }
            Some(Ok(null_slot()))
        }
        "SetStackedSound" => {
            let label = match text_arg(core, name, args, 0) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            core.doodad_audio.stacked_sounds.set_stacked_label(
                &label,
                real_arg(args, 1),
                real_arg(args, 2),
            );
            Some(Ok(null_slot()))
        }
        "ClearStackedSound" => {
            let label = match text_arg(core, name, args, 0) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            core.doodad_audio.stacked_sounds.clear_stacked_label(
                &label,
                real_arg(args, 1),
                real_arg(args, 2),
            );
            Some(Ok(null_slot()))
        }
        "SetStackedSoundRect" => {
            let label = match text_arg(core, name, args, 0) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            let rect_h = int_arg(args, 1);
            if let Some(r) = core.rect_of(rect_h) {
                let cx = (r.min_x + r.max_x) * 0.5;
                let cy = (r.min_y + r.max_y) * 0.5;
                core.doodad_audio.stacked_sounds.set_stacked_rect(
                    &label,
                    rect_h,
                    cx,
                    cy,
                    r.max_x - r.min_x,
                    r.max_y - r.min_y,
                );
            }
            Some(Ok(null_slot()))
        }
        "ClearStackedSoundRect" => {
            let label = match text_arg(core, name, args, 0) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            core.doodad_audio
                .stacked_sounds
                .clear_stacked_rect(&label, int_arg(args, 1));
            Some(Ok(null_slot()))
        }
        "ClearMapMusic" => {
            core.doodad_audio.music.clear_map_music();
            Some(Ok(null_slot()))
        }
        "PlayMusic" => {
            let music = match text_arg(core, name, args, 0) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            core.doodad_audio.music.play_music_ex(&music, 0, 0);
            Some(Ok(null_slot()))
        }
        "PlayMusicEx" => {
            let music = match text_arg(core, name, args, 0) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            core.doodad_audio
                .music
                .play_music_ex(&music, int_arg(args, 1), int_arg(args, 2));
            Some(Ok(null_slot()))
        }
        "PlayThematicMusic" => {
            let music = match text_arg(core, name, args, 0) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            core.doodad_audio.music.play_thematic_ex(&music, 0);
            Some(Ok(null_slot()))
        }
        "PlayThematicMusicEx" => {
            let music = match text_arg(core, name, args, 0) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            core.doodad_audio
                .music
                .play_thematic_ex(&music, int_arg(args, 1));
            Some(Ok(null_slot()))
        }
        "EndThematicMusic" => {
            core.doodad_audio.music.end_thematic_music();
            Some(Ok(null_slot()))
        }
        "ResumeMusic" => {
            core.doodad_audio.music.resume_music();
            Some(Ok(null_slot()))
        }
        "StopMusic" => {
            core.doodad_audio.music.stop_music(bool_arg(args, 0));
            Some(Ok(null_slot()))
        }
        "SetMusicVolume" => {
            core.doodad_audio.music.set_volume(int_arg(args, 0));
            Some(Ok(null_slot()))
        }
        "SetMusicPlayPosition" => {
            core.doodad_audio.music.set_play_position(int_arg(args, 0));
            Some(Ok(null_slot()))
        }
        "SetThematicMusicPlayPosition" => {
            core.doodad_audio
                .music
                .set_thematic_play_position(int_arg(args, 0));
            let _ = THEMATIC_MUSIC_FLAGS;
            Some(Ok(null_slot()))
        }
        "TriggerWaitForSound" => {
            let sound = int_arg(args, 0);
            let offset = real_arg(args, 1);
            core.doodad_audio.wait_sound_frame = Some(SoundWaitFrame {
                state: 1,
                sound,
                offset,
            });
            Some(Ok(null_slot()))
        }
        "VolumeGroupSetVolume" => {
            let group = int_arg(args, 0);
            if let Ok(g) = usize::try_from(group) {
                core.doodad_audio
                    .volume_groups
                    .set_volume(g, real_arg(args, 1));
            }
            Some(Ok(null_slot()))
        }
        "VolumeGroupReset" => {
            core.doodad_audio.volume_groups.reset();
            Some(Ok(null_slot()))
        }
        "GetAbilitySound" => {
            let abil_str = match text_arg(core, name, args, 0) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            let sound_type = int_arg(args, 1);
            let text =
                crate::world_runtime::doodad_audio::DoodadAudioState::parse_fourcc(&abil_str)
                    .and_then(|id| core.doodad_audio.get_ability_sound_by_id(id, sound_type))
                    .map(ToString::to_string)
                    .unwrap_or_default();
            Some(string_result(core, name, &text))
        }
        "GetAbilitySoundById" => {
            let abil_id = int_arg(args, 0) as u32;
            let sound_type = int_arg(args, 1);
            let text = core
                .doodad_audio
                .get_ability_sound_by_id(abil_id, sound_type)
                .map(ToString::to_string)
                .unwrap_or_default();
            Some(string_result(core, name, &text))
        }
        _ => None,
    }
}
