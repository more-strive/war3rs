//! 单位表现/商店库存/gamestate 记账域（长尾桩收官）：真图实调面出桩。
//!
//! 选型（数据驱动：war3map.j 静态计数 + coverage 运行时口径）：
//! - SetUnitAnimation ×65 / ByIndex ×52——string/index 两态记账，无读回
//!   native；WithRarity ×0 同位记账（rarity 参数记档忽略——零实调）
//! - SetUnitColor ×119——playercolor 柄直存（ConvertPlayerColor 同码同柄
//!   memo 下等价比较成立，无需反查码）
//! - SetUnitInvulnerable ×78——**Set-only**：common.j 无 IsUnitInvulnerable
//!   （Destructable/Item 族才有 Is；DotA 自存 hashtable 镜像位即引擎缺 Is
//!   的补证）——纯记账。世界侧伤害门不在本刀（假设档记源码，归 sim 后续）
//! - AddUnitToStock ×16 / RemoveUnitFromStock ×33——商店刷货惯用法
//!   （DotA：先全清循环再 Add `(u, ZS[i], 1, 1)` / 双零初始化）；族内
//!   Item/AllStock 六变体真图零实调留桩
//! - DisplayTimedTextToPlayer ×332——UI 文本账全量入账（quest/sound
//!   字符串惯例），消费方是 3.9+ 客户端壳
//! - Set/Get{Float,Integer}GameState——Get = 最近 Set 的对偶读回
//!   （sound duration_override 同款，未设答 0）。**假设档**：
//!   GAME_STATE_TIME_OF_DAY 静止于最近 Set 值——昼夜时钟推进不在本刀
//!   （昼夜视野差未接 sim）；真图 Set 全部打在 TIME_OF_DAY（6.00）
//! - Convert memo 三族：ConvertFGameState/ConvertIGameState（GAME_STATE_*
//!   三常量——TIME_OF_DAY = ConvertFGameState(2)——自零值桩变真柄）+
//!   ConvertRarityControl（RARITY_* 常量初始化会路过，补上最省心）
//!
//! 契约同 camera：记账态测试直断。未实调留桩：QueueUnitAnimation、
//! DisplayTextToPlayer、AddItemToStock 族六变体、SetUnitScale/
//! SetUnitTimeScale/SetUnitVertexColor/SetUnitLookAt 邻居表现族。

use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use crate::value::{Handle, Value};
use crate::ExecError;

/// 单位动画（string / index 两态——SetUnitAnimation 与 ByIndex 各一态）
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Animation {
    Name(Rc<str>),
    Index(i32),
}

/// 限时文本账条目（DisplayTimedTextToPlayer——无读回，直断契约）
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TimedText {
    pub(crate) player: Handle,
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) duration: f32,
    pub(crate) message: Rc<str>,
}

/// Convert memo（同码同柄，camera field_h/field_c 同款单族封装）
#[derive(Default)]
struct Memo {
    h: HashMap<i32, u32>,
    c: HashMap<u32, i32>,
}

impl Memo {
    fn of(&self, code: i32) -> Option<Handle> {
        self.h.get(&code).map(|&h| Handle(h))
    }

    fn put(&mut self, code: i32, h: Handle) {
        self.h.insert(code, h.0);
        self.c.insert(h.0, code);
    }

    fn code(&self, h: Handle) -> Option<i32> {
        self.c.get(&h.0).copied()
    }
}

/// GAME_STATE_TIME_OF_DAY 的 ConvertFGameState 码（common.j 实证 = 2）。
/// 昼夜时钟刀：该槽写入即跳世界钟（真图写法——DotA init 打 6.00）
pub(crate) const TIME_OF_DAY_CODE: i32 = 2;

