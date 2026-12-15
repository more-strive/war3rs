//! 屏 21 槽3 转发体＋TeamSetup/PlayerSlot 槽3 跳表锚表（E-0273 增补
//! 「MENU-EV3：未决③（＝E-0287 未决①）闭＋④余量＋②⑤通道」；2026-12-06
//! M-MISC-W2 消费窗落码——全静态字节钉级，probe_e0273b_menu_ev3_teamsetup.py
//! 39/39 双跑同哈希）。
//!
//! 三体（字节钉 len/sha 见摘要 §T1/T2/T3）：
//! - 屏 21 槽3 转发体 `FUN_6f296640`（len 0x70）：可见门 `FUN_6f0be360(this,1)`
//!   ==0→返 1 吞；跳表 `0x6f2966b0` 六项 case0→`[vt+0x110]`（无栈参）、case1→
//!   返 1、case2→返 0、case3→`[vt+0x114]`、case4→`[vt+0x118]`、case5→`[vt+0x4c]`
//!   ——case3/4/5 臂 `push ecx`＝门调用后未变的 **this**（被调方 (ecx=this,
//!   栈参=this) 双传形）；>5→返 0。次表四槽值（屏 21 vtable `0x6f97989c`）在
//!   [`SCREEN21_VT_SECONDARY_SLOTS`]。
//! - TeamSetup 槽3 `FUN_6f296bb0`（len 0xbe）：跳表 `0x6f296c70` 十二项——
//!   case0..9/0xb 十一臂＝`push eax(event)→call handler→mov eax,1`（表序与
//!   E-0273 事实⑥ 全同）；**case0xa 与越界同落出口 `0x6f296c65`（非臂）**。
//!   handler 表＝[`TEAMSETUP_SLOT3_HANDLERS`]。case3/case4 的体语义勘误采纳：
//!   `FUN_6f298820`（case3）＝同构行操作(+0x10)、`FUN_6f298840`（case4）＝
//!   `FUN_6f29d1c0(+0x14)`＋行操作(+0x10)（raw e277a 伪码逐句＋跳表字节钉——
//!   E-0277 事实② 的 case3/case4 归属互换＝勘误候选，见 e0273.md 消费注记二）。
//! - PlayerSlot 槽3 `FUN_6f296ae0`（len 0x52）：跳表 `0x6f296b34` 六项（
//!   [`PLAYERSLOT_SLOT3_HANDLERS`]），臂尾 `ret 4` 透传 handler 返回值；
//!   default＝`mov [ebp+8],edx;pop ebp;jmp 0x6f09b470`（基座尾跳，事件原位）。
//!   内层映射：race 选项→位码 `{1,2,8,4}`（idx1..4；idx0→出口）、tier 选项→
//!   `{0x5a,0x50,0x46,0x3c}`（90/80/70/60）、case4/5＝`[this+0x1c4]==0` 门→
//!   `FUN_6f0909c0` 工厂（ecx=`0x6f979d28`、事件 `0x2422`、0、`[this+0x1c8]`）。

// ─────────────────────────
// 屏 21 槽3 转发体（§T1）
// ─────────────────────────

/// 屏 21 槽3 转发体（FUN_6f296640，len 0x70）。
pub const FN_SCREEN21_SLOT3_FORWARD: u32 = 0x6f29_6640;
/// 转发体跳表 VA（六项，§T1.jt）。
pub const SCREEN21_SLOT3_JT: u32 = 0x6f29_66b0;
/// 可见门体（FUN_6f0be360(this,1)；==0→返 1 吞）。
pub const FN_VISIBILITY_GATE: u32 = 0x6f0b_e360;
/// 屏 21 vtable（§T4 次表宿主）。
pub const SCREEN21_VT: u32 = 0x6f97_989c;
/// 屏 21 vtable 次表四槽（§T4：{+0x4c,+0x110,+0x114,+0x118}→体 VA）。
pub const SCREEN21_VT_SECONDARY_SLOTS: [(u32, u32); 4] = [
    (0x4c, 0x6f29_7b00),  // [this+0x238] 主对象域
    (0x110, 0x6f29_8740), // [this+0x210]=1;mov eax,1;ret（len 0x10）
    (0x114, 0x6f29_6eb0), // 读 [this+0x224] 门＋[arg+0xc]
    (0x118, 0x6f29_6f30), // 同上族
];
/// 次表 slot68 体（FUN_6f298740，len 0x10＝`[ecx+0x210]=1;mov eax,1;ret`）。
pub const FN_SCREEN21_SLOT68_BODY: u32 = 0x6f29_8740;

