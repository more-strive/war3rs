//! 世界族：世界/消费者挂接、世界帧推进、启动与回菜单、HUD 呈现（`impl GameHost` 分文件承载）。

use super::*;

impl GameHost {
    /// 世界 tick（预留接缝执行面，纪律见模块头「世界接缝」节）：推进一单位
    /// 世界模型步。**恒不触碰会话相位机**——不调 `advance_to_live`/`submit`、
    /// 不写相位；会话相位在真实 Live 观测注入前恒 WaitWorld，
    /// `TickRecord::phase` 逐 tick 落档供机械断言（**WaitWorld 不被 tick
    /// 伪装成 Live**）。
    pub fn world_tick(&mut self) -> Result<TickRecord, WorldTickError> {
        if self.phase != HostPhase::InGame {
            let reason = "菜单相位无世界域（宿主不持会话）";
            self.events.push(HostEvent::WorldBlocked { reason });
            return Err(WorldTickError::NotInGame);
        }
        if self.session_exited {
            let reason = "退出链已完成，世界随会话终结（待 resume_menu 释放）";
            self.events.push(HostEvent::WorldBlocked { reason });
            return Err(WorldTickError::SessionExited);
        }
        let Some(world) = self.world.as_mut() else {
            let reason = "未接入世界运行时（接缝空置）";
            self.events.push(HostEvent::WorldBlocked { reason });
            return Err(WorldTickError::NoWorld);
        };
        let snapshot = self
            .session
            .as_ref()
            .expect("InGame 相位 session 恒在（begin_play 契约）")
            .hud_snapshot();
        let outcome = world.tick(&snapshot);
        self.world_ticks += 1;
        let record = TickRecord {
            tick: self.world_ticks,
            phase: snapshot.phase,
            outcome: outcome.clone(),
        };
        if let Some(consumer) = self.tick_consumer.as_mut() {
            consumer.consume(&record);
        }
        self.events.push(HostEvent::WorldTick {
            tick: record.tick,
            outcome: record.outcome.clone(),
        });
        Ok(record)
    }

    // ── 正式世界域（运行时装配班：链序与纪律见模块头同名节） ──────────────

    /// 接入正式世界域（后到覆盖=先前实例整体释放）：显式输入=玩家表槽数
    /// （表长静态未证=调用方给定，slot 0=env 同体记录恒在）+本机槽
    /// [env+0x610]（「在局模式/本机玩家槽」两读法张力=E-0231 未决⑧；写方
    /// 未证=显式给值）。任意相位可接入；驱动仅 InGame；随 `resume_menu`
    /// 与会话/HUD 整体释放。
    pub fn attach_world_runtime(&mut self, slots: NonZeroUsize, local_slot_0610: i32) {
        self.world_rt = Some(crate::world_runtime::WorldRuntime::new(
            slots,
            local_slot_0610,
        ));
        self.ticks_rt = Some(crate::tick_runtime::TickRuntime::new());
    }

    /// 世界启动编排（E-0231 事实A 十三段，显式输入=旗标 0x80000/两隐藏实参/
    /// host 钩）：委托持有的 [`crate::world_runtime::WorldRuntime::world_start`]。
    /// 成功=终门过（速率档施加到时钟域）；失败=六短路点之一（已执行段状态
    /// 写保留在 game 域）。**不触碰会话相位机**。
    pub fn world_start(
        &mut self,
        host: &mut dyn crate::worldstart::WorldStartHost,
        flag_0x80000: bool,
        hidden_ecx: u32,
        hidden_edx: u32,
    ) -> Result<(), WorldStartError> {
        if self.phase != HostPhase::InGame {
            return Err(WorldStartError::NotInGame);
        }
        let Some(world) = self.world_rt.as_mut() else {
            return Err(WorldStartError::NoWorldRuntime);
        };
        world
            .world_start(host, flag_0x80000, hidden_ecx, hidden_edx)
            .map_err(WorldStartError::Failed)
    }

