//! 实体→模型资源解析源：单位/装饰/造物三族（E-0249 面①+E-0281 消费；
//! 2026-11-18 场景实体驱动链刀+世界场景渲染纵深窗刀2）。
//!
//! 证据契约=`.zcode/plans/worldscene-e0249-20261118.md` C1（destructable
//! 首版）+`docs/evidence/e0281.md` 事实B/C（三族读出原语+运行期拼名站）。
//! 消费面：
//! - **E-0281 事实B**：三族读出原语——单位=UnitUI 引擎字段 **e0"file"**
//!   （FUN_6f6e6780=`vt+0x14(objId,0,…)`；fileVerFlags〔e1〕bit31 →
//!   `"%s_V%d"` 覆写支=语料死码 {0:817,2:19} 零 bit31 样本）；造物/装饰=
//!   `vt+0x14(objId,2,…)`（共享串 "file"）。
//! - **E-0281 事实C（运行期拼名站 FUN_6f753820=CDoodads vt+0xbc 定谳）**：
//!   `variant=rec+0x8`；造物 FUN_6f6cf840——**数字=numVar>1 才拼**
//!   （'0'+variant）、**S/D=lightweight≠0 族专用**（S=活〔死态参==0〕/
//!   D=死）、**装载期（预载旗≠0）无后缀**=裸数字形；装饰 FUN_6f6cf930——
//!   同数字门、`"%s%s"`、**无 S/D 无 lightweight 门**；变体计数=numVar 列
//!   （造物 e6/装饰 e9，属性原语 vt+0x18=字段数组直索引）。
//! - **E-0281 事实D（语料）**：单位 `<file>.mdx` 全在档 `.mdl` 全 MISS；
//!   装饰裸×数字互斥（numVar=1→裸名/numVar>1→数字形）；造物 lightweight=1
//!   恰 18 行=树族全体（LTlt→`…4S.mdx` 2508B `544ff5eb…` 呈现锚）。
//! - **E-0235 事实⑧**：装载分派体 `.mdl`→改写 'x' 按 `.mdx` 优先开档——
//!   file 列裸名直接拼 `.mdx` 与该序一致。
//!
//! 未证面（结构化拒绝，不猜不吞）：
//! - **变体随机域**（raw 0xffffffff → FUN_6f704ee0=CRT `rand()%range`——
//!   随机体已体级但 CRT rand 序列不可无头复现）→ [`RandomVariant`]；
//! - **单位 _V%d 覆写支**（fileVerFlags bit31——引擎真分支但操作数为
//!   空串/−1 全局，语料零样本）→ [`UnitModelPath::FileVerFlagsVariant`]；
//! - **死态 bit0 子门**（E-0281 R2：引擎死态门=rec+0x87 bit0 ∧ life==0；
//!   bit0 写方=FUN_6f75c5f0 死亡态级联未逐——本表以 life==0 承载死态域，
//!   bit0 重建=显式边界注记）。
//!
//! 零行为：纯路径解析（字符串装配+域门），不读档不建 GPU 对象。

use std::collections::HashMap;

use crate::objdata::{W3uFile, W3uMod, W3uValue};
use crate::objdb::{MetaTable, StdBand};
use crate::render::terrain_model_load::strip_extension;

/// file 列列名（三族共享串 0x6f98091c="file"——单位 e0/造物 e2/装饰 e2）。
pub const FILE_COLUMN: &[u8] = b"file";
/// texFile 列（R288 定谳：键 32/34 纹理文件干名源——无扩展名＋Blight 拼接面）。
pub const TEXFILE_COLUMN: &[u8] = b"texFile";
/// texID 列（replaceable 键：ATtr=32/NTtw=34 等树键源）。
pub const TEXID_COLUMN: &[u8] = b"texID";

/// numVar 列列名（造物 e6/装饰 e9——变体计数属性 vt+0x18 直索引同名列）。
pub const NUMVAR_COLUMN: &[u8] = b"numVar";

/// lightweight 列列名（造物 e3——S/D 后缀门 FUN_6f6d3460）。
pub const LIGHTWEIGHT_COLUMN: &[u8] = b"lightweight";

/// fileVerFlags 列列名（单位 e1——_V%d 覆写支位域）。
pub const FILEVERFLAGS_COLUMN: &[u8] = b"fileVerFlags";

/// 引擎机制证据锚（造物 Resolved/Dead 产物 source token）。
pub const DESTRUCTABLE_EVIDENCE: &str =
    "E-0281 事实C：FUN_6f6cf840 运行期拼名（数字=numVar>1；S/D=lightweight·S=活/D=死）";

/// 装饰机制证据锚。
pub const DOODAD_EVIDENCE: &str = "E-0281 事实C：FUN_6f6cf930 装饰拼名（数字=numVar>1；无 S/D）";

/// 单位机制证据锚。
pub const UNIT_EVIDENCE: &str = "E-0281 事实B/D：FUN_6f6e6780=UnitUI e0 file+`.mdx`（语料全在档）";

/// 变体随机域拒绝（E-0281 事实C：FUN_6f704ee0=CRT rand——序列不可无头复现）。
pub const RANDOM_VARIANT_UNPROVEN_REASON: &str =
    "变体随机域（raw 0xffffffff→FUN_6f704ee0 CRT rand：随机体已体级、序列不可无头复现）";

/// 单位 _V%d 覆写支拒绝（E-0281 事实B：fileVerFlags bit31——语料零样本）。
pub const UNIT_VERFLAGS_UNPROVEN_REASON: &str =
    "fileVerFlags bit31 → \"%s_V%d\" 覆写支（引擎真分支、操作数=空串/−1 全局、语料零样本）";

/// 死态 bit0 子门注记（E-0281 R2：引擎=rec+0x87 bit0 ∧ life==0；bit0 写方未逐）。
pub const DEAD_BIT0_NOTE: &str =
    "死态域=life==0 承载（引擎门含 rec+0x87 bit0——写方未逐，E-0281 R2）";

