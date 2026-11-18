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
//
// **体级全解增补（2026-11-18 w26 Options 初值刀·E-0120 e116b/e114b raw
// 直读，纯消费零新 job）**：FUN_6f29cb60 全尸三项精化——①**同 tab 短路门**
// （`if (+0x16c != param_1)`：同 tab 重选=全 no-op，旧「不猜短路」注记作废）；
// ②**前置三原语**=FUN_6f7c0f10()+FUN_6f7c0c20(0)+清切屏挂起旗
// `_DAT_6fb662e8&=~1`（与 E-0277⑥ 直切体清旗同域）；③**首入直达支**：
// `+0x1e8==0`（无旧面板暂存）→`FUN_6f28c790(1)` 直达显新段（跳过淡出/
// 隐旧链）——旧面板淡出仅在 `+0x1e4!=0` 时发射且暂存 `+0x1e8`；面板帧表
// switch {0:+0x1fc,1:+0x234,2:+0x26c,3:置 0}。**FUN_6f28c790 体级**（e114b
// raw）：param≠0→时长 `FUN_6f2e9660(2,0,0,0)`→`FUN_6f7c0480(时长,tag 0x11,
// this,0)`+`FUN_6f2e9660(3,1,0,0)`+FUN_6f771125 CRT 带；param==0→
// `FUN_6f2e9660(3,0,0,0)`→布防 tag 0x12——**入场 thunk=timer 布防辅助体
// 非「偏好→控件初值装载」**（E-0272 未决①定性收窄：初值装载仍归偏好应用
// 分发侧 E-0127/E-0184 域沿留）。**OK 流差异检测 11 对映射**（E-0272 刀二
// FUN_6f28c880）：控件域↔偏好 id 七对+裸 id 四枚（见
// [`OPTIONS_OK_DIFF_PAIRS`]/[`OPTIONS_OK_BARE_IDS`]）。**档案应用体
// FUN_6f29bdd0**（e116b raw；E-0272 刀二负观察同体）：`{+0x260 计数/+0x264
// 数组}`按 id 查找→FUN_6f0b41a0（列表选择）+写 +0x1ec——Cancel 刷新链
// （E-0120 事实② FUN_6f29bdd0/6f0e3180/0e3290）成员，+0x194 零写维持。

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
    /// 前置拆旧体（FUN_6f7c0f10；e116b 体级——tab 切换首原语）。
    pub const TIMER_TEARDOWN_VA: u32 = 0x6f7c_0f10;
    /// 媒体域复位原语（FUN_6f7c0c20(0)；对话框栈 push/E-0277⑥ 直切体同族）。
    pub const MEDIA_RESET_VA: u32 = 0x6f7c_0c20;
    /// 切屏挂起旗域（`_DAT_6fb662e8`；bit0=挂起——tab 核心/E-0277⑥ 直切体
    /// 共域清旗）。
    pub const SWITCH_PENDING_FLAG_VA: u32 = 0x6fb6_62e8;
    /// CEventTimer 布防体（FUN_6f7c0480；FUN_6f28c790 内时长源
    /// FUN_6f2e9660(2|3,..)——e114b 体级）。
    pub const TIMER_ARM_VA: u32 = 0x6f7c_0480;
    /// 媒体时长查询体（FUN_6f2e9660；E-0270 同族——布防 delay 源）。
    pub const MEDIA_DUR_QUERY_VA: u32 = 0x6f2e_9660;
    /// OK 流差异检测体（FUN_6f28c880；E-0272 刀二定谳）。
    pub const OK_DIFF_VA: u32 = 0x6f28_c880;
    /// 档案应用体（FUN_6f29bdd0；Cancel 刷新链成员——e116b raw）。
    pub const PROFILE_APPLY_VA: u32 = 0x6f29_bdd0;
}

/// OK 流差异检测 11 对映射（E-0272 刀二 FUN_6f28c880 定谳）：控件域偏移↔
/// 偏好 id 七对（字体差异支=+0x224↔0x4e 附 FUN_6f2a1ee0"ChatFont"解析+
/// FUN_6f2e50d0 句柄重建）。
pub const OPTIONS_OK_DIFF_PAIRS: [(u32, u32); 7] = [
    (0x224, 0x4e), // 字体（ChatFont 支）
    (0x23c, 6),
    (0x244, 8),
    (0x248, 0xb),
    (0x250, 0xe),
    (0x254, 0xf),
    (0x230, 0x15),
];

