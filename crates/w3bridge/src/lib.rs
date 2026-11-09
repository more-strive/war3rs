//! w3bridge —— VM↔模拟 桥：脚本驱动的对局宿主。
//!
//! 拥有 [`Interp`] 与 [`World`] 的是本 crate（服务器/工具侧）；w3jassvm 经
//! [`SimBackend`] 回调落世界，自身不依赖 w3sim——VM 保持纯净（语料测试、
//! `w3cli jass` 工具照旧独立跑），构建图新增的边只有本 crate → 两端。
//!
//! 域分文件（字段同表、impl 分域，interp 域文件同款）：
//! - [`backend`]：[`WorldBackend`]（SimBackend 适配器，trait impl 整块）
//!   + [`backend::xp`]（击杀 XP 授予）
//! - [`game`]：[`ScriptedGame`] 组装面与泵（step 三拍/四拍）
//! - [`spell`]：施法管线（画像注入/宿主驱动/相位回灌）
//! - [`definition`]：objdata → w3sim 数值换算
//!
//! 泵序（每 tick，顺序即规范）：`advance_clock(0.05)` 先行——脚本计时器/
//! 触发器到期，CreateUnit 在 backend 在位时同步落世界；随后
//! `backend.advance_with_deaths()`——世界推进一步；第三拍**死亡回灌**
//! （3.5）：世界击杀的 victim 经 `sync_world_deaths` 翻死 VM 单位并点火
//! 死亡触发器（同 tick 闭环）。顺序保证：脚本本 tick 生成的单位下一 tick
//! 起进世界流水。
//!
//! 创建桥支持 CreateUnit/AtLoc 与可选对象目录（with_unit_data）；
//! 句柄↔世界 id 双向映射在 w3jassvm::interp::sim。
//! 观测走 VM 侧（[`ScriptedGame::vm`] 的 `sim_bridged_units`）。
//!
//! 地形读三件套（GetTerrainType/Variance、IsPointBlighted）真值 = w3e 数据：
//! [`ScriptedGame::with_terrain`] 挂图后经 backend 供值（不挂 = 零值）。
//! [`ScriptedGame::with_unit_data`] 再挂合并后的单位目录，为世界和 VM 的
//! 出生状态提供数值；未知 rawcode 保留占位行为，缺父本由目录 orphans
//! 如实记录。
//!
//! 指令入口 [`ScriptedGame::chat`]：宿主把玩家指令（"-ap" 等模式选择）注入
//! VM 的 chat 触发管线——真图"模式选择 → 周期出兵"链路的起点。

use w3jassvm::Interp;

mod authority;
mod backend;
mod definition;
mod game;
mod hero;
mod player_layout;
mod reincarn;
mod spell;

pub use player_layout::PlayerLayout;

/// 引擎逻辑步长（秒）：20Hz，与 w3sim 每 tick 一步一致
pub const TICK_SECONDS: f32 = 0.05;

/// 远程弹道速度（每 tick 位移 = 1000 世界单位/秒）。真值在 Profile TXT 段
/// （Missilespeed，元数据键 ua1z）——该段未接线（路线图余量），v1 全远程
/// 统一常量，**假设档记此处**；Profile 接线后改为逐单位真值
pub const PROJECTILE_SPEED_PER_TICK: f32 = 1000.0 * TICK_SECONDS;

/// 寻格网格（2.5 收官件）：w3map::WalkGrid 的桥侧自持形态（构建图隔离
/// ——桥不依赖 w3map，w3cli 装配时转换五字段）。格 32 单位、行 0 = 南、
/// 1 = 可走（CANT_WALK/BORDER 均清位——谓词与 w3map 同规）
pub struct PathGrid {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<u8>,
    pub left: f32,
    pub bottom: f32,
}

