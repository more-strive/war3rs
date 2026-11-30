//! cliff 带／阴影投影带的绘制形（E-0300 增补八 E 节 8 消费·w44⑥ 写码窗；零新 REA job）——
//! **设备调用边界上的发射序**，不是呈现。
//!
//! # 证据契约（判读 asm 先行；原始依据 `evidence/summaries/e0300-w44e-matrix-probe.txt` B 节步 5）
//!
//! | 体 | 调用序（asm） | 本层转录 |
//! |---|---|---|
//! | `FUN_6f7370a0`（cliff 纹理＋裙边 pass） | 门 `FUN_6f73de20`；逐可见块 `FUN_6f73a830(块)`→逐 CliffModel 条目 `FUN_6f736c20(条目)`→`FUN_6f736d50(条目)` | [`cliff_face_plan`] |
//! | `FUN_6f736c20`（cliff 纹理面） | `FUN_6f0e38e0(0)`／`FUN_6f0e38d0(2)`（格式 A/B）；逐节点逐**纹理槽**（`node+0xc` 个、`node+0x10` 数组）：`FUN_6f704950(槽+0 纹理值,0,fmt=2)`→对该节点**全部绘制组**：本槽首次发射 `FUN_6f0e35b0(count=node+0x40, pos=node+0x44, 12, 法线=node+0x54, 12, 0,0,0,0, UV=槽+0x10, 8, 0,0)`，逐组 `FUN_6f705090(mode=组+0, count=组+0xc, idx=组+0x10, 统计桶 0, conv=FUN_6f73de40(ctx), ctx+0x95c)`；本槽发射过则 `FUN_6f0e3670()` | [`cliff_face_plan`]（未上传支、conv=0） |
//! | `FUN_6f737500`（块阴影贴图投影绘制） | `块+0==−1` 即退；`cell=FUN_6f725f70(ctx+0x14c,块+0)`；格式 (0,2)；`tex=[块+0x78]+8`→`FUN_6f704970(tex,0,2)`；`块+0x80≠0`→块级 quad `FUN_6f0e35b0(cell+0x10, cell+0x14, 12, cell+0x24, 12, …, cell+0x34, 8, …)`＋`FUN_6f705090(3, 块+0x80, 块+0x84, 2, 0, −1)`＋`FUN_6f0e3670()`；随后逐条目逐节点 `FUN_6f0e35b0(node+0x40, node+0x44, 12, node+0x54, 12, …, UV=node+0x64, 8, …)`，逐组 `FUN_6f705090(组+0, 组+0xc, 组+0x10, 2, 0, −1)`，`FUN_6f0e3670()` | [`shadow_projection_plan`]（节点段落实；阴影纹理对象与块级 quad＝结构化占位） |
//!
//! `FUN_6f705090(mode, count, idx, 统计桶, conv, 转发参)`：栈参序以本体 asm 为准（`[ebp+8]`=idx、
//! `[ebp+0xc]`=统计桶（`==−1` 不计）、`[ebp+0x10]`=conv、`[ebp+0x14]`=转发参）⇒ **cliff 纹理面
//! 统计桶 0／转发参 `ctx+0x95c`；阴影投影 pass 统计桶 2／conv 0／转发参 −1**（E 节步 8 字面
//! 「统计桶 −1」与此不符，−1 是阴影 pass 的转发参——按红线以 asm 为准，勘正候选）。
//! `conv≠0`→`FUN_6f705120`（`GeosetUnsupported::ConvPath`）；`conv=0`→`FUN_6f0e3520(mode,count,idx)`。
//!
//! 节点 `+0x64` UV 流＝`FUN_6f718400` 尾段（`terrain_geoset::cliff_node_uv`，w41 R7 落码的
//! 伪码级转录；本层只引用其来源、不重算不钉值）。
//!
//! # 边界（如实）
//!
//! - 只产发射序（操作流）与规范串哈希，**不入呈现**：设备层原语内部
//!   （`FUN_6f0e35b0／6f0e3520／6f704970／6f0e38e0／6f0e38d0／6f0e3670`→设备 vt 槽；格式 (0,2)
//!   的顶点布局与着色语义）不在库＝`GeosetUnsupported::CliffDevicePath`。
//! - **已上传支**（`ctx+0x150≠0 ∧ FUN_6f73de40(ctx)==0` 且组 `+4≠0`→`FUN_6f0e3500(组+4)`）不建模：
//!   本层=未上传支（发射＋索引绘制）；`ctx+0x150` 语义缺。
//! - 裙边体 `FUN_6f736d50`、阴影贴图子系统（ShadowTexture 记录 `[块+0x78]+8` 的生成侧）、块级
//!   quad 源 `FUN_6f725f70`／`块+0x80/+0x84`＝[`DrawGap`] 结构化占位（增补八 E 节「仍缺」
//!   ①②④）。逐块灯色 `FUN_6f73a830` 的取色体 `FUN_6f726500` 不在库——只保留操作位。
//! - 可见块表 `ctx+0x114` 的逐帧序＝运行期态：本层按带构建的块序（行主序、仅有条目的块）。
//! - 槽与组不一一对应（每槽重发一遍该节点顶点流后画全部组）——照录，不合批。

