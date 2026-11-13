//! 屏级 case 语义静态表第一刀（E-0144）：MainMenuFrame + OptionsMenu 两屏
//! 槽3 逐事件号处理器全表。
//!
//! 证据：E-0121（**主数据源**——第三路独立复验 633/633 + 机制增补；摘要
//! `evidence/summaries/e0114-screen-event-semantics.txt` A/B 节逐 case 行、
//! C 节闭环断言）、E-0114（MainMenu 34 case 首刀；其中 case0x19/case0xe/
//! case0x1e 三行按 E-0121 事实⑥勘误候选以复验版为准）、E-0120（Options
//! 24 case 首刀；事实③/case22 同勘误口径）、E-0102（[`super::events`]
//! 注册对/case 集跨表）、E-0063/E-0090（SetScreen 约定/调用点双锚/
//! [`super::builders`] 屏枚举）、E-0064（槽21 角色/SUSPEND 旗标）。
//!
//! 只做**静态表与机制常量**：case→handler VA→定性语义；运行时行为（分发/
//! 注册/SetScreen 执行）不实现。定性三档沿 E-0121 原文（【定】/【机制定】/
//! 【部分】），不升级不降级；体未投函数以 handler VA + 注记表达。
//!
//! 第十二面（E-0192/E-0167 消费）：对局内选项三 Panel（CEscMenuMainPanel/
//! OptionsPanel/SaveGamePanel）45 case 全表 + MainPanel `+0x168` 状态机
//! 逐态业务名域（FDF 实名）+ OptionsPanel 四 tab 状态名域（Gameplay/Video/
//! Sound/Network，偏好集对合）。见文末 `ESC_*` 常量族。

/// 槽3（事件分发器）体 VA。
pub const DISPATCH_MAIN_MENU: u32 = 0x6f2d_2410;
/// OptionsMenu 槽3 体 VA。
pub const DISPATCH_OPTIONS_MENU: u32 = 0x6f29_6850;
/// MainMenu 槽21（ESC/系统通道）体 VA。
pub const SLOT21_MAIN_MENU: u32 = 0x6f2d_78a0;
/// OptionsMenu 槽21 体 VA。
pub const SLOT21_OPTIONS_MENU: u32 = 0x6f29_7900;

/// 延迟切屏字段：MainMenu `this+0x250`（写=FUN_6f2e4470(N)，读=case 0x19 SetScreen）。
pub const DELAYED_SCREEN_FIELD_MAIN: u32 = 0x250;
/// 延迟切屏字段：Options `this+0x180`（写=OK 流 FUN_6f29b6b0(2)，读=case 0x16 SetScreen）。
pub const DELAYED_SCREEN_FIELD_OPTIONS: u32 = 0x180;
/// 延迟切屏写函数（守卫 +0x5d0==0；注销 4 类观察者；音频浮点 fire）。
pub const FN_DELAYED_SCREEN_WRITE: u32 = 0x6f2e_4470;
/// SetScreen 本体（E-0063 20 调用点定案；体未投——调用点锚）。
pub const FN_SETSCREEN: u32 = 0x6f2e_6520;
/// SetScreen 调用点双锚（E-0121 C③：MainMenu case0x19 / Options case0x16）。
pub const SETSCREEN_CALLSITE_MAIN_MENU: u32 = 0x6f2d_25ca;
pub const SETSCREEN_CALLSITE_OPTIONS_MENU: u32 = 0x6f29_698b;

/// SUSPEND 切屏挂起旗标（E-0063 同址 0x6fb662e8；MainMenu case0x1b/Options case0x10/0x14 置位）。
pub const SUSPEND_FLAG_VA: u32 = 0x6fb6_62e8;

/// 全局切屏请求（MainMenu case0x16 写 2=开始游戏装载路；FUN_6f2e2790 GlobalMemory 形态消费）。
pub const GLOBAL_SCREEN_REQUEST_VA: u32 = 0x6fb6_9028;

/// OK=应用（体 134B：偏好写读 FUN_6f29b260 + 音频应用 FUN_6f29b6b0）。
pub const OPTIONS_OK_HANDLER: u32 = 0x6f29_82c0;
/// Cancel=放弃并回读（体 2093B：重读存储偏好刷新 UI）——OK/Cancel 反转定案（E-0120 事实②）。
pub const OPTIONS_CANCEL_HANDLER: u32 = 0x6f29_5c20;

/// Options 偏好写集（case 6/7/8/9/0xb/0xc/0xe；复选 0x1a/0x1c/0x1e+滑值 0x1b/0x1d/5+三态 9/10）。
pub const OPTIONS_PREF_WRITE_SET: [u32; 8] = [0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 5, 9, 10];
/// Options Cancel 回滚集（FUN_6f023ed0 比较读 + FUN_6f023240 条件重读；9/10 挂偏好 8 比较支）。
pub const OPTIONS_PREF_ROLLBACK_SET: [u32; 14] =
    [0, 1, 2, 3, 5, 8, 9, 10, 0x15, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e];

/// case 来源（E-0121 A/B 节行内标注）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaseSource {
    /// FDF 注册对（控件名；与 [`super::events::SCREEN_EVENTS`] 注册集一致锚）。
    Fdf(&'static str),
    /// 体内直接原语调用（原语 VA）。
    Direct(u32),
    /// 非 FDF 通道（子帧/系统/事件链驱动；触发源遍历未做=E-0114 未决⑤）。
    NonFdf,
}

/// 定性分级（沿 E-0121 逐 case 标注，不升级不降级）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Confidence {
    /// 【定】。
    Definite,
    /// 【机制定】（机制闭合/业务名或 callee 体未投）。
    Mechanism,
    /// 【部分】（支路仅主干登记）。
    Partial,
}

/// 一条槽3 case 语义。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CaseEntry {
    /// case 号（=事件号；E-0101 载荷=case 号）。
    pub code: u32,
    pub source: CaseSource,
    /// 处理器首调 VA（0=inline 块）。
    pub handler_va: u32,
    pub confidence: Confidence,
    /// 语义摘要（E-0121 A/B 节行转录；勘误口径见各条注）。
    pub summary: &'static str,
}

const fn fdf(code: u32, name: &'static str, va: u32, c: Confidence, s: &'static str) -> CaseEntry {
    CaseEntry {
        code,
        source: CaseSource::Fdf(name),
        handler_va: va,
        confidence: c,
        summary: s,
    }
}

const fn direct(code: u32, prim: u32, va: u32, c: Confidence, s: &'static str) -> CaseEntry {
    CaseEntry {
        code,
        source: CaseSource::Direct(prim),
        handler_va: va,
        confidence: c,
        summary: s,
    }
}

const fn nonfdf(code: u32, va: u32, c: Confidence, s: &'static str) -> CaseEntry {
    CaseEntry {
        code,
        source: CaseSource::NonFdf,
        handler_va: va,
        confidence: c,
        summary: s,
    }
}

/// MainMenuFrame 槽3 34 case 全表（0..0x21；E-0121 A 节逐行转录）。
pub const MAIN_MENU_CASES: [CaseEntry; 34] = [
    fdf(0x00, "SinglePlayerButton", 0x6f2e_4470, Confidence::Definite,
        "延迟切屏 +0x250=4 SinglePlayerMenu（守卫 +0x5d0==0；注销 4 类观察者；case 0x19 消费 SetScreen）"),
    fdf(0x01, "BattleNetButton", 0x6f2c_8120, Confidence::Definite,
        "BN 连接初始化：BNET_CONNECT_INIT 串+注册链+SUSPEND|=1（后续 case 0x1b/0x1f 状态机驱动）"),
    direct(0x02, 0x6f0b_f020, 0x6f2d_ac00, Confidence::Mechanism,
        "与 case 0x12 共体（RealmSelectOK）：可见门+realm 模式进入/退出（+0x4a8 业务名未定）"),
    fdf(0x03, "LocalAreaNetworkButton", 0x6f2d_9110, Confidence::Definite,
        "LAN 面板事件通道观察者组注册（后续 case 0x1c kind==1 → 延迟切屏 8）"),
    fdf(0x04, "OptionsButton", 0x6f2e_4470, Confidence::Definite,
        "延迟切屏 +0x250=3 OptionsMenu"),
    fdf(0x05, "CreditsButton", 0x6f2c_dac0, Confidence::Definite,
        "Credits 屏：CreditsFile_V%d 版本串装载；失败弹窗 0x200"),
    nonfdf(0x06, 0x6f2d_8610, Confidence::Definite,
        "隐藏测试地图直载 Maps\\Test\\OrcVsOrc.w3m（无注册控制来源）；失败弹窗 0x200"),
    nonfdf(0x07, 0x6f2d_a7a0, Confidence::Definite,
        "打开覆盖层 A（+0x364/+0x368 对象+边框+子工厂+事件注册 8/9；业务名未定）"),
    nonfdf(0x08, 0x6f2d_a7f0, Confidence::Definite,
        "观看最近回放 Replay\\LastReplay.w3g（AUPLAYERDATA_Net 校验）+关覆盖层 A+注册观察者"),
    nonfdf(0x09, 0x6f2d_a7b0, Confidence::Definite,
        "关闭覆盖层 A（卸 +0x368/+0x364）"),
    nonfdf(0x0a, 0x6f2d_a7d0, Confidence::Definite,
        "关闭覆盖层 B（卸 +0x36c/+0x364）+this+0x358=1+注册观察者"),
    nonfdf(0x0b, 0x6f2d_a7c0, Confidence::Definite,
        "关闭覆盖层 B"),
    fdf(0x0c, "ExitButton", 0x6f05_7820, Confidence::Definite,
        "退出链：全局 sink 桶（DAT_6fbb8888 0xC 步进）+0xc 匹配退出分发"),
    nonfdf(0x0d, 0x6f2d_ae80, Confidence::Definite,
        "退出链第二入口（体仅 FUN_6f057820 一调）"),
    nonfdf(0x0e, 0x6f2c_6450, Confidence::Mechanism,
        "realm 确认链+媒体设备浮点查询 FUN_6f02a2f0+音频应用 0x1a（勘误：非偏好读；FUN_6f2c6450 体未投）"),
    nonfdf(0x0f, 0x6f2e_5ae0, Confidence::Definite,
        "对话框栈弹一（+0x4b4-1）；+0x4ac!=0 早退，否则落穿 case 0x1a"),
    nonfdf(0x10, 0x6f2a_f360, Confidence::Mechanism,
        "入场 thunk：+0x4a8=0+音频 0xe+FUN_6f2e9660(2,0,0,0)（业务名未定）"),
    nonfdf(0x11, 0x6f2f_1000, Confidence::Definite,
        "查询+格式化弹窗 0x200（FUN_6f29d730 按调用形状登记）"),
    fdf(0x12, "RealmSelectOKButton", 0x6f2d_ac00, Confidence::Mechanism,
        "RealmSelectOK（事件 18；与 case 2 共体 FUN_6f2dac00）"),
    fdf(0x13, "RealmSelectCancelButton", 0x6f2d_abd0, Confidence::Definite,
        "RealmSelectCancel：vt+0x14c 卸载+realm 模式退出 FUN_6f2ec560(0)"),
    nonfdf(0x14, 0x6f2c_bb40, Confidence::Partial,
        "注销(event+0x10)+kind==1 且 this+0xc==0x200 → 档案面调用（kind 其余值未逐句）"),
    nonfdf(0x15, 0x6f2d_3c80, Confidence::Definite,
        "注销×2+kind 分流：==1 注册；0/5/其他 弹窗 0x100+FUN_6f29e8f0"),
    nonfdf(0x16, 0x6f30_fa20, Confidence::Definite,
        "事件卸载+全局切屏请求 DAT_6fb69028=2+延迟切屏 +0x250=1 Loading（开始游戏装载路）"),
    nonfdf(0x17, 0x6f2a_f170, Confidence::Definite,
        "入场族（入场 id 0x19）"),
    nonfdf(0x18, 0x6f2f_1560, Confidence::Definite,
        "偏好应用路：CPreferencesWar3 单例读+声卡判定 FUN_6f339d80+硬件兼容提示弹窗 0x100+音频应用 0x1a"),
    nonfdf(0x19, 0x6f2b_46c0, Confidence::Definite,
        "延迟切屏消费点：+0x250==0xf→Battle.net Gateways 对话框链+bnserver-WAR3.ini 重载；!=1→SetScreen([edi+0x250])（勘误：E-0114「战役锚」实为延迟切屏消费）"),
    nonfdf(0x1a, 0x6f2b_46c0, Confidence::Definite,
        "关闭一个对话框（+0x4c4--）；case 0xf 落穿入此"),
    nonfdf(0x1b, 0x6f2c_c4d0, Confidence::Definite,
        "BN 连接状态机：BNET_CONNECT_DOWNLOAD/网关解析存+MessageBox+状态位（0xb/0x11/0x13 支路主干登记）"),
    nonfdf(0x1c, 0x6f2c_c960, Confidence::Definite,
        "注销+kind==1→延迟切屏 +0x250=8 LocalMultiplayerJoin；否则弹窗 0x200"),
    nonfdf(0x1d, 0x6f2d_d8d0, Confidence::Definite,
        "下载进度：(float)(event+0x18)*0.01 → FUN_6f2e8840"),
    nonfdf(0x1e, 0x6f2c_f190, Confidence::Definite,
        "状态文本/阶段切换：event+0x1c==1→FUN_6f2e5e00(2)；否则 (3)+FUN_6f2e5df0(v)（勘误：非分级门控；E-0132 事实B 同向互证）"),
    nonfdf(0x1f, 0x6f2c_ee20, Confidence::Definite,
        "BN 数据块接收：清状态位+memcpy→BN 对象 +0x2fc/+0x304（CMainMenu.cpp:0x8b5-0x8c0 断言）"),
    nonfdf(0x20, 0x6f2c_c8f0, Confidence::Definite,
        "BN 覆盖层关闭序：注销×4+unbind+对话框关闭（E-0064 槽21 栈尾≥2 同路）"),
    nonfdf(0x21, 0x6f2c_e350, Confidence::Definite,
        "资料片 relaunch：Warcraft III.exe/Frozen Throne.exe+War3.mpq/War3Patch.mpq/_med/_low 六件（返回 0x26→退出）"),
];

