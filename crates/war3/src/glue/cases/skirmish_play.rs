//! Skirmish Play→启动体深语义静态时序（E-0229 面2：Play 链十站+旗标打包位表+通道键族+CTestGameSetup switch+布防面板）。
use super::*;

// ---------------------------------------------------------------------------
// 第十三面：Skirmish Play→启动体深语义静态时序（E-0229 面2⑤⑥⑦⑧；2026-11-13
// 对象数据班·刀F3 追加段——既有 SKIRMISH_CASES 15 case 表零改动，Play 链
// 深语义以本节追加表承载）。
//
// 证据：E-0229 面2（主契约——Skirmish 屏 Play 按钮到 FUN_6f2848d0/
// FUN_6f2856d0 的静态连线铺满+会话命令通道注册面板字节级定案；raw
// `evidence/raw/out-20261113120327-e0229a-discovery-wp92.json` 等 3 份，
// Game.dll e04d1716）+ 查库引用：E-0123（本模块 SKIRMISH_CASES case0x0b
// Play=11→FUN_6f2da110 在档互证）、E-0212（mapload::loadchain 装载序锚族
// ——启动段三锚跨模块互证）、E-0214（FUN_6f2d8a60 请求对象家族契约同构）、
// E-0109（FUN_6f30eda0=6f04efb0+6f311ae0 通知原语/CNetGlue RTTI 族）、
// E-0147/E-0149（未定义区双孪生/就绪门开篇体/FUN_6f30e020 dispatcher）、
// E-0102（事件注册对）。
//
// 只做静态时序模型：链节点表/旗标打包位表/通道键族普查表/CTestGameSetup
// 模式 switch 表/两 handler 布防面板/game_session 装载接点对照。运行期
// 时序（通道泵派发环、面板消费侧）不实现；未证环节见
// [`SKIRMISH_PLAY_PENDING`]（不猜，零回退实现）。
// ---------------------------------------------------------------------------

use crate::mapload::loadchain;

/// Skirmish Play 处理器 FUN_6f2da110（=SKIRMISH_CASES case0x0b
/// PlayGameButton handler，E-0123/E-0229 互证；事件号 11=PlayGame）。
pub const FN_SKIRMISH_PLAY: u32 = 0x6f2d_a110;
/// Play 可见门（E-0229 ⑤ 体级：`FUN_6f0be360(1)`=`[this+0x1d4]` 位测）。
pub const FN_PLAY_VIS_GATE: u32 = 0x6f0b_e360;
/// 可见门源字段（`this+0x1d4`）。
pub const PLAY_VIS_GATE_FIELD: u32 = 0x1d4;
/// Play 地图门（E-0229 ⑤ 体级：`FUN_6f292200()`=`FUN_6f291e10()` 地图项
/// 非空且 `+0x48∉{5,6}`）。
pub const FN_PLAY_MAP_GATE: u32 = 0x6f29_2200;
pub const FN_PLAY_MAP_GATE_INNER: u32 = 0x6f29_1e10;
/// 地图项 mode 偏移（`+0x48`）与拒绝值集（∈{5,6} 拒）。
pub const PLAY_MAP_GATE_MODE_OFF: u32 = 0x48;
pub const PLAY_MAP_GATE_REJECT: [u32; 2] = [5, 6];
/// Play 失败面（E-0229 ⑤：弹窗 FUN_6f090b00(0x200)+错误框
/// FUN_6f29e8f0(0,0,0,4,1)——E-0144 Options/E-0123 VR OK 同族）。
pub const FN_PLAY_POPUP: u32 = 0x6f09_0b00;
pub const FN_PLAY_ERROR_BOX: u32 = 0x6f29_e8f0;

