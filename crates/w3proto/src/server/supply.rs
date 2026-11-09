//! 下行供给结构体族（第二百八十六刀自 server.rs 按职责迁出）：
//! 面板/商店/归属/计分板/文本/资源——都是「按玩家定向、变更才发」的
//! 慢变供给载荷（不占关键帧/增量流）。编解码与 tag 表留在 server.rs
//! 单点；本文件只住数据形状，server.rs 经 pub use 保持既有路径稳定。

use crate::EntityId;

/// 一条技能文本（tooltip 刀下行条目）。`level` = 文本对应级（Ubertip
/// 逐级文案随级变——Aamk 2/4/6 阶梯）；`name`/`tip`/`ubertip` 缺席 =
/// 空串（客户端回退 4CC——238 前行为）。`hotkey` = 施法热键单字符
/// （S6 依赖#3 下行半边；数据源 = 图内 AbilityStrings `Hotkey=`，
/// 缺席空串——W2 命令卡与 tooltip 首行的消费位）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AbilityTextEntry {
    pub code: i32,
    pub level: u8,
    pub name: String,
    pub tip: String,
    pub ubertip: String,
    pub hotkey: String,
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
    /// 技能耗魔（W2 法力门，第二百九十六刀）：槽序对齐 abilities（amcs
    /// round，本征 int）；表/册缺席如实 0（免费技不灰）。**尾追字段**：
    /// 老解码多读一字节即 Truncated——仓库内两端同版本发布可接受
    /// （Welcome map_hash/spectator 先例）
    pub mana_costs: Vec<i32>,
    /// 战斗属性四件（333 余量·数据半边，2026-11-09）：伤害骰面区间
    /// `(下限, 上限)`——世界定义活值（装备折定义单点真值，与战斗数学
    /// 同源）；未建档 0/0
    pub damage: (u32, u32),
    /// 护甲 ×10 量化（一位小数显示档）；未建档 0
    pub armor_deci: i32,
    /// 移速（原版 ms 口径 round；不含减速/加速乘法通道——显示归消费侧）
    pub move_speed: u32,
    /// 等级（VM hero 域；面板口径恒 ≥1）
    pub level: u8,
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

/// 玩家资源四元（W5 资源下行数据链）：金/木/用粮/粮仓。VM 记账面单源
/// （引擎购买/脚本赏金/SetPlayerState 合成）——服务器只做搬运与变更
/// 检测；HUD 资源栏消费面归后续窗接
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PlayerResources {
    pub gold: i32,
    pub lumber: i32,
    pub food_used: i32,
    pub food_cap: i32,
}

/// 自家英雄技能冷却（W5 冷却下行数据件三）：面板逐技能的剩余/总时长。
/// **快变战场状态**——与面板/资源（慢变供给）不同，战斗期每 tick 递减
/// 近乎恒变，走「变更才发」的对拍语义但天然 ~20Hz 小消息；无冷却期
/// 空表抑制。物品冷却引擎侧无状态（UseItem 无 CD 记账），3.4 落账后随行扩
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Cooldowns {
    /// 面板所属英雄（世界 id；活体扫描的天然结果——复活换 id 随换）
    pub hero: EntityId,
    /// 在冷却中的技能：`(4CC, 剩余 tick, 总 tick)`。总 tick 缺席
    /// （无注册 profile）如实 0——客户端只显数字不显比例条
    pub entries: Vec<(i32, u32, u32)>,
    /// 物品格冷却（G5 物品 CD，下行数据件四）：`(槽位 0..=5, 剩余 tick,
    /// 总 tick)`——服务端 join（VM 背包槽序 × 物品首技能 × ability_cds
    /// × 画像总时长），客户端按槽位直扫物品格。CD 源=物品首技能画像
    /// （**假设档**：引擎物品 CD 挂物品技能、UseItem 即启动——DotA 特例
    /// 项脚本化 CD 覆盖〔跳刀族〕真机/REA 定案归后续）
    pub items: Vec<(u8, u32, u32)>,
}

/// 冷却条目上限（面板 16 格；PANEL_ABILITY_CAP 同源宽余量）
pub const COOLDOWN_CAP: usize = 16;

