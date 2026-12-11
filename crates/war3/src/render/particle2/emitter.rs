//! PRE2 粒子·发射器运行态（`impl Particle2Emitter` 分文件承载：步进/发射/建网格；
//! 2026-12-11 自 `particle2.rs` 外移；私有方法升 `pub(super)`＝原 particle2 内私有等价）。

use super::*;

impl Particle2Emitter {
    pub fn new(desc: Particle2Desc, seed: u32) -> Self {
        let latitude_rad = desc.latitude_deg * std::f32::consts::PI / 180.0;
        let longitude_rad = if desc.line_emitter {
            0.0
        } else {
            std::f32::consts::TAU
        };
        let mut init_mat = IDENTITY;
        init_mat[12] = desc.pivot[0];
        init_mat[13] = desc.pivot[1];
        init_mat[14] = desc.pivot[2];
        let world_mat = mat_mul(&init_mat, &ROT_Z_POS_90);
        let rate = desc.emission_rate.max(0.0);
        let cap = compute_pool_capacity(rate, desc.lifespan, desc.squirt);
        Self {
            speed: desc.speed,
            variation: desc.variation,
            latitude_rad,
            longitude_rad,
            gravity: desc.gravity,
            emission_rate: rate,
            width: desc.width,
            length: desc.length,
            density_scale: crate::prefs::PARTICLE_DENSITY_UNAPPLIED_INIT,
            desc,
            rng: StormRng::new(seed),
            particles: Vec::with_capacity(cap.min(256)),
            capacity: cap,
            emit_accum: 0.0,
            prev_rate: 0.0,
            squirt_pending: false,
            visible: false,
            // 0x6f19ce73: 基类构造默认 bit1(0x2) 置位
            emit_enabled: true,
            world_mat,
            xy_u_axis: [1.0, 0.0, 0.0],
            xy_r_axis: [0.0, -1.0, 0.0],
            xy_basis_valid: false,
        }
    }

    /// 设置全局粒子密度系数（`FUN_6f19a2c0` `[0.0, 1.0]` 守卫，越界返回 `false` 保留旧值）。
    pub fn set_density_scale(&mut self, val: f32) -> bool {
        if !(0.0..=1.0).contains(&val) {
            return false;
        }
        self.density_scale = val;
        true
    }

