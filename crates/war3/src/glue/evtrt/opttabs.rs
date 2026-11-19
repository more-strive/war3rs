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

// ─────────────────────────
// E-0289 消费：偏好→控件初值装载模型（FUN_6f295030 装载主体——Options
// 槽55 装载尾站；与 OPTIONS_OK_DIFF_PAIRS/BARE_IDS 双向互证）
// ─────────────────────────

/// 装载主体锚（E-0289⑤）。
pub const PREFS_INIT_BODY_VA: u32 = 0x6f29_5030;
/// 偏好单例确保前置（FUN_6f023e00——装载首步；E-0289①）。
pub const PREFS_SINGLETON_ENSURE_VA: u32 = 0x6f02_3e00;

/// 装载步骤类型（E-0289⑤ 四类原语族）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrefsInitKind {
    /// 滑条：`FUN_6f0ab3b0(float(abs(v)),1)`（&DAT_6f9517c0 符号索引=abs 形）。
    Slider,
    /// 复选：v==0→已选则 FUN_6f0bf2f0(0x20) 反选；v≠0→未选则
    /// FUN_6f0be2d0(0x20) 选中；**仅翻转发 FUN_6f0ac320 音频**。
    Checkbox,
    /// 列表选择：`FUN_6f0b41a0(v)`。
    ListSelect,
    /// 文本：Ordinal_578(buf,0x20,fmt,v)+FUN_6f0b0450(buf,1)。
    Text,
    /// 四联音量 {0,1,2,3}→FUN_6f29be20（体未投〔E-0289 未决①〕）。
    QuadVolume,
}

/// **装载序全表**（FUN_6f295030 体序逐点——**单表按原体序**，滑条/复选/
/// 列表按 id 域交错）。
pub const OPTIONS_INIT_SEQUENCE: [(u32, PrefsInitKind); 32] = [
    (0x27, PrefsInitKind::Slider),
    (0x28, PrefsInitKind::Checkbox),
    (0x29, PrefsInitKind::Slider),
    (0x2a, PrefsInitKind::Checkbox),
    (0x2b, PrefsInitKind::Checkbox),
    (0x3b, PrefsInitKind::Checkbox),
    (0x2d, PrefsInitKind::Checkbox),
    (0x3d, PrefsInitKind::Checkbox),
    (0x2f, PrefsInitKind::Text),
    (0x4e, PrefsInitKind::ListSelect),
    (0x3f, PrefsInitKind::Checkbox),
    (0, PrefsInitKind::QuadVolume),
    (5, PrefsInitKind::Slider),
    (6, PrefsInitKind::ListSelect),
    (7, PrefsInitKind::ListSelect),
    (8, PrefsInitKind::ListSelect),
    (0xb, PrefsInitKind::ListSelect),
    (0xc, PrefsInitKind::ListSelect),
    (0xe, PrefsInitKind::ListSelect),
    (0xf, PrefsInitKind::ListSelect),
    (0x15, PrefsInitKind::ListSelect),
    (0x1a, PrefsInitKind::Checkbox),
    (0x1b, PrefsInitKind::Slider),
    (0x1c, PrefsInitKind::Checkbox),
    (0x1d, PrefsInitKind::Slider),
    (0x1e, PrefsInitKind::Checkbox),
    (0x1f, PrefsInitKind::Checkbox),
    (0x20, PrefsInitKind::Checkbox),
    (0x21, PrefsInitKind::Checkbox),
    (0x19, PrefsInitKind::Checkbox),
    (0x18, PrefsInitKind::Checkbox),
    (0x17, PrefsInitKind::ListSelect),
];

/// vt+0x10c 写槽尾段（前四虚调 0x1c 值→{+0x274,+0x280,+0x284,+0x288}；
/// 第 5=+0x27c 承载 0x1a 值；后两=复选读回刷新形不入表）。
pub const OPTIONS_INIT_VT10C_SLOTS: [(u32, u32); 5] = [
    (0x274, 0x1c),
    (0x280, 0x1c),
    (0x284, 0x1c),
    (0x288, 0x1c),
    (0x27c, 0x1a),
];

/// 装载事件（FUN_ 族形状级承载）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrefsInitEvent {
    /// 首步：FUN_6f023e00 单例确保。
    SingletonEnsured,
    /// 滑条：abs(v) 值装载。
    SliderSet { id: u32, value: i32 },
    /// 复选翻转（门=控件当前态≠目标态；翻转才发音频 FUN_6f0ac320）。
    CheckboxFlipped { id: u32, on: bool, audio: bool },
    /// 复选已匹配（零动作）。
    CheckboxMatched { id: u32 },
    /// 列表选择。
    ListSelected { id: u32, value: i32 },
    /// 文本格式化装载。
    TextFormatted { id: u32, value: i32 },
    /// 四联音量。
    QuadVolumeSet { values: [i32; 4] },
    /// vt+0x10c 写槽（slot 偏移，承载 src_id 值）。
    Vt10cWrite { slot: u32, src_id: u32, value: i32 },
}

