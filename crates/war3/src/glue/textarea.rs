//! `CTextArea` 多行文本区（E-0325 增补三 CHATROOM-TEXTAREA-EV 消费刀，MENU-CHAT-HIST-W，
//! 2026-12-09；增补五事实⑫⑭ 行串成串体消费 CHATWRAP-EV，MENU-CHATWRAP-W，2026-12-10；
//! 屏 11 `CGameChatroom::slot55` 的 `ChatTextArea (+0x1fc)` 聊天历史宿主）。
//!
//! ①定位：`CTextArea`（主虚表 `0x6f95c610`／内嵌子对象虚表 `+0xb4`→`0x6f95c724`，RTTI
//! `CTextArea.cpp`）＝带行串 ring 与预建行框容器的多行文本区。原版链：FDF `TEXTAREA`
//! 定义经 `apply[24]` 落运行期三槽与 `MaxLines` → 文本经追加器落**单一缓存串** `+0x230`
//! （`旧 + "\n" + 新`）并置「待解析／待滚尾」→ 行解析体按断行宽断行、行环成串体逐行
//! 拼段（首段 strncpy／续行 `|C` 携色、`0x200` 暂存帽）入 ring（`MaxLines` 回绕覆写）
//! → 行构建体按行预算建行框（`CTextFrame`，不带字体、出字按父链）并逐行锚定
//! `TOPLEFT(+Inset, −(Inset + i×步长))`。本模块落「ctor 终态＋apply[24] 位表＋MaxLines
//! ＋追加/清空＋行解析 ring＋行串成串体＋几何纯核＋字体口径」。
//!
//! ②证据锚：E-0325 增补三（`docs/evidence/e0325.md`；摘要
//! `evidence/summaries/e0325e-chatroom-textarea.txt` 98/98 PASS、sha256 `8e597359…46a1`、
//! `--check` 逐字节同；探针 `evidence/parsers/probe_e0325e_chatroom_textarea.py`）——ctor
//! `FUN_6f0b56e0`、apply[24] `FUN_6f094840`、定义写回 `FUN_6f08d350`、MaxLines
//! `FUN_6f0b64d0`、追加 `FUN_6f0b5a40`、清空＋追加 `FUN_6f0b6500`（前站 `FUN_6f0b5b10`）、
//! 行构建 `FUN_6f0b5c90`、行解析 `FUN_6f0b6520`、取矩形 `FUN_6f0bce10`、SetFont
//! `FUN_6f09ce60`；增补五（CHATWRAP-EV，摘要 `evidence/summaries/e0325g-chatwrap-ev.txt`
//! 97/97 PASS、sha256 `bd94f5b6…0d783`）——事实⑫ 行环成串体（[`rows`]）＋事实⑭ resize
//! 不触发重断行复核维持。查库交叉引用（不重证）：E-0236②（SetFont 体序＝
//! [`crate::font::chain::set_font_plan`]）、E-0334 事实⑤／MENU-EV9 E2（父链分支 2 回算高＋
//! 句柄创建期像素高量化）、E-0275④⑥（`FUN_6f0a9390`＝影色站）、E-0169／E-0331 C2′
//! （`FUN_6f0bd7c0`＝SetHeight、`FUN_6f0bd960`＝SetWidth）、E-0168②（`FUN_6f0cef10`
//! ＝末色探针）、E-0334⑦ F9（consumed 自串首起算含行首色 token）。
//!
//! ③机械转录：偏移、位门、缺省位型、几何算式（f32 同序）、ring 回绕门逐条按体级证据；
//! 断行度量源与字体句柄解析由调用方显式注入（本模块零度量、零 MPQ 依赖）。
//!
//! ④未决（UNRESOLVED，本窗不猜）：
//! 1. ~~行串成串体字节级细节~~ **已由增补五事实⑫闭合**（消费注记三所登记勘误候选①
//!    裁定＝`FUN_6f0cef10` 末色探针；`0x200` 截断语义落码）——沿留边界字节面见
//!    [`rows`] 档头④1。
//! 2. ~~`ChatScrollBar` 增/减钮运行期定位站／按钮点击/滚轮/自动重复~~ **已由增补六
//!    （MENU-EV12，事实⑯–㉑）闭合**（[`scrollbar`]：定位站 `FUN_6f0abbc0` 轴门分支
//!    ＝垂直 inc TOP/dec BOTTOM、水平 inc RIGHT/dec LEFT＋slot3 token 臂
//!    `scrollbar_slot3`＋自动重复 `arm`/`repeat_tick`/`scrollbar_repeat_pump`＋滚轮
//!    `wheel_scroll`／键盘 `keyboard_scroll`；step_size 三站定谳＝聊天滚动条 1.0f；
//!    增补七事实㉒㉓（MENU-EV13，R170）键盘臂屏 11 静态不可达定谳＝转录面保留不接线
//!    ——见 [`TextAreaState::keyboard_scroll`] 注与 [`scrollbar`] 档头④）；
//!    沿留边界见 [`scrollbar`] 档头④与任务记录（runtime 实时输入接线已落码＝
//!    MENU-INPUT-W R169）。
//! 3. 缺键路径：`[FontHeights]` 缺键读 0.0 后 `FUN_6f099ac0(name, 0, 0)` 的柄像素高未证
//!    ——请求字号非正时字体槽保持未解（宿主显式拒绝，不编缺省）。
//! 4. ~~窗口尺寸变化是否触发重断行未证~~ **事实⑭复核维持定谳**：三标写方全镜像普查
//!    ＝CTextArea 带内仅行构建尾/行解析尾/滚到底入口/MaxLines 落地族/全局事件槽；
//!    resize 环境写 `FUN_6f0cf660` 直调恰 2 均不在带内；尺度 setter 只清 `+0x54`
//!    ⇒ 矩形重算走发射侧消费点拉取，行串不重解析。
//!
//! 增补三未决 1（行预算除数槽）／未决 6（滚到底行映射）／未决 3（`FUN_6f0bd630` 重算链）
//! 已由 E-0325 增补四（CHAT-LAYOUT-EV2，R153）定谳闭合：除数＝内高、行框宽＝断行宽、
//! 帧更新序与 `+0x21c`／`+0x22c` 谓词见 [`ScrollBarState`]／[`TextAreaState::frame_update`]
//! ＋ [`layout`]。

