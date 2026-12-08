//! 屏 9 `CMapInfoPane::MinimapImage` 装载体：地图归档真图解码 ＋ `war3map.mmp` 图标叠栅
//! ＋ `WorldEditArt` 五键 `16×16` BGRA 图标缓存（E-0321③ Q3／E-0329④ Q4；2026-12-08 R126）。
//!
//! # 证据契约
//!
//! - **四路与站序**（E-0321③ Q3-E3..E6＋E-0169 增补站址）：`path==NULL` → 清贴图
//!   （`FUN_6f0a3a10(0,-1,0)`）；`.w3i flags&1`（`MAP_HIDE_MINIMAP`，结构 `+0x440`）或
//!   `force_unknown` → 跳预览落占位 `Minimap-Unknown.blp`（`0x6f975d14`）；否则装载链；
//!   全部失败 → 占位（E-0321③ 3 字面）。
//! - **候选链**（E-0321③ Q3-S2 常量＋E-0252⑤ 体级）：Preview 支 `war3map`+`Preview.tga`
//!   （`0x6fa56d7c`）先于 Map 支 `war3map`+`Map.tga`（`0x6fa56d74`）；两支共用装载器
//!   `FUN_6f6fe6d0` 后缀循环 `{".tga",".blp"}`（`0x6fa53854`）⇒ 候选序见
//!   [`MINIMAP_PREVIEW_CANDIDATES`]。**.tga 先试 .blp 后试**（E-0252⑤3 定谳）。
//! - **`.mmp` 条件**（E-0252⑤1 链序＋E-0321③ 3）：`FUN_6f6ee3d0` 只挂在 Preview 支的失败
//!   回退族（`FUN_6f6f0640→FUN_6f6ef6b0→FUN_6f6ee3d0`）内 ⇒ 本面「Map 底图支叠 `.mmp`、
//!   Preview 命中不叠」（[`minimap_entry_overlays_mmp`]）。支旗==0 直通支（世界装载侧）不在本面。
//! - **`.mmp` 光栅**（E-0329④）：复用 [`crate::glue::mmp::parse_mmp_bytes`] 与
//!   [`crate::glue::mmp::overlay_mmp_icons_bgra`]（`(icon*color)/255` 着染、`clamp(coord-8,0,dim)`、
//!   严格 f32 Alpha 混合且保 `dst.A`；12 组真字节向量在 `menu_sp_closure_e0329` T4 在案）。
//! - **图标源**（E-0329④ Q4-S2＋E-0321③ Q3-S1）：`WorldEditArt` 五键 → `[WorldEditArt]` 节
//!   （本机语料解析：仅 `UI\WorldEditData.txt` 含本节）→ 贴图名 → 生效链成员 → BLP/TGA 解码。
//!   缓存槽恒 `16×16`；源尺寸 ≠16×16 的键＝[`crate::glue::mmp::MinimapIconArt::PendingScaling`]
//!   结构化挂起（`FUN_6f7082b0` 缩放滤波体级未取证，不猜滤波器）。
//! - **通道域（两域显式分立）**：叠加域＝BGRA 8bit/通道（TGA 解码产物 `TgaImage.bgra`
//!   〔E-0046 域〕与 BLP `Pixels::Bgra` 同域直通；`U16`〔Rgb555/Argb4444/Rgb565〕经
//!   [`crate::render::rgba8_payload`]（E-0057 位复制扩展单源）得 RGBA 后仅换 R/B 落 BGRA），
//!   与 [`crate::glue::mmp::overlay_mmp_icons_bgra`] 的输入/输出同形；上传域＝RGBA8
//!   （[`crate::render::texture::bgra_to_rgba`] 逐像素重排，E-0112 事实① `FUN_6f0eb9b0`
//!   32bpp 支路＋上传格式 `0x1908 = GL_RGBA`）——合成期一次换算，见
//!   [`MinimapBitmap::payload`]。
//!
//! # 未决（不猜）
//!
//! ① 「读成功但解码失败」是否等同「装载失败」：证据只到引擎装载器返 null 粒度（产品按同一
//! 续走支承载）；② `FUN_6f7082b0` `16×16` 缩放滤波体级＝独立取证窗；③ `[WorldEditArt]` 键在
//! 3 档运行时配置中的合并优先级（本机语料仅 `WorldEditData.txt` 命中，路径未触发）。

