//! CMainMenu Realm 语义面（E-0273 事实②＋刀二①「C2 全闭」；2026-12-19
//! MENU-CSCREENS-W 消费落码——纯消费零新 job，行为序纯核＋锚常量级）。
//!
//! 证据：`docs/evidence/e0273.md` 事实②（OK case2/0x12 共体 `FUN_6f2dac00`
//! 可见门→+0x4a8 门→域界查询→存 +0x4c0→激活；Cancel case0x13 `FUN_6f2dabd0`
//! →应用选中→退出；`FUN_6f2ec560` 模式切换体；MM slot21 `FUN_6f2d78a0` 全体
//! ＋对话框栈容器）＋刀二未决①闭（gateway 对话框体 `FUN_6f2f1190`：建帧→
//! 工厂→evt 0x21 注册→显示→**+0x5d8=1**→双注册；失败支取串+弹窗）。
//!
//! 承载边界：
//! - OK 共体的可见门＝RealmButton〔+0x22c〕`+0x1d4` 位 0（非 RealmSelect
//!   可见位——[`super::realmselect`] 模块沿留读法精化 2026-11-29）；**门读数
//!   为零时的支路未转录**（事实②只录门序），本件不实现零支，纯核入参即
//!   「门已过」语境。
//! - MM slot21 的 event+0x10==0x200 门读数为零支＝逐 case 分发域
//!   （[`crate::glue::cases::SLOT21_MAIN_MENU`] 静态表），不在本件。
//! - 对话框栈**空栈支未转录**（原文只录「栈顶 `[+0x4b8 + (+0x4b4-1)*4]`」
//!   三分支），`slot21_stack_dispatch` 对空栈返 `None` 结构化上交。
//! - gateway 对话框体失败支（5/0xe/其他）原文只录「取串+弹窗 (0,0,0,4,1)」
//!   形状——取串键未取证，不派生文本。
//! - **+0x4ac 业务名未定**（MM case0xf 弹一早退门，[`crate::glue::cases`]
//!   MAIN_MENU_CASES 0xf 行同域）——按字段偏移原样承载。

use super::EventRuntime;

// ─────────────────────────
// 锚 VA（事实②＋刀二；GAME.dll sha256 e04d1716…9d0c3a）
// ─────────────────────────

