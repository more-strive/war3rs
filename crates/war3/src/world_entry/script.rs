//! 脚本通道族：构造、访问器、tick handler 登记/注销与脚本车道的安装/引导/运行（`impl WorldEntryChain` 分文件承载）。

use super::*;

impl WorldEntryChain {
    /// 在运行主脚本前，用地图为本地玩家显式分配的起点设置相机平面目标。
    /// 未安装脚本、未分配起点或缺少有效坐标时保留当前目标。
    pub fn initialize_camera_from_player_start(&mut self) -> bool {
        let Some(lane) = self.script.as_mut() else {
            return false;
        };
        let map = lane.domain.core.map_host();
        let Some(player) = map.players_state.get(&self.script_local_player_slot) else {
            return false;
        };
        if !player.start_location_assigned {
            return false;
        }
        let Some(start) = map.start_locations.get(&player.start_location) else {
            return false;
        };
        let (x, y) = (start.x, start.y);
        if !start.defined || !x.is_finite() || !y.is_finite() {
            return false;
        }
        let target = &mut lane.domain.core.camera_fog_mut().camera.target_pos;
        target[0] = x;
        target[1] = y;
        true
    }

    /// Map player index. The local NetSession slot is a separate input.
    pub fn script_local_player_slot(&self) -> i32 {
        self.script_local_player_slot
    }

    /// Bind the map player index before installing the script lane.
    pub fn set_script_local_player_slot(&mut self, slot: i32) {
        self.script_local_player_slot = slot;
        if let Some(lane) = self.script.as_mut() {
            lane.domain.core.map_host_mut().local_slot = Some(slot);
        }
    }

