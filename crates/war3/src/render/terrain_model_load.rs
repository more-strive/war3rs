//! cliff 过渡模型／水面斜坡模型装载链（E-0300 增补二 H/增补三 J8/增补四 L/增补五 R·S/
//! 增补六 O·Q/增补七 T × E-0235 事实③⑧⑭⑰⑲⑳㉑㉒ 对账消费·w44④ 写码窗；零新 REA job）。
//!
//! # 证据契约（逐体对应；判读 asm 先行，在档 raw 直读）
//!
//! 目标 Game.dll `e04d1716…b09d0c3a`；静态钉值=`evidence/parsers/e0300-w44d-static-pins-probe.py`
//! （摘要双跑 ALL-MATCH），语料预期值=`evidence/parsers/e0300-w44d-model-probe.py`。
//!
//! | 段 | 体（raw） | 本层转录 |
//! |---|---|---|
//! | 格枚举 | `FUN_6f715ff0`（e0249s）：块序内 x 外环 y 内环逐格；cliff 格→cliff 放置；否则水格→斜坡放置 | [`enumerate_requests`] |
//! | cliff 放置（拼名段） | `FUN_6f713700`（asm e0300e）：复杂门 `FUN_6f732fa0`→方位串 `FUN_6f726e20`（asm e0300q：角 (x,y+1),(x+1,y+1),(x+1,y),(x,y)）→表匹配 `FUN_6f733040`→'R'→'L'→变体 `FUN_6f726c70`（0xf→0）→ref 行→`sprintf("%s\%s%c%c%c%c%d%s","Doodads\Terrain",row+0x22c,c0..c3,0,".mdl")` | [`cliff_model_name`]·[`orientation_index`]·[`mirror_r_to_l`] |
//! | 斜坡放置（前置） | `FUN_6f712360`/`FUN_6f712950`（伪码 ev-scene-chain c/e0249t）：四角层→`FUN_6f725350` 出 (tile, variant)；层差>2 钳 min+2；门=max≠min ∧ max≤ctx+0x988；减 min；变体数 `FUN_6f726570`；v=variant%count；`sprintf("%s\%s%s%d%s","Doodads\Terrain",row+0x128,'A'+{l2,l3,l1,l0},v,".mdl")` | [`ramp_model_name`]·[`variant_count`] |
//! | 变体探测 | `FUN_6f726570`（e0300j）：v=0..3 `Ordinal_288` 在档；不在档去扩展名拼 ".mdx"（@0x6f970c48）再查；首缺即止；缓存槽=(l1+1+(l2·3+l3)·3+tile·0x1c)·3+l0 | [`variant_count`]·[`variant_probe_slot`] |
//! | 行串槽 | `FUN_6f7190b0`→`FUN_6f6c8330`（+0x128，列 0）/`FUN_6f6df090`（+0x22c，列 1），asm e0300s：`sprintf("%s\%s",v,v)`（@0x6f962da4） | [`row_model_dir`] |
//! | 池与装载 | `FUN_6f748610`（asm e235ak）→查重 `FUN_6f749130`（w44b）→仲裁 `FUN_6f81ab30`（e235q）→扩展名探针 `FUN_6f819e50`（e235r）→装载头 `FUN_6f819a80`（e235f）＝[`crate::model::parse`] | [`ModelPool`]·[`extension_probe`] |
//! | 纹理路径 | `FUN_6f6fe6d0`（e0252a）：去扩展名→".tga"/".blp"（表 @0x6fa53854）依次尝试 | [`resolve_texture_path`] |
//!
//! 静态表：方位表 @0x6fa58408（16×0x18 {code[4], 镜像串[4], F8, Fc, F10, F14}）=
//! [`ORIENTATION_TABLE`]（+8/+0xc＝放置偏移 F8/Fc、+0x10/+0x14＝条目范围偏移 F10/F14——
//! 增补八 I-N-3；放置消费=`terrain_cliff_band`，w44⑥）。
//!
//! # 边界与阻塞（如实）
//!
//! - **MDX 文件体不另写读取器**：二进制装载头/分派表/TEXS·MTLS·GEOS 记录结构早在 E-0235
//!   取证并落码 [`crate::model::parse`]（E-0300 增补六 Q／增补七「文件体读取器=唯一阻塞」
//!   与之重叠——对账表见 e0300.md 消费注记六）。
//! - **文本 .mdl 路=声明不实现**：`FUN_6f81ab30` 的 `.mdl`→改尾 'x' 开 .mdx 失败后的
//!   还原重开走 `FUN_6f81ad30` 文本解析——结构化拒 [`ModelLoadError::TextMdlUnsupported`]
//!   （语料四档零 .mdl；cliff/斜坡全为二进制 .mdx）。探针==1 开档失败后的 `FUN_6f81aa60`
//!   还原支不在库= [`ModelLoadError::ReopenPathUnsupported`]。
//! - **放置·变换·吸附·发射序不在本层**：w44④ 时阻塞于变换步矩阵原语
//!   （`FUN_6f1ad590`／`6f1ab630`／`6f1ade60`／`6f729040`）本体不在库；增补八（w44⑤）闭合后
//!   由 `terrain_cliff_band`／`terrain_cliff_draw`（w44⑥）消费。本层只到「请求名＋池内
//!   解析产物」，不产放置几何。
//! - 变体缓存槽=`(l1+1+(l2·3+l3)·3+tile·0x1c)·3+l0`=`3+3·l1+27·l2+9·l3+84·tile+l0`：
//!   合法值域（相对层 0..2，钳制后）内各位权 3/9/27/84 互不重叠⇒单射；本层仍以槽
//!   为键照录（越域输入的混叠=引擎同形）。
//! - 引擎对越界不设防处（ref 下标越界、行缺失）＝结构化拒并记入 [`RequestScan::issues`]，
//!   其余格照常（引擎 FUN_6f7029f0 上报后继续）。

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use crate::loader::installroot::Sha256;
use crate::model::{parse, MdlxError, MdlxModel};
use crate::render::terrain_cliff_types::{
    cell_is_cliff, cell_is_complex_cliff, cell_is_water_records, cliff_variant, water_index_source,
    CliffTypesRow,
};
use crate::render::terrain_geoset::{block_bounds, block_grid};
use crate::render::terrain_normal::{corner_char, CornerRecordLoad};

