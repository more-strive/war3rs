//! UpperButtonBar 构造带＋显帧原语＋按钮路由（E-0209 增补（HUD-PRESENT-EV，
//! 2026-12-14·对局台账 R337）面 C 消费；HUD-PRESENT-W 纯消费写码窗 R340；
//! 零 REA job、零 War3.exe 启动/attach、零运行期探针）。
//!
//! 证据锚（`docs/evidence/e0209.md`「增补（HUD-PRESENT-EV）」节；验收向量
//! ＝`evidence/summaries/e0333m-hud-present-ev.txt`；模型来源＝probe_e0333m
//! ＋REA ev59-c raw 伪码；路由定案＝E-0209 未决① 在档互证）：
//! - **主表 0x6f98ef64 33 dword**（[`MAIN_VT`]；次表 0x6f98efd4＝主表
//!   +0x70 处 [28..32] 五项**视图**＋扩展现 [`SUB_VT_EXT`]——E-0209 未决①
//!   「次表六槽」定案逐值相等字节级复验）。**R343 C1 槽名勘正**：[2]=
//!   0x6f38b700＝标量删除析构（勘正 R340「次表蹦床目标」读法）；[4]=
//!   0x6f0bce10＝矩形 getter（档文 C1「[4]=0x6f38a240」系两表抄串勘误，
//!   产品表值 R340 已按 ev59-c 机械解码正确）；**[9]=FUN_6f398340＝四子
//!   按钮装配＋动态文案 SetText 写方**（E8 callers 空＝纯虚表派发；见
//!   [`assemble_buttons`]）。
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
/// 体 0x6f0bd920 与 E-0209 互证；[2]=0x6f38b700＝标量删除析构（R343 C1
/// 定谳）；[4]=0x6f0bce10＝矩形 getter（R343 C1 勘正档文抄串）；[9]=
/// 0x6f398340＝四子按钮装配＋SetText 写方（R343 C1）；[28..32]=次表视图
/// 五项）。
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

// ─────────────────────────
// 四子按钮装配＋动态文案写方（R343 C1/C2：FUN_6f398340 逐句）
// ─────────────────────────

/// 四子按钮装配体 `FUN_6f398340`（406B；E8 callers 空＝纯虚表派发）。
pub const ASSEMBLE_VA: u32 = 0x6f39_8340;
/// 按帧名查找／点击路由绑定／悬停路由绑定／置态（显式输入）。
pub const FIND_SUB_VA: u32 = 0x6f0c_8fd0;
pub const BIND_CLICK_VA: u32 = 0x6f0b_b810;
pub const BIND_HOVER_VA: u32 = 0x6f0b_b830;
/// 单人/多人模式判定（`==0`＝多人分支）。
pub const MODE_QUERY_VA: u32 = 0x6f30_e910;
/// 本地化字串查取（`FUN_6f090b00(0x80)`）与三态文案写方。
pub const STR_LOOKUP_VA: u32 = 0x6f09_0b00;
pub const SET_NORMAL_TEXT_VA: u32 = 0x6f0b_bc10;
pub const SET_HIGHLIGHT_TEXT_VA: u32 = 0x6f0b_b9f0;
pub const SET_DISABLED_TEXT_VA: u32 = 0x6f0b_b950;
/// 四子帧名串（0x6f994c20..0x6f994c74）与文案键串（0x6f994c90..0x6f994cac）。
pub const MENU_BUTTON_FRAME: &str = "UpperButtonBarMenuButton";
pub const ALLIES_BUTTON_FRAME: &str = "UpperButtonBarAlliesButton";
pub const QUESTS_BUTTON_FRAME: &str = "UpperButtonBarQuestsButton";
pub const CHAT_BUTTON_FRAME: &str = "UpperButtonBarChatButton";
pub const KEY_CHAT: &str = "KEY_CHAT";
pub const KEY_LOG: &str = "KEY_LOG";
pub const CHAT_LABEL: &str = "CHAT";
pub const LOG_LABEL: &str = "LOG";
/// 四子帧槽（dword 偏移）与点击路由 id（0..3）。
pub const MENU_SLOT_OFF: u32 = 0x130;
pub const ALLIES_SLOT_OFF: u32 = 0x134;
pub const QUESTS_SLOT_OFF: u32 = 0x138;
pub const CHAT_SLOT_OFF: u32 = 0x160;
/// 本地化字串表号（`FUN_6f090b00(0x80)`）。
pub const STR_TABLE_ID: u32 = 0x80;

/// 装配站序模型（[`ASSEMBLE_VA`] 伪码逐句；审计 op 面）：四帧名查找存槽
/// ＋点击路由 0..3＋悬停路由 (4,5)×4＋Quests 默认禁用（`FUN_6f0bb4e0(0)`
/// 恰 1 站、装配序在 Quests 存槽之后 Chat 之前）。
pub fn assemble_ops() -> [&'static str; 13] {
    [
        "find_menu_store_0x130",
        "bind_click_0",
        "bind_hover_4_5",
        "find_allies_store_0x134",
        "bind_click_1",
        "bind_hover_4_5",
        "find_quests_store_0x138",
        "bind_click_2",
        "bind_hover_4_5",
        "disable_quests",
        "find_chat_store_0x160",
        "bind_click_3",
        "bind_hover_4_5",
    ]
}

