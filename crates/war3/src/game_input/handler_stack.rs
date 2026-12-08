//! 注入链与 handler 栈（E-0335 INPUT-EV3 Q1 消费，2026-12-07 INPUT-W3；纯核
//! ——0x1a0065 信号→CGameUI slot3 使能门→[0x1b4] handler 转发→模式臂→
//! 存档栈顶 slot3 直调的闭环面；handler 切换体主干序＋存档栈两原语＋注入体
//! 三臂逐句；虚调用＝显式回调不冒充）。
//!
//! # 证据链（INPUT-EV3 Q1；static 摘要 Q1 节 30 断言背书）
//!
//! - **slot14 信号总装体**（FUN_6f367c70；[`super::layout_anchors::wf_slots::
//!   SLOT14_SIGNAL_ASSEMBLY`] 单一源）：先 0x6f09ba20 别名 thunk 试转发（返
//!   非零即出）→读四模式启用态（[game+0x210/214/218/220]→FUN_6f350bb0）→
//!   **FUN_6f366950(this, x=[事件+0x24], y=[事件+0x28], &[ebp-0x48] 八 dword
//!   光标信息结构, 选模式开关, 1)**→result（`dec eax; je→1 臂`）：==1＝3D 世界
//!   精灵/实体命中（`SpriteHit`，E-0313 INPUT-FHDRV-EV2 §E 业务名翻案；旧标签
//!   「命令卡按钮」勘正）→`'+wgh'` 分流 0x1a0065 臂；==2＝`TerrainHit` 3D 地面
//!   命中→0x1a0068 臂（发送侧构造，消费侧=[`super::modes::DragCompleteEvent`]）；
//!   其他/0＝`NoHit`。
//! - **0x1a0065 事件构造与注入**（真字节钉齐）：FUN_6f1fdaa0(光标信息域3
//!   handle) 非空门→**事件 ctor 0x6f35edb0**（栈 0xb0 对象；`push 0x1a0065;
//!   lea ecx,[ebp-0xb0]; call`）→域填充 [+0x1c..+0x23]=光标信息域4/5（movq）、
//!   [+0x24]=域6、**[+0x28]=[鼠标事件+0x14]（按键位）**（写站 0x6f367fa0
//!   `89 85 78 FF FF FF`）、[+0x34]=域2、[+0x38]=域3→发送门（slot14 arg0==0
//!   ∨ esi≠0 ∨ FUN_6f30e9a0()≠0→发 0x1a0065；否则构造 0x1a0068 替代）→
//!   **wf.slot4（[vt+0x10]，站 0x6f368013 `FF 50 10`）**。
//! - **wf 表路由→walk→CGameUI slot3**＝FUN_6f3519c0（键/状态总分发；
//!   `cmp [e+8],0x1a0065` 站 0x6f351b57）：**使能门 `[CGameUI+0x1ac]==0→返 0`**
//!   （站 0x6f351b93）→**转发 `[CGameUI+0x1b4]->slot3(事件)`**（读站
//!   0x6f351ba2、尾跳 [eax+0xc] 站 0x6f351bb2，实参=事件指针）。
//! - **输入处理器切换 FUN_6f356ac0(game, handler, flag)**＝[CGameUI+0x1b4]
//!   写方（写站 0x6f356be1 `mov [ebx],edi`；ebx=&[0x1b4] 站 0x6f356ae8）：
//!   旧 handler slot6 查询→音效 FUN_6f392200([game+0x420])→old slot10 取消→
//!   flag≠0∧old.slot7(1)≠0→**存档栈 push＝0x6f34cd50**（容器=[game+0x1b8]
//!   {+0 容量,+4 count,+8 arr}; *pVal=[0x1b4]）＝`arr[count++]=*pVal`（站
//!   0x6f34cd93/0x6f34cd9a）；new handler：slot6 查询→0x6f342ef0/0x6f346a60
//!   ([0x254])→[game+0x3fc]+0x1dc 门→slot9 查询==0→**FUN_6f356e50＝按存档
//!   栈顶恢复**（FUN_6f34f760→0x6f356ac0(game,0,栈顶)）。
//! - **存档栈顶取顶器 FUN_6f34f760**：`cmp [game+0x1bc],0`（计数）→
//!   `eax=[[game+0x1c0]+count*4-4]`（数组寻址站 0x6f34f773）。
//!   [game+0x1b8/0x1bc/0x1c0]＝内联数组容器 {容量,计数,基址} 三连续域。
//! - **注入体 0x6f3a0f50（CDragScroll 0x1a0065 臂）逐句**：[事件+0x28]∈{1,4}
//!   门（站 0x6f3a0f64 `8B 47 28 83 F8 01`、0x6f3a0f6c `83 F8 04`——0x28＝
//!   [wf 事件+0x14] 按键位：1=左/4=右）→FUN_6f373650([game+0x250]
//!   CDragScrollManager)→**FUN_6f34f760(game)≠0→`call [eax vt+0xc]`（站
//!   0x6f3a0f8c `FF 52 0C`——栈顶对象 slot3 直调，ecx=栈顶对象，实参=事件
//!   指针；不走 0x6f09b470 路由器、不经注册码改写）**。0x6f3a5da0（0x1a0064
//!   臂）同形＋尾 FUN_6f356e50 恢复；0x6f3a0fa0（CSignal 0x1a0065 臂）＝
//!   [e+0x28]==1→FUN_6f3a76d0(&[e+0x1c])→FUN_6f398520→FUN_6f356e50。
//! - **CGameUI 键分发主臂 0x6f3520f0 转发头段**：[0x1b4]≠0∧handler slot6≠0→
//!   转发 handler slot3；初始 handler＝[game+0x214]=CSelectMode（CGameUI ctor
//!   尾 0x6f34b6d8 push 1→0x6f34b6e2 call 0x6f356ac0——push 站=[`super::
//!   ability_button::CGAMEUI_INIT_HANDLER_PUSH_SITE`] 单一源）。
//!
//! # 边界（未证不实现，沿留）
//!
//! - **末跳**（e0335.md Q1 末沿留维持）：栈顶对象（存档栈顶＝被切换掉的前
//!   handler）身份与「栈顶 slot3→CAbilityButton 触发码 fire」站——模型承载
//!   至「slot3 直调」显式回调为止。
//! - 存档栈容量增长逻辑未转录（`arr[count++]=*pVal` 直写形）——模型直写
//!   承载＋容量域记账，不造扩容。
//! - 切换体子站（音效体/0x6f342ef0/0x6f346a60/[game+0x3fc]+0x1dc 门/slot6·7·
//!   9·10 语义）＝站名锚级（调用序承载，体未逐）。
//! - slot14 的 arg0/esi 发送门内部寄存器语义＝读数投影（`Slot14ArmInputs::
//!   send_1a0065`）；0x6f350bb0 四模式启用态查询＝审计锚。
//! - 0x6f3520f0 键值域分派（{0x204..0x207}/模态门/面板激活/二级三级跳表）＝
//!   热键面沿留（e0335 Q6 沿留③），只落转发头段。

