//! 世界场景实体集合与更新接口（E-0249×E-0229×E-0253×E-0281 消费·2026-11-18
//! 场景实体驱动链刀+世界场景渲染纵深窗刀2；纯消费零新取证）。
//!
//! 证据契约=`.zcode/plans/worldscene-e0249-20261118.md` C2+`docs/evidence/
//! e0281.md` 消费注记。职责：把世界快照（[`crate::world_prelude::WorldPrelude`]
//! doo 放置面 + [`crate::world_state::ScriptUnitsFace`] 脚本单位面）物化为
//! **可绘制的场景实例集**——每实例带解析结局（模型键/未证原因）、放置变换、
//! 可见性；显式差分更新接口承接脚本单位新增/移动/移除与死亡可见性。
//!
//! 单一数据源纪律：本模块**不建第二套世界状态**——doo 面=prelude 实体仓
//! 现取；脚本面=车道活记录投影现取；本模块只持有**呈现侧物化**（模型装载
//! 缓存+实例变换快照），更新入口均以世界快照为输入。
//!
//! 消费面：
//! - **E-0281 事实B/C**（三族 file 域+运行期拼名——
//!   [`crate::render::entity_model_source`] 三表单一解析源：destructable
//!   S/D 后缀/doodad 数字形/unit 裸 `.mdx`）；
//! - **E-0229 事实E-2/C-2**（doo 七浮点放置+生命百分比行区；度域朝向
//!   ×π/180 归一=FUN_6f757030 整值支）；
//! - **E-0235 刀1..12/E-0260 ②**（[`ModelFace`] 装载面复用——多实例共享
//!   单模型，零新增语义）；
//! - **E-0253 U-D3**（`ScriptUnitsFace`=脚本单位世界读面：身份/owner/位置/
//!   朝向+removed 旗口径）；
//! - **E-0249 面② 事实E/FUN_6f71f0c0**（单位放置 z=地形采样
//!   [`TerrainZModel`]——flat+level 支位级验收；悬崖角型加成/附加层=显式
//!   残差注记，见 [`TerrainZModel::sample`]）。
//!
//! 未证面（审计行显式承载，不绘制不冒充）：
//! - 地图对象档来源（w3b/w3d 自定义类型）file 域=未决；
//! - 变体随机域（CRT rand 序列不可无头复现——结构化拒绝，见三表）。
//!
//! 零行为：场景物化+差分簿记；无移动/战斗/生产逻辑（消费其结果面）。

use std::collections::HashMap;

use crate::render::entity_binding::ModelTransform;
use crate::render::entity_model_source::{
    DestructableModelPath, DestructableModelTable, DoodadModelPath, DoodadModelTable,
    UnitModelPath, UnitModelTable,
};
use crate::render::game_frame::ModelFace;
use crate::render::particle2_host::{HostEntry, HostSyncAudit, Pre2Template, WorldParticleHosts};
use crate::world_entities::{EntityId, EntityInstance};
use crate::world_prelude::WorldPrelude;
use crate::world_state::ScriptUnitsFace;

mod pose;

pub use pose::{PoseStep, UnitPoseLayer};

/// 场景实例来源域（审计分类；与 [`crate::world_entities::EntitySource`]
/// 对位但按呈现消费面收窄）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstanceDomain {
    /// doo 造物（destructable 族带行——E-0249 已证模型域）。
    DooDestructable,
    /// doo 装饰（doodad 族带行——E-0281 数字形拼名已驱动）。
    DooDoodad,
    /// doo 地图对象档来源（w3b/w3d 自定义类型——file 域未决）。
    DooMapObject,
    /// 脚本单位（车道活记录——E-0281 UnitUI e0 file 已驱动）。
    ScriptUnit,
}

/// 场景实例（呈现侧物化；与实体仓一一对应）。
#[derive(Debug, Clone, PartialEq)]
pub struct SceneInstance {
    /// 实体锚（世界实体仓 id）。
    pub entity: EntityId,
    /// 对象 id（fourCC）。
    pub obj_id: [u8; 4],
    /// 来源域。
    pub domain: InstanceDomain,
    /// 模型键（=已解析档内路径 → [`WorldScene::models`] 下标；
    /// None=未证/拒绝域——审计行不绘制）。
    pub model: Option<usize>,
    /// 放置变换（doo 七浮点；脚本单位=None——度域朝向未换算不猜）。
    pub transform: Option<ModelTransform>,
    /// 可见性（初始恒真；死亡/移除呈现面经 [`WorldScene::set_present`]）。
    pub visible: bool,
    /// 脚本单位现行位（度域原值承载——E-0253 U-D3 读面；非脚本=None）。
    pub script_pose: Option<ScriptPose>,
    /// 逐实例队色下标（per-instance owner 施加——R316 OWNERTEAM-W：owner 玩家
    /// 槽经 `team_color_index` no-game 臂解析；doo=None〔全局默认面〕；owner
    /// 越建模集=None〔审计 `unit_team_unmodeled`，网格走全局默认面〕）。
    pub team: Option<u32>,
}

/// 脚本单位位姿读面（度域朝向原值——与 doo 弧度域双表示对偶，不换算）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScriptPose {
    pub x: f32,
    pub y: f32,
    /// 朝向（度域原值）。
    pub face: f32,
}

