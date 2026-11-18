//! 实体→模型资源解析源：destructable 域（E-0249 面① 消费；2026-11-18 场景
//! 实体驱动链刀）。
//!
//! 证据契约=`.zcode/plans/worldscene-e0249-20261118.md` C1。消费面：
//! - **E-0249 事实A**：CDestructableDB 装载带 `Units\DestructableData`（键
//!   `DestructableID`；41 字段名表，e2="file" 字节实证）——`file` 列=模型基名
//!   （无扩展名）的 DB 域锚；
//! - **E-0249 事实C（语料机制定谳）**：`<file><N>{,D,S}.mdx`——N=变体下标域
//!   0..9、D/S=生命态后缀；**活态=裸数字后缀**（rec0 锚：LTlt variant=4 →
//!   `Doodads\Terrain\LordaeronTree\LordaeronTree4.mdx`，war3.mpq 在档 6713B
//!   sha256 `c9d26494…f0113`）；
//! - **E-0235 事实⑧**：装载分派体扩展名探针（`.mdl`→改写 'x' 按 `.mdx` 优先
//!   开档）——file 列裸名直接拼 `.mdx` 与该序一致；
//! - **E-0229 事实E-2**：变体 raw `0xffffffff` ∨ ≥per-type 上限 → 引擎随机
//!   （随机体未证——**拒绝解析**，不产随机数）。
//!
//! 未证面（结构化拒绝，不猜不吞）：
//! - **死态 D/S 二选一未证**（E-0249 R2：D/S=生命态后缀域已证、选择体未逐）
//!   → [`DestructableModelPath::DeadUnresolved`]；
//! - 单位域（UnitUI file 列消费）与装饰域（Doodads\Doodads）=U-ER-1 沿留，
//!   归 [`crate::render::entity_binding`]；本模块只闭 destructable 族。
//!
//! 零行为：纯路径解析（字符串装配+域门），不读档不建 GPU 对象。

use crate::objdb::StdBand;

/// file 列列名（destructable 表字段序 2——e2="file" 字节实证，E-0249 事实A）。
pub const DESTRUCTABLE_FILE_COLUMN: &[u8] = b"file";

/// 语料机制证据锚（Resolved 产物的 source 证据 token）。
pub const DESTRUCTABLE_CORPUS_EVIDENCE: &str =
    "E-0249 面① 事实C：<file><N>.mdx 变体语料机制定谳（LTlt v4→LordaeronTree4.mdx）";

/// 死态模型后缀选择未证（E-0249 R2）。
pub const DEAD_STATE_UNPROVEN_REASON: &str =
    "死态模型 D/S 后缀选择未证（E-0249 R2：生命态后缀域已证、选择体未逐）";

/// 变体随机域未证（E-0229 事实E-2）。
pub const RANDOM_VARIANT_UNPROVEN_REASON: &str =
    "变体随机域未证（E-0229 事实E-2：raw 0xffffffff→引擎随机，随机体未证）";

/// 变体合法域上界（语料 N=0..9——E-0249 事实C：同前缀在档名恰 30 个=
/// N(0..9)×{裸,D,S}）。
pub const VARIANT_DOMAIN_MAX: u32 = 9;