    /// 一次正式世界帧（任务链：SessionRuntime 站态 → `worldclock::advance`
    /// （经 [`crate::world_runtime::WorldRuntime::drive_tick`] 别名桥单一源=
    /// `TickRuntime::drive` 单一泵）→ HUD 刷新 → 本记账）。
    ///
    /// - **时间戳显式输入**（`ts_ms`；本链无墙钟读取——原版驱动=E-0231
    ///   事实C 回调链 FUN_6f14cd40 未证，值由调用方给）。
    /// - **HUD 刷新=HudRuntime 真接口**（内部 [`GameHost::hud_frame`]：
    ///   `hud.update(session)`+`first_frame`+纹理缓存维护；外域钩
    ///   `WorldTickHost::hud_refresh` 只是通知，与刷新本体分离）。
    /// - **恒不触碰会话相位机**：[`WorldTickFrame::session_phase`] 逐帧落档
    ///   ——Live 观测注入前恒 WaitWorld（**WaitWorld/模型态不被伪装成
    ///   `Phase::Live`** 的机械审计锚）。
    /// - 事件面复用 [`HostEvent::WorldTick`]/[`HostEvent::WorldBlocked`]（变体
    ///   集被既有套件穷举锁定）；结果映射=plan-world-run 台账轮次 6 契约：
    ///   门关（WaitWorld/WorldInitialized）或无 GameTick=Idle，Playing 且有
    ///   GameTick=Advanced。
    pub fn world_tick_frame(
        &mut self,
        host: &mut dyn crate::tick_runtime::WorldTickHost,
        ts_ms: i32,
    ) -> Result<WorldTickFrame, WorldFrameBlocked> {
        if self.phase != HostPhase::InGame {
            let reason = "菜单相位无世界域（宿主不持会话）";
            self.events.push(HostEvent::WorldBlocked { reason });
            return Err(WorldFrameBlocked::NotInGame);
        }
        if self.session_exited {
            let reason = "退出链已完成，世界随会话终结（待 resume_menu 释放）";
            self.events.push(HostEvent::WorldBlocked { reason });
            return Err(WorldFrameBlocked::SessionExited);
        }
        let (Some(world), Some(ticks)) = (self.world_rt.as_mut(), self.ticks_rt.as_mut()) else {
            let reason = "正式世界域未接入（attach_world_runtime 空置）";
            self.events.push(HostEvent::WorldBlocked { reason });
            return Err(WorldFrameBlocked::NoWorldRuntime);
        };
        let drive = match world.drive_tick(ticks, host, ts_ms) {
            Ok(report) => report,
            Err(crate::world_runtime::AdvanceBlocked::SpeedDenominatorZero) => {
                let reason =
                    "速度分母零（E-0231 未决⑨：[env+0x22b8] 写方未证；AdvanceBlocked 拒绝）";
                self.events.push(HostEvent::WorldBlocked { reason });
                return Err(WorldFrameBlocked::SpeedDenominatorZero);
            }
        };
        let world_phase = world.phase();
        // HUD 刷新（HudRuntime 真接口——非空回调；InGame 恒 Some）。
        let (hud_refreshed, hud_quads) = match self.hud_frame() {
            Some((_, stats)) => (true, stats.quads),
            None => (false, 0),
        };
        self.world_frames += 1;
        let session_phase = self
            .session
            .as_ref()
            .expect("InGame 相位 session 恒在（begin_play 契约）")
            .phase();
        let outcome = match world_phase {
            crate::world_runtime::WorldPhase::Playing if drive.cause.game_ticks > 0 => {
                TickOutcome::Advanced
            }
            _ => TickOutcome::Idle,
        };
        self.events.push(HostEvent::WorldTick {
            tick: self.world_frames,
            outcome,
        });
        Ok(WorldTickFrame {
            frame: self.world_frames,
            ts_ms,
            world_phase,
            session_phase,
            drive,
            hud_refreshed,
            hud_quads,
        })
    }

    // ── 退出清理面 ─────────────────────────

