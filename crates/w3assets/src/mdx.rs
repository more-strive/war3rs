//! 模型文件（`MDLX`）——War3 的模型容器
//!
//! 结构：4 字节头（`MDLX`）+ 一串 chunk（`tag[4]` + `size u32` + payload），
//! chunk 之间**无对齐填充**。
//!
//! **版本号在 `VERS` chunk 的载荷里，不在头里**（真语料实证，2026-11-04）：
//! war3.mpq 的 Footman/HeroArchMage/Archer/Assassin 逐字节核对，偏移 4 起的
//! 四字节是 `VERS` 而不是 u32——即 `MDLX` 之后直接进 chunk 流，`VERS` 载荷
//! 才是 800/900/1000/1100。此前按"头里带版本"实现时，200 个真模型里 198 个
//! 解析失败（把 `VERS` 读成 1397900630），是语料把假设打掉的典型案例。
//!
//! 本模块在 R0 做**目录级走读**与定长记录：SEQS（动画序列）、TEXS（贴图表）、
//! GLBS（全局序列时长）、PIVT（轴心点数）；R1 接上 GEOS（网格）与 MTLS（材质层）。
//! 骨骼关键帧、粒子/飘带归 R2（见 `docs/ART3D.md` §4）。
//!
//! 容错口径（实测自真语料）：个别导出器在 `MDLX` 前塞 4 字节垃圾，引擎自己也
//! 容错，这里只容忍这一种前置偏移；chunk 目录走完后剩余的不足 8 字节尾巴
//! **记档不判死**（`trailing`），因为它不影响任何已解出的结构。

pub mod chunks;
pub mod geoset;
pub mod material;
pub mod sequences;
pub mod textures;

pub use chunks::{Chunk, Tag};
pub use geoset::Geoset;
pub use material::{FilterMode, Layer, Material};
pub use sequences::Sequence;
pub use textures::Texture;

use w3formats::{FormatError, Reader, Result};

/// chunk 头长度：tag[4] + size u32
const CHUNK_HEAD_LEN: usize = 8;
/// 轴心点记录长度（三个 f32）
const PIVOT_RECORD: usize = 12;

/// 解好的模型结构（R0 只覆盖目录层与定长记录）
#[derive(Debug, Clone, PartialEq)]
pub struct Mdx {
    /// `VERS` chunk 声明的版本（800/900/1000/1100…）；缺失记 0
    pub version: u32,
    /// `MDLX` 在字节流里的起点（0 或 4：个别导出器前置垃圾）
    pub header_offset: usize,
    /// chunk 目录，按出现顺序
    pub chunks: Vec<Chunk>,
    /// SEQS：动画序列（R0 只取名字/区间/旗标；骨骼轨道归 R2）
    pub sequences: Vec<Sequence>,
    /// TEXS：贴图表（路径 + 可替换 ID + 旗标）
    pub textures: Vec<Texture>,
    /// GLBS：全局序列时长（毫秒）
    pub global_sequences: Vec<u32>,
    /// PIVT：轴心点数（R1 求骨骼矩阵要用）
    pub pivot_count: usize,
    /// GEOS：网格（R1：静态出图；矩阵组归 R2 蒙皮）
    pub geosets: Vec<Geoset>,
    /// MTLS：材质与材质层
    pub materials: Vec<Material>,
    /// chunk 目录走完后剩下的字节数（正常 0；非 0 只记档）
    pub trailing: usize,
}

