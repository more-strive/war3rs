//! WS2／派发槽 vt+0x48（槽18）实现类普查（定谳二；E-0231 增补（WSIM-EV）
//! §WS2，R222 WSIM-W 纯消费写码窗——纯常量登记＋跨域 const join，零行为）。
//!
//! 权威面＝`docs/evidence/e0231.md` 增补（WSIM-EV）§WS2＋
//! `evidence/summaries/e0231-wsimsub-ev-static.txt` §C（RTTI 佐证 vftable 全
//! 表：逐行 s17/s18/s19 三槽并列；分组表 1,068 组全量；purecall=0x6f771134；
//! 自检 e/f 在档）。普查基数三件全部机械可复数（vtable 总数=摘要头行、实现
//! 行/组数=§C 行机械计数——测试按同法复数对拍）。
//!
//! **定谳**：CPrBehavior 谱系内 vt+0x48 实现者**恰两类**＝族2/3 订阅 comp 宿
//! 主全集——`CBhPoBehavior`（slot18=0x6f102770，**WS8 定谳＝ret 4 空桩**）＋
//! `CBhPoProjectile`（slot18=0x6f120440＝唯一真体，E-0250 C6 互证）；基表
//! `CPrBehavior@0x6f9601e4` +0x44=0x6f771134 purecall；单位侧 SmartPosition
//! （9 槽）无 +0x48＝**单位不占 Behavior 队列**（E-0250 Z5/Z6 同向互证）。
//!
//! 负结论注记（§WS2）：`InstanceGenerator@VCAbility…` 族大量行＝generator 小
//! 表跨界读（共享目标 ×N），非 comp 宿主；CAbility 类主表未入 COL 佐证行集
//! （其计时回调载体＝WS1 容器类 slot2 订阅体的 callback 域——沿留②）。
//!
//! 缺席面（不落码）：`CBhPoBehavior` slot18 体已由 WS8 定谳为 `ret 4` 空桩
//! （无行为可落）；其 comp 创建链＝间接/惰建面（WS8 零直接站＋零指针字）＝
//! 沿留（`CBhPoBehavior` comp 惰建包装器面）。
//!
//! WS19（WSIM-EV5 R232）补节：comp 池 tag 键对 setter 桩表登记面
//! （0x6f1004c0＝桩表成员非函数——见文件尾 `BEHAVIOR_DESC_*` 常量组）。

/// 全镜像 COL 佐证 vtable 总数（摘要 L12「.rdata RTTI 佐证 vtable 计：3680」）。
pub const COL_VTABLE_TOTAL: u32 = 3680;
/// §C 实现行数（`vft=` 行机械计数＝3,191；逐行 s17/s18/s19 三槽并列，
/// 跨表误归属可能以邻槽值披露——§WS2 口径）。
pub const SLOT18_IMPLEMENT_ROWS: u32 = 3191;
/// §C 分组表组数（按 s18 目标分组机械计数＝1,068）。
pub const SLOT18_TARGET_GROUPS: u32 = 1068;

/// 谱系内实现者一：`NIpse::CBhPoBehavior` vftable（const join
/// [`crate::world_runtime::motion_dispatch::COMP_SIBLING_VFTABLE`] 同址）。
pub const VFT_CBH_PO_BEHAVIOR: u32 = 0x6f960a98;
/// `CBhPoBehavior` slot17（+0x44）＝purecall 跳板（摘要 §C 行直读）。
pub const CBH_PO_BEHAVIOR_SLOT17_PURECALL: u32 = 0x6f771134;
/// `CBhPoBehavior` slot18（+0x48）体址（**WS8 定谳＝单条 `ret 4` 空桩**——
/// 族2/3 comp 层中 Behavior 基族到期回调为占位空桩，真体仅 CBhPoProjectile
/// 〔FUN_6f120440，E-0250 C6〕；证据=`evidence/summaries/e0231-wsimsub2-ev-static.txt`
/// §C.1；const join [`crate::world_runtime::motion_dispatch::COMP_SIBLING_VT48`]）。
pub const CBH_PO_BEHAVIOR_SLOT18: u32 = 0x6f102770;