    /// 采纳一个已装载会话（`LoadSession` 产物；`slots`/`local_slot_0610` 语义=
    /// [`WorldRuntime::new`]——玩家表长未证=调用方给定，slot 0=env 同体记录）。
    ///
    /// 构造时施加 **CNetData ctor 速度初值 1/1**（事实I①：FUN_6f3011e0 位点
    /// 0x6f301482/8c；callers=boot 段网络会话初始化 FUN_6f30fb20——env 构造
    /// 先于一切走时）。[`crate::worldclock::WorldClock`] 默认=CRT 零初值，本处
    /// 按 ctor 位形校正；如需非 1/1 档位，用 [`WorldEntryChain::world_mut`]
    /// 显式改写（setter 面=事实I② clamp(1..8)/(1..2)）。
    pub fn new(session: GameSession, slots: NonZeroUsize, local_slot_0610: i32) -> Self {
        let mut world = WorldRuntime::new(slots, local_slot_0610);
        world.clock.speed_num_22b4 = 1;
        world.clock.speed_den_22b8 = 1;
        // 命令泵默认门读数=正常对局带（[env+0x2a8]==0——封锁位非零才拦
        // {0x01,0x02,0x06}；装载/封锁期由调用方显式改写）。
        let mut pump = CommandPump::new(crate::netcmd::PumpMode::Gated);
        pump.set_gate_env(GateEnv {
            idle: true,
            ..GateEnv::default()
        });
        // 观察者成员订阅（刀9 解禁：泵 fire→观察者对=FUN_6f30ada0 产品面
        // 同步收集；站体施加=帧尾路由）。成员位形未证（沿留 1）——产品面选
        // MemberB（this+0x10）注记；handled 位恒不拦截。
        let observer_pending = std::rc::Rc::new(std::cell::RefCell::new(
            crate::cmd_observer::PauseFamilyPending::default(),
        ));
        pump.observers_mut().subscribe(
            crate::netcmd::ObserverSlot::MemberB,
            Box::new(crate::netcmd::SharedObserver(std::rc::Rc::clone(
                &observer_pending,
            ))),
        );
        // 单位命令消费带（MemberA=观察者对 +4 成员位；FUN_6f30ada0 两成员
        // 恒皆调——与 MemberB 站族并存；成员位形=E-0284 增补二 G6 销案：
        // +4/+0x10 内嵌 CObserver vt+0x10 虚调〔E-0231 增补af 互证〕）。
        let unit_order_band = std::rc::Rc::new(std::cell::RefCell::new(
            crate::world_runtime::motion_chain::UnitOrderBandPending::default(),
        ));
        pump.observers_mut().subscribe(
            crate::netcmd::ObserverSlot::MemberA,
            Box::new(crate::netcmd::SharedObserver(std::rc::Rc::clone(
                &unit_order_band,
            ))),
        );
        // 单位行走运行时（增补六 C18）；位置读穿源与其共享同一实例（C20）。
        let unit_walk = std::rc::Rc::new(std::cell::RefCell::new(
            crate::world_runtime::motion_walk::UnitWalkRuntime::new(),
        ));
        let unit_walk_source: std::rc::Rc<
            dyn crate::script_runtime::tick_exec::UnitPositionSource,
        > = std::rc::Rc::new(crate::world_runtime::motion_walk::WalkPositionSource(
            std::rc::Rc::clone(&unit_walk),
        ));
        WorldEntryChain {
            unit_commands: crate::world_runtime::motion_chain::UnitCommandRuntime::new(),
            unit_order_band,
            motion_wire: crate::world_runtime::motion_wire::MotionWireState::default(),
            unit_walk,
            unit_walk_source,
            session,
            world,
            ticks: TickRuntime::new(),
            input: InputCommandBus::new(),
            chain: CommandRecordChain::new(),
            pump,
            sender_map: BTreeMap::new(),
            last_drive: None,
            chain_pump_errors: 0,
            observer_pending,
            prelude: None,
            selection: crate::world_state::SelectionModel::default(),
            script_local_player_slot: local_slot_0610,
            script: None,
            txt_tables: None,
            unit_obj_db: None,
            unit_spawn_hp: Default::default(),
            structure_shadow_types: Default::default(),
            #[cfg(feature = "render")]
            structure_shadow_supply: None,
            ability_db: None,
            ability_profile: None,
            ai_script_source: None,
            unit_init_table_supply: None,
            unit_stock_defaults_supply: BTreeMap::new(),
            hero_setup_table_supply: None,
            slot_record_band_supply: None,
            script_ticks: Vec::new(),
            chain_routes: Vec::new(),
            in_game_0610: 0,
            world_start_requests: Vec::new(),
            chain_join: None,
            state_tag_reading: None,
            frame_walk: FrameWalkState::default(),
            scene_sync: SceneBatchSyncState::default(),
            hover: WorldFrameHoverState::default(),
            frame_tail: FrameTailMouseState::default(),
        }
    }

    // ── 部件访问面（显式输入与审计单一出口） ──────────────────────────

    pub fn session(&self) -> &GameSession {
        &self.session
    }

    pub fn session_mut(&mut self) -> &mut GameSession {
        &mut self.session
    }

    pub fn world(&self) -> &WorldRuntime {
        &self.world
    }

    pub fn world_mut(&mut self) -> &mut WorldRuntime {
        &mut self.world
    }

    pub fn ticks(&self) -> &TickRuntime {
        &self.ticks
    }

    // ── 消费者生命周期/暂停旗标层（链级收口面，刀8；持久源单一，见模块头
    //    边界 7——帧内草稿不外露可变访问） ──────────────────────────────

