//! BLP1 贴图：头字段布局与 JPEG 路径 mip 解码。
//!
//! 证据：docs/EVIDENCE.md E-0045（格式/解码路径/主档普查）、E-0046（头装载 FUN_6f7bfa50/
//! 对象↔文件映射/TGA 分支/GL 上传面）、E-0051（本刀：表位置定案 + 勘误 E-0045 探针标注、
//! JPEG 路解码实现与真档回归）。
//!
//! 头布局（文件偏移；对象侧 = 文件侧 + 8——FUN_6f7bfa50 把整头 0x127 个 u32 = 0x49C 字节
//! 嵌入对象 +0x8，@0x1C 恒值 0x49C 即此头长 = mip0 偏移）：
//!
//! | 偏移 | 字段 | 证据 |
//! |---|---|---|
//! | 0x00 | 魔数 `BLP1`（LE u32 = 0x31504c42，唯一接受） | FUN_6f7bfa50 |
//! | 0x04 | 类型（!=1 → JPEG 路；==1 → 调色板路 FUN_6f7bf140——主档实测 war3 1015/War3x 353 例，E-0051 勘误 E-0045「零样本」；实现 = `decode_palette_mip`，E-0057） | FUN_6f7bf920 |
//! | 0x08 | alpha 深度（主档实测 {0,8}；JPEG 路不按本位分支——四通道出口恒带 alpha，E-0305 勘误） | E-0045 普查 |
//! | 0x0C/0x10 | 宽/高 | 对象 +0x14/18 |
//! | 0x14 | 目标像素格式（FUN_6f7bf140 param_1 switch：2=BGRA8888/3=RGB555+α1/4=ARGB4444/5=RGB565；JPEG 路同参 = ijl15 输出类型——调用方真源未证，E-0057 以本槽为输入） | E-0045 普查 + FUN_6f7bf140 |
//! | 0x18 | mip 门控（实测 {0,1}：=0 共 262 例且全为调色板路单 mip 阴影族——E-0051 勘误 E-0045「恒 1」；分发闸 `(gate != 0) || (mip == 0)`） | FUN_6f7bf920/E-0051 普查 |
//! | 0x1C | mip 偏移表 [16]（分发读对象 +0x24 = file+0x1C；**E-0051 勘误：E-0045 探针标注 @0x20 系错位一格**） | FUN_6f7bf920 |
//! | 0x5C | mip 长度表 [16]（分发读对象 +0x64 = file+0x5C；同上勘误探针 @0x60） | FUN_6f7bf920 |
//! | 0x9C | type=0：共享 JFIF 头长；type=1：调色板 256×4B 首项（收于 0x49C，槽双语义） | FUN_6f7beed0 / FUN_6f7bf140 |
//! | 0xA0 | 共享 JFIF 头（首 4B `ffd8ffe0` 全档一致；尾接 FFC0，段内续 SOF 长度与该 mip 自己的尺寸） | E-0045/E-0051 |
//!
//! JPEG 路 mip 解码 = 拼合「共享头 + 段」后整体按 JPEG 解（FUN_6f7beed0：头长 memcpy 自
//! this+0xa8，段实参 param_5/param_4 接在其后，ijl15 解码类型 3）。本实现以 jpeg-decoder
//! 替代 ijl15：JPEG/JFIF 为标准格式，结构等价；IDCT 舍入差可能引入 ±1 LSB 逐位差异，
//! 像素哈希只作确定性回归锚，不宣称与原版逐位一致（E-0051 未决④）。
//!
//! **四分量流（E-0305 契约 1–4；语料全量 5,019 件 JPEG 路皆四分量、零 Adobe APP14、零三分量）**：
//! 分量原序 (B,G,R,A)——同一翻页帧的调色板路版逐像素对拍钉定（E-0305 事实④：映射件差 1.61、
//! 旧读法差 44.15）。jpeg-decoder 对无 Adobe 标记的四分量流按「CMYK」输出 `255−原值`
//! （`color_convert_line_cmyk`），故本实现取 `R=255−c2`、`G=255−c1`、`B=255−c0`、
//! `A=255−c3`（c＝库输出分量），落 `Pixels::Bgra`；不乘 K、不做二次色变换、不按头 alpha 深度
//! 分支（alpha 深度 0 的档第 4 分量恒 0 ⇒ A 恒 255）。E-0235 刀4 的「Adobe 反相 CMYK、alpha
//! 恒 0xFF」读法致红蓝对调与透明度丢失（主菜单水面每翻页周期闪一帧），已作废。带 Adobe APP14
//! 的流语料零样本，不立契约：保持库原样输出（[`Pixels::FourChannel`]，上传面既有拒绝门）。
//!
//! 调色板路（type=1，FUN_6f7bf140 转录，E-0057）：调色板 256×4B（B,G,R,A 序）@0x9C..0x49C；
//! mip 段 = `mip_w×mip_h` 个调色板索引，tag∈{3,4} 且 α 深度 8 时其后接同长度 α 数组
//! （显式请求 BGRA8888 的装载路径见 [`decode_bgra_mip`]）。默认按文件 tag 输出 2 B/px：tag 3 = RGB555
//! （R5<<10|G5<<5|B5，α=8 时 bit15=α.bit7）、tag 4 = ARGB4444（A4<<12|R4<<8|G4<<4|B4，
//! α=8 时 A4=α>>4）、tag 5 = RGB565（R5<<11|G6<<5|B5，无 α 消费——(5,8) 17 例 α 平面
//! 在场不读，张力登记于 E-0057）。α 深度 1/4 的查表展开（DAT_6fb6a93c/94c/6fb6a950）
//! 双档零样本，不实现。

