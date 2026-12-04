//! 水体每块网格几何、深度色 256 项 LUT、帧动画步进、岸波门与绘制提交全链
//! （E-0300 增补十二 A–D 节消费·w44⑭ W15 写码窗；零新 REA job）。
//!
//! # 证据契约（Game.dll `e04d1716…` 真字节 `uc_emu32` 对拍；摘要
//! `evidence/summaries/e0300-w14-watergeom-probe.txt` sha256 `858038e7…`，PASS=12/FAIL=0）
//!
//! | 体 | 式 | 本层转录 |
//! |---|---|---|
//! | `FUN_6f72b270`/`6f71ef30`/`6f742f80` | `UI\MiscData.txt` `[Water]` 读 `MinDepth`/`MaxDepth`/`DeepLevel`，`mid = trunc(((DeepLevel - MinDepth)/(MaxDepth - MinDepth))*255.0f)`，两段线性插值填 256 项 RGBA LUT（`[0..=mid]` `SMin→SMax`、`[mid..=255]` `DMin→DMax`），按深度查表（`<=MinDepth` 取 `LUT[0]`、`>=MaxDepth` 取 `LUT[255]`） | [`WaterDepthConfig`]·[`WaterDepthLut`]·[`lookup_water_color`] |
//! | `FUN_6f71a0f0`/`6f718a70` | 4 角任一 `FUN_6f72e430(rec, layer, 0.0f) != 0` 判水格；逐水格生成 `4N` 位置 `(x,y,water_z)`、UV `((col%cells)+dx)/cells`（有符号余数）、顶点色 `lookup(water_z - full_z(7))`、`6N` u16 索引 `[4q,4q+1,4q+2,4q+2,4q+1,4q+3]` | [`is_water_cell`]·[`build_water_block_slot`] |
//! | `FUN_6f715270`/`6f715110` | Z 振荡（`maxZ`/`minZ` 钳界翻向）、U/V 步进（`revX`/`revY` 往复或 ±1.0 环绕）、纹理帧索引 `period=numTex/texRate` 截断取余＋`texOffset` 模 `numTex`；岸波推进参 `(dt*1000, z_off+0.1)` | [`step_water_anim`]·[`shore_wave_step_params`] |
//! | `FUN_6f721d60`/`6f718780` | `964 && (968 || 96c)`；`968`/`96c` 按 `FUN_6f72cf30` 分流悬崖/缓坡岸波；4-bit 掩码位权 `[2,1,8,4]@0x6fa583e4` 查 `0x6fa59450` 16 项 `(kind, angle_deg)` 表（转弧度 `×0.017453292`） | [`shore_waves_enabled`]·[`SHORE_WAVE_TABLE`]·[`plan_block_shore_waves`] |
//! | `FUN_6f721a50`/`6f714040`/`6f737960`/`6f72f790`/`6f72f6e0`/`6f63e110`/`6f73a830` | `0x8000`/`bit1`/`bit6` 脏重建门；逆序水层遍历可见块以优先级 `-100` 投入 `0x6f743b20`；逐帧 Z/UV 偏移与纹理选帧；两步 `(a*b)//255` 顶点色调制（全局色调 `ctx+0x324` × 迷雾色强置 `alpha=0xff`）；块球心光源 `(8, center)` 与设备调用流（格式 `(0,3)`、常量法线 `(0,0,1)` stride 0、`bind_texture(tex,+0x158,+0x154)`、`draw_indexed(mode=3,bucket=1)`、`end_batch`） | [`dispatch_water_dirty`]·[`collect_water_submit_queue`]·[`update_water_frame`]·[`modulate_water_colors`]·[`draw_water_block_layer`] |
//!
//! # 边界（如实，不猜）
//!
//! - 水体主体几何、深度色 LUT、帧动画与绘制提交全落，销案 `GeosetUnsupported::LayerRingBand`；
//! - 岸波 MDX 精灵条目链、逐帧推进（1/128 半值取偶网格采样 `FUN_6f7231a0`、高度解码、动画树 `6f12ef70`、变换写入口 `6f12f270`）
//!   与五类渲染树队列（`FUN_6f713c20`→`6f139190`→`6f137af0`）已于 W17 落入 [`shore_sprite`] 子模块
//!   （E-0300 增补十三 A–G 节消费；`6f77a360` 动画步进内部与 `6f12e120` 两标量语义沿留待桥复核边界）；
//! - 附加形变层 `ctx+0x73c`（`FUN_6f727660`）保持显式空态边界，逐顶点迷雾色采样 `FUN_6f725d90(pos)` 为显式入参。

