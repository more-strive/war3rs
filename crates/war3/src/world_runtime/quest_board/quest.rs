//! 任务系统数据容器（E-0311 契约 Q1 消费；2026-12-02 Q2-W 写码窗，纯消费零新取证）。
//!
//! 引擎对象（`docs/evidence/e0311.md` Q1／静态摘要 §2–§4）：
//! - `CQuestManager`（0x3c B，vt `0x6f97044c`，ctor `0x6f200fd0`）：`+0x28/+0x2c`
//!   `TSExplicitList<CQuestNode>` 任务主链表（尾插）；`+0x34/+0x38` 第二链表
//!   （`QuestItemNode`）——21 个 JASS Quest native 无一写入（E-0311 U-Q1），产品恒空。
//! - `CQuest`（0x58 B，vt `0x6f9703c0`，ctor `0x6f200e00`）：`+0x24` 五位标志
//!   （`0x01` completed／`0x02` required／`0x04` discovered／`0x08` failed／`0x10`
//!   enabled）、`+0x2c/+0x30` 子项链表（`CQuest_AddItem@0x6f1d9ea0` 尾插）、`+0x34`
//!   title／`+0x40` description（经 `0x6f1fba20` 含 TRIGSTR 展开）／`+0x4c` iconPath
//!   （`0x6f0516f0` 原串）。
//! - `CQuestItem`（0x34 B，vt `0x6f9702a8`，ctor `0x6f200f20`）：`+0x24` bit0
//!   completed、`+0x28` description（含 TRIGSTR 展开）。
//!
//! **销毁边界（原版实证）**：`DestroyQuest@0x6f1df710 → CQuestManager_DestroyQuest@0x6f210430`
//! 摘链并调 `CQuest::vt+0x5c`（`0x6f210000`）——对每个子项调 `CQuestItem::vt+0x5c`
//! （`CAgent::vt+0x5c`=`0x6f0385d0` 请求登记槽，E-0292 定谳＝一次性旗标、幂等）并清空
//! 子项链表，**未调自身基类**：`Hquest` 句柄对象不置销毁标记，摘链后仍可经 native 读写。
//!
//! 本模块只承载文本（TRIGSTR 展开在桥层经 [`super::resolve_trigstr`] 完成）；id＝产品
//! 对象身份（引擎＝池对象指针），JASS 句柄域换算在 `script_runtime::quest_board_natives`。
//! 句柄门（0／无效／已销毁→静默或 0）同样在桥层；本层对不存在的 id 返回 `false`／`None`。

use std::collections::BTreeMap;

/// `CQuest+0x24` bit0＝completed（`QuestSetCompleted@0x6f1f2550`／`IsQuestCompleted@0x6f1e8290`）。
pub const FLAG_COMPLETED: u32 = 0x01;
/// bit1＝required（`QuestSetRequired@0x6f1f2670`／`IsQuestRequired@0x6f1e8330`）。
pub const FLAG_REQUIRED: u32 = 0x02;
/// bit2＝discovered（`QuestSetDiscovered@0x6f1f25b0`／`IsQuestDiscovered@0x6f1e82b0`）。
pub const FLAG_DISCOVERED: u32 = 0x04;
/// bit3＝failed（`QuestSetFailed@0x6f1f2610`／`IsQuestFailed@0x6f1e82f0`）。
pub const FLAG_FAILED: u32 = 0x08;
/// bit4＝enabled（`QuestSetEnabled@0x6f1f25e0`／`IsQuestEnabled@0x6f1e82d0`）。
pub const FLAG_ENABLED: u32 = 0x10;
/// `CreateQuest@0x6f1de5f0` 固定实参 `(enabled=1, discovered=1, required=1)` 的初值位掩码。
pub const JASS_CREATE_FLAGS: u32 = FLAG_ENABLED | FLAG_DISCOVERED | FLAG_REQUIRED;
/// `CQuestItem+0x24` bit0＝completed（`QuestItemSetCompleted@0x6f1f24d0`／
/// `IsQuestItemCompleted@0x6f1e8310`）。
pub const ITEM_FLAG_COMPLETED: u32 = 0x01;

/// `CQuest`（0x58 B）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Quest {
    /// `+0x24` 标志位（ctor 初值 0）。
    pub flags: u32,
    /// `+0x34`（`QuestSetTitle@0x6f1f26a0`——桥层已 TRIGSTR 展开）。
    pub title: String,
    /// `+0x40`（`QuestSetDescription@0x6f1f2580`——桥层已 TRIGSTR 展开）。
    pub description: String,
    /// `+0x4c`（`QuestSetIconPath@0x6f1f2640`——原串，无 TRIGSTR 展开）。
    pub icon_path: String,
    /// `+0x2c/+0x30` 子项链表（尾插序＝子项 id）。
    pub items: Vec<u32>,
    /// `CAgent::vt+0x5c` 请求登记旗标（桶 `+0x20`）。`DestroyQuest` 路径**不置**本位。
    pub destroy_requested: bool,
    /// 已从 `CQuestManager+0x2c` 链表摘除（`DestroyQuest`）。
    pub detached: bool,
}

