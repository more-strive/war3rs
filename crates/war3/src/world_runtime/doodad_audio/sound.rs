//! E-0324 契约 D3＋D4 前半：声音对象 `CSound` / `CSoundInternal` / `SndDef`、独占门 `[+0x13c]`、
//! SLK→Miles 位转换、音量与 3D 衰减、音高 `1.0f` no-op 原版怪癖、时长缓存状态机。
//!
//! 严格按 `docs/evidence/e0324.md` §③ 与 `evidence/summaries/e0324-doodad-audio-emu.txt`
//! Q3-A1..A5、Q3-B1..B7、Q3-C1..C7、Q3-D1..D8、Q3-E1、Q3-E5..E10、Q3-F1 落码。

use std::collections::BTreeMap;

/// `CSound` 4CC 标识（`'+snd'`，`0x6f214ce0`）。
pub const FOURCC_SOUND: u32 = 0x2b73_6e64;

/// `CSoundInternal +0x140` 脏覆写位域。
pub const SND_DIRTY_DISTANCES: u32 = 0x01;
pub const SND_DIRTY_POSITION: u32 = 0x02;
pub const SND_DIRTY_VELOCITY: u32 = 0x04;
pub const SND_DIRTY_CONE_ORIENT: u32 = 0x10;

/// `SndDef +0x40` SLK 旗标关键位。
pub const SLK_FLAG_WANT3D: u32 = 0x0001;
pub const SLK_FLAG_NOECHODELAY: u32 = 0x0200;
pub const SLK_FLAG_RANDOMPITCH: u32 = 0x1000;

/// `CSound +0x2c` 时长缓存标志位。
pub const DUR_FLAG_SET: u32 = 0x1;
pub const DUR_FLAG_LOCKED: u32 = 0x2;

/// `SndChan_SetPitch` 下限（`0x6f956678 = 0x3a83126f = 0.001f`）。
pub const PITCH_FLOOR: f32 = f32::from_bits(0x3a83_126f);

/// `SndDef` 参数定义（默认构造 `0x6f318790` 全字段对拍 Q3-A1）。
#[derive(Debug, Clone, PartialEq)]
pub struct SndDef {
    /// `+0x2c` 默认 127。
    pub volume: u32,
    /// `+0x30` 默认 `1.0f`。
    pub pitch: f32,
    /// `+0x34` 默认 `0.0f`。
    pub pitch_var: f32,
    /// `+0x38` 默认 100。
    pub priority: u32,
    /// `+0x3c` 默认 0（范围 `0..=15`）。
    pub channel: u32,
    /// `+0x40` SLK 旗标（默认 0）。
    pub flags: u32,
    /// `+0x44` 默认 `1000.0f`。
    pub min_dist: f32,
    /// `+0x48` 默认 `10000.0f`。
    pub max_dist: f32,
    /// `+0x4c` 默认 `1000.0f`。
    pub dist_cutoff: f32,
    /// `+0x50` 预存 `dist_cutoff^2`（默认 `1_000_000.0f`）。
    pub dist_cutoff_sq: f32,
    /// `+0x54` 默认 `0.0f`。
    pub cone_inside: f32,
    /// `+0x58` 默认 `0.0f`。
    pub cone_outside: f32,
    /// `+0x5c` 默认 127。
    pub cone_outside_vol: i32,
    /// `+0x70` 默认 `-1`（`0xFFFF_FFFF`）。
    pub last_var_idx: i32,
}

impl Default for SndDef {
    fn default() -> Self {
        Self {
            volume: 127,
            pitch: 1.0,
            pitch_var: 0.0,
            priority: 100,
            channel: 0,
            flags: 0,
            min_dist: 1000.0,
            max_dist: 10000.0,
            dist_cutoff: 1000.0,
            dist_cutoff_sq: 1_000_000.0,
            cone_inside: 0.0,
            cone_outside: 0.0,
            cone_outside_vol: 127,
            last_var_idx: -1,
        }
    }
}

