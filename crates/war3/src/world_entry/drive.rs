//! GameTick 推进：一次世界帧与四路排空（`impl WorldEntryChain` 分文件承载），以及帧内信用供给桥与站桥。

use super::*;
use crate::script_runtime::tick_exec::{
    SlotRecordBand, PLAYER_SLOT_STATE_PLAYING, PLAYER_STATE_OBSERVER,
};

impl WorldEntryChain {
    // ── 接缝③：GameTick 推进 ────────────────────────────────────────

    /// 一次世界帧（显式时间戳；经 `WorldRuntime::drive_tick` 别名桥单一源推进
    /// 时钟泵——GameTick 5ms 子步/IdleTick/turn 尾状态回落/下游消费者/journal
    /// 落档）。**命令缓冲补给钩直供槽 0 信用**（刀6 接线）：泵补给步由本链
    /// 持有的 [`CommandRecordChain`] 步进作答（事实H 闭环），其余 host 钩透传。
    ///
    /// 拒绝面：退出链完成（世界随会话终结）/未入对局/速度分母零（未决⑨守卫）。
    /// 退出拒绝=runtime_host 宿主级镜像先例（结构级簿记，非引擎时序断言）。
    pub fn frame(
        &mut self,
        host: &mut dyn WorldTickHost,
        ts_ms: i32,
    ) -> Result<DriveReport, FrameBlocked> {
        if self.session.exit_state().is_some()
            || matches!(
                self.session.phase(),
                Phase::Ending | Phase::ScoreScreen | Phase::BackToGlue
            )
        {
            return Err(FrameBlocked::SessionExited);
        }
        if !self.session.phase().is_in_game() {
            return Err(FrameBlocked::NotInGame);
        }
        let Self {
            world,
            ticks,
            chain,
            pump,
            sender_map,
            last_drive,
            chain_pump_errors,
            observer_pending,
            script,
            slot_record_band_supply,
            script_ticks,
            chain_routes,
            in_game_0610,
            world_start_requests,
            chain_join,
            state_tag_reading,
            frame_walk,
            scene_sync,
            frame_tail,
            session,
            unit_commands,
            unit_order_band,
            motion_wire,
            unit_walk,
            selection,
            ..
        } = self;
        let local_slot = world.session.local_slot_0610.clamp(0, u8::MAX as i32) as u8;
        // 地图域矩形（会话地形→地形点表首/末记录角坐标；增补五 C11）：帧首对账
        // 与帧内脚本 tick 钩后的对账共用同一份输入。
        let terrain = terrain_rect_input(session.terrain());
        // 存档预算帧头同步（FUN_6f310c80 预算支输入=[slot+0x2e0]；持久源=
        // SessionRecord 单域，产品站约定 slot 0——drain_save_arm 同约定；
        // 引擎位形=[env+0x610] 槽位记录=chain.rs 预算支注记）。草稿每帧
        // 整体重同步，防跨帧漂移。
        chain.sync_save_budget(world.session.records[0].save_budget_02e0);
        // 分发门读数帧头快照（[env+slot*0x304+0x278]；站写在帧尾，帧内读数
        // 恒定——引擎同步序的产品面一帧偏移注记）。
        let slot_states: Vec<u32> = world
            .session
            .records
            .iter()
            .map(|r| r.state_0278.max(0) as u32)
            .collect();
        // 落世界对账（帧首兜底：宿主在帧间经显式推进面造/删单位；帧内脚本
        // tick 钩后另有同一对账——装配期挂接接缝；地图域矩形随同供给；增补六
        // C18 行走链并行挂接／C22 钳制后写回）。
        if let Some(lane) = script.as_mut() {
            lane.sync_selection(selection);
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
        let mut bridge = ChainHostBridge {
            host,
            chain,
            pump,
            unit_commands,
            unit_order_band,
            motion_wire,
            unit_walk,
            selection,
            sender_map: sender_map.clone(),
            local_slot,
            pump_errors: chain_pump_errors,
            lane: script.as_mut(),
            slot_record_band: slot_record_band_supply.as_ref(),
            script_ticks: Vec::new(),
            slot_states,
            state_tag: *state_tag_reading,
            terrain,
        };
        // 帧前事件走查（FUN_6f30ade0(env,0)；走时门早退前的站事件分发——
        // 0x10/0x15/0x1b/0x1c 不依赖门，0x1e/0x1f 仍归门内信用环）。
        bridge.walk_event_records();
        let report = world
            .drive_tick(ticks, &mut bridge, ts_ms)
            .map_err(|e| match e {
                crate::world_runtime::AdvanceBlocked::SpeedDenominatorZero => {
                    FrameBlocked::SpeedDenominatorZero
                }
            })?;
        // 车道侧逐子步执行报告（本帧整体替换；journal 摘要已随泵落档）。
        let script_ticks_taken = std::mem::take(&mut bridge.script_ticks);
        let pump_errors_snapshot = *bridge.pump_errors;
        drop(bridge);
        *script_ticks = script_ticks_taken;
        *chain_pump_errors = pump_errors_snapshot;
        // ── 帧宿主走查派发（E-0313 增补（FXENV-EV6）§A＝走查容器 FUN_6f099210
        // 槽 9 消费，2026-12-07 FHDRV-W 重锚）：帧宿主 FUN_6f368480 的调用语境＝
        // 本走查体对根实例（CGameUI）**槽 11 自派发**（站 0x6f099446＝`mov ecx,edi;
        // ff 52 2c`，三实参 (*param_1,param_1[1],param_1+6)）＝**非独立入口**
        // （EV5 §A 可达性三通道负结论）。走查链＝门序（入口 `&3==0∨&0x20==0`／
        // 主门 `&4∧&8`／派发复门 `&3==0`）→槽 11/12/13 自派发序（12=FUN_6f3681c0、
        // 13=FUN_6f0a2270，体未转录＝注册）→块 dt 递减→[this+0x1c] 子链槽 9 递归
        // →首走 latch（`|=0x20`＋槽 30 注册）——模型面与 journal 在 frame_walk.rs
        // （投影=frame_walk_journal）。上游根实例槽 9 派发站＝EV6 §D.1 **沿留不造**；
        // 根实例旗域=显式输入（frame_walk_state；缺省=约定投影 0x2C——使已证的
        // 每帧槽 11 派发发生，引擎旗域写方沿留不作引擎值主张）。
        //
        // 槽 11 臂（FUN_6f368480 产品承载；FXHOST-W 2026-12-07 接线体原样）：
        // 中段读 `[CGameUI+0x238]`（IdleTick 载荷累计——本帧泵步经 tick_runtime
        // dispatch_event→IdleUi.on_idle_tick 写入，E-0231 事实G FUN_6f361830）→
        // 光照槽读序（EV4 E ②③⑦，EV4-W 窄接线原样）→池₁ TextTag 推进（
        // FUN_6f26e900 调用站 0x6f3688ba E8 钉）→环境总推进（贴花链→闪电尾段
        // 0x6f770705，EV2 C/D 节）→帧尾清零（`mov [esi+0x238],0` @0x6f368a51
        // 字节钉＝无条件直写）。**清零随臂走**（EV5 §C「清零站 0x6f368a51 只在
        // 主支内」＝派发不发生帧不清零；走查门关/在场门关任一→臂不达、累加器
        // 保留）。无脚本车道＝产品无 fx_env 推进目标（引擎侧管理器独立存在——
        // 池₁ 内嵌 CGameState+0x2c8），清零照跑（臂内直写无车道分支）。
        // 缺证调用边（fx_env 消费注记三 U-FH-1..3）：FUN_6f770670 实参同源未逐句
        // byte-pin（按同值承载＝清零在两推进后，若实参确为 +0x238 严格等价）；
        // 帧宿主与泵的主循环相对序未证（产品取泵累计→帧宿主消费同帧序）。
        // +0x23c 帧头取出清零已接线（FHDRV-EV5 §A 写方链闭合＝C-EV5-1：dt23c
        // ＝施加体 p1／traversal_p1，在根派发站内随帧宿主体走——frame_walk.rs）；
        // 3 秒门域四槽已接线（FHDRV-EV6 §B＝C-EV6-1：帧头 [+0x390]→[+0x380] 双
        // 累加与 ⑱ 复位在 frame_walk.rs 根派发站内、⑥/⑧/⑩ 在臂体内——
        // frame_host_gate 模块）；显式时间槽 [0x6fbe3d70]（精灵显式时钟域）不
        // 接线＝沿留登记。
        if host.cgameui_present() {
            // 槽 11 三实参（p1 派生 dtime／p2 归一化分数／p3 矩形 B）随派发快照；
            // 产品臂体内不消费（帧宿主落账 `[+0x13c]/[+0x12c]` 在走查侧）。臂体
            // 中段读数（[+0x238]＝IdleTick 载荷累计）经第二参、门域四槽经第三参
            // 传入（⑥/⑧/⑩ 站在臂体内，FHDRV-EV6 §B）——读/清两站在根派发站内
            // 随体走（frame_walk.rs；中段读=引擎⑬站同值承载）。
            let mut arm = |_params: Slot11Params, idle_dt: f32, gate: &mut FrameHostGateState| {
                // 车道缺席＝产品无 fx_env 推进目标/无槽宿主：②③⑦ 槽读、⑧ 推进
                // 体、⑩ 批同步、⑬ 环境推进随车道；⑥（纯 wf 门域直写）与 ⑧ 门读
                // 无车道分支（⑱ 在 frame_walk.rs 臂体返回后）。
                let has_lane = script.is_some();
                let mut fx = script.as_mut().map(|lane| lane.domain.core.fx_env_mut());
                // ── 光照槽读序（E-0313 EV4 E ②③，2026-12-07 EV4-W 窄接线）──
                // ②槽 7 读（FUN_6f343150 @0x6f368785，刷新分派点本身）→ ③槽 8 读
                // （FUN_6f3431c0 @0x6f368797）；A 出参消费体（④FUN_6f1398e0 @0x6f3687a2
                // 与 ⑧⑬ FUN_6f770670 两站的 (&A,&B) 实参）未逐＝不接线（值读即分派，
                // 丢弃登记）。
                if let Some(fx) = fx.as_deref_mut() {
                    use crate::world_runtime::fx_env::daynight::{
                        LIGHT_SLOT_INDEX, LIGHT_SLOT_INDEX_SNAPSHOT_SRC,
                    };
                    let dn = &mut fx.daynight;
                    let _a = dn.read_host_slot(LIGHT_SLOT_INDEX_SNAPSHOT_SRC);
                    let _b = dn.read_host_slot(LIGHT_SLOT_INDEX);
                }
                // ④FUN_6f1398e0(&A)（未逐）／⑤天空站边界＝[+0x354]≠0 门＋
                // FUN_6f184f00 模型 Draw 站参 (dt23c,0)（渲染提交域不承载；边界
                // 占位）。
                // ⑥ 置旗臂（FHDRV-EV6 §B＝C-EV6-1）：[+0x380] comiss 3.0f→jbe＝
                // 严格 > 才 [+0x388]=1（0x6f3687cb..0x6f3687dc；⑤后⑦前）。
                gate.flag_arm();
                // ⑦槽 7 二读（@0x6f3687f3）→12B 无条件直写 [+0x18c..0x194]
                // （@0x6f3687ff..0e；读 None＝产品显式边界跳写，引擎链缺即崩溃面
                // ＝装载前置约定）。
                if let Some(fx) = fx.as_deref_mut() {
                    use crate::world_runtime::fx_env::daynight::LIGHT_SLOT_INDEX_SNAPSHOT_SRC;
                    let dn = &mut fx.daynight;
                    if let Some(second) = dn.read_host_slot(LIGHT_SLOT_INDEX_SNAPSHOT_SRC) {
                        dn.light.snapshot_18c = second;
                    }
                }
                // ⑧ 定步臂（C-EV6-1；0x6f3687f8 `[+0x38c]≠0` 门→0x6f368837
                // FUN_6f770670(&A,&B,5.0f)）＝环境总推进定步支：门读落 journal，
                // 推进体＝贴花链→闪电尾段（advance_frame 内序的前两步直调——池₁
                // TextTag＝⑭ 独立站 dt=[+0x238]，不入本支；FUN_6f76ef80(&X,8)
                // @0x6f36881e 与 (&A,&B) 消费体未逐不建模）。请求清零在 ⑩。
                if gate.fixed_step_arm() {
                    if let Some(fx) = fx.as_deref_mut() {
                        fx.image_splat.advance_ubersplats(FIXED_STEP_5F);
                        fx.lightning.advance(FIXED_STEP_5F);
                    }
                }
                // ⑨FUN_6f76d920（未转录）。
                // ⑩ [wf+0x330]→FUN_6f368e90 两臂门（旗读门 0x6f368eeb／请求消费门
                // 0x6f369044→清零 0x6f369123；三队迭代头前）＋批同步体（C-EV2-1
                // 既有接线原样）。
                if has_lane {
                    gate.batch_sync_arms();
                    scene_sync.run_batch();
                }
                // ⑪FUN_6f76ef80(&X,8)@0x6f368859（未转录）／⑫昼站（模型 Draw 站参
                // dt23c，渲染域）。⑬环境总推进（贴花→闪电）→⑭池₁ TextTag（EV4 E
                // 地址序定谳：@0x6f368892 先于 @0x6f3688ba＝EV2 B 中段序勘误；
                // advance_frame 单一源）。
                if let Some(fx) = fx {
                    fx.advance_frame(idle_dt);
                }
                // ⑮FUN_6f368e00／⑯夜站／⑰三体（站参 dt23c＝FHDRV-EV6 §C 定谳承载
                // 注记，消费臂未建）不建模；⑱复位三连在 frame_walk.rs 臂体返回后。
            };
            frame_walk.run(&mut ticks.consumers.idle_ui, &mut arm);
            // ── 帧尾 hit-test 分发（E-0313 增补（FHDRV-EV4）§D 尾窗＋INPUT-FHDRV-EV2
            // C-EV2-4/5 帧宿主面接线，2026-12-09 INPUT-FHDRV-W）──层回调
            // FUN_6f09be30 尾窗（0x6f09bf36 `push 0x6fb66308` → 0x6f09bf3b
            // `call FUN_6f0996e0`，ecx=根）→返值 test→接管者 `[0x6fbb9d8c]`
            // 切换/清零（0x6f09bf44/4e/65/6b；通知对 slot34/35=日志记录零伪造
            // 调用）。上游锚补全＝EV4 §E「根槽 9 派发站 0x6f09bf29 之后的
            // hit-test 分发臂」。逐节点点测谓词＝显式输入
            // （frame_tail_state().set_point_test；缺省恒 miss）；头窗（帧率门
            // 0x6fb662e4/帧数据/种子拷）不造＝沿留（EV6 §D.1 产品直接入体先例；
            // 生产链 FUN_6f175550→层回调＝呈现线已档面）。体级转录与边界见
            // mouse_dispatch.rs 模块头。
            frame_tail.frame_tail_dispatch(&frame_walk.root);
        }
        // 预算支帧尾（FUN_6f310c80 归零→FUN_6f30b460）：草稿写回持久源
        // **先于**观察者排空——Save 臂本帧新布防的预算不被本帧草稿覆盖
        // （同帧互斥：预算 0 帧内布防则本帧预算支未跑、无归零请求，见
        // chain.rs 预算支注）；随后归零请求排空→站路由（SessionRuntime
        // 单一源；CNetEventSaveComplete 0x40090096 经 host 钩派发）。
        world.session.records[0].save_budget_02e0 = chain.save_budget_after();
        let completions = chain.take_save_completions();
        // 观察者→站路由（刀9 解禁，事实L）：泵步内收集的 fire 0x01/0x02 在
        // 帧尾经分发体 FUN_6f354240 决策后施加站体（一帧内偏移注记见模块头）。
        Self::drain_observer_pending(ticks, world, observer_pending, host);
        // 单位命令消费带排空（FUN_6f216530 消费带→CGroup 广播→接单+装载；
        // AsyncIdle 钩内已排空过本帧早段 fire——此处兜底无 AsyncIdle 帧，
        // 引擎=fire 同步消费，产品帧内偏移注记同观察者面先例）。
        ChainHostBridge::drain_band_into(
            unit_commands,
            unit_order_band,
            selection,
            host.use_unit_walk_for_point_orders().then_some(unit_walk),
        );
        // 记录流站路由（e0231n）：latch 排空→[env+0x610] 写会话槽位域；
        // 0x10/0x15/0x1b/0x1c 事件→站体（引擎=泵步内同步，产品面帧尾
        // 一帧内偏移注记同观察者面）。
        Self::drain_chain_events(
            chain,
            world,
            ticks,
            host,
            chain_routes,
            in_game_0610,
            world_start_requests,
            chain_join,
            ts_ms.max(0) as u32,
        );
        for trigger_slot in completions {
            let state_before = world.session_gate_state();
            let mut sbridge = SessionHostBridge { host };
            let _ = world.session.save_complete(&mut sbridge, 0, 0);
            let state_after = world.session_gate_state();
            ticks.note_save_complete(trigger_slot, state_before, state_after);
        }
        *last_drive = Some(report);
        Ok(report)
    }

    /// 记录流站路由排空（FUN_6f3098d0 跳表产品面）：latch→`[env+0x610]` 写
    /// 会话槽位域；0x10/0x15 join（完整 0x10 自带入参）、0x1b 状态 3+
    /// 世界启动请求入队（类键 0x4009007e）、0x1c 开跑站、余帧 Unsupported、
    /// 不完整载荷为 ParseError（不回调）。每条落档 [`ChainRoute`]。
    #[allow(clippy::too_many_arguments)]
    fn drain_chain_events(
        chain: &mut CommandRecordChain,
        world: &mut WorldRuntime,
        ticks: &mut TickRuntime,
        host: &mut dyn WorldTickHost,
        routes: &mut Vec<ChainRoute>,
        in_game_0610: &mut i32,
        world_start_requests: &mut Vec<u32>,
        join: &Option<ChainJoin>,
        ts_ms: u32,
    ) {
        if let Some(latch) = chain.take_latch_0610() {
            *in_game_0610 = latch;
            // [env+0x610] 唯一已证写方（0x6f309c07）：时钟泵局部槽读数随之。
            world.session.local_slot_0610 = latch;
        }
        for (ev, create) in chain.take_routed_events() {
            let state_before = world.session_gate_state();
            // 站体槽=0（e0231n raw `cb(event, 0)`）。事件 +0x10 泵槽独立，
            // 供下游通道订阅者读取。
            let slot = 0usize;
            let kind = ev.kind.unwrap_or(0) as i32;
            let outcome = match ev.outcome {
                ChainEventOutcome::Station(ChainStation::Join { full }) => {
                    let mut bridge = SessionHostBridge { host };
                    let accepted = if let Some(create) = create {
                        // E-0342 H1/K2：6f306e60 从事件 PID 产生网槽字节。
                        Some(world.session.record_mut(slot).map(|record| {
                            crate::netsession::join_with_net_slot(
                                record,
                                &mut bridge,
                                kind,
                                full,
                                &create.descriptor,
                                |_| create.pid.wrapping_sub(1) | 0x80,
                            )
                        }))
                    } else {
                        join.as_ref().map(|j| {
                            world.session.join(
                                &mut bridge,
                                slot,
                                kind,
                                full,
                                &j.descriptor,
                                j.net_a,
                                j.net_b,
                            )
                        })
                    };
                    match accepted {
                        Some(Ok(accepted)) => ChainRouteOutcome::Join { full, accepted },
                        Some(Err(_)) => ChainRouteOutcome::SlotError,
                        None => ChainRouteOutcome::JoinParamsMissing,
                    }
                }
                ChainEventOutcome::Station(ChainStation::State3) => {
                    let mut bridge = SessionHostBridge { host };
                    let accepted = world
                        .session
                        .on_event_state3(&mut bridge, slot, kind)
                        .unwrap_or(false);
                    // 世界启动真输入=GameStart 类键（观察者分发面，E-0212 raw j）：
                    // 两段式入队，调用方 service_world_start_request 消费。
                    let world_start_queued = ev.event_key == Some(EVENT_KEY_START);
                    if world_start_queued {
                        world_start_requests.push(ts_ms);
                    }
                    ChainRouteOutcome::State3 {
                        accepted,
                        world_start_queued,
                    }
                }
                ChainEventOutcome::Station(ChainStation::State4) => {
                    let mut bridge = SessionHostBridge { host };
                    let accepted = world
                        .session
                        .on_event_playing(&mut bridge, slot, kind)
                        .unwrap_or(false);
                    // 6f2f7850 invokes the station before publishing the class key.
                    if ev.event_key == Some(crate::netcmd::chain::EVENT_KEY_READY)
                        && host.on_game_ready(ev.pump_slot)
                    {
                        ticks.register_tick_handlers();
                    }
                    ChainRouteOutcome::Playing { accepted }
                }
                ChainEventOutcome::Unsupported => ChainRouteOutcome::Unsupported,
                ChainEventOutcome::ParseError { len } => ChainRouteOutcome::ParseError { len },
            };
            let state_after = world.session_gate_state();
            routes.push(ChainRoute {
                frame: ev.frame,
                class: ev.class,
                kind: ev.kind,
                slot: ev.pump_slot,
                outcome,
                state_before,
                state_after,
            });
        }
    }

    /// Save 观察者臂执行面（FUN_6f251820 逐段）：可存档门→存档暂停站
    /// （netsession 单一源；返 was_paused）→ret==0∧CGameUI→分发体 UI 本地
    /// 回退 (1,0xff,1,0,0)（judgment=1 形状——0xff 分支不调站，折入 journal
    /// 字段不另发 ObserverDispatch 边）→game∧001c→`world.game.timer_03e8=0`
    /// 真写+0x80303 发射形状（消费方未建模）→在局门==0→0x104 面形状→
    /// 簿记门→尾体形状。
    fn drain_save_arm(
        ticks: &mut TickRuntime,
        world: &mut WorldRuntime,
        sender: u8,
        host: &mut dyn WorldTickHost,
    ) {
        let state_before = world.session_gate_state();
        let readings = crate::cmd_observer::SaveArmReadings {
            save_gate: host.save_arm_gate(),
            game_present: host.game_singleton_present(),
            game_001c_present: host.game_001c_present(),
            in_game_mode: host.in_game_mode_0610(),
            sender_record_ok: host.sender_record_ok(sender),
            gate_2a8_sender: host.observer_gate_2a8(sender),
        };
        let mut save_pause_ret = 0;
        if readings.save_gate {
            let mut sbridge = SessionHostBridge { host };
            save_pause_ret = world
                .session
                .save_pause(&mut sbridge, 0, sender)
                .unwrap_or(0);
        }
        let plan =
            crate::cmd_observer::save_arm_plan(&readings, save_pause_ret, host.cgameui_present());
        if plan.timer_emission {
            // FUN_6f266b00：[game+0x3e8]=0+GameEvent 0x80303（发射原语消费方
            // 未建模——计时域清零=真写，发射=journal 形状）。
            world.game.timer_03e8 = 0;
        }
        let state_after = world.session_gate_state();
        ticks.note_observer_save_arm(
            sender,
            plan.proceed,
            save_pause_ret,
            plan.fallback_ui_pause,
            plan.timer_emission,
            plan.session_gate_104,
            plan.sender_bookkeeping,
            state_before,
            state_after,
        );
    }

    /// 观察者 pending 排空（FUN_6f354240 形状级执行面）：CGameUI 在场门→
    /// [`crate::cmd_observer::dispatch_plan`] 逐分支决策→站体路由
    /// （SessionRuntime slot 0——站体 this 口径=泵内同体〔turn 尾 5→6〕
    /// 注记；站拒绝=剩余尾段跳过〔LAB_6f354662〕）。每条 journal 落档。
    fn drain_observer_pending(
        ticks: &mut TickRuntime,
        world: &mut WorldRuntime,
        pending: &std::rc::Rc<std::cell::RefCell<crate::cmd_observer::PauseFamilyPending>>,
        host: &mut dyn WorldTickHost,
    ) {
        let commands = std::mem::take(&mut *pending.borrow_mut()).commands;
        for (subcode, sender) in commands {
            if subcode == crate::cmd_observer::SUBCODE_SAVE {
                Self::drain_save_arm(ticks, world, sender, host);
                continue;
            }
            let state_before = world.session_gate_state();
            let body_ran = host.cgameui_present();
            let mut judgment = 0;
            let mut proceed = false;
            let mut station_called = false;
            let mut station_accepted = false;
            if body_ran {
                // 读数采集序=引擎伪码序：选发送者记录→门读（local_170）→
                // 发起者字节（6f30df40）→恢复支才选发起者槽记录读第二门。
                let gate_sender = host.observer_gate_2a8(sender);
                let pauser = host.observer_pauser_02dd();
                let gate_pauser = if pauser >= 0 {
                    host.observer_gate_2a8(pauser as u8)
                } else {
                    0
                };
                let readings = crate::cmd_observer::DispatchReadings {
                    gate_2a8_sender: gate_sender,
                    gate_2a8_pauser: gate_pauser,
                    pauser_02dd: pauser,
                    rate_tier_gate: host.observer_rate_tier_gate(),
                    cgameui_0260: host.cgameui_0260(),
                    minimap_present: host.cgameui_minimap_present(),
                    tail_228: host.cgameui_tail_228(),
                };
                let plan = crate::cmd_observer::dispatch_plan(
                    subcode == crate::cmd_observer::SUBCODE_PAUSE,
                    sender,
                    false, // param_3（调用方实参未证=沿留 1；Save 臂在档值参照）
                    false, // param_5
                    &readings,
                );
                proceed = plan.proceed;
                judgment = plan.judgment_0258;
                if let Some(call) = plan.station {
                    station_called = true;
                    let mut sbridge = SessionHostBridge { host };
                    station_accepted = match call {
                        crate::cmd_observer::StationCall::Pause { count } => world
                            .session
                            .pause_request(&mut sbridge, 0, sender, count)
                            .unwrap_or(false),
                        crate::cmd_observer::StationCall::Unpause => {
                            world.session.unpause(&mut sbridge, 0).unwrap_or(false)
                        }
                    };
                }
            }
            let state_after = world.session_gate_state();
            ticks.note_observer_dispatch(
                subcode,
                sender,
                body_ran,
                proceed,
                judgment,
                station_called,
                station_accepted,
                state_before,
                state_after,
            );
        }
    }

    /// 单位属性子域的可变访问（脚本车道在场时；`None`＝未安装）。呈现侧边界事件取用面
    /// （`UnitAttrState::take_anim_requests`——E-0332 消费注记二）从帧循环触达用；不推进任何域。
    pub fn unit_attrs_mut(
        &mut self,
    ) -> Option<&mut crate::world_runtime::unit_attrs::UnitAttrState> {
        self.script
            .as_mut()
            .map(|lane| lane.domain.core.unit_attrs_mut())
    }
}

/// `frame` 内的信用直供桥（刀6）：`command_chain_step` 由本链持有的记录链
/// 作答（事实H 闭环——信用=FUN_6f3086a0 消费字节数经 FUN_6f310c80 入账
/// `[slot×0x304+0x284]`；产品面=`CommandRecordChain` 单步），其余钩透传
/// 调用方 host（含事实G 消费者门读数）。
struct ChainHostBridge<'a> {
    host: &'a mut dyn WorldTickHost,
    chain: &'a mut CommandRecordChain,
    pump: &'a mut CommandPump,
    /// 单位命令与运动运行时（AsyncIdle 到期批处理钩驱动面）。
    unit_commands: &'a mut crate::world_runtime::motion_chain::UnitCommandRuntime,
    /// 消费带收集柄（钩内排空→选择广播→接单）。
    unit_order_band: &'a std::rc::Rc<
        std::cell::RefCell<crate::world_runtime::motion_chain::UnitOrderBandPending>,
    >,
    /// 本地选择模型（CGroup 广播成员=选择快照；E-0262 选择域本地槽承载）。
    selection: &'a mut crate::world_state::SelectionModel,
    /// 运动链装配期挂接状态（帧内脚本 tick 钩后的对账用）。
    motion_wire: &'a mut crate::world_runtime::motion_wire::MotionWireState,
    /// 单位行走运行时（帧内对账站挂接；`motion_due_batch` 钩推进时钟与簇
    /// 步进——增补六 C18）。
    unit_walk:
        &'a std::rc::Rc<std::cell::RefCell<crate::world_runtime::motion_walk::UnitWalkRuntime>>,
    sender_map: BTreeMap<u8, u8>,
    local_slot: u8,
    pump_errors: &'a mut u32,
    /// 脚本执行车道（None=未安装——钩答 None，回落形状面）。
    lane: Option<&'a mut ScriptLane>,
    slot_record_band: Option<&'a SlotRecordBand>,
    /// 本帧逐子步执行报告（车道侧收集，frame 收口整体回写链）。
    script_ticks: Vec<TickExecReport>,
    /// 分发段 B 门读数快照（帧头；index=slot）。
    slot_states: Vec<u32>,
    /// 状态 tag 显式读数（None=未观测）。
    state_tag: Option<u32>,
    /// 地图域矩形输入（会话地形摘要；帧首已取，帧内对账站复用——增补五 C11）。
    terrain: Option<crate::world_runtime::motion_mapdomain::TerrainRectInput>,
}

