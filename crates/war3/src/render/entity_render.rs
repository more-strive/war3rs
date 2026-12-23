//! 实体→模型渲染生命周期（E-0235 消费·实体渲染刀；2026-11-16）。
//!
//! 契约=`.zcode/plans/plan-entity-render-20261116.md`。消费面：
//! - **E-0235 刀10·⑤班+E-0260 ②**（[`crate::render::anima`] 骨架求值+CPU
//!   蒙皮承载）——其工程承载声明（线性插值承载/四元数 wxyz 布局未证/
//!   0x30 调色板蒙皮=逐式转录零加权/多骨组=首员承载 U-① 未定谳/序列选一=
//!   首循环）全部继承，本模块不新增承载、不开新语义（2026-11-27 注：四元数
//!   分量序已由 E-0302 事实⑨定谳为 (x,y,z,w)、多骨组＝等权平均 E-0276 ④——
//!   `anima` 共享代码已改，本模块经继承随之生效；**对局实体路径的采样已改走 E-0332 落码契约 7**
//!   （2026-12-05 UANIM-W：`Skeleton::evaluate_in_sequence`＋骨调色板 `T(−P)·W`——键范围与
//!   枢轴差的引擎语义自此在实体路径生效；旧整轨入口 `Skeleton::evaluate` 只余旧组合层与测试对照）；
//! - **E-0235 刀2/刀3**（[`crate::render::model3d::ModelMesh`] GEOS 合批+材质
//!   配对三源定谳+纹理槽解析；灰部件白贴图回退=刀3 既有承载）；
//! - **E-0229 增补十二**（[`crate::world_entities::EntityId`] 实体锚；实体=静态
//!   审计对象零行为——本模块只挂渲染绑定，不越界）；
//! - **E-0231/E-0212 tick 纪律**：动画时间=**显式入参**（帧驱动时间戳同族
//!   `i32` 毫秒），本模块零墙钟（不读任何系统时钟）。
//!
//! 生命周期：`bind`（模型/纹理/节点三门）→ `snapshot(entity, game_time_ms)`
//! （CPU 蒙皮渲染快照）→ `destroy`（释放绑定）。三失败面显式：
//! 模型缺失=[`BindError::ModelMissing`]（绑定拒绝）；节点缺失=
//! [`BindError::NodeMissing`]（GNDX 骨下标越骨架节点域，绑定拒绝）；纹理缺失=
//! 软记录（绑定报告+审计+快照部件面三处可见——渲染垫图沿刀3 白贴图承载，
//! 引擎侧缺纹理行为未证不猜测）。
//!
//! **未决沿留（证据空洞，登记在计划文件 U-ER-1..4，不实现不猜测）**：
//! 实体→模型路径解析源（UnitUI/DoodadData 侧 file 域候选零取证）——绑定收
//! 显式已解析资源 [`ModelResource`]；引擎侧渲染对象生命周期真身（vt+0x10c
//! 动画求值体=E-0235 ah/ai/aj 沿留①）；实体级序列选择（单位行为面）；缺纹理
//! 引擎行为。
//!
//! **模块承载状态**：已入 lib（`render/mod.rs` 注册，2026-11-16 渲染链接线
//! 收口刀执行 `plan-entity-render-20261116.md` 尾晋升请求；前 `#[path]`
//! 双编译形态退役，测试经 `war3::render::entity_render` 正式引用）。

use crate::model::MdlxModel;
use crate::render::anima::{palette_transform_vertex, Skeleton, VertexNodeMap, Xform};
use crate::render::entity_binding::{
    first_loop_sequence, ModelBindingPlan, ModelSource, ModelTransform, SequenceBinding,
};
use crate::render::model3d::ModelMesh;
use crate::world_entities::EntityId;