use std::fmt;

/// FUN_6f7bfa50 头复制长度：0x127 个 u32。
pub const HEADER_EMBED_U32S: usize = 0x127;
/// 头总长（= @0x1C 恒值，= mip0 偏移）：0x127 × 4。
pub const HEADER_LEN: usize = HEADER_EMBED_U32S * 4;
/// 偏移/长度表槽数（E-0046：+0x24 偏移表[16]、+0x64 长度表[16]）。
pub const MIP_SLOTS: usize = 16;
/// 共享 JFIF 头文件偏移。
pub const SHARED_HEADER_OFF: usize = 0xA0;
/// 调色板文件偏移（type=1 时占据 @0x9C 槽；256 项 × 4 B）。
pub const PALETTE_OFF: usize = 0x9C;
/// 调色板总长（256 × 4 B；0x9C + 此长 == HEADER_LEN == offsets[0]）。
pub const PALETTE_BYTES: usize = 256 * 4;

/// BLP1 头（文件侧字段；布局见模块文档）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    pub kind: u32,
    pub alpha_depth: u32,
    pub width: u32,
    pub height: u32,
    /// @0x14，值域 {2,3,4,5}，语义未证（E-0046 未决）。
    pub tag: u32,
    /// @0x18 mip 门控。
    pub mip_gate: u32,
    /// @0x1C[16]（E-0051 定案：E-0045 探针标注 @0x20 系错位一格）。
    pub mip_offsets: [u32; MIP_SLOTS],
    /// @0x5C[16]（同上，探针标注 @0x60 错位）。
    pub mip_lengths: [u32; MIP_SLOTS],
    /// @0x9C 共享 JFIF 头长。
    pub shared_header_len: u32,
}

impl Header {
    pub fn parse(data: &[u8]) -> Result<Self, BlpError> {
        if data.len() < SHARED_HEADER_OFF {
            return Err(BlpError::TooShort { len: data.len() });
        }
        let u32at =
            |off: usize| -> u32 { u32::from_le_bytes(data[off..off + 4].try_into().unwrap()) };
        if u32at(0) != 0x3150_4c42 {
            return Err(BlpError::BadMagic { actual: u32at(0) });
        }
        let mut mip_offsets = [0u32; MIP_SLOTS];
        let mut mip_lengths = [0u32; MIP_SLOTS];
        for i in 0..MIP_SLOTS {
            mip_offsets[i] = u32at(0x1C + i * 4);
            mip_lengths[i] = u32at(0x5C + i * 4);
        }
        Ok(Header {
            kind: u32at(0x04),
            alpha_depth: u32at(0x08),
            width: u32at(0x0C),
            height: u32at(0x10),
            tag: u32at(0x14),
            mip_gate: u32at(0x18),
            mip_offsets,
            mip_lengths,
            shared_header_len: u32at(0x9C),
        })
    }

    /// FUN_6f7beed0 的 mip 尺寸：`max(1, 头尺寸 >> mip)`。
    pub fn mip_dims(&self, mip: u32) -> (u32, u32) {
        let w = std::cmp::max(1, self.width >> mip);
        let h = std::cmp::max(1, self.height >> mip);
        (w, h)
    }
}

/// 解码输出的像素通道形态。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pixels {
    /// 3 分量 JPEG → BGR + A=0xFF（4 B/px；对齐 E-0046 GL_BGRA 上传面）。
    Bgra(Vec<u8>),
    /// 4 分量 JPEG 原样返回（带 Adobe APP14 的流——E-0305：语料零样本，分量变换未证，
    /// 上传面拒绝门保持）。无 Adobe 标记的四分量流已按 E-0305 契约转 [`Pixels::Bgra`]。
    FourChannel(Vec<u8>),
    /// 调色板路 16 位输出（FUN_6f7bf140 case 3/4/5；LE u16 流，2 B/px）。
    U16(U16Format, Vec<u8>),
}

/// 调色板路 16 位输出格式（FUN_6f7bf140 case 3/4/5 = @0x14 tag）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum U16Format {
    /// RGB555 + α1（bit15；α=8 时取 α 字节 bit7）。
    Rgb555,
    /// ARGB4444（α=8 时 A4 = α 字节高 4 位；α=0 恒 0）。
    Argb4444,
    /// RGB565（无 α 消费）。
    Rgb565,
}

