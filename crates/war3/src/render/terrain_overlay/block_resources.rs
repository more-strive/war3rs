//! E-0299 事实②的逐块 CPU 资源装配（2026-12-10）。
//!
//! E-0300 增补十 F `FUN_6f725030` 给出半开基格矩形。raw e0299d
//! `FUN_6f7178d0` 将四界各乘 4 后遍历子格桶，角点遍历包含高界。
//! E-0298 四期 O/Q 钉定全量选择器用 gate 1 读取显示 plane0。

use std::fmt;

use super::{
    fold_coverage_byte, OverlayBlockResources, OverlayCornerSources, OverlayCoverage,
    OverlayMeshError, OverlayPlanError, OverlaySubgrid, OverlayTexturePlan, TerrainOverlayMesh,
};
use crate::render::terrain_cliff_shadow::block_rect;

/// 全图显示与角点快照。尺寸与切片长度在构造时核对一次，可用于多个块。
#[derive(Debug)]
pub struct OverlayBlockSource<'a> {
    map_cells: [u32; 2],
    display_subgrid: OverlaySubgrid,
    display_dwords: &'a [u32],
    corners: OverlayCornerSources<'a>,
    alternate: bool,
}

/// 逐块资源输入错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OverlayBlockResourceError {
    MapSize {
        cells: [u32; 2],
    },
    DisplaySize {
        got: OverlaySubgrid,
        expect: OverlaySubgrid,
    },
    DisplayLen {
        got: usize,
        expect: usize,
    },
    CornerLen {
        z: usize,
        attrs: usize,
        expect: usize,
    },
    BlockOutOfRange {
        block: [u32; 2],
        map_cells: [u32; 2],
    },
    Plan(OverlayPlanError),
    Mesh(OverlayMeshError),
}

impl fmt::Display for OverlayBlockResourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MapSize { cells } => write!(f, "覆盖层地图格尺寸无效：{cells:?}"),
            Self::DisplaySize { got, expect } => {
                write!(f, "覆盖层显示网格尺寸 {got:?}，应为 {expect:?}")
            }
            Self::DisplayLen { got, expect } => write!(f, "显示 dword 数 {got}，应为 {expect}"),
            Self::CornerLen { z, attrs, expect } => {
                write!(f, "角点高度数 {z}、属性数 {attrs}，均应为 {expect}")
            }
            Self::BlockOutOfRange { block, map_cells } => {
                write!(f, "覆盖层块 {block:?} 超出地图格尺寸 {map_cells:?}")
            }
            Self::Plan(e) => e.fmt(f),
            Self::Mesh(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for OverlayBlockResourceError {}

impl<'a> OverlayBlockSource<'a> {
    /// `map_cells` 为基格宽高。显示 dword 以 `W*4` 为行跨度。
    /// 高度及 12B 属性为全图预采样子格角点，以 `W*4+1` 为行跨度。
    /// `alternate` 为全量桶选择器的显式替代支门。
    pub fn new(
        map_cells: [u32; 2],
        display_subgrid: OverlaySubgrid,
        display_dwords: &'a [u32],
        corners: OverlayCornerSources<'a>,
        alternate: bool,
    ) -> Result<Self, OverlayBlockResourceError> {
        use OverlayBlockResourceError::*;

        let invalid_size = MapSize { cells: map_cells };
        let [width, height] = map_cells.map(|n| n.checked_mul(4));
        let (Some(width @ 1..), Some(height @ 1..)) = (width, height) else {
            return Err(invalid_size);
        };
        let expect = OverlaySubgrid { width, height };
        if display_subgrid != expect {
            return Err(DisplaySize {
                got: display_subgrid,
                expect,
            });
        }
        let (width, height) = (width as usize, height as usize);
        let corner_count = (width + 1).checked_mul(height + 1).ok_or(invalid_size)?;
        let tiles = width * height;
        if display_dwords.len() != tiles {
            return Err(DisplayLen {
                got: display_dwords.len(),
                expect: tiles,
            });
        }
        if corners.z.len() != corner_count || corners.attrs.len() != corner_count {
            return Err(CornerLen {
                z: corners.z.len(),
                attrs: corners.attrs.len(),
                expect: corner_count,
            });
        }
        Ok(Self {
            map_cells,
            display_subgrid,
            display_dwords,
            corners,
            alternate,
        })
    }

    /// 装配 `[块列, 块行]`，供 `OverlayBlockGpuSet::supply` 接收。
    /// `project` 接收全图子格角坐标和加偏后的 Z，返回归一化屏幕 XY
    /// （左上 [0,0]、右下 [1,1]，可超出该区间）。同一角点应使用同一投影。
    /// `plan` 按既有逐块纯色计划接口传递。
    pub fn build_block(
        &self,
        block: [u32; 2],
        plan: &OverlayTexturePlan,
        storm406_bits: u8,
        project: impl Fn([u32; 2], f32) -> [f32; 2],
    ) -> Result<OverlayBlockResources, OverlayBlockResourceError> {
        let [width_cells, height_cells] = self.map_cells;
        let [col, row] = block;
        if col >= width_cells.div_ceil(4) || row >= height_cells.div_ceil(4) {
            return Err(OverlayBlockResourceError::BlockOutOfRange {
                block,
                map_cells: self.map_cells,
            });
        }
        plan.validate(0).map_err(OverlayBlockResourceError::Plan)?;

        let (left, right, top, bottom) = block_rect(width_cells, height_cells, col, row);
        let (left, right, top, bottom) = (left * 4, right * 4, top * 4, bottom * 4);
        let subgrid = OverlaySubgrid {
            width: right - left,
            height: bottom - top,
        };
        let (width, height) = (subgrid.width as usize, subgrid.height as usize);
        let mut bytes = Vec::with_capacity(width * height);
        let display_stride = self.display_subgrid.width as usize;
        for y in top..bottom {
            let start = y as usize * display_stride + left as usize;
            bytes.extend(
                self.display_dwords[start..start + width]
                    .iter()
                    .map(|&word| fold_coverage_byte(word, 1)),
            );
        }
        let coverage = OverlayCoverage {
            bytes,
            alternate: self.alternate,
            dirty_version: false,
        };

        let corner_count = (width + 1) * (height + 1);
        let mut z = Vec::with_capacity(corner_count);
        let mut attrs = Vec::with_capacity(corner_count);
        let corner_stride = display_stride + 1;
        for y in top..=bottom {
            let start = y as usize * corner_stride + left as usize;
            let span = start..start + width + 1;
            z.extend_from_slice(&self.corners.z[span.clone()]);
            attrs.extend_from_slice(&self.corners.attrs[span]);
        }
        let corners = OverlayCornerSources {
            z: &z,
            attrs: &attrs,
        };
        let mut mesh = TerrainOverlayMesh::build_subgrid(subgrid, &coverage, &corners)
            .map_err(OverlayBlockResourceError::Mesh)?;
        for vertex in &mut mesh.vertices {
            let [x, y, z] = vertex.pos;
            let [screen_x, screen_y] = project([left + x as u32, top + y as u32], z);
            // 既有 GPU 按 mesh 宽高归一化，顶点 XY 用该块的网格单位编码。
            vertex.pos = [
                screen_x * subgrid.width as f32,
                screen_y * subgrid.height as f32,
                z,
            ];
        }
        Ok(OverlayBlockResources {
            mesh,
            plan: plan.clone(),
            storm406_bits,
        })
    }
}
