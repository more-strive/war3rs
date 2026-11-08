//! 客户端本地视图：**只由下行消息驱动**，不接触任何服务器内部状态。
//!
//! 这是客户端的"世界"——渲染、输入、UI 都读它；也是端到端测试的断言对象
//! （两个同队客户端的视图必须逐 tick 一致）。
//! 关键帧重建与增量合并互逆，逻辑极薄，所以直接放在无依赖的协议 crate 里。

use std::collections::{BTreeMap, VecDeque};

use crate::entity::{EntityState, GameEvent};
use crate::frame::apply_snapshot;
use crate::server::{RejectCode, ServerMsg};
use crate::{EntityId, PlayerId, Tick};

#[derive(Debug, Clone, Default)]
pub struct ClientView {
    /// 已合并到的最后 tick（0 = 还没收到任何帧）
    pub tick: Tick,
    /// 当前可见实体（客户端认为的世界）
    pub entities: BTreeMap<EntityId, EntityState>,
    /// id → 单位类型 rawcode（R3 收口）：服务器在实体首见/关键帧前经
    /// [`ServerMsg::EntityTypes`] 下发的静态属性。只增不清，清理随
    /// `Delta.removed` 同步——实体离场即忘类型，重见会重新下发
    /// （id 不复用，合并语义不会串型）
    pub rawcodes: BTreeMap<EntityId, u32>,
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
    /// 自家英雄面板（3.14 第二件）：技能册 + 背包。定向慢变数据——
    /// 每条覆盖前值（无条目 = 未收到/无英雄，HUD 格子保持占位）
    pub panel: Option<crate::server::HeroPanel>,
    /// 商店目录（客户端商店面 v1）：shop id → 上架条目。按店覆盖——
    /// 点商店实体开目录、点条目提交 `Order::BuyItem`
    pub shops: BTreeMap<EntityId, Vec<crate::server::ShopEntry>>,
    /// 本玩家的活体己方单位（酒馆选人链）：id 序；空 = 尚未收到/无单位
    pub units: Vec<EntityId>,
    /// 计分板（客户端壳，162 刀）：脚本 multiboard 的显示态快照
    /// （全玩家同一张；无显示中的板 = None，Tab 面板保持隐藏）
    pub scoreboard: Option<crate::server::Scoreboard>,
    /// 聊天行（真人聊天链下行）：`(槽号, 文本)` 滚动日志，旧的从头上
    /// 挤出（环形缓冲，容量 [`CHAT_LOG_CAP`]）。事件消息不进重连恢复
    /// ——错过即错过；渲染侧只显示最近几行
    pub chats: VecDeque<(PlayerId, String)>,
    /// 技能文本册（tooltip 刀）：`(code, level)` → 条目——HeroPanel
    /// 同拍伴随下行（静态文本一发到位，升级换级号补发新级）；HUD
    /// hover 查册，缺席回退 4CC（238 前行为）
    pub ability_texts: std::collections::BTreeMap<(i32, u8), crate::server::AbilityTextEntry>,
    /// 玩家资源（W5 资源下行）：金/木/用粮/粮仓——定向慢变数据，
    /// 每条覆盖前值（无条目 = 尚未收到，资源栏消费面回退隐藏）。
    /// 非英雄面：选人期也照收（原版资源栏从开局在场）
    pub resources: Option<crate::server::PlayerResources>,
    /// 自家英雄技能冷却（W5 冷却下行）：code → (剩余 tick, 总 tick)。
    /// **整表覆盖**（服务端每次发当前全集，空表 = 全部冷却已结束——
    /// HUD 遮罩全隐）。总 0 = 无 profile（只显数字不显比例条）
    pub cooldowns: std::collections::BTreeMap<i32, (u32, u32)>,
    /// 物品格冷却（G5 物品 CD）：`(槽位 0..=5, 剩余 tick, 总 tick)`——
    /// 服务端 join 好的按槽直扫表（客户端零解析）。空 = 无物品 CD
    pub cooldown_items: Vec<(u8, u32, u32)>,
    /// 破坏物静态册（轨道⑪ G3 下行腿）：id → 条目。**整表覆盖**（连接
    /// 建立/重连即整表）；死亡增量原位翻 `alive=false`/`hp=0`。渲染腿
    /// 消费 kind/variation/x/y/z 选型与贴地（G3 渲染件）；缺席 = 该世界
    /// 无破坏物（空世界不发空册）
    pub destructibles: BTreeMap<u32, crate::server::DestructibleEntry>,
    /// 地面物品册（轨道⑪ G4 地面物品下行）：id（VM 句柄号）→ 条目。
    /// **整表覆盖**（变更才发的快照式全表——拾取后空表也发，客户端清
    /// 地面层）。拾取令 [`crate::Order::PickupItem`] 的 item 主键即本表
    /// id；渲染腿消费 code/x/y 图标落地
    pub ground_items: BTreeMap<u32, crate::server::GroundItemEntry>,
}