/// Play 旗标打包器 FUN_6f2c1510（E-0229 ⑤；callers={FUN_6f2cd000 LMCreate
/// Play 主路, FUN_6f2cd6f0, FUN_6f2da110 Skirmish Play}——LMCreate/Skirmish
/// 共用；Skirmish 调用形 `FUN_6f2c1510(2,0,0,&this+0x2d4,buf)`）。
pub const FN_PLAY_FLAG_PACKER: u32 = 0x6f2c_1510;
pub const PLAY_FLAG_PACKER_CALLERS: [u32; 3] = [0x6f2c_d000, 0x6f2c_d6f0, 0x6f2d_a110];
/// 组位源字段（`this+0x1d4`，`FUN_6f0be360(0x20)` 五连读）。
pub const PLAY_FLAG_GROUP_FIELD: u32 = 0x1d4;
/// 组位五连读位集（位命中即并入旗标）。
pub const PLAY_FLAG_GROUP_BITS: [u32; 5] = [0x600, 0x40, 0x10000, 0x40000, 0x20000];
/// 速度档字段（`[[this+0x198]+0x1f0]`）。
pub const PLAY_FLAG_SPEED_FIELD: u32 = 0x198;
/// 观察者类型字段（`[[this+0x19c]+0x1f0]`）。
pub const PLAY_FLAG_OBSERVER_FIELD: u32 = 0x19c;
/// 档位取值子偏移（`+0x1f0`）。
pub const PLAY_FLAG_SETTING_SUBOFF: u32 = 0x1f0;
/// 速度档→并入位（0x400000=第三档位）。
pub const PLAY_FLAG_SPEED_MAP: [(u32, u32); 3] = [(0, 0x30), (1, 0x20), (2, 0x400000)];
/// 观察者类型→并入位。
pub const PLAY_FLAG_OBSERVER_MAP: [(u32, u32); 4] = [(0, 8), (1, 1), (2, 2), (3, 4)];

/// Skirmish Play 装载请求填充体 FUN_6f2d8970（E-0229 ⑤ 体级全解；唯一
/// caller=FUN_6f2da110；`c2 24 00`=9 参 stdcall）。门 `param_3&0x200`→
/// `Ordinal_289(0,path,1)`/else `FUN_6f76ed90()`——与 E-0212 锚①〔mapload
/// `loadchain::FN_SESSION_REQUEST`〕**同形非同址**；0x200 位=mapload
/// `loadchain_flow::SESSION_GATE_BIT` 同位。
pub const FN_PLAY_REQUEST_FILL: u32 = 0x6f2d_8970;
/// 请求门 0x200 位（E-0229 ⑤/E-0212 锚①同形面）。
pub const PLAY_REQUEST_GATE_BIT: u32 = 0x200;
/// 无参安装根探测门体（else 支）。
pub const FN_PLAY_REQUEST_ROOT_PROBE: u32 = 0x6f76_ed90;
/// 请求对象字段族（E-0229 ⑤；E-0214 FUN_6f2d8a60 家族契约同构。
/// 行=(偏移, 语义)）。
pub const PLAY_REQUEST_FIELDS: [(u32, &str); 9] = [
    (0x0, "+0=param_1"),
    (0x4, "+4=param_8"),
    (0x8, "+8=param_5(byte)"),
    (0xc, "+0xc=param_3"),
    (0x10, "+0x10=param_4(旗标)"),
    (0x14, "+0x14=路径缓冲(0x104)"),
    (0x118, "+0x118=param_9(缺省 FUN_6f090b00(0x10))"),
    (0x128, "+0x128=param_6"),
    (0x12c, "+0x12c=param_7"),
];
/// 路径缓冲容量（+0x14 起 0x104——260B 栈规约同
/// `loadchain::GLOBAL_MAP_PATH` 口径）。
pub const PLAY_REQUEST_PATH_CAP: u32 = 0x104;
/// EvtTimer 布防对（`[this+4]!=0` 时 `FUN_6f7c0f10`+`FUN_6f7c0c20(0)`）。
pub const FN_EVTTIMER_ARM_A: u32 = 0x6f7c_0f10;
pub const FN_EVTTIMER_ARM_B: u32 = 0x6f7c_0c20;

