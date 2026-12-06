//! `CListBoxItem` 槽 66 悬停高亮绘制链纯核（E-0334 增补契约 C11；2026-12-06
//! M-TEXT-3 纯消费写码窗，零新取证）。
//!
//! 权威面＝`docs/evidence/e0334.md`「增补（M-TEXT-EV2）」C 节悬停高亮绘制站
//! 与摘要 `evidence/summaries/e0334b-menu-text-ev2-emu.txt` D 节 8 站断言：
//!
//! - 项 slot66＝`FUN_6f0acd20`（对 `CTextFrame::slot66` 0x6f0aa2d0 覆写）：
//!   **基体先行** → 域B 位 0x100 门（`FUN_6f0be380`）→ `FUN_6f0acb10` →
//!   `FUN_6f0be850(kind0)` 惰性取/建高亮子件（`+0x1b0`；新建＝alloc 0x2a4 +
//!   `FUN_6f0a66a0(子, 项, 0, 0x2616)` + `FUN_6f0a6ea0(子, 0x3b83126f)` +
//!   `FUN_6f0bd750` SetAllPoints + 即隐）→ `FUN_6f0a6e70(子, 1)`（子
//!   `+0x170`＝1、标脏 `+0x168`）→ 色选（悬停 `[+0x240]`／非悬停 `[+0x244]`）
//!   经 `FUN_6f0a6e40` 写子件 `+0x28c`（**变值才写**＋标脏）→ 显隐
//!   vt+0xd4/+0xd0（**禁用位 2 ∧ 域B 0x10 时不隐**）；
//! - 域B 0x100 门＝粘滞：`FUN_6f0be300` 置位入粘滞、`FUN_6f0bf320` 只清
//!   cur（0x381→0x281）谓词仍真——运行期经此对不可关（D 节末站）；
//! - 两色写方＝apply[15] `FUN_6f093ef0`（LISTBOXITEM 属性体：TEXT apply[6]
//!   先行＋定义侧色块 def+0x1fc..+0x208 ×255 打包→项 `+0x240`（站
//!   0x6f093f75）；`+0x244` 同体另一支站 0x6f093ff1）——两支逐位链/门/脏站
//!   与 apply[23] 动态供给侧已落 [`crate::fdf::fields::listboxitem_apply`]
//!   （MENU-EV3 §X2/X3，2026-12-06 M-MISC-W2；通道→shl 装配序=显式输入枚举
//!   未自拟；apply 表 idx=FDF 解析域运行期值，不接调用方）——语料菜单两色
//!   恒 0（第二 ctor 清零站 0x6f0ac8b7/c1；四个独立 setter 全档 dword/E9 零
//!   引用＝死体），**可见高亮＝`+0x1f8` 文字色通道**（MenuTextHighlightColor
//!   →菜单 `+0x204`→项 `+0x1f8`，E-0334 事实④/C5 既有承载不变）。
//!
//! 语料两色恒 0 的推论＝高亮子件色 0 ⇒ 不得画工程承载悬停 quad（消费改接
//! 见 [`super::walk`] 与 [`super::widgets::OpenPopupOverlay`]）。

/// 域A 悬停位（0x20；D 节执行台置位站 0x6f0be2d0 形）。
pub const DOM_A_HOVER: u32 = 0x20;
/// 域A 禁用位（位 2；显隐支「禁用位 2 ∧ 域B 0x10 时不隐」）。
pub const DOM_A_DISABLED: u32 = 0x2;
/// 域B 可高亮位（0x100；`FUN_6f0be300` 置位入粘滞）。
pub const DOM_B_HIGHLIGHT_ENABLE: u32 = 0x100;

/// 域B 域（粘滞双态的显式输入形）：`cur`＝运行域（`+0x1cc` 承载观——D 节
/// 0x381→0x281），`set_latched`＝置位粘滞（`FUN_6f0be300` 通道历史；单清
/// 不可关）。谓词 `FUN_6f0be380`＝粘滞 ∨ cur 现值。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DomainB {
    /// 运行域现值（`FUN_6f0bf320` 只清此域）。
    pub cur: u32,
    /// `FUN_6f0be300` 通道置位粘滞（不可关）。
    pub set_latched: bool,
}

impl DomainB {
    /// `FUN_6f0be300` 置位形：入 cur 且 0x100 入粘滞。
    pub fn set(&mut self, bit: u32) {
        self.cur |= bit;
        if bit & DOM_B_HIGHLIGHT_ENABLE != 0 {
            self.set_latched = true;
        }
    }
    /// `FUN_6f0bf320` 清位形：只清 cur——粘滞不动（0x381→0x281 谓词仍真）。
    pub fn clear_cur(&mut self, bit: u32) {
        self.cur &= !bit;
    }
    /// `FUN_6f0be380` 谓词（可高亮门）。
    pub fn highlightable(&self) -> bool {
        self.set_latched || self.cur & DOM_B_HIGHLIGHT_ENABLE != 0
    }
}

impl Default for DomainB {
    fn default() -> Self {
        Self {
            cur: 0,
            set_latched: false,
        }
    }
}

