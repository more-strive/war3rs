//! 覆盖层 GPU 通道：模型带覆盖层几何+逐桶纹理绘制（E-0252 装配面+
//! E-0282 R1′ 收口消费，C2 首刀，2026-11-19）。
//!
//! 证据链（可执行转录面）：
//! - **E-0252 事实④（地面重建 FUN_6f7178d0）**：覆盖层顶点=**PTYP=2
//!   24B wire** `{C3Vector pos + 三 dword（角点 rec+0x10/+0x14/+0x18）}`
//!   （[`pack_geoset_vertex24`] 单源）；**≤20 桶索引分组**
//!   （FUN_6f771ab4(表,0x10,0x20,ctor,dtor)）；**逐桶注册绘制**
//!   `FUN_6f12a6a0(0,verts,0,3,idx,count,桶纹理[i],2,9,−1,0) × ≤20 桶`
//!   ——param_7=桶纹理=FUN_6f703410 逐桶 20 取（Ordinal_403 名
//!   s__PAUHTEXTURE），param_9=纹理/材质 id 入口（E-0282 四期 J）。
//! - **E-0282 五期 M（FUN_6f718a70 地面网格生产体）**：quad 三角剖分
//!   `{i,i+1,i+2, i+2,i+1,i+3}`（本通道索引序直译）；角点 z=层偏移修正
//!   后高度；UV 域=世界 xy（逐 tile UV 映射=R-G1 沿留——本验证面=中心
//!   纹素采样，见下）。
//! - **E-0252 ②（桶判别）**：`bucket_of_coverage_byte[_dirty]`
//!   （terrain_blend 单源；覆盖字节=FUN_6f726960 抽取域——**E-0298 收口**：
//!   w3e 写方假说证伪，装载字节源=war3map.wpm 位映射
//!   [`overlay_coverage_from_wpm`]；运行期戳记域=footprint/blight）。
//! - **E-0268 面②/E-0249**：两层 z 分离常量对——覆盖层 `+2.0`
//!   （[`OVERLAY_Z_OFFSET`] ground_pass 单源）/cell pass `+2.5`；
//!   「cell 地面 pass=纯色」定谳维持（本通道=非 cell pass 贴图）。
//! - **E-0282 四期 J（R1′ 收口）**：tile BLP 渲染期消费=模型带覆盖层
//!   （FUN_6f7374a0 viewcell+0x64≠0 支）+cliff/水/过渡显式纹理带——
//!   本通道承载前者；viewcell 组织域沿留（全网格桶组织=验证面承载）。
//!
//! 工程绑定（验证面，不冒充原版）：
//! 1. xy=格点坐标→NDC（terrain_textured 同约定；世界位解码
//!    （rec 位域双轴 −98304）=FUN_6f718a70 证据，本面不投影）。
//! 2. 一个 tile 单元在离屏目标占 1 像素；UV=槽纹理中心纹素（E-0252 ③
//!    采样契约下的精确性承载；LINEAR 档纹素中心退化）。SKIP/未绑定桶
//!    =保持 clear（oracle 基线=零色——GPU 侧 clear 须传黑）。
//! 3. 纯色特桶（0x10..0x13）纹理=色 dword **LE 三字节**+α 字节原值直存
//!    填充画布（通道序显示解释=设备端语义沿留，terrain_blend 同边界）。
//! 4. 桶索引域=u32（引擎 u16 分组=装载组织锚注记；wgpu Uint32 验证面）。
//! 5. 桶号随顶点 wire 传递（flat 路由）；桶间互斥（覆盖字节→单桶）、
//!   绘制序=引擎逐桶序 0..19（不透明单写，序不改变结果）。

use super::ground_pass::OVERLAY_Z_OFFSET;
use super::terrain_art::TerrainTexturePayload;
use super::terrain_blend::{
    bucket_of_coverage_byte, bucket_of_coverage_byte_dirty, bucket_texture_spec,
    pack_geoset_vertex24, terrain_sampler_descriptor, BUCKET_SKIP,
};
use super::terrain_mesh::{cell_of_index, TerrainMesh};
use super::terrain_textured::{payload_canvas_assembly, CanvasAssembly, TerrainTexturedGpuError};

// ── 常量锚（E-0252 事实④/E-0282 四期 J·五期 M） ──

/// 地面重建编排体（ctx+0x970&4 门；覆盖层装配面）。
pub const FN_GROUND_REBUILD: u32 = 0x6f71_78d0;
/// 地面网格生产体（E-0282 五期 M：四带输出+三角剖分）。
pub const FN_GROUND_MESH_PRODUCER: u32 = 0x6f71_8a70;
/// 桶索引分组体（E-0252 事实④：`(表,0x10,0x20,ctor,dtor)`）。
pub const FN_BUCKET_GROUP: u32 = 0x6f77_1ab4;
/// geoset 注册站（E-0282 四期 J：param_9=桶纹理/材质 id 入口）。
pub const FN_GEOSET_REGISTER: u32 = 0x6f12_a6a0;
/// 桶纹理表逐桶取值体（Ordinal_403 名 s__PAUHTEXTURE）。
pub const FN_BUCKET_TEX_TABLE: u32 = 0x6f70_3410;
/// 覆盖层桶数上限（E-0252 事实④：≤20 桶=0..15 常规+0x10..0x13 特桶）。
pub const OVERLAY_BUCKET_COUNT: usize = 20;

// ── 装配面（E-0252 事实④ + E-0282 五期 M 直译） ──

