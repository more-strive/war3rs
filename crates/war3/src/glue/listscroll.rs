//! 列表滚动泵链最小模型（`glue::listscroll`，E-0277 消费刀·事实④）。
//!
//! 证据（evidence/e0277.md 事实④；E-0169 行帧数组对侧）：
//! - **滚动位置源=滚动条帧（首行算式＝E-0322④ 反向式定谳·Unicorn
//!   Q4-E2..E5 对拍；E-0277④ 旧读「[+0x1f4]→钳制 [0,行数-1]→返回首行」
//!   正向形承继撤销，2026-12-16 MENU-SCROLLROW-W）**：FUN_6f291b10=可见
//!   首行计算体：this+0x238=滚动条帧→帧缺席或 +0xb0 byte&3!=0（隐藏/禁用）
//!   返 0→si=(int)[滚动条帧+0x1f4]（反向 cur，ftol 向零）→si≥总行数归 0→
//!   si>(int)[滚动条帧+0x1f0] 钳至 (int)max→返 (int)max−si（顶 cur==max→
//!   first=0，底 cur==0→first=max=total−visible）。
//! - **行窗口布流=槽71 FUN_6f28e690**（+0x210 脏标/+0x238 滚动条/+0x228
//!   行帧数组/+0x1f0 总行数）：滚动→窗口→行帧定位布流体；槽72=行帧数组
//!   （重）构建体；槽74=FUN_6f28d9c0 行帧工厂入口（E-0169④半闭）。
//! - **选择域状态机**（+0x1e8 侵入链/+0x1ec 计数/+0x1f0 总行/+0x1f4 选中
//!   node/+0x1f8 选中 idx 缓存/-1 无选/+0x1fc 选中脏标）：槽83
//!   FUN_6f29ced0=选中设置体（清 +0x1f4/+0x1f8=-1/+0x1fc/+0x210=1 脏标→
//!   idx∈[0,+0x1f0) 门→链走查到 idx→+0x1f8=idx/+0x1f4=node→param_2≠0 时
//!   FUN_6f28ddb0 通知）；槽82 FUN_6f291c20=惰性解析器（+0x1fc 脏→链走查
//!   计数→+0x1f8=idx→清脏→返 idx）；槽84 FUN_6f291470=行命中测试
//!   （FUN_6f0573d0 坐标→逐行 +0x228[i]：+0xb0&3==0 使能门→FUN_6f0bd460
//!   矩形谓词〔E-0244〕→命中返行号/0xffffffff miss）；槽70 FUN_6f296f30=
//!   行事件转发。
//! - **事件发射对**：FUN_6f28ddb0=选中变更事件（type 6，FUN_6f0566d0(6)→
//!   CEvent::vftable{type 6}→vt+0x10 fire）；FUN_6f28dd60=行点击事件
//!   （type 8，FUN_6f0566d0(8)→staging 全局组 0x6fb68f2c..0x6fb68f44
//!   {type 8,行号,x,y,this}→fire——与 E-0246 弹窗 staging 0x6fb68f00 带邻接）。
//! - **滚动泵链全序（静态面）**：滚轮 case12→FUN_6f05ae90 投递→sink（运行期
//!   注册域=未决②沿留）→滚动条帧 +0x238 位置 float→首行计算→槽71 行窗口
//!   布流+槽72 行帧数组→+0x210 脏标→重绘；命中/选择支=槽84→行号→槽83→
//!   事件 6；行点击=事件 8。
//!
//! 建模边界：滚轮 sink 注册域=未决②（运行期构造，显式输入承载）；行帧
//! 布流的锚布局细节（FUN_6f0bd960）=装载域不建模。

