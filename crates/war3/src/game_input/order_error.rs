//! 命令错误码→串键显示面＋选集订单尝试聚合＋kind→发送码/光标映射纯核
//! （E-0213 增补 CTARGET-NAMES-EV R395/R396 消费，2026-12-16 ORDERERR-W——
//! 三址零承载面落码：FUN_6f353620 217 项跳表／FUN_6f2765e0 聚合体语义／
//! FUN_6f36d1a0 着色表＋kind→CNetCommand 码映射）。
//!
//! # 证据链（CTARGET-NAMES-EV R395＋R396；探针 174 断言双跑同哈希背书）
//!
//! - **FUN_6f353620＝命令错误码→串键全表**（2229B＋跳表）：序言
//!   `add eax,-3` @0x6f353628／`cmp eax,0xd8`+ja @0x6f35362b（无符号出界
//!   即缺省）／`jmp [eax*4+0x6f353ed8]` @0x6f353636；217 项＝200 串键＋
//!   17 缺省(NULL)项；出表码（如 0xdd−3=0xda>0xd8）同样 NULL。键经
//!   FUN_6f350700（CGameUI,文本,显示参）解析显示——显示原语未建模（不造 UI）。
//! - **FUN_6f2765e0＝选集逐员订单尝试聚合体**（164B·ret 0x18·thiscall=
//!   选择集）：`mov edi,0xdd` @0x6f27660f 先置→空选集 [esi+0x20c]==0
//!   je @0x6f276614 直返 0xdd（空链同返）→逐员 `ecx=[esi+8]` 零员跳过→
//!   FUN_6f6806d0 六参透传（点单下发原语·IssueInstantPointOrderById
//!   0x6f1e9140 内层·e0309 join）→返 0＝`xor edi,edi` @0x6f276660 受理
//!   即出；否则 `cmp/cmovl`（有符号）@0x6f276652/54 取最小（初始 0xdd）。
//! - **返码业务名**：0xdd＝未识别订单（E-0250 三态）；0x57＝串键
//!   "Cantpawn" @0x6f98d024（case 体 0x6f353a3c）＋FUN_6f34fc10 音效表
//!   无 0x57→无音效支。
//! - **kind→发送码**（R395①·R396 勘误追记一后口径）：分派族五体尾 call
//!   发送体，发送体 CNetCommand 码 imm32 机械提取——kind 2→0xa0011／
//!   kind 4·6→0xa0012（kind 4＝近距 'CloseEnoughRange' 变体门·e0340）／
//!   kind 4·6 有光标信息形→0xa0014／kind 0x100→0xa0013+0xa0015 两发送体
//!   并存（臂选条件未证＝成对返回）。0xa0010 UnitOrderBasic 回落臂不建模
//!   （勘误追记一：0xa0010 imm 实属邻接体 0x6f69ffa0·分派条件未证）。
//! - **光标面**（R395④）：token 11 串按址序（e0262 R346 注册表 join）；
//!   id↔token 钉值仅 4..7；着色 RGB 表 0x6f98dc24＝3B/项·id*3 步进·
//!   表域 18 项，前 9 项钉值（id0..7 四色周期×2·id8=ff0a20 破周期），
//!   id9..17 未钉＝沿留（[`ERROR_TINTS_OPEN`]）。
//!
//! # 边界（未证不实现，沿留）
//!
//! - 码→音效标签逐码键控（FUN_6f34fc10 switch 0x6f34fd0c 八臂码值）不在档
//!   （E-0279 增补① 只钉 8 标签宇宙与无命中→stop 0x6f33b4f0）＝音效半边
//!   以调用方显式输入（[`feedback_delivery`] `sound_present`）承载。
//! - FUN_6f6806d0 点单原语不接运行期——聚合体以闭包显式输入承载
//!   （[`aggregate_order_attempt`]）。
//! - FUN_6f2735e0（1453B 订单 realize 体）全转录、CGhostImage 字段全表、
//!   FUN_6f6737c0/6f673640 确认音、运行期键名＝照录沿留（归各域窗）。