pub mod anim_device;
mod lut_anim;
pub mod shore_sprite;
mod submit;

pub use anim_device::{
    apply_sprite_xform_flags, build_sprite_trs_matrix, forward_gx_vertex_stream, step_model_anim,
    GxMatShadowState, GxStreamCallerBoundary, GxVertexStreamForwarded, GxVertexStreamInput,
    ModelAnimSeqDef, ModelAnimSeqState, ModelAnimState, ANIM_FLAG_EMITTERS_ACTIVE,
    ANIM_FLAG_PAUSED, ANIM_FLAG_RESET_DT_ONCE, CNULL_STATUS_GLOBAL_VA, CNULL_STATUS_VFT_VA,
    FN_GX_BIND_MAT, FN_GX_DEV_SLOT26_STREAM, FN_GX_DEV_SLOT38_MAT, FN_GX_SET_VERTEX_STREAM,
    FN_MODEL_ANIM_STEP_INNER, FN_MODEL_GLOBAL_SEQ_STEP, FN_MODEL_SEQ_ADVANCE,
    FN_MODEL_SEQ_EUCLID_MOD, FN_SPRITE_APPLY_XFORM, GX_STREAM_SENTINEL_COLOR,
    GX_STREAM_SENTINEL_COLOR_VA, GX_STREAM_SENTINEL_NORM, GX_STREAM_SENTINEL_NORM_VA,
    GX_STREAM_SENTINEL_UV_VA, SEQ_STATE_FLAG_FINISHED_ONCE, SPRITE_ANGLE_EPS,
    SPRITE_FLAG_NON_UNIT_SCALE, SPRITE_SCALE_EPS,
};

pub use lut_anim::{
    fill_water_lut_segment, lookup_water_color, plan_block_shore_waves, shore_wave_cell_gate,
    shore_wave_step_params, shore_waves_enabled, step_water_anim, ShoreWaveEntry,
    ShoreWavePlacement, WaterAnimParams, WaterAnimState, WaterDepthConfig, WaterDepthLut,
    SHORE_WAVE_TABLE,
};
pub use shore_sprite::{
    decode_shore_height, decode_shore_plan_xy, plan_shore_sprite_entry, push_render_queue,
    sample_shore_grid, shore_grid_cell_axis, shore_steps_ms, sort_render_queue_by_dist_sq_desc,
    step_sprite_anim_tree, submit_shore_sprite_slots, submit_sprite_render_tree,
    tick_shore_sprite_slots, RenderPassObject, RenderQueueCategory, RenderQueueEntry,
    ShoreEntryContainer, ShoreSpriteCreation, ShoreSpriteEntry, ShoreSpriteSlot,
    ShoreSpriteXformWrite, ShoreTickReport, SpriteAnimNode, SpriteEventEntry, SpriteRenderNode,
    TriggeredSpriteEvent,
};
pub use submit::{
    collect_water_submit_queue, dispatch_water_dirty, draw_water_block_layer,
    draw_water_block_layer_gated, modulate_water_colors, mul_color_255, update_water_frame,
    update_water_frame_gated, WaterDeformGate, WaterDirtyAction, WaterDrawEmission,
    WaterFrameUpdate, WaterSubmitItem,
};

use crate::render::terrain_block_bounds::{decode_water_raw_z, WATER_FLAG_BIT};
use crate::render::terrain_cliff_shadow::{block_rect, decode_block_origin};
use crate::render::terrain_normal::{full_z_at, CornerRecordLoad};

// ── 地址与常量锚（E-0300 增补十二 A–C） ──

