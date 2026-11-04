//! RIBB：飘带发射器（R5）——拖尾面片（圣骑士祝福、魔法光辉那条"带子"）。
//!
//! 记录布局与 PRE2 同款（双层 size），差异只在静态块与轨道集：
//!
//! ```text
//! [u32 外层 size][u32 节点部 size][name 80][oid][pid][flags]
//! [KGTR/KGRT/KGSC …节点部止][静态块 52 B][KR* 轨道 …外层止]
//! ```
//!
//! **静态块 52 B，不是 mdx-m3-viewer `getByteLength` 声称的 56**——按 56 实现
//! 会把首条 KR 轨道的 tag 淹进静态块，轨道区读到乱码（本刀探针实证：153 个
//! 带飘带的模型全数校验失败，改 52 后全量零异常）。viewer 自己的 `writeMdx`
//! 字段清单求和也是 52，56 是它长度函数的笔误——语料 + 字段清单双向钉死。
//!
//! 飘带引用的是**材质**（`material_id`）而非贴图槽，渲染侧复用材质层混合路径。

use super::node::{read_node_part, NodeBase};
use super::track::{self, Track};
use w3formats::{FormatError, Reader, Result};

/// 静态块宽度（字段序求和：3 f32 + color 12 + 1 f32 + 6 u32 + 1 f32）
pub const STATIC_LEN: usize = 52;
/// 单条飘带允许的最大段数（渲染侧采样上限）
pub const MAX_SEGMENTS: usize = 256;

/// 一条飘带发射器
#[derive(Debug, Clone, PartialEq)]
pub struct RibbonEmitter {
    pub base: NodeBase,
    /// 脊线上方/下方的面片高度（世界单位）
    pub height_above: f32,
    pub height_below: f32,
    pub alpha: f32,
    /// 静态染色（乘法调制，白 = 不改动）
    pub color: [f32; 3],
    /// 段寿命（秒）：一段飘带 = 挂点在 `life_span` 秒里走过的痕迹
    pub life_span: f32,
    /// MTLS 下标
    pub material_id: i32,
    pub emission_rate: u32,
    pub rows: u32,
    pub columns: u32,
    pub gravity: f32,
    /// 静态贴图槽（`KRTX` 换槽轨的初值；v1 渲染走材质层，此值仅记档）
    pub texture_slot: u32,
    // ---- 轨道 ----
    pub texture_slot_track: Track<u32>,
    pub height_above_track: Track<f32>,
    pub height_below_track: Track<f32>,
    pub alpha_track: Track<f32>,
    pub color_track: Track<[f32; 3]>,
    pub visibility: Track<f32>,
}

impl RibbonEmitter {
    /// `frame`（毫秒）处的上方高度（轨道只在自身时间范围内生效）
    pub fn height_above_at(&self, frame: f32) -> f32 {
        self.height_above_track
            .eval_in_range(frame)
            .unwrap_or(self.height_above)
    }

    pub fn height_below_at(&self, frame: f32) -> f32 {
        self.height_below_track
            .eval_in_range(frame)
            .unwrap_or(self.height_below)
    }

    pub fn alpha_at(&self, frame: f32) -> f32 {
        self.alpha_track.eval_in_range(frame).unwrap_or(self.alpha)
    }

    pub fn color_at(&self, frame: f32) -> [f32; 3] {
        self.color_track.eval_in_range(frame).unwrap_or(self.color)
    }

    /// 可见性（同 PRE2 的口径：夹端点）
    pub fn visible_at(&self, frame: f32) -> f32 {
        match self.visibility.keys.len() {
            0 => 1.0,
            _ => self.visibility.eval(frame).unwrap_or(1.0),
        }
    }
}

/// 解一块 `RIBB` 载荷
pub fn parse(payload: &[u8]) -> Result<Vec<RibbonEmitter>> {
    let mut r = Reader::new(payload);
    let mut out = Vec::new();
    while r.remaining() > 0 {
        let start = r.pos();
        let outer = r.u32()? as usize;
        if outer < 8 || outer - 4 > r.remaining() {
            return Err(FormatError::Invalid(format!(
                "RIBB 第 {} 条：外层 size {outer} 越界（剩余 {}）",
                out.len() + 1,
                r.remaining() + 4
            )));
        }
        let rec = r.take(outer - 4)?;
        out.push(one(rec).map_err(|e| {
            FormatError::Invalid(format!("RIBB 第 {} 条（@{start:#x}）：{e}", out.len() + 1))
        })?);
    }
    Ok(out)
}

fn one(rec: &[u8]) -> Result<RibbonEmitter> {
    let mut r = Reader::new(rec);
    let base = read_node_part(&mut r)?;
    if r.remaining() < STATIC_LEN {
        return Err(FormatError::Invalid(format!(
            "静态块剩 {} B（不足 {STATIC_LEN}）",
            r.remaining()
        )));
    }
    let mut s = Reader::new(r.take(STATIC_LEN)?);
    let height_above = s.f32()?;
    let height_below = s.f32()?;
    let alpha = s.f32()?;
    let color = s.f32x3()?;
    let life_span = s.f32()?;
    let texture_slot = s.u32()?;
    let emission_rate = s.u32()?;
    let rows = s.u32()?;
    let columns = s.u32()?;
    let material_id = s.i32()?;
    let gravity = s.f32()?;

    let mut e = RibbonEmitter {
        base,
        height_above,
        height_below,
        alpha,
        color,
        life_span,
        material_id,
        emission_rate,
        rows,
        columns,
        gravity,
        texture_slot,
        texture_slot_track: Track::default(),
        height_above_track: Track::default(),
        height_below_track: Track::default(),
        alpha_track: Track::default(),
        color_track: Track::default(),
        visibility: Track::default(),
    };
    while r.remaining() > 0 {
        if r.remaining() < track::HEAD_LEN {
            return Err(FormatError::Invalid(format!(
                "飘带 {} 轨道头只剩 {} B",
                e.base.name,
                r.remaining()
            )));
        }
        let head = track::read_head(&mut r)?;
        match &head.tag {
            b"KRHA" => e.height_above_track = track::float(&mut r, &head)?,
            b"KRHB" => e.height_below_track = track::float(&mut r, &head)?,
            b"KRAL" => e.alpha_track = track::float(&mut r, &head)?,
            b"KRCO" => e.color_track = track::vec3(&mut r, &head)?,
            b"KRVS" => e.visibility = track::float(&mut r, &head)?,
            b"KRTX" => e.texture_slot_track = track::u32_track(&mut r, &head)?,
            _ => return Err(track::unknown(&head, &format!("RIBB {}", e.base.name))),
        }
    }
    Ok(e)
}

#[cfg(test)]
mod tests;