impl ChainHostBridge<'_> {
    /// 消费带排空→CGroup 广播→接单（`FUN_6f2110e0` 选组广播模型层：
    /// 选择快照逐句柄→`FUN_6f216530` 读订单 id/目标点→`FUN_6f680620` 推入；
    /// 选择域=[player+0x34] 本地槽承载〔E-0262〕——多发送者选择域=后续面，
    /// 当前广播恒走本地选择）。
    fn drain_band_into(
        unit_commands: &mut crate::world_runtime::motion_chain::UnitCommandRuntime,
        band: &std::rc::Rc<
            std::cell::RefCell<crate::world_runtime::motion_chain::UnitOrderBandPending>,
        >,
        selection: &crate::world_state::SelectionModel,
        walk: Option<&std::cell::RefCell<crate::world_runtime::motion_walk::UnitWalkRuntime>>,
    ) {
        use crate::world_runtime::motion_chain::BandUnitCommand;

        let cmds = std::mem::take(&mut band.borrow_mut().commands);
        if cmds.is_empty() {
            return;
        }
        let members: Vec<u32> = selection.ids().iter().map(|id| id.get()).collect();
        let mut walk = walk.map(std::cell::RefCell::borrow_mut);
        for command in cmds {
            match command {
                BandUnitCommand::Point(c) => {
                    unit_commands.consume_point_command_with_walk(
                        c.order_id, c.point[0], c.point[1], &members, walk.as_deref_mut(),
                    );
                }
                BandUnitCommand::StopOrHold(order_id) => {
                    unit_commands.consume_immediate_command_with_walk(order_id, &members, walk.as_deref_mut());
                }
            }
        }
    }

    /// 泵首记录链走查（`FUN_6f30ade0(env,0)` 产品面，tick_runtime
    /// `WorldTickHost::record_walk` 注）：步进队首**非帧族**记录（0x10/0x15/
    /// 0x1b/0x1c 等站事件）——该族 consumed 恒 0、不补命令缓冲，故不走走时门
    /// 内补给环；0x1e/0x1f 计量记录仍归 [`ChainHostBridge::command_chain_step`]
    /// 信用环（走时门开才步）。帧前调用=引擎序（走时门早退前已完成事件分发）。
    fn walk_event_records(&mut self) {
        let map = self.sender_map.clone();
        while self
            .chain
            .records()
            .first()
            .is_some_and(|r| r.mode().is_none())
        {
            let env = ChainDispatchEnv {
                slot_states: &self.slot_states,
                state_tag: self.state_tag,
            };
            let r = self
                .chain
                .step_gated(&mut *self.pump, self.local_slot, &env, &|k| {
                    map.get(&k).copied().unwrap_or(crate::netcmd::SENDER_UNSET)
                });
            if r.is_err() {
                *self.pump_errors += 1;
                break;
            }
        }
    }
}

