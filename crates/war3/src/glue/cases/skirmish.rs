//! Skirmish/Campaign/CustomCampaign/LMCreate 四屏 case 域（E-0123：51 case+LeaveKind/LEAVE_FLAG+战役难度门+地图图标族）。
use super::*;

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
        "Cancel（249B；e0286b 体级：门 (this+0x1d4&1)==1→+0x16c 清+FUN_6f281680+FUN_6f30d840+FUN_6f2e45e0(4) 直切族第四员：+0x270 目标写+离场旗清 DAT_6fb662e8&=~1+FUN_6f7c0c20(0)+屏乐+FUN_6f30ecd0",
    ),
    nonfdf(0x0d, 0x6f2c_c4b0, Confidence::Definite, "透传（param_1）"),
    nonfdf(0x0e, 0x6f2d_4200, Confidence::Definite, "透传（param_1；体=FUN_6f2e45e0 caller〔e0286b callers 直证〕——直切族同族通道）"),
];

/// CampaignMenu 槽3 11 case 全表（{0,1,2,8,0xe,0xf,0x10,0x11,0x13,0x14,0x15}；
/// E-0123 摘要逐行转录；E-0102 Known 集同口径）。
pub const CAMPAIGN_CASES: [CaseEntry; 11] = [
    fdf(0x00, "BackButton", 0, Confidence::Definite,
        "inline 装载分叉：DAT_6fbe5388 教程/战役旗→FUN_6f2ec5e0 / FUN_6f2ebb80（0x40c 分叉）；callee〔e0286b〕：-1 全序=注册表停+FUN_6f7c0c20(0)+FUN_6f09dd80+FUN_6f76ecd0 档案重挂+FUN_6f2ee7a0(-1)、-2=FUN_6f2ee7a0(-2)；FUN_6f2ee7a0=mode 写 glue+0x3d8 双站〔-1 不直切+timer tag0x13 延迟路/-2=FUN_6f2e5ca0 直切+屏乐 tag0x11〕"),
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

/// CustomCampaignMenu Cancel case 号（E-0123 行：case0x01 Cancel=
/// `FUN_6f1cb4e0`+音频 tag4+**`FUN_6f2e41c0(4)` 切屏**——实参 4=SinglePlayerMenu，
/// 与 VR/LS Cancel `FUN_6f2e4290(4)` 同值目标）。
pub const CUSTOM_CAMPAIGN_CANCEL_CASE: u32 = 0x01;

/// Skirmish Cancel case 号（e0286b 体级：case0x0c=FUN_6f2c8cd0——
/// 门 (this+0x1d4&1)==1 → `FUN_6f2e45e0(4)` 直切族第四员〔目标写 +0x270 槽+
/// 离场旗清 DAT_6fb662e8&=~1+FUN_6f7c0c20(0)+屏乐+FUN_6f30ecd0〕——实参 4=
/// SinglePlayerMenu，与 VR/LS/CustomCampaign Cancel 同值目标）。
pub const SKIRMISH_CANCEL_CASE: u32 = 0x0c;

/// Skirmish Play case 号（case0x0b=FUN_6f2da110 开始游戏→E-0229 面2 Play 链
/// 十站→启动体 FUN_6f2848d0〔e0212j 体级：map 名→Ordinal_289 在档检查→
/// FUN_6f1ce0f0/6f1ce170 开档链→FUN_6f051310+FUN_6f2e9790→**FUN_6f2e6520=
/// SetScreen(1)**→0x80000 cinematic 门分岔〕——装载屏真实入口）。
pub const SKIRMISH_PLAY_CASE: u32 = 0x0b;

/// Campaign BackButton 两跳链常量族（E-0286b×E-0191；w37 R3）。
pub mod campaign_back {
    /// case0 BackButton callee 尾（FUN_6f2ec5e0→FUN_6f2ee7a0(-1)：mode 写
    /// `glue+0x3d8` 双站〔DAT_6fb69018+域〕+屏乐淡出+arm tag0x13 布防站）。
    pub const CALLEE: u32 = 0x6f2e_e7a0;
    /// case0x13 入口门体（FUN_6f2ce650：`+0x3d8==-1`⇒拆卸支〔四派生帧隐+
    /// arm tag0x15〕；≥0⇒Mission%d/OpenCinematic/Background 装载支）。
    pub const MISSION_GATE: u32 = super::FN_CAMPAIGN_MISSION_LOAD;
    /// case0x15 切屏体（FUN_6f2e4170 直切族——参数=(教程旗!=0)*2+4）。
    pub const SWITCH_CASE: u32 = 0x15;
    /// 直切目标缺省（教程旗=DAT_6fbe5388 运行期读数未证——false 支 4=
    /// SinglePlayerMenu；true 支 +2=6，注记不猜）。
    pub const TARGET: u8 = 4;
}

/// Campaign BackButton case 号（case0：DAT_6fbe5388 教程/战役旗分叉
/// FUN_6f2ec5e0/FUN_6f2ebb80（0x40c 分叉）——两 callee 尾归
/// [`campaign_back::CALLEE`](-1/-2)）。
pub const CAMPAIGN_BACK_CASE: u32 = 0x00;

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
