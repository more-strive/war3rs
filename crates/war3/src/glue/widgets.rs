//! 通用表单控件状态机与原版计算原语（E-0315 契约 C2–C5 消费刀，2026-12-02 M15）。
//!
//! 覆盖全部已证表单控件（纯消费零新取证，全部与 `probe_e0315_options_widgets_emu.py`
//! 64/64 Unicorn 真字节对拍逐位一致）：
//! - **C2 `CCheckBox`**（`0x6f95b884`）：域 A `+0x1d4` 启用位 `0x01`/勾选位 `0x20`、
//!   `slot59` 翻转、`slot66` 勾选高亮切换与 `FUN_6f0ac320` 派发 `0x400c0064`；
//! - **C3 `CSlider`**（`0x6f95b468`）：`+0x1e4` 方向、`+0x1ec..1f8` min/max/val/step、
//!   域 B `+0x1cc` 步进门 `0x200`、`vt[69]` Thumb 偏移、`FUN_6f0ab440` 坐标反算＋
//!   round-half-away-from-zero 步进量化＋钳制与 `0x40100064` 通知；
//! - **C4 `CPopupMenu` + `CMenu`**（`0x6f95c358`）：`OpenMenu`/`CloseMenu`/`AddItem`/
//!   `SelectItem`、`CMenu::Layout` (`0x6f0b3430`) 几何公式、`0x40130064` 通知与
//!   `FUN_6f29be20` 显示模式匹配（勘正 E-0289 事实④⑤）；
//! - **C5 `CEditBox` + `COptionsConfirmDialog`**：`UpdateTextInset` (`0x6f0ae8e0`)
//!   内缩偏移、`SetMaxChars` (`0x6f0b05f0`) 编辑操作与 `FUN_6f29e790`/`FUN_6f29f580`
//!   全屏暗幕＋15s/1.0s 倒计时确认/回滚状态机。

/// `CCheckBox` 域 A 启用位（`+0x1d4 bit0`，E-0315 事实②）。
pub const CTRL_DOMAIN_A_ENABLED: u32 = 0x01;
/// `CCheckBox` 域 A 勾选位（`+0x1d4 bit5`，E-0315 事实②）。
pub const CTRL_DOMAIN_A_CHECKED: u32 = 0x20;
/// `CSlider` 域 B 关闭步进量化位（`+0x1cc bit9`，E-0315 事实③）。
pub const CTRL_DOMAIN_B_NO_STEP: u32 = 0x200;

/// `CCheckBox::FireCheckBoxChangeEvent` (`FUN_6f0ac320`) 类别键（E-0315 事实②）。
pub const EVENT_CHECKBOX_CHANGED: u32 = 0x400c_0064;
/// `CSlider::FireValueChanged` (`FUN_6f0ab060`) 类别键（E-0315 事实③）。
pub const EVENT_SLIDER_CHANGED: u32 = 0x4010_0064;
/// `CPopupMenu::FireSelectionChanged` (`FUN_6f0b3bd0`) 类别键（E-0315 事实④）。
pub const EVENT_MENU_SELECTION_CHANGED: u32 = 0x4013_0064;

/// `CEditBox` IME 指示右边界留白（`[0x6f95be18] = 0.005f`，E-0315 事实⑤）。
pub const EDITBOX_IME_RIGHT_GAP: f32 = f32::from_bits(0x3ba3_d70a);
/// `CEditBox` 光标闪烁周期（秒）——ctor `FUN_6f0ae290@0x6f0ae3a4`
/// `mov [this+0x240], 0x3f000000`（槽 11 `FUN_6f0afbe0` 每满一周期翻转一次光标帧显隐）。
pub const EDITBOX_CARET_BLINK_PERIOD_SECS: f32 = f32::from_bits(0x3f00_0000);
/// `CEditBox` 主文字帧 `+0x254` 的文字旗标块（E-0334 事实①(b)：含位 `0x3008`＝
/// IGNORECOLORCODES `0x1000`｜IGNORENEWLINES `0x2000`｜FIXEDSIZE `0x8`，E-0111③ 八名表）。
pub const EDITBOX_TEXT_FONT_FLAGS: u32 = 0x3008;
/// 槽 66 测光标前缀宽的旗标实参 `0xC000`（E-0334 事实①/C3；经 `FUN_6f17e9c0` 重映射＝
/// 禁色＋禁行断 ⇒ 色码/行断码按字面 `|` 计宽）——FDF 位域＝IGNORECOLORCODES｜IGNORENEWLINES。
pub const EDITBOX_PREFIX_MEASURE_FLAGS: u32 = 0x3000;
/// 无模板裸根（父链全 0）编辑框/无名帧的全局缺省槽 0 字号（UI 域 y 单位）：
/// `DAT_6f96439c[0] × 0.6 = 0.012f`（位型 `0x3c449ba6`，[`crate::font::SLOT_EFFECTIVE_SCALE`]）。
///
/// **MENU-EV9 §A 精化**：仅在无 `StandardFrameTemplate` 且无代码 `SetFont` 的裸根链
/// （如 `CTitle`）生效；继承 `StandardFrameTemplate` 的本地屏根（屏 3 `GamePortEditBox` /
/// 屏 8 `PlayerNameEditBox` 等 11 屏）出字走屏根分支 2 量化回算高（Y=600 `0x3c75c290` / 15px，
/// Y=768 `0x3c733334` / 19px），屏 11 `ChatEditBox` 走 `FUN_6f2a1f40` ＋
/// `FontHeights\ChatroomChatEditBox = 0.015`。见 [`crate::font::screen_root_chain`]。
pub const EDITBOX_TEXT_FONT_HEIGHT_UI: f32 = crate::font::SLOT_EFFECTIVE_SCALE;

