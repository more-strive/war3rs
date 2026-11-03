//! w3proto —— 客户端↔服务器线格式（M3 v0）
//!
//! 设计要点（ARCHITECTURE §5.6）：
//! - **与传输解耦**：只做消息 ↔ 字节，不碰 WebSocket/TCP；升级 QUIC 时线格式不动；
//! - **下行按玩家可见性过滤后编码**——本 crate 不做过滤（那是 w3server 的职责），
//!   但提供的量化（位置 i16、1 单位 = 1 LSB）保证编码不携带精度外的信息；
//! - **上行 = 命令流**：命令也是自有录像的存储单元（录像 = 命令流重放）；
//! - 解码面对不可信输入：计数设上限、任何截断/坏 tag 都报错，绝不 panic。
//!
//! v1 下行有两种形态（M3 后期接的增量）：
//! - [`ServerMsg::Snapshot`] 全量关键帧：自包含，丢包/重连后从它重建；
//! - [`ServerMsg::Delta`] 实体级增量：只带 `removed` + 变化的 `upsert` + 事件，
//!   无变化且无事件时服务器干脆不发包。客户端用 [`Delta::apply_to`] 合并。
//!
//! 增量是**实体级**（整条 19 B 记录，含 1 B 残影标志）而非字段级：13 个实体里变 1 个仍省 ~85%，
//! 字段级 delta 等到带宽成为实测瓶颈再做——过早优化会把线格式锁死。

use std::collections::BTreeMap;

/// 服务器 tick 频率（对齐原版手感的目标值，§5.6）
pub const TICK_RATE_HZ: u32 = 20;

pub type PlayerId = u8; // 0..=15（对战槽位）
pub type EntityId = u32;
pub type Tick = u32;

/// 世界坐标量化：1 单位 = 1 LSB。±32768 覆盖 16384 跨度的地图（DotA [-8192,8192]）绰绰有余
pub mod quant {
    pub fn encode_pos(v: f32) -> i16 {
        v.round().clamp(-32768.0, 32767.0) as i16
    }
    pub fn decode_pos(v: i16) -> f32 {
        v as f32
    }
}

/// 玩家指令（上行/录像存储单元）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// 移动到世界坐标（量化后的）
    Move { unit: EntityId, x: i16, y: i16 },
    /// 攻击目标
    Attack { unit: EntityId, target: EntityId },
    /// 停止
    Stop { unit: EntityId },
}

/// 实体类别（v0 简化集；完整 rawcode 对象系统在 objdata 合并后接入）
/// `Ord` 只服务渲染端美术表的稳定排序，不影响线上编码
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EntityKind {
    Ancient,
    Hero,
    Melee,
    /// JASS CreateUnit 落世界的摆件（桥接 v0）：不动不打，占位进快照
    Script,
}

impl EntityKind {
    fn tag(self) -> u8 {
        match self {
            EntityKind::Ancient => 1,
            EntityKind::Hero => 2,
            EntityKind::Melee => 3,
            EntityKind::Script => 4,
        }
    }
    fn from_tag(t: u8) -> Option<Self> {
        Some(match t {
            1 => EntityKind::Ancient,
            2 => EntityKind::Hero,
            3 => EntityKind::Melee,
            4 => EntityKind::Script,
            _ => return None,
        })
    }
}

/// 快照中的一条实体状态（已过滤：只有该玩家可见的实体）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EntityState {
    pub id: EntityId,
    pub kind: EntityKind,
    /// 0 = 西侧队，1 = 东侧队（v0 二阵营）
    pub team: u8,
    pub x: i16,
    pub y: i16,
    pub hp: u32,
    pub max_hp: u32,
    /// 迷雾残影：true = 这不是实况，而是**最后一次实见时的冻结状态**。
    ///
    /// 原版语义里建筑走出视野后客户端保留"最后所见"的残影——在服务端权威架构下，
    /// 这份记忆由服务器持有并下发（客户端不自己记，防止本地推演出隐藏状态）。
    /// 残影期间服务器**不得刷新它的任何字段**：刷新即泄漏
    /// （等于告诉你雾里那个建筑现在的状态）。实体重新被照亮时以实况（false）覆盖。
    pub ghost: bool,
}

