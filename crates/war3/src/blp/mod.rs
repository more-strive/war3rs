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
//! | 0x04 | 类型（!=1 → JPEG 路；==1 → 调色板路 FUN_6f7bf140——主档实测 war3 1015/War3x 353 例，E-0051 勘误 E-0045「零样本」后实现留下一刀） | FUN_6f7bf920 |
//! | 0x08 | alpha 深度（主档实测 {0,8}；JPEG 路不消费） | E-0045 普查 |
//! | 0x0C/0x10 | 宽/高 | 对象 +0x14/18 |
//! | 0x14 | 值域 {2,3,4,5}（语义未证，E-0046 未决） | E-0045 普查 |
//! | 0x18 | mip 门控（实测 {0,1}：=0 共 262 例且全为调色板路单 mip 阴影族——E-0051 勘误 E-0045「恒 1」；分发闸 `(gate != 0) || (mip == 0)`） | FUN_6f7bf920/E-0051 普查 |
//! | 0x1C | mip 偏移表 [16]（分发读对象 +0x24 = file+0x1C；**E-0051 勘误：E-0045 探针标注 @0x20 系错位一格**） | FUN_6f7bf920 |
//! | 0x5C | mip 长度表 [16]（分发读对象 +0x64 = file+0x5C；同上勘误探针 @0x60） | FUN_6f7bf920 |
//! | 0x9C | 共享 JFIF 头长（解码读对象 +0xa4） | FUN_6f7beed0 |
//! | 0xA0 | 共享 JFIF 头（首 4B `ffd8ffe0` 全档一致；尾接 FFC0，段内续 SOF 长度与该 mip 自己的尺寸） | E-0045/E-0051 |
//!
//! JPEG 路 mip 解码 = 拼合「共享头 + 段」后整体按 JPEG 解（FUN_6f7beed0：头长 memcpy 自
//! this+0xa8，段实参 param_5/param_4 接在其后，ijl15 解码类型 3）。本实现以 jpeg-decoder
//! 替代 ijl15：JPEG/JFIF 为标准格式，结构等价；IDCT 舍入差可能引入 ±1 LSB 逐位差异，
//! 像素哈希只作确定性回归锚，不宣称与原版逐位一致（E-0051 未决④）。

use std::fmt;

/// FUN_6f7bfa50 头复制长度：0x127 个 u32。
pub const HEADER_EMBED_U32S: usize = 0x127;
/// 头总长（= @0x1C 恒值，= mip0 偏移）：0x127 × 4。
pub const HEADER_LEN: usize = HEADER_EMBED_U32S * 4;
/// 偏移/长度表槽数（E-0046：+0x24 偏移表[16]、+0x64 长度表[16]）。
pub const MIP_SLOTS: usize = 16;
/// 共享 JFIF 头文件偏移。
pub const SHARED_HEADER_OFF: usize = 0xA0;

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
        let u32at = |off: usize| -> u32 {
            u32::from_le_bytes(data[off..off + 4].try_into().unwrap())
        };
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
    /// 4 分量 JPEG（4 B/px 原样返回）。第 4 通道语义（alpha/K）与 ijl15 侧变换未证
    /// （E-0051 未决③），不冒充 BGRA。
    FourChannel(Vec<u8>),
}

