//! MenuRuntime·批尾泵（延迟写→切屏/退出链/偏好落盘）/LAN 错误弹窗/档案板泵（`impl MenuRuntime` 分文件承载，
//! 2026-12-11 自 `runtime.rs` 外移）。

use super::*;

impl MenuRuntime {
    /// 批尾 pump（E-0121 case0x19/0x16 的「SetScreen([字段])」步——经音频
    /// 过渡入口承载；边沿=本批 DelayedWrite 事件；`==1` Loading 跳过与
    /// `==0xf` BN Gateways 沿既有 consume 面）。
    ///
    /// 追加边沿（E-0270⑤ 墙钟升级）：
    /// - **定时器泵**（E-0270②③⑤/E-0170）：以当前墙钟 `self.rt.timer_clock_secs`
    ///   仅派发 `deadline <= now` 的已到期条目，未到期原样保留（不再按泵批计数强制到期）；
    /// - `ExitRequested`（MM case0xc/0xd 退出链，E-0114②）→ `exit_requested=true`
    ///   （进程退出承载见 menuflow 档头工程声明）；
    /// - `PrefWritten`（Options OK 写集，E-0121④）→ 写集落盘边沿
    ///   （E-0032/E-0036 save 面，后端=MenuPrefsStore）。
    /// 批尾泵批前水位对单一源：`(ActionEvent 流 rt.log 长度, ScreenEvent 流
    /// mgr.log 长度)`。所有 `pump_batch` 调用方在 dispatch 前经此取对——两本
    /// 日志独立计数、长度互不蕴含，禁止单水位跨日志复用（2026-12-11 选项屏
    /// 点击越界 panic 实录：range start 526 > len 385）。
    pub(in crate::menuflow) fn batch_mark(&self) -> (usize, usize) {
        (self.rt.log.len(), self.rt.mgr.log.len())
    }

