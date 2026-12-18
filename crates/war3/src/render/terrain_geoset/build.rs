// ── 构建体 ──

use super::*;

/// 构建输入（未闭合域全部显式）。
#[derive(Debug, Clone, Copy)]
pub struct GeosetBuildInput<'a> {
    /// 角记录网格。
    pub grid: &'a CornerGrid,
    /// 地面 tile 表（下标=表序）。
    pub tiles: &'a [GroundTileRow],
    /// 逐格特殊格谓词值（`FUN_6f72d060`；行主序 `(cols−1)×(rows−1)`）。
    pub special_cells: &'a [bool],
    /// UV 参数移位（`ctx+0x960 & 0x1f`；`P=0x40>>shift`）。
    pub uv_shift: u32,
}

/// 构建错误面。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeosetBuildError {
    /// 角记录网格不变量。
    Grid(CornerGridError),
    /// special_cells 长度≠格数。
    SpecialLen { got: usize, expect: usize },
}

impl std::fmt::Display for GeosetBuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Grid(e) => write!(f, "角记录网格：{e}"),
            Self::SpecialLen { got, expect } => {
                write!(f, "特殊格谓词长度 {got}≠格数 {expect}")
            }
        }
    }
}

impl std::error::Error for GeosetBuildError {}

/// 游程条目（`AUTerrainGeosetLayer` 0x1c：`{+0 纹理,+4 字节 tile 号,+0xc 游程
/// 长,+0x10 线性格序,+0x18 槽号}`）。
#[derive(Debug, Clone, PartialEq)]
pub struct GeosetEntry {
    /// 纹理对象（首项）。
    pub texture: CellTexture,
    /// tile 号字节（首项）。
    pub tile_no: u8,
    /// 游程格（排序后序）。
    pub cells: Vec<(u32, u32)>,
    /// 线性格序 `(y−y0)·w+(x−x0)`（`FUN_6f740cb0` 取块级槽子集用）。
    pub linear: Vec<u32>,
    /// 条目槽号。
    pub slot: u32,
}

/// 块 geoset（`AUTerrainModel`：块级槽+游程条目）。
#[derive(Debug, Clone, PartialEq)]
pub struct BlockGeoset {
    /// 块列/行。
    pub col: u32,
    /// 块行。
    pub row: u32,
    /// 块格域 `(x0, x1, y0, y1)`。
    pub bounds: (u32, u32, u32, u32),
    /// 块级槽号。
    pub slot: u32,
    /// 块级索引数（`TerrainModel+0x80`——水面带块级 quad 的 `FUN_6f737500`
    /// 门；纹理源 `+0x78` 写方未证=Unsupported）。
    pub water_index_count: u32,
    /// 游程条目（分组序）。
    pub entries: Vec<GeosetEntry>,
}

/// 一次发射（`FUN_6f7377b0(条目, fmt, flush=1)`：批发射+`FUN_6f705090`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GeosetEmission {
    /// 块下标。
    pub block: u32,
    /// 条目下标（块内）。
    pub entry: u32,
    /// 槽号。
    pub slot: u32,
    /// fmt（首条目 0/后续 2——`FUN_6f737860`）。
    pub fmt: u8,
    /// 世界透视相机下剔除背面，用于悬崖主体。
    pub cull_back_faces_in_world: bool,
    /// 绘制 mode（ECX=3→GL_TRIANGLES）。
    pub mode: u32,
    /// 统计槽（实参 0）。
    pub stat: u32,
    /// 纹理。
    pub texture: CellTexture,
    /// 顶点数（`cell+0x10`）。
    pub vertex_count: u32,
    /// 索引数（`cell+0x40`）。
    pub index_count: u32,
}

/// Terrain geoset 构建产物（全图）。
#[derive(Debug, Clone, PartialEq)]
pub struct TerrainGeoset {
    /// 格列/行数（=cols−1/rows−1）。
    pub cell_cols: u32,
    /// 格行数。
    pub cell_rows: u32,
    /// UV 参数 P。
    pub p: u32,
    /// 全部 0x4c 槽（下标=槽号=构建序）。
    pub slots: Vec<SlotGeoset>,
    /// 块（行主序）。
    pub blocks: Vec<BlockGeoset>,
    /// 发射清单（`FUN_6f7376e0` 序：逐块 `FUN_6f737860` 逐条目）。
    pub emissions: Vec<GeosetEmission>,
    /// 特殊格计数（输入谓词为真的格数——其 cliff/water 带呈现=Unsupported）。
    pub special_cell_count: u32,
}

impl TerrainGeoset {
    /// 发射下标范围（`draw_range` 入参域）。
    pub fn emission_range(&self) -> std::ops::Range<usize> {
        0..self.emissions.len()
    }
}