// ── 地址与静态数据锚 ──

/// `FUN_6f715ff0`（块级 cliff/水格驱动）。
pub const FN_BLOCK_DRIVER: u32 = 0x6f71_5ff0;
/// `FUN_6f713700`（cliff 放置；拼名段 asm e0300e）。
pub const FN_CLIFF_PLACE: u32 = 0x6f71_3700;
/// `FUN_6f712360`（水格放置）。
pub const FN_RAMP_CELL: u32 = 0x6f71_2360;
/// `FUN_6f712950`（斜坡放置）。
pub const FN_RAMP_PLACE: u32 = 0x6f71_2950;
/// `FUN_6f726570`（变体数探测）。
pub const FN_VARIANT_PROBE: u32 = 0x6f72_6570;
/// `FUN_6f726e20`（方位串；asm e0300q）。
pub const FN_ORIENT_STRING: u32 = 0x6f72_6e20;
/// `FUN_6f733040`（方位表线性匹配）。
pub const FN_ORIENT_MATCH: u32 = 0x6f73_3040;
/// `FUN_6f6c8330`（行 +0x128 串槽：列 0 自拼接）。
pub const FN_ROW_SLOT_128: u32 = 0x6f6c_8330;
/// `FUN_6f6df090`（行 +0x22c 串槽：列 1 自拼接）。
pub const FN_ROW_SLOT_22C: u32 = 0x6f6d_f090;
/// `FUN_6f748610`（模型装载编排；asm e235ak）。
pub const FN_MODEL_LOAD: u32 = 0x6f74_8610;
/// `FUN_6f749130`（池查重）。
pub const FN_POOL_FIND: u32 = 0x6f74_9130;
/// `FUN_6f81ab30`（装载仲裁）。
pub const FN_MDL_ARBITER: u32 = 0x6f81_ab30;
/// `FUN_6f819e50`（扩展名探针）。
pub const FN_EXT_PROBE: u32 = 0x6f81_9e50;
/// `FUN_6f819a80`（MDL 二进制装载头＝`model::parse`）。
pub const FN_MDL_HEAD: u32 = 0x6f81_9a80;
/// `FUN_6f6fe6d0`（按路径装载纹理：去扩展名＋候选扩展名）。
pub const FN_TEX_PATH_LOAD: u32 = 0x6f6f_e6d0;

/// 方位表基址（16×0x18，上界 0x6fa58588）。
pub const ORIENTATION_TABLE_VA: u32 = 0x6fa5_8408;
/// 常量串 "Doodads\Terrain"（@0x6fa589e0）。
pub const DOODADS_TERRAIN: &str = "Doodads\\Terrain";
/// 模型名扩展名（DAT_6f970c50）。
pub const MODEL_EXT: &str = ".mdl";
/// 变体探测回退扩展名（DAT_6f970c48）。
pub const MODEL_EXT_FALLBACK: &str = ".mdx";
/// 纹理候选扩展名（@0x6fa53854，5 字节步进，上界 0x6fa5385e）。
pub const TEXTURE_EXT_CANDIDATES: [&str; 2] = [".tga", ".blp"];
/// `FUN_6f713700`/`FUN_6f712950` 的 `FUN_6f748380` 替换键（TEXS replaceable id 0xb）。
pub const REPLACEABLE_CLIFF: u32 = 0xb;

/// 方位表一项（@0x6fa58408，0x18 步：{code[4], 镜像串[4], F8, Fc, F10, F14}）。
///
/// 字段语义（w44⑥ 对账补丁；出处=E-0300 增补八 I-N-3 与 asm：`FUN_6f742080` 读
/// `[idx*0x18+0x6fa58410]`／`…414`＝放置偏移，`FUN_6f713700` 读 `…418`／`…41c`＝条目范围
/// 偏移——w44④ 旧标注把两对对调，数值不变）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Orientation {
    /// 模式串（`FUN_6f733040` 线性匹配键）。
    pub code: [u8; 4],
    /// 'R'→'L' 镜像串（表 +4；本链未消费，随表钉值）。
    pub mirror: [u8; 4],
    /// 表 +8＝F8 放置偏移 x（格）：`pos.x=f32(F8)×128.0+(Xf−98304.0)`（`FUN_6f742080`）。
    pub place_x: i32,
    /// 表 +0xc＝Fc 放置偏移 y（格）：`pos.y=f32(Fc)×128.0+(Yf−98304.0)`。
    pub place_y: i32,
    /// 表 +0x10＝F10 条目范围偏移 x：`条目+0xc=x+F10`（`FUN_6f713700`）。
    pub range_dx: i32,
    /// 表 +0x14＝F14 条目范围偏移 y：`条目+0x8=y+F14`。
    pub range_dy: i32,
}

