//! 悬崖阴影投影呈现链（E-0300 增补九 B／F、增补十 A/B、增补十一 C、增补二十三～四十；
//! 零新 REA job）与地形/悬崖接缝逐点审计。
//!
//! # 已闭合的数据面（引用）
//!
//! - `FUN_6f725030` 块矩形 → [`crate::render::terrain_cliff_shadow::block_rect`]
//! - `FUN_6f740ac0` 块级 quad 位置／法线 → `block_quad_positions`（k=0..3 角序
//!   TL,TR,BL,BR，与 `FUN_6f718400` 的 UV 流一一对应，增补九 K4）
//! - `FUN_6f718400` 块级槽 UV／非特殊格索引／节点 UV → `block_slot_uv`／`node_uv`
//! - `FUN_6f72abd0` 每块 16×16 掩码贴图记录（`MaskSet`）；块级标脏恒整幅
//!   `(0,0,16,16)`（E-0300 增补九 B5）；像素矩形→块集见 `dirty_blocks_for_rect`
//! - `FUN_6f737620` 投影 pass 门 `ctx+0x970&0x80 ∧ visible`（构造值 `0x7d91` 位 7/0 恒 1）；
//!   `FUN_6f737500` 逐块投影编排
//! - 投影 pass 设备态（增补十 B）：record 0 / unit0 mode 1（GL_MODULATE）/ blend mode 2
//!   （`SRC_ALPHA, ONE_MINUS_SRC_ALPHA`）＋ alpha test `GEQUAL 4/255`；六位生效
//!   `LIGHTING on, FOG on(pref), depthFunc LEQUAL, depthMask ON, CULL_FACE on, BACK`
//! - 掩码贴图采样（增补九 I2）：16×16，旗标 `0x01`（32bpp）／`0x21`（16bpp）⇒
//!   `LINEAR/LINEAR`、单层、`GL_CLAMP(0x2900)`／`CLAMP_TO_EDGE(0x812f)`
//!
//! # 未闭合与显式拒绝
//!
//! - E-0298 的 `war3map.shd` 静态影与 W3E 边界位已装入全局 `ctx+0x240` 网格。
//!   结构影的实例写入和活动窗的帧合成尚未接线（E-0264／E-0300）。生产路径仍无完整掩码输入，
//!   构造 GPU 链遇 `ShadowMaskSource::Pending` 返回 [`ShadowProjectionError::MaskPending`]。
//! - **地形/悬崖法线光照施加站未闭**（E-0252 R-G2）；本模块不把法线接入光照，
//!   `lighting_consumed` 恒 `false`。
//! - 投影设备态的 `GL_LIGHTING`/`GL_FOG` 位由引擎固定管线施加；本验证 GPU 链只实现
//!   可独立验证的 alpha-test／blend／depth／cull 与共享地形雾，不伪造固定管线光照。
//! - 裙边体保持门 0 空操作（`CliffDrawOp::Skirt`，E-0300 增补九 A1），本模块不发射。

use std::collections::BTreeMap;

use crate::render::device::BlendModeE0234;
use crate::render::terrain_cliff_band::CliffBand;
use crate::render::terrain_cliff_glstate::{
    alpha_ref, blend_dst, blend_src, projection_effective, PROJECTION_BLEND_MODE,
    PROJECTION_UNIT_MODE,
};
use crate::render::terrain_cliff_shadow::{
    block_origin_from_records, block_quad_positions, block_rect, block_slot_uv, node_uv,
    shadow_pass_plan, special_cell, ShadowPassPlan,
};
use crate::render::terrain_fog_lut::{FogDepth, FogLutSet};
use crate::render::terrain_fog_mask::{
    fill_mask, tex_upload_params, MaskRecord, MaskSet, MASK_SIZE,
};
use crate::render::terrain_geoset::block_grid;
use crate::render::terrain_normal::CornerRecordLoad;
use crate::render::wgpu;

mod gpu;
mod seam;
pub use gpu::{ShadowProjectionError, ShadowProjectionGpu};
pub use seam::{seam_audit, SeamAudit, SeamPoint};

// ── 地址与证据锚 ──