impl SndDef {
    /// `SndDef_CalcPitch`（`0x6f324bd0`，Q3-E9/E10）：
    /// 无 `RANDOMPITCH (0x1000)` 直返 `pitch`；否则由 `rng_u32` 构造 `u ∈ [1.0, 2.0)`，
    /// 最高位 1（负）返 `pitch + var * (2.0 - u)`，最高位 0 返 `pitch + var * (u - 2.0)`。
    pub fn calc_pitch(&self, rng_u32: u32) -> f32 {
        if (self.flags & SLK_FLAG_RANDOMPITCH) == 0 {
            return self.pitch;
        }
        let u = f32::from_bits((rng_u32 & 0x007f_ffff) | 0x3f80_0000);
        if (rng_u32 & 0x8000_0000) != 0 {
            self.pitch + self.pitch_var * (2.0 - u)
        } else {
            self.pitch + self.pitch_var * (u - 2.0)
        }
    }
}

/// `Snd_FadeRates`（`0x6f31fe20`，Q3-A2..A5）：无符号 `max(u32(r), 1)`（负数无符号 >1 原样保留）。
#[inline]
pub fn clamp_fade_rates_unsigned(fade_in: i32, fade_out: i32) -> (u32, u32) {
    ((fade_in as u32).max(1), (fade_out as u32).max(1))
}

/// `Snd_FlagsConvert`（`0x6f3229f0`，Q3-B1..B7）：SLK 旗标 → Miles 旗标 11 位映射。
/// - 基值 `0x2000`；
/// - `bit0..=6` 左移一位 → `0x2..=0x80`；
/// - `bit7 (0x80) → 0x400`、`bit8 (0x100) → 0x800`、`bit15 (0x8000) → 0x8000`、`bit19 (0x80000) → 0x20000`；
/// - `bit9 (0x200, NOECHODELAY)` 清默认 `0x2000`；
/// - `bit12 (0x1000, RANDOMPITCH)` 不触碰 Miles 旗标。
pub fn convert_slk_flags_to_miles(slk_flags: u32) -> u32 {
    let mut out = 0x2000_u32;
    out |= (slk_flags & 0x7f) << 1;
    if (slk_flags & 0x80) != 0 {
        out |= 0x400;
    }
    if (slk_flags & 0x100) != 0 {
        out |= 0x800;
    }
    if (slk_flags & SLK_FLAG_NOECHODELAY) != 0 {
        out &= !0x2000;
    }
    if (slk_flags & 0x8000) != 0 {
        out |= 0x8000;
    }
    if (slk_flags & 0x8_0000) != 0 {
        out |= 0x2_0000;
    }
    out
}

/// 四大创建入口旗标合成（`0x6f21a720` / `0x6f21a820` / `0x6f21a980`，Q3-C1..C7）。
#[inline]
pub fn calc_create_flags(stop_when_out_of_range: bool, file_mode: bool, with_label: bool) -> u32 {
    if with_label {
        if stop_when_out_of_range {
            0x1101
        } else {
            0x1001
        }
    } else {
        let mut f = 0u32;
        if stop_when_out_of_range {
            f |= 0x100;
        }
        if file_mode {
            f |= 0x1;
        }
        f
    }
}

/// `SoundMgr_CreateSound`（`0x6f339670`）：若 `(flags & 0xbe) == 0` 自动补 `0x80`。
#[inline]
pub fn normalize_sound_mgr_flags(flags: u32) -> u32 {
    if (flags & 0xbe) == 0 {
        flags | 0x80
    } else {
        flags
    }
}

/// `VolClampOrMap`（`0x6f16df10`，Q3-E1）：
/// `linear == true` 时原样返回 `vol as u32`；否则无符号夹取 `min(vol as u32, 127)` 查 128 项曲线表。
#[inline]
pub fn vol_clamp_or_map(vol: i32, linear: bool, curve: &[u32; 128]) -> u32 {
    let u = vol as u32;
    if linear {
        u
    } else {
        curve[u.min(127) as usize]
    }
}

