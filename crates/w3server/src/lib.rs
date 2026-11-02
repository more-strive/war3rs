//! w3server —— 对局会话（M3 v0，无传输）
//!
//! 职责（ARCHITECTURE §5.6 下行设计）：
//! 1. **命令校验**：玩家只能指挥**自己**的英雄（所有权 + 模拟层存在性/存活/越界）；
//! 2. **tick 驱动**：固定步长推进 w3sim；
//! 3. **可见性过滤（迷雾 v1）**：每玩家快照只含其**队伍**视野内的实体——
//!    这同时就是带宽治理（迷雾天然砍掉大部分实体）；
//! 4. **录像**：命令流落盘（`replay`），可完整重放复现对局。
//!
//! 传输（WebSocket/TCP）下一轮接入：本 crate 的输出是"每玩家消息队列"，
//! 换任何传输都只是搬运 `drain()` 的内容，线格式与过滤逻辑不变。
//!
//! 可见性 v1.1 语义（队伍共享视野）：
//! - 己方实体**恒可见**；
//! - 敌方实体可见 ⇔ 存在己方存活单位与其距离 ≤ 该己方单位的视野半径；
//! - **可见性以 id 为键**（`BTreeSet<EntityId>`）：tick 开始记账一次，事件按下标对齐的
//!   掩码已废除——死者会在 `step()` 内被清理，按下标 zip 必然错位（历史 bug：Died
//!   事件全部被吞）；
//! - 事件过滤：**一方可见即下发，但不可见一方的 id 一律脱敏为
//!   [`UNKNOWN_ENTITY`]**（你被雾里的东西打了，该知道自己掉血，但不该知道是谁、
//!   也不该拿到它的 handle）；双方都不可见的战斗与玩家无关，整条丢弃；
//! - `Died` 的 `killer` 只在攻击者同样可见时保留，否则置 None（否则等于白送凶手 id）；
//!
//! 可见性 v1.2（迷雾残影）：
//! - 敌方**建筑**走出视野后不下发 `removed`，改发一条 `ghost=true` 的冻结状态——
//!   原版"迷雾内建筑留最后所见残影"的语义，且这份记忆**由服务器持有**（ARCHITECTURE §5.4）；
//! - 残影期间任何字段不刷新（刷新即泄漏：等于告诉你雾里建筑现在的状态）；
//! - 残影终结于"原址再次被照亮"：实体还在 → 实况覆盖；实体已消失 → `removed`
//!   （雾中被拆掉的建筑会以残影留到你再去照亮那块地——过期情报是特性不是 bug）；
//! - 单位（英雄/小兵）无残影，走出视野即 `removed`（与原版一致）：
//!   单位会动，"最后所见"很快失真成误导；建筑不会动，残影才有价值；
//!
//! 可见性 v1.3（隐身/真视）：
//! - 敌方**隐身**单位不吃普通视野圈，只吃己方单位的**真视圈**（`Def.true_sight`，
//!   v0 只有古树自带 700）：隐身刺客贴脸也看不见，推到基地才被真视照出来；
//! - 己方隐身单位恒可见（自己的影袭者自己总看得见，且照常给全队提供视野）；
//! - **攻击指令的目标必须此刻可见**（[`Reject::UnseenTarget`]）：隐身/雾外/
//!   残影/不存在的 id **共用同一个拒绝码**——区分它们等于给改包客户端
//!   提供一台"id 探测器"（挨个攻击试探 + 看拒绝分类 = 免费全图扫描）。
//!   该闸在受理时判，判定是当前世界的纯函数，不破坏确定性。
//!
//! 快照队列有上限（[`MAX_QUEUED_SNAPSHOTS`]）：客户端不取数据时丢弃最旧的快照而不是
//! 无限堆内存——全量快照自包含，丢旧包不破坏可恢复性。

use std::collections::{BTreeMap, BTreeSet};
use w3proto::{
    quant, Delta, EntityId, EntityKind, EntityState, GameEvent, PlayerId, ServerMsg, Snapshot,
    Tick, TICK_RATE_HZ,
};
use w3sim::{def, Kind, SimEvent, World};

/// 对外暴露模拟层的指令与错误类型（传输层/工具不必直接依赖 w3sim）
pub use w3sim::{ApplyError, Order as SimOrder};

/// 不可见实体的 id 脱敏占位（0 不对应任何真实实体：id 从 1 起分配）
pub const UNKNOWN_ENTITY: EntityId = 0;

/// 每玩家待发帧上限（32 tick = 1.6 s @20Hz）。超出即丢最旧，防慢客户端拖爆内存
pub const MAX_QUEUED_FRAMES: usize = 32;

/// 关键帧周期（100 tick = 5 s @20Hz）：周期性全量重同步，兜住任何漏帧
pub const KEYFRAME_INTERVAL: Tick = 100;

/// 生效期拒绝记录最多保留几条（计数另外统计，不受此限）
pub const APPLY_ERROR_KEEP: usize = 64;

/// 每玩家每 tick 可生效的命令条数上限（64 条 × 20Hz = 1280/s，远超人类操作）。
/// 没有这道闸，一个客户端在 50 ms 内塞几千条命令就能让 tick 超时
pub const MAX_ORDERS_PER_TICK: usize = 64;

/// 录像里哈希检查点的间隔（20 tick = 1 s @20Hz）。
///
/// 记太密浪费（每点 12 字节），太疏定位不准；1 s 粒度足够把 bug 缩小到
/// 二十个 tick 内，再按需用 [`Match::set_hash_checkpoints`] 调成逐 tick 复现。
pub const HASH_CHECKPOINT_EVERY: Tick = 20;

/// 内存里最多攒多少条录像命令（100 万条 ≈ 24 MB）。
/// 超出即停止记录并标记——宁可交出一份"明确不完整"的录像，
/// 也不要让一个刷包的客户端把服务器内存吃光
pub const MAX_RECORDED_ORDERS: usize = 1_000_000;

/// 一条已生效的命令（录像单元：`seq` 保留下来，便于对照原对局的定序）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RecordedOrder {
    pub tick: Tick,
    pub player: PlayerId,
    pub seq: u64,
    pub order: SimOrder,
}

/// 槽位：玩家 ↔ 队伍 ↔ 英雄（单路 3v3：槽位 0..=5，英雄 id = 槽位 + 3）
#[derive(Debug, Clone, Copy)]
pub struct Slot {
    pub player: PlayerId,
    pub team: u8,
    pub hero: EntityId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reject {
    /// 不是你的单位（所有权红线：他人英雄/小兵/古树一律拒）
    NotYourUnit(EntityId),
    /// 世界里没有这个实体（已阵亡清理 / 无主单位）
    ///
    /// 与 [`Reject::NotYourUnit`] 分开的理由：玩家点自己**已阵亡**的英雄时，
    /// 实体已被清理、所有权无从查起，若笼统报"不是你的单位"，玩家会以为
    /// 是权限问题去翻设置——实际只是兵已经死了。
    NoSuchUnit(EntityId),
    /// 该玩家不在本对局
    NoSuchPlayer(PlayerId),
    /// 命令序号不递增（重复投递/乱序/重放注入）：整批丢弃
    StaleSeq { got: u64, last: u64 },
    /// 该玩家本 tick 命令配额已满（刷包防护）
    OrderBudget { cap: usize },
    /// 攻击目标当前不可见（隐身 / 雾外 / 残影 / 已不存在）。
    ///
    /// 反探测关键：**这些情形共用一个码**。若"不存在"与"隐身"分码下发，
    /// 改包客户端扫一遍 id 空间就能绘出全图隐身单位的位置——
    /// 拒绝原因本身就是情报，这里是泄漏面而不只是 UX
    UnseenTarget(EntityId),
}

impl std::fmt::Display for Reject {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Reject::NotYourUnit(id) => write!(f, "单位 {id} 不属于你"),
            Reject::NoSuchUnit(id) => write!(f, "单位 {id} 不存在（可能已阵亡）"),
            Reject::NoSuchPlayer(p) => write!(f, "玩家 {p} 不在对局中"),
            Reject::StaleSeq { got, last } => {
                write!(f, "命令序号过期：收到 {got}，该玩家已接受 {last}")
            }
            Reject::OrderBudget { cap } => {
                write!(f, "本 tick 命令配额已满（每 tick 上限 {cap} 条）")
            }
            Reject::UnseenTarget(id) => write!(f, "目标 {id} 不可见（隐身或雾外）"),
        }
    }
}

impl Reject {
    /// 线上原因码（下行 [`w3proto::ServerMsg::Rejected`] 用）。
    ///
    /// 刻意丢掉具体 id：客户端知道自己刚点了谁，回显 id 只是把上行数据
    /// 原样送回，白占带宽；出问题时服务端日志里有完整版本。
    pub fn code(&self) -> w3proto::RejectCode {
        use w3proto::RejectCode as C;
        match self {
            Reject::NotYourUnit(_) => C::NotYourUnit,
            Reject::NoSuchUnit(_) => C::NoSuchUnit,
            Reject::NoSuchPlayer(_) => C::NotInMatch,
            Reject::StaleSeq { .. } => C::StaleSeq,
            Reject::OrderBudget { .. } => C::Budget,
            Reject::UnseenTarget(_) => C::UnseenTarget,
        }
    }
}

/// 生效期错误 → 线上原因码。分开写是因为两类拒绝的触发点不同：
/// `Reject` 在**受理**时判（越权/序号/配额），`ApplyError` 在**执行**时判
/// （单位已死/目标越界），但发给客户端的只有同一张表。
pub fn apply_error_code(e: ApplyError) -> w3proto::RejectCode {
    use w3proto::RejectCode as C;
    match e {
        ApplyError::NoSuchUnit => C::NoSuchUnit,
        ApplyError::UnitDead => C::UnitDead,
        ApplyError::OutOfBounds => C::OutOfBounds,
    }
}

/// 线上指令（i16 量化坐标）→ 模拟指令（f32 世界单位）。
///
/// **服务器是唯一换算点**：协议层只传量化值，模拟层只认世界坐标，
/// 两者之间的转换集中在这里，避免量化误差散落到模拟逻辑里
pub fn order_from_wire(o: &w3proto::Order) -> SimOrder {
    use w3proto::quant;
    match *o {
        w3proto::Order::Move { unit, x, y } => SimOrder::Move {
            unit,
            x: quant::decode_pos(x),
            y: quant::decode_pos(y),
        },
        w3proto::Order::Attack { unit, target } => SimOrder::Attack { unit, target },
        w3proto::Order::Stop { unit } => SimOrder::Stop { unit },
    }
}