impl Pixels {
    pub fn bytes(&self) -> &[u8] {
        match self {
            Pixels::Bgra(v) | Pixels::FourChannel(v) | Pixels::U16(_, v) => v,
        }
    }
}

/// 一个解码出的 mip。
#[derive(Debug, Clone)]
pub struct Mip {
    pub level: u32,
    pub width: u32,
    pub height: u32,
    pub pixels: Pixels,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlpError {
    /// 缓冲不足 0xA0，读不到 @0x9C 共享头长字段。
    TooShort {
        len: usize,
    },
    BadMagic {
        actual: u32,
    },
    /// type==1 调色板路进了 JPEG 解码器（FUN_6f7bf140 实现见 `decode_palette_mip`，E-0057）。
    PaletteType,
    /// 分发闸拒绝（FUN_6f7bf920：`(gate != 0) || (mip == 0)` 不成立，或超表长/段长为 0）。
    MipRejected {
        mip: u32,
        gate: u32,
    },
    /// 段越界（off/len 相对文件缓冲）。
    SegmentOutOfRange {
        mip: u32,
        off: u32,
        len: u32,
        file_len: usize,
    },
    /// 共享 JFIF 头越界（0xA0 + len 超出文件缓冲）。
    HeaderOutOfRange {
        len: u32,
        file_len: usize,
    },
    /// JPEG 解码器报错（拼合流不完整/非法）。
    JpegDecode(String),
    /// 解码出的 SOF 尺寸 ≠ `max(1, 头尺寸 >> mip)`——原版契约冲突，不静默缩放。
    DimMismatch {
        mip: u32,
        expect: (u32, u32),
        got: (u32, u32),
    },
    /// 调色板解码器收到 type!=1（JPEG 路请用 `decode_jpeg_mip`）。
    NotPalette {
        kind: u32,
    },
    /// tag=2（case 2 / FUN_6f7bf850 委派分支）：双档零样本，无真档验证途径，不实现。
    PaletteTag2ZeroSample,
    /// α 深度 1/4 的 α 面查表展开（DAT_6fb6a93c/94c/6fb6a950 表值未提取）：双档零样本。
    PaletteAlphaZeroSample {
        alpha_depth: u32,
    },
    /// tag 落在值域 {2,3,4,5} 之外（E-0045 普查 + FUN_6f7bf140 switch）。
    PaletteTag {
        tag: u32,
    },
    /// 段长短于像素区需求（索引区 / α 数组不完整）。
    SegmentTooShort {
        mip: u32,
        need: usize,
        len: u32,
    },
}

impl fmt::Display for BlpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BlpError::TooShort { len } => {
                write!(f, "缓冲过短（{len} B < 0xA0），读不到共享头长字段@0x9C")
            }
            BlpError::BadMagic { actual } => {
                write!(f, "魔数非 BLP1（0x{actual:08x}；FUN_6f7bfa50 唯一接受 0x31504c42）")
            }
            BlpError::PaletteType => write!(
                f,
                "type==1 调色板路不在 JPEG 解码器：主档实测 war3.mpq 1015 例、\
                 War3x.mpq 353 例（E-0051 勘误 E-0045「零样本」），请用 decode_palette_mip（E-0057）"
            ),
            BlpError::MipRejected { mip, gate } => write!(
                f,
                "mip {mip} 被分发闸拒绝（FUN_6f7bf920：门控@0x18={gate} 为 0 且 mip≠0，\
                 或超 16 槽、或段长为 0）"
            ),
            BlpError::SegmentOutOfRange { mip, off, len, file_len } => write!(
                f,
                "mip {mip} 段越界：off=0x{off:x} len=0x{len:x} > 文件 {file_len} B"
            ),
            BlpError::HeaderOutOfRange { len, file_len } => write!(
                f,
                "共享 JFIF 头越界：0xA0+0x{len:x} > 文件 {file_len} B"
            ),
            BlpError::JpegDecode(msg) => write!(f, "JPEG 解码失败：{msg}"),
            BlpError::DimMismatch { mip, expect, got } => write!(
                f,
                "mip {mip} 尺寸冲突：头推得 {}x{}，SOF 读得 {}x{}（FUN_6f7beed0 契约）",
                expect.0, expect.1, got.0, got.1
            ),
            BlpError::NotPalette { kind } => write!(
                f,
                "type={kind} 非调色板路（JPEG 路请用 decode_jpeg_mip，E-0051）"
            ),
            BlpError::PaletteTag2ZeroSample => write!(
                f,
                "tag=2 BGRA8888 调色板路（FUN_6f7bf140 case 2 / FUN_6f7bf850 索引+α 数组）\
                 不实现：主档双档零样本（war3 0/1015、War3x 0/353），无真档验证途径"
            ),
            BlpError::PaletteAlphaZeroSample { alpha_depth } => write!(
                f,
                "α 深度 {alpha_depth} 的 α 面查表展开不实现（FUN_6f7bf140 查表\
                 DAT_6fb6a93c/94c/6fb6a950 未提取）：主档实测 α 深度仅 {{0,8}}，1/4 双档零样本"
            ),
            BlpError::PaletteTag { tag } => write!(
                f,
                "tag={tag} 超出值域 {{2,3,4,5}}（E-0045 普查 + FUN_6f7bf140 switch）"
            ),
            BlpError::SegmentTooShort { mip, need, len } => write!(
                f,
                "mip {mip} 段过短：需 {need} B（索引区+α 数组），实得 {len} B"
            ),
        }
    }
}