/// `SndChan_SetVol`（`0x6f173cb0`，Q3-E5）：主开关 × 音量组 × 3D 系数 × 3D 距离衰减。
#[allow(clippy::too_many_arguments)]
pub fn calc_3d_channel_vol(
    raw_vol: i32,
    linear: bool,
    curve: &[u32; 128],
    master_enabled: bool,
    device_active: bool,
    group_scale: f32,
    global_3d_scale: f32,
    is_3d: bool,
    listener_pos: [f32; 3],
    source_pos: [f32; 3],
    min_dist: f32,
) -> u32 {
    if !master_enabled || !device_active {
        return 0;
    }
    let base = vol_clamp_or_map(raw_vol, linear, curve) as f32;
    let mut v = (base * group_scale) as u32;
    if is_3d {
        v = ((v as f32) * global_3d_scale) as u32;
        let dx = source_pos[0] - listener_pos[0];
        let dy = source_pos[1] - listener_pos[1];
        let dz = source_pos[2] - listener_pos[2];
        let d = (dx * dx + dy * dy + dz * dz).sqrt();
        if d > min_dist && min_dist > 0.0 {
            let exp = (d / min_dist - 1.0) as f64;
            let scale = (100.0 / 1.5_f64.powf(exp)).trunc() as u32;
            v = v.saturating_mul(scale) / 100;
        }
    }
    v
}

/// 活动声道音高与 Miles 派发记录（对拍 Q3-E6..E8）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SndChanState {
    /// `[chan+0x1b0]` 最近有效写入的钳制后音高。
    pub applied_pitch: f32,
    /// `[chan+0x1b4]` 缓存音高（同值早退不重复下发 Miles）。
    pub cached_pitch: f32,
    /// 最近下发给 Miles 的采样率（`trunc(base_rate * pitch)`）。
    pub last_rate: Option<u32>,
    /// 下发给 Miles 的采样率调用总次数。
    pub pitch_calls: u32,
}

impl SndChanState {
    /// `SndChan_SetPitch`（`0x6f173940`，Q3-E6..E8）：
    /// 1. 若输入 `== 0.0f` 或 `== 1.0f` 直接早退 no-op（WC3 经典 `SetSoundPitch(s, 1.0)` 怪癖）；
    /// 2. 下限夹至 `0.001f`（`PITCH_FLOOR`）；
    /// 3. 若等于 `cached_pitch` 早退不重复调 Miles；
    /// 4. 写 `applied_pitch`/`cached_pitch`，以 `trunc(base_rate * pitch)` 更新 `last_rate` 并计次。
    pub fn set_pitch(&mut self, pitch: f32, base_rate: u32) -> Option<u32> {
        if pitch == 0.0 || pitch == 1.0 {
            return None;
        }
        let clamped = if pitch < PITCH_FLOOR {
            PITCH_FLOOR
        } else {
            pitch
        };
        if clamped == self.cached_pitch {
            return None;
        }
        self.applied_pitch = clamped;
        self.cached_pitch = clamped;
        let rate = ((base_rate as f32) * clamped).trunc() as u32;
        self.last_rate = Some(rate);
        self.pitch_calls = self.pitch_calls.wrapping_add(1);
        Some(rate)
    }
}

/// `CSoundInternal`（尺寸 `0x1d4`）＋ `CSound` 代理状态。
#[derive(Debug, Clone, PartialEq)]
pub struct SoundInstance {
    pub handle: i32,
    pub file_name: String,
    pub label: String,
    pub eax_setting: String,
    pub looping: bool,
    pub is_3d: bool,
    pub stop_when_out_of_range: bool,
    pub midi: bool,
    pub fade_in: u32,
    pub fade_out: u32,
    /// 传入 `SoundMgr_CreateSound` 的原始创建旗标（未补 `0x80` 前，便于对拍 Q3-C1..C6）。
    pub create_flags: u32,
    /// 经 `normalize_sound_mgr_flags` 归一化后的旗标。
    pub normalized_flags: u32,
    /// `[+0x13c]` 独占 `SndDef` 标志：`true` 允许写 `SndDef`，`false` 共享标签定义拒写。
    pub own_def: bool,
    /// `[+0x138]` 音频参数定义。
    pub def: SndDef,
    /// `[+0x140]` 脏覆写位域（`bit0`=distances、`bit1`=pos、`bit2`=vel、`bit4`=coneOrient）。
    pub dirty_flags: u32,
    /// `[+0x144/+0x148]` 覆写最小/最大距离。
    pub override_min_dist: f32,
    pub override_max_dist: f32,
    /// `[+0x14c..+0x154]` 位置。
    pub position: [f32; 3],
    /// `[+0x158..+0x160]` 速度。
    pub velocity: [f32; 3],
    /// `[+0x170..+0x178]` 锥朝向。
    pub cone_orientation: [f32; 3],
    /// `[+0x134]` 附加单位句柄（`SetSoundPosition` 解绑清零，Q3-D8）。
    pub attached_unit: Option<i32>,
    /// 解绑附加单位计次（对拍 Q3-D8 引用计数递减语义）。
    pub detach_count: u32,
    /// 活动声道音高状态。
    pub chan: SndChanState,
    /// `[+0x2c]` 时长缓存标志（`bit0`=已设、`bit1`=已锁/已查，Q3-F1）。
    pub duration_flags: u32,
    /// `[+0x30]` 缓存时长（ms）。
    pub duration_ms: i32,
    pub play_position_ms: i32,
    pub loading: bool,
    pub playing: bool,
    pub kill_when_done: bool,
    pub stop_fadeout: bool,
    pub stop_kill: bool,
    /// `SetSoundVolume` 最近写入的原始音量值。
    pub volume_override: Option<i32>,
}