/// OptionsMenu 槽3 24 case 全表（0..0x18\\{5}；E-0121 B 节逐行转录）。
pub const OPTIONS_MENU_CASES: [CaseEntry; 24] = [
    fdf(0x00, "GameplayButton", 0x6f29_6cf0, Confidence::Definite,
        "子面板 tab 0：vt+0x10c(1)+FUN_6f29cb60(0)（tab 核心体未投）"),
    fdf(0x01, "VideoButton", 0x6f29_9420, Confidence::Definite,
        "子面板 tab 1（同 tab 核心）"),
    fdf(0x02, "SoundButton", 0x6f29_8870, Confidence::Definite,
        "子面板 tab 2（同 tab 核心）"),
    fdf(0x03, "OKButton", OPTIONS_OK_HANDLER, Confidence::Definite,
        "OK=应用：控件选择 vs 偏好逐项写回+偏好大清单 FUN_6f29b260+音频应用+FUN_6f29b6b0(2)（清 SUSPEND+延迟切屏 +0x180=2 MainMenu）"),
    fdf(0x04, "CancelButton", OPTIONS_CANCEL_HANDLER, Confidence::Definite,
        "Cancel=放弃并回读：偏好/档案表逐项与控件态比较→不同则 FUN_6f023240 重读+FUN_6f0e3290 刷新（slot21 ESC 同函数互证）"),
    direct(0x06, 0x6f0a_c5f0, 0x6f29_8240, Confidence::Definite,
        "设备族（0x400c0064 直发）：复选位→写偏好 0x1a+vt+0x10c(v)"),
    nonfdf(0x07, 0x6f29_8280, Confidence::Definite,
        "滑值 FUN_6f7712e0→写偏好 0x1b"),
    direct(0x08, 0x6f0a_c5f0, 0x6f29_86a0, Confidence::Definite,
        "设备族（直发）：复选位→写偏好 0x1c+vt+0x10c(v)"),
    nonfdf(0x09, 0x6f29_8700, Confidence::Definite,
        "滑值→写偏好 0x1d"),
    nonfdf(0x0a, 0x6f29_86e0, Confidence::Definite,
        "状态机启动位 +0x168=1（槽11 状态机同字段）"),
    direct(0x0b, 0x6f0a_c5f0, 0x6f29_5bf0, Confidence::Definite,
        "设备族（直发）：复选位→写偏好 0x1e"),
    nonfdf(0x0c, 0x6f29_6d00, Confidence::Definite,
        "滑值→写偏好 5"),
    nonfdf(0x0d, 0x6f29_8630, Confidence::Partial,
        "档案应用/错误提示（档案表操作体未投）"),
    nonfdf(0x0e, 0x6f29_8fe0, Confidence::Definite,
        "三态(0/1/2)→写偏好 {9=1,10=0x10}/{9=0,10=0}/{9=0,10=0x20}"),
    nonfdf(0x0f, 0x6f28_c790, Confidence::Definite,
        "关闭侧音频 0x12+入场"),
    nonfdf(0x10, 0, Confidence::Definite,
        "inline：SUSPEND|=1（与 case 0x14 共体）"),
    nonfdf(0x11, 0x6f7c_0e00, Confidence::Mechanism,
        "控制集链逐节点可见态+子链置标志+音频应用 0x10"),
    nonfdf(0x12, 0x6f28_c790, Confidence::Definite,
        "开启侧音频 0x11+入场"),
    nonfdf(0x13, 0x6f28_c700, Confidence::Definite,
        "入场（id 0x16；+0x16c!=3 分支）"),
    nonfdf(0x14, 0, Confidence::Definite,
        "inline：SUSPEND|=1（与 case 0x10 共体）"),
    nonfdf(0x15, 0x6f02_a2f0, Confidence::Definite,
        "媒体设备浮点查询+音频应用 0x14 变体（asm 0x296931-0x29694e 实锚；MainMenu 0x1a 对照）"),
    nonfdf(0x16, FN_SETSCREEN, Confidence::Definite,
        "SUSPEND|=1+SetScreen([esi+0x180])（asm 0x29697c-0x29698b 实锚；勘误：E-0120「子 framedef 装载族」实为延迟切屏读点）"),
    nonfdf(0x17, 0x6f29_60d0, Confidence::Definite,
        "选中档案存 +0x1ec（FUN_6f292240 体未投）"),
    nonfdf(0x18, 0x6f29_6100, Confidence::Definite,
        "档案应用（FUN_6f29bdd0/292240 体未投）"),
];

/// 落穿对（from→to；E-0114/E-0121 分发结构）。
///
/// MainMenu：case2→0x12 空块直落（同 handler 共体）；case0xf→0x1a 条件落穿
/// （this+0x4ac==0 时）。Options：case0x10→0x11 空块直落。
pub const FALLTHROUGH_MAIN_MENU: [(u32, u32); 2] = [(2, 0x12), (0x0f, 0x1a)];
pub const FALLTHROUGH_OPTIONS_MENU: [(u32, u32); 1] = [(0x10, 0x11)];

/// 延迟切屏写值 → 屏枚举（E-0008c/E-0090；与 [`super::builders::BUILDERS`] 跨表）。
///
/// 写点：case0/case4/案0x16/案0x1c（FUN_6f2e4470 实参）、OK 流（FUN_6f29b6b0(2)）。
pub const DELAYED_SCREEN_TARGETS: [(u32, u8, &str); 5] = [
    (1, 1, "Loading"),
    (2, 2, "MainMenuFrame"),
    (3, 3, "OptionsMenu"),
    (4, 4, "SinglePlayerMenu"),
    (8, 8, "LocalMultiplayerJoin"),
];

/// MainMenu 槽21 分流（对话框栈 +0x4b4/+0x4b8 尾值；E-0121 A 节尾）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MainMenuSlot21Route {
    /// +0x5d8 realm 态 → relaunch（=case 0x21 同函数 FUN_6f2ce350）。
    RealmRelaunch,
    /// 栈空（尾值 0）→ 退出（=case 0x0c 同函数 FUN_6f057820）。
    Exit,
    /// 尾值 1 → RealmSelectCancel（=case 0x13 同函数 FUN_6f2dabd0）。
    RealmCancel,
    /// 尾值 ≥2 → BN 覆盖层关闭序（=case 0x20 同函数 FUN_6f2cc8f0）。
    BnClose,
}

impl MainMenuSlot21Route {
    /// 分流目标函数 VA（与槽3 case 的共享动作互证，E-0121 事实③）。
    pub fn shared_handler_va(self) -> u32 {
        match self {
            MainMenuSlot21Route::RealmRelaunch => 0x6f2c_e350,
            MainMenuSlot21Route::Exit => 0x6f05_7820,
            MainMenuSlot21Route::RealmCancel => 0x6f2d_abd0,
            MainMenuSlot21Route::BnClose => 0x6f2c_c8f0,
        }
    }
}

/// Options 槽21（ESC）：param+0x10==0x200 门 → 点击音 FUN_6f33b500 +
/// FUN_6f295c20（=case 4 CancelButton 同函数；E-0121 B 节尾）。
pub const OPTIONS_SLOT21_CANCEL_HANDLER: u32 = OPTIONS_CANCEL_HANDLER;
/// 槽21 点击音（FUN_6f33b500；E-0129 查找链环1）。
pub const FN_CLICK_SOUND: u32 = 0x6f33_b500;

/// 按 case 号查 MainMenu 表项。
pub fn main_menu_case(code: u32) -> Option<CaseEntry> {
    MAIN_MENU_CASES.iter().copied().find(|c| c.code == code)
}

/// 按 case 号查 Options 表项。
pub fn options_menu_case(code: u32) -> Option<CaseEntry> {
    OPTIONS_MENU_CASES.iter().copied().find(|c| c.code == code)
}

/// Options 写集 ⊆ 回滚集（E-0121 C② 探针断言的产品面复现）。
pub fn write_set_subset_of_rollback() -> bool {
    OPTIONS_PREF_WRITE_SET
        .iter()
        .all(|w| OPTIONS_PREF_ROLLBACK_SET.contains(w))
}

