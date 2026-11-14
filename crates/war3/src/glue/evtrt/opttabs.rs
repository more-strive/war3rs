//! Options 三 tab 三段切换序运行期（E-0167 事实①②消费；2026-11-14 P0
//! 页面行为矩阵补齐班）。
use super::*;

// ─────────────────────────
// Options tab 切换序追加段（纯消费零新取证）
// ─────────────────────────
//
// 证据链：E-0167 事实①（三 wrapper `FUN_6f296cf0/6f299420/6f298870` 皆纯
// thunk `FUN_6f29cb60(0/1/2); return 1`——E-0114 增补口径：tab 核心体已由
// E-0120 e116b 收口非「未投」；分发体 case0/1/2 前缀 `vt+0x10c(1)@this+0x29c`
// =**OKButton 显示**〔槽67 可见/焦点位传播极性 param≠0→set，E-0169⑤〕）
// + 事实②（tab 核心三段切换序全解：`+0x1e4=新面板根帧/+0x1e8=旧` → 旧面板
// 淡出 `FUN_6f3225f0(旧,vol,this,0xf)` → case 0xf `vt+0xd0@+0x1e8`〔52 槽=
// 隐藏旧面板〕+`FUN_6f28c790(0)`〔入场 thunk id3+布防 CEventTimer tag0x12〕
// → case 0x12 `FUN_6f28c790(1)`〔id2+tag0x11〕→ case 0x11
// `FUN_6f7c0e00(1)`+`FUN_6f09ca50(0,0)`+`vt+0xd4@+0x1e4`〔53 槽=显示新面板〕
// +`FUN_6f3222b0(新,vol,this,0x10)`；case3 支=`+0x1e4` 置 0 卸载态；装载序
// =三面板根帧创建后各 `vt+0xd0` **初始全隐藏**）+ 面板字段定名（+0x1fc=
// GameplayPanel/+0x234=VideoPanel/+0x26c=SoundPanel，名字 100% 在
// OptionsMenu.fdf 帧树）。
//
// **未证处不实现**：`vol` 实参=媒体浮点查询 `FUN_6f02a2f0(0)` 读数
//（E-0121 事实⑥勘误后口径——运行期值宿主读，模型以 tag 调用形状承载）；
// CEventTimer 布防/到期回投机制本体归 E-0162 带不重实现（本段 timer(tag)
// 为到期回投后的消费面）；OK/Cancel 拆卸路径对 case3 卸载态的直写=候选
//（E-0167「OK/Cancel 拆卸路径直写候选」原口径沿留）。

/// 活档锚常量（E-0167 事实①②/E-0121 事实⑤）。
pub mod targets {
    /// tab 核心体（三 wrapper 共同被调；E-0120 e116b 收口）。
    pub const TAB_CORE_VA: u32 = 0x6f29_cb60;
    /// 三 wrapper 纯 thunk 体（Gameplay/Video/Sound，实参 0/1/2）。
    pub const TAB_WRAPPERS: [u32; 3] = [0x6f29_6cf0, 0x6f29_9420, 0x6f29_8870];
    /// OKButton 字段（`+0x29c`；case0/1/2 前缀 slot67(1) 显示）。
    pub const OK_BUTTON_FIELD: u32 = 0x29c;
    /// 新面板根帧字段（`+0x1e4`；case3 支置 0=卸载态）。
    pub const NEW_PANEL_FIELD: u32 = 0x1e4;
    /// 旧面板根帧字段（`+0x1e8`）。
    pub const OLD_PANEL_FIELD: u32 = 0x1e8;
    /// 旧面板淡出体（`FUN_6f3225f0(旧, vol, this, 0xf)`；tag=淡出段）。
    pub const FADE_BODY_VA: u32 = 0x6f32_25f0;
    /// 新面板入场音频描述符装载（`FUN_6f3222b0(新, vol, this, 0x10)`）。
    pub const ENTER_DESC_VA: u32 = 0x6f32_22b0;
    /// 媒体浮点查询（vol 实参源；E-0121 事实⑥勘误口径）。
    pub const VOL_QUERY_VA: u32 = 0x6f02_a2f0;
    /// 入场 thunk（`FUN_6f28c790(0)`=id3+布防 tag0x12；`(1)`=id2+tag0x11）。
    pub const ENTRY_THUNK_VA: u32 = 0x6f28_c790;
    /// 控制集链掩码（`FUN_6f7c0e00(1)`：bit0→vt+0x10c 槽67——E-0121 事实⑤）。
    pub const MASK_CONTROL_VA: u32 = 0x6f7c_0e00;
    /// 子帧链递归清标志（`FUN_6f09ca50(0,0)`）。
    pub const RECURSE_CLEAR_VA: u32 = 0x6f09_ca50;
    /// CEventTimer 相位 tag：淡出段。
    pub const PHASE_FADE: u32 = 0x0f;
    /// CEventTimer 相位 tag：隐藏旧面板完成（布防下一 tag）。
    pub const PHASE_HIDE_DONE: u32 = 0x12;
    /// CEventTimer 相位 tag：显示新面板段。
    pub const PHASE_SHOW: u32 = 0x11;
}

