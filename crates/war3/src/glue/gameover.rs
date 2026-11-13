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

/// 帧显隐极性（E-0177 三行为证据定案；E-0125/E-0165 表述反了，勘误候选）。
pub mod frame_vt {
    /// 显示 = CFrame 槽53（`vt+0xd4`）。
    pub const SHOW: u32 = 0xd4;
    /// 隐藏 = CFrame 槽52（`vt+0xd0`）。
    pub const HIDE: u32 = 0xd0;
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
