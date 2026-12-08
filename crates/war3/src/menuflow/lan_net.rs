//! 局域网真 UDP 6112 发现与 TCP 建房/加入/大厅多玩家同步宿主（E-0325 增补一 C7）。
//!
//! 仅使用标准库 `std::net` 非阻塞套接字，零额外依赖：
//! - 跨机：标准 W3GS UDP `255.255.255.255:6112` 广播与 TCP 端口直连；
//! - 同机双开：若 `6112` 已被另一实例占用，Discovery 自动回退临时 UDP 口发 `0x2F` 给 `127.0.0.1:6112`
//!   并接收单播 `0x30 GAMEINFO`，Host 按 `NetProviderLTCP::vt[15]` 顺延尝试 `port..=port+8`。

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::io::{ErrorKind, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, TcpListener, TcpStream, UdpSocket};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::glue::teamsetup::SlotRecord9B;
use crate::glue::w3gs::{
    batch_wait_ms, build_stat_string_encoded, crc32_ieee, decode_slot_data, encode_action_body,
    encode_slot_data, encode_sockaddr_v4, keepalive_interval_ms, lag_accumulate, map_chunk_len,
    parse_stat_string_encoded, split_turn_records, try_split_frame, turn_gap_ms, AckEntry,
    TcpW3gsPacket, TurnActionRecord, UdpW3gsPacket, ACK_MAX_GROUPS, ACTION_MAX_DATA,
    CHAT_FLAG_COLOR_CHANGE, CHAT_FLAG_HANDICAP_CHANGE, CHAT_FLAG_LOBBY, CHAT_FLAG_RACE_CHANGE,
    CHAT_FLAG_TEAM_CHANGE, LAG_HARD_TIMEOUT_MS, MAP_CHUNK_MAX, MAP_FIRST_WAVE_CHUNKS, PRODUCT_W3XP,
    REJECT_JOIN_FULL, TURN_JOURNAL_SLOTS, VERSION_127, W3GS_ADVERTISE_REFRESH_MS,
    W3GS_DEFAULT_PORT,
};

const SEARCH_INTERVAL: Duration = Duration::from_millis(1500);
const GAME_EXPIRE: Duration = Duration::from_secs(12);
const HOST_PORT_PROBE_SPAN: u16 = 8;
/// 回合下发节拍（E-0231 事实E：`FUN_6f30ff00` 时钟泵 25ms/turn）。
const TURN_TICK_INTERVAL_MS: u64 = 25;

/// 对局内事件（E-0325 增补二 C9–C12 消费面；独立于 [`LanNetEvent`]，
/// 供总装窗接 `netcmd` 命令泵与对局世界，不改 `menuflow/runtime.rs`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LanIngameEvent {
    /// 缺图分片下载完成并落盘 `Maps\Download\`（C9）。
    MapDownloadComplete { path: String },
    /// 全员装载就绪（Host `Router` 进 state 6 / Client 进 state 7，C12）。
    InGameReady { my_pid: u8 },
    /// Client 收到回合帧解出的命令泵记录（C12 边界：`{sender,tick,cmd_stream}`）。
    TurnReceived {
        turn: u16,
        records: Vec<TurnActionRecord>,
    },
    /// Host 回合 ACK 到齐归并（C10；合并帧发送体未决①，仅到齐事件）。
    TurnMerged {
        turn: u64,
        records: Vec<TurnActionRecord>,
    },
    /// 被踢收 `0x1B`（C11）。
    Kicked { reason: Option<u32> },
    /// Client 收 `0x1C` reason 槽（C11）。
    LeaveReason(u32),
    /// lag 硬超时 60000ms（C11）。
    LagTimeout,
}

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
    /// statString `adv_flags`（`stat+0x34`，与速度分立；E-0331 增补 Q10a 勘正后语义）。
    pub adv_flags: u32,
    /// 外层 GAMEINFO `game_type`（`stat+0xa0 game_type_flags` 的唯一来源，bit `0x200`=存档局；
    /// E-0331 增补 Q10b）。
    pub game_type: u32,
    /// statString 解码是否成功（Q8：解码失败 ⇒ case 4 早退保持四件清空）。
    pub stat_decoded: bool,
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
    last_rx: Instant,
}

/// Host（Router 角色）对局内态（E-0325 增补二 C9–C12）。
struct HostIngame {
    /// `[router+0xe4]`：0 大厅 / 3 倒计时完成 / 6 对局回合。
    router_state: u8,
    /// 已装载玩家 pid（记录旗 bit0）。
    loaded: BTreeSet<u8>,
    /// 待下发回合数据（泵批次 `[slot u8][len u16][body]` 串接）。
    pending: Vec<u8>,
    pending_records: Vec<TurnActionRecord>,
    turn_no: u64,
    last_turn_at: Option<Instant>,
    /// `[router+0x1ac]` 上次空回合时刻（ms，仅 `0x0C` 支写）。
    last_gap_ms: u64,
    /// `[0x6fbf1558]` 延迟全局（本窗缺省取 E2 向量 3ms）。
    latency_ms: u32,
    inflight: Option<SentTurn>,
    inflight_since_ms: Option<u64>,
    lag_timeout_fired: bool,
    /// 每客机 ACK 进度（`[client+0x60]/[client+0x88]` 产品面）。
    ack: BTreeMap<u8, PeerAck>,
    /// 地图传输槽记录（`[rec+0x240]` 状态 / `[rec+0x23c]` offset）。
    transfers: BTreeMap<u8, PeerTransfer>,
    /// 房主直供分片（自己是供者时）。
    upload: Option<HostUpload>,
    /// 本地地图文件（供片源；`None`=无图可传）。
    map_bytes: Option<Vec<u8>>,
    /// Router ping 计数（`[router+0x84]++` 产品面）。
    ping_counter: u8,
}