const fn or(
    code: &[u8; 4],
    mirror: &[u8; 4],
    place_x: i32,
    place_y: i32,
    range_dx: i32,
    range_dy: i32,
) -> Orientation {
    Orientation {
        code: *code,
        mirror: *mirror,
        place_x,
        place_y,
        range_dx,
        range_dy,
    }
}

/// 方位表全 16 项（static-pins 探针钉值；E-0300 增补四 L 班同值）。
pub const ORIENTATION_TABLE: [Orientation; 16] = [
    or(b"HRAA", b"RLAA", 0, 0, 1, 0),
    or(b"RHAA", b"LRAA", -1, 0, -1, 0),
    or(b"AARH", b"AALR", 0, 0, 1, 0),
    or(b"AAHR", b"AARL", -1, 0, -1, 0),
    or(b"AHRA", b"ARLA", 0, -1, 0, -1),
    or(b"ARHA", b"ALRA", 0, 0, 0, 1),
    or(b"HAAR", b"RAAL", 0, -1, 0, -1),
    or(b"RAAH", b"LAAR", 0, 0, 0, 1),
    or(b"HRAB", b"RLAA", 0, 0, 1, 0),
    or(b"RHBA", b"LRAA", -1, 0, -1, 0),
    or(b"BARH", b"AALR", 0, 0, 1, 0),
    or(b"ABHR", b"AARL", -1, 0, -1, 0),
    or(b"BHRA", b"ARLA", 0, -1, 0, -1),
    or(b"ARHB", b"ALRA", 0, 0, 0, 1),
    or(b"HBAR", b"RAAL", 0, -1, 0, -1),
    or(b"RABH", b"LAAR", 0, 0, 0, 1),
];

// ── 纯函数转录 ──

/// `FUN_6f733040`：方位串在表内的线性匹配（首个全等项下标；不中=None）。
pub fn orientation_index(code: &[u8; 4]) -> Option<usize> {
    ORIENTATION_TABLE.iter().position(|o| &o.code == code)
}

/// `FUN_6f713700` asm 0x6f7137a0–0x6f7137b6：四字符逐个 'R'(0x52)→'L'(0x4c)。
pub fn mirror_r_to_l(code: [u8; 4]) -> [u8; 4] {
    code.map(|c| if c == b'R' { b'L' } else { c })
}

/// `FUN_6f6c8330`/`FUN_6f6df090`（asm e0300s）：列值自拼接 `"%s\%s"`。
pub fn row_model_dir(column: &str) -> String {
    format!("{column}\\{column}")
}

/// `FUN_6f713700` 拼名：`"%s\%s%c%c%c%c%d%s"`（"Doodads\Terrain"，行 +0x22c，
/// 镜像后四字符，0，".mdl"）。`code`=镜像前方位串。
pub fn cliff_model_name(row: &CliffTypesRow, code: [u8; 4]) -> String {
    let m = mirror_r_to_l(code);
    format!(
        "{DOODADS_TERRAIN}\\{}{}{}{}{}0{MODEL_EXT}",
        row_model_dir(&row.ramp_model_dir),
        m[0] as char,
        m[1] as char,
        m[2] as char,
        m[3] as char
    )
}

/// `FUN_6f725990` 拼名：`"%s\%s%s%d%s"`（"Doodads\Terrain"，行 +0x128，
/// 'A'+{l2,l3,l1,l0}（字节加法截断），变体，".mdl"）。`rel`=减 min 后的相对层。
pub fn ramp_model_name(row: &CliffTypesRow, rel: [u32; 4], variant: u32) -> String {
    let letter = |v: u32| (v as u8).wrapping_add(b'A') as char;
    format!(
        "{DOODADS_TERRAIN}\\{}{}{}{}{}{variant}{MODEL_EXT}",
        row_model_dir(&row.cliff_model_dir),
        letter(rel[2]),
        letter(rel[3]),
        letter(rel[1]),
        letter(rel[0])
    )
}

/// `FUN_6f726570` 缓存槽：`(l1+1+(l2·3+l3)·3+tile·0x1c)·3+l0`（32 位回绕）。
/// 展开=`3+3·l1+27·l2+9·l3+84·tile+l0`——相对层 0..2 域内单射。
pub fn variant_probe_slot(tile: u32, rel: [u32; 4]) -> u32 {
    (rel[1]
        .wrapping_add(1)
        .wrapping_add(rel[2].wrapping_mul(3).wrapping_add(rel[3]).wrapping_mul(3))
        .wrapping_add(tile.wrapping_mul(0x1c)))
    .wrapping_mul(3)
    .wrapping_add(rel[0])
}

/// `FUN_6f819e50`（伪码 e235r）：自 len−4 起 `'.'+'M'+'D'`（`&0xdf` 大小写不敏感）→
/// 尾字符 'L'=0／'X'=1；其余=2。
pub fn extension_probe(name: &str) -> u32 {
    let b = name.as_bytes();
    if b.len() >= 4 {
        let i = b.len() - 4;
        if b[i] == b'.' && (b[i + 1] & 0xdf) == 0x4d && (b[i + 2] & 0xdf) == 0x44 {
            return match b[i + 3] & 0xdf {
                0x4c => 0,
                0x58 => 1,
                _ => 2,
            };
        }
    }
    2
}