/// `CBhPoBehavior` comp ctor 0x6f0fbc20（WS8：**零直接站＋零指针字**——E8/E9
/// ＋dword 双通道；创建链＝间接/惰建面＝沿留，同 ProjectilePosition vt+0x0c 型）。
pub const CBH_PO_BEHAVIOR_CTOR: u32 = 0x6f0fbc20;
/// `CBhPoProjectile` comp ctor 0x6f0fbc40 直接站恰 2（WS8 对偶复钉＝R219 §E.5
/// 同：0x6f0fd474@0x6f0fd450／0x6f1013a6@0x6f101380；单源锚=
/// [`crate::world_runtime::motion_dispatch::COMP_CTOR`]）。
pub const CBH_PO_PROJECTILE_CTOR_SITES: [u32; 2] = [0x6f0fd474, 0x6f1013a6];

/// 谱系内实现者二：`NIpse::CBhPoProjectile` vftable（const join
/// [`crate::world_runtime::motion_dispatch::COMP_VFTABLE`] 同址）。
pub const VFT_CBH_PO_PROJECTILE: u32 = 0x6f960af8;
/// `CBhPoProjectile` slot17（+0x44）＝FUN_6f120520（E-0250 档面 vt+0x44 同体）。
pub const CBH_PO_PROJECTILE_SLOT17: u32 = 0x6f120520;
/// `CBhPoProjectile` slot18（+0x48）体（const join
/// [`crate::world_runtime::motion_dispatch::COMP_VT_48`]／`FN_VT48_TARGET`
/// 同址——E-0250 C6 互证、自检 e）。
pub const CBH_PO_PROJECTILE_SLOT18: u32 = 0x6f120440;

/// 基类 `NIpse::CPrBehavior` vftable（const join
/// [`crate::world_runtime::motion_dispatch::COMP_BASE_VFTABLE`] 同址）。
pub const VFT_CPR_BEHAVIOR_BASE: u32 = 0x6f9601e4;
/// 基表 +0x44（slot17）＝purecall 导入跳板（自检 f；MSVCR120!_purecall 经
/// 0x6f771134——§C 表头与 §C 行双面在档）。
pub const CPR_BEHAVIOR_BASE_SLOT17_PURECALL: u32 = 0x6f771134;
/// 基表 +0x48（slot18）行值（摘要 §C 行直读＝0x6f102770，与 CBhPoBehavior
/// 同目标——§WS2「跨表误归属可能以邻槽值披露」口径下如实登记，**谱系定谳
/// 不依赖基表行**：谱系内实现者恰两类＝§WS2 结论原文）。
pub const CPR_BEHAVIOR_BASE_SLOT18_ROW: u32 = 0x6f102770;

/// 单位侧 SmartPosition vftable（9 槽；E-0250 Z5/Z6 同向）。
pub const VFT_SMART_POSITION: u32 = 0x6f995710;
/// SmartPosition slot18（+0x48）行值＝0x6f0218c0（**非行为带**——§WS2
/// 「单位侧无 +0x48＝不占 Behavior 队列」按行带归类读法：无行为带实现）。
pub const SMART_POSITION_SLOT18_ROW: u32 = 0x6f0218c0;

/// 谱系内 vt+0x48 实现者全集（恰两类——§WS2 定谳行）。
///
/// 返回 (vftable, slot18 体) 对；行序＝摘要 §C 行序（CBhPoBehavior 先）。
#[allow(dead_code)]
pub fn lineage_implementers() -> [(u32, u32); 2] {
    [
        (VFT_CBH_PO_BEHAVIOR, CBH_PO_BEHAVIOR_SLOT18),
        (VFT_CBH_PO_PROJECTILE, CBH_PO_PROJECTILE_SLOT18),
    ]
}

// ── WS19：comp 池 tag 键对消费面——行为描述键对 setter 桩表登记面
//    （E-0231 增补（WSIM-EV5 R232）§WS19；R233 WSIM-W3 消费落档；纯登记
//    零行为——键对=行为类型主键+伴生标签键，产品无描述记录载体＝不建模，
//    与 [`super::subscription::PRODUCT_RETENTION_FACES`] ④ CBhPoBehavior
//    comp 惰建包装器取舍同域）。

