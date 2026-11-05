//! 组容器 native（common.j Group API 的无单位枚举子集）。
//!
//! 语义锁（语料实证，1.26 签名照抄）：
//! - **GroupAddUnit/GroupRemoveUnit 返回 nothing**（后来版本的 boolean 是
//!   社区扩展臆测，1.26 common.j 签名如此）；
//! - 组是**有序集合**：去重、加入序即枚举序、FirstOfGroup = 首位；
//! - **ForGroup 枚举开始时锁定快照**：回调里移除的成员本轮仍被访问、
//!   新加的本轮不可见——引擎行为（社区实测；否则 `GroupRemoveUnit(g,
//!   GetEnumUnit())` 这类遍历清除惯用法会漏访或重访）。
//!
//! 单位域已入表（interp::units），枚举按创建序——本域承接其枚举面：
//! **GroupEnumUnitsOfPlayer / OfType / InRect / InRange[OfLoc] 及各自
//! Counted 变体**（重建语义与 ForceEnumPlayers 同制：先清空 → 候选逐个过
//! filter → 收满即停，过滤回调内 GetEnumUnit/GetFilterUnit = 当前候选）。
//! 候选判据按域给：OfType 比 4CC 类型码、InRect 走 rect 表、InRangeOfLoc
//! 走 location 表，几何原语在 units/geometry 域（本域只做文本→码与表查）。
//! `GroupEnumUnitsSelected` 仍留桩——选区是客户端状态，服务端无等价物。
//!
//! **假设而非实证**（记此处待定案）：null/已销毁组的一切操作空转不报错；
//! DestroyGroup 后句柄立即失效（不做引擎的句柄复用窗口）；半径判据 =
//! 平方距离 ≤ r²（含边界等号，r<0 空、r=0 恰圆心）。

use std::rc::Rc;

use super::sched::EnumCtx;
use crate::value::{Handle, Value};
use crate::ExecError;

/// 命中组域 native → Some；None = 不是本域的，交给下一层分发
pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    let handle = |i: usize| args.get(i).and_then(Value::as_handle);
    let r = |v: Value| Some(Ok(v));
    match name {
        "CreateGroup" => {
            let h = it.alloc_handle();
            it.sched.groups.create(h);
            r(Value::Handle(h))
        }
        "DestroyGroup" => {
            if let Some(h) = handle(0) {
                it.sched.groups.destroy(h);
            }
            r(Value::Null)
        }
        "GroupAddUnit" => {
            if let (Some(g), Some(u)) = (handle(0), handle(1)) {
                it.sched.groups.add(g, u);
            }
            r(Value::Null)
        }
        "GroupRemoveUnit" => {
            if let (Some(g), Some(u)) = (handle(0), handle(1)) {
                it.sched.groups.remove(g, u);
            }
            r(Value::Null)
        }
        "GroupClear" => {
            if let Some(g) = handle(0) {
                it.sched.groups.clear(g);
            }
            r(Value::Null)
        }
        "FirstOfGroup" => r(handle(0)
            .and_then(|g| it.sched.groups.first(g))
            .map_or(Value::Null, Value::Handle)),
        "IsUnitInGroup" => {
            let (u, g) = (handle(0), handle(1));
            let hit = match (u, g) {
                (Some(u), Some(g)) => it.sched.groups.contains(g, u),
                _ => false,
            };
            r(Value::Bool(hit))
        }
        // 枚举/过滤上下文共栈（EnumCtx 同一槽：过滤回调内 GetFilterUnit =
        // 当前候选，与 ForGroup 内 GetEnumUnit = 当前成员——假设档：引擎侧
        // 两 native 是否分槽未证，真图用法各居其位，语义面等价）
        "GetEnumUnit" | "GetFilterUnit" => {
            r(it.sched.enum_unit().map_or(Value::Null, Value::Handle))
        }
        "GroupEnumUnitsOfPlayer" => {
            let g = handle(0)?;
            let p = handle(1)?;
            let filter = handle(2).and_then(|b| it.sched.boolexpr(b));
            let cands = it.units.of_player(p);
            Some(enum_units(it, g, cands, filter, None).map(|_| Value::Null))
        }
        "GroupEnumUnitsInRange" | "GroupEnumUnitsInRangeCounted" => {
            let g = handle(0)?;
            let (x, y, radius) = (
                args.get(1).map_or(0.0, Value::as_num),
                args.get(2).map_or(0.0, Value::as_num),
                args.get(3).map_or(0.0, Value::as_num),
            );
            let filter = handle(4).and_then(|b| it.sched.boolexpr(b));
            let cands = it.units.in_range(x, y, radius);
            let limit = counted_limit(name, args, 5);
            Some(enum_units(it, g, cands, filter, limit).map(|_| Value::Null))
        }
        // 矩形域（本刀）：rect 表在几何域，判据闭区间含四边（in_rect 域注释）。
        // null / 已释放 rect = 候选空 → 组被清空（重建语义照走）
        "GroupEnumUnitsInRect" | "GroupEnumUnitsInRectCounted" => {
            let g = handle(0)?;
            let cands = handle(1)
                .and_then(|h| it.geom.rect_get(h))
                .map_or_else(Vec::new, |r| {
                    it.units.in_rect(r.minx, r.miny, r.maxx, r.maxy)
                });
            let filter = handle(2).and_then(|b| it.sched.boolexpr(b));
            let limit = counted_limit(name, args, 3);
            Some(enum_units(it, g, cands, filter, limit).map(|_| Value::Null))
        }
        // 类型域（本刀）：1.26 的 unitname 是 4CC 文本，直比 Unit.typeid
        "GroupEnumUnitsOfType" | "GroupEnumUnitsOfTypeCounted" => {
            let g = handle(0)?;
            let cands = match args.get(1) {
                Some(Value::Str(s)) => {
                    fourcc_of(s).map_or_else(Vec::new, |code| it.units.of_type(code))
                }
                _ => Vec::new(),
            };
            let filter = handle(2).and_then(|b| it.sched.boolexpr(b));
            let limit = counted_limit(name, args, 3);
            Some(enum_units(it, g, cands, filter, limit).map(|_| Value::Null))
        }
        // 圆心由 location 表给（1.26 InRangeOfLoc 族）：半径仍按平方距离判，
        // null / 已释放 location = 候选空
        "GroupEnumUnitsInRangeOfLoc" | "GroupEnumUnitsInRangeOfLocCounted" => {
            let g = handle(0)?;
            let radius = args.get(2).map_or(0.0, Value::as_num);
            let cands = handle(1)
                .and_then(|h| it.geom.loc_get(h))
                .map_or_else(Vec::new, |(x, y)| it.units.in_range(x, y, radius));
            let filter = handle(3).and_then(|b| it.sched.boolexpr(b));
            let limit = counted_limit(name, args, 4);
            Some(enum_units(it, g, cands, filter, limit).map(|_| Value::Null))
        }
        "ForGroup" => {
            let g = handle(0)?;
            // null 回调：空转（与引擎"不调"一致）
            let Some(code) = args.get(1).and_then(Value::as_code) else {
                return r(Value::Null);
            };
            Some(for_group(it, g, &code).map(|_| Value::Null))
        }
        _ => None,
    }
}

