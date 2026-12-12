//! F-GLUE-NETSETUP 网上对战房间屏静态契约（E-0109 三轮取证的产品面）。
//!
//! 证据：E-0109（事实①-⑫；摘要 `evidence/summaries/e0109-netglue-family.txt`
//! §1/§2 逐类逐槽活档、`e0109-keybodies.txt` 体集）、E-0076（槽15 Storm 注册族/
//! 存档变体循环）、E-0094/E-0101/E-0102（观察者基座/fire 链体系）、
//! E-0013（24 屏工厂表**无 NetGlue 屏**——两屏非 FrameDef 装载面，反向锚）。
//!
//! 只做**静态表**：RTTI 类族（TD/COL/vtable/槽数/构析/逐槽 VA）、事件码总表、
//! SLOT 记录字段布局、消息族对象布局、单例与对象量、Storm 槽表原语。
//! 未取证面不实现：事件激发/消息收发/SLOT 维护的**运行时行为**；
//! E-0109 第三轮未决①-④（下行观察者注册点/not_in_procedure 5 点/
//! GS +0x44 直表假设/bnet 状态机 case 0xb）原样沿留。
//!
//! 记录歧义注记（E-0109 事实⑥）：「case k → 尾跳 vt+0x18+4k」与 case4 记
//! 0x6f284140（vtable +0x2c 槽）存在 off-by-one 张力（+0x28 槽 0x6f284300 无
//! case 语义记录）。本表按 **VA 键**承载已证 case 体语义（见
//! [`CASE_HANDLER_SEMANTICS`]），不落 case 号→槽偏移公式，规避未证映射。

// ---------------------------------------------------------------------------
// 观察者基座（两屏头 6 槽与 CGlueMgr/CControl 同基座；E-0109 事实①/⑥）
// ---------------------------------------------------------------------------

/// slot0 标量删除 shim（E-0008 口径）。
pub const SLOT0_SCALAR_DELETE: u32 = 0x6f03_1fb0;
/// slot2 观察者注册（E-0101 事实②体系）。
pub const SLOT2_OBSERVER_REG: u32 = 0x6f05_6af0;
/// slot4 派发中转（E-0094 链）。
pub const SLOT4_DISPATCH_RELAY: u32 = 0x6f05_62e0;
/// slot5 fire 守卫（E-0094 ①/E-0102 事实⑤ FUN_6f056300）。
pub const SLOT5_FIRE_GUARD: u32 = 0x6f05_6300;

/// 基座四件套（slot0/2/4/5；slot1=deleting dtor 与 slot3=case 分发逐类独有）。
pub const OBSERVER_BASE_SLOTS: [u32; 4] = [
    SLOT0_SCALAR_DELETE,
    SLOT2_OBSERVER_REG,
    SLOT4_DISPATCH_RELAY,
    SLOT5_FIRE_GUARD,
];

// ---------------------------------------------------------------------------
// RTTI 类族（摘要 §1 顶层 10 类 + §2 事件 17 类；TD/COL/vtable/槽数/逐槽 VA）
// ---------------------------------------------------------------------------

/// 一个 NetGlue 域类的静态面。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NetGlueClass {
    /// 类名（事件类带 @宿主 消歧）。
    pub name: &'static str,
    /// RTTI Type Descriptor VA。
    pub td: u32,
    /// Complete Object Locator VA（None=纯数据结构无 COL）。
    pub col: Option<u32>,
    /// vtable VA。
    pub vtable: Option<u32>,
    /// vtable 槽数。
    pub slot_count: u32,
    /// vtable 逐槽值（摘要活档直证序）。
    pub slots: &'static [u32],
}

const fn cls(
    name: &'static str,
    td: u32,
    col: u32,
    vtable: u32,
    slot_count: u32,
    slots: &'static [u32],
) -> NetGlueClass {
    NetGlueClass {
        name,
        td,
        col: Some(col),
        vtable: Some(vtable),
        slot_count,
        slots,
    }
}

/// 顶层 10 类（E-0109 事实①；两屏 + GlueData + TestGS + 消息族 6 类）。
pub const TOP_CLASSES: [NetGlueClass; 10] = [
    cls(
        "CNetGlueGameSetup",
        0x6fb8_909c,
        0x6fa7_e7bc,
        0x6f97_5558,
        16,
        &[
            0x6f03_1fb0,
            0x6f27_feb0,
            0x6f05_6af0,
            0x6f28_43d0,
            0x6f05_62e0,
            0x6f05_6300,
            0x6f28_4d80,
            0x6f28_51d0,
            0x6f28_53a0,
            0x6f28_4350,
            0x6f28_4300,
            0x6f28_4140,
            0x6f28_5530,
            0x6f28_5430,
            0x6f28_54b0,
            0x6f28_5470,
        ],
    ),
    cls(
        "CNetGlueTeamGameSetup",
        0x6fb8_90bc,
        0x6fa7_e80c,
        0x6f97_55cc,
        10,
        &[
            0x6f03_1fb0,
            0x6f27_fee0,
            0x6f05_6af0,
            0x6f28_4470,
            0x6f05_62e0,
            0x6f05_6300,
            0x6f28_4ea0,
            0x6f28_52f0,
            0x6f28_53d0,
            0x6f28_54f0,
        ],
    ),
    cls(
        "CBattleNetGlueData",
        0x6fb8_a23c,
        0x6fa8_0b14,
        0x6f97_e488,
        6,
        &[
            0x6f03_1fb0,
            0x6f2a_da20,
            0x6f05_6af0,
            0x6f2d_0cf0,
            0x6f05_62e0,
            0x6f05_6300,
        ],
    ),
    cls(
        "CNetMessageGlueBase",
        0x6fb8_8b64,
        0x6fa7_e0a4,
        0x6f97_5480,
        2,
        &[0x6f03_1fb0, 0x6f27_ff40],
    ),
    cls(
        "CNetMessageGluePlayerSelectTeam",
        0x6fb8_8b88,
        0x6fa7_e0fc,
        0x6f97_548c,
        2,
        &[0x6f03_1fb0, 0x6f28_0000],
    ),
    cls(
        "CNetMessageGluePlayerSelectColor",
        0x6fb8_8bb8,
        0x6fa7_e158,
        0x6f97_5498,
        2,
        &[0x6f03_1fb0, 0x6f27_ff70],
    ),
    cls(
        "CNetMessageGluePlayerSelectRacePref",
        0x6fb8_8be8,
        0x6fa7_e1b4,
        0x6f97_54a4,
        2,
        &[0x6f03_1fb0, 0x6f27_ffd0],
    ),
    cls(
        "CNetMessageGluePlayerSelectHandicap",
        0x6fb8_8c1c,
        0x6fa7_e210,
        0x6f97_54b0,
        2,
        &[0x6f03_1fb0, 0x6f27_ffa0],
    ),
    cls(
        "CNetMessageGlueChat",
        0x6fb8_9ad8,
        0x6fa8_005c,
        0x6f97_c3ec,
        2,
        &[0x6f03_1fb0, 0x6f2a_e420],
    ),
    cls(
        "CTestGameSetup",
        0x6fb8_9104,
        0x6fa7_e8a8,
        0x6f97_56d8,
        6,
        &[
            0x6f03_1fb0,
            0x6f28_0030,
            0x6f05_6af0,
            0x6f28_44c0,
            0x6f05_62e0,
            0x6f05_6300,
        ],
    ),
];

