//! GEOA：网格动画（geoset animation）——控制某个网格的**整体不可见度与染色**。
//!
//! 结构（实测 3093 条，2048 个模型里的 804 个带这一块）：
//!
//! ```text
//! 每条：[u32 size][f32 alpha][u32 flags][r f32][g f32][b f32][i32 geosetId][tracks…]
//! ```
//!
//! - `size` **含自身**，最短 28 字节（= 4+4+4+12+4，即无轨道）
//! - `geosetId` 在 `size` **内**（与 BONE 的尾部字段相反）——实测 3093 条
//!   `geosetId` 全部落在 `0..geosets.len()` 内，按"不含自身"解释会整体错 4 字节
//! - 轨道只有两种：`KGAO`（alpha，单值）与 `KGAC`（颜色，三分量）
//!
//! **为什么必须有它**：Knight 的血渍贴花、召唤法阵、建筑被打掉后的残骸，
//! 都是"同一个 geoset 在序列的某一段才可见"。没有这一块，血渍会从第一帧
//! 就一直挂在马上。
//!
//! **`flags` 不解**：语料里只有 0/1/2/3 四个值，`0x2` 与"颜色字段非白"
//! 高度相关但不是充要（461 条非白 / 122 条白）。渲染侧不需要它——**白色就是
//! 恒等元**：颜色字段恒作为乘法调制，白 = 不改动，语义自动成立。

use super::track::{self, Track};
use w3formats::{FormatError, Reader, Result};

/// 条目头：size(4) + alpha(4) + flags(4) + color(12) + geosetId(4)
pub const HEAD_LEN: usize = 28;

/// 一条网格动画
#[derive(Debug, Clone, PartialEq)]
pub struct GeosetAnim {
    /// 不看动画时的整体不透明度（0 = 完全隐藏）
    pub alpha: f32,
    /// 原始旗标（语义未解，仅记档）
    pub flags: u32,
    /// 静态染色（白 = 不改动）
    pub color: [f32; 3],
    /// 作用到哪个 geoset（GEOS 顺序下标）
    pub geoset_id: i32,
    /// `KGAO`：alpha 轨
    pub alpha_track: Track<f32>,
    /// `KGAC`：颜色轨
    pub color_track: Track<[f32; 3]>,
}

impl GeosetAnim {
    /// `frame` 处的整体不透明度。
    ///
    /// 轨道只在自身时间范围内生效（见 [`Track::eval_in_range`]）：Knight 的
    /// alpha 轨覆盖 29700..176667ms（Death/Decay 段），在 Stand 里必须回到
    /// 静态值 1.0，否则整匹马第一帧就"消失"。
    pub fn alpha_at(&self, frame: f32) -> f32 {
        self.alpha_track.eval_in_range(frame).unwrap_or(self.alpha)
    }

    /// `frame` 处的染色（乘法调制，白 = 不改动）
    pub fn color_at(&self, frame: f32) -> [f32; 3] {
        self.color_track.eval_in_range(frame).unwrap_or(self.color)
    }
}

/// 解一块 `GEOA` 载荷
pub fn parse(payload: &[u8]) -> Result<Vec<GeosetAnim>> {
    let mut r = Reader::new(payload);
    let mut out = Vec::new();
    while r.remaining() > 0 {
        let start = r.pos();
        let size = r.u32()? as usize;
        if size < HEAD_LEN || size - 4 > r.remaining() {
            return Err(FormatError::Invalid(format!(
                "GEOA 第 {} 条：size {size} 越界（剩余 {}）",
                out.len() + 1,
                r.remaining() + 4
            )));
        }
        let body = r.take(size - 4)?;
        out.push(one(body).map_err(|e| {
            FormatError::Invalid(format!("GEOA 第 {} 条（@{start:#x}）：{e}", out.len() + 1))
        })?);
    }
    Ok(out)
}