impl std::error::Error for BlpError {}

/// 拼合 mip 的完整 JPEG 流（FUN_6f7beed0 转录）：共享头（file[0xA0..0xA0+len@0x9C]）
/// + 段（file[offsets[mip]..+lengths[mip]]）。只做边界与分发闸检查，不进解码器。
pub fn jpeg_stream(data: &[u8], mip: u32) -> Result<Vec<u8>, BlpError> {
    let header = Header::parse(data)?;
    if header.kind == 1 {
        return Err(BlpError::PaletteType);
    }
    dispatch_gate(&header, mip, data.len())?;
    let hdr_len = header.shared_header_len as usize;
    if SHARED_HEADER_OFF + hdr_len > data.len() {
        return Err(BlpError::HeaderOutOfRange {
            len: header.shared_header_len,
            file_len: data.len(),
        });
    }
    let i = mip as usize;
    let off = header.mip_offsets[i] as usize;
    let len = header.mip_lengths[i] as usize;
    if off + len > data.len() {
        return Err(BlpError::SegmentOutOfRange {
            mip,
            off: header.mip_offsets[i],
            len: header.mip_lengths[i],
            file_len: data.len(),
        });
    }
    let mut stream = Vec::with_capacity(hdr_len + len);
    stream.extend_from_slice(&data[SHARED_HEADER_OFF..SHARED_HEADER_OFF + hdr_len]);
    stream.extend_from_slice(&data[off..off + len]);
    Ok(stream)
}

fn dispatch_gate(header: &Header, mip: u32, _file_len: usize) -> Result<(), BlpError> {
    // FUN_6f7bf920：`((this+0x20) != 0 || mip == 0) && mip < this+0x4b8`。
    // +0x4b8 为运行时对象字段（FUN_6f7bea60 计算，未取证），此处以表长 16 为界。
    if (header.mip_gate != 0 || mip == 0) && (mip as usize) < MIP_SLOTS {
        if header.mip_lengths[mip as usize] != 0 {
            return Ok(());
        }
    }
    Err(BlpError::MipRejected {
        mip,
        gate: header.mip_gate,
    })
}

/// 熵码段起（SOS）前是否带 Adobe APP14 段（E-0305 契约：语料 JPEG 路全量零命中；带该段的
/// 四分量流分量变换未证）。只扫 SOS 前的标记表，不进解码器。
pub fn has_adobe_app14(stream: &[u8]) -> bool {
    let mut pos = 2usize;
    while pos + 4 <= stream.len() {
        if stream[pos] != 0xFF {
            return false;
        }
        let marker = stream[pos + 1];
        if marker == 0xFF {
            pos += 1;
            continue;
        }
        if marker == 0xD8 || marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
            pos += 2;
            continue;
        }
        if marker == 0xDA || marker == 0xD9 {
            return false;
        }
        let len = u16::from_be_bytes([stream[pos + 2], stream[pos + 3]]) as usize;
        if marker == 0xEE && stream.len() >= pos + 9 && &stream[pos + 4..pos + 9] == b"Adobe" {
            return true;
        }
        pos += 2 + len;
    }
    false
}