/// 模型资源（绑定输入；模型缺失面显式承载——解析失败/缺档由调用侧归并为
/// [`ModelResource::Missing`]，本模块不接触装载链）。
pub enum ModelResource {
    /// 已解析模型（MDLX 容器产物——E-0235 刀1..12 全节解析面）。
    Present(MdlxModel),
    /// 缺失（路径+短述；绑定拒绝面）。
    Missing { path: String, reason: &'static str },
}

/// 绑定失败（模型/节点硬面+生命周期面；沿 `InstantiateError::reason` 惯例）。
#[derive(Debug, Clone, PartialEq)]
pub enum BindError {
    /// 模型缺失（来源门：资源不在场——绑定拒绝）。
    ModelMissing {
        entity: EntityId,
        path: String,
        reason: &'static str,
    },
    /// 节点缺失（组链组员节点 id 越骨架节点域——`node`≥`node_count`；绑定
    /// 拒绝。零节点模型的 GNDX 不消费=bind pose 承载，不入本面）。
    NodeMissing {
        entity: EntityId,
        node: u32,
        node_count: usize,
    },
    /// 组下标越组数（GNDX≥组数——组链消费刀新增失败面；绑定拒绝）。
    GroupIndexOutOfRange {
        entity: EntityId,
        group: u8,
        group_count: usize,
    },
    /// MTGC/MATS 表失配（sum≠MATS 数——结构化拒绝）。
    GroupTableMismatch {
        entity: EntityId,
        sum: usize,
        mats: usize,
    },
    /// 生命周期面：实体已有绑定（须先 `destroy`）。
    AlreadyBound { entity: EntityId },
    /// 生命周期面：实体未绑定（snapshot/destroy 无对象）。
    EntityNotBound { entity: EntityId },
    /// 采样序列号越界（契约 7 有状态入口 [`EntityRenderRegistry::snapshot_at`]：`seq` ≥ 绑定模型的序列数）。
    SequenceOutOfRange {
        entity: EntityId,
        seq: usize,
        count: usize,
    },
    /// 队色下标越声明色谱域（per-instance owner 接线 [`EntityRenderRegistry::bind_with_owner`]：
    /// `index` ≥ 声明谱 16——绑定拒绝；引擎越域解析面 FUN_6f31f0d0 未转录不猜回退）。
    TeamColorIndexOutOfRange {
        entity: EntityId,
        index: u32,
        count: u32,
    },
}

impl BindError {
    /// 失败原因短述（审计面）。
    pub fn reason(&self) -> &'static str {
        match self {
            BindError::ModelMissing { .. } => "模型资源缺失（来源门）",
            BindError::NodeMissing { .. } => "组员节点越带域（节点门）",
            BindError::GroupIndexOutOfRange { .. } => "GNDX 越组数（组门）",
            BindError::GroupTableMismatch { .. } => "MTGC/MATS 表失配（组门）",
            BindError::AlreadyBound { .. } => "实体已有渲染绑定（生命周期门）",
            BindError::EntityNotBound { .. } => "实体无渲染绑定（生命周期门）",
            BindError::SequenceOutOfRange { .. } => "采样序列号越界（契约 7 入参门）",
            BindError::TeamColorIndexOutOfRange { .. } => "队色下标越声明色谱域（队色输入门）",
        }
    }
}

/// 绑定报告（成功面一次性返回；审计态可再查 [`BindingAudit`]）。
#[derive(Debug, Clone, PartialEq)]
pub struct BindReport {
    pub node_count: usize,
    /// 循环序列周期（毫秒；anima 首循环承载——0=无序列）。
    pub period_ms: u32,
    pub parts: usize,
    pub vertices: usize,
    /// 骨架+逐顶点骨表齐备（快照走蒙皮路径）。
    pub animated: bool,
    /// 未 supplied 的引用纹理路径（`ModelMesh::texture_paths` 序；软记录面）。
    pub missing_textures: Vec<String>,
    /// 模型来源两分（显式语料 vs 实体驱动未证）——任务红线审计面。
    /// 旧 [`EntityRenderRegistry::bind`] 入口=显式语料承载（无解析层参与）。
    pub source: ModelSource,
    /// 首循环序列绑定（E-0235 刀10 承载；无序列=None）。
    pub sequence: Option<SequenceBinding>,
    /// 放置变换（静态 T·Rz·S；旧入口=单位）。
    pub transform: ModelTransform,
}

/// 绑定审计态（非借用元数据；重数据面走 `snapshot`）。
#[derive(Debug, Clone, PartialEq)]
pub struct BindingAudit {
    pub obj_id: [u8; 4],
    pub node_count: usize,
    pub period_ms: u32,
    pub parts: usize,
    pub vertices: usize,
    pub animated: bool,
    pub missing_textures: Vec<String>,
    pub source: ModelSource,
    pub sequence: Option<SequenceBinding>,
    pub transform: ModelTransform,
}

/// 快照部件纹理态（失败面逐部件可见）。
#[derive(Debug, Clone, PartialEq)]
pub enum PartTexture {
    /// 已供给（纹理表下标+路径）。
    Bound { slot: usize, path: String },
    /// 引用未供给（软记录面；渲染垫图沿刀3 白贴图承载）。
    Missing { path: String },
    /// 灰部件（replaceable≠0/无层——刀3 既有回退，不入缺失面）。
    GrayFallback,
}