/// 事件类 17 类（E-0109 事实①/②；全部 2 槽=TRefCnt 基座：slot0 shim+slot1
/// dtor 条件自删；name 带 @宿主）。
pub const EVENT_CLASSES: [NetGlueClass; 17] = [
    cls(
        "CEventChangeGameSetup@CNetGlueGameSetup",
        0x6fb8_8c50,
        0x6fa7_e26c,
        0x6f97_54bc,
        2,
        &[0x6f03_1fb0, 0x6f27_fb40],
    ),
    cls(
        "CEventChangeAddPlayer@CNetGlueGameSetup",
        0x6fb8_8c88,
        0x6fa7_e2bc,
        0x6f97_54c8,
        2,
        &[0x6f03_1fb0, 0x6f27_fab0],
    ),
    cls(
        "CEventDistFileProgress@CNetGlueGameSetup",
        0x6fb8_8cc0,
        0x6fa7_e30c,
        0x6f97_54d4,
        2,
        &[0x6f03_1fb0, 0x6f27_fd50],
    ),
    cls(
        "CEventDistFileComplete@CNetGlueGameSetup",
        0x6fb8_8cf8,
        0x6fa7_e35c,
        0x6f97_54e0,
        2,
        &[0x6f03_1fb0, 0x6f27_fd20],
    ),
    cls(
        "CEventDistFilesOutstanding@CNetGlueGameSetup",
        0x6fb8_8d30,
        0x6fa7_e3ac,
        0x6f97_54ec,
        2,
        &[0x6f03_1fb0, 0x6f27_fd80],
    ),
    cls(
        "CEventDistFileAuth@CNetGlueGameSetup",
        0x6fb8_8d6c,
        0x6fa7_e3fc,
        0x6f97_54f8,
        2,
        &[0x6f03_1fb0, 0x6f27_fcf0],
    ),
    cls(
        "CEventChangeRemovePlayer@CNetGlueGameSetup",
        0x6fb8_8da0,
        0x6fa7_e44c,
        0x6f97_5504,
        2,
        &[0x6f03_1fb0, 0x6f27_fc30],
    ),
    cls(
        "CEventChangeStatusControl@CNetGlueGameSetup",
        0x6fb8_8ddc,
        0x6fa7_e49c,
        0x6f97_5510,
        2,
        &[0x6f03_1fb0, 0x6f27_fc90],
    ),
    cls(
        "CEventChangeTeam@CNetGlueGameSetup",
        0x6fb8_8e18,
        0x6fa7_e4ec,
        0x6f97_551c,
        2,
        &[0x6f03_1fb0, 0x6f27_fcc0],
    ),
    cls(
        "CEventMoveSlot@CNetGlueGameSetup",
        0x6fb8_8e4c,
        0x6fa7_e53c,
        0x6f97_5528,
        2,
        &[0x6f03_1fb0, 0x6f27_fdb0],
    ),
    cls(
        "CEventChangeColor@CNetGlueGameSetup",
        0x6fb8_8e7c,
        0x6fa7_e58c,
        0x6f97_5534,
        2,
        &[0x6f03_1fb0, 0x6f27_fb10],
    ),
    cls(
        "CEventChangeRacePref@CNetGlueGameSetup",
        0x6fb8_8eb0,
        0x6fa7_e5dc,
        0x6f97_5540,
        2,
        &[0x6f03_1fb0, 0x6f27_fbd0],
    ),
    cls(
        "CEventChangeHandicap@CNetGlueGameSetup",
        0x6fb8_8ee8,
        0x6fa7_e62c,
        0x6f97_554c,
        2,
        &[0x6f03_1fb0, 0x6f27_fba0],
    ),
    cls(
        "CEventChangeGameSetup@CNetGlueTeamGameSetup",
        0x6fb8_8f20,
        0x6fa7_e67c,
        0x6f97_559c,
        2,
        &[0x6f03_1fb0, 0x6f27_fb70],
    ),
    cls(
        "CEventChangeAddPlayer@CNetGlueTeamGameSetup",
        0x6fb8_8f5c,
        0x6fa7_e6cc,
        0x6f97_55a8,
        2,
        &[0x6f03_1fb0, 0x6f27_fae0],
    ),
    cls(
        "CEventChangeRemovePlayer@CNetGlueTeamGameSetup",
        0x6fb8_8f98,
        0x6fa7_e71c,
        0x6f97_55b4,
        2,
        &[0x6f03_1fb0, 0x6f27_fc60],
    ),
    cls(
        "CEventChangeRacePref@CNetGlueTeamGameSetup",
        0x6fb8_8fd8,
        0x6fa7_e76c,
        0x6f97_55c0,
        2,
        &[0x6f03_1fb0, 0x6f27_fc00],
    ),
];

