//! CliffModel 装配体：MDX 解析产物→模型对象侧契约（E-0300 增补六 Q/增补七 T × E-0235
//! 事实⑭ 对账消费·w44④ 写码窗；零新 REA job）。
//!
//! # 证据契约（判读 asm 先行）
//!
//! 目标 Game.dll `e04d1716…b09d0c3a`；装配体 `FUN_6f749c10` asm（w44e，9851B）+伪码
//! 两会话同长（e235ac 5688B／w44d 5688B）。GEOS 定序表字节钉（@0x6fb77fc0，8×0x10
//! {kind, tag, 名指针, 记录容器偏移}；`e0300-w44d-static-pins-probe.py`）：
//!
//! | tag | kind | 记录容器 | 引擎标签串 | 消费（FUN_6f749c10 asm） |
//! |---|---|---|---|---|
//! | VRTX | 0 | +0x00 | vertex | 节点 +0x34 原始位置（逐顶点 12B 拷） |
//! | NRMS | 0 | +0x10 | normal | 节点 +0x54 法线 |
//! | GNDX | 4 | +0x30 | vertex group indices | 本体不读 |
//! | PTYP | 1 | +0x40 | primitives type | 组数=计数（+0x44）；`FUN_6f7499e0(PTYP[i])`→组 +0 mode |
//! | PCNT | 2 | +0x50 | primitives count | 组 +8/+0xc count=PCNT[i] |
//! | PVTX | 3 | +0x60 | primitives vertices | 组 +0x10 u16 索引=PVTX 运行偏移切片 |
//! | MTGC | 2 | +0x70 | group matrix counts | 本体不读 |
//! | MATS | 2 | +0x80 | matrices | 本体不读 |
//!
//! - **组环=绘制组**（PTYP×PCNT×PVTX）。E-0235 事实⑭③／㉓③把同一环读作「矩阵组展开
//!   （MTGC/MATS）」——与定序表字节及引擎标签串不符，勘正候选归 E-0235 归属窗；本层
//!   按 asm 权威转录。
//! - **纹理槽**（0x18 步，节点 +0x10 数组）：逐材质层——`TEXS[层+8]`；
//!   `path[0]≠0`（asm 0x6f749eab）→`FUN_6f6fe6d0(路径)`（asm：ECX=&path、EDX=0、
//!   栈参 (0,1)），返回 0 或空路径→`FUN_6f703b80(ECX=2)`→`FUN_6f04f200(桶)` 缺省
//!   纯色桶（类别实参=调用站 EDX 残留，未证）；槽 +4=TEXS replaceable id；
//!   UV 集=层 +0x28（`FUN_6f828c60` 文件第 5 u32）→`UVAS[集]` 逐顶点 8B 拷。
//!   E-0235 事实⑭「[tex+4]==0 replaceable 分流」读法不成立（门=路径非空）。
//! - **替换** `FUN_6f748380(条目, id, 纹理值)`：逐节点逐槽，槽 +4==id→槽 +0=纹理值。
//! - 节点 +0x44 工作位置=+0x34 的副本（放置变换的工作域——归带绘制面）。
//!
//! # 边界（如实）
//!
//! - 引擎对越界不设防（材质/纹理/UV 集下标越界、索引切片越界、流长不配）＝本层结构化
//!   拒 [`AssembleError`]，不复制未定义行为。
//! - 缺省纯色桶的**像素内容未证**（`FUN_6f703410(桶 2, 类)` 的类别实参与
//!   `FUN_6f6fe6d0` 两栈参语义不在档）——[`TextureKey::DefaultBucket`] 只作键，不产像素。
//! - 文件 PTYP 域 {4,5} 外的图元→mode 0（`FUN_6f7499e0` 余支）；mode 的设备侧图元
//!   语义=FUN_6f705090（E-0268 面①），归带绘制面。

use std::fmt;

use crate::loader::installroot::Sha256;
use crate::model::MdlxModel;
use crate::render::terrain_model_load::{resolve_texture_path, ModelSource};

// ── 地址与静态数据锚 ──

