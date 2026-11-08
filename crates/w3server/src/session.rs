//! 对局会话 —— Match：命令受理/定序 → tick 驱动 → 按玩家迷雾过滤下发 → 录像。
//!
//! 编排顺序（[`Match::tick`]）是本 crate 的主干；可见性/投影在 [`crate::view`]，
//! 拒绝码与量化换算在 [`crate::wire`]，泄漏校验在 [`crate::audit`]。
//! Match 的域方法分文件落位（字段同表、impl 分域，interp 域文件同款）：
//! - [`ingest`]：命令受理与 (player, seq) 定序（本层强制，不交给传输层）
//! - [`outfeed`]：连接/下发——Welcome、关键帧与增量 diff、背压丢帧、drain
//! - [`recorder`]：自有录像记账与 W3RP 文档导出
//! - [`slots`]：会话槽台账（座位事件 → VM 16 槽布局，2.6 推导面）
//!
//! 快照队列有上限（[`crate::MAX_QUEUED_FRAMES`]）：客户端不取数据时丢弃最旧的快照而不是
//! 无限堆内存——全量快照自包含，丢旧包不破坏可恢复性。

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard};

use w3proto::{EntityId, EntityState, GameEvent, PlayerId, ServerMsg, Tick, TICK_RATE_HZ};
use w3sim::{ApplyError, Kind, Order as SimOrder, SimEvent, World};

use crate::view::{all_ids, compose_view, filter_events, update_last_seen, visible_ids};
use crate::{APPLY_ERROR_KEEP, HASH_CHECKPOINT_EVERY, MAX_RECORDED_ORDERS};

mod ingest;
mod outfeed;
mod recorder;
mod slots;
mod supplements;
mod tick_probe;

#[cfg(test)]
mod tests;

pub use slots::{
    SessionSlots, SlotInfo, CONTROL_NONE, CONTROL_USER, SLOT_STATE_EMPTY, SLOT_STATE_LEFT,
    SLOT_STATE_PLAYING, VM_SLOTS,
};
pub use tick_probe::{TickProbe, TickStats};

