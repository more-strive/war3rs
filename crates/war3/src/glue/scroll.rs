//! `CListBoxWar3` 反向滚动条、滚轮步进、首可见行与对齐/复位状态机（E-0322 C3）。
//!
//! 证据：E-0322 事实④（Unicorn 真字节对拍 Q4-E1..E5）：
//! - `CListBoxWar3::vt[3]`（`0x6f296640` 跳表 `0x6f2966b0`）：`ev.type == 5` 派发至
//!   `vt[19]`（`+0x4c = 0x6f297b00` 滚轮 handler）；`ev.type == 4` 派发至 `vt+0x118`（双击）；
//! - 反向滚动条值域（`0x6f28ec65..0x6f28e868` ＋ `FUN_6f291b10`）：
//!   `min = 0.0f`、`max = (total - visible) as f32`、`step = 1.0f`（`0x3f800000`）；
//!   顶部 `cur == max`（`first_visible = 0`），底部 `cur == 0.0f`（`first_visible = max`）；
//! - 滚轮 `FUN_6f297b00`：滚动条空或 `(&3) != 0`（隐藏/禁用）返 `false`；
//!   `delta > 0`（上滚）→ `cur + step`，`delta <= 0`（下滚）→ `cur - step`，
//!   经 `FUN_6f0ab3b0` 钳制至 `[min, max]`；
//! - 选中行对齐 `FUN_6f29b710` 与末项置底 `FUN_6f29b7a0`。

/// 滚动条默认步长（`0x6f28ec84`: `[sb+0x1f8] = 0x3f800000 = 1.0f`）。
pub const SCROLL_STEP_DEFAULT: f32 = 1.0;

/// `CListBoxWar3::vt[3]` 跳表 `0x6f2966b0` 事件类型：双击（`vt+0x118`）。
pub const LISTBOX_EVT_DBLCLICK: u32 = 4;

/// `CListBoxWar3::vt[3]` 跳表 `0x6f2966b0` 事件类型：滚轮（`vt+0x4c = 0x6f297b00`）。
pub const LISTBOX_EVT_WHEEL: u32 = 5;

/// `CListBoxWar3` 关联滚动条与窗口状态（E-0322④）。
#[derive(Debug, Clone, PartialEq)]
pub struct ListScrollState {
    /// 滚动条最小值（`+0x1ec`，初值 `0.0f`）。
    pub min: f32,
    /// 滚动条最大值（`+0x1f0`，初值 `1.0f`，行窗更新为 `(total - visible) as f32`）。
    pub max: f32,
    /// 滚动条当前值（`+0x1f4`，反向：顶部=`max`，底部=`0.0f`）。
    pub cur: f32,
    /// 单次滚轮步长（`+0x1f8`，初值 `1.0f`）。
    pub step: f32,
    /// 滚动条是否可见（`([sb+0xb0] & 1) == 0`）。
    pub visible: bool,
    /// 滚动条是否启用（`([sb+0xb0] & 2) == 0`）。
    pub enabled: bool,
    /// 列表总行数（`[list+0x1f0]`）。
    pub total_rows: usize,
    /// 可见行槽数（`[list+0x224]`）。
    pub visible_rows: usize,
    /// 保持滚动位置旗（`[list+0x21c]`，在 `max` 变更时决定是否按增量平移 `cur`）。
    pub preserve_top_on_resize: bool,
}

impl Default for ListScrollState {
    fn default() -> Self {
        Self::new()
    }
}

impl ListScrollState {
    /// 构造初值（`0x6f28ec84..0x6f28ece0`：`min=0, max=1, cur=1, step=1, hidden`）。
    pub fn new() -> Self {
        Self {
            min: 0.0,
            max: 1.0,
            cur: 1.0,
            step: SCROLL_STEP_DEFAULT,
            visible: false,
            enabled: true,
            total_rows: 0,
            visible_rows: 0,
            preserve_top_on_resize: true,
        }
    }

    /// 滚动条是否处于可交互态（`[sb+0xb0] & 3 == 0`：可见且启用）。
    #[inline]
    pub fn is_active(&self) -> bool {
        self.visible && self.enabled
    }

    /// `FUN_6f0ab3b0(val, fire)`：钳制至 `[min, max]` 并写回 `cur`，返回 `(clamped, fired)`。
    pub fn set_value(&mut self, val: f32, fire: bool) -> (f32, bool) {
        let hi_clamped = if val < self.max { val } else { self.max };
        let clamped = if hi_clamped > self.min {
            hi_clamped
        } else {
            self.min
        };
        self.cur = clamped;
        (clamped, fire)
    }

