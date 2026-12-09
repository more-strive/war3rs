//! 对局世界模型的 PRE2 每实体宿主（E-0326 增补二 消费·2026-12-09 PRE2-HOST-W 窗）。
//!
//! 证据契约（`docs/evidence/e0326.md` 增补二）：
//! - **事实⑧**：管理器（doc+0x18）只读承载解析记录带（计数 `+0x4c14`／记录 `+0x4c18`
//!   步 `0x210`）；渲染对象自持 holder `+0xe4{cap,+4 count,+8 array}`，每调用新分配
//!   ⇒ 多实体共享同一 MDX 时发射器状态互不渗漏。本模块以**稳定实体身份**
//!   （[`EntityId`]）为键持有状态，只读模板（[`Pre2Template`]）按模型共享。
//! - **事实⑨**：holder 计数失配 → `FUN_6f135340` `min(旧,新)` 指针搬运（保留旧前缀）；
//!   记录数 0 → 释放＋三清零（显式空支，零发射器零绘制）；逐记录参数施加
//!   （`speed +0xa4`／`variation +0xc0`／`gravity +0xf8`／`latitude +0xdc` 度→弧度）
//!   由 [`crate::render::particle2::Particle2Desc`] 解码承载。
//! - **事实⑩**：帧更新走查器 case5（`0x6f77dc56`）＝PRE2 步进分支；dt 自
//!   `[ctx0+0x9c]+idx*0x8c+0x88` 带读出——**写站未闭（沿留⑥）**，故本模块只暴露
//!   显式 dt 入口，生产帧循环不接线，禁止以渲染帧间隔冒充原版 PRE2 dt。
//! - **事实⑪ / 增补一⑥⑦**：密度三值分立——已应用档来自 `prefs` 缓存 0xb（`0→0.25f`
//!   `1→0.50f` `2→0.90f` 其余 `→1.0f`），从未应用＝上电 `1.0f`；RIBB 零消费。
//!
//! 未决边界（不猜不补）：
//! - ④ 节点 `+0xb0` kind 字节写站；⑤ 渲染对象销毁/池回收站与 init 克隆（`FUN_6f132190`）
//!   vs 更新重建（`FUN_6f13e0f0`）两写站时序；⑥ dt 生产方与初始化批量应用相位；
//!   ⑦ PRE2 纹理精确施加站（安装体尾 `FUN_6f1a1310`／`FUN_6f19ef80` 与 TEXS/replaceable
//!   绑定）——模板贴图按既有 C4 `texture_id→TEXS path` 面解码，槽 `None`/解码失败计入
//!   [`Pre2Template::tex_failed`]，不据此声明生产绘制闭环。
//!
//! 零行为：本模块只做宿主簿记、显式步进与绘制发射，无移动/战斗/生产逻辑。

use std::collections::HashMap;
use std::io;

use crate::model::MdlxModel;
use crate::render::model3d::{Mat4, Model3dRenderer, TexturePayload};
use crate::render::model_shading::EngineLight;
use crate::render::particle2::{Particle2Desc, Particle2Gpu, Particle2System};
use crate::render::wgpu;
use crate::world_entities::EntityId;

/// 每唯一模型共享的 PRE2 只读资源（记录模板＋解码贴图；多实体共用单份）。
///
/// 与 `SceneModel::particles2` 同生命周期：装配期物化一次，实体宿主只读消费。
pub struct Pre2Template {
    /// 记录模板（`Particle2Desc` 逐字段按 E-0326 事实②/C1 解码）。
    pub descs: Vec<Particle2Desc>,
    /// 去重贴图路径（`texture_slot` 下标域）。
    pub texture_paths: Vec<String>,
    /// 模型 SEQS 区间（KP2 轨采样域）。
    pub sequences: Vec<(u32, u32)>,
    /// 模型全局序列时长（帧时间域）。
    pub global_durs: Vec<u32>,
    /// 贴图载荷（与 `texture_paths` 同序；失败位＝1×1 白垫，软记录）。
    pub textures: Vec<TexturePayload>,
    /// 解码失败路径（非空＝纹理施加面未闭合，审计用；不冒充生产闭环）。
    pub tex_failed: Vec<String>,
}