use crate::render::terrain_cliff_band::{CliffBand, CliffEntry, DEFAULT_BUCKET_COLOR};
use crate::render::terrain_cliff_model::TextureKey;
use crate::render::terrain_geoset::GeosetUnsupported;

// ── 地址与常量锚 ──

/// `FUN_6f736c20`（cliff 纹理面绘制）。
pub const FN_CLIFF_FACE: u32 = 0x6f73_6c20;
/// `FUN_6f737500`（块阴影贴图投影绘制；原误名「水面带」）。
pub const FN_SHADOW_PROJECTION: u32 = 0x6f73_7500;
/// `FUN_6f7370a0`（cliff 纹理＋裙边 pass）。
pub const FN_CLIFF_PASS: u32 = 0x6f73_70a0;
/// `FUN_6f737620`（阴影投影 pass 编排）。
pub const FN_SHADOW_PASS: u32 = 0x6f73_7620;
/// `FUN_6f736d50`（裙边体；未逐指令判读）。
pub const FN_SKIRT: u32 = 0x6f73_6d50;
/// `FUN_6f736980`（地形主 pass 序）。
pub const FN_TERRAIN_PASS: u32 = 0x6f73_6980;
/// `FUN_6f705090`（索引绘制）。
pub const FN_DRAW_INDEXED: u32 = 0x6f70_5090;
/// `FUN_6f0e35b0`（批发射顶点流）。
pub const FN_EMIT_STREAM: u32 = 0x6f0e_35b0;
/// `FUN_6f704950`（纹理绑定，值→对象）。
pub const FN_BIND_TEXTURE: u32 = 0x6f70_4950;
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

/// 发射序里的结构化 Unsupported 占位（增补八 E 节「仍缺」）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawGap {
    /// 裙边体 `FUN_6f736d50` 的发射内容与线段索引来源（仍缺①）。
    Skirt,
    /// 阴影贴图纹理对象（`[块+0x78]+8`；生成侧＝阴影贴图子系统，仍缺②）。
    ShadowTexture,
    /// 块级 quad 源（`FUN_6f725f70`／`块+0x80/+0x84`；仍缺②④；门 `块+0x80≠0`、mode 3）。
    BlockQuad,
}

impl DrawGap {
    /// 规范串记号（`U <记号> <站点>`）。
    pub const fn code(self) -> &'static str {
        match self {
            Self::Skirt => "skirt",
            Self::ShadowTexture => "shadow-texture",
            Self::BlockQuad => "block-quad",
        }
    }

    /// 所属注册表项。
    pub const fn registry(self) -> GeosetUnsupported {
        match self {
            Self::Skirt => GeosetUnsupported::CliffSkirt,
            Self::ShadowTexture | Self::BlockQuad => GeosetUnsupported::ShadowProjection,
        }
    }
}

