//! 单位点击/订单确认音反馈纯核（E-0213 增补 CTARGET-NAMES-EV R395⑤／R396①＋
//! CLICKCONFIRM-EV R399＋CTARGET-TAIL-EV R398 消费，2026-12-16 UNITACK-W，对局
//! 台账 R411；**2026-12-16 BATTLE-PWIRE-W R418 增补**＝BATTLE-ORDREAL-EV
//! R415（返值域终表/折叠器 FUN_6f33dea0/门内表 250ms 节流窗/勘误⑥②
//! YesAttack 归名）＋R417（[CUnit+0x5c] 五位业务名·e0318 增补节）消费）。
//!
//! # 证据链（全部在库；探针 clickconfirm 70 断言／ctarget-names 174 断言双跑同哈希）
//!
//! - **右键分派带 FUN_6f38b940 尾段确认音路由**（R395⑤＋R396①）：
//!   `ecx=订单 id`（非-thiscall）／`edx=单位`；订单 id∈{0xd000f attack,
//!   0xd0010 attackground} ∧ 对象非空∧ 种族顶字节门（`dword[obj+0x30]>>0x18`
//!   后 `-0x41 ≤ 0x19`＝'A'..'Z'）→ FUN_6f6737c0(unit)（Warcry 后缀 5）→
//!   零则 FUN_6f6735c0(unit)（R395⑤ 业务名 AutoCastButtonClick）→零则
//!   FUN_6f673640(unit)（Yes 后缀 2）；他订单／对象空直走 FUN_6f673640。
//!   字节细目：种族字母门不过＝`ja 0x6f38b9eb` 直呼 FUN_6f6735c0（跳过
//!   Warcry，仍可落 Yes）；对象空＝`je 0x6f38b9f4` 直呼 FUN_6f673640。
//! - **战吼确认体 FUN_6f6737c0**（156B·thiscall=单位·R396①）：FUN_6f677e90
//!   复位→FUN_6f33d980 门（零→返 1）→`dec [0x6fb6a018]`（@0x6f6737e3）；
//!   非负→返 0；负→`js` 到 PRNG FUN_6f199400(0x6fbe610c) 重填（`shld/shl ×4`
//!   ＋原值＋4＝`high32(5p)+4`·@0x6f673803/809/80c/810/812/815）→目标点缓存
//!   FUN_6f666d50（out 12B, force=0）→FUN_6f33bcb0(unit, 后缀 5=Warcry, &pt,
//!   0, 0x10, 0, unit)→返回 2 清计数／返回 1 返 0／否则返 1（`setne`）。
//! - **通用确认体 FUN_6f673640**（83B·thiscall=单位·R396①）：同门链→
//!   目标点缓存→FUN_6f33bcb0(unit, 后缀 2=Yes, &pt, 0, 0, 0)→布尔化
//!   `dec/neg/sbb/neg` @0x6f673687–68d。**字节级真值＝`(r != 1)`**（r=1→0，
//!   其余→1；unicorn 对拍八值＋探针 S11b 字节钉 `48f7d85e1bc0f7d8`）——R396
//!   散文「==1 为真」与字节相反，消费期勘误候选已登记（不回改原文）。
//! - **点击确认总装体 CUnit vt slot101＝FUN_6f67a2e0 尾段三支**（R399）：
//!   主支（0x6f67a64d）：[ebp-0x14]≠0 ∧ 句柄对 [unit+0xc/0x10] 命中哨兵
//!   [0x6fb69e70/74] → 跳过复位；否则 FUN_6f677e90 复位＋写哨兵；FUN_6f359940
//!   (ecx=0) 空借出臂；FUN_6f66e310(bit25)∨FUN_6f66ecd0(bit26)→FUN_6f33b330
//!   ConstructingBuilding→ret；否则 [unit+0x5c] bit19(0x80000) 置位→
//!   ++[0x6fbec288]≥0x2a(42)→FUN_6f35df10 彩蛋发送体；[0x6fbec284]≥3→
//!   FUN_6f6736a0 Pissed 支（后复检≥3 则跳过 slot103）；vt+0x19c(slot103)
//!   尾调→ret 0x14。副支（0x6f67a6e7/0x6f67a6ef）：esi==0 ∧ !bit19→
//!   FUN_6f677e90 复位→FUN_6f33b410 列点击音→ret 0x14。
//! - **彩蛋发送体 FUN_6f35df10**（42 连击·R399）：ecx≠0 门→栈记录布局
//!   {+0x00 vt 0x6f986ecc／+0x04=0／+0x08=0xa0021／+0x0c=0／+0x10=2／
//!   word+0x14=0x21／+0x18=[unit+0xc]／+0x1c=[unit+0x10]}→FUN_6f35a390
//!   提交臂（@0x6f35df78）。0xa0021＝CNetCommandCheatCritter（E-0210 码表
//!   表 1·子码 0x21）。
//! - **位基门 FUN_6f66ea60**（[unit+0x5c] bit16 基旗→arg/byte0-bit7(0x80)→
//!   bit27(0x8000000) 三级精化·ret 4）与 bit25/bit26 谓词 FUN_6f66e310／
//!   FUN_6f66ecd0 字节直读（S3 站钉）。
//! - **ack 返值域终表＋折叠器（R415 定谳⑤c）**：FUN_6f33bcb0 返值域
//!   {0,1,2,3,4}＝{0=门拒/装载失败（负缓存已插）, 1=负缓存静默, 2=播放成功,
//!   3=音组模板缺此类型音（标签查找失败）, 4=距离裁剪/ZOOMEDINONLY/文件名/
//!   master/折叠器其他码}；折叠器 FUN_6f33dea0（34B 全形字节钉
//!   `83e900741a49741183e9027406b804000000c3b802000000c3b801000000c333c0c3`）
//!   ＝{0→0, 1→1, 3→2, 其他→4}；Pissed 支 −1＝返值域外防御死值（域无 −1）。
//! - **门内表 250ms 节流窗（R415 定谳⑤d）**：FUN_6f33d980＝桶基
//!   [0x6fbe5ef4]＋掩码 [0x6fbe5efc]（BSS 裸槽·运行期初始化链未定位＝
//!   他机件，不建模）走查；登记体 0x6f335ae0＝FUN_6f32d8d0 GetOrAdd 节点
//!   ＋GetTickCount（FUN_6f154d30 thunk）+0xfa→节点+0x18 截止；撤销体
//!   FUN_6f33c290＝FUN_6f65c480 单位清理链（bit16 门）尾段；播后登记宿主
//!   FUN_6f33ddd0（E8 零 caller 静态孤儿＝vt/函数指针承载候选·沿留）。
//!   门语义＝门开（返 0）→播→播后登记 250ms 截止→窗内再点门关（返 1）
//!   →单位清理撤节点。产品面＝[`AckThrottleTable`]。
//! - **勘误⑥②（R415 字节级复核·回写消费）**：FUN_6f6735c0＝**YesAttack
//!   确认体**（`mov edx,3`@0x6f6735fa·后缀 3）——R395⑤/R398「AutoCast
//!   ButtonClick」业务名张冠李戴；AutoCastButtonClick 真宿主＝FUN_6f673620
//!   （21B：FUN_6f677e90 复位→`mov ecx,0x6fa4cf58`→FUN_6f33bc20→返 1；
//!   静态站 0x6f67362a∈该体）。确认音路由第二跳实际播 YesAttack。
//! - **R417 五位业务名**（e0318 增补节位表补条）：bit16=morph 形态写入旗／
//!   bit19=42 击彩蛋资格旗／bit25=建造中反馈旗 A／bit26=建造中反馈旗 B／
//!   bit27=slot60 位基门末判（[`FLAGS_5C_NAMED_BITS`]）。
//!
//! # 显式输入 / 闭包边界（未在档内部不建模）
//!
//! - FUN_6f33d980 门＝`gate_nonzero: bool`（字节：门返回非零→继续；零→返 1）；
//! - FUN_6f33bcb0 音组组合件＝`ack` 闭包返 i32（调用形 `AckCall` 显式承载后缀
//!   与四栈参）；PRNG FUN_6f199400＝`prng` 闭包返 u32；目标点缓存
//!   FUN_6f666d50＝`sample_point` 闭包返 [f32; 3]；
//! - FUN_6f6735c0／FUN_6f6736a0（Pissed）／FUN_6f35a390 提交臂＝闭包显式输入；
//! - FUN_6f677e90 复位四写站已由 R398 S2 全 41B 字节钉（[0x6fbec284]=0／
//!   [0x6fbec288]=0／[0x6fb69e70]=-1／[0x6fb69e74]=-1），落 [`ClickSession::reset`]；
//! - 位数 42／3 阈值与哨兵语义为常量；`[CUnit+0x5c]` bit19/25/26/27/16 业务名
//!   归 E-0318/E-0340 域窗（沿留，不猜）。
//! - 只引用 audio.rs 既有常量（`click_wrappers::CONSTRUCTING_BUILDING`／
//!   `click_stations::LOOKUP`/静态站 `site=0x6f67_362a` AutoCastButtonClick
//!   标签），不改 audio.rs。

