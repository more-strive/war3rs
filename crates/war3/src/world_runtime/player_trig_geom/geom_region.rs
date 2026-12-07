//! E-0327 契约 P4：组/点/矩形/区域/荒地几何与空间核（对拍 C1–C8）。
//!
//! - `Rect` 中心：`soft_mul(soft_add(min, max), 0.5f)`；
//! - `SetRect` / `SetRectFromLoc` / `RectFromLoc`：先经 `TerrainDomain::clamp_xy` 钳位至
//!   `[min, max - 32.0f]` 再 `min/max` 折叠；`MoveRectTo` / `MoveRectToLoc`：**不钳位**；
//! - `Region`（4CC `'+rag'`）：格坐标量化 `trunc(floor(flush_div32(soft_sub(v, origin))))`；
//!   `RegionAddRect` / `RegionClearRect` 对 `maxX` 与 `maxY` 各加 `+1`（闭区间包含右/上边界所在格）；
//! - `SetBlightRect`：4 边按 `±64.0f + soft_fmod(128.0f)` 128 格对齐，写寻路位 `0x20`（U3 边界留存）。

use std::collections::{BTreeMap, BTreeSet};

use crate::script_runtime::tick_exec::RectRecord;
use crate::world_runtime::motion_cluster::{flush_div32, normalize_facing};
use crate::world_runtime::softfloat::{soft_add, soft_mul, soft_sub};
use crate::world_runtime::terrain_widget::{floor_bits, trunc_from_bits, TerrainDomain};

/// `CRegion` 4CC 魔数（`'+rag'`，`0x6f1de68f`）。
pub const FOURCC_REGION: u32 = 0x2b61_6772;
/// `CreateRegion` 句柄基（独立分域）。
pub const REGION_HANDLE_BASE: i32 = 0x2F50_0000;
/// `SetBlightRect` 写入共享寻路格网的荒地位（`0x6f472713: mov dl, 0x20`）。
pub const PATHING_BIT_BLIGHT: u8 = 0x20;
/// `[0x6fb593ec]` `0.5f`。
pub const CONST_HALF: f32 = 0.5;
/// `[0x6fbede70]` `128.0f`。
pub const BLIGHT_STEP: f32 = 128.0;
/// `[0x6fbede74]` `64.0f`。
pub const BLIGHT_HALF_STEP: f32 = 64.0;

/// `GetRectCenterX`（`0x6f1e44d0`）：`soft_mul(soft_add(min_x, max_x), 0.5f)`。
#[inline]
pub fn rect_center_x(r: RectRecord) -> f32 {
    soft_mul(soft_add(r.min_x, r.max_x), CONST_HALF)
}

/// `GetRectCenterY`（`0x6f1e4530`）：`soft_mul(soft_add(min_y, max_y), 0.5f)`。
#[inline]
pub fn rect_center_y(r: RectRecord) -> f32 {
    soft_mul(soft_add(r.min_y, r.max_y), CONST_HALF)
}

/// `SetRect` / `SetRectFromLoc` / `RectFromLoc` 公共核（C6.1/C6.2）：
/// 先分别对两端点调用 `0x6f02f150` 钳位至 `[min, max - 32.0f]`，再 `min/max` 折叠。
pub fn clamp_and_fold_rect(
    domain: &TerrainDomain,
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
) -> RectRecord {
    let (cx1, cy1) = domain.clamp_xy(x1, y1);
    let (cx2, cy2) = domain.clamp_xy(x2, y2);
    RectRecord {
        min_y: cy1.min(cy2),
        min_x: cx1.min(cx2),
        max_y: cy1.max(cy2),
        max_x: cx1.max(cx2),
        // 引擎核无销毁态语义（E-0292：请求旗=代理桶承载，非对象字段）——
        // 构造恒 false；SetRect/SetRectFromLoc 分派站从旧记录保留（R137）。
        destroy_requested: false,
    }
}

/// `MoveRectTo` / `MoveRectToLoc` 公共核（`0x6f1f0f60`，C5.1/C5.2）：
/// 按 `dx = new_x - center_x`、`dy = new_y - center_y` 平移 4 边，**不做地图边界钳位**。
pub fn move_rect_to(r: RectRecord, new_x: f32, new_y: f32) -> RectRecord {
    let dx = soft_sub(new_x, rect_center_x(r));
    let dy = soft_sub(new_y, rect_center_y(r));
    RectRecord {
        min_y: soft_add(r.min_y, dy),
        min_x: soft_add(r.min_x, dx),
        max_y: soft_add(r.max_y, dy),
        max_x: soft_add(r.max_x, dx),
        // 平移核变换原记录——销毁请求旗天然携带（E-0292 R137：MoveRectTo 族
        // 不清代理桶请求位）。
        destroy_requested: r.destroy_requested,
    }
}

