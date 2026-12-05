//! 可破坏物/装饰物/可跟踪物（33 名）＋ 声音/音乐（33/37 名）＋ 跨族（4 名）＝ 74 native JASS 分发桥
//! （E-0324 契约 D1–D5；2026-12-03 D2-W 纯消费写码窗）。
//!
//! 既有 2 名可跟踪物事件注册（`trigger_events.rs`）与 8 名声音/音乐 native（`tick_exec.rs` 原位）
//! 均不遮蔽；后者在 `tick_exec.rs` 原位写完 `SoundRecord`／`presentation.music` 后通过本模块
//! `sync_legacy_*` 钩子镜像同步进 `doodad_audio`，保证 `jass_tick_exec_e0211_e0231` 零回退同时
//! 让 `CreateSoundFromLabel`／`CreateMIDISound` 句柄可被全部 D3/D4 setter 统一消费。

use crate::jass::slot_kind;
use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::tick_exec::{EnumStation, Gate, TickExecCore};
use crate::world_runtime::doodad_audio::{
    calc_create_flags, EnumDestructablesPlan, SndDef, SoundInstance, SoundWaitFrame,
    THEMATIC_MUSIC_FLAGS,
};

const STR_UNREACHABLE: &str = "JASS 串实参为运行期串堆 id（会话域不达桥——文本不可取）";
const STR_RESULT: &str = "JASS 返回串未命中字面量串表（运行期串池 intern 通道未达桥）";

#[inline]
fn int_arg(args: &[Slot], idx: usize) -> i32 {
    args.get(idx).map_or(0, |s| s.value)
}

#[inline]
fn bool_arg(args: &[Slot], idx: usize) -> bool {
    args.get(idx).is_some_and(|s| s.value != 0)
}

#[inline]
fn real_arg(args: &[Slot], idx: usize) -> f32 {
    args.get(idx)
        .map(|s| f32::from_bits(s.value as u32))
        .unwrap_or(0.0)
}

#[inline]
fn null_slot() -> Slot {
    Slot { kind: 0, value: 0 }
}

#[inline]
fn int_slot(v: i32) -> Slot {
    Slot {
        kind: slot_kind::INTEGER,
        value: v,
    }
}

#[inline]
fn bool_slot(v: bool) -> Slot {
    Slot {
        kind: slot_kind::BOOLEAN,
        value: i32::from(v),
    }
}

#[inline]
fn real_slot(v: f32) -> Slot {
    Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    }
}

#[inline]
fn handle_slot(h: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: h,
    }
}

#[inline]
fn string_null_slot() -> Slot {
    Slot {
        kind: slot_kind::STRING,
        value: 0,
    }
}

fn unsupported(name: &str, what: &'static str) -> NativeUnsupported {
    let anchor = crate::jass::native(name).map_or(0, |e| e.fn_va);
    NativeUnsupported {
        name: name.to_string(),
        what,
        anchor,
    }
}

fn text_arg(
    core: &TickExecCore,
    name: &str,
    args: &[Slot],
    idx: usize,
) -> Result<String, NativeUnsupported> {
    let Some(slot) = args.get(idx) else {
        return Ok(String::new());
    };
    if slot.value == 0 {
        return Ok(String::new());
    }
    core.literal_text(slot.value)
        .map(ToString::to_string)
        .ok_or_else(|| unsupported(name, STR_UNREACHABLE))
}

/// 返回串按既有口径 intern 回字面量串表；空串返 `(STRING, 0)`。
fn string_result(core: &TickExecCore, name: &str, text: &str) -> Result<Slot, NativeUnsupported> {
    if text.is_empty() {
        return Ok(string_null_slot());
    }
    core.literal_string_id(text)
        .map(|id| Slot {
            kind: slot_kind::STRING,
            value: id as i32,
        })
        .ok_or_else(|| unsupported(name, STR_RESULT))
}