/// 可见首行计算体 VA（FUN_6f291b10）。
pub const FN_FIRST_VISIBLE_ROW: u32 = 0x6f29_1b10;
/// 槽71 行窗口布流体 VA（FUN_6f28e690）。
pub const FN_ROW_WINDOW_LAYOUT: u32 = 0x6f28_e690;
/// 槽83 选中设置体 VA（FUN_6f29ced0）。
pub const FN_SET_SELECTED: u32 = 0x6f29_ced0;
/// 槽82 惰性解析器 VA（FUN_6f291c20）。
pub const FN_LAZY_RESOLVE: u32 = 0x6f29_1c20;
/// 槽84 行命中测试 VA（FUN_6f291470）。
pub const FN_ROW_HIT_TEST: u32 = 0x6f29_1470;
/// 槽70 行事件转发 VA（FUN_6f296f30）。
pub const FN_ROW_EVENT_FORWARD: u32 = 0x6f29_6f30;
/// 选中变更事件发射体 VA（FUN_6f28ddb0；CEvent type 6）。
pub const FN_EMIT_SELECTION_CHANGED: u32 = 0x6f28_ddb0;
/// 行点击事件发射体 VA（FUN_6f28dd60；staging type 8）。
pub const FN_EMIT_ROW_CLICKED: u32 = 0x6f28_dd60;
/// 选中变更事件号（CEvent {type 6}→vt+0x10 fire）。
pub const EVENT_TYPE_SELECTION_CHANGED: u32 = 6;
/// 行点击事件号（staging {type 8,行号,x,y,this}→fire）。
pub const EVENT_TYPE_ROW_CLICKED: u32 = 8;
/// staging 行点击载荷全局组起点（0x6fb68f2c..0x6fb68f44——E-0246 弹窗带邻接）。
pub const ROW_CLICK_STAGING_BASE: u32 = 0x6fb6_8f2c;

/// 可见首行计算（FUN_6f291b10，E-0322④ 反向式定谳·Unicorn Q4-E2..E5 对拍；
/// E-0277④ 正向钳制形旧读承继撤销）：滚动条缺席或 `([sb+0xb0] & 3) != 0`
/// （隐藏/禁用）返 0；否则 `si = (int)cur`（ftol 向零）→`si >= total_rows`
/// 归 0→`si > (int)max` 钳至 `(int)max`→返 `(int)max - si`。反向值域：
/// 顶 `cur == max → first = 0`，底 `cur == 0 → first = max`（槽71 布流写的
/// `total - visible`，即末窗首行）。
pub fn first_visible_row(scrollbar_active: bool, cur: f32, max: f32, total_rows: usize) -> usize {
    if !scrollbar_active {
        return 0;
    }
    let mut si = cur as i32;
    if si >= total_rows as i32 {
        si = 0;
    }
    let max_i = max as i32;
    if si > max_i {
        si = max_i;
    }
    (max_i - si).max(0) as usize
}

/// 行命中测试输入（每行：使能门 +0xb0&3==0 + 矩形〔E-0244 谓词域〕）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HitRow {
    /// 行使能位（+0xb0&3==0 才参与）。
    pub enabled: bool,
    /// 行矩形（x0,y0,x1,y1——FUN_6f0bd460 谓词输入）。
    pub rect: (i32, i32, i32, i32),
}

/// 矩形谓词（FUN_6f0bd460 域——E-0244 在库原语此处内联复核形状：
/// 点在 [x0,x1)×[y0,y1) 内）。
pub fn point_in_rect(x: i32, y: i32, r: (i32, i32, i32, i32)) -> bool {
    x >= r.0 && x < r.2 && y >= r.1 && y < r.3
}

/// 行命中测试（槽84 FUN_6f291470）：逐行使能门→矩形谓词→首个命中行号；
/// 全 miss=None（0xffffffff miss 的 Option 承载）。
pub fn row_hit_test(rows: &[HitRow], x: i32, y: i32) -> Option<usize> {
    rows.iter()
        .position(|r| r.enabled && point_in_rect(x, y, r.rect))
}

/// 选择域状态机（+0x1e8 链/+0x1f4 node/+0x1f8 idx(-1 无选)/+0x1fc 脏标/
/// +0x210 窗口脏标）。链走查以 node 表承载（node=+0x1e8 侵入链元素 id）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SelectionState {
    /// 链节点表（+0x1e8 侵入链——元素 id 即 node；index 即行号）。
    pub chain: Vec<u32>,
    /// 选中 node（+0x1f4；0=无选——链 id 域 0 起时由 len 承载，见
    /// [`SelectionState::selected`]）。
    selected_node: Option<u32>,
    /// 选中 idx 缓存（+0x1f8；-1 无选）。
    selected_idx: i32,
    /// 选中脏标（+0x1fc——惰性解析器清）。
    selected_dirty: bool,
}