/// 对局事件（同样按可见性过滤后下发）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameEvent {
    Damage {
        source: EntityId,
        target: EntityId,
        amount: u32,
    },
    Died {
        unit: EntityId,
        killer: Option<EntityId>,
    },
}

/// 单 tick 下行快照（全量关键帧）
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Snapshot {
    pub tick: Tick,
    pub entities: Vec<EntityState>,
    pub events: Vec<GameEvent>,
}

/// 单 tick 实体级增量。
///
/// 语义是"相对上一帧的差"：`removed` 后 `upsert` 插入即可。服务器在
/// 无变化且无事件时不发包；客户端必须容忍空 delta（虽然服务器不会发）。
/// **丢帧即失同步**：任何一帧丢失都要等下一个关键帧（`Snapshot`）重建。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Delta {
    pub tick: Tick,
    /// 离开视野（或阵亡被清理）的实体
    pub removed: Vec<EntityId>,
    /// 新出现或状态有变的实体（整条记录）
    pub upsert: Vec<EntityState>,
    pub events: Vec<GameEvent>,
}

impl Delta {
    /// 客户端合并增量（与服务器分差逻辑互为逆运算）
    pub fn apply_to(&self, state: &mut BTreeMap<EntityId, EntityState>) {
        for id in &self.removed {
            state.remove(id);
        }
        for e in &self.upsert {
            state.insert(e.id, *e);
        }
    }
}

/// 把全量快照装进客户端状态（关键帧重建）
pub fn apply_snapshot(state: &mut BTreeMap<EntityId, EntityState>, s: &Snapshot) {
    state.clear();
    for e in &s.entities {
        state.insert(e.id, *e);
    }
}

/// 客户端本地视图：**只由下行消息驱动**，不接触任何服务器内部状态。
///
/// 这是客户端的"世界"——渲染、输入、UI 都读它；也是端到端测试的断言对象
/// （两个同队客户端的视图必须逐 tick 一致）。
/// 关键帧重建与增量合并互逆，逻辑极薄，所以直接放在无依赖的协议 crate 里。
#[derive(Debug, Clone, Default)]
pub struct ClientView {
    /// 已合并到的最后 tick（0 = 还没收到任何帧）
    pub tick: Tick,
    /// 当前可见实体（客户端认为的世界）
    pub entities: BTreeMap<EntityId, EntityState>,
    /// 最近一帧的事件（每帧覆盖，不累积）
    pub events: Vec<GameEvent>,
    /// 计数：关键帧 / 增量 / 过期帧（乱序或重放）
    pub keyframes: u32,
    pub deltas: u32,
    pub stale_frames: u32,
    /// 收到过的 GameOver（winner = 队伍号）
    pub winner: Option<u8>,
    /// 累计被服务器拒绝的命令批数
    pub rejected: u32,
    /// 最近一次被拒的原因（照实显示给玩家：点了没反应最伤，
    /// 而"没反应"和"服务器拒了"从画面上看是一样的）
    pub last_reject: Option<RejectCode>,
}

impl ClientView {
    pub fn new() -> Self {
        Self::default()
    }

    /// 应用一帧下行消息。`Welcome` 只带会话参数，不动世界状态。
    pub fn apply(&mut self, msg: &ServerMsg) {
        match msg {
            ServerMsg::Welcome { .. } => {}
            ServerMsg::Snapshot(s) => {
                apply_snapshot(&mut self.entities, s);
                self.tick = s.tick;
                self.events.clone_from(&s.events);
                self.keyframes += 1;
            }
            ServerMsg::Delta(d) => {
                if d.tick <= self.tick {
                    // 比手头更旧（重排/重放）或重复：丢弃，否则会回滚状态
                    self.stale_frames += 1;
                    return;
                }
                d.apply_to(&mut self.entities);
                self.tick = d.tick;
                self.events.clone_from(&d.events);
                self.deltas += 1;
            }
            ServerMsg::GameOver { winner } => self.winner = Some(*winner),
            ServerMsg::Rejected { code } => {
                self.rejected += 1;
                self.last_reject = Some(*code);
            }
        }
    }

    /// 自己是否还掌握着某个实体（输入层判权限用）
    pub fn has(&self, id: EntityId) -> bool {
        self.entities.contains_key(&id)
    }
}