/// 覆盖层顶点（PTYP=2 24B wire：pos3f+角点 rec+0x10/14/18 12B）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OverlayVertex {
    /// 顶点位置（z=角点高度+2.0 分离偏移）。
    pub pos: [f32; 3],
    /// 角点 rec+0x10/+0x14/+0x18 12B 直拷（法线域——首写体=R3′ 沿留，
    /// 调用方供给）。
    pub corner_attr: [u8; 12],
}

impl OverlayVertex {
    /// PTYP=2 24B wire（terrain_blend 单源）。
    pub fn wire24(&self) -> [u8; 24] {
        let mut extra = [0u32; 3];
        for (i, chunk) in self.corner_attr.chunks_exact(4).enumerate() {
            extra[i] = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        }
        pack_geoset_vertex24(self.pos, extra)
    }
}

/// 覆盖字节面（子格覆盖网格 w3e 写方未证——E-0249 R6；显式输入承载）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverlayCoverage {
    /// 逐 tile 覆盖字节（FUN_6f726960 抽取域；len=格网 tile 数）。
    pub bytes: Vec<u8>,
    /// 替代支门（ctx+0x972 bit0≠0 ∨ DAT_6fb6a628≠0——运行态显式供给）。
    pub alternate: bool,
    /// 脏区版（true=FUN_6f725150 字节版/false=FUN_6f7250b0 dword 版）。
    pub dirty_version: bool,
}

impl OverlayCoverage {
    /// 单 tile 桶判别（两版判别体单源分派）。
    pub fn bucket_of(&self, tile: usize) -> u32 {
        let byte = self.bytes[tile];
        if self.dirty_version {
            bucket_of_coverage_byte_dirty(byte, self.alternate)
        } else {
            bucket_of_coverage_byte(byte, self.alternate)
        }
    }
}

// ── 覆盖字节源（E-0298 事实⑥⑦：wpm 装载位映射+读方折叠） ──

/// wpm 装载体（war3map.wpm→路径网格；E-0298 事实⑥）。
pub const FN_WPM_LOADER: u32 = 0x6f02_f680;
/// 覆盖字节读方（gate 位选平面+OR 折叠；E-0298 事实⑦）。
pub const FN_COVERAGE_READER: u32 = 0x6f72_6960;
/// 覆盖字节写方（首个 gate 命中平面整字节替换；E-0298 事实⑦）。
pub const FN_COVERAGE_WRITER: u32 = 0x6f73_7a70;

/// wpm 字节位 → 路径网格 dword（byte3 平面）旗标 |= 表
/// （FUN_6f02f680 逐子格位映射直译；bit7∨(bit1∧bit6) 复合支=追加）。
pub fn wpm_byte_pathing_flags(byte: u8) -> u32 {
    let mut d = 0u32;
    if byte & 0x02 != 0 {
        d |= 0x1300_0000;
    }
    if byte & 0x04 != 0 {
        d |= 0x0500_0000;
    }
    if byte & 0x08 != 0 {
        d |= 0x0900_0000;
    }
    if byte & 0x20 != 0 {
        d |= 0x2000_0000;
    }
    if byte & 0x40 != 0 {
        d |= 0x4100_0000;
    }
    if byte & 0x80 != 0 || byte & 0x42 == 0x42 {
        d |= 0x8100_0000;
    }
    d
}

/// 装载态路径网格（4B/子格 dword；E-0298 事实⑥——FUN_6f02f680 装载
/// 形：逐子格 `dword |= wpm_byte_pathing_flags(byte)`，余平面零）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathingDwordGrid {
    pub width: u32,
    pub height: u32,
    /// 逐子格 dword（行主序；plane3=装载旗标，plane0..2=运行期戳记域）。
    pub cells: Vec<u32>,
}

impl PathingDwordGrid {
    /// wpm 网格 → 路径网格（装载位映射直译）。
    pub fn from_wpm(grid: &crate::mapload::WpmGrid) -> Self {
        Self {
            width: grid.width,
            height: grid.height,
            cells: grid
                .cells
                .iter()
                .map(|&b| wpm_byte_pathing_flags(b))
                .collect(),
        }
    }
}

/// 覆盖字节抽取（FUN_6f726960 折叠语义直译，E-0298 事实⑦）：
/// gate 位选参与平面（描述符 gate {1,2,4,8}=plane 0..3）；各选中平面
/// 字节 `(dword&mask)>>shift`；**任一选中平面 bit0x40→平面 0 剔除**
/// （两段式：特标跨全选中平面收集后折叠——plane0 先读后剔）；
/// 选中平面字节 OR 折叠单字节。
pub fn fold_coverage_byte(dword: u32, gate: u32) -> u8 {
    const SHIFTS: [u32; 4] = [0, 8, 16, 24];
    let mut bytes = [0u8; 4];
    let mut special = false;
    for (i, &g) in [1u32, 2, 4, 8].iter().enumerate() {
        if g & gate == 0 {
            continue;
        }
        let b = ((dword >> SHIFTS[i]) & 0xff) as u8;
        bytes[i] = b;
        if b & 0x40 != 0 {
            special = true;
        }
    }
    let plane0 = if special { 0 } else { bytes[0] };
    plane0 | bytes[1] | bytes[2] | bytes[3]
}