/// 会话通道通知原语 FUN_6f30eda0（=FUN_6f04efb0 TLS 会话解析+FUN_6f311ae0
/// 通知原语，E-0109 定案复核）。Play 链第四站：请求登记后
/// `FUN_6f30eda0(*this,0)+FUN_6f30e610()`。
pub const FN_SESSION_NOTIFY: u32 = 0x6f30_eda0;
/// 会话信息装配体 FUN_6f30e610（E-0213 raw k 体在库）。
pub const FN_SESSION_INFO_ASSEMBLE: u32 = 0x6f30_e610;
/// 会话通道发送原语 FUN_6f30ed20（=FUN_6f04efb0+FUN_6f3119c0 姊妹原语）。
/// 调用形（字节）：`mov ecx,<键 0x4009xxxx>; mov edx,<值>; push <a>;
/// push <b>; call`（E-0229 ⑥）。
pub const FN_SESSION_SEND: u32 = 0x6f30_ed20;
/// FUN_6f30ed20 callers 18 站（E-0229 ⑥ 普查全表；键→值均为通道发送形）。
pub const SESSION_SEND_CALLERS: [u32; 18] = [
    0x6f25_37d0,
    0x6f26_c480,
    0x6f28_3320,
    0x6f28_3430,
    0x6f28_3860,
    0x6f28_39c0,
    0x6f28_3a90,
    0x6f28_3af0,
    0x6f28_3d80,
    0x6f28_3dc0,
    loadchain::FN_START_BODY,
    0x6f28_4f90,
    0x6f28_5570,
    0x6f28_55c0,
    FN_SESSION_LAUNCH_HOST,
    0x6f30_ed60,
    0x6f30_ede0,
    0x6f35_51a0,
];

/// 会话命令通道键族普查（E-0229 ⑥：`mov ecx,<键>` imm32 形全 .text 计数，
/// 键域 0x40090072..0x40090081；**0x40090080 零命中未列**）。高频三键
/// 78/7d/81=Glue 带送/带送/通知族；测试以 Game.dll 活档字节扫描逐键复算
/// 对表（全量非抽查）。
pub const CHANNEL_KEY_CENSUS: [(u32, u32); 15] = [
    (0x4009_0072, 8),
    (0x4009_0073, 79),
    (0x4009_0074, 12),
    (0x4009_0075, 2),
    (0x4009_0076, 3),
    (0x4009_0077, 3),
    (0x4009_0078, 29),
    (0x4009_0079, 10),
    (0x4009_007a, 11),
    (0x4009_007b, 2),
    (0x4009_007c, 4),
    (0x4009_007d, 31),
    (0x4009_007e, 9),
    (0x4009_007f, 6),
    (0x4009_0081, 29),
];

