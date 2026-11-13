//! 游戏结束菜单控制器（CGameOverMenu）与结果对话框（CGameResultDialog）语义面。
//!
//! 证据：E-0177（GOM 身份/11 槽/三 case/离场链/GRD 四绑定/文案变体/帧显隐极性）+
//! E-0196（五内层体收口）+ E-0126（SS 退场族与 `DAT_6fb69028=0x11` 哨兵）+
//! E-0109（`FUN_6f30eda0` 通道通知）+ E-0013（12=ScoreScreenFrame）+
//! E-0130/E-0111（GameResultDialog.fdf 生效档与 GAMEOVER_* 键域）。
//!
//! 证据契约：
//! - 输入：事件载荷（`*(event+8)`：0/1/2）、玩家位图判定 `decided`
//!   （`FUN_6f30e8e0 != 0` 即已分胜负）、GOM 字段 `+0x10` 离场去向旗与
//!   `+0x14` 变体旗；
//! - 前置：GOM 已由 [`super::gameui::targets::GOM_LAZY_GETTER_VA`] 构造并置于
//!   `CGameUI+0x22c`（宿主面归 [`super::gameui`]）；
//! - 预期：本模块只产出「走哪条路 / 按什么次序 / 绑哪个键」的结构结论，
//!   不渲染、不推进世界、不读进程——运行期能力边界沿 P2 构造级口径。
//!
//! 不重复：[`crate::dialog`] 已登记 GRD vtable/59 槽差分静态面，
//! [`super::gameui`] 已登记单例/惰性域/模态切换机制——本模块只补控制器
//! 生命周期与退出语义。未列动作不臆造：case0 `exit_flag!=0` 支与录像路
//! 「CGameUI 域四体」均按档内原文以不透明步登记。

/// CGameOverMenu 自有锚（E-0177 §G1）。
pub mod targets {
    /// 对象 vtable（E-0089 勘误后口径；0x6f98fb4c 属 CChatMode）。
    pub const VT_VA: u32 = 0x6f99_0d20;
    /// 对象字节数（`Ordinal_401(0x18,"CGameUI.cpp",0x9a0)`）。
    pub const OBJECT_SIZE: u32 = 0x18b;
    /// 槽3 本类事件分发器（switch 三 case）。
    pub const SLOT3_VA: u32 = 0x6f3a_0170;
    /// 对局结束 UI 入口（唯一惰性 getter caller）。
    pub const ENTRY_VA: u32 = 0x6f1c_2a90;
    /// 第一入口链上游（E-0124 CModelCinematic 触发面尾调）。
    pub const ENTRY_FIRST_CALLER_VA: u32 = 0x6f1c_2a10;
    /// 第二入口（CLoading 完成交接面）。
    pub const ENTRY_LOADING_CALLER_VA: u32 = 0x6f2e_e590;
    /// 离场体（case2）。
    pub const LEAVE_BODY_VA: u32 = 0x6f39_1f50;
    /// 三按钮禁用体（case1 首步）。
    pub const DISABLE_BUTTONS_VA: u32 = 0x6f39_2140;
    /// 文案/按钮变体体（`FUN_6f3b3040` 唯一下游）。
    pub const VARIANT_BODY_VA: u32 = 0x6f3b_3060;
    /// 通道通知原语（网络离场，E-0109）。
    pub const CHANNEL_NOTIFY_VA: u32 = 0x6f30_eda0;
    /// CScreenFrame get-or-create（E-0108 消费侧）。
    pub const SCREEN_FRAME_VA: u32 = 0x6f0c_a020;
    /// glue 侧复位 `FUN_6f2c0920`。
    pub const GLUE_RESET_VA: u32 = 0x6f2c_0920;
    /// SS 退场族（E-0126）。
    pub const SS_EXIT_VA: u32 = 0x6f2e_2790;
    /// 对话框高度自适应体。
    pub const HEIGHT_ADAPT_VA: u32 = 0x6f0b_d7c0;
    /// 高度重排版（`FUN_6f0bd630(1)`）。
    pub const RELAYOUT_VA: u32 = 0x6f0b_d630;

    /// CGameResultDialog 类名串（GOM ctor 按名建帧用）。
    pub const GRD_NAME: &str = "GameResultDialog";
    pub const GRD_NAME_VA: u32 = 0x6f98_b59c;
    /// 注册表项函数指针（E-0165 §⑤ 同值）。
    pub const GRD_FACTORY_VA: u32 = 0x6f34_8520;
    /// 分配字节数（`Ordinal_401(0x17c,…CGameResultDialog.h,0x26)`）。
    pub const GRD_OBJECT_SIZE: u32 = 0x17c;
    /// 槽55 FDF 装载体（四按名绑定）。
    pub const GRD_SLOT55_VA: u32 = 0x6f39_5940;
    /// 槽3 本类分发器（零码事件→restart 自处理）。
    pub const GRD_SLOT3_VA: u32 = 0x6f3a_01b0;
    /// 槽3 零码事件体（restart 自处理）。
    pub const GRD_RESTART_BODY_VA: u32 = 0x6f3a_5940;
}

/// RTTI 名（`dialog.rs` 同源 ClassRow）。
pub const RTTI_NAME: &str = ".?AVCGameOverMenu@@";
/// 结果对话框 RTTI 名。
pub const GRD_RTTI_NAME: &str = ".?AVCGameResultDialog@@";
/// 宿主域 `CGameUI+0x22c`（单一事实源在 [`super::gameui::domain`]）。
pub const HOST_DOMAIN_OFF: u32 = super::gameui::domain::GAME_OVER_MENU;

/// 宿主字段偏移（E-0177 事实①）。
pub mod field {
    /// `+0xc` = GameResultDialog 帧对象。
    pub const RESULT_FRAME: u32 = 0x0c;
    /// `+0x10` = 离场去向旗（ctor 写 1；`!=0` 支 SetScreen(0xc)）。
    pub const EXIT_FLAG: u32 = 0x10;
    /// `+0x14` = 变体旗（getter 经 `FUN_6f3b3040` 置 1）。
    pub const VARIANT_FLAG: u32 = 0x14;
    /// ctor 入口默认值（`+0x10=1`）。
    pub const EXIT_FLAG_DEFAULT: u32 = 1;
}

