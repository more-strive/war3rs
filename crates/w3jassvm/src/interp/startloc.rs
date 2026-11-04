//! startloc 域——出生点定义/玩家绑定/优先级表（melee 布局数据，2.6 同族）。
//!
//! 选型（数据驱动）：SetStartLocPrio ×90 + SetPlayerStartLocation ×10 +
//! SetStartLocPrioCount ×10（真图 config 期一次性铺表），common.j:850-879
//! 全族。纯 VM 记账零模拟耦合——出生点是开局数据，引擎用它做 melee
//! 队伍摆放；脚本侧的消费是 GetStartLocationX/Y/Loc 读回（出生摆位）。
//!
//! 签名以 1.26 生效版为准；ConvertStartLocPrio（:119）走 memo 族
//! （同码同柄——MAP_LOC_PRIO_LOW=0/HIGH=1/NOT=2，common.j:333-335，
//! `GetStartLocPrio(...) == MAP_LOC_PRIOR_*` 惯用法成立条件）。
//!
//! **假设而非实证**（记此处待定案）：DefineStartLocation 的索引是宿主
//! 侧顺序分配（config 里 0..N 连续铺）——越界索引的读回答 0/null 防御；
//! prio 表未设槽读回 other=0/prio=LOW(0)。

use std::collections::HashMap;

use crate::value::{Handle, Value};
use crate::ExecError;

/// 出生点表：索引位次 + 玩家绑定 + 优先级表 + Convert memo。
/// HashMap 只按键读写永不遍历（确定性纪律同 sched/units）
pub(crate) struct StartLocTable {
    /// 索引 → 位置（DefineStartLocation[Loc] 铺表，序 = 调用序）
    locs: Vec<(f32, f32)>,
    /// 玩家槽 → 出生点索引（SetPlayerStartLocation）
    player_loc: HashMap<usize, i32>,
    /// 出生点索引 → 优先级表（other 索引, prio 码）——SetStartLocPrio
    /// 按 prioSlotIndex 定位（稀疏写入，读回按已写槽）
    prios: HashMap<i32, Vec<(i32, i32)>>,
    /// ConvertStartLocPrio memo：码→柄 / 柄→码（同码同柄）
    prio_h: HashMap<i32, u32>,
    prio_c: HashMap<u32, i32>,
}

impl StartLocTable {
    pub(crate) fn new() -> Self {
        Self {
            locs: Vec::new(),
            player_loc: HashMap::new(),
            prios: HashMap::new(),
            prio_h: HashMap::new(),
            prio_c: HashMap::new(),
        }
    }

    fn define(&mut self, idx: i32, x: f32, y: f32) {
        let i = idx.max(0) as usize;
        if self.locs.len() <= i {
            self.locs.resize(i + 1, (0.0, 0.0));
        }
        self.locs[i] = (x, y);
    }

    fn prio_code_of(&self, h: Handle) -> Option<i32> {
        self.prio_c.get(&h.0).copied()
    }
}

impl Default for StartLocTable {
    fn default() -> Self {
        Self::new()
    }
}

/// 命中 startloc 域 native → Some；None = 不是本域的，交给下一层分发
pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    let handle = |i: usize| args.get(i).and_then(Value::as_handle);
    let int = |i: usize| match args.get(i) {
        Some(Value::Int(v)) => *v,
        _ => 0,
    };
    let num = |i: usize| args.get(i).map_or(0.0, Value::as_num);
    let r = |v: Value| Some(Ok(v));
    match name {
        // —— ConvertStartLocPrio：memo 族（同码同柄，== 惯用法）——
        "ConvertStartLocPrio" => {
            let code = int(0);
            let h = match it.startloc.prio_h.get(&code) {
                Some(&h) => Handle(h),
                None => {
                    let h = it.alloc_handle();
                    it.startloc.prio_h.insert(code, h.0);
                    it.startloc.prio_c.insert(h.0, code);
                    h
                }
            };
            r(Value::Handle(h))
        }
        // —— 定义（config 期铺表；索引为宿主位次）——
        "DefineStartLocation" => {
            it.startloc.define(int(0), num(1), num(2));
            r(Value::Null)
        }
        "DefineStartLocationLoc" => {
            let (x, y) = handle(1)
                .and_then(|l| it.geom.loc_get(l))
                .unwrap_or((0.0, 0.0));
            it.startloc.define(int(0), x, y);
            r(Value::Null)
        }
        "SetPlayerStartLocation" => {
            if let Some(slot) = handle(0).and_then(|p| it.players.slot_of(p)) {
                it.startloc.player_loc.insert(slot, int(1));
            }
            r(Value::Null)
        }
        // —— 优先级表（melee 队伍摆放算法的输入）——
        "SetStartLocPrioCount" => {
            // 计数声明：预留 prio 槽长度（读回按已写槽，未写槽不虚构）
            let (idx, count) = (int(0), int(1));
            if idx >= 0 && count >= 0 {
                let t = &mut it.startloc;
                let slots = t.prios.entry(idx).or_default();
                let n = count as usize;
                if slots.len() < n {
                    slots.resize(n, (0, 0));
                }
            }
            r(Value::Null)
        }
        "SetStartLocPrio" => {
            let (idx, slot_i, other, code) = (
                int(0),
                int(1),
                int(2),
                handle(3)
                    .and_then(|h| it.startloc.prio_code_of(h))
                    .unwrap_or(0),
            );
            if idx >= 0 && slot_i >= 0 {
                let t = &mut it.startloc;
                let slots = t.prios.entry(idx).or_default();
                let i = slot_i as usize;
                if slots.len() <= i {
                    slots.resize(i + 1, (0, 0));
                }
                slots[i] = (other, code);
            }
            r(Value::Null)
        }
        "GetStartLocPrioSlot" => {
            let v = it
                .startloc
                .prios
                .get(&int(0))
                .and_then(|slots| slots.get(int(1).max(0) as usize))
                .map_or(0, |(other, _)| *other);
            r(Value::Int(v))
        }
        "GetStartLocPrio" => {
            let code = it
                .startloc
                .prios
                .get(&int(0))
                .and_then(|slots| slots.get(int(1).max(0) as usize))
                .map_or(0, |(_, c)| *c);
            let h = match it.startloc.prio_h.get(&code) {
                Some(&h) => Handle(h),
                None => {
                    let h = it.alloc_handle();
                    it.startloc.prio_h.insert(code, h.0);
                    it.startloc.prio_c.insert(h.0, code);
                    h
                }
            };
            r(Value::Handle(h))
        }
        // —— 读回（出生摆位）——
        "GetStartLocationX" | "GetStartLocationY" => {
            let v = it
                .startloc
                .locs
                .get(int(0).max(0) as usize)
                .map_or(
                    0.0,
                    |(x, y)| if name == "GetStartLocationX" { *x } else { *y },
                );
            r(Value::Real(v))
        }
        "GetStartLocationLoc" => {
            // 越界索引答 (0,0) 新 location（与 GetSpellTargetLoc 缺席同
            // 风格——假设档：引擎真值未证）
            let (x, y) = it
                .startloc
                .locs
                .get(int(0).max(0) as usize)
                .copied()
                .unwrap_or((0.0, 0.0));
            let h = it.alloc_handle();
            it.geom.loc_create(h, x, y);
            r(Value::Handle(h))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests;
