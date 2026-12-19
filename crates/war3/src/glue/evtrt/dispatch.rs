//! 控制点火与 case 分发族：控件点击/fire、`dispatch_case` 主臂与各屏分发（`impl EventRuntime` 分文件承载）。

use super::*;

impl EventRuntime {
    /// 控件点击全链（E-0101④/E-0102⑤：激活→fire 守卫/计数→桶走查载荷覆写
    /// →屏槽3 分发→动作）。`name` 为 Named 通道控件名。
    pub fn click_control(&mut self, index: u8, name: &str) {
        // 槽7 激活（this≠全局活动控件：双侧通知三步）。
        let control_id = self
            .screens
            .get(index as usize)
            .and_then(|s| s.as_ref())
            .and_then(|rt| rt.node(name))
            .map(|n| n.frame.0);
        if let Some(id) = control_id {
            for call in evtchain::activate(&mut self.active, id) {
                self.log.push(ActionEvent::Activated(call));
            }
        }
        self.fire_control(index, name);
    }

    /// fire（E-0102⑤：守卫 this+8 门 → this+4 ++ → FUN_6f056340 走查
    /// （载荷覆写 event+8 先于回调）→ 计数 -- → 归零自删）。
    pub fn fire_control(&mut self, index: u8, name: &str) {
        let Some(rt) = self
            .screens
            .get_mut(index as usize)
            .and_then(|s| s.as_mut())
        else {
            return;
        };
        let Some(node) = rt.node_mut(name) else {
            return;
        };
        // 守卫：this+8（观察者真表宿主域）恒在场（注册过）→ 门开。
        let mut state = evtchain::ControlFireState {
            refcount: self.mgr.arena.body(node.frame).refcount,
            has_observer_table: true,
        };
        let mut ev = GlueEvent {
            key: targets::KEY_CONTROL,
            ..GlueEvent::default()
        };
        let calls_before = node.observer.calls.len();
        let mut script: VecDeque<observer::WalkOutcome> = VecDeque::new();
        let calls = evtchain::fire_chain(
            &mut state,
            &mut node.observer,
            &mut self.pool,
            &mut ev,
            &mut script,
        );
        for c in calls {
            self.log.push(ActionEvent::Fired(c));
        }
        // 观察者回调记录（载荷=case 号，回写先于回调——E-0115②）→ 屏槽3 分发
        //（先取载荷集，借还后分发）。
        let payloads: Vec<u32> = node.observer.calls[calls_before..]
            .iter()
            .filter_map(|c| match c {
                observer::Call::HandlerCallback(_, seen) => Some(*seen),
                _ => None,
            })
            .collect();
        // 计数回落回写（fire 守卫 this+4 --，evtchain 模型已改 state）。
        self.mgr.arena.body_mut(node.frame).refcount = state.refcount;
        let mut dispatched = ev.key;
        for seen in payloads {
            dispatched = seen;
            self.dispatch_case(index, seen, 0);
        }
        let _ = dispatched;
    }

    /// 屏槽3 case 分发→动作执行（[`cases`] 语义表只读消费；kind=事件结构
    /// +0x10 门控字段形状——case0x1c 分流输入）。
    pub fn dispatch_case(&mut self, index: u8, case: u32, kind: u32) {
        self.log.push(ActionEvent::Dispatched {
            screen: index,
            case,
        });
        match index {
            0 => self.dispatch_title(case),
            2 => self.dispatch_main_menu(case, kind),
            3 => self.dispatch_options(case, kind),
            4 => self.dispatch_single_player(case),
            // TeamSetup 槽3（E-0277② FUN_6f296bb0 11 case——
            // [`crate::glue::teamsetup::TeamSetupRt::fire_teamsetup`]；
            // payload=该 case 运行载荷〔+0x10/+0x14 域，双载荷 case 承主载荷〕）。
            19 => {
                if self.teamsetup.fire_teamsetup(case, kind).is_none() {
                    self.log.push(ActionEvent::Recorded {
                        screen: 19,
                        case,
                        handler_va: crate::glue::teamsetup::FN_TEAMSETUP_SLOT3,
                        note: "TeamSetup case 表外（11 case 定谳表之外）",
                    });
                }
            }
            // PlayerSlot 槽3（E-0277② FUN_6f296ae0 6 case；default=屏族转发壳
            // FUN_6f09b470 形状级；zero_selected=case2 +0x8f 门显式输入缺省
            // false 承载）。
            20 => {
                let _ = self.teamsetup.fire_playerslot(case, kind, false);
            }
            // Campaign BackButton 两跳返回链（w37 R3·E-0286b×E-0191×E-0270②）：
            // case0=FUN_6f2ec5e0→FUN_6f2ee7a0(-1)（mode 写 glue+0x3d8 双站+
            // 屏乐淡出〔媒体时长+0.2s〕+arm tag0x13）；tag0x13 到期→
            // FUN_6f2ce650 入口门 +0x3d8==-1 ⇒**拆卸支**（四派生帧隐+首帧
            // sprite 对+arm tag0x15）；tag0x15→FUN_6f2e4170 直切（参数=
            // (教程旗!=0)*2+4——目标公式归 route 域）。非返回路 0x13（战役
            // 场景装载）回落既有路由承载。
            7 if case == 0x00 || case == 0x13 => self.dispatch_campaign_back(case),
            // 扩屏十页（5..15）槽3：**路由执行面归 screenmgr**
            // （[`GlueMgr::route_case`]——E-0123/E-0125/E-0126/E-0118 写点表/
            // 直切族/离场旗/模式写/退场武装；既有分工：evtrt 登记形状、
            // screenmgr 路由）。表外 case → [`ActionEvent::Recorded`] 带真
            // handler VA（不冒充执行）。
            //
            // 2026-11-19 菜单资源管线窗接线：此前该域仅 Recorded，鼠标点击
            // 到 case 后无路由副作用（Cancel/返回不可用）——本臂把既有
            // [`crate::glue::screenmgr::ROUTE_SCREENS`] 路由表接入运行期分发。
            screen if crate::glue::screenmgr::ROUTE_SCREENS.contains(&screen) => {
                match self.mgr.route_case(screen, case) {
                    Ok(()) => println!(
                        "CASE-ROUTED screen={screen} case={case:#x} current={}",
                        self.mgr
                            .current
                            .map(|c| c.to_string())
                            .unwrap_or_else(|| "-".into())
                    ),
                    Err(crate::glue::screenmgr::RouteError::UnknownCase { .. }) => {
                        let (va, note) = cases_note(screen, case);
                        self.log.push(ActionEvent::Recorded {
                            screen,
                            case,
                            handler_va: va,
                            note,
                        });
                    }
                    Err(e) => {
                        println!("CASE-ROUTE-ERROR screen={screen} case={case:#x} detail={e:?}")
                    }
                }
            }
            screen => {
                let (va, note) = cases_note(screen, case);
                self.log.push(ActionEvent::Recorded {
                    screen,
                    case,
                    handler_va: va,
                    note,
                });
            }
        }
    }

