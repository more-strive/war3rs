//! `UI\MiscData.txt` 生效档 `[SelectionCircle]` 资源适配（E-0264 增补二 Q2 语料段＋增补三 B 的
//! 最窄消费面，SELCFG-W 2026-12-07）。
//!
//! # 证据契约
//!
//! - **生效序**（E-0130/E-0044）：`UI\MiscData.txt` 按生效链查找优先序首命中档胜出——本安装
//!   三档在档（War3Patch 9954B／War3x 9790B／war3.mpq 7060B；War3xLocal **缺此文件**）⇒ 生效档
//!   =War3Patch（`evidence/summaries/e0264c-selection-corpus.txt` 生效档行；E-0300 FogOfWar
//!   `MiscData` 同判）。链读面见 [`Self::from_effective_chain`]（winner=胜出档下标）。
//! - **文法**：Profile 文档解析复用 [`crate::profile`]（E-0055/E-0058 六态/逗号多值/`atoi`）——
//!   引擎侧同族原语＝FUN_6f18aff0/FUN_6f18b030/FUN_6f18afb0（E-0095，仅锚地址见
//!   [`super::tiers`]），管理器 `[0x6fbed44c]` 初装未取证，本层只做文法层读数。
//! - **键值语义**（增补二 Q2 语料段 15 键）：`NumSizes`＝档数（int 读，出参预置 0）；`Size%02d`
//!   ＝逐档阈值（float 读，缺键/缺序号＝0.0——`FUN_6f18aff0` 体首 `mov [esi],0`）；**`Size02`
//!   缺席而分档循环上界＝NumSizes−1 恒不读**（corpus 断言行）；`Texture%02d`/`TextureDotted%02d`
//!   ＝资源路径串（安装面 FUN_6f7020d0→`FUN_6f18afb0`，键未命中→不安装——查不到＝
//!   [`Self::texture_path`] 返 `None`）；`ScaleFactor`/`ImageWalkableZOffset`＝GEAR float
//!   （`FUN_6f02a2f0` 双源的 **Profile 文档源**；偏好双域现值＝运行期沿留）；`ColorFriend/
//!   Neutral/Enemy`＝值序号 0..3 四读打包色 dword 的四值（FUN_6f02a260——打包位序未逐证，
//!   本层只承载四值不落位型）；`AllyOffset`＝语料在档键值（消费站未取证，仅承载）。
//! - **缺档/缺节/缺键**＝引擎 miss 链：档数 0→档 −1、阈值 0.0、路径键未命中不安装、GEAR
//!   文档 miss→半径 0.0f（增补二 Q2 执行台 §4）——故 [`Self::from_miscdata`] 恒返回全缺省
//!   [`SelectionCircleConfig`]，不报错（对齐引擎「出参预置」语义，不猜错误面）。

use crate::objdb::EffectChain;
use crate::profile::{self, Section};

/// `UI\MiscData.txt` 归档内路径（terrain_water_geom 同值交叉锚）。
pub const MISCDATA_PATH: &str = "UI\\MiscData.txt";
/// 选圈配置节名（引擎侧串 VA 见 [`super::anchors::STR_SELECTIONCIRCLE`]）。
pub const SECTION: &str = "SelectionCircle";
/// 档数键。
pub const KEY_NUM_SIZES: &str = "NumSizes";
/// GEAR 比例键（半径乘链文档源——[`super::radius`]）。
pub const KEY_SCALE_FACTOR: &str = "ScaleFactor";
/// 每帧贴地偏移键（增补三 B：FUN_6f637730 GEAR 读，x87 返 15.0）。
pub const KEY_IMAGE_WALKABLE_Z_OFFSET: &str = "ImageWalkableZOffset";
/// 关系色键（值序号 0..3 四读——FUN_6f02a260）。
pub const KEY_COLOR_FRIEND: &str = "ColorFriend";
/// 关系色键。
pub const KEY_COLOR_NEUTRAL: &str = "ColorNeutral";
/// 关系色键。
pub const KEY_COLOR_ENEMY: &str = "ColorEnemy";
/// 语料在档键值（消费站未取证，仅承载）。
pub const KEY_ALLY_OFFSET: &str = "AllyOffset";