/// `FUN_6f726570`/`FUN_6f6fe6d0` 去扩展名：自尾向首找 '.'，先遇 '\\' 即无扩展名。
pub fn strip_extension(path: &str) -> &str {
    match path
        .char_indices()
        .rev()
        .find(|(_, c)| *c == '.' || *c == '\\')
    {
        Some((i, '.')) => &path[..i],
        _ => path,
    }
}

/// `FUN_6f81ab30` 改尾：名尾字符置 'x'（`.mdl`→`.mdx`）。
pub fn rewrite_tail_x(name: &str) -> String {
    let mut s = name.as_bytes().to_vec();
    if let Some(last) = s.last_mut() {
        *last = b'x';
    }
    String::from_utf8(s).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned())
}

/// `FUN_6f6fe6d0`：去扩展名后依次拼候选扩展名，首个在档者＝开档名（全不在档=None）。
pub fn resolve_texture_path<S: ModelSource>(src: &mut S, path: &str) -> Option<String> {
    let base = strip_extension(path);
    TEXTURE_EXT_CANDIDATES
        .iter()
        .map(|ext| format!("{base}{ext}"))
        .find(|candidate| src.exists(candidate))
}

// ── 源抽象 ──

/// 模型/纹理内容源（Storm 查档与开档读取的注入面）。
pub trait ModelSource {
    /// `Ordinal_288` 在档检查（大小写不敏感哈希查档）。
    fn exists(&mut self, name: &str) -> bool;
    /// 开档读取（`FUN_6f048c10(handle,1)`→读全）。
    fn read(&mut self, name: &str) -> std::io::Result<Vec<u8>>;
}

impl<F: FnMut(&str) -> std::io::Result<Vec<u8>>> ModelSource for F {
    fn exists(&mut self, name: &str) -> bool {
        self(name).is_ok()
    }

    fn read(&mut self, name: &str) -> std::io::Result<Vec<u8>> {
        self(name)
    }
}

// ── 变体探测（FUN_6f726570） ──

/// 变体数缓存（引擎 ctx+0x134 条目内的按槽缓存）＋错误上报记录。
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct VariantCache {
    /// 槽→变体数（含 0）。
    pub slots: BTreeMap<u32, u32>,
    /// `FUN_6f7029f0` 上报串（"Could not load cliff models: %s"）。
    pub errors: Vec<String>,
}

/// 变体探测输入越界（ref 下标无行——引擎越界读，本层结构化拒）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefIndexError {
    pub tile: u32,
    pub refs: usize,
}

impl fmt::Display for RefIndexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ref 下标 {} ≥ ref 计数 {}", self.tile, self.refs)
    }
}

/// `FUN_6f726570`：v=0..3 逐个在档（`.mdl` 不在档则去扩展名拼 `.mdx` 再查）；
/// 首个缺失即止；v=0 即缺→上报并计数 0。结果按 [`variant_probe_slot`] 入缓存。
pub fn variant_count<S: ModelSource>(
    src: &mut S,
    cache: &mut VariantCache,
    refs: &[&CliffTypesRow],
    tile: u32,
    rel: [u32; 4],
) -> Result<u32, RefIndexError> {
    let slot = variant_probe_slot(tile, rel);
    if let Some(&count) = cache.slots.get(&slot) {
        return Ok(count);
    }
    let row = refs.get(tile as usize).ok_or(RefIndexError {
        tile,
        refs: refs.len(),
    })?;
    let mut count = 0u32;
    for variant in 0..4u32 {
        let name = ramp_model_name(row, rel, variant);
        let hit = src.exists(&name)
            || src.exists(&format!("{}{MODEL_EXT_FALLBACK}", strip_extension(&name)));
        if !hit {
            if variant == 0 {
                cache.errors.push(format!(
                    "Could not load cliff models: {}",
                    strip_extension(&name)
                ));
            }
            break;
        }
        count += 1;
    }
    cache.slots.insert(slot, count);
    Ok(count)
}

// ── 池与装载（FUN_6f748610 → FUN_6f81ab30 → FUN_6f819a80） ──

/// 装载失败面（全部结构化；失败条目同样入池——引擎编排体装载后无条件插池）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelLoadError {
    /// 扩展名探针==2（`FUN_6f81b6d0` 失败支）。
    ExtensionUnsupported(String),
    /// `.mdx` 与原名均不在档（`FUN_6f819f00` 失败支）。
    NotFound(String),
    /// 文本 .mdl 路（`FUN_6f81ad30`）——声明不实现。
    TextMdlUnsupported(String),
    /// 探针==1 开档失败后的 `FUN_6f81aa60` 还原重开支不在库。
    ReopenPathUnsupported(String),
    /// 在档但读取失败。
    Read { name: String, detail: String },
    /// 装载头错误面（`FUN_6f819a80`）。
    Parse(MdlxError),
}

impl fmt::Display for ModelLoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ExtensionUnsupported(n) => write!(f, "模型名扩展名不受支持：{n}"),
            Self::NotFound(n) => write!(f, "模型不在档：{n}"),
            Self::TextMdlUnsupported(n) => write!(f, "文本 .mdl 路声明不实现：{n}"),
            Self::ReopenPathUnsupported(n) => write!(f, "还原重开支（FUN_6f81aa60）不在库：{n}"),
            Self::Read { name, detail } => write!(f, "模型读取失败：{name}（{detail}）"),
            Self::Parse(e) => write!(f, "模型装载头错误：{e}"),
        }
    }
}

impl std::error::Error for ModelLoadError {}