    /// Campaign BackButton 两跳返回链（w37 R3：E-0286b callee×E-0191 入口门×
    /// E-0270② timer 回投）。
    ///
    /// - case0（BackButton）：`FUN_6f2ec5e0→FUN_6f2ee7a0(-1)`——mode −1 写
    ///   `glue+0x3d8` 双站（[Self::campaign_back_armed] 承载）+屏乐淡出
    ///   〔`FUN_6f3225f0`〔+0x3e0/+0x3e4〕×2——媒体时长域〕+arm tag 0x13
    ///   （媒体时长+0.2s；不建模墙钟=pump 步显式承载）。媒体时长源（E-0270 增补·
    ///   MENU-CAMPLOAD-EV 事实⑥，R514）：`[+0x3d4]`＝`SlidingDoors` 淡入淡出精灵
    ///   （`Campaign-Fade.mdx`）序列请求 {birth} 的返回时长——`menuflow` 切屏同步登记
    ///   `(7,0x13)`；未登记＝0.0→实效 0.2s 停摆前臂如实。
    /// - case0x13（tag 到期）：`FUN_6f2ce650` 入口门 `+0x3d8`——**−1⇒拆卸支**
    ///   （FUN_6f2e9790+FUN_6f2e9640+四派生帧 vt+0xd0 隐+首帧 sprite 对+
    ///   arm tag 0x15+FUN_6f186d40(1)——形状级登记）；非 −1（战役场景装载
    ///   OpenCinematic/Mission0/背景三支）=[`Self::dispatch_campaign_scenario_load`]
    ///   （门读数=显式输入 [`EventRuntime::campaign_scenario_pending`]；
    ///   无待决域语境=回落既有路由承载）。
    /// - tag0x15 到期→case0x15=FUN_6f2e4170 直切（目标公式
    ///   `(教程旗!=0)*2+4`——route 域 [`crate::glue::screenmgr::GlueMgr::
    ///   route_case`] 消费）。
    fn dispatch_campaign_back(&mut self, case: u32) {
        match case {
            0x00 => {
                self.campaign_back_armed = true;
                let media_dur = self.timer_media_duration(7, 0x13);
                self.arm_case_timer_013(
                    7,
                    cases::skirmish::campaign_back::CALLEE,
                    media_dur,
                    self.timer_clock_secs,
                );
                self.log.push(ActionEvent::Recorded {
                    screen: 7,
                    case,
                    handler_va: 0,
                    note: "BackButton→FUN_6f2ee7a0(-1)：mode 写 glue+0x3d8 双站+屏乐淡出〔媒体时长+0.2s〕+arm tag0x13（e0286b）",
                });
            }
            0x13 if self.campaign_back_armed => {
                // 拆卸支（E-0191 入口门 −1 分支）——清 mode 域+arm 0x15。
                self.campaign_back_armed = false;
                let media_dur = self.timer_media_duration(7, 0x15);
                self.arm_case_timer(
                    7,
                    0x15,
                    cases::skirmish::campaign_back::MISSION_GATE,
                    media_dur,
                    self.timer_clock_secs,
                );
                self.log.push(ActionEvent::Recorded {
                    screen: 7,
                    case,
                    handler_va: cases::skirmish::campaign_back::MISSION_GATE,
                    note: "拆卸支（+0x3d8==-1）：四派生帧隐+首帧 sprite 对+arm tag0x15（E-0191）",
                });
            }
            0x13 => {
                // 非返回路（+0x3d8 驻留 mode≠−1）：E-0191 `FUN_6f2ce650` 已证
                // 三支——门读数=显式输入 [Self::campaign_scenario_pending]；
                // 无待决域语境=回落既有路由承载（形状级不冒充装载）。
                self.dispatch_campaign_scenario_load(case);
            }
            _ => unreachable!("守卫臂只放行 0x00/0x13"),
        }
    }