impl Quest {
    /// 引擎 vtable（静态摘要 §2）。
    pub const ENGINE_VTABLE: u32 = 0x6F97_03C0;
    /// `vt+0x5c` 槽＝`0x6f210000`（不调基类 `0x6f0385d0`）。
    pub const ENGINE_VT_SLOT_5C: u32 = 0x6F21_0000;

    /// ctor `0x6f200e00`：标志 0、子项链表空、三串空。
    pub fn new() -> Self {
        Self::default()
    }
}

/// `CQuestItem`（0x34 B）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QuestItem {
    /// `+0x24` 标志位（ctor 初值 0）。
    pub flags: u32,
    /// `+0x28`（`QuestItemSetDescription@0x6f1f2500`——桥层已 TRIGSTR 展开）。
    pub description: String,
    /// `CAgent::vt+0x5c` 请求登记旗标（桶 `+0x20`）——`DestroyQuest` 对子项置位。
    pub destroy_requested: bool,
}

impl QuestItem {
    /// 引擎 vtable（静态摘要 §2）。
    pub const ENGINE_VTABLE: u32 = 0x6F97_02A8;
    /// `vt+0x5c` 槽＝`CAgent::vt+0x5c`（`0x6f0385d0`，继承基表）。
    pub const ENGINE_VT_SLOT_5C: u32 = 0x6F03_85D0;

    /// ctor `0x6f200f20`：标志 0、描述空。
    pub fn new() -> Self {
        Self::default()
    }
}

/// `CQuestManager`（0x3c B）产品面：任务主链表＋任务/子项对象表（对象 id 自 1 起）。
#[derive(Debug, PartialEq)]
pub struct QuestStore {
    quests: BTreeMap<u32, Quest>,
    items: BTreeMap<u32, QuestItem>,
    /// `+0x28/+0x2c` 任务主链表（尾插序）。
    order: Vec<u32>,
    next_quest_id: u32,
    next_item_id: u32,
    /// `CAgent::vt+0x5c`（`0x6f0385d0`）请求登记日志（对象 id，登记序；幂等——同一对象
    /// 只登记一次）。
    pub destroy_requests: Vec<u32>,
}

impl Default for QuestStore {
    fn default() -> Self {
        Self::new()
    }
}

impl QuestStore {
    /// 引擎 vtable（静态摘要 §2）。
    pub const ENGINE_VTABLE: u32 = 0x6F97_044C;
    /// `vt+0x5c` 槽＝`0x6f2100f0`（尾调基类 `0x6f0385d0`）。
    pub const ENGINE_VT_SLOT_5C: u32 = 0x6F21_00F0;

    pub fn new() -> Self {
        QuestStore {
            quests: BTreeMap::new(),
            items: BTreeMap::new(),
            order: Vec::new(),
            next_quest_id: 1,
            next_item_id: 1,
            destroy_requests: Vec::new(),
        }
    }

    pub fn quest(&self, id: u32) -> Option<&Quest> {
        self.quests.get(&id)
    }

    pub fn item(&self, id: u32) -> Option<&QuestItem> {
        self.items.get(&id)
    }

    /// 任务主链表（`CQuestManager+0x2c` 头起遍历序）。
    pub fn order(&self) -> &[u32] {
        &self.order
    }

    /// `+0x34/+0x38` 第二链表（`QuestItemNode`）：21 个 JASS Quest native 无一写入
    /// （E-0311 U-Q1，写方未证）——产品同样无写方，恒空。
    pub fn manager_item_nodes(&self) -> &[u32] {
        &[]
    }

    /// `CQuestManager_CreateQuest(enabled, discovered, required)@0x6f20e070`：尾插
    /// `CQuestNode`，标志位固定映射（JASS `CreateQuest` 恒传三真＝`0x16`）。
    pub fn create_quest(&mut self, enabled: bool, discovered: bool, required: bool) -> u32 {
        let flags = if enabled { FLAG_ENABLED } else { 0 }
            | if discovered { FLAG_DISCOVERED } else { 0 }
            | if required { FLAG_REQUIRED } else { 0 };
        let id = self.next_quest_id;
        self.next_quest_id += 1;
        self.quests.insert(
            id,
            Quest {
                flags,
                ..Quest::default()
            },
        );
        self.order.push(id);
        id
    }

    /// `CQuestItem` ctor `0x6f200f20`＋登记（flags=0）——不挂链；尾插见 [`Self::add_item`]。
    pub fn new_item(&mut self) -> u32 {
        let id = self.next_item_id;
        self.next_item_id += 1;
        self.items.insert(id, QuestItem::default());
        id
    }

