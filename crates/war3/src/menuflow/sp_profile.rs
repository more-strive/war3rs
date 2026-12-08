//! 单人菜单屏 4 `ProfilePanel` 档案板交互（`NewProfileEditBox`→`AddProfile`/`DeleteProfile`）。
//!
//! # 证据契约
//!
//! - **编辑框初始化**（E-0166 事实② 槽 55 门结构＋原始汇编 `0x6f2bfb54..0x6f2bfb91`，
//!   `evidence/raw/out-20261112014252-e166a-bind55-fields-253c.json`）：三事件注册站
//!   `FUN_6f0b0130(editbox,0xa,this,1)`／`FUN_6f0b0170(editbox,0x6,this,1)`／
//!   `FUN_6f0b01b0(editbox,0xb,this,1)`（**语义未取证**，见未决①）→ `FUN_6f0b05f0(0xf)`
//!   ＝`SetMaxChars(15)`（E-0315 事实⑤ 写 `+0x1f0`）→ `FUN_6f0b0450(&DAT_6f950d90,1)`
//!    ＝`SetText("")`（E-0008⑥ `0x6f950d90`＝空串常量）→ `[editbox+0x204]=0`（字段语义
//!    未取证，未决②）。三站参数常量在 [`crate::glue::cases`]（`PROFILE_EDIT_*`）。
//! - **FDF 面**（`War3xLocal.mpq UI\FrameDef\Glue\SinglePlayerMenu.fdf` sha256
//!   `d8bb12302f980782034c39416c06b262c64fa304e9282ff13b5b30337cf4480d`；同档
//!   `StandardTemplates.fdf` sha256 `5abcba7ab502e5bb5f703eb6e6428aa557f675a4e626049b56fbf256c0c3d73a`）：
//!   `NewProfileEditBox`＝`EDITBOX`（`INHERITS WITHCHILDREN StandardEditBoxTemplate`：
//!   `Height 0.04`／`EditBorderSize 0.009`／`EditCursorColor 1 1 1`；本块 `Width 0.18`；
//!   `TabFocusNext "AddProfileButton"`；`EditTextFrame "NewProfileEditBoxText"`）＋子 `TEXT`
//!   `NewProfileEditBoxText` INHERITS `StandardEditBoxTextTemplate`（`FrameFont "MasterFont",
//!   0.015`／`FontColor 1 1 1`／`FontFlags "FIXEDSIZE"`）。语料**无** `EditMaxChars`/
//!   `EditText`/`FontJustification*` 覆盖 ⇒ 15 与空串两值来自槽 55 载体调用而非 FDF。
//! - **Add**（E-0122 事实④＋E-0273 事实⑤；体 `FUN_6f2c7060` 反编译在档
//!   `evidence/raw/out-20261111084415-e121a-spcases-376d.json`）：`FUN_6f0aedf0()` 取新名→
//!   `Ordinal_506(name)==0` → 取串 `FUN_6f090b00(0x200)`（E-0246 事实①＝按名取串原语）
//!   ＋`FUN_6f29e8f0(0x1c,this,0,4,1)`；否则 `FUN_6f214220`＋`FUN_6f222d20(name)==0`（不存在）→
//!   档案链 [`crate::glue::cases::PROFILE_ADD_CHAIN`] ＋ `(**[this+0x284]+0x10c)(0)`
//!   （AddProfileButton 使能写 0）＋`FUN_6f2ec6b0(1,1)`；**已存在→全落空**（无弹窗无请求）。
//! - **Delete**（同上；体 `FUN_6f2cdf80`）：`FUN_6f291d50()` 选中档非空 → 取串 0x200＋
//!   `Ordinal_578(buf,0x200,fmt,name@row+8)`＋`FUN_6f29e8f0(0xe,this,2,4,1)`；**空选中→全落空**。
//! - **弹窗实参语义**（E-0246 事实②）：p1＝回投令牌、p2＝回投目标（本族＝屏 4）、
//!   p3＝`FUN_6f29c500` 模板选择 {0,1,2,3}（2＝question）、p4→单例 `[0x61]`、p5≠0→`FUN_6f30ecd0`。
//! - **按钮绑定**：E-0166 事实② 槽 55 三元组（Add=7/`+0x284`、Delete=8/`+0x288`、Select=9/`+0x28c`）。
//!
//! # 机械/语义转录说明
//!
//! 本模块只落**已证实分支**：编辑框输入（`CEditBox` 槽 20/21 字符与编辑键、`SetMaxChars`
//! 字节门、`UpdateTextInset` 容器）＋Add/Delete 两体逐支路由。档案目录（`FUN_6f214220`
//! 族／E-0026 `ProfileInternal`）、档案行生成（`ProfileListContainer` ListBox）与确认后的
//! 实际删除**不在本模块**——分别以 [`ProfileBoardState::directory`]（内存端口）、
//! [`ProfileBoardState::selected`]（`FUN_6f291d50` 端口）与 [`ProfileBoardOutcome`] 显式承载。
//!
//! # 未决（显式保留，不造替身）
//!
//! ① 编辑框三事件注册站（0xa/0x6/0xb）语义；②`[editbox+0x204]` 字段；③`FUN_6f0aedf0`
//! 体（「新名域」读法＝本屏编辑框文本，体级未取证）；④两处取串的本地化键（弹窗文案
//! Pending，显示面按 [`crate::glue::popupface::DisplayLink::Unverified`] 处理）；⑤档案行
//! 生成与选中档端口实装；⑥确认后实际删除与落盘（E-0026 `ProfileInternal`）；⑦屏 4 编辑框
//! 初始焦点；⑧`(**[+0x284]+0x10c)(0)` 的 `0` 语义（禁用/使能）与屏 4 命中候选使能落面。

