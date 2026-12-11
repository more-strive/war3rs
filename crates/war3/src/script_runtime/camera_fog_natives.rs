//! 镜头 Camera（37 名）＋ 战争迷雾/可见性 Fog/Visibility（24 名）＝ 61 native JASS 分发桥
//! （E-0323 契约 C1–C5；2026-12-03 C2-W 纯消费写码窗）。
//!
//! 既有 9+5 臂保留在 `tick_exec.rs` 原位不遮蔽；本模块接管全部 61 个缺口，使「镜头」46/46、
//! 「战争迷雾/可见性」29/29 双双清零，同时与 `map_host.fog_{enabled,mask_enabled}` 及 E-0319
//! `CoreLiveness`（`+cst` / `+fgm` 句柄存活门）保持单一真相。

use crate::jass::slot_kind;
use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::tick_exec::{TickExecCore, PLAYER_HANDLE_BASE};
use crate::world_runtime::camera_fog::FogModifier;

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
    match args.get(idx) {
        None => Ok(String::new()),
        Some(s) if s.kind == slot_kind::STRING => core
            .literal_text(s.value)
            .map(str::to_string)
            .or_else(|| core.strings.get(s.value).map(str::to_string))
            .ok_or_else(|| unsupported(name, STR_UNREACHABLE)),
        Some(_) => Ok(String::new()),
    }
}

fn fog_player_slot(handle: i32) -> Option<i32> {
    let slot = handle.checked_sub(PLAYER_HANDLE_BASE)?;
    (0..16).contains(&slot).then_some(slot)
}

fn unit_exists(core: &TickExecCore, unit: i32) -> bool {
    unit != 0 && core.units.contains_key(&unit)
}

/// 镜头 37 ＋ 迷雾/可见性 24 ＝ 61 native 总分派入口。
pub fn try_call_camera_fog(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    if let Some(res) = dispatch_camera(core, name, args) {
        return Some(res);
    }
    dispatch_fog(core, name, args)
}

