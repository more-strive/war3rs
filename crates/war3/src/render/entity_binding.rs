//! 实体→模型绑定解析层（E-0229 × E-0235 消费·实体模型绑定刀；2026-11-16）。
//!
//! 契约=`.zcode/plans/plan-entity-model-binding-20261116.md`。本模块把
//! [`crate::world_entities::EntityInstance`] 的**已证字段**投影为可审计的
//! 绑定计划，并把**未证面**显式挂在审计链上——不凭 fourCC 猜模型路径。
//!
//! 证据四维 + 两未证（查库结论，零新取证）：
//! - 对象类型=已证（E-0229 事实F-2 doo type 4CC 插入键 FUN_6f757030 /
//!   事实A-2 定义门 FUN_6f751980 / 事实X-1 描述符↔工厂；产品面
//!   [`crate::world_entities::EntityInstance::obj_id`]）；
//! - 变体=**字段已证 / 映射未证**（E-0229 事实E-2 第二 u32 选择值 0..9；
//!   未决16 per-type 上限 `vt+0xdc` 未逐体）；
//! - 位置/旋转/缩放=已证（E-0229 事实E-2 七浮点定名表；产品面
//!   [`crate::mapload::DooPlacement`]）→ [`ModelTransform`]；
//! - 模型路径=单位/装饰域**未证 U-ER-1**（UnitUI/DoodadData `file` 域消费
//!   零取证）——[`ModelSource::EntityDriven`] 只产 [`ModelResolution::
//!   Unresolved`]，永不产猜测路径；**destructable 域已证**（E-0249 面①
//!   事实C：`<file><N>.mdx` 变体语料机制定谳——2026-11-18 场景实体驱动链刀）
//!   → [`ModelSource::EntityDrivenDestructable`]（解析体=
//!   [`crate::render::entity_model_source`]）；显式语料档=
//!   [`ModelSource::ExplicitCorpus`] 沿用；
//! - 玩家颜色=**未证**（库内仅 UI 队伍颜色 E-0163/E-0195、JASS
//!   `ConvertPlayerColor` 句柄 E-0211、UnitUI 英雄界面 `green`，均非实体
//!   渲染染色）→ [`BindingEvidence::player_color`] 显式标未证，不产颜色值；
//! - 动画序列=解析已证（E-0235 刀1 SEQS）/ 实体级选择未证 U-ER-3 →
//!   [`SequenceBinding::source`] = `FirstLoopCarry` 承载，不实现状态机。
//!
//! **来源两分（任务红线）**：[`ModelSource::ExplicitCorpus`] =
//! 「显式语料模型」；[`ModelSource::EntityDriven`] /
//! [`ModelSource::EntityDrivenDestructable`] =「真实实体驱动模型」（前者
//! 未证沿留；后者 destructable 域已证）。
//!
//! **零行为**：静态绑定解析 + 放置变换 + 审计，无移动/战斗/寻路/AI。

use std::collections::HashMap;

use crate::mapload::DooPlacement;
use crate::render::anima::Xform;
use crate::world_entities::{EntityId, EntityInstance};

// ===== 未证面常量（机器可核对；禁止猜测的边界） =====

/// 实体→模型路径未证（U-ER-1 单位/装饰域沿留；destructable 域已由 E-0249
/// 面① 语料机制闭合——2026-11-18 场景实体驱动链刀勘正）。
pub const UER1_MODEL_PATH_REASON: &str =
    "实体→模型路径未证（U-ER-1 单位/装饰域：UnitUI/DoodadData file 域消费零取证；destructable 域=E-0249 已闭）";
/// 玩家颜色实体染色未证。
pub const PLAYER_COLOR_UNPROVEN_REASON: &str =
    "实体渲染玩家颜色未证（库内仅 UI 队伍颜色 E-0163/E-0195 与 JASS ConvertPlayerColor E-0211）";
/// 变体→模型路径映射未证（E-0229 未决16）。
pub const VARIANT_MAPPING_UNPROVEN_REASON: &str =
    "变体→模型路径映射未证（E-0229 未决16：per-type 上限 vt+0xdc SLK 列未逐体）";
/// 实体级序列选择未证（U-ER-3）。
pub const SEQUENCE_SELECTION_UNPROVEN_REASON: &str =
    "实体级序列选择未证（U-ER-3：首循环序列承载，无状态机）";

// ===== 模型来源（三分） =====