/// 快照部件（索引区间进共享索引缓冲——`ModelMesh` 部件同构）。
#[derive(Debug, Clone, PartialEq)]
pub struct EntityPartSnapshot {
    pub index_range: (u32, u32),
    pub texture: PartTexture,
}

/// 实体渲染快照（CPU 面；自含顶点/索引/部件，GPU 上传层可直接消费——
/// 顶点 `{pos3,uv2}` 与 [`crate::render::model3d`] 20B 步长同形）。
#[derive(Debug, Clone, PartialEq)]
pub struct EntityRenderSnapshot {
    pub entity: EntityId,
    pub obj_id: [u8; 4],
    /// 显式 GameTick 时间原值（审计回放；模块零墙钟——调用方=帧驱动时间戳）。
    pub game_time_ms: i32,
    /// 序列域折算时刻（`rem_euclid(period)`；静态=0）。
    pub anim_time_ms: u32,
    pub period_ms: u32,
    pub animated: bool,
    /// CPU 蒙皮后顶点（静态=bind pose 原值）。
    pub vertices: Vec<[f32; 5]>,
    pub indices: Vec<u32>,
    pub parts: Vec<EntityPartSnapshot>,
    /// 全骨世界矩阵（静态=空表；审计/调试面）。
    pub bone_matrices: Vec<Xform>,
    /// 未供给纹理路径全集（与部件 `Missing` 态一致）。
    pub missing_textures: Vec<String>,
    /// 已接入的静态放置变换（审计回放；顶点已按此变换）。
    pub transform: ModelTransform,
    /// 首循环序列绑定（审计回放；实体级选择 U-ER-3 未证）。
    pub sequence: Option<SequenceBinding>,
    /// 模型来源两分（审计回放）。
    pub source: ModelSource,
}

impl EntityRenderSnapshot {
    /// 统计面（验收/审计锚）。
    pub fn stats(&self) -> EntitySnapshotStats {
        EntitySnapshotStats {
            vertices: self.vertices.len(),
            indices: self.indices.len(),
            parts: self.parts.len(),
            missing_textures: self.missing_textures.len(),
        }
    }
}

/// 快照统计。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntitySnapshotStats {
    pub vertices: usize,
    pub indices: usize,
    pub parts: usize,
    pub missing_textures: usize,
}

/// 单实体渲染绑定（模型+骨架+网格快照；随 `destroy` 整体 drop=释放）。
struct EntityBinding {
    obj_id: [u8; 4],
    mesh: ModelMesh,
    skeleton: Skeleton,
    /// 组链解析产物（E-0260 ②消费：GNDX 直索引+几何集带选通+调色板构建
    /// 侧表；`node_of_vertex`=带下标兼容审计面，零节点模型=空表）。
    vertex_nodes: VertexNodeMap,
    missing_textures: Vec<String>,
    animated: bool,
    /// 绑定来源两分（显式语料 vs 实体驱动未证）。
    source: ModelSource,
    /// 首循环序列（E-0235 刀10 承载）。
    sequence: Option<SequenceBinding>,
    /// 首循环序列在 SEQS 的下标（契约 7 无状态折算面的采样序列号；无循环序列＝`None`）。
    first_loop_index: Option<usize>,
    /// 静态放置变换（快照顶点已乘；旧入口=单位）。
    transform: ModelTransform,
}

impl EntityBinding {
    fn report(&self) -> BindReport {
        BindReport {
            node_count: self.skeleton.node_count(),
            period_ms: self.skeleton.period_ms,
            parts: self.mesh.parts.len(),
            vertices: self.mesh.vertices.len(),
            animated: self.animated,
            missing_textures: self.missing_textures.clone(),
            source: self.source.clone(),
            sequence: self.sequence.clone(),
            transform: self.transform,
        }
    }

    fn audit(&self) -> BindingAudit {
        BindingAudit {
            obj_id: self.obj_id,
            node_count: self.skeleton.node_count(),
            period_ms: self.skeleton.period_ms,
            parts: self.mesh.parts.len(),
            vertices: self.mesh.vertices.len(),
            animated: self.animated,
            missing_textures: self.missing_textures.clone(),
            source: self.source.clone(),
            sequence: self.sequence.clone(),
            transform: self.transform,
        }
    }
}

/// 实体渲染绑定仓（EntityId→绑定；生命周期单一源）。
#[derive(Default)]
pub struct EntityRenderRegistry {
    bindings: std::collections::HashMap<EntityId, EntityBinding>,
}

