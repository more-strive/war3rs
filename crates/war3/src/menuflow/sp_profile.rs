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
//!   **建档支全序**（体级复读）＝档案链 [`crate::glue::cases::PROFILE_ADD_CHAIN`]＋
//!   `(**[this+0x284]+0x10c)(0)`（AddProfileButton 使能写 0）＋`FUN_6f2ec6b0(1,1)`；
//!   **已存在→全落空**（无弹窗无请求）。
//! - **建档支链序**（E-0122 增补〔SP4ROWS-EV〕事实⑧⑪＋raw 体级复读；本窗 2026-12-10
//!   SP4ROWS-W 接线）：`FUN_6f209e60(name)`（盘面新建＋单例追加，落盘链见
//!   [`crate::glue::profile_store`]）→`FUN_6f229930(name,0)`（**按名选当前档**＝勘误②，
//!   非「清域」）→`FUN_6f2de470`（行生成，见 [`Self::rebuild_rows`]）→
//!   `(**[+0x284]+0x10c)(0)`→`FUN_6f2f0f60`（刷新批站＝[单例+4]>0 setg→8 站
//!   vt+0x10c〔勘误③＝焦点位传播器；实参原样承载不派生显隐〕）→`FUN_6f2ec6b0(1,1)`。
//! - **行生成**（事实⑪，`FUN_6f2de470` 体级全解）：slot94 全清→`FUN_6f2e8d20(this,"")`
//!   清 `+0x2b4` ProfileNameText→逐行 `FUN_6f215540(entry,−1)`＋`[List vt+0x164](item,−1)`
//!   （−1＝尾追加，E-0160① 索引感知插入同族）→`i==0 ∨ Storm!509(entry,当前)==0`→
//!   ProfileNameText=entry＋`[List vt+0x14c](i,0)`（SelectIndex；flag=0 无附加刷新）。
//!   首行先选、当前档匹配项后覆盖（C-SP4ROW-2 向量 {A,B,C} 当前 B）。
//! - **Delete**（同上；体 `FUN_6f2cdf80`）：`FUN_6f291d50()` 选中档非空 → 取串 0x200＋
//!   `Ordinal_578(buf,0x200,fmt,name@row+8)`＋`FUN_6f29e8f0(0xe,this,2,4,1)`；**空选中→全落空**。
//!   选中档真身（事实⑫）＝`[List+0x1f4]` 节点→`[节点+8]` item＝**档名串指针**。
//! - **弹窗实参语义**（E-0246 事实②）：p1＝回投令牌、p2＝回投目标（本族＝屏 4）、
//!   p3＝`FUN_6f29c500` 模板选择 {0,1,2,3}（2＝question）、p4→单例 `[0x61]`、p5≠0→`FUN_6f30ecd0`。
//! - **按钮绑定**：E-0166 事实② 槽 55 三元组（Add=7/`+0x284`、Delete=8/`+0x288`、Select=9/`+0x28c`）。
//!
//! # 机械/语义转录说明
//!
//! 本模块只落**已证实分支**：编辑框输入（`CEditBox` 槽 20/21 字符与编辑键、`SetMaxChars`
//! 字节门、`UpdateTextInset` 容器）＋Add/Delete 两体逐支路由＋档案集合单例（扫描装载/
//! 按名查选，[`crate::glue::profile_store`] 单源）＋行生成（[`Self::rebuild_rows`]，
//! 列表行/标题/选中三态状态级承载——运行期 List 帧＝工厂输出无 FDF 帧，屏上渲染沿留）
//! ＋选中档端口（[`ProfileBoardState::selected`]＝`FUN_6f291d50` 端口）。确认后的实际
//! 删除不入本模块（沿留）。
//!
//! # 未决（显式保留，不造替身）
//!
//! ① 编辑框三事件注册站（0xa/0x6/0xb）语义；②`[editbox+0x204]` 字段；③`FUN_6f0aedf0`
//! 体（「新名域」读法＝本屏编辑框文本，体级未取证）；④两处取串的本地化键（弹窗文案
//! Pending，显示面按 [`crate::glue::popupface::DisplayLink::Unverified`] 处理）；⑤屏 4 编辑框
//! 初始焦点；⑥`(**[+0x284]+0x10c)(0)` 的 `0` 语义（禁用/使能）与屏 4 命中候选使能落面
//! 〔批站 `vt+0x10c` 实参同口径＝勘误③ 焦点位传播器，原样承载〕；⑦确认后实际删除与
//! 落盘（E-0026 `ProfileInternal`）；⑧进屏侧行生成触发站（`FUN_6f2de470` 的 slot55/ctor
//! 域调用站未逐句——case 0xc/0xe/Add 三站在档，进屏边沿＝本窗按派工令承载）；⑨case 0xc
//! （按选中行选当前 `FUN_6f2dc060`）触发注册未知→不接；⑩取串 id 0x49 存储域（跨进程
//! 缺省选档）与 `FUN_6f153f60` 存档目录推导链（E-0039 邻接）沿留。

use crate::fdf::cframe::{FrameArena, FrameId};
use crate::fdf::layout::LayoutRect;
use crate::fdf::tree::FrameTree;
use crate::glue::campaign::CampaignCatalog;
use crate::glue::cases::{
    PopupArgs, PROFILE_ADD_BUTTON_ENABLE_WRITE, PROFILE_ADD_MODE_NOTIFY, PROFILE_ADD_POPUP,
    PROFILE_DELETE_POPUP, PROFILE_EDIT_FIELD_204_VALUE, PROFILE_EDIT_INITIAL_TEXT,
    PROFILE_EDIT_MAX_CHARS, PROFILE_STRING_BUFFER_SIZE,
};
use crate::glue::profile_store::{AddDiskJournal, CreateProfileParams, ProfileStore};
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