/// Realm 语义面锚体 VA（事实②原文地址直转录）。
pub mod realm_mode_va {
    /// OK 处理体（case 2/0x12 共体；事实②）。
    pub const OK_HANDLER: u32 = 0x6f2d_ac00;
    /// Cancel 处理体（case 0x13；事实②）。
    pub const CANCEL_HANDLER: u32 = 0x6f2d_abd0;
    /// 可见门体（FUN_6f0be360(1)；事实②序首——读法精化＝RealmButton
    /// +0x22c `+0x1d4` 位 0，见模块注记）。
    pub const VISIBILITY_GATE: u32 = 0x6f0b_e360;
    /// 域界查询体（FUN_6f2c1a00；事实②：`+0x4 < +0x1c+0xc ? +0x4 : -1`）。
    pub const REALM_INDEX_PROBE: u32 = 0x6f2c_1a00;
    /// 模式切换体（FUN_6f2ec560(p)；事实②）。
    pub const MODE_SWITCH: u32 = 0x6f2e_c560;
    /// 对话框栈 push 体（FUN_6f2b3110；事实②·E-0271① 同原语）。
    pub const DIALOG_STACK_PUSH: u32 = 0x6f2b_3110;
    /// Logo 态布防体（FUN_6f2af360(1)；事实② p≠0 支）。
    pub const LOGO_ARM: u32 = 0x6f2a_f360;
    /// Logo 态退出布防体（FUN_6f2af220(0)；事实② p≠0 支）。
    pub const LOGO_DISARM: u32 = 0x6f2a_f220;
    /// sprite 装载体（FUN_6f0a3300；事实② +0x4a4=Logo 态注记）。
    pub const LOGO_SPRITE: u32 = 0x6f0a_3300;
    /// 媒体播放态体（FUN_6f186590(1,flag)；事实② +0x4a4=Logo 态注记）。
    pub const MEDIA_PLAY_STATE: u32 = 0x6f18_6590;
    /// MM slot21 全体（FUN_6f2d78a0；事实②）。
    pub const SLOT21_BODY: u32 = 0x6f2d_78a0;
    /// relaunch 体（FUN_6f2ce350；事实② +0x5d8!=0 支）。
    pub const RELAUNCH: u32 = 0x6f2c_e350;
    /// 退出链体（FUN_6f057820；事实② 栈顶 0 分支）。
    pub const EXIT_CHAIN: u32 = 0x6f05_7820;
    /// BN 关闭序体（FUN_6f2cc8f0；事实② 栈顶 ≥2 分支）。
    pub const BN_CLOSE: u32 = 0x6f2c_c8f0;
    /// 对话框栈 resize 原语（FUN_6f2e5ae0；事实②；唯一 caller=MM case0xf 弹一）。
    pub const DIALOG_STACK_RESIZE: u32 = 0x6f2e_5ae0;
    /// 栈扩容体两件（FUN_6f2afe10/FUN_6f2e0740；事实② resize 注记）。
    pub const DIALOG_STACK_GROW: [u32; 2] = [0x6f2a_fe10, 0x6f2e_0740];
    /// gateway 对话框体（FUN_6f2f1190；刀二①——+0x5d8 写方）。
    pub const GATEWAY_DIALOG_BODY: u32 = 0x6f2f_1190;
    /// gateway 对话框帧建帧体（FUN_6f0a66a0；刀二①）。
    pub const GATEWAY_FRAME_CREATE: u32 = 0x6f0a_66a0;
    /// 布局两站（FUN_6f0a6e70(2)／FUN_6f0a6e40(0xaa000000)；刀二①）。
    pub const GATEWAY_LAYOUT_SET: u32 = 0x6f0a_6e70;
    /// 布局色站（0xaa000000 实参；刀二①）。
    pub const GATEWAY_LAYOUT_COLOR: u32 = 0x6f0a_6e40;
    /// 工厂链体（FUN_6f0909c0→+0x5f8；刀二①——BattleNetPatchDialog 帧）。
    pub const FRAME_FACTORY: u32 = 0x6f09_09c0;
    /// 边框站（FUN_6f0bd8a0(4,…)；刀二①）。
    pub const GATEWAY_BORDER: u32 = 0x6f0b_d8a0;
    /// 事件注册体（FUN_6f0ac090(0x21,this,1)；刀二①——evt 0x21）。
    pub const EVENT_REGISTER_0X21: u32 = 0x6f0a_c090;
    /// 双注册体（FUN_6f30eda0(this,0)；刀二①）。
    pub const DOUBLE_REGISTER: u32 = 0x6f30_eda0;
}

/// gateway 对话框体注册事件号（evt 0x21；刀二①）。
pub const GATEWAY_DIALOG_EVENT: u32 = 0x21;
/// gateway 布局色实参（0xaa000000；刀二①）。
pub const GATEWAY_LAYOUT_COLOR_ARG: u32 = 0xaa00_0000;
/// MM slot21 的 0x200 门值（event+0x10==0x200；事实②）。
pub const SLOT21_GATE_EVENT: u32 = 0x200;
/// 音频 tag（FUN_6f2ec560 p==0 支；事实②「音频 tag0x10 on +0x220」）。
pub const REALM_EXIT_AUDIO_TAG: u32 = 0x10;
/// +0x220 字段（realm 模式音频/媒体域；事实②＋[`super::realmselect`]
/// realm_va::REALM_SELECT_FIELD 同址）。
pub const REALM_AUDIO_FIELD: u32 = 0x220;
/// +0x4a8 字段（realm 模式激活标记；事实②）。
pub const REALM_ACTIVE_FIELD: u32 = 0x4a8;
/// +0x4a4 字段（Logo 态；事实②）。
pub const LOGO_STATE_FIELD: u32 = 0x4a4;
/// +0x4c0 字段（选中 realm 索引；事实②）。
pub const SELECTED_REALM_FIELD: u32 = 0x4c0;
/// 对话框栈容器三字段（事实②：{+0x4b0 上限,+0x4b4 计数,+0x4b8 元素数组}）。
pub const DIALOG_STACK_CAP_FIELD: u32 = 0x4b0;
pub const DIALOG_STACK_COUNT_FIELD: u32 = 0x4b4;
pub const DIALOG_STACK_DATA_FIELD: u32 = 0x4b8;
/// +0x5d8 字段（gateway 对话框在挂标记；事实②读点＋刀二①写站）。
pub const GATEWAY_DIALOG_FIELD: u32 = 0x5d8;
/// +0x5f4/+0x5f8 字段（gateway 对话框帧／BattleNetPatchDialog 帧；刀二①）。
pub const GATEWAY_FRAME_FIELD: u32 = 0x5f4;
pub const GATEWAY_PATCH_DIALOG_FIELD: u32 = 0x5f8;
/// +0x248 字段（realm 选择器对象域；事实② Cancel 支 vt+0x14c 宿主）。
pub const REALM_SELECTOR_FIELD: u32 = 0x248;
/// realm 选择器应用选中项虚槽（vt+0x14c；事实② Cancel 支）。
pub const REALM_SELECTOR_APPLY_SLOT: u32 = 0x14c;