impl EntityRenderRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// 绑定模型资源（三门：模型在场/节点域/GNDX 越界；纹理=软记录）。
    ///
    /// `supplied_textures`=调用侧已解析纹理路径集（原样大小写精确匹配——
    /// `ModelMesh::texture_paths` 同源字符串）。旧入口=调用侧直接供给已解析
    /// 模型资源=显式语料承载（来源审计记 [`ModelSource::ExplicitCorpus`]，
    /// 变换=单位）；实体→模型路径解析与放置变换走 [`Self::bind_with_plan`]。
    pub fn bind(
        &mut self,
        entity: EntityId,
        obj_id: [u8; 4],
        resource: ModelResource,
        supplied_textures: &[&str],
    ) -> Result<BindReport, BindError> {
        self.bind_inner(
            entity,
            obj_id,
            resource,
            supplied_textures,
            ModelSource::ExplicitCorpus {
                evidence: "调用侧直接供给已解析模型资源（显式语料承载）",
            },
            ModelTransform::identity(),
            None,
        )
    }

    /// 按队色输入绑定（TEAMCOLOR-W 消费 (d)，e0279 增补（SPLAT-EV）B 节，2026-12-06）。
    ///
    /// 逐实例最小改法：模型资源共享、队色随玩家变 ⇒ 每实体绑定期独立建网格
    /// （[`ModelMesh::build_with_team`]），队色输入烘焙进部件纹理槽（replaceable==1/2
    /// →队色/队辉槽；引擎形＝逐模型对象写自身 geoset 材质表 FUN_6f339390 的 7 宿主
    /// 含 SetUnit 肖像 FUN_6f3bd260——产品逐实例方案是产品架构面，引擎侧「模型是否
    /// 跨单位共享、队列形何时冲刷」未取证）。两张队色纹理路径须由调用方计入
    /// `supplied_textures`（缺失面如实报 Missing）；批内混玩家＝逐实体各自带输入，
    /// 批渲染只读逐部件槽、无共享可变态。
    pub fn bind_with_team(
        &mut self,
        entity: EntityId,
        obj_id: [u8; 4],
        resource: ModelResource,
        supplied_textures: &[&str],
        team: &crate::render::model3d::TeamColorMeshInput,
    ) -> Result<BindReport, BindError> {
        self.bind_inner(
            entity,
            obj_id,
            resource,
            supplied_textures,
            ModelSource::ExplicitCorpus {
                evidence: "调用侧直接供给已解析模型资源（显式语料承载）",
            },
            ModelTransform::identity(),
            Some(team),
        )
    }

    /// 按队色下标逐实例绑定（per-instance owner 接线收尾——R293 TEAMFACE-W/R312
    /// TSMMAP-CLOSE 沿留①；e0279 消费注记十，2026-12-13）。
    ///
    /// 逐实例形＝绑定期按 owner 队色下标（[`owner_team_input`]）独立建网格
    /// （[`ModelMesh::build_with_team`]）——同模型不同 owner＝各自独立网格、批内
    /// 混玩家各自带输入（引擎 per-owner 运行期槽面＝FUN_6f339390(model, idx,
    /// fallback) 7 宿主形，e0279 增补（SPLAT-EV）A/B；产品逐实例方案是产品架构
    /// 面，引擎侧「模型是否跨单位共享、队列形何时冲刷」未取证）。`color_index`
    /// ＝**声明入参**（owner 玩家槽→队色下标解析面 FUN_6f31f0d0＝e0279 登记
    /// 常量 [`crate::render::team_colors::player_index::FN_RESOLVE_COLOR_INDEX`]
    /// 未转录——12=中性被动沿 R286 声明推断标注）；越声明谱 16＝
    /// [`BindError::TeamColorIndexOutOfRange`] 结构化拒绝（不猜中性回退）。其余
    /// 面与 [`Self::bind_with_team`] 全同（两张队色纹理路径须由调用方计入
    /// `supplied_textures`；旧入口零改动）。
    pub fn bind_with_owner(
        &mut self,
        entity: EntityId,
        obj_id: [u8; 4],
        resource: ModelResource,
        supplied_textures: &[&str],
        color_index: u32,
    ) -> Result<BindReport, BindError> {
        let count = crate::render::team_colors::TEAM_COLOR_COUNT as u32;
        let team = owner_team_input(color_index).ok_or(BindError::TeamColorIndexOutOfRange {
            entity,
            index: color_index,
            count,
        })?;
        self.bind_with_team(entity, obj_id, resource, supplied_textures, &team)
    }

    /// 按 [`ModelBindingPlan`] 绑定（实体模型绑定刀入口）。
    ///
    /// `plan.resolution` 三态硬门：未证 U-ER-1 / 显式缺失 → 拒绝（结构化
    /// [`BindError::ModelMissing`]，附 obj_id 与 reason），**绝不静默用错误
    /// 模型**；仅 [`crate::render::entity_binding::ModelResolution::Resolved`]
    /// 可进入绑定。绑定成功后静态放置变换随快照应用（顶点=T·Rz·S 后）。
    pub fn bind_with_plan(
        &mut self,
        plan: &ModelBindingPlan,
        resource: ModelResource,
        supplied_textures: &[&str],
    ) -> Result<BindReport, BindError> {
        let (source, declared_path) = match &plan.resolution {
            crate::render::entity_binding::ModelResolution::Resolved {
                mpq_path, source, ..
            } => (source.clone(), mpq_path.clone()),
            crate::render::entity_binding::ModelResolution::Unresolved {
                obj_id, reason, ..
            } => {
                return Err(BindError::ModelMissing {
                    entity: plan.entity,
                    path: format!("{:?}（未解析 obj_id）", obj_id),
                    reason,
                })
            }
            crate::render::entity_binding::ModelResolution::Missing {
                mpq_path, reason, ..
            } => {
                return Err(BindError::ModelMissing {
                    entity: plan.entity,
                    path: mpq_path.clone(),
                    reason,
                })
            }
        };
        // 显式声明已证但调用侧资源仍缺席 → 同样结构化拒绝（双门）。
        let inner = match resource {
            ModelResource::Present(m) => ModelResource::Present(m),
            ModelResource::Missing { .. } => {
                return Err(BindError::ModelMissing {
                    entity: plan.entity,
                    path: declared_path,
                    reason: "模型资源缺席（显式声明命中但资源未供给）",
                })
            }
        };
        self.bind_inner(
            plan.entity,
            plan.obj_id,
            inner,
            supplied_textures,
            source,
            plan.transform,
            None,
        )
    }

    /// 绑定内核（三失败面 + 来源/序列/变换审计落档）。
    fn bind_inner(
        &mut self,
        entity: EntityId,
        obj_id: [u8; 4],
        resource: ModelResource,
        supplied_textures: &[&str],
        source: ModelSource,
        transform: ModelTransform,
        team: Option<&crate::render::model3d::TeamColorMeshInput>,
    ) -> Result<BindReport, BindError> {
        if self.bindings.contains_key(&entity) {
            return Err(BindError::AlreadyBound { entity });
        }
        let model = match resource {
            ModelResource::Present(m) => m,
            ModelResource::Missing { path, reason } => {
                return Err(BindError::ModelMissing {
                    entity,
                    path,
                    reason,
                })
            }
        };
        let sequence = first_loop_sequence(&model);
        // 队色输入（TEAMCOLOR-W (d)）：有输入＝逐实体队色建网格（部件槽烘焙）；
        // 无输入＝既有承载不变。
        let mesh = match team {
            Some(t) => ModelMesh::build_with_team(&model, t),
            None => ModelMesh::build(&model),
        };
        let skeleton = Skeleton::build(&model);
        let nodes = skeleton.node_count();
        // 逐顶点节点带下标（GNDX→MTGC/MATS 组链解析——`resolve_vertex_nodes`
        // 单一源；空集跳过=与 `ModelMesh::build` 顶点序对齐）。
        let vertex_nodes = mesh
            .resolve_vertex_nodes(&model, &skeleton)
            .map_err(|e| match e {
                crate::render::anima::VertexNodeMapError::GroupIndexOutOfRange {
                    group,
                    group_count,
                    ..
                } => BindError::GroupIndexOutOfRange {
                    entity,
                    group,
                    group_count,
                },
                crate::render::anima::VertexNodeMapError::NodeOutOfBand { node, .. } => {
                    BindError::NodeMissing {
                        entity,
                        node,
                        node_count: nodes,
                    }
                }
                crate::render::anima::VertexNodeMapError::GroupTableMismatch {
                    sum, mats, ..
                } => BindError::GroupTableMismatch { entity, sum, mats },
            })?;
        let animated = nodes > 0 && !vertex_nodes.node_of_vertex.is_empty();
        let missing_textures: Vec<String> = mesh
            .texture_paths
            .iter()
            .filter(|p| !supplied_textures.iter().any(|s| s == p))
            .cloned()
            .collect();
        let binding = EntityBinding {
            obj_id,
            mesh,
            skeleton,
            vertex_nodes,
            missing_textures,
            animated,
            source,
            first_loop_index: model.sequences.iter().position(|s| s.non_looping == 0),
            sequence,
            transform,
        };
        let report = binding.report();
        self.bindings.insert(entity, binding);
        Ok(report)
    }

    /// 销毁释放（绑定整体 drop=网格/骨架/骨表/纹理清单释放）。
    pub fn destroy(&mut self, entity: EntityId) -> Result<(), BindError> {
        self.bindings
            .remove(&entity)
            .map(|_| ())
            .ok_or(BindError::EntityNotBound { entity })
    }

    /// 渲染快照（动画时间=显式 GameTick 毫秒；确定性：同输入同输出）。
    ///
    /// 采样＝E-0332 落码契约 7（现行采样核 `Skeleton::evaluate_in_sequence`＋骨调色板 `T(−P)·W`）。
    /// 采样输入的**无状态折算面**（沿本模块「显式 GameTick 毫秒」承载，非引擎有状态钟）：
    /// 序列＝绑定首循环序列（无循环序列＝SEQS[0] 起点）、区间内时刻＝`game_time_ms.rem_euclid(周期)`、
    /// 全局钟＝区间内时刻对各 GLBS 时长取模（沿旧入口「`t mod dur`」的工程承载与「t＋周期 快照全等」不变式）。
    /// 引擎真值＝逐对象显式时间钟（`world_runtime::unit_anim::UnitAnim::draw` 每帧推进）——有状态入口见
    /// [`Self::snapshot_at`]；呈现侧逐实例姿态接线未落（E-0332 未决 6）。
    pub fn snapshot(
        &self,
        entity: EntityId,
        game_time_ms: i32,
    ) -> Result<EntityRenderSnapshot, BindError> {
        let b = self
            .bindings
            .get(&entity)
            .ok_or(BindError::EntityNotBound { entity })?;
        let period_eff = b.skeleton.period_ms.max(1);
        let anim_time_ms = game_time_ms.rem_euclid(period_eff as i32) as u32;
        let seq = b.first_loop_index.unwrap_or(0);
        let t_abs_ms = b
            .skeleton
            .sequences()
            .get(seq)
            .map_or(i64::from(anim_time_ms), |&(start, _)| {
                i64::from(start) + i64::from(anim_time_ms)
            });
        let global_times: Vec<u32> = b
            .skeleton
            .global_sequences()
            .iter()
            .map(|&dur| {
                if dur == 0 {
                    0
                } else {
                    i64::from(anim_time_ms).rem_euclid(i64::from(dur)) as u32
                }
            })
            .collect();
        self.snapshot_ctx(
            b,
            entity,
            game_time_ms,
            seq,
            anim_time_ms,
            t_abs_ms,
            &global_times,
        )
    }

    /// **契约 7 有状态入口**：采样输入由调用方给——`(seq, t_abs_ms, global_times)`＝
    /// [`crate::world_runtime::unit_anim::UnitAnim::sample_input`]（媒体序列号、该序列时间记录的绝对时刻、
    /// 全局序列钟数组）。`seq` 越绑定模型的序列数 ⇒ [`BindError::SequenceOutOfRange`]。
    #[allow(clippy::too_many_arguments)]
    pub fn snapshot_at(
        &self,
        entity: EntityId,
        game_time_ms: i32,
        seq: usize,
        t_abs_ms: i64,
        global_times: &[u32],
    ) -> Result<EntityRenderSnapshot, BindError> {
        let b = self
            .bindings
            .get(&entity)
            .ok_or(BindError::EntityNotBound { entity })?;
        let sequences = b.skeleton.sequences();
        let Some(&(start, _)) = sequences.get(seq) else {
            return Err(BindError::SequenceOutOfRange {
                entity,
                seq,
                count: sequences.len(),
            });
        };
        let anim_time_ms = (t_abs_ms - i64::from(start)).clamp(0, i64::from(u32::MAX)) as u32;
        self.snapshot_ctx(
            b,
            entity,
            game_time_ms,
            seq,
            anim_time_ms,
            t_abs_ms,
            global_times,
        )
    }

    /// 快照内核（两入口共用）：按采样输入求世界矩阵→蒙皮→静态放置变换。
    #[allow(clippy::too_many_arguments)]
    fn snapshot_ctx(
        &self,
        b: &EntityBinding,
        entity: EntityId,
        game_time_ms: i32,
        seq: usize,
        anim_time_ms: u32,
        t_abs_ms: i64,
        global_times: &[u32],
    ) -> Result<EntityRenderSnapshot, BindError> {
        let (anim_time_ms, world, skinned) = if b.animated {
            let ctx = crate::render::anima::SeqTime {
                seq,
                t_abs: t_abs_ms,
                global_durs: b.skeleton.global_sequences(),
                global_times,
            };
            let (world, skinned) = skin_pose(&b.skeleton, &b.vertex_nodes, &b.mesh.vertices, &ctx);
            (anim_time_ms, world, skinned)
        } else {
            (0, Vec::new(), Vec::new())
        };
        // 蒙皮（模型局部域，**0x30 调色板路径**——E-0260 ②消费+E-0276
        // 事实④组合升级：逐几何集调色板带〔条目=**组成员逐分量等权平均**
        // （FUN_6f12e200 全分支定谳）〕→逐顶点 GNDX u8 直索引→行·(x,y,z)
        // +平移；零加权）→ 静态放置变换 T·Rz·S（世界域）、UV 不变。
        // 变换在蒙皮后施加（骨骼姿态→世界摆放）。节点旗标 0x40 的 lock_z_fix 与
        // 看板臂属对局宿主朝向面（E-0332 未决 6），本入口不施加。
        let vertices: Vec<[f32; 5]> = if b.animated {
            // 蒙皮核＝[`skin_pose`]（对局逐实例姿态与本快照共用的单一源）。
            b.mesh
                .vertices
                .iter()
                .zip(&skinned)
                .map(|(v, p)| {
                    let w = b.transform.apply(*p);
                    [w[0], w[1], w[2], v[3], v[4]]
                })
                .collect()
        } else if b.transform.is_identity() {
            b.mesh.vertices.clone()
        } else {
            b.mesh
                .vertices
                .iter()
                .map(|v| {
                    let w = b.transform.apply([v[0], v[1], v[2]]);
                    [w[0], w[1], w[2], v[3], v[4]]
                })
                .collect()
        };
        let parts: Vec<EntityPartSnapshot> = b
            .mesh
            .parts
            .iter()
            .map(|part| {
                let texture = match part.texture_slot {
                    None => PartTexture::GrayFallback,
                    Some(slot) => match b.mesh.texture_paths.get(slot) {
                        Some(path) if !b.missing_textures.contains(path) => PartTexture::Bound {
                            slot,
                            path: path.clone(),
                        },
                        Some(path) => PartTexture::Missing { path: path.clone() },
                        // texture_slot 恒由 texture_paths 构造（ModelMesh 单一源），
                        // 越界=内部不变式破坏，防御性按灰部件承载。
                        None => PartTexture::GrayFallback,
                    },
                };
                EntityPartSnapshot {
                    index_range: part.index_range,
                    texture,
                }
            })
            .collect();
        Ok(EntityRenderSnapshot {
            entity,
            obj_id: b.obj_id,
            game_time_ms,
            anim_time_ms,
            period_ms: b.skeleton.period_ms,
            animated: b.animated,
            vertices,
            indices: b.mesh.indices.clone(),
            parts,
            bone_matrices: world,
            missing_textures: b.missing_textures.clone(),
            transform: b.transform,
            sequence: b.sequence.clone(),
            source: b.source.clone(),
        })
    }

    /// 绑定审计态（未绑定 None）。
    pub fn audit(&self, entity: EntityId) -> Option<BindingAudit> {
        self.bindings.get(&entity).map(EntityBinding::audit)
    }

    pub fn is_bound(&self, entity: EntityId) -> bool {
        self.bindings.contains_key(&entity)
    }

    /// 绑定数。
    pub fn len(&self) -> usize {
        self.bindings.len()
    }

    pub fn is_empty(&self) -> bool {
        self.bindings.is_empty()
    }

    /// 绑定实体清单（EntityId 升序——确定性审计面）。
    pub fn bound_ids(&self) -> Vec<EntityId> {
        let mut ids: Vec<EntityId> = self.bindings.keys().copied().collect();
        ids.sort_unstable();
        ids
    }
}

