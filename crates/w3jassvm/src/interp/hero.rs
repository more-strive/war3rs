//! hero 属性记账域——Str/Agi/Int/XP/等级/技能点（2.4a，第二十六刀；
//! 3.5 提交 2 起接击杀 XP 管线的授予端 + 门槛表换装）。
//!
//! 选型（数据驱动）：GetHeroLevel ×1832 桩（真图记分/技能逻辑查询面），
//! 2.4 全族 M5 前置（3.5 英雄循环依赖本刀）。本域答脚本可观测的真值：
//! 成长公式喂数（objdata 英雄基值/成长）、ReviveHero 复活管线（sim）
//! 留 3.5 提交 3。
//!
//! 签名以 1.26 生效版为准（patch_common.j:1484-1506，13 native）。
//!
//! **不做英雄性门控**（关键决策）：2.7 已实证 DotA 自定义 rawcode（e00E
//! ×169 等）分类位全 false——按分类门控会把 DotA 英雄全清零。任何被本域
//! native 触碰的单位按英雄记账，首触 level=1（英雄出生等级 1，比零值桩
//! 的 0 更接近真值）。
//!
//! **假设而非实证**（记此处待定案，待探针地图定案）：
//! - 升级门槛默认 = 标准对战表（L2..L10 二次式 100·(L-1)L/2，L11 起线性
//!   递增 +1000/+1100/…，L25 = 30000）——地图经 gameplay constants 覆盖
//!   （war3mapMisc.txt 的 NeedHeroXP，宿主 [`Interp::set_hero_xp_thresholds`]
//!   注入；DotA 6.83d 实证 24 值 200..32400）；
//! - 等级上限 25（DotA 语境；melee 默认 10 的常量我们未消费——misc 的
//!   MaxHeroLevel=25 同值，≠25 的表不支持）；
//! - SetHeroXP/AddHeroXP 后等级按门槛**双向重算**（XP 降级也生效）；
//!   SetHeroLevel 直设等级不动 XP；UnitStripHeroLevel 剥至 max(1, L-n)
//!   并把 XP 归到新等级门槛，剥 ≥1 级答 true；
//! - SuspendHeroXP 只门 AddHeroXP 与引擎授予（SetHeroXP 旁路——引擎
//!   真值未证）；
//! - AddHeroXP 负值允许，总 XP 钳 ≥0；SetHeroStr/Agi/Int 的 permanent
//!   旗标无 buff 层，两臂同效；GetHeroStr 的 includeBonuses 同值直通；
//! - UnitModifySkillPoints 结果 <0 拒改答 false，否则答 true；
//! - 技能点引擎内建赠点：出生 1 点 + 每升 1 级 +1（原版同口径——DotA
//!   脚本不自发，6.83d 全文零 `GetHeroSkillPoints` 读回，170 刀「生产图
//!   英雄无点可花」余量的兑现）；降级/剥级不回收（与三围「降级不缩」
//!   同假设档）；
//! - GetHeroProperName 取对象目录的 `Propernames` 名册（183 刀接线；
//!   按该类型创建序轮取——序号规则是假设档，见 native 臂注释）；
//! - 升级（含引擎授予与脚本 AddHeroXP）逐级点火英雄升级事件
//!   （EVENT_UNIT_HERO_LEVEL 78 / EVENT_PLAYER_HERO_LEVEL 41 双通道，
//!   patch_common.j:589/531 实证；连升 N 级发 N 次——引擎粒度未证）。

use std::collections::HashMap;
use std::rc::Rc;

use crate::value::{Handle, Value};
use crate::ExecError;

/// 标准对战 XP 门槛默认表（下标 = 等级，1 基；0 位占位）。社区共识表
/// （假设档，见模块注释——地图经 gameplay constants 换表，
/// [`Interp::set_hero_xp_thresholds`] 只覆盖 [2]..=[25] 位）
pub(crate) const DEFAULT_XP_THRESHOLD: [i32; 26] = [
    0, 0, 100, 300, 600, 1000, 1500, 2100, 2800, 3600, 4500, 5500, 6600, 7800, 9100, 10500, 12000,
    13600, 15300, 17100, 19000, 21000, 23100, 25300, 27600, 30000,
];