// ---------------------------------------------------------------------------
// CSinglePlayerMenu 槽3 27 case（E-0148；主契约 E-0122 + 摘要 e0122-sp-cases.txt）
// ---------------------------------------------------------------------------

/// CSinglePlayerMenu 槽3（事件分发器）体 VA（E-0064 e64b）。
pub const DISPATCH_SINGLE_PLAYER: u32 = 0x6f2d_2a80;

/// 五模式入口 `FUN_6f2e4580(模式id)`：子屏清 FUN_6f2b3160 + `this+0x2c0=id` +
/// `this+0x2c4` 门 + 音频 tag0x11 + `FUN_6f2ec6b0(0,0)`——**与 E-0064 槽30 全局
/// 入场 id 表为两套独立编号（本屏内部模式 id）**（E-0122 事实②）。
pub const FN_MODE_SELECT: u32 = 0x6f2e_4580;
/// 模式 id 存放字段（`this+0x2c0`）。
pub const MODE_ID_FIELD: u32 = 0x2c0;
/// 模式门字段（`this+0x2c4`；case0x5 门控 `==0 → FUN_6f2ec620(1)`）。
pub const MODE_GATE_FIELD: u32 = 0x2c4;

/// 模式应用/入场分流 `FUN_6f2ec620`（E-0064 槽30「分流」体级定案，E-0122 事实③）：
/// param≠`this+0x2c4` → FUN_6f2b3160 清屏；param≠0 → FUN_6f2af430(1,0) 入场；
/// param==0 → 音频 tag0x10。
pub const FN_MODE_APPLY: u32 = 0x6f2e_c620;
/// 模式通知 `FUN_6f2ec6b0`（(0,0) 模式选择路 / (1,1) 档案添加成功路）。
pub const FN_MODE_NOTIFY: u32 = 0x6f2e_c6b0;

/// 五模式按钮→内部模式 id（E-0122 事实②；Cancel 携 id 2 且先发点击音）。
pub const MODE_IDS: [(u32, u32, &str); 6] = [
    (0x00, 7, "CampaignButton"),
    (0x01, 0xe, "LoadSavedButton"),
    (0x02, 0xd, "ViewReplayButton"),
    (0x03, 5, "SkirmishButton"),
    (0x04, 6, "CustomCampaignButton"),
    (0x06, 2, "CancelButton"),
];

/// case0x9 与 case0xd 共块对（LAB_6f2d2dec；可见位测 FUN_6f0be360(1)→FUN_6f2ec620(0)）。
pub const SHARED_BLOCK_SELECT: (u32, u32) = (0x09, 0x0d);

/// 档案添加 `FUN_6f2c7060`（Ordinal_506 上限判定：0→POPUP 0x200+FUN_6f29e8f0(0x1c)；
/// 成功→profile 系 FUN_6f214220/…+FUN_6f2ec6b0(1,1)；E-0060/E-0026 互证）。
pub const PROFILE_ADD_HANDLER: u32 = 0x6f2c_7060;
/// 档案删除确认 `FUN_6f2cdf80`（选中档 FUN_6f291d50→POPUP 0x200+Ordinal_578 构串+
/// FUN_6f29e8f0(0xe)）。
pub const PROFILE_DELETE_HANDLER: u32 = 0x6f2c_df80;

/// CSinglePlayerMenu 槽3 27 case 全表（0x0..0x1c 缺 0xf/0x13；E-0122 摘要逐行转录。
/// 口径澄清：摘要行 `case 15/19` 为十六进制 0x15/0x19；详情档「无 15/19」为十进制
/// 口径=缺 0xf/0x13——与 E-0102 Known 集一致）。
pub const SINGLE_PLAYER_MENU_CASES: [CaseEntry; 27] = [
    fdf(0x00, "CampaignButton", FN_MODE_SELECT, Confidence::Definite,
        "模式选择 id=0x7（Campaign）：子屏清+this+0x2c0=id+音频 tag0x11+FUN_6f2ec6b0(0,0)"),
    fdf(0x01, "LoadSavedButton", FN_MODE_SELECT, Confidence::Definite,
        "模式选择 id=0xe（LoadSaved）"),
    fdf(0x02, "ViewReplayButton", FN_MODE_SELECT, Confidence::Definite,
        "模式选择 id=0xd（ViewReplay）"),
    fdf(0x03, "SkirmishButton", FN_MODE_SELECT, Confidence::Definite,
        "模式选择 id=0x5（Skirmish）"),
    fdf(0x04, "CustomCampaignButton", FN_MODE_SELECT, Confidence::Definite,
        "模式选择 id=0x6（CustomCampaign）"),
    nonfdf(0x05, 0, Confidence::Definite,
        "inline 门控：this+0x2c4==0 → FUN_6f2ec620(1)；否则落 case 9"),
    fdf(0x06, "CancelButton", FN_CLICK_SOUND, Confidence::Definite,
        "点击音（E-0029 锚）+FUN_6f2e4580(2)（Cancel 携 id 0x2）"),
    fdf(0x07, "AddProfileButton", PROFILE_ADD_HANDLER, Confidence::Definite,
        "添加档案：Ordinal_506 上限判定→POPUP 0x200+FUN_6f29e8f0(0x1c)；成功→profile 系+FUN_6f2ec6b0(1,1)"),
    fdf(0x08, "DeleteProfileButton", PROFILE_DELETE_HANDLER, Confidence::Definite,
        "删除档案确认：选中档→POPUP 0x200+Ordinal_578 构串+FUN_6f29e8f0(0xe)"),
    fdf(0x09, "SelectProfileButton", 0x6f2d_b400, Confidence::Definite,
        "与 case 0xd 共块（LAB_6f2d2dec）：可见位测 FUN_6f0be360(1)→FUN_6f2ec620(0)（模式回退）"),
    nonfdf(0x0a, FN_CLICK_SOUND, Confidence::Definite,
        "点击音+FUN_6f2c7060 成功→FUN_6f2ec620(0)（继续战役进度路，E-0064 槽30 锚）"),
    nonfdf(0x0b, 0x6f2d_d2c0, Confidence::Definite,
        "Skirmish 装备链（FUN_6f214220/6f222d80+FUN_6f0aedf0）"),
    nonfdf(0x0c, 0x6f2d_c060, Confidence::Definite,
        "ViewReplay 装备链（FUN_6f214220/229930/291d50+FUN_6f2e8d20）"),
    nonfdf(0x0d, 0x6f2d_b400, Confidence::Definite,
        "与 case 9 共块（case 0x5 条件 goto 同点）"),
    nonfdf(0x0e, 0x6f2c_df10, Confidence::Definite,
        "LoadSaved 装载链（FUN_6f20d830/6f20fc20/6f214220——E-0064 槽30 锚+FUN_6f291d50+FUN_6f2dd2c0+FUN_6f2de470+FUN_6f2ec6b0）"),
    nonfdf(0x10, 0x6f2a_f430, Confidence::Definite,
        "入场 thunk 变体 0（FUN_6f2af430(0,0)+vt+0xd0(this+0x278)）"),
    nonfdf(0x11, 0x6f2a_f430, Confidence::Definite,
        "入场 thunk 变体 1（FUN_6f2af430(0,1)）"),
    nonfdf(0x12, 0x6f09_ca50, Confidence::Definite,
        "焦点音频族：FUN_6f09ca50+vt+0xd4(this+0x278)+FUN_6f09cca0(1,0,0)+音频 tag0x1b"),
    nonfdf(0x14, 0x6f2d_94a0, Confidence::Definite,
        "入场 thunk 族（FUN_6f2e9660）"),
    nonfdf(0x15, 0x6f2c_8e30, Confidence::Definite,
        "入场 thunk 族"),
    nonfdf(0x16, 0x6f2c_8d60, Confidence::Definite,
        "入场 thunk 族"),
    nonfdf(0x17, 0x6f09_ca50, Confidence::Definite,
        "音频应用：FUN_6f09ca50+vt+0xd4(this+0x290)+偏好读+音频 tag0x1b"),
    nonfdf(0x18, 0x6f09_ca50, Confidence::Definite,
        "音频应用（同 0x17，this+0x2b8 对象）"),
    nonfdf(0x19, 0x6f09_ca50, Confidence::Definite,
        "音频应用双发：双 FUN_6f09ca50+两对象 vt+0xd4+双音频 tag0x1b"),
    nonfdf(0x1a, FN_SETSCREEN, Confidence::Definite,
        "离场旗标 _DAT_6fb662e8|=1 + SetScreen——E-0120 Options case20/22 同一全局（跨屏统一退出门控）"),
    nonfdf(0x1b, 0x6f2b_4700, Confidence::Definite,
        "屏重载（FUN_6f09c700 FDF 基 loader 递归+FUN_6f7c0e00）——profile 变更后重建"),
    nonfdf(0x1c, 0x6f09_cca0, Confidence::Definite,
        "焦点音频族（FUN_6f09cca0(1,0,0)；E-0064 Skirmish 节流同族）"),
];

/// 按 case 号查 SinglePlayerMenu 表项。
pub fn single_player_case(code: u32) -> Option<CaseEntry> {
    SINGLE_PLAYER_MENU_CASES
        .iter()
        .copied()
        .find(|c| c.code == code)
}

// ---------------------------------------------------------------------------
// 对战与战役四屏槽3 51 case（E-0123；主契约 e0123.md + 摘要
// evidence/summaries/e0123-four-screens.txt；屏级语义第四~七屏）
// ---------------------------------------------------------------------------

/// Skirmish 槽3（事件分发器）体 VA（E-0064 e64a；=events.rs 屏 5 slot3_va）。
pub const DISPATCH_SKIRMISH: u32 = 0x6f2d_2ec0;
/// CampaignMenu 槽3 体 VA（屏 7）。
pub const DISPATCH_CAMPAIGN: u32 = 0x6f2d_1770;
/// CustomCampaignMenu 槽3 体 VA（屏 6）。
pub const DISPATCH_CUSTOM_CAMPAIGN: u32 = 0x6f2d_19e0;
/// LocalMultiplayerCreate（LMCreate）槽3 体 VA（屏 9）。
pub const DISPATCH_LM_CREATE: u32 = 0x6f2d_1f40;

/// 游戏模式全局 `DAT_6fb69028` 三写点三值（E-0123 事实①；屏名, case, 值；
/// 三点均配对 FUN_6f30fa20 卸载+装载准备）。同址 = E-0144
/// [`GLOBAL_SCREEN_REQUEST_VA`]（MainMenu case0x16 写 2 即本表第一行）。
/// E-0126 追加第四写点族（VR case6/LS case5=4、SS 退场 0x11 哨兵）归 E-0126 刀。
pub const GAME_MODE_WRITE_POINTS: [(&str, u32, u32); 3] = [
    ("MainMenu", 0x16, 2),
    ("Campaign", 0x10, 7),
    ("CustomCampaign", 0x05, 4),
];

