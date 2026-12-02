//! E-0324 可破坏物/装饰物/可跟踪物（33 名）＋ 声音/音乐（33/37 名）＋ 跨族（4 名）世界运行态。
//!
//! 严格按 `docs/evidence/e0324.md`（契约 D1–D5、未决 U1–U4）与
//! `evidence/summaries/e0324-doodad-audio-{static,emu}.txt`（142/142 与 85/85 PASS）落码。

use std::collections::BTreeMap;

pub mod destructable;
pub mod doodad_trackable;
pub mod music_volume;
pub mod sound;

pub use destructable::{
    clamp_scale, clamp_variation_unsigned, deg_to_rad_soft, ground_z_tier, DestAnimOp,
    DestructableRecord, DestructableStore, DestructableTypeInfo, DEG2RAD_BITS,
    DESTRUCTABLE_HANDLE_BASE, DEST_ANIM_BIRTH, DEST_ANIM_DEATH, DEST_ANIM_STAND, DEST_FLAG_HIDDEN,
    DEST_FLAG_INVULNERABLE, GETZ_INV_128, GETZ_ZERO_EPS, RESTORE_LIFE_FLOOR, RESTORE_ZERO_EPS,
    SCALE_MAX, SCALE_MIN,
};
pub use doodad_trackable::{
    filter_triggering_trackable, DestructableEventContext, DoodadManager, DoodadRecord,
    DoodadSoundEvent, EnumDestructablesPlan, TrackableRecord, TrackableStore, DOODAD_FLAG_HIDDEN,
    EVENT_ORDER_TARGET_DEST_A, EVENT_ORDER_TARGET_DEST_B, EVENT_TRACKABLE_HIT,
    EVENT_TRACKABLE_TRACK, FOURCC_TRACKABLE, TRACKABLE_HANDLE_BASE,
};
pub use music_volume::{
    select_ability_sound, AbilitySoundEntry, MusicState, SoundWaitFrame, StackedSoundEntry,
    StackedSoundManager, VolumeGroupFade, VolumeGroupState, THEMATIC_MUSIC_FLAGS,
    VOLUME_FADE_DURATION_MS, VOLUME_GROUP_COUNT,
};
pub use sound::{
    calc_3d_channel_vol, calc_create_flags, clamp_fade_rates_unsigned, convert_slk_flags_to_miles,
    normalize_sound_mgr_flags, vol_clamp_or_map, SndChanState, SndDef, SoundInstance, SoundManager,
    DUR_FLAG_LOCKED, DUR_FLAG_SET, FOURCC_SOUND, PITCH_FLOOR, SLK_FLAG_NOECHODELAY,
    SLK_FLAG_RANDOMPITCH, SLK_FLAG_WANT3D, SND_DIRTY_CONE_ORIENT, SND_DIRTY_DISTANCES,
    SND_DIRTY_POSITION, SND_DIRTY_VELOCITY,
};

/// E-0324 Q1 机械名表 SHA-1 钉死（`"{name}|0x{va:08x}|{sig}"` 换行拼接）。
pub const ROSTER_SHA1_DOODAD_33: &str = "d19d437c9c320db8eac25a1a9d42ae3d06e48d76";
pub const ROSTER_SHA1_AUDIO_33_COMMON: &str = "7badfadeb33a586b62c2935e9e1ab4295d63dff1";
pub const ROSTER_SHA1_AUDIO_37_FULL: &str = "2660e0b17ff59e90891dd25c2b6d199867b96ff0";
pub const ROSTER_SHA1_COMBINED_66: &str = "9831d00b3d754acc6447514ab53cd2e6e1f35caf";
pub const ROSTER_SHA1_COMBINED_70: &str = "c175425cb34e744d1cf4c5708e1deef35335b8cd";
pub const ROSTER_SHA1_CROSS_4: &str = "53396cc70dffa62482d010604753cc47de2cf9ba";

