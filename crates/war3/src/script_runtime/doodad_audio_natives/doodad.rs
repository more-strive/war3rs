//! 可破坏物/装饰物/可追踪物 native 分派 match（E-0324 D1–D3；2026-12-11 自 `doodad_audio_natives.rs` 外移，
//! 单 match 整段随迁、函数体零改动）。

use super::*;

/// D1/D2：可破坏物＋装饰物＋可跟踪物（33 名）。
pub(super) fn dispatch_doodad(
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
