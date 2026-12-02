//! E-0318 Q2（21 名）：位置三通道分叉（U2）、朝向、翼高、寻路与移动参数（U3）。

use crate::world_runtime::softfloat::{soft_add, soft_mul};

use super::{
    unit_attrs_va, UnitAttrState, UnitBoundaryEvent, DEFAULT_MOVE_SPEED_BASE, DEG2RAD,
    FLY_HEIGHT_CLAMP_MIN, RAD2DEG,
};

/// `SetUnitPosition` `vt+0x180` 固定 8 个尾参（10 参 = `[&x, &y, 1, 1, -1, 0, 0, 0, -1, 0]`，T03）。
pub const MOVE_ORDER_10_TAIL_ARGS: [i32; 8] = [1, 1, -1, 0, 0, 0, -1, 0];

/// `SetUnitPosition`（`0x6f1f7930`，U2 / T03）：
/// 先打断移动态 `0x6f662cc0(unit, 1)`，再派 `vt+0x180` 10 参移动令，**不经 `vt+0xb8` / `0x6f03b630`**。
pub fn set_unit_position(state: &mut UnitAttrState, unit: i32, x: f32, y: f32) -> [f32; 2] {
    state.push_trace("interrupt", unit_attrs_va::MOVE_INTERRUPT, unit, &[1]);
    state.push_event(UnitBoundaryEvent::InterruptMove { unit, arg: 1 });

    let mut vt_args = Vec::with_capacity(10);
    vt_args.push(x.to_bits());
    vt_args.push(y.to_bits());
    for a in MOVE_ORDER_10_TAIL_ARGS {
        vt_args.push(a as u32);
    }
    state.push_trace("vt_180", 0x180, unit, &vt_args);
    state.push_event(UnitBoundaryEvent::MoveOrder10 {
        unit,
        x,
        y,
        args: MOVE_ORDER_10_TAIL_ARGS,
    });
    [x, y]
}

/// `SetUnitPositionLoc`（`0x6f1f7990`，U2 / T04）：
/// 地点门 `0x6f1d0010` 读 `+0x24/+0x28` 后委派 `SetUnitPosition` 原体。
pub fn set_unit_position_loc(
    state: &mut UnitAttrState,
    unit: i32,
    loc_handle: i32,
    loc_xy: [f32; 2],
) -> [f32; 2] {
    state.push_trace(
        "gate_loc",
        unit_attrs_va::GATE_LOCATION,
        loc_handle,
        &[loc_xy[0].to_bits(), loc_xy[1].to_bits()],
    );
    set_unit_position(state, unit, loc_xy[0], loc_xy[1])
}

/// `SetUnitX`（`0x6f1f7c70`，U2 / T01）：
/// `vt+0xb8#0` 读当前位形 → `0x6f03b720` → `vt+0xb8#1` → `0x6f03b630` 直写 `(x, cur_y, 0.0f)`，
/// 无打断、无 `vt+0x180`。
pub fn set_unit_x(state: &mut UnitAttrState, unit: i32, cur_pos: [f32; 2], x: f32) -> [f32; 2] {
    let z = 0.0_f32;
    state.push_trace(
        "vt_b8_read",
        0xb8,
        unit,
        &[cur_pos[0].to_bits(), cur_pos[1].to_bits()],
    );
    state.push_trace(
        "pos_build",
        unit_attrs_va::POS_BUILD_VEC,
        unit,
        &[x.to_bits(), cur_pos[1].to_bits(), z.to_bits()],
    );
    state.push_trace("vt_b8_mover", 0xb8, unit, &[]);
    state.push_trace(
        "pos_write",
        unit_attrs_va::POS_DIRECT_WRITE,
        unit,
        &[x.to_bits(), cur_pos[1].to_bits(), z.to_bits()],
    );
    state.push_event(UnitBoundaryEvent::DirectPosWrite {
        unit,
        x,
        y: cur_pos[1],
        z,
    });
    [x, cur_pos[1]]
}

