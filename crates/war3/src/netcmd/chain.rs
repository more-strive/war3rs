//! 命令记录链与出站缓冲（输入与命令域窗口·队列刀：E-0210 事实④+刀G ×
//! E-0219 事实①+定谳①② × E-0231 事实D 消费）。
//!
//! 「玩家操作→命令码→网络序→对局消费」链的队列侧数据模型：
//! - [`CommandOutbox`]：发送原语 `FUN_6f30f1b0` 的产品面——turn 门/数据量门
//!   （0x400 上限）后才入缓冲；每条带序号/来源/发射路径与结构化拒绝原因。
//! - [`CommandRecordChain`]：记录链 `[env+0xf40]` 的产品面——FIFO 记录
//!   （帧文法/批次文法=E-0219 定谳①②，单源复用 [`crate::replay`]）步进
//!   泵 [`CommandPump`]，并按 `FUN_6f310c80` 回合计量累计
//!   （槽 0→[env+0x1c68]+=1；泵返回消费字节数→玩家域 +0x284 累加；
//!   mode!=0→[env+0x2258]=(prev*7+消费)>>3）。
//! - **命令缓冲信用**：E-0231 事实D turn 环 `FUN_6f310f20 补 [env+0x284] 至
//!   ≥0x19` 的供给侧=本链单步的泵消费字节数（槽 0 记录域=env+0x284，
//!   E-0213 面三/E-0231 别名定谳）。[`CommandRecordChain::command_chain_step`]
//!   的形状与 `tick_runtime::WorldTickHost::command_chain_step -> Option<i32>`
//!   钩位对合（适配归集成窗，本刀零依赖）。
//!
//! 边界（勿越，台账 U 项）：
//! - U3 出站→记录链的单机环回接线未证：`flush_frame` 为宿主显式装配面，
//!   不自动回流；
//! - U4 `+0x225c` 冲销式/本机回合收尾带四体=只记触发次数不实现行为；
//!   ~~`+0x2e0` 预算耗尽式~~（**预算支已落码 2026-11-16**：e2219f raw 伪码
//!   逐行转录——`budget'=max(consumed,budget)−consumed`，归零→
//!   `FUN_6f30b460(param_2,0)` SaveComplete 站请求（帧尾站路由=world_entry
//!   排空面），见 [`ChainMetering::save_budget_02e0_draft`]）；
//! - U5 `FUN_6f310f20` 单次调用步进的记录数未证（e0219 u5）——本模型以
//!   「一步一记录」承载；
//! - U6 发送门 `+0x278>2` 方向勘误候选仍归 camstate 归属窗：本模块消费
//!   raw 形（[`crate::camstate::send_gate_proceeds`]）并注记，不裁决。
//!
//! # 记录流分发（waitworld→live 闭合刀，e0231n 取证班廿一消费）
//!
//! 非 0x1e/0x1f 帧不再「记账即出」：走查体 `FUN_6f3098d0` 的分发面产品化——
//! 跳表 `0x6f30acd0`（frame-1 索引）判定站请求，段 B（0x10/0x15/0x1b 专属，
//! 门 `[env+EDI*0x304+0x278]`，`EDI=泵旗?[env+0x610]:0`）产 latch 与 tag
//! 审计，kind=载荷首 dword（不足 4 字节=ParseError 形，[`ChainEventOutcome`]）。
//! 站体执行=world_entry 帧尾排空（两段式：本模块只产事件+审计，不写会话）。

use std::collections::BTreeMap;

use super::*;

// ===== 出站缓冲（发送原语 FUN_6f30f1b0 的队列侧产品面） =====

/// 出站缓冲单条命令（子码+载荷+审计四元组：序号/来源/路径/锚）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutboundEntry {
    /// 缓冲内序号（1 起，单调；审计面——原版发送侧无逐命令序号域在档，
    /// [env+0x1c68] 回合计数在记录链侧承载）。
    pub seq: u32,
    pub subcode: u8,
    /// 命令名（`netcmd::COMMANDS` 行单一源）。
    pub name: &'static str,
    /// 命令码 dword（`netcmd::code`）。
    pub code: u32,
    /// wire 载荷（`netcmd::encode_payload`；Pause/Unpause 等零载荷族=空）。
    pub payload: Vec<u8>,
    /// 输入来源标签（`game_input` 侧来源域字符串化；netcmd 不反向依赖
    /// 输入模块——命令域自洽）。
    pub origin: &'static str,
    /// 发射路径注记（如「切换钮 FUN_6f3a53b0 暂停支」）。
    pub path: &'static str,
    /// 发送核 VA（`FN_SEND_PAUSE`/`FN_SEND_UNPAUSE` 等；camstate 单一源由
    /// 调用方转录）。
    pub send_core_va: u32,
}

