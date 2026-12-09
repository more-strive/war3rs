//! 多面板网格容器与代理坐标句柄（E-0311 契约 Q4／Q5 消费；2026-12-02 Q2-W 写码窗）。
//!
//! 引擎对象（`docs/evidence/e0311.md` Q3／静态摘要 §2–§6）：
//! - `CMultiboardWar3`（0x50 B，vt `0x6f970a24`，ctor `0x6f200a20`）：`+0x24`
//!   `CMultiboard*`（首次访问经 `0x6f2143d0` 懒建）、`+0x28` displayed、`+0x2c`
//!   minimized、`+0x38` title、`+0x44` titleColor（`0xffffffff`）、`+0x48` rowCount、
//!   `+0x4c` colCount。
//! - `CMultiboard`（0x1bc B，vt `0x6f99532c`，ctor `0x6f3bf210`）：六项单元格缺省缓存
//!   `+0x16c` defaultValue（""）／`+0x178` defaultColor／`+0x17c/+0x180`
//!   showValue/showIcon（1/1）／`+0x184` defaultIcon（皮肤键 `MultiboardDefaultIcon`
//!   查表值）／`+0x190` defaultWidth（`0.03f`）；`+0x1ac` `CMultiboardList*`
//!   （行链表）、`+0x1b0/+0x1b4` rowCount/colCount、`+0x1b8` minimized。
//! - `CMultiboardItemWar3`（0x30 B，vt `0x6f970ab4`，ctor `0x6f200990`）：`+0x24` 持板
//!   强引用、`+0x28/+0x2c` row/col（ctor 初值 −1）——**不校验越界**。
//! - `CMultiboardRowData`（0x58 B）持 `TSGrowableArray<TRefCntPtr<CMultiboardElementData>>`；
//!   `CMultiboardElementData`（0x34 B，ctor `0x6f3bf360`）：`+0x08` value、`+0x14`
//!   valueColor（`0xffffffff`）、`+0x18/+0x1c` showValue/showIcon（1/1）、`+0x20` icon、
//!   `+0x2c` width（ctor `0.01f`）。
//!
//! **扩缩容精确契约（Q5，`uc_emu32` 真字节实证）**：
//! - `SetRowCount@0x6f3c1f70`：扩容保留旧行旧格，新行按当前 colCount 建格并拷贝**全部
//!   6 项缺省（含 defaultValue）**；缩容＝`for (esi = new; esi < old; ++esi)
//!   list->RemoveItem(esi)` 的**原版递增下标 bug**（删除后链表前移缩长而 esi 仍递增——
//!   `4×1→1×1` 实存残留 `[R0C0, R2C0]`）。本模块默认＝契约 Q5 的「严格对拍模式」如实
//!   复现残留：行链表实存行数可大于逻辑行数（`row_count_field`／代理 `+0x48`），对外
//!   `GetRowCount` 恒返逻辑行数。循环上界＝入口时的 `[mb+0x1b0]` 字段（E-0311 增补一
//!   U-QB-5 定谳：缩容循环上界确读该字段且比较为无符号 `jae`/`jb`；产品同源读
//!   `row_count_field`）。
//! - `SetColumnCount@0x6f3c18f0 → 0x6f3c05b0 → 0x6f3c1ba0`：逐行改列宽——缩容对
//!   `[new..old)` 正常释放尾格（保留 `[0..new)`）；扩容保留 `[0..old)` 旧格，新列拷贝
//!   5 项缺省、**不拷贝 defaultValue**（新格 value 保持空串）。
//! - `Clear@0x6f1f1030`＝`SetRowCount(0)`→`SetColumnCount(0)`。
//! - `CMB_GetElement@0x6f3c0ab0 → 0x6f3c0ae0`：越界（含负下标）返空、查格以**链表实存
//!   行数**为界（残留行可被寻址——探针 `get_cell(i, 0) for i in range(list_cnt)` 实读）。
//!
//! 句柄门（0／无效／已销毁→静默或 0）在桥层；显示／压制／最小化的仲裁在
//! [`super::QuestBoardState`]。`+0x30/+0x34` 两个辅助对象无运行期写方（E-0311 U-Q2），
//! 不建模。