    /// Campaign 场景装载分派（case `0x13` 到期、mode≠−1——E-0191 事实①
    /// `FUN_6f2ce650` 非返回域三支；C-CAMP013-1 契约）。
    ///
    /// 门序（raw 直译，[`CampaignScenarioPending::resolve_branches`]）：
    /// - OpenCinematic 支（`mode∉{-3,-2}` ∧ 在节 ∧ bit60 未播）命中即终局
    ///   （raw `goto END`，Mission0 门不再咨询）；
    /// - Mission0 支（bit59）：离场旗全清 `mgr.leave_flag |= 0xffff`（raw
    ///   `_DAT_6fb662e8 |= 0xffff`，先于 bit59 清——进度位清=消费侧写序）
    ///   +装载请求（`load_ok=false`=raw `FUN_6f2afa40` 返 0 落穿背景支）；
    /// - 背景装配支（兜底）：arm tag 0x14（raw `FUN_6f7c0480(媒体,0x14,…)`；
    ///   `(7,0x14)` 媒体时长源＝`[+0x3d4]` 淡入淡出精灵进任务尾请求 {death} 的返回时长
    ///   （R514 `menuflow` 切屏同步登记）；未登记→0.0→[`Self::arm_case_timer`] 停摆臂如实
    ///   承载）；`−3∧¬custom_w3f_parsed`=装配跳过门（Recorded 登记）。
    ///
    /// 进度位/难度回写/背景选站/待接装载请求=消费侧写序
    /// （[`crate::menuflow::campaign::apply_scenario_branches`]）。pending 不
    /// 消费（+0x3d8 域驻留——E-0191 raw 无该域写站）。
    fn dispatch_campaign_scenario_load(&mut self, case: u32) {
        let Some(pending) = self.campaign_scenario_pending.clone() else {
            // 无已证写站语境：回落既有路由承载（既有分工：evtrt 登记形状、
            // screenmgr 路由——0x13 无路由执行行，落 Recorded 登记）。
            self.route_extended_case(7, case);
            return;
        };
        let branches = pending.resolve_branches();
        if branches.is_empty() {
            // 自定义 −3 解析失败门：整段背景装配跳过（raw if 门不满足→直落
            // FUN_6f1bbd70 尾）。
            self.log.push(ActionEvent::Recorded {
                screen: 7,
                case,
                handler_va: cases::skirmish::campaign_back::MISSION_GATE,
                note: "场景装载门（−3）：FUN_6f76dd60 解析失败=背景装配整段跳过（E-0191 raw）",
            });
            return;
        }
        for branch in branches {
            match &branch {
                CampaignScenarioBranch::Mission0 { load_ok, .. } => {
                    // Mission0 支体首站（raw `_DAT_6fb662e8 |= 0xffff`——离场旗
                    // 全清，先于 bit59 清/装载；LEAVE_FLAG_CASES 全清档）。
                    self.mgr.leave_flag |= 0xffff;
                    // 装载失败路尾（E-0147：弹窗 0x200＋|=0xffff＋FUN_6f2e2690
                    // ——mode≥0 域走 else 分支再布防 tag 0x13 @0.001s）。
                    if !*load_ok {
                        self.arm_case_timer(
                            7,
                            0x13,
                            FN_CAMPAIGN_ENTRY_FOLLOWUP,
                            CAMPAIGN_ENTRY_ARM_DELAY_SECS,
                            self.timer_clock_secs,
                        );
                    }
                }
                CampaignScenarioBranch::Background { .. } => {
                    // 背景装配支尾 arm tag 0x14（媒体时长源 R514 接入；未登记=停摆臂如实）。
                    let media = self.timer_media_duration(7, 0x14);
                    self.arm_case_timer(
                        7,
                        0x14,
                        cases::skirmish::campaign_back::MISSION_GATE,
                        media,
                        self.timer_clock_secs,
                    );
                }
                CampaignScenarioBranch::OpenCinematic { .. } => {}
            }
            self.log.push(ActionEvent::CampaignScenarioLoad {
                mode: pending.mode,
                branch,
            });
        }
    }

    /// 扩屏路由回落（ROUTE_SCREENS 域同体——[Self::dispatch_case] 主臂逻辑
    /// 复用；w37 R3 抽出供 case0x13 非返回支复用）。
    fn route_extended_case(&mut self, screen: u8, case: u32) {
        match self.mgr.route_case(screen, case) {
            Ok(()) => println!(
                "CASE-ROUTED screen={screen} case={case:#x} current={}",
                self.mgr
                    .current
                    .map(|c| c.to_string())
                    .unwrap_or_else(|| "-".into())
            ),
            Err(crate::glue::screenmgr::RouteError::UnknownCase { .. }) => {
                let (va, note) = cases_note(screen, case);
                self.log.push(ActionEvent::Recorded {
                    screen,
                    case,
                    handler_va: va,
                    note,
                });
            }
            Err(e) => println!("CASE-ROUTE-ERROR screen={screen} case={case:#x} detail={e:?}"),
        }
    }

