//! Region 域 native（rect/cell 聚合容器 + enter/leave 边界穿越事件）。
//!
//! Region 是"判据聚合容器"：若干 rect（并集）+ 若干世界格 cell（并集），
//! 单位/点的归属 = 落在任一成员内。官方注释亲证格基模型（common.j:950
//! "cell-based regions"）；Blizzard.j:1772 的 `TriggerRegisterEnterRectEvent`
//! 是标准用法链（CreateRegion + RegionAddRect + RegisterEnterRegion）。
//!
//! 语义锁（语料实证）：
//! - rect 判据 = 闭区间含四边（与 units.in_rect / 几何域枚举同规）；
//! - enter/leave 注册的 filter 与玩家单位事件同制：分发时求值、false 则
//!   整个触发器不跑、filter 内 GetTriggerUnit/GetTriggeringRegion 可见。
//!
//! **假设而非实证**（记此处待定案，待探针地图定案）：
//! - cell 边长 32（wpm 路径格同粒度的类推，官方只证格基未证边长）；
//! - 穿越分发挂在位置迁移 native 上（SetUnitX/Y/Position[Loc]），逐 region
//!   按**创建序**比对新旧归属、变更者按注册序触发 enter/leave——回调内的
//!   再移动按新迁移另行分发；
//! - CreateUnit 落点在 region 内 = enter（预置单位开局入界）；RemoveUnit
//!   于界内 = leave（出界即离场）；KillUnit 不动位置不触发；
//! - region 事件无 Convert 常量族，GetTriggerEventId 答 null；
//! - RemoveRegion 只删容器，注册悬挂空转；RegionClearRect 移除成员 rect
//!   后该 rect 不再参与归属。

use std::rc::Rc;

use crate::value::{Handle, Value};
use crate::ExecError;

/// 世界格边长（假设档，见模块注释）
const CELL: f32 = 32.0;

pub(crate) struct RegionEntry {
    pub(crate) handle: Handle,
    /// 聚合的 rect 句柄（并集判据；rect 被几何域移除后查无即跳过）
    pub(crate) rects: Vec<Handle>,
    /// 聚合的世界格坐标（并集判据）
    pub(crate) cells: Vec<(i32, i32)>,
}

pub(crate) struct RegionReg {
    pub(crate) trigger: Handle,
    pub(crate) region: Handle,
    /// true = leave 注册；false = enter 注册
    pub(crate) leave: bool,
    pub(crate) filter: Option<Rc<str>>,
}

/// Region 表：容器按创建序（= 穿越分发序），注册按注册序（= 同域触发序）。
/// 均为 Vec——确定性纪律（永不迭代 HashMap）
pub(crate) struct RegionTable {
    regions: Vec<RegionEntry>,
    regs: Vec<RegionReg>,
}

/// 世界格坐标：/32 是二的幂（精确缩放），floor 是位级精确操作（非超越函数）
fn cell_of(x: f32, y: f32) -> (i32, i32) {
    ((x / CELL).floor() as i32, (y / CELL).floor() as i32)
}

impl RegionTable {
    pub(crate) fn new() -> Self {
        Self {
            regions: Vec::new(),
            regs: Vec::new(),
        }
    }

    fn entry_mut(&mut self, h: Handle) -> Option<&mut RegionEntry> {
        self.regions.iter_mut().find(|e| e.handle == h)
    }

    pub(crate) fn exists(&self, h: Handle) -> bool {
        self.regions.iter().any(|e| e.handle == h)
    }

    pub(crate) fn create(&mut self, h: Handle) {
        self.regions.push(RegionEntry {
            handle: h,
            rects: Vec::new(),
            cells: Vec::new(),
        });
    }

    pub(crate) fn remove(&mut self, h: Handle) {
        self.regions.retain(|e| e.handle != h);
    }

    pub(crate) fn add_rect(&mut self, h: Handle, r: Handle) {
        if let Some(e) = self.entry_mut(h) {
            if !e.rects.contains(&r) {
                e.rects.push(r);
            }
        }
    }

    pub(crate) fn clear_rect(&mut self, h: Handle, r: Handle) {
        if let Some(e) = self.entry_mut(h) {
            e.rects.retain(|x| *x != r);
        }
    }