impl Pre2Template {
    /// 由已解析模型物化（无 PRE2 节＝`None`——记录数 0 显式空支）。
    pub fn from_model(
        model: &MdlxModel,
        mut read: impl FnMut(&str) -> io::Result<Vec<u8>>,
    ) -> Option<Self> {
        if model.particle_emitters2.is_empty() {
            return None;
        }
        let mut texture_paths = Vec::new();
        let mut descs = Vec::with_capacity(model.particle_emitters2.len());
        for raw in &model.particle_emitters2 {
            descs.push(Particle2Desc::from_model_emitter(
                raw,
                model,
                &mut texture_paths,
            ));
        }
        let mut textures = Vec::with_capacity(texture_paths.len());
        let mut tex_failed = Vec::new();
        for path in &texture_paths {
            let payload = read(path)
                .ok()
                .and_then(|raw| crate::assetflow::decode_blp_bytes(&raw, 0).ok())
                .and_then(|surface| {
                    crate::render::texture::rgba8_payload(&surface.pixels, 0)
                        .ok()
                        .map(|rgba| TexturePayload {
                            width: surface.width,
                            height: surface.height,
                            rgba,
                        })
                });
            match payload {
                Some(p) => textures.push(p),
                None => {
                    tex_failed.push(path.clone());
                    textures.push(TexturePayload {
                        width: 1,
                        height: 1,
                        rgba: vec![255, 255, 255, 255],
                    });
                }
            }
        }
        Some(Pre2Template {
            descs,
            texture_paths,
            sequences: model.sequences.iter().map(|s| s.interval).collect(),
            global_durs: model.global_sequences.clone(),
            textures,
            tex_failed,
        })
    }

    /// PRE2 记录数（`管理器+0x4c14` 对位）。
    pub fn record_count(&self) -> usize {
        self.descs.len()
    }

    /// 贴图解码全成功（生产绘制闭环的纹理前置；`false`=显式审计缺口）。
    pub fn textures_complete(&self) -> bool {
        self.tex_failed.is_empty()
    }
}

/// 一次宿主对账结果（`sync` 返面；机器可核对）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HostSyncAudit {
    /// 新建宿主数。
    pub created: usize,
    /// 按新模板重建（保留旧前缀）数。
    pub rebuilt: usize,
    /// 记录数 0 清空数（`FUN_6f13e0f0` 空支）。
    pub cleared: usize,
    /// 实体离场移除数。
    pub removed: usize,
    /// 原样保留数。
    pub retained: usize,
}

/// 宿主对账输入一条（场景适配层产出；测试可显式构造）。
pub struct HostEntry<'a> {
    /// 稳定实体身份（holder 键）。
    pub entity: EntityId,
    /// 场景模型下标（共享模板键）。
    pub model: usize,
    /// 渲染器下标（节点世界矩阵/序列钟源）。
    pub renderer: usize,
    /// 呈现可见性（清单可见性刷新；不可见=不绘制、状态保留）。
    pub visible: bool,
    /// 实例放置矩阵（`ModelTransform::matrix`；None=模型空间，无放置面）。
    pub placement: Option<Mat4>,
    /// 该模型 PRE2 模板（None=无 PRE2 记录，显式空支）。
    pub template: Option<&'a Pre2Template>,
}

struct EntityHost {
    entity: EntityId,
    model: usize,
    renderer: usize,
    visible: bool,
    placement: Option<Mat4>,
    /// 实体盐（PRNG 起始差异；引擎种子源沿留⑥）。
    salt: u32,
    gpu: Particle2Gpu,
}

/// 世界实体 PRE2 宿主集合（每稳定实体一具；`Vec` 序＝首次登记序，重排不串）。
pub struct WorldParticleHosts {
    hosts: Vec<EntityHost>,
    index: HashMap<EntityId, usize>,
    /// 最近一次显式应用的密度档（`None`=从未应用；新建宿主按此继承）。
    applied_pref: Option<i32>,
}

impl Default for WorldParticleHosts {
    fn default() -> Self {
        Self::new()
    }
}

impl WorldParticleHosts {
    pub fn new() -> Self {
        WorldParticleHosts {
            hosts: Vec::new(),
            index: HashMap::new(),
            applied_pref: None,
        }
    }