/// 事件载荷（`*(event+8)`；ctor 注册 0/1，码 2 为直接处理且投递方未定位）。
pub mod event {
    /// 确认键载荷（类别键 `0x40120064`）。
    pub const CONTINUE: u32 = 0;
    /// 取消键载荷（类别键 `0x40120065`）。
    pub const QUIT: u32 = 1;
    /// 离场载荷（无 ctor 注册；E-0177 未决①）。
    pub const LEAVE: u32 = 2;
    /// 接收侧消费码全集（E-0196 事实②；投递方仍未决）。
    pub const CONSUMED_CODES: [u32; 3] = [CONTINUE, QUIT, LEAVE];
    /// 确认类别键。
    pub const CONFIRM_KEY: u32 = 0x4012_0064;
    /// 取消类别键。
    pub const CANCEL_KEY: u32 = 0x4012_0065;
}

/// 11 槽逐槽定名（E-0177 §G1；全槽体在档）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slot {
    pub index: usize,
    pub va: u32,
    pub role: SlotRole,
}

/// 槽语义（以档内逐槽描述为准，不引申）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotRole {
    /// slot0：Release 门（该帧非空→`vt+4` 传 1）。
    ReleaseGate,
    /// slot1：删除析构（CObserver 基析构+释放 0x18B）。
    DeletingDestructor,
    /// slot2：CObserver::AddObserver（注册 0x40120064/65 即虚调本槽）。
    AddObserver,
    /// slot3：本类事件分发（continue/quit/leave 三 case）。
    EventDispatch,
    /// slot4：OnEvent 转发到 `vt+0x14`。
    OnEventForward,
    /// slot5：纯虚占位（E-0102 锚）。
    PureVirtual,
    /// slot6：恒真谓词（return 1）。
    ConstantTruePredicate,
    /// slot7：恒真（return 1；GOM/EscMenu/ChatMode 共享）。
    ConstantTrue,
    /// slot8：尾跳重派发到 slot6（模态切换方据此取输入接管判定）。
    InputTakeoverProbe,
    /// slot9：onActivate（显示结果对话框帧）。
    OnActivate,
    /// slot10：onDeactivate（隐藏结果对话框帧）。
    OnDeactivate,
}

pub const SLOTS: [Slot; 11] = [
    Slot {
        index: 0,
        va: 0x6f03_1fb0,
        role: SlotRole::ReleaseGate,
    },
    Slot {
        index: 1,
        va: 0x6f38_a390,
        role: SlotRole::DeletingDestructor,
    },
    Slot {
        index: 2,
        va: 0x6f05_6af0,
        role: SlotRole::AddObserver,
    },
    Slot {
        index: 3,
        va: targets::SLOT3_VA,
        role: SlotRole::EventDispatch,
    },
    Slot {
        index: 4,
        va: 0x6f05_62e0,
        role: SlotRole::OnEventForward,
    },
    Slot {
        index: 5,
        va: 0x6f05_6300,
        role: SlotRole::PureVirtual,
    },
    Slot {
        index: 6,
        va: 0x6f39_c8b0,
        role: SlotRole::ConstantTruePredicate,
    },
    Slot {
        index: 7,
        va: 0x6f35_0db0,
        role: SlotRole::ConstantTrue,
    },
    Slot {
        index: 8,
        va: 0x6f35_0100,
        role: SlotRole::InputTakeoverProbe,
    },
    Slot {
        index: 9,
        va: 0x6f38_bd20,
        role: SlotRole::OnActivate,
    },
    Slot {
        index: 10,
        va: 0x6f39_0a60,
        role: SlotRole::OnDeactivate,
    },
];

/// 按槽号取槽记录。
pub fn slot(index: usize) -> Option<&'static Slot> {
    SLOTS.get(index)
}

/// ctor 事件注册一条（`FUN_6f0ac0d0/090` 的 {类别键, 投递码}）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Registration {
    pub key: u32,
    pub payload: u32,
}

/// ctor 注册对（`FUN_6f380880`：确认码 0 / 取消码 1）。
pub const CTOR_REGISTRATIONS: [Registration; 2] = [
    Registration {
        key: event::CONFIRM_KEY,
        payload: event::CONTINUE,
    },
    Registration {
        key: event::CANCEL_KEY,
        payload: event::QUIT,
    },
];

/// case0（continue/确认）去路（E-0177 §G1 逐句）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContinueRoute {
    /// `decided == false`：直接走离场体。
    Leave,
    /// 已分胜负且 `exit_flag == 0`：弹模态栈回正常对局 UI（`FUN_6f356e50`）。
    ModalRestore,
    /// 已分胜负且 `exit_flag != 0`：档内该处理器无进一步动作。
    NoAction,
}

/// case0 去向判定。
///
/// 顺序依档内汇编：先查玩家位图（`FUN_6f30e8e0`），为 0 即离场；
/// 否则再查 `exit_flag`，为 0 走模态回退，非 0 无附加动作。
pub fn continue_route(decided: bool, exit_flag: u32) -> ContinueRoute {
    if !decided {
        ContinueRoute::Leave
    } else if exit_flag == 0 {
        ContinueRoute::ModalRestore
    } else {
        ContinueRoute::NoAction
    }
}

/// case1（quit/取消）去路。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuitRoute {
    /// 已分胜负：`FUN_6f30e9c0(0)`+通道通知（网络离场）。
    ChannelNotify,
    /// 未分胜负：直接离场。
    Leave,
}

/// case1 去向判定（三按钮禁用为两路共同首步，见 [`targets::DISABLE_BUTTONS_VA`]）。
pub fn quit_route(decided: bool) -> QuitRoute {
    if decided {
        QuitRoute::ChannelNotify
    } else {
        QuitRoute::Leave
    }
}