// ─────────────────────────
// 域界查询（FUN_6f2c1a00）
// ─────────────────────────

/// 域界查询纯核（FUN_6f2c1a00；事实②原文公式逐字）：
/// `this+0x4 < this+0x1c+0xc ? this+0x4 : -1`。
///
/// 入参即两字段读数（字段偏移见 [`REALM_PROBE_CURSOR_FIELD`] /
/// [`REALM_PROBE_BASE_FIELD`]）；返值＝选中 realm 索引（-1＝越界哨兵）。
pub fn realm_index_probe(cursor_4: i32, base_1c: i32) -> i32 {
    if cursor_4 < base_1c + 0xc {
        cursor_4
    } else {
        -1
    }
}

/// 域界查询两字段偏移（事实②公式字段）。
pub const REALM_PROBE_CURSOR_FIELD: u32 = 0x4;
pub const REALM_PROBE_BASE_FIELD: u32 = 0x1c;

// ─────────────────────────
// 对话框栈容器（+0x4b0/+0x4b4/+0x4b8）
// ─────────────────────────

/// 对话框栈容器（事实②：`{+0x4b0 上限,+0x4b4 计数,+0x4b8 元素数组}`）。
///
/// 元素＝栈标识 dword（事实② slot21 分支语义：0=主屏退出、1=RealmSelect、
/// ≥2=BN 族）；扩容原语两件见 [`realm_mode_va::DIALOG_STACK_GROW`]。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DialogStack {
    /// +0x4b0 上限（0＝未扩容原语形状——原版 resize 由 FUN_6f2e5ae0 承载，
    /// 产品侧按 Vec 容量隐式承载）。
    pub cap: u32,
    /// +0x4b4 计数。
    pub count: u32,
    /// +0x4b8 元素数组（产品 Vec 承载；`count` 与 `items.len()` 由
    /// [`DialogStack::invariant_ok`] 对合）。
    pub items: Vec<u32>,
}

impl DialogStack {
    /// 容量/计数/数组三方对合（诊断面）。
    pub fn invariant_ok(&self) -> bool {
        self.count == self.items.len() as u32
            && (self.cap == 0 || self.items.len() <= self.cap as usize)
    }

    /// push（FUN_6f2b3110 形状——模式切换体 p≠当前值支；E-0271① 同原语）。
    /// `cap` 非零且已满→`Err`（原版扩容走 FUN_6f2e5ae0，产品结构化上交）。
    pub fn push(&mut self, v: u32) -> Result<(), DialogStackFull> {
        if self.cap != 0 && self.items.len() >= self.cap as usize {
            return Err(DialogStackFull);
        }
        self.items.push(v);
        self.count = self.items.len() as u32;
        Ok(())
    }

    /// MM case0xf「弹一」（计数-1 取尾；不触元素槽内容语义）。
    pub fn pop_one(&mut self) -> Option<u32> {
        let v = self.items.pop();
        if v.is_some() {
            self.count = self.items.len() as u32;
        }
        v
    }

    /// 栈顶读数（slot21 分发读形 `[+0x4b8 + (+0x4b4-1)*4]`；空栈＝`None`）。
    pub fn top(&self) -> Option<u32> {
        self.items.last().copied()
    }
}

/// 栈满结构化拒绝（原版扩容原语 FUN_6f2e5ae0 承载；产品不静默）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DialogStackFull;

// ─────────────────────────
// MM slot21 栈顶分发（FUN_6f2d78a0 栈支）
// ─────────────────────────

/// MM slot21 栈支分派结果（事实②三分支逐字；0x200 门＋+0x5d8 门在
/// [`slot21_stack_dispatch`] 入参语境承载）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot21Outcome {
    /// 栈顶 0→退出链 [`realm_mode_va::EXIT_CHAIN`]。
    Exit,
    /// 栈顶 1→RealmCancel [`realm_mode_va::CANCEL_HANDLER`]。
    RealmCancel,
    /// 栈顶 ≥2→BN 关闭序 [`realm_mode_va::BN_CLOSE`]。
    BnClose,
}