/// 会话启动编排宿主 FUN_6f2856d0（E-0229 ⑥⑦：BN 魔数门 FUN_6f30e2d0+
/// BNET∧5 专用序〔cb-C param_3=5 支〕；尾部注册面板见
/// [`LAUNCH_PANEL_ARMING`]；callers=cb 三体 e8 直调三站）。
pub const FN_SESSION_LAUNCH_HOST: u32 = 0x6f28_56d0;
/// BN 魔数门（E-0229 ⑧；E-0213 raw k 体在库）。
pub const FN_BN_MAGIC_GATE: u32 = 0x6f30_e2d0;
/// cb 直呼三体（E-0229 ⑥：未定义代码区 0x6f284680..0x6f2847e5，桥
/// info/asm isError+resolve not_in_procedure 如实记档——E-0147 未决5 同域，
/// 零桥字节为证）。行=(体区间起, call 站, push 三元组 (a1,a2,mode))；第
/// 三栈参=FUN_6f2856d0 param_3 分流位 {3,3,5}（cb-C=5 走 BN∧5 专用启动序支）。
pub const CB_TRIPLE: [(u32, u32, (u32, u32, u32)); 3] = [
    (0x6f28_4680, 0x6f28_46d0, (1, 1, 3)),
    (0x6f28_4740, 0x6f28_4780, (0, 0, 3)),
    (0x6f28_47a0, 0x6f28_47e0, (1, 0, 5)),
];
/// FUN_6f2856d0 尾部注册面板布防表（E-0229 ⑥ 字节级；`85 db 74 6e` 门
/// @0x6f285956=变量非零才装面板）。行=(键, param_2 支(true=esi≠0), 处理器
/// VA, 注记)；序=面板字节序。键 0x4009007e 为 L2 汇合单发送站——按
/// param_2 二选一装 edx：==0 支=FUN_6f2848d0 启动体（≠0 支=FUN_6f284f90
/// BN 路，未决⑥）。键 79 在两支各一送（==0 支续用面板头 ecx 未重载——
/// e0229 文字「键 7a 续用」按活档字节=79 续用、7a 为其后显式 mov，字面
/// 歧义以字节为准，机制结论不变）。
pub const LAUNCH_PANEL_ARMING: [(u32, bool, u32, &str); 6] = [
    (0x4009_0079, true, 0x6f28_51a0, "≠0 支首送 FUN_6f2851a0"),
    (0x4009_007a, true, 0x6f28_5370, "≠0 支 twinA"),
    (
        0x4009_007e,
        true,
        0x6f28_4f90,
        "L2 汇合送（≠0 支 edx=FUN_6f284f90）",
    ),
    (0x4009_0079, false, 0x6f28_5340, "==0 支首送（键 79 续用）"),
    (0x4009_007a, false, 0x6f28_5400, "==0 支 twinB"),
    (
        0x4009_007e,
        false,
        loadchain::FN_START_BODY,
        "L2 汇合送（==0 支 edx=启动体 FUN_6f2848d0）",
    ),
];
/// 尾面板门字节站（`85 db 74 6e`；本刀活档字节复核定站）。
pub const LAUNCH_PANEL_GATE_SITE: u32 = 0x6f28_5956;

/// FUN_6f2847f0 就绪门开篇体（E-0229 ⑥/E-0147 复核：头两 call
/// 0x6f281672/0x6f2816ad 就绪族〔e0229 转录，本刀未字节锚〕→自注册发送
/// 连 `push [esi+0x10]; mov edx,<fn>; mov ecx,<键>; call 6f30ed20`）。
/// 前三行=e0229「三连」在列；第四行=**本刀活档字节复核增补**（e0229 列外
/// 第四送 FUN_6f284f90@键 0x4009007e，`ba`@0x6f284836+`b9`@0x6f28483b 连
/// 形同三连、与尾面板键 7e 同族）——登记归 E-0229 归属窗复核，语义不猜。
pub const READY_GATE_OPENER: u32 = 0x6f28_47f0;
/// 头就绪族 call 对（e0229 ⑥ 转录；未字节锚）。
pub const READY_GATE_READY_CALLS: [u32; 2] = [0x6f28_1672, 0x6f28_16ad];
/// 行=(处理器 VA, 键, e0229 三连在列)。
pub const READY_GATE_ARMING: [(u32, u32, bool); 4] = [
    (0x6f28_5370, 0x4009_007a, true),       // twinA
    (READY_GATE_OPENER, 0x4009_0081, true), // self 自注册
    (0x6f28_51a0, 0x4009_0079, true),
    (0x6f28_4f90, 0x4009_007e, false), // 本刀字节复核增补
];

/// cb 注册宿主对（E-0229 ⑥；Glue 带送 cb-B/cb-C@键 0x40090078）。
/// FUN_6f283430（callers={FUN_6f2c4280, FUN_6f2d63f0}——glue 屏带）体=
/// 名字拷贝 0x10+FUN_6f7705b0+FUN_6f840180+双送 cb-B（栈参 {0,0}/{1,0}）；
/// FUN_6f283dc0 体=自送（`mov edx,self; mov ecx,0x40090072; push
/// [this+0x10]; call FUN_6f30f9a0`）→`[this+0x14]==1` 时送 cb-C@键
/// 0x40090078（FUN_6f30ed20 形）。
pub const FN_CB_REG_HOST_GLUE: u32 = 0x6f28_3430;
pub const FN_CB_REG_HOST_SELFSEND: u32 = 0x6f28_3dc0;
pub const CB_REG_HOST_GLUE_CALLERS: [u32; 2] = [0x6f2c_4280, 0x6f2d_63f0];
pub const CB_B_VA: u32 = 0x6f28_4730;
pub const CB_C_VA: u32 = 0x6f28_4790;
pub const CB_REG_SELF_KEY: u32 = 0x4009_0072;
pub const CB_REG_CB_KEY: u32 = 0x4009_0078;

