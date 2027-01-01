//! 对局逐实例姿态层（E-0332 消费注记二：单位动画链宿主 × 世界场景 × 世界模型 GPU 面；2026-12-05 UANIM-2）。
//!
//! 放置装饰的看板骨架另取当前视图前向和展示序列，和单位共享裁剪、缓存与绘制顺序。
//! 每呈现帧一步 [`UnitPoseLayer::step`]。活性集＝脚本单位面（须与 `WorldScene::update_script_units`
//! **同一快照**——场景与宿主见同一活性集，离场同帧生效）＋各单位的媒体（场景模型装载面的
//! `MdlxModel`→[`UnitMedia`]，按场景模型下标缓存）。步内次序：①宿主对账挂接（＝建精灵）→
//! ②取用边界事件队列的 `AnimRequest` 并施加 → ③逐实例 `draw(now)` → ④有采样输入的可绘制单位求
//! 一帧姿态顶点字节、写入其实例自持的顶点缓冲（缓冲按实体复用、内容逐帧重写）。
//!
//! 姿态引用 [`PoseRef`] 与绘制清单平行同序（[`UnitPoseLayer::pose_refs`]＝`WorldScene::draw_instances`
//! 序＝`WorldModelsGpu::refresh_draws` 产物序——调用方不得截短清单）。
//! E-0313 单位 DNC 槽在场时，用同一提交链写入 CUnit 灯项。无独立姿态时采样原共享动画和 UV。
//!
//! 工程承载声明（未证处不外推）：`now`＝调用方显式交入的呈现帧时间戳；不可见单位不产姿态但照常
//! 推进（隐藏精灵是否推进未取证）。采样输入取动画对象序列域
//! （`crate::world_runtime::unit_anim::UnitAnim::render_sample_input`——序列字 0xfffe 的回绕／弹头帧按
//! 旧序列的时间记录呈现，不丢帧）；动画对象序列越时间记录表（异常域）的单位回退共享顶点缓冲。

use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;

use crate::render::anima::SeqTime;
use crate::render::clip_volume::{Bounds, ClipVolume};
use crate::render::frame3d::{PoseRef, WindowedPose};
use crate::render::model3d::instance_light::{pack_lit_vertices, LightVertex};
use crate::render::model3d::mat_mul;
use crate::render::wgpu;
use crate::world_entities::EntityId;
use crate::world_runtime::unit_anim::present::{AnimUnit, UnitAnimHost};
use crate::world_runtime::unit_anim::UnitMedia;
use crate::world_runtime::unit_attrs::UnitAttrState;
use crate::world_state::ScriptUnitsFace;

use super::{WorldModelsGpu, WorldScene};

/// 一步的增量读数（审计面）：宿主计数取本步前后差；`posed`／`unposed`＝本帧可绘制实例分账。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PoseStep {
    pub attached: u32,
    pub detached: u32,
    pub applied: u32,
    pub deferred: u32,
    pub dropped: u32,
    /// 本帧已上传姿态的可绘制实例数。
    pub posed: usize,
    /// 本帧无独立姿态的可绘制实例数，含仅上传灯项的实例。
    pub unposed: usize,
}

struct PoseBuffer {
    reference: PoseRef,
    animated: bool,
    /// 缓冲容量（字节）。
    capacity: usize,
    /// 最近一次重写时的层帧号（姿态撤销判据）。
    frame: u64,
}

/// 对局逐实例姿态层（世界场景在场期一份；设备/队列在构造时绑定）。
pub struct UnitPoseLayer {
    anim: UnitAnimHost,
    device: wgpu::Device,
    queue: wgpu::Queue,
    /// 带独立姿态或灯项的顶点缓冲（按实体）。
    poses: BTreeMap<EntityId, PoseBuffer>,
    /// 本帧确认在视锥外的姿态。缓存中的旧顶点只用于复用缓冲对象。
    clipped: HashSet<EntityId>,
    /// 媒体缓存（场景模型下标→媒体；装载失败位＝`None`）。
    media: Vec<Option<Rc<UnitMedia>>>,
    frame: u64,
}