/// 等级上限（假设档：DotA 语境 25；melee 默认 10 未消费）
const MAX_LEVEL: i32 = 25;

/// 一个英雄的记账条目（首触即建，见模块注释的默认值决策）。成长走
/// 小数累加器：SLK 成长是 unreal（1.8/3.2…），每级 acc += growth 后取整
/// 入账、余数留 acc——1.8/级 → +1,+2,+2,+2,+2（floor 累计，假设档：
/// 引擎内部小数累计口径未逆向）
#[derive(Debug, Clone)]
struct HeroEntry {
    str: i32,
    agi: i32,
    int: i32,
    /// 装备三围层（第二百零二刀）：在身物品 `AIab` 族和——基值之外的
    /// 独立层（升级只写基值、卸装整表重算本层，互不污染）。GetHeroStr
    /// 的 includeBonuses 分臂与 stats() 合成读数都从这里过
    str_b: i32,
    agi_b: i32,
    int_b: i32,
    /// 技能三围层（属性加点刀）：在册 Aamk 族技能阶梯和（`+` 按钮消费
    /// 面）——与装备层同构的独立层（学/忘/升降级整表重算本层，基值与
    /// 装备层互不污染）。分臂并入 includeBonuses=true 臂
    str_s: i32,
    agi_s: i32,
    int_s: i32,
    str_growth: f32,
    agi_growth: f32,
    int_growth: f32,
    str_acc: f32,
    agi_acc: f32,
    int_acc: f32,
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
            str_b: 0,
            agi_b: 0,
            int_b: 0,
            str_s: 0,
            agi_s: 0,
            int_s: 0,
            str_growth: 0.0,
            agi_growth: 0.0,
            int_growth: 0.0,
            str_acc: 0.0,
            agi_acc: 0.0,
            int_acc: 0.0,
            xp: 0,
            level: 1, // 英雄出生等级 1
            // 出生即 1 点（原版：英雄落地即可学第一级技能）。惰性建档的
            // 非英雄同得 1 点——与 2.4a「不做英雄性门控」同口径，册空
            // 花不出、面板只读真英雄
            skill_points: 1,
            xp_suspended: false,
        }
    }

    /// 一级成长入账（三围各走各的累加器）
    fn grow_one_level(&mut self) {
        self.str_acc += self.str_growth;
        let w = self.str_acc as i32;
        self.str_acc -= w as f32;
        self.str += w;
        self.agi_acc += self.agi_growth;
        let w = self.agi_acc as i32;
        self.agi_acc -= w as f32;
        self.agi += w;
        self.int_acc += self.int_growth;
        let w = self.int_acc as i32;
        self.int_acc -= w as f32;
        self.int += w;
    }

    /// 等级按门槛双向重算，夹 [1, MAX_LEVEL]
    fn relevel(&mut self, th: &[i32; 26]) {
        self.level = level_for_xp(th, self.xp);
    }
}

/// XP → 等级（门槛双向语义：≥ threshold(L+1) 升、< threshold(L) 降）
fn level_for_xp(th: &[i32; 26], xp: i32) -> i32 {
    let mut lv = 1;
    while lv < MAX_LEVEL && xp >= th[(lv + 1) as usize] {
        lv += 1;
    }
    lv
}

/// hero 记账表。HashMap 只按键读写永不遍历（确定性纪律同 leaderboard 域）。
/// 门槛表随表走（换表单点 = 宿主注入，见模块注释）
pub(crate) struct HeroTable {
    entries: HashMap<u32, HeroEntry>,
    thresholds: [i32; 26],
    /// Aamk 族技能阶梯（属性加点刀）：4CC → **逐级累计三围**
    /// `(agi, int, str)`（`HeroAttributeBonus` 字段序；下标 = 级-1，
    /// 空洞已在注入侧内插抹平）。VM 不持有 objdata——桥从 AbilityCatalog
    /// 的 `hero_stats` 侧表搬运（item_prices 同构）；空表 = 无 Aamk 消费
    ability_stats: HashMap<i32, Vec<(i32, i32, i32)>>,
}