/// 装载序执行（FUN_6f295030 消费端形状）。`read`=偏好读（FUN_6f023ed0 形）、
/// `checkbox_state`=控件当前态（翻转门输入——装载时控件态=FDF 缺省）。
pub fn apply_options_prefs_init(
    read: &dyn Fn(u32) -> i32,
    checkbox_state: &dyn Fn(u32) -> bool,
    log: &mut Vec<PrefsInitEvent>,
) {
    log.push(PrefsInitEvent::SingletonEnsured);
    for &(id, kind) in OPTIONS_INIT_SEQUENCE.iter() {
        match kind {
            PrefsInitKind::Slider => {
                let v = read(id);
                log.push(PrefsInitEvent::SliderSet { id, value: v.abs() });
            }
            PrefsInitKind::Checkbox => {
                let on = read(id) != 0;
                if checkbox_state(id) != on {
                    log.push(PrefsInitEvent::CheckboxFlipped {
                        id,
                        on,
                        audio: true,
                    });
                } else {
                    log.push(PrefsInitEvent::CheckboxMatched { id });
                }
            }
            PrefsInitKind::ListSelect => {
                log.push(PrefsInitEvent::ListSelected {
                    id,
                    value: read(id),
                });
            }
            PrefsInitKind::Text => {
                log.push(PrefsInitEvent::TextFormatted {
                    id,
                    value: read(id),
                });
            }
            PrefsInitKind::QuadVolume => {
                let values = [read(0), read(1), read(2), read(3)];
                log.push(PrefsInitEvent::QuadVolumeSet { values });
            }
        }
    }
    for &(slot, src_id) in OPTIONS_INIT_VT10C_SLOTS.iter() {
        log.push(PrefsInitEvent::Vt10cWrite {
            slot,
            src_id,
            value: read(src_id),
        });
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

    /// E-0289 消费：装载序全表域计数+OK 11 对互证（装载 id 集⊇写回集）。
    #[test]
    fn prefs_init_table_domains_and_ok_parity() {
        let sliders = OPTIONS_INIT_SEQUENCE
            .iter()
            .filter(|(_, k)| matches!(k, PrefsInitKind::Slider))
            .count();
        let checkboxes = OPTIONS_INIT_SEQUENCE
            .iter()
            .filter(|(_, k)| matches!(k, PrefsInitKind::Checkbox))
            .count();
        let lists = OPTIONS_INIT_SEQUENCE
            .iter()
            .filter(|(_, k)| matches!(k, PrefsInitKind::ListSelect))
            .count();
        assert_eq!((sliders, checkboxes, lists), (5, 15, 10));
        assert_eq!(OPTIONS_INIT_SEQUENCE.len(), 32);
        assert_eq!(OPTIONS_INIT_SEQUENCE[11], (0, PrefsInitKind::QuadVolume));
        // 互证：OK 11 对偏好 id（含裸 4 枚）全部在装载表内（双向闭合）。
        let init_ids: Vec<u32> = OPTIONS_INIT_SEQUENCE.iter().map(|(id, _)| *id).collect();
        for &(_, pref) in OPTIONS_OK_DIFF_PAIRS.iter() {
            assert!(init_ids.contains(&pref), "偏好 {pref:#x} 装载侧缺席");
        }
        for &bare in OPTIONS_OK_BARE_IDS.iter() {
            assert!(init_ids.contains(&bare), "裸 id {bare:#x} 装载侧缺席");
        }
    }

    /// E-0289 消费：装载序执行门（翻转门两态+滑条 abs+首步单例确保+尾 vt10c）。
    #[test]
    fn prefs_init_apply_gates() {
        // 缺省偏好（全 0）+控件全未选：复选全 Matched（零翻转零音频）。
        let mut log = Vec::new();
        apply_options_prefs_init(&|_| 0, &|_| false, &mut log);
        assert!(matches!(
            log.first(),
            Some(PrefsInitEvent::SingletonEnsured)
        ));
        assert_eq!(
            log.iter()
                .filter(|e| matches!(e, PrefsInitEvent::CheckboxMatched { .. }))
                .count(),
            15
        );
        assert_eq!(
            log.iter()
                .filter(|e| matches!(e, PrefsInitEvent::CheckboxFlipped { .. }))
                .count(),
            0
        );
        // 四联与 vt10c 尾（5 槽）。
        assert!(log.iter().any(|e| matches!(
            e,
            PrefsInitEvent::QuadVolumeSet { values } if *values == [0, 0, 0, 0]
        )));
        assert_eq!(
            log.iter()
                .filter(|e| matches!(e, PrefsInitEvent::Vt10cWrite { .. }))
                .count(),
            5
        );
        // 翻转门+abs：偏好 0x28=1（控件未选→翻转发音频）；0x27=-7→abs 7。
        let mut log2 = Vec::new();
        apply_options_prefs_init(
            &|id| match id {
                0x28 => 1,
                0x27 => -7,
                _ => 0,
            },
            &|_| false,
            &mut log2,
        );
        assert!(log2.iter().any(|e| matches!(
            e,
            PrefsInitEvent::CheckboxFlipped {
                id: 0x28,
                on: true,
                audio: true
            }
        )));
        assert!(log2
            .iter()
            .any(|e| matches!(e, PrefsInitEvent::SliderSet { id: 0x27, value: 7 })));
    }
}