/// wpm → 既有桶分组装配字节输入（装载态消费端单一源）。
///
/// `gate`=读方平面选择（桶选择器 gate 实参=E-0298 未决②——**调用方
/// 显式供给**；装载态 plane0..2=0，gate 全平面 {0xf} 与 plane3-only
/// {0x8} 同值）。`alternate`/`dirty_version`=桶判别支显式供给。
pub fn overlay_coverage_from_wpm(
    grid: &crate::mapload::WpmGrid,
    gate: u32,
    alternate: bool,
    dirty_version: bool,
) -> OverlayCoverage {
    let pathing = PathingDwordGrid::from_wpm(grid);
    OverlayCoverage {
        bytes: pathing
            .cells
            .iter()
            .map(|&d| fold_coverage_byte(d, gate))
            .collect(),
        alternate,
        dirty_version,
    }
}

/// 子格网格域（E-0249 事实E：FUN_6f7178d0 顶点网格=每 cell 4×4 细分；
/// W4=(w3e 宽−1)×4、H4=(w3e 高−1)×4——wpm 网格同维，E-0298 事实⑥对合）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverlaySubgrid {
    pub width: u32,
    pub height: u32,
}

impl OverlaySubgrid {
    /// w3e 宽高（读侧原值）→子格域。
    pub fn from_w3e_dims(w3e_width: u32, w3e_height: u32) -> Self {
        Self {
            width: w3e_width.saturating_sub(1) * 4,
            height: w3e_height.saturating_sub(1) * 4,
        }
    }
}

/// 子格角点世界坐标（E-0249 事实E FUN_6f7329a0：
/// `x=(col%4)×32.0+角点世界 x`；角点世界 x=origin+cell×128）。
pub fn subgrid_corner_world(origin: (f32, f32), sx: u32, sy: u32) -> (f32, f32) {
    let x = origin.0 + (sx / 4) as f32 * 128.0 + (sx % 4) as f32 * 32.0;
    let y = origin.1 + (sy / 4) as f32 * 128.0 + (sy % 4) as f32 * 32.0;
    (x, y)
}

/// 子格角点 z 采样（FUN_6f7178d0 顶点域：`z=FUN_6f71f0c0(x,y,7)+2.0`；
/// [`TerrainZModel::sample`]=flat+level 支承载——cliff 角加成/附加层=
/// E-0281 刀2 既有残差口径；+2.0=OVERLAY_Z_OFFSET 由装配侧施加，本
/// 函数返回**不含**分离偏移的采样值。`origin`=w3e 头双 float 原点
/// （`TerrainRenderData::tail10` 位型，调用方显式供给）。
pub fn subgrid_corner_z(
    z_model: &super::world_scene::TerrainZModel,
    origin: (f32, f32),
    subgrid: OverlaySubgrid,
) -> Vec<f32> {
    let mut out = Vec::with_capacity((subgrid.width as usize + 1) * (subgrid.height as usize + 1));
    for sy in 0..=subgrid.height {
        for sx in 0..=subgrid.width {
            let (x, y) = subgrid_corner_world(origin, sx, sy);
            out.push(z_model.sample(x, y).unwrap_or(0.0));
        }
    }
    out
}

/// 对局覆盖层 CPU 装配（地图容器→wpm 装载字节源→子格 mesh+纯色计划；
/// E-0298 消费刀②合帧接线承载面）。
///
/// None=地图无 wpm/维度依赖缺席（v<11 或原点缺）——调用方显式降级
/// （诊断地形沿留承载；引擎小地图图像回退支=E-0298 事实⑥后半沿留）。
/// 计划=非空桶纯色（类=桶号%4 验证面选择，引擎类实参=未决②）。
#[derive(Debug, Clone)]
pub struct OverlayFace {
    pub subgrid: OverlaySubgrid,
    pub mesh: TerrainOverlayMesh,
    pub plan: OverlayTexturePlan,
}

impl OverlayFace {
    /// 地图容器装配（w3e 维/原点/z+wpm 字节单源链）。
    pub fn from_map_file(map_path: &std::path::Path) -> Option<Self> {
        let mut archive = crate::mapload::MapArchive::open(map_path).ok()?;
        let w3e_raw = archive.read(b"war3map.w3e").ok()?;
        let wpm_raw = archive.read(b"war3map.wpm").ok()?;
        let parsed = crate::mapload::parse_w3e_terrain(&w3e_raw).ok()?;
        let data = super::terrain::TerrainRenderData::from_w3e(&parsed, w3e_raw.len()).ok()?;
        let origin = data
            .tail10
            .map(|(a, b)| (f32::from_bits(a), f32::from_bits(b)))?;
        let z_model = super::world_scene::TerrainZModel::from_terrain_data(&data)?;
        let grid = crate::mapload::parse_wpm_grid(&wpm_raw)?;
        let subgrid = OverlaySubgrid::from_w3e_dims(data.width, data.height);
        // 维度等式（E-0298 事实⑥：wpm=(w−1)×4×(h−1)×4 子格域）。
        if grid.width != subgrid.width || grid.height != subgrid.height {
            return None;
        }
        let cov = overlay_coverage_from_wpm(&grid, 0xf, false, false);
        let z = subgrid_corner_z(&z_model, origin, subgrid);
        let attrs = vec![[0u8; 12]; z.len()];
        let corners = OverlayCornerSources {
            z: &z,
            attrs: &attrs,
        };
        let mesh = TerrainOverlayMesh::build_subgrid(subgrid, &cov, &corners).ok()?;
        let mut plan = OverlayTexturePlan::empty();
        for &b in &mesh.tile_buckets {
            let b = b as usize;
            if b < OVERLAY_BUCKET_COUNT && plan.buckets[b].is_none() {
                plan.buckets[b] = Some(OverlayBucketTexture::PureColor {
                    class: (b % 4) as u8,
                });
            }
        }
        Some(Self {
            subgrid,
            mesh,
            plan,
        })
    }
}