use crate::audio;
use crate::world_runtime::unit_orders::ORDER_ATTACK;

use super::order_error::FN_RIGHT_CLICK_DISPATCH;

// ─────────────────────────
// 址锚（R395⑤／R396①／R399／R398 站钉）
// ─────────────────────────

/// 右键分派带（单源复用 order_error 址锚；非-thiscall ecx=订单 id、edx=单位）。
pub const FN_CONFIRM_ROUTE: u32 = FN_RIGHT_CLICK_DISPATCH;
/// 战吼确认体（attack/attackground 专属·156B）。
pub const FN_WARCRY_CONFIRM: u32 = 0x6f67_37c0;
/// 通用订单确认体（83B）。
pub const FN_COMMON_CONFIRM: u32 = 0x6f67_3640;
/// 路由第二跳＝YesAttack 确认体（R415 勘误⑥② 归名：`mov edx,3`@0x6f6735fa
/// ＝后缀 3；R395⑤「AutoCastButtonClick」业务名张冠李戴已翻）。
pub const FN_YESATTACK_CONFIRM: u32 = 0x6f67_35c0;
/// AutoCastButtonClick 真宿主（FUN_6f673620·21B：FUN_6f677e90 复位→
/// `mov ecx,0x6fa4cf58`→FUN_6f33bc20→返 1；R415 勘误⑥②）。
pub const FN_AUTOCAST_CLICK_TRUE_HOST: u32 = 0x6f67_3620;
/// Pissed 后缀支（104B·FUN_6f6736a0）。
pub const FN_PISSED_BRANCH: u32 = 0x6f67_36a0;
/// 点选确认总装体 CUnit vt slot101（vt 0x6fa4a704+0x194）。
pub const FN_CLICK_CONFIRM_TAIL: u32 = 0x6f67_a2e0;
/// ack 语音全局节流门（67B·FUN_6f33d980）——未建模，`gate_nonzero` 显式输入。
pub const FN_ACK_GATE: u32 = 0x6f33_d980;
/// 点击会话节流状态复位原语（41B·FUN_6f677e90）。
pub const FN_ACK_RESET: u32 = 0x6f67_7e90;
/// ack 族音组组合件（FUN_6f33bcb0）——未建模，`ack` 闭包显式输入。
pub const FN_ACK_GROUP: u32 = 0x6f33_bcb0;
/// PRNG 抽取体（FUN_6f199400）——未建模，`prng` 闭包显式输入。
pub const FN_ACK_PRNG: u32 = 0x6f19_9400;
/// 目标点缓存读出/刷新原语（FUN_6f666d50）——未建模，`sample_point` 显式输入。
pub const FN_TARGET_POINT_CACHE: u32 = 0x6f66_6d50;
/// 42 连击彩蛋发送体（FUN_6f35df10）。
pub const FN_CHEAT_CRITTER_SEND: u32 = 0x6f35_df10;
/// 彩蛋提交臂（FUN_6f35a390）——未建模，闭包显式输入。
pub const FN_CHEAT_COMMIT_ARM: u32 = 0x6f35_a390;
/// bit25 谓词体（FUN_6f66e310）。
pub const FN_BIT25_PREDICATE: u32 = 0x6f66_e310;
/// bit26 谓词体（FUN_6f66ecd0）。
pub const FN_BIT26_PREDICATE: u32 = 0x6f66_ecd0;
/// [CUnit+0x5c] 位基门（FUN_6f66ea60）。
pub const FN_FLAGS_5C_GATE: u32 = 0x6f66_ea60;
/// 空借出委派薄包装（FUN_6f359940，ecx=0 空借出臂）。
pub const FN_BORROW_DELEGATE: u32 = 0x6f35_9940;
/// 列点击音（FUN_6f33b410＝5B thunk→FUN_6f33bc20；e0333 在档名）。
pub const FN_CLICK_SOUND_COLUMN: u32 = 0x6f33_b410;
/// ConstructingBuilding 种族音包装体（单源引用 audio.rs 既有常量）。
pub const FN_CONSTRUCTING_SOUND: u32 = audio::click_wrappers::CONSTRUCTING_BUILDING;
/// 点击音查找体 FUN_6f33bc20（单源引用 audio.rs）。
pub const FN_CLICK_SOUND_LOOKUP: u32 = audio::click_stations::LOOKUP;
/// AutoCastButtonClick 标签静态站 site（audio.rs 静态站表 join）——
/// 站 0x6f67362a∈真宿主 FUN_6f673620 体内（R415 勘误⑥② 对合）。
pub const SITE_AUTOCAST_CLICK_LABEL: u32 = 0x6f67_362a;
/// ack 返码折叠器（FUN_6f33dea0·34B：{0→0,1→1,3→2,其他→4}·R415 ⑤c）。
pub const FN_ACK_FOLD: u32 = 0x6f33_dea0;
/// GetTickCount IAT thunk（FUN_6f154d30＝jmp [0x6f94e1d8]·R398 IAT join）。
pub const FN_GETTICKCOUNT_THUNK: u32 = 0x6f15_4d30;
/// ack 节流表桶基 BSS 槽（0x6fbe5ef4；Game.dll 内零静态写站＝运行期初始化
/// 链未定位·他机件不建模）。
pub const ACK_GATE_TABLE_BASE_ADDR: u32 = 0x6fbe_5ef4;
/// ack 节流表掩码 BSS 槽（0x6fbe5efc；同上运行期件）。
pub const ACK_GATE_TABLE_MASK_ADDR: u32 = 0x6fbe_5efc;
/// ack 节流表容器头（0x6fbe5ed8·GetOrAdd/链摘除虚调宿主）。
pub const ACK_GATE_CONTAINER_ADDR: u32 = 0x6fbe_5ed8;
/// 节流窗登记体（0x6f335ae0·97B：[0x6fbe61c4] 前置门→GetOrAdd→+0x18=
/// GetTickCount+0xfa 截止；E8 恰 1 caller∈FUN_6f33ddd0）。
pub const FN_ACK_THROTTLE_REGISTER: u32 = 0x6f33_5ae0;
/// 节流表 GetOrAdd 核（FUN_6f32d8d0·E-0149 vt+4 虚调同构第六孪生）。
pub const FN_ACK_THROTTLE_GETORADD: u32 = 0x6f32_d8d0;
/// 节流窗撤销体（FUN_6f33c290·107B：FUN_6f33e830 链摘除；E8 恰 1 caller∈
/// FUN_6f65c480 单位清理链）。
pub const FN_ACK_THROTTLE_REMOVE: u32 = 0x6f33_c290;
/// 播后节流登记宿主（FUN_6f33ddd0·SEH·E8 零 caller 静态孤儿＝vt/函数指针
/// 承载候选·R415 沿留①）。
pub const FN_ACK_THROTTLE_HOST: u32 = 0x6f33_ddd0;
/// 单位清理链尾段宿主（FUN_6f65c480·`test [esi+0x5c],0x10000` bit16 门→
/// 撤销体＋定时器族移除；R415 ⑤d 在档）。
pub const FN_ACK_CLEANUP_HOST: u32 = 0x6f65_c480;
/// 轮转计数自增原语（FUN_6f66b440·6B＝inc [0x6fbec284];ret·R398 ④）。
pub const FN_ROTATE_INCREMENT: u32 = 0x6f66_b440;
/// ack 节流窗时长（0xfa＝250ms·节点+0x18=GetTickCount+0xfa）。
pub const THROTTLE_WINDOW_TICKS: u32 = 0xfa;

