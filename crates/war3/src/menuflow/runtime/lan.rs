//! MenuRuntime·局域网四屏泵与网络事件泵（`impl MenuRuntime` 分文件承载，2026-12-11 自 `runtime.rs` 外移；
//! E-0323/E-0325/E-0338 消费面）。

use super::*;

impl MenuRuntime {
    /// 局域网四屏（8 LMJoin / 9 LMCreate / 10 LMLoad / 11 GameChatroom）按钮与切屏交互泵（E-0323 C2–C5）。
    /// 返回 `true` 表示本批内发生了屏切换。
    pub(super) fn pump_lan_screens(&mut self, since: usize) -> bool {
        let dispatched: Vec<(u8, u32)> = self.rt.log[since..]
            .iter()
            .filter_map(|e| match e {
                ActionEvent::Dispatched {
                    screen: s @ (8..=11),
                    case,
                } => Some((*s, *case)),
                _ => None,
            })
            .collect();
        let mut switched = false;
        for (screen, case) in dispatched {
            match (screen, case) {
                // ── 屏 8 LMJoin：Create(0) / Load(1) / Join(2) / Cancel(3)（E-0323②）──
                (8, 0) => {
                    let has_name = self
                        .lan_join
                        .as_ref()
                        .is_some_and(|lj| lj.has_player_name());
                    if !has_name {
                        if let Some(lj) = self.lan_join.as_mut() {
                            lj.player_name.set_focused(true);
                        }
                        self.show_lan_error("NETERROR_NOPLAYERNAMESPECIFIED", Some(8));
                    } else {
                        if self
                            .lan_join
                            .as_ref()
                            .is_some_and(|lj| lj.save_to_prefs(&mut self.rt.prefs))
                        {
                            self.save_prefs(&[crate::glue::lansession::LAN_PLAYER_NAME_PREF_ID]);
                        }
                        self.switch_with_audio(9, "lmjoin-create-6f2e4350");
                        switched = true;
                    }
                }
                (8, 1) => {
                    let has_name = self
                        .lan_join
                        .as_ref()
                        .is_some_and(|lj| lj.has_player_name());
                    if !has_name {
                        if let Some(lj) = self.lan_join.as_mut() {
                            lj.player_name.set_focused(true);
                        }
                        self.show_lan_error("NETERROR_NOPLAYERNAMESPECIFIED", Some(8));
                    } else {
                        if self
                            .lan_join
                            .as_ref()
                            .is_some_and(|lj| lj.save_to_prefs(&mut self.rt.prefs))
                        {
                            self.save_prefs(&[crate::glue::lansession::LAN_PLAYER_NAME_PREF_ID]);
                        }
                        self.switch_with_audio(10, "lmjoin-load-6f2e4350");
                        switched = true;
                    }
                }
                (8, 2) => {
                    let has_name = self
                        .lan_join
                        .as_ref()
                        .is_some_and(|lj| lj.has_player_name());
                    if !has_name {
                        if let Some(lj) = self.lan_join.as_mut() {
                            lj.player_name.set_focused(true);
                        }
                        self.show_lan_error("NETERROR_NOPLAYERNAMESPECIFIED", Some(8));
                    } else {
                        let picked = self
                            .lan_join
                            .as_ref()
                            .and_then(|lj| lj.selected_game.and_then(|i| lj.games.get(i).cloned()));
                        match picked {
                            None => self.show_lan_error("NETERROR_NOGAMESPECIFIED", Some(8)),
                            Some(game) if game.current_players >= game.max_players => {
                                self.show_lan_error("ERROR_ID_GAMEFULL", Some(8));
                            }
                            Some(game) => {
                                if self
                                    .lan_join
                                    .as_ref()
                                    .is_some_and(|lj| lj.save_to_prefs(&mut self.rt.prefs))
                                {
                                    self.save_prefs(&[
                                        crate::glue::lansession::LAN_PLAYER_NAME_PREF_ID,
                                    ]);
                                }
                                let player = self
                                    .lan_join
                                    .as_ref()
                                    .map(|lj| lj.player_name.text.clone())
                                    .unwrap_or_default();
                                // 真局域网：向房主发起 TCP 连接并发送 W3GS_REQJOIN (0x1E)。
                                if let Some(discovered) = self.lan_join.as_ref().and_then(|lj| {
                                    lj.selected_game
                                        .and_then(|i| lj.discovered_games.get(i).cloned())
                                }) {
                                    if let Err(e) = self.lan_net.start_join(&discovered, &player) {
                                        println!("LAN-JOIN-ERROR detail={e:?}");
                                        self.show_lan_error("NETERROR_COULDNOTCONNECT", Some(8));
                                        return switched;
                                    }
                                    // 大厅态由 pump_lan_net 收到 0x04 后进入。
                                    return switched;
                                }
                                // 单机回退：本地大厅（无网络）。
                                if let Some(chat) = self.lan_chatroom.as_mut() {
                                    chat.open_hosted(
                                        &game.game_name,
                                        &player,
                                        Some(game.map_path),
                                        None,
                                        crate::glue::teamsetup::ADV_OPT_DEFAULT_FLAGS,
                                        game.speed,
                                        8,
                                    );
                                }
                                self.rt.mgr.write_global_request(8);
                                self.switch_with_audio(11, "lmjoin-join-6f2d4db0");
                                switched = true;
                            }
                        }
                    }
                }
                (8, 3) => {
                    if self
                        .lan_join
                        .as_ref()
                        .is_some_and(|lj| lj.save_to_prefs(&mut self.rt.prefs))
                    {
                        self.save_prefs(&[crate::glue::lansession::LAN_PLAYER_NAME_PREF_ID]);
                    }
                    self.switch_with_audio(2, "lmjoin-cancel-6f2e4350");
                    switched = true;
                }
                // ── 屏 9 LMCreate：AdvOpt/MapInfo 切换(2/3)、Play 创房进 Chatroom(0)（E-0323③）──
                (9, c @ (2 | 3)) => {
                    let root9 = self.slots.get(9).and_then(|s| s.as_ref()).map(|s| s.root);
                    if let Some(lmc) = self.lm_create_list.as_mut() {
                        if lmc.panel_mode.apply_lm_create_case(c) {
                            if let Some(r9) = root9 {
                                lmc.sync_panel_visibility_for_root(&mut self.rt.mgr.arena, r9);
                            }
                            println!(
                                "LMCREATE-PANEL-SWITCH panel={:?} flags={:#x} (E-0323 C3 FUN_6f2e9410)",
                                lmc.panel_mode,
                                lmc.adv_options.pack_flags()
                            );
                        }
                    }
                }
                (9, 0) => {
                    let (map_path, map_display, adv_flags) = self
                        .lm_create_list
                        .as_ref()
                        .map(|lmc| {
                            (
                                lmc.selected_map_path().map(str::to_string),
                                lmc.map_info.display.clone(),
                                lmc.adv_options.pack_flags(),
                            )
                        })
                        .unwrap_or((None, None, crate::glue::teamsetup::ADV_OPT_DEFAULT_FLAGS));
                    if map_path.is_none() {
                        self.show_lan_error("NETERROR_NOMAPSELECTED", Some(9));
                    } else {
                        let player = self
                            .rt
                            .prefs
                            .read_text(crate::glue::lansession::LAN_PLAYER_NAME_PREF_ID)
                            .filter(|s| !s.is_empty())
                            .or_else(|| {
                                self.lan_join
                                    .as_ref()
                                    .map(|lj| lj.player_name.text.clone())
                                    .filter(|s| !s.is_empty())
                            })
                            .unwrap_or_else(|| "Player".to_string());
                        let speed = self
                            .lan_create_extras
                            .as_ref()
                            .map(|e| e.game_speed)
                            .unwrap_or(1);
                        let lobby_meta = map_path
                            .as_deref()
                            .and_then(|p| self.lm_create_list.as_ref()?.load_lobby_meta_for(p));
                        let minimap_src = match self.lm_create_list.as_mut() {
                            Some(lmc)
                                if matches!(
                                    lmc.minimap_source(),
                                    super::super::minimap::MinimapImageSource::Decoded(_)
                                ) =>
                            {
                                lmc.minimap_source().clone()
                            }
                            Some(lmc) => map_path
                                .as_deref()
                                .map(|p| lmc.resolve_minimap_for(p, None))
                                .unwrap_or(super::super::minimap::MinimapImageSource::Cleared),
                            None => super::super::minimap::MinimapImageSource::Cleared,
                        };
                        let tmpl = self.lan_gamename_template.clone();
                        if let Some(chat) = self.lan_chatroom.as_mut() {
                            chat.open_hosted(
                                &tmpl,
                                &player,
                                map_path.clone(),
                                map_display,
                                adv_flags,
                                speed,
                                8,
                            );
                            chat.set_lobby_meta_and_minimap(lobby_meta, minimap_src, true);
                        }
                        // 真局域网：开启 TCP 监听 + UDP 广播广告（E-0325 增补一 C7）。
                        let host_name = player.clone();
                        let mut slots = self
                            .lan_chatroom
                            .as_ref()
                            .map(|c| c.slots.clone())
                            .unwrap_or_default();
                        if slots.is_empty() {
                            slots.push(crate::glue::teamsetup::SlotRecord9B {
                                player_id: 1,
                                download_percent: 100,
                                slot_status: 2,
                                is_computer: 0,
                                team: 0,
                                color: 0,
                                race: 0x20,
                                ai_difficulty: 1,
                                handicap: 100,
                            });
                        }
                        match self.lan_net.start_host(
                            crate::glue::w3gs::W3GS_DEFAULT_PORT,
                            self.lan_chatroom
                                .as_ref()
                                .map(|c| c.game_name.clone())
                                .unwrap_or_else(|| tmpl.clone()),
                            host_name,
                            map_path.unwrap_or_default(),
                            speed,
                            adv_flags,
                            slots,
                            self.lan_chatroom
                                .as_ref()
                                .and_then(|c| c.map_lobby_meta.as_ref())
                                .is_some_and(|m| m.is_custom_forces),
                        ) {
                            Ok(port) => {
                                println!("LAN-HOST-LISTENING tcp_port={port} (E-0325 增补一 C7)");
                                if let Some(chat) = self.lan_chatroom.as_mut() {
                                    chat.multiplayer = true;
                                    chat.my_pid = 1;
                                }
                            }
                            Err(e) => println!("LAN-HOST-ERROR detail={e:?}（降级本地大厅）"),
                        }
                        self.rt.mgr.write_global_request(8);
                        self.switch_with_audio(11, "lmcreate-play-6f2d4040");
                        switched = true;
                    }
                }
                // ── 屏 10 LMLoad：OK(0)→Chatroom(11, ret=10) / Cancel(1)→LMJoin(8)（E-0323④）──
                // 原版形（E-0338 增补 LMLOAD-EV S3；LMLOAD-W R190 登记面）：屏 10 case0
                // `FUN_6f2cd2e0`（唯一 caller=`0x6f2d22f0`）＝屏 9 Play 主路 `FUN_6f2cd000`
                // 的**孪生直调形**——选中名→音频对→存档装载准备 `FUN_6f2c5980`（新洞，
                // body 未取）→偏好 `0x41` 局名→存档会话对象 `[edi+0x168]`→`[+0x400]` 在场门×2
                // →直调 `FUN_6f283320(选中名, [会话+0x3e4], 0xc, 0x200 字面, …)`（call 站
                // `0x6f2cd3df`）；两形差 flags（`1` vs `0x200`）与会话字段源。产品承载＝
                // `open_hosted(ret=10)`＋会话通道；存档会话对象字段域
                // （`+0x3e4`/`+0x379`/`+0x37c`/`+0x404`/`+0x400`）与存档名安装
                // `FUN_6f1bfba0` 无产品承载＝`lmload_e0338`
                // 档头登记不造。
                (10, 0) => {
                    let (save_path, map_display) = self
                        .lm_load_list
                        .as_ref()
                        .map(|lml| {
                            (
                                lml.selected_map_path().map(str::to_string),
                                lml.map_info.display.clone(),
                            )
                        })
                        .unwrap_or((None, None));
                    if save_path.is_none() {
                        self.show_lan_error("NETERROR_NOSAVEDGAMESELECTED", Some(10));
                    } else {
                        let player = self
                            .rt
                            .prefs
                            .read_text(crate::glue::lansession::LAN_PLAYER_NAME_PREF_ID)
                            .filter(|s| !s.is_empty())
                            .or_else(|| {
                                self.lan_join
                                    .as_ref()
                                    .map(|lj| lj.player_name.text.clone())
                                    .filter(|s| !s.is_empty())
                            })
                            .unwrap_or_else(|| "Player".to_string());
                        let tmpl = self.lan_gamename_template.clone();
                        if let Some(chat) = self.lan_chatroom.as_mut() {
                            chat.open_hosted(
                                &tmpl,
                                &player,
                                save_path,
                                map_display,
                                crate::glue::teamsetup::ADV_OPT_DEFAULT_FLAGS,
                                1,
                                10,
                            );
                        }
                        self.rt.mgr.write_global_request(10);
                        self.switch_with_audio(11, "lmload-ok-6f2d4120");
                        switched = true;
                    }
                }
                (10, 1) => {
                    let _ = self.rt.mgr.consume_delayed_lm_load();
                    self.switch_with_audio(8, "lmload-cancel-6f2e4410");
                    switched = true;
                }
                // ── 屏 11 GameChatroom：StartGame(0)→倒计时武装（E-0341 事实③④，
                // COUNTDOWN-W R205）/ Cancel(1|4)→DAT_6fb69028（E-0323⑤）──
                (11, 0) => {
                    // E-0338 S6 StartGame 臂阵容走查门（`FUN_6f2dc570`：网络槽门＋TeamSetup getter
                    // 门→阵容走查→非法支取串＋`FUN_6f29e8f0` 弹窗 (0,0,0,4,0)＝不武装倒计时；
                    // 合法支才走下方武装面。前置「网络槽门 `FUN_6f30e890`」＝NONE 哨兵玩家记录门，
                    // 产品无对应记录带面＝登记不承载）。
                    if let Some(chat) = self.lan_chatroom.as_ref() {
                        if let Some(key) =
                            crate::glue::teamsetup::start_lineup_violation(&chat.slots)
                        {
                            println!(
                                "LAN-START-LINEUP-BLOCK screen=11 key={key} (E-0338 S6 非法阵容三支)"
                            );
                            self.show_lan_error(key, None);
                            continue;
                        }
                    }
                    let multi = self.lan_chatroom.as_ref().is_some_and(|c| c.multiplayer);
                    // 交接 game_type_flags 同源一次计算（E-0338 增补 LMLOAD-EV S3
                    // 双形表）：读档源 `return_screen==10` → `0x200` 字面＝存档局位
                    // （带门拒建＋世界相位存档局路由，LMLOAD-SAVEDGAME-W）；创房源
                    // `8` → `1`＝`LAN_HOST_ENTRY_FORMS[0].flags`。原栅前登记——
                    // COUNTDOWN-W 起改挂倒计时完成支消费（见
                    // [`Self::finish_chatroom_start`]）。
                    let handoff_return_screen = self
                        .lan_chatroom
                        .as_ref()
                        .map(|c| c.return_screen)
                        .unwrap_or(8);
                    let game_type_flags = if handoff_return_screen
                        == super::super::lmload_e0338::LM_LOAD_RETURN_SCREEN_VALUE
                    {
                        super::super::lmload_e0338::LM_LOAD_FLAGS_LITERAL
                    } else {
                        super::super::lmload_e0338::LAN_HOST_ENTRY_FORMS[0].flags
                    };
                    // 倒计时武装（E-0341 事实③④ case6 `FUN_6f2d3950` 到达面——产品
                    // (11,0) 臂＝StartGame 链产品承载点）：
                    // ① `FUN_6f28d4d0(0)` 广播面（ECX=`[屏+0x1f8]` 屏内嵌面板＝
                    //    `[面板+0x190]=0`＋`FUN_6f28eb00(0x1d,0)` 逐成员位掩码显隐
                    //    〔EV2 事实⑨：0x1d=Name|Team|Color|Handicap 缺 Race〕）＝
                    //    登记不承载；
                    // ② tag2 1.0f 一次性定时器＝CaseTimer `(11, tag=2)` 布防（tick 链
                    //    唯一承载面；E-0170「tag 即 case 号」——到期派发 case2 臂；
                    //    原版持有域 `[屏+0x1c0]`）；
                    // ③ tag3 6.0f 保险定时器（`FUN_6f30e890()` 非 0 才布防，持有域
                    //    `[屏+0x1dc]`〔EV2 事实⑨〕）与 case3 超时支（`FUN_6f852150`
                    //    ＝尾虚派发→Net::NetClient 薄对象 slot13〔EV2 事实⑦/EV3
                    //    事实⑫；EV4 事实⑰⑳：slot13 走查门 `[sess+0x130]∈[4,6)`
                    //    （4=入房装载/5=倒计时中/6=装载完成衍生命名）∧`[+0x244]`
                    //    远端会话旗≠0→推 H→C 0x20〕）＝登记不承载。
                    if let Some(chat) = self.lan_chatroom.as_mut() {
                        chat.countdown.arm();
                    }
                    let now = self.rt.timer_clock_secs;
                    self.rt.arm_case_timer(
                        11,
                        super::super::lan::countdown::COUNTDOWN_TICK_CASE,
                        crate::glue::cases::FN_COUNTDOWN_ARM,
                        super::super::lan::countdown::COUNTDOWN_STEP_SECS,
                        now,
                    );
                    println!(
                        "COUNTDOWN-ARM screen=11 multi={multi} site={:#x} tag2=1.0f now={now:.3} (E-0341 事实③④ case6 武装＝StartGame 链；广播域/tag3 保险〔EV2 事实⑨〕/case3 超时〔EV2 事实⑦〕＝定谳登记不承载)",
                        crate::glue::cases::FN_COUNTDOWN_ARM
                    );
                    // 多人：网络层开局通知即时（E-0341 事实① 倒计时对 0x0A/0x0B＝
                    // 同体背靠背瞬时过场——网络面不等显示链）。
                    if multi {
                        self.lan_net.host_start_game();
                    }
                    // 交接下游（栅前登记→屏 1 切换→装载请求链→世界交接）挂倒计时
                    // 完成支消费（E-0341 事实④ host 呈现路径＝倒计时面在屏 11 期间
                    // 逐秒追加＋播音后再进装载；EV22 R203 登记「相位壳跳过屏 11
                    // tick 面」本窗补承。原版 chatroom→装载触发站＝case3/
                    // `FUN_6f852150`〔体级闭＝尾虚派发→Net::NetClient 薄对象
                    // slot13——EV2 事实⑦/EV3 事实⑫〕——完成支挂载为产品工程
                    // 承载声明，不冒充原版站）。
                    self.pending_chatroom_start =
                        Some(super::super::lan::countdown::PendingChatroomStart::Host {
                            game_type_flags,
                        });
                }
                (11, super::super::lan::countdown::COUNTDOWN_TICK_CASE) => {
                    // 倒计时 tick（case2 `FUN_6f2dd3d0`；E-0341 事实③ 转录面——
                    // +0x1bc 计数/remaining=6−counter/TIMER_COUNTDOWN→CTextArea
                    // +0x1fc 追加→ChatroomTimerTick 播音→1.0f 自重臂）。
                    let now = self.rt.timer_clock_secs;
                    let armed = self
                        .lan_chatroom
                        .as_ref()
                        .is_some_and(|c| c.countdown.armed);
                    if !armed {
                        // 杂散派发（退房清防后的迟到到期面）＝拆防登记零显示
                        // （`FUN_6f7c0420` 拆柄形＝arm_case_timer delay≤0 支）。
                        self.rt.arm_case_timer(
                            11,
                            super::super::lan::countdown::COUNTDOWN_TICK_CASE,
                            crate::glue::cases::FN_COUNTDOWN_TICK,
                            0.0,
                            now,
                        );
                        println!("COUNTDOWN-TICK-SKIPPED reason=not-armed (退房清防后迟到到期＝拆防登记；工程清防面，原版拆除站＝退房 FUN_6f2e4220 双拆 [+0x1c0]/[+0x1dc]〔EV2 事实⑨〕——产品单布防 tag2 故清防只拆 tag2)");
                        continue;
                    }
                    let (outcome, fmt) = {
                        let chat = self.lan_chatroom.as_mut().expect("armed 已核");
                        (chat.countdown.tick(), chat.countdown_format.clone())
                    };
                    if outcome.completed {
                        // 完成支：`FUN_6f7c0420([this+0x1c0])` 定时器持有释放
                        // （0x6f2dd41a lea +0x1c0 站；armed 已在 tick 内置否）→
                        // 交接下游（原 (11,0) 臂栅前登记段整体移挂）。
                        println!(
                            "COUNTDOWN-DONE site={:#x} counter=6.0 now={now:.3} (E-0341 事实③ 完成支＝持有释放；交接下游挂载)",
                            crate::glue::cases::FN_COUNTDOWN_TICK
                        );
                        if self.finish_chatroom_start() {
                            switched = true;
                        }
                        continue;
                    }
                    // tick 面：TIMER_COUNTDOWN 格式化→ChatTextArea 追加
                    // （`FUN_6f0b5a40` 形）→ChatroomTimerTick 播音（`FUN_6f33bc20`
                    // 形——audio::click_stations 单源站 0x6f2d_d4e2）→自重臂。
                    let line = super::super::lan::countdown::format_countdown_line(
                        &fmt,
                        outcome.remaining_rounded,
                    );
                    if let Some(chat) = self.lan_chatroom.as_mut() {
                        chat.chat_area.append(&line);
                    }
                    let played = self
                        .director
                        .play_click_sound(super::super::lan::countdown::TIMER_TICK_SOUND, false);
                    println!(
                        "COUNTDOWN-TICK secs={} sound={played:?} now={now:.3} (E-0341 事实③：FUN_6f090b00→Ordinal_578 %d→FUN_6f0b5a40 +0x1fc 追加→FUN_6f33bc20 播音→FUN_6f7c0480(1.0f,2) 自重臂)",
                        outcome.remaining_rounded
                    );
                    // remaining==3 / ==2 附加面＝登记不承载（EV2 事实⑨ 定谳对齐）。
                    if outcome.at_three {
                        println!("COUNTDOWN-EVENT-AT-3 (FUN_6f0b0170(4,this,0)+FUN_6f09dd80 清扫+vt+0x10c(0) on +0x218=CancelButton 清焦点位〔slot67 传播器；EV2 事实⑨/per-control 全谱 EV3 事实⑮〕＝登记不承载)");
                    }
                    if outcome.at_two {
                        println!("COUNTDOWN-BROADCAST-AT-2 (FUN_6f28eae0(0)/FUN_6f28c6a0(0) on +0x1f8 屏内嵌面板；广播域全谱〔EV2 事实⑨ 位语义 e0321〕＝登记不承载)");
                    }
                    self.rt.arm_case_timer(
                        11,
                        super::super::lan::countdown::COUNTDOWN_TICK_CASE,
                        crate::glue::cases::FN_COUNTDOWN_TICK,
                        super::super::lan::countdown::COUNTDOWN_STEP_SECS,
                        now,
                    );
                    // 画面重走＝外层 [`MenuRuntime::pump_case_timers`] fired>0 门与
                    // [`Self::pump_batch`] 尾站既有 refresh 单源，不在此重复。
                }
                (11, 1 | 4) => {
                    let multi = self.lan_chatroom.as_ref().is_some_and(|c| c.multiplayer);
                    // 倒计时清防（退房族；原版拆除站＝退房第一跳 FUN_6f2e4220 双拆
                    // `[+0x1c0]/[+0x1dc]`＋nd-dtor 双析构兜底〔EV2 事实⑨〕——产品
                    // 单布防 tag2 故工程清防只拆 tag2：tag2 迟到到期被 armed 门挡＝
                    // 杂散面；pending 下游一并撤销，承载态回 ctor 形）。
                    if self.pending_chatroom_start.take().is_some()
                        || self
                            .lan_chatroom
                            .as_ref()
                            .is_some_and(|c| c.countdown.armed)
                    {
                        let now = self.rt.timer_clock_secs;
                        self.rt.arm_case_timer(
                            11,
                            super::super::lan::countdown::COUNTDOWN_TICK_CASE,
                            crate::glue::cases::FN_COUNTDOWN_TICK,
                            0.0,
                            now,
                        );
                        println!(
                            "COUNTDOWN-DISARM screen=11 reason=leave-chatroom case={case:#x} (退房族；原版拆除站＝FUN_6f2e4220 双拆 [+0x1c0]/[+0x1dc]〔EV2 事实⑨〕——产品单布防 tag2 故工程清防只拆 tag2)"
                        );
                    }
                    if let Some(chat) = self.lan_chatroom.as_mut() {
                        chat.countdown.reset();
                    }
                    let target = self
                        .lan_chatroom
                        .as_mut()
                        .map(|c| c.consume_return_screen())
                        .unwrap_or(8);
                    if multi {
                        self.lan_net.stop();
                    }
                    self.rt
                        .mgr
                        .write_global_request(crate::glue::cases::GAME_MODE_SENTINEL_IDLE);
                    self.switch_with_audio(target, "chatroom-cancel-6f2e2790");
                    switched = true;
                }
                _ => {}
            }
        }
        switched
    }

