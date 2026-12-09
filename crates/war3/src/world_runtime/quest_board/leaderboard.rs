//! 排行榜数据容器（E-0311 契约 Q2／Q3 消费；2026-12-02 Q2-W 写码窗，纯消费零新取证）。
//!
//! 引擎对象（`docs/evidence/e0311.md` Q2／静态摘要 §2–§5）：
//! - `CLeaderboardWar3`（0x44 B，vt `0x6f970918`，ctor `0x6f2008b0`）：`+0x24`
//!   `CLeaderboard*`（首次访问经 `0x6f214320` 懒建并初态隐藏）、`+0x28` displayed、
//!   `+0x30` label 缓存、`+0x3c` showLabel 缓存（E-0311 增补一 U-QB-6 定谳：ctor
//!   `0x6f2008b0` 只初始化 `+0x20/+0x24/+0x2c/+0x30`，不显式写 `+0x3c`——产品以
//!   `None` 表「未经 `LeaderboardSetStyle` 写入」）。
//! - `CLeaderboard`（0x198 B，vt `0x6f99293c`，ctor `0x6f381e50`）：`+0x16c` Title、
//!   `+0x178` `CLeaderboardList*`（`+0x1ec` 链表头／`+0x1f0` 计数）、`+0x180/+0x184`
//!   默认 label/value 色（`0xffffffff`）、`+0x188/+0x18c/+0x190` 样式位
//!   showLabels/showValues/showIcons（初值 1）、`+0x194` sizeByItemCount（0）。
//! - `CLeaderboardItemData`（0x70 B，ctor `0x6f381f20`）：`+0x48` label、`+0x54` value、
//!   `+0x58/+0x5c/+0x60` 三样式位、`+0x64` player slot、`+0x68/+0x6c` label/value 色。
//!
//! **原版细节实证**：`CLB_AddItem@0x6f38d370` 硬编码 `+0x60`（showIcon）＝0（不继承
//! `+0x190`）、`+0x58/+0x5c` 继承板级缺省、双色取 `0x6f3266a0(player_slot)` 玩家队色
//! （读取体已入档——E-0311 增补一 U-QB-2 定谳：`0x6f324c90` 校验下标后返
//! `&table[slot]`＝`[0x6fbe6194]+slot*4`；本层 [`LeaderboardStore::add_item`] 以实参
//! 接收，桥侧为显式供给面）。
//!
//! **排序**（`CLeaderboardList::SortItems@0x6f3b5260`）：拷贝数组→`MSVCR120!qsort`→
//! 清空重插→标脏。6 比较器：Value（升 `0x6f3b5530`＝`a.value-b.value` 有符号 32 位差／
//! 降 `0x6f3b5550`＝交换实参）、Player（`0x6f3b54f0`／`0x6f3b5510`）、Label（升
//! `0x6f3b54a0`＝`Storm.dll!#508`＝`strncmp` 大小写敏感／降 `0x6f3b54d0`＝交换实参）。
//! 相等键的置换＝引擎 `qsort` 非稳定序（E-0311 U-Q5 未复现）——产品取稳定序，不声称
//! 复现相等键置换。
//!
//! 句柄门（0／无效／已销毁→静默或 0／`-1`）在桥层；本层对不存在的 id 返回
//! `false`／`None`。显示与本地玩家绑定门的仲裁在 [`super::QuestBoardState`]。

use std::collections::BTreeMap;

/// `CLeaderboard+0x180/+0x184` 缺省色（ctor 直写）。
pub const DEFAULT_COLOR: u32 = 0xFFFF_FFFF;
/// `CLB_UpdateSize@0x6f38e570`：高度计算行上限 `min(count, 0x18)`。
pub const SIZE_ROW_CAP: i32 = 24;
/// `CLB_UpdateSize` 标题显示时附加高度（位型 `0x3d3020c5`）。
pub const TITLE_SHOWN_EXTRA_HEIGHT: f32 = 0.043;
/// `CLB_UpdateSize` 标题隐藏时附加高度（位型 `0x3d0f5c29`）。
pub const TITLE_HIDDEN_EXTRA_HEIGHT: f32 = 0.035;