    pub(in crate::menuflow) fn pump_batch(&mut self, batch_cur: Option<u8>, mark: (usize, usize)) {
        // 双水位解构：`since`=ActionEvent 流（rt.log）批前水位，沿既有批内
        // 边沿语义；`mgr_since`=ScreenEvent 流（mgr.log）批前水位——下方
        // LoadEntryRequested 消费块专用（mgr.log 从不截短，只是 ActionEvent
        // 增长更快；修复前拿 rt.log 水位切 mgr.log，选项屏任一
        // DelayedWrite 按钮点击即 range-start 越界 panic，2026-12-11 实录
        // 526>385／658>375）。
        let (since, mgr_since) = mark;
        // 定时器到期回投先行（仅派发 deadline <= 当前墙钟的条目）。
        let now_secs = self.rt.timer_clock_secs;
        let timer_since = self.rt.log.len();
        self.rt.pump_case_timers(now_secs);
        self.sync_audio_category(since);
        let mut timer_switched_targets = Vec::new();
        for e in &self.rt.log[timer_since..] {
            match e {
                ActionEvent::TimerExpired { screen, tag } => println!(
                    "TIMER-EXPIRED screen={screen} tag={tag:#x} now={now_secs:.3}s (E-0170×E-0270⑤ 墙钟到期回投——tag 即 case 号)"
                ),
                ActionEvent::ScreenSwitched { from, to } => {
                    println!("TIMER-SWITCHED from={} to={}", opt_u8(*from), to);
                    timer_switched_targets.push(*to);
                }
                _ => {}
            }
        }
        for to in timer_switched_targets {
            self.sync_timer_media_for_screen(to);
        }
        // 定时器切换已以 TIMER-SWITCHED 行承载——不计入 INTERNAL-SWITCH 边沿。
        let mut switched = self.rt.log[timer_since..]
            .iter()
            .any(|e| matches!(e, ActionEvent::ScreenSwitched { .. }));

        // E-0126 ScoreScreenOkButton case 0xd reaches FUN_6f2e2790 (E-0177 return to glue).
        if batch_cur == Some(crate::glue::ingame::screen::SCORE_SCREEN as u8)
            && self.rt.mgr.log[mgr_since..].iter().any(|event| {
                matches!(
                    event,
                    ScreenEvent::Ext(ExtEvent::ExitSentinelWritten { screen: 12, .. })
                )
            })
        {
            self.switch_with_audio(
                crate::glue::ingame::screen::MAIN_MENU as u8,
                "match-score-exit",
            );
            switched = true;
        }

        // E-0323 C1：MainMenu case 0x03 本地 `'TCPN'` 挂接成功（FUN_6f840080('TCPN')==1）→
        // 自动投递 0x40090064 kind=1 → MainMenu case 0x1c → DelayedWrite(2, 8) → 切屏 8 LMJoin。
        if self.rt.log[since..]
            .iter()
            .any(|e| matches!(e, ActionEvent::LanSessionGen { attached: true }))
            && !self.rt.log[since..].iter().any(|e| {
                matches!(
                    e,
                    ActionEvent::Dispatched {
                        screen: 2,
                        case: 0x1c
                    }
                )
            })
        {
            self.rt.log.push(ActionEvent::NetEventDelivered {
                screen: 2,
                case: 0x1c,
                kind: 1,
            });
            self.rt.dispatch_case(2, 0x1c, 1);
        }

        let writes: Vec<(u8, u32)> = self.rt.log[since..]
            .iter()
            .filter_map(|e| match e {
                ActionEvent::DelayedWrite { screen, value } => Some((*screen, *value)),
                _ => None,
            })
            .collect();
        for (screen, value) in writes {
            match screen {
                2 => {
                    if value == 1 {
                        let _ = self.rt.mgr.consume_delayed_main_menu();
                        println!("LOADING-SKIP screen=2 value=1 (载入流自管，E-0121②)");
                    } else if value == screenmgr::targets::DELAYED_BNET_GATEWAYS {
                        let _ = self.rt.mgr.consume_delayed_main_menu();
                        println!("BNET-GATEWAYS-DEFERRED screen=2 value=0xf (链体沿留，E-0121)");
                    } else {
                        self.switch_with_audio(value as u8, "delayed-main-0x250");
                        switched = true;
                        // SP 入场编排（E-0270③④⑤）：入场链直达 case0x16 布防体
                        // （FUN_6f2c8d60），delay 取 TopRight `{7,1}`（SinglePlayer Death）
                        // 真实媒体秒时长（0.666s）；层模型缺席=0.0 走停摆臂。
                        if self.rt.mgr.current == Some(4) {
                            let delay = self.query_corner_media_duration(
                                super::super::cornerseq::LAYER_TOP_RIGHT,
                                &[7, 1],
                            );
                            let now = self.rt.timer_clock_secs;
                            let armed = self.rt.arm_single_player_entry(delay, now);
                            println!(
                                "SP-ENTRY-ARM tag={:#x} site={:#x} delay={delay:.3}s now={now:.3}s armed={armed} (E-0270③⑤ case0x16 布防体直达；TopRight SinglePlayer Death 真实媒体时长)",
                                crate::glue::cases::SP_EXIT_CASE,
                                crate::glue::cases::SP_ARM_016_HANDLER
                            );
                        }
                    }
                }
                3 => {
                    // E-0121 case0x16 形：`SUSPEND|=1` 前置 + SetScreen([+0x180])。
                    self.rt.mgr.set_suspend();
                    self.switch_with_audio(value as u8, "delayed-options-0x180");
                    switched = true;
                }
                4 => {
                    // SP 模式字段写（E-0122② +0x2c0）：**消费=case0x1a 定时器
                    // 回投**（E-0270③ 定谳——布防 0x1a 到期经 E-0170 泵回投
                    // 槽3，不在写边沿自动切屏；入场布防见 SP-ENTRY-ARM）。
                    println!(
                        "MODE-FIELD-WRITTEN screen=4 id={value} (consumption=case-0x1a timer replay, E-0270③)"
                    );
                }
                _ => {}
            }
        }
        // Skirmish Play→装载屏入口（w37 R3·E-0229 面2 链尾+e0212j 启动体）。
        // 本块=Play 处理器 `FUN_6f2da110` 体消费面：
        // ① 地图门 `FUN_6f292200`（E-0229 面2⑤ 体级=E-0317② 谓词
        //    `has_valid_map_selection`：选中条目非空∧type∉{5,6}）——失败=
        //    取串 FUN_6f090b00(0x200)+错误框 FUN_6f29e8f0(0,0,0,4,1)，无请求
        //    填充无通道无启动体（停留屏 5）；
        // ② 地图路径 `FUN_6f29be90`（entry+0x4c 全路径；E-0316③）；
        // ③ 启动体面：route 面只发 [`ExtEvent::LoadEntryRequested`]（启动体尾
        //    FUN_6f2e6520=SetScreen(1) 平面切屏）；本步消费=统一过渡切屏
        //    （CLoading 懒建既有钩子）+装载任务种子（标识值域=运行期数据，
        //    单任务显式承载；请求名/预算文本源=装载请求载荷域沿留）；
        // ④ 请求登记 `FUN_6f2d8970` 载荷具名形（`+0x14`=路径 0x104、`+0xc`
        //    =param_3；门位 0x200=档内路径探测形——E-0229 面2⑤）+旗标打包器
        //    `FUN_6f2c1510` 产物随行（param_4 域；E-0321①）→写入
        //    [`Self::play_handoff`]，菜单相位终止时移交世界相位（启动体尾
        //    FUN_6f1c5bb0 世界启动面的产品承载；通道段折并=
        //    `game_session::LoadSession::from_play_request`——一次 Play 恰
        //    一次装载请求）。
        if self.rt.mgr.log[mgr_since..]
            .iter()
            .any(|e| matches!(e, ScreenEvent::Ext(ExtEvent::LoadEntryRequested { .. })))
        {
            let selection = self
                .map_list
                .as_ref()
                .filter(|ml| ml.browser.has_valid_map_selection())
                .and_then(|ml| ml.selected_map_path().map(str::to_string));
            if let Some(map_path) = selection {
                let adv_flags = self
                    .map_list
                    .as_ref()
                    .map(|ml| ml.adv_options.pack_flags())
                    .unwrap_or(crate::glue::teamsetup::ADV_OPT_DEFAULT_FLAGS);
                println!(
                    "LOAD-ENTRY-REQUESTED source=skirmish-play (启动体 FUN_6f2848d0→SetScreen(1))"
                );
                self.loading_map_path_pending = Some(map_path.clone());
                self.switch_with_audio(1, "skirmish-play-start");
                switched = true;
                if self.loading.is_some() {
                    self.loading_request_chain(crate::glue::loadingpump::LoadRequestRecord {
                        map_path: map_path.clone(),
                        flags: crate::game_session::PLAY_REQUEST_GATE_BIT,
                        adv_flags,
                    });
                    println!(
                        "LOAD-REQUEST source=skirmish-play map={map_path} adv_flags={adv_flags:#x} (E-0316 C5＋E-0321 C1 FUN_6f2c1510)"
                    );
                    self.play_handoff = Some(super::super::PlayHandoff {
                        request: crate::game_session::PlayRequest {
                            map_path: map_path.clone().into(),
                            flags: crate::game_session::PLAY_REQUEST_GATE_BIT,
                            // Skirmish 9 参形全值 UNPROVEN（E-0126 未决⑥沿留）
                            // ——产品传 0＝bit9 清（带门证据：常规局建玩家带，
                            // E-0287 EV2 事实⑫）；装载执行体存档局门不命中。
                            game_type_flags: 0,
                        },
                        adv_flags,
                        multiplayer: false,
                    });
                    println!(
                        "PLAY-REQUEST-REGISTERED map={map_path} flags={:#x} gate_bit=true (+0xc=param_3/+0x14=路径0x104；通道段折并=game_session::from_play_request；E-0229 面2⑤)",
                        crate::game_session::PLAY_REQUEST_GATE_BIT
                    );
                }
            } else {
                println!(
                    "PLAY-GATE-REJECTED reason=no-map-selection (FUN_6f292200 失败→FUN_6f090b00(0x200)+FUN_6f29e8f0(0,0,0,4,1) 错误框面；E-0229 面2⑤+E-0317②)"
                );
            }
        }
        // 退出链边沿（E-0114② case0xc/0xd → FUN_6f057820→6f057830 系统族；
        // E-0121 未决② sink 桶→引擎退出终结未逐句——用户可见效果=进程退出，
        // 工程承载声明见 menuflow 档头）。
        for e in &self.rt.log[since..] {
            if let ActionEvent::ExitRequested { va } = e {
                self.exit_requested = true;
                println!("EXIT-REQUESTED va={va:#x} (MM case0xc/0xd 退出链——进程退出)");
            }
        }
        // 偏好写集落盘边沿（Options OK；E-0121④ 写集 → E-0036 全量保存入口
        // FUN_6f029280 同族：逐 id 单选择器保存，写侧哨兵 0x4f/0x50 域内）。
        let pref_ids: Vec<u32> = {
            let mut ids: Vec<u32> = self.rt.log[since..]
                .iter()
                .filter_map(|e| match e {
                    ActionEvent::PrefWritten { id, .. } => Some(*id),
                    _ => None,
                })
                .collect();
            ids.sort_unstable();
            ids.dedup();
            ids
        };
        if !pref_ids.is_empty() {
            self.save_prefs(&pref_ids);
        }
        // 尾广播（E-0337 增补 R141 §⑤/契约 E2：`FUN_6f29b260` 尾站
        // `FUN_6f025550(0x50)`＝写侧哨兵 0x50 全量保存，E-0032/E-0036 形）。
        if self.rt.log[since..]
            .iter()
            .any(|e| matches!(e, ActionEvent::PrefSaveBroadcast))
        {
            self.save_prefs_all();
        }
        // Options 屏（屏 3）三面板显隐与 Cancel 回滚同步（E-0016 / E-0167② / E-0315 C1）：
        // `selected_tab == None` 时三面板全隐，与 TopLeft 角层 `Options Stand`（石板未落）同步；
        // 点击任一 tab（`case 0/1/2`）后切换为 `Some(0/1/2)` 显现对应子面板。
        if self.rt.mgr.current == Some(3) {
            let tab = self.rt.tab_seq.selected_tab.filter(|&t| t < 3);
            let canceled = self.rt.log[since..].iter().any(|e| {
                matches!(
                    e,
                    ActionEvent::RollbackRead { .. } | ActionEvent::UiRefreshed
                )
            });
            if let Some(ow) = self.options_widgets.as_mut() {
                if canceled {
                    ow.sync_from_prefs(&mut self.rt.prefs);
                }
                if ow.active_tab != tab {
                    ow.sync_active_tab(&mut self.rt.mgr.arena, tab);
                }
                if canceled {
                    // E2：Cancel 回读后分辨率投影行镜像随行（ok_values id0..id4
                    // 控件态=已提交行；零偏好写；字段级借用避开整 self 冲突）。
                    if let Some(row) = ow.resolution_ok_row() {
                        for (i, v) in row.iter().enumerate() {
                            self.rt.ok_values.insert(i as u32, *v);
                        }
                    }
                }
            }
        }
        // Skirmish 屏（屏 5）case 9 (AdvancedOptionsButton→MapInfoPanel 0) / case 10
        // (MapInfoButton→AdvancedOptionsPanel 1) 右侧子面板切换（E-0321 C1 FUN_6f2e94c0）。
        if self.rt.mgr.current == Some(5) {
            let panel_cases: Vec<u32> = self.rt.log[since..]
                .iter()
                .filter_map(|e| match e {
                    ActionEvent::Dispatched {
                        screen: 5,
                        case: c @ (9 | 10),
                    } => Some(*c),
                    _ => None,
                })
                .collect();
            if !panel_cases.is_empty() {
                let root5 = self.slots.get(5).and_then(|s| s.as_ref()).map(|s| s.root);
                if let Some(ml) = self.map_list.as_mut() {
                    for c in panel_cases {
                        if ml.panel_mode.apply_skirmish_case(c) {
                            if let Some(r5) = root5 {
                                ml.sync_panel_visibility_for_root(&mut self.rt.mgr.arena, r5);
                            } else {
                                ml.sync_skirmish_panel_visibility(&mut self.rt.mgr.arena);
                            }
                            println!(
                                "SKIRMISH-PANEL-SWITCH panel={:?} flags={:#x} (E-0321 C1 FUN_6f2e94c0)",
                                ml.panel_mode,
                                ml.adv_options.pack_flags()
                            );
                        }
                    }
                }
            }
        }
        // E-0323 C2–C5：局域网四屏（8 LMJoin / 9 LMCreate / 10 LMLoad / 11 GameChatroom）按钮与切屏交互。
        if self.pump_lan_screens(since) {
            switched = true;
        }
        // 屏 4 档案板：Add(case7→`FUN_6f2c7060`)/Delete(case8→`FUN_6f2cdf80`) 两体已证分支
        // （E-0122 事实④×E-0273 事实⑤；正常点击→槽55→屏槽3 分发驱动）。
        if self.pump_sp_profile(since) {
            self.refresh();
        }
        // E-0329 C2：CustomCampaign（屏 6）OK 进屏 7 自定义战役模式。
        if super::super::campaign::pump_sp_closure_screens(self, since) {
            switched = true;
        }
        let now = self.rt.mgr.current;
        if !switched && now != batch_cur {
            // 若直切回到屏 8（如 LMCreate Cancel direct_switch(9,8)），同步加载偏好 0x41 与焦点。
            if now == Some(8) {
                if let Some(lj) = self.lan_join.as_mut() {
                    lj.load_from_prefs(&mut self.rt.prefs);
                }
            }
            // 直切族（SP 槽21 N=2 等）：切屏在 screenmgr 内部完成——音频离屏
            // 停无法前置（leave 先于卸载序），显式登记不静默。
            // E-0277⑥ 精化（2026-11-18 消费刀）：直切体自身（VR=FUN_6f2e4650/
            // LS=FUN_6f2e4290）**无音乐停、无 FUN_6f76ecd0**（后者=存档/回放
            // MPQ 槽重挂体非音频——E-0126 事实①③定性勘误）；其屏乐步=清切屏
            // 挂起旗（_DAT_6fb662e8&=~1）+目标字段+FUN_6f7c0c20(0)+
            // FUN_6f02a2f0(0) 音量+FUN_6f3225f0 屏乐播放 **tag 8(VR)/7(LS)**
            // ——即直切带目标屏乐播放（非停）；leave 侧离屏停仍不可前置维持。
            println!(
                "INTERNAL-SWITCH from={} to={}",
                opt_u8(batch_cur),
                opt_u8(now)
            );
            println!(
                "AUDIO-TRANSITION-SKIPPED reason=direct-switch-inside-screenmgr (leave-先于-unload 序不可后置；直切体屏乐步 tag8/7=E-0277⑥ 归 screen_music 域)"
            );
        }
        self.refresh();
    }

