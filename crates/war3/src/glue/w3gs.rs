//! W3GS（`0xF7`）局域网 UDP 6112 发现与 TCP 建房/加入/大厅同步协议单源（E-0325 增补一 C6）。
//!
//! 全部帧魔数、opcode、端口、最大载荷长与字段序逐字节对齐 `Game.dll` 真字节取证
//! （`evidence/parsers/probe_e0325_w3gs_lan.py` → `evidence/summaries/e0325-w3gs-lan.txt`，32/32 PASS）。

use crate::glue::teamsetup::SlotRecord9B;
use std::net::Ipv4Addr;

/// W3GS 帧首字节魔数（`0x6f84a87b` / 全部序列化器首字节 `push 0xf7`）。
pub const W3GS_MAGIC: u8 = 0xF7;
/// 局域网 UDP 发现与缺省 TCP 监听端口（`0x6f84a991` / 五 UDP 发包站 `0x17e0` = 6112）。
pub const W3GS_DEFAULT_PORT: u16 = 6112;
/// 房主局域网广告定时刷新间隔（`0x6f84b0e0`: `push 0x1388` = 5000ms）。
pub const W3GS_ADVERTISE_REFRESH_MS: u64 = 5000;
/// `0x6f84a89c` 接收校验最大载荷长度（`0xffb` = 4091；总包长上限 4095）。
pub const W3GS_MAX_UDP_PAYLOAD: usize = 0x0FFB;

/// 产品 4CC：TFT `'W3XP'`（LE 线序 `'PX3W'`）与 RoC `'WAR3'`。
pub const PRODUCT_W3XP: u32 = u32::from_le_bytes(*b"PX3W");
pub const PRODUCT_WAR3: u32 = u32::from_le_bytes(*b"3RAW");
/// Warcraft III 1.27 版本号（`0x1b` = 27）。
pub const VERSION_127: u32 = 27;

// ── W3GS Opcode 常量（E-0325 增补一 Q2–Q4）──
pub const OP_PING_FROM_HOST: u8 = 0x01;
pub const OP_SLOTINFOJOIN: u8 = 0x04;
pub const OP_REJECTJOIN: u8 = 0x05;
pub const OP_PLAYERINFO: u8 = 0x06;
pub const OP_PLAYERLEFT: u8 = 0x07;
pub const OP_SLOTINFO: u8 = 0x09;
pub const OP_COUNTDOWN_START: u8 = 0x0A;
pub const OP_COUNTDOWN_END: u8 = 0x0B;
pub const OP_CHAT_FROM_HOST: u8 = 0x0F;
pub const OP_REQJOIN: u8 = 0x1E;
pub const OP_LEAVEGAME: u8 = 0x21;
pub const OP_CHAT_TO_HOST: u8 = 0x28;
pub const OP_SEARCHGAME: u8 = 0x2F;
pub const OP_GAMEINFO: u8 = 0x30;
pub const OP_CREATEGAME: u8 = 0x31;
pub const OP_REFRESHGAME: u8 = 0x32;
pub const OP_DECREATEGAME: u8 = 0x33;
pub const OP_MAPCHECK: u8 = 0x3D;
pub const OP_MAPSIZE: u8 = 0x42;
pub const OP_PONG_TO_HOST: u8 = 0x46;

// ── 对局内 opcode（E-0325 增补二 C9–C12）──
/// H→C 玩家装载完成广播（`[u8 slot]`，事实⑦ `0x6f86e0f0`）。
pub const OP_PLAYERLOADED: u8 = 0x08;
/// H→C 空回合帧（`[u16 gap]`，事实⑨ `0x0C` 支）。
pub const OP_TURN_EMPTY: u8 = 0x0C;
/// H→C lag 投票对 A（载荷未决④，不结构化）。
pub const OP_LAG_VOTE_A: u8 = 0x10;
/// H→C lag 投票对 B（载荷未决④，不结构化）。
pub const OP_LAG_VOTE_B: u8 = 0x11;
/// H→C Router ping（`[u8]`，事实⑩ `0x6f8601c0`）。
pub const OP_ROUTER_PING: u8 = 0x14;
/// H→C 踢出（空载荷，事实⑩ `0x6f86ac00`）。
pub const OP_KICK: u8 = 0x1B;
/// Client 收 reason 槽（`[u32]`，事实⑩ `0x6f85fec0`）。
pub const OP_INGAME_REASON: u8 = 0x1C;
/// C→H 本机装载完成（空载荷，事实⑦ `0x6f8567f0`）。
pub const OP_GAMELOADED_SELF: u8 = 0x23;
/// C→H 动作批（`[u32 crc32][ChatHdr][u32 tick][payload]`，事实⑨）。
pub const OP_ACTION: u8 = 0x26;
/// C→H 帧 ACK（`[u8 count][count×(u16 tick + 4N)]`，事实⑨）。
pub const OP_ACK: u8 = 0x27;
/// C→H 对局内 ping（空载荷，事实⑩ `0x6f857510`）。
pub const OP_PING_TO_ROUTER: u8 = 0x29;
/// H→C 起传指令（`[u32 file_idx][u8 slot][u32 offset]`，事实⑧ `0x6f866df0`）。
pub const OP_UPLOAD_START: u8 = 0x3E;
/// H→C 下载指令（`[u32 file_idx][u8 slot]`，事实⑧ `0x6f866dd0`）。
pub const OP_DOWNLOAD_START: u8 = 0x3F;
/// H→C 下载进度 16B 块（未决②，不结构化）。
pub const OP_DOWNLOAD_PROGRESS: u8 = 0x40;
/// C→H MAPCHECK 反向 echo（与 `0x3D` 同构，Router 中段未决②）。
pub const OP_MAPCHECK_ECHO: u8 = 0x41;
/// C→H 地图分片（`[u8 src][u8 dst][u32 idx][u32 crc][u16 len]+data`）。
pub const OP_MAPPART: u8 = 0x43;
/// C→H 分片 ACK（`[u8 src][u8 dst][u32 idx][u32 offset]`）。
pub const OP_MAPPART_ACK: u8 = 0x44;
/// C→H 分片 NOT OK（`[u8 src][u8 dst][u32 idx]`）。
pub const OP_MAPPART_NOTOK: u8 = 0x45;
/// H→C 有 pending 回合帧（`[u16 gap][u16 crc16][data]`，事实⑨ `0x48`）。
pub const OP_TURN_PENDING: u8 = 0x48;
/// H→C 状态对（未决⑤，不结构化）。
pub const OP_STATE_PAIR_50: u8 = 0x50;
/// H→C 状态对（未决⑤，不结构化）。
pub const OP_STATE_PAIR_51: u8 = 0x51;

/// 地图分片数据上限（`0x5a2`，发送/Client 收/Router 收三处独立门，事实⑧）。
pub const MAP_CHUNK_MAX: usize = 0x5A2;
/// `0x3D` 收包文件长上限（8 MiB，`0x6f85f970` 门）。
pub const MAP_CHECK_MAX_SIZE: u32 = 0x80_0000;
/// `0x26` 上行数据上限（`n = len-4 ≤ 0x400`，事实⑨）。
pub const ACTION_MAX_DATA: usize = 0x400;
/// 回合帧数据上限（`n = len-2 ≤ 0x5ae` → data ≤ `0x5ac`，事实⑨）。
pub const TURN_RECV_MAX_DATA: usize = 0x5AC;
/// `0x27` ACK 组条目上限（`len-1 ∈ [1,0x60]`）。
pub const ACK_MAX_GROUPS: usize = 0x60;
/// Client 本地输入 journal 槽数（64 槽环，事实⑨）。
pub const TURN_JOURNAL_SLOTS: usize = 0x40;
/// 首波在途分片数（`mov [ebp+8],8` 循环，事实⑧）。
pub const MAP_FIRST_WAVE_CHUNKS: u8 = 8;
/// lag 累计 cap（`0xafc8` = 45000 ms，事实⑨/⑩）。
pub const LAG_ACCUM_CAP_MS: u32 = 0x0AFC8;
/// lag 硬超时（`0xea60` = 60000 ms，事实⑩ `0x6f86e130`）。
pub const LAG_HARD_TIMEOUT_MS: u64 = 0xEA60;
/// 地图下载落盘目录（事实⑧ `Maps\Download\`）。
pub const MAP_DOWNLOAD_DIR: &str = "Maps\\Download";

/// `REJECTJOIN` (`0x05`) 拒绝码。
pub const REJECT_JOIN_FULL: u32 = 0x09;
pub const REJECT_JOIN_STARTED: u32 = 0x0A;
pub const REJECT_JOIN_WRONG_PASSWORD: u32 = 0x1B;

/// `CHAT_TO_HOST` / `CHAT_FROM_HOST` 载荷旗标。
pub const CHAT_FLAG_LOBBY: u8 = 0x10;
pub const CHAT_FLAG_TEAM_CHANGE: u8 = 0x11;
pub const CHAT_FLAG_COLOR_CHANGE: u8 = 0x12;
pub const CHAT_FLAG_RACE_CHANGE: u8 = 0x13;
pub const CHAT_FLAG_HANDICAP_CHANGE: u8 = 0x14;
pub const CHAT_FLAG_INGAME: u8 = 0x20;

/// 封装一条标准 W3GS 帧：`[0xF7, opcode, total_len_lo, total_len_hi, payload...]`。
pub fn frame_packet(opcode: u8, payload: &[u8]) -> Vec<u8> {
    let total = 4usize.saturating_add(payload.len()).min(u16::MAX as usize);
    let mut out = Vec::with_capacity(total);
    out.push(W3GS_MAGIC);
    out.push(opcode);
    out.extend_from_slice(&(total as u16).to_le_bytes());
    out.extend_from_slice(&payload[..total - 4]);
    out
}

