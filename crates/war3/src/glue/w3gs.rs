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
/// Router → 客户端本地建房结果（E-0342 J1，6f868e40 / 6f868c70）。
pub const OP_LOCAL_CREATE_REPLY: u8 = 0x02;
pub const OP_LOCAL_CREATE_REJECTED: u8 = 0x03;
/// H→C 入座装载（E-0325；cb2 op 0x04 接收臂体级＝E-0341 增补 EV13 事实E13-②
/// 本地入座装载臂（op 0x02 镜像支）：载荷 {变长串,u8 slot,16B 块}（reader
/// 0x6f866450＝变长串读 `FUN_6f22f880`＋u8＋16B 块读 `FUN_6f83ded0`）→门谱
/// state<3∧`[node+0x244]==0` 本地支→写带 movdqu GUID 16B 站 0x6f8606ed→
/// slot40 虚调用站 0x6f8607b5→`FUN_6f8507a0`＝kind 0x19 名串广播（ev9 壳表
/// join＝非释放定谳）站 0x6f8607c8；远端支（op 0x02，`+0x244!=0`）走
/// `FUN_6f8504b0` kind 0x10 直呼。E-0341 增补 EV14 事实E14-②：`FUN_6f8507a0`
/// 装载全形＝{u16 len≤0x80, bytes} 门站 0x6f8507ca→memcpy 站 0x6f8507e2→
/// push 0x19 站 0x6f8507f3→`FUN_6f84ca80` 站 0x6f8507f5＝130B 串面（与本 op
/// `sub esp,0xa0` 130B 缓冲对合）；`FUN_6f8504b0` 装载全形精化＝ev25-d 在库
/// raw join 0x10 支装配（{u32,u8 slot,4 dword,u8 count<9 钳,0x2e dword,u32}，
/// 尾 `mov ecx,0x2e; rep movsd`＝184B 定长块拷＋push &[ebp-0xe0]）；E-0341
/// 增补 EV16 事实E16-①：8504b0 零 imm32＝kind 0x10 无 vft 登记入路（触发面
/// 维持未知＝运行期沿留）。E-0341 增
/// 补 EV15 事实E15-① 勘误裁定＝E14-②「三壳三支同宿」读法推翻＝三体分立
/// （procedure_info 权威范围：`FUN_6f8504b0`=[0x6f8504b0,0x6f85054c] 157B 尾
/// `ret 0x14`＝5 栈参／`FUN_6f850550`=[550,5aa] 91B 尾 `ret 0xc`／
/// `FUN_6f8505b0`=[5b0,64c] 157B 孪生模板 `sub esp,0xe0`；kind 0x14 支站
/// 0x6f850590/0x6f850594∈`FUN_6f850550` 体、kind 0x15 支站 0x6f850633/
/// 0x6f850635∈`FUN_6f8505b0` 体＝ev25-d 伪码即 8504b0 全体非截断；EV9 壳表
/// {0x14→850550, 0x15→8505b0} 维持；850550 全 .text 零静态 caller＝触发
/// 通道＝NetProvider 虚派发 slot39（E16-① 静态闭合＝四类 vft {LOOP
/// 0x6fa67484/BNET 0x6fa67580/LTCP 0x6fa67654/基类 0x6fa67760} slot39 ×4；
/// 运行期实例选择归 (vii)）、8505b0 caller 恰 1＝0x6f848ccc∈`FUN_6f848c90`
/// ＝BNET slot40 覆写前置钩（E16-②：门 p1==1∧[node+0xb4] 位 0x1000 清→
/// [provider+0x6A0] 会话 id 域新登记→FUN_6f7925f0 会话表前置→尾调 8505b0））。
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
/// C→Router 倒计时请求，载荷一个 dword（E-0342 J2）。
pub const OP_COUNTDOWN_REQUEST: u8 = 0x20;
/// H→C 聊天（E-0325；cb2 op 0x0f 接收臂体级＝E-0341 增补 EV13 事实E13-②
/// 聊天解析转发 thunk：头 `55 8b ec 6a 00 ff 75 10` 四参 push 0 形→尾 E8
/// 0x6f86082e→`FUN_6f862570`＝EV7 callers 表 join「聊天解析」。E-0341 增补
/// EV14 事实E14-②：862570 体级全闭＝reader 构造 `FUN_6f865b10`＋载荷长门
/// len≤0x100 站 0x6f862642＋param_4 限频支 interval=max(1000, len×1000÷32)
/// →`FUN_6f845120` thiscall [ebx+0x50]（EV6 事实㉟ 限频槽 join，返 0 即弃）
/// →`FUN_6f85dc30` 宿主查找（ECX=0x6fbf1438＝EV31 join）→dst-slot 匹配→
/// 自/宿门→`FUN_6f850830(dst_slot, ptr, len)`＝kind 0x20 聊天消息事件站
/// thiscall [node+0x58]（L781 join 实体化；E-0341 增补 EV15 事实E15-④ 内层
/// 体级＝记录 {u8@0 站 0x6f850849/u16@+1 站 0x6f850854/bytes@+3 memcpy 站
/// 0x6f850869} 栈构建＋ECX 直通（`mov esi,ecx`/`mov ecx,esi`）→push 0x20＋
/// call `FUN_6f84cc40` 站 0x6f85087c＝caller 恰 1 双码闭）→dtor [0x6f952120]＝
/// op 0x0f 转发 thunk 消费端全链闭合）。
pub const OP_CHAT_FROM_HOST: u8 = 0x0F;
/// 客户端 → Router 本地建房请求（E-0342 J1，6f8552f0）。
pub const OP_LOCAL_CREATE_REQUEST: u8 = 0x1D;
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
/// bit0 置齐→850780(1)→c620(7) 全员就绪〕。E-0341 增补 EV14 事实E14-③：
/// wrapper 体形精化＝单参 byte 存本帧再传址（`mov eax,[ebp+8]`/`mov
/// [ebp+0xb],al`/`lea eax,[ebp+0xb]`/push）＝载荷实参非空；writer
/// `FUN_6f83f0d0`＝`movzx eax,[edx]`→`FUN_6f04dfa0` push-byte＝kind 0x18
/// wire 载荷定谳＝[u8 pid]）。
pub const OP_PLAYERLOADED: u8 = 0x08;
/// H→C 空回合帧（`[u16 gap]`，事实⑨ `0x0C` 支；接收臂体级＝E-0341 增补
/// EV11 事实E11-⑥：wire 0x0C/0x48 输入臂 thunk 对 `FUN_6f861800`〔`6A 0C`
/// @0x6f861803→call `FUN_6f8628a0` @0x6f861810〕＝e0325「{0x1e,0x1f} 输入
/// 臂」实体化；`FUN_6f8628a0` 第三 caller 站＝EV12-② wire-op 预分派宿主
/// `FUN_6f861520` case 0x0C·0x48 臂 E8 @0x6f8615c6。E-0341 增补 EV14
/// 事实E14-①：thunk 体 25B 全形＝`push 0x0c`＋`push 0`＋三参直转 call＋
/// `ret 0xc`＝`FUN_6f8628a0` 五参形 {p1,p2,p3,0,kind}＝一体三 kind
/// {0x0c, 0x2a, 0x48}（E10-⑥ 兼抛 kind 0x2a 站 0x6f862c70 同体对合）。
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
/// H→C Router ping（`[u8]`，事实⑩ `0x6f8601c0`；cb2 op 0x14 接收臂体级＝
/// E-0341 增补 EV14 事实E14-① lag 换链 +0x44 {1→7} 写臂：持图旗 test
/// `[eax+0x80],0x100000` 站 0x6f86024f＝置位→跳过链处理（EV22 join）→
/// 索引表 [+0x114]/[+0x118] 换链 walk→`cmp [edi+0x44],1` 站 0x6f860295＋
/// `mov [edi+0x44],7` 站 0x6f86029b＝+0x44 域 {1→7} 写＝E13-② 三写路
/// {862d90 委托/0x13 常量/0x1c 载荷} 扩谱第四写路→尾链 `FUN_6f862510`/
/// `FUN_6f8560f0`。E-0341 增补 EV15 事实E15-②：尾链体级全闭＝862510
/// （EV5 事实㉒ 在库 join 零重证）返 ≠2＝lag 换链成功门（`cmp eax,2; je` 站
/// 0x6f8602b6）→`FUN_6f8560f0`＝成功支发送体（寄存器参形 `mov edi,edx`/
/// `mov ebx,ecx`＝ECX 下发宿主/EDX 载荷指针；发送序 {vft 0x6f973210 存→
/// push 0xf7（68 形）→push 0x2a（6a 形）＝**wire op 0x2a**→push 0→u16(0)→
/// `mov edx,edi`＋call `FUN_6f866b50`＝3B 空转发桩（E-0341 增补 EV16 事实
/// E16-⑧ 勘正＝EDX 载荷指针零消费；op 0x2a wire 终形 [0xf7][0x2a][u16 0]）
/// →6f04ecb0/6f04dc30 借出→
/// `mov ecx,ebx`＋call `FUN_6f1648e0` 经调用方 ECX 下发}＝lag 通知回执面
/// [0xf7][0x2a][u16 0]＋reader 读带字节；8560f0 caller 恰 1＝0x6f8602c1）。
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
/// H→C 起传指令（`[u32 file_idx][u8 slot][u32 offset]`，事实⑧ `0x6f866df0`；
/// cb2 op 0x3e 接收臂体级＝E-0341 增补 EV14 事实E14-① STARTUPLOAD ack 臂
/// （FUN_6f85fd70＝e0325 L142 对合）：[rec+0x248]=帧 u32 新钉站 0x6f85fe7c
/// ＝下片起点 offset 域＝下载记录第四域写＋供者 slot byte 存站 0x6f85fe73
/// ＋首波 8 计数站 0x6f85fe82×`FUN_6f85bdb0` 站 0x6f85fe95 join 复钉＋
/// [rec+0x240]=2 站 0x6f85fe66（E10 kind dword join 复钉）＋fallback
/// `FUN_6f85bec0`）。
pub const OP_UPLOAD_START: u8 = 0x3E;
/// H→C 下载指令（`[u32 file_idx][u8 slot]`，事实⑧ `0x6f866dd0`；cb2 op 0x3f
/// 接收臂体级＝E-0341 增补 EV14 事实E14-① STARTDOWNLOAD ack 臂（FUN_6f85fc50
/// ＝e0325 L143 对合）：[rec+0x240]=4 站 0x6f85fd43（E10 join 复钉落位）＋
/// 完成门 `[rec+0x214]≤[rec+0x23c]`＝已收≥总长→fallback）。
pub const OP_DOWNLOAD_START: u8 = 0x3F;
/// H→C 下载进度 16B 块（未决②→类型身份已闭＝E-0341 增补 EV14 事实E14-①：
/// cb2 op 0x40 接收臂体级＝DistFileProgress kind 0x2c 转发臂（`FUN_6f850320`
/// 载荷转发站 0x6f85fbff＝E10-⑦ join＋typed-free）＋SEH TD 名新钉
/// `.?AUDISTFILEPROGRESS@Net@@` @0x6fb8a958＝载荷对象类型定谳；wire 16B 块
/// 字段结构仍未逐＝「不结构化」维持）。
pub const OP_DOWNLOAD_PROGRESS: u8 = 0x40;
/// C→H MAPCHECK 反向 echo（与 `0x3D` 同构，Router 中段未决②）。
pub const OP_MAPCHECK_ECHO: u8 = 0x41;
/// C→H 地图分片（`[u8 src][u8 dst][u32 idx][u32 crc][u16 len]+data`；cb2 op
/// 0x43 接收臂体级＝E-0341 增补 EV14 事实E14-① 收片臂 e0325 L144 精化：
/// 载荷长门 len≤0x5a2 站 0x6f85e734 字节落位＋完成支 [rec+0x240]=1 站
/// 0x6f85e92c＝回置 idle→crc 门 [rec+0x21c]→`FUN_6f84f7a0` 落盘→
/// `FUN_6f850280`→**码≠1 才写 [rec+0x240]=5 站 0x6f85e9b6**＝「置 5」
/// persist 门控精化＝5 非完成态常态＋体 E8 谱 10 调用＝E10-③ esi 源 join
/// 对合）。
pub const OP_MAPPART: u8 = 0x43;
/// C→H 分片 ACK（`[u8 src][u8 dst][u32 idx][u32 offset]`；cb2 op 0x44 接收
/// 臂体级＝E-0341 增补 EV14 事实E14-① ACK 续发臂：门 `[rec+0x240]==2 ∧
/// [rec+0x244]==帧 src`→供者 `FUN_6f85cb40`→elem≠0→`FUN_6f85bdb0` 站
/// 0x6f85eaca 单次续发＝非 8 计数＋`ret 0xc`）。
pub const OP_MAPPART_ACK: u8 = 0x44;
/// C→H 分片 NOT OK（`[u8 src][u8 dst][u32 idx]`；cb2 op 0x45 接收臂体级＝
/// E-0341 增补 EV14 事实E14-① NOT OK 回退臂＝e0325 L145 对合＋[rec+0x248]=0
/// 清零站 0x6f85eb9a 新钉＝{回 1/清供者/清 offset 三写＋`FUN_6f85bec0` 重
/// 发}＋`ret 0xc`）。
pub const OP_MAPPART_NOTOK: u8 = 0x45;
/// H→C 有 pending 回合帧（`[u16 gap][u16 crc16][data]`，事实⑨ `0x48`；接收
/// 臂体级＝E-0341 增补 EV11 事实E11-⑥：输入臂 thunk `FUN_6f861820`〔`6A 48`
/// @0x6f861823→call `FUN_6f8628a0` @0x6f861830〕，与 0x0C 臂同形对偶；第二
/// 到达路＝EV12-② `FUN_6f861520` case 0x48 臂 E8 @0x6f8615c6 同站。E-0341
/// 增补 EV14 事实E14-①：thunk 体 25B 全形同 0x0C 臂＝8628a0 五参形一体三
/// kind {0x0c,0x2a,0x48}）。
pub const OP_TURN_PENDING: u8 = 0x48;
/// H→C 状态对（未决⑤→0x50 半边已实体化＝E-0341 增补 EV14 事实E14-①：cb2
/// op 0x50 handler＝`FUN_6f8616b0` 直转壳 23B 全形＝push 0＋三参直转
/// `FUN_6f8627c0`（站 0x6f8616be）＋ret 0xc＝E12-② 臂族 join 实体化＝非独
/// 立 handler 体；8627c0 语义臂＝0x100000 持图旗门＋state 过滤 {p4==0→
/// {7,8}, else 10}（E12-② join）。e0325 未决⑤ 0x50 实体化；wire 载荷仍不
/// 结构化）。
pub const OP_STATE_PAIR_50: u8 = 0x50;
/// H→C 状态对（未决⑤→0x51 全闭＝E-0341 增补 EV14 事实E14-① handler＝
/// `FUN_6f862060` 持图旗门转发臂＝持图旗必置门站 0x6f862067＋锁级 0 变体＋
/// `FUN_6f8857f0` thiscall(node+0x10) 站 0x6f8620b7 转发＋[node+0x14] 门站
/// 0x6f8620bc。E-0341 增补 EV15 事实E15-③＝e0325 未决⑤ 0x51 半闭余量收口：
/// 8857f0 体级全闭＝Warden 下行数据承载臂（thiscall ECX=[node+0x10] `ret 8`；
/// [this+4] 模块对象门→`FUN_6f04ea40` blob append 进 [this+0x2c]→vt slot9
/// 取缓冲（站 0x6f88581c e0313 join）→vt slot2 模块消费（站 0x6f885838）→
/// MSVCR120!memmove IAT [0x6f94e46c] 裁剪→[+0x3c] 剩余长→`FUN_6f885270`
/// 成功冲刷 {8852f0,885750,8852a0＝E16-⑦ 三体全闭 {8852f0 24B＝[module+4]
/// slot1 转发＋[+4]=0；885750 26B＝idx 链＋call 885bb0＋xor [esi+0x20],1；
/// 8852a0 61B＝模块表查 8858e0→命中尾转模块 slot0/败 885890}}/
/// `FUN_6f885890` 失败＝"WardenClient.cpp" typed-free 文件/行审计释放
/// [this+0x24]（0x6f1205ce＝**Ordinal_403 thunk 正名**＝E16-⑦ join）；
/// WardenClient RTTI 全链＝TD
/// `.?AVWardenClient@@` @0x6fbb5944→COL 0x6facfec0→静态 vtable 0x6fa68fe8
/// ＝vft store 站恰 2＝构造站恰 1（0x6f885134∈`FUN_6f885120` ctor＝E16-⑥
/// 定谳）＋析构期换装还原站（0x6f8851d9∈`FUN_6f8851b0`＝SEH 析构体＝E15-③
/// 「SEH ctor」勘正成立）＝[session+0x10] 内嵌成员＝**接口 vtable 族嵌入
/// 换装惯用法**（E16-⑥ 新登记＝外层构造体 885120 构造后 [+0x10] 成员 vft
/// 换装外层类型同槽位 vtable：Game 嵌入形 0x6fa67898 TD .?AUGame@NetClient@
/// Net@@ slot7=0x6f859523 adjustor／BNChat 嵌入形 0x6fa5d3a8 TD
/// .?AUBattleNetChat@BattleNet@@ slot7=0x6f7aac43；slot0..6 三形同函数；
/// 885120 构造语境 E8 全集恰 2 {0x6f7a563f∈7a55f0 BattleNetChat ctor,
/// 0x6f857faf∈857f60 Net::NetClient::Game ctor}）；8857f0 caller 恰 2 {0x6f7b662c∈
/// `FUN_6f7b6600` 第二 Warden 装载路, 0x6f8620b7}）。E-0341 增补 EV17 事实
/// E17-①：装载链四体深形＝7b6600→`FUN_6f795510`→`FUN_6f7a8af0` 30B＝栈
/// CDataStore vt slot9（0x6f04dc30）读入＋[obj+0x14] 快照＝真装载动作〔slot6
/// 0x6f0344b0 12B＝[ecx+0x14]==[ecx+0x10] 相等谓词＝E16-⑤「真装载器」标签
/// 机械精化〕；下行字节流由泵 `FUN_6f794ad0` 切 op 帧（04ea40 blob 切片→vt
/// slot9 读入→回调 7b28f0 op 分派器），7b27a0 派发体＋7b8230/7b8390/7b8200
/// 泵臂族同域字段 join（[+0x3fc] state／[+0x41c] 计数）。E-0341 增补 EV18 事实
/// E18-①②③⑤⑥：794ad0 上游装载源头＝`FUN_6f7abce0` 会话泵分派器（唯一 caller
/// 站 0x6f7abe26 双通道闭；switch(param_3){case0→7b8230/case1→794ad0(param_5=
/// 7b28f0)/case2→7b8390/case3→7b8200}＝E17-② 泵臂 case 号正主）；7b28f0 57 case
/// ↔57 臂全枚举（E8 57 站 stride 0x17 全同；case 0x5e→7b6600 挂装载链，全 .text
/// 零直调＝回调唯一入路）；7b27a0 唯一派发目标＝`FUN_6f7a1640` Warden 上行记录
/// 发送体（480B；栈 CDataStoreCache<1460>＋04dc30 slot9＋6f1648e0 发送尾＝与
/// 795510 下行装载对偶）；885560＝`"%02x"`×16B→`".mod"` 模块文件名构造器（
/// 唯一双消费方＝standalone vft slot1/8855b0 查模块＋置 `[edi+0x44]=1` 与
/// slot2/885510 vt slot9 上报）；885370＝Warden 模块变换链（Ordinal_401/403＋
/// 8aec00 RC4 KSA/885620 RC4 PRGA＋7bfff0 RSA-2048 `'SIGN'` 验签〔E19-③ 勘正
/// 精化 E18-⑤ S-box 措辞：`&DAT_6fa68ec0` 为 0x100B 模数、`&DAT_6fa68ebc=
/// 0x10001` 为公钥指数 e=65537〕＋vt slot12＋885910 反射式内存 PE 装载器＋
/// 8858e0）。E-0341 增补 EV19 事实E19-①②③⑤⑥⑦：7abce0 上游注册链静态全贯通
/// ＝`FUN_6f7ad060`（1308B 非连续 `BnetConnect` 工作线程，`push 0x6f7abce0;
/// call 0x6f164970` 端口 6112=`0x17e0`；`ChatConnUser` vft 0x6fa5d314）←唯一
/// 引用站 0x6f7b0036∈`FUN_6f7afd40`（928B 启 `"BnetConnect"` 线程）；7abce0
/// 四伴生原语 `{7afb30,7922e0,794840(ret 0xc 桶锁 +0x20),7b87e0}` 全闭；slot36
/// 体 `FUN_6f84fd80`（373B `ret 0xc` 3 栈参＝NetProvider 会话挂断/清理体）全闭；
/// `CDataStoreCache<1460>` `{2522a0,2521a0}` E-0319 Q8B-EV5 G8 零重证 join 收口；
/// 7b28f0 其余 56 臂全量体级深读（11566B，连 0x5e 全 57 臂闭合；57/57 唯一
/// caller 在 7b28f0 内；除 0x00 外 56/56 首阶解码器全落 0x6f795–798 带；互斥
/// 七族 2+1+7+5+3+8+30=56，含 0x44 八子臂与 0x50..56 认证握手状态机 `7b0310`/
/// `7b0300`）。E-0341 增补 EV20 事实E20-②⑤：0x44 八子臂全连续 1586B＋8/8
/// 唯一 caller 全落 7b5910 体内（case2 `7b8480` 570B 3 段 NC 五 4CC
/// {URL,MAP,TYPE,DESC,LADR} 地图偏好元数据；case4/7/8/9 ANONPROFILE_*/ICONDATA
/// 档案赛程图标）；7b28f0 其余 55 首阶解码器全连续 9980B＝连 0x5e 全 56/56
/// 覆盖＋56/56 唯一 caller 定理（统一骨架：55/55 建 CDataStore vft=0x6f95211c
/// 尾清 04de90、54/55 各含恰 1 站 vt slot6 门 0344b0＝[+0x14]==[+0x10]（绝对
/// ff 15 [0x6f952134] 或寄存 ff /2 disp8=0x18 两形）唯 0x4d 委托 798260 尾跳
/// 同槽）；WardenClient slots[8..12] 双子类静闭＝上行 W3GS 帧对偶本行下行对：
/// slot8 Game 嵌入形 8655a0 写 W3GS [0xF7][0x52][u16 len+4][blob]（0x100000
/// 持图门）／BNChat 7bca90→7a2d20 写 BNCS [0xFF][0x5E]，slot12 解压变换体
/// {865790,7bcb10}→FUN_6f887950＝zlib uncompress（E-0092/e92c join，全 .text
/// E8 恰 3 站 {7bbe33,7bcb1f,86579f}）。E-0341 增补 EV21 事实E21-①..⑥：
/// 0x6f7bbe33 宿主＝`FUN_6f7bbd70`（244B 压缩 blob 读器＝zlib 第三消费者，
/// callers 恰 5＝case2 五 FourCC 解码器 {794ec0,794fb0,7950a0,795190,795410}
/// →全 .text 三消费者 {7bbd70,7bcb10,865790} 归属收口）；0x44 内层六件勘误＝
/// `55 8B EC` 函数体非数组（动态数组读模板六实例 {78c990,78ca40,78caf0,78cba0,
/// 78ccd0,78cc50}，五 RTTI 名 `ANONPROFILE_CLAN{LADDER,RACE}/{LADDER,RACE}/
/// ICONDATA`）＋五 FourCC 解码器＝压缩字段读模板（内层走码器 {794c80 DESC,
/// 794d10 LADR,794da0 MAP,794e30 TYPE,78ec00 URL}，释放行 `0x1824`／URL
/// `0x183c`）＋`7a8a10` 137B/`7aa960` 17B `{ptr,len}→04e350` 写壳；`160bf0`
/// DNS 线程体 709B（`WS2_32!#52=gethostbyname` FF15 站 0x6f160d51＋Storm!
/// #569/#501＋`SetEvent([+0x54c])`）＋`1620a0` 池插入 140B（callers 3
/// {160860,1630e0,166640}）＋I/O 双模式定谳（`[+0x618]!=0` cmov 选 IOCP 泵
/// 161d40→161bf0 vs 100ms 轮询 165d40）＋`NetProviderBNET::slot3`(8473d0)
/// 纯虚表双通道负＋`_beginthreadex` 全谱 8 站／`157530` 包装 5 站。E-0341 增补
/// EV22 事实E22-①：slot3 双通道负收口＝静态全链贯通（E21-⑤ Pending 撤销＝静态面
/// 已闭，运行期触发序归他机）——唯一静态 UI 站 `FUN_6f83fa50`（27B getter(0xe)→
/// FF 52 0C 站 0x6f83fa66；全 .text 44 站 getter 普查唯一 [+0xc] 虚调站）唯一
/// E8 caller 0x6f30e7ea∈`FUN_6f30e610`；slot3 本体 97B（[+0x698] 门→[+0x69c]
/// 布防→`847560`＋`791300`／else `850240(5)`）；孪生收口＝E-0338 未决⑥⑦闭
/// （`30d5c0` StartGame 臂辅助体 getter(0xd) latch 门 je rel32 @0x6f30d5da→
/// `83fa30` 无门死代码变体三通道零引用→`84ed30` 组件 vt slot12 尾跳与 `852150`
/// slot13 孪生；Ghidra 伪码归属伪影第三起＝字节面权威两体分立）＋`840560` 排歧
/// ＝slot24 getter 非 slot3；E22-⑤ W30 精化④裁定＝URL idx0 走码器 `78ec00`
/// （体界 4×04dcb0(0x104)）成立、EV21 原文 `794c80` 标签勘误不回改（本 doc
/// 上面按精化标签登记）。0x50/0x51「状态对」
/// 正名＝**Warden 下行数据承载对**（H→C 0x50 wrap [u32][u32]→Client 0x51 臂
/// →WardenClient blob append/vt 消费/裁剪/冲刷链）；wire 载荷 [u32][u32]
/// e0325 L169 维持）。
pub const OP_STATE_PAIR_51: u8 = 0x51;

/// 地图分片数据上限（`0x5a2`，发送/Client 收/Router 收三处独立门，事实⑧；
/// Client 收门字节落位＝E-0341 增补 EV14 事实E14-① op 0x43 收片臂 `cmp
/// ebx,0x5a2; ja` 站 0x6f85e734）。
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
/// 首波在途分片数（`mov [ebp+8],8` 循环，事实⑧；op 0x3e 臂站 0x6f85fe82
/// `c7 45 08 08 00 00 00`＝E-0341 增补 EV14 事实E14-① join 复钉）。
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