use crate::fdf::cframe::{FrameArena, FrameId};
use crate::fdf::layout::LayoutRect;
use crate::fdf::tree::FrameTree;
use crate::glue::cases::{
    PopupArgs, PROFILE_ADD_BUTTON_ENABLE_WRITE, PROFILE_ADD_MODE_NOTIFY, PROFILE_ADD_POPUP,
    PROFILE_DELETE_POPUP, PROFILE_EDIT_FIELD_204_VALUE, PROFILE_EDIT_INITIAL_TEXT,
    PROFILE_EDIT_MAX_CHARS, PROFILE_STRING_BUFFER_SIZE,
};
use crate::glue::widgets::EditBoxState;
use crate::render::frameui::{EditBoxCaretOverlay, EditBoxTextOverlay, WidgetRenderOverlay};

/// `NewProfileEditBox` 帧名（FDF 生效档；E-0166 事实②）。
pub const PROFILE_EDITBOX_FRAME: &str = "NewProfileEditBox";
/// 编辑框文字子帧名（FDF `EditTextFrame`；E-0334 事实③ 本地屏三件之一）。
pub const PROFILE_EDITBOX_TEXT_FRAME: &str = "NewProfileEditBoxText";
/// `StandardEditBoxTemplate.EditBorderSize 0.009`（`+0x220`；`UpdateTextInset` 容器内缩源）。
pub const PROFILE_EDIT_BORDER_UI: f32 = 0.009;
/// `StandardEditBoxTextTemplate.FrameFont "MasterFont", 0.015`——`EditTextFrame` 通道把
/// TEXT 定义的 `FontHeight` 写进 `+0x254`（E-0334 事实② 通道尾段）⇒ 本屏编辑框字号 0.015
/// （≠ 缺省档 0.012）。
pub const PROFILE_EDIT_TEXT_HEIGHT_UI: f32 = 0.015;

