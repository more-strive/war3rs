//! BONE / HELP：节点层级 + 关键帧轨道（轨道三类：`KGTR` 平移 / `KGRT` 旋转 / `KGSC` 缩放）
//!
//! 载荷是**自描述**的，每个节点自带长度：
//! `[u32 size][name 80][objectId][parentId][flags][tracks…]`，其中 `size` 含自身，
//! 覆盖到 `flags` 与轨道结束为止；`BONE` 在这之后**还有** `geosetId` /
//! `geosetAnimationId` 两个 `i32`（不计入 `size`），`HELP` 没有。
//!
//! 三条字段序都是从字节反推出来的（gutz00 节点 size=96 无轨道、Box04 的
//! size=1516 里恰好是 1420 字节的 KGRT），并用整块「刚好走完」验证过：
//! Footman 的 25 个骨骼节点逐个解完正好落在 chunk 末尾、差 0 字节。
//!
//! 轨道记录格式见 [`super::track`]：头固定 16 字节、v800 就有 `interp`。
//!
//! PIVT 与节点数组按**同一顺序**对齐（chunk 出现顺序），蒙皮时的矩阵索引
//! 就是这里的下标。

use super::fixed_string;
use super::track::{self, Track};
use w3formats::{FormatError, Reader, Result};

pub use super::track::{Interp, Key, Lerp};

/// 名字字段宽度
pub const NAME_LEN: usize = 80;
/// 节点定长头：size(4) + name(80) + objectId/parentId/flags(12)
pub const HEAD_LEN: usize = 4 + NAME_LEN + 12;
/// BONE 尾部的 geosetId / geosetAnimationId
pub const BONE_TAIL: usize = 8;
/// 轨道头长度（转发自 [`super::track`]，老引用点不用改）
pub const TRACK_HEAD: usize = track::HEAD_LEN;

/// 节点来源块（两者结构相同，只差尾部 8 字节）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    Bone,
    Helper,
}

impl NodeKind {
    fn tail(self) -> usize {
        match self {
            Self::Bone => BONE_TAIL,
            Self::Helper => 0,
        }
    }
}

/// 一个节点（骨骼或辅助点）
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub kind: NodeKind,
    pub name: String,
    pub object_id: i32,
    pub parent_id: i32,
    pub flags: u32,
    pub translation: Track<[f32; 3]>,
    pub rotation: Track<[f32; 4]>,
    pub scaling: Track<[f32; 3]>,
    /// 仅 BONE：绑定的网格下标（-1 = 无 / 多）
    pub geoset_id: i32,
    /// 仅 BONE：绑定的网格动画下标（-1 = 无）
    pub geoset_animation_id: i32,
}

impl Node {
    /// 父节点下标（None = 根）
    pub fn parent(&self, total: usize) -> Option<usize> {
        let p = self.parent_id;
        (p >= 0 && (p as usize) < total).then_some(p as usize)
    }
}

/// 节点 flags（只有渲染会用到的几个；其余位原样保留在 `flags` 里）
///
/// 位序经真语料校对（2026-11-04，2048 个模型 / 27641 个节点）：
/// `0x2`（不继承旋转）出现 2349 次，`0x4`（不继承缩放）只有个位数——
/// 这与"独立朝向的挂点常见、独立缩放的挂点罕见"一致；反过来标会把两者对调。
///
/// `0x8` 是 `Billboarded` 的铁证来自名字：带这一位的节点在特效模型里
/// 清一色是 `Plane04` / `Box02` 这类**面向相机的特效平面**。
///
/// `0x100` 在 21426 个节点上置位（占 77%），名字上分辨不出共性，语义未知——
/// **原样保留，不参与任何逻辑**，也不猜。
pub mod flags {
    /// 不继承父节点的平移
    pub const DONT_INHERIT_TRANSLATION: u32 = 0x1;
    /// 不继承父节点的旋转
    pub const DONT_INHERIT_ROTATION: u32 = 0x2;
    /// 不继承父节点的缩放
    pub const DONT_INHERIT_SCALING: u32 = 0x4;
    /// 始终面向相机（特效平面）
    pub const BILLBOARDED: u32 = 0x8;
    /// 面向相机但锁定 X 轴
    pub const BILLBOARDED_LOCK_X: u32 = 0x10;
    /// 面向相机但锁定 Y 轴
    pub const BILLBOARDED_LOCK_Y: u32 = 0x20;
    /// 面向相机但锁定 Z 轴
    pub const BILLBOARDED_LOCK_Z: u32 = 0x40;
    /// 锚定相机（跟随相机移动，不随模型）
    pub const CAMERA_ANCHORED: u32 = 0x80;

    /// 任一 billboard 位
    pub const BILLBOARD_MASK: u32 =
        BILLBOARDED | BILLBOARDED_LOCK_X | BILLBOARDED_LOCK_Y | BILLBOARDED_LOCK_Z;
}

