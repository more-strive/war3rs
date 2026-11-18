//! 世界场景实体集合与更新接口（E-0249×E-0229×E-0253 消费·2026-11-18 场景
//! 实体驱动链刀；纯消费零新取证）。
//!
//! 证据契约=`.zcode/plans/worldscene-e0249-20261118.md` C2。职责：把
//! 世界快照（[`crate::world_prelude::WorldPrelude`] doo 放置面 +
//! [`crate::world_state::ScriptUnitsFace`] 脚本单位面）物化为**可绘制的
//! 场景实例集**——每实例带解析结局（模型键/未证原因）、放置变换、可见性；
//! 显式差分更新接口承接脚本单位新增/移动/移除与死亡可见性。
//!
//! 单一数据源纪律：本模块**不建第二套世界状态**——doo 面=prelude 实体仓
//! 现取；脚本面=车道活记录投影现取；本模块只持有**呈现侧物化**（模型装载
//! 缓存+实例变换快照），更新入口均以世界快照为输入。
//!
//! 消费面：
//! - **E-0249 面① 事实C**（destructable `<file><N>.mdx` 变体机制——
//!   [`crate::render::entity_model_source::DestructableModelTable`] 单一解析源）；
//! - **E-0229 事实E-2/C-2**（doo 七浮点放置+生命百分比行区）；
//! - **E-0235 刀1..12/E-0260 ②**（[`ModelFace`] 装载面复用——多实例共享
//!   单模型，零新增语义）；
//! - **E-0253 U-D3**（`ScriptUnitsFace`=脚本单位世界读面：身份/owner/位置/
//!   朝向+removed 旗口径）。
//!
//! 未证面（审计行显式承载，不绘制不冒充）：
//! - 装饰域（Doodads\Doodads file 列）与单位域（UnitUI file 列）模型路径
//!   =U-ER-1 沿留（实例入集、模型键 None）；
//! - 地图对象档来源（w3b/w3d 自定义类型）file 域=未决；
//! - 死态 D/S 后缀选择（E-0249 R2）=拒绝解析（[`DestructableModelPath`]）。
//!
//! 零行为：场景物化+差分簿记；无移动/战斗/生产逻辑（消费其结果面）。

use std::collections::HashMap;

use crate::render::entity_binding::ModelTransform;
use crate::render::entity_model_source::{DestructableModelPath, DestructableModelTable};
use crate::render::game_frame::ModelFace;
use crate::world_entities::{EntityId, EntityInstance};
use crate::world_prelude::WorldPrelude;
use crate::world_state::ScriptUnitsFace;

/// 场景实例来源域（审计分类；与 [`crate::world_entities::EntitySource`]
/// 对位但按呈现消费面收窄）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstanceDomain {
    /// doo 造物（destructable 族带行——E-0249 已证模型域）。
    DooDestructable,
    /// doo 装饰（doodad 族带行——模型域未证）。
    DooDoodad,
    /// doo 地图对象档来源（w3b/w3d 自定义类型——file 域未决）。
    DooMapObject,
    /// 脚本单位（车道活记录——单位域模型未证）。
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
}

/// 脚本单位位姿读面（度域朝向原值——与 doo 弧度域双表示对偶，不换算）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScriptPose {
    pub x: f32,
    pub y: f32,
    /// 朝向（度域原值）。
    pub face: f32,
}

/// 唯一模型装载结局。
pub struct SceneModel {
    /// 已解析档内路径（模型键）。
    pub path: String,
    /// 装载产物（读档/解析失败=None——失败短述在 `load_error`）。
    pub face: Option<ModelFace>,
    /// 装载失败短述（成功=None）。
    pub load_error: Option<String>,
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
            .field("load_error", &self.load_error)
            .finish()
    }
}

/// 场景审计（未证/拒绝域计数——机器可核对边界）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SceneAudit {
    /// doo 记录成功实例化计数（=prelude.entities.placed 对拍）。
    pub doo_placed: usize,
    /// 装饰域（模型未证）。
    pub doodad_domain: usize,
    /// 地图对象档来源（file 域未决）。
    pub map_object_domain: usize,
    /// 脚本单位（单位域模型未证）。
    pub script_unit_domain: usize,
    /// 死态拒绝（D/S 选择未证）。
    pub dead_state: usize,
    /// 变体随机域拒绝。
    pub random_variant: usize,
    /// 变体越语料域拒绝。
    pub variant_out_of_range: usize,
    /// destructable 行缺/file 空。
    pub no_row_or_file: usize,
    /// 模型装载失败（路径已解析但读档/解析失败）。
    pub model_load_failed: usize,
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
    /// 隐藏实例（visible=false）。
    pub hidden: usize,
}

/// 世界场景实体集合（呈现侧物化；单一源=世界快照）。
pub struct WorldScene {
    models: Vec<SceneModel>,
    model_index: HashMap<String, usize>,
    instances: Vec<SceneInstance>,
    instance_index: HashMap<EntityId, usize>,
    audit: SceneAudit,
}

impl WorldScene {
    /// 空场景。
    pub fn empty() -> Self {
        WorldScene {
            models: Vec::new(),
            model_index: HashMap::new(),
            instances: Vec::new(),
            instance_index: HashMap::new(),
            audit: SceneAudit::default(),
        }
    }

