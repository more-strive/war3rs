//! 世界场景实体 GPU 就绪件与构建入口（E-0249 面①消费）。

use super::*;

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
            renderers: Vec::new(),
            draws: Vec::with_capacity(scene.instances().len()),
            view_proj,
            particles: WorldParticleHosts::new(),
            format,
            particles_camera,
            scene_model_map: Vec::with_capacity(scene.models().len()),
        };
        gpu.sync_models(device, queue, scene);
        gpu.sync_particles(device, queue, format, scene);
        gpu.refresh_draws(scene);
        gpu
    }

    /// Register models appended by a scene update before refreshing draws and particle hosts.
    /// Existing renderer indices and per-entity particle state stay valid across updates.
    pub fn sync_models(
        &mut self,
        device: &crate::render::wgpu::Device,
        queue: &crate::render::wgpu::Queue,
        scene: &WorldScene,
    ) {
        if self.scene_model_map.len() == scene.models().len() {
            return;
        }
        let Some((cam, _)) = scene.scene_camera() else {
            return;
        };
        for m in scene.models().iter().skip(self.scene_model_map.len()) {
            let Some(face) = m.face.as_ref() else {
                self.scene_model_map.push(None);
                continue;
            };
            let mut renderer = crate::render::model3d::Model3dRenderer::with_skeleton(
                device,
                queue,
                self.format,
                &face.mesh,
                cam,
                &face.textures,
                face.skeleton.clone(),
                face.vertex_nodes.clone(),
            );
            renderer.enable_world_vertex_lights();
            if let Some(tint) = m.tint {
                renderer.set_material_tint(tint);
            }
            // 模型级 GEOA 和材质按初始站姿采样，扎根时保留 alternate（E-0336）。
            // 多候选取登记序首个，无候选沿用装载序列（E-0302）。
            if let Some(seq) = m.display_sequence() {
                renderer.set_active_sequence(seq);
            }
            self.renderers.push(renderer);
            self.scene_model_map.push(Some(self.renderers.len() - 1));
        }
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
                // A missing template is only relevant when clearing an
                // existing host. Avoid building transforms for the rest.
                if template.is_none() && self.particles.model_of(inst.entity).is_none() {
                    return None;
                }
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

    /// E-0295 ⑮，D3D 视图第三行就是单位前向，随 override_camera 同步。
    pub(super) fn view_forward(&self) -> Option<[f32; 3]> {
        let (view, _) = self.particles_camera.as_ref()?;
        Some([view[2], view[6], view[10]])
    }

    /// 绘制清单刷新（可见性/脚本单位差分后调用——CPU 场景单一源）。
    pub fn refresh_draws(&mut self, scene: &WorldScene) {
        self.draws.clear();
        self.draws.extend(
            mapped_draws(scene, &self.scene_model_map).map(|(_, renderer, tr)| {
                crate::render::frame3d::WorldModelDraw {
                    renderer,
                    world: tr.matrix(),
                }
            }),
        );
    }

    /// Pose entries must use the same renderer filter and order as the draws.
    pub(super) fn draw_entities<'a>(
        &'a self,
        scene: &'a WorldScene,
    ) -> impl Iterator<Item = (EntityId, usize)> + 'a {
        mapped_draws(scene, &self.scene_model_map).map(|(entity, renderer, _)| (entity, renderer))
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

/// 世界展示序列选择（「stand」标签匹配，[`crate::seqreq`] 匹配核单一源）：
/// 主词必中门（E-0306 事实⑲ `FUN_6f182ce0`）下的候选集取登记序首个
/// （确定性承载；引擎运行期同分候选按权重 RNG 抽取＝沿留）。模型无序列／
/// 无 Stand 匹配＝`None`（调用方保持 SEQS[0]——E-0302 事实①②③ 装载不选）。
///
/// 语义＝世界静态实例的展示域选序（E-0336 出生→站立终态的模型级承载）：
/// GEOA 门（E-0274 ③④）与逐序列采样在该域内求值。 Birth-first 模型
/// （SEQS[0]=Birth，域内起点键 alpha=0）由此免于「出生帧冻结全隐」。
pub fn world_display_sequence(sequences: &[crate::model::Sequence]) -> Option<usize> {
    let request = crate::seqreq::sequence_id_set("stand")?;
    let id_sets: Vec<Option<Vec<u32>>> = sequences
        .iter()
        .map(|s| crate::seqreq::sequence_id_set(&s.name))
        .collect();
    crate::seqreq::match_candidates(&id_sets, &request, false)
        .into_iter()
        .min()
}

fn mapped_draws<'a>(
    scene: &'a WorldScene,
    renderer_map: &'a [Option<usize>],
) -> impl Iterator<Item = (EntityId, usize, &'a ModelTransform)> + 'a {
    scene
        .draw_instances()
        .filter_map(move |(index, model, transform)| {
            let renderer = renderer_map.get(model).copied().flatten()?;
            Some((scene.instances()[index].entity, renderer, transform))
        })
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
