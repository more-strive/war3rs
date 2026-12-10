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