// ─────────────────────────
// 址锚
// ─────────────────────────

/// 命令错误码→串键表体（FUN_6f353620）。
pub const FN_ERROR_KEY_TABLE: u32 = 0x6f35_3620;
/// 错误码跳表基址（217 项×4B @0x6f353ed8）。
pub const ERROR_KEY_JUMPTABLE: u32 = 0x6f35_3ed8;
/// 串键显示原语（FUN_6f350700；CGameUI,文本,显示参）——未建模，仅址锚。
pub const FN_KEY_DISPLAY: u32 = 0x6f35_0700;
/// 选集逐员订单尝试聚合体（FUN_6f2765e0）。
pub const FN_ORDER_AGGREGATE: u32 = 0x6f27_65e0;
/// 点单下发原语（FUN_6f6806d0；聚合体逐员内呼）——未接线，仅址锚。
pub const FN_POINT_ORDER_PRIMITIVE: u32 = 0x6f68_06d0;
/// 命令反馈音效宿主（FUN_6f34fc10；E-0279 增补①）。
pub const FN_COMMAND_FEEDBACK_SOUND: u32 = 0x6f34_fc10;
/// 命令反馈音效 switch 站（0x6f34fd0c；E-0279 增补① 8 动态站其一）。
pub const COMMAND_FEEDBACK_SWITCH_SITE: u32 = 0x6f34_fd0c;
/// 右键分派带（FUN_6f38b940；非-thiscall：ecx=订单 id、edx=单位）。
pub const FN_RIGHT_CLICK_DISPATCH: u32 = 0x6f38_b940;
/// 光标着色宿主（FUN_6f36d1a0）。
pub const FN_CURSOR_TINT: u32 = 0x6f36_d1a0;
/// 光标着色 RGB 表基址（18 项×3B·id*3 步进）。
pub const CURSOR_TINT_TABLE_ADDR: u32 = 0x6f98_dc24;

// ─────────────────────────
// 返码业务名（R395②）
// ─────────────────────────

/// 受理返码（聚合体 `xor edi,edi`）。
pub const ORDER_ACCEPTED: i32 = 0;
/// 未识别订单返码＝空选集缺省（E-0250 返码三态；`mov edi,0xdd`
/// @0x6f27660f）。
pub const ORDER_UNRECOGNIZED: i32 = 0xdd;
/// 串键 "Cantpawn" 的返码（case 体 0x6f353a3c→0x6f98d024）。
pub const ORDER_CANT_PAWN: i32 = 0x57;

// ─────────────────────────
// C1：错误码→串键表（FUN_6f353620）
// ─────────────────────────

/// 表下界码（索引=码−3；`add eax,-3`）。
pub const ERROR_KEY_TABLE_LO: i32 = 0x03;
/// 表上界码（0xdb−3=0xd8＝末索引；`cmp eax,0xd8`）。
pub const ERROR_KEY_TABLE_HI: i32 = 0xdb;
/// 表项数（0xd8+1）。
pub const ERROR_KEY_TABLE_LEN: usize = 217;

/// 17 缺省(NULL)码——表内目标即缺省标签（探针 S7 断言序）。
pub const ERROR_KEY_NULL_CODES: [i32; 17] = [
    0x15, 0x20, 0x45, 0x54, 0x55, 0x64, 0x65, 0x66, 0x68, 0x6b, 0x71, 0x7c, 0x92, 0x94, 0xb7, 0xb8,
    0xb9,
];

