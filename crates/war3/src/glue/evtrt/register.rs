//! 注册族：构造、屏注册入口与具名/直挂两通道（`impl EventRuntime` 分文件承载）。

use super::*;

impl EventRuntime {
    pub fn new() -> Self {
        EventRuntime {
            mgr: GlueMgr::new(),
            pool: observer::NodePool::default(),
            handlers: observer::Handlers::default(),
            active: evtchain::ActiveControlGlobal::default(),
            prefs: RuntimePreferences::new(),
            probe: EngineProbe {
                texcolordepth_32bit: false,
                gameplay_object_present: false,
            },
            screens: Default::default(),
            ok_values: BTreeMap::new(),
            options_profile_row_in_range: true,
            tab_seq: OptionsTabs::new(),
            campaign_back_armed: false,
            campaign_scenario_pending: None,
            case_timers: Vec::new(),
            timer_clock_secs: 0.0,
            timer_media_durations: BTreeMap::new(),
            lan_gate: crate::glue::lansession::LanGate::default(),
            bn_gateway_index: -1,
            lan_session: crate::glue::lansession::LanSession::default(),
            watch_replay_gates: crate::glue::qrmodal::WatchReplayGates::default(),
            teamsetup: crate::glue::teamsetup::TeamSetupRt::default(),
            log: Vec::new(),
        }
    }

    /// 注册对装载（E-0101 事实①三步链 × [`events`] 静态表；`screen_frame`
    /// 为刀③已构建屏帧——Direct 通道挂其自身表）。
    pub fn register_screen(&mut self, index: u8, screen_frame: FrameId) -> Result<(), RegError> {
        let Some(row) = events::screen_events(index as usize) else {
            return Err(RegError::UnknownScreen(index));
        };
        if self.screens[index as usize].is_some() {
            return Err(RegError::AlreadyLoaded(index));
        }
        let screen_id = index as u32;
        let mut rt = ScreenRuntime {
            index,
            screen_id,
            control_set: Vec::new(),
            direct: Vec::new(),
        };
        // E-0102 核心断言前置：注册事件 ⊆ 槽3 case 集（不满足拒载）。
        assert!(
            matches!(
                events::registered_subset_of_cases(index as usize),
                events::SubsetCheck::Subset | events::SubsetCheck::NoCaseTable
            ),
            "注册⊆case 违例（E-0102 探针核心断言）"
        );
        for reg in row.registrations {
            match reg.form {
                RegForm::Named => self.register_named(&mut rt, screen_frame, reg),
                RegForm::Direct => self.register_direct(&mut rt, screen_frame, reg),
                RegForm::Loop { base, bound } => {
                    // Loop 展开（ScoreScreen 族；机制同 Named 通道——屏未在首批
                    // 构建面，注册面先以直接表注册承载）。
                    for i in 0..bound {
                        let r = EventRegistration {
                            name: "",
                            event: base + i,
                            channel: reg.channel,
                            form: RegForm::Direct,
                        };
                        self.register_direct(&mut rt, screen_frame, &r);
                    }
                }
            }
        }
        self.screens[index as usize] = Some(rt);
        Ok(())
    }

    fn register_named(
        &mut self,
        rt: &mut ScreenRuntime,
        _screen_frame: FrameId,
        reg: &EventRegistration,
    ) {
        let screen_id = rt.screen_id;
        let Some(frame) = self.mgr.arena.find_child(reg.name) else {
            self.log.push(ActionEvent::NameMissed {
                screen: rt.index,
                name: reg.name.to_string(),
            });
            return;
        };
        // 三步②：CControlSet 集挂（控件 +4 计数++、node[3]=+0xb0&3 门；
        // 0x14B 节点挂 screen+4 链——模型以 control_set 承载）。
        let gate = self.mgr.arena.body(frame).flags_c & evtchain::targets::CONTROL_VISIBLE_MASK;
        self.mgr.arena.ref_inc(frame);
        let control = self
            .mgr
            .arena
            .body(frame)
            .fdf_kind
            .as_deref()
            .and_then(glue_class_of_kind)
            .and_then(ctrlrt::Control::by_class)
            .map(Control::new);
        let mut control = control;
        if let Some(c) = control.as_mut() {
            c.frame = Some(frame);
        }
        let mut node = ControlNode {
            name: reg.name.to_string(),
            frame,
            control,
            observer: ObserverTable::new(TableInit::DEFAULT),
            gate,
            events: Vec::new(),
        };
        // 三步③：类别键分流（正路径 slot2(键,事件号,屏)——handler=屏；
        // 观察者表写入序内含 handler 引用计数++〔E-0115 写序〕，不另行 inc）。
        let outcome = observer::register_or_replace(
            &mut node.observer,
            &mut self.pool,
            &mut self.handlers,
            reg.channel.key(),
            reg.event,
            Some(screen_id),
        );
        let _ = outcome;
        node.events.push(reg.event);
        let count = node.observer.count;
        self.log.push(ActionEvent::Registered {
            screen: rt.index,
            name: reg.name.to_string(),
            event: reg.event,
            table_count: count,
        });
        rt.control_set.push(node);
    }

    fn register_direct(
        &mut self,
        rt: &mut ScreenRuntime,
        screen_frame: FrameId,
        reg: &EventRegistration,
    ) {
        // Direct：体内直发原语（无控件名查找）——挂屏帧自身观察者表
        //（handler 计数由表写入序承担）。
        let mut node = ControlNode {
            name: String::new(),
            frame: screen_frame,
            control: None,
            observer: ObserverTable::new(TableInit::DEFAULT),
            gate: 0,
            events: Vec::new(),
        };
        observer::register_or_replace(
            &mut node.observer,
            &mut self.pool,
            &mut self.handlers,
            reg.channel.key(),
            reg.event,
            Some(rt.screen_id),
        );
        node.events.push(reg.event);
        rt.direct.push(node);
    }
}
