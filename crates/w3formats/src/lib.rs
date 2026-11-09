//! w3formats —— War3 地图二进制格式族解析
//!
//! 只做「字节 → 结构化数据」，不依赖 MPQ（由调用方经 w3mpq 的
//! [`w3mpq::VirtualFileSystem`] 取出文件字节后传入），保持分层干净。
//!
//! 字段规格来源：w3x2lni（frontend_w3i.lua，字段序与版本分支的事实标准）、
//! wc3-file-formats 项目（w3e/wpm 规格表）。坐标约定：**行从地图下边（南）开始**，
//! 列从左边（西）开始；地块(tile)=128 世界单位，寻路格=32。
//! 例外：mmp 小地图坐标从**左上角**起（y 向南增长）。

pub mod blp;
pub mod doo;
pub mod fdf;
pub mod imp;
pub mod mmp;
pub mod reader;
pub mod shd;
pub mod slk;
pub mod tga;
pub mod w3e;
pub mod w3i;
pub mod w3o;
pub mod w3r;
pub mod wpm;
pub mod wts;

pub use reader::Reader;

#[derive(Debug, thiserror::Error)]
pub enum FormatError {
    #[error("数据不足：还需要 {0} 字节（剩余 {1}）")]
    UnexpectedEof(usize, usize),
    #[error("魔数不匹配：期望 {expected:?}，实际 {actual:?}")]
    BadMagic {
        expected: &'static str,
        actual: Vec<u8>,
    },
    #[error("不支持的版本：{0}（{1}）")]
    UnsupportedVersion(u32, &'static str),
    #[error("数值超界：{0}")]
    Invalid(String),
}

pub type Result<T> = std::result::Result<T, FormatError>;
