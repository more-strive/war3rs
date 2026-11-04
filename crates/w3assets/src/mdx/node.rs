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
//! 轨道头**固定 16 字节**（`tag` + `count` + `interpolationType` + `globalSeqId`），
//! 这一点与版本无关（v800 也有 interp 字段）。记录步长取决于 interp：
//! `count × (4 + 值宽 × (interp > 1 ? 3 : 1))`——线性只有值，Hermite/Bezier
//! 还带 inTan/outTan。**按 v900 才有 interp 实现会错位 8 字节/轨道**。
//!
//! PIVT 与节点数组按**同一顺序**对齐（chunk 出现顺序），蒙皮时的矩阵索引
//! 就是这里的下标。

use super::fixed_string;
use w3formats::{FormatError, Reader, Result};

/// 名字字段宽度
pub const NAME_LEN: usize = 80;
/// 节点定长头：size(4) + name(80) + objectId/parentId/flags(12)
pub const HEAD_LEN: usize = 4 + NAME_LEN + 12;
/// BONE 尾部的 geosetId / geosetAnimationId
pub const BONE_TAIL: usize = 8;
/// 轨道头：tag(4) + count(4) + interp(4) + globalSeqId(4)
pub const TRACK_HEAD: usize = 16;
/// 单条轨道的关键帧上限（防损坏文件的天量分配）
const MAX_KEYS: usize = 1_000_000;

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

/// 关键帧插值方式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interp {
    /// 不插值（阶跃）
    Dont,
    Linear,
    Hermite,
    Bezier,
    /// 未知值：按线性处理（比报错更耐脏，且不会错位——步长已算对）
    Unknown(u32),
}

impl Interp {
    fn from_u32(v: u32) -> Self {
        match v {
            0 => Self::Dont,
            1 => Self::Linear,
            2 => Self::Hermite,
            3 => Self::Bezier,
            other => Self::Unknown(other),
        }
    }

    /// 记录里是否带 inTan / outTan（Hermite 与 Bezier 都带，步长相同）
    fn has_tangents(self) -> bool {
        matches!(self, Self::Hermite | Self::Bezier)
    }
}

/// 一个关键帧
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Key<V> {
    /// 帧时间（毫秒，模型全局时间轴）
    pub frame: u32,
    pub value: V,
    pub in_tan: V,
    pub out_tan: V,
}

/// 一条轨道（空轨道表示"该节点没有这段动画"，用默认值）
#[derive(Debug, Clone, PartialEq)]
pub struct Track<V> {
    pub interp: Interp,
    /// 全局序列下标（-1 = 属于具体序列，由时间轴自然分段）
    pub global_sequence: i32,
    pub keys: Vec<Key<V>>,
}

impl<V> Default for Track<V> {
    fn default() -> Self {
        Self {
            interp: Interp::Dont,
            global_sequence: -1,
            keys: Vec::new(),
        }
    }
}

impl<V> Track<V> {
    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }
}

/// 可插值的值类型（三分量向量与四元数）
pub trait Lerp: Copy {
    /// 线性插值
    fn lerp(a: Self, b: Self, t: f32) -> Self;
    /// 三次 Hermite：`m0`/`m1` 是切线，`dt` 是相邻帧间隔（毫秒）
    fn hermite(p0: Self, m0: Self, m1: Self, p1: Self, t: f32, dt: f32) -> Self;
}

impl Lerp for [f32; 3] {
    fn lerp(a: Self, b: Self, t: f32) -> Self {
        [
            a[0] + (b[0] - a[0]) * t,
            a[1] + (b[1] - a[1]) * t,
            a[2] + (b[2] - a[2]) * t,
        ]
    }

    fn hermite(p0: Self, m0: Self, m1: Self, p1: Self, t: f32, _dt: f32) -> Self {
        let h = hermite_weights(t);
        let mix = |i: usize| h[0] * p0[i] + h[1] * m0[i] + h[2] * p1[i] + h[3] * m1[i];
        [mix(0), mix(1), mix(2)]
    }
}

impl Lerp for [f32; 4] {
    /// 四元数用归一化线性插值（nlerp）：关键帧间隔本来就小，观感与 slerp
    /// 无差；而且不必调 `acos`，不碰确定性纪律的禁用函数清单。
    fn lerp(a: Self, b: Self, t: f32) -> Self {
        // 取最短弧：点积为负则翻转后半段，否则角色会"绕远路"转
        let d = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
        let s = if d < 0.0 { -1.0 } else { 1.0 };
        normalize4([
            a[0] + (s * b[0] - a[0]) * t,
            a[1] + (s * b[1] - a[1]) * t,
            a[2] + (s * b[2] - a[2]) * t,
            a[3] + (s * b[3] - a[3]) * t,
        ])
    }

    fn hermite(p0: Self, m0: Self, m1: Self, p1: Self, t: f32, _dt: f32) -> Self {
        let h = hermite_weights(t);
        let mix = |i: usize| h[0] * p0[i] + h[1] * m0[i] + h[2] * p1[i] + h[3] * m1[i];
        normalize4([mix(0), mix(1), mix(2), mix(3)])
    }
}

