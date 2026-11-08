//! 连接与下发域：Welcome（玩家槽/观察位）、关键帧与增量 diff 策略、
//! 背压丢帧（队列上限）、`drain` 取件。单连接的基线（`sent`）与
//! 关键帧标记（`needs_keyframe`）也在这里维护。

use std::collections::BTreeMap;

use w3proto::{Delta, EntityId, EntityState, GameEvent, PlayerId, ServerMsg, Snapshot, Tick};

use crate::{KEYFRAME_INTERVAL, MAX_QUEUED_FRAMES, UNKNOWN_ENTITY};

use super::Match;

impl Match {
    /// 地图归档静态指纹，必须在对外服务前设置；初连和重连使用同一值。
    pub fn with_map_hash(mut self, map_hash: u64) -> Self {
        self.map_hash = map_hash;
        let players: Vec<_> = self.slots.iter().map(|s| s.player).collect();
        for player in players {
            self.reset_outbox(player);
        }
        self
    }
    /// 该玩家因队列上限被丢弃的帧数（0 = 从未落后）
    pub fn dropped_snapshots(&self, player: PlayerId) -> u64 {
        self.dropped.get(&player).copied().unwrap_or(0)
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
                tick_rate: w3proto::TICK_RATE_HZ,
                hero,
                spectator: false,
                map_hash: self.map_hash,
            });
        }
        if self.observers.contains(&player) {
            return Some(ServerMsg::Welcome {
                player,
                tick_rate: w3proto::TICK_RATE_HZ,
                hero: UNKNOWN_ENTITY, // 观察位不指挥任何实体
                spectator: true,
                map_hash: self.map_hash,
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
        self.shop_sent.retain(|(p, _), _| *p != player);
        self.panel_sent.remove(&player);
        // 差分缓存一并清（第二百二十刀）：清了 shop/panel/scoreboard 漏了
        // units（191 刀入册时未进本钩子）——槽未连期间 `units_sent.insert`
        // 先于 outbox 路由已记「已发」，列表稳定（酒馆代理群不动）永不
        // 重发 → 迟到玩家（serve --solo 真人晚开窗）收不到 PlayerUnits，
        // 客户端选人锚/归属面全灭。清缓存让下一拍对新人整补重发
        self.units_sent.remove(&player);
        self.scoreboard_sent.remove(&player);
        // 破坏物死亡集台账一并清（G3 下行腿）：清位让下一拍对新人整补
        // 整表（当前存活位——含已死者如实带死位），此后差分只报新死者
        self.destructs_sent.remove(&player);
        // 出生集台账同清（建树下行腿）：下一拍整表重发按当前位含出生树
        self.destructs_born_sent.remove(&player);
        // 地面物品台账一并清（G4 下行）：清位让下一拍对新人整补当前全表
        // （**含空表**——拾取清空后的 stale 清理依赖空表到达）
        self.ground_sent.remove(&player);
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
        if self.tail_winner.is_some() {
            // 尾部节奏维持期入局（迟到/重连观察位）：终局已定、尾窗按拍
            // 放空中——回放尾窗对增量基线是时间倒灌（首帧关键帧落在冻结
            // 世界上、后续帧又是更早 tick）。给迟到者**即时结局**：当前
            // 冻结世界的全量关键帧 + GameOver；不入 observers 集（剩余
            // 放空与终局消息都与他无关，他已经看完了）
            self.outbox.entry(player).or_default();
            self.reset_outbox(player);
            let all = crate::view::all_ids(&self.world());
            let cur = crate::view::compose_view(&self.world(), &all, &BTreeMap::new());
            let entity_types = std::mem::take(&mut self.entity_types);
            let t = self.world().tick;
            self.send_view(player, &entity_types, &cur, &[], t);
            self.entity_types = entity_types;
            let winner = self.tail_winner.expect("上方已判 Some");
            self.outbox
                .get_mut(&player)
                .expect("上方已建条目")
                .push(ServerMsg::GameOver { winner });
            return;
        }
        self.observers.insert(player);
        self.outbox.entry(player).or_default();
        self.reset_outbox(player);
    }

    /// 单连接下发（玩家与观察位共用，口径由调用方给定）：
    /// 错峰关键帧或增量 diff；完全没变化且无事件时一个字节都不发。
    ///
    /// 类型册（R3 收口）：`types` 是 Match 的全量 id→rawcode 留存台账，
    /// 客户端**首见**某实体（该连接基线里没有的 id，含离场后重见）或关键帧
    /// 重建时，先于引入帧发一条 `EntityTypes`——静态属性只此一次，增量帧
    /// 零字节（ART3D §5 第 4 缝）
    pub(super) fn send_view(
        &mut self,
        player: PlayerId,
        types: &BTreeMap<EntityId, u32>,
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
            // 关键帧全量类型：先类型后实体——客户端不存在「见过但不知道是什么」
            // 的中间态。查不到（合成摆件无目录定义）如实缺席，客户端按缺省模型
            let pairs: Vec<(EntityId, u32)> = cur
                .keys()
                .filter_map(|id| types.get(id).map(|rc| (*id, *rc)))
                .collect();
            if !pairs.is_empty() {
                self.push_bounded(player, ServerMsg::EntityTypes(pairs));
            }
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
        // 首见附件：本帧新入镜（基线里没有）的实体先补类型再发增量——
        // 客户端在 Delta 之前就拿到 rawcode，选型零等待
        let introduced: Vec<(EntityId, u32)> = upsert
            .iter()
            .filter(|st| !prev.contains_key(&st.id))
            .filter_map(|st| types.get(&st.id).map(|rc| (st.id, *rc)))
            .collect();
        self.sent.insert(player, cur.clone());
        if !introduced.is_empty() {
            self.push_bounded(player, ServerMsg::EntityTypes(introduced));
        }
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