/// 池条目（`FUN_6f749130` 按名查重的值）。
#[derive(Debug, Clone, PartialEq)]
pub enum PoolEntry {
    /// 二进制装载成功：开档名、字节数、内容 sha256、解析产物。
    Loaded {
        open_name: String,
        size: usize,
        sha256: [u8; 32],
        model: Arc<MdlxModel>,
    },
    /// 装载失败（原因随条目缓存）。
    Failed(ModelLoadError),
}

impl PoolEntry {
    /// 解析产物（失败=None）。
    pub fn model(&self) -> Option<&MdlxModel> {
        match self {
            Self::Loaded { model, .. } => Some(model),
            Self::Failed(_) => None,
        }
    }
}

/// 模型池（`FUN_6f748610`→`FUN_6f749130`：按请求名查重，命中即复用——引擎
/// `Ordinal_590` 哈希＋`Ordinal_509` 名比；本层按键唯一等价承载）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ModelPool {
    entries: BTreeMap<String, Arc<PoolEntry>>,
}

impl ModelPool {
    /// 空池。
    pub fn new() -> Self {
        Self::default()
    }

    /// 条目数。
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// 空池判定。
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// 按请求名取条目。
    pub fn get(&self, name: &str) -> Option<&Arc<PoolEntry>> {
        self.entries.get(name)
    }

    /// 全部条目（名升序）。
    pub fn iter(&self) -> impl Iterator<Item = (&String, &Arc<PoolEntry>)> {
        self.entries.iter()
    }

    /// 装载（命中即复用；miss→`FUN_6f81ab30` 仲裁→装载→插池）。失败也入池。
    pub fn load<S: ModelSource>(&mut self, src: &mut S, name: &str) -> Arc<PoolEntry> {
        if let Some(entry) = self.entries.get(name) {
            return Arc::clone(entry);
        }
        let entry = Arc::new(arbitrate_and_load(src, name));
        self.entries.insert(name.to_string(), Arc::clone(&entry));
        entry
    }
}

/// `FUN_6f81ab30` 装载仲裁。
fn arbitrate_and_load<S: ModelSource>(src: &mut S, name: &str) -> PoolEntry {
    match extension_probe(name) {
        2 => PoolEntry::Failed(ModelLoadError::ExtensionUnsupported(name.to_string())),
        1 => {
            if src.exists(name) {
                parse_opened(src, name)
            } else {
                PoolEntry::Failed(ModelLoadError::ReopenPathUnsupported(name.to_string()))
            }
        }
        _ => {
            let mdx = rewrite_tail_x(name);
            if src.exists(&mdx) {
                parse_opened(src, &mdx)
            } else if src.exists(name) {
                PoolEntry::Failed(ModelLoadError::TextMdlUnsupported(name.to_string()))
            } else {
                PoolEntry::Failed(ModelLoadError::NotFound(mdx))
            }
        }
    }
}

/// 开档→`FUN_6f819a80`（[`crate::model::parse`]）。
fn parse_opened<S: ModelSource>(src: &mut S, open: &str) -> PoolEntry {
    let bytes = match src.read(open) {
        Ok(bytes) => bytes,
        Err(e) => {
            return PoolEntry::Failed(ModelLoadError::Read {
                name: open.to_string(),
                detail: e.to_string(),
            });
        }
    };
    match parse(&bytes) {
        Ok(model) => {
            let mut h = Sha256::new();
            h.update(&bytes);
            PoolEntry::Loaded {
                open_name: open.to_string(),
                size: bytes.len(),
                sha256: h.finalize(),
                model: Arc::new(model),
            }
        }
        Err(e) => PoolEntry::Failed(ModelLoadError::Parse(e)),
    }
}

// ── 格枚举（FUN_6f715ff0） ──

/// 一次模型放置请求。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelRequest {
    /// cliff 过渡（`FUN_6f713700`）：格 (x,y)、变体（ref 下标）、方位表下标、模型名。
    Cliff {
        x: u32,
        y: u32,
        variant: u32,
        orient: usize,
        name: String,
    },
    /// 水面斜坡（`FUN_6f712950`）：格 (x,y)、tile（ref 下标）、减 min 相对层、
    /// 变体选择、模型名。
    Ramp {
        x: u32,
        y: u32,
        tile: u32,
        layers: [u32; 4],
        variant: u32,
        name: String,
    },
}

impl ModelRequest {
    /// 模型名（`.mdl` 请求名）。
    pub fn name(&self) -> &str {
        match self {
            Self::Cliff { name, .. } | Self::Ramp { name, .. } => name,
        }
    }

    /// 对拍规范行（探针 `request_sha256` 同形）。
    pub fn canonical_line(&self) -> String {
        match self {
            Self::Cliff { x, y, name, .. } => format!("C {x} {y} {name}"),
            Self::Ramp {
                x,
                y,
                tile,
                layers,
                variant,
                name,
            } => format!(
                "R {x} {y} {tile} {}{}{}{} {variant} {name}",
                layers[0], layers[1], layers[2], layers[3]
            ),
        }
    }
}

/// 枚举计数（引擎各跳过门的命中数）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct RequestStats {
    /// 角 +0xc bit3 置位跳过（装载态恒 0——运行期置位方未定位）。
    pub bit3_skips: u32,
    /// cliff 格总数。
    pub cliff_cells: u32,
    /// 复杂 cliff 跳过（`FUN_6f732fa0`）。
    pub complex_skips: u32,
    /// 方位串不在 16 项表（`FUN_6f733040` 返 0）。
    pub orient_unmatched: u32,
    /// 水格总数。
    pub ramp_cells: u32,
    /// 斜坡门未过（层全等或超 ctx+0x988）。
    pub ramp_gate_skips: u32,
    /// 变体数 0（模型全缺）。
    pub no_model_skips: u32,
}