/// Add/Delete 两体的分派结果（逐支照录体控制流；显示面 Pending 见模块注记）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfileBoardOutcome {
    /// Add：`Ordinal_506(name)==0` ⇒ 取串 `buf=0x200`＋`FUN_6f29e8f0(0x1c,this,0,4,1)`。
    AddNameEmpty {
        popup: PopupArgs,
        string_buffer: u32,
    },
    /// Add：`FUN_6f222d20(name)!=0` ⇒ 分支全落空（无弹窗、无建档、无通知）。
    AddNameExists { name: String },
    /// Add：建档成功支（档案链＋使能写 0＋`FUN_6f2ec6b0(1,1)`）。
    AddAccepted {
        name: String,
        button_enable_write: u32,
        mode_notify: (u32, u32),
    },
    /// Delete：`FUN_6f291d50()==0` ⇒ 全落空（无弹窗）。
    DeleteNoSelection,
    /// Delete：有选中档 ⇒ 取串 `buf=0x200`＋`Ordinal_578(模板, name)`＋
    /// `FUN_6f29e8f0(0xe,this,2,4,1)`；`text=None`＝模板键未取证（未决④）。
    DeleteConfirm {
        name: String,
        popup: PopupArgs,
        string_buffer: u32,
        text: Option<String>,
    },
}

/// 屏 4 档案板运行态（`NewProfileEditBox` `+0x27c` 对象＋两体路由）。
#[derive(Debug, Clone)]
pub struct ProfileBoardState {
    /// `CEditBox` 运行态（`+0x27c`）：`max_chars=0xf`、初始文本空串（槽 55 两站实参）。
    pub edit: EditBoxState,
    /// `[editbox+0x204] = 0` 写站值（字段语义未取证，未决②——按实参原样承载）。
    pub field_204: u32,
    /// 档案目录端口（E-0026 `ProfileInternal` 产品接入位）：本窗只承载内存测试数据，
    /// 落盘/枚举语义不入本模块（未决⑥）。
    pub directory: Vec<String>,
    /// 选中档端口（`FUN_6f291d50` 返回值语义：`Some(idx)`＝行对象 `base+8` 名可取）：
    /// 档案行生成未接（未决⑤）⇒ 产品恒 `None`＝Delete 走「空选中→全落空」支。
    pub selected: Option<usize>,
    /// 最近一次 `(**[+0x284]+0x10c)(arg)` 使能写**实参**（`None`＝未写）：证据只给
    /// `arg=0`，`0` 的语义（禁用/使能）未取证——按实参原样承载，不派生布尔结论
    /// （未决⑧）。
    pub add_button_enable_write: Option<u32>,
    /// 最近一次分派结果（审计/验收读面）。
    pub last_outcome: Option<ProfileBoardOutcome>,
    /// 最近一次 `FUN_6f2ec6b0` 模式通知实参。
    pub last_mode_notify: Option<(u32, u32)>,
    /// 最近一次回车键读数（`CEditBox` 槽 21 `0x201` 分支在档；其登记事件语义未证，未决①）。
    pub last_enter_engine_key: Option<u32>,
}

impl Default for ProfileBoardState {
    fn default() -> Self {
        let mut edit = EditBoxState::default();
        // 槽 55 初始化两站（E-0166 事实②；FDF 无 EditMaxChars/EditText 覆盖）。
        edit.set_max_chars(PROFILE_EDIT_MAX_CHARS);
        edit.set_text(PROFILE_EDIT_INITIAL_TEXT);
        edit.border_size = PROFILE_EDIT_BORDER_UI;
        edit.set_text_height(PROFILE_EDIT_TEXT_HEIGHT_UI);
        Self {
            edit,
            field_204: PROFILE_EDIT_FIELD_204_VALUE,
            directory: Vec::new(),
            selected: None,
            add_button_enable_write: None,
            last_outcome: None,
            last_mode_notify: None,
            last_enter_engine_key: None,
        }
    }
}

impl ProfileBoardState {
    /// 新名域（`FUN_6f0aedf0` 端口；体级未取证，未决③）：本屏唯一文本源＝编辑框正文。
    pub fn new_name(&self) -> &str {
        &self.edit.text
    }

    /// 档案行矩形命中 → 获焦并把光标置于串尾（`CEditBox` 槽 24/15 焦点面；
    /// 对照屏 8 `PlayerNameEditBox` 同族实现 `LanJoinState::handle_mouse_press`）。
    /// 未命中返回 `false` 之前先失焦（点空白=失焦，原版失焦即 `FUN_6f0b0260(on=0)`）。
    pub fn handle_press_at(&mut self, rect: [f32; 4], x: f32, y: f32) -> bool {
        let inside = x >= rect[0] && x <= rect[2] && y >= rect[1] && y <= rect[3];
        if inside {
            self.edit.set_focused(true);
            self.edit.caret_click();
            self.edit.cursor = self.edit.text.len();
            return true;
        }
        self.edit.set_focused(false);
        false
    }