use super::ability_button::CGAMEUI_INIT_HANDLER_PUSH_SITE;
use super::modes::SIG_BUTTON_PRESS;

// ─────────────────────────
// 锚（static 摘要 Q1 节机械行；测试逐项对拍）
// ─────────────────────────

/// CGameUI slot3 键/状态总分发（FUN_6f3519c0）。
pub const CGAMEUI_SLOT3_DISPATCH: u32 = 0x6f35_19c0;
/// 0x1a0065 比对站（`cmp [e+8],0x1a0065`）。
pub const CGAMEUI_1A0065_CMP_SITE: u32 = 0x6f35_1b57;
/// 使能门站（`cmp [ecx+0x1ac],0`＝==0 返 0）。
pub const ENABLE_GATE_SITE: u32 = 0x6f35_1b93;
/// 转发目标读站（`mov eax,[ecx+0x1b4]`）。
pub const FORWARD_READ_SITE: u32 = 0x6f35_1ba2;
/// 转发尾跳站（`jmp [eax+0xc]`＝handler slot3）。
pub const FORWARD_TAILJMP_SITE: u32 = 0x6f35_1bb2;
/// CGameUI 使能域（[CGameUI+0x1ac]）与 handler 域（[CGameUI+0x1b4]）。
pub const CGAMEUI_ENABLED_FIELD: u32 = 0x1ac;
pub const CGAMEUI_HANDLER_FIELD: u32 = 0x1b4;
/// 输入处理器切换体（FUN_6f356ac0）与写站/ebx 取址站。
pub const FN_HANDLER_SWITCH: u32 = 0x6f35_6ac0;
pub const SWITCH_WRITE_SITE: u32 = 0x6f35_6be1;
pub const SWITCH_EBX_SITE: u32 = 0x6f35_6ae8;
/// 存档栈 push 原语（0x6f34cd50）与 `arr[count++]` 写站/计数自增站。
pub const FN_ARCHIVE_PUSH: u32 = 0x6f34_cd50;
pub const ARCHIVE_PUSH_WRITE_SITE: u32 = 0x6f34_cd93;
pub const ARCHIVE_COUNT_INC_SITE: u32 = 0x6f34_cd9a;
/// 存档栈顶取顶器（FUN_6f34f760）与计数门站/数组寻址站。
pub const FN_ARCHIVE_TOP: u32 = 0x6f34_f760;
pub const ARCHIVE_TOP_COUNT_SITE: u32 = 0x6f34_f760;
pub const ARCHIVE_TOP_ADDR_SITE: u32 = 0x6f34_f773;
/// 存档栈内联容器域（[game+0x1b8 容量][+0x1bc 计数][+0x1c0 基址]）。
pub const ARCHIVE_CAPACITY_FIELD: u32 = 0x1b8;
pub const ARCHIVE_COUNT_FIELD: u32 = 0x1bc;
pub const ARCHIVE_BASE_FIELD: u32 = 0x1c0;
/// 按存档栈顶恢复（FUN_6f356e50＝FUN_6f34f760→0x6f356ac0(game,0,栈顶)）。
pub const FN_RESTORE_TOP: u32 = 0x6f35_6e50;
/// 切换体音效站（FUN_6f392200([game+0x420])）与新侧双站/门域。
pub const FN_SWITCH_SOUND: u32 = 0x6f39_2200;
pub const SWITCH_SOUND_FIELD: u32 = 0x420;
pub const SWITCH_NEW_SIDE_A: u32 = 0x6f34_2ef0;
pub const SWITCH_NEW_SIDE_B: u32 = 0x6f34_6a60;
pub const SWITCH_NEW_CTX_FIELD: u32 = 0x254;
pub const SWITCH_GATE_FIELD: u32 = 0x3fc;
/// 注入体三臂（CDragScroll 0x1a0065/0x1a0064 与 CSignal 0x1a0065）。
pub const FN_INJECT_SCROLL_PRESS: u32 = 0x6f3a_0f50;
pub const FN_INJECT_SCROLL_RELEASE: u32 = 0x6f3a_5da0;
pub const FN_SIGNAL_PRESS_ARM: u32 = 0x6f3a_0fa0;
/// 注入体门站（==1/==4）与栈顶直调站（`FF 52 0C`）。
pub const INJECT_GATE1_SITE: u32 = 0x6f3a_0f64;
pub const INJECT_GATE4_SITE: u32 = 0x6f3a_0f6c;
pub const INJECT_DIRECT_CALL_SITE: u32 = 0x6f3a_0f8c;
/// 注入体 CDragScrollManager 域（[game+0x250]）与 ping 体。
pub const DRAGSCROLL_MGR_FIELD: u32 = 0x250;
pub const FN_DRAGSCROLL_PING: u32 = 0x6f37_3650;
/// CSignal 臂消费链（FUN_6f3a76d0(&[e+0x1c])→FUN_6f398520→FUN_6f356e50）。
pub const FN_SIGNAL_CONSUMER: u32 = 0x6f3a_76d0;
/// 事件 ctor（0x6f35edb0；栈 0xb0 对象）与按键位写站、wf.slot4 fire 站。
pub const SIGNAL_EVT_CTOR: u32 = 0x6f35_edb0;
pub const SIGNAL_EVT_KEYBIT_SITE: u32 = 0x6f36_7fa0;
pub const WF_SLOT4_FIRE_SITE: u32 = 0x6f36_8013;
/// 发送门录像读数体（FUN_6f30e9a0；非零＝录像态）与 slot14 首 thunk。
pub const FN_REPLAY_GATE: u32 = 0x6f30_e9a0;
pub const FN_SLOT14_THUNK_TRIAL: u32 = 0x6f09_ba20;
/// 光标信息域3 handle 非空门体（FUN_6f1fdaa0）与光标类判定前置门。
pub const FN_CURSOR_HANDLE_FETCH: u32 = 0x6f1f_daa0;
pub const FN_CURSOR_CLASSIFY: u32 = 0x6f36_6950;
/// 四模式启用态查询体（FUN_6f350bb0）与 CGameUI 模式域基（+0x210/214/218/220）。
pub const FN_MODE_ENABLE_QUERY: u32 = 0x6f35_0bb0;
pub const MODE_ENABLE_FIELDS: [u32; 4] = [0x210, 0x214, 0x218, 0x220];
/// 初始 handler 域（[game+0x214]=CSelectMode）与面板域（INPUT-EV3 Q1 逐句）。
pub const INIT_HANDLER_FIELD: u32 = 0x214;
pub const QUEST_MODE_FIELD: u32 = 0x224;
pub const SCRIPT_DIALOG_MODE_FIELD: u32 = 0x240;
/// CQuestMode/CScriptDialogMode ctor 与 vt（档面命名两面板）。
pub const FN_QUEST_MODE_CTOR: u32 = 0x6f38_3b40;
pub const QUEST_MODE_VT: u32 = 0x6f993_a8c;
pub const FN_SCRIPT_DIALOG_MODE_CTOR: u32 = 0x6f38_3e80;
pub const SCRIPT_DIALOG_MODE_VT: u32 = 0x6f994_174;
/// CGameUI 键分发主臂（0x6f3520f0；本窗只落转发头段——热键面沿留）。
pub const CGAMEUI_KEY_DISPATCH_ARM: u32 = 0x6f35_20f0;