/// 离场链表（`FUN_6f391f50`，E-0177 §G1 汇编全录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitStep {
    /// `FUN_6f30fa20(0x40090081, this, 0)` 类别注销。
    UnregisterCategory { key: u32 },
    /// `FUN_6f2c0920(0)` glue 侧复位。
    GlueReset { arg: u32 },
    /// `FUN_6f0ca020` 取/建 CScreenFrame 并 `vt+0xd4` 显示（回 glue 屏容器）。
    ShowScreenFrame,
    /// `FUN_6f2e6520(0xc, 0)` = 结算屏。
    SetScreen { screen: u32 },
    /// `FUN_6f2c10f0` 读 `+0x184` → 尾跳 `FUN_6f2b31b0`（`vt+0x10c(0)`+`vt+0xd0`）。
    TailTeardown,
    /// `FUN_6f2e2790` SS 退场族（内层含音频停/精灵重建/SetScreen），收尾写哨兵。
    SsExitFamily { no_screen_sentinel: u32 },
}

/// 离场体注销的类别键（E-0177 新键）。
pub const LEAVE_CATEGORY_KEY: u32 = 0x4009_0081;
/// 结算屏枚举（E-0013：12=ScoreScreenFrame）。
pub const SCORE_SCREEN_ENUM: u32 = 0x0c;
/// 无屏哨兵（`DAT_6fb69028`；E-0126 第四写点）。
pub const NO_SCREEN_SENTINEL: u32 = 0x11;

const LEAVE_TO_SCORE: [ExitStep; 5] = [
    ExitStep::UnregisterCategory {
        key: LEAVE_CATEGORY_KEY,
    },
    ExitStep::GlueReset { arg: 0 },
    ExitStep::ShowScreenFrame,
    ExitStep::SetScreen {
        screen: SCORE_SCREEN_ENUM,
    },
    ExitStep::TailTeardown,
];

const LEAVE_TO_SS: [ExitStep; 4] = [
    ExitStep::UnregisterCategory {
        key: LEAVE_CATEGORY_KEY,
    },
    ExitStep::GlueReset { arg: 0 },
    ExitStep::ShowScreenFrame,
    ExitStep::SsExitFamily {
        no_screen_sentinel: NO_SCREEN_SENTINEL,
    },
];

/// 离场分支选择：`exit_flag != 0` → 结算屏；否则 → SS 退场族。
pub fn leave_route(exit_flag: u32) -> &'static [ExitStep] {
    if exit_flag != 0 {
        &LEAVE_TO_SCORE
    } else {
        &LEAVE_TO_SS
    }
}

/// 录像/非对局路（`FUN_6f1c2a90` else 支）的去路步。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplayExitStep {
    /// 「直接 SetScreen」——目标屏实参档内未录，不臆造枚举值。
    DirectSetScreen,
    /// `FUN_6f2c0920(0)`。
    GlueReset { arg: u32 },
    /// CScreenFrame 取/建并 `vt+0xd4` 显示。
    ShowScreenFrame,
    /// CGameUI 域四体（档内只记数量，函数名未录）。
    CGameUiDomainBodies,
    /// `FUN_6f056e00(0x80259, CGameUI[0xef])` 注销。
    UnregisterEvent { key: u32 },
    /// CGameUI `vt+0xd8(1)` 拆卸。
    CGameUiTeardown,
}

/// 录像路注销事件键。
pub const REPLAY_UNREGISTER_KEY: u32 = 0x0008_0259;

/// 录像/非对局路（不出结果对话框）。
pub const REPLAY_EXIT: [ReplayExitStep; 6] = [
    ReplayExitStep::DirectSetScreen,
    ReplayExitStep::GlueReset { arg: 0 },
    ReplayExitStep::ShowScreenFrame,
    ReplayExitStep::CGameUiDomainBodies,
    ReplayExitStep::UnregisterEvent {
        key: REPLAY_UNREGISTER_KEY,
    },
    ReplayExitStep::CGameUiTeardown,
];

/// CGameResultDialog 槽55 绑定：按钮名→字段→接线。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ButtonBinding {
    pub name: &'static str,
    pub name_va: u32,
    pub field_off: u32,
    pub wire: ButtonWire,
}

/// 按钮接线（`FUN_6f0ac160`/`FUN_6f0ac110`/`FUN_6f0bf020`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonWire {
    /// 绑确认类别键 `0x40120064`。
    Confirm,
    /// 绑取消类别键 `0x40120065`。
    Cancel,
    /// 直接投递码（restart 用 0，不经类别键）。
    DirectCode(u32),
}

/// 按钮绑定全表（槽55 `FUN_6f395940` 四按名绑定中的三按钮）。
pub const GRD_BUTTONS: [ButtonBinding; 3] = [
    ButtonBinding {
        name: "GameResultContinueButton",
        name_va: 0x6f99_0de0,
        field_off: 0x170,
        wire: ButtonWire::Confirm,
    },
    ButtonBinding {
        name: "GameResultRestartButton",
        name_va: 0x6f99_0dfc,
        field_off: 0x174,
        wire: ButtonWire::DirectCode(0),
    },
    ButtonBinding {
        name: "GameResultQuitButton",
        name_va: 0x6f99_0e14,
        field_off: 0x178,
        wire: ButtonWire::Cancel,
    },
];

/// 槽55 文本绑定（无接线，`FUN_6f0aa130` SetText 消费）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextBinding {
    pub name: &'static str,
    pub name_va: u32,
    pub field_off: u32,
}

pub const GRD_TEXT: TextBinding = TextBinding {
    name: "GameResultText",
    name_va: 0x6f99_0dd0,
    field_off: 0x16c,
};

/// 按按钮名取绑定。
pub fn button_binding(name: &str) -> Option<&'static ButtonBinding> {
    GRD_BUTTONS.iter().find(|b| b.name == name)
}

/// 文案变体档（switch(p1)：0..3）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Variant {
    ContinueOnly,
    RestartOnly,
    ContinueAndRestart,
    QuitOnly,
}

/// 档值→变体（0..=3 之外如实 None）。
pub fn variant(code: u32) -> Option<Variant> {
    match code {
        0 => Some(Variant::ContinueOnly),
        1 => Some(Variant::RestartOnly),
        2 => Some(Variant::ContinueAndRestart),
        3 => Some(Variant::QuitOnly),
        _ => None,
    }
}