struct SentTurn {
    turn: u64,
    records: Vec<TurnActionRecord>,
}

struct PeerAck {
    acked_upto: u64,
    last_progress_ms: u64,
    lag_ms: u32,
}

struct PeerTransfer {
    state: u8,
    offset: u32,
    total: u32,
}

struct HostUpload {
    target: u8,
    file_idx: u32,
    total: u32,
    sent: u32,
    acked_end: u32,
}

/// Client（`CNetClient` 角色）对局内态。
struct ClientIngame {
    /// `[game+0x130]`：0 初始 / 5 倒计时开始 / 6 倒计时结束 / 7 全员就绪。
    state: u8,
    local_map: bool,
    local_map_bytes: Option<Vec<u8>>,
    download_dir: Option<PathBuf>,
    map_record: Option<MapDownload>,
    upload: Option<ClientUpload>,
    loaded_slots: BTreeSet<u8>,
    sent_loaded: bool,
    turn: ClientTurn,
    pending_actions: Vec<Vec<u8>>,
    last_action_send: Option<Instant>,
    last_ping: Option<Instant>,
}

struct MapDownload {
    file_idx: u32,
    map_path: String,
    total: u32,
    crc32: u32,
    state: u8,
    donor: u8,
    received: Vec<u8>,
}

struct ClientUpload {
    file_idx: u32,
    target: u8,
    total: u32,
    sent: u32,
    acked_end: u32,
}

struct ClientTurn {
    counter: u64,
    empty_count: u64,
    settle: u64,
    journal: VecDeque<JournalEntry>,
    ema_latency_ms: u64,
}

struct JournalEntry {
    tick: u16,
    len: u16,
    head: Vec<u8>,
    at: Instant,
}

