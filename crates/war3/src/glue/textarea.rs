//! `CTextArea` 多行文本区（E-0325 增补三 CHATROOM-TEXTAREA-EV 消费刀，MENU-CHAT-HIST-W，
//! 2026-12-09；屏 11 `CGameChatroom::slot55` 的 `ChatTextArea (+0x1fc)` 聊天历史宿主）。
//!
//! ①定位：`CTextArea`（主虚表 `0x6f95c610`／内嵌子对象虚表 `+0xb4`→`0x6f95c724`，RTTI
//! `CTextArea.cpp`）＝带行串 ring 与预建行框容器的多行文本区。原版链：FDF `TEXTAREA`
//! 定义经 `apply[24]` 落运行期三槽与 `MaxLines` → 文本经追加器落**单一缓存串** `+0x230`
//! （`旧 + "\n" + 新`）并置「待解析／待滚尾」→ 行解析体按文本宽断行、逐行 `strdup` 入
//! ring（`MaxLines` 回绕覆写）→ 行构建体按行预算建行框（`CTextFrame`，不带字体、出字按
//! 父链）并逐行锚定 `TOPLEFT(+Inset, −(Inset + i×步长))`。本模块落「ctor 终态＋apply[24]
//! 位表＋MaxLines＋追加/清空＋行解析 ring＋几何纯核＋字体口径」；行预算除数槽与滚到底
//! 行映射两处证据洞显式标 Pending（见④）。
//!
//! ②证据锚：E-0325 增补三（`docs/evidence/e0325.md`；摘要
//! `evidence/summaries/e0325e-chatroom-textarea.txt` 98/98 PASS、sha256 `8e597359…46a1`、
//! `--check` 逐字节同；探针 `evidence/parsers/probe_e0325e_chatroom_textarea.py`）——ctor
//! `FUN_6f0b56e0`、apply[24] `FUN_6f094840`、定义写回 `FUN_6f08d350`、MaxLines
//! `FUN_6f0b64d0`、追加 `FUN_6f0b5a40`、清空＋追加 `FUN_6f0b6500`（前站 `FUN_6f0b5b10`）、
//! 行构建 `FUN_6f0b5c90`、行解析 `FUN_6f0b6520`、取矩形 `FUN_6f0bce10`、SetFont
//! `FUN_6f09ce60`。查库交叉引用（不重证）：E-0236②（SetFont 体序＝
//! [`crate::font::chain::set_font_plan`]）、E-0334 事实⑤／MENU-EV9 E2（父链分支 2 回算高＋
//! 句柄创建期像素高量化）、E-0275④⑥（`FUN_6f0a9390`＝影色站）、E-0169／E-0331 C2′
//! （`FUN_6f0bd7c0`＝SetHeight、`FUN_6f0bd960`＝SetWidth）。
//!
//! ③机械转录：偏移、位门、缺省位型、几何算式（f32 同序）、ring 回绕门逐条按体级证据；
//! 断行度量源与字体句柄解析由调用方显式注入（本模块零度量、零 MPQ 依赖）。
//!
//! ④未决（UNRESOLVED，本窗不猜）：
//! 1. **行预算除数槽**（增补三未决 1）：`FUN_6f0b5c90` 的 `[ebp-8]`＝`e2−e0`（字面读＝
//!    框宽 → 40 行）与「可用高」语义读（→ 4 行）两读并存，行框第二尺寸实参归属同洞。
//!    本模块只出 [`row_budget`] 纯核（两读各可算），**不选边**；可见行数由宿主显式输入。
//! 2. **滚到底行映射**（增补三未决 6）：`FUN_6f0b6180` 滚到底支对 `+0x21c`／`+0x22c` 的
//!    谓词与 ring 槽→行框下标的映射未逐句——ring 只落存储序／写位／计数。
//! 3. `FUN_6f0bd7c0`／`FUN_6f0bd960` 后的 `FUN_6f0bd630` 重算链（增补三未决 3）未转录——
//!    行框矩形由几何纯核直出。
//! 4. 行串成串体字节级细节（`FUN_6f0ceea0`／`FUN_6f120634`／`FUN_6f0cef10` 的组合；
//!    增补三事实⑦ 与 E-0168② 对 `FUN_6f0cef10` 读法相抵）——行串由断行单源的源切片
//!    承载，单行暂存上限 `0x200` 只登记只标记不截断。
//! 5. `ChatScrollBar` 滚动态字段（增补三未决 5）——只落 ctor 常量，不触滚动。
//! 6. 缺键路径：`[FontHeights]` 缺键读 0.0 后 `FUN_6f099ac0(name, 0, 0)` 的柄像素高未证
//!    ——请求字号非正时字体槽保持未解（宿主显式拒绝，不编缺省）。

