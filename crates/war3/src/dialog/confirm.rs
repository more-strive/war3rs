//! COptionsConfirmDialog 倒计时确认体 + CDialog 确认/取消回发机制（E-0167
//! 事实⑤消费；E-0246 批 h 键名勘正＋观察者回发链模型精化；dialog 族追加段）。
//!
//! 证据：E-0167 事实⑤（slot3 evt0=`FUN_6f299130` 倒计时确认体〔`this+0x194--`
//! →`FUN_6f0aa0e0(+0x194)` 文本更新；`==0`→复位+`FUN_6f7c0420` 拆内嵌
//! CEventTimer+`FUN_6f0abfc0` 自动回发〕/evt≠0=`FUN_6f0ac020` 与
//! QuickReplayConfirmDialog s3 同体；slot21=`FUN_6f2978b0` **0x201→点击音+
//! `FUN_6f0abf80`/0x200(ESC)→点击音+`FUN_6f0abfc0`**；`FUN_6f0abf80/6f0abfc0`
//! =CDialog 通用确认/取消动作=结果回发机制：`vt+0xe4/0xe8` 虚调+
//! `FUN_6f0566d0(0x40120065/0x40120064)` 观察者查询→全局
//! `{DAT_6fb663a4=类别键, DAT_6fb663ac=this}`→槽4 fire〔CKeyEvent@
//! `PTR_vftable_6fb6639c`〕）+ 事实③④（vt `0x6f979194` 59+9 CDialog 族形/
//! ctor 包装 `FUN_6f2a26c0`〔`COptionsMenu.h:0x31`、`0x198B`〕归 glue
//! COptionsMenu 编译单元/ctor `FUN_6f288d70` 首调 CDialog 基构+内嵌
//! CEventTimer〔`FUN_6f7c0290`〕+`this+0x194` 倒计时域清零）。
//!
//! **E-0246 批 h 勘正（MENU-COCFIRE-EV 机器字节定谳；docs/evidence/e0246.md
//! 批 h＋摘要 evidence/summaries/e246h-cocfire.txt 150/150 双跑同哈希
//! bce81d2c…e1a6；本段对 E-0167 伪码层标注翻转）**：`FUN_6f0abf80` fire
//! **`0x40120065`=确认键**（push @0x6f0abf8b=`68 65 00 12 40`，probe S3 钉）/
//! `FUN_6f0abfc0` fire **`0x40120064`=取消键**（批 g S6/批 h 事实②）——
//! E-0167⑤ 原文「关闭=0x65/确认=0x64」标注反向。装配链同刀定谳（批 h
//! 事实①②③）：`FUN_6f0ac110`=**OK 帧装配站**（ECX 换装形：当前屏=handler
//! →钮帧->slot2(0x40090064, 载荷=0x40120065, handler)，push @0x6f0ac119
//! probe S1 钉；FDF `UI\FrameDef\Glue\OptionsMenu.fdf` L733
//! `ConfirmOKButton`=GLUETEXTBUTTON）／`FUN_6f0ac160`=**Cancel 帧装配站**
//! （对称载荷 0x40120064，FDF L749 `ConfirmCancelButton`）／回发通道
//! `FUN_6f0ac090`(0x65 通道注册·COC spawner 载荷 0x17→case 0x17=
//! `FUN_6f2960d0` **提交**)/`FUN_6f0ac0d0`(0x64 通道·载荷 0x18→case 0x18=
//! `FUN_6f296100` **回滚**)。**观察者回发链模型勘正＝钮帧=注册表宿主
//! （fire 源）·当前屏=观察者·类别键经 0x40090064 ControlStandard 键的载荷
//! 通道到达屏 slot3**。推论链：OK 点击/0x201 键→`FUN_6f0abf80`→确认键；
//! Cancel 点击/ESC/倒计时归零→`FUN_6f0abfc0`→取消键（E-0167⑤ 各站调用
//! 目标不变、只有语义名翻转——倒计时归零=自动取消/回滚，E-0167 原文
//! 「自动确认」为伪码层误标）。
//!
//! 互证：E-0192（回发消费方=`FUN_6f0566d0` callers 190 站六带分组——回发
//! 键域=对局内选项 Panel/GRD/GOM 共消费面；键↔确认/取消语义按消费对话框
//! 各自成立，跨域不同名）；E-0165（CGameSaveSplashDialog
//! OK/Cancel 族共享 `0x40120064/65` 纯被动——同族回发，无本类倒计时）；
//! E-0102（QuickReplayConfirmDialog s3=`FUN_6f0ac020` 同体在档）；E-0170
//! （事实③：CBattleNetPatchDialog slot3 双门体=共享体同身位+确认→观察者
//! 查询→全局对→槽4 fire⇒宿主 case 0x21 链闭环——[`patch_dialog`] 锚族与
//! [`ConfirmDialog::slot3`] evt≠0 支消费；E-0170③ 原文 0x64=确认/0x65=取消
//! 标注同批 h 翻转，键→动作映射不变）。
//!
//! 证据契约：
//! - 输入：倒计时初值（ctor 清零后由开启方写——**写入方未证**，模型以显式
//!   `arm(counts)` 输入承载）；slot21 键码（0x200=ESC 已证、**0x201 语义名
//!   未证**〔E-0167 未决⑤ RETURN 候选〕——按码值承载不命名）；evt0 定时器
//!   节拍（驱动=CEventTimer 布防回投，E-0162 机制带）；
//! - 预期：`tick`/`slot21` 只产出结构结论（文本更新/复位/拆计时/回发键），
//!   不渲染、不发声（点击音按调用形状登记）。
//!
//! **沿留**：0x201/0x203/0x309 键码语义名（E-0167 未决⑤）；倒计时初值
//! 写入方；`FUN_6f0566d0` 查询域全貌（E-0167 未决④ 已由 E-0192 六带收口，
//! 逐站语义不复制）。