/// `tick_exec.rs` 既有 `CreateMIDISound` 的同步镜像钩子（Q3-C7：`loop=1, is3D=0, own_def=false`）。
pub(crate) fn sync_legacy_create_midi(
    core: &mut TickExecCore,
    handle: i32,
    label_id: i32,
    fade_in: i32,
    fade_out: i32,
) {
    let label = core.literal_text(label_id).unwrap_or("").to_string();
    let def = core
        .doodad_audio
        .sounds
        .label_defs
        .get(&label)
        .cloned()
        .unwrap_or_default();
    let flags = calc_create_flags(false, false, false);
    let inst = SoundInstance::new(
        handle,
        String::new(),
        label,
        String::new(),
        true,
        false,
        false,
        true,
        fade_in,
        fade_out,
        flags,
        false,
        def,
    );
    core.doodad_audio.sounds.instances.insert(handle, inst);
}

/// `tick_exec.rs` 既有 `CreateSoundFromLabel` 的同步镜像钩子（Q3-C3/C4：`own_def=false`）。
#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_legacy_create_from_label(
    core: &mut TickExecCore,
    handle: i32,
    label_id: i32,
    looping: bool,
    is_3d: bool,
    stop_when_out_of_range: bool,
    fade_in: i32,
    fade_out: i32,
) {
    let label = core.literal_text(label_id).unwrap_or("").to_string();
    let def = core
        .doodad_audio
        .sounds
        .label_defs
        .get(&label)
        .cloned()
        .unwrap_or_default();
    let flags = calc_create_flags(stop_when_out_of_range, false, false);
    let inst = SoundInstance::new(
        handle,
        String::new(),
        label,
        String::new(),
        looping,
        is_3d,
        stop_when_out_of_range,
        false,
        fade_in,
        fade_out,
        flags,
        false,
        def,
    );
    core.doodad_audio.sounds.instances.insert(handle, inst);
}

/// `tick_exec.rs` 既有 `StartSound`/`StopSound`/`KillSoundWhenDone` 镜像同步钩子。
pub(crate) fn sync_legacy_start_sound(core: &mut TickExecCore, handle: i32) {
    if let Some(s) = core.doodad_audio.sounds.get_mut(handle) {
        s.playing = true;
    }
}

pub(crate) fn sync_legacy_stop_sound(
    core: &mut TickExecCore,
    handle: i32,
    fade_out: bool,
    kill: bool,
) {
    if let Some(s) = core.doodad_audio.sounds.get_mut(handle) {
        s.playing = false;
        s.stop_fadeout = fade_out;
        s.stop_kill = kill;
    }
}

pub(crate) fn sync_legacy_kill_when_done(core: &mut TickExecCore, handle: i32) {
    if let Some(s) = core.doodad_audio.sounds.get_mut(handle) {
        s.kill_when_done = true;
    }
}

/// `EnumDestructablesInRect@0x6f1e0140` 逐件站（VM 在场的回调同步执行——E-0324
/// D2：压过滤槽 9→过滤→过且有动作压枚举槽 0xc→执行动作→弹 0xc→弹 9）。
#[derive(Debug)]
struct DestructableEnumStation {
    action_entry: u32,
}

impl EnumStation for DestructableEnumStation {
    fn name(&self) -> &str {
        "EnumDestructablesInRect"
    }

    fn anchor(&self) -> u32 {
        0x6f1e_0140
    }

    fn before(&mut self, _core: &mut TickExecCore, _candidate: i32) -> Gate {
        Gate::Next
    }

    fn enter(&mut self, core: &mut TickExecCore, candidate: i32) {
        core.doodad_audio.events.push_filter(candidate);
    }

    fn leave(&mut self, core: &mut TickExecCore) {
        core.doodad_audio.events.pop_filter();
    }