/// 物品格冷却条目上限（6 格宽余量；G5 物品 CD）
pub const ITEM_CD_CAP: usize = 8;

/// 一条破坏物静态条目（破坏物下行数据件，轨道⑪ G3 下行腿）：静态地图
/// 件是公开地形面（GAMEPLAY §三语义档：不进迷雾台账）——册无玩家归属，
/// 广播语义。`kind` = 4CC 位型（abilities code 同款 i32 位型，BE 序即
/// ASCII 序）；`variation`/`z` 是渲染选型与贴地定位（doo 原值量化）；
/// `hp`/`alive` 为下发时刻的实例生命与存活位——存活期 hp 恒满（G2 无
/// 伤害半杀链），死树重连整表按当前位如实重建
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DestructibleEntry {
    /// 世界 id（doo 种子序，sim 表索引——确定性纪律）
    pub id: u32,
    /// 类型 4CC（DestructableData 行键，如 ATtr/NTtw 树族）
    pub kind: i32,
    /// 模型变体（doo variation；渲染选型）
    pub variation: i32,
    /// 世界坐标量化（1 单位 = 1 LSB，quant 同款）
    pub x: i16,
    pub y: i16,
    pub z: i16,
    pub hp: i32,
    pub alive: bool,
}

/// 破坏物静态册（破坏物下行第一件）：静态地图件**一次下行**——连接
/// 建立/重连整表重发（当前存活位），其后逐 tick 零字节；客户端整表
/// 覆盖。局中出生不走本件（`DestructableDelta.born` 增量——建树下行
/// 腿），重连整表按当前位自然含出生树；空世界零破坏物不发空册（客户端
/// 缺省空表同语义）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Destructables {
    pub entries: Vec<DestructibleEntry>,
}

/// 静态册条目上限（DotA 真图 5198 条；8192 = 宽余量，超出诚实截断记余量）
pub const DESTRUCTABLES_CAP: usize = 8192;

/// 破坏物变更增量（破坏物下行第二件）：本拍新死亡的 id 集（id 序）+
/// 新出生条目全量（建树下行腿——317 出生链的下行消费面；树死/出生都
/// 是罕见事件，变更才发）。两者皆不参与重连恢复（重连整表按当前位自然
/// 重建，含出生树，无缺口）。上限 4096（实体移除同款；超出诚实截断，
/// 未发死者留在台账外、下拍差分自愈）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DestructableDelta {
    pub killed: Vec<u32>,
    pub born: Vec<DestructibleEntry>,
}

/// 死亡增量条目上限（实体移除计数上限同款）
pub const DESTRUCT_KILL_CAP: usize = 4096;

/// 一条地面物品条目（轨道⑪ G4 地面物品下行数据件）：VM item 域是地面
/// 物品权威（CreateItem/SetItemPosition 脚本面在 VM——sim 无物品概念
/// 纪律不动），本表是**视图提取**（alive ∧ 无主）。`id` = VM 句柄号
/// （建档序单调分配，会话内稳定不复用——拾取令 [`crate::Order::PickupItem`]
/// 同一 id 空间）；`code` = 4CC 位型（abilities code 同款）；坐标量化
/// 同 quant。全可见假设档（GAMEPLAY §三：物品隐身/逐玩家可见性真机
/// 定案归后续）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroundItemEntry {
    /// VM 句柄号（客户端拾取令的物品主键）
    pub id: u32,
    /// 物品 4CC（图标/名字选型，渲染腿消费）
    pub code: i32,
    /// 世界坐标量化（1 单位 = 1 LSB）
    pub x: i16,
    pub y: i16,
}

/// 地面物品册（G4 地面物品下行第一件）：**整表覆盖、变更才发**——地面
/// 物品是动态表（掉落/拾取/移除），每次变更发当前全表（量小：条目
/// 11B × 峰值几十）；客户端整表覆盖（拾取后地面表清空也要发——空表
/// 参与对拍，cooldowns 同律）。空表也随连接下发（重连清 stale 依赖）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GroundItems {
    pub entries: Vec<GroundItemEntry>,
}

/// 地面物品条目上限（DotA 地面物品峰值几十；256 = 宽余量，超出诚实
/// 截断记余量）
pub const GROUND_ITEMS_CAP: usize = 256;