/// 模型来源（任务红线：显式语料模型 vs 真实实体驱动模型两分；destructable
/// 域实体驱动已证=第三来源，2026-11-18 场景实体驱动链刀）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelSource {
    /// 显式语料模型：调用方显式声明 obj_id → 已证 MDX/MDL 语料档 + 证据锚。
    /// 绑定产物**不是**引擎从实体数据解析出的路径。
    ExplicitCorpus {
        /// 证据锚（如 `E-0235 锚一 MainMenu3d.mdx sha256 cc2f5bc7…`）。
        evidence: &'static str,
    },
    /// 真实实体驱动模型（单位/装饰域）：U-ER-1 未证。
    /// 本来源永不产路径（只产出 [`ModelResolution::Unresolved`]）。
    EntityDriven,
    /// 真实实体驱动模型（destructable 域已证）：引擎从对象数据 file 域+变体
    /// 选择解析路径——E-0249 面① 事实C 语料机制定谳（`<file><N>.mdx`；
    /// 解析体=[`crate::render::entity_model_source::DestructableModelTable`]）。
    EntityDrivenDestructable {
        /// 证据锚（=[`crate::render::entity_model_source::DESTRUCTABLE_CORPUS_EVIDENCE`]）。
        evidence: &'static str,
    },
}

impl ModelSource {
    /// 是否=显式语料模型。
    pub fn is_explicit_corpus(&self) -> bool {
        matches!(self, ModelSource::ExplicitCorpus { .. })
    }
    /// 是否=真实实体驱动模型（destructable 已证域含入）。
    pub fn is_entity_driven(&self) -> bool {
        matches!(
            self,
            ModelSource::EntityDriven | ModelSource::EntityDrivenDestructable { .. }
        )
    }
    /// 证据锚（显式语料档与 destructable 实体驱动域有；未证域无）。
    pub fn evidence(&self) -> Option<&'static str> {
        match self {
            ModelSource::ExplicitCorpus { evidence }
            | ModelSource::EntityDrivenDestructable { evidence } => Some(evidence),
            ModelSource::EntityDriven => None,
        }
    }
}

// ===== 解析三态（无静默回退） =====

/// 模型解析三态。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelResolution {
    /// 命中显式语料声明（可绑定）。
    Resolved {
        obj_id: [u8; 4],
        mpq_path: String,
        source: ModelSource,
    },
    /// 未证（U-ER-1）——实体驱动路径源零取证，禁止凭 fourCC 猜路径。
    Unresolved {
        obj_id: [u8; 4],
        reason: &'static str,
    },
    /// 显式声明存在但模型资源不可得——显式记录，绑定层拒绝。
    Missing {
        obj_id: [u8; 4],
        mpq_path: String,
        reason: &'static str,
    },
}

impl ModelResolution {
    /// 是否可进入绑定（仅 Resolved）。
    pub fn is_bindable(&self) -> bool {
        matches!(self, ModelResolution::Resolved { .. })
    }
    /// 对象 id。
    pub fn obj_id(&self) -> [u8; 4] {
        match self {
            ModelResolution::Resolved { obj_id, .. }
            | ModelResolution::Unresolved { obj_id, .. }
            | ModelResolution::Missing { obj_id, .. } => *obj_id,
        }
    }
}

// ===== 放置变换（位置/旋转/缩放接入） =====

/// 实体放置变换（E-0229 事实E-2 七浮点 → T·Rz·S；静态放置承载，非运行期移动）。
///
/// **工程承载声明（未证处不冒充原版）**：单角 `rotation` → Z 轴 yaw
/// （原版轴向未逐体，doo 只录一角）；`scale_*==0` = 引擎随机区间
/// （vt+0x110/0x114/0x118 未逐体，E-0229 未决16）——本层原样承载记录值，
/// 不产随机数。作用序 = 先缩放、再绕 Z 旋转、后平移（列主序矩阵同序）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModelTransform {
    /// 平移（世界 xyz）= DooPlacement.f0/f1/f2。
    pub translation: [f32; 3],
    /// 绕 Z 旋转角（弧度）= DooPlacement.f3。
    pub rotation_z: f32,
    /// 三轴缩放 = DooPlacement.f4/f5/f6。
    pub scale: [f32; 3],
}

impl ModelTransform {
    /// 单位变换（无放置字段 / w3u 来源）。
    pub fn identity() -> Self {
        ModelTransform {
            translation: [0.0; 3],
            rotation_z: 0.0,
            scale: [1.0; 3],
        }
    }

    /// 由已证七浮点构造（原始值对拍面=[`DooPlacement::as_raw`]）。
    pub fn from_placement(p: &DooPlacement) -> Self {
        ModelTransform {
            translation: [p.x, p.y, p.z],
            rotation_z: p.rotation,
            scale: [p.scale_x, p.scale_y, p.scale_z],
        }
    }

    /// 是否单位变换。
    pub fn is_identity(&self) -> bool {
        self.translation == [0.0; 3] && self.rotation_z == 0.0 && self.scale == [1.0; 3]
    }

