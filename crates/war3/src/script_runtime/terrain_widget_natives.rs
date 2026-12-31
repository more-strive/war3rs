//! 地形通行与形变＋Widget 生命与坐标 16 个已证 native 的 JASS 分发桥
//! （E-0314 首批契约 T1–T5 消费；2026-12-02 T2-W 写码窗，纯消费零新取证）。
//!
//! 全量接入 16 名 native（签名与地址均与 `crates/war3/src/jass/native_table.rs`
//! 及 `docs/evidence/e0314.md` 机械对齐；`ConvertPathingType@0x6f1db830` 已在
//! `tick_exec` 恒等块 `0x6f1db6d0..0x6f1db9f0` 中承载，本桥不重复）：
//! - **T1**：`GetTerrainType` / `GetTerrainVariance` / `GetTerrainCliffLevel` / `SetTerrainType`
//! - **T2**：`IsTerrainPathable`（反转极性：阻挡返 `true`）/ `SetTerrainPathable`
//! - **T3**：`TerrainDeformCrater` / `TerrainDeformRandom` / `TerrainDeformRipple` /
//!   `TerrainDeformWave` / `TerrainDeformStop` / `TerrainDeformStopAll`
//! - **T4 / T5**：`GetWidgetLife` / `SetWidgetLife` / `GetWidgetX` / `GetWidgetY`

use crate::jass::slot_kind;
use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::tick_exec::TickExecCore;
use crate::world_runtime::terrain_widget::pathing_ops::{
    is_terrain_pathable, set_terrain_pathable,
};

#[inline]
fn int_arg(args: &[Slot], idx: usize) -> i32 {
    args.get(idx).map(|s| s.value).unwrap_or(0)
}

#[inline]
fn bool_arg(args: &[Slot], idx: usize) -> bool {
    int_arg(args, idx) != 0
}

#[inline]
fn real_arg(args: &[Slot], idx: usize) -> f32 {
    args.get(idx)
        .map(|s| f32::from_bits(s.value as u32))
        .unwrap_or(0.0)
}

#[inline]
fn int_slot(v: i32) -> Slot {
    Slot {
        kind: slot_kind::INTEGER,
        value: v,
    }
}