/// 语料保守变体域上界（numVar 列缺失/不可解析时兜底；语料 numVar≤10）。
pub const VARIANT_FALLBACK_MAX: u32 = 9;

/// 列取值（行在档；lossy 文本投影——SLK 语料为 ASCII）。
fn cell_str(band: &StdBand, row: &[u8; 4], col: &[u8]) -> Option<String> {
    let cell = band.cell(row, col)?;
    let s = String::from_utf8_lossy(&cell.value).trim().to_string();
    (!s.is_empty()).then_some(s)
}

/// numVar 解析（十进制 u32；缺列/非数=None→保守语料域兜底）。
fn numvar_of(band: &StdBand, row: &[u8; 4]) -> Option<u32> {
    cell_str(band, row, NUMVAR_COLUMN)?.parse::<u32>().ok()
}

/// lightweight 解析（非零真；缺列=None→假）。
fn lightweight_of(band: &StdBand, row: &[u8; 4]) -> bool {
    matches!(cell_str(band, row, LIGHTWEIGHT_COLUMN).as_deref(), Some(v)
        if v.parse::<i64>().is_ok_and(|n| n != 0))
}

/// 变体域门（共享：随机域→[合成分派]；越 numVar 域→out-of-range）。
///
/// 返回 None=合法；Some(()) 由调用方映射具体结局（两族 reason 同文）。
fn variant_gate(numvar: Option<u32>, variant: u32) -> Result<(), VariantReject> {
    if variant == 0xffff_ffff {
        return Err(VariantReject::Random);
    }
    let cap = numvar.unwrap_or(VARIANT_FALLBACK_MAX);
    if variant >= cap.max(1) {
        // 引擎：variant≥上限→装载期随机（FUN_6f758300，E-0229 事实E-2）；
        // 随机不可复现=结构化拒绝（域错=越 numVar 域非 0..9 语料域）。
        return Err(VariantReject::OutOfRange { variant, cap });
    }
    Ok(())
}

enum VariantReject {
    Random,
    OutOfRange {
        variant: u32,
        /// 越域上限随拒因携带（诊断锚，面板串未消费——变体随机面 E-0229 事实E-2）。
        #[allow(dead_code)]
        cap: u32,
    },
}

// ===== 造物（destructable）族 =====

/// destructable 模型路径解析结局（E-0281 事实C 运行期契约）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DestructableModelPath {
    /// 活态拼名成功（lightweight=0→`<file>[<N>].mdx`；lightweight=1→
    /// `<file><N>S.mdx`——数字=numVar>1 才拼）。
    Alive {
        /// 档内路径（原样大小写装配）。
        mpq_path: String,
        /// 引擎机制证据锚（=[`DESTRUCTABLE_EVIDENCE`]）。
        evidence: &'static str,
    },
    /// 死态拼名成功（lightweight=1→`<file><N>D.mdx`；lightweight=0→与活态
    /// 同形无后缀——死态对非 lightweight 族不改路径）。life==0 承载死态域
    /// （bit0 子门=[`DEAD_BIT0_NOTE`]）。
    Dead {
        mpq_path: String,
        evidence: &'static str,
    },
    /// 变体随机域（0xffffffff）——CRT rand 序列不可无头复现，拒绝解析。
    RandomVariant { reason: &'static str },
    /// 变体越 numVar 域（per-type 上限=numVar 列；缺列=语料保守域）。
    VariantOutOfRange { variant: u32 },
    /// 行在档但 file 列空/未写（结构化缺失，不猜替代）。
    EmptyFile,
    /// 对象 id 不在 destructable 族带行表。
    NoRow,
    /// 族带缺 file 列（语料异常面）。
    NoFileColumn,
}

impl DestructableModelPath {
    /// 是否可绑定（活/死两态拼名均可——引擎两态同装载面）。
    pub fn is_bindable(&self) -> bool {
        matches!(
            self,
            DestructableModelPath::Alive { .. } | DestructableModelPath::Dead { .. }
        )
    }

    /// 解析拒绝短述（审计面；成功=None）。
    pub fn reject_reason(&self) -> Option<&'static str> {
        match self {
            DestructableModelPath::Alive { .. } | DestructableModelPath::Dead { .. } => None,
            DestructableModelPath::RandomVariant { reason } => Some(reason),
            DestructableModelPath::VariantOutOfRange { .. } => {
                Some("变体越 numVar 域（per-type 上限=numVar 列；缺列=语料保守域 0..9）")
            }
            DestructableModelPath::EmptyFile => Some("file 列空/未写（destructable 表）"),
            DestructableModelPath::NoRow => Some("对象 id 非 destructable 族带行"),
            DestructableModelPath::NoFileColumn => Some("destructable 族带缺 file 列"),
        }
    }
}

/// destructable 模型源（`Units\DestructableData` 标准带视图）。
///
/// 构造来源=[`crate::entity_store::DooFamilyBands::destructable_band`]（单一
/// 装载源；本模块零重复读档）。
pub struct DestructableModelTable<'a> {
    band: &'a StdBand,
    map_colors: HashMap<[u8; 4], [u8; 3]>,
}

impl<'a> DestructableModelTable<'a> {
    /// 由族带标准带构造。
    pub fn from_band(band: &'a StdBand) -> Self {
        DestructableModelTable {
            band,
            map_colors: HashMap::new(),
        }
    }

    /// E-0229 W-1/X-1: existing object ids are keyed by the original-table id.
    /// Only scalar color overrides participate in material tinting.
    pub fn bind_map_colors(&mut self, map: &W3uFile, meta: &MetaTable) {
        const CHANNELS: [&[u8]; 3] = [b"colorR", b"colorG", b"colorB"];
        self.map_colors.clear();
        for row in &map.original {
            let id = row.obj_id.to_le_bytes();
            let mut rgb = CHANNELS.map(|col| {
                cell_str(self.band, &id, col).and_then(|value| value.parse::<u8>().ok())
            });
            let mut applied = false;
            for change in &row.mods {
                let Some(field) = meta.field(change.id) else {
                    continue;
                };
                if field.slk.as_ref() != b"DestructableData" {
                    continue;
                }
                if let Some(channel) = CHANNELS.iter().position(|&col| col == field.field.as_ref())
                {
                    rgb[channel] = change.aux.is_none().then(|| color_byte(change)).flatten();
                    applied = true;
                }
            }
            self.map_colors.remove(&id);
            if let (true, [Some(r), Some(g), Some(b)]) = (applied, rgb) {
                self.map_colors.insert(id, [r, g, b]);
            }
        }
    }

