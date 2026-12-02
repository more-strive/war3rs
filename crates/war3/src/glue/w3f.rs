//! CustomCampaign `.w3f` 二进制解析器与 `CampaignInfoPane` 显示映射（E-0322 C2）。
//!
//! 证据：E-0322 事实③（Unicorn 真字节对拍 Q3-E1..E4 与 Q3-S1..S3）：
//! - `FUN_6f76dd60` → `FUN_6f6ec610("war3campaign", 2, 1)` → `FUN_6f707130` → `FUN_6f706cb0`：
//!   读 `.w3n` 内 `war3campaign.w3f`（支持 `version ∈ {0, 1}`，`version > 1` 直接拒）；
//! - CustomCampaign case 2（`FUN_6f2db540`）：
//!   - `AuthIcon`（`+0x340`）：`auth == 1` → `ui\widgets\glues\Icon-Map-Blizzard.blp`，
//!     否则 `ui\widgets\glues\Icon-Map-Authenticated.blp`；
//!   - `flags & 1`（可变难度）：`DifficultyValue` 显示 UI 串 `"VARIABLE"`，显示 `DifficultyPanel`
//!     并置 `DifficultySelect` 下标 `1`；否则显示 `.w3f` 固定难度串并隐藏 `DifficultyPanel`；
//!   - `flags & 4`（`FUN_6f76dbb0`）：`minimap_path` 非空时 `!=0` 按嵌套地图 MPQ 预览，
//!     `==0` 按直接贴图加载，空或失败落 `Minimap-Unknown.blp`。

use crate::glue::mapinfo::MINIMAP_UNKNOWN_TEX;

/// `.w3f` 归档内固定文件名（`FUN_6f76dd60` + `FUN_6f6ec610` 拼 `"war3campaign"` + `".w3f"`）。
pub const W3F_ARCHIVE_ENTRY: &str = "war3campaign.w3f";

/// `.w3f` 最高支持版本号（`0x6f706cc5`: `cmp version, 1; jbe ok`）。
pub const W3F_MAX_SUPPORTED_VERSION: u32 = 1;

/// `.w3f` `flags` 位 0：可变难度（`0x6f2db956`: `test byte ptr [flags], 1`）。
pub const W3F_FLAG_VARIABLE_DIFFICULTY: u32 = 0x1;

/// `.w3f` `flags` 位 2：小地图路径指向嵌套地图 MPQ（`0x6f76dc34`: `test byte ptr [flags], 4`）。
pub const W3F_FLAG_MINIMAP_IS_ARCHIVE: u32 = 0x4;

/// CustomCampaign `AuthIcon` 暴雪官方签名图标（`0x6f97c02c`）。
pub const CUSTOM_CAMPAIGN_AUTH_ICON_BLIZZARD: &str = r"ui\widgets\glues\Icon-Map-Blizzard.blp";

/// CustomCampaign `AuthIcon` 默认认证图标（`0x6f97c000`）。
pub const CUSTOM_CAMPAIGN_AUTH_ICON_AUTHENTICATED: &str =
    r"ui\widgets\glues\Icon-Map-Authenticated.blp";

/// 可变难度 UI 串表键（`0x6f9861d0`）。
pub const CAMPAIGN_DIFFICULTY_VARIABLE_KEY: &str = "VARIABLE";

/// `.w3f` 雾与光标参数（`version >= 1` 读入；`version == 0` 置 `fog_style=-1, cursor_race=0`）。
#[derive(Debug, Clone, PartialEq)]
pub struct W3fFogParams {
    pub fog_style: i32,
    pub fog_z_start: f32,
    pub fog_z_end: f32,
    pub fog_density: f32,
    pub fog_color: u32,
    pub cursor_race: i32,
}

impl Default for W3fFogParams {
    fn default() -> Self {
        Self {
            fog_style: -1,
            fog_z_start: 0.0,
            fog_z_end: 0.0,
            fog_density: 0.0,
            fog_color: 0,
            cursor_race: 0,
        }
    }
}