    /// 按实体集合对账 holder（`FUN_6f13e0f0` 语义：计数失配重建保留前缀、
    /// 记录数 0 清空、实体离场移除；清单可见性/重排只更新归属不改身份）。
    pub fn sync(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        proj: Mat4,
        entries: &[HostEntry<'_>],
    ) -> HostSyncAudit {
        let mut by_entity: HashMap<EntityId, &HostEntry<'_>> =
            HashMap::with_capacity(entries.len());
        for e in entries {
            by_entity.insert(e.entity, e);
        }
        let mut audit = HostSyncAudit::default();
        let mut kept: Vec<EntityHost> = Vec::with_capacity(self.hosts.len());
        for mut host in self.hosts.drain(..) {
            let Some(entry) = by_entity.get(&host.entity).copied() else {
                audit.removed += 1;
                continue;
            };
            let Some(tpl) = entry.template else {
                // 无 PRE2 记录＝显式空支：holder 释放（三清零对位），零绘制。
                audit.cleared += 1;
                continue;
            };
            if host.model != entry.model {
                // `FUN_6f135340`：min(旧,新) 前缀保留（状态/PRNG 延续），尾部新建。
                let mut system = host.gpu.system.clone();
                system.rebuild_preserving_prefix(
                    &tpl.descs,
                    tpl.texture_paths.clone(),
                    tpl.sequences.clone(),
                    tpl.global_durs.clone(),
                    host.salt,
                );
                host.gpu = Particle2Gpu::new(
                    device,
                    queue,
                    format,
                    system,
                    &tpl.textures,
                    proj,
                    None,
                    false,
                );
                if let Some(v) = self.applied_pref {
                    host.gpu.system.apply_particles_pref(v);
                }
                host.model = entry.model;
                audit.rebuilt += 1;
            } else {
                audit.retained += 1;
            }
            host.renderer = entry.renderer;
            host.visible = entry.visible;
            host.placement = entry.placement;
            kept.push(host);
        }
        self.hosts = kept;
        self.index.clear();
        for (i, h) in self.hosts.iter().enumerate() {
            self.index.insert(h.entity, i);
        }
        for entry in entries {
            if self.index.contains_key(&entry.entity) {
                continue;
            }
            let Some(tpl) = entry.template else {
                // 从未建过 holder 且记录数 0：不落默认发射器（不猜不垫）。
                continue;
            };
            if tpl.descs.is_empty() {
                continue;
            }
            let salt = entry.entity.get();
            let mut system = Particle2System::from_template(
                &tpl.descs,
                tpl.texture_paths.clone(),
                tpl.sequences.clone(),
                tpl.global_durs.clone(),
                salt,
            );
            if let Some(v) = self.applied_pref {
                system.apply_particles_pref(v);
            }
            let gpu = Particle2Gpu::new(
                device,
                queue,
                format,
                system,
                &tpl.textures,
                proj,
                None,
                false,
            );
            self.index.insert(entry.entity, self.hosts.len());
            self.hosts.push(EntityHost {
                entity: entry.entity,
                model: entry.model,
                renderer: entry.renderer,
                visible: entry.visible,
                placement: entry.placement,
                salt,
                gpu,
            });
            audit.created += 1;
        }
        audit
    }

    /// 显式 dt 步进单实体（E-0326 增补二 事实⑩ case5：dt 为调用方输入；
    /// 生产写站沿留⑥——**不得**以渲染帧间隔代填）。返回是否命中宿主。
    pub fn step_entity(
        &mut self,
        entity: EntityId,
        dt_secs: f32,
        renderers: &[Model3dRenderer],
    ) -> bool {
        let Some(&i) = self.index.get(&entity) else {
            return false;
        };
        let host = &mut self.hosts[i];
        let Some(renderer) = renderers.get(host.renderer) else {
            return false;
        };
        let placement = host.placement;
        renderer.step_external_particles2(&mut host.gpu.system, dt_secs, placement.as_ref());
        true
    }

    /// 显式 dt 步进单实体·放置域（无渲染器节点矩阵：节点回落枢轴，`base`＝
    /// 实例放置矩阵；无骨架模型与显式向量的确定性入口）。返回是否命中宿主。
    ///
    /// 时刻固定 `t_abs=0`、`seq_time=None`：对**无轨**记录（合成向量）即确定
    /// 行为；对带 KPEV/KP2* 轨的真档记录，无序列上下文时轨采样为 0 ⇒ 忠实零
    /// 发射（序列钟＝生产时间源，沿留⑥ 未闭——不在此以占位时刻冒充发射面）。
    pub fn step_entity_placed(&mut self, entity: EntityId, dt_secs: f32) -> bool {
        let Some(&i) = self.index.get(&entity) else {
            return false;
        };
        let host = &mut self.hosts[i];
        let placement = host.placement;
        host.gpu
            .system
            .step_all_with_base(dt_secs, 0.0, None, placement.as_ref(), |_| None);
        true
    }

    /// 显式 dt 步进全部宿主（登记序）；返回实际步进宿主数。
    pub fn step_all(&mut self, dt_secs: f32, renderers: &[Model3dRenderer]) -> usize {
        let entities: Vec<EntityId> = self.hosts.iter().map(|h| h.entity).collect();
        entities
            .into_iter()
            .filter(|e| self.step_entity(*e, dt_secs, renderers))
            .count()
    }

    /// 上传本帧视空间网格（须在相机更新与步进之后、绘制 pass 之前调用）。
    pub fn upload(&mut self, view: &Mat4, lights: &[EngineLight]) {
        for host in &mut self.hosts {
            host.gpu.upload_frame(view, lights);
        }
    }

    /// 同 pass 尾段发射（模型几何之后；仅可见宿主）。
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        for host in &self.hosts {
            if host.visible {
                host.gpu.draw(pass);
            }
        }
    }

