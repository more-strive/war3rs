//! 对局内 ESC 三 Panel case 域（E-0192/E-0167：Main/Options/SaveGame 45 case+MainPanel 状态机名域+OptionsPanel tab 名域）。
use super::*;

/// CEscMenuMainPanel slot3 分发体 VA（E-0167 A2-2/A2-5）。
pub const DISPATCH_ESC_MAIN_PANEL: u32 = 0x6f39_fd80;
/// CEscMenuOptionsPanel slot3 分发体 VA（E-0167 A2-2/A2-5）。
pub const DISPATCH_ESC_OPTIONS_PANEL: u32 = 0x6f39_feb0;
/// CEscMenuSaveGamePanel slot3 分发体 VA（E-0167 A2-2/A2-5）。
pub const DISPATCH_ESC_SAVEGAME_PANEL: u32 = 0x6f39_ffe0;
/// CEscMenu slot3 单门（0x40060064→FUN_6f3a1d10，E-0167 A2）。
pub const DISPATCH_ESC_MENU: u32 = 0x6f39_fd60;
/// ESC 键分流体（0x200/0x309 双键；按 +0x168 态路由 case 体，E-0167 A2）。
pub const FN_ESC_ROUTE: u32 = 0x6f3a_1d30;

/// MainPanel 状态域字段（`this+0x168`；E-0192 事实②，setter/全部消费侧同址）。
pub const ESC_STATE_FIELD: u32 = 0x168;
/// MainPanel 状态 setter（E-0192 事实② 全体在 raw：清 +0x174、同值短路、
/// 旧态 0 时捕获宽高、五面板逐 vt+0xd0 隐、按态选矩形+vt+0xd4 显一板）。
pub const FN_ESC_STATE_SETTER: u32 = 0x6f3b_1ea0;
/// 子面板开启序号 setter（MainPanel c1/2/3=SaveGame/LoadGame/Options 按钮
/// 调 FUN_6f3b1b10(1/2/3)；OptionsPanel c4 态 1 支调 FUN_6f3b1b10(0)——
/// 体未在库，形状级：序号域 {0..3}）。
pub const FN_ESC_SUBPANEL_OPENER: u32 = 0x6f3b_1b10;
/// OptionsPanel c4 态 2..5 支调用体（体未在库，形状级）。
pub const FN_ESC_OPTIONS_RETURN: u32 = 0x6f3b_2180;
/// SaveGamePanel 模式 setter（c0(0)/c1(4)/c2(3)/c4(1)；体未在库，形状级）。
pub const FN_ESC_SAVEMODE_SETTER: u32 = 0x6f3b_23a0;
/// Tips 翻页刷新体（c0x11/0x12 增减游标后调用；体未在库，形状级）。
pub const FN_ESC_TIPS_REFRESH: u32 = 0x6f3b_c340;

/// MainPanel 五面板帧字段→FDF 实名（E-0167 A2-3，inFDF=过）。
pub const ESC_MAIN_PANEL_FRAMES: [(u32, &str); 5] = [
    (0x18c, "MainPanel"),
    (0x1c4, "EndGamePanel"),
    (0x1ec, "ConfirmQuitPanel"),
    (0x200, "HelpPanel"),
    (0x214, "TipsPanel"),
];

/// MainPanel 状态机值域→面板/矩形态（E-0192 事实② setter 全体逐 case 支转录；
/// 状态名=所显面板 FDF 实名，2/6、3/7 为 setter 内同面板共支）。
///
/// 矩形对=`FUN_6f0bd960/FUN_6f0bd7c0` 两参（setter case 支内字段偏移原样转录）。
pub const ESC_MAIN_STATES: [(u32, u32, u32, u32, &str, &str); 8] = [
    // (态, 矩形X 字段, 矩形Y 字段, 所显面板字段, 面板 FDF 名, 形状注记)
    (
        0,
        0x184,
        0x188,
        0,
        "",
        "初始/全隐（旧态 0 捕获宽高 vt+0x18/0x1c 入 +0x184/+0x188）",
    ),
    (1, 0x1bc, 0x1c0, 0x18c, "MainPanel", "主面板"),
    (2, 0x1e4, 0x1e8, 0x1c4, "EndGamePanel", "终局面板"),
    (3, 0x1f8, 0x1fc, 0x1ec, "ConfirmQuitPanel", "退出确认面板"),
    (4, 0x204, 0x208, 0x200, "HelpPanel", "帮助面板"),
    (5, 0x218, 0x21c, 0x214, "TipsPanel", "提示面板"),
    (
        6,
        0x1e4,
        0x1e8,
        0x1c4,
        "EndGamePanel",
        "终局+提示（同 2 支+FUN_6f090b00(0x400) 弹窗+域查壳 FUN_6f0b2470→SetText）",
    ),
    (
        7,
        0x1f8,
        0x1fc,
        0x1ec,
        "ConfirmQuitPanel",
        "退出确认对偶态（同 3 支；MainPanel c0xc=7→3 双切实证）",
    ),
];