impl HeroTable {
    pub(crate) fn new() -> Self {
        Self {
            entries: HashMap::new(),
            thresholds: DEFAULT_XP_THRESHOLD,
            ability_stats: HashMap::new(),
        }
    }

    /// 阶梯表注入（宿主面，[`Interp::set_ability_stats`]）：应在 config/main
    /// 前调——首学/升级的 sync 即查表。初始化参数族，不进 tick 哈希
    pub(crate) fn set_ability_stats(&mut self, entries: Vec<super::AbilityLadderEntry>) {
        self.ability_stats = entries.into_iter().collect();
    }

    /// 门槛表换装（宿主面，见 [`Interp::set_hero_xp_thresholds`]）：
    /// need = 升到 2..=25 级所需累计 XP（NeedHeroXP 口径 24 值）——
    /// 不足 24 值余位保留默认，超出忽略
    pub(crate) fn set_thresholds(&mut self, need: &[i32]) {
        for (i, v) in need.iter().enumerate().take(24) {
            self.thresholds[i + 2] = *v;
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

/// 当前三围只读面（升级成长跟随，97 刀）：**不建档**——未播种/非英雄
/// 答 None（on_hero_stats 据此空转，不误触首触即建把非英雄卷进英雄册）。
/// 返回**合成值**（基值 + 装备层〔二百零二刀〕+ 技能层〔属性加点刀〕）
/// ——世界派生链按合成三围重算，与原版「装备/技能三围参与全部派生」
/// 口径一致
pub(crate) fn stats(it: &super::Interp<'_>, h: Handle) -> Option<(i32, i32, i32)> {
    it.hero.entries.get(&h.0).map(|e| {
        (
            e.str + e.str_b + e.str_s,
            e.agi + e.agi_b + e.agi_s,
            e.int + e.int_b + e.int_s,
        )
    })
}

/// 纯基值读回（`GetHeroStr(false)` 臂同语义——api.rs 宿主面消费，
/// e2e「分臂不动」断言的对照值）。不建档（同 [`stats`]）
pub(crate) fn base_stats(it: &super::Interp<'_>, h: Handle) -> Option<(i32, i32, i32)> {
    it.hero.entries.get(&h.0).map(|e| (e.str, e.agi, e.int))
}

/// 装备三围层整表重算（第二百零二刀，[`super::item::sync_item_abilities`]
/// 调）：**首触即建**（与 [`entry_mut`] 同款——「拾取早于英雄首触建档」
/// 不得丢装备层；非英雄误入英雄册的派生面由桥侧 `is_hero` 门控消化，
/// 记账面无害）；**差量变化才点火** on_hero_stats（97 刀派生链
/// HP/MP/护甲/回复/攻速/移速全出口重算），移速/攻速类物品不触发
/// 无谓的世界换装
pub(crate) fn set_equip_stats(it: &mut super::Interp<'_>, h: Handle, attr: (i32, i32, i32)) {
    let changed = {
        let e = entry_mut(it, h);
        let old = (e.str_b, e.agi_b, e.int_b);
        if old == attr {
            false
        } else {
            (e.str_b, e.agi_b, e.int_b) = attr;
            true
        }
    };
    if changed {
        super::sim::on_hero_stats(it, h);
    }
}

/// 技能三围层整表重算的**驱动**（属性加点刀）：扫在册技能，Aamk 族按
/// 当前等级取阶梯累加（多码求和——原版 Aamk 加法规），差量落
/// [`set_skill_stats`]。挂五突变出口（UnitAddAbility / UnitRemoveAbility
/// / SetUnitAbilityLevel / Inc|DecUnitAbilityLevel〔abilities.rs〕+
/// SelectHeroSkill 首学〔本文件〕）。单位不在册/无阶梯表 = 如实零层
pub(crate) fn sync_skill_stats(it: &mut super::Interp<'_>, h: Handle) {
    let Some(unit) = it.units.get(h) else { return };
    let mut str_sum = 0i32;
    let mut agi_sum = 0i32;
    let mut int_sum = 0i32;
    for a in &unit.abilities {
        let Some(ladder) = it.hero.ability_stats.get(&a.code) else {
            continue;
        };
        // 索引 = 级-1；越界钳到末级（注入侧已按 levels 定长，钳位是
        // 冗余防御——Dec 下限 1 / Set 门 ≥1 保证下界）
        let idx = (a.level.max(1) as usize - 1).min(ladder.len().saturating_sub(1));
        if let Some(&(agi, intel, strength)) = ladder.get(idx) {
            agi_sum += agi;
            int_sum += intel;
            str_sum += strength;
        }
    }
    set_skill_stats(it, h, (str_sum, agi_sum, int_sum));
}

/// 技能三围层写入（装备层同构，[`sync_skill_stats`] 独占调用）：
/// **首触即建** + **差量变化才点火** on_hero_stats（97 刀派生链——
/// 学/忘 Aamk 同样全出口重算）
pub(crate) fn set_skill_stats(it: &mut super::Interp<'_>, h: Handle, attr: (i32, i32, i32)) {
    let changed = {
        let e = entry_mut(it, h);
        let old = (e.str_s, e.agi_s, e.int_s);
        if old == attr {
            false
        } else {
            (e.str_s, e.agi_s, e.int_s) = attr;
            true
        }
    };
    if changed {
        super::sim::on_hero_stats(it, h);
    }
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
    let num = |i: usize| args.get(i).map_or(0.0, Value::as_num);
    let r = |v: Value| Some(Ok(v));
    match name {
        // ———— 三属性：读（includeBonuses 分臂——装备层〔二百零二刀〕+
        // 技能层〔属性加点刀〕入 true 臂、buff 层仍无；原版
        // includeBonuses=false 是「绿字面板值」纯基值）/ 写（permanent
        // 两臂同效，写基值层——装备/技能两层独立不受脚本直写影响）————
        "GetHeroStr" | "GetHeroAgi" | "GetHeroInt" => {
            let with_bonuses = flag(1);
            let v = match handle(0) {
                Some(h) => {
                    let e = entry_mut(it, h);
                    match name {
                        "GetHeroStr" => (e.str, e.str_b + e.str_s),
                        "GetHeroAgi" => (e.agi, e.agi_b + e.agi_s),
                        _ => (e.int, e.int_b + e.int_s),
                    }
                }
                None => (0, 0),
            };
            r(Value::Int(if with_bonuses { v.0 + v.1 } else { v.0 }))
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
                // 成长跟随（97 刀）：直写三围同样重算派生位（DotA 属性书
                // 走物品面暂无消费方，脚本直写即时的世界同步由此闭环）
                super::sim::on_hero_stats(it, h);
            }
            r(Value::Null)
        }
        // ———— 学技：触发器快速学习（第二百零六刀）——首学入册 1 级，
        // 免费、无闸（触发器专用，与玩家 + 按钮的 engine_learn_skill
        // 四闸径相对）；在册幂等不升级（升级走 IncUnitAbilityLevel——
        // 原版口径「已学则无效」）。学成即点火 HERO_SKILL 双通道
        // （DotA X43 类 handler 按码分流 GetLearnedSkill）。真图 ×16
        "SelectHeroSkill" => {
            if let Some(h) = handle(0).filter(|h| it.units.get(*h).is_some()) {
                let code = int(1);
                let fresh = {
                    let unit = it.units.get_mut(h).expect("上面已校验在表");
                    if unit.abilities.iter().any(|a| a.code == code) {
                        false
                    } else {
                        // 入表即 1 级（与 UnitAddAbility 同规）
                        unit.abilities.push(super::units::AbilityEntry {
                            code,
                            level: 1,
                            permanent: false,
                            book: 0,
                        });
                        true
                    }
                };
                if fresh {
                    // 世界同步与 UnitAddAbility 同径（学习型被动/暴击画像）
                    if let Some(&world) = it.sim.world_of.get(&h.0) {
                        it.with_sim_backend(|b| b.ability_learned(world, code, 1));
                    }
                    // 技能三围层（属性加点刀）：首学即含 1 级阶梯——DotA X43
                    // 类首学 handler 后紧读 GetHeroStr 的真值面
                    sync_skill_stats(it, h);
                    return Some(
                        super::events::fire_unit_event_pair(
                            it,
                            h,
                            super::events::HERO_EVENT_SKILL,
                            super::events::PLAYER_HERO_EVENT_SKILL,
                            None,
                            None,
                            Some(code),
                        )
                        .map(|_| Value::Null),
                    );
                }
            }
            r(Value::Null)
        }
        // ———— XP：Add（受 Suspend 门，走 grant_xp 共路径——升级点火
        // 英雄升级事件 78/41）/ Set（旁路门但同样重算+点火）/ 读 ————
        "AddHeroXP" => {
            if let Some(h) = handle(0) {
                return Some(grant_xp(it, h, int(1)).map(|_| Value::Null));
            }
            r(Value::Null)
        }
        "SetHeroXP" => {
            if let Some(h) = handle(0) {
                entry_mut(it, h).xp = int(1).max(0);
                return Some(settle(it, h).map(|_| Value::Null));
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
        // ———— 等级：直设（不动 XP；升档走成长+点火，与引擎授予同径）/
        // 读 / 剥级 ————
        "SetHeroLevel" => {
            if let Some(h) = handle(0) {
                let target = int(1).clamp(1, MAX_LEVEL);
                let old = entry_mut(it, h).level;
                entry_mut(it, h).level = target;
                if target > old {
                    return Some(advance_levels(it, h, old, target).map(|_| Value::Null));
                }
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
                    let th = it.hero.thresholds;
                    let e = entry_mut(it, h);
                    let target = (e.level - n).max(1);
                    let did = n > 0 && target < e.level;
                    if did {
                        e.level = target;
                        e.xp = th[target as usize];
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
        // ———— 名字（183 刀）：名册按该类型的创建序轮取（同 rawcode 第二只
        // 拿第二个名，用尽回到第一个——假设档：原版序号规则未实证，DotA
        // 6.83d 全文零调用，接的是语义完整性而非真图收益）。无目录/无名册
        // 答空串，与旧零值桩同行为
        "GetHeroProperName" => {
            let n = handle(0)
                .and_then(|h| it.units.get(h).map(|u| u.typeid))
                .and_then(|t| it.units.proper_name_for(t).map(str::to_string));
            r(Value::Str(match n {
                Some(n) => Rc::from(n.as_str()),
                None => Rc::from(""),
            }))
        }
        // ———— 复活（3.5 提交 3）：x/y 或 loc 共径 ————
        "ReviveHero" => {
            let ok = match handle(0) {
                Some(h) => match revive(it, h, num(1), num(2)) {
                    Ok(ok) => ok,
                    Err(e) => return Some(Err(e)),
                },
                None => false,
            };
            r(Value::Bool(ok))
        }
        "ReviveHeroLoc" => {
            let ok = match (handle(0), handle(1).and_then(|l| it.geom.loc_get(l))) {
                (Some(h), Some((x, y))) => match revive(it, h, x, y) {
                    Ok(ok) => ok,
                    Err(e) => return Some(Err(e)),
                },
                _ => false, // null/已移除 loc 如实 false（与几何域同规）
            };
            r(Value::Bool(ok))
        }
        _ => None,
    }
}

/// 出生态种子（3.5 成长喂数）：桥对 is_hero 单位在 on_unit_created 时急
/// 建档——基值+成长来自 objdata。无目录/非英雄不调（惰性建档全 0 不变）。
/// **建档式**（97 刀）：条目已在册（ReviveHero 走 on_unit_created 同径
/// 重入）不覆写——升级成长自此在复活后存活（此前覆写 = 三围抹回基值，
/// 96 刀派生位无消费方故无害，成长跟随后必须闭缝）。新建单位句柄全新、
/// 条目必缺席，建档语义对创建路径逐位不变
pub(crate) fn seed(it: &mut super::Interp<'_>, h: Handle, s: &super::sim::HeroSeed) {
    if it.hero.entries.contains_key(&h.0) {
        return; // 建档式：条目在册（revive 重入）不覆写
    }
    let e = entry_mut(it, h);
    e.str = s.str;
    e.agi = s.agi;
    e.int = s.int;
    e.str_growth = s.str_growth;
    e.agi_growth = s.agi_growth;
    e.int_growth = s.int_growth;
}

/// 复活共径（ReviveHero/ReviveHeroLoc）：死者翻活 + 满血满蓝 + 落位
/// （region 穿越与 SetUnitPosition 同径分发）+ 世界侧重生（on_unit_created
/// 同径——新世界实体、双向映射重建、出生数值重套）+ 复活完成事件
/// （83/46）。活单位/已移除/null → false（假设档：引擎对活单位的行为
/// 未证，拒复活最保守）
pub(crate) fn revive(
    it: &mut super::Interp<'_>,
    h: Handle,
    x: f32,
    y: f32,
) -> Result<bool, ExecError> {
    let Some(u) = it.units.get(h) else {
        return Ok(false);
    };
    if u.alive {
        return Ok(false);
    }
    let old = (u.x, u.y);
    let u = it.units.get_mut(h).expect("刚查过");
    u.alive = true;
    u.life = u.max_life;
    u.mana = u.max_mana;
    u.x = x;
    u.y = y;
    // 重套数值；技能册保留死亡前状态，不重新添加已移除的出生技能。
    super::sim::on_unit_created(it, h, false);
    // 成长跟随：重生按基值落位，此处按当前三围覆回升级成果。
    super::sim::on_hero_stats(it, h);
    super::regions::on_unit_moved(it, h, old, (x, y))?;
    super::inrange::on_unit_moved(it, h, old, (x, y))?;
    super::events::fire_unit_event_pair(
        it,
        h,
        super::events::HERO_EVENT_REVIVE,
        super::events::PLAYER_HERO_EVENT_REVIVE,
        None,
        None,
        None,
    )?;
    Ok(true)
}

/// XP 变更后的公共收尾：按门槛重算等级，升级逐级走 advance_levels
fn settle(it: &mut super::Interp<'_>, h: Handle) -> Result<(), ExecError> {
    let th = it.hero.thresholds;
    let (old, new) = {
        let e = entry_mut(it, h);
        let old = e.level;
        e.relevel(&th);
        (old, e.level)
    };
    advance_levels(it, h, old, new)
}

/// 升级增量应用（3.5 提交 3）：每级先成长入账再点火英雄升级事件
/// （78/41 双通道每级一发——handler 读到的是成长后的三围）。
/// 成长跟随（97 刀）：入账后、事件前经 on_hero_stats 把派生位同步到
/// 两侧——handler 读 MAX_LIFE/MAX_MANA 已含本级成长。
/// 升级赠点（179 刀）：每级 +1，先于事件——handler 内
/// GetHeroSkillPoints 已含本级赠点。
/// 降级不缩（假设档见模块注释）。SetHeroLevel 直设也走这里
fn advance_levels(
    it: &mut super::Interp<'_>,
    h: Handle,
    old: i32,
    new: i32,
) -> Result<(), ExecError> {
    for _ in old..new {
        entry_mut(it, h).grow_one_level();
    }
    if new > old {
        entry_mut(it, h).skill_points += new - old;
        super::sim::on_hero_stats(it, h);
    }
    for _ in old..new {
        super::events::fire_unit_event_pair(
            it,
            h,
            super::events::HERO_EVENT_LEVEL,
            super::events::PLAYER_HERO_EVENT_LEVEL,
            None,
            None,
            None,
        )?;
    }
    Ok(())
}

/// 引擎授予 XP（3.5 击杀 XP 管线的授予端；与 AddHeroXP native 同径）：
/// Suspend 门 → 加（钳 ≥0）→ 重算 + 升级点火。桥按 melee 分摊算好名单
/// 后经 [`super::sim::sync_world_deaths`] 逐条调这里
pub(crate) fn grant_xp(
    it: &mut super::Interp<'_>,
    h: Handle,
    amount: i32,
) -> Result<(), ExecError> {
    let gated = {
        let e = entry_mut(it, h);
        if e.xp_suspended {
            true
        } else {
            e.xp = (e.xp + amount).max(0);
            false
        }
    };
    if gated {
        return Ok(());
    }
    settle(it, h)
}

#[cfg(test)]
mod tests;
