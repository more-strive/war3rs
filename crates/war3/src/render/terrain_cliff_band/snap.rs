//! 逐节点逐顶点吸附（E 节 6：`FUN_6f714650`）与吸附计数。

use super::context::{payload, rec};
use super::placement::clamp_axis;
use super::*;

/// 吸附计数（`out_of_range_detail` 含 f32 坐标，故不派生 `Eq`）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SnapStats {
    /// 顶点总数。
    pub vertices: u32,
    /// 近角门命中（snap=1）数。
    pub near: u32,
    /// z 回写数。
    pub written: u32,
    /// 双线性入口门不过数。
    pub gate_miss: u32,
    /// snap 顶点取到边界角占位载荷的法线数（继承未决）。
    pub boundary_payload: u32,
    /// 世界→格越界顶点数（引擎越界读处；本层不吸）。
    pub out_of_range: u32,
    /// 越界顶点明细。
    pub out_of_range_detail: Vec<SnapOutOfRange>,
}

/// E 节 6：`FUN_6f714650`——逐节点逐顶点 `FUN_6f714520`。世界→格键→`(row,col)=(key/(W+1),
/// key%(W+1))`→四角（dx／dy 钳 [0,W]／[0,H]）→高度 [`corner_height_snap`] 与法线载荷→
/// 原点 `records[(W+1)·row+col]` 解码→近角门→[`bilinear`]→[`writeback_gate`]。世界→格
/// 越界（引擎无防护）＝该顶点不吸、计入 [`SnapStats::out_of_range`]。
pub fn snap_entry(ctx: &CliffBandCtx, entry: &mut CliffEntry, flag: bool) -> SnapStats {
    let mut st = SnapStats::default();
    let width = ctx.width as usize;
    for (ni, node) in entry.nodes.iter_mut().enumerate() {
        for i in 0..node.working.len() {
            st.vertices += 1;
            let (x, y) = (node.working[i][0], node.working[i][1]);
            let Some((row, col)) = world_to_cell(ctx, x, y)
                .filter(|&key| (key as usize) < ctx.records.len())
                .map(|key| (key as usize / width, key as usize % width))
            else {
                st.out_of_range += 1;
                st.out_of_range_detail.push(SnapOutOfRange {
                    node: ni,
                    vertex: i,
                    xy: (x, y),
                });
                continue;
            };
            let mut heights = [0.0f32; 4];
            let mut loads = [[0.0f32; 3]; 4];
            for k in 0..4 {
                let cc = clamp_axis(col as i32 + CORNER_DX[k], ctx.w());
                let rr = clamp_axis(row as i32 + CORNER_DY[k], ctx.h());
                heights[k] = corner_height_snap(rec(ctx, rr as usize, cc as usize));
                loads[k] = *payload(ctx, rr as usize, cc as usize);
            }
            let origin = record_origin(rec(ctx, row, col));
            let mut io = [x - origin[0], y - origin[1], node.working[i][2]];
            let snap = flag && near_corner_gate(io[0], io[1]);
            let (gate, blended) = bilinear(&mut io, &heights, snap, &loads);
            if !gate {
                st.gate_miss += 1;
            }
            if snap {
                st.near += 1;
            }
            let mut flags = SnapFlags::NONE;
            if writeback_gate(node.working[i][2], io[2]) {
                node.working[i][2] = io[2];
                st.written += 1;
                flags = flags | SnapFlags::WRITTEN;
            }
            if let Some(normal) = blended {
                if loads.iter().any(|p| *p == [0.0; 3]) {
                    flags = flags | SnapFlags::PENDING_NORMAL;
                    st.boundary_payload += 1;
                }
                node.normals[i] = normal;
            }
            let sticky = entry.snap_flags[ni][i];
            if sticky.pending_normal() {
                flags = flags | SnapFlags::PENDING_NORMAL;
            }
            entry.snap_flags[ni][i] = flags;
        }
    }
    st
}