/// OK 流裸偏好 id 四枚（无控件域直检——E-0272 刀二「裸 0x1f/0x20/0x19/
/// 0x18」）。
pub const OPTIONS_OK_BARE_IDS: [u32; 4] = [0x1f, 0x20, 0x19, 0x18];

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
    /// 同 tab 短路门（`+0x16c==param`：全 no-op——e116b 体级①精化）。
    NoOpSameTab {
        tab: u8,
    },
    /// 核心前置三原语（FUN_6f7c0f10+FUN_6f7c0c20(0)+清挂起旗——体级②）。
    CorePreamble,
    /// tab 核心：新面板武装（`+0x1e4=新/+0x1e8=旧`）。
    NewPanelArmed {
        tab: u8,
        old: Option<u8>,
    },
    /// 旧面板淡出（`FUN_6f3225f0(旧, vol, this, 0xf)`——仅旧面板在场发射）。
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
    /// 当前选中 tab（`+0x16c` 域——同 tab 短路门读数；写入即时于 select）。
    pub selected_tab: Option<u8>,
    /// 当前面板 tab（`+0x1e4` 域：None=卸载态/装载序初始全隐藏态——三段序
    /// 完成或首入显新段后更新）。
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

    /// tab 核心 FUN_6f29cb60(param_1)（三 wrapper 0/1/2；case3 支=3 卸载）。
    ///
    /// 体级序（e116b raw）：同 tab 门（+0x16c≠param 才动）→ 写 +0x16c →
    /// 前置三原语 → 旧面板在场则淡出+暂存 → 面板帧表 switch → 无旧面板
    /// 暂存（首入）→FUN_6f28c790(1) 直达显新段布防。
    pub fn select(&mut self, tab: u8) {
        debug_assert!(tab <= 3, "tab id ∈ {{0,1,2,3}}（3=卸载支）");
        if self.selected_tab == Some(tab) {
            self.log.push(OptionsTabEvent::NoOpSameTab { tab });
            return;
        }
        self.selected_tab = Some(tab);
        self.log.push(OptionsTabEvent::OkButtonShown);
        self.log.push(OptionsTabEvent::CorePreamble);
        let old = self.current;
        if tab == 3 {
            // case3 支：+0x1e4 置 0（卸载态）。
            self.pending = None;
            self.log.push(OptionsTabEvent::NewPanelArmed { tab, old });
            self.log.push(OptionsTabEvent::Unloaded);
            self.current = None;
            return;
        }
        self.pending = Some(tab);
        self.log.push(OptionsTabEvent::NewPanelArmed { tab, old });
        if old.is_some() {
            // 旧面板在场：淡出+暂存 +0x1e8（三段序经 case 0xf/0x12/0x11）。
            self.log.push(OptionsTabEvent::OldPanelFadeOut { old });
        } else {
            // 首入直达支（+0x1e8==0）：FUN_6f28c790(1) 布防 tag 0x11 显新段。
            self.log.push(OptionsTabEvent::EntryThunkArmed {
                id: 2,
                next_tag: targets::PHASE_SHOW,
            });
        }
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
    /// 选域一并清零（屏拆卸后重选走全序——模型承载注记）。
    pub fn unload(&mut self) {
        self.selected_tab = None;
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
        // e116b 体级全序（旧面板在场路）：前缀 OKButton → 核心前置 → 武装+
        // 淡出 → 0xf 隐旧+thunk(id3,0x12) → 0x12 thunk(id2,0x11) → 0x11
        // 掩码+递归清+显新+音频 tag0x10。
        let mut t = OptionsTabs::new();
        assert_eq!(t.current, None, "装载序初始全隐藏态");
        t.select(1);
        assert_eq!(t.pending, Some(1));
        assert_eq!(t.current, None, "三段序完成前 current 不动");
        // 首入直达支：无旧面板→直达 thunk(id2, 0x11)。
        assert!(matches!(
            t.log.last(),
            Some(OptionsTabEvent::EntryThunkArmed {
                id: 2,
                next_tag: 0x11
            })
        ));
        t.timer(targets::PHASE_SHOW);
        assert_eq!(t.current, Some(1));
        // 第二次选择（旧面板在场路=三段序全走）。
        t.select(2);
        assert!(matches!(
            t.log.last(),
            Some(OptionsTabEvent::OldPanelFadeOut { old: Some(1) })
        ));
        t.timer(targets::PHASE_FADE);
        t.timer(targets::PHASE_HIDE_DONE);
        t.timer(targets::PHASE_SHOW);
        assert_eq!(t.current, Some(2));
        assert_eq!(t.pending, None);
        let seq = &t.log;
        let armed = seq
            .iter()
            .filter(|e| {
                matches!(
                    e,
                    OptionsTabEvent::NewPanelArmed {
                        tab: 2,
                        old: Some(1)
                    }
                )
            })
            .count();
        assert_eq!(armed, 1);
        assert!(seq
            .iter()
            .any(|e| matches!(e, OptionsTabEvent::OldPanelHidden)));
        assert!(seq.iter().any(|e| matches!(
            e,
            OptionsTabEvent::EntryThunkArmed {
                id: 3,
                next_tag: 0x12
            }
        )));
        assert!(seq
            .iter()
            .any(|e| matches!(e, OptionsTabEvent::ControlSetMask { mask: 1 })));
        assert!(seq
            .iter()
            .any(|e| matches!(e, OptionsTabEvent::NewPanelShown { tab: 2 })));
    }

    /// 同 tab 短路门（e116b 体级①：`+0x16c==param` 全 no-op）。
    #[test]
    fn same_tab_short_circuit() {
        let mut t = OptionsTabs::new();
        t.select(1);
        let len = t.log.len();
        t.select(1);
        assert_eq!(t.log.len(), len + 1, "仅追加一条 NoOpSameTab");
        assert!(matches!(
            t.log.last(),
            Some(OptionsTabEvent::NoOpSameTab { tab: 1 })
        ));
        // 切换进行中重选同 tab（+0x16c 已写）=no-op。
        t.select(0);
        let len = t.log.len();
        t.select(0);
        assert!(matches!(
            t.log.last(),
            Some(OptionsTabEvent::NoOpSameTab { tab: 0 })
        ));
    }

    /// case3 卸载支（核心体 switch 3:+0x1e4=0）+拆卸后重选走首入直达。
    #[test]
    fn reselect_carries_old_panel_and_unload() {
        let mut t = OptionsTabs::new();
        t.select(0);
        t.timer(0x11);
        assert_eq!(t.current, Some(0));
        t.select(2);
        assert!(matches!(
            t.log.last(),
            Some(OptionsTabEvent::OldPanelFadeOut { old: Some(0) })
        ));
        t.select(3); // case3 支：核心体卸载
        assert_eq!(t.current, None);
        assert!(matches!(t.log.last(), Some(OptionsTabEvent::Unloaded)));
        t.select(1); // 卸载后重选=首入直达支（无旧面板）。
        assert!(matches!(
            t.log.last(),
            Some(OptionsTabEvent::EntryThunkArmed {
                id: 2,
                next_tag: 0x11
            })
        ));
        t.unload(); // 拆卸直写候选面（选域一并清零）。
        assert_eq!((t.selected_tab, t.current, t.pending), (None, None, None));
    }

    /// OK 流差异检测 11 对映射（E-0272 刀二定谳表）。
    #[test]
    fn ok_diff_pairs_table() {
        assert_eq!(
            OPTIONS_OK_DIFF_PAIRS[0],
            (0x224, 0x4e),
            "字体对（ChatFont 支）"
        );
        assert_eq!(OPTIONS_OK_DIFF_PAIRS.len(), 7);
        assert_eq!(OPTIONS_OK_BARE_IDS, [0x1f, 0x20, 0x19, 0x18]);
        assert_eq!(targets::OK_DIFF_VA, 0x6f28_c880);
        assert_eq!(targets::PROFILE_APPLY_VA, 0x6f29_bdd0);
        assert_eq!(targets::SWITCH_PENDING_FLAG_VA, 0x6fb6_62e8);
        assert_eq!(targets::TIMER_TEARDOWN_VA, 0x6f7c_0f10);
        assert_eq!(targets::TIMER_ARM_VA, 0x6f7c_0480);
        assert_eq!(targets::MEDIA_DUR_QUERY_VA, 0x6f2e_9660);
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