/// 模型键（路径×队色变体×树纹理键——[`WorldScene::ensure_model`] 去重域；
/// 同路径不同 owner 队色=各自独立网格——[`crate::render::entity_render::
/// EntityRenderRegistry::bind_with_owner`] 逐实例形同口径；R316 OWNERTEAM-W）。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct ModelKey {
    path: String,
    /// 队色下标（None=无队色烘焙）。
    team: Option<u32>,
    /// 树纹理键（CAM-TILEWH2 R288）。
    tree: Option<(u32, String)>,
}

/// 唯一模型装载结局。
pub struct SceneModel {
    /// 已解析档内路径（模型键）。
    pub path: String,
    /// 装载产物（读档/解析失败=None——失败短述在 `load_error`）。
    pub face: Option<ModelFace>,
    /// 装载失败短述（成功=None）。
    pub load_error: Option<String>,
    /// PRE2 只读模板（无 PRE2 节=None——记录数 0 显式空支；多实体共享本份，
    /// 发射器状态按实体身份另持，E-0326 增补二 事实⑧⑨）。
    pub particles2: Option<Pre2Template>,
}

impl std::fmt::Debug for SceneModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SceneModel")
            .field("path", &self.path)
            .field(
                "face",
                &match &self.face {
                    Some(m) => format!(
                        "Some(parts={} verts={})",
                        m.mesh.parts.len(),
                        m.mesh.vertices.len()
                    ),
                    None => "None".to_string(),
                },
            )
            .field(
                "particles2",
                &self
                    .particles2
                    .as_ref()
                    .map(|p| format!("{} records/{} textures", p.record_count(), p.textures.len())),
            )
            .field("load_error", &self.load_error)
            .finish()
    }
}

/// 场景审计（未证/拒绝域计数——机器可核对边界）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SceneAudit {
    /// doo 记录成功实例化计数（=prelude.entities.placed 对拍）。
    pub doo_placed: usize,
    /// 装饰域实例计数（E-0281 起数字形拼名已驱动——拒绝臂入各自计数）。
    pub doodad_domain: usize,
    /// 地图对象档来源（file 域未决）。
    pub map_object_domain: usize,
    /// 脚本单位实例计数（E-0281 起 UnitUI file 已驱动——拒绝臂入各自计数）。
    pub script_unit_domain: usize,
    /// 死态已解析计数（E-0281：D 后缀/同形——非拒绝，审计面保留）。
    pub dead_state: usize,
    /// 变体随机域拒绝。
    pub random_variant: usize,
    /// 变体越 numVar 域拒绝。
    pub variant_out_of_range: usize,
    /// 行缺/file 空（三族合计）。
    pub no_row_or_file: usize,
    /// 模型装载失败（路径已解析但读档/解析失败）。
    pub model_load_failed: usize,
    /// 单位缺地形 z（TerrainZModel 缺席——变换未建不绘制）。
    pub unit_no_terrain_z: usize,
    /// 脚本单位逐实例队色烘焙计数（R316 OWNERTEAM-W：owner 玩家槽→
    /// `team_color_index` no-game 臂→corpus 谱内）。
    pub unit_team_baked: usize,
    /// owner 越建模集（负槽/越谱）计数——网格走全局默认面。
    pub unit_team_unmodeled: usize,
}

/// 脚本单位差分结果（更新接口返面）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ScriptUnitsDiff {
    pub added: usize,
    pub moved: usize,
    pub removed: usize,
}

/// 场景统计（入口结构化行/测试断言面）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SceneStats {
    /// 场景实例总数。
    pub instances: usize,
    /// 可绘制实例（可见∧模型已装载）。
    pub drawable: usize,
    /// 唯一模型数（装载成功）。
    pub models_loaded: usize,
    /// 唯一模型键数（含装载失败）。
    pub model_keys: usize,
    /// 含 PRE2 记录模板的唯一模型数（E-0326 增补二 事实⑧：共享模板面）。
    pub models_with_pre2: usize,
    /// 隐藏实例（visible=false）。
    pub hidden: usize,
}

/// 世界场景实体集合（呈现侧物化；单一源=世界快照）。
pub struct WorldScene {
    models: Vec<SceneModel>,
    model_index: HashMap<ModelKey, usize>,
    instances: Vec<SceneInstance>,
    instance_index: HashMap<EntityId, usize>,
    /// 单位模型解析快照（装配期物化——update 时点无带存续；E-0281）。
    unit_models: HashMap<[u8; 4], UnitModelPath>,
    /// 单位放置 z 地形采样模型（None=单位变换未建；E-0249 面②）。
    terrain_z: Option<TerrainZModel>,
    audit: SceneAudit,
    /// 队色输入（R286 设计消费·R293：doo 面模板装载 replaceable 1/2 部件按
    /// corpus 队色谱烘焙——`set_team_input` 供给；None=既有承载不变）。脚本
    /// 单位面自 R316 起逐实例按 owner 解析（[`Self::script_unit_team`]），
    /// 本字段=其未建模 owner 的回退面。
    team_input: Option<crate::render::model3d::TeamColorMeshInput>,
}

impl WorldScene {
    /// 空场景。
    pub fn empty() -> Self {
        WorldScene {
            models: Vec::new(),
            model_index: HashMap::new(),
            instances: Vec::new(),
            instance_index: HashMap::new(),
            unit_models: HashMap::new(),
            terrain_z: None,
            audit: SceneAudit::default(),
            team_input: None,
        }
    }

    /// 队色输入供给（corpus 色谱按声明下标取对——`team_colors::corpus_paths()`
    /// TeamColor/TeamGlow 00..15；12=中性被动〔声明入参；引擎 per-owner
    /// 运行期施加=沿留〕）。须在模型装载前设定。
    pub fn set_team_input(&mut self, index: u32) {
        let corpus = crate::render::team_colors::corpus_paths();
        let ci = index as usize;
        if ci < 16 && corpus.len() >= 32 {
            self.team_input = Some(crate::render::model3d::TeamColorMeshInput {
                index,
                color_path: corpus[ci].clone(),
                glow_path: corpus[16 + ci].clone(),
            });
        }
    }