    /// 作用到局部点（S → Rz → T；确定性，无随机数）。
    pub fn apply(&self, local: [f32; 3]) -> [f32; 3] {
        let sx = local[0] * self.scale[0];
        let sy = local[1] * self.scale[1];
        let sz = local[2] * self.scale[2];
        let (c, s) = (self.rotation_z.cos(), self.rotation_z.sin());
        [
            sx * c - sy * s + self.translation[0],
            sx * s + sy * c + self.translation[1],
            sz + self.translation[2],
        ]
    }

    /// 列主序 4×4 矩阵（审计/调试面；与 [`Xform`] 同族）。
    pub fn matrix(&self) -> Xform {
        let (c, s) = (self.rotation_z.cos(), self.rotation_z.sin());
        [
            self.scale[0] * c,
            self.scale[0] * s,
            0.0,
            0.0,
            -self.scale[1] * s,
            self.scale[1] * c,
            0.0,
            0.0,
            0.0,
            0.0,
            self.scale[2],
            0.0,
            self.translation[0],
            self.translation[1],
            self.translation[2],
            1.0,
        ]
    }
}

// ===== 序列绑定（首循环承载） =====

/// 序列绑定（E-0235 刀1 SEQS 解析面 + 刀10 首循环承载）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SequenceBinding {
    /// 序列名（如 `Stand`）。
    pub name: String,
    /// 帧区间 [start, end)。
    pub interval: (u32, u32),
    /// 非循环旗（首循环承载恒 0；非循环序列不进首程）。
    pub non_looping: u32,
    /// 选择来源（承载声明；实体级状态选择=U-ER-3 未证）。
    pub source: &'static str,
}

// ===== 证据链审计 =====