/// `COptionsConfirmDialog` 暗幕 ARGB 颜色（`FUN_6f29e790@0x6f29e82f = 0xaa000000`，E-0315 事实⑤）。
pub const OPTIONS_CONFIRM_SCRIM_ARGB: u32 = 0xaa00_0000;
/// `COptionsConfirmDialog` 倒计时初值秒数（`FUN_6f29f580@0x6f29f58c = 0xf`，E-0315 事实⑤）。
pub const OPTIONS_CONFIRM_COUNTDOWN_SECS: u32 = 15;
/// `COptionsConfirmDialog` 重复计时器周期秒数（`FUN_6f29f580@0x6f29f5b2 = 1.0f`，E-0315 事实⑤）。
pub const OPTIONS_CONFIRM_TICK_SECS: f64 = 1.0;
/// `OptionsMenu::slot3` 分辨率确认 case（`0x17` → `FUN_6f2960d0`，E-0315 事实⑤）。
pub const OPTIONS_CASE_CONFIRM_OK: u32 = 0x17;
/// `OptionsMenu::slot3` 分辨率取消/超时回滚 case（`0x18` → `FUN_6f296100`，E-0315 事实⑤）。
pub const OPTIONS_CASE_CONFIRM_CANCEL: u32 = 0x18;

// ─────────────────────────
// C2: CCheckBox
// ─────────────────────────

/// `CCheckBox::slot66` (`0x6f0ac700`) 勾选高亮视觉状态（E-0315 事实②）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckHighlightMode {
    /// 未勾选：两个勾选高亮子帧全隐藏。
    None,
    /// 启用且已勾选：显示 `CheckBoxCheckHighlight (+0x1e4)`、隐藏禁用高亮。
    Normal,
    /// 禁用且已勾选：显示 `CheckBoxDisabledCheckHighlight (+0x1e8)`、隐藏常态高亮。
    Disabled,
}

/// `CCheckBox` 变更事件（`FUN_6f0ac320` → `0x400c0064`，payload = `0/1`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckBoxChangeEvent {
    pub key: u32,
    pub checked: bool,
}

/// `CCheckBox` 运行期状态机（E-0315 契约 C2）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckBoxState {
    pub domain_a: u32,
}

impl Default for CheckBoxState {
    fn default() -> Self {
        Self::new(true, false)
    }
}

impl CheckBoxState {
    pub fn new(enabled: bool, checked: bool) -> Self {
        let mut a = 0u32;
        if enabled {
            a |= CTRL_DOMAIN_A_ENABLED;
        }
        if checked {
            a |= CTRL_DOMAIN_A_CHECKED;
        }
        Self { domain_a: a }
    }

    pub fn is_enabled(&self) -> bool {
        (self.domain_a & CTRL_DOMAIN_A_ENABLED) != 0
    }

    pub fn is_checked(&self) -> bool {
        (self.domain_a & CTRL_DOMAIN_A_CHECKED) != 0
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        if enabled {
            self.domain_a |= CTRL_DOMAIN_A_ENABLED;
        } else {
            self.domain_a &= !CTRL_DOMAIN_A_ENABLED;
        }
    }

    /// 设勾选态（仅在状态变化时返回变更事件，对齐 `FUN_6f295030` 翻转门，E-0289⑤/E-0315②）。
    pub fn set_checked(&mut self, checked: bool) -> Option<CheckBoxChangeEvent> {
        if self.is_checked() == checked {
            return None;
        }
        if checked {
            self.domain_a |= CTRL_DOMAIN_A_CHECKED;
        } else {
            self.domain_a &= !CTRL_DOMAIN_A_CHECKED;
        }
        Some(CheckBoxChangeEvent {
            key: EVENT_CHECKBOX_CHANGED,
            checked,
        })
    }

    /// `CCheckBox::slot59` (`0x6f0ac4b0`) 点击翻转（禁用态外部已被槽 14 基座门拦截）。
    pub fn click_toggle(&mut self) -> Option<CheckBoxChangeEvent> {
        if !self.is_enabled() {
            return None;
        }
        let next = !self.is_checked();
        self.set_checked(next)
    }

    /// `CCheckBox::slot66` (`0x6f0ac700`) 勾选高亮视觉真值表。
    pub fn visible_highlight(&self) -> CheckHighlightMode {
        if !self.is_checked() {
            CheckHighlightMode::None
        } else if self.is_enabled() {
            CheckHighlightMode::Normal
        } else {
            CheckHighlightMode::Disabled
        }
    }
}

// ─────────────────────────
// C3: CSlider
// ─────────────────────────