/// 三按钮可见性（Quit 恒显示；Continue/Restart 按变体旗）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Visibility {
    pub continue_button: bool,
    pub restart_button: bool,
    pub quit_button: bool,
}

pub fn variant_visibility(v: Variant) -> Visibility {
    let (c, r) = match v {
        Variant::ContinueOnly => (true, false),
        Variant::RestartOnly => (false, true),
        Variant::ContinueAndRestart => (true, true),
        Variant::QuitOnly => (false, false),
    };
    Visibility {
        continue_button: c,
        restart_button: r,
        quit_button: true,
    }
}

/// 对话框高度自适应：`(重开 + 继续) * 0.4 + 0.112`。
pub fn dialog_height(restart: bool, continue_: bool) -> f32 {
    (u32::from(restart) + u32::from(continue_)) as f32 * 0.4 + 0.112
}

/// 两个按钮标签键（经 `FUN_6f0b2470` 域查）。
pub const LABEL_CONTINUE: &str = "CONTINUE_PLAYING";
pub const LABEL_CONTINUE_VA: u32 = 0x6f99_0dac;
pub const LABEL_RESTART: &str = "RESTART_MISSION";
pub const LABEL_RESTART_VA: u32 = 0x6f99_0dc0;

/// 网络结束文案键（`DAT_6fbe4238` 非 0 时消费）。
pub const GAMEOVER_DISCONNECTED: (&str, u32) = ("GAMEOVER_DISCONNECTED", 0x6f99_0d80);
pub const GAMEOVER_NEUTRAL: (&str, u32) = ("GAMEOVER_NEUTRAL", 0x6f99_0d98);
/// 网络结束判定全局。
pub const DISCONNECT_FLAG_VA: u32 = 0x6fbe_4238;

// ───────── E-0196 消费：五内层体 + 结果码域 + 查询核 + 文案站 ─────────

/// 五内层体锚（E-0196 事实①；E-0177 未决④ 闭合）。
///
/// 只登记体锚与档内已录调用形；各体在 GOM 链上的挂点以 E-0177 正文为准，
/// 不按名字补挂点。
pub mod inner {
    /// 域查壳（105B）：体零外部调用=纯字段读，文案键串经此域查入栈缓冲。
    pub const DOMAIN_QUERY_VA: u32 = 0x6f0b_2470;
    pub const DOMAIN_QUERY_BYTES: u32 = 105;
    /// 重锚壳：`FUN_6f0bcca0` + `FUN_6f0bd630(0)`（重置锚点族）。
    pub const REANCHOR_VA: u32 = 0x6f0b_cb50;
    pub const REANCHOR_FIRST_VA: u32 = 0x6f0b_cca0;
    pub const REANCHOR_RELAYOUT_ARG: u32 = 0;
    /// 输入状态组：`FUN_6f0b9550(4)`（状态 4 装载；slot9 显示体四连调）。
    pub const INPUT_STATE_VA: u32 = 0x6f0b_b4e0;
    pub const INPUT_STATE_LOADER_VA: u32 = 0x6f0b_9550;
    pub const INPUT_STATE_GROUP: u32 = 4;
    /// 显示体内调用次数（`FUN_6f391700` 四连；slot10 恢复组同族）。
    pub const INPUT_STATE_CALLS_IN_SHOW: u32 = 4;
    /// getter 前站：`FUN_6f099980()`（全屏矩形/度量查询，CGameUI 取用链首站）。
    pub const GETTER_FRONT_VA: u32 = 0x6f35_0a70;
    pub const METRIC_QUERY_VA: u32 = 0x6f09_9980;
    /// 显示装配（783B）：`Ordinal_401(0x188,"CGameUI.cpp",0x18f6)` →
    /// `FUN_6f384d50(this+0x428,1)` → `FUN_6f0bd8a0(8,this+0x428,8,0,0.1625f,1)`。
    pub const SHOW_ASSEMBLY_VA: u32 = 0x6f34_f8b0;
    pub const SHOW_ASSEMBLY_BYTES: u32 = 783;
    pub const SHOW_ASSEMBLY_ALLOC_BYTES: u32 = 0x188;
    pub const SHOW_ASSEMBLY_SITE_FILE: &str = "CGameUI.cpp";
    pub const SHOW_ASSEMBLY_SITE_LINE: u32 = 0x18f6;
    pub const SHOW_ANCHOR_OFF: u32 = 0x428;
}

/// `FUN_6f0bd8a0` 锚绑定调用形（首/三实参同值、第四实参 0、尾实参 1）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnchorBind {
    /// 调用宿主体 VA。
    pub body_va: u32,
    /// 首实参（= 第三实参的组号）。
    pub slot: u32,
    /// 父对象内锚域偏移（第二实参宿主域）。
    pub anchor_off: u32,
    /// 第五实参比例。
    pub ratio: f32,
}

/// 两处已录锚绑定站（同一原语、不同组号/域/比例）。
pub const ANCHOR_BINDS: [AnchorBind; 2] = [
    // E-0177 §G2：GRD 槽55 装载体，宿主域 CGameUI+0xb4。
    AnchorBind {
        body_va: targets::GRD_SLOT55_VA,
        slot: 4,
        anchor_off: super::gameui::domain::FRAME_ANCHOR,
        ratio: 0.108,
    },
    // E-0196 事实①：显示装配体，宿主域 +0x428。
    AnchorBind {
        body_va: inner::SHOW_ASSEMBLY_VA,
        slot: 8,
        anchor_off: inner::SHOW_ANCHOR_OFF,
        ratio: 0.1625,
    },
];

/// 结果码来源（E-0196 事实②；E-0177 未决③ 闭合至转发层）。
///
/// 转发不动值：码→变体映射在源体返回域，本模块不推断（未决③ 余半）。
pub mod result_code {
    /// `FUN_6f1c3360`（160B 壳）= `FUN_6f039860()` 单调转发。
    pub const FORWARD_VA: u32 = 0x6f1c_3360;
    pub const FORWARD_BYTES: u32 = 160;
    /// 被转发源（观察者计数/查询族，E-0133 域；与 `fdf::slot55` 登记同址）。
    pub const SOURCE_VA: u32 = 0x6f03_9860;
}

