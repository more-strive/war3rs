//! E-0275 消费面三：CTextFrame 运行侧**文字状态颜色**（APPLY 四色写方 +
//! 槽66 三态挑选 + 灰化 + 帧 alpha 字节）。
//!
//! 证据（`docs/evidence/e0275.md` 事实④⑤，2026-11-18 菜单字体取证窗；本模块
//! 纯消费零新取证）：
//! - **APPLY `&2` 主色支（E-0224② 勘误一）**：`FUN_6f092fd0` 体实含 `&2` 支——
//!   `def+0x198..0x1a4` 四 float×255 `&0xff` 打包 ARGB（`R<<24|G<<16|B<<8|A`）
//!   → **`FUN_6f0aa210(&ARGB)`**＝主色 setter（**变值才写** `rt+0x1f4`＋脏
//!   `+0x23c=1`，**无域B 位**）。序修正＝…JustV→FontColor→Highlight→Disabled
//!   →字号。
//! - **三态挑选（事实⑤，槽66 `FUN_6f0aa2d0` 汇编级）**：
//!   ```text
//!   域A bit1(active)==0 → 旗标块 0x80 ? rt+0x1fc(禁用色)
//!                            : 灰化(rt+0x1f4 亮度式, 保 A)
//!   域A bit1==1 → (旗标 0x200 HIGHLIGHTONMOUSEOVER ∧ 域A 0x10 悬停)
//!              ∨ (域B bit1 ∧ 域A bit2 按下) ? rt+0x1f8(高亮色) : rt+0x1f4(主色)
//!   色低字节(alpha) ← 帧+0xac 字节（替换非乘法，CONCAT13）
//!   ```
//! - **域B bit1＝「自定义高亮/禁用色在场」位**（`FUN_6f0aa280/240` 置、
//!   `FUN_6f0aa210` 不置）；**旗标块 0x80＝禁用色已施加位**（`FUN_6f0aa240` 置）。
//! - **帧 +0xac alpha 字节（E-0224 未决②/E-0223 同类洞收口）**：写方定谳＝
//!   **SetAlpha `FUN_6f09ca50(byte,propagate)`**（`propagate∨byte≠当前` → 写
//!   `this+0xac` → `vt+0xa4` 通知 → 子链 `this+0x1c` 递归传播；callers 30+）。
//!   E-0224「face+0x60 float→字节桥」候选撤销（真身=独立 byte 域+显式 setter；
//!   与 `fdf::cframe` 的 CFrame::SetAlpha `FUN_6f0a26b0`〔face+0x60 float 域〕
//!   为**两个不同写方**，不得混同）。
//!
//! 状态位语义锚：E-0169③④ 域A/域B 位表（本模块经
//! [`crate::glue::ctrlrt::domain_a`] 复用位常量）+ E-0111③ FontFlags 八名表
//! （HIGHLIGHTONMOUSEOVER=0x200）。
//!
//! 边界（不冒充）：高亮/禁用色 **ctor 缺省未取证**——[`TextRuntimeColors`]
//! 构造只钉主色缺省 −1（=白），其余显式输入；`+0x23c` 脏标驱动的槽66 HTEXTBLOCK
//! 重建为消费侧行为，本面只落脏标位。

use crate::glue::ctrlrt::domain_a::{ACTIVE, HOVER, PRESSED};

// ─────────────────────────────────────────────────────────────────────────────
// 一、运行侧字段与 setter 常量（事实④ 表）
// ─────────────────────────────────────────────────────────────────────────────

/// 主色（FontColor，APPLY `&2`）运行侧落点 `rt+0x1f4`。
pub const RT_COLOR_OFF: u32 = 0x1f4;
/// 高亮色（FontHighlightColor，`&4`）运行侧落点 `rt+0x1f8`。
pub const RT_HIGHLIGHT_OFF: u32 = 0x1f8;
/// 禁用色（FontDisabledColor，`&0x100`）运行侧落点 `rt+0x1fc`。
pub const RT_DISABLED_OFF: u32 = 0x1fc;
/// 影色（`&0x90` 支）运行侧落点 `rt+0x200`。
pub const RT_SHADOW_COLOR_OFF: u32 = 0x200;
/// `FontShadowOffset` float 对（阴影拷贝位移；`FUN_6f0a9390` 写——E-0339 事实②，
/// 旧「整段文本原点位移／名效倒挂」读法作废）`rt+0x210/+0x214`。
pub const RT_SHADOW_OFFSET_OFFS: [u32; 2] = [0x210, 0x214];
/// `FontJustificationOffset` float 对（整段文本原点位移；`FUN_6f0a9fe0` 写
/// x→+0x208、y→+0x20c，槽66 origin＝帧原点＋对×帧尺度——E-0339 事实②③，
/// 旧「阴影拷贝位移／名效倒挂」读法作废）`rt+0x208/+0x20c`。
pub const RT_JUSTOFF_OFFS: [u32; 2] = [0x208, 0x20c];
/// 原点位移 setter（`FUN_6f0a9fe0(帧, x, y)`：`ret 8`；写对＋脏 `+0x22c/+0x230`）。
pub const SET_ORIGIN_OFFSET_FN: u32 = 0x6f0a_9fe0;
/// 阴影对 setter（`FUN_6f0a9390(帧, 影色, &对)`：`ret 8`；写影色/对＋旗位 4
/// （`FUN_6f0a93e0(帧,4)`）＋布局入失效环＋脏 `+0x23c`）。
pub const SET_SHADOW_COPY_FN: u32 = 0x6f0a_9390;