/// 客户端 → 服务器
#[derive(Debug, Clone, PartialEq)]
pub enum ClientMsg {
    /// 加入对局（名字仅回显用）
    Join { name: String },
    /// 命令批（ack_tick = 客户端已收到并据此发出本批命令的 tick）
    Commands { ack_tick: Tick, orders: Vec<Order> },
    /// 以观察位加入：不占玩家槽、收全量无迷雾视图、不能发命令。
    /// 独立变体而非给 Join 加旗标——老 Join 的字节布局一字不动，
    /// 老服务端对新变体自然走 BadTag 拒绝（协议无版本协商，这是兜底）
    JoinSpectate { name: String },
}

/// 命令被拒的**原因码**（服务器 → 客户端）。
///
/// 为什么需要这条消息：上行命令是"发出去没回音"的单向流，客户端**无法**从快照
/// 推断"这条命令是被拒了、还是还没生效"。缺了它，所有输入侧的失败在玩家眼里
/// 都长成同一个样子——点了没反应。它只带原因码、不回显单位 id：
/// 客户端自己知道刚点了谁，回显只是白占带宽。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RejectCode {
    /// 不是你的单位（所有权红线）
    NotYourUnit,
    /// 命令序号不递增（重复投递/乱序/重放）
    StaleSeq,
    /// 本 tick 命令配额已满
    Budget,
    /// 目标点在地图之外
    OutOfBounds,
    /// 单位已阵亡
    UnitDead,
    /// 单位不存在（可能已被清理）
    NoSuchUnit,
    /// 该玩家不在本对局
    NotInMatch,
    /// 目标不可见（隐身/雾外/残影/不存在——**刻意同码不区分**：
    /// 客户端能靠"哪种拒绝"探测出"这个 id 存在但隐身"，本身就是情报）
    UnseenTarget,
}

impl RejectCode {
    fn tag(self) -> u8 {
        match self {
            RejectCode::NotYourUnit => 1,
            RejectCode::StaleSeq => 2,
            RejectCode::Budget => 3,
            RejectCode::OutOfBounds => 4,
            RejectCode::UnitDead => 5,
            RejectCode::NoSuchUnit => 6,
            RejectCode::NotInMatch => 7,
            RejectCode::UnseenTarget => 8,
        }
    }

    fn from_tag(t: u8) -> Option<Self> {
        Some(match t {
            1 => RejectCode::NotYourUnit,
            2 => RejectCode::StaleSeq,
            3 => RejectCode::Budget,
            4 => RejectCode::OutOfBounds,
            5 => RejectCode::UnitDead,
            6 => RejectCode::NoSuchUnit,
            7 => RejectCode::NotInMatch,
            8 => RejectCode::UnseenTarget,
            _ => return None,
        })
    }

    /// 给玩家看的一行说明。**刻意用 ASCII**：窗口侧用的是 Bevy 自带字体，
    /// 没有 CJK 字形，中文会渲染成一排方框（HUD 因此全 ASCII）。
    pub fn text(self) -> &'static str {
        match self {
            RejectCode::NotYourUnit => "not your unit",
            RejectCode::StaleSeq => "stale order seq",
            RejectCode::Budget => "order budget for this tick",
            RejectCode::OutOfBounds => "target out of map",
            RejectCode::UnitDead => "unit is dead",
            RejectCode::NoSuchUnit => "no such unit",
            RejectCode::NotInMatch => "not in this match",
            RejectCode::UnseenTarget => "target not visible",
        }
    }
}

/// 服务器 → 客户端
#[derive(Debug, Clone, PartialEq)]
pub enum ServerMsg {
    Welcome {
        player: PlayerId,
        tick_rate: u32,
        /// 该玩家开局掌控的英雄（**客户端唯一能指挥的实体标识**）：
        /// 没有它，客户端看到同一队伍的三个英雄却不知道自己是谁。
        /// 观察位恒 0（`UNKNOWN_ENTITY`）＝不指挥任何实体
        hero: EntityId,
        /// 观察位标记：视图为全量无迷雾、命令一律被拒（NotInMatch）
        spectator: bool,
    },
    /// 全量关键帧（开局、重连、周期重同步）
    Snapshot(Snapshot),
    /// 对局结束（winner = 队伍号）
    GameOver { winner: u8 },
    /// 实体级增量（相对上一帧）
    Delta(Delta),
    /// 某批命令被拒（不可靠送达：丢了只影响一行提示，不影响状态机）
    Rejected { code: RejectCode },
}

