//! cliff 带／阴影投影带的绘制形（E-0300 增补八 E 节 8 消费·w44⑥ 写码窗；增补九 F 节消费·w44⑧ W9
//! 写码窗；零新 REA job）——**设备调用边界上的发射序**，不是呈现。
//!
//! # 两层表示
//!
//! - **操作流 [`CliffDrawOp`]＋规范串 [`plan_text`]**＝w44f 规范形：与已登记探针
//!   `evidence/parsers/e0300-w44f-cliffband-probe.py` 的 `plan_lines`／`shadow_lines` 冻结同形
//!   （「改其一定改其二」；三图钉值在 `evidence/summaries/e0300-w44f-cliffband-probe.txt`）。w44⑥ 的三处
//!   `Unsupported` 占位自 w44⑧ 起**换成真实操作**（裙边调用点／掩码贴图绑定／块级 quad 段站点）；规范串的
//!   `U skirt`／`U shadow-texture`／`U block-quad` 三种站点行**保留原记号**以保住在档钉值——`U` 是 w44f
//!   站点行字头，**不再表示缺口**。
//! - **调用流 [`DeviceCall`]**＝完整无丢失的调用序（格式 (0,2)、绑定、块级 quad 段、节点段、逐块灯色）；
//!   原语与边界语义见 [`crate::render::terrain_cliff_device`]。
//!
//! # 证据契约（判读 asm 先行；原始依据 `evidence/summaries/e0300-w44e-matrix-probe.txt` B 节步 5＋
//! `evidence/summaries/e0300-w44g-cliffskirt-probe.txt` A／B9／D）
//!
//! | 体 | 调用序（asm） | 本层转录 |
//! |---|---|---|
//! | `FUN_6f7370a0`（cliff 纹理＋裙边 pass） | 门 `FUN_6f73de20`；逐可见块 `FUN_6f73a830(块)`→逐 CliffModel 条目 `FUN_6f736c20(条目)`→`FUN_6f736d50(条目)` | [`cliff_face_plan`]·[`cliff_pass_calls`] |
//! | `FUN_6f736c20`（cliff 纹理面） | `FUN_6f0e38e0(0)`／`FUN_6f0e38d0(2)`（格式 A/B）；逐节点逐**纹理槽**（`node+0xc` 个、`node+0x10` 数组）：`FUN_6f704950(槽+0 纹理值,0,fmt=2)`→对该节点**全部绘制组**：本槽首次发射 `FUN_6f0e35b0(count=node+0x40, pos=node+0x44, 12, 法线=node+0x54, 12, 0,0,0,0, UV=槽+0x10, 8, 0,0)`，逐组 `FUN_6f705090(mode=组+0, count=组+0xc, idx=组+0x10, 统计桶 0, conv=FUN_6f73de40(ctx), ctx+0x95c)`；本槽发射过则 `FUN_6f0e3670()` | [`cliff_entry_ops`]·[`cliff_entry_calls`]（未上传支、conv=0） |
//! | `FUN_6f736d50`（裙边体） | 入口 `cmp [0x6fb6a5f0],0; je` 早退；门盘面 0 且全镜像无写站 ⇒ **原版 1.27 恒早退**（零设备事件、零分配） | `CliffDrawOp::Skirt`（审计 `skirt=gate0`；生成式 A3 备查不实现） |
//! | `FUN_6f737500`（块掩码贴图投影绘制） | `块+0==−1` 即退；`cell=FUN_6f725f70(ctx+0x14c,块+0)`；格式 (0,2)；`tex=[[块+0x78]+8]`→`FUN_6f704970(tex,0,2)`；`块+0x80≠0`→块级 quad `FUN_6f0e35b0(cell+0x10, cell+0x14, 12, cell+0x24, 12, …, cell+0x34, 8, …)`＋`FUN_6f705090(3, 块+0x80, 块+0x84, 2, 0, −1)`＋`FUN_6f0e3670()`；随后逐条目逐节点 `FUN_6f0e35b0(node+0x40, node+0x44, 12, node+0x54, 12, …, UV=node+0x64, 8, …)`，逐组 `FUN_6f705090(组+0, 组+0xc, 组+0x10, 2, 0, −1)`，`FUN_6f0e3670()` | [`shadow_projection_plan`]·[`shadow_pass_calls`] |
//!
//! `FUN_6f705090(mode, count, idx, 统计桶, conv, 转发参)`：栈参序以本体 asm 为准（`[ebp+8]`=idx、
//! `[ebp+0xc]`=统计桶（`==−1` 不计）、`[ebp+0x10]`=conv、`[ebp+0x14]`=转发参）⇒ **cliff 纹理面
//! 统计桶 0／转发参 `ctx+0x95c`；阴影投影 pass 统计桶 2／conv 0／转发参 −1**（E 节步 8 字面
//! 「统计桶 −1」与此不符，−1 是阴影 pass 的转发参——按红线以 asm 为准，勘正候选）。
//! `conv≠0`→`FUN_6f705120`；`ctx+0x970` 位 6 无运行期可达写方 ⇒ conv≡0、线框路不可达（审计 `wire=unreachable`）。
//!
//! 节点 `+0x64` UV 流＝`FUN_6f718400` 尾段（`terrain_cliff_shadow::node_uv`，w44⑧ 落码）。
//!
//! # 边界（如实）
//!
//! - 只产发射序与调用序，**不入呈现**：投影 pass／回退绘制的设备状态（混合、纹理环境、深度）未取证
//!   （增补九 I2）＝注册表 `ShadowProjection` 沿留项；掩码贴图内容见 `terrain_fog_mask`。
//! - **已上传支**（`ctx+0x150≠0 ∧ conv==0` 且组 `+4≠0`→`FUN_6f0e3500(组+4)`）不落：`ctx+0x150` 唯一置 1
//!   途径＝控制台 `termesh`，常规路径恒 0（审计 `replace-upload=off`）。
//! - 裙边体是「引擎恒早退」的忠实转录，不是功能缺失；**不得**以「补画」名义在门=0 口径下发射裙边。
//! - 可见块表 `ctx+0x114` 的逐帧序＝运行期态：本层按带构建的块序（行主序、仅有条目的块）。
//! - 槽与组不一一对应（每槽重发一遍该节点顶点流后画全部组）——照录，不合批。