/// `CSlider` 方向（`+0x1e4`：`0` 水平 / `1` 垂直，E-0315 事实③）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SliderLayout {
    Horizontal,
    Vertical,
}

/// `CSlider` 值变更通知（`FUN_6f0ab060` → `0x40100064`，payload = `f32`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SliderChangeEvent {
    pub key: u32,
    pub value: f32,
}

/// `CSlider` 运行期状态机（E-0315 契约 C3）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SliderState {
    pub layout: SliderLayout,
    pub min: f32,
    pub max: f32,
    pub value: f32,
    pub step_size: f32,
    /// `true` 表示域 B `+0x1cc` 的 `0x200` 位为 0（启用步进量化）；`false` 表示连续滑条。
    pub stepped: bool,
}

impl Default for SliderState {
    fn default() -> Self {
        Self {
            layout: SliderLayout::Horizontal,
            min: 0.0,
            max: 1.0,
            value: 0.0,
            step_size: 0.01,
            stepped: false,
        }
    }
}

impl SliderState {
    /// 设置 `SliderStepSize`（`apply[11]@0x6f093b6a`：取 `abs` 并清域 B `0x200` 启用步进）。
    pub fn set_step_size(&mut self, step: f32) {
        self.step_size = step.abs();
        self.stepped = true;
    }

    /// `CSlider::SetValue` (`0x6f0ab3b0`)：钳制到 `[min, max]`，按 `fire` 返回通知。
    pub fn set_value(&mut self, raw: f32, fire: bool) -> Option<SliderChangeEvent> {
        let clamped = raw.clamp(self.min, self.max);
        self.value = clamped;
        fire.then_some(SliderChangeEvent {
            key: EVENT_SLIDER_CHANGED,
            value: clamped,
        })
    }

    /// `CSlider::vt[69]` (`0x6f0ab140`) Thumb 锚点偏移（水平相对 LEFT，垂直相对 BOTTOM）。
    pub fn thumb_offset(&self, slider_len: f32, thumb_len: f32) -> f32 {
        let span = self.max - self.min;
        let t = if span > 0.0 {
            (self.value - self.min) / span
        } else {
            0.0
        };
        (slider_len - thumb_len) * t
    }

    /// `CSlider::slot68` (`0x6f0ab090`) 坐标 → 归一化轨道比值。
    pub fn coord_to_ratio(&self, coord: f32, origin: f32, slider_len: f32, thumb_len: f32) -> f32 {
        let track = slider_len - thumb_len;
        (coord - origin) / track
    }

    /// `CSlider::SetValueFromCoord` (`0x6f0ab440`) 精确转录：
    /// `ratio → raw → (optional round-half-away-from-zero step) → clamp → 0x40100064`。
    pub fn set_value_from_coord(
        &mut self,
        coord: f32,
        origin: f32,
        slider_len: f32,
        thumb_len: f32,
    ) -> SliderChangeEvent {
        let ratio = self.coord_to_ratio(coord, origin, slider_len, thumb_len);
        let span = (self.max - self.min).max(0.0);
        let mut val = self.min + span * ratio;
        if self.stepped && self.step_size > 0.0 {
            let q = val / self.step_size;
            let n: i32 = if q > 0.0 {
                (q + 0.5).trunc() as i32
            } else {
                -((0.5 - q).trunc() as i32)
            };
            val = (n as f32) * self.step_size;
        }
        if val < self.min {
            val = self.min;
        }
        if val > self.max {
            val = self.max;
        }
        self.value = val;
        SliderChangeEvent {
            key: EVENT_SLIDER_CHANGED,
            value: val,
        }
    }
}

// ─────────────────────────
// C4: CPopupMenu + CMenu + DisplayMode Match
// ─────────────────────────

/// `CPopupMenu` 选中项变更通知（`FUN_6f0b3bd0` → `0x40130064`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuSelectionChangedEvent {
    pub key: u32,
    pub index: usize,
}

/// `CMenu::Layout` (`0x6f0b3430`) 单项锚点几何。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MenuItemLayout {
    pub index: usize,
    /// `bottom_up==false` 为 `(0, 2)` (TOPLEFT/TOPRIGHT)；`true` 为 `(6, 8)` (BOTTOMLEFT/BOTTOMRIGHT)。
    pub anchor_left: usize,
    pub anchor_right: usize,
    pub offset_x: f32,
    pub offset_y: f32,
    pub height: f32,
}

/// `CMenu::Layout` (`0x6f0b3430`) 计算出的菜单与逐项几何。
#[derive(Debug, Clone, PartialEq)]
pub struct MenuLayout {
    pub width: f32,
    pub height: f32,
    pub items: Vec<MenuItemLayout>,
}