/// 脚本驱动的对局：VM 泵时钟、世界推 tick，CreateUnit 同步双向。
pub struct ScriptedGame<'a> {
    pub(crate) player_layout: PlayerLayout,
    pub(crate) vm: Interp<'a>,
    /// 累计世界死亡同步数（观测：deaths_synced_total——兵线真实阵亡信号）
    pub(crate) deaths_synced: u64,
    /// 世界共享句柄（ADR-0010 D）：与 [`crate::backend::WorldBackend`]
    /// 同一实例——投影读面经 [`ScriptedGame::world`] 给出；借用合同
    /// 「仅在两拍之间借用，泵内不重入」
    pub(crate) world: std::sync::Arc<std::sync::Mutex<w3sim::World>>,
    /// 物品价目（客户端商店面 v1）：4CC → gold_cost——with_item_catalog
    /// 顺带拷贝（VM 名册只供脚本读回，桥侧留价目供目录提取）
    pub(crate) item_prices: std::collections::BTreeMap<i32, u32>,
    /// 单位金价侧表（175 刀卖单位链）：4CC → ugol——engine_buy_unit
    /// 的 cost 参数源（with_unit_data 时快照，item_prices 同构）
    pub(crate) unit_prices: std::collections::BTreeMap<i32, i32>,
    /// 单位显示名（S2 酒馆货架）：4CC → `Name=`——与 unit_prices 同源
    /// 快照（VM 那份喂 GetHeroProperName，这份供商店目录提取；纯展示
    /// 面，不参与模拟）
    pub(crate) unit_names: std::collections::BTreeMap<i32, String>,
    /// 技能文本侧表（tooltip 刀）：AbilityStrings 级联表（238 刀）——
    /// ability_texts() 供给的查表源；缺席 = 供给恒空（HUD 回退 4CC）
    pub(crate) ability_strings: Option<std::sync::Arc<w3objdata::AbilityStrings>>,
    /// 技能文本已供给集（tooltip 刀增量）：全局 (code, level)——泵侧
    /// 只报未发过的条目（controller_flips 影子差分同族）
    pub(crate) texts_emitted: std::collections::BTreeSet<(i32, u8)>,
    /// 学技约束（学技能链）：4CC → (levels 上限, reqLevel 习得门槛)——
    /// `with_abilities` 顺带留档（VM 不持有 objdata，引擎闸参数由桥带入）
    pub(crate) learn_caps: std::collections::BTreeMap<i32, (u8, i32)>,
    /// 技能耗魔表（W2 法力门）：(4CC, 级) → amcs——`with_abilities` 顺带
    /// 快照（amcs 本征 int，round 精确无损）；hero_mana_costs 的查表源；
    /// 缺席 = 0（免费技不灰）
    pub(crate) mana_costs: std::collections::BTreeMap<(i32, u8), i32>,
    /// 物品显示名（S3 物品名刀）：4CC → ItemStrings Name=——
    /// with_item_catalog 顺带快照（物品面条目与 dummy→物品映射后的
    /// 取名源；纯展示面，不参与模拟）
    pub(crate) item_names: std::collections::BTreeMap<i32, String>,
    /// dummy↔物品映射（S3）：货架 dummy 单位 4CC → 真物品 4CC（图脚本
    /// Recipe_Definitions 字面量表——serve 装配时解析注入）。买 dummy
    /// 的交易身份不变，此表只供显示层取名
    pub(crate) dummy_items: std::collections::BTreeMap<i32, i32>,
    /// AOre 重生延迟表（G6 复活链 sim 腿）：技 4CC → 重生秒（级 1 档
    /// ——A29M=140/A2XL=180 真档锚）。死亡拍裁决的查表源；表空 =
    /// 无人重生（合成局/无目录，诚实降级）
    pub(crate) reincarnation_delays: std::collections::BTreeMap<i32, u32>,
    /// 重生壳透查表（G6 复活链）：壳 4CC → 重生秒——Aspb 容器内含
    /// code==AOre 技时壳码映射同延迟（册里出现壳码=内含重生语义，
    /// 出生 abilList 直挂壳码场景如升级信使 e01H 的 A2XM）
    pub(crate) reincarnation_books: std::collections::BTreeMap<i32, u32>,
}