use crate::render::terrain_cliff_band::{CliffBand, CliffBlock, CliffEntry, DEFAULT_BUCKET_COLOR};
use crate::render::terrain_cliff_device::{
    DeviceCall, VertexFormat, VertexStream, LIGHT_CELL_KIND,
};
use crate::render::terrain_cliff_model::{CliffGeoset, TextureKey};
use crate::render::terrain_cliff_shadow::ShadowPassPlan;

pub use crate::render::terrain_cliff_device::{FN_BIND_TEXTURE, FN_DRAW_INDEXED, FN_EMIT_STREAM};

// ── 地址与常量锚 ──

/// `FUN_6f736c20`（cliff 纹理面绘制）。
pub const FN_CLIFF_FACE: u32 = 0x6f73_6c20;
/// `FUN_6f737500`（块掩码贴图投影绘制；原误名「水面带」）。
pub const FN_SHADOW_PROJECTION: u32 = 0x6f73_7500;
/// `FUN_6f7370a0`（cliff 纹理＋裙边 pass）。
pub const FN_CLIFF_PASS: u32 = 0x6f73_70a0;
/// `FUN_6f737620`（阴影投影 pass 编排）。
pub const FN_SHADOW_PASS: u32 = 0x6f73_7620;
/// `FUN_6f736d50`（裙边体；门 0 恒早退，生成式备查）。
pub const FN_SKIRT: u32 = 0x6f73_6d50;
/// `FUN_6f736980`（地形主 pass 序）。
pub const FN_TERRAIN_PASS: u32 = 0x6f73_6980;
/// cliff 纹理面的统计桶（`FUN_6f705090` 第 2 栈参）。
pub const STAT_BUCKET_CLIFF: i32 = 0;
/// 阴影投影 pass 的统计桶。
pub const STAT_BUCKET_SHADOW: i32 = 2;
/// 阴影投影 pass 的转发参。
pub const FORWARD_SHADOW: i32 = -1;
/// 位置流步长（字节）。
pub const STRIDE_POSITION: u32 = 12;
/// 法线流步长（字节）。
pub const STRIDE_NORMAL: u32 = 12;
/// UV 流步长（字节）。
pub const STRIDE_UV: u32 = 8;
/// 顶点流格式 A（`FUN_6f0e38e0(0)`）。
pub const FORMAT_A: u32 = 0;
/// 顶点流格式 B（`FUN_6f0e38d0(2)`）。
pub const FORMAT_B: u32 = 2;
/// 纹理绑定格式（`FUN_6f704950` 第三参）。
pub const BIND_FORMAT: u32 = 2;
/// 阴影 pass 块级 quad 的 mode（`FUN_6f705090(3, …)`）。
pub const SHADOW_QUAD_MODE: u32 = 3;
/// 审计值：裙边（门 0 恒早退）。
pub const AUDIT_SKIRT: &str = "gate0";
/// 审计值：线框路（conv≡0 不可达）。
pub const AUDIT_WIRE: &str = "unreachable";

