//! leaderboard 记账域：UI 排行榜容器——纯 VM 记账，零模拟耦合。
//!
//! 选型（数据驱动，multiboard 姊妹刀）：真图桩册剩余最大 UI 面 ~×1670
//! （第二十二刀后覆盖率 93.5%，本刀收尾 UI 记账族）。与 multiboard 的
//! 关键差异——**有真读回**：GetItemCount / GetPlayerIndex / HasPlayerItem /
//! GetLabelText / IsLeaderboardDisplayed / PlayerGetLeaderboard，语义须
//! 真实记账而非仅写侧吸收。
//!
//! 签名以 1.26 生效版为准（patch_common.j:2075-2112，27 native）。语义
//! 要点：条目 = (label, value, player) 三元组，**列表模型按下标**（AddItem
//! 追加，Set/RemoveItem 按索引、删后移位），另有玩家键侧写（Has/GetIndex/
//! RemovePlayerItem/SortItemsByPlayer）。Blizzard.j 包装实证：裸
//! CreateLeaderboard **不显示**（CreateLeaderboardBJ 显式 Display(true)，
//! 与 multiboard「建即显示由包装层负责」同规）；LeaderboardAddItemBJ
//! (player 在前) 先删同玩家旧条目再入榜——重复入榜去重由包装层负责，
//! 裸 AddItem 允许同玩家多条（玩家键取首条）。
//!
//! **假设而非实证**（记此处待定案，待探针地图定案）：
//! - 下标全 0 基（GetPlayerIndex 与 Set/RemoveItem 同一坐标系）；
//! - GetPlayerIndex 无条目答 **-1**（0 会被误当首条；引擎真值未证）；
//! - 排序稳定（同键保持插入序），值/玩家/标签三键各按 flag 升降；
//!   SortItemsByPlayer 按玩家句柄数值序（= 槽位序，PLAYER_BASE+id）；
//! - Set/RemoveItem 越界空转；Clear 只清条目（标题/色/样式/显示位保留，
//!   与 multiboard Clear 同规）；
//! - PlayerSetLeaderboard 绑 null = 解绑；DestroyLeaderboard 连坐解绑
//!   （防 PlayerGetLeaderboard 读回悬挂句柄）；
//! - 条目默认 show_label/show_value/show_icon = true、色白不透明
//!   （与 multiboard item 默认同档）；
//! - LeaderboardSetSizeByItemCount 纯 UI 记账（无读回）；
//! - 板默认样式四旗标全 true（引擎默认未证，客户端壳接显示时再定案）。

use std::collections::HashMap;
use std::rc::Rc;

use crate::value::{Handle, Value};
use crate::ExecError;

/// RGBA（JASS 侧 0..255 四整数；记账透传，不做区间钳制）
type Color = (i32, i32, i32, i32);
const WHITE: Color = (255, 255, 255, 255);

/// 一行条目：玩家句柄存裸 u32（0 = null 玩家，原样入列表不拒）
#[derive(Debug, Clone)]
struct Item {
    label: Rc<str>,
    value: i32,
    player: u32,
    show_label: bool,
    show_value: bool,
    show_icon: bool,
    label_color: Color,
    value_color: Color,
}

impl Item {
    fn new(label: Rc<str>, value: i32, player: u32) -> Self {
        Self {
            label,
            value,
            player,
            show_label: true,
            show_value: true,
            show_icon: true,
            label_color: WHITE,
            value_color: WHITE,
        }
    }
}

/// 一块排行榜。items 是 Vec——列表模型，下标即索引，遍历序天然确定（§5.5）
#[derive(Debug, Clone)]
struct Board {
    label: Rc<str>,
    label_color: Color,
    value_color: Color,
    show_label: bool,
    show_names: bool,
    show_values: bool,
    show_icons: bool,
    display: bool,
    size_by_count: i32,
    items: Vec<Item>,
}

impl Board {
    fn new() -> Self {
        Self {
            label: "".into(),
            label_color: WHITE,
            value_color: WHITE,
            show_label: true,
            show_names: true,
            show_values: true,
            show_icons: true,
            display: false, // 裸建不显示：CreateLeaderboardBJ 显式 Display 实证
            size_by_count: 0,
            items: Vec::new(),
        }
    }
}

/// leaderboard 句柄表 + 玩家绑定表。HashMap 只按键读写永不遍历（确定性
/// 纪律同 multiboard 域）
pub(crate) struct Leaderboards {
    boards: HashMap<u32, Board>,
    /// 玩家句柄 → 板句柄（PlayerSet/GetLeaderboard；解绑 = 移除）
    player_boards: HashMap<u32, u32>,
}

impl Leaderboards {
    pub(crate) fn new() -> Self {
        Self {
            boards: HashMap::new(),
            player_boards: HashMap::new(),
        }
    }

