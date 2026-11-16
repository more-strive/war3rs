//! TGA 解码（E-0046 消费·纹理面收尾刀：`FUN_6f6f0260` TGA 分支 + 后缀表）。
//!
//! 体级证据（`evidence/summaries/e0046-loader.txt`，全部只读消费）：
//! - **后缀表 `0x6fa53854`**=`".tga\0.blp\0"`——名字解析 `FUN_6f6f0640` 拼后缀
//!   逐一尝试，`.tga` 先查（bVar10 分支）、`.blp` 后查（bVar11 分支）；
//! - **头字段**（`local_44/42/40/3f`）：width=u16LE@12、height=u16LE@14、
//!   bpp=u8@16（`local_40`，`==0x18`（24）触发 `FUN_6f0549c0(0)` 特判）、
//!   descriptor=u8@17（`local_3f`，`bit5`→`local_640=desc>>5&1` 行序旗）；
//! - **行序翻转**：bit5==0（自底向上）→ 目的行=`height−1−row`；bit5==1 →
//!   原序（`puVar8==puVar9` 直通）；
//! - **拷贝环**：源 4 字节/像素步进（`puVar7+=4`），目的 BGRA 逐字节恒等
//!   （`src[0..4]→dst[0..4]`）——24bpp 先经 `FUN_6f0549c0(0)` 就地扩展成
//!   4 字节/像素再进同一拷贝环。
//!
//! **未证面（不实现不猜，登记沿留）**：
//! - `FUN_6f0549c0` 转换体逐字节未逐——24bpp 的 α 字节以 `0xFF`（不透明）
//!   承载声明（非体级转录；语料 PathTextures 族全 24bpp，视觉面=全不透明
//!   与 PathTextures 语义相容）；
//! - 引擎读链 `FUN_6f055090/6f054f60/6f054ed0` 未逐——像素区起点按标准 TGA
//!   布局 `18+idlen` 承载（语料样本 idlen=0 零跳 + 26 字节
//!   `TRUEVISION-XFILE` footer 实证：尾部附加字节忽略）；
//! - RLE（imgtype 9/10）/色映射（cmtype≠0）/16bpp/灰度路径零证据——引擎拷
//!   贝环按 `w×h×4` 线性读=未压缩真彩承载，其余=结构化拒绝（不猜）。
//!
//! 语料存量（2026-11-16 普查，(listfile) 计数）：war3.mpq 319 名（档案实存
//! 异写，本机直取未通——消费注记在 e0046.md）；War3x.mpq 64 名
//! （PathTextures 族，真档锚两件在册）；War3Patch.mpq 0 名。
//!
//! 输出域=BGRA 字节序（与 E-0112 行变换 `FUN_6f0eb9b0` 的上传输入域同形；
//! RGBA8 转换归消费方 [`crate::render::texture::bgra_to_rgba`]）。

/// 解码产物（BGRA 8bit/通道，`w×h×4` 行主序、行序已按 descriptor bit5 归一
/// 为自顶向下——引擎拷贝环出口同域）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TgaImage {
    pub width: u16,
    pub height: u16,
    /// BGRA 字节（长度=width×height×4）。
    pub bgra: Vec<u8>,
}

/// 解码错误（每变体锚定证据面；结构化拒绝=未证路径不猜）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TgaError {
    /// 头部不足 18 字节（标准 TGA 头布局下界）。
    HeaderTooShort { len: usize },
    /// 色映射路径（cmtype≠0）零证据=结构化拒绝。
    ColorMapUnsupported { color_map_type: u8 },
    /// 非未压缩真彩（imgtype≠2）——RLE/灰度等零证据=结构化拒绝
    /// （引擎拷贝环按线性 `w×h×4` 读，仅 type 2 相容）。
    ImageTypeUnsupported { image_type: u8 },
    /// 非 24/32bpp（引擎仅 24bpp 特判+4 字节拷贝环两形；16bpp 打包位布局
    /// 零证据=E-0046 未决沿留同域）。
    BitsPerPixelUnsupported { bits: u8 },
    /// 零尺寸（`w×h×4` 分配面退化；语料零样本=结构化拒绝）。
    ZeroSize,
    /// 像素区截断（`18+idlen+w×h×bytes` 越文件尾）。
    PixelDataOverrun { need: usize, have: usize },
}

