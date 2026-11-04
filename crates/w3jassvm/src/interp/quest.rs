//! quest 记账域：任务日志容器——纯 VM 记账，零模拟耦合（UI 记账族收官，
//! multiboard/leaderboard 姊妹刀）。
//!
//! 签名以 1.26 生效版为准（探针实证 27 native；hashtable 域的
//! Save/LoadQuestHandle/QuestItemHandle 已泛型覆盖不在此列）。语义：
//! **双级句柄**——quest 板与 questitem 条目各持句柄、**独立生命周期**
//!（引擎是否连坐销毁未证——假设档记此，DestroyQuest 不动条目表）。
//!
//! **假设而非实证**（记此处待探针地图定案）：
//! - 新板默认 enabled=true、required/completed/discovered/failed=false、
//!   三字符串空（引擎默认未证；Blizzard.j 包装 CreateQuestBJ 逐项显式
//!   Set，裸默认只影响不设就读的路径）；
//! - 坏柄 setter 空转、IsQuest× 坏柄答 false（与 leaderboard 同规）；
//! - FlashQuestDialogButton / ForceQuestDialogUpdate 纯 UI 空转；
//! - 条目读回无「无条目」哨兵值——IsQuestItemCompleted 坏柄 false。

use std::collections::HashMap;
use std::rc::Rc;

use crate::value::{Handle, Value};
use crate::ExecError;

/// 一块任务板（条目独立于板存续，见模块注释）
#[derive(Debug, Clone)]
pub(crate) struct Quest {
    pub(crate) title: Rc<str>,
    pub(crate) description: Rc<str>,
    pub(crate) icon: Rc<str>,
    pub(crate) required: bool,
    pub(crate) completed: bool,
    pub(crate) discovered: bool,
    pub(crate) failed: bool,
    pub(crate) enabled: bool,
}

impl Quest {
    fn new() -> Self {
        Self {
            title: "".into(),
            description: "".into(),
            icon: "".into(),
            required: false,
            completed: false,
            discovered: false,
            failed: false,
            enabled: true,
        }
    }
}

/// 一条任务条目
#[derive(Debug, Clone)]
struct QuestItem {
    pub(crate) description: Rc<str>,
    pub(crate) completed: bool,
}

impl QuestItem {
    fn new() -> Self {
        Self {
            description: "".into(),
            completed: false,
        }
    }
}

/// quest / questitem 双表（句柄域天然隔离，key=裸句柄号）
#[derive(Debug, Default)]
pub(crate) struct Quests {
    boards: HashMap<u32, Quest>,
    items: HashMap<u32, QuestItem>,
}

fn q_mut<'a>(it: &'a mut super::Interp<'_>, h: Handle) -> Option<&'a mut Quest> {
    it.quest.boards.get_mut(&h.0)
}

pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    let handle = |i: usize| args.get(i).and_then(Value::as_handle);
    let flag = |i: usize| args.get(i).is_some_and(Value::as_bool);
    let str_arg = |i: usize| match args.get(i) {
        Some(Value::Str(s)) => Some(Rc::clone(s)),
        _ => None,
    };
    let r = |v: Value| Some(Ok(v));
    match name {
        "CreateQuest" => {
            let h = it.alloc_handle();
            it.quest.boards.insert(h.0, Quest::new());
            r(Value::Handle(h))
        }
        "DestroyQuest" => {
            if let Some(h) = handle(0) {
                it.quest.boards.remove(&h.0);
            }
            r(Value::Null)
        }
        "QuestSetTitle" => {
            if let (Some(q), Some(t)) = (handle(0).and_then(|h| q_mut(it, h)), str_arg(1)) {
                q.title = t;
            }
            r(Value::Null)
        }
        "QuestSetDescription" => {
            if let (Some(q), Some(d)) = (handle(0).and_then(|h| q_mut(it, h)), str_arg(1)) {
                q.description = d;
            }
            r(Value::Null)
        }
        "QuestSetIconPath" => {
            if let (Some(q), Some(p)) = (handle(0).and_then(|h| q_mut(it, h)), str_arg(1)) {
                q.icon = p;
            }
            r(Value::Null)
        }
        "QuestSetRequired" => {
            if let Some(q) = handle(0).and_then(|h| q_mut(it, h)) {
                q.required = flag(1);
            }
            r(Value::Null)
        }
        "QuestSetCompleted" => {
            if let Some(q) = handle(0).and_then(|h| q_mut(it, h)) {
                q.completed = flag(1);
            }
            r(Value::Null)
        }
        "QuestSetDiscovered" => {
            if let Some(q) = handle(0).and_then(|h| q_mut(it, h)) {
                q.discovered = flag(1);
            }
            r(Value::Null)
        }
        "QuestSetFailed" => {
            if let Some(q) = handle(0).and_then(|h| q_mut(it, h)) {
                q.failed = flag(1);
            }
            r(Value::Null)
        }
        "QuestSetEnabled" => {
            if let Some(q) = handle(0).and_then(|h| q_mut(it, h)) {
                q.enabled = flag(1);
            }
            r(Value::Null)
        }
        "IsQuestRequired" => r(Value::Bool(
            handle(0)
                .and_then(|h| it.quest.boards.get(&h.0))
                .is_some_and(|q| q.required),
        )),
        "IsQuestCompleted" => r(Value::Bool(
            handle(0)
                .and_then(|h| it.quest.boards.get(&h.0))
                .is_some_and(|q| q.completed),
        )),
        "IsQuestDiscovered" => r(Value::Bool(
            handle(0)
                .and_then(|h| it.quest.boards.get(&h.0))
                .is_some_and(|q| q.discovered),
        )),
        "IsQuestFailed" => r(Value::Bool(
            handle(0)
                .and_then(|h| it.quest.boards.get(&h.0))
                .is_some_and(|q| q.failed),
        )),
        "IsQuestEnabled" => r(Value::Bool(
            handle(0)
                .and_then(|h| it.quest.boards.get(&h.0))
                .is_some_and(|q| q.enabled),
        )),
        // ———— 条目：独立句柄表 ————
        "QuestCreateItem" => {
            let h = it.alloc_handle();
            it.quest.items.insert(h.0, QuestItem::new());
            r(Value::Handle(h))
        }
        "QuestItemSetDescription" => {
            if let (Some(item), Some(d)) = (
                handle(0).and_then(|h| it.quest.items.get_mut(&h.0)),
                str_arg(1),
            ) {
                item.description = d;
            }
            r(Value::Null)
        }
        "QuestItemSetCompleted" => {
            if let Some(item) = handle(0).and_then(|h| it.quest.items.get_mut(&h.0)) {
                item.completed = flag(1);
            }
            r(Value::Null)
        }
        "IsQuestItemCompleted" => r(Value::Bool(
            handle(0)
                .and_then(|h| it.quest.items.get(&h.0))
                .is_some_and(|i| i.completed),
        )),
        // 纯 UI 空转（无读回、无引擎副作用）
        "FlashQuestDialogButton" | "ForceQuestDialogUpdate" => r(Value::Null),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
