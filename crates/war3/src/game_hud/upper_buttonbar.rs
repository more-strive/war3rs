//! UpperButtonBar 构造带＋显帧原语＋按钮路由（E-0209 增补（HUD-PRESENT-EV，
//! 2026-12-14·对局台账 R337）面 C 消费；HUD-PRESENT-W 纯消费写码窗 R340；
//! 零 REA job、零 War3.exe 启动/attach、零运行期探针）。
//!
//! 证据锚（`docs/evidence/e0209.md`「增补（HUD-PRESENT-EV）」节；验收向量
//! ＝`evidence/summaries/e0333m-hud-present-ev.txt`；模型来源＝probe_e0333m
//! ＋REA ev59-c raw 伪码；路由定案＝E-0209 未决① 在档互证）：
//! - **主表 0x6f98ef64 33 dword**（[`MAIN_VT`]；次表 0x6f98efd4＝主表
//!   +0x70 处 [28..32] 五项**视图**＋扩展现 [`SUB_VT_EXT`]——E-0209 未决①
//!   「次表六槽」定案逐值相等字节级复验）。
//! - **ctor [`CTOR_VA`]（170B）**：E8 三站 {基构 [`BASE_CTOR_VA`]、模式基构
//!   [`MODE_BASE_VA`]、内嵌 CEventTimer [`EVENT_TIMER_VA"]}＋双 vt 写站＋
//!   `[+0x164]=1`（写站字节形 `C7 87 64 01 00 00 01 00 00 00`＝E-0209
//!   `in_ECX[0x59]` ÷4 同址）＋`[+0x13c]/[+0x140]/[+0x168]` 清零。
//! - **显帧原语 [`SHOW_FRAME_VA`]（298B/27 块）＝CGameUI 域帧槽显隐切换
//!   器**：`[this+0x1b4]` 当前帧槽；`[+0x3fc]+0x1dc` 守卫旗；四 SIMPLE
//!   BUTTON（Quests/Menu/Allies/Chat，事实⑤ FDF 锚）点击＝路由器 case0..3
//!   分别以 `CGameUI+0x228/0x238/0x240/0x23c` 四域帧槽调本原语。
//! - **路由器 [`ROUTER_VA`]（247B/15 块）**：`switch([evt+8])` case0..6
//!   全表（见 [`route_upper_button`]）。
//!
//! 转录口径：门序/互斥/尾写逐句；[`HIDE_HELPER_VA`]/[`LEAVE_PRIM_VA`]/
//! [`ENTER_A_VA`]/[`ENTER_B_VA`]/[`MUTEX_CLEAR_VA`]/[`POST_ENTER_VA`]/
//! [`TAIL_GUARD_VA`]/[`ROUTE_C45_VA`]/[`ROUTE_C6_VA`] 九 op 目标体＝沿留
//! op 记录（E-0209 增补未决④；零行为猜测）。验收＝
//! `tests/battle_hud_e0333m.rs`（双表钉＋切换器行为向量＋路由 case 表）。

// ─────────────────────────
// 锚与表（字节钉）
// ─────────────────────────

/// ctor 入口。
pub const CTOR_VA: u32 = 0x6f38_52f0;
/// ctor 体内 E8 三站目标。
pub const BASE_CTOR_VA: u32 = 0x6f0b_8c00;
pub const MODE_BASE_VA: u32 = 0x6f05_5c90;
pub const EVENT_TIMER_VA: u32 = 0x6f7c_0290;
/// 显帧原语／按钮路由器。
pub const SHOW_FRAME_VA: u32 = 0x6f35_6ac0;
pub const ROUTER_VA: u32 = 0x6f3a_0af0;
/// 路由器 case4/5／case6 体。
pub const ROUTE_C45_VA: u32 = 0x6f39_f030;
pub const ROUTE_C6_VA: u32 = 0x6f39_3530;
/// case0 附属调用（E-0209 路由定案在档）。
pub const CASE0_EXTRA_VA: u32 = 0x6f3b_0600;
/// 显帧原语 op 目标（七辅助，沿留）。
pub const HIDE_HELPER_VA: u32 = 0x6f39_2200;
pub const LEAVE_PRIM_VA: u32 = 0x6f34_cd50;
pub const ENTER_A_VA: u32 = 0x6f34_2ef0;
pub const ENTER_B_VA: u32 = 0x6f34_6a60;
pub const MUTEX_CLEAR_VA: u32 = 0x6f39_2060;
pub const POST_ENTER_VA: u32 = 0x6f39_1780;
pub const TAIL_GUARD_VA: u32 = 0x6f35_6e50;
/// CEventTimer 布防槽。
pub const TIMER_ARM_OFF: u32 = 0x164;
/// 当前显示帧槽／退场尺度槽／互斥双槽。
pub const CURRENT_SLOT_OFF: u32 = 0x1b4;
pub const SCALE_SLOT_OFF: u32 = 0x254;
pub const MUTEX_A_OFF: u32 = 0x230;
pub const MUTEX_B_OFF: u32 = 0x234;
/// 守卫子对象槽（`[+0x3fc]`）与其旗域（`+0x1dc`）。
pub const GUARD_OBJ_OFF: u32 = 0x3fc;
pub const GUARD_FLAG_OFF: u32 = 0x1dc;

