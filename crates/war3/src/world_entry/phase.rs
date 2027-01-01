//! 相位迁移族：对象库安装/暂停旗标/输入总线与状态链相位迁移（世界启动、入活、网络事件与站体；`impl WorldEntryChain` 分文件承载）。

use super::drive::SessionHostBridge;
use super::*;

impl WorldEntryChain {
    /// 运动链装配期挂接的对账站（见模块头「运动链装配期挂接接缝」）：车道
    /// 活性单位集 ⇄ 运动链⇄单位行走链（[`crate::world_runtime::motion_wire::reconcile`]
    /// 单一源，幂等）；地图域矩形随同供给（会话地形→
    /// [`terrain_rect_input`]，不新增阶段）。车道未装=单位侧零效果（矩形仍
    /// 供给）。调用站三处＝[`Self::script_run_named`] 尾／帧内脚本 tick 钩／
    /// [`Self::frame`] 帧首。
    pub(super) fn wire_motion_units(&mut self) {
        let Self {
            session,
            script,
            unit_commands,
            motion_wire,
            unit_walk,
            ..
        } = self;
        let terrain = terrain_rect_input(session.terrain());
        if let Some(lane) = script.as_mut() {
            crate::world_runtime::motion_wire::reconcile(
                unit_commands,
                motion_wire,
                &mut lane.domain.core,
                terrain,
                &mut unit_walk.borrow_mut(),
            );
        } else {
            crate::world_runtime::motion_wire::supply_map_domain(unit_commands, terrain);
        }
    }

    /// 对象库供给站：从对象库装配单位速度表及 E-0250 C32 的通行掩码、碰撞半径
    /// （`umvs` 标准值＋会话对象档 `.w3u` 覆盖，E-0229／E-0250 事实C）并对
    /// 账一次（回填已挂接单位）。同时更新非英雄创建的 HP 和结构影类型字段。
    /// [`Self::assemble_prelude`] 在
    /// 同一站供给。对象库未供给时挂接照常，只是速度＝0、订单接收门关（审计
    /// `speed_unresolved` 可见）。幂等重装。
    pub fn install_unit_object_db(&mut self, db: &UnitObjDb) {
        let map = self.session.object_data().loaded(".w3u");
        let speeds = crate::world_runtime::motion_wire::UnitSpeedTable::from_objdb(db, map);
        self.motion_wire.install_speeds(speeds);
        self.motion_wire.install_pathing_fields(db, map);
        self.motion_wire.install_attack_ranges(db, map);
        self.structure_shadow_types =
            std::sync::Arc::new(crate::objdb::StructureShadowTypes::from_objdb(db, map));
        self.unit_spawn_hp = std::sync::Arc::new(crate::objdb::project_unit_field(
            db,
            map,
            "UnitBalance",
            u32::from_le_bytes(*b"uhpm"),
            |value| match value {
                crate::objdb::FieldValue::Int(hp) => Some(*hp),
                _ => None,
            },
        ));
        if let Some(lane) = self.script.as_mut() {
            lane.domain.core.unit_spawn_hp = self.unit_spawn_hp.clone();
            lane.domain.core.structure_shadow_types = self.structure_shadow_types.clone();
        }
        self.wire_motion_units();
    }

    /// E-0264/E-0340 effective `isbldg` flag and `buildingShadow` name for a type.
    pub fn structure_shadow_type_fields(&self, id: &[u8; 4]) -> (bool, Option<&[u8]>) {
        self.structure_shadow_types.fields(id)
    }

    /// E-0264: supply the map's shadow grid and effective buildingShadow masks
    /// before the script lane runs the initial unit creation.
    #[cfg(feature = "render")]
    pub fn install_structure_shadows(
        &mut self,
        pixels: &crate::render::terrain_fog_mask::MapShadowPixels,
        mut map: Option<&mut crate::mapload::MapArchive>,
        mut read: impl FnMut(&str) -> std::io::Result<Vec<u8>>,
    ) {
        use crate::render::terrain_fog_mask::WorldStructureShadows;
        use crate::render::world_scene::read_world_asset;

        self.structure_shadow_supply = terrain_rect_input(self.session.terrain())
            .and_then(|terrain| terrain.rect())
            .filter(|b| b.x_min < b.x_max && b.y_min < b.y_max)
            .map(|bounds| {
                WorldStructureShadows::load(
                    pixels,
                    bounds,
                    self.structure_shadow_types.building_shadow_names(),
                    &mut |path: &str| read_world_asset(map.as_deref_mut(), &mut read, path),
                )
            });
    }