/// 彩蛋记录 vt（0x6f986ecc）。
pub const CHEAT_CRITTER_VT: u32 = 0x6f98_6ecc;
/// 彩蛋命令码 0xa0021（CNetCommandCheatCritter·E-0210 表 1）。
pub const CHEAT_CRITTER_COMMAND_CODE: u32 = 0x000a_0021;
/// 彩蛋 word 子码 0x21。
pub const CHEAT_CRITTER_SUBCODE: u16 = 0x21;
/// 彩蛋记录 +0x10 载荷类型字段值 2。
pub const CHEAT_CRITTER_PAYLOAD_KIND: u32 = 2;

/// 战吼节流计数全局 0x6fb6a018。
pub const WARCRY_THROTTLE_ADDR: u32 = 0x6fb6_a018;
/// PRNG 状态源 0x6fbe610c。
pub const PRNG_SOURCE_ADDR: u32 = 0x6fbe_610c;
/// 点击轮转/Pissed 计数全局 0x6fbec284。
pub const PISSED_COUNTER_ADDR: u32 = 0x6fbe_c284;
/// 连续点击计数全局 0x6fbec288。
pub const CLICK_COUNTER_ADDR: u32 = 0x6fbe_c288;
/// 上次点击对象句柄对哨兵 A（0x6fb69e70）。
pub const CLICK_SENTINEL_A_ADDR: u32 = 0x6fb6_9e70;
/// 上次点击对象句柄对哨兵 B（0x6fb69e74）。
pub const CLICK_SENTINEL_B_ADDR: u32 = 0x6fb6_9e74;