/// MM slot21 栈顶分发纯核（事实②：对话框栈顶 `[+0x4b8 + (+0x4b4-1)*4]`
/// →0 退出／1 RealmCancel／≥2 BN 关闭序）。
///
/// **空栈返 `None`**（原版读 `[count-1]` 槽，空栈支未转录——调用方不得派生
/// 行为，登记待取证）。
pub fn slot21_stack_dispatch(stack: &DialogStack) -> Option<Slot21Outcome> {
    match stack.top()? {
        0 => Some(Slot21Outcome::Exit),
        1 => Some(Slot21Outcome::RealmCancel),
        _ => Some(Slot21Outcome::BnClose),
    }
}

/// MM slot21 的 0x200 门＋+0x5d8 门复合支纯核（事实②：`+0x5d8!=0→点击音+
/// [`realm_mode_va::RELAUNCH`]`）。
///
/// 两门读数由调用方承载（event+0x10 与 this+0x5d8）；返 `true`＝走 relaunch
/// 支（点击音先行）。`false`＝落栈支（[`slot21_stack_dispatch`]）。
pub fn slot21_relaunch_gate(gate_event: u32, gateway_flag_5d8: u32) -> bool {
    gate_event == SLOT21_GATE_EVENT && gateway_flag_5d8 != 0
}

// ─────────────────────────
// OK/Cancel/模式切换体（事实②逐支）
// ─────────────────────────

/// CMainMenu realm 域状态块（事实②字段域承载——屏对象 `this` 的 realm 相关
/// 字段切片；**字段语义只按事实②已录面**）。
#[derive(Debug, Clone, Default)]
pub struct RealmModeState {
    /// +0x4a4 Logo 态（事实② p≠0 支写点；`None`＝未写）。
    pub logo_state_4a4: Option<u32>,
    /// +0x4a8 realm 模式激活标记（0＝未激活；事实② OK/Cancel/模式切换三门）。
    pub realm_active_4a8: u32,
    /// +0x4c0 选中 realm 索引（事实② OK 支写点；`None`＝未写）。
    pub selected_realm_4c0: Option<u32>,
    /// +0x220 音频/媒体域（事实② p==0 支「音频 tag0x10 on +0x220」读点）。
    pub audio_field_220: u32,
    /// 对话框栈（+0x4b0/+0x4b4/+0x4b8）。
    pub dialog_stack: DialogStack,
    /// +0x5d8 gateway 对话框在挂标记（刀二①写站 1）。
    pub gateway_flag_5d8: u32,
}

/// OK 共体（case 2/0x12，`FUN_6f2dac00`）分派结果（事实②两支）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RealmOkOutcome {
    /// +0x4a8==0（realm 未激活）支：域界查询→存 +0x4c0→激活
    /// （[`realm_mode_va::MODE_SWITCH`] p=1）。
    Activate { selected: i32 },
    /// +0x4a8!=0 支：退出（[`realm_mode_va::MODE_SWITCH`] p=0）。
    Deactivate,
}

/// OK 共体纯核（事实②逐支；可见门已过语境——门零支未转录，见模块注记）。
///
/// `probe`＝[`realm_index_probe`] 读数（域界查询在存 +0x4c0 之前）。
pub fn realm_ok_case(state: &RealmModeState, probe: i32) -> RealmOkOutcome {
    if state.realm_active_4a8 == 0 {
        RealmOkOutcome::Activate { selected: probe }
    } else {
        RealmOkOutcome::Deactivate
    }
}

/// OK 激活支的状态写回（存 +0x4c0→+0x4a8=1；事实②序——写先于激活调用）。
pub fn realm_ok_activate(state: &mut RealmModeState, selected: i32) {
    state.selected_realm_4c0 = Some(selected as u32);
    state.realm_active_4a8 = 1;
}

/// Cancel 体（case 0x13，`FUN_6f2dabd0`）纯核（事实②：`this+0x248 对象
/// vt+0x14c(+0x4c0,1)` 应用选中项→退出）。
///
/// 返值＝应用调用两实参（选中索引、第二实参 1）；状态写回走
/// [`realm_mode_switch`] p=0（与事实②「+`FUN_6f2ec560(0)`」同序）。
pub fn realm_cancel_case(state: &RealmModeState) -> Option<(u32, u32)> {
    state.selected_realm_4c0.map(|selected| (selected, 1))
}