/// `CLeaderboardWar3`（0x44 B）——JASS 代理层。
#[derive(Debug, Clone, PartialEq)]
pub struct Leaderboard {
    /// `+0x28` displayed（`CLBWar3_Display` 写）。
    pub displayed: bool,
    /// `+0x30` label 缓存（`LeaderboardSetLabel@0x6f1f00d0` 写）。
    pub label: String,
    /// `+0x3c` showLabel 缓存（`LeaderboardSetStyle@0x6f1f0190` 第一 bool 写）。
    pub show_label: Option<bool>,
    /// `CAgent::vt+0x5c` 请求登记旗标（桶 `+0x20`）——`DestroyLeaderboard` 置位。
    pub destroy_requested: bool,
    /// `+0x24` `CLeaderboard*`（懒建门 `0x6f214320`）。
    pub frame: Option<LeaderboardFrame>,
}

impl Leaderboard {
    /// 引擎 vtable（静态摘要 §2）。
    pub const ENGINE_VTABLE: u32 = 0x6F97_0918;
    /// `vt+0x5c` 槽＝`0x6f20ff10`（卸帧＋尾跳基类 `0x6f0385d0`）。
    pub const ENGINE_VT_SLOT_5C: u32 = 0x6F20_FF10;

    /// ctor `0x6f2008b0`：帧未建、未显示、label 空。
    pub fn new() -> Self {
        Leaderboard {
            displayed: false,
            label: String::new(),
            show_label: None,
            destroy_requested: false,
            frame: None,
        }
    }
}

impl Default for Leaderboard {
    fn default() -> Self {
        Self::new()
    }
}

/// `CLeaderboard`（0x198 B）——UI＋数据层（产品只承载数据）。
#[derive(Debug, Clone, PartialEq)]
pub struct LeaderboardFrame {
    /// `LeaderboardTitle(+0x16c)` 显隐位（`LeaderboardSetLabel` 非空→`ShowTitle(1)`、空→
    /// `ShowTitle(0)`；`LeaderboardSetStyle` 第一 bool 亦写）。
    pub title_shown: bool,
    /// `+0x180` 缺省 label 色。
    pub default_label_color: u32,
    /// `+0x184` 缺省 value 色。
    pub default_value_color: u32,
    /// `+0x188` 缺省 showLabel。
    pub default_show_label: bool,
    /// `+0x18c` 缺省 showValue。
    pub default_show_value: bool,
    /// `+0x190` 缺省 showIcon。
    pub default_show_icon: bool,
    /// `+0x194` sizeByItemCount（`LeaderboardSetSizeByItemCount@0x6f1f0160` 写）。
    pub size_by_item_count: i32,
    /// `CLeaderboardList`（`+0x1ec` 链表／`+0x1f0` 计数）——条目按链表序。
    pub items: Vec<LeaderboardItemData>,
    /// 数据 UI native 的标脏位（HUD 线消费后经 [`LeaderboardStore::clear_dirty`] 清）。
    pub dirty: bool,
}

impl LeaderboardFrame {
    /// 引擎 vtable（静态摘要 §2）。
    pub const ENGINE_VTABLE: u32 = 0x6F99_293C;

    /// ctor `0x6f381e50`：双色 `0xffffffff`、三样式位 1、sizeByItemCount 0。
    pub fn new() -> Self {
        LeaderboardFrame {
            title_shown: false,
            default_label_color: DEFAULT_COLOR,
            default_value_color: DEFAULT_COLOR,
            default_show_label: true,
            default_show_value: true,
            default_show_icon: true,
            size_by_item_count: 0,
            items: Vec::new(),
            dirty: false,
        }
    }

    /// `CLB_UpdateSize@0x6f38e570` 的行上限读数：`min(sizeByItemCount, 24)`
    /// （帧高公式本体归 HUD 线）。
    pub fn size_rows_capped(&self) -> i32 {
        self.size_by_item_count.min(SIZE_ROW_CAP)
    }
}

impl Default for LeaderboardFrame {
    fn default() -> Self {
        Self::new()
    }
}

/// `CLeaderboardItemData`（0x70 B）。
#[derive(Debug, Clone, PartialEq)]
pub struct LeaderboardItemData {
    /// `+0x48` label。
    pub label: String,
    /// `+0x54` value（i32）。
    pub value: i32,
    /// `+0x58` showLabel（创建继承 `+0x188`）。
    pub show_label: bool,
    /// `+0x5c` showValue（创建继承 `+0x18c`）。
    pub show_value: bool,
    /// `+0x60` showIcon（**创建恒 0**）。
    pub show_icon: bool,
    /// `+0x64` player slot（`byte[CPlayer+0x30]`）。
    pub player_slot: i32,
    /// `+0x68` label 色（创建取玩家队色）。
    pub label_color: u32,
    /// `+0x6c` value 色（创建取玩家队色）。
    pub value_color: u32,
}