use std::collections::BTreeMap;

/// `CMultiboard ctor` 读皮肤键（`FUN_6f324ad0`）取 defaultIcon——契约 Q4 的缺省字面。
pub const SKIN_KEY_DEFAULT_ICON: &str = "MultiboardDefaultIcon";
/// `CMultiboardElementData+0x2c` ctor 初值（位型 `0x3c23d70a`）。
pub const ELEMENT_CTOR_WIDTH: f32 = 0.01;
/// `CMultiboard+0x190` defaultWidth（位型 `0x3cf5c28f`）。
pub const FRAME_DEFAULT_WIDTH: f32 = 0.03;

/// `CMultiboardWar3`（0x50 B）——JASS 代理层。
#[derive(Debug, Clone, PartialEq)]
pub struct Multiboard {
    /// `+0x28` displayed（`IsMultiboardDisplayed@0x6f1e7f70` 直读）。
    pub displayed: bool,
    /// `+0x2c` minimized（`IsMultiboardMinimized@0x6f1e7f90` 直读）。
    pub minimized: bool,
    /// `+0x38` title（`MultiboardSetTitleText@0x6f1f1450`——桥层已 TRIGSTR 展开；
    /// `MultiboardGetTitleText@0x6f1f1180` 直读）。
    pub title: String,
    /// `+0x44` titleColor（`MultiboardSetTitleTextColor@0x6f1f1480`；ctor `0xffffffff`）。
    pub title_color: u32,
    /// `+0x48` rowCount（`GetRowCount` 直读；`SetRowCount@0x6f1f1430` 写）。
    pub row_count: i32,
    /// `+0x4c` colCount（`GetColumnCount@0x6f1f1080` 直读；`SetColumnCount@0x6f1f11e0` 写）。
    pub col_count: i32,
    /// `CAgent::vt+0x5c` 请求登记旗标（桶 `+0x20`）——`DestroyMultiboard` 置位。
    pub destroy_requested: bool,
    /// `+0x24` `CMultiboard*`（懒建门 `0x6f2143d0`）。
    pub frame: Option<MultiboardFrame>,
}

impl Multiboard {
    /// 引擎 vtable（静态摘要 §2）。
    pub const ENGINE_VTABLE: u32 = 0x6F97_0A24;
    /// `vt+0x5c` 槽＝`0x6f20ff40`（卸帧＋尾跳基类 `0x6f0385d0`）。
    pub const ENGINE_VT_SLOT_5C: u32 = 0x6F20_FF40;

    /// ctor `0x6f200a20`：未显示、未最小化、标题空、标题色 `0xffffffff`、0×0。
    pub fn new() -> Self {
        Multiboard {
            displayed: false,
            minimized: false,
            title: String::new(),
            title_color: 0xFFFF_FFFF,
            row_count: 0,
            col_count: 0,
            destroy_requested: false,
            frame: None,
        }
    }
}

impl Default for Multiboard {
    fn default() -> Self {
        Self::new()
    }
}

/// `CMultiboard`（0x1bc B）——网格数据层（像素面归 HUD 线）。
#[derive(Debug, Clone, PartialEq)]
pub struct MultiboardFrame {
    /// `+0x16c` defaultValue（`MultiboardSetItemsValue@0x6f1f1370` 写）。
    pub default_value: String,
    /// `+0x178` defaultColor（`MultiboardSetItemsValueColor@0x6f1f13a0` 写）。
    pub default_color: u32,
    /// `+0x17c` defaultShowValue（`MultiboardSetItemsStyle@0x6f1f1330` 写）。
    pub default_show_value: bool,
    /// `+0x180` defaultShowIcon。
    pub default_show_icon: bool,
    /// `+0x184` defaultIcon（`MultiboardSetItemsIcon@0x6f1f1300` 写；ctor＝皮肤键查表值）。
    pub default_icon: String,
    /// `+0x190` defaultWidth（`MultiboardSetItemsWidth@0x6f1f1400` 写）。
    pub default_width: f32,
    /// `+0x1ac` `CMultiboardList`：行链表（实存行——缩行残留行亦在内）。
    pub rows: Vec<MultiboardRowData>,
    /// `+0x1b0` rowCount（逻辑行数）。
    pub row_count_field: i32,
    /// `+0x1b4` colCount。
    pub col_count: i32,
    /// `+0x1b8` minimized（`0x1a0387` 写 1／`0x1a0388` 写 0）。
    pub minimized: bool,
    /// 数据 UI native 的标脏位（HUD 线消费后经 [`MultiboardStore::clear_dirty`] 清）。
    pub dirty: bool,
}

