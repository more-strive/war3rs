//! MenuRuntime·装载屏请求链/玩家就绪/装载带事件（`impl MenuRuntime` 分文件承载，2026-12-11 自 `runtime.rs` 外移）。

use super::*;

impl MenuRuntime {
    /// 装载屏进入（CLoading 槽55 初始化算式消费形：`+0x1f0` 预算＋`+0x1e4` 门＋
    /// 双分支面板显隐＋地图装载屏背景/进度条 MDX 资产装配；E-0165 增补事实③＋
    /// E-0238 事实⑦＋E-0287 增补二事实⑫，LOADING-SCREEN-W R242）。
    pub(in crate::menuflow) fn enter_loading_screen(&mut self, game_type_flags: u32) {
        let map_path = self.loading_map_path_pending.take();
        self.loading_visual_epoch = self.loading_visual_epoch.wrapping_add(1).max(1);
        let vis = super::super::loading_visual::LoadingVisualState::assemble(
            map_path.as_deref(),
            &mut self.chain,
            &self.gamedir,
            &self.director.resolver,
            self.loading_visual_epoch,
        );
        let budget = vis.meta.budget_secs;
        let custom_present = vis.meta.custom_screen_present;
        let mut rt = crate::glue::loadingpump::LoadingScreenRt::new(budget);
        // E-0165 增补事实③／E-0287 增补二事实⑫：`+0x1e4` 地图自带装载屏资产在场旗。
        rt.loading_active = custom_present;
        // E-0165 B2／E-0177 极性勘正：`+0x1e4` 双分支显隐矩阵落入帧树。
        vis.apply_panel_visibility(&mut self.rt.mgr.arena);
        // 屏 22 玩家槽带宿主（E-0287D ⑦⑧：CLoading 属主，容器 `+0x1b8`＝屏 1
        // `LoadingMeleePlayerContainer`——13 绑定表末项，屏 1 帧树已装配）。
        // 带门（EV2 事实⑫）：game_type_flags bit9（0x200）＝存档局位——==0 才
        // 建带＋注册就绪观察者。
        let container = self.rt.mgr.arena.find_child("LoadingMeleePlayerContainer");
        if rt.attach_band_gated(container, game_type_flags) {
            match container {
                Some(f) => println!(
                    "LOADING-BAND host container=LoadingMeleePlayerContainer frame={} gate=flags={game_type_flags:#x} (E-0287D 屏22 玩家槽带；EV2 ⑫ 带门过)",
                    f.0
                ),
                None => println!(
                    "LOADING-BAND-NO-CONTAINER reason=framedef-missing (E-0287D ⑦ +0x1b8 容器未在帧树；行创建将中止)"
                ),
            }
        } else {
            println!(
                "LOADING-BAND-GATE-REJECTED reason=saved-game game_type_flags={game_type_flags:#x} (EV2 事实⑫ bit9 存档局位：不建带不注册观察者)"
            );
        }
        self.loading = Some(rt);
        self.loading_visual = Some(vis);
        let basis = if map_path.is_some() {
            "map-w3i"
        } else {
            "empty-default"
        };
        println!(
            "LOADING-INIT budget={budget:.1} custom_present={custom_present} basis={basis} (E-0165 增补事实③＋E-0238⑦)"
        );
    }

    /// 喂入 E-0238 进度时间片（世界装配每阶段调用；`FUN_6f2b3590`→`FUN_6f2b4fd0` 语义单源）。
    pub fn pump_loading_progress(&mut self, slice: f32) {
        if let Some(vis) = self.loading_visual.as_mut() {
            vis.pump_slice(slice);
        }
    }

    /// 将装载进度条推至满标度（世界装配完结前最后一帧呈现满条）。
    pub fn snap_loading_progress_full(&mut self) {
        if let Some(vis) = self.loading_visual.as_mut() {
            vis.snap_full();
        }
    }

