//! w3mpq —— 经典 MPQ v1 归档读取（WarCraft III）
//!
//! 纯 Rust 实现（ADR-0001）：哈希/块表解密、扇区读取、zlib + PKWARE DCL 解压、
//! `(listfile)` 解析。用途：读取 `.w3x/.w3m` 地图与 1.x 客户端资源包，为
//! w3formats/w3assets 提供统一的 [`VirtualFileSystem`] 抽象。
//!
//! ```no_run
//! let arc = w3mpq::Archive::open("testdata/DotA v6.83d.w3x").unwrap();
//! let names = arc.file_names();
//! println!("{} 个文件", names.len());
//! ```

pub mod adpcm;
pub mod archive;
pub mod crypt;
pub mod decompress;
pub mod error;
pub mod explode;
pub mod huffman;

pub use archive::{Archive, BlockEntry, HashEntryInfo};
pub use error::{MpqError, Result};

/// 常见 war3 地图段名（保护图常删 `(listfile)`，按此探测）
pub const WAR3_MAP_SEGMENTS: &[&str] = &[
    "(listfile)",
    "(attributes)",
    "(signature)",
    "war3map.j",
    // 保护图常把脚本挂在 Scripts\ 前缀名下（引擎的备用查找路径）
    "scripts\\war3map.j",
    "war3map.lua",
    "war3map.w3e",
    "war3map.w3i",
    "war3map.wpm",
    "war3map.doo",
    "war3mapUnits.doo",
    "war3map.w3r",
    "war3map.w3c",
    "war3map.w3u",
    "war3map.w3t",
    "war3map.w3b",
    "war3map.w3d",
    "war3map.w3a",
    "war3map.w3h",
    "war3map.w3q",
    "war3map.shd",
    "war3map.mmp",
    "war3map.wts",
    "war3map.wct",
    "war3map.wtg",
    "war3map.w3s",
    "war3mapMap.blp",
    "war3mapPreview.tga",
    "war3mapExtra.txt",
    "war3mapMisc.txt",
];

/// 统一的只读文件系统抽象（后续 w3formats/w3assets 依赖它而非具体 Archive，
/// 便于叠加“游戏 SLK + 地图覆盖”的多层查找）
pub trait VirtualFileSystem {
    fn read_file(&self, path: &str) -> Result<Vec<u8>>;
    fn file_exists(&self, path: &str) -> bool;
}

impl VirtualFileSystem for Archive {
    fn read_file(&self, path: &str) -> Result<Vec<u8>> {
        self.read(path)
    }
    fn file_exists(&self, path: &str) -> bool {
        self.find(path).is_some()
    }
}