    /// Title 槽3：无 switch，单事件 1→SetScreen（E-0126 事实⑩/E-0063 常量点
    /// 0x6f2d30d1→2）。
    fn dispatch_title(&mut self, case: u32) {
        if case == 1 {
            self.mgr.set_ready();
            if self.mgr.screen(2).is_none() {
                // 屏未构建：切屏要求在场（模型两步承载——构建归集成装配面）。
                self.log.push(ActionEvent::Recorded {
                    screen: 0,
                    case,
                    handler_va: 0x6f2d_30c0,
                    note: "Title case1→SetScreen(2)；屏未在场（装配面）",
                });
                return;
            }
            let from = self.mgr.current;
            if self.mgr.switch_screen(2).is_ok() {
                self.log.push(ActionEvent::ScreenSwitched { from, to: 2 });
            }
            return;
        }
        self.log.push(ActionEvent::Recorded {
            screen: 0,
            case,
            handler_va: 0x6f2d_30c0,
            note: "Title 无 switch（E-0126⑩）",
        });
    }

    /// MainMenu 槽3（E-0114/E-0121 34 case；执行面=切屏族/退场形状，余登记）。
    fn dispatch_main_menu(&mut self, case: u32, kind: u32) {
        match case {
            0x00 => {
                self.log.push(ActionEvent::DelayedWrite {
                    screen: 2,
                    value: 4,
                });
                let _ = self.mgr.request_delayed_main_menu(4);
            }
            // BN 连接初始化（E-0121 raw 摘要 A 节 case1 行【定】：FUN_6f2c8120 =
            // vt+0x148 查询 + BNET_CONNECT_INIT 串 + 网关格式化 + 注册链
            // FUN_6f30eda0/6f30e610 + **SUSPEND|=1** + FUN_6f09c700——后续
            // case 0x1b/0x1f 状态机驱动）。已证执行面=SUSPEND 置位
            // （[`ActionEvent::SuspendSet`] 档注「case0x01 BN 初始化等置位」）；
            // 串/注册链/FUN_6f09c700 形状级沿留（Recorded 登记）。
            // E-0341 增补 EV22 事实E22-① 体级贯通：2c8120 体首
            // `FUN_6f2f0470("BNET_CONNECT_INIT")`→尾 `FUN_6f30e610()`（tag 装载
            // 指令起点 `0x6f2c81e1` mov ecx,'BNET'＝E-0271 十站表 BNET×1，E8 调站
            // `0x6f2c81e6`）→840080 工厂→846f30 ctor（vft 写站 `0x6f846f70`＝
            // `Net::NetProviderBNET::vftable 0x6fa67580`）→尾 `83fa50` slot3
            // 分派＝唯一静态 UI 站（E21-⑤ Pending 撤销＝静态面闭；运行期触发序
            // 归他机）——详 [`crate::glue::lansession`] PROVIDER_BNET doc。
            0x01 => {
                // BN init 两支接线（E-0273 事实④·2026-12-19 R498 续棒）：
                // init 体 FUN_6f2c8120＝vt+0x148 查询→FUN_6f2c07c0+FUN_6f2ebbd0
                // 读数（[`EventRuntime::bn_gateway_index` 显式输入·缺省 -1＝
                // menuflow 菜单相位无网关档案承载声明）——==-1 支＝缺省网关串
                // `"%s.WAR3.battle.net;%s"` 构造（**续链未转录**·形状级）；
                // else 支＝ConnectInit：选中 realm 解析→FUN_6f2f0470
                // ("BNET_CONNECT_INIT")（E-0341 tag 装载站 0x6f2c81e1∈本臂）→
                // 会话生成尾 FUN_6f30eda0+FUN_6f30e610＝[`LanSession::generate`]
                // 同原语域（PROVIDER_BNET tag 装载·E-0271 十站表 BNET×1）→
                // 对话框栈 push（FUN_6f2b3110·callers 五站含 BN init）→
                // SUSPEND|=1→FUN_6f09c700（形状级）。失败投递 {5}→case 0x15
                // （FUN_6f2fda50 送达原语·泵异步性同步内联合成注记同 case3）。
                use crate::glue::bnet_state::{bn_init_case, BnInitOutcome};
                match bn_init_case(self.bn_gateway_index) {
                    BnInitOutcome::DefaultGateway => {
                        self.mgr.set_suspend();
                        self.log.push(ActionEvent::SuspendSet);
                        self.log.push(ActionEvent::Recorded {
                            screen: 2,
                            case,
                            handler_va: 0x6f2c_8120,
                            note: "BN init ==-1 支：缺省网关串 \"%s.WAR3.battle.net;%s\" 构造；续链未转录（E-0273 事实④）",
                        });
                    }
                    BnInitOutcome::ConnectInit { realm_index } => {
                        // 事实④序：会话生成尾→对话框 push→SUSPEND|=1→尾站。
                        let gen = self.lan_session.generate(self.lan_gate);
                        let attached = matches!(
                            gen,
                            crate::glue::lansession::SessionGenOutcome::Attached { .. }
                        );
                        self.log.push(ActionEvent::LanSessionGen { attached });
                        let (depth, first_entry) = self.mgr.push_main_menu_dialog_stack();
                        self.log.push(ActionEvent::DialogStackPushed {
                            screen: 2,
                            depth,
                            first_entry,
                        });
                        self.mgr.set_suspend();
                        self.log.push(ActionEvent::SuspendSet);
                        let _ = realm_index; // 读数＝EventRuntime::bn_gateway_index 域透传（审计读域）
                        self.log.push(ActionEvent::Recorded {
                            screen: 2,
                            case,
                            handler_va: 0x6f2c_8120,
                            note: "BN init ConnectInit：BNET_CONNECT_INIT→会话生成（ LanSessionGen 行载 attached）→对话框栈 push→SUSPEND|=1；FUN_6f09c700 形状级（E-0273 事实④·E-0341 join）",
                        });
                        if let crate::glue::lansession::SessionGenOutcome::FailedDelivered(d) = gen
                        {
                            self.log.push(ActionEvent::NetEventDelivered {
                                screen: 2,
                                case: d.target_case,
                                kind: d.payload[0],
                            });
                            self.dispatch_case(2, d.target_case, d.payload[0]);
                        }
                    }
                }
            }
            0x04 => {
                self.log.push(ActionEvent::DelayedWrite {
                    screen: 2,
                    value: 3,
                });
                let _ = self.mgr.request_delayed_main_menu(3);
            }
            // LAN 面板事件通道（E-0271① 三段体终态——E-0114 未决③ 闭）：
            // ① FUN_6f2b3110 对话框栈 push（+0x4c4 深度++；首入清离场旗
            //    bit0〔执行〕+FUN_6f7c0f10/FUN_6f7c0c20(0)/FUN_6f09dd80
            //    〔形状级〕）；
            // ② FUN_6f30eda0(this,0) 观察者注册 thin（通用，形状级）；
            // ③ FUN_6f30e610 LAN 会话生成体（[`crate::glue::lansession`]
            //    最小模型）：FUN_6f840080 门语义未证（E-0271 未决③）——
            //    outcome=显式输入 [`EventRuntime::lan_gate`]；失败支
            //    FUN_6f2fda50(1,{5},1) 投递→网络泵→MM case0x15 kind=5
            //    （同步内联合成=泵异步性承载注记；成功支=挂接+下载回调对，
            //    后继事件族由网络域投递——逐消息映射=P3 Pending）。
            0x03 => {
                let (depth, first_entry) = self.mgr.push_main_menu_dialog_stack();
                self.log.push(ActionEvent::DialogStackPushed {
                    screen: 2,
                    depth,
                    first_entry,
                });
                if first_entry {
                    self.log.push(ActionEvent::Recorded {
                        screen: 2,
                        case,
                        handler_va: crate::glue::lansession::FN_MM_LAN_CASE3,
                        note: "首入清离场旗 bit0（已执行）+FUN_6f7c0f10/FUN_6f7c0c20(0)/FUN_6f09dd80+注册 thin FUN_6f30eda0(0)（形状级）",
                    });
                }
                let outcome = self.lan_session.generate(self.lan_gate);
                let attached = matches!(
                    outcome,
                    crate::glue::lansession::SessionGenOutcome::Attached { .. }
                );
                self.log.push(ActionEvent::LanSessionGen { attached });
                if let crate::glue::lansession::SessionGenOutcome::FailedDelivered(d) = outcome {
                    self.log.push(ActionEvent::NetEventDelivered {
                        screen: 2,
                        case: d.target_case,
                        kind: d.payload[0],
                    });
                    self.dispatch_case(2, d.target_case, d.payload[0]);
                }
            }
            0x16 => {
                // 卸载+全局切屏请求 2+延迟切屏 1（开始游戏装载路；E-0121 A）。
                self.mgr.write_global_request(2);
                self.log.push(ActionEvent::DelayedWrite {
                    screen: 2,
                    value: 1,
                });
                let _ = self.mgr.request_delayed_main_menu(1);
            }
            0x19 => {
                let from = self.mgr.current;
                if self.mgr.consume_delayed_main_menu().is_ok() {
                    let to = self.mgr.current;
                    if let Some(to) = to {
                        self.log.push(ActionEvent::ScreenSwitched { from, to });
                    }
                }
            }
            // 关闭一个对话框（E-0121 A 节 case0x1a：`+0x4c4--`——
            // [`GlueMgr::push_main_menu_dialog_stack`] 的对偶；case0xf 落穿
            // 入此）。
            0x1a => {
                self.mgr.pop_main_menu_dialog_stack();
                let (va, note) = cases_note(2, 0x1a);
                self.log.push(ActionEvent::Recorded {
                    screen: 2,
                    case: 0x1a,
                    handler_va: va,
                    note,
                });
            }
            0x0c | 0x0d => {
                self.log.push(ActionEvent::ExitRequested {
                    va: targets::EXIT_CHAIN,
                });
            }
            // kind 分流（E-0114/E-0121 case0x15 行 + E-0271① 后继链：
            // 注销×2〔形状级〕+`kind==1`→注册支；`0/5/其他`→取串 0x100+
            // FUN_6f29e8f0 回退——**kind=event+0x14 域**，LAN 失败投递 {5}
            // 落此）。弹窗请求=[`GlueMgr::request_popup`]（popupface 站点
            // buffer 0x100）；显示链沿留（DISPLAY_UI_RESIDUALS）。
            0x15 => {
                if kind == 1 {
                    self.log.push(ActionEvent::Recorded {
                        screen: 2,
                        case,
                        handler_va: 0x6f2d_3c80,
                        note: "kind==1 注册支（形状级；E-0121 A 节）",
                    });
                } else {
                    let _ = self.mgr.request_popup(2, Some(0x15));
                    self.log.push(ActionEvent::Recorded {
                        screen: 2,
                        case,
                        handler_va: 0x6f2d_3c80,
                        note: "kind 0/5/其他：取串 0x100+FUN_6f29e8f0 回退（popupface 站点在案）",
                    });
                }
            }
            0x1c if kind == 1 => {
                self.log.push(ActionEvent::DelayedWrite {
                    screen: 2,
                    value: 8,
                });
                let _ = self.mgr.request_delayed_main_menu(8);
            }
            // RealmSelect 子面显隐（E-0114 case 0xe/0xf 内联块＋E-0166 槽55 初始
            // 隐——[`crate::glue::evtrt::realmselect`]）：0xe＝`[EDI+0x220]` 槽53
            // 显示＋音频描述符 tag 0x1a；0xf＝对话框栈容器 resize
            // （`FUN_6f2e5ae0(+0x4b4−1)`，形状级）＋槽52 隐藏＋`+0x4ac==0` 落穿
            // case 0x1a（沿留）。
            0x0e | 0x0f => {
                let visible = case == 0x0e;
                match self.realm_select_visibility(case) {
                    Ok(Some(_)) => {}
                    Ok(None) => unreachable!("0x0e/0x0f 恒有可见性"),
                    Err(_) => {
                        self.log.push(ActionEvent::Recorded {
                            screen: 2,
                            case,
                            handler_va: if visible {
                                realmselect::realm_va::SHOW_CALL_SITE
                            } else {
                                realmselect::realm_va::HIDE_CALL_SITE
                            },
                            note: "RealmSelect 帧缺席（结构化拒绝；槽53/槽52 调用未执行）",
                        });
                        return;
                    }
                }
                if visible {
                    self.log.push(ActionEvent::AudioCall {
                        va: realmselect::realm_va::ENTER_DESC_VA,
                        arg: 0x1a,
                    });
                } else {
                    self.log.push(ActionEvent::Recorded {
                        screen: 2,
                        case,
                        handler_va: 0x6f2e_5ae0,
                        note: "对话框栈容器 resize(+0x4b4−1)＋+0x4ac==0 落穿 case 0x1a（形状级沿留；槽52 隐藏已执行）",
                    });
                }
            }
            // 观看最近回放（E-0277① 定谳：FUN_6f2da7f0 门序链——
            // Ordinal_503 "Replay\LastReplay.w3g"→FUN_6f30eab0 门→双门→
            // +0x254 名拷+三槽域初始化（+0x358/+0x35c/+0x360=1）→版本门
            // {0x1b,0x17ab}→FUN_6f2b2480 Confirm 模态建链；QR/Confirm=
            // **模态创建族非 SetScreen 描述符路径**，17..23 对话框族不经
            // SetScreen 入场（0x11 哨兵命名空间与屏枚举零冲突））。
            // 门读数=显式输入 [`EventRuntime::watch_replay_gates`]。
            0x08 => {
                let (outcome, _steps) =
                    crate::glue::qrmodal::watch_last_replay(&self.watch_replay_gates);
                let built = matches!(
                    outcome,
                    crate::glue::qrmodal::WatchReplayOutcome::ConfirmChainBuilt
                );
                self.log.push(ActionEvent::WatchReplayRun {
                    built_confirm: built,
                });
                self.log.push(ActionEvent::Recorded {
                    screen: 2,
                    case,
                    handler_va: crate::glue::qrmodal::FN_WATCH_LAST_REPLAY,
                    note: "观看最近回放：门序链已建模（qrmodal）；Confirm 建链=门读显式输入",
                });
            }
            other => {
                let (va, note) = cases_note(2, other);
                self.log.push(ActionEvent::Recorded {
                    screen: 2,
                    case: other,
                    handler_va: va,
                    note,
                });
            }
        }
    }