/// Counted 变体的「收满即停」上限：只有 `*Counted` 名才生效；参数缺失/错型
/// 按 0（收 0 个）——既有 InRangeCounted 同规，四族统一到此
fn counted_limit(name: &str, args: &[Value], idx: usize) -> Option<i32> {
    name.ends_with("Counted").then(|| match args.get(idx) {
        Some(Value::Int(i)) => *i,
        _ => 0,
    })
}

/// `unitname` → 4CC 整数（big-endian：'h'<<24 | 'f'<<16 | 'o'<<8 | 'o'）。
/// 1.26 的 unitname 恒为 4 个 ASCII 字符（common.j 无长度约定，脚本实证如此）。
/// 长度 ≠ 4 / 含非 ASCII → None（调用方按空组处理）——**假设档**：引擎对
/// 非常规 unitname 的行为未证，空组是不产生假阳性的保守答案
fn fourcc_of(s: &str) -> Option<i32> {
    let b = s.as_bytes();
    if b.len() != 4 || !b.is_ascii() {
        return None;
    }
    Some(i32::from_be_bytes([b[0], b[1], b[2], b[3]]))
}

/// 枚举组成员逐个跑回调（快照制见模块注释）；空组/已销毁组 = 一次不跑。
/// 回调内错误原样上抛（枚举栈先弹再抛，不留悬挂上下文）
fn for_group(it: &mut super::Interp<'_>, g: Handle, code: &Rc<str>) -> Result<(), ExecError> {
    let Some(members) = it.sched.groups.snapshot(g) else {
        return Ok(());
    };
    for u in members {
        it.sched.push_enum(EnumCtx {
            unit: Some(u),
            player: None,
            ..Default::default()
        });
        let r = it.call_code(code, 0);
        it.sched.pop_enum();
        r?;
    }
    Ok(())
}

/// 重建组：清空 → 候选（调用方按判据取好的创建序快照）逐个过 filter
/// （null = 全过）→ 收满 limit 即停。过滤回调内 GetEnumUnit = 当前候选。
/// 候选判据按域给：OfPlayer/InRange 在本域，InRect/OfLoc 在几何域
pub(crate) fn enum_units(
    it: &mut super::Interp<'_>,
    g: Handle,
    cands: Vec<Handle>,
    filter: Option<Rc<str>>,
    limit: Option<i32>,
) -> Result<(), ExecError> {
    it.sched.groups.clear(g);
    let mut added = 0i32;
    for u in cands {
        if limit.is_some_and(|cap| added >= cap) {
            break;
        }
        if let Some(code) = &filter {
            it.sched.push_enum(EnumCtx {
                unit: Some(u),
                player: None,
                ..Default::default()
            });
            let r = it.call_code(code, 0);
            it.sched.pop_enum();
            // 错型返回已被函数边界零化成 false，这里只认真布尔
            if !matches!(r?, Value::Bool(true)) {
                continue;
            }
        }
        it.sched.groups.add(g, u);
        added += 1;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