/// VA 锚／字段偏移／位门／ctor 与几何常量／apply[24] 位表。
pub mod anchors;
/// 行框几何纯核（事实⑥；行预算两读不选边）。
pub mod geometry;

pub use anchors::*;
pub use geometry::*;

use crate::font::chain::{
    resolve_font_height, set_font_plan, FontHandle, FontHeightSelection, FrameHeightFacet,
    SetFontStep,
};
use crate::font::screen_root_chain::screen_root_quantized_height_ui;

// ─────────────────────────
// 四、定义侧写入态与 apply[24]
// ─────────────────────────

/// `TEXTAREA` 定义侧写入态（apply[24] `FUN_6f094840` 的门判定输入）。
///
/// 位门＝值槽在场（定义侧 setter 置位与写值同站，E-0085 事实④）；[`Self::mask`] 由在场性
/// 派生，不另存第二份位。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TextAreaDef {
    /// `+0x19c` 滚动条名（非空才绑定）。
    pub scrollbar_name: Option<String>,
    /// `+0x1a0` 行高（位 2）。
    pub line_height: Option<f32>,
    /// `+0x1a4` 行距（位 4）。
    pub line_gap: Option<f32>,
    /// `+0x1a8` 内缩（位 1）。
    pub inset: Option<f32>,
    /// `+0x1ac` MaxLines（位 8）。
    pub max_lines: Option<u32>,
}

impl TextAreaDef {
    /// `def+0x1b0` 掩码字节（在场位析取）。
    pub fn mask(&self) -> u8 {
        let mut m = 0u8;
        if self.line_height.is_some() {
            m |= MASK_BIT_LINE_HEIGHT;
        }
        if self.line_gap.is_some() {
            m |= MASK_BIT_LINE_GAP;
        }
        if self.inset.is_some() {
            m |= MASK_BIT_INSET;
        }
        if self.max_lines.is_some() {
            m |= MASK_BIT_MAX_LINES;
        }
        m
    }
}

/// apply[24] 一步（体序）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Apply24Step {
    /// `def+0x19c` 非空 → `FUN_6f095a50(rt+0x20c, …)` 绑定滚动条。
    BindScrollBar,
    /// 位 2 → `rt+0x210 ← def+0x1a0`＋`+0x220=1`＋`+0x224=1`。
    SetLineHeight(f32),
    /// 位 4 → `rt+0x214 ← def+0x1a4`（同上置位）。
    SetLineGap(f32),
    /// 位 1 → `rt+0x218 ← def+0x1a8`（同上置位）。
    SetInset(f32),
    /// 位 8 → `FUN_6f0b64d0(def+0x1ac)`。
    SetMaxLines(u32),
}

// ─────────────────────────
// 六、字体口径（契约 C1／C2）
// ─────────────────────────

/// 字号父链读取的 `+0x34` 值（契约 C2「字号不落 `+0x34`」：屏 11 字体站零 `+0x34` 写，
/// 本模型对该槽无写站）。
pub const FONT_SIZE_34_UNWRITTEN: f32 = 0.0;

/// 字体槽状态（`+0x30` 柄；`+0x34` 见 [`FONT_SIZE_34_UNWRITTEN`]）。
#[derive(Debug, Clone, PartialEq)]
pub enum TextAreaFont {
    /// ctor 态：柄 0，未施字体。
    Unset,
    /// `SetFont` 已施：柄＝`FUN_6f099ac0(name, h, flags)` 解析结果。
    Applied {
        handle: FontHandle,
        face: String,
        request_height: f32,
    },
    /// 请求字号非正（缺键读 0.0）：`FUN_6f099ac0(name, 0, 0)` 的柄像素高未证
    /// （档头未决 6）——显式未解，不编缺省。
    RequestHeightUnresolved { face: String, request_height: f32 },
}