impl MultiboardFrame {
    /// 引擎 vtable（静态摘要 §2）。
    pub const ENGINE_VTABLE: u32 = 0x6F99_532C;

    /// ctor `0x6f3bf210`：`defaultIcon`＝皮肤键 `MultiboardDefaultIcon` 的查表值
    /// （`skin_default_icon`），余五项取固定缺省。
    pub fn new(skin_default_icon: &str) -> Self {
        MultiboardFrame {
            default_value: String::new(),
            default_color: 0xFFFF_FFFF,
            default_show_value: true,
            default_show_icon: true,
            default_icon: skin_default_icon.to_string(),
            default_width: FRAME_DEFAULT_WIDTH,
            rows: Vec::new(),
            row_count_field: 0,
            col_count: 0,
            minimized: false,
            dirty: false,
        }
    }
}

/// `CMultiboardRowData`（0x58 B）：一行格（`TSGrowableArray`）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MultiboardRowData {
    pub cells: Vec<MultiboardElementData>,
}

/// `CMultiboardElementData`（0x34 B）。
#[derive(Debug, Clone, PartialEq)]
pub struct MultiboardElementData {
    /// `+0x08` value。
    pub value: String,
    /// `+0x14` valueColor。
    pub value_color: u32,
    /// `+0x18` showValue。
    pub show_value: bool,
    /// `+0x1c` showIcon。
    pub show_icon: bool,
    /// `+0x20` icon。
    pub icon: String,
    /// `+0x2c` width。
    pub width: f32,
}

impl MultiboardElementData {
    /// ctor `0x6f3bf360`：空串、色 `0xffffffff`、双真、宽 `0.01f`。
    pub fn new() -> Self {
        MultiboardElementData {
            value: String::new(),
            value_color: 0xFFFF_FFFF,
            show_value: true,
            show_icon: true,
            icon: String::new(),
            width: ELEMENT_CTOR_WIDTH,
        }
    }

    /// `SetRowCount` 扩容建格：拷贝**全部 6 项**缺省（含 defaultValue）。
    pub fn from_defaults_row(f: &MultiboardFrame) -> Self {
        MultiboardElementData {
            value: f.default_value.clone(),
            value_color: f.default_color,
            show_value: f.default_show_value,
            show_icon: f.default_show_icon,
            icon: f.default_icon.clone(),
            width: f.default_width,
        }
    }

    /// `SetColumnCount` 扩容建格：拷贝 5 项缺省，value 保持空串（不拷 defaultValue）。
    pub fn from_defaults_col(f: &MultiboardFrame) -> Self {
        MultiboardElementData {
            value: String::new(),
            value_color: f.default_color,
            show_value: f.default_show_value,
            show_icon: f.default_show_icon,
            icon: f.default_icon.clone(),
            width: f.default_width,
        }
    }
}

impl Default for MultiboardElementData {
    fn default() -> Self {
        Self::new()
    }
}

/// `CMultiboardItemWar3`（0x30 B）——坐标代理句柄。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MultiboardItem {
    /// `+0x24` 持板强引用（ctor 为空）。
    pub board: Option<u32>,
    /// `+0x28` row（ctor −1）。
    pub row: i32,
    /// `+0x2c` col（ctor −1）。
    pub col: i32,
    /// `CAgent::vt+0x5c` 请求登记旗标（桶 `+0x20`）——`MultiboardReleaseItem@0x6f1f11c0`
    /// 置位（不销毁网格单元）。
    pub destroy_requested: bool,
}