/// VA 锚／字段偏移／位门／ctor 与几何常量／apply[24] 位表／增补五行环锚。
pub mod anchors;
/// 行框几何纯核（增补四事实① 定谳形）。
pub mod geometry;
/// 行框布局面（增补四事实③ E-static 惰性定谳）。
pub mod layout;
/// 行串成串体（增补五事实⑫：首段 strncpy／续行 `|C` 携色／`0x200` 暂存帽／末色探针）。
pub mod rows;
/// 滚动条子件绑定与滑块锚（增补五事实⑬：`ChatScrollBar` 四件＋slot66 BOTTOM 锚）。
pub mod scrollbar;

pub use anchors::*;
pub use geometry::*;
pub use layout::*;
pub use rows::*;
pub use scrollbar::*;

mod state;

use crate::font::chain::{
    resolve_font_height, set_font_plan, FontHandle, FontHeightSelection, FrameHeightFacet,
    SetFontStep,
};
use crate::font::screen_root_chain::screen_root_quantized_height_ui;
use crate::math::cvtt::cvttss2si_i32;

// ─────────────────────────
// 四、定义侧写入态与 apply[24]
// ─────────────────────────

/// 绑定趟 `FUN_6f08cff0` 的子定义解析产物（增补四事实⑥：属性串非空→`+0x44` 子链逐节点
/// 以同名＋型 id 13（SCROLLBAR）匹配，命中→`+0x19c`＝子定义指针＋节点 consumed）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScrollBarSubDef {
    /// 子定义施加宽因子（施加链尾叶 `FUN_6f096a70` 位 0→`SetWidth(帧布局, 定义 +0x84)`；
    /// 缺席＝无 Width 叶，因子保持 ctor [`SCROLLBAR_WIDTH_CTOR`]）。
    pub width: Option<f32>,
}