    /// Map SHD samples with the script lane's E-0264 structure counts applied.
    #[cfg(feature = "render")]
    pub fn structure_shadow_pixels(
        &self,
    ) -> Option<&crate::render::terrain_fog_mask::MapShadowPixels> {
        let shadows = self.script.as_ref()?.domain.core.structure_shadows.as_ref()?;
        Some(&shadows.pixels)
    }

    /// 最近一次 `frame` 的逐子步执行报告（车道侧审计面——fires/dispatch/
    /// 动作帧栈执行明细；每帧整体替换。journal 侧=[`crate::tick_runtime::
    /// JournalOp::ScriptTick`] 摘要）。
    pub fn last_script_ticks(&self) -> &[TickExecReport] {
        &self.script_ticks
    }

    /// 暂停旗标层翻转 `FUN_6f30eb20`（`[env+0x22bc] = ([env+0x22bc]==0)`；
    /// 与状态机并行的另一层，E-0213 面二/E-0231 勘正③——只阻断预算累加，
    /// turn 消耗与 GAME_STATE 不受此旗标影响）。
    ///
    /// **持久源单一**：翻转按 `world.clock`（帧间持久副本）计算——`ticks`
    /// 侧 clock 是 `drive_tick` 帧内草稿，直写会被下帧入口对齐冲掉且草稿
    /// 滞后时极性错误；journal 落档+草稿对齐由 [`crate::tick_runtime::
    /// TickRuntime::apply_pause_flag`] 承载。
    pub fn flip_pause_flag(&mut self) {
        let before = self.world.clock.paused_22bc;
        let after = i32::from(before == 0);
        self.world.clock.paused_22bc = after;
        self.ticks.apply_pause_flag(before, after);
    }

    /// 暂停旗标读取（FUN_6f30e3c0 对应面；持久源读数）。
    pub fn pause_flag(&self) -> i32 {
        self.world.clock.paused_22bc
    }

    /// tick journal 清理（长跑压面；时钟域/记录/consumers 状态不动）。
    pub fn clear_tick_journal(&mut self) {
        self.ticks.clear_journal();
    }

    pub fn input_bus(&self) -> &InputCommandBus {
        &self.input
    }

    pub fn input_bus_mut(&mut self) -> &mut InputCommandBus {
        &mut self.input
    }

    /// HUD 消费面（既有 [`GameSession::hud_snapshot`] 只读透传——HUD/预览侧
    /// 不必持有会话本体）。
    pub fn hud_snapshot(&self) -> HudSnapshot {
        self.session.hud_snapshot()
    }

    // ── 状态链投影 ───────────────────────────────────────────────────

    /// 入口链相位（两域派生只读；见模块头状态链图）。世界编排与走时门的先后
    /// 投影沿 world_runtime 口径（初始化优先排序，不声称序）。
    pub fn chain_phase(&self) -> ChainPhase {
        match self.session.phase() {
            Phase::Glue | Phase::Loading => ChainPhase::Loading,
            Phase::WaitWorld | Phase::Live => match self.world.phase() {
                WorldPhase::WaitWorld => ChainPhase::WaitWorld,
                WorldPhase::WorldInitialized => ChainPhase::WorldInitialized,
                WorldPhase::Playing => ChainPhase::Playing,
                WorldPhase::Paused => ChainPhase::Paused,
            },
            Phase::Ending | Phase::ScoreScreen | Phase::BackToGlue => ChainPhase::Exited,
        }
    }

    // ── 接缝①：装载 → 世界初始化 ────────────────────────────────────