/// 发射序所属 pass。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawPass {
    /// cliff 纹理面（`FUN_6f7370a0`→`FUN_6f736c20`）。
    CliffFace,
    /// 阴影投影（`FUN_6f737620`→`FUN_6f737500`）。
    ShadowProjection,
}

impl DrawPass {
    /// 规范串头行。
    pub const fn header(self) -> &'static str {
        match self {
            Self::CliffFace => "P cliff",
            Self::ShadowProjection => "P shadow",
        }
    }
}

/// UV 流来源。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UvSource {
    /// 纹理槽 `+0x10`（层 UV 集逐顶点）。
    Slot(usize),
    /// 节点 `+0x64`（阴影投影；`FUN_6f718400` 尾段）。
    NodeShadow,
}

/// 发射序的一步（操作流元素；与发射序一一对应）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliffDrawOp {
    /// 块边界（`FUN_6f737500(块)` 调用：格式 (0,2) 随块入口设置）。
    BeginBlock {
        /// 块下标。
        block: usize,
    },
    /// 条目边界（`FUN_6f736c20(条目)` 调用）。
    BeginEntry {
        /// 条目序。
        entry: usize,
    },
    /// 顶点流格式（`FUN_6f0e38e0(0)`／`FUN_6f0e38d0(2)`→设备 vt+0x60／+0x64）。
    SetFormat {
        /// 格式值（0 或 2）。
        value: u32,
    },
    /// 逐块灯色（`FUN_6f73a830(块)`→`FUN_6f726500` 取点→`FUN_6f0cc650(8,点)`）。
    BlockLight {
        /// 块下标。
        block: usize,
    },
    /// 纹理绑定（`FUN_6f704950(槽+0 纹理值, 0, fmt=2)`）。
    BindTexture {
        /// 节点下标（条目内）。
        node: usize,
        /// 纹理槽下标。
        slot: usize,
        /// 纹理键。
        texture: TextureKey,
    },
    /// 掩码贴图绑定（`FUN_6f704970([[块+0x78]+8], 0, 2)`）。
    BindShadowTexture {
        /// 块下标。
        block: usize,
    },
    /// 批发射顶点流（`FUN_6f0e35b0(count, pos, 12, 法线, 12, 0,0,0,0, UV, 8, 0, 0)`→
    /// 设备 vt+0x68；步长见 [`STRIDE_POSITION`]／[`STRIDE_NORMAL`]／[`STRIDE_UV`]）。
    EmitStream {
        /// 条目序。
        entry: usize,
        /// 节点下标（条目内）。
        node: usize,
        /// UV 流来源。
        uv: UvSource,
        /// 顶点数（`node+0x40`）。
        vertex_count: u32,
    },
    /// 索引绘制（`FUN_6f705090(mode, count, idx, 统计桶, conv, 转发参)`）。
    DrawIndexed {
        /// 条目序。
        entry: usize,
        /// 节点下标（条目内）。
        node: usize,
        /// 纹理槽下标（阴影投影 pass 无槽＝None）。
        slot: Option<usize>,
        /// 绘制组下标。
        group: usize,
        /// mode（`组+0`；内部 mode→GL 枚举见 `terrain_cliff_device::mode_to_gl`）。
        mode: u32,
        /// count（`组+0xc`）。
        count: u32,
        /// 统计桶（`==−1` 不计）。
        bucket: i32,
        /// conv（`FUN_6f73de40(ctx)`；运行期恒 0）。
        conv: u32,
        /// 转发参（`None`＝`ctx+0x95c`，conv=0 支不转发；`Some(-1)`＝阴影投影 pass）。
        forward: Option<i32>,
    },
    /// 结束批发射（`FUN_6f0e3670`→设备 vt+0x78）。
    EndBatch {
        /// 条目序。
        entry: usize,
        /// 节点下标（条目内）。
        node: usize,
        /// 纹理槽下标（阴影投影 pass 无槽＝None）。
        slot: Option<usize>,
    },
    /// 裙边体调用点 `FUN_6f736d50(条目)`：入口门 `[0x6fb6a5f0]`（盘面 0、无写站）⇒ **恒早退**——对每个
    /// 条目零设备事件、零分配。生成式（门=1 的体）备查不实现。
    Skirt {
        /// 条目序。
        entry: usize,
        /// 门值（`SKIRT_GATE_VALUE`＝0）。
        gate: u32,
    },
    /// 块级 quad 段站点（`FUN_6f737500`：`块+0x80≠0` ⇒ 发射→`draw(3,块+0x80,块+0x84)`→结束批；
    /// 位置／法线与 UV／索引＝`terrain_cliff_shadow::block_quad_positions`／`block_slot_uv`）。
    BlockQuad {
        /// 块下标。
        block: usize,
    },
}

