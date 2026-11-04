//! PRE2：粒子发射器（R5）。
//!
//! 记录布局（2026-11-04 真语料 hexdump + 全量 3286 模型探针定案）：
//!
//! ```text
//! [u32 外层 size][u32 节点部 size][name 80][oid][pid][flags]
//! [KGTR/KGRT/KGSC …节点部止][静态块 171 B][KP2* 轨道 …外层止]
//! ```
//!
//! - **双层 size 是它区别于 BONE/HELP 的要点**：外层覆盖整条记录，内层只覆盖
//!   节点部。按"单层 size"实现时 name 会从节点部 size 的字节读起，得到满屏
//!   乱码（本刀首版探针的实证，3286 个模型里 PRE2 全数校验失败就是它）。
//! - 静态块 171 B 字段序与 mdx-m3-viewer 一致；全量语料 filterMode∈{0..4}、
//!   rows/cols 合法、textureId 全部在册——布局错了这些值域不可能全对。
//! - 轨道八条全是单值：KP2S 速度 / KP2R 变化率 / KP2L 纬度 / KP2G 重力 /
//!   KP2E 发射率 / KP2N 宽 / KP2W 长 / KP2V 可见性。轨道只在自身时间范围内
//!   生效（R2.5 的 Knight 教训同款），范围外回静态值。

use super::node::{read_node_part, NodeBase};
use super::track::{self, Track};
use w3formats::{FormatError, Reader, Result};

/// 静态块宽度（不含 size 自身；见模块注释字段清单求和）
pub const STATIC_LEN: usize = 171;
/// 单个发射器允许的最大粒子占用（渲染侧采样上限的依据，防天量分配）
pub const MAX_PARTICLES: usize = 512;

/// 粒子混合模式（PRE2 自己的值域，与材质层 FilterMode 不同表）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticleBlend {
    /// 0：alpha 混合
    Blend,
    /// 1：加色（法术发光的主流，语料 2412/3790）
    Additive,
    /// 2：调制
    Modulate,
    /// 3：双倍调制
    Modulate2x,
    /// 4：alpha 键控（近似 alpha 测试）
    AlphaKey,
    Other(u32),
}

impl ParticleBlend {
    pub fn from_raw(raw: u32) -> Self {
        match raw {
            0 => Self::Blend,
            1 => Self::Additive,
            2 => Self::Modulate,
            3 => Self::Modulate2x,
            4 => Self::AlphaKey,
            other => Self::Other(other),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Blend => "混合",
            Self::Additive => "加色",
            Self::Modulate => "调制",
            Self::Modulate2x => "双倍调制",
            Self::AlphaKey => "alpha 键控",
            Self::Other(_) => "未知",
        }
    }
}

/// 发射器旗标（节点 flags 的高位段；低 8 位是通用 billboard/继承族，见 node::flags）
pub mod emitter_flags {
    /// 不受光照
    pub const UNSHADED: u32 = 0x8000;
    /// 粒子按远 Z 排序
    pub const SORT_PRIMS_FAR_Z: u32 = 0x10000;
    /// 线状发射（沿宽/长定义的线段而非矩形）
    pub const LINE_EMITTER: u32 = 0x20000;
    /// 不受战争迷雾影响
    pub const UNFOGGED: u32 = 0x40000;
    /// 粒子在模型空间而非相机空间计算（v1 未消费）
    pub const MODEL_SPACE: u32 = 0x80000;
    /// XY 平面四边形（v1 未消费）
    pub const XY_QUAD: u32 = 0x100000;
}

/// 一个粒子发射器
#[derive(Debug, Clone, PartialEq)]
pub struct ParticleEmitter {
    pub base: NodeBase,
    // ---- 静态块（字段序即字节序）----
    pub speed: f32,
    pub variation: f32,
    /// 发射锥半角（度，从发射轴量起）
    pub latitude: f32,
    pub gravity: f32,
    /// 粒子寿命（秒）
    pub life_span: f32,
    pub emission_rate: f32,
    /// 发射区宽/长（世界单位；0 = 点发射，语料主流）
    pub width: f32,
    pub length: f32,
    pub blend: ParticleBlend,
    /// 贴图集行/列
    pub rows: u32,
    pub columns: u32,
    /// 0=头粒子 1=尾粒子 2=两者（尾粒子 v1 不画，见 fx 模块）
    pub head_or_tail: u32,
    pub tail_length: f32,
    pub time_middle: f32,
    /// 三段生命各的染色（乘法调制）
    pub segment_colors: [[f32; 3]; 3],
    /// 三段生命各的 alpha（0..255）
    pub segment_alphas: [u8; 3],
    /// 三段生命各的尺寸缩放
    pub segment_scaling: [f32; 3],
    /// 头粒子 UV 区间 ×2：[LifeSpanUVAnim, DecayUVAnim]，每条 [start, end, repeat]
    pub head_intervals: [[u32; 3]; 2],
    /// 尾粒子 UV 区间 ×2：[TailUVAnim, TailDecayUVAnim]
    pub tail_intervals: [[u32; 3]; 2],
    /// TEXS 下标
    pub texture_id: i32,
    /// 一次性喷射（事件触发型，不进稳态采样）
    pub squirt: u32,
    pub priority_plane: i32,
    /// 非 0 时 texture_id 指向的贴图被运行时替换（如队伍色）
    pub replaceable_id: u32,
    // ---- 轨道 ----
    pub speed_track: Track<f32>,
    pub variation_track: Track<f32>,
    pub latitude_track: Track<f32>,
    pub gravity_track: Track<f32>,
    pub emission_track: Track<f32>,
    pub width_track: Track<f32>,
    pub length_track: Track<f32>,
    pub visibility: Track<f32>,
}

