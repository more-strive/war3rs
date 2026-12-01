//! 水体脏重建门与单块单层逐帧更新/绘制提交全链
//! （E-0300 增补十二 A 节；`terrain_water_geom` 子模块）。

use crate::render::terrain_block_bounds::BlockSphere;
use crate::render::terrain_cliff_device::{
    DeviceCall, VertexFormat, VertexStream, LIGHT_CELL_KIND,
};
use crate::render::terrain_cliff_model::TextureKey;

use super::{
    WaterBlockSlot, FN_WATER_RENDER_CALLBACK, WATER_CONST_NORMAL, WATER_DIRTY_FIRST_BUILD,
    WATER_DIRTY_MESH_BIT, WATER_DIRTY_SHORE_BIT, WATER_DRAW_MODE, WATER_RENDER_GATE_BIT,
    WATER_SORT_PRIORITY, WATER_STAT_BUCKET,
};

/// `FUN_6f721a50` 水体侧脏重建动作。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaterDirtyAction {
    /// `0x8000` 首建走 `FUN_6f717820`（内调 `6f718a70` 建水体＋岸波，再调 `6f71f370` 算块 z 界）。
    FirstBuild,
    /// `bit1`（`0x0002`）脏水体：调 `FUN_6f718a70` 并清 `bit1`。
    RebuildWaterMesh,
    /// `bit6`（`0x0040`）脏岸波：调 `FUN_6f718780` 并清 `bit6`。
    RebuildShoreWaves,
}

/// `FUN_6f721a50` 水体相关脏位分派：返回触发动作序与清位后的剩余脏字。
pub fn dispatch_water_dirty(dirty_flags: u16) -> (Vec<WaterDirtyAction>, u16) {
    if dirty_flags & WATER_DIRTY_FIRST_BUILD != 0 {
        return (vec![WaterDirtyAction::FirstBuild], 0);
    }
    let mut actions = Vec::new();
    let mut rem = dirty_flags;
    if rem & WATER_DIRTY_MESH_BIT != 0 {
        actions.push(WaterDirtyAction::RebuildWaterMesh);
        rem &= !WATER_DIRTY_MESH_BIT;
    }
    if rem & WATER_DIRTY_SHORE_BIT != 0 {
        actions.push(WaterDirtyAction::RebuildShoreWaves);
        rem &= !WATER_DIRTY_SHORE_BIT;
    }
    (actions, rem)
}

/// `FUN_6f63e110`：四通道定点颜色乘法，每字节 `(a * b) / 255`。
pub const fn mul_color_255(c1: u32, c2: u32) -> u32 {
    let b0 = ((c1 & 0xff) * (c2 & 0xff)) / 255;
    let b1 = (((c1 >> 8) & 0xff) * ((c2 >> 8) & 0xff)) / 255;
    let b2 = (((c1 >> 16) & 0xff) * ((c2 >> 16) & 0xff)) / 255;
    let b3 = (((c1 >> 24) & 0xff) * ((c2 >> 24) & 0xff)) / 255;
    b0 | (b1 << 8) | (b2 << 16) | (b3 << 24)
}

/// `FUN_6f72f790` 逐帧位置/UV 更新与纹理选帧结果（`ctx+0x73c == 0` 常规路径）。
#[derive(Debug, Clone, PartialEq)]
pub struct WaterFrameUpdate {
    /// `ctx+0x748`：叠加 `water_info[+0x164]` 后的顶点位置。
    pub positions: Vec<[f32; 3]>,
    /// `ctx+0x758`：叠加 `water_info[+0x15c/+0x160]` 后的顶点 UV。
    pub uvs: Vec<[f32; 2]>,
    /// `*tex_out`：`water_info[+0x144][ water_info[+0x178] ]`。
    pub texture_handle: u32,
}

/// `FUN_6f72f790(block, layer_idx, &tex_out)`：逐帧位置 Z 偏移、UV 滚动偏移与纹理帧选择。
/// 附加形变层 `ctx+0x73c`（`FUN_6f727660`）保持显式空态边界。
pub fn update_water_frame(
    slot: &WaterBlockSlot,
    u_off: f32,
    v_off: f32,
    z_off: f32,
    tex_handles: &[u32],
    tex_idx: usize,
) -> WaterFrameUpdate {
    let positions = slot
        .positions
        .iter()
        .map(|&[x, y, z]| [x, y, z + z_off])
        .collect();
    let uvs = slot
        .uvs
        .iter()
        .map(|&[u, v]| [u + u_off, v + v_off])
        .collect();
    let texture_handle = tex_handles.get(tex_idx).copied().unwrap_or(0);
    WaterFrameUpdate {
        positions,
        uvs,
        texture_handle,
    }
}

/// `FUN_6f72f6e0(block, layer_idx)`：逐顶点两步 `FUN_6f63e110` 调制——先乘全局水体色调 `ctx+0x324`，
/// 再与 `FUN_6f725d90(slot_pos)` 采得的迷雾色（强置 `alpha = 0xff`）相乘写入 `ctx+0x768`。
pub fn modulate_water_colors(
    slot_colors: &[u32],
    slot_positions: &[[f32; 3]],
    global_tint: u32,
    mut sample_fog_color: impl FnMut([f32; 3]) -> u32,
) -> Vec<u32> {
    slot_colors
        .iter()
        .zip(slot_positions.iter())
        .map(|(&base, &pos)| {
            let tinted = mul_color_255(base, global_tint);
            let fog_opaque = sample_fog_color(pos) | 0xff00_0000;
            mul_color_255(tinted, fog_opaque)
        })
        .collect()
}