/// 活档锚常量（E-0167 事实③④⑤）。
pub mod targets {
    /// 对象 vtable（59 槽 CDialog 族形）。
    pub const VT_VA: u32 = 0x6f97_9194;
    /// `+0xb4` 次表（9 槽）。
    pub const SECONDARY_VT_VA: u32 = 0x6f97_9284;
    /// 构造包装（`Ordinal_401(0x198,"…glue\COptionsMenu.h",0x31)`——归
    /// glue COptionsMenu 编译单元）。
    pub const CTOR_WRAPPER_VA: u32 = 0x6f2a_26c0;
    /// 构造体（CDialog 基构 `FUN_6f0abdc0`+双 vtable+内嵌 CEventTimer
    /// +`this+0x194` 清零）。
    pub const CTOR_VA: u32 = 0x6f28_8d70;
    /// 对象字节数。
    pub const OBJECT_SIZE: u32 = 0x198;
    /// 槽3 本类分发器（两支：evt0/evt≠0）。
    pub const SLOT3_VA: u32 = 0x6f29_6830;
    /// evt0 倒计时确认体。
    pub const COUNTDOWN_BODY_VA: u32 = 0x6f29_9130;
    /// evt≠0 共享体（=QuickReplayConfirmDialog s3 同体，E-0102 在档）。
    pub const SHARED_BODY_VA: u32 = 0x6f0a_c020;
    /// 槽21 双门体（0x200/0x201）。
    pub const SLOT21_VA: u32 = 0x6f29_78b0;
    /// 倒计时域偏移（ctor 清零；tick 递减）。
    pub const COUNTDOWN_FIELD_OFF: u32 = 0x194;
    /// 倒计时文本更新体（数值→文本帧）。
    pub const COUNTDOWN_TEXT_UPDATE_VA: u32 = 0x6f0a_a0e0;
    /// 内嵌 CEventTimer 构造体（E-0162 定名）。
    pub const TIMER_EMBED_VA: u32 = 0x6f7c_0290;
    /// 内嵌 CEventTimer 拆除体。
    pub const TIMER_TEARDOWN_VA: u32 = 0x6f7c_0420;
    /// CDialog 通用确认动作（回发 `0x40120065` 确认键；E-0246 批 h 机器
    /// 字节勘正——E-0167 原标「关闭动作」系伪码层误标）。
    pub const DIALOG_CONFIRM_VA: u32 = 0x6f0a_bf80;
    /// CDialog 通用取消动作（回发 `0x40120064` 取消键；ESC/倒计时归零
    /// 自动取消同体——批 h 勘正）。
    pub const DIALOG_CANCEL_VA: u32 = 0x6f0a_bfc0;
    /// 观察者查询核（`FUN_6f0566d0` 内层实现=E-0196 事实③ 同体；
    /// 回发消费方六带归 E-0192）。
    pub const OBSERVER_QUERY_VA: u32 = 0x6f05_6710;
    /// 回发类别键全局（键）。
    pub const ECHO_KEY_GLOBAL_VA: u32 = 0x6fb6_63a4;
    /// 回发类别键全局（发起对象 this）。
    pub const ECHO_THIS_GLOBAL_VA: u32 = 0x6fb6_63ac;
    /// CKeyEvent vtable（槽4 fire 载荷）。
    pub const CKEY_EVENT_VT_VA: u32 = 0x6fb6_639c;
    /// 回发链虚调对（`vt+0xe4`/`vt+0xe8`）。
    pub const ECHO_VT_SLOT_A: u32 = 0xe4;
    pub const ECHO_VT_SLOT_B: u32 = 0xe8;
    /// 点击音（E-0121 事实③/E-0129 域；调用形状登记）。
    pub const CLICK_SOUND_VA: u32 = 0x6f33_b500;
}