/// MainPanel 18 case 全表（E-0167 A2-5 机械表 × A2-3 按钮 evt↔FDF 名直映——
/// case 号=按钮事件号；E-0192 事实① 调用形状转录）。
pub const ESC_MAIN_CASES: [CaseEntry; 18] = [
    fdf(0x00, "PauseButton", 0x6f3a_53b0, Confidence::Definite,
        "恢复对局族（FUN_6f27df60）"),
    fdf(0x01, "SaveGameButton", 0x6f3a_5af0, Confidence::Mechanism,
        "音+FUN_6f3b1b10(1)（存盘子面板开启）"),
    fdf(0x02, "LoadGameButton", 0x6f3a_4a20, Confidence::Mechanism,
        "音+FUN_6f3b1b10(2)（载入子面板开启）"),
    fdf(0x03, "OptionsButton", 0x6f3a_5290, Confidence::Mechanism,
        "音+FUN_6f3b1b10(3)（选项子面板开启）"),
    fdf(0x04, "HelpButton", 0x6f3a_1a00, Confidence::Definite,
        "音+状态 setter FUN_6f3b1ea0(4)（HelpPanel）"),
    fdf(0x05, "TipsButton", 0x6f3a_7260, Confidence::Definite,
        "音+状态 setter FUN_6f3b1ea0(5)（TipsPanel）"),
    fdf(0x07, "EndGameButton", 0x6f39_f950, Confidence::Definite,
        "音+状态 setter FUN_6f3b1ea0(2)（EndGamePanel）"),
    fdf(0x08, "ReturnButton", 0x6f3a_59d0, Confidence::Mechanism,
        "退场族（CGameUI FUN_6f34f3a0+FUN_6f356e50）"),
    fdf(0x09, "PreviousButton", 0x6f3a_55f0, Confidence::Definite,
        "退场+恢复状态 FUN_6f3b1ea0(1)（回主面板；ESC 分流态 2 支同体）"),
    fdf(0x0a, "RestartButton", 0x6f3a_5980, Confidence::Definite,
        "FUN_6f1c9940(0,1,0,0)=退出对局族（E-0177 未决③ 消费实证）+CGameUI 退场"),
    fdf(0x0b, "QuitButton", 0x6f3a_56d0, Confidence::Partial,
        "网络玩家操作族（FUN_6f1c3330 槽数组+FUN_6f037350 会话查+FUN_6f23e390+FUN_6f24d5e0+FUN_6f30f7f0 位清 0x40+FUN_6f30f560）"),
    fdf(0x0c, "ExitButton", 0x6f3a_0c10, Confidence::Definite,
        "状态 7→3 双切（FUN_6f3b1ea0(7)+(3)，落 ConfirmQuitPanel）"),
    fdf(0x0d, "ConfirmQuitQuitButton", 0x6f39_f4e0, Confidence::Definite,
        "状态 setter FUN_6f3b1ea0(1)+FUN_6f3a56d0+FUN_6f057820"),
    fdf(0x0e, "ConfirmQuitCancelButton", 0x6f39_f340, Confidence::Definite,
        "状态 6→2+退场（ESC 分流态 3 支同体）"),
    fdf(0x0f, "HelpOKButton", 0x6f3a_1a20, Confidence::Definite,
        "状态 setter FUN_6f3b1ea0(1)（回主面板；ESC 分流态 4 支同体）"),
    fdf(0x10, "TipsOKButton", 0x6f3a_72e0, Confidence::Definite,
        "状态 setter FUN_6f3b1ea0(1)（ESC 分流态 5 支同体）"),
    fdf(0x11, "TipsBackButton", 0x6f3a_7280, Confidence::Mechanism,
        "Tips 游标 -1（+0x234 下钳 0、回绕 +0x238-1）+FUN_6f3bc340+音"),
    fdf(0x12, "TipsNextButton", 0x6f3a_72b0, Confidence::Mechanism,
        "Tips 游标 +1（+0x234 上钳 +0x238、回绕 0）+FUN_6f3bc340+音"),
];

