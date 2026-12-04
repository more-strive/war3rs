//! 会话族：构造/访问器、菜单装载边沿、Play 开始、HUD 帧与纹理缓存、会话命令与输入（`impl GameHost` 分文件承载）。

use super::*;

impl GameHost {
    /// 新建宿主（缺省分辨率 800×600，E-0005；皮肤门关——原版首帧种族节
    /// 选择写方未证，不设=E-0183① 显式输入口径）。
    pub fn new(install_root: impl Into<PathBuf>) -> Self {
        Self::with_resolution(
            install_root,
            HOST_DEFAULT_RESOLUTION.0,
            HOST_DEFAULT_RESOLUTION.1,
        )
    }

    /// 显式分辨率版。
    pub fn with_resolution(install_root: impl Into<PathBuf>, width: u32, height: u32) -> Self {
        GameHost {
            install_root: install_root.into(),
            width,
            height,
            phase: HostPhase::Menu,
            session: None,
            hud: None,
            hud_list: None,
            cache: Vec::new(),
            epoch: 0,
            rebuilds: 0,
            sessions_total: 0,
            session_exited: false,
            input: GameInputPump::new(),
            gpu: None,
            events: Vec::new(),
            present_runs: 0,
            world: None,
            tick_consumer: None,
            world_ticks: 0,
            world_rt: None,
            ticks_rt: None,
            world_frames: 0,
        }
    }

    // ── 查询面 ─────────────────────────

    pub fn phase(&self) -> HostPhase {
        self.phase
    }

    /// 会话引用（Menu 相位=None）。
    pub fn session(&self) -> Option<&GameSession> {
        self.session.as_ref()
    }

    /// 最近 HUD 快照便捷面。
    pub fn snapshot(&self) -> Option<HudSnapshot> {
        self.session.as_ref().map(GameSession::hud_snapshot)
    }

    /// 事件全录（序=发生序）。
    pub fn events(&self) -> &[HostEvent] {
        &self.events
    }

    /// 纹理代表数（跨帧 bind 缓存消费方接线面：跨域换表须换 epoch）。
    pub fn texture_epoch(&self) -> u64 {
        self.epoch
    }

    /// 当前纹理缓存条目（HUD 域专用；菜单域载荷在菜单程序侧）。
    pub fn texture_entries(&self) -> &[HudTextureEntry] {
        &self.cache
    }

    /// 缓存重建计数（新会话绑定/表变更各计一次）。
    pub fn texture_rebuilds(&self) -> u32 {
        self.rebuilds
    }

    /// 累计会话数。
    pub fn sessions_total(&self) -> u32 {
        self.sessions_total
    }

    /// 最近一帧 HUD DrawList（`hud_frame` 存档；直绘消费方对拍用）。
    pub fn last_draw_list(&self) -> Option<&DrawList> {
        self.hud_list.as_ref()
    }

    /// 退出链是否已完成（待 resume）。
    pub fn session_exited(&self) -> bool {
        self.session_exited
    }

    /// 世界运行时是否在持（预留接缝）。
    pub fn world_attached(&self) -> bool {
        self.world.is_some()
    }

    /// 累计世界 tick 数（宿主生命周期单调，跨会话不重置=审计面）。
    pub fn world_ticks(&self) -> u64 {
        self.world_ticks
    }

    /// 正式世界运行时引用（`attach_world_runtime` 未接入=None）。
    pub fn world_runtime(&self) -> Option<&crate::world_runtime::WorldRuntime> {
        self.world_rt.as_ref()
    }

    /// 正式世界运行时可变引用——站体驱动面（SessionRuntime 九站/时钟域显式
    /// 给值：速度分子分母写方未证〔E-0231 未决⑨〕，调用方按证据显式置位）。
    pub fn world_runtime_mut(&mut self) -> Option<&mut crate::world_runtime::WorldRuntime> {
        self.world_rt.as_mut()
    }

    /// 正式 tick 消费链引用（journal 审计面；未接入=None）。
    pub fn tick_runtime(&self) -> Option<&crate::tick_runtime::TickRuntime> {
        self.ticks_rt.as_ref()
    }

    /// 正式 tick 消费链可变引用（journal 清理/挂点登记面）。
    pub fn tick_runtime_mut(&mut self) -> Option<&mut crate::tick_runtime::TickRuntime> {
        self.ticks_rt.as_mut()
    }