    /// 三键 handler 注册站 `FUN_6f3551a0`（ECX!=0 支：三连 FUN_6f30ed20；
    /// 键 0x40090092/93/94 ↔ handler 0x6f34d430/6f34d440/6f34d3d0）。
    ///
    /// 原版事件与调用点（E-0342 增补 B1 asm 极性定谳）：
    /// - 注册（ECX=1）仅 `FUN_6f284b10`/`FUN_6f284c60`——`0x4009007f`
    ///   一次性通道 handler（本地 GameReady / 暂停·ESC 恢复 UI 站），在自注销
    ///   `0x4009007f`、`[edi+0x10]==0` 事件门与 `FUN_6f2ee6b0(1)` 会话复位
    ///   之后执行；
    /// - 注销（ECX=0）在 `FUN_6f1c1f20`（会话生命周期编排，由开战提交
    ///   `FUN_6f1c2330` 与拆除 `FUN_6f1c1cb0` 调用）与 `FUN_6f1c2a10`
    ///   （终止提交）。
    ///
    /// 产品边界：`0x4009007f` 一次性通道未承载（记录流 0x1c 直落
    /// `on_event_playing`，非该回调站），开战/终止提交亦未映射为链级事件——
    /// **不得把 0x1c 到达、任一帧开始、暂停命令或世界初始化成功当注册**。
    /// 故本面保持显式动作；重复调用保留每次三连注册及 journal 落档语义
    /// （不去重）。注册后三事件进各自下游（事实G）：GameTick→定时器管理器域
    /// tap、Idle/AsyncIdle→CGameUI 闲置累加器域；未注册=事件仍入记录链
    /// （EventDispatched 照发）但零 handler 链边。
    pub fn register_tick_handlers(&mut self) {
        self.ticks.register_tick_handlers();
    }

    /// 三键 handler 注销站（同站 ECX==0 支：FUN_6f30f9a0×3）。
    /// 原版调用点=`FUN_6f1c1f20`（开战提交 `FUN_6f1c2330` 内／拆除
    /// `FUN_6f1c1cb0`）与 `FUN_6f1c2a10`（终止提交）；产品未映射两提交站，
    /// 保持显式调用与重复调用逐次落档语义。
    pub fn unregister_tick_handlers(&mut self) {
        self.ticks.unregister_tick_handlers();
    }

    /// JASS 会话挂点登记（FUN_6f7e3200 双回调，E-0231 事实A 第 11 段；
    /// 重复登记=后到覆盖。执行面=Pending 不承载钩）。
    pub fn set_script_hook(&mut self, hook: crate::tick_runtime::ScriptHook) {
        self.ticks.set_script_hook(hook);
    }

    // ── 脚本执行车道（tick_exec 接线泵刀；见模块头「脚本执行车道接缝」） ──