use std::path::Path;
use std::sync::Arc;

use crate::blp::Pixels;
use crate::glue::mapinfo::{
    minimap_entry_overlays_mmp, MAP_FLAG_HIDE_MINIMAP, MINIMAP_PREVIEW_CANDIDATES,
    MINIMAP_UNKNOWN_TEX,
};
use crate::glue::mmp::{
    art_texture_candidates, overlay_mmp_icons_bgra, parse_mmp_bytes, IconArtAbsent, MinimapIconArt,
    MinimapIconArtCache, MMP_ARCHIVE_ENTRY, MMP_ICON_ART_KEYS,
};
use crate::mpq::chain::ArchiveChain;
use crate::render::texture::rgba8_payload;

/// 已解码小地图贴图的载荷缓存键前缀（`mapminimap://<entry>/<w>x<h>/<crc32>`；
/// 渲染载荷缓存按此键插入解码产物，quad 以同键引用——贴图身份断言锚）。
pub const MINIMAP_TEXTURE_KEY_PREFIX: &str = "mapminimap://";

/// 已解码小地图贴图（`MinimapImage` 装配产物；`bgra`＝叠加域、`payload`＝上传域）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MinimapBitmap {
    /// 命中的归档成员名（[`MINIMAP_PREVIEW_CANDIDATES`] 之一）。
    pub entry: &'static str,
    pub width: u32,
    pub height: u32,
    /// BGRA 字节（`width*height*4`）——**叠加域**（[`overlay_mmp_icons_bgra`] 的输入/输出域），
    /// 已在 Map 底图支叠过 `.mmp`。
    pub bgra: Arc<Vec<u8>>,
    /// RGBA 字节——**上传域**（渲染载荷缓存/`Rgba8Unorm` 直传；E-0112 事实①
    /// `FUN_6f0eb9b0` 32bpp 支路＝BGRA→RGBA 逐像素重排，见 [`crate::render::texture::bgra_to_rgba`]）。
    /// 与 `bgra` 同内容异通道序，合成期一次换算。
    pub payload: Arc<Vec<u8>>,
    /// `war3map.mmp` 记录总数（未读/未叠加＝0）。
    pub mmp_records: usize,
    /// 实际参与叠加的记录数（`icon_type<=4` 且该槽有 `16×16` 贴图）。
    pub mmp_applied: usize,
    /// 是否走过 `.mmp` 叠加支（Map 底图支＝`true`）。
    pub mmp_overlaid: bool,
}

impl MinimapBitmap {
    /// 贴图身份键（内容相关：条目名＋尺寸＋BGRA 载荷 `crc32`）。
    pub fn texture_key(&self) -> String {
        format!(
            "{MINIMAP_TEXTURE_KEY_PREFIX}{}/{}x{}/{:08x}",
            self.entry,
            self.width,
            self.height,
            crate::save::crc32(&self.bgra)
        )
    }
}

/// `FUN_6f294f60` 四路产物（屏 9 装载体结果）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum MinimapImageSource {
    /// `path == None`（或空串）⇒ `FUN_6f0a3a10(0,-1,0)` 清贴图：零叠层。
    #[default]
    Cleared,
    /// 隐藏／强制未知／全候选装载失败 ⇒ 占位 `Minimap-Unknown.blp`。
    Placeholder(&'static str),
    /// 归档内真图解码成功（Map 底图支已叠 `.mmp`）。
    Decoded(Arc<MinimapBitmap>),
}

impl MinimapImageSource {
    /// 占位贴图路径（`Placeholder` 支）。
    pub fn placeholder_tex(&self) -> Option<&'static str> {
        match self {
            Self::Placeholder(tex) => Some(*tex),
            _ => None,
        }
    }

    /// 解码产物（`Decoded` 支）。
    pub fn decoded(&self) -> Option<&MinimapBitmap> {
        match self {
            Self::Decoded(b) => Some(b),
            _ => None,
        }
    }
}