/// 主色 setter（`FUN_6f0aa210(&ARGB)`：变值才写+脏 `+0x23c`，**无域B 位**）。
pub const SET_COLOR_FN: u32 = 0x6f0a_a210;
/// 高亮色 setter（`FUN_6f0aa280(&ARGB)`：写+域B bit1+脏）。
pub const SET_HIGHLIGHT_FN: u32 = 0x6f0a_a280;
/// 禁用色 setter（`FUN_6f0aa240(&ARGB)`：写+域B(1)+旗标块 0x80+脏）。
pub const SET_DISABLED_FN: u32 = 0x6f0a_a240;
/// 灰化体（`FUN_6f0a9700(ECX=&rt+0x1f4 主色原址, EDX=&局部输出)`）。
pub const GRAY_OUT_FN: u32 = 0x6f0a_9700;
/// 槽66 三态挑选体（`FUN_6f0aa2d0`）。
pub const SLOT66_COLOR_PICK_FN: u32 = 0x6f0a_a2d0;

/// 脏标（`+0x23c=1`——主色/高亮/禁用支共写；驱动槽66 重建 HTEXTBLOCK）。
pub const RT_DIRTY_OFF: u32 = 0x23c;

/// 域B bit1＝「自定义高亮/禁用色在场」位（事实⑤ 定名；`FUN_6f0aa280/240` 置、
/// `FUN_6f0aa210` 不置——E-0169④ 位表之外的消费侧定名）。
pub const DOMAIN_B_CUSTOM_COLOR_PRESENT: u32 = 0x2;

/// 旗标块 0x200＝HIGHLIGHTONMOUSEOVER（E-0111③ 八名表）。
pub const FLAG_HIGHLIGHT_ON_MOUSEOVER: u32 = 0x200;

/// 旗标块 0x80＝禁用色已施加位（`FUN_6f0aa240` 置）。
pub const FLAG_DISABLED_APPLIED: u32 = 0x80;

// ─────────────────────────────────────────────────────────────────────────────
// 二、ARGB 打包（事实④：四 float×255 &0xff → R<<24|G<<16|B<<8|A）
// ─────────────────────────────────────────────────────────────────────────────

/// 单分量量化（C 语义 `(int)(f * 255.0) & 0xff`；值域 0.0..=1.0〔E-0096⑤〕，
/// 域外值按位截断等价承载——Rust `as` 饱和与 C 截断仅在越界时分歧，本面不建模）。
fn quantize(f: f32) -> u32 {
    ((f * 255.0) as i32 as u32) & 0xff
}

/// ARGB 打包（事实④；体计数 16 处同式）。
pub fn pack_argb(r: f32, g: f32, b: f32, a: f32) -> u32 {
    (quantize(r) << 24) | (quantize(g) << 16) | (quantize(b) << 8) | quantize(a)
}

// ─────────────────────────────────────────────────────────────────────────────
// 三、运行侧颜色状态 + APPLY 四色 setter（事实④/⑤）
// ─────────────────────────────────────────────────────────────────────────────

/// CTextFrame 运行侧三色（`rt+0x1f4/0x1f8/0x1fc`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextRuntimeColors {
    /// 主色（ctor 缺省 −1＝白，事实⑤/接线对照表「正常态」行）。
    pub color: u32,
    /// 高亮色（ctor 缺省未取证——显式输入承载）。
    pub highlight: u32,
    /// 禁用色（ctor 缺省未取证——显式输入承载）。
    pub disabled: u32,
}