/// 模拟指令 → 线上指令（录像回放、测试与未来观战流用）
pub fn order_to_wire(o: &SimOrder) -> w3proto::Order {
    use w3proto::quant;
    match *o {
        SimOrder::Move { unit, x, y } => w3proto::Order::Move {
            unit,
            x: quant::encode_pos(x),
            y: quant::encode_pos(y),
        },
        SimOrder::Attack { unit, target } => w3proto::Order::Attack { unit, target },
        SimOrder::Stop { unit } => w3proto::Order::Stop { unit },
    }
}

/// 一局对局（6 槽位单路 3v3）
pub struct Match {
    world: World,
    pub slots: Vec<Slot>,
    outbox: BTreeMap<PlayerId, Vec<ServerMsg>>,
    /// 自有录像：命令流（生效序）。`replay()` 可读，[`Match::replay_doc`] 导出成文件格式
    replay: Vec<RecordedOrder>,
    /// 录像是否因超出 [`MAX_RECORDED_ORDERS`] 被截断（截断的录像不许冒充完整对局）
    replay_truncated: bool,
    /// 录像的哈希检查点：(tick, 该 tick 结束后的世界哈希)
    checkpoints: Vec<(Tick, u64)>,
    /// 录像的终局：(tick, 胜者, 终局哈希)。`None` = 对局还没打完
    recorded_end: Option<(Tick, Option<u8>, u64)>,
    /// 开局世界哈希：回放的起点校验（模拟版本一变，录像立刻会被拒绝而不是悄悄错放）
    start_hash: u64,
    /// 哈希检查点间隔（0 = 不记）；默认 [`HASH_CHECKPOINT_EVERY`]
    checkpoint_every: Tick,
    /// 因队列上限被丢弃的帧数（背压信号；>0 说明该玩家跟不上）
    dropped: BTreeMap<PlayerId, u64>,
    /// 已下发的基线状态：增量 diff 的参照，也是丢帧后判断"要不要关键帧"的依据
    sent: BTreeMap<PlayerId, BTreeMap<EntityId, EntityState>>,
    /// 每队的"最后所见"台账（残影数据源）：敌方**建筑**最后一次实见时的状态。
    /// 只在实见时刷新；隐藏期间冻结；实体消失后保留到原址再次被照亮（见
    /// [`update_last_seen`]）。同队玩家共享一份——队伍共享视野，记忆也共享
    last_seen: Vec<BTreeMap<EntityId, EntityState>>,
    /// 该玩家下一帧必须发全量（丢过帧 / 刚连上 / 重连）
    needs_keyframe: BTreeMap<PlayerId, bool>,
    /// 该玩家已接受的最后一个命令 seq（定序契约：同玩家只接受严格递增）
    last_seq: BTreeMap<PlayerId, u64>,
    /// 待生效命令，键为 `(玩家, seq)`：**迭代序即应用序**，
    /// 于是"谁的网络包先到"不影响模拟结果（见 [`Match::tick`]）
    pending: BTreeMap<(PlayerId, u64), Vec<SimOrder>>,
    /// 生效期被模拟层拒绝的命令（合法的迟到命令：目标已死/越界），只留最近若干条
    apply_errors: Vec<(Tick, PlayerId, ApplyError)>,
    apply_error_total: u64,
    game_over_sent: bool,
}

impl Match {
    pub fn new_3v3() -> Self {
        let world = World::new_single_lane_3v3();
        // 槽位 → 英雄：按 owner 反查（英雄 id 的分配序是实现细节，不该在这里复刻）
        let slots: Vec<Slot> = (0..6u8)
            .map(|p| {
                let hero = world
                    .entities
                    .iter()
                    .find(|e| e.kind == Kind::Hero && e.owner == Some(p))
                    .unwrap_or_else(|| panic!("玩家 {p} 应有一个英雄"))
                    .id;
                Slot {
                    player: p,
                    team: p / 3,
                    hero,
                }
            })
            .collect();
        let mut outbox = BTreeMap::new();
        for s in &slots {
            outbox.insert(
                s.player,
                vec![ServerMsg::Welcome {
                    player: s.player,
                    tick_rate: TICK_RATE_HZ,
                    hero: s.hero,
                }],
            );
        }
        let mut m = Self {
            world,
            slots,
            outbox,
            replay: Vec::new(),
            replay_truncated: false,
            checkpoints: Vec::new(),
            recorded_end: None,
            start_hash: 0,
            checkpoint_every: HASH_CHECKPOINT_EVERY,
            dropped: BTreeMap::new(),
            sent: BTreeMap::new(),
            last_seen: vec![BTreeMap::new(), BTreeMap::new()],
            needs_keyframe: BTreeMap::new(),
            last_seq: BTreeMap::new(),
            pending: BTreeMap::new(),
            apply_errors: Vec::new(),
            apply_error_total: 0,
            game_over_sent: false,
        };
        m.start_hash = m.world.hash();
        m.checkpoints.push((0, m.start_hash)); // tick 0 的检查点：起点本身也要可校验
        m
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    /// 直接改写世界（仅测试/无头工具编排用；正常流程只经 submit/tick）
    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }

    /// 至今已生效的命令流（录像的本体）
    pub fn replay(&self) -> &[RecordedOrder] {
        &self.replay
    }

    /// 设置哈希检查点间隔（tick）；`0` = 关闭（省 CPU）。
    ///
    /// 定位疑难 bug 时把它设成 1（逐 tick 记账），录像就能精确到"哪一 tick 开始不一样"。
    /// 关闭后导出的录像仍能重放，但只能比对终局，无法判定中途是否跑偏
    pub fn set_hash_checkpoints(&mut self, every: Tick) {
        self.checkpoint_every = every;
        self.checkpoints.clear();
        if every > 0 {
            self.checkpoints.push((0, self.start_hash));
        }
    }

    /// 导出录像文档；对局未结束或记录被截断时返回 None。
    ///
    /// 之所以在这里做「要么完整、要么不给」的判断，是因为半份录像比没有录像更危险：
    /// 它会被当成完整对局去复现，然后得出错误结论
    pub fn replay_doc(&self) -> Option<w3replay::Replay> {
        let (end_tick, winner, end_hash) = self.recorded_end?;
        if self.replay_truncated {
            return None;
        }
        let slots = self
            .slots
            .iter()
            .map(|s| w3replay::SlotInfo {
                player: s.player,
                team: s.team,
                hero: s.hero,
            })
            .collect();
        let mut records = Vec::with_capacity(self.replay.len() + self.checkpoints.len() + 1);
        // 记录按 tick 单调输出。同一 tick 内**命令必须排在检查点之前**：
        // 检查点记的是"这一步算完之后"的哈希，先比哈希再应用命令必然对不上。
        let (mut ci, mut pi) = (0usize, 0usize);
        while ci < self.checkpoints.len() || pi < self.replay.len() {
            let take_cp = match (self.checkpoints.get(ci), self.replay.get(pi)) {
                (Some((ct, _)), Some(o)) => *ct < o.tick,
                (Some(_), None) => true,
                _ => false,
            };
            if take_cp {
                let (tick, hash) = self.checkpoints[ci];
                records.push(w3replay::Record::Checkpoint { tick, hash });
                ci += 1;
            } else {
                let o = self.replay[pi];
                records.push(w3replay::Record::Order(w3replay::OrderRecord {
                    tick: o.tick,
                    player: o.player,
                    seq: o.seq,
                    order: order_to_wire(&o.order),
                }));
                pi += 1;
            }
        }
        records.push(w3replay::Record::End {
            tick: end_tick,
            winner,
            hash: end_hash,
        });
        Some(w3replay::Replay {
            tick_rate: TICK_RATE_HZ,
            hash_every: self.checkpoint_every,
            setup: w3replay::Setup::SingleLane3v3,
            start_hash: self.start_hash,
            slots,
            records,
        })
    }

    pub fn slot_of(&self, player: PlayerId) -> Option<&Slot> {
        self.slots.iter().find(|s| s.player == player)
    }

    /// 提交命令批（seq 由服务器按该玩家自增），等价于
    /// `submit_seq(player, 上一条 + 1, orders)`。工具与测试用这个入口即可
    pub fn submit(&mut self, player: PlayerId, orders: &[SimOrder]) -> Vec<Reject> {
        let seq = self.last_seq.get(&player).copied().unwrap_or(0) + 1;
        self.submit_seq(player, seq, orders)
    }

    /// 提交命令批并指定序号：**校验所有权、按 seq 入队，等到 tick 边界才生效**。
    /// 返回被当场拒的命令（顺序对应）；生效期的拒绝见 [`Match::take_apply_errors`]。
    ///
    /// 定序契约在本层强制，而不是交给传输层：
    /// - 同玩家的 `seq` 必须严格递增，重复/倒退一律 [`Reject::StaleSeq`]——
    ///   迟到包不可能覆盖新命令，重放的命令流也不会被二次注入；
    /// - 应用顺序只由 `(player, seq)` 决定，与调用/到达顺序无关，
    ///   所以两个实例收到同一批命令的任何排列都会收敛到同一世界（可测：见
    ///   `submit_order_across_players_does_not_change_outcome`）。
    pub fn submit_seq(&mut self, player: PlayerId, seq: u64, orders: &[SimOrder]) -> Vec<Reject> {
        if self.slot_of(player).is_none() {
            return vec![Reject::NoSuchPlayer(player)];
        }
        let last = self.last_seq.get(&player).copied().unwrap_or(0);
        if seq <= last {
            return vec![Reject::StaleSeq { got: seq, last }];
        }
        // 刷包防护：单 tick 配额（含已排队未生效的）
        let queued = self.queued_orders(player);
        if queued + orders.len() > MAX_ORDERS_PER_TICK {
            return vec![Reject::OrderBudget {
                cap: MAX_ORDERS_PER_TICK,
            }];
        }
        let mut rejects = Vec::new();
        let mut accepted = Vec::new();
        // 攻击目标校验用：该玩家所属队伍的可见集合（受理时口径，纯函数于当前世界）。
        // 玩家在局已在前面上方校验过，这里直接取
        let team = self
            .slot_of(player)
            .unwrap_or_else(|| panic!("submit_seq 前置校验已保证玩家 {player} 在局"))
            .team;
        let vis = visible_ids(&self.world, team);
        for &o in orders {
            let actor = match o {
                SimOrder::Move { unit, .. }
                | SimOrder::Attack { unit, .. }
                | SimOrder::Stop { unit } => unit,
            };
            // 三态：不存在/无主 → NoSuchUnit；属于别人 → NotYourUnit；属于你 → 受理。
            // 合成一个 bool 会把"我的英雄已阵亡"报成"不是你的单位"，
            // 而这两件事对玩家是完全不同的问题。
            match self.world.entity(actor).and_then(|e| e.owner) {
                None => rejects.push(Reject::NoSuchUnit(actor)),
                Some(owner) if owner == player => {
                    // 敌方攻击目标必须此刻可见（隐身/雾外/残影/不存在一律同码）。
                    // 这道闸不做的话，改包客户端拿一串 id 挨个攻击试探，
                    // 单位的移动行为就是免费的隐身探测器。己方目标恒可见，不拦
                    if let SimOrder::Attack { target, .. } = o {
                        let enemy = self.world.entity(target).is_none_or(|t| t.team != team);
                        if enemy && !vis.contains(&target) {
                            rejects.push(Reject::UnseenTarget(target));
                            continue;
                        }
                    }
                    accepted.push(o);
                }
                Some(_) => rejects.push(Reject::NotYourUnit(actor)),
            }
        }
        self.last_seq.insert(player, seq);
        if !accepted.is_empty() {
            self.pending.insert((player, seq), accepted);
        }
        rejects
    }

