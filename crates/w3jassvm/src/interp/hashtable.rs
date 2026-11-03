//! hashtable 域 native（两级键值容器——1.24+ 补丁版 API，基座包无此族）。
//!
//! 真语料证据（patch_common.j:1836-1944，四级链命中的生效版；基座包
//! fresh_common.j 全查无——只读 war3.mpq 会以为引擎没有这个 API 族）：
//! - InitHashtable 零参产表；Save×43 / Load×42 / Have×5 / Remove×5 /
//!   Flush×2，共 97 个 native 的签名族，实参全为
//!   (table, parentKey, childKey, value?) 或其前缀；
//! - **Flush 族与社区流传的标准 API 不同**：FlushParentHashtable 只收
//!   table 一参（清整表——"parent 级"= 双层键的外层），FlushChildHashtable
//!   收 (table, parentKey)（清该亲下全部子键）；**没有 FlushHashtable**；
//! - HaveSavedHandle / RemoveSavedHandle 是**全柄型单一形式**（与
//!   Save/Load 逐柄型 39+38 变体相对）；命名不对称：存取叫 SaveStr/
//!   LoadStr，存在/移除叫 HaveSavedString/RemoveSavedString；
//! - 返回值分层：SaveInteger/Real/Boolean 返 nothing，**SaveStr 与全部
//!   Save*Handle 返 boolean**（null 表答 false——假设档）。
//!
//! **假设而非实证**（记此处待定案，待探针地图定案）：
//! - **单槽单值型抹除**：每 (parent, child) 槽只存最后一个值，跨类型
//!   后存覆盖（SaveInteger 后同键 SaveStr → LoadInteger 答 0）；
//! - 异型读取/缺键答类型默认（Int 0 / Real 0.0 / Bool false / Str "" /
//!   Handle null）——与解释器"错型零化"同一哲学；int→real 不隐转
//!   （存 Int 的槽 LoadReal 答 0.0 非 5.0）；
//! - HaveSaved* 只看槽是否有值不看型（单槽模型的自然推论）；
//! - 存 null 值原样入槽（Have 答 true、柄型 Load 答 null）；
//! - 表键即 Handle 原值（JASS 类型层已保证实参是 hashtable；u32 句柄
//!   无运行时型别，误传他域句柄会静默建槽——类型检查过的脚本到不了）。
//!
//! 确定性：容器只按键读写**永不遍历**（Flush 的 retain 是删除，顺序
//! 不可观测）——HashMap 存储合规。真图体量：DotA 6.83d 调用点
//! SaveInteger×1250 / LoadInteger×744 / SaveReal×834 / LoadReal×641，
//! 键由 GetHandleId 喂（×1515，natives.rs 纯实现）——脚本数据主干。

use std::collections::HashMap;
use std::rc::Rc;

use crate::value::{Handle, Value};
use crate::ExecError;

/// 两级槽表：键 (parent, child) → 值。只按整键读写，无序依赖
pub(crate) struct HashTables {
    tables: HashMap<Handle, HashMap<(i32, i32), Value>>,
}

impl HashTables {
    pub(crate) fn new() -> Self {
        Self {
            tables: HashMap::new(),
        }
    }

    pub(crate) fn create(&mut self, h: Handle) {
        self.tables.insert(h, HashMap::new());
    }

    /// 存入（后存覆盖，跨类型同规）。表不在（null/未 Init）→ false
    fn save(&mut self, h: Handle, p: i32, c: i32, v: Value) -> bool {
        match self.tables.get_mut(&h) {
            Some(t) => {
                t.insert((p, c), v);
                true
            }
            None => false,
        }
    }

    fn load(&self, h: Handle, p: i32, c: i32) -> Option<&Value> {
        self.tables.get(&h).and_then(|t| t.get(&(p, c)))
    }

    fn have(&self, h: Handle, p: i32, c: i32) -> bool {
        self.load(h, p, c).is_some()
    }

    fn remove(&mut self, h: Handle, p: i32, c: i32) {
        if let Some(t) = self.tables.get_mut(&h) {
            t.remove(&(p, c));
        }
    }

    /// FlushParentHashtable：清整表（外层 = parent 级，语料单参）
    fn flush_table(&mut self, h: Handle) {
        if let Some(t) = self.tables.get_mut(&h) {
            t.clear();
        }
    }

    /// FlushChildHashtable：清该亲下全部子键（retain 是删除，顺序不可观测）
    fn flush_parent(&mut self, h: Handle, p: i32) {
        if let Some(t) = self.tables.get_mut(&h) {
            t.retain(|(pk, _), _| *pk != p);
        }
    }
}

impl Default for HashTables {
    fn default() -> Self {
        Self::new()
    }
}

/// 存族名字表（SaveStr + 39 柄型）：返 boolean 的那一半（语料实证分层）
const SAVES_BOOL: &[&str] = &[
    "SaveStr",
    "SavePlayerHandle",
    "SaveWidgetHandle",
    "SaveDestructableHandle",
    "SaveItemHandle",
    "SaveUnitHandle",
    "SaveAbilityHandle",
    "SaveTimerHandle",
    "SaveTriggerHandle",
    "SaveTriggerConditionHandle",
    "SaveTriggerActionHandle",
    "SaveTriggerEventHandle",
    "SaveForceHandle",
    "SaveGroupHandle",
    "SaveLocationHandle",
    "SaveRectHandle",
    "SaveBooleanExprHandle",
    "SaveSoundHandle",
    "SaveEffectHandle",
    "SaveUnitPoolHandle",
    "SaveItemPoolHandle",
    "SaveQuestHandle",
    "SaveQuestItemHandle",
    "SaveDefeatConditionHandle",
    "SaveTimerDialogHandle",
    "SaveLeaderboardHandle",
    "SaveMultiboardHandle",
    "SaveMultiboardItemHandle",
    "SaveTrackableHandle",
    "SaveDialogHandle",
    "SaveButtonHandle",
    "SaveTextTagHandle",
    "SaveLightningHandle",
    "SaveImageHandle",
    "SaveUbersplatHandle",
    "SaveRegionHandle",
    "SaveFogStateHandle",
    "SaveFogModifierHandle",
    "SaveAgentHandle",
    "SaveHashtableHandle",
];

