//! w3e → 地形绘制输入·网格层（E-0212 刀15 消费；纯数据零 wgpu）。
//!
//! **证据闭合的绘制子集**（本层产物边界）：v≥11 tile 格网拓扑（w×h 单元，
//! 宽高=头域读侧原值）+ 每 tile 证据闭合属性（7B 记录的引擎处置面：
//! `ground14`=rec[0]、`rec3_flags`=rec[3] 位重构、level nibble=rec[2] 低
//! 4 位〔钳制前〕、byte9/byte10 引擎直存）。产物是**结构化绘制输入**
//! （离屏可全量验证的顶点/索引流），不是地形视觉——纹理/悬崖/水面/
//! 高度/相机全未证，见下。
//!
//! 工程绑定（原版未证处，不冒充原版行为）：
//! 1. [`TileLayout`]——线性 idx → (列,行) 映射。E-0212 刀15 明示「行/列
//!    映射=消费端问题 UNPROVEN」（引擎仅在 rec[1] 低 18 位打 idx），故
//!    **由调用方显式声明**，本层两种绑定同构支持、不缺省不默认。
//! 2. 单元角序 (x,y)/(x+1,y)/(x+1,y+1)/(x,y+1) + 双三角切分
//!    `[0,1,2, 0,2,3]`——与 UI quad 索引模板（E-0224③，FUN_6f0d9180
//!    角序）同形，但该证据属 UI 面，此处仅作切分约定，不引证。
//! 3. 坐标=tile 格点单位（u32 格网原值 f32 化）；世界单位比例/轴向朝向
//!    （何者为北）/相机投影均未取证——不缩放、不翻轴。
//! 4. 索引 u32：六语料四图 4×w×h > 65535（如 LostTemple 161×161 →
//!    103,684 顶点），u16 域单批不够；分段策略归未来 GPU 消费层。
//!
//! 显式拒绝（不猜不冒充）：
//! - v<11：旧版 tile stride UNPROVEN（FUN_6f7438d0 在库无旧版语料）→
//!   [`TerrainMeshError::VersionBelowV11`]。
//! - 无 UV/无纹理 id/无颜色：ground 下标 → 纹理文件 → UV 链路未取证
//!   （tileset 字母路径 FUN_6f72f640/逐 id 装载 FUN_6f713e40 仅到「引擎
//!   装载路径入参」粒度）；不生成占位 UV、不用纯色方块冒充地形。

use super::terrain::{engine_rec3_flags, TerrainRenderData};

/// 线性 idx → (列,行) 映射绑定（工程绑定 1；引擎映射 UNPROVEN）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileLayout {
    /// 行主序：idx = 行×width + 列（宽=width）。
    RowMajor,
    /// 列主序：idx = 列×height + 行（高=height）。
    ColumnMajor,
}

/// 单元格坐标（tile 格点单位；轴朝向未证＝工程绑定 3）。
pub fn cell_of_index(idx: usize, width: u32, height: u32, layout: TileLayout) -> (u32, u32) {
    match layout {
        TileLayout::RowMajor => ((idx % width as usize) as u32, (idx / width as usize) as u32),
        TileLayout::ColumnMajor => (
            (idx / height as usize) as u32,
            (idx % height as usize) as u32,
        ),
    }
}

/// 地形网格顶点（每 tile 四角各一，属性随 tile 重复——无共享角点歧义）。
///
/// 进入本结构的字段全部证据闭合（E-0212 刀15 事实③）；`x/y` 为格点坐标
/// （工程绑定 3）。无 UV/颜色/纹理槽——链路未证不占位。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TerrainVertex {
    pub x: f32,
    pub y: f32,
    /// tile ground 下标（short_a & 0x3fff = rec[0]）。
    pub ground14: u16,
    /// 引擎 rec[3] 位重构（见 [`engine_rec3_flags`]）。
    pub rec3_flags: u16,
    /// level nibble（rec[2] 低 4 位；引擎运行期钳制前值）。
    pub level_nibble: u8,
    /// byte9 引擎直存。
    pub byte9: u8,
    /// byte10 引擎直存（覆盖引擎默认 0xf0）。
    pub byte10: u8,
}

/// 地形网格（结构化绘制输入；顶点序=tile 序×四角、索引序=单元序×6）。
#[derive(Debug, Clone, PartialEq)]
pub struct TerrainMesh {
    /// 构建时声明的布局绑定（消费方须原样携带；映射证据未闭合）。
    pub layout: TileLayout,
    pub width: u32,
    pub height: u32,
    pub vertices: Vec<TerrainVertex>,
    pub indices: Vec<u32>,
}

/// 网格生成错误面。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TerrainMeshError {
    /// v<11 旧版 tile stride UNPROVEN（无语料），拒绝生成（不猜）。
    VersionBelowV11 { got: u32 },
    /// 格网为空（宽或高为 0；`TerrainRenderData` 构造面已拦，防御复检）。
    DimsZero { width: u32, height: u32 },
}

impl std::fmt::Display for TerrainMeshError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::VersionBelowV11 { got } => {
                write!(f, "版本 {got}<11：旧版 tile stride UNPROVEN，拒绝生成")
            }
            Self::DimsZero { width, height } => write!(f, "格网为空 w={width} h={height}"),
        }
    }
}

impl std::error::Error for TerrainMeshError {}