/// 编号键档序提取（C `%02d` 查询形语义：引擎按 `sprintf("%02d", i)` 逐字查键——
/// i<100 两位零填充、i≥100 原样十进制。故余段须全数字且 ≥2 位：`Size5`/`Size-1`
/// 形引擎永不查询，忽略；`Size05`→5、`Size123`→123）。
fn numbered_tier(key: &str, prefix: &str) -> Option<i32> {
    let rest = key.strip_prefix(prefix)?;
    if rest.len() < 2 || !rest.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    rest.parse::<i32>().ok()
}

/// 键首值 float（语料 15 键全干净形；非数字值行为沿留不猜，按缺省 0.0 承载）。
fn first_float(sec: &Section, key: &str) -> f32 {
    sec.values(key)
        .first()
        .and_then(|v| v.trim().parse::<f32>().ok())
        .unwrap_or(0.0)
}

/// 生效档 `[SelectionCircle]` 配置（缺键＝引擎出参预置值语义）。
#[derive(Debug, Clone, PartialEq)]
pub struct SelectionCircleConfig {
    /// `NumSizes`（int 读，缺键 0）。
    pub num_sizes: i32,
    /// `Size%02d` 逐档阈值（下标＝档序的稠密向量，收录到在档最大档序为止——
    /// 越界/缺档序＝0.0 读体出参预置语义；档序数组见 [`Self::size_values`]）。
    pub sizes: Vec<f32>,
    /// `Size%02d` (档序, 阈值) 在档对（文件出现档序升序；档序缺口＝缺键）。
    pub size_values: Vec<(i32, f32)>,
    /// `Texture%02d` (档序, 资源路径值)（档序升序；未在档档序＝键未命中→不安装）。
    pub textures: Vec<(i32, String)>,
    /// `TextureDotted%02d` (档序, 资源路径值)（同上）。
    pub textures_dotted: Vec<(i32, String)>,
    /// `ScaleFactor`（GEAR 文档源 float；缺键 0.0＝增补二 Q2 执行台 §4 doc-miss 半径 0）。
    pub scale_factor: f32,
    /// `ImageWalkableZOffset`（float；语料 15.0；消费站＝增补三 B，接线缺口见任务记录）。
    pub image_walkable_z_offset: f32,
    /// `ColorFriend` 四值（值序号 0..3；缺序号 0）。
    pub color_friend: [u32; 4],
    /// `ColorNeutral` 四值。
    pub color_neutral: [u32; 4],
    /// `ColorEnemy` 四值。
    pub color_enemy: [u32; 4],
    /// `AllyOffset`（语料在档；消费站未取证仅承载）。
    pub ally_offset: f32,
}

impl Default for SelectionCircleConfig {
    /// 全缺省＝引擎 miss 链（档数 0→档 −1；阈值/float 键 0.0；路径键未命中）。
    fn default() -> Self {
        Self {
            num_sizes: 0,
            sizes: Vec::new(),
            size_values: Vec::new(),
            textures: Vec::new(),
            textures_dotted: Vec::new(),
            scale_factor: 0.0,
            image_walkable_z_offset: 0.0,
            color_friend: [0; 4],
            color_neutral: [0; 4],
            color_enemy: [0; 4],
            ally_offset: 0.0,
        }
    }
}