/// case7 建档支落盘上下文（产品接线显式入参；生产由 runtime 泵自 `campaign_rt`/
/// gamedir 组装，测试覆写临时目录——`FUN_6f153f60` 推导链沿留，见模块未决⑩）。
pub struct AddContext<'a> {
    /// 存档目录基（`"%sSave\Profile%d"` 的 `%s`，尾带分隔符）。
    pub install_root: &'a str,
    /// 战役版本（节名/掩码域）。
    pub version: u32,
    /// 战役目录（DefaultOpen 掩码＋校验界计数源）。
    pub catalog: &'a CampaignCatalog,
    /// 磁盘可用字节（`FUN_6f211aa0` 门入参；`None`＝生产查询原语沿留，调用层
    /// 结构化日志）。
    pub available_bytes: Option<u64>,
}

/// 屏 4 档案板运行态（`NewProfileEditBox` `+0x27c` 对象＋两体路由＋档案集合/列表态）。
#[derive(Debug, Clone)]
pub struct ProfileBoardState {
    /// `CEditBox` 运行态（`+0x27c`）：`max_chars=0xf`、初始文本空串（槽 55 两站实参）。
    pub edit: EditBoxState,
    /// `[editbox+0x204] = 0` 写站值（字段语义未取证，未决②——按实参原样承载）。
    pub field_204: u32,
    /// 存档目录基（`"%sSave\"` 的 `%s`，尾带分隔符；`None`＝未推导〔未决⑩〕——
    /// 生产由 runtime 进屏钩自 gamedir 归一写站，测试覆写临时目录）。
    pub install_root: Option<String>,
    /// 单例已扫描旗（`FUN_6f214220` 惰性取形——进程一次；进屏边沿消费）。
    pub scanned: bool,
    /// 档案集合单例（`FUN_6f214220` 族；扫描装载/按名查选/落盘链单源＝
    /// [`crate::glue::profile_store`]）。
    pub store: ProfileStore,
    /// 列表行（`FUN_6f2de470` 产物；行条目＝档名串指针承载）。
    pub rows: Vec<String>,
    /// `+0x2b4` ProfileNameText 文本（`FUN_6f2e8d20` 承载；清标题/当前档名两站）。
    pub profile_name_text: String,
    /// 选中行（`FUN_6f291d50` 端口＝`[List+0x1f4]` 节点→`+8` item＝档名串；
    /// `Some(i)`＝rows 下标）。
    pub selected: Option<usize>,
    /// 最近一次 `(**[+0x284]+0x10c)(arg)` 使能写**实参**（`None`＝未写）：证据只给
    /// `arg=0`，`0` 的语义（禁用/使能）未取证——按实参原样承载，不派生布尔结论
    /// （未决⑥）。
    pub add_button_enable_write: Option<u32>,
    /// 最近一次刷新批站 `FUN_6f2f0f60` 的 `vt+0x10c` 实参（`None`＝未批）：实参＝
    /// `[单例+4]>0` setg 形（事实⑬；勘误③＝焦点位传播器 slot67）——8 站表
    /// [`crate::glue::cases::PROFILE_BATCH_FOCUS_FIELDS`]，实参原样承载不派生显隐。
    pub last_batch_focus_arg: Option<u32>,
    /// 最近一次分派结果（审计/验收读面）。
    pub last_outcome: Option<ProfileBoardOutcome>,
    /// 最近一次 `FUN_6f2ec6b0` 模式通知实参。
    pub last_mode_notify: Option<(u32, u32)>,
    /// 最近一次 case7 落盘 journal（C-SP4ROW-3；`None`＝未落盘）。
    pub last_add_disk: Option<AddDiskJournal>,
    /// 最近一次回车键读数（`CEditBox` 槽 21 `0x201` 分支在档；其登记事件语义未证，未决①）。
    pub last_enter_engine_key: Option<u32>,
    /// 行复选位（`档+0x48` 平行域·E-0273 事实⑤ `FUN_6f2975d0` 翻转承载；
    /// 与 `rows` 下标对齐——`rebuild_rows` 重建时同步重置。**行复选位初值
    /// 未取证**（E-0273 未决⑤）——重建按零值承载声明，翻转行为按事实⑤
    /// 逐站（翻转→写站→+0x210=1））。
    pub row_checked: Vec<bool>,
    /// 最近一次回车复选翻转尾写站实参（`this+0x210`＝恒 1·事实⑤尾站；
    /// `None`＝未发生）。
    pub last_row_toggle_mark: Option<u32>,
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
            install_root: None,
            scanned: false,
            store: ProfileStore::default(),
            rows: Vec::new(),
            profile_name_text: String::new(),
            selected: None,
            add_button_enable_write: None,
            last_batch_focus_arg: None,
            last_outcome: None,
            last_mode_notify: None,
            last_add_disk: None,
            last_enter_engine_key: None,
            row_checked: Vec::new(),
            last_row_toggle_mark: None,
        }
    }
}

impl ProfileBoardState {
    /// 新名域（`FUN_6f0aedf0` 端口；体级未取证，未决③）：本屏唯一文本源＝编辑框正文。
    pub fn new_name(&self) -> &str {
        &self.edit.text
    }