/// `FUN_6f749c10`（CliffGeoset 装配体；asm w44e）。
pub const FN_ASSEMBLY: u32 = 0x6f74_9c10;
/// `FUN_6f7499e0`（档位映射：PTYP 4→3、5→4、其余→0）。
pub const FN_TIER_MAP: u32 = 0x6f74_99e0;
/// `FUN_6f749a00`（深拷贝到 out——本层以 `Clone` 等价承载）。
pub const FN_DEEP_COPY: u32 = 0x6f74_9a00;
/// `FUN_6f748380`（纹理槽替换）。
pub const FN_SUBSTITUTE: u32 = 0x6f74_8380;
/// `FUN_6f703b80`（缺省纯色桶 thunk→`FUN_6f703410`）。
pub const FN_BUCKET_DEFAULT: u32 = 0x6f70_3b80;
/// 装配体缺省桶号（asm 0x6f749ec8 `MOV ECX,0x2`）。
pub const DEFAULT_BUCKET: u32 = 2;
/// GEOS 定序表基址。
pub const GEOS_TABLE_VA: u32 = 0x6fb7_7fc0;
/// GEOS 定序表全 8 项 `(tag, kind, 记录容器偏移)`——static-pins 探针钉值。
pub const GEOS_ORDERED_SLOTS: [(&str, u32, u32); 8] = [
    ("VRTX", 0, 0x00),
    ("NRMS", 0, 0x10),
    ("PTYP", 1, 0x40),
    ("PCNT", 2, 0x50),
    ("PVTX", 3, 0x60),
    ("GNDX", 4, 0x30),
    ("MTGC", 2, 0x70),
    ("MATS", 2, 0x80),
];
/// 源 geoset 记录步长（FUN_6f82df10 `iVar1 * 200`）。
pub const GEOS_RECORD_STRIDE: u32 = 200;

/// `FUN_6f7499e0`：PTYP→绘制档位（4→3、5→4、其余→0）。
pub const fn render_tier(ptyp: u32) -> u32 {
    match ptyp {
        4 => 3,
        5 => 4,
        _ => 0,
    }
}

// ── 模型对象域 ──

/// 纹理槽的纹理键（装配→解析→替换三态）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextureKey {
    /// `TEXS.path[0]≠0`：按路径装载（解析前=原路径串）。
    Path(String),
    /// `FUN_6f6fe6d0` 命中：去扩展名＋候选扩展名的开档名。
    Resolved(String),
    /// 空路径／装载失败→缺省纯色桶（像素未证）。
    DefaultBucket,
}

/// 纹理槽（节点 +0x10 数组，0x18 步：{+0 纹理值,+4 replaceable id,+8..,+0x10 UV 指针}）。
#[derive(Debug, Clone, PartialEq)]
pub struct TextureSlot {
    /// TEXS 原路径串（空=无路径）。
    pub path: String,
    /// 纹理键。
    pub key: TextureKey,
    /// 槽 +4=TEXS replaceable id（`FUN_6f748380` 替换标记）。
    pub replaceable_id: u32,
    /// 层 +0x28 的 UV 集下标。
    pub uv_set: u32,
    /// 逐顶点 UV（`UVAS[uv_set]` 前 vertex_count 项）。
    pub uvs: Vec<[f32; 2]>,
}

/// 绘制组（节点 +0x74 数组，0x18 步：{+0 mode,+8 count,+0xc count,+0x10 u16 索引}）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrawGroup {
    /// mode=`FUN_6f7499e0(PTYP[i])`。
    pub mode: u32,
    /// count=PCNT[i]。
    pub count: u32,
    /// u16 索引=PVTX 运行偏移切片。
    pub indices: Vec<u16>,
}

/// CliffGeoset 节点（AUCliffGeoset；本层承载 FUN_6f749c10 写入域）。
#[derive(Debug, Clone, PartialEq)]
pub struct CliffGeoset {
    /// 源 geoset 尾首 u32（记录 +0x90=材质下标）。
    pub material_index: u32,
    /// 节点 +0x34 原始位置（VRTX）。
    pub positions: Vec<[f32; 3]>,
    /// 节点 +0x44 工作位置（装配时=原始位置副本）。
    pub working: Vec<[f32; 3]>,
    /// 节点 +0x54 法线（NRMS）。
    pub normals: Vec<[f32; 3]>,
    /// 绘制组。
    pub groups: Vec<DrawGroup>,
    /// 纹理槽（逐材质层）。
    pub textures: Vec<TextureSlot>,
}