    /// 世界启动编排（FUN_6f1c5bb0 十三段，经 `WorldRuntime::world_start`
    /// 单一源；成功=终门过+速率档施加到时钟域）。
    ///
    /// 前置（模型层，交接边证据=五问题①）：会话在对局相位（WaitWorld/Live）且
    /// 未退出。**不触碰 glue 相位机**——相位机侧的 Live 仍只经 live_state
    /// 观测门。
    ///
    /// 订阅边界（E-0342 增补 B1）：原版 `FUN_6f1c5bb0` 首段拆旧局
    /// `FUN_6f1c1cb0` 经 `FUN_6f1c1f20` 注销三键（注册只在 `0x4009007f`
    /// 一次性回调 `FUN_6f284b10/6f284c60`）；产品 `WorldStartHost::
    /// teardown_existing`（`FUN_6f1c1cb0` 钩）与 `0x4009007f` 通道均未承载，
    /// 本函数不改 handler 注册态——世界初始化成功不得当注册，注销须由宿主显式
    /// 生命周期事件供给。
    pub fn begin_world(
        &mut self,
        host: &mut dyn WorldStartHost,
        flag_0x80000: bool,
        hidden_ecx: u32,
        hidden_edx: u32,
    ) -> Result<(), EntryStartError> {
        if self.session.exit_state().is_some() {
            return Err(EntryStartError::SessionExited);
        }
        if !self.session.phase().is_in_game() {
            return Err(EntryStartError::NotInGame);
        }
        self.world
            .world_start(host, flag_0x80000, hidden_ecx, hidden_edx)
            .map_err(EntryStartError::Failed)
    }

    /// 会话 WaitWorld → **Live 观测门注入**（2026-11-16 P2 世界模拟刀面）。
    ///
    /// 契约单一源=[`crate::live_state::enter_live`]：来源纪律（本机/模型自观测
    /// 拒——E-0206 断点+E-0104 判据证伪）+三引擎判据门（objects_ready/
    /// +0x610/+0x2288）→ glue 相位机 `world_start`（转移单一源）。
    ///
    /// 与 [`WorldEntryChain::begin_world`] **正交**：本面不推进世界编排
    /// （WorldRuntime），世界态 Playing 也不推导 Live（边界 1 两域分立）。
    /// 返回记录含注入前后相位与世界相位快照——**审计面**，不是序声明
    /// （world_start 与到 Live 的先后序静态未闭）。
    pub fn enter_live(
        &mut self,
        obs: crate::live_state::LiveObservation,
    ) -> Result<LiveChainRecord, crate::live_state::LiveEntryError> {
        let session_phase_before = self.session.phase();
        let world_phase_at_entry = self.world.phase();
        let live = self.session.advance_to_live(obs)?;
        Ok(LiveChainRecord {
            live,
            observation: obs,
            session_phase_before,
            world_phase_at_entry,
        })
    }

    // ── 记录流开战链：WaitWorld → 世界启动 → Live（e0231n 消费） ──────

    /// 记录流在局 latch 读数（`[env+0x610]`；0=未 latch）。
    pub fn in_game_0610(&self) -> i32 {
        self.in_game_0610
    }

    /// 待消费世界启动请求数（0x1b GameStart 入队）。
    pub fn world_start_requests(&self) -> usize {
        self.world_start_requests.len()
    }

    /// 四字节诊断记录和 0x15 的 join 参数。完整 0x10 从载荷取值。
    pub fn set_chain_join(&mut self, join: ChainJoin) {
        self.chain_join = Some(join);
    }

    /// 状态 tag 读数（`[env+0x2288]`；来源未证——None=未观测）。
    pub fn set_state_tag_reading(&mut self, tag: Option<u32>) {
        self.state_tag_reading = tag;
    }

    /// 记录流站路由审计（帧尾逐事件；保序累计）。
    pub fn chain_routes(&self) -> &[ChainRoute] {
        &self.chain_routes
    }