/// 观察者注册查询核（E-0196 事实③；E-0177 未决⑥ 闭合）。
pub mod observer_query {
    /// 查询核（1482B）：`FUN_6f04d1f0` 前置 + 桶走查；`0x4012006x` 域查询即此体。
    pub const CORE_VA: u32 = 0x6f05_6710;
    pub const CORE_BYTES: u32 = 1482;
    /// 查询壳 `FUN_6f0566d0(key)`：`this+8!=0` → 核(key,0)。
    pub const SHELL_VA: u32 = 0x6f05_66d0;
    /// 核前置体（桶走查之外的先导）。
    pub const PREFIX_VA: u32 = 0x6f04_d1f0;
}

/// `GAMEOVER_*` 键串的 `.text` 引用站（E-0177 静态摘要 §6b 两 xref）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextSite {
    pub key: (&'static str, u32),
    pub push_site: u32,
}

/// 两键串站（同体内联，非跨函数参数序；E-0196 事实④）。
pub const GAMEOVER_TEXT_SITES: [TextSite; 2] = [
    TextSite {
        key: GAMEOVER_DISCONNECTED,
        push_site: 0x6f3b_30f2,
    },
    TextSite {
        key: GAMEOVER_NEUTRAL,
        push_site: 0x6f3b_30f7,
    },
];
/// 两站宿主=文案变体体本体（294B，E-0177 §G2）。
pub const GAMEOVER_TEXT_HOST_VA: u32 = targets::VARIANT_BODY_VA;
pub const GAMEOVER_TEXT_HOST_BYTES: u32 = 294;
/// 双参格式化站（Ordinal_578）：两键串作为同一次格式化的两个实参压栈。
pub const GAMEOVER_FORMAT_ORDINAL: u16 = 578;

/// 帧显隐极性（E-0177 三行为证据定案；E-0125/E-0165 表述反了，勘误候选）。
pub mod frame_vt {
    /// 显示 = CFrame 槽53（`vt+0xd4`）。
    pub const SHOW: u32 = 0xd4;
    /// 隐藏 = CFrame 槽52（`vt+0xd0`）。
    pub const HIDE: u32 = 0xd0;
}

// ───────── 刀B 追加段（2026-11-13）：结算段时序模型 ─────────
//
// 证据（在库，零新取证）：E-0177 §G1 三 case 逐句——case0（continue）三支
// 〔未分胜负→离场；已分胜负且 `+0x10==0`→模态回退；`+0x10!=0`→无附加动作〕、
// case1（quit）两支〔三按钮禁用=共同首步 `FUN_6f392140(0)`；已分胜负→通道
// 通知 `FUN_6f30e9c0(0)`+`FUN_6f30eda0(this,0)`，未分胜负→直离场〕、
// case2（leave）=离场体 `FUN_6f391f50` 汇编全录；+ E-0126 事实①③（SS 退场族
// `FUN_6f2e2790`：重入门 guard `DAT_6fb69028 != 0x11`、`(mode != 7)` 分流、
// SetScreen 前后件五体、尾写 `0x11` 哨兵）+ E-0177 极性定案
// （`FUN_6f0ca020(0)` `vt+0xd4` = **显示** CScreenFrame）。
//
// 本段只做「结算段」时序结构：GOM 事件 → 步序列 + 相位终局投影，供
// [`super::ingame`] 相位机消费；判据单一源仍是 [`continue_route`]/
// [`quit_route`]/[`leave_route`]（本段按其结论组合，不另立口径）。
// 未证处不臆造：case0 `NoAction` 支与 case1 通道通知后的离场投递
// （E-0177 未决①——疑网络离场完成回投，接收侧=case2 在档）均显式「保持」。

/// 结算段一步（GOM 三 case 接收侧时序；E-0177 §G1 逐句）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettleStep {
    /// case1 首步（两支共同）：三按钮（`+0x170/174/178`）各虚调 `vt+0x10c` 禁用
    /// （`FUN_6f392140(0)`）。
    DisableButtons,
    /// case1 已分胜负支：`FUN_6f30e9c0(0)` + 通道通知 `FUN_6f30eda0(this,0)`
    /// （E-0109 网络离场原语）。
    ChannelNotify,
    /// case0 已分胜负且 `exit_flag==0` 支：弹模态栈回正常对局 UI
    /// （`FUN_6f34f760(0)` 菜单栈弹顶 + `FUN_6f356ac0(弹顶,0)`）。
    ModalRestore,
    /// case0 已分胜负且 `exit_flag!=0` 支：档内该处理器无进一步动作（不臆造后续）。
    NoAction,
    /// 离场链（case0 未分胜负 / case1 未分胜负 / case2；内序见 [`leave_route`]）。
    Leave(&'static [ExitStep]),
}

/// 结算段终局投影（离场分叉判据与 [`leave_route`] 同源：`exit_flag != 0`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettleTerminal {
    /// 离场链 `exit_flag!=0` 支：`SetScreen(0xc)` → 结算屏（后续经 SS 退场族回主菜单）。
    ScoreScreen,
    /// 离场链 `exit_flag==0` 支：SS 退场族直收（跳过结算屏）→ 主菜单。
    BackToGlue,
    /// 模态回退：回正常对局 UI（不离场）。
    RestoreToGame,
    /// 相位保持：无附加动作（档内汇编到此为止）。
    HoldNoAction,
    /// 相位保持：通道通知已发，离场投递方未证（E-0177 未决①；接收侧=case2 在档）。
    HoldChannelNotify,
}

/// 一条结算段结论：步序列 + 终局投影。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settlement {
    pub steps: &'static [SettleStep],
    pub terminal: SettleTerminal,
}

/// [`SettleTerminal::HoldNoAction`] 的保持说明（断言消息/日志直用）。
pub const HELD_NO_ACTION: &str = "case0 已分胜负且 +0x10!=0：档内该处理器无附加动作（E-0177 §G1）";
/// [`SettleTerminal::HoldChannelNotify`] 的保持说明。
pub const HELD_CHANNEL_NOTIFY: &str =
    "case1 已分胜负：通道通知已发，离场投递方未证（E-0177 未决①）";

