//! RCString 句柄族三态模型（段二：RcPool/HandleCell/StrSetterMode/str_setter_apply）。
use std::collections::BTreeMap;

// ---------------------------------------------------------------------------
// 二、RCString 句柄族三态模型（E-0085 事实④：FUN_6f051310 本体 + 三态）。
// ---------------------------------------------------------------------------

/// RCString 引用计数池（FUN_6f051310「查/建计数节点」面的纯数据模型：
/// intern id → 引用计数；0=空句柄不入池）。
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct RcPool {
    counts: BTreeMap<u32, u32>,
}

/// 一个 RCString 句柄槽（对象字段侧；0=空句柄）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct HandleCell {
    /// 当前挂接的 intern id（0=空）。
    pub cur: u32,
}

impl RcPool {
    /// 引用计数句柄赋值本体（FUN_6f051310）：释旧（旧句柄非空→计数递减，
    /// 归零撤节点——对应原文 vtable[+8] 释旧调用）→ 查/建计数节点（`+0x4`
    /// 递增）→ 挂新句柄。`new=0` 即「清句柄」步（STRSET_CLEAR 的先清实参）。
    pub fn rc_assign(&mut self, cell: &mut HandleCell, new: u32) {
        if cell.cur != 0 {
            if let Some(c) = self.counts.get_mut(&cell.cur) {
                *c -= 1;
                if *c == 0 {
                    self.counts.remove(&cell.cur);
                }
            }
        }
        if new != 0 {
            *self.counts.entry(new).or_insert(0) += 1;
        }
        cell.cur = new;
    }

    /// 查 intern id 的当前引用计数（无节点=0）。
    pub fn count(&self, id: u32) -> u32 {
        self.counts.get(&id).copied().unwrap_or(0)
    }

    /// 池内节点数（非零引用的 intern id 数）。
    pub fn node_count(&self) -> usize {
        self.counts.len()
    }
}

/// 串 setter 三态（E-0085 事实④：串 setter 三态=守卫直赋/先清后赋/赋值+位旗标）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrSetterMode {
    /// STRSET×21：空串守卫→FUN_6f051310 句柄赋值（守卫空串不落新值）。
    GuardedAssign,
    /// STRSET_CLEAR×15：先 `rc_assign(0)` 清句柄→空串守卫→句柄赋值。
    ClearAssign,
    /// STRSET_FLAG×5：句柄赋值 + 旗标字 `|=`（需传旗标字引用与位）。
    AssignFlag,
}

/// 三态应用。`text=Some(id)`=非空串 intern id、`None`=空串（守卫路径）；
/// `flag=Some((&mut 旗标字, 位))` 仅 [`StrSetterMode::AssignFlag`] 态消费。
/// 返回是否落了新值（守卫命中空串=false）。
pub fn str_setter_apply(
    pool: &mut RcPool,
    cell: &mut HandleCell,
    mode: StrSetterMode,
    text: Option<u32>,
    flag: Option<(&mut u32, u32)>,
) -> bool {
    if mode == StrSetterMode::ClearAssign {
        // 先清：无条件落空句柄（先清后赋态的清步独立于守卫）。
        pool.rc_assign(cell, 0);
    }
    let Some(id) = text else {
        // 空串守卫：不落新值（守卫后空值落点未逐体取证——doc 注记）。
        return false;
    };
    pool.rc_assign(cell, id);
    if mode == StrSetterMode::AssignFlag {
        if let Some((word, bit)) = flag {
            *word |= bit;
        }
    }
    true
}