    /// 由前置快照物化（doo 放置面全量；`read`=档内字节读取闭包——
    /// 覆盖序由调用方承载）。
    ///
    /// 模型装载：**每唯一路径一次**（`obj_id×variant` 拼名去重——多实例
    /// 共享单 [`ModelFace`]）；失败=软记录（`model_load_failed`），
    /// 绝不白垫冒充。`units`=单位模型解析源（脚本单位面差分更新消费，
    /// 装配期全带快照）；`terrain_z`=单位放置 z 采样模型（None=单位入集
    /// 不绘制——[`SceneAudit::unit_no_terrain_z`]）。
    pub fn from_prelude(
        prelude: &WorldPrelude,
        destructable: &DestructableModelTable<'_>,
        doodad: &DoodadModelTable<'_>,
        units: &UnitModelTable<'_>,
        terrain_z: Option<TerrainZModel>,
        mut read: impl FnMut(&str) -> std::io::Result<Vec<u8>>,
    ) -> Self {
        let mut scene = WorldScene::empty();
        scene.audit.doo_placed = prelude.entities.placed;
        scene.unit_models = unit_model_snapshot(units);
        scene.terrain_z = terrain_z;
        for inst in prelude.entities.store.entities() {
            scene.push_doo_instance(inst, destructable, doodad, &mut read);
        }
        scene
    }

    /// doo 实例物化（解析→模型键→变换）。
    fn push_doo_instance(
        &mut self,
        inst: &EntityInstance,
        destructable: &DestructableModelTable<'_>,
        doodad: &DoodadModelTable<'_>,
        read: &mut impl FnMut(&str) -> std::io::Result<Vec<u8>>,
    ) {
        use crate::world_entities::{DooDefinitionRef, EntitySource};
        let EntitySource::Doo { definition, .. } = &inst.source else {
            // prelude 仓=doo 放置面单一来源；防御分支如实记审计。
            self.audit.map_object_domain += 1;
            self.push_instance(SceneInstance {
                entity: inst.entity_id,
                obj_id: inst.obj_id,
                domain: InstanceDomain::DooMapObject,
                model: None,
                transform: None,
                visible: true,
                script_pose: None,
                team: None,
            });
            return;
        };
        let fields = inst.placement_fields();
        let transform = fields.map(|f| ModelTransform::from_placement(&f.placement));
        // 生命域（0xff=装饰哨兵→活态域承载——装饰无 S/D 无生命域）。
        let life = fields.and_then(|f| match f.row.life_percent {
            0xff => None,
            v => Some(v),
        });
        let variant = fields.map(|f| f.variant).unwrap_or(0);
        let (domain, model) = match definition {
            DooDefinitionRef::FamilyBand(crate::world_entities::DooFamily::Destructable) => {
                let path = destructable.resolve(&inst.obj_id, variant, life);
                // 树纹理键穿线（CAM-TILEWH2 修复契约·R288）：texID/texFile 档案行
                // →键/路径对（键 32/34 部件装载期补全）。
                let tree_tex = destructable.tree_replaceable(&inst.obj_id);
                self.classify_destructable(path, tree_tex, read)
            }
            DooDefinitionRef::FamilyBand(crate::world_entities::DooFamily::Doodad) => {
                // E-0281 事实C：装饰=FUN_6f6cf930 数字形（无生命域分支）。
                self.audit.doodad_domain += 1;
                match doodad.resolve(&inst.obj_id, variant) {
                    DoodadModelPath::Resolved { mpq_path, .. } => {
                        let team = self.team_input.clone();
                        let idx = self.ensure_model(mpq_path, None, team, read);
                        (InstanceDomain::DooDoodad, Some(idx))
                    }
                    DoodadModelPath::RandomVariant { .. } => {
                        self.audit.random_variant += 1;
                        (InstanceDomain::DooDoodad, None)
                    }
                    DoodadModelPath::VariantOutOfRange { .. } => {
                        self.audit.variant_out_of_range += 1;
                        (InstanceDomain::DooDoodad, None)
                    }
                    DoodadModelPath::EmptyFile
                    | DoodadModelPath::NoRow
                    | DoodadModelPath::NoFileColumn => {
                        self.audit.no_row_or_file += 1;
                        (InstanceDomain::DooDoodad, None)
                    }
                }
            }
            DooDefinitionRef::MapObject { .. } => {
                self.audit.map_object_domain += 1;
                (InstanceDomain::DooMapObject, None)
            }
        };
        self.push_instance(SceneInstance {
            entity: inst.entity_id,
            obj_id: inst.obj_id,
            domain,
            model,
            transform,
            visible: true,
            script_pose: None,
            team: None,
        });
    }

