//! 模型序列推进、部件材质动画与骨骼蒙皮。

use super::Model3dRenderer;
use crate::render::anima::{PaletteEntry, Xform};
use crate::render::clip_volume::Bounds;

impl Model3dRenderer {
    /// 逐部件当前生效纹理的 TEXS 下标（审计面；带内序排序键，翻页每帧改写）。
    pub fn part_texture_ids(&self) -> &[u32] {
        &self.part_tex_ids
    }

    /// 交入本帧看板参考向量（E-0302 第 59 轮修订契约 9、第 62 轮增补 9）：有 CAMS 的模型给产品每帧求出的相机对
    /// （`SceneCamera` 的 eye／at，模型根空间；引擎＝行走器入口的带 `+0x30`／`+0x34`＝相机轨 #7／#8），
    /// 无 CAMS 的界面态给 [`crate::render::anima::Facing::no_camera`]。下一次 `render_animated*` 起生效；
    /// 模型无位组／0x40 旗标节点时对结果无影响。
    pub fn set_facing(&mut self, facing: crate::render::anima::Facing) {
        self.facing = facing;
    }

    /// E-0303 契约 10：翻页轨每帧的有效纹理号——逐部件取有效纹理槽，变了就换绑
    /// （bind group 布局同静态部件绑组，只换纹理视图）。不依赖骨架与绑定表：调用点在 [`Self::animate`]
    /// 的无骨架提前返回之前。模型不含 KMTF 键轨时零动作。
    fn update_flipbook(&mut self, frame_t: i64, eval_t: Option<i64>, globals: &[u32]) {
        if !self.layer_anim.flipbook_enabled() {
            return;
        }
        let ctx = crate::render::anima::SeqTime {
            seq: self.active_sequence,
            t_abs: eval_t.unwrap_or(frame_t),
            global_durs: self.layer_anim.global_durs(),
            global_times: globals,
        };
        // 逐部件本帧有效纹理号（带内序排序键）与其纹理槽＋wrap 旗标（换绑判据）——E-0303 契约 10 采样。
        let sampled: Vec<(usize, u32, Option<usize>, u8)> = (0..self.part_tex_slot.len())
            .map(|part| {
                let id = self.layer_anim.effective_texture_id(part, &ctx);
                (
                    part,
                    id,
                    self.layer_anim.texture_slot_of_id(id),
                    self.layer_anim.texture_wrap_of_id(id) & 3,
                )
            })
            .collect();
        let mut changed: Vec<(usize, Option<usize>, u8)> = Vec::new();
        for (part, id, slot, wrap) in sampled {
            self.part_tex_ids[part] = id;
            if slot != self.part_tex_slot[part] || wrap != self.part_tex_wrap[part] {
                changed.push((part, slot, wrap));
            }
        }
        for (part, slot, wrap) in changed {
            let bind = match self.flip_binds.get(&(part, slot, wrap)) {
                Some(b) => b.clone(),
                None => {
                    let b = self.make_part_bind(part, slot, wrap);
                    self.flip_binds.insert((part, slot, wrap), b.clone());
                    b
                }
            };
            self.part_binds[part] = bind;
            self.part_tex_slot[part] = slot;
            self.part_tex_wrap[part] = wrap;
            if self.layer_anim.world_tracks() {
                self.part_tex_views[part] = slot
                    .and_then(|slot| self.tex_views.get(slot))
                    .unwrap_or(&self.white_view)
                    .clone();
                self.instance_binds[part] =
                    self.make_instance_material_bind(&self.instance_uniforms, part);
            }
        }
    }

    /// GLBS 全局序列时长表（调用方 [`crate::render::SeqClock::reset_at_phase_with_globals`]
    /// 的构造输入）。
    pub fn global_sequences(&self) -> &[u32] {
        self.geoset_alpha.global_sequences()
    }

    /// 刀10+E-0260 ②消费+E-0276 事实④组合升级：时刻 T（序列毫秒域）姿态
    /// 重写顶点缓冲——CPU 蒙皮走 **0x30 调色板路径**（FUN_6f0f1370 逐式
    /// 转录，见下）。**旧整轨入口**：`t_ms`=序列内裸时间，骨架按旧入口
    /// `Skeleton::evaluate` 求值——**不在 E-0302 契约面**（维持不改）。对局实体
    /// 路径自 2026-12-05（E-0332 落码契约 9）起不再走本入口，改经
    /// `render::entity_render`（契约 7 采样核）；本入口只余菜单旧组合层与测试
    /// 对照。菜单背景／角层走 [`Self::render_animated_in_sequence`]。
    ///
    /// 转录：骨架世界矩阵→逐几何集调色板带〔条目=**组成员逐分量等权
    /// 平均**——FUN_6f12e200 全分支定谳：1 员直拷/2 员 ×0.5/3 员
    /// ×0.3333333f32/≥4 员累加÷N〕→逐顶点 GNDX u8 直索引选条目→
    /// 行·(x,y,z)+平移；零加权）。UV/深度不参与。
    pub fn render_animated(&mut self, t_ms: f32) {
        self.advance_animation(t_ms, false);
    }