// ─────────────────────────
// 0x1a0065 事件布局与光标信息帧
// ─────────────────────────

/// 0x1a0065 事件域偏移（slot14 result==1 臂构造形）。
pub mod signal_layout {
    /// `[+0x1c..+0x23]`＝光标信息域4/5（movq 两 dword）。
    pub const XY_OFF: u32 = 0x1c;
    /// `[+0x24]`＝光标信息域6。
    pub const D6_OFF: u32 = 0x24;
    /// `[+0x28]`＝按键位（←[鼠标事件+0x14]；写站 0x6f367fa0）。
    pub const KEYBIT_OFF: u32 = 0x28;
    /// `[+0x34]`＝光标信息域2。
    pub const D2_OFF: u32 = 0x34;
    /// `[+0x38]`＝光标信息域3（handle）。
    pub const D3_OFF: u32 = 0x38;
}

/// 光标信息结构（&[ebp-0x48] 八 dword＝FUN_6f366950 出参；域语义投影，
/// 不透明承载——深判 FUN_6f3655d0 内层沿留）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CursorInfoFrame {
    /// 域2（[+0x34]）。
    pub d2: u32,
    /// 域3（[+0x38]；FUN_6f1fdaa0 非空门输入）。
    pub d3_handle: u32,
    /// 域4/5（[+0x1c..+0x23] movq 两 dword）。
    pub d4: u32,
    pub d5: u32,
    /// 域6（[+0x24]）。
    pub d6: u32,
}

/// 0x1a0065 信号事件（slot14 臂构造的域显式承载；[+0x8]=码由 ctor 写）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SignalPressEvent {
    /// `[+0x28]` 按键位（==1 左／==4 右＝注入体门域）。
    pub key_bit: u32,
    /// `[+0x1c..+0x23]`＝域4/5。
    pub xy: (u32, u32),
    /// `[+0x24]`＝域6。
    pub d6: u32,
    /// `[+0x34]`＝域2。
    pub d2: u32,
    /// `[+0x38]`＝域3 handle。
    pub d3: u32,
}