/// 发射序计数。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PlanCounts {
    /// 操作数（不含 `P` 头行）。
    pub ops: u32,
    /// 纹理绑定数。
    pub binds: u32,
    /// 顶点流发射数。
    pub emits: u32,
    /// 索引绘制数。
    pub draws: u32,
    /// 结束批发射数。
    pub ends: u32,
}

/// 发射序计数。
pub fn plan_counts(ops: &[CliffDrawOp]) -> PlanCounts {
    let mut c = PlanCounts {
        ops: ops.len() as u32,
        ..PlanCounts::default()
    };
    for op in ops {
        match op {
            CliffDrawOp::BindTexture { .. } => c.binds += 1,
            CliffDrawOp::EmitStream { .. } => c.emits += 1,
            CliffDrawOp::DrawIndexed { .. } => c.draws += 1,
            CliffDrawOp::EndBatch { .. } => c.ends += 1,
            _ => {}
        }
    }
    c
}

/// 纹理键文本（规范串用）：`R:<开档名>`＝Resolved／`P:<路径>`＝未解析路径／
/// `D:<色 dword>`＝缺省纯色桶。
pub fn texture_key_text(key: &TextureKey) -> String {
    match key {
        TextureKey::Resolved(path) => format!("R:{path}"),
        TextureKey::Path(path) => format!("P:{path}"),
        TextureKey::DefaultBucket => {
            format!("D:{:08x}", DEFAULT_BUCKET_COLOR)
        }
    }
}

/// `FUN_6f736c20(条目)`：格式 (0,2)→逐节点逐纹理槽绑定→本槽首次发射顶点流→该节点全部组→
/// 本槽发射过则结束批发射（未上传支、conv=0）。
fn cliff_entry_ops(ei: usize, entry: &CliffEntry) -> Vec<CliffDrawOp> {
    let mut ops = vec![
        CliffDrawOp::BeginEntry { entry: ei },
        CliffDrawOp::SetFormat { value: FORMAT_A },
        CliffDrawOp::SetFormat { value: FORMAT_B },
    ];
    for (ni, node) in entry.nodes.iter().enumerate() {
        for (si, slot) in node.textures.iter().enumerate() {
            ops.push(CliffDrawOp::BindTexture {
                node: ni,
                slot: si,
                texture: slot.key.clone(),
            });
            let mut emitted = false;
            for (gi, group) in node.groups.iter().enumerate() {
                if !emitted {
                    ops.push(CliffDrawOp::EmitStream {
                        entry: ei,
                        node: ni,
                        uv: UvSource::Slot(si),
                        vertex_count: node.working.len() as u32,
                    });
                    emitted = true;
                }
                ops.push(CliffDrawOp::DrawIndexed {
                    entry: ei,
                    node: ni,
                    slot: Some(si),
                    group: gi,
                    mode: group.mode,
                    count: group.count,
                    bucket: STAT_BUCKET_CLIFF,
                    conv: 0,
                    forward: None,
                });
            }
            if emitted {
                ops.push(CliffDrawOp::EndBatch {
                    entry: ei,
                    node: ni,
                    slot: Some(si),
                });
            }
        }
    }
    ops
}

