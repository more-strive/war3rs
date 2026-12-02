//! E-0324 契约 D4 后半 ＋ D5：堆叠环境音（含全表 4 名非 `common.j` 原语）、音乐曲目栈、
//! 8 组 1000ms 音量淡变、`GetAbilitySound{,ById}` 与 `TriggerWaitForSound` 帧挂起状态。
//!
//! 严格按 `docs/evidence/e0324.md` §③／契约 D4–D5 与 `evidence/summaries/e0324-doodad-audio-emu.txt`
//! Q3-E2..E4、Q3-F2..F8 落码。

use std::collections::BTreeMap;

/// 音量组总数（`0..8`，`0x6f33c353 cmp esi, 8`）。
pub const VOLUME_GROUP_COUNT: usize = 8;
/// `VolumeGroupSetVolume` / `VolumeGroupReset` 固定淡变时长（`0x3e8 = 1000ms`）。
pub const VOLUME_FADE_DURATION_MS: u32 = 1000;
/// `PlayThematicMusic*` 主题音创建标志（`0x21`）。
pub const THEMATIC_MUSIC_FLAGS: u32 = 0x21;

/// 堆叠环境音条目（`RegisterStackedSound` / `SetStackedSound{,Rect}`）。
#[derive(Debug, Clone, PartialEq)]
pub struct StackedSoundEntry {
    pub sound_handle: Option<i32>,
    pub label: Option<String>,
    pub by_position: bool,
    pub rect_handle: Option<i32>,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// 区域堆叠环境音管理器（`Register/Unregister/Set/ClearStackedSound{,Rect}`）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StackedSoundManager {
    pub entries: Vec<StackedSoundEntry>,
}

impl StackedSoundManager {
    pub fn register_sound(
        &mut self,
        sound_handle: i32,
        by_position: bool,
        width: f32,
        height: f32,
    ) {
        self.entries.push(StackedSoundEntry {
            sound_handle: Some(sound_handle),
            label: None,
            by_position,
            rect_handle: None,
            x: 0.0,
            y: 0.0,
            width,
            height,
        });
    }

    pub fn unregister_sound(
        &mut self,
        sound_handle: i32,
        by_position: bool,
        width: f32,
        height: f32,
    ) -> bool {
        if let Some(pos) = self.entries.iter().position(|e| {
            e.sound_handle == Some(sound_handle)
                && e.by_position == by_position
                && e.width == width
                && e.height == height
        }) {
            self.entries.remove(pos);
            true
        } else if let Some(pos) = self
            .entries
            .iter()
            .position(|e| e.sound_handle == Some(sound_handle))
        {
            self.entries.remove(pos);
            true
        } else {
            false
        }
    }

    pub fn set_stacked_label(&mut self, label: &str, x: f32, y: f32) {
        self.entries.push(StackedSoundEntry {
            sound_handle: None,
            label: Some(label.to_string()),
            by_position: true,
            rect_handle: None,
            x,
            y,
            width: 0.0,
            height: 0.0,
        });
    }

    pub fn clear_stacked_label(&mut self, label: &str, x: f32, y: f32) -> usize {
        let before = self.entries.len();
        self.entries.retain(|e| {
            !(e.label.as_deref() == Some(label) && e.x == x && e.y == y && e.rect_handle.is_none())
        });
        before - self.entries.len()
    }

    pub fn set_stacked_rect(
        &mut self,
        label: &str,
        rect_handle: i32,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    ) {
        self.entries.push(StackedSoundEntry {
            sound_handle: None,
            label: Some(label.to_string()),
            by_position: true,
            rect_handle: Some(rect_handle),
            x,
            y,
            width: w,
            height: h,
        });
    }

    pub fn clear_stacked_rect(&mut self, label: &str, rect_handle: i32) -> usize {
        let before = self.entries.len();
        self.entries
            .retain(|e| !(e.label.as_deref() == Some(label) && e.rect_handle == Some(rect_handle)));
        before - self.entries.len()
    }
}

/// 音乐曲目栈与主题音状态（`ClearMapMusic`/`PlayMusic{,Ex}`/`PlayThematicMusic{,Ex}`/
/// `EndThematicMusic`/`ResumeMusic`/`StopMusic`/`SetMusicVolume`/`Set{,Thematic}MusicPlayPosition`）。
#[derive(Debug, Clone, PartialEq)]
pub struct MusicState {
    /// 按 `';'` 切分后的常规曲目列表。
    pub playlist: Vec<String>,
    /// `[0x6fbe5d80]` 当前播放索引（`ClearMapMusic` 复位为 `-1` = `0xFFFF_FFFF`，Q3-F2）。
    pub current_index: i32,
    /// `[0x6fb69510]` 首字节（`ClearMapMusic` 清 0，Q3-F2）。
    pub name_buf_first_byte: u8,
    /// 版本化曲目解析表（`'%s_V%d'` 规则支持，可选注入）。
    pub versioned_tracks: BTreeMap<String, String>,
    /// `[0x6fb694a0]` 音乐音量（无符号夹取 `0..=127`，Q3-E2..E4）。
    pub volume: u32,
    pub play_position_ms: i32,
    pub fade_in_ms: i32,
    pub playing: bool,
    pub fade_out_on_stop: bool,
    /// 主题音槽（`[0x6fbe5b60]`）。
    pub thematic_active: bool,
    pub thematic_name: String,
    pub thematic_flags: u32,
    pub thematic_position_ms: i32,
    /// `ResumeMusic` 调用计数（供验证 `EndThematicMusic → ResumeMusic(1)`）。
    pub resume_calls: u32,
}

