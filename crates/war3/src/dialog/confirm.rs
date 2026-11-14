//! COptionsConfirmDialog 倒计时确认体 + CDialog 关闭/确认回发机制（E-0167
//! 事实⑤消费；dialog 族追加段）。
//!
//! 证据：E-0167 事实⑤（slot3 evt0=`FUN_6f299130` 倒计时确认体〔`this+0x194--`
//! →`FUN_6f0aa0e0(+0x194)` 文本更新；`==0`→复位+`FUN_6f7c0420` 拆内嵌
//! CEventTimer+`FUN_6f0abfc0` **自动确认**〕/evt≠0=`FUN_6f0ac020` 与
//! QuickReplayConfirmDialog s3 同体；slot21=`FUN_6f2978b0` **0x201→点击音+
//! `FUN_6f0abf80`/0x200(ESC)→点击音+`FUN_6f0abfc0`**；`FUN_6f0abf80/6f0abfc0`
//! =CDialog 通用关闭/确认动作=结果回发机制：`vt+0xe4/0xe8` 虚调+
//! `FUN_6f0566d0(0x40120065/0x40120064)` 观察者查询→全局
//! `{DAT_6fb663a4=类别键, DAT_6fb663ac=this}`→槽4 fire〔CKeyEvent@
//! `PTR_vftable_6fb6639c`〕）+ 事实③④（vt `0x6f979194` 59+9 CDialog 族形/
//! ctor 包装 `FUN_6f2a26c0`〔`COptionsMenu.h:0x31`、`0x198B`〕归 glue
//! COptionsMenu 编译单元/ctor `FUN_6f288d70` 首调 CDialog 基构+内嵌
//! CEventTimer〔`FUN_6f7c0290`〕+`this+0x194` 倒计时域清零）。
//!
//! 互证：E-0192（回发消费方=`FUN_6f0566d0` callers 190 站六带分组——回发
//! 键域=对局内选项 Panel/GRD/GOM 共消费面）；E-0165（CGameSaveSplashDialog
//! OK/Cancel 族共享 `0x40120064/65` 纯被动——同族回发，无本类倒计时）；
//! E-0102（QuickReplayConfirmDialog s3=`FUN_6f0ac020` 同体在档）。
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
    /// CDialog 通用关闭动作（回发 `0x40120065`）。
    pub const DIALOG_CLOSE_VA: u32 = 0x6f0a_bf80;
    /// CDialog 通用确认动作（回发 `0x40120064`；倒计时归零自动确认同体）。
    pub const DIALOG_CONFIRM_VA: u32 = 0x6f0a_bfc0;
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