/// 从字节流头部尝试切出一条完整 W3GS 帧；返回 `Some((opcode, payload, consumed))`。
pub fn try_split_frame(buf: &[u8]) -> Result<Option<(u8, Vec<u8>, usize)>, &'static str> {
    if buf.len() < 4 {
        return Ok(None);
    }
    if buf[0] != W3GS_MAGIC {
        return Err("invalid-w3gs-magic");
    }
    let opcode = buf[1];
    let total = u16::from_le_bytes([buf[2], buf[3]]) as usize;
    if total < 4 {
        return Err("invalid-w3gs-length");
    }
    if buf.len() < total {
        return Ok(None);
    }
    Ok(Some((opcode, buf[4..total].to_vec(), total)))
}

/// IEEE 802.3 CRC-32 反射查表（`0xEDB88320`；`Game.dll` 内核 `0x6f841200` +
/// 查表 `0x6fa66bd8`，E-0325 增补二 事实⑧/⑨ 真字节单源）。
pub const CRC32_TABLE: [u32; 256] = {
    let mut table = [0u32; 256];
    let mut i = 0usize;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 != 0 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
            k += 1;
        }
        table[i] = c;
        i += 1;
    }
    table
};

/// IEEE CRC-32（反射多项式 `0xEDB88320`；`b"123456789" → 0xCBF43926`，
/// 与 emu 摘要 E1 四向量同源）。
pub fn crc32_ieee(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc = CRC32_TABLE[((crc ^ u32::from(b)) & 0xFF) as usize] ^ (crc >> 8);
    }
    !crc
}

/// 回合帧/分片帧内 16 位校验 = CRC-32 低 16 位（事实⑨ `0x6f8628a0` 真核）。
pub fn crc16_of(data: &[u8]) -> u16 {
    crc32_ieee(data) as u16
}

/// `0x26` 批量泵等待算式（事实⑨ 批量泵 `0x6f85c2d0`，emu E4 对拍）：
/// `max(200, ((n*1000 & 0xFFFFFFFF) * 0xD1B71759 mod 2^64) >> 42)` ms。
pub fn batch_wait_ms(n: u32) -> u32 {
    let scaled = n.wrapping_mul(1000); // 先截 32 位（`n*1000 & 0xFFFFFFFF`）
    let prod = u64::from(scaled).wrapping_mul(0xD1B7_1759);
    let v = (prod >> 42) as u32;
    v.max(200)
}

/// MAPSIZE 进度字节（事实⑧ `0x6f872933..0x6f872957`，emu E3 对拍）：
/// `state==0 → 0xFF`、`state==5 → 0xFE`、`total==0` 跳过（`None`）、
/// 否则 `offset*100/total` 截断。
pub fn map_progress_byte(state: u8, offset: u32, total: u32) -> Option<u8> {
    match state {
        0 => Some(0xFF),
        5 => Some(0xFE),
        _ if total == 0 => None,
        _ => Some(((u64::from(offset) * 100) / u64::from(total)) as u8),
    }
}

/// 回合 gap（事实⑨ Router 下发 `0x6f874ab6..0x6f874b18`，emu E2 对拍）：
/// 仅 `0x0C` 支计算；`last==0` 时寄存器残留 latency → gap=latency；
/// 否则 `clamp(max(1, now-last), 1, latency*4)`。
pub fn turn_gap_ms(now_ms: u64, last_ms: u64, latency_ms: u32) -> u16 {
    let lat = u64::from(latency_ms.max(1));
    let base = if last_ms == 0 {
        lat
    } else {
        now_ms.saturating_sub(last_ms).max(1)
    };
    base.clamp(1, lat * 4) as u16
}

/// 保活看门间隔（事实⑩ `0x6f875f30` 泵：`state==7?30000:state==6?10000:30000` ms）。
pub fn keepalive_interval_ms(state: u8) -> u32 {
    match state {
        7 => 30_000,
        6 => 10_000,
        _ => 30_000,
    }
}

/// 分片长度 = `min(0x5A2, 未发/未收余量)`（事实⑧ 发送泵 `0x6f85bdb0`）。
pub fn map_chunk_len(remaining: u32) -> u32 {
    remaining.min(MAP_CHUNK_MAX as u32)
}

/// lag 累计（cap `0xafc8`）：`min(45000, old + delta)`（事实⑨/⑩）。
pub fn lag_accumulate(old_ms: u32, delta_ms: u32) -> u32 {
    old_ms.saturating_add(delta_ms).min(LAG_ACCUM_CAP_MS)
}

/// `0x26` 帧长窗口（emu E5 基址 0x6f8639fa）：`len = (6 + count + plen) & 0xFFFF`。
/// 实呼 `plen = 8 + payload`（crc4 + tick4 + payload），与编码体 `8+body_len` 一致。
pub const fn send26_len(count: u8, plen: u16) -> u16 {
    (6u32 + count as u32 + plen as u32) as u16
}

/// 泵批次记录（E-0219 定谳②：`[sender u8][len u16 LE][cmd_stream]`）经
/// `0x26`/回合下发通道到达的单条动作（事实⑨ + 契约 C12 命令泵边界）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnActionRecord {
    pub sender: u8,
    pub tick: u32,
    pub cmd_stream: Vec<u8>,
}

/// `0x26` 载荷体（CRC 之后）：`ChatHdr(u8 count + count×u8 dst + u8 src)
/// + u32 tick + payload`（事实⑨ `0x6f866690`/`0x6f867170`）。
pub fn encode_action_body(dst_pids: &[u8], src_pid: u8, tick: u32, payload: &[u8]) -> Vec<u8> {
    let n = dst_pids.len().min(u8::MAX as usize);
    let mut out = Vec::with_capacity(n + 2 + 4 + payload.len());
    out.push(n as u8);
    out.extend_from_slice(&dst_pids[..n]);
    out.push(src_pid);
    out.extend_from_slice(&tick.to_le_bytes());
    out.extend_from_slice(payload);
    out
}

/// 解 `0x26` 载荷体；返回 `(dst_pids, src, tick, payload)`。
pub fn decode_action_body(body: &[u8]) -> Option<(Vec<u8>, u8, u32, &[u8])> {
    let mut off = 0usize;
    let n = read_u8(body, &mut off)? as usize;
    if off + n + 1 + 4 > body.len() {
        return None;
    }
    let dsts = body[off..off + n].to_vec();
    off += n;
    let src = read_u8(body, &mut off)?;
    let tick = read_u32_le(body, &mut off)?;
    Some((dsts, src, tick, &body[off..]))
}

/// 按泵批文法切回合下发数据（`[sender u8][len u16 LE][bytes]` 序列）；
/// 严格整段消费，越界返回 `None`。
pub fn split_pump_batches(data: &[u8]) -> Option<Vec<(u8, Vec<u8>)>> {
    let mut off = 0usize;
    let mut out = Vec::new();
    while off < data.len() {
        let sender = read_u8(data, &mut off)?;
        let len = read_u16_le(data, &mut off)? as usize;
        if off + len > data.len() {
            return None;
        }
        out.push((sender, data[off..off + len].to_vec()));
        off += len;
    }
    Some(out)
}

/// 回合下发数据 → 命令泵记录（C12 边界）：泵批次逐条解 `0x26` 体，产出
/// `{sender, tick, cmd_stream}`；体形不符则 `None`（整批拒）。
pub fn split_turn_records(data: &[u8]) -> Option<Vec<TurnActionRecord>> {
    let batches = split_pump_batches(data)?;
    let mut out = Vec::with_capacity(batches.len());
    for (sender, body) in batches {
        let (_dsts, _src, tick, payload) = decode_action_body(&body)?;
        out.push(TurnActionRecord {
            sender,
            tick,
            cmd_stream: payload.to_vec(),
        });
    }
    Some(out)
}

pub fn encode_sockaddr_v4(ip: Ipv4Addr, port: u16) -> [u8; 16] {
    let mut b = [0u8; 16];
    b[0..2].copy_from_slice(&2u16.to_le_bytes()); // AF_INET
    b[2..4].copy_from_slice(&port.to_be_bytes());
    b[4..8].copy_from_slice(&ip.octets());
    b
}

/// 编码 W3GS `statString`（每 7 字节前置 1 字节高位掩码，避免 NUL 截断；兼容原版 1.27 与 `decode_w3g_stat_string`）。
pub fn encode_stat_string(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(raw.len() + raw.len() / 7 + 2);
    for chunk in raw.chunks(7) {
        let mut mask = 1u8;
        let mut block = [0u8; 7];
        for (i, &b) in chunk.iter().enumerate() {
            if b % 2 == 0 {
                block[i] = b + 1;
            } else {
                block[i] = b;
                mask |= 1u8 << (i + 1);
            }
        }
        out.push(mask);
        out.extend_from_slice(&block[..chunk.len()]);
    }
    out
}

/// 解码 W3GS `statString`（还原每 7 字节高位掩码编码）。
pub fn decode_stat_string(encoded: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(encoded.len());
    let mut i = 0usize;
    while i < encoded.len() {
        let mask = encoded[i];
        i += 1;
        for bit in 0..7 {
            if i >= encoded.len() {
                break;
            }
            let b = encoded[i];
            i += 1;
            if (mask & (1u8 << (bit + 1))) == 0 {
                out.push(b.wrapping_sub(1));
            } else {
                out.push(b);
            }
        }
    }
    out
}