/// `FUN_6f721a50`（块脏位分派门：`0x8000`／`bit1`／`bit6`）。
pub const FN_WATER_DIRTY_DISPATCH: u32 = 0x6f72_1a50;
/// `FUN_6f717820`（首建体：调 `6f718a70` 建水体与岸波，再调 `6f71f370` 算块 z 界）。
pub const FN_WATER_FIRST_BUILD: u32 = 0x6f71_7820;
/// `FUN_6f718a70`（单块全部水层网格构建体）。
pub const FN_WATER_BUILD_BLOCK: u32 = 0x6f71_8a70;
/// `FUN_6f71a0f0`（水格谓词：4 角任一 `FUN_6f72e430(rec, layer, 0.0f) != 0`）。
pub const FN_WATER_CELL_PRED: u32 = 0x6f71_a0f0;
/// `FUN_6f72b270`（读 `UI\MiscData.txt` `[Water]` 并构 256 项深度色 LUT）。
pub const FN_WATER_LUT_BUILD: u32 = 0x6f72_b270;
/// `FUN_6f71ef30`（32bpp 两端点线性渐变段填充体）。
pub const FN_WATER_LUT_SEGMENT: u32 = 0x6f71_ef30;
/// `FUN_6f742f80`（按水深查 256 项 LUT）。
pub const FN_WATER_LUT_LOOKUP: u32 = 0x6f74_2f80;
/// `FUN_6f714040`（水体可见提交入口：`ctx+0x970 & 0x10`→逆序水层入队→尾调 `6f713c20`）。
pub const FN_WATER_RENDER_SUBMIT: u32 = 0x6f71_4040;
/// `FUN_6f1390c0`（排序绘制队列入队原语）。
pub const FN_WATER_SORT_QUEUE: u32 = 0x6f13_90c0;
/// `0x6f743b20`（排序队列延迟回调→`FUN_6f737960`）。
pub const FN_WATER_RENDER_CALLBACK: u32 = 0x6f74_3b20;
/// `FUN_6f737960`（单块单层水体绘制体）。
pub const FN_WATER_RING_DRAW: u32 = 0x6f73_7960;
/// `FUN_6f727fa0`（按水层号取块水体槽 `block+0x6c/+0x70`，跨步 `0x50` B）。
pub const FN_WATER_SLOT_GET: u32 = 0x6f72_7fa0;
/// `FUN_6f72f790`（逐帧位置 Z 偏移、UV 偏移与纹理选帧）。
pub const FN_WATER_FRAME_UPDATE: u32 = 0x6f72_f790;
/// `FUN_6f72f6e0`（逐顶点全局色调 × 迷雾色两步调制）。
pub const FN_WATER_COLOR_MODULATE: u32 = 0x6f72_f6e0;
/// `FUN_6f63e110`（四通道 `(a*b)//255` 定点颜色乘法）。
pub const FN_WATER_MUL_COLOR_255: u32 = 0x6f63_e110;
/// `FUN_6f725d90`（按世界坐标采样迷雾色）。
pub const FN_WATER_FOG_COLOR_SAMPLE: u32 = 0x6f72_5d90;
/// `FUN_6f73a830`（块球心光源提交：`FUN_6f726500`→`FUN_6f0cc650(8, center)`）。
pub const FN_WATER_LIGHT_SUBMIT: u32 = 0x6f73_a830;
/// `FUN_6f715270`（水体帧动画步进：Z 振荡／UV 往复或环绕／纹理帧索引）。
pub const FN_WATER_ANIM_STEP: u32 = 0x6f71_5270;
/// `FUN_6f715110`（岸波动画步进：`dt*1000` ms，Z 叠加 `+0x164 + 0.1f`）。
pub const FN_SHORE_ANIM_STEP: u32 = 0x6f71_5110;
/// `FUN_6f721d60`（岸波总开关：`964 && (968 || 96c)`）。
pub const FN_SHORE_SWITCH: u32 = 0x6f72_1d60;
/// `FUN_6f718780`（块级岸波重建：悬崖/缓坡分流＋4-bit 掩码查 16 项表）。
pub const FN_SHORE_BUILD_BLOCK: u32 = 0x6f71_8780;
/// `FUN_6f713c20`（可见块岸波精灵提交入口；MDX 精灵渲染归独立呈现面）。
pub const FN_SHORE_SUBMIT: u32 = 0x6f71_3c20;

/// 岸波 4 角掩码位权表地址（4×`u8` = `[2, 1, 8, 4]`）。
pub const SHORE_MASK_BITS_VA: u32 = 0x6fa5_83e4;
/// 岸波 16 项 `(kind, angle_deg)` 查表地址（16×8B）。
pub const SHORE_TABLE_VA: u32 = 0x6fa5_9450;