/// 回发类别键（E-0246 批 h 机器字节勘正：`FUN_6f0abf80` fire
/// `0x40120065`=确认键／`FUN_6f0abfc0` fire `0x40120064`=取消键——E-0167
/// 伪码层标注反向，键↔确认/取消语义按消费对话框各自成立、键族成员跨域
/// 同源不变〔E-0192 六带〕）。
pub mod echo_key {
    /// 确认（`FUN_6f0abf80` 回发；COC 通道载荷 0x17→case 0x17=`FUN_6f2960d0`
    /// 提交；OK 帧装配站 `FUN_6f0ac110` 同键通道）。
    pub const CONFIRM: u32 = 0x4012_0065;
    /// 取消（`FUN_6f0abfc0` 回发；COC 通道载荷 0x18→case 0x18=`FUN_6f296100`
    /// 回滚；Cancel 帧装配站 `FUN_6f0ac160`/ESC 同键通道）。
    pub const CANCEL: u32 = 0x4012_0064;
}

/// 观察者回发链装配锚（E-0246 批 h 事实①②——「钮帧作为观察者」模型勘正：
/// 钮帧=注册表宿主（fire 源）·当前屏=观察者·类别键经 0x40090064
/// ControlStandard 键的载荷通道到达屏 slot3）。
pub mod echo_channel {
    /// 确认键通道注册包装（帧->slot2(0x40120065,载荷,handler)；probe S1 钉
    /// push @0x6f0ac0a6=`68 65 00 12 40`；注销门=`FUN_6f056e00`）。
    pub const ECHO_REGISTER_CONFIRM_VA: u32 = 0x6f0a_c090;
    /// 取消键通道注册包装（对称键 0x40120064；probe S1 钉 push
    /// @0x6f0ac0e6；注销门同体）。
    pub const ECHO_REGISTER_CANCEL_VA: u32 = 0x6f0a_c0d0;
    /// OK 帧装配站（ECX 换装形：push 1→push 入口 ECX（当前屏=handler）→
    /// `mov ecx,[ebp+8]`（ECX:=钮帧）→`FUN_6f0bf020`→钮帧->slot2(
    /// 0x40090064, 载荷=0x40120065, handler)；probe S1 钉 push
    /// @0x6f0ac119；FDF `ConfirmOKButton`）。
    pub const OK_FRAME_WIRE_VA: u32 = 0x6f0a_c110;
    /// Cancel 帧装配站（对称载荷 0x40120064；probe S1 钉 push @0x6f0ac169；
    /// FDF `ConfirmCancelButton`）。
    pub const CANCEL_FRAME_WIRE_VA: u32 = 0x6f0a_c160;
    /// ControlStandard 类别键（钮帧 slot2 注册键=载荷通道载体）。
    pub const CONTROL_STANDARD_KEY: u32 = 0x4009_0064;
    /// COC 提交 case 号（0x65 通道载荷；`OptionsMenu` slot3 case 0x17=
    /// `FUN_6f2960d0`，E-0315 既档 join）。
    pub const COC_COMMIT_CASE: u32 = 0x17;
    /// COC 回滚 case 号（0x64 通道载荷；case 0x18=`FUN_6f296100`）。
    pub const COC_ROLLBACK_CASE: u32 = 0x18;
}

