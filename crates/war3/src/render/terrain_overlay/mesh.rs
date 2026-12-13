//! 覆盖层 CPU 装配：子格域、角点求值、覆盖面与分桶网格。

use super::*;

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
    z_model: &super::super::world_scene::TerrainZModel,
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
        let parsed = crate::mapload::parse_w3e_terrain(&w3e_raw).ok()?;
        let data =
            super::super::terrain::TerrainRenderData::from_w3e(&parsed, w3e_raw.len()).ok()?;
        let origin = data
            .tail10
            .map(|(a, b)| (f32::from_bits(a), f32::from_bits(b)))?;
        let z_model = super::super::world_scene::TerrainZModel::from_terrain_data(&data)?;
        let subgrid = OverlaySubgrid::from_w3e_dims(data.width, data.height);
        // 覆盖字节源（R291 勘误消费）：w3e 角面 rec0 模板拆位（R290 ev30-a/b
        // 字节级定谳——FUN_6f726960＝ctx+0x17c 角点 u32 按 4×12B 模板拆位；
        // 旧 wpm 装载字节源＝寻路图误绑〔勘误候选归归属窗〕）。
        let tile_w = (data.width - 1) as usize;
        let tile_h = (data.height - 1) as usize;
        let mut cov_bytes = vec![0_u8; tile_w * tile_h];
        for ty in 0..tile_h {
            for tx in 0..tile_w {
                let idx = (ty * data.width as usize + tx) as u32;
                let rec = crate::render::terrain_normal::CornerRecordLoad::from_w3e(
                    idx,
                    data.width,
                    &parsed.tiles[idx as usize],
                    origin,
                );
                let rec0 = rec.rec0;
                let b0 = (rec0 & 0x0000_00ff) as u8;
                let b1 = ((rec0 & 0x0000_ff00) >> 8) as u8;
                let b2 = ((rec0 & 0xff00_0000) >> 24) as u8;
                let b3 = ((rec0 & 0x00ff_0000) >> 16) as u8;
                let white = (b0 & 0x40) | (b1 & 0x40) | (b2 & 0x40) | (b3 & 0x40);
                let base = if white != 0 { 0 } else { b0 };
                cov_bytes[ty * tile_w + tx] = base | b1 | b2 | b3;
            }
        }
        // 子格展开（引擎 ctx+0x19c＝子格域：每 tile 4×4 子格共享 tile 覆盖字节
        // ——FUN_6f7250b0 子格坐标经 FUN_6f726960 世界换算回 tile 角点）。
        let mut cov_sub = vec![0_u8; subgrid.width as usize * subgrid.height as usize];
        for ty in 0..tile_h {
            for tx in 0..tile_w {
                let byte = cov_bytes[ty * tile_w + tx];
                for sy in 0..4 {
                    for sx in 0..4 {
                        cov_sub[(ty * 4 + sy) * subgrid.width as usize + (tx * 4 + sx)] = byte;
                    }
                }
            }
        }
        let cov = OverlayCoverage {
            bytes: cov_sub,
            alternate: false,
            dirty_version: false,
        };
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
                    // 类=声明形 0（色表黑 0x00000000＋α 0x40=25% 暗洗——war3
                    // 地面拼接过洗观感；引擎类实参=未决②沿留）。
                    class: 0,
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
            super::super::terrain_mesh::TileLayout::RowMajor,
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
        layout: super::super::terrain_mesh::TileLayout,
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
