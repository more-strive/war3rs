//! E-0323 C5：`CFogModifier`（`+fgm` 生命周期、位域、启停与两轮应用；B5.1–B5.3）。

use super::fog_map::FogOfWarGrid;

/// `CFogModifier+0x20` 位域常量（E-0323 ③ / K-2 / B5.1–B5.3）。
pub mod fog_modifier_flags {
    pub const FOG_STATE_MASK: u32 = 0x0007;
    pub const SHAPE_RECT: u32 = 0x0008;
    pub const SHAPE_RADIUS: u32 = 0x0010;
    pub const SHAPE_RADIUS_LOC: u32 = 0x0020;
    pub const ACTIVE: u32 = 0x0040;
    pub const USE_SHARED_VISION: u32 = 0x0080;
    pub const AFTER_UNITS: u32 = 0x0100;
}

/// 修饰器几何形状（`rect[4]` 按 `CRect` 原序 `[min_y, min_x, max_y, max_x]`）。
#[derive(Debug, Clone, PartialEq)]
pub enum FogModifierShape {
    Rect {
        /// `CRect` 原序 `[min_y, min_x, max_y, max_x]`（`+0x30..+0x3c`，B5.1）。
        rect4: [f32; 4],
    },
    Radius {
        center: [f32; 3],
        radius: f32,
    },
    RadiusLoc {
        location_handle: i32,
        center: [f32; 3],
        radius: f32,
    },
}

/// `CFogModifier` 实例（4CC `'+fgm'`，虚表 `0x6f9704d8`；E-0319 `tag=1` agent 句柄）。
#[derive(Debug, Clone, PartialEq)]
pub struct FogModifier {
    pub handle: i32,
    /// `+0x20` 位域（`FogState` 0..2 | shape 3..5 | `ACTIVE 0x40` | `SHARED 0x80` | `AFTER_UNITS 0x100`）。
    pub flags: u32,
    /// `+0x24` 玩家位掩码（`1 << slot`）。
    pub player_mask: u16,
    /// 所属玩家槽（0..15）。
    pub player_slot: i32,
    pub shape: FogModifierShape,
    /// E-0292 `vt+0x5c` 延迟销毁标记（`DestroyFogModifier` 置 true）。
    pub destroy_requested: bool,
}

impl FogModifier {
    fn build_flags(fog_state: u32, shape_bit: u32, use_shared: bool, after_units: bool) -> u32 {
        let mut f = (fog_state & fog_modifier_flags::FOG_STATE_MASK) | shape_bit;
        if use_shared {
            f |= fog_modifier_flags::USE_SHARED_VISION;
        }
        if after_units {
            f |= fog_modifier_flags::AFTER_UNITS;
        }
        // 创建时 ACTIVE = 0（B5.1）
        f
    }

    /// `CreateFogModifierRect`（`FUN_6f21aa60`，B5.1）：`rect4 = [min_y, min_x, max_y, max_x]`。
    pub fn new_rect(
        player_slot: i32,
        fog_state: u32,
        rect4: [f32; 4],
        use_shared: bool,
        after_units: bool,
    ) -> Self {
        Self {
            handle: 0,
            flags: Self::build_flags(
                fog_state,
                fog_modifier_flags::SHAPE_RECT,
                use_shared,
                after_units,
            ),
            player_mask: 1_u16 << (player_slot as u32),
            player_slot,
            shape: FogModifierShape::Rect { rect4 },
            destroy_requested: false,
        }
    }

    /// `CreateFogModifierRadius`（`FUN_6f21a9a0`，B5.3）。
    pub fn new_radius(
        player_slot: i32,
        fog_state: u32,
        x: f32,
        y: f32,
        radius: f32,
        use_shared: bool,
        after_units: bool,
    ) -> Self {
        Self {
            handle: 0,
            flags: Self::build_flags(
                fog_state,
                fog_modifier_flags::SHAPE_RADIUS,
                use_shared,
                after_units,
            ),
            player_mask: 1_u16 << (player_slot as u32),
            player_slot,
            shape: FogModifierShape::Radius {
                center: [x, y, 0.0],
                radius,
            },
            destroy_requested: false,
        }
    }

    /// `CreateFogModifierRadiusLoc`（`FUN_6f21a890`）。
    pub fn new_radius_loc(
        player_slot: i32,
        fog_state: u32,
        location_handle: i32,
        x: f32,
        y: f32,
        radius: f32,
        use_shared: bool,
        after_units: bool,
    ) -> Self {
        Self {
            handle: 0,
            flags: Self::build_flags(
                fog_state,
                fog_modifier_flags::SHAPE_RADIUS_LOC,
                use_shared,
                after_units,
            ),
            player_mask: 1_u16 << (player_slot as u32),
            player_slot,
            shape: FogModifierShape::RadiusLoc {
                location_handle,
                center: [x, y, 0.0],
                radius,
            },
            destroy_requested: false,
        }
    }

    #[inline]
    pub const fn fog_state(&self) -> u32 {
        self.flags & fog_modifier_flags::FOG_STATE_MASK
    }

    #[inline]
    pub const fn is_active(&self) -> bool {
        (self.flags & fog_modifier_flags::ACTIVE) != 0
    }

    #[inline]
    pub const fn use_shared_vision(&self) -> bool {
        (self.flags & fog_modifier_flags::USE_SHARED_VISION) != 0
    }

    #[inline]
    pub const fn is_after_units(&self) -> bool {
        (self.flags & fog_modifier_flags::AFTER_UNITS) != 0
    }

    /// `FogModifierStart`（`0x6f1e0bc0`，B5.2）：置 `+0x20 bit 0x40`。
    pub fn start(&mut self) {
        self.flags |= fog_modifier_flags::ACTIVE;
    }

    /// `FogModifierStop`（`0x6f1e0be0`，B5.2）：清 `+0x20 bit 0x40`。
    pub fn stop(&mut self) {
        self.flags &= !fog_modifier_flags::ACTIVE;
    }

    /// `DestroyFogModifier`（`0x6f1df600`，`vt+0x5c` 延迟销毁标记）。
    pub fn destroy(&mut self) {
        self.destroy_requested = true;
    }

    /// 将修饰器施加到 `CFogOfWarMap`（`FUN_6f234420`）。
    pub fn apply_to_grid(&self, grid: &mut FogOfWarGrid) {
        let pmask = grid.player_vision_mask(self.player_slot, self.use_shared_vision());
        let state = self.fog_state();
        match &self.shape {
            FogModifierShape::Rect { rect4 } => {
                // rect4 = [min_y, min_x, max_y, max_x]
                grid.set_fog_state_world_rect(state, pmask, rect4[1], rect4[0], rect4[3], rect4[2]);
            }
            FogModifierShape::Radius { center, radius }
            | FogModifierShape::RadiusLoc { center, radius, .. } => {
                grid.set_fog_state_radius(state, pmask, center[0], center[1], *radius);
            }
        }
    }
}