/// statString 明文块内 `map_path` 的 cstr 缓冲上限（`FUN_6f04dcb0(buf, 0x36)`，含 NUL；E-0331 增补 Q10b）。
pub const STATSTR_MAP_PATH_CAP: usize = 0x36;
/// statString 明文块内 `creator` 的 cstr 缓冲上限（`cap 0x10` → `stat+0x8a`）。
pub const STATSTR_CREATOR_CAP: usize = 0x10;

/// `statString` 明文块解码结果（E-0331 增补 Q10 布局；`stat` 结构域与 case 4 消费面见
/// `glue/lansession/lmjoin_sel_e0331`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatStringPlain {
    /// `stat+0x31`：游戏速度（`0=SLOW/1=NORMAL/2=FAST`；解码体校验 `<=2`，超限整块判失败）。
    pub speed: u8,
    /// `stat+0x34`：高级选项旗标（与速度**分立的独立字段、无位剥离**；`0x648`=默认旗标，
    /// `AdvancedOptionsDisplay::SetFlags` 对其隐藏整板，E-0331 增补 Q10a/Q6）。
    pub adv_flags: u32,
    /// `stat+0x38`：地图宽（格）。
    pub map_width: u16,
    /// `stat+0x3a`：地图高（格）。
    pub map_height: u16,
    /// `stat+0x3c`：地图 CRC32。
    pub map_crc: u32,
    /// `stat+0x54`：地图相对路径（cap [`STATSTR_MAP_PATH_CAP`] 含 NUL）。
    pub map_path: String,
    /// `stat+0x8a`：创建者名（cap [`STATSTR_CREATOR_CAP`] 含 NUL）。
    pub creator: String,
    /// `stat+0x40..0x54`：可选 20B SHA-1（缺 ⇒ 原版清零，此处 `None`）。
    pub map_sha1: Option<[u8; 20]>,
}

/// cstr 编码端内容上限（`cap` 含 NUL ⇒ 内容至多 `cap−1` 字节；原版按裸字节截断，不回落码点边界）。
fn cstr_bytes_capped(s: &str, cap: usize) -> &[u8] {
    let b = s.as_bytes();
    if cap == 0 || b.len() < cap {
        b
    } else {
        &b[..cap - 1]
    }
}

/// 构造 `statString` 明文块并按 7-bit 掩码编码（E-0331 增补 Q10 双向布局）：
/// `[0] u8 speed`、`[1..4] u32 adv_flags LE`、`[5..6] u16 map_w`、`[7..8] u16 map_h`、
/// `[9..12] u32 map_crc`、`cstr map_path`、`cstr creator`、尾 `1B`（→`stat+0x30`）。
/// `map_path`/`creator` 超上限按原版 cstr 读回口径截到 `cap−1` 字节内容。
///
/// **未决**：尾 `1B` 的取值来源未证（编码体 `0x6f841bf0` 尾段未逐句，任务记录未决①），产品取
/// `0x00` 显式占位；20B SHA-1 支未在本构造器暴露（原版「缺则清零」为合法态）。
pub fn build_stat_string_encoded(
    speed: u8,
    adv_flags: u32,
    map_width: u16,
    map_height: u16,
    map_crc: u32,
    map_path: &str,
    creator: &str,
) -> Vec<u8> {
    let mut raw = Vec::with_capacity(16 + map_path.len() + creator.len() + 2);
    raw.push(speed);
    raw.extend_from_slice(&adv_flags.to_le_bytes());
    raw.extend_from_slice(&map_width.to_le_bytes());
    raw.extend_from_slice(&map_height.to_le_bytes());
    raw.extend_from_slice(&map_crc.to_le_bytes());
    raw.extend_from_slice(cstr_bytes_capped(map_path, STATSTR_MAP_PATH_CAP));
    raw.push(0);
    raw.extend_from_slice(cstr_bytes_capped(creator, STATSTR_CREATOR_CAP));
    raw.push(0);
    raw.push(0); // 尾 1B → stat+0x30（取值未证，任务记录未决①）
    encode_stat_string(&raw)
}

/// 解析 `statString` 明文块（E-0331 增补 Q10 解码体 `0x6f842750` 顺序读模型）：
/// `speed <= 2` 门 → creator 后**必读 `1B`**（→`stat+0x30`）→ 恰余 20B 读 SHA-1、余 0 则 SHA-1
/// 缺（原版清零），其余尾形判失败（尾游标==总长，`0x6f8428b5 cmp ecx,edx`）。
///
/// **未决**：尾门段 `0x6f84284f..0x6f8428b5` 未逐句转录，顺序读模型按摘要（任务记录未决②）。
pub fn parse_stat_string_encoded(encoded: &[u8]) -> Option<StatStringPlain> {
    let raw = decode_stat_string(encoded);
    let mut off = 0usize;
    let speed = read_u8(&raw, &mut off)?;
    if speed > 2 {
        return None;
    }
    let adv_flags = read_u32_le(&raw, &mut off)?;
    let map_width = read_u16_le(&raw, &mut off)?;
    let map_height = read_u16_le(&raw, &mut off)?;
    let map_crc = read_u32_le(&raw, &mut off)?;
    let map_path = String::from_utf8_lossy(read_cstr_bytes(&raw, &mut off)?).into_owned();
    let creator = String::from_utf8_lossy(read_cstr_bytes(&raw, &mut off)?).into_owned();
    let _trailing = read_u8(&raw, &mut off)?; // → stat+0x30
    let map_sha1 = if raw.len() - off == 20 {
        let mut sha = [0u8; 20];
        sha.copy_from_slice(&raw[off..off + 20]);
        off += 20;
        Some(sha)
    } else {
        None
    };
    if off != raw.len() {
        return None;
    }
    Some(StatStringPlain {
        speed,
        adv_flags,
        map_width,
        map_height,
        map_crc,
        map_path,
        creator,
        map_sha1,
    })
}

fn read_u32_le(b: &[u8], off: &mut usize) -> Option<u32> {
    if *off + 4 > b.len() {
        return None;
    }
    let v = u32::from_le_bytes([b[*off], b[*off + 1], b[*off + 2], b[*off + 3]]);
    *off += 4;
    Some(v)
}

fn read_u16_le(b: &[u8], off: &mut usize) -> Option<u16> {
    if *off + 2 > b.len() {
        return None;
    }
    let v = u16::from_le_bytes([b[*off], b[*off + 1]]);
    *off += 2;
    Some(v)
}

fn read_u8(b: &[u8], off: &mut usize) -> Option<u8> {
    if *off >= b.len() {
        return None;
    }
    let v = b[*off];
    *off += 1;
    Some(v)
}

fn read_cstr_bytes<'a>(b: &'a [u8], off: &mut usize) -> Option<&'a [u8]> {
    let start = *off;
    let rel = b[start..].iter().position(|&c| c == 0)?;
    *off = start + rel + 1;
    Some(&b[start..start + rel])
}

/// UDP 局域网发现数据包（`0x2F..=0x33`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UdpW3gsPacket {
    SearchGame {
        product: u32,
        version: u32,
        host_counter: u32,
    },
    GameInfo {
        product: u32,
        version: u32,
        host_counter: u32,
        entry_key: u32,
        game_name: String,
        stat_encoded: Vec<u8>,
        slots_total: u32,
        game_type: u32,
        players_current: u32,
        slots_open: u32,
        uptime: u32,
        host_port: u16,
    },
    CreateGame {
        product: u32,
        version: u32,
        host_counter: u32,
    },
    RefreshGame {
        host_counter: u32,
        players_current: u32,
        slots_open: u32,
    },
    DecreateGame {
        host_counter: u32,
    },
}

impl UdpW3gsPacket {
    pub fn encode(&self) -> Vec<u8> {
        let mut p = Vec::new();
        match self {
            Self::SearchGame {
                product,
                version,
                host_counter,
            } => {
                p.extend_from_slice(&product.to_le_bytes());
                p.extend_from_slice(&version.to_le_bytes());
                p.extend_from_slice(&host_counter.to_le_bytes());
                frame_packet(OP_SEARCHGAME, &p)
            }
            Self::GameInfo {
                product,
                version,
                host_counter,
                entry_key,
                game_name,
                stat_encoded,
                slots_total,
                game_type,
                players_current,
                slots_open,
                uptime,
                host_port,
            } => {
                p.extend_from_slice(&product.to_le_bytes());
                p.extend_from_slice(&version.to_le_bytes());
                p.extend_from_slice(&host_counter.to_le_bytes());
                p.extend_from_slice(&entry_key.to_le_bytes());
                // GameInfoBlock (`0x6f83f3e0`): game_name, pwd(""), stat_string, slots_total, game_type
                p.extend_from_slice(game_name.as_bytes());
                p.push(0);
                p.push(0); // pwd = ""
                p.extend_from_slice(stat_encoded);
                p.push(0);
                p.extend_from_slice(&slots_total.to_le_bytes());
                p.extend_from_slice(&game_type.to_le_bytes());
                p.extend_from_slice(&players_current.to_le_bytes());
                p.extend_from_slice(&slots_open.to_le_bytes());
                p.extend_from_slice(&uptime.to_le_bytes());
                p.extend_from_slice(&host_port.to_le_bytes());
                frame_packet(OP_GAMEINFO, &p)
            }
            Self::CreateGame {
                product,
                version,
                host_counter,
            } => {
                p.extend_from_slice(&product.to_le_bytes());
                p.extend_from_slice(&version.to_le_bytes());
                p.extend_from_slice(&host_counter.to_le_bytes());
                frame_packet(OP_CREATEGAME, &p)
            }
            Self::RefreshGame {
                host_counter,
                players_current,
                slots_open,
            } => {
                p.extend_from_slice(&host_counter.to_le_bytes());
                p.extend_from_slice(&players_current.to_le_bytes());
                p.extend_from_slice(&slots_open.to_le_bytes());
                frame_packet(OP_REFRESHGAME, &p)
            }
            Self::DecreateGame { host_counter } => {
                p.extend_from_slice(&host_counter.to_le_bytes());
                frame_packet(OP_DECREATEGAME, &p)
            }
        }
    }