/// `CPopupMenu` + 内嵌 `CMenu` 运行期状态机（E-0315 契约 C4；项字号/高亮色面＝
/// E-0334 事实④／C5，2026-12-05 M-TEXT-2）。
#[derive(Debug, Clone, PartialEq)]
pub struct PopupMenuState {
    pub items: Vec<String>,
    pub selected: Option<usize>,
    pub open: bool,
    pub hover_index: Option<usize>,
    pub item_height: f32,
    pub border: f32,
    pub min_width: f32,
    pub bottom_up: bool,
    pub button_inset: f32,
    pub enabled: bool,
    /// 项字号（`MenuFontHeight` → `FUN_6f0b3740`：`+0x208`＝值并对既有各项
    /// `FUN_6f09cea0`；之后新增项 ctor 即取该字号）。0＝未设 ⇒ 项字号 0（柄 0
    /// ⇒ 走 C6 父链）——E-0334 事实④。
    pub item_font_height: f32,
    /// 项高亮色（`MenuTextHighlightColor` → `A<<24|R<<16|G<<8|B` →
    /// `FUN_6f0b3790`：`+0x204` 并对既有各项 `FUN_6f0aa280` 高亮色 `+0x1f8`）。
    /// ctor 缺省＝`[0x6fb663d4]`＝0xFFFFFFFF（白）；FDF 分量序 R G B [A]（缺省
    /// A=1.0，仅 3 值不再 consume——`FUN_6f08be70`）。语料模板
    /// `0.99 0.827 0.0705 1.0` ⇒ `0xFFFCD211`。E-0334 事实④ apply[21] 位 2。
    pub highlight_argb: u32,
}

impl Default for PopupMenuState {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            selected: None,
            open: false,
            hover_index: None,
            item_height: 0.016,
            border: 0.009,
            min_width: 0.0,
            bottom_up: false,
            button_inset: 0.0,
            enabled: true,
            item_font_height: 0.0,
            highlight_argb: 0xFFFF_FFFF,
        }
    }
}

/// 展开菜单项文字面（`CListBoxItem`——项帧自身即文字帧，vtable `0x6f95b9dc`
/// 槽 31/32/33＝`CTextFrame` 族覆写，对齐/色/旗标直接写在项帧上、无内层文字
/// 帧；E-0334 事实④／C5）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ListBoxItemFace {
    /// JustV＝1（MIDDLE）。
    pub just_v: u32,
    /// JustH＝0（LEFT）。
    pub just_h: u32,
    /// 主色＝ctor 白（`FUN_6f0b3000` 对项写 ctor 白）。
    pub color_argb: u32,
    /// 高亮色＝菜单 `+0x204`。
    pub highlight_argb: u32,
    /// 项字号＝菜单 `+0x208`；`None`＝≤0 ⇒ 柄 0 走 C6 父链。
    pub font_height_ui: Option<f32>,
}

impl PopupMenuState {
    /// `CPopupMenu::AddItem` (`0x6f0b3af0`)：首项入表自动置选中 `0`。静态
    /// `MenuItem` 全 n＝−2 ⇒ 文件序尾插（[`Self::add_item_at`] −2 支）。
    pub fn add_item(&mut self, text: impl Into<String>) -> usize {
        self.add_item_at(text, -2)
    }

    /// `AddItem` 第三参 n 的位置规则（E-0334 事实④ `0x6f0b3082` 字节
    /// `8B7D0C477906`＝`mov edi,[ebp+0xc]; inc edi; jns`）：n≥−1 → 位置＝n＋1
    /// （−1＝头插、0＝第 2 位）；n≤−2 → 位置＝count（尾插，`+0x24`＝count＋1）。
    /// 搬移不更新既有项 `+0x24`（产品 items 表无该序号字段，注记承载）。
    pub fn add_item_at(&mut self, text: impl Into<String>, n: i32) -> usize {
        let text = text.into();
        let idx = if n >= -1 {
            (n + 1).max(0) as usize
        } else {
            self.items.len()
        };
        let idx = idx.min(self.items.len());
        self.items.insert(idx, text);
        if self.items.len() == 1 {
            self.selected = Some(0);
        }
        idx
    }

    /// 项文字面（C5：JustV 1／JustH 0／主色 ctor 白／高亮色＝菜单 `+0x204`／
    /// 项字号＝菜单 `+0x208`、≤0 ⇒ 父链）。项矩形＝`CMenu::Layout`
    /// （[`Self::layout_menu`]，E-0315④ 既有承载）。项内逐项内缩写方未取证
    /// （E-0334 未决②，不下负结论）——本面不含内缩。
    pub fn listbox_item_face(&self) -> ListBoxItemFace {
        ListBoxItemFace {
            just_v: 1,
            just_h: 0,
            color_argb: 0xFFFF_FFFF,
            highlight_argb: self.highlight_argb,
            font_height_ui: if self.item_font_height > 0.0 {
                Some(self.item_font_height)
            } else {
                None
            },
        }
    }