/// `FUN_6f737620`（投影 pass 编排）。
pub const FN_SHADOW_PASS: u32 = 0x6f73_7620;
/// `FUN_6f737500`（逐块投影绘制）。
pub const FN_SHADOW_BLOCK: u32 = 0x6f73_7500;
/// `FUN_6f72abd0`（ShadowTexture 记录全量重建）。
pub const FN_MASK_SET_BUILD: u32 = 0x6f72_abd0;
/// `FUN_6f727210`（掩码填充体）。
pub const FN_MASK_FILL: u32 = 0x6f72_7210;
/// `FUN_6f0eb600`（掩码 GL 上传参数）。
pub const FN_TEX_UPLOAD: u32 = 0x6f0e_b600;
/// 投影 pass 的 alpha 参考阈值 f32 位型（`ALPHAREF[2]/255 = 4/255`；E-0300 增补十 B）。
pub const PROJECTION_ALPHA_THRESHOLD_BITS: u32 = 0x3c80_8081;
/// 掩码贴图 32bpp 旗标（`MaskSet::rebuild(0)` = `0x01`；E-0300 增补九 I2）。
pub const MASK_FLAGS_32BPP: u32 = 0x01;
/// 掩码贴图 16bpp 旗标（`MaskSet::rebuild(1)` = `0x21`；E-0300 增补九 I2）。
pub const MASK_FLAGS_16BPP: u32 = 0x21;
/// 掩码单级 32bpp 字节数（16×16×4）。
pub const MASK_RGBA8_BYTES: usize = (MASK_SIZE * MASK_SIZE * 4) as usize;

// ── 状态与 Pending ──

/// 未闭合的投影输入面（结构化；不是错误回退）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShadowPending {
    /// 缺少完整的全局影字节与活动窗合成输入。
    ShadowPixelGridWriter,
    /// 投影 pass 运行期设备状态/像素实值（J6 他机，E-0300 增补九 I2）。
    RuntimeDeviceState,
}

impl ShadowPending {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ShadowPixelGridWriter => "shadow-pixel-grid-writer",
            Self::RuntimeDeviceState => "runtime-device-state",
        }
    }
}

/// 阴影投影呈现状态（运行期日志与测试的共同读取面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShadowProjectionStatus {
    /// 数据面计划在位（块级 quad／UV／掩码记录已生成）。
    pub data_present: bool,
    /// 投影 GPU 呈现已提交（本阶段恒 `false`：掩码像素源未闭）。
    pub presented: bool,
    /// 地形/悬崖法线光照已被着色消费（恒 `false`：光照施加站未闭）。
    pub lighting_consumed: bool,
    /// 剩余未决面（`None`＝无）。
    pub pending: Option<ShadowPending>,
}

impl ShadowProjectionStatus {
    /// E-0300 增补九 F 节：数据面存在但掩码像素源未闭时不得宣称呈现。
    pub fn from_plan(plan: Option<&ShadowProjectionPlan>) -> Self {
        Self {
            data_present: plan.is_some_and(|p| !p.blocks.is_empty()),
            presented: false,
            lighting_consumed: false,
            pending: Some(ShadowPending::ShadowPixelGridWriter),
        }
    }

    /// 审计字段（`shadow-data-present=yes/no shadow-presented=yes/no lighting-consumed=yes/no shadow-pending=<..>`）。
    pub fn audit_fields(&self) -> String {
        format!(
            "shadow-data-present={} shadow-presented={} lighting-consumed={} shadow-pending={}",
            if self.data_present { "yes" } else { "no" },
            if self.presented { "yes" } else { "no" },
            if self.lighting_consumed { "yes" } else { "no" },
            self.pending.map(ShadowPending::as_str).unwrap_or("none"),
        )
    }
}

// ── 数据面：块级投影计划 ──