/// 模式切换体（`FUN_6f2ec560(p)`）逐步记录（事实②逐支顺序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RealmModeStep {
    /// p≠当前 +0x4a8→对话框栈 push（[`realm_mode_va::DIALOG_STACK_PUSH`]）。
    DialogPush,
    /// p≠0→Logo 态布防（[`realm_mode_va::LOGO_ARM`] 1＋
    /// [`realm_mode_va::LOGO_DISARM`] 0；+0x4a4 写）。
    LogoArm,
    /// Logo 态伴随（sprite [`realm_mode_va::LOGO_SPRITE`]＋媒体播放态
    /// [`realm_mode_va::MEDIA_PLAY_STATE`]；事实② +0x4a4 注记）。
    LogoMedia,
    /// p==0→音频 tag [`REALM_EXIT_AUDIO_TAG`] on +0x220＋清 +0x4a8。
    ExitAudio,
}

/// 模式切换体纯核（事实②逐支顺序：`p≠+0x4a8→push`→`p≠0: Logo 态`／
/// `p==0: 音频+清`）。
///
/// 返值＝已执行步骤序（审计面）；状态写回就地生效。
pub fn realm_mode_switch(state: &mut RealmModeState, p: u32) -> Vec<RealmModeStep> {
    let mut steps = Vec::new();
    if p != state.realm_active_4a8 {
        // 原版 push 由 FUN_6f2b3110 承载（栈满扩容 FUN_6f2e5ae0）；产品侧
        // 栈满时结构化拒绝不 push（cap==0＝未设上限形状，直落）。
        if state.dialog_stack.push(p).is_ok() {
            steps.push(RealmModeStep::DialogPush);
        }
    }
    if p != 0 {
        state.logo_state_4a4 = Some(p);
        state.realm_active_4a8 = p;
        steps.push(RealmModeStep::LogoArm);
        steps.push(RealmModeStep::LogoMedia);
    } else {
        state.audio_field_220 = REALM_EXIT_AUDIO_TAG;
        state.realm_active_4a8 = 0;
        steps.push(RealmModeStep::ExitAudio);
    }
    steps
}

// ─────────────────────────
// gateway 对话框体（FUN_6f2f1190；刀二①——+0x5d8 写方）
// ─────────────────────────

/// gateway 对话框体成功支建序（刀二①逐站顺序；站体 VA 对
/// [`realm_mode_va`]）。
pub const GATEWAY_DIALOG_BUILD_STEPS: [&str; 8] = [
    "create_frame_5f4(FUN_6f0a66a0)",
    "layout(FUN_6f0a6e70(2))",
    "layout_color(FUN_6f0a6e40(0xaa000000))",
    "factory(FUN_6f0909c0→+0x5f8 BattleNetPatchDialog)",
    "border(FUN_6f0bd8a0(4,…))",
    "event_register(FUN_6f0ac090(0x21,this,1))",
    "show(vt+0xd4)",
    "flag_5d8=1 + double_register(FUN_6f30eda0(this,0))",
];

/// gateway 对话框体分派结果（刀二①两支）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GatewayDialogOutcome {
    /// 成功支：建帧→…→**+0x5d8=1**→双注册（序见
    /// [`GATEWAY_DIALOG_BUILD_STEPS`]）。
    Built,
    /// 失败支（5/0xe/其他）：取串+弹窗 (0,0,0,4,1)——取串键未取证，
    /// 弹窗形状 [`crate::glue::popupface`] 承载。
    Failed { code: u32 },
}

/// gateway 对话框体纯核（刀二①；`factory_ok`＝工厂链 [`realm_mode_va::FRAME_FACTORY`]
/// 成败代理——原文失败支触发码 {5,0xe,其他}）。
pub fn gateway_dialog_body(factory_ok: bool, fail_code: u32) -> GatewayDialogOutcome {
    if factory_ok {
        GatewayDialogOutcome::Built
    } else {
        GatewayDialogOutcome::Failed { code: fail_code }
    }
}

/// 成功支状态写回（+0x5d8=1；刀二①写站——事实②读点的写方闭合）。
pub fn gateway_dialog_mark(state: &mut RealmModeState) {
    state.gateway_flag_5d8 = 1;
}

// ═══════════════════════════════════════════════════════════════════════
// 运行时接线（2026-12-19 MENU-CSCREENS-W 续棒 R498·R497 沿留①）：
// realm 模式进入链接 menuflow 定时器泵——布防步接 CEventTimer 泵
// （E-0270②⑤ 布防/墙钟泵承载），到期经 dispatch_case(2, 0xe/0xf) 回投
// 既有显隐消费端（[`EventRuntime::realm_select_visibility`]·dispatch_main_menu
// case 0xe/0xf 臂既档）；DialogPush 步接 [`crate::glue::screenmgr::GlueMgr::push_main_menu_dialog_stack`]
// （FUN_6f2b3110 同原语·E-0271①·callers 五站含 Realm 模式既档）。
// ═══════════════════════════════════════════════════════════════════════

