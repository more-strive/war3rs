//! 组枚举逐单位回调 FUN_6f2162f0（C7／Z6；E7 十六向量）的门序与槽事件模型。
//!
//! 回调 ECX=单位、EDX=组；组侧读数＝参数落位 FUN_6f222c60(组, 过滤式, 上限,
//! 属主, 类型) 的落位字段（过滤式须 is-a `bExp` 否则置空）。本模型只转录门序与
//! 可观察事件；「入组」「引用派生／释放」的实际效果属调用域。

use super::{eval_expr, EvalBlocked, ExprRealm, NIL};

/// 组枚举参数落位的组侧读数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroupGate {
    /// `[组+0x48]` 上限（0＝不限）。
    pub limit: i32,
    /// `[组+0x4c]` 已入计数（落位体清零；回调内入组返 0 才 ++）。
    pub count: i32,
    /// `[组+0x40]` 属主门（−1＝任意）。
    pub owner: i32,
    /// `[组+0x44]` 类型门（−1＝任意；过门时经 `引用->vt[0xec]()` 取单位类型号）。
    pub unit_type: i32,
}

/// 回调内可观察事件（按发生序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupStep {
    /// 单位引用派生（FUN_6f1b9690）：单位门不过即引用 0。
    UnitRef(i32),
    /// 类型门读数（`引用->vt[0xec]()` 返回的单位类型号）。
    UnitType(i32),
    /// `push(vm, 7, 引用, 0)`——过滤式求值期间单位在槽 7（GetFilterUnit 读）。
    PushFilterUnit,
    /// 入组 FUN_6f209ef0。
    GroupAdd,
    /// `pop(vm, 7, 1)`。
    PopFilterUnit,
    /// 释放引用（引用计数归零即调 vt 槽 0 析构）。
    ReleaseRef,
}

/// 回调结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupOutcome {
    /// 回调 EAX（上限门不过＝0，否则 1）。
    pub eax: i32,
    /// 事件序。
    pub steps: Vec<GroupStep>,
    /// 步后已入计数。
    pub count: i32,
}

/// 逐单位回调（FUN_6f2162f0 可执行转录）：上限门（`[组+0x48]≠0` 且
/// `[组+0x4c]≥上限`→返 0，**不碰单位**）→单位引用→属主门→类型门→压槽 7→
/// `[组+0x38]->vt[0x78]()`→真则入组（返 0 才计数）→弹槽 7→释放引用（计数归零
/// 即析构；**单位门不过＝引用 0＝不释放**）。`filter`＝组的过滤式句柄（[`NIL`]
/// ＝空过滤式＝直接入组）；`add_result`＝入组体返回值（0＝入组成功）；
/// `unit_refcnt`＝引用派生前的单位引用计数（释放后归零即析构）。
pub fn group_callback<R: ExprRealm + ?Sized>(
    realm: &mut R,
    gate: &GroupGate,
    unit_ref_ok: bool,
    unit_owner: i32,
    unit_type: i32,
    unit_refcnt: i32,
    filter: i32,
    add_result: i32,
) -> Result<GroupOutcome, EvalBlocked> {
    let mut out = GroupOutcome {
        eax: 1,
        steps: Vec::new(),
        count: gate.count,
    };
    // 上限门先行。
    if gate.limit != 0 && gate.count >= gate.limit {
        out.eax = 0;
        return Ok(out);
    }
    // 单位引用（门不过即引用 0）。
    out.steps.push(GroupStep::UnitRef(i32::from(unit_ref_ok)));
    if unit_ref_ok {
        // 属主门→类型门。
        let owner_ok = gate.owner == -1 || gate.owner == unit_owner;
        let mut type_ok = owner_ok;
        if owner_ok && gate.unit_type != -1 {
            out.steps.push(GroupStep::UnitType(unit_type));
            type_ok = gate.unit_type == unit_type;
        }
        if type_ok {
            out.steps.push(GroupStep::PushFilterUnit);
            let passed = if filter == NIL {
                true
            } else {
                eval_expr(realm, filter)? != 0
            };
            if passed {
                out.steps.push(GroupStep::GroupAdd);
                if add_result == 0 {
                    out.count += 1;
                }
            }
            out.steps.push(GroupStep::PopFilterUnit);
        }
        // 释放引用（计数归零即析构）——**仅引用派生成功才释放**（单位门不过＝
        // 引用 0＝无物可释放：E7「引用计数 1 且单位门不过」事件序止于 ref(0,)）。
        if unit_refcnt == 1 {
            out.steps.push(GroupStep::ReleaseRef);
        }
    }
    Ok(out)
}
