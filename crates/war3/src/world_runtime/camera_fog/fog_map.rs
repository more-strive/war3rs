//! E-0323 C4：`CFogOfWarMap` 格网与写核（`FUN_6f1ce680`、`FUN_6f1f5180`、`FUN_6f1f4dd0`、
//! `FUN_6f1c3010` 4×3 矩阵、`FUN_6f2321d0` 共享视野、`TerrainFogState` 场景雾 5 槽）。

use crate::math::softfloat::{int_to_f32, soft_div, soft_f32_to_i32, soft_sub};
use crate::world_runtime::motion_mapdomain::TerrainRectInput;

/// JASS `fogstate` 枚举原值（E-0259 / E-0323）。
pub const FOG_STATE_MASKED: u32 = 1;
pub const FOG_STATE_FOGGED: u32 = 2;
pub const FOG_STATE_VISIBLE: u32 = 4;

/// `FUN_6f1c3010` 4×3 状态矩阵（`row = mask_en + 2*fog_en`，列 `[vis, unmasked, masked]`；B4.1）。
pub const FOG_STATE_MATRIX_4X3: [[u32; 3]; 4] = [
    [4, 4, 4], // mask=0, fog=0
    [4, 4, 1], // mask=1, fog=0
    [4, 2, 2], // mask=0, fog=1
    [4, 2, 1], // mask=1, fog=1
];

/// 中立槽 12..15 恒可见哨兵（`vis_word | 0xf000`，B4.6）。
pub const NEUTRAL_VISIBLE_SENTINEL: u16 = 0xf000;

/// 纯向零截断（`FUN_6f052f30` 语义：`|v| < 1.0 → 0`）。
#[inline]
pub fn trunc_toward_zero(v: f32) -> i32 {
    if !v.is_finite() || v.abs() < 1.0 {
        0
    } else {
        v.trunc() as i32
    }
}

/// 标准 Bresenham 1/8 圆弧生成 `2R + 1` 行水平跨度表 `{[dx0, dx1]}`
/// （严格镜像 `FUN_6f2331d0` + `FUN_6f231ea0`，B3.4–B3.6）。
pub fn bresenham_circle_spans(r: i32) -> Vec<[i32; 2]> {
    if r <= 0 {
        return Vec::new();
    }
    let mut x = 0_i32;
    let mut y = r;
    let mut d = 3 - 2 * r;
    let mut d_e = 6;
    let mut d_se = 10 - 4 * r;
    let mut octant = Vec::new();
    while x <= y {
        if d >= 0 {
            d += d_se;
            d_se += 8;
            octant.push(x);
            y -= 1;
        } else {
            d += d_e;
            d_se += 4;
        }
        d_e += 4;
        x += 1;
    }

    let len = (2 * r + 1) as usize;
    let mut spans = vec![[0_i32, 0_i32]; len];
    spans[r as usize] = [-r, r];
    let mut top = r - 1;
    let mut bot = r + 1;
    let mut cur_v = 1_i32;
    let mut dx_hi = r;
    let mut dx_lo = -r;
    for (i, &w) in octant.iter().enumerate() {
        spans[i] = [-w, w];
        spans[len - 1 - i] = [-w, w];
        if cur_v <= w {
            let cnt = w - cur_v + 1;
            cur_v += cnt;
            for _ in 0..cnt {
                if top >= 0 && (bot as usize) < len {
                    spans[top as usize] = [dx_lo, dx_hi];
                    spans[bot as usize] = [dx_lo, dx_hi];
                }
                top -= 1;
                bot += 1;
            }
        }
        dx_lo += 1;
        dx_hi -= 1;
    }
    spans
}