impl SignalPressEvent {
    /// 事件码（ctor push 0x1a0065）。
    pub fn code(&self) -> u32 {
        SIG_BUTTON_PRESS
    }

    /// 由光标信息帧＋鼠标事件按键位构造（域填充序＝dump L152）。
    pub fn from_cursor(cursor: &CursorInfoFrame, mouse_key_bit: u32) -> Self {
        SignalPressEvent {
            key_bit: mouse_key_bit,
            xy: (cursor.d4, cursor.d5),
            d6: cursor.d6,
            d2: cursor.d2,
            d3: cursor.d3_handle,
        }
    }
}

// ─────────────────────────
// CGameUI slot3 门与转发
// ─────────────────────────

/// handler 域状态（CGameUI 使能域+handler 域+存档栈）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GameUiState {
    /// `[CGameUI+0x1ac]`≠0。
    pub ui_enabled: bool,
    /// `[CGameUI+0x1b4]`（None==0——ctor 初始 push 1 保证非 0；模型结构化
    /// 承载空态）。
    pub handler: Option<u32>,
    /// 存档栈（[game+0x1b8] 容器）。
    pub archive: HandlerArchiveStack,
    /// CDragScrollManager（[game+0x250]）。
    pub drag_scroll_mgr: u32,
}

/// slot3 门裁决（FUN_6f3519c0 的 0x1a0065 站段）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DispatchOutcome {
    /// 使能门关（[0x1ac]==0）→返 0（站 0x6f351b93）。
    Disabled,
    /// [0x1b4]==0——引擎构造期保证非 0（ctor 初始 handler push 1）；模型
    /// 结构化承载（转发目标空＝不转发）。
    NoHandler,
    /// 转发 handler slot3（尾跳 [eax+0xc]，实参=事件指针）。
    Forwarded { handler: u32 },
}

/// slot3 门逐句：使能门→handler 读→转发裁决（转发调用本身＝显式回调面）。
pub fn slot3_gate(state: &GameUiState) -> DispatchOutcome {
    if !state.ui_enabled {
        return DispatchOutcome::Disabled;
    }
    match state.handler {
        None => DispatchOutcome::NoHandler,
        Some(h) => DispatchOutcome::Forwarded { handler: h },
    }
}

/// 键分发主臂转发头段（0x6f3520f0）：[0x1b4]≠0∧handler slot6≠0→转发
/// handler slot3；无 handler 路＝热键面沿留（[`CGAMEUI_KEY_DISPATCH_ARM`]
/// 锚级承载）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyForwardOutcome {
    Forwarded {
        handler: u32,
    },
    /// [0x1b4]==0 或 handler slot6==0 → 键值域分派路（沿留）。
    KeyDomainPath,
}

pub fn key_dispatch_forward(state: &GameUiState, handler_slot6_nonzero: bool) -> KeyForwardOutcome {
    match state.handler {
        Some(h) if handler_slot6_nonzero => KeyForwardOutcome::Forwarded { handler: h },
        _ => KeyForwardOutcome::KeyDomainPath,
    }
}

// ─────────────────────────
// 存档栈（0x6f34cd50 push／FUN_6f34f760 top）
// ─────────────────────────

/// handler 存档栈（[game+0x1b8] 内联容器 {+0 容量,+4 计数,+8 基址}）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HandlerArchiveStack {
    /// `[game+0x1b8]` 容量域（记账；增长逻辑未转录＝登记）。
    pub capacity: u32,
    /// arr 承载（[game+0x1c0] 基址域的模型面）。
    pub items: Vec<u32>,
}

impl HandlerArchiveStack {
    /// `[game+0x1bc]` 计数域。
    pub fn count(&self) -> u32 {
        self.items.len() as u32
    }

    /// push 原语 0x6f34cd50：`arr[count++]=*pVal`（写站 0x6f34cd93/计数自增
    /// 站 0x6f34cd9a）。容量满行为未证＝模型直写承载（容量域只记账）。
    pub fn push_raw(&mut self, val: u32) {
        self.items.push(val);
        if self.capacity < self.count() {
            self.capacity = self.count();
        }
    }

    /// 取顶器 FUN_6f34f760：`cmp [game+0x1bc],0`==0→None；否则
    /// `[[game+0x1c0]+count*4-4]`＝items[count-1]（站 0x6f34f773）。
    pub fn top(&self) -> Option<u32> {
        if self.count() == 0 {
            return None;
        }
        self.items.last().copied()
    }
}

// ─────────────────────────
// 切换体（FUN_6f356ac0）
// ─────────────────────────

/// handler 虚槽回调面（slot3/6/7/9/10＝显式承载；虚调用不冒充——体语义
/// 未逐，读数投影）。
pub trait HandlerOps {
    /// slot6 查询（返回值门＝切换体判定用）。
    fn slot6_query(&mut self) -> u32;
    /// slot10 取消（旧侧）。
    fn slot10_cancel(&mut self);
    /// slot7(1)（旧侧；≠0→存档）。
    fn slot7_flag(&mut self) -> u32;
    /// slot9 查询（新侧；==0→恢复栈顶）。
    fn slot9_query(&mut self) -> u32;
    /// slot3 事件臂（转发末跳目标——切换体自身不调；键路/注入路调用）。
    fn slot3(&mut self, code: u32) -> bool;
}