    /// 该队伍此刻的可见实体 id 集合（几何判定；台账口径的唯一来源）
    pub fn visible_ids(&self, team: u8) -> BTreeSet<EntityId> {
        visible_ids(&self.world, team)
    }

    /// 该队伍此刻的完整可见状态（与下发口径同源：实见 ∪ 冻结残影）。
    /// 台账在 [`Match::tick`] 里刷新，两次 tick 之间查询时残影口径与上一帧一致
    pub fn visible_state(&self, team: u8) -> BTreeMap<EntityId, EntityState> {
        let vis = visible_ids(&self.world, team);
        compose_view(&self.world, &vis, &self.last_seen[team as usize])
    }

    /// 该玩家因队列上限被丢弃的帧数（0 = 从未落后）
    pub fn dropped_snapshots(&self, player: PlayerId) -> u64 {
        self.dropped.get(&player).copied().unwrap_or(0)
    }

    /// 生效期被模拟层拒绝的命令（最近 [`APPLY_ERROR_KEEP`] 条）——
    /// 与 `submit` 的当场拒绝区分：这类命令当时合法，生效时目标已不可用
    pub fn apply_errors(&self) -> &[(Tick, PlayerId, ApplyError)] {
        &self.apply_errors
    }

    /// 取走生效期拒绝记录（传输层每 tick 汇总用）
    pub fn take_apply_errors(&mut self) -> Vec<(Tick, PlayerId, ApplyError)> {
        std::mem::take(&mut self.apply_errors)
    }

    /// 累计生效期拒绝数（记录本身会被滚动丢弃，计数不丢）
    pub fn apply_error_count(&self) -> u64 {
        self.apply_error_total
    }

    /// 尚未生效的待处理命令批数（测试断言"命令确实排在 tick 边界"）
    pub fn pending_batches(&self) -> usize {
        self.pending.len()
    }

    /// 该玩家本 tick 已排队、尚未生效的命令条数
    fn queued_orders(&self, player: PlayerId) -> usize {
        self.pending
            .range((player, 0)..=(player, u64::MAX))
            .map(|(_, v)| v.len())
            .sum()
    }

    /// 标记该玩家下一帧必须全量重发（传输层丢帧、重连、观战加入时调用）
    pub fn mark_needs_keyframe(&mut self, player: PlayerId) {
        self.needs_keyframe.insert(player, true);
    }

    /// 清空该玩家待发积压并重新下发 Welcome。
    /// 新连接（或未来重连）时用：占位期间攒下的旧快照对新人毫无意义。
    pub fn reset_outbox(&mut self, player: PlayerId) {
        if let Some(hero) = self.slot_of(player).map(|s| s.hero) {
            if let Some(q) = self.outbox.get_mut(&player) {
                q.clear();
                q.push(ServerMsg::Welcome {
                    player,
                    tick_rate: TICK_RATE_HZ,
                    hero,
                });
            }
        }
        self.dropped.remove(&player);
        // 基线作废：新连接的第一帧必须是关键帧
        self.sent.remove(&player);
        self.needs_keyframe.insert(player, true);
        // 新连接的命令流从 seq 1 重新开始：不清零会把重连者的首批命令全判为过期
        self.last_seq.remove(&player);
        self.pending.retain(|(p, _), _| *p != player);
    }

    /// 推进一个 tick：**命令生效 → 模拟 → 按玩家 diff → 入队**（终局补发 GameOver）
    ///
    /// 下发策略：该玩家的错峰关键帧 tick、或丢过帧/刚连上时发全量
    /// [`Snapshot`] 关键帧；其余 tick 发 [`Delta`]（只带 removed + 变化的实体 + 事件），
    /// 完全没有变化且无事件时**一个字节都不发**。
    pub fn tick(&mut self) {
        if self.world.winner.is_some() && self.game_over_sent {
            return;
        }
        // —— 命令生效：迭代序 = (player, seq) 升序，与提交顺序无关 ——
        let eff_tick = self.world.tick + 1;
        for ((player, seq), orders) in std::mem::take(&mut self.pending) {
            for o in orders {
                match self.world.apply(o) {
                    Ok(()) => {
                        if self.replay.len() >= MAX_RECORDED_ORDERS {
                            // 刷包把录像撑爆：停记并标记，导出的录像会因此被拒
                            self.replay_truncated = true;
                        } else {
                            self.replay.push(RecordedOrder {
                                tick: eff_tick,
                                player,
                                seq,
                                order: o,
                            });
                        }
                    }
                    Err(e) => {
                        self.apply_error_total += 1;
                        if self.apply_errors.len() >= APPLY_ERROR_KEEP {
                            self.apply_errors.remove(0); // 只留最近的，计数不受影响
                        }
                        self.apply_errors.push((eff_tick, player, e));
                    }
                }
            }
        }

        // ★ tick 开始时的可见集合（按 id）：事件的唯一判定基准。
        // 不能等到 step 之后再用下标对齐——死者已被 step 内部清理，下标会整体前移。
        let pre: Vec<BTreeSet<EntityId>> =
            (0..2).map(|team| visible_ids(&self.world, team)).collect();

        let events = self.world.step();

        // 录像检查点：这一步之后的世界哈希（错峰不需要——它不是下发，只是本地记账）
        if self.checkpoint_every > 0 && self.world.tick.is_multiple_of(self.checkpoint_every) {
            self.checkpoints.push((self.world.tick, self.world.hash()));
        }

        // tick 结束时的可见集合：下发口径（客户端看到的当下战场）
        let post: Vec<BTreeSet<EntityId>> =
            (0..2).map(|team| visible_ids(&self.world, team)).collect();

        // 每队只算一次实体表与事件流，玩家之间共享（同队视野相同）。
        // 先刷新"最后所见"台账，再按 实见 ∪ 冻结残影 组出下发口径
        for (team, vis) in post.iter().enumerate() {
            update_last_seen(&self.world, team as u8, vis, &mut self.last_seen[team]);
        }
        let entities_of: Vec<BTreeMap<EntityId, EntityState>> = post
            .iter()
            .enumerate()
            .map(|(team, vis)| compose_view(&self.world, vis, &self.last_seen[team]))
            .collect();
        let events_of: Vec<Vec<GameEvent>> =
            pre.iter().map(|vis| filter_events(&events, vis)).collect();

        let roster: Vec<(PlayerId, usize)> = self
            .slots
            .iter()
            .map(|s| (s.player, s.team as usize))
            .collect();
        let tick = self.world.tick;
        for (player, t) in roster {
            let cur = &entities_of[t];
            let evs = &events_of[t];
            let keyframe = self
                .needs_keyframe
                .get(&player)
                .copied()
                .unwrap_or(true)
                // 错峰：按玩家 id 偏移关键帧相位，避免 6 个玩家每 5 s 同时收全量
                // 形成周期性突发（总量不变，峰值带宽降到 1/6）
                || (tick + player as Tick).is_multiple_of(KEYFRAME_INTERVAL);

            if keyframe {
                self.needs_keyframe.insert(player, false);
                self.sent.insert(player, cur.clone());
                self.push_bounded(
                    player,
                    ServerMsg::Snapshot(Snapshot {
                        tick,
                        entities: cur.values().copied().collect(),
                        events: evs.clone(),
                    }),
                );
                continue;
            }

            let Some(prev) = self.sent.get(&player) else {
                // 无基线（不该发生：reset/首帧都强制关键帧）——保守起见当关键帧处理
                self.needs_keyframe.insert(player, false);
                self.sent.insert(player, cur.clone());
                self.push_bounded(
                    player,
                    ServerMsg::Snapshot(Snapshot {
                        tick,
                        entities: cur.values().copied().collect(),
                        events: evs.clone(),
                    }),
                );
                continue;
            };

            let removed: Vec<EntityId> = prev
                .keys()
                .filter(|id| !cur.contains_key(id))
                .copied()
                .collect();
            let upsert: Vec<EntityState> = cur
                .values()
                .filter(|st| prev.get(&st.id) != Some(st))
                .copied()
                .collect();

            if removed.is_empty() && upsert.is_empty() && evs.is_empty() {
                continue; // 静止 tick：不发包（带宽治理的主要来源）
            }
            self.sent.insert(player, cur.clone());
            self.push_bounded(
                player,
                ServerMsg::Delta(Delta {
                    tick,
                    removed,
                    upsert,
                    events: evs.clone(),
                }),
            );
        }
        if let Some(winner) = self.world.winner {
            // 终局快照：录像的收尾（胜者 + 终局哈希，二者都用于回放的最终断言）
            if self.recorded_end.is_none() {
                self.recorded_end = Some((self.world.tick, Some(winner), self.world.hash()));
            }
            for s in &self.slots {
                self.outbox
                    .get_mut(&s.player)
                    .expect("槽位建表时已插入")
                    .push(ServerMsg::GameOver { winner });
            }
            self.game_over_sent = true;
        }
    }

