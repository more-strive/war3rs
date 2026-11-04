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

use std::collections::HashMap;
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

pub(crate) struct CosmeticTable {
    pub(crate) animations: HashMap<Handle, Animation>,
    /// 单位 → playercolor 柄（同码同柄 memo 下等价比较成立）
    pub(crate) colors: HashMap<Handle, Handle>,
    pub(crate) invulnerable: HashMap<Handle, bool>,
    /// 商店单位 → (unitId 4CC → (currentStock, stockMax))
    pub(crate) stock: HashMap<Handle, HashMap<i32, (i32, i32)>>,
    pub(crate) timed_texts: Vec<TimedText>,
    /// fgamestate 码 → 值（Set 写 / Get 对偶读回，未设 0.0）
    pub(crate) float_states: HashMap<i32, f32>,
    /// igamestate 码 → 值（DIVINE_INTERVENTION/DISCONNECTED，同款）
    pub(crate) int_states: HashMap<i32, i32>,
    fgstate: Memo,
    igstate: Memo,
    rarity: Memo,
}

impl CosmeticTable {
    pub(crate) fn new() -> Self {
        Self {
            animations: HashMap::new(),
            colors: HashMap::new(),
            invulnerable: HashMap::new(),
            stock: HashMap::new(),
            timed_texts: Vec::new(),
            float_states: HashMap::new(),
            int_states: HashMap::new(),
            fgstate: Memo::default(),
            igstate: Memo::default(),
            rarity: Memo::default(),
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
        // —— 商店库存（DotA 惯用法：全清循环 + Add 直写；无读回 native，
        //    引擎 UI 侧消费——3.9 客户端壳接显示时的契约锁）
        "AddUnitToStock" => {
            if let Some(u) = handle(0) {
                it.cosmetic
                    .stock
                    .entry(u)
                    .or_default()
                    .insert(int(1), (int(2), int(3)));
            }
            r(Value::Null)
        }
        "RemoveUnitFromStock" => {
            if let Some(u) = handle(0) {
                it.cosmetic.stock.entry(u).or_default().remove(&int(1));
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
