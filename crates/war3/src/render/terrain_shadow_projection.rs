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

use crate::loader::installroot::{hex_lower, Sha256};
use crate::render::device::BlendModeE0234;
use crate::render::model_shading::{SceneFog, SCENE_FOG_WGSL};
use crate::render::quad::write_rgba8_mips;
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

// ── 投影 GPU 验证链 ──

/// 投影 GPU 错误面（全部结构化）。
#[derive(Debug, Clone, PartialEq)]
pub enum ShadowProjectionError {
    /// 缺少完整的投影掩码像素源。
    MaskPending(ShadowPending),
    /// 计划为空。
    EmptyPlan,
    /// 显式掩码源缺少某块（或尺寸错）。
    MaskMissing { block: usize, mask_index: usize },
    /// 更新指向当前投影计划没有分配的掩码记录。
    UnknownMaskRecord(u32),
    /// 显式掩码字节数不符（须 16×16×4）。
    MaskSizeInvalid {
        block: usize,
        mask_index: usize,
        bytes: usize,
    },
    /// 顶点模式不受支持（只承载 mode 3/4）。
    UnsupportedMode { block: usize, mode: u32 },
    /// 索引越出本块顶点数。
    IndexOutOfRange {
        block: usize,
        index: u16,
        vertices: usize,
    },
    /// 目标格式失配（验证面＝Rgba8Unorm）。
    FormatMismatch {
        pipeline: wgpu::TextureFormat,
        target: wgpu::TextureFormat,
    },
    /// read back 映射失败。
    MapFailed,
}

impl std::fmt::Display for ShadowProjectionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MaskPending(p) => write!(f, "投影掩码源未闭：{}", p.as_str()),
            Self::EmptyPlan => write!(f, "投影计划为空"),
            Self::MaskMissing { block, mask_index } => {
                write!(f, "投影块 {block}（掩码记录 {mask_index}）缺显式掩码")
            }
            Self::UnknownMaskRecord(index) => write!(f, "投影计划没有掩码记录 {index}"),
            Self::MaskSizeInvalid {
                block,
                mask_index,
                bytes,
            } => write!(
                f,
                "投影块 {block}（掩码记录 {mask_index}）掩码字节 {bytes} ≠ {MASK_RGBA8_BYTES}"
            ),
            Self::UnsupportedMode { block, mode } => {
                write!(f, "投影块 {block} 图元模式 {mode} 未承载")
            }
            Self::IndexOutOfRange {
                block,
                index,
                vertices,
            } => write!(f, "投影块 {block} 索引 {index} 越界（顶点数 {vertices}）"),
            Self::FormatMismatch { pipeline, target } => {
                write!(f, "投影目标格式失配：{pipeline:?}≠{target:?}")
            }
            Self::MapFailed => write!(f, "投影 read back 映射失败"),
        }
    }
}

impl std::error::Error for ShadowProjectionError {}

const SHADOW_SHADER_SRC: &str = r#"
struct FrameUniforms {
    view_proj: mat4x4f,
    fog: vec4f,
    fog_color_enabled: vec4f,
};

struct VsOut {
    @builtin(position) pos: vec4f,
    @location(0) uv: vec2f,
    @location(1) depth: f32,
};

@group(0) @binding(0) var<uniform> frame: FrameUniforms;
@group(1) @binding(0) var mask_tex: texture_2d<f32>;
@group(1) @binding(1) var mask_samp: sampler;

// 投影节点/块级 quad 顶点 wire=FUN_6f0e35b0 格式 (0,2)：pos3f/normal3f/uv2f。
@vertex
fn vs(@location(0) pos: vec3f, @location(1) nrm: vec3f, @location(2) uv: vec2f) -> VsOut {
    var out: VsOut;
    out.pos = frame.view_proj * vec4f(pos, 1.0);
    out.depth = out.pos.w;
    out.uv = uv;
    return out;
}

// 投影 pass：unit0 mode=1（GL_MODULATE）→ 掩码贴图纹素；alpha test
// GEQUAL 4/255（ALPHAREF[2]/255，位型 0x3c80_8081，E-0300 增补十 B）；
// FOG 位按偏好开时沿共享地形雾函数（仅 RGB，alpha 保留）。
@fragment
fn fs(in: VsOut) -> @location(0) vec4f {
    let c = textureSample(mask_tex, mask_samp, in.uv);
    if (c.a < bitcast<f32>(0x3c808081u)) {
        discard;
    }
    if (frame.fog_color_enabled.w == 0.0) {
        return c;
    }
    return vec4f(fog_rgb(c.rgb, frame.fog_color_enabled.rgb, frame.fog, in.depth), c.a);
}
"#;

