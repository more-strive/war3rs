//! 地图 Misc 两源承载（E-0333 Q1②③／契约 H2·H3 的源侧接线；
//! HUD-EMIT-W3 纯消费写码，2026-12-14——零新取证，全部引证在档）。
//!
//! 引擎读链（在档定谳）：
//! - 配置根＝**CMiscCustom 单例**（`FUN_6f021fb0`，Data.h `[FUN_6f04efb0()
//!   +0x10]+0x4c` 槽 19，E-0337 增补②：`+4`＝**"war3map" 域**、`+8`＝
//!   **"war3campaign" 域**——`FUN_6f022420` 域填充定谳）；地图覆盖档
//!   `war3mapMisc.txt` 装入 war3map 域（E-0337-EV2 ②＋世界启动挂载链
//!   `FUN_6f68b6d0→FUN_6f02a5a0`，HEROMISC-W 时序在档）。
//! - 食物上限 `FUN_6f029ec0`（体 dump `evidence/parsers/_dump/e0256-d/
//!   0x6f029ec0.c`）：`+4/+8` 两域皆空 ⇒ 缺省表 `0x6f951e90`=[90,100]
//!   按行选择子取行（`min(选择子,非负)`——emu §2 向量 0/1/2/−1）；否则
//!   `FUN_6f022250("Misc","FoodCeiling")` 键探测未中 ⇒ 同缺省；命中 ⇒
//!   `FUN_6f022080(…,0)` 读列表**首元**钳 [1,300]（`[`food_cap::Source::
//!   List`]` 的 `first()` 语义同源）。
//! - 维护阈值表 `FUN_6f02ac00`（E-0333 Q1③）：两源合成＝源 A 含键整体
//!   取 A、否则取 B，逐下标越界补 0；两源皆缺 ⇒ 缺省表 `0x6f951e40`
//!   行（行选择子 1 ⇒ 行 1，其余 ⇒ 行 0）。emu §3 真字节向量（探针
//!   `probe_e0333_hudres_emu.py`，registry+4=源 A／+8=源 B）：**A 胜出**
//!   （双键 A=[7,8,9]、B=[1,2,3] ⇒ 表 [7,8,9,0…]）、B 八个 10000 ⇒
//!   表 [10000×8,0,0]、A 异键 ⇒ B。
//!
//! **槽序落位**：emu registry+4=源 A 且 A 先探胜出（真字节
//! `FUN_6f02ac00`）＋E-0337 `FUN_6f022420` `+4`=war3map 域 ⇒ 产品把
//! war3map 域（地图覆盖档解析）落 [`upkeep::Sources::first`]（源 A）、
//! war3campaign 域落 `second`（源 B）。
//!
//! **产品承载边界（显式登记）**：
//! - war3campaign 域＝战役覆盖档，本客户端不装载＝恒空（skirmish 语料
//!   域）——源 B 恒 `None`；单载域下引擎两源合成行为等值（双载域探序
//!   ＝emu 已证 A 先，产品按 A=war3map 落位与引擎一致）。
//! - 安装域 fallback（`UI\MiscData.txt`）`UpkeepUsage`／`FoodCeiling`
//!   两键皆无＝三 MPQ 逐字节在档（E-0333 ⑥）⇒ 缺省表路径不受影响。
//! - `world_runtime::hero::xp` 的 `FoodCeiling` 单值缺口＝有意口径维持
//!   不改（economy 归属窗两模型并存注记沿守）；本模块为 HUD 域的
//!   presence-aware 列表解析面，与其并存不合并。
//!
//! 验收＝`tests/hud_sources_wiring.rs`（emu §2/§3/§4 向量＋E-0333 ⑥
//! 语料事实）。

use super::food_cap::Source;
use super::upkeep::Sources;

/// 地图 Misc 两源（presence-aware——键在／不在与列表内容都来自解析，
/// 非显式单值）：war3map 域的 `FoodCeiling`／`UpkeepUsage`。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HudMiscSources {
    /// `[Misc] FoodCeiling` 列表（键不在 ⇒ `None` ⇒ 缺省表行路径）。
    food_ceiling: Option<Vec<i32>>,
    /// `[Misc] UpkeepUsage` 列表（键不在 ⇒ `None` ⇒ 缺省表路径）。
    upkeep_usage: Option<Vec<i32>>,
}

impl HudMiscSources {
    /// 解析地图覆盖档 `war3mapMisc.txt`（`None`＝地图无覆盖档——两域
    /// 皆空，引擎走缺省表路径）。扫描 `[Misc]` 节，键匹配大小写不敏
    /// （与 [`crate::world_runtime::hero::xp`] 既有解析惯式同形），值＝
    /// 逗号列表逐项 `i32`（非数值项跳过＝同惯式）。
    pub fn parse(map_override: Option<&str>) -> Self {
        let mut out = Self::default();
        let Some(text) = map_override else {
            return out;
        };
        let mut in_misc = false;
        for raw_line in text.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with("//") || line.starts_with(';') {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                in_misc = line[1..line.len() - 1].eq_ignore_ascii_case("Misc");
                continue;
            }
            if !in_misc {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let key = k.trim();
            let list: Vec<i32> = v
                .split(',')
                .filter_map(|p| p.trim().parse::<i32>().ok())
                .collect();
            if key.eq_ignore_ascii_case("FoodCeiling") {
                out.food_ceiling = Some(list);
            } else if key.eq_ignore_ascii_case("UpkeepUsage") {
                out.upkeep_usage = Some(list);
            }
        }
        out
    }

    /// 食物上限源（[`food_cap::Source`]）：键在 ⇒ `List`（引擎读列表
    /// 首元——空列表 ⇒ `first()`=0 ⇒ 钳 1，emu §2 向量同形）；键不在 ⇒
    /// `Absent`（缺省表行）。
    pub fn food_source(&self) -> Source<'_> {
        match &self.food_ceiling {
            Some(list) => Source::List(list),
            None => Source::Absent,
        }
    }

    /// 维护阈值表两源（[`upkeep::Sources`]）：源 A＝war3map 域（键在 ⇒
    /// `Some(列表)`）；源 B＝war3campaign 域恒空（产品承载边界见模块
    /// 头注）。两域皆缺 ⇒ `Sources::EMPTY`（缺省表）。
    pub fn upkeep_sources(&self) -> Sources<'_> {
        Sources {
            first: self.upkeep_usage.as_deref(),
            second: None,
        }
    }

    /// 两键在场面（结构化行域：`food_ceiling=on|off upkeep_usage=on|off`）。
    pub fn line(&self) -> String {
        let on = |v: &Option<Vec<i32>>| if v.is_some() { "on" } else { "off" };
        format!(
            "food_ceiling={} upkeep_usage={}",
            on(&self.food_ceiling),
            on(&self.upkeep_usage)
        )
    }
}