    /// destructable 解析结局分类（审计计数+模型键）。
    fn classify_destructable(
        &mut self,
        path: DestructableModelPath,
        tree_tex: Option<(u32, String)>,
        read: &mut impl FnMut(&str) -> std::io::Result<Vec<u8>>,
    ) -> (InstanceDomain, Option<usize>) {
        match path {
            DestructableModelPath::Alive { mpq_path, .. } => {
                let team = self.team_input.clone();
                let idx = self.ensure_model(mpq_path, tree_tex, team, read);
                (InstanceDomain::DooDestructable, Some(idx))
            }
            DestructableModelPath::Dead { mpq_path, .. } => {
                // E-0281：死态=D 后缀（lightweight）/同形（非 lightweight）
                // ——与活态同一装载面（可绑定）。
                self.audit.dead_state += 1;
                let team = self.team_input.clone();
                let idx = self.ensure_model(mpq_path, tree_tex, team, read);
                (InstanceDomain::DooDestructable, Some(idx))
            }
            DestructableModelPath::RandomVariant { .. } => {
                self.audit.random_variant += 1;
                (InstanceDomain::DooDestructable, None)
            }
            DestructableModelPath::VariantOutOfRange { .. } => {
                self.audit.variant_out_of_range += 1;
                (InstanceDomain::DooDestructable, None)
            }
            DestructableModelPath::EmptyFile
            | DestructableModelPath::NoRow
            | DestructableModelPath::NoFileColumn => {
                self.audit.no_row_or_file += 1;
                (InstanceDomain::DooDestructable, None)
            }
        }
    }

    /// 模型键登记（每唯一〔路径×队色×树纹理键〕装载一次；失败软记录）。
    /// `team`=显式队色输入（R316 OWNERTEAM-W：脚本单位=逐实例 owner 解析面、
    /// doo 面=调用方传全局默认；键含队色下标——同路径不同 owner=各自网格）。
    fn ensure_model(
        &mut self,
        mpq_path: String,
        tree_tex: Option<(u32, String)>,
        team: Option<crate::render::model3d::TeamColorMeshInput>,
        read: &mut impl FnMut(&str) -> std::io::Result<Vec<u8>>,
    ) -> usize {
        let key = ModelKey {
            path: mpq_path.clone(),
            team: team.as_ref().map(|t| t.index),
            tree: tree_tex.clone(),
        };
        if let Some(&idx) = self.model_index.get(&key) {
            return idx;
        }
        let idx = self.models.len();
        let face = match (team, &tree_tex) {
            // 队色＋树纹理键双输入（R286 设计消费·R293 落码）。
            (Some(t), Some((k, path))) => ModelFace::from_reader_full(
                |p: &str| read(p),
                &mpq_path,
                Some(&t),
                &[(*k, path.clone())],
            ),
            (Some(t), None) => ModelFace::from_reader_with_team(|p: &str| read(p), &mpq_path, &t),
            (None, Some((k, path))) => ModelFace::from_reader_with_replaceables(
                |p: &str| read(p),
                &mpq_path,
                &[(*k, path.clone())],
            ),
            (None, None) => ModelFace::from_reader(|p: &str| read(p), &mpq_path),
        };
        let (face, load_error) = match face {
            Ok(f) => (Some(f), None),
            Err(e) => {
                self.audit.model_load_failed += 1;
                (None, Some(e.to_string()))
            }
        };
        // PRE2 只读模板（E-0326 增补二 事实⑧：解析记录带按模型共享；无 PRE2
        // 节=None）。粒子贴图按 `texture_id→TEXS path` 面解码（既有 C4 同源；
        // 精确施加站沿留⑦，失败软记录在模板 `tex_failed`）。
        let particles2 = face
            .as_ref()
            .and_then(|f| Pre2Template::from_model(&f.model, |p| read(p)));
        self.models.push(SceneModel {
            path: mpq_path.clone(),
            face,
            load_error,
            particles2,
        });
        self.model_index.insert(key, idx);
        idx
    }

    /// 实例登记（去重防御：同实体重复登记=保留首例）。
    fn push_instance(&mut self, inst: SceneInstance) {
        if self.instance_index.contains_key(&inst.entity) {
            return;
        }
        self.instance_index
            .insert(inst.entity, self.instances.len());
        self.instances.push(inst);
    }

    /// 脚本单位面更新（E-0253 U-D3×E-0281：车道活记录投影——新增/移动/移除
    /// 差分+单位模型驱动）。
    ///
    /// 单位模型=装配期快照（[`Self::from_prelude`]）按 obj_id 解析；新单位
    /// 模型装载走 `read`（同一读档闭包面——覆盖序由调用方承载）。放置变换
    /// =E-0264 vt+0xe0 机械：z=地形采样（[`TerrainZModel`]——缺席=变换未建
    /// [`SceneAudit::unit_no_terrain_z`] 不绘制）、朝向=度域×π/180
    /// （E-0229 事实E-2 整值支）、缩放=1。面中缺席=移除（removed 旗口径）。
    pub fn update_script_units(
        &mut self,
        face: &ScriptUnitsFace,
        mut read: impl FnMut(&str) -> std::io::Result<Vec<u8>>,
    ) -> ScriptUnitsDiff {
        let mut diff = ScriptUnitsDiff::default();
        let mut seen = std::collections::HashSet::new();
        for unit in &face.units {
            seen.insert(unit.entity);
            match self.instance_index.get(&unit.entity) {
                Some(&i) => {
                    let pose = ScriptPose {
                        x: unit.x,
                        y: unit.y,
                        face: unit.face,
                    };
                    if self.instances[i].script_pose != Some(pose) {
                        if self.instances[i].script_pose.is_some() {
                            diff.moved += 1;
                        }
                        // 位姿变化才重算变换（地形 z 静态——幂等帧零审计噪声）。
                        self.instances[i].transform =
                            self.unit_transform(unit.x, unit.y, unit.face);
                        self.instances[i].script_pose = Some(pose);
                    }
                }
                None => {
                    diff.added += 1;
                    self.audit.script_unit_domain += 1;
                    let team = self.script_unit_team(unit.owner);
                    let model = self.script_unit_model(&unit.obj_id, team.clone(), &mut read);
                    let transform = self.unit_transform(unit.x, unit.y, unit.face);
                    self.push_instance(SceneInstance {
                        entity: unit.entity,
                        obj_id: unit.obj_id,
                        domain: InstanceDomain::ScriptUnit,
                        model,
                        transform,
                        visible: true,
                        script_pose: Some(ScriptPose {
                            x: unit.x,
                            y: unit.y,
                            face: unit.face,
                        }),
                        team: team.as_ref().map(|t| t.index),
                    });
                }
            }
        }
        // 移除：脚本域实例缺席面=removed（隐藏承载——呈现侧物化移除面）。
        for inst in &mut self.instances {
            if inst.domain == InstanceDomain::ScriptUnit
                && !seen.contains(&inst.entity)
                && inst.visible
            {
                inst.visible = false;
                diff.removed += 1;
            }
        }
        diff
    }