/// 队色下标→逐实例建网格输入（per-instance owner 接线解析面——R293
/// TEAMFACE-W `WorldScene::set_team_input` 同口径声明形；e0279 消费注记十）。
///
/// `index`＝队色下标（**声明入参**——owner 玩家槽→队色下标的引擎解析面
/// FUN_6f31f0d0〔玩家色/联盟面〕未转录＝e0279 增补（SPLAT-EV）登记常量不实现；
/// 12=中性被动沿 R286 设计原文声明推断标注）。色谱＝
/// [`crate::render::team_colors::corpus_paths`] 32 路径谱（TeamColor/TeamGlow
/// 各 16、`%s%02u` 拼名——探针 G 组恰 16 全谱），前半 TeamColor、后半
/// TeamGlow 按同下标配对（键 1/键 2＝增补（SPLAT-EV）A 匹配键字节背书）。
/// 越域（`index`≥谱 16 或谱不全）＝`None`（调用方走结构化拒绝面
/// [`EntityRenderRegistry::bind_with_owner`]）。
///
/// 有意不合并（CONVENTIONS §4 域）：[`crate::render::world_scene::WorldScene::
/// set_team_input`]（CAM-TEAMFACE-W R293 落码件，本窗零触碰）内联同形构造
/// 保留——两处引用同一单源 `corpus_paths`、配对下标语义一致（字面 16/32 界与
/// 本处 [`crate::render::team_colors::TEAM_COLOR_COUNT`] 派生界同值）；生产
/// 装配面接入 [`EntityRenderRegistry::bind_with_owner`]＝CAM 域窗面沿留。
pub fn owner_team_input(index: u32) -> Option<crate::render::model3d::TeamColorMeshInput> {
    use crate::render::team_colors::TEAM_COLOR_COUNT;
    let corpus = crate::render::team_colors::corpus_paths();
    let ci = index as usize;
    if ci < TEAM_COLOR_COUNT && corpus.len() >= TEAM_COLOR_COUNT * 2 {
        Some(crate::render::model3d::TeamColorMeshInput {
            index,
            color_path: corpus[ci].clone(),
            glow_path: corpus[TEAM_COLOR_COUNT + ci].clone(),
        })
    } else {
        None
    }
}