    /// 内嵌 `CMenu` 节点的 FDF 模板样式读站（单源：Options 屏下拉与屏 11 `PlayerSlot`
    /// 三族 `CPopupMenu` 共用）。E-0315 事实④ `apply[21]`：`MenuItemHeight`→`+0x1fc`、
    /// `MenuBorder`→`+0x200`；E-0334 事实④：`MenuFontHeight`→`FUN_6f0b3740`（`+0x208`；
    /// 0＝未设走父链）、`MenuTextHighlightColor`→`A<<24|R<<16|G<<8|B`→`FUN_6f0b3790`
    /// （`+0x204`；FDF 分量序 R G B [A]，缺省 A=1.0——`FUN_6f08be70`）。仅样式四站：
    /// `MenuItem` 装填与 `PopupButtonInset`（宿主 `CPopupMenu` 节点）留调用方；缺属性
    /// 保持 [`Self::default`]。
    pub fn apply_menu_template_style(&mut self, menu_node: &crate::fdf::tree::Node) {
        use crate::render::frameui::node_f32_prop;
        if let Some(ih) = node_f32_prop(menu_node, "MenuItemHeight") {
            self.item_height = ih;
        }
        if let Some(bd) = node_f32_prop(menu_node, "MenuBorder") {
            self.border = bd;
        }
        if let Some(fh) = node_f32_prop(menu_node, "MenuFontHeight") {
            self.item_font_height = fh;
        }
        if let Some(prop) = menu_node
            .properties
            .iter()
            .rev()
            .find(|p| p.name == "MenuTextHighlightColor")
        {
            let val_f32 = |v: &crate::fdf::Value| match v {
                crate::fdf::Value::Num(s) => s.parse::<f32>().ok(),
                _ => None,
            };
            let comp = |i: usize| -> f32 { prop.values.get(i).and_then(val_f32).unwrap_or(1.0) };
            let byte = |c: f32| -> u32 { (c * 255.0) as u32 & 0xFF };
            self.highlight_argb =
                byte(comp(3)) << 24 | byte(comp(0)) << 16 | byte(comp(1)) << 8 | byte(comp(2));
        }
    }

    /// 展开项宽估测（UI 域；喂 [`Self::layout_menu`] 的 `item.GetWidth()`）。**工程估测，
    /// 非证据**：原版项宽＝`CListBoxItem` 自适应文本宽（E-0315 事实① 单行测宽
    /// `FUN_6f17fb90`），逐项真测宽接线未落（沿留登记）；本口径＝`chars × 项字号 × 0.6`，
    /// 项字号＝`MenuFontHeight`、未设取模板语料 `MasterFont 0.011`。Options 屏
    /// （`options_widgets/render.rs`）与屏 11 `PlayerSlot` 弹窗同一口径。
    pub fn estimated_item_widths_ui(&self) -> Vec<f32> {
        let item_font = if self.item_font_height > 0.0 {
            self.item_font_height
        } else {
            0.011
        };
        self.items
            .iter()
            .map(|s| (s.chars().count() as f32) * item_font * 0.6)
            .collect()
    }

    /// `CPopupMenu::SelectItem` (`0x6f0b41a0`)：程序侧设选中索引（不发用户变更通知）。
    pub fn select_item(&mut self, index: usize) -> bool {
        if index < self.items.len() {
            self.selected = Some(index);
            true
        } else {
            false
        }
    }

    /// 当前标题按钮文本（未选时为空串）。
    pub fn title_text(&self) -> &str {
        self.selected
            .and_then(|i| self.items.get(i))
            .map(String::as_str)
            .unwrap_or("")
    }

    /// `CPopupMenu::OpenMenu` (`0x6f0b4020`)：把 `popup_width` 写入 `menu->min_width(+0x20c)` 并展开。
    pub fn open_menu(&mut self, popup_width: f32) {
        if !self.enabled || self.items.is_empty() {
            return;
        }
        self.min_width = popup_width;
        self.open = true;
        self.hover_index = self.selected;
    }

    /// `CPopupMenu::CloseMenu` (`0x6f0b3f80`)：关闭菜单，不改变选中项。
    pub fn close_menu(&mut self) {
        self.open = false;
        self.hover_index = None;
    }

    /// 用户点击展开菜单中的某一项：更新选中项、关闭菜单，仅在索引变化时发出 `0x40130064`。
    pub fn pick_item(&mut self, index: usize) -> Option<MenuSelectionChangedEvent> {
        self.open = false;
        self.hover_index = None;
        if index >= self.items.len() {
            return None;
        }
        if self.selected == Some(index) {
            return None;
        }
        self.selected = Some(index);
        Some(MenuSelectionChangedEvent {
            key: EVENT_MENU_SELECTION_CHANGED,
            index,
        })
    }

    /// `CMenu::Layout` (`0x6f0b3430`) 精确转录：
    /// `H = count * item_height + 2.0 * border`，
    /// `W = max(min_width, max_item_width + 2.0 * border)`。
    pub fn layout_menu(&self, item_widths: &[f32]) -> MenuLayout {
        let count = self.items.len();
        if count == 0 {
            return MenuLayout {
                width: self.min_width,
                height: 0.0,
                items: Vec::new(),
            };
        }
        let two_border = self.border * 2.0;
        let height = (count as f32) * self.item_height + two_border;
        let mut max_item_w = 0.0f32;
        for &w in item_widths.iter().take(count) {
            if w > max_item_w {
                max_item_w = w;
            }
        }
        let content_w = max_item_w + two_border;
        let width = if self.min_width != 0.0 && self.min_width > content_w {
            self.min_width
        } else {
            content_w
        };
        let mut items = Vec::with_capacity(count);
        for i in 0..count {
            let fi = i as f32;
            let (anchor_left, anchor_right, offset_y) = if !self.bottom_up {
                (0usize, 2usize, -(fi * self.item_height) - self.border)
            } else {
                (6usize, 8usize, fi * self.item_height + self.border)
            };
            items.push(MenuItemLayout {
                index: i,
                anchor_left,
                anchor_right,
                offset_x: self.border,
                offset_y,
                height: self.item_height,
            });
        }
        MenuLayout {
            width,
            height,
            items,
        }
    }
}