impl MultiboardItem {
    /// 引擎 vtable（静态摘要 §2）。
    pub const ENGINE_VTABLE: u32 = 0x6F97_0AB4;
    /// `vt+0x5c` 槽＝`CAgent::vt+0x5c`（`0x6f0385d0`，继承基表）。
    pub const ENGINE_VT_SLOT_5C: u32 = 0x6F03_85D0;

    /// ctor `0x6f200990`：无板引用、坐标 (−1, −1)。
    pub fn new() -> Self {
        MultiboardItem {
            board: None,
            row: -1,
            col: -1,
            destroy_requested: false,
        }
    }
}

impl Default for MultiboardItem {
    fn default() -> Self {
        Self::new()
    }
}

/// 多面板容器（板表＋代理句柄表；id＝产品对象身份）。
#[derive(Debug, Clone, PartialEq)]
pub struct MultiboardStore {
    boards: BTreeMap<u32, Multiboard>,
    items: BTreeMap<u32, MultiboardItem>,
    next_board_id: u32,
    next_item_id: u32,
    /// 皮肤键 `MultiboardDefaultIcon` 的查表值供给面（引擎＝`FUN_6f324ad0` 读
    /// `war3skins` 注册表；缺省＝契约 Q4 的字面键名）。
    pub skin_default_icon: String,
}

impl Default for MultiboardStore {
    fn default() -> Self {
        Self::new()
    }
}

impl MultiboardStore {
    pub fn new() -> Self {
        MultiboardStore {
            boards: BTreeMap::new(),
            items: BTreeMap::new(),
            next_board_id: 1,
            next_item_id: 1,
            skin_default_icon: SKIN_KEY_DEFAULT_ICON.to_string(),
        }
    }

    /// 皮肤键 `MultiboardDefaultIcon` 查表值供给面（帧构造时读取；已建帧不回写）。
    pub fn set_skin_default_icon(&mut self, value: &str) {
        self.skin_default_icon = value.to_string();
    }

    pub fn get(&self, id: u32) -> Option<&Multiboard> {
        self.boards.get(&id)
    }

    pub fn get_mut(&mut self, id: u32) -> Option<&mut Multiboard> {
        self.boards.get_mut(&id)
    }

    pub fn item(&self, id: u32) -> Option<&MultiboardItem> {
        self.items.get(&id)
    }

    /// `CreateMultiboard@0x6f1de500`：分配 `CMultiboardWar3`（帧延迟至首次懒建）。
    pub fn create(&mut self) -> u32 {
        let id = self.next_board_id;
        self.next_board_id += 1;
        self.boards.insert(id, Multiboard::new());
        id
    }

    pub fn frame(&self, id: u32) -> Option<&MultiboardFrame> {
        self.boards.get(&id)?.frame.as_ref()
    }

    /// 只读帧访问（不触发懒建；帧未建＝`None`）。
    pub fn frame_mut(&mut self, id: u32) -> Option<&mut MultiboardFrame> {
        self.boards.get_mut(&id)?.frame.as_mut()
    }

    /// 懒建门 `0x6f2143d0`：`[proxy+0x24]` 为空则建 `CMultiboard`。
    pub fn ensure_frame(&mut self, id: u32) -> Option<&mut MultiboardFrame> {
        let skin = self.skin_default_icon.clone();
        let b = self.boards.get_mut(&id)?;
        if b.frame.is_none() {
            b.frame = Some(MultiboardFrame::new(&skin));
        }
        b.frame.as_mut()
    }

