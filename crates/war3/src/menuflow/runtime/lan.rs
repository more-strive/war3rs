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
                // ── 屏 11 GameChatroom：StartGame(0)→Loading / Cancel(1|4)→DAT_6fb69028（E-0323⑤）──
                (11, 0) => {
                    let multi = self.lan_chatroom.as_ref().is_some_and(|c| c.multiplayer);
                    // 带门输入＋交接 game_type_flags 同源一次计算（E-0338 增补
                    // LMLOAD-EV S3 双形表）：读档源 `return_screen==10` →
                    // `0x200` 字面＝存档局位（带门拒建＋世界相位存档局路由，
                    // LMLOAD-SAVEDGAME-W）；创房源 `8` → `1`
                    // ＝`LAN_HOST_ENTRY_FORMS[0].flags`。栅前登记，屏 1 切入钩
                    // `mem::take` 消费。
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
                    self.loading_gate_pending = game_type_flags;
                    self.switch_with_audio(1, "lan-chatroom-start");
                    switched = true;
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
                            "LOAD-REQUEST source=lan-chatroom-start game={} map={} adv_flags={:#x} speed={} multi={multi} (E-0323 C5)",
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
                    // `DAT_6fb69028=0xa`）与新对局源 `8` 同臂同交接。R185 的
                    // `return_screen != 10` 排除属产品工程声明而非原版形（勘正候选①：LAN
                    // 读档局装载链入口＝屏 10 case0 `FUN_6f2cd2e0` 直调
                    // `FUN_6f283320(flags=0x200)`，**不经** `FUN_6f2d8880` 族）。
                    // 读档源交接载荷携**存档局位**（`game_type_flags=0x200` 字面，臂顶
                    // 同源计算）——世界相位装载入口按装载执行体存档局支路由
                    // （`FUN_6f282fc0` 门 `[ecx+0xa0]&0x200`；LMLOAD-SAVEDGAME-W：
                    // CSaveGame 读面→S5 安装记录→嵌入地图链→世界相位）。
                    if let Some(map_path) = self
                        .lan_chatroom
                        .as_ref()
                        .filter(|c| {
                            super::super::lmload_e0338::start_handoff_allowed(c.return_screen)
                        })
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
                            "PLAY-REQUEST-REGISTERED source={} map={map_path} flags={:#x} gate_bit=true (E-0323 C5 世界交接＋E-0229 面2⑧＋E-0338 LMLOAD-EV S6 两源同交接)",
                            super::super::lmload_e0338::start_handoff_source(handoff_return_screen),
                            crate::game_session::PLAY_REQUEST_GATE_BIT
                        );
                    }
                    if multi {
                        self.lan_net.host_start_game();
                    }
                }
                (11, 1 | 4) => {
                    let multi = self.lan_chatroom.as_ref().is_some_and(|c| c.multiplayer);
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
                    println!("LAN-GAME-STARTING (0x0A/0x0B countdown)");
                    self.switch_with_audio(1, "lan-client-start-0x0b");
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