    /// 倒计时完成支交接下游（原 `(11,0)` 臂栅前登记段整体移挂——E-0341 事实④
    /// host 呈现路径＝倒计时面在屏 11 期间逐秒追加＋播音后再进装载；COUNTDOWN-W
    /// R205 补承 EV22 R203 登记的「相位壳跳过屏 11 tick 面」）。原版 chatroom→
    /// 装载触发站＝case3/`FUN_6f852150`（体级闭＝尾虚派发→Net::NetClient 薄
    /// 对象 slot13〔EV2 事实⑦/EV3 事实⑫〕）——本挂载为产品工程承载声明，
    /// 不冒充原版站。返回是否发生切屏。
    pub(super) fn finish_chatroom_start(&mut self) -> bool {
        let Some(pending) = self.pending_chatroom_start.take() else {
            return false;
        };
        match pending {
            super::super::lan::countdown::PendingChatroomStart::Host { game_type_flags } => {
                self.loading_gate_pending = game_type_flags;
                // 地图路径 pending（LOADING-SCREEN-W R242：屏 1 切入前供 w3i/wts
                // 装载屏元数据读取；与 `loading_gate_pending` 同栅消费）。
                self.loading_map_path_pending =
                    self.lan_chatroom.as_ref().and_then(|c| c.map_path.clone());
                self.switch_with_audio(1, "lan-chatroom-start");
                if self.loading.is_some() {
                    let chat_ref = self.lan_chatroom.as_ref();
                    self.loading_request_chain(crate::glue::loadingpump::LoadRequestRecord {
                        map_path: chat_ref
                            .and_then(|c| c.map_path.clone())
                            .unwrap_or_default(),
                        flags: crate::game_session::PLAY_REQUEST_GATE_BIT,
                        adv_flags: chat_ref
                            .map(|c| c.adv_flags)
                            .unwrap_or(crate::glue::teamsetup::ADV_OPT_DEFAULT_FLAGS),
                    });
                }
                if let Some(chat) = self.lan_chatroom.as_ref() {
                    println!(
                        "LOAD-REQUEST source=lan-chatroom-start game={} map={} adv_flags={:#x} speed={} (E-0323 C5；COUNTDOWN-W 完成支挂载)",
                        chat.game_name,
                        chat.map_path.as_deref().unwrap_or("none-selected"),
                        chat.adv_flags,
                        chat.game_speed
                    );
                }
                // 世界交接＝第二生产调用点（Skirmish Play 臂同形：E-0229 面2⑧
                // 启动体尾=世界启动面的产品承载＋E-0338 G3 执行链全景）。handoff
                // 在案=菜单相位终止（window/headless 出口门）→组合根 game_client
                // 消费 `from_play_request` 进世界相位。
                //
                // **两源同交接**（E-0338 增补 LMLOAD-EV S6 定谳；LMLOAD-W R190）：原版
                // `FUN_6f2dc570` 本臂 create/load **不分叉**（零装载请求填充／零会话生成／
                // 零通知），装载链经会话通道后继——故读档源 `return_screen=10`（S4
                // `DAT_6fb69028=0xa`）与新对局源 `8` 同臂同交接。读档源交接载荷携
                // **存档局位**（`game_type_flags=0x200` 字面）——世界相位装载入口按
                // 装载执行体存档局支路由（`FUN_6f282fc0` 门 `[ecx+0xa0]&0x200`；
                // LMLOAD-SAVEDGAME-W：CSaveGame 读面→S5 安装记录→嵌入地图链→世界相位）。
                if let Some(map_path) = self
                    .lan_chatroom
                    .as_ref()
                    .filter(|c| super::super::lmload_e0338::start_handoff_allowed(c.return_screen))
                    .and_then(|c| c.map_path.clone())
                {
                    let adv_flags = self
                        .lan_chatroom
                        .as_ref()
                        .map(|c| c.adv_flags)
                        .unwrap_or(crate::glue::teamsetup::ADV_OPT_DEFAULT_FLAGS);
                    self.play_handoff = Some(super::super::PlayHandoff {
                        request: crate::game_session::PlayRequest {
                            map_path: map_path.clone().into(),
                            flags: crate::game_session::PLAY_REQUEST_GATE_BIT,
                            game_type_flags,
                        },
                        adv_flags,
                    });
                    println!(
                        "PLAY-REQUEST-REGISTERED source=lan-chatroom map={map_path} flags={:#x} gate_bit=true (E-0323 C5 世界交接＋E-0229 面2⑧＋E-0338 LMLOAD-EV S6 两源同交接；COUNTDOWN-W 完成支挂载)",
                        crate::game_session::PLAY_REQUEST_GATE_BIT
                    );
                }
                true
            }
            super::super::lan::countdown::PendingChatroomStart::Client => {
                self.loading_map_path_pending =
                    self.lan_chatroom.as_ref().and_then(|c| c.map_path.clone());
                self.switch_with_audio(1, "lan-client-start-0x0b");
                true
            }
        }
    }