    /// 槽 71 行窗口布流的滚动条同步段（`0x6f28e719..0x6f28e868`；raw e277e
    /// `FUN_6f28e690` L46-L79 全体伪码在档）：按 `(total_rows, visible_rows)`
    /// 更新滚动条显隐与 `max = (total - visible) as f32`。
    /// 引擎真形（2026-12-16 MENU-SYNCW-W 删支对齐消费＝R431 沿留②＋R434
    /// 沿留 L102 子句）：
    /// - hidden 支门＝仅 `total > visible`（raw L48；无 `visible > 0` 守卫，
    ///   `visible == 0` 退化域引擎照样 `max = total`、置位 `cur` 并显示）；
    /// - hide 门＝仅 `!(visible < total)`（raw L61 及其 else L81-86；无
    ///   `visible == 0` 条款——active 且 `visible == 0` 且 `total > visible`
    ///   时引擎走 active 同步支）；
    /// - active 支 max 变更后仅 `[+0x21c]` preserve 平移支（raw L66-L79 无
    ///   `else`）——超域 `cur` 不做写侧钳制，由 `first_visible` 读侧
    ///   `si > (int)max → si = (int)max`（E-0322④）承载。
    pub fn sync_window(&mut self, total_rows: usize, visible_rows: usize) {
        self.total_rows = total_rows;
        self.visible_rows = visible_rows;

        if !self.is_active() {
            if total_rows > visible_rows {
                let new_max = (total_rows - visible_rows) as f32;
                self.max = new_max;
                self.set_value(new_max, false);
                self.visible = true;
            }
            return;
        }

        if total_rows <= visible_rows {
            let top = self.max;
            self.set_value(top, false);
            self.visible = false;
            return;
        }

        let old_max = self.max;
        let new_max = (total_rows - visible_rows) as f32;
        if new_max != old_max {
            self.max = new_max;
            if self.preserve_top_on_resize {
                let shifted = (new_max - old_max) + self.cur;
                let target = if shifted > new_max { new_max } else { shifted };
                self.preserve_top_on_resize = false;
                self.set_value(target, false);
            }
        }
    }

    /// `FUN_6f291b10()`：反向计算首可见行索引 `max - cur`（隐藏/禁用返 `0`）。
    pub fn first_visible(&self) -> usize {
        if !self.is_active() {
            return 0;
        }
        let mut si = self.cur as i32;
        if si >= self.total_rows as i32 {
            si = 0;
        }
        let max_i = self.max as i32;
        if si > max_i {
            si = max_i;
        }
        (max_i - si).max(0) as usize
    }

    /// `FUN_6f297b00(ev)`：滚轮步进。`delta > 0`（上滚）加 `step`；`delta <= 0`（下滚）减 `step`。
    /// 滚动条隐藏或禁用返回 `false` 且不修改 `cur`。
    pub fn handle_wheel(&mut self, delta: i32) -> bool {
        if !self.is_active() {
            return false;
        }
        let target = if delta > 0 {
            self.cur + self.step
        } else {
            self.cur - self.step
        };
        let _ = self.set_value(target, true);
        true
    }

    /// `FUN_6f29b710()`：将滚动窗口对齐至选中行 `selected`（视野内不动）。
    pub fn align_selected(&mut self, selected: usize) {
        if !self.is_active() || self.visible_rows == 0 {
            return;
        }
        let first = self.first_visible();
        if selected < first {
            let target = self.max - selected as f32;
            self.set_value(target, false);
        } else {
            let last_vis = first.saturating_add(self.visible_rows.saturating_sub(1));
            if selected > last_vis {
                let target = self.max - selected as f32 + (self.visible_rows - 1) as f32;
                self.set_value(target, false);
            }
        }
        self.preserve_top_on_resize = false;
    }

    /// `FUN_6f29b7a0()`：选中末项并将滚动条置底（`cur = 0.0f`），返回末项下标或 `None`。
    pub fn scroll_to_bottom_and_select_last(&mut self) -> Option<usize> {
        if self.is_active() {
            self.set_value(0.0, false);
            self.preserve_top_on_resize = false;
        }
        if self.total_rows > 0 {
            Some(self.total_rows - 1)
        } else {
            None
        }
    }

