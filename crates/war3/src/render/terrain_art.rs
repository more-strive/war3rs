//! tileset → 地块纹理装配（原版 `TerrainArt\Terrain.slk` 解析 + BLP 解码面）。
//!
//! 证据与边界：
//! - **E-0212 刀15**：w3e tileset id 表（`W3eTerrain::tileset_ids`）与
//!   `W3eTileV11::ground14()`（rec[0] 低 14 位）是字段级闭合证据；引擎把
//!   ground 下标接到纹理文件的消费体在档只到「装载路径入参」粒度
//!   （`FUN_6f72f640`/`FUN_6f713e40`），本层不把该连接冒充为原版公式。
//! - **E-0229/SLK 文本翼**：`slk::parse` 解析原版 `Terrain.slk`；列
//!   `tileID`/`dir`/`file` 与行值逐字节取自安装语料（War3Patch.mpq），
//!   拼接为 `dir\file.blp` 是表字段的原样组合，不经截图或颜色推断。
//! - **E-0045/E-0046/E-0051/E-0112/E-0135**：BLP 解码 → `rgba8_payload`
//!   → `Rgba8Unorm` 上传载荷沿既有上传面。
//! - **E-0235 刀4**：四通道 CMYK32 JPEG 的 IJL RGBA 出口已定谳；当前解码器
//!   按 Adobe 反相整数式转为 BGRA、alpha 恒 `0xFF`，再沿 E-0112 重排为 RGBA。
//!   逐位公式仍保留 ±1 LSB 未决（E-0235 未决⑤），不冒充 ijl15 逐位一致；
//!   若有未归类四通道像素抵达上传面，仍结构化拒绝，不静默白垫。
//! - **E-0130**：`Terrain.slk`/地形 BLP 的 MPQ 胜出档与 SHA-256 在生效
//!   清单在案；本层只读消费，不复制原版资产。
//!
//! 工程绑定（显式声明，不冒充原版）：w3e `tileset_ids` 的**表序**作为
//! `ground14` 的下标空间；表外/缺行/缺档/坏档/不可上传形态逐槽产生结构化
//! 错误，不跳过、不白垫、不重排槽位。

use std::collections::BTreeMap;
use std::io;

use crate::blp::{BlpError, Header, MIP_SLOTS};
use crate::render::terrain::TerrainRenderData;
use crate::render::texture::{mip_level_cap, rgba8_payload, UploadError};
use crate::slk::{parse_slk, SlkError};

/// 原版地形表档内路径（E-0130 生效清单：War3Patch.mpq 胜出）。
pub const TERRAIN_SLK_PATH: &str = "TerrainArt\\Terrain.slk";

/// 地形表列名（原版 `Terrain.slk` 表头逐字节读取）。
const COL_TILE_ID: &str = "tileID";
const COL_DIR: &str = "dir";
const COL_FILE: &str = "file";

/// 单个 tileID 的原版资源表行。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TileArt {
    /// `tileID` 列值（4 字符 id，如 `Ldrt`）。
    pub tile_id: String,
    /// `dir` 列值（原样路径前缀，如 `TerrainArt\LordaeronSummer`）。
    pub dir: String,
    /// `file` 列值（无扩展名基名，如 `Lords_Dirt`）。
    pub file: String,
    /// `dir\file.blp`（逐字段拼装，原样大小写）。
    pub blp_path: String,
}

/// 地形表解析错误（每变体锚定原版表字段缺口）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TerrainArtError {
    /// SLK 文本状态机拒绝（引擎错误码映射见 [`SlkError`]）。
    Slk(SlkError),
    /// 必需列缺失（表头字节与预期不符）。
    MissingColumn(&'static str),
    /// tileset id 在表中无行。
    MissingTile { tile_id: String },
    /// 行内必需单元格为空。
    MissingField {
        tile_id: String,
        field: &'static str,
    },
}