    /// **记录流世界启动**（0x1b GameStart 真输入链的产品面）：先走
    /// [`WorldEntryChain::begin_world`]（FUN_6f1c5bb0 十三段），再求链级
    /// Live 门（[`crate::live_state::enter_live_from_chain`]：世界初始化成功
    /// ∧ UI 已建 ∧ `[env+0x610]==1` ∧ tag 若已观测须活）→ glue 相位机 Live。
    ///
    /// 世界启动与 Live 正交：latch 未置时世界照常启动、Live 门结构化拒
    /// （引擎侧世界启动不要求 +0x610——walkers 段 B 只写该字段）。
    pub fn start_world_from_chain(
        &mut self,
        host: &mut dyn WorldStartHost,
        t_ms: u32,
        flag_0x80000: bool,
        hidden_ecx: u32,
        hidden_edx: u32,
    ) -> Result<ChainLiveChainRecord, ChainStartError> {
        self.begin_world(host, flag_0x80000, hidden_ecx, hidden_edx)
            .map_err(ChainStartError::Entry)?;
        let session_phase_before = self.session.phase();
        let world_phase_at_entry = self.world.phase();
        let obs = crate::live_state::ChainObservation {
            t_ms,
            world_initialized: self.world.world_started(),
            ui_built: self.session.lifecycle().ui_built(),
            in_game_0610: self.in_game_0610,
            state_tag: self.state_tag_reading,
        };
        let live = self
            .session
            .advance_to_live_from_chain(obs)
            .map_err(ChainStartError::Live)?;
        Ok(ChainLiveChainRecord {
            live,
            observation: obs,
            session_phase_before,
            world_phase_at_entry,
            world_initialized: obs.world_initialized,
        })
    }

    /// 消费一条世界启动请求（两段式第二段；None=无请求）。
    pub fn service_world_start_request(
        &mut self,
        host: &mut dyn WorldStartHost,
        flag_0x80000: bool,
        hidden_ecx: u32,
        hidden_edx: u32,
    ) -> Option<Result<ChainLiveChainRecord, ChainStartError>> {
        if self.world_start_requests.is_empty() {
            return None;
        }
        let t_ms = self.world_start_requests.remove(0);
        Some(self.start_world_from_chain(host, t_ms, flag_0x80000, hidden_ecx, hidden_edx))
    }

    // ── 接缝②：世界初始化 → 走时门开（F3 站显式事件输入） ─────────────

    /// 加入站 FUN_6f3107d0/6f310870（→JOINED；双形=`full`）。
    pub fn net_join(
        &mut self,
        host: &mut dyn WorldTickHost,
        slot: usize,
        event_kind: i32,
        full: bool,
        descriptor: &[u32; DESCRIPTOR_DWORDS],
        net_a: u8,
        net_b: u32,
    ) -> Result<bool, SlotAccessError> {
        let mut bridge = SessionHostBridge { host };
        self.world.session.join(
            &mut bridge,
            slot,
            event_kind,
            full,
            descriptor,
            net_a,
            net_b,
        )
    }

    /// 状态 3 站 FUN_6f310990（→状态 3，名表无专名）。
    pub fn net_event_state3(
        &mut self,
        host: &mut dyn WorldTickHost,
        slot: usize,
        event_kind: i32,
    ) -> Result<bool, SlotAccessError> {
        let mut bridge = SessionHostBridge { host };
        self.world
            .session
            .on_event_state3(&mut bridge, slot, event_kind)
    }

    /// **开跑站** FUN_6f310900（回调 kind==1 直置 PLAYING=走时门打开；合法链
    /// NONE→JOINED→3→PLAYING，转移表单一源=netsession）。
    pub fn net_event_playing(
        &mut self,
        host: &mut dyn WorldTickHost,
        slot: usize,
        event_kind: i32,
    ) -> Result<bool, SlotAccessError> {
        let mut bridge = SessionHostBridge { host };
        self.world
            .session
            .on_event_playing(&mut bridge, slot, event_kind)
    }

    /// 暂停站 FUN_6f30d880（→PAUSING；PAUSED 在时钟泵 turn 边界推进）。
    pub fn pause_station(
        &mut self,
        host: &mut dyn WorldTickHost,
        slot: usize,
        who: u8,
        count: bool,
    ) -> Result<bool, SlotAccessError> {
        let mut bridge = SessionHostBridge { host };
        self.world
            .session
            .pause_request(&mut bridge, slot, who, count)
    }

    /// 恢复站 FUN_6f30d910（存档预算非零挡恢复）。
    pub fn unpause_station(
        &mut self,
        host: &mut dyn WorldTickHost,
        slot: usize,
    ) -> Result<bool, SlotAccessError> {
        let mut bridge = SessionHostBridge { host };
        self.world.session.unpause(&mut bridge, slot)
    }
}