/// 离场旗标分档（E-0123 事实②；旗标 = E-0144 [`SUSPEND_FLAG_VA`] 同址
/// `0x6fb662e8`）。轻退场 `|=1`（配对 FUN_6f29b820 重建或 FUN_6f2e6520）vs
/// 全清 `|=0xffff`（配对模式写装载准备）。仅登记事实②明断言的 8 项；
/// 各 case 行内另有 |=1 携带（如 Skirmish case3）按摘要行原文转录。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeaveKind {
    /// `|=1` 轻退场。
    Light,
    /// `|=0xffff` 全清。
    FullClear,
}

/// 四屏离场旗标 case 集（E-0123 事实②逐项）。
pub const LEAVE_FLAG_CASES: [(&str, u32, LeaveKind); 8] = [
    ("Skirmish", 0x01, LeaveKind::Light),
    ("LMCreate", 0x07, LeaveKind::Light),
    ("LMCreate", 0x0a, LeaveKind::Light),
    ("LMCreate", 0x0d, LeaveKind::Light),
    ("CustomCampaign", 0x06, LeaveKind::Light),
    ("CustomCampaign", 0x09, LeaveKind::Light),
    ("Campaign", 0x10, LeaveKind::FullClear),
    ("Campaign", 0x14, LeaveKind::FullClear),
];

/// Campaign case8 难度分支门体（`FUN_6f339cc0()==0` 才走分支；else 音频 tag8）。
pub const CAMPAIGN_DIFFICULTY_GATE: u32 = 0x6f33_9cc0;
/// 难度来源字段：`*(this+0x3f4)+0x48`（E-0147 同字段族消费链定案=cinematic
/// 请求对象 +0x48 mode；本表按 E-0123 原文「难度分支」措辞，不升级）。
pub const CAMPAIGN_DIFFICULTY_FIELD: u32 = 0x3f4;
/// 难度值在请求对象内的偏移（`+0x48`）。
pub const CAMPAIGN_DIFFICULTY_MODE_OFFSET: u32 = 0x48;
/// 难度分支三分支（值→分支体 VA；3 支另串 6f2a1ec0(0x104)+6f2a2130）。
pub const CAMPAIGN_DIFFICULTY_BRANCHES: [(u32, u32); 3] =
    [(1, 0x6f2a_fa40), (3, 0x6f2a_2010), (4, 0x6f2e_c4e0)];

/// 战役场景装载体（6768B；串 Mission%d/OpenCinematic/Background/
/// BackgroundFogStyle；case0x13 `==0` 门，else 音频 tag0x13）。
pub const FN_CAMPAIGN_MISSION_LOAD: u32 = 0x6f2c_e650;
/// 地图认证图标族（6273B；串 Icon-Map-Blizzard.blp/Icon-Map-Authenticated.blp；
/// CustomCampaign case2 地图选择列表）。
pub const FN_MAP_ICON_FAMILY: u32 = 0x6f2d_b540;
/// 教程完成标记写体（Campaign case1 `FUN_6f22bcf0(1)` 写串 TutorialCleared）。
pub const FN_TUTORIAL_CLEARED_WRITE: u32 = 0x6f22_bcf0;
/// 教程/战役旗（Campaign case0 装载分叉与 case0x15 切屏参数来源）。
pub const TUTORIAL_FLAG_VA: u32 = 0x6fb_e5388;

/// Skirmish AdvancedOptions 按钮（76B 轻量体；委托目标未展开=E-0123 未决⑤）。
pub const FN_ADV_OPTIONS_SKIRMISH: u32 = 0x6f2c_7160;
/// Skirmish MapInfo 按钮（76B 轻量体；同未决⑤）。
pub const FN_MAP_INFO_SKIRMISH: u32 = 0x6f2d_9540;
/// LMCreate AdvancedOptions 按钮（76B 轻量体；同未决⑤）。
pub const FN_ADV_OPTIONS_LM: u32 = 0x6f2c_7150;
/// LMCreate MapInfo 按钮（76B 轻量体；同未决⑤）。
pub const FN_MAP_INFO_LM: u32 = 0x6f2d_9530;

/// 弹窗+注销+注册 647B 孪生对（Campaign case0xf ≡ CustomCampaign case4）。
pub const TWIN_POPUP_UNREGISTER: (u32, u32) = (0x6f2d_39b0, 0x6f2d_3aa0);
/// 透传族孪生对（Campaign case0xe `FUN_6f2cb1e0` ≡ CustomCampaign case3
/// `FUN_6f2cb500`；Options case3=FUN_6f2cb500 同体对照）。
pub const TWIN_PASSTHROUGH: (u32, u32) = (0x6f2c_b1e0, 0x6f2c_b500);
/// 轻退场+重建共形对（Skirmish case1 ≡ LMCreate case7，同 handler FUN_6f29b820）。
pub const FN_LEAVE_REBUILD: u32 = 0x6f29_b820;
/// 控制集操作+轻退场共形对（Skirmish case6 ≡ LMCreate case0xd，同 FUN_6f7c0e00(1)）。
pub const FN_CONTROLSET_LEAVE: u32 = 0x6f7c_0e00;

/// Skirmish 槽3 15 case 全表（0x0..0xe；E-0123 摘要逐行转录）。
pub const SKIRMISH_CASES: [CaseEntry; 15] = [
    nonfdf(
        0x00,
        0,
        Confidence::Definite,
        "入场 thunk 族：vt+0xd0+FUN_6f2af1c0",
    ),
    nonfdf(
        0x01,
        FN_LEAVE_REBUILD,
        Confidence::Definite,
        "轻退场 |=1+FUN_6f29b820 重建+焦点音频（E-0064 case1 退场序描述对合）",
    ),
    nonfdf(
        0x02,
        0,
        Confidence::Definite,
        "音频应用：vt+0xd4+音频 tag1（inline，无具名直调体）",
    ),
    nonfdf(
        0x03,
        FN_SETSCREEN,
        Confidence::Definite,
        "退场路（this+0x9c!=1 门控 SetScreen）：|=1+FUN_6f2e6520+FUN_6f30ecd0",
    ),
    nonfdf(
        0x04,
        0x6f09_ca50,
        Confidence::Definite,
        "音频应用：FUN_6f09ca50(this+0x10e 对象)+vt+0xd4+音频 tag6",
    ),
    nonfdf(
        0x05,
        0x6f2a_f6d0,
        Confidence::Definite,
        "入场 thunk 变体 FUN_6f2af6d0(1)",
    ),
    nonfdf(
        0x06,
        FN_CONTROLSET_LEAVE,
        Confidence::Definite,
        "控制集操作 FUN_6f7c0e00(1)+|=1 轻退场",
    ),
    nonfdf(
        0x07,
        0x6f2a_f6d0,
        Confidence::Definite,
        "入场 thunk 变体 FUN_6f2af6d0(0)（vt+0xd0(this+0x10f)）",
    ),
    nonfdf(
        0x08,
        0x6f2d_9970,
        Confidence::Partial,
        "体 499B，语义未开（E-0123 摘要仅大小注记）",
    ),
    fdf(
        0x09,
        "AdvancedOptionsButton",
        FN_ADV_OPTIONS_SKIRMISH,
        Confidence::Definite,
        "AdvancedOptions 子页族（76B 轻量；委托目标未展开=未决⑤）",
    ),
    fdf(
        0x0a,
        "MapInfoButton",
        FN_MAP_INFO_SKIRMISH,
        Confidence::Definite,
        "MapInfo 族（76B 轻量；委托目标未展开=未决⑤）",
    ),
    fdf(
        0x0b,
        "PlayGameButton",
        0x6f2d_a110,
        Confidence::Definite,
        "Play=开始游戏（弹窗+装备链 1153B——地图/装载确认路）",
    ),
    fdf(
        0x0c,
        "CancelButton",
        0x6f2c_8cd0,
        Confidence::Definite,
        "Cancel（249B）",
    ),
    nonfdf(0x0d, 0x6f2c_c4b0, Confidence::Definite, "透传（param_1）"),
    nonfdf(0x0e, 0x6f2d_4200, Confidence::Definite, "透传（param_1）"),
];

/// CampaignMenu 槽3 11 case 全表（{0,1,2,8,0xe,0xf,0x10,0x11,0x13,0x14,0x15}；
/// E-0123 摘要逐行转录；E-0102 Known 集同口径）。
pub const CAMPAIGN_CASES: [CaseEntry; 11] = [
    fdf(0x00, "BackButton", 0, Confidence::Definite,
        "inline 装载分叉：DAT_6fbe5388 教程/战役旗→FUN_6f2ec5e0 / FUN_6f2ebb80（0x40c 分叉）"),
    nonfdf(0x01, 0x6f21_4220, Confidence::Definite,
        "教程完成：param+0x10==1→FUN_6f214220(1)+FUN_6f209810+FUN_6f22bcf0(1) 写串 TutorialCleared+FUN_6f2ec4b0"),
    nonfdf(0x02, 0x6f2d_62a0, Confidence::Definite,
        "点击音+弹窗+装备链+FUN_6f771125"),
    nonfdf(0x08, CAMPAIGN_DIFFICULTY_GATE, Confidence::Definite,
        "难度分支：FUN_6f339cc0==0 门→*(this+0x3f4)+0x48∈{1→FUN_6f2afa40, 3→FUN_6f2a2010(0x104)+6f2a1ec0(0x104)+6f2a2130, 4→FUN_6f2ec4e0}；else 音频 tag8"),
    nonfdf(0x0e, TWIN_PASSTHROUGH.0, Confidence::Definite,
        "透传（param_1；Options case3 FUN_6f2cb500 同族对照）"),
    nonfdf(0x0f, TWIN_POPUP_UNREGISTER.0, Confidence::Definite,
        "弹窗+注销+注册（647B；CustomCampaign case4 FUN_6f2d3aa0 孪生）"),
    nonfdf(0x10, 0x6f30_fa20, Confidence::Definite,
        "装载准备：FUN_6f30fa20 卸载+this+0x174=1+FUN_6f7c0c20(0)+FUN_6f09dd80+|=0xffff 全清+DAT_6fb69028=7"),
    nonfdf(0x11, 0x6f2b_4b50, Confidence::Definite,
        "战役对象操作（this+0x3d8 实参）"),
    nonfdf(0x13, FN_CAMPAIGN_MISSION_LOAD, Confidence::Definite,
        "战役场景装载（6768B Mission%d/OpenCinematic）==0 门；else 音频 tag0x13"),
    nonfdf(0x14, 0, Confidence::Definite,
        "全清旗标 |=0xffff（inline，无直调体）"),
    nonfdf(0x15, 0x6f2e_4170, Confidence::Definite,
        "切屏 FUN_6f2e4170（参数=(教程旗!=0)*2+4）"),
];

