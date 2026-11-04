//! sound 记账域：音效/音乐全局态——纯 VM 记账，零模拟耦合（UI 记账族
//! 收官件；引擎无服务器侧语义，客户端壳 3.9 接显示时的契约面）。
//!
//! 签名以 1.26 生效版为准（探针实证 51 native：sound 37 + music 12 +
//! GetAbilitySound×2；hashtable 的 Save/LoadSoundHandle 已泛型覆盖）。
//! sound 句柄记完整声源参数（Create×4 形参 + Setter 族）——3.9 客户端
//! 壳消费契约；读回仅三件：IsPlaying/IsLoading/Duration。
//!
//! **假设而非实证**（记此处待定案）：
//! - StartSound 置 playing、StopSound 清之（fadeOut 不影响记账位；
//!   引擎真实播放异步，记账位 = 「被指令播放中」）；
//! - GetSoundIsLoading 恒 false（本地引擎即加载——远程加载语义未证）；
//! - GetSoundDuration 答最近 SetSoundDuration 值、未设答 0（真实文件
//!   时长未解析；Set 在引擎是 3D 距离衰减用的覆盖，此处简化）；
//! - GetSoundFileDuration / GetAbilitySound(ById) 数据面未接线：0 / 空串
//!   （45 刀 ability 目录无声音标签列——记档，接数据后只动此处）；
//! - music 全局态单调记账（Play/Stop/Resume/End 改「当前曲」与暂停位，
//!   SetMapMusic 记名不自动播放——Blizzard.j 包装层决定时机）；
//! - 音量/音高/声道不钳区间（原样记账，与 leaderboard 颜色同规）。

use std::collections::HashMap;
use std::rc::Rc;

use crate::value::{Handle, Value};
use crate::ExecError;

/// 一个声源（Create 形参 + Setter 族全量记账）。
/// 读侧 = 3.9 客户端壳消费契约（env 先例是测试直断；本域字段多，
/// allow 明示——native 读回只有 IsPlaying/Duration 三件）
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub(crate) struct Sound {
    pub(crate) file: Rc<str>,
    pub(crate) looping: bool,
    pub(crate) is_3d: bool,
    pub(crate) stop_when_out_of_range: bool,
    pub(crate) fade_in: i32,
    pub(crate) fade_out: i32,
    pub(crate) eax: Rc<str>,
    pub(crate) label: Rc<str>,
    pub(crate) cutoff: f32,
    pub(crate) channel: i32,
    pub(crate) volume: i32,
    pub(crate) pitch: f32,
    pub(crate) play_position_ms: i32,
    pub(crate) min_dist: f32,
    pub(crate) max_dist: f32,
    pub(crate) cone_inside: f32,
    pub(crate) cone_outside: f32,
    pub(crate) cone_outside_volume: i32,
    pub(crate) cone_orientation: (f32, f32, f32),
    pub(crate) position: (f32, f32, f32),
    pub(crate) velocity: (f32, f32, f32),
    /// AttachSoundToUnit 的单位句柄（0 = 未挂）
    pub(crate) attached_unit: u32,
    pub(crate) playing: bool,
    pub(crate) kill_when_done: bool,
    /// SetSoundDuration 覆盖值（None = 未设，读回答 0——见模块注释）
    pub(crate) duration_override: Option<i32>,
    pub(crate) stacked: bool,
}

impl Sound {
    fn new(file: Rc<str>, looping: bool, is_3d: bool, stop: bool, fin: i32, fout: i32) -> Self {
        Self {
            file,
            looping,
            is_3d,
            stop_when_out_of_range: stop,
            fade_in: fin,
            fade_out: fout,
            eax: "".into(),
            label: "".into(),
            cutoff: 0.0,
            channel: 0,
            volume: 0,
            pitch: 1.0,
            play_position_ms: 0,
            min_dist: 0.0,
            max_dist: 0.0,
            cone_inside: 0.0,
            cone_outside: 0.0,
            cone_outside_volume: 0,
            cone_orientation: (0.0, 0.0, 0.0),
            position: (0.0, 0.0, 0.0),
            velocity: (0.0, 0.0, 0.0),
            attached_unit: 0,
            playing: false,
            kill_when_done: false,
            duration_override: None,
            stacked: false,
        }
    }
}

/// 音乐全局态（非句柄——一张全局账）
#[derive(Debug, Default, Clone)]
pub(crate) struct Music {
    pub(crate) map_music: Rc<str>,
    pub(crate) map_random: bool,
    pub(crate) map_index: i32,
    pub(crate) current: Rc<str>,
    pub(crate) playing: bool,
    pub(crate) thematic: Rc<str>,
    pub(crate) thematic_playing: bool,
    pub(crate) volume: i32,
    pub(crate) position_ms: i32,
    pub(crate) thematic_position_ms: i32,
}

