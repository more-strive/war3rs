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
//!
//! 2026-12-08 R126 消费（菜单台账第 126 轮，纯消费零 REA job）：追加 `[WorldEditArt]` 五键贴图名候选
//! 后缀规则（[`art_texture_candidates`]，`FUN_6f6fe6d0` 后缀表 `0x6fa53854` 序，E-0252⑤2）与
//! `16×16` BGRA 图标缓存态承载 [`MinimapIconArt`]／[`MinimapIconArtCache`]（`FUN_6f7082b0` 定性面、
//! 缓存域 `0x6fbeda10[0..4]`，E-0329④）。**缩放滤波体级仍未取证**：源尺寸 ≠ `16×16` 的键以
//! [`MinimapIconArt::PendingScaling`] 结构化挂起，不猜滤波器（未决交独立取证窗）。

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

/// 图标缓存槽边长（`FUN_6f7082b0` 定性「缩放到 `16×16` BGRA 缓存至 `0x6fbeda10[0..4]`」；
/// 缓存域恒 `16×16`，与 [`MMP_ICON_DIM`] 同值——分开命名以标明「缓存槽」而非「记录步长」）。
pub const MMP_ICON_SLOT_DIM: usize = MMP_ICON_DIM;

/// `FUN_6f6fe6d0` 图像装载后缀表（`0x6fa53854 = {".tga", ".blp"}`；E-0252⑤2）：
/// `.tga` 先试、`.blp` 后试。`[WorldEditArt]` 值串无扩展名时按此序补后缀。
pub const TEX_SUFFIX_ORDER: [&str; 2] = [".tga", ".blp"];

/// `[WorldEditArt]` 值串 → 待试贴图成员名（已带 `.tga`/`.blp` 后缀则原样单候选）。
pub fn art_texture_candidates(value: &str) -> Vec<String> {
    let lower = value.to_ascii_lowercase();
    if TEX_SUFFIX_ORDER.iter().any(|s| lower.ends_with(s)) {
        return vec![value.to_string()];
    }
    TEX_SUFFIX_ORDER
        .iter()
        .map(|s| format!("{value}{s}"))
        .collect()
}

/// 单键图标不可用原因（结构化记录，供审计行与断言；不猜替代贴图）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconArtAbsent {
    /// 键在该配置档缺席。
    KeyAbsent,
    /// 键命中但所有后缀候选成员在生效链均不可读。
    MemberUnreadable,
    /// 成员可读但图像解码失败。
    DecodeFailed,
}

impl IconArtAbsent {
    pub fn reason(&self) -> &'static str {
        match self {
            Self::KeyAbsent => "key-absent",
            Self::MemberUnreadable => "member-unreadable",
            Self::DecodeFailed => "decode-failed",
        }
    }
}

/// 单键 `WorldEditArt` 小地图图标装载态（`FUN_6f7082b0`；缓存槽 `0x6fbeda10[0..4]`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MinimapIconArt {
    /// 源尺寸恰 `16×16`（恒等装载；像素域＝`u32` 小端 `(A<<24)|(R<<16)|(G<<8)|B`）。
    Loaded {
        member: String,
        pixels: Box<[u32; MMP_ICON_PIXELS]>,
    },
    /// 源尺寸 ≠ `16×16`：缩放滤波体级未取证 ⇒ 结构化挂起（不猜滤波器）。
    PendingScaling {
        member: String,
        width: u32,
        height: u32,
    },
    /// 不可用（键缺席／成员不可读／解码失败）。
    Absent {
        member: Option<String>,
        reason: IconArtAbsent,
    },
}

impl MinimapIconArt {
    /// 由已解码 BGRA 字节（`width*height*4`，行主序自顶向下）构造装载态：
    /// 仅 `16×16` 走恒等装载，其余尺寸挂起；字节长度不符＝解码失败面。
    pub fn from_source_bgra(member: &str, width: u32, height: u32, bgra: &[u8]) -> MinimapIconArt {
        if width == 0 || height == 0 || bgra.len() != (width as usize) * (height as usize) * 4 {
            return MinimapIconArt::Absent {
                member: Some(member.to_string()),
                reason: IconArtAbsent::DecodeFailed,
            };
        }
        if width as usize != MMP_ICON_SLOT_DIM || height as usize != MMP_ICON_SLOT_DIM {
            return MinimapIconArt::PendingScaling {
                member: member.to_string(),
                width,
                height,
            };
        }
        let mut pixels = Box::new([0u32; MMP_ICON_PIXELS]);
        for (i, px) in bgra.chunks_exact(4).enumerate() {
            pixels[i] = u32::from_le_bytes([px[0], px[1], px[2], px[3]]);
        }
        MinimapIconArt::Loaded {
            member: member.to_string(),
            pixels,
        }
    }

    /// 归档成员名（装载/挂起态有值）。
    pub fn member(&self) -> Option<&str> {
        match self {
            Self::Loaded { member, .. } | Self::PendingScaling { member, .. } => Some(member),
            Self::Absent { member, .. } => member.as_deref(),
        }
    }

    /// 缓存槽像素（仅恒等装载态可用）。
    pub fn pixels(&self) -> Option<&[u32; MMP_ICON_PIXELS]> {
        match self {
            Self::Loaded { pixels, .. } => Some(&**pixels),
            _ => None,
        }
    }
}

/// `WorldEditArt` 五键图标缓存（`0x6fbeda10[0..4]`；下标＝`icon_type`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MinimapIconArtCache {
    pub slots: [MinimapIconArt; 5],
}

impl Default for MinimapIconArtCache {
    fn default() -> Self {
        Self::empty()
    }
}

impl MinimapIconArtCache {
    /// 全键缺席的空缓存（未装载配置/未命中档的显式初始态）。
    pub fn empty() -> Self {
        Self {
            slots: [
                MinimapIconArt::Absent {
                    member: None,
                    reason: IconArtAbsent::KeyAbsent,
                },
                MinimapIconArt::Absent {
                    member: None,
                    reason: IconArtAbsent::KeyAbsent,
                },
                MinimapIconArt::Absent {
                    member: None,
                    reason: IconArtAbsent::KeyAbsent,
                },
                MinimapIconArt::Absent {
                    member: None,
                    reason: IconArtAbsent::KeyAbsent,
                },
                MinimapIconArt::Absent {
                    member: None,
                    reason: IconArtAbsent::KeyAbsent,
                },
            ],
        }
    }

    /// 按 `icon_type` 取槽（`> 4` 越界＝`None`，与 `FUN_6f6f1720` 跳过同域）。
    pub fn slot(&self, icon_type: u32) -> Option<&MinimapIconArt> {
        self.slots.get(icon_type as usize)
    }

    /// 合成函数输入形（`FUN_6f6f1720` 的 5 槽贴图表）。
    pub fn textures(&self) -> [Option<&[u32; MMP_ICON_PIXELS]>; 5] {
        [
            self.slots[0].pixels(),
            self.slots[1].pixels(),
            self.slots[2].pixels(),
            self.slots[3].pixels(),
            self.slots[4].pixels(),
        ]
    }

    /// 恒等装载槽数（可叠图标类数）。
    pub fn loaded_count(&self) -> usize {
        self.slots.iter().filter(|s| s.pixels().is_some()).count()
    }

    /// 挂起缩放槽数（源尺寸 ≠ 16×16；未决证据面）。
    pub fn pending_scaling_count(&self) -> usize {
        self.slots
            .iter()
            .filter(|s| matches!(s, MinimapIconArt::PendingScaling { .. }))
            .count()
    }
}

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