/// 显示模式表条目（`FUN_6f027ad0()` stride `0x1c`；E-0337 事实③勘正：行 `+0`＝p0
/// 组维（adapter 偏好维，源枚举恒 0）非 refresh——refresh 在源 p5/行 `+0x14`，
/// 是去重择优维（|refresh−75| 最小保留）非匹配维。条目模型只承载择优后的
/// refresh 供确认提交写偏好 id4）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DisplayModeEntry {
    pub refresh: u32,
    pub width: u32,
    pub height: u32,
    pub bpp: u32,
}

impl DisplayModeEntry {
    /// 供 `ResolutionMenu` 显示的文本形态（`FUN_6f28da40`：`"%dx%dx%d"`＝宽,高,bpp，
    /// E-0337 事实①）。
    pub fn label(self) -> String {
        format!("{}x{}x{}", self.width, self.height, self.bpp)
    }
}

/// `FUN_6f29be20(w, h, bpp, p0组维)` 精确转录（E-0315 事实④；E-0337 事实③④勘正：
/// 第 4 维匹配行 p0＝偏好 id3 adapter 组维，源枚举行 p0 恒 0——非 refreshrate）。
///
/// 语义：`adapter≠0` ⇒ 零匹配（源行 p0 恒 0，硬谓词不满足，同 `nearest_mode`
/// adapter 硬谓词同族）；`adapter==0` 时首个 `(宽,高,bpp)` 精确命中返回行号，
/// 无近似回退（调用侧 `FUN_6f0b41a0(0)` 先选 0，未命中保持 0）。
pub fn match_display_mode(
    modes: &[DisplayModeEntry],
    width: u32,
    height: u32,
    bpp: u32,
    adapter: u32,
) -> Option<usize> {
    if adapter != 0 {
        return None;
    }
    modes
        .iter()
        .position(|m| m.width == width && m.height == height && m.bpp == bpp)
}

// ─────────────────────────
// C5: CEditBox + COptionsConfirmDialog
// ─────────────────────────

/// `CEditBox` 运行期状态机（E-0315 契约 C5）。
#[derive(Debug, Clone, PartialEq)]
pub struct EditBoxState {
    pub text: String,
    /// 当前插入点（UTF-8 字节偏移，始终对齐字符边界）。
    pub cursor: usize,
    /// 最大字节数（`SetMaxChars` `+0x1f0`；0 表示不设上限；`GamePortEditBox` 为 5）。
    pub max_chars: usize,
    pub focused: bool,
    pub border_size: f32,
    /// 文本内缩偏移（`EditTextOffset` → `+0x224/+0x228`；属性名＝E-0334 勘误候选 6——
    /// 属性表 `0x6f958914` token `0x15c`，`EditTextInset` 是方法名用词）。
    pub text_inset: [f32; 2],
    /// 编辑框字号（`EditTextHeight` → `FUN_6f0b0500`：`+0x24c` 与六内建帧
    /// `+0x34` 同写；0＝未设 ⇒ 主文字帧 `+0x254` 走 C6 父链取缺省档；E-0334 C2）。
    /// 六帧同写后的字号变更广播（`CTextFrame` 槽 32×5＋基广播×6）为内建帧组
    /// ctor 语义，产品只承载值本身（帧组未建模；E-0334 事实②）。
    pub text_height: f32,
    /// `+0x244` 闪烁累加器（秒；ctor `0x6f0ae3ae` 清零）。
    pub blink_acc: f32,
    /// `+0x248` 闪烁使能（ctor `0x6f0ae3b8` 清零；焦点进入＝`周期 > 0`，失焦＝0）。
    pub blink_enabled: bool,
    /// 光标帧 `+0x258` 是否可见（`+0xb0` 位 1＝隐藏的反；ctor 后隐藏）。
    pub caret_visible: bool,
}

impl Default for EditBoxState {
    fn default() -> Self {
        Self {
            text: String::new(),
            cursor: 0,
            max_chars: 0,
            focused: false,
            border_size: 0.009,
            text_inset: [0.0, 0.0],
            text_height: 0.0,
            blink_acc: 0.0,
            blink_enabled: false,
            caret_visible: false,
        }
    }
}

impl EditBoxState {
    pub fn set_text(&mut self, s: impl Into<String>) {
        let mut t = s.into();
        if self.max_chars > 0 && t.len() > self.max_chars {
            let mut cut = self.max_chars;
            while cut > 0 && !t.is_char_boundary(cut) {
                cut -= 1;
            }
            t.truncate(cut);
        }
        self.cursor = t.len();
        self.text = t;
    }

    pub fn set_max_chars(&mut self, max_chars: usize) {
        self.max_chars = max_chars;
        if max_chars > 0 && self.text.len() > max_chars {
            let cur = self.text.clone();
            self.set_text(cur);
        }
    }