/// 屏 21 槽3 转发体分派结果（§T1 逐臂；静态钉级）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen21Slot3Outcome {
    /// 可见门 `FUN_6f0be360(this,1)==0`→返 1 吞。
    SwallowedByGate,
    /// case0→`[vt+0x110]`（无栈参；slot68 `ret 0` 配平）。
    CallSlot68,
    /// case1→返 1。
    Return1,
    /// case2→返 0。
    Return0,
    /// case3/4/5→`[vt+槽]`，`push ecx`＝this——(ecx=this, 栈参=this) 双传形。
    CallSlotWithThis { slot: u32 },
    /// >5→返 0。
    DefaultReturn0,
}

/// 屏 21 槽3 转发体纯核（FUN_6f296640；`visible`＝可见门 `FUN_6f0be360(this,1)`
/// 读数——门调用后 this 未变，`push ecx`＝this）。
pub fn screen21_slot3_forward(visible: bool, case: u32) -> Screen21Slot3Outcome {
    if !visible {
        return Screen21Slot3Outcome::SwallowedByGate;
    }
    match case {
        0 => Screen21Slot3Outcome::CallSlot68,
        1 => Screen21Slot3Outcome::Return1,
        2 => Screen21Slot3Outcome::Return0,
        3 => Screen21Slot3Outcome::CallSlotWithThis { slot: 0x114 },
        4 => Screen21Slot3Outcome::CallSlotWithThis { slot: 0x118 },
        5 => Screen21Slot3Outcome::CallSlotWithThis { slot: 0x4c },
        _ => Screen21Slot3Outcome::DefaultReturn0,
    }
}

// ─────────────────────────
// TeamSetup 槽3（§T2）
// ─────────────────────────

/// TeamSetup 槽3 分发体（FUN_6f296bb0，len 0xbe）。
pub const FN_TEAMSETUP_SLOT3_DISPATCH: u32 = 0x6f29_6bb0;
/// TeamSetup 槽3 跳表 VA（十二项，§T2.jt）。
pub const TEAMSETUP_SLOT3_JT: u32 = 0x6f29_6c70;
/// TeamSetup 槽3 跳表臂（十二项；case0xa 与越界同落出口 `0x6f296c65`——非臂；
/// case0xb 臂 `0x6f296c5f`。探针 §T2 want_jt 逐项）。
pub const TEAMSETUP_SLOT3_JT_ARMS: [u32; 12] = [
    0x6f29_6bc9,
    0x6f29_6bd8,
    0x6f29_6be7,
    0x6f29_6bf6,
    0x6f29_6c05,
    0x6f29_6c14,
    0x6f29_6c23,
    0x6f29_6c32,
    0x6f29_6c41,
    0x6f29_6c50,
    0x6f29_6c65,
    0x6f29_6c5f,
];
/// TeamSetup 槽3 handler 表（十一臂；表序＝E-0273 事实⑥/MENU-EV3 §T2.arms）。
pub const TEAMSETUP_SLOT3_HANDLERS: [u32; 11] = [
    0x6f29_6ce0, // case0 thin→FUN_6f29a520（行重建）
    0x6f29_5bd0, // case1 同构行操作(+0x10)
    0x6f29_8610, // case2 同构行操作(+0x10)
    0x6f29_8820, // case3 同构行操作(+0x10)（raw e277a 伪码＝纯 FUN_6f29a640）
    0x6f29_8840, // case4 FUN_6f29d1c0(+0x14)＋行操作(+0x10)（raw e277a 伪码）
    0x6f29_8210, // case5 行操作(+0x10)＋行操作(+0x14)
    0x6f29_87c0, // case6→FUN_6f29c260(+0x14)
    0x6f29_8800, // case7→FUN_6f29cd20(+0x14)
    0x6f29_87e0, // case8→FUN_6f29c670(+0x14)
    0x6f29_6170, // case9→FUN_6f29c5d0(+0x14)
    0x6f29_6df0, // case0xb 线性查行环
];
/// case0xb 线性查行体（FUN_6f296df0，len 0x44）。
pub const FN_LINEAR_FIND_SELECT: u32 = 0x6f29_6df0;
/// case0xa/越界共用出口（0x6f296c65——case0xa 无独立臂）。
pub const TEAMSETUP_SLOT3_FALLBACK_EXIT: u32 = 0x6f29_6c65;