/// 角点源（高度与 rec+0x10 12B——E-0249/E-0252 在库算术的调用方注入面；
/// 索引=角点序 `row×(width+1)+col`，同 FUN_6f718a70 角点寻址形）。
#[derive(Debug, Clone)]
pub struct OverlayCornerSources<'a> {
    /// 逐角点高度（FUN_6f7279d0 域值——全加成支由调用方决定）。
    pub z: &'a [f32],
    /// 逐角点 rec+0x10 12B（法线域直拷；R3′ 首写体沿留=调用方供给）。
    pub attrs: &'a [[u8; 12]],
}

/// 覆盖层装配错误面（全部结构化）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OverlayMeshError {
    /// 覆盖字节数≠tile 数。
    CoverageLen { got: usize, expect: usize },
    /// 角点源长度≠(w+1)×(h+1)。
    CornerLen { got: usize, expect: usize },
}

impl std::fmt::Display for OverlayMeshError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CoverageLen { got, expect } => {
                write!(f, "覆盖字节 {got}≠tile 数 {expect}")
            }
            Self::CornerLen { got, expect } => {
                write!(f, "角点源 {got}≠角点数 {expect}")
            }
        }
    }
}

impl std::error::Error for OverlayMeshError {}

/// 覆盖层网格（E-0252 事实④ 装配面直译）。
#[derive(Debug, Clone, PartialEq)]
pub struct TerrainOverlayMesh {
    pub width: u32,
    pub height: u32,
    /// 顶点（仅入桶 tile；每 tile 四角）。
    pub vertices: Vec<OverlayVertex>,
    /// 逐桶索引组（桶序 0..20；每 tile 六索引 {i,i+1,i+2, i+2,i+1,i+3}）。
    pub bucket_indices: Vec<Vec<u32>>,
    /// 逐 tile 桶号（BUCKET_SKIP=不入桶；oracle 单源）。
    pub tile_buckets: Vec<u32>,
}

impl TerrainOverlayMesh {
    /// 覆盖层装配（FUN_6f7178d0/FUN_6f718a70 直译）。
    ///
    /// 逐 tile：桶判别（SKIP 不入组）→四角顶点 {格点 xy, z=角点高度+2.0,
    /// attr 直拷}→三角剖分六索引入桶组。角序=网格四角
    /// {(x,y),(x+1,y),(x+1,y+1),(x,y+1)}（terrain_mesh 同约定）。
    pub fn build(
        mesh: &TerrainMesh,
        coverage: &OverlayCoverage,
        corners: &OverlayCornerSources<'_>,
    ) -> Result<Self, OverlayMeshError> {
        Self::assemble(mesh.width, mesh.height, mesh.layout, coverage, corners)
    }

    /// 子格域装配（同装配核；子格网格=行主序 wpm 同维——覆盖字节=
    /// [`overlay_coverage_from_wpm`] 产出，角点 z=[`subgrid_corner_z`]）。
    pub fn build_subgrid(
        subgrid: OverlaySubgrid,
        coverage: &OverlayCoverage,
        corners: &OverlayCornerSources<'_>,
    ) -> Result<Self, OverlayMeshError> {
        Self::assemble(
            subgrid.width,
            subgrid.height,
            super::terrain_mesh::TileLayout::RowMajor,
            coverage,
            corners,
        )
    }

    /// 装配核（维度无关；pos=格点整数坐标——验证面编码，见模块文档
    /// 工程绑定 1）。**四角顶点序=角偏移表 DAT_6fa583c4/d4 序
    /// {(0,0),(1,0),(0,1),(1,1)}=TL,TR,BL,BR**（E-0298 八期 X「四角环」）
    /// ——与三角剖分 `{i,i+1,i+2, i+2,i+1,i+3}` 配对铺满方格。原消费刀
    /// （w35 R2）误取 terrain_mesh 的 TL,TR,BR,BL 序：两三角同落 TR–BL
    /// 反对角线一侧、每子格左楔形漏画；一子格一像素验证面的像素中心恰在
    /// 对角线上故未暴露（E-0300 消费刀合成叠放 k=8 暴露，2026-11-23 修）。
    fn assemble(
        width: u32,
        height: u32,
        layout: super::terrain_mesh::TileLayout,
        coverage: &OverlayCoverage,
        corners: &OverlayCornerSources<'_>,
    ) -> Result<Self, OverlayMeshError> {
        let tiles = (width as usize) * (height as usize);
        if coverage.bytes.len() != tiles {
            return Err(OverlayMeshError::CoverageLen {
                got: coverage.bytes.len(),
                expect: tiles,
            });
        }
        let corner_count = (width as usize + 1) * (height as usize + 1);
        if corners.z.len() != corner_count || corners.attrs.len() != corner_count {
            return Err(OverlayMeshError::CornerLen {
                got: corners.z.len().min(corners.attrs.len()),
                expect: corner_count,
            });
        }
        let stride = width as usize + 1;
        let mut vertices = Vec::new();
        let mut bucket_indices = vec![Vec::new(); OVERLAY_BUCKET_COUNT];
        let mut tile_buckets = Vec::with_capacity(tiles);
        for idx in 0..tiles {
            let bucket = coverage.bucket_of(idx);
            tile_buckets.push(bucket);
            if bucket == BUCKET_SKIP || bucket as usize >= OVERLAY_BUCKET_COUNT {
                continue;
            }
            let (col, row) = cell_of_index(idx, width, height, layout);
            let base = vertices.len() as u32;
            // 四角（角点寻址 row×(w+1)+col——FUN_6f718a70 同形；角序=角偏移
            // 表序 TL,TR,BL,BR）。
            for (dc, dr) in [(0u32, 0u32), (1, 0), (0, 1), (1, 1)] {
                let cid = (row + dr) as usize * stride + (col + dc) as usize;
                vertices.push(OverlayVertex {
                    pos: [
                        (col + dc) as f32,
                        (row + dr) as f32,
                        corners.z[cid] + OVERLAY_Z_OFFSET,
                    ],
                    corner_attr: corners.attrs[cid],
                });
            }
            // 三角剖分（E-0282 五期 M：{i,i+1,i+2, i+2,i+1,i+3}）。
            bucket_indices[bucket as usize].extend_from_slice(&[
                base,
                base + 1,
                base + 2,
                base + 2,
                base + 1,
                base + 3,
            ]);
        }
        Ok(Self {
            width,
            height,
            vertices,
            bucket_indices,
            tile_buckets,
        })
    }