    /// 局域网／单人报错弹窗（复用已装配 `DialogWar3`；缺弹窗树时结构化记录不静默；E-0323 C2/C3/C4 ＋ E-0329 C2）。
    pub(in crate::menuflow) fn show_lan_error(
        &mut self,
        key: &'static str,
        callback_screen: Option<u8>,
    ) {
        let msg = self
            .lan_error_strings
            .get(key)
            .cloned()
            .unwrap_or_else(|| key.to_string());
        println!(
            "LAN-ERROR-POPUP key={key} text={msg:?} callback={callback_screen:?} (E-0323 FUN_6f29e8f0)"
        );
        if let Some(lj) = self.lan_join.as_mut() {
            lj.last_error_key = Some(key);
        }
        super::super::mouse::show_war3_dialog(self, 1, &msg, 5, callback_screen);
    }

    /// 屏 4 档案板泵（E-0122 事实④ Add `FUN_6f2c7060`／E-0273 事实⑤ Delete
    /// `FUN_6f2cdf80`；E-0122 增补〔SP4ROWS-EV〕事实⑧–⑬ 进屏扫描＋行生成＋
    /// case7 落盘链；纯消费零新 REA job）。
    ///
    /// 驱动面＝边沿读取：进屏边沿 `ScreenSwitched{to:4}`（屏 2→4 走 case0x1a→
    /// `consume_delayed_single_player` 直切，不经 `switch_with_audio`）→惰性
    /// 扫描一次（`FUN_6f214220` 形）＋行生成（`FUN_6f2de470`；触发站沿留＝
    /// 本泵按派工令承载，见 [`Self::enter_sp_profile_board`]）；点击链
    /// `AddProfileButton`=7／`DeleteProfileButton`=8 注册对→槽 55→屏槽 3 分发
    /// →`Dispatched{screen:4,case}` 边沿。分支副作用按体逐支承载：Add 空名→
    /// 取串 `buf=0x200`＋`FUN_6f29e8f0(0x1c,this,0,4,1)` 弹窗请求（显示面＝
    /// E-0246 `DisplayLink::Unverified`——本地化键未取证，未决④）；Add 建档→
    /// 落盘链＋`FUN_6f229930(name,0)`＋`FUN_6f2de470`＋`vt+0x10c(0)`＋批站＋
    /// `FUN_6f2ec6b0(1,1)`；Add 已存在／Delete 空选中→全落空（体无任何调用）。
    /// 返回 `true`＝本批有档案板动作。
    pub(in crate::menuflow) fn pump_sp_profile(&mut self, since: usize) -> bool {
        if self.rt.mgr.current != Some(4) {
            return false;
        }
        enum Sp4Edge {
            Enter,
            Add,
            Delete,
        }
        let edges: Vec<Sp4Edge> = self.rt.log[since..]
            .iter()
            .filter_map(|e| match e {
                ActionEvent::ScreenSwitched { to: 4, .. } => Some(Sp4Edge::Enter),
                ActionEvent::Dispatched {
                    screen: 4,
                    case: 0x07,
                } => Some(Sp4Edge::Add),
                ActionEvent::Dispatched {
                    screen: 4,
                    case: 0x08,
                } => Some(Sp4Edge::Delete),
                _ => None,
            })
            .collect();
        if edges.is_empty() {
            return false;
        }
        let mut changed = false;
        for edge in edges {
            match edge {
                Sp4Edge::Enter => self.enter_sp_profile_board(),
                Sp4Edge::Add => {
                    // 建档落盘上下文（产品接线显式域）：install_root＝档案板
                    // 显式承载字段（`FUN_6f153f60` 推导链沿留，测试覆写临时
                    // 目录）；战役目录取自 `campaign_rt`（缺席＝结构化行＋空
                    // 目录退化形）；磁盘余量查询原语沿留（Win32_Storage 依赖
                    // 清单外）→`available_bytes=None`＋结构化行。
                    if self
                        .sp_profile
                        .as_ref()
                        .and_then(|pb| pb.install_root.as_ref())
                        .is_none()
                    {
                        println!(
                            "PROFILE-ADD-DISK-SKIPPED reason=no-install-root screen=4 (FUN_6f153f60 存档目录推导链沿留——install_root 未写站)"
                        );
                    }
                    println!(
                        "PROFILE-DISK-GATE-SKIPPED reason=disk-free-query-unwired screen=4 (FUN_6f156870 GetDiskFreeSpaceExA＝Win32_Storage feature 域，依赖清单外——available_bytes=None)"
                    );
                    let root = self
                        .sp_profile
                        .as_ref()
                        .and_then(|pb| pb.install_root.clone())
                        .unwrap_or_default();
                    let (version, catalog) = match self.campaign_rt.as_ref() {
                        Some(crt) => (crt.version, crt.catalog.clone()),
                        None => {
                            println!(
                                "CAMPAIGN-CATALOG-UNAVAILABLE screen=4 fallback=version-1-empty (战役目录缺席＝产品退化目录：扫描校验界全败丢弃、掩码零键)"
                            );
                            (1, crate::glue::campaign::CampaignCatalog::default())
                        }
                    };
                    let Some(outcome) = self.sp_profile.as_mut().map(|pb| {
                        pb.add_from_edit(super::super::sp_profile::AddContext {
                            install_root: &root,
                            version,
                            catalog: &catalog,
                            available_bytes: None,
                        })
                    }) else {
                        continue;
                    };
                    use super::super::sp_profile::ProfileBoardOutcome;
                    match &outcome {
                        ProfileBoardOutcome::AddNameEmpty {
                            popup,
                            string_buffer,
                        } => {
                            println!(
                                "PROFILE-ADD-REJECTED reason=empty-name screen=4 case=0x7 (Ordinal_506==0 → FUN_6f090b00({string_buffer:#x})＋FUN_6f29e8f0({:#x},this,{},{},{}))",
                                popup.kind,
                                popup.mode,
                                popup.p4,
                                popup.p5
                            );
                            if let Some(req) = self.rt.mgr.request_popup(4, Some(0x07)) {
                                println!(
                                    "PROFILE-POPUP-REQUEST screen=4 case=0x7 buffer_size={:#x} display={:?} (E-0246 取串/显示分层；本地化键未取证)",
                                    req.buffer_size.unwrap_or(0),
                                    req.display
                                );
                            }
                        }
                        ProfileBoardOutcome::AddNameExists { name } => println!(
                            "PROFILE-ADD-SKIPPED reason=name-exists name={name:?} screen=4 case=0x7 (FUN_6f222d20(name)!=0——体全落空)"
                        ),
                        ProfileBoardOutcome::AddAccepted {
                            name,
                            button_enable_write,
                            mode_notify,
                        } => println!(
                            "PROFILE-ADD-ACCEPTED name={name:?} chain={:x?} button_enable={button_enable_write} batch_focus_arg={:?} disk={:?} mode_notify={mode_notify:?} screen=4 case=0x7 (FUN_6f209e60→FUN_6f229930(name,0)→FUN_6f2de470→(** [+0x284]+0x10c)(0)→FUN_6f2f0f60→FUN_6f2ec6b0(1,1)；C-SP4ROW-3 落盘链)",
                            crate::glue::cases::PROFILE_ADD_CHAIN,
                            self.sp_profile.as_ref().and_then(|pb| pb.last_batch_focus_arg),
                            self.sp_profile.as_ref().and_then(|pb| pb.last_add_disk.clone())
                        ),
                        ProfileBoardOutcome::DeleteNoSelection
                        | ProfileBoardOutcome::DeleteConfirm { .. } => {
                            unreachable!("Add 边沿不产 Delete 支")
                        }
                    }
                }
                Sp4Edge::Delete => {
                    let Some(outcome) = self
                        .sp_profile
                        .as_mut()
                        .map(|pb| pb.delete_from_selection())
                    else {
                        continue;
                    };
                    use super::super::sp_profile::ProfileBoardOutcome;
                    match &outcome {
                        ProfileBoardOutcome::DeleteNoSelection => println!(
                            "PROFILE-DELETE-SKIPPED reason=no-selection screen=4 case=0x8 (FUN_6f291d50()==0——体全落空)"
                        ),
                        ProfileBoardOutcome::DeleteConfirm {
                            name,
                            popup,
                            string_buffer,
                            text,
                        } => {
                            println!(
                                "PROFILE-DELETE-CONFIRM name={name:?} screen=4 case=0x8 (FUN_6f090b00({string_buffer:#x})＋Ordinal_578(模板,name@row+{:#x})＋FUN_6f29e8f0({:#x},this,{},{},{}))",
                                crate::glue::cases::PROFILE_ROW_NAME_OFFSET,
                                popup.kind,
                                popup.mode,
                                popup.p4,
                                popup.p5
                            );
                            if text.is_none() {
                                println!(
                                    "PROFILE-POPUP-TEXT-PENDING screen=4 case=0x8 reason=string-key-unproven (E-0246 未决③；不造文案)"
                                );
                            }
                            if let Some(req) = self.rt.mgr.request_popup(4, Some(0x08)) {
                                println!(
                                    "PROFILE-POPUP-REQUEST screen=4 case=0x8 buffer_size={:#x} display={:?} (E-0246 取串/显示分层)",
                                    req.buffer_size.unwrap_or(0),
                                    req.display
                                );
                            }
                        }
                        ProfileBoardOutcome::AddNameEmpty { .. }
                        | ProfileBoardOutcome::AddNameExists { .. }
                        | ProfileBoardOutcome::AddAccepted { .. } => {
                            unreachable!("Delete 边沿不产 Add 支")
                        }
                    }
                }
            }
            changed = true;
        }
        changed
    }