/// 世界「一拍」推进器（ADR-0010 A）：`Match::tick` 的世界推进语义
/// 可替换——合成宿主持 [`World`] 直通 `World::step`（零开销，行为与
/// 哈希逐位不变）；脚本宿主（组装层，w3cli serve）实现为
/// `ScriptedGame` 的脚本泵一拍（VM 时钟 + 世界 + 死亡/buff/相位回灌）。
/// 世界经共享句柄 [`Match::world`] 读面给出（ADR-0010 D）。泵不要求 Send：
/// w3net 的 sim_loop 在**专用 OS 线程**（current_thread runtime）里跑
/// （脚本泵持有的 ScriptedGame 是单线程 VM，跨线程推进不成立）——
/// 连接处理仍在 tokio 线程池，仅模拟线程归属固定
pub trait Pump {
    /// 玩家施法/购买须由持技能册/经济数据的宿主授权；缺席时拒绝。
    fn authorize_order(&mut self, order: SimOrder) -> Result<SimOrder, ApplyError> {
        match order {
            SimOrder::Cast { .. } => Err(ApplyError::CastRejected),
            SimOrder::BuyItem { .. } => Err(ApplyError::BuyRejected),
            _ => Ok(order),
        }
    }
    /// 推进一拍并返回本拍对局事件（Damage/Died；脚本泵顺带完成回灌）。
    /// `world` 为 Match 持有的共享句柄——合成泵即时借还，脚本泵可忽略
    /// （其自身与 backend 共享同一实例）
    fn pump(&mut self, world: &Arc<Mutex<World>>) -> Vec<SimEvent>;
    /// 观测透传：当前世界哈希（长泵/DoD 观测；默认 = 世界自身哈希）
    fn world_hash(&mut self, world: &Arc<Mutex<World>>) -> u64 {
        world.lock().expect("世界锁中毒").hash()
    }
    /// 自家英雄面板供给面（3.14 第二件）：`(玩家槽, 面板)`。脚本泵
    /// 经桥做活体英雄提取；合成泵默认空——无脚本世界即无面板（HUD
    /// 格子保持占位，行为兼容）。ADR-0004 默认空转先例
    fn panels(&mut self) -> Vec<(PlayerId, w3proto::HeroPanel)> {
        Vec::new()
    }
    /// 商店目录供给面：只下发当前可见商店，按玩家/店缓存变更才发。
    /// 合成泵默认空（无脚本库存即无目录）
    fn shops(&mut self) -> Vec<w3proto::ShopCatalog> {
        Vec::new()
    }
    /// 本玩家的活体己方单位列表供给面（酒馆选人链）：`(玩家, 单位列表)`
    /// ——客户端买酒馆英雄的 buyer 归属面（EntityState 无 owner 位）。
    /// 合成泵默认空（无脚本世界即无归属语义）
    fn player_units(&mut self) -> Vec<(PlayerId, Vec<EntityId>)> {
        Vec::new()
    }
    /// 技能文本供给面（tooltip 刀）：面板技能的名称/提示/说明条目——
    /// **泵自带增量**（emitted 缓存，只报未发过的 (code, level)）；
    /// 合成泵默认空（无脚本目录即无文本）。会话侧再做全局去重兜底
    fn ability_texts(&mut self) -> Vec<w3proto::AbilityTextEntry> {
        Vec::new()
    }
    /// 座位控制器翻转供给面（AI 接管刀）：`(座位, MAP_CONTROL 码)`——
    /// 脚本侧 `SetPlayerController` 的 VM→server 回灌，199 的
    /// `NotUserControlled` 闸自此有了脚本局触发源。泵自带影子差分：
    /// **只报变更、首报即基准**（在册座位非 USER 即视作已被接管）。
    /// 合成泵默认空（无脚本世界即无翻转源）
    fn controller_flips(&mut self) -> Vec<(PlayerId, i32)> {
        Vec::new()
    }
    /// 计分板须显式给出收件玩家；规范视点的 UI 不得广播为全局信息。
    fn scoreboards(&mut self) -> Vec<(PlayerId, w3proto::Scoreboard)> {
        Vec::new()
    }
    /// 玩家资源供给面（W5 资源下行）：本玩家金/木/用粮/粮仓——与面板
    /// 不同**全槽在场**（资源栏从 tick 0 显示，选人期不算缺省）。合成泵
    /// 默认空（无脚本经济即无资源语义——HUD 消费面回退隐藏）
    fn resources(&mut self) -> Vec<(PlayerId, w3proto::PlayerResources)> {
        Vec::new()
    }
    /// 地面物品供给面（G4 下行）：当前全集直报，变更对拍由会话侧保证。
    /// 合成泵默认空（无脚本物品语义）
    fn ground_items(&mut self) -> Vec<w3proto::GroundItemEntry> {
        Vec::new()
    }
    /// 自家英雄技能冷却供给面（W5 冷却下行）：快变数据——「变更才发」
    /// 的对拍由会话侧保证，泵侧直报当前全集。合成泵默认空（无脚本
    /// 画像即无冷却语义）
    fn cooldowns(&mut self) -> Vec<(PlayerId, w3proto::Cooldowns)> {
        Vec::new()
    }
    /// 真人聊天上行（真人聊天链）：本拍生效的聊天在泵推进前按提交序送达
    /// ——脚本宿主把它注入 VM 聊天触发器（DotA 的 `-ap` 等模式命令）。
    /// 默认丢弃：合成泵无脚本世界可送
    fn chat(&mut self, player: PlayerId, text: &str) {
        let _ = (player, text);
    }
}

/// 合成宿主泵：单路 3v3 等内置世界的 `World::step` 直通
pub struct SyntheticPump;