    /// OptionsMenu 槽3（E-0120/E-0121 24 case；OK/Cancel 反转定案执行）。
    fn dispatch_options(&mut self, case: u32, kind: u32) {
        match case {
            0x00 | 0x01 | 0x02 => {
                self.log.push(ActionEvent::TabSwitched { tab: case });
                self.log.push(ActionEvent::AudioCall {
                    va: targets::AUDIO_APPLY,
                    arg: 0,
                });
                // E-0167①② 三段切换序（前缀 OKButton 显示→淡出→0xf/0x12/0x11）。
                self.tab_seq.select(case as u8);
            }
            0x03 => self.options_ok(),
            0x04 => self.options_cancel(),
            0x16 => {
                let from = self.mgr.current;
                if self.mgr.consume_delayed_options().is_ok() {
                    if let Some(to) = self.mgr.current {
                        self.log.push(ActionEvent::ScreenSwitched { from, to });
                    }
                }
            }
            // 直发族复选/滑值（E-0121④ 写集；值源=控件态 ok_values）。
            //
            // case 体直证（raw e116a，w37 判读收口=未决②裁决）：
            // `FUN_6f023310(id, 控件读数)`——**编辑即运行期应用**，零注册表
            // 写/零落盘（落盘归 OK 写集；通道入口显式写值/鼠标入口
            // [`EventRuntime::options_control_click`] 已翻转）。
            0x06 | 0x07 | 0x08 | 0x09 | 0x0b | 0x0c => {
                let id = match case {
                    0x06 => 0x1a,
                    0x07 => 0x1b,
                    0x08 => 0x1c,
                    0x09 => 0x1d,
                    0x0b => 0x1e,
                    _ => 5,
                };
                let _ = kind;
                if let Some(v) = self.ok_values.get(&id).copied() {
                    self.apply_pref_only(id, v);
                }
            }
            // case0x0e=TextureQualityMenu 档位派生（FUN_6f298fe0 体级，w37
            // 判读收口=未决④销案）：档位（=偏好 8 控件态）→{9 miplevel,
            // 10 texcolordepth} 派生应用；档外 no-op（handler 返 1 形）。
            0x0e => {
                let (_, src, id_a, id_b) = optsedit::OPTIONS_EDIT_DERIVE;
                if let Some(sel) = self.ok_values.get(&src).copied() {
                    if let Some((va, vb)) = optsedit::texquality_derive(sel) {
                        self.apply_pref_only(id_a, va);
                        self.apply_pref_only(id_b, vb);
                    }
                }
            }
            // tab 三段切换序的 CEventTimer 相位回投（E-0167 事实②：相位即
            // slot3 case——淡出 tag0xf 到期→case 0xf 隐旧+布防 0x12→
            // case 0x12 thunk id2+布防 0x11→case 0x11 显新+入场 tag0x10；
            // E-0170① 到期 thunk→obj 槽3 &CKeyEvent{+8=tag} 定案：**tag 即
            // case 号**）。消费面=[`OptionsTabs::timer`] 既有相位机。
            0x0f | 0x11 | 0x12 => {
                self.tab_seq.timer(case);
            }
            // SUSPEND|=1（E-0121 raw 摘要 A/B 节【定】：case 0x10/0x14 共体
            // inline「SUSPEND|=1; return 1」——FALLTHROUGH_OPTIONS_MENU
            // (0x10→0x11) 表记录分发结构；0x11 相位续跑按「return 1」口径
            // 不自动执行，沿留注记）。
            0x10 | 0x14 => {
                self.mgr.set_suspend();
                self.log.push(ActionEvent::SuspendSet);
            }
            other => {
                let (va, note) = cases_note(3, other);
                self.log.push(ActionEvent::Recorded {
                    screen: 3,
                    case: other,
                    handler_va: va,
                    note,
                });
            }
        }
    }