/// 三子页面板字段定名（E-0167 事实②⑦：+0x1fc/+0x234/+0x26c；名字 100% 在
/// OptionsMenu.fdf 帧树——FDF 帧名单一源 [`crate::fdf`]，本表承载字段偏移）。
pub const PANEL_FIELDS: [(u32, u8, &str); 3] = [
    (0x1fc, 0, "GameplayPanel"),
    (0x234, 1, "VideoPanel"),
    (0x26c, 2, "SoundPanel"),
];

/// Options tab 切换序事件（断言面；全序逐边承载）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptionsTabEvent {
    /// case0/1/2 前缀：OKButton 显示（slot67(1)@+0x29c——E-0169⑤ 极性）。
    OkButtonShown,
    /// tab 核心：新面板武装（`+0x1e4=新/+0x1e8=旧`）。
    NewPanelArmed {
        tab: u8,
        old: Option<u8>,
    },
    /// 旧面板淡出（`FUN_6f3225f0(旧, vol, this, 0xf)`）。
    OldPanelFadeOut {
        old: Option<u8>,
    },
    /// 相位 0xf：旧面板隐藏（vt+0xd0@+0x1e8）+入场 thunk（id3）布防 tag0x12。
    OldPanelHidden,
    EntryThunkArmed {
        id: u32,
        next_tag: u32,
    },
    /// 相位 0x11：控制集掩码+递归清+新面板显示（vt+0xd4@+0x1e4）+入场音频
    ///（tag 0x10）。
    NewPanelShown {
        tab: u8,
    },
    ControlSetMask {
        mask: u32,
    },
    RecurseCleared,
    EnterAudio {
        tag: u32,
    },
    /// case3 支：`+0x1e4` 置 0（卸载态）。
    Unloaded,
    /// 相位乱序/未知 tag 零效果。
    NoEffect {
        tag: u32,
    },
}

/// Options 三 tab 三段切换序模型（宿主字段面承载）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct OptionsTabs {
    /// 当前面板 tab（`+0x1e4` 域：None=卸载态/装载序初始全隐藏态）。
    pub current: Option<u8>,
    /// 切换进行中的目标 tab（三段序完成前与 `current` 不同）。
    pub pending: Option<u8>,
    /// 审计日志。
    pub log: Vec<OptionsTabEvent>,
}

impl OptionsTabs {
    pub fn new() -> Self {
        Self::default()
    }

    /// case0/1/2（wrapper 纯 thunk → tab 核心；分发体前缀 OKButton 显示）。
    ///
    /// 同 tab 重选：核心体对「新=旧」的分支未逐句（E-0167 事实②仅载三段
    /// 序主干）——按已证序全走如实承载，不猜短路。
    pub fn select(&mut self, tab: u8) {
        debug_assert!(tab < 3, "tab id ∈ {{0,1,2}}（E-0167 事实①）");
        let tab = tab % 3;
        self.log.push(OptionsTabEvent::OkButtonShown);
        let old = self.current;
        self.pending = Some(tab);
        self.log.push(OptionsTabEvent::NewPanelArmed { tab, old });
        self.log.push(OptionsTabEvent::OldPanelFadeOut { old });
    }

    /// CEventTimer 相位到期回投消费面（0xf→0x12→0x11 三段；E-0167 事实②）。
    pub fn timer(&mut self, tag: u32) {
        match tag {
            targets::PHASE_FADE => {
                self.log.push(OptionsTabEvent::OldPanelHidden);
                self.log.push(OptionsTabEvent::EntryThunkArmed {
                    id: 3,
                    next_tag: targets::PHASE_HIDE_DONE,
                });
            }
            targets::PHASE_HIDE_DONE => {
                self.log.push(OptionsTabEvent::EntryThunkArmed {
                    id: 2,
                    next_tag: targets::PHASE_SHOW,
                });
            }
            targets::PHASE_SHOW => {
                let tab = self.pending.take().unwrap_or(0);
                self.current = Some(tab);
                self.log.push(OptionsTabEvent::ControlSetMask { mask: 1 });
                self.log.push(OptionsTabEvent::RecurseCleared);
                self.log.push(OptionsTabEvent::NewPanelShown { tab });
                self.log.push(OptionsTabEvent::EnterAudio { tag: 0x10 });
            }
            other => self.log.push(OptionsTabEvent::NoEffect { tag: other }),
        }
    }

