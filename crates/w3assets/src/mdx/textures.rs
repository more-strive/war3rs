//! TEXS：贴图表（模型引用的贴图路径 + 可替换 ID）
//!
//! 每条记录定长 268 字节：`replaceableId u32` + `path[260]` + `flags u32`。
//!
//! `replaceableId` 是引擎的「运行时换图」开关：非 0 时路径通常是空串，
//! 由引擎按玩家队伍或地图环境填图（队伍色、队伍辉光、悬崖等）。R1 建材质时
//! 就按这个字段决定「取 MPQ 里的图」还是「用运行时常量」。
//!
//! 路径用 MPQ 分隔符（反斜杠），与归档内条目名同口径。

use super::fixed_string;
use w3formats::{FormatError, Reader, Result};

/// 记录长度
pub const RECORD_SIZE: usize = 268;
/// 路径字段宽度
const PATH_LEN: usize = 260;

#[derive(Debug, Clone, PartialEq)]
pub struct Texture {
    /// 可替换 ID（0 = 不替换，按 `path` 取图）
    pub replaceable_id: u32,
    /// 贴图路径（MPQ 内条目名）
    pub path: String,
    /// 旗标（包裹/过滤相关；原样透传）
    pub flags: u32,
}

impl Texture {
    /// 可替换 ID 的已知含义；未收录的返回 None（不是错误）
    ///
    /// 1 = 队伍色、2 = 队伍辉光、11 = 悬崖——这三条在经典资产里高频出现，
    /// 也是 R3 必须处理的（队伍色直接决定「这是谁的兵」）。
    pub fn replaceable_label(&self) -> Option<&'static str> {
        Some(match self.replaceable_id {
            0 => "不替换",
            1 => "队伍颜色",
            2 => "队伍辉光",
            11 => "悬崖",
            _ => return None,
        })
    }

    /// 是否需要在运行时换图
    pub fn is_replaceable(&self) -> bool {
        self.replaceable_id != 0
    }
}

pub fn parse(payload: &[u8]) -> Result<Vec<Texture>> {
    if !payload.len().is_multiple_of(RECORD_SIZE) {
        return Err(FormatError::Invalid(format!(
            "TEXS 载荷 {} 字节不是记录长 {RECORD_SIZE} 的整数倍",
            payload.len()
        )));
    }
    let mut r = Reader::new(payload);
    let mut out = Vec::with_capacity(payload.len() / RECORD_SIZE);
    while r.remaining() > 0 {
        let replaceable_id = r.u32()?;
        let path = fixed_string(r.take(PATH_LEN)?);
        let flags = r.u32()?;
        out.push(Texture {
            replaceable_id,
            path,
            flags,
        });
    }
    Ok(out)
}