    /// Capture the bounds of the same shared vertices that are uploaded.
    pub(in crate::render) fn render_animated_bounded(&mut self, t_ms: f32) -> Bounds {
        self.advance_animation(t_ms, true)
    }

    fn advance_animation(&mut self, t_ms: f32, capture_bounds: bool) -> Bounds {
        let frame_t = t_ms as i64;
        let globals = self.shared_animation_globals(frame_t);
        self.animate(frame_t, None, &globals, capture_bounds)
    }

    pub(super) fn shared_animation_globals(&self, frame_t: i64) -> Vec<u32> {
        // 旧承载的 GEOA 全局轨：按「帧内时间 mod GLBS 时长」取 time_g（与旧整轨骨架
        // 采样同一口径；菜单路径走累加钟，见 render_animated_in_sequence）。
        self.geoset_alpha
            .global_sequences()
            .iter()
            .map(|&dur| {
                if dur == 0 {
                    0
                } else {
                    frame_t.rem_euclid(i64::from(dur)) as u32
                }
            })
            .collect()
    }

    /// 菜单背景／角层路径的动画推进（E-0302 时钟契约＋第 57 轮落码契约 1／2／5／8）：
    /// `frame_ms`=SEQS[0] **帧内时间**（毫秒；由调用方 [`crate::render::SeqClock`] 按
    /// 循环真模回绕／非循环钳尾产出）；`global_times`＝该钟的逐全局序列累加钟
    /// time_g（[`crate::render::SeqClock::global_times`]）。骨架求值走
    /// [`crate::render::anima::Skeleton::evaluate_in_sequence`]（采样时刻＝「区间起点＋
    /// 帧内时间」绝对轴，恒在 SEQS[0] 内）；GEOA 门沿同一上下文采样。模型无 SEQS＝
    /// 退回 [`Self::render_animated`] 的旧承载。
    pub fn render_animated_in_sequence(&mut self, frame_ms: i64, global_times: &[u32]) {
        let eval_t = self
            .sequence_span()
            .map(|span| i64::from(span.start_ms) + frame_ms);
        self.animate(frame_ms, eval_t, global_times, false);
    }

    /// 活动序列（SEQS[0]，E-0302 事实①②③）的区间与循环位——调用方序列钟的
    /// 区间输入；模型无 SEQS=None。
    pub fn sequence_span(&self) -> Option<crate::render::SequenceSpan> {
        self.geoset_alpha.sequence_span(self.active_sequence)
    }

    /// 显式切换活动序列（E-0306 增补节消费刀，2026-12-01 M9；E-0307 事实⑦ 3 补齐，M10）：
    /// E-0302「装载不选⇒恒 SEQS[0]」的范围经 E-0306 增补节裁定收窄——**限背景模型**
    /// （其 SEQS[0] 恰为 Stand）；角层模型的序列由胶合代码按屏请求（事实⑧⑩
    /// ⑭⑮），活动序列＝请求队列头。GEOA 门、骨架采样键范围与逐全局序列钟
    /// 上下文全部沿 [`Self::active_sequence`] 取值，序列实际变化时立刻标记并全量重写
    /// `part_colors` 帧 alpha（不依赖下次时间变动，同 `frame_t` 或直接渲染即生效）。
    /// 越界序列号拒绝（保持原值——请求匹配只产合法媒体序列号，此支为防御）。
    pub fn set_active_sequence(&mut self, seq: usize) {
        if let Some(span) = self.geoset_alpha.sequence_span(seq) {
            if seq != self.active_sequence {
                self.active_sequence = seq;
                self.alpha_dirty = true;
                let (clamped, _) =
                    crate::render::anima_seqclock::wrap_core(span, self.anim_frame_ms, true);
                let eval_t = Some(i64::from(span.start_ms) + clamped);
                let globals = self.anim_globals.clone();
                self.sync_part_alphas(self.anim_frame_ms, eval_t, &globals);
            }
        }
    }