    /// 装载请求登记（E-0338 装载会话执行链类型化链；w37 `LOAD_TASK_MAP`/
    /// 占位标记随证撤销）：记录入 [`LoadingScreenRt::load_request`]＋GameStart
    /// 观察者布防（会话编排尾面板键 `0x4009007e`→启动体，E-0338 G2
    /// `register_session_panel` 对合）。
    // 运行期对外接口（测试承载 + 装载请求方接线点；lib 内两个生产调用点见
    // Skirmish Play／LAN StartGame 臂）。
    #[allow(dead_code)]
    pub fn loading_request_chain(
        &mut self,
        record: crate::glue::loadingpump::LoadRequestRecord,
    ) -> bool {
        let Some(rt) = self.loading.as_mut() else {
            println!(
                "LOADING-REQUEST-NONE map={} reason=loading-rt-absent",
                record.map_path
            );
            return false;
        };
        rt.register_load_request(record.clone());
        rt.arm_game_start_observer();
        println!(
            "LOADING-REQUEST-CHAIN map={} flags={:#x} adv_flags={:#x} game_start=armed (E-0338 G2/G3：键 0x4009007e→启动体注册；执行链全景接线)",
            record.map_path, record.flags, record.adv_flags
        );
        true
    }

    /// 屏 22 就绪流观察者路入口（槽3 case0 `FUN_6f2da460` 全序；EV2 事实⑬）：
    /// 标识字节→换槽号→去重 append→投递广播。`route`＝泵记录哈希行显式输入。
    // 运行期对外接口（测试承载 + PlayerReady 事件生产方接线点；lib 内无调用
    // 点=dead_code 预期）。
    #[allow(dead_code)]
    pub fn loading_player_ready(
        &mut self,
        identifier: u8,
        route: &crate::fdf::slot55::ready_route::PumpRecordHashRow,
    ) -> bool {
        use crate::glue::loadingpump::LoadingEvent;
        let Some(rt) = self.loading.as_mut() else {
            println!("LOADING-READY-EVT-NONE identifier={identifier} reason=loading-rt-absent");
            return false;
        };
        let before = rt.log.len();
        let band_log_before = rt.band.as_ref().map(|b| b.log.len()).unwrap_or(0);
        let landed = rt.player_ready_event(identifier, route);
        for e in &rt.log[before..] {
            match e {
                LoadingEvent::PlayerReadyAppended { slot_byte } => {
                    println!("LOADING-READY-EVT identifier={identifier} slot={slot_byte} append")
                }
                LoadingEvent::PlayerReadyDeduped { slot_byte } => {
                    println!("LOADING-READY-EVT identifier={identifier} slot={slot_byte} dedup (双路由幂等)")
                }
                LoadingEvent::PlayerReadyNoBand { .. } => {
                    println!("LOADING-READY-EVT-NONE identifier={identifier} reason=band-absent")
                }
                _ => {}
            }
        }
        // 投递广播带侧事件（就绪高亮等——本入口新增段）。
        if let Some(band) = self.loading.as_ref().and_then(|rt| rt.band.as_ref()) {
            let start = band_log_before.min(band.log.len());
            Self::report_band_events(&band.log[start..]);
        }
        landed
    }

    /// 屏 22 就绪流槽 11 轮询路入口（`FUN_6f2d82e0` 门 `+0x1e4==0`；EV2 事实⑬
    /// 写站 2：同转换同向量去重 append，无即时投递——广播走每帧
    /// [`Self::loading_band_ready`] 的 `consume_ready`）。
    // 运行期对外接口（测试承载 + 每帧轮询接线点；lib 内无调用点=dead_code 预期）。
    #[allow(dead_code)]
    pub fn loading_poll_ready(
        &mut self,
        identifiers: &[u8],
        route: &crate::fdf::slot55::ready_route::PumpRecordHashRow,
    ) -> bool {
        use crate::glue::loadingpump::LoadingEvent;
        let Some(rt) = self.loading.as_mut() else {
            println!("LOADING-POLL-NONE reason=loading-rt-absent");
            return false;
        };
        let before = rt.log.len();
        let open = rt.poll_ready_route(identifiers, route);
        for e in &rt.log[before..] {
            if let LoadingEvent::PollGateClosed = e {
                println!("LOADING-POLL-GATE-CLOSED (+0x1e4!=0：FUN_6f2d82e0 门关不轮询)");
            }
        }
        open
    }

