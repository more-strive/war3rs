//! W3GS（`0xF7`）局域网 UDP 6112 发现与 TCP 建房/加入/大厅同步协议单源（E-0325 增补一 C6）。
//!
//! 全部帧魔数、opcode、端口、最大载荷长与字段序逐字节对齐 `Game.dll` 真字节取证
//! （`evidence/parsers/probe_e0325_w3gs_lan.py` → `evidence/summaries/e0325-w3gs-lan.txt`，32/32 PASS）。

use crate::glue::teamsetup::SlotRecord9B;
use std::net::Ipv4Addr;

// ── 子模块注记：动作/回合记录、statString、UDP 发现与 TCP 大厅同步各自成文件；协议常量、帧/CRC/时序助手与读原语留根 ──
mod stat_string;
mod tcp;
mod turn;
mod udp;

pub use stat_string::*;
pub use tcp::*;
pub use turn::*;
pub use udp::*;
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
/// H→C 心跳（`[u32]`，E-0325；cb2 op 0x01 接收臂体级＝E-0341 增补 EV13
/// 事实E13-② 心跳戳刷新臂〔衍生命名〕：严格消费门族 `FUN_6f852c50`（站
/// 0x6f8609f1）→`FUN_6f856d30` H→C 0x46 中继骨 EV8 join→锁 0x6fbf1458→
/// `FUN_6f154d30` GetTickCount thunk→`[node+0x178]`=GetTickCount（站
/// `89 86 78 01 00 00` @0x6f860a53＝+0x178 心跳戳域新钉）→返 2）。
pub const OP_PING_FROM_HOST: u8 = 0x01;
/// H→C 入座装载（E-0325；cb2 op 0x04 接收臂体级＝E-0341 增补 EV13 事实E13-②
/// 本地入座装载臂（op 0x02 镜像支）：载荷 {变长串,u8 slot,16B 块}（reader
/// 0x6f866450＝变长串读 `FUN_6f22f880`＋u8＋16B 块读 `FUN_6f83ded0`）→门谱
/// state<3∧`[node+0x244]==0` 本地支→写带 movdqu GUID 16B 站 0x6f8606ed→
/// slot40 虚调用站 0x6f8607b5→`FUN_6f8507a0`＝kind 0x19 名串广播（ev9 壳表
/// join＝非释放定谳）站 0x6f8607c8；远端支（op 0x02，`+0x244!=0`）走
/// `FUN_6f8504b0` kind 0x10 直呼）。
pub const OP_SLOTINFOJOIN: u8 = 0x04;
/// H→C 拒绝加入（E-0325；cb2 op 0x05 接收臂体级＝E-0341 增补 EV13 事实E13-②
/// 退出通知臂〔衍生命名〕：载荷 u32（reader 0x6f866440）→state<3∧
/// `[node+0x244]==0`→switch(u32) {7,9,10,0x1b} 白名单直传 default→7→slot40
/// 虚调用站 0x6f8605b7→`FUN_6f851500`；白名单与 `REJECT_JOIN_*`
/// {0x09,0x0A,0x1B} 三值同域 join（7 无产品常量＝并存登记不裁定））。
pub const OP_REJECTJOIN: u8 = 0x05;
pub const OP_PLAYERINFO: u8 = 0x06;
pub const OP_PLAYERLEFT: u8 = 0x07;
/// H→C 槽信息（E-0325；cb2 op 0x09 接收臂体级＝E-0341 增补 EV13 事实E13-②
/// 文本载荷臂〔衍生命名〕：载荷形=变长串（reader 0x6f866370→`FUN_6f22f880`）
/// →132B 缓冲门 `FUN_6f853330`（站 0x6f86005d）→state<6→`FUN_6f8507a0`
/// 缓冲＝kind 0x19 广播（站 0x6f8600c1）＝消费即转发。E-0325 wire 名
/// SLOTINFO 与 EV13 接收臂衍生命名并存登记，名面张力不裁定归下一取证窗）。
pub const OP_SLOTINFO: u8 = 0x09;
pub const OP_COUNTDOWN_START: u8 = 0x0A;
pub const OP_COUNTDOWN_END: u8 = 0x0B;
/// H→C 聊天（E-0325；cb2 op 0x0f 接收臂体级＝E-0341 增补 EV13 事实E13-②
/// 聊天解析转发 thunk：头 `55 8b ec 6a 00 ff 75 10` 四参 push 0 形→尾 E8
/// 0x6f86082e→`FUN_6f862570`＝EV7 callers 表 join「聊天解析」（862570 自身
/// 体级沿留维持））。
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
/// H→C 玩家装载完成广播（`[u8 slot]`，事实⑦ `0x6f86e0f0`；cb2 op 0x08 接收
/// 臂体级＝E-0341 增补 EV13 事实E13-② 就绪投票臂〔衍生命名〕：载荷 u8 pid
/// （reader 0x6f866500）→state==6∧`[node+0x11c]`≥1 lag 列表→`[node+0xb4]`
/// 匹配→`[node2+0x80]|=1`（站组 0x6f860e12/2b/30；自票守卫 0x10000 位）→
/// `FUN_6f8509f0(pid)`＝kind 0x18 wrapper 新钉（`6a 18` @0x6f8509fd→
/// `FUN_6f84cfc0` ret 4）→`FUN_6f859e60` 全员检查〔e0325 增补二 join＝全员
/// bit0 置齐→850780(1)→c620(7) 全员就绪〕）。
pub const OP_PLAYERLOADED: u8 = 0x08;
/// H→C 空回合帧（`[u16 gap]`，事实⑨ `0x0C` 支；接收臂体级＝E-0341 增补
/// EV11 事实E11-⑥：wire 0x0C/0x48 输入臂 thunk 对 `FUN_6f861800`〔`6A 0C`
/// @0x6f861803→call `FUN_6f8628a0` @0x6f861810〕＝e0325「{0x1e,0x1f} 输入
/// 臂」实体化；`FUN_6f8628a0` 第三 caller 站＝EV12-② wire-op 预分派宿主
/// `FUN_6f861520` case 0x0C·0x48 臂 E8 @0x6f8615c6）。
pub const OP_TURN_EMPTY: u8 = 0x0C;
/// H→C lag 投票对 A（载荷未决④，不结构化）。
pub const OP_LAG_VOTE_A: u8 = 0x10;
/// H→C lag 投票对 B（载荷＝{u8 op byte, u32 新截止 ms} 读序由 `FUN_6f853cd0`
/// u8+u32 门定谳，E-0341 增补 EV12 事实E12-②：cb2 op 0x11 handler＝
/// `FUN_6f861840` lag(state8) 截止延长臂＝`[node+0x88]`=min(45000=0xAFC8,
/// max(old,new))〔EV7 (n) 45s 同值 join〕→`[node+0x80]`&2→`FUN_6f8654f0`
/// bit1 清→会话计数归零→state setter 7〔EV4 (j) join〕＝lag 解算收尾回
/// state7）。
pub const OP_LAG_VOTE_B: u8 = 0x11;
/// H→C Router ping（`[u8]`，事实⑩ `0x6f8601c0`）。
pub const OP_ROUTER_PING: u8 = 0x14;
/// H→C 踢出（空载荷，事实⑩ `0x6f86ac00`）。
pub const OP_KICK: u8 = 0x1B;
/// Client 收 reason 槽（`[u32]`，事实⑩ `0x6f85fec0`；cb2 op 0x1c 接收臂体
/// 级＝E-0341 增补 EV13 事实E13-② +0x44 u32 载荷写臂：门 `FUN_6f853120`
/// （站 0x6f85fece）→`[+0x44]=eax`（站 `89 47 44` @0x6f85ff15）＝+0x44 域
/// 三写路同域对合 {862d90 委托/0x13 常量写/0x1c 载荷写}）。
pub const OP_INGAME_REASON: u8 = 0x1C;
/// C→H 本机装载完成（空载荷，事实⑦ `0x6f8567f0`）。
pub const OP_GAMELOADED_SELF: u8 = 0x23;
/// C→H 动作批（`[u32 crc32][ChatHdr][u32 tick][payload]`，事实⑨；发送臂
/// 体级＝E-0341 增补 EV11 事实E11-⑥＝`FUN_6f863da0`：push 0xf7 @0x6f863e38
/// ＋push 0x26（6A imm8 形 @0x6f863e4c）＋u32 len＋tick u32 写体
/// `FUN_6f867170`→真发送站 `FUN_6f1648e0` @0x6f863ed1）。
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
/// H→C 有 pending 回合帧（`[u16 gap][u16 crc16][data]`，事实⑨ `0x48`；接收
/// 臂体级＝E-0341 增补 EV11 事实E11-⑥：输入臂 thunk `FUN_6f861820`〔`6A 48`
/// @0x6f861823→call `FUN_6f8628a0` @0x6f861830〕，与 0x0C 臂同形对偶；第二
/// 到达路＝EV12-② `FUN_6f861520` case 0x48 臂 E8 @0x6f8615c6 同站）。
pub const OP_TURN_PENDING: u8 = 0x48;
/// H→C 状态对（未决⑤，不结构化；cb2 op 全表登记＝EV12-② `50→FUN_6f8616b0`，
/// 体级未逐＝EV12 沿留）。
pub const OP_STATE_PAIR_50: u8 = 0x50;
/// H→C 状态对（未决⑤，不结构化；cb2 op 全表登记＝EV12-② `51→FUN_6f862060`，
/// 体级未逐＝EV12 沿留）。
pub const OP_STATE_PAIR_51: u8 = 0x51;

