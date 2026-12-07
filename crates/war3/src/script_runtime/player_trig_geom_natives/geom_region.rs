//! E-0327 组/点/矩形/区域族（23 名）分派体与枯萎通行位写入体。

use super::*;

pub(super) fn dispatch_geom_region(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    let slot = match name {
        "FirstOfGroup" => {
            let g = int_arg(args, 0);
            let first = core
                .groups
                .get(&g)
                .and_then(|r| r.members.first().copied())
                .unwrap_or(0);
            handle_slot(first)
        }
        "GroupClear" => {
            if let Some(rec) = core.groups.get_mut(&int_arg(args, 0)) {
                rec.members.clear();
            }
            null_slot()
        }
        "MoveLocation" => {
            if let Some(loc) = core.locations.get_mut(&int_arg(args, 0)) {
                loc.x = real_arg(args, 1);
                loc.y = real_arg(args, 2);
            }
            null_slot()
        }
        "DefineStartLocationLoc" => {
            let idx = int_arg(args, 0);
            if let Some(loc) = core.locations.get(&int_arg(args, 1)).copied() {
                core.map_host.start_locations.insert(
                    idx,
                    StartLocationRecord {
                        x: loc.x,
                        y: loc.y,
                        defined: true,
                        ..StartLocationRecord::default()
                    },
                );
            }
            null_slot()
        }
        "GetLocationZ" => {
            let z = match core.locations.get(&int_arg(args, 0)).copied() {
                Some(loc) => core.player_trig_geom.geom.query_location_z(loc.x, loc.y),
                None => 0.0,
            };
            real_slot(z)
        }
        "GetRectCenterX" => {
            let v = core
                .rects
                .get(&int_arg(args, 0))
                .copied()
                .map_or(0.0, rect_center_x);
            real_slot(v)
        }
        "GetRectCenterY" => {
            let v = core
                .rects
                .get(&int_arg(args, 0))
                .copied()
                .map_or(0.0, rect_center_y);
            real_slot(v)
        }
        "MoveRectTo" => {
            let rh = int_arg(args, 0);
            if let Some(cur) = core.rects.get(&rh).copied() {
                let moved = move_rect_to(cur, real_arg(args, 1), real_arg(args, 2));
                core.rects.insert(rh, moved);
            }
            null_slot()
        }
        "MoveRectToLoc" => {
            let rh = int_arg(args, 0);
            if let (Some(cur), Some(loc)) = (
                core.rects.get(&rh).copied(),
                core.locations.get(&int_arg(args, 1)).copied(),
            ) {
                let moved = move_rect_to(cur, loc.x, loc.y);
                core.rects.insert(rh, moved);
            }
            null_slot()
        }
        "SetRect" => {
            let rh = int_arg(args, 0);
            if let Some(cur) = core.rects.get(&rh).copied() {
                let dom = core.terrain_widget.terrain.domain();
                let updated = clamp_and_fold_rect(
                    &dom,
                    real_arg(args, 1),
                    real_arg(args, 2),
                    real_arg(args, 3),
                    real_arg(args, 4),
                );
                // 引擎核整记录替换不触代理桶（E-0292 R137）——请求旗从旧记录保留。
                core.rects.insert(
                    rh,
                    RectRecord {
                        destroy_requested: cur.destroy_requested,
                        ..updated
                    },
                );
            }
            null_slot()
        }
        "SetRectFromLoc" => {
            let rh = int_arg(args, 0);
            if let Some(cur) = core.rects.get(&rh).copied() {
                if let (Some(l1), Some(l2)) = (
                    core.locations.get(&int_arg(args, 1)).copied(),
                    core.locations.get(&int_arg(args, 2)).copied(),
                ) {
                    let dom = core.terrain_widget.terrain.domain();
                    let updated = clamp_and_fold_rect(&dom, l1.x, l1.y, l2.x, l2.y);
                    // 请求旗保留（同 SetRect——E-0292 R137）。
                    core.rects.insert(
                        rh,
                        RectRecord {
                            destroy_requested: cur.destroy_requested,
                            ..updated
                        },
                    );
                }
            }
            null_slot()
        }
        "RectFromLoc" => {
            let h = match (
                core.locations.get(&int_arg(args, 0)).copied(),
                core.locations.get(&int_arg(args, 1)).copied(),
            ) {
                (Some(l1), Some(l2)) => {
                    let dom = core.terrain_widget.terrain.domain();
                    let rec = clamp_and_fold_rect(&dom, l1.x, l1.y, l2.x, l2.y);
                    core.alloc_rect_crate(rec)
                }
                _ => 0,
            };
            handle_slot(h)
        }
        "CreateRegion" => handle_slot(core.player_trig_geom.geom.create_region()),
        "RemoveRegion" => {
            core.player_trig_geom.geom.remove_region(int_arg(args, 0));
            null_slot()
        }
        "RegionAddCell" => {
            let dom = core.terrain_widget.terrain.domain();
            core.player_trig_geom.geom.set_cell(
                int_arg(args, 0),
                real_arg(args, 1),
                real_arg(args, 2),
                dom.min_x,
                dom.min_y,
                true,
            );
            null_slot()
        }
        "RegionClearCell" => {
            let dom = core.terrain_widget.terrain.domain();
            core.player_trig_geom.geom.set_cell(
                int_arg(args, 0),
                real_arg(args, 1),
                real_arg(args, 2),
                dom.min_x,
                dom.min_y,
                false,
            );
            null_slot()
        }
        "RegionAddCellAtLoc" => {
            if let Some(loc) = core.locations.get(&int_arg(args, 1)).copied() {
                let dom = core.terrain_widget.terrain.domain();
                core.player_trig_geom.geom.set_cell(
                    int_arg(args, 0),
                    loc.x,
                    loc.y,
                    dom.min_x,
                    dom.min_y,
                    true,
                );
            }
            null_slot()
        }
        "RegionClearCellAtLoc" => {
            if let Some(loc) = core.locations.get(&int_arg(args, 1)).copied() {
                let dom = core.terrain_widget.terrain.domain();
                core.player_trig_geom.geom.set_cell(
                    int_arg(args, 0),
                    loc.x,
                    loc.y,
                    dom.min_x,
                    dom.min_y,
                    false,
                );
            }
            null_slot()
        }
        "RegionAddRect" => {
            if let Some(rect) = core.rects.get(&int_arg(args, 1)).copied() {
                let dom = core.terrain_widget.terrain.domain();
                core.player_trig_geom.geom.set_rect(
                    int_arg(args, 0),
                    rect,
                    dom.min_x,
                    dom.min_y,
                    true,
                );
            }
            null_slot()
        }
        "RegionClearRect" => {
            if let Some(rect) = core.rects.get(&int_arg(args, 1)).copied() {
                let dom = core.terrain_widget.terrain.domain();
                core.player_trig_geom.geom.set_rect(
                    int_arg(args, 0),
                    rect,
                    dom.min_x,
                    dom.min_y,
                    false,
                );
            }
            null_slot()
        }
        "IsPointInRegion" => {
            let dom = core.terrain_widget.terrain.domain();
            let hit = core.player_trig_geom.geom.is_point_in_region(
                int_arg(args, 0),
                real_arg(args, 1),
                real_arg(args, 2),
                dom.min_x,
                dom.min_y,
            );
            bool_slot(hit)
        }
        "IsLocationInRegion" => {
            let hit = match core.locations.get(&int_arg(args, 1)).copied() {
                Some(loc) => {
                    let dom = core.terrain_widget.terrain.domain();
                    core.player_trig_geom.geom.is_point_in_region(
                        int_arg(args, 0),
                        loc.x,
                        loc.y,
                        dom.min_x,
                        dom.min_y,
                    )
                }
                None => false,
            };
            bool_slot(hit)
        }
        "SetBlightRect" => {
            if let (Some(slot), Some(rect)) = (
                player_slot(int_arg(args, 0)),
                core.rects.get(&int_arg(args, 1)).copied(),
            ) {
                let add = bool_arg(args, 2);
                // 本体 0x6f1f406e..0x6f1f4081：slot byte→`1u16<<(slot&31)`
                // movzx＝刷写 value 实参；界＝宿主寻路格网（刷写原语钳形）。
                let mask =
                    crate::world_runtime::player_trig_geom::blight_core::blight_slot_mask(slot);
                let grid_wh = {
                    let grid = &core.terrain_widget.pathing;
                    (grid.width() as i32, grid.height() as i32)
                };
                let rec = core
                    .player_trig_geom
                    .geom
                    .apply_blight_rect(slot, mask, rect, add, grid_wh);
                apply_blight_pathing_bit(core, rec.aligned_rect, add);
            }
            null_slot()
        }
        _ => return None,
    };
    Some(Ok(slot))
}

pub(crate) fn apply_blight_pathing_bit(
    core: &mut TickExecCore,
    aligned: [f32; 4],
    add_blight: bool,
) {
    let dom = core.terrain_widget.terrain.domain();
    let (c0, r0) = pathing_cell_of(aligned[1], aligned[0], dom.min_x, dom.min_y);
    let (c1, r1) = pathing_cell_of(aligned[3], aligned[2], dom.min_x, dom.min_y);
    let grid = &mut core.terrain_widget.pathing;
    let max_c = grid.width() as i32;
    let max_r = grid.height() as i32;
    let x0 = c0.max(0);
    let y0 = r0.max(0);
    let x1 = c1.min(max_c);
    let y1 = r1.min(max_r);
    let mask_hi = u32::from(PATHING_BIT_BLIGHT) << 24;
    for row in y0..y1 {
        for col in x0..x1 {
            if let Some(old) = grid.get_cell(col as u32, row as u32) {
                let new_hi = if add_blight {
                    (old & CELL_TAG_MASK) | mask_hi
                } else {
                    (old & !mask_hi) & CELL_TAG_MASK
                };
                grid.set_cell(col as u32, row as u32, (old & CELL_OVERLAY_EMPTY) | new_hi);
            }
        }
    }
}