    /// 累计正式世界帧数（宿主生命周期单调，跨会话不重置=审计面）。
    pub fn world_frames(&self) -> u64 {
        self.world_frames
    }

    // ── 装载边沿（菜单动作接缝） ─────────────────────────

    /// 菜单装载边沿（E-0121② 载入流自管边沿 × E-0229⑤ 档内路径支）：门位
    /// 置位、路径=菜单选图态显式供给。接线后由 menu_preview `pump_batch` 的
    /// `DelayedWrite{screen:2, value:1}` 边沿调用（接线请求在案）。
    pub fn menu_loading_edge(
        &mut self,
        map_path: impl Into<PathBuf>,
        policy: LoadPolicy,
    ) -> HostStartResult {
        let map_path = map_path.into();
        self.events.push(HostEvent::MenuLoadingEdge {
            map: map_path.to_string_lossy().into_owned(),
            gate_bit: true,
        });
        self.begin_play(
            PlayRequest {
                map_path,
                flags: PLAY_REQUEST_GATE_BIT,
            },
            policy,
        )
    }

    /// Play 通用入口（可构造门位清位=安装根路径源支→库内既有结构化
    /// Unsupported，透传不假成功）。
    pub fn begin_play(&mut self, req: PlayRequest, policy: LoadPolicy) -> HostStartResult {
        // 屏态门宿主级建模（E-0229 ⑧ Play 处理器门 FUN_6f0be360(1)——屏态
        // 门在库不建模，宿主以相位承载：非菜单相位不接受新 Play）。
        if self.phase != HostPhase::Menu {
            self.events.push(HostEvent::PlayRejected {
                reason: "对局域在位不接受新 Play（屏态门 FUN_6f0be360(1) 宿主级建模）",
            });
            return HostStartResult::Rejected {
                reason: "对局域在位不接受新 Play（屏态门 FUN_6f0be360(1) 宿主级建模）",
            };
        }
        match LoadSession::from_play_request(req, policy).run() {
            StartOutcome::Started(session) => {
                let map_name = session.hud_snapshot().map_name;
                let players = session.hud_snapshot().player_count;
                let phase = session.phase();
                // HUD 绑定（安装资源域分立供给，E-0209 输入接口契约）。
                let ctx = HudAssetContext::new(&self.install_root)
                    .with_resolution(self.width, self.height);
                match HudRuntime::bind(&session, ctx) {
                    Ok(hud) => {
                        let report = hud.report();
                        self.events.push(HostEvent::SessionStarted {
                            map_name: map_name.clone(),
                            players,
                            phase,
                        });
                        self.events.push(HostEvent::HudBound {
                            frames: report.frames_bound,
                            arena_frames: report.arena_frames,
                            fdf_missing: report.fdf_missing.len(),
                        });
                        self.session = Some(session);
                        self.hud = Some(hud);
                        self.sessions_total += 1;
                        self.phase = HostPhase::InGame;
                        HostStartResult::Started {
                            map_name,
                            players,
                            phase,
                        }
                    }
                    Err(e) => {
                        // 语料级失败：结构化弃会话（锚③无部分残留的宿主级
                        // 镜像——无会话无 HUD 无缓存增量）。
                        self.events.push(HostEvent::HudBindFailed {
                            error: e.to_string(),
                        });
                        HostStartResult::HudBindFailed {
                            error: e.to_string(),
                        }
                    }
                }
            }
            StartOutcome::Failed(f) => {
                let reason = f.error.reason();
                self.events.push(HostEvent::LoadFailed {
                    stage: f.stage,
                    reason: reason.clone(),
                });
                HostStartResult::Failed {
                    stage: f.stage,
                    reason,
                    transitions: f.transitions.len(),
                }
            }
            StartOutcome::Unsupported { what } => {
                self.events.push(HostEvent::LoadUnsupported {
                    what: what.to_string(),
                });
                HostStartResult::Unsupported {
                    what: what.to_string(),
                }
            }
            StartOutcome::BranchRejected { branch } => {
                self.events.push(HostEvent::LoadBranchRejected { branch });
                HostStartResult::BranchRejected { branch }
            }
        }
    }

    // ── HUD 绘制面 ─────────────────────────