/// CBattleNetPatchDialog 类面锚（E-0170 事实③ + E-0162 事实⑤ 收窄定案：
/// 本类=CDialog 确认框族的可证成员——slot3 覆写为共享双门体，开/确认链
/// 宿主=MainMenu）。
///
/// - **开窗链**（E-0162⑤）：MainMenu BN 状态机 case 0x1b（`event+0x18==0x10`）
///   → `FUN_6f2f1190`：按名建帧（`0x6f97c3b8` 串，MainMenu.fdf DIALOG@L425
///   语料）→ 存 `CMainMenu+0x5f8` → **`FUN_6f0ac090(0x21,this,1)` 注册确认
///   事件**（=0x65 确认键通道注册〔E-0246 批 h 机器字节勘正〕，载荷 0x21
///   →宿主 case 0x21=确认消费方）→ vt+0xd4 显示 → `+0x5d8=1`
///   （=槽21 分流的 realm 态读数源，E-0121③）；
/// - **确认链**（E-0162⑤/E-0170③）：本类 slot3 键 `0x40120064`→`FUN_6f0abfc0`
///   取消动作/`0x40120065`→`FUN_6f0abf80` 确认动作（批 h 勘正——键→动作
///   映射不变、语义名翻转）→ 观察者查询→全局对→槽4 fire ⇒ 宿主
///   case 0x21 → `FUN_6f2ce350` 读 `*(对话框+0x16c)` mode 三分支
///   （mode1=BN 更新握手/mode2=版本化 exe 重启主路 E-0154/mode3=+0x170
///   错误码 {0x33,0x35} 弹窗）+尾拆除（隐藏对+`FUN_6f2b46c0`+`+0x5d8=0`）。
///   **mode 写方静态零直写=运行期赋值定案**（E-0179 事实②）——分支选择
///   不实现不猜；kbdnav 槽21 RealmRelaunch 路（`+0x5d8` 态→同体
///   `FUN_6f2ce350`）维持 RoutedNotExecuted 档。
pub mod patch_dialog {
    /// 主 vtable（59 槽；E-0170③）。
    pub const VT_VA: u32 = 0x6f98_3948;
    /// `+0xb4` 次表（9 槽）。
    pub const SECONDARY_VT_VA: u32 = 0x6f98_3a38;
    /// 开窗链体（建帧+注册 case 0x21+显示+`+0x5d8=1`；E-0162⑤）。
    pub const OPEN_CHAIN_VA: u32 = 0x6f2f_1190;
    /// 宿主确认事件注册体（`(0x21, this, 1)`；E-0162⑤/E-0170③；=0x65 确认
    /// 键通道注册包装——单源
    /// [`super::echo_channel::ECHO_REGISTER_CONFIRM_VA`]）。
    pub const HOST_ECHO_REGISTER_VA: u32 = super::echo_channel::ECHO_REGISTER_CONFIRM_VA;
    /// 宿主确认链体（case 0x21 handler；mode 三分支+尾拆除）。
    pub const CONFIRM_CHAIN_VA: u32 = 0x6f2c_e350;
    /// 宿主确认 case 号（MainMenu case 0x21）。
    pub const HOST_CONFIRM_CASE: u32 = 0x21;
    /// 对话框帧宿主字段（`CMainMenu+0x5f8`；E-0162⑤）。
    pub const HOST_FRAME_FIELD: u32 = 0x5f8;
    /// realm 态字段（`CMainMenu+0x5d8`；开窗置 1/拆除清 0——槽21 分流读数源）。
    pub const HOST_REALM_STATE_FIELD: u32 = 0x5d8;
    /// 对话框 mode 字段（`+0x16c`；运行期赋值 E-0179——不猜值域分支）。
    pub const MODE_FIELD: u32 = 0x16c;
}

