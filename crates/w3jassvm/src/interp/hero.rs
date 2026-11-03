//! hero 属性记账域——Str/Agi/Int/XP/等级/技能点（2.4a，第二十六刀）。
//!
//! 选型（数据驱动）：GetHeroLevel ×1832 桩（真图记分/技能逻辑查询面），
//! 2.4 全族 M5 前置（3.5 英雄循环依赖本刀）。本刀为 **纯 VM 记账面**：
//! 成长公式喂数（objdata 英雄基值/成长）、击杀 XP 管线（sim）、ReviveHero
//! 复活管线（sim）都留 3.5/④ 后续——本域只答脚本可观测的真值。
//!
//! 签名以 1.26 生效版为准（patch_common.j:1484-1506，13 native）。
//!
//! **不做英雄性门控**（关键决策）：2.7 已实证 DotA 自定义 rawcode（e00E
//! ×169 等）分类位全 false——按分类门控会把 DotA 英雄全清零。任何被本域
//! native 触碰的单位按英雄记账，首触 level=1（英雄出生等级 1，比零值桩
//! 的 0 更接近真值）。
//!
//! **假设而非实证**（记此处待定案，待探针地图定案）：
//! - 升级门槛 = 标准对战表（L2..L10 二次式 100·(L-1)L/2，L11 起线性递增
//!   +1000/+1100/…，L25 = 30000）——**地图经 gameplay constants 覆盖门槛
//!   待 objdata Misc 接线**（DotA 用自己的表；换表只动 XP_THRESHOLD）；
//! - 等级上限 25（DotA 语境；melee 默认 10 的常量我们未消费）；
//! - SetHeroXP/AddHeroXP 后等级按门槛**双向重算**（XP 降级也生效）；
//!   SetHeroLevel 直设等级不动 XP；UnitStripHeroLevel 剥至 max(1, L-n)
//!   并把 XP 归到新等级门槛，剥 ≥1 级答 true；
//! - SuspendHeroXP 只门 AddHeroXP（SetHeroXP 旁路——引擎真值未证）；
//! - AddHeroXP 负值允许，总 XP 钳 ≥0；SetHeroStr/Agi/Int 的 permanent
//!   旗标无 buff 层，两臂同效；GetHeroStr 的 includeBonuses 同值直通；
//! - UnitModifySkillPoints 结果 <0 拒改答 false，否则答 true；
//! - GetHeroProperName 无名册数据，暂答空串（目录接名字后换）。

use std::collections::HashMap;

use crate::value::{Handle, Value};
use crate::ExecError;

/// 标准对战 XP 门槛（下标 = 等级，1 基；0 位占位）。社区共识表（假设档，
/// 见模块注释——DotA 经 gameplay constants 换表，届时只改此表）
const XP_THRESHOLD: [i32; 26] = [
    0, 0, 100, 300, 600, 1000, 1500, 2100, 2800, 3600, 4500, 5500, 6600, 7800, 9100, 10500, 12000,
    13600, 15300, 17100, 19000, 21000, 23100, 25300, 27600, 30000,
];

/// 等级上限（假设档：DotA 语境 25；melee 默认 10 未消费）
const MAX_LEVEL: i32 = 25;

/// 一个英雄的记账条目（首触即建，见模块注释的默认值决策）
#[derive(Debug, Clone)]
struct HeroEntry {
    str: i32,
    agi: i32,
    int: i32,
    xp: i32,
    level: i32,
    skill_points: i32,
    xp_suspended: bool,
}

impl HeroEntry {
    fn new() -> Self {
        Self {
            str: 0,
            agi: 0,
            int: 0,
            xp: 0,
            level: 1, // 英雄出生等级 1
            skill_points: 0,
            xp_suspended: false,
        }
    }

    /// 等级按门槛双向重算，夹 [1, MAX_LEVEL]
    fn relevel(&mut self) {
        self.level = level_for_xp(self.xp);
    }
}

/// XP → 等级（门槛双向语义：≥ threshold(L+1) 升、< threshold(L) 降）
fn level_for_xp(xp: i32) -> i32 {
    let mut lv = 1;
    while lv < MAX_LEVEL && xp >= XP_THRESHOLD[(lv + 1) as usize] {
        lv += 1;
    }
    lv
}

/// hero 记账表。HashMap 只按键读写永不遍历（确定性纪律同 leaderboard 域）
pub(crate) struct HeroTable {
    entries: HashMap<u32, HeroEntry>,
}

impl HeroTable {
    pub(crate) fn new() -> Self {
        Self {
            entries: HashMap::new(),
        }
    }
}

impl Default for HeroTable {
    fn default() -> Self {
        Self::new()
    }
}