    /// 行生成（`FUN_6f2de470` 体级全序，E-0122 增补事实⑪；C-SP4ROW-2 形）：
    /// 清列表→清标题→逐行尾追加→`i==0 ∨ Storm!509(entry,当前)==0`→标题=entry＋
    /// 选中=`Some(i)`（`vt+0x14c(i,0)`；flag=0＝无附加刷新）。首行先选、当前档
    /// 匹配项后覆盖；当前档 getter＝`FUN_6f209810`（越界返 0 形→无匹配支）。
    pub fn rebuild_rows(&mut self) {
        let mut rows = Vec::with_capacity(self.store.rows.len());
        let mut title = String::new();
        let mut selected = None;
        let current = self.store.current_row().map(|r| r.name.clone());
        for (i, row) in self.store.rows.iter().enumerate() {
            rows.push(row.name.clone()); // `[List vt+0x164](item, −1)` 尾追加承载
            let hit = i == 0
                || current.as_deref().is_some_and(|c| {
                    crate::glue::profile_store::eq_ignore_case_ascii(&row.name, c)
                });
            if hit {
                title = row.name.clone(); // FUN_6f2e8d20(this, entry)
                selected = Some(i); // `[List vt+0x14c](i, 0)`
            }
        }
        self.rows = rows;
        self.profile_name_text = title;
        self.selected = selected;
        // 行复选位重建对齐（行生成 `FUN_6f2de470` slot94 全清→逐行新对象——
        // 旧复选态不存续；初值零值承载·未决⑤）。
        self.row_checked = vec![false; self.rows.len()];
    }

    /// 选中档名 getter（`FUN_6f291d50` 真身＝事实⑫：`[+0x1f4]` 节点→`+8` item＝
    /// 档名串指针；无选中/越界＝`None`——引擎越界选中由 SelectIndex 界测杜绝，
    /// 端口越界按无选中承载）。
    pub fn selected_row_name(&self) -> Option<&str> {
        self.selected
            .and_then(|i| self.rows.get(i).map(|s| s.as_str()))
    }

    /// 档案行回车复选翻转（`FUN_6f2975d0` 运行时接线·E-0273 事实⑤·R498
    /// R497 沿留①；事件门＝`event+0x10==0x201`）。
    ///
    /// 有选中→[`profile_row_enter_toggle`] 纯核翻转＋`row_checked[sel]` 写回＋
    /// 尾写站 `this+0x210=1`（[`Self::last_row_toggle_mark`] 审计）；无选中/
    /// 越界（端口越界按无选中承载·同 [`Self::selected_row_name`] 口径）→
    /// `None` 全落空。
    pub fn handle_row_enter(&mut self) -> Option<ProfileRowToggleOutcome> {
        let sel = self.selected?;
        let checked = *self.row_checked.get(sel)?;
        let outcome = profile_row_enter_toggle(PROFILE_ROW_TOGGLE_GATE, true, checked);
        if let Some(ProfileRowToggleOutcome::Toggled { new_value }) = outcome {
            self.row_checked[sel] = new_value;
            self.last_row_toggle_mark = Some(1);
        }
        outcome
    }