impl ClientTurn {
    fn new() -> Self {
        Self {
            counter: 0,
            empty_count: 0,
            settle: 0,
            journal: VecDeque::new(),
            ema_latency_ms: 0,
        }
    }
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
    adv_flags: u32,
    slots: Vec<SlotRecord9B>,
    player_names: BTreeMap<u8, String>,
    next_pid: u8,
    peers: Vec<PeerConn>,
    started_at: Instant,
    last_refresh: Instant,
    random_seed: u32,
    ingame: HostIngame,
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
    ingame: ClientIngame,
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
    ingame_events: Vec<LanIngameEvent>,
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
        // E-0331 增补 Q10：speed 与 adv_flags 是 statString 明文的两个分立字段，无位折叠。
        // 地图尺寸/CRC 暂为占位（真值供给面沿 `0x3D MAPCHECK` 的 `map_bytes` 通道；任务记录未决⑦）。
        let stat = build_stat_string_encoded(
            self.speed,
            self.adv_flags,
            128,
            128,
            0,
            &self.map_path,
            &self.host_name,
        );
        UdpW3gsPacket::GameInfo {
            product: PRODUCT_W3XP,
            version: VERSION_127,
            host_counter: self.host_counter,
            entry_key: self.entry_key,
            game_name: self.game_name.clone(),
            stat_encoded: stat,
            slots_total: self.slots.len().max(1) as u32,
            // game_type 值域未证（任务记录未决⑥）：创常图暂取 1；存档局 bit 0x200 的完整构成待证。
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

    /// 在场玩家 pid（占用槽且非电脑）。
    fn players(&self) -> Vec<u8> {
        self.slots
            .iter()
            .filter(|s| s.slot_status == 2 && s.is_computer == 0 && s.player_id != 0)
            .map(|s| s.player_id)
            .collect()
    }

    fn send_to_pid(&mut self, pid: u8, data: &[u8]) {
        for p in &mut self.peers {
            if p.player_id == Some(pid) {
                let _ = p.stream.write_all(data);
            }
        }
    }

    fn forward_to_pid(&mut self, pid: u8, data: &[u8]) {
        if pid != 1 {
            self.send_to_pid(pid, data);
        }
    }

    /// 释放玩家槽位与对局内簿记（踢人/掉线共用）。
    fn release_player(&mut self, pid: u8) {
        self.player_names.remove(&pid);
        if let Some(s) = self.slots.iter_mut().find(|s| s.player_id == pid) {
            s.player_id = 0;
            s.download_percent = 255;
            s.slot_status = 0;
            s.is_computer = 0;
        }
        self.ingame.ack.remove(&pid);
        self.ingame.transfers.remove(&pid);
        self.ingame.loaded.remove(&pid);
    }

    /// `0x42` 到达：更新传输槽记录并尝试调度（C9）。
    fn on_map_state(&mut self, pid: u8, state: u8, offset: u32) {
        let total = self
            .ingame
            .map_bytes
            .as_ref()
            .map(|b| b.len() as u32)
            .unwrap_or(0);
        let entry = self.ingame.transfers.entry(pid).or_insert(PeerTransfer {
            state: 0,
            offset: 0,
            total,
        });
        entry.total = total;
        entry.state = state;
        entry.offset = offset;
        if self.ingame.router_state >= 3 {
            self.try_schedule_map();
        }
    }

    /// 下载调度器（事实⑧ `0x6f86efb0` 产品面）：需求方 `state==1 ∧ offset<total`，
    /// 供者优先房主本地文件，否则 `state==1 ∧ offset==total` 的客机。
    fn try_schedule_map(&mut self) {
        if self.ingame.upload.is_some() {
            return;
        }
        let host_total = self.ingame.map_bytes.as_ref().map(|b| b.len() as u32);
        let requester = self
            .ingame
            .transfers
            .iter()
            .find(|(_, t)| t.state == 1 && t.total > 0 && t.offset < t.total)
            .map(|(&pid, _)| pid);
        let Some(requester) = requester else { return };
        if let Some(total) = host_total.filter(|t| *t > 0) {
            // 房主直供：0x3F 给请求者 + 首波分片
            let pkt = TcpW3gsPacket::DownloadStart {
                file_idx: 1,
                slot: 1,
            }
            .encode();
            self.send_to_pid(requester, &pkt);
            if let Some(t) = self.ingame.transfers.get_mut(&requester) {
                t.state = 4;
            }
            self.ingame.upload = Some(HostUpload {
                target: requester,
                file_idx: 1,
                total,
                sent: 0,
                acked_end: 0,
            });
            self.host_pump_upload();
            return;
        }
        // 客机间：挑一个持图客机作供者
        let donor = self
            .ingame
            .transfers
            .iter()
            .find(|(&pid, t)| {
                pid != requester && t.state == 1 && t.total > 0 && t.offset >= t.total
            })
            .map(|(&pid, _)| pid);
        let Some(donor) = donor else { return };
        let up = TcpW3gsPacket::UploadStart {
            file_idx: 1,
            slot: requester,
            offset: 0,
        }
        .encode();
        self.send_to_pid(donor, &up);
        let down = TcpW3gsPacket::DownloadStart {
            file_idx: 1,
            slot: donor,
        }
        .encode();
        self.send_to_pid(requester, &down);
        if let Some(t) = self.ingame.transfers.get_mut(&donor) {
            t.state = 2;
        }
        if let Some(t) = self.ingame.transfers.get_mut(&requester) {
            t.state = 4;
        }
    }

    /// 房主直供分片泵：在途窗口 = 首波 8 片（事实⑧）。
    fn host_pump_upload(&mut self) {
        let Some(mut up) = self.ingame.upload.take() else {
            return;
        };
        if let Some(bytes) = self.ingame.map_bytes.as_ref() {
            let window = u32::from(MAP_FIRST_WAVE_CHUNKS) * MAP_CHUNK_MAX as u32;
            let mut out = Vec::new();
            while up.sent < up.total && up.sent < up.acked_end.saturating_add(window) {
                let len = map_chunk_len(up.total - up.sent) as usize;
                let start = up.sent as usize;
                let chunk = &bytes[start..start + len];
                out.push(
                    TcpW3gsPacket::MapPart {
                        src: 1,
                        dst: up.target,
                        file_idx: up.file_idx,
                        crc32: crc32_ieee(chunk),
                        data: chunk.to_vec(),
                    }
                    .encode(),
                );
                up.sent += len as u32;
            }
            for pkt in out {
                self.send_to_pid(up.target, &pkt);
            }
        }
        self.ingame.upload = Some(up);
    }

    /// `0x44` 回执（dst==1）：推进在途窗口；全档发完且收齐 → 槽记录 offset=total。
    fn on_host_upload_ack(&mut self, src: u8, offset: u32) {
        if let Some(up) = self.ingame.upload.as_mut() {
            if up.target == src {
                up.acked_end = up.acked_end.max(offset);
            }
        }
        self.host_pump_upload();
        let done = self
            .ingame
            .upload
            .as_ref()
            .map(|u| u.sent >= u.total && u.acked_end >= u.total)
            .unwrap_or(false);
        if done {
            if let Some(up) = self.ingame.upload.take() {
                if let Some(t) = self.ingame.transfers.get_mut(&up.target) {
                    t.offset = t.total;
                    t.state = 5;
                }
            }
        }
    }

    /// `0x23` 到达（门 `router_state==3` + 玩家记录 bit0 未置，事实⑦）。
    fn on_client_loaded(&mut self, pid: u8, ingame: &mut Vec<LanIngameEvent>) {
        if self.ingame.router_state != 3 {
            return;
        }
        if !self.ingame.loaded.insert(pid) {
            return;
        }
        let pkt = TcpW3gsPacket::PlayerLoaded { slot: pid }.encode();
        self.send_to_all_peers(&pkt);
        self.check_all_loaded(ingame);
    }

    /// 全员装载检查（事实⑦ `0x6f86dc10`）：全齐 → `Router_EnterPlaying` state=6。
    fn check_all_loaded(&mut self, ingame: &mut Vec<LanIngameEvent>) {
        let players = self.players();
        if players.is_empty() {
            return;
        }
        if players.iter().all(|p| self.ingame.loaded.contains(p)) {
            self.ingame.router_state = 6;
            self.ingame.last_turn_at = None;
            self.ingame.last_gap_ms = 0;
            self.ingame.inflight = None;
            self.ingame.inflight_since_ms = None;
            self.ingame.lag_timeout_fired = false;
            ingame.push(LanIngameEvent::InGameReady { my_pid: 1 });
        }
    }

    /// `0x27` ACK（事实⑨）：lag 累计 cap + 到齐归并。
    fn on_client_ack(&mut self, pid: u8, entries: &[AckEntry], ingame: &mut Vec<LanIngameEvent>) {
        let now_ms = self.started_at.elapsed().as_millis() as u64;
        let a = self.ingame.ack.entry(pid).or_insert(PeerAck {
            acked_upto: 0,
            last_progress_ms: now_ms,
            lag_ms: 0,
        });
        let delta = now_ms.saturating_sub(a.last_progress_ms) as u32;
        a.lag_ms = lag_accumulate(a.lag_ms, delta);
        a.last_progress_ms = now_ms;
        for e in entries.iter().take(ACK_MAX_GROUPS) {
            a.acked_upto = a.acked_upto.max(u64::from(e.tick));
        }
        self.try_merge_turn(ingame);
    }

    fn try_merge_turn(&mut self, ingame: &mut Vec<LanIngameEvent>) {
        let Some(inf_turn) = self.ingame.inflight.as_ref().map(|i| i.turn) else {
            return;
        };
        let players = self.players();
        if players.is_empty() {
            return;
        }
        // 房主自身（pid 1）无 ACK 面：只等客机到齐
        let ready = players.iter().filter(|p| **p != 1).all(|p| {
            self.ingame
                .ack
                .get(p)
                .map(|a| a.acked_upto >= inf_turn)
                .unwrap_or(false)
        });
        if !ready {
            return;
        }
        if let Some(inf) = self.ingame.inflight.take() {
            self.ingame.inflight_since_ms = None;
            if !inf.records.is_empty() {
                ingame.push(LanIngameEvent::TurnMerged {
                    turn: inf.turn,
                    records: inf.records,
                });
            }
        }
    }

    /// 回合下发节拍（事实⑨ `0x6f874a10` 产品面）：单在途 + 全 ACK 归并；
    /// pending → `0x48`（gap=0）；空 → `0x0C`（gap 算式）；lag 硬超时事件。
    fn host_turn_tick(&mut self, now: Instant, ingame: &mut Vec<LanIngameEvent>) {
        if self.ingame.router_state != 6 {
            return;
        }
        if self.peers.iter().all(|p| p.player_id.is_none()) {
            return;
        }
        let now_ms = now.duration_since(self.started_at).as_millis() as u64;
        if let Some(since) = self.ingame.inflight_since_ms {
            if now_ms.saturating_sub(since) >= LAG_HARD_TIMEOUT_MS && !self.ingame.lag_timeout_fired
            {
                self.ingame.lag_timeout_fired = true;
                ingame.push(LanIngameEvent::LagTimeout);
            }
        }
        self.try_merge_turn(ingame);
        if self.ingame.inflight.is_some() {
            return;
        }
        let due = match self.ingame.last_turn_at {
            None => true,
            Some(t) => now.duration_since(t).as_millis() as u64 >= TURN_TICK_INTERVAL_MS,
        };
        if !due {
            return;
        }
        let is_pending = !self.ingame.pending.is_empty();
        let (data, records) = if is_pending {
            (
                std::mem::take(&mut self.ingame.pending),
                std::mem::take(&mut self.ingame.pending_records),
            )
        } else {
            (Vec::new(), Vec::new())
        };
        let gap = if is_pending {
            0
        } else {
            turn_gap_ms(now_ms, self.ingame.last_gap_ms, self.ingame.latency_ms)
        };
        let pkt = if is_pending {
            TcpW3gsPacket::TurnPending { gap, data }
        } else {
            TcpW3gsPacket::TurnEmpty { gap }
        }
        .encode();
        self.ingame.turn_no += 1;
        if !is_pending {
            self.ingame.last_gap_ms = now_ms;
        }
        self.ingame.inflight = Some(SentTurn {
            turn: self.ingame.turn_no,
            records,
        });
        self.ingame.inflight_since_ms = Some(now_ms);
        self.ingame.last_turn_at = Some(now);
        self.send_to_all_peers(&pkt);
    }

    /// 保活看门（事实⑩ `0x6f875f30` 间隔表）：超时客机剔除。
    fn host_watchdog(&mut self, now: Instant) {
        let interval = u64::from(keepalive_interval_ms(self.ingame.router_state));
        let mut dead = Vec::new();
        for (i, p) in self.peers.iter().enumerate() {
            if p.player_id.is_some() && now.duration_since(p.last_rx).as_millis() as u64 > interval
            {
                dead.push(i);
            }
        }
        for i in dead.into_iter().rev() {
            let p = self.peers.remove(i);
            if let Some(pid) = p.player_id {
                self.release_player(pid);
            }
        }
    }

    fn poll(&mut self, events: &mut Vec<LanNetEvent>, ingame: &mut Vec<LanIngameEvent>) {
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
                last_rx: Instant::now(),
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
                    Ok(n) => {
                        p.rx_buf.extend_from_slice(&tmp[..n]);
                        p.last_rx = Instant::now();
                    }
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
                    let (map_size, map_crc) = match &self.ingame.map_bytes {
                        Some(b) => (b.len() as u32, crc32_ieee(b)),
                        None => (0, 0),
                    };
                    let mc = TcpW3gsPacket::MapCheck {
                        map_path: self.map_path.clone(),
                        file_size: map_size,
                        crc32: map_crc,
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
                TcpW3gsPacket::LeaveGame(reason) => {
                    // C11：`0x21` → 记录 reason，发 `0x1B` 给该客机 + `0x06` relay 给其余人
                    if let Some(pid) = self.peers[idx].player_id {
                        let kick = TcpW3gsPacket::Kick.encode();
                        let _ = self.peers[idx].stream.write_all(&kick);
                        if let Some(name) = self.player_names.get(&pid).cloned() {
                            let pi = TcpW3gsPacket::PlayerInfo {
                                counter: self.host_counter,
                                player_id: pid,
                                player_name: name,
                            }
                            .encode();
                            for (j, p) in self.peers.iter_mut().enumerate() {
                                if j != idx && p.player_id.is_some() {
                                    let _ = p.stream.write_all(&pi);
                                }
                            }
                        }
                        self.ingame.ack.remove(&pid);
                        self.ingame.transfers.remove(&pid);
                        self.ingame.loaded.remove(&pid);
                    }
                    let _ = reason;
                    dead.push(idx);
                }
                // ── C9 地图分片传输 ──
                TcpW3gsPacket::MapSize {
                    size_flag,
                    map_size,
                } => {
                    if let Some(pid) = self.peers[idx].player_id {
                        self.on_map_state(pid, size_flag, map_size);
                    }
                }
                TcpW3gsPacket::MapPart {
                    src,
                    dst,
                    file_idx,
                    crc32,
                    data,
                } => {
                    let fwd = TcpW3gsPacket::MapPart {
                        src,
                        dst,
                        file_idx,
                        crc32,
                        data,
                    }
                    .encode();
                    self.forward_to_pid(dst, &fwd);
                }
                TcpW3gsPacket::MapPartAck {
                    src,
                    dst,
                    file_idx,
                    offset,
                } => {
                    if dst == 1 {
                        self.on_host_upload_ack(src, offset);
                    } else {
                        let fwd = TcpW3gsPacket::MapPartAck {
                            src,
                            dst,
                            file_idx,
                            offset,
                        }
                        .encode();
                        self.forward_to_pid(dst, &fwd);
                    }
                }
                TcpW3gsPacket::MapPartNotOk { src, dst, file_idx } => {
                    if dst == 1 {
                        // 房主供片被否：弃上传、记录回可调度态，等需求方重报
                        if let Some(up) = self.ingame.upload.take() {
                            if let Some(t) = self.ingame.transfers.get_mut(&up.target) {
                                t.offset = 0;
                                t.state = 1;
                            }
                        }
                    } else {
                        let fwd = TcpW3gsPacket::MapPartNotOk { src, dst, file_idx }.encode();
                        self.forward_to_pid(dst, &fwd);
                    }
                }
                // ── C12 就绪链 ──
                TcpW3gsPacket::GameLoadedSelf => {
                    if let Some(pid) = self.peers[idx].player_id {
                        self.on_client_loaded(pid, ingame);
                    }
                }
                // ── C10 锁步 ──
                TcpW3gsPacket::Action { body } => {
                    if let Some(pid) = self.peers[idx].player_id {
                        if body.len() <= ACTION_MAX_DATA {
                            self.ingame.pending.push(pid);
                            self.ingame
                                .pending
                                .extend_from_slice(&(body.len() as u16).to_le_bytes());
                            self.ingame.pending.extend_from_slice(&body);
                            if let Some((_dsts, _src, tick, payload)) =
                                crate::glue::w3gs::decode_action_body(&body)
                            {
                                self.ingame.pending_records.push(TurnActionRecord {
                                    sender: pid,
                                    tick,
                                    cmd_stream: payload.to_vec(),
                                });
                            }
                        }
                    }
                }
                TcpW3gsPacket::Ack { entries } => {
                    if let Some(pid) = self.peers[idx].player_id {
                        self.on_client_ack(pid, &entries, ingame);
                    }
                }
                // ── C11 保活 ping 对 ──
                TcpW3gsPacket::PingToRouter => {
                    if let Some(pid) = self.peers[idx].player_id {
                        let _ = pid;
                        let counter = self.peers[idx].last_rx.elapsed().as_secs() as u8;
                        let pong = TcpW3gsPacket::RouterPing(counter).encode();
                        let _ = self.peers[idx].stream.write_all(&pong);
                        self.ingame.ping_counter = self.ingame.ping_counter.wrapping_add(1);
                    }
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
                self.release_player(pid);
                // 对局启动后退场由 0x1B/0x0B 通道承担，0x07 只用于大厅面
                if self.ingame.router_state < 6 {
                    let pkt = TcpW3gsPacket::PlayerLeft {
                        player_id: pid,
                        reason: 7,
                    }
                    .encode();
                    self.send_to_all_peers(&pkt);
                }
            }
            self.broadcast_slotinfo();
            self.broadcast_refresh();
            events.push(LanNetEvent::SlotsUpdated {
                slots: self.slots.clone(),
                player_names: self.player_names.clone(),
            });
        }
        let now = Instant::now();
        self.host_watchdog(now);
        self.host_turn_tick(now, ingame);
    }
}

impl ClientSession {
    fn players(&self) -> Vec<u8> {
        self.slots
            .iter()
            .filter(|s| s.slot_status == 2 && s.is_computer == 0 && s.player_id != 0)
            .map(|s| s.player_id)
            .collect()
    }

