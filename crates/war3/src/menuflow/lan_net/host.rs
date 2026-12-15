//! 局域网传输宿主·对外 API（`impl LanNetworkHost` 分文件承载，2026-12-11 自 `lan_net.rs` 外移）。

use super::*;

impl LanNetworkHost {
    pub fn new_with_port(discovery_port: u16) -> Self {
        Self {
            mode: LanMode::Idle,
            discovery_port,
            next_host_counter: 1,
            ingame_events: Vec::new(),
        }
    }

    /// 取走对局内事件（C9–C12 消费面；总装窗每帧调）。
    pub fn take_ingame_events(&mut self) -> Vec<LanIngameEvent> {
        std::mem::take(&mut self.ingame_events)
    }

    /// 房主登记本地地图文件（供片源 + `0x3D` 真 size/crc32；C9）。
    pub fn host_supply_map(&mut self, bytes: Vec<u8>) {
        if let LanMode::Hosting(h) = &mut self.mode {
            h.ingame.map_bytes = Some(bytes);
        }
    }

    /// 客机登记本机地图形态（C9 缺图下载门）：`present`=本地已有图；
    /// `bytes`=作为供者时可发片的数据；`download_dir`=`Maps\Download\` 落盘根。
    pub fn client_set_local_map(
        &mut self,
        present: bool,
        bytes: Option<Vec<u8>>,
        download_dir: Option<PathBuf>,
    ) {
        if let LanMode::Client(c) = &mut self.mode {
            c.ingame.local_map = present;
            c.ingame.local_map_bytes = bytes;
            c.ingame.download_dir = download_dir;
        }
    }

    /// 客机排队一条对局动作（入 `0x26` 上行批；C10/C12）。
    pub fn client_send_action(&mut self, payload: &[u8]) -> bool {
        if let LanMode::Client(c) = &mut self.mode {
            if !c.joined {
                return false;
            }
            c.ingame.pending_actions.push(payload.to_vec());
            return true;
        }
        false
    }

    /// 房主踢人（C11）：给该客机发 `0x1B` + 向其余人 relay `0x06`，移出会话。
    pub fn host_kick_player(&mut self, pid: u8) {
        if let LanMode::Hosting(h) = &mut self.mode {
            let Some(idx) = h.peers.iter().position(|p| p.player_id == Some(pid)) else {
                return;
            };
            let kick = TcpW3gsPacket::Kick.encode();
            let _ = h.peers[idx].stream.write_all(&kick);
            if let Some(name) = h.player_names.get(&pid).cloned() {
                let pi = TcpW3gsPacket::PlayerInfo {
                    counter: h.host_counter,
                    player_id: pid,
                    player_name: name,
                }
                .encode();
                for (j, p) in h.peers.iter_mut().enumerate() {
                    if j != idx && p.player_id.is_some() {
                        let _ = p.stream.write_all(&pi);
                    }
                }
            }
            h.peers.remove(idx);
            h.release_player(pid);
            h.broadcast_slotinfo();
        }
    }

    /// 诊断面：Host `Router` 状态（0 大厅 / 3 倒计时完成 / 6 对局）。
    pub fn host_router_state(&self) -> Option<u8> {
        match &self.mode {
            LanMode::Hosting(h) => Some(h.ingame.router_state),
            _ => None,
        }
    }

    /// 诊断面：Client 对局状态机（0..7）。
    pub fn client_ingame_state(&self) -> Option<u8> {
        match &self.mode {
            LanMode::Client(c) => Some(c.ingame.state),
            _ => None,
        }
    }

    pub fn is_hosting(&self) -> bool {
        matches!(self.mode, LanMode::Hosting(_))
    }

    pub fn is_client(&self) -> bool {
        matches!(self.mode, LanMode::Client(_))
    }

    /// 房主实际监听的 TCP 端口（若当前处于 Hosting 态）。
    pub fn hosting_tcp_port(&self) -> Option<u16> {
        match &self.mode {
            LanMode::Hosting(h) => Some(h.listen_port),
            _ => None,
        }
    }

    /// 房主实际绑定的 UDP 发现端口（便于测试与诊断）。
    pub fn hosting_udp_port(&self) -> Option<u16> {
        match &self.mode {
            LanMode::Hosting(h) => h
                .udp
                .as_ref()
                .and_then(|s| s.local_addr().ok())
                .map(|a| a.port()),
            _ => None,
        }
    }

    /// 发现/广播使用的 UDP 基准端口（6112；诊断面）。
    pub fn discovery_port(&self) -> u16 {
        self.discovery_port
    }