/// 42 连击阈值（`cmp eax,0x2a; jl` @0x6f67a6af）。
pub const CLICK_COMBO_THRESHOLD: i32 = 0x2a;
/// Pissed 触发阈值（`cmp [0x6fbec284],3; jb` @0x6f67a6bb）。
pub const PISSED_THRESHOLD: u32 = 3;

/// 订单 id：attackground（E-0310 Q4 order_table／0x6fa4a67c 常量池）。
pub const ORDER_ATTACKGROUND: u32 = 0x000d_0010;

/// 订单 id：attack（单源复用 world_runtime::unit_orders）。
pub const ORDER_ATTACK_ID: u32 = ORDER_ATTACK;

/// [CUnit+0x30] 种族 dword 顶字节（`shr eax,0x18`）。
pub const CUNIT_RACE_OFF: u32 = 0x30;
/// [CUnit+0x0c] 句柄对 A。
pub const CUNIT_HANDLE_A_OFF: u32 = 0x0c;
/// [CUnit+0x10] 句柄对 B。
pub const CUNIT_HANDLE_B_OFF: u32 = 0x10;
/// [CUnit+0x5c] 位域偏移。
pub const CUNIT_FLAGS_5C_OFF: u32 = 0x5c;

/// [CUnit+0x5c] bit7（0x80；FUN_6f66ea60 第二级精化位）。
pub const CUNIT_FLAGS_BIT7: u32 = 0x80;
/// [CUnit+0x5c] bit16（0x10000；morph 形态写入旗〔R417〕＝FUN_6f66ea60 基旗）。
pub const CUNIT_FLAGS_BIT16: u32 = crate::world_runtime::unit_attrs::unit_flags_5c::STRUCTURE;
/// [CUnit+0x5c] bit19（0x80000；42 击彩蛋资格旗〔R417〕＝本域连击门读方）。
pub const CUNIT_FLAGS_BIT19: u32 = 0x8_0000;
/// [CUnit+0x5c] bit25（0x2000000；建造中反馈旗 A〔R417〕＝ConstructingBuilding
/// 谓词 FUN_6f66e310）。
pub const CUNIT_FLAGS_BIT25: u32 = 0x200_0000;
/// [CUnit+0x5c] bit26（0x4000000；建造中反馈旗 B〔R417〕＝谓词 FUN_6f66ecd0）。
pub const CUNIT_FLAGS_BIT26: u32 = 0x400_0000;
/// [CUnit+0x5c] bit27（0x8000000；slot60 位基门末判〔R417〕）。
pub const CUNIT_FLAGS_BIT27: u32 = crate::world_runtime::unit_attrs::unit_flags_5c::ROOTED;

/// [CUnit+0x5c] 五位业务名终表（R417 e0318 增补节位表补条·位谱
/// bit16:3/bit19:10/bit25:34/bit26:4/bit27:12 站）。
pub const FLAGS_5C_NAMED_BITS: [(u32, &str); 5] = [
    (CUNIT_FLAGS_BIT16, "morph 形态写入旗"),
    (CUNIT_FLAGS_BIT19, "42 击彩蛋资格旗"),
    (CUNIT_FLAGS_BIT25, "建造中反馈旗 A"),
    (CUNIT_FLAGS_BIT26, "建造中反馈旗 B"),
    (CUNIT_FLAGS_BIT27, "slot60 位基门末判"),
];

/// ack 后缀（e0279 后缀表 0x6fb696b4 前六项；R398 定谳）。
pub mod ack_suffix {
    pub const WHAT: u32 = 0;
    pub const PISSED: u32 = 1;
    pub const YES: u32 = 2;
    pub const YES_ATTACK: u32 = 3;
    pub const READY: u32 = 4;
    pub const WARCRY: u32 = 5;
}