/// 74 名所属分组（对齐 `e0324-doodad-audio-static.txt` §1）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DoodadAudioGroup {
    /// 可破坏物/装饰物/可跟踪物 33 缺口。
    DoodadGap,
    /// 声音/音乐 `common.j` 33 缺口。
    AudioCommonGap,
    /// 声音/音乐全表多出 4 名非 `common.j` 堆叠音原语。
    AudioNonCommonGap,
    /// 跨族 4 名（`GetAbilitySound{,ById}`＋`VolumeGroup{SetVolume,Reset}`）。
    CrossExtra,
}

/// E-0324 权威分派表条目（74 名 = 33 DOODAD ＋ 37 AUDIO ＋ 4 CROSS_EXTRA）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DoodadAudioNativeSpec {
    pub name: &'static str,
    pub fn_va: u32,
    pub sig: &'static str,
    pub group: DoodadAudioGroup,
}

const fn spec(
    name: &'static str,
    fn_va: u32,
    sig: &'static str,
    group: DoodadAudioGroup,
) -> DoodadAudioNativeSpec {
    DoodadAudioNativeSpec {
        name,
        fn_va,
        sig,
        group,
    }
}

/// E-0324 全部 74 名新增入桥 native 名表（严格按 `e0324-doodad-audio-static.txt` §1 字典序）。
pub const DOODAD_AUDIO_NATIVES: [DoodadAudioNativeSpec; 74] = [
    // === §1.1 DOODAD 33 未转录名表 ===
    spec(
        "CreateDeadDestructable",
        0x6f1d_db60,
        "(IRRRRI)Hdestructable;",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "CreateDeadDestructableZ",
        0x6f1d_dbb0,
        "(IRRRRRI)Hdestructable;",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "CreateDestructable",
        0x6f1d_dc50,
        "(IRRRRI)Hdestructable;",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "CreateDestructableZ",
        0x6f1d_dca0,
        "(IRRRRRI)Hdestructable;",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "CreateTrackable",
        0x6f1d_ec90,
        "(SRRR)Htrackable;",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "DestructableRestoreLife",
        0x6f1d_f980,
        "(Hdestructable;RB)V",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "EnumDestructablesInRect",
        0x6f1e_0140,
        "(Hrect;Hboolexpr;C)V",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "GetDestructableLife",
        0x6f1e_1f70,
        "(Hdestructable;)R",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "GetDestructableMaxLife",
        0x6f1e_1fb0,
        "(Hdestructable;)R",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "GetDestructableName",
        0x6f1e_1fe0,
        "(Hdestructable;)S",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "GetDestructableOccluderHeight",
        0x6f1e_2010,
        "(Hdestructable;)R",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "GetDestructableTypeId",
        0x6f1e_2030,
        "(Hdestructable;)I",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "GetDestructableX",
        0x6f1e_2050,
        "(Hdestructable;)R",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "GetDestructableY",
        0x6f1e_2090,
        "(Hdestructable;)R",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "GetEnumDestructable",
        0x6f1e_2150,
        "()Hdestructable;",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "GetFilterDestructable",
        0x6f1e_2470,
        "()Hdestructable;",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "GetOrderTargetDestructable",
        0x6f1e_37c0,
        "()Hdestructable;",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "GetTriggerDestructable",
        0x6f1e_5d30,
        "()Hdestructable;",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "GetTriggeringTrackable",
        0x6f1e_5e90,
        "()Htrackable;",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "GetUnitRallyDestructable",
        0x6f1e_63f0,
        "(Hunit;)Hdestructable;",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "IsDestructableInvulnerable",
        0x6f1e_7870,
        "(Hdestructable;)B",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "KillDestructable",
        0x6f1e_fc90,
        "(Hdestructable;)V",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "QueueDestructableAnimation",
        0x6f1f_26d0,
        "(Hdestructable;S)V",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "RemoveDestructable",
        0x6f1f_2cc0,
        "(Hdestructable;)V",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "SetDestructableAnimation",
        0x6f1f_4a10,
        "(Hdestructable;S)V",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "SetDestructableAnimationSpeed",
        0x6f1f_4ad0,
        "(Hdestructable;R)V",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "SetDestructableInvulnerable",
        0x6f1f_4b00,
        "(Hdestructable;B)V",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "SetDestructableLife",
        0x6f1f_4b20,
        "(Hdestructable;R)V",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "SetDestructableMaxLife",
        0x6f1f_4b40,
        "(Hdestructable;R)V",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "SetDestructableOccluderHeight",
        0x6f1f_4b90,
        "(Hdestructable;R)V",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "SetDoodadAnimation",
        0x6f1f_4be0,
        "(RRRIBSB)V",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "SetDoodadAnimationRect",
        0x6f1f_4c40,
        "(Hrect;ISB)V",
        DoodadAudioGroup::DoodadGap,
    ),
    spec(
        "ShowDestructable",
        0x6f1f_7dd0,
        "(Hdestructable;B)V",
        DoodadAudioGroup::DoodadGap,
    ),
    // === §1.2 AUDIO 37 未转录名表（33 common.j + 4 非 common.j） ===
    spec(
        "AttachSoundToUnit",
        0x6f1d_a8f0,
        "(Hsound;Hunit;)V",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "ClearMapMusic",
        0x6f1d_b220,
        "()V",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "ClearStackedSound",
        0x6f1d_b3a0,
        "(SRR)V",
        DoodadAudioGroup::AudioNonCommonGap,
    ),
    spec(
        "ClearStackedSoundRect",
        0x6f1d_b3f0,
        "(SHrect;)V",
        DoodadAudioGroup::AudioNonCommonGap,
    ),
    spec(
        "CreateSound",
        0x6f1d_e740,
        "(SBBBIIS)Hsound;",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "CreateSoundFilenameWithLabel",
        0x6f1d_e860,
        "(SBBBIIS)Hsound;",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "EndThematicMusic",
        0x6f1e_0130,
        "()V",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "GetSoundDuration",
        0x6f1e_4be0,
        "(Hsound;)I",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "GetSoundFileDuration",
        0x6f1e_4c00,
        "(S)I",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "GetSoundIsLoading",
        0x6f1e_4c20,
        "(Hsound;)B",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "GetSoundIsPlaying",
        0x6f1e_4c40,
        "(Hsound;)B",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "PlayMusic",
        0x6f1f_1dd0,
        "(S)V",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "PlayMusicEx",
        0x6f1f_1e00,
        "(SII)V",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "PlayThematicMusic",
        0x6f1f_1e30,
        "(S)V",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "PlayThematicMusicEx",
        0x6f1f_1e50,
        "(SI)V",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "RegisterStackedSound",
        0x6f1f_2be0,
        "(Hsound;BRR)V",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "ResumeMusic",
        0x6f1f_32d0,
        "()V",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "SetMusicPlayPosition",
        0x6f1f_5f80,
        "(I)V",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "SetMusicVolume",
        0x6f1f_5f90,
        "(I)V",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "SetSoundChannel",
        0x6f1f_6690,
        "(Hsound;I)V",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "SetSoundConeAngles",
        0x6f1f_66b0,
        "(Hsound;RRI)V",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "SetSoundConeOrientation",
        0x6f1f_6700,
        "(Hsound;RRR)V",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "SetSoundDistanceCutoff",
        0x6f1f_6760,
        "(Hsound;R)V",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "SetSoundDistances",
        0x6f1f_6790,
        "(Hsound;RR)V",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "SetSoundDuration",
        0x6f1f_67d0,
        "(Hsound;I)V",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "SetSoundParamsFromLabel",
        0x6f1f_6800,
        "(Hsound;S)V",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "SetSoundPitch",
        0x6f1f_6830,
        "(Hsound;R)V",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "SetSoundPlayPosition",
        0x6f1f_6860,
        "(Hsound;I)V",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "SetSoundPosition",
        0x6f1f_6880,
        "(Hsound;RRR)V",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "SetSoundVelocity",
        0x6f1f_68e0,
        "(Hsound;RRR)V",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "SetSoundVolume",
        0x6f1f_6940,
        "(Hsound;I)V",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "SetStackedSound",
        0x6f1f_6960,
        "(SRR)V",
        DoodadAudioGroup::AudioNonCommonGap,
    ),
    spec(
        "SetStackedSoundRect",
        0x6f1f_69c0,
        "(SHrect;)V",
        DoodadAudioGroup::AudioNonCommonGap,
    ),
    spec(
        "SetThematicMusicPlayPosition",
        0x6f1f_7050,
        "(I)V",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "StopMusic",
        0x6f1f_81f0,
        "(B)V",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "TriggerWaitForSound",
        0x6f1f_a4d0,
        "(Hsound;R)V",
        DoodadAudioGroup::AudioCommonGap,
    ),
    spec(
        "UnregisterStackedSound",
        0x6f1f_b680,
        "(Hsound;BRR)V",
        DoodadAudioGroup::AudioCommonGap,
    ),
    // === §1.2 跨族 4 名 ===
    spec(
        "GetAbilitySound",
        0x6f1e_15f0,
        "(SHsoundtype;)S",
        DoodadAudioGroup::CrossExtra,
    ),
    spec(
        "GetAbilitySoundById",
        0x6f1e_1630,
        "(IHsoundtype;)S",
        DoodadAudioGroup::CrossExtra,
    ),
    spec(
        "VolumeGroupSetVolume",
        0x6f1f_b700,
        "(Hvolumegroup;R)V",
        DoodadAudioGroup::CrossExtra,
    ),
    spec(
        "VolumeGroupReset",
        0x6f1f_b6f0,
        "()V",
        DoodadAudioGroup::CrossExtra,
    ),
];