#[derive(Debug, thiserror::Error)]
pub enum ProtoError {
    #[error("数据截断：还需 {0} 字节")]
    Truncated(usize),
    #[error("未知 tag：{0}")]
    BadTag(u8),
    #[error("计数超上限：{what} {n} > {cap}")]
    TooMany {
        what: &'static str,
        n: usize,
        cap: usize,
    },
    #[error("名字过长：{0} > 32")]
    NameTooLong(usize),
}

// —— 编码（稳定小端；先 tag 后负载）——
trait Put {
    fn put(&mut self, b: u8);
    fn put_u16(&mut self, v: u16);
    fn put_u32(&mut self, v: u32);
    fn put_i16(&mut self, v: i16);
}
impl Put for Vec<u8> {
    fn put(&mut self, b: u8) {
        self.push(b);
    }
    fn put_u16(&mut self, v: u16) {
        self.extend_from_slice(&v.to_le_bytes());
    }
    fn put_u32(&mut self, v: u32) {
        self.extend_from_slice(&v.to_le_bytes());
    }
    fn put_i16(&mut self, v: i16) {
        self.extend_from_slice(&v.to_le_bytes());
    }
}

fn put_order(out: &mut Vec<u8>, o: &Order) {
    match *o {
        Order::Move { unit, x, y } => {
            out.put(1);
            out.put_u32(unit);
            out.put_i16(x);
            out.put_i16(y);
        }
        Order::Attack { unit, target } => {
            out.put(2);
            out.put_u32(unit);
            out.put_u32(target);
        }
        Order::Stop { unit } => {
            out.put(3);
            out.put_u32(unit);
        }
    }
}

fn put_event(out: &mut Vec<u8>, e: &GameEvent) {
    match *e {
        GameEvent::Damage {
            source,
            target,
            amount,
        } => {
            out.put(1);
            out.put_u32(source);
            out.put_u32(target);
            out.put_u32(amount);
        }
        GameEvent::Died { unit, killer } => {
            out.put(2);
            out.put_u32(unit);
            out.put_u32(killer.unwrap_or(u32::MAX));
        }
    }
}

fn put_entity(out: &mut Vec<u8>, e: &EntityState) {
    out.put_u32(e.id);
    out.put(e.kind.tag());
    out.put(e.team);
    out.put_i16(e.x);
    out.put_i16(e.y);
    out.put_u32(e.hp);
    out.put_u32(e.max_hp);
    out.put(u8::from(e.ghost));
}

impl ClientMsg {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        match self {
            ClientMsg::Join { name } => {
                out.put(1);
                out.put(name.len().min(255) as u8);
                out.extend_from_slice(name.as_bytes());
            }
            ClientMsg::Commands { ack_tick, orders } => {
                out.put(2);
                out.put_u32(*ack_tick);
                out.put_u16(orders.len().min(u16::MAX as usize) as u16);
                for o in orders {
                    put_order(&mut out, o);
                }
            }
            ClientMsg::JoinSpectate { name } => {
                out.put(3);
                out.put(name.len().min(255) as u8);
                out.extend_from_slice(name.as_bytes());
            }
        }
        out
    }

    pub fn decode(data: &[u8]) -> Result<Self, ProtoError> {
        let mut c = Cur::new(data);
        match c.u8()? {
            1 => {
                let name = read_name(&mut c)?;
                Ok(ClientMsg::Join { name })
            }
            2 => {
                let ack_tick = c.u32()?;
                let n = c.u16()? as usize;
                if n > 64 {
                    return Err(ProtoError::TooMany {
                        what: "命令",
                        n,
                        cap: 64,
                    });
                }
                let mut orders = Vec::with_capacity(n);
                for _ in 0..n {
                    orders.push(read_order(&mut c)?);
                }
                Ok(ClientMsg::Commands { ack_tick, orders })
            }
            3 => {
                let name = read_name(&mut c)?;
                Ok(ClientMsg::JoinSpectate { name })
            }
            t => Err(ProtoError::BadTag(t)),
        }
    }
}

/// Join/JoinSpectate 共用的名字负载：长度 ≤32（超限报错），UTF-8 宽松解码
fn read_name(c: &mut Cur) -> Result<String, ProtoError> {
    let n = c.u8()? as usize;
    if n > 32 {
        return Err(ProtoError::NameTooLong(n));
    }
    let b = c.take(n)?;
    Ok(String::from_utf8_lossy(b).into_owned())
}