    /// 装载帧泵（槽3 case1 = `FUN_6f2d58b0` 预算消费；E-0271④＋R522·SEQ-EV2
    /// 机读三分失效路：`slot168==4` 早退 / 正延迟等待支 / 失效三分〔非装载中
    /// 直投(2)+完成体门关·会话结束零延迟 arm·remaining≤0 完成体直调单投〕＋
    /// R526·FLAPWALK-EV 复核段 flap 微路六元格走查）。
    /// `now`=时间域显式输入（单位未证，与 `last_time` 同域）。
    /// `session_loading`＝本 tick 单次 `FUN_6f30e910()` 读数——以稳定形
    /// `Case1FlapWalk::stable` 六站展开（运行期逐站采样通道沿留：翻转源＝
    /// 槽55 重执行帧重建窗/mode tag 写站/TLS 换绑，R526 节沿留①④）。
    // 运行期对外接口（测试承载 + 后续输入通道消费；lib 目标内无调用点=dead_code 预期）。
    #[allow(dead_code)]
    pub fn pump_loading_tick(&mut self, now: f32, session_loading: bool, slot168: u32) -> bool {
        let Some(rt) = self.loading.as_mut() else {
            println!("LOADING-TICK-NONE reason=loading-rt-absent");
            return false;
        };
        let before = rt.log.len();
        let walk =
            crate::glue::loadingpump::Case1FlapWalk::stable(rt.loading_active, session_loading);
        rt.pump_case1(now, slot168, walk);
        for e in &rt.log[before..] {
            use crate::glue::loadingpump::LoadingEvent;
            match e {
                LoadingEvent::BudgetUnregister => println!("LOADING-BUDGET-UNREGISTER"),
                LoadingEvent::BudgetEarlyExit => {
                    println!("LOADING-EARLY-EXIT slot168=4 (+0x168==4 早退支——失败返回形)")
                }
                LoadingEvent::BudgetWait { remaining_ms } => {
                    println!("LOADING-WAIT remaining_ms={remaining_ms}")
                }
                LoadingEvent::FullScaleSubmitted => println!("LOADING-FULLSCALE"),
                LoadingEvent::TimerDisarmed => println!("LOADING-TIMER-DISARMED"),
                LoadingEvent::Completed => println!("LOADING-COMPLETED (FUN_6f2cdba0 完成体)"),
                _ => {}
            }
        }
        true
    }

    /// 预算定时器到期（case2 触发源＝到期 thunk `FUN_6f7c0560`：param≠0 重布防
    /// `FUN_6f7c0500`→CKeyEvent{+8=tag,+0x10=delay}→完成体；EV2 事实⑮）＋
    /// 增量事件结构化行。停留泵 [`crate::menuflow::loading_hold::LoadingHold`]
    /// 每帧到期检查的生产调用点。`session_loading`＝到期时刻 `FUN_6f30e910()`
    /// 读数（完成体 mode 门显式输入——R522·SEQ-EV2 tcomplete 门序）。
    pub(in crate::menuflow) fn loading_budget_timer_expired(&mut self, session_loading: bool) {
        use crate::glue::loadingpump::LoadingEvent;
        let Some(rt) = self.loading.as_mut() else {
            println!("LOADING-TIMER-EXPIRY-NONE reason=loading-rt-absent");
            return;
        };
        let before = rt.log.len();
        rt.budget_timer_expired(session_loading);
        for e in &rt.log[before..] {
            match e {
                LoadingEvent::TimerRearmed { tag, delay } => {
                    println!("LOADING-TIMER-REARMED tag={tag} delay={delay} (FUN_6f7c0500 param≠0 重布防)")
                }
                LoadingEvent::KeyEventDelivered { tag, delay } => {
                    println!(
                        "LOADING-KEY-EVENT tag={tag} delay={delay} (CKeyEvent +8/+0x10→槽3 case2)"
                    )
                }
                LoadingEvent::TimerDisarmed => println!("LOADING-TIMER-DISARMED"),
                LoadingEvent::FullScaleSubmitted => println!("LOADING-FULLSCALE"),
                LoadingEvent::Completed => println!("LOADING-COMPLETED (FUN_6f2cdba0 完成体)"),
                _ => {}
            }
        }
    }