    /// case3 支：`+0x1e4` 置 0（卸载态；OK/Cancel 拆卸直写=候选沿留）。
    pub fn unload(&mut self) {
        self.current = None;
        self.pending = None;
        self.log.push(OptionsTabEvent::Unloaded);
    }
}

impl EventRuntime {
    /// Options tab 选择（case0/1/2 接线：既有 `TabSwitched`/`AudioCall` 记录
    /// 之上，驱动 [`OptionsTabs`] 三段切换序）。
    pub fn options_tab_select(&mut self, tab: u8) {
        self.tab_seq.select(tab);
    }

    /// Options tab 相位到期（CEventTimer tag 0xf/0x12/0x11 消费面）。
    pub fn options_tab_timer(&mut self, tag: u32) {
        self.tab_seq.timer(tag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_phase_sequence_full_order() {
        // E-0167 事实②三段序全序：前缀 OKButton → 武装+淡出 → 0xf 隐旧+
        // thunk(id3,0x12) → 0x12 thunk(id2,0x11) → 0x11 掩码+递归清+显新+
        // 音频 tag0x10。
        let mut t = OptionsTabs::new();
        assert_eq!(t.current, None, "装载序初始全隐藏态");
        t.select(1);
        assert_eq!(t.pending, Some(1));
        assert_eq!(t.current, None, "三段序完成前 current 不动");
        t.timer(targets::PHASE_FADE);
        t.timer(targets::PHASE_HIDE_DONE);
        t.timer(targets::PHASE_SHOW);
        assert_eq!(t.current, Some(1));
        assert_eq!(t.pending, None);
        let seq = &t.log;
        assert!(matches!(seq[0], OptionsTabEvent::OkButtonShown));
        assert!(matches!(
            seq[1],
            OptionsTabEvent::NewPanelArmed { tab: 1, old: None }
        ));
        assert!(matches!(
            seq[2],
            OptionsTabEvent::OldPanelFadeOut { old: None }
        ));
        assert!(matches!(seq[3], OptionsTabEvent::OldPanelHidden));
        assert!(matches!(
            seq[4],
            OptionsTabEvent::EntryThunkArmed {
                id: 3,
                next_tag: 0x12
            }
        ));
        assert!(matches!(
            seq[5],
            OptionsTabEvent::EntryThunkArmed {
                id: 2,
                next_tag: 0x11
            }
        ));
        assert!(matches!(
            seq[6],
            OptionsTabEvent::ControlSetMask { mask: 1 }
        ));
        assert!(matches!(seq[7], OptionsTabEvent::RecurseCleared));
        assert!(matches!(seq[8], OptionsTabEvent::NewPanelShown { tab: 1 }));
        assert!(matches!(seq[9], OptionsTabEvent::EnterAudio { tag: 0x10 }));
    }

    #[test]
    fn reselect_carries_old_panel_and_unload() {
        let mut t = OptionsTabs::new();
        t.select(0);
        t.timer(0x0f);
        t.timer(0x12);
        t.timer(0x11);
        assert_eq!(t.current, Some(0));
        t.select(2);
        assert!(matches!(
            t.log.last(),
            Some(OptionsTabEvent::OldPanelFadeOut { old: Some(0) })
        ));
        t.unload(); // case3 支：+0x1e4 置 0
        assert_eq!(t.current, None);
        assert!(matches!(t.log.last(), Some(OptionsTabEvent::Unloaded)));
    }

    #[test]
    fn unknown_timer_tag_no_effect() {
        let mut t = OptionsTabs::new();
        t.timer(0x99);
        assert!(matches!(t.log[0], OptionsTabEvent::NoEffect { tag: 0x99 }));
    }

    #[test]
    fn panel_fields_match_evidence() {
        // E-0167 事实②：+0x1fc/+0x234/+0x26c 三面板定名。
        assert_eq!(PANEL_FIELDS[0], (0x1fc, 0, "GameplayPanel"));
        assert_eq!(PANEL_FIELDS[1], (0x234, 1, "VideoPanel"));
        assert_eq!(PANEL_FIELDS[2], (0x26c, 2, "SoundPanel"));
        // 三 wrapper 纯 thunk 实参 0/1/2 与 cases 表 handler 逐位一致。
        for (i, wrapper) in targets::TAB_WRAPPERS.iter().enumerate() {
            assert_eq!(
                *wrapper,
                [
                    crate::glue::cases::OPTIONS_MENU_CASES[0].handler_va,
                    crate::glue::cases::OPTIONS_MENU_CASES[1].handler_va,
                    crate::glue::cases::OPTIONS_MENU_CASES[2].handler_va,
                ][i]
            );
        }
    }
}