/// 解码失败原因（每变体锚定证据面；结构化拒绝＝未证路径不猜）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MinimapDecodeError {
    /// 条目名既非 `.tga` 也非 `.blp`（装载器只按后缀表 `{".tga",".blp"}` 试，E-0252⑤2）。
    UnsupportedEntry(String),
    /// TGA 解码拒绝（E-0046 域结构化错误）。
    Tga(crate::tga::TgaError),
    /// BLP 解码失败（`blp::BlpError` 显示形）。
    Blp(String),
    /// 解码产物转 BGRA 载荷失败（`render::rgba8_payload` 结构化错误显示形）。
    Upload(String),
    /// 载荷字节数与 `w*h*4` 不符（解码产物退化）。
    PixelSize {
        width: u32,
        height: u32,
        bytes: usize,
    },
}

impl std::fmt::Display for MinimapDecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedEntry(e) => write!(f, "unsupported minimap entry {e}"),
            Self::Tga(e) => write!(f, "tga: {e:?}"),
            Self::Blp(e) => write!(f, "blp: {e}"),
            Self::Upload(e) => write!(f, "payload: {e}"),
            Self::PixelSize {
                width,
                height,
                bytes,
            } => write!(f, "pixel size {width}x{height} vs {bytes} bytes"),
        }
    }
}

impl std::error::Error for MinimapDecodeError {}

/// 解码归档成员为 `(width, height, BGRA)`（后缀分派：`.tga` → [`crate::tga::decode`]，
/// `.blp` → [`crate::assetflow::decode_blp_bytes`] mip0）。
pub fn decode_minimap_image(
    entry: &str,
    bytes: &[u8],
) -> Result<(u32, u32, Vec<u8>), MinimapDecodeError> {
    let lower = entry.to_ascii_lowercase();
    if lower.ends_with(".tga") {
        let img = crate::tga::decode(bytes).map_err(MinimapDecodeError::Tga)?;
        return Ok((img.width as u32, img.height as u32, img.bgra));
    }
    if lower.ends_with(".blp") {
        let surf = crate::assetflow::decode_blp_bytes(bytes, 0)
            .map_err(|e| MinimapDecodeError::Blp(format!("{e:?}")))?;
        let bgra = pixels_to_bgra(&surf.pixels)?;
        let expect = (surf.width as usize) * (surf.height as usize) * 4;
        if bgra.len() != expect {
            return Err(MinimapDecodeError::PixelSize {
                width: surf.width,
                height: surf.height,
                bytes: bgra.len(),
            });
        }
        return Ok((surf.width, surf.height, bgra));
    }
    Err(MinimapDecodeError::UnsupportedEntry(entry.to_string()))
}

/// 解码像素 → BGRA 8bit/通道（叠加目标域）。
///
/// `Pixels::Bgra`（E-0046 GL_BGRA 上传面域）＝原样；`U16`（调色板路 `Rgb555/Argb4444/Rgb565`）
/// 与 `FourChannel` 经 [`rgba8_payload`]（E-0057 位复制扩展单源）转 RGBA8 后仅换 R/B。
fn pixels_to_bgra(pixels: &Pixels) -> Result<Vec<u8>, MinimapDecodeError> {
    match pixels {
        Pixels::Bgra(v) => Ok(v.clone()),
        _ => {
            let mut rgba = rgba8_payload(pixels, 0)
                .map_err(|e| MinimapDecodeError::Upload(format!("{e:?}")))?;
            for px in rgba.chunks_exact_mut(4) {
                px.swap(0, 2);
            }
            Ok(rgba)
        }
    }
}

/// 装配 `MinimapBitmap`：Map 底图支读 `.mmp` 并按 [`overlay_mmp_icons_bgra`] 叠加。
///
/// `mmp` 只在 [`minimap_entry_overlays_mmp`] 成立时由调用方读入（Preview 支传 `None`）。
pub fn compose_minimap_bitmap(
    entry: &'static str,
    width: u32,
    height: u32,
    bgra: Vec<u8>,
    mmp: Option<&[u8]>,
    art: &MinimapIconArtCache,
) -> MinimapBitmap {
    let mut bgra = bgra;
    let mut mmp_records = 0usize;
    let mut mmp_applied = 0usize;
    let mut mmp_overlaid = false;
    if minimap_entry_overlays_mmp(entry) {
        if let Some(parsed) = mmp.and_then(parse_mmp_bytes) {
            mmp_overlaid = true;
            mmp_records = parsed.icons.len();
            let textures = art.textures();
            mmp_applied = parsed
                .icons
                .iter()
                .filter(|ic| {
                    textures
                        .get(ic.icon_type as usize)
                        .is_some_and(|t| t.is_some())
                })
                .count();
            overlay_mmp_icons_bgra(
                width as usize,
                height as usize,
                &mut bgra,
                &parsed.icons,
                &textures,
            );
        }
    }
    MinimapBitmap {
        entry,
        width,
        height,
        payload: Arc::new(crate::render::texture::bgra_to_rgba(&bgra)),
        bgra: Arc::new(bgra),
        mmp_records,
        mmp_applied,
        mmp_overlaid,
    }
}