    /// 安装脚本执行车道：编译产物所有权件入链（装载遍校验=symref 侧表解析，
    /// 失败面结构化透出）+ 新建执行域（native 桥+四域状态+VM 会话域）。
    /// 重复安装=后到覆盖（**执行域状态重置**——已注册触发器/timer/全局表/
    /// AI VM 与驱动注记不迁移，set_script_hook 先例；已通过
    /// [`Self::set_ai_script_source`] 登记的链级 AI 供给面会自动绑定到新执行
    /// 域，避免重装后静默回退为 `ScriptSourceUnavailable`）。安装后 `frame` 的
    /// GameTick 子步走真实执行链（单一定时器管理器域——tick_runtime 形状域不
    /// 双步）。
    pub fn install_script_lane(
        &mut self,
        words: Vec<u32>,
        symbol_names: Vec<String>,
    ) -> Result<(), StreamLoadError> {
        let loaded = load_stream(&words, &|k| symbol_names.get(k as usize).cloned())?;
        let mut domain = TickExecDomain::new();
        if let Some(fog_map) = terrain_rect_input(self.session.terrain())
            .and_then(crate::world_runtime::camera_fog::FogOfWarGrid::from_terrain)
        {
            domain.core.camera_fog_mut().fog_map = fog_map;
        }
        domain.core.unit_name_profile = self.unit_obj_db.clone().zip(self.txt_tables.clone());
        domain.core.unit_spawn_hp = self.unit_spawn_hp.clone();
        domain.core.structure_shadow_types = self.structure_shadow_types.clone();
        #[cfg(feature = "render")]
        {
            domain.core.structure_shadows = self.structure_shadow_supply.clone();
        }
        domain.core.map_host_mut().local_slot = Some(self.script_local_player_slot);
        // 位置读穿源装配（增补六 C20）：执行域的位置读侧经行走链 provider 现位
        // 作答——与 `unit_walk` 共享同一实例，不存副本。
        domain
            .core
            .set_unit_position_source(Some(std::rc::Rc::clone(&self.unit_walk_source)));
        // AI 三文件编译单元供给面（E-0330 G12）：链级供给随车道装入/重装自动绑定。
        if let Some(source) = &self.ai_script_source {
            domain
                .ai_drive
                .set_source(Box::new(SharedAiScriptSource(std::sync::Arc::clone(
                    source,
                ))));
        }
        // 真实 SLK `init 块` 类型表供给面（E-0336 增补（UANIM-EV6）面⑤ C-EV6-5；沿留⑤
        // 接线，2026-12-09 UNIT-ATTR-AEGM-W）：链级供给随车道装入/重装自动绑定
        // （`ai_script_source` 同形——生产站序 assemble_prelude 先于 install_script_lane）。
        if let Some(table) = &self.unit_init_table_supply {
            domain.core.install_unit_init_table(table.clone());
        }
        // 单位售卖库存默认值供给面（`UnitBalance.slk` → `SellItem_PostSale`
        // 读 `vt+0x330/0x334` 默认）；链级供给随车道装入/重装自动绑定。
        for (&unit_id, &value) in &self.unit_stock_defaults_supply {
            domain.core.set_unit_stock_default(unit_id, value);
        }
        // 英雄初始状态对象数据表供给面（E-0308 Q1/Q5；链级供给随车道装入/
        // 重装自动绑定，`unit_stock_defaults_supply` 同形）。
        if let Some(table) = &self.hero_setup_table_supply {
            domain.core.install_hero_setup_table(table.clone());
        }
        // 槽记录带供给面（E-0342 6f282510：9B 槽记录→槽状态/属性产品域；
        // 链级供给随车道装入/重装自动重放，`hero_setup_table_supply` 同形）。
        // 未供给＝槽状态保持显式输入缺省 EMPTY（不模拟）。
        if let Some(band) = &self.slot_record_band_supply {
            domain.core.apply_slot_record_band(band);
        }
        // 世界活跃门（E-0330 增补二 §3.3）：本车道执行域在世界建成后才推进，
        // `[0x6fbe4238]∧[+0x3e0]!=0` 恒真——线程定时事件可投递。
        domain.set_ai_world_active(true);
        if self.selection.is_from_script() {
            self.selection.clear();
        }
        self.script = Some(ScriptLane {
            words,
            loaded,
            symbol_names,
            domain,
            applied_selection: None,
        });
        self.script_ticks.clear();
        Ok(())
    }

    /// 安装 AI 三文件编译单元供给面（E-0330 G12）。
    ///
    /// - 车道尚未安装：保存于链级，待后续 [`Self::install_script_lane`] 自动装入；
    /// - 车道已在场：保存于链级并立即装入当前执行域 `ai_drive`（沿
    ///   `AiThreadDrive::set_source` 语义，迟装不丢在册启动请求）；
    /// - 后续重装车道时沿用当前链级供给面，旧域 AI VM/注记则随车道重置清空。
    pub fn set_ai_script_source(&mut self, source: Box<dyn AiScriptUnitSource + Send + Sync>) {
        let shared: std::sync::Arc<dyn AiScriptUnitSource + Send + Sync> =
            std::sync::Arc::from(source);
        if let Some(lane) = self.script.as_mut() {
            lane.domain
                .ai_drive
                .set_source(Box::new(SharedAiScriptSource(std::sync::Arc::clone(
                    &shared,
                ))));
        }
        self.ai_script_source = Some(shared);
    }

    /// 链级 AI 三文件编译单元供给面是否已安装。
    pub fn ai_script_source_installed(&self) -> bool {
        self.ai_script_source.is_some()
    }

    /// 车道是否已安装。
    pub fn script_lane_installed(&self) -> bool {
        self.script.is_some()
    }

    /// 执行域可变访问（车道未安装=None）。显式输入面（先例=`world_mut`/
    /// `session_mut`）：eval kind 双字段（E-0211 P③——kind↔ctor 映射未闭=
    /// 显式输入）、触发器/timer 对象域对账等宿主侧操作单一出口。
    pub fn script_exec_mut(&mut self) -> Option<&mut TickExecDomain> {
        self.script.as_mut().map(|lane| &mut lane.domain)
    }