#[inline]
fn bool_slot(b: bool) -> Slot {
    Slot {
        kind: slot_kind::BOOLEAN,
        value: i32::from(b),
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
fn null_slot() -> Slot {
    Slot { kind: 0, value: 0 }
}

/// 尝试分发 E-0314 的 16 名地形通行/形变/Widget native；非本域返 `None`。
pub fn try_call_terrain_widget(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    match name {
        // ===== T1: 运行期地形格读写 =====
        "GetTerrainType" => {
            let x = real_arg(args, 0);
            let y = real_arg(args, 1);
            let cc = core.terrain_widget.terrain.get_terrain_type(x, y);
            Some(Ok(int_slot(cc as i32)))
        }
        "GetTerrainVariance" => {
            let x = real_arg(args, 0);
            let y = real_arg(args, 1);
            let v = core.terrain_widget.terrain.get_terrain_variance(x, y);
            Some(Ok(int_slot(v)))
        }
        "GetTerrainCliffLevel" => {
            let x = real_arg(args, 0);
            let y = real_arg(args, 1);
            let lv = core.terrain_widget.terrain.get_terrain_cliff_level(x, y);
            Some(Ok(int_slot(lv)))
        }
        "SetTerrainType" => {
            let x = real_arg(args, 0);
            let y = real_arg(args, 1);
            let terrain_type = int_arg(args, 2) as u32;
            let variation = int_arg(args, 3);
            let area = int_arg(args, 4);
            let shape = int_arg(args, 5);
            let rand_val = core.terrain_widget.brush_rand_value;
            let ctrl = core.terrain_widget.brush_ctrl_down;
            let _ = core.terrain_widget.terrain.set_terrain_type(
                x,
                y,
                terrain_type,
                variation,
                area,
                shape,
                rand_val,
                ctrl,
            );
            Some(Ok(null_slot()))
        }

        // ===== T2: 通行格网读写（共享 PathGrid；Is 反转极性） =====
        "IsTerrainPathable" => {
            let x = real_arg(args, 0);
            let y = real_arg(args, 1);
            let ptype = int_arg(args, 2);
            let dom = core.terrain_widget.pathing_domain();
            let (blocked, _) = is_terrain_pathable(
                &core.terrain_widget.pathing,
                dom.min_x,
                dom.min_y,
                x,
                y,
                ptype,
                &mut core.terrain_widget.pf_blocked_d0,
                &mut core.terrain_widget.pf_query_flag_d4,
            );
            Some(Ok(bool_slot(blocked)))
        }
        "SetTerrainPathable" => {
            let x = real_arg(args, 0);
            let y = real_arg(args, 1);
            let ptype = int_arg(args, 2);
            let flag = bool_arg(args, 3);
            let dom = core.terrain_widget.pathing_domain();
            let _ = set_terrain_pathable(
                &mut core.terrain_widget.pathing,
                dom.min_x,
                dom.min_y,
                x,
                y,
                ptype,
                flag,
            );
            Some(Ok(null_slot()))
        }

        // ===== T3: 地形形变管理器 =====
        "TerrainDeformCrater" => {
            let h = core.terrain_widget.deform.create_crater(
                &core.terrain_widget.terrain,
                real_arg(args, 0),
                real_arg(args, 1),
                real_arg(args, 2),
                real_arg(args, 3),
                int_arg(args, 4),
                bool_arg(args, 5),
            );
            Some(Ok(handle_slot(h as i32)))
        }
        "TerrainDeformRandom" => {
            let h = core.terrain_widget.deform.create_random(
                &core.terrain_widget.terrain,
                real_arg(args, 0),
                real_arg(args, 1),
                real_arg(args, 2),
                real_arg(args, 3),
                real_arg(args, 4),
                int_arg(args, 5),
                int_arg(args, 6),
            );
            Some(Ok(handle_slot(h as i32)))
        }
        "TerrainDeformRipple" => {
            let h = core.terrain_widget.deform.create_ripple(
                &core.terrain_widget.terrain,
                real_arg(args, 0),
                real_arg(args, 1),
                real_arg(args, 2),
                real_arg(args, 3),
                int_arg(args, 4),
                int_arg(args, 5),
                real_arg(args, 6),
                real_arg(args, 7),
                real_arg(args, 8),
                bool_arg(args, 9),
            );
            Some(Ok(handle_slot(h as i32)))
        }
        "TerrainDeformWave" => {
            let h = core.terrain_widget.deform.create_wave(
                &core.terrain_widget.terrain,
                real_arg(args, 0),
                real_arg(args, 1),
                real_arg(args, 2),
                real_arg(args, 3),
                real_arg(args, 4),
                real_arg(args, 5),
                real_arg(args, 6),
                real_arg(args, 7),
                int_arg(args, 8),
                int_arg(args, 9),
            );
            Some(Ok(handle_slot(h as i32)))
        }
        "TerrainDeformStop" => {
            let h = int_arg(args, 0) as u32;
            let dur = int_arg(args, 1);
            let _ = core.terrain_widget.deform.stop(h, dur);
            Some(Ok(null_slot()))
        }
        "TerrainDeformStopAll" => {
            let _ = core.terrain_widget.deform.stop_all();
            Some(Ok(null_slot()))
        }

        // ===== T4 / T5: Widget 生命与坐标（句柄 0/未登记返 0.0f 或静默） =====
        "GetWidgetLife" => {
            let h = int_arg(args, 0);
            let life = if h == 0 {
                0.0f32
            } else {
                core.unit_widget_life(h)
                    .or_else(|| core.terrain_widget.widgets.get(&h).map(|w| w.get_life()))
                    .unwrap_or(0.0f32)
            };
            Some(Ok(real_slot(life)))
        }
        "SetWidgetLife" => {
            let h = int_arg(args, 0);
            let v = real_arg(args, 1);
            if h != 0 && !core.set_unit_widget_life(h, v) {
                if let Some(w) = core.terrain_widget.widgets.get_mut(&h) {
                    let _ = w.set_life(v);
                }
            }
            Some(Ok(null_slot()))
        }
        "GetWidgetX" => {
            let h = int_arg(args, 0);
            let (ox, oy) = core.terrain_widget.domain_origin;
            let x = if h == 0 {
                0.0f32
            } else {
                core.terrain_widget
                    .widgets
                    .get(&h)
                    .map(|w| w.get_pos(ox, oy).0)
                    .unwrap_or(0.0f32)
            };
            Some(Ok(real_slot(x)))
        }
        "GetWidgetY" => {
            let h = int_arg(args, 0);
            let (ox, oy) = core.terrain_widget.domain_origin;
            let y = if h == 0 {
                0.0f32
            } else {
                core.terrain_widget
                    .widgets
                    .get(&h)
                    .map(|w| w.get_pos(ox, oy).1)
                    .unwrap_or(0.0f32)
            };
            Some(Ok(real_slot(y)))
        }

        // ===== T6: 水面状态（E-0314 增补一；`[CTerrain+0x324]`/`+0x73c]`） =====
        // 0x6f1f7d60（注册站 0x6f1ef16c）：无钳位打包 `AARRGGBB` 写 +0x324。
        "SetWaterBaseColor" => {
            core.terrain_widget.terrain.set_water_base_color(
                int_arg(args, 0),
                int_arg(args, 1),
                int_arg(args, 2),
                int_arg(args, 3),
            );
            Some(Ok(null_slot()))
        }
        // 0x6f1f7da0（注册站 0x6f1ef180）：32 位原样写 +0x73c（不归一化）。
        "SetWaterDeforms" => {
            core.terrain_widget
                .terrain
                .set_water_deforms(int_arg(args, 0) as u32);
            Some(Ok(null_slot()))
        }

        _ => None,
    }
}