fn read_order(c: &mut Cur) -> Result<Order, ProtoError> {
    match c.u8()? {
        1 => Ok(Order::Move {
            unit: c.u32()?,
            x: c.i16()?,
            y: c.i16()?,
        }),
        2 => Ok(Order::Attack {
            unit: c.u32()?,
            target: c.u32()?,
        }),
        3 => Ok(Order::Stop { unit: c.u32()? }),
        t => Err(ProtoError::BadTag(t)),
    }
}

impl Order {
    /// 把一条指令追加到字节流末尾。
    ///
    /// 公开出来是为了让**命令流与录像共用同一份编码**：两处各写一份的话，
    /// 新增指令类型时必然漏改一处，而录像的错误往往是几个月后才被发现。
    pub fn encode_into(&self, out: &mut Vec<u8>) {
        put_order(out, self)
    }

    /// 从字节流头部解出一条指令，返回 `(指令, 消耗字节数)`。
    /// 余下字节不消费——录像记录是流式的，解码方自己决定边界。
    pub fn decode(data: &[u8]) -> Result<(Self, usize), ProtoError> {
        let mut c = Cur::new(data);
        let o = read_order(&mut c)?;
        Ok((o, c.pos))
    }
}

impl ServerMsg {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        match self {
            ServerMsg::Welcome {
                player,
                tick_rate,
                hero,
                spectator,
            } => {
                out.put(1);
                out.put(*player);
                out.put_u32(*tick_rate);
                out.put_u32(*hero);
                // 尾追字段：新客户端多读一字节，老客户端不认识新 Welcome 会
                // 因长度不匹配报 Truncated——仓库内两端同版本发布，可接受
                out.put(u8::from(*spectator));
            }
            ServerMsg::Snapshot(s) => {
                out.put(2);
                out.put_u32(s.tick);
                out.put_u16(s.entities.len().min(u16::MAX as usize) as u16);
                for e in &s.entities {
                    put_entity(&mut out, e);
                }
                out.put_u16(s.events.len().min(u16::MAX as usize) as u16);
                for e in &s.events {
                    put_event(&mut out, e);
                }
            }
            ServerMsg::GameOver { winner } => {
                out.put(3);
                out.put(*winner);
            }
            ServerMsg::Delta(d) => {
                out.put(4);
                out.put_u32(d.tick);
                out.put_u16(d.removed.len().min(u16::MAX as usize) as u16);
                for id in &d.removed {
                    out.put_u32(*id);
                }
                out.put_u16(d.upsert.len().min(u16::MAX as usize) as u16);
                for e in &d.upsert {
                    put_entity(&mut out, e);
                }
                out.put_u16(d.events.len().min(u16::MAX as usize) as u16);
                for e in &d.events {
                    put_event(&mut out, e);
                }
            }
            ServerMsg::Rejected { code } => {
                out.put(5);
                out.put(code.tag());
            }
        }
        out
    }

    pub fn decode(data: &[u8]) -> Result<Self, ProtoError> {
        let mut c = Cur::new(data);
        match c.u8()? {
            1 => {
                let player = c.u8()?;
                let tick_rate = c.u32()?;
                let hero = c.u32()?;
                // 照 ghost 位的纪律：bool 只认 0/1，非法值拒收而不是"猜一个"
                let spectator = match c.u8()? {
                    0 => false,
                    1 => true,
                    t => return Err(ProtoError::BadTag(t)),
                };
                Ok(ServerMsg::Welcome {
                    player,
                    tick_rate,
                    hero,
                    spectator,
                })
            }
            2 => {
                let tick = c.u32()?;
                let entities = read_entities(&mut c)?;
                let events = read_events(&mut c)?;
                Ok(ServerMsg::Snapshot(Snapshot {
                    tick,
                    entities,
                    events,
                }))
            }
            3 => Ok(ServerMsg::GameOver { winner: c.u8()? }),
            5 => Ok(ServerMsg::Rejected {
                code: RejectCode::from_tag(c.u8()?).ok_or(ProtoError::BadTag(255))?,
            }),
            4 => {
                let tick = c.u32()?;
                let n = c.u16()? as usize;
                if n > 4096 {
                    return Err(ProtoError::TooMany {
                        what: "移除",
                        n,
                        cap: 4096,
                    });
                }
                let mut removed = Vec::with_capacity(n);
                for _ in 0..n {
                    removed.push(c.u32()?);
                }
                let upsert = read_entities(&mut c)?;
                let events = read_events(&mut c)?;
                Ok(ServerMsg::Delta(Delta {
                    tick,
                    removed,
                    upsert,
                    events,
                }))
            }
            t => Err(ProtoError::BadTag(t)),
        }
    }
}