/// `FUN_6f736c20(条目)` 的设备调用流（未上传支 `ctx+0x150≡0`、conv≡0）：格式 (0,2)→逐节点逐纹理槽
/// `bind_texture(槽+0, 0, 2)`→本槽首次 `emit_vertex_stream(count, pos, 12, 法线, 12, 0,0,0,0, UV=槽+0x10,
/// 8|0, 0, 0)`→逐组 `draw_indexed(组+0, 组+0xc, 组+0x10)`→`end_batch()`。无槽的节点零调用。
pub fn cliff_entry_calls(nodes: &[CliffGeoset]) -> Vec<DeviceCall> {
    let mut calls = vec![DeviceCall::SetVertexFormat(VertexFormat::CLIFF)];
    for node in nodes {
        for slot in &node.textures {
            calls.push(DeviceCall::BindTexture {
                key: slot.key.clone(),
                state: 0,
                blend: BIND_FORMAT,
            });
            let mut emitted = false;
            for group in &node.groups {
                if !emitted {
                    // UV0 指针为 0 ⇔ 槽 UV 数组空（置空规则：步长一并清 0）。
                    calls.push(DeviceCall::EmitVertexStream(VertexStream::cliff(
                        node.working.len() as u32,
                        !slot.uvs.is_empty(),
                    )));
                    emitted = true;
                }
                calls.push(DeviceCall::DrawIndexed {
                    mode: group.mode,
                    count: group.count,
                });
            }
            if emitted {
                calls.push(DeviceCall::EndBatch);
            }
        }
    }
    calls
}

/// `FUN_6f7370a0` 的发射序（cliff 纹理面）：逐块 `FUN_6f73a830`→逐条目 [`cliff_entry_ops`]→
/// 裙边调用点（门 0 恒早退）。未上传支、conv=0。
pub fn cliff_face_plan(band: &CliffBand) -> Vec<CliffDrawOp> {
    let mut ops = Vec::new();
    let mut ei = 0usize;
    for (bi, block) in band.blocks.iter().enumerate() {
        ops.push(CliffDrawOp::BlockLight { block: bi });
        for entry in &block.entries {
            ops.extend(cliff_entry_ops(ei, entry));
            ops.push(CliffDrawOp::Skirt {
                entry: ei,
                gate: crate::render::terrain_cliff_device::SKIRT_GATE_VALUE,
            });
            ei += 1;
        }
    }
    ops
}

/// `FUN_6f7370a0` 的设备调用流：逐块 `select_light_cell(8, FUN_6f726500(块) 的取点)`→逐条目
/// [`cliff_entry_calls`]；裙边体零调用。
pub fn cliff_pass_calls(
    band: &CliffBand,
    light_point: &dyn Fn(usize, &CliffBlock) -> [f32; 3],
) -> Vec<DeviceCall> {
    let mut calls = Vec::new();
    for (bi, block) in band.blocks.iter().enumerate() {
        calls.push(DeviceCall::SelectLightCell {
            kind: LIGHT_CELL_KIND,
            point: light_point(bi, block),
        });
        for entry in &block.entries {
            calls.extend(cliff_entry_calls(&entry.nodes));
        }
    }
    calls
}

/// `FUN_6f737500` 的发射序结构（阴影投影）：块边界→掩码贴图绑定→块级 quad 段站点→
/// 逐条目逐节点发射（UV=`node+0x64`）→逐组绘制（统计桶 2、conv 0、转发参 −1）→结束批发射。
pub fn shadow_projection_plan(band: &CliffBand) -> Vec<CliffDrawOp> {
    let mut ops = Vec::new();
    let mut ei = 0usize;
    for (bi, block) in band.blocks.iter().enumerate() {
        ops.push(CliffDrawOp::BeginBlock { block: bi });
        ops.push(CliffDrawOp::BindShadowTexture { block: bi });
        ops.push(CliffDrawOp::BlockQuad { block: bi });
        for entry in &block.entries {
            for (ni, node) in entry.nodes.iter().enumerate() {
                ops.push(CliffDrawOp::EmitStream {
                    entry: ei,
                    node: ni,
                    uv: UvSource::NodeShadow,
                    vertex_count: node.working.len() as u32,
                });
                for (gi, group) in node.groups.iter().enumerate() {
                    ops.push(CliffDrawOp::DrawIndexed {
                        entry: ei,
                        node: ni,
                        slot: None,
                        group: gi,
                        mode: group.mode,
                        count: group.count,
                        bucket: STAT_BUCKET_SHADOW,
                        conv: 0,
                        forward: Some(FORWARD_SHADOW),
                    });
                }
                ops.push(CliffDrawOp::EndBatch {
                    entry: ei,
                    node: ni,
                    slot: None,
                });
            }
            ei += 1;
        }
    }
    ops
}