    pub fn decode(datagram: &[u8]) -> Option<Self> {
        if datagram.len() < 4 || datagram.len() - 4 > W3GS_MAX_UDP_PAYLOAD {
            return None;
        }
        let (op, payload, consumed) = try_split_frame(datagram).ok()??;
        if consumed != datagram.len() {
            return None;
        }
        let mut off = 0usize;
        match op {
            OP_SEARCHGAME => Some(Self::SearchGame {
                product: read_u32_le(&payload, &mut off)?,
                version: read_u32_le(&payload, &mut off)?,
                host_counter: read_u32_le(&payload, &mut off)?,
            }),
            OP_GAMEINFO => {
                let product = read_u32_le(&payload, &mut off)?;
                let version = read_u32_le(&payload, &mut off)?;
                let host_counter = read_u32_le(&payload, &mut off)?;
                let entry_key = read_u32_le(&payload, &mut off)?;
                let game_name =
                    String::from_utf8_lossy(read_cstr_bytes(&payload, &mut off)?).into_owned();
                let _pwd = read_cstr_bytes(&payload, &mut off)?;
                let stat_encoded = read_cstr_bytes(&payload, &mut off)?.to_vec();
                let slots_total = read_u32_le(&payload, &mut off)?;
                let game_type = read_u32_le(&payload, &mut off)?;
                let players_current = read_u32_le(&payload, &mut off)?;
                let slots_open = read_u32_le(&payload, &mut off)?;
                let uptime = read_u32_le(&payload, &mut off)?;
                let host_port = read_u16_le(&payload, &mut off)?;
                Some(Self::GameInfo {
                    product,
                    version,
                    host_counter,
                    entry_key,
                    game_name,
                    stat_encoded,
                    slots_total,
                    game_type,
                    players_current,
                    slots_open,
                    uptime,
                    host_port,
                })
            }
            OP_CREATEGAME => Some(Self::CreateGame {
                product: read_u32_le(&payload, &mut off)?,
                version: read_u32_le(&payload, &mut off)?,
                host_counter: read_u32_le(&payload, &mut off)?,
            }),
            OP_REFRESHGAME => Some(Self::RefreshGame {
                host_counter: read_u32_le(&payload, &mut off)?,
                players_current: read_u32_le(&payload, &mut off)?,
                slots_open: read_u32_le(&payload, &mut off)?,
            }),
            OP_DECREATEGAME => Some(Self::DecreateGame {
                host_counter: read_u32_le(&payload, &mut off)?,
            }),
            _ => None,
        }
    }
}

/// 打包 `SLOTINFO` / `SLOTINFOJOIN` 内嵌槽位字节块：`u8 num_slots + N×9B SlotRecord9B + u32 seed + u8 layout + u8 num_players`。
pub fn encode_slot_data(slots: &[SlotRecord9B], random_seed: u32, layout_style: u8) -> Vec<u8> {
    let n = slots.len().min(u8::MAX as usize);
    let mut out = Vec::with_capacity(1 + n * 9 + 6);
    out.push(n as u8);
    for s in &slots[..n] {
        out.extend_from_slice(&s.encode());
    }
    out.extend_from_slice(&random_seed.to_le_bytes());
    out.push(layout_style);
    out.push(n as u8);
    out
}

/// 解包 `SLOTINFO` / `SLOTINFOJOIN` 内嵌槽位字节块。
pub fn decode_slot_data(data: &[u8]) -> Option<(Vec<SlotRecord9B>, u32, u8)> {
    if data.is_empty() {
        return None;
    }
    let n = data[0] as usize;
    let need = 1 + n * 9 + 6;
    if data.len() < need {
        return None;
    }
    let mut slots = Vec::with_capacity(n);
    for i in 0..n {
        let off = 1 + i * 9;
        let arr: [u8; 9] = data[off..off + 9].try_into().ok()?;
        slots.push(SlotRecord9B::decode(arr));
    }
    let tail = 1 + n * 9;
    let seed = u32::from_le_bytes([data[tail], data[tail + 1], data[tail + 2], data[tail + 3]]);
    let layout_style = data[tail + 4];
    Some((slots, seed, layout_style))
}

/// `0x27` ACK 单条目（事实⑨：`u16 tick + 4N 字节载荷前片`，Router 侧按
/// tick + 4N memcmp 合并）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AckEntry {
    pub tick: u16,
    pub data: Vec<u8>,
}

/// TCP 握手与大厅同步包（E-0325 增补一 Q4）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TcpW3gsPacket {
    PingFromHost(u32),
    PongToHost(u32),
    ReqJoin {
        host_counter: u32,
        entry_key: u32,
        listen_port: u16,
        peer_key: u32,
        player_name: String,
    },
    SlotInfoJoin {
        slot_data: Vec<u8>,
        player_id: u8,
        external_addr: [u8; 16],
    },
    RejectJoin(u32),
    PlayerInfo {
        counter: u32,
        player_id: u8,
        player_name: String,
    },
    PlayerLeft {
        player_id: u8,
        reason: u32,
    },
    SlotInfo {
        slot_data: Vec<u8>,
    },
    CountdownStart,
    CountdownEnd,
    LeaveGame(u32),
    Chat {
        from_host: bool,
        to_pids: Vec<u8>,
        from_pid: u8,
        flag: u8,
        extra: Vec<u8>,
    },
    MapCheck {
        map_path: String,
        file_size: u32,
        crc32: u32,
        xoro: u32,
        sha1: [u8; 20],
    },
    MapSize {
        size_flag: u8,
        map_size: u32,
    },
    // ── 对局内族（E-0325 增补二 C9–C12）──
    /// `0x08 PLAYERLOADED`：`[u8 slot]`。
    PlayerLoaded {
        slot: u8,
    },
    /// `0x1B` 踢出：空载荷。
    Kick,
    /// `0x1C` 原因槽：`[u32]`。
    InGameReason(u32),
    /// `0x23 GAMELOADED_SELF`：空载荷。
    GameLoadedSelf,
    /// `0x26` 动作批：`body` = `ChatHdr + u32 tick + payload`（`[u32 crc]` 由编解码补齐/校验）。
    Action {
        body: Vec<u8>,
    },
    /// `0x27` ACK：`[u8 count][count×(u16 tick + 4N data)]`。
    Ack {
        entries: Vec<AckEntry>,
    },
    /// `0x0C` 空回合：`[u16 gap]`（6B 帧）。
    TurnEmpty {
        gap: u16,
    },
    /// `0x48` 有 pending 回合：`[u16 gap][u16 crc16][data]`（len=8+data）。
    TurnPending {
        gap: u16,
        data: Vec<u8>,
    },
    /// `0x29` 对局内 ping：空载荷。
    PingToRouter,
    /// `0x14` Router ping：`[u8]`。
    RouterPing(u8),
    /// `0x3E STARTUPLOAD`：`[u32 file_idx][u8 slot][u32 offset]`。
    UploadStart {
        file_idx: u32,
        slot: u8,
        offset: u32,
    },
    /// `0x3F STARTDOWNLOAD`：`[u32 file_idx][u8 slot]`。
    DownloadStart {
        file_idx: u32,
        slot: u8,
    },
    /// `0x41` MAPCHECK 反向 echo（与 `0x3D` 同构）。
    MapCheckEcho {
        map_path: String,
        file_size: u32,
        crc32: u32,
        xoro: u32,
        sha1: [u8; 20],
    },
    /// `0x43 MAPPART`：`[u8 src][u8 dst][u32 idx][u32 crc][u16 len]+data`。
    MapPart {
        src: u8,
        dst: u8,
        file_idx: u32,
        crc32: u32,
        data: Vec<u8>,
    },
    /// `0x44` 分片 ACK：`[u8 src][u8 dst][u32 idx][u32 offset]`。
    MapPartAck {
        src: u8,
        dst: u8,
        file_idx: u32,
        offset: u32,
    },
    /// `0x45` 分片 NOT OK：`[u8 src][u8 dst][u32 idx]`。
    MapPartNotOk {
        src: u8,
        dst: u8,
        file_idx: u32,
    },
}

