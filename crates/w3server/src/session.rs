//! 对局会话 —— Match：命令受理/定序 → tick 驱动 → 按玩家迷雾过滤下发 → 录像。
//!
//! 编排顺序（[`Match::tick`]）是本 crate 的主干；可见性/投影在 [`crate::view`]，
//! 拒绝码与量化换算在 [`crate::wire`]，泄漏校验在 [`crate::audit`]。
//!
//! 快照队列有上限（[`crate::MAX_QUEUED_FRAMES`]）：客户端不取数据时丢弃最旧的快照而不是
//! 无限堆内存——全量快照自包含，丢旧包不破坏可恢复性。

use std::collections::{BTreeMap, BTreeSet};

use w3proto::{
    Delta, EntityId, EntityState, GameEvent, PlayerId, ServerMsg, Snapshot, Tick, TICK_RATE_HZ,
};
use w3sim::{ApplyError, Kind, Order as SimOrder, World};

use crate::view::{all_ids, compose_view, filter_events, update_last_seen, visible_ids};
use crate::wire::{order_to_wire, Reject};
use crate::{
    APPLY_ERROR_KEEP, HASH_CHECKPOINT_EVERY, KEYFRAME_INTERVAL, MAX_ORDERS_PER_TICK,
    MAX_QUEUED_FRAMES, MAX_RECORDED_ORDERS, UNKNOWN_ENTITY,
};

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

/// 一局对局（6 槽位单路 3v3）
pub struct Match {
    world: World,
    pub slots: Vec<Slot>,
    /// 观察位连接（**不进 `slots`**：无所有权、不进录像、bots 不代打；
    /// 视图走全量无迷雾口径，命令一律 `NotInMatch`）。id 由传输层从观察槽池分配
    observers: BTreeSet<PlayerId>,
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
                    spectator: false,
                }],
            );
        }
        let mut m = Self {
            world,
            slots,
            observers: BTreeSet::new(),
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

    /// 该连接身份对应的 Welcome：玩家槽 → 指挥英雄；观察位 → hero 0 哨兵；
    /// 两者都不是（传输层分配的 id 不该出现这种）→ None
    fn welcome_for(&self, player: PlayerId) -> Option<ServerMsg> {
        if let Some(hero) = self.slot_of(player).map(|s| s.hero) {
            return Some(ServerMsg::Welcome {
                player,
                tick_rate: TICK_RATE_HZ,
                hero,
                spectator: false,
            });
        }
        if self.observers.contains(&player) {
            return Some(ServerMsg::Welcome {
                player,
                tick_rate: TICK_RATE_HZ,
                hero: UNKNOWN_ENTITY, // 观察位不指挥任何实体
                spectator: true,
            });
        }
        None
    }

    /// 清空该玩家待发积压并重新下发 Welcome。
    /// 新连接（或未来重连）时用：占位期间攒下的旧快照对新人毫无意义。
    pub fn reset_outbox(&mut self, player: PlayerId) {
        if let Some(w) = self.welcome_for(player) {
            if let Some(q) = self.outbox.get_mut(&player) {
                q.clear();
                q.push(w);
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

    /// 观察位入局（新连接或重连）：建 outbox 条目（`drain`/`deliver` 都按它寻址）、
    /// 发观察位 Welcome、强制下一帧关键帧。id 必须避开玩家槽——传输层从观察槽池
    /// （SLOT_COUNT 之外）分配，这里只做 debug 防呆
    pub fn join_observer(&mut self, player: PlayerId) {
        debug_assert!(
            self.slot_of(player).is_none(),
            "观察位 id 不得与玩家槽重叠：{player}"
        );
        self.observers.insert(player);
        self.outbox.entry(player).or_default();
        self.reset_outbox(player);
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
            self.send_view(player, &entities_of[t], &events_of[t], tick);
        }

        // —— 观察位：全量无迷雾口径（实况全集；不维护残影台账——
        //    全量视图下"最后所见"无从谈起，隐身单位也直接可见）——
        if !self.observers.is_empty() {
            let all = all_ids(&self.world);
            let obs_entities = compose_view(&self.world, &all, &BTreeMap::new());
            let obs_events = filter_events(&events, &all);
            for player in self.observers.clone() {
                self.send_view(player, &obs_entities, &obs_events, tick);
            }
        }

        if let Some(winner) = self.world.winner {
            // 终局快照：录像的收尾（胜者 + 终局哈希，二者都用于回放的最终断言）
            if self.recorded_end.is_none() {
                self.recorded_end = Some((self.world.tick, Some(winner), self.world.hash()));
            }
            for p in self
                .slots
                .iter()
                .map(|s| &s.player)
                .chain(self.observers.iter())
            {
                self.outbox
                    .get_mut(p)
                    .expect("槽位/观察位建表时已插入")
                    .push(ServerMsg::GameOver { winner });
            }
            self.game_over_sent = true;
        }
    }

    /// 单连接下发（玩家与观察位共用，口径由调用方给定）：
    /// 错峰关键帧或增量 diff；完全没变化且无事件时一个字节都不发
    fn send_view(
        &mut self,
        player: PlayerId,
        cur: &BTreeMap<EntityId, EntityState>,
        evs: &[GameEvent],
        tick: Tick,
    ) {
        let keyframe = self
            .needs_keyframe
            .get(&player)
            .copied()
            .unwrap_or(true)
            // 错峰：按连接 id 偏移关键帧相位，避免所有连接每 5 s 同时收全量
            // 形成周期性突发（总量不变，峰值带宽摊薄）
            || (tick + player as Tick).is_multiple_of(KEYFRAME_INTERVAL);

        if keyframe || !self.sent.contains_key(&player) {
            // 无基线（不该发生：reset/首帧都强制关键帧）——保守起见当关键帧处理
            self.needs_keyframe.insert(player, false);
            self.sent.insert(player, cur.clone());
            self.push_bounded(
                player,
                ServerMsg::Snapshot(Snapshot {
                    tick,
                    entities: cur.values().copied().collect(),
                    events: evs.to_vec(),
                }),
            );
            return;
        }

        let prev = self.sent.get(&player).expect("上面已确认有基线");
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
            return; // 静止 tick：不发包（带宽治理的主要来源）
        }
        self.sent.insert(player, cur.clone());
        self.push_bounded(
            player,
            ServerMsg::Delta(Delta {
                tick,
                removed,
                upsert,
                events: evs.to_vec(),
            }),
        );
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

#[cfg(test)]
mod tests;
