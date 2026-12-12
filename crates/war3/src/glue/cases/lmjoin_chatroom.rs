//! LMJoin+GameChatroom case 域（E-0158/E-0125：14+19 case）。
use super::*;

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

/// 倒计时武装体（case6）`FUN_6f2d3950`（E-0341 事实③＋增补 EV2 事实⑨：
/// 臂头 `FUN_6f28d4d0(0)` ECX=`[屏+0x1f8]` 屏内嵌面板实例＝`[面板+0x190]=0`＋
/// `FUN_6f28eb00(0x1d,0)` 广播；tag2 1.0f→`[屏+0x1c0]` 自重臂；`FUN_6f30e890()`
/// 非 0 才布防 tag3 6.0f→`[屏+0x1dc]` 保险；唯一 caller＝分派器 case6；
/// COUNTDOWN-W R205 消费）。
pub const FN_COUNTDOWN_ARM: u32 = 0x6f2d_3950;
/// 倒计时 tick 体（case2）`FUN_6f2dd3d0`（E-0341 事实③＋增补 EV2 事实⑨：
/// +0x1bc 计数、remaining=6.0f−counter、TIMER_COUNTDOWN 取串→CTextArea
/// +0x1fc 追加→ChatroomTimerTick 播音→1.0f 自重臂；at3＝`vt+0x10c(0)` on
/// `[+0x218]`、at2＝广播面 on `[+0x1f8]`（两站 `0x6f2dd477/84` 面板传参）；
/// 0x6f2dd3d0..0x6f2dd50d）。
pub const FN_COUNTDOWN_TICK: u32 = 0x6f2d_d3d0;
/// 倒计时超时支（case3）`FUN_6f2d59c0`→`FUN_6f30f960`（+0x610 域门→
/// `FUN_6f852150`；体级闭＝3 指令尾虚派发 `[provider+0x2b4]` 组件 vt 槽13
/// 〔E-0341 增补 EV2 事实⑦〕；组件＝Net::NetClient 薄对象〔EV3 事实⑫〕；
/// 产品登记不承载）。
pub const FN_COUNTDOWN_TIMEOUT: u32 = 0x6f2d_59c0;
/// CGameChatroom 主虚表 slot3 槽址 `0x6f982f88`（＝主表 `0x6f982f7c`+0xc＝
/// 分派器 `0x6f2d1b70` 存放位；MENU-W13 R209 收口：EV22「分派器注册数据引用
/// ＝观察者接口表 slot4」与 EV2「普查伪影候选」两读均收——`.text` 字节普查
/// 0 站维持＝虚表槽无需代码引用，非注册引用；机械算术＝EV2 事实⑥ 主表直读
/// ＋EV3 事实⑬ COL/vtable 布局读法）。
pub const CCHATROOM_MAIN_VT_SLOT3_ADDR: u32 = 0x6f98_2f88;
/// CGameChatroom 主虚表 COL 指针 `0x6f982f78`（=0x6fa812b0＝COL，offset=0→
/// TD `.?AVCGameChatroom@@`；EV22「表首槽」读法勘正＝E-0341 增补 EV2 事实⑥）。
pub const CCHATROOM_VT_COL_PTR: u32 = 0x6f98_2f78;
/// CGameChatroom 主虚表 `0x6f982f7c`（EV2 事实⑥ RTTI 定谳：分派器
/// `0x6f2d1b70`＝主表 slot3；28 槽直读 slot0=0x6f031fb0 shim、slot21=ESC、
/// slot27=0x6f2d7160——e0338 S3 屏族六槽形全同）。
pub const CCHATROOM_MAIN_VT: u32 = 0x6f98_2f7c;
/// 屏 11 slot55 三名串三绑定（E-0341 增补 EV2 事实⑨：`FUN_6f2c3700` 按名查
/// ＋`FUN_6f0bf020(evt,frame,1)` 注册——StartGameButton evt0/CancelButton
/// evt1＝e0325 注册对；字段存站 `0x6f2bcffd/0x6f2bd00a/0x6f2bd010`；名串
/// VA `0x6f983280/0x6f979814/0x6f983290`。班中勘误记档＝ev2f 解析曾按 raw
/// 索引误标 +0x218="StartGameBackdrop"，零桥探针以文件字节定谳＝
/// CancelButton（e0325「CancelButton(1)」对齐））。
pub const CCHATROOM_NAME_FIELD_BINDINGS: [(&str, u32); 3] = [
    ("StartGameButton", 0x214),
    ("CancelButton", 0x218),
    ("StartGameBackdrop", 0x210),
];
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
        "Start=开始游戏（1475B：FUN_6f2820b0/2821e0/286d40/286d60/287280 队伍对象族+FUN_6f30d5c0/e890 网络；合法支 vt+0x10c(0) on [+0x214]=StartGameButton＝清焦点位〔EV2 事实⑨；e0338 S6 勘正裁定＝EV3 事实⑯〕）",
    ),
    fdf(
        0x01,
        "CancelButton",
        0x6f2c_8c90,
        Confidence::Definite,
        "Cancel（86B：FUN_6f2e4220+FUN_6f30d770；退房第一跳 FUN_6f2e4220 双拆 [+0x1c0]/[+0x1dc] 双倒计时定时器＝退房即清倒计时〔EV2 事实⑨；e0338 S6 链字节落位〕）",
    ),
    nonfdf(
        0x02,
        FN_COUNTDOWN_TICK,
        Confidence::Definite,
        "倒计时 tick 体（E-0341 事实③ 勘正：+0x1bc 计数/remaining=6−counter/TIMER_COUNTDOWN→CTextArea +0x1fc 追加+ChatroomTimerTick 播音+1.0f 自重臂；at3=vt+0x10c(0) on [+0x218]=CancelButton 清焦点位、at2=广播面 on [+0x1f8] 面板〔EV2 事实⑨〕；旧读「确认族弹窗」作废）",
    ),
    nonfdf(
        0x03,
        FN_COUNTDOWN_TIMEOUT,
        Confidence::Definite,
        "倒计时超时支（E-0341 事实③ 勘正：FUN_6f2d59c0→FUN_6f30f960→FUN_6f852150，+0x610 域门；FUN_6f852150 体级闭＝尾虚派发 [provider+0x2b4]=Net::NetClient vt 槽13〔EV2 事实⑦/EV3 事实⑫；EV4 事实⑰⑳：slot13 走查门 [sess+0x130]∈[4,6)＝4 入房装载/5 倒计时中/6 装载完成（衍生命名）∧[+0x244] 远端会话旗≠0→推 H→C 0x20〕；旧读「注销族」作废）",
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
        FN_COUNTDOWN_ARM,
        Confidence::Definite,
        "倒计时武装（E-0341 事实③ 勘正：FUN_6f28d4d0(0) ECX=[屏+0x1f8] 面板+1.0f tag2 自重臂→[+0x1c0]+FUN_6f30e890() 非 0 才布防 6.0f tag3 保险→[+0x1dc]〔EV2 事实⑨〕；旧读「聊天/网络」作废）",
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