    /// `EditTextHeight` 施加（apply[10] 位 `0x20` → `FUN_6f0b0500`：`+0x24c` 与六
    /// 内建帧 `+0x34` 同写；E-0334 事实②）。返回是否发生变值（`FUN_6f09cea0`
    /// 变值才写 ⇒ 同值重复施加零广播——广播体本身为内建帧组语义，产品不建模）。
    pub fn set_text_height(&mut self, height: f32) -> bool {
        if self.text_height == height {
            return false;
        }
        self.text_height = height;
        true
    }

    /// `CEditBox::UpdateTextInset` (`0x6f0ae8e0`) 文本容器 TOPLEFT 偏移：`(+border + inset_x, -border)`。
    pub fn text_clip_offset(&self) -> [f32; 2] {
        [self.border_size + self.text_inset[0], -self.border_size]
    }

    /// `CEditBox::UpdateTextInset` (`0x6f0ae8e0`) IME 指示 RIGHT 偏移：`-(border + 0.005f)`。
    pub fn ime_indicator_offset_x(&self) -> f32 {
        -self.border_size - EDITBOX_IME_RIGHT_GAP
    }

    /// 文本容器 `+0x250` 像素矩形（`[左, 上, 右, 下]`，顶行在上）——`UpdateTextInset` 两站：
    /// 容器 TOPLEFT←自身 `(inset_x + b, −b)`、BOTTOMRIGHT←自身 `(−b, b + inset_y)`
    /// （E-0315 事实⑤＋E-0334 事实①(c)(d)）；`frame_px`＝编辑框自身矩形，`ui_scale`＝UI 单位→像素。
    pub fn container_rect_px(&self, frame_px: [f32; 4], ui_scale: f32) -> [f32; 4] {
        self.container_rect_px_xy(frame_px, crate::fdf::layout::UiScale::uniform(ui_scale))
    }

    /// 分轴定标版 [`Self::container_rect_px`]（横向边框/内缩乘 `scale.x`，纵向乘 `scale.y`）。
    pub fn container_rect_px_xy(
        &self,
        frame_px: [f32; 4],
        scale: crate::fdf::layout::UiScale,
    ) -> [f32; 4] {
        let bx = self.border_size * scale.x;
        let by = self.border_size * scale.y;
        let [inset_x, inset_y] = self.text_inset;
        [
            frame_px[0] + bx + inset_x * scale.x,
            frame_px[1] + by,
            frame_px[2] - bx,
            frame_px[3] - (by + inset_y * scale.y),
        ]
    }

    /// 焦点进入／离开 `FUN_6f0b0260(编辑框, on)`（E-0169c raw；字节 `0x6f0b0260`）：
    /// `on≠0` → 光标帧 `vt+0xd4` 显、`+0x244 = 0`、`+0x248 = (0.0 < +0x240)`；
    /// `on=0` → 光标帧 `vt+0xd0` 隐、`+0x248 = 0`（累加器不动）。域 A `0x20` 位＝`focused`。
    pub fn set_focused(&mut self, on: bool) {
        self.focused = on;
        if on {
            self.caret_visible = true;
            self.blink_acc = 0.0;
            self.blink_enabled = 0.0 < EDITBOX_CARET_BLINK_PERIOD_SECS;
        } else {
            self.caret_visible = false;
            self.blink_enabled = false;
        }
    }

    /// 抬起点击 `CGlueEditBoxWar3` 槽 15 `FUN_6f0afac0`（E-0108d raw）：光标帧 `vt+0xd4` 显、
    /// `+0x244 = 0`、`+0x248 = (0.0 < +0x240)`（闪烁相位重启）。
    pub fn caret_click(&mut self) {
        self.caret_visible = true;
        self.blink_acc = 0.0;
        self.blink_enabled = 0.0 < EDITBOX_CARET_BLINK_PERIOD_SECS;
    }

    /// 每帧推进 `CGlueEditBoxWar3` 槽 11 `FUN_6f0afbe0(dt)`（E-0108d raw；基线 asm
    /// `0x6f0afc0f..0x6f0afc84`）：`+0x248` 为 0 → 不动；否则 `+0x244 += dt`，周期
    /// `+0x240 <= 累加` → `累加 -= 周期`，若仍 `周期 <= 累加` → `累加 = 0`；随后按光标帧
    /// `+0xb0 & 3` 翻转显隐（可见→隐，隐藏→显）。返回 `true`＝本次翻转了光标显隐。
    /// `dt`＝基体 `FUN_6f0a3680` 出参（帧更新面内时为帧间隔秒；调用方保证非负）。
    pub fn tick(&mut self, dt: f32) -> bool {
        if !self.blink_enabled {
            return false;
        }
        let acc = self.blink_acc + dt;
        self.blink_acc = acc;
        if EDITBOX_CARET_BLINK_PERIOD_SECS <= acc {
            self.blink_acc = acc - EDITBOX_CARET_BLINK_PERIOD_SECS;
            if EDITBOX_CARET_BLINK_PERIOD_SECS <= self.blink_acc {
                self.blink_acc = 0.0;
            }
            self.caret_visible = !self.caret_visible;
            return true;
        }
        false
    }

    /// `CEditBox::InsertChar` (`0x6f0b0060`)：`len + ch.len_utf8() <= max_chars` 门。
    pub fn insert_char(&mut self, ch: char) -> bool {
        if ch.is_control() {
            return false;
        }
        let add = ch.len_utf8();
        if self.max_chars > 0 && self.text.len() + add > self.max_chars {
            return false;
        }
        self.text.insert(self.cursor, ch);
        self.cursor += add;
        true
    }