/// 动态文案写方决策（Chat/Log 第 4 按钮；`mode==0`＝多人）。返回
/// (Normal/Highlight 键, Disabled 键)。
pub fn chat_text_keys(mode_is_multi: bool) -> (&'static str, &'static str) {
    if mode_is_multi {
        (KEY_CHAT, CHAT_LABEL)
    } else {
        (KEY_LOG, LOG_LABEL)
    }
}

/// SetText 写站计数（探针 C2d 机械值：Normal/Highlight 各 2〔两分支各 1〕、
/// Disabled 1〔分支后无条件〕）。
pub const SETTEXT_STATION_COUNTS: (u32, u32, u32) = (2, 2, 1);

// ─────────────────────────
// UpperButtonBar.fdf 四态切片 UV＋模板常量（R343 C4 MPQ 覆盖链直读）
// ─────────────────────────

/// FDF 生效档（覆盖链首中）与字节数。
pub const FDF_SOURCE_MPQ: &str = "War3Patch.mpq";
pub const FDF_SIZE_BYTES: u32 = 2916;
/// FDF sha256（War3Patch 生效档全字节）。
pub const FDF_SHA256: &str = "f185b4f4dc4d7eca1a732451c6fd85ced15fcfb32dd6bb700ad43adc765d3e1c";
/// GlobalStrings.fdf 生效档与字节数／sha256。
pub const GS_SOURCE_MPQ: &str = "War3Patch.mpq";
pub const GS_SIZE_BYTES: u32 = 69972;
pub const GS_SHA256: &str = "8f15e34c8b05a915daa4c3f55c5e00b5eaae6f5a792992a88056ab09bd9552d7";

/// 同源图集四态切片（`TexCoord left,right,top,bottom` 原文序；同一
/// `"UpperMenuButtonTexture"` 垂直 4 行：u=[0.0,0.6640625]、行高 0.171875、
/// 步长 0.25）。行序＝(Normal, Pushed, Disabled, Highlight-ADD)。
pub const STATE_SLICES: [(f32, f32, f32, f32); 4] = [
    (0.0, 0.664_062_5, 0.0, 0.171_875),
    (0.0, 0.664_062_5, 0.25, 0.421_875),
    (0.0, 0.664_062_5, 0.5, 0.671_875),
    (0.0, 0.664_062_5, 0.75, 0.921_875),
];
/// Highlight 态混合模式（FDF `AlphaMode "ADD"`＝E-0085 模式字节 3）。
pub const HIGHLIGHT_ALPHA_MODE_ADD: u8 = 3;
/// 按钮模板几何（`UpperButtonBarButtonTemplate`）与父帧几何。
pub const TEMPLATE_WIDTH: f32 = 0.085;
pub const TEMPLATE_HEIGHT: f32 = 0.022;
pub const FRAME_WIDTH: f32 = 0.34;
/// 按下文案偏移（FDF `ButtonPushedTextOffset 0.001 -0.001`——与
/// `simple_button` ctor ±0.001f 位型逐位对合）。
pub const PUSHED_TEXT_OFFSET: (f32, f32) = (0.001, -0.001);
/// 三色文本模板（`MasterFont` 0.01；Normal/Disabled/Highlight）。
pub const TEXT_COLOR_NORMAL: (f32, f32, f32) = (1.0, 1.0, 1.0);
pub const TEXT_COLOR_DISABLED: (f32, f32, f32) = (0.4, 0.4, 0.4);
pub const TEXT_COLOR_HIGHLIGHT: (f32, f32, f32) = (1.0, 0.83, 0.07);
/// 四子按钮静态文案键（FDF NormalText 模板键；Chat 运行期被
/// [`assemble_buttons`] 模式分支改写为 KEY_LOG/LOG）。
pub const STATIC_TEXT_KEYS: [&str; 4] = ["KEY_QUESTS", "KEY_MENU", "KEY_ALLIES", "KEY_CHAT"];
/// GlobalStrings.fdf 五键（R343 C4 确认在档）。
pub const GLOBAL_STRINGS_KEYS: [&str; 5] = [
    "KEY_QUESTS",
    "KEY_MENU",
    "KEY_ALLIES",
    "KEY_CHAT",
    "KEY_LOG",
];

/// FDF left-to-right order, also the order of STATIC_TEXT_KEYS.
pub const BUTTONS: [&str; 4] = [
    QUESTS_BUTTON_FRAME,
    MENU_BUTTON_FRAME,
    ALLIES_BUTTON_FRAME,
    CHAT_BUTTON_FRAME,
];

/// 四子按钮装配＋文案面聚合读取（供测试/接线单点取用）。
pub fn assemble_buttons() -> ([&'static str; 4], [u32; 4]) {
    (
        [
            MENU_BUTTON_FRAME,
            ALLIES_BUTTON_FRAME,
            QUESTS_BUTTON_FRAME,
            CHAT_BUTTON_FRAME,
        ],
        [
            MENU_SLOT_OFF,
            ALLIES_SLOT_OFF,
            QUESTS_SLOT_OFF,
            CHAT_SLOT_OFF,
        ],
    )
}