/// 发送门读数（FUN_6f30f1b0 raw 三条件，宿主显式供给——引擎外域）：
/// `slot_match`（本人槽门）∧ `state_record>2`（玩家记录 +0x278 域 raw 方向）
/// ∧ `queried_nonempty`（vt+0x24 查询量非零）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SendGateReadings {
    pub slot_match: bool,
    /// 玩家记录 `+0x278` 值（GAME_STATE 语义，netsession 定谳：≥3=对局带）。
    pub state_record: u32,
    pub queried_nonempty: bool,
}

impl SendGateReadings {
    /// 对局带开门读数（GAME_STATE=PLAYING〔4，`worldclock::STATE_PLAYING`
    /// 同值〕；测试/调用方便捷常量，真实读数由宿主供给）。
    pub const OPEN: SendGateReadings = SendGateReadings {
        slot_match: true,
        state_record: crate::worldclock::STATE_PLAYING as u32,
        queried_nonempty: true,
    };
}

/// 出站拒绝原因（结构化；对应 FUN_6f30f1b0 门面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutboxReject {
    /// 子码不在 70 码表（未在库命令不造——结构化 Unsupported）。
    UnsupportedSubcode(u8),
    /// turn 门：`+0x278<=2`（未进对局带；raw 形方向，U6 勘误候选注记）。
    TurnGateNotOpen { state_record: u32 },
    /// 本人槽门断。
    SlotMismatch,
    /// vt+0x24 查询量为零。
    QueriedEmpty,
    /// 数据量门：累计命令流字节将越 0x400 上限（判定阈值 0x3ff）。
    /// 计量面=子码+载荷字节（帧/批次头不计）——原版计量边界未逐句，模型注记。
    BudgetExceeded {
        buffered: u32,
        limit: u32,
        need: u32,
    },
}

/// 出站缓冲事件（journal 行）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutboxEvent {
    Enqueued {
        seq: u32,
        subcode: u8,
        name: &'static str,
    },
    Rejected {
        attempt: u32,
        subcode: u8,
        reason: OutboxReject,
    },
}

/// 出站缓冲（FUN_6f30f1b0：门过→追加；FIFO；满拒不覆盖）。
#[derive(Debug, Default)]
pub struct CommandOutbox {
    entries: Vec<OutboundEntry>,
    /// 已缓冲命令流字节（子码+载荷累计）。
    bytes: u32,
    seq: u32,
    journal: Vec<OutboxEvent>,
}

impl CommandOutbox {
    pub fn new() -> Self {
        Self::default()
    }

    /// 已缓冲条数。
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// 已缓冲命令流字节。
    pub fn buffered_bytes(&self) -> u32 {
        self.bytes
    }

    /// 队列快照（保序）。
    pub fn entries(&self) -> &[OutboundEntry] {
        &self.entries
    }

    /// journal 快照（保序）。
    pub fn journal(&self) -> &[OutboxEvent] {
        &self.journal
    }

    /// 发送门三条件（raw 形转录，`crate::camstate::send_gate_proceeds` 同式；
    /// U6 勘误候选归 camstate 归属窗）。
    fn gate_proceeds(r: &SendGateReadings) -> bool {
        crate::camstate::send_gate_proceeds(r.slot_match, r.state_record, r.queried_nonempty)
    }

    /// 入队一条命令（FUN_6f30f1b0 门序：码表→发送门→数据量门→追加）。
    pub fn enqueue(
        &mut self,
        subcode: u8,
        payload: &[u8],
        origin: &'static str,
        path: &'static str,
        send_core_va: u32,
        readings: &SendGateReadings,
    ) -> Result<OutboundEntry, OutboxReject> {
        let attempt = self.seq + 1;
        let reason_of = |r: &SendGateReadings| {
            if !r.slot_match {
                OutboxReject::SlotMismatch
            } else if r.state_record <= 2 {
                OutboxReject::TurnGateNotOpen {
                    state_record: r.state_record,
                }
            } else {
                OutboxReject::QueriedEmpty
            }
        };
        let Some(name) = command_name(subcode) else {
            self.journal.push(OutboxEvent::Rejected {
                attempt,
                subcode,
                reason: OutboxReject::UnsupportedSubcode(subcode),
            });
            return Err(OutboxReject::UnsupportedSubcode(subcode));
        };
        if !Self::gate_proceeds(readings) {
            let reason = reason_of(readings);
            self.journal.push(OutboxEvent::Rejected {
                attempt,
                subcode,
                reason,
            });
            return Err(reason);
        }
        let need = 1 + payload.len() as u32;
        let limit = SEND_LIMIT_BYTES;
        if self.bytes.saturating_add(need) > limit {
            let reason = OutboxReject::BudgetExceeded {
                buffered: self.bytes,
                limit,
                need,
            };
            self.journal.push(OutboxEvent::Rejected {
                attempt,
                subcode,
                reason,
            });
            return Err(reason);
        }
        self.seq += 1;
        let entry = OutboundEntry {
            seq: self.seq,
            subcode,
            name,
            code: code(subcode),
            payload: payload.to_vec(),
            origin,
            path,
            send_core_va,
        };
        self.bytes += need;
        self.entries.push(entry.clone());
        self.journal.push(OutboxEvent::Enqueued {
            seq: entry.seq,
            subcode,
            name,
        });
        Ok(entry)
    }