// ─────────────────────────
// C1：确认音路由（FUN_6f38b940 尾段）
// ─────────────────────────

/// 种族字母门：`(dword >> 0x18) - 0x41 <= 0x19`（'A'..'Z'）。
pub fn race_letter_gate(race_dword: u32) -> bool {
    let top = (race_dword >> 24) as u8;
    top.wrapping_sub(0x41) <= 0x19
}

/// 订单是否 attack／attackground（特判支订单集）。
pub fn is_attack_order(order_id: u32) -> bool {
    order_id == ORDER_ATTACK_ID || order_id == ORDER_ATTACKGROUND
}

/// 确认音路由命中臂。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfirmArm {
    /// FUN_6f6737c0（Warcry 后缀 5）。
    Warcry,
    /// FUN_6f6735c0（YesAttack 后缀 3·R415 勘误⑥② 归名；
    /// 原「AutoCastButtonClick」业务名张冠李戴）。
    YesAttack,
    /// FUN_6f673640（Yes 后缀 2）。
    Yes,
}

/// 确认音路由结果（最终命中臂、返值与已尝试闭包记录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfirmRouteResult {
    pub arm: ConfirmArm,
    pub value: i32,
    pub warcry_called: bool,
    pub autocast_called: bool,
}

/// 确认音路由（FUN_6f38b940 尾段 0x6f38b9b9..0x6f38b9fb）：
///
/// - attack／attackground ∧ 对象非空：种族顶字节过门→warcry；返回非零停链；
///   零→YesAttack 确认体（FUN_6f6735c0·R415 勘误归名）；返回非零停链；零→yes；
/// - attack／attackground ∧ 对象非空 ∧ 种族门不过→跳过 warcry 直走 YesAttack；
/// - attack／attackground ∧ 对象空→直走 yes；
/// - 他订单→直走 yes。
pub fn confirm_route<W, A, Y>(
    order_id: u32,
    object_present: bool,
    race_dword: u32,
    mut warcry: W,
    mut autocast: A,
    mut yes: Y,
) -> ConfirmRouteResult
where
    W: FnMut() -> i32,
    A: FnMut() -> i32,
    Y: FnMut() -> i32,
{
    let mut warcry_called = false;
    let mut autocast_called = false;
    if object_present && is_attack_order(order_id) {
        if race_letter_gate(race_dword) {
            let v = warcry();
            warcry_called = true;
            if v != 0 {
                return ConfirmRouteResult {
                    arm: ConfirmArm::Warcry,
                    value: v,
                    warcry_called,
                    autocast_called,
                };
            }
        }
        let v = autocast();
        autocast_called = true;
        if v != 0 {
            return ConfirmRouteResult {
                arm: ConfirmArm::YesAttack,
                value: v,
                warcry_called,
                autocast_called,
            };
        }
    }
    let v = yes();
    ConfirmRouteResult {
        arm: ConfirmArm::Yes,
        value: v,
        warcry_called,
        autocast_called,
    }
}

// ─────────────────────────
// C2/C3：确认体与点击会话状态
// ─────────────────────────

/// 点击确认四全局会话状态（R398 S2 复位原语全 41B 四写站）：
/// `[0x6fbec284]`（Pissed 轮转计数）／`[0x6fbec288]`（连击计数）／
/// `[0x6fb69e70]`/`[0x6fb69e74]`（上次点击对象句柄对哨兵，复位写 −1）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClickSession {
    /// [0x6fbec284] Pissed 轮转计数（0x6f66b440 inc；Pissed 支可清 0）。
    pub pissed_counter: u32,
    /// [0x6fbec288] 连续点击计数（bit19 路径 inc，≥42 触发彩蛋）。
    pub click_counter: i32,
    /// [0x6fb69e70] 上次点击对象句柄 A。
    pub sentinel_a: u32,
    /// [0x6fb69e74] 上次点击对象句柄 B。
    pub sentinel_b: u32,
}

impl ClickSession {
    /// 复位态（FUN_6f677e90 四写站结果：两计数=0、两句柄=-1）。
    pub const fn reset_state() -> Self {
        Self {
            pissed_counter: 0,
            click_counter: 0,
            sentinel_a: u32::MAX,
            sentinel_b: u32::MAX,
        }
    }

    /// FUN_6f677e90 复位原语四写站（R398 S2 全 41B：
    /// `c705 84c2be6f 00000000`／`c705 88c2be6f 00000000`／
    /// `c705 709eb66f ffffffff`／`c705 749eb66f ffffffff`）。
    pub fn reset(&mut self) {
        *self = Self::reset_state();
    }

    /// 轮转计数自增原语（FUN_6f66b440·6B＝`inc [0x6fbec284];ret`·R398 ④）：
    /// What 支返非 2／Pissed 支返非 {−1,2,3} 时调用（R415 ⑤c 调用方语义对合）。
    pub fn rotate(&mut self) {
        self.pissed_counter = self.pissed_counter.wrapping_add(1);
    }
}

impl Default for ClickSession {
    fn default() -> Self {
        Self::reset_state()
    }
}

/// ack 族音组组合件 FUN_6f33bcb0 调用形（显式携带后缀与栈实参）：
/// `FUN_6f33bcb0(unit, suffix, &pt, arg_a, arg_b, arg_c, unit)`。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AckCall {
    /// ack 后缀（edx：0=What/1=Pissed/2=Yes/3=YesAttack/4=Ready/5=Warcry）。
    pub suffix: u32,
    /// 目标点缓存三元组（FUN_6f666d50 out 12B）。
    pub point: [f32; 3],
    /// 栈参一（Warcry 路径 0）。
    pub arg_a: u32,
    /// 栈参二（Warcry 路径 0x10；通用路径 0）。
    pub arg_b: u32,
    /// 栈参三（Warcry 路径 0；通用路径 0）。
    pub arg_c: u32,
}