/// `SetUnitY`（`0x6f1f7cd0`，U2 / T02）：
/// 同构直写 `(cur_x, y, 0.0f)`，无打断、无 `vt+0x180`。
pub fn set_unit_y(state: &mut UnitAttrState, unit: i32, cur_pos: [f32; 2], y: f32) -> [f32; 2] {
    let z = 0.0_f32;
    state.push_trace(
        "vt_b8_read",
        0xb8,
        unit,
        &[cur_pos[0].to_bits(), cur_pos[1].to_bits()],
    );
    state.push_trace(
        "pos_build",
        unit_attrs_va::POS_BUILD_VEC,
        unit,
        &[cur_pos[0].to_bits(), y.to_bits(), z.to_bits()],
    );
    state.push_trace("vt_b8_mover", 0xb8, unit, &[]);
    state.push_trace(
        "pos_write",
        unit_attrs_va::POS_DIRECT_WRITE,
        unit,
        &[cur_pos[0].to_bits(), y.to_bits(), z.to_bits()],
    );
    state.push_event(UnitBoundaryEvent::DirectPosWrite {
        unit,
        x: cur_pos[0],
        y,
        z,
    });
    [cur_pos[0], y]
}

/// `GetUnitFacing`（`0x6f1e6130`，U3 / T17）：
/// tag 门 → `vt+0xb8` → `vt+0x1c` 读弧度 → `0x6f0527e0`（`soft_mul` × `RAD2DEG`）转度。
pub fn get_unit_facing(state: &mut UnitAttrState, unit: i32, fallback_face_deg: f32) -> f32 {
    if !state.check_tag_gate(unit) {
        return 0.0;
    }
    let rad = state
        .records
        .get(&unit)
        .map(|r| r.facing_rad)
        .unwrap_or_else(|| soft_mul(fallback_face_deg, DEG2RAD));
    state.push_trace("vt_b8", 0xb8, unit, &[]);
    state.push_trace("vt_1c", 0x1c, unit, &[rad.to_bits()]);
    state.push_trace(
        "soft_mul",
        unit_attrs_va::SOFT_MUL,
        unit,
        &[
            rad.to_bits(),
            RAD2DEG.to_bits(),
            unit_attrs_va::CONST_RAD2DEG,
        ],
    );
    soft_mul(rad, RAD2DEG)
}

/// `SetUnitFacing`（`0x6f1f74e0`，U3 / T17）：
/// `0x6f0527e0`（`soft_mul` × `DEG2RAD`）→ `vt+0xb8` → `0x6f03d5c0(mover, rad, 0)`。
pub fn set_unit_facing(state: &mut UnitAttrState, unit: i32, deg: f32) -> f32 {
    let rad = soft_mul(deg, DEG2RAD);
    state.push_trace(
        "soft_mul",
        unit_attrs_va::SOFT_MUL,
        unit,
        &[
            deg.to_bits(),
            DEG2RAD.to_bits(),
            unit_attrs_va::CONST_DEG2RAD,
        ],
    );
    state.push_trace("vt_b8", 0xb8, unit, &[]);
    state.push_trace(
        "facing_apply",
        unit_attrs_va::FACING_APPLY,
        unit,
        &[rad.to_bits(), 0],
    );
    state.record_or_default_mut(unit).facing_rad = rad;
    state.push_event(UnitBoundaryEvent::SetFacing { unit, rad, flag: 0 });
    rad
}

/// `GetUnitFlyHeight`（`0x6f1e61a0`，U3 / T06）：仅单位门 → 读 `[+0x208]`。
pub fn get_unit_fly_height(state: &UnitAttrState, unit: i32) -> f32 {
    state.records.get(&unit).map_or(0.0, |r| r.fly_height_208)
}