/// destructable 模型路径解析结局。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DestructableModelPath {
    /// 活态拼名成功（`<file><N>.mdx`）。
    Alive {
        /// 档内路径（原样大小写装配）。
        mpq_path: String,
        /// 语料机制证据锚（=[`DESTRUCTABLE_CORPUS_EVIDENCE`]）。
        evidence: &'static str,
    },
    /// 死态（生命=0）——D/S 后缀选择未证，拒绝解析。
    DeadUnresolved { reason: &'static str },
    /// 变体随机域（0xffffffff）——随机体未证，拒绝解析。
    RandomVariant { reason: &'static str },
    /// 变体越语料机制域（>9；per-type 上限 vt+0xdc 未装载——保守按语料域拒）。
    VariantOutOfRange { variant: u32 },
    /// 行在档但 file 列空/未写（结构化缺失，不猜替代）。
    EmptyFile,
    /// 对象 id 不在 destructable 族带行表（装饰/单位/未知域——归各自域）。
    NoRow,
    /// 族带缺 file 列（语料异常面；1.27 良构语料不触发）。
    NoFileColumn,
}

impl DestructableModelPath {
    /// 是否可绑定（仅活态拼名）。
    pub fn is_bindable(&self) -> bool {
        matches!(self, DestructableModelPath::Alive { .. })
    }

    /// 解析拒绝短述（审计面；成功=None）。
    pub fn reject_reason(&self) -> Option<&'static str> {
        match self {
            DestructableModelPath::Alive { .. } => None,
            DestructableModelPath::DeadUnresolved { reason }
            | DestructableModelPath::RandomVariant { reason } => Some(reason),
            DestructableModelPath::VariantOutOfRange { .. } => {
                Some("变体越语料机制域 0..9（per-type 上限 vt+0xdc 未装载）")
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
}

impl<'a> DestructableModelTable<'a> {
    /// 由族带标准带构造。
    pub fn from_band(band: &'a StdBand) -> Self {
        DestructableModelTable { band }
    }

    /// file 列基名（行在档且非空；lossy 文本投影——SLK 语料为 ASCII 路径）。
    pub fn file_base(&self, obj_id: &[u8; 4]) -> Option<String> {
        let cell = self.band.cell(obj_id, DESTRUCTABLE_FILE_COLUMN)?;
        let s = String::from_utf8_lossy(&cell.value).trim().to_string();
        (!s.is_empty()).then_some(s)
    }

    /// 解析（契约 C1 三态表）。
    ///
    /// `life_percent`：doo 行区首字节（[`crate::mapload::DooRowArea`]——
    /// E-0229 事实C-2）；`Some(0)`=死态域（活/死分域见 E-0249 事实B
    /// pathTex 门同构），`None`/`Some(_)`=活态域。
    pub fn resolve(
        &self,
        obj_id: &[u8; 4],
        variant: u32,
        life_percent: Option<u8>,
    ) -> DestructableModelPath {
        if !self.band.has_row(obj_id) {
            return DestructableModelPath::NoRow;
        }
        if life_percent == Some(0) {
            return DestructableModelPath::DeadUnresolved {
                reason: DEAD_STATE_UNPROVEN_REASON,
            };
        }
        let Some(base) = self.file_base(obj_id) else {
            return if self.band.cell(obj_id, DESTRUCTABLE_FILE_COLUMN).is_some() {
                DestructableModelPath::EmptyFile
            } else {
                DestructableModelPath::NoFileColumn
            };
        };
        if variant == 0xffff_ffff {
            return DestructableModelPath::RandomVariant {
                reason: RANDOM_VARIANT_UNPROVEN_REASON,
            };
        }
        if variant > VARIANT_DOMAIN_MAX {
            return DestructableModelPath::VariantOutOfRange { variant };
        }
        DestructableModelPath::Alive {
            mpq_path: format!("{base}{variant}.mdx"),
            evidence: DESTRUCTABLE_CORPUS_EVIDENCE,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 合成最小 SLK（wire 形=render_terrain_texture_e0212 同款；行列索引面
    /// 复用 StdBand 解析器——词法层既有回归在 slk_e0229/objdb_e0229）。
    fn band_from_slk() -> StdBand {
        let src = b"ID;PWXL;N;E\r\n\
                    B;X2;Y2;D0\r\n\
                    C;X1;Y1;K\"DestructableID\"\r\n\
                    C;X2;Y1;K\"file\"\r\n\
                    C;X1;Y2;K\"LTlt\"\r\n\
                    C;X2;Y2;K\"Doodads\\Terrain\\X\"\r\n\
                    E\r\n";
        StdBand::load("Units\\DestructableData", 0, src).expect("合成 SLK 解析")
    }

    /// 变体装配序：基名+数字+.mdx（零随机零猜）。
    #[test]
    fn variant_assembly_domain() {
        let band = band_from_slk();
        let t = DestructableModelTable::from_band(&band);
        assert_eq!(t.file_base(b"LTlt").as_deref(), Some("Doodads\\Terrain\\X"));
        assert_eq!(
            t.resolve(b"LTlt", 4, Some(100)),
            DestructableModelPath::Alive {
                mpq_path: "Doodads\\Terrain\\X4.mdx".into(),
                evidence: DESTRUCTABLE_CORPUS_EVIDENCE,
            }
        );
        // None 生命域（无行区记录）=活态域承载。
        assert!(t.resolve(b"LTlt", 0, None).is_bindable());
    }

    /// 拒绝面四臂：死态/随机/越域/无行。
    #[test]
    fn reject_arms() {
        let band = band_from_slk();
        let t = DestructableModelTable::from_band(&band);
        assert_eq!(
            t.resolve(b"LTlt", 0, Some(0)),
            DestructableModelPath::DeadUnresolved {
                reason: DEAD_STATE_UNPROVEN_REASON
            }
        );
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
        // file 列未写格（行在档）=EmptyFile；未知列名访问=None。
        let nofile = {
            let src = b"ID;PWXL;N;E\r\nB;X1;Y2;D0\r\nC;X1;Y1;K\"DestructableID\"\r\nC;X1;Y2;K\"ATtr\"\r\nE\r\n";
            StdBand::load("Units\\DestructableData", 0, src).expect("合成 SLK 解析（无 file 列）")
        };
        let t2 = DestructableModelTable::from_band(&nofile);
        assert_eq!(
            t2.resolve(b"ATtr", 1, None),
            DestructableModelPath::NoFileColumn
        );
    }
}