/// 越界类结构化拒（引擎不设防处）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestIssue {
    pub x: u32,
    pub y: u32,
    pub error: RefIndexError,
}

impl fmt::Display for RequestIssue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "格 ({},{})：{}", self.x, self.y, self.error)
    }
}

/// 枚举产物。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct RequestScan {
    /// 请求（引擎块序：块行主序，块内 x 外环 y 内环）。
    pub requests: Vec<ModelRequest>,
    /// 计数。
    pub stats: RequestStats,
    /// 结构化拒清单。
    pub issues: Vec<RequestIssue>,
}

/// `FUN_6f715ff0` 全图枚举（块界=`FUN_6f725030`）：逐格 cliff→cliff 放置，否则
/// 水格→斜坡放置。`refs`=w3e ref_ids 的 CliffTypes 行序；`layer_cap`=ctx+0x988。
pub fn enumerate_requests<S: ModelSource>(
    records: &[CornerRecordLoad],
    width: u32,
    height: u32,
    refs: &[&CliffTypesRow],
    layer_cap: u8,
    src: &mut S,
    cache: &mut VariantCache,
) -> RequestScan {
    let w = width as usize;
    let (cells_w, cells_h) = (width as i32 - 1, height as i32 - 1);
    let (block_cols, block_rows) = block_grid(width, height);
    let mut scan = RequestScan::default();
    for row in 0..block_rows {
        for col in 0..block_cols {
            let (x0, x1, y0, y1) = block_bounds(width, height, col, row);
            for x in x0..x1 {
                for y in y0..y1 {
                    // FUN_6f715ff0：角 +0xc bit3 置位→跳过（装载态恒 0）。
                    if records[y as usize * w + x as usize].flags12 & 0x8 != 0 {
                        scan.stats.bit3_skips += 1;
                        continue;
                    }
                    let (cx, cy) = (x as i32, y as i32);
                    if cell_is_cliff(records, w, cx, cy, layer_cap) {
                        scan.stats.cliff_cells += 1;
                        cliff_request(
                            records, w, cells_w, cells_h, cx, cy, refs, layer_cap, &mut scan,
                        );
                    } else if cell_is_water_records(records, w, cx, cy) {
                        scan.stats.ramp_cells += 1;
                        ramp_request(
                            records, w, cells_w, cells_h, cx, cy, refs, layer_cap, src, cache,
                            &mut scan,
                        );
                    }
                }
            }
        }
    }
    scan
}

/// `FUN_6f713700` 拼名段。
#[allow(clippy::too_many_arguments)]
fn cliff_request(
    records: &[CornerRecordLoad],
    w: usize,
    cells_w: i32,
    cells_h: i32,
    cx: i32,
    cy: i32,
    refs: &[&CliffTypesRow],
    layer_cap: u8,
    scan: &mut RequestScan,
) {
    if cell_is_complex_cliff(records, w, cx, cy, layer_cap) {
        scan.stats.complex_skips += 1;
        return;
    }
    // FUN_6f726e20：角 (x,y+1),(x+1,y+1),(x+1,y),(x,y)。
    let (x, y) = (cx as usize, cy as usize);
    let code = [
        corner_char(records, w, x, y + 1, layer_cap),
        corner_char(records, w, x + 1, y + 1, layer_cap),
        corner_char(records, w, x + 1, y, layer_cap),
        corner_char(records, w, x, y, layer_cap),
    ];
    let Some(orient) = orientation_index(&code) else {
        scan.stats.orient_unmatched += 1;
        return;
    };
    // FUN_6f726c70（0xf→0）→ref 条目→行。
    let variant = cliff_variant(records, w, cells_w, cells_h, cx, cy, layer_cap).map(|v| {
        if v == 0xf {
            0
        } else {
            v
        }
    });
    let Some(row) = variant.and_then(|v| refs.get(v as usize)) else {
        scan.issues.push(RequestIssue {
            x: cx as u32,
            y: cy as u32,
            error: RefIndexError {
                tile: u32::from(variant.unwrap_or(u8::MAX)),
                refs: refs.len(),
            },
        });
        return;
    };
    scan.requests.push(ModelRequest::Cliff {
        x: cx as u32,
        y: cy as u32,
        variant: u32::from(variant.unwrap_or(0)),
        orient,
        name: cliff_model_name(row, code),
    });
}