/// 单块投影计划（位置／法线／UV／索引／掩码记录）。
#[derive(Debug, Clone, PartialEq)]
pub struct ShadowProjectionBlock {
    /// `CliffBand::blocks` 下标，普通块使用 `CliffBand::blocks.len()`。
    pub block: usize,
    /// 块列／行。
    pub col: u32,
    pub row: u32,
    /// 全块表下标 `col * block_rows + row`（`FUN_6f742500` 脏块下标同式）。
    pub mask_index: usize,
    /// `FUN_6f725030` 半开矩形 `(lo30, hi30, lo34, hi34)`。
    pub rect: (u32, u32, u32, u32),
    /// 块级 quad（`FUN_6f740ac0`）位置／法线。
    pub quad_positions: Vec<[f32; 3]>,
    pub quad_normals: Vec<[f32; 3]>,
    /// 块级槽 UV（`FUN_6f718400` 前段；角序与位置一一对应）。
    pub quad_uvs: Vec<[f32; 2]>,
    /// 块级非特殊格索引（`FUN_6f718400`；`b=4×格序`）。
    pub quad_indices: Vec<u16>,
    /// 逐条目逐节点投影顶点流：工作位置／法线／`node+0x64` UV。
    pub node_positions: Vec<Vec<[f32; 3]>>,
    pub node_normals: Vec<Vec<[f32; 3]>>,
    pub node_uvs: Vec<Vec<[f32; 2]>>,
    /// 掩码贴图记录（`FUN_6f72abd0` 每块一条；`None`＝块表不含该块）。
    pub mask_record: Option<MaskRecord>,
}

/// 投影数据面计划（`FUN_6f737620`／`FUN_6f737500` 输入）。
#[derive(Debug, Clone, PartialEq)]
pub struct ShadowProjectionPlan {
    /// 逐块投影几何（按所选块序）。
    pub blocks: Vec<ShadowProjectionBlock>,
    /// `FUN_6f737620` 编排（门／逐块早退／quad 段／回退门）。
    pub pass: ShadowPassPlan,
    /// 全块表掩码记录数（`block_grid` 乘积）。
    pub mask_count: usize,
}

/// 计划构造失败（输入不自洽＝结构化）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShadowPlanError {
    /// 记录宽高 < 2。
    EmptyGrid,
    /// 带块越出角记录域。
    BlockOutOfRange { block: usize },
    /// 块原点缺失（越界）。
    BlockOriginMissing { block: usize },
}

impl std::fmt::Display for ShadowPlanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyGrid => write!(f, "投影计划：角记录网格为空"),
            Self::BlockOutOfRange { block } => write!(f, "投影计划：带块 {block} 越出角记录域"),
            Self::BlockOriginMissing { block } => {
                write!(f, "投影计划：带块 {block} 缺块原点")
            }
        }
    }
}

impl std::error::Error for ShadowPlanError {}

/// 逐块投影计划（纯数据面）：复用 `block_rect`／`block_quad_positions`／`block_slot_uv`／
/// `node_uv`／`special_cell`／`MaskSet::rebuild`。
///
/// `record_width`＝角记录列数（`ctx+0xb4 + 1`）；`band.blocks[i].bounds` 必须等于
/// [`block_rect`] 结果。`flags`＝`ctx+0x970`（生产构造值 `CTX_FLAGS_CTOR`）。
#[allow(clippy::too_many_arguments)]
pub fn build_shadow_projection_plan(
    band: &CliffBand,
    records: &[CornerRecordLoad],
    z_full: &[f32],
    normals: &[[f32; 3]],
    record_width: u32,
    layer_cap: u8,
    flags: u16,
    depth_setting: u32,
) -> Result<ShadowProjectionPlan, ShadowPlanError> {
    build_projection_blocks(
        band,
        records,
        z_full,
        normals,
        record_width,
        layer_cap,
        flags,
        depth_setting,
        false,
    )
}

/// 地形投影计划，同时生成普通地形块和含悬崖节点的块（E-0300 增补九 B.9）。
/// 全块表使用 `col * block_rows + row` 次序，帧端可按可见块筛选。
#[allow(clippy::too_many_arguments)]
pub fn build_terrain_shadow_projection_plan(
    band: &CliffBand,
    records: &[CornerRecordLoad],
    z_full: &[f32],
    normals: &[[f32; 3]],
    record_width: u32,
    layer_cap: u8,
    flags: u16,
    depth_setting: u32,
) -> Result<ShadowProjectionPlan, ShadowPlanError> {
    build_projection_blocks(
        band,
        records,
        z_full,
        normals,
        record_width,
        layer_cap,
        flags,
        depth_setting,
        true,
    )
}