    /// owner 玩家槽→逐实例队色输入（R316 OWNERTEAM-W；e0264 增补④消费）。
    ///
    /// 解析＝[`crate::render::team_colors::player_index::team_color_index`]
    /// （`FUN_6f324c90` 转录）**no-game 臂**：槽记录缺→槽本身→mod 族计数
    /// （族计数=[`crate::render::team_colors::TEAM_COLOR_COUNT`] 16＝e0264
    /// 增补④ D6「族计数 16 下同值」声明）。关系色域链（`FUN_6f31f0d0` 四域
    /// `[0x6fbe62f0/f4/f8/fc]`＝盘上真值 1/2/12/0）＝**运行期面沿留**——装配
    /// 时点无带存续（`unit_models`/`terrain_z` 装配期快照同口径，e0264 增补④
    /// 沿留行）。负槽=不在建模集→[`SceneAudit::unit_team_unmodeled`]＋全局
    /// 默认面（12=中性被动声明形，R286）；越谱下标（`owner_team_input`
    /// None）同审计面。
    fn script_unit_team(
        &mut self,
        owner: i32,
    ) -> Option<crate::render::model3d::TeamColorMeshInput> {
        if owner < 0 {
            self.audit.unit_team_unmodeled += 1;
            return None;
        }
        let env = crate::render::team_colors::player_index::ColorIndexEnv {
            family_count: crate::render::team_colors::TEAM_COLOR_COUNT as u32,
            teamcolor_panel_current: 0,
            domain_self: 0,
            domain_ally_of_local: 0,
            domain_slot_ge_c: 0,
            domain_other: 0,
            game: None,
        };
        let idx = crate::render::team_colors::player_index::team_color_index(owner as u32, &env);
        match crate::render::entity_render::owner_team_input(idx) {
            Some(t) => {
                self.audit.unit_team_baked += 1;
                Some(t)
            }
            None => {
                self.audit.unit_team_unmodeled += 1;
                None
            }
        }
    }

    /// 脚本单位模型解析（快照查→装载；拒绝臂入审计）。`team`=逐实例队色
    /// 输入（R316 OWNERTEAM-W）——None 时回退全局默认面（`set_team_input`
    /// 供给；owner 越建模集审计已在 [`Self::script_unit_team`] 记）。
    fn script_unit_model(
        &mut self,
        obj_id: &[u8; 4],
        team: Option<crate::render::model3d::TeamColorMeshInput>,
        read: &mut impl FnMut(&str) -> std::io::Result<Vec<u8>>,
    ) -> Option<usize> {
        match self.unit_models.get(obj_id) {
            Some(UnitModelPath::Resolved { mpq_path, .. }) => {
                let team = match team {
                    Some(t) => Some(t),
                    None => self.team_input.clone(),
                };
                Some(self.ensure_model(mpq_path.clone(), None, team, read))
            }
            Some(UnitModelPath::FileVerFlagsVariant { .. })
            | Some(UnitModelPath::EmptyFile)
            | Some(UnitModelPath::NoRow)
            | Some(UnitModelPath::NoFileColumn) => {
                self.audit.no_row_or_file += 1;
                None
            }
            None => {
                self.audit.no_row_or_file += 1;
                None
            }
        }
    }

    /// 脚本单位放置变换（E-0264 vt+0xe0：z=地形采样+度域朝向归一）。
    fn unit_transform(&mut self, x: f32, y: f32, face_deg: f32) -> Option<ModelTransform> {
        let z = match &self.terrain_z {
            Some(t) => t.sample(x, y),
            None => {
                self.audit.unit_no_terrain_z += 1;
                None
            }
        }?;
        // E-0229 事实E-2（FUN_6f757030 整值支）：度×DAT_6fb6a714
        // （0x3c8efa35=π/180 f32）归一弧度。
        const DEG_TO_RAD: f32 = 0.017_453_292;
        Some(ModelTransform {
            translation: [x, y, z],
            rotation_z: face_deg * DEG_TO_RAD,
            scale: [1.0, 1.0, 1.0],
        })
    }

    /// 可见性设置（死亡/移除呈现输入；呈现映射=工程承载声明——尸体模型链
    /// E-0264 面⑤未消费）。返回 false=实体不在场景集。
    pub fn set_present(&mut self, entity: EntityId, present: bool) -> bool {
        match self.instance_index.get(&entity) {
            Some(&i) => {
                self.instances[i].visible = present;
                true
            }
            None => false,
        }
    }

