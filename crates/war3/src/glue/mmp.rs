//! `war3map.mmp` 小地图预览图标二进制解析与 `16×16` BGRA 光栅叠加（E-0329 C4）。
//!
//! 证据：E-0329 事实④（静态探针 Q4-S1..S3 ＋ Unicorn 真字节 12 组像素对拍 Q4-TINT-0..3 / Q4-MMP-*）：
//! - `.mmp` 格式（`FUN_6f6ee3d0` → `FUN_6f6f19a0` → `FUN_6f709db0`）：
//!   `u32 version`（小端读取后忽略）+ `i32 count`（`<= 0` 直接完成）+ `count × 16B`
//!   `{ u32 icon_type, i32 x, i32 y, u32 bgra_color }`；
//! - `WorldEditArt` 5 键映射（`FUN_6f7082b0`）：`0..=4` 对应金矿/中立建筑/出生点/小中立怪/大中立怪，
//!   `icon_type > 4` 跳过；
//! - 着染（`FUN_6f63e110`）：当 `bgra_color != 0xFFFFFFFF` 时 4 通道整数乘法 `(icon_ch * color_ch) / 255`；
//! - 混合（`FUN_6f6f1720`）：`dx0 = clamp(x - 8, 0, w)`、`dy0 = clamp(y - 8, 0, h)`，遍历 `16×16` 对界内像素
//!   执行严格 IEEE-754 单精度 `f32` Alpha 混合：`a = f32(src.A) / 255.0f32`、`inv_a = 1.0f32 - a`、
//!   `dst.B/G/R = (u8)(i32)(f32(src.B/G/R) * a + f32(dst.B/G/R) * inv_a)`，目标 `dst.A` 保持不变。

/// 地图 MPQ 内小地图图标记录文件名（`FUN_6f6ee3d0` 拼 `".mmp"`）。
pub const MMP_ARCHIVE_ENTRY: &str = "war3map.mmp";

/// 5 组小地图图标贴图配置节名（`0x6fa56d64`）。
pub const MMP_WORLD_EDIT_ART_SECTION: &str = "WorldEditArt";

/// 免着染白色哨兵值（`[0x6fb6a508] == 0xFFFFFFFF`）。
pub const MMP_WHITE_COLOR: u32 = 0xFFFF_FFFF;

/// 小地图图标固定缩放尺寸（`16×16` BGRA）。
pub const MMP_ICON_DIM: usize = 16;

/// 单枚图标像素总数（`16 × 16 = 256`）。
pub const MMP_ICON_PIXELS: usize = MMP_ICON_DIM * MMP_ICON_DIM;

/// `FUN_6f7082b0` `WorldEditArt` 5 组图标键名表（下标即 `icon_type 0..=4`）。
pub const MMP_ICON_ART_KEYS: [&str; 5] = [
    "MinimapIconGold",
    "MinimapIconNeutralBuilding",
    "MinimapIconStartLoc",
    "MinimapIconCreepCampSmall",
    "MinimapIconCreepCampLarge",
];

/// 单条 `war3map.mmp` 16 字节图标记录（`MinimapPreviewIcon`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MmpIconRecord {
    pub icon_type: u32,
    pub x: i32,
    pub y: i32,
    pub bgra_color: u32,
}

/// 解析后的 `war3map.mmp` 文件结构。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MmpFile {
    pub version: u32,
    pub icons: Vec<MmpIconRecord>,
}

/// 解析 `war3map.mmp` 二进制流（精确复现 `FUN_6f709db0`：忽略 `version`，`count <= 0` 返回空列表）。
pub fn parse_mmp_bytes(raw: &[u8]) -> Option<MmpFile> {
    if raw.len() < 8 {
        return None;
    }
    let version = u32::from_le_bytes(raw[0..4].try_into().ok()?);
    let count = i32::from_le_bytes(raw[4..8].try_into().ok()?);
    if count <= 0 {
        return Some(MmpFile {
            version,
            icons: Vec::new(),
        });
    }
    let count_usize = count as usize;
    let needed = 8usize.checked_add(count_usize.checked_mul(16)?)?;
    if raw.len() < needed {
        return None;
    }
    let mut icons = Vec::with_capacity(count_usize);
    for i in 0..count_usize {
        let base = 8 + i * 16;
        let icon_type = u32::from_le_bytes(raw[base..base + 4].try_into().ok()?);
        let x = i32::from_le_bytes(raw[base + 4..base + 8].try_into().ok()?);
        let y = i32::from_le_bytes(raw[base + 8..base + 12].try_into().ok()?);
        let bgra_color = u32::from_le_bytes(raw[base + 12..base + 16].try_into().ok()?);
        icons.push(MmpIconRecord {
            icon_type,
            x,
            y,
            bgra_color,
        });
    }
    Some(MmpFile { version, icons })
}