/// `FUN_6f737620`→逐块 `FUN_6f737500(块)` 的设备调用流（数据面）：块 `[0]==−1` 即返（零调用）；否则
/// 格式 (0,2)→`bind_texture([[块+0x78]+8], 0, 2)`→〔`块+0x80≠0`：块级 quad 段＝发射
/// `quad_vertex_counts[block]` 顶点→`draw_indexed(3, 块+0x80)`→`end_batch()`〕→逐条目逐节点〔发射→逐组
/// `draw_indexed(组+0, 组+0xc)`→`end_batch()`〕。编排（门、回退）见 `terrain_cliff_shadow::shadow_pass_plan`。
pub fn shadow_pass_calls(
    band: &CliffBand,
    plan: &ShadowPassPlan,
    quad_vertex_counts: &[u32],
) -> Vec<DeviceCall> {
    let mut calls = Vec::new();
    for bp in &plan.blocks {
        let Some(block) = band.blocks.get(bp.block) else {
            continue;
        };
        if bp.early_return {
            continue;
        }
        calls.push(DeviceCall::SetVertexFormat(VertexFormat::CLIFF));
        calls.push(DeviceCall::BindShadowTexture {
            block: bp.block,
            state: 0,
            blend: BIND_FORMAT,
        });
        if bp.quad_segment {
            calls.push(DeviceCall::EmitVertexStream(VertexStream::cliff(
                quad_vertex_counts.get(bp.block).copied().unwrap_or(0),
                true,
            )));
            calls.push(DeviceCall::DrawIndexed {
                mode: SHADOW_QUAD_MODE,
                count: bp.quad_index_count,
            });
            calls.push(DeviceCall::EndBatch);
        }
        for entry in &block.entries {
            for node in &entry.nodes {
                calls.push(DeviceCall::EmitVertexStream(VertexStream::cliff(
                    node.working.len() as u32,
                    true,
                )));
                for group in &node.groups {
                    calls.push(DeviceCall::DrawIndexed {
                        mode: group.mode,
                        count: group.count,
                    });
                }
                calls.push(DeviceCall::EndBatch);
            }
        }
    }
    calls
}