/// 设备调用边界上的一步（操作流元素；与发射序一一对应）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliffDrawOp {
    /// 块边界（`FUN_6f737500(块)` 调用）。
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
    /// 逐块灯色（`FUN_6f73a830(块)`：`FUN_6f726500` 取色→设备状态 8；取色体不在库）。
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
        /// mode（`组+0`；设备侧图元语义不在库）。
        mode: u32,
        /// count（`组+0xc`）。
        count: u32,
        /// 统计桶（`==−1` 不计）。
        bucket: i32,
        /// conv（`FUN_6f73de40(ctx)`；本层恒 0）。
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
    /// 结构化 Unsupported 占位。
    Unsupported {
        /// 缺口。
        gap: DrawGap,
        /// 站点（裙边＝条目序；阴影纹理／块级 quad＝块下标）。
        site: usize,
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

/// `FUN_6f7370a0` 的发射序（cliff 纹理面）：逐块 `FUN_6f73a830`→逐条目 [`cliff_entry_ops`]→
/// 裙边占位。未上传支、conv=0。
pub fn cliff_face_plan(band: &CliffBand) -> Vec<CliffDrawOp> {
    let mut ops = Vec::new();
    let mut ei = 0usize;
    for (bi, block) in band.blocks.iter().enumerate() {
        ops.push(CliffDrawOp::BlockLight { block: bi });
        for entry in &block.entries {
            ops.extend(cliff_entry_ops(ei, entry));
            ops.push(CliffDrawOp::Unsupported {
                gap: DrawGap::Skirt,
                site: ei,
            });
            ei += 1;
        }
    }
    ops
}

/// `FUN_6f737500` 的发射序结构（阴影投影）：块边界→阴影纹理对象占位→块级 quad 占位→
/// 逐条目逐节点发射（UV=`node+0x64`）→逐组绘制（统计桶 2、conv 0、转发参 −1）→结束批发射。
pub fn shadow_projection_plan(band: &CliffBand) -> Vec<CliffDrawOp> {
    let mut ops = Vec::new();
    let mut ei = 0usize;
    for (bi, block) in band.blocks.iter().enumerate() {
        ops.push(CliffDrawOp::BeginBlock { block: bi });
        ops.push(CliffDrawOp::Unsupported {
            gap: DrawGap::ShadowTexture,
            site: bi,
        });
        ops.push(CliffDrawOp::Unsupported {
            gap: DrawGap::BlockQuad,
            site: bi,
        });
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

/// 发射序规范串（ASCII；与探针 `plan_lines`／`shadow_lines` 同形——改其一定改其二；行以
/// `\n` 连接、末尾带 `\n`）。
///
/// - cliff 纹理面：`P cliff`／`L <块序>`（`FUN_6f73a830`）／`K <条目序>`／`F 0`／`F 2`／
///   `B <节点序> <槽序> <纹理键>`／`E <节点序> <槽序> <顶点数>`／
///   `D <节点序> <槽序> <组序> <mode> <count> <桶> <conv>`／`X <节点序> <槽序>`／
///   `U <记号> <站点>`。
/// - 阴影投影：`P shadow`／`L <块序>`（`FUN_6f737500`）／`U shadow-texture <块序>`／
///   `U block-quad <块序>`／`N <条目序> <节点序> <顶点数>`／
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
            CliffDrawOp::Unsupported { gap, site } => format!("U {} {site}", gap.code()),
        };
        out.push_str(&line);
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::terrain_cliff_band::{CliffBlock, EntryKind};
    use crate::render::terrain_cliff_model::{CliffGeoset, DrawGroup, TextureSlot};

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
        assert_eq!(DrawGap::Skirt.registry(), GeosetUnsupported::CliffSkirt);
        assert_eq!(
            DrawGap::BlockQuad.registry(),
            GeosetUnsupported::ShadowProjection
        );
    }

    /// 发射序结构：每槽重发一遍顶点流后画全部组；空节点条目只有格式与裙边占位。
    #[test]
    fn emission_order_faces() {
        let mut entry = CliffEntry::new_letter(0, 0, 0, "A.mdl", vec![node(2, 2), node(1, 0)]);
        entry.nodes[0].textures[1].key = TextureKey::Resolved("X\\Y.blp".into());
        let empty = CliffEntry::new_hl(1, 1, 0, 1, "B.mdl", Vec::new());
        let band = CliffBand {
            blocks: vec![CliffBlock {
                col: 0,
                row: 0,
                bounds: (0, 4, 0, 4),
                entries: vec![entry, empty],
                dirty: 0,
                gate: 2,
            }],
            ..CliffBand::default()
        };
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
}
