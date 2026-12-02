//! E-0323 C3：`CCameraSetup`（`+cst` 8 字段原始度数、9 时长槽与 `CameraSetupApply` ROLL 怪癖）。

use super::camera::CameraState;

/// `CCameraSetup` 8 字段初值（原始度数，field `0..=7`；A5.1）。
pub const CAMERA_SETUP_DEFAULT_FIELDS: [f32; 8] = [
    1650.0, // 0 TARGET_DISTANCE
    5000.0, // 1 FARZ
    304.0,  // 2 ANGLE_OF_ATTACK (deg)
    70.0,   // 3 FIELD_OF_VIEW (deg)
    0.0,    // 4 ROLL (deg)
    90.0,   // 5 ROTATION (deg)
    0.0,    // 6 ZOFFSET
    100.0,  // 7 NEARZ (internal)
];

/// `FUN_6f209f40`（`CameraSetupApply*`）遍历 8 个字段的精确顺序。
pub const CAMERA_SETUP_APPLY_ORDER: [u32; 8] = [0, 1, 7, 3, 5, 2, 4, 6];

/// `CCameraSetup` 对象（4CC `'+cst'`，虚表 `0x6f97020c`）。
#[derive(Debug, Clone, PartialEq)]
pub struct CameraSetup {
    /// 8 个字段原始值（角度字段存原始度数；field 0..=7）。
    pub fields: [f32; 8],
    /// 8 个字段对应时长槽（`+0xb0/+0xc0/+0xd0/+0xe0/+0xf0/+0x100/+0x110/+0x120`）。
    pub field_durations: [f32; 8],
    /// 目标位置 `(x, y, 0.0)`（`+0xa4/+0xa8/+0xac`）。
    pub dest_pos: [f32; 3],
    /// 目标位置时长槽（`+0x130`）。
    pub dest_duration: f32,
}

impl Default for CameraSetup {
    fn default() -> Self {
        Self::new()
    }
}

impl CameraSetup {
    pub fn new() -> Self {
        Self {
            fields: CAMERA_SETUP_DEFAULT_FIELDS,
            field_durations: [0.0; 8],
            dest_pos: [0.0; 3],
            dest_duration: 0.0,
        }
    }

    /// `CameraSetupGetField`（`0x6f1dae90`，A5.1 / A5.2）：返回原始度数；越界返 `0.0f`。
    pub fn get_field(&self, field: u32) -> f32 {
        self.fields.get(field as usize).copied().unwrap_or(0.0)
    }

    /// `CameraSetupSetField`（`0x6f1daf20`，A5.2 / A5.3）：写原始值与对应时长槽。
    pub fn set_field(&mut self, field: u32, value: f32, duration: f32) {
        if let Some(slot) = self.fields.get_mut(field as usize) {
            *slot = value;
            self.field_durations[field as usize] = duration;
        }
    }

    /// `CameraSetupSetDestPosition`（`0x6f1daed0`，A5.7）。
    pub fn set_dest_position(&mut self, x: f32, y: f32, duration: f32) {
        self.dest_pos = [x, y, 0.0];
        self.dest_duration = duration;
    }

    /// `CameraSetupApply`（`0x6f1dad30`，`force_duration = None`；A5.4 原版怪癖）：
    /// - 应用 field 4（ROLL）时，时长槽**按原版 `0x6f20a26a` 误读 `[esi+0xe0]`（field 3 FOV 时长槽）**
    ///   而非 `[esi+0x110]`（field 4 ROLL 时长槽）！
    /// - `do_pan` 为真时，若 `pan_timed` 走 `pan_to_timed(dest_dur)`，否则 `pan_to`。
    pub fn apply(&self, cam: &mut CameraState, do_pan: bool, pan_timed: bool) {
        for fid in CAMERA_SETUP_APPLY_ORDER {
            let val = self.fields[fid as usize];
            // K-3 原版怪癖（A5.4）：field 4 (ROLL) 读 FOV (field 3) 时长槽 +0xe0！
            let dur = if fid == 4 {
                self.field_durations[3]
            } else {
                self.field_durations[fid as usize]
            };
            cam.set_field(fid, val, dur, true);
        }
        if do_pan {
            if pan_timed {
                cam.pan_to_timed(self.dest_pos[0], self.dest_pos[1], self.dest_duration, None);
            } else {
                cam.pan_to(self.dest_pos[0], self.dest_pos[1], None);
            }
        }
    }

    /// `CameraSetupApplyForceDuration`（`0x6f1dad60`，A5.5）：强制全部 8 字段用 `force_dur`。
    pub fn apply_force_duration(&self, cam: &mut CameraState, do_pan: bool, force_dur: f32) {
        for fid in CAMERA_SETUP_APPLY_ORDER {
            let val = self.fields[fid as usize];
            cam.set_field(fid, val, force_dur, true);
        }
        if do_pan {
            cam.pan_to_timed(self.dest_pos[0], self.dest_pos[1], force_dur, None);
        }
    }

    /// `CameraSetupApplyWithZ`（`0x6f1dadc0`，A5.6）：8 字段走非强制时长（含 ROLL 怪癖），
    /// 并 `pan_to_timed(dest_x, dest_y, dest_duration, Some(z_dest_offset))`。
    pub fn apply_with_z(&self, cam: &mut CameraState, z_dest_offset: f32) {
        for fid in CAMERA_SETUP_APPLY_ORDER {
            let val = self.fields[fid as usize];
            let dur = if fid == 4 {
                self.field_durations[3]
            } else {
                self.field_durations[fid as usize]
            };
            cam.set_field(fid, val, dur, true);
        }
        cam.pan_to_timed(
            self.dest_pos[0],
            self.dest_pos[1],
            self.dest_duration,
            Some(z_dest_offset),
        );
    }

    /// `CameraSetupApplyForceDurationWithZ`（`0x6f1dad90`）：8 字段与 pan 均强制用 `force_dur` 并带 `z_dest_offset`。
    pub fn apply_force_duration_with_z(
        &self,
        cam: &mut CameraState,
        z_dest_offset: f32,
        force_dur: f32,
    ) {
        for fid in CAMERA_SETUP_APPLY_ORDER {
            let val = self.fields[fid as usize];
            cam.set_field(fid, val, force_dur, true);
        }
        cam.pan_to_timed(
            self.dest_pos[0],
            self.dest_pos[1],
            force_dur,
            Some(z_dest_offset),
        );
    }
}
