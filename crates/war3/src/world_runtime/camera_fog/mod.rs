//! E-0323 镜头 Camera（37 名）＋ 战争迷雾/可见性 Fog/Visibility（24 名）＝ 61 native 世界运行态。
//!
//! 严格按 `docs/evidence/e0323.md`（契约 C1–C5、勘正 K-1..K-3、未决①..④）与
//! `evidence/summaries/e0323-camera-fog-{static,emu}.txt` 落码。

use std::collections::BTreeMap;

pub mod camera;
/// 场景相机记录 eye/up 源域公式纯函数核（CAM-FINISH-W 2026-12-12；E-0323
/// 增补 CAM-EV3 ②＋E-0295 事实⑲——`from_state` up=ẑ 维持不变〔CAM-EV3
/// 落码契约④〕，本核＝记录路径显式输入建模面，零行为接线）。
pub mod camera_record;
pub mod camera_setup;
pub mod fog_map;
pub mod fog_modifier;
pub mod noise;

pub use camera::{CameraState, GroundZFn, GroundZSampler, GROUND_SAMPLE_OFFSETS};
pub use camera_record::{camera_record_eye, camera_record_up};
pub use camera_setup::CameraSetup;
pub use fog_map::{FogOfWarGrid, TerrainFogState};
pub use fog_modifier::FogModifier;

/// E-0323 Q1 入口 VA 有序名表 sha1 钉死。
pub const CAM_37_VA_SHA1: &str = "c6c8520ca8916598043b6cec6952d87c850dbe6f";
pub const FOG_24_VA_SHA1: &str = "75146f99223062e7f02167a31308efef9a0364e8";
pub const ALL_61_VA_SHA1: &str = "d9f552fdfa044208a3824848d5a999057fc1516b";

/// 4CC 对象标识钉。
pub const FOURCC_CAMERA: u32 = 0x2b63_616d; // '+cam'
pub const FOURCC_CAMERA_SETUP: u32 = 0x2b63_7374; // '+cst'
pub const FOURCC_FOG_MODIFIER: u32 = 0x2b66_676d; // '+fgm'

/// 句柄域基址（独立于既有 item/pool 域）。
pub const CAMERA_SETUP_HANDLE_BASE: i32 = 0x2F30_0000;
pub const FOG_MODIFIER_HANDLE_BASE: i32 = 0x2F31_0000;

/// 61 名所属子域分组。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CameraFogGroup {
    Camera,
    Fog,
}

/// C1 权威分派表条目（61 名）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CameraFogNativeSpec {
    pub name: &'static str,
    pub fn_va: u32,
    pub sig: &'static str,
    pub group: CameraFogGroup,
}

const fn spec(
    name: &'static str,
    fn_va: u32,
    sig: &'static str,
    group: CameraFogGroup,
) -> CameraFogNativeSpec {
    CameraFogNativeSpec {
        name,
        fn_va,
        sig,
        group,
    }
}

