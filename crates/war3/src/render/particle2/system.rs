//! PRE2 粒子·全发射器系统（`impl Particle2System` 分文件承载）与池容量/矩阵小工具
//! （2026-12-11 自 `particle2.rs` 外移）。

use super::*;

pub(super) fn compute_pool_capacity(rate: f32, lifespan: f32, squirt: bool) -> usize {
    let continuous = (rate.max(0.0) * POOL_CAPACITY_FACTOR * lifespan.max(0.0)).ceil() as usize;
    let burst = if squirt {
        rate.max(0.0).ceil() as usize
    } else {
        0
    };
    continuous.max(burst).clamp(1, MAX_PARTICLES_PER_EMITTER)
}

pub(super) fn mul_point_mat4(m: &Mat4, p: [f32; 3]) -> [f32; 3] {
    [
        m[0] * p[0] + m[4] * p[1] + m[8] * p[2] + m[12],
        m[1] * p[0] + m[5] * p[1] + m[9] * p[2] + m[13],
        m[2] * p[0] + m[6] * p[1] + m[10] * p[2] + m[14],
    ]
}

pub(super) fn mul_vec_mat4(m: &Mat4, v: [f32; 3]) -> [f32; 3] {
    [
        m[0] * v[0] + m[4] * v[1] + m[8] * v[2],
        m[1] * v[0] + m[5] * v[1] + m[9] * v[2],
        m[2] * v[0] + m[6] * v[1] + m[10] * v[2],
    ]
}

/// 单发射器本帧绘制批。
#[derive(Debug, Clone)]
pub struct Particle2DrawBatch {
    pub emitter_index: usize,
    pub index_start: u32,
    pub index_count: u32,
}
impl Particle2System {
    /// 从已解析的 `MdlxModel` 构建全部 `PRE2` 发射器（单模型单系统；世界场景
    /// 每实体宿主走 [`Self::from_template`]）。
    pub fn from_model(model: &MdlxModel) -> Self {
        let mut texture_paths = Vec::new();
        let mut descs = Vec::with_capacity(model.particle_emitters2.len());
        for raw in &model.particle_emitters2 {
            descs.push(Particle2Desc::from_model_emitter(
                raw,
                model,
                &mut texture_paths,
            ));
        }
        Self::from_template(
            &descs,
            texture_paths,
            model.sequences.iter().map(|s| s.interval).collect(),
            model.global_sequences.clone(),
            0,
        )
    }

    /// 由共享只读模板为**单个实体**新建状态对象（E-0326 增补二 事实⑧：渲染对象
    /// 每具自持 holder，PRNG／发射累计器／粒子池逐实体独立，互不渗漏）。
    ///
    /// `seed_salt`=产品实体盐（同一实体确定性；引擎 61 词 PRNG 种子源＝沿留⑥，
    /// 本盐不冒充引擎种子）。`seed_salt=0` 与 [`Self::from_model`] 逐位同构。
    pub fn from_template(
        descs: &[Particle2Desc],
        texture_paths: Vec<String>,
        sequences: Vec<(u32, u32)>,
        global_durs: Vec<u32>,
        seed_salt: u32,
    ) -> Self {
        let mut emitters = Vec::with_capacity(descs.len());
        for (i, desc) in descs.iter().enumerate() {
            let seed = 0x1234_5678u32
                .wrapping_add((i as u32).wrapping_mul(0x9e37_79b9))
                .wrapping_add(seed_salt);
            emitters.push(Particle2Emitter::new(desc.clone(), seed));
        }
        let mut draw_order: Vec<usize> = (0..emitters.len()).collect();
        draw_order.sort_by_key(|&i| (emitters[i].desc.priority_plane, i));
        Self {
            emitters,
            texture_paths,
            sequences,
            global_durs,
            draw_order,
        }
    }