/// 客户端保留的聊天行数：比 HUD 显示区（5 行）多留余量——
/// 测试断言与显示解耦，显示截断归渲染侧
pub const CHAT_LOG_CAP: usize = 8;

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
                // 类型册随离场清理（见 [`Self::rawcodes`]：重见会重新下发）
                for id in &d.removed {
                    self.rawcodes.remove(id);
                }
                self.tick = d.tick;
                self.events.clone_from(&d.events);
                self.deltas += 1;
            }
            ServerMsg::EntityTypes(pairs) => {
                for (id, rawcode) in pairs {
                    self.rawcodes.insert(*id, *rawcode);
                }
            }
            ServerMsg::HeroPanel(p) => self.panel = Some(p.clone()),
            ServerMsg::PlayerResources(r) => self.resources = Some(*r),
            ServerMsg::Cooldowns(c) => {
                self.cooldowns = c
                    .entries
                    .iter()
                    .copied()
                    .map(|(a, r, t)| (a, (r, t)))
                    .collect();
                self.cooldown_items = c.items.clone();
            }
            ServerMsg::GroundItems(g) => {
                // 整表覆盖（变更才发的快照口径）：拾取清空那拍空表也到
                // 达，客户端地面层随之清
                self.ground_items = g.entries.iter().map(|e| (e.id, *e)).collect();
            }
            ServerMsg::Destructables(d) => {
                // 整表覆盖（连接即整表口径）：重连重发按当前存活位重建，
                // 旧表不残留
                self.destructibles = d.entries.iter().map(|e| (e.id, *e)).collect();
            }
            ServerMsg::DestructableDelta(k) => {
                for id in &k.killed {
                    if let Some(e) = self.destructibles.get_mut(id) {
                        e.alive = false;
                        e.hp = 0;
                    }
                }
                // born 插表（建树下行腿）：出生即可见可吃——与静态册整表
                // 口径同构（出生 id 恒新不撞既有 id）
                for e in &k.born {
                    self.destructibles.insert(e.id, *e);
                }
            }
            ServerMsg::AbilityTexts { entries } => {
                for e in entries.iter() {
                    self.ability_texts.insert((e.code, e.level), e.clone());
                }
            }
            ServerMsg::ShopCatalog(c) => {
                self.shops.insert(c.shop, c.entries.clone());
            }
            ServerMsg::PlayerUnits(p) => {
                self.units.clone_from(&p.units);
            }
            ServerMsg::Scoreboard(b) => self.scoreboard = Some(b.clone()),
            ServerMsg::Chat { player, text } => {
                self.chats.push_back((*player, text.clone()));
                while self.chats.len() > CHAT_LOG_CAP {
                    self.chats.pop_front();
                }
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

    /// 某实体的单位类型 rawcode（渲染端选模型/头像的键）；None = 该实体
    /// 无目录类型（合成摆件）或类型尚未下发（防御面——正常流里类型先于实体到达）
    pub fn rawcode(&self, id: EntityId) -> Option<u32> {
        self.rawcodes.get(&id).copied()
    }
}

#[cfg(test)]
mod tests;