    /// 字符输入（`CEditBox` 槽 20 `FUN_6f0af3b0`→`FUN_6f0b0060`：`len+utf8 <= max_chars`
    /// 门；E-0315 事实⑤）。未聚焦不消费。
    pub fn handle_char(&mut self, ch: char) -> bool {
        if !self.edit.focused {
            return false;
        }
        self.edit.insert_char(ch)
    }

    /// 编辑键（`CEditBox` 槽 21 `FUN_6f0af7b0` 键表：ESC/回车/退格/删除/方向/Home/End；
    /// E-0315 事实⑤）。未聚焦不消费。回车只登记读数——其登记事件（0xa/0x6/0xb）语义
    /// 未取证（未决①），故不向屏派发 case。
    pub fn handle_edit_key(&mut self, engine_key: u32) -> bool {
        if !self.edit.focused {
            return false;
        }
        match engine_key {
            0x200 => {
                self.edit.set_focused(false);
                true
            }
            0x201 => {
                self.last_enter_engine_key = Some(engine_key);
                true
            }
            0x202 => self.edit.backspace(),
            0x209 => self.edit.delete(),
            0x204 => {
                self.edit.move_left();
                true
            }
            0x206 => {
                self.edit.move_right();
                true
            }
            0x20a => {
                self.edit.move_home();
                true
            }
            0x20b => {
                self.edit.move_end();
                true
            }
            _ => false,
        }
    }

    /// Add 体 `FUN_6f2c7060`（E-0122 事实④／E-0273 事实⑤；逐支照录）。
    pub fn add_from_edit(&mut self) -> ProfileBoardOutcome {
        let name = self.new_name().to_string();
        let outcome = if name.is_empty() {
            // `Ordinal_506(name)==0` → `FUN_6f090b00(0x200)`＋`FUN_6f29e8f0(0x1c,this,0,4,1)`。
            ProfileBoardOutcome::AddNameEmpty {
                popup: PROFILE_ADD_POPUP,
                string_buffer: PROFILE_STRING_BUFFER_SIZE,
            }
        } else if self.directory.iter().any(|p| p == &name) {
            // `FUN_6f222d20(name)!=0` → 体不入 else 支：无弹窗、无建档、无通知。
            ProfileBoardOutcome::AddNameExists { name: name.clone() }
        } else {
            // 建档支：profile 系调用序＋`(**[+0x284]+0x10c)(0)`＋`FUN_6f2ec6b0(1,1)`。
            self.add_button_enable_write = Some(PROFILE_ADD_BUTTON_ENABLE_WRITE);
            self.last_mode_notify = Some(PROFILE_ADD_MODE_NOTIFY);
            ProfileBoardOutcome::AddAccepted {
                name: name.clone(),
                button_enable_write: PROFILE_ADD_BUTTON_ENABLE_WRITE,
                mode_notify: PROFILE_ADD_MODE_NOTIFY,
            }
        };
        self.last_outcome = Some(outcome.clone());
        outcome
    }

    /// Delete 体 `FUN_6f2cdf80`（E-0273 事实⑤；逐支照录）。选中档为空即全落空。
    pub fn delete_from_selection(&mut self) -> ProfileBoardOutcome {
        let outcome = match self.selected.and_then(|i| self.directory.get(i)) {
            Some(name) => ProfileBoardOutcome::DeleteConfirm {
                name: name.clone(),
                popup: PROFILE_DELETE_POPUP,
                string_buffer: PROFILE_STRING_BUFFER_SIZE,
                // `Ordinal_578(buf,0x200,fmt,name@row+8)` 的 fmt＝取串结果；键未取证（未决④）。
                text: None,
            },
            None => ProfileBoardOutcome::DeleteNoSelection,
        };
        self.last_outcome = Some(outcome.clone());
        outcome
    }

