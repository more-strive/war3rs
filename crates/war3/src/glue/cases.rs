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