/// `FUN_6f294f60` 全式产品承载：四路 + 候选续走 + 占位回落。
///
/// `read`＝地图归档成员读取闭包（`(成员名) -> 原始字节`）；`art`＝`WorldEditArt`
/// 五键图标缓存（`.mmp` 叠加用）。
pub fn resolve_minimap_image(
    path: Option<&str>,
    w3i_flags: Option<u32>,
    force_unknown: bool,
    read: &dyn Fn(&str) -> Option<Vec<u8>>,
    art: &MinimapIconArtCache,
) -> MinimapImageSource {
    let Some(p) = path else {
        return MinimapImageSource::Cleared;
    };
    if p.is_empty() || force_unknown {
        return MinimapImageSource::Placeholder(MINIMAP_UNKNOWN_TEX);
    }
    if w3i_flags.is_some_and(|f| (f & MAP_FLAG_HIDE_MINIMAP) != 0) {
        return MinimapImageSource::Placeholder(MINIMAP_UNKNOWN_TEX);
    }
    for &cand in &MINIMAP_PREVIEW_CANDIDATES {
        // 装载失败（成员缺席/不可读/解码拒绝）⇒ 续走下一候选（`FUN_6f6f0640` 回退族同形；
        // 粒度只到「装载失败」——未决①）。
        let Some(bytes) = read(cand) else { continue };
        let Ok((w, h, bgra)) = decode_minimap_image(cand, &bytes) else {
            continue;
        };
        let mmp = if minimap_entry_overlays_mmp(cand) {
            read(MMP_ARCHIVE_ENTRY)
        } else {
            None
        };
        return MinimapImageSource::Decoded(Arc::new(compose_minimap_bitmap(
            cand,
            w,
            h,
            bgra,
            mmp.as_deref(),
            art,
        )));
    }
    MinimapImageSource::Placeholder(MINIMAP_UNKNOWN_TEX)
}

/// 从生效资源链装载 `[WorldEditArt]` 五键图标缓存（`FUN_6f7082b0` 定性面）。
///
/// - 键缺席（表未载/本节无键）→ [`IconArtAbsent::KeyAbsent`]；
/// - 后缀候选（[`art_texture_candidates`]）逐试，全不可读 → `MemberUnreadable`；
/// - 可读但解码失败 → `DecodeFailed`；
/// - 源尺寸 ≠ `16×16` → [`MinimapIconArt::PendingScaling`]（缩放滤波体级未取证）。
pub fn load_icon_art(
    chain: &mut ArchiveChain,
    gamedir: &Path,
    table: Option<&crate::glue::mapinfo::WorldEditLookupTable>,
) -> MinimapIconArtCache {
    let mut cache = MinimapIconArtCache::empty();
    for (slot, key) in cache.slots.iter_mut().zip(MMP_ICON_ART_KEYS) {
        let Some(value) = table.and_then(|t| t.world_edit_art_path(key)) else {
            continue;
        };
        let mut last: Option<MinimapIconArt> = None;
        let mut read_any = false;
        for cand in art_texture_candidates(value) {
            let Ok(bytes) = super::runtime::chain_read(chain, gamedir, &cand) else {
                continue;
            };
            read_any = true;
            match decode_minimap_image(&cand, &bytes) {
                Ok((w, h, bgra)) => {
                    last = Some(MinimapIconArt::from_source_bgra(&cand, w, h, &bgra));
                    break;
                }
                Err(_) => {
                    last = Some(MinimapIconArt::Absent {
                        member: Some(cand),
                        reason: IconArtAbsent::DecodeFailed,
                    });
                }
            }
        }
        *slot = last.unwrap_or(MinimapIconArt::Absent {
            member: Some(value.to_string()),
            reason: if read_any {
                IconArtAbsent::DecodeFailed
            } else {
                IconArtAbsent::MemberUnreadable
            },
        });
    }
    cache
}