    /// holder 重建（`FUN_6f135340` 语义·E-0326 增补二 事实⑨）：`min(旧,新)` 个
    /// 发射器状态（粒子池/PRNG/累计器）原样保留为前缀，尾部按新模板新建，
    /// 多余旧发射器释放；新记录数 0＝清空（三清零空支，零发射器零绘制）。
    ///
    /// 池回收时序（沿留⑤）不在本函数承载：状态对象随 `Vec` 丢弃由 Rust 侧回收。
    pub fn rebuild_preserving_prefix(
        &mut self,
        descs: &[Particle2Desc],
        texture_paths: Vec<String>,
        sequences: Vec<(u32, u32)>,
        global_durs: Vec<u32>,
        seed_salt: u32,
    ) {
        let fresh = Self::from_template(descs, texture_paths, sequences, global_durs, seed_salt);
        let keep = self.emitters.len().min(fresh.emitters.len());
        let mut prefix: Vec<Particle2Emitter> = self.emitters.drain(..keep).collect();
        let mut tail = fresh.emitters;
        for (dst, src) in tail.iter_mut().zip(prefix.drain(..)) {
            *dst = src;
        }
        self.emitters = tail;
        self.texture_paths = fresh.texture_paths;
        self.sequences = fresh.sequences;
        self.global_durs = fresh.global_durs;
        self.draw_order = fresh.draw_order;
    }

    pub fn is_empty(&self) -> bool {
        self.emitters.is_empty()
    }

    /// 活跃粒子总数（审计与测试面）。
    pub fn total_alive(&self) -> usize {
        self.emitters.iter().map(|e| e.particles.len()).sum()
    }

    /// 广播全局粒子密度系数至全部 `PRE2` 发射器（`FUN_6f19a2c0` `[0.0, 1.0]` 守卫）。
    pub fn set_density_scale(&mut self, val: f32) -> bool {
        if !(0.0..=1.0).contains(&val) {
            return false;
        }
        for e in &mut self.emitters {
            e.density_scale = val;
        }
        true
    }

    /// 按 `pref_id=11 ("particles")` 档位更新全部 `PRE2` 发射器密度（`0→0.25/1→0.50/2→0.90/_→1.0`）。
    pub fn apply_particles_pref(&mut self, pref_val: i32) -> f32 {
        let scale = crate::prefs::particles_scale(pref_val);
        let ok = self.set_density_scale(scale);
        debug_assert!(ok);
        scale
    }

    /// 步进全部发射器。`node_world_of(object_id)` 解析节点当前世界矩阵（无骨架时回落枢轴平移矩阵）。
    pub fn step_all(
        &mut self,
        dt_secs: f32,
        t_abs_ms: f32,
        seq_time: Option<&SeqTime>,
        node_world_of: impl Fn(u32) -> Option<Xform>,
    ) {
        self.step_all_with_base(dt_secs, t_abs_ms, seq_time, None, node_world_of);
    }

    /// 步进全部发射器·带实例基矩阵（世界场景实体宿主：`base`=实例放置矩阵，
    /// 节点矩阵= `base × 节点世界矩阵`／`base × 枢轴矩阵`；E-0326 增补二 事实⑨⑩
    /// 的 `[+0x198]` 发射矩阵世界域承载）。
    pub fn step_all_with_base(
        &mut self,
        dt_secs: f32,
        t_abs_ms: f32,
        seq_time: Option<&SeqTime>,
        base: Option<&Xform>,
        node_world_of: impl Fn(u32) -> Option<Xform>,
    ) {
        let seqs = &self.sequences;
        for e in &mut self.emitters {
            let local = node_world_of(e.desc.node_object_id).unwrap_or_else(|| {
                let mut m = IDENTITY;
                m[12] = e.desc.pivot[0];
                m[13] = e.desc.pivot[1];
                m[14] = e.desc.pivot[2];
                m
            });
            let mat = match base {
                Some(b) => mat_mul(b, &local),
                None => local,
            };
            e.step(dt_secs, &mat, t_abs_ms, seqs, seq_time);
        }
    }

    /// 按 `(priority_plane, 声明序)` 生成全部发射器的视空间顶点与索引流。
    pub fn build_frame(
        &mut self,
        view_mat: &Mat4,
        lights: &[EngineLight],
        shading_on: bool,
    ) -> (Vec<Particle2Vertex>, Vec<u32>, Vec<Particle2DrawBatch>) {
        let selected = if shading_on && !lights.is_empty() {
            select_lights_e0304(lights, [0.0; 3], LIGHT_CAP_E0304)
        } else {
            Vec::new()
        };
        let mut verts = Vec::new();
        let mut indices = Vec::new();
        let mut batches = Vec::new();
        for &ei in &self.draw_order {
            let start = indices.len() as u32;
            self.emitters[ei].build_mesh(view_mat, &selected, shading_on, &mut verts, &mut indices);
            let count = indices.len() as u32 - start;
            if count > 0 {
                batches.push(Particle2DrawBatch {
                    emitter_index: ei,
                    index_start: start,
                    index_count: count,
                });
            }
        }
        (verts, indices, batches)
    }
}