/// `Region` 单轴格量化（`0x6f042840`）：`trunc(floor(flush_div32(soft_sub(v, origin))))`。
#[inline]
fn quantize_region_axis(v: f32, origin: f32) -> i32 {
    let rel = soft_sub(v, origin);
    let div32 = flush_div32(rel.to_bits());
    trunc_from_bits(floor_bits(div32))
}

/// `Region` 2D 格坐标量化 `(gx, gy)`（C7.1–C7.3）。
#[inline]
pub fn world_to_region_cell(x: f32, y: f32, map_min_x: f32, map_min_y: f32) -> (i32, i32) {
    (
        quantize_region_axis(x, map_min_x),
        quantize_region_axis(y, map_min_y),
    )
}

/// `RegionAddRect` / `RegionClearRect` 格范围（`0x6f041cbd`/`0x6f041cca`，C7.4/C7.5）：
/// 返回半开区间 `(col0, row0, col1, row1)`，其中 `col1 = qx(max_x) + 1`、`row1 = qy(max_y) + 1`。
pub fn region_rect_cell_bounds(
    r: RectRecord,
    map_min_x: f32,
    map_min_y: f32,
) -> (i32, i32, i32, i32) {
    let (c0, r0) = world_to_region_cell(r.min_x, r.min_y, map_min_x, map_min_y);
    let (c1, r1) = world_to_region_cell(r.max_x, r.max_y, map_min_x, map_min_y);
    (c0, r0, c1.saturating_add(1), r1.saturating_add(1))
}

/// `SetBlightRect` 单轴 128 格对齐（`0x6f472530`，C8.1）：
/// `adj = (v >= 0) ? +64.0 : -64.0; t = soft_add(v, adj); soft_sub(t, soft_fmod(t, 128.0))`。
#[inline]
pub fn align_blight_coord(v: f32) -> f32 {
    let adj = if v >= 0.0 {
        BLIGHT_HALF_STEP
    } else {
        -BLIGHT_HALF_STEP
    };
    let t = soft_add(v, adj);
    let rem = normalize_facing(t, BLIGHT_STEP);
    soft_sub(t, rem)
}

/// `SetBlightRect` 4 边对齐 `[min_y, min_x, max_y, max_x]`（与 `CRect` 布局及 C8.1 一致）。
pub fn align_blight_rect(r: RectRecord) -> [f32; 4] {
    [
        align_blight_coord(r.min_y),
        align_blight_coord(r.min_x),
        align_blight_coord(r.max_y),
        align_blight_coord(r.max_x),
    ]
}

/// 区域对象（`CRegion`，4CC `'+rag'`）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RegionRecord {
    pub handle: i32,
    /// 已纳入格 `(col, row)`。
    pub cells: BTreeSet<(i32, i32)>,
    /// `RemoveRegion` 走 `vt+0x5c`（E-0292 延迟解除请求槽）。
    pub destroy_requested: bool,
}

/// `SetBlightRect` 写操作日志条目（C8.1 对拍＋U3 视觉刷新边界＋E-0278 增补
/// （JGAP-EV）§Q5 本体升级，2026-12-07 JGAP-Q6-W）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlightWriteRecord {
    pub player_slot: i32,
    /// 玩家掩码（本体 0x6f1f406e..0x6f1f4081：slot byte→`1u16<<(slot&31)`
    /// movzx——刷写原语 value 实参；[`crate::world_runtime::player_trig_geom::
    /// blight_core::blight_slot_mask`] 形）。
    pub player_mask: u32,
    /// 对齐后的 `[min_y, min_x, max_y, max_x]`。
    pub aligned_rect: [f32; 4],
    /// 固定寻路位 `0x20`（`0x6f472713: mov dl, 0x20`）。
    pub path_bit: u8,
    pub add_blight: bool,
    /// 布防门控（`0x6f47276a: test eax,eax; je`——add≠0 才布防
    /// `0x6f02f3f0(0x4fb0000, callback 0x6f472880)`；消费域＝事件系统沿留）。
    pub event_armed: bool,
    /// 刷写原语钳后格界 `[x0, y0, x1, y1]`（`0x6f473a70` cells_clamped——
    /// 负→0、上界 [W-1]/[H-1]；记录面，格效果沿既有 C8.1 round 口径）。
    pub brush_cells: [i32; 4],
}

