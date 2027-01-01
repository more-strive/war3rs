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
//! - w3d 自定义对象使用已核对的 file/numVar 覆写；原版表模型覆写仍未决；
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
mod billboard;

pub use pose::{PoseStep, UnitPoseLayer};
mod daynight;
mod effects;
mod gpu;
mod terrain_z;

pub use gpu::{build_world_models_gpu, world_display_sequence, WorldModelsGpu};
pub use terrain_z::TerrainZModel;

/// 场景实例来源域（审计分类；与 [`crate::world_entities::EntitySource`]
/// 对位但按呈现消费面收窄）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstanceDomain {
    /// doo 造物（destructable 族带行——E-0249 已证模型域）。
    DooDestructable,
    /// doo 装饰（doodad 族带行——E-0281 数字形拼名已驱动）。
    DooDoodad,
    /// doo 地图对象档来源（包括继承基础模型的自定义装饰）。
    DooMapObject,
    /// 脚本单位（车道活记录——E-0281 UnitUI e0 file 已驱动）。
    ScriptUnit,
    /// Script-created world point effect (E-0313 E3).
    GroundEffect,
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
    /// 逐实例队色下标（脚本单位=显式 `SetUnitColor` 颜色优先（E-0318 U6），
    /// 缺席沿 owner 玩家槽 `team_color_index` no-game 臂推导（R316
    /// OWNERTEAM-W）；doo=None〔全局默认面〕；越建模集=None〔审计
    /// `unit_team_unmodeled`，网格走全局默认面〕）。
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

/// 模型键（路径×队色变体×初始形态×树纹理键×地图颜色——[`WorldScene::ensure_model`] 去重域；
/// 同路径不同 owner 队色=各自独立网格——[`crate::render::entity_render::
/// EntityRenderRegistry::bind_with_owner`] 逐实例形同口径；R316 OWNERTEAM-W）。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct ModelKey {
    path: String,
    // GEOA 和材质采样域由共享渲染器持有，同路径同队色的不同形态须分开。
    rooted: bool,
    /// 队色下标（None=无队色烘焙）。
    team: Option<u32>,
    /// 树纹理键（CAM-TILEWH2 R288）。
    tree: Option<(u32, String)>,
    tint: Option<[u8; 3]>,
}

/// 唯一模型装载结局。
pub struct SceneModel {
    rooted: bool,
    /// Map RGB modulation shared by the instances that use this model.
    pub tint: Option<[u8; 3]>,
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

impl SceneModel {
    /// E-0336：扎根后的站姿按单位词表匹配，包含 Walk 的序列也可命中。
    pub fn display_sequence(&self) -> Option<usize> {
        use crate::world_runtime::unit_anim::{
            engine::{TAG_ALTERNATE, TAG_STAND},
            ring::resolve_candidates,
            UnitMedia,
        };
        let model = &self.face.as_ref()?.model;
        if self.rooted {
            let media = UnitMedia::from_model(model);
            resolve_candidates(&media, &[TAG_STAND, TAG_ALTERNATE], 0)
                .into_iter()
                .min()
        } else {
            world_display_sequence(&model.sequences)
        }
    }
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

struct UnitModelSpec {
    path: UnitModelPath,
    scale: f32,
    rooted: bool,
}

/// 世界场景实体集合（呈现侧物化；单一源=世界快照）。
pub struct WorldScene {
    models: Vec<SceneModel>,
    daynight_lights: daynight::DayNightLights,
    ground_effects: effects::GroundEffects,
    map_assets: Option<crate::mapload::MapArchive>,
    model_index: HashMap<ModelKey, usize>,
    instances: Vec<SceneInstance>,
    /// 放置装饰中需逐实例看板求值的槽位。隐藏不移槽，步进时复核可绘制性。
    billboard_doodads: Vec<usize>,
    instance_index: HashMap<EntityId, usize>,
    /// 单位模型解析快照（装配期物化——update 时点无带存续；E-0281）。
    unit_models: HashMap<[u8; 4], UnitModelSpec>,
    /// 单位放置 z 地形采样模型（None=单位变换未建；E-0249 面②）。
    terrain_z: Option<TerrainZModel>,
    audit: SceneAudit,
    /// 队色输入（R286 设计消费·R293：doo 面模板装载 replaceable 1/2 部件按
    /// corpus 队色谱烘焙——`set_team_input` 供给；None=既有承载不变）。脚本
    /// 单位面自 R316 起逐实例按 owner 解析（[`Self::script_unit_team`]），
    /// 本字段=其未建模 owner 的回退面。
    team_input: Option<crate::render::model3d::TeamColorMeshInput>,
}

pub(crate) fn read_world_asset(
    map: Option<&mut crate::mapload::MapArchive>,
    read: &mut impl FnMut(&str) -> std::io::Result<Vec<u8>>,
    path: &str,
) -> std::io::Result<Vec<u8>> {
    let Some(map) = map else {
        return read(path);
    };
    match map.read(path.as_bytes()) {
        Ok(bytes) => Ok(bytes),
        Err(map_error) => read(path).map_err(|install_error| {
            std::io::Error::other(format!("map: {map_error}, install: {install_error}"))
        }),
    }
}

impl WorldScene {
    /// 脚本单位物化前，按创建载荷的同一类型表绑定初始形态。
    pub fn bind_unit_forms(
        &mut self,
        init: &crate::world_runtime::unit_anim::init_slk::UnitInitTable,
    ) {
        for (id, spec) in &mut self.unit_models {
            spec.rooted = init.is_rooted(u32::from_be_bytes(*id));
        }
    }