    pub(super) fn map_color(&self, id: &[u8; 4]) -> Option<[u8; 3]> {
        self.map_colors.get(id).copied()
    }

    /// file 列基名（行在档且非空）。
    pub fn file_base(&self, obj_id: &[u8; 4]) -> Option<String> {
        cell_str(self.band, obj_id, FILE_COLUMN)
    }

    /// numVar（变体计数）。
    pub fn num_var(&self, obj_id: &[u8; 4]) -> Option<u32> {
        numvar_of(self.band, obj_id)
    }

    /// 树纹理解析（R288 契约：键 32/34 部件的纹理路径源）＝texID＋texFile 干名
    /// 拼 `.blp`（texFile 尾 .tga 行回退＝原样用）。缺列/空=None。
    pub fn tree_replaceable(&self, obj_id: &[u8; 4]) -> Option<(u32, String)> {
        let tex_id = cell_str(self.band, obj_id, TEXID_COLUMN)?
            .parse::<u32>()
            .ok()?;
        let tex_file = cell_str(self.band, obj_id, TEXFILE_COLUMN)?;
        let path = if tex_file
            .rsplit('.')
            .next()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("tga"))
        {
            tex_file
        } else {
            format!("{}.blp", tex_file)
        };
        Some((tex_id, path))
    }

    /// 解析（E-0281 事实C 运行期契约=FUN_6f753820→FUN_6f6cf840 直译）。
    ///
    /// `life_percent`：doo 行区首字节（[`crate::mapload::DooRowArea`]——
    /// E-0229 事实C-2）；`Some(0)`=死态域（bit0 子门=[`DEAD_BIT0_NOTE`]），
    /// `None`/`Some(_)`=活态域。
    pub fn resolve(
        &self,
        obj_id: &[u8; 4],
        variant: u32,
        life_percent: Option<u8>,
    ) -> DestructableModelPath {
        if !self.band.has_row(obj_id) {
            return DestructableModelPath::NoRow;
        }
        let numvar = self.num_var(obj_id);
        if let Err(rej) = variant_gate(numvar, variant) {
            return match rej {
                VariantReject::Random => DestructableModelPath::RandomVariant {
                    reason: RANDOM_VARIANT_UNPROVEN_REASON,
                },
                VariantReject::OutOfRange { variant, .. } => {
                    DestructableModelPath::VariantOutOfRange { variant }
                }
            };
        }
        let Some(base) = self.file_base(obj_id) else {
            return if self.band.cell(obj_id, FILE_COLUMN).is_some() {
                DestructableModelPath::EmptyFile
            } else {
                DestructableModelPath::NoFileColumn
            };
        };
        // 拼名（FUN_6f6cf840 序）：file + [数字 if numVar>1] + [S/D if
        // lightweight ∧ 运行期]。本表=运行期消费面（装载旗=0 形）。
        let mut path = base;
        if numvar.unwrap_or(0) > 1 {
            path.push_str(&variant.to_string());
        }
        let dead = life_percent == Some(0);
        if lightweight_of(self.band, obj_id) {
            path.push(if dead { 'D' } else { 'S' });
        }
        path.push_str(".mdx");
        if dead {
            DestructableModelPath::Dead {
                mpq_path: path,
                evidence: DESTRUCTABLE_EVIDENCE,
            }
        } else {
            DestructableModelPath::Alive {
                mpq_path: path,
                evidence: DESTRUCTABLE_EVIDENCE,
            }
        }
    }
}

// ===== 装饰（doodad）族 =====

/// doodad 模型路径解析结局（E-0281 事实C：FUN_6f6cf930——无 S/D、无生命域）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DoodadModelPath {
    /// 拼名成功（`<file>[<N>].mdx`——数字=numVar>1 才拼）。
    Resolved {
        mpq_path: String,
        evidence: &'static str,
    },
    /// 变体随机域——拒绝解析（同造物）。
    RandomVariant { reason: &'static str },
    /// 变体越 numVar 域。
    VariantOutOfRange { variant: u32 },
    /// 行在档但 file 列空/未写。
    EmptyFile,
    /// 对象 id 不在装饰族带行表。
    NoRow,
    /// 族带缺 file 列。
    NoFileColumn,
}

impl DoodadModelPath {
    /// 是否可绑定。
    pub fn is_bindable(&self) -> bool {
        matches!(self, DoodadModelPath::Resolved { .. })
    }

    /// 解析拒绝短述（审计面；成功=None）。
    pub fn reject_reason(&self) -> Option<&'static str> {
        match self {
            DoodadModelPath::Resolved { .. } => None,
            DoodadModelPath::RandomVariant { reason } => Some(reason),
            DoodadModelPath::VariantOutOfRange { .. } => {
                Some("变体越 numVar 域（装饰 per-type 上限=numVar 列）")
            }
            DoodadModelPath::EmptyFile => Some("file 列空/未写（doodad 表）"),
            DoodadModelPath::NoRow => Some("对象 id 非 doodad 族带行"),
            DoodadModelPath::NoFileColumn => Some("doodad 族带缺 file 列"),
        }
    }
}

/// doodad 模型源（`Doodads\Doodads` 标准带视图——装饰族无生命域/无后缀）。
pub struct DoodadModelTable<'a> {
    band: &'a StdBand,
    custom_models: HashMap<[u8; 4], CustomDoodadModel>,
    original_colors: HashMap<[u8; 4], DoodadColorOverrides>,
}

type DoodadColorOverrides = HashMap<u32, [Option<u8>; 3]>;