impl Pixels {
    pub fn bytes(&self) -> &[u8] {
        match self {
            Pixels::Bgra(v) | Pixels::FourChannel(v) => v,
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
    TooShort { len: usize },
    BadMagic { actual: u32 },
    /// type==1 调色板路（FUN_6f7bf140）：不在本刀。主档实测 war3 1015 / War3x 353 例
    /// （E-0051 勘误 E-0045「主档无实例」），样本与静态证据均在案，可验证实现留下一刀。
    PaletteType,
    /// 分发闸拒绝（FUN_6f7bf920：`(gate != 0) || (mip == 0)` 不成立，或超表长/段长为 0）。
    MipRejected { mip: u32, gate: u32 },
    /// 段越界（off/len 相对文件缓冲）。
    SegmentOutOfRange { mip: u32, off: u32, len: u32, file_len: usize },
    /// 共享 JFIF 头越界（0xA0 + len 超出文件缓冲）。
    HeaderOutOfRange { len: u32, file_len: usize },
    /// JPEG 解码器报错（拼合流不完整/非法）。
    JpegDecode(String),
    /// 解码出的 SOF 尺寸 ≠ `max(1, 头尺寸 >> mip)`——原版契约冲突，不静默缩放。
    DimMismatch { mip: u32, expect: (u32, u32), got: (u32, u32) },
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
                "type==1 调色板路（FUN_6f7bf140）不在本刀：主档实测 war3.mpq 1015 例、\
                 War3x.mpq 353 例（E-0051 勘误 E-0045「零样本」），样本在案，实现留下一刀"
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
    Err(BlpError::MipRejected { mip, gate: header.mip_gate })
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
    let info = decoder
        .info()
        .expect("read_info 成功后 info 必在");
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
        // 4 分量（CMYK32 形态）：原样返回，通道语义未证（E-0051 未决③）。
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

#[cfg(test)]
mod tests {
    use super::*;

    /// 最小合法头（0x49C 区），字段由测试逐项覆写。
    fn synthetic_header(kind: u32, gate: u32, offsets: [u32; MIP_SLOTS], lengths: [u32; MIP_SLOTS]) -> Vec<u8> {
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
            0x42, 0x4c, 0x50, 0x31, 0x00, 0x00, 0x00, 0x00, 0x08, 0x00, 0x00, 0x00, 0x20, 0x00, 0x00, 0x00, // +0x00
            0x80, 0x00, 0x00, 0x00, 0x03, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x9c, 0x04, 0x00, 0x00, // +0x10
            0x1f, 0x21, 0x00, 0x00, 0x4e, 0x28, 0x00, 0x00, 0x2a, 0x2a, 0x00, 0x00, 0xcf, 0x2a, 0x00, 0x00, // +0x20
            0x27, 0x2b, 0x00, 0x00, 0x6b, 0x2b, 0x00, 0x00, 0xa5, 0x2b, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // +0x30
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // +0x40
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x83, 0x1c, 0x00, 0x00, // +0x50
            0x2f, 0x07, 0x00, 0x00, 0xdc, 0x01, 0x00, 0x00, 0xa5, 0x00, 0x00, 0x00, 0x58, 0x00, 0x00, 0x00, // +0x60
            0x44, 0x00, 0x00, 0x00, 0x3a, 0x00, 0x00, 0x00, 0x2d, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // +0x70
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // +0x80
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x70, 0x02, 0x00, 0x00, // +0x90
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
        assert_eq!(h.shared_header_len, 0x270, "@0x9C 共享 JFIF 头长（0xA0+0x270 < offsets[0]）");
    }

    #[test]
    fn palette_type_and_gate_rejected_with_facts() {
        let buf = synthetic_header(1, 1, [0; MIP_SLOTS], [0; MIP_SLOTS]);
        let err = decode_jpeg_mip(&buf, 0).unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.contains("FUN_6f7bf140") && msg.contains("353"),
            "报错须携带实测样本事实：{msg}"
        );
        // 门控：gate=0 且 mip≠0 → 拒绝（FUN_6f7bf920）；先于任何 JPEG 工作。
        let gated = synthetic_header(0, 0, [0; MIP_SLOTS], [0; MIP_SLOTS]);
        let err = decode_jpeg_mip(&gated, 1).unwrap_err();
        assert!(matches!(err, BlpError::MipRejected { mip: 1, gate: 0 }));
        // 魔数：FUN_6f7bfa50 唯一接受 BLP1。
        let mut bad = synthetic_header(0, 1, [0; MIP_SLOTS], [0; MIP_SLOTS]);
        bad[0..4].copy_from_slice(&0x3250_4c42u32.to_le_bytes()); // "BLP2"
        assert!(matches!(Header::parse(&bad), Err(BlpError::BadMagic { .. })));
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