    fn send_pkt(&mut self, data: &[u8]) {
        let _ = self.stream.write_all(data);
    }

    fn map_offset(&self) -> u32 {
        self.ingame
            .map_record
            .as_ref()
            .map(|r| r.received.len() as u32)
            .unwrap_or(0)
    }

    /// `0x42` 上报（state 恒 1：持图者 offset==total，需求方 offset<total；勘正③）。
    fn reply_map_size(&mut self, state: u8, offset: u32) {
        let pkt = TcpW3gsPacket::MapSize {
            size_flag: state,
            map_size: offset,
        }
        .encode();
        self.send_pkt(&pkt);
    }

    /// `0x3D MAPCHECK` 到达：登记下载记录并回 `0x42`（C9；勘正③ state 恒 1）。
    fn on_map_check(&mut self, map_path: String, file_size: u32, crc32: u32) {
        if self.ingame.map_record.is_none() {
            self.ingame.map_record = Some(MapDownload {
                file_idx: 1,
                map_path,
                total: file_size,
                crc32,
                state: 1,
                donor: 0,
                received: Vec::new(),
            });
        }
        if self.ingame.local_map {
            // 本地持图：作为供者，offset 报满档
            self.reply_map_size(1, file_size);
        } else {
            let offset = self.map_offset();
            self.reply_map_size(1, offset);
        }
    }