fn dispatch_camera(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    let slot = match name {
        "SetCameraField" => {
            core.camera_fog.camera.set_field(
                int_arg(args, 0) as u32,
                real_arg(args, 1),
                real_arg(args, 2),
                true,
            );
            null_slot()
        }
        "AdjustCameraField" => {
            core.camera_fog.camera.adjust_field(
                int_arg(args, 0) as u32,
                real_arg(args, 1),
                real_arg(args, 2),
                true,
            );
            null_slot()
        }
        "GetCameraField" => real_slot(core.camera_fog.camera.get_field(int_arg(args, 0) as u32)),
        "CameraSetSmoothingFactor" => {
            core.camera_fog
                .camera
                .set_smoothing_factor(real_arg(args, 0));
            null_slot()
        }
        "CameraSetSourceNoise" => {
            core.camera_fog
                .camera
                .set_source_noise(real_arg(args, 0), real_arg(args, 1), false);
            null_slot()
        }
        "CameraSetSourceNoiseEx" => {
            core.camera_fog.camera.set_source_noise(
                real_arg(args, 0),
                real_arg(args, 1),
                bool_arg(args, 2),
            );
            null_slot()
        }
        "CameraSetTargetNoise" => {
            core.camera_fog
                .camera
                .set_target_noise(real_arg(args, 0), real_arg(args, 1), false);
            null_slot()
        }
        "CameraSetTargetNoiseEx" => {
            core.camera_fog.camera.set_target_noise(
                real_arg(args, 0),
                real_arg(args, 1),
                bool_arg(args, 2),
            );
            null_slot()
        }
        "PanCameraTo" => {
            core.camera_fog
                .camera
                .pan_to(real_arg(args, 0), real_arg(args, 1), None);
            null_slot()
        }
        "PanCameraToWithZ" => {
            core.camera_fog.camera.pan_to(
                real_arg(args, 0),
                real_arg(args, 1),
                Some(real_arg(args, 2)),
            );
            null_slot()
        }
        "PanCameraToTimed" => {
            core.camera_fog.camera.pan_to_timed(
                real_arg(args, 0),
                real_arg(args, 1),
                real_arg(args, 2),
                None,
            );
            null_slot()
        }
        "PanCameraToTimedWithZ" => {
            core.camera_fog.camera.pan_to_timed(
                real_arg(args, 0),
                real_arg(args, 1),
                real_arg(args, 3),
                Some(real_arg(args, 2)),
            );
            null_slot()
        }
        "StopCamera" => {
            core.camera_fog.camera.stop_camera();
            null_slot()
        }
        "ResetToGameCamera" => {
            core.camera_fog
                .camera
                .reset_to_game_camera(real_arg(args, 0));
            null_slot()
        }
        "SetCameraTargetController" => {
            let u = int_arg(args, 0);
            // A6.4：null / 无效单位静默早退，不清除旧锁定！
            if unit_exists(core, u) {
                core.camera_fog.camera.set_controller(
                    u,
                    real_arg(args, 1),
                    real_arg(args, 2),
                    bool_arg(args, 3),
                );
            }
            null_slot()
        }
        "SetCameraOrientController" => {
            let u = int_arg(args, 0);
            if unit_exists(core, u) {
                core.camera_fog.camera.set_controller(
                    u,
                    real_arg(args, 1),
                    real_arg(args, 2),
                    true,
                );
            }
            null_slot()
        }
        "SetCameraRotateMode" => {
            core.camera_fog.camera.set_rotate_mode(
                real_arg(args, 0),
                real_arg(args, 1),
                real_arg(args, 2),
                real_arg(args, 3),
            );
            null_slot()
        }
        "SetCinematicCamera" => {
            let model = match text_arg(core, name, args, 0) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            core.camera_fog.camera.set_cinematic_camera(model);
            null_slot()
        }
        "GetCameraEyePositionX" => real_slot(core.camera_fog.camera.eye_position()[0]),
        "GetCameraEyePositionY" => real_slot(core.camera_fog.camera.eye_position()[1]),
        "GetCameraEyePositionZ" => real_slot(core.camera_fog.camera.eye_position()[2]),
        "GetCameraEyePositionLoc" => {
            let eye = core.camera_fog.camera.eye_position();
            handle_slot(core.create_location(eye[0], eye[1]))
        }
        "GetCameraTargetPositionX" => real_slot(core.camera_fog.camera.target_position()[0]),
        "GetCameraTargetPositionY" => real_slot(core.camera_fog.camera.target_position()[1]),
        "GetCameraTargetPositionZ" => real_slot(core.camera_fog.camera.target_position()[2]),
        "GetCameraTargetPositionLoc" => {
            let tgt = core.camera_fog.camera.target_position();
            handle_slot(core.create_location(tgt[0], tgt[1]))
        }
        // ===== CCameraSetup (+cst) 11 名 =====
        "CreateCameraSetup" => handle_slot(core.camera_fog.create_camera_setup()),
        "CameraSetupSetField" => {
            let h = int_arg(args, 0);
            if let Some(cs) = core.camera_fog.camera_setup_mut(h) {
                cs.set_field(
                    int_arg(args, 1) as u32,
                    real_arg(args, 2),
                    real_arg(args, 3),
                );
            }
            null_slot()
        }
        "CameraSetupGetField" => {
            let h = int_arg(args, 0);
            let v = core
                .camera_fog
                .camera_setup(h)
                .map_or(0.0, |cs| cs.get_field(int_arg(args, 1) as u32));
            real_slot(v)
        }
        "CameraSetupSetDestPosition" => {
            let h = int_arg(args, 0);
            if let Some(cs) = core.camera_fog.camera_setup_mut(h) {
                cs.set_dest_position(real_arg(args, 1), real_arg(args, 2), real_arg(args, 3));
            }
            null_slot()
        }
        "CameraSetupGetDestPositionX" => {
            let h = int_arg(args, 0);
            let v = core
                .camera_fog
                .camera_setup(h)
                .map_or(0.0, |cs| cs.dest_pos[0]);
            real_slot(v)
        }
        "CameraSetupGetDestPositionY" => {
            let h = int_arg(args, 0);
            let v = core
                .camera_fog
                .camera_setup(h)
                .map_or(0.0, |cs| cs.dest_pos[1]);
            real_slot(v)
        }
        "CameraSetupGetDestPositionLoc" => {
            let h = int_arg(args, 0);
            let loc = match core.camera_fog.camera_setup(h).map(|cs| cs.dest_pos) {
                Some([x, y, _]) => core.create_location(x, y),
                None => 0,
            };
            handle_slot(loc)
        }
        "CameraSetupApply" => {
            let h = int_arg(args, 0);
            if let Some(cs) = core.camera_fog.camera_setup(h).cloned() {
                cs.apply(
                    &mut core.camera_fog.camera,
                    bool_arg(args, 1),
                    bool_arg(args, 2),
                );
            }
            null_slot()
        }
        "CameraSetupApplyForceDuration" => {
            let h = int_arg(args, 0);
            if let Some(cs) = core.camera_fog.camera_setup(h).cloned() {
                cs.apply_force_duration(
                    &mut core.camera_fog.camera,
                    bool_arg(args, 1),
                    real_arg(args, 2),
                );
            }
            null_slot()
        }
        "CameraSetupApplyWithZ" => {
            let h = int_arg(args, 0);
            if let Some(cs) = core.camera_fog.camera_setup(h).cloned() {
                cs.apply_with_z(&mut core.camera_fog.camera, real_arg(args, 1));
            }
            null_slot()
        }
        "CameraSetupApplyForceDurationWithZ" => {
            let h = int_arg(args, 0);
            if let Some(cs) = core.camera_fog.camera_setup(h).cloned() {
                cs.apply_force_duration_with_z(
                    &mut core.camera_fog.camera,
                    real_arg(args, 1),
                    real_arg(args, 2),
                );
            }
            null_slot()
        }
        _ => return None,
    };
    Some(Ok(slot))
}