/// `CFogOfWarMap` 格网状态（黑掩 `+0x2c` 与可见 `+0x30` 两张 `u16` 位图）。
#[derive(Debug, Clone)]
pub struct FogOfWarGrid {
    pub width: usize,
    pub height: usize,
    pub stride: usize,
    /// `+0x48` origin_x / `+0x44` origin_y。
    pub origin_x: f32,
    pub origin_y: f32,
    /// `+0x70` inv_cell_x / `+0x74` inv_cell_y。
    pub inv_cell_x: f32,
    pub inv_cell_y: f32,
    /// `+0x10` FogMaskEnable、`+0x14` FogEnable。
    pub fog_mask_enabled: bool,
    pub fog_enabled: bool,
    /// `+0x2c` 黑掩位图（初值全 `0xffff`）。
    pub masked_plane: Vec<u16>,
    /// `+0x30` 可见位图（初值全 `0x0000`）。
    pub visible_plane: Vec<u16>,
    /// 每玩家槽（0..16）的 `player+0x2e0` 共享视野掩码（B4.5；缺省 `1 << slot`）。
    pub shared_vision_masks: [u16; 16],
}

impl FogOfWarGrid {
    /// 默认 64×64、origin `(-4096, -4096)`、格距 `128`（与 E-0323 真字节基准一致）。
    pub fn new_default() -> Self {
        Self::new(64, 64, -4096.0, -4096.0, 1.0 / 128.0, 1.0 / 128.0)
    }

    /// E-0259 `6f232eb0`：整张地图首末角定宽高和分轴逆格距。
    pub fn from_terrain(terrain: TerrainRectInput) -> Option<Self> {
        let rect = terrain.rect()?;
        let span_x = soft_sub(rect.x_max, rect.x_min);
        let span_y = soft_sub(rect.y_max, rect.y_min);
        // 6f017b90 初始化 6fbede70 为 128 世界单位。
        let width = soft_f32_to_i32(soft_div(span_x, 128.0));
        let height = soft_f32_to_i32(soft_div(span_y, 128.0));
        if width <= 0 || height <= 0 {
            return None;
        }
        Some(Self::new(
            width as usize,
            height as usize,
            rect.x_min,
            rect.y_min,
            soft_div(int_to_f32(width), span_x),
            soft_div(int_to_f32(height), span_y),
        ))
    }

    pub fn new(
        width: usize,
        height: usize,
        origin_x: f32,
        origin_y: f32,
        inv_cell_x: f32,
        inv_cell_y: f32,
    ) -> Self {
        let mut stride = 2_usize;
        while stride < width {
            stride <<= 1;
        }
        let ncells = height * stride;
        let mut shared = [0_u16; 16];
        for (slot, entry) in shared.iter_mut().enumerate() {
            *entry = 1_u16 << slot;
        }
        Self {
            width,
            height,
            stride,
            origin_x,
            origin_y,
            inv_cell_x,
            inv_cell_y,
            fog_mask_enabled: true,
            fog_enabled: true,
            masked_plane: vec![0xffff; ncells],
            visible_plane: vec![0x0000; ncells],
            shared_vision_masks: shared,
        }
    }

    pub fn reset_planes(&mut self, masked_val: u16, vis_val: u16) {
        self.masked_plane.fill(masked_val);
        self.visible_plane.fill(vis_val);
    }

    /// `FUN_6f2321d0(slot, use_shared)`（B4.5）：
    /// `use_shared == false → 1 << slot`；`true → player[slot]+0x2e0`。
    pub fn player_vision_mask(&self, slot: i32, use_shared: bool) -> u16 {
        if !(0..16).contains(&slot) {
            return 0;
        }
        let s = slot as usize;
        if use_shared {
            self.shared_vision_masks[s]
        } else {
            1_u16 << s
        }
    }

    /// `FUN_6f1ce680`：纯向零截断世界坐标→格网坐标并四向钳至 `[0, W-1]` / `[0, H-1]`（B1.1–B1.5）。
    pub fn world_to_cell(&self, x: f32, y: f32) -> (i32, i32) {
        let col = trunc_toward_zero((x - self.origin_x) * self.inv_cell_x)
            .clamp(0, self.width as i32 - 1);
        let row = trunc_toward_zero((y - self.origin_y) * self.inv_cell_y)
            .clamp(0, self.height as i32 - 1);
        (col, row)
    }

