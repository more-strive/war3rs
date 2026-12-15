//! 局域网真 UDP 6112 发现与 TCP 建房/加入/大厅多玩家同步宿主（E-0325 增补一 C7）。
//!
//! 仅使用标准库 `std::net` 非阻塞套接字，零额外依赖：
//! - 跨机：标准 W3GS UDP `255.255.255.255:6112` 广播与 TCP 端口直连；
//! - 同机双开：若 `6112` 已被另一实例占用，Discovery 自动回退临时 UDP 口发 `0x2F` 给 `127.0.0.1:6112`
//!   并接收单播 `0x30 GAMEINFO`，Host 按 `NetProviderLTCP::vt[15]` 顺延尝试 `port..=port+8`
//!   （vt[15]＝kind 0x15 槽＝E-0341 增补 EV16 事实E16-① 定谳＝NetProvider 四类
//!   vft {LOOP 0x6fa67484/BNET 0x6fa67580/LTCP 0x6fa67654/基类 0x6fa67760}
//!   slot40＝LTCP→0x6f8505b0 装配段直登（BNET 类覆写 0x6f848c90）；vft-4
//!   COL/TD 四类实名在档）。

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

// ── 子模块注记：局域网传输宿主按会话类型分文件承载（2026-12-11 第三轮拆分班）——
// host（LanNetworkHost 对外 API impl）、host_session（房主会话 HostSession impl）、
// client_session（客机会话 ClientSession impl）；事件/线格式类型、会话结构、状态枚举、
// 宿主结构、Drop 与 UDP 发现辅助留根 ──
mod client_session;
mod host;
mod host_session;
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
    /// Host 回合 ACK 到齐归并（C10；合并帧发送体 e0325 未决① 已由 E-0341
    /// 增补 EV9 事实E9-④ 全闭＝发送体 `FUN_6f86b760`，wire 帧
    /// `{u8 0xf7}{u8 op 0x0e}{u32 回填}{块载荷}`〔与 cb2 接收侧 0x0e
    /// PLAYERLIST 双语境并存〕；产品仅到齐事件）。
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
    /// 自定义势力旗（E-0321 增补 Q3 队伍申请链：FUN_6f282ad0 排布门——TEAM 申请按
    /// `apply_team_change` 槽位重派/直写双路；创房时自地图大厅元数据带入）。
    custom_forces: bool,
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

impl Drop for LanNetworkHost {
    fn drop(&mut self) {
        self.stop();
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
mod tests;