impl Pump for SyntheticPump {
    fn pump(&mut self, world: &Arc<Mutex<World>>) -> Vec<SimEvent> {
        world.lock().expect("世界锁中毒").step()
    }
}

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
    map_hash: u64,
    /// 世界共享句柄（ADR-0010 D）：合成与脚本宿主统一经 Rc 共享——
    /// 读面借用合同「仅在两拍之间借用，泵内不重入」
    world: Arc<Mutex<World>>,
    /// 一拍推进器（ADR-0010 A）：合成 = step 直通；脚本 = 脚本泵
    /// （serve 组装层注入；w3server 不依赖 w3bridge）
    pump: Box<dyn Pump>,
    pub slots: Vec<Slot>,
    /// 座位控制器（2.6 组局刀）：座位 → MAP_CONTROL 码，缺席 = USER。
    /// 非 USER 期间该座位玩家命令整批拒（[`Match::submit_seq`] 闸——
    /// AI 接管的首个消费面）；翻转源 = 宿主 [`Match::set_player_control`]
    /// （脚本侧 SetPlayerController 的 VM→server 回灌归 AI 接管刀）
    controls: BTreeMap<PlayerId, i32>,
    /// 观察位连接（**不进 `slots`**：无所有权、不进录像、bots 不代打；
    /// 视图走全量无迷雾口径，命令一律 `NotInMatch`）。id 由传输层从观察槽池分配
    observers: BTreeSet<PlayerId>,
    outbox: BTreeMap<PlayerId, Vec<ServerMsg>>,
    /// 自有录像：命令流（生效序）。`replay()` 可读，[`Match::replay_doc`] 导出成文件格式
    replay: Vec<RecordedOrder>,
    /// 本拍待送泵的聊天（真人聊天链）：生效拍从命令流拦截入队、泵推进前
    /// 冲刷——提交序即送达序（确定性）
    chats: Vec<(PlayerId, String)>,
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
    /// 尾部节奏维持（4.2 余量）：Some(winner) = 终局已定、观察位延迟窗
    /// 按拍放空中——玩家已即时收 GameOver，观察位在环清空的那拍收
    /// （`Match::tick` 头部逐拍放一帧；迟到者经 `join_observer` 即时结局）
    tail_winner: Option<u8>,
    /// 每队人数（3v3=3 / 5v5=5）——录像 Setup 选装的依据（组局刀）
    per_team: u8,
    /// 脚本宿主局（`new_scripted`，serve --map）：世界由组装链重建而非
    /// 内置 arena 造出——录像 Setup 据此导出 `ScriptedDota`（重放器需要
    /// 宿主装载链才能重建世界，见 w3replay::Setup）
    scripted: bool,
    /// 观战延迟窗（tick；0 = 直播——观察位与玩家同帧）。见 [`Match::with_spectator_delay`]
    spectator_delay: Tick,
    /// 观察位共享流的延迟缓冲：(tick, 全量视图, 事件)。窗口长度 = 延迟值；
    /// 只在有观察位时维护（中途加入者从加入点 + 延迟起看，不能观察加入前的过去）
    spectator_ring: VecDeque<(Tick, BTreeMap<EntityId, EntityState>, Vec<GameEvent>)>,
    /// 实体类型册（R3 收口）：id → rawcode。**只增不清**——类型是静态属性
    /// 且世界 id 不复用，留存让雾中残影（实体已不在世界）、观察位延迟环的
    /// 历史帧回放都能查到类型。每拍由活体实体刷新后供 [`Match::send_view`]
    /// 在首见/关键帧前下发（`ServerMsg::EntityTypes`）
    entity_types: BTreeMap<EntityId, u32>,
    /// 已下发的英雄面板（按玩家缓存对拍）：变更才入队——慢变编成数据
    /// 不占关键帧/增量流（3.14 第二件）
    panel_sent: BTreeMap<PlayerId, w3proto::HeroPanel>,
    units_sent: BTreeMap<PlayerId, Vec<EntityId>>,
    /// 已下发的玩家资源（W5 资源下行；按玩家缓存对拍——被动收入/购买/
    /// 赏金都会触发变更重发）
    resources_sent: BTreeMap<PlayerId, w3proto::PlayerResources>,
    /// 已下发的英雄冷却（W5 冷却下行）：逐玩家对拍——快变战场状态，
    /// 战斗期近乎每 tick 重发（4 技 × 12B 小消息）；空表参与对拍
    /// （清空那拍要发，客户端遮罩全隐）
    cooldowns_sent: BTreeMap<PlayerId, w3proto::Cooldowns>,
    /// 技能文本已发集（tooltip 刀）：全局 (code, level)——文本无玩家归属，
    /// 广播语义 + 会话侧去重兜底（泵增量之上的保险）
    texts_sent: std::collections::BTreeSet<(i32, u8)>,
    /// 已下发的商店目录（按玩家/店缓存）：离开视野清目录，再入视野重发。
    shop_sent: BTreeMap<(PlayerId, EntityId), Vec<w3proto::ShopEntry>>,
    /// 已告知的破坏物死亡集（破坏物下行；按连接缓存对拍）：缺席 = 整表
    /// 未发（新连接/重连，`reset_outbox` 清位 → 整表按当前存活位重发）；
    /// 在场 = 已发整表，其后每拍差分世界死亡集只报新死者（变更才发）
    destructs_sent: BTreeMap<PlayerId, BTreeSet<u32>>,
    /// 已告知的破坏物出生集（建树下行腿；按连接缓存对拍）：首见播种当前
    /// 出生集（整表已含出生树），其后每拍差分世界出生集只报新生者；
    /// `reset_outbox` 同清
    destructs_born_sent: BTreeMap<PlayerId, BTreeSet<u32>>,
    /// 已下发的地面物品表（G4 下行；按连接缓存对拍，reset_outbox 清位）
    ground_sent: BTreeMap<PlayerId, Vec<w3proto::GroundItemEntry>>,
    /// 已下发的计分板：按收件玩家缓存，重连清位。
    scoreboard_sent: BTreeMap<PlayerId, w3proto::Scoreboard>,
    /// 逐 tick 墙钟探针（capacity §7，[`TickProbe`]）：缺席 = 零开销
    tick_probe: Option<Arc<TickProbe>>,
}