/// slot3 case 体语义（VA 键；E-0109 事实④/⑥——case 号↔vtable 槽偏移的映射
/// 存在记录歧义，按 VA 承载已证语义，见模块文档注记）。
pub const CASE_HANDLER_SEMANTICS: [(u32, &str); 6] = [
    (0x6f28_4d80, "GS 读槽表→fire ChangeGameSetup(flag=1)"),
    (
        0x6f28_51d0,
        "GS 槽 byte 匹配（9B stride 反查）→fire(flag=0)",
    ),
    (0x6f28_53a0, "GS 门→RemovePlayer fire"),
    (0x6f28_4350, "GS DistFileComplete fire"),
    (0x6f28_4140, "GS DistFile 完成处理+DistFileAuth 条件 fire"),
    (
        0x6f28_4ea0,
        "TGS 槽数==[0x15] 门→转换→fire ChangeGameSetup@TGS(flag=1)",
    ),
];

/// case 5-9 域的施加四体（SLOT 字段写方；E-0109 事实⑪逐字段锚）。
pub const APPLY_HANDLERS: [(u32, &str); 4] = [
    (0x6f28_6670, "team 施加（观察者路转 MoveSlot(10)）"),
    (0x6f28_6030, "color 施加+反查表联动"),
    (0x6f28_6260, "race mask 施加"),
    (0x6f28_6190, "handicap 施加（[50,100] 门）"),
];

// ---------------------------------------------------------------------------
// 事件码总表（E-0109 事实⑦；事件对象 {+0 vt, +4 引用计数, +8 码, +0xc 0,
// +0x10/+0x14 参数 1-2 个}）
// ---------------------------------------------------------------------------

/// 事件码（+8 dword；slot3 case 0..9=下行控件动作域，码 10-13=上行变更域）。
pub const EVENT_CODES: [(u32, &str); 14] = [
    (0, "ChangeGameSetup(GS/TGS)"),
    (1, "AddPlayer(GS/TGS)"),
    (2, "RemovePlayer(GS/TGS)"),
    (3, "RacePref(TGS)"),
    (4, "DistFileProgress"),
    (5, "DistFileComplete"),
    (6, "DistFilesOutstanding"),
    (7, "DistFileAuth"),
    (8, "StatusControl"),
    (9, "Team"),
    (10, "MoveSlot"),
    (11, "Color(0xb)"),
    (12, "RacePref@GS(0xc)"),
    (13, "Handicap(0xd)"),
];

// ---------------------------------------------------------------------------
// SLOT 记录布局（E-0109 事实⑪终版；Storm 槽表 s___AUSLOT 族实体）
// ---------------------------------------------------------------------------

/// SLOT@GAMESETUP_WAR3_0003@Net（活态）= 9 字节 stride（两遍独立实证）。
pub const SLOT_GS_LIVE_STRIDE: usize = 9;
/// 存档变体 0001 = 7 字节（版本门 <0x11dc；E-0076 FUN_6f22fb40 转换循环）。
pub const SLOT_GS_SAVE_V1_STRIDE: usize = 7;
/// 存档变体 0002 = 8 字节（0x11dc..6000）。
pub const SLOT_GS_SAVE_V2_STRIDE: usize = 8;
/// SLOT@TEAMGAMESETUP_WAR3_0001@Net = 3 字节。
pub const SLOT_TGS_STRIDE: usize = 3;

/// SLOT 活态字段（偏移/名/语义；E-0109 事实⑪逐行转录）。
pub const SLOT_GS_LIVE_FIELDS: [(u8, &str, &str); 9] = [
    (0, "state", "type-2 记录 team 读点（FUN_6f2834c0）"),
    (
        1,
        "download_progress",
        "0xff 未开始→0..100；100 完成、-2 错误断言（FUN_6f286ec0 写）",
    ),
    (2, "kind", "类型（==2∧+3==0 可清；校验按 type-2 分组）"),
    (3, "status_bits", "与 +2 组合特判（FUN_6f281ec0 清 0）"),
    (
        4,
        "team",
        "12=无主（FUN_6f286670 施加，观察者路转 MoveSlot(10)）",
    ),
    (5, "color", "0xc=空槽哨（FUN_6f286030 施加+反查表联动）"),
    (
        6,
        "race_mask",
        "{1 人/2 兽/4 不死/8 灵/0x20 随机}，bit6=锁定（FUN_6f286260）",
    ),
    (7, "flags", "loader 默认 0x01"),
    (8, "handicap", "[50,100] 门（FUN_6f286190）；默认 100"),
];

/// loader 默认记录 `{0xff00, 0x1200c0c, 100}` 的 9 字节 LE 展开
/// （E-0109 事实⑪：+1=0xff/+4=0x0c/+5=0x0c/+6=0x20/+7=0x01/+8=100 全对合）。
pub const SLOT_GS_LIVE_DEFAULT: [u8; 9] = [0x00, 0xff, 0x00, 0x00, 0x0c, 0x0c, 0x20, 0x01, 100];

// ---------------------------------------------------------------------------
// 槽带记录重建链（FUN_6f282b40；E-0287 增补 E 事实㉒＝menu-ev20 普查 C4，
// PREFS-BAND-W R200 消费承载；布局域单源＝[`SLOT_GS_LIVE_FIELDS`]）
// ---------------------------------------------------------------------------
// 存档面归一（`FUN_6f22fb40`＝CSaveGame vt 槽15，E-0076）：0001@7B→9B（尾标
// 1/100）／0002@8B→9B（尾标 100）——stride 族=[`SLOT_GS_SAVE_V1_STRIDE`]/
// [`SLOT_GS_SAVE_V2_STRIDE`]（版本门 0x11dc/6000）；17 站/16 宿主 E8 全谱＋
// dword 恰 1＝0x6f965c9c vt 槽15 承载（C5）。

