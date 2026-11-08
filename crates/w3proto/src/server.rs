//! 下行（服务器 → 客户端）：`Welcome`/关键帧/增量/终局/拒绝原因码的编解码。
//!
//! 解码纪律与上行同源：计数上限（实体 4096/事件 8192/移除 4096/类型条目 4096）、
//! bool 只认 0/1（残影位与 spectator 位同纪律——非法值拒收而不是"猜一个"）。

use crate::entity::{EntityKind, EntityState, GameEvent};
use crate::frame::{Delta, Snapshot};
use crate::wire::{Cur, ProtoError, Put};
use crate::{EntityId, PlayerId};

mod reject;
mod supply;

pub use reject::RejectCode;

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
        /// 静态地图归档指纹；0 = 内置场景。公开资源，不携带战场状态。
        map_hash: u64,
    },
    /// 全量关键帧（开局、重连、周期重同步）
    Snapshot(Snapshot),
    /// 对局结束（winner = 队伍号）
    GameOver { winner: u8 },
    /// 实体级增量（相对上一帧）
    Delta(Delta),
    /// 实体类型册（R3 收口）：`(id, rawcode)` 对——单位类型是**静态**属性，
    /// 只在该实体首见（或关键帧重建）时随帧下行一次，增量帧零字节。
    /// 恒在引入这些 id 的 `Snapshot`/`Delta` **之前**发送：客户端先拿到
    /// 类型再见到实体，不存在「见过但不知道是什么」的中间态。
    /// 消费方按 rawcode 选模型/头像/技能表（ART3D §5 第 4 缝）
    EntityTypes(Vec<(EntityId, u32)>),
    /// 自家英雄面板（3.14 第二件）：技能册 + 背包——**按玩家定向、变更才发**
    /// （不进关键帧/增量流：这是慢变的编成数据，不是战场状态）。观察位不发。
    /// 合成局无脚本泵 = 无本消息（HUD 格子保持占位，行为兼容）
    HeroPanel(HeroPanel),
    /// 商店目录（客户端商店面 v1）：某店的上架物 + 价 + 库存——
    /// **仅可见玩家接收、按玩家/店缓存**；离开视野发送空目录。
    ShopCatalog(ShopCatalog),
    /// 本玩家的活体己方单位列表（酒馆选人链）：**按玩家定向、变更才发**。
    /// `EntityState` 只带 team 不带 owner——客户端无从判定「自己的单位」；
    /// 选人期买酒馆英雄的 buyer 是玩家的非英雄代理单位（185 e2e 实证每座
    /// 3 只其一恒在酒馆交互圈），本消息补这一归属面（id 序，容量上限
    /// [`PLAYER_UNITS_CAP`]）。观察位不发（不指挥单位）
    PlayerUnits(PlayerUnits),
    /// 计分板（客户端壳，162 刀）：脚本 multiboard 的显示态快照——
    /// **按宿主指定玩家定向、变更才发**；空板表示本地板已关闭。
    Scoreboard(Scoreboard),
    /// 聊天广播（真人聊天链下行）：某玩家发的聊天行——**全员同发**
    /// （含发送者回显 = 原版语义；观察位同收——看直播也要看得到聊天）。
    /// 即发即弃的事件消息（不占关键帧/增量流，也不参与重连恢复——错过
    /// 就错过，与 [`ServerMsg::Rejected`] 同口径）。文本 = `Order::Chat`
    /// 原文（ASCII ≤63B 的上行不变式顺带继承，`put_text` 只是搬运）
    Chat { player: PlayerId, text: String },
    /// 技能文本下行（轨道⑩ 长尾·tooltip 刀）：HeroPanel 同拍伴随的
    /// **静态文本册**——面板上技能的 `Name=`/`Tip=`/`Ubertip=`（238 刀
    /// AbilityStrings 侧表的搬运，色码与 `<码,Data>` 占位符如实透传）。
    /// 按 `(player, code, level)` 去重后发（session 缓存——文本静态，
    /// 一发到位；升级换级号才补发新级）。不占关键帧/增量流、不参与
    /// 重连恢复（重连后 panels 重发同拍自然补齐——同 ShopCatalog 语义）
    AbilityTexts { entries: Vec<AbilityTextEntry> },
    /// 玩家资源四元（W5 资源下行）：金/木/用粮/粮仓——**按玩家定向、
    /// 变更才发**（HeroPanel 同款缓存对拍；被动收入/购买/赏金都会触发）。
    /// 资源非英雄面：选人期（无英雄）也照发——原版资源栏从开局在场。
    /// 不占关键帧/增量流、不参与重连恢复（重连后下拍变更检测自然补齐）
    PlayerResources(PlayerResources),
    /// 自家英雄技能冷却（W5 冷却下行）：快变战场状态——变更才发（每
    /// tick 递减近乎恒变，战斗期 ~20Hz 小消息；无冷却期空表抑制）。
    /// 按玩家定向（只报自家英雄——敌方冷却不可见，原版同判）。
    /// 不占关键帧/增量流、不参与重连恢复（重连后下拍对拍自然补齐）
    Cooldowns(Cooldowns),
    /// 破坏物静态册（轨道⑪ G3 下行腿）：静态地图件一次下行——连接
    /// 建立/重连整表重发（当前存活位），其后逐 tick 零字节；树全可见
    /// （GAMEPLAY §三：静态地形件不进迷雾台账）——广播语义无玩家归属，
    /// 观察位同收。不占关键帧/增量流
    Destructables(Destructables),
    /// 破坏物死亡增量：本拍新死亡的 id 集——变更才发（树死是罕见事件）。
    /// 状态变更非事件流：TCP 可靠流下不丢；重连者由整表按当前位重建，
    /// 本消息不参与重连恢复。不占关键帧/增量流
    DestructableDelta(DestructableDelta),
    /// 地面物品册（轨道⑪ G4 地面物品下行）：**整表覆盖、变更才发**——
    /// 掉落/拾取/移除那拍发当前全表，空表参与对拍（拾到最后一件也要发，
    /// 客户端清地面层）。物品全可见假设档（GAMEPLAY §三）——广播语义
    /// 无玩家归属，观察位同收。不占关键帧/增量流；重连按缓存清位整表
    /// 重发（reset_outbox 清台账）
    GroundItems(GroundItems),
    /// 某批命令被拒（不可靠送达：丢了只影响一行提示，不影响状态机）
    Rejected { code: RejectCode },
}