/// 地图分片数据上限（`0x5a2`，发送/Client 收/Router 收三处独立门，事实⑧）。
pub const MAP_CHUNK_MAX: usize = 0x5A2;
/// `0x3D` 收包文件长上限（8 MiB，`0x6f85f970` 门）。
pub const MAP_CHECK_MAX_SIZE: u32 = 0x80_0000;
/// `0x26` 上行数据上限（`n = len-4 ≤ 0x400`，事实⑨）。
pub const ACTION_MAX_DATA: usize = 0x400;
/// 回合帧数据上限（`n = len-2 ≤ 0x5ae` → data ≤ `0x5ac`，事实⑨；门站＝
/// E-0341 增补 EV11 事实E11-⑤：`cmp esi,0x5ae` @0x6f8628f2∈`FUN_6f8628a0`
/// ＝1460 域，帧流静态面闭＝`[u16 A][u16 B=crc][payload]` 读序＋A 非 len
/// 静态旁证）。
pub const TURN_RECV_MAX_DATA: usize = 0x5AC;
/// `0x27` ACK 组条目上限（`len-1 ∈ [1,0x60]`）。
pub const ACK_MAX_GROUPS: usize = 0x60;
/// Client 本地输入 journal 槽数（64 槽环，事实⑨）。
pub const TURN_JOURNAL_SLOTS: usize = 0x40;
/// 首波在途分片数（`mov [ebp+8],8` 循环，事实⑧）。
pub const MAP_FIRST_WAVE_CHUNKS: u8 = 8;
/// lag 累计 cap（`0xafc8` = 45000 ms，事实⑨/⑩；E12-② lag 截止延长臂
/// `[node+0x88]`=min(0xafc8,max(old,new)) @0x6f8618da 同值 join＝EV7 (n)）。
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