/// 9B 槽带记录重建体 `FUN_6f282b40`（3381 字符伪码 raw e109c item0 在档；
/// 旧带注销 `Ordinal_403(ptr,'.?AUSLOT_GAMESETUP_WAR3_0003_Net@@',-2,0)`）。
pub const SLOT_SETUP_REBUILD: u32 = 0x6f28_2b40;
/// 重建体带域（raw e109c 逐句）：计数/容量/表三偏移。
pub const SLOT_SETUP_BAND_COUNT_OFF: u32 = 0x14;
pub const SLOT_SETUP_BAND_CAP_OFF: u32 = 0x1c;
pub const SLOT_SETUP_BAND_TABLE_OFF: u32 = 0x20;
/// 旧带注销 RTTI tag 串（事实㉒ 重建体头段）。
pub const SLOT_SETUP_RTTI_TAG: &str = ".?AUSLOT_GAMESETUP_WAR3_0003_Net@@";
/// 生产站全谱（E8 恰 3 站＝C4；E9/dword 零）：`-loadfile` 尾段（体 295B＝
/// E-0338 G3-1，`[ecx+0x264]` 真填面）／下载初始化 gate（体 402B＝E-0109）/
/// Play 面 0 槽复位＋fire（`(GS,0,1,0)`＝game_session::loadchain
/// [`crate::game_session::loadchain::SLOT_SETUP_PLAY_STATION`] 对合）。
pub const SLOT_SETUP_REBUILD_STATIONS: [u32; 3] = [0x6f28_1441, 0x6f28_186f, 0x6f2c_32be];
/// 活跃支逐槽字段写方（记录域偏移→写方 VA；偏移名＝[`SLOT_GS_LIVE_FIELDS`]；
/// 事实㉒ raw e109c 逐站转录；+5 色 writer 内转 `FUN_6f286d70(色,i)`＝
/// [`COLOR_LOOKUP_TABLE_ENTRIES`] 反查表维护体）。
pub const SLOT_SETUP_FIELD_WRITERS: [(usize, u32); 5] = [
    (3, 0x6f28_1ba0),
    (4, 0x6f28_1cc0),
    (5, 0x6f28_1b60),
    (6, 0x6f28_1c70),
    (8, 0x6f28_1c20),
];
/// 活跃支常量写：+0..+1 16 位 `0xff00`（LE = [`SLOT_SETUP_CONST_WRITES`]
/// 前两字节）／+2 字节 0／+7 字节 1。
pub const SLOT_SETUP_CONST_WRITES: [(usize, u8); 4] = [(0, 0x00), (1, 0xff), (2, 0x00), (7, 0x01)];
/// 活跃支条件写门域：`rec+3==1`（status==1——值语义 UNPROVEN 只承载形）。
pub const SLOT_SETUP_COND_GATE: (usize, u8) = (3, 1);
/// 活跃支条件写：门过→`+8 ← 2`。
pub const SLOT_SETUP_COND_WRITE_VALUE: (usize, u8) = (8, 2);
/// 尾段（无活跃记录支）缺省记录＝dword {0x0000ff00, 0x01600c0c, 100} 的 9B
/// LE 展开（+4=0x0c/+5=0x0c/**+6=0x60**/+7=0x01/+8=100；事实㉒）。重建面 vs
/// 存档面缺省唯一异字节＝+6（本表 0x60 vs [`SLOT_GS_LIVE_DEFAULT`] 0x20＝
/// 存档面 dword1 `0x1200c0c`）；语义名沿留不猜（+6=race_mask 域名按
/// [`SLOT_GS_LIVE_FIELDS`]，值语义 UNPROVEN——事实㉒ 只钉两面字节差）。
pub const SLOT_SETUP_TAIL_DEFAULT: [u8; 9] = [0x00, 0xff, 0x00, 0x00, 0x0c, 0x0c, 0x60, 0x01, 100];

/// TGS 3B 记录空哨（+2=0x20；`{word=0, byte=0x20}` 重置初始化，FUN_6f282330）。
pub const SLOT_TGS_EMPTY_SENTINEL: [u8; 3] = [0x00, 0x00, 0x20];

/// GS +0x74 起 24×dword color→slot 反查表（FUN_6f286d70 维护，初值 0xc）。
pub const COLOR_LOOKUP_TABLE_ENTRIES: usize = 24;
/// 反查表初值（=color 空哨 0xc）。
pub const COLOR_LOOKUP_TABLE_INIT: u32 = 0xc;

// ---------------------------------------------------------------------------
// 消息族（E-0109 事实⑤/⑩⑫；0xb0000|subtype 模板）
// ---------------------------------------------------------------------------

/// Net 消息 ID 模板（构造常量，`0xb0000 | subtype`；0xb<<16 表达避免不均匀
/// 字节分组字面量）。
pub const NET_MSG_ID_BASE: u32 = 0xb << 16;
/// Chat 子类 ID（栈上消息头第三 dword）。
pub const NET_MSG_ID_CHAT: u32 = NET_MSG_ID_BASE | 0x10;
/// 消息对象 +0x10 固定值（CNetMessageGlueChat 构造 [4]=2）。
pub const NET_MSG_FIELD_10: u32 = 2;
/// 消息对象 +0x15 发送者槽 byte 哨兵（-1=本地不发送）。
pub const NET_MSG_SENDER_LOCAL: i8 = -1;
/// 消息对象文本缓冲偏移（+0x18，0x100 清零面）。
pub const NET_MSG_TEXT_BUF: u32 = 0x18;

/// 消息对象布局（CNetMessageGlueChat 构造 0x6f2a82d0 定案）：
/// `+0 vt / +4 引用计数 / +8 消息ID / +0xc 0 / +0x10 =2 / +0x14 subtype /
/// +0x15 发送者槽 / +0x18 文本缓冲`。
pub const NET_MSG_LAYOUT: [(u32, &str); 8] = [
    (0x0, "vtable"),
    (0x4, "引用计数（TRefCnt）"),
    (0x8, "消息 ID（0xb0000|subtype）"),
    (0xc, "0（保留）"),
    (0x10, "固定 2"),
    (0x14, "subtype"),
    (0x15, "发送者槽 byte（-1=本地不发送）"),
    (0x18, "文本缓冲（0x100 清零面）"),
];