    /// 索引总数（全桶和）。
    pub fn index_count(&self) -> u32 {
        self.bucket_indices.iter().map(|v| v.len() as u32).sum()
    }
}

// ── 桶纹理计划（桶纹理表 FUN_6f703410 逐桶 20 取） ──

/// 单桶纹理源（E-0252 事实④ 桶纹理[i]：0..15=tile 槽/0x10..0x13=纯色桶）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayBucketTexture {
    /// tile 纹理槽（下标=桶纹理表槽表序——装载带显式供给）。
    TileSlot(u16),
    /// 纯色特桶（bucket_texture_spec(桶,类)——色/α 表零桥钉值）。
    PureColor { class: u8 },
}

/// 桶纹理计划错误面。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OverlayPlanError {
    /// 纯色桶类越界（bucket_texture_spec None 面）。
    PureColorInvalid { bucket: u32, class: u8 },
    /// tile 槽下标越界（载荷表长）。
    TileSlotOutOfRange { slot: u16, count: usize },
}

impl std::fmt::Display for OverlayPlanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PureColorInvalid { bucket, class } => {
                write!(f, "纯色桶 ({bucket},{class}) 越界（桶<20 ∧ 类<4）")
            }
            Self::TileSlotOutOfRange { slot, count } => {
                write!(f, "tile 槽 {slot} 越界（载荷数 {count}）")
            }
        }
    }
}

impl std::error::Error for OverlayPlanError {}

/// 桶纹理计划（20 桶→纹理源；None=该桶不绑定纹理〔不画〕）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverlayTexturePlan {
    pub buckets: [Option<OverlayBucketTexture>; OVERLAY_BUCKET_COUNT],
}

impl OverlayTexturePlan {
    pub fn new(buckets: [Option<OverlayBucketTexture>; OVERLAY_BUCKET_COUNT]) -> Self {
        Self { buckets }
    }

    /// 全空计划（差分测试用）。
    pub fn empty() -> Self {
        Self {
            buckets: [None; OVERLAY_BUCKET_COUNT],
        }
    }

    /// 桶纹理解析验证（构造期拒绝越界域）。
    pub fn validate(&self, tile_payload_count: usize) -> Result<(), OverlayPlanError> {
        for (b, slot) in self.buckets.iter().enumerate() {
            let Some(tex) = slot else { continue };
            match tex {
                OverlayBucketTexture::TileSlot(s) => {
                    if usize::from(*s) >= tile_payload_count {
                        return Err(OverlayPlanError::TileSlotOutOfRange {
                            slot: *s,
                            count: tile_payload_count,
                        });
                    }
                }
                OverlayBucketTexture::PureColor { class } => {
                    if bucket_texture_spec(b as u32, *class).is_none() {
                        return Err(OverlayPlanError::PureColorInvalid {
                            bucket: b as u32,
                            class: *class,
                        });
                    }
                }
            }
        }
        Ok(())
    }

    /// 纯色桶纹理 4B（色 dword **LE 三字节**+α——原值直存承载，通道序
    /// 显示解释沿留）。
    pub fn pure_color_rgba(bucket: u32, class: u8) -> Option<[u8; 4]> {
        let spec = bucket_texture_spec(bucket, class)?;
        let d = spec.color_dword.to_le_bytes();
        Some([d[0], d[1], d[2], spec.alpha_byte])
    }
}

/// 桶纹理面错误（画布/计划两源）。
#[derive(Debug, Clone, PartialEq)]
pub enum OverlayCanvasError {
    /// 计划域越界。
    Plan(OverlayPlanError),
    /// 画布装配（terrain_textured 错误面复用）。
    Canvas(TerrainTexturedGpuError),
}

impl std::fmt::Display for OverlayCanvasError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Plan(e) => write!(f, "覆盖层桶纹理计划：{e}"),
            Self::Canvas(e) => write!(f, "覆盖层画布：{e}"),
        }
    }
}

impl std::error::Error for OverlayCanvasError {}