    /// 世界启动阶段把地图通行数据供给脚本车道（E-0298 事实⑥、E-0314 T2）。
    pub fn install_map_pathing(&mut self, wpm: &crate::mapload::WpmGrid) -> bool {
        let Some(terrain) = terrain_rect_input(self.session.terrain()) else {
            return false;
        };
        self.script_exec_mut().is_some_and(|lane| {
            lane.core
                .terrain_widget_mut()
                .install_map_pathing(terrain, wpm)
        })
    }

    /// 编译产物 symref 侧表（串 id→文本解析用，车道未安装=None）。
    pub fn script_symbols(&self) -> Option<&[String]> {
        self.script
            .as_ref()
            .map(|lane| lane.symbol_names.as_slice())
    }

    /// 英雄常量供给安装（世界启动挂载站——E-0337 MENU-E0337-EV2 ② 挂载链
    /// 产品承载；时序与 DomainTables 保留语义见
    /// [`crate::script_runtime::tick_exec::TickExecCore::install_hero_misc`]）。
    /// 车道未安装=`None`（结构化拒，不静默丢弃——产品调用方=世界启动站，
    /// 装载核期失败已先行拦截，此为防御面）。返回与常量同份输入构建的 XP 表。
    pub fn install_hero_misc_constants(
        &mut self,
        constants: crate::world_runtime::hero::xp::MiscGameHeroConstants,
    ) -> Option<crate::world_runtime::hero::xp::HeroXpTables> {
        self.script
            .as_mut()
            .map(|lane| lane.domain.core.install_hero_misc(constants))
    }

    /// E-0240 班 J：在世界启动挂载站供给对局常量。
    pub fn install_gameplay_misc(&mut self, base: &str, map: Option<&str>) {
        if let Some(lane) = self.script.as_mut() {
            lane.domain.core.gameplay_misc =
                Some(crate::world_runtime::receive_damage::GameplayMisc::parse(base, map));
        }
    }

    /// 读取已挂载的对局常量。车道或配置缺席时返回 None。
    pub fn gameplay_constant(&self, key: &str, index: u32) -> Option<f32> {
        let misc = self.script.as_ref()?.domain.core.gameplay_misc.as_ref()?;
        Some(crate::world_runtime::receive_damage::gameplay_constant(misc, key, index))
    }

    /// **config 引导**（引擎形：run_init=true——〈init〉链先行各
    /// [`BOOT_OP_LIMIT`]，E-0211 J3 FUN_6f1e99f0 建 Instance+跑 config 于装载
    /// 核期）。车道未安装=None。引擎在装载核/世界启动编排内自跑——本面=
    /// 显式宿主动作（自动序接线沿留，计划未决⑤）。
    pub fn script_boot_config(&mut self) -> Option<RunOutcome> {
        self.script_run_named(CONFIG_FUNC_NAME, true)
    }

    /// **main 运行**（世界启动期 FUN_6f1ef710，E-0211 J3；run_init=false——
    /// 不重跑 init 链）。车道未安装=None。
    pub fn script_run_main(&mut self) -> Option<RunOutcome> {
        self.script_run_named(MAIN_FUNC_NAME, false)
    }

    /// 按名运行（宿主推进面——arming 函数等；与泵共用执行域会话域〔全局
    /// 表/串堆/native 桥〕，跨泵持久）。车道未安装=None。
    pub fn script_run_named(&mut self, name: &str, run_init: bool) -> Option<RunOutcome> {
        let lane = self.script.as_mut()?;
        let ScriptLane {
            words,
            loaded,
            symbol_names,
            domain,
            ..
        } = lane;
        let program = CompiledProgram {
            words,
            loaded,
            symbol_names,
        };
        let outcome = domain.run_named_full(&program, name, run_init, BOOT_OP_LIMIT);
        lane.sync_selection(&mut self.selection);
        // 落世界对账（脚本单位进世界单位集的同一站→运动链；装配期挂接接缝）。
        self.wire_motion_units();
        Some(outcome)
    }
}