    /// 空场景。
    pub fn empty() -> Self {
        WorldScene {
            models: Vec::new(),
            daynight_lights: daynight::DayNightLights::default(),
            ground_effects: effects::GroundEffects::default(),
            map_assets: None,
            model_index: HashMap::new(),
            instances: Vec::new(),
            billboard_doodads: Vec::new(),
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
        read: impl FnMut(&str) -> std::io::Result<Vec<u8>>,
    ) -> Self {
        Self::from_prelude_with_map(prelude, destructable, doodad, units, terrain_z, None, read)
    }

    /// Build with the nested map archive mounted ahead of installed assets (E-0098).
    pub fn from_prelude_with_map(
        prelude: &WorldPrelude,
        destructable: &DestructableModelTable<'_>,
        doodad: &DoodadModelTable<'_>,
        units: &UnitModelTable<'_>,
        terrain_z: Option<TerrainZModel>,
        map_assets: Option<crate::mapload::MapArchive>,
        mut read: impl FnMut(&str) -> std::io::Result<Vec<u8>>,
    ) -> Self {
        let mut scene = WorldScene::empty();
        scene.map_assets = map_assets;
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
                self.classify_destructable(
                    path,
                    tree_tex,
                    destructable.map_color(&inst.obj_id),
                    read,
                )
            }
            DooDefinitionRef::FamilyBand(crate::world_entities::DooFamily::Doodad)
            | DooDefinitionRef::MapObject { ext: ".w3d", .. } => {
                // E-0281 事实C：装饰=FUN_6f6cf930 数字形（无生命域分支）。
                let (domain, path) = if let DooDefinitionRef::MapObject { record, .. } = definition {
                    self.audit.map_object_domain += 1;
                    let path = doodad.resolve_custom(&inst.obj_id, &record.base_id, variant);
                    (InstanceDomain::DooMapObject, path)
                } else {
                    self.audit.doodad_domain += 1;
                    (InstanceDomain::DooDoodad, Some(doodad.resolve(&inst.obj_id, variant)))
                };
                let model = path.and_then(|path| match path {
                    DoodadModelPath::Resolved { mpq_path, .. } => {
                        let team = self.team_input.clone();
                        let tint = doodad.variant_color(
                            &inst.obj_id,
                            variant,
                            domain == InstanceDomain::DooMapObject,
                        );
                        let idx = self.ensure_model(mpq_path, None, team, false, tint, read);
                        Some(idx)
                    }
                    DoodadModelPath::RandomVariant { .. } => {
                        self.audit.random_variant += 1;
                        None
                    }
                    DoodadModelPath::VariantOutOfRange { .. } => {
                        self.audit.variant_out_of_range += 1;
                        None
                    }
                    DoodadModelPath::EmptyFile
                    | DoodadModelPath::NoRow
                    | DoodadModelPath::NoFileColumn => {
                        self.audit.no_row_or_file += 1;
                        None
                    }
                });
                (domain, model)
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
        tint: Option<[u8; 3]>,
        read: &mut impl FnMut(&str) -> std::io::Result<Vec<u8>>,
    ) -> (InstanceDomain, Option<usize>) {
        match path {
            DestructableModelPath::Alive { mpq_path, .. } => {
                let team = self.team_input.clone();
                let idx = self.ensure_model(mpq_path, tree_tex, team, false, tint, read);
                (InstanceDomain::DooDestructable, Some(idx))
            }
            DestructableModelPath::Dead { mpq_path, .. } => {
                // E-0281：死态=D 后缀（lightweight）/同形（非 lightweight）
                // ——与活态同一装载面（可绑定）。
                self.audit.dead_state += 1;
                let team = self.team_input.clone();
                let idx = self.ensure_model(mpq_path, tree_tex, team, false, tint, read);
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
        rooted: bool,
        tint: Option<[u8; 3]>,
        read: &mut impl FnMut(&str) -> std::io::Result<Vec<u8>>,
    ) -> usize {
        let tint = tint.filter(|&rgb| rgb != [255; 3]);
        let key = ModelKey {
            rooted,
            path: mpq_path.clone(),
            team: team.as_ref().map(|t| t.index),
            tree: tree_tex.clone(),
            tint,
        };
        if let Some(&idx) = self.model_index.get(&key) {
            return idx;
        }
        let idx = self.models.len();
        let mut read = |path: &str| read_world_asset(self.map_assets.as_mut(), read, path);
        let face = ModelFace::from_world_reader(
            &mut read,
            &mpq_path,
            team.as_ref(),
            tree_tex.as_slice(),
        );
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
            rooted,
            tint,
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
        if matches!(
            inst.domain,
            InstanceDomain::DooDoodad | InstanceDomain::DooMapObject
        ) && inst
            .model
            .and_then(|i| self.model_face(i))
            .is_some_and(ModelFace::has_billboard)
        {
            self.billboard_doodads.push(self.instances.len());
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
    /// （E-0229 事实E-2 整值支）、缩放取 UnitUI。面中缺席=移除（removed 旗口径）。
    pub fn update_script_units(
        &mut self,
        face: &ScriptUnitsFace,
        mut read: impl FnMut(&str) -> std::io::Result<Vec<u8>>,
    ) -> ScriptUnitsDiff {
        let mut diff = ScriptUnitsDiff::default();
        let mut seen = std::collections::HashSet::new();
        for unit in &face.units {
            seen.insert(unit.entity);
            let team_index = Self::script_unit_team_index(unit.owner, unit.team_color);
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
                            self.unit_transform(&unit.obj_id, unit.x, unit.y, unit.face);
                        self.instances[i].script_pose = Some(pose);
                    }
                    if self.instances[i].team != team_index {
                        let team = self.script_unit_team(team_index);
                        self.instances[i].model =
                            self.script_unit_model(&unit.obj_id, team, &mut read);
                        self.instances[i].team = team_index;
                    }
                }
                None => {
                    diff.added += 1;
                    self.audit.script_unit_domain += 1;
                    let team = self.script_unit_team(team_index);
                    let model = self.script_unit_model(&unit.obj_id, team, &mut read);
                    let transform = self.unit_transform(&unit.obj_id, unit.x, unit.y, unit.face);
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
                        team: team_index,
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

    /// 显式单位色优先，否则沿 owner 玩家槽推导（E-0318 U6、E-0264 增补④）。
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
    fn script_unit_team_index(owner: i32, color: Option<i32>) -> Option<u32> {
        // 单源委托（MINIMAP-CONTENT-W 2026-12-22 迁出——小地图组点同色域消费）。
        crate::render::team_colors::script_unit_team_index(owner, color)
    }

    fn script_unit_team(
        &mut self,
        index: Option<u32>,
    ) -> Option<crate::render::model3d::TeamColorMeshInput> {
        match index.and_then(crate::render::entity_render::owner_team_input) {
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
            Some(UnitModelSpec {
                path: UnitModelPath::Resolved { mpq_path, .. },
                rooted,
                ..
            }) => {
                let team = match team {
                    Some(t) => Some(t),
                    None => self.team_input.clone(),
                };
                Some(self.ensure_model(mpq_path.clone(), None, team, *rooted, None, read))
            }
            _ => {
                self.audit.no_row_or_file += 1;
                None
            }
        }
    }

    /// 脚本单位放置变换（E-0264 vt+0xe0：z=地形采样+度域朝向归一）。
    fn unit_transform(
        &mut self,
        obj_id: &[u8; 4],
        x: f32,
        y: f32,
        face_deg: f32,
    ) -> Option<ModelTransform> {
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
        let scale = self.unit_models.get(obj_id).map_or(1.0, |spec| spec.scale);
        Some(ModelTransform {
            translation: [x, y, z],
            rotation_z: face_deg * DEG_TO_RAD,
            scale: [scale; 3],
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

    /// 单实例的可绘制模型下标（与 [`Self::draw_instances`] 同过滤；按实体定位实例的
    /// 姿态步进用，避免每帧扫描全部实例做哈希查找）。
    pub fn drawable_model_at(&self, instance: usize) -> Option<usize> {
        let inst = self.instances.get(instance)?;
        if !inst.visible {
            return None;
        }
        let &m = inst.model.as_ref()?;
        self.models[m].face.as_ref()?;
        inst.transform.as_ref()?;
        Some(m)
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
/// 单位模型解析快照（UnitUI 全带物化——`update_script_units` 时点无带
/// 存续；836 行级小量，行序=row_keys 哈希迭代非确定→快照值序无关）。
fn unit_model_snapshot(table: &UnitModelTable<'_>) -> HashMap<[u8; 4], UnitModelSpec> {
    let band = table.band();
    band.row_keys()
        .filter_map(|k| {
            let mut id = [0u8; 4];
            if k.len() != 4 {
                return None;
            }
            id.copy_from_slice(k);
            Some((
                id,
                UnitModelSpec {
                    path: table.resolve(&id),
                    scale: table.model_scale(&id).unwrap_or(1.0),
                    rooted: false,
                },
            ))
        })
        .collect()
}