/// 逐桶画布装配（GPU 上传与 CPU oracle 共用单一源）。
///
/// 活动桶按桶序 0..19 汇入画布层表：tile 槽=载荷画布；纯色桶=纯色填充
/// 合成载荷（同尺寸画布）。返回 (画布, 桶→层映射；None=不绑定)。
pub fn overlay_bucket_canvases(
    plan: &OverlayTexturePlan,
    tile_payloads: &[TerrainTexturePayload],
) -> Result<(CanvasAssembly, [Option<u32>; OVERLAY_BUCKET_COUNT]), OverlayCanvasError> {
    plan.validate(tile_payloads.len())
        .map_err(OverlayCanvasError::Plan)?;
    // 目标画布尺寸：tile 载荷最大值（纯色桶全空=1×1）。
    let (mw, mh) = tile_payloads
        .iter()
        .fold((1u32, 1u32), |(a, b), p| (a.max(p.width), b.max(p.height)));
    let mut sources: Vec<TerrainTexturePayload> = Vec::new();
    let mut mapping = [None; OVERLAY_BUCKET_COUNT];
    for (b, slot) in plan.buckets.iter().enumerate() {
        let Some(tex) = slot else { continue };
        let layer = sources.len() as u32;
        match tex {
            OverlayBucketTexture::TileSlot(s) => {
                sources.push(tile_payloads[usize::from(*s)].clone());
            }
            OverlayBucketTexture::PureColor { class } => {
                let rgba = OverlayTexturePlan::pure_color_rgba(b as u32, *class).unwrap_or([0; 4]);
                sources.push(TerrainTexturePayload {
                    slot: b,
                    tile_id: format!("bucket{b}"),
                    blp_path: String::new(),
                    width: mw,
                    height: mh,
                    rgba: rgba.repeat(mw as usize * mh as usize),
                });
            }
        }
        mapping[b] = Some(layer);
    }
    let canvas = payload_canvas_assembly(&sources).map_err(OverlayCanvasError::Canvas)?;
    Ok((canvas, mapping))
}

/// 覆盖层 CPU oracle（不透明逐桶；中心纹素=桶纹理层中心——E-0252 ③
/// 采样契约的验证面承载）。
///
/// tile→桶→活动层中心纹素；SKIP/未绑定桶=保持零色（不入组不画；GPU 侧
/// clear 须传黑）。返回 None=画布装配失败（结构化错误面归构造侧承载）。
pub fn overlay_opaque_oracle(
    overlay: &TerrainOverlayMesh,
    plan: &OverlayTexturePlan,
    tile_payloads: &[TerrainTexturePayload],
) -> Option<Vec<u8>> {
    let (canvas, mapping) = overlay_bucket_canvases(plan, tile_payloads).ok()?;
    let cells = (overlay.width as usize) * (overlay.height as usize);
    let mut out = vec![0u8; cells * 4];
    let tx = (canvas.width / 2) as usize;
    let ty = (canvas.height / 2) as usize;
    for (idx, &bucket) in overlay.tile_buckets.iter().take(cells).enumerate() {
        if bucket as usize >= OVERLAY_BUCKET_COUNT {
            continue; // BUCKET_SKIP=不入组。
        }
        let Some(layer) = mapping[bucket as usize] else {
            continue;
        };
        let l = canvas.layers.get(layer as usize)?;
        let src = (ty * canvas.width as usize + tx) * 4;
        out[idx * 4..idx * 4 + 4].copy_from_slice(&l[src..src + 4]);
    }
    Some(out)
}

// ── GPU 通道（逐桶绘制=引擎 20 桶序直译） ──

const SHADER_SRC: &str = r#"
struct Params {
    // x=格宽 y=格高 z=桶数 w=保留
    grid: vec4u,
    clear: vec4f,
    // 逐桶 {x=层号(0xffffffff=不绑定) yzw=保留}
    buckets: array<vec4u, 20>,
    // x=画布宽 y=画布高
    tex: vec4u,
};

@group(0) @binding(0) var<uniform> params: Params;
@group(1) @binding(0) var tex: texture_2d_array<f32>;
@group(1) @binding(1) var samp: sampler;

struct VsOut {
    @builtin(position) pos: vec4f,
    @location(0) @interpolate(flat) bucket: u32,
};

@vertex
fn vs(
    @location(0) grid: vec2f,
    @location(1) @interpolate(flat) bucket: u32,
) -> VsOut {
    let w = f32(params.grid.x);
    let h = f32(params.grid.y);
    var out: VsOut;
    out.pos = vec4f(grid.x / w * 2.0 - 1.0, 1.0 - grid.y / h * 2.0, 0.0, 1.0);
    out.bucket = bucket;
    return out;
}

@fragment
fn fs(in: VsOut) -> @location(0) vec4f {
    let mapping = params.buckets[in.bucket];
    if (mapping.x == 0xffffffffu) { discard; }
    // 中心纹素 UV（E-0252 ③：LINEAR 档纹素中心退化=精确纹素）。
    let tw = f32(params.tex.x);
    let th = f32(params.tex.y);
    let uv = vec2f(floor(tw / 2.0) + 0.5, floor(th / 2.0) + 0.5) / vec2f(tw, th);
    return textureSampleLevel(tex, samp, uv, i32(mapping.x), 0.0);
}
"#;