/// 回发类别键（对话框关闭=向开启方回发；E-0167 事实⑤）。
pub mod echo_key {
    /// 确认（`FUN_6f0abfc0` 回发；GOM/Esc 族同键族消费——E-0192 六带）。
    pub const CONFIRM: u32 = 0x4012_0064;
    /// 取消（`FUN_6f0abf80` 回发）。
    pub const CANCEL: u32 = 0x4012_0065;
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
    /// 归零：复位+拆内嵌 CEventTimer+自动确认（`FUN_6f0abfc0`）。
    AutoConfirmed,
    /// slot21 路由：点击音+关闭/确认动作。
    Slot21Routed { key: u32, action_va: u32 },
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
    /// 自动确认）。未武装/已复位零效果（归零即复位并拆 CEventTimer——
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
            // 复位+FUN_6f7c0420 拆内嵌 CEventTimer+FUN_6f0abfc0 自动确认。
            self.countdown = None;
            self.log.push(ConfirmEvent::AutoConfirmed);
            self.log.push(ConfirmEvent::Echoed {
                key: echo_key::CONFIRM,
            });
        }
    }

    /// slot21 双门（`FUN_6f2978b0`：0x201→点击音+`FUN_6f0abf80` 关闭/
    /// 0x200(ESC)→点击音+`FUN_6f0abfc0` 确认；余键码零效果）。
    pub fn slot21(&mut self, key: u32) {
        match key {
            slot21_key::ESC => {
                self.log.push(ConfirmEvent::Slot21Routed {
                    key,
                    action_va: targets::DIALOG_CONFIRM_VA,
                });
                self.log.push(ConfirmEvent::Echoed {
                    key: echo_key::CONFIRM,
                });
            }
            slot21_key::UNNAMED_0X201 => {
                self.log.push(ConfirmEvent::Slot21Routed {
                    key,
                    action_va: targets::DIALOG_CLOSE_VA,
                });
                self.log.push(ConfirmEvent::Echoed {
                    key: echo_key::CANCEL,
                });
            }
            _ => {
                self.log.push(ConfirmEvent::NoEffect {
                    reason: "slot21 未知键码（0x200/0x201 外零效果）",
                });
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
    fn countdown_tick_to_auto_confirm() {
        // E-0167 事实⑤钉值序：递减+文本更新 → 归零复位+拆计时+自动确认
        //（FUN_6f0abfc0→回发 0x40120064）。
        let mut d = ConfirmDialog::new();
        d.arm(2);
        d.tick();
        assert_eq!(d.countdown, Some(1));
        d.tick();
        assert_eq!(d.countdown, None);
        assert!(matches!(
            d.log[d.log.len() - 2],
            ConfirmEvent::AutoConfirmed
        ));
        assert!(matches!(
            d.log[d.log.len() - 1],
            ConfirmEvent::Echoed {
                key: echo_key::CONFIRM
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
        d.tick(); // →0：复位+拆计时+自动确认
        d.tick(); // 复位后再到节拍：原版不可达（计时器已拆），承载零效果
        assert_eq!(
            d.log
                .iter()
                .filter(|e| matches!(e, ConfirmEvent::AutoConfirmed))
                .count(),
            1
        );
        assert!(matches!(d.log.last(), Some(ConfirmEvent::NoEffect { .. })));
    }

    #[test]
    fn slot21_double_gate() {
        // 0x200(ESC)→点击音+FUN_6f0abfc0（确认）；0x201→点击音+FUN_6f0abf80
        //（关闭）；键语义名沿留不命名。
        let mut d = ConfirmDialog::new();
        d.slot21(0x200);
        assert!(matches!(
            d.log[0],
            ConfirmEvent::Slot21Routed {
                key: 0x200,
                action_va: targets::DIALOG_CONFIRM_VA
            }
        ));
        assert!(matches!(
            d.log[1],
            ConfirmEvent::Echoed {
                key: echo_key::CONFIRM
            }
        ));
        d.slot21(0x201);
        assert!(matches!(
            d.log[2],
            ConfirmEvent::Slot21Routed {
                key: 0x201,
                action_va: targets::DIALOG_CLOSE_VA
            }
        ));
        assert!(matches!(
            d.log[3],
            ConfirmEvent::Echoed {
                key: echo_key::CANCEL
            }
        ));
        d.slot21(0x203);
        assert!(matches!(d.log[4], ConfirmEvent::NoEffect { .. }));
    }

    #[test]
    fn echo_mechanism_constants() {
        // 回发链：FUN_6f0abf80→0x40120065 / FUN_6f0abfc0→0x40120064；
        // 全局对 DAT_6fb663a4/6fb663ac + CKeyEvent@0x6fb6639c。
        assert_eq!(echo_key::CANCEL, 0x4012_0065);
        assert_eq!(echo_key::CONFIRM, 0x4012_0064);
        assert_eq!(targets::DIALOG_CLOSE_VA, 0x6f0a_bf80);
        assert_eq!(targets::DIALOG_CONFIRM_VA, 0x6f0a_bfc0);
        assert_eq!(targets::ECHO_KEY_GLOBAL_VA, 0x6fb6_63a4);
        assert_eq!(targets::ECHO_THIS_GLOBAL_VA, 0x6fb6_63ac);
        assert_eq!(targets::CKEY_EVENT_VT_VA, 0x6fb6_639c);
        // evt≠0 共享体=QuickReplayConfirmDialog s3 同体（E-0102 在档）。
        assert_eq!(targets::SHARED_BODY_VA, 0x6f0a_c020);
    }
}