/// `.w3f` `CampaignScreenButton` 记录（`0x1cc`B，`FUN_6f706cb0` `detail_level > 0`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W3fScreenButton {
    pub is_visible_initially: u32,
    pub chapter: String,
    pub title: String,
    pub map_filename: String,
}

/// `.w3f` 地图列表条目（`0x220`B，`FUN_6f706cb0` `detail_level > 1`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W3fMapEntry {
    pub unk_flag: u8,
    pub map_path: String,
}

/// `war3campaign.w3f` 解析结果（精确对应 `FUN_6f706cb0` 全部字段）。
#[derive(Debug, Clone, PartialEq)]
pub struct W3fHeader {
    pub version: u32,
    pub save_count: u32,
    pub editor_version: u32,
    pub name: String,
    pub difficulty: String,
    pub author: String,
    pub description: String,
    pub flags: u32,
    pub bg_screen_index: i32,
    pub bg_model_path: String,
    pub minimap_path: String,
    pub ambient_sound_index: i32,
    pub ambient_sound_path: String,
    pub fog: W3fFogParams,
    pub buttons: Vec<W3fScreenButton>,
    pub maps: Vec<W3fMapEntry>,
}

/// CustomCampaign 小地图预览来源（`FUN_6f76dbb0`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum W3fMinimapSource {
    /// 路径为空或加载失败：落占位贴图 `Minimap-Unknown.blp`。
    UnknownPlaceholder,
    /// `flags & 4 != 0`：按嵌套地图 MPQ 打开读 `war3map` 小地图。
    NestedMapArchive(String),
    /// `flags & 4 == 0`：直接按贴图路径加载。
    DirectTexture(String),
}

impl W3fMinimapSource {
    pub fn placeholder_tex(&self) -> Option<&'static str> {
        match self {
            Self::UnknownPlaceholder => Some(MINIMAP_UNKNOWN_TEX),
            _ => None,
        }
    }
}

/// `CampaignInfoPane` 显示快照（CustomCampaign 屏 6 case 2 `FUN_6f2db540`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CampaignInfoDisplay {
    pub auth_icon: &'static str,
    pub name: String,
    pub author: String,
    pub difficulty_text: String,
    pub num_missions: usize,
    pub description: String,
    pub show_difficulty_panel: bool,
    pub difficulty_select_idx: Option<usize>,
    pub minimap_source: W3fMinimapSource,
}

impl CampaignInfoDisplay {
    /// 由已解析的 `.w3f` 构造 `CampaignInfoPane` 显示状态（复现 `FUN_6f2db540`）。
    pub fn from_w3f(
        w3f: &W3fHeader,
        is_blizzard_signed: bool,
        resolve_str: &dyn Fn(&str) -> String,
    ) -> Self {
        let auth_icon = if is_blizzard_signed {
            CUSTOM_CAMPAIGN_AUTH_ICON_BLIZZARD
        } else {
            CUSTOM_CAMPAIGN_AUTH_ICON_AUTHENTICATED
        };
        let variable_diff = (w3f.flags & W3F_FLAG_VARIABLE_DIFFICULTY) != 0;
        let difficulty_text = if variable_diff {
            resolve_str(CAMPAIGN_DIFFICULTY_VARIABLE_KEY)
        } else {
            w3f.difficulty.clone()
        };
        let minimap_source = if w3f.minimap_path.is_empty() {
            W3fMinimapSource::UnknownPlaceholder
        } else if (w3f.flags & W3F_FLAG_MINIMAP_IS_ARCHIVE) != 0 {
            W3fMinimapSource::NestedMapArchive(w3f.minimap_path.clone())
        } else {
            W3fMinimapSource::DirectTexture(w3f.minimap_path.clone())
        };
        Self {
            auth_icon,
            name: w3f.name.clone(),
            author: w3f.author.clone(),
            difficulty_text,
            num_missions: w3f.buttons.len(),
            description: w3f.description.clone(),
            show_difficulty_panel: variable_diff,
            difficulty_select_idx: variable_diff.then_some(1),
            minimap_source,
        }
    }
}