/// 发射序规范串（ASCII；w44f 规范形——与已登记探针 `plan_lines`／`shadow_lines` 冻结同形；
/// `U`＝站点行字头，不表示缺口；行以 `\n` 连接、末尾带 `\n`）。
///
/// - cliff 纹理面：`P cliff`／`L <块序>`（`FUN_6f73a830`）／`K <条目序>`／`F 0`／`F 2`／
///   `B <节点序> <槽序> <纹理键>`／`E <节点序> <槽序> <顶点数>`／
///   `D <节点序> <槽序> <组序> <mode> <count> <桶> <conv>`／`X <节点序> <槽序>`／
///   `U skirt <条目序>`（裙边调用点：门 0 恒早退）。
/// - 阴影投影：`P shadow`／`L <块序>`（`FUN_6f737500`）／`U shadow-texture <块序>`（掩码贴图绑定）／
///   `U block-quad <块序>`（块级 quad 段）／`N <条目序> <节点序> <顶点数>`／
///   `G <条目序> <节点序> <组序> <mode> <count> <桶> <conv> <转发参>`／`X <条目序> <节点序>`。
pub fn plan_text(ops: &[CliffDrawOp], pass: DrawPass) -> String {
    let mut out = String::from(pass.header());
    out.push('\n');
    for op in ops {
        let line = match op {
            CliffDrawOp::BeginBlock { block } | CliffDrawOp::BlockLight { block } => {
                format!("L {block}")
            }
            CliffDrawOp::BeginEntry { entry } => format!("K {entry}"),
            CliffDrawOp::SetFormat { value } => format!("F {value}"),
            CliffDrawOp::BindTexture {
                node,
                slot,
                texture,
            } => format!("B {node} {slot} {}", texture_key_text(texture)),
            CliffDrawOp::BindShadowTexture { block } => format!("U shadow-texture {block}"),
            CliffDrawOp::BlockQuad { block } => format!("U block-quad {block}"),
            CliffDrawOp::Skirt { entry, .. } => format!("U skirt {entry}"),
            CliffDrawOp::EmitStream {
                entry,
                node,
                uv,
                vertex_count,
            } => match (pass, uv) {
                (DrawPass::CliffFace, UvSource::Slot(si)) => {
                    format!("E {node} {si} {vertex_count}")
                }
                (DrawPass::ShadowProjection, UvSource::NodeShadow) => {
                    format!("N {entry} {node} {vertex_count}")
                }
                // pass 与 UV 来源不配：如实标出，不静默成形。
                _ => format!("E? {entry} {node} {vertex_count}"),
            },
            CliffDrawOp::DrawIndexed {
                entry,
                node,
                slot,
                group,
                mode,
                count,
                bucket,
                conv,
                forward,
            } => match pass {
                DrawPass::CliffFace => format!(
                    "D {node} {} {group} {mode} {count} {bucket} {conv}",
                    slot.unwrap_or(usize::MAX)
                ),
                DrawPass::ShadowProjection => format!(
                    "G {entry} {node} {group} {mode} {count} {bucket} {conv} {}",
                    forward.unwrap_or(i32::MIN)
                ),
            },
            CliffDrawOp::EndBatch { entry, node, slot } => match pass {
                DrawPass::CliffFace => format!("X {node} {}", slot.unwrap_or(usize::MAX)),
                DrawPass::ShadowProjection => format!("X {entry} {node}"),
            },
        };
        out.push_str(&line);
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::terrain_cliff_band::EntryKind;
    use crate::render::terrain_cliff_device::boundary_events;
    use crate::render::terrain_cliff_model::{DrawGroup, TextureSlot};
    use crate::render::terrain_cliff_shadow::shadow_pass_plan;

    fn node(slots: usize, groups: usize) -> CliffGeoset {
        CliffGeoset {
            material_index: 0,
            positions: vec![[0.0; 3]; 4],
            working: vec![[0.0; 3]; 4],
            normals: vec![[0.0, 0.0, 1.0]; 4],
            groups: (0..groups)
                .map(|i| DrawGroup {
                    mode: 3,
                    count: 6,
                    indices: vec![i as u16; 6],
                })
                .collect(),
            textures: (0..slots)
                .map(|_| TextureSlot {
                    path: String::new(),
                    key: TextureKey::DefaultBucket,
                    replaceable_id: 0xb,
                    uv_set: 0,
                    uvs: vec![[0.0; 2]; 4],
                })
                .collect(),
        }
    }

    fn band() -> CliffBand {
        let mut entry = CliffEntry::new_letter(0, 0, 0, "A.mdl", vec![node(2, 2), node(1, 0)]);
        entry.nodes[0].textures[1].key = TextureKey::Resolved("X\\Y.blp".into());
        let empty = CliffEntry::new_hl(1, 1, 0, 1, "B.mdl", Vec::new());
        CliffBand {
            blocks: vec![CliffBlock {
                col: 0,
                row: 0,
                bounds: (0, 4, 0, 4),
                entries: vec![entry, empty],
                dirty: 0,
                gate: 2,
            }],
            ..CliffBand::default()
        }
    }

    /// 地址锚与常量。
    #[test]
    fn anchors() {
        assert_eq!(FN_CLIFF_FACE, 0x6f736c20);
        assert_eq!(FN_SHADOW_PROJECTION, 0x6f737500);
        assert_eq!(FN_SKIRT, 0x6f736d50);
        assert_eq!(FN_DRAW_INDEXED, 0x6f705090);
        assert_eq!(
            (STAT_BUCKET_CLIFF, STAT_BUCKET_SHADOW, FORWARD_SHADOW),
            (0, 2, -1)
        );
        assert_eq!((STRIDE_POSITION, STRIDE_NORMAL, STRIDE_UV), (12, 12, 8));
        assert_eq!(
            (FORMAT_A, FORMAT_B, BIND_FORMAT, SHADOW_QUAD_MODE),
            (0, 2, 2, 3)
        );
        assert_eq!(
            (
                AUDIT_SKIRT,
                AUDIT_WIRE,
                crate::render::terrain_cliff_device::SKIRT_GATE_VALUE
            ),
            ("gate0", "unreachable", 0)
        );
    }

    /// 发射序结构：每槽重发一遍顶点流后画全部组；空节点条目只有格式与裙边调用点。
    #[test]
    fn emission_order_faces() {
        let band = band();
        assert_eq!(band.entries().count(), 2);
        let face = cliff_face_plan(&band);
        let text = plan_text(&face, DrawPass::CliffFace);
        assert_eq!(
            text,
            "P cliff\n\
             L 0\n\
             K 0\nF 0\nF 2\n\
             B 0 0 D:ffff0000\nE 0 0 4\nD 0 0 0 3 6 0 0\nD 0 0 1 3 6 0 0\nX 0 0\n\
             B 0 1 R:X\\Y.blp\nE 0 1 4\nD 0 1 0 3 6 0 0\nD 0 1 1 3 6 0 0\nX 0 1\n\
             B 1 0 D:ffff0000\n\
             U skirt 0\n\
             K 1\nF 0\nF 2\nU skirt 1\n"
        );
        assert_eq!(
            plan_counts(&face),
            PlanCounts {
                ops: 20,
                binds: 3,
                emits: 2,
                draws: 4,
                ends: 2
            }
        );
        let shadow = shadow_projection_plan(&band);
        assert_eq!(
            plan_text(&shadow, DrawPass::ShadowProjection),
            "P shadow\n\
             L 0\nU shadow-texture 0\nU block-quad 0\n\
             N 0 0 4\nG 0 0 0 3 6 2 0 -1\nG 0 0 1 3 6 2 0 -1\nX 0 0\n\
             N 0 1 4\nX 0 1\n"
        );
        assert!(band.blocks[0].entries[0].kind == EntryKind::Letter);
        assert_eq!(band.blocks[0].entries[0].rect, [0, 0, 0, 0]);
    }

    /// 调用流：裙边零调用、无槽节点零调用；阴影投影的块级 quad 段在节点段之前。
    #[test]
    fn device_calls_structure() {
        let band = band();
        let face = cliff_pass_calls(&band, &|_, _| [1.0, 2.0, 3.0]);
        let events = boundary_events(&face);
        let kinds: Vec<&str> = events
            .iter()
            .map(|e| match e {
                crate::render::terrain_cliff_device::BoundaryEvent::FormatA(_) => "fmt_a",
                crate::render::terrain_cliff_device::BoundaryEvent::FormatB(_) => "fmt_b",
                crate::render::terrain_cliff_device::BoundaryEvent::BindBlock => "bind_block",
                crate::render::terrain_cliff_device::BoundaryEvent::AuxReset => "aux",
                crate::render::terrain_cliff_device::BoundaryEvent::Emit(_) => "emit",
                crate::render::terrain_cliff_device::BoundaryEvent::Elements(_, _) => "elements",
                crate::render::terrain_cliff_device::BoundaryEvent::Draw => "draw",
                crate::render::terrain_cliff_device::BoundaryEvent::SubmitEnd => "submit_end",
                crate::render::terrain_cliff_device::BoundaryEvent::EndBatch => "end_batch",
                crate::render::terrain_cliff_device::BoundaryEvent::BindBuffer(_) => "bind_buffer",
                crate::render::terrain_cliff_device::BoundaryEvent::SelectLightCell { .. } => {
                    "light"
                }
            })
            .collect();
        assert_eq!(
            kinds,
            [
                "light",
                "fmt_a",
                "fmt_b",
                "bind_block",
                "aux",
                "emit",
                "elements",
                "draw",
                "submit_end",
                "elements",
                "draw",
                "submit_end",
                "end_batch",
                "bind_block",
                "aux",
                "emit",
                "elements",
                "draw",
                "submit_end",
                "elements",
                "draw",
                "submit_end",
                "end_batch",
                "bind_block",
                "aux",
                "fmt_a",
                "fmt_b"
            ]
        );
        let plan = shadow_pass_plan(0x7d91, true, false, 0, &[Some(0)], &[6]);
        let calls = shadow_pass_calls(&band, &plan, &[16]);
        // 格式＋绑定＋quad 段 3＋节点 0（发射＋2 组＋结束批）＋节点 1（发射＋结束批）。
        assert_eq!(calls.len(), 1 + 1 + 3 + 4 + 2);
        let plan = shadow_pass_plan(0x7d91, true, false, 0, &[None], &[6]);
        assert!(
            shadow_pass_calls(&band, &plan, &[16]).is_empty(),
            "块[0]==−1 即返"
        );
    }
}