    /// `0x3F STARTDOWNLOAD`（需求方）：记录门 `state==1` → 4（事实⑧）。
    fn on_download_start(&mut self, file_idx: u32) {
        if let Some(r) = self.ingame.map_record.as_mut() {
            if r.state == 1 && r.file_idx == file_idx {
                r.state = 4;
            }
        }
    }

    /// `0x3E STARTUPLOAD`（供者）：记录门 `state==1` → 2 + 记目标与起点（事实⑧）。
    fn on_upload_start(&mut self, file_idx: u32, slot: u8, offset: u32) {
        let gate_ok = self
            .ingame
            .map_record
            .as_ref()
            .map(|r| r.state == 1)
            .unwrap_or(false);
        if !gate_ok {
            return;
        }
        let Some(bytes) = self.ingame.local_map_bytes.as_ref() else {
            return;
        };
        let total = bytes.len() as u32;
        let start = offset.min(total);
        if let Some(r) = self.ingame.map_record.as_mut() {
            r.state = 2;
        }
        self.ingame.upload = Some(ClientUpload {
            file_idx,
            target: slot,
            total,
            sent: start,
            acked_end: start,
        });
        self.pump_upload();
    }

    /// 供者分片泵（首波 8 片窗口，C9）。
    fn pump_upload(&mut self) {
        let Some(mut up) = self.ingame.upload.take() else {
            return;
        };
        let my_pid = self.my_pid;
        if let Some(bytes) = self.ingame.local_map_bytes.as_ref() {
            let window = u32::from(MAP_FIRST_WAVE_CHUNKS) * MAP_CHUNK_MAX as u32;
            let mut out = Vec::new();
            while up.sent < up.total && up.sent < up.acked_end.saturating_add(window) {
                let len = map_chunk_len(up.total - up.sent) as usize;
                let start = up.sent as usize;
                let chunk = &bytes[start..start + len];
                out.push(
                    TcpW3gsPacket::MapPart {
                        src: my_pid,
                        dst: up.target,
                        file_idx: up.file_idx,
                        crc32: crc32_ieee(chunk),
                        data: chunk.to_vec(),
                    }
                    .encode(),
                );
                up.sent += len as u32;
            }
            for pkt in out {
                self.send_pkt(&pkt);
            }
        }
        self.ingame.upload = Some(up);
    }