    #[inline]
    fn write_cell_unchecked(&mut self, col: usize, row: usize, state: u32, pmask: u16) {
        let idx = row * self.stride + col;
        match state {
            FOG_STATE_MASKED => {
                self.masked_plane[idx] |= pmask;
                self.visible_plane[idx] &= !pmask;
            }
            FOG_STATE_FOGGED => {
                self.masked_plane[idx] &= !pmask;
                self.visible_plane[idx] &= !pmask;
            }
            FOG_STATE_VISIBLE => {
                self.masked_plane[idx] &= !pmask;
                self.visible_plane[idx] |= pmask;
            }
            _ => {}
        }
    }

    /// 单格写核 `FUN_6f1f5110`（带边界守卫）。
    pub fn write_cell(&mut self, col: i32, row: i32, state: u32, pmask: u16) {
        if col >= 0 && row >= 0 && (col as usize) < self.width && (row as usize) < self.height {
            self.write_cell_unchecked(col as usize, row as usize, state, pmask);
        }
    }

    /// 矩形写核 `FUN_6f1f5180(state, pmask, x0, y0, x1, y1)`（B2.1–B2.6）：
    /// 四向先钳至 `[0, W-1]` / `[0, H-1]`，迭代**左闭右开 `[x0, x1) × [y0, y1)`**。
    pub fn write_rect_cells(&mut self, state: u32, pmask: u16, x0: i32, y0: i32, x1: i32, y1: i32) {
        if !matches!(
            state,
            FOG_STATE_MASKED | FOG_STATE_FOGGED | FOG_STATE_VISIBLE
        ) {
            return;
        }
        let max_c = self.width as i32 - 1;
        let max_r = self.height as i32 - 1;
        let cx0 = x0.clamp(0, max_c);
        let cy0 = y0.clamp(0, max_r);
        let cx1 = (x1 as u32).min(max_c as u32) as i32;
        let cy1 = (y1 as u32).min(max_r as u32) as i32;
        if cx0 >= cx1 || cy0 >= cy1 {
            return;
        }
        for row in cy0..cy1 {
            for col in cx0..cx1 {
                self.write_cell_unchecked(col as usize, row as usize, state, pmask);
            }
        }
    }

    /// `SetFogStateRect` 世界矩形写入口（`CRect` `(min_x, min_y, max_x, max_y)`）。
    pub fn set_fog_state_world_rect(
        &mut self,
        state: u32,
        pmask: u16,
        min_x: f32,
        min_y: f32,
        max_x: f32,
        max_y: f32,
    ) {
        let (x0, y0) = self.world_to_cell(min_x, min_y);
        let (x1, y1) = self.world_to_cell(max_x, max_y);
        self.write_rect_cells(state, pmask, x0, y0, x1, y1);
    }

    /// 圆域写核 `FUN_6f1f4dd0`（B3.1–B3.6，勘正 K-2）：
    /// - `R == 0`：空操作（0 格）；
    /// - `R == 1`：调 `write_rect_cells(cx-1, cy-1, cx+1, cy+1)` → 半开 2×2＝4 格；
    /// - `R == 2`：上述 2×2 + 4 臂单格 `(cx±2,cy)`、`(cx,cy±2)` ＝ 8 格；
    /// - `R >= 3`：Bresenham 跨度表，遍历 `2R` 行 `[max(0, cy-R), min(cy+R, H))`，
    ///   每行写**闭区间** `[max(0, cx+dx0), min(W-1, cx+dx1)]`。
    pub fn set_fog_state_radius(&mut self, state: u32, pmask: u16, wx: f32, wy: f32, radius: f32) {
        if !matches!(
            state,
            FOG_STATE_MASKED | FOG_STATE_FOGGED | FOG_STATE_VISIBLE
        ) {
            return;
        }
        let r = trunc_toward_zero(radius * self.inv_cell_x);
        if r <= 0 {
            return;
        }
        let (cx, cy) = self.world_to_cell(wx, wy);
        if r == 1 {
            self.write_rect_cells(state, pmask, cx - 1, cy - 1, cx + 1, cy + 1);
            return;
        }
        if r == 2 {
            self.write_rect_cells(state, pmask, cx - 1, cy - 1, cx + 1, cy + 1);
            self.write_cell(cx - 2, cy, state, pmask);
            self.write_cell(cx + 2, cy, state, pmask);
            self.write_cell(cx, cy - 2, state, pmask);
            self.write_cell(cx, cy + 2, state, pmask);
            return;
        }
        let spans = bresenham_circle_spans(r);
        let y_start = (cy - r).max(0);
        let y_end = (cy + r).min(self.height as i32); // 2R 行，不含 cy+R！
        let max_c = self.width as i32 - 1;
        for yy in y_start..y_end {
            let idx = (yy - (cy - r)) as usize;
            let [dx0, dx1] = spans[idx];
            let x0 = (cx + dx0).max(0);
            let x1 = (cx + dx1).min(max_c);
            if x0 <= x1 {
                for xx in x0..=x1 {
                    self.write_cell_unchecked(xx as usize, yy as usize, state, pmask);
                }
            }
        }
    }