impl CliffGeoset {
    /// 顶点数（节点 +0x40）。
    pub fn vertex_count(&self) -> u32 {
        self.positions.len() as u32
    }
}

/// CliffModel（`FUN_6f748610` out：节点链＋请求名）。
#[derive(Debug, Clone, PartialEq)]
pub struct CliffModel {
    /// 请求名（`.mdl`）。
    pub name: String,
    /// 节点（FUN_6f749c10 逐 geoset 链入序）。
    pub nodes: Vec<CliffGeoset>,
}

/// 装配错误面（引擎不设防的越界/失配——本层结构化拒）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssembleError {
    /// PCNT 短于 PTYP。
    PrimitiveCountMissing { geoset: usize, index: usize },
    /// 组索引切片越过 PVTX 末尾。
    IndexSliceOverrun {
        geoset: usize,
        group: usize,
        offset: usize,
        count: usize,
        indices: usize,
    },
    /// 法线/UV 流顶点数≠位置流。
    StreamLengthMismatch {
        geoset: usize,
        stream: &'static str,
        got: usize,
        expect: usize,
    },
    /// 材质下标越界。
    MaterialIndexOutOfRange {
        geoset: usize,
        index: u32,
        materials: usize,
    },
    /// 层纹理下标越界。
    TextureIndexOutOfRange {
        geoset: usize,
        layer: usize,
        index: u32,
        textures: usize,
    },
    /// 层 UV 集下标越界。
    UvSetOutOfRange {
        geoset: usize,
        layer: usize,
        uv_set: u32,
        uv_sets: usize,
    },
}

impl fmt::Display for AssembleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PrimitiveCountMissing { geoset, index } => {
                write!(f, "geoset {geoset}：PCNT 缺第 {index} 项")
            }
            Self::IndexSliceOverrun {
                geoset,
                group,
                offset,
                count,
                indices,
            } => write!(
                f,
                "geoset {geoset} 组 {group}：索引切片 [{offset}..{offset}+{count}) 越过 PVTX（{indices}）"
            ),
            Self::StreamLengthMismatch {
                geoset,
                stream,
                got,
                expect,
            } => write!(f, "geoset {geoset}：{stream} 流 {got} 顶点≠位置流 {expect}"),
            Self::MaterialIndexOutOfRange {
                geoset,
                index,
                materials,
            } => write!(f, "geoset {geoset}：材质下标 {index} ≥ {materials}"),
            Self::TextureIndexOutOfRange {
                geoset,
                layer,
                index,
                textures,
            } => write!(f, "geoset {geoset} 层 {layer}：纹理下标 {index} ≥ {textures}"),
            Self::UvSetOutOfRange {
                geoset,
                layer,
                uv_set,
                uv_sets,
            } => write!(f, "geoset {geoset} 层 {layer}：UV 集 {uv_set} ≥ {uv_sets}"),
        }
    }
}

impl std::error::Error for AssembleError {}