#[allow(clippy::too_many_arguments)]
fn build_projection_blocks(
    band: &CliffBand,
    records: &[CornerRecordLoad],
    z_full: &[f32],
    normals: &[[f32; 3]],
    record_width: u32,
    layer_cap: u8,
    flags: u16,
    depth_setting: u32,
    include_ground: bool,
) -> Result<ShadowProjectionPlan, ShadowPlanError> {
    if record_width < 2 {
        return Err(ShadowPlanError::EmptyGrid);
    }
    let record_rows = records.len() as u32 / record_width;
    if record_rows < 2 || records.len() != (record_width * record_rows) as usize {
        return Err(ShadowPlanError::EmptyGrid);
    }
    let w_cells = record_width - 1;
    let h_cells = record_rows - 1;
    let (block_cols, block_rows) = block_grid(record_width, record_rows);
    let total_blocks = (block_cols * block_rows) as usize;
    let mut mask_set = MaskSet::new();
    let all_blocks: Vec<(u32, u32)> = (0..block_cols)
        .flat_map(|c| (0..block_rows).map(move |r| (c, r)))
        .collect();
    mask_set.rebuild(&all_blocks, depth_setting);

    let mut band_blocks = BTreeMap::new();
    let mut selected = Vec::with_capacity(if include_ground {
        total_blocks
    } else {
        band.blocks.len()
    });
    for (bi, block) in band.blocks.iter().enumerate() {
        if block.col >= block_cols || block.row >= block_rows {
            return Err(ShadowPlanError::BlockOutOfRange { block: bi });
        }
        if include_ground {
            band_blocks.insert((block.col, block.row), bi);
        } else {
            selected.push((block.col, block.row, bi));
        }
    }
    if include_ground {
        selected.extend(all_blocks.into_iter().map(|(col, row)| {
            let bi = band_blocks
                .get(&(col, row))
                .copied()
                .unwrap_or(band.blocks.len());
            (col, row, bi)
        }));
    }

    let mut blocks = Vec::with_capacity(selected.len());
    let mut slots = Vec::with_capacity(selected.len());
    let mut quad_counts = Vec::with_capacity(selected.len());
    for (col, row, bi) in selected {
        let rect = block_rect(w_cells, h_cells, col, row);
        let origin = block_origin_from_records(records, record_width, col, row)
            .ok_or(ShadowPlanError::BlockOriginMissing { block: bi })?;
        let (quad_positions, quad_normals) =
            block_quad_positions(records, z_full, normals, record_width as usize, rect);
        let slot_uv = block_slot_uv(rect, &|c, r| {
            special_cell(records, record_width as usize, c, r, layer_cap)
        });
        let mut node_positions = Vec::new();
        let mut node_normals = Vec::new();
        let mut node_uvs = Vec::new();
        // 未放置条目（placement=None）节点不参与呈现队列，也不入投影计划。
        for entry in band
            .blocks
            .get(bi)
            .into_iter()
            .flat_map(|block| &block.entries)
        {
            if entry.placement.is_none() {
                continue;
            }
            for node in &entry.nodes {
                node_positions.push(node.working.clone());
                node_normals.push(node.normals.clone());
                node_uvs.push(
                    node.working
                        .iter()
                        .map(|p| node_uv(*p, origin))
                        .collect::<Vec<_>>(),
                );
            }
        }
        let mask_index = col as usize * block_rows as usize + row as usize;
        let mask_record = mask_set.records.get(mask_index).copied();
        blocks.push(ShadowProjectionBlock {
            block: bi,
            col,
            row,
            mask_index,
            rect,
            quad_positions,
            quad_normals,
            quad_uvs: slot_uv.uvs,
            quad_indices: slot_uv.indices,
            node_positions,
            node_normals,
            node_uvs,
            mask_record,
        });
        // 引擎槽编号由帧宿主分配。计划中的块已有几何槽，quad 段由索引计数门控。
        slots.push(Some(mask_index as u32));
        quad_counts.push(blocks.last().map_or(0, |b| b.quad_indices.len() as u32));
    }
    // E-0268 case 1 requests only the per-block pass. The cliff audit
    // models the load-path call with both passes enabled.
    let pass = shadow_pass_plan(flags, true, !include_ground, 0, &slots, &quad_counts);
    Ok(ShadowProjectionPlan {
        blocks,
        pass,
        mask_count: total_blocks.max(mask_set.len()),
    })
}

// ── 掩码像素源（显式供给 / Pending） ──