/// `UI\MiscData.txt` 归档内路径。
pub const MISCDATA_PATH: &str = "UI\\MiscData.txt";
/// 脏标记 `0x8000`：块首建（走 `FUN_6f717820`）。
pub const WATER_DIRTY_FIRST_BUILD: u16 = 0x8000;
/// 脏标记 `bit1`（`0x0002`）：脏水体网格（调 `FUN_6f718a70` 并清位）。
pub const WATER_DIRTY_MESH_BIT: u16 = 0x0002;
/// 脏标记 `bit6`（`0x0040`）：脏岸波（调 `FUN_6f718780` 并清位）。
pub const WATER_DIRTY_SHORE_BIT: u16 = 0x0040;
/// `ctx+0x970` 水体渲染总门位（`0x10`）。
pub const WATER_RENDER_GATE_BIT: u32 = 0x10;
/// 水体排序队列优先级（`-100`）。
pub const WATER_SORT_PRIORITY: i32 = -100;
/// `FUN_6f705090` 水体绘制统计桶（`1`）。
pub const WATER_STAT_BUCKET: i32 = 1;
/// `FUN_6f705090` 水体图元模式（`3`＝`GL_TRIANGLES`）。
pub const WATER_DRAW_MODE: u32 = 3;
/// `FUN_6f737960` 提交的常量法线 `(0.0, 0.0, 1.0)`（stride = 0）。
pub const WATER_CONST_NORMAL: [f32; 3] = [0.0, 0.0, 1.0];

/// 岸波 4 角掩码位权（`0x6fa583e4`，对应 `DX4=[0,1,0,1]`/`DY4=[0,0,1,1]`）。
pub const SHORE_MASK_BITS: [u8; 4] = [2, 1, 8, 4];
/// 角度转弧度因子（`[0x6fb6a66c]`，`0x3c8efa35`）。
pub const SHORE_DEG_TO_RAD: f32 = 0.017453292;
/// 岸波推进 Z 偏移增量（`[0x6f96fc34]`，`0x3dcccccd`）。
pub const SHORE_ANIM_Z_BIAS: f32 = 0.1;
/// 岸波放置格心偏移（`[0x6f98e00c]`，`0x42800000`＝半格 `64.0`）。
pub const SHORE_HALF_CELL: f32 = 64.0;

pub(crate) const DX4: [u32; 4] = [0, 1, 0, 1];
pub(crate) const DY4: [u32; 4] = [0, 0, 1, 1];

// ── 水格谓词与每块水体网格构建（FUN_6f71a0f0 / 6f718a70） ──

/// `FUN_6f72e430(rec, layer, threshold)`：检查角点带水旗且水面绝对高度高出地形逾 `threshold`。
pub fn water_corner_above(
    rec: &CornerRecordLoad,
    gz: f32,
    water_count: u32,
    layer_height: f32,
    threshold: f32,
) -> bool {
    if water_count == 0 || (rec.flags12 & WATER_FLAG_BIT) == 0 {
        return false;
    }
    let wz = decode_water_raw_z(rec.rec1) + layer_height;
    (wz - gz) > threshold
}

/// `FUN_6f71a0f0(col, row, layer_idx)`：4 角 `(col+dx, row+dy)` 任一满足 `FUN_6f72e430(..., 0.0f) != 0`。
#[allow(clippy::too_many_arguments)]
pub fn is_water_cell(
    records: &[CornerRecordLoad],
    width_cells: u32,
    col: u32,
    row: u32,
    layer_cap: u8,
    water_count: u32,
    layer_height: f32,
) -> bool {
    let stride = width_cells as usize + 1;
    for k in 0..4 {
        let cx = col + DX4[k];
        let cy = row + DY4[k];
        let idx = cy as usize * stride + cx as usize;
        let gz = full_z_at(records, stride, idx, layer_cap);
        if water_corner_above(&records[idx], gz, water_count, layer_height, 0.0) {
            return true;
        }
    }
    false
}