    /// 装配为一条链记录（E-0219 定谳①② 写序，[`crate::replay`] 同文法：
    /// 批次 `[发送者键][len u16 LE][命令流]` 装进帧 `[frame][N u16][批次]`；
    /// 多条命令=单批命令流拼接，序=FIFO）。
    ///
    /// **U3**：出站→记录链的单机环回接线未证——本方法为宿主显式装配面
    /// （不自动回流）；`slot`/`pump_flag`/`sender_key` 由宿主按来源供给。
    pub fn flush_frame(
        &mut self,
        frame: u8,
        sender_key: u8,
        slot: u8,
        pump_flag: bool,
    ) -> Option<ChainRecord> {
        if frame != crate::replay::SUBCODE_TIME_EVENT && frame != crate::replay::SUBCODE_TIME_SLOT {
            return None; // 帧文法唯 0x1e/0x1f 定谳（UnprovenFrame 同式拒绝）
        }
        if self.entries.is_empty() {
            return None;
        }
        let mut stream = Vec::new();
        for e in &self.entries {
            stream.push(e.subcode);
            stream.extend_from_slice(&e.payload);
        }
        let len = u16::try_from(stream.len()).ok()?;
        let mut payload = Vec::with_capacity(3 + stream.len());
        payload.push(sender_key);
        payload.extend_from_slice(&len.to_le_bytes());
        payload.extend_from_slice(&stream);
        self.entries.clear();
        self.bytes = 0;
        Some(ChainRecord::new(frame, payload, slot, pump_flag))
    }
}

// ===== 记录链（[env+0xf40] 记录族 + FUN_6f310c80 回合计量） =====

/// 链记录（E-0219 事实① 记录对象 `{+8 数据,+0xc 长,+0x14 slot,+0x15 泵旗标}`；
/// `+0x14` 分发字节 clamp 见 [`ChainRecord::new`]）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChainRecord {
    /// 帧子码（0x1e=单条断链/0x1f=续链；mode 源=泵驱动对 case 表）。
    pub frame: u8,
    /// 记录体（载荷）——内含批次链（每批 `[发送者键][len u16][命令流]`）。
    pub data: Vec<u8>,
    /// 记录 `+0x14` slot（入链时按 `upstream_record::normalize_slot` 归一）。
    pub slot: u8,
    /// 记录 `+0x15` 泵旗标（A 段：非零→泵 param_2 取本机槽，否则 0）。
    pub pump_flag: bool,
    /// 诊断记录和 0x15 的显式槽位旗。完整 0x10 从描述符 +0xb4 读取。
    pub event_flags: u32,
}

/// 分发字节 clamp 目标（走查体 `record+0x14 >= 0x40 → 0x32`，e0231n）。
pub const DISPATCH_CLAMP: u8 = 0x32;
/// 本机槽 1 选择位（E-0342 I2；沿用诊断记录的常量名）。
pub const EVENT_FLAG_PARSED: u32 = 0x1_00;
/// GameStart 事件类键（包装 FUN_6f2f7a40 写入；E-0212 raw j/E-0229 消费链）。
pub const EVENT_KEY_START: u32 = 0x4009_007e;
/// GameReady 事件类键（包装 FUN_6f2f7850 写入）。
pub const EVENT_KEY_READY: u32 = 0x4009_007f;

impl ChainRecord {
    /// 入链构造（slot 归一：`>0x3f → 0x32`，E-0219 事实①/E-0210 刀G）；
    /// 分发字节 clamp：`frame >= 0x40 → 0x32`（FUN_6f3098d0 走查前归一，
    /// e0231n）。
    pub fn new(frame: u8, data: Vec<u8>, slot: u8, pump_flag: bool) -> Self {
        ChainRecord {
            frame: if frame >= 0x40 { DISPATCH_CLAMP } else { frame },
            data,
            slot: upstream_record::normalize_slot(slot),
            pump_flag,
            event_flags: 0,
        }
    }

    /// 附显式槽位旗（0x100 选择槽 1）。
    pub fn with_event_flags(mut self, flags: u32) -> Self {
        self.event_flags = flags;
        self
    }

    /// 录像装载帧 → 链记录（E-0219 定谳① 装载锚：FUN_6f30b940 装链形
    /// `(slot_norm(子码, 上限 0xff), buf, N, size, 0)`——**装链首参=子码
    /// 归一值**、**第 5 参实参 0**；E-0210 刀G A 段：记录 `{+8 数据, +0xc
    /// 长=N, +0x14 slot, +0x15 泵旗标}`，`uVar5 = +0x15!=0 ? [env+0x610] :
    /// 0` = 泵 param_2 唯一二源 → 装载态 `+0x15==0` ⇒ 泵槽 0（门控带）。
    /// 本构造即 [`Self::new`]`(subcode, payload, subcode, false)` 的语义
    /// 具名形；`+0x15` 的文件装载路径写方未证（u3 域），录像态他槽路由
    /// （如 [env+0x610] latch 后的非零槽）由调用方以
    /// [`Self::new`] 显式承载，不在此猜。
    pub fn from_replay_frame(subcode: u8, payload: &[u8]) -> Self {
        Self::new(subcode, payload.to_vec(), subcode, false)
    }