/// `FUN_6f749c10`：逐 geoset→节点（三流＋绘制组＋纹理槽）。`name`=请求名。
pub fn assemble(model: &MdlxModel, name: &str) -> Result<CliffModel, AssembleError> {
    let mut nodes = Vec::with_capacity(model.geosets.len());
    for (gi, gs) in model.geosets.iter().enumerate() {
        let vertex_count = gs.positions.len();
        if gs.normals.len() != vertex_count {
            return Err(AssembleError::StreamLengthMismatch {
                geoset: gi,
                stream: "NRMS",
                got: gs.normals.len(),
                expect: vertex_count,
            });
        }
        // 组环：PTYP 计数×{mode, PCNT[i], PVTX 切片}。
        let mut groups = Vec::with_capacity(gs.primitive_types.len());
        let mut offset = 0usize;
        for (i, &ptyp) in gs.primitive_types.iter().enumerate() {
            let Some(&count) = gs.primitive_counts.get(i) else {
                return Err(AssembleError::PrimitiveCountMissing {
                    geoset: gi,
                    index: i,
                });
            };
            let end = offset
                .checked_add(count as usize)
                .filter(|&end| end <= gs.indices.len())
                .ok_or(AssembleError::IndexSliceOverrun {
                    geoset: gi,
                    group: i,
                    offset,
                    count: count as usize,
                    indices: gs.indices.len(),
                })?;
            groups.push(DrawGroup {
                mode: render_tier(ptyp),
                count,
                indices: gs.indices[offset..end].to_vec(),
            });
            offset = end;
        }
        let material_index = gs.material_index();
        let material = model.materials.get(material_index as usize).ok_or(
            AssembleError::MaterialIndexOutOfRange {
                geoset: gi,
                index: material_index,
                materials: model.materials.len(),
            },
        )?;
        let mut textures = Vec::with_capacity(material.layers.len());
        for (li, layer) in material.layers.iter().enumerate() {
            let texture = model.textures.get(layer.texture_id as usize).ok_or(
                AssembleError::TextureIndexOutOfRange {
                    geoset: gi,
                    layer: li,
                    index: layer.texture_id,
                    textures: model.textures.len(),
                },
            )?;
            let uv_set = layer.uv_set_id();
            let set = gs
                .uv_sets
                .get(uv_set as usize)
                .ok_or(AssembleError::UvSetOutOfRange {
                    geoset: gi,
                    layer: li,
                    uv_set,
                    uv_sets: gs.uv_sets.len(),
                })?;
            if set.len() < vertex_count {
                return Err(AssembleError::StreamLengthMismatch {
                    geoset: gi,
                    stream: "UVAS",
                    got: set.len(),
                    expect: vertex_count,
                });
            }
            textures.push(TextureSlot {
                key: if texture.path.is_empty() {
                    TextureKey::DefaultBucket
                } else {
                    TextureKey::Path(texture.path.clone())
                },
                path: texture.path.clone(),
                replaceable_id: texture.replaceable,
                uv_set,
                uvs: set[..vertex_count].to_vec(),
            });
        }
        nodes.push(CliffGeoset {
            material_index,
            positions: gs.positions.clone(),
            working: gs.positions.clone(),
            normals: gs.normals.clone(),
            groups,
            textures,
        });
    }
    Ok(CliffModel {
        name: name.to_string(),
        nodes,
    })
}

/// `FUN_6f748380(条目, id, 纹理值)`：逐节点逐槽，`replaceable_id==id`→换纹理键。
/// 返回替换数（引擎无返回值）。
pub fn substitute_replaceable(entry: &mut CliffModel, id: u32, key: &TextureKey) -> usize {
    let mut hits = 0usize;
    for node in &mut entry.nodes {
        for slot in &mut node.textures {
            if slot.replaceable_id == id {
                slot.key = key.clone();
                hits += 1;
            }
        }
    }
    hits
}

/// `FUN_6f6fe6d0` 逐槽解析计数。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ResolveStats {
    /// 路径命中数。
    pub resolved: usize,
    /// 路径全缺→缺省桶数。
    pub defaulted: usize,
}

/// 装配后的纹理路径解析：`Path(p)`→`FUN_6f6fe6d0`（命中=`Resolved`，全缺=
/// `DefaultBucket`）；`DefaultBucket` 不动。
pub fn resolve_texture_keys<S: ModelSource>(entry: &mut CliffModel, src: &mut S) -> ResolveStats {
    let mut stats = ResolveStats::default();
    for node in &mut entry.nodes {
        for slot in &mut node.textures {
            if let TextureKey::Path(path) = &slot.key {
                slot.key = match resolve_texture_path(src, path) {
                    Some(hit) => {
                        stats.resolved += 1;
                        TextureKey::Resolved(hit)
                    }
                    None => {
                        stats.defaulted += 1;
                        TextureKey::DefaultBucket
                    }
                };
            }
        }
    }
    stats
}