/// `FUN_6f714040` 投入排序队列 `FUN_6f1390c0` 的单条水体绘制项。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaterSubmitItem {
    /// 块序。
    pub block_idx: usize,
    /// 水层下标（逆序 `layer_count - 1 ..= 0`）。
    pub layer_idx: usize,
    /// 块包围球（`FUN_6f726500`）。
    pub sphere: BlockSphere,
    /// 排序优先级（`-100`）。
    pub priority: i32,
    /// 延迟回调地址（`0x6f743b20`→`FUN_6f737960`）。
    pub callback: u32,
}

/// `FUN_6f714040` 可见水体提交编排：门 `ctx+0x970 & 0x10`，逆序水层遍历可见块以优先级 `-100`
/// 投入排序队列（末尾岸波精灵提交 `FUN_6f713c20` 归精灵呈现面）。
pub fn collect_water_submit_queue(
    ctx_970: u32,
    layer_count: usize,
    visible_blocks: &[(usize, BlockSphere)],
) -> Vec<WaterSubmitItem> {
    if ctx_970 & WATER_RENDER_GATE_BIT == 0 {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(layer_count * visible_blocks.len());
    for layer_idx in (0..layer_count).rev() {
        for &(block_idx, sphere) in visible_blocks {
            out.push(WaterSubmitItem {
                block_idx,
                layer_idx,
                sphere,
                priority: WATER_SORT_PRIORITY,
                callback: FN_WATER_RENDER_CALLBACK,
            });
        }
    }
    out
}

/// `FUN_6f737960(block, layer_idx)` 单块单层水体绘制提交产物与设备调用流。
#[derive(Debug, Clone, PartialEq)]
pub struct WaterDrawEmission {
    /// 逐帧位置缓冲（`ctx+0x748`）。
    pub positions: Vec<[f32; 3]>,
    /// 逐帧 UV 缓冲（`ctx+0x758`）。
    pub uvs: Vec<[f32; 2]>,
    /// 逐帧调制顶点色缓冲（`ctx+0x768`）。
    pub colors: Vec<u32>,
    /// 索引缓冲（`slot+0x38`）。
    pub indices: Vec<u16>,
    /// 本帧选中的纹理句柄（`tex_out`）。
    pub texture_handle: u32,
    /// 设备状态 record 掩码（`water_info+0x158`）。
    pub record_mask: u32,
    /// 混合档（`water_info+0x154`）。
    pub blend_mode: u32,
    /// 统计桶（`1`）。
    pub stat_bucket: i32,
    /// 常量法线（`(0, 0, 1)`，stride = 0）。
    pub const_normal: [f32; 3],
    /// 设备调用边界流（`6f73a830`→`6f0e38e0(0)`/`38d0(3)`→`6f0e35b0`→`6f704950`→`6f705090`→`6f0e3670`）。
    pub calls: Vec<DeviceCall>,
}

/// `0x6f743b20 → FUN_6f737960(block, layer_idx)` 单块单层水体绘制提交全链。
#[allow(clippy::too_many_arguments)]
pub fn draw_water_block_layer(
    slot: &WaterBlockSlot,
    sphere: BlockSphere,
    u_off: f32,
    v_off: f32,
    z_off: f32,
    tex_handles: &[u32],
    tex_idx: usize,
    record_mask: u32,
    blend_mode: u32,
    global_tint: u32,
    sample_fog_color: impl FnMut([f32; 3]) -> u32,
) -> Option<WaterDrawEmission> {
    if slot.indices.is_empty() {
        return None;
    }
    let frame = update_water_frame(slot, u_off, v_off, z_off, tex_handles, tex_idx);
    let colors =
        modulate_water_colors(&slot.colors, &slot.positions, global_tint, sample_fog_color);
    let calls = vec![
        DeviceCall::SelectLightCell {
            kind: LIGHT_CELL_KIND,
            point: sphere.center,
        },
        DeviceCall::SetVertexFormat(VertexFormat::FALLBACK),
        DeviceCall::EmitVertexStream(VertexStream {
            count: frame.positions.len() as u32,
            pos_stride: 12,
            nrm_stride: 0,
            color_stride: 4,
            skin_stride: 0,
            uv0_stride: 8,
            uv1_stride: 0,
        }),
        DeviceCall::BindTexture {
            key: TextureKey::Resolved(format!("water:0x{:08x}", frame.texture_handle)),
            state: record_mask,
            blend: blend_mode,
        },
        DeviceCall::DrawIndexed {
            mode: WATER_DRAW_MODE,
            count: slot.indices.len() as u32,
        },
        DeviceCall::EndBatch,
    ];
    Some(WaterDrawEmission {
        positions: frame.positions,
        uvs: frame.uvs,
        colors,
        indices: slot.indices.clone(),
        texture_handle: frame.texture_handle,
        record_mask,
        blend_mode,
        stat_bucket: WATER_STAT_BUCKET,
        const_normal: WATER_CONST_NORMAL,
        calls,
    })
}