    /// 产一帧 HUD：快照更新→first_frame→纹理缓存维护（表恒等失效）。
    /// Menu 相位=None；InGame 相位恒 Some（库内已知口径：退出后 ctor 四帧
    /// 照发——动态面承载在发射集成员表+显示位）。
    pub fn hud_frame(&mut self) -> Option<(DrawList, FirstFrameStats)> {
        if self.phase != HostPhase::InGame {
            return None;
        }
        let (list, stats) = {
            let session = self
                .session
                .as_ref()
                .expect("InGame 相位 session 恒在（begin_play 契约）");
            let hud = self
                .hud
                .as_mut()
                .expect("InGame 相位 hud 恒在（begin_play 契约）");
            hud.update(session);
            hud.first_frame()
        };
        self.refresh_texture_cache(&list);
        self.events.push(HostEvent::HudFrame {
            quads: list.quads.len(),
            textures: list.textures.len(),
            epoch: self.epoch,
        });
        self.hud_list = Some(list.clone());
        Some((list, stats))
    }

    /// 纹理缓存维护（表恒等→复用；表变/缓存空→全量重建+epoch+1）。
    fn refresh_texture_cache(&mut self, list: &DrawList) {
        let same = self.cache.len() == list.textures.len()
            && self
                .cache
                .iter()
                .zip(list.textures.iter())
                .all(|(e, p)| &e.path == p);
        if same {
            return;
        }
        let hud = self
            .hud
            .as_mut()
            .expect("InGame 相位 hud 恒在（begin_play 契约）");
        let mut entries = Vec::with_capacity(list.textures.len());
        for path in &list.textures {
            let entry = (|| -> Option<HudTextureEntry> {
                let raw = hud.read_texture_bytes(path).ok()?;
                let surface = decode_blp_bytes(&raw, 0).ok()?;
                let payload = rgba8_payload(&surface.pixels, 0).ok()?;
                Some(HudTextureEntry {
                    path: path.clone(),
                    width: surface.width,
                    height: surface.height,
                    payload,
                })
            })();
            match entry {
                Some(e) => entries.push(e),
                None => {
                    self.events.push(HostEvent::TextureDegraded {
                        path: path.clone(),
                        reason: "读档/解码/载荷失败".into(),
                    });
                    entries.push(HudTextureEntry {
                        path: path.clone(),
                        width: 1,
                        height: 1,
                        payload: vec![0, 0, 0, 0],
                    });
                }
            }
        }
        self.cache = entries;
        self.epoch += 1;
        self.rebuilds += 1;
    }

    // ── 输入/命令面 ─────────────────────────

    /// 会话命令直提（InGame 相位；Menu=None）。退出完成时置 `session_exited`
    /// 并留 `ExitCompleted` 事件。
    pub fn submit(&mut self, cmd: SessionCommand) -> Option<CommandResult> {
        if self.phase != HostPhase::InGame {
            return None;
        }
        let session = self
            .session
            .as_mut()
            .expect("InGame 相位 session 恒在（begin_play 契约）");
        let result = session.submit(cmd);
        if let CommandResult::Exited(phases) = &result {
            self.session_exited = true;
            self.events.push(HostEvent::ExitCompleted {
                phases: phases.clone(),
            });
        }
        Some(result)
    }

    /// 输入事件经泵进会话（E-0094④/E-0213 面②；InGame 相位专用——菜单键
    /// 属菜单域（glue::evtrt），宿主不代持）。返回该事件的命令记录。
    pub fn feed_input(&mut self, ev: InputEvent) -> Option<CommandRecord> {
        if self.phase != HostPhase::InGame {
            return None;
        }
        let session = self
            .session
            .as_mut()
            .expect("InGame 相位 session 恒在（begin_play 契约）");
        Some(self.input.feed(session, ev))
    }

    /// 输入泵记录（审计面）。
    pub fn input_records(&self) -> &[CommandRecord] {
        self.input.records()
    }

    // ── 世界接缝（预留面：不实现世界模拟） ─────────────────────────

    /// 接入世界运行时（后到覆盖=先前实例整体释放，结构级换装）。任意相位
    /// 可接入；tick 仅 InGame 执行；随 `resume_menu` 整体释放。
    pub fn attach_world(&mut self, runtime: Box<dyn WorldRuntime>) {
        self.world = Some(runtime);
    }

    /// 接入 tick 消费方（后到覆盖同上；随 `resume_menu` 整体释放）。
    pub fn attach_tick_consumer(&mut self, consumer: Box<dyn TickConsumer>) {
        self.tick_consumer = Some(consumer);
    }
}