/// CustomCampaignMenu 槽3 10 case 全表（0x0..0x9；E-0123 摘要逐行转录）。
pub const CUSTOM_CAMPAIGN_CASES: [CaseEntry; 10] = [
    fdf(
        0x00,
        "OKButton",
        0x6f2d_9fd0,
        Confidence::Definite,
        "OK=自定义战役列表装载（弹窗+装备链 1153B，FUN_6f214220 系）",
    ),
    fdf(
        0x01,
        "CancelButton",
        0x6f1c_b4e0,
        Confidence::Definite,
        "Cancel：FUN_6f1cb4e0+音频 tag4+FUN_6f2e41c0(4) 切屏",
    ),
    nonfdf(
        0x02,
        FN_MAP_ICON_FAMILY,
        Confidence::Definite,
        "地图选择列表（6273B；Icon-Map-Blizzard/Icon-Map-Authenticated.blp 认证图标）",
    ),
    nonfdf(
        0x03,
        TWIN_PASSTHROUGH.1,
        Confidence::Definite,
        "透传（param_1；Campaign case0xe FUN_6f2cb1e0 孪生）",
    ),
    nonfdf(
        0x04,
        TWIN_POPUP_UNREGISTER.1,
        Confidence::Definite,
        "弹窗+注销+注册（647B；Cancel 处理；Campaign case0xf 孪生）",
    ),
    nonfdf(
        0x05,
        0x6f30_fa20,
        Confidence::Definite,
        "装载准备：FUN_6f30fa20 卸载+this[0x6d]=1+FUN_6f7c0c20(0)+FUN_6f09dd80+|=1+DAT_6fb69028=4",
    ),
    nonfdf(
        0x06,
        0x6f09_cca0,
        Confidence::Definite,
        "轻退场 |=1+焦点音频 FUN_6f09cca0(1,0,0)",
    ),
    nonfdf(0x07, 0x6f2a_f050, Confidence::Definite, "入场 thunk"),
    nonfdf(
        0x08,
        0x6f32_22b0,
        Confidence::Definite,
        "音频应用：vt+0xd4+FUN_6f3222b0(tag 6)（inline 形，tag 播放体）",
    ),
    nonfdf(
        0x09,
        FN_SETSCREEN,
        Confidence::Definite,
        "退场路 |=1+FUN_6f2e6520",
    ),
];

/// LocalMultiplayerCreate 槽3 15 case 全表（0x0..0xe；E-0123 摘要逐行转录）。
pub const LM_CREATE_CASES: [CaseEntry; 15] = [
    fdf(
        0x00,
        "PlayButton",
        0x6f2c_d000,
        Confidence::Definite,
        "Play=创建游戏主路（2178B：弹窗+注册 thunk+偏好）",
    ),
    fdf(
        0x01,
        "CancelButton",
        0x6f2e_42f0,
        Confidence::Definite,
        "Cancel 路：FUN_6f2e42f0(8)（音频应用 tag8 族 474B）",
    ),
    fdf(
        0x02,
        "AdvancedOptionsButton",
        FN_ADV_OPTIONS_LM,
        Confidence::Definite,
        "AdvancedOptions（76B 轻量；委托目标未展开=未决⑤）",
    ),
    fdf(
        0x03,
        "MapInfoButton",
        FN_MAP_INFO_LM,
        Confidence::Definite,
        "MapInfo（76B 轻量；委托目标未展开=未决⑤）",
    ),
    nonfdf(0x04, 0x6f2e_6440, Confidence::Definite, "弹窗（219B）"),
    nonfdf(
        0x05,
        0x6f2d_bcc0,
        Confidence::Partial,
        "体 222B，语义未开（E-0123 摘要仅大小注记）",
    ),
    nonfdf(
        0x06,
        0x6f2d_4040,
        Confidence::Definite,
        "弹窗+注销（525B；Cancel 弹窗族）",
    ),
    nonfdf(
        0x07,
        FN_LEAVE_REBUILD,
        Confidence::Definite,
        "轻退场 |=1+FUN_6f29b820 重建+焦点音频（与 Skirmish case1 共形同 handler）",
    ),
    nonfdf(0x08, 0x6f2a_f0e0, Confidence::Definite, "入场 thunk"),
    nonfdf(
        0x09,
        0x6f32_22b0,
        Confidence::Definite,
        "音频应用：vt+0xd4+FUN_6f3222b0(tag 7)（inline 形，tag 播放体）",
    ),
    nonfdf(
        0x0a,
        FN_SETSCREEN,
        Confidence::Definite,
        "退场路 |=1+FUN_6f2e6520",
    ),
    nonfdf(
        0x0b,
        0x6f09_ca50,
        Confidence::Definite,
        "音频应用：FUN_6f09ca50+vt+0xd4(this+0x83 对象)+音频 tag0xd",
    ),
    nonfdf(
        0x0c,
        0x6f2a_f5f0,
        Confidence::Definite,
        "入场 thunk 变体 1：FUN_6f2af5f0(1)",
    ),
    nonfdf(
        0x0d,
        FN_CONTROLSET_LEAVE,
        Confidence::Definite,
        "控制集操作 FUN_6f7c0e00(1)+|=1 轻退场（与 Skirmish case6 同 handler）",
    ),
    nonfdf(
        0x0e,
        0x6f2a_f5f0,
        Confidence::Definite,
        "入场 thunk 变体 0：vt+0xd0(this+0x84)+FUN_6f2af5f0(0)",
    ),
];

/// 按 case 号查 Skirmish 表项。
pub fn skirmish_case(code: u32) -> Option<CaseEntry> {
    SKIRMISH_CASES.iter().copied().find(|c| c.code == code)
}

/// 按 case 号查 CampaignMenu 表项。
pub fn campaign_case(code: u32) -> Option<CaseEntry> {
    CAMPAIGN_CASES.iter().copied().find(|c| c.code == code)
}

/// 按 case 号查 CustomCampaignMenu 表项。
pub fn custom_campaign_case(code: u32) -> Option<CaseEntry> {
    CUSTOM_CAMPAIGN_CASES
        .iter()
        .copied()
        .find(|c| c.code == code)
}

/// 按 case 号查 LocalMultiplayerCreate 表项。
pub fn lm_create_case(code: u32) -> Option<CaseEntry> {
    LM_CREATE_CASES.iter().copied().find(|c| c.code == code)
}

// ---------------------------------------------------------------------------
// LMJoin + GameChatroom 两屏槽3 33 case（E-0158；主契约 E-0125——详情档文件
// 异常=E-0124 草稿复本（登记窗回滚误存），权威数据源=摘要
// evidence/summaries/e0125-joinchat.txt 36/36 + 提交信息 567eaf7；屏级语义
// 第八~九屏）
// ---------------------------------------------------------------------------

/// LocalMultiplayerJoin（LMJoin）槽3（事件分发器）体 VA（=events.rs 屏 8 slot3_va）。
pub const DISPATCH_LM_JOIN: u32 = 0x6f2d_2140;
/// GameChatroom 槽3 体 VA（=events.rs 屏 11 slot3_va）。
pub const DISPATCH_GAME_CHATROOM: u32 = 0x6f2d_1b70;

/// 聊天行色码格式串（E-0125 事实③；E-0111 色码修饰文法 `|CFFxxxxxx` 的实消费点）。
pub const CHAT_COLOR_FORMAT: &str = "|CFFFED312%s:|R %s";
/// 色码串两消费点（E-0125 事实③）：Chatroom case9=接收显示 `FUN_6f2c92e0`
/// （+Ordinal_506/578 构行）/ case5=发送回显 `FUN_6f2dc3e0`（+FUN_6f30db40/
/// e100/e2d0 发送族）。
pub const CHAT_COLOR_CONSUMERS: [u32; 2] = [0x6f2c_92e0, 0x6f2d_c3e0];

/// TeamSetup 全局对象 getter `FUN_6f2821e0`（→`DAT_6fbe4fe0`；Chatroom case0xa
/// 消费——E-0102 事实⑦ TeamSetup 十对注册对象的驱动点，三向接线定案）。
pub const FN_TEAMSETUP_GETTER: u32 = 0x6f28_21e0;
/// TeamSetup 全局对象（DAT_6fbe4fe0；E-0102 事实⑦注册目标）。
pub const TEAMSETUP_GLOBAL_VA: u32 = 0x6fbe_4fe0;

/// LMJoin 装载准备体 `FUN_6f2e4350`（Create case0/Load case1 弹窗后携参、
/// Cancel case3 携参 2）。
pub const FN_LOAD_PREPARE_LM: u32 = 0x6f2e_4350;
/// Join 开档读列表被调 `FUN_6f291ca0`（case2 体 FUN_6f2d63f0 内；
/// +FUN_6f2816b0/2821f0/283400/287160）。
pub const FN_JOIN_OPEN_LIST: u32 = 0x6f29_1ca0;
/// Chatroom 开始游戏主路 `FUN_6f2dc570`（1475B：FUN_6f2820b0/2821e0/286d40/
/// 286d60/287280 队伍对象族+FUN_6f30d5c0/e890 网络）。
pub const FN_START_GAME_CHAT: u32 = 0x6f2d_c570;
/// Chatroom case12 网络/会话注销 `FUN_6f30e9c0(this+0x5a)`（+FUN_6f3123e0+
/// FUN_6f8401c0/0b60）。
pub const FN_NET_LOGOUT: u32 = 0x6f30_e9c0;
/// 聊天孪生对（370B；break 落 return vs Ordinal_578+FUN_6f30e020/e100——
/// 差异分支语义=E-0125 未决②沿留）。
pub const TWIN_CHAT_370: (u32, u32) = (0x6f2d_a3d0, 0x6f2d_a340);

/// 两屏**均不写**游戏模式全局 `DAT_6fb69028`（E-0125 事实①断言；对战房不设
/// 模式——模式在进房前的 screen 链已定，与 [`GAME_MODE_WRITE_POINTS`] 三值
/// 互补；负断言以测试承载）。

/// LMJoin 槽3 14 case 全表（0x0..0xd；E-0125 摘要逐行转录）。
pub const LM_JOIN_CASES: [CaseEntry; 14] = [
    fdf(
        0x00,
        "CreateButton",
        0x6f2c_d240,
        Confidence::Definite,
        "Create=创建路：弹窗+FUN_6f2e4350 装载准备+FUN_6f29e8f0",
    ),
    fdf(
        0x01,
        "LoadButton",
        0x6f2d_8570,
        Confidence::Definite,
        "Load=装载路：弹窗+FUN_6f2e4350",
    ),
    fdf(
        0x02,
        "JoinButton",
        0x6f2d_63f0,
        Confidence::Definite,
        "Join=加入游戏：FUN_6f2d63f0 体——内调 FUN_6f291ca0 开档读列表+FUN_6f2816b0/2821f0/283400/287160+FUN_6f2c0310",
    ),
    fdf(
        0x03,
        "CancelButton",
        FN_LOAD_PREPARE_LM,
        Confidence::Definite,
        "Cancel=装载准备参数 2：FUN_6f2e4350(2)",
    ),
    nonfdf(
        0x04,
        0x6f2d_bd00,
        Confidence::Definite,
        "加入后进房（2283B：玩家/装载族 FUN_6f17fb90/6f1bb0f0/6f22fb40+FUN_6f283400）",
    ),
    nonfdf(
        0x05,
        0x6f2c_e320,
        Confidence::Definite,
        "焦点音频（FUN_6f09cca0）",
    ),
    nonfdf(
        0x06,
        0x6f2d_4db0,
        Confidence::Definite,
        "退场族：弹窗+FUN_6f30fa20/30ecd0 注销链+FUN_6f7c0e00",
    ),
    nonfdf(
        0x07,
        0x6f2d_5140,
        Confidence::Definite,
        "游戏列表操作：FUN_6f0999b0/99d0+Ordinal_401+FUN_6f2c5c80",
    ),
    nonfdf(
        0x08,
        0x6f2d_5470,
        Confidence::Definite,
        "游戏列表操作（Ordinal_403 变体）",
    ),
    nonfdf(
        0x09,
        0x6f2d_5300,
        Confidence::Definite,
        "游戏列表操作：FUN_6f291540+Ordinal_403",
    ),
    nonfdf(
        0x0a,
        0x6f2c_0310,
        Confidence::Definite,
        "落穿退场块：|=1+FUN_6f2c0310(1)+FUN_6f0aedf0 档判+FUN_6f09cca0(1,0,0)",
    ),
    nonfdf(0x0b, 0x6f2a_f110, Confidence::Definite, "入场 thunk"),
    nonfdf(
        0x0c,
        0x6f32_22b0,
        Confidence::Definite,
        "音频应用：vt+0xd4+FUN_6f3222b0(tag 10)",
    ),
    nonfdf(
        0x0d,
        FN_SETSCREEN,
        Confidence::Definite,
        "退场路 |=1+FUN_6f2e6520",
    ),
];