/// `TEXTAREA` 定义侧写入态（apply[24] `FUN_6f094840` 的门判定输入）。
///
/// 位门＝值槽在场（定义侧 setter 置位与写值同站，E-0085 事实④）；[`Self::mask`] 由在场性
/// 派生，不另存第二份位。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TextAreaDef {
    /// `TextAreaScrollBar` 属性原值（`def+0x190` 落名；绑定与否见
    /// [`Self::scrollbar_subframe`]）。
    pub scrollbar_name: Option<String>,
    /// 绑定趟解析产物：`Some`＝同名 SCROLLBAR 子定义命中（`+0x19c` 写入、走查器施加）；
    /// `None`＝属性有名而块内无 SCROLLBAR 子帧（apply[24] 清 `+0x19c`、不调走查器——
    /// 增补四事实⑥ 负例）。
    pub scrollbar_subframe: Option<ScrollBarSubDef>,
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
    /// 被 `0x200` 暂存帽截断的行数（事实⑫ Storm!#501/#503 cap−1 截断语义落码——
    /// 增补三「只标记不截断」沿留面翻面；引擎按字节、重建侧按字符边界，机械差异见
    /// [`rows`] 档头）。
    pub over_cap_lines: usize,
}

// ─────────────────────────
// 八、运行期对象
// ─────────────────────────

/// 内嵌滚动条布局态（`+0x20c` 子帧布局侧字段；增补三 fact③ ctor＋增补四事实⑤＋
/// 增补六 C-SB2-1 态扩展）。
#[derive(Debug, Clone, PartialEq)]
pub struct ScrollBarState {
    /// `+0x1ec` 下限（ctor 0）。
    pub lower: f32,
    /// `+0x1f0` 上限（ctor 1.0；滚到底/填行溢出支写 `行串数−行框数`）。
    pub upper: f32,
    /// `+0x1f4` 位（ctor `SetPosition(1.0,1)` 钳 `[0,1]` 落 1.0；位 0＝底/最新、
    /// 位＝上限＝顶/最旧）。
    pub pos: f32,
    /// 显示旗（ctor 隐藏〔事件 `0x40100064`→构造即隐藏〕；`vt+0xd4` 显示／`vt+0xd0` 隐藏）。
    pub visible: bool,
    /// 施加宽因子（ctor [`SCROLLBAR_WIDTH_CTOR`]；绑定子帧经 FDF `Width` 叶覆写——
    /// 契约 C-HIST2-2「不得写死常量」）。
    pub width_factor: f32,
    /// `+0x1e4` 轴门（0＝水平／≠0＝垂直；CScrollBar ctor 经 CSlider ctor 缺省 0〔I1〕，
    /// CTextArea ctor 滚动条段直写 1〔I9 站 0x6f0b582c〕；apply[13] 轴写回
    /// `[+0x1e4]←[def+0x1c0]` 后重跑定位站〔D5/D6〕，轴 setter `FUN_6f0954c0` 同）。
    pub axis: u32,
    /// `+0x1f8` step_size（E-0315③；CSlider ctor 缺省 [`SLIDER_CTOR_STEP_SIZE`]=0.01f
    /// 〔I4〕，聊天滚动条 CTextArea ctor 直写 1.0f〔I16 站 0x6f0b58ae〕⇒一步一行）。
    pub step_size: f32,
    /// `+0x204` 按住重复累计（ctor 0〔B4〕；重复体过门减门限留存余数〔G18/G21〕）。
    pub repeat_accum: f32,
    /// `+0x208` 按住重复门限（ctor [`SB_CTOR_REPEAT_THRESHOLD`]=0.125f〔B5〕）。
    pub repeat_threshold: f32,
    /// `+0x20c` 武装旗（ctor 0〔B6〕；武装 `FUN_6f0abd00` 置 1、释放通知 0x40110066
    /// 撤武装清 0〔G29〕）。
    pub armed: bool,
}

impl Default for ScrollBarState {
    fn default() -> Self {
        Self::new()
    }
}