const SETTLE_LEAVE_SCORE: [SettleStep; 1] = [SettleStep::Leave(&LEAVE_TO_SCORE)];
const SETTLE_LEAVE_SS: [SettleStep; 1] = [SettleStep::Leave(&LEAVE_TO_SS)];
const SETTLE_RESTORE: [SettleStep; 1] = [SettleStep::ModalRestore];
const SETTLE_NO_ACTION: [SettleStep; 1] = [SettleStep::NoAction];
const SETTLE_QUIT_NOTIFY: [SettleStep; 2] = [SettleStep::DisableButtons, SettleStep::ChannelNotify];
const SETTLE_QUIT_LEAVE_SCORE: [SettleStep; 2] = [
    SettleStep::DisableButtons,
    SettleStep::Leave(&LEAVE_TO_SCORE),
];
const SETTLE_QUIT_LEAVE_SS: [SettleStep; 2] =
    [SettleStep::DisableButtons, SettleStep::Leave(&LEAVE_TO_SS)];

/// GOM 事件（`*(event+8)`，接收侧消费码全集 [`event::CONSUMED_CODES`]）→
/// 结算段结论。未知码如实 `None`（不猜）。
///
/// 输入：事件码 0/1/2、玩家位图判定 `decided`（`FUN_6f30e8e0 != 0` 即已分
/// 胜负）、GOM `+0x10` 离场去向旗（入口恒 1）。判据经 [`continue_route`]/
/// [`quit_route`]/[`leave_route`] 组合——三者任一改判，本表随动（同源）。
pub fn settle(code: u32, decided: bool, exit_flag: u32) -> Option<Settlement> {
    match code {
        event::CONTINUE => Some(match continue_route(decided, exit_flag) {
            ContinueRoute::Leave => leave_settlement(exit_flag),
            ContinueRoute::ModalRestore => Settlement {
                steps: &SETTLE_RESTORE,
                terminal: SettleTerminal::RestoreToGame,
            },
            ContinueRoute::NoAction => Settlement {
                steps: &SETTLE_NO_ACTION,
                terminal: SettleTerminal::HoldNoAction,
            },
        }),
        event::QUIT => Some(match quit_route(decided) {
            QuitRoute::ChannelNotify => Settlement {
                steps: &SETTLE_QUIT_NOTIFY,
                terminal: SettleTerminal::HoldChannelNotify,
            },
            QuitRoute::Leave => leave_settlement_with_disable(exit_flag),
        }),
        event::LEAVE => Some(leave_settlement(exit_flag)),
        _ => None,
    }
}

fn leave_settlement(exit_flag: u32) -> Settlement {
    if exit_flag != 0 {
        Settlement {
            steps: &SETTLE_LEAVE_SCORE,
            terminal: SettleTerminal::ScoreScreen,
        }
    } else {
        Settlement {
            steps: &SETTLE_LEAVE_SS,
            terminal: SettleTerminal::BackToGlue,
        }
    }
}

fn leave_settlement_with_disable(exit_flag: u32) -> Settlement {
    if exit_flag != 0 {
        Settlement {
            steps: &SETTLE_QUIT_LEAVE_SCORE,
            terminal: SettleTerminal::ScoreScreen,
        }
    } else {
        Settlement {
            steps: &SETTLE_QUIT_LEAVE_SS,
            terminal: SettleTerminal::BackToGlue,
        }
    }
}

/// SS 退场族内序骨架步（E-0177 链序引文；VA 未钉处以名登记不臆造）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SsExitStep {
    /// 音频停（E-0177 引文首位；族内具体停音体 VA 未在 E-0126/E-0177 钉定）。
    AudioStop,
    /// 三层精灵重建（`FUN_6f2c2d10`，E-0004/E-0126）。
    SpriteRebuild,
    /// SetScreen（`FUN_6f2e6520`；**目标实参档内未录**，不填枚举值）。
    SetScreen,
    /// 尾写哨兵 `DAT_6fb69028 = 0x11`（E-0126 事实① 第四写点）。
    WriteSentinel,
}

/// 族内序骨架（E-0177 引文「音频停 + 三层精灵重建 + SetScreen +
/// `DAT_6fb69028=0x11`」——档内明示的四步线性序）。
pub const SS_ORDER_SKELETON: [SsExitStep; 4] = [
    SsExitStep::AudioStop,
    SsExitStep::SpriteRebuild,
    SsExitStep::SetScreen,
    SsExitStep::WriteSentinel,
];

/// SS 退场族（`FUN_6f2e2790`）锚与伴生体（E-0126 事实①③）。
pub mod ss_exit_family {
    /// 族体 VA（与 [`super::targets::SS_EXIT_VA`] 同锚）。
    pub const BODY_VA: u32 = super::targets::SS_EXIT_VA;
    /// 重入门：`DAT_6fb69028 != 0x11` 才进族（E-0126 事实①）。
    pub const GUARD_GLOBAL_VA: u32 = 0x6fb6_9028;
    /// 门值与尾写哨兵同值（空闲/退出哨兵；E-0004 构造期 0x11 初值惯例同值）。
    pub const GUARD_SENTINEL: u32 = super::NO_SCREEN_SENTINEL;
    /// 分流读 `(mode != 7)`：7=Campaign（E-0123 mode 值域 {2=MainMenu, 7, 4}）。
    pub const MODE_CAMPAIGN: u32 = 7;
    /// SetScreen 消费点（目标实参档内未录——`SsExitStep::SetScreen` 不带值）。
    pub const SETSCREEN_VA: u32 = crate::glue::setscreen::SETSCREEN_VA;
    /// 三层精灵重建体。
    pub const SPRITE_REBUILD_VA: u32 = 0x6f2c_2d10;
    /// glue 单例复位体（= [`super::targets::GLUE_RESET_VA`]）。
    pub const GLUE_RESET_VA: u32 = super::targets::GLUE_RESET_VA;
    /// CScreenFrame 取/建体（= [`super::targets::SCREEN_FRAME_VA`]）；
    /// `vt+0xd4` 语义 = **显示**（E-0177 极性定案）。
    pub const SCREEN_FRAME_VA: u32 = super::targets::SCREEN_FRAME_VA;
    /// 偏好载入体（`FUN_6f023e00`）。
    pub const PREF_LOAD_VA: u32 = 0x6f02_3e00;
    /// 偏好应用体（`FUN_6f023310`，实参 `(0xc, 2)`）。
    pub const PREF_APPLY_VA: u32 = 0x6f02_3310;
    pub const PREF_APPLY_ARGS: (u32, u32) = (0xc, 2);
    /// 尾写哨兵值（`DAT_6fb69028 = 0x11`）。
    pub const SENTINEL_WRITE: u32 = super::NO_SCREEN_SENTINEL;