/// GameChatroom 槽3 19 case 全表（0x0..0x12；E-0125 摘要逐行转录。
/// 注册对：StartGameButton=0/CancelButton=1）。
pub const GAME_CHATROOM_CASES: [CaseEntry; 19] = [
    fdf(
        0x00,
        "StartGameButton",
        FN_START_GAME_CHAT,
        Confidence::Definite,
        "Start=开始游戏（1475B：FUN_6f2820b0/2821e0/286d40/286d60/287280 队伍对象族+FUN_6f30d5c0/e890 网络）",
    ),
    fdf(
        0x01,
        "CancelButton",
        0x6f2c_8c90,
        Confidence::Definite,
        "Cancel（86B：FUN_6f2e4220+FUN_6f30d770）",
    ),
    nonfdf(
        0x02,
        0x6f2d_d3d0,
        Confidence::Definite,
        "确认族弹窗（860B）：弹窗+点击音 FUN_6f33bc20+FUN_6f7c0420/0480",
    ),
    nonfdf(
        0x03,
        0x6f2d_59c0,
        Confidence::Definite,
        "注销族→FUN_6f30f960",
    ),
    nonfdf(
        0x04,
        0x6f2c_f8d0,
        Confidence::Definite,
        "点击音 FUN_6f33b500+FUN_6f2c8c90（=case1 同体收敛）",
    ),
    nonfdf(
        0x05,
        CHAT_COLOR_CONSUMERS[1],
        Confidence::Definite,
        "聊天发送（1568B）：色码串 |CFFFED312…+FUN_6f30db40/e100/e2d0 发送族",
    ),
    nonfdf(
        0x06,
        0x6f2d_3950,
        Confidence::Definite,
        "聊天/网络：FUN_6f28d4d0+FUN_6f30e890",
    ),
    nonfdf(
        0x07,
        0x6f2c_8220,
        Confidence::Definite,
        "玩家列表操作：FUN_6f0b5a40+6f29c860+6f2a1ba0",
    ),
    nonfdf(
        0x08,
        0x6f2c_82d0,
        Confidence::Definite,
        "入场族→FUN_6f2af9d0",
    ),
    nonfdf(
        0x09,
        CHAT_COLOR_CONSUMERS[0],
        Confidence::Definite,
        "聊天接收显示：色码串 |CFFFED312…+Ordinal_506/578 构行",
    ),
    nonfdf(
        0x0a,
        0x6f2c_e600,
        Confidence::Definite,
        "TeamSetup 全局对象操作：FUN_6f2821e0→DAT_6fbe4fe0+FUN_6f2b0650+FUN_6f2e1400（E-0102 事实⑦ 接线）",
    ),
    nonfdf(0x0b, 0x6f2c_e620, Confidence::Definite, "159B 自含"),
    nonfdf(0x0c, 0x6f2c_e5f0, Confidence::Definite, "→FUN_6f2e1400"),
    nonfdf(
        0x0d,
        TWIN_CHAT_370.0,
        Confidence::Definite,
        "聊天孪生 370B（break 落 return；与 case0xe 差异分支=未决②沿留）",
    ),
    nonfdf(
        0x0e,
        TWIN_CHAT_370.1,
        Confidence::Definite,
        "聊天孪生 370B（Ordinal_578+FUN_6f30e020/e100）",
    ),
    nonfdf(
        0x0f,
        0x6f09_cca0,
        Confidence::Definite,
        "焦点音频：vt+0xd4+FUN_6f09cca0(1,0,0)+FUN_6f3222b0(tag 0x11)",
    ),
    nonfdf(
        0x10,
        0x6f2a_f080,
        Confidence::Definite,
        "入场 thunk：vt+0xd0+FUN_6f2af080",
    ),
    nonfdf(
        0x11,
        0,
        Confidence::Definite,
        "inline：纯 |=1 旗标置位（无动作）",
    ),
    nonfdf(
        0x12,
        FN_NET_LOGOUT,
        Confidence::Definite,
        "|=1+FUN_6f30e9c0(this+0x5a) 网络/会话注销（FUN_6f3123e0+FUN_6f8401c0/0b60）",
    ),
];

/// 按 case 号查 LMJoin 表项。
pub fn lm_join_case(code: u32) -> Option<CaseEntry> {
    LM_JOIN_CASES.iter().copied().find(|c| c.code == code)
}

/// 按 case 号查 GameChatroom 表项。
pub fn game_chatroom_case(code: u32) -> Option<CaseEntry> {
    GAME_CHATROOM_CASES.iter().copied().find(|c| c.code == code)
}

// ---------------------------------------------------------------------------
// ViewReplay + LoadSaved + ScoreScreen + Title 四屏（E-0126；主契约 e0126.md
// + 摘要 evidence/summaries/e0126-screen-semantics.txt 83/83 双跑同哈希；
// 屏级语义第十~十三屏——E-0102 未决②〔Title 槽3 体〕与未决⑤〔SS 列头
// 4/5 第二界〕在本刀闭合）
// ---------------------------------------------------------------------------

/// ViewReplay 槽3（事件分发器）体 VA（=events.rs 屏 13 slot3_va）。
pub const DISPATCH_VIEW_REPLAY: u32 = 0x6f2d_30e0;
/// LoadSaved 槽3 体 VA（=events.rs 屏 14 slot3_va）。
pub const DISPATCH_LOAD_SAVED: u32 = 0x6f2d_1d80;
/// ScoreScreen 槽3 体 VA（=events.rs 屏 12 slot3_va）。
pub const DISPATCH_SCORE_SCREEN: u32 = 0x6f2d_2950;
/// Title 槽3 体 VA（=events.rs 屏 0 slot3_va；57 槽族槽3 基线体——**无
/// switch**，E-0102 未决②闭合）。
pub const DISPATCH_TITLE: u32 = 0x6f2d_30c0;

/// 游戏模式全局 `DAT_6fb69028` 第四写点族（E-0126 事实①；E-0123
/// [`GAME_MODE_WRITE_POINTS`] 三值 {2,7,4} 之外）。VR case6/LS case5=4
/// （与 CustomCampaign case5 同值同形——回放/读档退场路复用 4 值）；
/// SS 行为 case0xd 收敛退场族 FUN_6f2e2790 写 **0x11**（首个带 guard 的
/// 写点：重入门门 `DAT_6fb69028 != 0x11`+读 `(mode!=7)` 分流；与 CGlueMgr
/// 构造期两成员 0x11 初值惯例同值〔E-0004〕，成员与全局是否同址未证记档）。
/// Title/SS 分发器本体不写（探针断言）。
pub const GAME_MODE_WRITE_POINTS_E0126: [(&str, u32, u32); 3] = [
    ("ViewReplay", 0x06, 4),
    ("LoadSaved", 0x05, 4),
    ("ScoreScreenExit", 0x0d, 0x11),
];
/// SS 退场族重入门 guard 值（`DAT_6fb69028 != 0x11`）——空闲/退出哨兵。
pub const GAME_MODE_SENTINEL_IDLE: u32 = 0x11;
/// SS 退场族体（事实①③）：guard → FUN_6f76ecd0 音频停+旗|=1+FUN_6f2dea40+
/// FUN_6f2c0920((mode!=7))+FUN_6f2c2d10 三层精灵重建+**SetScreen**+
/// FUN_6f0ca020(0) vt+0xd4+`DAT_6fb69028=0x11`+FUN_6f023e00+FUN_6f023310(0xc,2)。
pub const FN_SS_EXIT_FAMILY: u32 = 0x6f2e_2790;

/// 弹窗确认路孪生对（事实⑦：VR case4 ≡ LS case3，函数 token 多重集全等，
/// 探针断言剔自身名）。注销+`param+0x14` 分支 {==1 且 this[3]==0x200→
/// FUN_6f1bb0f0+FUN_6f22fb40+FUN_6f283320(0x200 联机 GameSetup 形)；
/// ==1 其他→弹窗 0x20+FUN_6f283320(9 参)；else→弹窗 0x100+FUN_6f29e8f0+
/// FUN_6f30d6f0+FUN_6f7c0e00(3)}。
pub const TWIN_POPUP_CONFIRM_VR_LS: (u32, u32) = (0x6f2c_c180, 0x6f2c_b820);
/// 弹窗路孪生对（事实⑦：VR case5 ≡ LS case4）：注销(0)/(1)+
/// `param+0x14`∈{0/5→弹窗 0x100；1→FUN_6f30eda0+FUN_6f30f960；else→弹窗+
/// FUN_6f7c0e00(3)}。
pub const TWIN_POPUP_RESULT_VR_LS: (u32, u32) = (0x6f2d_3e60, 0x6f2d_3b90);

/// VR Cancel 直切族（事实③：E-0121 延迟切屏 write/read 机制**不在四屏**；
/// 参数 4=E-0064 槽21 N 表 ViewReplay 同值→SinglePlayer 族目标）。
pub const FN_CANCEL_SWITCH_VR: u32 = 0x6f2e_4650;
/// LS Cancel 直切族（槽21 N 表 LoadSaved 同值参数 4）。
pub const FN_CANCEL_SWITCH_LS: u32 = 0x6f2e_4290;
/// 直切目标屏号（两 Cancel 同参 4=SinglePlayerMenu）。
pub const CANCEL_SWITCH_TARGET_SCREEN: u32 = 4;

/// 槽30 入场 id（E-0064 表：ViewReplay=9/LoadSaved=8）。
pub const SLOT30_ENTRY_ID_VIEW_REPLAY: u32 = 9;
pub const SLOT30_ENTRY_ID_LOAD_SAVED: u32 = 8;
/// 入场 thunk 目标（VR case8 携 id **10**/LS case7 携 id **9**——自屏槽30
/// 入场 id 的 +1；id+1 业务语义=E-0126 未决⑦）。
pub const FN_ENTRY_THUNK_E0126: u32 = 0x6f2e_9660;