    /// 入队，并把该玩家的帧数压回上限（丢最旧；Welcome/GameOver 永不丢）。
    /// 一旦发生丢弃，该玩家的增量基线就断了 —— 标记下一帧必须全量重发
    fn push_bounded(&mut self, player: PlayerId, msg: ServerMsg) {
        fn is_frame(m: &ServerMsg) -> bool {
            matches!(m, ServerMsg::Snapshot(_) | ServerMsg::Delta(_))
        }
        let q = self.outbox.get_mut(&player).expect("槽位建表时已插入");
        q.push(msg);
        let mut over = q
            .iter()
            .filter(|m| is_frame(m))
            .count()
            .saturating_sub(MAX_QUEUED_FRAMES);
        if over == 0 {
            return;
        }
        let dropped = over;
        q.retain(|m| {
            if over > 0 && is_frame(m) {
                over -= 1;
                false
            } else {
                true
            }
        });
        *self.dropped.entry(player).or_insert(0) += dropped as u64;
        self.needs_keyframe.insert(player, true);
    }

    /// 取走该玩家待发的全部下行消息（传输层只需搬运这个）。
    /// 未知玩家返回空表而不 panic——玩家 id 来自会话，传输层不该能把进程搞崩
    pub fn drain(&mut self, player: PlayerId) -> Vec<ServerMsg> {
        match self.outbox.get_mut(&player) {
            Some(q) => std::mem::take(q),
            None => Vec::new(),
        }
    }
}

fn kind_of(k: Kind) -> EntityKind {
    match k {
        Kind::Ancient => EntityKind::Ancient,
        Kind::Hero => EntityKind::Hero,
        Kind::Melee => EntityKind::Melee,
    }
}

/// 模拟实体 → 线上实体状态（下发口径的唯一投影点；残影由 [`compose_view`] 另行标旗）
fn state_of(e: &w3sim::Entity) -> EntityState {
    EntityState {
        id: e.id,
        kind: kind_of(e.kind),
        team: e.team,
        x: quant::encode_pos(e.x),
        y: quant::encode_pos(e.y),
        hp: e.hp,
        max_hp: def(e.kind).max_hp,
        ghost: false,
    }
}

/// 队伍视野集合（按 id）：己方恒真；敌方须在某己方存活单位的视野圆内。
/// **隐身敌方只认真视圈**（`Def.true_sight`）：普通视野照得见它的圈和
/// 真视圈是两回事——隐身单位站在你眼皮底下也不可见，除非有真视哨兵。
/// 只收存活己方单位做哨兵——死者不提供视野/真视
fn visible_ids(world: &World, team: u8) -> BTreeSet<EntityId> {
    // 己方存活单位的位置 + 视野 + 真视（按 id 序收集，纪律同模拟层）
    let seers: Vec<(f32, f32, f32, f32)> = world
        .entities
        .iter()
        .filter(|e| e.team == team && e.is_alive())
        .map(|e| (e.x, e.y, def(e.kind).vision, def(e.kind).true_sight))
        .collect();
    let mut vis = BTreeSet::new();
    for e in &world.entities {
        if !e.is_alive() {
            continue;
        }
        if e.team == team {
            vis.insert(e.id);
            continue;
        }
        let seen = seers.iter().any(|&(sx, sy, vision, true_sight)| {
            let (dx, dy) = (e.x - sx, e.y - sy);
            let d2 = dx * dx + dy * dy;
            if e.invisible {
                true_sight > 0.0 && d2 <= true_sight * true_sight // 隐身：只有真视圈照得出来
            } else {
                d2 <= vision * vision
            }
        });
        if seen {
            vis.insert(e.id);
        }
    }
    vis
}

/// 下发口径：实见实体（`ghost=false`）∪ 隐藏建筑的冻结残影（`ghost=true`）。
///
/// 台账里"当前不可见"的条目就是残影；同 id 永远以实见优先（实见先入表，
/// 残影只补差集）。残影期间状态逐位不变——它就是台账里的那份冻结值
fn compose_view(
    world: &World,
    vis: &BTreeSet<EntityId>,
    ledger: &BTreeMap<EntityId, EntityState>,
) -> BTreeMap<EntityId, EntityState> {
    let mut cur: BTreeMap<EntityId, EntityState> = world
        .entities
        .iter()
        .filter(|e| vis.contains(&e.id))
        .map(|e| (e.id, state_of(e)))
        .collect();
    for (id, seen) in ledger {
        if !cur.contains_key(id) {
            let mut ghost = *seen;
            ghost.ghost = true;
            cur.insert(*id, ghost);
        }
    }
    cur
}

/// 刷新一队的"最后所见"台账（残影数据源）。确定性：只做集合运算，无顺序效应。
///
/// - 实见（在场且可见）→ 刷新为实况；
/// - 敌方建筑隐藏 → 保留旧值不动（冻结——这就是"最后所见"的本体）；
/// - 敌方单位隐藏 → 移除（单位无残影，走出视野即从画面消失）；
/// - 实体已从世界消失（雾中阵亡被清理）→ 残影保留到**原址再次被照亮**，
///   照亮即清除：不去看，"那里曾有建筑"的记忆就一直留着。
fn update_last_seen(
    world: &World,
    team: u8,
    vis: &BTreeSet<EntityId>,
    ledger: &mut BTreeMap<EntityId, EntityState>,
) {
    for e in &world.entities {
        if e.team == team {
            continue; // 己方恒可见，不需要残影记忆
        }
        if vis.contains(&e.id) {
            ledger.insert(e.id, state_of(e));
        } else if e.kind != Kind::Ancient {
            ledger.remove(&e.id);
        }
        // 敌方建筑隐藏：保留冻结旧值（从未实见过则台账里本来就没有它）
    }
    ledger.retain(|id, st| world.entity(*id).is_some() || !spot_visible(world, team, st.x, st.y));
}

/// 某点是否被该队的视野照亮（残影的"原址复查"判定）。
///
/// 坐标用残影里存的量化值：与泄漏 oracle 的 [`entity_check`] 同一容差（+1 LSB），
/// 两边必须一致，否则边界上一边判"已照亮"、一边判"还在雾里"，对不上账
fn spot_visible(world: &World, team: u8, x: i16, y: i16) -> bool {
    let (x, y) = (quant::decode_pos(x), quant::decode_pos(y));
    world.entities.iter().any(|a| {
        if a.team != team || !a.is_alive() {
            return false;
        }
        let (dx, dy) = (x - a.x, y - a.y);
        let vis = def(a.kind).vision + 1.0;
        dx * dx + dy * dy <= vis * vis
    })
}

/// 事件过滤：一方可见即下发，不可见一方的 id 脱敏为 [`UNKNOWN_ENTITY`]。
/// 双方都在雾里的战斗整条丢弃（与玩家无关，不该占用任何字节）
fn filter_events(events: &[SimEvent], pre: &BTreeSet<EntityId>) -> Vec<GameEvent> {
    let mut out = Vec::new();
    for ev in events {
        match *ev {
            SimEvent::Damage {
                source,
                target,
                amount,
            } => {
                let (s, t) = (pre.contains(&source), pre.contains(&target));
                if !s && !t {
                    continue;
                }
                out.push(GameEvent::Damage {
                    source: if s { source } else { UNKNOWN_ENTITY },
                    target: if t { target } else { UNKNOWN_ENTITY },
                    amount,
                });
            }
            SimEvent::Died { unit, killer } => {
                if !pre.contains(&unit) {
                    continue; // 没见过它生，就不告诉它死
                }
                out.push(GameEvent::Died {
                    unit,
                    // 凶手不可见 → 置 None：否则等于白送隐藏单位的 id
                    killer: killer.filter(|k| pre.contains(k)),
                });
            }
        }
    }
    out
}

/// 事件里出现的实体 id（用于泄漏审计）
pub fn event_ids(ev: &GameEvent) -> Vec<EntityId> {
    match *ev {
        GameEvent::Damage { source, target, .. } => vec![source, target],
        GameEvent::Died { unit, killer } => {
            let mut v = vec![unit];
            if let Some(k) = killer {
                v.push(k);
            }
            v
        }
    }
}

/// ★ 泄漏校验器（ARCHITECTURE §6.1 的可复用实现；测试、CI 与 `w3cli sim` 共用）：
///
/// 三项独立断言，任何一项不满足都是泄漏：
/// 1. **实体**：快照里每个敌方实体都必须真的在某己方存活单位视野内（几何 oracle，
///    与过滤代码独立实现）；残影条目（`ghost=true`）豁免本项，改受第 2 项约束；
/// 2. **残影**：确在雾中（`post_visible` 不含它——可见却按残影下发即漏刷新），
///    且逐位冻结于最后一次实见（见 [`ViewAudit`] 的基准重建）；
/// 3. **事件负载**：事件里出现的每个 id 必须 ∈ 本快照实体集合 ∪ `pre_visible`
///    ∪ `{UNKNOWN_ENTITY}`。`pre_visible` 是 tick 开始时的可见集合（调用方在
///    `tick()` 之前用 [`Match::visible_ids`] 取得）——本 tick 开始时看得见、随即
///    阵亡并被清理的实体，允许出现在 Died 事件里；除此之外的 id 都是越界。
///
/// 注：`pre_visible` 是"该玩家此刻合法已知"的上界，所以断言 2 不会放过
/// "本 tick 才进入视野的隐藏单位"——它不在 tick 前的集合里。
/// 单个实体的几何可见性判定（oracle 的原子断言）。
/// 隐身目标只有真视圈能通过（与过滤实现同语义、独立重算的几何）
fn entity_check(world: &World, team: u8, e: &EntityState, tick: Tick) -> Result<(), Leak> {
    if e.team == team {
        return Ok(()); // 己方恒可见
    }
    let (ex, ey) = (quant::decode_pos(e.x), quant::decode_pos(e.y));
    let invisible = world.entity(e.id).is_some_and(|t| t.invisible);
    for a in &world.entities {
        if a.team != team || !a.is_alive() {
            continue;
        }
        let (dx, dy) = (ex - a.x, ey - a.y);
        // 隐身目标换用真视圈；+1 是 i16 量化半格容差（0 半径不放大）
        let r = if invisible {
            def(a.kind).true_sight
        } else {
            def(a.kind).vision
        };
        let vis = if r > 0.0 { r + 1.0 } else { 0.0 };
        if vis > 0.0 && dx * dx + dy * dy <= vis * vis {
            return Ok(());
        }
    }
    Err(Leak {
        tick,
        team,
        entity: e.id,
        what: LeakKind::Entity,
    })
}