impl TcpW3gsPacket {
    pub fn encode(&self) -> Vec<u8> {
        let mut p = Vec::new();
        match self {
            Self::PingFromHost(v) => frame_packet(OP_PING_FROM_HOST, &v.to_le_bytes()),
            Self::PongToHost(v) => frame_packet(OP_PONG_TO_HOST, &v.to_le_bytes()),
            Self::ReqJoin {
                host_counter,
                entry_key,
                listen_port,
                peer_key,
                player_name,
            } => {
                p.extend_from_slice(&host_counter.to_le_bytes());
                p.extend_from_slice(&entry_key.to_le_bytes());
                p.push(0); // unknown cstr
                p.extend_from_slice(&listen_port.to_le_bytes());
                p.extend_from_slice(&peer_key.to_le_bytes());
                // PlayerIdent (`0x6f83f530`): cstr name + u8 extra_len(2) + [0,0]
                p.extend_from_slice(player_name.as_bytes());
                p.push(0);
                p.push(2);
                p.extend_from_slice(&[0, 0]);
                p.extend_from_slice(&encode_sockaddr_v4(Ipv4Addr::LOCALHOST, *listen_port));
                frame_packet(OP_REQJOIN, &p)
            }
            Self::SlotInfoJoin {
                slot_data,
                player_id,
                external_addr,
            } => {
                p.extend_from_slice(&(slot_data.len() as u16).to_le_bytes());
                p.extend_from_slice(slot_data);
                p.push(*player_id);
                p.extend_from_slice(external_addr);
                frame_packet(OP_SLOTINFOJOIN, &p)
            }
            Self::RejectJoin(r) => frame_packet(OP_REJECTJOIN, &r.to_le_bytes()),
            Self::PlayerInfo {
                counter,
                player_id,
                player_name,
            } => {
                p.extend_from_slice(&counter.to_le_bytes());
                p.push(*player_id);
                p.extend_from_slice(player_name.as_bytes());
                p.push(0);
                p.push(2);
                p.extend_from_slice(&[0, 0]);
                let zero_addr = [0u8; 16];
                p.extend_from_slice(&zero_addr);
                p.extend_from_slice(&zero_addr);
                frame_packet(OP_PLAYERINFO, &p)
            }
            Self::PlayerLeft { player_id, reason } => {
                p.push(*player_id);
                p.extend_from_slice(&reason.to_le_bytes());
                frame_packet(OP_PLAYERLEFT, &p)
            }
            Self::SlotInfo { slot_data } => {
                p.extend_from_slice(&(slot_data.len() as u16).to_le_bytes());
                p.extend_from_slice(slot_data);
                frame_packet(OP_SLOTINFO, &p)
            }
            Self::CountdownStart => frame_packet(OP_COUNTDOWN_START, &[]),
            Self::CountdownEnd => frame_packet(OP_COUNTDOWN_END, &[]),
            Self::LeaveGame(r) => frame_packet(OP_LEAVEGAME, &r.to_le_bytes()),
            Self::Chat {
                from_host,
                to_pids,
                from_pid,
                flag,
                extra,
            } => {
                let n = to_pids.len().min(u8::MAX as usize);
                p.push(n as u8);
                p.extend_from_slice(&to_pids[..n]);
                p.push(*from_pid);
                p.push(*flag);
                p.extend_from_slice(extra);
                frame_packet(
                    if *from_host {
                        OP_CHAT_FROM_HOST
                    } else {
                        OP_CHAT_TO_HOST
                    },
                    &p,
                )
            }
            Self::MapCheck {
                map_path,
                file_size,
                crc32,
                xoro,
                sha1,
            } => {
                p.extend_from_slice(&1u32.to_le_bytes());
                p.extend_from_slice(map_path.as_bytes());
                p.push(0);
                p.extend_from_slice(&file_size.to_le_bytes());
                p.extend_from_slice(&crc32.to_le_bytes());
                p.extend_from_slice(&xoro.to_le_bytes());
                p.extend_from_slice(sha1);
                frame_packet(OP_MAPCHECK, &p)
            }
            Self::MapSize {
                size_flag,
                map_size,
            } => {
                p.extend_from_slice(&1u32.to_le_bytes());
                p.push(*size_flag);
                p.extend_from_slice(&map_size.to_le_bytes());
                frame_packet(OP_MAPSIZE, &p)
            }
            Self::PlayerLoaded { slot } => frame_packet(OP_PLAYERLOADED, &[*slot]),
            Self::Kick => frame_packet(OP_KICK, &[]),
            Self::InGameReason(r) => frame_packet(OP_INGAME_REASON, &r.to_le_bytes()),
            Self::GameLoadedSelf => frame_packet(OP_GAMELOADED_SELF, &[]),
            Self::Action { body } => {
                if body.is_empty() {
                    // E5: count=0/plen=0 → 6B 空帧（无 crc 无体）
                    frame_packet(OP_ACTION, &[])
                } else {
                    p.extend_from_slice(&crc32_ieee(body).to_le_bytes());
                    p.extend_from_slice(body);
                    frame_packet(OP_ACTION, &p)
                }
            }
            Self::Ack { entries } => {
                let n = entries.len().min(ACK_MAX_GROUPS);
                p.push(n as u8);
                for e in &entries[..n] {
                    p.extend_from_slice(&e.tick.to_le_bytes());
                    p.extend_from_slice(&e.data);
                }
                frame_packet(OP_ACK, &p)
            }
            Self::TurnEmpty { gap } => frame_packet(OP_TURN_EMPTY, &gap.to_le_bytes()),
            Self::TurnPending { gap, data } => {
                p.extend_from_slice(&gap.to_le_bytes());
                p.extend_from_slice(&crc16_of(data).to_le_bytes());
                p.extend_from_slice(data);
                frame_packet(OP_TURN_PENDING, &p)
            }
            Self::PingToRouter => frame_packet(OP_PING_TO_ROUTER, &[]),
            Self::RouterPing(v) => frame_packet(OP_ROUTER_PING, &[*v]),
            Self::UploadStart {
                file_idx,
                slot,
                offset,
            } => {
                p.extend_from_slice(&file_idx.to_le_bytes());
                p.push(*slot);
                p.extend_from_slice(&offset.to_le_bytes());
                frame_packet(OP_UPLOAD_START, &p)
            }
            Self::DownloadStart { file_idx, slot } => {
                p.extend_from_slice(&file_idx.to_le_bytes());
                p.push(*slot);
                frame_packet(OP_DOWNLOAD_START, &p)
            }
            Self::MapCheckEcho {
                map_path,
                file_size,
                crc32,
                xoro,
                sha1,
            } => {
                p.extend_from_slice(&1u32.to_le_bytes());
                p.extend_from_slice(map_path.as_bytes());
                p.push(0);
                p.extend_from_slice(&file_size.to_le_bytes());
                p.extend_from_slice(&crc32.to_le_bytes());
                p.extend_from_slice(&xoro.to_le_bytes());
                p.extend_from_slice(sha1);
                frame_packet(OP_MAPCHECK_ECHO, &p)
            }
            Self::MapPart {
                src,
                dst,
                file_idx,
                crc32,
                data,
            } => {
                // 片上限 0x5A2（事实⑧ 三处独立门；超限截断由调用方负责）
                let data = &data[..data.len().min(MAP_CHUNK_MAX)];
                p.push(*src);
                p.push(*dst);
                p.extend_from_slice(&file_idx.to_le_bytes());
                p.extend_from_slice(&crc32.to_le_bytes());
                p.extend_from_slice(&(data.len() as u16).to_le_bytes());
                p.extend_from_slice(data);
                frame_packet(OP_MAPPART, &p)
            }
            Self::MapPartAck {
                src,
                dst,
                file_idx,
                offset,
            } => {
                p.push(*src);
                p.push(*dst);
                p.extend_from_slice(&file_idx.to_le_bytes());
                p.extend_from_slice(&offset.to_le_bytes());
                frame_packet(OP_MAPPART_ACK, &p)
            }
            Self::MapPartNotOk { src, dst, file_idx } => {
                p.push(*src);
                p.push(*dst);
                p.extend_from_slice(&file_idx.to_le_bytes());
                frame_packet(OP_MAPPART_NOTOK, &p)
            }
        }
    }

