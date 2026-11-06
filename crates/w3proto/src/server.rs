//! 下行（服务器 → 客户端）：`Welcome`/关键帧/增量/终局/拒绝原因码的编解码。
//!
//! 解码纪律与上行同源：计数上限（实体 4096/事件 8192/移除 4096/类型条目 4096）、
//! bool 只认 0/1（残影位与 spectator 位同纪律——非法值拒收而不是"猜一个"）。

use crate::entity::{EntityKind, EntityState, GameEvent};
use crate::frame::{Delta, Snapshot};
use crate::wire::{Cur, ProtoError, Put};
use crate::{EntityId, PlayerId};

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
    /// 施法五闸任一不过（施法中断/冷却/法力/目标已死/超距——**同码不分类**，
    /// 理由同上：分类即让客户端拿到"你现在缺蓝还是目标太远"的免费探针）
    CastRejected,
    /// 购买规则不满足；不区分不存在、无权限、距离、库存等内部原因。
    BuyRejected,
    /// 用物品规则不满足（空槽/物品无主动/目标不可用——类内不细分，
    /// 理由同上）。与购买分码：类间分码防探测，类内同码不给探针
    UseItemRejected,
    /// 座位非真人控制（AI 接管/脚本翻控）——该座不再受理玩家命令。
    /// 不属探测面：座位控制权是公开信息（原版 UI 里看得见）
    NotUserControlled,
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
            RejectCode::CastRejected => 9,
            RejectCode::BuyRejected => 10,
            RejectCode::UseItemRejected => 11,
            RejectCode::NotUserControlled => 12,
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
            9 => RejectCode::CastRejected,
            10 => RejectCode::BuyRejected,
            11 => RejectCode::UseItemRejected,
            12 => RejectCode::NotUserControlled,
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
            RejectCode::CastRejected => "cannot cast",
            RejectCode::BuyRejected => "cannot buy",
            RejectCode::UseItemRejected => "cannot use item",
            RejectCode::NotUserControlled => "seat not player-controlled",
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
    /// 某批命令被拒（不可靠送达：丢了只影响一行提示，不影响状态机）
    Rejected { code: RejectCode },
}

/// 一条技能文本（tooltip 刀下行条目）。`level` = 文本对应级（Ubertip
/// 逐级文案随级变——Aamk 2/4/6 阶梯）；`name`/`tip`/`ubertip` 缺席 =
/// 空串（客户端回退 4CC——238 前行为）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AbilityTextEntry {
    pub code: i32,
    pub level: u8,
    pub name: String,
    pub tip: String,
    pub ubertip: String,
}

/// 技能文本条目上限（面板 16 格 × 单次补发；宽余量）
pub const ABILITY_TEXTS_CAP: usize = 24;

/// 自家英雄的编成面板（HUD 技能 4 格 / 物品 6 格的数据源）。
///
/// 数值全部来自 VM 记账面（技能册 = 添加序；背包 = 槽序）——脚本世界的
/// 真值，服务器只做搬运与变更检测，不自行推导
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HeroPanel {
    /// 面板所属英雄（世界 id；复活换 id 时随换——活体扫描的天然结果）
    pub hero: EntityId,
    /// 学技余量（学技能链）：引擎已授未花的技能点——HUD 学技可用性
    /// 与 Ctrl+QWER 发令闸的真值源（hero 域 skill_points 读回）
    pub skill_points: i32,
    /// 技能册整册（添加序）：`(4CC, level 0..=255)`；未学 = 0
    pub abilities: Vec<(i32, u8)>,
    /// 背包非空槽（槽序）：`(slot 0..=5, 4CC, charges)`；charges 0 = 无充能概念
    pub items: Vec<(u8, i32, u8)>,
    /// 三围合成值 `(STR, AGI, INT)`（S4 数值面，第二百二十九刀）：
    /// 基值 + 装备层——与引擎派生链同源；未建档如实 0/0/0
    pub stats: (i32, i32, i32),
}

/// 面板技能条目上限（DotA 英雄最多 4-5 技 + 属性技；16 = 宽余量）
pub const PANEL_ABILITY_CAP: usize = 16;

/// 本玩家活体己方单位列表（酒馆选人链的归属面）。见 [`ServerMsg::PlayerUnits`]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlayerUnits {
    /// 己方活体单位（世界 id，id 序——确定性纪律；含英雄与非英雄代理）
    pub units: Vec<EntityId>,
}

/// 单玩家单位列表容量（DotA 选人期 3 只代理 + 英雄 + 信使；64 = 宽余量，
/// 超出诚实截断记余量——真实图单人单位峰值远低于此）
pub const PLAYER_UNITS_CAP: usize = 64;

/// 一家商店的上架目录（客户端商店面 v1）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShopCatalog {
    /// 店铺实体（世界 id）
    pub shop: EntityId,
    /// 上架条目（物品表序确定）：`(4CC, 价格金, cur, max)`
    pub entries: Vec<ShopEntry>,
}

/// 一条上架：价格来自 ItemData.gold_cost（目录缺价记 0——客户端如实显示）。
/// `name` 是卖品显示名（S2 酒馆货架英雄名——units 面 `UnitCatalog.names`
/// 的 `Name=`；物品面空串 = 客户端回退 4CC——物品名归 S3 数据源刀）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShopEntry {
    pub item: i32,
    pub price: u32,
    pub stock: u8,
    pub max: u8,
    pub name: String,
}

/// 目录条目上限（DotA 单店 ≤ 12 格；24 = 宽余量）
pub const SHOP_ENTRY_CAP: usize = 24;

/// 计分板快照（脚本 multiboard 的显示态；与 w3jassvm::BoardView 同构）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Scoreboard {
    pub title: String,
    /// 逻辑行/列（布局用；cells 只带非空格）
    pub rows: u8,
    pub cols: u8,
    /// 非空格：`(row, col, text)`——行优先序
    pub cells: Vec<(u8, u8, String)>,
}

/// 计分板非空格上限（12×16 表的宽余量）
pub const SCOREBOARD_CELLS_CAP: usize = 256;
/// 单格文本字节上限（UTF-8；与 jassvm CELL_TEXT_MAX=48 字符同量级）
pub const SCOREBOARD_TEXT_CAP: usize = 120;
/// 面板物品条目上限（背包六槽）
pub const PANEL_ITEM_CAP: usize = 6;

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
                Ok(ServerMsg::HeroPanel(HeroPanel {
                    hero,
                    skill_points,
                    abilities,
                    items,
                    stats,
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
                    entries.push(AbilityTextEntry {
                        code,
                        level,
                        name,
                        tip,
                        ubertip,
                    });
                }
                Ok(ServerMsg::AbilityTexts { entries })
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