const SHADOW_FRAME_BYTES: u64 = 64 + 32;

struct ShadowDrawItem {
    bind_index: usize,
    first_index: u32,
    index_count: u32,
    strip: bool,
}

/// 投影 GPU 绘制对象（验证链；生产因掩码源未闭不构造）。
pub struct ShadowProjectionGpu {
    pipeline_list: wgpu::RenderPipeline,
    pipeline_strip: wgpu::RenderPipeline,
    view_buffer: wgpu::Buffer,
    view_bind: wgpu::BindGroup,
    mask_binds: Vec<wgpu::BindGroup>,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    draws: Vec<ShadowDrawItem>,
    format: wgpu::TextureFormat,
    mask_textures: BTreeMap<u32, (usize, wgpu::Texture)>,
    _sampler: wgpu::Sampler,
}

fn shadow_frame_bytes(view_proj: &[f32; 16]) -> Vec<u8> {
    let mut out = Vec::with_capacity(SHADOW_FRAME_BYTES as usize);
    for f in view_proj {
        out.extend_from_slice(&f.to_le_bytes());
    }
    out.extend_from_slice(&[0u8; 32]);
    out
}

fn shadow_interleave(pos: &[[f32; 3]], nrm: &[[f32; 3]], uv: &[[f32; 2]]) -> Vec<u8> {
    let n = pos.len().min(nrm.len()).min(uv.len());
    let mut out = Vec::with_capacity(n * 32);
    for i in 0..n {
        for f in pos[i] {
            out.extend_from_slice(&f.to_le_bytes());
        }
        for f in nrm[i] {
            out.extend_from_slice(&f.to_le_bytes());
        }
        for f in uv[i] {
            out.extend_from_slice(&f.to_le_bytes());
        }
    }
    out
}