/// CSaveGame 主 vtable VA（E-0076；事实⑥ LS case0 装载失败路的消费锚）。
pub const CSAVEGAME_VTABLE_VA: u32 = 0x6f96_5c60;
/// CSaveGame 槽75 虚槽偏移（vt+0x12c；主表 0x6f965c60+300 零桥活档直读定案）。
pub const CSAVEGAME_SLOT75_OFFSET: u32 = 0x12c;
/// 槽75 IdReg 注册体（FUN_6f1c44f0：FUN_6f04d150(1,s___AUIdReg___,0xfffffffe)
/// 入列三槽 {ptr,cap,ptr}）。
pub const FN_IDREG_REGISTER: u32 = 0x6f1c_44f0;

/// SS tab 点击音（case0..4 首调；FUN_6f33b500=0x6f33b500 是另一体——E-0158
/// FN_CLICK_SOUND，勿混）。
pub const FN_SS_TAB_SOUND: u32 = 0x6f33_bc20;
/// SS tab 切换体（事实⑨）：旧 tab(<4) vt+0xd4 隐/新 tab vt+0xd0 显
/// （`ScoreScreenTabButton%d`/`ScoreScreenTabText%d`）+FUN_6f0bd8a0 槽位装配+
/// 诊断串 `Glue/CScoreScreen.cpp:0x854`+列头重建循环+`this+0x188=param`+
/// 排序重放（`[0x18c]==0`→FUN_6f2ed400 else FUN_6f2ecd30）+尾派发四体
/// {0:FUN_6f2b5d60,1:FUN_6f2b6350,2:FUN_6f2b52a0,3:FUN_6f2b6020}（未决②）。
pub const FN_SS_TAB_SWITCH: u32 = 0x6f2e_7ed0;
/// SS 列点击音（case5..9/0xa 首调）。
pub const FN_SS_COLUMN_SOUND: u32 = 0x6f33_b410;
/// SS 列排序体（事实⑨）：0x20 选中列翻转+`*(this+0x198+tab*4)`=排序键+
/// 按 tab 取键四体+逐玩家（`this+0x184`）行装配+Ordinal_403 释放——
/// **E-0102 未决⑤在此闭合：列头数第二界=5，Overview=4 列/其余 tab=5 列
/// 由 `(param!=0)+4` 定档**（经 [`SS_COLUMN_HEADER_FORMAT`] 首 %d 灌入——
/// 活档字面量实名，摘要模板写法 `ScoreScreen{(param!=0)+4}ColumnHeader%d`
/// 为组合形记法）。
pub const FN_SS_COLUMN_SORT: u32 = 0x6f2e_cd30;
/// 列头名格式串（活档 NUL 终止单命中；首 %d=(param!=0)+4 即 4/5 定档）。
pub const SS_COLUMN_HEADER_FORMAT: &str = "ScoreScreen%dColumnHeader%d";
/// Overview tab 列头数（4 列）。
pub const SS_COLUMN_COUNT_OVERVIEW: u32 = 4;
/// 其余 tab 列头数（5 列）。
pub const SS_COLUMN_COUNT_OTHER: u32 = 5;
/// 锦标赛列替换字面量（`param==0 && col==3 && *(DAT_6fbe4238+0x3d8)!=0` 时
/// 替换 Overview 第 3 列头名）。
pub const SS_TOURNAMENT_COLUMN_LITERAL: &str = "OVERVIEW_COLUMN3_TOURNAMENT";
/// SS case0xb 通知/计时族体（0.15f+0xc；E-0125 case2 FUN_6f7c04xx 同族）。
pub const FN_SS_NOTIFY_TIMER: u32 = 0x6f7c_0480;
/// 0.15f IEEE-754 位型（case0xb 首实参字面量 0x3e19999a）。
pub const SS_NOTIFY_INTERVAL_F32_BITS: u32 = 0x3e19_999a;
/// SS case0xc 六子帧组隐藏 wrapper 内层（`this[0x68]` 门+六路
/// `this+0x5c..+0x62` vt+0x10c 使能+vt+0xd4 隐；param=0 反路对称）。
pub const FN_SS_SIXFRAME_TOGGLE: u32 = 0x6f2e_9800;
/// SS case0xd 退场/再战路体（DAT_6fbe4238 门两路——==0 直退；非 0
/// **旗 `&=0xfffffffe` 清位**→FUN_6f1c2330 判→旗|=1 回置+FUN_6f1c1cb0(1,0)；
/// 两路收敛 [`FN_SS_EXIT_FAMILY`]。系列首见清位重置回置形，事实②）。
pub const FN_SS_EXIT_ROUTE: u32 = 0x6f2c_6d60;
/// SS 槽21（ESC/取消）体：门 `(*(this+0x288)+0xb0)&3` 且事件+0x10∈
/// {0x200,0x201}→FUN_6f33b500 点击音+FUN_6f2c6d60（=case0xd 同体，
/// E-0064 事实③对合）。
pub const SLOT21_SCORE_SCREEN: u32 = 0x6f2d_7970;
/// SS case0xe 拆除族体：空谓词+FUN_6f31f1d0+FUN_6f2e13b0×`this+0x184`
/// 玩家数+FUN_6f2e9e70（四内层=E-0194 事实②，见 [`SS_TEARDOWN_MAIN`] 族）。
pub const FN_SS_TEARDOWN: u32 = 0x6f2e_f090;

// —— SS case0xe 拆除族四内层 + 触发源（E-0194 事实①②；E-0126 未决③④、
//    E-0060 未决④余半 收口）——
/// 拆除族·当前面板空谓词（66B）：`return DAT_6fbe61ec == 0`。
pub const SS_TEARDOWN_EMPTY_PRED: u32 = 0x6f33_e1b0;
pub const SS_TEARDOWN_EMPTY_PRED_BYTES: u32 = 66;
/// 拆除族·当前对象切换器（188B）：`in_ECX != DAT_6fbe61ec` → 写全局 +
/// `FUN_6f3350c0`/`FUN_6f3c0880` 刷新对。
pub const SS_TEARDOWN_SWITCHER: u32 = 0x6f31_f1d0;
pub const SS_TEARDOWN_SWITCHER_BYTES: u32 = 188;
/// 拆除族·逐玩家清理（297B）：`FUN_6f2c1740(p)` → `this+0x20c` 表逐项
/// `vt+0xf4` → `FUN_6f31f0d0(0)`/`FUN_6f12fa70`；调用方按 `this+0x184`
/// 玩家数循环。
pub const SS_TEARDOWN_PLAYER_CLEAN: u32 = 0x6f2e_13b0;
pub const SS_TEARDOWN_PLAYER_CLEAN_BYTES: u32 = 297;
pub const SS_TEARDOWN_PLAYER_TABLE_OFF: u32 = 0x20c;
pub const SS_TEARDOWN_PLAYER_VT_OFF: u32 = 0xf4;
pub const SS_TEARDOWN_PLAYER_COUNT_OFF: u32 = 0x184;
/// 拆除族·拆除主（964B）：空谓词门 + `FUN_6f0be5a0(1,0/1/2)` 三位清 +
/// 版本化名解析对 `FUN_6f324ad0` + `FUN_6f0a62a0`。
pub const SS_TEARDOWN_MAIN: u32 = 0x6f2e_9e70;
pub const SS_TEARDOWN_MAIN_BYTES: u32 = 964;
/// TeamColor 面板当前对象全局（空谓词与切换器共用）。
pub const TEAM_COLOR_CURRENT_VA: u32 = 0x6fbe_61ec;
/// case0xe 触发源（E-0194 事实①）：`ScoreScreenTeamColorButton`
/// （名串 0x6f985afc）→ 槽55 direct 事件 0xe → 字段 `+0x27c`；FDF
/// `GLUEBUTTON` depth3。名/事件/字段与 [`super::super::fdf::slot55`]
/// SCORE_SCREEN_TABLE 同值（测试跨表断言）。
pub const SS_TEAM_COLOR_BUTTON: &str = "ScoreScreenTeamColorButton";
pub const SS_TEAM_COLOR_BUTTON_NAME_VA: u32 = 0x6f98_5afc;
pub const SS_TEAM_COLOR_FIELD: u32 = 0x27c;
pub const SS_TEAM_COLOR_EVENT: u32 = 0x0e;
pub const SS_TEAM_COLOR_DIRECT_KEY: u32 = 0x4009_0064;
/// 玩家行上限（E-0194 事实③；12=玩家行，E-0061 已坐实）。
pub const SS_PLAYER_ROW_LIMIT: u32 = 12;

/// Title 槽3=57 槽族槽3 基线体，126B **无 switch**（事实⑩，E-0102 未决②
/// 闭合）：`*(param+8)==1` → [`FN_SETSCREEN`]，`return 1`——单一退场事件、
/// 零全局读写、零 case 表（本刀不为 Title 立 case 表）。构造期魔法常对
/// 0x40060064/0x400500c8 走类别键观察者通道（0x40060064=ButtonFrame 类别
/// 键族，E-0108），与槽3 的 0x40090064 族事件通道**分离**；事件 1 触发源
/// 未逐句（基线槽21 转发嫌疑=未决⑤）。
pub const TITLE_SLOT3_EVENT_EXIT: u32 = 1;
/// Title 槽3 体大小（字节）。
pub const TITLE_SLOT3_SIZE: u32 = 126;

/// ViewReplay 槽3 10 case 全表（{0,1,2,4..0xa} 缺 3；E-0126 摘要逐行转录。
/// 注册 OKButton=0/CancelButton=1；槽30 入场 id=9）。
pub const VIEW_REPLAY_CASES: [CaseEntry; 10] = [
    fdf(
        0x00,
        "OKButton",
        0x6f2c_d490,
        Confidence::Definite,
        "OK=开始回放：选中名 FUN_6f29be90→FUN_6f2d8a60(this,buf,0x100,0,1,0,0,this+0x168,0) 装载准备；==0→弹窗 0x200+Ordinal_578 版本串+FUN_6f29e8f0(0,0,0,4,1)",
    ),
    fdf(
        0x01,
        "CancelButton",
        FN_CANCEL_SWITCH_VR,
        Confidence::Definite,
        "Cancel=切屏族参数 4（E-0064 槽21 N 表 ViewReplay 同值→SinglePlayer 族）",
    ),
    nonfdf(
        0x02,
        0x6f2d_c0a0,
        Confidence::Definite,
        "回放信息/标题路：FUN_6f292200()==0→FUN_6f2e74c0(0)+FUN_6f0aa130(&DAT_6f950d90) 窗口标题；否则选中名+FUN_6f30eab0/e360+FUN_6f1bb7e0+FUN_6f283400→格式化标题 DAT_6f952fb0（格式串字节未逐字=未决①）",
    ),
    nonfdf(
        0x04,
        TWIN_POPUP_CONFIRM_VR_LS.0,
        Confidence::Definite,
        "弹窗确认路（≡LS case3 孪生，token 集全等）：注销+param+0x14 三分支（联机 GameSetup 0x200 形/弹窗 0x20 9 参形/弹窗 0x100 退场形）",
    ),
    nonfdf(
        0x05,
        TWIN_POPUP_RESULT_VR_LS.0,
        Confidence::Definite,
        "弹窗路（≡LS case4 孪生）：注销(0)/(1)+param+0x14∈{0/5→弹窗 0x100；1→FUN_6f30eda0+FUN_6f30f960；else→弹窗+FUN_6f7c0e00(3)}",
    ),
    nonfdf(
        0x06,
        0,
        Confidence::Definite,
        "inline LAN/对局退场块：注销+this[0x5d]=1+FUN_6f7c0c20(0)+FUN_6f09dd80+旗|=1+DAT_6fb69028=4（与 CustomCampaign case5 同值同形，E-0123）",
    ),
    nonfdf(
        0x07,
        0,
        Confidence::Definite,
        "inline：旗|=1+焦点音频 FUN_6f09cca0(1,0,0)",
    ),
    nonfdf(
        0x08,
        0x6f2a_f1f0,
        Confidence::Definite,
        "入场 thunk FUN_6f2e9660(2,0,this,10)——自屏槽30 id=9 的 +1（106B 薄壳；id+1 语义=未决⑦）",
    ),
    nonfdf(
        0x09,
        0,
        Confidence::Definite,
        "inline 焦点音频 tag7：vt+0xd4+FUN_6f02a2f0(0)+FUN_6f3222b0(this,vol,this,7)",
    ),
    nonfdf(
        0x0a,
        0,
        Confidence::Definite,
        "inline 退场路：旗|=1+SetScreen FUN_6f2e6520（≡LMJoin case0xd 同形）",
    ),
];