pub(crate) struct CosmeticTable {
    pub(crate) animations: HashMap<Handle, Animation>,
    /// 单位 → playercolor 柄（同码同柄 memo 下等价比较成立）
    pub(crate) colors: HashMap<Handle, Handle>,
    pub(crate) invulnerable: HashMap<Handle, bool>,
    /// 商店库存·物品表（商店单位 → itemId 4CC → 条目）。BTreeMap：
    /// 补货拍是 VM 内首个**时间推进型**记账态——条目级独立递增结果与
    /// 遍历序无关，仍取确定序遍历（§5.5 纪律的记账域延伸）
    pub(crate) stock_items: BTreeMap<Handle, BTreeMap<i32, StockEntry>>,
    /// 商店库存·单位表（92 刀面原样迁入；**不补货**——UnitData 无库存
    /// 字段[ustr 是力量基值 4CC 撞名]，DotA Remove→Add 惯用法 = 脚本
    /// 自管刷新实证）
    pub(crate) stock_units: BTreeMap<Handle, BTreeMap<i32, StockEntry>>,
    /// 物品补货表（itemId → 补货秒；宿主 `set_stock_restock` 注入——
    /// 桥从 ItemData.stock_regen[istr] 组装，初始化参数不进 tick 哈希）
    pub(crate) stock_restock: BTreeMap<i32, u32>,
    pub(crate) timed_texts: Vec<TimedText>,
    /// fgamestate 码 → 值（Set 写 / Get 对偶读回，未设 0.0）
    pub(crate) float_states: HashMap<i32, f32>,
    /// igamestate 码 → 值（DIVINE_INTERVENTION/DISCONNECTED，同款）
    pub(crate) int_states: HashMap<i32, i32>,
    /// 昼夜推进缩放（SetTimeOfDayScale 记账；v1 不消费——引擎语义是缩放
    /// 钟速，真图零实调，假设档记档）
    pub(crate) time_scale: f32,
    fgstate: Memo,
    igstate: Memo,
    rarity: Memo,
}

/// 一条商店库存（3.4 商店库存消费）：cur/max 由 Add 调用实参直写
/// （引擎语义：native 覆盖引擎配置）；restock = 剩余补货 tick
/// （None = 计时未启动——补货拍查表启动，注入序无关）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct StockEntry {
    pub cur: i32,
    pub max: i32,
    pub restock: Option<u32>,
}

impl CosmeticTable {
    /// 世界昼夜钟回灌（昼夜时钟刀）：桥每泵把世界钟位写进 TIME_OF_DAY
    /// 槽——GetFloatGameState/GetTimeOfDay 读到推进中的真值
    pub(crate) fn set_clock(&mut self, hours: f32) {
        self.float_states.insert(TIME_OF_DAY_CODE, hours);
    }

    pub(crate) fn new() -> Self {
        Self {
            animations: HashMap::new(),
            colors: HashMap::new(),
            invulnerable: HashMap::new(),
            stock_items: BTreeMap::new(),
            stock_units: BTreeMap::new(),
            stock_restock: BTreeMap::new(),
            timed_texts: Vec::new(),
            float_states: HashMap::new(),
            int_states: HashMap::new(),
            time_scale: 1.0,
            fgstate: Memo::default(),
            igstate: Memo::default(),
            rarity: Memo::default(),
        }
    }

    /// 补货拍（3.4 商店库存消费，宿主每泵一调）：物品表条目 cur < max
    /// 时查补货表计时——None 则按表值启动（注入序无关）、Some 则递减，
    /// 归零 cur+1（不超 max）并重置。条目级独立递增，BTreeMap 序遍历
    /// 只是纪律性的（结果与序无关）。**单位表不走本拍**（脚本自管实证，
    /// 见字段注释）；无补货表条目（istr 缺席）不涨——诚实语义
    pub(crate) fn tick_stock(&mut self) {
        let ticks_per_sec = 20u32;
        for items in self.stock_items.values_mut() {
            for (id, e) in items.iter_mut() {
                if e.cur >= e.max {
                    continue; // 满架不计时（isst 首发延迟语义归买路径，记档）
                }
                let Some(regen) = self.stock_restock.get(id).copied().filter(|s| *s > 0) else {
                    continue; // 无补货数据（istr 缺席/0）不涨
                };
                let total = regen.saturating_mul(ticks_per_sec);
                match e.restock {
                    // 启动拍即按 total-1 起算：+1 恰落在第 total 拍
                    //（启动拍本身不流逝时间——引擎「下一整周期到货」语义）
                    None => e.restock = Some(total.saturating_sub(1)),
                    Some(0) => e.restock = Some(total.saturating_sub(1)), // 防御归零态
                    Some(rem) => {
                        if rem <= 1 {
                            e.cur += 1;
                            e.restock = Some(total.saturating_sub(1));
                        } else {
                            e.restock = Some(rem - 1);
                        }
                    }
                }
            }
        }
    }