    /// 屏 4 进屏边沿（E-0122 增补〔SP4ROWS-EV〕事实⑧⑪；C-SP4ROW-1/2）：
    /// 惰性扫描一次（`FUN_6f214220` 惰性取形——进程一次；存档目录基＝显式
    /// 承载字段〔`FUN_6f153f60` 推导链沿留〕，生产＝gamedir 归一尾分隔符，
    /// 测试覆写临时目录）＋行生成 [`super::super::sp_profile::ProfileBoardState::
    /// rebuild_rows`]（进屏触发站沿留＝派工令边沿承载，sp_profile 未决⑧）。
    /// 扫描尾缺省名＝`None`（取串 id 0x49 存储域未建模，sp_profile 未决⑩）→
    /// miss 支 current_index=0。
    pub(super) fn enter_sp_profile_board(&mut self) {
        let install_root = sp_profile_install_root(&self.gamedir);
        let (version, catalog_count) = match self.campaign_rt.as_ref() {
            Some(crt) => (crt.version, crt.catalog.campaigns.len()),
            None => {
                println!(
                    "CAMPAIGN-CATALOG-UNAVAILABLE screen=4 fallback=version-1-empty (战役目录缺席＝产品退化目录)"
                );
                (1, 0)
            }
        };
        let section = crate::glue::campaign::profile_campaign_section(version);
        let Some(pb) = self.sp_profile.as_mut() else {
            return;
        };
        pb.install_root = Some(install_root.clone());
        if !pb.scanned {
            // `FUN_6f214220` 惰性取形：进程一次（Add 追加在册，重进不重扫）。
            pb.store
                .load_from_save_dir(&install_root, &section, catalog_count, None);
            pb.scanned = true;
            let scanned_rows = pb.store.rows.len();
            println!(
                "PROFILE-SCAN root={install_root:?} section={section:?} catalog_count={catalog_count} rows={scanned_rows} (FUN_6f226820→FUN_6f20b170→FUN_6f21f0e0；C-SP4ROW-1)"
            );
        }
        pb.rebuild_rows(); // FUN_6f2de470（C-SP4ROW-2 形）
        let (built_rows, built_selected, built_title) =
            (pb.rows.len(), pb.selected, pb.profile_name_text.clone());
        println!(
            "PROFILE-ROWS-BUILT rows={built_rows} selected={built_selected:?} title={built_title:?} (FUN_6f2de470：清列表→清标题→追加行→选择；C-SP4ROW-2)"
        );
    }
}