/// 排序键（`CLeaderboardList::SortItems` 的 mode）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortKey {
    /// mode=0：`LeaderboardSortItemsByValue@0x6f1f02a0`。
    Value,
    /// mode=1：`LeaderboardSortItemsByPlayer@0x6f1f0270`。
    Player,
    /// mode=2：`LeaderboardSortItemsByLabel@0x6f1f0240`。
    Label,
}

/// 比较器 `0x6f3b5530`：升序，有符号 32 位差 `a.value - b.value`。
pub fn cmp_value_asc(a: &LeaderboardItemData, b: &LeaderboardItemData) -> i32 {
    a.value.wrapping_sub(b.value)
}

/// 比较器 `0x6f3b5550`：降序＝交换实参 `b.value - a.value`。
pub fn cmp_value_desc(a: &LeaderboardItemData, b: &LeaderboardItemData) -> i32 {
    cmp_value_asc(b, a)
}

/// 比较器 `0x6f3b54f0`：升序 `a.player_slot - b.player_slot`。
pub fn cmp_player_asc(a: &LeaderboardItemData, b: &LeaderboardItemData) -> i32 {
    a.player_slot.wrapping_sub(b.player_slot)
}

/// 比较器 `0x6f3b5510`：降序＝交换实参。
pub fn cmp_player_desc(a: &LeaderboardItemData, b: &LeaderboardItemData) -> i32 {
    cmp_player_asc(b, a)
}

/// 比较器 `0x6f3b54a0`：升序，`Storm.dll!#508`＝`strncmp`（大小写敏感）的符号。
pub fn cmp_label_asc(a: &LeaderboardItemData, b: &LeaderboardItemData) -> i32 {
    strncmp_sign(a.label.as_bytes(), b.label.as_bytes())
}

/// 比较器 `0x6f3b54d0`：降序＝交换实参。
pub fn cmp_label_desc(a: &LeaderboardItemData, b: &LeaderboardItemData) -> i32 {
    cmp_label_asc(b, a)
}

/// `strncmp(s1, s2)` 返回值的符号：逐字节（无符号）比较至首个不等或双 NUL。
/// E-0311 增补一 U-QB-3 定谳：比较器 `0x6f3b54a0` 硬编码 `push 0x7fffffff`（`INT_MAX`）
/// ＝全长比较——产品全长比较与原版一致（QB3-CMP-0..3 真字节全过）。
fn strncmp_sign(a: &[u8], b: &[u8]) -> i32 {
    let n = a.len().max(b.len());
    for i in 0..n {
        let ca = a.get(i).copied().unwrap_or(0);
        let cb = b.get(i).copied().unwrap_or(0);
        if ca != cb {
            return ca as i32 - cb as i32;
        }
    }
    0
}

/// 排行板容器（产品对象表；id＝产品对象身份，JASS 句柄域换算在桥层）。
#[derive(Debug, PartialEq)]
pub struct LeaderboardStore {
    boards: BTreeMap<u32, Leaderboard>,
    next_id: u32,
}

impl Default for LeaderboardStore {
    fn default() -> Self {
        Self::new()
    }
}

impl LeaderboardStore {
    pub fn new() -> Self {
        LeaderboardStore {
            boards: BTreeMap::new(),
            next_id: 1,
        }
    }

    pub fn get(&self, id: u32) -> Option<&Leaderboard> {
        self.boards.get(&id)
    }

    pub fn get_mut(&mut self, id: u32) -> Option<&mut Leaderboard> {
        self.boards.get_mut(&id)
    }

    /// `CreateLeaderboard@0x6f1de310`：分配 `CLeaderboardWar3`（帧延迟至首次懒建）。
    pub fn create(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        self.boards.insert(id, Leaderboard::new());
        id
    }

    pub fn frame(&self, id: u32) -> Option<&LeaderboardFrame> {
        self.boards.get(&id)?.frame.as_ref()
    }

    /// 只读帧访问（不触发懒建；帧未建＝`None`）。
    pub fn frame_mut(&mut self, id: u32) -> Option<&mut LeaderboardFrame> {
        self.boards.get_mut(&id)?.frame.as_mut()
    }

    /// 懒建门 `0x6f214320`：`[proxy+0x24]` 为空则建 `CLeaderboard`（初态隐藏）。
    pub fn ensure_frame(&mut self, id: u32) -> Option<&mut LeaderboardFrame> {
        let b = self.boards.get_mut(&id)?;
        if b.frame.is_none() {
            b.frame = Some(LeaderboardFrame::new());
        }
        b.frame.as_mut()
    }