impl TextRuntimeColors {
    /// 构造缺省：主色 −1（=白）；高亮/禁用＝0 占位（未施加——施加面由
    /// [`apply_disabled`]/[`apply_highlight`] 显式驱动）。
    pub const CTOR_DEFAULT: TextRuntimeColors = TextRuntimeColors {
        color: u32::MAX,
        highlight: 0,
        disabled: 0,
    };

    /// ctor 形。
    pub fn new() -> Self {
        Self::CTOR_DEFAULT
    }
}

impl Default for TextRuntimeColors {
    fn default() -> Self {
        Self::CTOR_DEFAULT
    }
}

/// 一次 APPLY 色写结果（事实④/⑤ 各 setter 副作用差异的可执行形）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColorApplyOutcome {
    /// 变值才写（主色 setter；未变＝false——无任何副作用）。
    pub written: bool,
    /// 域B bit1 置位（高亮/禁用 setter 置、主色不置）。
    pub domain_b_custom_present: bool,
    /// 旗标块 0x80 置位（仅禁用 setter）。
    pub flag_disabled_applied: bool,
    /// 脏 `+0x23c=1`（写发生时）。
    pub dirty: bool,
}

/// 主色写（`FUN_6f0aa210`：**变值才写**＋脏，无域B 位、无旗标位）。
pub fn apply_color(colors: &mut TextRuntimeColors, argb: u32) -> ColorApplyOutcome {
    if colors.color == argb {
        return ColorApplyOutcome {
            written: false,
            domain_b_custom_present: false,
            flag_disabled_applied: false,
            dirty: false,
        };
    }
    colors.color = argb;
    ColorApplyOutcome {
        written: true,
        domain_b_custom_present: false,
        flag_disabled_applied: false,
        dirty: true,
    }
}

/// 高亮色写（`FUN_6f0aa280`：写+域B bit1+脏）。
pub fn apply_highlight(colors: &mut TextRuntimeColors, argb: u32) -> ColorApplyOutcome {
    colors.highlight = argb;
    ColorApplyOutcome {
        written: true,
        domain_b_custom_present: true,
        flag_disabled_applied: false,
        dirty: true,
    }
}