/// 行为描述键对 setter 桩表窗（[0x6f100400,0x6f100600)——int3 分隔）。
pub const BEHAVIOR_DESC_STUB_TABLE_WINDOW: (u32, u32) = (0x6f10_0400, 0x6f10_0600);
/// 窗内微桩数（21 枚，int3 分隔）。
pub const BEHAVIOR_DESC_STUB_COUNT: usize = 21;
/// 微桩体长（15B＝`c7 41 0c imm32 / c7 41 10 imm32 / c3`；ECX=描述记录，
/// +0xc/+0x10=键对槽）。
pub const BEHAVIOR_DESC_STUB_SIZE: usize = 15;
/// 桩 0x6f1004c0 完整字节（`c7410c 6220203e c74110 6a72703e c3`——键对
/// =('b  >'=0x3e202062, 'jrp>'=0x3e70726a)；**桩表成员＝非函数**
/// （resolve_containing_procedure=not_in_procedure；job 层佐证=
/// procedure_callers invalid_request））。
pub const STUB_0X6F1004C0_BYTES: [u8; 15] = [
    0xc7, 0x41, 0x0c, 0x62, 0x20, 0x20, 0x3e, 0xc7, 0x41, 0x10, 0x6a, 0x72, 0x70, 0x3e, 0xc3,
];
/// 桩 0x6f1004c0 主键 dword（comp 池节点特征字同值——写站
/// FUN_6f0fd450 池分配/读站 FUN_6f102000 行为工厂分派臂→FUN_6f0fb380，
/// E-0250G L9502–9518 普查 3+3 站；非执行节零出现）。
pub const TAG_KEY_PRIMARY_0X6F1004C0: u32 = 0x3e20_2062;
/// 桩 0x6f1004c0 伴键 dword（=E-0267 §4 标签白名单同族键域成员；
/// 同表伴键 0x6066636c/0x606c6b6c/0x6070696c 等同域）。
pub const TAG_KEY_SECONDARY_0X6F1004C0: u32 = 0x3e70_726a;
/// 桩 0x6f1004c0 表内址（非函数——E-0250G census「fn=0x6f1004c0」勘正候选
/// ＝该站应记「桩 0x6f1004c0」；已由 WSIM-EV5 R232 核转 e0250.md 对账注记
/// 登记，归 E-0250G 域窗裁决）。
pub const STUB_0X6F1004C0_ADDR: u32 = 0x6f10_04c0;
/// 桩表键对槽（描述记录 +0xc=主键／+0x10=伴键）。
pub const BEHAVIOR_DESC_KEY_SLOTS: [u32; 2] = [0xc, 0x10];

// ── WS22（WSIM-EV6 R234）：桩表续表收口——全域 [0x6f100400,0x6f100630)
//    24 枚键对桩＋表后邻接域定谳（纯登记零行为；窗一 WS19 常量维持） ──