/// 主表 0x6f98ef64 起 33 dword（REA ev59-c read_bytes 132B；[3]=槽3 共享
/// 体 0x6f0bd920 与 E-0209 互证；[2]=0x6f38b700 次表蹦床目标；[28..32]=
/// 次表视图五项）。
pub const MAIN_VT: [u32; 33] = [
    0x6f0b_99c0,
    0x6f0b_d240,
    0x6f38_b700,
    0x6f0b_d920,
    0x6f0b_ce10,
    0x6f0b_9fa0,
    0x6f0b_ce40,
    0x6f0b_cdf0,
    0x6f0b_9740,
    0x6f39_8340,
    0x6f0b_a1a0,
    0x6f0b_9b40,
    0x6f0b_9ad0,
    0x6f0b_9b80,
    0x6f0b_9b50,
    0x6f0b_9950,
    0x6f0b_9a60,
    0x6f0b_9ae0,
    0x6f0b_9af0,
    0x6f0b_9b00,
    0x6f0b_9b10,
    0x6f0b_9b20,
    0x6f0b_9b30,
    0x6f0b_9a70,
    0x6f0b_9aa0,
    0x6f0b_96b0,
    0x6f0b_a100,
    0x6fa8_77e8,
    0x6f03_1fb0,
    0x6f38_9a80,
    0x6f05_6af0,
    0x6f3a_0af0,
    0x6f05_62e0,
];
/// 主表基址。
pub const MAIN_VT_ADDR: u32 = 0x6f98_ef64;
/// 次表基址＝主表+0x70（[28] 的表内位；结构视图自证）。
pub const SUB_VT_ADDR: u32 = 0x6f98_efd4;
/// 次表六槽（主表视图五项＋主表外扩展现一项）。
pub const SUB_VT: [u32; 6] = [
    0x6f03_1fb0,
    0x6f38_9a80,
    0x6f05_6af0,
    0x6f3a_0af0,
    0x6f05_62e0,
    0x6f05_6300,
];

// ─────────────────────────
// ctor 写序模型
// ─────────────────────────

/// ctor 写序（[`CTOR_VA`] 逐句；审计 op 面）。
pub fn ctor_write_sequence() -> [&'static str; 7] {
    [
        "base_ctor",         // FUN_6f0b8c00
        "mode_base",         // FUN_6f055c90
        "vt_main_write",     // [this+0]=0x6f98ef64
        "vt_sub_write",      // [this+0x124]=0x6f98efd4
        "event_timer_embed", // FUN_6f7c0290
        "timer_arm_1",       // [+0x164]=1
        "trailing_clears",   // [+0x13c]/[+0x140]/[+0x168]=0
    ]
}

// ─────────────────────────
// 显帧原语（FUN_6f356ac0 逐句）
// ─────────────────────────

/// 帧查询语义（显式输入——帧 vt+0x18/+0x1c/+0x20/+0x24/+0x28 四查询的
/// 宿主承载；`FrameQueries::none()`＝全 0 形）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FrameQueries {
    /// vt+0x18（退场查询）。
    pub q18: bool,
    /// vt+0x1c（退场附加查询）。
    pub q1c: bool,
    /// vt+0x20（进场查询）。
    pub q20: bool,
    /// vt+0x24（尾守卫查询）。
    pub q24: bool,
    /// vt+0x28（退场通知）。
    pub q28: bool,
}