/// Hermite 基函数系数：`h00 / h10 / h01 / h11`
///
/// **切线不再乘帧间隔**（真语料实证）：战3 的 inTan/outTan 本身就是归一化
/// 系数，不是"每秒导数"。按后者实现时乘上毫秒间隔（dt≈200）会把位移放大
/// 两个数量级——大法师的骨骼会飞到 (432, 0, 1306)，而模型应只有几十单位。
fn hermite_weights(t: f32) -> [f32; 4] {
    let t2 = t * t;
    let t3 = t2 * t;
    [
        2.0 * t3 - 3.0 * t2 + 1.0,
        t3 - 2.0 * t2 + t,
        -2.0 * t3 + 3.0 * t2,
        t3 - t2,
    ]
}

fn normalize4(v: [f32; 4]) -> [f32; 4] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2] + v[3] * v[3]).sqrt();
    if len <= 1e-8 {
        return [0.0, 0.0, 0.0, 1.0];
    }
    [v[0] / len, v[1] / len, v[2] / len, v[3] / len]
}

impl<V: Lerp> Track<V> {
    /// 求 `frame`（毫秒）处的值；空轨道返回 `None`（调用方用默认值）
    pub fn eval(&self, frame: f32) -> Option<V> {
        let keys = &self.keys;
        match keys.len() {
            0 => None,
            1 => Some(keys[0].value),
            n => {
                // 越界一律夹到端点：序列区间外的采样不该外插
                if frame <= keys[0].frame as f32 {
                    return Some(keys[0].value);
                }
                if frame >= keys[n - 1].frame as f32 {
                    return Some(keys[n - 1].value);
                }
                let i = keys
                    .partition_point(|k| (k.frame as f32) <= frame)
                    .saturating_sub(1);
                let a = &keys[i];
                let b = &keys[i + 1];
                let dt = b.frame as f32 - a.frame as f32;
                if dt <= 0.0 {
                    return Some(b.value);
                }
                let t = (frame - a.frame as f32) / dt;
                Some(match self.interp {
                    // 阶跃：保持前一个关键帧
                    Interp::Dont => a.value,
                    Interp::Linear | Interp::Unknown(_) => V::lerp(a.value, b.value, t),
                    Interp::Hermite | Interp::Bezier => {
                        V::hermite(a.value, a.out_tan, b.in_tan, b.value, t, dt)
                    }
                })
            }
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
pub mod flags {
    /// 不继承父节点的平移
    pub const DONT_INHERIT_TRANSLATION: u32 = 0x1;
    /// 不继承父节点的缩放
    pub const DONT_INHERIT_SCALING: u32 = 0x2;
    /// 不继承父节点的旋转
    pub const DONT_INHERIT_ROTATION: u32 = 0x4;
    /// 始终面向相机
    pub const BILLBOARDED: u32 = 0x8;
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
        let tag = r.fourcc()?;
        let count = r.count("关键帧", MAX_KEYS)?;
        let interp = Interp::from_u32(r.u32()?);
        let global_sequence = r.i32()?;
        match &tag {
            b"KGTR" => translation = vec3_track(&mut r, count, interp, global_sequence)?,
            b"KGRT" => rotation = quat_track(&mut r, count, interp, global_sequence)?,
            b"KGSC" => scaling = vec3_track(&mut r, count, interp, global_sequence)?,
            _ => {
                // 未知轨道无法算长度（值宽未知），只能报错——但点名是哪个 tag，
                // 免得以后加块时又变成"静默画歪"
                return Err(FormatError::Invalid(format!(
                    "未知轨道 {}（节点 {name}）",
                    String::from_utf8_lossy(&tag)
                )));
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

fn vec3_track(
    r: &mut Reader<'_>,
    count: usize,
    interp: Interp,
    global_sequence: i32,
) -> Result<Track<[f32; 3]>> {
    let mut keys = Vec::with_capacity(count);
    for _ in 0..count {
        let frame = r.u32()?;
        let value = r.f32x3()?;
        let (in_tan, out_tan) = if interp.has_tangents() {
            (r.f32x3()?, r.f32x3()?)
        } else {
            ([0.0; 3], [0.0; 3])
        };
        keys.push(Key {
            frame,
            value,
            in_tan,
            out_tan,
        });
    }
    Ok(Track {
        interp,
        global_sequence,
        keys,
    })
}

fn quat_track(
    r: &mut Reader<'_>,
    count: usize,
    interp: Interp,
    global_sequence: i32,
) -> Result<Track<[f32; 4]>> {
    let mut keys = Vec::with_capacity(count);
    for _ in 0..count {
        let frame = r.u32()?;
        // 顺序是 (x, y, z, w)：战3 的模型里恒等旋转写成 (0,0,0,1)
        let value = [r.f32()?, r.f32()?, r.f32()?, r.f32()?];
        let (in_tan, out_tan) = if interp.has_tangents() {
            (
                [r.f32()?, r.f32()?, r.f32()?, r.f32()?],
                [r.f32()?, r.f32()?, r.f32()?, r.f32()?],
            )
        } else {
            ([0.0; 4], [0.0; 4])
        };
        keys.push(Key {
            frame,
            value,
            in_tan,
            out_tan,
        });
    }
    Ok(Track {
        interp,
        global_sequence,
        keys,
    })
}

#[cfg(test)]
mod tests;