/// 全表逐项转录（附录 B 217 项·索引=码−3；None=缺省 NULL）。
/// 200 键经 `.local/ctarget-names-ev/keys_6f353620.txt` 机械对拍
/// （order_error_table_e0213 期望数组生成自该导出件）。
pub const ERROR_KEY_TABLE: [Option<&'static str>; ERROR_KEY_TABLE_LEN] = [
    // 0x03
    Some("Nofood"),
    // 0x04
    Some("Invalidcontrolgroup"),
    // 0x05
    Some("Emptycontrolgroup"),
    // 0x06
    Some("Nonunitincontrolgroup"),
    // 0x07
    Some("Maxsupply"),
    // 0x08
    Some("Nogold"),
    // 0x09
    Some("Nolumber"),
    // 0x0a
    Some("Noroom"),
    // 0x0b
    Some("Canttransport"),
    // 0x0c
    Some("Cantdevour"),
    // 0x0d
    Some("Cantcyclone"),
    // 0x0e
    Some("Cantspiritwolf"),
    // 0x0f
    Some("Cantpossess"),
    // 0x10
    Some("Cantmanaburn"),
    // 0x11
    Some("Inventoryfull"),
    // 0x12
    Some("Needinventory"),
    // 0x13
    Some("Inventoryinteract"),
    // 0x14
    Some("Onlyattackers"),
    // 0x15
    None,
    // 0x16
    Some("Cantfindcorpse"),
    // 0x17
    Some("Cantfindfriendlycorpse"),
    // 0x18
    Some("Heromaxed"),
    // 0x19
    Some("HPmaxed"),
    // 0x1a
    Some("Manamaxed"),
    // 0x1b
    Some("HPmanamaxed"),
    // 0x1c
    Some("UnitHPmaxed"),
    // 0x1d
    Some("UnitManaMaxed"),
    // 0x1e
    Some("RepairHPmaxed"),
    // 0x1f
    Some("Targetrepair"),
    // 0x20
    None,
    // 0x21
    Some("Notentangledmine"),
    // 0x22
    Some("Notblightedmine"),
    // 0x23
    Some("Alreadyentangled"),
    // 0x24
    Some("Alreadyblightedmine"),
    // 0x25
    Some("Targetwispresources"),
    // 0x26
    Some("Targetblightedmine"),
    // 0x27
    Some("Entangleminefirst"),
    // 0x28
    Some("Blightminefirst"),
    // 0x29
    Some("Entangledminefull"),
    // 0x2a
    Some("Blightringfull"),
    // 0x2b
    Some("Nototherplayersmine"),
    // 0x2c
    Some("Targgetmine"),
    // 0x2d
    Some("Targgetresources"),
    // 0x2e
    Some("Treeoccupied"),
    // 0x2f
    Some("Humanbuilding"),
    // 0x30
    Some("Undeadbuilding"),
    // 0x31
    Some("Underconstruction"),
    // 0x32
    Some("Alreadyrebuilding"),
    // 0x33
    Some("Creeptoopowerful"),
    // 0x34
    Some("Hibernating"),
    // 0x35
    Some("Magicleashed"),
    // 0x36
    Some("Immunetomagic"),
    // 0x37
    Some("Holybolttarget"),
    // 0x38
    Some("Deathcoiltarget"),
    // 0x39
    Some("Dispelmagictarget"),
    // 0x3a
    Some("Coupletarget"),
    // 0x3b
    Some("Mounthippogryphtarget"),
    // 0x3c
    Some("Archerridertarget"),
    // 0x3d
    Some("Targetarmoredtransport"),
    // 0x3e
    Some("Needretrainablehero"),
    // 0x3f
    Some("Neednearbyhero"),
    // 0x40
    Some("Neednearbypatron"),
    // 0x41
    Some("Canttargetloc"),
    // 0x42
    Some("Cantattackloc"),
    // 0x43
    Some("Offblight"),
    // 0x44
    Some("Cantplace"),
    // 0x45
    None,
    // 0x46
    Some("Outofbounds"),
    // 0x47
    Some("Tooclosetomine"),
    // 0x48
    Some("Tooclosetohall"),
    // 0x49
    Some("Buildingblocked"),
    // 0x4a
    Some("Teleportfail"),
    // 0x4b
    Some("Stumpblocked"),
    // 0x4c
    Some("Cantland"),
    // 0x4d
    Some("Cantroot"),
    // 0x4e
    Some("Cantrootunit"),
    // 0x4f
    Some("Mustroottoentangle"),
    // 0x50
    Some("Minenotentangleable"),
    // 0x51
    Some("Mustbeclosertomine"),
    // 0x52
    Some("Notinrange"),
    // 0x53
    Some("UnderRange"),
    // 0x54
    None,
    // 0x55
    None,
    // 0x56
    Some("Cantdrop"),
    // 0x57
    Some("Cantpawn"),
    // 0x58
    Some("Outofstock"),
    // 0x59
    Some("Cooldownstock"),
    // 0x5a
    Some("Nottownhall"),
    // 0x5b
    Some("Notownportalhalls"),
    // 0x5c
    Some("Notthisunit"),
    // 0x5d
    Some("Targetunit"),
    // 0x5e
    Some("Targetground"),
    // 0x5f
    Some("Targetair"),
    // 0x60
    Some("Targetstructure"),
    // 0x61
    Some("Targetward"),
    // 0x62
    Some("Targetitem"),
    // 0x63
    Some("Targettree"),
    // 0x64
    None,
    // 0x65
    None,
    // 0x66
    None,
    // 0x67
    Some("Targetbridge"),
    // 0x68
    None,
    // 0x69
    Some("Targetmoveable"),
    // 0x6a
    Some("Targetnaval"),
    // 0x6b
    None,
    // 0x6c
    Some("Targetowned"),
    // 0x6d
    Some("Targetally"),
    // 0x6e
    Some("Targetneutral"),
    // 0x6f
    Some("Targetenemy"),
    // 0x70
    Some("Targetcontrol"),
    // 0x71
    None,
    // 0x72
    Some("Targethero"),
    // 0x73
    Some("Targetenemyhero"),
    // 0x74
    Some("Targetcorpse"),
    // 0x75
    Some("Targetfleshycorpse"),
    // 0x76
    Some("Targetbonecorpse"),
    // 0x77
    Some("Targetmechanical"),
    // 0x78
    Some("Targetstructuretree"),
    // 0x79
    Some("Targetorganicground"),
    // 0x7a
    Some("Targetancient"),
    // 0x7b
    Some("Targetundead"),
    // 0x7c
    None,
    // 0x7d
    Some("Targetmanauser"),
    // 0x7e
    Some("Targetbunkerunit"),
    // 0x7f
    Some("Targetwisp"),
    // 0x80
    Some("Targetacolyte"),
    // 0x81
    Some("Targetpit"),
    // 0x82
    Some("Needemptytree"),
    // 0x83
    Some("Needowltree"),
    // 0x84
    Some("Notowned"),
    // 0x85
    Some("Notself"),
    // 0x86
    Some("Notfriendly"),
    // 0x87
    Some("Notneutral"),
    // 0x88
    Some("Notenemy"),
    // 0x89
    Some("Nounits"),
    // 0x8a
    Some("Noground"),
    // 0x8b
    Some("Noair"),
    // 0x8c
    Some("Nostructure"),
    // 0x8d
    Some("Noward"),
    // 0x8e
    Some("Noitem"),
    // 0x8f
    Some("Notree"),
    // 0x90
    Some("Nowall"),
    // 0x91
    Some("Nodebris"),
    // 0x92
    None,
    // 0x93
    Some("Nobridge"),
    // 0x94
    None,
    // 0x95
    Some("Nonaval"),
    // 0x96
    Some("Notinvulnerable"),
    // 0x97
    Some("Nohero"),
    // 0x98
    Some("Notcorpse"),
    // 0x99
    Some("Notfleshycorpse"),
    // 0x9a
    Some("Notbonecorpse"),
    // 0x9b
    Some("Notmechanical"),
    // 0x9c
    Some("Notorganic"),
    // 0x9d
    Some("Notsapper"),
    // 0x9e
    Some("Notancient"),
    // 0x9f
    Some("Notsummoned"),
    // 0xa0
    Some("Nottransport"),
    // 0xa1
    Some("Notunsummoned"),
    // 0xa2
    Some("Notillusion"),
    // 0xa3
    Some("Notmorphing"),
    // 0xa4
    Some("Notdot"),
    // 0xa5
    Some("Illusionscantharvest"),
    // 0xa6
    Some("Illusionscantpickup"),
    // 0xa7
    Some("Cantpolymorphunit"),
    // 0xa8
    Some("Notundead"),
    // 0xa9
    Some("Notcargo"),
    // 0xaa
    Some("Nothidden"),
    // 0xab
    Some("Nothiddenitem"),
    // 0xac
    Some("Notdisabled"),
    // 0xad
    Some("Notfrozenbldg"),
    // 0xae
    Some("Alreadybeinghealed"),
    // 0xaf
    Some("Alreadybeingrepaired"),
    // 0xb0
    Some("Acolytealreadymining"),
    // 0xb1
    Some("Pitalreadysacrificing"),
    // 0xb2
    Some("Calltoarms"),
    // 0xb3
    Some("Backtowork"),
    // 0xb4
    Some("Calltoarmspeasant"),
    // 0xb5
    Some("Backtoworkmilitia"),
    // 0xb6
    Some("Battlestations"),
    // 0xb7
    None,
    // 0xb8
    None,
    // 0xb9
    None,
    // 0xba
    Some("Cantsee"),
    // 0xbb
    Some("Notliquidfirebldg"),
    // 0xbc
    Some("Notethereal"),
    // 0xbd
    Some("Needstealbuff"),
    // 0xbe
    Some("Needmeleeattacker"),
    // 0xbf
    Some("Needrangedattacker"),
    // 0xc0
    Some("Needspecialattacker"),
    // 0xc1
    Some("Needattacker"),
    // 0xc2
    Some("Needcaster"),
    // 0xc3
    Some("Needattackerorcaster"),
    // 0xc4
    Some("Nopreservationtarget"),
    // 0xc5
    Some("Canttransformitem"),
    // 0xc6
    Some("Notmocunit"),
    // 0xc7
    Some("Cantimpale"),
    // 0xc8
    Some("Needpositivebuff"),
    // 0xc9
    Some("Needposbufforsummoned"),
    // 0xca
    Some("Neednegativebuff"),
    // 0xcb
    Some("Absorbmana"),
    // 0xcc
    Some("Cantfindcoupletarget"),
    // 0xcd
    Some("Resistantskin"),
    // 0xce
    Some("Needsummoned"),
    // 0xcf
    Some("Cantsubmergethere"),
    // 0xd0
    Some("Alreadydoomed"),
    // 0xd1
    Some("Nomana"),
    // 0xd2
    Some("Cooldown"),
    // 0xd3
    Some("Cantdropitem"),
    // 0xd4
    Some("Canttakeitem"),
    // 0xd5
    Some("Cantuseitem"),
    // 0xd6
    Some("Notpowerup"),
    // 0xd7
    Some("Itemcooldown"),
    // 0xd8
    Some("Notonshoreline"),
    // 0xd9
    Some("Notdisabledinventory"),
    // 0xda
    Some("Notinvulnerablespell"),
    // 0xdb
    Some("Replaceme"),
];

