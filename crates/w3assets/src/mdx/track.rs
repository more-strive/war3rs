//! 关键帧轨道：MDX 里所有"随时间变的东西"都是这一套记录格式。
//!
//! 一条轨道的结构是**固定 16 字节头** + `count` 个定长关键帧：
//!
//! ```text
//! [tag 4][count u32][interp u32][globalSeqId i32]
//! 每帧：[frame u32][value][inTan?][outTan?]
//! ```
//!
//! 两个容易错的点都实测过：
//!
//! - **头固定 16 字节，v800 就有 `interp`**。按"v900 才有 interp"实现会让每条轨道
//!   错 4 字节，第一个轨道之后全歪。
//! - **步长取决于 interp**：`Dont`/`Linear` 每帧只有一个值，`Hermite`/`Bezier`
//!   还带 inTan/outTan（各一个值宽）。
//!
//! 值宽由 tag 决定，所以 `count` 与 `interp` 已知就能算整条轨道的长度——这正是
//! 自描述结构的价值：即使不认识的 tag，也能报出是哪个（见 [`TrackHead::tag`]）。

use w3formats::{FormatError, Reader, Result};

/// 单条轨道的关键帧上限（防损坏文件的天量分配）
pub const MAX_KEYS: usize = 1_000_000;
/// 轨道头：tag(4) + count(4) + interp(4) + globalSeqId(4)
pub const HEAD_LEN: usize = 16;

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
    pub fn from_u32(v: u32) -> Self {
        match v {
            0 => Self::Dont,
            1 => Self::Linear,
            2 => Self::Hermite,
            3 => Self::Bezier,
            other => Self::Unknown(other),
        }
    }

    /// 记录里是否带 inTan / outTan（Hermite 与 Bezier 都带，步长相同）
    pub fn has_tangents(self) -> bool {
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

/// 一条轨道（空轨道表示"该对象没有这段动画"，用默认值）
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

/// 可插值的值类型（标量 / 三分量向量 / 四元数）
pub trait Lerp: Copy {
    /// 线性插值
    fn lerp(a: Self, b: Self, t: f32) -> Self;
    /// 三次 Hermite：`m0`/`m1` 是切线，`dt` 是相邻帧间隔（毫秒）
    fn hermite(p0: Self, m0: Self, m1: Self, p1: Self, t: f32, dt: f32) -> Self;
}

impl Lerp for f32 {
    fn lerp(a: Self, b: Self, t: f32) -> Self {
        a + (b - a) * t
    }

    fn hermite(p0: Self, m0: Self, m1: Self, p1: Self, t: f32, _dt: f32) -> Self {
        let h = hermite_weights(t);
        h[0] * p0 + h[1] * m0 + h[2] * p1 + h[3] * m1
    }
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

/// 整数 ID 轨（`KMTF` 换贴图）：不插值，取前一个关键帧
impl Lerp for u32 {
    fn lerp(a: Self, _b: Self, _t: f32) -> Self {
        a
    }

    fn hermite(p0: Self, _m0: Self, _m1: Self, _p1: Self, _t: f32, _dt: f32) -> Self {
        p0
    }
}

/// Hermite 基函数系数：`h00 / h10 / h01 / h11`
///
/// **切线不再乘帧间隔**（真语料实证）：战3 的 inTan/outTan 本身就是归一化
/// 系数，不是"每秒导数"。按后者实现时乘上毫秒间隔（dt≈200）会把位移放大
/// 两个数量级——大法师的骨骼会飞到 (432, 0, 1306)，而模型应只有几十单位。
pub fn hermite_weights(t: f32) -> [f32; 4] {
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

    /// 只在轨道**自己的时间范围**内采样：`[首帧, 末帧]` 之外返回 `None`。
    ///
    /// 与 [`Track::eval`] 的"越界夹端点"是两种语义，别混用：
    ///
    /// - 骨骼轨必须给姿势，夹端点比不动更接近真相 → 用 `eval`
    /// - 网格动画 / 层动画只在**某几条序列**里存在（Knight 的 alpha 轨是
    ///   `29700..176667ms`，那是 Death 的段落）→ 序列外必须回到静态值，
    ///   否则 Stand 一帧就会把整个身体判成"不可见"（实测踩过）
    pub fn eval_in_range(&self, frame: f32) -> Option<V> {
        let first = self.keys.first()?.frame as f32;
        let last = self.keys.last()?.frame as f32;
        if frame < first || frame > last {
            return None;
        }
        self.eval(frame)
    }
}

/// 解开一条轨道的头
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrackHead {
    pub tag: [u8; 4],
    pub count: usize,
    pub interp: Interp,
    pub global_sequence: i32,
}

impl TrackHead {
    /// 四字符名（报告用）
    pub fn name(&self) -> String {
        String::from_utf8_lossy(&self.tag).into_owned()
    }
}

/// 读一个轨道头（调用方已确认剩余字节 ≥ [`HEAD_LEN`]）
pub fn read_head(r: &mut Reader<'_>) -> Result<TrackHead> {
    let tag = r.fourcc()?;
    let count = r.count("关键帧", MAX_KEYS)?;
    let interp = Interp::from_u32(r.u32()?);
    let global_sequence = r.i32()?;
    Ok(TrackHead {
        tag,
        count,
        interp,
        global_sequence,
    })
}

/// 三分量向量轨（`KGTR` / `KGSC` / `KGAC`）
pub fn vec3(r: &mut Reader<'_>, h: &TrackHead) -> Result<Track<[f32; 3]>> {
    let mut keys = Vec::with_capacity(h.count);
    for _ in 0..h.count {
        let frame = r.u32()?;
        let value = r.f32x3()?;
        let (in_tan, out_tan) = if h.interp.has_tangents() {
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
        interp: h.interp,
        global_sequence: h.global_sequence,
        keys,
    })
}

/// 四元数轨（`KGRT`）
pub fn quat(r: &mut Reader<'_>, h: &TrackHead) -> Result<Track<[f32; 4]>> {
    let mut keys = Vec::with_capacity(h.count);
    for _ in 0..h.count {
        let frame = r.u32()?;
        // 顺序是 (x, y, z, w)：战3 的模型里恒等旋转写成 (0,0,0,1)
        let value = [r.f32()?, r.f32()?, r.f32()?, r.f32()?];
        let (in_tan, out_tan) = if h.interp.has_tangents() {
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
        interp: h.interp,
        global_sequence: h.global_sequence,
        keys,
    })
}

/// 单值轨（`KGAO` alpha / `KMTA` 层 alpha）
pub fn float(r: &mut Reader<'_>, h: &TrackHead) -> Result<Track<f32>> {
    let mut keys = Vec::with_capacity(h.count);
    for _ in 0..h.count {
        let frame = r.u32()?;
        let value = r.f32()?;
        let (in_tan, out_tan) = if h.interp.has_tangents() {
            (r.f32()?, r.f32()?)
        } else {
            (0.0, 0.0)
        };
        keys.push(Key {
            frame,
            value,
            in_tan,
            out_tan,
        });
    }
    Ok(Track {
        interp: h.interp,
        global_sequence: h.global_sequence,
        keys,
    })
}

/// 整数轨（`KMTF` 换贴图：值是 TEXS 下标）
pub fn u32_track(r: &mut Reader<'_>, h: &TrackHead) -> Result<Track<u32>> {
    let mut keys = Vec::with_capacity(h.count);
    for _ in 0..h.count {
        let frame = r.u32()?;
        let value = r.u32()?;
        keys.push(Key {
            frame,
            value,
            in_tan: value,
            out_tan: value,
        });
    }
    Ok(Track {
        interp: h.interp,
        global_sequence: h.global_sequence,
        keys,
    })
}

/// 把未知 tag 变成可读的报错（点名比"静默画歪"好）
pub fn unknown(h: &TrackHead, where_: &str) -> FormatError {
    FormatError::Invalid(format!("未知轨道 {}（{where_}）", h.name()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scalar_linear_between_keys() {
        let t: Track<f32> = Track {
            interp: Interp::Linear,
            global_sequence: -1,
            keys: vec![
                Key {
                    frame: 0,
                    value: 0.0,
                    in_tan: 0.0,
                    out_tan: 0.0,
                },
                Key {
                    frame: 100,
                    value: 1.0,
                    in_tan: 0.0,
                    out_tan: 0.0,
                },
            ],
        };
        assert_eq!(t.eval(50.0), Some(0.5));
        // 越界夹端点，不外插
        assert_eq!(t.eval(-10.0), Some(0.0));
        assert_eq!(t.eval(200.0), Some(1.0));
    }

    #[test]
    fn integer_track_steps_not_blends() {
        let t: Track<u32> = Track {
            interp: Interp::Linear,
            global_sequence: -1,
            keys: vec![
                Key {
                    frame: 0,
                    value: 3,
                    in_tan: 3,
                    out_tan: 3,
                },
                Key {
                    frame: 100,
                    value: 7,
                    in_tan: 7,
                    out_tan: 7,
                },
            ],
        };
        // 贴图 ID 不能插值：中间只能落在前一个关键帧上
        assert_eq!(t.eval(50.0), Some(3));
        assert_eq!(t.eval(100.0), Some(7));
    }
}