/// 回合帧/分片帧内 16 位校验 = CRC-32 低 16 位（事实⑨ `0x6f8628a0` 真核；
/// 帧流静态面闭＝E-0341 增补 EV11 事实E11-⑤＝流对象 `[-0x434]`=0x6f95211c
/// （cb1 parser 同 vtable）＋游标 0 初始化＋pos0 u16 A→pos2 u16 B（crc 门）
/// →pos4.. payload（crc32 覆盖域）读序）。
pub fn crc16_of(data: &[u8]) -> u16 {
    crc32_ieee(data) as u16
}

/// `0x26` 批量泵等待算式（事实⑨ 批量泵 `0x6f85c2d0`，emu E4 对拍；
/// 体级闭对合＝E-0341 增补 EV11 事实E11-⑥：引擎全序
/// `mov eax,0xD1B71759`/`imul ecx,[edi+0xc],0x3e8`/`mul ecx`/`mov eax,edx`
/// ＝积高 dword/`mov edx,0xC8`/`shr eax,10`/`cmova`＝max(0xc8,·)＝
/// 与本式 >>42 逐位对合〔消费窗 PE 直读对拍证实〕；caller 四站
/// {0x6f85abcd,0x6f85c649,0x6f864072,0x6f8641e8}；精确商域已闭＝EV12-⑥
/// `0xD1B71759`＝ceil(2^42/1250)（magic 误差 e=146）⇒hi32>>10 两形式
/// 等价＝floor(0.8·v)，全 v∈[0,0xffff] 逐值精确〔消费窗纯数值复算〕，
/// 首个分歧 x0=30,123,606,249 域外现 +1 偏差；v=250→200=0xc8 恰为下限
/// 钳值⇒delay(v)=max(0xc8, floor(0.8·v)) 全式闭，公式零改）：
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

#[cfg(test)]
mod tests;