impl ShadowProjectionGpu {
    /// 构建投影 GPU 链（仅在显式掩码源 `ShadowMaskSource::Provided` 下可构建；
    /// `Pending` 结构化拒 [`ShadowProjectionError::MaskPending`]）。
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        band: &CliffBand,
        plan: &ShadowProjectionPlan,
        masks: &ShadowMaskSource,
        format: wgpu::TextureFormat,
        view_proj: &[f32; 16],
        depth_setting: u32,
    ) -> Result<Self, ShadowProjectionError> {
        if plan.blocks.is_empty() {
            return Err(ShadowProjectionError::EmptyPlan);
        }
        let provided: &[ShadowMaskBlock] = match masks {
            ShadowMaskSource::Pending(p) => return Err(ShadowProjectionError::MaskPending(*p)),
            ShadowMaskSource::Provided(v) => v,
        };
        let spec = ProjectionGlStateSpec::from_tables().ok_or(ShadowProjectionError::EmptyPlan)?;
        let mut mask_by_block: BTreeMap<u32, &[u8]> = BTreeMap::new();
        for m in provided {
            mask_by_block.insert(m.block, m.pixels.as_slice());
        }
        let mut vbytes = Vec::new();
        let mut ibytes = Vec::new();
        let mut draws = Vec::new();
        let mut block_masks: Vec<&[u8]> = Vec::with_capacity(plan.blocks.len());
        for (bi, block) in plan.blocks.iter().enumerate() {
            let pixels = mask_by_block
                .get(&(block.mask_index as u32))
                .copied()
                .ok_or(ShadowProjectionError::MaskMissing {
                    block: bi,
                    mask_index: block.mask_index,
                })?;
            if pixels.len() != MASK_RGBA8_BYTES {
                return Err(ShadowProjectionError::MaskSizeInvalid {
                    block: bi,
                    mask_index: block.mask_index,
                    bytes: pixels.len(),
                });
            }
            block_masks.push(pixels);
            let bind_index = bi;
            // 块级 quad 段（FUN_6f737500：块+0x80≠0）：mode 3（FUN_6f705090）。
            if !block.quad_indices.is_empty() {
                let vcount = block.quad_positions.len();
                if let Some(&bad) = block.quad_indices.iter().find(|&&i| i as usize >= vcount) {
                    return Err(ShadowProjectionError::IndexOutOfRange {
                        block: bi,
                        index: bad,
                        vertices: vcount,
                    });
                }
                if block.quad_uvs.len() != vcount {
                    return Err(ShadowProjectionError::MaskSizeInvalid {
                        block: bi,
                        mask_index: block.mask_index,
                        bytes: block.quad_uvs.len(),
                    });
                }
                let base_v = (vbytes.len() / 32) as u32;
                vbytes.extend_from_slice(&shadow_interleave(
                    &block.quad_positions,
                    &block.quad_normals,
                    &block.quad_uvs,
                ));
                let base_i = (ibytes.len() / 4) as u32;
                for &i in &block.quad_indices {
                    ibytes.extend_from_slice(&(base_v + u32::from(i)).to_le_bytes());
                }
                draws.push(ShadowDrawItem {
                    bind_index,
                    first_index: base_i,
                    index_count: block.quad_indices.len() as u32,
                    strip: false,
                });
            }
            // 节点段：逐条目逐节点（FUN_6f737500 节点段）逐组（mode 3/4）。
            let band_block = band.blocks.get(block.block);
            let mut node_cursor = 0usize;
            if let Some(band_block) = band_block {
                for entry in &band_block.entries {
                    if entry.placement.is_none() {
                        continue;
                    }
                    for node in &entry.nodes {
                        let idx = node_cursor;
                        node_cursor += 1;
                        let pos = &block.node_positions[idx];
                        let nrm = &block.node_normals[idx];
                        let uv = &block.node_uvs[idx];
                        let vcount = pos.len();
                        if vcount == 0 {
                            continue;
                        }
                        for group in &node.groups {
                            let strip = match group.mode {
                                3 => false,
                                4 => true,
                                other => {
                                    return Err(ShadowProjectionError::UnsupportedMode {
                                        block: bi,
                                        mode: other,
                                    })
                                }
                            };
                            if let Some(&bad) =
                                group.indices.iter().find(|&&i| i as usize >= vcount)
                            {
                                return Err(ShadowProjectionError::IndexOutOfRange {
                                    block: bi,
                                    index: bad,
                                    vertices: vcount,
                                });
                            }
                            if group.indices.is_empty() {
                                continue;
                            }
                            let base_v = (vbytes.len() / 32) as u32;
                            vbytes.extend_from_slice(&shadow_interleave(pos, nrm, uv));
                            let base_i = (ibytes.len() / 4) as u32;
                            for &i in &group.indices {
                                ibytes.extend_from_slice(&(base_v + u32::from(i)).to_le_bytes());
                            }
                            draws.push(ShadowDrawItem {
                                bind_index,
                                first_index: base_i,
                                index_count: group.indices.len() as u32,
                                strip,
                            });
                        }
                    }
                }
            }
        }
        if draws.is_empty() {
            return Err(ShadowProjectionError::EmptyPlan);
        }
        let mut mask_textures = BTreeMap::new();
        let mut mask_views = Vec::with_capacity(block_masks.len());
        for (bi, (block, pixels)) in plan.blocks.iter().zip(block_masks).enumerate() {
            let (_, texture) = mask_textures.entry(block.mask_index as u32).or_insert_with(|| {
                let texture = device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("war3-shadow-mask"),
                    size: wgpu::Extent3d {
                        width: MASK_SIZE,
                        height: MASK_SIZE,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: wgpu::TextureFormat::Rgba8Unorm,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                    view_formats: &[],
                });
                write_rgba8_mips(device, queue, &texture, MASK_SIZE, MASK_SIZE, &[(0, pixels)]);
                (bi, texture)
            });
            mask_views.push(texture.create_view(&wgpu::TextureViewDescriptor::default()));
        }
        let sampler = device.create_sampler(&shadow_mask_sampler_descriptor(depth_setting));

        let frame_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("war3-shadow-frame-bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(SHADOW_FRAME_BYTES),
                },
                count: None,
            }],
        });
        let mask_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("war3-shadow-mask-bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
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
        let frame_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-shadow-frame"),
            size: SHADOW_FRAME_BYTES,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&frame_buffer, 0, &shadow_frame_bytes(view_proj));
        let frame_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("war3-shadow-frame-bg"),
            layout: &frame_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &frame_buffer,
                    offset: 0,
                    size: None,
                }),
            }],
        });
        let mask_binds: Vec<wgpu::BindGroup> = mask_views
            .iter()
            .map(|view| {
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("war3-shadow-mask-bg"),
                    layout: &mask_bgl,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: wgpu::BindingResource::TextureView(view),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::Sampler(&sampler),
                        },
                    ],
                })
            })
            .collect();

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("war3-shadow-shader"),
            source: wgpu::ShaderSource::Wgsl(std::borrow::Cow::Owned(
                [SHADOW_SHADER_SRC, SCENE_FOG_WGSL].concat(),
            )),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("war3-shadow-pl"),
            bind_group_layouts: &[Some(&frame_bgl), Some(&mask_bgl)],
            immediate_size: 0,
        });
        let vertex_attrs = [
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x3,
                offset: 0,
                shader_location: 0,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x3,
                offset: 12,
                shader_location: 1,
            },
            wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x2,
                offset: 24,
                shader_location: 2,
            },
        ];
        let make_pipeline = |topology: wgpu::PrimitiveTopology| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("war3-shadow-pipeline"),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs"),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: 32,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &vertex_attrs,
                    })],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: Some(wgpu::BlendState {
                            color: wgpu::BlendComponent {
                                src_factor: wgpu::BlendFactor::SrcAlpha,
                                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                                operation: wgpu::BlendOperation::Add,
                            },
                            alpha: wgpu::BlendComponent {
                                src_factor: wgpu::BlendFactor::SrcAlpha,
                                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                                operation: wgpu::BlendOperation::Add,
                            },
                        }),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                primitive: wgpu::PrimitiveState {
                    topology,
                    strip_index_format: (topology == wgpu::PrimitiveTopology::TriangleStrip)
                        .then_some(wgpu::IndexFormat::Uint32),
                    front_face: wgpu::FrontFace::Ccw,
                    cull_mode: spec.cull_mode,
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth24Plus,
                    depth_compare: Some(spec.depth_compare),
                    depth_write_enabled: Some(spec.depth_write),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let pipeline_list = make_pipeline(wgpu::PrimitiveTopology::TriangleList);
        let pipeline_strip = make_pipeline(wgpu::PrimitiveTopology::TriangleStrip);
        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-shadow-vb"),
            size: vbytes.len().max(4) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&vertex_buffer, 0, &vbytes);
        let index_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-shadow-ib"),
            size: ibytes.len() as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&index_buffer, 0, &ibytes);
        Ok(Self {
            pipeline_list,
            pipeline_strip,
            view_buffer: frame_buffer,
            view_bind: frame_bind,
            mask_binds,
            vertex_buffer,
            index_buffer,
            draws,
            format,
            mask_textures,
            _sampler: sampler,
        })
    }

    /// 管线目标格式。
    pub fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    /// 绘制项数（块级 quad＋节点组）。
    pub fn draw_count(&self) -> usize {
        self.draws.len()
    }

    /// 重传一个脏掩码记录的整张纹理（E-0300 `FUN_6f7424c0`）。
    pub fn write_mask_block(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        mask: &ShadowMaskBlock,
    ) -> Result<(), ShadowProjectionError> {
        let (block, texture) = self
            .mask_textures
            .get(&mask.block)
            .ok_or(ShadowProjectionError::UnknownMaskRecord(mask.block))?;
        if mask.pixels.len() != MASK_RGBA8_BYTES {
            return Err(ShadowProjectionError::MaskSizeInvalid {
                block: *block,
                mask_index: mask.block as usize,
                bytes: mask.pixels.len(),
            });
        }
        write_rgba8_mips(device, queue, texture, MASK_SIZE, MASK_SIZE, &[(0, &mask.pixels)]);
        Ok(())
    }

    /// 更新投影矩阵（逐帧相机输入由调用方供给；世界→掩码空间的映射全在 UV 里）。
    pub fn write_view_proj(&self, queue: &wgpu::Queue, view_proj: &[f32; 16]) {
        queue.write_buffer(&self.view_buffer, 0, &shadow_frame_bytes(view_proj));
    }

    /// 写场景雾（GL_FOG 位随偏好；`None`＝关）。
    pub fn write_scene_fog(&self, queue: &wgpu::Queue, fog: Option<SceneFog>) {
        let mut bytes = [0u8; 32];
        if let Some(fog) = fog {
            let values = fog
                .shader_params()
                .into_iter()
                .chain(fog.color)
                .chain([1.0]);
            for (dst, value) in bytes.chunks_exact_mut(4).zip(values) {
                dst.copy_from_slice(&value.to_le_bytes());
            }
        }
        queue.write_buffer(&self.view_buffer, 64, &bytes);
    }

    /// 提交全部投影绘制项（块级 quad 段＋节点段；绑定组按块切换）。
    pub fn draw_all(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_bind_group(0, &self.view_bind, &[]);
        pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        let mut last_bind = usize::MAX;
        let mut last_strip: Option<bool> = None;
        for d in &self.draws {
            if last_bind != d.bind_index {
                pass.set_bind_group(1, &self.mask_binds[d.bind_index], &[]);
                last_bind = d.bind_index;
            }
            if last_strip != Some(d.strip) {
                pass.set_pipeline(if d.strip {
                    &self.pipeline_strip
                } else {
                    &self.pipeline_list
                });
                last_strip = Some(d.strip);
            }
            pass.draw_indexed(d.first_index..d.first_index + d.index_count, 0, 0..1);
        }
    }

    /// 离屏验证（read back RGBA8）。
    pub fn render_offscreen_rgba8(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        width: u32,
        height: u32,
        clear: wgpu::Color,
    ) -> Result<Vec<u8>, ShadowProjectionError> {
        if self.format != wgpu::TextureFormat::Rgba8Unorm {
            return Err(ShadowProjectionError::FormatMismatch {
                pipeline: self.format,
                target: wgpu::TextureFormat::Rgba8Unorm,
            });
        }
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("war3-shadow-offscreen"),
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
            label: Some("war3-shadow-enc"),
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("war3-shadow-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(clear),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &crate::render::frame3d::one_shot_depth_view(device, width, height),
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            self.draw_all(&mut pass);
        }
        let bytes_per_row = width * 4;
        let padded = bytes_per_row.next_multiple_of(256);
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-shadow-readback"),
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
            .map_err(|_| ShadowProjectionError::MapFailed)?;
        let data = slice
            .get_mapped_range()
            .map_err(|_| ShadowProjectionError::MapFailed)?;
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

// ── 接缝逐点审计（地表角点 vs 悬崖节点顶点） ──

/// 单个特殊格角点的最近悬崖顶点匹配结果。
#[derive(Debug, Clone, PartialEq)]
pub struct SeamPoint {
    pub cell: (u32, u32),
    /// 角号（0..4，顺序 `x,y = (0,0),(1,0),(0,1),(1,1)`）。
    pub corner: u8,
    /// 地表角点世界坐标 `[x, y, z_full]`。
    pub ground: [f32; 3],
    /// 最近悬崖节点顶点（无邻近顶点＝None）。
    pub cliff: Option<[f32; 3]>,
    /// 与最近悬崖顶点的三维欧氏距离（`f32::INFINITY`＝无邻近顶点）。
    pub distance: f32,
    /// 归属（条目序、节点序、顶点序）。
    pub entry: Option<usize>,
    pub node: Option<usize>,
    pub vertex: Option<usize>,
    /// 距离超过阈值。
    pub beyond_threshold: bool,
}

/// 接缝逐点审计结果（确定性输出）。
#[derive(Debug, Clone, PartialEq)]
pub struct SeamAudit {
    pub threshold: f32,
    pub special_cells: usize,
    pub points: Vec<SeamPoint>,
    pub unmatched: usize,
    pub beyond_threshold: usize,
    pub max_distance: f32,
    pub digest: String,
}

impl SeamAudit {
    /// 规范行（逐点确定性文本，供摘要/测试）。
    pub fn lines(&self) -> Vec<String> {
        let fmt3 = |p: [f32; 3]| format!("{:.3},{:.3},{:.3}", p[0], p[1], p[2]);
        self.points
            .iter()
            .map(|p| {
                format!(
                    "S {} {} c{} g={} cliff={} dist={:.4} e={} n={} v={} over={}",
                    p.cell.0,
                    p.cell.1,
                    p.corner,
                    fmt3(p.ground),
                    p.cliff.map(fmt3).unwrap_or_else(|| "-".to_string()),
                    p.distance,
                    p.entry
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "-".to_string()),
                    p.node
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "-".to_string()),
                    p.vertex
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "-".to_string()),
                    u8::from(p.beyond_threshold),
                )
            })
            .collect()
    }

    /// 单行摘要（日志用）。
    pub fn summary(&self) -> String {
        format!(
            "seam-special={} seam-points={} seam-unmatched={} seam-over={} seam-max={:.3} seam-sha={}",
            self.special_cells,
            self.points.len(),
            self.unmatched,
            self.beyond_threshold,
            self.max_distance,
            self.digest
        )
    }
}