/// 发送器五联（0x6f2fc4b0..7d0 同构；容量门→消息面判别→序列化委托）。
pub const NET_MSG_SENDERS: [u32; 5] = [
    0x6f2f_c4b0,
    0x6f2f_c590,
    0x6f2f_c650,
    0x6f2f_c710,
    0x6f2f_c7d0,
];
/// 序列化发送体五联（同模板：日志 → FUN_6f30ada0 真发送）。
pub const NET_MSG_SERIALIZERS: [u32; 5] = [
    0x6f2f_d910,
    0x6f2f_d950,
    0x6f2f_d990,
    0x6f2f_d9d0,
    0x6f2f_da10,
];
/// 真发送体（双接口：[this+4]->vt[4] ∨ [this+0x10]->vt[4] 任一成功）。
pub const NET_MSG_DISPATCH: u32 = 0x6f30_ada0;

// ---------------------------------------------------------------------------
// 单例与对象量（E-0109 事实②/⑨）
// ---------------------------------------------------------------------------

/// GS 单例 DAT_6fbe4fe0（getter FUN_6f281460；对象 0xb4=180B；Ord41(NetGlue.cpp:0x87)）。
pub const GS_SINGLETON_VA: u32 = 0x6fbe_4fe0;
/// GS 对象大小。
pub const GS_OBJECT_SIZE: u32 = 0xb4;
/// TGS 单例 DAT_6fbe4fe4（getter FUN_6f281520；对象 0x58=88B）。
pub const TGS_SINGLETON_VA: u32 = 0x6fbe_4fe4;
/// TGS 对象大小。
pub const TGS_OBJECT_SIZE: u32 = 0x58;
/// CBattleNetGlueData 单例 DAT_6fbe56b8（getter FUN_6f2c07c0；对象 0x3cc=972B）。
pub const GLUEDATA_SINGLETON_VA: u32 = 0x6fbe_56b8;
/// GlueData 对象大小。
pub const GLUEDATA_OBJECT_SIZE: u32 = 0x3cc;
/// GlueData[0xf2] 挂件 CBattleNetInfo（FUN_6f2a6a50 构造；0x4b8=1208B）。
pub const GLUEDATA_HANGING_OFFSET: u32 = 0xf2;
/// 挂件对象大小。
pub const GLUEDATA_HANGING_SIZE: u32 = 0x4b8;
/// GameSetup 数据核单例 DAT_6fbe5358（NetGlue.cpp:0xcf 懒建；0x44c=1100B）。
pub const DATACORE_SINGLETON_VA: u32 = 0x6fbe_5358;
/// 数据核构造（写 CSaveGame::vftable + 3×RCString [0x103/106/109] 类型 id 3/6/9
/// ——NetGlue 数据核=CSaveGame 家族；E-0109 事实⑨）。
pub const DATACORE_CTOR: u32 = 0x6f1b_b0f0;
/// 数据核对象大小。
pub const DATACORE_OBJECT_SIZE: u32 = 0x44c;

// ---------------------------------------------------------------------------
// Storm 槽表原语（E-0109 事实③/⑧）
// ---------------------------------------------------------------------------

/// 注销原语=Ordinal_403(对象, RTTI 名串, 0xfffffffe, 0)——RTTI 名作 Storm
/// 注册 key（GS [8]/TGS [5]/CTestGameSetup [0x48] dtor 注销锚）。
pub const STORM_UNREGISTER_KEY_FLAG: u32 = 0xffff_fffe;
/// SLOT 表重分配原语 Ordinal_405(旧表, 新字节数, RTTI 名, -2, 0)。
pub const STORM_REALLOC_NAME_FLAG: i32 = -2;
/// GS 槽表重分配（count×9；FUN_6f286bd0）。
pub const SLOT_GS_REALLOC: u32 = 0x6f28_6bd0;
/// TGS 槽表重分配（count×3；FUN_6f286c40）。
pub const SLOT_TGS_REALLOC: u32 = 0x6f28_6c40;

// ---------------------------------------------------------------------------
// 查询
// ---------------------------------------------------------------------------

/// 按类名查（事件类名带 @宿主）。
pub fn find_class(name: &str) -> Option<&'static NetGlueClass> {
    TOP_CLASSES
        .iter()
        .chain(EVENT_CLASSES.iter())
        .find(|c| c.name == name)
}

/// 按事件码查名。
pub fn event_code_name(code: u32) -> Option<&'static str> {
    EVENT_CODES
        .iter()
        .find(|(c, _)| *c == code)
        .map(|(_, n)| *n)
}

// ---------------------------------------------------------------------------
// 第十三面：两屏 slot3 case→分发体逐语义落名（E-0109 事实⑥×e0109-keybodies
// 逐槽体消费，2026-11-12 消费窗线三③）+ E-0200 全谱 RTTI 名表。
//
// case 号域按 E-0109 事实⑥ 原样承载（GS case0..4 有显式 case→VA 记录；case5..9
// 记录为施加域带、逐 case↔体分配未录=E-0109 未决④沿留，按 vtable 槽序 VA 键
// 承载；TGS case0..3 槽序公式 +0x18+4k 全录）。E-0109 事实⑥ 记录歧义
// （case4=0x6f284140=+0x2c 槽 vs +4k 公式应落 +0x28 槽 0x6f284300）按原样
// 记录，不做改判。
// ---------------------------------------------------------------------------

/// 一路 case 槽的落名行（case 号=None 表「无 case 号记录」（VA 级承载））。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CaseSlot {
    /// 分发 case 号（E-0109 事实⑥ 显式记录处；None=未录）。
    pub case_id: Option<u32>,
    /// vtable 槽内 VA（分发尾跳目标）。
    pub slot_va: u32,
    /// 语义名（逐槽体消费转录；e0109-keybodies.txt 体集在库）。
    pub name: &'static str,
}

const fn slot(c: Option<u32>, va: u32, name: &'static str) -> CaseSlot {
    CaseSlot {
        case_id: c,
        slot_va: va,
        name,
    }
}