// ─────────────────────────
// 七、追加／解析轨迹
// ─────────────────────────

/// 追加落点（事实⑤）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppendMode {
    /// 入参空串：即返（不触缓存、不置旗）。
    EmptyInput,
    /// 空缓存支：`strdup`（`FUN_6f120688`）。
    Strdup { len: usize },
    /// 拼接支：`realloc(len(旧)+len(新)+2)` 后先 `strncat "\n"` 再 `strncat 新`。
    Realloc {
        old_len: usize,
        new_len: usize,
        buffer_len: usize,
    },
}

/// 一次追加的轨迹。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppendTrace {
    pub mode: AppendMode,
}

/// 行解析门结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseOutcome {
    /// 门未过（矩形不可取或缓存文本空）。
    GateClosed {
        rect_available: bool,
        cache_present: bool,
    },
    /// 解析完成（缓存串已释放、`+0x220=1`）。
    Parsed,
}

/// 一次行解析的轨迹。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseTrace {
    pub outcome: ParseOutcome,
    /// 本次入 ring 的行数。
    pub lines: usize,
    /// 走 ring 覆写支的行数。
    pub wrapped: u32,
    /// 超过单行暂存上限 [`LINE_TEMP_CAP_BYTES`] 的行数（只标记不截断）。
    pub over_cap_lines: usize,
}

// ─────────────────────────
// 八、运行期对象
// ─────────────────────────

/// `CTextArea` 运行期对象（字段注释带 `+0xNN` 原版偏移）。
#[derive(Debug, Clone, PartialEq)]
pub struct TextAreaState {
    /// `+0x210` 行高。
    pub line_height: f32,
    /// `+0x214` 行距。
    pub line_gap: f32,
    /// `+0x218` 内缩。
    pub inset: f32,
    /// `+0x1f8` MaxLines（0＝不回绕）。
    pub max_lines: u32,
    /// `+0x21c` 滚到底支开关。
    pub scroll_tail_gate: u32,
    /// 行串 ring（`+0x1e8` 数＝`Vec::len`；`+0x1ec` 数据＝存储槽）。
    line_strings: Vec<String>,
    /// `+0x1f4` 行串环形写位。
    ring_write_pos: u32,
    /// `+0x220` 脏位。
    dirty: bool,
    /// `+0x224` 二次脏位。
    dirty_2: bool,
    /// `+0x228` 待解析。
    pending_parse: bool,
    /// `+0x22c` 待滚到尾（消费方 `FUN_6f0b6180` 未逐句——档头未决 2，本模型只置不清）。
    pending_scroll_tail: bool,
    /// `+0x230` 缓存文本（`None`＝空指针）。
    cache_text: Option<String>,
    /// `+0x30` 字体槽。
    pub font: TextAreaFont,
    /// apply[24] 绑定的滚动条名（`def+0x19c` → `rt+0x20c`）。
    pub scroll_child_name: Option<String>,
    /// 审计日志（非原版字段）。
    pub log: Vec<String>,
}

impl Default for TextAreaState {
    fn default() -> Self {
        Self::new()
    }
}

impl TextAreaState {
    /// `FUN_6f0b56e0` ctor 终态：`+0x1e4..+0x208` 十槽清零、行高/行距/内缩取缺省、
    /// `+0x21c=1`、`+0x228/+0x22c/+0x230=0`。
    pub fn new() -> Self {
        Self {
            line_height: CTOR_LINE_HEIGHT,
            line_gap: CTOR_LINE_GAP,
            inset: CTOR_INSET,
            max_lines: 0,
            scroll_tail_gate: CTOR_SCROLL_TAIL_GATE,
            line_strings: Vec::new(),
            ring_write_pos: 0,
            dirty: false,
            dirty_2: false,
            pending_parse: false,
            pending_scroll_tail: false,
            cache_text: None,
            font: TextAreaFont::Unset,
            scroll_child_name: None,
            log: Vec::new(),
        }
    }

