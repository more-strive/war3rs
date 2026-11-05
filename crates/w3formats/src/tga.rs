//! TGA —— 装载屏自定义贴图的来源格式
//!
//! Warcraft III 装载屏模型引用的贴图既可以是 BLP 也可以是裸 TGA
//! （DotA v6.83d 实测：`LoadingScreen{TL,TR,BL,BR}.tga`，type=2 未压缩
//! 24 位 BGR、原点左下）。本模块只覆盖该实证语料所需的子集：
//!
//! - image_type=2（未压缩真彩）、cmap_type=0、pixel_depth ∈ {24, 32}
//! - 原点左下（descriptor bit5=0，行序倒存）与左上（bit5=1）两种行序
//! - 输出 RGBA 装进 [`crate::blp::Texture`]（通用 RGBA 图壳，不含 BLP 语义）
//!
//! RLE（type 10）与调色板变体未在语料中出现，不做——遇到即 `Err`。

use crate::blp::Texture;
use crate::{FormatError, Result};

/// TGA 头固定 18 字节，其后先跟 id_length 字节的图像 id 再是像素数据。
const HEADER_LEN: usize = 18;

pub fn parse(data: &[u8]) -> Result<Texture> {
    if data.len() < HEADER_LEN {
        return Err(FormatError::UnexpectedEof(HEADER_LEN, data.len()));
    }
    let cmap_type = data[1];
    let image_type = data[2];
    let width = u16::from_le_bytes([data[12], data[13]]) as u32;
    let height = u16::from_le_bytes([data[14], data[15]]) as u32;
    let depth = data[16] as u32;
    // bit5=1 → 原点左上（行序原样）；=0 → 原点左下（行序倒存，需翻转）
    let top_down = data[17] & 0x20 != 0;
    if cmap_type != 0 {
        return Err(FormatError::Invalid(format!(
            "TGA 调色板变体不支持（cmap_type={cmap_type}）"
        )));
    }
    if image_type != 2 {
        return Err(FormatError::Invalid(format!(
            "TGA 仅支持未压缩真彩（image_type={image_type}）"
        )));
    }
    if depth != 24 && depth != 32 {
        return Err(FormatError::Invalid(format!("TGA 位深不支持：{depth}")));
    }
    let bytes_per_px = (depth / 8) as usize;
    let stride = width as usize * bytes_per_px;
    let px_len = stride * height as usize;
    let start = HEADER_LEN + data[0] as usize;
    let px = data
        .get(start..start + px_len)
        .ok_or_else(|| FormatError::UnexpectedEof(px_len, data.len().saturating_sub(start)))?;
    let mut rgba = vec![0u8; width as usize * height as usize * 4];
    for row in 0..height as usize {
        // 目标行：top_down 原样；bottom-up 时源行倒序读
        let src = if top_down {
            row
        } else {
            height as usize - 1 - row
        };
        for col in 0..width as usize {
            let s = src * stride + col * bytes_per_px;
            let d = (row * width as usize + col) * 4;
            rgba[d] = px[s + 2]; // BGR → RGB
            rgba[d + 1] = px[s + 1];
            rgba[d + 2] = px[s];
            rgba[d + 3] = if depth == 32 { px[s + 3] } else { 0xFF };
        }
    }
    Ok(Texture {
        width,
        height,
        rgba,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 拼一张 w×h 的 type=2 TGA（bottom-up 行序）。
    fn tga(w: u16, h: u16, depth: u8, px: &[u8], top_down: bool) -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(&[0, 0, 2]); // id_len=0, cmap=0, type=2
        b.extend_from_slice(&[0; 5]); // cmap spec（首项索引 2B + 长度 2B + 项位深 1B）
        b.extend_from_slice(&0u16.to_le_bytes()); // x_origin
        b.extend_from_slice(&0u16.to_le_bytes()); // y_origin
        b.extend_from_slice(&w.to_le_bytes());
        b.extend_from_slice(&h.to_le_bytes());
        b.push(depth);
        b.push(if top_down { 0x20 } else { 0x00 });
        b.extend_from_slice(px);
        b
    }

    #[test]
    fn bottom_up_24bit_flips_rows_and_swaps_bgr() {
        // 1×2：源行序（文件内）先红后蓝；bottom-up → 输出顶行蓝、底行红
        let data = tga(1, 2, 24, &[0, 0, 255, 255, 0, 0], false);
        let t = parse(&data).unwrap();
        assert_eq!((t.width, t.height), (1, 2));
        assert_eq!(t.rgba, vec![0, 0, 255, 255, 255, 0, 0, 255]);
    }

    #[test]
    fn top_down_32bit_keeps_row_order_and_alpha() {
        let data = tga(1, 2, 32, &[1, 2, 3, 0x80, 4, 5, 6, 0x40], true);
        let t = parse(&data).unwrap();
        assert_eq!(t.rgba, vec![3, 2, 1, 0x80, 6, 5, 4, 0x40]);
    }

    #[test]
    fn rejects_rle_and_palette() {
        let mut rle = tga(1, 1, 24, &[0; 3], false);
        rle[2] = 10;
        assert!(parse(&rle).is_err());
        let mut pal = tga(1, 1, 24, &[0; 3], false);
        pal[1] = 1;
        assert!(parse(&pal).is_err());
    }

    #[test]
    fn truncated_pixels_error() {
        let data = tga(2, 2, 24, &[0; 5], false); // 需要 12 字节只给 5
        assert!(parse(&data).is_err());
    }
}
