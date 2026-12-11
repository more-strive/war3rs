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
        .or_else(|| core.strings.get(slot.value).map(str::to_string))
        .ok_or_else(|| unsupported(name, STR_UNREACHABLE))
}

/// 返回串（E-0211 增补R 内容寻址，2026-12-11 闭沿留）：同内容字面量→其
/// id；未命中入 core 串堆；空串返 `(STRING, 0)`。
fn string_result(
    core: &mut TickExecCore,
    name: &str,
    text: &str,
) -> Result<Slot, NativeUnsupported> {
    let _ = name;
    if text.is_empty() {
        return Ok(string_null_slot());
    }
    let value = match core.literal_string_id(text) {
        Some(id) => id as i32,
        None => core.strings.intern(text),
    };
    Ok(Slot {
        kind: slot_kind::STRING,
        value,
    })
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

// ── 子模块注记：可破坏物/声音 native 桥按分派族分文件承载（2026-12-11 第三轮拆分班）——
// doodad（`dispatch_doodad` 单 match 整段）、audio（`dispatch_audio_and_cross` 单 match 整段）；
// 参数槽 helper、旧版同步桥（`sync_legacy_*` 对外路径不变）、枚举站与入口 `try_call_doodad_audio` 留根 ──
mod audio;
mod doodad;

use audio::dispatch_audio_and_cross;
use doodad::dispatch_doodad;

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