    /// `0x43 MAPPART`（需求方收片）：严格顺序 + 单片 CRC + 全档 CRC 收口（事实⑧）。
    fn on_map_part(
        &mut self,
        src: u8,
        dst: u8,
        file_idx: u32,
        crc: u32,
        data: Vec<u8>,
        events: &mut Vec<LanIngameEvent>,
    ) {
        if dst != self.my_pid || data.len() > MAP_CHUNK_MAX {
            return;
        }
        let Some(r) = self.ingame.map_record.as_ref() else {
            return;
        };
        if r.file_idx != file_idx || r.state != 4 || r.received.len() as u32 >= r.total {
            return;
        }
        if crc32_ieee(&data) != crc {
            let nok = TcpW3gsPacket::MapPartNotOk {
                src: self.my_pid,
                dst: src,
                file_idx,
            }
            .encode();
            self.send_pkt(&nok);
            return;
        }
        let r = self.ingame.map_record.as_mut().unwrap();
        r.received.extend_from_slice(&data);
        r.donor = src;
        let offset = r.received.len() as u32;
        if offset < r.total {
            self.reply_map_size(1, offset);
            // 分片 ACK（路由器侧靠 offset 推进在途窗口）
            let ack = TcpW3gsPacket::MapPartAck {
                src: self.my_pid,
                dst: src,
                file_idx,
                offset,
            }
            .encode();
            self.send_pkt(&ack);
            return;
        }
        // 全档收齐：CRC32 对拍
        let ok = {
            let r = self.ingame.map_record.as_ref().unwrap();
            crc32_ieee(&r.received) == r.crc32
        };
        if !ok {
            let r = self.ingame.map_record.as_mut().unwrap();
            r.received.clear();
            r.state = 1;
            self.reply_map_size(1, 0);
            return;
        }
        let landed = self.land_map();
        if let Some(r) = self.ingame.map_record.as_mut() {
            r.state = 5;
        }
        self.reply_map_size(
            5,
            self.ingame
                .map_record
                .as_ref()
                .map(|r| r.total)
                .unwrap_or(0),
        );
        let ack = TcpW3gsPacket::MapPartAck {
            src: self.my_pid,
            dst: src,
            file_idx,
            offset,
        }
        .encode();
        self.send_pkt(&ack);
        if let Some(path) = landed {
            events.push(LanIngameEvent::MapDownloadComplete { path });
        }
    }

    /// 落盘 `Maps\Download\<basename>`；返回落盘路径。
    fn land_map(&self) -> Option<String> {
        let dir = self.ingame.download_dir.as_ref()?;
        let r = self.ingame.map_record.as_ref()?;
        let base = r
            .map_path
            .rsplit(['\\', '/'])
            .next()
            .filter(|s| !s.is_empty())
            .unwrap_or("downloaded.w3m");
        let target = dir.join("Maps").join("Download").join(base);
        if let Some(parent) = target.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        std::fs::write(&target, &r.received).ok()?;
        Some(target.display().to_string())
    }