    /// Convert memo 查询（借用分离：alloc_handle 前须还借）
    fn memo_of(&self, fam: MemoFam, code: i32) -> Option<Handle> {
        match fam {
            MemoFam::F => self.fgstate.of(code),
            MemoFam::I => self.igstate.of(code),
            MemoFam::R => self.rarity.of(code),
        }
    }

    /// Convert memo 写入（新柄双向记账）
    fn memo_put(&mut self, fam: MemoFam, code: i32, h: Handle) {
        match fam {
            MemoFam::F => self.fgstate.put(code, h),
            MemoFam::I => self.igstate.put(code, h),
            MemoFam::R => self.rarity.put(code, h),
        }
    }
}

/// memo 族三选一（ConvertF/IGameState/RarityControl）
#[derive(Clone, Copy)]
enum MemoFam {
    F,
    I,
    R,
}

impl Default for CosmeticTable {
    fn default() -> Self {
        Self::new()
    }
}

/// 命中表现/库存/gamestate 域 native → Some；None = 交给下一层分发
pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    let handle = |i: usize| args.get(i).and_then(Value::as_handle);
    let num = |i: usize| args.get(i).map_or(0.0, Value::as_num);
    // 整参直取 Value::Int（unitId 是 fourcc 大整数——as_num 经 f32 吞低位，
    // 第三十二刀实害点纪律）
    let int = |i: usize| match args.get(i) {
        Some(Value::Int(v)) => *v,
        _ => 0,
    };
    let boolean = |i: usize| matches!(args.get(i), Some(Value::Bool(true)));
    let r = |v: Value| Some(Ok(v));
    match name {
        // —— Convert memo 三族（同码同柄；常量初始化期即命中，须在缺省桩前）——
        "ConvertFGameState" | "ConvertIGameState" | "ConvertRarityControl" => {
            let code = int(0);
            let fam = match name {
                "ConvertFGameState" => MemoFam::F,
                "ConvertIGameState" => MemoFam::I,
                _ => MemoFam::R,
            };
            let h = match it.cosmetic.memo_of(fam, code) {
                Some(h) => h,
                None => {
                    let h = it.alloc_handle();
                    it.cosmetic.memo_put(fam, code, h);
                    h
                }
            };
            r(Value::Handle(h))
        }
        // —— 动画两态（WithRarity 的 rarity 参数记档忽略——真图 ×0）——
        "SetUnitAnimation" | "SetUnitAnimationWithRarity" => {
            if let (Some(u), Some(Value::Str(s))) = (handle(0), args.get(1)) {
                it.cosmetic.animations.insert(u, Animation::Name(s.clone()));
            }
            r(Value::Null)
        }
        "SetUnitAnimationByIndex" => {
            if let Some(u) = handle(0) {
                it.cosmetic.animations.insert(u, Animation::Index(int(1)));
            }
            r(Value::Null)
        }
        // —— 颜色/无敌（均 Set-only 无读回，柄/旗直存）——
        "SetUnitColor" => {
            if let (Some(u), Some(c)) = (handle(0), handle(1)) {
                it.cosmetic.colors.insert(u, c);
            }
            r(Value::Null)
        }
        "SetUnitInvulnerable" => {
            if let Some(u) = handle(0) {
                it.cosmetic.invulnerable.insert(u, boolean(1));
            }
            r(Value::Null)
        }
        // —— 商店库存（3.4 商店库存消费）：四变体双表直写（Add 实参
        //    cur/max 覆盖——引擎语义 native 优先；restock 计时留给补货拍
        //    查表启动，注入序无关）。无读回 native，宿主观测走
        //    Interp::stock_level（slot_ledger 先例）；消费方 = 未来买路径
        //    （BuyItem 归协议线）与 3.9 客户端壳显示
        "AddItemToStock" | "AddUnitToStock" => {
            if let Some(u) = handle(0) {
                let table = if name == "AddItemToStock" {
                    &mut it.cosmetic.stock_items
                } else {
                    &mut it.cosmetic.stock_units
                };
                table.entry(u).or_default().insert(
                    int(1),
                    StockEntry {
                        cur: int(2),
                        max: int(3),
                        restock: None,
                    },
                );
            }
            r(Value::Null)
        }
        "RemoveItemFromStock" | "RemoveUnitFromStock" => {
            if let Some(u) = handle(0) {
                let table = if name == "RemoveItemFromStock" {
                    &mut it.cosmetic.stock_items
                } else {
                    &mut it.cosmetic.stock_units
                };
                table.entry(u).or_default().remove(&int(1));
            }
            r(Value::Null)
        }
        // —— 限时文本账（全量入账，消费方客户端壳）——
        "DisplayTimedTextToPlayer" => {
            let message = match args.get(4) {
                Some(Value::Str(s)) => s.clone(),
                _ => Rc::from(""),
            };
            it.cosmetic.timed_texts.push(TimedText {
                player: handle(0).unwrap_or(Handle(0)),
                x: num(1),
                y: num(2),
                duration: num(3),
                message,
            });
            r(Value::Null)
        }
        // —— gamestate 双轨（Get = 最近 Set 对偶，未设答 0）——
        "SetFloatGameState" => {
            if let Some(code) = handle(0).and_then(|h| it.cosmetic.fgstate.code(h)) {
                it.cosmetic.float_states.insert(code, num(1));
                // 昼夜钟（昼夜时钟刀）：TIME_OF_DAY 槽的写入即引擎跳钟——
                // 真图实证写法（DotA init 期打 6.00），落世界（雾视野翻转）
                if code == TIME_OF_DAY_CODE {
                    let v = num(1);
                    it.with_sim_backend(|b| b.set_time_of_day(v));
                }
            }
            r(Value::Null)
        }
        "GetFloatGameState" => {
            let v = handle(0)
                .and_then(|h| it.cosmetic.fgstate.code(h))
                .and_then(|c| it.cosmetic.float_states.get(&c).copied())
                .unwrap_or(0.0);
            r(Value::Real(v))
        }
        // —— 昼夜三 native（common.j）：TIME_OF_DAY 槽同径读写 + 跳钟落
        // 世界；Scale 纯记账（v1 不消费——引擎缩放推进率，假设档记档）
        "SetTimeOfDay" => {
            let v = num(0);
            it.cosmetic.float_states.insert(TIME_OF_DAY_CODE, v);
            it.with_sim_backend(|b| b.set_time_of_day(v));
            r(Value::Null)
        }
        "GetTimeOfDay" => {
            let v = it.cosmetic.float_states.get(&TIME_OF_DAY_CODE).copied();
            r(Value::Real(v.unwrap_or(0.0)))
        }
        "SetTimeOfDayScale" => {
            it.cosmetic.time_scale = num(0).max(0.0);
            r(Value::Null)
        }
        "SetIntegerGameState" => {
            if let Some(code) = handle(0).and_then(|h| it.cosmetic.igstate.code(h)) {
                it.cosmetic.int_states.insert(code, int(1));
            }
            r(Value::Null)
        }
        "GetIntegerGameState" => {
            let v = handle(0)
                .and_then(|h| it.cosmetic.igstate.code(h))
                .and_then(|c| it.cosmetic.int_states.get(&c).copied())
                .unwrap_or(0);
            r(Value::Int(v))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests;