/// 按 `icon_type` 查询 `WorldEditArt` 键名（`> 4` 返 `None`）。
pub const fn mmp_art_key(icon_type: u32) -> Option<&'static str> {
    if (icon_type as usize) < MMP_ICON_ART_KEYS.len() {
        Some(MMP_ICON_ART_KEYS[icon_type as usize])
    } else {
        None
    }
}

/// `FUN_6f63e110`：BGRA 4 通道整数乘法着染，每通道 `(icon_ch * color_ch) / 255`。
#[inline]
pub const fn tint_bgra_u32(icon_u32: u32, color_u32: u32) -> u32 {
    let b = ((icon_u32 & 0xFF) * (color_u32 & 0xFF)) / 255;
    let g = (((icon_u32 >> 8) & 0xFF) * ((color_u32 >> 8) & 0xFF)) / 255;
    let r = (((icon_u32 >> 16) & 0xFF) * ((color_u32 >> 16) & 0xFF)) / 255;
    let a = (((icon_u32 >> 24) & 0xFF) * ((color_u32 >> 24) & 0xFF)) / 255;
    (a << 24) | (r << 16) | (g << 8) | b
}

/// 单通道严格 IEEE-754 `f32` Alpha 混合＋`cvttss2si` 向零截断（`FUN_6f6f1720`）。
#[inline]
fn blend_channel_f32(src_c: u8, dst_c: u8, a: f32, inv_a: f32) -> u8 {
    let blended = (src_c as f32) * a + (dst_c as f32) * inv_a;
    (blended as i32 & 0xFF) as u8
}

/// `FUN_6f6f1720`：将 `war3map.mmp` 图标列表按 `16×16` BGRA 光栅叠加至目标小地图缓冲。
///
/// - `dst_bgra` 长度为 `width * height * 4`（小端字节序 `[B, G, R, A]`）；
/// - `icon_textures[0..5]` 为每类 `16×16` BGRA 图标缓存（`u32` 小端 `(A<<24)|(R<<16)|(G<<8)|B`）；
/// - 目标像素 `A` 通道保持不变。
pub fn overlay_mmp_icons_bgra(
    width: usize,
    height: usize,
    dst_bgra: &mut [u8],
    icons: &[MmpIconRecord],
    icon_textures: &[Option<&[u32; MMP_ICON_PIXELS]>; 5],
) {
    let expected = width.saturating_mul(height).saturating_mul(4);
    if dst_bgra.len() < expected || width == 0 || height == 0 {
        return;
    }
    let w_i32 = width as i32;
    let h_i32 = height as i32;
    for icon in icons {
        if icon.icon_type > 4 {
            continue;
        }
        let Some(tex) = icon_textures[icon.icon_type as usize] else {
            continue;
        };
        let need_tint = icon.bgra_color != MMP_WHITE_COLOR;
        let dx0 = icon.x.saturating_sub(8).clamp(0, w_i32);
        let dy0 = icon.y.saturating_sub(8).clamp(0, h_i32);
        for iy in 0..MMP_ICON_DIM {
            let dy = dy0 + iy as i32;
            if dy < 0 || dy >= h_i32 {
                continue;
            }
            for ix in 0..MMP_ICON_DIM {
                let dx = dx0 + ix as i32;
                if dx < 0 || dx >= w_i32 {
                    continue;
                }
                let mut src = tex[iy * MMP_ICON_DIM + ix];
                if need_tint {
                    src = tint_bgra_u32(src, icon.bgra_color);
                }
                let src_a = ((src >> 24) & 0xFF) as f32;
                let a = src_a / 255.0_f32;
                let inv_a = 1.0_f32 - a;
                let off = (dy as usize * width + dx as usize) * 4;
                dst_bgra[off + 1] =
                    blend_channel_f32(((src >> 8) & 0xFF) as u8, dst_bgra[off + 1], a, inv_a);
                dst_bgra[off] = blend_channel_f32((src & 0xFF) as u8, dst_bgra[off], a, inv_a);
                dst_bgra[off + 2] =
                    blend_channel_f32(((src >> 16) & 0xFF) as u8, dst_bgra[off + 2], a, inv_a);
            }
        }
    }
}