    /// 局域网网络宿主每帧泵（E-0325 增补一 C7）：把 [`LanNetEvent`] 同步进四屏运行态。
    /// 非阻塞；仅在屏 8/9/10/11（及装载屏延续房主态）时活跃。
    pub fn pump_lan_net(&mut self) {
        // 按屏决定是否需要驱动网络：屏 8 发现 / 屏 11 大厅（建房或已加入）/ 装载屏（开局前延续）。
        let active = match self.rt.mgr.current {
            Some(8) => true,
            Some(11) => true,
            Some(1) => self.lan_net.is_hosting() || self.lan_net.is_client(),
            _ => false,
        };
        if !active {
            return;
        }
        let events = self.lan_net.poll();
        for ev in events {
            match ev {
                super::super::lan_net::LanNetEvent::GamesUpdated(games) => {
                    if let Some(lj) = self.lan_join.as_mut() {
                        lj.discovered_games = games.clone();
                        lj.games = games
                            .iter()
                            .map(|g| super::super::lan::LanGameEntry {
                                game_name: g.game_name.clone(),
                                host_name: g.host_name.clone(),
                                map_path: g.map_path.clone(),
                                speed: g.speed,
                                adv_flags: g.adv_flags,
                                game_type: g.game_type,
                                stat_decoded: g.stat_decoded,
                                current_players: g.players_current,
                                max_players: g.slots_total,
                            })
                            .collect();
                        if lj.selected_game.is_some_and(|i| i >= lj.games.len()) {
                            lj.selected_game = None;
                        }
                        println!(
                            "LAN-GAMES-UPDATED count={} (E-0325 增补一 C7 UDP 发现)",
                            lj.games.len()
                        );
                        self.refresh();
                    }
                }
                super::super::lan_net::LanNetEvent::JoinedLobby {
                    my_pid,
                    slots,
                    player_names,
                    game_name,
                    map_path,
                    speed,
                } => {
                    let (client_display, client_meta, client_minimap) =
                        match self.lm_create_list.as_mut() {
                            Some(lmc) => {
                                let disp = (lmc.map_info_loader())(&map_path);
                                let meta = lmc.load_lobby_meta_for(&map_path);
                                let mm = lmc.resolve_minimap_for(&map_path, None);
                                (Some(disp), meta, mm)
                            }
                            None => (
                                None,
                                None,
                                super::super::minimap::MinimapImageSource::Cleared,
                            ),
                        };
                    if let Some(chat) = self.lan_chatroom.as_mut() {
                        chat.enter_joined(game_name, map_path, speed, slots, player_names, my_pid);
                        if client_display.is_some() {
                            chat.map_display = client_display;
                        }
                        chat.set_lobby_meta_and_minimap(client_meta, client_minimap, false);
                        self.refresh();
                    }
                    if self.rt.mgr.current == Some(8) {
                        self.rt.mgr.write_global_request(8);
                        self.switch_with_audio(11, "lan-client-joined-0x6f2d4db0");
                    }
                }
                super::super::lan_net::LanNetEvent::JoinRejected { error_key } => {
                    self.show_lan_error(error_key, Some(8));
                }
                super::super::lan_net::LanNetEvent::SlotsUpdated {
                    slots,
                    player_names,
                } => {
                    if let Some(chat) = self.lan_chatroom.as_mut() {
                        chat.apply_remote_slots(slots, player_names);
                        self.refresh();
                    }
                }
                super::super::lan_net::LanNetEvent::ChatReceived {
                    from_pid,
                    from_name: _,
                    text,
                } => {
                    if let Some(chat) = self.lan_chatroom.as_mut() {
                        // 屏 11 `case 9`：名按发送者 pid 查 `player_names`（查无＝"?"）、
                        // 消息规整后构行追加（增补四事实④；net 层随带名仅作事件载荷）。
                        chat.append_remote_chat(from_pid, &text);
                        self.refresh();
                    }
                }
                super::super::lan_net::LanNetEvent::GameStarting => {
                    // 客机同链（E-0341 事实④：全员收 0x0A→case6 武装→屏 11 倒计时
                    // tick 面——COUNTDOWN-W R205 前为即切屏 1＝跳 tick 面）。网络层
                    // 0x0A/0x0B 对到达即武装（事实① 瞬时过场；EV2 事实⑦ state 链
                    // 0/1→2→3→6＝[router+0xe4] 写方带全钉；EV3 事实⑪ op 索引：
                    // 0x1f→开局请求 handler `FUN_6f872cc0`＝写 2＋0x0A、0x20→倒计时
                    // 对 handler `FUN_6f872da0`→`FUN_6f8755a0`＝写 3＋0x0B、
                    // EnterPlaying＝6——Router_cb `0x6f871f70` ma 形 48 槽 op
                    // `0x1d..0x4c`、默认臂静默返 1；NetPlayer slot4＝分配包装旧读
                    // 作废〔EV3 事实⑬〕；EV4 事实⑰⑱：op 索引升级 35 槽 op→handler
                    // →语义全表（0x1d 建房提交/0x1e REQJOIN/0x21 LEAVEGAME/0x22→
                    // 广播 H→C 0x1C/0x25→逐他玩家 0x09 SLOTINFO/0x2b 装载完成类
                    // 报告/0x2c 限频门→广播 0x17/0x2d 下载槽推进/0x46 PONG 等 20 条
                    // 新域归属；勘正＝EV3「11 条有域归属」漏计 0x21 实为 12、
                    // 「其余 24 条」实数 20；分配器 0x6f120628＝Storm.dll!#401
                    // alloc thunk 五锚复钉；EV5/EV6 定谳面消费收口〔MENU-W15 R214〕
                    // ＝〔EV5 ⑥〕cb2 op 分派器 `FUN_6f860ff0`：0x06=PLAYERINFO 装载
                    // （0xE0 NetPlayer rec 双 sockaddr＋0x24B StartPlayer_NetClient_Net
                    // 记录插 [sess+0x124]）、0x0e=对局中 slot 位掩码同步族（工程名
                    // PLAYERLIST 非二进制名〔EV7 事实㊱〕·FUN_6f861ce0·state>6 门
                    // [sess+0x130]≥7·[+0x12c]>>1 容量门）、
                    // 0x14→FUN_6f8601c0 触发链；0x21 臂→FUN_6f86ac00＝leave-notify
                    // H→C op 0x1b 发送体；〔EV5 ⑦/EV6 (e)(f)〕DAT_6fbf1608＝Game
                    // 模板/清单链只读（全 .text 恰 1 读站）、DAT_6fbf1640＝Router
                    // 活动局表（18 读站全 mov 读形、写站全经寄存器间接＝插入原语
                    // FUN_6f870ae0；锁对象 0x6fbf162c）＋元素 0x200＝Net::NetRouter::
                    // Game（ctor 写 [this]=0x6fa67a04）；〔EV5 ②〕[sess+0x244]
                    // per-side 定谳＝旗属会话单域、按 param slot 分自支（写 1＋
                    // `[+0x2b8]` 单飞重发）/他支（写 0＋3000/10000ms 延迟重查）、
                    // builder 极性维持；〔EV5 ①〕[sess+0x130] 拆除回落终值 0 机械钉；
                    // 〔EV5 ③④/EV6 (a)〕组件表（0x6fa678d8 真 18 槽）slot9/11/12
                    // 三读者＝旗门下上行发送体 op 0x24（单 u32）/0x25（u16+定长
                    // blob）/0x1f（零载荷空体）＋H→C 0x1C=单 u32（u32 原语
                    // 0x6f04e1d0）、0x17=零载荷空体；〔EV5 ⑤〕EV2 ⑦「27 槽主表」
                    // 勘正＝0x6fa678b4 表基错位＋跨三段连读混记、真槽号=dword 序−9）；
                    // 〔EV7 定谳面消费收口〔MENU-W16 R216〕〕0x0e=PLAYERLIST 发送
                    // 面＝wrap FUN_6f86c1a0（vtable 形零直调）＋FUN_6f8501f0＝
                    // RaiseEvent(0xe,{u32,u16}) EngineNet 事件抬升形非 wire 发送
                    // 〔EV8 事实E8-⑧＋勘误裁定五落档＝「第二发送形」措辞勘正，
                    // event_id 0xe 与 W3GS wire op 0x0e 异名空间偶合同值；
                    // provider 域 5 caller＝join/断开状态机五容器；壳形 raw 钉
                    // push 0xe @0x6f850207→E8→0x6f84b9e0 @0x6f850209〕＋栈缓存
                    // 发送体 FUN_6f86b760←Router 广播助手 FUN_6f870250＝ACK 归并
                    // 体〔EV8 事实E8-③ 触发语境定谳＝Router_cb op 0x27 臂
                    // FUN_6f873f70（pending 链头插＋预算门）＋离开清扫臂
                    // FUN_6f8742b0（callers＝下载调度族 {FUN_6f86ec40,
                    // FUN_6f86f220}＋观察者退场尾体 FUN_6f875510）〕；载荷形
                    // {u32, u8 count, bytes[count],
                    // sockaddr 16B}＝块写 FUN_6f867120＋sockaddr16 接收侧零消费
                    // 定谳〔EV8 事实E8-⑥〕＝FUN_6f861ce0 读入即弃 handler 全程
                    // 零读取（「host 地址候选」接收侧不可证；发送侧源 struct
                    // +0x65 载荷语义沿留）；域勘正＝leave 编排骨
                    // FUN_6f85ed10＝cb1 op 0x15（EV6 事实㉚「cb2 侧」措辞勘正；
                    // cb2 分派器 case 表无 0x15＝唯一入路＝cb1 分派器 FUN_6f85e440
                    // 13 case switch 新登记〔ev4 Client_cb1 跳表 14 槽对合〕）＋
                    // 身份/sockaddr 仿函数比对 rebind FUN_6f85efb0＝cb1 op 0x37；
                    // 观察者退场臂 FUN_6f85e620；拆除尾段两通知体＝事件 kind 0x17
                    // 通知构造体 FUN_6f8509a0（唯一上行站 0x6f8622a6）＋全员装载
                    // 检查体 FUN_6f859e60（bit0 walk→分片传输门开 FUN_6f850780(1)
                    // ＋state 7 尾跳）；[client+0x288] 下载记录链 kind 谱＝
                    // 0=MAPCHECK 初始/1=可调度/2=上传态·+0x244=供者 slot/3=分片
                    // 接收中/4=下载态·+0x244=来源 slot/5=完成＋记录布局（+8 key=
                    // file_idx…+0x240 kind/+0x244 对端 slot/+0x248 已发 offset）＋
                    // 离场 walk 重置 {2,3,4}→1→C→H 0x42 MAPSIZE 重发（FUN_6f855670；
                    // FUN_6f85bec0 0x100000 持图标记清门）；截止窗延展原语
                    // FUN_6f845120 定谳＝[slot]+=interval＋15s/45s 双门＋param_1==0
                    // 回滚/param_1!=0 超时旗 *param_2=1（T10 (d) 500 门调用形 join；
                    // callers 7）；Router ctx 基 0x6fbf160c 定谳成立＝初始化站
                    // FUN_6f018f20＋访问器 thunk FUN_6f86fb40（b8+c3；REA xrefs 14
                    // ↔零桥 15 delta 恰 1＝访问器＝xrefs 假阴性实例）＋锁
                    // 0x6fbf162c=ctx+0x20；(p)(q) 运行期面维持登记；勘误裁定三/四
                    // 落档引用（{0.0,2^32} 无符号修正表〔shr 31 选表项〕/0x1b=
                    // 6A imm8 形；T9/T10 已按实值钉零对齐项）；〔EV8 定谳面消费
                    // 收口〔MENU-W17 R218〕〕勘误裁定五成立（见上 0x0e 行）＝
                    // 分派壳族 45 壳带 [0x6f84b9e0,0x6f84df80]＝壳(event_id,
                    // payload) 形〔E8-①：event_id caller push、payload 指针第二
                    // 参；acquire FUN_6f84f9f0 46 站↔deliver FUN_6f850ab0 45 站
                    // delta 恰 1；kind 字面已知六枚 {0xe,0xf,0x17,0x22,0x23,
                    // 0x2b}，余 39 壳沿留〕＋cb2 op 0x0d 链＝FUN_6f861c30→
                    // FUN_6f850fb0 {u8 count,bytes[count]}→事件 0x22 byte-list
                    // blob 通知（壳 FUN_6f84dea0 双通道闭〔E8-②〕）＝cb1 13 case
                    // 全表＋0x43/0x44/0x45=cb1/cb2 双表共用处理器＋语义名九枚
                    // 〔E8-⑦：0x01=H→C 0x46 中继骨/0x07=HandoffReady 链 pid 摘除
                    // /0x16=HandoffReady 条目文件信息装填/0x34=聊天通道/0x35=
                    // 玩家地址对更新/0x36=句柄匹配清/0x38=观察者字节写/0x39=
                    // 供者槽清＋截止重装〕＋cb1 注册站＝0x6f85a2d3 push
                    // 0x6f85e440∈FUN_6f85a21e 经 FUN_6f8455d0 挂接原语注册（零
                    // 直调双通道；体级沿留）＝下载记录 ctor FUN_6f85de40 全形
                    // （alloc 0x24c＝记录尺寸〔add eax,0x24c @0x6f85de58〕＋
                    // RTTI 实名 FileInfo::NetClient::Net〔池标签 0x6fbb7328〕＋
                    // 清零双 260B 路径串终止子）＋双 caller 臂（FUN_6f85b8f0 vt
                    // slot19 本机已有图 kind:=1／FUN_6f85f970 cb2 0x3d MAPCHECK
                    // 远端登记 kind:=0）＋入链站定谳 FUN_6f85d7b0＝ctor 内尾唯一
                    // 入路（EV7「[x+0x288] 零写站之谜」解＝插站经 box 指针
                    // [reg+4] 编码；box discipline 两槽对合沿留〔E8-⑤〕）＋
                    // 节点析构 FUN_6f85bb90（kind≠5∧已收<总长→FUN_6f850280(
                    // 0x37,…) 未完成清理登记））
                    // 〔EV9 定谳面消费收口〔MENU-W18 R220〕〕勘误裁定六两面
                    // （EV8 原文不回改本节为准＝五壳普查址 +8 漂移勘正→真入口
                    // −8 {0x6f84c380/460/540/620/700＝55 8b ec 函数序}＋
                    // 0x6f850df0 带外非带内 >0x6f84df80）＝〔E9-①〕壳族带
                    // 44 壳 kind 全谱＝全部单 wrapper（0x6f850xxx 薄壳族
                    // FUN_6f8501f0..6f8510d0；kind 站前 push imm 机械提取
                    // 44/44＝{0x1..0x1c,0x20..0x2f} 两两不重＋0x1d 无壳站；
                    // wrapper 变体面＝6f8505b0 thiscall／6f850650 ECX=EDX
                    // 透传／mini 三壳；kind 语义名已知七枚 {0xe,0xf,0x2b,
                    // 0x17,0x22,0x23,0x2d}）＝〔E9-②〕0x6f850df0＝带外动态
                    // kind 变体（deliver (param_1!=0)+0x1e∈{0x1e,0x1f}＝
                    // caller FUN_6f8628a0 站 0x6f862cce param_1=(op==0x0C)
                    // 旗；载荷原语 6f04e050/6f04ea40 直写＝无共享打包器之因）
                    // ＋0x6f83f8e0 归属＝record 构造原语〔E-0219/E-0319 引证
                    // 不扩面〕＝〔E9-③〕链 box discipline 定谳＝哨兵节点
                    // 本体＝box+4（client+0x284＝EV8「前插锚」正名）＋
                    // [client+0x288]＝哨兵.next＝walk 头（EV8「尾槽」正名
                    // 头槽）＋mode1=头插/mode2=尾插＋ctor 双站 arg1=2（站
                    // 0x6f85ba3b/0x6f85fa5c 站前序 push 2）＝下载记录链两臂
                    // 全尾插＝〔E9-④〕FUN_6f86b760 全形＝体头 EDX→edi（8b fa
                    // @0x6f86b78e）/ECX→ebx（8b d9 @0x6f86b790）＋帧
                    // {u8 0xf7（68 f7 00 00 00 @0x6f86b7f6）}{u8 op 0x0e}
                    // {u32 占位→FUN_6f04ecb0 回填}{块载荷}＋发送站
                    // FUN_6f1648e0 @0x6f86b875＝e0325 未决① 全闭（合并帧
                    // wire op=0x0e；与 cb2 接收侧 0x0e〔PLAYERLIST〕双语境
                    // 并存登记不裁合）＋0x6f8707cc 站装载四钉（lea eax,
                    // [ebx*8]→mov esi,[ebp+eax-0x100]＝组代表→lea edx,
                    // [ebp-0x84]＝组栈载荷→mov ecx,[esi+0x3c]＝发送目标
                    // 域＝EV8 失步面收口）＋sockaddr16 发送侧定谳＝源
                    // struct +0x65 逐帧原样携带（接收侧零消费维持）＝
                    // 〔E9-⑤〕FUN_6f85a21e＝内点→容器 FUN_6f85a1b0（539B
                    // case{0..3}；case1 连接建立臂挂接 FUN_6f8455d0(...,
                    // FUN_6f85e440,0)＝EV8 注册站宿主；else 支 Ordinal_578
                    // IP 串）＋FUN_6f8455d0＝wire 帧流接收泵（帧头
                    // {u8}{u8}{u16le} 门 [4,0xfff]＋4B 部分头暂存
                    // [slot+0x20]＝逐帧回调分派；四宿主 {cb1,6f863640,
                    // 6f864be0,6f86f220}）＝〔E9-⑥〕cb1 解析族七体全同形
                    // 谓词（勘正候选七消费〔MENU-W19 R222·E10-④〕＝谓词＝
                    // 游标==入口 EDX＝严格消费长度门〔比较槽 [-0x10]＝栈流
                    // 对象游标域 obj+0x14 读原语逐读递增、[-0x14]＝入口 EDX
                    // ＝期望消费长度；「读值==EDX 期望值」措辞勘正，E9-⑥
                    // 原文不回改本节为准；锚值零改〕）＋流读原语谱定谳
                    // （FUN_6f04d3b0=读u8/FUN_6f04d4f0=读u32/
                    // FUN_6f04d420=读u16；thiscall ECX=流对象 游标域
                    // [obj+0x14]）＝〔E9-⑦〕FUN_6f850280
                    // ＝RaiseEvent(0x2d,{子码,idx,path1[260],path2[260],
                    // u32×5}) 薄壳（打包器 6f83ed90）＋0x37＝事件 0x2d 载荷
                    // 首域子码非事件 kind（四站子码 {0x6f85bafe=1/
                    // 0x6f85bbcb=0x37/0x6f85bd64=1/0x6f85e9a6=esi 寄存器
                    // 字面未提取}）＝勘正候选六消费落注＝e0325 L155
                    // 「0x6f850df0(len,is0x0C,tick) 发 0x27 ACK」措辞勘正
                    // 指针（deliver 实为 {0x1e,0x1f}〔E9-②〕非 0x27；
                    // 0x27 wire ACK 真发送体＝e0325 上行发送体 0x6f8640b0
                    // 维持；kind 0x27 专用壳 0x6f84d260/wrapper
                    // FUN_6f850a70 新登记；双路关系待验沿留；同裁注记指针
                    // 落 e0325.md）
                    // 〔EV10 定谳面消费收口〔MENU-W19 R222〕〕七面＋勘正候选
                    // 七消费（上 E9-⑥ 行正名）＝〔E10-①〕泵四宿主挂接语境
                    // 全定谳＝cb2 宿主 FUN_6f863640（case1 挂泵回调＝
                    // FUN_6f860ff0〔cb2 op 分派器事实㉘ join〕）／三通道宿主
                    // FUN_6f864be0（case1 挂泵回调＝FUN_6f8616d0 新分派器
                    // 登记；case2＝FUN_6f861720 退场清理〔WSIM-EV22 join〕）／
                    // NetRouter.cpp 宿主 FUN_6f86f220（Ordinal_401(0xe0,…)
                    // 建 0xe0 路由自记录；case1 挂泵回调＝FUN_6f871f70 路由
                    // 侧帧分派器新登记；case2＝FUN_6f8742b0；param_3==0∧
                    // param_4!=0 臂＝FUN_6f8711e0→FUN_6f867540＋玩家链
                    // 0x11 stride 拷贝）＋cb1 宿主 FUN_6f85a1b0→
                    // FUN_6f85e440〔E9-⑤〕＝四宿主全表；四宿主 .text 零直调
                    // （E8+E9 raw 0 站）＝fn 指针注册入路实锤＋imm32 注册面
                    // ＝{FUN_6f85cde0 vt+0x38 挂接段/FUN_6f85a560 重指段/
                    // FUN_6f85b2e0（NetClient::Game vt s18）/Router 域
                    // FUN_6f875xxx}＝〔E10-②〕FUN_6f85a1b0 上行 caller＝
                    // 零直调双通道闭（REA callers 空↔E8+E9 raw 0 站）＋
                    // FUN_6f85dc30＝[ECX+0x34] 链逐节点 [node+0xc]==param_1
                    // 查找体级（命中写存在旗返节点/未命中写 −1）＋
                    // FUN_6f85e2e0＝全局会话链 DAT_6fbf146c 查 [ECX+0x40]
                    // 命中清 [ECX+0x5c] bit0＝〔E10-③〕FUN_6f85bc80＝下载
                    // 记录开档臂体级（会话链查→FUN_6f85c2b0 查重→kind
                    // 0x2b 事件〔E8-⑧ join〕→FUN_6f84f0f0 开档二支＝返 0→
                    // Ordinal_401([rec+0x214],…) 分配下载缓冲→[rec+0x238]/
                    // 非 0→[rec+0x23c]=[rec+0x218] 续传＋FUN_6f850280(1,…)
                    // ＝E9-⑦ 第四站全形→[rec+0x240]=1 armed→FUN_6f85bec0）
                    // ＋FUN_6f85e700 esi 源＝FUN_6f84f7a0 落盘体返回值
                    // （mov esi,eax @0x6f85e98e＝子码运行态传值非字面）＝
                    // 〔E10-④〕parser 槽形逐槽对位（帧槽 [-0x24]=流对象
                    // vtable/[-0x20]=入口 ECX/[-0x14]=入口 EDX/[-0x10]=0＝
                    // 游标域 obj+0x14；compare 序列 @0x6f8536fa；出参结构＝
                    // caller 压栈 `lea eax,[ebp-0x20]; push eax`；reader
                    // 出参栈传写原始地址＝u8 mov [eax],cl/u32 mov [eax],ecx/
                    // 16B blob FUN_6f83ded0→FUN_6f04dc60(EDX,0x10)；组合体
                    // FUN_6f8663c0=25B {u8@0+blob16@1+u32@0x11+u32@0x15}/
                    // FUN_6f8664e0=u8+u32；parser caller 面＝FUN_6f8536a0
                    // E8 恰 2 站 {0x6f85ec0b∈cb1 分派器 FUN_6f85e440,
                    // 0x6f86046e∈cb2 op 0x16 handler FUN_6f860450＝
                    // ev4-sidemap 全表 join}）＝〔E10-⑤〕0x6f850df0 四参形
                    // 全定谳（arg1=(op==0x0C) 旗〔E9-② 维持；sete al
                    // @0x6f862cc4〕/arg2=帧流首 u16 [ebp-0x41c]（movzx esi
                    // @0x6f862c9d＝读包装 FUN_6f866590→FUN_6f04d420 出参槽
                    // ＝EMA tick 累计样本源 e0325 join）/arg3=[ebp-0x444]＝
                    // 载荷指针/arg4=[ebp-0x438]＝载荷长度；crc 门＝第二 u16
                    // [ebp-0x418]==crc32(payload,len−2) 低16（cmp
                    // @0x6f8629b5＝e0325「u16 帧头校验」真核 join）；EMA 写
                    // 站 [client+0x13c]=(7×[node+0x58]+首u16)>>3（mov
                    // @0x6f862cc7）；GetTickCount 经 FUN_6f154d30
                    // @0x6f862a4b→[-0x418]＝Ghidra 伪码 local_41c 槽名漂移
                    // 注记（[-0x41c]=首 u16 出参槽/[-0x418]=第二 u16＋
                    // GetTickCount 复用槽；Ghidra local 名不可直接当字节槽
                    // 引用）；e0325 三参措辞 (len,is0x0C,tick) 位次全错位＋
                    // 尾参长度域缺＝勘正落 EV10 节原文不回改本节为准）＝
                    // 〔E10-⑥〕kind 0x27 双路关系闭合＝三记号同值异域互不
                    // 耦合（①wire op 0x27 ACK＝CNetClient::Game 虚方法
                    // slot 33＝FUN_6f8640b0 体级帧构造 {u8 0xf7}{u8 0x27}
                    // {u32 _Size=(param_2+5)&0xffff}{尾载荷}＋state>6 双门＋
                    // 0x1a0/0x1a4 冲账域＋FUN_6f862ec0/FUN_6f1648e0 发送链
                    // ——零直调＋全文件恰 1 imm32 @.rdata VA 0x6FA6791C＝
                    // NetClient::Game vft 0x6FA67898+0x84〔e0231 RTTI join〕
                    // ②EngineNet 事件 kind 0x27＝玩家离房拆除通知事件＝
                    // 唯一站 0x6f85a71e∈FUN_6f85a560（双通道闭；thiscall
                    // ECX=[ebp-0x4c]）③动态 {0x1e,0x1f}＝0x0C/0x48 输入
                    // 处理臂＝e0325 L155 措辞混淆源定谳＝候选六「双路关系
                    // 待验」全闭；新面＝FUN_6f8628a0 兼抛 kind 0x2a
                    // （FUN_6f850a10 @0x6f862c70，[client+0x1b0]!=0→清门＝
                    // 置位方沿留））＝〔E10-⑦〕37 kind 上行 callers 全谱＋
                    // 语义名衍生表 34/37 具名（全部「衍生」非观察名：低段
                    // 0x1..0xd＝NetProvider 层 13 枚〔0x1 连接态/0x2 断开/
                    // 0x3 搜索启动/0x4 定时器拆除臂/0x5 provider 状态 5 臂/
                    // 0x6·0x7·0x8＝GameAd 新增·更新·移除/0x9·0xa＝延迟
                    // 枚举武装·完成/0xb·0xc＝主机请求节点新建·更新/0xd
                    // 节点处理〕；高段 0x10..0x2f＝client 会话对局 21 枚
                    // 〔0x10 会话建立装载/0x11 provider 连接收尾/0x13 状态
                    // 3→2 迁移/0x16 收 0x06/0x18 玩家就绪位/0x19 SLOTINFO·
                    // 装载/0x1a 倒计时开始/0x1b 装载完成/0x1c 全员就绪/
                    // 0x20 聊天消息/0x24 lag 屏/0x25 lag 归零/0x26 lag 解算/
                    // 0x28 移交记录/0x29 倒计时域/0x2a 冲账清/0x2c·0x2e＝
                    // cb2 0x40·0x47/0x2f 对局态输入 journal〕；0x12/0x14/
                    // 0x21 三枚零静态 raiser（双通道闭）归他机运行期入路；
                    // EV10 新沿留 (i)–(vii) 接转下一取证窗）
                    // 〔EV11 定谳面消费收口〔MENU-W20 R224〕〕EV10 七沿留 (i)–(vi)
                    // 全闭＋勘误候选八/九消费（EV10 原文不回改本节为准；上
                    // 「三枚零静态 raiser」行读法指针见 E11-②）＝〔E11-①〕
                    // [client+0x1b0] 批量泵武装/挂起旗全生命周期＝置位站恰 1
                    // ＝watchdog state-7 臂 FUN_6f85a9b0（state7 门
                    // @0x6f85aba5→GUID 门 node+0x90 vs DAT_6fa66bc8
                    // 〔FUN_6f840450＝16B memcmp 谓词＝mov edx,0x6fa66bc8
                    // @0x6f840455 dword×4 环〕→4000ms 泵钟基双查
                    // [client+0x1ac] @0x6f85ab34/ab51→未武装门 @0x6f85ab5e→
                    // 写 1 @0x6f85ab69→kind 0x29 wrapper FUN_6f8510d0 即抛
                    // @0x6f85ab73＝事件与置位成对、wrapper this=
                    // [client+0x58] 子对象）＋清零站恰 3 {journal 臂
                    // FUN_6f8628a0 门 @0x6f862c4b 清→kind 0x2a wrapper
                    // FUN_6f850a10 @0x6f862c70＋泵钟基 [client+0x1ac]=now
                    // 重置 @0x6f862c58/拆除体 FUN_6f85b740 门 @0x6f85b7af→
                    // @0x6f85b7c4/Router 侧清场臂 FUN_6f86c6e0 @0x6f86c78e
                    // 无 0x2a〔callers {0x6f871cb0,0x6f874e70}〕}＝0x29/0x2a
                    // 事件对与旗写清逐站成对＝〔E11-⑥〕批量泵 FUN_6f85c2d0
                    // 体级闭＝门 [*([this+0x148])+0x3c]!=0∧[this+0x210]!=0
                    // →逐节点 delay＝积高 dword>>10（mov eax,0xD1B71759
                    // @0x6f85c2f6/imul ecx,[edi+0xc],0x3e8 @0x6f85c2fb/
                    // mul ecx→mov eax,edx/mov edx,0xC8/shr eax,10/cmova
                    // ＝max(0xc8,·) 全序＝>>42 对合 batch_wait_ms 既有式）→
                    // 截止窗延展原语 FUN_6f845120(0,&delay) @0x6f85c326
                    // 〔EV7 (n) join＝定制 delay 臂非 15s/45s 双门〕→turn
                    // 发送臂 FUN_6f863da0 @0x6f85c333 逐节点→尽
                    // [this+0x210]=0；caller 四站 {0x6f85abcd,0x6f85c649,
                    // 0x6f864072,0x6f8641e8}＝e0325 事实⑦ join＝〔E11-②〕
                    // kind 0x12/0x14 wrapper 各恰 4 站全落 .rdata 成对相邻
                    // dword {0x6FA6751C/20,0x6FA67618/1C,0x6FA676EC/F0,
                    // 0x6FA677F8/FC}＋四表尾邻类名串 NetProviderLOOP.cpp/
                    // BNET.cpp/LTCP.cpp/.cpp＝NetProvider 四类 vft 尾块双槽
                    // ＝勘误候选九消费＝上「三枚零静态 raiser」读法收窄为
                    // 「零直调、有 .rdata vtable 登记站」（0x21 三通道全负
                    // 维持）＝〔E11-③〕FUN_6f85cde0 注册语境全形＝pump 原语
                    // FUN_6f164620/6f164670 新登记（0x164xxx 族两件）＋分派
                    // 器 fn 指针写 [param_1]=0x6f8616d0 @0x6f85c44a＝唯一
                    // 登记入路（E8/E9 零站＋.text imm32 恰此 1 站）＋
                    // push 0x6f863640→push edi→call [edx+0x38]（FF 52 38
                    // @0x6f85d07f）＝vt+0x38 虚调用实锚＝E10-①「vt+0x38
                    // 挂接段」名称由来落位＝〔E11-④〕FUN_6f85dc30 宿主＝
                    // 全局管理单例 0x6fbf1438（四 caller ECX 逐站 mov ecx,
                    // 0x6fbf1438 {0x6f85a306,0x6f8637aa,0x6f85ac0c,
                    // 0x6f862694}；[单例+0x34]=0x6fbf146c＝全局会话链头
                    // 〔EV3 L27 join〕；锁 0x6fbf1458 三站钉〔EV3 slot13
                    // join〕）＋FUN_6f84f7a0 落盘体码表 {1=成功/0x2C=44
                    // CreateFile 失败/0x35=53 写失败→删档支 FUN_6f156530}
                    // ＝E10-③ esi 源闭＝〔E11-⑤〕FUN_6f8628a0 帧流静态面＝
                    // [-0x434]=0x6f95211c（cb1 parser 同 vtable join）＋游标
                    // [-0x42c]=0＋[u16 A][u16 B=crc][payload] 读序＋超长门
                    // cmp esi,0x5ae @0x6f8628f2（len−2≤1454＝1460 域）＋A 非
                    // len 静态旁证＝〔E11-⑥〕十体体级全闭＝6f861460 断开臂
                    // （[this+0x3c]==EDX 事件码门→0x100000 清向→三重门→
                    // FUN_6f85b740 拆除 vs lag 臂 {FUN_6f8638e0→state→9 携
                    // [+0x58]→3000ms FUN_6f864980〔EV5 join〕}）/6f8616d0
                    // 三通道分派器（byte1→6f8617b0→门 FUN_6f852c50→
                    // FUN_6f856d30＝EV8 0x01 H→C 0x46 中继骨 join/byte 0x1b
                    // →6f860810 恒 0 桩/default 2；ret 0x14）/6f874630
                    // Router 会话虚分发臂（脱链 FUN_6f875910→vtable slot0
                    // 虚调用携 node FF 12）/6f870bd0 Router epoch 分配+入链
                    // （Router 域布局 {+0x18 epoch,+0x1c wrap 旗,+0x20/
                    // +0x24 双锁,+0x30 记录链头,+0x34 id census,+0x38 会话
                    // 链}）/新面 6f86a690＝H→C 0x15 帧构造发送体（push
                    // 0xf7/0x15→真发送站 FUN_6f1648e0；cb1 op 0x15 域
                    // 〔E9-⑤〕对偶发送面）/6f863da0＝wire 0x26 turn 帧发送
                    // 臂（push 0xf7 @0x6f863e38/push 0x26 6A imm8 形
                    // @0x6f863e4c＋u32 len＋tick u32 写体 FUN_6f867170→
                    // FUN_6f1648e0）/6f862ec0＝ClientTurnsSync unlink＋
                    // TInstanceRecycler<ClientTurnsSync> 释放（0x74B＋RTTI
                    // .?AUClientTurnsSync@Net@@ @0x6fbb72d8）＝勘误候选八
                    // 消费＝E10-⑥「FUN_6f862ec0 发送」语义名误标（真发送
                    // 站=FUN_6f1648e0 维持；上 E10-⑥ 行发送链措辞指针勘正）
                    // ＋6f860450＝cb2 op 0x16 handler 体级（parser
                    // FUN_6f8536a0 门→state9 门→[sess+0x274] HandoffReady
                    // 条目→FUN_6f862490 装填＝EV8 0x16 join→成功返 2）＋
                    // 6f867540/6f8673b0＝HandoffReady_PLAYER 槽 setter＋
                    // 0x11B/条 grow（param×17＝玩家链 0x11 stride join）＋
                    // 新 RTTI .?AUHANDOFFREADY_PLAYER@Net@@ @0x6fbb7374＝
                    // HandoffReady 族第三实名＋新面 wire 0x0C/0x48 输入臂
                    // thunk 对 FUN_6f861800/6f861820（6A 0C/6A 48→call
                    // FUN_6f8628a0 双站＝E10-⑥ ③「{0x1e,0x1f}=0x0C/0x48
                    // 输入处理臂」实体化）＝EV11 新沿留 (a)–(f)＋(vii)(viii)
                    // 运行期维持接转下一取证窗
                    // 〔EV12 定谳面消费收口〔MENU-W21 R226〕〕EV11 新沿留
                    // (a)–(f) 全闭（上「接转下一取证窗」行由本段收口；EV11
                    // 原文零改）＝〔E12-①〕(a) 严格消费长度门族四体＝144B
                    // 同模板（0x60B 前缀掩蔽 {SEH scope VA@+6, reader E8
                    // @+0x55} 后逐字节全等）＝{FUN_6f852c50=u32 门（reader
                    // 0x6f8661e0→E8@+4→FUN_6f04d4f0 读u32）/FUN_6f853cd0=
                    // u8+u32 门（reader FUN_6f865b70）/FUN_6f853ac0=u8+u32
                    // 门（EV10-④ reader 组合体 join）/FUN_6f853c20=u32+u32
                    // 门}；模板体＝序言 SEH→vft 写 [ebp-0x24]=0x6f95211c 双
                    // 站（@0x6f852c76/0x6f852cbc＝CDataStore，e0319 G7
                    // join）→expected=[ebp-0x14]/consumed=[ebp-0x10]→
                    // reader→cmp consumed==expected sete bl @0x6f852cb9＝
                    // 勘正候选七「严格消费长度门」同族四例→cap≠-1→call
                    // [0x6f952120]（CDataStore slot1 InternalDestroy，
                    // e0319 join）@0x6f852cd8→返 bool；852c50 callers E8
                    // 恰 3 站 {0x6f85f750∈FUN_6f85f730＝cb1 族臂新登记
                    // （门→6f856d30 H→C 0x46 中继骨 EV8 join）,0x6f8609f1
                    // ∈FUN_6f8609e0,0x6f8617c1∈FUN_6f8617b0}＝REA ev33-f
                    // 双通道对合＋GUID 块 DAT_6fa66bc8 16B＝全零（PE 直读）
                    // ＝NULL-GUID 静态面（看门狗 GUID 门实为 node+0x90==
                    // 零块比较；运行期写值归他机；imm32 全镜像恰 1 站
                    // @0x6f840456＝E11-① join）＝〔E12-②〕(b) cb2 分派器
                    // FUN_6f860ff0 索引基定谳＝movzx al/dec eax（index=
                    // op−1）@0x6f860ff3..0x6f860ff9→byte map 0x6f861408
                    // （0x51 项）→dword 表 0x6f861370（38 槽；槽值＝分派
                    // 器内桩址非 handler 直址〔消费窗直读定形：slot0=
                    // 0x6f861017 等〕，证据表 handler 地址系桩内转发解析
                    // 后终点）→op 全表机械重解 37 非默认 op＝e0325「37
                    // 包」对合（01→6f8609e0/02→6f85f790/03→6f85f780/
                    // 04→6f860610/05→6f860500/06→6f860a80〔EV5 join〕/
                    // 07→6f860d50/08→6f860d70/09→6f860030/0a→6f85ff70
                    // 〔EV2〕/0b→6f860100〔EV2〕/0c→6f861800 thunk/0d→
                    // 6f861c30〔EV8〕/0e→6f861ce0〔EV6〕/0f→6f860820/
                    // 10→6f861920/11→6f861840/13→6f85ff30/14→6f8601c0
                    // 〔EV4〕/16→6f860450〔EV11〕/17→6f85e250〔EV4〕/
                    // 18→6f860360〔EV4〕/19→6f8602e0/1a→6f861520/1b→
                    // 6f860810 恒 0 桩/1c→6f85fec0/3d→6f85f970/3e→
                    // 6f85fd70/3f→6f85fc50/40→6f85fb50/43→6f85e700/44→
                    // 6f85ea30/45→6f85eaf0/47→6f860840/48→6f861820
                    // thunk/50→6f8616b0/51→6f862060；op {12,15,1d..3c,46,
                    // 49..4f}→default；在库 join 行 9/9 零漂移）＋
                    // FUN_6f861520＝cb2 op 0x1a handler＝wire-op 预分派
                    // 宿主（EV11「0x6f8615c6 宿主体」闭合）：读 1B op→双
                    // 级跳表＝byte 表 0x6f86165c（op7→slot0/0x0C·0x48→
                    // slot1/0x50→slot2/其余→slot3 default）→dword 表
                    // 0x6f86164c 4 项→臂三体＝case7 E8→FUN_6f862730
                    // @0x6f8615e2/case 0x0C·0x48 E8→FUN_6f8628a0
                    // @0x6f8615c6（EV11 第三 caller 站 join；六实参形）/
                    // case 0x50 E8→FUN_6f8627c0 @0x6f8615fe/ret 0xc
                    // @0x6f861649＋FUN_6f861840＝cb2 op 0x11 handler＝
                    // lag(state8) 截止延长臂（REA callers 恰 1 {0x6f860ff0}；
                    // 门 FUN_6f853cd0 out &[ebp-8]={u8 op byte,u32 新截止}）
                    // →锁 0x6fbf1458（EV3 slot13 join）@0x6f861877→
                    // state==8 门 @0x6f86189e→lag 域 [sess+0x11c] 逐节点
                    // op byte 匹配→[node+0x88]=min(45000=0xAFC8,max(old,
                    // new)) @0x6f8618da..e4＝EV7 (n) 45s join→[node+0x80]
                    // &2 @0x6f8618ea→FUN_6f8654f0（bit1 清 @0x6f8654fc＋
                    // 会话计数 dec @0x6f865503＋归零→mov edx,7 call
                    // FUN_6f85c620＝state setter EV4 (j) join＝lag 解算收
                    // 尾回 state7）＋臂族体级＝862730（门 853ac0→锁→全
                    // 局链查→862d90 委托＝state≠10 门/state9∨{10∧p3==0}
                    // →862340〔EV8 0x07 join〕/state>7→journal 85dba0
                    // 〔E10-⑦ join〕→逐节点 [node+0xb4]==op byte→
                    // [node+0x44] u32 写→8620e0 尾通知）/8627c0（0x100000
                    // 持图旗门 EV22 (b) join @0x6f8627ca＋门 853c20→state
                    // 过滤 {p4==0→{7,8}, else 10}→锁内四调用→返 2 ret
                    // 0x10）＝〔E12-③〕(c) pump 臂装载原语体级＝
                    // FUN_6f164620/6f164670 薄壳 19B（test ecx,ecx→零→
                    // push 0x57+E8→0x6f120622 Ordinal_465 断言 thunk→
                    // push edx+E8→impl ret）→impl 6f165a10/6f165bf0 64B＝
                    // IAT [0x6f94e1a4] InterlockedCompareExchange 自旋位
                    // 锁 [host+0x38] 低位 acquire→inc→[host+0x3c]/
                    // [host+0x40]=arg @0x6f165a42/0x6f165c22 ret 4＋批量
                    // 泵门写读对合＝[[client+0x148]+0x3c]（mov eax,
                    // [esi+0x148] @0x6f85c2d7/cmp dword [eax+0x3c],0
                    // @0x6f85c2dd）恰为 6f165a10 安装域（E11-⑥ 泵门域闭
                    // 合＝泵门读的旗即本原语装的值）＋callers REA {6f164620
                    // ←{6f85a560,6f85c360}; 6f164670←{6f85a560,6f85c360,
                    // 6f85ed10,6f85efb0,6f86f220,6f874de0}}＝〔E12-④〕(d)
                    // FUN_6f86c6e0＝Net::NetRouter::Game 对象原位重置体
                    // （EV11 清零站③体级）：[edi]=0x6fa67a04 vft 恢复
                    // @0x6f86c71f（EV5 (q) RTTI join）＋byte 清 {+0x14,
                    // +0x34,+0x44}＋[+0xcc]=0x14＋list1 [+0xd0..d8] 自哨
                    // 兵 {0,&自,~&自}（89 00/F7 D0 @0x6f86c744＝MENU-EV17
                    // join）＋cookie 157040＋u16 [+0x100] 清＋list2
                    // [+0x1b0..b8]（C7 87 B0 01 00 00 00 00 00 00
                    // @0x6f86c78e＝E11-① 第三清零站 join）＋list3＋
                    // TExtraInstanceRecycler<Net::SyncEvent> vft
                    // [+0x1d0]=0x6fa67838＋[+0x1e8]=-1＋list4＝衍生命名
                    // 精化＝对局拆场后 Router 侧嵌入式 Game 原位重置（无
                    // 0x2a 广播＝Router 内务不广播；callers {0x6f871cb0,
                    // 0x6f874e70} 复钉）＝〔E12-⑤〕(e) CDataStoreCache<
                    // 1460> vft＝0x6f973210（e0319 事实⑦ G7 在库引闭＝
                    // EV31 漏检补账；复钉三锚 [0x6f97320c]=COL 0x6fa7aebc/
                    // [0x6f973210]=slot0 6f2522a0/[0x6f973214]=slot1
                    // 6f2521a0）＋86a690 vft 写两站 @0x6f86a708/0x6f86a7b0
                    // ＋slot0 虚调用 FF 15 @0x6f86a720（InternalInitialize
                    // 装载体）＋FUN_6f866f00 体级（ECX=cache/EDX=src＝GUID
                    // 块指针：6f04e1d0×3 @0x6f866f08/f12/f1c＝dword 追加
                    // 写原语 WSIM-EV24 join＋push 0x10+EDX=&GUID[3]→
                    // 6f8659f0 +0x10 臂）＋EDX 直通（86a690 入参原样转传）
                    // ＋三 dword 源域＝Router host FUN_6f86f220 逐节点 17B
                    // 记录 {u8 [node+0xb4],u32×4 [node+0x90..0x9c]}＝节点
                    // GUID 块（[node+0x90]＝E11-① GUID 门读域同块 join；
                    // 步进 0x11 走 [sess+0xcc] 索引表；call 86a690 恰 1 站
                    // @0x6f86f46f）→wire 0x15 帧载荷＝{u8 0xf7}{op 0x15}
                    // {u32 0}+GUID 前 3 dword（6f866f00）+6f8659f0(&GUID[3],
                    // 0x10)＝衍生命名「节点 GUID 携带帧（Router host→H 逐
                    // 节点发送）」＋callers E8 恰 2 站 {0x6f86a765∈86a690,
                    // 0x6f86be5d∈FUN_6f86be30＝wire 0x15 帧第二构造站新登
                    // 记（ECX 方法形＋backfill=[ECX+0x10]+param_2 short）}
                    // ＝〔E12-⑥〕(f) 批量泵 delay 倒数除法精确商域闭＝
                    // 0xD1B71759＝3518437209＝ceil(2^42/1250)（magic 误差
                    // e=146）⇒hi32>>10 两形式等价＝floor(0.8·v)（消费窗
                    // 纯数值复算全 v∈[0,0xffff] 逐值精确；首个分歧
                    // x0=30,123,606,249 域外现 +1 偏差；v=250→floor
                    // (0.8·250)=200=0xc8 恰为下限钳值）⇒delay(v)=max(0xc8,
                    // floor(0.8·v)) 全式闭＝batch_wait_ms 既有式逐位对合
                    // 维持公式零改＝消费侧直读勘误候选两件登记不裁定
                    // （「and [edx+0x80],0xfffffffd」实 ModRM=A7=edi 域/
                    // 「dec [ecx+0x23c]」实 ModRM=8E=esi 域＝域/效果不变，
                    // 归下一取证窗裁定）＝EV12 新沿留（低优）接转下一取证
                    // 窗（cb2 未逐 handler 体级集 {6f8609e0,6f85f790,
                    // 6f85f780,6f860610,6f860500,6f860d50,6f860d70,6f860030,
                    // 6f860820,6f85ff30,6f8602e0,6f85fec0}＋四未名臂体
                    // {850dc0,850ef0,8659f0,86be30 上行 caller}＋853ac0
                    // 第三站容器 {0x6f85f597,0x6f875624}＋(vii)(viii) 运行
                    // 期维持）
                    // 〔EV13 定谳面消费收口〔MENU-W22 R228〕〕EV12 新沿留
                    // （低优）全闭（上「接转下一取证窗」行由本段收口；EV12
                    // 原文零改）＝〔E13-①〕勘误候选两件裁定成立＝
                    // FUN_6f8654f0 lag 收尾体寄存器名定谳（AND dword
                    // [EDI+0x80],0xfffffffd @0x6f8654fc＝83 a7 80 00 00 00
                    // fd〔/4 reg=EDI〕＋前导 mov edi,edx @0x6f8654f8＝EDX
                    // 节点域直通；DEC dword [ESI+0x23c] @0x6f865503＝ff 8e
                    // 3c 02 00 00〔FF /1 rm=ESI〕＋前导 mov esi,ecx
                    // @0x6f8654fa＝ECX 会话域直通）＝E12-② 文本寄存器名两
                    // 处勘正域语义不变（节点 bit1 清＋会话计数 dec）＝〔E13-②〕
                    // (a) cb2 12 handler 体级全闭＋严格消费长度门族 4→12 员
                    // 扩谱（八新员 {852db0(op 0x02),8538b0(04),853800(05),
                    // 853b70(08),853330(09),8531d0(13),853540(19),853120
                    // (1c)}＝masked-0x60 模板逐字节全等〔SEH scope VA@+6＋
                    // reader E8 rel32@+0x56（E8 码@+0x55）两窗掩蔽〕＋内嵌
                    // reader 6f866 带 {866220/866450/866440/866500/866370/
                    // 866350/8663a0/866340}）＋op→载荷形表（内嵌 reader 原
                    // 语序列机械解）{01:u32/02:{u32,u32,u8 slot,16B 块}=
                    // 25B/04:{变长串,u8 slot,16B 块}/05:u32/08:u8 pid/09:
                    // 变长串/13:u32 弃/19:空 reader/1c:u32}（0x11:{u8,u32}
                    // ＝E12-① 已闭）＋原语三新钉 {FUN_6f83ded0＝16B 块读
                    // （56 6a 10 52 8b f1→E8→6f04dc60）/FUN_6f22f880＝变
                    // 长串读（6f04d420 读 u16 len→0x80 钳 cmp ax,cx→
                    // 6f04dc60 拷贝＋len word 写 [edi]）/FUN_6f83eb10＝16B
                    // 块追加（→6f04ea40＝EV26 三载荷体原语 join）}＋语义面
                    // 逐 op＝op01 心跳戳刷新臂（门 852c50 站 0x6f8609f1→
                    // 856d30 H→C 0x46 中继骨 EV8 join→锁 0x6fbf1458 站
                    // 0x6f860a25→6f154d30 GetTickCount thunk 站 0x6f860a4e
                    // 〔EV26 勘误二 join〕→[node+0x178]=eax 站 89 86 78 01
                    // 00 00 @0x6f860a53＝+0x178 心跳戳域新钉→返 2）/op02
                    // 远端入座装载臂（门 852db0 站 0x6f85f7b8→门谱
                    // {state<3,[node+0x244]!=0 远端会话旗真支,u8 slot≤
                    // [node+0x10c] cap}→写带 {[node+0x140] 站 0x6f85f851/
                    // GUID 16B movdqu xmmword [ebx+0x90] 站 0x6f85f85f（F3
                    // 0F 7F SSE 店）/slot byte [ebx+0xb4] 站 0x6f85f880}→
                    // 索引表 +0x114→+0x118 换链＋[node+0x12c] 计数++→
                    // 85df30(2,0,0)→state setter 6f85c620〔EV4 (j) join〕
                    // →广播 FUN_6f8504b0＝kind 0x10 wrapper（ev9 壳表
                    // join）站 0x6f85f92e）/op03 恒 0 桩（33 c0 c2 0c 00
                    // @0x6f85f780＝op 0x1b 6f860810 恒 0 桩族同形 join）/
                    // op04 本地入座装载臂（门 8538b0 站 0x6f86064d→
                    // [node+0x244]==0 镜像支→同族写带 movdqu 站 0x6f8606ed
                    // →slot40 虚调用站 0x6f8607b5→FUN_6f8507a0 名串缓冲＝
                    // kind 0x19 广播（ev9 壳表 join＝非释放定谳）站
                    // 0x6f8607c8；双臂分流＝远端支 8504b0 直呼/本地支
                    // slot40 虚调用＋0x19 名串广播）/op05 退出通知臂（门
                    // 853800 站 0x6f86050e→state<3∧[node+0x244]==0→
                    // switch(u32) {7,9,10,0x1b} 白名单直传 default→7→
                    // slot40 虚调用站 0x6f8605b7→851500；白名单与产品
                    // REJECT_JOIN_* {0x09,0x0A,0x1B}〔E-0325〕三值同域
                    // join，7 无产品常量＝并存登记不裁定）/op07·op0f 四参
                    // push 0 转发 thunk（头 55 8b ec 6a 00 ff 75 10；尾 E8
                    // 0x6f860d5e→862730＝E12-② case7 臂 join；0x6f86082e
                    // →862570＝EV7 聊天解析 join 自身沿留维持）/op08 就绪
                    // 投票臂（门 853b70 站 0x6f860d7e→state==6∧[node+
                    // 0x11c]≥1 lag 列表→[node+0xb4] 匹配→[node2+0x80]
                    // &1==0∧（自节点∨已有 0x10000 位）守卫→[node2+0x80]
                    // |=1 站组 {读 0x6f860e12/or eax,1 0x6f860e2b/写
                    // 0x6f860e30}→FUN_6f8509f0(pid)＝kind 0x18 wrapper 新
                    // 钉（6a 18 @0x6f8509fd→84cfc0 ret 4）→859e60 全员检
                    // 查（e0325 增补二 join＝全员 bit0 置齐→850780(1) 分
                    // 片门→c620(7) 全员就绪））/op09 文本载荷臂（门 853330
                    // 站 0x6f86005d 132B 缓冲→state<6→8507a0 kind 0x19
                    // 广播站 0x6f8600c1＝消费即转发）/op13 弃载荷常量写臂
                    // （门 8531d0 站 0x6f85ff3e u32 消费后弃→[+0x44]=0xe
                    // 站 c7 40 44 0e @0x6f85ff55）/op19 空载荷臂（门 853540
                    // 站 0x6f8602ee→锁内委托 859bb0 站 0x6f860334＝移交记
                    // 录处理 EV10-⑩ join）/op1c [+0x44]=u32 载荷写臂（门
                    // 853120 站 0x6f85fece→[+0x44]=eax 站 89 47 44
                    // @0x6f85ff15）＝+0x44 域三写路同域对合 {862d90 委托/
                    // 0x13 常量/0x1c 载荷}＝〔E13-③〕(b) 三未名臂体级全闭
                    // ＝FUN_6f850dc0＝两参转发体（6a 2f @0x6f850dd6→84dc00
                    // kind 0x2f shell＝op 0x50 锁段尾广播；ret 8
                    // @0x6f850de0）/FUN_6f850ef0＝同形 kind 0x25（6a 25
                    // @0x6f850f08→84dce0）lag 收尾通知广播（载荷={op byte,
                    // 新截止}＝8654f0 尾站语义实体化；ret 4 @0x6f850f12）/
                    // FUN_6f8659f0 字节裁决推翻 E12-⑤「push 0x10＝16B GUID
                    // 臂」读法＝count=byte [ebx+4]（movzx 0f b6 43 04
                    // @0x6f8659fb＝[src+0x10]）＋caller push 0x10 系死栈参
                    // （ret 4 @0x6f865a30 清理）＋循环 stride 0x11（83 c6
                    // 11 @0x6f865a1f）×{push byte [rec]（6f866670 内 movzx
                    // [esi]→6f04dfa0）→16B body（83eb10→04ea40）}＝wire
                    // 0x15 帧载荷勘正＝{0xf7}{0x15}{u32 0}+3 dword+{count
                    // byte}+count×17B {u8 len,16B body} 变长记录列表＝衍生
                    // 命名精化「节点携带记录帧」（E12-⑤「节点 GUID 携带帧」
                    // 读法勘正；产品侧 wire 0x15 无承载注记零行为面）＋
                    // FUN_6f86be30 体全形字节级（头 55 8b ec 53 56 57 68
                    // f7；push 0xf7 68 形 @0x6f86be36→6f04dfa0/push 0x15
                    // 6a imm8 形 @0x6f86be44→6f04dfa0/6a 00→04e050 站
                    // 0x6f86be54/866f00 站 0x6f86be5d〔E12-⑤ join，EDX=
                    // src 直通〕/u16 [frame+0x10] 回填+=栈参（66 8b 43 10
                    // @0x6f86be62＋66 03 45 0c @0x6f86be68＋04ecb0 站
                    // 0x6f86be71）/ret 8 @0x6f86be7a）＋86be30 上行 caller
                    // 三通道真负结论（REA procedure_callers=[]〔ev36-d〕＋
                    // E8 census=[]＋E9 census=[]＋imm32 census=[] 全
                    // .text＝零静态直呼零地址引用＝E-0303「callers 空＝
                    // vtable 派发」先例同族；运行期可达性归他机）＝〔E13-④〕
                    // 853ac0 第三站容器两件闭合＝0x6f85f597→FUN_6f85f570
                    // cb1 族 u8+u32 门臂新登记（锁 157840(1) 站 0x6f85f5bb
                    // →全局链 node+0xc 匹配→两支 {A:[param+0x3c]==门 u32
                    // ∧test byte [param+0x5c],2（f6 43 5c 02 @0x6f85f5eb）
                    // →[node+0x25c] 链 [elem+0x18] byte 匹配→862340 EV8
                    // join @0x6f85f616→85b610 EV8 join @0x6f85f62f；B:
                    // [param+0x3c]==0∧[[node+0x148]+0x3c]==门 u32（39 48
                    // 3c @0x6f85f644＝+0x3c 泵门旗域＝E12-③ 写读对合同域
                    // 第三面）→862d90(param_2,param_3,0) E12-② join
                    // @0x6f85f656 非零返 2}）/0x6f875624→FUN_6f875610
                    // Router 域 ECX 方法体新登记（门 853ac0 站 0x6f875624
                    // →op byte≠[[ECX+0x1ec]+4]+0xb4 自节点→[ECX+0xd4] 索
                    // 引表 walk [node+0xb4] 匹配→[node+0x80]|=0x80000（81
                    // 89 80 00 00 00 00 00 08 00 @0x6f8756a5）返 1→否则
                    // byte 表摘除 {尾补位移→零→Ordinal_403（Storm!#403）
                    // 释放＋+0x1c/0x20/0x24 清零；否则 6f0355e0 计数写}＝
                    // 衍生命名「lag/选人 byte 表摘除臂（Router 侧）」（
                    // 0x80000 位与 EV22 0x100000 持图旗/8654f0 bit1 同域异
                    // 位））
                    // 〔EV14 定谳面消费收口〔MENU-W23 R230〕〕EV13 新残沿
                    // （低优）全闭（上「EV13 新残沿接转下一取证窗」清单由
                    // 本段收口＝12 handler raw 未逐账面清零＋新残沿三面全
                    // 闭；EV13 原文零改）＝〔E14-①〕(A 闭) cb2 op 全表 37
                    // 体级覆盖完备＝余 12 handler 体级全闭＝op 0x14 lag 换
                    // 链 +0x44 {1→7} 写臂（FUN_6f8601c0：持图旗 test
                    // [eax+0x80],0x100000 站 0x6f86024f＝置位→跳过链处理
                    // 〔EV22 持图旗 join〕→索引表 [+0x114]/[+0x118] 换链
                    // walk→cmp [edi+0x44],1 站 0x6f860295＋mov [edi+0x44],7
                    // 站 0x6f86029b＝+0x44 域 {1→7} 写＝E13-② 三写路扩谱
                    // 第四写路→尾链 862510/8560f0 两 callee＝EV15 E15-②
                    // 体级收口（见〔EV15〕段））/op 0x3e STARTUPLOAD ack 臂（FUN_6f85fd70＝e0325
                    // L142 对合＋[rec+0x248]=帧 u32 新钉站 0x6f85fe7c（下片
                    // 起点 offset 域＝下载记录第四域写）＋供者 slot byte 存
                    // 站 0x6f85fe73＋首波 8 计数站 0x6f85fe82×85bdb0 站
                    // 0x6f85fe95 join 复钉＋[rec+0x240]=2 E10 join 复钉站
                    // 0x6f85fe66＋fallback 85bec0）/op 0x3f STARTDOWNLOAD
                    // ack 臂（L143 对合＋[rec+0x240]=4 站 0x6f85fd43＝E10
                    // join 复钉落位＋完成门 [rec+0x214]≤[rec+0x23c]）/op
                    // 0x40 DistFileProgress kind 0x2c 转发臂（850320 站
                    // 0x6f85fbff＝E10-⑦ join＋SEH TD 名新钉
                    // .?AUDISTFILEPROGRESS@Net@@ @0x6fb8a958＝op 0x40 载荷
                    // 型定谳；wire 16B 块字段未逐维持）/op 0x43 收片臂 L144
                    // 精化（len 门 0x5a2 站 0x6f85e734 字节落位＋完成支
                    // [rec+0x240]=1 站 0x6f85e92c＝回置 idle→crc 门 [rec+
                    // 0x21c]→84f7a0 落盘→850280→码≠1 才 =5 站 0x6f85e9b6
                    // ＝「置 5」persist 门控精化＝5 非完成态常态＋体 E8 谱
                    // 10 调用＝E10-③ esi 源 join 对合）/op 0x44 ACK 续发臂
                    // （85bdb0 站 0x6f85eaca 单次续发＝非 8 计数）/op 0x45
                    // NOT OK 回退臂（L145 对合＋[rec+0x248]=0 清零站
                    // 0x6f85eb9a 新钉＝回 1/清供者/清 offset 三写）/op 0x47
                    // OfficialPlayer 名单装载臂（持图旗必置门站 0x6f86086b
                    // ＝旗清→返 1＋count==[node+0x12c] 等值门站 0x6f86090a
                    // ＋stride 0x12＋名长≤0x10 站 0x6f86099f＋玩家名域
                    // {+0xce 长度/+0xcf 缓冲 memcpy} 新钉＋kind 0x2e 空载荷
                    // 尾站 8508a0 thiscall [node+0x58] 0x6f8609d6＋TD 名新
                    // 钉 .?AUOFFICIALPLAYER@Net@@ @0x6fb8a97c＝e0325 未决⑤
                    // 0x47 部分闭＝名单消费侧归按需；8508a0 内层＝EV15
                    // E15-④ 全闭（见〔EV15〕段））/op 0x50＝8627c0 直转
                    // 壳 23B 全形（push 0＋call 8627c0 站 0x6f8616be＋
                    // ret 0xc）＝E12-② 臂族 join 实体化＝W21「体级未逐」
                    // 正主闭合＝非独立 handler 体/op 0x51 持图旗门转发臂
                    // （必置门站 0x6f862067＋锁级 0 变体站 0x6f862088＋
                    // 8857f0 thiscall(node+0x10) 站 0x6f8620b7 转发＋
                    // [node+0x14] 门站 0x6f8620bc＝e0325 未决⑤ 0x51 全闭＝
                    // EV15 E15-③ 体级收口（见〔EV15〕段））/op 0x0c·0x48＝8628a0 双形
                    // thunk 对各 25B 全形（push 0x0c/0x48＋push 0＋三参直
                    // 转 call 8628a0 站 0x6f861810/0x6f861830＋ret 0xc）＝
                    // E12-② thunk 对 join 实体化＝8628a0 五参形
                    // {p1,p2,p3,0,kind}＝一体三 kind {0x0c,0x2a,0x48}
                    // 〔E10-⑥ 兼抛 0x2a 同体对合〕＝〔E14-②〕(B 闭) 新残
                    // 沿三件＝862570 聊天解析体级全闭（reader 865b10 站
                    // 0x6f8625e5＋len≤0x100 门站 0x6f862642＋param_4 限频
                    // 支站 0x6f86264a＝interval=max(1000,len×1000÷32)
                    // {imul 0x3e8 站 0x6f862650/shr 5 站 0x6f86266b}→
                    // 845120 thiscall [ebx+0x50] 站 0x6f862673＝EV6 事实㉟
                    // 限频槽 join＝L510 限频族参形闭合→85dc30 查找 mov
                    // ecx,0x6fbf1438 站 0x6f862694＝EV31 宿主 join＋dst-
                    // slot 匹配站 0x6f8626b3＋自/宿门站 0x6f8626cb/0x6f8626d3
                    // ＋850830 kind 0x20 聊天消息事件站 thiscall [node+0x58]
                    // ＝L781 join 实体化＋dtor [0x6f952120] 站 0x6f86263c＝
                    // EV12-① join；op 0x0f 转发 thunk 消费端（EV13）至此
                    // 全链闭合）/8507a0 kind 0x19 装载全形＝{u16 len≤0x80,
                    // bytes} 门站 0x6f8507ca→memcpy 6f771a66 站 0x6f8507e2
                    // →push 0x19 站 0x6f8507f3→84ca80 站 0x6f8507f5＝E9
                    // 壳表 join＝130B 串面 EV13 op04 对合/8504b0 装载全形
                    // 精化＝ev25-d 在库 raw join 0x10 支装配 {u32,u8 slot,
                    // 4 dword,u8 count<9 钳,0x2e dword,u32}＋尾 mov ecx,
                    // 0x2e; rep movsd＝184B 定长块拷＋push &[ebp-0xe0]；
                    // EV15 E15-① 勘误裁定＝「体级 E8 勘正＝三壳三支同宿」
                    // 读法推翻＝三体分立 {8504b0=[4b0,54c] 157B 尾 ret 0x14/
                    // 850550=[550,5aa] 91B/8505b0=[5b0,64c] 157B 孪生模板}
                    // ＝kind 0x14 支站 0x6f850590/0x6f850594∈850550＋kind
                    // 0x15 支站 0x6f850633/0x6f850635∈8505b0（ev25-d 伪码
                    // 即 8504b0 全体非截断；EV9 壳表维持）＝〔E14-③〕(B 闭·wire) kind
                    // {0x18,0x27,0x28,0x2a} 广播族 wire 语义全闭＝wrapper
                    // 两形（8509f0 单参 byte 存本帧再传址＝载荷实参非空/
                    // 850a70·850a10·850a30 双栈参 {kind,&[ebp−1] 1B 占
                    // 位}）＋四壳同模板（前 0x80B 逐字节差分唯二＝SEH
                    // scope 四址＋writer E8；分派 850ab0 thiscall(esi) 四
                    // 站全谱＝e0325 L444 join；审计名串
                    // EngineNet#Recycled#Event#Data @0x6fa6770c 四壳 push
                    // 全谱）＋writer 四钉＝wire 载荷定谳 {0x18→83f0d0＝
                    // movzx [edx]→04dfa0 push-byte＝wire [u8 pid]/0x28→
                    // 83f100·0x27→83f120·0x2a→83f130＝`8b c1 c3` 3B
                    // no-op 桩＝wire 空载荷；writer 族第四件 83f0e0={u8,
                    // u32} 变体＝EV15 E15-⑤ 孤儿定谳（全 .text 无宿主壳＝
                    // 死代码/未挂壳面）}＝〔E14-④〕(B 闭) 0x80000
                    // 位域封闭＝imm32 0x00080000 全 .text 指令形精查恰 2 站
                    // {写 or [ecx+0x80] @0x6f8756a5＝E13-④ join/读 test
                    // [edi+0x80] @0x6f8743be＝宿主 FUN_6f8742b0＝E10-①
                    // Router case2 退场清理同体}＝同 Router 域读写对合闭合
                    // ＝EV14 新沿留接转清单 {862510/8560f0/8857f0/8504b0
                    // 0x14·0x15 两支/83f0e0/850830·8508a0} 由〔EV15〕段全
                    // 部收口＋e0325 未决⑤ 0x50 实体化/0x51 半闭余量一并收
                    // 口＋(vii)(viii) 运行期维持＝消费侧登记面两件维持不裁
                    // 定（op 0x09 SLOTINFO wire 名张力/op 0x05 白名单 {7}）
                    // 〔EV15 定谳面消费收口〔MENU-W24 R232〕〕E14 沿留六件
                    // 全闭＝〔E15-①〕(勘误裁定) E14-②「三壳三支同宿」推翻
                    // ＝三体分立 {8504b0=[4b0,54c] 157B 尾 ret 0x14＝5 栈参
                    // ev25-d 调用形对合/850550=[550,5aa] 91B 尾 ret 0xc/
                    // 8505b0=[5b0,64c] 157B 孪生模板 sub esp,0xe0}＋E8 站
                    // 逐支落位 {0x10 站 0x6f850535→84c1c0∈8504b0/0x14 站
                    // 0x6f850594→84c2a0∈850550/0x15 站 0x6f850635→84c380
                    // ∈8505b0}＝EV9 壳表维持；850550 全 .text 零 E8+E9
                    // caller＝触发通道＝NetProvider 虚派发 slot39（E16-①
                    // 四类 vft ×4＝静态闭合；运行期实例选择＝(vii) 归他机）/
                    // 8505b0 caller 恰 1＝0x6f848ccc∈FUN_6f848c90＝
                    // 〔E15-②〕(A 闭) op 0x14 成功支发送体 FUN_6f8560f0 体
                    // 级全闭（寄存器参形 mov edi,edx/mov ebx,ecx＝ECX 下发
                    // 宿主/EDX 载荷指针；发送序 {CDataStoreCache<1460> vft
                    // 0x6f973210 存→push 0xf7（68 形）→push 0x2a（6a 形）
                    // ＝wire op 0x2a→push 0＋call 6f04e050＝u16(0)→mov
                    // edx,edi＋call 6f866b50＝3B 空转发桩（E16-⑧ 勘正＝EDX
                    // 载荷指针零消费；op 0x2a wire 终形 [0xf7][0x2a][u16 0]）
                    // →6f04ecb0/
                    // 6f04dc30 借出→mov ecx,ebx＋call 6f1648e0＝经调用方
                    // ECX 下发}＝lag 通知回执面 [0xf7][0x2a][u16 0]＋reader
                    // 读带字节；862510＝EV5 事实㉒ 在库 join 零重证；8560f0
                    // caller 恰 1＝0x6f8602c1 双码双通道）＝〔E15-③〕(A 闭)
                    // op 0x51 转发体 FUN_6f8857f0 体级全闭＝Warden 下行数据
                    // 承载臂（146B thiscall ECX=[node+0x10] ret 8；[this+4]
                    // 门→6f04ea40 blob append 进 [this+0x2c]→vt slot9 站
                    // 0x6f88581c（e0313 §8 join 复钉）→vt slot2 站
                    // 0x6f885838→MSVCR120!memmove IAT [0x6f94e46c]＝缓冲
                    // 裁剪→[+0x3c] 剩余长→885270 成功冲刷 {8852f0,885750,
                    // 8852a0}/885890 失败＝push "WardenClient.cpp"
                    // @0x6fa6901c＋call 6f1205ce＝typed-free 文件/行审计释放
                    // [+0x24]；WardenClient RTTI 全链＝TD .?AVWardenClient@@
                    // @0x6fbb5944→COL 0x6facfec0→静态 vtable 0x6fa68fe8
                    // slots[0..4] 全 Warden 带→vft store 站恰 2＝构造站恰 1
                    // {0x6f885134∈FUN_6f885120 ctor}＋析构期换装还原站
                    // {0x6f8851d9∈FUN_6f8851b0 SEH 析构体＝E16-⑥ 勘正}
                    // ＋邻座基 Client::Library 纯虚＝构造 caller 边
                    // {0x6f857faf∈FUN_6f857f60, 0x6f8590d9∈FUN_6f858e30}＝
                    // [session+0x10] 内嵌成员；8857f0 caller 恰 2 {0x6f7b662c
                    // ∈FUN_6f7b6600 第二 Warden 装载路（call 6f795510 装载
                    // ＋[esi+0x14] setne 返 bool）, 0x6f8620b7 op 0x51 臂}）
                    // ＝0x50/0x51「状态对」正名＝Warden 下行数据承载对＝
                    // 〔E15-④〕(B 闭) 850830/8508a0 分派体内层全闭（850830
                    // ＝记录 {u8@0 站 0x6f850849/u16@+1 站 0x6f850854/bytes
                    // @+3 memcpy 站 0x6f850869} 栈构建＋ECX 直通→push 0x20
                    // ＋call 84cc40；8508a0＝SEH＋空记录 {0,0,0}＋入参清理门
                    // →851e90 入站名册释放＋push 0x2e＋call 84cd20＋typed-
                    // free {0,−2,TD 0x6fb8a97c}；caller 各恰 1 双码双通道）
                    // ＋FUN_6f850ab0 体级＝[node+0x58] ECX 实有消费（Ghidra
                    // 伪码零显形＝「伪码隐 ECX 键参须字节裁决」先例再证＝
                    // GetTickCount 时源→DataStore vt slot10→mov ecx,
                    // [esi+0x14]＝[node+0x58]+0x14 调度队列→AUEvtContext 域键 0x18 查询投递（R374 勘正＝EvtSched 系 E-0231
                    // 线程名借用·域≠线程锚·EV50）6f0578d0→失败支 851150＝CDataRecycler 回收转发（R373 EV51
                    // 勘正＝[this+0x664] 回收器槽→0x6f78a5c0；旧读「即时分派」与 e0325 L444「+0x664 观察者集合」
                    // ＝e0092 回收器内部释放误挂候选并存登记）＝点对象＝EngineNet
                    // 事件管理对象 {+0x14 队列, +0x664 回收器槽}；类名
                    // RTTI 归按需＝vtable-imm32 census 恰 4 站 CAgentTimer
                    // ×2/FloatMini×2 非 EngineNet 带）＋kind 0x20/0x2e wire
                    // 新钉 {83f020={u8,u16,bytes}/83f050=push 0x10 上限＋
                    // 6f83da70 列表追加}＝〔E15-⑤〕(B 闭) 83f0e0 孤儿
                    // writer 三通道定谳（Ghidra 无过程条目＋44 壳 writer 表
                    // 无宿主＋全 .text E8/E9 零 caller）＝死代码/未挂壳面
                    // ＋kind 0x14/0x15 wire 载荷定谳 {83eeb0={u32,u32,blob
                    // 经 f3e0}/83eee0={u32,u8,blob 经 f530,blob 经 f3e0,
                    // u32@[+0xd8]}}＋04ea50 blob 原语（E16-⑧ 定性精化＝引
                    // 用计数+1 share 面）＝EV15 新沿留接转清单七组由〔EV16
                    // 定谳面消费收口〔MENU-W25 R234〕〕段全部收口＝〔E16-①〕
                    // 850550 触发面静态闭合＝NetProvider 四类 vft {LOOP
                    // 0x6fa67484/BNET 0x6fa67580/LTCP 0x6fa67654/基类
                    // 0x6fa67760＝COL/TD 实名四类（基类 .?AUNetProvider@
                    // Net@@ struct 形）} slot34..37 共享四件＋slot38=850b20
                    // ×4/slot39=850550×4/slot40={8505b0×3 直登, BNET 覆写
                    // 848c90}＋slot41 谱 {LOOP 845fb0/BNET 847860/LTCP·BASE
                    // 尾串起}＋imm32 全文件谱 {8504b0×0＝kind 0x10 无 vft
                    // 入路维持未知/8505b0×3/848c90×1/850550·850b20 各×4}＝
                    // 〔E16-②〕848c90 体级＝BNET slot40 覆写前置钩 71B（门
                    // cmp [ebp+8],1∧test [esi+0xb4],0x1000→mov ecx,
                    // [ebx+0x6a0]＝[provider+0x6A0] 会话 id 域新登记→call
                    // 7925f0 @0x6f848cb8→尾调 8505b0 @0x6f848ccc＋ret 0x14）
                    // ＝〔E16-③〕7925f0＝DAT_6fbee698 双桶全局会话查找表
                    // walk（站 0x6f792621）＋E8 四件 {锁 0x6f79261c/早退解
                    // 锁 0x6f792641/派发 0x6f79265a→7b27a0/命中解锁
                    // 0x6f79267a}＋返 5 双站＝〔E16-④〕7b28f0＝Warden 消息
                    // op 分派器 ≥50 case（0x5E→7b6600＝E15-③ 第二装载路
                    // op 落位）＋注册入路＝push 0x6f7b28f0 @0x6f7abe17∈
                    // 7abce0 case1 臂（全文件恰 1）传 794ad0 泵回调＝〔E16-⑤〕
                    // 795510＝装载封装（cookie DAT_6fb6a774^EBP＋栈
                    // CDataStore vft 0x6f95211c 双存＋守卫＋装载虚派发＝vt
                    // slot6 直呼 ff 50 18 @0x6f795570＝虚表槽值 0x6f0344b0〔E17-①
                    // 精化＝slot6 体 12B＝[ecx+0x14]==[ecx+0x10] 相等谓词；真装载
                    // 动作＝vt slot9 0x6f04dc30 读入〔7a8af0 机械正名〕；站值零改〕
                    // ＋清理 call [0x6f952120]＝slot1 槽值 0x6f04de90）＝
                    // 〔E16-⑥〕WardenClient 构造/析构定谳＝885120 ctor
                    // 113B（vft store 恰 1＝0x6f885134＋eh ctor iterator
                    // 6f771ab4 站 0x6f885142＋[+0x2C] CDataStore vft 站
                    // 0x6f88515e）/8851b0＝SEH 析构体（E15-③「SEH ctor」
                    // 勘正成立＝析构期 vft 换装还原站 0x6f8851d9＋eh dtor
                    // 经 6f771b16 站 0x6f885224；标量析构）＋885240 scalar
                    // deleting dtor 包装（F6 字节 deleting 旗＋0x6f950b70〔E17-⑤
                    // 精化＝TD 形名域 @0x6f950b78 实读 "%s_V%d" 审计释放名格式串＝
                    // 非类名 TD；0x6f950b70 C 串面＝"delete"〔域外读法同字节真〕；
                    // 站值零改〕＋Ordinal_403 thunk 0x6f1205ce 站 0x6f88525f）＋接口
                    // vtable 族嵌入换装惯用法新登记（standalone 0x6fa68fe8
                    // slots[0..12] {slot0..6 五件＋slot5/6={8856f0,885690}
                    // 新登记, slot7 885240, purecall×5}/Game 嵌入形
                    // 0x6fa67898 TD .?AUGame@NetClient@Net@@ slot7=0x6f859523
                    // adjustor/BNChat 嵌入形 0x6fa5d3a8 TD .?AUBattleNetChat@
                    // BattleNet@@ slot7=0x6f7aac43＝外层构造体 885120 构造
                    // 后 [+0x10] 成员 vft 换装外层类型同槽位 vtable＝857f60
                    // 序列 byte 面 {0x6f857f9f/0x6f857fb4/0x6f857fc0}／7a55f0
                    // 同形 {0x6f7a562f/0x6f7a5647/0x6f7a564d}；885120 构造
                    // 语境 E8 全集恰 2 {0x6f7a563f, 0x6f857faf}）＋857f60＝
                    // Net::NetClient::Game ctor 全形（callers 恰 3＝{85b2e0,
                    // 85cde0, 864630＝EV4 第三 builder 正名}）/858e30＝Game
                    // dtor 全形（typed-free TD 三名＝字节实读 .?AUNetPlayer/
                    // .PAUClientTurnsSync/.PAUSyncEvent＝.PAU 前缀系二进制
                    // 字面＝证据文 .?AU 系叙事渲染归一＋call 8851b0 站
                    // 0x6f8590d9）/7a55f0＝BattleNetChat ctor＝构造语境恰 2
                    // ＝〔E16-⑦〕槽体五件＋冲刷链三体全闭＝8852e0 9B slot8
                    // 尾转 thunk/8855b0 slot1 {885560 建站 0x6f8855cf＋
                    // 885310 查站 0x6f8855db＋cookie 双站＋c7 47 44 01 站
                    // 0x6f8855fd}/885510 slot2 {ff 50 24 站 0x6f885540＋
                    // ret 0xC}/8854d0 slot3＝Ordinal_401 行 0x159→0x6f120628
                    // 站 0x6f8854e2/8854f0 slot4＝Ordinal_403 行 0x15F→
                    // 0x6f1205ce 站 0x6f885502＝thunk 正名 join/冲刷三体
                    // {8852f0 24B ff 50 04 站 0x6f8852fc, 885750 26B idx 链
                    // ＋885bb0 站 0x6f88575f＋xor [esi+0x20],1 站 0x6f885764,
                    // 8852a0 61B 模块表查 8858e0＋尾转 jmp [eax]＋败支 885890}
                    // ＝〔E16-⑧〕序列化原语三件＋blob 段四件全闭＝866b50 3B
                    // 空转发桩（勘正）/04ecb0 定位 u16 写 {ff 52 0c 站
                    // 0x6f04ece3＋66 89 04 39 站 0x6f04ecef＋ret 8}＝E5(a)
                    // 族第五件/04ea50＝blob 引用计数+1 share {push 0x57 站
                    // 0x6f04ea5e＋Ordinal_465/506 thunk 0x6f120622/0x6f1206e2
                    // ＋call 6f04e350 站 0x6f04ea78}/f4e0 48B 记录序列化器
                    // 全形/83da70 正名 78B {u8 count→dfa0 站 0x6f83da83＋
                    // 循环 f4e0 站 0x6f83da99＋add esi,0x12 站 0x6f83da9f＝
                    // 18B 记录步长新面}＋E8 直调站谱恰 2 {0x6f83f055,
                    // 0x6f866fa5〔E17-⑧ 归属体正名＝0x6f866fa0 孤儿壳 14B＝
                    // 83da70(this,0x10) 16B 记录序列化壳；Ghidra 目录未建函维持〕}＝
                    // 〔E16-⑨〕[node+0x58] EMA 类名 RTTI 负闭维持＝disp32
                    // 0x664 census 20 站→10 resolve＝命中族 {NetProvider
                    // ctor/dtor＝CDataStoreRecycler@Net 成员 vft 0x6fa67730
                    // RTTI 直证/BattleNetChat ctor 常量 2/851150 消费侧/
                    // 异带三件 {84f9f0,2a9390,682b00}}＝带内唯一站 851150
                    // 消费侧＝两通道静态不可达沿留维持〔E17-⑩ 0x664 异带三件
                    // join 收口＝84f9f0＝本档 EV8/EV9 壳族 acquire 原语/2a9390＝
                    // E-0294 PlayerScoreData ctor/682b00＝e0340 CUnitDatabase
                    // ctor＝异对象甄别面闭，负闭不变〕＝EV16 新沿留接转清单 24
                    // 地址由〔EV17 定谳面消费收口〔MENU-W26 R236〕〕段全部收口＝
                    // 〔E17-①〕装载链四体深形＝7b27a0 215B（cookie/早退门
                    // [+0x5c]/锁 1577e0 站 0x6f7b27d0/state>6 门 [+0x3fc]→
                    // Ordinal_501 双 blob 0x20/0x10 经 0x6f120634 thunk E8 站对
                    // {0x6f7b27fa,0x6f7b2808}→FUN_6f7a1640 派发站 0x6f7b2819→
                    // 158440 解锁；E8 九站全钉）／794ad0 317B＝Warden 下行载荷
                    // 泵全形（[p1+0x310] 偏移/[p1+0x2fe] u16 剩余/[p1+0x2fc]
                    // op dword→(char)op!=−1 门→u16 长 [op>>16] ≥4 且 <0x1000→
                    // 04ea40 blob 切片 E8 双站 {0x6f794b28,0x6f794bed}→CDataStore
                    // vt slot9 0x6f04dc30 读入（ff 50 24 站 0x6f794b5e）→slot7
                    // 清理→回调 (*param_5)(p1,op,payload,len−4)＝7b28f0 装载
                    // 语境→*p4 消耗字节出参）／7a8af0 30B 全形＝vt slot9 读入＋
                    // [obj+0x14] 快照＝E16-⑤「cookie」面机械正名（SEH 栈守卫在
                    // 795510 侧）＝〔E17-②〕泵臂三体＝7b8230 case0 init/notify
                    // 343B（[+0x424] 一次性门→[+0x418]=p3→[+0x414]=1645d0→
                    // 0x44B 记录八域→79d7c0 站 0x6f7b834c；dec [+0x41c] 门体外；
                    // E8 十体）／7b8390 case2 teardown 232B（[+0x418]→7b87e0→
                    // state 开关 [+0x3fc] {2..4→7b72f0/7..8→7b78e0/0xb→7b73b0/
                    // 公共尾 7b73e0([+0x328])}；E8 十一体）／7b8200 case3 计数臂
                    // 48B（dec [esi+0x41c] 站 0x6f7b820f；锁对象域 {+0x3e4,+0x420}
                    // 新登记）＝〔E17-③〕slot5/6 审计 blob set/take 对（8856f0
                    // 78B＝403 行 0x165 站 0x6f88570b＋401 行 0x166 站 0x6f885720
                    // ＋memcpy thunk 0x6f771a66 站 0x6f885730／885690 88B＝min
                    // cmovb 站 0x6f8856ab＋403 行 0x173 站 0x6f8856ce＋清双域→
                    // mov al,1）＋helper 四件（885560 76B＝16×Ordinal_578 hex
                    // 格式化器 thunk 0x6f1205d4 E8 双站 {0x6f885583,0x6f88559d}／
                    // 885310 94B＝vt10 ff 50 28 站 0x6f885336＋885370 变换站
                    // 0x6f885350〔E18-⑤ 正名＝Warden 模块变换链〕＋vt11 ff 52 2c 站 0x6f885361／8858e0
                    // 41B 零 E8 模块表条目解析／885bb0 91B 模块映像释放＝
                    // FreeLibrary IAT [0x6f94e184] 站 0x6f885bc6＋GetModuleHandleA
                    // call [0x6f94e164] 站 0x6f885bdf＋VirtualFree call
                    // [0x6f94e26c] 站 0x6f885bf5＝8851a0 尾跳体）＝〔E17-④〕
                    // slot41 两件（847860 30B＝call 6f8472d0 前钩站 0x6f847866
                    // 〔E18-④ 正名＝会话收尾状态分派器〕＋84fd80(this,p1,p2,0) 站 0x6f847875 slot34 族
                    // join＋ret 8／845fb0 22B＝call [vft+0x90] slot36(2,0,0)
                    // 直调〔E18-⑦ 定谳＝0x6f84fd80〕＋mov eax,0xf kind 0xf 常返＋ret 0x10）＝〔E17-⑤〕
                    // adjustor 双 thunk 同形 83 e9 10 e9 rel32（859523→jmp
                    // 859920/7aac43→jmp 7ab2d0＝内指针−0x10→外对象 this 调整＝
                    // E16-⑥ 嵌入换装调用侧闭环）＋deleting-dtor 包装对（859920
                    // 43B＝call 858e30 站 0x6f859926＋Ordinal_403(esi,0x6f950b70,
                    // −1,0) 站 0x6f85993f＋ret 4／7ab2d0 46B 新登记＝call 7a77a0
                    // 站 0x6f7ab2d6＋同形站 0x6f7ab2ef；0x6f7ab300 第三包装〔E18-⑧
                    // 定谳＝静态零引用孤儿〕）
                    // ＝〔E17-⑥〕eh 元素对零桥直证（REA catalog 缺函双笔补位＝
                    // 8850f0 23B 元素 ctor 12B 零填／8851a0 5B jmp→885bb0）＋
                    // 885110 8B mov [ecx],0x6fa68fc8＋0x6fa68fc8＝Client::Library
                    // 抽象接口 7 槽全 purecall vtable（COL 0x6facfeac TD
                    // .?AULibrary@Client@@；purecall 0x6f771134＝jmp [0x6f94e484]；
                    // 槽 7 位＝邻座 standalone COL 0x6facfec0＝7 槽机械根）＝
                    // 〔E17-⑦〕7ad9d0 121B＝BattleNetChat::Create 工厂（
                    // Ordinal_401(0x1050,"BattleNetChat.cpp" 0x6fa5d3dc,0xbd)
                    // 站 0x6f7ada09＋7a55f0 构造站 0x6f7ada22＋null→0＝对象
                    // 4176B）＝〔E17-⑨〕DAT_6fbee698 全谱＝census 77 站（形谱
                    // 8B0CB5×72/8B34B5×4/8B3CB5×1＝绝对 SIB scale4 桶头读；写站
                    // 零命中；77/77 前驱 call 157840 @site−8 lock 协议）→76 容器
                    // （7914c0 唯一双读；71 站 0x6f79 带＋6 站 0x6f7a/b 带；在档
                    // join 四件 {7925f0,794870,790430,791920} 全命中＝BN 会话/
                    // 更新注册全局双桶表，读方横跨 sink 族＋会话族；写方＝运行期）
                    // ＝EV17 新沿留接转九件由〔EV18 定谳面消费收口〔MENU-W27 R238〕〕
                    // 段全数落地收口（7b28f0 臂臣体逐体深读维持按需）＝
                    // 〔E18-①〕794ad0 上游装载源头＝FUN_6f7abce0 会话泵分派器
                    // （REA callers [7abce0] 唯一≡全 .text E8 census 恰 1 站
                    // 0x6f7abe26 双通道闭；393B 23 blocks E8 18 站；DAT_6fb6a930
                    // 早退门＋switch(param_3){case0→7b8230/case1→794ad0(param_5=
                    // 7b28f0)/case2→7b8390/case3→7b8200}＋每臂 7afb30 会话查/
                    // 7922e0 锁入/794840 解锁/7b87e0 收尾＝E17-② 泵臂三体 case 号
                    // 正主；push 0x6f7b28f0 站 0x6f7abe17 复钉）＝〔E18-②〕7b28f0
                    // case 臂族 57 对全枚举＝dispatcher 结构面收口（E8 57 站 stride
                    // 0x17 线性 {0x6f7b2920..0x6f7b2e28}≡REA callees≡case→arm
                    // 全表三集合全同；case 0x5e→7b6600 站 0x6f7b2937 挂 E15/E17-①
                    // 装载链；全 .text E8 census 恰 0＝回调唯一入路）＝〔E18-③〕
                    // 7a1640 体级＝Warden 上行记录发送体（480B 5 blocks E8 11 站
                    // {04dfa0×2,04e050,04e1d0×2,04ea50×2,04ecb0,04dc30 slot9,
                    // 6f1648e0 发送尾,771125}＋三间接站 call [0x6f973210]=2522a0/
                    // [0x6f973214]=2521a0/[0x6f952120]=04de90 slot1 dtor＋栈
                    // CDataStoreCache<1460>＋cookie 6fb6a774；全 .text E8 census
                    // 恰 1 站 0x6f7b2819∈7b27a0＝派发目标定谳双通道，与 795510
                    // 下行装载对偶）＝〔E18-④〕8472d0 体级＝会话收尾状态分派器（
                    // 217B 8 blocks；跳表 [0x6f8473ac] 7 dword 分派 [esi+0x6e8]
                    // state∈{1,4,5,6,7}；case1 ff9098 站 0x6f84731d vt slot38=
                    // 850b20/case4 850430/case5 ff929c 站 0x6f847346 vt slot39=
                    // 850550/case6 [esi+0x6a0]→791b10＋8501f0(2,0) 站窗 0x6f847359
                    // ev8 join 复钉＋前置新面/case7 791b10＋850220；尾清 [esi+0x6e8]
                    // @0x6f847380〔disp32 字节含假 E8 伪影 @0x6f847382 注记〕/
                    // [esi+0x7d0]@0x6f84738a＋锁面 [esi+0x6d0]→1577e0/158440）＝
                    // 〔E18-⑤〕885370 体级＝Warden 模块变换链（345B 6 blocks E8 12
                    // 站：Ordinal_401×2 行 0xd9/0xf0＋memcpy thunk 771a66＋8aec00＋
                    // 885620＋7bfff0(0x100 表首 0x2df5ce6b @0x6fa68ec0＋4B 值
                    // 0x00010001 @0x6fa68ebc〔E19-③ 勘正精化＝RC4 仅在 8aec00/
                    // 885620；7bfff0 实为 RSA-2048 'SIGN' 公钥验签器，6fa68ec0 为
                    // 模数、6fa68ebc=65537 为公钥指数，EV18 原文不回改〕)＋vt slot12＋
                    // Ordinal_403×2 行 0xf8/0x102＋885910＋8858e0(1)；
                    // WardenClient.cpp imm32 全 .text 恰 10 站含本函 4 站）＝〔E18-⑥〕
                    // 885560＝"%02x"×16B→".mod" 模块文件名构造器＋slot1/2 消费体
                    // 定谳（DAT_6fa69030="%02x"/DAT_6fa69038=".mod" 全 .text imm32
                    // 各恰 1 站 {0x6f88557b,0x6f885595} 均在体内；Storm!#578 thunk
                    // 0x6f1205d4×2＋lea ebx,[esi+0x25] 37B＋cmp edi,0x10 16B→
                    // "<32hex>.mod"；callers≡census 恰 2 站 {0x6f88552f∈885510
                    // slot2 69B vt slot9 上报, 0x6f8855cf∈8855b0 slot1 99B 885310
                    // 查模块＋置 [edi+0x44]=1 @0x6f8855fd}＝standalone vft slots[1]/[2]
                    // 复钉）＝〔E18-⑦〕slot36＝0x6f84fd80 四表全同定谳（LOOP/BNET/
                    // LTCP/BASE 四表 slots34..37={851170,84fcb0,84fd80,84fa10}；
                    // 845fb0 call [vft+0x90] 与 847860 直调 84fd80 同宿对合）＝
                    // 〔E18-⑧〕0x6f7ab300＝三通道负观察静态零引用孤儿（38B 全形
                    // ＝7ab2d0 去 dtor call 变体；全文件 dword/全 .text E8/E9 恰 0
                    // ＋adjustor 全谱 83 e9 10 e9 恰 2 对无第三）＝EV18 新沿留七项由
                    // 〔EV19 定谳面消费收口〔MENU-W28 R240〕〕段全量落地清账＝
                    // 〔E19-①〕7abce0 上游注册链静态全贯通（全 .text E8/E9=0∧ev44-f
                    // callers=[]；全文件 dword 恰 1 站 0x6f7ad407：mov edx,0x17e0
                    // [6112]＋push 0x6f7abce0＋call 0x6f164970∈FUN_6f7ad060 1308B
                    // 86bb 非连续 BnetConnect 工作线程；读 DAT_6fbee698 站 0x6f7ad112
                    // ＋alloc ChatConnUser vft 0x6fa5d314/COL 0x6facd014/TD 0x6fbb5858
                    // slot0=7ab390；164970 38B ret 0x10→6f1664e0 全 .text E8 恰 4 站；
                    // 7ad060 唯一引用站 0x6f7b0036∈FUN_6f7afd40 928B E17-⑨ afd40 容器
                    // mov ecx,7ad060→call 157530 启 "BnetConnect" 线程）＝〔E19-②〕
                    // 7abce0 四伴生原语全闭（7afb30 95B 读锁 157840(0)→walk [+0x38]
                    // →152c10 增引用→158460(0) 唯一 caller 7abce0×4 / 7922e0 125B
                    // 非连续双桶持锁写句柄 (mode!=0?2:0)+(id&1) callers {7abce0×4,
                    // 7ae980×5} / 794840 39B ret 0xc 成对解码桶锁 [+0x20+(h&1)*0xc]
                    // 158460(h>=2) callers {7abce0×1,7ae980×5} / 7b87e0 153B 152ac0
                    // 减引用归 0 写锁 7bbe70 摘链＋ff 12 vft slot0 销毁 callers
                    // {7abce0,7b8390}）＝〔E19-③〕885370 变换链四 callee 全闭＋勘正
                    // 精化 E18-⑤（8aec00 107B 非连续 E8=0 唯一 caller 885370@8853c3
                    // ＝RC4 KSA / 885620 106B E8=0 唯一 caller 885370@8853d0＝RC4 PRGA
                    // / 7bfff0 348B＋四辅助体 {7bfee0 53B 'SIGN' 0x5349474e, 7bff20
                    // 200B 非连续 02b6e0/b540/b600 5×SHA-1 IV 写 0xBB 缓冲, 7c01a0 38B
                    // +7c01d0 123B Storm BigInt #624/#609/#628/#638/#606}＝RSA 公钥
                    // 验签器 callers 4 站双通道 {30d140(e0213 join),76df00,76e670,
                    // 885370}，三方指数全=0x10001：885370 2048-bit@6fa68ec0 / op 0x50
                    // 1024-bit@6fa5d260 / e0213 1024-bit@6f986778 / 885910 644B 非连续
                    // 唯一 caller 885370@885480＝Warden 反射式内存 PE 装载器：7 KERNEL32
                    // IAT + memcpy + RLE 解压 + 2B/4B 大端重定位 + 失败回滚 885bb0 与
                    // E17-④ FreeLibrary 计数对称闭环）＝〔E19-④〕8472d0 case4/7 臂全闭
                    // （850430 82B RaiseEvent(0x11,188B=u32+0x2e dwords rep movsd)
                    // callers 4 站双通道 / 850220 24B RaiseEvent(0x0f,4B) ev28-c join
                    // +callers 5 站双通道）＝〔E19-⑤〕slot36 体 84fd80 全闭（373B 15bb
                    // ret 0xc 3 栈参〔asm 站 0x6f84fdf0 push [ebp+0x10] 补齐 Ghidra
                    // 漏显第 3 参，与 845fb0/847860 (2,0,0) 闭合〕；NetProvider.cpp:
                    // 0x6e6 alloc 8B 挂 [+0x2bc]＋86ec40＋清 [+0x2b8]＋双虚调
                    // vt+0x1c@fe11/+0x20@fea8；callers 2 站双通道 {847860,8480e0}＝
                    // NetProvider 会话挂断/清理体）＝〔E19-⑥〕CDataStoreCache<1460>
                    // {2522a0(24B),2521a0(58B)} E-0319 Q8B-EV5 G8 在库零重证 join 收口
                    // ＝〔E19-⑦〕7b28f0 其余 56 臂全量体级深读（11566B，非连续仅 0x46/
                    // 0x51，连 0x5e 全 57 臂闭合；57/57 唯一 caller 在 7b28f0 内；除
                    // 0x00 外 56/56 首阶解码器全落 0x6f795–798 带；互斥七族
                    // 2+1+7+5+3+8+30=56：G1 极简{0x00,0x13}/G2 二级子派发 0x44 八子臂
                    // /G3 认证握手 0x50..56 7b0310 32B SetSessionState·7b0300 16B/G4
                    // 好友 0x65..69/G5 战队成员 0x7d..7f/G6 复杂业务 8 臂/G7 无锁转发
                    // 30 臂）＝EV19 新沿留（低优·按需，全属 P3 Battle.net 协议纵深）
                    // 接转 {0x44 八子臂 {7b3040,7b3140,7b5bc0,7b2fb0,7b3270,7b6530,
                    // 7b33a0,7b5af0} 逐体 / 7b28f0 首阶解码器 0x6f795–798 字段级 wire
                    // 布局 / FUN_6f1664e0 异步 TCP 连接池 / 885370 vt slot12 变换体 /
                    // 7afd40 上层触发点}
                    // ＋勘正销项三笔（E15-② 866b50 空桩/E15-③ 8851b0 析构/
                    // E15-④ 83da70 正名）＋勘正精化三笔（E16-⑤ 6f0344b0 谓词/
                    // E16-⑥ 0x6f950b70 名格式串/E18-⑤ 885370·7bfff0 RSA-2048 精化，
                    // 站值零改）＋消费侧两件维持不裁定（op 0x09/op 0x05）＋(vii)(viii)
                    // 运行期维持归他机（注：7abce0 transport 注册语境已由 E19-① 静态闭）
                    // ＋域外登记维持（game_hud/frame_slot14/layer.rs 0x6f950b70=
                    // delete 并存面归 game_hud 域窗／save 系 FUN_6f04ea50 读法张力
                    // 归 save 域窗；均零触碰）＝〔EV20 定谳面消费收口〔MENU-W29
                    // R243；班中 LOADING-SCREEN-W 2e4acb4c 先落库占 R242 顺延让号，
                    // 本块曾随其提交卷入落库、本窗提交仅改号注记〕〕段全量落地清账＝〔E20-①〕0x44 (SID_WARCRAFTGENERAL)
                    // 8 子臂全连续 1586B 闭合＋8/8 唯一 caller 定理全落 7b5910
                    // [0x6f7b5910,0x6f7b5a81] 体内（站序 {59b5,59cb,59de,59f1,5a04,
                    // 5a2a,5a17,5a3d}↔case{0,1,2,3,4,7,8,9}；E9=0/dw=0）＋9 二阶回调
                    // 体与 2 解包器全闭（case0/1/3 匿匹 [+0x64c]＋057790 拆 [+0x650/
                    // +0x654]＋状态码映射 {0→1,1→0x30,3→0x2f,4→0x38,5→0x39,6→0x3a,
                    // default→0x2e}；case2 7b5bc0 47B 锁壳→7b8480 570B 3 段 NC 五
                    // 4CC {URL,MAP,TYPE,DESC,LADR} 地图偏好元数据 {795410,7950a0,
                    // 795190,794ec0,794fb0}；case4 ANONPROFILE_{RACE,LADDER}＋
                    // Ordinal_403；case7 FixedString<0xDA>@CDataStore 锦标赛/赛程；
                    // case8 ANONPROFILE_CLAN{RACE,LADDER}；case9 ICONDATA 战网头像）
                    // ＝〔E20-②〕WardenClient 纯虚槽 slots[8..12] 双子类静闭（slot0=
                    // 8852e0 全文件恰 3 表 {standalone 6fa68fe8(off=0,s8..12=purecall
                    // ×5)/Game 6fa67898(off=0x10)/BNChat 6fa5d3a8(off=0x10)}＝两具体
                    // 宿主 100% 静态覆写 5 枚纯虚槽；同步收口 EV19 vt slot12 与
                    // E16-⑦ slot8 张力并正名 EV5 事实㉕前表尾段 6 dword＝Game
                    // slots[7..12]：slot8 双传输上行 {Game 8655a0 458B W3GS
                    // [0xF7][0x52][u16 len+4][blob]＋持图门 [in_ECX+0x138]!=0&&
                    // [+0x80]&0x100000 / BNChat 7bca90 41B ret 8 (dl=0x5E
                    // SID_WARDEN)→7a2d20 436B BNCS [0xFF][0x5E][u16 0→04ecb0
                    // backpatch]}，均用 CDataStoreCache<1460>→1648e0；slot9/10 同形
                    // bncache.dat 读写 {7bd6e0→7be090 1474B "(hash table)"/"(block
                    // table)" 5MiB 上限 / 7bd670→7bdc20 678B "BattleNetCache.cpp"}；
                    // slot11 Ordinal_403 释放缓存 {NetClient.cpp:0x1e7b /
                    // BattleNetChat.cpp:0x2616}；slot12 同形 29B {865790,7bcb10}→
                    // FUN_6f887950＝zlib uncompress（E-0092/e92c 零重证 join，全
                    // .text E8 恰 3 站 {7bbe33,7bcb1f,86579f}，neg eax; sbb eax,eax;
                    // inc eax＝Z_OK==0→true）＝〔E20-③〕7afd40 928B GetHostUser/
                    // AddrGateway→BnetConnect 唯一引用 0x6f7acfcd∈7acf40 284B（push
                    // 0x6f7afd40＋mov edx,6112＋call 164740；置 state=2＋建
                    // BattleNet::BattleNetChat::GetHostUser→7b0990 注册）＋164740→
                    // 1609c0 558B（8 ff15 站/6 枚去重 IAT 含 MSVCR120!
                    // _beginthreadex(160bf0) 异步 DNS）←唯一 caller 0x6f791355∈
                    // 791300 127B（DAT_6fbee698 桶表 E17-⑨ join）←唯一 caller
                    // 0x6f84741b∈8473d0 97B＝NetProviderBNET vft 0x6fa67580 slot3
                    // (+0xc)（E10-⑦ 850240 join）全链静态贯通＝〔E20-④〕1664e0
                    // 350B（ip==0→163020 181B OsNet::LOOPCONNECT 0x24B / 非零→
                    // OsNet::TCPCONNECT 0x28B→166640 379B Winsock2 非阻塞
                    // socket/ioctlsocket FIONBIO/connect WSAEWOULDBLOCK=0x2733/
                    // 1620a0 入队/SetEvent 10 枚 IAT）＋164970 全 4 站 caller 闭合
                    // {7ad060(BnetConnect cb=7abce0), 7af3c0 232B BNCS 文件传输
                    // cb=7ae980（cb push 恰 1 站 0x6f7af473；callers {7af570,7b9d50}
                    // ＝op 0x50 FileRequestParamVersioning 下游 join）, BNET slot14
                    // 847ef0 43B, LTCP slot14 84b2b0 43B}＝〔E20-⑤〕7b28f0 其余 55
                    // 首阶解码器全连续 9980B 闭合（连 E16 在库 0x5e→795510 全 56/56
                    // 覆盖＋56/56 唯一 caller 定理零例外〔站全落臂体带〕；统一骨架
                    // 55/55 建 CDataStore (vft=0x6f95211c) 尾清 04de90＋54/55 各含
                    // 恰 1 站 vt slot6 门（0344b0＝[+0x14]==[+0x10] 精确消费门，
                    // E17-① join；绝对 ff 15 [0x6f952134] 或寄存 ff /2 disp8=0x18
                    // 两形）唯 0x4d=7982c0 委托 798260 尾跳 vt+0x18；0x13=7973b0
                    // 151B 零字段读＝空载荷校验）＋字段原语补闭 {04d590 57B
                    // CDataStore::GetInt64（04d310(pos,8)＋pos+=8，83dee0 13B 包装）/
                    // 7bce00·7bce30 15B bytes[0x20]/7bce20 15B bytes[0x14]
                    // （04d5d0＝e0219/e0298 join）/9 二阶解包器 {7a9460 0x09≤99
                    // 场列表/7a9500 0x0b 频道表/7a8ed0 0x0f 聊天事件/7a98a0 0x26
                    // 资料表/7a9800 0x35/7a8b90 0x44 单 u8 子码/7a9720 0x46 新闻表/
                    // 7a8e50 0x50 签名载荷/7a8dc0 0x51 条件串}（每解体 2 站＝体内
                    // 1＋解体前 15B 前置桩尾跳 [eax+0x18]）}（全 55 枚逐 op 字段级
                    // 清册＝evidence/summaries/e0341ev40-residues.txt S5）＝EV20 新
                    // 沿留（低优·按需，全属 P3 Battle.net 协议纵深）接转 {160bf0
                    // 异步 DNS 工作线程体 / 1620a0＋I/O 轮询线程（TCPCONNECT 收发
                    // 循环）/ 7bbe33 zlib uncompress 第三消费者宿主 / 0x44 二级内层
                    // 数组与子体 {78caf0,78cba0,78cc50,78c990,78ca40,78ccd0,
                    // 794ec0..795410,7a8a10,7aa960}＋UI→NetProviderBNET slot3 接线}
                    // ＝〔EV21 定谳面消费收口〔MENU-W30 R245〕〕段全量落地清账＝
                    // 〔E21-①〕FUN_6f160bf0 异步 DNS 工作线程体 709B 2 段 NC
                    // [0x6f160bf0,0x6f160de7]∪[0x6f160df0,0x6f160ebc]（E8=0/全 .text
                    // dword 唯一 0x6f160af9∈1609c0 push 0x6f160bf0；WaitForSingleObject
                    // ([ctx+0x620])→162e70 弹请求→Storm.dll!#569/#501 拷 1KB 栈缓冲
                    // 0x400→数字 IP 路 1644b0/163ad0/0e59f0 vs 名字路 WS2_32!#52
                    // gethostbyname〔FF15 指令起点 0x6f160d51、操作数位 0x6f160d53〕
                    // →164450/15da60/0e59f0→收尾 SetEvent([ctx+0x54c]) 唤池＋CRT 尾
                    // 771125）＝〔E21-②〕FUN_6f1620a0 池插入原语 140B 9bb（CS [+0x10]/
                    // 计数 [+0x28][+0x2c]，callers 恰 3 {160860 83B 唤 +0x54c←1607a0,
                    // 1630e0 55B 唤 +0x24←163020, 166640←1664e0}）＋1607a0 FILECONNECT
                    // 工厂 178B（W32\OsTcp.cpp:0xef6，CreateFileA＋vft 0x6f963a0c
                    // .?AUFILECONNECT@OsNet@@→160860，caller 1642c0）＋I/O 轮询双模式
                    // 定谳（1668d0 守护启动体 170B←161340：[+0x618]==0 才调 164b70，
                    // param&2 起看守 162a50 495B 1s tick，恒起 166fe0；164b70 双 caller
                    // {161b70,1668d0}，站内 0x6f164b91 mov esi,161d40＋0x6f164bab mov
                    // eax,165d40＋0x6f164bb0 cmovne eax,esi 字节钉死 `[+0x618]!=0` 择
                    // IOCP 泵 161d40 37B→161bf0 336B GetQueuedCompletionStatus〔callers
                    // {161d40 E8@161d4b, 164b00 43B 门壳 E9 尾跳@164b1a}〕vs 无 IOCP
                    // 择 165d40 1168B 100ms 轮询 Sleep(100)）＋LOOP 泵 163420 1299B（纯
                    // _beginthreadex@163253∈163220）＝〔E21-③〕0x6f7bbe33 宿主＝
                    // FUN_6f7bbd70 244B 压缩 blob 读器＝zlib 第三消费者（u16 声明长＋
                    // 04d5d0 读＋887950 解压＋04d420/401/403，callers 恰 5＝case2 五
                    // FourCC 解码器→全 .text 887950 三消费者 {7bbd70,7bcb10,865790}
                    // 归属全闭）＝〔E21-④〕0x44 内层六件勘误（E20-①「定界数组」按字节
                    // 实况正名＝`55 8B EC` 函数体非数组＝动态数组读模板六实例 {78c990
                    // 171B/78ca40 176B/78caf0 171B/78cba0 176B/78ccd0 171B/78cc50 115B}，
                    // 五 RTTI 串 ANONPROFILE_CLAN{LADDER,RACE}/{LADDER,RACE}/ICONDATA；
                    // 消费侧直读记：全 .text E8 普查每体 4 站〔除 Ghidra 报 2 caller
                    // 外另含 0x6f795/797d 与 0x6f7a8/7a96 两处 E8 站〕）＋五 FourCC
                    // 解码器＝压缩字段读模板五实例（7bbd70→CDataStore vft 0x6f95211c
                    // 尾清 slot1 04de90＋Ordinal_403 释放行 0x1824〔URL 795410=0x183c〕；
                    // 消费侧直读精化候选：实字节配对 {795410 URL idx0→78ec00 0x183c,
                    // 7950a0 MAP idx1→794da0, 795190 TYPE idx2→794e30, 794ec0 DESC idx3
                    // →794c80, 794fb0 LADR idx4→794d10}，EV21 原文 794c80 标 URL idx0
                    // 不回改只登记）＋附件 7a8a10 137B（0x09 场列表条目：4×04d4f0＋
                    // 83ded0 Int64＋3×04dcb0 {0x20,0x10,0x80}）＋7aa960 17B（{ptr,len}
                    // →04e350 写壳）＝〔E21-⑤〕NetProviderBNET::slot3 (8473d0) 双通道
                    // 负（E8=0/E9=0/.text dw=0、全文件 dw 唯 .rdata 0x6fa6758c）＝纯虚表
                    // 分派 UI 接线 Pending 归后窗＝〔E21-⑥〕_beginthreadex (IAT
                    // 0x6f94e3ec) 全谱 8 站 {157540 dyn-edx, 15af12→166c80, 15df0e→
                    // 15df40, 160b01→160bf0, 163253→163420, 164bb8 cmov(161d40|165d40),
                    // 166906→162a50, 16695e→166fe0}＋157530 45B 通用线程包装 5 站
                    // {05e22d,05e620,1546ee,169bbf,7b003a}＝EV21 新沿留（低优·按需，P3
                    // 战网协议纵深）接转 {166fe0 池第二工作线程/161b70 IOCP 启动宿主/
                    // 161340 池 bootstrap/1642c0 FILECONNECT 上游/164b00 43B 门壳/五内层
                    // 走码器 {794c80,794d10,794da0,794e30,78ec00}/六元素读取器与三复合
                    // 宿主 {78da30,78da80,78e410}/DNS 原语族细字段/157530 其余四站/
                    // 163220·163420 LOOP 泵上下游/UI→NetProviderBNET::slot3 虚分派}
                    // ＋域外登记新增（save/write.rs L131 `FUN_6f160860〔体未开，E-0092
                    // 未决④〕` 现已由 E21-② 体级闭合，归 save 域窗按需回写；与既定
                    // game_hud 0x6f950b70 及 save 系 04ea50 同零触碰维持）
                    // ＋勘正精化三笔维持（E16-⑤/E16-⑥/E18-⑤ 原文不回改）＋消费侧
                    // 两件维持不裁定（op 0x09/op 0x05）＋(vii)(viii) 运行期维持归
                    // 他机（WardenClient slots[8..12] 静态双子类与 NetProviderBNET
                    // slot3→7abce0 静态全链均已闭合；余＝泵字节流来源/Warden 模块
                    // 装载时序/DAT_6fbee698 写方时序）＝产品无网络栈承载纯注记）
                    // ＝〔EV22 定谳面消费收口〔MENU-W31 R247〕〕段全量落地清账＝
                    // 〔E22-①〕UI→NetProviderBNET::slot3 静态全链贯通收口（E21-⑤
                    // Pending 撤销＝静态面已闭；运行期触发序仍归他机 (vii)(viii)
                    // 维持）：2c8120 BN init（体首 FUN_6f2f0470"BNET_CONNECT_INIT"
                    // →尾 FUN_6f30e610；tag 装载指令起点 0x6f2c81e1 mov ecx,'BNET'
                    // ＝十站表 BNET×1，E-0273 join）→尾 840080 工厂（'BNET' 四字
                    // 分派）→847440→846f30 ctor（vft 写站 0x6f846f70＝Net::
                    // NetProviderBNET::vftable 0x6fa67580，全文件 dword 恰 2 引用＝
                    // ctor 0x6f846f72＋析构侧候选 0x6f8470cc；零填 +0x694..+0x7d8
                    // →[+0x2b4]=8B 组件对象）→6fbf018c 注册＋单例 0xe 写入→尾
                    // 83fa50 slot3 分派（27B getter(0xe)→je→FF 52 0C 站 0x6f83fa66；
                    // 全 .text 44 站 getter 普查唯一 [+0xc] 虚调站；唯一 E8 caller
                    // 0x6f30e7ea∈30e610＝上文挂接支三体之一）→8473d0 slot3 本体
                    // 97B（[+0x698] 门→[+0x69c] 布防→847560＋791300 E20-③ join／
                    // else 850240(5) 事件原语）＝〔孪生收口 E-0338 未决⑥⑦闭〕
                    // 30d5c0 31B（getter(0xd)→latch 门 je rel32 @0x6f30d5da→fa30）
                    // ＝StartGame 臂辅助体（唯一 E8 caller 0x6f2dc6d0∈2dc570
                    // case0）／fa30 22B 无门变体三通道零引用＝死代码变体／84ed30
                    // 11B＝组件 vt slot12 尾跳（与 852150 slot13 孪生）＋Ghidra 伪码
                    // 归属伪影第三起（fa30 伪码名/callers 返 30d5c0/2dc570 合并体边
                    // ＝字节面权威两体分立）＋840560 排歧＝slot24 getter（FF 52 60
                    // 站 0x6f840580，唯一 caller 0x6f28399a∈283860）＝〔E22-②〕
                    // I/O 池余体全闭（161b70 119B IOCP 启动宿主唯一 caller 16151e∈
                    // 161340／161ab0 IOCP 创建站 CreateIoCompletionPort＋
                    // GetSystemInfo→[ecx]=2×CPU／166fe0 829B 100ms 节拍辅助泵
                    // _beginthreadex@16695e／164b00 38B 等待门＝IOCP 泵 vs Sleep
                    // 双模式／1642c0 FILECONNECT 上游唯一 caller 87925e∈8791d0
                    // 存档侧／15df40 2357B OsTcp 核心泵线程新体级）＝〔E22-③〕
                    // 157530 5/5 站归属全钉（169b10 196B SndLoader 串 0x6f963b34
                    // 音效装载线程命名站＝第 5 站闭＋_beginthreadex 8/8 新容器
                    // 15af12∈15aea0→166c80）＝〔E22-④〕LOOP 泵上下游四件＋DNS
                    // 原语族六件全闭（163220 95B bootstrap 唯一 caller 1614bc／
                    // 163180 160B 0x5b4 tag 回收唯一 caller 163624∈163420／
                    // 15f450 326B 发送缓冲唯一 caller 1635f4＋164180 send 恰 4 站／
                    // 1604a0 47B 断开辅助 11 caller 集 15a-16a 带／15f400 65B IOCP
                    // 文件分派唯一 caller 161cf5／167b10 142B 桶间搬移 6 caller＝
                    // 4∈15df40+2∈163420／162e70 34B 请求表查找 4 caller∈160bf0／
                    // 163ad0 槽分配 2 caller／1644b0 本机 sockaddr 唯一 caller
                    // 160cd6／164450 46B 直构 8 caller 含 0x6f7ad869∈15B 未析真码
                    // 壳 7ad860／15da60 ';' 追加 2 caller／0e59f0 67B 尾插 4 caller
                    // 跨域）＝〔E22-⑤〕0x44 内层全闭＋W30 精化③④双裁定（四走码器
                    // {794c80 DESC,794d10 LADR,794da0 MAP,794e30 TYPE} 唯一 caller
                    // ∈对应解码器＋grow/逐元素站钉；78ec00 URL idx0 走码器裁定成立
                    // ＝体界 [0x6f78ec00,0x6f78ec7d) 4×04dcb0(0x104)＋2 caller
                    // {78ea56 复用,795481 专属}；六元素读取器 {78d860,78d880,78d8a0,
                    // 78d8c0,78ea10,78d8e0} 全 .text E8 恰 1 站＝复合宿主；三复合
                    // 宿主 {78da30,78da80,78e410} 唯一 caller∈0x6f2f CNetEvent
                    // 记录域〔E22-⑧ 正名＝CBattleNetEvent* 事件构造体族：2f35d0=
                    // AnonProfile 0x400900e0/2f3710=AnonProfileClan 0x400900fa/
                    // 2f5890=IconList 0x400900f7＝0x44 内层复合读取业务终点〕；四枚
                    // 未析区真码镜像 {795730,797cf0,7a8cc0,7a9690} 序言 56 57 8b f2
                    // 8b f9＝真码非伪影＋**E22-⑧ 三通道全零＝未接线编译器重复体
                    // 死代码销案**（与 fa30 同型；E22-⑤「镜像上游 callers 沿留」
                    // 按死代码销案不必再追））＋消费侧直读精化登记（不回改
                    // EV22 原文）：E22-⑤ 精化③「六读取器每体恰 4 站」的「六读取器」
                    // 按 callers 签名甄别＝EV21-④ 动态数组读模板六实例 {78c990,
                    // 78ca40,78caf0,78cba0,78ccd0,78cc50}（4 站＝{复合宿主,795/797d
                    // 带,7a8/7a96 带,7b3xxx 臂带}；E22-⑤ 六元素读取器恰 1 站——两
                    // 「六件」集合分立，T25 (e) 双组全钉）＝EV22 新沿留处置＝E22
                    // 续⑥⑦⑧（同窗续批 2945b981，R246 续）闭账 {847560 27B
                    // slot2/slot3 共享臂定谳/850240 22B 薄壳→84bba0 220B 真投递体
                    // ＝回收池 CDataStore 载荷"EngineNet#Recycled#Event#Data"/
                    // 164180 73B send 包装/15c510 双相侵入式回收/169810 10B 上游
                    // 144b50/161340 thunk 上游容器全钉/8470a0 180B 矢量删除析构＝
                    // 第二 vft 写站 0x6f8470cc 析构侧裁定成立/859190 NetClient
                    // 组件 dtor/+0x2b4 组件类 TD＝Net::NetClient 定谳〔真主表
                    // 0x6fa678d8 18 槽；84ed30 尾跳真目标 85a400·852150→864a50
                    // 双孪生闭合〕/0x6f2f 三容器＝CBattleNetEvent* 正名/四镜像簇
                    // ＋7ad860 三通道死代码销案}＝EV22 续新沿留（低优·按需，P3
                    // 战网协议纵深）接转 {855bb0 slot12 state-4 臂体/855f30 slot13
                    // state-4·5 臂体/850ab0 CDataStore 投递本体与事件码全表/
                    // 84f9f0 对取原语/160990 socket 函数对取/859190 体级/7adef0
                    // 桶派发体/166ba0 余段〔头段在档 1616B 大分配〕/CBattleNetEvent
                    // 族其余事件 id}＋勘正候选登记（e0341 fact⑦「主表 0x6fa678b4
                    // 恰 27 槽」表基错位 9 槽＝真主表 0x6fa678d8 18 槽，归其域窗）
                    // ＋UI→slot3 运行期触发序归他机维持＋消费侧两件维持不裁定＋
                    // 域外登记维持（save/write.rs L131 FUN_6f160860 已 E21-② 闭合）
                    // ＋勘正精化维持（E16-⑤/E16-⑥/E18-⑤/E22-⑤ URL idx0 标签裁定
                    // ＝EV21 原文不回改）；切屏 1 挂完成支。
                    // tag3 保险/case3 超时＝定谳登记不承载（EV2 事实⑦⑨）。
                    if self.rt.mgr.current == Some(11) && self.lan_chatroom.is_some() {
                        if let Some(chat) = self.lan_chatroom.as_mut() {
                            chat.countdown.arm();
                        }
                        let now = self.rt.timer_clock_secs;
                        self.rt.arm_case_timer(
                            11,
                            super::super::lan::countdown::COUNTDOWN_TICK_CASE,
                            crate::glue::cases::FN_COUNTDOWN_ARM,
                            super::super::lan::countdown::COUNTDOWN_STEP_SECS,
                            now,
                        );
                        self.pending_chatroom_start =
                            Some(super::super::lan::countdown::PendingChatroomStart::Client);
                        println!(
                            "COUNTDOWN-ARM screen=11 client site={:#x} tag2=1.0f now={now:.3} (E-0341 事实④ 客机同链＝LAN-GAME-STARTING 0x0A/0x0B 到达)",
                            crate::glue::cases::FN_COUNTDOWN_ARM
                        );
                    } else {
                        // 非屏 11 语境（事件迟到/已离屏）：既有即切面保持。
                        println!("LAN-GAME-STARTING (0x0A/0x0B countdown)");
                        self.loading_map_path_pending =
                            self.lan_chatroom.as_ref().and_then(|c| c.map_path.clone());
                        self.switch_with_audio(1, "lan-client-start-0x0b");
                    }
                }
                super::super::lan_net::LanNetEvent::HostDisconnected => {
                    if let Some(chat) = self.lan_chatroom.as_mut() {
                        chat.multiplayer = false;
                    }
                    self.lan_net.stop();
                    if self.rt.mgr.current == Some(11) {
                        self.show_lan_error("NETERROR_COULDNOTCONNECT", Some(8));
                        self.switch_with_audio(8, "lan-host-lost");
                    }
                }
            }
        }
    }
}