/// case0xb 线性查行环纯核（FUN_6f296df0 形；§T6 末条）：`[this+0x17c]` 计数、
/// `[this+0x180]+4` 起 **8 字节步长**扫 `[entry]==key`——命中→FUN_6f2917f0 站
/// ＋FUN_6f28ccb0(值,序号)；miss 纯返。键数组为显式输入（运行期装载域）。
/// 返回命中序号。
pub fn linear_find_row_8b(keys: &[u32], key: u32) -> Option<usize> {
    // FUN_6f2917f0()＋FUN_6f28ccb0(值,序号) 站记录（产品域=选中动作承载；
    // miss→无记录）。返回序号即 FUN_6f28ccb0 的第二参。
    keys.iter().position(|&k| k == key)
}

/// 线性查行命中后的两站记录（FUN_6f2917f0 站 VA＋FUN_6f28ccb0(值,序号) 调形；
/// §T6 末条字节钉）。
pub const LINEAR_FIND_HIT_STATIONS: (u32, u32) = (0x6f29_17f0, 0x6f28_ccb0);

// ─────────────────────────
// PlayerSlot 槽3（§T3/§T5）
// ─────────────────────────

/// PlayerSlot 槽3 分发体（FUN_6f296ae0，len 0x52）。
pub const FN_PLAYERSLOT_SLOT3_DISPATCH: u32 = 0x6f29_6ae0;
/// PlayerSlot 槽3 跳表 VA（六项，§T3.jt）。
pub const PLAYERSLOT_SLOT3_JT: u32 = 0x6f29_6b34;
/// PlayerSlot 槽3 handler 表（§T3.jt：{c0,c1,c2,c3,c4,c5}）。
pub const PLAYERSLOT_SLOT3_HANDLERS: [u32; 6] = [
    0x6f29_8e30, // case0 矩形域
    0x6f29_8560, // case1 种族选择
    0x6f29_8f50, // case2 队伍/色选择
    0x6f29_6d40, // case3 残障选择
    0x6f29_8ec0, // case4 懒建对话框
    0x6f29_6060, // case5 同头逐字
];
/// PlayerSlot 槽3 default 基座尾跳站（`mov [ebp+8],edx;pop ebp;jmp` 此）。
pub const PLAYERSLOT_SLOT3_DEFAULT_TAIL: u32 = 0x6f09_b470;

/// PlayerSlot case1 种族码臂（§T5.race_vals：idx1..4→{1,2,8,4}；idx0→出口）。
pub const PS_RACE_CODES: [u32; 4] = [1, 2, 8, 4];
/// race 跳表 VA（0x6f2985f0；idx0→0x6f298598 出口）。
pub const PS_RACE_JT: u32 = 0x6f29_85f0;
/// PlayerSlot case3 档位臂（§T5.tier_vals：idx1..4→{0x5a,0x50,0x46,0x3c}＝
/// 90/80/70/60；idx0→出口）。
pub const PS_TIER_VALUES: [u32; 4] = [0x5a, 0x50, 0x46, 0x3c];
/// tier 跳表 VA（0x6f296dd8；idx0→0x6f296d7f 出口）。
pub const PS_TIER_JT: u32 = 0x6f29_6dd8;
/// case4/5 懒建对话框工厂的对话框类 ecx（§T5.factory：`mov ecx,0x6f979d28`）。
pub const PS_DIALOG_FACTORY_ECX: u32 = 0x6f97_9d28;
/// case4/5 工厂事件号（`push 0x2422`；§T5.factory 字节钉）。
pub const PS_DIALOG_FACTORY_EVENT: u32 = 0x2422;
/// case4/5 共同门字段（`[this+0x1c4]==0` 门→工厂）。
pub const PS_DIALOG_GATE_OFF: u32 = 0x1c4;

// ─────────────────────────
// 行域子原语写站（§T6）＋0xff 特值取串键
// ─────────────────────────

/// 0xff 特值取串键（FUN_6f29c5d0〔下载进度 setter·M6 正名〕的 `==0xff` 特值支
/// `FUN_6f0909c0(ecx=0x6f979cfc,…,push 4,…)`；旧名 COLOR_DIALOG_FACTORY_ECX
/// ＝「对话框工厂」读法被 M6 正名取串键消费改）。
pub const PROGRESS_FF_GETSTR_KEY: u32 = 0x6f97_9cfc;
/// 残障 setter `==0x64`（100）尾跳刷新站（FUN_6f0b41a0([row+0x1c0])）。
pub const FN_REFRESH_TAIL: u32 = 0x6f0b_41a0;
