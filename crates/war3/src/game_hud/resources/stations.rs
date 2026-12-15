//! 资源条四读数站（E-0333 ④／落码契约 H4；HUD-W 纯消费写码，2026-12-05）。
//!
//! 四站 `FUN_6f3b0e00`（黄金）／`6f3b1560`（木材）／`6f3b3960`（食物）／
//! `6f3b4960`（维护），文本帧 `+0x124/+0x128/+0x12c/+0x130`：
//! - 门＝本机容器 OBSERVER 格（`0x6f3b0e26 [edi+0xf0]`，`FUN_6f350ac0`）：
//!   =0 读本机容器，≠0 读观察槽容器（`[条+0x150]`）；
//! - 黄金／木材 `"%u"`（格读取壳读数）；食物 `"%u/%u"`（占用/上限），上限 0
//!   ⇒ `"%u"` 仅占用；食物占用 > 上限 ⇒ 色 `0xffff0000`，否则 `0xffffffff`；
//! - 维护＝档位＋文案（观察者门≠0 ⇒ 观察者路）；
//! - 站尾：悬停旗 `+0x158`≠0 ∧ `+0x15c`==本站盖 ⇒ 重建 tooltip（构建体
//!   `FUN_6f3ac2c0`——本模块只落触发条件 [`tooltip_rebuild`]，构建面＝
//!   [`super::tooltip`]〔增补 C1，HUD-W2 消费〕，不造 tooltip 帧）。
//!
//! **屏上发射**：本模块只产文本与色值（写方模型的值域面），不造帧——
//! 现有帧域无文本帧承载（E-0209 沿留；登记于消费注记）。
//!
//! **有意口径**：上限 0 时色取白（hudres-emu §7 例 2——`%u` 支不比较；分支内
//! 结构未字节钉，以例为准）。食物站的盖比对槽未字节钉（[`Station::cover_off`]
//! 对食物站返 `None`，不猜）。
//!
//! 验收＝`tests/battle_hud_e0333.rs`（hudres-emu §7；hudres-static §3d）。

use super::food_cap;
use super::read_chain::{
    self, PS_FOOD_CAP, PS_FOOD_CAP_CEILING, PS_FOOD_USED, PS_GOLD, PS_LUMBER, PS_OBSERVER,
};
use super::upkeep::{self, TextKey};

/// 四站体（黄金／木材／食物／维护）。
pub const STATION_VA: [u32; 4] = [0x6f3b_0e00, 0x6f3b_1560, 0x6f3b_3960, 0x6f3b_4960];
/// 四文本帧槽（黄金／木材／维护／食物）。
pub const TEXT_FRAME_OFF: [usize; 4] = [0x124, 0x128, 0x12c, 0x130];
/// 四盖槽。
pub const COVER_OFF: [u32; 4] = [0x134, 0x138, 0x13c, 0x140];
/// 本机观察者门 `FUN_6f350ac0`。
pub const OBSERVER_GATE_VA: u32 = 0x6f35_0ac0;
/// 门所读格＝本机容器 OBSERVER 格。
pub const OBSERVER_CELL_OFF: u32 = 0xf0;
/// 食物文案格式串（两值）。
pub const FMT_PAIR: &str = "%u/%u";
/// 单值格式串。
pub const FMT_UNIT: &str = "%u";
/// 食物常态色（白）。
pub const COLOR_NORMAL: u32 = 0xffff_ffff;
/// 食物超上限色（红）。
pub const COLOR_OVER: u32 = 0xffff_0000;
/// 资源条悬停旗槽。
pub const HOVER_FLAG_OFF: usize = 0x158;
/// 资源条悬停盖槽。
pub const HOVER_COVER_OFF: usize = 0x15c;
/// tooltip 构建体（增补 C1 取证；构建面＝`super::tooltip`，本模块只持锚值）。
pub const TOOLTIP_BUILDER_VA: u32 = 0x6f3a_c2c0;

/// 读数站。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Station {
    /// 黄金站。
    Gold,
    /// 木材站。
    Lumber,
    /// 食物站。
    Food,
    /// 维护站。
    Upkeep,
}