    /// 泵驱动 mode（PUMP_DRIVE_CASES：0x1e→0 / 0x1f→1；他子码=None）。
    pub fn mode(&self) -> Option<u8> {
        pump_drive_mode(self.frame)
    }
}

/// 分发站请求（跳表 `0x6f30acd0` 四行在档：类名+宿主包装+回调；站体=
/// world_entry 帧尾路由）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChainStation {
    /// 0x10 CNetEventGameCreate（cb 0x6f3107d0，join full）/0x15 CNetEventGameJoin
    /// （cb 0x6f310870，join !full）→ GAME_STATE_JOINED。
    Join { full: bool },
    /// 0x1b CNetEventGameStart（cb 0x6f310990）→ 状态 3；类键 0x4009007e =
    /// 世界启动真输入（FUN_6f2848d0）。
    State3,
    /// 0x1c CNetEventGameReady（cb 0x6f310900）→ GAME_STATE_PLAYING（走时门开）。
    /// 原版生产上游＝NetClient 全员装载链（E-0342 增补 D：`6f859e60` 全员
    /// `[rec+0x80]&1`→`6f850780`→EvtSched 槽 0x18→`6f30b8c0`→`6f30b940(0x1c)`；
    /// 非 `env+0x614` 流路）。误配：<4B=ParseError 不回调；kind!=1 不写状态。
    State4,
}

/// 帧→站（仅四站帧在档定名；余帧=Unsupported）。
pub fn station_of(frame: u8) -> Option<ChainStation> {
    match frame {
        0x10 => Some(ChainStation::Join { full: true }),
        0x15 => Some(ChainStation::Join { full: false }),
        0x1b => Some(ChainStation::State3),
        0x1c => Some(ChainStation::State4),
        _ => None,
    }
}

/// 帧→事件类名（跳表块内类键串；仅四站帧类名已登记，余帧=None 不猜）。
pub fn frame_class(frame: u8) -> Option<&'static str> {
    match frame {
        0x10 => Some("CNetEventGameCreate"),
        0x15 => Some("CNetEventGameJoin"),
        0x1b => Some("CNetEventGameStart"),
        0x1c => Some("CNetEventGameReady"),
        _ => None,
    }
}

/// 帧→事件类键（0x1b/0x1c 在档；余帧未登记）。
pub fn event_key(frame: u8) -> Option<u32> {
    match frame {
        0x1b => Some(EVENT_KEY_START),
        0x1c => Some(EVENT_KEY_READY),
        _ => None,
    }
}

/// 段 B 执行审计（0x10/0x15/0x1b 专属；门 `[env+EDI*0x304+0x278]`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChainSegmentB {
    /// `EDI == [env+0x610]`（`EDI=泵旗?本机槽:0`），latch 后非泵记录不再进段 B。
    pub executed: bool,
    /// 门读数（`[env+EDI*0x304+0x278]`；槽不在读数内=0）。
    pub gate_state: u32,
    /// 门开（0x10/0x15：`<1`；0x1b：`==1`）。
    pub gate_open: bool,
    /// 0x10 tag 判定 `[env+0x1c74]`（NONE/POOL→0 否则 1；None=tag 未观测）。
    pub tag_alive: Option<u8>,
    /// 槽位旗 0x100 置位 → `[env+0x610]=1`（0x6f309c07）。
    pub latched: bool,
}

/// 分发事件结果（站请求/未建模/解析失败三形）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChainEventOutcome {
    /// 站请求（帧尾路由）。
    Station(ChainStation),
    /// 站体未建模（在库仅跳表地址）——结构化 Unsupported。
    Unsupported,
    /// 载荷截断或 typed 字段越限（FUN_6f310e40，不回调）。
    ParseError { len: usize },
}

/// 一条分发事件（走查体产品面；`kind`=载荷首 dword，类键见 [`event_key`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChainEvent {
    pub frame: u8,
    pub class: Option<&'static str>,
    pub event_key: Option<u32>,
    pub record_slot: u8,
    /// 分发泵槽（包装 `+0x10`；段 B latch 当轮改 1）。
    pub pump_slot: u8,
    /// 载荷首 dword（LE；None=不足 4 字节）。
    pub kind: Option<u32>,
    pub event_flags: u32,
    pub outcome: ChainEventOutcome,
    pub segment_b: Option<ChainSegmentB>,
}

/// 完整 GameCreate 派发到 6f3107d0 所需的入座字段。
#[derive(Debug)]
pub(crate) struct GameCreateJoin {
    pub pid: u8,
    pub descriptor: [u32; crate::netsession::DESCRIPTOR_DWORDS],
}