/// E-0323 权威 61 名分派表（CAM 37 在前、FOG 24 在后，严格对齐 `ALL_61_VA_SHA1`）。
#[rustfmt::skip]
pub const CAMERA_FOG_NATIVES: [CameraFogNativeSpec; 61] = [
    spec("AdjustCameraField", 0x6f1d_a6c0, "(Hcamerafield;RR)V", CameraFogGroup::Camera),
    spec("CameraSetSmoothingFactor", 0x6f1d_aa60, "(R)V", CameraFogGroup::Camera),
    spec("CameraSetSourceNoise", 0x6f1d_aa90, "(RR)V", CameraFogGroup::Camera),
    spec("CameraSetSourceNoiseEx", 0x6f1d_ab30, "(RRB)V", CameraFogGroup::Camera),
    spec("CameraSetTargetNoise", 0x6f1d_abd0, "(RR)V", CameraFogGroup::Camera),
    spec("CameraSetTargetNoiseEx", 0x6f1d_ac80, "(RRB)V", CameraFogGroup::Camera),
    spec("CameraSetupApply", 0x6f1d_ad30, "(Hcamerasetup;BB)V", CameraFogGroup::Camera),
    spec("CameraSetupApplyForceDuration", 0x6f1d_ad60, "(Hcamerasetup;BR)V", CameraFogGroup::Camera),
    spec("CameraSetupApplyForceDurationWithZ", 0x6f1d_ad90, "(Hcamerasetup;RR)V", CameraFogGroup::Camera),
    spec("CameraSetupApplyWithZ", 0x6f1d_adc0, "(Hcamerasetup;R)V", CameraFogGroup::Camera),
    spec("CameraSetupGetDestPositionLoc", 0x6f1d_adf0, "(Hcamerasetup;)Hlocation;", CameraFogGroup::Camera),
    spec("CameraSetupGetDestPositionX", 0x6f1d_ae40, "(Hcamerasetup;)R", CameraFogGroup::Camera),
    spec("CameraSetupGetDestPositionY", 0x6f1d_ae70, "(Hcamerasetup;)R", CameraFogGroup::Camera),
    spec("CameraSetupGetField", 0x6f1d_ae90, "(Hcamerasetup;Hcamerafield;)R", CameraFogGroup::Camera),
    spec("CameraSetupSetDestPosition", 0x6f1d_aed0, "(Hcamerasetup;RRR)V", CameraFogGroup::Camera),
    spec("CameraSetupSetField", 0x6f1d_af20, "(Hcamerasetup;Hcamerafield;RR)V", CameraFogGroup::Camera),
    spec("CreateCameraSetup", 0x6f1d_d9c0, "()Hcamerasetup;", CameraFogGroup::Camera),
    spec("GetCameraEyePositionLoc", 0x6f1e_18e0, "()Hlocation;", CameraFogGroup::Camera),
    spec("GetCameraEyePositionX", 0x6f1e_1930, "()R", CameraFogGroup::Camera),
    spec("GetCameraEyePositionY", 0x6f1e_1970, "()R", CameraFogGroup::Camera),
    spec("GetCameraEyePositionZ", 0x6f1e_19b0, "()R", CameraFogGroup::Camera),
    spec("GetCameraField", 0x6f1e_19f0, "(Hcamerafield;)R", CameraFogGroup::Camera),
    spec("GetCameraTargetPositionLoc", 0x6f1e_1a90, "()Hlocation;", CameraFogGroup::Camera),
    spec("GetCameraTargetPositionX", 0x6f1e_1ae0, "()R", CameraFogGroup::Camera),
    spec("GetCameraTargetPositionY", 0x6f1e_1b20, "()R", CameraFogGroup::Camera),
    spec("GetCameraTargetPositionZ", 0x6f1e_1b60, "()R", CameraFogGroup::Camera),
    spec("PanCameraTo", 0x6f1f_1950, "(RR)V", CameraFogGroup::Camera),
    spec("PanCameraToTimed", 0x6f1f_19a0, "(RRR)V", CameraFogGroup::Camera),
    spec("PanCameraToTimedWithZ", 0x6f1f_1a00, "(RRRR)V", CameraFogGroup::Camera),
    spec("PanCameraToWithZ", 0x6f1f_1a60, "(RRR)V", CameraFogGroup::Camera),
    spec("ResetToGameCamera", 0x6f1f_3110, "(R)V", CameraFogGroup::Camera),
    spec("SetCameraField", 0x6f1f_4170, "(Hcamerafield;RR)V", CameraFogGroup::Camera),
    spec("SetCameraOrientController", 0x6f1f_41b0, "(Hunit;RR)V", CameraFogGroup::Camera),
    spec("SetCameraRotateMode", 0x6f1f_4290, "(RRRR)V", CameraFogGroup::Camera),
    spec("SetCameraTargetController", 0x6f1f_42f0, "(Hunit;RRB)V", CameraFogGroup::Camera),
    spec("SetCinematicCamera", 0x6f1f_4820, "(S)V", CameraFogGroup::Camera),
    spec("StopCamera", 0x6f1f_81d0, "()V", CameraFogGroup::Camera),
    spec("CreateFogModifierRadius", 0x6f1d_dcf0, "(Hplayer;Hfogstate;RRRBB)Hfogmodifier;", CameraFogGroup::Fog),
    spec("CreateFogModifierRadiusLoc", 0x6f1d_ddd0, "(Hplayer;Hfogstate;Hlocation;RBB)Hfogmodifier;", CameraFogGroup::Fog),
    spec("CreateFogModifierRect", 0x6f1d_deb0, "(Hplayer;Hfogstate;Hrect;BB)Hfogmodifier;", CameraFogGroup::Fog),
    spec("DestroyFogModifier", 0x6f1d_f600, "(Hfogmodifier;)V", CameraFogGroup::Fog),
    spec("EnableWorldFogBoundary", 0x6f1e_00a0, "(B)V", CameraFogGroup::Fog),
    spec("FogEnable", 0x6f1e_0b70, "(B)V", CameraFogGroup::Fog),
    spec("FogMaskEnable", 0x6f1e_0ba0, "(B)V", CameraFogGroup::Fog),
    spec("FogModifierStart", 0x6f1e_0bc0, "(Hfogmodifier;)V", CameraFogGroup::Fog),
    spec("FogModifierStop", 0x6f1e_0be0, "(Hfogmodifier;)V", CameraFogGroup::Fog),
    spec("GetCustomCampaignButtonVisible", 0x6f1e_1ea0, "(I)B", CameraFogGroup::Fog),
    spec("IsFoggedToPlayer", 0x6f1e_7a10, "(RRHplayer;)B", CameraFogGroup::Fog),
    spec("IsLocationFoggedToPlayer", 0x6f1e_7d20, "(Hlocation;Hplayer;)B", CameraFogGroup::Fog),
    spec("IsLocationVisibleToPlayer", 0x6f1e_7de0, "(Hlocation;Hplayer;)B", CameraFogGroup::Fog),
    spec("IsUnitFogged", 0x6f1e_8640, "(Hunit;Hplayer;)B", CameraFogGroup::Fog),
    spec("IsUnitVisible", 0x6f1e_8e80, "(Hunit;Hplayer;)B", CameraFogGroup::Fog),
    spec("IsVisibleToPlayer", 0x6f1e_8f50, "(RRHplayer;)B", CameraFogGroup::Fog),
    spec("ResetTerrainFog", 0x6f1f_30f0, "()V", CameraFogGroup::Fog),
    spec("SetCustomCampaignButtonVisible", 0x6f1f_4920, "(IB)V", CameraFogGroup::Fog),
    spec("SetFogStateRadius", 0x6f1f_54d0, "(Hplayer;Hfogstate;RRRB)V", CameraFogGroup::Fog),
    spec("SetFogStateRadiusLoc", 0x6f1f_5530, "(Hplayer;Hfogstate;Hlocation;RB)V", CameraFogGroup::Fog),
    spec("SetFogStateRect", 0x6f1f_55a0, "(Hplayer;Hfogstate;Hrect;B)V", CameraFogGroup::Fog),
    spec("SetTerrainFog", 0x6f1f_6ba0, "(RRRRR)V", CameraFogGroup::Fog),
    spec("SetTerrainFogEx", 0x6f1f_6bb0, "(IRRRRRR)V", CameraFogGroup::Fog),
    spec("SetUnitFog", 0x6f1f_7680, "(RRRRR)V", CameraFogGroup::Fog),
];