    /// 档案行矩形命中 → 获焦并把光标置于串尾（`CEditBox` 槽 24/15 焦点面；
    /// 对照屏 8 `PlayerNameEditBox` 同族实现 `LanJoinState::handle_mouse_press`）。
    ///
    /// 焦点舞步形（MENU-FOCUS2-W；E-0244④ 槽14 基座门＋E-0325 增补六事实㉓）：命中
    /// `NewProfileEditBox`＝槽14 覆写 `0x6f0afa70` 接受支（`set_focused(true)` 含
    /// `FUN_6f0b0260(1)` 弹层显隐＝光标帧显＋闪烁相位重启）；**未命中零焦点写**——
    /// 空白处按下＝屏根 CSimpleFrame 槽14 `0x6f0b9b50` rect 自测（无子命中无舞步）／
    /// CScreenFrame thunk 族尾跳 fire 重派发，均不变焦点（R174 沿留「屏 4 空白处
    /// 点击焦点面」粗模型 `set_focused(false)` 撤销）。命中注册按钮/列表行（Add/
    /// Delete/SelectProfileButton/档案列表）的焦点移交由 `consume_click` 屏 4 支承载
    /// （按钮/行帧 ctor 无域B bit7 站＝E-0169④ 普查⇒槽43 试接接受→旧焦点槽44 失焦）。
    pub fn handle_press_at(&mut self, rect: [f32; 4], x: f32, y: f32) -> bool {
        let inside = x >= rect[0] && x <= rect[2] && y >= rect[1] && y <= rect[3];
        if inside {
            self.edit.set_focused(true);
            self.edit.caret_click();
            self.edit.cursor = self.edit.text.len();
            return true;
        }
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
    ///
    /// 建档支链序（体级复读＋SP4ROWS-EV 事实⑧⑪）：`FUN_6f209e60(name)`〔盘面
    /// 新建＋追加，落盘链＝[`ProfileStore::create_and_append`]〕→`FUN_6f229930
    /// (name,0)`〔按名选当前＝勘误②〕→`FUN_6f2de470`〔[`Self::rebuild_rows`]〕→
    /// `(**[+0x284]+0x10c)(0)`→`FUN_6f2f0f60`〔批站实参＝行数>0 setg 形，勘误③
    /// 原样承载〕→`FUN_6f2ec6b0(1,1)`。落盘失败（NoFreeSlot/写败/空间门）不改
    /// 支路＝转录形（体不检 `FUN_6f209e60` 返回值）。
    pub fn add_from_edit(&mut self, ctx: AddContext<'_>) -> ProfileBoardOutcome {
        let name = self.new_name().to_string();
        let outcome = if name.is_empty() {
            // `Ordinal_506(name)==0` → `FUN_6f090b00(0x200)`＋`FUN_6f29e8f0(0x1c,this,0,4,1)`。
            ProfileBoardOutcome::AddNameEmpty {
                popup: PROFILE_ADD_POPUP,
                string_buffer: PROFILE_STRING_BUFFER_SIZE,
            }
        } else if self.store.find_row(&name).is_some() {
            // `FUN_6f222d20(name)!=0` → 体不入 else 支：无弹窗、无建档、无通知
            // （Storm!509 ASCII 大小写不敏感）。
            ProfileBoardOutcome::AddNameExists { name: name.clone() }
        } else {
            // 建档支：`FUN_6f209e60(name)`（盘面新建＋单例追加；journal 见
            // [`Self::last_add_disk`]）→`FUN_6f229930(name,0)`→`FUN_6f2de470`→
            // `(+0x284)+0x10c(0)`→`FUN_6f2f0f60`→`FUN_6f2ec6b0(1,1)`。
            let journal = self.store.create_and_append(CreateProfileParams {
                install_root: ctx.install_root,
                name: &name,
                version: ctx.version,
                catalog: ctx.catalog,
                available_bytes: ctx.available_bytes,
            });
            self.last_add_disk = Some(journal);
            self.store.select_by_name(Some(&name));
            self.rebuild_rows();
            self.add_button_enable_write = Some(PROFILE_ADD_BUTTON_ENABLE_WRITE);
            // `FUN_6f2f0f60`：实参＝`[单例+4]>0` setg 形（事实⑬；勘误③＝焦点位
            // 传播器——实参原样承载，不派生显隐结论）。
            self.last_batch_focus_arg = Some(u32::from(!self.rows.is_empty()));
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

    /// Delete 体 `FUN_6f2cdf80`（E-0273 事实⑤；逐支照录）。选中档名源＝列表行
    /// item（事实⑫ `row+8`）；选中为空/越界即全落空。
    pub fn delete_from_selection(&mut self) -> ProfileBoardOutcome {
        let outcome = match self.selected_row_name() {
            Some(name) => ProfileBoardOutcome::DeleteConfirm {
                name: name.to_string(),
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
        self.caret_overlay_xy(
            tree,
            rect_px,
            crate::fdf::layout::UiScale::uniform(ui_scale),
        )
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

// ═══════════════════════════════════════════════════════════════════════
// E-0273 事实⑤ 余面（2026-12-19 MENU-CSCREENS-W 增补）：档案行回车复选翻转
// ＋Options 档案选择应用族＋三装备链——纯核级承载（`ProfileBoardState` 结构
// 不动：行级复选位与装备链的屏对象域在产品结构外，运行时接线沿留）。
// ═══════════════════════════════════════════════════════════════════════

/// 回车键档案行复选翻转体（`FUN_6f2975d0`；E-0273 事实⑤）。
pub const PROFILE_ROW_ENTER_TOGGLE: u32 = 0x6f29_75d0;
/// 复选翻转事件门值（`event+0x10==0x201`；事实⑤）。
pub const PROFILE_ROW_TOGGLE_GATE: u32 = 0x201;
/// 行对象复选位字段（`档+0x48`；事实⑤）。
pub const PROFILE_ROW_CHECK_FIELD: u32 = 0x48;
/// 复选位写站体（`FUN_6f28cd40(新值)`；事实⑤）。
pub const PROFILE_ROW_CHECK_NOTIFY: u32 = 0x6f28_cd40;
/// 翻转尾写站字段（`this+0x210=1`；事实⑤——与 [`crate::glue::credits_launch`]
/// 装载目标 `+0x210` 同偏移异域：彼＝装载请求第 8 参，此＝档案屏对象写站，
/// 两域独立承载）。
pub const PROFILE_ROW_TOGGLE_MARK_FIELD: u32 = 0x210;
/// `ProfileNameText` 清/写体（`FUN_6f2e8d20`；事实⑤ ViewReplay 链——行生成域
/// [`ProfileBoardState::rebuild_rows`] 同体引用）。
pub const PROFILE_TEXT_APPLY: u32 = 0x6f2e_8d20;
/// 战役进度族两件（`FUN_6f20fc20`/`FUN_6f20d830`；事实⑤映射表——LoadSaved
/// 链与刷新批站实参同源域，[`crate::glue::assetreg`] 同址表在档）。
pub const CAMPAIGN_PROGRESS_A: u32 = 0x6f20_fc20;
pub const CAMPAIGN_PROGRESS_B: u32 = 0x6f20_d830;
/// Skirmish 装备链体（`FUN_6f2dd2c0`；事实⑤＝屏 4 case 0x0b handler，
/// [`crate::glue::cases::single_player`] 案表在档）。
pub const SKIRMISH_ARM_BODY: u32 = 0x6f2d_d2c0;
/// ViewReplay 装备链体（`FUN_6f2dc060`；事实⑤＝case 0x0c handler）。
pub const VIEWREPLAY_ARM_BODY: u32 = 0x6f2d_c060;
/// LoadSaved 装载链体（`FUN_6f2cdf10`；事实⑤＝case 0x0e handler；
/// [`crate::glue::assetreg::QUEUE_CONSUMERS`] 同址）。
pub const LOADSAVED_ARM_BODY: u32 = 0x6f2c_df10;
/// LoadSaved 装载链事件门（`event+0x10==1`；事实⑤）。
pub const LOADSAVED_GATE_EVENT: u32 = 1;
/// LoadSaved 战役进度零通知实参（`FUN_6f2ec6b0(0,1)`；事实⑤）。
pub const LOADSAVED_ZERO_PROGRESS_NOTIFY: (u32, u32) = (0, 1);

/// 档案行回车复选翻转结果（事实⑤逐站）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileRowToggleOutcome {
    /// 复选位翻转＋写站（`FUN_6f28cd40(新值)`＋`this+0x210=1`）。
    Toggled { new_value: bool },
}

/// 档案行回车复选翻转纯核（`FUN_6f2975d0`；事实⑤逐站）。
///
/// 入参＝事件码、有无选中（[`crate::glue::cases::FN_PROFILE_SELECTED_ROW`]
/// 读数代理）、当前复选位（`档+0x48`）；返 `None`＝门未过或无选中
/// （无选中支落空——与 Delete 体空选中全落空同族读法）。
pub fn profile_row_enter_toggle(
    event: u32,
    has_selection: bool,
    checked_48: bool,
) -> Option<ProfileRowToggleOutcome> {
    if event != PROFILE_ROW_TOGGLE_GATE || !has_selection {
        return None;
    }
    Some(ProfileRowToggleOutcome::Toggled {
        new_value: !checked_48,
    })
}

/// Options case0x17/0x18 档案选择应用族步骤序（事实⑤：`+0x1ec` 选中存档＋
/// `FUN_6f29bdd0`＋边界内 `FUN_6f0e3290`；体语义未转录——步骤形状承载，
/// 不派生判定序；`FUN_6f29bdd0`＝[`crate::glue::evtrt::opttabs`]
/// `PROFILE_APPLY_VA` 同体、`FUN_6f0e3290`＝[`crate::glue::evtrt::targets`]
/// `CANCEL_REFRESH` 同体 Options 域读面）。
pub const OPTIONS_PROFILE_APPLY_STEPS: [&str; 3] = [
    "selected(+0x1ec)",
    "apply(FUN_6f29bdd0)",
    "bounds(FUN_6f0e3290)",
];
/// Options 选中存档字段（`+0x1ec`；事实⑤）。
pub const OPTIONS_PROFILE_SELECTED_FIELD: u32 = 0x1ec;

/// Skirmish 装备链分派结果（事实⑤：当前档 `FUN_6f222d80` 存在性→
/// `+0x284` 对象 `vt+0x10c(0/1)` 显隐——读法＝存在→0／不存在→1，
/// [`crate::glue::cases::PROFILE_ADD_BUTTON_ENABLE_WRITE`] 注释类比参照
/// 同源；`0` 的显隐语义未取证按实参原样承载）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkirmishArmOutcome {
    /// 当前档存在→`vt+0x10c(0)`。
    ExistsWrite0,
    /// 当前档不存在→`vt+0x10c(1)`。
    MissingWrite1,
}

/// Skirmish 装备链纯核（事实⑤；`FUN_6f222d80`＝
/// [`crate::glue::profile_store::FN_ROW_INDEX`] 同体）。
pub fn skirmish_arm(current_profile_exists: bool) -> SkirmishArmOutcome {
    if current_profile_exists {
        SkirmishArmOutcome::ExistsWrite0
    } else {
        SkirmishArmOutcome::MissingWrite1
    }
}

/// ViewReplay 装备链步骤序（事实⑤：选中档 `+8` 取名→`FUN_6f214220(名,0)`＋
/// `FUN_6f229930(名,0)`〔勘误②＝按名选当前档〕＋`FUN_6f2e8d20`＋`FUN_6f2f0f60`）。
pub const VIEWREPLAY_ARM_STEPS: [&str; 4] = [
    "fetch(FUN_6f214220(name,0))",
    "select(FUN_6f229930(name,0))",
    "text_apply(FUN_6f2e8d20)",
    "refresh_batch(FUN_6f2f0f60)",
];

/// ViewReplay 装备链纯核（事实⑤；无选中→空序＝链不入）。
pub fn viewreplay_arm_steps(has_selection: bool) -> &'static [&'static str] {
    if has_selection {
        &VIEWREPLAY_ARM_STEPS
    } else {
        &[]
    }
}

/// LoadSaved 装载链分派结果（事实⑤逐站）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadSavedArmOutcome {
    /// `event+0x10 != 1`＝门未过（事实⑤门逐字；门零支落空）。
    GateBlocked,
    /// 门过：档案链＋装备链复用＋战役进度判定后按进度值分派。
    Armed {
        /// 战役进度值（`FUN_6f20d830()` 读数透传）。
        campaign_progress: u32,
        /// 进度 `==0`→`FUN_6f2ec6b0(0,1)` 通知发生。
        zero_progress_notify: bool,
    },
}

/// LoadSaved 装载链纯核（事实⑤：门→`FUN_6f214220`＋`FUN_6f20fc20`＋
/// `FUN_6f2de470`＋`FUN_6f2f0f60`＋[`SKIRMISH_ARM_BODY`] 复用＋
/// `FUN_6f20d830()` 进度判定→`==0`→通知）。
pub fn loadsaved_arm(event: u32, campaign_progress: u32) -> LoadSavedArmOutcome {
    if event != LOADSAVED_GATE_EVENT {
        return LoadSavedArmOutcome::GateBlocked;
    }
    LoadSavedArmOutcome::Armed {
        campaign_progress,
        zero_progress_notify: campaign_progress == 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glue::campaign::CampaignCatalog;
    use crate::glue::cases::{
        FN_PROFILE_EXISTS, FN_PROFILE_NEW_NAME, FN_PROFILE_SELECTED_ROW, PROFILE_ADD_HANDLER,
        PROFILE_BATCH_FOCUS_FIELDS, PROFILE_DELETE_HANDLER, PROFILE_EDIT_EVENT_BINDS,
        PROFILE_NAME_TEXT_FIELD, PROFILE_REFRESH_BATCH, PROFILE_ROW_NAME_OFFSET,
        PROFILE_ROW_REBUILD,
    };
    use crate::glue::profile_store::ProfileRow;

    /// 合成战役目录（T4/T5 落盘向量域：一役 DefaultOpen 一役锁定）。
    fn synthetic_catalog() -> CampaignCatalog {
        CampaignCatalog::parse(
            "[index]\nCampaignList=CampA,CampB\n[CampA]\nDefaultOpen=1\n[CampB]\nDefaultOpen=0\n",
        )
    }

    /// Add 上下文（内联单测域：临时根＋2 役目录；available=None＝门跳过）。
    fn add_ctx<'a>(root: &'a str, catalog: &'a CampaignCatalog) -> AddContext<'a> {
        AddContext {
            install_root: root,
            version: 1,
            catalog,
            available_bytes: None,
        }
    }

    fn row(name: &str) -> ProfileRow {
        ProfileRow {
            name: name.to_string(),
            full_path: String::new(),
            dir_path: String::new(),
        }
    }

    fn board_with(names: &[&str]) -> ProfileBoardState {
        let mut b = ProfileBoardState::default();
        b.store.rows = names.iter().map(|n| row(n)).collect();
        // 列表行同步注入（FUN_6f2de470 产物域；不触发 rebuild，保持行生成
        // 向量测试的中间态可控）。
        b.rows = names.iter().map(|s| s.to_string()).collect();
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
        // SP4ROWS-EV 链 VA（事实⑧⑪⑬）：行生成/刷新批站＋批站 8 站表＋标题字段。
        assert_eq!(crate::glue::profile_store::FN_SINGLETON, 0x6f21_4220);
        assert_eq!(PROFILE_ROW_REBUILD, 0x6f2d_e470);
        assert_eq!(PROFILE_REFRESH_BATCH, 0x6f2f_0f60);
        assert_eq!(PROFILE_NAME_TEXT_FIELD, 0x2b4);
        assert_eq!(
            PROFILE_BATCH_FOCUS_FIELDS,
            [0x28c, 0x288, 0x2b0, 0x294, 0x298, 0x29c, 0x2a4, 0x2ac],
            "vt+0x10c 批站 8 站表（事实⑬＝摘要 F1 汇编恰 8 站）"
        );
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
        let catalog = synthetic_catalog();
        let mut b = board_with(&[]);
        let out = b.add_from_edit(add_ctx("Z:\\nonexistent-root", &catalog));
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
        assert!(b.last_add_disk.is_none(), "空名支不落盘");
    }

    #[test]
    fn add_existing_name_is_silent() {
        let catalog = synthetic_catalog();
        let mut b = board_with(&["Hero"]);
        b.edit.set_text("Hero");
        let out = b.add_from_edit(add_ctx("Z:\\nonexistent-root", &catalog));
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
        assert!(b.last_add_disk.is_none(), "已存在支不落盘");
    }

    #[test]
    fn add_existing_name_ignores_case_per_storm509() {
        // FUN_6f222d20 比较原语＝Storm!509 `_strnicmp`（ASCII 大小写不敏感，事实⑧）。
        let catalog = synthetic_catalog();
        let mut b = board_with(&["Hero"]);
        b.edit.set_text("hErO");
        assert_eq!(
            b.add_from_edit(add_ctx("Z:\\nonexistent-root", &catalog)),
            ProfileBoardOutcome::AddNameExists {
                name: "hErO".into()
            }
        );
    }

    #[test]
    fn add_new_name_walks_creation_chain() {
        let catalog = synthetic_catalog();
        let temp = std::env::temp_dir().join(format!("war3-sp4-add-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp);
        // Save\ 预建（引擎环境不变量＝存档目录恒在；FUN_6f20a6b0 体沿留＝
        // 单层建目录，缺席＝写败形）。
        std::fs::create_dir_all(temp.join("Save")).expect("temp root");
        let root = format!("{}\\", temp.display());
        let mut b = board_with(&["Others"]);
        b.edit.set_text("Hero");
        let out = b.add_from_edit(add_ctx(&root, &catalog));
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
            "`vt+0x10c(0)` 实参原样承载（0 的语义未证，未决⑥）"
        );
        // 建档支链序产物：journal＋选当前＋行生成＋批站实参（FUN_6f209e60→
        // FUN_6f229930(name,0)→FUN_6f2de470→FUN_6f2f0f60 序，事实⑧⑪⑬）。
        match b.last_add_disk.as_ref().expect("disk journal") {
            AddDiskJournal::Created { dir_name, write_ok } => {
                assert_eq!(dir_name, "Profile1", "首个空位＝Profile1");
                assert!(write_ok, "写 sink 成功形");
            }
            other => panic!("unexpected disk journal {other:?}"),
        }
        assert_eq!(b.store.current_row().map(|r| r.name.as_str()), Some("Hero"));
        assert_eq!(b.rows, ["Others".to_string(), "Hero".to_string()]);
        assert_eq!(b.profile_name_text, "Hero", "行生成终值＝当前档名");
        assert_eq!(b.selected, Some(1), "509 命中行选中");
        assert_eq!(b.last_batch_focus_arg, Some(1), "批站实参＝行数>0 setg 形");
        // 磁盘面：Profile1\Campaigns.w3p 在盘（只读校验）。
        let w3p = temp.join("Save\\Profile1\\Campaigns.w3p");
        assert!(w3p.is_file(), "w3p 落盘于 {:?}", w3p);
        let _ = std::fs::remove_dir_all(&temp);
    }

    #[test]
    fn rebuild_rows_abc_current_b_is_c_sp4row2_vector() {
        // C-SP4ROW-2 契约向量：单例 {A,B,C}、当前=B → 三行全插、标题终值=B、
        // 选中行=B 下标（i==0 先选 A 再被 B 覆盖；期望值自契约文本非实现输出）。
        let mut b = ProfileBoardState::default();
        b.store.rows = [row("A"), row("B"), row("C")].to_vec();
        b.store.select_by_name(Some("B"));
        b.rebuild_rows();
        assert_eq!(b.rows, ["A".to_string(), "B".to_string(), "C".to_string()]);
        assert_eq!(b.profile_name_text, "B");
        assert_eq!(b.selected, Some(1));
        // 匹配＝Storm!509 ASCII 大小写不敏感（事实⑪ `Storm!509(entry,当前)==0`）。
        let mut b = ProfileBoardState::default();
        b.store.rows = [row("Alpha"), row("beta")].to_vec();
        b.store.select_by_name(Some("BETA"));
        b.rebuild_rows();
        assert_eq!(b.profile_name_text, "beta");
        assert_eq!(b.selected, Some(1));
        // 当前档越界（FUN_6f209810 jae 形）→ 仅首行先选。
        let mut b = ProfileBoardState::default();
        b.store.rows = [row("A"), row("B")].to_vec();
        b.store.current_index = 9;
        b.rebuild_rows();
        assert_eq!(b.profile_name_text, "A", "首行先选");
        assert_eq!(b.selected, Some(0));
        // 空单例 → 全清态。
        let mut b = ProfileBoardState::default();
        b.rebuild_rows();
        assert!(b.rows.is_empty());
        assert_eq!(b.profile_name_text, "");
        assert_eq!(b.selected, None);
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
    fn press_focuses_inside_and_keeps_outside() {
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
        // 焦点舞步形（MENU-FOCUS2-W；E-0244④）：点框外＝空白处屏根按下，槽14 无舞步
        // 零焦点写⇒焦点保持（E-0325 增补八沿留清账）；旧「点框外失焦」粗模型断言随
        // `handle_press_at` 舞步形改写作废。按钮命中失焦面由 `consume_click` 屏 4 支
        // 承载（相位近似注记见 `mouse.rs`）。
        assert!(!b.handle_press_at(rect, 5.0, 5.0));
        assert!(b.edit.focused, "点框外零焦点写＝焦点保持");
        assert!(b.edit.caret_visible);
    }

    // ── E-0273 事实⑤ 余面（MENU-CSCREENS-W 2026-12-19）：档案行回车复选＋
    //    Options 应用族＋三装备链 ──

    /// 档案行回车复选翻转（事实⑤）：门 0x201＋有选中→翻转；门未过/无选中
    /// →None；翻转尾写站字段 0x210 常量对。
    #[test]
    fn row_enter_toggle_branches() {
        assert_eq!(
            profile_row_enter_toggle(PROFILE_ROW_TOGGLE_GATE, true, false),
            Some(ProfileRowToggleOutcome::Toggled { new_value: true })
        );
        assert_eq!(
            profile_row_enter_toggle(PROFILE_ROW_TOGGLE_GATE, true, true),
            Some(ProfileRowToggleOutcome::Toggled { new_value: false })
        );
        assert_eq!(
            profile_row_enter_toggle(PROFILE_ROW_TOGGLE_GATE, false, false),
            None
        );
        assert_eq!(profile_row_enter_toggle(0x200, true, false), None);
        assert_eq!(PROFILE_ROW_TOGGLE_GATE, 0x201);
        assert_eq!(PROFILE_ROW_CHECK_FIELD, 0x48);
        assert_eq!(PROFILE_ROW_ENTER_TOGGLE, 0x6f29_75d0);
        assert_eq!(PROFILE_ROW_CHECK_NOTIFY, 0x6f28_cd40);
        assert_eq!(PROFILE_ROW_TOGGLE_MARK_FIELD, 0x210);
    }

    /// 回车复选运行时接线（R498·R497 沿留①）：`handle_row_enter` 有选中→
    /// `row_checked` 翻转写回＋尾写站 mark=1；无选中→None 零写；`rebuild_rows`
    /// 重建对齐（复选态重置·零值承载）。
    #[test]
    fn row_enter_toggle_wiring() {
        let mut b = ProfileBoardState::default();
        assert_eq!(b.row_checked, Vec::<bool>::new(), "缺省空域");
        // 造行（store 直填两档→rebuild 对齐；full_path/dir_path＝盘面域非本测面）。
        let row = |n: &str| crate::glue::profile_store::ProfileRow {
            name: n.into(),
            full_path: String::new(),
            dir_path: String::new(),
        };
        b.store.rows.push(row("A"));
        b.store.rows.push(row("B"));
        b.rebuild_rows();
        assert_eq!(b.rows, vec!["A".to_string(), "B".to_string()]);
        assert_eq!(b.row_checked, vec![false, false], "重建零值承载（未决⑤）");
        // 无选中→None 零写。
        b.selected = None;
        assert_eq!(b.handle_row_enter(), None);
        assert_eq!(b.last_row_toggle_mark, None);
        // 有选中（行 0）→翻转 false→true＋mark=1；再翻回。
        b.selected = Some(0);
        assert_eq!(
            b.handle_row_enter(),
            Some(ProfileRowToggleOutcome::Toggled { new_value: true })
        );
        assert_eq!(b.row_checked[0], true);
        assert_eq!(b.row_checked[1], false, "邻行零扰动");
        assert_eq!(b.last_row_toggle_mark, Some(1));
        assert_eq!(
            b.handle_row_enter(),
            Some(ProfileRowToggleOutcome::Toggled { new_value: false })
        );
        assert_eq!(b.row_checked[0], false);
        // 选中越界（端口越界按无选中承载）→None。
        b.selected = Some(9);
        assert_eq!(b.handle_row_enter(), None);
        assert_eq!(b.last_row_toggle_mark, Some(1), "落空不改写站");
        // rebuild 重置复选态（行生成 slot94 全清→新对象零值）。
        b.selected = Some(0);
        b.handle_row_enter();
        assert_eq!(b.row_checked[0], true);
        b.rebuild_rows();
        assert_eq!(b.row_checked, vec![false, false], "重建重置复选态");
    }

    /// Options 档案选择应用族步骤序＋字段（事实⑤）＋同体 join 常量对合。
    #[test]
    fn options_profile_apply_steps() {
        assert_eq!(OPTIONS_PROFILE_SELECTED_FIELD, 0x1ec);
        assert_eq!(
            OPTIONS_PROFILE_APPLY_STEPS,
            [
                "selected(+0x1ec)",
                "apply(FUN_6f29bdd0)",
                "bounds(FUN_6f0e3290)"
            ]
        );
        // 同体 join：opttabs::targets::PROFILE_APPLY_VA 与 evtrt::targets::CANCEL_REFRESH。
        assert_eq!(
            crate::glue::evtrt::opttabs::targets::PROFILE_APPLY_VA,
            0x6f29_bdd0
        );
        assert_eq!(crate::glue::evtrt::targets::CANCEL_REFRESH, 0x6f0e_3290);
    }

    /// Skirmish 装备链（事实⑤＝存在→0/不存在→1 类比参照读法）。
    #[test]
    fn skirmish_arm_polarity() {
        assert_eq!(skirmish_arm(true), SkirmishArmOutcome::ExistsWrite0);
        assert_eq!(skirmish_arm(false), SkirmishArmOutcome::MissingWrite1);
        assert_eq!(SKIRMISH_ARM_BODY, 0x6f2d_d2c0);
        // 同体 join：profile_store::FN_ROW_INDEX＝FUN_6f222d80。
        assert_eq!(crate::glue::profile_store::FN_ROW_INDEX, 0x6f22_2d80);
    }

    /// ViewReplay 装备链步骤序（事实⑤＋勘误②读法）＋无选中空序。
    #[test]
    fn viewreplay_arm_steps_table() {
        assert_eq!(
            viewreplay_arm_steps(true),
            &[
                "fetch(FUN_6f214220(name,0))",
                "select(FUN_6f229930(name,0))",
                "text_apply(FUN_6f2e8d20)",
                "refresh_batch(FUN_6f2f0f60)",
            ]
        );
        assert!(viewreplay_arm_steps(false).is_empty());
        assert_eq!(VIEWREPLAY_ARM_BODY, 0x6f2d_c060);
        assert_eq!(PROFILE_TEXT_APPLY, 0x6f2e_8d20);
    }

    /// LoadSaved 装载链（事实⑤）：门 1＋进度零通知 (0,1)。
    #[test]
    fn loadsaved_arm_gate_and_notify() {
        assert_eq!(loadsaved_arm(0, 5), LoadSavedArmOutcome::GateBlocked);
        assert_eq!(loadsaved_arm(2, 5), LoadSavedArmOutcome::GateBlocked);
        assert_eq!(
            loadsaved_arm(LOADSAVED_GATE_EVENT, 0),
            LoadSavedArmOutcome::Armed {
                campaign_progress: 0,
                zero_progress_notify: true
            }
        );
        assert_eq!(
            loadsaved_arm(LOADSAVED_GATE_EVENT, 3),
            LoadSavedArmOutcome::Armed {
                campaign_progress: 3,
                zero_progress_notify: false
            }
        );
        assert_eq!(LOADSAVED_ARM_BODY, 0x6f2c_df10);
        assert_eq!(LOADSAVED_GATE_EVENT, 1);
        assert_eq!(LOADSAVED_ZERO_PROGRESS_NOTIFY, (0, 1));
        assert_eq!(CAMPAIGN_PROGRESS_A, 0x6f20_fc20);
        assert_eq!(CAMPAIGN_PROGRESS_B, 0x6f20_d830);
        // 同体 join：assetreg::QUEUE_CONSUMERS 含 0x6f2c_df10。
        assert!(crate::assetreg::QUEUE_CONSUMERS.contains(&0x6f2c_df10));
    }
}
