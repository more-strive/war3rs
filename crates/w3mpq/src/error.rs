//! w3mpq 错误类型

#[derive(Debug, thiserror::Error)]
pub enum MpqError {
    #[error("不是有效的 MPQ 归档（未找到魔数）")]
    NotArchive,
    #[error("归档损坏：{0}")]
    Corrupt(String),
    #[error("文件未找到: {0}")]
    NotFound(String),
    #[error("不支持的 MPQ 格式版本: v{0}（本读取器仅支持经典 v1）")]
    UnsupportedVersion(u16),
    #[error("不支持的压缩算法 mask=0x{0:02X}（{1}），见 ADR-0001")]
    UnsupportedCompression(u8, &'static str),
    #[error("文件加密但按索引读取时无法推导密钥（需要文件名）")]
    NeedNameForKey,
    #[error("I/O 错误: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, MpqError>;