/// 禁用色写（`FUN_6f0aa240`：写+域B(1)+旗标块 0x80+脏）。
pub fn apply_disabled(colors: &mut TextRuntimeColors, argb: u32) -> ColorApplyOutcome {
    colors.disabled = argb;
    ColorApplyOutcome {
        written: true,
        domain_b_custom_present: true,
        flag_disabled_applied: true,
        dirty: true,
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 四、三态挑选 + 灰化（事实⑤ 真值表）
// ─────────────────────────────────────────────────────────────────────────────

/// 槽66 三态挑选结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StateColorSelection {
    /// 正常（active，无高亮）＝`rt+0x1f4` 主色。
    Normal { argb: u32 },
    /// 高亮＝`rt+0x1f8`（旗标 0x200∧悬停 ∨ 域B bit1∧按下）。
    Highlight { argb: u32 },
    /// 禁用＝`rt+0x1fc`（非激活 ∧ 旗标 0x80 禁用色已施加）。
    Disabled { argb: u32 },
    /// 灰化＝主色亮度式（非激活 ∧ 无禁用色施加位；保 A 通道）。
    Grayed { argb: u32 },
}

/// 灰化（`FUN_6f0a9700`：`gray=(R·0x1c+G·0x97+B·0x4d)>>8` 写 RGB 保 A）。
pub fn gray_out(argb: u32) -> u32 {
    let r = argb >> 24 & 0xff;
    let g = argb >> 16 & 0xff;
    let b = argb >> 8 & 0xff;
    let gray = (r * 0x1c + g * 0x97 + b * 0x4d) >> 8;
    (gray << 24) | (gray << 16) | (gray << 8) | (argb & 0xff)
}

/// 槽66 三态挑选（事实⑤ 真值表；`a_cur`/`b_cur`＝域A/域B 当前位，
/// `flags`＝旗标块现值〔FDF FontFlags 与运行施加位 0x80/0x10 混合域〕）。
pub fn select_state_color(
    a_cur: u32,
    b_cur: u32,
    flags: u32,
    colors: &TextRuntimeColors,
) -> StateColorSelection {
    if a_cur & ACTIVE == 0 {
        // 非激活：禁用色已施加位优先，否则主色灰化。
        if flags & FLAG_DISABLED_APPLIED != 0 {
            StateColorSelection::Disabled {
                argb: colors.disabled,
            }
        } else {
            StateColorSelection::Grayed {
                argb: gray_out(colors.color),
            }
        }
    } else {
        // 激活：高亮两条件或，否则主色。
        let hover_hilite = flags & FLAG_HIGHLIGHT_ON_MOUSEOVER != 0 && a_cur & HOVER != 0;
        let press_custom = b_cur & DOMAIN_B_CUSTOM_COLOR_PRESENT != 0 && a_cur & PRESSED != 0;
        if hover_hilite || press_custom {
            StateColorSelection::Highlight {
                argb: colors.highlight,
            }
        } else {
            StateColorSelection::Normal { argb: colors.color }
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 五、帧 alpha 字节（事实⑤/E-0224⑤：SetAlpha FUN_6f09ca50）
// ─────────────────────────────────────────────────────────────────────────────

/// 帧 alpha 字节域（`this+0xac`，0..255；色低字节**替换**非乘法）。
pub const FRAME_ALPHA_OFF: u32 = 0xac;

/// SetAlpha 体（`FUN_6f09ca50(byte,propagate)`；callers 30+ 含槽55 CMainMenu
/// `FUN_6f2be270` 与装配带 `FUN_6f095690`；对局带第二写站 `FUN_6f3718e0` 体沿留⑤）。
pub const SET_ALPHA_FN: u32 = 0x6f09_ca50;

/// SetAlpha 通知槽（`vt+0xa4`）。
pub const NOTIFY_ALPHA_CHANGED_SLOT: u32 = 0xa4;

/// 子链递归域（`this+0x1c`）。
pub const ALPHA_CHILD_CHAIN_OFF: u32 = 0x1c;

/// SetAlpha 动作（事实⑤ 体序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetAlphaAction {
    /// 写 `this+0xac`（门通过时；值同也走序列——门即序）。
    Write { byte: u8 },
    /// `vt+0xa4` 通知。
    Notify,
    /// 子链（`this+0x1c`）递归传播。
    PropagateChildren,
}

/// SetAlpha 门（`propagate∨byte≠当前`；未过门＝完全无操作）。
pub fn set_alpha_passes(byte: u8, propagate: bool, current: u8) -> bool {
    propagate || byte != current
}

/// SetAlpha 体序（门通过 → 写 → 通知 → 子链递归）。
pub fn set_alpha(byte: u8, propagate: bool, current: u8) -> Vec<SetAlphaAction> {
    if !set_alpha_passes(byte, propagate, current) {
        return Vec::new();
    }
    vec![
        SetAlphaAction::Write { byte },
        SetAlphaAction::Notify,
        SetAlphaAction::PropagateChildren,
    ]
}

/// 色低字节替换（事实⑤：`MOV AL,[ESI+0xac]`→局部低字节——CONCAT13 替换）。
pub fn apply_frame_alpha(argb: u32, frame_alpha: u8) -> u32 {
    argb & !0xff | frame_alpha as u32
}

// ─────────────────────────────────────────────────────────────────────────────
// 六、SS 域 FontColor 三色族（e0294 事实①——DAT_6fb69420/24/28 read_bytes 定值；
//     消费面＝FUN_6f0aa210 主色 setter，即本模块 [`apply_color`] 的调用方）
// ─────────────────────────────────────────────────────────────────────────────

/// SS 域 FontColor 色表基（`DAT_6fb69420`；e0294 勘正：e0275② 曾读作
/// 「安装环键名表」——实为单 dword 打包 ARGB 色族，键名面唯 `"MasterFont"`
/// 字面×8 站。**E-0294 增补（2026-12-10 FONT-EV）**：族三枚扩为六枚——
/// 新成员 0x6fb6942c/0x6fb69430/0x6fb69434＝tab0 Overview 填充体锦标赛支
/// 用色；字节序=E-0275④⑤ `R<<24|G<<16|B<<8|A`（A=低字节））。
pub const SS_FONTCOLOR_TABLE_ADDR: u32 = 0x6fb6_9420;

/// 白（`DAT_6fb69420`=0xffffffff；R255 G255 B255 A255 不透明）——安装环
/// 非选中支/站体常态支/tab0 常规非领先支/tab1·tab3 非领先支。
pub const SS_FONTCOLOR_WHITE: u32 = 0xffff_ffff;

/// 暖白（`DAT_6fb69424`=0xffeecc48；R255 G238 B204 A72 半透明）——站体
/// `+0x2c` 非 0 支。
pub const SS_FONTCOLOR_WARM_WHITE: u32 = 0xffee_cc48;

/// 金（`DAT_6fb69428`=0xffffdb47；R255 G255 B219 **A71 半透明**——e0294.md
/// 事实① 行内组件注记「R255 G219 B71 A255」与其自引摘要行〔R=0xff G=0xff
/// B=0xdb A=0x47〕及 E-0275④⑤ 字节序〔R<<24|…|A 低字节〕冲突，按摘要+
/// 已立字节序勘正；见 e0294.md 消费注记。**2026-12-10 FONT-EV 增补确认：
/// raw dword 重读同值 0xffffdb47，勘正为定案**）——安装环选中支/tab0 常规
/// 领先支/tab1·tab3 领先支。
pub const SS_FONTCOLOR_GOLD: u32 = 0xffff_db47;

/// 黑零透明（`DAT_6fb6942c`=0xff000000；R255 G0 B0 A0——E-0294 增补新成员；
/// 摘要站引用面唯 0x30/0x34/0x28/0x20 四枚，本枚消费站未现——族成员登记，
/// 运行期是否覆写沿留）。
pub const SS_FONTCOLOR_ZERO_A: u32 = 0xff00_0000;

/// 锦标赛领先支（`DAT_6fb69430`=0xff00ff00；R255 G0 B255 A0——E-0294 增补
/// 新成员；tab0 `FUN_6f2b5d60` 领先∧锦标赛路选色站 @0x6f2b5f3e。A=0 按
/// 已立字节序分解，运行期是否覆写沿留）。
pub const SS_FONTCOLOR_TOURN_LEAD: u32 = 0xff00_ff00;

/// 锦标赛常规支（`DAT_6fb69434`=0xff009600；R255 G0 B150 A0——E-0294 增补
/// 新成员；tab0 非领先∧锦标赛路选色站 @0x6f2b5fa5。A=0 同上沿留）。
pub const SS_FONTCOLOR_TOURN_NORM: u32 = 0xff00_9600;

/// 安装环选中对（e0294 事实①：`bVar2→DAT_6fb69428 金 : DAT_6fb69420 白`——
/// `bVar2`＝次环「站帧域==首环 max」选中判定，见
/// `glue::cases::replay_saved_score` 装配环模型）。
pub fn ss_install_ring_color(selected: bool) -> u32 {
    if selected {
        SS_FONTCOLOR_GOLD
    } else {
        SS_FONTCOLOR_WHITE
    }
}

/// 站体常态对（e0294 事实①：`station+0x2c==0→DAT_6fb69420 白 :
/// DAT_6fb69424 暖白`——站体 FUN_6f2efb20 色门两支）。
pub fn ss_station_body_color(color_gate_zero: bool) -> u32 {
    if color_gate_zero {
        SS_FONTCOLOR_WHITE
    } else {
        SS_FONTCOLOR_WARM_WHITE
    }
}

/// tab1/tab3 填充体领先对（E-0294 增补②-b/②-c：领先支 `DAT_6fb69428` 金
/// @0x6f2b64ed/0x6f2b621d、非领先支 `DAT_6fb69420` 白 @0x6f2b6543/0x6f2b6281
/// ——值对与安装环同形，语义独立具名）。
pub fn ss_tab_fill_color(lead: bool) -> u32 {
    if lead {
        SS_FONTCOLOR_GOLD
    } else {
        SS_FONTCOLOR_WHITE
    }
}

/// tab0 Overview 填充体四格表（E-0294 增补②-a 配色站定谳：领先支内
/// `mov eax,0x6fb69430〔锦标赛〕/mov ecx,0x6fb69428〔金〕` @0x6f2b5f3e/f43、
/// 非领先支内 `mov eax,0x6fb69434〔锦标赛〕/mov ecx,0x6fb69420〔白〕`
/// @0x6f2b5fa5/faa，`cmove eax,ecx`〔[ebp-0x14]==0 常规路取 ecx 支〕
/// @0x6f2b5fb3）。
///
/// `lead`=列值==max ∧ ≠0（领先者支，config 'ScoreScreenLarge'）；
/// `tournament_col`=列 3 ∧ 锦标赛旗 [DAT_6fbe4238+0x3d8]≠0（值源改走
/// FUN_6f1c3330→FUN_6f23e570 的列）。
pub fn ss_tab0_cell_color(lead: bool, tournament_col: bool) -> u32 {
    match (lead, tournament_col) {
        (true, true) => SS_FONTCOLOR_TOURN_LEAD,
        (true, false) => SS_FONTCOLOR_GOLD,
        (false, true) => SS_FONTCOLOR_TOURN_NORM,
        (false, false) => SS_FONTCOLOR_WHITE,
    }
}