/// 分发门读数（显式输入；`slot_states[slot]`=`[env+slot*0x304+0x278]`）。
#[derive(Debug, Clone, Copy, Default)]
pub struct ChainDispatchEnv<'a> {
    pub slot_states: &'a [u32],
    /// 状态 tag `[env+0x2288]`（None=未观测；0x10 段 B tag 分支审计用）。
    pub state_tag: Option<u32>,
}

/// 回合计量域（FUN_6f310c80，e2219f 全文+E-0210 刀G 定谳）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChainMetering {
    /// `[env+0x1c68]` 回合计数（泵槽 0 每记录 +1；作 CNetEvent 构造第 6 参
    /// 与 "NET_COMMAND_SAVE" 日志域）。
    pub round_count: u32,
    /// `[env+0x2258]` 折叠哈希（mode!=0：先算加权和再整除 8，
    /// `(prev*7+consumed)>>3`，`turn_metering::fold_step` 单源）。
    pub fold_hash: u32,
    /// 玩家域 `+0x284` 消费字节数累加（`param_2*0x304` 记录带；键=泵槽位）。
    /// 槽 0 记录域即 env+0x284=时钟泵命令缓冲（E-0231 别名定谳）——
    /// **命令缓冲信用域**。
    pub consumed_by_slot: BTreeMap<u8, u64>,
    /// 本机回合收尾带触发计数（槽==本机槽 ∧ mode!=0 → FUN_6f3023c0 等
    /// 四体；体语义未证 U4——只记次数不实现）。
    pub local_turn_tail_fires: u32,
    /// 存档预算**帧内草稿**（记录 `[slot+0x2e0]`；E-0231 事实F +0x2e0=
    /// 存档超时预算 ms）。持久源=`SessionRecord::save_budget_02e0` 单域——
    /// 本域为帧内草稿（刀8 双副本审计先例：持久源 vs 帧内草稿分立）：
    /// 帧头 [`CommandRecordChain::sync_save_budget`] 自持久源同步入，
    /// 帧尾调用方经 [`CommandRecordChain::save_budget_after`] 读回**显式
    /// 写回**后净值才生效；写回序=观察者排空（Save 臂布防）**之前**，帧内
    /// 新布防值不被草稿覆盖。负值=非引擎形（站写入域恒 8000>0），预算支
    /// 不进。
    pub save_budget_02e0_draft: i32,
    /// 预算归零 SaveComplete 站请求（FUN_6f30b460(param_2,0) 的 param_2
    /// 槽位序=触发序；帧尾 [`CommandRecordChain::take_save_completions`]
    /// 排空后站路由——观察者 pending 同款两段式，站体调用=world_entry）。
    save_completions: Vec<u8>,
}

impl ChainMetering {
    /// 槽位命令缓冲信用读数（只读审计面，2026-11-16）：槽 0 记录域=
    /// env+0x284 时钟泵命令缓冲（E-0231 别名定谳）——`GameTick` 信用审计
    /// 入口；空槽=0。
    pub fn credit_of(&self, slot: u8) -> u64 {
        self.consumed_by_slot.get(&slot).copied().unwrap_or(0)
    }
}

/// 单步报告（FUN_6f310f20 一步的产品面：一步一记录承载，U5）。
#[derive(Debug, Clone, PartialEq)]
pub struct ChainStepReport {
    pub frame: u8,
    /// 记录 slot（归一后）。
    pub record_slot: u8,
    /// 泵 param_2（pump_flag? 本机槽 : 0）。
    pub pump_slot: u8,
    /// 本记录泵消费字节数（FUN_6f3086a0 返回值模型面）。
    pub consumed: usize,
    /// 是否推进回合计数（pump_slot==0）。
    pub round_bumped: bool,
    /// 槽 0 信用增量（pump_slot==0 ? consumed : 0）。
    pub local_credit: u64,
    /// 本步泵事件（批次序）。
    pub events: Vec<DispatchEvent>,
    /// 批次终止原因（最后一批；空载荷记录=None）。
    pub stop: Option<StreamStop>,
    /// 预算支后存档预算草稿（本步未进预算支=入帧草稿原值；审计面）。
    pub save_budget_after: i32,
    /// 本步预算归零→SaveComplete 站请求已入 pending（FUN_6f30b460
    /// 触发锚；站体调用=帧尾 world_entry 排空面）。
    pub save_complete_fired: bool,
    /// 本步分发事件（非泵帧；None=0x1e/0x1f 泵帧或未产事件）。
    pub chain_event: Option<ChainEvent>,
}

/// 命令记录链（FIFO；步进=泵+计量+分发+journal）。
#[derive(Debug, Default)]
pub struct CommandRecordChain {
    records: Vec<ChainRecord>,
    metering: ChainMetering,
    journal: Vec<ChainStepReport>,
    /// 待路由分发事件（帧尾 `take_events`；保序）。
    events: Vec<(ChainEvent, Option<Box<GameCreateJoin>>)>,
    /// 分发事件全量 journal（审计）。
    event_journal: Vec<ChainEvent>,
    /// `[env+0x610]` latch 现值（0=未在局；0x10/0x15 段 B 置 1）。
    latch_0610: i32,
    /// latch 排空待办（帧尾写会话语义域）。
    latch_pending: Option<i32>,
}