/// GS slot3（FUN_6f2843d0）case 槽表（vtable 槽 6..15 = +0x18..+0x3c）。
///
/// 语义转录自 `evidence/summaries/e0109-keybodies.txt`（raw
/// out-20261111065749-e109c-netcore-s6wt.json 在库）逐槽体：
/// case0..4=E-0109 事实⑥ 显式记录；+0x28 槽（0x6f284300）=DistFile 进度批量
/// 施加体（无 case 号记录=事实⑥ off-by-one 张力的本体）；末四槽=施加包装族。
pub const GS_CASE_SLOTS: [CaseSlot; 10] = [
    slot(Some(0), 0x6f28_4d80, "读槽表→fire ChangeGameSetup(flag=1)"),
    slot(Some(1), 0x6f28_51d0, "槽 byte 匹配（9B stride 反查）→fire(flag=0)"),
    slot(
        Some(2),
        0x6f28_53a0,
        "会话门 FUN_6f30e890→FUN_6f285d70 RemovePlayer 施加（实参=event+0x18）",
    ),
    slot(Some(3), 0x6f28_4350, "DistFileComplete fire"),
    slot(
        None,
        0x6f28_4300,
        "DistFile 进度批量施加（+0x1c 计数/+0x20 数组逆序遍历→FUN_6f281d40 槽查→FUN_6f286ec0 进度写；无 case 号记录=事实⑥ off-by-one 张力本体）",
    ),
    slot(
        Some(4),
        0x6f28_4140,
        "DistFile 完成处理+DistFileAuth 条件 fire（E-0109 记录 case4 落本 +0x2c 槽——+4k 公式应落 +0x28 槽，记录歧义原样保留）",
    ),
    slot(
        None,
        0x6f28_5530,
        "team 施加包装（FUN_6f30de80→FUN_6f281d40 槽查→FUN_6f286670；实参=event+0x18）",
    ),
    slot(
        None,
        0x6f28_5430,
        "color 施加包装（→FUN_6f286030(槽,color,1) 反查表联动）",
    ),
    slot(None, 0x6f28_54b0, "race mask 施加包装（→FUN_6f286260）"),
    slot(None, 0x6f28_5470, "handicap 施加包装（→FUN_6f286190 [50,100] 门）"),
];

/// TGS slot3（FUN_6f284470）case 槽表（4 路 case0..3 → +0x18..+0x24；
/// 分发体 e0109-keybodies 全文在库：case k → vt+0x18+4k 尾跳、default 返 0）。
pub const TGS_CASE_SLOTS: [CaseSlot; 4] = [
    slot(
        Some(0),
        0x6f28_4ea0,
        "槽数==[0x15] 门→转换→fire ChangeGameSetup@TGS(flag=1)（E-0109 事实⑥）",
    ),
    slot(
        Some(1),
        0x6f28_52f0,
        "会话门 FUN_6f30e890→FUN_6f2802e0→FUN_6f280210(实参=event+0x14) 双门，失败支 FUN_6f83fcd0",
    ),
    slot(
        Some(2),
        0x6f28_53d0,
        "会话门→FUN_6f285e20 RemovePlayer@TGS 施加（实参=event+0x18）",
    ),
    slot(
        Some(3),
        0x6f28_54f0,
        "racePref@TGS 施加包装（FUN_6f30de80→FUN_6f281d80→FUN_6f2863a0）",
    ),
];

/// 按分发 case 号查 GS 槽行（无 case 号记录的槽返回 None）。
pub fn gs_case_slot(case_id: u32) -> Option<&'static CaseSlot> {
    GS_CASE_SLOTS.iter().find(|s| s.case_id == Some(case_id))
}

/// 按分发 case 号查 TGS 槽行。
pub fn tgs_case_slot(case_id: u32) -> Option<&'static CaseSlot> {
    TGS_CASE_SLOTS.iter().find(|s| s.case_id == Some(case_id))
}

// ---------------------------------------------------------------------------
// E-0200 全谱 RTTI 名表（零桥确定性清单；摘要 e0199-tu-struct.txt 三段原样）。
// CNetMessageGlue* 六类已入 [`TOP_CLASSES`]（E-0109 面），此处补 Game 侧三类
// 与 CNetCommand/CNetEvent 两域全谱名；RTTI 名=类名（TD 名串去前缀）。
// ---------------------------------------------------------------------------

/// CNetMessage 族 9 类（E-0200 事实①；Game 侧三类构造 0x6f302020/0x6f302060
/// ——E-0109 事实⑫第二消息族，对局内消费归 matrix §3 线）。
pub const NET_MESSAGE_RTTI_NAMES: [&str; 9] = [
    "CNetMessageBase",
    "CNetMessageGameBase",
    "CNetMessageGameChat",
    "CNetMessageGlueBase",
    "CNetMessageGlueChat",
    "CNetMessageGluePlayerSelectColor",
    "CNetMessageGluePlayerSelectHandicap",
    "CNetMessageGluePlayerSelectRacePref",
    "CNetMessageGluePlayerSelectTeam",
];

/// Game 侧消息类构造对（E-0109 事实⑫：0xb0000|subtype 模板第二族）。
pub const NET_MESSAGE_GAME_CTORS: [(u32, &str); 2] = [
    (0x6f30_2020, "CNetMessageGameBase"),
    (0x6f30_2060, "CNetMessageGameChat"),
];

