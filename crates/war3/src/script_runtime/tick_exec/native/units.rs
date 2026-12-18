//! 单位创建、状态和订单 native。

use crate::jass::slot_kind;
use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};

use super::super::PLAYER_HANDLE_BASE;
use super::{
    handle_arg, handle_slot, null_slot, player_slot_of, real_arg, unsupported, TickExecCore,
};

/// `[unit+0x64]` Q4 位门（jgap-ev-static §Q4 0x6f67b66b..0x6f67b778 直录；
/// 与 E-0318 `unit_field_bits::FLAGS_64_FOOD_*`（0x200/0x300）同域并存）。
mod flags64 {
    /// bit8→FUN_6f23e630(基型,0)@旧主（else-if 对首选）。
    pub const TECH_RELEASE_STRUCTURES: u32 = 0x8;
    /// bit0x10→FUN_6f249350(基型)@旧主（bit8 未置时 else-if 次选）。
    pub const TECH_RELEASE_ALT: u32 = 0x10;
    /// bit1→FUN_6f24d520(基型,0)@新主（else-if 对首选）。
    pub const TECH_GRANT_STRUCTURES: u32 = 0x1;
    /// bit2→FUN_6f23ddd0(基型)@新主（bit1 未置时 else-if 次选）。
    pub const TECH_GRANT_ALT: u32 = 0x2;
    /// bit0x800→⑥ 旧主 +0x80 掩码格减（FUN_6f662900 面）。
    pub const FOOD_MADE_OLD: u32 = 0x800;
    /// bit0x200→⑦ 旧主人口退（FUN_6f662960→neg→FUN_6f23dac0 面）。
    pub const FOOD_USED_OLD: u32 = 0x200;
    /// bit0x100→⑦ 新主人口计（同原语对；emu E6b 旧 −3/新 +3 位级）。
    pub const FOOD_USED_NEW: u32 = 0x100;
    /// bit0x400→⑧ 新主 +0x80 掩码格加（同⑥形）。
    pub const FOOD_MADE_NEW: u32 = 0x400;
}

/// AI guard 域位站（e0278 增补（JGAP-EV）§Q6 直录＋JGAP-Q5-W 消费窗补录）。
pub mod guard_bits {
    /// `[unit+0x5c]` bit0x100＝死亡/移除族位（FUN_6f88e130 门②）。
    pub const FLAGS_5C_DEAD_REMOVED: u32 = 0x100;
    /// `[unit+0x5c]` bit4＝回收标记位（FUN_6f88e130 `or 4` 写站 0x6f88e1da）。
    pub const FLAGS_5C_RECYCLE_MARK: u32 = 0x4;
    /// `[unit+0x248]` bit4＝SUMMONED（e0327 D4 位域互证；置位→招募门不过）。
    pub const CLASS_248_SUMMONED: u32 = 0x4;
    /// `[订单记录+0x20]` bit1（FUN_6f6608c0 走查写站 @0x6f6608ee·E-0278 R529
    /// 定谳①＝订单记录＝CAbility 族实例域·bit1 语义名沿留未定名，非单位
    /// 可选旗域）；emu E8 置旗支写后=2。
    pub const ABILITY_FLAG20_SELECT: u32 = 0x2;
    /// 中立玩家槽 0xc（FUN_6f88e130 owner 门 `cmp eax,0xc`）。
    pub const NEUTRAL_SLOT: i32 = 0xc;
    /// 掩码对全 1＝空链（`[x]&[x+4]==0xffffffff`——§Q6 双掩码对 {+0,+4} 门）。
    pub const MASK_PAIR_EMPTY: u32 = 0xffff_ffff;
    /// FUN_6f88e130 eb 支广播循环槽界（`cmp edi,0xc; jl`）。
    pub const PLAYER_SLOT_LOOP_END: i32 = 0xc;
}