    /// 主文字帧 `+0x254` 出字描述（旗标 0x3008／JustH Left／色 ctor 白；字号＝TEXT 定义
    /// `0.015`；容器＝`UpdateTextInset` 内缩矩形；滚动承载＝槽 66 缺省种子）。
    pub fn text_overlay(&self, rect_px: [f32; 4], ui_scale: f32) -> EditBoxTextOverlay {
        self.text_overlay_xy(rect_px, crate::fdf::layout::UiScale::uniform(ui_scale))
    }

    /// 分轴定标版 [`Self::text_overlay`]。
    pub fn text_overlay_xy(
        &self,
        rect_px: [f32; 4],
        ui_scale: crate::fdf::layout::UiScale,
    ) -> EditBoxTextOverlay {
        EditBoxTextOverlay {
            text: self.edit.text.clone(),
            container_px: self.edit.container_rect_px_xy(rect_px, ui_scale),
            font_height_ui: PROFILE_EDIT_TEXT_HEIGHT_UI,
            color: [1.0; 4],
            scroll: Some(
                crate::render::frameui::editbox_scroll_e0334b::EditBoxScrollCarrier::from_editbox(
                    self.edit.text.len(),
                    self.edit.cursor,
                ),
            ),
        }
    }

    /// 光标帧 `+0x258` 出字描述（`'|'` 字形、同字体同容器；`EditCursorColor 1 1 1`）。
    pub fn caret_overlay(
        &self,
        tree: &FrameTree,
        rect_px: [f32; 4],
        ui_scale: f32,
    ) -> Option<EditBoxCaretOverlay> {
        self.caret_overlay_xy(tree, rect_px, crate::fdf::layout::UiScale::uniform(ui_scale))
    }

    /// 分轴定标版 [`Self::caret_overlay`]。
    pub fn caret_overlay_xy(
        &self,
        tree: &FrameTree,
        rect_px: [f32; 4],
        ui_scale: crate::fdf::layout::UiScale,
    ) -> Option<EditBoxCaretOverlay> {
        let node = tree
            .nodes()
            .iter()
            .find(|n| n.name.as_deref() == Some(PROFILE_EDITBOX_FRAME));
        EditBoxCaretOverlay::new(
            self.edit.caret_visible,
            self.edit.text[..self.edit.cursor.min(self.edit.text.len())].to_string(),
            self.edit.container_rect_px_xy(rect_px, ui_scale),
            PROFILE_EDIT_TEXT_HEIGHT_UI,
            crate::render::frameui::editbox_cursor_color(node),
        )
    }
}

/// 屏 4 编辑框像素矩形（带自适应文字叠层的布局求值；`None`＝帧缺席）。
/// 旧形单轴包装（lib 面已走 `editbox_rect_px_xy`；测试锚仍在用）。
#[allow(dead_code)]
pub(super) fn editbox_rect_px(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host: LayoutRect,
    ui_scale: f32,
    overlay: &WidgetRenderOverlay<'_>,
) -> Option<[f32; 4]> {
    editbox_rect_px_xy(
        arena,
        tree,
        root,
        host,
        crate::fdf::layout::UiScale::uniform(ui_scale),
        overlay,
    )
}