    /// 可绘制视图（可见∧模型已装载；模型下标+变换）。
    pub fn draws(&self) -> impl Iterator<Item = (usize, &ModelTransform)> + '_ {
        self.draw_instances().map(|(_, m, t)| (m, t))
    }

    /// 可绘制实例的三元视图（实例下标、模型下标、放置变换）——与 [`Self::draws`] 同过滤同序
    /// （逐实例姿态面按实体定位实例；E-0332 消费注记二）。
    pub fn draw_instances(&self) -> impl Iterator<Item = (usize, usize, &ModelTransform)> + '_ {
        self.instances.iter().enumerate().filter_map(|(i, inst)| {
            if !inst.visible {
                return None;
            }
            let &m = inst.model.as_ref()?;
            self.models[m].face.as_ref()?;
            let t = inst.transform.as_ref()?;
            Some((i, m, t))
        })
    }

    /// 实体→场景实例下标（不在集＝`None`）。
    pub fn instance_of(&self, entity: EntityId) -> Option<usize> {
        self.instance_index.get(&entity).copied()
    }

    /// 场景模型的装载面（下标越界／装载失败＝`None`）。
    pub fn model_face(&self, model: usize) -> Option<&ModelFace> {
        self.models.get(model).and_then(|m| m.face.as_ref())
    }

    /// 实例全集（审计/测试面）。
    pub fn instances(&self) -> &[SceneInstance] {
        &self.instances
    }

    /// 唯一模型表（审计/绘制面）。
    pub fn models(&self) -> &[SceneModel] {
        &self.models
    }

    /// 场景相机（首装载成功模型的 CAMS[0] 证据形；全缺=None——
    /// 相机承载声明见 [`crate::render::game_frame::ModelFace`]）。
    pub fn scene_camera(&self) -> Option<(&crate::render::model3d::SceneCamera, bool)> {
        self.models
            .iter()
            .find_map(|m| m.face.as_ref().map(|f| (&f.scene, f.camera_from_model)))
    }

    /// 审计面。
    pub fn audit(&self) -> &SceneAudit {
        &self.audit
    }

    /// 统计面。
    pub fn stats(&self) -> SceneStats {
        SceneStats {
            instances: self.instances.len(),
            drawable: self.draws().count(),
            models_loaded: self.models.iter().filter(|m| m.face.is_some()).count(),
            model_keys: self.models.len(),
            models_with_pre2: self
                .models
                .iter()
                .filter(|m| m.particles2.as_ref().is_some_and(|p| p.record_count() > 0))
                .count(),
            hidden: self.instances.iter().filter(|i| !i.visible).count(),
        }
    }
}

// ===== 地形 z 采样（E-0249 面② 消费·FUN_6f71f0c0/FUN_6f7279d0/FUN_6f72c2f0） =====

/// 单位放置 z 的地形采样模型（owned——`update_script_units` 时点无 w3e 存续）。
///
/// 消费面=E-0249 面② 事实E 引擎调用参数=7 的 **flat+level 支**逐式转录
/// （探针 f64 位级验收向量=位级可表示值集；本实现 f32=引擎机械域）：
/// `h = h14×0.25 − 2048.0 + (byte10&0xf)×128.0 − 256.0`（−256.0=运行值
/// DAT_6fbede6c 语料裁决——写方未逐=R3 注记；byte10 低 4 位=level，E-0249
/// 勘正①「level_nibble 命名=flag 字节纹理下标」的消费侧勘正）；cell=
/// `int((world−origin)×0.0078125)`、右/下边界钳 width−2；双线性=
/// `min(c0..c3) + Σ(ci−min)·wi`（四角序 {(0,0),(1,0),(0,1),(1,1)}——
/// rec0 f2=292.625 位级锚定谳）。
///
/// **显式残差**（不猜不吞）：悬崖角型加成（param_4&2：'H'→+128/'R'→+64/
/// 'S'→+32|96|64——82/1994 悬崖域）与附加层求和（param_4&4：ctx+4 计数×
/// 0x78 步层）未实现——悬崖角落采样=flat 域近似（E-0249 全域对拍 1912/1994
/// ≤0.13 的 flat 支口径）；附加层=运行期形变（初始态零层=本模型时点语义）。
pub struct TerrainZModel {
    width: u32,
    height: u32,
    origin: (f32, f32),
    /// 逐角点 h14（short_a&0x3fff）。
    h14: Vec<u16>,
    /// 逐角点 level（byte10&0xf——E-0249 勘正① 语义勘正承载）。
    level: Vec<u8>,
}

impl TerrainZModel {
    /// 由 w3e 结构层物化（v≥11+原点双 float 在档；缺任一=None——单位 z
    /// 域缺席由 [`SceneAudit::unit_no_terrain_z`] 承载）。
    ///
    /// 原点=v>10 头部双 u32（E-0249 事实D 定谳：float 世界原点 xy——
    /// `TerrainRenderData::tail10` 原样 raw 位型消费）。
    pub fn from_terrain_data(data: &crate::render::terrain::TerrainRenderData) -> Option<Self> {
        if data.version < 11 {
            return None;
        }
        let (ox, oy) = data
            .tail10
            .map(|(a, b)| (f32::from_bits(a), f32::from_bits(b)))?;
        let mut h14 = Vec::with_capacity(data.tiles.len());
        let mut level = Vec::with_capacity(data.tiles.len());
        for t in &data.tiles {
            h14.push(t.ground14());
            level.push(t.byte10 & 0xf);
        }
        (!h14.is_empty()).then_some(TerrainZModel {
            width: data.width,
            height: data.height,
            origin: (ox, oy),
            h14,
            level,
        })
    }