/// 通用节点部：所有"带骨骼轨道的对象 chunk"（PRE2/RIBB/EVTS…）共用的头。
///
/// 与 BONE/HELP 的差异在**外层还有一条记录 size**：`[u32 外层][u32 节点部 size]
/// [name][oid][pid][flags][KGTR/KGRT/KGSC…]`，静态字段与发射器轨道夹在
/// 节点部之后、外层之内（hexdump 定案，2026-11-04；见 `particle.rs` 模块注释）。
#[derive(Debug, Clone, PartialEq)]
pub struct NodeBase {
    pub name: String,
    pub object_id: i32,
    pub parent_id: i32,
    pub flags: u32,
    pub translation: Track<[f32; 3]>,
    pub rotation: Track<[f32; 4]>,
    pub scaling: Track<[f32; 3]>,
}

/// 从"节点部 size"处读起，停在节点轨道结束处（后续是调用方自己的静态块）
pub fn read_node_part(r: &mut Reader<'_>) -> Result<NodeBase> {
    let node_size = r.u32()? as usize;
    if node_size < HEAD_LEN || node_size - 4 > r.remaining() {
        return Err(FormatError::Invalid(format!(
            "节点部 size {node_size} 越界（剩余 {}）",
            r.remaining()
        )));
    }
    let body = r.take(node_size - 4)?;
    let mut br = Reader::new(body);
    let name = fixed_string(br.take(NAME_LEN)?);
    let object_id = br.i32()?;
    let parent_id = br.i32()?;
    let flags = br.u32()?;

    let mut base = NodeBase {
        name,
        object_id,
        parent_id,
        flags,
        translation: Track::default(),
        rotation: Track::default(),
        scaling: Track::default(),
    };
    while br.remaining() > 0 {
        if br.remaining() < TRACK_HEAD {
            return Err(FormatError::Invalid(format!(
                "节点 {} 轨道头只剩 {} 字节",
                base.name,
                br.remaining()
            )));
        }
        let head = track::read_head(&mut br)?;
        match &head.tag {
            b"KGTR" => base.translation = track::vec3(&mut br, &head)?,
            b"KGRT" => base.rotation = track::quat(&mut br, &head)?,
            b"KGSC" => base.scaling = track::vec3(&mut br, &head)?,
            _ => return Err(track::unknown(&head, &format!("节点 {}", base.name))),
        }
    }
    Ok(base)
}

/// 解一块 `BONE` / `HELP` 载荷
pub fn parse(payload: &[u8], kind: NodeKind) -> Result<Vec<Node>> {
    let mut r = Reader::new(payload);
    let mut out = Vec::new();
    while r.remaining() > 0 {
        let start = r.pos();
        let size = r.u32()? as usize;
        if size < HEAD_LEN || size - 4 > r.remaining() {
            return Err(FormatError::Invalid(format!(
                "{} 第 {} 个节点：size {size} 越界（剩余 {}）",
                kind_name(kind),
                out.len() + 1,
                r.remaining() + 4
            )));
        }
        let body = r.take(size - 4)?;
        let mut node = one(body, kind).map_err(|e| {
            FormatError::Invalid(format!(
                "{} 第 {} 个节点（@{start:#x}）：{e}",
                kind_name(kind),
                out.len() + 1
            ))
        })?;
        // BONE 的两个 geoset 引用在 size 之外（这是它比 HELP 多 8 字节的原因）
        if kind.tail() > 0 {
            node.geoset_id = r.i32()?;
            node.geoset_animation_id = r.i32()?;
        }
        out.push(node);
    }
    Ok(out)
}

fn kind_name(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::Bone => "BONE",
        NodeKind::Helper => "HELP",
    }
}

fn one(body: &[u8], kind: NodeKind) -> Result<Node> {
    let mut r = Reader::new(body);
    let name = fixed_string(r.take(NAME_LEN)?);
    let object_id = r.i32()?;
    let parent_id = r.i32()?;
    let flags = r.u32()?;

    let mut translation = Track::default();
    let mut rotation = Track::default();
    let mut scaling = Track::default();
    while r.remaining() > 0 {
        if r.remaining() < TRACK_HEAD {
            return Err(FormatError::Invalid(format!(
                "轨道头只剩 {} 字节（不足 {TRACK_HEAD}）",
                r.remaining()
            )));
        }
        let head = track::read_head(&mut r)?;
        match &head.tag {
            b"KGTR" => translation = track::vec3(&mut r, &head)?,
            b"KGRT" => rotation = track::quat(&mut r, &head)?,
            b"KGSC" => scaling = track::vec3(&mut r, &head)?,
            _ => {
                // 未知轨道无法算长度（值宽未知），只能报错——但点名是哪个 tag，
                // 免得以后加块时又变成"静默画歪"
                return Err(track::unknown(&head, &format!("节点 {name}")));
            }
        }
    }

    Ok(Node {
        kind,
        name,
        object_id,
        parent_id,
        flags,
        translation,
        rotation,
        scaling,
        geoset_id: -1,
        geoset_animation_id: -1,
    })
}

#[cfg(test)]
mod tests;