    /// 进入屏 8（`LocalMultiplayerJoin`）：启动非阻塞 UDP 找房广播并立即发首轮 `0x2F SEARCHGAME`。
    pub fn start_discovery(&mut self) -> bool {
        if matches!(self.mode, LanMode::Discovering(_)) {
            return true;
        }
        self.stop();
        let udp = bind_udp_nonblocking(self.discovery_port).or_else(|_| bind_udp_nonblocking(0));
        let Ok(udp) = udp else {
            return false;
        };
        let mut sess = DiscoverySession {
            udp,
            target_port: self.discovery_port,
            games: BTreeMap::new(),
            last_search: Instant::now() - SEARCH_INTERVAL,
        };
        send_search_broadcast(&sess.udp, sess.target_port);
        sess.last_search = Instant::now();
        self.mode = LanMode::Discovering(sess);
        true
    }

    /// 屏 9/10 建房进屏 11：开启 TCP 监听 + UDP 广播广告（`0x31` + `0x30` + `5000ms` `0x32`）。
    #[allow(clippy::too_many_arguments)]
    pub fn start_host(
        &mut self,
        preferred_tcp_port: u16,
        game_name: String,
        host_name: String,
        map_path: String,
        speed: u8,
        adv_flags: u32,
        slots: Vec<SlotRecord9B>,
        custom_forces: bool,
    ) -> Result<u16, String> {
        self.stop();
        let base_port = if preferred_tcp_port == 0 {
            W3GS_DEFAULT_PORT
        } else {
            preferred_tcp_port
        };
        let mut bound = None;
        for delta in 0..=HOST_PORT_PROBE_SPAN {
            let p = base_port.saturating_add(delta);
            if let Ok(l) = TcpListener::bind(SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, p)) {
                let _ = l.set_nonblocking(true);
                bound = Some((l, p));
                break;
            }
        }
        let (listener, listen_port) = match bound {
            Some(x) => x,
            None => {
                let l = TcpListener::bind(SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 0))
                    .map_err(|e| format!("tcp-bind: {e}"))?;
                let _ = l.set_nonblocking(true);
                let p = l.local_addr().map(|a| a.port()).unwrap_or(base_port);
                (l, p)
            }
        };
        let udp = bind_udp_nonblocking(self.discovery_port)
            .or_else(|_| bind_udp_nonblocking(0))
            .ok();
        let host_counter = self.next_host_counter;
        self.next_host_counter = self.next_host_counter.wrapping_add(1).max(1);
        let mut player_names = BTreeMap::new();
        player_names.insert(1, host_name.clone());
        let now = Instant::now();
        let host = HostSession {
            listener,
            listen_port,
            udp,
            udp_broadcast_port: self.discovery_port,
            host_counter,
            entry_key: host_counter.wrapping_mul(0x9E37_79B9) ^ 0x5A5A_1234,
            game_name,
            host_name,
            map_path,
            speed,
            adv_flags,
            slots,
            custom_forces,
            player_names,
            next_pid: 2,
            peers: Vec::new(),
            started_at: now,
            last_refresh: now,
            random_seed: 0x1234_5678,
            ingame: HostIngame {
                router_state: 0,
                loaded: BTreeSet::new(),
                pending: Vec::new(),
                pending_records: Vec::new(),
                turn_no: 0,
                last_turn_at: None,
                last_gap_ms: 0,
                latency_ms: 3,
                inflight: None,
                inflight_since_ms: None,
                lag_timeout_fired: false,
                ack: BTreeMap::new(),
                transfers: BTreeMap::new(),
                upload: None,
                map_bytes: None,
                ping_counter: 0,
            },
        };
        host.broadcast_create_and_info();
        self.mode = LanMode::Hosting(host);
        Ok(listen_port)
    }

    /// 屏 8 客机点「加入游戏」：向房主发起 TCP 连接并发送 `W3GS_REQJOIN (0x1E)`。
    pub fn start_join(
        &mut self,
        game: &DiscoveredLanGame,
        player_name: &str,
    ) -> Result<(), String> {
        self.stop();
        let target = SocketAddr::V4(SocketAddrV4::new(game.host_ip, game.host_port));
        let mut stream = TcpStream::connect_timeout(&target, Duration::from_millis(1200))
            .map_err(|e| format!("tcp-connect: {e}"))?;
        let _ = stream.set_nodelay(true);
        let _ = stream.set_nonblocking(true);
        let req = TcpW3gsPacket::ReqJoin {
            host_counter: game.host_counter,
            entry_key: game.entry_key,
            listen_port: self.discovery_port,
            peer_key: 0x0102_0304,
            player_name: player_name.to_string(),
        };
        let bytes = req.encode();
        stream
            .write_all(&bytes)
            .map_err(|e| format!("reqjoin-send: {e}"))?;
        self.mode = LanMode::Client(ClientSession {
            stream,
            rx_buf: Vec::new(),
            joined: false,
            my_pid: 0,
            game_name: game.game_name.clone(),
            map_path: game.map_path.clone(),
            speed: game.speed,
            slots: Vec::new(),
            player_names: BTreeMap::new(),
            ingame: ClientIngame {
                state: 0,
                local_map: false,
                local_map_bytes: None,
                download_dir: None,
                map_record: None,
                upload: None,
                loaded_slots: BTreeSet::new(),
                sent_loaded: false,
                turn: ClientTurn::new(),
                pending_actions: Vec::new(),
                last_action_send: None,
                last_ping: None,
            },
        });
        Ok(())
    }

    /// 房主在大厅修改槽位后调用：更新并向全部客机广播 `SLOTINFO (0x09)` 与 UDP `REFRESHGAME (0x32)`。
    pub fn host_sync_slots(&mut self, slots: &[SlotRecord9B]) {
        if let LanMode::Hosting(h) = &mut self.mode {
            h.slots = slots.to_vec();
            h.broadcast_slotinfo();
            h.broadcast_refresh();
        }
    }

    /// 在大厅发送聊天：房主广播 `CHAT_FROM_HOST (0x0F)`；客机发 `CHAT_TO_HOST (0x28)`。
    pub fn send_lobby_chat(&mut self, text: &str) {
        match &mut self.mode {
            LanMode::Hosting(h) => {
                let to: Vec<u8> = h.peers.iter().filter_map(|p| p.player_id).collect();
                if !to.is_empty() {
                    let pkt = TcpW3gsPacket::lobby_chat(true, to, 1, text).encode();
                    h.send_to_all_peers(&pkt);
                }
            }
            LanMode::Client(c) if c.joined => {
                let pkt = TcpW3gsPacket::lobby_chat(false, vec![0xFF], c.my_pid, text).encode();
                let _ = c.stream.write_all(&pkt);
            }
            _ => {}
        }
    }

    /// 客机请求修改自己槽位属性（`CHAT_TO_HOST 0x28`：`0x11`=队伍、`0x12`=颜色、`0x13`=种族、`0x14`=残障）。
    pub fn client_request_slot_change(&mut self, flag: u8, value: u8) {
        if let LanMode::Client(c) = &mut self.mode {
            if c.joined {
                let pkt = TcpW3gsPacket::Chat {
                    from_host: false,
                    to_pids: vec![1],
                    from_pid: c.my_pid,
                    flag,
                    extra: vec![value],
                }
                .encode();
                let _ = c.stream.write_all(&pkt);
            }
        }
    }

    /// 客机请求切换自己槽位种族（`CHAT_TO_HOST 0x28 flag=0x13`）。
    pub fn client_request_race(&mut self, race_code: u8) {
        self.client_request_slot_change(CHAT_FLAG_RACE_CHANGE, race_code);
    }

    /// 房主点「开始游戏」：向全部客机发 `COUNTDOWN_START (0x0A)` + `COUNTDOWN_END (0x0B)` 并撤下广告 `0x33`；
    /// 同时进 `Router` 倒计时完成态（`[router+0xe4]=3`）并广播本机装载 `0x08 [1]`（C12）。
    pub fn host_start_game(&mut self) {
        if let LanMode::Hosting(h) = &mut self.mode {
            let start = TcpW3gsPacket::CountdownStart.encode();
            let end = TcpW3gsPacket::CountdownEnd.encode();
            h.send_to_all_peers(&start);
            h.send_to_all_peers(&end);
            h.broadcast_decreate();
            h.ingame.router_state = 3;
            h.ingame.loaded.insert(1);
            h.ingame.last_turn_at = None;
            h.ingame.inflight = None;
            h.ingame.inflight_since_ms = None;
            h.ingame.lag_timeout_fired = false;
            let self_loaded = TcpW3gsPacket::PlayerLoaded { slot: 1 }.encode();
            h.send_to_all_peers(&self_loaded);
            h.try_schedule_map();
        }
    }

    /// 停止当前网络态：房主发 `DECREATEGAME (0x33)` + `PLAYERLEFT`；客机发 `LEAVEGAME (0x21)`。
    pub fn stop(&mut self) {
        let prev = std::mem::replace(&mut self.mode, LanMode::Idle);
        match prev {
            LanMode::Hosting(mut h) => {
                let left = TcpW3gsPacket::PlayerLeft {
                    player_id: 1,
                    reason: 7,
                }
                .encode();
                h.send_to_all_peers(&left);
                h.broadcast_decreate();
            }
            LanMode::Client(mut c) => {
                let leave = TcpW3gsPacket::LeaveGame(7).encode();
                let _ = c.stream.write_all(&leave);
            }
            LanMode::Discovering(_) | LanMode::Idle => {}
        }
    }

    /// 非阻塞每帧轮询，返回本帧网络事件；对局内事件经 [`Self::take_ingame_events`] 取。
    pub fn poll(&mut self) -> Vec<LanNetEvent> {
        let mut events = Vec::new();
        let mut ingame = Vec::new();
        let mut disconnect_client = false;
        match &mut self.mode {
            LanMode::Idle => {}
            LanMode::Discovering(d) => {
                let now = Instant::now();
                if now.duration_since(d.last_search) >= SEARCH_INTERVAL {
                    send_search_broadcast(&d.udp, d.target_port);
                    d.last_search = now;
                }
                let mut changed = false;
                let mut buf = [0u8; 4096];
                while let Ok((n, src)) = d.udp.recv_from(&mut buf) {
                    let ip = match src {
                        SocketAddr::V4(v4) => *v4.ip(),
                        SocketAddr::V6(_) => continue,
                    };
                    let Some(pkt) = UdpW3gsPacket::decode(&buf[..n]) else {
                        continue;
                    };
                    match pkt {
                        UdpW3gsPacket::GameInfo {
                            host_counter,
                            entry_key,
                            game_name,
                            stat_encoded,
                            slots_total,
                            game_type,
                            players_current,
                            host_port,
                            ..
                        } => {
                            // statString 按 E-0331 增补 Q10 布局解析（speed u8 / adv_flags u32 分立）；
                            // 解码失败条目按 Q8 保持摘要清空（`stat_decoded=false`），行面字段取中性缺省。
                            let parsed = parse_stat_string_encoded(&stat_encoded);
                            let (speed, adv_flags, map_path, host_name) = match &parsed {
                                Some(s) => {
                                    (s.speed, s.adv_flags, s.map_path.clone(), s.creator.clone())
                                }
                                None => (
                                    1,
                                    crate::glue::teamsetup::ADV_OPT_DEFAULT_FLAGS,
                                    String::new(),
                                    String::new(),
                                ),
                            };
                            let key = (host_counter, game_name.clone());
                            let entry = DiscoveredLanGame {
                                host_ip: ip,
                                host_port,
                                host_counter,
                                entry_key,
                                game_name,
                                host_name,
                                map_path,
                                speed,
                                adv_flags,
                                game_type,
                                stat_decoded: parsed.is_some(),
                                players_current,
                                slots_total: slots_total.max(1),
                                last_seen: now,
                            };
                            d.games.insert(key, entry);
                            changed = true;
                        }
                        UdpW3gsPacket::CreateGame { .. } => {
                            send_search_to(&d.udp, src);
                        }
                        UdpW3gsPacket::RefreshGame {
                            host_counter,
                            players_current,
                            ..
                        } => {
                            for ((gc, _), g) in &mut d.games {
                                if *gc == host_counter {
                                    g.players_current = players_current;
                                    g.last_seen = now;
                                    changed = true;
                                }
                            }
                        }
                        UdpW3gsPacket::DecreateGame { host_counter } => {
                            let before = d.games.len();
                            d.games.retain(|(gc, _), _| *gc != host_counter);
                            if d.games.len() != before {
                                changed = true;
                            }
                        }
                        UdpW3gsPacket::SearchGame { .. } => {}
                    }
                }
                let before = d.games.len();
                d.games
                    .retain(|_, g| now.duration_since(g.last_seen) <= GAME_EXPIRE);
                if d.games.len() != before {
                    changed = true;
                }
                if changed {
                    events.push(LanNetEvent::GamesUpdated(
                        d.games.values().cloned().collect(),
                    ));
                }
            }
            LanMode::Hosting(h) => {
                h.poll(&mut events, &mut ingame);
            }
            LanMode::Client(c) => {
                if !c.poll(&mut events, &mut ingame) {
                    disconnect_client = true;
                }
            }
        }
        if disconnect_client {
            self.mode = LanMode::Idle;
        }
        self.ingame_events.extend(ingame);
        events
    }
}