impl Match {
    pub fn new_3v3() -> Self {
        Self::new_lane(3)
    }

    /// 自制单路 5v5（DoD 10 人局）：槽位 0..=9，英雄 id 按 owner 反查。
    /// 与 new_3v3 同一装配路径，仅每队人数不同
    pub fn new_5v5() -> Self {
        Self::new_lane(5)
    }

    fn new_lane(per_team: usize) -> Self {
        let world = if per_team <= 3 {
            World::new_single_lane_3v3()
        } else {
            World::new_single_lane_5v5()
        };
        // 槽位 → 英雄：按 owner 反查（英雄 id 的分配序是实现细节，不该在这里复刻）
        let slots: Vec<Slot> = (0..(per_team as u8 * 2))
            .map(|p| {
                let hero = world
                    .entities
                    .iter()
                    .find(|e| e.kind == Kind::Hero && e.owner == Some(p))
                    .unwrap_or_else(|| panic!("玩家 {p} 应有一个英雄"))
                    .id;
                Slot {
                    player: p,
                    team: p / per_team as u8,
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
                    map_hash: 0,
                }],
            );
        }
        let mut m = Self {
            map_hash: 0,
            world: Arc::new(Mutex::new(world)),
            pump: Box::new(SyntheticPump),
            slots,
            observers: BTreeSet::new(),
            outbox,
            replay: Vec::new(),
            chats: Vec::new(),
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
            tail_winner: None,
            per_team: per_team as u8,
            scripted: false,
            spectator_delay: 0,
            spectator_ring: VecDeque::new(),
            entity_types: BTreeMap::new(),
            panel_sent: BTreeMap::new(),
            units_sent: BTreeMap::new(),
            resources_sent: BTreeMap::new(),
            cooldowns_sent: BTreeMap::new(),
            texts_sent: std::collections::BTreeSet::new(),
            shop_sent: BTreeMap::new(),
            destructs_sent: BTreeMap::new(),
            destructs_born_sent: BTreeMap::new(),
            ground_sent: BTreeMap::new(),
            scoreboard_sent: BTreeMap::new(),
            tick_probe: None,
            controls: BTreeMap::new(),
        };
        let start_hash = m.world().hash();
        m.start_hash = start_hash;
        m.checkpoints.push((0, m.start_hash)); // tick 0 的检查点：起点本身也要可校验
        m
    }

    /// 脚本宿主对局（ADR-0010 A，serve --map 组装用）：世界由桥的
    /// ScriptedGame 持有（同一 `Arc<Mutex<World>>` 实例经 [`Match::world`]
    /// 投影），一拍由 `pump`（脚本泵）推进。**10 玩家槽预建**
    /// （0..=9，team = p/5，5v5；hero 由脚本运行时创建——Welcome 用
    /// UNKNOWN_ENTITY 哨兵，客户端以 owner 反查自己的单位，假设档）。
    /// 观察位/连接由传输层按既有 Join 流程挂接。
    /// 2.6 组局刀起这是 [`Match::new_scripted_with_slots`] 的 5v5 便捷形态
    pub fn new_scripted(
        world: std::sync::Arc<std::sync::Mutex<World>>,
        pump: Box<dyn Pump>,
    ) -> Self {
        Self::new_scripted_with_slots(world, pump, (0..10).map(|p| (p, p / 5)).collect())
    }

    /// 任意槽布局的脚本宿主对局（2.6 组局刀·容量 12 化）：槽位由
    /// `(座位, 阵营)` 对显式给出——12 人图/非对称布局不再被 5v5 硬编码
    /// 挡住。座位号须互异（传输层按 id 认座）；hero 恒 UNKNOWN_ENTITY
    /// （脚本局英雄运行时创建，同 `new_scripted` 假设档）。`per_team`
    /// 字段对脚本局仅记档用（录像 setup 恒 `ScriptedDota`，见 recorder）
    pub fn new_scripted_with_slots(
        world: std::sync::Arc<std::sync::Mutex<World>>,
        pump: Box<dyn Pump>,
        layout: Vec<(PlayerId, u8)>,
    ) -> Self {
        let per_team: u8 = (layout.len() / 2).max(1) as u8;
        let slots: Vec<Slot> = layout
            .into_iter()
            .map(|(player, team)| Slot {
                player,
                team,
                hero: crate::UNKNOWN_ENTITY,
            })
            .collect();
        let mut outbox = BTreeMap::new();
        for s in &slots {
            outbox.insert(
                s.player,
                vec![ServerMsg::Welcome {
                    player: s.player,
                    tick_rate: TICK_RATE_HZ,
                    hero: crate::UNKNOWN_ENTITY,
                    spectator: false,
                    map_hash: 0,
                }],
            );
        }
        let mut m = Self {
            map_hash: 0,
            world,
            pump,
            per_team,
            scripted: true,
            slots,
            observers: BTreeSet::new(),
            outbox,
            replay: Vec::new(),
            chats: Vec::new(),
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
            tail_winner: None,
            spectator_delay: 0,
            spectator_ring: VecDeque::new(),
            entity_types: BTreeMap::new(),
            panel_sent: BTreeMap::new(),
            units_sent: BTreeMap::new(),
            resources_sent: BTreeMap::new(),
            cooldowns_sent: BTreeMap::new(),
            texts_sent: std::collections::BTreeSet::new(),
            shop_sent: BTreeMap::new(),
            destructs_sent: BTreeMap::new(),
            destructs_born_sent: BTreeMap::new(),
            ground_sent: BTreeMap::new(),
            scoreboard_sent: BTreeMap::new(),
            tick_probe: None,
            controls: BTreeMap::new(),
        };
        let start_hash = m.world().hash();
        m.start_hash = start_hash;
        m.checkpoints.push((0, start_hash));
        m
    }

    /// 观战延迟窗（4.2）：观察位看到的帧恒滞后实况 `ticks` 个 tick——
    /// 比赛信息不因观战提前泄出（DotA 时代的"观战开图报点"由此绝迹）。
    /// 玩家流零影响；0 = 直播（默认，行为与本刀之前逐位一致）。
    /// **假设而非实证**（记此处待真机观战校准）：终局触发时尾窗一次性
    /// 补发（帧序保持、尾部节奏不为观战维持）。
    pub fn with_spectator_delay(mut self, ticks: Tick) -> Self {
        self.spectator_delay = ticks;
        self
    }

    /// 运行时调节观战延迟窗（4.2 余量，M6 运营面）：不重建 Match、不影响
    /// 玩家流与世界确定性。环形窗沿用既有语义——
    /// - **调小**：下一拍一次性补发超额历史帧（帧序不变，观察位快进）；
    /// - **调大**：窗内已有帧保留，在窗口重新填满前观察位无新帧
    ///   （冻结；绝不越过 live−新延迟的前沿），随后按新窗续流；
    /// - **调 0**：下一拍先把积压按序冲完，再切实况直播。
    ///
    /// 调大时的冻结是**信息纪律**的选择：宁可停帧，也不把「比承诺延迟
    /// 更新的画面」提前泄给观察位（与 111 刀「重连者不越过延迟前沿」
    /// 同一不变量）。
    pub fn set_spectator_delay(&mut self, ticks: Tick) {
        self.spectator_delay = ticks;
    }

    /// 当前观战延迟窗（tick；0 = 直播）——运行时调节后的读回面
    pub fn spectator_delay(&self) -> Tick {
        self.spectator_delay
    }

    /// 世界只读借用（ADR-0010 D；借用合同：仅在两拍之间借用）
    pub fn world(&self) -> MutexGuard<'_, World> {
        self.world.lock().expect("世界锁中毒")
    }

    /// 直接改写世界（仅测试/无头工具编排用；正常流程只经 submit/tick）
    pub fn world_mut(&mut self) -> MutexGuard<'_, World> {
        self.world.lock().expect("世界锁中毒")
    }

    pub fn slot_of(&self, player: PlayerId) -> Option<&Slot> {
        self.slots.iter().find(|s| s.player == player)
    }

    /// 座位控制器写入面（2.6 组局刀）：AI 接管/交还时宿主调用。
    /// 码 = common.j `MAP_CONTROL_*`（0=USER、1=COMPUTER…，与
    /// [`crate::SessionSlots`] 的 CONTROL_* 同源）；非 USER 期间该座位
    /// 玩家命令整批拒，回 USER 即恢复受理
    pub fn set_player_control(&mut self, player: PlayerId, code: i32) {
        if code == CONTROL_USER {
            self.controls.remove(&player); // 回默认不养键：缺席即 USER
        } else {
            self.controls.insert(player, code);
        }
    }

    /// 座位控制器读回（观测面，台账/测试用）：缺席 = USER
    pub fn player_control(&self, player: PlayerId) -> i32 {
        self.controls.get(&player).copied().unwrap_or(CONTROL_USER)
    }

    /// 该队伍此刻的可见实体 id 集合（几何判定；台账口径的唯一来源）
    pub fn visible_ids(&self, team: u8) -> BTreeSet<EntityId> {
        visible_ids(&self.world(), team)
    }

    /// 该队伍此刻的完整可见状态（与下发口径同源：实见 ∪ 冻结残影）。
    /// 台账在 [`Match::tick`] 里刷新，两次 tick 之间查询时残影口径与上一帧一致
    pub fn visible_state(&self, team: u8) -> BTreeMap<EntityId, EntityState> {
        let vis = visible_ids(&self.world(), team);
        compose_view(&self.world(), &vis, &self.last_seen[team as usize])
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

    /// 推进一个 tick 的外壳：探针挂载时首尾墙钟入册（[`TickProbe`]——
    /// 只进报告不进模拟，早退拍同在册）；干活在 [`Self::tick_inner`]。
    pub fn tick(&mut self) {
        let probe_t0 = self.tick_probe.as_ref().map(|_| std::time::Instant::now());
        self.tick_inner();
        if let (Some(probe), Some(t0)) = (self.tick_probe.as_ref(), probe_t0) {
            probe.record_us(t0.elapsed());
        }
    }

    /// 推进一个 tick：**命令生效 → 模拟 → 按玩家 diff → 入队**（终局补发 GameOver）
    ///
    /// 下发策略：该玩家的错峰关键帧 tick、或丢过帧/刚连上时发全量
    /// [`Snapshot`] 关键帧；其余 tick 发 [`Delta`]（只带 removed + 变化的实体 + 事件），
    /// 完全没有变化且无事件时**一个字节都不发**。
    fn tick_inner(&mut self) {
        if self.world().winner.is_some() && self.game_over_sent {
            return;
        }
        // 尾部节奏维持（4.2 余量收口）：终局后观察位延迟窗按原节拍逐拍
        // 放空（一拍一帧），环清空的那拍发 GameOver——终局消息永不早于
        // 延迟流最后一帧（不变式与 v1 冲尾窗同），观战不再跳切到结算屏。
        // 期间世界已冻结（World::step 终局即停），本拍不推进模拟/不收令
        if let Some(winner) = self.tail_winner {
            if let Some((t, ents, evs)) = self.spectator_ring.pop_front() {
                let entity_types = std::mem::take(&mut self.entity_types);
                for player in self.observers.clone() {
                    self.send_view(player, &entity_types, &ents, &evs, t);
                }
                self.entity_types = entity_types;
            } else {
                for player in self.observers.clone() {
                    self.outbox
                        .get_mut(&player)
                        .expect("观察位建表时已插入")
                        .push(ServerMsg::GameOver { winner });
                }
                self.tail_winner = None;
                self.game_over_sent = true;
            }
            return;
        }
        // —— 命令生效：迭代序 = (player, seq) 升序，与提交顺序无关 ——
        let eff_tick = self.world().tick + 1;
        for ((player, seq), orders) in std::mem::take(&mut self.pending) {
            for o in orders {
                // 聊天令（真人聊天链）：先于一切闸拦截——记入录像命令流
                // （重放保真：真人 `-ap` 是模拟输入），转待发队列送泵；
                // 不进 world.apply（世界零语义）也不进授权闸（无单位面）
                if let SimOrder::Chat { .. } = o {
                    if self.replay.len() >= MAX_RECORDED_ORDERS {
                        self.replay_truncated = true;
                    } else {
                        self.replay.push(RecordedOrder {
                            tick: eff_tick,
                            player,
                            seq,
                            order: o,
                        });
                    }
                    self.chats.push((player, o.chat_text().to_string()));
                    continue;
                }
                let authorized = self
                    .authorize_pending(player, o)
                    .and_then(|o| self.pump.authorize_order(o));
                let applied = authorized.and_then(|o| self.world_mut().apply(o).map(|()| o));
                match applied {
                    Ok(o) => {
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
        let pre: Vec<BTreeSet<EntityId>> = (0..2)
            .map(|team| visible_ids(&self.world(), team))
            .collect();

        // 聊天上行冲刷（真人聊天链）：本拍生效的聊天先于泵推进送达宿主
        // （提交序 = 送达序，确定性；宿主在 VM 时钟推进前入队聊天事件）
        let chats = std::mem::take(&mut self.chats);
        for (player, text) in &chats {
            self.pump.chat(*player, text);
        }
        // 下行广播（真人聊天链的下行半边）：全员同发——含发送者回显
        // （原版语义：自己也看得到自己发的行）与观察位（看直播也要看
        // 得到聊天）。chats 序 = 命令生效序 (player, seq) 升序，广播序
        // 照此，确定性；与 pump.chat 同拍，客户端显示与 VM 聊天事件
        // 同 tick 对齐。纯事件消息：不进关键帧/增量流，重连不补发
        if !chats.is_empty() {
            for p in self
                .slots
                .iter()
                .map(|s| &s.player)
                .chain(self.observers.iter())
            {
                if let Some(q) = self.outbox.get_mut(p) {
                    for (player, text) in &chats {
                        q.push(ServerMsg::Chat {
                            player: *player,
                            text: text.clone(),
                        });
                    }
                }
            }
        }

        let events = self.pump.pump(&self.world);
        // Controller changes produced by this VM step affect commands submitted
        // after this tick; commands already drained above finish under old control.
        for (player, code) in self.pump.controller_flips() {
            self.set_player_control(player, code);
        }

        // 录像检查点：这一步之后的世界哈希（错峰不需要——它不是下发，只是本地记账）
        if self.checkpoint_every > 0 && self.world().tick.is_multiple_of(self.checkpoint_every) {
            let t = self.world().tick;
            let h = self.world().hash();
            self.checkpoints.push((t, h));
        }

        // tick 结束时的可见集合：下发口径（客户端看到的当下战场）
        let post: Vec<BTreeSet<EntityId>> = (0..2)
            .map(|team| visible_ids(&self.world(), team))
            .collect();

        // 每队只算一次实体表与事件流，玩家之间共享（同队视野相同）。
        // 先刷新"最后所见"台账，再按 实见 ∪ 冻结残影 组出下发口径
        for (team, vis) in post.iter().enumerate() {
            let mut seen = std::mem::take(&mut self.last_seen[team]);
            update_last_seen(&self.world(), team as u8, vis, &mut seen);
            self.last_seen[team] = seen;
        }
        let entities_of: Vec<BTreeMap<EntityId, EntityState>> = post
            .iter()
            .enumerate()
            .map(|(team, vis)| compose_view(&self.world(), vis, &self.last_seen[team]))
            .collect();
        let events_of: Vec<Vec<GameEvent>> =
            pre.iter().map(|vis| filter_events(&events, vis)).collect();

        // 类型册刷新（R3 收口）：活体实体逐拍入册（id 序遍历，§5.5）；
        // 旧条目保留——见字段注释（残影/延迟环回放依赖留存）。一拍内
        // 三处 send_view 共用同一份快照：类型静态，环回放的历史帧查同值
        let mut entity_types = std::mem::take(&mut self.entity_types);
        for e in self.world().entities.iter() {
            if let Some(rc) = e.unit_definition.map(|d| d.type_id).filter(|&t| t != 0) {
                entity_types.insert(e.id, rc as u32);
            }
        }

        let roster: Vec<(PlayerId, usize)> = self
            .slots
            .iter()
            .map(|s| (s.player, s.team as usize))
            .collect();
        let tick = self.world().tick;
        for (player, t) in roster {
            self.send_view(player, &entity_types, &entities_of[t], &events_of[t], tick);
        }

        self.publish_panels_and_texts();
        self.publish_player_units();
        self.publish_resources();
        self.publish_cooldowns();
        self.publish_scoreboards();
        self.publish_shops(&post);
        self.publish_destructables();
        self.publish_ground_items();

        // —— 观察位：全量无迷雾口径（实况全集；不维护残影台账——
        //    全量视图下"最后所见"无从谈起，隐身单位也直接可见）。
        //    延迟窗（4.2）> 0 时：共享流先进环形缓冲，每 tick 投递
        //    tick−D 的历史帧——观察位恒滞后 D tick，且每个观察位的增量
        //    链照常由 send_view 对自己的基线维护。窗口只在有观察位时
        //    维护：中途加入者的首帧是加入点 + D 的关键帧（不能观察
        //    加入前的过去——防"先进游戏看直播再下场"的信息倒灌）——
        if !self.observers.is_empty() {
            let all = all_ids(&self.world());
            let obs_entities = compose_view(&self.world(), &all, &BTreeMap::new());
            let obs_events = filter_events(&events, &all);
            if self.spectator_delay == 0 {
                // 运行时刚切回直播（4.2 余量）：先把环形窗积压按序冲完，
                // 再发本拍实况——帧序不变，观察位不跳过任何已缓冲 tick
                while let Some((t, ents, evs)) = self.spectator_ring.pop_front() {
                    for player in self.observers.clone() {
                        self.send_view(player, &entity_types, &ents, &evs, t);
                    }
                }
                for player in self.observers.clone() {
                    self.send_view(player, &entity_types, &obs_entities, &obs_events, tick);
                }
            } else {
                self.spectator_ring
                    .push_back((tick, obs_entities, obs_events));
                while self.spectator_ring.len() as Tick > self.spectator_delay {
                    let (t, ents, evs) = self.spectator_ring.pop_front().expect("上方已保证非空");
                    for player in self.observers.clone() {
                        self.send_view(player, &entity_types, &ents, &evs, t);
                    }
                }
            }
        }
        let winner = self.world().winner;
        if let Some(winner) = winner {
            // 终局快照：录像的收尾（胜者 + 终局哈希，二者都用于回放的最终断言）
            if self.recorded_end.is_none() {
                let t = self.world().tick;
                let h = self.world().hash();
                self.recorded_end = Some((t, Some(winner), h));
            }
            if self.spectator_delay > 0
                && !self.observers.is_empty()
                && !self.spectator_ring.is_empty()
            {
                // 尾部节奏维持（4.2 余量收口）：延迟窗有积压不倾倒——
                // **玩家即时收 GameOver**（实况流本拍已走到终局帧）；
                // 观察位转入逐拍放空（tick 头部），环清空的那拍收
                // GameOver——终局消息仍不早于延迟流最后一帧（不变式同 v1）
                for p in self.slots.iter().map(|s| &s.player) {
                    self.outbox
                        .get_mut(p)
                        .expect("槽位建表时已插入")
                        .push(ServerMsg::GameOver { winner });
                }
                self.tail_winner = Some(winner);
            } else {
                // 无延迟窗/无观察位/环空：v1 行为——冲尾窗 + 全员 GameOver
                while let Some((t, ents, evs)) = self.spectator_ring.pop_front() {
                    for player in self.observers.clone() {
                        self.send_view(player, &entity_types, &ents, &evs, t);
                    }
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
        self.entity_types = entity_types;
    }
}