impl UnitPoseLayer {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        Self {
            anim: UnitAnimHost::new(),
            device: device.clone(),
            queue: queue.clone(),
            poses: BTreeMap::new(),
            clipped: HashSet::new(),
            media: Vec::new(),
            frame: 0,
        }
    }

    /// 单位动画链宿主（读面）。
    pub fn anim(&self) -> &UnitAnimHost {
        &self.anim
    }

    /// 单位动画链宿主（写面——装载钟策略、显式请求入口等）。
    pub fn anim_mut(&mut self) -> &mut UnitAnimHost {
        &mut self.anim
    }

    /// 实体的当前姿态引用（本帧无姿态＝`None`）。
    pub fn pose_of(&self, entity: EntityId) -> Option<&PoseRef> {
        self.vertex_buffer_of(entity)
            .filter(|buffer| buffer.animated)
            .map(|buffer| &buffer.reference)
    }

    fn vertex_buffer_of(&self, entity: EntityId) -> Option<&PoseBuffer> {
        if self.clipped.contains(&entity) {
            return None;
        }
        self.poses.get(&entity)
    }

    /// 姿态缓冲数（审计面）。
    pub fn pose_len(&self) -> usize {
        self.poses.values().filter(|buffer| buffer.animated).count()
    }

    /// 脚本单位实体的媒体（场景模型装载面 → [`UnitMedia`]；按场景模型下标缓存）。
    fn media_of(&mut self, scene: &WorldScene, entity: EntityId) -> Option<Rc<UnitMedia>> {
        let inst = scene.instance_of(entity)?;
        let model = scene.instances()[inst].model?;
        let slot = self.media.get_mut(model)?;
        if let Some(media) = slot {
            return Some(media.clone());
        }
        let media = Rc::new(UnitMedia::from_model(&scene.model_face(model)?.model));
        *slot = Some(media.clone());
        Some(media)
    }

    /// 呈现帧一步（次序见模块头）。`face`＝本帧场景差分所用的同一脚本单位面快照；
    /// `now_ms`＝本呈现帧时间戳（对局毫秒；显式输入）。
    pub fn step(
        &mut self,
        gpu: &WorldModelsGpu,
        scene: &WorldScene,
        face: &ScriptUnitsFace,
        attrs: &mut UnitAttrState,
        now_ms: i32,
    ) -> PoseStep {
        self.step_windowed(gpu, scene, face, attrs, now_ms, false)
    }

    /// The world camera has already been applied to `gpu.view_proj`. With a
    /// live camera, reject an entirely offscreen pose before packing/upload.
    pub fn step_windowed(
        &mut self,
        gpu: &WorldModelsGpu,
        scene: &WorldScene,
        face: &ScriptUnitsFace,
        attrs: &mut UnitAttrState,
        now_ms: i32,
        cull_offscreen: bool,
    ) -> PoseStep {
        self.step_world(gpu, scene, face, Some(attrs), now_ms, cull_offscreen)
    }

    /// 装饰无需脚本车道。无单位属性宿主时仍用同一帧时间和当前视图推进。
    pub fn step_world(
        &mut self,
        gpu: &WorldModelsGpu,
        scene: &WorldScene,
        face: &ScriptUnitsFace,
        attrs: Option<&mut UnitAttrState>,
        now_ms: i32,
        cull_offscreen: bool,
    ) -> PoseStep {
        self.clipped.clear();
        self.media.resize(scene.models().len(), None);
        let active = if attrs.is_some() {
            &face.units[..]
        } else {
            &[]
        };
        let units: Vec<AnimUnit> = active
            .iter()
            .map(|u| AnimUnit {
                entity: u.entity,
                handle: u.handle,
                media: self.media_of(scene, u.entity),
            })
            .collect();
        let before = self.anim.counts;
        if let Some(attrs) = attrs {
            self.anim.step(&units, attrs, now_ms);
        }
        let after = self.anim.counts;
        let mut handle_of: HashMap<EntityId, i32> = HashMap::with_capacity(active.len());
        for u in active {
            handle_of.insert(u.entity, u.handle);
        }
        self.frame += 1;
        let frame = self.frame;
        let drawable = scene.draws().count();
        let mut posed = 0usize;
        let unit_lights = scene.unit_lights();
        let mut shared_vertices: HashMap<usize, Vec<LightVertex>> = HashMap::new();
        // 只按活跃脚本单位定位其场景实例（实体→实例下标 O(1)），不再扫描全部
        // 可绘制实例；同实体/同实例只计一次（与按绘制清单逐实例计数等价）。
        let mut seen = HashSet::with_capacity(face.units.len());
        for u in &face.units {
            let Some(inst) = scene.instance_of(u.entity) else {
                continue;
            };
            let Some(model) = scene.drawable_model_at(inst) else {
                continue;
            };
            if !seen.insert(inst) {
                continue;
            }
            let Some(renderer) = gpu.renderer_of_model(model) else {
                continue;
            };
            let mesh = &gpu.renderers[renderer];
            let ctx = handle_of
                .get(&u.entity)
                .and_then(|&handle| self.anim.get(handle))
                .and_then(|u| u.anim.render_sample_input())
                .map(|input| SeqTime {
                    seq: input.seq,
                    t_abs: input.t_abs_ms,
                    global_durs: input.global_durs,
                    global_times: input.global_times,
                });
            let placement = scene.instances()[inst]
                .transform
                .expect("drawable placement");
            let clip = cull_offscreen.then_some(placement);
            if let Some(lights) = unit_lights {
                let instance = ctx
                    .as_ref()
                    .and_then(|ctx| mesh.sample_unit_light_vertices(ctx));
                let animated = instance.is_some();
                let vertices = instance.as_deref().unwrap_or_else(|| {
                    shared_vertices
                        .entry(renderer)
                        .or_insert_with(|| mesh.shared_light_vertices(now_ms as f32))
                });
                if self.pose_visible(gpu, u.entity, renderer, clip, || {
                    Bounds::from_points(vertices.iter().map(|v| v.position))
                }) {
                    let bytes = pack_lit_vertices(vertices, placement, lights);
                    self.upload_vertices(u.entity, renderer, &bytes, animated);
                    posed += usize::from(animated);
                }
            } else if let Some(skinned) =
                ctx.as_ref().and_then(|ctx| mesh.sample_pose_vertices(ctx))
            {
                posed += usize::from(self.upload_pose(gpu, u.entity, renderer, &skinned, clip));
            }
        }
        // 没有脚本单位时，地图装饰仍然独立推进。
        if let Some(forward) = gpu.view_forward() {
            for &inst in &scene.billboard_doodads {
                let Some(model) = scene.drawable_model_at(inst) else {
                    continue;
                };
                let Some(renderer) = gpu.renderer_of_model(model) else {
                    continue;
                };
                let entry = &scene.instances()[inst];
                let placement = entry.transform.expect("drawable placement");
                let face = scene.model_face(model).expect("drawable face");
                let seq = gpu.renderers[renderer].active_sequence();
                if let Some(skinned) = face.doodad_pose(&placement, forward, seq, now_ms) {
                    posed += usize::from(self.upload_pose(
                        gpu,
                        entry.entity,
                        renderer,
                        &skinned,
                        cull_offscreen.then_some(placement),
                    ));
                }
            }
        }
        let unposed = drawable.saturating_sub(posed + self.clipped.len());
        self.poses.retain(|_, pb| pb.frame == frame);
        PoseStep {
            attached: after.attached - before.attached,
            detached: after.detached - before.detached,
            applied: after.applied - before.applied,
            deferred: after.deferred - before.deferred,
            dropped: after.dropped - before.dropped,
            posed,
            unposed,
        }
    }

    fn upload_pose(
        &mut self,
        gpu: &WorldModelsGpu,
        entity: EntityId,
        renderer: usize,
        skinned: &[[f32; 3]],
        clip_placement: Option<super::ModelTransform>,
    ) -> bool {
        if !self.pose_visible(gpu, entity, renderer, clip_placement, || {
            Bounds::from_points(skinned.iter().copied())
        }) {
            return false;
        }
        let bytes = gpu.renderers[renderer].pack_pose_vertices(skinned);
        self.upload_vertices(entity, renderer, &bytes, true);
        true
    }

    fn pose_visible(
        &mut self,
        gpu: &WorldModelsGpu,
        entity: EntityId,
        renderer: usize,
        clip_placement: Option<super::ModelTransform>,
        bounds: impl FnOnce() -> Bounds,
    ) -> bool {
        if let Some(placement) = clip_placement {
            let mvp = mat_mul(&gpu.view_proj, &placement.matrix());
            if !ClipVolume::new(&mvp).intersects(bounds()) {
                self.clipped.insert(entity);
                if let Some(pb) = self
                    .poses
                    .get_mut(&entity)
                    .filter(|pb| pb.reference.renderer == renderer)
                {
                    pb.frame = self.frame;
                }
                return false;
            }
        }
        true
    }

    fn upload_vertices(&mut self, entity: EntityId, renderer: usize, bytes: &[u8], animated: bool) {
        let frame = self.frame;
        match self.poses.get_mut(&entity) {
            Some(pb) if pb.reference.renderer == renderer && pb.capacity >= bytes.len() => {
                self.queue.write_buffer(&pb.reference.buffer, 0, bytes);
                pb.animated = animated;
                pb.frame = frame;
            }
            _ => {
                let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("war3-world-unit-pose-vertices"),
                    size: bytes.len().max(256) as u64,
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                self.queue.write_buffer(&buffer, 0, bytes);
                self.poses.insert(
                    entity,
                    PoseBuffer {
                        reference: PoseRef { renderer, buffer },
                        animated,
                        capacity: bytes.len().max(256),
                        frame,
                    },
                );
            }
        }
    }

    /// 与 `WorldModelsGpu::refresh_draws` 平行同序的无头姿态引用表。
    pub fn pose_refs(&self, gpu: &WorldModelsGpu, scene: &WorldScene) -> Vec<Option<PoseRef>> {
        if self.poses.is_empty() {
            return Vec::new();
        }
        gpu.draw_entities(scene)
            .map(|(entity, renderer)| {
                self.vertex_buffer_of(entity)
                    .filter(|buffer| buffer.reference.renderer == renderer)
                    .map(|buffer| buffer.reference.clone())
            })
            .collect()
    }

    /// Windowed frames distinguish a rejected pose from a shared mesh.
    pub fn windowed_poses(&self, gpu: &WorldModelsGpu, scene: &WorldScene) -> Vec<WindowedPose> {
        if self.poses.is_empty() && self.clipped.is_empty() {
            return Vec::new();
        }
        gpu.draw_entities(scene)
            .map(|(entity, renderer)| {
                if self.clipped.contains(&entity) {
                    WindowedPose::Clipped
                } else {
                    self.poses
                        .get(&entity)
                        .filter(|pb| pb.reference.renderer == renderer)
                        .map_or(WindowedPose::Shared, |pb| {
                            WindowedPose::Uploaded(pb.reference.clone())
                        })
                }
            })
            .collect()
    }
}