/// 切换体裁决（主干序审计面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SwitchRecord {
    /// 旧 handler（切换前 [0x1b4]；None=空态）。
    pub old_handler: Option<u32>,
    /// 音效站触发（FUN_6f392200([game+0x420])）。
    pub sound_fired: bool,
    /// 旧 slot10 取消触发。
    pub old_cancelled: bool,
    /// 存档发生（flag≠0 ∧ old.slot7(1)≠0 → push 旧值）。
    pub archived: Option<u32>,
    /// 新 slot6 查询触发。
    pub new_slot6_called: bool,
    /// 新侧双站与门域审计（0x6f342ef0/0x6f346a60([0x254])、[game+0x3fc]+0x1dc）。
    pub new_side_stations: bool,
    /// 恢复触发（新 slot9==0 → FUN_6f356e50）。
    pub restore_fired: bool,
    /// 恢复取顶值（None=栈空）。
    pub restored_top: Option<u32>,
}

/// 切换体逐句（主干序）：旧 slot6→音效→旧 slot10→(flag∧old.slot7)存档→
/// 写 [0x1b4]=new→新 slot6→新侧双站→门→新 slot9==0→恢复标记。
///
/// 恢复本身（FUN_6f356e50＝取顶器→`0x6f356ac0(game,0,栈顶)` 递归切换，栈顶
/// 值作 flag）由调用方经 [`restore_top`] 显式驱动——递归深度由运行期 slot9
/// 读数决定＝运行期值未证，模型不自动递归。
pub fn switch_handler(
    state: &mut GameUiState,
    new_handler: u32,
    flag: bool,
    ops: &mut dyn HandlerOps,
) -> SwitchRecord {
    let old = state.handler;
    let mut rec = SwitchRecord {
        old_handler: old,
        sound_fired: false,
        old_cancelled: false,
        archived: None,
        new_slot6_called: false,
        new_side_stations: false,
        restore_fired: false,
        restored_top: None,
    };
    if old.is_some() {
        let _ = ops.slot6_query(); // 旧 slot6 查询
        rec.sound_fired = true; // 音效 FUN_6f392200([game+0x420])
        ops.slot10_cancel(); // 旧 slot10 取消
        rec.old_cancelled = true;
        if flag && ops.slot7_flag() != 0 {
            // 存档栈 push＝*pVal=[0x1b4] 旧值（0x6f34cd50）。
            let v = old.expect("old 已判在");
            state.archive.push_raw(v);
            rec.archived = Some(v);
        }
    }
    // 写 [0x1b4]=new（站 0x6f356be1）。
    state.handler = Some(new_handler);
    let _ = ops.slot6_query(); // 新 slot6 查询
    rec.new_slot6_called = true;
    rec.new_side_stations = true; // 0x6f342ef0/0x6f346a60([0x254])＋[game+0x3fc]+0x1dc 门
    if ops.slot9_query() == 0 {
        rec.restore_fired = true;
        rec.restored_top = state.archive.top();
    }
    rec
}

/// 按存档栈顶恢复（FUN_6f356e50 形）：取顶器→`0x6f356ac0(game,0,栈顶)`——
/// handler=0、flag=栈顶值；栈空＝无操作（取顶器返 0 形）。返回递归切换的
/// 记录（Some）或 None（栈空）。
pub fn restore_top(state: &mut GameUiState, ops: &mut dyn HandlerOps) -> Option<SwitchRecord> {
    let top = state.archive.top()?;
    Some(switch_handler(state, 0, top != 0, ops))
}

// ─────────────────────────
// 注入体三臂（0x6f3a0f50／0x6f3a5da0／0x6f3a0fa0）
// ─────────────────────────

/// 注入体裁决（CDragScroll 两臂同形核）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InjectOutcome {
    /// [事件+0x28]∉{1,4}——臂不消费（返 0 形）。
    KeyBitNotConsumed,
    /// 取顶器返 0（栈空）——直调不发。
    StackEmpty,
    /// 栈顶 slot3 直调发生（末跳＝显式回调；不走路由器、不经注册码改写）。
    DirectCalled { top: u32, handler_ret: bool },
}

/// CDragScroll 0x1a0065 臂（0x6f3a0f50 逐句）：门∈{1,4}→FUN_6f373650
/// ([game+0x250])→取顶器≠0→栈顶 slot3 直调（站 0x6f3a0f8c）。`top_slot3`
/// ＝末跳显式回调（ecx=栈顶对象、实参=事件指针——模型入参=(top, 事件)）。
pub fn inject_scroll_press(
    evt: &SignalPressEvent,
    state: &GameUiState,
    top_slot3: &mut dyn FnMut(u32, &SignalPressEvent) -> bool,
) -> InjectOutcome {
    inject_scroll_core(evt, state, false, top_slot3)
}

/// CDragScroll 0x1a0064 臂（0x6f3a5da0）＝同形核＋尾 FUN_6f356e50 恢复
/// （`restored` 标志承载尾恢复站——恢复调用归 [`restore_top`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InjectReleaseRecord {
    pub outcome: InjectOutcome,
    /// 尾 FUN_6f356e50 恢复到达（0x1a0064 臂恒 true 到达核尾部后）。
    pub restore_tail: bool,
}

pub fn inject_scroll_release(
    evt: &SignalPressEvent,
    state: &GameUiState,
    top_slot3: &mut dyn FnMut(u32, &SignalPressEvent) -> bool,
) -> InjectReleaseRecord {
    let outcome = inject_scroll_core(evt, state, false, top_slot3);
    InjectReleaseRecord {
        outcome,
        restore_tail: true,
    }
}