/// Map 底图条目名判定（导出给装载体调用方做日志/断言用）。
pub fn is_map_bottom_entry(entry: &str) -> bool {
    minimap_entry_overlays_mmp(entry)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_minimap_image_four_paths_and_continuation() {
        let art = MinimapIconArtCache::empty();
        let one_px_tga = {
            // 18B 头 + 1px BGRA（未压缩真彩 32bpp，自顶向下 descriptor bit5）
            let mut v = vec![0u8; 18];
            v[2] = 2; // imgtype 2
            v[12..14].copy_from_slice(&1u16.to_le_bytes());
            v[14..16].copy_from_slice(&1u16.to_le_bytes());
            v[16] = 32;
            v[17] = 0x28;
            v.extend_from_slice(&[1, 2, 3, 4]);
            v
        };
        assert_eq!(
            resolve_minimap_image(None, None, false, &|_| None, &art),
            MinimapImageSource::Cleared
        );
        assert_eq!(
            resolve_minimap_image(
                Some("Maps\\a.w3x"),
                Some(MAP_FLAG_HIDE_MINIMAP),
                false,
                &|_| Some(one_px_tga.clone()),
                &art
            ),
            MinimapImageSource::Placeholder(MINIMAP_UNKNOWN_TEX)
        );
        // Preview 非法 → 续走 Map 支（仍非法）→ 占位。
        assert_eq!(
            resolve_minimap_image(
                Some("Maps\\a.w3x"),
                Some(0),
                false,
                &|e| (e == "war3mapMap.blp").then(|| vec![0u8; 4]),
                &art
            ),
            MinimapImageSource::Placeholder(MINIMAP_UNKNOWN_TEX)
        );
        // Preview 缺席 → Map 支命中；`.mmp` 缺席 ⇒ 未叠（records=0）。
        let got = resolve_minimap_image(
            Some("Maps\\a.w3x"),
            Some(0),
            false,
            &|e| (e == "war3mapMap.tga").then(|| one_px_tga.clone()),
            &art,
        );
        let bmp = got.decoded().expect("decoded map bottom");
        assert_eq!(bmp.entry, "war3mapMap.tga");
        assert!(!bmp.mmp_overlaid, "无 .mmp 成员 ⇒ 未叠");
        assert_eq!((bmp.width, bmp.height), (1, 1));

        // Map 支 + `.mmp` 在场 ⇒ 叠（1 条记录；槽贴图缺席 ⇒ applied=0）。
        let got = resolve_minimap_image(
            Some("Maps\\a.w3x"),
            Some(0),
            false,
            &|e| match e {
                "war3mapMap.tga" => Some(one_px_tga.clone()),
                "war3map.mmp" => Some(vec![
                    0, 0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xff, 0xff, 0xff,
                    0xff,
                ]),
                _ => None,
            },
            &art,
        );
        let bmp = got.decoded().expect("decoded map bottom + mmp");
        assert!(bmp.mmp_overlaid, "Map 底图支叠 .mmp");
        assert_eq!(bmp.mmp_records, 1);
        assert_eq!(bmp.mmp_applied, 0, "图标槽未装载 ⇒ 不叠像素");
    }

    #[test]
    fn preview_branch_never_overlays_mmp() {
        let art = MinimapIconArtCache::empty();
        let mut tga = vec![0u8; 18];
        tga[2] = 2;
        tga[12..14].copy_from_slice(&2u16.to_le_bytes());
        tga[14..16].copy_from_slice(&2u16.to_le_bytes());
        tga[16] = 32;
        tga[17] = 0x28;
        tga.extend(std::iter::repeat_n(0x7fu8, 2 * 2 * 4));
        let got = resolve_minimap_image(
            Some("Maps\\a.w3x"),
            Some(0),
            false,
            &|e| match e {
                "war3mapPreview.tga" => Some(tga.clone()),
                "war3map.mmp" => Some(vec![0, 0, 0, 0, 1, 0, 0, 0]),
                _ => None,
            },
            &art,
        );
        let bmp = got.decoded().expect("decoded preview");
        assert_eq!(bmp.entry, "war3mapPreview.tga");
        assert!(!bmp.mmp_overlaid);
        assert_eq!(bmp.mmp_records, 0);
    }
}