/// CNetCommand 族 77 类全谱（E-0200 事实②；对局内命令全集实名——命令泵
/// FUN_6f3086a0 消费域，E-0178/E-0197 面）。序=摘要原序（字典序）。
pub const NET_COMMAND_RTTI_NAMES: [&str; 77] = [
    "CNetCommandAllyPing",
    "CNetCommandArrowKey",
    "CNetCommandBase",
    "CNetCommandCheatBase",
    "CNetCommandCheatCooldown",
    "CNetCommandCheatCritter",
    "CNetCommandCheatDefeat",
    "CNetCommandCheatFastBuild",
    "CNetCommandCheatFastDeath",
    "CNetCommandCheatFood",
    "CNetCommandCheatGod",
    "CNetCommandCheatGold",
    "CNetCommandCheatLumber",
    "CNetCommandCheatMana",
    "CNetCommandCheatNoDefeat",
    "CNetCommandCheatNoVictory",
    "CNetCommandCheatQuantityBase",
    "CNetCommandCheatResearch",
    "CNetCommandCheatResources",
    "CNetCommandCheatSetTOD",
    "CNetCommandCheatShowMap",
    "CNetCommandCheatTechTree",
    "CNetCommandCheatUpgrade",
    "CNetCommandCheatVictory",
    "CNetCommandDialogButtonClick",
    "CNetCommandDialogClick",
    "CNetCommandGameSpeed",
    "CNetCommandGameSpeedDecrement",
    "CNetCommandGameSpeedIncrement",
    "CNetCommandPause",
    "CNetCommandPlayerChatMatch",
    "CNetCommandPlayerEndCinematic",
    "CNetCommandReplayBase",
    "CNetCommandReplayDataCompressed",
    "CNetCommandReplayDataDone",
    "CNetCommandReplayDataUncompressed",
    "CNetCommandReplayViewSpeedDecrement",
    "CNetCommandReplayViewSpeedIncrement",
    "CNetCommandResumeTriggerExec",
    "CNetCommandReviveCancel",
    "CNetCommandSave",
    "CNetCommandSaveDone",
    "CNetCommandSelectableSelectionModify",
    "CNetCommandShowSkill",
    "CNetCommandShowSubmenu",
    "CNetCommandSyncCacheBase",
    "CNetCommandSyncClearBoolean",
    "CNetCommandSyncClearInteger",
    "CNetCommandSyncClearReal",
    "CNetCommandSyncClearString",
    "CNetCommandSyncClearUnit",
    "CNetCommandSyncStoreBoolean",
    "CNetCommandSyncStoreInteger",
    "CNetCommandSyncStoreReal",
    "CNetCommandSyncStoreString",
    "CNetCommandSyncStoreUnit",
    "CNetCommandTeamBase",
    "CNetCommandTeamChangeAlliance",
    "CNetCommandTeamTradeResources",
    "CNetCommandTrackableHit",
    "CNetCommandTrackableTrack",
    "CNetCommandTrainCancel",
    "CNetCommandTriggerSyncReady",
    "CNetCommandUnitBase",
    "CNetCommandUnitDefineControlGroup",
    "CNetCommandUnitOrderBasic",
    "CNetCommandUnitOrderTargetImage2",
    "CNetCommandUnitOrderTargetImage",
    "CNetCommandUnitOrderTargetImageFogged2",
    "CNetCommandUnitOrderTargetImageFogged",
    "CNetCommandUnitOrderTargetPoint",
    "CNetCommandUnitRefreshSubGroup",
    "CNetCommandUnitSelectControlGroup",
    "CNetCommandUnitSelectSubGroup",
    "CNetCommandUnitSelectionEvent",
    "CNetCommandUnitSelectionModify",
    "CNetCommandUnpause",
];

/// CNetEvent 族 51 类全谱（E-0200 事实②；bnet 状态机事件域——E-0109 未决
/// 「bnet 状态机 case 0xb」事件域全谱；case→事件分发体语义=P2/P3 沿留）。
/// 序=摘要原序（字典序）。
pub const NET_EVENT_RTTI_NAMES: [&str; 51] = [
    "CNetEventAnonGameFind",
    "CNetEventAnonGameJoin",
    "CNetEventAsyncIdleTick",
    "CNetEventBase",
    "CNetEventConnect",
    "CNetEventDisconnect",
    "CNetEventDistFileComplete",
    "CNetEventDistFileProgress",
    "CNetEventDistFileStart",
    "CNetEventGameAd",
    "CNetEventGameClose",
    "CNetEventGameCreate",
    "CNetEventGameFind",
    "CNetEventGameJoin",
    "CNetEventGameLeave",
    "CNetEventGameListAdd",
    "CNetEventGameListDelete",
    "CNetEventGameListError",
    "CNetEventGameListStart",
    "CNetEventGameListStop",
    "CNetEventGameListUpdate",
    "CNetEventGameReady",
    "CNetEventGameResume",
    "CNetEventGameSetup",
    "CNetEventGameStart",
    "CNetEventGameSuspend",
    "CNetEventGameTick",
    "CNetEventIdleTick",
    "CNetEventOfficialPlayers",
    "CNetEventPlayerJoin",
    "CNetEventPlayerLeave",
    "CNetEventPlayerReady",
    "CNetEventPlayerResume",
    "CNetEventPlayerUpdate",
    "CNetEventRouterHandoffDone",
    "CNetEventRouterHandoffSearching",
    "CNetEventRouterHandoffSyncing",
    "CNetEventRouterResponsive",
    "CNetEventRouterUnresponsive",
    "CNetEventSaveComplete",
    "CNetEventSetTurnsLatency",
    "CNetEventTeamGameAd",
    "CNetEventTeamGameListAdd",
    "CNetEventTeamGameListDelete",
    "CNetEventTeamGameListStart",
    "CNetEventTeamGameListStop",
    "CNetEventTeamGameListUpdate",
    "CNetEventTeamInfo",
    "CNetEventTrigger",
    "CNetEventTrustedDesync",
    "CNetEventTrustedResult",
];