struct CustomDoodadModel {
    base: [u8; 4],
    file: Option<String>,
    variants: Option<u32>,
    colors: DoodadColorOverrides,
}

impl CustomDoodadModel {
    fn from_changes(base: [u8; 4], meta: &StdBand, changes: &[W3uMod]) -> Option<Self> {
        let mut model = Self {
            base,
            file: None,
            variants: None,
            colors: doodad_color_overrides(meta, changes),
        };
        for change in changes.iter().rev() {
            match doodad_field(meta, change).as_deref() {
                Some("file") if model.file.is_none() => match (&change.value, change.aux) {
                    (W3uValue::Str(path), Some((0, 0))) => {
                        let path = path.trim();
                        if path.is_empty() || path == "_" || path.starts_with("TRIGSTR_") {
                            return None;
                        }
                        model.file = Some(path.to_owned());
                    }
                    _ => return None,
                },
                Some("numVar") if model.variants.is_none() => match (&change.value, change.aux) {
                    (W3uValue::Int(count), Some((0, 0))) if (1..=10).contains(count) => {
                        model.variants = Some(*count);
                    }
                    _ => return None,
                },
                // Placement already carries the instance scale.
                Some(
                    "file" | "numVar" | "vertR" | "vertG" | "vertB" | "pathTex" | "minScale"
                    | "maxScale",
                ) => {}
                _ => return None,
            }
        }
        Some(model)
    }
}

impl<'a> DoodadModelTable<'a> {
    /// 由族带标准带构造（[`crate::entity_store::DooFamilyBands::doodad_band`]）。
    pub fn from_band(band: &'a StdBand) -> Self {
        DoodadModelTable {
            band,
            custom_models: Default::default(),
            original_colors: Default::default(),
        }
    }

    /// E-0229 W-1/X-1: resolve the base row and read custom model fields.
    pub fn bind_map_models(&mut self, map: &W3uFile, meta: &StdBand) {
        self.custom_models.clear();
        self.original_colors.clear();
        let preserves_model = |row: &crate::objdata::W3uRecord| {
            row.mods.iter().all(|m| {
                matches!(
                    doodad_field(meta, m).as_deref(),
                    Some("vertR" | "vertG" | "vertB" | "pathTex")
                )
            })
        };
        let blocked: std::collections::HashSet<_> = map
            .original
            .iter()
            .filter(|r| !preserves_model(r))
            .map(|r| r.obj_id)
            .collect();
        for row in &map.original {
            if blocked.contains(&row.obj_id) {
                continue;
            }
            let colors = doodad_color_overrides(meta, &row.mods);
            self.original_colors.insert(row.obj_id.to_le_bytes(), colors);
        }
        for row in &map.custom {
            let id = row.level.to_le_bytes();
            let base = row.obj_id.to_le_bytes();
            // 与 UnitObjDb::map_record 的末记录优先一致。
            self.custom_models.remove(&id);
            if !self.band.has_row(&base) || blocked.contains(&row.obj_id) {
                continue;
            }
            let Some(model) = CustomDoodadModel::from_changes(base, meta, &row.mods) else {
                continue;
            };
            self.custom_models.insert(id, model);
        }
    }

    pub(super) fn resolve_custom(
        &self,
        id: &[u8; 4],
        base: &[u8; 4],
        variant: u32,
    ) -> Option<DoodadModelPath> {
        let model = self
            .custom_models
            .get(id)
            .filter(|model| &model.base == base)?;
        let numvar = model.variants.or_else(|| self.num_var(base));
        Some(self.resolve_model(base, variant, numvar, model.file.as_deref()))
    }

    /// E-0281: query vertR/G/B for the same placement variation as the resolved model.
    pub(super) fn variant_color(
        &self,
        id: &[u8; 4],
        variant: u32,
        custom: bool,
    ) -> Option<[u8; 3]> {
        let model = custom.then(|| self.custom_models.get(id)).flatten();
        let base = model.map_or(id, |model| &model.base);
        let slot = variant + 1;
        let custom_colors = model.and_then(|model| model.colors.get(&slot));
        let original_colors = self.original_colors.get(base).and_then(|colors| colors.get(&slot));
        let rgb = std::array::from_fn(|channel| {
            custom_colors
                .and_then(|colors| colors[channel])
                .or_else(|| original_colors.and_then(|colors| colors[channel]))
                .unwrap_or_else(|| {
                    let component = ['R', 'G', 'B'][channel];
                    let column = format!("vert{component}{slot:02}");
                    self.band
                        .cell(base, column.as_bytes())
                        .map_or(0, |cell| cell.as_cell().as_int() as u8)
                })
        });
        (rgb != [255; 3]).then_some(rgb)
    }

    /// file 列基名。
    pub fn file_base(&self, obj_id: &[u8; 4]) -> Option<String> {
        cell_str(self.band, obj_id, FILE_COLUMN)
    }

    /// numVar（变体计数）。
    pub fn num_var(&self, obj_id: &[u8; 4]) -> Option<u32> {
        numvar_of(self.band, obj_id)
    }

    /// 解析（FUN_6f6cf930 直译：`"%s%s"` file+数字 if numVar>1）。
    pub fn resolve(&self, obj_id: &[u8; 4], variant: u32) -> DoodadModelPath {
        if !self.band.has_row(obj_id) {
            return DoodadModelPath::NoRow;
        }
        self.resolve_model(obj_id, variant, self.num_var(obj_id), None)
    }