/// 生成地形网格（确定性：同输入同输出，无哈希容器）。
///
/// 每 tile 四顶点（角序=工程绑定 2）+ 六索引（两三角）。tile 属性按
/// 引擎处置面写入全部四角；`tail10`/tileset 域不进入顶点（纹理链路
/// 未证，保留在 [`TerrainRenderData`] 供后续刀消费）。
pub fn build_terrain_mesh(
    data: &TerrainRenderData,
    layout: TileLayout,
) -> Result<TerrainMesh, TerrainMeshError> {
    if data.version < 11 {
        return Err(TerrainMeshError::VersionBelowV11 { got: data.version });
    }
    if data.width == 0 || data.height == 0 {
        return Err(TerrainMeshError::DimsZero {
            width: data.width,
            height: data.height,
        });
    }
    let cells = data.tile_count();
    debug_assert_eq!(data.tiles.len(), cells, "结构层不变量：tile 数=w×h");
    let mut vertices = Vec::with_capacity(cells * 4);
    let mut indices = Vec::with_capacity(cells * 6);
    for (idx, tile) in data.tiles.iter().take(cells).enumerate() {
        let (col, row) = cell_of_index(idx, data.width, data.height, layout);
        let (x, y) = (col as f32, row as f32);
        let attrs = (
            tile.ground14(),
            engine_rec3_flags(tile),
            tile.level_nibble(),
            tile.byte9,
            tile.byte10,
        );
        let base = vertices.len() as u32;
        for (cx, cy) in [(x, y), (x + 1.0, y), (x + 1.0, y + 1.0), (x, y + 1.0)] {
            vertices.push(TerrainVertex {
                x: cx,
                y: cy,
                ground14: attrs.0,
                rec3_flags: attrs.1,
                level_nibble: attrs.2,
                byte9: attrs.3,
                byte10: attrs.4,
            });
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    Ok(TerrainMesh {
        layout,
        width: data.width,
        height: data.height,
        vertices,
        indices,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mapload::W3eTileV11;

    fn v11_data(w: u32, h: u32, tiles: Vec<W3eTileV11>) -> TerrainRenderData {
        let n = w as usize * h as usize;
        let tiles_offset = 69usize;
        TerrainRenderData {
            version: 11,
            width: w,
            height: h,
            tileset_letter: b'L',
            tileset_flag: 0,
            tileset_ids: vec![],
            ref_ids: vec![],
            tail10: Some((0, 0)),
            tiles,
            tiles_offset,
            source_len: tiles_offset + 7 * n,
            source_consumed: tiles_offset + 7 * n,
        }
    }

    fn tile(sa: u16, sb: u16, f: u8) -> W3eTileV11 {
        W3eTileV11 {
            short_a: sa,
            short_b: sb,
            flag_byte: f,
            byte9: 1,
            byte10: 2,
        }
    }

    #[test]
    fn mesh_counts_and_attributes() {
        let data = v11_data(3, 2, vec![tile(0x2001, 0x4001, 0x85); 6]);
        let mesh = build_terrain_mesh(&data, TileLayout::RowMajor).unwrap();
        assert_eq!(mesh.vertices.len(), 24);
        assert_eq!(mesh.indices.len(), 36);
        // idx 0 → (0,0)：角序+属性随角。
        let v = &mesh.vertices[0];
        assert_eq!((v.x, v.y), (0.0, 0.0));
        assert_eq!(v.ground14, 0x2001 & 0x3fff);
        assert_eq!(v.rec3_flags, 0x80 | 0x40); // short_b bit14 + flag bit7
        assert_eq!(v.level_nibble, 0x5);
        // 四角坐标=单位方格、属性逐角一致。
        let coords: [(f32, f32); 4] = mesh.vertices[..4]
            .iter()
            .map(|u| (u.x, u.y))
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        assert_eq!(coords, [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
        for k in 0..4 {
            assert_eq!(
                (
                    mesh.vertices[k].ground14,
                    mesh.vertices[k].rec3_flags,
                    mesh.vertices[k].level_nibble,
                    mesh.vertices[k].byte9,
                    mesh.vertices[k].byte10
                ),
                (v.ground14, v.rec3_flags, v.level_nibble, v.byte9, v.byte10)
            );
        }
        // 索引域封闭 + 首单元模板。
        assert!(mesh
            .indices
            .iter()
            .all(|&i| (i as usize) < mesh.vertices.len()));
        assert_eq!(&mesh.indices[..6], &[0, 1, 2, 0, 2, 3]);
    }

    #[test]
    fn layout_binding_is_explicit() {
        // 3×2 非方阵：idx 3 两种绑定落不同格（行主序=(0,1)，列主序=(1,1)——
        // 列=idx/height：193/97 同形判别）。
        assert_eq!(cell_of_index(3, 3, 2, TileLayout::RowMajor), (0, 1));
        assert_eq!(cell_of_index(3, 3, 2, TileLayout::ColumnMajor), (1, 1));
        let data = v11_data(3, 2, vec![tile(1, 0, 0); 6]);
        let rm = build_terrain_mesh(&data, TileLayout::RowMajor).unwrap();
        let cm = build_terrain_mesh(&data, TileLayout::ColumnMajor).unwrap();
        // idx 3 首角：行主序 (0,1)，列主序 (1,1)。
        assert_eq!((rm.vertices[12].x, rm.vertices[12].y), (0.0, 1.0));
        assert_eq!((cm.vertices[12].x, cm.vertices[12].y), (1.0, 1.0));
        // 决定率：两绑定逐位不同输入面（同 tile 属性、不同坐标）。
        assert_ne!(rm.vertices, cm.vertices);
        assert_eq!(rm.indices, cm.indices);
    }

    #[test]
    fn version_gate_refusal() {
        let mut data = v11_data(1, 1, vec![tile(1, 0, 0)]);
        data.version = 9;
        data.tiles.clear(); // v<11 留空口径
        data.source_len = 69;
        data.source_consumed = 69;
        assert_eq!(
            build_terrain_mesh(&data, TileLayout::RowMajor),
            Err(TerrainMeshError::VersionBelowV11 { got: 9 })
        );
    }
}