    /// 世界 xy → 地形 z（flat+level 支；域外〔cell<0/格子越界〕=None——
    /// 引擎越界报错支 FUN_6f771125 域）。
    pub fn sample(&self, x: f32, y: f32) -> Option<f32> {
        // cell = int((world−origin)×0.0078125)（1 tile=128 世界单位）。
        let cx = ((x - self.origin.0) * 0.007_812_5) as i64;
        let cy = ((y - self.origin.1) * 0.007_812_5) as i64;
        if cx < 0 || cy < 0 {
            return None;
        }
        // 右/下边界钳（E-0249：==w→w−1，w=引擎存储口径 width−1 ⇒ max=width−2）。
        let cx = (cx as u32).min(self.width.saturating_sub(2)) as usize;
        let cy = (cy as u32).min(self.height.saturating_sub(2)) as usize;
        let w = self.width as usize;
        let corner = |ix: usize, iy: usize| -> f32 {
            let i = iy * w + ix;
            self.h14[i] as f32 * 0.25 - 2048.0 + self.level[i] as f32 * 128.0 - 256.0
        };
        let c = [
            corner(cx, cy),
            corner(cx + 1, cy),
            corner(cx, cy + 1),
            corner(cx + 1, cy + 1),
        ];
        let lo = c.iter().copied().fold(f32::INFINITY, f32::min);
        let fx = (x - (self.origin.0 + cx as f32 * 128.0)) / 128.0;
        let fy = (y - (self.origin.1 + cy as f32 * 128.0)) / 128.0;
        let mut z = lo;
        z += (c[0] - lo) * (1.0 - fy) * (1.0 - fx);
        z += (c[1] - lo) * (1.0 - fy) * fx;
        z += (c[2] - lo) * fy * (1.0 - fx);
        z += (c[3] - lo) * fy * fx;
        Some(z)
    }
}

/// 单位模型解析快照（UnitUI 全带物化——`update_script_units` 时点无带
/// 存续；836 行级小量，行序=row_keys 哈希迭代非确定→快照值序无关）。
fn unit_model_snapshot(table: &UnitModelTable<'_>) -> HashMap<[u8; 4], UnitModelPath> {
    let band = table.band();
    band.row_keys()
        .filter_map(|k| {
            let mut id = [0u8; 4];
            if k.len() != 4 {
                return None;
            }
            id.copy_from_slice(k);
            Some((id, table.resolve(&id)))
        })
        .collect()
}

// ===== GPU 面（E-0249 面① 消费·实体驱动多实例；w11 场景实体驱动链刀） =====

/// 场景实体 GPU 就绪件：唯一模型渲染器集+绘制清单+视图投影。
///
/// 相机承载声明：视图投影=场景首装载成功模型相机（CAMS[0] 证据形或
/// [`crate::render::game_frame`] 工程回退——与既有单模型承载同姿态，
/// **世界相机域值合成未证**〔E-0254 未决①/E-0268 R2′〕不猜）。
pub struct WorldModelsGpu {
    /// 唯一模型渲染器（每唯一已装载模型一个）。
    pub renderers: Vec<crate::render::model3d::Model3dRenderer>,
    /// 绘制清单（渲染器下标×世界矩阵=放置变换列主序）。
    pub draws: Vec<crate::render::frame3d::WorldModelDraw>,
    /// 视图投影（场景相机合成——承载声明见上）。
    pub view_proj: crate::render::model3d::Mat4,
    /// 每稳定场景实体 PRE2 宿主（E-0326 增补二 事实⑧⑨；共享模型模板，
    /// 发射器状态按实体身份独立；RIBB 不在此面）。
    pub particles: WorldParticleHosts,
    /// 帧目标格式（宿主重建/新增时的管线格式源）。
    #[allow(dead_code)] // 消费点归 PRE2 宿主域未落地，保留
    format: crate::render::wgpu::TextureFormat,
    /// PRE2 宿主相机对 `(视图, 投影)`——与 [`crate::render::model3d::Model3dRenderer`]
    /// 构造面同源（`look_at_d3d_z_up` / `ndc_z_unit_range∘perspective_e0295`，
    /// 宽高比 800/600 同构造基准）。粒子 uniform 只收投影、视空间网格只收视图，
    /// 两矩阵不得合成（合成即双重变换）。
    particles_camera: Option<(crate::render::model3d::Mat4, crate::render::model3d::Mat4)>,
    /// 场景模型下标→渲染器下标（装载失败位=None）。
    scene_model_map: Vec<Option<usize>>,
}

impl WorldModelsGpu {
    /// 由场景 CPU 面构建（格式=帧目标格式；绘制清单=可绘制实例放置矩阵）。
    pub fn build(
        device: &crate::render::wgpu::Device,
        queue: &crate::render::wgpu::Queue,
        format: crate::render::wgpu::TextureFormat,
        scene: &WorldScene,
    ) -> Self {
        let camera = scene.scene_camera().map(|(c, _)| c);
        let mut scene_model_map = Vec::with_capacity(scene.models().len());
        let mut renderers = Vec::new();
        for m in scene.models() {
            let Some(face) = m.face.as_ref() else {
                scene_model_map.push(None);
                continue;
            };
            let Some(cam) = camera.as_ref() else {
                scene_model_map.push(None);
                continue;
            };
            renderers.push(crate::render::model3d::Model3dRenderer::with_skeleton(
                device,
                queue,
                format,
                &face.mesh,
                cam,
                &face.textures,
                face.skeleton.clone(),
                face.vertex_nodes.clone(),
            ));
            scene_model_map.push(Some(renderers.len() - 1));
        }
        let view_proj = camera
            .as_ref()
            .map(|c| crate::render::model3d::Model3dRenderer::view_proj_of(c))
            .unwrap_or([0.0; 16]);
        let particles_camera = camera.as_ref().map(|c| {
            (
                crate::render::model3d::look_at_d3d_z_up(c.eye, c.at),
                crate::render::model3d::ndc_z_unit_range(
                    &crate::render::model3d::perspective_e0295(c.fov, 800.0 / 600.0, c.near, c.far),
                ),
            )
        });
        let mut gpu = WorldModelsGpu {
            renderers,
            draws: Vec::new(),
            view_proj,
            particles: WorldParticleHosts::new(),
            format,
            particles_camera,
            scene_model_map,
        };
        gpu.sync_particles(device, queue, format, scene);
        gpu.refresh_draws(scene);
        gpu
    }