    /// `FogEnable(flag)`（`FUN_6f231d00`，B5.4）：`flag==false` 时清零可见表 `+0x30`，保留黑掩表。
    pub fn set_fog_enable(&mut self, enable: bool) {
        if !enable {
            self.visible_plane.fill(0);
        }
        self.fog_enabled = enable;
    }

    /// `FogMaskEnable(flag)`（`FUN_6f231d90(flag, clear=0)`，B5.5）：仅写 `+0x10`，保留黑掩表 `+0x2c`。
    pub fn set_fog_mask_enable(&mut self, enable: bool) {
        self.fog_mask_enabled = enable;
    }

    /// `FUN_6f1c3010(vis_word, masked_word, pmask)`（B4.1 / B4.6）：
    /// 4×3 状态矩阵＋中立槽 `0xf000` 恒可见哨兵。
    pub fn eval_state_words(&self, vis_word: u16, masked_word: u16, pmask: u16) -> u32 {
        let row = usize::from(self.fog_mask_enabled) + 2 * usize::from(self.fog_enabled);
        let vis = vis_word | NEUTRAL_VISIBLE_SENTINEL;
        let masked = masked_word & 0x0fff;
        let col = if (vis & pmask) != 0 {
            0
        } else if (pmask & !masked) != 0 {
            1
        } else {
            2
        };
        FOG_STATE_MATRIX_4X3[row][col]
    }

    /// 查询世界坐标 `(x, y)` 对玩家槽 `slot` 的三态值（1=MASKED / 2=FOGGED / 4=VISIBLE）。
    pub fn query_world_state(&self, x: f32, y: f32, slot: i32) -> u32 {
        if !(0..16).contains(&slot) {
            return 0;
        }
        let (col, row) = self.world_to_cell(x, y);
        let idx = row as usize * self.stride + col as usize;
        let pmask = 1_u16 << (slot as u32);
        self.eval_state_words(self.visible_plane[idx], self.masked_plane[idx], pmask)
    }

    pub fn is_visible_to_player(&self, x: f32, y: f32, slot: i32) -> bool {
        self.query_world_state(x, y, slot) == FOG_STATE_VISIBLE
    }

    pub fn is_fogged_to_player(&self, x: f32, y: f32, slot: i32) -> bool {
        self.query_world_state(x, y, slot) == FOG_STATE_FOGGED
    }