    /// 由前置快照物化（doo 放置面全量；`read`=档内字节读取闭包——
    /// 覆盖序由调用方承载）。
    ///
    /// 模型装载：**每唯一路径一次**（`obj_id×variant` 拼名去重——多实例
    /// 共享单 [`ModelFace`]）；失败=软记录（`model_load_failed`），
    /// 绝不白垫冒充。
    pub fn from_prelude(
        prelude: &WorldPrelude,
        destructable: &DestructableModelTable<'_>,
        mut read: impl FnMut(&str) -> std::io::Result<Vec<u8>>,
    ) -> Self {
        let mut scene = WorldScene::empty();
        scene.audit.doo_placed = prelude.entities.placed;
        for inst in prelude.entities.store.entities() {
            scene.push_doo_instance(inst, destructable, &mut read);
        }
        scene
    }

    /// doo 实例物化（解析→模型键→变换）。
    fn push_doo_instance(
        &mut self,
        inst: &EntityInstance,
        destructable: &DestructableModelTable<'_>,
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
            });
            return;
        };
        let fields = inst.placement_fields();
        let transform = fields.map(|f| ModelTransform::from_placement(&f.placement));
        // 生命域（0xff=装饰哨兵→活态域承载——装饰不走 destructable 解析）。
        let life = fields.and_then(|f| match f.row.life_percent {
            0xff => None,
            v => Some(v),
        });
        let (domain, model) = match definition {
            DooDefinitionRef::FamilyBand(crate::world_entities::DooFamily::Destructable) => {
                let path = destructable.resolve(
                    &inst.obj_id,
                    fields.map(|f| f.variant).unwrap_or(0),
                    life,
                );
                self.classify_destructable(path, read)
            }
            DooDefinitionRef::FamilyBand(crate::world_entities::DooFamily::Doodad) => {
                self.audit.doodad_domain += 1;
                (InstanceDomain::DooDoodad, None)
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
        });
    }

    /// destructable 解析结局分类（审计计数+模型键）。
    fn classify_destructable(
        &mut self,
        path: DestructableModelPath,
        read: &mut impl FnMut(&str) -> std::io::Result<Vec<u8>>,
    ) -> (InstanceDomain, Option<usize>) {
        match path {
            DestructableModelPath::Alive { mpq_path, .. } => {
                let idx = self.ensure_model(mpq_path, read);
                (InstanceDomain::DooDestructable, Some(idx))
            }
            DestructableModelPath::DeadUnresolved { .. } => {
                self.audit.dead_state += 1;
                (InstanceDomain::DooDestructable, None)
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

    /// 模型键登记（每唯一路径装载一次；失败软记录）。
    fn ensure_model(
        &mut self,
        mpq_path: String,
        read: &mut impl FnMut(&str) -> std::io::Result<Vec<u8>>,
    ) -> usize {
        if let Some(&idx) = self.model_index.get(&mpq_path) {
            return idx;
        }
        let idx = self.models.len();
        let face = ModelFace::from_reader(|p: &str| read(p), &mpq_path);
        let (face, load_error) = match face {
            Ok(f) => (Some(f), None),
            Err(e) => {
                self.audit.model_load_failed += 1;
                (None, Some(e.to_string()))
            }
        };
        self.models.push(SceneModel {
            path: mpq_path.clone(),
            face,
            load_error,
        });
        self.model_index.insert(mpq_path, idx);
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

    /// 脚本单位面更新（E-0253 U-D3：车道活记录投影——新增/移动/移除差分）。
    ///
    /// 单位域模型未证：新单位入集为审计行（模型键 None）；位置/朝向原值
    /// 更新（度域不换算）。面中缺席=移除（removed 旗口径）。
    pub fn update_script_units(&mut self, face: &ScriptUnitsFace) -> ScriptUnitsDiff {
        let mut diff = ScriptUnitsDiff::default();
        let mut seen = std::collections::HashSet::new();
        for unit in &face.units {
            seen.insert(unit.entity);
            match self.instance_index.get(&unit.entity) {
                Some(&i) => {
                    let inst = &mut self.instances[i];
                    let pose = ScriptPose {
                        x: unit.x,
                        y: unit.y,
                        face: unit.face,
                    };
                    if inst.script_pose != Some(pose) {
                        if inst.script_pose.is_some() {
                            diff.moved += 1;
                        }
                        inst.script_pose = Some(pose);
                    }
                }
                None => {
                    diff.added += 1;
                    self.audit.script_unit_domain += 1;
                    self.push_instance(SceneInstance {
                        entity: unit.entity,
                        obj_id: unit.obj_id,
                        domain: InstanceDomain::ScriptUnit,
                        model: None,
                        transform: None,
                        visible: true,
                        script_pose: Some(ScriptPose {
                            x: unit.x,
                            y: unit.y,
                            face: unit.face,
                        }),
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
        self.instances.iter().filter_map(|inst| {
            if !inst.visible {
                return None;
            }
            let &m = inst.model.as_ref()?;
            self.models[m].face.as_ref()?;
            let t = inst.transform.as_ref()?;
            Some((m, t))
        })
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
            hidden: self.instances.iter().filter(|i| !i.visible).count(),
        }
    }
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
        let mut gpu = WorldModelsGpu {
            renderers,
            draws: Vec::new(),
            view_proj,
            scene_model_map,
        };
        gpu.refresh_draws(scene);
        gpu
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