    /// `+0x1e8` 行串数。
    pub fn line_count(&self) -> u32 {
        self.line_strings.len() as u32
    }

    /// `+0x1f4` 行串环形写位。
    pub fn ring_write_pos(&self) -> u32 {
        self.ring_write_pos
    }

    /// `+0x230` 缓存文本。
    pub fn cache_text(&self) -> Option<&str> {
        self.cache_text.as_deref()
    }

    /// `+0x220` 脏位。
    pub fn dirty(&self) -> bool {
        self.dirty
    }

    /// `+0x228` 待解析。
    pub fn pending_parse(&self) -> bool {
        self.pending_parse
    }

    /// `+0x22c` 待滚到尾。
    pub fn pending_scroll_tail(&self) -> bool {
        self.pending_scroll_tail
    }

    /// 行距步长 `行距 + 行高`（与 [`geometry`] 的 `row_step` 同式）。
    pub fn row_step(&self) -> f32 {
        self.line_gap + self.line_height
    }

    /// 行串按到达序（ring 未满＝槽序；已满＝自写位起环绕，最旧在前）。
    pub fn lines_in_order(&self) -> Vec<&str> {
        let n = self.line_strings.len();
        let full = self.max_lines != 0 && n as u32 >= self.max_lines;
        if !full {
            return self.line_strings.iter().map(String::as_str).collect();
        }
        let w = (self.ring_write_pos as usize).min(n);
        self.line_strings[w..]
            .iter()
            .chain(self.line_strings[..w].iter())
            .map(String::as_str)
            .collect()
    }

    /// apply[24] `FUN_6f094840(def, this)`（体序：滚动条名 → 位 2 → 位 4 → 位 1 → 位 8）。
    pub fn apply_def(&mut self, def: &TextAreaDef) -> Vec<Apply24Step> {
        let mut steps = Vec::new();
        if let Some(name) = def.scrollbar_name.as_deref().filter(|s| !s.is_empty()) {
            self.scroll_child_name = Some(name.to_owned());
            steps.push(Apply24Step::BindScrollBar);
        }
        if def.line_height.is_some() {
            self.line_height = def.line_height.unwrap_or_default();
            self.dirty = true;
            self.dirty_2 = true;
            steps.push(Apply24Step::SetLineHeight(self.line_height));
        }
        if def.line_gap.is_some() {
            self.line_gap = def.line_gap.unwrap_or_default();
            self.dirty = true;
            self.dirty_2 = true;
            steps.push(Apply24Step::SetLineGap(self.line_gap));
        }
        if def.inset.is_some() {
            self.inset = def.inset.unwrap_or_default();
            self.dirty = true;
            self.dirty_2 = true;
            steps.push(Apply24Step::SetInset(self.inset));
        }
        if let Some(n) = def.max_lines {
            self.set_max_lines(n);
            steps.push(Apply24Step::SetMaxLines(n));
        }
        steps
    }

    /// `FUN_6f0b64d0(maxLines)`：`+0x1f8=maxLines` → `FUN_6f0b5b10`（重建行）→ `+0x220=1`。
    pub fn set_max_lines(&mut self, max_lines: u32) {
        self.max_lines = max_lines;
        self.reset_rows();
        self.dirty = true;
    }

    /// `FUN_6f0b5b10`：清空行串 ring 与缓存串（`FUN_6f0b6500` 首站「清空」／MaxLines
    /// 落地后站「重建行」两处调用位同义；体未逐句，按调用位语义承载）。
    pub fn reset_rows(&mut self) {
        self.line_strings.clear();
        self.ring_write_pos = 0;
        self.cache_text = None;
    }