    fn add_cell(&mut self, h: Handle, x: f32, y: f32) {
        let c = cell_of(x, y);
        if let Some(e) = self.entry_mut(h) {
            if !e.cells.contains(&c) {
                e.cells.push(c);
            }
        }
    }

    fn clear_cell(&mut self, h: Handle, x: f32, y: f32) {
        let c = cell_of(x, y);
        if let Some(e) = self.entry_mut(h) {
            e.cells.retain(|x| *x != c);
        }
    }

    /// 归属判定：任一 rect（闭区间）或任一 cell 命中即在内
    pub(crate) fn contains(
        &self,
        geom: &super::geometry::Geometry,
        h: Handle,
        x: f32,
        y: f32,
    ) -> bool {
        let Some(e) = self.regions.iter().find(|e| e.handle == h) else {
            return false;
        };
        for r in &e.rects {
            if let Some(b) = geom.rect_get(*r) {
                if x >= b.minx && x <= b.maxx && y >= b.miny && y <= b.maxy {
                    return true;
                }
            }
        }
        e.cells.contains(&cell_of(x, y))
    }

    /// 穿越分发所需的快照：容器创建序的 (region, 是否在内) 列表
    fn membership(&self, geom: &super::geometry::Geometry, x: f32, y: f32) -> Vec<Handle> {
        self.regions
            .iter()
            .filter(|e| self.contains(geom, e.handle, x, y))
            .map(|e| e.handle)
            .collect()
    }

    fn add_reg(&mut self, reg: RegionReg) {
        self.regs.push(reg);
    }

    /// 某 region 的 enter/leave 注册快照（注册序）
    fn regs_of(&self, region: Handle, leave: bool) -> Vec<(Handle, Option<Rc<str>>)> {
        self.regs
            .iter()
            .filter(|r| r.region == region && r.leave == leave)
            .map(|r| (r.trigger, r.filter.clone()))
            .collect()
    }
}

impl Default for RegionTable {
    fn default() -> Self {
        Self::new()
    }
}

/// 命中 region 域 native → Some；None = 不是本域的，交给下一层分发
pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    let handle = |i: usize| args.get(i).and_then(Value::as_handle);
    let num = |i: usize| args.get(i).map_or(0.0, Value::as_num);
    let r = |v: Value| Some(Ok(v));
    match name {
        "CreateRegion" => {
            let h = it.alloc_handle();
            it.regions.create(h);
            r(Value::Handle(h))
        }
        "RemoveRegion" => {
            if let Some(h) = handle(0) {
                it.regions.remove(h);
            }
            r(Value::Null)
        }
        "RegionAddRect" | "RegionClearRect" => {
            if let (Some(h), Some(rect)) = (handle(0), handle(1)) {
                if name == "RegionAddRect" {
                    it.regions.add_rect(h, rect);
                } else {
                    it.regions.clear_rect(h, rect);
                }
            }
            r(Value::Null)
        }
        "RegionAddCell" | "RegionClearCell" => {
            if let Some(h) = handle(0) {
                if name == "RegionAddCell" {
                    it.regions.add_cell(h, num(1), num(2));
                } else {
                    it.regions.clear_cell(h, num(1), num(2));
                }
            }
            r(Value::Null)
        }
        "RegionAddCellAtLoc" | "RegionClearCellAtLoc" => {
            // null/已移除 loc：空转（与几何域的 null 判据同规）
            let (Some(h), Some((x, y))) = (handle(0), handle(1).and_then(|l| it.geom.loc_get(l)))
            else {
                return r(Value::Null);
            };
            if name == "RegionAddCellAtLoc" {
                it.regions.add_cell(h, x, y);
            } else {
                it.regions.clear_cell(h, x, y);
            }
            r(Value::Null)
        }
        "IsUnitInRegion" => r(Value::Bool(handle(0).is_some_and(|g| {
            handle(1)
                .and_then(|u| it.units.get(u))
                .is_some_and(|u| it.regions.contains(&it.geom, g, u.x, u.y))
        }))),
        "IsPointInRegion" => {
            r(Value::Bool(handle(0).is_some_and(|g| {
                it.regions.contains(&it.geom, g, num(1), num(2))
            })))
        }
        "IsLocationInRegion" => r(Value::Bool(handle(0).is_some_and(|g| {
            handle(1)
                .and_then(|l| it.geom.loc_get(l))
                .is_some_and(|(x, y)| it.regions.contains(&it.geom, g, x, y))
        }))),
        "TriggerRegisterEnterRegion" | "TriggerRegisterLeaveRegion" => {
            let (Some(t), Some(g)) = (handle(0), handle(1)) else {
                return r(Value::Null);
            };
            if it.sched.trigger(t).is_none() || !it.regions.exists(g) {
                return r(Value::Null);
            }
            let filter = handle(2).and_then(|b| it.sched.boolexpr(b));
            let e = it.alloc_handle();
            it.regions.add_reg(RegionReg {
                trigger: t,
                region: g,
                leave: name == "TriggerRegisterLeaveRegion",
                filter,
            });
            r(Value::Handle(e))
        }
        "GetTriggeringRegion" => r(it
            .sched
            .triggering_region()
            .map_or(Value::Null, Value::Handle)),
        _ => None,
    }
}