impl crate::tick_runtime::WorldTickHost for ChainHostBridge<'_> {
    fn command_chain_step(&mut self) -> Option<i32> {
        // 装配兼容：记录链无待步进记录时回落调用方 host 钩（刀4 信用外域面）
        // ——引擎位形=枯竭即断环；装配层在未接环回（零 flush）时以宿主钩
        // 兼容既有驱动，接链后（记录在链）以链为准。
        if self.chain.is_empty() {
            return self.host.command_chain_step();
        }
        let map = self.sender_map.clone();
        let env = ChainDispatchEnv {
            slot_states: &self.slot_states,
            state_tag: self.state_tag,
        };
        let player_is_active = |sender| {
            let Some((lane, band)) = self.lane.as_deref().zip(self.slot_record_band) else {
                return false;
            };
            let Some(slot) = band
                .records
                .iter()
                .zip(&band.slots)
                .find_map(|(record, &slot)| {
                    let net_slot = *band.player_lookup.get(&record.player_id)?;
                    (crate::netsession::session_player_sender(net_slot) == Some(sender)).then_some(slot)
                })
            else {
                return false;
            };
            // E-0213/E-0333: FUN_6f30e460 读发送者玩家 +0x270、+0xf0。
            let core = &lane.domain.core;
            core.map_host().slot_states.get(&slot) == Some(&PLAYER_SLOT_STATE_PLAYING)
                && core
                    .player_state(slot, PLAYER_STATE_OBSERVER)
                    .map_or_else(|| !core.player_observer(slot), |value| value == 0)
        };
        let r = self.chain.step_with_player_state(
            self.pump,
            self.local_slot,
            &env,
            &|key| {
                map.get(&key)
                    .copied()
                    .unwrap_or(crate::netcmd::SENDER_UNSET)
            },
            &player_is_active,
        );
        r.map_or_else(
            |_| {
                // 装配面畸形（流/解码错）——审计计数+枯竭语义（不中止帧，
                // 帧内泵语义=信用供给失败断环——E-0231 暂停语义同通路）。
                *self.pump_errors += 1;
                None
            },
            |report| report.map(|r| r.local_credit as i32),
        )
    }
    fn record_walk(&mut self) {
        self.host.record_walk()
    }
    fn slot_result(&mut self) -> i32 {
        self.host.slot_result()
    }
    fn provider_pump(&mut self) {
        self.host.provider_pump()
    }
    fn outbound_flush(&mut self) {
        self.host.outbound_flush()
    }
    fn rate_factor(&mut self) -> i32 {
        self.host.rate_factor()
    }
    fn game_tick_payload(&self) -> f32 {
        self.host.game_tick_payload()
    }
    fn now_wall(&mut self) -> u32 {
        self.host.now_wall()
    }
    fn can_pause(&mut self, who: u8) -> bool {
        self.host.can_pause(who)
    }
    fn bump_pause_counter(&mut self, who: u8) {
        self.host.bump_pause_counter(who)
    }
    fn net_slot(&mut self, a: u8, b: u32) -> u8 {
        self.host.net_slot(a, b)
    }
    fn state3_prelude(&mut self) {
        self.host.state3_prelude()
    }
    fn clear_pending_arrays(&mut self) {
        self.host.clear_pending_arrays()
    }
    fn dispatch_save_complete(&mut self, slot: i32, param: u32, resumed: i32) {
        self.host.dispatch_save_complete(slot, param, resumed)
    }
    fn reject_log(&mut self, from: i32, to: i32) {
        self.host.reject_log(from, to)
    }
    fn event_else(&mut self) {
        self.host.event_else()
    }
    fn reset_tail(&mut self) {
        self.host.reset_tail()
    }
    fn command_pump(&mut self, event: crate::worldclock::ClockEvent) {
        self.host.command_pump(event)
    }
    fn motion_due_batch(&mut self, seconds: f32) {
        if let Some(lane) = self.lane.as_deref_mut() {
            let core = &mut lane.domain.core;
            for (handle, order) in std::mem::take(&mut core.pending_movement_orders) {
                let Some(unit) = core.units().get(&handle) else { continue };
                if unit.removed || unit.flags_5c & 0x100 != 0 {
                    continue;
                }
                let Some(entity) = core.world_entity_of(handle) else {
                    continue;
                };
                if order.kind == crate::world_runtime::spell::issue_core::CtorKind::Imm {
                    self.unit_commands.consume_immediate_command_with_walk(
                        order.order_id, &[entity.get()], Some(&mut self.unit_walk.borrow_mut()),
                    );
                    continue;
                }
                let Some((x, y)) = order.point else { continue };
                if let Some(widget) = order.widget {
                    if order.order_id == crate::world_runtime::unit_orders::ORDER_ATTACK {
                        if let Some(range) = self.motion_wire.attack_range(unit.unit_id) {
                            self.unit_commands.consume_attack_target(entity.get(), widget, [x, y], range);
                        }
                    }
                    continue;
                }
                self.unit_commands.consume_point_command_with_walk(
                    order.order_id, x, y, &[entity.get()], Some(&mut self.unit_walk.borrow_mut()),
                );
            }
        }
        // FUN_6f02eef0 到期批处理（E-0250 事实H/L）：先排空本帧早段 fire 的
        // 消费带，再以帧增量驱动运动队列。
        Self::drain_band_into(
            self.unit_commands,
            self.unit_order_band,
            self.selection,
            self.host
                .use_unit_walk_for_point_orders()
                .then_some(self.unit_walk),
        );
        if let Some(lane) = self.lane.as_deref_mut() {
            self.unit_commands.advance_attack_pursuit(&lane.domain.core, self.motion_wire, self.unit_walk);
        }
        self.unit_commands.drive(0, seconds);
        // 单位行走链（增补六 C18）：同一帧增量推进行走链时钟（FUN_6f036fb0
        // ＝时钟头 lane mgr+0x14/+0x68 族2 walker〔事实W#2 表/事实AG ABI〕；
        // WS15 勘正候选 0x6f036f10 属 comp 队列 lane，与此域读法相抵＝登记
        // 未裁，详 e0250.md 消费注记九）与簇步进（FUN_6f1188a0）——同一驱动
        // 站、不新增阶段。
        let advance = || self.unit_walk.borrow_mut().advance(seconds);
        if let Some(lane) = self.lane.as_deref_mut() {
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
            if let Some(tracking) = self.host.region_position_tracking() {
                domain.advance_region_positions(&program, tracking, advance);
            } else {
                let walking: Vec<_> = {
                    let walk = self.unit_walk.borrow();
                    walk.units()
                        .filter(|&entity| walk.cluster_present(entity))
                        .filter_map(|entity| self.motion_wire.script_handle(entity))
                        .collect()
                };
                domain.advance_script_region_positions(&program, walking.into_iter(), advance);
            }
        } else {
            advance();
        }
    }
    fn hud_refresh(&mut self, cause: crate::tick_runtime::HudRefreshCause) {
        self.host.hud_refresh(cause)
    }
    fn cgameui_present(&mut self) -> bool {
        self.host.cgameui_present()
    }
    fn idle_second_hop_armed(&mut self) -> bool {
        self.host.idle_second_hop_armed()
    }
    fn cgameui_258_zero(&mut self) -> bool {
        self.host.cgameui_258_zero()
    }
    fn timer_batch_gate_3c(&mut self) -> bool {
        self.host.timer_batch_gate_3c()
    }
    fn timer_gate_38(&mut self) -> bool {
        self.host.timer_gate_38()
    }
    fn game_word_028(&mut self) -> u16 {
        self.host.game_word_028()
    }
    fn timer_pause_bit_04c(&mut self) -> bool {
        self.host.timer_pause_bit_04c()
    }
    fn timer_game_tick_now(&mut self, game_ms: i32) -> f32 {
        self.host.timer_game_tick_now(game_ms)
    }
    fn script_game_tick(&mut self, paused: bool, now: f32) -> Option<ScriptTickSummary> {
        // 执行域车道（E-0231 事实G/J/K）：门已由 tick_runtime tap 单一读过
        // （gate_open 恒 true 入泵）；单一定时器管理器域=执行域内步进。
        let lane = self.lane.as_deref_mut()?;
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
        let report = domain.on_game_tick(&program, true, paused, now);
        // 落世界对账（脚本 tick 造/删单位→运动链⇄行走链；装配期挂接接缝——单位
        // 进世界单位集的同一站；地图域矩形随同供给）。
        crate::world_runtime::motion_wire::reconcile(
            self.unit_commands,
            self.motion_wire,
            &mut domain.core,
            self.terrain,
            &mut self.unit_walk.borrow_mut(),
        );
        lane.sync_selection(self.selection);
        let summary = summarize_script_tick(&report);
        self.script_ticks.push(report);
        Some(summary)
    }
    fn observer_gate_2a8(&mut self, selected: u8) -> i32 {
        self.host.observer_gate_2a8(selected)
    }
    fn observer_pauser_02dd(&mut self) -> i8 {
        self.host.observer_pauser_02dd()
    }
    fn observer_rate_tier_gate(&mut self) -> bool {
        self.host.observer_rate_tier_gate()
    }
    fn cgameui_0260(&mut self) -> i32 {
        self.host.cgameui_0260()
    }
    fn cgameui_minimap_present(&mut self) -> bool {
        self.host.cgameui_minimap_present()
    }
    fn cgameui_tail_228(&mut self) -> bool {
        self.host.cgameui_tail_228()
    }
    fn save_arm_gate(&mut self) -> bool {
        self.host.save_arm_gate()
    }
    fn game_singleton_present(&mut self) -> bool {
        self.host.game_singleton_present()
    }
    fn game_001c_present(&mut self) -> bool {
        self.host.game_001c_present()
    }
    fn in_game_mode_0610(&mut self) -> bool {
        self.host.in_game_mode_0610()
    }
    fn sender_record_ok(&mut self, sender: u8) -> bool {
        self.host.sender_record_ok(sender)
    }
}

pub(super) struct SessionHostBridge<'a> {
    pub(super) host: &'a mut dyn WorldTickHost,
}

impl SessionHost for SessionHostBridge<'_> {
    fn can_pause(&mut self, who: u8) -> bool {
        self.host.can_pause(who)
    }
    fn bump_pause_counter(&mut self, who: u8) {
        self.host.bump_pause_counter(who)
    }
    fn net_slot(&mut self, a: u8, b: u32) -> u8 {
        self.host.net_slot(a, b)
    }
    fn state3_prelude(&mut self) {
        self.host.state3_prelude()
    }
    fn clear_pending_arrays(&mut self) {
        self.host.clear_pending_arrays()
    }
    fn dispatch_save_complete(&mut self, slot: i32, param: u32, resumed: i32) {
        self.host.dispatch_save_complete(slot, param, resumed)
    }
    fn reject_log(&mut self, from: i32, to: i32) {
        self.host.reject_log(from, to)
    }
    fn event_else(&mut self) {
        self.host.event_else()
    }
    fn reset_tail(&mut self) {
        self.host.reset_tail()
    }
}