    /// 活动序列号（审计面；E-0306 M9 起＝请求队列头，背景恒 0）。
    pub fn active_sequence(&self) -> usize {
        self.active_sequence
    }

    /// 逐部件当前已上传至 `part_colors` 缓冲的帧 alpha 调制量（审计面，E-0307 事实⑦；
    /// 静态材质构造返回空片）。
    pub fn part_frame_alphas(&self) -> &[f32] {
        &self.uploaded_alpha
    }

    /// 逐部件同步 `part_colors` 帧 alpha 调制量（E-0307 事实⑦ 1–3）：
    /// 保留 E-0303 契约 8 KMTA `layer_bytes` 更新语义（采样器返 `None` ⇒ 沿留当前值），
    /// 脏门比较对象改为「当前算得的新值 != 已上传值 `uploaded_alpha[i]`」，并在 `alpha_dirty`
    /// 为真时强制全量重写（构造后首帧／`set_active_sequence` 实际换序），上传后同步回写缓存。
    fn sync_part_alphas(&mut self, frame_t: i64, eval_t: Option<i64>, globals: &[u32]) {
        if self.layer_bytes.is_empty() {
            return;
        }
        let layer_ctx = crate::render::anima::SeqTime {
            seq: self.active_sequence,
            t_abs: eval_t.unwrap_or(frame_t),
            global_durs: self.layer_anim.global_durs(),
            global_times: globals,
        };
        let force = self.alpha_dirty;
        for i in 0..self.layer_bytes.len() {
            let next = self
                .geoset_alpha
                .byte_at(i, self.active_sequence, frame_t, globals);
            if let Some(byte) = self.layer_anim.layer_alpha(i, &layer_ctx) {
                self.layer_bytes[i] = byte;
            }
            let alpha = frame_alpha(self.layer_bytes[i], next);
            if force || alpha.to_bits() != self.uploaded_alpha[i].to_bits() {
                self.queue
                    .write_buffer(&self.part_colors[i], 12, &alpha.to_le_bytes());
                self.uploaded_alpha[i] = alpha;
            }
        }
        self.alpha_dirty = false;
    }

    /// 动画钟落账＋蒙皮写回共体：`frame_t`=GEOA 门采样时刻（帧内时间域，毫秒）；
    /// `eval_t`=骨架求值时刻（Some=菜单路径「区间起点＋帧内时间」绝对轴，走
    /// E-0302 采样核；None=旧承载 `frame_t mod period_ms` 整轨采样）；`globals`＝
    /// 本帧逐全局序列累加钟。
    fn animate(
        &mut self,
        frame_t: i64,
        eval_t: Option<i64>,
        globals: &[u32],
        capture_bounds: bool,
    ) -> Bounds {
        // E-0303 契约 10／11：翻页与菜单的逐部件 UV 纹理矩阵不依赖
        // 骨架与绑定表，先于下方的无骨架提前返回。
        let material_t = if self.layer_anim.world_tracks() {
            self.sequence_span().map(|span| {
                let (frame, _) = crate::render::anima_seqclock::wrap_core(span, frame_t, true);
                i64::from(span.start_ms) + frame
            })
        } else {
            eval_t
        };
        self.update_flipbook(frame_t, material_t, globals);
        let uv_mats = self.frame_uv_matrices(frame_t, eval_t, globals);
        // 动画钟先行落账（无骨架/无绑定表模型同样按 GEOA 门控与帧 alpha 调制）。
        self.sync_part_alphas(frame_t, material_t, globals);
        self.anim_frame_ms = frame_t;
        self.anim_globals = globals.to_vec();
        self.last_eval_t = eval_t;
        if !self.has_skeleton() {
            // E-0303 契约 11：无骨架／无绑定表模型仍写逐帧 UV 纹理矩阵（仅有纹理动画层时；
            // 位置＝绑定姿态原值）。E-0304：场景着色开启时每帧重写（灯使能／位置逐帧求值）。
            if uv_mats.iter().any(Option::is_some) || self.shading_on {
                let lights = self.frame_lights(None, eval_t.unwrap_or(frame_t) as f32);
                let lv = self.write_vertex_buffer(
                    &uv_mats,
                    |i| {
                        let v = self.bind_pose[i];
                        [v[0], v[1], v[2]]
                    },
                    |i| self.bind_normals[i],
                    &lights,
                    None,
                );
                self.last_light = lv;
                self.last_frame_lights = lights;
            }
            return self.bind_bounds;
        }
        let (world, palette) = self.animation_pose(frame_t, eval_t, globals);
        let lights = self.frame_lights(Some(&world), eval_t.unwrap_or(frame_t) as f32);
        let mut bounds = Bounds::empty();
        let lv = self.write_vertex_buffer(
            &uv_mats,
            |i| {
                let [x, y, z, _, _] = self.bind_pose[i];
                self.vertex_nodes
                    .palette_entry(&palette, i)
                    .map_or([x, y, z], |e| {
                        crate::render::anima::palette_transform_vertex(e, [x, y, z])
                    })
            },
            // 法线沿同一调色板条目，免平移（FUN_6f0f1370）。
            |i| {
                let normal = self.bind_normals[i];
                self.vertex_nodes
                    .palette_entry(&palette, i)
                    .map_or(normal, |e| {
                        crate::render::anima::palette_transform_normal(e, normal)
                    })
            },
            &lights,
            capture_bounds.then_some(&mut bounds),
        );
        self.last_light = lv;
        self.last_world = world;
        self.last_frame_lights = lights;
        bounds
    }