/// 单块 16×16 RGBA8 掩码像素（显式供给面）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShadowMaskBlock {
    /// 全块表下标（`mask_index`）。
    pub block: u32,
    /// 16×16 行主序 RGBA8（`MASK_RGBA8_BYTES` 字节）。
    pub pixels: Vec<u8>,
}

/// 掩码像素来源：生产 `Pending`（`ShadowPixel` 网格写方未闭）；测试/验证显式供给。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShadowMaskSource {
    /// 显式逐块掩码像素（验证面；非引擎推导）。
    Provided(Vec<ShadowMaskBlock>),
    /// 运行期真实来源未闭（不猜、不造默认网格）。
    Pending(ShadowPending),
}

// ── 投影 GPU 状态规格 ──

/// 投影 pass 的设备状态规格（真值全部来自 `terrain_cliff_glstate` 表与 E-0300 增补十 B）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProjectionGlStateSpec {
    /// GL blend mode（`ctx+0x3a0`＝fmt＝2）。
    pub blend_mode: u32,
    /// GL blend 因子原值 `(src, dst)`。
    pub blend_factors: (u32, u32),
    /// GL texture env mode（unit0＝1）。
    pub unit_mode: u32,
    /// alpha 参考原字节（`ALPHAREF[2]=4`）。
    pub alpha_ref: u8,
    /// alpha test 阈值 f32 位型。
    pub alpha_threshold_bits: u32,
    /// 六位生效位（base 0x7f、record 0）。
    pub effective: [bool; 6],
    /// wgpu 混合档（blend mode 2 → `BlendModeE0234::Alpha`）。
    pub wgpu_blend: BlendModeE0234,
    /// wgpu 深度比较（bit2 生效 → LEQUAL）。
    pub depth_compare: wgpu::CompareFunction,
    /// wgpu 深度写（bit3 生效 → ON）。
    pub depth_write: bool,
    /// wgpu 剔除面（bit4 生效 → GL 默认 BACK；正面 CCW）。
    pub cull_mode: Option<wgpu::Face>,
}

impl ProjectionGlStateSpec {
    /// 由已登记真值表推导；表越界/不一致＝`None`（结构化拒绝）。
    pub fn from_tables() -> Option<Self> {
        let effective = projection_effective();
        let src = blend_src(PROJECTION_BLEND_MODE)?;
        let dst = blend_dst(PROJECTION_BLEND_MODE)?;
        let alpha = alpha_ref(PROJECTION_BLEND_MODE)?;
        let depth_compare = if effective[2] {
            wgpu::CompareFunction::LessEqual
        } else {
            wgpu::CompareFunction::Always
        };
        Some(Self {
            blend_mode: PROJECTION_BLEND_MODE,
            blend_factors: (src, dst),
            unit_mode: PROJECTION_UNIT_MODE,
            alpha_ref: alpha,
            alpha_threshold_bits: PROJECTION_ALPHA_THRESHOLD_BITS,
            effective,
            wgpu_blend: BlendModeE0234::Alpha,
            depth_compare,
            depth_write: effective[3],
            cull_mode: effective[4].then_some(wgpu::Face::Back),
        })
    }
}

/// 掩码贴图采样器描述（E-0300 增补九 I2）：旗标 `0x01`/`0x21` ⇒ LINEAR/LINEAR、
/// 单层、`GL_CLAMP(0x2900)` 经扩展感知路径 → `CLAMP_TO_EDGE(0x812f)`。
pub fn shadow_mask_sampler_descriptor(depth_setting: u32) -> wgpu::SamplerDescriptor<'static> {
    let _flags = FogDepth::from_setting(depth_setting).texture_flags();
    wgpu::SamplerDescriptor {
        label: Some("war3-shadow-mask-sampler"),
        address_mode_u: wgpu::AddressMode::ClampToEdge,
        address_mode_v: wgpu::AddressMode::ClampToEdge,
        address_mode_w: wgpu::AddressMode::ClampToEdge,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Nearest,
        lod_min_clamp: 0.0,
        lod_max_clamp: 0.0, // (flags&3)∈{0,1} ∧ !(flags&0x10) ⇒ 单层（FUN_6f0eb600）
        compare: None,
        anisotropy_clamp: 1,
        border_color: None,
    }
}