/// 战吼确认体 FUN_6f6737c0（156B·thiscall=单位）：
///
/// 1. `session.reset()`（FUN_6f677e90 四写站）；
/// 2. 门 `gate_nonzero`＝FUN_6f33d980(unit) 返回非零（零→返 1 早退）；
/// 3. `dec [0x6fb6a018]`：结果非负→返 0；
/// 4. 负→`prng()`（FUN_6f199400(0x6fbe610c)）重填
///    `high32(5*p)+4`（`shld/shl ×4` ＋原值＋4）；
/// 5. 目标点缓存 `sample_point()`→`ack(AckCall{suffix:5, point, 0, 0x10, 0})`；
/// 6. 返值==2 清计数、==1 返 0、否则返 1（`setne`）。
pub fn warcry_confirm<P, S, A>(
    session: &mut ClickSession,
    gate_nonzero: bool,
    throttle: &mut i32,
    mut prng: P,
    mut sample_point: S,
    mut ack: A,
) -> i32
where
    P: FnMut() -> u32,
    S: FnMut() -> [f32; 3],
    A: FnMut(AckCall) -> i32,
{
    session.reset();
    if !gate_nonzero {
        return 1;
    }
    *throttle = throttle.wrapping_sub(1);
    if *throttle >= 0 {
        return 0;
    }
    let p = prng() as u64;
    *throttle = (((5u64 * p) >> 32) as i32) + 4;
    let point = sample_point();
    let r = ack(AckCall {
        suffix: ack_suffix::WARCRY,
        point,
        arg_a: 0,
        arg_b: 0x10,
        arg_c: 0,
    });
    if r == 2 {
        *throttle = 0;
    }
    if r == 1 {
        0
    } else {
        1
    }
}

/// 通用订单确认体 FUN_6f673640（83B·thiscall=单位）：
///
/// 1. `session.reset()`；2. 门 `gate_nonzero`（零→返 1）；3. `sample_point()`
/// →`ack(AckCall{suffix:2, point, 0, 0, 0})`；4. 布尔化 `dec/neg/sbb/neg`
/// **＝`(r != 1)`**（字节实证；见模块头勘误候选注记）。
pub fn common_confirm<S, A>(
    session: &mut ClickSession,
    gate_nonzero: bool,
    mut sample_point: S,
    mut ack: A,
) -> i32
where
    S: FnMut() -> [f32; 3],
    A: FnMut(AckCall) -> i32,
{
    session.reset();
    if !gate_nonzero {
        return 1;
    }
    let point = sample_point();
    let r = ack(AckCall {
        suffix: ack_suffix::YES,
        point,
        arg_a: 0,
        arg_b: 0,
        arg_c: 0,
    });
    if r != 1 {
        1
    } else {
        0
    }
}

// ─────────────────────────
// [CUnit+0x5c] 位基门与位谓词（FUN_6f66ea60／6f66e310／6f66ecd0）
// ─────────────────────────

/// FUN_6f66ea60 位基门（ret 4）：`[ecx+0x5c]` bit16 基旗→arg≠0 时 byte0
/// bit7(0x80) 判→bit27(0x8000000) 第三级精化。
pub fn flags5c_gate(flags_5c: u32, arg: u32) -> bool {
    if flags_5c & CUNIT_FLAGS_BIT16 == 0 {
        return false;
    }
    if arg == 0 {
        return true;
    }
    if flags_5c & CUNIT_FLAGS_BIT7 == 0 {
        return true;
    }
    flags_5c & CUNIT_FLAGS_BIT27 != 0
}

/// FUN_6f66e310：[CUnit+0x5c] bit25 谓词（前门 FUN_6f66ea60(unit,1)）。
pub fn bit25_predicate(flags_5c: u32) -> bool {
    flags5c_gate(flags_5c, 1) && (flags_5c & CUNIT_FLAGS_BIT25) != 0
}

/// FUN_6f66ecd0：[CUnit+0x5c] bit26 谓词（同构仅位异）。
pub fn bit26_predicate(flags_5c: u32) -> bool {
    flags5c_gate(flags_5c, 1) && (flags_5c & CUNIT_FLAGS_BIT26) != 0
}

// ─────────────────────────
// C4：点击确认尾段（FUN_6f67a2e0 尾段三支）
// ─────────────────────────

/// 点击确认尾段入口输入（未建模链/谓词的显式承载）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ClickTailInput {
    /// [CUnit+0x5c] 位域（bit16 基旗／bit19 连击门／bit25/26 建造反馈）。
    pub flags_5c: u32,
    /// [CUnit+0x0c] 句柄对 A。
    pub handle_a: u32,
    /// [CUnit+0x10] 句柄对 B。
    pub handle_b: u32,
    /// [ebp-0x14]≠0（同单位门旗）。
    pub same_object_gate: bool,
    /// esi≠0（FUN_6f1ccf30 谓词结果·进主支）。
    pub predicate_esi: bool,
    /// FUN_6f46f440 末门链结果≠0（FUN_6f3dce30／6f46f440 链显式输入）。
    pub chain_nonzero: bool,
}

/// 点击确认尾段命中支。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ClickTailBranch {
    #[default]
    Main,
    Secondary,
}