    /// `FUN_6f0b5a40(new)`：入参空即返；缓存非空走拼接支、空走 `strdup` 支；尾置
    /// `+0x228=1`（待解析）、`+0x22c=1`（待滚到尾）。
    pub fn append(&mut self, new: &str) -> AppendTrace {
        if new.is_empty() {
            return AppendTrace {
                mode: AppendMode::EmptyInput,
            };
        }
        let mode = match self.cache_text.as_mut() {
            Some(old) => {
                let old_len = old.len();
                let buffer_len = old_len + new.len() + 2;
                old.push('\n');
                old.push_str(new);
                AppendMode::Realloc {
                    old_len,
                    new_len: new.len(),
                    buffer_len,
                }
            }
            None => {
                self.cache_text = Some(new.to_owned());
                AppendMode::Strdup { len: new.len() }
            }
        };
        self.pending_parse = true;
        self.pending_scroll_tail = true;
        AppendTrace { mode }
    }

    /// `FUN_6f0b6500(s)`：`FUN_6f0b5b10`（清空）→ `FUN_6f0b5a40(s)`。
    pub fn set_text(&mut self, s: &str) -> AppendTrace {
        self.reset_rows();
        self.append(s)
    }

    /// `FUN_6f0b6520`：门＝矩形可取 ∧ `+0x230` 非空；逐行入 ring（`MaxLines` 非 0 ∧
    /// `+0x1e8 ≥ +0x1f8` → 覆写支：写位复位、旧串释放、写位自增）；尾释放 `+0x230`
    /// 并置 `+0x220=1`。`split`＝断行度量源（按文本宽断行、`\n` 硬换行、`|c` 色码不计宽
    /// ——事实⑦），由调用方注入。
    pub fn parse_lines(
        &mut self,
        rect_available: bool,
        split: &mut dyn FnMut(&str) -> Vec<String>,
    ) -> ParseTrace {
        if !rect_available || self.cache_text.is_none() {
            return ParseTrace {
                outcome: ParseOutcome::GateClosed {
                    rect_available,
                    cache_present: self.cache_text.is_some(),
                },
                lines: 0,
                wrapped: 0,
                over_cap_lines: 0,
            };
        }
        let cache = self.cache_text.take().unwrap_or_default();
        let lines = split(&cache);
        let mut trace = ParseTrace {
            outcome: ParseOutcome::Parsed,
            lines: lines.len(),
            wrapped: 0,
            over_cap_lines: 0,
        };
        for line in lines {
            if line.len() > LINE_TEMP_CAP_BYTES {
                trace.over_cap_lines += 1;
            }
            if self.push_line(line) {
                trace.wrapped += 1;
            }
        }
        self.dirty = true;
        // 待解析旗随解析复位（摘要单列站只有释放缓存与 `+0x220=1`；不复位＝门恒开
        // 不自洽，按调用位语义复位）。
        self.pending_parse = false;
        trace
    }

    /// ring 追加一行；返回是否走覆写支。
    fn push_line(&mut self, line: String) -> bool {
        if self.max_lines != 0 && self.line_strings.len() as u32 >= self.max_lines {
            if self.ring_write_pos >= self.max_lines {
                self.ring_write_pos = 0;
            }
            let pos = self.ring_write_pos as usize;
            self.line_strings[pos] = line;
            self.ring_write_pos += 1;
            true
        } else {
            self.line_strings.push(line);
            self.ring_write_pos = self.line_strings.len() as u32;
            false
        }
    }

    /// `FUN_6f09ce60(face, h, flags)`（契约 C2）：释放旧柄 → `FUN_6f099ac0` 建新柄 →
    /// 写 `+0x30` → 尾 `[vt+0x7c]` 广播；**零 `+0x34` 写**。`resolve`＝句柄解析源
    /// （名、请求字号→柄），由调用方注入。请求字号非正时落
    /// [`TextAreaFont::RequestHeightUnresolved`]（档头未决 6）。
    pub fn set_font(
        &mut self,
        face: &str,
        request_height: f32,
        resolve: &mut dyn FnMut(&str, f32) -> FontHandle,
    ) -> Vec<SetFontStep> {
        if !(request_height > 0.0) {
            self.font = TextAreaFont::RequestHeightUnresolved {
                face: face.to_owned(),
                request_height,
            };
            self.log.push(format!(
                "CTEXTAREA-FONT-UNRESOLVED face={face} request_height={request_height}"
            ));
            return Vec::new();
        }
        let old = match &self.font {
            TextAreaFont::Applied { handle, .. } => Some(*handle),
            _ => None,
        };
        let resolved = resolve(face, request_height);
        let steps = set_font_plan(old, face, resolved);
        self.font = TextAreaFont::Applied {
            handle: resolved,
            face: face.to_owned(),
            request_height,
        };
        steps
    }