/// 掩码贴图 GL 上传参数锚（E-0300 增补九 B7/I2：16×16、RGBA8/ARGB4、单层）。
pub fn shadow_mask_upload_params(depth_setting: u32) -> Option<(u32, u32, u32)> {
    let flags = FogDepth::from_setting(depth_setting).texture_flags();
    let p = tex_upload_params(flags, MASK_SIZE, MASK_SIZE, 0, true, false, 0).ok()?;
    Some((p.mag, p.min, p.levels.len() as u32))
}

/// 掩码填充面便利函数：用已登记的 `fill_mask` 由显式 A/B 网格生成块掩码像素
/// （测试/验证面；运行期 A/B 网格来源仍未闭）。
#[allow(clippy::too_many_arguments)]
pub fn fill_mask_block(
    luts: &FogLutSet,
    grid: &[u8],
    dirty_window: &[u8],
    width_cells: u32,
    window: (i32, i32, i32, i32),
    block: (u32, u32),
    boundary: bool,
    depth_setting: u32,
) -> Option<Vec<u8>> {
    let depth = FogDepth::from_setting(depth_setting);
    let rgba = luts.inline_rgba();
    let argb4 = luts.inline_argb4();
    let res = fill_mask(
        depth,
        &rgba,
        &argb4,
        grid,
        dirty_window,
        width_cells,
        window,
        block,
        boundary,
        false,
    )
    .ok()?;
    let pixels = res.pixels?;
    if depth_setting == 0 {
        Some(pixels)
    } else {
        Some(crate::render::terrain_fog_mask::row_convert_argb4(
            &pixels,
            MASK_SIZE as usize,
            MASK_SIZE as usize,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projection_state_table_anchors() {
        let spec = ProjectionGlStateSpec::from_tables().expect("静态表");
        assert_eq!(spec.blend_mode, 2);
        assert_eq!(spec.blend_factors, (0x302, 0x303));
        assert_eq!(spec.unit_mode, 1);
        assert_eq!(spec.alpha_ref, 4);
        assert_eq!(spec.alpha_threshold_bits, 0x3c80_8081);
        assert_eq!(spec.effective, [true; 6]);
        assert_eq!(spec.depth_compare, wgpu::CompareFunction::LessEqual);
        assert!(spec.depth_write);
        assert_eq!(spec.cull_mode, Some(wgpu::Face::Back));
        assert_eq!(shadow_mask_upload_params(0), Some((0x2601, 0x2601, 1)));
        assert_eq!(shadow_mask_upload_params(1), Some((0x2601, 0x2601, 1)));
        let s = shadow_mask_sampler_descriptor(0);
        assert_eq!(s.mag_filter, wgpu::FilterMode::Linear);
        assert_eq!(s.min_filter, wgpu::FilterMode::Linear);
        assert_eq!(s.address_mode_u, wgpu::AddressMode::ClampToEdge);
        assert_eq!(s.address_mode_v, wgpu::AddressMode::ClampToEdge);
        assert_eq!(s.lod_max_clamp, 0.0);
        assert_eq!(FogDepth::from_setting(0).texture_flags(), MASK_FLAGS_32BPP);
        assert_eq!(FogDepth::from_setting(1).texture_flags(), MASK_FLAGS_16BPP);
        assert!(gpu::SHADOW_SHADER_SRC.contains("bitcast<f32>(0x3c808081u)"));
        assert_eq!(
            crate::render::terrain_cliff_shadow::FLAG_PROJECTION_PASS,
            0x0080
        );
    }

    #[test]
    fn status_audit_fields_distinguish_unclosed_faces() {
        let st = ShadowProjectionStatus {
            data_present: true,
            presented: false,
            lighting_consumed: false,
            pending: Some(ShadowPending::ShadowPixelGridWriter),
        };
        assert_eq!(
            st.audit_fields(),
            "shadow-data-present=yes shadow-presented=no lighting-consumed=no shadow-pending=shadow-pixel-grid-writer"
        );
        let st = ShadowProjectionStatus::from_plan(None);
        assert_eq!(
            st.audit_fields(),
            "shadow-data-present=no shadow-presented=no lighting-consumed=no shadow-pending=shadow-pixel-grid-writer"
        );
    }
}