/// Tips 翻页游标字段（`this+0x234`；c0x11/0x12 体级证据）。
pub const ESC_TIPS_CURSOR_FIELD: u32 = 0x234;
/// Tips 页数上界字段（`this+0x238`；回绕界）。
pub const ESC_TIPS_BOUND_FIELD: u32 = 0x238;

/// ESC 分流路由（FUN_6f3a1d30：键 ∈{0x200,0x309} 时按 +0x168 态转发 case 体；
/// E-0167 A2 体转录）。尾支=位测试(1)→case8（ReturnButton 退场族）。
pub const ESC_ROUTE_BY_STATE: [(u32, u32); 4] = [
    (2, 0x6f3a_55f0), // → case9（Previous：退场+回主面板）
    (3, 0x6f39_f340), // → case0xe（ConfirmQuitCancel：6→2）
    (4, 0x6f3a_1a20), // → case0xf（HelpOK：回主面板）
    (5, 0x6f3a_72e0), // → case0x10（TipsOK：回主面板）
];

/// OptionsPanel 四 tab 状态名域（`this+0x168`，E-0192 事实③/②+写入守卫/装载
/// 体偏好集对合；状态 1=非 tab 态形状级）。
///
/// 对合链（逐态可追溯）：
/// - 态 2=Gameplay：写入守卫 FUN_6f3a0e00（==2）写偏好 {0x27,0x28,0x29,0x2a,
///   0x2b,0x3b}（E-0127 对局差异重应用 FUN_6f38e650 同集+0x2d）；装载体
///   FUN_6f39d810（c0=GameplayButton）读同集+0x3d。
/// - 态 3=Video：写入守卫 FUN_6f3a75d0（==3）写 {5,0xb,0xc,0xe,0xf}；装载体
///   FUN_6f39df90（c2=VideoButton）读 {0,1,2}(分辨率)+5+0xb/0xc/0xe/0xf 滑条
///   +{6,7,8,0x15}。
/// - 态 4=Sound：写入守卫 FUN_6f3a5bc0（==4）写 {0x18..0x20}；装载体
///   FUN_6f39db40（c1=SoundButton）读 {0x17..0x21}。
/// - 态 5=Network：读侧装填派发有态 5 支（FUN_6f3ae2f0）；写侧重应用派发无态
///   5 支；装载体 FUN_6f39da70（c3=NetworkButton）=对局门 FUN_6f30e400+位测试
///   族（无偏好 id）——与 E-0167「EscMenu 选项面板=四 tab 含 Network（vs glue
///   三子页）」对合。
pub const ESC_OPTIONS_TAB_STATES: [(u32, &str, &str); 5] = [
    (
        1,
        "State1(形状级)",
        "非 tab 态（c4 Previous 态 1 支→FUN_6f3b1b10(0)）",
    ),
    (
        2,
        "Gameplay",
        "偏好集 {0x27..0x2b,0x3b(,0x2d)}：c0 装载/c5 写守卫/c9·c0xa apply 派发态 2 支",
    ),
    (
        3,
        "Video",
        "偏好集 {0,1,2,5,0xb,0xc,0xe,0xf,6,7,8,0x15}：c2 装载/c6 写守卫/apply 派发态 3 支",
    ),
    (
        4,
        "Sound",
        "偏好集 {0x17..0x21}：c1 装载/c7 写守卫/apply 派发态 4 支",
    ),
    (
        5,
        "Network",
        "读侧 apply 派发有支（FUN_6f3ae2f0）/写侧无支：c3 装载（对局门+位测试族）",
    ),
];