impl ScrollBarState {
    /// ctor 终态（CTextArea ctor 滚动条段 `[0x6f0b5815,0x6f0b58e6)`，增补三 fact③＋
    /// 增补六㉑）：`+0x1ec=0`〔I13〕、`+0x1f0=1.0f`〔I14〕、`FUN_6f0ab3b0(1.0,1)` 落位
    /// 1.0〔I15〕、axis=1〔I9〕、step=1.0f〔I16 直写站 0x6f0b58ae〕、累计 0／门限
    /// 0.125f／武装 0〔B4–B6〕、隐藏〔I20〕、宽 0.03〔I12〕。
    pub fn new() -> Self {
        Self {
            lower: 0.0,
            upper: 1.0,
            pos: 1.0,
            visible: false,
            width_factor: SCROLLBAR_WIDTH_CTOR,
            axis: 1,
            step_size: CHAT_SCROLL_STEP_SIZE,
            repeat_accum: 0.0,
            repeat_threshold: SB_CTOR_REPEAT_THRESHOLD,
            armed: false,
        }
    }

    /// `vt[69]`（`FUN_6f0ab140`）滑块偏移 `(滑条长−滑块长)×t`（E-0315③ 公式；
    /// 与 [`crate::glue::widgets::SliderState::thumb_offset`] 单源同式）。
    pub fn thumb_offset(&self, slider_len: f32, thumb_len: f32) -> f32 {
        scrollbar::thumb_offset_ui(self, slider_len, thumb_len)
    }

    /// 武装 `FUN_6f0abd00`（增补六 G15/G16）：`[+0x20c]=1`＋`[+0x204]=0`。
    pub fn arm(&mut self) {
        self.armed = true;
        self.repeat_accum = 0.0;
    }

    /// 撤武装 `FUN_6f0ab860`（G28/G29）：`FUN_6f0abd20(this, 0.0)`（tick 0.0——累计
    /// 非空也恒 ≤0.125 门限早退，不过门不步进）＋`[+0x20c]=0`。
    pub fn disarm(&mut self) {
        let _ = self.repeat_tick(0.0, false);
        self.armed = false;
    }

    /// 重复体 `FUN_6f0abd20(dt)` 算术核（增补六 G17–G26）：未武装早退；`acc=[+0x204]+dt`；
    /// `acc≤[+0x208]`（0.125f）存储早退；否则 `acc−=门限` 存储；方向判
    /// `FUN_6f0be360(钮A, 4)`（域A bit2=pressed，`inc_pressed` 显式入参）——钮 A 按住
    /// 值+step、否则值−step。返回 `Some(新位)`＝过门重发一步（调用方承载
    /// `SetPosition(new, notify=1)`——钳位/通知单源见
    /// [`TextAreaState::set_scroll_position`]）；`None`＝早退。
    pub fn repeat_tick(&mut self, dt: f32, inc_pressed: bool) -> Option<f32> {
        if !self.armed {
            return None;
        }
        self.repeat_accum += dt;
        if self.repeat_accum <= self.repeat_threshold {
            return None;
        }
        self.repeat_accum -= self.repeat_threshold;
        let delta = if inc_pressed {
            self.step_size
        } else {
            -self.step_size
        };
        Some(self.pos + delta)
    }
}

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
    pub pending_parse: bool,
    /// `+0x22c` 待滚到尾（追加器置标＝视区保持标；消费谓词见 [`Self::scroll_fill`]）。
    pub pending_scroll_tail: bool,
    /// `+0x230` 缓存文本（`None`＝空指针）。
    pub cache_text: Option<String>,
    /// `+0x30` 字体槽。
    pub font: TextAreaFont,
    /// apply[24] 绑定的滚动条子定义名（`def+0x19c`；绑定趟命中才置，负例清空——
    /// 增补四事实⑥）。
    pub scroll_child_name: Option<String>,
    /// 内嵌滚动条布局态（`+0x20c` 子帧；ctor 终态见 [`ScrollBarState::new`]）。
    pub scrollbar: ScrollBarState,
    /// `+0x200` 行框数（行构建 `FUN_6f0b5c90` 按行预算落）。
    pub row_frame_count: usize,
    /// 行框填串产物（行框 k ↔ [`Self::row_frames`][k]；`None`＝`vt+0xd0` 隐藏——
    /// 增补四事实⑤ 填行；原版行框为 `CTextFrame` 对象，本模型只承载串）。
    pub row_frames: Vec<Option<String>>,
    /// 审计日志（非原版字段）。
    pub log: Vec<String>,
}

impl Default for TextAreaState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests;