    /// `0x44`（供者收 ACK）：推进窗口；发完收齐 → 记录回 `state 1`（事实⑧）。
    fn on_upload_ack(&mut self, src: u8, offset: u32) {
        let mut done = false;
        if let Some(up) = self.ingame.upload.as_mut() {
            if up.target == src && offset <= up.total {
                up.acked_end = up.acked_end.max(offset);
                done = up.sent >= up.total && up.acked_end >= up.total;
            }
        }
        if done {
            self.ingame.upload = None;
            if let Some(r) = self.ingame.map_record.as_mut() {
                r.state = 1;
            }
            self.reply_map_size(
                1,
                self.ingame
                    .local_map_bytes
                    .as_ref()
                    .map(|b| b.len() as u32)
                    .unwrap_or(0),
            );
        } else {
            self.pump_upload();
        }
    }

    /// `0x45`（供者收 NOT OK）：放弃上传，记录回 `state 1` 并重报（事实⑧）。
    fn on_upload_notok(&mut self) {
        self.ingame.upload = None;
        if let Some(r) = self.ingame.map_record.as_mut() {
            r.state = 1;
        }
        self.reply_map_size(
            1,
            self.ingame
                .local_map_bytes
                .as_ref()
                .map(|b| b.len() as u32)
                .unwrap_or(0),
        );
    }

    /// `0x08` 到达：记装载位；全员齐 → 客机 state 6→7（事实⑦）。
    fn on_loaded(&mut self, slot: u8, ingame: &mut Vec<LanIngameEvent>) {
        self.ingame.loaded_slots.insert(slot);
        if self.ingame.state < 6 {
            return;
        }
        let players = self.players();
        if players.is_empty() {
            return;
        }
        if players.iter().all(|p| self.ingame.loaded_slots.contains(p)) && self.ingame.state < 7 {
            self.ingame.state = 7;
            ingame.push(LanIngameEvent::InGameReady {
                my_pid: self.my_pid,
            });
        }
    }

    /// state 6 且图就绪（本地持图或下载完成）→ 上行 `0x23 GAMELOADED_SELF`。
    fn try_send_loaded(&mut self) {
        if self.ingame.state != 6 || self.ingame.sent_loaded {
            return;
        }
        let map_ready = self.ingame.local_map
            || self
                .ingame
                .map_record
                .as_ref()
                .map(|r| r.state == 5)
                .unwrap_or(false);
        if !map_ready {
            return;
        }
        let pkt = TcpW3gsPacket::GameLoadedSelf.encode();
        self.send_pkt(&pkt);
        self.ingame.sent_loaded = true;
    }

    /// 回合帧（`0x0C` 空 / `0x48` pending）：日志窗 + 去重 + EMA + `0x27` ACK（C10）。
    fn on_turn(&mut self, data: Option<&[u8]>, ingame: &mut Vec<LanIngameEvent>) {
        if self.ingame.state < 6 {
            return;
        }
        let now = Instant::now();
        let len = data.map(|d| d.len() as u16).unwrap_or(0);
        // ACK 条目按 4N 均分解码（`0x6f870250` 产品面），日志头恒 8B（不足补零）
        let mut head: Vec<u8> = data
            .map(|d| d[..d.len().min(8)].to_vec())
            .unwrap_or_default();
        head.resize(8, 0);
        let tick = self.ingame.turn.counter.wrapping_add(1) as u16;
        if let Some(back) = self.ingame.turn.journal.back() {
            if back.tick == tick && back.len == len && back.head == head {
                return; // 同 tick 前 4N 去重
            }
        }
        self.ingame.turn.counter += 1;
        if let Some(back) = self.ingame.turn.journal.back() {
            let delta = now.duration_since(back.at).as_millis() as u64;
            self.ingame.turn.ema_latency_ms = (self.ingame.turn.ema_latency_ms * 7 + delta) / 8;
        }
        self.ingame.turn.journal.push_back(JournalEntry {
            tick,
            len,
            head: head.clone(),
            at: now,
        });
        while self.ingame.turn.journal.len() > TURN_JOURNAL_SLOTS {
            self.ingame.turn.journal.pop_front();
        }
        if data.is_none() {
            self.ingame.turn.empty_count += 1;
        } else {
            self.ingame.turn.settle = self.ingame.turn.empty_count;
        }
        let entries: Vec<AckEntry> = self
            .ingame
            .turn
            .journal
            .iter()
            .take(ACK_MAX_GROUPS)
            .map(|e| AckEntry {
                tick: e.tick,
                data: e.head.clone(),
            })
            .collect();
        let ack = TcpW3gsPacket::Ack { entries }.encode();
        self.send_pkt(&ack);
        if let Some(d) = data {
            if let Some(records) = split_turn_records(d) {
                if !records.is_empty() {
                    ingame.push(LanIngameEvent::TurnReceived {
                        turn: tick,
                        records,
                    });
                }
            }
        }
    }

    /// 上行动作批泵（C10/C12）：`batch_wait_ms(n)` 限速，载荷=排队命令流串接。
    fn flush_actions(&mut self) {
        if self.ingame.state < 7 || self.ingame.pending_actions.is_empty() {
            return;
        }
        let now = Instant::now();
        let mut payload = Vec::new();
        for a in &self.ingame.pending_actions {
            payload.extend_from_slice(a);
        }
        let wait = u64::from(batch_wait_ms(payload.len() as u32));
        if let Some(last) = self.ingame.last_action_send {
            if (now.duration_since(last).as_millis() as u64) < wait {
                return;
            }
        }
        let my_pid = self.my_pid;
        let dsts: Vec<u8> = self
            .players()
            .into_iter()
            .filter(|p| *p != my_pid)
            .collect();
        let body = encode_action_body(&dsts, my_pid, self.ingame.turn.counter as u32, &payload);
        let pkt = TcpW3gsPacket::Action { body }.encode();
        self.send_pkt(&pkt);
        self.ingame.pending_actions.clear();
        self.ingame.last_action_send = Some(now);
    }