/// 覆盖层 GPU 错误面。
#[derive(Debug, Clone, PartialEq)]
pub enum TerrainOverlayGpuError {
    /// 画布/计划错误。
    Canvas(OverlayCanvasError),
    /// 绘制范围越界（防御面——draw_all 恒全桶）。
    DrawRangeExceeded { end: u32, index_count: u32 },
    /// 离屏目标格式失配（验证面＝Rgba8Unorm）。
    FormatMismatch {
        pipeline: wgpu::TextureFormat,
        target: wgpu::TextureFormat,
    },
    /// read back 映射失败。
    MapFailed,
}

impl std::fmt::Display for TerrainOverlayGpuError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Canvas(e) => write!(f, "覆盖层纹理面失败：{e}"),
            Self::DrawRangeExceeded { end, index_count } => {
                write!(f, "覆盖层绘制终点 {end} 超出索引数 {index_count}")
            }
            Self::FormatMismatch { pipeline, target } => {
                write!(f, "覆盖层目标格式失配：{pipeline:?}≠{target:?}")
            }
            Self::MapFailed => write!(f, "覆盖层 read back 映射失败"),
        }
    }
}

impl std::error::Error for TerrainOverlayGpuError {}

/// 覆盖层顶点 GPU wire stride（grid2f+z f32+attr 12B+桶号 u32=28B）。
pub const OVERLAY_VERTEX_STRIDE: u64 = 8 + 4 + 12 + 4;
/// uniform 字节数：grid(16)+clear(16)+buckets(20×16)+tex(16)。
const PARAMS_BYTES: usize = 16 + 16 + OVERLAY_BUCKET_COUNT * 16 + 16;

fn padded_rgba_rows(data: &[u8], width: u32, height: u32) -> Vec<u8> {
    let row = (width * 4) as usize;
    let padded = row.next_multiple_of(256);
    if padded == row {
        return data.to_vec();
    }
    let mut out = vec![0u8; padded * height as usize];
    for y in 0..height as usize {
        out[y * padded..y * padded + row].copy_from_slice(&data[y * row..(y + 1) * row]);
    }
    out
}

/// 覆盖层 GPU 管线（顶点 wire=grid xy+z+attr 12B+桶号；逐桶索引绘制）。
pub struct TerrainOverlayGpu {
    pipeline: wgpu::RenderPipeline,
    params_buffer: wgpu::Buffer,
    params_bind: wgpu::BindGroup,
    layer_bind: wgpu::BindGroup,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    _texture: wgpu::Texture,
    _sampler: wgpu::Sampler,
    format: wgpu::TextureFormat,
    /// 逐桶索引段（累计基；桶序=引擎绘制序 0..19）。
    bucket_ranges: [(u32, u32); OVERLAY_BUCKET_COUNT],
}