/// 点击确认尾段结果（各外部调用的命中旗标＋彩蛋记录）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ClickTailOutcome {
    pub branch: ClickTailBranch,
    /// FUN_6f677e90 复位是否调用。
    pub reset_called: bool,
    /// 复位后两句柄哨兵是否写入。
    pub sentinel_written: bool,
    /// FUN_6f359940(ecx=0) 空借出臂是否调用。
    pub borrow_arm_called: bool,
    /// bit25∨bit26→FUN_6f33b330 ConstructingBuilding 反馈。
    pub constructing_building: bool,
    /// 42 连击→FUN_6f35df10 彩蛋发送体是否调用。
    pub cheat_critter: bool,
    /// 彩蛋记录（调用时按彩蛋发送体布局生成）。
    pub cheat_record: Option<CheatCritterRecord>,
    /// FUN_6f6736a0 Pissed 支是否调用。
    pub pissed_called: bool,
    /// 副支 FUN_6f33b410 列点击音是否调用。
    pub column_click: bool,
    /// 尾调 vt+0x19c（slot103）是否调用。
    pub slot103_called: bool,
}

/// 点击确认尾段（FUN_6f67a2e0 尾段 0x6f67a640..0x6f67a71f 三支）：
///
/// 入口主／副支：`predicate_esi || bit19 || (flags5c_gate(flags,1) &&
/// chain_nonzero)` → 主支（0x6f67a64d）；否则副支（0x6f67a6fc：复位＋
/// FUN_6f33b410 点击音）。
///
/// 主支：同对象∧哨兵命中→跳过复位；否则 `session.reset()`＋写哨兵；
/// FUN_6f359940(0)；bit25∨bit26→ConstructingBuilding→return；否则 bit19 时
/// `click_counter += 1`，≥42→彩蛋记录；`pissed_counter ≥ 3`（无符号）→
/// `pissed(session)`，其后仍 ≥3→return（跳 slot103）；否则 slot103=true。
pub fn click_confirm_tail<P>(
    input: ClickTailInput,
    session: &mut ClickSession,
    mut pissed: P,
) -> ClickTailOutcome
where
    P: FnMut(&mut ClickSession),
{
    let gate_nonzero = flags5c_gate(input.flags_5c, 1);
    let bit19 = (input.flags_5c & CUNIT_FLAGS_BIT19) != 0;
    let enter_main = input.predicate_esi || bit19 || (gate_nonzero && input.chain_nonzero);
    let mut outcome = ClickTailOutcome::default();
    if !enter_main {
        // 副支 0x6f67a6fc：FUN_6f677e90 复位→FUN_6f33b410→ret 0x14
        session.reset();
        outcome.branch = ClickTailBranch::Secondary;
        outcome.reset_called = true;
        outcome.column_click = true;
        return outcome;
    }
    outcome.branch = ClickTailBranch::Main;
    // 0x6f67a64d：句柄对哨兵缓存
    let same_sentinel = input.same_object_gate
        && session.sentinel_a == input.handle_a
        && session.sentinel_b == input.handle_b;
    if !same_sentinel {
        session.reset();
        outcome.reset_called = true;
        session.sentinel_a = input.handle_a;
        session.sentinel_b = input.handle_b;
        outcome.sentinel_written = true;
    }
    // 0x6f67a67e：FUN_6f359940(ecx=0) 空借出臂
    outcome.borrow_arm_called = true;
    // 0x6f67a687/692：FUN_6f66e310 bit25 ∨ FUN_6f66ecd0 bit26
    if bit25_predicate(input.flags_5c) || bit26_predicate(input.flags_5c) {
        outcome.constructing_building = true;
        return outcome;
    }
    // 0x6f67a69b：bit19 连击计数门
    if bit19 {
        session.click_counter = session.click_counter.wrapping_add(1);
        if session.click_counter >= CLICK_COMBO_THRESHOLD {
            outcome.cheat_critter = true;
            outcome.cheat_record =
                Some(CheatCritterRecord::for_unit(input.handle_a, input.handle_b));
        }
    }
    // 0x6f67a6bb：Pissed 门（无符号 ≥3）
    if session.pissed_counter >= PISSED_THRESHOLD {
        outcome.pissed_called = true;
        pissed(session);
        if session.pissed_counter >= PISSED_THRESHOLD {
            return outcome;
        }
    }
    // 0x6f67a6d8：vt+0x19c（slot103）
    outcome.slot103_called = true;
    outcome
}

// ─────────────────────────
// C5：彩蛋记录布局（FUN_6f35df10）
// ─────────────────────────

/// CNetCommandCheatCritter（0xa0021）栈记录布局（FUN_6f35df10 字节站
/// 0x6f35df39..0x6f35df75）：+0x00 vt=0x6f986ecc／+0x04=0／+0x08=0xa0021／
/// +0x0c=0／+0x10=2／word+0x14=0x21／+0x18=[unit+0xc]／+0x1c=[unit+0x10]。
/// `#[repr(C)]` 字段偏移与引擎栈记录一致（+0x16/+0x17 为对齐填充）。
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheatCritterRecord {
    /// +0x00 vt（0x6f986ecc）。
    pub vt: u32,
    /// +0x04 = 0。
    pub zero_04: u32,
    /// +0x08 命令码 0xa0021。
    pub command_code: u32,
    /// +0x0c = 0。
    pub zero_0c: u32,
    /// +0x10 载荷类型字段 = 2。
    pub payload_kind: u32,
    /// +0x14 word 子码 0x21。
    pub subcode: u16,
    /// +0x18 句柄对 A（[unit+0xc]）。
    pub handle_a: u32,
    /// +0x1c 句柄对 B（[unit+0x10]）。
    pub handle_b: u32,
}