fn one(body: &[u8]) -> Result<GeosetAnim> {
    let mut r = Reader::new(body);
    let alpha = r.f32()?;
    let flags = r.u32()?;
    let color = r.f32x3()?;
    let geoset_id = r.i32()?;

    let mut alpha_track = Track::default();
    let mut color_track = Track::default();
    while r.remaining() > 0 {
        if r.remaining() < track::HEAD_LEN {
            return Err(FormatError::Invalid(format!(
                "网格动画尾部只剩 {} 字节（不足轨道头 {}）",
                r.remaining(),
                track::HEAD_LEN
            )));
        }
        let head = track::read_head(&mut r)?;
        match &head.tag {
            b"KGAO" => alpha_track = track::float(&mut r, &head)?,
            b"KGAC" => color_track = track::vec3(&mut r, &head)?,
            _ => {
                // 未知轨道的值宽未知，无法跳过——点名报错好过整块错位
                return Err(track::unknown(&head, "GEOA"));
            }
        }
    }

    Ok(GeosetAnim {
        alpha,
        flags,
        color,
        geoset_id,
        alpha_track,
        color_track,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 手工拼一条 60 字节的 GEOA：alpha 1.0、flags 2、绿色、geoset 1、
    /// 一条两帧的 KGAO（433ms→0，900ms→1.0）
    fn sample() -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(&60u32.to_le_bytes());
        b.extend_from_slice(&1.0f32.to_le_bytes());
        b.extend_from_slice(&2u32.to_le_bytes());
        for c in [0.329_411_8f32, 1.0, 0.196_078_44] {
            b.extend_from_slice(&c.to_le_bytes());
        }
        b.extend_from_slice(&1i32.to_le_bytes());
        b.extend_from_slice(b"KGAO");
        b.extend_from_slice(&2u32.to_le_bytes());
        b.extend_from_slice(&1u32.to_le_bytes()); // 线性
        b.extend_from_slice(&(-1i32).to_le_bytes());
        b.extend_from_slice(&433u32.to_le_bytes());
        b.extend_from_slice(&0.0f32.to_le_bytes());
        b.extend_from_slice(&900u32.to_le_bytes());
        b.extend_from_slice(&1.0f32.to_le_bytes());
        b
    }

    #[test]
    fn parses_head_and_alpha_track() {
        let a = parse(&sample()).expect("应能解析");
        assert_eq!(a.len(), 1);
        let g = &a[0];
        assert_eq!(g.geoset_id, 1);
        assert_eq!(g.flags, 2);
        assert!((g.color[1] - 1.0).abs() < 1e-6);
        // 轨道范围（433..900）外必须回到静态值 1.0——这条就是"Stand 里血渍
        // 不该整块消失"的回归锁；范围内才按轨道插值
        assert_eq!(g.alpha_at(0.0), 1.0);
        assert!((g.alpha_at(666.5) - 0.5).abs() < 1e-3);
        assert_eq!(g.alpha_at(900.0), 1.0);
        assert_eq!(g.alpha_at(5000.0), 1.0);
    }

    #[test]
    fn static_entry_without_tracks() {
        let mut b = Vec::new();
        b.extend_from_slice(&28u32.to_le_bytes());
        b.extend_from_slice(&1.0f32.to_le_bytes());
        b.extend_from_slice(&0u32.to_le_bytes());
        for _ in 0..3 {
            b.extend_from_slice(&1.0f32.to_le_bytes());
        }
        b.extend_from_slice(&0i32.to_le_bytes());
        let a = parse(&b).expect("无轨条目也要能解");
        assert_eq!(a[0].alpha_at(123.0), 1.0);
        assert_eq!(a[0].color_at(123.0), [1.0, 1.0, 1.0]);
    }

    #[test]
    fn rejects_bad_size() {
        let mut b = 28u32.to_le_bytes().to_vec();
        b.extend_from_slice(&[0u8; 8]);
        // size 声称 28 但只剩 8 字节
        assert!(parse(&b).is_err());
    }
}