impl TerrainOverlayGpu {
    /// 构建覆盖层通道（画布/计划错误构造期拒绝）。
    ///
    /// `storm406_bits`=E-0252 ③ 采样 flags 承载（显式入参不注入缺省）。
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        overlay: &TerrainOverlayMesh,
        format: wgpu::TextureFormat,
        plan: &OverlayTexturePlan,
        tile_payloads: &[TerrainTexturePayload],
        storm406_bits: u8,
    ) -> Result<Self, TerrainOverlayGpuError> {
        let (canvas, mapping) =
            overlay_bucket_canvases(plan, tile_payloads).map_err(TerrainOverlayGpuError::Canvas)?;
        let (tw, th) = (canvas.width, canvas.height);

        let mut params = vec![0u8; PARAMS_BYTES];
        params[0..4].copy_from_slice(&overlay.width.to_le_bytes());
        params[4..8].copy_from_slice(&overlay.height.to_le_bytes());
        params[8..12].copy_from_slice(&(OVERLAY_BUCKET_COUNT as u32).to_le_bytes());
        for (b, m) in mapping.iter().enumerate() {
            let off = 32 + b * 16;
            let layer = m.map(u32::from).unwrap_or(0xffff_ffff);
            params[off..off + 4].copy_from_slice(&layer.to_le_bytes());
        }
        let tex_off = 16 + 16 + OVERLAY_BUCKET_COUNT * 16;
        params[tex_off..tex_off + 4].copy_from_slice(&tw.to_le_bytes());
        params[tex_off + 4..tex_off + 8].copy_from_slice(&th.to_le_bytes());
        let params_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-overlay-params"),
            size: PARAMS_BYTES as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&params_buffer, 0, &params);

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("war3-overlay-bucket-array"),
            size: wgpu::Extent3d {
                width: tw,
                height: th,
                depth_or_array_layers: canvas.layers.len().max(1) as u32,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let row = (tw * 4) as usize;
        let padded = row.next_multiple_of(256);
        for (i, layer) in canvas.layers.iter().enumerate() {
            let bytes = padded_rgba_rows(layer, tw, th);
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d {
                        x: 0,
                        y: 0,
                        z: i as u32,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                &bytes,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded as u32),
                    rows_per_image: Some(th),
                },
                wgpu::Extent3d {
                    width: tw,
                    height: th,
                    depth_or_array_layers: 1,
                },
            );
        }
        let texture_view = texture.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        });
        let sampler = device.create_sampler(&terrain_sampler_descriptor(storm406_bits));

        let params_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("war3-overlay-params-bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let params_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("war3-overlay-params-bg"),
            layout: &params_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: params_buffer.as_entire_binding(),
            }],
        });
        let layer_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("war3-overlay-layer-bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2Array,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let layer_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("war3-overlay-layer-bg"),
            layout: &layer_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&texture_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("war3-overlay-shader"),
            source: wgpu::ShaderSource::Wgsl(std::borrow::Cow::Borrowed(SHADER_SRC)),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("war3-overlay-pl"),
            bind_group_layouts: &[Some(&params_bgl), Some(&layer_bgl)],
            immediate_size: 0,
        });
        let overlay_attrs: Vec<wgpu::VertexAttribute> = vec![
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x2,
                offset: 0,
                shader_location: 0,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Uint32,
                offset: 24,
                shader_location: 1,
            },
        ];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("war3-overlay-pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: OVERLAY_VERTEX_STRIDE,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &overlay_attrs,
                })],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });

        // 顶点 wire：grid xy @0（投影面）+z f32 @8+attr 12B @12（PTYP=2
        // 域承载，shader 不消费）+桶号 u32 @24（flat 路由）。
        // 桶号取 tile 四角共享（同 tile 顶点恒同桶——覆盖字节→单桶）。
        let mut vbytes =
            Vec::with_capacity(overlay.vertices.len() * OVERLAY_VERTEX_STRIDE as usize);
        let mut ibytes = Vec::new();
        let mut bucket_ranges = [(0u32, 0u32); OVERLAY_BUCKET_COUNT];
        let mut base = 0u32;
        for (b, indices) in overlay.bucket_indices.iter().enumerate() {
            let start = base;
            for &i in indices {
                ibytes.extend_from_slice(&i.to_le_bytes());
                base += 1;
            }
            bucket_ranges[b] = (start, base);
        }
        // 索引引用全局顶点号；桶号按顶点归属回填（每 tile 顶点恒同桶）。
        let mut vertex_bucket = vec![0u32; overlay.vertices.len()];
        for (b, indices) in overlay.bucket_indices.iter().enumerate() {
            for &i in indices {
                vertex_bucket[i as usize] = b as u32;
            }
        }
        for (v, b) in overlay.vertices.iter().zip(vertex_bucket) {
            vbytes.extend_from_slice(&v.pos[0].to_le_bytes());
            vbytes.extend_from_slice(&v.pos[1].to_le_bytes());
            vbytes.extend_from_slice(&v.pos[2].to_le_bytes());
            vbytes.extend_from_slice(&v.corner_attr);
            vbytes.extend_from_slice(&b.to_le_bytes());
        }
        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-overlay-vb"),
            size: vbytes.len() as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&vertex_buffer, 0, &vbytes);
        let index_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-overlay-ib"),
            size: ibytes.len().max(4) as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        if !ibytes.is_empty() {
            queue.write_buffer(&index_buffer, 0, &ibytes);
        }

        Ok(Self {
            pipeline,
            params_buffer,
            params_bind,
            layer_bind,
            vertex_buffer,
            index_buffer,
            _texture: texture,
            _sampler: sampler,
            format,
            bucket_ranges,
        })
    }

    pub fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    pub fn index_count(&self) -> u32 {
        self.bucket_ranges[OVERLAY_BUCKET_COUNT - 1].1
    }

    /// 全桶绘制（桶序 0..19=引擎逐桶序；空段跳过）。
    pub fn draw_all(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.params_bind, &[]);
        pass.set_bind_group(1, &self.layer_bind, &[]);
        pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        for (start, end) in &self.bucket_ranges {
            if start == end {
                continue;
            }
            pass.draw_indexed(*start..*end, 0, 0..1);
        }
    }

    /// 离屏整帧验证（一格一像素；read back 去 256B 行填充；oracle 对拍
    /// 须传黑 clear）。
    pub fn render_offscreen_rgba8(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        width: u32,
        height: u32,
        clear: wgpu::Color,
    ) -> Result<Vec<u8>, TerrainOverlayGpuError> {
        if self.format != wgpu::TextureFormat::Rgba8Unorm {
            return Err(TerrainOverlayGpuError::FormatMismatch {
                pipeline: self.format,
                target: wgpu::TextureFormat::Rgba8Unorm,
            });
        }
        let mut clear_bytes = [0u8; 16];
        clear_bytes[0..4].copy_from_slice(&(clear.r as f32).to_le_bytes());
        clear_bytes[4..8].copy_from_slice(&(clear.g as f32).to_le_bytes());
        clear_bytes[8..12].copy_from_slice(&(clear.b as f32).to_le_bytes());
        clear_bytes[12..16].copy_from_slice(&(clear.a as f32).to_le_bytes());
        queue.write_buffer(&self.params_buffer, 16, &clear_bytes);

        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("war3-overlay-offscreen"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("war3-overlay-enc"),
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("war3-overlay-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(clear),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            self.draw_all(&mut pass);
        }
        let bytes_per_row = width * 4;
        let padded = bytes_per_row.next_multiple_of(256);
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-overlay-readback"),
            size: (padded as u64) * height as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &target,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded),
                    rows_per_image: None,
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        queue.submit(Some(encoder.finish()));
        let slice = readback.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: None,
            })
            .map_err(|_| TerrainOverlayGpuError::MapFailed)?;
        let data = slice
            .get_mapped_range()
            .map_err(|_| TerrainOverlayGpuError::MapFailed)?;
        let mut out = Vec::with_capacity((bytes_per_row * height) as usize);
        for row in 0..height as usize {
            let start = row * padded as usize;
            out.extend_from_slice(&data[start..start + bytes_per_row as usize]);
        }
        drop(data);
        readback.unmap();
        Ok(out)
    }
}