/// turn 粒度（E-0231 事实D：补至 ≥0x19，25ms/turn）。
pub const TURN_MS: i64 = 0x19;

impl CommandRecordChain {
    pub fn new() -> Self {
        Self::default()
    }

    /// 待步进记录数。
    pub fn len(&self) -> usize {
        self.records.len()
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// 计量域快照。
    pub fn metering(&self) -> &ChainMetering {
        &self.metering
    }

    /// journal 快照（步进序）。
    pub fn journal(&self) -> &[ChainStepReport] {
        &self.journal
    }

    /// 预算草稿帧头同步（持久源 `SessionRecord::save_budget_02e0` → 计量域
    /// 帧内草稿；调用方=world_entry frame 头，每帧一次——上帧草稿整体作废
    /// 重同步，防草稿漂移）。
    pub fn sync_save_budget(&mut self, budget_02e0: i32) {
        self.metering.save_budget_02e0_draft = budget_02e0;
    }

    /// 预算支后草稿读回（帧尾调用方写回持久源；跨帧净值以写回为准）。
    pub fn save_budget_after(&self) -> i32 {
        self.metering.save_budget_02e0_draft
    }

    /// 帧尾排空 SaveComplete 站请求（FUN_6f30b460(param_2,0) 的 param_2
    /// 槽位序=触发序；排空后 pending 清零）。
    pub fn take_save_completions(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.metering.save_completions)
    }

    /// 帧尾排空分发事件（FUN_6f3098d0 跳表象产品面；world_entry 路由站体）。
    pub fn take_events(&mut self) -> Vec<ChainEvent> {
        self.take_routed_events()
            .into_iter()
            .map(|(event, _)| event)
            .collect()
    }

    pub(crate) fn take_routed_events(&mut self) -> Vec<(ChainEvent, Option<Box<GameCreateJoin>>)> {
        std::mem::take(&mut self.events)
    }

    /// 分发事件 journal（全量审计，保序）。
    pub fn event_journal(&self) -> &[ChainEvent] {
        &self.event_journal
    }

    /// `[env+0x610]` latch 现值。
    pub fn latch_0610(&self) -> i32 {
        self.latch_0610
    }

    /// latch 排空（Some=本帧新 latch；world_entry 写会话槽位与 Live 门读数）。
    pub fn take_latch_0610(&mut self) -> Option<i32> {
        self.latch_pending.take()
    }

    /// 待步进快照（保序）。
    pub fn records(&self) -> &[ChainRecord] {
        &self.records
    }

    /// 入链（尾部；slot 归一由 [`ChainRecord::new`] 承载）。
    pub fn push(&mut self, record: ChainRecord) {
        self.records.insert(0, record);
    }

    /// 从一条泵结果推导消费字节数（FUN_6f3086a0 返回值模型面：流游标推进量
    /// =每事件 `1+payload_min_size` + DefaultExit 的缺席子码字节）。
    fn consumed_of(events: &[DispatchEvent], stop: &Option<StreamStop>) -> usize {
        let mut n = 0usize;
        for ev in events {
            let sub = match ev {
                DispatchEvent::Fired(d) => d.subcode,
                DispatchEvent::Suppressed { subcode, .. } => *subcode,
            };
            n += 1 + payload_min_size(sub);
        }
        if matches!(stop, Some(StreamStop::DefaultExit(_))) {
            n += 1;
        }
        n
    }