/// 布防 tag：LogoArm 步＝0xe（到期 case 0xe＝RealmSelect 槽53 显示）；
/// ExitAudio 步＝0xf（到期 case 0xf＝槽52 再隐藏）——值与
/// [`super::realmselect::CASE_SHOW`]/[`super::realmselect::CASE_HIDE`] 同源复用。
pub const REALM_ARM_SHOW_TAG: u32 = super::realmselect::CASE_SHOW;
pub const REALM_ARM_HIDE_TAG: u32 = super::realmselect::CASE_HIDE;

impl EventRuntime {
    /// realm 模式切换运行时接线（E-0273 事实② 序：模式切换体→对话框栈
    /// push→布防）。
    ///
    /// 纯核 [`realm_mode_switch`] 驱动状态写回；逐步副作用：
    /// - `DialogPush` → [`crate::glue::screenmgr::GlueMgr::push_main_menu_dialog_stack`]（FUN_6f2b3110
    ///   同原语；首入清离场旗 bit0 面在彼端承载）；
    /// - `LogoArm` → 布防 `(2, tag 0xe)` CEventTimer（E-0270②⑤ 布防原语，
    ///   site＝[`realm_mode_va::LOGO_ARM`]）；
    /// - `ExitAudio` → 布防 `(2, tag 0xf)`（site＝[`realm_mode_va::LOGO_DISARM`]）。
    ///
    /// **布防延迟实参值未取证**（`FUN_6f2af360`/`FUN_6f2af220` 的 delay 实参
    /// 不在 E-0273 事实②原文）——`delay_secs` 调用方透传（媒体时长源=
    /// `timer_media_durations` 登记域·E-0270⑤ 同口径；`<=0.0` 走既有媒体
    /// 缺席停摆臂不布防）。到期消费＝泵 `dispatch_case(2, tag)` 回投既有
    /// case 0xe/0xf 显隐臂（[`Self::realm_select_visibility`]）。
    pub fn realm_mode_enter(
        &mut self,
        state: &mut RealmModeState,
        p: u32,
        delay_secs: f32,
        now_secs: f64,
    ) -> Vec<RealmModeStep> {
        let steps = realm_mode_switch(state, p);
        for s in &steps {
            match s {
                RealmModeStep::DialogPush => {
                    let _ = self.mgr.push_main_menu_dialog_stack();
                }
                RealmModeStep::LogoArm => {
                    let _ = self.arm_case_timer(
                        2,
                        REALM_ARM_SHOW_TAG,
                        realm_mode_va::LOGO_ARM,
                        delay_secs,
                        now_secs,
                    );
                }
                RealmModeStep::ExitAudio => {
                    let _ = self.arm_case_timer(
                        2,
                        REALM_ARM_HIDE_TAG,
                        realm_mode_va::LOGO_DISARM,
                        delay_secs,
                        now_secs,
                    );
                }
                RealmModeStep::LogoMedia => {}
            }
        }
        steps
    }
}

#[cfg(test)]
mod tests {
    use super::super::ActionEvent;
    use super::*;

    /// 域界查询公式逐字（事实②：+0x4 < +0x1c+0xc ? +0x4 : -1）。
    #[test]
    fn probe_formula_literal() {
        assert_eq!(realm_index_probe(4, 0x1c), 4); // 4 < 0x28
        assert_eq!(realm_index_probe(0, 0), 0); // 0 < 0xc
        assert_eq!(realm_index_probe(0x28, 0x1c), -1); // 0x28 < 0x28 不成立
        assert_eq!(realm_index_probe(0x29, 0x1c), -1);
    }

    /// 对话框栈容器三方对合＋push/pop/栈顶（事实②容器形）。
    #[test]
    fn dialog_stack_container() {
        let mut s = DialogStack::default();
        assert!(s.invariant_ok());
        assert_eq!(s.top(), None);
        s.cap = 4;
        assert!(s.push(0).is_ok());
        assert!(s.push(1).is_ok());
        assert!(s.push(2).is_ok());
        assert_eq!(s.count, 3);
        assert!(s.invariant_ok());
        assert_eq!(s.top(), Some(2));
        assert_eq!(s.pop_one(), Some(2));
        assert_eq!(s.count, 2);
        // 栈满结构化拒绝。
        s.cap = 2;
        assert_eq!(s.push(9), Err(DialogStackFull));
        assert_eq!(s.count, 2);
    }