    /// 行框出字像素高（`CGxFont+0x1b0`，句柄创建期量化 `FUN_6f0e1200` 形——
    /// [`screen_root_quantized_height_ui`]）；字体未解返回 `None`。
    pub fn row_font_px_height(&self, viewport_y: f32) -> Option<u32> {
        match &self.font {
            TextAreaFont::Applied { request_height, .. } => {
                Some(screen_root_quantized_height_ui(*request_height, viewport_y).0)
            }
            _ => None,
        }
    }

    /// 行框出字字号父链（`FUN_6f0999d0`，事实⑤；行框不带字体、止于本帧）：
    /// 本帧 `+0x34` 未写、柄非 0 → 分支 2 回算高；建柄失败（柄 0）→ 上行 `ancestors`；
    /// 字体未解返回 `None`。
    pub fn row_font_selection_with(
        &self,
        ancestors: &[FrameHeightFacet],
        viewport_y: f32,
    ) -> Option<FontHeightSelection> {
        let TextAreaFont::Applied { handle, .. } = &self.font else {
            return None;
        };
        let handle_pxh = if handle.is_valid() {
            let px = self.row_font_px_height(viewport_y)?;
            Some((*handle, px))
        } else {
            None
        };
        Some(resolve_font_height(
            FrameHeightFacet {
                size: FONT_SIZE_34_UNWRITTEN,
                handle_pxh,
            },
            ancestors,
            viewport_y,
        ))
    }

    /// [`Self::row_font_selection_with`] 的无祖先形（屏根 `GameChatroom` 无
    /// `StandardFrameTemplate`，E-0334 MENU-EV9 §A）。
    pub fn row_font_selection(&self, viewport_y: f32) -> Option<FontHeightSelection> {
        self.row_font_selection_with(&[], viewport_y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ctor_terminal_state_matches_summary_e() {
        let s = TextAreaState::new();
        assert_eq!(s.line_height.to_bits(), 0x3c75_c28f);
        assert_eq!(s.line_gap.to_bits(), 0.0f32.to_bits());
        assert_eq!(s.inset.to_bits(), 0x3c23_d70a);
        assert_eq!(s.max_lines, 0);
        assert_eq!(s.scroll_tail_gate, 1);
        assert_eq!(s.line_count(), 0);
        assert_eq!(s.ring_write_pos(), 0);
        assert!(!s.dirty && !s.pending_parse && !s.pending_scroll_tail);
        assert_eq!(s.cache_text(), None);
        assert_eq!(s.font, TextAreaFont::Unset);
    }

    #[test]
    fn apply24_bit_table_joins_mask_setters_by_bit_and_def_off() {
        // 单源对合：位门/定义槽与 fdf::fields::masks 的 TextArea setter 面一致
        // （该表 attr 标签的 LineHeight/Inset 名位对调＝勘误候选，本测不对标签）。
        let setters: Vec<(u32, u32)> = crate::fdf::fields::masks::mask_setters_of("TextArea")
            .map(|s| (s.bit, s.value_offs[0]))
            .collect();
        let mut mine: Vec<(u32, u32)> = APPLY24_FIELDS
            .iter()
            .map(|f| (f.bit as u32, f.def_off))
            .collect();
        mine.sort_unstable();
        let mut theirs = setters;
        theirs.sort_unstable();
        assert_eq!(mine, theirs);
        assert_eq!(def_mask_of_sample(), 0x0f);
    }

    fn def_mask_of_sample() -> u8 {
        TextAreaDef {
            scrollbar_name: None,
            line_height: Some(0.01),
            line_gap: Some(0.0015),
            inset: Some(0.0),
            max_lines: Some(128),
        }
        .mask()
    }
}