    /// SetScreen 前后件四体（E-0126 事实③原文「前后件」——相对线性序未钉，
    /// 并列登记不猜位；三层精灵重建已在骨架步内，不重复列）。
    pub const COMPANIONS: [u32; 4] = [GLUE_RESET_VA, SCREEN_FRAME_VA, PREF_LOAD_VA, PREF_APPLY_VA];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slot_table_complete_and_ordered() {
        assert_eq!(SLOTS.len(), 11);
        for (i, s) in SLOTS.iter().enumerate() {
            assert_eq!(s.index, i);
            assert_eq!(slot(i), Some(s));
        }
        assert_eq!(slot(11), None);
        assert_eq!(slot(3).unwrap().va, targets::SLOT3_VA);
        assert_eq!(slot(9).unwrap().role, SlotRole::OnActivate);
        assert_eq!(slot(10).unwrap().role, SlotRole::OnDeactivate);
        // 11 槽 VA 互异。
        for i in 0..SLOTS.len() {
            for j in (i + 1)..SLOTS.len() {
                assert_ne!(SLOTS[i].va, SLOTS[j].va, "槽 {i} 与 {j} VA 重复");
            }
        }
    }

    #[test]
    fn ctor_registration_pairs() {
        assert_eq!(CTOR_REGISTRATIONS.len(), 2);
        assert_eq!(CTOR_REGISTRATIONS[0].key, event::CONFIRM_KEY);
        assert_eq!(CTOR_REGISTRATIONS[0].payload, event::CONTINUE);
        assert_eq!(CTOR_REGISTRATIONS[1].key, event::CANCEL_KEY);
        assert_eq!(CTOR_REGISTRATIONS[1].payload, event::QUIT);
        // 入口默认离场去向旗=1。
        assert_eq!(field::EXIT_FLAG_DEFAULT, 1);
    }

    #[test]
    fn continue_route_truth_table() {
        use ContinueRoute::*;
        assert_eq!(continue_route(false, 1), Leave);
        assert_eq!(continue_route(false, 0), Leave);
        assert_eq!(continue_route(true, 0), ModalRestore);
        assert_eq!(continue_route(true, 1), NoAction);
    }

    #[test]
    fn quit_route_truth_table() {
        assert_eq!(quit_route(true), QuitRoute::ChannelNotify);
        assert_eq!(quit_route(false), QuitRoute::Leave);
    }

    #[test]
    fn leave_route_branches() {
        let score = leave_route(1);
        assert_eq!(score.len(), 5);
        assert_eq!(
            score[0],
            ExitStep::UnregisterCategory {
                key: LEAVE_CATEGORY_KEY
            }
        );
        assert_eq!(score[1], ExitStep::GlueReset { arg: 0 });
        assert_eq!(score[2], ExitStep::ShowScreenFrame);
        assert_eq!(
            score[3],
            ExitStep::SetScreen {
                screen: SCORE_SCREEN_ENUM
            }
        );
        assert_eq!(score[4], ExitStep::TailTeardown);

        let ss = leave_route(0);
        assert_eq!(ss.len(), 4);
        assert_eq!(
            ss[3],
            ExitStep::SsExitFamily {
                no_screen_sentinel: NO_SCREEN_SENTINEL
            }
        );
        assert_eq!(NO_SCREEN_SENTINEL, 0x11);
        assert_eq!(SCORE_SCREEN_ENUM, 12);
        assert_eq!(LEAVE_CATEGORY_KEY, 0x4009_0081);
    }

    #[test]
    fn replay_exit_has_no_result_dialog() {
        assert_eq!(REPLAY_EXIT.len(), 6);
        assert_eq!(REPLAY_EXIT[0], ReplayExitStep::DirectSetScreen);
        assert_eq!(
            REPLAY_EXIT[4],
            ReplayExitStep::UnregisterEvent {
                key: REPLAY_UNREGISTER_KEY
            }
        );
        assert_eq!(REPLAY_EXIT[5], ReplayExitStep::CGameUiTeardown);
        assert_eq!(REPLAY_UNREGISTER_KEY, 0x80259);
    }

    #[test]
    fn button_bindings_and_text_slot() {
        assert_eq!(GRD_BUTTONS.len(), 3);
        assert_eq!(
            button_binding("GameResultContinueButton").unwrap().wire,
            ButtonWire::Confirm
        );
        assert_eq!(
            button_binding("GameResultRestartButton").unwrap().wire,
            ButtonWire::DirectCode(0)
        );
        assert_eq!(
            button_binding("GameResultQuitButton").unwrap().wire,
            ButtonWire::Cancel
        );
        assert_eq!(
            button_binding("GameResultContinueButton")
                .unwrap()
                .field_off,
            0x170
        );
        assert_eq!(
            button_binding("GameResultRestartButton").unwrap().field_off,
            0x174
        );
        assert_eq!(
            button_binding("GameResultQuitButton").unwrap().field_off,
            0x178
        );
        assert!(button_binding("NoSuchButton").is_none());
        assert_eq!(GRD_TEXT.name, "GameResultText");
        assert_eq!(GRD_TEXT.name_va, 0x6f99_0dd0);
        assert_eq!(GRD_TEXT.field_off, 0x16c);
    }