macro_rules! at {
    ($name:ident, $field:ident, $track:ident) => {
        /// `frame`（毫秒）处的值：轨道只在自身时间范围内生效，范围外回静态值
        pub fn $name(&self, frame: f32) -> f32 {
            self.$track.eval_in_range(frame).unwrap_or(self.$field)
        }
    };
}

impl ParticleEmitter {
    at!(speed_at, speed, speed_track);
    at!(latitude_at, latitude, latitude_track);
    at!(gravity_at, gravity, gravity_track);
    at!(emission_at, emission_rate, emission_track);
    at!(width_at, width, width_track);
    at!(length_at, length, length_track);

    /// 可见性（无轨时恒可见）；与数值轨不同，可见性轨按"夹端点"求值——
    /// 引擎对可见性轨的处理与骨骼轨同族（存疑处记档，出图对照再定）
    pub fn visible_at(&self, frame: f32) -> f32 {
        match self.visibility.keys.len() {
            0 => 1.0,
            _ => self.visibility.eval(frame).unwrap_or(1.0),
        }
    }
}

/// 解一块 `PRE2` 载荷
pub fn parse(payload: &[u8]) -> Result<Vec<ParticleEmitter>> {
    let mut r = Reader::new(payload);
    let mut out = Vec::new();
    while r.remaining() > 0 {
        let start = r.pos();
        let outer = r.u32()? as usize;
        if outer < 8 || outer - 4 > r.remaining() {
            return Err(FormatError::Invalid(format!(
                "PRE2 第 {} 条：外层 size {outer} 越界（剩余 {}）",
                out.len() + 1,
                r.remaining() + 4
            )));
        }
        let rec = r.take(outer - 4)?;
        out.push(one(rec).map_err(|e| {
            FormatError::Invalid(format!("PRE2 第 {} 条（@{start:#x}）：{e}", out.len() + 1))
        })?);
    }
    Ok(out)
}

fn one(rec: &[u8]) -> Result<ParticleEmitter> {
    let mut r = Reader::new(rec);
    let base = read_node_part(&mut r)?;
    if r.remaining() < STATIC_LEN {
        return Err(FormatError::Invalid(format!(
            "静态块剩 {} B（不足 {STATIC_LEN}）",
            r.remaining()
        )));
    }
    let mut s = Reader::new(r.take(STATIC_LEN)?);
    let speed = s.f32()?;
    let variation = s.f32()?;
    let latitude = s.f32()?;
    let gravity = s.f32()?;
    let life_span = s.f32()?;
    let emission_rate = s.f32()?;
    let width = s.f32()?;
    let length = s.f32()?;
    let blend = ParticleBlend::from_raw(s.u32()?);
    let rows = s.u32()?;
    let columns = s.u32()?;
    let head_or_tail = s.u32()?;
    let tail_length = s.f32()?;
    let time_middle = s.f32()?;
    let segment_colors = [s.f32x3()?, s.f32x3()?, s.f32x3()?];
    let segment_alphas = [s.u8()?, s.u8()?, s.u8()?];
    let segment_scaling = [s.f32()?, s.f32()?, s.f32()?];
    let head_intervals = [
        [s.u32()?, s.u32()?, s.u32()?],
        [s.u32()?, s.u32()?, s.u32()?],
    ];
    let tail_intervals = [
        [s.u32()?, s.u32()?, s.u32()?],
        [s.u32()?, s.u32()?, s.u32()?],
    ];
    let texture_id = s.i32()?;
    let squirt = s.u32()?;
    let priority_plane = s.i32()?;
    let replaceable_id = s.u32()?;

    let mut e = ParticleEmitter {
        base,
        speed,
        variation,
        latitude,
        gravity,
        life_span,
        emission_rate,
        width,
        length,
        blend,
        rows,
        columns,
        head_or_tail,
        tail_length,
        time_middle,
        segment_colors,
        segment_alphas,
        segment_scaling,
        head_intervals,
        tail_intervals,
        texture_id,
        squirt,
        priority_plane,
        replaceable_id,
        speed_track: Track::default(),
        variation_track: Track::default(),
        latitude_track: Track::default(),
        gravity_track: Track::default(),
        emission_track: Track::default(),
        width_track: Track::default(),
        length_track: Track::default(),
        visibility: Track::default(),
    };
    while r.remaining() > 0 {
        if r.remaining() < track::HEAD_LEN {
            return Err(FormatError::Invalid(format!(
                "发射器 {} 轨道头只剩 {} B",
                e.base.name,
                r.remaining()
            )));
        }
        let head = track::read_head(&mut r)?;
        match &head.tag {
            b"KP2S" => e.speed_track = track::float(&mut r, &head)?,
            b"KP2R" => e.variation_track = track::float(&mut r, &head)?,
            b"KP2L" => e.latitude_track = track::float(&mut r, &head)?,
            b"KP2G" => e.gravity_track = track::float(&mut r, &head)?,
            b"KP2E" => e.emission_track = track::float(&mut r, &head)?,
            b"KP2N" => e.width_track = track::float(&mut r, &head)?,
            b"KP2W" => e.length_track = track::float(&mut r, &head)?,
            b"KP2V" => e.visibility = track::float(&mut r, &head)?,
            _ => return Err(track::unknown(&head, &format!("PRE2 {}", e.base.name))),
        }
    }
    Ok(e)
}

#[cfg(test)]
mod tests;
