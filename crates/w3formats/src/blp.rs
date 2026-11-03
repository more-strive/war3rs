//! BLP1 —— Warcraft III 贴图容器（单位美术资源的来源）
//!
//! 头部布局按 TFT 1.26 安装实测反推（`w3cli` 的真档测试守着它）：
//!
//! ```text
//! 0x00 "BLP1"          0x04 存储：0=JPEG，1=调色板
//! 0x08 alpha 标志      0x0C 宽      0x10 高
//! 0x14 ？（实测 1..7，不影响解码）   0x18 has_mips
//! 0x1C mip 偏移[16]    0x5C mip 长度[16]
//! ```
//!
//! - **调色板变体**：0x9C 起 256×BGRA 调色板；每 mip = `w*h` 索引字节，
//!   若长度富余则索引后跟 `w*h` 逐像素 alpha。
//! - **JPEG 变体**：0xA0 到 `offsets[0]` 之间是**共享表区**（SOI/APP0/DQT/DHT，
//!   量化和哈夫曼表全在这里；TFT 实测 DHT 之后还有一段清零的 SOF 占位填充）。
//!   每 mip 自带真实帧头（从 SOF 长度字节起）再接 SOS 起的熵流与 EOI——
//!   完整 JPEG = 表区 ++ mip 数据。各 mip 复用同一份表，是 BLP 的省字节设计，
//!   解码端拼回去即可，无需自己补表。
//!
//! mip 尺寸逐级减半（w,h 向下取整）；本模块只解码指定 mip，不假设层级数量。

use crate::{FormatError, Reader, Result};

/// JPEG 变体的共享头就固定从 0xA0 开始（0x5C + 16×4 = 调色板/长度表结束处）
const JPEG_HEADER_OFF: usize = 0xA0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlpStorage {
    Jpeg,
    Palette,
}

/// 解析后的 BLP：持有原始数据，按需解码 mip
#[derive(Debug, Clone)]
pub struct Blp<'a> {
    pub storage: BlpStorage,
    pub width: u32,
    pub height: u32,
    mip_offsets: [u32; 16],
    mip_sizes: [u32; 16],
    data: &'a [u8],
}

/// 解码出的贴图：RGBA8，行主序，自顶向下
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Texture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Texture {
    fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            rgba: vec![0; (width * height * 4) as usize],
        }
    }
}

impl<'a> Blp<'a> {
    pub fn parse(data: &'a [u8]) -> Result<Self> {
        let mut r = Reader::new(data);
        r.expect_magic(b"BLP1", "BLP1")?;
        let storage = match r.u32()? {
            0 => BlpStorage::Jpeg,
            1 => BlpStorage::Palette,
            v => {
                return Err(FormatError::UnsupportedVersion(
                    v,
                    "BLP1 存储类型应为 0(JPEG)/1(调色板)",
                ))
            }
        };
        let _alpha_flag = r.u32()?;
        let width = r.u32()?;
        let height = r.u32()?;
        let _unknown = r.u32()?; // 实测 1..7；不参与解码
        let _has_mips = r.u32()?;
        let mut mip_offsets = [0u32; 16];
        let mut mip_sizes = [0u32; 16];
        for o in &mut mip_offsets {
            *o = r.u32()?;
        }
        for s in &mut mip_sizes {
            *s = r.u32()?;
        }
        if width == 0 || height == 0 || width > 4096 || height > 4096 {
            return Err(FormatError::Invalid(format!(
                "贴图尺寸超界：{width}x{height}（允许 1..=4096）"
            )));
        }
        let end = data.len() as u64;
        for (i, (&o, &s)) in mip_offsets.iter().zip(&mip_sizes).enumerate() {
            if s == 0 {
                continue;
            }
            if o as u64 + s as u64 > end {
                return Err(FormatError::Invalid(format!(
                    "mip{i} 越界：{o}+{s} > {end}"
                )));
            }
        }
        Ok(Self {
            storage,
            width,
            height,
            mip_offsets,
            mip_sizes,
            data,
        })
    }

    /// 实际存在的 mip 数（长度非零项；JPEG 变体首项必在，否则结构不成立）
    pub fn mip_count(&self) -> usize {
        self.mip_sizes.iter().filter(|&&s| s > 0).count()
    }

    fn mip_dim(&self, mip: usize) -> (u32, u32) {
        let s = 1u32 << mip;
        (self.width / s, self.height / s)
    }