impl CheatCritterRecord {
    /// 按 FUN_6f35df10 布局构造记录（载荷来自句柄对）。
    pub const fn for_unit(handle_a: u32, handle_b: u32) -> Self {
        Self {
            vt: CHEAT_CRITTER_VT,
            zero_04: 0,
            command_code: CHEAT_CRITTER_COMMAND_CODE,
            zero_0c: 0,
            payload_kind: CHEAT_CRITTER_PAYLOAD_KIND,
            subcode: CHEAT_CRITTER_SUBCODE,
            handle_a,
            handle_b,
        }
    }
}

/// 彩蛋发送体 FUN_6f35df10 记录门：ecx≠0 才建记录并交提交臂
/// FUN_6f35a390（闭包显式输入）；ecx==0 跳过（零记录零提交）。
pub fn cheat_critter_send<C>(
    unit_present: bool,
    handle_a: u32,
    handle_b: u32,
    mut commit_arm: C,
) -> Option<CheatCritterRecord>
where
    C: FnMut(&CheatCritterRecord),
{
    if !unit_present {
        return None;
    }
    let rec = CheatCritterRecord::for_unit(handle_a, handle_b);
    commit_arm(&rec);
    Some(rec)
}

// ─────────────────────────
// C6：ack 返值域终表与折叠器（R415 ⑤c）
// ─────────────────────────

/// FUN_6f33bcb0 返值域业务语义终表（R415 定谳⑤c·返值域 {0,1,2,3,4}）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AckOutcome {
    /// 0＝门拒／装载失败（负缓存已插）。
    GateRefused,
    /// 1＝负缓存静默。
    NegativeCached,
    /// 2＝播放成功（FUN_6f144e30 提交返 3→折叠 2）。
    Played,
    /// 3＝音组模板缺此类型音（FUN_6f3262e0 标签查找失败·"can't locate
    /// sound label"）。
    LabelMissing,
    /// 4＝距离裁剪/ZOOMEDINONLY/文件名/master/折叠器其他码（环境面拒）。
    EnvRejected,
}

impl AckOutcome {
    /// 返码→语义（域 {0,1,2,3,4}；域外码返 None——Pissed 支 −1＝返值域外
    /// 防御死值，域无 −1·保守判断〔R415 ⑤c〕）。
    pub fn from_code(code: i32) -> Option<Self> {
        match code {
            0 => Some(Self::GateRefused),
            1 => Some(Self::NegativeCached),
            2 => Some(Self::Played),
            3 => Some(Self::LabelMissing),
            4 => Some(Self::EnvRejected),
            _ => None,
        }
    }
}

/// 返码折叠器 FUN_6f33dea0（34B 全形字节钉·R415 定谳⑤c）：
/// `sub ecx,0/dec/sub 2` 四站＝**{0→0, 1→1, 3→2, 其他→4}**。
pub fn ack_fold(r: i32) -> i32 {
    match r {
        0 => 0,
        1 => 1,
        3 => 2,
        _ => 4,
    }
}

// ─────────────────────────
// C7：ack 节流窗表（FUN_6f33d980 门内表·R415 定谳⑤d）
// ─────────────────────────

/// 单位 ack 音 250ms 节流窗表（FUN_6f33d980 门内表产品面·R415 定谳⑤d）：
/// 桶基 [0x6fbe5ef4]＋掩码 [0x6fbe5efc]（BSS 裸槽·运行期初始化链未定位＝
/// 他机件，键空间按不透明 u32 承载）；登记体 0x6f335ae0＝GetOrAdd 节点＋
/// GetTickCount+0xfa→节点+0x18 截止；撤销体 FUN_6f33c290＝单位清理链
/// FUN_6f65c480（bit16 门）尾段摘除。
///
/// 门语义＝门开（引擎返 0）→播→播后登记 250ms 截止→窗内再点门关（返 1）
/// →单位清理撤节点。产品面只承载窗判定，桶/掩码布局不建模（BSS 布局
/// 运行期件）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AckThrottleTable {
    deadlines: std::collections::BTreeMap<u32, u32>,
}

impl AckThrottleTable {
    pub fn new() -> Self {
        Self::default()
    }

    /// 门判定（FUN_6f33d980 产品面）：键未命中→门开（引擎返 0）；
    /// `tick <= [节点+0x18]`→门关（返 1）；`tick > 截止`→门开（返 0）。
    /// 返 true＝门开可播。
    pub fn gate_open(&self, unit_key: u32, now: u32) -> bool {
        match self.deadlines.get(&unit_key) {
            None => true,
            Some(&deadline) => now > deadline,
        }
    }

    /// 节点截止读数（未命中 None）。
    pub fn deadline(&self, unit_key: u32) -> Option<u32> {
        self.deadlines.get(&unit_key).copied()
    }

    /// 登记体（0x6f335ae0 产品面）：GetOrAdd 节点＋`now+0xfa` 截止
    /// （GetTickCount 经 FUN_6f154d30 thunk；环绕加法）。
    pub fn register(&mut self, unit_key: u32, now: u32) {
        let deadline = now.wrapping_add(THROTTLE_WINDOW_TICKS);
        self.deadlines.insert(unit_key, deadline);
    }

    /// 撤销体（FUN_6f33c290 产品面）：命中摘除返 true；未命中返 false。
    pub fn remove(&mut self, unit_key: u32) -> bool {
        self.deadlines.remove(&unit_key).is_some()
    }
}