/// JPEG 路解码单个 mip（拼合流 → jpeg-decoder → 尺寸契约校验 → 像素）。
pub fn decode_jpeg_mip(data: &[u8], mip: u32) -> Result<Mip, BlpError> {
    let header = Header::parse(data)?;
    if header.kind == 1 {
        return Err(BlpError::PaletteType);
    }
    let stream = jpeg_stream(data, mip)?;
    let mut decoder = jpeg_decoder::Decoder::new(&stream[..]);
    decoder
        .read_info()
        .map_err(|e| BlpError::JpegDecode(e.to_string()))?;
    let info = decoder.info().expect("read_info 成功后 info 必在");
    let expect = header.mip_dims(mip);
    let got = (info.width as u32, info.height as u32);
    if expect != got {
        return Err(BlpError::DimMismatch { mip, expect, got });
    }
    let pixels = decoder
        .decode()
        .map_err(|e| BlpError::JpegDecode(e.to_string()))?;
    use jpeg_decoder::PixelFormat;
    let pixels = match info.pixel_format {
        PixelFormat::RGB24 => {
            let mut bgra = Vec::with_capacity(pixels.len() / 3 * 4);
            for px in pixels.chunks_exact(3) {
                bgra.extend_from_slice(&[px[2], px[1], px[0], 0xff]);
            }
            Pixels::Bgra(bgra)
        }
        // E-0305 契约 1–2：四分量流分量原序 (B,G,R,A)；jpeg-decoder 对无 Adobe 标记的四分量流
        // 按 CMYK 输出 255−原值 ⇒ R=255−c2、G=255−c1、B=255−c0、A=255−c3（c＝库输出分量），
        // 这里落 BGRA=[B,G,R,A]。旧读法（E-0235 刀4：Adobe 反相式 R=(255−c)(255−K)/255、
        // alpha 恒 0xFF）致红蓝对调与透明度丢失——同一翻页帧的调色板路版逐像素对拍钉定
        // （E-0305 事实④：映射件差 1.61、旧读法差 44.15）。
        PixelFormat::CMYK32 if !has_adobe_app14(&stream) => {
            let mut bgra = Vec::with_capacity(pixels.len());
            for px in pixels.chunks_exact(4) {
                bgra.extend_from_slice(&[255 - px[0], 255 - px[1], 255 - px[2], 255 - px[3]]);
            }
            Pixels::Bgra(bgra)
        }
        // 带 Adobe APP14 的四分量流（语料零样本）：分量变换未证——库输出原样返回，上传面
        // 既有拒绝门（E-0051 未决③同口径）。
        PixelFormat::CMYK32 => Pixels::FourChannel(pixels),
        // 灰度：语料未观察到（E-0051 普查）；按等值 BGR + A=0xFF 展开。
        PixelFormat::L8 => {
            let mut bgra = Vec::with_capacity(pixels.len() * 4);
            for g in &pixels {
                bgra.extend_from_slice(&[*g, *g, *g, 0xff]);
            }
            Pixels::Bgra(bgra)
        }
        other => {
            return Err(BlpError::JpegDecode(format!(
                "未预期的像素格式 {other:?}（语料未观察到）"
            )))
        }
    };
    Ok(Mip {
        level: mip,
        width: got.0,
        height: got.1,
        pixels,
    })
}

/// 调色板路解码单个 mip，输出格式由文件 tag 指定（E-0057）。
///
/// 布局：调色板 256×4B（B,G,R,A 序）@0x9C..0x49C；mip 段 = `mip_w×mip_h` 个索引字节，
/// tag∈{3,4} 且 α 深度 8 时其后接同长度 α 数组。@0x14 tag 作 param_1 输入（调用方
/// 真源未证——值域与逐文件布局行为吻合，见模块文档）。输出 2 B/px。
pub fn decode_palette_mip(data: &[u8], mip: u32) -> Result<Mip, BlpError> {
    let header = Header::parse(data)?;
    if header.kind != 1 {
        return Err(BlpError::NotPalette { kind: header.kind });
    }
    if header.tag == 2 {
        dispatch_gate(&header, mip, data.len())?;
        if data.len() < HEADER_LEN {
            return Err(BlpError::TooShort { len: data.len() });
        }
        return Err(BlpError::PaletteTag2ZeroSample);
    }
    decode_palette_mip_as(data, &header, mip, header.tag)
}

/// E-0046 `FUN_6f6f0260` 请求格式 2 的解码入口。调色板贴图保留原始 BGR 与 alpha。
pub fn decode_bgra_mip(data: &[u8], mip: u32) -> Result<Mip, BlpError> {
    let header = Header::parse(data)?;
    if header.kind != 1 {
        return decode_jpeg_mip(data, mip);
    }
    decode_palette_mip_as(data, &header, mip, 2)
}

