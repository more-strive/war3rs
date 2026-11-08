//! 录像记账域：命令流（生效序）与哈希检查点的记账、W3RP 文档导出。
//! 「要么完整、要么不给」的完整性判断在这里——半份录像比没有更危险。

use w3proto::{PlayerId, Tick, TICK_RATE_HZ};

use crate::wire::order_to_wire;
use w3sim::Order as SimOrder;

use super::Match;

/// 一条已生效的命令（录像单元：`seq` 保留下来，便于对照原对局的定序）。
/// （file_size_limit 拆分刀自 session.rs 迁入——纯搬家零语义，路径经
/// session.rs `pub use` 保持稳定）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RecordedOrder {
    pub tick: Tick,
    pub player: PlayerId,
    pub seq: u64,
    pub order: SimOrder,
}

impl Match {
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
            setup: if self.scripted {
                // 脚本局：世界无法由内置形态重建——如实标记，重放器转宿主
                // 组装链（w3cli replay --map --game）。此前按 per_team 误标
                // SingleLane5v5，重放会造内置 arena 世界在起点哈希上爆炸
                w3replay::Setup::ScriptedDota
            } else if self.per_team >= 5 {
                w3replay::Setup::SingleLane5v5
            } else {
                w3replay::Setup::SingleLane3v3
            },
            start_hash: self.start_hash,
            slots,
            records,
        })
    }
}