/// 对拍规范串（探针 `canon_model` 同形；ASCII）：`M 名 sha 节点数`→逐节点
/// `N i 顶点数 法线数 材质 组数`、逐组 `g mode count 索引…`、逐槽
/// `t 类 replaceable uv集 路径|- 首/末 UV f32 位型`。类=P（路径非空）/D。
pub fn canonical_text(entry: &CliffModel, mdx_sha256_hex: &str) -> String {
    let mut out = format!(
        "M {} {} {}\n",
        entry.name,
        mdx_sha256_hex,
        entry.nodes.len()
    );
    for (i, node) in entry.nodes.iter().enumerate() {
        out.push_str(&format!(
            "N {i} {} {} {} {}\n",
            node.positions.len(),
            node.normals.len(),
            node.material_index,
            node.groups.len()
        ));
        for group in &node.groups {
            out.push_str(&format!("g {} {}", group.mode, group.count));
            for index in &group.indices {
                out.push_str(&format!(" {index}"));
            }
            out.push('\n');
        }
        for slot in &node.textures {
            let kind = if slot.path.is_empty() { 'D' } else { 'P' };
            let path = if slot.path.is_empty() {
                "-"
            } else {
                slot.path.as_str()
            };
            let zero = [0.0f32; 2];
            let first = slot.uvs.first().copied().unwrap_or(zero);
            let last = slot.uvs.last().copied().unwrap_or(zero);
            out.push_str(&format!(
                "t {kind} {} {} {path} {:08x} {:08x} {:08x} {:08x}\n",
                slot.replaceable_id,
                slot.uv_set,
                first[0].to_bits(),
                first[1].to_bits(),
                last[0].to_bits(),
                last[1].to_bits()
            ));
        }
    }
    out
}