impl SoundInstance {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        handle: i32,
        file_name: String,
        label: String,
        eax_setting: String,
        looping: bool,
        is_3d: bool,
        stop_when_out_of_range: bool,
        midi: bool,
        fade_in: i32,
        fade_out: i32,
        create_flags: u32,
        own_def: bool,
        mut def: SndDef,
    ) -> Self {
        let (fi, fo) = clamp_fade_rates_unsigned(fade_in, fade_out);
        if is_3d {
            def.flags |= SLK_FLAG_WANT3D;
        }
        Self {
            handle,
            file_name,
            label,
            eax_setting,
            looping,
            is_3d,
            stop_when_out_of_range,
            midi,
            fade_in: fi,
            fade_out: fo,
            create_flags,
            normalized_flags: normalize_sound_mgr_flags(create_flags),
            own_def,
            def,
            dirty_flags: 0,
            override_min_dist: 0.0,
            override_max_dist: 0.0,
            position: [0.0; 3],
            velocity: [0.0; 3],
            cone_orientation: [0.0; 3],
            attached_unit: None,
            detach_count: 0,
            chan: SndChanState::default(),
            duration_flags: 0,
            duration_ms: 0,
            play_position_ms: 0,
            loading: false,
            playing: false,
            kill_when_done: false,
            stop_fadeout: false,
            stop_kill: false,
            volume_override: None,
        }
    }

    /// `SetSoundChannel`（`0x6f33cf80`，Q3-D1..D5）：`u32(ch) <= 15` 且 `own_def`。
    pub fn set_channel(&mut self, channel: i32) -> bool {
        let ch = channel as u32;
        if ch > 15 || !self.own_def {
            return false;
        }
        self.def.channel = ch;
        true
    }

    /// `SetSoundDistanceCutoff`（`0x6f22b4c0`，Q3-D6）：要求 `own_def`，写 `cutoff`＋`cutoff^2`。
    pub fn set_distance_cutoff(&mut self, cutoff: f32) -> bool {
        if !self.own_def {
            return false;
        }
        self.def.dist_cutoff = cutoff;
        self.def.dist_cutoff_sq = cutoff * cutoff;
        true
    }

    /// `SetSoundDistances`（`0x6f22b4e0`，Q3-D7）：要求 `own_def`，置 `dirty |= 1` 并写覆写区。
    pub fn set_distances(&mut self, min_dist: f32, max_dist: f32) -> bool {
        if !self.own_def {
            return false;
        }
        self.dirty_flags |= SND_DIRTY_DISTANCES;
        self.override_min_dist = min_dist;
        self.override_max_dist = max_dist;
        self.def.min_dist = min_dist;
        self.def.max_dist = max_dist;
        true
    }

    /// `SetSoundConeAngles`（`0x6f33ce20`）：要求 `own_def`。
    pub fn set_cone_angles(&mut self, inside: f32, outside: f32, outside_vol: i32) -> bool {
        if !self.own_def {
            return false;
        }
        self.def.cone_inside = inside;
        self.def.cone_outside = outside;
        self.def.cone_outside_vol = outside_vol;
        true
    }

    /// `SetSoundParamsFromLabel`（`0x6f33d010`）：要求 `own_def`，复制参数并保留原 `WANT3D bit0`。
    pub fn set_params_from_label(&mut self, template: &SndDef) -> bool {
        if !self.own_def {
            return false;
        }
        let old_want3d = self.def.flags & SLK_FLAG_WANT3D;
        self.def = template.clone();
        self.def.flags = (self.def.flags & !SLK_FLAG_WANT3D) | old_want3d;
        true
    }

    /// `SetSoundPosition`（`0x6f33d080`，Q3-D8）：置 `dirty |= 2`、写坐标，**并解绑附加单位 `[+0x134]`**。
    pub fn set_position(&mut self, x: f32, y: f32, z: f32) {
        if self.attached_unit.take().is_some() {
            self.detach_count = self.detach_count.wrapping_add(1);
        }
        self.dirty_flags |= SND_DIRTY_POSITION;
        self.position = [x, y, z];
    }

    /// `SetSoundConeOrientation`（`0x6f33d080`，Q3-D8）：置 `dirty |= 0x10`。
    pub fn set_cone_orientation(&mut self, x: f32, y: f32, z: f32) {
        self.dirty_flags |= SND_DIRTY_CONE_ORIENT;
        self.cone_orientation = [x, y, z];
    }

    /// `SetSoundVelocity`（`0x6f33d080`，Q3-D8）：置 `dirty |= 4`。
    pub fn set_velocity(&mut self, x: f32, y: f32, z: f32) {
        self.dirty_flags |= SND_DIRTY_VELOCITY;
        self.velocity = [x, y, z];
    }

    /// `AttachSoundToUnit`（`0x6f33d210`）：绑定新单位句柄。
    pub fn attach_to_unit(&mut self, unit: i32) {
        if self.attached_unit.is_some() {
            self.detach_count = self.detach_count.wrapping_add(1);
        }
        self.attached_unit = Some(unit);
    }

    /// `SetSoundDuration`（`0x6f22bba0`，Q3-F1）：置 `bit0` 写 `+0x30`（`lock` 为真兼置 `bit1`）。
    pub fn set_duration(&mut self, duration_ms: i32, lock: bool) {
        self.duration_ms = duration_ms;
        self.duration_flags |= DUR_FLAG_SET;
        if lock {
            self.duration_flags |= DUR_FLAG_LOCKED;
        }
    }

    /// `GetSoundDuration`（`0x6f2155a0`，Q3-F1）：`bit0` 命中直返缓存；未命中调用查询器并置 `bit0|bit1`。
    pub fn get_duration<F>(&mut self, query_fn: F) -> i32
    where
        F: FnOnce(&str) -> i32,
    {
        if (self.duration_flags & DUR_FLAG_SET) != 0 {
            return self.duration_ms;
        }
        let queried = query_fn(&self.file_name);
        self.duration_ms = queried;
        self.duration_flags |= DUR_FLAG_SET | DUR_FLAG_LOCKED;
        queried
    }
}