    fn resolve_model(
        &self,
        obj_id: &[u8; 4],
        variant: u32,
        numvar: Option<u32>,
        file: Option<&str>,
    ) -> DoodadModelPath {
        if let Err(rej) = variant_gate(numvar, variant) {
            return match rej {
                VariantReject::Random => DoodadModelPath::RandomVariant {
                    reason: RANDOM_VARIANT_UNPROVEN_REASON,
                },
                VariantReject::OutOfRange { variant, .. } => {
                    DoodadModelPath::VariantOutOfRange { variant }
                }
            };
        }
        let Some(mut path) = file.map(str::to_owned).or_else(|| self.file_base(obj_id)) else {
            return if self.band.cell(obj_id, FILE_COLUMN).is_some() {
                DoodadModelPath::EmptyFile
            } else {
                DoodadModelPath::NoFileColumn
            };
        };
        if numvar.unwrap_or(0) > 1 {
            path.push_str(&variant.to_string());
        }
        // The path builder strips the extension after appending the variant.
        // The scene opens the binary counterpart of the resulting model name.
        path.truncate(strip_extension(&path).len());
        path.push_str(".mdx");
        DoodadModelPath::Resolved {
            mpq_path: path,
            evidence: DOODAD_EVIDENCE,
        }
    }
}

fn color_byte(change: &W3uMod) -> Option<u8> {
    match change.value {
        W3uValue::Int(value) => u8::try_from(value).ok(),
        _ => None,
    }
}

fn doodad_field(meta: &StdBand, change: &W3uMod) -> Option<String> {
    let id = change.id.to_le_bytes();
    (cell_str(meta, &id, b"slk").as_deref() == Some("DoodadData"))
        .then(|| cell_str(meta, &id, b"field"))
        .flatten()
}

fn doodad_color_overrides(meta: &StdBand, changes: &[W3uMod]) -> DoodadColorOverrides {
    let mut colors = DoodadColorOverrides::new();
    for change in changes {
        let channel = match doodad_field(meta, change).as_deref() {
            Some("vertR") => 0,
            Some("vertG") => 1,
            Some("vertB") => 2,
            _ => continue,
        };
        let (Some((slot @ 1..=10, 0)), W3uValue::Int(value)) = (change.aux, &change.value) else {
            continue;
        };
        colors.entry(slot).or_default()[channel] = Some(*value as u8);
    }
    colors
}

// ===== 单位（UnitUI）族 =====

/// 单位模型路径解析结局（E-0281 事实B：FUN_6f6e6780——无变体无后缀）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnitModelPath {
    /// 拼名成功（`<file>.mdx`——语料 `.mdl` 全 MISS、无数字变体）。
    Resolved {
        mpq_path: String,
        evidence: &'static str,
    },
    /// fileVerFlags bit31 → `_V%d` 覆写支（语料零样本——结构化拒绝不产
    /// `_V-1` 形怪路径）。
    FileVerFlagsVariant { reason: &'static str },
    /// 行在档但 file 列空/未写。
    EmptyFile,
    /// 对象 id 不在 UnitUI 带行表。
    NoRow,
    /// 带缺 file 列。
    NoFileColumn,
}

impl UnitModelPath {
    /// 是否可绑定。
    pub fn is_bindable(&self) -> bool {
        matches!(self, UnitModelPath::Resolved { .. })
    }

    /// 解析拒绝短述（审计面；成功=None）。
    pub fn reject_reason(&self) -> Option<&'static str> {
        match self {
            UnitModelPath::Resolved { .. } => None,
            UnitModelPath::FileVerFlagsVariant { reason } => Some(reason),
            UnitModelPath::EmptyFile => Some("file 列空/未写（UnitUI 表）"),
            UnitModelPath::NoRow => Some("对象 id 非 UnitUI 带行"),
            UnitModelPath::NoFileColumn => Some("UnitUI 带缺 file 列"),
        }
    }
}

/// 单位模型源（`Units\UnitUI` 标准带视图——fileVerFlags 位域门）。
pub struct UnitModelTable<'a> {
    band: &'a StdBand,
}

impl<'a> UnitModelTable<'a> {
    /// 由 UnitUI 标准带构造（[`crate::objdb::UnitObjDb`] 单位 UI 带）。
    pub fn from_band(band: &'a StdBand) -> Self {
        UnitModelTable { band }
    }