/// 读实体数组（计数上限 4096：单帧实体数不可能过千，超了就是坏负载）
fn read_entities(c: &mut Cur) -> Result<Vec<EntityState>, ProtoError> {
    let n = c.u16()? as usize;
    if n > 4096 {
        return Err(ProtoError::TooMany {
            what: "实体",
            n,
            cap: 4096,
        });
    }
    let mut entities = Vec::with_capacity(n);
    for _ in 0..n {
        let id = c.u32()?;
        let kind = EntityKind::from_tag(c.u8()?).ok_or(ProtoError::BadTag(255))?;
        let team = c.u8()?;
        let x = c.i16()?;
        let y = c.i16()?;
        let hp = c.u32()?;
        let max_hp = c.u32()?;
        let ghost = c.u8()?;
        if ghost > 1 {
            // 残影标志只有 0/1 两个合法值，其余按坏负载拒收而不是"猜一个"
            return Err(ProtoError::BadTag(ghost));
        }
        entities.push(EntityState {
            id,
            kind,
            team,
            x,
            y,
            hp,
            max_hp,
            ghost: ghost != 0,
        });
    }
    Ok(entities)
}

/// 读事件数组（计数上限 8192）
fn read_events(c: &mut Cur) -> Result<Vec<GameEvent>, ProtoError> {
    let m = c.u16()? as usize;
    if m > 8192 {
        return Err(ProtoError::TooMany {
            what: "事件",
            n: m,
            cap: 8192,
        });
    }
    let mut events = Vec::with_capacity(m);
    for _ in 0..m {
        events.push(read_event(c)?);
    }
    Ok(events)
}

fn read_event(c: &mut Cur) -> Result<GameEvent, ProtoError> {
    match c.u8()? {
        1 => Ok(GameEvent::Damage {
            source: c.u32()?,
            target: c.u32()?,
            amount: c.u32()?,
        }),
        2 => {
            let unit = c.u32()?;
            let killer = c.u32()?;
            Ok(GameEvent::Died {
                unit,
                killer: (killer != u32::MAX).then_some(killer),
            })
        }
        t => Err(ProtoError::BadTag(t)),
    }
}