/// 声音管理器（承载全部 `CSound` 实例、标签 `SndDef` 模板表、文件时长元数据表与全局混音参数）。
#[derive(Debug, Clone, PartialEq)]
pub struct SoundManager {
    pub instances: BTreeMap<i32, SoundInstance>,
    /// E-0283 标签→`SndDef` 参数模板（供 `CreateSoundFromLabel`/`CreateSoundFilenameWithLabel`/
    /// `SetSoundParamsFromLabel` 查表）。
    pub label_defs: BTreeMap<String, SndDef>,
    /// U3 音频文件头毫秒时长元数据表（`GetSoundFileDuration` / `GetSoundDuration` 查询源）。
    pub file_durations_ms: BTreeMap<String, i32>,
    /// U1 128 项非线性音量曲线（默认线性 0..=127，测试可注入定制表对拍 Q3-E1）。
    pub volume_curve: [u32; 128],
    pub linear_volume: bool,
    pub master_sound_enabled: bool,
    pub device_active: bool,
    pub global_3d_scale: f32,
    pub listener_pos: [f32; 3],
    /// 默认采样率（供 `SndChan_SetPitch` 换算 Miles rate，默认 44100）。
    pub default_base_rate: u32,
}

impl SoundManager {
    pub fn new() -> Self {
        let mut curve = [0u32; 128];
        for (i, slot) in curve.iter_mut().enumerate() {
            *slot = i as u32;
        }
        Self {
            instances: BTreeMap::new(),
            label_defs: BTreeMap::new(),
            file_durations_ms: BTreeMap::new(),
            volume_curve: curve,
            linear_volume: false,
            master_sound_enabled: true,
            device_active: true,
            global_3d_scale: 1.0,
            listener_pos: [0.0; 3],
            default_base_rate: 44_100,
        }
    }