impl std::fmt::Display for TerrainArtError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Slk(e) => write!(f, "Terrain.slk 解析失败：{e}"),
            Self::MissingColumn(c) => write!(f, "Terrain.slk 缺列：{c}"),
            Self::MissingTile { tile_id } => write!(f, "Terrain.slk 缺 tileID 行：{tile_id}"),
            Self::MissingField { tile_id, field } => {
                write!(f, "Terrain.slk 行 {tile_id} 缺字段：{field}")
            }
        }
    }
}

impl std::error::Error for TerrainArtError {}

/// `TerrainArt\Terrain.slk` 解析产物（tileID → 资源行）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerrainArtTable {
    rows: BTreeMap<String, TileArt>,
}

impl TerrainArtTable {
    /// 解析原版 SLK 字节；缺列/缺格结构化拒绝，不静默跳过。
    pub fn parse(bytes: &[u8]) -> Result<Self, TerrainArtError> {
        let doc = parse_slk(bytes).map_err(TerrainArtError::Slk)?;
        let (_, max_col) = doc.extent();
        let mut col_tile = None;
        let mut col_dir = None;
        let mut col_file = None;
        for c in 0..=max_col {
            let Some(name) = doc.column_name(c) else {
                continue;
            };
            match name {
                b if b == COL_TILE_ID.as_bytes() => col_tile = Some(c),
                b if b == COL_DIR.as_bytes() => col_dir = Some(c),
                b if b == COL_FILE.as_bytes() => col_file = Some(c),
                _ => {}
            }
        }
        let (tile_col, dir_col, file_col) = match (col_tile, col_dir, col_file) {
            (Some(t), Some(d), Some(f)) => (t, d, f),
            (None, _, _) => return Err(TerrainArtError::MissingColumn(COL_TILE_ID)),
            (_, None, _) => return Err(TerrainArtError::MissingColumn(COL_DIR)),
            (_, _, None) => return Err(TerrainArtError::MissingColumn(COL_FILE)),
        };
        let (max_row, _) = doc.extent();
        let mut rows = BTreeMap::new();
        for r in 1..=max_row {
            let Some(tile) = doc.cell(tile_col, r) else {
                continue;
            };
            let tile_id = String::from_utf8_lossy(tile.value).into_owned();
            if tile_id.is_empty() {
                continue;
            }
            let dir = doc
                .cell(dir_col, r)
                .map(|c| String::from_utf8_lossy(c.value).into_owned())
                .filter(|s| !s.is_empty())
                .ok_or(TerrainArtError::MissingField {
                    tile_id: tile_id.clone(),
                    field: COL_DIR,
                })?;
            let file = doc
                .cell(file_col, r)
                .map(|c| String::from_utf8_lossy(c.value).into_owned())
                .filter(|s| !s.is_empty())
                .ok_or(TerrainArtError::MissingField {
                    tile_id: tile_id.clone(),
                    field: COL_FILE,
                })?;
            let blp_path = format!("{dir}\\{file}.blp");
            rows.insert(
                tile_id.clone(),
                TileArt {
                    tile_id,
                    dir,
                    file,
                    blp_path,
                },
            );
        }
        Ok(Self { rows })
    }

    /// 按 w3e tileset id（4B）取资源行。
    pub fn get(&self, id: &[u8; 4]) -> Result<&TileArt, TerrainArtError> {
        let tile_id = String::from_utf8_lossy(id).into_owned();
        self.rows
            .get(&tile_id)
            .ok_or(TerrainArtError::MissingTile { tile_id })
    }

    /// 表行数（语料/测试审计面）。
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// 空表判别（防御面；原版表非空）。
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

/// 单级 mip 的原始解码产物（`level >= 1`；mip0 保留在 [`TerrainTexturePayload`]
/// 的 `width/height/rgba` 三字段以兼容既有消费方）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerrainMipLevel {
    /// mip 级号（自 1 连续）。
    pub level: u32,
    /// 该级实际解码宽（`blp::Header::mip_dims` 式 `max(1, w >> level)`）。
    pub width: u32,
    /// 该级实际解码高。
    pub height: u32,
    /// `Rgba8Unorm` 直传字节（4 B/px）。
    pub rgba: Vec<u8>,
}