    pub fn decode(opcode: u8, payload: &[u8]) -> Option<Self> {
        let mut off = 0usize;
        match opcode {
            OP_PING_FROM_HOST => Some(Self::PingFromHost(read_u32_le(payload, &mut off)?)),
            OP_PONG_TO_HOST => Some(Self::PongToHost(read_u32_le(payload, &mut off)?)),
            OP_REQJOIN => {
                let host_counter = read_u32_le(payload, &mut off)?;
                let entry_key = read_u32_le(payload, &mut off)?;
                let _unk = read_cstr_bytes(payload, &mut off)?;
                let listen_port = read_u16_le(payload, &mut off)?;
                let peer_key = read_u32_le(payload, &mut off)?;
                let player_name =
                    String::from_utf8_lossy(read_cstr_bytes(payload, &mut off)?).into_owned();
                let extra_len = read_u8(payload, &mut off)? as usize;
                if off + extra_len > payload.len() {
                    return None;
                }
                Some(Self::ReqJoin {
                    host_counter,
                    entry_key,
                    listen_port,
                    peer_key,
                    player_name,
                })
            }
            OP_SLOTINFOJOIN => {
                let slen = read_u16_le(payload, &mut off)? as usize;
                if off + slen + 1 + 16 > payload.len() {
                    return None;
                }
                let slot_data = payload[off..off + slen].to_vec();
                off += slen;
                let player_id = read_u8(payload, &mut off)?;
                let external_addr: [u8; 16] = payload[off..off + 16].try_into().ok()?;
                Some(Self::SlotInfoJoin {
                    slot_data,
                    player_id,
                    external_addr,
                })
            }
            OP_REJECTJOIN => Some(Self::RejectJoin(read_u32_le(payload, &mut off)?)),
            OP_PLAYERINFO => {
                let counter = read_u32_le(payload, &mut off)?;
                let player_id = read_u8(payload, &mut off)?;
                let player_name =
                    String::from_utf8_lossy(read_cstr_bytes(payload, &mut off)?).into_owned();
                let extra_len = read_u8(payload, &mut off)? as usize;
                if off + extra_len > payload.len() {
                    return None;
                }
                Some(Self::PlayerInfo {
                    counter,
                    player_id,
                    player_name,
                })
            }
            OP_PLAYERLEFT => {
                let player_id = read_u8(payload, &mut off)?;
                let reason = read_u32_le(payload, &mut off)?;
                Some(Self::PlayerLeft { player_id, reason })
            }
            OP_SLOTINFO => {
                let slen = read_u16_le(payload, &mut off)? as usize;
                if off + slen > payload.len() {
                    return None;
                }
                Some(Self::SlotInfo {
                    slot_data: payload[off..off + slen].to_vec(),
                })
            }
            OP_COUNTDOWN_START => Some(Self::CountdownStart),
            OP_COUNTDOWN_END => Some(Self::CountdownEnd),
            OP_LEAVEGAME => Some(Self::LeaveGame(read_u32_le(payload, &mut off)?)),
            OP_CHAT_FROM_HOST | OP_CHAT_TO_HOST => {
                let n = read_u8(payload, &mut off)? as usize;
                if off + n + 2 > payload.len() {
                    return None;
                }
                let to_pids = payload[off..off + n].to_vec();
                off += n;
                let from_pid = read_u8(payload, &mut off)?;
                let flag = read_u8(payload, &mut off)?;
                let extra = payload[off..].to_vec();
                Some(Self::Chat {
                    from_host: opcode == OP_CHAT_FROM_HOST,
                    to_pids,
                    from_pid,
                    flag,
                    extra,
                })
            }
            OP_MAPCHECK => {
                let _unk = read_u32_le(payload, &mut off)?;
                let map_path =
                    String::from_utf8_lossy(read_cstr_bytes(payload, &mut off)?).into_owned();
                let file_size = read_u32_le(payload, &mut off)?;
                let crc32 = read_u32_le(payload, &mut off)?;
                let xoro = read_u32_le(payload, &mut off)?;
                if off + 20 > payload.len() {
                    return None;
                }
                let sha1: [u8; 20] = payload[off..off + 20].try_into().ok()?;
                Some(Self::MapCheck {
                    map_path,
                    file_size,
                    crc32,
                    xoro,
                    sha1,
                })
            }
            OP_MAPSIZE => {
                let _unk = read_u32_le(payload, &mut off)?;
                let size_flag = read_u8(payload, &mut off)?;
                let map_size = read_u32_le(payload, &mut off)?;
                Some(Self::MapSize {
                    size_flag,
                    map_size,
                })
            }
            OP_PLAYERLOADED => Some(Self::PlayerLoaded {
                slot: read_u8(payload, &mut off)?,
            }),
            OP_KICK => {
                if payload.is_empty() {
                    Some(Self::Kick)
                } else {
                    None
                }
            }
            OP_INGAME_REASON => Some(Self::InGameReason(read_u32_le(payload, &mut off)?)),
            OP_GAMELOADED_SELF => {
                if payload.is_empty() {
                    Some(Self::GameLoadedSelf)
                } else {
                    None
                }
            }
            OP_ACTION => {
                if payload.is_empty() {
                    return Some(Self::Action { body: Vec::new() });
                }
                let crc = read_u32_le(payload, &mut off)?;
                let body = payload[off..].to_vec();
                if body.len() > ACTION_MAX_DATA || crc32_ieee(&body) != crc {
                    return None;
                }
                Some(Self::Action { body })
            }
            OP_ACK => {
                let count = read_u8(payload, &mut off)? as usize;
                if count > ACK_MAX_GROUPS {
                    return None;
                }
                let rest = &payload[off..];
                if count == 0 {
                    return Some(Self::Ack {
                        entries: Vec::new(),
                    });
                }
                // 发送侧各条目同为 4N 前缀；按均分投影解码（条目 ≥2B tick）
                if rest.len() < count * 2 || rest.len() % count != 0 {
                    return None;
                }
                let step = rest.len() / count;
                let mut entries = Vec::with_capacity(count);
                for i in 0..count {
                    let chunk = &rest[i * step..(i + 1) * step];
                    entries.push(AckEntry {
                        tick: u16::from_le_bytes([chunk[0], chunk[1]]),
                        data: chunk[2..].to_vec(),
                    });
                }
                Some(Self::Ack { entries })
            }
            OP_TURN_EMPTY => {
                if payload.len() != 2 {
                    return None;
                }
                Some(Self::TurnEmpty {
                    gap: read_u16_le(payload, &mut off)?,
                })
            }
            OP_TURN_PENDING => {
                let gap = read_u16_le(payload, &mut off)?;
                let crc = read_u16_le(payload, &mut off)?;
                let data = payload[off..].to_vec();
                if data.len() > TURN_RECV_MAX_DATA || crc16_of(&data) != crc {
                    return None;
                }
                Some(Self::TurnPending { gap, data })
            }
            OP_PING_TO_ROUTER => {
                if payload.is_empty() {
                    Some(Self::PingToRouter)
                } else {
                    None
                }
            }
            OP_ROUTER_PING => Some(Self::RouterPing(read_u8(payload, &mut off)?)),
            OP_UPLOAD_START => Some(Self::UploadStart {
                file_idx: read_u32_le(payload, &mut off)?,
                slot: read_u8(payload, &mut off)?,
                offset: read_u32_le(payload, &mut off)?,
            }),
            OP_DOWNLOAD_START => Some(Self::DownloadStart {
                file_idx: read_u32_le(payload, &mut off)?,
                slot: read_u8(payload, &mut off)?,
            }),
            OP_MAPCHECK_ECHO => {
                let _unk = read_u32_le(payload, &mut off)?;
                let map_path =
                    String::from_utf8_lossy(read_cstr_bytes(payload, &mut off)?).into_owned();
                let file_size = read_u32_le(payload, &mut off)?;
                let crc32 = read_u32_le(payload, &mut off)?;
                let xoro = read_u32_le(payload, &mut off)?;
                if off + 20 > payload.len() {
                    return None;
                }
                let sha1: [u8; 20] = payload[off..off + 20].try_into().ok()?;
                Some(Self::MapCheckEcho {
                    map_path,
                    file_size,
                    crc32,
                    xoro,
                    sha1,
                })
            }
            OP_MAPPART => {
                let src = read_u8(payload, &mut off)?;
                let dst = read_u8(payload, &mut off)?;
                let file_idx = read_u32_le(payload, &mut off)?;
                let crc32 = read_u32_le(payload, &mut off)?;
                let len = read_u16_le(payload, &mut off)? as usize;
                if len > MAP_CHUNK_MAX || off + len > payload.len() {
                    return None;
                }
                Some(Self::MapPart {
                    src,
                    dst,
                    file_idx,
                    crc32,
                    data: payload[off..off + len].to_vec(),
                })
            }
            OP_MAPPART_ACK => Some(Self::MapPartAck {
                src: read_u8(payload, &mut off)?,
                dst: read_u8(payload, &mut off)?,
                file_idx: read_u32_le(payload, &mut off)?,
                offset: read_u32_le(payload, &mut off)?,
            }),
            OP_MAPPART_NOTOK => Some(Self::MapPartNotOk {
                src: read_u8(payload, &mut off)?,
                dst: read_u8(payload, &mut off)?,
                file_idx: read_u32_le(payload, &mut off)?,
            }),
            _ => None,
        }
    }

    /// 构造大厅聊天文本包（`flag = 0x10`, NUL 结尾 UTF-8）。
    pub fn lobby_chat(from_host: bool, to_pids: Vec<u8>, from_pid: u8, text: &str) -> Self {
        let mut extra = text.as_bytes().to_vec();
        extra.push(0);
        Self::Chat {
            from_host,
            to_pids,
            from_pid,
            flag: CHAT_FLAG_LOBBY,
            extra,
        }
    }