/// 注入同形核（门→ping→取顶→直调）。
fn inject_scroll_core(
    evt: &SignalPressEvent,
    state: &GameUiState,
    _ping: bool,
    top_slot3: &mut dyn FnMut(u32, &SignalPressEvent) -> bool,
) -> InjectOutcome {
    // 门：[事件+0x28]∈{1,4}（站 0x6f3a0f64/0x6f3a0f6c）。
    if evt.key_bit != 1 && evt.key_bit != 4 {
        return InjectOutcome::KeyBitNotConsumed;
    }
    // FUN_6f373650([game+0x250])＝CDragScrollManager ping（顺序调用，返回
    // 未作门＝dump 直读；模型承载为已调用审计）。
    let _ = state.drag_scroll_mgr;
    // FUN_6f34f760(game)≠0 → 栈顶 slot3 直调。
    match state.archive.top() {
        None => InjectOutcome::StackEmpty,
        Some(top) => {
            let ret = top_slot3(top, evt);
            InjectOutcome::DirectCalled {
                top,
                handler_ret: ret,
            }
        }
    }
}

/// CSignal 0x1a0065 臂（0x6f3a0fa0 逐句）：[e+0x28]==1→FUN_6f3a76d0(&[e+0x1c])
/// →FUN_6f398520→FUN_6f356e50。None＝键位非左键（不消费）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignalArmRecord {
    pub consumer: u32,
    pub band_helper: u32,
    pub restore: u32,
    /// FUN_6f3a76d0 实参基址（&[e+0x1c]＝xy 域）。
    pub arg_off: u32,
}

pub fn signal_press_arm(evt: &SignalPressEvent) -> Option<SignalArmRecord> {
    if evt.key_bit != 1 {
        return None;
    }
    Some(SignalArmRecord {
        consumer: FN_SIGNAL_CONSUMER,
        band_helper: super::modes::FN_SELECT_BAND_HELPER,
        restore: FN_RESTORE_TOP,
        arg_off: signal_layout::XY_OFF,
    })
}

// ─────────────────────────
// slot14 信号总装（0x1a0065 侧构造＋注入）
// ─────────────────────────

/// slot14 输入读数投影（虚调用/寄存器语义读数＝宿主显式承载）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Slot14ArmInputs {
    /// 0x6f09ba20 别名 thunk 试转发返非零（即出）。
    pub thunk_forward_nonzero: bool,
    /// FUN_6f366950 result==1（3D 世界精灵/实体命中——E-0313 INPUT-FHDRV-EV2 §E
    /// 业务名翻案；本字段承载旧名以兼容既有消费面，语义按新名对读）。
    pub result_command_button: bool,
    /// 发送门读数（slot14 arg0==0 ∨ esi≠0 ∨ FUN_6f30e9a0()≠0）。
    pub send_1a0065: bool,
    /// FUN_6f1fdaa0(域3 handle) 非空门。
    pub cursor_handle_nonempty: bool,
}

/// slot14 0x1a0065 臂裁决。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Slot14Outcome {
    /// thunk 试转发已处理（即出）。
    ThunkHandled,
    /// result≠1（`SpriteHit` 路未中——0x1a0068 臂=`TerrainHit` 地面点击/拖选发送侧
    /// 构造，消费侧在 [`super::modes`]；本模型只承载 `result==1` 侧。旧名
    /// 「命令卡按钮」按 E-0313 INPUT-FHDRV-EV2 §E 勘正）。
    NotCommandButton,
    /// 域3 handle 门空（不构造）。
    HandleEmpty,
    /// 0x1a0065 事件构造＋wf.slot4 fire（站 0x6f368013）。
    SignalFired { event: SignalPressEvent },
    /// 发送门不过→0x1a0068 替代构造。
    DragInstead { event: SignalPressEvent },
}

/// slot14 0x1a0065 臂逐句：thunk 试转发→result==1→域3 非空门→事件构造
/// （ctor 0x6f35edb0＋域填充）→发送门→fire wf.slot4（或 0x1a0068 替代）。
pub fn slot14_signal_arm(
    inputs: &Slot14ArmInputs,
    cursor: &CursorInfoFrame,
    mouse_key_bit: u32,
) -> Slot14Outcome {
    if inputs.thunk_forward_nonzero {
        return Slot14Outcome::ThunkHandled;
    }
    if !inputs.result_command_button {
        return Slot14Outcome::NotCommandButton;
    }
    if !inputs.cursor_handle_nonempty {
        return Slot14Outcome::HandleEmpty;
    }
    let event = SignalPressEvent::from_cursor(cursor, mouse_key_bit);
    if inputs.send_1a0065 {
        Slot14Outcome::SignalFired { event }
    } else {
        Slot14Outcome::DragInstead { event }
    }
}

/// 注入链闭环（slot14 fire→wf 表路由→CGameUI slot3 门→转发→模式臂→存档
/// 栈顶直调）：组合 [`slot3_gate`]＋模式臂查表（[`super::modes::
/// dispatch_mode_arm`]）＋[`inject_scroll_press`]。handler 非模式对象（臂表
/// 未命中）＝结构化不消费（他码返 0 形）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChainOutcome {
    Disabled,
    NoHandler,
    /// 模式臂未命中该码（slot3 返 0 形）。
    ArmMissed,
    KeyBitNotConsumed,
    StackEmpty,
    DirectCalled {
        top: u32,
        handler_ret: bool,
    },
}