fn decode_palette_mip_as(
    data: &[u8],
    header: &Header,
    mip: u32,
    format: u32,
) -> Result<Mip, BlpError> {
    dispatch_gate(header, mip, data.len())?;
    if data.len() < HEADER_LEN {
        return Err(BlpError::TooShort { len: data.len() });
    }
    if !(2..=5).contains(&format) {
        return Err(BlpError::PaletteTag { tag: format });
    }
    if matches!(header.alpha_depth, 1 | 4) || (format == 2 && !matches!(header.alpha_depth, 0 | 8))
    {
        return Err(BlpError::PaletteAlphaZeroSample {
            alpha_depth: header.alpha_depth,
        });
    }
    let palette = &data[PALETTE_OFF..PALETTE_OFF + PALETTE_BYTES];
    let (w, h) = header.mip_dims(mip);
    let px = (w as usize) * (h as usize);
    let i = mip as usize;
    let off = header.mip_offsets[i] as usize;
    let len = header.mip_lengths[i] as usize;
    let seg = data
        .get(off..off + len)
        .ok_or(BlpError::SegmentOutOfRange {
            mip,
            off: header.mip_offsets[i],
            len: header.mip_lengths[i],
            file_len: data.len(),
        })?;
    let indices = seg.get(..px).ok_or(BlpError::SegmentTooShort {
        mip,
        need: px,
        len: header.mip_lengths[i],
    })?;
    // α 数组：格式 2/3/4 且 α=8 时紧随索引区（FUN_6f7bf140 / FUN_6f7bf850）。
    // tag=5 即使 α=8 也不消费（(5,8) 17 例 α 平面在场不读，E-0057 张力登记）。
    let alpha: Option<&[u8]> = match (format, header.alpha_depth) {
        (2..=4, 8) => Some(seg.get(px..px * 2).ok_or(BlpError::SegmentTooShort {
            mip,
            need: px * 2,
            len: header.mip_lengths[i],
        })?),
        _ => None,
    };
    if format == 2 {
        let pixels = indices
            .iter()
            .enumerate()
            .flat_map(|(k, &index)| {
                let entry = usize::from(index) * 4;
                [
                    palette[entry],
                    palette[entry + 1],
                    palette[entry + 2],
                    alpha.map_or(255, |a| a[k]),
                ]
            })
            .collect();
        return Ok(Mip {
            level: mip,
            width: w,
            height: h,
            pixels: Pixels::Bgra(pixels),
        });
    }
    // 原版先构建 256 项查表（asStack_208）再逐像素取用——此处同构。
    let mut table = [0u16; 256];
    for (t, pe) in table.iter_mut().zip(palette.chunks_exact(4)) {
        let (b, g, r) = (pe[0] as u16, pe[1] as u16, pe[2] as u16);
        *t = match format {
            3 => (r & 0xf8) << 7 | (g & 0xf8) << 2 | b >> 3,
            4 => (r & 0xf0) << 4 | (g & 0xf0) | b >> 4,
            _ => (r & 0xf8) << 8 | (g & 0xfc) << 3 | b >> 3,
        };
    }
    let mut out = vec![0u8; px * 2];
    for (k, &ix) in indices.iter().enumerate() {
        let mut v = table[ix as usize];
        if let Some(a) = alpha {
            match format {
                3 => {
                    if a[k] & 0x80 != 0 {
                        v |= 0x8000;
                    }
                }
                4 => v |= (a[k] as u16 >> 4) << 12,
                _ => {}
            }
        }
        out[k * 2..k * 2 + 2].copy_from_slice(&v.to_le_bytes());
    }
    let format = match format {
        3 => U16Format::Rgb555,
        4 => U16Format::Argb4444,
        _ => U16Format::Rgb565,
    };
    Ok(Mip {
        level: mip,
        width: w,
        height: h,
        pixels: Pixels::U16(format, out),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 最小合法头（0x49C 区），字段由测试逐项覆写。
    fn synthetic_header(
        kind: u32,
        gate: u32,
        offsets: [u32; MIP_SLOTS],
        lengths: [u32; MIP_SLOTS],
    ) -> Vec<u8> {
        let mut buf = vec![0u8; HEADER_LEN];
        buf[0..4].copy_from_slice(&0x3150_4c42u32.to_le_bytes());
        buf[4..8].copy_from_slice(&kind.to_le_bytes());
        buf[0x18..0x1C].copy_from_slice(&gate.to_le_bytes());
        for i in 0..MIP_SLOTS {
            buf[0x1C + i * 4..0x20 + i * 4].copy_from_slice(&offsets[i].to_le_bytes());
            buf[0x5C + i * 4..0x60 + i * 4].copy_from_slice(&lengths[i].to_le_bytes());
        }
        buf
    }

    #[test]
    fn header_parses_documented_offsets() {
        // Vines1.blp 头 160B 实录（E-0045 普查样本，E-0051 以代码侧表位置重读）。
        let head: [u8; 160] = [
            0x42, 0x4c, 0x50, 0x31, 0x00, 0x00, 0x00, 0x00, 0x08, 0x00, 0x00, 0x00, 0x20, 0x00,
            0x00, 0x00, // +0x00
            0x80, 0x00, 0x00, 0x00, 0x03, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x9c, 0x04,
            0x00, 0x00, // +0x10
            0x1f, 0x21, 0x00, 0x00, 0x4e, 0x28, 0x00, 0x00, 0x2a, 0x2a, 0x00, 0x00, 0xcf, 0x2a,
            0x00, 0x00, // +0x20
            0x27, 0x2b, 0x00, 0x00, 0x6b, 0x2b, 0x00, 0x00, 0xa5, 0x2b, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, // +0x30
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, // +0x40
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x83, 0x1c,
            0x00, 0x00, // +0x50
            0x2f, 0x07, 0x00, 0x00, 0xdc, 0x01, 0x00, 0x00, 0xa5, 0x00, 0x00, 0x00, 0x58, 0x00,
            0x00, 0x00, // +0x60
            0x44, 0x00, 0x00, 0x00, 0x3a, 0x00, 0x00, 0x00, 0x2d, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, // +0x70
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, // +0x80
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x70, 0x02,
            0x00, 0x00, // +0x90
        ];
        let h = Header::parse(&head).expect("Vines1 头可解析");
        assert_eq!(h.kind, 0);
        assert_eq!(h.alpha_depth, 8);
        assert_eq!((h.width, h.height), (32, 128));
        assert_eq!(h.tag, 3);
        assert_eq!(h.mip_gate, 1);
        // 代码侧表位置：offsets[0]=0x49C（头复制长），探针旧标注的 0x211F 实为 offsets[1]。
        assert_eq!(h.mip_offsets[0], 0x49C);
        assert_eq!(h.mip_offsets[1], 0x211F);
        assert_eq!(h.mip_lengths[0], 0x1C83);
        assert_eq!(h.mip_lengths[1], 0x72F);
        // 链和：0x49C+0x1C83=0x211F；末段收在文件长 0x2BD2。
        assert_eq!(h.mip_offsets[0] + h.mip_lengths[0], h.mip_offsets[1]);
        let last = h.mip_lengths.iter().rposition(|&l| l != 0).unwrap();
        let end = h.mip_offsets[last] + h.mip_lengths[last];
        assert_eq!(end, 0x2BD2, "链和恰等于文件长（E-0051 定案）");
        assert_eq!(
            h.shared_header_len, 0x270,
            "@0x9C 共享 JFIF 头长（0xA0+0x270 < offsets[0]）"
        );
    }

    #[test]
    fn palette_type_and_gate_rejected_with_facts() {
        let buf = synthetic_header(1, 1, [0; MIP_SLOTS], [0; MIP_SLOTS]);
        let err = decode_jpeg_mip(&buf, 0).unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.contains("decode_palette_mip") && msg.contains("353"),
            "报错须指路调色板解码器并携带实测样本事实：{msg}"
        );
        // 门控：gate=0 且 mip≠0 → 拒绝（FUN_6f7bf920）；先于任何 JPEG 工作。
        let gated = synthetic_header(0, 0, [0; MIP_SLOTS], [0; MIP_SLOTS]);
        let err = decode_jpeg_mip(&gated, 1).unwrap_err();
        assert!(matches!(err, BlpError::MipRejected { mip: 1, gate: 0 }));
        // 魔数：FUN_6f7bfa50 唯一接受 BLP1。
        let mut bad = synthetic_header(0, 1, [0; MIP_SLOTS], [0; MIP_SLOTS]);
        bad[0..4].copy_from_slice(&0x3250_4c42u32.to_le_bytes()); // "BLP2"
        assert!(matches!(
            Header::parse(&bad),
            Err(BlpError::BadMagic { .. })
        ));
    }

    /// 最小调色板档：0x49C 头 + 256×4 调色板 + mip 段。
    /// palette_entries 以 (B,G,R,A) 四元组给出（写入 @0x9C 起的调色板区）。
    fn synthetic_palette(
        tag: u32,
        alpha_depth: u32,
        gate: u32,
        w: u32,
        h: u32,
        palette_entries: &[[u8; 4]],
        seg: &[u8],
    ) -> Vec<u8> {
        let mut buf = vec![0u8; HEADER_LEN + seg.len()];
        buf[0..4].copy_from_slice(&0x3150_4c42u32.to_le_bytes());
        buf[4..8].copy_from_slice(&1u32.to_le_bytes());
        buf[8..12].copy_from_slice(&alpha_depth.to_le_bytes());
        buf[0xC..0x10].copy_from_slice(&w.to_le_bytes());
        buf[0x10..0x14].copy_from_slice(&h.to_le_bytes());
        buf[0x14..0x18].copy_from_slice(&tag.to_le_bytes());
        buf[0x18..0x1C].copy_from_slice(&gate.to_le_bytes());
        buf[0x1C..0x20].copy_from_slice(&(HEADER_LEN as u32).to_le_bytes());
        buf[0x5C..0x60].copy_from_slice(&(seg.len() as u32).to_le_bytes());
        for (i, e) in palette_entries.iter().enumerate() {
            buf[PALETTE_OFF + i * 4..PALETTE_OFF + i * 4 + 4].copy_from_slice(e);
        }
        buf[HEADER_LEN..].copy_from_slice(seg);
        buf
    }

    #[test]
    fn bgra_request_preserves_palette_color_and_alpha_plane() {
        let palette = [[1, 2, 7, 0], [4, 5, 6, 255]];
        let data = synthetic_palette(3, 8, 0, 2, 1, &palette, &[0, 1, 128, 129]);
        let expected = vec![1, 2, 7, 128, 4, 5, 6, 129];
        assert_eq!(
            decode_bgra_mip(&data, 0).unwrap().pixels,
            Pixels::Bgra(expected)
        );
        let data = synthetic_palette(5, 0, 0, 1, 1, &palette, &[0]);
        assert_eq!(
            decode_bgra_mip(&data, 0).unwrap().pixels,
            Pixels::Bgra(vec![1, 2, 7, 255])
        );
        let truncated = synthetic_palette(3, 8, 0, 2, 1, &palette, &[0, 1, 128]);
        assert!(matches!(
            decode_bgra_mip(&truncated, 0),
            Err(BlpError::SegmentTooShort { .. })
        ));
    }

    #[test]
    fn palette_formulas_follow_tag_switch() {
        // 调色板 0 号项 (B,G,R) = (0x1F,0x20,0x38)，索引用 0；α 数组按 tag 消费。
        let pal = [[0x1f, 0x20, 0x38, 0xab]];
        // tag=3（RGB555 + α1）：R5=7,G5=4,B5=3 → 0x1C83；α bit7 → bit15（0xC0 置、0x00 清）。
        let buf = synthetic_palette(3, 8, 1, 2, 2, &pal, &[0, 0, 0, 0, 0xf0, 0xc0, 0x00, 0xff]);
        let m = decode_palette_mip(&buf, 0).unwrap();
        let Pixels::U16(U16Format::Rgb555, out) = &m.pixels else {
            panic!("格式")
        };
        let expect = [0x9c83u16, 0x9c83, 0x1c83, 0x9c83];
        for (k, e) in expect.iter().enumerate() {
            assert_eq!(
                u16::from_le_bytes([out[k * 2], out[k * 2 + 1]]),
                *e,
                "px{k}"
            );
        }
        // tag=4（ARGB4444）：R4=3,G4=2,B4=1 → 0x0321；A4 = α>>4。
        let buf = synthetic_palette(4, 8, 1, 2, 2, &pal, &[0, 0, 0, 0, 0xf0, 0x40, 0x00, 0xff]);
        let m = decode_palette_mip(&buf, 0).unwrap();
        let Pixels::U16(U16Format::Argb4444, out) = &m.pixels else {
            panic!("格式")
        };
        let expect = [0xf321u16, 0x4321, 0x0321, 0xf321];
        for (k, e) in expect.iter().enumerate() {
            assert_eq!(
                u16::from_le_bytes([out[k * 2], out[k * 2 + 1]]),
                *e,
                "px{k}"
            );
        }
        // tag=5（RGB565，无 α 消费）：段含 α 平面也只读索引区。
        let buf = synthetic_palette(5, 8, 1, 2, 2, &pal, &[0, 0, 0, 0, 0xff, 0xff, 0xff, 0xff]);
        let m = decode_palette_mip(&buf, 0).unwrap();
        let Pixels::U16(U16Format::Rgb565, out) = &m.pixels else {
            panic!("格式")
        };
        for k in 0..4 {
            assert_eq!(
                u16::from_le_bytes([out[k * 2], out[k * 2 + 1]]),
                0x3903,
                "px{k}"
            );
        }
        // α=0（tag 4）：A4 恒 0，无 α 数组。
        let buf = synthetic_palette(4, 0, 1, 1, 1, &pal, &[0]);
        let m = decode_palette_mip(&buf, 0).unwrap();
        let Pixels::U16(U16Format::Argb4444, out) = &m.pixels else {
            panic!("格式")
        };
        assert_eq!(u16::from_le_bytes([out[0], out[1]]), 0x0321);
    }

    #[test]
    fn palette_rejections_carry_zero_sample_facts() {
        // tag=2：双档零样本（FUN_6f7bf850 委派分支语料不可达）。
        let buf = synthetic_palette(2, 8, 1, 1, 1, &[[0; 4]], &[0, 0]);
        let err = decode_palette_mip(&buf, 0).unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.contains("FUN_6f7bf850") && msg.contains("0/1015") && msg.contains("0/353"),
            "{msg}"
        );
        // α 深度 1/4：查表未提取 + 双档零样本。
        for depth in [1u32, 4] {
            let buf = synthetic_palette(3, depth, 1, 1, 1, &[[0; 4]], &[0]);
            let err = decode_palette_mip(&buf, 0).unwrap_err();
            let msg = err.to_string();
            assert!(
                msg.contains("DAT_6fb6a93c") && msg.contains("{0,8}"),
                "α={depth}: {msg}"
            );
        }
        // tag 值域外 / type!=1 / 段过短。
        let buf = synthetic_palette(7, 8, 1, 1, 1, &[[0; 4]], &[0]);
        assert!(matches!(
            decode_palette_mip(&buf, 0).unwrap_err(),
            BlpError::PaletteTag { tag: 7 }
        ));
        let mut buf = synthetic_palette(3, 8, 1, 1, 1, &[[0; 4]], &[0]);
        buf[4..8].copy_from_slice(&0u32.to_le_bytes()); // type=0
        assert!(matches!(
            decode_palette_mip(&buf, 0).unwrap_err(),
            BlpError::NotPalette { kind: 0 }
        ));
        let buf = synthetic_palette(3, 8, 1, 2, 2, &[[0; 4]], &[0, 0]); // 索引区都不够
        assert!(matches!(
            decode_palette_mip(&buf, 0).unwrap_err(),
            BlpError::SegmentTooShort { need: 4, .. }
        ));
    }

    #[test]
    fn mip_dims_follow_shift_with_floor_one() {
        let h = Header {
            kind: 0,
            alpha_depth: 0,
            width: 64,
            height: 16,
            tag: 5,
            mip_gate: 1,
            mip_offsets: [0; MIP_SLOTS],
            mip_lengths: [0; MIP_SLOTS],
            shared_header_len: 0,
        };
        assert_eq!(h.mip_dims(0), (64, 16));
        assert_eq!(h.mip_dims(1), (32, 8));
        assert_eq!(h.mip_dims(4), (4, 1));
        assert_eq!(h.mip_dims(7), (1, 1));
        assert_eq!(h.mip_dims(8), (1, 1), "max(1, ·) 地板（FUN_6f7beed0）");
    }
}