/// 错误码→串键（R395③）：索引=码−3；出界（无符号 ja 语义）或表内缺省
/// 项→None。0xdd→None（出表＝无文本无音效直退·R395② 钉）。
pub fn error_string_key(code: i32) -> Option<&'static str> {
    let idx = code - ERROR_KEY_TABLE_LO;
    if idx < 0 || (idx as usize) >= ERROR_KEY_TABLE_LEN {
        return None;
    }
    ERROR_KEY_TABLE[idx as usize]
}

// ─────────────────────────
// C2：选集逐员订单尝试聚合（FUN_6f2765e0）
// ─────────────────────────

/// 选集逐员订单尝试聚合体语义（FUN_6f2765e0·ret 0x18）：
///
/// - 空选集（引擎 [sel+0x20c]==0 计数门，或 [sel+0xc]==0 空链门）→返
///   [`ORDER_UNRECOGNIZED`]（`mov edi,0xdd` 先置同返）；
/// - 逐员调用 `try_order`（引擎＝FUN_6f6806d0 点单下发原语六参透传；
///   零员节点 [node+8]==0 在节点域跳过，产品选集无空员承载）；
/// - 某员返 [`ORDER_ACCEPTED`]＝受理即出（`xor edi,edi`，后续员不触）；
/// - 否则按有符号比较（`cmp/cmovl`）取最小返码（初值 0xdd）。
pub fn aggregate_order_attempt<T, I, F>(members: I, mut try_order: F) -> i32
where
    I: IntoIterator<Item = T>,
    F: FnMut(T) -> i32,
{
    let mut min = ORDER_UNRECOGNIZED;
    for member in members {
        let r = try_order(member);
        if r == ORDER_ACCEPTED {
            return ORDER_ACCEPTED;
        }
        if r < min {
            min = r;
        }
    }
    min
}