    /// `CQuest_AddItem@0x6f1d9ea0`：子项尾插 `CQuest+0x2c/+0x30`。
    pub fn add_item(&mut self, quest: u32, item: u32) -> bool {
        if !self.items.contains_key(&item) {
            return false;
        }
        let Some(q) = self.quests.get_mut(&quest) else {
            return false;
        };
        q.items.push(item);
        true
    }

    /// `QuestCreateItem@0x6f1f2420`：分配 `CQuestItem(flags=0)` 并尾插；句柄门在桥层
    /// （null→native 返 0＝本层 `None`）。
    pub fn create_item(&mut self, quest: u32) -> Option<u32> {
        if !self.quests.contains_key(&quest) {
            return None;
        }
        let item = self.new_item();
        self.quests.get_mut(&quest)?.items.push(item);
        Some(item)
    }

    /// `CQuestManager_DestroyQuest@0x6f210430`：定位 `node+8==quest`→（存活则）调
    /// `CQuest::vt+0x5c`——逐子项登记销毁请求并清空子项链表，**不登记自身**→摘链释放
    /// 节点。不在链表（已摘链/不存在）＝无操作。
    pub fn destroy_quest(&mut self, quest: u32) {
        let Some(pos) = self.order.iter().position(|&q| q == quest) else {
            return;
        };
        if !self.quests[&quest].destroy_requested {
            let children = std::mem::take(&mut self.quests.get_mut(&quest).unwrap().items);
            for child in children {
                if let Some(it) = self.items.get_mut(&child) {
                    if !it.destroy_requested {
                        it.destroy_requested = true;
                        self.destroy_requests.push(child);
                    }
                }
            }
        }
        self.order.remove(pos);
        self.quests.get_mut(&quest).unwrap().detached = true;
    }

    /// `QuestSet*`（`0x6f1f2550/0x6f1f2670/0x6f1f25b0/0x6f1f2610/0x6f1f25e0`）：`+0x24`
    /// 对应位按实参置/清。
    pub fn set_flag(&mut self, quest: u32, mask: u32, set: bool) -> bool {
        let Some(q) = self.quests.get_mut(&quest) else {
            return false;
        };
        if set {
            q.flags |= mask;
        } else {
            q.flags &= !mask;
        }
        true
    }

    /// `IsQuest*`（`0x6f1e8290/0x6f1e8330/0x6f1e82b0/0x6f1e82f0/0x6f1e82d0`）：位读。
    pub fn flag(&self, quest: u32, mask: u32) -> bool {
        self.quests.get(&quest).is_some_and(|q| q.flags & mask != 0)
    }

    /// `QuestItemSetCompleted@0x6f1f24d0`：`+0x24` bit0。
    pub fn set_item_completed(&mut self, item: u32, set: bool) -> bool {
        let Some(it) = self.items.get_mut(&item) else {
            return false;
        };
        if set {
            it.flags |= ITEM_FLAG_COMPLETED;
        } else {
            it.flags &= !ITEM_FLAG_COMPLETED;
        }
        true
    }

    /// `IsQuestItemCompleted@0x6f1e8310`。
    pub fn item_completed(&self, item: u32) -> bool {
        self.items
            .get(&item)
            .is_some_and(|it| it.flags & ITEM_FLAG_COMPLETED != 0)
    }

    /// `QuestSetTitle@0x6f1f26a0`→`+0x34`（实参已 TRIGSTR 展开）。
    pub fn set_title(&mut self, quest: u32, text: &str) -> bool {
        self.text_set(quest, |q| &mut q.title, text)
    }

    /// `QuestSetDescription@0x6f1f2580`→`+0x40`（实参已 TRIGSTR 展开）。
    pub fn set_description(&mut self, quest: u32, text: &str) -> bool {
        self.text_set(quest, |q| &mut q.description, text)
    }

    /// `QuestSetIconPath@0x6f1f2640`→`+0x4c`（原串）。
    pub fn set_icon_path(&mut self, quest: u32, text: &str) -> bool {
        self.text_set(quest, |q| &mut q.icon_path, text)
    }

    fn text_set(&mut self, quest: u32, field: fn(&mut Quest) -> &mut String, text: &str) -> bool {
        let Some(q) = self.quests.get_mut(&quest) else {
            return false;
        };
        *field(q) = text.to_string();
        true
    }

    /// `QuestItemSetDescription@0x6f1f2500`→`+0x28`（实参已 TRIGSTR 展开）。
    pub fn set_item_description(&mut self, item: u32, text: &str) -> bool {
        let Some(it) = self.items.get_mut(&item) else {
            return false;
        };
        it.description = text.to_string();
        true
    }
}