impl SelectionState {
    pub fn new(chain: Vec<u32>) -> Self {
        Self {
            chain,
            selected_node: None,
            selected_idx: -1,
            selected_dirty: false,
        }
    }

    /// 当前选中行号（None=-1 无选）。
    pub fn selected(&self) -> Option<usize> {
        (self.selected_idx >= 0).then_some(self.selected_idx as usize)
    }

    /// 选中设置体（槽83 FUN_6f29ced0）：清选域→idx 门 [0,行数)→链走查到
    /// idx→写 node/idx→param_2≠0 时发 type 6 事件。返回 true=设置成功。
    pub fn set_selected(&mut self, idx: usize, notify: bool) -> SetSelectedOutcome {
        // 前置清域（+0x1f4=0/+0x1f8=-1/+0x1fc 脏/+0x210=1）。
        self.selected_node = None;
        self.selected_idx = -1;
        self.selected_dirty = true;
        if idx >= self.chain.len() {
            return SetSelectedOutcome::OutOfRange;
        }
        self.selected_idx = idx as i32;
        self.selected_node = Some(self.chain[idx]);
        if notify {
            return SetSelectedOutcome::SetNotified(EVENT_TYPE_SELECTION_CHANGED);
        }
        SetSelectedOutcome::SetSilent
    }

    /// 惰性解析器（槽82 FUN_6f291c20）：脏→链走查计数→+0x1f8=idx→清脏→
    /// 返 idx（node 不在链=None 保持 -1 语义）。
    pub fn lazy_resolve(&mut self) -> Option<usize> {
        if !self.selected_dirty {
            return self.selected();
        }
        let found = self
            .selected_node
            .and_then(|node| self.chain.iter().position(|&n| n == node));
        self.selected_idx = found.map_or(-1, |i| i as i32);
        self.selected_dirty = false;
        found
    }
}

/// 选中设置结果（含 type 6 通知发射位）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetSelectedOutcome {
    /// idx 越界（门 [0,+0x1f0)）——选域已清。
    OutOfRange,
    /// 设置成功，未通知（param_2==0）。
    SetSilent,
    /// 设置成功并发射 type 6（param_2≠0→FUN_6f28ddb0）。
    SetNotified(u32),
}

/// 行点击事件载荷（staging {type 8,行号,x,y,this}——0x6fb68f2c 带）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RowClickedEvent {
    pub event_type: u32,
    pub row: usize,
    pub x: i32,
    pub y: i32,
    /// this（列表对象——模型域以实例 id 承载）。
    pub list_this: u32,
}

/// 行点击发射（FUN_6f28dd60：staging 组写入→fire；type 8 定谳）。
pub fn emit_row_clicked(row: usize, x: i32, y: i32, list_this: u32) -> RowClickedEvent {
    RowClickedEvent {
        event_type: EVENT_TYPE_ROW_CLICKED,
        row,
        x,
        y,
        list_this,
    }
}

