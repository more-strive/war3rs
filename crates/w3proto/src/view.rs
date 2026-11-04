//! 客户端本地视图：**只由下行消息驱动**，不接触任何服务器内部状态。
//!
//! 这是客户端的"世界"——渲染、输入、UI 都读它；也是端到端测试的断言对象
//! （两个同队客户端的视图必须逐 tick 一致）。
//! 关键帧重建与增量合并互逆，逻辑极薄，所以直接放在无依赖的协议 crate 里。

use std::collections::BTreeMap;

use crate::entity::{EntityState, GameEvent};
use crate::frame::apply_snapshot;
use crate::server::{RejectCode, ServerMsg};
use crate::{EntityId, Tick};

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

#[cfg(test)]
mod tests;