/// 事件负载 id 白名单判定：`allowed` = 该玩家此刻合法已知的 id 集合
fn event_check(
    ev: &GameEvent,
    team: u8,
    tick: Tick,
    allowed: &BTreeSet<EntityId>,
) -> Result<(), Leak> {
    for id in event_ids(ev) {
        if id == UNKNOWN_ENTITY || allowed.contains(&id) {
            continue;
        }
        return Err(Leak {
            tick,
            team,
            entity: id,
            what: LeakKind::EventRef,
        });
    }
    Ok(())
}

pub fn verify_snapshot_visibility(
    world: &World,
    team: u8,
    pre_visible: &BTreeSet<EntityId>,
    post_visible: &BTreeSet<EntityId>,
    snap: &Snapshot,
) -> Result<(), Leak> {
    // —— 断言 1：实体几何可见（实见走几何 oracle，残影走形状检查）——
    for e in &snap.entities {
        if e.ghost {
            ghost_shape_check(team, post_visible, e, snap.tick)?;
        } else {
            entity_check(world, team, e, snap.tick)?;
        }
    }
    // —— 断言 2：事件负载不得引用未知 id ——
    let mut allowed = pre_visible.clone();
    allowed.extend(snap.entities.iter().map(|e| e.id));
    for ev in &snap.events {
        event_check(ev, team, snap.tick, &allowed)?;
    }
    Ok(())
}

/// 残影的结构检查（与冻结值无关的部分）：
/// - 己方实体不可能有残影——恒可见，没有"最后所见"一说；
/// - 实体此刻在可见集合里就必须以实见下发，仍按残影即漏刷新（正确性也是泄漏面：
///   残影语义被破坏的下一站就是把"实况"藏进残影里下发）
fn ghost_shape_check(
    team: u8,
    post_visible: &BTreeSet<EntityId>,
    e: &EntityState,
    tick: Tick,
) -> Result<(), Leak> {
    if e.team == team || post_visible.contains(&e.id) {
        return Err(Leak {
            tick,
            team,
            entity: e.id,
            what: LeakKind::GhostLive,
        });
    }
    Ok(())
}

/// 残影冻结检查：残影必须逐位等于"最后一次实见"（旗标除外）。
/// 没有实见来源的残影同样算泄漏——服务器凭空透露了一个从未照亮的实体
fn ghost_frozen_check(
    last_live: &BTreeMap<EntityId, EntityState>,
    team: u8,
    tick: Tick,
    e: &EntityState,
) -> Result<(), Leak> {
    let mut frozen = match last_live.get(&e.id) {
        Some(s) => *s,
        None => {
            return Err(Leak {
                tick,
                team,
                entity: e.id,
                what: LeakKind::GhostDrift,
            })
        }
    };
    frozen.ghost = true;
    if frozen != *e {
        return Err(Leak {
            tick,
            team,
            entity: e.id,
            what: LeakKind::GhostDrift,
        });
    }
    Ok(())
}

/// 客户端视角回放器（泄漏审计与测试共用）：
/// 按收到的帧重建"该玩家应该知道的状态"，同时逐条校验其合法性。
///
/// 断言：upsert 的敌方实体几何可见；残影**确在雾中**（`post_visible` 不含它）且
/// **逐位冻结**于最后一次实见；removed 必须是**该玩家已知**的 id
/// （否则等于提示"某个你没见过的东西消失了"）；事件 id ∈ 已知 ∪ tick 前可见 ∪ 哨兵。
///
/// 残影冻结的对账基准由**下行帧本身**重建（独立于服务器台账）：关键帧自包含、
/// 整体重建基准，其中的残影条目没有记忆可比（重连冷启动，只做形状检查）；
/// 其后增量链上的残影条目则要求逐位等于基准——"雾中刷新"在这里被抓现行。
pub struct ViewAudit {
    pub team: u8,
    pub known: BTreeMap<EntityId, EntityState>,
    /// 残影对账基准：每个敌方实体最后一次实见（ghost=false）的状态
    last_live: BTreeMap<EntityId, EntityState>,
}

impl ViewAudit {
    pub fn new(team: u8) -> Self {
        Self {
            team,
            known: BTreeMap::new(),
            last_live: BTreeMap::new(),
        }
    }

    pub fn apply_snapshot(
        &mut self,
        world: &World,
        pre_visible: &BTreeSet<EntityId>,
        post_visible: &BTreeSet<EntityId>,
        snap: &Snapshot,
    ) -> Result<(), Leak> {
        verify_snapshot_visibility(world, self.team, pre_visible, post_visible, snap)?;
        // 关键帧自包含：实见条目整体替换基准；残影条目无基准可比（冷启动）
        self.last_live = snap
            .entities
            .iter()
            .filter(|e| !e.ghost && e.team != self.team)
            .map(|e| (e.id, *e))
            .collect();
        w3proto::apply_snapshot(&mut self.known, snap);
        Ok(())
    }

    pub fn apply_delta(
        &mut self,
        world: &World,
        pre_visible: &BTreeSet<EntityId>,
        post_visible: &BTreeSet<EntityId>,
        d: &Delta,
    ) -> Result<(), Leak> {
        for e in &d.upsert {
            if e.ghost {
                ghost_shape_check(self.team, post_visible, e, d.tick)?;
                ghost_frozen_check(&self.last_live, self.team, d.tick, e)?;
            } else {
                entity_check(world, self.team, e, d.tick)?;
            }
        }
        for id in &d.removed {
            if !self.known.contains_key(id) {
                return Err(Leak {
                    tick: d.tick,
                    team: self.team,
                    entity: *id,
                    what: LeakKind::PhantomRemove,
                });
            }
        }
        let mut allowed = pre_visible.clone();
        allowed.extend(self.known.keys().copied());
        for ev in &d.events {
            event_check(ev, self.team, d.tick, &allowed)?;
        }
        // 校验通过才落账：removed 的实体不再是合法的残影来源；
        // 实见条目刷新基准——下一次成影必须冻结在这份值上
        for id in &d.removed {
            self.last_live.remove(id);
        }
        for e in &d.upsert {
            if !e.ghost && e.team != self.team {
                self.last_live.insert(e.id, *e);
            }
        }
        d.apply_to(&mut self.known);
        Ok(())
    }
}

/// 泄漏种类
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeakKind {
    /// 快照里出现了视野外的实体
    Entity,
    /// 事件负载引用了既不在已知集合、也非 tick 前可见的 id
    EventRef,
    /// 增量要求删除一个该玩家从未见过的实体（等于提示"那里有东西消失了"）
    PhantomRemove,
    /// 残影本应实见：实体已被照亮（或根本是自己人），却仍按残影下发
    GhostLive,
    /// 残影不冻结：携带了最后所见之外的信息，或压根没有实见来源
    GhostDrift,
}

/// 一次可见性泄漏（含定位信息）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Leak {
    pub tick: Tick,
    pub team: u8,
    pub entity: EntityId,
    pub what: LeakKind,
}

impl std::fmt::Display for Leak {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.what {
            LeakKind::Entity => write!(
                f,
                "泄漏：tick {} 队伍 {} 的快照包含不可见实体 {}",
                self.tick, self.team, self.entity
            ),
            LeakKind::EventRef => write!(
                f,
                "泄漏：tick {} 队伍 {} 的事件引用了不可见实体 {}",
                self.tick, self.team, self.entity
            ),
            LeakKind::PhantomRemove => write!(
                f,
                "泄漏：tick {} 队伍 {} 被要求删除未知实体 {}",
                self.tick, self.team, self.entity
            ),
            LeakKind::GhostLive => write!(
                f,
                "泄漏：tick {} 队伍 {} 的实体 {} 已在视野内却仍按残影下发",
                self.tick, self.team, self.entity
            ),
            LeakKind::GhostDrift => write!(
                f,
                "泄漏：tick {} 队伍 {} 的残影 {} 携带了最后所见之外的信息",
                self.tick, self.team, self.entity
            ),
        }
    }
}

/// 服务端机器人（无头对局/测试用；确定性：无随机，平局取 id 序靠前）
pub mod bots {
    use super::*;
    use w3sim::anchors;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Policy {
        /// 全队推进：优先攻击 600 内最近敌人，否则冲敌方古树
        Push,
        /// 挂机（不发指令）
        Passive,
    }

    /// 生成本 tick 各玩家命令（决策节流：每 20 tick 一次）
    pub fn orders(m: &Match, team0: Policy, team1: Policy) -> Vec<(PlayerId, SimOrder)> {
        if !m.world().tick.is_multiple_of(20) {
            return Vec::new();
        }
        let mut out = Vec::new();
        for s in &m.slots {
            let policy = if s.team == 0 { team0 } else { team1 };
            if policy == Policy::Passive {
                continue;
            }
            let Some(order) = push_order(m, s) else {
                continue;
            };
            out.push((s.player, order));
        }
        out
    }

    fn push_order(m: &Match, s: &Slot) -> Option<SimOrder> {
        let w = m.world();
        let hero = w.entity(s.hero)?;
        if !hero.is_alive() {
            return None;
        }
        // 只打**本队看得见**的目标：服务器会拒掉对隐身/雾外单位的攻击指令
        // （UnseenTarget），机器人无视野硬点只会白吃拒绝
        let vis = m.visible_ids(s.team);
        // 600 内最近可见敌方（id 序破平局；隐身敌人天然不在集合里）
        let mut best: Option<(f32, EntityId)> = None;
        for e in &w.entities {
            if !e.is_alive() || e.team == s.team || e.kind == Kind::Ancient {
                continue;
            }
            if !vis.contains(&e.id) {
                continue;
            }
            let (dx, dy) = (e.x - hero.x, e.y - hero.y);
            let d2 = dx * dx + dy * dy;
            if d2 > 600.0 * 600.0 {
                continue;
            }
            if best.map(|(bd, _)| d2 < bd).unwrap_or(true) {
                best = Some((d2, e.id));
            }
        }
        if let Some((_, id)) = best {
            return Some(SimOrder::Attack {
                unit: s.hero,
                target: id,
            });
        }
        // 无可见目标 → 冲敌方古树：看得见就点它，看不见就走过去。
        // 古树坐标是静态地图数据（公开情报），走位不构成信息泄漏；
        // 索敌半径 600 < 英雄视野 1200，走到跟前古树必然已进视野
        let ancient = enemy_ancient(s.team);
        if vis.contains(&ancient) {
            Some(SimOrder::Attack {
                unit: s.hero,
                target: ancient,
            })
        } else {
            let (x, y) = if s.team == 0 {
                anchors::EAST_ANCIENT
            } else {
                anchors::WEST_ANCIENT
            };
            Some(SimOrder::Move { unit: s.hero, x, y })
        }
    }