    /// 若本包为大厅聊天（`flag == 0x10`）则提取其正文文本。
    pub fn lobby_chat_text(&self) -> Option<String> {
        if let Self::Chat { flag, extra, .. } = self {
            if *flag == CHAT_FLAG_LOBBY {
                let end = extra.iter().position(|&b| b == 0).unwrap_or(extra.len());
                return Some(String::from_utf8_lossy(&extra[..end]).into_owned());
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_roundtrip_header_and_length() {
        let pkt = frame_packet(OP_SEARCHGAME, &[1, 2, 3]);
        assert_eq!(&pkt[..4], &[0xF7, OP_SEARCHGAME, 7, 0]);
        let (op, payload, consumed) = try_split_frame(&pkt).unwrap().unwrap();
        assert_eq!(op, OP_SEARCHGAME);
        assert_eq!(payload, vec![1, 2, 3]);
        assert_eq!(consumed, pkt.len());
        assert!(try_split_frame(&pkt[..3]).unwrap().is_none());
        assert!(try_split_frame(&[0x00, 1, 2, 3]).is_err());
    }

    #[test]
    fn udp_packets_roundtrip() {
        let cases = [
            UdpW3gsPacket::SearchGame {
                product: PRODUCT_W3XP,
                version: VERSION_127,
                host_counter: 7,
            },
            UdpW3gsPacket::CreateGame {
                product: PRODUCT_W3XP,
                version: VERSION_127,
                host_counter: 9,
            },
            UdpW3gsPacket::RefreshGame {
                host_counter: 9,
                players_current: 2,
                slots_open: 6,
            },
            UdpW3gsPacket::DecreateGame { host_counter: 9 },
        ];
        for c in cases {
            let bytes = c.encode();
            assert_eq!(&bytes[..1], &[W3GS_MAGIC]);
            assert_eq!(UdpW3gsPacket::decode(&bytes).as_ref(), Some(&c));
        }
    }

    #[test]
    fn gameinfo_roundtrip_with_statstring() {
        let stat = build_stat_string_encoded(
            2,
            0x1234,
            128,
            128,
            0xAB_CD_EF_01,
            "Maps\\(2)BootyBay.w3m",
            "Thrall",
        );
        let pkt = UdpW3gsPacket::GameInfo {
            product: PRODUCT_W3XP,
            version: VERSION_127,
            host_counter: 42,
            entry_key: 99,
            game_name: "Thrall's Game".to_string(),
            stat_encoded: stat,
            slots_total: 8,
            game_type: 1,
            players_current: 1,
            slots_open: 7,
            uptime: 12,
            host_port: 6112,
        };
        let bytes = pkt.encode();
        let back = UdpW3gsPacket::decode(&bytes).unwrap();
        let UdpW3gsPacket::GameInfo {
            game_name,
            stat_encoded,
            slots_total,
            game_type,
            players_current,
            host_port,
            ..
        } = back
        else {
            panic!("wrong variant");
        };
        assert_eq!(game_name, "Thrall's Game");
        assert_eq!(slots_total, 8);
        assert_eq!(players_current, 1);
        assert_eq!(host_port, 6112);
        // game_type 是外层 GAMEINFO 字段（stat+0xa0 的唯一来源，E-0331 Q10b），不进 statString。
        assert_eq!(game_type, 1);
        let s = parse_stat_string_encoded(&stat_encoded).unwrap();
        assert_eq!(s.speed, 2);
        assert_eq!(s.adv_flags, 0x1234);
        assert_eq!(s.map_width, 128);
        assert_eq!(s.map_height, 128);
        assert_eq!(s.map_crc, 0xAB_CD_EF_01);
        assert_eq!(s.map_path, "Maps\\(2)BootyBay.w3m");
        assert_eq!(s.creator, "Thrall");
        assert_eq!(s.map_sha1, None);
    }

    /// E-0331 增补 Q10 证据向量（`evidence/summaries/e0331-mapinfo-layout-stmts.txt` §Q10；
    /// 编码字面量经独立 Python 实现机械对拍钉死，非编码器自证）。
    #[test]
    fn stat_string_q10_layout_vectors_e0331() {
        // 向量 A：速度 1（NORMAL）× 默认旗标 0x648 共存——speed 与 adv_flags 分立，无位剥离。
        let enc = build_stat_string_encoded(1, 0x648, 128, 128, 0, "a", "T");
        assert_eq!(
            enc,
            vec![
                // chunk1: plain [01,48,06,00,00,80,00] → mask=0x03（bit1: 01 奇）
                0x03, 0x01, 0x49, 0x07, 0x01, 0x01, 0x81, 0x01,
                // chunk2: plain [80,00,00,00,00,00,61] → mask=0x81（bit7: 61 奇）
                0x81, 0x81, 0x01, 0x01, 0x01, 0x01, 0x01, 0x61,
                // chunk3: plain [00,54,00,00] → mask=0x01
                0x01, 0x01, 0x55, 0x01, 0x01,
            ]
        );
        let s = parse_stat_string_encoded(&enc).unwrap();
        assert_eq!(s.speed, 1);
        assert_eq!(s.adv_flags, 0x648);
        assert_eq!(s.map_width, 128);
        assert_eq!(s.map_height, 128);
        assert_eq!(s.map_crc, 0);
        assert_eq!(s.map_path, "a");
        assert_eq!(s.creator, "T");
        assert_eq!(s.map_sha1, None);
        // 默认旗标 0x648 ⇒ SetFlags 隐藏整板（E-0331 Q6 门在 NORMAL 速度局可达）。
        assert_eq!(
            crate::glue::lansession::advopt_display::set_flags_text_keys(s.adv_flags),
            None
        );

        // 向量 B：非默认旗标与速度独立——speed=2、flags=0x40（TeamsTogether）。
        let enc_b = build_stat_string_encoded(2, 0x40, 64, 96, 0xDEAD_BEEF, "p.w3x", "host");
        let s = parse_stat_string_encoded(&enc_b).unwrap();
        assert_eq!(s.speed, 2);
        assert_eq!(s.adv_flags, 0x40);
        assert_eq!(s.map_width, 64);
        assert_eq!(s.map_height, 96);
        assert_eq!(s.map_crc, 0xDEAD_BEEF);
        let keys = crate::glue::lansession::advopt_display::set_flags_text_keys(0x40).unwrap();
        assert_eq!(keys[1], "YES", "TeamsTogetherValue");
        assert_eq!(keys[0], "NO", "LockTeamsValue");

        // 向量 C：speed > 2 ⇒ 解码整块失败（Q10 解码体校验 `<=2`）。
        let mut bad = build_stat_string_encoded(1, 0x648, 128, 128, 0, "a", "T");
        let mut plain = decode_stat_string(&bad);
        plain[0] = 7;
        bad = encode_stat_string(&plain);
        assert!(parse_stat_string_encoded(&bad).is_none());

        // 向量 D：截断/尾形边界。
        // ① 缺尾 1B（creator 的 NUL 即终）⇒ None。
        let mut plain = decode_stat_string(&build_stat_string_encoded(1, 0x648, 0, 0, 0, "a", "T"));
        let n = plain.len();
        plain.truncate(n - 1);
        assert!(parse_stat_string_encoded(&encode_stat_string(&plain)).is_none());
        // ② 尾多 1B（既非 20B SHA-1 也非恰尽）⇒ None。
        let mut plain = decode_stat_string(&build_stat_string_encoded(1, 0x648, 0, 0, 0, "a", "T"));
        plain.push(0x55);
        assert!(parse_stat_string_encoded(&encode_stat_string(&plain)).is_none());
        // ③ 恰余 20B ⇒ SHA-1 读入 `stat+0x40..0x54`。
        let mut plain = decode_stat_string(&build_stat_string_encoded(1, 0x648, 0, 0, 0, "a", "T"));
        plain.extend_from_slice(&[0x11u8; 20]);
        let s = parse_stat_string_encoded(&encode_stat_string(&plain)).unwrap();
        assert_eq!(s.map_sha1, Some([0x11u8; 20]));
        // ④ map_path cap 0x36：80 字节内容截到 53 字节；creator cap 0x10：16 字节截到 15。
        let long_path = format!("{}.w3x", "m".repeat(80));
        let s = parse_stat_string_encoded(&build_stat_string_encoded(
            1,
            0x648,
            0,
            0,
            0,
            &long_path,
            "0123456789ABCDEF",
        ))
        .unwrap();
        assert_eq!(s.map_path.len(), STATSTR_MAP_PATH_CAP - 1);
        assert_eq!(s.creator.len(), STATSTR_CREATOR_CAP - 1);

        // 向量 E：game_type（外层 GAMEINFO）与 statString adv_flags 无关——同一 statString 配
        // 两个 game_type 值，stat 解码结果不变；0x200 存档局位只在外层字段。
        let stat = build_stat_string_encoded(1, 0x648, 128, 128, 0, "a.w3x", "h");
        for game_type in [1u32, 0x201, 0x2FF] {
            let pkt = UdpW3gsPacket::GameInfo {
                product: PRODUCT_W3XP,
                version: VERSION_127,
                host_counter: 1,
                entry_key: 1,
                game_name: "g".to_string(),
                stat_encoded: stat.clone(),
                slots_total: 4,
                game_type,
                players_current: 1,
                slots_open: 3,
                uptime: 0,
                host_port: 6112,
            };
            let back = UdpW3gsPacket::decode(&pkt.encode()).unwrap();
            let UdpW3gsPacket::GameInfo {
                game_type: gt,
                stat_encoded,
                ..
            } = back
            else {
                panic!("wrong variant");
            };
            assert_eq!(gt, game_type, "game_type 透传");
            let s = parse_stat_string_encoded(&stat_encoded).unwrap();
            assert_eq!(s.adv_flags, 0x648, "game_type 不影响 statString 布局");
            assert_eq!(s.speed, 1);
        }
    }

    #[test]
    fn stat_string_mask_encoding_roundtrip() {
        // 偶数字节 +1 且掩码位清 0；奇数字节原样且掩码位置 1（每 7 字节一组前置掩码）。
        let raw: Vec<u8> = (0u8..=13).collect();
        let enc = encode_stat_string(&raw);
        assert_eq!(enc.len(), 2 * (1 + 7)); // 2 组
        assert_eq!(decode_stat_string(&enc), raw);
    }

    #[test]
    fn tcp_packets_roundtrip() {
        let slot_data = encode_slot_data(
            &[
                SlotRecord9B {
                    player_id: 1,
                    download_percent: 100,
                    slot_status: 2,
                    is_computer: 0,
                    team: 0,
                    color: 0,
                    race: 0x20,
                    ai_difficulty: 1,
                    handicap: 100,
                },
                SlotRecord9B {
                    player_id: 0,
                    download_percent: 255,
                    slot_status: 0,
                    is_computer: 0,
                    team: 0,
                    color: 1,
                    race: 0x20,
                    ai_difficulty: 1,
                    handicap: 100,
                },
            ],
            0x1234_5678,
            3,
        );
        let cases = [
            TcpW3gsPacket::PingFromHost(0xDEAD_BEEF),
            TcpW3gsPacket::PongToHost(0xDEAD_BEEF),
            TcpW3gsPacket::RejectJoin(REJECT_JOIN_FULL),
            TcpW3gsPacket::PlayerLeft {
                player_id: 3,
                reason: 7,
            },
            TcpW3gsPacket::CountdownStart,
            TcpW3gsPacket::CountdownEnd,
            TcpW3gsPacket::LeaveGame(7),
            TcpW3gsPacket::ReqJoin {
                host_counter: 1,
                entry_key: 2,
                listen_port: 6112,
                peer_key: 3,
                player_name: "Jaina".to_string(),
            },
            TcpW3gsPacket::SlotInfoJoin {
                slot_data: slot_data.clone(),
                player_id: 2,
                external_addr: encode_sockaddr_v4(Ipv4Addr::LOCALHOST, 6112),
            },
            TcpW3gsPacket::SlotInfo { slot_data },
            TcpW3gsPacket::lobby_chat(true, vec![0xFF], 1, "gl hf"),
            TcpW3gsPacket::lobby_chat(false, vec![1], 2, "你 好"),
            TcpW3gsPacket::MapCheck {
                map_path: "Maps\\(2)BootyBay.w3m".to_string(),
                file_size: 100,
                crc32: 7,
                xoro: 8,
                sha1: [9u8; 20],
            },
            TcpW3gsPacket::MapSize {
                size_flag: 1,
                map_size: 100,
            },
        ];
        for c in cases {
            let bytes = c.encode();
            let (op, payload, consumed) = try_split_frame(&bytes).unwrap().unwrap();
            assert_eq!(consumed, bytes.len());
            let back = TcpW3gsPacket::decode(op, &payload).unwrap();
            assert_eq!(back, c);
        }
        // 聊天文本提取
        let chat = TcpW3gsPacket::lobby_chat(true, vec![0xFF], 1, "hello");
        assert_eq!(chat.lobby_chat_text().as_deref(), Some("hello"));
    }

    #[test]
    fn slot_data_roundtrip() {
        let slots = vec![SlotRecord9B {
            player_id: 5,
            download_percent: 100,
            slot_status: 2,
            is_computer: 0,
            team: 1,
            color: 4,
            race: 1,
            ai_difficulty: 2,
            handicap: 80,
        }];
        let enc = encode_slot_data(&slots, 77, 3);
        let (back, seed, layout) = decode_slot_data(&enc).unwrap();
        assert_eq!(back, slots);
        assert_eq!(seed, 77);
        assert_eq!(layout, 3);
    }

    #[test]
    fn sockaddr_v4_is_16_bytes_af_inet() {
        let b = encode_sockaddr_v4(Ipv4Addr::new(192, 168, 1, 5), 6112);
        assert_eq!(b.len(), 16);
        assert_eq!(u16::from_le_bytes([b[0], b[1]]), 2);
        assert_eq!(u16::from_be_bytes([b[2], b[3]]), 6112);
        assert_eq!(&b[4..8], &[192, 168, 1, 5]);
    }

    // ── 增补二 C9–C12（E-0325 摘要锚：CRC32 表/向量、批量等待、MAPSIZE、gap）──

    #[test]
    fn crc32_table_identity_and_vectors() {
        // emu E1 四向量（Game.dll 真核 `0x6f841200` 对拍）
        assert_eq!(crc32_ieee(b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32_ieee(b"W3GS-in-game"), 0xC09A_2C25);
        let seq: Vec<u8> = (0u8..32).collect();
        assert_eq!(crc32_ieee(&seq), 0x9126_7E8A);
        assert_eq!(
            crc32_ieee(&[0xDE, 0xAD, 0xBE, 0xEF, 0x01, 0x02, 0x03, 0x04, 0x05]),
            0x1DF5_8F1B
        );
        // 表恒等（static 摘要 P1）
        assert_eq!(CRC32_TABLE[0], 0x0000_0000);
        assert_eq!(CRC32_TABLE[1], 0x7707_3096);
        assert_eq!(CRC32_TABLE[2], 0xEE0E_612C);
        assert_eq!(CRC32_TABLE[255], 0x2D02_EF8D);
        assert_eq!(crc16_of(b"123456789"), 0x3926);
    }

    #[test]
    fn batch_wait_ms_matches_emu_e4() {
        assert_eq!(batch_wait_ms(0), 200);
        assert_eq!(batch_wait_ms(1), 200);
        assert_eq!(batch_wait_ms(64), 200);
        assert_eq!(batch_wait_ms(200), 200);
        assert_eq!(batch_wait_ms(1000), 800);
        assert_eq!(batch_wait_ms(2000), 1600);
        assert_eq!(batch_wait_ms(0xFFFF_FFFF), 3_435_973);
    }

    #[test]
    fn map_progress_byte_matches_emu_e3() {
        assert_eq!(map_progress_byte(0, 300, 1000), Some(0xFF));
        assert_eq!(map_progress_byte(5, 300, 1000), Some(0xFE));
        assert_eq!(map_progress_byte(3, 300, 1000), Some(30));
        assert_eq!(map_progress_byte(3, 0, 1000), Some(0));
        assert_eq!(map_progress_byte(3, 0, 0), None);
        assert_eq!(map_progress_byte(3, 1000, 1000), Some(100));
        assert_eq!(map_progress_byte(2, 2, 3), Some(66));
    }

    #[test]
    fn turn_gap_matches_emu_e2() {
        assert_eq!(turn_gap_ms(10_000, 9_990, 3), 10);
        assert_eq!(turn_gap_ms(10_000, 0, 3), 3);
        assert_eq!(turn_gap_ms(10_000, 9_000, 3), 12);
        assert_eq!(turn_gap_ms(10_000, 9_999, 3), 1);
        assert_eq!(turn_gap_ms(0, 0, 3), 3);
        assert_eq!(keepalive_interval_ms(7), 30_000);
        assert_eq!(keepalive_interval_ms(6), 10_000);
        assert_eq!(keepalive_interval_ms(3), 30_000);
        assert_eq!(lag_accumulate(44_000, 3_000), LAG_ACCUM_CAP_MS);
        assert_eq!(map_chunk_len(2_000), MAP_CHUNK_MAX as u32);
        assert_eq!(map_chunk_len(100), 100);
    }

    #[test]
    fn ingame_packets_roundtrip() {
        let body = encode_action_body(&[1, 2], 3, 0x1122_3344, b"\x10\x01\x02");
        let cases = vec![
            TcpW3gsPacket::PlayerLoaded { slot: 2 },
            TcpW3gsPacket::Kick,
            TcpW3gsPacket::InGameReason(7),
            TcpW3gsPacket::GameLoadedSelf,
            TcpW3gsPacket::Action { body: body.clone() },
            TcpW3gsPacket::Ack {
                entries: vec![
                    AckEntry {
                        tick: 5,
                        data: vec![1, 2, 3, 4],
                    },
                    AckEntry {
                        tick: 6,
                        data: vec![5, 6, 7, 8],
                    },
                ],
            },
            TcpW3gsPacket::TurnEmpty { gap: 12 },
            TcpW3gsPacket::TurnPending {
                gap: 0,
                data: vec![0xAA; 40],
            },
            TcpW3gsPacket::PingToRouter,
            TcpW3gsPacket::RouterPing(9),
            TcpW3gsPacket::UploadStart {
                file_idx: 1,
                slot: 2,
                offset: 1442,
            },
            TcpW3gsPacket::DownloadStart {
                file_idx: 1,
                slot: 2,
            },
            TcpW3gsPacket::MapCheckEcho {
                map_path: "Maps\\x.w3m".to_string(),
                file_size: 4096,
                crc32: 0xDEAD_BEEF,
                xoro: 0,
                sha1: [3u8; 20],
            },
            TcpW3gsPacket::MapPart {
                src: 1,
                dst: 2,
                file_idx: 1,
                crc32: crc32_ieee(b"chunk"),
                data: b"chunk".to_vec(),
            },
            TcpW3gsPacket::MapPartAck {
                src: 2,
                dst: 1,
                file_idx: 1,
                offset: 1442,
            },
            TcpW3gsPacket::MapPartNotOk {
                src: 2,
                dst: 1,
                file_idx: 1,
            },
        ];
        for c in cases {
            let bytes = c.encode();
            let (op, payload, consumed) = try_split_frame(&bytes).unwrap().unwrap();
            assert_eq!(consumed, bytes.len());
            assert_eq!(TcpW3gsPacket::decode(op, &payload), Some(c));
        }
        // 空体 0x26 = 4B 帧；回合帧长度锚（E2/E5 真字节勘正）
        let empty = TcpW3gsPacket::Action { body: Vec::new() }.encode();
        assert_eq!(empty.len(), 4);
        let p = TcpW3gsPacket::TurnPending {
            gap: 0,
            data: vec![1; 30],
        }
        .encode();
        assert_eq!(p.len(), 8 + 30);
        assert_eq!(u16::from_le_bytes([p[2], p[3]]) as usize, 8 + 30);
        let e = TcpW3gsPacket::TurnEmpty { gap: 4 }.encode();
        assert_eq!(e.len(), 6);
    }

    #[test]
    fn turn_records_split_roundtrip() {
        let b1 = encode_action_body(&[1], 2, 77, &[0x10, 9, 8, 7, 0, 0, 0, 0]);
        let b2 = encode_action_body(&[1], 3, 78, &[0x11, 1, 0, 0, 0, 0, 0, 0]);
        let mut data = Vec::new();
        for (sender, body) in [(2u8, &b1), (3u8, &b2)] {
            data.push(sender);
            data.extend_from_slice(&(body.len() as u16).to_le_bytes());
            data.extend_from_slice(body);
        }
        let recs = split_turn_records(&data).expect("split");
        assert_eq!(recs.len(), 2);
        assert_eq!(recs[0].sender, 2);
        assert_eq!(recs[0].tick, 77);
        assert_eq!(recs[0].cmd_stream, vec![0x10, 9, 8, 7, 0, 0, 0, 0]);
        assert_eq!(recs[1].sender, 3);
        assert_eq!(recs[1].tick, 78);
        // 越界拒
        assert!(split_pump_batches(&[1, 5, 0, 0]).is_none());
    }
}
