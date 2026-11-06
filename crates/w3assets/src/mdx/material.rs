//! MTLS：材质与材质层（贴图槽 / 混合模式 / 双面 / alpha）。
//!
//! 载荷同样是**自描述**的：`[u32 size][priority][flags]["LAYS"][u32 n][层…]`，
//! `size` 含自身 4 字节（实测：Footman 首材质 size=48 = 4+4+4+4+4+28）。
//! 每层也是 `[u32 size][filter][shadingFlags][textureId][texAnimId][coordId][alpha]`，
//! v800 的 size 是 28；重制版会更大（多出 emissive/fresnel 等），所以层内多余字节
//! **按 size 跳过**而不是判错——这正是自描述结构的好处。
//!
//! 「像不像 War3」有一半在这里：`filter_mode` 决定加色/调制/alpha 混合，
//! `shading_flags` 里的双面与无深度写入决定盾牌和披风的正反面表现。

use super::track::{self, Track};
use w3formats::{FormatError, Reader, Result};

/// 单个材质允许的最大层数（防损坏文件循环）
const MAX_LAYERS: usize = 64;
/// v800 的层头长度（size / filter / shading / texture / texAnim / coord / alpha）
const LAYER_HEAD_V800: usize = 28;

/// 材质：一组层按顺序叠加，全部画在同一个 geoset 上
#[derive(Debug, Clone, PartialEq)]
pub struct Material {
    pub priority_plane: u32,
    pub flags: u32,
    pub layers: Vec<Layer>,
}

/// 材质层：一次纹理采样 + 一种混合方式
#[derive(Debug, Clone, PartialEq)]
pub struct Layer {
    /// 混合模式原始值（见 [`FilterMode`]）
    pub filter_mode: FilterMode,
    /// 明暗/深度旗标（双面、无深度测试、无深度写入…）
    pub shading_flags: u32,
    /// TEXS 下标；-1 表示无贴图（纯色层）
    pub texture_id: i32,
    /// TXAN 下标；-1 表示不滚动
    pub texture_animation_id: i32,
    /// 使用的 UV 套号
    pub coord_id: u32,
    pub alpha: f32,
    /// `KMTF`：换贴图轨（值是 TEXS 下标）；空 = 恒用 `texture_id`
    pub texture_track: Track<u32>,
    /// `KMTA`：层透明度轨；空 = 恒用 `alpha`
    pub alpha_track: Track<f32>,
}

impl Layer {
    /// `frame` 处生效的 TEXS 下标（轨道只在自身时间范围内生效）
    pub fn texture_at(&self, frame: f32) -> i32 {
        match self.texture_track.eval_in_range(frame) {
            Some(v) => v as i32,
            None => self.texture_id,
        }
    }

    /// `frame` 处生效的层透明度（轨道只在自身时间范围内生效）
    pub fn alpha_at(&self, frame: f32) -> f32 {
        self.alpha_track.eval_in_range(frame).unwrap_or(self.alpha)
    }
}

/// 混合模式（`filter_mode`）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterMode {
    /// 0：不透明，直接覆盖
    None,
    /// 1：alpha 测试（阈值 0.75），边缘硬切
    Transparent,
    /// 2：alpha 混合（队伍色光晕常用）
    Blend,
    /// 3：加色（法术、发光）
    Additive,
    /// 4：加色 + 用 alpha 调制
    AddAlpha,
    /// 5：调制（乘）
    Modulate,
    /// 6：两倍调制
    Modulate2x,
    /// 未收录的值：保留原值，渲染时按不透明处理
    Other(u32),
}

impl FilterMode {
    pub fn from_raw(raw: u32) -> Self {
        match raw {
            0 => Self::None,
            1 => Self::Transparent,
            2 => Self::Blend,
            3 => Self::Additive,
            4 => Self::AddAlpha,
            5 => Self::Modulate,
            6 => Self::Modulate2x,
            other => Self::Other(other),
        }
    }

    /// 中文标签（报告用）
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "不透明",
            Self::Transparent => "alpha 测试",
            Self::Blend => "alpha 混合",
            Self::Additive => "加色",
            Self::AddAlpha => "加色+alpha",
            Self::Modulate => "调制",
            Self::Modulate2x => "双倍调制",
            Self::Other(_) => "未知",
        }
    }

    /// 是否需要按 alpha 做混合（渲染器据此选路径）
    pub fn blended(self) -> bool {
        matches!(self, Self::Blend | Self::Additive | Self::AddAlpha)
    }
}

/// 材质旗标里的关注位
pub mod flags {
    /// 双面渲染
    pub const TWO_SIDED: u32 = 0x10;
}