/// FUN_6f72a230×块（装载后 `FUN_6f72ee30`→`FUN_6f72f1e0` 对全部块构建；
/// `FUN_6f718400` 同批）＋发射清单（`FUN_6f7376e0`/`FUN_6f737860`）。
///
/// 逐块：块级槽（分配+整矩形索引+位置/法线+块级 UV/索引）→4×4 窗 CellInfo
/// 收集→qsort→按纹理连续相等分组→逐游程 `FUN_6f72a590`（线性序/索引/UV；
/// **位置/法线零填**）→块尾 `FUN_6f740da0` 级联（逐条目 `FUN_6f740cb0`
/// 自块级槽拷位置/法线——w43① 契约 1 重排对齐引擎序）→`FUN_6f737860`
/// 发射（首条目 fmt=0）。
pub fn build_terrain_geoset(
    input: &GeosetBuildInput<'_>,
) -> Result<TerrainGeoset, GeosetBuildError> {
    let grid = input.grid;
    let cells_x = grid.cols - 1;
    let cells_y = grid.rows - 1;
    let expect = (cells_x as usize) * (cells_y as usize);
    if input.special_cells.len() != expect {
        return Err(GeosetBuildError::SpecialLen {
            got: input.special_cells.len(),
            expect,
        });
    }
    let is_special =
        |x: u32, y: u32| input.special_cells[y as usize * cells_x as usize + x as usize];
    let p = 0x40u32 >> (input.uv_shift & 0x1f);
    let (block_cols, block_rows) = block_grid(grid.cols, grid.rows);
    let mut out = TerrainGeoset {
        cell_cols: cells_x,
        cell_rows: cells_y,
        p,
        slots: Vec::new(),
        blocks: Vec::new(),
        emissions: Vec::new(),
        special_cell_count: input.special_cells.iter().filter(|&&s| s).count() as u32,
    };
    for row in 0..block_rows {
        for col in 0..block_cols {
            let bounds = block_bounds(grid.cols, grid.rows, col, row);
            let (x0, x1, y0, _) = bounds;
            let w = x1 - x0;
            // 块级槽：FUN_6f72a230 首段（分配+整矩形索引）+FUN_6f740ac0+FUN_6f718400。
            let mut block_slot = block_positions(grid, bounds);
            let (block_uv, water_index) = block_level_uv(bounds, &is_special);
            block_slot.uvs = block_uv;
            // 槽号=构建序：块级槽号先占（FUN_6f72a230 首段分配），条目槽随后
            // （先压占位空槽，条目槽建完后原位替换为块级槽本体）。
            let block_slot_no = out.slots.len() as u32;
            out.slots.push(SlotGeoset {
                positions: Vec::new(),
                normals: Vec::new(),
                uvs: Vec::new(),
                indices: Vec::new(),
            });
            // FUN_6f729b80→qsort。
            let mut infos = collect_cell_infos(grid, input.tiles, &is_special, x0, y0);
            infos.sort_unstable_by(compare_cell_info);
            // 按 +8（纹理对象）连续相等分组（FUN_6f72a230 主环）。
            let mut entries = Vec::new();
            let mut i = 0usize;
            while i < infos.len() {
                let texture = infos[i].texture;
                let start = i;
                while i < infos.len() && infos[i].texture == texture {
                    i += 1;
                }
                let run = &infos[start..i];
                let n = run.len();
                // FUN_6f72a590。
                let mut slot = SlotGeoset {
                    positions: vec![[0.0; 3]; n * 4],
                    normals: vec![[0.0; 3]; n * 4],
                    uvs: vec![[0.0; 2]; n * 4],
                    indices: Vec::with_capacity(n * 6),
                };
                let mut cells = Vec::with_capacity(n);
                let mut linear = Vec::with_capacity(n);
                for (k, item) in run.iter().enumerate() {
                    // asm：(item.y−y0)·w+(item.x−x0)。
                    linear.push((item.y - y0) * w + (item.x - x0));
                    cells.push((item.x, item.y));
                    for &pat in &INDEX_PATTERN {
                        slot.indices.push(pat + (k as u16) * 4);
                    }
                    for (kk, &c) in UV_CORNER_ORDER.iter().enumerate() {
                        let (dx, dy) = (CORNER_DX[c], CORNER_DY[c]);
                        slot.uvs[k * 4 + kk] = [uv_u(p, item.flags, dx), uv_v(p, item.flags, dy)];
                    }
                }
                let slot_no = out.slots.len() as u32;
                out.slots.push(slot);
                entries.push(GeosetEntry {
                    texture,
                    tile_no: run[0].tile_no,
                    cells,
                    linear,
                    slot: slot_no,
                });
            }
            out.slots[block_slot_no as usize] = block_slot;
            // FUN_6f740da0 级联（w43① 契约 1）：逐游程条目 FUN_6f740cb0——
            // 条目槽位置/法线=块级槽（FUN_6f740ac0 产）按线格序拷贝；内联
            // 条目带=InlineEntryBand 不产。
            for e in &entries {
                let (positions, normals) =
                    entry_slot_copy(&out.slots[block_slot_no as usize], &e.linear);
                let slot = &mut out.slots[e.slot as usize];
                slot.positions = positions;
                slot.normals = normals;
            }
            // FUN_6f737860：逐条目 FUN_6f7377b0(fmt=(i≠0)?2:0, flush=1)。
            let block_no = out.blocks.len() as u32;
            for (entry_no, e) in entries.iter().enumerate() {
                let slot = &out.slots[e.slot as usize];
                if slot.index_count() == 0 {
                    continue; // FUN_6f7377b0：cell+0x40==0 即退。
                }
                out.emissions.push(GeosetEmission {
                    block: block_no,
                    entry: entry_no as u32,
                    slot: e.slot,
                    fmt: if entry_no != 0 { 2 } else { 0 },
                    cull_back_faces_in_world: false,
                    mode: 3,
                    stat: 0,
                    texture: e.texture,
                    vertex_count: slot.vertex_count(),
                    index_count: slot.index_count(),
                });
            }
            out.blocks.push(BlockGeoset {
                col,
                row,
                bounds,
                slot: block_slot_no,
                water_index_count: water_index.len() as u32,
                entries,
            });
        }
    }
    Ok(out)
}