/// 桩表全域窗（WS22 收口：窗一 [0x6f100400,0x6f100600) 21 枚＋续窗三枚＝
/// **[0x6f100400,0x6f100630) 共 24 枚键对桩**——续表无第五枚）。
pub const BEHAVIOR_DESC_STUB_TABLE_WINDOW_FULL: (u32, u32) = (0x6f10_0400, 0x6f10_0630);
/// 桩表全域桩数（21＋3＝24）。
pub const BEHAVIOR_DESC_STUB_COUNT_FULL: usize = 24;
/// 续窗三枚同键双写桩地址序（0x6f100600/0x6f100610/0x6f100620——15B 同款
/// c7410c/c74110/c3；**k1==k2 同键双写形为新形态**，窗一 21 枚全异键对）。
pub const STUB_SAME_KEY_ADDRS: [u32; 3] = [0x6f10_0600, 0x6f10_0610, 0x6f10_0620];
/// 桩 0x6f100600 键对＝('amp^','amp^')（0x5e706d61²——池默认特征字主键
/// 同值，[`super::region_pool::DEFAULT_FEATURE_PRIMARY`] 同 dword）。
pub const STUB_0X6F100600_KEYS: (u32, u32) = (0x5e70_6d61, 0x5e70_6d61);
/// 桩 0x6f100610 键对＝('nga^','nga^')（0x5e61676e²）。
pub const STUB_0X6F100610_KEYS: (u32, u32) = (0x5e61_676e, 0x5e61_676e);
/// 桩 0x6f100620 键对＝('fda^','fda^')（0x5e616466²）。
pub const STUB_0X6F100620_KEYS: (u32, u32) = (0x5e61_6466, 0x5e61_6466);
/// 续表三键 '^'(0x5e) 尾主键族（E-0267 §4 标签伴键 0x60 '`' 尾族零新增
/// join）；'amp^' 在 FUN_6f102000 分派双臂在档（单键臂→0x6f0fb740/双键对臂
/// →池取 0x6f0f8610）；**'nga^'/'fda^' 无分派臂＝纯描述桩**（普查面差异）。
pub const STUB_SAME_KEY_TAG_TAIL: u8 = 0x5e;
/// 表后填充行窗 [0x6f100630,0x6f100670)＝4×16B `c20400cc+12cc` 填充
/// （`c2 04 00`＝ret 4 编码但 ABI 与键对桩 c3 尾不合——**形态未定名，
/// 登记不造**）。
pub const STUB_TABLE_PAD_WINDOW: (u32, u32) = (0x6f10_0630, 0x6f10_0670);
/// 表后填充行字节钉（16B `c2 04 00 cc`＋12×`cc`）。
pub const STUB_TABLE_PAD_ROW: [u8; 16] = [
    0xc2, 0x04, 0x00, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc,
];
/// 表后 unlink 成员函数族窗起点（0x6f100670——**CPoPos 系 vtable 槽函数区**，
/// 在库锚 0x6f100970=CPoPos vt+0x04/0x6f1009f0=CPoPosCl vt+0x04，e0250g
/// L5220-5221；桩表面至此收口）。
pub const UNLINK_FAMILY_WINDOW_START: u32 = 0x6f10_0670;
/// unlink 族全体数（0x40 步进×14：0x6f100670..0x6f1009b0）。
pub const UNLINK_FAMILY_COUNT: usize = 14;
/// unlink 族步进（0x40）。
pub const UNLINK_FAMILY_STRIDE: u32 = 0x40;
/// unlink 族体头字节钉（`56 57 8b f1 e8`＝push esi/push edi/mov esi,ecx/
/// call rel32——仅 e8 目标互异）。
pub const UNLINK_BODY_HEAD: [u8; 5] = [0x56, 0x57, 0x8b, 0xf1, 0xe8];
/// unlink 族体尾字节钉（`8b 47 14 89 01 ff 4f 18 89 4f 14 5f 5e c3`＝
/// [esi+0x4] 节点/[esi+0x8] prev、容器头 [esi-4]、计数 [obj+0x14]→[容器头
/// 域]、[obj+0x18]--——**侵入式链表 erase 体**；体长 62B＝探针断言
/// tail@[at+0x30,at+0x3E)；摘要描述行「63B」＝探针消息串残留勘误候选，
/// 详情档/探针断言 62B 为准）。
pub const UNLINK_BODY_TAIL: [u8; 14] = [
    0x8b, 0x47, 0x14, 0x89, 0x01, 0xff, 0x4f, 0x18, 0x89, 0x4f, 0x14, 0x5f, 0x5e, 0xc3,
];
/// unlink 族体长（62B——见 [`UNLINK_BODY_TAIL`] 注记）。
pub const UNLINK_BODY_SIZE: usize = 62;
/// unlink 族首体址（0x6f100670）。
pub const UNLINK_BODY_FIRST: u32 = 0x6f10_0670;
/// unlink 族末体址（0x6f1009b0——第 14 体）。
pub const UNLINK_BODY_LAST: u32 = 0x6f10_09b0;
/// 第 15 体截窗头（0x6f1009f0——e0250g CPoPosCl vt+0x04 在库锚同址）。
pub const UNLINK_PARTIAL_HEAD: u32 = 0x6f10_09f0;