    /// MM slot21 栈支三分支＋空栈 None（事实②）。
    #[test]
    fn slot21_dispatch_branches() {
        let mut s = DialogStack::default();
        assert_eq!(slot21_stack_dispatch(&s), None); // 空栈支未转录
        s.items = vec![0];
        s.count = 1;
        assert_eq!(slot21_stack_dispatch(&s), Some(Slot21Outcome::Exit));
        s.items = vec![2, 1];
        s.count = 2;
        assert_eq!(slot21_stack_dispatch(&s), Some(Slot21Outcome::RealmCancel));
        s.items = vec![1, 5];
        s.count = 2;
        assert_eq!(slot21_stack_dispatch(&s), Some(Slot21Outcome::BnClose));
    }

    /// slot21 双门复合支（0x200 ∧ +0x5d8）。
    #[test]
    fn slot21_relaunch_gate_literal() {
        assert!(slot21_relaunch_gate(SLOT21_GATE_EVENT, 1));
        assert!(!slot21_relaunch_gate(SLOT21_GATE_EVENT, 0));
        assert!(!slot21_relaunch_gate(0x19, 1));
    }

    /// OK 共体两支＋激活写回序（存 +0x4c0 先于激活）。
    #[test]
    fn realm_ok_case_branches() {
        let mut st = RealmModeState::default();
        assert_eq!(
            realm_ok_case(&st, realm_index_probe(4, 0x1c)),
            RealmOkOutcome::Activate { selected: 4 }
        );
        realm_ok_activate(&mut st, 4);
        assert_eq!(st.selected_realm_4c0, Some(4));
        assert_eq!(st.realm_active_4a8, 1);
        assert_eq!(realm_ok_case(&st, 4), RealmOkOutcome::Deactivate);
    }

    /// Cancel 应用实参对（+0x4c0,1）＋无选中 None。
    #[test]
    fn realm_cancel_apply_pair() {
        let mut st = RealmModeState::default();
        assert_eq!(realm_cancel_case(&st), None);
        st.selected_realm_4c0 = Some(3);
        assert_eq!(realm_cancel_case(&st), Some((3, 1)));
    }

    /// 模式切换体逐支序（p≠当前→push；p≠0 Logo 态；p==0 音频+清）。
    #[test]
    fn mode_switch_step_order() {
        let mut st = RealmModeState::default();
        let steps = realm_mode_switch(&mut st, 1);
        assert_eq!(
            steps,
            vec![
                RealmModeStep::DialogPush,
                RealmModeStep::LogoArm,
                RealmModeStep::LogoMedia
            ]
        );
        assert_eq!(st.dialog_stack.items, vec![1]);
        assert_eq!(st.logo_state_4a4, Some(1));
        assert_eq!(st.realm_active_4a8, 1);
        // 同值再切（p==当前 +0x4a8）＝无 push。
        let steps = realm_mode_switch(&mut st, 1);
        assert_eq!(
            steps,
            vec![RealmModeStep::LogoArm, RealmModeStep::LogoMedia]
        );
        // 退出支。
        let steps = realm_mode_switch(&mut st, 0);
        assert_eq!(
            steps,
            vec![RealmModeStep::DialogPush, RealmModeStep::ExitAudio]
        );
        assert_eq!(st.audio_field_220, REALM_EXIT_AUDIO_TAG);
        assert_eq!(st.realm_active_4a8, 0);
    }

    /// gateway 对话框体两支＋+0x5d8 写站（刀二①）。
    #[test]
    fn gateway_dialog_outcomes() {
        assert_eq!(gateway_dialog_body(true, 5), GatewayDialogOutcome::Built);
        assert_eq!(
            gateway_dialog_body(false, 5),
            GatewayDialogOutcome::Failed { code: 5 }
        );
        assert_eq!(
            gateway_dialog_body(false, 0xe),
            GatewayDialogOutcome::Failed { code: 0xe }
        );
        let mut st = RealmModeState::default();
        gateway_dialog_mark(&mut st);
        assert_eq!(st.gateway_flag_5d8, 1);
    }