impl Default for MusicState {
    fn default() -> Self {
        Self {
            playlist: Vec::new(),
            current_index: -1,
            name_buf_first_byte: 0,
            versioned_tracks: BTreeMap::new(),
            volume: 127,
            play_position_ms: 0,
            fade_in_ms: 0,
            playing: false,
            fade_out_on_stop: false,
            thematic_active: false,
            thematic_name: String::new(),
            thematic_flags: 0,
            thematic_position_ms: 0,
            resume_calls: 0,
        }
    }
}

impl MusicState {
    /// `SetMusicVolume`（`0x6f33cd60`，Q3-E2..E4）：无符号 `min(u32(vol), 127)`。
    pub fn set_volume(&mut self, vol: i32) -> u32 {
        let clamped = (vol as u32).min(127);
        self.volume = clamped;
        clamped
    }

    /// `ClearMapMusic`（`0x6f339530`，Q3-F2）：清曲目表、`current_index = -1`、`buf0 = 0`。
    pub fn clear_map_music(&mut self) {
        self.playlist.clear();
        self.current_index = -1;
        self.name_buf_first_byte = 0;
        self.playing = false;
    }

    /// `PlayMusic` / `PlayMusicEx`：查版本表（若有）并按 `';'` 切分曲目列表。
    pub fn play_music_ex(&mut self, music_name: &str, from_ms: i32, fade_in_ms: i32) {
        let resolved = self
            .versioned_tracks
            .get(music_name)
            .map(String::as_str)
            .unwrap_or(music_name);
        self.playlist = resolved
            .split(';')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
            .collect();
        self.name_buf_first_byte = resolved.as_bytes().first().copied().unwrap_or(0);
        self.current_index = if self.playlist.is_empty() { -1 } else { 0 };
        self.play_position_ms = from_ms;
        self.fade_in_ms = fade_in_ms;
        self.playing = !self.playlist.is_empty();
    }

    /// `PlayThematicMusic` / `PlayThematicMusicEx`（`0x6f33bb90`：`flags = 0x21`，淡出常规音乐）。
    pub fn play_thematic_ex(&mut self, music_file: &str, from_ms: i32) {
        self.thematic_active = !music_file.is_empty();
        self.thematic_name = music_file.to_string();
        self.thematic_flags = THEMATIC_MUSIC_FLAGS;
        self.thematic_position_ms = from_ms;
    }

    /// `EndThematicMusic`（`0x6f339af0`）：停主题音并尾跳 `ResumeMusic(1)`。
    pub fn end_thematic_music(&mut self) {
        self.thematic_active = false;
        self.thematic_name.clear();
        self.resume_music();
    }

    /// `ResumeMusic`（`0x6f1f32d0`）。
    pub fn resume_music(&mut self) {
        self.resume_calls = self.resume_calls.wrapping_add(1);
        if !self.playlist.is_empty() {
            self.playing = true;
        }
    }

    /// `StopMusic`（`0x6f1f81f0`）。
    pub fn stop_music(&mut self, fade_out: bool) {
        self.playing = false;
        self.fade_out_on_stop = fade_out;
    }

    pub fn set_play_position(&mut self, millis: i32) {
        self.play_position_ms = millis;
    }

    pub fn set_thematic_play_position(&mut self, millis: i32) {
        self.thematic_position_ms = millis;
    }
}

/// 单组音量淡变记录（`0x6fbe6250` 步长 `0x14`，对拍 Q3-F3/F4）。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct VolumeGroupFade {
    pub active: bool,
    pub start_vol: f32,
    pub target_vol: f32,
    pub start_time_ms: u32,
    pub duration_ms: u32,
}

/// 8 组音量表与 1000ms 线性淡变状态机（`VolumeGroupSetVolume` / `VolumeGroupReset`）。
#[derive(Debug, Clone, PartialEq)]
pub struct VolumeGroupState {
    /// `[0x6fbe6230]` 8 组当前音量（初值 `1.0f`）。
    pub current: [f32; VOLUME_GROUP_COUNT],
    /// `[0x6fbe6250]` 8 组淡变槽。
    pub fades: [VolumeGroupFade; VOLUME_GROUP_COUNT],
    /// 宿主当前时钟（ms，供 `0x6f154d30` 读戳；默认 0，可由宿主推进）。
    pub clock_ms: u32,
}