    /// 销毁整板：板出表，指向它的玩家绑定连坐解绑（假设档见模块注释）
    fn destroy(&mut self, lb: Handle) {
        if self.boards.remove(&lb.0).is_some() {
            self.player_boards.retain(|_, &mut b| b != lb.0);
        }
    }
}

impl Default for Leaderboards {
    fn default() -> Self {
        Self::new()
    }
}

/// 板句柄 → 可变板（悬挂/null → None 空转；具名函数绕开闭包双生命周期）
fn board_mut<'i>(it: &'i mut super::Interp<'_>, h: Handle) -> Option<&'i mut Board> {
    it.leaderboard.boards.get_mut(&h.0)
}

/// 玩家参数 → 裸句柄（null/非柄 → 0）
fn player_key(args: &[Value], i: usize) -> u32 {
    args.get(i).and_then(Value::as_handle).map_or(0, |h| h.0)
}

/// 命中 leaderboard 域 native → Some；None = 不是本域的，交给下一层分发
#[allow(clippy::too_many_lines)]
pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    let handle = |i: usize| args.get(i).and_then(Value::as_handle);
    // 整参直取 Value::Int——as_num() 经 f32 会吞大整数低位（第三十二刀
    // 在 item 域抓到同款，全域批量修正）
    let int = |i: usize| match args.get(i) {
        Some(Value::Int(v)) => *v,
        _ => 0,
    };
    let flag = |i: usize| args.get(i).is_some_and(Value::as_bool);
    let color = |i: usize| (int(i), int(i + 1), int(i + 2), int(i + 3));
    let str_arg = |i: usize| match args.get(i) {
        Some(Value::Str(s)) => Some(Rc::clone(s)),
        _ => None,
    };
    let r = |v: Value| Some(Ok(v));
    match name {
        "CreateLeaderboard" => {
            let h = it.alloc_handle();
            it.leaderboard.boards.insert(h.0, Board::new());
            r(Value::Handle(h))
        }
        "DestroyLeaderboard" => {
            if let Some(h) = handle(0) {
                it.leaderboard.destroy(h);
            }
            r(Value::Null)
        }
        "LeaderboardDisplay" => {
            if let Some(b) = handle(0).and_then(|h| board_mut(it, h)) {
                b.display = flag(1);
            }
            r(Value::Null)
        }
        "IsLeaderboardDisplayed" => r(Value::Bool(
            handle(0)
                .and_then(|h| it.leaderboard.boards.get(&h.0))
                .is_some_and(|b| b.display),
        )),
        "LeaderboardGetItemCount" => r(Value::Int(
            handle(0)
                .and_then(|h| it.leaderboard.boards.get(&h.0))
                .map_or(0, |b| b.items.len() as i32),
        )),
        "LeaderboardSetSizeByItemCount" => {
            if let Some(b) = handle(0).and_then(|h| board_mut(it, h)) {
                b.size_by_count = int(1);
            }
            r(Value::Null)
        }
        // ———— 条目增删：列表追加 / 索引删（删后移位）/ 玩家删（首条）————
        "LeaderboardAddItem" => {
            if let (Some(b), Some(label)) = (handle(0).and_then(|h| board_mut(it, h)), str_arg(1)) {
                let item = Item::new(label, int(2), player_key(args, 3));
                b.items.push(item);
            }
            r(Value::Null)
        }
        "LeaderboardRemoveItem" => {
            if let Some(b) = handle(0).and_then(|h| board_mut(it, h)) {
                let i = int(1);
                if i >= 0 && (i as usize) < b.items.len() {
                    b.items.remove(i as usize);
                }
            }
            r(Value::Null)
        }
        "LeaderboardRemovePlayerItem" => {
            if let Some(b) = handle(0).and_then(|h| board_mut(it, h)) {
                let p = player_key(args, 1);
                if let Some(i) = b.items.iter().position(|it| it.player == p) {
                    b.items.remove(i);
                }
            }
            r(Value::Null)
        }
        "LeaderboardClear" => {
            if let Some(b) = handle(0).and_then(|h| board_mut(it, h)) {
                b.items.clear();
            }
            r(Value::Null)
        }
        // ———— 排序：稳定（同键保持插入序），三键各按 flag 升降 ————
        "LeaderboardSortItemsByValue" => {
            if let Some(b) = handle(0).and_then(|h| board_mut(it, h)) {
                sort_items(&mut b.items, flag(1), |x, y| x.value.cmp(&y.value));
            }
            r(Value::Null)
        }
        "LeaderboardSortItemsByPlayer" => {
            if let Some(b) = handle(0).and_then(|h| board_mut(it, h)) {
                sort_items(&mut b.items, flag(1), |x, y| x.player.cmp(&y.player));
            }
            r(Value::Null)
        }
        "LeaderboardSortItemsByLabel" => {
            if let Some(b) = handle(0).and_then(|h| board_mut(it, h)) {
                sort_items(&mut b.items, flag(1), |x, y| x.label.cmp(&y.label));
            }
            r(Value::Null)
        }
        // ———— 玩家键读回 ————
        "LeaderboardHasPlayerItem" => r(Value::Bool(match handle(0) {
            Some(h) => {
                let p = player_key(args, 1);
                it.leaderboard
                    .boards
                    .get(&h.0)
                    .is_some_and(|b| b.items.iter().any(|it| it.player == p))
            }
            None => false,
        })),
        "LeaderboardGetPlayerIndex" => r(Value::Int(match handle(0) {
            Some(h) => {
                let p = player_key(args, 1);
                it.leaderboard
                    .boards
                    .get(&h.0)
                    .and_then(|b| b.items.iter().position(|it| it.player == p))
                    .map_or(-1, |i| i as i32) // 无条目 -1（假设档见模块注释）
            }
            None => -1,
        })),
        // ———— 标题/色/样式 ————
        "LeaderboardSetLabel" => {
            if let (Some(b), Some(label)) = (handle(0).and_then(|h| board_mut(it, h)), str_arg(1)) {
                b.label = label;
            }
            r(Value::Null)
        }
        "LeaderboardGetLabelText" => r(Value::Str(
            handle(0)
                .and_then(|h| it.leaderboard.boards.get(&h.0))
                .map_or_else(|| "".into(), |b| b.label.clone()),
        )),
        "PlayerSetLeaderboard" => {
            // (player, lb)：绑 null 板 = 解绑
            let p = player_key(args, 0);
            match handle(1) {
                Some(lb) => {
                    it.leaderboard.player_boards.insert(p, lb.0);
                }
                None => {
                    it.leaderboard.player_boards.remove(&p);
                }
            }
            r(Value::Null)
        }
        "PlayerGetLeaderboard" => {
            let p = player_key(args, 0);
            r(it.leaderboard
                .player_boards
                .get(&p)
                .copied()
                .map_or(Value::Null, |h| Value::Handle(Handle(h))))
        }
        "LeaderboardSetLabelColor" => {
            if let Some(b) = handle(0).and_then(|h| board_mut(it, h)) {
                b.label_color = color(1);
            }
            r(Value::Null)
        }
        "LeaderboardSetValueColor" => {
            if let Some(b) = handle(0).and_then(|h| board_mut(it, h)) {
                b.value_color = color(1);
            }
            r(Value::Null)
        }
        "LeaderboardSetStyle" => {
            if let Some(b) = handle(0).and_then(|h| board_mut(it, h)) {
                b.show_label = flag(1);
                b.show_names = flag(2);
                b.show_values = flag(3);
                b.show_icons = flag(4);
            }
            r(Value::Null)
        }
        // ———— 单条目（按索引）：越界空转 ————
        "LeaderboardSetItemValue" => {
            if let Some(b) = handle(0).and_then(|h| board_mut(it, h)) {
                let i = int(1);
                if i >= 0 {
                    if let Some(item) = b.items.get_mut(i as usize) {
                        item.value = int(2);
                    }
                }
            }
            r(Value::Null)
        }
        "LeaderboardSetItemLabel" => {
            if let (Some(b), Some(label)) = (handle(0).and_then(|h| board_mut(it, h)), str_arg(2)) {
                let i = int(1);
                if i >= 0 {
                    if let Some(item) = b.items.get_mut(i as usize) {
                        item.label = label;
                    }
                }
            }
            r(Value::Null)
        }
        "LeaderboardSetItemStyle" => {
            if let Some(b) = handle(0).and_then(|h| board_mut(it, h)) {
                let i = int(1);
                if i >= 0 {
                    if let Some(item) = b.items.get_mut(i as usize) {
                        item.show_label = flag(2);
                        item.show_value = flag(3);
                        item.show_icon = flag(4);
                    }
                }
            }
            r(Value::Null)
        }
        "LeaderboardSetItemLabelColor" => {
            if let Some(b) = handle(0).and_then(|h| board_mut(it, h)) {
                let i = int(1);
                if i >= 0 {
                    if let Some(item) = b.items.get_mut(i as usize) {
                        item.label_color = color(2);
                    }
                }
            }
            r(Value::Null)
        }
        "LeaderboardSetItemValueColor" => {
            if let Some(b) = handle(0).and_then(|h| board_mut(it, h)) {
                let i = int(1);
                if i >= 0 {
                    if let Some(item) = b.items.get_mut(i as usize) {
                        item.value_color = color(2);
                    }
                }
            }
            r(Value::Null)
        }
        _ => None,
    }
}

/// 稳定排序：比较器只产出 Ordering，升降由 flag 翻转（翻转保持稳定性——
/// Rust sort_by 稳定，翻转比较器同键仍是原序相对不变）
fn sort_items(items: &mut [Item], ascending: bool, key: fn(&Item, &Item) -> std::cmp::Ordering) {
    items.sort_by(|x, y| {
        let o = key(x, y);
        if ascending {
            o
        } else {
            o.reverse()
        }
    });
}

#[cfg(test)]
mod tests;