    #[test]
    fn variant_table_and_height() {
        assert_eq!(variant(0), Some(Variant::ContinueOnly));
        assert_eq!(variant(1), Some(Variant::RestartOnly));
        assert_eq!(variant(2), Some(Variant::ContinueAndRestart));
        assert_eq!(variant(3), Some(Variant::QuitOnly));
        assert_eq!(variant(4), None);

        let v0 = variant_visibility(Variant::ContinueOnly);
        assert!(v0.continue_button && !v0.restart_button && v0.quit_button);
        let v3 = variant_visibility(Variant::QuitOnly);
        assert!(!v3.continue_button && !v3.restart_button && v3.quit_button);

        assert!((dialog_height(false, false) - 0.112).abs() < 1e-6);
        assert!((dialog_height(true, false) - 0.512).abs() < 1e-6);
        assert!((dialog_height(false, true) - 0.512).abs() < 1e-6);
        assert!((dialog_height(true, true) - 0.912).abs() < 1e-6);
    }

    #[test]
    fn e0196_inner_body_anchors() {
        assert_eq!(inner::DOMAIN_QUERY_BYTES, 105);
        assert_eq!(inner::REANCHOR_FIRST_VA, 0x6f0b_cca0);
        // 重锚壳与高度重排版（参数 1）是同一体的两个调用点，参数不同。
        assert_eq!(inner::REANCHOR_RELAYOUT_ARG, 0);
        assert_ne!(inner::REANCHOR_RELAYOUT_ARG, 1);
        assert_eq!(inner::INPUT_STATE_LOADER_VA, 0x6f0b_9550);
        assert_eq!(inner::INPUT_STATE_GROUP, 4);
        assert_eq!(inner::INPUT_STATE_CALLS_IN_SHOW, 4);
        assert_eq!(inner::METRIC_QUERY_VA, 0x6f09_9980);
        assert_eq!(inner::SHOW_ASSEMBLY_BYTES, 783);
        assert_eq!(inner::SHOW_ASSEMBLY_SITE_FILE, "CGameUI.cpp");
        assert_eq!(inner::SHOW_ASSEMBLY_SITE_LINE, 0x18f6);
        // 五体 VA 互异。
        let vas = [
            inner::DOMAIN_QUERY_VA,
            inner::REANCHOR_VA,
            inner::INPUT_STATE_VA,
            inner::GETTER_FRONT_VA,
            inner::SHOW_ASSEMBLY_VA,
        ];
        for i in 0..vas.len() {
            for j in (i + 1)..vas.len() {
                assert_ne!(vas[i], vas[j], "内层体 {i} 与 {j} VA 重复");
            }
        }
    }

    #[test]
    fn e0196_anchor_bind_stations() {
        assert_eq!(ANCHOR_BINDS.len(), 2);
        let grd = ANCHOR_BINDS[0];
        assert_eq!(grd.body_va, targets::GRD_SLOT55_VA);
        assert_eq!(grd.slot, 4);
        assert_eq!(grd.anchor_off, crate::glue::gameui::domain::FRAME_ANCHOR);
        assert!((grd.ratio - 0.108).abs() < 1e-6);
        let show = ANCHOR_BINDS[1];
        assert_eq!(show.body_va, inner::SHOW_ASSEMBLY_VA);
        assert_eq!(show.slot, 8);
        assert_eq!(show.anchor_off, inner::SHOW_ANCHOR_OFF);
        assert!((show.ratio - 0.1625).abs() < 1e-6);
        // 同原语不同站点：组号/比例不重复。
        assert_ne!(grd.slot, show.slot);
        assert_ne!(grd.ratio, show.ratio);
    }

    #[test]
    fn e0196_result_code_and_query_core() {
        assert_eq!(result_code::FORWARD_BYTES, 160);
        assert_eq!(
            result_code::SOURCE_VA,
            crate::fdf::slot55::loading_targets::OBSERVER_COUNT
        );
        assert_eq!(
            event::CONSUMED_CODES,
            [event::CONTINUE, event::QUIT, event::LEAVE]
        );
        assert_eq!(observer_query::CORE_BYTES, 1482);
        assert_eq!(observer_query::SHELL_VA, 0x6f05_66d0);
        assert_eq!(observer_query::PREFIX_VA, 0x6f04_d1f0);
        assert_ne!(observer_query::CORE_VA, observer_query::SHELL_VA);
    }

    #[test]
    fn e0196_text_sites_are_inline_in_variant_body() {
        assert_eq!(GAMEOVER_TEXT_SITES.len(), 2);
        assert_eq!(GAMEOVER_TEXT_SITES[0].key, GAMEOVER_DISCONNECTED);
        assert_eq!(GAMEOVER_TEXT_SITES[0].push_site, 0x6f3b_30f2);
        assert_eq!(GAMEOVER_TEXT_SITES[1].key, GAMEOVER_NEUTRAL);
        assert_eq!(GAMEOVER_TEXT_SITES[1].push_site, 0x6f3b_30f7);
        // 两站 5B 相邻（各一条 push imm32），同宿主体内。
        assert_eq!(
            GAMEOVER_TEXT_SITES[1].push_site - GAMEOVER_TEXT_SITES[0].push_site,
            5
        );
        assert_eq!(GAMEOVER_TEXT_HOST_VA, targets::VARIANT_BODY_VA);
        assert_eq!(GAMEOVER_TEXT_HOST_BYTES, 294);
        for s in GAMEOVER_TEXT_SITES {
            assert!(s.push_site > GAMEOVER_TEXT_HOST_VA);
            assert!(s.push_site < GAMEOVER_TEXT_HOST_VA + GAMEOVER_TEXT_HOST_BYTES);
        }
        assert_eq!(GAMEOVER_FORMAT_ORDINAL, 578);
    }

    #[test]
    fn polarity_and_identity() {
        assert_eq!(frame_vt::SHOW, 0xd4);
        assert_eq!(frame_vt::HIDE, 0xd0);
        assert_eq!(RTTI_NAME, ".?AVCGameOverMenu@@");
        assert_eq!(GRD_RTTI_NAME, ".?AVCGameResultDialog@@");
        assert_eq!(targets::OBJECT_SIZE, 0x18b);
        assert_eq!(targets::GRD_OBJECT_SIZE, 0x17c);
        assert_eq!(HOST_DOMAIN_OFF, 0x22c);
    }
}