impl Default for VolumeGroupState {
    fn default() -> Self {
        Self {
            current: [1.0; VOLUME_GROUP_COUNT],
            fades: [VolumeGroupFade::default(); VOLUME_GROUP_COUNT],
            clock_ms: 0,
        }
    }
}

impl VolumeGroupState {
    /// `VolumeGroupSetVolume`（`0x6f1fb700 → 0x6f33d330(group, 1000, scale)`，Q3-F3）。
    pub fn set_volume(&mut self, group: usize, target: f32) -> bool {
        if group >= VOLUME_GROUP_COUNT {
            return false;
        }
        let start = self.current[group];
        self.fades[group] = VolumeGroupFade {
            active: true,
            start_vol: start,
            target_vol: target,
            start_time_ms: self.clock_ms,
            duration_ms: VOLUME_FADE_DURATION_MS,
        };
        true
    }

    /// `VolumeGroupReset`（`0x6f33c310`，Q3-F4）：
    /// 遍历 `0..8`，仅对 `curVol != 1.0f || active` 的组启动 1000ms 复位到 `1.0f`。
    pub fn reset(&mut self) {
        for g in 0..VOLUME_GROUP_COUNT {
            if self.current[g] != 1.0 || self.fades[g].active {
                self.set_volume(g, 1.0);
            }
        }
    }

    /// 推进线性淡变到 `now_ms`（headless 时钟推进辅助）。
    pub fn advance(&mut self, now_ms: u32) {
        self.clock_ms = now_ms;
        for g in 0..VOLUME_GROUP_COUNT {
            let f = &mut self.fades[g];
            if !f.active {
                continue;
            }
            let elapsed = now_ms.saturating_sub(f.start_time_ms);
            if elapsed >= f.duration_ms || f.duration_ms == 0 {
                self.current[g] = f.target_vol;
                f.active = false;
            } else {
                let t = (elapsed as f32) / (f.duration_ms as f32);
                self.current[g] = f.start_vol + (f.target_vol - f.start_vol) * t;
            }
        }
    }
}

/// `AbilityData` / `AbilitySound` 表条目（`GetAbilitySound` / `GetAbilitySoundById`，Q3-F5..F7）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AbilitySoundEntry {
    /// `soundType != 1` 读 `"effectSound"`（`0x6f323d10`，节点 `+0x30`）。
    pub effect_sound: String,
    /// `soundType == 1` 读 `"effectSoundLooped"`（`0x6f323d30`，节点 `+0x34`）。
    pub effect_sound_looped: String,
}

/// 解析技能音效列（`sound_type == 1` → `effectSoundLooped`，其余 → `effectSound`）。
#[inline]
pub fn select_ability_sound(entry: &AbilitySoundEntry, sound_type: i32) -> &str {
    if sound_type == 1 {
        &entry.effect_sound_looped
    } else {
        &entry.effect_sound
    }
}

/// `TriggerWaitForSound`（`0x6f7e3b90`，Q3-F8）线程栈顶帧挂起状态。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SoundWaitFrame {
    /// `frame+0x34`：`1` = 等待声音完成。
    pub state: u32,
    /// `frame+0x38`：等待的声音句柄。
    pub sound: i32,
    /// `frame+0x40`：提前唤醒偏移（秒，`f32`）。
    pub offset: f32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn q3_e2_e4_music_volume_and_f2_clear() {
        let mut m = MusicState::default();
        assert_eq!(m.set_volume(0x50), 80);
        assert_eq!(m.set_volume(0xc8), 127);
        assert_eq!(m.set_volume(-1), 127);

        m.play_music_ex("TrackA;TrackB", 100, 50);
        assert_eq!(m.playlist, vec!["TrackA", "TrackB"]);
        assert_eq!(m.current_index, 0);
        assert_eq!(m.name_buf_first_byte, b'T');

        m.clear_map_music();
        assert_eq!(m.current_index, -1);
        assert_eq!(m.name_buf_first_byte, 0);

        m.play_music_ex("Main", 0, 0);
        m.play_thematic_ex("Boss.mp3", 250);
        assert!(m.thematic_active && m.thematic_flags == THEMATIC_MUSIC_FLAGS);
        m.end_thematic_music();
        assert!(!m.thematic_active && m.resume_calls == 1);
    }

    #[test]
    fn q3_f3_f4_volume_groups() {
        let mut vg = VolumeGroupState::default();
        vg.clock_ms = 77_777;
        vg.current[3] = 0.8;
        assert!(vg.set_volume(3, 0.25));
        assert_eq!(
            vg.fades[3],
            VolumeGroupFade {
                active: true,
                start_vol: 0.8,
                target_vol: 0.25,
                start_time_ms: 77_777,
                duration_ms: 1000,
            }
        );
        vg.reset();
        let actives: Vec<bool> = vg.fades.iter().map(|f| f.active).collect();
        assert_eq!(
            actives,
            vec![false, false, false, true, false, false, false, false]
        );
        assert_eq!(vg.fades[3].target_vol, 1.0);
    }
}