/// 单块单层水体槽几何（`block+0x6c/+0x70` 跨步 `0x50` B，由 `FUN_6f718a70` 构造）。
#[derive(Debug, Clone, PartialEq)]
pub struct WaterBlockSlot {
    /// 水层下标。
    pub layer_idx: usize,
    /// `slot+0x08`：`4N` 顶点位置 `(x, y, water_z)`。
    pub positions: Vec<[f32; 3]>,
    /// `slot+0x18`：`4N` 顶点 UV。
    pub uvs: Vec<[f32; 2]>,
    /// `slot+0x28`：`4N` 深度色 LUT 查表顶点色。
    pub colors: Vec<u32>,
    /// `slot+0x38`：`6N` u16 索引 `[4q, 4q+1, 4q+2, 4q+2, 4q+1, 4q+3]`。
    pub indices: Vec<u16>,
}

/// `FUN_6f718a70` 单层网格构建：统计块半开矩形 `[col_s,col_e)×[row_s,row_e)` 内水格数 `N`，
/// `N == 0` 返 `None`，否则生成 `4N` 顶点位置/UV/色与 `6N` 索引。
#[allow(clippy::too_many_arguments)]
pub fn build_water_block_slot(
    records: &[CornerRecordLoad],
    width_cells: u32,
    height_cells: u32,
    block_col: u32,
    block_row: u32,
    layer_cap: u8,
    water_count: u32,
    layer_idx: usize,
    layer_height: f32,
    cells: u32,
    lut: &WaterDepthLut,
) -> Option<WaterBlockSlot> {
    if water_count == 0 || cells == 0 {
        return None;
    }
    let (col_s, col_e, row_s, row_e) = block_rect(width_cells, height_cells, block_col, block_row);
    let mut quad_count = 0usize;
    for row in row_s..row_e {
        for col in col_s..col_e {
            if is_water_cell(
                records,
                width_cells,
                col,
                row,
                layer_cap,
                water_count,
                layer_height,
            ) {
                quad_count += 1;
            }
        }
    }
    if quad_count == 0 {
        return None;
    }

    let stride = width_cells as usize + 1;
    let inv_cells = 1.0f32 / (cells as f32);
    let cells_i32 = cells as i32;
    let mut positions = Vec::with_capacity(quad_count * 4);
    let mut uvs = Vec::with_capacity(quad_count * 4);
    let mut colors = Vec::with_capacity(quad_count * 4);
    let mut indices = Vec::with_capacity(quad_count * 6);
    let mut q = 0u16;

    for row in row_s..row_e {
        for col in col_s..col_e {
            if !is_water_cell(
                records,
                width_cells,
                col,
                row,
                layer_cap,
                water_count,
                layer_height,
            ) {
                continue;
            }
            let u_base = ((col as i32) % cells_i32) as f32 * inv_cells;
            let v_base = ((row as i32) % cells_i32) as f32 * inv_cells;
            for k in 0..4 {
                let cx = col + DX4[k];
                let cy = row + DY4[k];
                let idx = cy as usize * stride + cx as usize;
                let rec = &records[idx];
                let [x, y] = decode_block_origin(rec.rec0);
                let wz = decode_water_raw_z(rec.rec1) + layer_height;
                positions.push([x, y, wz]);
                let u = (DX4[k] as f32) * inv_cells + u_base;
                let v = (DY4[k] as f32) * inv_cells + v_base;
                uvs.push([u, v]);
                let gz = full_z_at(records, stride, idx, layer_cap);
                colors.push(lut.lookup(wz - gz));
            }
            let b = q * 4;
            indices.extend_from_slice(&[b, b + 1, b + 2, b + 2, b + 1, b + 3]);
            q += 1;
        }
    }

    Some(WaterBlockSlot {
        layer_idx,
        positions,
        uvs,
        colors,
        indices,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mul_color_and_shore_table_invariants() {
        assert_eq!(mul_color_255(0xffff_ffff, 0x8040_2010), 0x8040_2010);
        assert_eq!(mul_color_255(0, 0xffff_ffff), 0);
        assert_eq!(SHORE_WAVE_TABLE[0].kind, -1);
        assert_eq!(SHORE_WAVE_TABLE[15].kind, -1);
        assert_eq!(
            SHORE_WAVE_TABLE[5],
            ShoreWaveEntry {
                kind: 0,
                angle_deg: 0.0
            }
        );
        assert_eq!(SHORE_DEG_TO_RAD.to_bits(), 0x3c8e_fa35);
    }
}