/// `FUN_6f712360`→`FUN_6f712950` 前置段（层钳制/门/变体探测/拼名）。
fn ramp_request(
    records: &[CornerRecordLoad],
    w: usize,
    cells_w: i32,
    cells_h: i32,
    cx: i32,
    cy: i32,
    refs: &[&CliffTypesRow],
    layer_cap: u8,
    src: &mut impl ModelSource,
    cache: &mut VariantCache,
    scan: &mut RequestScan,
) {
    let (x, y) = (cx as usize, cy as usize);
    let level = |xx: usize, yy: usize| u32::from(records[yy * w + xx].layer());
    let mut layers = [
        level(x, y),
        level(x + 1, y),
        level(x, y + 1),
        level(x + 1, y + 1),
    ];
    let (tile, water_variant) = water_index_source(records, w, cells_w, cells_h, cx, cy);
    let mn = layers.iter().copied().min().unwrap_or(0);
    let mut mx = layers.iter().copied().max().unwrap_or(0);
    if mx - mn > 2 {
        mx = mn + 2;
        for l in &mut layers {
            *l = (*l).min(mx);
        }
    }
    if mx == mn || mx > u32::from(layer_cap) {
        scan.stats.ramp_gate_skips += 1;
        return;
    }
    let rel = layers.map(|l| l - mn);
    let Some(row) = refs.get(tile as usize) else {
        scan.issues.push(RequestIssue {
            x: cx as u32,
            y: cy as u32,
            error: RefIndexError {
                tile: u32::from(tile),
                refs: refs.len(),
            },
        });
        return;
    };
    match variant_count(src, cache, refs, u32::from(tile), rel) {
        Ok(0) => scan.stats.no_model_skips += 1,
        Ok(count) => {
            let variant = u32::from(water_variant) % count;
            scan.requests.push(ModelRequest::Ramp {
                x: cx as u32,
                y: cy as u32,
                tile: u32::from(tile),
                layers: rel,
                variant,
                name: ramp_model_name(row, rel, variant),
            });
        }
        Err(error) => scan.issues.push(RequestIssue {
            x: cx as u32,
            y: cy as u32,
            error,
        }),
    }
}