/// 镜头与迷雾域聚合根（挂在 `TickExecCore` 上）。
#[derive(Debug, Clone)]
pub struct CameraFogState {
    pub camera: CameraState,
    pub camera_setups: BTreeMap<i32, CameraSetup>,
    next_camera_setup_handle: i32,
    pub fog_map: FogOfWarGrid,
    pub fog_modifiers: BTreeMap<i32, FogModifier>,
    next_fog_modifier_handle: i32,
    /// 创建/重建期间 `FUN_6f234420` 施加日志（`(modifier_handle, mask_arg)`）。
    pub modifier_apply_log: Vec<(i32, u16)>,
    pub terrain_fog: TerrainFogState,
    /// `EnableWorldFogBoundary`（世界边界雾标志 `+0x21e0`）。
    pub world_fog_boundary: bool,
    /// 战役按钮可见性表（`Get/SetCustomCampaignButtonVisible`，未决③）。
    pub has_campaign_context: bool,
    pub campaign_buttons: BTreeMap<i32, bool>,
}

impl Default for CameraFogState {
    fn default() -> Self {
        Self::new()
    }
}

impl CameraFogState {
    pub fn new() -> Self {
        Self {
            camera: CameraState::new(),
            camera_setups: BTreeMap::new(),
            next_camera_setup_handle: CAMERA_SETUP_HANDLE_BASE + 1,
            fog_map: FogOfWarGrid::new_default(),
            fog_modifiers: BTreeMap::new(),
            next_fog_modifier_handle: FOG_MODIFIER_HANDLE_BASE + 1,
            modifier_apply_log: Vec::new(),
            terrain_fog: TerrainFogState::default(),
            world_fog_boundary: true,
            has_campaign_context: false,
            campaign_buttons: BTreeMap::new(),
        }
    }