impl Station {
    /// 全集。
    pub const ALL: [Station; 4] = [
        Station::Gold,
        Station::Lumber,
        Station::Food,
        Station::Upkeep,
    ];

    /// 本站文本帧槽（按四文本帧槽序：黄金／木材／维护／食物）。
    pub const fn text_frame_off(self) -> usize {
        match self {
            Station::Gold => TEXT_FRAME_OFF[0],
            Station::Lumber => TEXT_FRAME_OFF[1],
            Station::Upkeep => TEXT_FRAME_OFF[2],
            Station::Food => TEXT_FRAME_OFF[3],
        }
    }

    /// 本站比对盖槽（站尾 `cmp eax,[esi+盖槽]`）：黄金 `0x6f3b0e9d`／木材
    /// `0x6f3b15fd`／维护 `0x6f3b49a4` 三站字节钉；食物站的比对槽未钉
    /// ⇒ `None`（不猜）。
    pub const fn cover_off(self) -> Option<u32> {
        match self {
            Station::Gold => Some(COVER_OFF[0]),
            Station::Lumber => Some(COVER_OFF[1]),
            Station::Upkeep => Some(COVER_OFF[2]),
            Station::Food => None,
        }
    }
}

/// 读数站环境（阈值表缓存／行选择子／两源／食物上限缓存／文案查表／观察者名）。
pub struct Env<'a> {
    /// 维护阈值表缓存。
    pub table: &'a mut upkeep::TableCache,
    /// 缺省表行选择子（显式输入）。
    pub row_selector: i32,
    /// 阈值表两源。
    pub sources: upkeep::Sources<'a>,
    /// 食物上限缓存。
    pub food: &'a mut food_cap::Cache,
    /// 地图 Misc `FoodCeiling` 源。
    pub food_source: food_cap::Source<'a>,
    /// 键位→文本查表（键名映射由调用方接入）。
    pub texts: &'a dyn Fn(TextKey) -> Option<String>,
    /// 观察者路的观察槽玩家名。
    pub observer_name: &'a str,
    /// 观察者路文本缓冲容量。
    pub name_size: usize,
}

/// `"%u"`：按 u32 十进制。
pub fn format_u32(value: i32) -> String {
    format!("{}", value as u32)
}

/// 食物文案：上限 0 ⇒ `"%u"`（仅占用）；否则 `"%u/%u"`（占用/上限）。
pub fn format_food(used: i32, cap: i32) -> String {
    if cap == 0 {
        format_u32(used)
    } else {
        format!("{}/{}", used as u32, cap as u32)
    }
}

/// 食物文本色：上限 0 ⇒ 白（`%u` 支不比较）；否则占用 > 上限 ⇒ 红，否则白。
pub fn food_color(used: i32, cap: i32) -> u32 {
    if cap != 0 && used > cap {
        COLOR_OVER
    } else {
        COLOR_NORMAL
    }
}

/// 本机观察者门：OBSERVER 格≠0（格缺席 ⇒ `None`，结构化缺席）。
pub fn observer_gate(cells: &dyn Fn(i32) -> Option<i32>) -> Option<bool> {
    Some(cells(PS_OBSERVER)? != 0)
}

/// 门选容器：门≠0 ⇒ 观察槽容器（缺席 ⇒ `None`），否则本机容器。
fn container<'c>(
    cells: &'c dyn Fn(i32) -> Option<i32>,
    observed: Option<&'c dyn Fn(i32) -> Option<i32>>,
    gate: bool,
) -> Option<&'c dyn Fn(i32) -> Option<i32>> {
    if gate {
        observed
    } else {
        Some(cells)
    }
}

/// 单站读数文本（四站同门；缺格＝结构化缺席）。
pub fn read_station(
    station: Station,
    cells: &dyn Fn(i32) -> Option<i32>,
    observed: Option<&dyn Fn(i32) -> Option<i32>>,
    env: &mut Env,
) -> Option<String> {
    let gate = observer_gate(cells)?;
    let c = container(cells, observed, gate)?;
    Some(match station {
        Station::Gold => format_u32(read_chain::read_gold(c(PS_GOLD)?)),
        Station::Lumber => format_u32(read_chain::read_lumber(c(PS_LUMBER)?)),
        Station::Food => food_readout(c, env)?.0,
        Station::Upkeep => upkeep::render_plan(
            upkeep::text_plan(tier_of(cells, observed, env)?, gate, |key| {
                (env.texts)(key).is_some()
            }),
            env.texts,
            env.observer_name,
            env.name_size,
        ),
    })
}