/// 单级 mip 的结构化问题（不静默回退到 mip0）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TerrainMipIssue {
    /// mip 表槽缺失或段长 0（原版分发闸拒绝的缺段面）。
    MissingMip { level: u32, gate: u32 },
    /// 分发闸拒绝（`gate==0` 且 `mip!=0`，或超出 16 槽表）。
    GateRejected { level: u32, gate: u32 },
    /// 解码尺寸与 `max(1, 头尺寸 >> level)` 契约冲突（`BlpError::DimMismatch`）。
    DimConflict {
        level: u32,
        expect: (u32, u32),
        got: (u32, u32),
    },
    /// 该级 BLP 解码错误（原文保留）。
    Decode { level: u32, reason: String },
    /// 该级像素无法转成上传 RGBA8（E-0135 拒绝面）。
    Upload { level: u32, reason: String },
    /// 像素实际尺寸与头契约不符。
    SizeMismatch {
        level: u32,
        expect: (u32, u32),
        got: (u32, u32),
        bytes: usize,
    },
}

impl std::fmt::Display for TerrainMipIssue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingMip { level, gate } => {
                write!(f, "mip {level} 缺段（gate={gate}）")
            }
            Self::GateRejected { level, gate } => {
                write!(f, "mip {level} 被分发闸拒绝（gate={gate}）")
            }
            Self::DimConflict { level, expect, got } => {
                write!(f, "mip {level} 尺寸冲突：头契约 {expect:?}≠解码 {got:?}")
            }
            Self::Decode { level, reason } => write!(f, "mip {level} 解码失败：{reason}"),
            Self::Upload { level, reason } => write!(f, "mip {level} 上传面拒绝：{reason}"),
            Self::SizeMismatch {
                level,
                expect,
                got,
                bytes,
            } => write!(
                f,
                "mip {level} 实际尺寸 {got:?} 与头契约 {expect:?} 不符（{bytes} B）"
            ),
        }
    }
}

/// 单槽纹理错误（结构化，不静默回退）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TerrainTextureError {
    /// 地形表读取失败（路径 + 引擎/IO 原因原文）。
    TableRead { path: String, reason: String },
    /// 地形表解析失败。
    Table(TerrainArtError),
    /// 表有行但资源不在任何内容源（路径保留）。
    ResourceMissing { path: String, reason: String },
    /// BLP 头/格式解析失败（`Header::parse` 或 mip0 前的整体拒绝）。
    Blp(BlpError),
    /// 多 mip 链不完整或有级级问题（结构化逐级清单；不回退 mip0）。
    MipChain(Vec<TerrainMipIssue>),
    /// 解码成功但像素形态未证/尺寸不自洽，不能上传（E-0135 上传面）。
    Upload(UploadError),
}

impl std::fmt::Display for TerrainTextureError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TableRead { path, reason } => {
                write!(f, "地形表读取失败 {path}：{reason}")
            }
            Self::Table(e) => write!(f, "{e}"),
            Self::ResourceMissing { path, reason } => {
                write!(f, "地形资源缺失 {path}：{reason}")
            }
            Self::Blp(e) => write!(f, "BLP 格式/解码失败：{e}"),
            Self::MipChain(issues) => {
                write!(f, "地形多 mip 链不完整（{} 项）：", issues.len())?;
                for (i, issue) in issues.iter().enumerate() {
                    if i > 0 {
                        write!(f, "；")?;
                    }
                    write!(f, "{issue}")?;
                }
                Ok(())
            }
            Self::Upload(e) => write!(f, "纹理上传面拒绝：{e:?}"),
        }
    }
}

impl std::error::Error for TerrainTextureError {}