/// E-0332 落码契约 7 采样核的蒙皮单帧（模型局部域；有状态快照 [`EntityRenderRegistry::snapshot_at`]
/// 与对局逐实例姿态 `Model3dRenderer::pose_vertex_bytes` 共用的单一源——2026-12-05 UANIM-2）。
///
/// 按采样输入 `(媒体序列号, 绝对时刻, 全局钟)` 求全骨世界矩阵（`Skeleton::evaluate_in_sequence`，
/// 不带看板）→ 骨调色板带 `T(−P本)·W本`（E-0302 契约 7；与 `evaluate_in_sequence` 的枢轴差成对——
/// 世界矩阵含 `P本−P父`，条目撤回本节点枢轴）→ 逐顶点 GNDX 直索引选条目 → 行·(x,y,z)+平移
/// （零加权；带/组越界＝绑定姿态原值）。返回 `(全骨世界矩阵, 逐顶点局部位置)`；静态放置变换
/// 不在此施加。
pub fn skin_pose(
    skeleton: &Skeleton,
    vertex_nodes: &VertexNodeMap,
    vertices: &[[f32; 5]],
    ctx: &crate::render::anima::SeqTime,
) -> (Vec<Xform>, Vec<[f32; 3]>) {
    let world = skeleton.evaluate_in_sequence(ctx);
    let palette: Vec<Vec<crate::render::anima::PaletteEntry>> = vertex_nodes
        .palette_members
        .iter()
        .map(|band| crate::render::anima::build_bone_palette_band(band, &world, skeleton.pivots()))
        .collect();
    let skinned = skin_palette(vertex_nodes, vertices, &palette);
    (world, skinned)
}

/// E-0276 ④，逐实例看板与普通姿态共享组索引和越界语义。
pub(super) fn skin_palette(
    vertex_nodes: &VertexNodeMap,
    vertices: &[[f32; 5]],
    palette: &[Vec<crate::render::anima::PaletteEntry>],
) -> Vec<[f32; 3]> {
    vertices
        .iter()
        .enumerate()
        .map(|(i, v)| {
            vertex_nodes
                .geoset_of_vertex
                .get(i)
                .and_then(|&s| palette.get(s))
                .and_then(|band| {
                    vertex_nodes
                        .group_of_vertex
                        .get(i)
                        .and_then(|&g| band.get(g as usize))
                })
                .map_or([v[0], v[1], v[2]], |e| {
                    palette_transform_vertex(e, [v[0], v[1], v[2]])
                })
        })
        .collect()
}