struct Cursor<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    fn read_u8(&mut self) -> Option<u8> {
        let b = *self.data.get(self.pos)?;
        self.pos += 1;
        Some(b)
    }

    fn read_u32(&mut self) -> Option<u32> {
        let slice = self.data.get(self.pos..self.pos + 4)?;
        self.pos += 4;
        Some(u32::from_le_bytes(slice.try_into().ok()?))
    }

    fn read_i32(&mut self) -> Option<i32> {
        Some(self.read_u32()? as i32)
    }

    fn read_f32(&mut self) -> Option<f32> {
        Some(f32::from_bits(self.read_u32()?))
    }

    /// 精确复现 `FUN_6f04dcb0(dst, cap)`：读至 NUL 终止字节，保留至多 `cap - 1` 字节。
    fn read_cstr(&mut self, cap: usize) -> Option<String> {
        let rest = self.data.get(self.pos..)?;
        let nul = rest.iter().position(|&b| b == 0)?;
        let raw = &rest[..nul];
        self.pos += nul + 1;
        let max_len = cap.saturating_sub(1);
        let clipped = if raw.len() > max_len {
            &raw[..max_len]
        } else {
            raw
        };
        Some(String::from_utf8_lossy(clipped).into_owned())
    }
}

/// 解析 `war3campaign.w3f` 二进制字节流（精确复现 `FUN_6f706cb0`）。
/// `detail_level`: `0` 仅头部、`1` 含按钮数组、`2` 含按钮与地图数组。
pub fn parse_w3f_bytes(raw: &[u8], detail_level: i32) -> Option<W3fHeader> {
    let mut cur = Cursor::new(raw);
    let version = cur.read_u32()?;
    if version > W3F_MAX_SUPPORTED_VERSION {
        return None;
    }
    let save_count = cur.read_u32()?;
    let editor_version = cur.read_u32()?;
    let name = cur.read_cstr(0x6d)?;
    let difficulty = cur.read_cstr(0x31)?;
    let author = cur.read_cstr(0x61)?;
    let description = cur.read_cstr(0x301)?;
    let flags = cur.read_u32()?;
    let bg_screen_index = cur.read_i32()?;
    let bg_model_path = cur.read_cstr(0x104)?;
    let minimap_path = cur.read_cstr(0x104)?;
    let ambient_sound_index = cur.read_i32()?;
    let ambient_sound_path = cur.read_cstr(0x104)?;

    let fog = if version >= 1 {
        W3fFogParams {
            fog_style: cur.read_i32()?,
            fog_z_start: cur.read_f32()?,
            fog_z_end: cur.read_f32()?,
            fog_density: cur.read_f32()?,
            fog_color: cur.read_u32()?,
            cursor_race: cur.read_i32()?,
        }
    } else {
        W3fFogParams::default()
    };

    let mut buttons = Vec::new();
    let mut maps = Vec::new();
    if detail_level > 0 {
        let btn_count = cur.read_i32()?;
        if btn_count < 0 {
            return None;
        }
        buttons.reserve((btn_count as usize).min(256));
        for _ in 0..btn_count {
            let is_visible_initially = cur.read_u32()?;
            let chapter = cur.read_cstr(0x61)?;
            let title = cur.read_cstr(0x61)?;
            let map_filename = cur.read_cstr(0x104)?;
            buttons.push(W3fScreenButton {
                is_visible_initially,
                chapter,
                title,
                map_filename,
            });
        }
        if detail_level > 1 {
            let map_count = cur.read_i32()?;
            if map_count < 0 {
                return None;
            }
            maps.reserve((map_count as usize).min(256));
            for _ in 0..map_count {
                let unk_flag = cur.read_u8()?;
                let map_path = cur.read_cstr(0x104)?;
                maps.push(W3fMapEntry { unk_flag, map_path });
            }
        }
    }

    Some(W3fHeader {
        version,
        save_count,
        editor_version,
        name,
        difficulty,
        author,
        description,
        flags,
        bg_screen_index,
        bg_model_path,
        minimap_path,
        ambient_sound_index,
        ambient_sound_path,
        fog,
        buttons,
        maps,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_w3f(version: u32) -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(&version.to_le_bytes());
        b.extend_from_slice(&7u32.to_le_bytes());
        b.extend_from_slice(&6059u32.to_le_bytes());
        b.extend_from_slice(b"Founding of Durotar\0");
        b.extend_from_slice(b"Normal\0");
        b.extend_from_slice(b"Blizzard Entertainment\0");
        b.extend_from_slice(b"Lead Rexxar across Kalimdor.\0");
        b.extend_from_slice(&5u32.to_le_bytes());
        b.extend_from_slice(&3i32.to_le_bytes());
        b.extend_from_slice(b"CustomBg.mdx\0");
        b.extend_from_slice(b"MinimapMap.w3x\0");
        b.extend_from_slice(&2i32.to_le_bytes());
        b.extend_from_slice(b"AmbSound.mp3\0");
        if version >= 1 {
            b.extend_from_slice(&1i32.to_le_bytes());
            b.extend_from_slice(&100.0f32.to_le_bytes());
            b.extend_from_slice(&2500.0f32.to_le_bytes());
            b.extend_from_slice(&0.25f32.to_le_bytes());
            b.extend_from_slice(&0xff33_6699u32.to_le_bytes());
            b.extend_from_slice(&1i32.to_le_bytes());
        }
        b.extend_from_slice(&2i32.to_le_bytes());
        b.extend_from_slice(&1u32.to_le_bytes());
        b.extend_from_slice(b"Act I\0To Tame a Land\0OrcX01.w3x\0");
        b.extend_from_slice(&0u32.to_le_bytes());
        b.extend_from_slice(b"Act II\0Old Hatreds\0OrcX02.w3x\0");
        b.extend_from_slice(&1i32.to_le_bytes());
        b.push(1);
        b.extend_from_slice(b"OrcX01.w3x\0");
        b
    }

    #[test]
    fn parse_w3f_v1_v0_and_reject_v2() {
        let v1 = parse_w3f_bytes(&sample_w3f(1), 2).expect("v1 ok");
        assert_eq!(v1.name, "Founding of Durotar");
        assert_eq!(v1.flags, 5);
        assert_eq!(v1.fog.fog_style, 1);
        assert_eq!(v1.fog.fog_color, 0xff33_6699);
        assert_eq!(v1.buttons.len(), 2);
        assert_eq!(v1.maps.len(), 1);

        let disp = CampaignInfoDisplay::from_w3f(&v1, true, &|k| format!("STR:{k}"));
        assert_eq!(disp.auth_icon, CUSTOM_CAMPAIGN_AUTH_ICON_BLIZZARD);
        assert_eq!(disp.difficulty_text, "STR:VARIABLE");
        assert!(disp.show_difficulty_panel);
        assert_eq!(disp.difficulty_select_idx, Some(1));
        assert_eq!(disp.num_missions, 2);
        assert_eq!(
            disp.minimap_source,
            W3fMinimapSource::NestedMapArchive("MinimapMap.w3x".into())
        );

        let v0 = parse_w3f_bytes(&sample_w3f(0), 1).expect("v0 ok");
        assert_eq!(v0.fog.fog_style, -1);
        assert_eq!(v0.fog.cursor_race, 0);
        assert_eq!(v0.buttons.len(), 2);

        assert!(parse_w3f_bytes(&sample_w3f(2), 2).is_none());
    }
}