/// 可上传的地形纹理载荷（槽序=w3e tileset id 表序）。
///
/// `width/height/rgba` 恒为 mip0（既有消费方兼容面）；`mips` 为原始解码的
/// 后续各级（`level>=1`，按级号升序）；`declared_mip_count` 为 BLP 头
/// 与 `mip_level_cap` 推导的应得级数；`mip_issues` 非空即链不完整。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerrainTexturePayload {
    /// 对应 w3e tileset id 表下标。
    pub slot: usize,
    /// tileID（原样）。
    pub tile_id: String,
    /// 资源档内路径（原样）。
    pub blp_path: String,
    /// 解码后 mip0 宽高。
    pub width: u32,
    /// 解码后 mip0 高。
    pub height: u32,
    /// `Rgba8Unorm` 直传字节（4 B/px）。
    pub rgba: Vec<u8>,
    /// 原始解码的后续 mip 级（level>=1；不含从 mip0 缩放生成的替代品）。
    pub mips: Vec<TerrainMipLevel>,
    /// BLP 头 + `mip_level_cap` 推导的应得级数（`gate!=0` → cap，否则 1）。
    pub declared_mip_count: u32,
    /// mip 链结构化问题（空=完整）。
    pub mip_issues: Vec<TerrainMipIssue>,
}

impl TerrainTexturePayload {
    /// 实际解码到的总级数（含 mip0）。
    pub fn mip_count(&self) -> u32 {
        1 + self.mips.len() as u32
    }

    /// 供上传/校验使用的 `(level, 数据)` 视图片段（不含拷贝）。
    pub fn mip_slices(&self) -> Vec<(u32, &[u8])> {
        let mut out = Vec::with_capacity(1 + self.mips.len());
        out.push((0, self.rgba.as_slice()));
        out.extend(self.mips.iter().map(|m| (m.level, m.rgba.as_slice())));
        out
    }

    /// 每级 `(level, width, height)`（含 mip0）。
    pub fn mip_dims(&self) -> Vec<(u32, u32, u32)> {
        let mut out = Vec::with_capacity(1 + self.mips.len());
        out.push((0, self.width, self.height));
        out.extend(self.mips.iter().map(|m| (m.level, m.width, m.height)));
        out
    }

    /// 构造只有 mip0 的合成载荷（测试/调用方显式供给；非真档）。
    pub fn single_mip(
        slot: usize,
        tile_id: impl Into<String>,
        blp_path: impl Into<String>,
        width: u32,
        height: u32,
        rgba: Vec<u8>,
    ) -> Self {
        Self {
            slot,
            tile_id: tile_id.into(),
            blp_path: blp_path.into(),
            width,
            height,
            rgba,
            mips: Vec::new(),
            declared_mip_count: 1,
            mip_issues: Vec::new(),
        }
    }
}

/// 按 BLP 头判定应解级数（E-0046：`file@0x18!=0` 走 `FUN_6f7bea60` = `1+floor(log2(max))`；
/// `gate==0` 仅 mip0，E-0051 勘误③）。
pub fn declared_mip_count(header: &Header) -> u32 {
    if header.mip_gate != 0 {
        mip_level_cap(header.width, header.height)
    } else {
        1
    }
}

/// 逐级解码 BLP 原始 mip 链（mip0 + 后续级）。每级均经
/// [`crate::assetflow::decode_blp_bytes`] 解码，不从 mip0 缩放生成。
///
/// 返回 `(mip0 宽, mip0 高, mip0 rgba, 后续级, 应得级数, 问题清单)`；任何后续级
/// 的问题都进入问题清单，由调用方转成 [`TerrainTextureError::MipChain`]，
/// 不静默回退到单级 mip0。
pub fn decode_blp_mip_chain(
    data: &[u8],
) -> Result<
    (
        u32,
        u32,
        Vec<u8>,
        Vec<TerrainMipLevel>,
        u32,
        Vec<TerrainMipIssue>,
    ),
    BlpError,