/// P4 几何/区域/荒地/高度采样扩展仓库。
#[derive(Debug, Clone, Default)]
pub struct GeomRegionStore {
    pub regions: BTreeMap<i32, RegionRecord>,
    pub next_region_handle: i32,
    /// 可选区域格网裁剪边界 `(min_col, min_row, max_col, max_row)`（`prox+0x54`，`None` 时不额外裁剪）。
    pub region_grid_bounds: Option<(i32, i32, i32, i32)>,
    /// `SetBlightRect` 对齐写记录与荒地 128 格集合。
    pub blight_log: Vec<BlightWriteRecord>,
    /// 荒地 128 格玩家掩码格网（BLIGHT-W2 R160 C-B2 升级：引擎 blight/雾
    /// 格网 u16 cell 位型稀疏承载——值=玩家位 OR 形〔bit15 业务名沿留、产品
    /// 恒 0〕；置位 `|=mask` 多玩家位共存、清除 `&=0x8000` 清全部玩家位；
    /// 空掩码删条目。只写域——真值面=共享寻路格网 bit 0x20）。
    pub blight_cells: BTreeMap<(i32, i32), u16>,
    /// `0x6f473a70` 刷写原语站记录（SetBlightRect 升级域；SetBlightLoc 臂
    /// 刷写面经 blight_loc_log 承载——行填 callee 体未逐＝行站实参记录）。
    pub blight_brush_log: Vec<crate::world_runtime::player_trig_geom::blight_core::BlightBrushCall>,
    /// `FUN_6f472160` SetBlightLoc 写方核站级转录记录（E-0278 增补（JGAP-EV）
    /// §Q5＋JGAP-Q6-W 补录；tile 核体未逐＝依赖接口登记）。
    pub blight_loc_log:
        Vec<crate::world_runtime::player_trig_geom::blight_core::BlightLocWriteRecord>,
    /// `GetLocationZ` 显式地形高度采样表（键 = `(x.to_bits(), y.to_bits())`，优先于默认 0.0）。
    pub terrain_z_samples: BTreeMap<(u32, u32), f32>,
    /// `GetLocationZ` 显式可行走装饰物高度表（`Some(z)` 时取 `max(terrain_z, z)`）。
    pub walkable_z_samples: BTreeMap<(u32, u32), f32>,
    /// 若无逐点注入，可选固定测试回调值（`None` 时回落地形格或 0.0f）。
    pub default_terrain_z: Option<f32>,
    pub default_walkable_z: Option<f32>,
}

impl GeomRegionStore {
    pub fn new() -> Self {
        Self {
            next_region_handle: REGION_HANDLE_BASE,
            ..Self::default()
        }
    }

    pub fn create_region(&mut self) -> i32 {
        let h = self.next_region_handle;
        self.next_region_handle = self.next_region_handle.wrapping_add(1);
        self.regions.insert(
            h,
            RegionRecord {
                handle: h,
                cells: BTreeSet::new(),
                destroy_requested: false,
            },
        );
        h
    }

    pub fn remove_region(&mut self, handle: i32) -> bool {
        if let Some(r) = self.regions.get_mut(&handle) {
            r.destroy_requested = true;
            true
        } else {
            false
        }
    }

    #[inline]
    fn cell_in_bounds(&self, col: i32, row: i32) -> bool {
        match self.region_grid_bounds {
            Some((c0, r0, c1, r1)) => col >= c0 && col < c1 && row >= r0 && row < r1,
            None => true,
        }
    }

    pub fn set_cell(
        &mut self,
        handle: i32,
        x: f32,
        y: f32,
        map_min_x: f32,
        map_min_y: f32,
        add: bool,
    ) -> Option<(i32, i32)> {
        let cell = world_to_region_cell(x, y, map_min_x, map_min_y);
        if !self.cell_in_bounds(cell.0, cell.1) {
            return None;
        }
        let rec = self.regions.get_mut(&handle)?;
        if add {
            rec.cells.insert(cell);
        } else {
            rec.cells.remove(&cell);
        }
        Some(cell)
    }