    /// `MultiboardSetRowCount@0x6f1f1430 → CMultiboard::SetRowCount@0x6f3c1f70`
    /// （契约 Q5；Q7 增补一 U-QB-5/U-QB-10 真字节：缩行上界读 `[mb+0x1b0]` 且比较为
    /// 无符号 `jae`/`jb`——负计数会触发非法大扩容，产品显式限定 `rows >= 0` 并拒绝）。
    /// 写代理 `+0x48` 与帧 `+0x1b0`。
    pub fn set_row_count(&mut self, id: u32, rows: i32) -> bool {
        if rows < 0 {
            return false;
        }
        let Some(b) = self.boards.get_mut(&id) else {
            return false;
        };
        b.row_count = rows;
        let f = b
            .frame
            .get_or_insert_with(|| MultiboardFrame::new(&self.skin_default_icon));
        let old = f.row_count_field;
        if rows > old {
            for _ in old.max(0)..rows {
                let row = MultiboardRowData {
                    cells: (0..f.col_count.max(0))
                        .map(|_| MultiboardElementData::from_defaults_row(f))
                        .collect(),
                };
                f.rows.push(row);
            }
        } else if rows < old {
            // 原版递增下标 bug：`for (esi = new_rows; esi < old_rows; ++esi)
            //   list->RemoveItem(esi);`——每次删除后链表前移缩长而 esi 仍递增。
            let mut esi = rows;
            while esi < old {
                if esi >= 0 {
                    let idx = esi as usize;
                    if idx < f.rows.len() {
                        f.rows.remove(idx);
                    }
                }
                esi = esi.wrapping_add(1);
            }
        }
        f.row_count_field = rows;
        true
    }

    /// `MultiboardSetColumnCount@0x6f1f11e0 → 0x6f3c18f0 → 0x6f3c05b0 → CMBRow_ResizeArr`
    /// `0x6f3c1ba0`：逐行改列宽（契约 Q5）。写代理 `+0x4c` 与帧 `+0x1b4`。
    pub fn set_col_count(&mut self, id: u32, cols: i32) -> bool {
        let Some(b) = self.boards.get_mut(&id) else {
            return false;
        };
        b.col_count = cols;
        let f = b
            .frame
            .get_or_insert_with(|| MultiboardFrame::new(&self.skin_default_icon));
        let old = f.col_count;
        let grown = cols > old;
        let tmpl = MultiboardElementData::from_defaults_col(f);
        for row in &mut f.rows {
            if grown {
                for _ in old.max(0)..cols {
                    row.cells.push(tmpl.clone());
                }
            } else if cols < old {
                row.cells.truncate(cols.max(0) as usize);
            }
        }
        f.col_count = cols;
        true
    }

    /// `MultiboardClear@0x6f1f1030`：`SetRowCount(0)`→`SetColumnCount(0)`。
    pub fn clear(&mut self, id: u32) -> bool {
        let a = self.set_row_count(id, 0);
        let b = self.set_col_count(id, 0);
        a && b
    }

    /// `CMB_GetElement@0x6f3c0ab0 → 0x6f3c0ae0`：以链表实存行数为界查格；越界（含负
    /// 下标）＝`None`。
    pub fn get_element(&self, id: u32, row: i32, col: i32) -> Option<&MultiboardElementData> {
        let f = self.frame(id)?;
        let r = usize::try_from(row).ok()?;
        let c = usize::try_from(col).ok()?;
        f.rows.get(r)?.cells.get(c)
    }

    /// `MultiboardGetItem@0x6f1f10a0`：分配 `CMultiboardItemWar3` 持板强引用＋坐标
    /// ——**不校验 `(row, col)` 越界**。
    pub fn create_item(&mut self, board: u32, row: i32, col: i32) -> Option<u32> {
        if !self.boards.contains_key(&board) {
            return None;
        }
        let id = self.next_item_id;
        self.next_item_id += 1;
        self.items.insert(
            id,
            MultiboardItem {
                board: Some(board),
                row,
                col,
                destroy_requested: false,
            },
        );
        Some(id)
    }

    /// `MultiboardReleaseItem@0x6f1f11c0`：登记代理句柄销毁请求（幂等），不删格。
    pub fn release_item(&mut self, item: u32) -> bool {
        match self.items.get_mut(&item) {
            Some(it) if !it.destroy_requested => {
                it.destroy_requested = true;
                true
            }
            _ => false,
        }
    }