/// 高亮子件承载态（`CHighlightFrame` 0x2a4；显式输入形）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HighlightChild {
    /// 子件 `+0x170`（`FUN_6f0a6e70(子,1)` 写 1）。
    pub flags_170: u32,
    /// 子件色 `+0x28c`（色选通道写站；初建即隐、色＝色选结果）。
    pub color_28c: u32,
    /// 可见位组（`+0xb0`；隐藏判＝`&3 != 0`——D 节 0xd 隐/0xc 显）。
    pub vis_bits: u32,
}

impl HighlightChild {
    /// 惰性新建（`FUN_6f0be850` kind0 建支：ctor 0x2616/`FUN_6f0a6ea0`
    /// 0x3b83126f/SetAllPoints/即隐——D 节站 4 形；色 `+0x28c` 初值＝色选
    /// 前的分配态 0，由本站随后的色选覆盖）。
    pub fn new_lazy() -> Self {
        Self {
            flags_170: 0,
            color_28c: 0,
            vis_bits: 1, // 即隐（+0xb0&3≠0——D 节站 6 b0=0xd 的低位承载）。
        }
    }
    /// 显（vt+0xd4 支）：清 `+0xb0&3`（D 节 0xd→0xc）。
    pub fn show(&mut self) {
        self.vis_bits &= !3;
    }
    /// 隐（vt+0xd0 支）：置 `+0xb0&3`。
    pub fn hide(&mut self) {
        self.vis_bits |= 1;
    }
    /// 隐藏判（`+0xb0&3 != 0`）。
    pub fn is_hidden(&self) -> bool {
        self.vis_bits & 3 != 0
    }
}

/// 项悬停高亮态（项 `+0x240/+0x244` 两色＋域A/域B＋惰性子件的显式输入形）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListBoxItemHiState {
    /// 域A（悬停 0x20／禁用 0x2）。
    pub dom_a: u32,
    /// 域B（可高亮粘滞门）。
    pub dom_b: DomainB,
    /// 高亮条悬停色（`+0x240`；apply[15] 站 0x6f093f75 写方——写体见
    /// `fdf::fields::listboxitem_apply`〔MENU-EV3 §X2〕；语料恒 0）。
    pub color_hover: u32,
    /// 高亮条静置色（`+0x244`；apply[15] 站 0x6f093ff1——写体同上；语料恒 0）。
    pub color_rest: u32,
    /// 惰性高亮子件（`+0x1b0`；首轮 slot66 建）。
    pub child: Option<HighlightChild>,
}

impl ListBoxItemHiState {
    /// 悬停支高亮条色（色选输入：悬停 `[+0x240]`／非悬停 `[+0x244]`）。
    pub fn active_bar_color(&self) -> u32 {
        if self.dom_a & DOM_A_HOVER != 0 {
            self.color_hover
        } else {
            self.color_rest
        }
    }
}

/// 项 slot66 高亮链一轮（`FUN_6f0acd20` 覆写体的纯核面——基体先行＝项文字
/// 面 slot66，产品承载为文字重排、不入本核）。按 C 节站序：
/// 域B 0x100 门（闭→基体后直退）→ 惰性子件 → `FUN_6f0a6e70(子,1)` →
/// 色选（变值才写）→ 显隐（禁用位 2 ∧ 域B 0x10 时不隐）。
pub fn item_slot66_highlight_e0334b(st: &mut ListBoxItemHiState) {
    // 域B 位 0x100 门（FUN_6f0be380 谓词＝粘滞）。
    if !st.dom_b.highlightable() {
        return;
    }
    // 色选输入先行求值：悬停 [+0x240]／非悬停 [+0x244]。
    let want = st.active_bar_color();
    // FUN_6f0be850(kind0) 惰性取/建高亮子件。
    let child = st.child.get_or_insert_with(HighlightChild::new_lazy);
    // FUN_6f0a6e70(子, 1)：子 +0x170=1（标脏 +0x168 承载省——单核无脏表）。
    child.flags_170 = 1;
    // 色选经 FUN_6f0a6e40 写子件 +0x28c（变值才写——D 节站 5/末站复写支同形）。
    if child.color_28c != want {
        child.color_28c = want;
    }
    // 显隐：悬停 → 显（vt+0xd4）；非悬停 → 隐（vt+0xd0），但禁用位 2 ∧
    // 域B 0x10 时不隐（C 节显隐支例外）。
    if st.dom_a & DOM_A_HOVER != 0 {
        child.show();
    } else if !(st.dom_a & DOM_A_DISABLED != 0 && st.dom_b.cur & 0x10 != 0) {
        child.hide();
    }
}

/// ARGB 打包色（`A<<24|R<<16|G<<8|B`——`+0x28c` 通道打包序，E-0334 事实④
/// 末条）→ 渲染 `[r,g,b,a]` 0..1。
pub fn unpack_argb_e0334b(v: u32) -> [f32; 4] {
    [
        ((v >> 16) & 0xFF) as f32 / 255.0,
        ((v >> 8) & 0xFF) as f32 / 255.0,
        (v & 0xFF) as f32 / 255.0,
        ((v >> 24) & 0xFF) as f32 / 255.0,
    ]
}