    /// `CreateCameraSetup`（`+cst` 句柄分配与默认值初始化）。
    pub fn create_camera_setup(&mut self) -> i32 {
        let handle = self.next_camera_setup_handle;
        self.next_camera_setup_handle += 1;
        self.camera_setups.insert(handle, CameraSetup::new());
        handle
    }

    pub fn camera_setup(&self, handle: i32) -> Option<&CameraSetup> {
        (handle != 0)
            .then(|| self.camera_setups.get(&handle))
            .flatten()
    }

    pub fn camera_setup_mut(&mut self, handle: i32) -> Option<&mut CameraSetup> {
        (handle != 0)
            .then(|| self.camera_setups.get_mut(&handle))
            .flatten()
    }

    /// 分配并登记一个 `+fgm` 修饰器（创建时 `ACTIVE=0`，立即 apply 一次到 `fog_map`，B5.1）。
    pub fn insert_fog_modifier(&mut self, mut modifier: FogModifier) -> i32 {
        let handle = self.next_fog_modifier_handle;
        self.next_fog_modifier_handle += 1;
        modifier.handle = handle;
        modifier.apply_to_grid(&mut self.fog_map);
        self.modifier_apply_log.push((handle, 0xffff));
        self.fog_modifiers.insert(handle, modifier);
        handle
    }

    /// `+fgm` 解析门（`FUN_6f1cf610`：null 或已登记销毁均返回 `None`）。
    pub fn fog_modifier(&self, handle: i32) -> Option<&FogModifier> {
        (handle != 0)
            .then(|| self.fog_modifiers.get(&handle))
            .flatten()
            .filter(|m| !m.destroy_requested)
    }

    pub fn fog_modifier_mut(&mut self, handle: i32) -> Option<&mut FogModifier> {
        (handle != 0)
            .then(|| self.fog_modifiers.get_mut(&handle))
            .flatten()
            .filter(|m| !m.destroy_requested)
    }

    /// 每帧两轮应用活跃修饰器（`after_units == false` 单位前 / `true` 单位后，`FUN_6f233e90`）。
    pub fn apply_active_modifiers_pass(&mut self, after_units: bool) {
        let handles: Vec<i32> = self
            .fog_modifiers
            .iter()
            .filter(|(_, m)| {
                !m.destroy_requested && m.is_active() && m.is_after_units() == after_units
            })
            .map(|(&h, _)| h)
            .collect();
        for h in handles {
            if let Some(m) = self.fog_modifiers.get(&h).cloned() {
                m.apply_to_grid(&mut self.fog_map);
                self.modifier_apply_log.push((h, m.player_mask));
            }
        }
    }

    pub fn get_custom_campaign_button_visible(&self, index: i32) -> bool {
        if !self.has_campaign_context {
            return false;
        }
        self.campaign_buttons.get(&index).copied().unwrap_or(false)
    }

    pub fn set_custom_campaign_button_visible(&mut self, index: i32, visible: bool) {
        if !self.has_campaign_context {
            return;
        }
        self.campaign_buttons.insert(index, visible);
    }
}