/// LoadSaved 槽3 10 case 全表（0..9；E-0126 摘要逐行转录。
/// 注册 OKButton=0/CancelButton=1；槽30 入场 id=8）。
pub const LOAD_SAVED_CASES: [CaseEntry; 10] = [
    fdf(
        0x00,
        "OKButton",
        0x6f2c_ce40,
        Confidence::Definite,
        "OK=装载选中存档：选中名 FUN_6f29bf10→会话门 FUN_6f76ecd0/6f76ed90+FUN_6f2f2830（CSaveGame 会话族邻域，E-0076）+FUN_6f1ce0f0/6f1ce170→FUN_6f2d8790(this,name,0x200,…)；==0→CSaveGame vt+0x12c 槽75 IdReg 注册+FUN_6f7c0e00(3)",
    ),
    fdf(
        0x01,
        "CancelButton",
        0x6f2c_8cb0,
        Confidence::Definite,
        "Cancel：FUN_6f76ecd0（音频会话停）+切屏族 FUN_6f2e4290(4)（槽21 N 表同值）",
    ),
    nonfdf(
        0x02,
        0x6f2d_bb90,
        Confidence::Definite,
        "存档装载准备路：FUN_6f292200 门+选中名→FUN_6f1bb0f0=CSaveGame 构造（E-0060 定案）→*(this+0x2ec)+0x658==1→FUN_6f22fb40（E-0076 槽15 联机 GameSetup 注册族；失败→槽75）→…+6×u32→this+0x2f8..0x30c",
    ),
    nonfdf(
        0x03,
        TWIN_POPUP_CONFIRM_VR_LS.1,
        Confidence::Definite,
        "弹窗确认路（≡VR case4 孪生，token 集全等）",
    ),
    nonfdf(
        0x04,
        TWIN_POPUP_RESULT_VR_LS.1,
        Confidence::Definite,
        "弹窗路（≡VR case5 孪生）",
    ),
    nonfdf(
        0x05,
        0,
        Confidence::Definite,
        "inline LAN/对局退场块（≡VR case6 同块）：注销+this[0x5d]=1+FUN_6f7c0c20(0)+FUN_6f09dd80+旗|=1+DAT_6fb69028=4",
    ),
    nonfdf(
        0x06,
        0,
        Confidence::Definite,
        "inline：旗|=1+焦点音频 FUN_6f09cca0(1,0,0)（≡VR case7 同形）",
    ),
    nonfdf(
        0x07,
        0x6f2a_f0b0,
        Confidence::Definite,
        "入场 thunk FUN_6f2e9660(2,0,this,9)——自屏槽30 id=8 的 +1（105B 薄壳；未决⑦）",
    ),
    nonfdf(
        0x08,
        0,
        Confidence::Definite,
        "inline 焦点音频 tag6：vt+0xd4+FUN_6f02a2f0(0)+FUN_6f3222b0(...,6)",
    ),
    nonfdf(
        0x09,
        0,
        Confidence::Definite,
        "inline 退场路：旗|=1+SetScreen FUN_6f2e6520",
    ),
];

/// ScoreScreen 槽3 15 case 全表（0..0xe；E-0126 摘要逐行转录）。
/// 注册 13 事件⊆case（E-0102 B/B2 机械提取：tab 循环 0..3+列双循环 5..9+
/// 单发 10/0xb/0xd/**0xe**；未注册 2 件=case4/0xc——E-0126 事实⑧「12 注册/
/// 未注册 3 件」与 E-0102 原始行 `reg: FUN_6f0bf020(0xe,…)` 冲突，按先档
/// 机械提取为准记勘误候选，归 E-0126 归属窗复核）。
pub const SCORE_SCREEN_CASES: [CaseEntry; 15] = [
    direct(
        0x00,
        0x6f0b_f020,
        FN_SS_TAB_SOUND,
        Confidence::Definite,
        "Tab0=Overview 总览：点击音+FUN_6f2e7ed0(0)",
    ),
    direct(
        0x01,
        0x6f0b_f020,
        FN_SS_TAB_SOUND,
        Confidence::Definite,
        "Tab1（注册循环 i<4→0..3 走 0x40090064）：点击音+FUN_6f2e7ed0(1)",
    ),
    direct(
        0x02,
        0x6f0b_f020,
        FN_SS_TAB_SOUND,
        Confidence::Definite,
        "Tab2：点击音+FUN_6f2e7ed0(2)",
    ),
    direct(
        0x03,
        0x6f0b_f020,
        FN_SS_TAB_SOUND,
        Confidence::Definite,
        "Tab3：点击音+FUN_6f2e7ed0(3)",
    ),
    nonfdf(
        0x04,
        FN_SS_TAB_SOUND,
        Confidence::Definite,
        "Tab4 未注册隐藏事件：点击音+FUN_6f2e7ed0(4)——分发分支与 0..3 共体",
    ),
    direct(
        0x05,
        0x6f0a_c5f0,
        FN_SS_COLUMN_SOUND,
        Confidence::Definite,
        "列0 排序（注册双循环 i+5→5..9 走 0x400c0064）：列点击音+this+0x18c=1+FUN_6f2ecd30(0,this+0x188)",
    ),
    direct(
        0x06,
        0x6f0a_c5f0,
        0,
        Confidence::Definite,
        "inline 列1 排序（同形 case5）：列点击音+0x18c=1+FUN_6f2ecd30(1,+0x188)",
    ),
    direct(
        0x07,
        0x6f0a_c5f0,
        0,
        Confidence::Definite,
        "inline 列2 排序（同形）：FUN_6f2ecd30(2,+0x188)",
    ),
    direct(
        0x08,
        0x6f0a_c5f0,
        0,
        Confidence::Definite,
        "inline 列3 排序（同形）：FUN_6f2ecd30(3,+0x188)",
    ),
    direct(
        0x09,
        0x6f0a_c5f0,
        0,
        Confidence::Definite,
        "inline 列4 排序（同形；5 列=5Column 族）：FUN_6f2ecd30(4,+0x188)",
    ),
    direct(
        0x0a,
        0x6f0a_c5f0,
        FN_SS_COLUMN_SOUND,
        Confidence::Definite,
        "列排序方向切换（0x400c0064 单发注册）：列点击音+this+0x18c=0+FUN_6f2e7ed0(*(this+0x188))",
    ),
    direct(
        0x0b,
        0x6f0b_f020,
        FN_SS_NOTIFY_TIMER,
        Confidence::Definite,
        "0.15f+0xc 通知/计时族（E-0125 case2 FUN_6f7c04xx 同族；0x40090064 注册）：FUN_6f7c0480(0x3e19999a,0xc,this,0)",
    ),
    nonfdf(
        0x0c,
        0x6f2d_afc0,
        Confidence::Definite,
        "六子帧组隐藏（无 FDF 注册=未决④）：FUN_6f2dafc0→FUN_6f2e9800(1)——this[0x68] 门+六路 this+0x5c..+0x62 vt+0x10c(0) 使能+vt+0xd4 隐（param=0 反路对称）",
    ),
    direct(
        0x0d,
        0x6f0b_f020,
        FN_SS_EXIT_ROUTE,
        Confidence::Definite,
        "退场/再战路（0x40090064 注册；槽21 取消路同体）：DAT_6fbe4238 门——==0→直退；非0→旗&=0xfffffffe 清位→FUN_6f1c2330→旗|=1 回置+FUN_6f1c1cb0(1,0)；收敛 FUN_6f2e2790 退场族（DAT_6fb69028=0x11 哨兵）",
    ),
    direct(
        0x0e,
        0x6f0b_f020,
        FN_SS_TEARDOWN,
        Confidence::Definite,
        "拆除族（0x40090064 注册——E-0126 事实⑧记「未注册」，勘误候选见表头注）：FUN_6f33e1b0+FUN_6f31f1d0+FUN_6f2e13b0×this+0x184 玩家数+FUN_6f2e9e70",
    ),
];

/// 按 case 号查 ViewReplay 表项。
pub fn view_replay_case(code: u32) -> Option<CaseEntry> {
    VIEW_REPLAY_CASES.iter().copied().find(|c| c.code == code)
}

/// 按 case 号查 LoadSaved 表项。
pub fn load_saved_case(code: u32) -> Option<CaseEntry> {
    LOAD_SAVED_CASES.iter().copied().find(|c| c.code == code)
}

/// 按 case 号查 ScoreScreen 表项。
pub fn score_screen_case(code: u32) -> Option<CaseEntry> {
    SCORE_SCREEN_CASES.iter().copied().find(|c| c.code == code)
}

// ---------------------------------------------------------------------------
// 第十二面：对局内选项三 Panel（CEscMenu 族）case 全表 + MainPanel +0x168
// 状态机业务名域（E-0167/E-0192 消费，2026-11-12 消费窗线三）。
//
// 证据：E-0192（45 case 调用形状全表+状态 setter FUN_6f3b1ea0 全体+值域
// {1..7}+case 源表=E-0167 摘要 A2-5；raw `out-20261112061106-e192a-esc-cases-
// d5eg.json`，Game.dll e04d1716）、E-0167（case 表源 A2-5+slot55 字段名 A2-3
// ×FDF 互证〔EscMenuMainPanel/Options/SaveGamePanel 三档〕+ESC 0x200 分流体
// FUN_6f3a1d30+CEscMenu ctor 按名建帧锚）。逐态业务名=**FDF 实名域**（E-0167
// A2-3 inFDF=过的帧名），非经验命名；证据不足处保持形状级标注。
//
// 只做静态表：case→handler VA→FDF 名源/定性、状态机值域→面板帧/矩形态、
// per-tab apply 分发族锚。运行期行为（分发执行/偏好应用/弹窗）不实现。
// ---------------------------------------------------------------------------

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