    pub fn set_rect(
        &mut self,
        handle: i32,
        rect: RectRecord,
        map_min_x: f32,
        map_min_y: f32,
        add: bool,
    ) -> usize {
        let (mut c0, mut r0, mut c1, mut r1) = region_rect_cell_bounds(rect, map_min_x, map_min_y);
        if let Some((bc0, br0, bc1, br1)) = self.region_grid_bounds {
            c0 = c0.max(bc0);
            r0 = r0.max(br0);
            c1 = c1.min(bc1);
            r1 = r1.min(br1);
        }
        if c0 >= c1 || r0 >= r1 {
            return 0;
        }
        // 防极端非真实大矩形在单测中无限循环（游戏标准地图上限 512×512 格×4）。
        let max_span = 4096_i32;
        if c1.saturating_sub(c0) > max_span || r1.saturating_sub(r0) > max_span {
            return 0;
        }
        let Some(rec) = self.regions.get_mut(&handle) else {
            return 0;
        };
        let mut touched = 0usize;
        for row in r0..r1 {
            for col in c0..c1 {
                if add {
                    rec.cells.insert((col, row));
                } else {
                    rec.cells.remove(&(col, row));
                }
                touched += 1;
            }
        }
        touched
    }

    pub fn is_point_in_region(
        &self,
        handle: i32,
        x: f32,
        y: f32,
        map_min_x: f32,
        map_min_y: f32,
    ) -> bool {
        let Some(rec) = self.regions.get(&handle) else {
            return false;
        };
        let cell = world_to_region_cell(x, y, map_min_x, map_min_y);
        rec.cells.contains(&cell)
    }

    /// `GetLocationZ`（`0x6f1e3280 -> 0x6f6320b0`，C3.1..C3.3）：`max(terrain_z, walkable_z)`。
    pub fn query_location_z(&self, x: f32, y: f32) -> f32 {
        let key = (x.to_bits(), y.to_bits());
        let terrain_z = self
            .terrain_z_samples
            .get(&key)
            .copied()
            .or(self.default_terrain_z)
            .unwrap_or(0.0);
        let walkable = self
            .walkable_z_samples
            .get(&key)
            .copied()
            .or(self.default_walkable_z);
        match walkable {
            Some(wz) if wz > terrain_z => wz,
            _ => terrain_z,
        }
    }

    /// `SetBlightRect`（`0x6f1f4030 -> 0x6f472530`，C8.1＋E-0278 增补
    /// （JGAP-EV）§Q5 本体升级：mask=刷写 value 实参、布防仅 add≠0
    /// （`0x6f47276a: test eax,eax; je`）、刷写原语 `0x6f473a70` 站记录）。
    /// `grid_wh`＝寻路格网界（宿主供给——刷写原语钳形）。
    pub fn apply_blight_rect(
        &mut self,
        player_slot: i32,
        player_mask: u32,
        rect: RectRecord,
        add_blight: bool,
        grid_wh: (i32, i32),
    ) -> BlightWriteRecord {
        let aligned = align_blight_rect(rect);
        // 刷写原语站记录（格量化沿既有 C8.1 round 口径——0x6f1ce680 网格
        // 对象原点/缩放未取，不混改格效果；钳形＝blight_brush_6f473a70 单源）。
        let qx = |v: f32| (v / BLIGHT_STEP).round() as i32;
        let brush = crate::world_runtime::player_trig_geom::blight_core::blight_brush_6f473a70(
            grid_wh,
            add_blight,
            player_mask,
            [
                qx(aligned[1]),
                qx(aligned[0]),
                qx(aligned[3]),
                qx(aligned[2]),
            ],
        );
        let brush_cells = brush.cells_clamped;
        self.blight_brush_log.push(brush);
        let rec = BlightWriteRecord {
            player_slot,
            player_mask,
            aligned_rect: aligned,
            path_bit: PATHING_BIT_BLIGHT,
            add_blight,
            event_armed: add_blight,
            brush_cells,
        };
        self.blight_log.push(rec);

        let y0 = (aligned[0] / BLIGHT_STEP).round() as i32;
        let x0 = (aligned[1] / BLIGHT_STEP).round() as i32;
        let y1 = (aligned[2] / BLIGHT_STEP).round() as i32;
        let x1 = (aligned[3] / BLIGHT_STEP).round() as i32;
        if x1.saturating_sub(x0) <= 1024 && y1.saturating_sub(y0) <= 1024 {
            // C-B2 掩码形（R160 FUN_6f2332d0/6f2334f0 per-cell 值语义）。
            let mask16 = player_mask as u16;
            for gy in y0..y1 {
                for gx in x0..x1 {
                    if add_blight {
                        *self.blight_cells.entry((gx, gy)).or_insert(0) |= mask16;
                    } else if let Some(e) = self.blight_cells.get_mut(&(gx, gy)) {
                        *e &= 0x8000;
                        if *e == 0 {
                            self.blight_cells.remove(&(gx, gy));
                        }
                    }
                }
            }
        }
        rec
    }
}