/// 分轴定标版 [`editbox_rect_px`]。
pub(super) fn editbox_rect_px_xy(
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host: LayoutRect,
    ui_scale: crate::fdf::layout::UiScale,
    overlay: &WidgetRenderOverlay<'_>,
) -> Option<[f32; 4]> {
    let rects = crate::render::frameui::layout_px_rects_with_widgets_xy(
        arena, tree, root, host, ui_scale, overlay,
    );
    super::lan::find_rect_by_name(arena, &rects, PROFILE_EDITBOX_FRAME)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glue::cases::{
        FN_PROFILE_EXISTS, FN_PROFILE_NEW_NAME, FN_PROFILE_SELECTED_ROW, PROFILE_ADD_HANDLER,
        PROFILE_DELETE_HANDLER, PROFILE_EDIT_EVENT_BINDS, PROFILE_ROW_NAME_OFFSET,
    };

    fn board_with(directory: &[&str]) -> ProfileBoardState {
        let mut b = ProfileBoardState::default();
        b.directory = directory.iter().map(|s| s.to_string()).collect();
        b.edit.set_focused(true);
        b
    }

    #[test]
    fn slot55_init_pins_max_chars_and_empty_text() {
        let b = ProfileBoardState::default();
        // `SetMaxChars(0xf)`／`SetText(&空串常量,1)`／`[+0x204]=0`（E-0166 事实②）。
        assert_eq!(b.edit.max_chars, 0xf);
        assert_eq!(b.edit.text, "");
        assert_eq!(b.edit.cursor, 0);
        assert!(!b.edit.focused);
        assert_eq!(b.field_204, 0);
        assert_eq!(b.edit.border_size, 0.009);
        assert_eq!(b.edit.text_height, 0.015);
        // 三注册站（函数 VA, 事件号）逐字节照录。
        assert_eq!(
            PROFILE_EDIT_EVENT_BINDS,
            [
                (0x6f0b_0130, 0x0a),
                (0x6f0b_0170, 0x06),
                (0x6f0b_01b0, 0x0b)
            ]
        );
        // 两体 VA 与端口 VA 锚。
        assert_eq!(PROFILE_ADD_HANDLER, 0x6f2c_7060);
        assert_eq!(PROFILE_DELETE_HANDLER, 0x6f2c_df80);
        assert_eq!(FN_PROFILE_NEW_NAME, 0x6f0a_edf0);
        assert_eq!(FN_PROFILE_EXISTS, 0x6f22_2d20);
        assert_eq!(FN_PROFILE_SELECTED_ROW, 0x6f29_1d50);
        assert_eq!(PROFILE_ROW_NAME_OFFSET, 8);
    }

    #[test]
    fn max_chars_gate_is_byte_counted() {
        let mut b = board_with(&[]);
        // 15 字节上限（`len + utf8_bytes <= max_chars`）：ASCII 15 满、第 16 拒。
        for _ in 0..0xf {
            assert!(b.handle_char('A'));
        }
        assert_eq!(b.edit.text.len(), 0xf);
        assert!(!b.handle_char('B'), "16th byte rejected");
        assert_eq!(b.edit.text, "AAAAAAAAAAAAAAA");
        // 多字节按字节计：再清空后「档」3 字节 → 5 个＝15 字节，第 6 个拒。
        b.edit.set_text("");
        for _ in 0..5 {
            assert!(b.handle_char('档'));
        }
        assert_eq!(b.edit.text.len(), 0xf);
        assert!(!b.handle_char('案'));
        assert_eq!(b.edit.text.chars().count(), 5);
        // 未聚焦零消费。
        b.edit.set_focused(false);
        assert!(!b.handle_char('X'));
    }

    #[test]
    fn edit_keys_follow_slot21_table() {
        let mut b = board_with(&[]);
        for ch in "abc".chars() {
            assert!(b.handle_char(ch));
        }
        assert_eq!(b.edit.cursor, 3);
        assert!(b.handle_edit_key(0x204));
        assert!(b.handle_edit_key(0x204));
        assert_eq!(b.edit.cursor, 1);
        assert!(b.handle_edit_key(0x202)); // 退格 → 删 'a'
        assert_eq!(b.edit.text, "bc");
        assert!(b.handle_edit_key(0x20b)); // End
        assert_eq!(b.edit.cursor, 2);
        // Delete：游标在尾 ⇒ 无改动（承载＝`EditBoxState::delete()` 的 changed，
        // 与屏 8 `LanJoinState::handle_edit_key` 同形）。
        assert!(!b.handle_edit_key(0x209), "游标在尾＝无改动");
        assert_eq!(b.edit.text, "bc");
        assert!(b.handle_edit_key(0x20a)); // Home
        assert!(b.handle_edit_key(0x209));
        assert_eq!(b.edit.text, "c");
        // 回车：登记读数但不派发登记事件（未决①）。
        assert!(b.handle_edit_key(0x201));
        assert_eq!(b.last_enter_engine_key, Some(0x201));
        // ESC 失焦。
        assert!(b.handle_edit_key(0x200));
        assert!(!b.edit.focused);
        assert!(!b.handle_edit_key(0x202), "失焦后不消费编辑键");
    }

    #[test]
    fn add_empty_name_requests_0x1c_popup() {
        let mut b = board_with(&[]);
        let out = b.add_from_edit();
        assert_eq!(
            out,
            ProfileBoardOutcome::AddNameEmpty {
                popup: PROFILE_ADD_POPUP,
                string_buffer: 0x200,
            }
        );
        // `FUN_6f29e8f0(0x1c,this,0,4,1)`：p3=0（message 模板）、p4=4、p5=1。
        assert_eq!(PROFILE_ADD_POPUP.kind, 0x1c);
        assert_eq!(PROFILE_ADD_POPUP.mode, 0);
        assert_eq!(PROFILE_ADD_POPUP.p4, 4);
        assert_eq!(PROFILE_ADD_POPUP.p5, 1);
        assert!(b.last_mode_notify.is_none(), "空名支不通知");
        assert_eq!(b.add_button_enable_write, None, "空名支不写使能");
    }

    #[test]
    fn add_existing_name_is_silent() {
        let mut b = board_with(&["Hero"]);
        b.edit.set_text("Hero");
        let out = b.add_from_edit();
        assert_eq!(
            out,
            ProfileBoardOutcome::AddNameExists {
                name: "Hero".into()
            }
        );
        assert!(b.last_mode_notify.is_none());
        assert_eq!(
            b.add_button_enable_write, None,
            "已存在支不写使能（体全落空）"
        );
    }

    #[test]
    fn add_new_name_walks_creation_chain() {
        let mut b = board_with(&["Others"]);
        b.edit.set_text("Hero");
        let out = b.add_from_edit();
        assert_eq!(
            out,
            ProfileBoardOutcome::AddAccepted {
                name: "Hero".into(),
                button_enable_write: 0,
                mode_notify: (1, 1),
            }
        );
        assert_eq!(b.last_mode_notify, Some((1, 1)));
        assert_eq!(
            b.add_button_enable_write,
            Some(0),
            "`vt+0x10c(0)` 实参原样承载（0 的语义未证，未决⑧）"
        );
    }

    #[test]
    fn delete_without_selection_is_silent() {
        let mut b = board_with(&["Hero"]);
        let out = b.delete_from_selection();
        assert_eq!(out, ProfileBoardOutcome::DeleteNoSelection);
        assert_eq!(b.selected, None);
    }

    #[test]
    fn delete_with_selection_requests_question_popup() {
        let mut b = board_with(&["Hero", "Other"]);
        b.selected = Some(0);
        let out = b.delete_from_selection();
        match out {
            ProfileBoardOutcome::DeleteConfirm {
                name,
                popup,
                string_buffer,
                text,
            } => {
                assert_eq!(name, "Hero", "`Ordinal_578(...,row+8)` 取行名");
                assert_eq!(popup.kind, 0xe);
                assert_eq!(popup.mode, 2, "p3=2＝question 模板");
                assert_eq!(popup.p4, 4);
                assert_eq!(popup.p5, 1);
                assert_eq!(string_buffer, 0x200);
                assert!(text.is_none(), "模板键未取证（未决④）");
            }
            other => panic!("unexpected outcome {other:?}"),
        }
        // 选中越界＝无行（不造名）。
        b.selected = Some(9);
        assert_eq!(
            b.delete_from_selection(),
            ProfileBoardOutcome::DeleteNoSelection
        );
    }

    #[test]
    fn press_focuses_inside_and_blurs_outside() {
        let mut b = ProfileBoardState::default();
        let rect = [10.0, 10.0, 110.0, 50.0];
        assert!(!b.edit.focused);
        assert!(b.handle_press_at(rect, 20.0, 20.0));
        assert!(b.edit.focused);
        assert!(b.edit.caret_visible, "聚焦即光标帧显");
        b.edit.set_text("abc");
        b.edit.cursor = 0;
        assert!(b.handle_press_at(rect, 100.0, 40.0));
        assert_eq!(b.edit.cursor, 3, "点框内置光标于串尾");
        assert!(!b.handle_press_at(rect, 5.0, 5.0));
        assert!(!b.edit.focused, "点框外失焦");
        assert!(!b.edit.caret_visible);
    }
}