    /// 对局内定时面：装载上报 + 动作泵 + 保活 `0x29`（C10/C11）。
    fn ingame_tick(&mut self) {
        self.try_send_loaded();
        self.flush_actions();
        let now = Instant::now();
        let interval = u64::from(keepalive_interval_ms(self.ingame.state));
        let due = match self.ingame.last_ping {
            None => true,
            Some(t) => now.duration_since(t).as_millis() as u64 >= interval,
        };
        if due {
            let pkt = TcpW3gsPacket::PingToRouter.encode();
            self.send_pkt(&pkt);
            self.ingame.last_ping = Some(now);
        }
    }

    /// 返回 `false` 表示连接已断开需清理。
    fn poll(&mut self, events: &mut Vec<LanNetEvent>, ingame: &mut Vec<LanIngameEvent>) -> bool {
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
                        TcpW3gsPacket::MapCheck {
                            map_path,
                            file_size,
                            crc32,
                            ..
                        } => {
                            self.on_map_check(map_path, file_size, crc32);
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
                        // ── C12 屏 11 Start → 对局内交接 ──
                        TcpW3gsPacket::CountdownStart => {
                            if self.ingame.state < 5 {
                                self.ingame.state = 5;
                            }
                            events.push(LanNetEvent::GameStarting);
                        }
                        TcpW3gsPacket::CountdownEnd => {
                            if self.ingame.state < 6 {
                                self.ingame.state = 6;
                            }
                            self.try_send_loaded();
                        }
                        // ── C9 地图传输族 ──
                        TcpW3gsPacket::DownloadStart { file_idx, .. } => {
                            self.on_download_start(file_idx);
                        }
                        TcpW3gsPacket::UploadStart {
                            file_idx,
                            slot,
                            offset,
                        } => {
                            self.on_upload_start(file_idx, slot, offset);
                        }
                        TcpW3gsPacket::MapPart {
                            src,
                            dst,
                            file_idx,
                            crc32,
                            data,
                        } => {
                            self.on_map_part(src, dst, file_idx, crc32, data, ingame);
                        }
                        TcpW3gsPacket::MapPartAck { src, offset, .. } => {
                            self.on_upload_ack(src, offset);
                        }
                        TcpW3gsPacket::MapPartNotOk { .. } => {
                            self.on_upload_notok();
                        }
                        // ── C10/C12 回合与装载 ──
                        TcpW3gsPacket::PlayerLoaded { slot } => {
                            self.on_loaded(slot, ingame);
                        }
                        TcpW3gsPacket::TurnEmpty { .. } => {
                            self.on_turn(None, ingame);
                        }
                        TcpW3gsPacket::TurnPending { data, .. } => {
                            self.on_turn(Some(&data), ingame);
                        }
                        TcpW3gsPacket::GameLoadedSelf => {}
                        // ── C11 掉线/踢出 ──
                        TcpW3gsPacket::Kick => {
                            ingame.push(LanIngameEvent::Kicked { reason: None });
                            return false;
                        }
                        TcpW3gsPacket::InGameReason(r) => {
                            ingame.push(LanIngameEvent::LeaveReason(r));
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
        self.ingame_tick();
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

        // 房主实例：监听 + 广播广告（speed=1 NORMAL × 默认旗标 0x648 共存＝Q10 向量 A 过线形态）。
        let mut host = LanNetworkHost::new_with_port(discovery_port);
        let tcp_port = host
            .start_host(
                W3GS_DEFAULT_PORT,
                "Thrall's Game".to_string(),
                "Thrall".to_string(),
                "Maps\\(2)BootyBay.w3m".to_string(),
                1,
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
        assert_eq!(g.speed, 1);
        assert_eq!(
            g.adv_flags, 0x648,
            "默认旗标在 NORMAL 速度局原样过线（Q10）"
        );
        assert_eq!(g.game_type, 1);
        assert!(g.stat_decoded);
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

    /// E-0331 增补 Q10 验收 6：非默认旗标过线——房主 `(speed=0, adv_flags=0x608)` 广告，
    /// 客机发现表读到原值（旧「速度折进低 2 位」读法会得到 `0x60A`）；速度与旗标独立可同时非默认。
    #[test]
    fn statstring_speed_and_adv_flags_independent_over_loopback() {
        let (_host_udp_port, discovery_port) = free_udp_ports();
        let non_default = crate::glue::teamsetup::ADV_OPT_DEFAULT_FLAGS & !0x40; // 0x608：TeamsTogether 关
        let mut host = LanNetworkHost::new_with_port(discovery_port);
        host.start_host(
            W3GS_DEFAULT_PORT,
            "Adv Game".to_string(),
            "Host".to_string(),
            "Maps\\x.w3x".to_string(),
            0, // SLOW
            non_default,
            sample_slots(2),
        )
        .expect("host bind");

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
        assert_eq!(games.len(), 1);
        let g = &games[0];
        assert_eq!(g.speed, 0, "速度独立字段");
        assert_eq!(g.adv_flags, non_default, "非默认旗标原样过线（Q10）");
        assert_ne!(g.adv_flags, crate::glue::teamsetup::ADV_OPT_DEFAULT_FLAGS);
        assert!(g.stat_decoded);
        // 非默认旗标 ⇒ SetFlags 显示支可达（E-0331 Q6）。
        assert!(
            crate::glue::lansession::advopt_display::set_flags_text_keys(g.adv_flags).is_some()
        );
    }
}
