//! multiboard 记账域：UI 记分板容器——纯 VM 记账，零模拟耦合。
//!
//! 选型（数据驱动，第二十二刀）：桩册最大墙面——真图动态调用 ~23.1 万次
//! （DotA 记分板每周期全量重写），静态面 MultiboardGetItem/ReleaseItem ×206
//! 对（war3map.j N5I 系列逐格写后即释惯用法）。语义上 item 内容**无读回
//! native**——记账形状先于渲染消费（3.9 客户端壳接显示时喂真值）。
//!
//! 签名以 1.26 生效版为准（patch_common.j:2119-2160，27 native）。与社区
//! 资料常见的出入：**item 无 Create 系列——MultiboardGetItem(mb,row,column)
//! 按位取，0 基**（DotA 包装层 `r-1,c-1` 实证）；**ItemValue 是 string 非
//! integer**（bulk SetItemsValue 与单项 SetItemValue 皆然）。Blizzard.j 包装
//! CreateMultiboardBJ **(cols, rows, title) 列在前**，建板即 Display(true)
//! （生效版 Blizzard.j 实证——记分板「建即显示」由包装层负责，非引擎默认）。
//!
//! **假设而非实证**（记此处待定案，待探针地图定案）：
//! - 裸 CreateMultiboard 行列默认 0×0（包装层总是随即设行列，裸默认无
//!   读回路径可证）；
//! - GetItem 越界（含 0×0 板）答 null；同格 memo 同柄，ReleaseItem 释放
//!   memo 后重取产新柄（DotA 逐写逐释下 memo/新建两模型不可分辨）；
//! - SetRowCount/SetColumnCount 收缩裁界外 item 保界内（含 memo），负数钳 0；
//! - MultiboardClear 只清 item（含 memo），行列计数不动；
//! - bulk Set* 写全部**已物化** item（引擎网格急切物化与否不可观测——无读回）；
//! - DestroyMultiboard 后一切引用空转（与 RemoveLocation/RemoveRect 同规）；
//! - 新 item 显示位默认 show_value/show_icon = true、宽 0、色白不透明
//!   （引擎默认值未证，客户端壳接显示时如有出入再定案）；
//! - MultiboardSuppressDisplay 全局旗标记账（无 getter，写侧不可观测）。

use std::{
    collections::{BTreeMap, HashMap},
    rc::Rc,
};

use crate::value::{Handle, Value};
use crate::ExecError;

/// RGBA（JASS 侧 0..255 四整数；记账透传，不做区间钳制）
type Color = (i32, i32, i32, i32);
const WHITE: Color = (255, 255, 255, 255);

/// 单格：内容写侧不可观测（无读回 native），为客户端壳记全量
#[derive(Debug, Clone)]
struct Item {
    value: Rc<str>,
    icon: Rc<str>,
    width: f32,
    show_value: bool,
    show_icon: bool,
    color: Color,
}

impl Item {
    fn new() -> Self {
        Self {
            value: "".into(),
            icon: "".into(),
            width: 0.0,
            show_value: true,
            show_icon: true,
            color: WHITE,
        }
    }
}

/// 一块记分板。items 按格有序——bulk 写与裁剪的遍历序确定（§5.5）
#[derive(Debug, Clone)]
struct Board {
    title: Rc<str>,
    title_color: Color,
    rows: i32,
    cols: i32,
    display: bool,
    minimize: bool,
    items: BTreeMap<(i32, i32), Item>,
}

impl Board {
    fn new() -> Self {
        Self {
            title: "".into(),
            title_color: WHITE,
            rows: 0,
            cols: 0,
            display: false,
            minimize: false,
            items: BTreeMap::new(),
        }
    }

    fn in_bounds(&self, row: i32, col: i32) -> bool {
        row >= 0 && col >= 0 && row < self.rows && col < self.cols
    }
}