    /// 复位到顶部（切换目录/重载列表后使用）。
    pub fn reset_to_top(&mut self) {
        if self.is_active() {
            let top = self.max;
            self.set_value(top, false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scroll_matches_unicorn_q4_e2_to_e5() {
        let mut s = ListScrollState::new();
        assert!(!s.is_active());
        assert_eq!(s.first_visible(), 0);
        assert!(!s.handle_wheel(-120));

        // 25 rows, 15 visible -> max = 10, cur = 10 (top), first_visible = 0
        s.sync_window(25, 15);
        assert!(s.is_active());
        assert_eq!(s.max, 10.0);
        assert_eq!(s.cur, 10.0);
        assert_eq!(s.first_visible(), 0);

        // Q4-E3: wheel up at top clamps to 10; 3x wheel down -> cur=7, first=3; 1x up -> cur=8, first=2
        assert!(s.handle_wheel(120));
        assert_eq!(s.cur, 10.0);
        for _ in 0..3 {
            assert!(s.handle_wheel(-120));
        }
        assert_eq!(s.cur, 7.0);
        assert_eq!(s.first_visible(), 3);
        assert!(s.handle_wheel(120));
        assert_eq!(s.cur, 8.0);
        assert_eq!(s.first_visible(), 2);

        // disabled gate -> false
        s.enabled = false;
        assert!(!s.handle_wheel(-120));
        assert_eq!(s.first_visible(), 0);
        s.enabled = true;

        // Q4-E4: align selected (cur=6 -> first=4, vis 4..=18)
        s.set_value(6.0, false);
        s.align_selected(10);
        assert_eq!(s.cur, 6.0);
        s.align_selected(2);
        assert_eq!((s.cur, s.first_visible()), (8.0, 2));
        s.align_selected(22);
        assert_eq!((s.cur, s.first_visible()), (2.0, 8));

        // Q4-E5: select last & scroll to bottom
        let last = s.scroll_to_bottom_and_select_last();
        assert_eq!(last, Some(24));
        assert_eq!((s.cur, s.first_visible()), (0.0, 10));
    }

    /// R431 沿留② 删支对齐（2026-12-16 MENU-SYNCW-W）：`sync_window` 两附加支
    /// 按引擎真形撤除（raw e277e `FUN_6f28e690` L46-L79 全体伪码在档）。
    #[test]
    fn sync_window_aligns_engine_true_form() {
        // hidden 支退化域（raw L47-54 门=仅 visible<total，无 visible>0 守卫）：
        // visible==0 时引擎照样 max=total、cur=total、显示——行走查界为
        // visible=0（raw L108 `uVar8 < uVar7`），退化首行值不被行走查消费。
        let mut s = ListScrollState::new();
        s.sync_window(25, 0);
        assert_eq!((s.max, s.cur, s.visible), (25.0, 25.0, true));
        assert_eq!(
            s.first_visible(),
            25,
            "退化域引擎真形（读侧 si>=total→si=0）"
        );

        // hide 门（raw L61 门仅 `visible < total`·else L81-86 无 visible==0
        // 条款＝R434 沿留 L102 子句消费）：active 且 visible==0 且 total>0 时
        // 引擎走 active 同步支而非隐藏——total 增长照常推进 max/cur/保持显示。
        s.sync_window(30, 0);
        assert_eq!(
            (s.max, s.cur, s.visible),
            (30.0, 30.0, true),
            "hide 门无 visible==0 条款（raw L61/L81-86）"
        );

        // active 支 stale cur（raw L66-79 无 else 写侧钳制）：默认态首轮 sync 走
        // hidden 支（→show，preserve 未消费），第二轮 sync 才进 active 平移支
        // （raw L69-77 同形）；preserve 消费后再收缩，引擎不写侧钳 cur，由
        // first_visible 读侧 `si > (int)max → si = (int)max`（E-0322④）钳出。
        let mut s = ListScrollState::new();
        s.sync_window(25, 15);
        assert!(s.is_active());
        s.set_value(9.0, false);
        s.sync_window(22, 15);
        assert_eq!(
            (s.max, s.cur),
            (7.0, 6.0),
            "preserve 平移支（raw L69-77：shifted=(7-10)+9=6）"
        );
        s.sync_window(19, 15);
        assert_eq!(s.max, 4.0);
        assert_eq!(s.cur, 6.0, "引擎真形：max 变更后无 else 写侧钳制");
        assert_eq!(s.first_visible(), 0, "读侧钳制承载（E-0322④）");
    }
}