impl Mdx {
    /// 解析整份 MDX 字节流
    pub fn parse(data: &[u8]) -> Result<Self> {
        let header_offset = header_offset(data)?;
        let mut r = Reader::new(&data[header_offset..]);
        r.expect_magic(b"MDLX", "MDLX")?;

        let mut version = 0;
        let mut chunks = Vec::new();
        let mut sequences = Vec::new();
        let mut textures = Vec::new();
        let mut global_sequences = Vec::new();
        let mut pivot_count = 0;
        let mut geos_payload = None;
        let mut mtls_payload = None;

        while r.remaining() >= CHUNK_HEAD_LEN {
            let tag = Tag(r.fourcc()?);
            let size = r.u32()? as usize;
            let offset = header_offset + r.pos();
            let payload = r.take(size)?;
            match &tag.0 {
                b"VERS" => {
                    if payload.len() < 4 {
                        return Err(FormatError::Invalid(format!(
                            "VERS 载荷 {} 字节，不足一个 u32",
                            payload.len()
                        )));
                    }
                    version = Reader::new(payload).u32()?;
                }
                b"SEQS" => sequences = sequences::parse(payload)?,
                b"TEXS" => textures = textures::parse(payload)?,
                b"GLBS" => global_sequences = globals(payload)?,
                b"PIVT" => pivot_count = pivots(payload)?,
                // 这两块的解要等 VERS 定稿（版本决定载荷细节），先留指针
                b"GEOS" => geos_payload = Some(payload),
                b"MTLS" => mtls_payload = Some(payload),
                // 其余 chunk 只进目录：R1/R2 按需接管
                _ => {}
            }
            chunks.push(Chunk { tag, offset, size });
        }

        Ok(Self {
            version,
            header_offset,
            chunks,
            sequences,
            textures,
            global_sequences,
            pivot_count,
            geosets: match geos_payload {
                Some(p) => geoset::parse(p)?,
                None => Vec::new(),
            },
            materials: match mtls_payload {
                Some(p) => material::parse(p)?,
                None => Vec::new(),
            },
            trailing: r.remaining(),
        })
    }

    /// 按 tag 找第一个 chunk（测试与后续刀按需取载荷）
    pub fn chunk(&self, tag: &[u8; 4]) -> Option<&Chunk> {
        self.chunks.iter().find(|c| &c.tag.0 == tag)
    }

    /// 按名找动画序列（大小写不敏感，与引擎序列名口径一致）
    pub fn sequence(&self, name: &str) -> Option<&Sequence> {
        self.sequences
            .iter()
            .find(|s| s.name.eq_ignore_ascii_case(name))
    }

    /// 版本标签（只做展示，不参与解析分支）
    pub fn version_label(&self) -> &'static str {
        match self.version {
            0 => "未声明（无 VERS）",
            800 => "经典 8.x（RoC/TFT 主流）",
            900 => "TFT 9.x",
            1000 => "重制 10.x（SD）",
            1100 => "重制 11.x（HD）",
            _ => "未知版本",
        }
    }
}

/// 定位 `MDLX`：正常在 0；容忍个别导出器的 4 字节前置垃圾
fn header_offset(data: &[u8]) -> Result<usize> {
    const MAGIC: &[u8; 4] = b"MDLX";
    if data.starts_with(MAGIC) {
        return Ok(0);
    }
    if data.len() >= 8 && data[4..].starts_with(MAGIC) {
        return Ok(4);
    }
    Err(FormatError::BadMagic {
        expected: "MDLX",
        actual: data[..data.len().min(MAGIC.len())].to_vec(),
    })
}

/// GLBS：每 4 字节一个全局序列时长（毫秒）
fn globals(payload: &[u8]) -> Result<Vec<u32>> {
    if !payload.len().is_multiple_of(4) {
        return Err(FormatError::Invalid(format!(
            "GLBS 载荷 {} 字节不是 4 的整数倍",
            payload.len()
        )));
    }
    let mut r = Reader::new(payload);
    let mut out = Vec::with_capacity(payload.len() / 4);
    while r.remaining() > 0 {
        out.push(r.u32()?);
    }
    Ok(out)
}

/// PIVT：每 12 字节一个轴心点（坐标本身在 R1 才用）
fn pivots(payload: &[u8]) -> Result<usize> {
    if !payload.len().is_multiple_of(PIVOT_RECORD) {
        return Err(FormatError::Invalid(format!(
            "PIVT 载荷 {} 字节不是 {PIVOT_RECORD} 的整数倍",
            payload.len()
        )));
    }
    Ok(payload.len() / PIVOT_RECORD)
}

/// 定长字段里的空终止字符串（去尾 NUL 与尾随空白）
fn fixed_string(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end])
        .trim_end()
        .to_string()
}

#[cfg(test)]
mod tests;