/// slot21 键码（事件 `+0x10` 域；E-0167 事实⑤/未决⑤）。
pub mod slot21_key {
    /// ESC（已证；`ESC_KEY_CODE` 同值——[`crate::glue::evtrt`] 单一源注记）。
    pub const ESC: u32 = 0x200;
    /// 未命名键码（**语义未证**：RETURN 候选，E-0167 未决⑤——按码承载）。
    pub const UNNAMED_0X201: u32 = 0x201;
}

/// 倒计时确认对话框运行期事件（断言面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfirmEvent {
    /// 倒计时递减+文本更新（`this+0x194--`→`FUN_6f0aa0e0`）。
    TickTextUpdated { remaining: u32 },
    /// 归零：复位+拆内嵌 CEventTimer+自动取消/回滚（`FUN_6f0abfc0` 回发
    /// 取消键——E-0246 批 h 勘正；E-0167 原文「自动确认」为伪码层误标）。
    AutoCancelled,
    /// slot21 路由：点击音+确认/取消动作。
    Slot21Routed { key: u32, action_va: u32 },
    /// slot3 共享双门路由（evt≠0→`FUN_6f0ac020`；E-0170③）。
    Slot3Routed { key: u32, action_va: u32 },
    /// 回发（键→全局对→槽4 fire CKeyEvent）。
    Echoed { key: u32 },
    /// evt≠0 共享体路由（形状级；QuickReplayConfirm 同体）。
    SharedBodyRouted,
    /// 未武装/未知键码零效果。
    NoEffect { reason: &'static str },
}

/// COptionsConfirmDialog 倒计时运行期最小模型。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ConfirmDialog {
    /// 倒计时域 `this+0x194`（None=未武装——ctor 清零态；写入方未证，
    /// `arm` 显式输入）。
    pub countdown: Option<u32>,
    /// 审计日志。
    pub log: Vec<ConfirmEvent>,
}

impl ConfirmDialog {
    pub fn new() -> Self {
        Self::default()
    }

    /// 武装倒计时（开启方写 `+0x194`；写入方未证，显式输入承载）。
    pub fn arm(&mut self, counts: u32) {
        self.countdown = Some(counts);
    }

    /// evt0 节拍（`FUN_6f299130` 序：递减→文本更新→归零复位+拆计时+
    /// 自动取消/回滚〔E-0246 批 h 勘正——`FUN_6f0abfc0`=取消动作〕）。
    /// 未武装/已复位零效果（归零即复位并拆 CEventTimer——
    /// `FUN_6f7c0420`，后续节拍原版不可达）。
    pub fn tick(&mut self) {
        let Some(value) = self.countdown else {
            self.log.push(ConfirmEvent::NoEffect {
                reason: "倒计时未武装/已复位（归零即拆 CEventTimer）",
            });
            return;
        };
        let remaining = value - 1;
        self.countdown = Some(remaining);
        self.log.push(ConfirmEvent::TickTextUpdated { remaining });
        if remaining == 0 {
            // 复位+FUN_6f7c0420 拆内嵌 CEventTimer+FUN_6f0abfc0 自动取消
            //（批 h 勘正：abfc0 fire 0x40120064=取消键）。
            self.countdown = None;
            self.log.push(ConfirmEvent::AutoCancelled);
            self.log.push(ConfirmEvent::Echoed {
                key: echo_key::CANCEL,
            });
        }
    }

    /// slot21 双门（`FUN_6f2978b0`：0x201→点击音+`FUN_6f0abf80` 确认动作
    /// /0x200(ESC)→点击音+`FUN_6f0abfc0` 取消动作〔E-0246 批 h 勘正〕；
    /// 余键码零效果）。
    pub fn slot21(&mut self, key: u32) {
        match key {
            slot21_key::ESC => {
                self.log.push(ConfirmEvent::Slot21Routed {
                    key,
                    action_va: targets::DIALOG_CANCEL_VA,
                });
                self.log.push(ConfirmEvent::Echoed {
                    key: echo_key::CANCEL,
                });
            }
            slot21_key::UNNAMED_0X201 => {
                self.log.push(ConfirmEvent::Slot21Routed {
                    key,
                    action_va: targets::DIALOG_CONFIRM_VA,
                });
                self.log.push(ConfirmEvent::Echoed {
                    key: echo_key::CONFIRM,
                });
            }
            _ => {
                self.log.push(ConfirmEvent::NoEffect {
                    reason: "slot21 未知键码（0x200/0x201 外零效果）",
                });
            }
        }
    }