/// 深尾段 0xd01a2 所有权变更事件记录结构（Q4 摘要 0x6f67ba40..ba6d 六字段
/// 直录：{tag 0x6fa4bb2c, 0, key 0xd01a2, unit, 旧槽, 新槽}）。`unit vt+0x10`
/// post 派发深体=依赖接口沿留——本结构只承载不点火。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnerChangeEvent {
    /// `[ebp-0x48]` tag 0x6fa4bb2c。
    pub tag: u32,
    /// `[ebp-0x44]` 恒 0（asm 原样直写）。
    pub zero: u32,
    /// `[ebp-0x40]` 事件键 0xd01a2。
    pub key: u32,
    /// `[ebp-0x3c]` 单位句柄。
    pub unit: i32,
    /// `[ebp-0x38]` 旧主槽。
    pub old_slot: i32,
    /// `[ebp-0x34]` 新主槽。
    pub new_slot: i32,
}

/// SetUnitOwner 所有权转移站登记面（FUN_6f67b5b0 体级消费——e0269 增补
/// （JGAP-EV）Q4；每次跨主转移恰一条，①同主快路零副作用零登记）。callee
/// 深体一律依赖接口沿留：本记录只登记门命中面＋算子 delta＋终写事实。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnerTransferRecord {
    pub unit: i32,
    /// `[unit+0x58]` 旧值（终写前）。
    pub old_slot: i32,
    /// `[unit+0x58]` 终写值（0x6f67b842）。
    pub new_slot: i32,
    /// native 包装实参形（补记九）：JASS bool 第三参。
    pub flag: i32,
    /// 包装常数第三实参（0x6f1f7870 尾 push 1→栈参 [ebp+0x10]）。
    pub flag3: i32,
    /// ③ `[新玩家+0x268]==0`（USER 控制器）门命中（FUN_6f03f7a0+vt+0x98 臂沿留）。
    pub attach_user_branch: bool,
    /// ④ 选区支：true=FUN_6f673200(0xd0004)→FUN_6f662bf0 重建支；
    /// false=FUN_6f656750 支（两臂深体沿留）。
    pub selection_reissue_branch: bool,
    /// ⑤ 科技树对偶四支（[unit+0x64] 位门两 else-if 对；基型 [unit+0x30]；
    /// 四 callee 深体沿留）。
    pub tech_release_bit8: bool,
    pub tech_release_bit10: bool,
    pub tech_grant_bit1: bool,
    pub tech_grant_bit2: bool,
    /// ⑤′ 型别顶替生效值（None=基型 [unit+0x30]；仅 ⑥⑦⑧ 消费）。
    pub type_override: Option<i32>,
    /// ⑥ 旧主 `[+0x80]` 掩码格 delta（bit0x800 门；FUN_6f662900 面，可 0）。
    pub food_made_old_delta: Option<i32>,
    /// ⑧ 新主 `[+0x80]` 掩码格 delta（bit0x400 门；两侧后随 `[+0x248]`
    /// 无符号 max 上限维护——格/上限产品面见 TickExecCore 字段）。
    pub food_made_new_delta: Option<i32>,
    /// ⑦ 旧主人口 delta（bit0x200；FUN_6f662960→neg→FUN_6f23dac0 面）。
    pub food_used_old_delta: Option<i32>,
    /// ⑦ 新主人口 delta（bit0x100；e0327 D4.2 同原语互证）。
    pub food_used_new_delta: Option<i32>,
    /// ⑨ 本机槽门 `[host+0x28]==旧槽` 命中（FUN_6f6ad4e0 臂沿留）。
    pub local_slot_gate_hit: bool,
    /// ⑨ `[unit+0x248]` bit0x10→FUN_6f67ff30(1) 臂（沿留）。
    pub local_arm_bit10: bool,
    /// ⑨ `[unit+0x248]` bit0x40→FUN_6f680380(1) 臂（沿留）。
    pub local_arm_bit40: bool,
    /// 深尾段 0xd01a2 事件记录结构（vt+0x10 post 派发沿留）。
    pub ownership_event: OwnerChangeEvent,
}