> {
    let header = Header::parse(data)?;
    let expected_levels = declared_mip_count(&header);
    let mut issues = Vec::new();
    // mip0：整体解码失败使本槽错误（不是“MipChain”清单，保持既有 Blp 面）。
    let surface0 = crate::assetflow::decode_blp_bytes(data, 0)?;
    let rgba0 = match rgba8_payload(&surface0.pixels, 0) {
        Ok(rgba) => rgba,
        Err(_) => {
            // mip0 无法转成 RGBA8：记入 issues 并返回空字节；调用方见 issues 非空
            // 即落 `TerrainTextureError::MipChain`，不产出载荷。
            issues.push(TerrainMipIssue::Upload {
                level: 0,
                reason: "mip0 像素无法转成 RGBA8".to_string(),
            });
            Vec::new()
        }
    };
    let expect0 = header.mip_dims(0);
    if issues.is_empty()
        && ((surface0.width, surface0.height) != expect0
            || rgba0.len() != expect0.0 as usize * expect0.1 as usize * 4)
    {
        issues.push(TerrainMipIssue::SizeMismatch {
            level: 0,
            expect: expect0,
            got: (surface0.width, surface0.height),
            bytes: rgba0.len(),
        });
    }
    let mut mips = Vec::new();
    for level in 1..expected_levels {
        if level as usize >= MIP_SLOTS {
            issues.push(TerrainMipIssue::GateRejected {
                level,
                gate: header.mip_gate,
            });
            continue;
        }
        let (expect_w, expect_h) = header.mip_dims(level);
        let off = header.mip_offsets[level as usize];
        let len = header.mip_lengths[level as usize];
        if off == 0 || len == 0 || off as usize + len as usize > data.len() {
            // mip 表槽缺失或段越出文件缓冲：原版分发闸 0 段/越界拒绝面。
            issues.push(TerrainMipIssue::MissingMip {
                level,
                gate: header.mip_gate,
            });
            continue;
        }
        match crate::assetflow::decode_blp_bytes(data, level) {
            Ok(surface) => {
                let got = (surface.width, surface.height);
                let expect = (expect_w, expect_h);
                match rgba8_payload(&surface.pixels, level) {
                    Ok(rgba) => {
                        let need = expect.0 as usize * expect.1 as usize * 4;
                        if got != expect || rgba.len() != need {
                            issues.push(TerrainMipIssue::SizeMismatch {
                                level,
                                expect,
                                got,
                                bytes: rgba.len(),
                            });
                        } else {
                            mips.push(TerrainMipLevel {
                                level,
                                width: surface.width,
                                height: surface.height,
                                rgba,
                            });
                        }
                    }
                    Err(e) => issues.push(TerrainMipIssue::Upload {
                        level,
                        reason: format!("{e:?}"),
                    }),
                }
            }
            Err(BlpError::MipRejected { mip, gate }) => {
                if off == 0 || len == 0 {
                    issues.push(TerrainMipIssue::MissingMip { level: mip, gate });
                } else {
                    issues.push(TerrainMipIssue::GateRejected { level: mip, gate });
                }
            }
            Err(BlpError::DimMismatch { mip, expect, got }) => {
                issues.push(TerrainMipIssue::DimConflict {
                    level: mip,
                    expect,
                    got,
                });
            }
            Err(e) => issues.push(TerrainMipIssue::Decode {
                level,
                reason: e.to_string(),
            }),
        }
    }
    Ok((
        surface0.width,
        surface0.height,
        rgba0,
        mips,
        expected_levels,
        issues,
    ))
}

/// 单槽装配结果（成功或结构化错误，槽位严格保留）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerrainTextureSlot {
    /// w3e tileset id 表下标（与 `ground14` 下标空间同形，工程绑定）。
    pub slot: usize,
    /// 表 id 原文（转写失败时保留有损文本）。
    pub tile_id: String,
    /// 解析到的档内路径（缺行时为 `None`）。
    pub blp_path: Option<String>,
    /// 该槽状态；错误是值，不跳过槽。
    pub result: Result<TerrainTexturePayload, TerrainTextureError>,
}

/// 真档地形纹理装配产物（双跑可逐槽逐字节对拍）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerrainTextureAssembly {
    /// 与 w3e `tileset_ids` 等长、等序。
    pub slots: Vec<TerrainTextureSlot>,
}