    /// slot3 分发（E-0167 事实⑤两支 + E-0170 事实③共享双门体）：
    /// - **evt0** → evt0 倒计时确认体 `FUN_6f299130`（= [`ConfirmDialog::tick`]
    ///   序：递减+文本更新→归零复位+拆内嵌 CEventTimer+`FUN_6f0abfc0` 自动
    ///   取消〔批 h 勘正〕——内嵌计时器布防回投驱动）；
    /// - **evt≠0** → `FUN_6f0ac020` 共享体（=QuickReplayConfirmDialog s3 同体，
    ///   E-0167⑤/E-0102 在档）双门：键 `0x40120064`（Cancel 按钮接线
    ///   `FUN_6f0ac160`——批 h：ac160=Cancel 帧装配站）→`FUN_6f0abfc0` 取消
    ///   动作；`0x40120065`（OK 按钮接线 `FUN_6f0ac110`——ac110=OK 帧装配站）
    ///   →`FUN_6f0abf80` 确认动作；余键零效果（E-0070/E-0170③ 两分支定案）。
    ///
    /// 确认/取消动作经 [`ConfirmEvent::Echoed`] 承载回发面（全局对+槽4 fire
    /// ——宿主消费方 per E-0170③ = 注册 case（MainMenu patch 链=case 0x21），
    /// 见 [`patch_dialog`]）。
    pub fn slot3(&mut self, evt: u32) {
        if evt == 0 {
            self.tick();
            return;
        }
        match evt {
            echo_key::CONFIRM => {
                self.log.push(ConfirmEvent::SharedBodyRouted);
                self.log.push(ConfirmEvent::Slot3Routed {
                    key: evt,
                    action_va: targets::DIALOG_CONFIRM_VA,
                });
                self.log.push(ConfirmEvent::Echoed { key: evt });
            }
            echo_key::CANCEL => {
                self.log.push(ConfirmEvent::SharedBodyRouted);
                self.log.push(ConfirmEvent::Slot3Routed {
                    key: evt,
                    action_va: targets::DIALOG_CANCEL_VA,
                });
                self.log.push(ConfirmEvent::Echoed { key: evt });
            }
            other => {
                self.log.push(ConfirmEvent::SharedBodyRouted);
                self.log.push(ConfirmEvent::NoEffect {
                    reason: "共享双门体：0x40120064/65 外零效果",
                });
                let _ = other;
            }
        }
    }