fn dispatch_fog(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    let slot = match name {
        // ===== CFogOfWarMap 开关与写核 =====
        "FogEnable" => {
            let flag = bool_arg(args, 0);
            core.camera_fog.fog_map.set_fog_enable(flag);
            core.map_host_mut().fog_enabled = Some(i32::from(flag));
            null_slot()
        }
        "FogMaskEnable" => {
            let flag = bool_arg(args, 0);
            core.camera_fog.fog_map.set_fog_mask_enable(flag);
            core.map_host_mut().fog_mask_enabled = Some(i32::from(flag));
            null_slot()
        }
        "SetFogStateRect" => {
            if let (Some(slot), Some(rect)) = (
                fog_player_slot(int_arg(args, 0)),
                core.rects().get(&int_arg(args, 2)).copied(),
            ) {
                let state = int_arg(args, 1) as u32;
                let shared = bool_arg(args, 3);
                let pmask = core.camera_fog.fog_map.player_vision_mask(slot, shared);
                core.camera_fog.fog_map.set_fog_state_world_rect(
                    state, pmask, rect.min_x, rect.min_y, rect.max_x, rect.max_y,
                );
            }
            null_slot()
        }
        "SetFogStateRadius" => {
            if let Some(slot) = fog_player_slot(int_arg(args, 0)) {
                let state = int_arg(args, 1) as u32;
                let shared = bool_arg(args, 5);
                let pmask = core.camera_fog.fog_map.player_vision_mask(slot, shared);
                core.camera_fog.fog_map.set_fog_state_radius(
                    state,
                    pmask,
                    real_arg(args, 2),
                    real_arg(args, 3),
                    real_arg(args, 4),
                );
            }
            null_slot()
        }
        "SetFogStateRadiusLoc" => {
            if let (Some(slot), Some(loc)) = (
                fog_player_slot(int_arg(args, 0)),
                core.locations.get(&int_arg(args, 2)).copied(),
            ) {
                let state = int_arg(args, 1) as u32;
                let shared = bool_arg(args, 4);
                let pmask = core.camera_fog.fog_map.player_vision_mask(slot, shared);
                core.camera_fog.fog_map.set_fog_state_radius(
                    state,
                    pmask,
                    loc.x,
                    loc.y,
                    real_arg(args, 3),
                );
            }
            null_slot()
        }
        // ===== 迷雾与可见性查询 =====
        "IsVisibleToPlayer" => {
            let v = fog_player_slot(int_arg(args, 2)).is_some_and(|slot| {
                core.camera_fog.fog_map.is_visible_to_player(
                    real_arg(args, 0),
                    real_arg(args, 1),
                    slot,
                )
            });
            bool_slot(v)
        }
        "IsFoggedToPlayer" => {
            let v = fog_player_slot(int_arg(args, 2)).is_some_and(|slot| {
                core.camera_fog.fog_map.is_fogged_to_player(
                    real_arg(args, 0),
                    real_arg(args, 1),
                    slot,
                )
            });
            bool_slot(v)
        }
        "IsLocationVisibleToPlayer" => {
            let v = match (
                core.locations.get(&int_arg(args, 0)).copied(),
                fog_player_slot(int_arg(args, 1)),
            ) {
                (Some(loc), Some(slot)) => core
                    .camera_fog
                    .fog_map
                    .is_visible_to_player(loc.x, loc.y, slot),
                _ => false,
            };
            bool_slot(v)
        }
        "IsLocationFoggedToPlayer" => {
            let v = match (
                core.locations.get(&int_arg(args, 0)).copied(),
                fog_player_slot(int_arg(args, 1)),
            ) {
                (Some(loc), Some(slot)) => core
                    .camera_fog
                    .fog_map
                    .is_fogged_to_player(loc.x, loc.y, slot),
                _ => false,
            };
            bool_slot(v)
        }
        "IsUnitFogged" => {
            let u = int_arg(args, 0);
            let v = match (core.unit_position(u), fog_player_slot(int_arg(args, 1))) {
                (Some([ux, uy]), Some(slot)) => {
                    core.camera_fog.fog_map.is_fogged_to_player(ux, uy, slot)
                }
                _ => false,
            };
            bool_slot(v)
        }
        "IsUnitVisible" => {
            let u = int_arg(args, 0);
            let v = match (core.unit_position(u), fog_player_slot(int_arg(args, 1))) {
                (Some([ux, uy]), Some(slot)) => {
                    core.camera_fog.fog_map.is_visible_to_player(ux, uy, slot)
                }
                _ => false,
            };
            bool_slot(v)
        }
        // ===== CFogModifier (+fgm) 6 名 =====
        "CreateFogModifierRect" => {
            let h = match (
                fog_player_slot(int_arg(args, 0)),
                core.rects().get(&int_arg(args, 2)).copied(),
            ) {
                (Some(slot), Some(rect)) => {
                    let modifier = FogModifier::new_rect(
                        slot,
                        int_arg(args, 1) as u32,
                        [rect.min_y, rect.min_x, rect.max_y, rect.max_x],
                        bool_arg(args, 3),
                        bool_arg(args, 4),
                    );
                    core.camera_fog.insert_fog_modifier(modifier)
                }
                _ => 0,
            };
            handle_slot(h)
        }
        "CreateFogModifierRadius" => {
            let h = match fog_player_slot(int_arg(args, 0)) {
                Some(slot) => {
                    let modifier = FogModifier::new_radius(
                        slot,
                        int_arg(args, 1) as u32,
                        real_arg(args, 2),
                        real_arg(args, 3),
                        real_arg(args, 4),
                        bool_arg(args, 5),
                        bool_arg(args, 6),
                    );
                    core.camera_fog.insert_fog_modifier(modifier)
                }
                None => 0,
            };
            handle_slot(h)
        }
        "CreateFogModifierRadiusLoc" => {
            let loc_h = int_arg(args, 2);
            let h = match (
                fog_player_slot(int_arg(args, 0)),
                core.locations.get(&loc_h).copied(),
            ) {
                (Some(slot), Some(loc)) => {
                    let modifier = FogModifier::new_radius_loc(
                        slot,
                        int_arg(args, 1) as u32,
                        loc_h,
                        loc.x,
                        loc.y,
                        real_arg(args, 3),
                        bool_arg(args, 4),
                        bool_arg(args, 5),
                    );
                    core.camera_fog.insert_fog_modifier(modifier)
                }
                _ => 0,
            };
            handle_slot(h)
        }
        "DestroyFogModifier" => {
            if let Some(m) = core.camera_fog.fog_modifier_mut(int_arg(args, 0)) {
                m.destroy();
            }
            null_slot()
        }
        "FogModifierStart" => {
            if let Some(m) = core.camera_fog.fog_modifier_mut(int_arg(args, 0)) {
                m.start();
            }
            null_slot()
        }
        "FogModifierStop" => {
            if let Some(m) = core.camera_fog.fog_modifier_mut(int_arg(args, 0)) {
                m.stop();
            }
            null_slot()
        }
        // ===== 场景雾与杂项（C5） =====
        "SetTerrainFog" | "SetUnitFog" => {
            // E-0323 ③：原版均为 1 字节 `0xc3` ret 空桩，零副作用。
            null_slot()
        }
        "SetTerrainFogEx" => {
            core.camera_fog.terrain_fog.set_ex(
                int_arg(args, 0),
                real_arg(args, 1),
                real_arg(args, 2),
                real_arg(args, 3),
                real_arg(args, 4),
                real_arg(args, 5),
                real_arg(args, 6),
            );
            null_slot()
        }
        "ResetTerrainFog" => {
            core.camera_fog.terrain_fog.reset();
            null_slot()
        }
        "EnableWorldFogBoundary" => {
            core.camera_fog.world_fog_boundary = bool_arg(args, 0);
            null_slot()
        }
        "GetCustomCampaignButtonVisible" => bool_slot(
            core.camera_fog
                .get_custom_campaign_button_visible(int_arg(args, 0)),
        ),
        "SetCustomCampaignButtonVisible" => {
            core.camera_fog
                .set_custom_campaign_button_visible(int_arg(args, 0), bool_arg(args, 1));
            null_slot()
        }
        _ => return None,
    };
    Some(Ok(slot))
}