/// sound 句柄表 + music 全局
#[derive(Debug, Default)]
pub(crate) struct Sounds {
    sounds: HashMap<u32, Sound>,
    music: Music,
    environment: Rc<str>,
}

fn s_mut<'a>(it: &'a mut super::Interp<'_>, h: Handle) -> Option<&'a mut Sound> {
    it.sound.sounds.get_mut(&h.0)
}

pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    let handle = |i: usize| args.get(i).and_then(Value::as_handle);
    // 整参直取 Value::Int（第三十四刀批量修后全域同规）
    let int = |i: usize| match args.get(i) {
        Some(Value::Int(v)) => *v,
        _ => 0,
    };
    let real = |i: usize| match args.get(i) {
        Some(Value::Real(v)) => *v,
        Some(Value::Int(v)) => *v as f32,
        _ => 0.0,
    };
    let flag = |i: usize| args.get(i).is_some_and(Value::as_bool);
    let str_arg = |i: usize| match args.get(i) {
        Some(Value::Str(s)) => Some(Rc::clone(s)),
        _ => None,
    };
    let r = |v: Value| Some(Ok(v));
    match name {
        // ———— 声源生命周期 ————
        "CreateSound" => {
            let h = it.alloc_handle();
            let file = str_arg(0).unwrap_or_else(|| "".into());
            it.sound.sounds.insert(
                h.0,
                Sound::new(file, flag(1), flag(2), flag(3), int(4), int(5)),
            );
            r(Value::Handle(h))
        }
        "CreateSoundFilenameWithLabel" => {
            let h = it.alloc_handle();
            let file = str_arg(0).unwrap_or_else(|| "".into());
            let mut snd = Sound::new(file, flag(1), flag(2), flag(3), int(4), int(5));
            snd.label = str_arg(6).unwrap_or_else(|| "".into());
            it.sound.sounds.insert(h.0, snd);
            r(Value::Handle(h))
        }
        "CreateSoundFromLabel" => {
            let h = it.alloc_handle();
            let label = str_arg(0).unwrap_or_else(|| "".into());
            let mut snd = Sound::new(Rc::clone(&label), flag(1), flag(2), flag(3), int(4), int(5));
            snd.label = label;
            it.sound.sounds.insert(h.0, snd);
            r(Value::Handle(h))
        }
        "CreateMIDISound" => {
            let h = it.alloc_handle();
            let label = str_arg(0).unwrap_or_else(|| "".into());
            let mut snd = Sound::new(Rc::clone(&label), false, false, false, int(1), int(2));
            snd.label = label;
            it.sound.sounds.insert(h.0, snd);
            r(Value::Handle(h))
        }
        // ———— Setter 族：坏柄空转 ————
        "SetSoundParamsFromLabel" => {
            if let (Some(snd), Some(l)) = (handle(0).and_then(|h| s_mut(it, h)), str_arg(1)) {
                snd.label = l;
            }
            r(Value::Null)
        }
        "SetSoundDistanceCutoff" => {
            if let Some(snd) = handle(0).and_then(|h| s_mut(it, h)) {
                snd.cutoff = real(1);
            }
            r(Value::Null)
        }
        "SetSoundChannel" => {
            if let Some(snd) = handle(0).and_then(|h| s_mut(it, h)) {
                snd.channel = int(1);
            }
            r(Value::Null)
        }
        "SetSoundVolume" => {
            if let Some(snd) = handle(0).and_then(|h| s_mut(it, h)) {
                snd.volume = int(1);
            }
            r(Value::Null)
        }
        "SetSoundPitch" => {
            if let Some(snd) = handle(0).and_then(|h| s_mut(it, h)) {
                snd.pitch = real(1);
            }
            r(Value::Null)
        }
        "SetSoundPlayPosition" => {
            if let Some(snd) = handle(0).and_then(|h| s_mut(it, h)) {
                snd.play_position_ms = int(1);
            }
            r(Value::Null)
        }
        "SetSoundDistances" => {
            if let Some(snd) = handle(0).and_then(|h| s_mut(it, h)) {
                snd.min_dist = real(1);
                snd.max_dist = real(2);
            }
            r(Value::Null)
        }
        "SetSoundConeAngles" => {
            if let Some(snd) = handle(0).and_then(|h| s_mut(it, h)) {
                snd.cone_inside = real(1);
                snd.cone_outside = real(2);
                snd.cone_outside_volume = int(3);
            }
            r(Value::Null)
        }
        "SetSoundConeOrientation" => {
            if let Some(snd) = handle(0).and_then(|h| s_mut(it, h)) {
                snd.cone_orientation = (real(1), real(2), real(3));
            }
            r(Value::Null)
        }
        "SetSoundPosition" => {
            if let Some(snd) = handle(0).and_then(|h| s_mut(it, h)) {
                snd.position = (real(1), real(2), real(3));
            }
            r(Value::Null)
        }
        "SetSoundVelocity" => {
            if let Some(snd) = handle(0).and_then(|h| s_mut(it, h)) {
                snd.velocity = (real(1), real(2), real(3));
            }
            r(Value::Null)
        }
        "AttachSoundToUnit" => {
            if let Some(snd) = handle(0).and_then(|h| s_mut(it, h)) {
                snd.attached_unit = handle(1).map_or(0, |u| u.0);
            }
            r(Value::Null)
        }
        // ———— 播放控制与读回 ————
        "StartSound" => {
            if let Some(snd) = handle(0).and_then(|h| s_mut(it, h)) {
                snd.playing = true;
            }
            r(Value::Null)
        }
        "StopSound" => {
            if let Some(snd) = handle(0).and_then(|h| s_mut(it, h)) {
                snd.playing = false;
                if flag(1) {
                    snd.kill_when_done = true;
                }
            }
            r(Value::Null)
        }
        "KillSoundWhenDone" => {
            if let Some(snd) = handle(0).and_then(|h| s_mut(it, h)) {
                snd.kill_when_done = true;
            }
            r(Value::Null)
        }
        "SetSoundDuration" => {
            if let Some(snd) = handle(0).and_then(|h| s_mut(it, h)) {
                snd.duration_override = Some(int(1));
            }
            r(Value::Null)
        }
        "GetSoundDuration" => r(Value::Int(
            handle(0)
                .and_then(|h| it.sound.sounds.get(&h.0))
                .and_then(|snd| snd.duration_override)
                .unwrap_or(0),
        )),
        "GetSoundFileDuration" => r(Value::Int(0)), // 数据面未接线（模块注释）
        "GetSoundIsPlaying" => r(Value::Bool(
            handle(0)
                .and_then(|h| it.sound.sounds.get(&h.0))
                .is_some_and(|snd| snd.playing),
        )),
        "GetSoundIsLoading" => r(Value::Bool(false)), // 假设档（模块注释）
        "RegisterStackedSound" => {
            if let Some(snd) = handle(0).and_then(|h| s_mut(it, h)) {
                snd.stacked = true;
            }
            r(Value::Null)
        }
        "UnregisterStackedSound" => {
            if let Some(snd) = handle(0).and_then(|h| s_mut(it, h)) {
                snd.stacked = false;
            }
            r(Value::Null)
        }
        "NewSoundEnvironment" => {
            it.sound.environment = str_arg(0).unwrap_or_else(|| "".into());
            r(Value::Null)
        }
        // ———— 音乐全局态 ————
        "SetMapMusic" => {
            it.sound.music.map_music = str_arg(0).unwrap_or_else(|| "".into());
            it.sound.music.map_random = flag(1);
            it.sound.music.map_index = int(2);
            r(Value::Null)
        }
        "ClearMapMusic" => {
            it.sound.music.map_music = "".into();
            it.sound.music.map_random = false;
            it.sound.music.map_index = 0;
            r(Value::Null)
        }
        "PlayMusic" => {
            it.sound.music.current = str_arg(0).unwrap_or_else(|| "".into());
            it.sound.music.playing = true;
            r(Value::Null)
        }
        "PlayMusicEx" => {
            it.sound.music.current = str_arg(0).unwrap_or_else(|| "".into());
            it.sound.music.playing = true;
            r(Value::Null)
        }
        "StopMusic" => {
            it.sound.music.playing = false;
            r(Value::Null)
        }
        "ResumeMusic" => {
            it.sound.music.playing = true;
            r(Value::Null)
        }
        "PlayThematicMusic" => {
            it.sound.music.thematic = str_arg(0).unwrap_or_else(|| "".into());
            it.sound.music.thematic_playing = true;
            r(Value::Null)
        }
        "PlayThematicMusicEx" => {
            it.sound.music.thematic = str_arg(0).unwrap_or_else(|| "".into());
            it.sound.music.thematic_playing = true;
            r(Value::Null)
        }
        "EndThematicMusic" => {
            it.sound.music.thematic_playing = false;
            r(Value::Null)
        }
        "SetMusicVolume" => {
            it.sound.music.volume = int(0);
            r(Value::Null)
        }
        "SetMusicPlayPosition" => {
            it.sound.music.position_ms = int(0);
            r(Value::Null)
        }
        "SetThematicMusicPlayPosition" => {
            it.sound.music.thematic_position_ms = int(0);
            r(Value::Null)
        }
        // 数据面未接线：45 刀 ability 目录无声音标签列（模块注释记档）
        "GetAbilitySound" | "GetAbilitySoundById" => r(Value::Str("".into())),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
