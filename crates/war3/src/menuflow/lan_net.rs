//! 局域网真 UDP 6112 发现与 TCP 建房/加入/大厅多玩家同步宿主（E-0325 增补一 C7）。
//!
//! 仅使用标准库 `std::net` 非阻塞套接字，零额外依赖：
//! - 跨机：标准 W3GS UDP `255.255.255.255:6112` 广播与 TCP 端口直连；
//! - 同机双开：若 `6112` 已被另一实例占用，Discovery 自动回退临时 UDP 口发 `0x2F` 给 `127.0.0.1:6112`
//!   并接收单播 `0x30 GAMEINFO`，Host 按 `NetProviderLTCP::vt[15]` 顺延尝试 `port..=port+8`。

use std::collections::BTreeMap;
use std::io::{ErrorKind, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, TcpListener, TcpStream, UdpSocket};
use std::time::{Duration, Instant};

use crate::glue::teamsetup::SlotRecord9B;
use crate::glue::w3gs::{
    build_stat_string_encoded, decode_slot_data, encode_slot_data, encode_sockaddr_v4,
    parse_stat_string_encoded, try_split_frame, TcpW3gsPacket, UdpW3gsPacket,
    CHAT_FLAG_COLOR_CHANGE, CHAT_FLAG_HANDICAP_CHANGE, CHAT_FLAG_LOBBY, CHAT_FLAG_RACE_CHANGE,
    CHAT_FLAG_TEAM_CHANGE, PRODUCT_W3XP, REJECT_JOIN_FULL, VERSION_127, W3GS_ADVERTISE_REFRESH_MS,
    W3GS_DEFAULT_PORT,
};

const SEARCH_INTERVAL: Duration = Duration::from_millis(1500);
const GAME_EXPIRE: Duration = Duration::from_secs(12);
const HOST_PORT_PROBE_SPAN: u16 = 8;

/// 局域网发现的房间条目（含完整网络锚点，供屏 8 展示与 TCP Join）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredLanGame {
    pub host_ip: Ipv4Addr,
    pub host_port: u16,
    pub host_counter: u32,
    pub entry_key: u32,
    pub game_name: String,
    pub host_name: String,
    pub map_path: String,
    pub speed: u8,
    pub game_flags: u32,
    pub players_current: u32,
    pub slots_total: u32,
    pub last_seen: Instant,
}

/// 轮询网络产生的 UI 同步事件。
#[derive(Debug, Clone)]
pub enum LanNetEvent {
    GamesUpdated(Vec<DiscoveredLanGame>),
    JoinedLobby {
        my_pid: u8,
        slots: Vec<SlotRecord9B>,
        player_names: BTreeMap<u8, String>,
        game_name: String,
        map_path: String,
        speed: u8,
    },
    JoinRejected {
        error_key: &'static str,
    },
    SlotsUpdated {
        slots: Vec<SlotRecord9B>,
        player_names: BTreeMap<u8, String>,
    },
    ChatReceived {
        from_pid: u8,
        from_name: String,
        text: String,
    },
    GameStarting,
    HostDisconnected,
}

struct PeerConn {
    stream: TcpStream,
    rx_buf: Vec<u8>,
    player_id: Option<u8>,
    player_name: String,
}

struct HostSession {
    listener: TcpListener,
    listen_port: u16,
    udp: Option<UdpSocket>,
    udp_broadcast_port: u16,
    host_counter: u32,
    entry_key: u32,
    game_name: String,
    host_name: String,
    map_path: String,
    speed: u8,
    game_flags: u32,
    slots: Vec<SlotRecord9B>,
    player_names: BTreeMap<u8, String>,
    next_pid: u8,
    peers: Vec<PeerConn>,
    started_at: Instant,
    last_refresh: Instant,
    random_seed: u32,
}

struct ClientSession {
    stream: TcpStream,
    rx_buf: Vec<u8>,
    joined: bool,
    my_pid: u8,
    game_name: String,
    map_path: String,
    speed: u8,
    slots: Vec<SlotRecord9B>,
    player_names: BTreeMap<u8, String>,
}