    fn edit_element<O>(
        &mut self,
        id: u32,
        row: i32,
        col: i32,
        edit: impl FnOnce(&mut MultiboardElementData) -> O,
    ) -> Option<O> {
        // 引擎查格前经懒建门 0x6f2143d0（未建帧＝空网格→查格落空）。
        let f = self.ensure_frame(id)?;
        let r = usize::try_from(row).ok()?;
        let c = usize::try_from(col).ok()?;
        let e = f.rows.get_mut(r)?.cells.get_mut(c)?;
        let out = edit(e);
        f.dirty = true;
        Some(out)
    }

    /// `MultiboardSetItemValue@0x6f1f1250` 的查格写（实参已 TRIGSTR 展开）；越界静默。
    pub fn set_element_value(&mut self, id: u32, row: i32, col: i32, text: &str) -> bool {
        self.edit_element(id, row, col, |e| e.value = text.to_string())
            .is_some()
    }

    /// `MultiboardSetItemIcon@0x6f1f1200` 的查格写（实参已 TRIGSTR 展开）。
    pub fn set_element_icon(&mut self, id: u32, row: i32, col: i32, text: &str) -> bool {
        self.edit_element(id, row, col, |e| e.icon = text.to_string())
            .is_some()
    }

    /// `MultiboardSetItemStyle@0x6f1f1230` 的查格写：`+0x18/+0x1c`。
    pub fn set_element_show_value(
        &mut self,
        id: u32,
        row: i32,
        col: i32,
        show_value: bool,
    ) -> bool {
        self.edit_element(id, row, col, |e| e.show_value = show_value)
            .is_some()
    }

    /// `MultiboardSetItemStyle@0x6f1f1230` 的 showIcon 位。
    pub fn set_element_show_icon(&mut self, id: u32, row: i32, col: i32, show_icon: bool) -> bool {
        self.edit_element(id, row, col, |e| e.show_icon = show_icon)
            .is_some()
    }

    /// `MultiboardSetItemValueColor@0x6f1f1280` 的查格写（ARGB 已打包）。
    pub fn set_element_value_color(&mut self, id: u32, row: i32, col: i32, argb: u32) -> bool {
        self.edit_element(id, row, col, |e| e.value_color = argb)
            .is_some()
    }

    /// `MultiboardSetItemWidth@0x6f1f12d0` 的查格写。
    pub fn set_element_width(&mut self, id: u32, row: i32, col: i32, width: f32) -> bool {
        self.edit_element(id, row, col, |e| e.width = width)
            .is_some()
    }

    /// 批量 setter 共核：先更新缺省缓存，再遍历全部现有行×列格覆写（表内无「标脏」）。
    fn edit_all(
        &mut self,
        id: u32,
        defaults: impl FnOnce(&mut MultiboardFrame),
        each: impl Fn(&mut MultiboardElementData),
    ) -> bool {
        let Some(f) = self.ensure_frame(id) else {
            return false;
        };
        defaults(f);
        for row in &mut f.rows {
            for e in &mut row.cells {
                each(e);
            }
        }
        true
    }

    /// `MultiboardSetItemsValue@0x6f1f1370`：更新缺省 `+0x16c` 并覆写全部现有格。
    pub fn set_items_value(&mut self, id: u32, text: &str) -> bool {
        let text = text.to_string();
        self.edit_all(
            id,
            |f| f.default_value = text.clone(),
            |e| e.value = text.clone(),
        )
    }

    /// `MultiboardSetItemsIcon@0x6f1f1300`：更新缺省 `+0x184` 并覆写全部现有格。
    pub fn set_items_icon(&mut self, id: u32, text: &str) -> bool {
        let text = text.to_string();
        self.edit_all(
            id,
            |f| f.default_icon = text.clone(),
            |e| e.icon = text.clone(),
        )
    }

    /// `MultiboardSetItemsValueColor@0x6f1f13a0`：更新缺省 `+0x178` 并覆写全部现有格。
    pub fn set_items_value_color(&mut self, id: u32, argb: u32) -> bool {
        self.edit_all(id, |f| f.default_color = argb, |e| e.value_color = argb)
    }

    /// `MultiboardSetItemsWidth@0x6f1f1400`：更新缺省 `+0x190` 并覆写全部现有格。
    pub fn set_items_width(&mut self, id: u32, width: f32) -> bool {
        self.edit_all(id, |f| f.default_width = width, |e| e.width = width)
    }