/// 位置迁移的边界穿越分发（SetUnitX/Y/Position 族在改完后调用）：
/// 快照迁移前后的归属（容器创建序），变更的 region 按 enter/leave 触发
pub(crate) fn on_unit_moved(
    it: &mut super::Interp<'_>,
    unit: Handle,
    old: (f32, f32),
    new: (f32, f32),
) -> Result<(), ExecError> {
    if old == new {
        return Ok(()); // 原地 nudge（Blizzard.j:4076 的 SetUnitPosition 惯用法）
    }
    let was_in = it.regions.membership(&it.geom, old.0, old.1);
    let now_in = it.regions.membership(&it.geom, new.0, new.1);
    for g in &was_in {
        if !now_in.contains(g) {
            fire_region_regs(it, unit, *g, true)?;
        }
    }
    for g in &now_in {
        if !was_in.contains(g) {
            fire_region_regs(it, unit, *g, false)?;
        }
    }
    Ok(())
}

/// 单位创建落点已在内 → enter（预置单位开局入界，假设档见模块注释）
pub(crate) fn on_unit_created(
    it: &mut super::Interp<'_>,
    unit: Handle,
    x: f32,
    y: f32,
) -> Result<(), ExecError> {
    for g in it.regions.membership(&it.geom, x, y) {
        fire_region_regs(it, unit, g, false)?;
    }
    Ok(())
}

/// 单位移除前还在内 → leave（调用方须在出表前取好位置）
pub(crate) fn on_unit_removed(
    it: &mut super::Interp<'_>,
    unit: Handle,
    x: f32,
    y: f32,
) -> Result<(), ExecError> {
    for g in it.regions.membership(&it.geom, x, y) {
        fire_region_regs(it, unit, g, true)?;
    }
    Ok(())
}

/// 一个 region 的 enter/leave 触发：filter 门 → enabled 门 → 条件 → 动作
/// （filter 与触发器本体的上下文都带当事单位与 region）
fn fire_region_regs(
    it: &mut super::Interp<'_>,
    unit: Handle,
    region: Handle,
    leave: bool,
) -> Result<(), ExecError> {
    let regs = it.regions.regs_of(region, leave);
    for (t, filter) in regs {
        if let Some(f) = filter {
            it.sched.push_firing(super::Firing {
                timer: None,
                trigger: None, // filter 在触发器外：GetTriggeringTrigger 为 null
                unit: Some(unit),
                player: None,
                event: None,
                region: Some(region),
                damage: None,
                damage_source: None,
            });
            let pass = it.call_code(&f, 0);
            it.sched.pop_firing();
            if !matches!(pass?, Value::Bool(true)) {
                continue;
            }
        }
        it.sched.push_firing(super::Firing {
            timer: None,
            trigger: Some(t),
            unit: Some(unit),
            player: None,
            event: None,
            region: Some(region),
            damage: None,
            damage_source: None,
        });
        let res = super::triggers::fire(it, t);
        it.sched.pop_firing();
        res?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