    /// 锚常量自洽（事实②＋刀二原文地址逐字）。
    #[test]
    fn anchor_constants() {
        assert_eq!(realm_mode_va::OK_HANDLER, 0x6f2d_ac00);
        assert_eq!(realm_mode_va::CANCEL_HANDLER, 0x6f2d_abd0);
        assert_eq!(realm_mode_va::MODE_SWITCH, 0x6f2e_c560);
        assert_eq!(realm_mode_va::REALM_INDEX_PROBE, 0x6f2c_1a00);
        assert_eq!(realm_mode_va::SLOT21_BODY, 0x6f2d_78a0);
        assert_eq!(realm_mode_va::GATEWAY_DIALOG_BODY, 0x6f2f_1190);
        assert_eq!(realm_mode_va::DIALOG_STACK_RESIZE, 0x6f2e_5ae0);
        assert_eq!(realm_mode_va::DIALOG_STACK_GROW, [0x6f2a_fe10, 0x6f2e_0740]);
        assert_eq!(GATEWAY_DIALOG_EVENT, 0x21);
        assert_eq!(GATEWAY_LAYOUT_COLOR_ARG, 0xaa00_0000);
        assert_eq!(SLOT21_GATE_EVENT, 0x200);
        assert_eq!(REALM_EXIT_AUDIO_TAG, 0x10);
        assert_eq!(GATEWAY_DIALOG_BUILD_STEPS.len(), 8);
    }

    /// 运行时接线闭环（R498·R497 沿留①）：`realm_mode_enter` 布防→
    /// `pump_case_timers` 到期→`dispatch_case(2, tag)`→既有 case 0xe/0xf 臂
    /// 消费（TimerExpired＋Dispatched log；arena 无 RealmSelect 帧走结构化
    /// Recorded 臂）。退出支 tag 0xf 同链；对话框栈 push 走 GlueMgr 深度面。
    #[test]
    fn realm_mode_enter_pump_loop() {
        use crate::glue::screenmgr::ExtEvent;
        let mut rt = EventRuntime::default();
        let mut state = RealmModeState::default();
        // 激活支：p=1（未激活→push＋LogoArm 布防 tag 0xe）。
        let steps = rt.realm_mode_enter(&mut state, 1, 0.5, 10.0);
        assert_eq!(steps.first(), Some(&RealmModeStep::DialogPush));
        assert!(steps.contains(&RealmModeStep::LogoArm));
        // 对话框栈 push 已发生（默认 EventRuntime 无屏 2 注册＝depth 0/false
        // 形状级；首入清离场旗面归 [`GlueMgr::push_main_menu_dialog_stack`]
        // 自身测试）。
        // 布防条目在案（tag 0xe·site=LOGO_ARM）。
        assert!(
            rt.case_timers
                .iter()
                .any(|t| t.screen == 2 && t.tag == REALM_ARM_SHOW_TAG),
            "tag 0xe 应已布防"
        );
        // 泵到期（now=10.6 > deadline=10.5）→派发 case 0xe。
        let n = rt.pump_case_timers(10.6);
        assert_eq!(n, 1);
        assert!(
            rt.log.iter().any(|e| matches!(
                e,
                ActionEvent::TimerExpired {
                    screen: 2,
                    tag: REALM_ARM_SHOW_TAG
                }
            )),
            "TimerExpired(2, 0xe) 应记录"
        );
        assert!(
            rt.log.iter().any(|e| matches!(
                e,
                ActionEvent::Dispatched {
                    screen: 2,
                    case: 0xe
                }
            )),
            "Dispatched(2, 0xe) 应记录"
        );
        // arena 无 RealmSelect 帧＝消费端结构化 Recorded 臂（帧缺席）。
        assert!(
            rt.log.iter().any(|e| matches!(
                e,
                ActionEvent::Recorded {
                    screen: 2,
                    case: 0xe,
                    ..
                }
            )),
            "case 0xe 消费端（帧缺席结构化臂）应记录"
        );
        // 退出支：p=0→ExitAudio 布防 tag 0xf（p≠当前值 1→先 push）。
        let steps = rt.realm_mode_enter(&mut state, 0, 0.3, 11.0);
        assert!(steps.contains(&RealmModeStep::ExitAudio));
        let n = rt.pump_case_timers(11.5);
        assert_eq!(n, 1);
        assert!(
            rt.log.iter().any(|e| matches!(
                e,
                ActionEvent::Dispatched {
                    screen: 2,
                    case: 0xf
                }
            )),
            "Dispatched(2, 0xf) 应记录"
        );
        // 延迟<=0＝媒体缺席停摆臂（不布防不建柄）。
        let before = rt.case_timers.len();
        rt.realm_mode_enter(&mut state, 1, 0.0, 12.0);
        assert_eq!(
            rt.case_timers.iter().filter(|t| t.screen == 2).count(),
            before,
            "delay<=0 不建新柄"
        );
    }
}