impl SelectionCircleConfig {
    /// 解析 MiscData 文本（`profile::parse` 文法层；缺节/缺键＝全缺省，见模块头）。
    pub fn from_miscdata(bytes: &[u8]) -> Self {
        let doc = profile::parse(bytes);
        let Some(sec) = doc.section(SECTION) else {
            return Self::default();
        };
        // NumSizes：int 读（`profile::atoi`＝575 atoi 语义；32 位承载同 C int）。
        let num_sizes = sec
            .values(KEY_NUM_SIZES)
            .first()
            .map(|v| profile::atoi(v) as i32)
            .unwrap_or(0);
        // 编号键按文件出现序收录（键名匹配＝引擎 sprintf 查询形）。
        let mut size_values: Vec<(i32, f32)> = Vec::new();
        let mut textures: Vec<(i32, String)> = Vec::new();
        let mut textures_dotted: Vec<(i32, String)> = Vec::new();
        for e in sec.entries() {
            if let Some(i) = numbered_tier(&e.key, "Size") {
                let v = e
                    .values
                    .first()
                    .and_then(|s| s.trim().parse::<f32>().ok())
                    .unwrap_or(0.0);
                size_values.push((i, v));
            } else if let Some(i) = numbered_tier(&e.key, "TextureDotted") {
                if let Some(v) = e.values.first() {
                    textures_dotted.push((i, v.clone()));
                }
            } else if let Some(i) = numbered_tier(&e.key, "Texture") {
                if let Some(v) = e.values.first() {
                    textures.push((i, v.clone()));
                }
            }
        }
        size_values.sort_by_key(|(i, _)| *i);
        textures.sort_by_key(|(i, _)| *i);
        textures_dotted.sort_by_key(|(i, _)| *i);
        // 稠密阈值向量：收录到在档最大档序（缺口档序填 0.0＝缺键预置；越界档序
        // 由 ShapeProfile::threshold 的 get 出界语义同归 0.0）。
        let dense_len = size_values
            .last()
            .map(|(i, _)| (*i + 1).max(0) as usize)
            .unwrap_or(0);
        let mut sizes = vec![0.0f32; dense_len];
        for (i, v) in &size_values {
            if *i >= 0 {
                sizes[*i as usize] = *v;
            }
        }
        Self {
            num_sizes,
            sizes,
            size_values,
            textures,
            textures_dotted,
            scale_factor: first_float(sec, KEY_SCALE_FACTOR),
            image_walkable_z_offset: first_float(sec, KEY_IMAGE_WALKABLE_Z_OFFSET),
            color_friend: Self::color_tuple(sec, KEY_COLOR_FRIEND),
            color_neutral: Self::color_tuple(sec, KEY_COLOR_NEUTRAL),
            color_enemy: Self::color_tuple(sec, KEY_COLOR_ENEMY),
            ally_offset: first_float(sec, KEY_ALLY_OFFSET),
        }
    }

    /// 生效链读取（E-0130 优先序首命中；`None`＝四档全缺此文件→全缺省配置，
    /// winner 亦 `None`）。返回 (胜出档下标, 配置)。
    pub fn from_effective_chain(chain: &mut EffectChain) -> (Option<usize>, Self) {
        match chain.read_effective(MISCDATA_PATH.as_bytes()) {
            Some(hit) => (Some(hit.winner), Self::from_miscdata(&hit.bytes)),
            None => (None, Self::default()),
        }
    }

    /// 关系色四值（FUN_6f02a260 值序号 0..3；缺序号＝0；`atoi` 语义 32 位承载）。
    fn color_tuple(sec: &Section, key: &str) -> [u32; 4] {
        std::array::from_fn(|i| {
            sec.value(key, i)
                .map(|v| profile::atoi(v) as u32)
                .unwrap_or(0)
        })
    }

    /// 档阈值（`Size%02d` 缺键＝0.0——[`super::tiers::ShapeProfile::threshold`] 同语义）。
    pub fn threshold(&self, tier: i32) -> f32 {
        usize::try_from(tier)
            .ok()
            .and_then(|i| self.sizes.get(i).copied())
            .unwrap_or(0.0)
    }

    /// 纹理键资源路径值（`Texture%02d`/`TextureDotted%02d`；键未命中＝`None`→引擎
    /// `FUN_6f18afb0` 返 0 不安装）。`tier=-1`（档数 0）同未命中。
    pub fn texture_path(&self, tier: i32, dotted: bool) -> Option<&str> {
        let table = if dotted {
            &self.textures_dotted
        } else {
            &self.textures
        };
        table
            .iter()
            .find(|(i, _)| *i == tier)
            .map(|(_, v)| v.as_str())
    }

    /// 分档面（[`super::tiers::ShapeProfile`] 借用——档值＝本档显式输入）。
    pub fn shape_profile(&self) -> super::tiers::ShapeProfile<'_> {
        super::tiers::ShapeProfile {
            num_sizes: self.num_sizes,
            sizes: &self.sizes,
        }
    }

    /// GEAR 文档源半径（[`super::radius::selection_radius`]——gear=本档 `ScaleFactor`）。
    pub fn radius(&self, appearance_54: Option<f32>) -> f32 {
        super::radius::selection_radius(self.scale_factor, appearance_54)
    }
}