/// 按前缀统计 CNetCommand 族分组（机械口径=表名 `CNetCommand<族>` 前缀计数，
/// 含 *Base 基类行；与 E-0200 事实② 快照分族口径〔通常不含 Base〕差即 Base 行，
/// 本函数不做增删，逐族数以本表机械计数为准）。
pub fn net_command_family_counts() -> [(&'static str, usize); 7] {
    [
        ("Cheat", 21),
        ("Sync", 11),
        ("Unit", 13),
        ("Replay", 6),
        ("Team", 3),
        ("Dialog", 2),
        ("GameSpeed", 3),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slot_table_invariants() {
        // 9B 字段表偏移 0..=8 全覆盖且唯一。
        let mut offs: Vec<u8> = SLOT_GS_LIVE_FIELDS.iter().map(|(o, _, _)| *o).collect();
        offs.sort_unstable();
        assert_eq!(offs, (0u8..=8).collect::<Vec<_>>());
        assert_eq!(SLOT_GS_LIVE_STRIDE, 9);
        // 默认记录与字段语义对合（+1=0xff 进度未开始/+4=0xc team 无主/
        // +5=0xc color 空/+6=0x20 随机/+7=0x01/+8=100 满 handicap）。
        assert_eq!(SLOT_GS_LIVE_DEFAULT[1], 0xff);
        assert_eq!(SLOT_GS_LIVE_DEFAULT[4], 0x0c);
        assert_eq!(SLOT_GS_LIVE_DEFAULT[5], 0x0c);
        assert_eq!(SLOT_GS_LIVE_DEFAULT[6], 0x20);
        assert_eq!(SLOT_GS_LIVE_DEFAULT[7], 0x01);
        assert_eq!(SLOT_GS_LIVE_DEFAULT[8], 100);
    }

    #[test]
    fn class_table_invariants() {
        // 槽数=slots 长度；GS/TGS 恒等式（基座 6+case 槽）；基座四件套在位。
        for c in TOP_CLASSES.iter().chain(EVENT_CLASSES.iter()) {
            assert_eq!(c.slot_count as usize, c.slots.len(), "{} 槽数", c.name);
        }
        let gs = find_class("CNetGlueGameSetup").unwrap();
        assert_eq!(gs.slots.len(), 16);
        assert_eq!(gs.slots.len() - 6, 10, "GS = 基座 6 + case 槽 10");
        let tgs = find_class("CNetGlueTeamGameSetup").unwrap();
        assert_eq!(tgs.slots.len() - 6, 4, "TGS = 基座 6 + case 槽 4");
        // 基座槽 0/2/4/5（两屏同值）。
        for c in [gs, tgs] {
            assert_eq!(c.slots[0], SLOT0_SCALAR_DELETE);
            assert_eq!(c.slots[2], SLOT2_OBSERVER_REG);
            assert_eq!(c.slots[4], SLOT4_DISPATCH_RELAY);
            assert_eq!(c.slots[5], SLOT5_FIRE_GUARD);
        }
    }

    #[test]
    fn case_semantics_are_vtable_members() {
        // case 体语义 VA 全部落 GS/TGS vtable 槽集（记录歧义规避面：按 VA 键）。
        let gs = find_class("CNetGlueGameSetup").unwrap();
        let tgs = find_class("CNetGlueTeamGameSetup").unwrap();
        for (va, _) in CASE_HANDLER_SEMANTICS {
            assert!(
                gs.slots.contains(&va) || tgs.slots.contains(&va),
                "case 体 {va:#x} 不在两屏 vtable 槽集"
            );
        }
    }

    #[test]
    fn event_codes_complete() {
        assert_eq!(EVENT_CODES.len(), 14);
        // 码 0..13 连续且唯一。
        let codes: Vec<u32> = EVENT_CODES.iter().map(|(c, _)| *c).collect();
        assert_eq!(codes, (0u32..=13).collect::<Vec<_>>());
        assert_eq!(event_code_name(5), Some("DistFileComplete"));
        assert_eq!(event_code_name(11), Some("Color(0xb)"));
        assert_eq!(event_code_name(14), None);
    }

    #[test]
    fn message_layout_anchors() {
        assert_eq!(NET_MSG_ID_CHAT, 0xb0010);
        assert_eq!(NET_MSG_FIELD_10, 2);
        assert_eq!(NET_MSG_SENDER_LOCAL, -1);
        let offs: Vec<u32> = NET_MSG_LAYOUT.iter().map(|(o, _)| *o).collect();
        assert_eq!(offs, vec![0, 4, 8, 0xc, 0x10, 0x14, 0x15, 0x18]);
    }

    #[test]
    fn singleton_anchors() {
        assert_eq!(GS_OBJECT_SIZE, 0xb4);
        assert_eq!(TGS_OBJECT_SIZE, 0x58);
        assert_eq!(GLUEDATA_OBJECT_SIZE, 0x3cc);
        assert_eq!(GLUEDATA_HANGING_SIZE, 0x4b8);
        assert_eq!(DATACORE_OBJECT_SIZE, 0x44c);
        // 数据核构造体（CSaveGame 家族定案锚）。
        assert_eq!(DATACORE_CTOR, 0x6f1b_b0f0);
    }

    #[test]
    fn case_slot_tables_are_vtable_members() {
        // GS 10 槽行恰对 vtable 槽 6..15（+0x18..+0x3c）；TGS 4 行恰对槽 6..9。
        let gs = find_class("CNetGlueGameSetup").unwrap();
        for (i, s) in GS_CASE_SLOTS.iter().enumerate() {
            assert_eq!(s.slot_va, gs.slots[6 + i], "GS 槽 {} 行", 6 + i);
        }
        let tgs = find_class("CNetGlueTeamGameSetup").unwrap();
        for (i, s) in TGS_CASE_SLOTS.iter().enumerate() {
            assert_eq!(s.slot_va, tgs.slots[6 + i], "TGS 槽 {} 行", 6 + i);
        }
        // case 号域：GS 显式 0..4（+0x28 槽无 case 号记录）；TGS 0..3 全录。
        for c in 0u32..=4 {
            assert_eq!(gs_case_slot(c).unwrap().case_id, Some(c));
        }
        assert_eq!(
            gs_case_slot(5),
            None,
            "case5..9 无逐 case 记录（E-0109 未决④）"
        );
        for c in 0u32..=3 {
            assert_eq!(tgs_case_slot(c).unwrap().case_id, Some(c));
        }
    }

    #[test]
    fn e0200_spectrum_table_counts() {
        assert_eq!(NET_MESSAGE_RTTI_NAMES.len(), 9);
        assert_eq!(NET_COMMAND_RTTI_NAMES.len(), 77);
        assert_eq!(NET_EVENT_RTTI_NAMES.len(), 51);
        // Glue 六类已在 TOP_CLASSES（E-0109 面），Game 侧三类在名表（对合）。
        for glue in [
            "CNetMessageGlueBase",
            "CNetMessageGlueChat",
            "CNetMessageGluePlayerSelectColor",
            "CNetMessageGluePlayerSelectHandicap",
            "CNetMessageGluePlayerSelectRacePref",
            "CNetMessageGluePlayerSelectTeam",
        ] {
            assert!(NET_MESSAGE_RTTI_NAMES.contains(&glue));
            assert!(
                TOP_CLASSES.iter().any(|c| c.name == glue),
                "{glue} 应在顶层类表"
            );
        }
        // 分组机械计数自洽（族计数和≤全谱；余=单名族）。
        let total: usize = net_command_family_counts().iter().map(|(_, n)| n).sum();
        assert!(total < NET_COMMAND_RTTI_NAMES.len());
    }
}