/// `SetUnitFlyHeight`（`0x6f1f7630`，U3 / T05）：
/// `height <= 0.0` 时换用板载 `0x6fb5939c`（`0.01f`）→ `0x6f67af50(&out, h, rate, 1)`。
pub fn set_unit_fly_height(state: &mut UnitAttrState, unit: i32, height: f32, rate: f32) -> f32 {
    let clamped = if height <= 0.0 {
        FLY_HEIGHT_CLAMP_MIN
    } else {
        height
    };
    let const_va = if height <= 0.0 {
        unit_attrs_va::CONST_FLY_MIN
    } else {
        0
    };
    state.push_trace(
        "fly_height_set",
        unit_attrs_va::FLY_HEIGHT_SET,
        unit,
        &[clamped.to_bits(), rate.to_bits(), 1, const_va],
    );
    let rec = state.record_or_default_mut(unit);
    rec.fly_height_208 = clamped;
    rec.fly_height_rate = rate;
    state.push_event(UnitBoundaryEvent::SetFlyHeight {
        unit,
        clamped_height: clamped,
        rate,
        selector: 1,
    });
    clamped
}

/// `SetUnitPathing`（`0x6f1f78b0`，U3）：
/// tag 门 → 真值支 `vt+0x164/+0x160/+0x15c(1)`；假值支 `vt+0xb8 → 0x6f03da80 → vt+0x15c(0)`。
pub fn set_unit_pathing(state: &mut UnitAttrState, unit: i32, flag: bool) {
    if !state.check_tag_gate(unit) {
        return;
    }
    if flag {
        state.push_trace("vt_164", 0x164, unit, &[]);
        state.push_trace("vt_160", 0x160, unit, &[]);
        state.push_trace("vt_15c", 0x15c, unit, &[1]);
    } else {
        state.push_trace("vt_b8", 0xb8, unit, &[]);
        state.push_trace("pathing_off", unit_attrs_va::PATHING_OFF_HELPER, unit, &[]);
        state.push_trace("vt_15c", 0x15c, unit, &[0]);
    }
    state.record_or_default_mut(unit).pathing = flag;
    state.push_event(UnitBoundaryEvent::SetPathing { unit, flag });
}

/// `GetUnitDefaultMoveSpeed`（`0x6f1e6040`，U3）：
/// tag 门 → `0x6f64d5f0`（300 基值）＋ 英雄覆写（`0x6f667bc0` / `0x6f0529d0`）。
pub fn get_unit_default_move_speed(
    state: &mut UnitAttrState,
    unit: i32,
    unit_id: i32,
    is_hero: bool,
) -> f32 {
    if !state.check_tag_gate(unit) {
        return 0.0;
    }
    let base = state
        .type_data_of(unit_id)
        .map_or(DEFAULT_MOVE_SPEED_BASE, |t| t.default_move_speed);
    if is_hero {
        let bonus = state
            .type_data_of(unit_id)
            .map_or(0.0, |t| t.hero_move_speed_bonus);
        if bonus != 0.0 {
            return soft_add(base, bonus);
        }
    }
    base
}

/// `GetUnitMoveSpeed`（`0x6f1e62e0`，U3）：tag 门 → `0x6f667be0`。
pub fn get_unit_move_speed(
    state: &mut UnitAttrState,
    unit: i32,
    unit_id: i32,
    is_hero: bool,
) -> f32 {
    if !state.check_tag_gate(unit) {
        return 0.0;
    }
    if let Some(v) = state.records.get(&unit).and_then(|r| r.move_speed_override) {
        return v;
    }
    let base = state
        .type_data_of(unit_id)
        .map_or(DEFAULT_MOVE_SPEED_BASE, |t| t.default_move_speed);
    if is_hero {
        let bonus = state
            .type_data_of(unit_id)
            .map_or(0.0, |t| t.hero_move_speed_bonus);
        if bonus != 0.0 {
            return soft_add(base, bonus);
        }
    }
    base
}

