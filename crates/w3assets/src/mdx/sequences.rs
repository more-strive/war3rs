//! SEQS：动画序列表（站/走/攻击/死亡…）
//!
//! 每条记录定长 132 字节：`name[80]` + `interval u32×2` + `moveSpeed f32` +
//! `flags u32` + `rarity f32` + `syncPoint u32` + `extent(min3,max3,radius)`。
//!
//! R0 只取**名字 / 区间 / 旗标**——它们是「这个模型有哪些动作」的答案，
//! 也是 R2 骨骼关键帧的时间轴。区间单位是毫秒（引擎全局时间 0 起）。
//!
//! `flags` 只透传不解码：社区对位含义（循环/非循环/稀有）说法不一，
//! 等 R2 拿真语料对拍原版行为再定，不在 R0 猜。

use super::fixed_string;
use w3formats::{FormatError, Reader, Result};

/// 记录长度
pub const RECORD_SIZE: usize = 132;
/// 名字字段宽度
const NAME_LEN: usize = 80;

#[derive(Debug, Clone, PartialEq)]
pub struct Sequence {
    /// 序列名（`Stand` / `Walk` / `Attack` / `Death` …）
    pub name: String,
    /// 起始时间（毫秒）
    pub start: u32,
    /// 结束时间（毫秒）
    pub end: u32,
    /// 播放该序列时的位移速度（平移类动画用）
    pub move_speed: f32,
    /// 旗标（循环/稀有等；原样透传）
    pub flags: u32,
    /// 稀有度（随机附件的触发权重）
    pub rarity: f32,
    /// 同步点（多个序列对齐播放的时刻）
    pub sync_point: u32,
    /// 包围盒
    pub extent: Extent,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Extent {
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub radius: f32,
}

impl Sequence {
    /// 时长（毫秒）；区间倒挂的畸形数据按 0 处理而不是 panic
    pub fn duration_ms(&self) -> u32 {
        self.end.saturating_sub(self.start)
    }
}

pub fn parse(payload: &[u8]) -> Result<Vec<Sequence>> {
    if !payload.len().is_multiple_of(RECORD_SIZE) {
        return Err(FormatError::Invalid(format!(
            "SEQS 载荷 {} 字节不是记录长 {RECORD_SIZE} 的整数倍",
            payload.len()
        )));
    }
    let mut r = Reader::new(payload);
    let mut out = Vec::with_capacity(payload.len() / RECORD_SIZE);
    while r.remaining() > 0 {
        let name = fixed_string(r.take(NAME_LEN)?);
        let start = r.u32()?;
        let end = r.u32()?;
        let move_speed = r.f32()?;
        let flags = r.u32()?;
        let rarity = r.f32()?;
        let sync_point = r.u32()?;
        let min = [r.f32()?, r.f32()?, r.f32()?];
        let max = [r.f32()?, r.f32()?, r.f32()?];
        let radius = r.f32()?;
        out.push(Sequence {
            name,
            start,
            end,
            move_speed,
            flags,
            rarity,
            sync_point,
            extent: Extent { min, max, radius },
        });
    }
    Ok(out)
}