    fn mip_bytes(&self, mip: usize) -> Option<&'a [u8]> {
        let (o, s) = (self.mip_offsets[mip] as usize, self.mip_sizes[mip] as usize);
        (s > 0).then(|| &self.data[o..o + s])
    }

    /// 解码指定 mip（0 = 最高分辨率）为 RGBA8
    pub fn decode(&self, mip: usize) -> Result<Texture> {
        if mip >= 16 || self.mip_sizes.get(mip).is_none_or(|&s| s == 0) {
            return Err(FormatError::Invalid(format!("mip{mip} 不存在")));
        }
        match self.storage {
            BlpStorage::Palette => self.decode_palette(mip),
            BlpStorage::Jpeg => self.decode_jpeg(mip),
        }
    }

    /// 调色板变体：索引查 BGRA 调色板；mip 尾部若有 `w*h` 字节则作逐像素 alpha
    fn decode_palette(&self, mip: usize) -> Result<Texture> {
        const PALETTE_OFF: usize = 0x9C;
        let palette =
            self.data
                .get(PALETTE_OFF..PALETTE_OFF + 1024)
                .ok_or(FormatError::UnexpectedEof(
                    1024,
                    self.data.len() - PALETTE_OFF,
                ))?;
        let raw = self.mip_bytes(mip).expect("decode 已校验 mip 存在");
        let (w, h) = self.mip_dim(mip);
        let n = (w * h) as usize;
        let idx = raw.get(..n).ok_or_else(|| {
            FormatError::Invalid(format!("mip{mip} 索引不足：{} < {n}", raw.len()))
        })?;
        let alpha = (raw.len() >= n * 2).then(|| &raw[n..n * 2]);
        let mut tex = Texture::new(w, h);
        for (px, (&i, out)) in idx.iter().zip(tex.rgba.as_chunks_mut::<4>().0).enumerate() {
            let e = &palette[i as usize * 4..i as usize * 4 + 4]; // B G R A
            out[0] = e[2];
            out[1] = e[1];
            out[2] = e[0];
            out[3] = alpha.map_or(e[3], |a| a[px]);
        }
        Ok(tex)
    }

    /// JPEG 变体的表区：0xA0 起按段结构走到第一个 SOF 标记（标记本身保留）。
    ///
    /// TFT 图标实测（BTNTreeOfEternity 等）：SOI/APP0/COM/DQT×2/DHT 之后是
    /// **清零的 SOF 占位**（`ff c0 00 00` + 一段全零填到 offsets[0]），各 mip
    /// 数据以"SOF 长度字节"开头、自带真实的帧头与尺寸——拼装时跳过占位零，
    /// 让 mip 的真 SOF 载荷直接接在表区的 `ff c0` 后面。
    /// 段结构对不上时退回整段（老编码器可能把表区恰好写到 offsets[0]）
    fn jpeg_tables(&self) -> &'a [u8] {
        let off0 = self.mip_offsets[0] as usize;
        let mut p = JPEG_HEADER_OFF;
        while p + 4 <= off0 && self.data[p] == 0xff {
            let m = self.data[p + 1];
            if m == 0xd8 || m == 0x01 || (0xd0..=0xd7).contains(&m) {
                p += 2; // 无长度段（SOI/RSTn）
            } else if matches!(m, 0xc0..=0xcf) && !matches!(m, 0xc4 | 0xc8 | 0xcc) {
                return &self.data[JPEG_HEADER_OFF..p + 2]; // SOF 族：表区到标记为止
            } else {
                let len = u16::from_be_bytes([self.data[p + 2], self.data[p + 3]]) as usize;
                p += 2 + len; // APPn/COM/DQT/DHT：按长度跳过
            }
        }
        &self.data[JPEG_HEADER_OFF..off0]
    }

    /// 按段走完整 JPEG 找第一个 SOF，返回分量数；走不通（熵流/截断）返回 None。
    /// 4 分量 = B/G/R/A 原始平面（见 [`Self::decode_jpeg`]）
    fn jpeg_sof_components(jpeg: &[u8]) -> Option<u8> {
        let mut p = 2; // 跳过 SOI
        while p + 4 <= jpeg.len() {
            if jpeg[p] != 0xff {
                return None; // 段序列走不下去了：非标准排布
            }
            let m = jpeg[p + 1];
            if m == 0xd8 || m == 0x01 || (0xd0..=0xd7).contains(&m) {
                p += 2; // 无长度段（SOI/RSTn）
            } else if matches!(m, 0xc0..=0xcf) && !matches!(m, 0xc4 | 0xc8 | 0xcc) {
                return jpeg.get(p + 9).copied(); // SOF 载荷：长度2+精度1+高2+宽2 → 分量
            } else {
                let len = u16::from_be_bytes([jpeg[p + 2], jpeg[p + 3]]) as usize;
                p += 2 + len; // APPn/COM/DQT/DHT/SOS：按长度跳过
            }
        }
        None
    }

    /// JPEG 变体：共享表区 ++ mip 数据拼成完整 JPEG 再解。
    /// mip 尾部若跟 `w*h` 字节（EOI 之后），作逐像素 alpha
    fn decode_jpeg(&self, mip: usize) -> Result<Texture> {
        let off0 = self.mip_offsets[0] as usize;
        if off0 < JPEG_HEADER_OFF || off0 > self.data.len() {
            return Err(FormatError::Invalid(format!(
                "共享 JPEG 头区间不成立：offsets[0] = {off0}"
            )));
        }
        let shared = self.jpeg_tables();
        let raw = self.mip_bytes(mip).expect("decode 已校验 mip 存在");
        let mut jpeg = Vec::with_capacity(shared.len() + raw.len());
        jpeg.extend_from_slice(shared);
        jpeg.extend_from_slice(raw);

        // JPEG 熵流里 FF 后只允许 00 填充或真标记，从尾部找 EOI 最稳
        let eoi = jpeg
            .windows(2)
            .rposition(|w| w == [0xff, 0xd9])
            .ok_or_else(|| FormatError::Invalid("JPEG 变体内找不到 EOI".into()))?;
        let jpeg_len = eoi + 2;
        let (w, h) = self.mip_dim(mip);
        let alpha_src = raw
            .get(jpeg_len - shared.len()..)
            .filter(|rest| rest.len() >= (w * h) as usize)
            .map(|rest| &rest[..(w * h) as usize]);

        // 4 分量 JPEG（TFT 地形贴图全是）：四个平面就是贴图的 B/G/R/A 原始
        // 通道，**不做任何色彩变换**。证据链：实测 SOF 分量 ID 1..4、全部
        // 1x1 采样、共享表区无 APP14 Adobe 标记（任何标准解码器都无从判断
        // 色彩空间，只能瞎猜——猜 CMYK 走油墨模型 = 暗部死黑，猜 YCCK 做
        // 反变换 = 品红错色，即此前两次失败的来源）；社区参考实现
        // BLPConverter 用 libjpeg 的 JPEG_CMYK 原样吐平面并按存储序
        // [0]→B [1]→G [2]→R [3]→A 重排。zune 的等价物 = 请求 CMYK 输出。
        let four_comp = Self::jpeg_sof_components(&jpeg[..jpeg_len]) == Some(4);
        let mut dec = if four_comp {
            use zune_jpeg::zune_core::{colorspace::ColorSpace, options::DecoderOptions};
            let opts = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::CMYK);
            zune_jpeg::JpegDecoder::new_with_options(&jpeg[..jpeg_len], opts)
        } else {
            zune_jpeg::JpegDecoder::new(&jpeg[..jpeg_len])
        };
        let pixels = dec
            .decode()
            .map_err(|e| FormatError::Invalid(format!("JPEG 解码失败：{e:?}")))?;
        let bpp = match pixels.len() / (w * h) as usize {
            3 => 3,              // RGB（按钮图标、皮肤贴图的常态）
            1 => 1,              // 灰度
            4 if four_comp => 4, // B/G/R/A 原始平面
            other => {
                return Err(FormatError::Invalid(format!(
                    "JPEG 输出每像素 {other} 字节，无法解释"
                )))
            }
        };
        // 第四平面恒定（制作工具常把它整面填 0x00 或 0xFF，两者都表示
        // "从没写过 alpha"）→ 视为不透明；真正有变化的才当 alpha 用
        let alpha_flat = bpp == 4
            && pixels
                .as_chunks::<4>()
                .0
                .first()
                .is_some_and(|p| pixels.as_chunks::<4>().0.iter().all(|q| q[3] == p[3]));
        let mut tex = Texture::new(w, h);
        for (px, (src, out)) in pixels
            .chunks_exact(bpp)
            .zip(tex.rgba.as_chunks_mut::<4>().0)
            .enumerate()
        {
            match bpp {
                1 => {
                    out[..3].copy_from_slice(&[src[0]; 3]); // 灰度复制三通道
                    out[3] = 255;
                }
                3 => {
                    out[..3].copy_from_slice(&src[..3]);
                    out[3] = 255;
                }
                _ => {
                    out[0] = src[2]; // R ← 第 3 平面
                    out[1] = src[1]; // G ← 第 2 平面
                    out[2] = src[0]; // B ← 第 1 平面
                    out[3] = if alpha_flat { 255 } else { src[3] };
                }
            }
            if let Some(a) = alpha_src {
                out[3] = a[px]; // mip 尾部逐像素 alpha 优先于平面
            }
        }
        Ok(tex)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 手搓一张 2×2 调色板 BLP：4 色调色板 + 索引 + 逐像素 alpha
    #[test]
    fn palette_blp_decodes_with_per_pixel_alpha() {
        let mut b = Vec::new();
        b.extend_from_slice(b"BLP1");
        b.extend_from_slice(&1u32.to_le_bytes()); // 调色板
        b.extend_from_slice(&8u32.to_le_bytes()); // alpha 标志
        b.extend_from_slice(&2u32.to_le_bytes()); // w
        b.extend_from_slice(&2u32.to_le_bytes()); // h
        b.extend_from_slice(&1u32.to_le_bytes()); // 未知
        b.extend_from_slice(&1u32.to_le_bytes()); // has_mips
        let body_off = 0x1C + 16 * 8; // 两张表之后直接放调色板（0x9C）
        b.extend_from_slice(&(body_off as u32 + 1024).to_le_bytes()); // offsets[0]
        b.extend_from_slice(&[0; 15 * 4]); // 其余 offsets
        b.extend_from_slice(&8u32.to_le_bytes()); // sizes[0] = 4 索引 + 4 alpha
        b.extend_from_slice(&[0; 15 * 4]); // 其余 sizes
        assert_eq!(b.len(), 0x9C);
        for (bb, gg, rr, aa) in [
            (1, 2, 3, 255),
            (4, 5, 6, 255),
            (7, 8, 9, 255),
            (10, 11, 12, 255),
        ] {
            b.extend_from_slice(&[bb, gg, rr, aa]); // BGRA
        }
        b.extend_from_slice(&[192; 1008]); // 调色板凑满 256 项（前 4 项已占 16 B）
        b.extend_from_slice(&[0, 1, 2, 3]); // 索引
        b.extend_from_slice(&[255, 128, 64, 0]); // alpha

        let blp = Blp::parse(&b).unwrap();
        assert_eq!((blp.width, blp.height), (2, 2));
        assert_eq!(blp.mip_count(), 1);
        let t = blp.decode(0).unwrap();
        assert_eq!(t.width, 2);
        assert_eq!(
            t.rgba,
            vec![3, 2, 1, 255, 6, 5, 4, 128, 9, 8, 7, 64, 12, 11, 10, 0]
        );
    }

    #[test]
    fn palette_alpha_defaults_to_palette_entry_when_absent() {
        let mut b = Vec::new();
        b.extend_from_slice(b"BLP1");
        b.extend_from_slice(&1u32.to_le_bytes());
        b.extend_from_slice(&0u32.to_le_bytes());
        b.extend_from_slice(&1u32.to_le_bytes()); // 1×1
        b.extend_from_slice(&1u32.to_le_bytes());
        b.extend_from_slice(&1u32.to_le_bytes());
        b.extend_from_slice(&1u32.to_le_bytes());
        let body_off = 0x9C + 1024;
        b.extend_from_slice(&(body_off as u32).to_le_bytes());
        b.extend_from_slice(&[0; 15 * 4]); // 其余 offsets
        b.extend_from_slice(&1u32.to_le_bytes()); // 只有 1 字节索引，无 alpha
        b.extend_from_slice(&[0; 15 * 4]); // 其余 sizes
        b.extend_from_slice(&[0, 0, 0, 77]); // 调色板 0 号：黑、A=77
        b.extend_from_slice(&[192; 1020]);
        b.push(0); // 索引 0

        let t = Blp::parse(&b).unwrap().decode(0).unwrap();
        assert_eq!(t.rgba, vec![0, 0, 0, 77], "无 alpha 尾巴时用调色板项的 A");
    }

    #[test]
    fn rejects_bad_magic_storage_and_out_of_range_mip() {
        assert!(Blp::parse(b"BLP2\0\0\0\0").is_err(), "魔数");
        let mut b = Vec::new();
        b.extend_from_slice(b"BLP1");
        b.extend_from_slice(&9u32.to_le_bytes());
        let _ = Blp::parse(&b).map(|_| ()).unwrap_err(); // 存储类型 9

        let mut b = Vec::new();
        b.extend_from_slice(b"BLP1");
        b.extend_from_slice(&1u32.to_le_bytes());
        b.extend_from_slice(&0u32.to_le_bytes());
        b.extend_from_slice(&1u32.to_le_bytes());
        b.extend_from_slice(&1u32.to_le_bytes());
        b.extend_from_slice(&1u32.to_le_bytes());
        b.extend_from_slice(&1u32.to_le_bytes());
        b.extend_from_slice(&9999u32.to_le_bytes()); // offsets[0] 越界
        b.extend_from_slice(&[0; 15 * 4]); // 其余 offsets
        b.extend_from_slice(&1u32.to_le_bytes()); // sizes[0]
        b.extend_from_slice(&[0; 15 * 4]); // 其余 sizes
        assert!(Blp::parse(&b).is_err(), "mip 越界应拒");

        {
            let mut ok = b.clone();
            ok[0x1C..0x20].copy_from_slice(&((0x9C + 1024) as u32).to_le_bytes());
            ok.extend_from_slice(&[0; 1024]);
            ok.push(0);
            let blp = Blp::parse(&ok).unwrap();
            assert!(blp.decode(1).is_err(), "mip1 不存在");
            assert!(blp.decode(16).is_err(), "mip 下标越界");
        }
    }
}