// ─────────────────────────
// C3：返码显示交付面
// ─────────────────────────

/// 一条命令返码的反馈交付（文本半边=本模块表；音效半边=调用方显式输入）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FeedbackDelivery {
    /// 串键（FUN_6f353620 查得；显示经 FUN_6f350700——原语未建模）。
    pub text_key: Option<&'static str>,
    /// 音效交付只在有串键时成立（无串键＝无文本无音效直退·0xdd 钉）。
    pub sound: bool,
}

/// 返码→交付面（R395②③）：出表/缺省码→零提示（0xdd）；有串键按调用方
/// 音效判定交付（0x57＝音效表无此码→只交付串键）。逐码音效键控不在档
/// （见模块头边界）＝`sound_present` 显式输入。
pub fn feedback_delivery(code: i32, sound_present: bool) -> FeedbackDelivery {
    match error_string_key(code) {
        Some(key) => FeedbackDelivery {
            text_key: Some(key),
            sound: sound_present,
        },
        None => FeedbackDelivery {
            text_key: None,
            sound: false,
        },
    }
}

// ─────────────────────────
// C4：kind→发送码映射（R395①·R396 勘误一后口径）
// ─────────────────────────

/// `UnitOrderTargetPoint`（kind 2）。
pub const SENDER_TARGET_POINT: u32 = 0xa00_11;
/// `UnitOrderTargetImage`（kind 4·6 无光标信息形）。
pub const SENDER_TARGET_IMAGE: u32 = 0xa00_12;
/// `UnitOrderTargetImage2`（kind 0x100 臂一）。
pub const SENDER_TARGET_IMAGE_2: u32 = 0xa00_13;
/// `UnitOrderTargetImageFogged`（kind 4·6 有光标信息形）。
pub const SENDER_TARGET_IMAGE_FOGGED: u32 = 0xa00_14;
/// `UnitOrderTargetImageFogged2`（kind 0x100 臂二）。
pub const SENDER_TARGET_IMAGE_FOGGED_2: u32 = 0xa00_15;