/// multiboard/multiboarditem 句柄表。HashMap 只按键读写永不遍历（确定性
/// 纪律同 hashtable 域）；item 与格的映射三向记账：板内 items 存内容、
/// item_cells 定位写单项、cell_items 做 GetItem memo
pub(crate) struct Multiboards {
    boards: HashMap<u32, Board>,
    /// item 句柄 → (板句柄, row, col)
    item_cells: HashMap<u32, (u32, i32, i32)>,
    /// (板句柄, row, col) → item 句柄（GetItem memo；Release 后重取产新柄）
    cell_items: HashMap<(u32, i32, i32), u32>,
    /// MultiboardSuppressDisplay 旗标（全局，写侧不可观测）
    suppress: bool,
}

impl Multiboards {
    /// 计分板读面（客户端壳，162 刀）：handle 序首个 `display = true` 的板
    /// → `(title, rows, cols, cells [(row, col, text)])`。DotA 的 Tab 榜就是
    /// 这一块；尺寸与文本在此钳制（线格式上界与渲染方共用一套常数）
    pub(crate) fn displayed_view(&self) -> Option<BoardView> {
        let mut keys: Vec<&u32> = self.boards.keys().collect();
        keys.sort_unstable();
        let board = keys
            .into_iter()
            .filter_map(|k| self.boards.get(k))
            .find(|b| b.display)?;
        let cells: Vec<(u8, u8, String)> = board
            .items
            .iter()
            .filter(|(_, it)| !it.value.is_empty())
            .map(|((r, c), it)| {
                (
                    (*r).clamp(0, 255) as u8,
                    (*c).clamp(0, 255) as u8,
                    truncate_chars(&it.value, CELL_TEXT_MAX),
                )
            })
            .collect();
        Some(BoardView {
            title: truncate_chars(&board.title, CELL_TEXT_MAX),
            rows: board.rows.clamp(0, 255) as u8,
            cols: board.cols.clamp(0, 255) as u8,
            cells,
        })
    }
}

/// 单格/标题文本上限（字符数；线格式按 UTF-8 字节另钳）
pub const CELL_TEXT_MAX: usize = 48;

/// 计分板读面数据（客户端壳消费；与线格式同构）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BoardView {
    pub title: String,
    pub rows: u8,
    pub cols: u8,
    pub cells: Vec<(u8, u8, String)>,
}

fn truncate_chars(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}

impl Multiboards {
    pub(crate) fn new() -> Self {
        Self {
            boards: HashMap::new(),
            item_cells: HashMap::new(),
            cell_items: HashMap::new(),
            suppress: false,
        }
    }

    /// 板上物化一格：内容入板、双向 memo 挂钩
    fn materialize(&mut self, board: Handle, item: Handle, row: i32, col: i32) {
        if let Some(b) = self.boards.get_mut(&board.0) {
            b.items.insert((row, col), Item::new());
        }
        self.cell_items.insert((board.0, row, col), item.0);
        self.item_cells.insert(item.0, (board.0, row, col));
    }

    /// 释放一格 item：板内容与双向 memo 同拆
    fn release(&mut self, item: Handle) {
        if let Some((b, row, col)) = self.item_cells.remove(&item.0) {
            self.cell_items.remove(&(b, row, col));
            if let Some(board) = self.boards.get_mut(&b) {
                board.items.remove(&(row, col));
            }
        }
    }

    /// 拆板上全部 memo（销毁/清板共用；板内容由调用方自理）
    fn drop_memos_of(&mut self, board: u32) {
        let dead: Vec<u32> = self
            .cell_items
            .iter()
            .filter(|((b, ..), _)| *b == board)
            .map(|(_, &item)| item)
            .collect();
        self.cell_items.retain(|(b, ..), _| *b != board);
        for item in dead {
            self.item_cells.remove(&item);
        }
    }

    /// 销毁整板：板出表，板上全部 item 与 memo 连坐拆净
    fn destroy(&mut self, board: Handle) {
        if self.boards.remove(&board.0).is_none() {
            return;
        }
        self.drop_memos_of(board.0);
    }

    /// 清板：拆净 item/memo，行列计数与标题/显示位保留（假设档见模块注释）
    fn clear(&mut self, board: Handle) {
        if !self.boards.contains_key(&board.0) {
            return;
        }
        if let Some(b) = self.boards.get_mut(&board.0) {
            b.items.clear();
        }
        self.drop_memos_of(board.0);
    }