    /// 敌方古树 id（西=1 东=2）
    pub fn enemy_ancient(team: u8) -> EntityId {
        if team == 0 {
            2
        } else {
            1
        }
    }

    /// 兵线中点（供测试断言位置用）
    pub fn lane_center() -> (f32, f32) {
        let (ax, ay) = anchors::WEST_ANCIENT;
        let (bx, by) = anchors::EAST_ANCIENT;
        ((ax + bx) / 2.0, (ay + by) / 2.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use w3sim::Order as SO;

    /// 某玩家的英雄 id（英雄 id 是东西交替分配的，不能靠 slot + 3 推算）
    fn hero_of(player: PlayerId) -> EntityId {
        Match::new_3v3()
            .slot_of(player)
            .unwrap_or_else(|| panic!("玩家 {player} 应有槽位"))
            .hero
    }

    #[test]
    fn welcome_and_ownership() {
        let mut m = Match::new_3v3();
        for p in 0..6u8 {
            let msgs = m.drain(p);
            assert_eq!(msgs.len(), 1, "开局应只有 Welcome");
            assert!(matches!(msgs[0], ServerMsg::Welcome { player, .. } if player == p));
        }
        // 玩家 0 不能指挥东队英雄（id 4，owner=玩家 3）
        let rejects = m.submit(
            0,
            &[SO::Move {
                unit: 4,
                x: 100.0,
                y: 100.0,
            }],
        );
        assert_eq!(rejects, vec![Reject::NotYourUnit(4)]);
        // 也不能指挥小兵/古树（无主单位：报"不存在"比报"不是你的"更准确，
        // 因为所有权压根无从查起）
        let rejects = m.submit(0, &[SO::Stop { unit: 1 }]);
        assert_eq!(rejects, vec![Reject::NoSuchUnit(1)]);
        // 未知玩家
        let rejects = m.submit(9, &[SO::Stop { unit: 3 }]);
        assert_eq!(rejects, vec![Reject::NoSuchPlayer(9)]);
        // 自己的英雄可以
        assert!(m
            .submit(
                0,
                &[SO::Move {
                    unit: 3,
                    x: 100.0,
                    y: 100.0
                }]
            )
            .is_empty());
        // 命令先入队，tick 边界才生效并进录像
        assert_eq!(m.pending_batches(), 1, "命令应排在 tick 边界，不立即生效");
        assert_eq!(m.replay().len(), 0);
        m.tick();
        assert_eq!(m.replay().len(), 1, "生效后进录像");
        assert_eq!(m.pending_batches(), 0);
    }

    /// 定序契约：seq 必须严格递增，重复/倒退整批拒
    #[test]
    fn stale_seq_is_rejected() {
        let mut m = Match::new_3v3();
        for p in 0..6u8 {
            m.drain(p);
        }
        let o = SO::Stop { unit: 3 };
        assert!(m.submit_seq(0, 5, &[o]).is_empty());
        assert_eq!(
            m.submit_seq(0, 5, &[o]),
            vec![Reject::StaleSeq { got: 5, last: 5 }],
            "同一 seq 重放必须被拒"
        );
        assert_eq!(
            m.submit_seq(0, 3, &[o]),
            vec![Reject::StaleSeq { got: 3, last: 5 }],
            "倒序 seq 必须被拒"
        );
        assert!(m.submit_seq(0, 6, &[o]).is_empty(), "递增 seq 正常接受");
        // 每个玩家独立计数：玩家 3 的 seq 1 不受玩家 0 影响
        // （英雄 id 不是 slot+3：东西队交替分配，一律查 Slot.hero）
        let h3 = m.slot_of(3).unwrap().hero;
        assert!(m.submit_seq(3, 1, &[SO::Stop { unit: h3 }]).is_empty());

        // 重连：seq 从 1 重新开始必须能通过（否则重连者的命令全被判过期）
        m.reset_outbox(0);
        assert!(m.submit_seq(0, 1, &[o]).is_empty(), "重连后 seq 归零");
    }

    /// 同一批命令，提交顺序不同 → 世界必须一致（定序只认 (player, seq)）
    #[test]
    fn order_budget_blocks_flood() {
        let mut m = Match::new_3v3();
        for p in 0..6u8 {
            m.drain(p);
        }
        let h = hero_of(0);
        let o = SO::Stop { unit: h };
        // 配额内：逐批塞满
        for seq in 1..=MAX_ORDERS_PER_TICK as u64 {
            assert!(m.submit_seq(0, seq, &[o]).is_empty(), "第 {seq} 条应被接受");
        }
        // 超一条也不行（含已排队的）
        assert_eq!(
            m.submit_seq(0, MAX_ORDERS_PER_TICK as u64 + 1, &[o]),
            vec![Reject::OrderBudget {
                cap: MAX_ORDERS_PER_TICK
            }]
        );
        // 单批超限同样整批拒
        m.tick();
        let over = vec![o; MAX_ORDERS_PER_TICK + 1];
        assert_eq!(
            m.submit_seq(0, MAX_ORDERS_PER_TICK as u64 + 2, &over),
            vec![Reject::OrderBudget {
                cap: MAX_ORDERS_PER_TICK
            }]
        );
    }

    /// 同一批命令，提交顺序不同 → 世界必须一致（定序只认 (player, seq)）
    #[test]
    fn submit_order_across_players_does_not_change_outcome() {
        let mk = || {
            let mut m = Match::new_3v3();
            for p in 0..6u8 {
                m.drain(p);
            }
            m
        };
        let (o0, o3) = (
            SO::Move {
                unit: hero_of(0),
                x: 1500.0,
                y: 700.0,
            },
            SO::Move {
                unit: hero_of(3),
                x: 1900.0,
                y: 700.0,
            },
        );
        let mut a = mk();
        a.submit(0, &[o0]);
        a.submit(3, &[o3]);
        let mut b = mk();
        b.submit(3, &[o3]);
        b.submit(0, &[o0]);
        for _ in 0..20 {
            a.tick();
            b.tick();
        }
        assert_eq!(a.world().hash(), b.world().hash(), "提交顺序不得影响世界");
        assert_eq!(a.replay().len(), b.replay().len());
        assert_eq!(a.replay(), b.replay(), "录像顺序也必须一致");
    }

    /// 生效期拒绝走独立通道：不 panic、不污染录像，计数可查
    #[test]
    fn apply_error_is_recorded_separately() {
        let mut m = Match::new_3v3();
        for p in 0..6u8 {
            m.drain(p);
        }
        // 坐标越界：所有权这关是过的（单位是自己的），生效时被模拟层拒
        let rejects = m.submit(
            0,
            &[SO::Move {
                unit: hero_of(0),
                x: -50_000.0,
                y: -50_000.0,
            }],
        );
        assert!(rejects.is_empty(), "所有权这关是过的");
        m.tick();
        assert_eq!(m.apply_error_count(), 1);
        assert_eq!(m.apply_errors().len(), 1);
        assert_eq!(m.apply_errors()[0].1, 0);
        assert!(m.replay().is_empty(), "被拒命令不进录像");
        assert_eq!(m.take_apply_errors().len(), 1);
        assert_eq!(m.apply_errors().len(), 0);
        assert_eq!(m.apply_error_count(), 1, "取走明细不归零计数");
    }

    /// 关键帧错峰：热身之后同一 tick 不出现两个玩家同时收全量
    #[test]
    fn keyframes_are_staggered() {
        let mut m = Match::new_3v3();
        for p in 0..6u8 {
            m.drain(p);
        }
        let mut per_tick: BTreeMap<Tick, Vec<PlayerId>> = BTreeMap::new();
        for _ in 0..KEYFRAME_INTERVAL * 2 {
            m.tick();
            for p in 0..6u8 {
                let keyframe = m
                    .drain(p)
                    .iter()
                    .any(|x| matches!(x, ServerMsg::Snapshot(_)));
                if keyframe {
                    per_tick.entry(m.world().tick).or_default().push(p);
                }
            }
        }
        // 开局每人一帧关键帧（needs_keyframe 初始为真），之后必须错开
        let burst: Vec<&Vec<PlayerId>> = per_tick
            .iter()
            .filter(|(t, _)| **t > 1)
            .map(|(_, v)| v)
            .collect();
        assert!(
            burst.iter().all(|v| v.len() <= 1),
            "错峰后每 tick 至多一个玩家收全量，实际 {:?}",
            burst
        );
        // 总量不变：每人每 KEYFRAME_INTERVAL 一帧（±1 帧相位差）
        let total: usize = burst.iter().map(|v| v.len()).sum();
        assert!(
            (6 * 2 - 6..=6 * 2 + 6).contains(&total),
            "错峰不该改变关键帧总量，实际 {total}"
        );
    }

    #[test]
    fn visibility_filter_hides_far_enemies() {
        let mut m = Match::new_3v3();
        for p in 0..6u8 {
            m.drain(p);
        }
        let pre0 = m.visible_ids(0);
        let pre1 = m.visible_ids(1);
        m.tick();
        // 西队玩家 0：开局只见己方（3 英雄 + 古树 id 1）；敌方一切不可见
        let msgs = m.drain(0);
        let ServerMsg::Snapshot(s) = &msgs[0] else {
            panic!("应下发快照，实际 {msgs:?}")
        };
        let ids: Vec<EntityId> = s.entities.iter().map(|e| e.id).collect();
        assert!(!ids.contains(&2), "东古树开局不可见（距离 > 视野）");
        assert!(!ids.contains(&6), "东英雄开局不可见");
        assert!(ids.contains(&1) && ids.contains(&3), "己方恒可见");
        verify_snapshot_visibility(m.world(), 0, &pre0, &m.visible_ids(0), s).unwrap();

        // 东队玩家 3 对称：看不到西古树（id 1）
        let msgs = m.drain(3);
        let ServerMsg::Snapshot(s) = &msgs[0] else {
            panic!("应下发快照")
        };
        let ids: Vec<EntityId> = s.entities.iter().map(|e| e.id).collect();
        assert!(!ids.contains(&1));
        assert!(ids.contains(&2));
        verify_snapshot_visibility(m.world(), 1, &pre1, &m.visible_ids(1), s).unwrap();
    }

    #[test]
    fn enemy_becomes_visible_when_in_range() {
        let mut m = Match::new_3v3();
        for p in 0..6u8 {
            m.drain(p);
        }
        // 西英雄（id 3）直接空降到东英雄（id 6）旁边 300 单位处 → 应互相可见
        m.world_mut()
            .entities
            .iter_mut()
            .find(|e| e.id == 3)
            .unwrap()
            .x = 1728.0 - 300.0;
        let pre0 = m.visible_ids(0);
        m.tick();
        let msgs = m.drain(0);
        let ServerMsg::Snapshot(s) = &msgs[0] else {
            panic!("应下发快照")
        };
        assert!(s.entities.iter().any(|e| e.id == 6), "进入视野的敌人应可见");
        verify_snapshot_visibility(m.world(), 0, &pre0, &m.visible_ids(0), s).unwrap();
    }

    /// 残影生命周期：实见 → 走出视野成影（冻结、不 removed）→ 再照亮（实况覆盖）
    #[test]
    fn ghost_freezes_while_hidden_and_revives_on_re_vision() {
        let mut m = Match::new_3v3();
        for p in 0..6u8 {
            m.drain(p);
        }
        // 西英雄 3 空降到东古树旁（顺带照亮东英雄 4/6；影袭者 8 是隐身单位，
        // 普通视野照不见——它从一开始就不在画面里，也永远不会出现在 removed）
        {
            let w = m.world_mut();
            let h = w.entities.iter_mut().find(|e| e.id == 3).unwrap();
            h.x = 1920.0 - 200.0;
            h.y = 1024.0;
        }
        m.tick(); // tick 1：关键帧（此刻东古树与东英雄 4/6 以实见入画；8 隐身不入画）
        let first = m.drain(0);
        let Some(ServerMsg::Snapshot(s1)) = first.first() else {
            panic!("tick 1 应为关键帧，实际 {first:?}")
        };
        assert!(
            !s1.entities.iter().any(|e| e.id == 8),
            "隐身的东影袭者即使在英雄 3 视野内也不得入画"
        );
        // 撤出视野（英雄 3 到 x=320：距东古树 1600 > 1200；其余己方哨兵也照不到）
        m.world_mut()
            .entities
            .iter_mut()
            .find(|e| e.id == 3)
            .unwrap()
            .x -= 1400.0;
        m.tick(); // tick 2：建筑成影，单位直接 removed
        let msgs = m.drain(0);
        let Some(ServerMsg::Delta(d)) = msgs.first() else {
            panic!("tick 2 应为增量帧，实际 {msgs:?}");
        };
        let ghost = d
            .upsert
            .iter()
            .find(|e| e.id == 2)
            .expect("东古树应以残影形态出现在增量里");
        assert!(ghost.ghost, "走出视野的建筑应转为残影");
        assert!(!d.removed.contains(&2), "建筑成影后不得再发 removed");
        assert_eq!(ghost.hp, 2000, "残影冻结在最后实见的状态");
        assert!(
            d.removed.contains(&4) && d.removed.contains(&6),
            "单位走出视野应直接 removed（无残影），实际 removed={:?}",
            d.removed
        );
        assert!(
            !d.removed.contains(&8),
            "隐身的影袭者从未入画，不该有 removed（它根本不在已知集合里）"
        );

        // 雾中掉血（模拟雾中被拆）：残影必须一字不刷新，且静默期一帧都不发
        m.world_mut()
            .entities
            .iter_mut()
            .find(|e| e.id == 2)
            .unwrap()
            .hp = 777;
        let mut quiet = 0;
        for _ in 0..20 {
            m.tick();
            quiet += m.drain(0).len();
        }
        assert_eq!(quiet, 0, "全场静止（含冻结残影）不该有任何帧");
        let view = m.visible_state(0);
        let frozen = view.get(&2).expect("残影应留在可见状态里");
        assert!(frozen.ghost);
        assert_eq!(frozen.hp, 2000, "雾中的实况 777 不得渗进残影");

        // 回去照亮：实况覆盖残影
        m.world_mut()
            .entities
            .iter_mut()
            .find(|e| e.id == 3)
            .unwrap()
            .x += 1400.0;
        m.tick();
        let msgs = m.drain(0);
        let seen = msgs.iter().find_map(|x| match x {
            ServerMsg::Delta(d) => d.upsert.iter().find(|e| e.id == 2).map(|e| (e.ghost, e.hp)),
            _ => None,
        });
        assert_eq!(seen, Some((false, 777)), "重新照亮应以实况覆盖残影");
    }

    /// 雾中消亡的建筑：残影一直留到原址再次被照亮为止（过期情报是特性不是 bug）
    #[test]
    fn ghost_of_dead_building_lingers_until_spot_relit() {
        let mut m = Match::new_3v3();
        for p in 0..6u8 {
            m.drain(p);
        }
        {
            let w = m.world_mut();
            let h = w.entities.iter_mut().find(|e| e.id == 3).unwrap();
            h.x = 1920.0 - 200.0;
            h.y = 1024.0;
        }
        m.tick();
        m.drain(0);
        m.world_mut()
            .entities
            .iter_mut()
            .find(|e| e.id == 3)
            .unwrap()
            .x -= 1400.0;
        m.tick(); // 成影
        m.drain(0);
        // 直接把东古树移出世界（绕过胜负判定，只测台账语义：等价于雾中被拆）
        m.world_mut().entities.retain(|e| e.id != 2);
        m.tick();
        let msgs = m.drain(0);
        for msg in &msgs {
            if let ServerMsg::Delta(d) = msg {
                assert!(
                    !d.removed.contains(&2),
                    "原址未被照亮前，雾中消亡的建筑残影不得消失"
                );
            }
        }
        assert!(m.visible_state(0).contains_key(&2), "残影应留在下发口径里");
        // 英雄回访原址 → 残影被清除（"那里曾有建筑"的记忆到此更新）
        m.world_mut()
            .entities
            .iter_mut()
            .find(|e| e.id == 3)
            .unwrap()
            .x += 1400.0;
        m.tick();
        let msgs = m.drain(0);
        let removed = msgs.iter().any(|x| match x {
            ServerMsg::Delta(d) => d.removed.contains(&2),
            _ => false,
        });
        assert!(removed, "照亮原址后残影应被 removed");
        assert!(!m.visible_state(0).contains_key(&2));
    }

    /// oracle 自身必须抓得住残影的两类错：雾中刷新（GhostDrift）与应实见却仍残影（GhostLive）
    #[test]
    fn audit_rejects_drifted_and_stale_ghosts() {
        let w = World::new_single_lane_3v3();
        // (1500,1024) 距西古树 1372 < 1400：对西队是实见位置
        let live = EntityState {
            id: 2,
            kind: EntityKind::Ancient,
            team: 1,
            x: 1500,
            y: 1024,
            hp: 2000,
            max_hp: 2000,
            ghost: false,
        };
        let mut audit = ViewAudit::new(0);
        audit
            .apply_snapshot(
                &w,
                &BTreeSet::new(),
                &BTreeSet::new(),
                &Snapshot {
                    tick: 1,
                    entities: vec![live],
                    events: vec![],
                },
            )
            .unwrap();

        // 雾中刷新：残影携带了实见之后的新血量
        let mut drifted = live;
        drifted.ghost = true;
        drifted.hp = 777;
        assert!(matches!(
            audit.apply_delta(
                &w,
                &BTreeSet::new(),
                &BTreeSet::new(),
                &Delta {
                    tick: 2,
                    removed: vec![],
                    upsert: vec![drifted],
                    events: vec![],
                }
            ),
            Err(Leak {
                what: LeakKind::GhostDrift,
                ..
            })
        ));

        // 应实见却仍残影：post_visible 含该实体
        let mut stale = live;
        stale.ghost = true;
        let lit: BTreeSet<EntityId> = [2u32].into_iter().collect();
        assert!(matches!(
            audit.apply_delta(
                &w,
                &BTreeSet::new(),
                &lit,
                &Delta {
                    tick: 3,
                    removed: vec![],
                    upsert: vec![stale],
                    events: vec![],
                }
            ),
            Err(Leak {
                what: LeakKind::GhostLive,
                ..
            })
        ));
    }

    /// 事件过滤：不可见一方脱敏，双方都不可见整条丢弃，凶手不可见则置 None
    #[test]
    fn event_filter_scrubs_hidden_party() {
        let pre: BTreeSet<EntityId> = [3u32].into_iter().collect();
        let evs = vec![
            // 雾里打我方单位：下发，但攻击者 id 脱敏
            SimEvent::Damage {
                source: 99,
                target: 3,
                amount: 10,
            },
            // 双方都在雾里：与玩家无关，丢弃
            SimEvent::Damage {
                source: 98,
                target: 97,
                amount: 10,
            },
            // 我方单位阵亡、凶手在雾里：保留死亡，凶手置 None
            SimEvent::Died {
                unit: 3,
                killer: Some(99),
            },
        ];
        let out = filter_events(&evs, &pre);
        assert_eq!(out.len(), 2, "雾中互殴应被丢弃：{out:?}");
        assert!(matches!(
            out[0],
            GameEvent::Damage {
                source: UNKNOWN_ENTITY,
                target: 3,
                amount: 10
            }
        ));
        assert!(matches!(
            out[1],
            GameEvent::Died {
                unit: 3,
                killer: None
            }
        ));
    }

    /// 回归：Died 事件必须真的送达（历史 bug —— post 世界 + pre 下标错位导致全部被吞）
    #[test]
    fn died_event_reaches_client() {
        let mut m = Match::new_3v3();
        for p in 0..6u8 {
            m.drain(p);
        }
        // 把西英雄 3 挪到东英雄 4 身边，并把 4 的血压到一刀可杀
        {
            let w = m.world_mut();
            let (x, y) = w.entity(4).map(|e| (e.x, e.y)).unwrap();
            let h = w.entities.iter_mut().find(|e| e.id == 3).unwrap();
            h.x = x - 100.0;
            h.y = y;
            w.entities.iter_mut().find(|e| e.id == 4).unwrap().hp = 10;
        }
        let pre0 = m.visible_ids(0);
        assert!(pre0.contains(&4), "贴身敌人应在视野内");

        let mut died: Vec<(EntityId, Option<EntityId>)> = Vec::new();
        for _ in 0..60 {
            m.submit(0, &[SO::Attack { unit: 3, target: 4 }]);
            m.tick();
            // 首帧关键帧、后续是增量：两种形态都要看
            for msg in m.drain(0) {
                let events = match msg {
                    ServerMsg::Snapshot(s) => s.events,
                    ServerMsg::Delta(d) => d.events,
                    _ => continue,
                };
                for ev in events {
                    if let GameEvent::Died { unit, killer } = ev {
                        died.push((unit, killer));
                    }
                }
            }
            if !died.is_empty() {
                break;
            }
        }
        assert_eq!(died, vec![(4, Some(3))], "应收到东英雄阵亡且凶手是西英雄 3");
    }

    /// drain 对未知玩家不 panic；帧队列有上限、丢最旧、丢后首包必为关键帧
    #[test]
    fn drain_unknown_player_and_bounded_queue() {
        let mut m = Match::new_3v3();
        for p in 0..6u8 {
            m.drain(p);
        }
        assert!(m.drain(9).is_empty(), "未知玩家应返回空表而非 panic");
        // 持续产生变化（每 tick 挪一点），逼队列触顶
        for i in 0..MAX_QUEUED_FRAMES as u32 + 10 {
            m.submit(
                0,
                &[SO::Move {
                    unit: 3,
                    x: 100.0 + i as f32,
                    y: 1024.0,
                }],
            );
            m.tick();
        }
        let msgs = m.drain(0);
        let frames = msgs
            .iter()
            .filter(|x| matches!(x, ServerMsg::Snapshot(_) | ServerMsg::Delta(_)))
            .count();
        assert_eq!(frames, MAX_QUEUED_FRAMES, "队列应被压回上限");
        assert!(m.dropped_snapshots(0) >= 1, "应记录丢弃数");
        // 丢帧即失同步：下一次下发必须是全量关键帧
        m.submit(
            0,
            &[SO::Move {
                unit: 3,
                x: 500.0,
                y: 1024.0,
            }],
        );
        m.tick();
        let got = m.drain(0);
        assert!(
            matches!(got.first(), Some(ServerMsg::Snapshot(_))),
            "丢帧后首包必须是关键帧，实际 {got:?}"
        );
    }

    /// 增量语义：静止 tick 不发包，有变化才发，且只带变化的部分
    #[test]
    fn delta_only_carries_changes() {
        let mut m = Match::new_3v3();
        for p in 0..6u8 {
            m.drain(p);
        }
        m.tick(); // tick 1：关键帧
        assert!(matches!(m.drain(0).first(), Some(ServerMsg::Snapshot(_))));
        // 全场静止（无指令、首波未到）→ 不应有任何帧
        let mut sent_in_quiet = 0;
        for _ in 0..20 {
            m.tick();
            sent_in_quiet += m.drain(0).len();
        }
        assert_eq!(sent_in_quiet, 0, "静止 tick 不应发包");
        // 动一下 → 只带 1 个 upsert，且没有全量实体表
        m.submit(
            0,
            &[SO::Move {
                unit: 3,
                x: 100.0,
                y: 1024.0,
            }],
        );
        m.tick();
        let msgs = m.drain(0);
        let Some(ServerMsg::Delta(d)) = msgs.first() else {
            panic!("应为增量帧，实际 {msgs:?}");
        };
        assert_eq!(d.removed.len(), 0);
        assert!(
            d.upsert.len() <= 2,
            "只该带变化的实体，实际 {} 条",
            d.upsert.len()
        );
    }

    /// 跑完一整局并导出录像（测试与 CLI 共用的编排）
    fn play_to_end(max_ticks: u32) -> Match {
        let mut m = Match::new_3v3();
        for p in 0..6u8 {
            m.drain(p);
        }
        while m.world().winner.is_none() && m.world().tick < max_ticks {
            for (p, o) in bots::orders(&m, bots::Policy::Push, bots::Policy::Passive) {
                assert!(m.submit(p, &[o]).is_empty(), "机器人指令不该被拒");
            }
            m.tick();
            for p in 0..6u8 {
                m.drain(p);
            }
        }
        m
    }

    /// ★ 录像的验收：一局打完 → 落盘 → 读回 → 在全新世界上重放，终局哈希必须一致
    #[test]
    fn replay_reproduces_the_whole_match() {
        let m = play_to_end(4_000);
        assert!(m.world().winner.is_some(), "测试前提：应分出胜负");
        let doc = m.replay_doc().expect("完整对局应能导出录像");
        assert!(!doc.records.is_empty());

        let dir = std::env::temp_dir();
        let path = dir.join(format!("w3server-replay-{}.w3r", std::process::id()));
        doc.save(&path).expect("落盘");
        let back = w3replay::Replay::open(&path).expect("读回");
        std::fs::remove_file(&path).ok();

        let pb = back.play().expect("回放必须精确复现");
        assert_eq!(pb.final_hash, m.world().hash(), "终局哈希必须一致");
        assert_eq!(pb.winner, m.world().winner);
        assert_eq!(pb.orders as usize, m.replay().len());
        assert!(
            pb.checkpoints > 10,
            "应有成规模的检查点，实际 {}",
            pb.checkpoints
        );
    }

    /// 对局没打完就不该有录像：半份录像会被误当成完整对局复现
    #[test]
    fn replay_unavailable_until_match_ends() {
        let mut m = Match::new_3v3();
        for p in 0..6u8 {
            m.drain(p);
        }
        for _ in 0..50 {
            m.tick();
            for p in 0..6u8 {
                m.drain(p);
            }
        }
        assert!(m.replay_doc().is_none(), "无终局就不导出");
    }

    /// world_mut 是"绕过一切校验改世界"的逃生口 —— 用了它，录像与世界的对应关系就断了。
    /// 这里把这条代价钉成测试：回放必须报分叉，而不是默默跑完
    #[test]
    fn tampering_world_breaks_the_replay() {
        let mut m = Match::new_3v3();
        for p in 0..6u8 {
            m.drain(p);
        }
        for _ in 0..30 {
            m.tick();
            for p in 0..6u8 {
                m.drain(p);
            }
        }
        // 空降英雄：直接影响后续所有检查点
        m.world_mut()
            .entities
            .iter_mut()
            .find(|e| e.id == 3)
            .unwrap()
            .x = 1800.0;
        for _ in 0..40 {
            m.tick();
            for p in 0..6u8 {
                m.drain(p);
            }
        }
        // 强行伪造一个终局，好让 replay_doc 肯导出
        m.recorded_end = Some((m.world().tick, Some(0), m.world().hash()));
        let doc = m.replay_doc().expect("伪造终局后可以导出");
        match doc.play() {
            Err(w3replay::ReplayError::Diverged { tick, .. }) => {
                assert!(
                    tick >= HASH_CHECKPOINT_EVERY,
                    "分叉应落在篡改之后的检查点，实际 {tick}"
                );
            }
            other => panic!("篡改过世界，回放不该通过，实际 {other:?}"),
        }
    }

    /// 检查点可以关（省 CPU），但关了之后的录像不能冒充"可校验"
    #[test]
    fn checkpoints_can_be_disabled() {
        let mut m = Match::new_3v3();
        m.set_hash_checkpoints(0);
        for p in 0..6u8 {
            m.drain(p);
        }
        for _ in 0..25 {
            m.tick();
            for p in 0..6u8 {
                m.drain(p);
            }
        }
        assert!(m.checkpoints.is_empty(), "关掉后不再累积检查点");
    }

    /// 测试辅助：直接空降实体（改世界会断录像对应关系——tampering 测试钉的就是它）
    fn tp(m: &mut Match, id: EntityId, x: f32, y: f32) {
        let e = m
            .world_mut()
            .entities
            .iter_mut()
            .find(|e| e.id == id)
            .unwrap_or_else(|| panic!("实体 {id} 应存在"));
        e.x = x;
        e.y = y;
    }

    /// 隐身/真视的可见性语义：影袭者站在敌方普通视野圈内也隐形，
    /// 只有进真视圈（v0 = 己方古树 700）才现形；己方永远看得见自己的影袭者
    #[test]
    fn invisible_hero_needs_true_sight_to_be_seen() {
        let mut m = Match::new_3v3();
        // 西英雄 3 挪到中线，把东影袭者 8 放它身旁：在视野 1200 内、
        // 但距西古树 >700（真视外）——"眼皮底下也看不见"正是要验的语义
        tp(&mut m, 3, 900.0, 1024.0);
        tp(&mut m, 8, 950.0, 1024.0);
        let vis = m.visible_ids(0);
        assert!(vis.contains(&3), "前提：西英雄 3 在自己视野内");
        assert!(!vis.contains(&8), "隐身单位在普通视野内也不可见");
        assert!(m.visible_ids(1).contains(&8), "己方恒可见自己的影袭者");

        // 贴到西古树（(128,1024) 真视 700 内）→ 现形
        tp(&mut m, 8, 228.0, 1024.0);
        assert!(m.visible_ids(0).contains(&8), "真视圈内隐身单位应现形");
    }

    /// 攻击指令的目标闸：隐身 / 雾外 / 不存在的 id **同码**拒（UnseenTarget）——
    /// 区分它们就是给改包客户端递 id 探测器。真视现形后同一目标立即放行
    #[test]
    fn attack_orders_require_visible_target() {
        let mut m = Match::new_3v3();
        for p in 0..6u8 {
            m.drain(p);
        }
        // 雾外：东英雄 4 在地图对面
        let r = m.submit(0, &[SO::Attack { unit: 3, target: 4 }]);
        assert!(
            matches!(r.as_slice(), [Reject::UnseenTarget(4)]),
            "雾外目标应拒，实际 {r:?}"
        );
        // 隐身：东影袭者 8（此刻在东半场，本就在雾外，但语义走的是隐身位）
        let r = m.submit(0, &[SO::Attack { unit: 3, target: 8 }]);
        assert!(
            matches!(r.as_slice(), [Reject::UnseenTarget(8)]),
            "隐身目标应拒，实际 {r:?}"
        );
        // 不存在：同一个码，不给"这个 id 是否存在"的探测口
        let r = m.submit(
            0,
            &[SO::Attack {
                unit: 3,
                target: 999,
            }],
        );
        assert!(
            matches!(r.as_slice(), [Reject::UnseenTarget(999)]),
            "不存在目标应与不可见同码，实际 {r:?}"
        );
        // Move 吃的是公开坐标，不受目标闸约束
        assert!(m
            .submit(
                0,
                &[SO::Move {
                    unit: 3,
                    x: 300.0,
                    y: 1024.0
                }]
            )
            .is_empty());
        // 真视现形 → 同一目标立刻可打
        tp(&mut m, 8, 228.0, 1024.0);
        assert!(
            m.submit(0, &[SO::Attack { unit: 3, target: 8 }]).is_empty(),
            "真视现形后应放行"
        );
    }
}