    /// 分发事件产品化（走查体 `FUN_6f3098d0` 单记录形态）：段 B 门/latch/tag
    /// 审计 + 跳表站判定 + kind 取载荷首 dword；事件入 pending+journal。
    fn dispatch_event(
        &mut self,
        record: &ChainRecord,
        local_slot: u8,
        env: &ChainDispatchEnv<'_>,
    ) -> ChainEvent {
        // 四字节 0x10 是现有诊断入口的 kind，完整记录使用 typed 读器。
        let typed_create = record.frame == 0x10 && record.data.len() != 4;
        let create = if typed_create {
            crate::replay::GameCreateBody::read(&record.data)
        } else {
            None
        };
        let kind = create.as_ref().map(|body| body.kind).or_else(|| {
            let bytes = record.data.get(..4)?;
            Some(u32::from_le_bytes(bytes.try_into().ok()?))
        });
        let event_flags = match &create {
            Some(body) => body.flags,
            None if typed_create => 0,
            None => record.event_flags,
        };
        let parse_ok = kind.is_some() && (!typed_create || create.is_some());
        let edi = if record.pump_flag { local_slot } else { 0 };
        let mut segment_b = None;
        if matches!(record.frame, 0x10 | 0x15 | 0x1b) {
            let executed = edi == self.latch_0610.clamp(0, u8::MAX as i32) as u8;
            let gate_state = env.slot_states.get(edi as usize).copied().unwrap_or(0);
            let gate_open = executed
                && match record.frame {
                    0x1b => gate_state == 1,
                    _ => gate_state < 1,
                };
            let tag_alive = if executed && gate_open && record.frame == 0x10 {
                env.state_tag
                    .map(|t| u8::from(crate::camstate::state_tag_alive(t)))
            } else {
                None
            };
            let latched = executed
                && gate_open
                && matches!(record.frame, 0x10 | 0x15)
                && parse_ok
                && event_flags & EVENT_FLAG_PARSED != 0;
            if latched {
                // 0x6f309c07：[env+0x610]=1；本块后续 EDI=1（分发包槽随改）。
                self.latch_0610 = 1;
                self.latch_pending = Some(1);
            }
            segment_b = Some(ChainSegmentB {
                executed,
                gate_state,
                gate_open,
                tag_alive,
                latched,
            });
        }
        let pump_slot = if segment_b.is_some_and(|s| s.latched) {
            1
        } else {
            edi
        };
        let outcome = match (station_of(record.frame), parse_ok) {
            (Some(station), true) => ChainEventOutcome::Station(station),
            (Some(_), false) => ChainEventOutcome::ParseError {
                len: record.data.len(),
            },
            (None, _) => ChainEventOutcome::Unsupported,
        };
        let event = ChainEvent {
            frame: record.frame,
            class: frame_class(record.frame),
            event_key: event_key(record.frame),
            record_slot: record.slot,
            pump_slot,
            kind,
            event_flags,
            outcome,
            segment_b,
        };
        let join = create.map(|body| {
            let descriptor = body.descriptor();
            Box::new(GameCreateJoin {
                pid: body.pid,
                descriptor: std::array::from_fn(|i| {
                    u32::from_le_bytes(descriptor[i * 4..i * 4 + 4].try_into().unwrap())
                }),
            })
        });
        self.events.push((event, join));
        self.event_journal.push(event);
        event
    }

    /// 步进一条记录（FUN_6f310f20 形→FUN_6f3098d0→FUN_6f310c80→FUN_6f3086a0）：
    /// 记录体内批次逐条过泵（`sender_of`=FUN_6f30c590 批头键→发送者字节的
    /// 产品侧等价面，机制未证 e0219 u3——调用方承载），随后回合计量。
    /// 空链=Ok(None)（枯竭=时钟泵断环通路，E-0231 暂停语义新发现）；
    /// 流/解码错误=Err（装配面畸形——结构化上抛不静默）。
    ///
    /// 非帧族记录（0x1e/0x1f 之外）不再「记账即出」：走查体分发面产事件
    /// （站请求/Unsupported/ParseError），泵不跑、计量不动（e0231n）。
    pub fn step(
        &mut self,
        pump: &mut CommandPump,
        local_slot: u8,
        sender_of: &dyn Fn(u8) -> u8,
    ) -> Result<Option<ChainStepReport>, PumpError> {
        self.step_gated(pump, local_slot, &ChainDispatchEnv::default(), sender_of)
    }

    /// 带分发门读数的步进（段 B 门 `[env+slot*0x304+0x278]` 与状态 tag
    /// 由调用方显式供给——`step`=零读数形）。
    pub fn step_gated(
        &mut self,
        pump: &mut CommandPump,
        local_slot: u8,
        env: &ChainDispatchEnv<'_>,
        sender_of: &dyn Fn(u8) -> u8,
    ) -> Result<Option<ChainStepReport>, PumpError> {
        self.step_with_player_state(pump, local_slot, env, sender_of, &|_| false)
    }