    pub(super) fn animation_pose(
        &self,
        frame_t: i64,
        eval_t: Option<i64>,
        globals: &[u32],
    ) -> (Vec<Xform>, Vec<Vec<PaletteEntry>>) {
        let sk = self
            .skeleton
            .as_ref()
            .expect("animation pose requires a skeleton");
        let world = match eval_t {
            Some(t) => sk.evaluate_facing(
                &crate::render::anima::SeqTime {
                    seq: self.active_sequence,
                    t_abs: t,
                    global_durs: sk.global_sequences(),
                    global_times: globals,
                },
                &self.facing,
            ),
            None => {
                // 旧整轨入口（对局实体路径已改走 entity_render 的契约 7 采样；见函数注）。
                let period = sk.period_ms.max(1) as f32;
                sk.evaluate((frame_t as f32).rem_euclid(period))
            }
        };
        // 调色板带（逐消费几何集；逐组组合＝E-0276 事实④等权平均）：
        // - 菜单路径（`eval_t` 有值）：骨调色板 `L·T(−P)·W`（E-0302 第 57 轮落码契约 7＋第 59 轮修订契约 10——
        //   `L`＝节点旗标位 0x40 的修正，未置则 `L=I`；[`crate::render::anima::Skeleton::bone_palette_band`]），世界矩阵已含
        //   枢轴差（契约 6）与看板臂（契约 9；2026-11-27 菜单第 58 轮刀③、2026-11-28 M2 刀③）。
        // - 旧承载（旧组合层入口）：世界变换直乘（E-0265 ①）维持不动。
        // 2026-11-20 回滚的试验式 `T(p)·W·T(−p)`（`anima::pivot_compensate`）不是引擎式
        // （e0302.md 第 57 轮勘正候选；e0301.md 消费注记二「证伪锚」实为四元数 wxyz
        // 读法的指纹，不是对枢轴的否证）。
        let bone = eval_t.is_some();
        let palette = self
            .vertex_nodes
            .palette_members
            .iter()
            .map(|band| {
                if bone {
                    sk.bone_palette_band(band, &world, &self.facing)
                } else {
                    crate::render::anima::build_palette_band(band, &world)
                }
            })
            .collect();
        (world, palette)
    }

    /// E-0303 契约 11（菜单路径）：逐部件本帧 UV 纹理矩阵（`None`＝恒等）；模型无纹理动画层＝空表。
    pub(super) fn frame_uv_matrices(
        &self,
        frame_t: i64,
        eval_t: Option<i64>,
        globals: &[u32],
    ) -> Vec<Option<crate::render::anima::TexAnimMat>> {
        if !self.layer_anim.has_texanim() {
            return Vec::new();
        }
        let ctx = crate::render::anima::SeqTime {
            seq: self.active_sequence,
            t_abs: eval_t.unwrap_or(frame_t),
            global_durs: self.layer_anim.global_durs(),
            global_times: globals,
        };
        (0..self.part_tex_slot.len())
            .map(|part| self.layer_anim.uv_matrix(part, &ctx))
            .collect()
    }

    pub fn has_skeleton(&self) -> bool {
        self.skeleton.is_some() && !self.vertex_nodes.node_of_vertex.is_empty()
    }
}

/// E-0303 ⑬：先各自量化再合成；缺 KGAO 源为恒等字节，基 alpha 独立恒 1。
pub(super) fn frame_alpha(layer: u8, geoset: Option<u8>) -> f32 {
    (f32::from(layer) * f32::from(geoset.unwrap_or(255))) / (255.0 * 255.0)
}