/// OptionsPanel 11 case 全表（E-0167 A2-5 × E-0192 事实③；case0..4=FDF 按钮
/// 名直映〔A2-3 evt 列〕，case5..0xa=tab 控件/回发域形状级）。
pub const ESC_OPTIONS_CASES: [CaseEntry; 11] = [
    fdf(0x00, "GameplayButton", 0x6f39_d810, Confidence::Definite,
        "Gameplay tab 装载（偏好读 {0x27,0x28,0x29,0x2a,0x2b,0x3b,0x3d}+滑条/位测试装填）"),
    fdf(0x01, "SoundButton", 0x6f39_db40, Confidence::Definite,
        "Sound tab 装载（偏好读 {0x17..0x21}+设备判定+六复选 vt+0x10c 装填）"),
    fdf(0x02, "VideoButton", 0x6f39_df90, Confidence::Definite,
        "Video tab 装载（分辨率 {0,1,2} 格式化+5+0xb/0xc/0xe/0xf 滑条+{6,7,8,0x15} 文本）"),
    fdf(0x03, "NetworkButton", 0x6f39_da70, Confidence::Mechanism,
        "对局门 FUN_6f30e400+位测试族×4（Network tab 装填；无偏好 id）"),
    fdf(0x04, "OptionsPreviousButton", 0x6f3a_5630, Confidence::Mechanism,
        "按 +0x168 态分流：态 1→FUN_6f3b1b10(0)；态 2..5→FUN_6f3b2180(1)；c9/c0xa apply 后共尾"),
    nonfdf(0x05, 0x6f3a_0e00, Confidence::Definite,
        "Gameplay 写守卫（态 ==2）：按 param+0xc 命中帧写偏好 {0x27..0x2b,0x3b}（控件帧 +0x190..+0x1ac 名未录）"),
    nonfdf(0x06, 0x6f3a_75d0, Confidence::Definite,
        "Video 写守卫（态 ==3）：写 {5,0xb,0xc,0xe,0xf}（控件帧 +0x1f8..+0x208 名未录）"),
    nonfdf(0x07, 0x6f3a_5bc0, Confidence::Definite,
        "Sound 写守卫（态 ==4）：写 {0x1a,0x1b,0x1c,0x1d,0x1e,0x1f,0x20,0x19,0x18}（控件帧 +0x1c4..+0x1f0 名未录）"),
    nonfdf(0x08, 0x6f3a_5020, Confidence::Partial,
        "位测试族×6（命中帧 +0x220/+0x224/+0x228 比对+0x20 位同步——控件名未录）"),
    nonfdf(0x09, 0x6f3a_5100, Confidence::Mechanism,
        "读侧 per-tab 装填派发（+0x168：2→FUN_6f3ae180/3→FUN_6f3ae450/4→FUN_6f3ae350/5→FUN_6f3ae2f0）+FUN_6f3a5630 尾"),
    nonfdf(0x0a, 0x6f39_f220, Confidence::Mechanism,
        "写侧 per-tab 重应用派发（2→FUN_6f38e650/3→FUN_6f38ed40/4→FUN_6f38e940）+FUN_6f3a5630 尾——Cancel=按缓存差异重应用（E-0127 同族定性）"),
];

/// 读侧 per-tab 装填族（c9 派发支；体未在库=形状级 VA 锚）。
pub const ESC_OPTIONS_APPLY_LOAD: [(u32, u32); 4] = [
    (2, 0x6f3a_e180),
    (3, 0x6f3a_e450),
    (4, 0x6f3a_e350),
    (5, 0x6f3a_e2f0),
];

/// 写侧 per-tab 重应用族（c0xa 派发支；FUN_6f38e650=E-0127 对局差异重应用
/// 7 项 {0x27,0x28,0x29,0x2a,0x2b,0x3b,0x2d} 全体在 e0032-prefs-callers.txt；
/// FUN_6f38ed40/6f38e940 体未在库=形状级）。
pub const ESC_OPTIONS_APPLY_WRITE: [(u32, u32); 3] =
    [(2, 0x6f38_e650), (3, 0x6f38_ed40), (4, 0x6f38_e940)];