    /// `MultiboardSetItemsStyle@0x6f1f1330`：更新缺省 `+0x17c/+0x180` 并覆写全部现有格。
    pub fn set_items_show_value(&mut self, id: u32, show_value: bool) -> bool {
        self.edit_all(
            id,
            |f| f.default_show_value = show_value,
            |e| e.show_value = show_value,
        )
    }

    /// `MultiboardSetItemsStyle@0x6f1f1330` 的 showIcon 位。
    pub fn set_items_show_icon(&mut self, id: u32, show_icon: bool) -> bool {
        self.edit_all(
            id,
            |f| f.default_show_icon = show_icon,
            |e| e.show_icon = show_icon,
        )
    }

    /// `MultiboardSetTitleText@0x6f1f1450`：写代理 `+0x38`（实参已 TRIGSTR 展开）并
    /// 重算布局（布局重算计数在桥层仲裁面）。
    pub fn set_title(&mut self, id: u32, text: &str) -> bool {
        let Some(b) = self.boards.get_mut(&id) else {
            return false;
        };
        b.title = text.to_string();
        true
    }

    /// `MultiboardSetTitleTextColor@0x6f1f1480`：写代理 `+0x44`（ARGB 已打包）。
    pub fn set_title_color(&mut self, id: u32, argb: u32) -> bool {
        let Some(b) = self.boards.get_mut(&id) else {
            return false;
        };
        b.title_color = argb;
        true
    }

    /// 代理句柄→格的可变定位（`MultiboardSetItem*` 查格路径）：经代理 `+0x24` 的板
    /// 引用直取（指针语义，不经句柄门）→懒建门→按坐标查格。越界＝`None`（静默）。
    pub fn item_element_mut(&mut self, item: u32) -> Option<&mut MultiboardElementData> {
        let it = self.items.get(&item)?;
        let board = it.board?;
        let (row, col) = (it.row, it.col);
        self.ensure_frame(board)?;
        let f = self.boards.get_mut(&board)?.frame.as_mut()?;
        let r = usize::try_from(row).ok()?;
        let c = usize::try_from(col).ok()?;
        let e = f.rows.get_mut(r)?.cells.get_mut(c)?;
        f.dirty = true;
        Some(e)
    }

    /// `MultiboardSetItemValue@0x6f1f1250` 代理路径（实参已 TRIGSTR 展开）；越界静默。
    pub fn set_item_value(&mut self, item: u32, text: &str) -> bool {
        self.item_element_mut(item)
            .map(|e| e.value = text.to_string())
            .is_some()
    }

    /// `MultiboardSetItemIcon@0x6f1f1200` 代理路径（实参已 TRIGSTR 展开）。
    pub fn set_item_icon(&mut self, item: u32, text: &str) -> bool {
        self.item_element_mut(item)
            .map(|e| e.icon = text.to_string())
            .is_some()
    }

    /// `MultiboardSetItemStyle@0x6f1f1230`：依次写 `+0x18/+0x1c`。
    pub fn set_item_style(&mut self, item: u32, show_value: bool, show_icon: bool) -> bool {
        self.item_element_mut(item)
            .map(|e| {
                e.show_value = show_value;
                e.show_icon = show_icon;
            })
            .is_some()
    }

    /// `MultiboardSetItemValueColor@0x6f1f1280`：ARGB8888（低 8 位截断）→`+0x14`。
    pub fn set_item_value_color(&mut self, item: u32, argb: u32) -> bool {
        self.item_element_mut(item)
            .map(|e| e.value_color = argb)
            .is_some()
    }

    /// `MultiboardSetItemWidth@0x6f1f12d0`：→`+0x2c`。
    pub fn set_item_width(&mut self, item: u32, width: f32) -> bool {
        self.item_element_mut(item)
            .map(|e| e.width = width)
            .is_some()
    }

    /// HUD 线消费后的清脏面。
    pub fn clear_dirty(&mut self, id: u32) {
        if let Some(frame) = self.frame_mut(id) {
            frame.dirty = false;
        }
    }
}