    /// 装载完成体直达（槽3 case2 = `FUN_6f2cdba0`；E-0271④＋R522·SEQ-EV2
    /// 条件门两段：装载门∧mode 门）。`session_loading`＝完成体执行时刻
    /// `FUN_6f30e910()` 读数（显式输入）。
    // 运行期对外接口（测试承载 + 后续输入通道消费；lib 目标内无调用点=dead_code 预期）。
    #[allow(dead_code)]
    pub fn loading_complete(&mut self, session_loading: bool) -> bool {
        let Some(rt) = self.loading.as_mut() else {
            println!("LOADING-COMPLETE-NONE reason=loading-rt-absent");
            return false;
        };
        rt.pump_case2(session_loading);
        println!(
            "LOADING-COMPLETE-DIRECT completed={} fullscale={}",
            rt.completed,
            rt.log
                .iter()
                .filter(|e| matches!(
                    e,
                    crate::glue::loadingpump::LoadingEvent::FullScaleSubmitted
                ))
                .count()
        );
        true
    }

    /// 屏 22 槽带填装一行（`FUN_6f2ddcc0`；E-0287D ⑦⑧ 屏 1 CLoading 属主）。
    ///
    /// 显式输入：`pass`＝三趟之一（分档门体级未钉，按调用方给定）、
    /// `ready_at_build`＝槽记录 `+0x268==1`、`row_height`＝原版
    /// `vt[(行+0xb4)]+0x1c` 度量值（度量体未建模）。返回 `false`＝装载运行期/
    /// 带未建（含已释放）。
    // 运行期对外接口（测试承载 + 未来就绪流/玩家记录生产方；lib 内无调用点=dead_code 预期）。
    #[allow(dead_code)]
    pub fn loading_band_push_player(
        &mut self,
        pass: crate::fdf::slot55::loading_band::BandPass,
        player_id: u8,
        ready_at_build: bool,
        row_height: f32,
    ) -> bool {
        let Some(rt) = self.loading.as_mut() else {
            println!("LOADING-BAND-PUSH-NONE player={player_id} reason=loading-rt-absent");
            return false;
        };
        let Some(band) = rt.band.as_mut() else {
            println!("LOADING-BAND-PUSH-NONE player={player_id} reason=band-absent");
            return false;
        };
        let record = crate::fdf::slot55::loading_band::PlayerRecord::new(player_id)
            .ready_at_build(ready_at_build);
        let events = band.append_row(&mut self.rt.mgr.arena, pass, &record, row_height);
        Self::report_band_events(&events);
        true
    }

    /// 屏 22 就绪广播（`FUN_6f2e7960`；E-0287D ⑨ 屏 1 槽 11 每帧消费）。
    ///
    /// `ids`＝本帧新增就绪 id 字节（写 `+0x1d4`/`+0x1d8` 的显式生产入口）；
    /// `custom_present`＝`+0x1e4` 自定义装载屏资产在场旗标（非 0＝自定义路，
    /// 门关保留游标）。
    // 运行期对外接口（测试承载 + 未来就绪流生产方；lib 内无调用点=dead_code 预期）。
    #[allow(dead_code)]
    pub fn loading_band_ready(&mut self, ids: &[u8], custom_present: bool) -> bool {
        let Some(rt) = self.loading.as_mut() else {
            println!("LOADING-BAND-READY-NONE reason=loading-rt-absent");
            return false;
        };
        let Some(band) = rt.band.as_mut() else {
            println!("LOADING-BAND-READY-NONE reason=band-absent");
            return false;
        };
        let count = band.push_ready(ids);
        let events = band.consume_ready(u32::from(custom_present));
        Self::report_band_events(&events);
        println!(
            "LOADING-BAND-READY-STATE count={count} cursor={}",
            band.cursor
        );
        true
    }

