//! 主菜单+选项菜单 case 域（E-0144/E-0121：34+24 case 表+槽21 路由+回落表+延迟切屏目标）。
use super::*;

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
        "子面板 tab 0：前缀 slot67(1)@+0x29c（OKButton 显示）+FUN_6f29cb60(0) 纯 thunk；核心三段切换序=evtrt::opttabs（E-0167①② 勘正「核心体未投」——E-0120 e116b 已收口）"),
    fdf(0x01, "VideoButton", 0x6f29_9420, Confidence::Definite,
        "子面板 tab 1：同 tab 核心（三段切换序；前缀 OKButton 显示）"),
    fdf(0x02, "SoundButton", 0x6f29_8870, Confidence::Definite,
        "子面板 tab 2：同 tab 核心（三段切换序；前缀 OKButton 显示）"),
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