/// E-0333 H4 食物站的文本及颜色共用一次占用和上限读取。
fn food_readout(c: &dyn Fn(i32) -> Option<i32>, env: &mut Env) -> Option<(String, u32)> {
    let used = read_chain::read_food_used(c(PS_FOOD_USED)?);
    let global = env.food.get(env.row_selector, env.food_source);
    let cap = food_cap::food_cap(c(PS_FOOD_CAP)?, c(PS_FOOD_CAP_CEILING)?, global);
    Some((format_food(used, cap), food_color(used, cap)))
}

/// 按文本帧槽序排列。缺少某站输入不抹去其他站已经取得的读数。
#[derive(Debug, Default, PartialEq, Eq)]
pub struct FrameReadout {
    pub texts: [Option<String>; 4],
    pub food_color: Option<u32>,
}

/// E-0333 H4：四个独立写方，共享本机 OBSERVER 门。只在维护站需要文案表。
pub fn read_frames(
    cells: &dyn Fn(i32) -> Option<i32>,
    observed: Option<&dyn Fn(i32) -> Option<i32>>,
    env: &mut Env,
) -> FrameReadout {
    let Some(gate) = observer_gate(cells) else {
        return FrameReadout::default();
    };
    let Some(c) = container(cells, observed, gate) else {
        return FrameReadout::default();
    };
    let (food, food_color) = food_readout(c, env).unzip();
    FrameReadout {
        texts: [
            read_station(Station::Gold, cells, observed, env),
            read_station(Station::Lumber, cells, observed, env),
            read_station(Station::Upkeep, cells, observed, env),
            food,
        ],
        food_color,
    }
}

fn tier_of(
    cells: &dyn Fn(i32) -> Option<i32>,
    observed: Option<&dyn Fn(i32) -> Option<i32>>,
    env: &mut Env,
) -> Option<i32> {
    upkeep::station_tier(cells, observed, env.table, env.row_selector, env.sources)
}

/// 四站读数（黄金／木材／食物／维护）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Readout {
    /// 黄金文本。
    pub gold: String,
    /// 木材文本。
    pub lumber: String,
    /// 食物文本。
    pub food: String,
    /// 食物文本色。
    pub food_color: u32,
    /// 维护档位。
    pub upkeep_tier: i32,
    /// 维护文案。
    pub upkeep: String,
}

/// 四站读数：任一站缺格 ⇒ 整体结构化缺席。
pub fn readout(
    cells: &dyn Fn(i32) -> Option<i32>,
    observed: Option<&dyn Fn(i32) -> Option<i32>>,
    env: &mut Env,
) -> Option<Readout> {
    let gate = observer_gate(cells)?;
    let c = container(cells, observed, gate)?;
    let gold = format_u32(read_chain::read_gold(c(PS_GOLD)?));
    let lumber = format_u32(read_chain::read_lumber(c(PS_LUMBER)?));
    let (food, food_color) = food_readout(c, env)?;
    let tier = upkeep::station_tier(cells, observed, env.table, env.row_selector, env.sources)?;
    let plan = upkeep::text_plan(tier, gate, |key| (env.texts)(key).is_some());
    Some(Readout {
        gold,
        lumber,
        food,
        food_color,
        upkeep_tier: tier,
        upkeep: upkeep::render_plan(plan, env.texts, env.observer_name, env.name_size),
    })
}

/// 站尾 tooltip 重建触发条件（构建面＝`super::tooltip::build` 的衔接输入）：
/// 悬停旗≠0 ∧ 悬停盖==本站盖。
pub fn tooltip_rebuild(hover_flag: i32, hover_cover: u32, station_cover: u32) -> bool {
    hover_flag != 0 && hover_cover == station_cover
}