impl TerrainTextureAssembly {
    /// 从 w3e tileset id 表 + 资源读取闭包装配；每槽独立记录错误。
    ///
    /// `read` 路径先后由调用方按原版覆盖序注入（如 `AssetFlow::read_asset`），
    /// 本层不重实现 MPQ 链。地形表只读一次；表失败时所有槽记同一
    /// [`TerrainTextureError::TableRead`]，保持槽序与 id 可审计。
    pub fn from_reader(
        terrain: &TerrainRenderData,
        read: &mut impl FnMut(&str) -> io::Result<Vec<u8>>,
    ) -> Self {
        Self::from_ids(&terrain.tileset_ids, read)
    }

    /// 从 tile 表 fourCC 序装配（`from_reader` 的表参数形——FUN_6f741980 重建
    /// 的 find-or-insert 可使引擎 ctx+0xf4 表增长，纹理按增长后表解析）。
    pub fn from_ids(
        tile_table: &[[u8; 4]],
        read: &mut impl FnMut(&str) -> io::Result<Vec<u8>>,
    ) -> Self {
        let table_bytes = read(TERRAIN_SLK_PATH);
        let table = table_bytes
            .as_ref()
            .map_err(|e| TerrainTextureError::TableRead {
                path: TERRAIN_SLK_PATH.to_string(),
                reason: e.to_string(),
            })
            .and_then(|bytes| TerrainArtTable::parse(bytes).map_err(TerrainTextureError::Table));
        let mut slots = Vec::with_capacity(tile_table.len());
        for (slot, id) in tile_table.iter().enumerate() {
            let tile_id = String::from_utf8_lossy(id).into_owned();
            let result = match &table {
                Err(e) => Err(e.clone()),
                Ok(t) => match t.get(id) {
                    Err(e) => Err(TerrainTextureError::Table(e)),
                    Ok(art) => match read(&art.blp_path) {
                        Err(e) => Err(TerrainTextureError::ResourceMissing {
                            path: art.blp_path.clone(),
                            reason: e.to_string(),
                        }),
                        Ok(bytes) => {
                            // 逐级解码原始 mip（不从 mip0 缩放）；头/级问题进结构清单。
                            match decode_blp_mip_chain(&bytes) {
                                Err(e) => Err(TerrainTextureError::Blp(e)),
                                Ok((width, height, rgba0, mips, declared, issues)) => {
                                    if !issues.is_empty() {
                                        Err(TerrainTextureError::MipChain(issues))
                                    } else {
                                        Ok(TerrainTexturePayload {
                                            slot,
                                            tile_id: tile_id.clone(),
                                            blp_path: art.blp_path.clone(),
                                            width,
                                            height,
                                            rgba: rgba0,
                                            mips,
                                            declared_mip_count: declared,
                                            mip_issues: Vec::new(),
                                        })
                                    }
                                }
                            }
                        }
                    },
                },
            };
            let blp_path = match &result {
                Ok(p) => Some(p.blp_path.clone()),
                Err(TerrainTextureError::ResourceMissing { path, .. }) => Some(path.clone()),
                _ => table
                    .as_ref()
                    .ok()
                    .and_then(|t| t.get(id).ok())
                    .map(|a| a.blp_path.clone()),
            };
            slots.push(TerrainTextureSlot {
                slot,
                tile_id,
                blp_path,
                result,
            });
        }
        Self { slots }
    }

    /// 仅保留可上传载荷（错误槽不产出载荷——不静默白垫）。
    pub fn uploadable(&self) -> Vec<TerrainTexturePayload> {
        self.slots
            .iter()
            .filter_map(|s| s.result.clone().ok())
            .collect()
    }

    /// 结构化错误列表（槽号 + 错误）；无错误=空。
    pub fn errors(&self) -> Vec<(usize, TerrainTextureError)> {
        self.slots
            .iter()
            .filter_map(|s| match &s.result {
                Err(e) => Some((s.slot, e.clone())),
                Ok(_) => None,
            })
            .collect()
    }