/// 玩家域 guard 链记录（e0278 增补（JGAP-EV）§Q6：`[玩家+0x2d4/0x2d8]` 双
/// 掩码对 {+0,+4}＋FUN_6f044150 容器首取实体——walker 序内部读数不可见＝
/// 显式供给（`FindAbilityEntry` 先例形）；写方=AI guard 域本体沿留）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GuardChainRecord {
    /// `[+0x2d4]`（`lo & hi == 0xffffffff`＝空链——emu E9a「对全 1」）。
    pub mask_lo: u32,
    /// `[+0x2d8]`。
    pub mask_hi: u32,
    /// FUN_6f044150（句柄活性取体，e0269 补记六）容器首取实体；None＝
    /// 迭代 miss（空链或无实体）。
    pub head: Option<i32>,
}

/// FUN_6f893810 guard 注册站登记面（FUN_6f89ea30/FUN_6f8aa520 深体＝依赖
/// 接口沿留——本记录只登记门命中面，不建模注册语义本体；emu E9a/E9b 对拍）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardRegistrationRecord {
    pub unit: i32,
    /// FUN_6f89ea30(guard,unit) 站实参（guard 实体；None＝掩码对空或
    /// FUN_6f6698f0 miss——emu E9a 零站面）。
    pub guard_head: Option<i32>,
    /// FUN_6f8aa520(第二实体,unit) 站实参（`[ebx+0x34]&[ebx+0x30]` 门＋
    /// FUN_6f044150 首取；None＝门未命中零站——emu E9b 后半命中面）。
    pub second_head: Option<i32>,
}

/// FUN_6f6608c0 能力订单记录旗走查站登记面（E-0278 R529 定谳①域勘正＝
/// 订单记录＝CAbility 族实例域；vt+0xc4/0xc8 通知槽深体＝沿留）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardFlagsWalkRecord {
    pub unit: i32,
    /// true＝flag≠0 支（`or [订单记录+0x20],2` @0x6f6608ee＋vt+0xc8；emu E8
    /// 写后旗=2）；false＝flag=0 支（`and ~2` @0x6f660936＋vt+0xc4——
    /// JGAP-Q5-W 补录）。
    pub set: bool,
    /// 走查成员序（产品＝abilities 键序；引擎链序未证＝逐成员独立写站
    /// 集合语义序无关）。`[订单记录+0x3c]` 门深体域沿留（缺省 0=全通过）。
    pub members: Vec<i32>,
}

/// FUN_6f88e130 guard 刷新/中立招募站登记面（FUN_6f88ca30/6f88cb10/
/// 6f898560/6f635580 深体＝依赖接口沿留——本记录只登记门序与站命中面）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardRefreshRecord {
    pub unit: i32,
    /// 三门早退面：None＝走到主线；Some(1)＝`[unit+0x5c]` bit0x100 门；
    /// Some(2)＝vt+0x114 返值 bit0x10 门（显式输入缺省 false）。
    pub early_exit: Option<u8>,
    /// FUN_6f88ca30(unit) 站（owner==0xc∧`[unit+0x248]` bit4==0 门命中）。
    pub neutral_recruit_call: bool,
    /// FUN_6f46f440(unit,键) 命中（键=FUN_6f5c6050(1,0,1,1)——体未逐＝
    /// e0253 未决②沿留，显式输入缺省 miss）。
    pub ability_hit: bool,
    /// FUN_6f88cb10(unit) 站（ebx≠0 门命中）。
    pub refresh_call: bool,
    /// FUN_6f898560(guard,unit) 站（主线 guard 链非空支）。
    pub guard_notify_call: bool,
    /// `or [unit+0x5c],4` 置位发生（bit4 未置∧主线 guard 链非空）。
    pub set_mark: bool,
    /// FUN_6f6608c0(unit,1) 置旗走查（置位后早出口路径）。
    pub set_flags_walk: bool,
    /// eb 支广播循环 FUN_6f635580(unit;guard,1) 站实参序（十二槽升序窗内
    /// guard 实体；本窗补录尾段——ebx≠0 门后 `cmp edi,0xc` 界）。
    pub broadcasts: Vec<i32>,
}

// ── 子模块注记：单位创建/状态/订单 native 的 impl 按族分文件承载（2026-12-11 第三轮拆分班）——
// call（`call_units` 巨型 native match 与标记站，整段随迁）、owner（ownership 写方转录）、
// guard（AI guard 域三原语）；记录类型与两个常量内联 mod 留根 ──
mod call;
mod guard;
mod owner;