/// CTestGameSetup 模式 switch 器 FUN_6f2844c0（E-0229 ⑦：vtable 槽
/// 0x6f9756e4，COL 0x6fa7e8a8→TD 0x6fb89104→`.?AVCTestGameSetup@@`；零直呼
/// =经表媒介调用）。`switch([param_1+8])` 六支，跳表 0x6f284514。
pub const FN_TESTGAMESETUP_SWITCH: u32 = 0x6f28_44c0;
pub const CTESTGAMESETUP_VT_SLOT: u32 = 0x6f97_56e4;
pub const CTESTGAMESETUP_JMPTABLE: u32 = 0x6f28_4514;
pub const CTESTGAMESETUP_MODES: [(u32, u32); 6] = [
    (0, 0x6f28_4120),
    (1, 0x6f28_46e0),
    (2, 0x6f28_4550),
    (3, 0x6f28_5080),
    (4, 0x6f28_4c30),
    (5, 0x6f28_48a0),
];
/// 姊妹 switch 器（E-0229 ⑦；E-0109 RTTI 族就地落槽；中继槽面未逐槽=
/// 形状级）。FUN_6f2843d0=CNetGlueGameSetup（10 项 vt+0x18..0x3c 中继）、
/// FUN_6f284470=CNetGlueTeamGameSetup（4 项中继）。
pub const FN_NETGLUE_GAMESETUP_SWITCH: u32 = 0x6f28_43d0;
pub const NETGLUE_GAMESETUP_VT: u32 = 0x6f97_5564;
pub const NETGLUE_GAMESETUP_RELAY_COUNT: u32 = 10;
pub const FN_NETGLUE_TEAMGAMESETUP_SWITCH: u32 = 0x6f28_4470;
pub const NETGLUE_TEAMGAMESETUP_VT: u32 = 0x6f97_55d8;
pub const NETGLUE_TEAMGAMESETUP_RELAY_COUNT: u32 = 4;

/// CTestGameSetup 模式 1 设置体 FUN_6f2846e0（E-0229 ⑦ 体级；switch[1] 支
/// 侧路，非 Play 链主行站）：cb-A `FUN_6f284590(param_1)`（体 240B：
/// FUN_6f30fa20(0)/(1) 注销对+`[param+0x14]`∈{0,5}→弹窗 0x100+
/// FUN_6f29e8f0 错误框+FUN_6f30d6f0 拆除 / ==1→FUN_6f30eda0 通知+
/// FUN_6f30f960）→**`mov dword [0x6fb69028],2`**（写站@0x6f2846f6，游戏
/// 模式全局=2——同址=`GAME_MODE_WRITE_POINTS`/`GLOBAL_SCREEN_REQUEST_VA`
/// 家族）→键 0x40090081 通知（值 5）→`[this+0x258]=1`。
pub const FN_TESTGAMESETUP_MODE1: u32 = 0x6f28_46e0;
/// cb-A（FUN_6f284590，体 240B）。
pub const FN_CB_A: u32 = 0x6f28_4590;
/// 模式 1 写游戏模式全局值。
pub const MODE1_GAME_MODE_VALUE: u32 = 2;
/// 模式 1 写站字节锚（`c7 05 28 90 b6 6f 02 00 00 00`@0x6f2846f6；
/// 本刀活档字节复核定站）。
pub const MODE1_GAME_MODE_WRITE_SITE: u32 = 0x6f28_46f6;
/// 模式 1 通知键/值（`mov edx,5`@0x6f284700+`mov ecx,0x40090081`
/// @0x6f284708+`call FUN_6f30eda0`）。
pub const MODE1_NOTIFY_KEY: u32 = 0x4009_0081;
pub const MODE1_NOTIFY_VALUE: u32 = 5;
/// 模式 1 就绪字段（`[this+0x258]=1`）。
pub const MODE1_READY_FIELD: u32 = 0x258;