    pub fn is_masked_to_player(&self, x: f32, y: f32, slot: i32) -> bool {
        self.query_world_state(x, y, slot) == FOG_STATE_MASKED
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terrain_grid_uses_corner_rectangle_and_padded_stride() {
        let terrain = TerrainRectInput {
            width: 6,
            height: 4,
            origin: Some((-256.0, 384.0)),
        };
        let grid = FogOfWarGrid::from_terrain(terrain).unwrap();
        assert_eq!((grid.width, grid.height, grid.stride), (5, 3, 8));
        assert_eq!((grid.origin_x, grid.origin_y), (-256.0, 384.0));
        assert_eq!(
            (grid.inv_cell_x, grid.inv_cell_y),
            (1.0 / 128.0, 1.0 / 128.0)
        );
        assert_eq!(grid.world_to_cell(256.0, 640.0), (4, 2));
        assert_eq!(grid.masked_plane, vec![0xffff; 24]);
        assert_eq!(grid.visible_plane, vec![0; 24]);
        for incomplete in [
            TerrainRectInput {
                width: 1,
                ..terrain
            },
            TerrainRectInput {
                origin: None,
                ..terrain
            },
        ] {
            assert!(FogOfWarGrid::from_terrain(incomplete).is_none());
        }
    }
}

/// `SetTerrainFogEx` 5 槽写入日志项（B5.6 对拍）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TerrainFogSlotWrite {
    Int(u32, i32),
    F32(u32, f32),
    Color(u32, u32),
}

/// 场景雾状态（`[CWorldFrame+0x334]` 5 槽，`SetTerrainFogEx` / `ResetTerrainFog`，B5.6）。
#[derive(Debug, Clone, PartialEq)]
pub struct TerrainFogState {
    pub style: i32,
    pub z_start: f32,
    pub z_end: f32,
    pub density: f32,
    pub color_argb: u32,
    pub default_style: i32,
    pub default_z_start: f32,
    pub default_z_end: f32,
    pub default_density: f32,
    pub default_color_argb: u32,
    pub write_log: Vec<TerrainFogSlotWrite>,
}

impl Default for TerrainFogState {
    fn default() -> Self {
        Self {
            style: 0,
            z_start: 3000.0,
            z_end: 5000.0,
            density: 0.5,
            color_argb: 0xff00_0000,
            default_style: 0,
            default_z_start: 3000.0,
            default_z_end: 5000.0,
            default_density: 0.5,
            default_color_argb: 0xff00_0000,
            write_log: Vec::new(),
        }
    }
}

impl TerrainFogState {
    /// 打包 ARGB：`0xFF000000 | (trunc(r*255)&0xff)<<16 | (trunc(g*255)&0xff)<<8 | (trunc(b*255)&0xff)`（B5.6）。
    pub fn pack_rgb_argb(r: f32, g: f32, b: f32) -> u32 {
        let cr = (trunc_toward_zero(r * 255.0) as u32) & 0xff;
        let cg = (trunc_toward_zero(g * 255.0) as u32) & 0xff;
        let cb = (trunc_toward_zero(b * 255.0) as u32) & 0xff;
        0xff00_0000 | (cr << 16) | (cg << 8) | cb
    }

    /// `SetTerrainFogEx`（`0x6f1f6bb0`→`FUN_6f36d9b0`，B5.6）：按槽序 `1, 3, 4, 2, 0` 写入。
    pub fn set_ex(
        &mut self,
        style: i32,
        z_start: f32,
        z_end: f32,
        density: f32,
        r: f32,
        g: f32,
        b: f32,
    ) -> u32 {
        let argb = Self::pack_rgb_argb(r, g, b);
        self.style = style;
        self.z_start = z_start;
        self.z_end = z_end;
        self.density = density;
        self.color_argb = argb;
        self.write_log.extend_from_slice(&[
            TerrainFogSlotWrite::Int(1, style),
            TerrainFogSlotWrite::F32(3, z_start),
            TerrainFogSlotWrite::F32(4, z_end),
            TerrainFogSlotWrite::F32(2, density),
            TerrainFogSlotWrite::Color(0, argb),
        ]);
        argb
    }

    /// `ResetTerrainFog`（`0x6f1f30f0`→`FUN_6f36c390`）：恢复 `TerrainZFog/*` 默认 5 槽。
    pub fn reset(&mut self) {
        self.style = self.default_style;
        self.z_start = self.default_z_start;
        self.z_end = self.default_z_end;
        self.density = self.default_density;
        self.color_argb = self.default_color_argb;
    }
}