/// 证据链状态（已证 token / 未证 reason 两分）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvidenceState {
    /// 已证（附证据 token）。
    Proven(&'static str),
    /// 未证（附 reason；不产猜测值）。
    Unproven(&'static str),
}

impl EvidenceState {
    pub fn is_proven(&self) -> bool {
        matches!(self, EvidenceState::Proven(_))
    }
    pub fn is_unproven(&self) -> bool {
        matches!(self, EvidenceState::Unproven(_))
    }
}

/// 绑定证据链审计（对象类型/变体/放置/模型路径/玩家颜色/序列选择）。
#[derive(Debug, Clone, PartialEq)]
pub struct BindingEvidence {
    /// 对象类型（已证：doo type 4CC 插入键 + 定义门 / 对象表来源）。
    pub object_type: EvidenceState,
    /// 变体选择值（已证字段；无放置字段=0）。
    pub variant_value: u32,
    /// 变体→模型路径映射（未证 E-0229 未决16）。
    pub variant_mapping: EvidenceState,
    /// 放置七浮点（已证；无放置字段=None）。
    pub placement: Option<[f32; 7]>,
    /// 玩家颜色实体染色（未证；不产颜色值）。
    pub player_color: EvidenceState,
    /// 实体级序列选择（未证 U-ER-3；首循环承载另见 [`SequenceBinding`]）。
    pub sequence_selection: EvidenceState,
}

// ===== 绑定计划 =====

/// 绑定计划（实体 + 解析三态 + 变换 + 证据链）。
#[derive(Debug, Clone, PartialEq)]
pub struct ModelBindingPlan {
    pub entity: EntityId,
    pub obj_id: [u8; 4],
    pub resolution: ModelResolution,
    pub transform: ModelTransform,
    pub evidence: BindingEvidence,
}

impl ModelBindingPlan {
    /// 未证面 four 清单（机器可核对；审计面）。
    pub fn unproven_reasons(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if let EvidenceState::Unproven(r) = self.evidence.variant_mapping {
            out.push(r);
        }
        if let EvidenceState::Unproven(r) = self.evidence.player_color {
            out.push(r);
        }
        if let EvidenceState::Unproven(r) = self.evidence.sequence_selection {
            out.push(r);
        }
        if let ModelResolution::Unresolved { reason, .. } = self.resolution {
            out.push(reason);
        }
        out
    }
}

// ===== 显式声明表 =====

/// 显式声明（内部态；present / absent 两分）。
#[derive(Debug, Clone, PartialEq, Eq)]
enum Declaration {
    Present {
        mpq_path: String,
        evidence: &'static str,
    },
    Absent {
        mpq_path: String,
        reason: &'static str,
    },
}

/// 显式模型声明表（调用方提供的「显式语料模型」清单；零猜测）。
///
/// - [`Self::declare`]：obj_id → 已证语料档路径 + 证据锚；
/// - [`Self::declare_missing`]：路径已知但资源不可得——显式记录缺失，
///   绑定层据此拒绝，绝不静默回退到错误模型；
/// - 未声明的 obj_id → [`ModelResolution::Unresolved`]（U-ER-1）。
#[derive(Debug, Clone, Default)]
pub struct ModelBindingTable {
    declarations: HashMap<[u8; 4], Declaration>,
}

impl ModelBindingTable {
    pub fn new() -> Self {
        Self::default()
    }

    /// 声明显式语料模型（返回 true=新条目，false=覆盖既有）。
    pub fn declare(
        &mut self,
        obj_id: [u8; 4],
        mpq_path: impl Into<String>,
        evidence: &'static str,
    ) -> bool {
        self.declarations
            .insert(
                obj_id,
                Declaration::Present {
                    mpq_path: mpq_path.into(),
                    evidence,
                },
            )
            .is_none()
    }

    /// 显式声明模型缺失（资源不可得；返回 true=新条目）。
    pub fn declare_missing(
        &mut self,
        obj_id: [u8; 4],
        mpq_path: impl Into<String>,
        reason: &'static str,
    ) -> bool {
        self.declarations
            .insert(
                obj_id,
                Declaration::Absent {
                    mpq_path: mpq_path.into(),
                    reason,
                },
            )
            .is_none()
    }

    /// 声明数。
    pub fn len(&self) -> usize {
        self.declarations.len()
    }
    pub fn is_empty(&self) -> bool {
        self.declarations.is_empty()
    }
    pub fn contains(&self, obj_id: &[u8; 4]) -> bool {
        self.declarations.contains_key(obj_id)
    }

    /// 该 obj_id 的已声明路径（present/absent 皆返回；未声明 None）。
    pub fn declared_path(&self, obj_id: &[u8; 4]) -> Option<&str> {
        self.declarations.get(obj_id).map(|d| match d {
            Declaration::Present { mpq_path, .. } | Declaration::Absent { mpq_path, .. } => {
                mpq_path.as_str()
            }
        })
    }

    /// 解析三态（纯 obj_id 面）。
    pub fn resolve(&self, obj_id: &[u8; 4]) -> ModelResolution {
        match self.declarations.get(obj_id) {
            Some(Declaration::Present { mpq_path, evidence }) => ModelResolution::Resolved {
                obj_id: *obj_id,
                mpq_path: mpq_path.clone(),
                source: ModelSource::ExplicitCorpus {
                    evidence: *evidence,
                },
            },
            Some(Declaration::Absent { mpq_path, reason }) => ModelResolution::Missing {
                obj_id: *obj_id,
                mpq_path: mpq_path.clone(),
                reason: *reason,
            },
            None => ModelResolution::Unresolved {
                obj_id: *obj_id,
                reason: UER1_MODEL_PATH_REASON,
            },
        }
    }

    /// 由实体物化绑定计划（已证字段投影 + 未证面显式挂账）。
    pub fn plan(&self, entity: &EntityInstance) -> ModelBindingPlan {
        let obj_id = entity.obj_id;
        let resolution = self.resolve(&obj_id);
        let placement_fields = entity.placement_fields();
        let (transform, placement, variant_value) = match placement_fields {
            Some(pf) => (
                ModelTransform::from_placement(&pf.placement),
                Some(pf.placement.as_raw()),
                pf.variant,
            ),
            None => (ModelTransform::identity(), None, 0),
        };
        let object_type = match &entity.source {
            crate::world_entities::EntitySource::Doo { .. } => EvidenceState::Proven(
                "doo type 4CC 插入键 FUN_6f757030 + 族带/对象档定义门 FUN_6f751980（E-0229 事实F-2/A-2）",
            ),
            crate::world_entities::EntitySource::ObjectTable { .. } => EvidenceState::Proven(
                "对象表双表来源 + 五带定义门（E-0229 事实X-1）",
            ),
            crate::world_entities::EntitySource::ScriptUnit { .. } => EvidenceState::Proven(
                "脚本工厂调用面 unit_id 实参（E-0253 §3 CreateUnit/CreateUnitAtLoc 工厂）",
            ),
        };
        ModelBindingPlan {
            entity: entity.entity_id,
            obj_id,
            resolution,
            transform,
            evidence: BindingEvidence {
                object_type,
                variant_value,
                variant_mapping: EvidenceState::Unproven(VARIANT_MAPPING_UNPROVEN_REASON),
                placement,
                player_color: EvidenceState::Unproven(PLAYER_COLOR_UNPROVEN_REASON),
                sequence_selection: EvidenceState::Unproven(SEQUENCE_SELECTION_UNPROVEN_REASON),
            },
        }
    }
}

/// 由已证 MDLX 模型取首循环序列（E-0235 刀10 承载；无序列=None）。
pub fn first_loop_sequence(model: &crate::model::MdlxModel) -> Option<SequenceBinding> {
    model
        .sequences
        .iter()
        .find(|s| s.non_looping == 0)
        .map(|s| SequenceBinding {
            name: s.name.clone(),
            interval: s.interval,
            non_looping: s.non_looping,
            source: "FirstLoopCarry",
        })
}