    /// 全部槽可上传（无缺失/格式/上传错误）。
    pub fn is_complete(&self) -> bool {
        self.slots.iter().all(|s| s.result.is_ok())
    }

    /// 由外部载荷直接构造（测试/调用方显式供给；槽号按序）。
    pub fn from_payloads(payloads: Vec<TerrainTexturePayload>) -> Self {
        let slots = payloads
            .into_iter()
            .map(|p| TerrainTextureSlot {
                slot: p.slot,
                tile_id: p.tile_id.clone(),
                blp_path: Some(p.blp_path.clone()),
                result: Ok(p),
            })
            .collect();
        Self { slots }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mapload::W3eTileV11;

    fn minimal_slk() -> Vec<u8> {
        b"ID;PWXL;N;E\r\nB;X4;Y2;D0\r\nC;X1;Y1;K\"tileID\"\r\nC;X2;K\"dir\"\r\nC;X3;K\"file\"\r\nC;X1;Y2;K\"Ldrt\"\r\nC;X2;K\"TerrainArt\\LordaeronSummer\"\r\nC;X3;K\"Lords_Dirt\"\r\nE\r\n".to_vec()
    }

    fn terrain_with_ids(ids: &[[u8; 4]]) -> TerrainRenderData {
        TerrainRenderData {
            version: 11,
            width: 1,
            height: 1,
            tileset_letter: b'L',
            tileset_flag: 0,
            tileset_ids: ids.to_vec(),
            ref_ids: Vec::new(),
            tail10: Some((0, 0)),
            tiles: vec![W3eTileV11 {
                short_a: 0,
                short_b: 0,
                flag_byte: 0,
                byte9: 0,
                byte10: 0,
            }],
            tiles_offset: 69,
            source_len: 76,
            source_consumed: 76,
        }
    }

    #[test]
    fn slk_fields_resolve_to_blp_path() {
        let table = TerrainArtTable::parse(&minimal_slk()).unwrap();
        assert_eq!(table.len(), 1);
        let art = table.get(b"Ldrt").unwrap();
        assert_eq!(art.dir, "TerrainArt\\LordaeronSummer");
        assert_eq!(art.file, "Lords_Dirt");
        assert_eq!(art.blp_path, "TerrainArt\\LordaeronSummer\\Lords_Dirt.blp");
        assert!(matches!(
            table.get(b"Zzzz"),
            Err(TerrainArtError::MissingTile { .. })
        ));
    }

    #[test]
    fn assembly_keeps_missing_table_and_missing_row_errors() {
        let terrain = terrain_with_ids(&[*b"Ldrt", *b"Zzzz"]);
        let mut missing =
            |name: &str| -> io::Result<Vec<u8>> { Err(io::Error::other(format!("miss {name}"))) };
        let asm = TerrainTextureAssembly::from_reader(&terrain, &mut missing);
        assert_eq!(asm.slots.len(), 2);
        assert!(asm
            .slots
            .iter()
            .all(|s| matches!(s.result, Err(TerrainTextureError::TableRead { .. }))));

        let slk = minimal_slk();
        let mut read = |name: &str| -> io::Result<Vec<u8>> {
            if name == TERRAIN_SLK_PATH {
                Ok(slk.clone())
            } else {
                Err(io::Error::other("resource miss"))
            }
        };
        let asm = TerrainTextureAssembly::from_reader(&terrain, &mut read);
        assert_eq!(
            asm.slots[0].blp_path.as_deref(),
            Some("TerrainArt\\LordaeronSummer\\Lords_Dirt.blp")
        );
        assert!(matches!(
            asm.slots[0].result,
            Err(TerrainTextureError::ResourceMissing { .. })
        ));
        assert!(matches!(
            asm.slots[1].result,
            Err(TerrainTextureError::Table(
                TerrainArtError::MissingTile { .. }
            ))
        ));
    }
}