/// 取族名字表（4 标量外的 38 柄型）：体内同一（异型/缺键答 null）
const LOADS_HANDLE: &[&str] = &[
    "LoadPlayerHandle",
    "LoadWidgetHandle",
    "LoadDestructableHandle",
    "LoadItemHandle",
    "LoadUnitHandle",
    "LoadAbilityHandle",
    "LoadTimerHandle",
    "LoadTriggerHandle",
    "LoadTriggerConditionHandle",
    "LoadTriggerActionHandle",
    "LoadTriggerEventHandle",
    "LoadForceHandle",
    "LoadGroupHandle",
    "LoadLocationHandle",
    "LoadRectHandle",
    "LoadBooleanExprHandle",
    "LoadSoundHandle",
    "LoadEffectHandle",
    "LoadUnitPoolHandle",
    "LoadItemPoolHandle",
    "LoadQuestHandle",
    "LoadQuestItemHandle",
    "LoadDefeatConditionHandle",
    "LoadTimerDialogHandle",
    "LoadLeaderboardHandle",
    "LoadMultiboardHandle",
    "LoadMultiboardItemHandle",
    "LoadTrackableHandle",
    "LoadDialogHandle",
    "LoadButtonHandle",
    "LoadTextTagHandle",
    "LoadLightningHandle",
    "LoadImageHandle",
    "LoadUbersplatHandle",
    "LoadRegionHandle",
    "LoadFogStateHandle",
    "LoadFogModifierHandle",
    "LoadHashtableHandle",
];

/// 命中 hashtable 域 native → Some；None = 不是本域的，交给下一层分发
pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    let handle = |i: usize| args.get(i).and_then(Value::as_handle);
    // int 取参：错型一律 0（类型检查过的脚本不会错型，防御性）
    let int = |i: usize| {
        args.get(i).map_or(0, |v| match v {
            Value::Int(i) => *i,
            _ => 0,
        })
    };
    let value = || args.get(3).cloned().unwrap_or(Value::Null);
    let r = |v: Value| Some(Ok(v));
    match name {
        "InitHashtable" => {
            let h = it.alloc_handle();
            it.hashtables.create(h);
            r(Value::Handle(h))
        }
        // 标量存：返 nothing（语料实证的返回值分层）
        "SaveInteger" | "SaveReal" | "SaveBoolean" => {
            if let Some(h) = handle(0) {
                it.hashtables.save(h, int(1), int(2), value());
            }
            r(Value::Null)
        }
        _ if SAVES_BOOL.contains(&name) => {
            let ok = handle(0).is_some_and(|h| it.hashtables.save(h, int(1), int(2), value()));
            r(Value::Bool(ok))
        }
        // 标量取：异型/缺键答类型默认（错型零化同一哲学）
        "LoadInteger" => r(Value::Int(
            match handle(0).and_then(|h| it.hashtables.load(h, int(1), int(2))) {
                Some(Value::Int(i)) => *i,
                _ => 0,
            },
        )),
        "LoadReal" => r(Value::Real(
            match handle(0).and_then(|h| it.hashtables.load(h, int(1), int(2))) {
                Some(Value::Real(x)) => *x,
                _ => 0.0,
            },
        )),
        "LoadBoolean" => r(Value::Bool(matches!(
            handle(0).and_then(|h| it.hashtables.load(h, int(1), int(2))),
            Some(Value::Bool(true))
        ))),
        "LoadStr" => r(Value::Str(
            match handle(0).and_then(|h| it.hashtables.load(h, int(1), int(2))) {
                Some(Value::Str(s)) => s.clone(),
                _ => Rc::from(""),
            },
        )),
        _ if LOADS_HANDLE.contains(&name) => {
            let v = handle(0).and_then(|h| it.hashtables.load(h, int(1), int(2)));
            r(match v {
                Some(Value::Handle(h)) => Value::Handle(*h),
                _ => Value::Null,
            })
        }
        // 存在/移除族：全型单一判据（槽有值即 true；移除不看型）
        "HaveSavedInteger" | "HaveSavedReal" | "HaveSavedBoolean" | "HaveSavedString"
        | "HaveSavedHandle" => r(Value::Bool(
            handle(0).is_some_and(|h| it.hashtables.have(h, int(1), int(2))),
        )),
        "RemoveSavedInteger" | "RemoveSavedReal" | "RemoveSavedBoolean" | "RemoveSavedString"
        | "RemoveSavedHandle" => {
            if let Some(h) = handle(0) {
                it.hashtables.remove(h, int(1), int(2));
            }
            r(Value::Null)
        }
        // Flush 族（语料签名：Parent 只收表参清整表；Child 收亲键清子）
        "FlushParentHashtable" => {
            if let Some(h) = handle(0) {
                it.hashtables.flush_table(h);
            }
            r(Value::Null)
        }
        "FlushChildHashtable" => {
            if let (Some(h), p) = (handle(0), int(1)) {
                it.hashtables.flush_parent(h, p);
            }
            r(Value::Null)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests;