/// 规范串的 sha256（十六进制）。
pub fn canonical_sha256(text: &str) -> String {
    let mut h = Sha256::new();
    h.update(text.as_bytes());
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 地址与定序表锚（static-pins 探针钉值）。
    #[test]
    fn anchors() {
        assert_eq!(FN_ASSEMBLY, 0x6f749c10);
        assert_eq!(FN_TIER_MAP, 0x6f7499e0);
        assert_eq!(FN_SUBSTITUTE, 0x6f748380);
        assert_eq!(DEFAULT_BUCKET, 2);
        assert_eq!(GEOS_TABLE_VA, 0x6fb77fc0);
        assert_eq!(GEOS_RECORD_STRIDE, 200);
        assert_eq!(
            GEOS_ORDERED_SLOTS,
            [
                ("VRTX", 0, 0x00),
                ("NRMS", 0, 0x10),
                ("PTYP", 1, 0x40),
                ("PCNT", 2, 0x50),
                ("PVTX", 3, 0x60),
                ("GNDX", 4, 0x30),
                ("MTGC", 2, 0x70),
                ("MATS", 2, 0x80),
            ]
        );
    }

    /// FUN_6f7499e0 全支。
    #[test]
    fn render_tier_branches() {
        assert_eq!(render_tier(4), 3);
        assert_eq!(render_tier(5), 4);
        assert_eq!(render_tier(0), 0);
        assert_eq!(render_tier(3), 0);
        assert_eq!(render_tier(6), 0);
    }

    fn uv(x: f32, y: f32) -> [f32; 2] {
        [x, y]
    }

    /// 合成模型：两材质三层的组环/纹理槽/替换/规范串。
    #[test]
    fn assemble_groups_slots_and_substitute() {
        use crate::model::{Geoset, Material, MaterialLayer, Texture};
        let layer = |filter: u32, tex: u32, slot4: u32, uv: u32| MaterialLayer {
            filter_mode: filter,
            shading_flags: 0,
            texture_id: tex,
            uv_slot: slot4,
            alpha_u32: uv,
            alpha_f32: 1.0,
            flipbook: None,
            alpha_track: None,
        };
        let mut model = MdlxModel::default();
        model.textures = vec![
            Texture {
                replaceable: 11,
                path: String::new(),
                flags: 0,
            },
            Texture {
                replaceable: 0,
                path: "X\\Y.blp".into(),
                flags: 0,
            },
        ];
        model.materials = vec![
            Material {
                priority: 0,
                flags1: 0,
                layers: vec![layer(0, 0, 0xffff_ffff, 0)],
            },
            Material {
                priority: 0,
                flags1: 0,
                layers: vec![layer(0, 1, 0, 1), layer(2, 0, 0, 0)],
            },
        ];
        let mut gs0 = Geoset::default();
        gs0.positions = vec![[0.0, 0.0, 0.0]; 4];
        gs0.normals = vec![[0.0, 0.0, 1.0]; 4];
        gs0.primitive_types = vec![4, 5];
        gs0.primitive_counts = vec![3, 2];
        gs0.indices = vec![0, 1, 2, 2, 3];
        gs0.tail.0[0] = 0;
        gs0.uv_sets = vec![vec![uv(0.0, 0.0); 4]];
        let mut gs1 = Geoset::default();
        gs1.positions = vec![[1.0; 3]; 3];
        gs1.normals = vec![[0.0, 0.0, 1.0]; 3];
        gs1.primitive_types = vec![4];
        gs1.primitive_counts = vec![3];
        gs1.indices = vec![0, 1, 2];
        gs1.tail.0[0] = 1;
        gs1.uv_sets = vec![vec![uv(0.25, 0.5); 3], vec![uv(0.75, 0.125); 3]];
        model.geosets = vec![gs0, gs1];
        let mut entry = assemble(&model, "N.mdl").expect("装配");
        assert_eq!(entry.nodes.len(), 2);
        let n0 = &entry.nodes[0];
        // 组环=PTYP×PCNT×PVTX 切片；mode=档位映射。
        assert_eq!(
            n0.groups,
            vec![
                DrawGroup {
                    mode: 3,
                    count: 3,
                    indices: vec![0, 1, 2]
                },
                DrawGroup {
                    mode: 4,
                    count: 2,
                    indices: vec![2, 3]
                }
            ]
        );
        assert_eq!(n0.material_index, 0);
        assert!(n0.working.eq(&n0.positions), "工作位置=原始位置副本");
        // 槽 0：空路径→缺省桶、replaceable 11；UV 集=层第 5 字段。
        assert_eq!(n0.textures.len(), 1);
        assert_eq!(n0.textures[0].key, TextureKey::DefaultBucket);
        assert_eq!(n0.textures[0].replaceable_id, 11);
        assert_eq!(n0.textures[0].uv_set, 0);
        let n1 = &entry.nodes[1];
        assert_eq!(n1.textures.len(), 2);
        assert_eq!(n1.textures[0].key, TextureKey::Path("X\\Y.blp".into()));
        assert_eq!(
            n1.textures[0].uv_set, 1,
            "UV 集=alpha_u32 域（层 +0x28），非 uv_slot"
        );
        assert_eq!(n1.textures[0].uvs, vec![uv(0.75, 0.125); 3]);
        // FUN_6f748380：replaceable 11→替换（节点 0 槽 0＋节点 1 槽 1 两处命中；
        // 节点 1 槽 0 的路径纹理 replaceable=0 不动）。
        assert_eq!(
            substitute_replaceable(&mut entry, 0xb, &TextureKey::Resolved("T\\C.blp".into())),
            2
        );
        assert_eq!(
            entry.nodes[0].textures[0].key,
            TextureKey::Resolved("T\\C.blp".into())
        );
        assert_eq!(
            entry.nodes[1].textures[1].key,
            TextureKey::Resolved("T\\C.blp".into())
        );
        assert_eq!(
            entry.nodes[1].textures[0].key,
            TextureKey::Path("X\\Y.blp".into()),
            "replaceable≠id 的槽不换"
        );
        assert_eq!(
            substitute_replaceable(&mut entry, 1, &TextureKey::DefaultBucket),
            0
        );
        // 规范串形。
        let text = canonical_text(&entry, "abc");
        assert!(text.starts_with("M N.mdl abc 2\nN 0 4 4 0 2\ng 3 3 0 1 2\ng 4 2 2 3\nt D 11 0 - 00000000 00000000 00000000 00000000\n"));
        // (0.75,0.125) 的 f32 位型=3f400000/3e000000。
        assert!(
            text.contains("t P 0 1 X\\Y.blp 3f400000 3e000000 3f400000 3e000000\n"),
            "{text}"
        );
        assert_eq!(canonical_sha256("abc").len(), 64);
        // 解析：Path→Resolved（.blp 命中）；替换后的键与缺省桶不动。
        let mut src = |p: &str| -> std::io::Result<Vec<u8>> {
            match p {
                "X\\Y.blp" => Ok(Vec::new()),
                _ => Err(std::io::Error::other("miss")),
            }
        };
        let stats = resolve_texture_keys(&mut entry, &mut src);
        assert_eq!(
            stats,
            ResolveStats {
                resolved: 1,
                defaulted: 0
            }
        );
        assert_eq!(
            entry.nodes[1].textures[0].key,
            TextureKey::Resolved("X\\Y.blp".into())
        );
        assert_eq!(
            entry.nodes[1].textures[1].key,
            TextureKey::Resolved("T\\C.blp".into()),
            "替换后的键不被解析改写"
        );
        // 候选扩展名全缺→缺省桶。
        let mut miss = |_: &str| -> std::io::Result<Vec<u8>> { Err(std::io::Error::other("miss")) };
        entry.nodes[1].textures[0].key = TextureKey::Path("Q\\R.tga".into());
        let stats = resolve_texture_keys(&mut entry, &mut miss);
        assert_eq!(
            stats,
            ResolveStats {
                resolved: 0,
                defaulted: 1
            }
        );
        assert_eq!(entry.nodes[1].textures[0].key, TextureKey::DefaultBucket);
    }

    /// 错误面六种（合成：一材质一层一纹理一 UV 集）。
    #[test]
    fn assemble_rejects_mismatch() {
        use crate::model::{Geoset, Material, MaterialLayer, Texture};
        let base = || {
            let mut gs = Geoset::default();
            gs.positions = vec![[0.0; 3]; 3];
            gs.normals = vec![[0.0, 0.0, 1.0]; 3];
            gs.primitive_types = vec![4];
            gs.primitive_counts = vec![3];
            gs.indices = vec![0, 1, 2];
            gs.uv_sets = vec![vec![[0.0; 2]; 3]];
            let mut m = MdlxModel::default();
            m.geosets = vec![gs];
            m.textures = vec![Texture {
                replaceable: 0,
                path: String::new(),
                flags: 0,
            }];
            m.materials = vec![Material {
                priority: 0,
                flags1: 0,
                layers: vec![MaterialLayer {
                    filter_mode: 0,
                    shading_flags: 0,
                    texture_id: 0,
                    uv_slot: 0xffff_ffff,
                    alpha_u32: 0,
                    alpha_f32: 1.0,
                    flipbook: None,
                    alpha_track: None,
                }],
            }];
            m
        };
        let mut m = base();
        m.geosets[0].normals.pop();
        assert_eq!(
            assemble(&m, "n"),
            Err(AssembleError::StreamLengthMismatch {
                geoset: 0,
                stream: "NRMS",
                got: 2,
                expect: 3
            })
        );
        let mut m = base();
        m.geosets[0].primitive_counts.clear();
        assert_eq!(
            assemble(&m, "n"),
            Err(AssembleError::PrimitiveCountMissing {
                geoset: 0,
                index: 0
            })
        );
        let mut m = base();
        m.geosets[0].primitive_counts = vec![4];
        assert_eq!(
            assemble(&m, "n"),
            Err(AssembleError::IndexSliceOverrun {
                geoset: 0,
                group: 0,
                offset: 0,
                count: 4,
                indices: 3
            })
        );
        let mut m = base();
        m.geosets[0].tail.0[0] = 1;
        assert_eq!(
            assemble(&m, "n"),
            Err(AssembleError::MaterialIndexOutOfRange {
                geoset: 0,
                index: 1,
                materials: 1
            })
        );
        let mut m = base();
        m.materials[0].layers[0].texture_id = 1;
        assert_eq!(
            assemble(&m, "n"),
            Err(AssembleError::TextureIndexOutOfRange {
                geoset: 0,
                layer: 0,
                index: 1,
                textures: 1
            })
        );
        // 层 +0x24（旧名 uv_slot）=0xffffffff 不参与 UV 集选择；层 +0x28 才是。
        let mut m = base();
        m.materials[0].layers[0].alpha_u32 = 5;
        assert_eq!(
            assemble(&m, "n"),
            Err(AssembleError::UvSetOutOfRange {
                geoset: 0,
                layer: 0,
                uv_set: 5,
                uv_sets: 1
            })
        );
        let mut m = base();
        m.geosets[0].uv_sets = vec![vec![[0.0; 2]; 2]];
        assert_eq!(
            assemble(&m, "n"),
            Err(AssembleError::StreamLengthMismatch {
                geoset: 0,
                stream: "UVAS",
                got: 2,
                expect: 3
            })
        );
    }
}