/// 分派族五发送体（分派族尾 call 目标＋CNetCommand 码 imm32 站；名源
/// E-0210）。0xa0010 UnitOrderBasic（邻接体 0x6f69ffa0）不建模——回落臂
/// 分派条件未证（R396 勘误追记一）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SenderBody {
    /// 发送体址（分派族尾 call 目标）。
    pub body: u32,
    /// CNetCommand 码（imm32）。
    pub code: u32,
    /// 业务名（E-0210 70 命令码表）。
    pub name: &'static str,
}

/// 五发送体锚（按码升序）。
pub const SENDER_BODIES: [SenderBody; 5] = [
    SenderBody {
        body: 0x6f69_fcd0,
        code: SENDER_TARGET_POINT,
        name: "UnitOrderTargetPoint",
    },
    SenderBody {
        body: 0x6f69_feb0,
        code: SENDER_TARGET_IMAGE,
        name: "UnitOrderTargetImage",
    },
    SenderBody {
        body: 0x6f69_fda0,
        code: SENDER_TARGET_IMAGE_2,
        name: "UnitOrderTargetImage2",
    },
    SenderBody {
        body: 0x6f6a_0180,
        code: SENDER_TARGET_IMAGE_FOGGED,
        name: "UnitOrderTargetImageFogged",
    },
    SenderBody {
        body: 0x6f6a_02b0,
        code: SENDER_TARGET_IMAGE_FOGGED_2,
        name: "UnitOrderTargetImageFogged2",
    },
];