    /// 底层带只读视图（装配期全带快照物化用——E-0281 单位模型快照）。
    pub fn band(&self) -> &'a StdBand {
        self.band
    }

    /// 解析（FUN_6f6e6780 直译：file+`.mdx`；bit31 门=结构化拒绝）。
    pub fn resolve(&self, obj_id: &[u8; 4]) -> UnitModelPath {
        if !self.band.has_row(obj_id) {
            return UnitModelPath::NoRow;
        }
        if let Some(flags) = cell_str(self.band, obj_id, FILEVERFLAGS_COLUMN) {
            // bit31（引擎：vt+0x18(objId,1)&1<<(DAT_6fb592f0&0x1f)，DAT=−1）。
            let hit = flags.parse::<u64>().is_ok_and(|v| v & (1 << 31) != 0);
            if hit {
                return UnitModelPath::FileVerFlagsVariant {
                    reason: UNIT_VERFLAGS_UNPROVEN_REASON,
                };
            }
        }
        let Some(base) = self.file_base(obj_id) else {
            return if self.band.cell(obj_id, FILE_COLUMN).is_some() {
                UnitModelPath::EmptyFile
            } else {
                UnitModelPath::NoFileColumn
            };
        };
        UnitModelPath::Resolved {
            mpq_path: format!("{base}.mdx"),
            evidence: UNIT_EVIDENCE,
        }
    }

    /// file 列基名。
    pub fn file_base(&self, obj_id: &[u8; 4]) -> Option<String> {
        cell_str(self.band, obj_id, FILE_COLUMN)
    }

    /// UnitUI model-space scale (E-0323 B).
    pub(crate) fn model_scale(&self, obj_id: &[u8; 4]) -> Option<f32> {
        let value = cell_str(self.band, obj_id, b"modelScale")?
            .parse::<f32>()
            .ok()?;
        (value.is_finite() && value > 0.0).then_some(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 合成 destructable SLK（numVar/lightweight 列齐备）。
    fn destr_band() -> StdBand {
        let src = b"ID;PWXL;N;E\r\n\
                    B;X4;Y3;D0\r\n\
                    C;X1;Y1;K\"DestructableID\"\r\n\
                    C;X2;Y1;K\"file\"\r\n\
                    C;X3;Y1;K\"numVar\"\r\n\
                    C;X4;Y1;K\"lightweight\"\r\n\
                    C;X1;Y2;K\"LTlt\"\r\n\
                    C;X2;Y2;K\"Doodads\\Terrain\\X\"\r\n\
                    C;X3;Y2;K10\r\n\
                    C;X4;Y2;K1\r\n\
                    C;X1;Y3;K\"LTba\"\r\n\
                    C;X2;Y3;K\"Doodads\\Terrain\\B\"\r\n\
                    C;X3;Y3;K2\r\n\
                    C;X4;Y3;K0\r\n\
                    E\r\n";
        StdBand::load("Units\\DestructableData", 0, src).expect("合成 SLK 解析")
    }

    /// 合成 doodad SLK。
    fn doodad_band() -> StdBand {
        let src = b"ID;PWXL;N;E\r\n\
                    B;X6;Y3;D0\r\n\
                    C;X1;Y1;K\"doodID\"\r\n\
                    C;X2;Y1;K\"file\"\r\n\
                    C;X3;Y1;K\"numVar\"\r\n\
                    C;X4;Y1;K\"vertR01\"\r\n\
                    C;X5;Y1;K\"vertG01\"\r\n\
                    C;X6;Y1;K\"vertB01\"\r\n\
                    C;X1;Y2;K\"LPrs\"\r\n\
                    C;X2;Y2;K\"Doodads\\P\\RiverRushes\"\r\n\
                    C;X3;Y2;K4\r\n\
                    C;X4;Y2;K23\r\n\
                    C;X5;Y2;K31\r\n\
                    C;X6;Y2;K225\r\n\
                    C;X1;Y3;K\"LPlp\"\r\n\
                    C;X2;Y3;K\"Doodads\\P\\LillyPad\"\r\n\
                    C;X3;Y3;K1\r\n\
                    E\r\n";
        StdBand::load("Doodads\\Doodads", 0, src).expect("合成 SLK 解析")
    }

    /// 合成 UnitUI SLK。
    fn unit_band() -> StdBand {
        let src = b"ID;PWXL;N;E\r\n\
                    B;X3;Y2;D0\r\n\
                    C;X1;Y1;K\"unitUIID\"\r\n\
                    C;X2;Y1;K\"file\"\r\n\
                    C;X3;Y1;K\"fileVerFlags\"\r\n\
                    C;X1;Y2;K\"hfoo\"\r\n\
                    C;X2;Y2;K\"units\\human\\Footman\\Footman\"\r\n\
                    C;X3;Y2;K0\r\n\
                    E\r\n";
        StdBand::load("Units\\UnitUI", 0, src).expect("合成 SLK 解析")
    }

    /// 造物运行期拼名四态（E-0281 事实C 契约表直译）。
    #[test]
    fn destructable_runtime_forms() {
        let band = destr_band();
        let t = DestructableModelTable::from_band(&band);
        // LTlt（numVar=10, lightweight=1）：活=S 死=D。
        assert_eq!(
            t.resolve(b"LTlt", 4, Some(100)),
            DestructableModelPath::Alive {
                mpq_path: "Doodads\\Terrain\\X4S.mdx".into(),
                evidence: DESTRUCTABLE_EVIDENCE,
            }
        );
        assert_eq!(
            t.resolve(b"LTlt", 0, Some(0)),
            DestructableModelPath::Dead {
                mpq_path: "Doodads\\Terrain\\X0D.mdx".into(),
                evidence: DESTRUCTABLE_EVIDENCE,
            }
        );
        // LTba（numVar=2, lightweight=0）：无后缀；死态与活态同形。
        assert_eq!(
            t.resolve(b"LTba", 1, None),
            DestructableModelPath::Alive {
                mpq_path: "Doodads\\Terrain\\B1.mdx".into(),
                evidence: DESTRUCTABLE_EVIDENCE,
            }
        );
        assert!(matches!(
            t.resolve(b"LTba", 1, Some(0)),
            DestructableModelPath::Dead { ref mpq_path, .. }
                if mpq_path == "Doodads\\Terrain\\B1.mdx"
        ));
    }

    /// numVar=1 → 不拼数字（LillyPad/LTba 之外单变体族）。
    #[test]
    fn numvar_one_no_digit() {
        let src = b"ID;PWXL;N;E\r\nB;X4;Y2;D0\r\n\
                    C;X1;Y1;K\"DestructableID\"\r\nC;X2;Y1;K\"file\"\r\n\
                    C;X3;Y1;K\"numVar\"\r\nC;X4;Y1;K\"lightweight\"\r\n\
                    C;X1;Y2;K\"DXXX\"\r\nC;X2;Y2;K\"Doodads\\S\"\r\nC;X3;Y2;K1\r\nC;X4;Y2;K0\r\nE\r\n";
        let band = StdBand::load("Units\\DestructableData", 0, src).unwrap();
        let t = DestructableModelTable::from_band(&band);
        assert!(matches!(
            t.resolve(b"DXXX", 0, None),
            DestructableModelPath::Alive { ref mpq_path, .. } if mpq_path == "Doodads\\S.mdx"
        ));
    }

    /// 造物拒绝面：随机/越 numVar 域/无行。
    #[test]
    fn destructable_rejects() {
        let band = destr_band();
        let t = DestructableModelTable::from_band(&band);
        assert_eq!(
            t.resolve(b"LTlt", 0xffff_ffff, None),
            DestructableModelPath::RandomVariant {
                reason: RANDOM_VARIANT_UNPROVEN_REASON
            }
        );
        assert_eq!(
            t.resolve(b"LTlt", 10, None),
            DestructableModelPath::VariantOutOfRange { variant: 10 }
        );
        assert_eq!(t.resolve(b"AOob", 0, None), DestructableModelPath::NoRow);
    }

    #[test]
    fn doodad_map_inherits_only_verified_model_fields() {
        use crate::objdata::{W3uFile, W3uMod, W3uRecord, W3uValue};
        let band = doodad_band();
        let mut table = DoodadModelTable::from_band(&band);
        let meta = StdBand::load(
            "meta",
            0,
            b"ID;PWXL;N;E\r\nB;X3;Y2;D0\r\nC;X1;Y1;K\"ID\"\r\nC;X2;Y1;K\"field\"\r\nC;X3;Y1;K\"slk\"\r\nC;X1;Y2;K\"dvr1\"\r\nC;X2;Y2;K\"vertR\"\r\nC;X3;Y2;K\"DoodadData\"\r\nE\r\n",
        ).unwrap();
        let mut row = W3uRecord {
            obj_id: u32::from_le_bytes(*b"LPrs"),
            level: u32::from_le_bytes(*b"Dxyz"),
            mods: vec![W3uMod {
                id: u32::from_le_bytes(*b"dvr1"),
                vtype: 0,
                aux: Some((2, 0)),
                value: W3uValue::Int(60),
                tail: None,
            }],
        };
        let mut map = W3uFile {
            version: 2,
            original: vec![],
            custom: vec![row.clone()],
        };
        table.bind_map_models(&map, &meta);
        assert!(table
            .resolve_custom(b"Dxyz", b"LPrs", 0)
            .unwrap()
            .is_bindable());
        row.mods[0].id = u32::from_le_bytes(*b"dfil");
        map.custom.push(row.clone());
        table.bind_map_models(&map, &meta);
        assert!(table.resolve_custom(b"Dxyz", b"LPrs", 0).is_none());
        map.custom.pop();
        row.level = 0;
        map.original.push(row);
        table.bind_map_models(&map, &meta);
        assert!(table.resolve_custom(b"Dxyz", b"LPrs", 0).is_none());
    }

    #[test]
    fn custom_doodad_model_replaces_the_extension_after_appending_the_variant() {
        use crate::objdata::W3uRecord;

        let band = doodad_band();
        let mut table = DoodadModelTable::from_band(&band);
        let meta = StdBand::load(
            "meta",
            0,
            b"ID;PWXL;N;E\r\nB;X3;Y3;D0\r\n\
              C;X1;Y1;K\"ID\"\r\nC;X2;Y1;K\"field\"\r\nC;X3;Y1;K\"slk\"\r\n\
              C;X1;Y2;K\"file\"\r\nC;X2;Y2;K\"file\"\r\nC;X3;Y2;K\"DoodadData\"\r\n\
              C;X1;Y3;K\"vars\"\r\nC;X2;Y3;K\"numVar\"\r\nC;X3;Y3;K\"DoodadData\"\r\nE\r\n",
        )
        .unwrap();
        let mut row = W3uRecord {
            obj_id: u32::from_le_bytes(*b"LPlp"),
            level: u32::from_le_bytes(*b"P001"),
            mods: vec![
                W3uMod {
                    id: u32::from_le_bytes(*b"file"),
                    vtype: 3,
                    aux: Some((0, 0)),
                    value: W3uValue::Str(r"Custom.v2\Lantern.mdl".into()),
                    tail: None,
                },
                W3uMod {
                    id: u32::from_le_bytes(*b"vars"),
                    vtype: 0,
                    aux: Some((0, 0)),
                    value: W3uValue::Int(3),
                    tail: None,
                },
            ],
        };
        let mut map = W3uFile {
            version: 2,
            original: vec![],
            custom: vec![row.clone()],
        };
        table.bind_map_models(&map, &meta);
        for variant in 0..3 {
            assert!(matches!(
                table.resolve_custom(b"P001", b"LPlp", variant),
                Some(DoodadModelPath::Resolved { mpq_path, .. }) if mpq_path == r"Custom.v2\Lantern.mdx"
            ));
        }
        assert!(matches!(
            table.resolve_custom(b"P001", b"LPlp", 3),
            Some(DoodadModelPath::VariantOutOfRange { variant: 3 })
        ));
        assert!(table.resolve_custom(b"P001", b"LPrs", 0).is_none());

        row.mods[0].value = W3uValue::Str(r"Custom.v2\NewLantern".into());
        map.custom.push(row.clone());
        table.bind_map_models(&map, &meta);
        assert!(matches!(
            table.resolve_custom(b"P001", b"LPlp", 2),
            Some(DoodadModelPath::Resolved { mpq_path, .. }) if mpq_path == r"Custom.v2\NewLantern2.mdx"
        ));
        row.mods[0].aux = Some((1, 0));
        map.custom.push(row);
        table.bind_map_models(&map, &meta);
        assert!(table.resolve_custom(b"P001", b"LPlp", 2).is_none());
    }

    #[test]
    fn destructable_color_preserves_other_channels_and_uses_last_record() {
        use crate::objdata::W3uRecord;

        let band = StdBand::load(
            "objects",
            0,
            b"ID;PWXL;N;E\r\nB;X4;Y2;D0\r\n\
              C;X1;Y1;K\"DestructableID\"\r\nC;X2;Y1;K\"colorR\"\r\n\
              C;X3;Y1;K\"colorG\"\r\nC;X4;Y1;K\"colorB\"\r\n\
              C;X1;Y2;K\"T001\"\r\nC;X2;Y2;K255\r\n\
              C;X3;Y2;K170\r\nC;X4;Y2;K80\r\nE\r\n",
        )
        .unwrap();
        let meta = MetaTable::load(
            "meta",
            0,
            b"ID;PWXL;N;E\r\nB;X5;Y3;D0\r\n\
              C;X1;Y1;K\"ID\"\r\nC;X2;Y1;K\"field\"\r\nC;X3;Y1;K\"slk\"\r\n\
              C;X4;Y1;K\"index\"\r\nC;X5;Y1;K\"type\"\r\n\
              C;X1;Y2;K\"tred\"\r\nC;X2;Y2;K\"colorR\"\r\nC;X3;Y2;K\"DestructableData\"\r\n\
              C;X1;Y3;K\"tgrn\"\r\nC;X2;Y3;K\"colorG\"\r\nC;X3;Y3;K\"DestructableData\"\r\nE\r\n",
        )
        .unwrap();
        let make_row = |field, value| W3uRecord {
            obj_id: u32::from_le_bytes(*b"T001"),
            level: 0,
            mods: vec![W3uMod {
                id: u32::from_le_bytes(field),
                vtype: 0,
                aux: None,
                value: W3uValue::Int(value),
                tail: None,
            }],
        };
        let mut map = W3uFile {
            version: 2,
            original: vec![make_row(*b"tred", 90), make_row(*b"tgrn", 45)],
            custom: vec![],
        };
        let mut table = DestructableModelTable::from_band(&band);
        table.bind_map_colors(&map, &meta);
        assert_eq!(table.map_color(b"T001"), Some([255, 45, 80]));

        map.original.push(make_row(*b"tgrn", 256));
        table.bind_map_colors(&map, &meta);
        assert_eq!(table.map_color(b"T001"), None);
    }

    #[test]
    fn doodad_color_uses_placement_variant_and_per_channel_inheritance() {
        use crate::objdata::W3uRecord;

        let band = doodad_band();
        let meta = StdBand::load(
            "meta",
            0,
            b"ID;PWXL;N;E\r\nB;X3;Y4;D0\r\n\
              C;X1;Y1;K\"ID\"\r\nC;X2;Y1;K\"field\"\r\nC;X3;Y1;K\"slk\"\r\n\
              C;X1;Y2;K\"dred\"\r\nC;X2;Y2;K\"vertR\"\r\nC;X3;Y2;K\"DoodadData\"\r\n\
              C;X1;Y3;K\"dgrn\"\r\nC;X2;Y3;K\"vertG\"\r\nC;X3;Y3;K\"DoodadData\"\r\n\
              C;X1;Y4;K\"dblu\"\r\nC;X2;Y4;K\"vertB\"\r\nC;X3;Y4;K\"DoodadData\"\r\nE\r\n",
        )
        .unwrap();
        let change = |id, slot, value| W3uMod {
            id: u32::from_le_bytes(id),
            vtype: 0,
            aux: Some((slot, 0)),
            value: W3uValue::Int(value),
            tail: None,
        };
        let mut map = W3uFile {
            version: 2,
            original: vec![W3uRecord {
                obj_id: u32::from_le_bytes(*b"LPrs"),
                level: 0,
                mods: vec![change(*b"dgrn", 1, 52), change(*b"dblu", 2, 18)],
            }],
            custom: vec![W3uRecord {
                obj_id: u32::from_le_bytes(*b"LPrs"),
                level: u32::from_le_bytes(*b"P001"),
                mods: vec![
                    change(*b"dgrn", 1, 64),
                    change(*b"dred", 2, 17),
                    change(*b"dred", 2, 275),
                    change(*b"dblu", 4, 113),
                    change(*b"dgrn", 0, 91),
                ],
            }],
        };
        let mut table = DoodadModelTable::from_band(&band);
        table.bind_map_models(&map, &meta);
        assert_eq!(table.variant_color(b"LPrs", 0, false), Some([23, 52, 225]));
        assert_eq!(table.variant_color(b"P001", 0, true), Some([23, 64, 225]));
        assert_eq!(table.variant_color(b"P001", 1, true), Some([19, 0, 18]));
        assert_eq!(table.variant_color(b"P001", 2, true), Some([0, 0, 0]));
        assert_eq!(table.variant_color(b"P001", 3, true), Some([0, 0, 113]));
        map.custom[0].mods.remove(0);
        table.bind_map_models(&map, &meta);
        assert_eq!(table.variant_color(b"P001", 0, true), Some([23, 52, 225]));
        assert!(table
            .resolve_custom(b"P001", b"LPrs", 0)
            .unwrap()
            .is_bindable());
    }

    /// 装饰拼名（无 S/D；numVar=1 裸名/numVar>1 数字）。
    #[test]
    fn doodad_forms() {
        let band = doodad_band();
        let t = DoodadModelTable::from_band(&band);
        assert_eq!(
            t.resolve(b"LPrs", 2),
            DoodadModelPath::Resolved {
                mpq_path: "Doodads\\P\\RiverRushes2.mdx".into(),
                evidence: DOODAD_EVIDENCE,
            }
        );
        assert_eq!(
            t.resolve(b"LPlp", 0),
            DoodadModelPath::Resolved {
                mpq_path: "Doodads\\P\\LillyPad.mdx".into(),
                evidence: DOODAD_EVIDENCE,
            }
        );
        assert_eq!(
            t.resolve(b"LPrs", 4),
            DoodadModelPath::VariantOutOfRange { variant: 4 }
        );
        assert_eq!(t.resolve(b"LTlt", 0), DoodadModelPath::NoRow);
    }

    /// 单位拼名（file+.mdx；bit31 门结构化拒绝）。
    #[test]
    fn unit_forms() {
        let band = unit_band();
        let t = UnitModelTable::from_band(&band);
        assert_eq!(
            t.resolve(b"hfoo"),
            UnitModelPath::Resolved {
                mpq_path: "units\\human\\Footman\\Footman.mdx".into(),
                evidence: UNIT_EVIDENCE,
            }
        );
        assert_eq!(t.resolve(b"LTlt"), UnitModelPath::NoRow);
        // bit31 样本（语料零样本——拒绝臂单测覆盖）。
        let src = b"ID;PWXL;N;E\r\nB;X3;Y2;D0\r\n\
                    C;X1;Y1;K\"unitUIID\"\r\nC;X2;Y1;K\"file\"\r\nC;X3;Y1;K\"fileVerFlags\"\r\n\
                    C;X1;Y2;K\"hvfy\"\r\nC;X2;Y2;K\"units\\X\"\r\nC;X3;Y2;K2147483648\r\nE\r\n";
        let b2 = StdBand::load("Units\\UnitUI", 0, src).unwrap();
        let t2 = UnitModelTable::from_band(&b2);
        assert_eq!(
            t2.resolve(b"hvfy"),
            UnitModelPath::FileVerFlagsVariant {
                reason: UNIT_VERFLAGS_UNPROVEN_REASON
            }
        );
    }
}