/// 只读游标（解码器面对不可信输入，任何读取都校验边界）
struct Cur<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Cur<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }
    fn u8(&mut self) -> Result<u8, ProtoError> {
        let b = *self.data.get(self.pos).ok_or(ProtoError::Truncated(1))?;
        self.pos += 1;
        Ok(b)
    }
    fn u16(&mut self) -> Result<u16, ProtoError> {
        let b = self.take(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }
    fn u32(&mut self) -> Result<u32, ProtoError> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
    fn i16(&mut self) -> Result<i16, ProtoError> {
        Ok(self.u16()? as i16)
    }
    fn take(&mut self, n: usize) -> Result<&'a [u8], ProtoError> {
        if self.pos + n > self.data.len() {
            return Err(ProtoError::Truncated(self.pos + n - self.data.len()));
        }
        let s = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order_roundtrip() {
        let msgs = vec![
            ClientMsg::Join {
                name: "玩家一".into(),
            },
            ClientMsg::Commands {
                ack_tick: 1234,
                orders: vec![
                    Order::Move {
                        unit: 7,
                        x: -8192,
                        y: 8191,
                    },
                    Order::Attack {
                        unit: 7,
                        target: 99999,
                    },
                    Order::Stop { unit: 7 },
                ],
            },
        ];
        for m in msgs {
            assert_eq!(ClientMsg::decode(&m.encode()).unwrap(), m);
        }
    }

    #[test]
    fn reject_codes_roundtrip_and_update_view() {
        let codes = [
            RejectCode::NotYourUnit,
            RejectCode::StaleSeq,
            RejectCode::Budget,
            RejectCode::OutOfBounds,
            RejectCode::UnitDead,
            RejectCode::NoSuchUnit,
            RejectCode::NotInMatch,
        ];
        let mut view = ClientView::new();
        for (i, code) in codes.iter().enumerate() {
            let m = ServerMsg::Rejected { code: *code };
            // 线格式往返：客户端与服务端必须对同一张原因码表
            assert_eq!(ServerMsg::decode(&m.encode()).unwrap(), m);
            view.apply(&m);
            assert_eq!(view.last_reject, Some(*code));
            assert_eq!(view.rejected as usize, i + 1, "计数应当累加");
        }
        // 未知原因码要被当成坏负载，而不是映射成某个"差不多"的枚举
        assert!(ServerMsg::decode(&[5, 200]).is_err());
    }

    #[test]
    fn server_msg_roundtrip() {
        let m = ServerMsg::Snapshot(Snapshot {
            tick: 42,
            entities: vec![
                EntityState {
                    id: 1,
                    kind: EntityKind::Hero,
                    team: 1,
                    x: -100,
                    y: 200,
                    hp: 500,
                    max_hp: 600,
                    ghost: false,
                },
                // 残影：冻结的最后所见（建筑走出视野后仍留在客户端画面上）
                EntityState {
                    id: 2,
                    kind: EntityKind::Ancient,
                    team: 1,
                    x: 500,
                    y: -200,
                    hp: 1200,
                    max_hp: 2000,
                    ghost: true,
                },
            ],
            events: vec![
                GameEvent::Damage {
                    source: 1,
                    target: 2,
                    amount: 33,
                },
                GameEvent::Died {
                    unit: 2,
                    killer: None,
                },
            ],
        });
        assert_eq!(ServerMsg::decode(&m.encode()).unwrap(), m);
        let m = ServerMsg::GameOver { winner: 0 };
        assert_eq!(ServerMsg::decode(&m.encode()).unwrap(), m);
    }

    #[test]
    fn delta_roundtrip_and_apply() {
        let d = Delta {
            tick: 77,
            removed: vec![5, 6],
            upsert: vec![EntityState {
                id: 7,
                kind: EntityKind::Melee,
                team: 0,
                x: 10,
                y: -20,
                hp: 300,
                max_hp: 550,
                ghost: false,
            }],
            events: vec![GameEvent::Damage {
                source: 7,
                target: 0,
                amount: 45,
            }],
        };
        let msg = ServerMsg::Delta(d.clone());
        assert_eq!(ServerMsg::decode(&msg.encode()).unwrap(), msg);

        // 合并语义：先删后插；关键帧重建覆盖全部
        let mut state = BTreeMap::new();
        apply_snapshot(
            &mut state,
            &Snapshot {
                tick: 1,
                entities: vec![
                    EntityState {
                        id: 5,
                        kind: EntityKind::Melee,
                        team: 0,
                        x: 0,
                        y: 0,
                        hp: 1,
                        max_hp: 1,
                        ghost: false,
                    },
                    EntityState {
                        id: 7,
                        kind: EntityKind::Melee,
                        team: 0,
                        x: 0,
                        y: 0,
                        hp: 1,
                        max_hp: 1,
                        ghost: false,
                    },
                ],
                events: vec![],
            },
        );
        d.apply_to(&mut state);
        assert!(!state.contains_key(&5), "removed 应被删除");
        assert_eq!(state[&7].hp, 300, "upsert 应覆盖");
        assert_eq!(state.len(), 1);
    }

    #[test]
    fn delta_decoder_rejects_oversized_counts() {
        // tag=4, tick, removed 计数 65535（> 4096）
        let bad = vec![4u8, 0, 0, 0, 0, 0xFF, 0xFF];
        assert!(matches!(
            ServerMsg::decode(&bad),
            Err(ProtoError::TooMany { cap: 4096, .. })
        ));
    }

    #[test]
    fn ghost_flag_must_be_zero_or_one() {
        // 手工拼一条 Snapshot：单个实体记录，末位残影标志 = 2（只允许 0/1）
        let mut buf = vec![2u8]; // tag = Snapshot
        buf.extend_from_slice(&0u32.to_le_bytes()); // tick
        buf.extend_from_slice(&1u16.to_le_bytes()); // 实体数
        buf.extend_from_slice(&7u32.to_le_bytes()); // id
        buf.push(1); // kind = Ancient
        buf.push(0); // team
        buf.extend_from_slice(&0i16.to_le_bytes()); // x
        buf.extend_from_slice(&0i16.to_le_bytes()); // y
        buf.extend_from_slice(&0u32.to_le_bytes()); // hp
        buf.extend_from_slice(&0u32.to_le_bytes()); // max_hp
        buf.push(2); // ghost = 2：非法取值
        buf.extend_from_slice(&0u16.to_le_bytes()); // 事件数 = 0
        assert!(matches!(
            ServerMsg::decode(&buf),
            Err(ProtoError::BadTag(2))
        ));
        buf[7 + 18] = 1; // 记录内第 19 字节 = 残影位：合法取值必须能解回 ghost=true
        let ServerMsg::Snapshot(s) = ServerMsg::decode(&buf).unwrap() else {
            panic!("合法负载必须可解");
        };
        assert!(s.entities[0].ghost);
    }

    #[test]
    fn spectator_welcome_and_join_spectate_roundtrip() {
        // 上行：JoinSpectate 与 Join 同款名字负载，只差 tag=3
        let m = ClientMsg::JoinSpectate {
            name: "看戏".into(),
        };
        assert_eq!(ClientMsg::decode(&m.encode()).unwrap(), m);

        // 下行：Welcome 尾追 spectator 一字节（tag+player+tick_rate+hero+bool = 11B）
        let w = ServerMsg::Welcome {
            player: 6,
            tick_rate: 20,
            hero: 0, // 观察位哨兵：不指挥任何实体
            spectator: true,
        };
        assert_eq!(w.encode().len(), 11);
        assert_eq!(ServerMsg::decode(&w.encode()).unwrap(), w);
        let w = ServerMsg::Welcome {
            player: 0,
            tick_rate: 20,
            hero: 3,
            spectator: false,
        };
        assert_eq!(ServerMsg::decode(&w.encode()).unwrap(), w);

        // 手工拼 Welcome：spectator = 2（照 ghost 位纪律，非法取值拒收）
        let mut buf = vec![1u8]; // tag = Welcome
        buf.push(6); // player
        buf.extend_from_slice(&20u32.to_le_bytes()); // tick_rate
        buf.extend_from_slice(&0u32.to_le_bytes()); // hero
        buf.push(2); // spectator = 2：非法取值
        assert!(matches!(
            ServerMsg::decode(&buf),
            Err(ProtoError::BadTag(2))
        ));
        buf[10] = 1;
        let ServerMsg::Welcome {
            hero, spectator, ..
        } = ServerMsg::decode(&buf).unwrap()
        else {
            panic!("合法负载必须可解");
        };
        assert!(spectator);
        assert_eq!(hero, 0);
    }

    #[test]
    fn quant_clamps_and_rounds() {
        assert_eq!(quant::encode_pos(1.4), 1);
        assert_eq!(quant::encode_pos(1.5), 2);
        assert_eq!(quant::encode_pos(-1.5), -2); // round 半数远离零
        assert_eq!(quant::encode_pos(99999.0), 32767);
        assert_eq!(quant::encode_pos(-99999.0), -32768);
    }

    #[test]
    fn decoder_rejects_garbage_without_panicking() {
        // 确定性"迷你模糊"：LCG 产随机字节流喂解码器，只允许 Err、不允许 panic
        let mut seed = 0x5EED_u64;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        for len in 0..40usize {
            let mut buf = vec![0u8; len];
            for b in buf.iter_mut() {
                *b = (next() & 0xFF) as u8;
            }
            let _ = ClientMsg::decode(&buf);
            let _ = ServerMsg::decode(&buf);
        }
        // 构造截断：合法消息从中间砍断
        let full = ClientMsg::Commands {
            ack_tick: 7,
            orders: vec![Order::Stop { unit: 1 }],
        }
        .encode();
        for cut in 0..full.len() {
            assert!(
                ClientMsg::decode(&full[..cut]).is_err(),
                "cut={cut} 不应解码成功"
            );
        }
        // 计数超限
        let mut bad = vec![2u8, 0, 0, 0, 0, 255, 0]; // 255 条命令
        assert!(ClientMsg::decode(&bad).is_err());
        bad[0] = 9; // 坏 tag
        assert!(matches!(
            ClientMsg::decode(&bad),
            Err(ProtoError::BadTag(9))
        ));
    }
}