/// 裂口逐点审计：遍历特殊格（`FUN_6f72d060` 四路真值）四角的地表全加成 z 世界坐标，
/// 与覆盖该格及相邻格的悬崖条目节点工作顶点（`entry.nodes[].working`）做最近点匹配。
///
/// 阈值＝`threshold`（世界单位）；`beyond_threshold` 只标超阈值点，不改输出顺序。
#[allow(clippy::too_many_arguments)]
pub fn seam_audit(
    band: &CliffBand,
    records: &[CornerRecordLoad],
    z_full: &[f32],
    record_width: u32,
    layer_cap: u8,
    threshold: f32,
) -> SeamAudit {
    let w = record_width as usize;
    let record_rows = records.len() / w;
    let w_cells = (record_width - 1) as usize;
    let h_cells = (record_rows - 1) as usize;
    let origin_x = records.first().map(|r| r.decode_x()).unwrap_or(0.0);
    let origin_y = records.first().map(|r| r.decode_y()).unwrap_or(0.0);
    let cell_of = |x: f32, y: f32| -> (i64, i64) {
        let c = ((x - origin_x) / 128.0).floor() as i64;
        let r = ((y - origin_y) / 128.0).floor() as i64;
        (c, r)
    };
    let mut buckets: BTreeMap<(i64, i64), Vec<(usize, usize, usize, [f32; 3])>> = BTreeMap::new();
    let mut entry_index = 0usize;
    for block in &band.blocks {
        for entry in &block.entries {
            for (ni, node) in entry.nodes.iter().enumerate() {
                for (vi, p) in node.working.iter().enumerate() {
                    let key = cell_of(p[0], p[1]);
                    buckets
                        .entry(key)
                        .or_default()
                        .push((entry_index, ni, vi, *p));
                }
            }
            entry_index += 1;
        }
    }
    let mut points = Vec::new();
    let mut special_cells = 0usize;
    for row in 0..h_cells {
        for col in 0..w_cells {
            if !special_cell(records, w, col as u32, row as u32, layer_cap) {
                continue;
            }
            special_cells += 1;
            for (k, (dx, dy)) in [(0i64, 0i64), (1, 0), (0, 1), (1, 1)]
                .into_iter()
                .enumerate()
            {
                let cx = (col as i64 + dx) as usize;
                let cy = (row as i64 + dy) as usize;
                let grid_idx = cy * w + cx;
                let rec = &records[grid_idx];
                let ground = [rec.decode_x(), rec.decode_y(), z_full[grid_idx]];
                let (cc, cr) = cell_of(ground[0], ground[1]);
                let mut best: Option<(f32, usize, usize, usize, [f32; 3])> = None;
                for dr in -1..=1 {
                    for dc in -1..=1 {
                        let Some(list) = buckets.get(&(cc + dc, cr + dr)) else {
                            continue;
                        };
                        for &(ei, ni, vi, p) in list {
                            let dx3 = ground[0] - p[0];
                            let dy3 = ground[1] - p[1];
                            let dz3 = ground[2] - p[2];
                            let d2 = dx3 * dx3 + dy3 * dy3 + dz3 * dz3;
                            if best.map_or(true, |(b, ..)| d2 < b) {
                                best = Some((d2, ei, ni, vi, p));
                            }
                        }
                    }
                }
                let (cliff, distance, entry, node, vertex) = match best {
                    Some((d2, ei, ni, vi, p)) => (Some(p), d2.sqrt(), Some(ei), Some(ni), Some(vi)),
                    None => (None, f32::INFINITY, None, None, None),
                };
                points.push(SeamPoint {
                    cell: (col as u32, row as u32),
                    corner: k as u8,
                    ground,
                    cliff,
                    distance,
                    entry,
                    node,
                    vertex,
                    beyond_threshold: distance > threshold,
                });
            }
        }
    }
    let unmatched = points.iter().filter(|p| p.cliff.is_none()).count();
    let beyond_threshold = points.iter().filter(|p| p.beyond_threshold).count();
    let max_distance = points
        .iter()
        .map(|p| {
            if p.distance.is_finite() {
                p.distance
            } else {
                0.0
            }
        })
        .fold(0.0f32, f32::max);
    let audit = SeamAudit {
        threshold,
        special_cells,
        points,
        unmatched,
        beyond_threshold,
        max_distance,
        digest: String::new(),
    };
    let mut h = Sha256::new();
    for line in audit.lines() {
        h.update(line.as_bytes());
        h.update(b"\n");
    }
    let digest = hex_lower(&h.finalize());
    SeamAudit { digest, ..audit }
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
        assert!(SHADOW_SHADER_SRC.contains("bitcast<f32>(0x3c808081u)"));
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