/// `SetUnitMoveSpeed`（`0x6f1f7850`，U3）：`0x6f67b3c0`。
pub fn set_unit_move_speed(state: &mut UnitAttrState, unit: i32, speed: f32) {
    state.record_or_default_mut(unit).move_speed_override = Some(speed);
}

/// `GetUnitPropWindow`（`0x6f1e63a0`，U3）：`0x6f03dc70`。
pub fn get_unit_prop_window(state: &UnitAttrState, unit: i32, unit_id: i32) -> f32 {
    state
        .records
        .get(&unit)
        .and_then(|r| r.prop_window_override)
        .unwrap_or_else(|| get_unit_default_prop_window(state, unit_id))
}

/// `SetUnitPropWindow`（`0x6f1f79d0`，U3 / T20）：`vt+0xc4(window_bits)`。
pub fn set_unit_prop_window(state: &mut UnitAttrState, unit: i32, window: f32) {
    state.push_trace("vt_c4", 0xc4, unit, &[window.to_bits()]);
    state.record_or_default_mut(unit).prop_window_override = Some(window);
}

/// `GetUnitTurnSpeed`（`0x6f1e6640`，U3）：`0x6f03e0a0`。
pub fn get_unit_turn_speed(state: &UnitAttrState, unit: i32, unit_id: i32) -> f32 {
    state
        .records
        .get(&unit)
        .and_then(|r| r.turn_speed_override)
        .unwrap_or_else(|| get_unit_default_turn_speed(state, unit_id))
}

/// `SetUnitTurnSpeed`（`0x6f1f7ae0`，U3）：`vt+0xc0(speed_bits)`。
pub fn set_unit_turn_speed(state: &mut UnitAttrState, unit: i32, speed: f32) {
    state.push_trace("vt_c0", 0xc0, unit, &[speed.to_bits()]);
    state.record_or_default_mut(unit).turn_speed_override = Some(speed);
}

/// `GetUnitAcquireRange`（`0x6f1e5f50`，U3 / T27）：`0x6f666a20` 出参。
pub fn get_unit_acquire_range(
    state: &mut UnitAttrState,
    unit: i32,
    unit_id: i32,
    current_acquire: Option<f32>,
) -> f32 {
    let val = current_acquire.unwrap_or_else(|| get_unit_default_acquire_range(state, unit_id));
    state.push_trace(
        "acquire_get",
        unit_attrs_va::ACQUIRE_RANGE_GET,
        unit,
        &[val.to_bits()],
    );
    val
}

/// `GetUnitDefaultAcquireRange`（`0x6f1e5fe0`，U3）：`0x6f64bd10`。
pub fn get_unit_default_acquire_range(state: &UnitAttrState, unit_id: i32) -> f32 {
    state
        .type_data_of(unit_id)
        .map_or(0.0, |t| t.default_acquire_range)
}

/// `GetUnitDefaultFlyHeight`（`0x6f1e6010`，U3）：`0x6f65b350`。
pub fn get_unit_default_fly_height(state: &UnitAttrState, unit_id: i32) -> f32 {
    state
        .type_data_of(unit_id)
        .map_or(0.0, |t| t.default_fly_height)
}

/// `GetUnitDefaultPropWindow`（`0x6f1e60d0`，U3）：`0x6f674370`。
pub fn get_unit_default_prop_window(state: &UnitAttrState, unit_id: i32) -> f32 {
    state
        .type_data_of(unit_id)
        .map_or(0.0, |t| t.default_prop_window)
}

/// `GetUnitDefaultTurnSpeed`（`0x6f1e6100`，U3）：`0x6f67cf50`。
pub fn get_unit_default_turn_speed(state: &UnitAttrState, unit_id: i32) -> f32 {
    state
        .type_data_of(unit_id)
        .map_or(0.0, |t| t.default_turn_speed)
}