/// SaveGamePanel 16 case 全表（E-0167 A2-5 × E-0192 事实④；case0..6=FDF 按钮
/// 名直映，case7..0xf 形状级）。
pub const ESC_SAVEGAME_CASES: [CaseEntry; 16] = [
    fdf(0x00, "SaveGameCancelButton/LoadGameCancelButton", 0x6f39_f270, Confidence::Definite,
        "模式 FUN_6f3b23a0(0)+退场（+0x578/+0x738 双门支）"),
    fdf(0x01, "SaveGameSaveButton", 0x6f3a_5a10, Confidence::Mechanism,
        "重命名弹窗 0x100（FUN_6f390640 门+Ordinal_578 格式化+SetText+模式 FUN_6f3b23a0(4)）"),
    fdf(0x02, "SaveGameDeleteButton", 0x6f39_ef30, Confidence::Mechanism,
        "覆盖确认弹窗 0x100（FUN_6f392cb0 门+模式 FUN_6f3b23a0(3)）"),
    fdf(0x03, "LoadGameLoadButton", 0x6f3a_4a10, Confidence::Partial,
        "FUN_6f392990（装载路，深层形状级）"),
    fdf(0x04, "OverwriteCancelButton/DeleteCancelButton", 0x6f39_f300, Confidence::Definite,
        "模式 FUN_6f3b23a0(1)+退场"),
    fdf(0x05, "OverwriteOverwriteButton", 0x6f3a_53a0, Confidence::Partial,
        "FUN_6f392bf0（覆盖执行，深层形状级）"),
    fdf(0x06, "DeleteDeleteButton", 0x6f39_f880, Confidence::Definite,
        "FUN_6f156530=DeleteFileA 删除存档实证+FUN_6f39f300"),
    nonfdf(0x07, 0x6f39_f510, Confidence::Mechanism,
        "存档覆盖路（FUN_6f30fa20 注销+this[3]==0x200 门+FUN_6f1bb0f0 CSaveGame 构造+FUN_6f22fb40+FUN_6f283320 0x200 形——E-0126 VR4≡LS3 孪生同族）"),
    nonfdf(0x08, 0x6f3a_0d10, Confidence::Definite,
        "断线路（FUN_6f30eda0+FUN_6f30f960+弹窗 0x100+FUN_6f29e8f0）"),
    nonfdf(0x09, 0x6f30_fa20, Confidence::Definite,
        "FUN_6f04efb0+FUN_6f3130a0（注销薄壳）"),
    nonfdf(0x0a, 0x6f39_2bf0, Confidence::Partial,
        "FUN_6f2528f0（形状级）"),
    nonfdf(0x0b, 0x6f39_3060, Confidence::Partial,
        "CGameUI+当前屏+FUN_6f3930b0（形状级）"),
    nonfdf(0x0c, 0x6f3a_5b20, Confidence::Mechanism,
        "FUN_6f292200 门+FUN_6f29bed0(1)/FUN_6f29be90(0x104)+FUN_6f0b0450+Ordinal_501→this+0x168（文件名写入）"),
    nonfdf(0x0d, 0x6f39_f920, Confidence::Definite,
        "尾调 c1/c3 对（0x6f3a5a10+0x6f3a4a10）"),
    nonfdf(0x0e, 0x6f3a_71b0, Confidence::Mechanism,
        "FUN_6f0b01b0(0xe,this,0/1) 前后包裹（evt 0xe 直发原语）"),
    nonfdf(0x0f, 0x6f09_cca0, Confidence::Definite,
        "空体（零块）"),
];

/// 按 case 号查对局内 ESC MainPanel 表项。
pub fn esc_main_case(code: u32) -> Option<CaseEntry> {
    ESC_MAIN_CASES.iter().copied().find(|c| c.code == code)
}

/// 按 case 号查对局内 ESC OptionsPanel 表项。
pub fn esc_options_case(code: u32) -> Option<CaseEntry> {
    ESC_OPTIONS_CASES.iter().copied().find(|c| c.code == code)
}

/// 按 case 号查对局内 ESC SaveGamePanel 表项。
pub fn esc_savegame_case(code: u32) -> Option<CaseEntry> {
    ESC_SAVEGAME_CASES.iter().copied().find(|c| c.code == code)
}

/// 按状态查 MainPanel 状态机行。
pub fn esc_main_state(state: u32) -> Option<(u32, u32, u32, u32, &'static str, &'static str)> {
    ESC_MAIN_STATES.iter().copied().find(|s| s.0 == state)
}

/// 按 tab 状态查 OptionsPanel 状态名行。
pub fn esc_options_tab_state(state: u32) -> Option<(u32, &'static str, &'static str)> {
    ESC_OPTIONS_TAB_STATES
        .iter()
        .copied()
        .find(|s| s.0 == state)
}