/// 层旗标里的关注位
pub mod layer_flags {
    /// 不受光照影响（发光层、法术特效层）
    pub const UNSHADED: u32 = 0x1;
    /// 双面
    pub const TWO_SIDED: u32 = 0x10;
    /// 不吃雾（远处的辉光不被雾色吞掉）
    pub const UNFOGGED: u32 = 0x20;
    /// 不做深度测试
    pub const NO_DEPTH_TEST: u32 = 0x40;
    /// 不写深度
    pub const NO_DEPTH_WRITE: u32 = 0x80;
}

/// 解 MTLS 载荷
pub fn parse(payload: &[u8]) -> Result<Vec<Material>> {
    let mut r = Reader::new(payload);
    let mut out = Vec::new();
    while r.remaining() > 0 {
        let start = r.pos();
        let size = r.u32()? as usize;
        if size < 16 || size - 4 > r.remaining() {
            return Err(FormatError::Invalid(format!(
                "MTLS 第 {} 个材质：size {size} 越界",
                out.len() + 1
            )));
        }
        let body = r.take(size - 4)?;
        out.push(one(body).map_err(|e| {
            FormatError::Invalid(format!(
                "MTLS 第 {} 个材质（@{start:#x}）：{e}",
                out.len() + 1
            ))
        })?);
    }
    Ok(out)
}

fn one(body: &[u8]) -> Result<Material> {
    let mut r = Reader::new(body);
    let priority_plane = r.u32()?;
    let flags = r.u32()?;
    let tag = r.fourcc()?;
    if &tag != b"LAYS" {
        return Err(FormatError::Invalid(format!(
            "期望层标记 LAYS，实际 {}",
            String::from_utf8_lossy(&tag)
        )));
    }
    let count = r.u32()? as usize;
    if count > MAX_LAYERS {
        return Err(FormatError::Invalid(format!("层数 {count} 超过上限")));
    }

    let mut layers = Vec::with_capacity(count);
    for i in 0..count {
        let size = r.u32()? as usize;
        if size < LAYER_HEAD_V800 || size - 4 > r.remaining() {
            return Err(FormatError::Invalid(format!(
                "第 {} 层 size {size} 越界",
                i + 1
            )));
        }
        let layer_body = r.take(size - 4)?;
        let mut lr = Reader::new(layer_body);
        let filter_mode = FilterMode::from_raw(lr.u32()?);
        let shading_flags = lr.u32()?;
        let texture_id = lr.i32()?;
        let texture_animation_id = lr.i32()?;
        let coord_id = lr.u32()?;
        let alpha = lr.f32()?;
        let (texture_track, alpha_track) = layer_tracks(layer_body);
        layers.push(Layer {
            filter_mode,
            shading_flags,
            texture_id,
            texture_animation_id,
            coord_id,
            alpha,
            texture_track,
            alpha_track,
        });
    }

    Ok(Material {
        priority_plane,
        flags,
        layers,
    })
}

/// 层尾部的可选轨道（`KMTF` 换贴图 / `KMTA` 层透明度）。
///
/// **为什么用「找 tag」而不是「按固定偏移读」**：v800 的层头是 28 字节、
/// 之后直接就是轨道；v900+ 在头与轨道之间还夹了 emissive/fresnel 等字段
/// （语料里层 size 从 28 到 100+ 都有）。宽度不确定的部分不猜——先找到
/// 四字符 tag，再从那里按轨道格式顺序解析。找不到就当"这层没有轨道"，
/// 这在语义上是正确降级（没有轨道 = 用静态值）。
fn layer_tracks(body: &[u8]) -> (Track<u32>, Track<f32>) {
    let mut texture = Track::default();
    let mut alpha = Track::default();
    let mut at = 0usize;
    while at + track::HEAD_LEN <= body.len() {
        let Some(off) = find_track_tag(&body[at..]) else {
            break;
        };
        let start = at + off;
        let mut r = Reader::new(&body[start..]);
        let Ok(head) = track::read_head(&mut r) else {
            break;
        };
        match &head.tag {
            b"KMTF" => match track::u32_track(&mut r, &head) {
                Ok(t) => texture = t,
                Err(_) => break,
            },
            b"KMTA" => match track::float(&mut r, &head) {
                Ok(t) => alpha = t,
                Err(_) => break,
            },
            _ => break,
        }
        at = start + r.pos();
    }
    (texture, alpha)
}

/// 在字节流里找下一个 `KMTF` / `KMTA`
fn find_track_tag(h: &[u8]) -> Option<usize> {
    h.windows(4).position(|w| w == b"KMTF" || w == b"KMTA")
}