/// E-0324 域聚合根：可破坏物＋装饰物＋可跟踪物＋声音＋堆叠音＋音乐＋音量组＋技能音效＋等待帧。
#[derive(Debug, Clone, PartialEq)]
pub struct DoodadAudioState {
    pub destructables: DestructableStore,
    pub events: DestructableEventContext,
    pub doodads: DoodadManager,
    pub trackables: TrackableStore,
    pub sounds: SoundManager,
    pub stacked_sounds: StackedSoundManager,
    pub music: MusicState,
    pub volume_groups: VolumeGroupState,
    /// `GetAbilitySound` / `GetAbilitySoundById` 查表源（键=技能 4CC）。
    pub ability_sounds: BTreeMap<u32, AbilitySoundEntry>,
    /// `TriggerWaitForSound` 最近写入的线程栈顶等待帧（Q3-F8）。
    pub wait_sound_frame: Option<SoundWaitFrame>,
}

impl DoodadAudioState {
    pub fn new() -> Self {
        Self {
            destructables: DestructableStore::new(),
            events: DestructableEventContext::default(),
            doodads: DoodadManager::new(),
            trackables: TrackableStore::new(),
            sounds: SoundManager::new(),
            stacked_sounds: StackedSoundManager::default(),
            music: MusicState::default(),
            volume_groups: VolumeGroupState::default(),
            ability_sounds: BTreeMap::new(),
            wait_sound_frame: None,
        }
    }