/// 单位句柄 → 条目（**读写皆首触即建**——真英雄出生即 level 1，纯读也该
/// 答 1 而非零值桩的 0；null 句柄由调用侧短路不建档）
fn entry_mut<'i>(it: &'i mut super::Interp<'_>, h: Handle) -> &'i mut HeroEntry {
    it.hero.entries.entry(h.0).or_insert_with(HeroEntry::new)
}

/// 命中 hero 属性域 native → Some；None = 不是本域的，交给下一层分发
pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    let handle = |i: usize| args.get(i).and_then(Value::as_handle);
    // 整参直取 Value::Int——as_num() 经 f32 会吞大整数低位（第三十二刀
    // 在 item 域抓到同款，全域批量修正）
    let int = |i: usize| match args.get(i) {
        Some(Value::Int(v)) => *v,
        _ => 0,
    };
    let flag = |i: usize| args.get(i).is_some_and(Value::as_bool);
    let r = |v: Value| Some(Ok(v));
    match name {
        // ———— 三属性：读（includeBonuses 无 buff 层直通）/ 写（permanent 两臂同效）————
        "GetHeroStr" | "GetHeroAgi" | "GetHeroInt" => {
            let v = match handle(0) {
                Some(h) => {
                    let e = entry_mut(it, h);
                    if name == "GetHeroStr" {
                        e.str
                    } else if name == "GetHeroAgi" {
                        e.agi
                    } else {
                        e.int
                    }
                }
                None => 0,
            };
            r(Value::Int(v))
        }
        "SetHeroStr" | "SetHeroAgi" | "SetHeroInt" => {
            if let Some(h) = handle(0) {
                let v = int(1);
                let e = entry_mut(it, h);
                match name {
                    "SetHeroStr" => e.str = v,
                    "SetHeroAgi" => e.agi = v,
                    _ => e.int = v,
                }
            }
            r(Value::Null)
        }
        // ———— XP：Add（受 Suspend 门）/ Set（旁路）/ 读 ————
        "AddHeroXP" => {
            if let Some(h) = handle(0) {
                let e = entry_mut(it, h);
                if !e.xp_suspended {
                    e.xp = (e.xp + int(1)).max(0);
                    e.relevel();
                }
            }
            r(Value::Null)
        }
        "SetHeroXP" => {
            if let Some(h) = handle(0) {
                let e = entry_mut(it, h);
                e.xp = int(1).max(0);
                e.relevel();
            }
            r(Value::Null)
        }
        "GetHeroXP" => {
            let v = handle(0).map_or(0, |h| entry_mut(it, h).xp);
            r(Value::Int(v))
        }
        "SuspendHeroXP" => {
            if let Some(h) = handle(0) {
                entry_mut(it, h).xp_suspended = flag(1);
            }
            r(Value::Null)
        }
        "IsSuspendedXP" => {
            let v = handle(0).is_some_and(|h| entry_mut(it, h).xp_suspended);
            r(Value::Bool(v))
        }
        // ———— 等级：直设（不动 XP）/ 读 / 剥级 ————
        "SetHeroLevel" => {
            if let Some(h) = handle(0) {
                entry_mut(it, h).level = int(1).clamp(1, MAX_LEVEL);
            }
            r(Value::Null)
        }
        "GetHeroLevel" => {
            let v = handle(0).map_or(0, |h| entry_mut(it, h).level);
            r(Value::Int(v))
        }
        "UnitStripHeroLevel" => {
            let stripped = match handle(0) {
                Some(h) => {
                    let n = int(1);
                    let e = entry_mut(it, h);
                    let target = (e.level - n).max(1);
                    let did = n > 0 && target < e.level;
                    if did {
                        e.level = target;
                        e.xp = XP_THRESHOLD[target as usize];
                    }
                    did
                }
                None => false,
            };
            r(Value::Bool(stripped))
        }
        // ———— 技能点：读 / 增减（结果 <0 拒改答 false）————
        "GetHeroSkillPoints" => {
            let v = handle(0).map_or(0, |h| entry_mut(it, h).skill_points);
            r(Value::Int(v))
        }
        "UnitModifySkillPoints" => {
            let ok = match handle(0) {
                Some(h) => {
                    let e = entry_mut(it, h);
                    let next = e.skill_points + int(1);
                    if next >= 0 {
                        e.skill_points = next;
                        true
                    } else {
                        false
                    }
                }
                None => false,
            };
            r(Value::Bool(ok))
        }
        // ———— 名字：无名册数据，暂答空串（假设档见模块注释）————
        "GetHeroProperName" => r(Value::Str("".into())),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