pub fn inject_chain(
    state: &GameUiState,
    evt: &SignalPressEvent,
    top_slot3: &mut dyn FnMut(u32, &SignalPressEvent) -> bool,
) -> ChainOutcome {
    match slot3_gate(state) {
        DispatchOutcome::Disabled => return ChainOutcome::Disabled,
        DispatchOutcome::NoHandler => return ChainOutcome::NoHandler,
        DispatchOutcome::Forwarded { handler } => {
            // handler slot3＝模式分派表（MODE_SLOT3_ARMS 单一源在 modes）；
            // 臂命中 CDragScroll 0x1a0065 体＝注入核。臂表宿主读数＝模式
            // 对象身份（handler→ModeKind 由调用方投影；这里按 handler 侧
            // 显式传入的臂承载——简化：DirectCalled 前的臂查由调用方做）。
            let _ = handler;
        }
    }
    match inject_scroll_press(evt, state, top_slot3) {
        InjectOutcome::KeyBitNotConsumed => ChainOutcome::KeyBitNotConsumed,
        InjectOutcome::StackEmpty => ChainOutcome::StackEmpty,
        InjectOutcome::DirectCalled { top, handler_ret } => {
            ChainOutcome::DirectCalled { top, handler_ret }
        }
    }
}

/// 初始 handler 域读数锚（[game+0x214]=CSelectMode；ctor 尾 push 1 调切换
/// 体——push 站=[`CGAMEUI_INIT_HANDLER_PUSH_SITE`] 单一源再导出）。
pub const INIT_HANDLER_PUSH_SITE: u32 = CGAMEUI_INIT_HANDLER_PUSH_SITE;

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct NoOps;
    impl HandlerOps for NoOps {
        fn slot6_query(&mut self) -> u32 {
            1
        }
        fn slot10_cancel(&mut self) {}
        fn slot7_flag(&mut self) -> u32 {
            1
        }
        fn slot9_query(&mut self) -> u32 {
            1
        }
        fn slot3(&mut self, _code: u32) -> bool {
            false
        }
    }

    /// 存档栈两原语：push_raw＝arr[count++]；top＝count==0→None/else 尾项。
    #[test]
    fn archive_stack_push_and_top() {
        let mut s = HandlerArchiveStack::default();
        assert_eq!(s.top(), None, "取顶器计数门（站 0x6f34f760 首读）");
        s.push_raw(0x11);
        s.push_raw(0x22);
        assert_eq!(s.count(), 2);
        assert_eq!(s.top(), Some(0x22), "arr[count*4-4]＝尾项");
        assert_eq!(s.capacity, 2, "容量域记账");
    }

    /// slot3 门：使能关→Disabled；开→转发 handler；空 handler→NoHandler。
    #[test]
    fn slot3_gate_truth() {
        let mut st = GameUiState::default();
        assert_eq!(slot3_gate(&st), DispatchOutcome::Disabled);
        st.ui_enabled = true;
        assert_eq!(slot3_gate(&st), DispatchOutcome::NoHandler);
        st.handler = Some(0xbeef);
        assert_eq!(
            slot3_gate(&st),
            DispatchOutcome::Forwarded { handler: 0xbeef }
        );
    }

    /// 切换体主干序：存档→写→恢复标记。
    #[test]
    fn switch_handler_sequence() {
        let mut st = GameUiState::default();
        st.ui_enabled = true;
        st.handler = Some(0xa0);
        let mut ops = NoOps;
        let rec = switch_handler(&mut st, 0xb0, true, &mut ops);
        assert_eq!(rec.old_handler, Some(0xa0));
        assert!(rec.sound_fired && rec.old_cancelled);
        assert_eq!(rec.archived, Some(0xa0), "flag≠0∧slot7≠0→push 旧值");
        assert_eq!(st.handler, Some(0xb0), "写 [0x1b4]=new");
        assert!(rec.new_slot6_called && rec.new_side_stations);
        assert!(!rec.restore_fired, "slot9==1 不恢复");
        // flag=false：不存档。
        let mut st2 = GameUiState {
            ui_enabled: true,
            handler: Some(0xa1),
            ..GameUiState::default()
        };
        let rec2 = switch_handler(&mut st2, 0xb1, false, &mut ops);
        assert_eq!(rec2.archived, None);
        // 恢复形：slot9==0 → restore 标记＋栈顶。
        #[derive(Default)]
        struct Slot9Zero;
        impl HandlerOps for Slot9Zero {
            fn slot6_query(&mut self) -> u32 {
                1
            }
            fn slot10_cancel(&mut self) {}
            fn slot7_flag(&mut self) -> u32 {
                1
            }
            fn slot9_query(&mut self) -> u32 {
                0
            }
            fn slot3(&mut self, _code: u32) -> bool {
                false
            }
        }
        let mut z = Slot9Zero;
        let rec3 = switch_handler(&mut st2, 0xb2, true, &mut z);
        assert!(rec3.restore_fired);
        // rec3 切换时旧 0xb1 slot7≠0→存档（flag=true）→栈=[0xb1]→
        // 取顶=0xb1（非首入栈的 0xa1——rec2 flag=false 未存档）。
        assert_eq!(rec3.restored_top, Some(0xb1));
        // restore_top：递归切换（handler=0、flag=栈顶 0xb1）。
        let r = restore_top(&mut st2, &mut z).expect("栈非空");
        assert_eq!(r.old_handler, Some(0xb2), "恢复切换的旧=当前 handler");
        assert_eq!(st2.handler, Some(0));
        assert_eq!(
            st2.archive.items,
            vec![0xb1, 0xb2],
            "恢复切换把当前 0xb2 压回（flag=0xb1≠0∧slot7≠0）"
        );
        // 栈空恢复＝None。
        let mut st3 = GameUiState::default();
        assert!(restore_top(&mut st3, &mut z).is_none());
    }

    /// 注入体三臂：门域/栈空/直调末跳；CSignal 臂键位门。
    #[test]
    fn inject_arms_gates_and_tail_call() {
        let mut st = GameUiState::default();
        st.ui_enabled = true;
        st.drag_scroll_mgr = 0x2500;
        let evt = SignalPressEvent {
            key_bit: 1,
            ..SignalPressEvent::default()
        };
        // 栈空。
        let mut called: Vec<u32> = Vec::new();
        let o = inject_scroll_press(&evt, &st, &mut |t, _| {
            called.push(t);
            true
        });
        assert_eq!(o, InjectOutcome::StackEmpty);
        // 栈顶直调（末跳）。
        st.archive.push_raw(0x77);
        let o = inject_scroll_press(&evt, &st, &mut |t, e| {
            called.push(t);
            assert_eq!(e.code(), SIG_BUTTON_PRESS);
            false
        });
        assert_eq!(
            o,
            InjectOutcome::DirectCalled {
                top: 0x77,
                handler_ret: false
            }
        );
        assert_eq!(called, vec![0x77]);
        // 键位∉{1,4} 不消费。
        let right2 = SignalPressEvent { key_bit: 2, ..evt };
        assert_eq!(
            inject_scroll_press(&right2, &st, &mut |_, _| true),
            InjectOutcome::KeyBitNotConsumed
        );
        // 右键（4）消费。
        let right4 = SignalPressEvent { key_bit: 4, ..evt };
        assert!(matches!(
            inject_scroll_press(&right4, &st, &mut |_, _| true),
            InjectOutcome::DirectCalled { .. }
        ));
        // 0x1a0064 臂＝同形＋尾恢复标志。
        let rel = inject_scroll_release(&evt, &st, &mut |_, _| true);
        assert!(matches!(rel.outcome, InjectOutcome::DirectCalled { .. }));
        assert!(rel.restore_tail);
        // CSignal 0x1a0065 臂：键位==1 才消费；记录三站。
        let sig = signal_press_arm(&evt).expect("左键消费");
        assert_eq!(sig.consumer, FN_SIGNAL_CONSUMER);
        assert_eq!(sig.restore, FN_RESTORE_TOP);
        assert_eq!(sig.arg_off, signal_layout::XY_OFF);
        assert!(signal_press_arm(&right2).is_none());
    }

    /// slot14 0x1a0065 臂：thunk 即出→result 门→handle 门→发送门两向。
    #[test]
    fn slot14_arm_sequence() {
        let cursor = CursorInfoFrame {
            d2: 2,
            d3_handle: 3,
            d4: 4,
            d5: 5,
            d6: 6,
        };
        // thunk 即出。
        let mut inp = Slot14ArmInputs {
            thunk_forward_nonzero: true,
            ..Slot14ArmInputs::default()
        };
        assert_eq!(
            slot14_signal_arm(&inp, &cursor, 1),
            Slot14Outcome::ThunkHandled
        );
        // result≠1。
        assert_eq!(
            slot14_signal_arm(&Slot14ArmInputs::default(), &cursor, 1),
            Slot14Outcome::NotCommandButton
        );
        // handle 门空。
        assert_eq!(
            slot14_signal_arm(
                &Slot14ArmInputs {
                    result_command_button: true,
                    ..Slot14ArmInputs::default()
                },
                &cursor,
                1
            ),
            Slot14Outcome::HandleEmpty
        );
        // 发送门开：构造＋fire（域填充序核对）。
        inp = Slot14ArmInputs {
            result_command_button: true,
            send_1a0065: true,
            cursor_handle_nonempty: true,
            ..Slot14ArmInputs::default()
        };
        let out = slot14_signal_arm(&inp, &cursor, 1);
        match out {
            Slot14Outcome::SignalFired { event } => {
                assert_eq!(event.key_bit, 1);
                assert_eq!(event.xy, (4, 5), "域4/5 movq 两 dword");
                assert_eq!(event.d6, 6);
                assert_eq!(event.d2, 2);
                assert_eq!(event.d3, 3);
            }
            other => panic!("意外 {other:?}"),
        }
        // 发送门关：0x1a0068 替代。
        inp.send_1a0065 = false;
        assert!(matches!(
            slot14_signal_arm(&inp, &cursor, 1),
            Slot14Outcome::DragInstead { .. }
        ));
    }

    /// 注入链闭环组合：门→转发→臂→直调；各断点结构化。
    #[test]
    fn inject_chain_end_to_end() {
        let mut st = GameUiState::default();
        let evt = SignalPressEvent {
            key_bit: 1,
            ..SignalPressEvent::default()
        };
        assert_eq!(
            inject_chain(&st, &evt, &mut |_, _| true),
            ChainOutcome::Disabled
        );
        st.ui_enabled = true;
        assert_eq!(
            inject_chain(&st, &evt, &mut |_, _| true),
            ChainOutcome::NoHandler
        );
        st.handler = Some(0x1);
        st.archive.push_raw(0x9);
        assert!(matches!(
            inject_chain(&st, &evt, &mut |t, _| {
                assert_eq!(t, 0x9);
                true
            }),
            ChainOutcome::DirectCalled {
                top: 0x9,
                handler_ret: true
            }
        ));
    }
}