struct DiscoverySession {
    udp: UdpSocket,
    target_port: u16,
    /// 发现表（去重键=`(host_counter, game_name)`——同一房经广播与本机回环两条路
    /// 到达时源 IP 不同〔LAN IP vs 127.0.0.1〕，按原版行为视为同一局）。
    games: BTreeMap<(u32, String), DiscoveredLanGame>,
    last_search: Instant,
}

enum LanMode {
    Idle,
    Discovering(DiscoverySession),
    Hosting(HostSession),
    Client(ClientSession),
}

/// 局域网非阻塞网络传输宿主（挂入 `MenuRuntime`）。
pub struct LanNetworkHost {
    mode: LanMode,
    discovery_port: u16,
    next_host_counter: u32,
}

impl Default for LanNetworkHost {
    fn default() -> Self {
        Self::new_with_port(W3GS_DEFAULT_PORT)
    }
}

impl LanNetworkHost {
    pub fn new_with_port(discovery_port: u16) -> Self {
        Self {
            mode: LanMode::Idle,
            discovery_port,
            next_host_counter: 1,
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
        game_flags: u32,
        slots: Vec<SlotRecord9B>,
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
            game_flags,
            slots,
            player_names,
            next_pid: 2,
            peers: Vec::new(),
            started_at: now,
            last_refresh: now,
            random_seed: 0x1234_5678,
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

    /// 客机请求切换自己槽位种族（`CHAT_TO_HOST 0x28 flag=0x13`）。
    pub fn client_request_race(&mut self, race_code: u8) {
        if let LanMode::Client(c) = &mut self.mode {
            if c.joined {
                let pkt = TcpW3gsPacket::Chat {
                    from_host: false,
                    to_pids: vec![1],
                    from_pid: c.my_pid,
                    flag: CHAT_FLAG_RACE_CHANGE,
                    extra: vec![race_code],
                }
                .encode();
                let _ = c.stream.write_all(&pkt);
            }
        }
    }

    /// 房主点「开始游戏」：向全部客机发 `COUNTDOWN_START (0x0A)` + `COUNTDOWN_END (0x0B)` 并撤下广告 `0x33`。
    pub fn host_start_game(&mut self) {
        if let LanMode::Hosting(h) = &mut self.mode {
            let start = TcpW3gsPacket::CountdownStart.encode();
            let end = TcpW3gsPacket::CountdownEnd.encode();
            h.send_to_all_peers(&start);
            h.send_to_all_peers(&end);
            h.broadcast_decreate();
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

    /// 非阻塞每帧轮询，返回本帧网络事件。
    pub fn poll(&mut self) -> Vec<LanNetEvent> {
        let mut events = Vec::new();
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
                            players_current,
                            host_port,
                            ..
                        } => {
                            let (game_flags, speed, map_path, host_name) =
                                parse_stat_string_encoded(&stat_encoded).unwrap_or((
                                    0,
                                    1,
                                    String::new(),
                                    String::new(),
                                ));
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
                                game_flags,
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
                h.poll(&mut events);
            }
            LanMode::Client(c) => {
                if !c.poll(&mut events) {
                    disconnect_client = true;
                }
            }
        }
        if disconnect_client {
            self.mode = LanMode::Idle;
        }
        events
    }
}

impl Drop for LanNetworkHost {
    fn drop(&mut self) {
        self.stop();
    }
}

impl HostSession {
    fn players_current(&self) -> u32 {
        self.slots
            .iter()
            .filter(|s| s.slot_status == 2 && s.is_computer == 0)
            .count()
            .max(1) as u32
    }

    fn slots_open(&self) -> u32 {
        self.slots.iter().filter(|s| s.slot_status == 0).count() as u32
    }

    fn build_game_info_packet(&self) -> Vec<u8> {
        let flags = (self.game_flags & !0x03) | u32::from(self.speed.min(2));
        let stat = build_stat_string_encoded(flags, 128, 128, 0, &self.map_path, &self.host_name);
        UdpW3gsPacket::GameInfo {
            product: PRODUCT_W3XP,
            version: VERSION_127,
            host_counter: self.host_counter,
            entry_key: self.entry_key,
            game_name: self.game_name.clone(),
            stat_encoded: stat,
            slots_total: self.slots.len().max(1) as u32,
            game_type: 1,
            players_current: self.players_current(),
            slots_open: self.slots_open(),
            uptime: self.started_at.elapsed().as_secs() as u32,
            host_port: self.listen_port,
        }
        .encode()
    }

    fn send_udp_broadcast(&self, pkt: &[u8]) {
        if let Some(udp) = &self.udp {
            let _ = udp.send_to(
                pkt,
                SocketAddrV4::new(Ipv4Addr::BROADCAST, self.udp_broadcast_port),
            );
            let _ = udp.send_to(
                pkt,
                SocketAddrV4::new(Ipv4Addr::LOCALHOST, self.udp_broadcast_port),
            );
        }
    }

    fn broadcast_create_and_info(&self) {
        let create = UdpW3gsPacket::CreateGame {
            product: PRODUCT_W3XP,
            version: VERSION_127,
            host_counter: self.host_counter,
        }
        .encode();
        self.send_udp_broadcast(&create);
        let info = self.build_game_info_packet();
        self.send_udp_broadcast(&info);
    }

    fn broadcast_refresh(&self) {
        let pkt = UdpW3gsPacket::RefreshGame {
            host_counter: self.host_counter,
            players_current: self.players_current(),
            slots_open: self.slots_open(),
        }
        .encode();
        self.send_udp_broadcast(&pkt);
    }

    fn broadcast_decreate(&self) {
        let pkt = UdpW3gsPacket::DecreateGame {
            host_counter: self.host_counter,
        }
        .encode();
        self.send_udp_broadcast(&pkt);
    }

    fn send_to_all_peers(&mut self, data: &[u8]) {
        for p in &mut self.peers {
            if p.player_id.is_some() {
                let _ = p.stream.write_all(data);
            }
        }
    }

    fn broadcast_slotinfo(&mut self) {
        let sd = encode_slot_data(&self.slots, self.random_seed, 3);
        let pkt = TcpW3gsPacket::SlotInfo { slot_data: sd }.encode();
        self.send_to_all_peers(&pkt);
    }

    fn poll(&mut self, events: &mut Vec<LanNetEvent>) {
        // 1. 回应 UDP 找房 `0x2F SEARCHGAME` + 每 5s 刷新广播 `0x32`
        if let Some(udp) = &self.udp {
            let mut buf = [0u8; 4096];
            let mut reply_targets = Vec::new();
            while let Ok((n, src)) = udp.recv_from(&mut buf) {
                if let Some(UdpW3gsPacket::SearchGame { .. }) = UdpW3gsPacket::decode(&buf[..n]) {
                    reply_targets.push(src);
                }
            }
            if !reply_targets.is_empty() {
                let info = self.build_game_info_packet();
                for dst in reply_targets {
                    let _ = udp.send_to(&info, dst);
                }
            }
        }
        let now = Instant::now();
        if now.duration_since(self.last_refresh) >= Duration::from_millis(W3GS_ADVERTISE_REFRESH_MS)
        {
            self.broadcast_refresh();
            let info = self.build_game_info_packet();
            self.send_udp_broadcast(&info);
            self.last_refresh = now;
        }
        // 2. 接受新 TCP 连接
        while let Ok((stream, _)) = self.listener.accept() {
            let _ = stream.set_nodelay(true);
            let _ = stream.set_nonblocking(true);
            self.peers.push(PeerConn {
                stream,
                rx_buf: Vec::new(),
                player_id: None,
                player_name: String::new(),
            });
        }
        // 3. 读取并处理所有客机数据包
        let mut dead = Vec::new();
        let mut packets = Vec::new();
        let mut tmp = [0u8; 2048];
        for (idx, p) in self.peers.iter_mut().enumerate() {
            loop {
                match p.stream.read(&mut tmp) {
                    Ok(0) => {
                        dead.push(idx);
                        break;
                    }
                    Ok(n) => p.rx_buf.extend_from_slice(&tmp[..n]),
                    Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                    Err(_) => {
                        dead.push(idx);
                        break;
                    }
                }
            }
            loop {
                match try_split_frame(&p.rx_buf) {
                    Ok(Some((op, payload, consumed))) => {
                        p.rx_buf.drain(..consumed);
                        if let Some(pkt) = TcpW3gsPacket::decode(op, &payload) {
                            packets.push((idx, pkt));
                        }
                    }
                    Ok(None) => break,
                    Err(_) => {
                        dead.push(idx);
                        break;
                    }
                }
            }
        }
        for (idx, pkt) in packets {
            if dead.contains(&idx) {
                continue;
            }
            match pkt {
                TcpW3gsPacket::ReqJoin { player_name, .. } => {
                    let open_idx = self.slots.iter().position(|s| s.slot_status == 0);
                    let Some(slot_i) = open_idx else {
                        let rej = TcpW3gsPacket::RejectJoin(REJECT_JOIN_FULL).encode();
                        let _ = self.peers[idx].stream.write_all(&rej);
                        dead.push(idx);
                        continue;
                    };
                    let pid = self.next_pid;
                    self.next_pid = self.next_pid.saturating_add(1);
                    let pname = if player_name.trim().is_empty() {
                        format!("Player{pid}")
                    } else {
                        player_name
                    };
                    self.slots[slot_i].player_id = pid;
                    self.slots[slot_i].download_percent = 100;
                    self.slots[slot_i].slot_status = 2;
                    self.slots[slot_i].is_computer = 0;
                    self.player_names.insert(pid, pname.clone());
                    self.peers[idx].player_id = Some(pid);
                    self.peers[idx].player_name = pname.clone();

                    // 发送 SLOTINFOJOIN + 全员 PLAYERINFO + MAPCHECK 给新客机
                    let sd = encode_slot_data(&self.slots, self.random_seed, 3);
                    let join_ack = TcpW3gsPacket::SlotInfoJoin {
                        slot_data: sd,
                        player_id: pid,
                        external_addr: encode_sockaddr_v4(Ipv4Addr::LOCALHOST, self.listen_port),
                    }
                    .encode();
                    let _ = self.peers[idx].stream.write_all(&join_ack);
                    for (&other_pid, other_name) in &self.player_names {
                        if other_pid != pid {
                            let pi = TcpW3gsPacket::PlayerInfo {
                                counter: self.host_counter,
                                player_id: other_pid,
                                player_name: other_name.clone(),
                            }
                            .encode();
                            let _ = self.peers[idx].stream.write_all(&pi);
                        }
                    }
                    let mc = TcpW3gsPacket::MapCheck {
                        map_path: self.map_path.clone(),
                        file_size: 0,
                        crc32: 0,
                        xoro: 0,
                        sha1: [0u8; 20],
                    }
                    .encode();
                    let _ = self.peers[idx].stream.write_all(&mc);

                    // 广播新玩家 PLAYERINFO 与最新 SLOTINFO 给其他在场客机
                    let new_pi = TcpW3gsPacket::PlayerInfo {
                        counter: self.host_counter,
                        player_id: pid,
                        player_name: pname,
                    }
                    .encode();
                    for (j, peer) in self.peers.iter_mut().enumerate() {
                        if j != idx && peer.player_id.is_some() {
                            let _ = peer.stream.write_all(&new_pi);
                        }
                    }
                    self.broadcast_slotinfo();
                    self.broadcast_refresh();
                    events.push(LanNetEvent::SlotsUpdated {
                        slots: self.slots.clone(),
                        player_names: self.player_names.clone(),
                    });
                }
                TcpW3gsPacket::Chat {
                    to_pids,
                    flag,
                    extra,
                    ..
                } => {
                    let Some(from_pid) = self.peers[idx].player_id else {
                        continue;
                    };
                    match flag {
                        CHAT_FLAG_LOBBY => {
                            let end = extra.iter().position(|&b| b == 0).unwrap_or(extra.len());
                            let text = String::from_utf8_lossy(&extra[..end]).into_owned();
                            let from_name = self
                                .player_names
                                .get(&from_pid)
                                .cloned()
                                .unwrap_or_else(|| format!("Player{from_pid}"));
                            // 改写为 0x0F 转发给在场客机
                            let fwd = TcpW3gsPacket::Chat {
                                from_host: true,
                                to_pids: if to_pids.is_empty() {
                                    vec![0xFF]
                                } else {
                                    to_pids
                                },
                                from_pid,
                                flag,
                                extra,
                            }
                            .encode();
                            for (j, peer) in self.peers.iter_mut().enumerate() {
                                if j != idx && peer.player_id.is_some() {
                                    let _ = peer.stream.write_all(&fwd);
                                }
                            }
                            events.push(LanNetEvent::ChatReceived {
                                from_pid,
                                from_name,
                                text,
                            });
                        }
                        CHAT_FLAG_RACE_CHANGE
                        | CHAT_FLAG_TEAM_CHANGE
                        | CHAT_FLAG_COLOR_CHANGE
                        | CHAT_FLAG_HANDICAP_CHANGE => {
                            if let (Some(&val), Some(slot)) = (
                                extra.first(),
                                self.slots.iter_mut().find(|s| s.player_id == from_pid),
                            ) {
                                match flag {
                                    CHAT_FLAG_RACE_CHANGE => slot.race = val,
                                    CHAT_FLAG_TEAM_CHANGE => slot.team = val,
                                    CHAT_FLAG_COLOR_CHANGE => slot.color = val,
                                    CHAT_FLAG_HANDICAP_CHANGE => slot.handicap = val,
                                    _ => {}
                                }
                                self.broadcast_slotinfo();
                                events.push(LanNetEvent::SlotsUpdated {
                                    slots: self.slots.clone(),
                                    player_names: self.player_names.clone(),
                                });
                            }
                        }
                        _ => {}
                    }
                }
                TcpW3gsPacket::LeaveGame(_) => {
                    dead.push(idx);
                }
                _ => {}
            }
        }
        // 4. 清理断线/离开的客机并释放槽位
        dead.sort_unstable();
        dead.dedup();
        let mut left_pids = Vec::new();
        for idx in dead.into_iter().rev() {
            let p = self.peers.remove(idx);
            if let Some(pid) = p.player_id {
                left_pids.push(pid);
            }
        }
        if !left_pids.is_empty() {
            for pid in left_pids {
                self.player_names.remove(&pid);
                if let Some(s) = self.slots.iter_mut().find(|s| s.player_id == pid) {
                    s.player_id = 0;
                    s.download_percent = 255;
                    s.slot_status = 0;
                    s.is_computer = 0;
                }
                let pkt = TcpW3gsPacket::PlayerLeft {
                    player_id: pid,
                    reason: 7,
                }
                .encode();
                self.send_to_all_peers(&pkt);
            }
            self.broadcast_slotinfo();
            self.broadcast_refresh();
            events.push(LanNetEvent::SlotsUpdated {
                slots: self.slots.clone(),
                player_names: self.player_names.clone(),
            });
        }
    }
}

impl ClientSession {
    /// 返回 `false` 表示连接已断开需清理。
    fn poll(&mut self, events: &mut Vec<LanNetEvent>) -> bool {
        let mut tmp = [0u8; 2048];
        let mut eof = false;
        loop {
            match self.stream.read(&mut tmp) {
                Ok(0) => {
                    eof = true;
                    break;
                }
                Ok(n) => self.rx_buf.extend_from_slice(&tmp[..n]),
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(_) => {
                    eof = true;
                    break;
                }
            }
        }
        loop {
            match try_split_frame(&self.rx_buf) {
                Ok(Some((op, payload, consumed))) => {
                    self.rx_buf.drain(..consumed);
                    let Some(pkt) = TcpW3gsPacket::decode(op, &payload) else {
                        continue;
                    };
                    match pkt {
                        TcpW3gsPacket::PingFromHost(v) => {
                            let pong = TcpW3gsPacket::PongToHost(v).encode();
                            let _ = self.stream.write_all(&pong);
                        }
                        TcpW3gsPacket::RejectJoin(reason) => {
                            let key = if reason == REJECT_JOIN_FULL {
                                "ERROR_ID_GAMEFULL"
                            } else {
                                "NETERROR_COULDNOTCONNECT"
                            };
                            events.push(LanNetEvent::JoinRejected { error_key: key });
                            return false;
                        }
                        TcpW3gsPacket::SlotInfoJoin {
                            slot_data,
                            player_id,
                            ..
                        } => {
                            if let Some((slots, _, _)) = decode_slot_data(&slot_data) {
                                self.slots = slots;
                            }
                            self.my_pid = player_id;
                            self.joined = true;
                            events.push(LanNetEvent::JoinedLobby {
                                my_pid: player_id,
                                slots: self.slots.clone(),
                                player_names: self.player_names.clone(),
                                game_name: self.game_name.clone(),
                                map_path: self.map_path.clone(),
                                speed: self.speed,
                            });
                        }
                        TcpW3gsPacket::PlayerInfo {
                            player_id,
                            player_name,
                            ..
                        } => {
                            self.player_names.insert(player_id, player_name);
                            if self.joined {
                                events.push(LanNetEvent::SlotsUpdated {
                                    slots: self.slots.clone(),
                                    player_names: self.player_names.clone(),
                                });
                            }
                        }
                        TcpW3gsPacket::PlayerLeft { player_id, .. } => {
                            self.player_names.remove(&player_id);
                            if player_id == 1 {
                                events.push(LanNetEvent::HostDisconnected);
                                return false;
                            }
                            if self.joined {
                                events.push(LanNetEvent::SlotsUpdated {
                                    slots: self.slots.clone(),
                                    player_names: self.player_names.clone(),
                                });
                            }
                        }
                        TcpW3gsPacket::SlotInfo { slot_data } => {
                            if let Some((slots, _, _)) = decode_slot_data(&slot_data) {
                                self.slots = slots;
                                if self.joined {
                                    events.push(LanNetEvent::SlotsUpdated {
                                        slots: self.slots.clone(),
                                        player_names: self.player_names.clone(),
                                    });
                                }
                            }
                        }
                        TcpW3gsPacket::MapCheck { file_size, .. } => {
                            let ms = TcpW3gsPacket::MapSize {
                                size_flag: 1,
                                map_size: file_size,
                            }
                            .encode();
                            let _ = self.stream.write_all(&ms);
                        }
                        TcpW3gsPacket::Chat { from_pid, .. } => {
                            if let Some(text) = pkt.lobby_chat_text() {
                                let from_name = self
                                    .player_names
                                    .get(&from_pid)
                                    .cloned()
                                    .unwrap_or_else(|| format!("Player{from_pid}"));
                                events.push(LanNetEvent::ChatReceived {
                                    from_pid,
                                    from_name,
                                    text,
                                });
                            }
                        }
                        TcpW3gsPacket::CountdownEnd => {
                            events.push(LanNetEvent::GameStarting);
                        }
                        _ => {}
                    }
                }
                Ok(None) => break,
                Err(_) => {
                    eof = true;
                    break;
                }
            }
        }
        if eof {
            if self.joined {
                events.push(LanNetEvent::HostDisconnected);
            } else {
                events.push(LanNetEvent::JoinRejected {
                    error_key: "NETERROR_COULDNOTCONNECT",
                });
            }
            return false;
        }
        true
    }
}

fn bind_udp_nonblocking(port: u16) -> std::io::Result<UdpSocket> {
    let s = UdpSocket::bind(SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, port))?;
    let _ = s.set_broadcast(true);
    s.set_nonblocking(true)?;
    Ok(s)
}

fn send_search_broadcast(udp: &UdpSocket, port: u16) {
    let pkt = UdpW3gsPacket::SearchGame {
        product: PRODUCT_W3XP,
        version: VERSION_127,
        host_counter: 0,
    }
    .encode();
    let _ = udp.send_to(&pkt, SocketAddrV4::new(Ipv4Addr::BROADCAST, port));
    let _ = udp.send_to(&pkt, SocketAddrV4::new(Ipv4Addr::LOCALHOST, port));
}

fn send_search_to(udp: &UdpSocket, dst: SocketAddr) {
    let pkt = UdpW3gsPacket::SearchGame {
        product: PRODUCT_W3XP,
        version: VERSION_127,
        host_counter: 0,
    }
    .encode();
    let _ = udp.send_to(&pkt, dst);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glue::w3gs::W3GS_DEFAULT_PORT;

    fn sample_slots(n: usize) -> Vec<SlotRecord9B> {
        (0..n)
            .map(|i| SlotRecord9B {
                player_id: if i == 0 { 1 } else { 0 },
                download_percent: if i == 0 { 100 } else { 255 },
                slot_status: if i == 0 { 2 } else { 0 },
                is_computer: 0,
                team: (i % 2) as u8,
                color: i as u8,
                race: 0x20,
                ai_difficulty: 1,
                handicap: 100,
            })
            .collect()
    }

    /// 回环端口取空闲偶对（房主/发现），避免并发测试端口冲突。
    fn free_udp_ports() -> (u16, u16) {
        for _ in 0..64 {
            let pa = bind_udp_nonblocking(0)
                .ok()
                .and_then(|s| s.local_addr().ok())
                .map(|a| a.port());
            let pb = bind_udp_nonblocking(0)
                .ok()
                .and_then(|s| s.local_addr().ok())
                .map(|a| a.port());
            if let (Some(pa), Some(pb)) = (pa, pb) {
                if pa != pb {
                    return (pa, pb);
                }
            }
        }
        panic!("no free port pair");
    }

    #[test]
    fn host_advertise_and_client_discover_join_chat_over_loopback() {
        let (host_udp_port, discovery_port) = free_udp_ports();

        // 房主实例：监听 + 广播广告。
        let mut host = LanNetworkHost::new_with_port(discovery_port);
        let tcp_port = host
            .start_host(
                W3GS_DEFAULT_PORT,
                "Thrall's Game".to_string(),
                "Thrall".to_string(),
                "Maps\\(2)BootyBay.w3m".to_string(),
                2,
                0x648,
                sample_slots(4),
            )
            .expect("host bind");
        assert!(host.is_hosting());
        let _ = host_udp_port; // 回环探测口仅供双口分离；实绑端口以 hosting_udp_port 在场为准
        assert!(host.hosting_udp_port().is_some());

        // 客机实例：发现（UDP 广播/单播回环）→ 收到 GAMEINFO。
        let mut client = LanNetworkHost::new_with_port(discovery_port);
        assert!(client.start_discovery());
        let mut games = Vec::new();
        for _ in 0..400 {
            host.poll();
            for ev in client.poll() {
                if let LanNetEvent::GamesUpdated(g) = ev {
                    games = g;
                }
            }
            if !games.is_empty() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(games.len(), 1, "回环应发现 1 个房");
        let g = &games[0];
        assert_eq!(g.game_name, "Thrall's Game");
        assert_eq!(g.host_name, "Thrall");
        assert_eq!(g.map_path, "Maps\\(2)BootyBay.w3m");
        assert_eq!(g.speed, 2);
        assert_eq!(g.slots_total, 4);
        assert_eq!(g.players_current, 1);
        assert_eq!(g.host_port, tcp_port);

        // 客机点加入：TCP 连接 + REQJOIN → 收 SLOTINFOJOIN。
        client.start_join(g, "Jaina").expect("client connect");
        let mut joined = None;
        for _ in 0..300 {
            host.poll();
            for ev in client.poll() {
                if let LanNetEvent::JoinedLobby { my_pid, slots, .. } = ev {
                    joined = Some((my_pid, slots));
                }
            }
            if joined.is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let (my_pid, slots) = joined.expect("client should join lobby");
        assert_eq!(my_pid, 2);
        assert_eq!(slots.len(), 4);
        let jaina_slot = slots.iter().find(|s| s.player_id == 2).expect("Jaina slot");
        assert_eq!(jaina_slot.slot_status, 2);
        assert_eq!(jaina_slot.player_id, 2);
        assert_eq!(jaina_slot.download_percent, 100);

        // 大厅聊天：客机 → 房主 → 全员转发；房主本地收到。
        client.send_lobby_chat("gl hf");
        let mut got_chat = None;
        for _ in 0..300 {
            for ev in host.poll() {
                if let LanNetEvent::ChatReceived { text, .. } = ev {
                    got_chat = Some(text);
                }
            }
            client.poll();
            if got_chat.is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(got_chat.as_deref(), Some("gl hf"));

        // 客机请求换种族 → 房主槽位带同步回来。
        client.client_request_race(1); // Human
        let mut race_synced = false;
        for _ in 0..300 {
            host.poll();
            for ev in client.poll() {
                if let LanNetEvent::SlotsUpdated { slots, .. } = ev {
                    if slots.iter().any(|s| s.player_id == 2 && s.race == 1) {
                        race_synced = true;
                    }
                }
            }
            if race_synced {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(race_synced, "种族请求应经房主广播同步");

        // 房主开始游戏 → 客机收到 GameStarting；广告撤下。
        host.host_start_game();
        let mut started = false;
        for _ in 0..300 {
            host.poll();
            for ev in client.poll() {
                if matches!(ev, LanNetEvent::GameStarting) {
                    started = true;
                }
            }
            if started {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(started, "开始游戏应广播到客机");

        // 清理：房主 stop 发 PLAYERLEFT；客机应收到 HostDisconnected。
        host.stop();
        let mut disconnected = false;
        for _ in 0..300 {
            for ev in client.poll() {
                if matches!(ev, LanNetEvent::HostDisconnected) {
                    disconnected = true;
                }
            }
            if disconnected {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(disconnected, "房主退出应通知客机");
        assert!(!host.is_hosting());
        assert!(!client.is_client());
    }

    #[test]
    fn host_decreate_removes_game_from_discovery() {
        let (_host_udp_port, discovery_port) = free_udp_ports();
        // 客户端先占发现端口（真实双开局形态：任一实例先绑发现口，后到房主 UDP 顺延；
        // 房主广播目标端口恒为 discovery_port，客户端即可收到全部广告）。
        let mut client = LanNetworkHost::new_with_port(discovery_port);
        assert!(client.start_discovery());
        let mut host = LanNetworkHost::new_with_port(discovery_port);
        host.start_host(
            W3GS_DEFAULT_PORT,
            "Temp".to_string(),
            "Host".to_string(),
            "Maps\\x.w3m".to_string(),
            1,
            0,
            sample_slots(2),
        )
        .expect("host bind");
        assert!(host.hosting_udp_port().is_some());

        let mut count = 0usize;
        for _ in 0..400 {
            host.poll();
            for ev in client.poll() {
                if let LanNetEvent::GamesUpdated(g) = ev {
                    count = g.len();
                }
            }
            if count > 0 {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(count, 1);

        // 房主取消建房 → 客机 0x33 后房间消失。
        host.stop();
        for _ in 0..400 {
            for ev in client.poll() {
                if let LanNetEvent::GamesUpdated(g) = ev {
                    count = g.len();
                }
            }
            if count == 0 {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(count, 0, "取消建房后客户端列表应清空");
    }
}