    /// 按 E-0322 事实③④ 推进一帧：`KP2*` 采样 → `mat * R_z(+π/2)` → `0x6f19f390`/`0x6f19d9c0`。
    pub fn step(
        &mut self,
        dt_secs: f32,
        node_world: &Xform,
        t_abs_ms: f32,
        sequences: &[(u32, u32)],
        seq_time: Option<&SeqTime>,
    ) {
        // 1. 0x6f77ec10 采样 8 条 KP2* 轨
        let vis_val = self
            .desc
            .track_visibility
            .as_ref()
            .and_then(|s| s.sample(sequences, seq_time, t_abs_ms, 1.0))
            .unwrap_or(1.0);
        self.visible = vis_val > 0.0 && !self.desc.squirt;

        if let Some(v) = self
            .desc
            .track_variation
            .as_ref()
            .and_then(|s| s.sample(sequences, seq_time, t_abs_ms, self.desc.variation))
        {
            self.variation = v;
        }
        if let Some(v) = self
            .desc
            .track_speed
            .as_ref()
            .and_then(|s| s.sample(sequences, seq_time, t_abs_ms, self.desc.speed))
        {
            self.speed = v;
        }
        if let Some(v) = self
            .desc
            .track_emission_rate
            .as_ref()
            .and_then(|s| s.sample(sequences, seq_time, t_abs_ms, self.desc.emission_rate))
        {
            let clamped = v.max(0.0);
            if self.desc.squirt && clamped > 0.0 && self.prev_rate <= 0.0 && vis_val > 0.0 {
                self.squirt_pending = true;
            }
            self.prev_rate = clamped;
            self.emission_rate = clamped;
        }
        if let Some(v) = self
            .desc
            .track_gravity
            .as_ref()
            .and_then(|s| s.sample(sequences, seq_time, t_abs_ms, self.desc.gravity))
        {
            self.gravity = v;
        }
        if let Some(v) = self
            .desc
            .track_latitude
            .as_ref()
            .and_then(|s| s.sample(sequences, seq_time, t_abs_ms, self.desc.latitude_deg))
        {
            self.latitude_rad = v * std::f32::consts::PI / 180.0;
        }
        if let Some(v) = self
            .desc
            .track_length
            .as_ref()
            .and_then(|s| s.sample(sequences, seq_time, t_abs_ms, self.desc.length))
        {
            self.length = v;
        }
        if let Some(v) = self
            .desc
            .track_width
            .as_ref()
            .and_then(|s| s.sample(sequences, seq_time, t_abs_ms, self.desc.width))
        {
            self.width = v;
        }

        // 2. 0x6f77dcaf: 节点世界矩阵右乘 R_z(+π/2)
        self.world_mat = mat_mul(node_world, &ROT_Z_POS_90);

        // 3. 0x6f19f3e4: |dt| < 2^-22 零步门
        if dt_secs.abs() < EPS_2_NEG_22 {
            return;
        }
        let dt = dt_secs.clamp(0.0, DT_CAP_SECS);
        if self.desc.lifespan <= 0.0 {
            self.particles.clear();
            return;
        }

        // 4. 0x6f19f1d0: 池容量刷新
        let want_cap =
            compute_pool_capacity(self.emission_rate, self.desc.lifespan, self.desc.squirt);
        if want_cap > self.capacity {
            self.capacity = want_cap;
        }

        // 5. 0x6f19da14 / 0x6f19da1f: Squirt 突发喷射（乘 0x6f199e10 密度系数，初始 age=0）
        if self.squirt_pending {
            let count =
                ((self.density_scale * self.emission_rate).floor() as usize).min(self.capacity);
            for _ in 0..count {
                if self.particles.len() >= self.capacity {
                    break;
                }
                let p = self.emit_particle(0.0);
                self.particles.push(p);
            }
            self.squirt_pending = false;
        }

        // 6. 0x6f19daa3 / 0x6f19dac9: 连续发射（乘 0x6f199e10 密度系数；bit0 可见 && bit1 使能）
        if self.visible && self.emit_enabled && self.emission_rate > 0.0 {
            self.emit_accum += self.density_scale * self.emission_rate * dt;
            let n = self.emit_accum.floor() as usize;
            if n > 0 {
                self.emit_accum -= n as f32;
                for _ in 0..n {
                    if self.particles.len() >= self.capacity {
                        break;
                    }
                    let p = self.emit_particle(dt);
                    self.particles.push(p);
                }
            }
        }

        // 7. 0x6f19dbf7 / 0x6f19dde0: 步进存活粒子、切换生命段、重力积分与回收
        let lifespan = self.desc.lifespan;
        let gravity = self.gravity;
        let seg0_end = self.desc.segments[0].t_end;
        let seg1_end = self.desc.segments[1].t_end;
        let half_g_dt2 = 0.5 * gravity * dt * dt;
        let g_dt = gravity * dt;

        let mut i = 0;
        while i < self.particles.len() {
            let p = &mut self.particles[i];
            p.age += dt;
            if p.seg_index == 0 && p.age > seg0_end {
                p.seg_index = 1;
            }
            if p.seg_index == 1 && p.age > seg1_end {
                p.seg_index = 2;
            }
            if p.age >= lifespan || p.seg_index >= 2 {
                self.particles.swap_remove(i);
                continue;
            }
            p.pos[0] += p.vel[0] * dt;
            p.pos[1] += p.vel[1] * dt;
            p.pos[2] += p.vel[2] * dt - half_g_dt2;
            p.vel[2] -= g_dt;
            i += 1;
        }
        // 0x6f19dd1a: 步尾清 bit0
        self.visible = false;
    }

    /// `CPlaneParticleEmitter::EmitParticle`（`0x6f19f640`）。
    pub(super) fn emit_particle(&mut self, dt: f32) -> Particle2Instance {
        let age = self.rng.rand01() * dt;
        let r_y = self.rng.rand_m1_p1();
        let r_x = self.rng.rand_m1_p1();
        let lx = 0.5 * self.length * r_x;
        let ly = 0.5 * self.width * r_y;
        let pos = if self.desc.model_space {
            [lx, ly, 0.0]
        } else {
            mul_point_mat4(&self.world_mat, [lx, ly, 0.0])
        };

        let theta = self.latitude_rad * self.rng.rand_m1_p1();
        let phi = self.longitude_rad * self.rng.rand_m1_p1();
        let spd = self.speed * (1.0 + self.variation * self.rng.rand_m1_p1());
        let r_xy = spd * theta.sin();
        let vz = spd * theta.cos();
        let vy = r_xy * phi.sin();
        let vx = r_xy * phi.cos();
        let vel = if self.desc.model_space {
            [vx, vy, vz]
        } else {
            mul_vec_mat4(&self.world_mat, [vx, vy, vz])
        };
        Particle2Instance {
            pos,
            seg_index: 0,
            vel,
            age,
        }
    }