impl TgaError {
    /// 失败原因短述（审计面；沿 `InstantiateError::reason` 惯例）。
    pub fn reason(&self) -> &'static str {
        match self {
            TgaError::HeaderTooShort { .. } => "头部不足 18 字节",
            TgaError::ColorMapUnsupported { .. } => "色映射路径零证据（结构化拒绝）",
            TgaError::ImageTypeUnsupported { .. } => "非未压缩真彩 type2（结构化拒绝）",
            TgaError::BitsPerPixelUnsupported { .. } => "非 24/32bpp（结构化拒绝）",
            TgaError::ZeroSize => "零尺寸",
            TgaError::PixelDataOverrun { .. } => "像素区截断",
        }
    }
}

/// 解码未压缩真彩 TGA（imgtype==2、24/32bpp；行序按 descriptor bit5 归一）。
///
/// 转录 `FUN_6f6f0260` TGA 分支体序：头字段读→bpp 特判门→拷贝环（4 字节/
/// 像素、BGRA 恒等、bit5 行序翻转）。尾部附加字节（26 字节 TGA 2.0 footer
/// 等）按引擎面忽略——拷贝环只消费 `w×h×bytes`。
pub fn decode(data: &[u8]) -> Result<TgaImage, TgaError> {
    if data.len() < 18 {
        return Err(TgaError::HeaderTooShort { len: data.len() });
    }
    let color_map_type = data[1];
    if color_map_type != 0 {
        return Err(TgaError::ColorMapUnsupported { color_map_type });
    }
    let image_type = data[2];
    if image_type != 2 {
        return Err(TgaError::ImageTypeUnsupported { image_type });
    }
    let id_len = data[0] as usize;
    let width = u16::from_le_bytes([data[12], data[13]]);
    let height = u16::from_le_bytes([data[14], data[15]]);
    let bits = data[16];
    let descriptor = data[17];
    if width == 0 || height == 0 {
        return Err(TgaError::ZeroSize);
    }
    let bytes_per_pixel = match bits {
        24 => 3usize,
        32 => 4usize,
        _ => return Err(TgaError::BitsPerPixelUnsupported { bits }),
    };
    let (w, h) = (width as usize, height as usize);
    let src_len = w * h * bytes_per_pixel;
    let src_start = 18 + id_len;
    let have = data.len().saturating_sub(src_start);
    if have < src_len {
        return Err(TgaError::PixelDataOverrun {
            need: src_len,
            have,
        });
    }
    let src = &data[src_start..src_start + src_len];
    // bit5==0 → 自底向上：拷贝环目的行=height−1−row（E-0046 体）；bit5!=0
    // → 原序直通。行内字节序恒等（24bpp 扩展 α=0xFF 承载声明，模块头注记）。
    let flip = descriptor & 0x20 == 0;
    let mut bgra = vec![0u8; w * h * 4];
    for src_row in 0..h {
        let dst_row = if flip { h - 1 - src_row } else { src_row };
        let src_row_off = src_row * w * bytes_per_pixel;
        let dst_row_off = dst_row * w * 4;
        for x in 0..w {
            let s = src_row_off + x * bytes_per_pixel;
            let d = dst_row_off + x * 4;
            // 引擎拷贝环：dst[0..3]=src[0..3]（B,G,R 恒等）、dst[3]=α。
            bgra[d] = src[s];
            bgra[d + 1] = src[s + 1];
            bgra[d + 2] = src[s + 2];
            bgra[d + 3] = if bytes_per_pixel == 4 {
                src[s + 3]
            } else {
                0xFF
            };
        }
    }
    Ok(TgaImage {
        width,
        height,
        bgra,
    })
}