    /// `CLB_AddItem@0x6f38d370`：分配 `CLeaderboardItemData` 尾插列表；`showIcon` 恒
    /// `false`，`showLabel/showValue` 继承板级缺省，双色＝玩家队色 `0x6f3266a0(slot)`
    /// 的返回值（`team_color` 实参）。
    pub fn add_item(
        &mut self,
        id: u32,
        label: &str,
        value: i32,
        player_slot: i32,
        team_color: u32,
    ) -> bool {
        let Some(frame) = self.ensure_frame(id) else {
            return false;
        };
        frame.items.push(LeaderboardItemData {
            label: label.to_string(),
            value,
            show_label: frame.default_show_label,
            show_value: frame.default_show_value,
            show_icon: false,
            player_slot,
            label_color: team_color,
            value_color: team_color,
        });
        true
    }

    /// `CLBList_GetPlayerIndex@0x6f399350`：顺序扫描链表返回首个 `+0x64==slot` 的
    /// 0-based 下标；未命中＝`Some(-1)`（桥层 null 板亦返 `-1`）。
    pub fn get_player_index(&self, id: u32, player_slot: i32) -> Option<i32> {
        let frame = self.frame(id)?;
        Some(
            frame
                .items
                .iter()
                .position(|it| it.player_slot == player_slot)
                .map_or(-1, |p| p as i32),
        )
    }

    /// `CLBList_RemoveItem@0x6f29ac10`：下标 `<0` 或 `>=count` 静默忽略。
    pub fn remove_item(&mut self, id: u32, index: i32) -> bool {
        let Some(frame) = self.ensure_frame(id) else {
            return false;
        };
        if index < 0 {
            return false;
        }
        let idx = index as usize;
        if idx >= frame.items.len() {
            return false;
        }
        frame.items.remove(idx);
        true
    }

    /// `CLBList_RemovePlayerItem@0x6f3acca0`：`GetPlayerIndex`≠-1 时删该下标。
    pub fn remove_player_item(&mut self, id: u32, player_slot: i32) -> bool {
        match self.get_player_index(id, player_slot) {
            Some(idx) if idx >= 0 => self.remove_item(id, idx),
            _ => false,
        }
    }

    /// `CLBList_Clear@0x6f29ab20`（`LeaderboardClear@0x6f1efd40`）：清空全表置 `count=0`
    /// 并标脏。
    pub fn clear(&mut self, id: u32) -> bool {
        let Some(frame) = self.ensure_frame(id) else {
            return false;
        };
        frame.items.clear();
        frame.dirty = true;
        true
    }

    /// 条目定位（`ensure_frame`＋下标门）；`mark_dirty`＝该 native 的「并标脏」。
    fn item_mut(
        &mut self,
        id: u32,
        index: i32,
        mark_dirty: bool,
    ) -> Option<&mut LeaderboardItemData> {
        let frame = self.ensure_frame(id)?;
        let idx = usize::try_from(index).ok()?;
        let it = frame.items.get_mut(idx)?;
        frame.dirty = mark_dirty;
        Some(it)
    }

    /// `LeaderboardSetItemLabel@0x6f1eff50`：`0x6f1fba20`→写 `+0x48` 并标脏。
    pub fn set_item_label(&mut self, id: u32, index: i32, label: &str) -> bool {
        match self.item_mut(id, index, true) {
            Some(it) => {
                it.label = label.to_string();
                true
            }
            None => false,
        }
    }

    /// `LeaderboardSetItemValue@0x6f1f0040`：写 `+0x54` 并标脏。
    pub fn set_item_value(&mut self, id: u32, index: i32, value: i32) -> bool {
        match self.item_mut(id, index, true) {
            Some(it) => {
                it.value = value;
                true
            }
            None => false,
        }
    }

    /// `LeaderboardSetItemStyle@0x6f1efff0`：依次写 `+0x58/+0x5c/+0x60` 并标脏。
    pub fn set_item_style(
        &mut self,
        id: u32,
        index: i32,
        show_label: bool,
        show_value: bool,
        show_icon: bool,
    ) -> bool {
        match self.item_mut(id, index, true) {
            Some(it) => {
                it.show_label = show_label;
                it.show_value = show_value;
                it.show_icon = show_icon;
                true
            }
            None => false,
        }
    }