/// 码→业务名（E-0210；仅建模面五码；0xa0010 不在表——回落臂未证不建模）。
pub fn sender_code_name(code: u32) -> Option<&'static str> {
    SENDER_BODIES
        .iter()
        .find(|b| b.code == code)
        .map(|b| b.name)
}

/// kind→候选发送码（R395①）：
///
/// - `2`→[0xa0011]（点目标）；
/// - `4`·`6` 无光标信息形→[0xa0012]（图像目标；kind 4＝近距
///   'CloseEnoughRange' 变体门·e0340 join）；
/// - `4`·`6` 有光标信息形（`with_cursor_info`）→[0xa0014]；
/// - `0x100`→[0xa0013, 0xa0015] 两发送体并存（分派族两臂·臂选条件未证
///   ＝成对返回不择一）；
/// - 其他 kind→空。
pub fn sender_codes_for_kind(kind: u32, with_cursor_info: bool) -> &'static [u32] {
    match (kind, with_cursor_info) {
        (2, _) => &[SENDER_TARGET_POINT],
        (4, false) | (6, false) => &[SENDER_TARGET_IMAGE],
        (4, true) | (6, true) => &[SENDER_TARGET_IMAGE_FOGGED],
        (0x100, _) => &[SENDER_TARGET_IMAGE_2, SENDER_TARGET_IMAGE_FOGGED_2],
        _ => &[],
    }
}

// ─────────────────────────
// C5：光标 token 与着色（R395④）
// ─────────────────────────

/// 光标 token 注册表 11 串（e0262 R346 逐址断言·按址序：
/// 0x6f9895c0..0x6f989614＋0x6f95b308/0xc）。
pub const CURSOR_TOKENS: [&str; 11] = [
    "Normal",
    "Select",
    "Target",
    "TargetSelect",
    "InvalidTarget",
    "HoldItem",
    "Scroll",
    "Left",
    "Right",
    "Up",
    "Down",
];

/// 光标 id→token 业务名：钉值仅 4=InvalidTarget／5=HoldItem／6=Scroll／
/// 7=Left（R395④ 字节重证）；其余 id↔token 对应未钉→None。
pub fn cursor_token_for_id(id: u32) -> Option<&'static str> {
    match id {
        4 => Some("InvalidTarget"),
        5 => Some("HoldItem"),
        6 => Some("Scroll"),
        7 => Some("Left"),
        _ => None,
    }
}

/// 着色 RGB 表域项数（0x6f98dc24 起 3B/项·id*3 步进）。
pub const CURSOR_TINT_TABLE_LEN: usize = 18;

/// 前 9 项钉值（探针 S9 rd 断言；id0..7 四色周期×2·id8=ff0a20 破周期）。
/// id9..17 十项未钉＝沿留（[`ERROR_TINTS_OPEN`]）。
pub const CURSOR_TINTS_PINNED: [[u8; 3]; 9] = [
    [0xff, 0xff, 0xff],
    [0xff, 0xff, 0x00],
    [0xff, 0x00, 0x00],
    [0x00, 0xff, 0x00],
    [0xff, 0xff, 0xff],
    [0xff, 0xff, 0x00],
    [0xff, 0x00, 0x00],
    [0x00, 0xff, 0x00],
    [0xff, 0x0a, 0x20],
];

/// 未钉沿留清单：id9..17 十项字节（探针只断言前 9 组；补钉归取证窗）。
pub const ERROR_TINTS_OPEN: &str =
    "cursor tint id 9..17 bytes unpinned (probe pins first 9 entries only)";

/// 光标 id→着色 RGB（id*3 步进读 0x6f98dc24 表）：id0..8 返回钉值；
/// id9..17 表域内但未钉→None（沿留）；>17 出表域→None。
pub fn cursor_tint(id: u32) -> Option<[u8; 3]> {
    let idx = id as usize;
    if idx < CURSOR_TINTS_PINNED.len() {
        Some(CURSOR_TINTS_PINNED[idx])
    } else {
        None
    }
}