    /// 屏 22 带释放（`FUN_6f2ab620` 删除析构两 tag：`+0x1d8` 流／`+0x1c4` 数组）。
    // 运行期对外接口（测试承载 + 切屏拆除方；lib 内无调用点=dead_code 预期）。
    #[allow(dead_code)]
    pub fn loading_band_release(&mut self) -> bool {
        let Some(rt) = self.loading.as_mut() else {
            println!("LOADING-BAND-RELEASE-NONE reason=loading-rt-absent");
            return false;
        };
        let Some(band) = rt.band.as_mut() else {
            println!("LOADING-BAND-RELEASE-NONE reason=band-absent");
            return false;
        };
        let events = band.release();
        Self::report_band_events(&events);
        true
    }

    /// 槽带事件结构化行（形同其他装载臂日志；执行站锚见 `loading_band` 模块）。
    pub(super) fn report_band_events(events: &[crate::fdf::slot55::loading_band::BandEvent]) {
        use crate::fdf::slot55::loading_band::BandEvent as Ev;
        for e in events {
            match e {
                Ev::RowCreated {
                    player_id,
                    pass,
                    frame,
                } => println!("LOADING-BAND-ROW player={player_id} pass={pass:?} frame={frame}"),
                Ev::SubframeBound {
                    player_id,
                    name,
                    field,
                    frame,
                } => println!(
                    "LOADING-BAND-BIND player={player_id} name={name} field=+{field:#x} frame={frame}"
                ),
                Ev::SubframeMissed { player_id, name } => {
                    println!("LOADING-BAND-MISS player={player_id} name={name}")
                }
                Ev::RowAborted {
                    player_id,
                    frame,
                    missing,
                } => println!(
                    "LOADING-BAND-ABORT player={player_id} frame={frame} missing={missing} (槽55 ret 0→行创建中止；不入 +0x1c4 数组)"
                ),
                Ev::ReadyHighlightHidden { player_id, frame } => println!(
                    "LOADING-BAND-HIGHLIGHT player={player_id} frame={frame} vt+0xd0=hide (E-0177 极性)"
                ),
                Ev::ReadyHighlightShown {
                    player_id,
                    frame,
                    source,
                } => println!(
                    "LOADING-BAND-HIGHLIGHT player={player_id} frame={frame} vt+0xd4=show source={source:?}"
                ),
                Ev::CapacityGrown {
                    from,
                    to,
                    quantum_pending,
                } => println!(
                    "LOADING-BAND-GROW capacity={from}->{to} quantum_pending={quantum_pending}"
                ),
                Ev::ConstructionReserved { target } => println!(
                    "LOADING-BAND-RESERVE target={target} (FUN_6f2eb0a0 首段：计数+0xc，EV2 事实⑦/§7.S8)"
                ),
                Ev::ReadyAppended { slot_byte } => {
                    println!("LOADING-BAND-READY-APPEND slot={slot_byte} (去重后 append，EV2 事实⑬)")
                }
                Ev::ReadyDeduped { slot_byte } => {
                    println!("LOADING-BAND-READY-DEDUP slot={slot_byte} (同槽号已在流内)")
                }
                Ev::ReadyConsumed { from, to } => {
                    println!("LOADING-BAND-CURSOR {from}->{to} (+0x1cc=+0x1d4)")
                }
                Ev::ReadyGateClosed { cursor, count } => println!(
                    "LOADING-BAND-GATE-CLOSED cursor={cursor} count={count} (+0x1e4!=0 自定义路：保留游标)"
                ),
                Ev::Cleared { rows } => println!("LOADING-BAND-CLEAR rows={rows}"),
                Ev::Released {
                    rows,
                    stream_bytes,
                } => println!("LOADING-BAND-RELEASE rows={rows} stream_bytes={stream_bytes}"),
                Ev::UseAfterRelease => println!("LOADING-BAND-REUSE-DENIED reason=released"),
            }
        }
    }
}