    /// evt≠0 路由（`FUN_6f0ac020` 共享体——形状级登记不展开）。
    pub fn other_event(&mut self) {
        self.log.push(ConfirmEvent::SharedBodyRouted);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn countdown_tick_to_auto_cancel() {
        // E-0167 事实⑤钉值序（E-0246 批 h 勘正）：递减+文本更新 → 归零
        // 复位+拆计时+自动取消/回滚（FUN_6f0abfc0→回发 0x40120064 取消键
        // ——E-0167 原文「自动确认」为伪码层误标）。
        let mut d = ConfirmDialog::new();
        d.arm(2);
        d.tick();
        assert_eq!(d.countdown, Some(1));
        d.tick();
        assert_eq!(d.countdown, None);
        assert!(matches!(
            d.log[d.log.len() - 2],
            ConfirmEvent::AutoCancelled
        ));
        assert!(matches!(
            d.log[d.log.len() - 1],
            ConfirmEvent::Echoed {
                key: echo_key::CANCEL
            }
        ));
        // 文本更新逐拍在案（FUN_6f0aa0e0 调用形状）。
        assert_eq!(
            d.log
                .iter()
                .filter(|e| matches!(e, ConfirmEvent::TickTextUpdated { .. }))
                .count(),
            2
        );
    }

    #[test]
    fn unarmed_and_post_reset_tick_forms() {
        let mut d = ConfirmDialog::new();
        d.tick(); // 未武装：零效果
        assert!(matches!(d.log[0], ConfirmEvent::NoEffect { .. }));
        d.arm(1);
        d.tick(); // →0：复位+拆计时+自动取消（批 h 勘正）
        d.tick(); // 复位后再到节拍：原版不可达（计时器已拆），承载零效果
        assert_eq!(
            d.log
                .iter()
                .filter(|e| matches!(e, ConfirmEvent::AutoCancelled))
                .count(),
            1
        );
        assert!(matches!(d.log.last(), Some(ConfirmEvent::NoEffect { .. })));
    }

    #[test]
    fn slot21_double_gate() {
        // 0x200(ESC)→点击音+FUN_6f0abfc0（取消）；0x201→点击音+FUN_6f0abf80
        //（确认）〔E-0246 批 h 勘正〕；0x201 键语义名沿留不命名。
        let mut d = ConfirmDialog::new();
        d.slot21(0x200);
        assert!(matches!(
            d.log[0],
            ConfirmEvent::Slot21Routed {
                key: 0x200,
                action_va: targets::DIALOG_CANCEL_VA
            }
        ));
        assert!(matches!(
            d.log[1],
            ConfirmEvent::Echoed {
                key: echo_key::CANCEL
            }
        ));
        d.slot21(0x201);
        assert!(matches!(
            d.log[2],
            ConfirmEvent::Slot21Routed {
                key: 0x201,
                action_va: targets::DIALOG_CONFIRM_VA
            }
        ));
        assert!(matches!(
            d.log[3],
            ConfirmEvent::Echoed {
                key: echo_key::CONFIRM
            }
        ));
        d.slot21(0x203);
        assert!(matches!(d.log[4], ConfirmEvent::NoEffect { .. }));
    }

    #[test]
    fn slot3_zero_routes_countdown_body() {
        // E-0167⑤ 两支之首：evt0 → FUN_6f299130 倒计时确认体（=tick 序）。
        let mut d = ConfirmDialog::new();
        d.arm(2);
        d.slot3(0);
        d.slot3(0);
        assert_eq!(d.countdown, None, "evt0 两拍到归零复位");
        assert_eq!(
            d.log
                .iter()
                .filter(|e| matches!(e, ConfirmEvent::TickTextUpdated { .. }))
                .count(),
            2
        );
        assert!(matches!(
            d.log[d.log.len() - 1],
            ConfirmEvent::Echoed {
                key: echo_key::CANCEL
            }
        ));
    }

    #[test]
    fn slot3_shared_body_dual_gate() {
        // E-0170③ 共享双门体（FUN_6f0ac020）〔E-0246 批 h 勘正〕：
        // 0x40120064（Cancel 按钮接线 FUN_6f0ac160）→FUN_6f0abfc0 取消；
        // 0x40120065（OK 按钮接线 FUN_6f0ac110）→FUN_6f0abf80 确认；
        // 余键零效果。
        let mut d = ConfirmDialog::new();
        d.slot3(echo_key::CONFIRM);
        assert!(matches!(d.log[0], ConfirmEvent::SharedBodyRouted));
        assert!(matches!(
            d.log[1],
            ConfirmEvent::Slot3Routed {
                key: 0x4012_0065,
                action_va: targets::DIALOG_CONFIRM_VA
            }
        ));
        assert!(matches!(
            d.log[2],
            ConfirmEvent::Echoed {
                key: echo_key::CONFIRM
            }
        ));
        d.slot3(echo_key::CANCEL);
        assert!(matches!(
            d.log[d.log.len() - 2],
            ConfirmEvent::Slot3Routed {
                key: 0x4012_0064,
                action_va: targets::DIALOG_CANCEL_VA
            }
        ));
        assert!(matches!(
            d.log[d.log.len() - 1],
            ConfirmEvent::Echoed {
                key: echo_key::CANCEL
            }
        ));
        d.slot3(0x1234);
        assert!(matches!(d.log.last(), Some(ConfirmEvent::NoEffect { .. })));
    }

    #[test]
    fn patch_dialog_class_face_anchors() {
        // E-0170③/E-0162⑤：CBattleNetPatchDialog 双 vtable + 开/确认链锚 +
        // mode 运行期赋值（E-0179 定案——分支不实现）。
        assert_eq!(patch_dialog::VT_VA, 0x6f98_3948);
        assert_eq!(patch_dialog::SECONDARY_VT_VA, 0x6f98_3a38);
        assert_eq!(patch_dialog::OPEN_CHAIN_VA, 0x6f2f_1190);
        assert_eq!(patch_dialog::HOST_ECHO_REGISTER_VA, 0x6f0a_c090);
        assert_eq!(patch_dialog::CONFIRM_CHAIN_VA, 0x6f2c_e350);
        assert_eq!(patch_dialog::HOST_CONFIRM_CASE, 0x21);
        // 宿主 case 0x21 handler 与 cases 表同源（E-0114 case0x21 relaunch 行）。
        assert_eq!(
            crate::glue::cases::main_menu_case(patch_dialog::HOST_CONFIRM_CASE)
                .unwrap()
                .handler_va,
            patch_dialog::CONFIRM_CHAIN_VA
        );
    }

    #[test]
    fn echo_mechanism_constants() {
        // 回发链机器字节（E-0246 批 h 勘正）：FUN_6f0abf80 fire
        // 0x40120065=确认键（push @0x6f0abf8b=68 65 00 12 40，probe S3 钉）/
        // FUN_6f0abfc0 fire 0x40120064=取消键（批 g S6/批 h 事实②）；
        // 全局对 DAT_6fb663a4/6fb663ac + CKeyEvent@0x6fb6639c。
        assert_eq!(echo_key::CONFIRM, 0x4012_0065);
        assert_eq!(echo_key::CANCEL, 0x4012_0064);
        assert_eq!(targets::DIALOG_CONFIRM_VA, 0x6f0a_bf80);
        assert_eq!(targets::DIALOG_CANCEL_VA, 0x6f0a_bfc0);
        assert_eq!(targets::ECHO_KEY_GLOBAL_VA, 0x6fb6_63a4);
        assert_eq!(targets::ECHO_THIS_GLOBAL_VA, 0x6fb6_63ac);
        assert_eq!(targets::CKEY_EVENT_VT_VA, 0x6fb6_639c);
        // evt≠0 共享体=QuickReplayConfirmDialog s3 同体（E-0102 在档）。
        assert_eq!(targets::SHARED_BODY_VA, 0x6f0a_c020);
    }

    #[test]
    fn batch_h_observer_chain_anchors() {
        // E-0246 批 h 事实①②观察者回发链装配锚（probe S1 钉值）：
        // ac090=0x65 确认键通道注册（push @0x6f0ac0a6）／ac0d0=0x64 取消键
        // 通道注册（push @0x6f0ac0e6）／ac110=OK 帧装配站·载荷 0x40120065
        // （push @0x6f0ac119，ECX 换装形）／ac160=Cancel 帧装配站·载荷
        // 0x40120064（push @0x6f0ac169）；ControlStandard 键 0x40090064=
        // 载荷通道载体（bf020 push @0x6f0bf036 钉）；COC 消费 case
        // 0x17=提交（FUN_6f2960d0）/0x18=回滚（FUN_6f296100）。
        assert_eq!(echo_channel::ECHO_REGISTER_CONFIRM_VA, 0x6f0a_c090);
        assert_eq!(echo_channel::ECHO_REGISTER_CANCEL_VA, 0x6f0a_c0d0);
        assert_eq!(echo_channel::OK_FRAME_WIRE_VA, 0x6f0a_c110);
        assert_eq!(echo_channel::CANCEL_FRAME_WIRE_VA, 0x6f0a_c160);
        assert_eq!(echo_channel::CONTROL_STANDARD_KEY, 0x4009_0064);
        assert_eq!(echo_channel::COC_COMMIT_CASE, 0x17);
        assert_eq!(echo_channel::COC_ROLLBACK_CASE, 0x18);
        // patch_dialog 宿主注册=确认键通道同体（单源 join 不复制 VA）。
        assert_eq!(
            patch_dialog::HOST_ECHO_REGISTER_VA,
            echo_channel::ECHO_REGISTER_CONFIRM_VA
        );
        // 动作↔回发键语义配对（键名勘正后的闭环形状）：
        // abf80=确认动作→确认键；abfc0=取消动作→取消键。
        assert_eq!(targets::DIALOG_CONFIRM_VA, 0x6f0a_bf80);
        assert_eq!(echo_key::CONFIRM, 0x4012_0065);
        assert_eq!(targets::DIALOG_CANCEL_VA, 0x6f0a_bfc0);
        assert_eq!(echo_key::CANCEL, 0x4012_0064);
    }
}