    /// SinglePlayer 槽3（E-0122：五模式选择族+0x1a 退场路；余登记）。
    ///
    /// 导航路由面（本刀收口）：五模式钮/Cancel → [`ActionEvent::ModeSelected`]
    /// + **模式字段写** `this+0x2c0=id`（[`GlueMgr::request_mode_select`]，
    /// FUN_6f2e4580 体级定案）；case 0x1a → 离场旗标 `|=1` +
    /// `SetScreen([esi+0x2c0])`（[`GlueMgr::consume_delayed_single_player`]，
    /// E-0063 CALLERS host 0x6f2d2a80 行）——模式 id 即目标屏枚举（E-0122
    /// 未决① 机械闭合，见 [`GlueMgr::request_mode_select`] 档注）。
    /// **case 0x1a 触发源定谳（E-0270③，E-0122⑤ 闭）**：case0x15/0x16 过渡
    /// 布防体 arm CEventTimer tag 0x1a，到期经 E-0170 泵回投槽3（tag 即
    /// case 号）——本面 0x14/0x15/0x16 布防臂 + [`EventRuntime::pump_case_timers`]
    /// 泵承载；入场布防=[`EventRuntime::arm_single_player_entry`]（分发时序
    /// 未证①注记）。
    ///
    /// **点击边沿重布防（E-0270③ 消费链的运行期承载）**：消费链「模式钮
    /// 点击→（已布防的 tag 0x1a 到期）→case0x1a→SetScreen([+0x2c0])」要求
    /// 点击时有一颗 0x1a 在防；入场那颗在媒体时长（0.666s）后即到期消费
    /// （字段未写=FieldUnset 跳过），用户此后点击若无重布防则永不切屏
    /// （屏 4 无退出路径——2026-12-04 用户实测「单人模式进去出不来」）。
    /// 点击后是否重布防=E-0270 未决①（运行期语义沿留）——本面按工程承载
    /// 声明补齐：以 case0x16 布防体（FUN_6f2c8d60，与入场直达承载同款）
    /// 重布防，delay=`timer_media_duration(4, 0x1a)`（TopRight `{7,1}`
    /// Death 真实媒体时长；同 (4,0x1a) 拆旧替换=FUN_6f7c0420，媒体缺席=
    /// 停摆臂不建柄）。
    fn dispatch_single_player(&mut self, case: u32) {
        match case {
            0x00..=0x04 => {
                let id = match case {
                    0 => 7,
                    1 => 0xe,
                    2 => 0xd,
                    3 => 5,
                    _ => 6,
                };
                self.log.push(ActionEvent::ModeSelected { id });
                self.log.push(ActionEvent::DelayedWrite {
                    screen: 4,
                    value: id,
                });
                let _ = self.mgr.request_mode_select(id);
                self.arm_mode_transition();
            }
            0x06 => {
                self.log.push(ActionEvent::AudioCall {
                    va: targets::CLICK_SOUND,
                    arg: 0,
                });
                self.log.push(ActionEvent::ModeSelected { id: 2 });
                self.log.push(ActionEvent::DelayedWrite {
                    screen: 4,
                    value: 2,
                });
                let _ = self.mgr.request_mode_select(2);
                self.arm_mode_transition();
            }
            // 过渡/退场布防体（E-0270 事实③勘正 E-0122⑤ 触发源定谳：case0x15
            // （FUN_6f2c8e30）隐藏 +0x2b8 后 arm tag 0x1a；case0x16
            // （FUN_6f2c8d60）隐藏 +0x2b8/+0x290 双对象后同式布防 0x1a；
            // case0x14（FUN_6f2d94a0）退场侧 arm tag 0x1b。隐藏对象步骤=
            // 子面板视觉面（形状级 Recorded）；**布防=可执行**（tag 0x1a 到期
            // →case0x1a→SetScreen([+0x2c0])——五模式屏切换的触发机构）。
            0x14 => {
                self.log.push(ActionEvent::Recorded {
                    screen: 4,
                    case,
                    handler_va: cases::SP_ARM_014_HANDLER,
                    note: "退场侧：隐藏 this+0x290（形状级）；布防 tag 0x1b（E-0270③）",
                });
                let dur = self.timer_media_duration(4, 0x1b);
                self.arm_case_timer(
                    4,
                    0x1b,
                    cases::SP_ARM_014_HANDLER,
                    dur,
                    self.timer_clock_secs,
                );
            }
            0x15 => {
                self.log.push(ActionEvent::Recorded {
                    screen: 4,
                    case,
                    handler_va: cases::SP_ARM_015_HANDLER,
                    note: "过渡布防体：隐藏 this+0x2b8（形状级）；FUN_6f2e9660(2,0,0,0) 查时长（E-0270③）",
                });
                let dur = self.timer_media_duration(4, cases::SP_EXIT_CASE);
                self.arm_case_timer(
                    4,
                    cases::SP_EXIT_CASE,
                    cases::SP_ARM_015_HANDLER,
                    dur,
                    self.timer_clock_secs,
                );
            }
            0x16 => {
                self.log.push(ActionEvent::Recorded {
                    screen: 4,
                    case,
                    handler_va: cases::SP_ARM_016_HANDLER,
                    note:
                        "过渡布防体：隐藏 +0x2b8/+0x290 双对象（形状级）；同式布防 0x1a（E-0270③）",
                });
                let dur = self.timer_media_duration(4, cases::SP_EXIT_CASE);
                self.arm_case_timer(
                    4,
                    cases::SP_EXIT_CASE,
                    cases::SP_ARM_016_HANDLER,
                    dur,
                    self.timer_clock_secs,
                );
            }
            cases::SP_EXIT_CASE => {
                let from = self.mgr.current;
                match self.mgr.consume_delayed_single_player() {
                    Ok(()) => {
                        if let Some(to) = self.mgr.current {
                            self.log.push(ActionEvent::ScreenSwitched { from, to });
                        }
                    }
                    Err(crate::glue::screenmgr::BuildError::FieldUnset { field, .. }) => {
                        // 模式字段未写：构造初值未证（不猜 SetScreen(0) 形）。
                        self.log.push(ActionEvent::Recorded {
                            screen: 4,
                            case,
                            handler_va: cases::FN_SETSCREEN,
                            note: "SP case0x1a：模式字段 +0x2c0 未写（构造初值未证，结构化跳过）",
                        });
                        let _ = field;
                    }
                    Err(crate::glue::screenmgr::BuildError::UnimplementedScreen(i)) => {
                        // 目标屏（或本屏）未构建——支持域门结构化透传。
                        self.log.push(ActionEvent::Recorded {
                            screen: 4,
                            case,
                            handler_va: cases::FN_SETSCREEN,
                            note: "SP case0x1a：SetScreen 目标屏未构建/未扩（装配面门）",
                        });
                        let _ = i;
                    }
                    Err(other) => {
                        let _ = other;
                        unreachable!(
                            "consume_delayed_single_player 只出 FieldUnset/UnimplementedScreen"
                        );
                    }
                }
            }
            other => {
                let (va, note) = cases_note(4, other);
                self.log.push(ActionEvent::Recorded {
                    screen: 4,
                    case: other,
                    handler_va: va,
                    note,
                });
            }
        }
    }
}