/// FUN_6f2848d0 引用站（E-0229 ⑦ xrefs 复核；`mov edx,imm32` 通道发送值
/// 形态——全段零 dword 取址、无静态函数指针表）：0x6f284908=体内自送
/// （其后 `mov ecx,0x4009007e`@0x6f28490d）、0x6f2859a5=FUN_6f2856d0 尾
/// 面板 ==0 支 edx 装载站。
pub const START_BODY_SEND_SITES: [u32; 2] = [0x6f28_4908, 0x6f28_59a5];

/// Skirmish Play→启动体静态链节点表（E-0229 ⑧ 静态链全图逐站转录；序=
/// 静态链**拓扑序**，非运行期时序声明）。行=(站 VA, 站名, 语义)；启动段
/// 三锚跨模块引用 `crate::mapload::loadchain` 既有常量（同址互证，不重复
/// 定义）。
pub const SKIRMISH_PLAY_CHAIN: [(u32, &str, &str); 10] = [
    (
        DISPATCH_SKIRMISH,
        "Skirmish 屏",
        "CSkirmish 槽3（0x6f2d2ec0）Play 事件 11=PlayGame（E-0102/E-0123；=本模块 SKIRMISH_CASES case0x0b）",
    ),
    (
        FN_SKIRMISH_PLAY,
        "Play 处理器",
        "FUN_6f2da110：可见门 FUN_6f0be360(1)+地图门 FUN_6f292200→旗标打包 FUN_6f2c1510(2,0,0,…)",
    ),
    (
        FN_PLAY_REQUEST_FILL,
        "请求填充",
        "FUN_6f2d8970：9 参请求填充（门 289/6f76ed90）+EvtTimer 布防对 FUN_6f7c0f10/6f7c0c20(0)",
    ),
    (
        FN_SESSION_NOTIFY,
        "通道通知",
        "FUN_6f30eda0(*this,0)+FUN_6f30e610()：请求登记后通道通知/信息装配",
    ),
    (
        FN_SESSION_SEND,
        "通道键族",
        "FUN_6f30ed20 发送原语×会话命令通道 0x4009xxxx 键族；FUN_6f283430/FUN_6f283dc0 Glue 带送 cb-B/cb-C@0x40090078",
    ),
    (
        CB_TRIPLE[0].0,
        "cb 直呼段",
        "cb 三体（未定义区 0x6f284680..0x6f2847e5，零桥字节）e8 直调 FUN_6f2856d0(param_3∈{3,3,5})",
    ),
    (
        FN_SESSION_LAUNCH_HOST,
        "启动编排",
        "FUN_6f2856d0：BN 魔数门 FUN_6f30e2d0+BNET∧5 专用序+尾面板键 0x4009007e 二选一；CTestGameSetup switch[1]→FUN_6f2846e0 侧路（cb-A+模式全局=2+键 0x40090081 通知值5→FUN_6f2847f0 就绪门开+自注册）",
    ),
    (
        loadchain::FN_START_BODY,
        "启动体",
        "FUN_6f2848d0：路径门+8 文件双校验+SetScreen(1 Loading)+FUN_6f1c5bb0（=mapload 锚② A2-6）",
    ),
    (
        loadchain::FN_WORLD_START,
        "世界启动",
        "FUN_6f1c5bb0（=mapload A2-8）",
    ),
    (
        loadchain::FN_WORLD_INIT,
        "世界初始化",
        "FUN_6f76e960（=mapload A2-9）；前带 FUN_6f76e800→FUN_6f756c00 对象数据走查（E-0229 增补面2-B）",
    ),
];