    /// 发射本发射器的视空间粒子网格（`0x6f19dff0` → `0x6f19ebf0` → `0x6f19e1d0`）。
    ///
    /// `view_mat` 为左手 `look_at_d3d_z_up`（`+Z` 朝前，远大近小）；`SortPrimitivesFarZ`
    /// 按 `view_pos.z` 降序发射（与 `0x6f19d7f0`/`0x6f19d6c0` 大根堆逐项等价）。
    pub fn build_mesh(
        &mut self,
        view_mat: &Mat4,
        selected_lights: &[EngineLight],
        shading_on: bool,
        out_verts: &mut Vec<Particle2Vertex>,
        out_indices: &mut Vec<u32>,
    ) {
        if self.particles.is_empty() {
            return;
        }
        let xform = if self.desc.model_space {
            mat_mul(view_mat, &self.world_mat)
        } else {
            *view_mat
        };

        // 构造绘制序（SortPrimitivesFarZ 按视空间 +Z 降序＝远→近）。
        let mut order: Vec<(usize, f32)> = self
            .particles
            .iter()
            .enumerate()
            .map(|(idx, p)| {
                let vz =
                    xform[2] * p.pos[0] + xform[6] * p.pos[1] + xform[10] * p.pos[2] + xform[14];
                (idx, vz)
            })
            .collect();
        if self.desc.sort_far_z {
            order.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        }

        let inv_cols = 1.0 / (self.desc.cols as f32);
        let inv_rows = 1.0 / (self.desc.rows as f32);
        let cols = self.desc.cols;
        let has_head = self.desc.head_or_tail.has_head();
        let has_tail = self.desc.head_or_tail.has_tail();
        let lit_mode =
            shading_on && self.desc.render_state_record() & 0x1 == 0 && !selected_lights.is_empty();
        // 视空间朝向法线（0x6f19e603: 法线恒 (0,0,1)，转回世界空间的视线方向近似用于点光 N·L）。
        let view_fwd_world = [-view_mat[2], -view_mat[6], -view_mat[10]];

        for (p_idx, _) in order {
            let p = self.particles[p_idx];
            if p.seg_index >= 2 {
                continue;
            }
            let sample = self.desc.segments[p.seg_index].eval(p.age);
            let mut color = [
                f32::from(sample.rgba[0]) / 255.0,
                f32::from(sample.rgba[1]) / 255.0,
                f32::from(sample.rgba[2]) / 255.0,
                f32::from(sample.rgba[3]) / 255.0,
            ];
            if lit_mode {
                let wp = if self.desc.model_space {
                    mul_point_mat4(&self.world_mat, p.pos)
                } else {
                    p.pos
                };
                let lv = vertex_light_e0304(wp, view_fwd_world, selected_lights);
                for k in 0..3 {
                    color[k] = (color[k] * lv[k]).clamp(0.0, 1.0);
                }
            }

            let vp = mul_point_mat4(&xform, p.pos);
            let scale = sample.scale;

            if self.desc.xy_quad {
                let u_raw = mul_vec_mat4(&xform, [p.vel[0], p.vel[1], 0.0]);
                let r_raw = mul_vec_mat4(&xform, [p.vel[1], -p.vel[0], 0.0]);
                let u_len2 = u_raw[0] * u_raw[0] + u_raw[1] * u_raw[1] + u_raw[2] * u_raw[2];
                if u_len2 >= EPS_2_NEG_22 {
                    let inv_u = 1.0 / u_len2.sqrt();
                    let r_len2 = r_raw[0] * r_raw[0] + r_raw[1] * r_raw[1] + r_raw[2] * r_raw[2];
                    let inv_r = if r_len2 > 0.0 {
                        1.0 / r_len2.sqrt()
                    } else {
                        0.0
                    };
                    self.xy_u_axis = [u_raw[0] * inv_u, u_raw[1] * inv_u, u_raw[2] * inv_u];
                    self.xy_r_axis = [r_raw[0] * inv_r, r_raw[1] * inv_r, r_raw[2] * inv_r];
                    self.xy_basis_valid = true;
                } else if !self.xy_basis_valid {
                    // 首颗粒子零水平速度时用节点局部 XY 基兜底，避免零面积退化。
                    let u_fb = mul_vec_mat4(&xform, [1.0, 0.0, 0.0]);
                    let r_fb = mul_vec_mat4(&xform, [0.0, -1.0, 0.0]);
                    let ul = (u_fb[0] * u_fb[0] + u_fb[1] * u_fb[1] + u_fb[2] * u_fb[2]).sqrt();
                    let rl = (r_fb[0] * r_fb[0] + r_fb[1] * r_fb[1] + r_fb[2] * r_fb[2]).sqrt();
                    if ul > 0.0 && rl > 0.0 {
                        self.xy_u_axis = [u_fb[0] / ul, u_fb[1] / ul, u_fb[2] / ul];
                        self.xy_r_axis = [r_fb[0] / rl, r_fb[1] / rl, r_fb[2] / rl];
                        self.xy_basis_valid = true;
                    }
                }
            }

            if has_head {
                let col = (sample.head_cell % cols) as f32 * inv_cols;
                let row = (sample.head_cell / cols) as f32 * inv_rows;
                let base_v = out_verts.len() as u32;
                for k in 0..4 {
                    let [cx, cy] = BASE_CORNERS[k];
                    let pos = if self.desc.xy_quad {
                        [
                            vp[0]
                                + (cy * scale) * self.xy_u_axis[0]
                                + (cx * scale) * self.xy_r_axis[0],
                            vp[1]
                                + (cy * scale) * self.xy_u_axis[1]
                                + (cx * scale) * self.xy_r_axis[1],
                            vp[2]
                                + (cy * scale) * self.xy_u_axis[2]
                                + (cx * scale) * self.xy_r_axis[2],
                        ]
                    } else {
                        [vp[0] + cx * scale, vp[1] + cy * scale, vp[2]]
                    };
                    let uv = [
                        col + BASE_UVS[k][0] * inv_cols,
                        row + BASE_UVS[k][1] * inv_rows,
                    ];
                    out_verts.push(Particle2Vertex { pos, uv, color });
                }
                out_indices.extend_from_slice(&[
                    base_v,
                    base_v + 1,
                    base_v + 2,
                    base_v + 3,
                    base_v + 2,
                    base_v + 1,
                ]);
            }

            if has_tail {
                let col = (sample.tail_cell % cols) as f32 * inv_cols;
                let row = (sample.tail_cell / cols) as f32 * inv_rows;
                let nv = mul_vec_mat4(&xform, [-p.vel[0], -p.vel[1], -p.vel[2]]);
                let tx = nv[0] * self.desc.tail_length;
                let ty = nv[1] * self.desc.tail_length;
                let tz = nv[2] * self.desc.tail_length;
                let tail_end = [vp[0] + tx, vp[1] + ty, vp[2] + tz];
                // 0x6f19f4e0: max(tx^2 + ty^2, 1.0)
                let len = (tx * tx + ty * ty).max(1.0).sqrt();
                let inv_len = scale / len;
                let px = ty * inv_len;
                let py = tx * inv_len;

                let base_v = out_verts.len() as u32;
                let positions = [
                    [vp[0] - px, vp[1] + py, vp[2]],
                    [vp[0] + px, vp[1] - py, vp[2]],
                    [tail_end[0] - px, tail_end[1] + py, tail_end[2]],
                    [tail_end[0] + px, tail_end[1] - py, tail_end[2]],
                ];
                for k in 0..4 {
                    let uv = [
                        col + BASE_UVS[k][0] * inv_cols,
                        row + BASE_UVS[k][1] * inv_rows,
                    ];
                    out_verts.push(Particle2Vertex {
                        pos: positions[k],
                        uv,
                        color,
                    });
                }
                out_indices.extend_from_slice(&[
                    base_v,
                    base_v + 1,
                    base_v + 2,
                    base_v + 3,
                    base_v + 2,
                    base_v + 1,
                ]);
            }
        }
    }
}