    /// 每实体 PRE2 宿主对账（实体新增/移除/换模后调用；E-0326 增补二 事实⑧⑨）。
    ///
    /// 输入＝场景实例全集的呈现投影：`visible` 承载清单可见性（隐藏=不绘制、
    /// 状态保留），`placement` 承载实例放置（节点矩阵复合），`template`＝模型
    /// 共享 PRE2 模板（无记录=None→显式空支清空）。返回对账审计。
    ///
    /// 生产接线面：只做 holder 对账与新建/重建，不含步进（dt 写站沿留⑥）。
    pub fn sync_particles(
        &mut self,
        device: &crate::render::wgpu::Device,
        queue: &crate::render::wgpu::Queue,
        format: crate::render::wgpu::TextureFormat,
        scene: &WorldScene,
    ) -> HostSyncAudit {
        let entries: Vec<HostEntry<'_>> = scene
            .instances()
            .iter()
            .filter_map(|inst| {
                let model = inst.model?;
                // 装载失败/无渲染器＝无宿主（不白垫）。
                let renderer = self.scene_model_map.get(model).copied().flatten()?;
                let template = scene
                    .models()
                    .get(model)
                    .and_then(|m| m.particles2.as_ref());
                Some(HostEntry {
                    entity: inst.entity,
                    model,
                    renderer,
                    visible: inst.visible,
                    placement: inst.transform.as_ref().map(|t| t.matrix()),
                    template,
                })
            })
            .collect();
        self.particles.sync(
            device,
            queue,
            format,
            self.particles_camera.map(|(_, p)| p).unwrap_or([0.0; 16]),
            &entries,
        )
    }

    /// 上传本帧粒子视空间网格（须在显式步进之后、帧编码之前调用）。
    ///
    /// 生产帧未接线步进（dt 写站沿留⑥）时零存活粒子 ⇒ 零批，本调用无副作用；
    /// 显式步进（测试/未来接线）后批数由 [`FrameOutcome::world_particle_batches`]
    /// 观察。视图矩阵＝[`Self::particles_camera`] 的视图半（与
    /// [`crate::render::model3d::Model3dRenderer::upload_particles2`] 同源）。
    pub fn upload_particles(&mut self) {
        if let Some((view, _)) = self.particles_camera {
            self.particles.upload(&view, &[]);
        }
    }

    /// 绘制清单刷新（可见性/脚本单位差分后调用——CPU 场景单一源）。
    pub fn refresh_draws(&mut self, scene: &WorldScene) {
        self.draws.clear();
        self.draws.reserve(scene.stats().drawable);
        for (m, tr) in scene.draws() {
            if let Some(Some(r)) = self.scene_model_map.get(m) {
                self.draws.push(crate::render::frame3d::WorldModelDraw {
                    renderer: *r,
                    world: tr.matrix(),
                });
            }
        }
    }

    /// 场景模型下标→渲染器下标（装载失败位＝`None`；逐实例姿态面定位渲染器用）。
    pub fn renderer_of_model(&self, model: usize) -> Option<usize> {
        self.scene_model_map.get(model).copied().flatten()
    }

    /// 对局相机域覆盖（CAM-W 刀 2026-12-12，帧级显式输入）：替换视图投影与
    /// 粒子相机对。合成单一源＝调用方（E-0323 C1/C5 域值球坐标 eye/target
    /// ×E-0254 WRES-EV `FUN_6f0d31d0` 透视/`FUN_6f0d2ad0` 基——`game_client::
    /// game_camera::from_state`）；未覆盖时保持装载面相机（CAMS[0]/fallback
    /// ——上方承载声明）。幂等（同矩阵重复覆盖同值）。三矩阵须同源一次
    /// 合成（`view`=基半、`proj`=NDC 适配后投影半、`view_proj`=合成），
    /// 不得自攒（粒子两矩阵不得合成——构造面注记同源）。
    pub fn override_camera(
        &mut self,
        view_proj: crate::render::model3d::Mat4,
        view: crate::render::model3d::Mat4,
        proj: crate::render::model3d::Mat4,
    ) {
        self.view_proj = view_proj;
        self.particles_camera = Some((view, proj));
    }
}

/// 构建便捷面（None=无可绘制面〔零装载模型/零实例〕）。
pub fn build_world_models_gpu(
    device: &crate::render::wgpu::Device,
    queue: &crate::render::wgpu::Queue,
    format: crate::render::wgpu::TextureFormat,
    scene: &WorldScene,
) -> Option<WorldModelsGpu> {
    (scene.scene_camera().is_some() && scene.stats().drawable > 0)
        .then(|| WorldModelsGpu::build(device, queue, format, scene))
}