    /// 按技能 4CC 字符串或整数查 `GetAbilitySound{,ById}`（Q3-F5..F7）。
    pub fn get_ability_sound_by_id(&self, abil_id: u32, sound_type: i32) -> Option<&str> {
        let entry = self.ability_sounds.get(&abil_id)?;
        Some(select_ability_sound(entry, sound_type))
    }

    /// 4 字符 ASCII 技能码 → 大端 u32 4CC（如 `"AHbz" -> 0x4148627a`）。
    pub fn parse_fourcc(s: &str) -> Option<u32> {
        let b = s.as_bytes();
        if b.len() != 4 {
            return None;
        }
        Some(u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }
}

impl Default for DoodadAudioState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roster_counts_match_e0324() {
        let d = DOODAD_AUDIO_NATIVES
            .iter()
            .filter(|s| s.group == DoodadAudioGroup::DoodadGap)
            .count();
        let ac = DOODAD_AUDIO_NATIVES
            .iter()
            .filter(|s| s.group == DoodadAudioGroup::AudioCommonGap)
            .count();
        let an = DOODAD_AUDIO_NATIVES
            .iter()
            .filter(|s| s.group == DoodadAudioGroup::AudioNonCommonGap)
            .count();
        let x = DOODAD_AUDIO_NATIVES
            .iter()
            .filter(|s| s.group == DoodadAudioGroup::CrossExtra)
            .count();
        assert_eq!((d, ac, an, x), (33, 33, 4, 4));
    }
}