    /// 槽 0 泵对每批发送者读取玩家状态（E-0210/E-0213，0x6f30882b）。
    pub(crate) fn step_with_player_state(
        &mut self,
        pump: &mut CommandPump,
        local_slot: u8,
        env: &ChainDispatchEnv<'_>,
        sender_of: &dyn Fn(u8) -> u8,
        active_player: &dyn Fn(u8) -> bool,
    ) -> Result<Option<ChainStepReport>, PumpError> {
        if self.records.is_empty() {
            return Ok(None);
        }
        let record = self.records.remove(0);
        if record.mode().is_none() {
            // 非帧族记录不驱动泵（0x1e/0x1f 之外子码=单条即出，E-0219 定谳①）；
            // 走查体分发面产事件，泵未跑（consumed=0、不进计量、不进预算支）。
            let event = self.dispatch_event(&record, local_slot, env);
            let report = ChainStepReport {
                frame: record.frame,
                record_slot: record.slot,
                pump_slot: event.pump_slot,
                consumed: 0,
                round_bumped: false,
                local_credit: 0,
                events: Vec::new(),
                stop: None,
                save_budget_after: self.metering.save_budget_02e0_draft,
                save_complete_fired: false,
                chain_event: Some(event),
            };
            self.journal.push(report.clone());
            return Ok(Some(report));
        }
        let pump_slot = if record.pump_flag { local_slot } else { 0 };
        // 槽位带（E-0210 刀G：泵 param_2=槽位透传——本记录所属槽的带形；
        // 槽 0=门控、非零槽=全通；单位操作族经本机槽带到达消费带）。
        pump.set_slot_band(pump_slot);
        let mut events = Vec::new();
        let mut stop = None;
        let mut pos = 0usize;
        while let Some((batch, next)) = crate::replay::next_batch(&record.data, pos) {
            let sender = sender_of(batch.sender_key);
            let outcome = pump.pump_record_with_player_state(
                sender,
                batch.len,
                batch.commands,
                pump_slot == 0 && active_player(sender),
            )?;
            events.extend(outcome.events.iter().cloned());
            stop = Some(outcome.stop);
            pos = next;
        }
        let consumed = Self::consumed_of(&events, &stop);
        let round_bumped = pump_slot == 0;
        if round_bumped {
            self.metering.round_count += 1;
        }
        *self.metering.consumed_by_slot.entry(pump_slot).or_insert(0) += consumed as u64;
        // FUN_6f310c80：泵返回 consumed==0 时 param_3 强制置 0（即使 0x1f
        // 入参 mode=1）——折叠哈希/本机回合收尾带/预算支均以有效 mode 为门。
        let mode_active = record.frame == crate::replay::SUBCODE_TIME_SLOT && consumed > 0;
        if mode_active {
            // mode!=0（0x1f 有消费）：折叠哈希步进 + 本机回合收尾带计数（U4）。
            self.metering.fold_hash =
                turn_metering::fold_step(self.metering.fold_hash, consumed as u32);
            if pump_slot == local_slot {
                self.metering.local_turn_tail_fires += 1;
            }
        }
        // 预算支（FUN_6f310c80 e2219f raw 逐行转录；2026-11-16 落码）：
        // 泵驱动对 case 表 param_3（0x1f→1，consumed==0→0）≠0 ∧
        // `[param_2*0x304+0x2e0]`!=0 → `budget' = max(consumed, budget) −
        // consumed`；归零→`FUN_6f30b460(param_2, 0)`（SaveComplete 站请求
        // 入 pending，帧尾 world_entry 排空后站路由）。草稿只承载 slot 0
        // 记录域 `[env+0x2e0]`（持久源=SessionRecord::save_budget_02e0）；
        // 非零泵槽预算域 `[pump_slot*0x304+0x2e0]` 未建模，不误扣 slot 0。
        let mut save_complete_fired = false;
        let budget_in = self.metering.save_budget_02e0_draft;
        let save_budget_after = if mode_active && pump_slot == 0 && budget_in > 0 {
            let new_budget = if consumed >= budget_in as usize {
                0
            } else {
                budget_in - consumed as i32
            };
            if new_budget == 0 {
                self.metering.save_completions.push(pump_slot);
                save_complete_fired = true;
            }
            self.metering.save_budget_02e0_draft = new_budget;
            new_budget
        } else {
            budget_in
        };
        let report = ChainStepReport {
            frame: record.frame,
            record_slot: record.slot,
            pump_slot,
            consumed,
            round_bumped,
            local_credit: if pump_slot == 0 { consumed as u64 } else { 0 },
            events,
            stop,
            save_budget_after,
            save_complete_fired,
            chain_event: None,
        };
        self.journal.push(report.clone());
        Ok(Some(report))
    }

    /// `WorldTickHost::command_chain_step -> Option<i32>` 对合形状（适配归
    /// 集成窗；返回=槽 0 信用增量，枯竭=None——FUN_6f30ff00 补给环语义；
    /// Err 由宿主按审计策略处置）。
    pub fn command_chain_step(
        &mut self,
        pump: &mut CommandPump,
        local_slot: u8,
        sender_of: &dyn Fn(u8) -> u8,
    ) -> Result<Option<i32>, PumpError> {
        Ok(self
            .step(pump, local_slot, sender_of)?
            .map(|r| r.local_credit as i32))
    }

    /// 补给环（FUN_6f30ff00 `while [env+0x284]<0x19` 步进 FUN_6f310f20 的
    /// 供给侧模型）：`buffer` 为当前命令缓冲，返回 (步进次数, 枯竭标志,
    /// 补后缓冲)。**消耗侧（扣 0x19/0x19/派发子步）归 tick_runtime 既有
    /// 模型，本函数只铺供给侧**（每步真实过泵+计量，journal 完整）。
    pub fn top_up_loop(
        &mut self,
        pump: &mut CommandPump,
        local_slot: u8,
        sender_of: &dyn Fn(u8) -> u8,
        buffer: i64,
    ) -> (usize, bool, i64) {
        let mut buf = buffer;
        let mut steps = 0usize;
        let mut depleted = false;
        while buf < TURN_MS {
            match self.step(pump, local_slot, sender_of) {
                Ok(Some(report)) => {
                    buf += report.local_credit as i64;
                    steps += 1;
                }
                _ => {
                    depleted = true;
                    break;
                }
            }
        }
        (steps, depleted, buf)
    }
}
