//! 运行期通行格网读写（E-0314 契约 T2；Q2 2304 次 Set＋1152 次 Is 全闭）。
//!
//! 直接操作 [`PathGrid`] 同构格数组（高字节＝阻挡掩码，低 24 位＝连通域覆盖链下标），
//! 与已落码 A\* 寻路内核（[`crate::world_runtime::motion_pathfind`]）共享同一份格数据。
//! `IsTerrainPathable` 的引擎极性与名称相反：**被阻挡返回 `true`**。

use crate::world_runtime::motion_pathfind::{PathGrid, CELL_OVERLAY_EMPTY, CELL_TAG_MASK};
use crate::world_runtime::softfloat::soft_sub;

use super::{div32_trick, floor_bits, trunc_from_bits};

/// `IsTerrainPathable` JASS 入口。
pub const FN_IS_TERRAIN_PATHABLE: u32 = 0x6F1E_8440;
/// `SetTerrainPathable` JASS 入口。
pub const FN_SET_TERRAIN_PATHABLE: u32 = 0x6F1F_6C60;
/// `pathingtype`→位掩码跳表体 `FUN_6f1e3be0`。
pub const FN_PATHING_MASK: u32 = 0x6F1E_3BE0;
/// 通行格写核 `FUN_6f030690`。
pub const FN_SET_PATH_CELL: u32 = 0x6F03_0690;
/// 通行格查询核 `FUN_6f030d70`。
pub const FN_IS_PATH_CELL: u32 = 0x6F03_0D70;

/// 跳转表 `0x6f1e3c18` 八项（`ANY=0..AMPHIBIOUSPATHING=7`，无符号 `>7 → 0`）。
pub const PATHING_MASK_TABLE: [u8; 8] = [0xFF, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80];

/// `FUN_6f1e3be0`：`pathingtype` → 高字节阻挡位掩码。
#[inline]
pub const fn pathing_mask(pathing_type: i32) -> u8 {
    let u = pathing_type as u32;
    if u <= 7 {
        PATHING_MASK_TABLE[u as usize]
    } else {
        0
    }
}

/// `FUN_6f030690` / `FUN_6f030d70` 坐标→通行格坐标：`floor((coord - min) / 32)`。
#[inline]
pub fn pathing_cell_of(x: f32, y: f32, min_x: f32, min_y: f32) -> (i32, i32) {
    let fx = div32_trick(soft_sub(x, min_x).to_bits());
    let fy = div32_trick(soft_sub(y, min_y).to_bits());
    (
        trunc_from_bits(floor_bits(fx)),
        trunc_from_bits(floor_bits(fy)),
    )
}

/// `SetTerrainPathable@0x6f1f6c60 → FUN_6f030690`：
/// - `flag == false` → 高字节**置位**（阻挡）；
/// - `flag == true` → 高字节**清位**（可通行）；
/// - 低 24 位覆盖链下标原样保留；越界返 `None`。
pub fn set_terrain_pathable(
    grid: &mut PathGrid,
    min_x: f32,
    min_y: f32,
    x: f32,
    y: f32,
    pathing_type: i32,
    flag: bool,
) -> Option<(u32, u32, u8)> {
    let mask = pathing_mask(pathing_type);
    let (col_i, row_i) = pathing_cell_of(x, y, min_x, min_y);
    let col = col_i as u32;
    let row = row_i as u32;
    if col >= grid.width() || row >= grid.height() {
        return None;
    }
    let old = grid.get_cell(col, row)?;
    let mask_hi = u32::from(mask) << 24;
    let new_hi = if !flag {
        (old & CELL_TAG_MASK) | mask_hi
    } else {
        (old & !mask_hi) & CELL_TAG_MASK
    };
    let updated = (old & CELL_OVERLAY_EMPTY) | new_hi;
    grid.set_cell(col, row, updated);
    Some((col, row, mask))
}

/// `IsTerrainPathable@0x6f1e8440 → FUN_6f030d70`（**反转极性：阻挡返 `true`**）。
///
/// 返回 `(is_blocked, out_of_bounds)`：
/// - 越界返 `(true, true)` 并置 `*blocked_d0 = true`；
/// - 查询期间 `*query_d4` 暂置 `1`、返回前恢复原值；
/// - 低 24 位对象链在本通道永不判阻挡（查询掩码全在 bits 24..31）。
#[allow(clippy::too_many_arguments)]
pub fn is_terrain_pathable(
    grid: &PathGrid,
    min_x: f32,
    min_y: f32,
    x: f32,
    y: f32,
    pathing_type: i32,
    blocked_d0: &mut bool,
    query_d4: &mut u32,
) -> (bool, bool) {
    let saved_d4 = *query_d4;
    *query_d4 = 1;
    let mask = pathing_mask(pathing_type);
    let (col_i, row_i) = pathing_cell_of(x, y, min_x, min_y);
    let col = col_i as u32;
    let row = row_i as u32;
    if col >= grid.width() || row >= grid.height() {
        *blocked_d0 = true;
        *query_d4 = saved_d4;
        return (true, true);
    }
    let cell = grid.get_cell(col, row).unwrap_or(0);
    let blocked = (cell & (u32::from(mask) << 24) & CELL_TAG_MASK) != 0;
    *blocked_d0 = blocked;
    *query_d4 = saved_d4;
    (blocked, false)
}