/// 枚举＋按请求序入池（`FUN_6f748610` 首请求序）。
pub fn load_terrain_models<S: ModelSource>(
    records: &[CornerRecordLoad],
    width: u32,
    height: u32,
    refs: &[&CliffTypesRow],
    layer_cap: u8,
    src: &mut S,
) -> (RequestScan, ModelPool, VariantCache) {
    let mut cache = VariantCache::default();
    let scan = enumerate_requests(records, width, height, refs, layer_cap, src, &mut cache);
    let mut pool = ModelPool::new();
    for request in &scan.requests {
        pool.load(src, request.name());
    }
    (scan, pool, cache)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 地址/静态表锚（static-pins 探针钉值）。
    #[test]
    fn anchors_and_orientation_table() {
        assert_eq!(FN_CLIFF_PLACE, 0x6f713700);
        assert_eq!(FN_MODEL_LOAD, 0x6f748610);
        assert_eq!(FN_MDL_HEAD, 0x6f819a80);
        assert_eq!(ORIENTATION_TABLE_VA, 0x6fa58408);
        assert_eq!(TEXTURE_EXT_CANDIDATES, [".tga", ".blp"]);
        assert_eq!(DOODADS_TERRAIN, "Doodads\\Terrain");
        let codes: Vec<&[u8; 4]> = ORIENTATION_TABLE.iter().map(|o| &o.code).collect();
        assert_eq!(
            codes,
            vec![
                b"HRAA", b"RHAA", b"AARH", b"AAHR", b"AHRA", b"ARHA", b"HAAR", b"RAAH", b"HRAB",
                b"RHBA", b"BARH", b"ABHR", b"BHRA", b"ARHB", b"HBAR", b"RABH",
            ]
        );
        assert_eq!(ORIENTATION_TABLE[0].range_dx, 1);
        assert_eq!(ORIENTATION_TABLE[4].range_dy, -1);
        assert_eq!(
            ORIENTATION_TABLE[4].place_y, -1,
            "放置偏移=+8/+0xc（增补八 I-N-3）"
        );
        assert_eq!(ORIENTATION_TABLE[1].place_x, -1);
    }

    /// FUN_6f733040/镜像/行串槽/拼名。
    #[test]
    fn names_and_matching() {
        assert_eq!(orientation_index(b"AHRA"), Some(4));
        assert_eq!(orientation_index(b"HRAA"), Some(0));
        assert_eq!(orientation_index(b"AHLA"), None, "镜像串非匹配键");
        assert_eq!(mirror_r_to_l(*b"ARHA"), *b"ALHA");
        assert_eq!(row_model_dir("Cliffs"), "Cliffs\\Cliffs");
        let row = crate::render::terrain_cliff_types::CliffTypesRow {
            cliff_id: *b"CLdi",
            ground_tile: Some(*b"Ldrt"),
            upper_tile: None,
            combo_path: String::new(),
            cliff_model_dir: "Cliffs".into(),
            ramp_model_dir: "CliffTrans".into(),
            cliff_class: String::new(),
            old_id: 0,
        };
        assert_eq!(
            cliff_model_name(&row, *b"ARHA"),
            "Doodads\\Terrain\\CliffTrans\\CliffTransALHA0.mdl"
        );
        assert_eq!(
            ramp_model_name(&row, [0, 1, 2, 0], 1),
            "Doodads\\Terrain\\Cliffs\\CliffsCABA1.mdl"
        );
    }

    /// FUN_6f819e50/改尾/去扩展名/缓存槽。
    #[test]
    fn extension_and_slot() {
        assert_eq!(extension_probe("a.mdl"), 0);
        assert_eq!(extension_probe("A.MDX"), 1);
        assert_eq!(extension_probe("a.blp"), 2);
        assert_eq!(rewrite_tail_x("x.mdl"), "x.mdx");
        assert_eq!(strip_extension("a\\b.mdx"), "a\\b");
        assert_eq!(strip_extension("a.b\\c"), "a.b\\c");
        assert_eq!(variant_probe_slot(0, [0; 4]), 3);
        // 展开=3+3·l1+27·l2+9·l3+84·tile+l0：相对层 0..2、tile 0..=3 域内单射。
        let mut seen = std::collections::BTreeSet::new();
        for tile in 0..=3u32 {
            for l0 in 0..=2 {
                for l1 in 0..=2 {
                    for l2 in 0..=2 {
                        for l3 in 0..=2 {
                            assert!(seen.insert(variant_probe_slot(tile, [l0, l1, l2, l3])));
                        }
                    }
                }
            }
        }
        assert_eq!(seen.len(), 4 * 81);
        assert_eq!(
            variant_probe_slot(2, [1, 2, 1, 0]),
            3 + 3 * 2 + 27 * 1 + 9 * 0 + 84 * 2 + 1
        );
    }

    /// 变体探测：首缺即止＋.mdx 回退＋缓存命中。
    #[test]
    fn variant_count_probe_and_cache() {
        let row = crate::render::terrain_cliff_types::CliffTypesRow {
            cliff_id: *b"CLdi",
            ground_tile: None,
            upper_tile: None,
            combo_path: String::new(),
            cliff_model_dir: "Cliffs".into(),
            ramp_model_dir: "CliffTrans".into(),
            cliff_class: String::new(),
            old_id: 0,
        };
        // 仅 v=0 的 .mdx 与 v=1 的 .mdl 在档；v=2 起缺。
        let mut src = |p: &str| -> std::io::Result<Vec<u8>> {
            match p {
                "Doodads\\Terrain\\Cliffs\\CliffsAAAA0.mdx"
                | "Doodads\\Terrain\\Cliffs\\CliffsAAAA1.mdl" => Ok(Vec::new()),
                _ => Err(std::io::Error::other("miss")),
            }
        };
        let refs = [&row];
        let mut cache = VariantCache::default();
        let count = variant_count(&mut src, &mut cache, &refs, 0, [0; 4]).expect("探测");
        assert_eq!(count, 2);
        assert_eq!(cache.slots.len(), 1);
        // 再探=缓存命中（不再访问源）。
        let mut gone = |_: &str| -> std::io::Result<Vec<u8>> { Err(std::io::Error::other("gone")) };
        assert_eq!(
            variant_count(&mut gone, &mut cache, &refs, 0, [0; 4]),
            Ok(2)
        );
        // 同键=缓存命中（不再访问源）。
        let mut never = |_: &str| -> std::io::Result<Vec<u8>> { panic!("同槽不应访问源") };
        assert_eq!(
            variant_count(&mut never, &mut cache, &refs, 0, [0; 4]),
            Ok(2)
        );
        // 越界 ref 下标=结构化拒（不入缓存）。
        assert_eq!(
            variant_count(&mut never, &mut cache, &refs, 9, [0; 4]),
            Err(RefIndexError { tile: 9, refs: 1 })
        );
    }

    /// 池：.mdl→.mdx 仲裁、失败入池、命中复用。
    #[test]
    fn pool_arbitration() {
        // 合成 MDLX：仅 VERS 节。
        let mut vers = Vec::new();
        vers.extend_from_slice(b"MDLX");
        vers.extend_from_slice(b"VERS");
        vers.extend_from_slice(&4u32.to_le_bytes());
        vers.extend_from_slice(&800u32.to_le_bytes());
        let mut src = move |p: &str| -> std::io::Result<Vec<u8>> {
            match p {
                "Doodads\\A.mdx" => Ok(vers.clone()),
                "Doodads\\B.mdx" => Ok(b"MDLXjunk".to_vec()),
                "Doodads\\C.mdl" => Ok(Vec::new()),
                _ => Err(std::io::Error::other("miss")),
            }
        };
        let mut pool = ModelPool::new();
        let a = pool.load(&mut src, "Doodads\\A.mdl");
        assert!(matches!(a.as_ref(), PoolEntry::Loaded { .. }));
        let b = pool.load(&mut src, "Doodads\\B.mdl");
        assert!(matches!(
            b.as_ref(),
            PoolEntry::Failed(ModelLoadError::Parse(_))
        ));
        let c = pool.load(&mut src, "Doodads\\C.mdl");
        assert!(matches!(
            c.as_ref(),
            PoolEntry::Failed(ModelLoadError::TextMdlUnsupported(_))
        ));
        let d = pool.load(&mut src, "Doodads\\D.mdl");
        assert!(matches!(
            d.as_ref(),
            PoolEntry::Failed(ModelLoadError::NotFound(_))
        ));
        let e = pool.load(&mut src, "Doodads\\E.xyz");
        assert!(matches!(
            e.as_ref(),
            PoolEntry::Failed(ModelLoadError::ExtensionUnsupported(_))
        ));
        let f = pool.load(&mut src, "Doodads\\F.mdx");
        assert!(matches!(
            f.as_ref(),
            PoolEntry::Failed(ModelLoadError::ReopenPathUnsupported(_))
        ));
        assert_eq!(pool.len(), 6);
        // 命中复用（同一 Arc）。
        let a2 = pool.load(&mut src, "Doodads\\A.mdl");
        assert!(Arc::ptr_eq(&a, &a2));
    }

    /// FUN_6f6fe6d0：候选扩展名序与全缺。
    #[test]
    fn texture_path_resolution() {
        let mut src = |p: &str| -> std::io::Result<Vec<u8>> {
            match p {
                "X\\Y.blp" => Ok(Vec::new()),
                _ => Err(std::io::Error::other("miss")),
            }
        };
        assert_eq!(
            resolve_texture_path(&mut src, "X\\Y.blp"),
            Some("X\\Y.blp".to_string())
        );
        assert_eq!(
            resolve_texture_path(&mut src, "X\\Y.tga"),
            Some("X\\Y.blp".to_string())
        );
        assert_eq!(resolve_texture_path(&mut src, "X\\Z"), None);
    }
}