    /// 可见宿主当前帧批数（`FrameOutcome` 观察面）。
    pub fn batch_count(&self) -> usize {
        self.hosts
            .iter()
            .filter(|h| h.visible)
            .map(|h| h.gpu.active_batch_count())
            .sum()
    }

    /// 施加已应用密度档（`pref_id=0x0b`；作用于全部宿主并记忆给新建宿主）。
    /// 返回实际施加宿主数。
    pub fn apply_particles_pref(&mut self, pref_val: i32) -> usize {
        self.applied_pref = Some(pref_val);
        for host in &mut self.hosts {
            host.gpu.system.apply_particles_pref(pref_val);
        }
        self.hosts.len()
    }

    /// 最近一次已应用档（`None`=从未应用＝上电 `1.0f`）。
    pub fn applied_pref(&self) -> Option<i32> {
        self.applied_pref
    }

    /// 宿主数（审计面）。
    pub fn host_count(&self) -> usize {
        self.hosts.len()
    }

    /// 实体→共享模型下标。
    pub fn model_of(&self, entity: EntityId) -> Option<usize> {
        self.index.get(&entity).map(|&i| self.hosts[i].model)
    }

    /// 实体→发射器数（记录数；空支=0）。
    pub fn emitter_count_of(&self, entity: EntityId) -> Option<usize> {
        self.index
            .get(&entity)
            .map(|&i| self.hosts[i].gpu.system.emitters.len())
    }

    /// 实体→当前存活粒子数（粒子池独立观察面）。
    pub fn alive_of(&self, entity: EntityId) -> Option<usize> {
        self.index
            .get(&entity)
            .map(|&i| self.hosts[i].gpu.system.total_alive())
    }

    /// 实体→逐发射器存活粒子数（前缀保留/尾部新建对拍面）。
    pub fn emitter_alive_of(&self, entity: EntityId) -> Option<Vec<usize>> {
        let &i = self.index.get(&entity)?;
        Some(
            self.hosts[i]
                .gpu
                .system
                .emitters
                .iter()
                .map(|e| e.particles.len())
                .collect(),
        )
    }

    /// 实体→当前存活粒子位置快照（PRNG/积分互不渗漏对拍面）。
    pub fn positions_of(&self, entity: EntityId) -> Option<Vec<[f32; 3]>> {
        let &i = self.index.get(&entity)?;
        Some(
            self.hosts[i]
                .gpu
                .system
                .emitters
                .iter()
                .flat_map(|e| e.particles.iter().map(|p| p.pos))
                .collect(),
        )
    }

    /// 实体→密度系数（未挂载=None）。
    pub fn density_of(&self, entity: EntityId) -> Option<f32> {
        let &i = self.index.get(&entity)?;
        self.hosts[i]
            .gpu
            .system
            .emitters
            .first()
            .map(|e| e.density_scale)
    }

    /// 实体→呈现可见性。
    pub fn visible_of(&self, entity: EntityId) -> Option<bool> {
        self.index.get(&entity).map(|&i| self.hosts[i].visible)
    }
}