pub use supply::{
    AbilityTextEntry, Cooldowns, DestructableDelta, Destructables, DestructibleEntry,
    GroundItemEntry, GroundItems, HeroPanel, PlayerResources, PlayerUnits, Scoreboard, ShopCatalog,
    ShopEntry, ABILITY_TEXTS_CAP, COOLDOWN_CAP, DESTRUCTABLES_CAP, DESTRUCT_KILL_CAP,
    GROUND_ITEMS_CAP, ITEM_CD_CAP, PANEL_ABILITY_CAP, PANEL_ITEM_CAP, PLAYER_UNITS_CAP,
    SCOREBOARD_CELLS_CAP,
    SCOREBOARD_TEXT_CAP, SHOP_ENTRY_CAP,
};

impl ServerMsg {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        match self {
            ServerMsg::Welcome {
                player,
                tick_rate,
                hero,
                spectator,
                map_hash,
            } => {
                out.put(1);
                out.put(*player);
                out.put_u32(*tick_rate);
                out.put_u32(*hero);
                // 尾追字段：新客户端多读一字节，老客户端不认识新 Welcome 会
                // 因长度不匹配报 Truncated——仓库内两端同版本发布，可接受
                out.put(u8::from(*spectator));
                out.extend_from_slice(&map_hash.to_le_bytes());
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
            ServerMsg::EntityTypes(pairs) => {
                out.put(6);
                out.put_u16(pairs.len().min(u16::MAX as usize) as u16);
                for (id, rawcode) in pairs {
                    out.put_u32(*id);
                    out.put_u32(*rawcode);
                }
            }
            ServerMsg::HeroPanel(p) => {
                out.put(7);
                out.put_u32(p.hero);
                // 学技余量（学技能链）：i32 以 u32 位型上线（order.rs 4CC 同款
                // 位转换；值域 0..=等级差，非负小值）
                out.put_u32(p.skill_points as u32);
                out.put(p.abilities.len().min(u8::MAX as usize) as u8);
                for (code, level) in &p.abilities {
                    out.put_u32(*code as u32);
                    out.put(*level);
                }
                out.put(p.items.len().min(u8::MAX as usize) as u8);
                for (slot, code, charges) in &p.items {
                    out.put(*slot);
                    out.put_u32(*code as u32);
                    out.put(*charges);
                }
                // 三围（S4）：i32 以 u32 位型上线（skill_points 同款）
                out.put_u32(p.stats.0 as u32);
                out.put_u32(p.stats.1 as u32);
                out.put_u32(p.stats.2 as u32);
                // 耗魔行（W2 法力门）：槽序对齐 abilities，i32 位型
                out.put(p.mana_costs.len().min(PANEL_ABILITY_CAP) as u8);
                for c in p.mana_costs.iter().take(PANEL_ABILITY_CAP) {
                    out.put_u32(*c as u32);
                }
            }
            ServerMsg::ShopCatalog(c) => {
                out.put(8);
                out.put_u32(c.shop);
                out.put(c.entries.len().min(u8::MAX as usize) as u8);
                for e in &c.entries {
                    out.put_u32(e.item as u32);
                    out.put_u32(e.price);
                    out.put(e.stock);
                    out.put(e.max);
                    put_text(&mut out, &e.name);
                }
            }
            ServerMsg::Scoreboard(b) => {
                out.put(9);
                put_text(&mut out, &b.title);
                out.put(b.rows);
                out.put(b.cols);
                out.put_u16(b.cells.len().min(u16::MAX as usize) as u16);
                for (row, col, text) in &b.cells {
                    out.put(*row);
                    out.put(*col);
                    put_text(&mut out, text);
                }
            }
            ServerMsg::PlayerUnits(p) => {
                out.put(10);
                out.put_u16(p.units.len().min(u16::MAX as usize) as u16);
                for id in &p.units {
                    out.put_u32(*id);
                }
            }
            ServerMsg::Chat { player, text } => {
                out.put(11);
                out.put(*player);
                put_text(&mut out, text);
            }
            ServerMsg::AbilityTexts { entries } => {
                out.put(12);
                out.put(entries.len().min(ABILITY_TEXTS_CAP) as u8);
                for e in entries.iter().take(ABILITY_TEXTS_CAP) {
                    out.put_u32(e.code as u32);
                    out.put(e.level);
                    put_text(&mut out, &e.name);
                    put_text(&mut out, &e.tip);
                    put_text(&mut out, &e.ubertip);
                    // 施法热键（S6 依赖#3）：单字符串，缺席空串——排尾，
                    // 旧客户端解到 ubertip 为止可继续读（前向宽容无必要，
                    // 同仓同版；写死序防两处漂移）
                    put_text(&mut out, &e.hotkey);
                }
            }
            ServerMsg::PlayerResources(r) => {
                out.put(13);
                // 四元 i32 以 u32 位型上线（skill_points 同款位转换：
                // 金/木值域非负小值，JASS i32 全域可环回）
                out.put_u32(r.gold as u32);
                out.put_u32(r.lumber as u32);
                out.put_u32(r.food_used as u32);
                out.put_u32(r.food_cap as u32);
            }
            ServerMsg::Cooldowns(c) => {
                out.put(14);
                out.put_u32(c.hero);
                out.put(c.entries.len().min(COOLDOWN_CAP) as u8);
                for (code, remaining, total) in c.entries.iter().take(COOLDOWN_CAP) {
                    out.put_u32(*code as u32);
                    out.put_u32(*remaining);
                    out.put_u32(*total);
                }
                out.put(c.items.len().min(ITEM_CD_CAP) as u8);
                for (slot, remaining, total) in c.items.iter().take(ITEM_CD_CAP) {
                    out.put(*slot);
                    out.put_u32(*remaining);
                    out.put_u32(*total);
                }
            }
            ServerMsg::Destructables(d) => {
                out.put(15);
                out.put_u16(d.entries.len().min(DESTRUCTABLES_CAP) as u16);
                for e in d.entries.iter().take(DESTRUCTABLES_CAP) {
                    out.put_u32(e.id);
                    out.put_u32(e.kind as u32); // 4CC 位型（skill_points 同款）
                    out.put_u32(e.variation as u32); // i32 位型
                    out.put_i16(e.x);
                    out.put_i16(e.y);
                    out.put_i16(e.z);
                    out.put_u32(e.hp as u32);
                    out.put(u8::from(e.alive));
                }
            }
            ServerMsg::DestructableDelta(k) => {
                out.put(16);
                out.put_u16(k.killed.len().min(DESTRUCT_KILL_CAP) as u16);
                for id in k.killed.iter().take(DESTRUCT_KILL_CAP) {
                    out.put_u32(*id);
                }
                // born 排尾增列（建树下行腿）：条目线格式与静态册同构
                out.put_u16(k.born.len().min(DESTRUCT_KILL_CAP) as u16);
                for e in k.born.iter().take(DESTRUCT_KILL_CAP) {
                    out.put_u32(e.id);
                    out.put_u32(e.kind as u32); // 4CC 位型（静态册同款）
                    out.put_u32(e.variation as u32); // i32 位型
                    out.put_i16(e.x);
                    out.put_i16(e.y);
                    out.put_i16(e.z);
                    out.put_u32(e.hp as u32);
                    out.put(u8::from(e.alive));
                }
            }
            ServerMsg::GroundItems(g) => {
                out.put(17);
                out.put_u16(g.entries.len().min(GROUND_ITEMS_CAP) as u16);
                for e in g.entries.iter().take(GROUND_ITEMS_CAP) {
                    out.put_u32(e.id);
                    out.put_u32(e.code as u32); // 4CC 位型（skill_points 同款）
                    out.put_i16(e.x);
                    out.put_i16(e.y);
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
                let map_hash = u64::from_le_bytes(c.take(8)?.try_into().expect("已校验长度"));
                Ok(ServerMsg::Welcome {
                    player,
                    tick_rate,
                    hero,
                    spectator,
                    map_hash,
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
            6 => {
                let n = c.u16()? as usize;
                if n > 4096 {
                    return Err(ProtoError::TooMany {
                        what: "类型条目",
                        n,
                        cap: 4096,
                    });
                }
                let mut pairs = Vec::with_capacity(n);
                for _ in 0..n {
                    let id = c.u32()?;
                    let rawcode = c.u32()?;
                    pairs.push((id, rawcode));
                }
                Ok(ServerMsg::EntityTypes(pairs))
            }
            7 => {
                let hero = c.u32()?;
                let skill_points = c.u32()? as i32;
                let n = c.u8()? as usize;
                if n > PANEL_ABILITY_CAP {
                    return Err(ProtoError::TooMany {
                        what: "面板技能",
                        n,
                        cap: PANEL_ABILITY_CAP,
                    });
                }
                let mut abilities = Vec::with_capacity(n);
                for _ in 0..n {
                    let code = c.u32()? as i32;
                    let level = c.u8()?;
                    abilities.push((code, level));
                }
                let m = c.u8()? as usize;
                if m > PANEL_ITEM_CAP {
                    return Err(ProtoError::TooMany {
                        what: "面板物品",
                        n: m,
                        cap: PANEL_ITEM_CAP,
                    });
                }
                let mut items = Vec::with_capacity(m);
                for _ in 0..m {
                    let slot = c.u8()?;
                    let code = c.u32()? as i32;
                    let charges = c.u8()?;
                    items.push((slot, code, charges));
                }
                let stats = (c.u32()? as i32, c.u32()? as i32, c.u32()? as i32);
                // 耗魔行（W2 法力门，尾追字段——同版本两端先例）
                let n = c.u8()? as usize;
                if n > PANEL_ABILITY_CAP {
                    return Err(ProtoError::TooMany {
                        what: "耗魔条目",
                        n,
                        cap: PANEL_ABILITY_CAP,
                    });
                }
                let mut mana_costs = Vec::with_capacity(n);
                for _ in 0..n {
                    mana_costs.push(c.u32()? as i32);
                }
                Ok(ServerMsg::HeroPanel(HeroPanel {
                    hero,
                    skill_points,
                    abilities,
                    items,
                    stats,
                    mana_costs,
                }))
            }
            8 => {
                let shop = c.u32()?;
                let n = c.u8()? as usize;
                if n > SHOP_ENTRY_CAP {
                    return Err(ProtoError::TooMany {
                        what: "目录条目",
                        n,
                        cap: SHOP_ENTRY_CAP,
                    });
                }
                let mut entries = Vec::with_capacity(n);
                for _ in 0..n {
                    let item = c.u32()? as i32;
                    let price = c.u32()?;
                    let stock = c.u8()?;
                    let max = c.u8()?;
                    let name = read_text(&mut c)?;
                    entries.push(ShopEntry {
                        item,
                        price,
                        stock,
                        max,
                        name,
                    });
                }
                Ok(ServerMsg::ShopCatalog(ShopCatalog { shop, entries }))
            }
            9 => {
                let title = read_text(&mut c)?;
                let rows = c.u8()?;
                let cols = c.u8()?;
                let n = c.u16()? as usize;
                if n > SCOREBOARD_CELLS_CAP {
                    return Err(ProtoError::TooMany {
                        what: "计分板格",
                        n,
                        cap: SCOREBOARD_CELLS_CAP,
                    });
                }
                let mut cells = Vec::with_capacity(n);
                for _ in 0..n {
                    let row = c.u8()?;
                    let col = c.u8()?;
                    let text = read_text(&mut c)?;
                    cells.push((row, col, text));
                }
                Ok(ServerMsg::Scoreboard(Scoreboard {
                    title,
                    rows,
                    cols,
                    cells,
                }))
            }
            10 => {
                let n = c.u16()? as usize;
                if n > PLAYER_UNITS_CAP {
                    return Err(ProtoError::TooMany {
                        what: "玩家单位",
                        n,
                        cap: PLAYER_UNITS_CAP,
                    });
                }
                let mut units = Vec::with_capacity(n);
                for _ in 0..n {
                    units.push(c.u32()?);
                }
                Ok(ServerMsg::PlayerUnits(PlayerUnits { units }))
            }
            11 => {
                let player = c.u8()?;
                let text = read_text(&mut c)?;
                Ok(ServerMsg::Chat { player, text })
            }
            12 => {
                let n = c.u8()? as usize;
                if n > ABILITY_TEXTS_CAP {
                    return Err(ProtoError::TooMany {
                        what: "技能文本条目",
                        n,
                        cap: ABILITY_TEXTS_CAP,
                    });
                }
                let mut entries = Vec::with_capacity(n);
                for _ in 0..n {
                    let code = c.u32()? as i32;
                    let level = c.u8()?;
                    let name = read_text(&mut c)?;
                    let tip = read_text(&mut c)?;
                    let ubertip = read_text(&mut c)?;
                    let hotkey = read_text(&mut c)?;
                    entries.push(AbilityTextEntry {
                        code,
                        level,
                        name,
                        tip,
                        ubertip,
                        hotkey,
                    });
                }
                Ok(ServerMsg::AbilityTexts { entries })
            }
            13 => {
                let gold = c.u32()? as i32;
                let lumber = c.u32()? as i32;
                let food_used = c.u32()? as i32;
                let food_cap = c.u32()? as i32;
                Ok(ServerMsg::PlayerResources(PlayerResources {
                    gold,
                    lumber,
                    food_used,
                    food_cap,
                }))
            }
            14 => {
                let hero = c.u32()?;
                let n = c.u8()? as usize;
                if n > COOLDOWN_CAP {
                    return Err(ProtoError::TooMany {
                        what: "冷却条目",
                        n,
                        cap: COOLDOWN_CAP,
                    });
                }
                let mut entries = Vec::with_capacity(n);
                for _ in 0..n {
                    let code = c.u32()? as i32;
                    let remaining = c.u32()?;
                    let total = c.u32()?;
                    entries.push((code, remaining, total));
                }
                let item_n = c.u8()? as usize;
                if item_n > ITEM_CD_CAP {
                    return Err(ProtoError::TooMany {
                        what: "物品冷却",
                        n: item_n,
                        cap: ITEM_CD_CAP,
                    });
                }
                let mut items = Vec::with_capacity(item_n);
                for _ in 0..item_n {
                    let slot = c.u8()?;
                    let remaining = c.u32()?;
                    let total = c.u32()?;
                    items.push((slot, remaining, total));
                }
                Ok(ServerMsg::Cooldowns(Cooldowns { hero, entries, items }))
            }
            15 => {
                let n = c.u16()? as usize;
                if n > DESTRUCTABLES_CAP {
                    return Err(ProtoError::TooMany {
                        what: "破坏物条目",
                        n,
                        cap: DESTRUCTABLES_CAP,
                    });
                }
                let mut entries = Vec::with_capacity(n);
                for _ in 0..n {
                    let id = c.u32()?;
                    let kind = c.u32()? as i32;
                    let variation = c.u32()? as i32;
                    let x = c.i16()?;
                    let y = c.i16()?;
                    let z = c.i16()?;
                    let hp = c.u32()? as i32;
                    // 存活位同 ghost 纪律：bool 只认 0/1，非法值拒收
                    let alive = match c.u8()? {
                        0 => false,
                        1 => true,
                        t => return Err(ProtoError::BadTag(t)),
                    };
                    entries.push(DestructibleEntry {
                        id,
                        kind,
                        variation,
                        x,
                        y,
                        z,
                        hp,
                        alive,
                    });
                }
                Ok(ServerMsg::Destructables(Destructables { entries }))
            }
            16 => {
                let n = c.u16()? as usize;
                if n > DESTRUCT_KILL_CAP {
                    return Err(ProtoError::TooMany {
                        what: "破坏物死亡条目",
                        n,
                        cap: DESTRUCT_KILL_CAP,
                    });
                }
                let mut killed = Vec::with_capacity(n);
                for _ in 0..n {
                    killed.push(c.u32()?);
                }
                // born 排尾增列（建树下行腿）：条目线格式与静态册同构，
                // 存活位同 ghost 纪律（bool 只认 0/1）
                let bn = c.u16()? as usize;
                if bn > DESTRUCT_KILL_CAP {
                    return Err(ProtoError::TooMany {
                        what: "破坏物出生条目",
                        n: bn,
                        cap: DESTRUCT_KILL_CAP,
                    });
                }
                let mut born = Vec::with_capacity(bn);
                for _ in 0..bn {
                    let id = c.u32()?;
                    let kind = c.u32()? as i32;
                    let variation = c.u32()? as i32;
                    let x = c.i16()?;
                    let y = c.i16()?;
                    let z = c.i16()?;
                    let hp = c.u32()? as i32;
                    let alive = match c.u8()? {
                        0 => false,
                        1 => true,
                        t => return Err(ProtoError::BadTag(t)),
                    };
                    born.push(DestructibleEntry {
                        id,
                        kind,
                        variation,
                        x,
                        y,
                        z,
                        hp,
                        alive,
                    });
                }
                Ok(ServerMsg::DestructableDelta(DestructableDelta {
                    killed,
                    born,
                }))
            }
            17 => {
                let n = c.u16()? as usize;
                if n > GROUND_ITEMS_CAP {
                    return Err(ProtoError::TooMany {
                        what: "地面物品条目",
                        n,
                        cap: GROUND_ITEMS_CAP,
                    });
                }
                let mut entries = Vec::with_capacity(n);
                for _ in 0..n {
                    let id = c.u32()?;
                    let code = c.u32()? as i32;
                    let x = c.i16()?;
                    let y = c.i16()?;
                    entries.push(GroundItemEntry { id, code, x, y });
                }
                Ok(ServerMsg::GroundItems(GroundItems { entries }))
            }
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

/// 写文本：u8 长度前缀 + UTF-8 字节（与 ClientMsg Join 同款）。按**字节**
/// 钳到 SCOREBOARD_TEXT_CAP 并在字符边界回退——半截 UTF-8 会让解码侧
/// from_utf8_lossy 出替换符（可容忍但不诚实，发送侧就不该造）
fn put_text(out: &mut Vec<u8>, s: &str) {
    let mut cut = s.len().min(SCOREBOARD_TEXT_CAP).min(u8::MAX as usize);
    while cut > 0 && !s.is_char_boundary(cut) {
        cut -= 1;
    }
    out.put(cut as u8);
    out.extend_from_slice(&s.as_bytes()[..cut]);
}

fn read_text(c: &mut Cur) -> Result<String, ProtoError> {
    let n = c.u8()? as usize;
    let bytes = c.take(n)?;
    Ok(String::from_utf8_lossy(bytes).into_owned())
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
    out.put_u32(e.mana);
    out.put_u32(e.max_mana);
    out.put(u8::from(e.ghost));
    out.put(u8::from(e.illusion));
    out.put(e.action as u8);
    out.put(e.facing);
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
        let mana = c.u32()?;
        let max_mana = c.u32()?;
        let ghost = c.u8()?;
        if ghost > 1 {
            // 残影标志只有 0/1 两个合法值，其余按坏负载拒收而不是"猜一个"
            return Err(ProtoError::BadTag(ghost));
        }
        let illusion = c.u8()?;
        if illusion > 1 {
            // 幻象位同 ghost 纪律：非法值拒收（切片④）
            return Err(ProtoError::BadTag(illusion));
        }
        let action = crate::entity::ActionCode::from_tag(c.u8()?).ok_or(ProtoError::BadTag(255))?;
        let facing = c.u8()?;
        if facing >= 16 && facing != crate::entity::FACING_KEEP {
            return Err(ProtoError::BadTag(facing));
        }
        entities.push(EntityState {
            id,
            kind,
            team,
            x,
            y,
            hp,
            max_hp,
            mana,
            max_mana,
            ghost: ghost != 0,
            illusion: illusion != 0,
            action,
            facing,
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

#[cfg(test)]
mod tests;
