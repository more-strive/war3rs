//! 模型 PRE2 粒子的挂载、步进与偏好应用。

use super::{Mat4, Model3dRenderer, TexturePayload};

impl Model3dRenderer {
    /// 挂载 PRE2 粒子系统（E-0322 C4：与模型几何集共享深度缓冲、同 pass 尾段绘制）。
    pub fn attach_particles2(
        &mut self,
        system: crate::render::particle2::Particle2System,
        textures: &[TexturePayload],
    ) {
        if system.is_empty() {
            self.particles2 = None;
            return;
        }
        self.particles2 = Some(crate::render::particle2::Particle2Gpu::new(
            &self.device,
            &self.queue,
            self.format,
            system,
            textures,
            self.camera_proj,
            self.fog,
            self.shading_on,
        ));
    }

    /// 步进挂载的 PRE2 粒子系统（CPU 模拟）并立即重建上传本帧视空间网格到 GPU。
    pub fn step_particles2(&mut self, dt_secs: f32) {
        self.step_particles2_cpu(dt_secs);
        self.upload_particles2();
    }

    /// 仅执行 CPU 步进（预热环用，末帧再统一调用 [`Self::upload_particles2`] 上传 GPU）。
    pub fn step_particles2_cpu(&mut self, dt_secs: f32) {
        let Some(p2) = &mut self.particles2 else {
            return;
        };
        let sk = self.skeleton.as_ref();
        let world = &self.last_world;
        let t_abs = self.last_eval_t.unwrap_or(self.anim_frame_ms);
        let global_durs = p2.system.global_durs.clone();
        let seq_time = self.last_eval_t.map(|t| crate::render::anima::SeqTime {
            seq: self.active_sequence,
            t_abs: t,
            global_durs: &global_durs,
            global_times: &self.anim_globals,
        });
        let node_world = |obj_id: u32| -> Option<crate::render::anima::Xform> {
            let sk = sk?;
            let idx = sk.band_ids().binary_search(&obj_id).ok()?;
            world.get(idx).copied()
        };
        p2.system
            .step_all(dt_secs, t_abs as f32, seq_time.as_ref(), node_world);
    }

    /// 将当前存活粒子网格上传到 GPU 缓冲（须在相机更新与步进之后调用）。
    pub fn upload_particles2(&mut self) {
        if let Some(p2) = &mut self.particles2 {
            p2.upload_frame(&self.camera_view, &self.last_frame_lights);
        }
    }

    /// 审计面：挂载的 PRE2 粒子系统引用。
    pub fn particles2(&self) -> Option<&crate::render::particle2::Particle2System> {
        self.particles2.as_ref().map(|g| &g.system)
    }

    /// 审计面：当前帧待绘制的 PRE2 粒子批数。
    pub fn particles2_batch_count(&self) -> usize {
        self.particles2
            .as_ref()
            .map_or(0, |g| g.active_batch_count())
    }

    /// 对挂载的 PRE2 粒子系统施加全局密度档（E-0326 未决② 消费：角层模型与
    /// 对局单位模型共用 `Model3dRenderer`，本方法覆盖两条渲染路径）。
    ///
    /// 缺省未应用偏好态=发射器 `density_scale=1.0f`
    /// （[`crate::prefs::PARTICLE_DENSITY_UNAPPLIED_INIT`]）——**未挂载/未调用
    /// pref 时零改动**，既有菜单像素回归不受影响。`pref_val`=Options `Particles`
    /// （`0→0.25f/1→0.50f/2→0.90f/_→1.0f`，E-0326 增补一 事实⑥）。
    /// 返回施加后的密度系数；未挂载 PRE2 返 `None`。
    ///
    /// **严禁**对 `render::ribbon`（RIBB）施加密度缩放（E-0326 增补一 事实⑦：
    /// `CRibbonEmitter` 对 `0x6f199e10`/`0x6fb689ec` 零引用）。
    pub fn apply_particles_pref(&mut self, pref_val: i32) -> Option<f32> {
        self.particles2
            .as_mut()
            .map(|g| g.system.apply_particles_pref(pref_val))
    }

    /// 显式设密度系数（`FUN_6f19a2c0` `[0.0,1.0]` 守卫；越界=none 态不改）。
    /// 未挂载 PRE2 → `None`；越界 → `Some(false)`；成功 → `Some(true)`。
    pub fn set_particles_density_scale(&mut self, val: f32) -> Option<bool> {
        self.particles2
            .as_mut()
            .map(|g| g.system.set_density_scale(val))
    }

    /// 审计面：挂载 PRE2 当前密度系数（未挂载=None；与 E-0326 缺省 1.0f 对合）。
    pub fn particles2_density_scale(&self) -> Option<f32> {
        self.particles2
            .as_ref()
            .and_then(|g| g.system.emitters.first().map(|e| e.density_scale))
    }

    /// 以本渲染器当前骨架姿态/序列钟步进**外部** PRE2 系统（世界实体宿主用；
    /// E-0326 增补二 事实⑨⑩：每实体 holder 独立，节点世界矩阵同源
    /// `[0x6fbee648]` 走查面）。
    ///
    /// `placement`=实例放置矩阵（世界场景实体变换；None=模型空间承载）。
    /// 节点矩阵= `placement × 节点世界矩阵`，使 `[+0x198]` 发射矩阵落在世界域
    /// （非 `ModelSpace` 粒子左乘后即世界坐标，事实④）。dt 为**显式输入**——
    /// 生产帧钟驱面走 `WorldParticleHosts::step_all_from_clock`（增补三 事实⑭
    /// `FUN_6f77a1e0` 转录：`(now−last)×scale`＋带门 ×0.001，R-EV3-1），本方法
    /// 不读帧钟。
    ///
    /// **R-EV3-2 序列钟载体**：KPEV/KP2 采样时间＝序列带区间时间——`last_eval_t`
    /// 在位时构造 `SeqTime{seq, t_abs}`（区间起点＋帧内时间）透传采样核，对应
    /// 引擎链 `FUN_6f77d350` 尾段 `[anim+0x58]`→×0x8c+`[owner+0x18]` 序列记录带→
    /// 轨区间→`FUN_6f77a720`；`None`（未求值）＝绝对轴域。序列激活（哪个序列在
    /// 播）＝E-0332 单位动画域，本方法不落。
    pub fn step_external_particles2(
        &self,
        system: &mut crate::render::particle2::Particle2System,
        dt_secs: f32,
        placement: Option<&Mat4>,
    ) {
        let sk = self.skeleton.as_ref();
        let world = &self.last_world;
        let t_abs = self.last_eval_t.unwrap_or(self.anim_frame_ms);
        let global_durs = system.global_durs.clone();
        let seq_time = self.last_eval_t.map(|t| crate::render::anima::SeqTime {
            seq: self.active_sequence,
            t_abs: t,
            global_durs: &global_durs,
            global_times: &self.anim_globals,
        });
        system.step_all_with_base(
            dt_secs,
            t_abs as f32,
            seq_time.as_ref(),
            placement,
            |obj_id| {
                let sk = sk?;
                let idx = sk.band_ids().binary_search(&obj_id).ok()?;
                world.get(idx).copied()
            },
        );
    }
}