/// 显帧 op 记录（顺序即原版调用序）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShowFrameOp {
    /// 预置守卫（守卫旗 0 → `FUN_6f09cca0(0,0,0)`）。
    Preguard,
    /// 退场尺度提交（`FUN_6f392200(scale_slot)`）。
    HideHelper(u32),
    /// 退场通知（vt+0x28）。
    LeaveNotify,
    /// 退场附加（param_2≠0 ∧ vt+0x1c → `FUN_6f34cd50`）。
    LeaveExtra,
    /// 进场主（vt+0x20 → `FUN_6f342ef0`＋`FUN_6f346a60(1)`）。
    EnterMain,
    /// 互斥清理（守卫旗≠0 ∧ target ∉ {A,B} → `FUN_6f392060(0)`）。
    MutexClear,
    /// 进场尾（`FUN_6f391780`）。
    PostEnter,
    /// 尾守卫（vt+0x24==0 → `FUN_6f356e50`）。
    TailGuard,
    /// 记账尾写（`[+0x1b4]=target`）。
    CommitSlot(Option<u32>),
}

/// 域帧槽切换器（[`SHOW_FRAME_VA`] 逐句；`guard`＝`[+0x3fc]+0x1dc` 守卫
/// 旗显式输入；`scale_slot`＝`[+0x254]`；互斥双槽＝`[+0x230]/[+0x234]`）。
pub fn show_frame(
    current: Option<u32>,
    target: Option<u32>,
    queries_current: FrameQueries,
    queries_target: FrameQueries,
    guard: bool,
    scale_slot: u32,
    mutex: (u32, u32),
    extra: bool,
) -> Vec<ShowFrameOp> {
    let mut ops = Vec::new();
    if !guard {
        ops.push(ShowFrameOp::Preguard);
    }
    if current == target {
        return ops; // 同帧 no-op（原版在预置守卫后直返）。
    }
    if current.is_some() {
        // 退场尺度：q18(cur)==0 ∨ (target 有且 q18(target)≠0) → scale_slot
        // 否则 → 0（原版三元选择；帧本体域查询＝FrameQueries 显式输入）。
        let use_scale = !queries_current.q18 || (target.is_some() && queries_target.q18);
        ops.push(ShowFrameOp::HideHelper(if use_scale {
            scale_slot
        } else {
            0
        }));
        if queries_current.q28 {
            ops.push(ShowFrameOp::LeaveNotify);
        }
        if extra && queries_current.q1c {
            ops.push(ShowFrameOp::LeaveExtra);
        }
    }
    match target {
        None => {
            ops.push(ShowFrameOp::HideHelper(scale_slot));
        }
        Some(t) => {
            if queries_target.q20 {
                ops.push(ShowFrameOp::EnterMain);
            }
            if guard && t != mutex.0 && t != mutex.1 {
                ops.push(ShowFrameOp::MutexClear);
            }
            ops.push(ShowFrameOp::PostEnter);
            if !queries_target.q24 {
                ops.push(ShowFrameOp::TailGuard);
                return ops; // 原版此支直返（不记账）。
            }
        }
    }
    ops.push(ShowFrameOp::CommitSlot(target));
    ops
}

// ─────────────────────────
// 路由器（FUN_6f3a0af0 逐句）
// ─────────────────────────

/// 路由出口（`switch([evt+8])` case 表）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpperRoute {
    /// case0：域帧槽 +0x228 显（立即 1）＋ [`CASE0_EXTRA_VA`]。
    ShowQuests,
    /// case1：+0x238。
    ShowMenu,
    /// case2：+0x240。
    ShowAllies,
    /// case3：+0x23c。
    ShowChat,
    /// case4/5：[`ROUTE_C45_VA`](evt)。
    EventC45,
    /// case6：[`ROUTE_C6_VA`](0)。
    EventC6,
}

/// 路由表（`[evt+8]` → 出口；case0..3 四域帧槽＝E-0209 定案 {0x228/0x238/
/// 0x240/0x23c}——字节钉四 disp32 在档）。
pub fn route_upper_button(evt_code: u32) -> Option<UpperRoute> {
    match evt_code {
        0 => Some(UpperRoute::ShowQuests),
        1 => Some(UpperRoute::ShowMenu),
        2 => Some(UpperRoute::ShowAllies),
        3 => Some(UpperRoute::ShowChat),
        4 | 5 => Some(UpperRoute::EventC45),
        6 => Some(UpperRoute::EventC6),
        _ => None,
    }
}

/// case0..3 域帧槽位移表（与 [`route_upper_button`] 前四臂一一对应；
/// case0 附 [`CASE0_EXTRA_VA`]＋立即 1）。
pub fn route_slot_disp(route: UpperRoute) -> Option<u32> {
    match route {
        UpperRoute::ShowQuests => Some(0x228),
        UpperRoute::ShowMenu => Some(0x238),
        UpperRoute::ShowAllies => Some(0x240),
        UpperRoute::ShowChat => Some(0x23c),
        _ => None,
    }
}