    pub fn get(&self, handle: i32) -> Option<&SoundInstance> {
        self.instances.get(&handle)
    }

    pub fn get_mut(&mut self, handle: i32) -> Option<&mut SoundInstance> {
        self.instances.get_mut(&handle)
    }

    /// `GetSoundFileDuration`（`0x6f1e4c00`；U3 缺失时返回 0）。
    pub fn file_duration_ms(&self, file_name: &str) -> i32 {
        self.file_durations_ms.get(file_name).copied().unwrap_or(0)
    }
}

impl Default for SoundManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn q3_a_b_c_defaults_fade_flags_create() {
        let def = SndDef::default();
        assert_eq!(def.volume, 127);
        assert_eq!(def.pitch, 1.0);
        assert_eq!(def.priority, 100);
        assert_eq!(def.min_dist, 1000.0);
        assert_eq!(def.max_dist, 10000.0);
        assert_eq!(def.dist_cutoff_sq, 1_000_000.0);
        assert_eq!(def.last_var_idx, -1);

        assert_eq!(clamp_fade_rates_unsigned(0, 0), (1, 1));
        assert_eq!(clamp_fade_rates_unsigned(-5, 0), (0xFFFF_FFFB, 1));

        assert_eq!(convert_slk_flags_to_miles(0x0), 0x2000);
        assert_eq!(convert_slk_flags_to_miles(0x200), 0x0);
        assert_eq!(convert_slk_flags_to_miles(0x1000), 0x2000);
        assert_eq!(convert_slk_flags_to_miles(0x8828B), 0x28416);

        assert_eq!(calc_create_flags(false, true, false), 0x0001);
        assert_eq!(calc_create_flags(true, true, false), 0x0101);
        assert_eq!(calc_create_flags(false, false, false), 0x0000);
        assert_eq!(calc_create_flags(true, false, false), 0x0100);
        assert_eq!(calc_create_flags(true, true, true), 0x1101);
    }

    #[test]
    fn q3_e_vol_3d_pitch_quirk_and_calc_pitch() {
        let mut curve = [0u32; 128];
        for (i, s) in curve.iter_mut().enumerate() {
            *s = (i as u32) * 10 + 1;
        }
        assert_eq!(vol_clamp_or_map(200, true, &curve), 200);
        assert_eq!(vol_clamp_or_map(-1, false, &curve), 1271);

        let v = calc_3d_channel_vol(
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
            1000.0,
        );
        assert_eq!(v, 28);

        let mut ch = SndChanState::default();
        assert_eq!(ch.set_pitch(1.0, 44_100), None);
        assert_eq!(ch.pitch_calls, 0);
        assert_eq!(ch.set_pitch(0.0001, 44_100), Some(44));
        assert_eq!(ch.set_pitch(1.5, 44_100), Some(66_150));
        assert_eq!(ch.set_pitch(1.5, 44_100), None);
        assert_eq!(ch.pitch_calls, 2);

        let mut def = SndDef {
            pitch: 1.2,
            pitch_var: 0.25,
            flags: SLK_FLAG_RANDOMPITCH,
            ..SndDef::default()
        };
        assert!((def.calc_pitch(0x0040_0000) - 1.075).abs() < 1e-5);
        assert!((def.calc_pitch(0x8040_0000) - 1.325).abs() < 1e-5);
        def.flags = 0;
        assert!((def.calc_pitch(0x8040_0000) - 1.2).abs() < 1e-6);
    }
}