    fn act(
        &mut self,
        core: &mut TickExecCore,
        candidate: i32,
    ) -> Result<Option<u32>, NativeUnsupported> {
        if self.action_entry == 0 {
            return Ok(None);
        }
        core.doodad_audio.events.push_enum(candidate);
        Ok(Some(self.action_entry))
    }

    fn act_done(&mut self, core: &mut TickExecCore) {
        core.doodad_audio.events.pop_enum();
    }

    fn finish(
        self: Box<Self>,
        _core: &mut TickExecCore,
        _kept: Vec<i32>,
    ) -> Result<Slot, NativeUnsupported> {
        Ok(null_slot())
    }
}

/// D1/D2：可破坏物＋装饰物＋可跟踪物（33 名）。
fn dispatch_doodad(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    match name {
        "CreateDestructable" | "CreateDeadDestructable" => {
            let dead = name == "CreateDeadDestructable";
            let type_id = int_arg(args, 0) as u32;
            let x = real_arg(args, 1);
            let y = real_arg(args, 2);
            let face_deg = real_arg(args, 3);
            let scale = real_arg(args, 4);
            let variation = int_arg(args, 5);
            let h = core.doodad_audio.destructables.create(
                type_id,
                x,
                y,
                None,
                face_deg,
                scale,
                variation,
                dead,
                |_tier, _x, _y| 0.0,
            );
            Some(Ok(handle_slot(h)))
        }
        "CreateDestructableZ" | "CreateDeadDestructableZ" => {
            let dead = name == "CreateDeadDestructableZ";
            let type_id = int_arg(args, 0) as u32;
            let x = real_arg(args, 1);
            let y = real_arg(args, 2);
            let z = real_arg(args, 3);
            let face_deg = real_arg(args, 4);
            let scale = real_arg(args, 5);
            let variation = int_arg(args, 6);
            let h = core.doodad_audio.destructables.create(
                type_id,
                x,
                y,
                Some(z),
                face_deg,
                scale,
                variation,
                dead,
                |_tier, _x, _y| 0.0,
            );
            Some(Ok(handle_slot(h)))
        }
        "RemoveDestructable" => {
            core.doodad_audio.destructables.remove(int_arg(args, 0));
            Some(Ok(null_slot()))
        }
        "KillDestructable" => {
            if let Some(d) = core.doodad_audio.destructables.get_mut(int_arg(args, 0)) {
                d.kill();
            }
            Some(Ok(null_slot()))
        }
        "DestructableRestoreLife" => {
            let h = int_arg(args, 0);
            let req = real_arg(args, 1);
            let birth = bool_arg(args, 2);
            if let Some(d) = core.doodad_audio.destructables.get_mut(h) {
                d.restore_life(req, birth);
            }
            Some(Ok(null_slot()))
        }
        "SetDestructableLife" => {
            let h = int_arg(args, 0);
            let v = real_arg(args, 1);
            if let Some(d) = core.doodad_audio.destructables.get_mut(h) {
                d.set_life(v);
            }
            Some(Ok(null_slot()))
        }
        "GetDestructableLife" => {
            let v = core
                .doodad_audio
                .destructables
                .get(int_arg(args, 0))
                .map_or(0.0, |d| d.life_for_jass());
            Some(Ok(real_slot(v)))
        }
        "SetDestructableMaxLife" => {
            let h = int_arg(args, 0);
            let v = real_arg(args, 1);
            if let Some(d) = core.doodad_audio.destructables.get_mut(h) {
                d.set_max_life(v);
            }
            Some(Ok(null_slot()))
        }
        "GetDestructableMaxLife" => {
            let v = core
                .doodad_audio
                .destructables
                .get(int_arg(args, 0))
                .map_or(0.0, |d| d.max_life);
            Some(Ok(real_slot(v)))
        }
        "SetDestructableInvulnerable" => {
            let h = int_arg(args, 0);
            let flag = bool_arg(args, 1);
            if let Some(d) = core.doodad_audio.destructables.get_mut(h) {
                d.set_invulnerable(flag);
            }
            Some(Ok(null_slot()))
        }
        "IsDestructableInvulnerable" => {
            let v = core
                .doodad_audio
                .destructables
                .get(int_arg(args, 0))
                .is_some_and(|d| d.is_invulnerable());
            Some(Ok(bool_slot(v)))
        }
        "ShowDestructable" => {
            let h = int_arg(args, 0);
            let show = bool_arg(args, 1);
            if let Some(d) = core.doodad_audio.destructables.get_mut(h) {
                d.set_visible(show);
            }
            Some(Ok(null_slot()))
        }
        "SetDestructableOccluderHeight" => {
            let h = int_arg(args, 0);
            let height = real_arg(args, 1);
            if let Some(d) = core.doodad_audio.destructables.get_mut(h) {
                d.set_occluder_height(height);
            }
            Some(Ok(null_slot()))
        }
        "GetDestructableOccluderHeight" => {
            let v = core
                .doodad_audio
                .destructables
                .get(int_arg(args, 0))
                .map_or(0.0, |d| d.occluder_height);
            Some(Ok(real_slot(v)))
        }
        "GetDestructableTypeId" => {
            let v = core
                .doodad_audio
                .destructables
                .get(int_arg(args, 0))
                .map_or(0, |d| d.type_id as i32);
            Some(Ok(int_slot(v)))
        }
        "GetDestructableX" => {
            let v = core
                .doodad_audio
                .destructables
                .get(int_arg(args, 0))
                .map_or(0.0, |d| d.x);
            Some(Ok(real_slot(v)))
        }
        "GetDestructableY" => {
            let v = core
                .doodad_audio
                .destructables
                .get(int_arg(args, 0))
                .map_or(0.0, |d| d.y);
            Some(Ok(real_slot(v)))
        }
        "GetDestructableName" => {
            let text = core
                .doodad_audio
                .destructables
                .get(int_arg(args, 0))
                .map(|d| d.name.clone())
                .unwrap_or_default();
            Some(string_result(core, name, &text))
        }
        "SetDestructableAnimation" | "QueueDestructableAnimation" => {
            let anim = match text_arg(core, name, args, 1) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            if let Some(d) = core.doodad_audio.destructables.get_mut(int_arg(args, 0)) {
                if name == "SetDestructableAnimation" {
                    d.set_animation(&anim);
                } else {
                    d.queue_animation(&anim);
                }
            }
            Some(Ok(null_slot()))
        }
        "SetDestructableAnimationSpeed" => {
            let h = int_arg(args, 0);
            let speed = real_arg(args, 1);
            if let Some(d) = core.doodad_audio.destructables.get_mut(h) {
                d.set_anim_speed(speed);
            }
            Some(Ok(null_slot()))
        }
        // EnumDestructablesInRect@0x6f1e0140→0x6f02f3f0(cb=0x6f1df8d0)：逐个压槽 9→
        // 过滤式 vt+0x78→过则有动作则压槽 0xc→调动作→弹 0xc→弹 9（E-0324 D2）。
        // 含叶过滤式（E-0211 增补Z C7／Z6——R99 未接项 U5）：引擎于首个可破坏物处
        // 即调 filter。**VM 在场**＝回调同步执行（逐件站——过滤叶与动作经续体通道
        // 调码，E-0211 增补Z U1 闭合；不登记计划）；**VM 不在场**（直调桥）＝含叶
        // 结构化拒、零副作用（不登记计划）。nil rect／空快照＝引擎零 filter 调用；
        // null／不可达／非 bExp 族＝置空全过。
        "EnumDestructablesInRect" => {
            let rect_h = int_arg(args, 0);
            let filter = int_arg(args, 1);
            let action_entry = int_arg(args, 2) as u32;
            if let Some(rect) = core.rect_of(rect_h) {
                let snapshot = core
                    .doodad_audio
                    .destructables
                    .handles_in_rect(rect.min_x, rect.min_y, rect.max_x, rect.max_y);
                if core.vm_attended() {
                    // 回调同步执行（E-0324 D2：压槽 9→过滤→过则有动作压槽 0xc→
                    // 调动作→弹 0xc→弹 9）——挂起载体＝本站拒因。
                    return Some(core.enum_start_in_arm(
                        Box::new(DestructableEnumStation { action_entry }),
                        filter,
                        snapshot,
                    ));
                }
                if !snapshot.is_empty() {
                    if let Some(Err(e)) = core.filter_verdict_in_arm(filter) {
                        return Some(Err(unsupported(name, e.what)));
                    }
                }
                core.doodad_audio
                    .events
                    .enum_plans
                    .push(EnumDestructablesPlan {
                        rect: rect_h,
                        filter,
                        action_entry,
                        snapshot,
                    });
            }
            Some(Ok(null_slot()))
        }
        "GetEnumDestructable" => Some(Ok(handle_slot(
            core.doodad_audio.events.enum_destructable(),
        ))),
        "GetFilterDestructable" => Some(Ok(handle_slot(
            core.doodad_audio.events.filter_destructable(),
        ))),
        "GetTriggerDestructable" => {
            let h = core
                .doodad_audio
                .events
                .get_trigger_destructable(&core.doodad_audio.destructables);
            Some(Ok(handle_slot(h)))
        }
        "GetOrderTargetDestructable" => {
            let h = core
                .doodad_audio
                .events
                .get_order_target_destructable(&core.doodad_audio.destructables);
            Some(Ok(handle_slot(h)))
        }
        "GetUnitRallyDestructable" => {
            let unit = int_arg(args, 0);
            let alive_unit = core.units().get(&unit).is_some_and(|u| !u.removed);
            let h = if alive_unit {
                core.doodad_audio
                    .events
                    .get_unit_rally_destructable(&core.doodad_audio.destructables, unit)
            } else {
                0
            };
            Some(Ok(handle_slot(h)))
        }
        "SetDoodadAnimation" => {
            let anim = match text_arg(core, name, args, 5) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            core.doodad_audio.doodads.set_doodad_animation(
                real_arg(args, 0),
                real_arg(args, 1),
                real_arg(args, 2),
                int_arg(args, 3),
                bool_arg(args, 4),
                &anim,
                bool_arg(args, 6),
            );
            Some(Ok(null_slot()))
        }
        "SetDoodadAnimationRect" => {
            let anim = match text_arg(core, name, args, 2) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            if let Some(rect) = core.rect_of(int_arg(args, 0)) {
                core.doodad_audio.doodads.set_doodad_animation_rect(
                    rect.min_x,
                    rect.min_y,
                    rect.max_x,
                    rect.max_y,
                    int_arg(args, 1),
                    &anim,
                    bool_arg(args, 3),
                );
            }
            Some(Ok(null_slot()))
        }
        "CreateTrackable" => {
            let model = match text_arg(core, name, args, 0) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            let h = core.doodad_audio.trackables.create(
                &model,
                real_arg(args, 1),
                real_arg(args, 2),
                real_arg(args, 3),
            );
            Some(Ok(handle_slot(h)))
        }
        "GetTriggeringTrackable" => Some(Ok(handle_slot(
            core.doodad_audio.events.get_triggering_trackable(),
        ))),
        _ => None,
    }
}

/// D3/D4/D5：声音对象＋堆叠音＋音乐栈＋音量组＋技能音效＋脚本等待（37 ＋ 4 ＝ 41 名）。
fn dispatch_audio_and_cross(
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

/// E-0324 74 名（33 DOODAD ＋ 37 AUDIO ＋ 4 CROSS_EXTRA）JASS 桥总分发入口。
pub fn try_call_doodad_audio(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    if let Some(r) = dispatch_doodad(core, name, args) {
        return Some(r);
    }
    dispatch_audio_and_cross(core, name, args)
}