/// game_session::LoadSession 装载触发接点对照（结构对照+文字注记；不修改
/// game_session 模块）。**文字注记**：Play 链把控制权交装载序的交点=键
/// 0x4009007e 上的 FUN_6f2848d0 启动体——`game_session::LoadSession::run`
/// 的全部 [`game_session::LoadStage`] 是该体及其下游（装载核
/// `loadchain::FN_LOAD_CORE`/世界初始化 `loadchain::FN_WORLD_INIT`）内部的
/// headless 重演；「存在门先于开档」序依据=锚②启动体头段（game_session
/// LoadStage 文档同锚）。行=(LoadStage 名, 引擎锚 VA, 注记)；VA=0 行=无
/// 引擎锚的产品面。
pub const GAME_SESSION_STAGE_ANCHORS: [(&str, u32, &str); 7] = [
    (
        "Locate",
        loadchain::FN_START_BODY,
        "锚②启动体头段路径门（Play 链第 8 站同体）",
    ),
    (
        "Open",
        loadchain::FN_NESTED_OPEN,
        "嵌套 MPQ 开档（装载核内，A3-10）",
    ),
    ("ReadInfo", loadchain::FN_W3I_PARSER, "w3i 解析核（A3-13）"),
    (
        "Checksums",
        loadchain::FN_ROTATE_HASH_ORCH,
        "8 扩展名双校验编排（A4-14；SHA-1 编排=FN_SHA1_ORCH）",
    ),
    (
        "ReadTerrain",
        crate::mapload::w3e_engine::FN_LOAD,
        "w3e 读翼（E-0212 刀15 定谳 FUN_6f72ee70）",
    ),
    (
        "ReadScript",
        0,
        "无引擎装载锚（产品面；E-0212 未决⑦——game_session 同口径）",
    ),
    (
        "CreateSession",
        loadchain::FN_WORLD_INIT,
        "会话创建（模型相位；引擎侧=世界初始化域）",
    ),
];

/// 未证环节显式登记（E-0229 未决4/5/6+运行期面；不猜，零回退实现）。
pub const SKIRMISH_PLAY_PENDING: [&str; 5] = [
    "通道接收端派发环：FUN_6f3119c0/FUN_6f311ae0 下游键→处理器注册表结构与泵站（E-0229 未决4；本面证到「发送值=函数指针入通道」层）",
    "cb 三体/cb-B/cb-C 的 param_1/param_2 寄存器实参源（usercall ECX/EDX 上游赋值链）与 lea ecx,[edi+0x19]/[edi+0x34] 域语义（E-0229 未决5）",
    "twin handlers FUN_6f2851a0/0x6f285340/0x6f284f90/0x6f285400 逐体（面板发送值的消费侧语义；E-0229 未决6）",
    "FUN_6f2847f0 头就绪族 call 对（0x6f281672/0x6f2816ad，e0229 ⑥ 转录未字节锚）与第四送（FUN_6f284f90@键 0x4009007e 本刀字节复核增补）——归 E-0229 归属窗复核",
    "运行期时序（通道泵实际派发次序/装载时序/BN 会话行为；本面=静态链拓扑序，非运行期声明）",
];

/// 按键查键族普查计数（未列键=0——0x40090080 零命中）。
pub fn channel_key_count(key: u32) -> u32 {
    CHANNEL_KEY_CENSUS
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, c)| *c)
        .unwrap_or(0)
}

/// 按模式号查 CTestGameSetup switch 目标。
pub fn testgamesetup_mode_target(mode: u32) -> Option<u32> {
    CTESTGAMESETUP_MODES
        .iter()
        .copied()
        .find(|(m, _)| *m == mode)
        .map(|(_, t)| t)
}

/// 按 VA 查 Play 链节点行。
pub fn skirmish_play_chain_node(va: u32) -> Option<(u32, &'static str, &'static str)> {
    SKIRMISH_PLAY_CHAIN.iter().copied().find(|n| n.0 == va)
}
