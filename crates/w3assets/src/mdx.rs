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
//! GLBS（全局序列时长）、PIVT（轴心点）；R1 接上 GEOS（网格）与 MTLS（材质层）；
//! R2 接上 BONE/HELP（节点层级与关键帧轨道，见 [`node`]）；
//! R5 接上 PRE2/RIBB/EVTS（粒子/飘带/事件对象，见 [`particle`]/[`ribbon`]/[`event`]）。
//!
//! 容错口径（实测自真语料）：个别导出器在 `MDLX` 前塞 4 字节垃圾，引擎自己也
//! 容错，这里只容忍这一种前置偏移；chunk 目录走完后剩余的不足 8 字节尾巴
//! **记档不判死**（`trailing`），因为它不影响任何已解出的结构。

pub mod chunks;
pub mod event;
pub mod geoset;
pub mod geoset_anim;
pub mod material;
pub mod node;
pub mod particle;
pub mod ribbon;
pub mod sequences;
pub mod texture_anim;
pub mod textures;
pub mod track;

pub use chunks::{Chunk, Tag};
pub use event::EventObject;
pub use geoset::Geoset;
pub use geoset_anim::GeosetAnim;
pub use material::{FilterMode, Layer, Material};
pub use node::{Node, NodeBase, NodeKind};
pub use particle::{ParticleBlend, ParticleEmitter};
pub use ribbon::RibbonEmitter;
pub use sequences::Sequence;
pub use texture_anim::TextureAnim;
pub use textures::Texture;
pub use track::Track;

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
    /// PIVT：轴心点坐标，下标与 [`Mdx::nodes`] 一一对应（同一个对象顺序）
    pub pivots: Vec<[f32; 3]>,
    /// BONE + HELP：节点层级与关键帧轨道（R2 蒙皮用）
    pub nodes: Vec<Node>,
    /// GEOS：网格（R1：静态出图；矩阵组归 R2 蒙皮）
    pub geosets: Vec<Geoset>,
    /// GEOA：网格动画（整体透明度 + 染色；R2.5 接上）
    pub geoset_anims: Vec<GeosetAnim>,
    /// MTLS：材质与材质层
    pub materials: Vec<Material>,
    /// TXAN：贴图动画（UV 平移/旋转/缩放；材质层 `texture_animation_id` 指进来）
    pub texture_anims: Vec<TextureAnim>,
    /// PRE2：粒子发射器（R5）
    pub particles: Vec<ParticleEmitter>,
    /// RIBB：飘带发射器（R5）
    pub ribbons: Vec<RibbonEmitter>,
    /// EVTS：事件对象（R5）——特效/音效的触发时刻表
    pub events: Vec<EventObject>,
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
        let mut pivots = Vec::new();
        let mut nodes: Vec<Node> = Vec::new();
        let mut geos_payload = None;
        let mut mtls_payload = None;
        let mut geoset_anims = Vec::new();
        let mut texture_anims = Vec::new();
        let mut particles = Vec::new();
        let mut ribbons = Vec::new();
        let mut events = Vec::new();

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
                b"PIVT" => pivots = parse_pivots(payload)?,
                // 节点按 chunk 出现顺序累积，下标即 PIVT 下标（蒙皮的矩阵索引
                // 用的就是这个序）。BONE 必须排在 HELP 之前解析——文件里本来如此。
                b"BONE" => nodes.extend(node::parse(payload, NodeKind::Bone)?),
                b"HELP" => nodes.extend(node::parse(payload, NodeKind::Helper)?),
                // 这两块的解要等 VERS 定稿（版本决定载荷细节），先留指针
                b"GEOS" => geos_payload = Some(payload),
                b"MTLS" => mtls_payload = Some(payload),
                // GEOA 与版本无关（结构在 800/900/1000 里一致），直接解
                b"GEOA" => geoset_anims = geoset_anim::parse(payload)?,
                // R5.6：贴图动画（条目自描述，无总数）
                b"TXAN" => texture_anims = texture_anim::parse(payload)?,
                // R5：特效三件（走读形态各异，见各自模块注释）
                b"PRE2" => particles = particle::parse(payload)?,
                b"RIBB" => ribbons = ribbon::parse(payload)?,
                b"EVTS" => events = event::parse(payload)?,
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
            pivots,
            nodes,
            geosets: match geos_payload {
                Some(p) => geoset::parse(p)?,
                None => Vec::new(),
            },
            geoset_anims,
            materials: match mtls_payload {
                Some(p) => material::parse(p)?,
                None => Vec::new(),
            },
            particles,
            ribbons,
            events,
            texture_anims,
            trailing: r.remaining(),
        })
    }

    /// 按 tag 找第一个 chunk（测试与后续刀按需取载荷）
    pub fn chunk(&self, tag: &[u8; 4]) -> Option<&Chunk> {
        self.chunks.iter().find(|c| &c.tag.0 == tag)
    }

    /// 某个 geoset 的网格动画。
    ///
    /// 按 `geosetId` 反查而不是按下标对齐：GEOA 的条目顺序**不保证**与 GEOS 一致
    /// （语料里既有对齐的也有乱序的），而 `geosetId` 是显式字段，没有歧义。
    pub fn geoset_anim(&self, geoset: usize) -> Option<&GeosetAnim> {
        self.geoset_anims
            .iter()
            .find(|a| a.geoset_id == geoset as i32)
    }

    /// 某个材质层引用的贴图动画（`Layer::texture_animation_id` 为负时没有）
    pub fn texture_anim(&self, id: i32) -> Option<&TextureAnim> {
        usize::try_from(id)
            .ok()
            .and_then(|i| self.texture_anims.get(i))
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

/// PIVT：每 12 字节一个轴心点。节点绕自己的轴心旋转——没有它，手臂会绕身体中心甩
fn parse_pivots(payload: &[u8]) -> Result<Vec<[f32; 3]>> {
    if !payload.len().is_multiple_of(PIVOT_RECORD) {
        return Err(FormatError::Invalid(format!(
            "PIVT 载荷 {} 字节不是 {PIVOT_RECORD} 的整数倍",
            payload.len()
        )));
    }
    let mut r = Reader::new(payload);
    let mut out = Vec::with_capacity(payload.len() / PIVOT_RECORD);
    while r.remaining() > 0 {
        out.push(r.f32x3()?);
    }
    Ok(out)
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