    /// 裁界：行列收缩后拆掉界外格（内容 + 双向 memo），界内保留
    fn clip(&mut self, board: Handle) {
        let Some(b) = self.boards.get(&board.0) else {
            return;
        };
        let (rows, cols) = (b.rows, b.cols);
        let mut dropped = Vec::new();
        if let Some(b) = self.boards.get_mut(&board.0) {
            b.items.retain(|&(row, col), _| {
                if row < rows && col < cols {
                    true
                } else {
                    dropped.push((row, col));
                    false
                }
            });
        }
        for (row, col) in dropped {
            if let Some(item) = self.cell_items.remove(&(board.0, row, col)) {
                self.item_cells.remove(&item);
            }
        }
    }
}

impl Default for Multiboards {
    fn default() -> Self {
        Self::new()
    }
}

/// 板句柄 → 可变板（悬挂/null → None 空转；具名函数绕开闭包双生命周期）
fn board_mut<'i>(it: &'i mut super::Interp<'_>, h: Handle) -> Option<&'i mut Board> {
    it.multiboard.boards.get_mut(&h.0)
}

/// 命中 multiboard 域 native → Some；None = 不是本域的，交给下一层分发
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
    let real = |i: usize| args.get(i).map_or(0.0, Value::as_num);
    let flag = |i: usize| args.get(i).is_some_and(Value::as_bool);
    let color = || (int(1), int(2), int(3), int(4));
    let r = |v: Value| Some(Ok(v));
    match name {
        "CreateMultiboard" => {
            let h = it.alloc_handle();
            it.multiboard.boards.insert(h.0, Board::new());
            r(Value::Handle(h))
        }
        "DestroyMultiboard" => {
            if let Some(h) = handle(0) {
                it.multiboard.destroy(h);
            }
            r(Value::Null)
        }
        "MultiboardDisplay" => {
            if let Some(b) = handle(0).and_then(|h| board_mut(it, h)) {
                b.display = flag(1);
            }
            r(Value::Null)
        }
        "IsMultiboardDisplayed" => r(Value::Bool(
            handle(0)
                .and_then(|h| it.multiboard.boards.get(&h.0))
                .is_some_and(|b| b.display),
        )),
        "MultiboardMinimize" => {
            if let Some(b) = handle(0).and_then(|h| board_mut(it, h)) {
                b.minimize = flag(1);
            }
            r(Value::Null)
        }
        "IsMultiboardMinimized" => r(Value::Bool(
            handle(0)
                .and_then(|h| it.multiboard.boards.get(&h.0))
                .is_some_and(|b| b.minimize),
        )),
        "MultiboardClear" => {
            if let Some(h) = handle(0) {
                it.multiboard.clear(h);
            }
            r(Value::Null)
        }
        "MultiboardSetTitleText" => {
            if let (Some(b), Some(Value::Str(s))) =
                (handle(0).and_then(|h| board_mut(it, h)), args.get(1))
            {
                b.title = s.clone();
            }
            r(Value::Null)
        }
        "MultiboardGetTitleText" => r(Value::Str(
            handle(0)
                .and_then(|h| it.multiboard.boards.get(&h.0))
                .map_or_else(|| "".into(), |b| b.title.clone()),
        )),
        "MultiboardSetTitleTextColor" => {
            if let Some(b) = handle(0).and_then(|h| board_mut(it, h)) {
                b.title_color = color();
            }
            r(Value::Null)
        }
        "MultiboardGetRowCount" | "MultiboardGetColumnCount" => {
            let v = handle(0)
                .and_then(|h| it.multiboard.boards.get(&h.0))
                .map_or(0, |b| {
                    if name == "MultiboardGetRowCount" {
                        b.rows
                    } else {
                        b.cols
                    }
                });
            r(Value::Int(v))
        }
        "MultiboardSetRowCount" | "MultiboardSetColumnCount" => {
            if let Some(h) = handle(0) {
                let count = int(1).max(0);
                if let Some(b) = board_mut(it, h) {
                    if name == "MultiboardSetRowCount" {
                        b.rows = count;
                    } else {
                        b.cols = count;
                    }
                }
                it.multiboard.clip(h);
            }
            r(Value::Null)
        }
        // ———— bulk：写板上全部已物化 item（引擎急切物化与否不可观测）————
        "MultiboardSetItemsStyle" => {
            if let Some(b) = handle(0).and_then(|h| board_mut(it, h)) {
                let (sv, si) = (flag(1), flag(2));
                for item in b.items.values_mut() {
                    item.show_value = sv;
                    item.show_icon = si;
                }
            }
            r(Value::Null)
        }
        "MultiboardSetItemsValue" => {
            if let (Some(b), Some(Value::Str(s))) =
                (handle(0).and_then(|h| board_mut(it, h)), args.get(1))
            {
                let v = s.clone();
                for item in b.items.values_mut() {
                    item.value = v.clone();
                }
            }
            r(Value::Null)
        }
        "MultiboardSetItemsValueColor" => {
            if let Some(b) = handle(0).and_then(|h| board_mut(it, h)) {
                let c = color();
                for item in b.items.values_mut() {
                    item.color = c;
                }
            }
            r(Value::Null)
        }
        "MultiboardSetItemsWidth" => {
            if let Some(b) = handle(0).and_then(|h| board_mut(it, h)) {
                let w = real(1);
                for item in b.items.values_mut() {
                    item.width = w;
                }
            }
            r(Value::Null)
        }
        "MultiboardSetItemsIcon" => {
            if let (Some(b), Some(Value::Str(s))) =
                (handle(0).and_then(|h| board_mut(it, h)), args.get(1))
            {
                let v = s.clone();
                for item in b.items.values_mut() {
                    item.icon = v.clone();
                }
            }
            r(Value::Null)
        }
        // ———— 单格：GetItem 0 基、越界/null 板答 null；同格 memo 同柄 ————
        "MultiboardGetItem" => {
            let v = match handle(0) {
                Some(bh) => {
                    let (row, col) = (int(1), int(2));
                    let in_bounds = it
                        .multiboard
                        .boards
                        .get(&bh.0)
                        .is_some_and(|b| b.in_bounds(row, col));
                    if !in_bounds {
                        Value::Null
                    } else if let Some(&item) = it.multiboard.cell_items.get(&(bh.0, row, col)) {
                        Value::Handle(Handle(item))
                    } else {
                        let item = it.alloc_handle();
                        it.multiboard.materialize(bh, item, row, col);
                        Value::Handle(item)
                    }
                }
                None => Value::Null,
            };
            r(v)
        }
        "MultiboardReleaseItem" => {
            if let Some(item) = handle(0) {
                it.multiboard.release(item);
            }
            r(Value::Null)
        }
        "MultiboardSetItemStyle" => {
            if let Some(b) = item_target(it, handle(0)) {
                let (sv, si) = (flag(1), flag(2));
                b.show_value = sv;
                b.show_icon = si;
            }
            r(Value::Null)
        }
        "MultiboardSetItemValue" => {
            if let (Some(b), Some(Value::Str(s))) = (item_target(it, handle(0)), args.get(1)) {
                b.value = s.clone();
            }
            r(Value::Null)
        }
        "MultiboardSetItemValueColor" => {
            if let Some(b) = item_target(it, handle(0)) {
                b.color = color();
            }
            r(Value::Null)
        }
        "MultiboardSetItemWidth" => {
            if let Some(b) = item_target(it, handle(0)) {
                b.width = real(1);
            }
            r(Value::Null)
        }
        "MultiboardSetItemIcon" => {
            if let (Some(b), Some(Value::Str(s))) = (item_target(it, handle(0)), args.get(1)) {
                b.icon = s.clone();
            }
            r(Value::Null)
        }
        "MultiboardSuppressDisplay" => {
            it.multiboard.suppress = flag(0);
            r(Value::Null)
        }
        _ => None,
    }
}

/// item 句柄 → 所在板的格内容（悬挂/未知句柄 → None 空转）
fn item_target<'a>(it: &'a mut super::Interp<'_>, item: Option<Handle>) -> Option<&'a mut Item> {
    let (board, row, col) = it.multiboard.item_cells.get(&item?.0).copied()?;
    it.multiboard
        .boards
        .get_mut(&board)?
        .items
        .get_mut(&(row, col))
}

#[cfg(test)]
mod tests;