/// 滚动泵链步序（静态面；返回步序列供验收对拍）。滚动值走反向值域 `cur`
/// （E-0322④：顶=max 底=0），首行经 [`first_visible_row`] 反向式计算。
pub fn scroll_pump_seq(
    scrollbar_active: bool,
    cur: f32,
    max: f32,
    total_rows: usize,
) -> Vec<String> {
    let first = first_visible_row(scrollbar_active, cur, max, total_rows);
    vec![
        "wheel-case12".into(),
        "post-FUN_6f05ae90".into(),
        "sink(未决②显式输入)".into(),
        format!("scrollbar-cur={cur}(reverse:top=max)"),
        format!("first-row={first}"),
        "row-window-layout(slot71)".into(),
        "dirty(+0x210=1)".into(),
        "repaint".into(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 首行计算反向式（E-0322④ 定谳·Unicorn T4 向量族）：使能门/ftol/
    /// si≥total 归 0/钳至 (int)max/max−si。
    #[test]
    fn first_row_reverse_form() {
        // total=25、visible=15 → 槽71 布流 max=10；顶 cur==max → first=0。
        assert_eq!(first_visible_row(true, 10.0, 10.0, 25), 0, "顶 cur=max→0");
        // 下滚 3 步 cur=7 → first=3；回滚 1 步 cur=8 → first=2。
        assert_eq!(first_visible_row(true, 7.0, 10.0, 25), 3, "max−cur 反向式");
        assert_eq!(
            first_visible_row(true, 8.0, 10.0, 25),
            2,
            "cur 回加 first 回减"
        );
        // 底 cur==0 → first=max=10（末窗首行=total−visible）。
        assert_eq!(
            first_visible_row(true, 0.0, 10.0, 25),
            10,
            "底 cur=0→first=max"
        );
        // ftol 向零截断：cur=7.9 → si=7 → first=3。
        assert_eq!(first_visible_row(true, 7.9, 10.0, 25), 3, "ftol 向零截断");
        // si>=total 归 0 → first=max（越界防御支）。
        assert_eq!(
            first_visible_row(true, 99.0, 10.0, 25),
            10,
            "si≥total 归 0→max"
        );
        // 滚动条缺席或隐藏/禁用 → 0。
        assert_eq!(first_visible_row(false, 5.0, 10.0, 25), 0, "使能门关=0");
    }

    /// 行命中测试：使能门+矩形谓词+miss。
    #[test]
    fn hit_test_rows() {
        let rows = vec![
            HitRow {
                enabled: true,
                rect: (0, 0, 100, 20),
            },
            HitRow {
                enabled: false,
                rect: (0, 20, 100, 40),
            },
            HitRow {
                enabled: true,
                rect: (0, 40, 100, 60),
            },
        ];
        assert_eq!(row_hit_test(&rows, 50, 10), Some(0));
        assert_eq!(row_hit_test(&rows, 50, 30), None, "行 1 禁用跳过");
        assert_eq!(row_hit_test(&rows, 50, 50), Some(2));
        assert_eq!(row_hit_test(&rows, 200, 10), None, "miss→0xffffffff");
        assert!(point_in_rect(0, 0, (0, 0, 1, 1)));
        assert!(!point_in_rect(1, 0, (0, 0, 1, 1)), "x 半开区间");
    }

    /// 选择域状态机：设置/越界/通知/惰性解析。
    #[test]
    fn selection_state_machine() {
        let mut s = SelectionState::new(vec![11, 22, 33]);
        assert_eq!(s.selected(), None, "-1 无选初值");
        assert_eq!(
            s.set_selected(1, true),
            SetSelectedOutcome::SetNotified(EVENT_TYPE_SELECTION_CHANGED)
        );
        assert_eq!(s.selected(), Some(1));
        assert!(s.selected_dirty, "脏标置位（清域段）");
        assert_eq!(s.lazy_resolve(), Some(1), "惰性解析对齐");
        assert!(!s.selected_dirty);
        assert_eq!(
            s.set_selected(9, false),
            SetSelectedOutcome::OutOfRange,
            "idx 门"
        );
        assert_eq!(s.selected(), None, "越界支已清域");
    }

    /// 行点击 staging 载荷（type 8+四字段）。
    #[test]
    fn row_clicked_payload() {
        let e = emit_row_clicked(2, 120, 44, 0xbee5_0000);
        assert_eq!(e.event_type, EVENT_TYPE_ROW_CLICKED);
        assert_eq!((e.row, e.x, e.y), (2, 120, 44));
        assert_eq!(e.list_this, 0xbee5_0000);
    }

    /// 泵链静态全序形状（反向式钉：max=4−si=2 → first=2）。
    #[test]
    fn pump_seq_shape() {
        let seq = scroll_pump_seq(true, 2.5, 4.0, 8);
        assert_eq!(seq.len(), 8);
        assert_eq!(seq[3], "scrollbar-cur=2.5(reverse:top=max)");
        assert_eq!(seq[4], "first-row=2");
        assert_eq!(seq.first().unwrap(), "wheel-case12");
        assert_eq!(seq.last().unwrap(), "repaint");
    }
}