    /// `LeaderboardSetItemLabelColor@0x6f1eff90`：ARGB8888（低 8 位截断）→`+0x68`。
    pub fn set_item_label_color(&mut self, id: u32, index: i32, argb: u32) -> bool {
        match self.item_mut(id, index, true) {
            Some(it) => {
                it.label_color = argb;
                true
            }
            None => false,
        }
    }

    /// `LeaderboardSetItemValueColor@0x6f1f0070`：→`+0x6c`。
    pub fn set_item_value_color(&mut self, id: u32, index: i32, argb: u32) -> bool {
        match self.item_mut(id, index, true) {
            Some(it) => {
                it.value_color = argb;
                true
            }
            None => false,
        }
    }

    /// `LeaderboardSetLabel@0x6f1f00d0`：写标题帧＋代理 `+0x30` 缓存；非空串
    /// `ShowTitle(1)`、空串或 null `ShowTitle(0)`。
    pub fn set_label(&mut self, id: u32, label: &str) -> bool {
        let Some(b) = self.boards.get_mut(&id) else {
            return false;
        };
        b.label = label.to_string();
        if let Some(frame) = b.frame.as_mut() {
            frame.title_shown = !label.is_empty();
        }
        true
    }

    /// `LeaderboardSetLabelColor@0x6f1f0100`：写缺省 `+0x180` 并遍历覆写全部现有项
    /// `+0x68`。
    pub fn set_label_color(&mut self, id: u32, argb: u32) -> bool {
        let Some(frame) = self.ensure_frame(id) else {
            return false;
        };
        frame.default_label_color = argb;
        for it in &mut frame.items {
            it.label_color = argb;
        }
        true
    }

    /// `LeaderboardSetValueColor@0x6f1f01e0`：写缺省 `+0x184` 并遍历覆写全部现有项
    /// `+0x6c`。
    pub fn set_value_color(&mut self, id: u32, argb: u32) -> bool {
        let Some(frame) = self.ensure_frame(id) else {
            return false;
        };
        frame.default_value_color = argb;
        for it in &mut frame.items {
            it.value_color = argb;
        }
        true
    }

    /// `LeaderboardSetStyle@0x6f1f0190`：第一 bool 写代理 `+0x3c` 与标题显隐；三 bool
    /// 写缺省 `+0x188/+0x18c/+0x190` 并批量覆写全部现有项。
    pub fn set_style(
        &mut self,
        id: u32,
        show_label: bool,
        show_value: bool,
        show_icon: bool,
    ) -> bool {
        let Some(b) = self.boards.get_mut(&id) else {
            return false;
        };
        b.show_label = Some(show_label);
        if let Some(frame) = b.frame.as_mut() {
            frame.title_shown = show_label;
            frame.default_show_label = show_label;
            frame.default_show_value = show_value;
            frame.default_show_icon = show_icon;
            for it in &mut frame.items {
                it.show_label = show_label;
                it.show_value = show_value;
                it.show_icon = show_icon;
            }
        }
        true
    }

    /// `LeaderboardSetSizeByItemCount@0x6f1f0160`：写 `+0x194`（帧高按
    /// `min(count, 24)` 重算——`0x6f38e570`，像素面归 HUD 线）。
    pub fn set_size_by_item_count(&mut self, id: u32, count: i32) -> bool {
        let Some(frame) = self.ensure_frame(id) else {
            return false;
        };
        frame.size_by_item_count = count;
        true
    }

    /// `CLeaderboardList::SortItems@0x6f3b5260`：按比较器重排条目并标脏。
    pub fn sort_items(&mut self, id: u32, key: SortKey, ascending: bool) -> bool {
        let Some(frame) = self.ensure_frame(id) else {
            return false;
        };
        let cmp: fn(&LeaderboardItemData, &LeaderboardItemData) -> i32 = match (key, ascending) {
            (SortKey::Value, true) => cmp_value_asc,
            (SortKey::Value, false) => cmp_value_desc,
            (SortKey::Player, true) => cmp_player_asc,
            (SortKey::Player, false) => cmp_player_desc,
            (SortKey::Label, true) => cmp_label_asc,
            (SortKey::Label, false) => cmp_label_desc,
        };
        frame.items.sort_by(|a, b| cmp(a, b).cmp(&0));
        frame.dirty = true;
        true
    }

    /// HUD 线消费后的清脏面。
    pub fn clear_dirty(&mut self, id: u32) {
        if let Some(frame) = self.frame_mut(id) {
            frame.dirty = false;
        }
    }
}