    pub fn backspace(&mut self) -> bool {
        if self.cursor == 0 {
            return false;
        }
        let prev = self.text[..self.cursor]
            .char_indices()
            .next_back()
            .map(|(i, _)| i)
            .unwrap_or(0);
        self.text.drain(prev..self.cursor);
        self.cursor = prev;
        true
    }

    pub fn delete(&mut self) -> bool {
        if self.cursor >= self.text.len() {
            return false;
        }
        let next = self.text[self.cursor..]
            .chars()
            .next()
            .map(|c| self.cursor + c.len_utf8())
            .unwrap_or(self.text.len());
        self.text.drain(self.cursor..next);
        true
    }

    pub fn move_left(&mut self) {
        if self.cursor > 0 {
            self.cursor = self.text[..self.cursor]
                .char_indices()
                .next_back()
                .map(|(i, _)| i)
                .unwrap_or(0);
        }
    }

    pub fn move_right(&mut self) {
        if self.cursor < self.text.len() {
            if let Some(ch) = self.text[self.cursor..].chars().next() {
                self.cursor += ch.len_utf8();
            }
        }
    }

    pub fn move_home(&mut self) {
        self.cursor = 0;
    }

    pub fn move_end(&mut self) {
        self.cursor = self.text.len();
    }
}

/// `COptionsConfirmDialog` 分辨率确认倒计时状态机（`FUN_6f29e790` + `FUN_6f29f580` +
/// `FUN_6f2960d0`/`FUN_6f296100`，E-0315 契约 C5）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OptionsConfirmState {
    pub open: bool,
    /// 当前剩余倒计时秒数（`+0x194`：初值 `15`）。
    pub remaining_secs: u32,
    /// 下次 1.0s 倒计时触发墙钟时刻。
    pub next_tick_at: f64,
    /// 切换前的显示模式索引（`COptionsMenu+0x1ec`）。
    pub previous_mode: usize,
    /// 待确认的新显示模式索引。
    pub pending_mode: usize,
}

impl Default for OptionsConfirmState {
    fn default() -> Self {
        Self {
            open: false,
            remaining_secs: 0,
            next_tick_at: 0.0,
            previous_mode: 0,
            pending_mode: 0,
        }
    }
}

/// `COptionsConfirmDialog` 动作裁决结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfirmOutcome {
    /// 倒计时数字递减刷新（仍保持打开）。
    Ticked { remaining: u32 },
    /// 确认提交（`case 0x17` `FUN_6f2960d0`）。
    Confirmed { committed_mode: usize },
    /// 取消或倒计时归零自动回滚（`case 0x18` `FUN_6f296100`）。
    Reverted { restored_mode: usize },
}

impl OptionsConfirmState {
    /// `FUN_6f29e790` + `FUN_6f29f580`：弹出暗幕与确认对话框，装填 `15` 秒与 `1.0s` 重复计时器。
    pub fn open(&mut self, previous_mode: usize, pending_mode: usize, now_secs: f64) {
        self.open = true;
        self.remaining_secs = OPTIONS_CONFIRM_COUNTDOWN_SECS;
        self.next_tick_at = now_secs + OPTIONS_CONFIRM_TICK_SECS;
        self.previous_mode = previous_mode;
        self.pending_mode = pending_mode;
    }

    /// 推进墙钟：每满 `1.0s` 扣 1 秒；扣到 `0` 时关闭并返回 `Reverted`（自动回滚）。
    pub fn pump(&mut self, now_secs: f64) -> Option<ConfirmOutcome> {
        if !self.open || now_secs < self.next_tick_at {
            return None;
        }
        let mut last = None;
        while self.open && now_secs >= self.next_tick_at {
            self.next_tick_at += OPTIONS_CONFIRM_TICK_SECS;
            if self.remaining_secs <= 1 {
                self.remaining_secs = 0;
                self.open = false;
                return Some(ConfirmOutcome::Reverted {
                    restored_mode: self.previous_mode,
                });
            }
            self.remaining_secs -= 1;
            last = Some(ConfirmOutcome::Ticked {
                remaining: self.remaining_secs,
            });
        }
        last
    }

    /// 用户点击确认（`case 0x17` `FUN_6f2960d0`）：拆钟关闭并提交 `pending_mode`。
    pub fn confirm(&mut self) -> Option<ConfirmOutcome> {
        if !self.open {
            return None;
        }
        self.open = false;
        self.remaining_secs = 0;
        self.previous_mode = self.pending_mode;
        Some(ConfirmOutcome::Confirmed {
            committed_mode: self.pending_mode,
        })
    }

    /// 用户点击取消或按 ESC（`case 0x18` `FUN_6f296100`）：拆钟关闭并回滚至 `previous_mode`。
    pub fn cancel(&mut self) -> Option<ConfirmOutcome> {
        if !self.open {
            return None;
        }
        self.open = false;
        self.remaining_secs = 0;
        Some(ConfirmOutcome::Reverted {
            restored_mode: self.previous_mode,
        })
    }
}