    /// 退出收尾（要求 `ExitToMenu` 已完成）：HUD 运行时+纹理缓存+会话+世界域
    /// （正式域+接缝面）整体释放，回 Menu。epoch/tick/帧计数单调不重置
    /// （代数可审计）。
    pub fn resume_menu(&mut self) -> Result<ResumeMenuReport, &'static str> {
        if self.phase != HostPhase::InGame {
            return Err("菜单相位无可收尾");
        }
        if !self.session_exited {
            return Err("退出链未完成（先 submit(ExitToMenu)）");
        }
        let world_released = self.world.is_some() || self.world_rt.is_some();
        let report = ResumeMenuReport {
            released_textures: self.cache.len(),
            epoch_released: self.epoch,
            sessions_total: self.sessions_total,
            world_released,
        };
        self.session = None;
        self.hud = None;
        self.hud_list = None;
        self.cache.clear();
        self.session_exited = false;
        self.world = None;
        self.tick_consumer = None;
        self.world_rt = None;
        self.ticks_rt = None;
        self.phase = HostPhase::Menu;
        self.events.push(HostEvent::MenuResumed {
            released_textures: report.released_textures,
            epoch_released: report.epoch_released,
            sessions_total: report.sessions_total,
        });
        Ok(report)
    }

    // ── GPU 呈现面 ─────────────────────────

    /// 离屏呈现当前 HUD 帧（内部先 `hud_frame` 取新帧）：WARP 软件适配器
    /// +`FramePipeline::render_list_to_rgba8`（E-0216/E-0135 参照口径）。
    /// 返回 (标量证明, 读回像素字节)——像素由调用方做逐位恒等/sha256/覆盖
    /// 断言（机械像素验证，不做观感推断）。
    pub fn present_hud(&mut self) -> Result<(PresentProof, Vec<u8>), HostPresentError> {
        if self.phase != HostPhase::InGame {
            self.events.push(HostEvent::PresentBlocked {
                reason: "菜单相位无可呈现内容".into(),
            });
            return Err(HostPresentError::NoSession);
        }
        let Some((list, stats)) = self.hud_frame() else {
            self.events.push(HostEvent::PresentBlocked {
                reason: "HUD 帧不可得".into(),
            });
            return Err(HostPresentError::NoSession);
        };
        self.ensure_gpu()?;
        let GpuDomain {
            device,
            queue,
            pipeline,
        } = self.gpu.as_ref().expect("ensure_gpu 后恒在");
        let mut textures = Vec::with_capacity(self.cache.len());
        for e in &self.cache {
            textures.push(upload_rgba8_mips(
                device,
                queue,
                e.width,
                e.height,
                &[(0, e.payload.clone())],
            ));
        }
        let pixels = pipeline
            .render_list_to_rgba8(device, queue, &list, &textures, self.width, self.height)
            .map_err(|e| {
                let reason = format!("render_list_to_rgba8: {e:?}");
                self.events.push(HostEvent::PresentBlocked {
                    reason: reason.clone(),
                });
                HostPresentError::RenderFailed(reason)
            })?;
        self.present_runs += 1;
        let coverage = pixels.chunks_exact(4).filter(|px| px[3] > 0).count();
        let proof = PresentProof {
            run: self.present_runs,
            epoch: self.epoch,
            quads: stats.quads,
            textures: stats.textures.len(),
            coverage,
        };
        self.events.push(HostEvent::Presented {
            run: proof.run,
            quads: proof.quads,
            textures: proof.textures,
            coverage,
        });
        Ok((proof, pixels))
    }

    /// 惰性 GPU 域（WARP 软件适配器；不可得=结构化阻塞不假成功）。
    fn ensure_gpu(&mut self) -> Result<(), HostPresentError> {
        if self.gpu.is_some() {
            return Ok(());
        }
        let instance = crate::render::headless_instance();
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::None,
            force_fallback_adapter: true,
            compatible_surface: None,
            apply_limit_buckets: false,
        }));
        let adapter = match adapter {
            Ok(a) => a,
            Err(e) => {
                let reason = format!("WARP 适配器不可得：{e:?}");
                self.events.push(HostEvent::PresentBlocked {
                    reason: reason.clone(),
                });
                return Err(HostPresentError::AdapterUnavailable(reason));
            }
        };
        let info = adapter.get_info();
        if info.device_type != wgpu::DeviceType::Cpu {
            let reason = format!("要求软件适配器（确定性口径），枚举到 {info:?}");
            self.events.push(HostEvent::PresentBlocked {
                reason: reason.clone(),
            });
            return Err(HostPresentError::AdapterUnavailable(reason));
        }
        let (device, queue) =
            match pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())) {
                Ok(pair) => pair,
                Err(e) => {
                    let reason = format!("request_device 失败：{e:?}");
                    self.events.push(HostEvent::PresentBlocked {
                        reason: reason.clone(),
                    });
                    return Err(HostPresentError::AdapterUnavailable(reason));
                }
            };
        let pipeline = FramePipeline::new(&device, &queue, wgpu::TextureFormat::Rgba8Unorm);
        self.gpu = Some(GpuDomain {
            device,
            queue,
            pipeline,
        });
        Ok(())
    }
}
