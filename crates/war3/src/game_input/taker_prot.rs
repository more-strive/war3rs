//! 9d8c 接管者协议类族模型层（E-0335 增补 ABILACT-EV R592 消费，2026-12-20
//! BATTLE-TAKERPROT-W——slot33 广播递归＋slot34/35 激活/停用通知协议行＋
//! CControl 族 41 vt RTTI 名单＋CWorldFrameWar3 唯一覆写对逐句＋拆除通知
//! 槽形；**模型层先落**，运行期接线沿留不接线）。
//!
//! # 证据链（E-0335 增补 ABILACT-EV，对局台账 R592；零新取证纯消费）
//!
//! - 权威面＝`docs/evidence/e0335.md`「增补（ABILACT-EV）」；验收入口＝
//!   `evidence/summaries/battle-abilact-ev.txt`（sha256 `f2de11a3…8b195`
//!   5201B 纯 LF）＋探针 `evidence/parsers/probe_battle_abilact_ev.py`
//!   （sha256 `1f93bb1b…d7b71` 30303B）PIN 全 SEQ（SETTER/SLOT33/CD50/
//!   BASE34/BASE35/WF34/WF35）＋BASE35_VT_NAMES 41 名单＋WF34/WF35_VTS。
//! - 邻接 join：E-0335 增补 ABILACT-EV2（R594——slot33 arg0＝+0x2c 状态槽
//!   载荷透传·slot33 全族无覆写·slot31/32 覆写恰 3 类）；e0094/e0325
//!   广播族与 0x40090066 事件既档；e0244 ③勘误（takeover 生效序）。
//!
//! # 机械/语义转录说明
//!
//! - **静态转录级**（沿 [`super::input_targets`] 惯例）：纯核显式输入承载
//!   （宿主内存/查询结果不冒充），步序逐条对齐 PIN 全 SEQ；子链迭代为
//!   **带符号 jle/jg**（PIN 0x6f09b813/0x6f09b826），子帧对象＝`[node+0xc]`
//!   （本刀新钉），模型收已解出的子帧对象序（TRef 包装节点布局域词沿留）。
//! - **槽号域防混淆**（有意不合并·CONVENTIONS §4 精神）：本件 slot34/35＝
//!   **CControl 族 vtable 行 +0x88/+0x8c**（setter 通知对·激活/停用）；
//!   `glue::hostface` 的「槽34/35」＝GLUEMGR_SLOTS 表项（上冒体
//!   FUN_6f09b830/b860→父可见位对 vt+0xD4/vt+0xD0，E-0061 域）——基类
//!   默认双件与 wf 覆写对都**先调该上冒体**，两域词并存不合并。
//!
//! # 显式未决/UNPROVEN 边界
//!
//! - 每帧驱动链 FUN_6f09be30→FUN_6f0996e0（slot10 点测试命中帧）→setter
//!   （caller E8 恰 1 站 0x6f09bf4e）＝沿留锚常量，**不接线**。
//! - wf 体 callee own-body（0x6f3c3370/0x6f3c36b0/0x6f368d60/0x6f36d1a0/
//!   0x6f3697c0/0x6f369810）＝R592 沿留⑤承原样；0x6f36c240＝
//!   [`super::world_pick`] 清旧 hover 纯核既有（join 不重写）。
//! - 0x6f0be2d0/0x6f0bf2f0 状态位助手与 0x6f0566d0 观察者查询＝只钉站锚
//!   与调用序，own-body 未逐句。

use super::input_targets::{
    FN_TAKEOVER_SETTER, TAKEOVER_OFF_ACTIVATE, TAKEOVER_OFF_DEACTIVATE, TAKEOVER_SET_SITE,
};

// ─────────────────────────
// 一、身份定谳锚（9d8c 值域＝帧树 CControl 系帧对象·族总 42 vt）
// ─────────────────────────

/// 接管者全局 `DAT_6fbb9d8c`（== `glue::gluemgr` 播报接管者全局／
/// `glue::hostface::targets::BROADCAST_TAKEOVER_GLOBAL`）。
pub const TAKER_GLOBAL: u32 = 0x6fbb_9d8c;

/// 接管者 setter 体（join [`super::input_targets::FN_TAKEOVER_SETTER`]；
/// ABILACT-EV own-body [0x6f09cf40,0x6f09cf6e) 46B/16 seamless——通知对 vt
/// 槽定谳：旧≠0 `call [旧vt+0x8c]`（slot35 停用）→写→新≠0 尾跳
/// `[新vt+0x88]`（slot34 激活））。
pub const SETTER_BODY: u32 = FN_TAKEOVER_SETTER;
/// setter 写站（join [`super::input_targets::TAKEOVER_SET_SITE`]）。
pub const SETTER_SITE: u32 = TAKEOVER_SET_SITE;
/// 激活通知行 vt 偏移（slot34；join input_targets::TAKEOVER_OFF_ACTIVATE）。
pub const SLOT34_ROW_VT_OFF: u32 = TAKEOVER_OFF_ACTIVATE;
/// 停用通知行 vt 偏移（slot35；join input_targets::TAKEOVER_OFF_DEACTIVATE）。
pub const SLOT35_ROW_VT_OFF: u32 = TAKEOVER_OFF_DEACTIVATE;

/// 每帧驱动链体 FUN_6f09be30（9d8c 清站 0x6f09bf6b＝input_targets 拆除侧
/// 第二清体；**沿留不接线**）。
pub const DRIVE_BODY: u32 = 0x6f09_be30;
/// 每帧驱动链 slot10 点测试命中帧体 FUN_6f0996e0（**沿留不接线**）。
pub const DRIVE_POINT_TEST: u32 = 0x6f09_96e0;
/// setter 唯一 E8 caller 站（R591 既档复验·E9=0；**沿留不接线**）。
pub const SETTER_CALLER_SITE: u32 = 0x6f09_bf4e;

/// 拆除体通知槽形一行（FUN_6f098f50 四联·ABILACT-EV 全钉）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DemolitionNotify {
    /// 被清全局。
    pub global: u32,
    /// 通知虚调 vt 偏移。
    pub vt_off: u32,
    /// 槽号（vt_off/4）。
    pub slot: usize,
}

/// 拆除体通知槽形全表（9d88→+0x74 slot29／9d8c→+0x8c slot35／9d90→+0x94
/// slot37／9d94→+0xa0 slot40；e0325 join＋R592 站级 SEQ 补钉）。
pub const DEMOLITION_NOTIFIES: [DemolitionNotify; 4] = [
    DemolitionNotify {
        global: 0x6fbb_9d88,
        vt_off: 0x74,
        slot: 29,
    },
    DemolitionNotify {
        global: TAKER_GLOBAL,
        vt_off: SLOT35_ROW_VT_OFF,
        slot: 35,
    },
    DemolitionNotify {
        global: 0x6fbb_9d90,
        vt_off: 0x94,
        slot: 37,
    },
    DemolitionNotify {
        global: 0x6fbb_9d94,
        vt_off: 0xa0,
        slot: 40,
    },
];

// ─────────────────────────
// 二、slot33 广播递归（FUN_6f09b7f0 全 SEQ 转录）
// ─────────────────────────

/// slot33 广播体（== `glue::hostface::targets::SLOT33_BROADCAST`；
/// [0x6f09b7f0,0x6f09b82e) 62B/26·尾 ret 4）。
pub const SLOT33_BODY: u32 = 0x6f09_b7f0;
/// slot33 守卫字段 `[this+0x2c]`（==0 放行·非零 jne 早退；join hostface
/// targets::SLOT33_GUARD_FIELD）。arg0 语义＝+0x2c 状态槽载荷透传（R594）。
pub const SLOT33_GUARD_FIELD: usize = 0x2c;
/// 子项虚调 vt 偏移（== hostface targets::SLOT33_CHILD_VT；递归同族槽）。
pub const SLOT33_CHILD_VT_OFF: usize = 0x84;
/// 子链首节点字段 `[this+0x1c]`（== hostface targets::CHILD_FIRST_FIELD）。
pub const CHILD_FIRST_FIELD: usize = 0x1c;
/// 子链次节点字段 `[node+0x8]`（== hostface targets::CHILD_NEXT_FIELD）。
pub const CHILD_NEXT_FIELD: usize = 0x8;
/// 子链节点→子帧对象字段 `[node+0xc]`（**ABILACT-EV PIN 新钉**——广播虚调
/// 的 receiver 是节点 +0xc 解引用，不是节点本身）。
pub const CHILD_NODE_OBJ_FIELD: usize = 0xc;
/// 递归站（`call dword ptr [eax+0x84]`）＝0x6f09b81b。
pub const SLOT33_RECURSE_SITE: u32 = 0x6f09_b81b;
/// 释放臂站（`call FUN_6f09cd50`）＝0x6f09b809（== evtchain CD50_REF_SITES[0]）。
pub const SLOT33_RELEASE_SITE: u32 = 0x6f09_b809;

/// slot33 广播步（显式序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot33Step {
    /// `[this+0x2c]≠0`——jne 早退（全体不走）。
    GuardBlocked,
    /// 接管者全局==this：`push param; call FUN_6f09cd50`（站 0x6f09b809）。
    ReleaseArm,
    /// 子链虚调 `[子vt+0x84]`（站 0x6f09b81b；child＝[node+0xc] 解出序）。
    ChildNotify { child: u32 },
}

/// slot33 广播递归纯核（FUN_6f09b7f0 逐句静态转录）：守卫门 → 释放臂
/// （taker==this）→ 子链按序虚调。`children`＝子链节点 +0xc 已解出的子帧
/// 对象序（宿主内存不冒充·显式承载；带符号 jle/jg 迭代见头注）。
pub fn slot33_broadcast(
    this: u32,
    taker: u32,
    guard_value: u32,
    children: &[u32],
) -> Vec<Slot33Step> {
    if guard_value != 0 {
        return vec![Slot33Step::GuardBlocked];
    }
    let mut out = Vec::new();
    if taker == this {
        out.push(Slot33Step::ReleaseArm);
    }
    out.extend(
        children
            .iter()
            .map(|&c| Slot33Step::ChildNotify { child: c }),
    );
    out
}

// ─────────────────────────
// 三、接管者释放原语（FUN_6f09cd50 全 SEQ 转录）
// ─────────────────────────

/// 释放原语体（== `glue::hostface::targets::PASS_VALUE_HELPER` ==
/// `glue::evtchain::targets::RENDER_INVALIDATE`；[0x6f09cd50,0x6f09cd71)
/// 33B/13）。
pub const RELEASE_PRIMITIVE: u32 = 0x6f09_cd50;
/// 渲染状态机查询 getter（`call 0x6f0ca010`；e0094 三 helper 既档 join）。
pub const RELEASE_QUERY: u32 = 0x6f0c_a010;
/// SEH 建层（`push 1; call 0x6f0ca020`；R594＝195B/63 own-body 沿留）。
pub const RELEASE_BUILD: u32 = 0x6f0c_a020;
/// 尾跳目标（`jmp 0x6f0c9830`——19B/8 读 [ebp+8]=param 终传 0x6f0a3a10；
/// param 在 cd50 本体不读＝R594 机读复核）。
pub const RELEASE_TAILJUMP: u32 = 0x6f0c_9830;
/// 查询为空的早退站（`pop ebp; ret 4`）＝0x6f09cd6d。
pub const RELEASE_NULL_RET_SITE: u32 = 0x6f09_cd6d;

/// 释放原语步（FUN_6f09cd50 逐句；`render_query`＝0x6f0ca010 结果
/// None=0，显式输入）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseStep {
    /// `call 0x6f0ca010` 查询。
    Query,
    /// 查询为 0：`pop ebp; ret 4`（站 0x6f09cd6d——无渲染状态机＝不释放）。
    NullReturn,
    /// `push 1; mov ecx,eax; call 0x6f0ca020`。
    Build,
    /// `mov ecx,eax; pop ebp; jmp 0x6f0c9830`（param 尾传）。
    TailJump,
}

/// 释放原语纯核（逐句转录）。caller E8 恰 4＝
/// `glue::evtchain::targets::CD50_REF_SITES`（slot33 广播/slot34 基类/
/// slot35 基类/0x6f0c1904）——join 不重录。
pub fn release_primitive(render_query: Option<u32>) -> Vec<ReleaseStep> {
    let mut out = vec![ReleaseStep::Query];
    match render_query {
        None => out.push(ReleaseStep::NullReturn),
        Some(_) => {
            out.push(ReleaseStep::Build);
            out.push(ReleaseStep::TailJump);
        }
    }
    out
}

// ─────────────────────────
// 四、slot34/35 协议行：基类默认双件（0x40090066 事件发射）
// ─────────────────────────

/// GLUEMGR 槽34 上冒体（== hostface targets::SLOT34_BUBBLE；基类默认与 wf
/// 覆写都先调它——两槽号域并存注记见头注）。
pub const GLUEMGR_SLOT34_BUBBLE: u32 = 0x6f09_b830;
/// GLUEMGR 槽35 上冒体（== hostface targets::SLOT35_BUBBLE）。
pub const GLUEMGR_SLOT35_BUBBLE: u32 = 0x6f09_b860;

/// 基类默认激活件（slot34 行 +0x88 承载；[0x6f0beac0,0x6f0beb03) 67B/19；
/// == `glue::ctrlrt` MouseEnter 体粗面）。
pub const SLOT34_ACTIVATE_BASE: u32 = 0x6f0b_eac0;
/// 基类默认停用件（slot35 行 +0x8c 承载；[0x6f0beb10,0x6f0beb53) 67B/19）。
pub const SLOT35_DEACTIVATE_BASE: u32 = 0x6f0b_eb10;
/// 事件键（两件同键）。
pub const EVENT_KEY: u32 = 0x4009_0066;
/// 事件记录基（push 操作数）。
pub const EVENT_RECORD: u32 = 0x6fb6_64ec;
/// 事件记录键域（基+8；发射前写 `=0x40090066`）。
pub const EVENT_RECORD_KEY: u32 = 0x6fb6_64f4;
/// 事件记录载荷域（基+0x10；激活写 1／停用写 0）。
pub const EVENT_RECORD_PAYLOAD: u32 = 0x6fb6_64fc;
/// fire 入口 vt 偏移（`call [vt+0x10]`＝slot4；E-0101 fire 入口族 join）。
pub const FIRE_VT_OFF: usize = 0x10;
/// 观察者查询体（`push 0x40090066; call 0x6f0566d0`；命中≠0 才发射）。
pub const OBSERVER_QUERY: u32 = 0x6f05_66d0;
/// 状态位 0x10 置位助手（激活件；ctrlrt domain_a::HOVER 同位粗面）。
pub const STATE_BIT_SET: u32 = 0x6f0b_e2d0;
/// 状态位 0x10 清除助手（停用件）。
pub const STATE_BIT_CLEAR: u32 = 0x6f0b_f2f0;
/// 状态位掩码。
pub const STATE_BIT: u32 = 0x10;

/// 基类默认件步（两件同构·payload/polarity 异）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BaseNotifyStep {
    /// GLUEMGR 上冒体先行（激活→0x6f09b830／停用→0x6f09b860）。
    GluemgrBubble { body: u32 },
    /// 状态位 0x10（激活 set 0x6f0be2d0／停用 clear 0x6f0bf2f0）。
    StateBit { set: bool },
    /// 观察者查询（`push 0x40090066; call 0x6f0566d0`·test eax）。
    ObserverQuery { hit: bool },
    /// 命中才发射：写键域/载荷域→`push 0x6fb664ec; call [vt+0x10]`。
    EventFire { payload: u32 },
}

/// 基类默认件纯核（0x6f0beac0/0x6f0beb10 逐句静态转录；两件 19 条同构，
/// 差＝bubble 体/位助手极性/载荷 1·0）。`observer_hit`＝查询返回≠0（显式
/// 输入；未命中 jne 早退＝不发射）。
pub fn base_notify_steps(activate: bool, observer_hit: bool) -> Vec<BaseNotifyStep> {
    use BaseNotifyStep::*;
    let mut out = vec![
        GluemgrBubble {
            body: if activate {
                GLUEMGR_SLOT34_BUBBLE
            } else {
                GLUEMGR_SLOT35_BUBBLE
            },
        },
        StateBit { set: activate },
    ];
    out.push(ObserverQuery { hit: observer_hit });
    if observer_hit {
        out.push(EventFire {
            payload: if activate { 1 } else { 0 },
        });
    }
    out
}

// ─────────────────────────
// 五、协议类族 41 vt RTTI 名单＋行归属解析（族总 42 vt）
// ─────────────────────────

/// CControl 族 41 vt RTTI 名单（探针 PIN `BASE35_VT_NAMES` 零改动转录·
/// 字节排序序；基类默认双件承载）。
pub const FAMILY_VT_NAMES: [&str; 41] = [
    ".?AVCBattleNetChatActionMenu@@",
    ".?AVCBattleNetChatEditBox@@",
    ".?AVCBattleNetClanMateListBox@@",
    ".?AVCBattleNetClanPane@@",
    ".?AVCBattleNetFriendsListBox@@",
    ".?AVCBattleNetFriendsPane@@",
    ".?AVCBattleNetIconSelectBox@@",
    ".?AVCBattleNetNewsBox@@",
    ".?AVCBattleNetProfileListBox@@",
    ".?AVCBattleNetStatusBox@@",
    ".?AVCBattleNetUserListBox@@",
    ".?AVCButtonFrame@@",
    ".?AVCCampaignListBox@@",
    ".?AVCChatDisplay@@",
    ".?AVCChatEditBox@@",
    ".?AVCCheckBox@@",
    ".?AVCCheckListBox@@",
    ".?AVCControl@@",
    ".?AVCEditBox@@",
    ".?AVCLeaderboardList@@",
    ".?AVCListBox@@",
    ".?AVCListBoxItem@@",
    ".?AVCListBoxWar3@@",
    ".?AVCListButton@@",
    ".?AVCMapList@@",
    ".?AVCMapPreferenceBox@@",
    ".?AVCMenu@@",
    ".?AVCMultiboardList@@",
    ".?AVCPopupMenu@@",
    ".?AVCPortraitButton@@",
    ".?AVCQuestItemList@@",
    ".?AVCQuestList@@",
    ".?AVCRadioGroup@@",
    ".?AVCScrollBar@@",
    ".?AVCSlashChatBox@@",
    ".?AVCSlider@@",
    ".?AVCTeamColorMenu@@",
    ".?AVCTextArea@@",
    ".?AVCTextButtonFrame@@",
    ".?AVCTextFrame@@",
    ".?AVCTimerTextFrame@@",
];

/// CWorldFrameWar3 vt（全镜像 slot34/35 扫描**唯一覆写**·PIN WF34/WF35_VTS）。
pub const WF_VT: u32 = 0x6f98_dcd0;
/// CWorldFrameWar3 RTTI 串。
pub const WF_VT_RTTI: &str = ".?AVCWorldFrameWar3@@";
/// wf 激活覆写体（slot34 行；[0x6f3679a0,0x6f367a83) 227B/74）。
pub const WF_ACTIVATE_BODY: u32 = 0x6f36_79a0;
/// wf 停用覆写体（slot35 行；[0x6f367a90,0x6f367b31) 161B/52）。
pub const WF_DEACTIVATE_BODY: u32 = 0x6f36_7a90;

/// slot34/35 行归属（协议行承载体解析）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotifyRow {
    /// 基类默认（族 41 vt 承载；payload＝激活 1／停用 0）。
    BaseDefault { body: u32, payload: u32 },
    /// CWorldFrameWar3 唯一覆写。
    WorldFrameOverride { body: u32 },
}

/// 族成员判定（RTTI 串精确匹配；不含 wf——族总 42 vt＝41 基类承载＋1 唯一
/// 覆写，身份定谳见头注）。
pub fn is_family(vt_rtti: &str) -> bool {
    FAMILY_VT_NAMES.contains(&vt_rtti)
}

/// slot34 行（+0x88 激活通知行）归属解析。
pub fn slot34_row_of(vt_rtti: &str) -> NotifyRow {
    if vt_rtti == WF_VT_RTTI {
        NotifyRow::WorldFrameOverride {
            body: WF_ACTIVATE_BODY,
        }
    } else {
        NotifyRow::BaseDefault {
            body: SLOT34_ACTIVATE_BASE,
            payload: 1,
        }
    }
}

/// slot35 行（+0x8c 停用通知行）归属解析。
pub fn slot35_row_of(vt_rtti: &str) -> NotifyRow {
    if vt_rtti == WF_VT_RTTI {
        NotifyRow::WorldFrameOverride {
            body: WF_DEACTIVATE_BODY,
        }
    } else {
        NotifyRow::BaseDefault {
            body: SLOT35_DEACTIVATE_BASE,
            payload: 0,
        }
    }
}

/// slot31/32 覆写三类（R594 join：全镜像恰 3 类 {CTextFrame/CListBoxItem/
/// CTimerTextFrame}→0x6f0a9d10/0x6f0a9d30；基类下行体 0x6f09b8b0/0x6f09b8e0
/// 无族内覆写侧的同款名单外类）。slot33 全族无覆写（R594·不用表）。
pub const SLOT31_32_OVERRIDE_NAMES: [&str; 3] = [
    ".?AVCTextFrame@@",
    ".?AVCListBoxItem@@",
    ".?AVCTimerTextFrame@@",
];

/// slot31/32 覆写三类判定（R594 join；通知槽 0x7c/0x80 常量单源在
/// `font::chain`）。
pub fn is_slot31_32_override(vt_rtti: &str) -> bool {
    SLOT31_32_OVERRIDE_NAMES.contains(&vt_rtti)
}

// ─────────────────────────
// 六、wf 覆写对逐句（全 SEQ 转录·显式输入承载）
// ─────────────────────────

/// CGameUI 单例 getter（== camstate 域同址 join；`(edx=0,ecx=0)` 调形）。
pub const GAMEUI_GETTER: u32 = 0x6f34_f3a0;
/// CGameUI `[+0x1ac]` 门（零＝早退）。
pub const GAMEUI_F1AC_GATE: usize = 0x1ac;
/// CGameUI `[+0x210]`／`[+0x220]` 查询域（0x6f350bb0 实参源）。
pub const GAMEUI_F210: usize = 0x210;
pub const GAMEUI_F220: usize = 0x220;
/// TRef 查询体（两件各调两次/一次；own-body 沿留）。
pub const TREF_QUERY: u32 = 0x6f35_0bb0;
/// wf `[+0x250]` 门（激活 q220 臂内；非零才 0x6f3c36b0(0)）。
pub const WF_F250: usize = 0x250;
/// wf `[+0x2f8]`／`[+0x300]` 门族（停用体同族读数·谓词见下）。
pub const WF_F2F8: usize = 0x2f8;
pub const WF_F300: usize = 0x300;
/// wf `[+0x2fc]` 旗（激活臂写 1／停用臂写 0——同一门谓词）。
pub const WF_F2FC: usize = 0x2fc;
/// wf `[+0x248]` 清零域（停用 q220 臂）。
pub const WF_F248: usize = 0x248;
/// wf `[+0x1c4]`（激活尾写 1；== world_pick 静默清旧门同域）。
pub const WF_F1C4: usize = 0x1c4;
/// 渲染藏链实体（激活臂：`0x6f0ca020(0,gameui)`→`call [edx+0xd0]` slot52；
/// == evtchain targets::SLOT52_HIDE_VT）。
pub const RENDER_HIDE_VT_OFF: usize = 0xd0;
/// 渲染显链实体（停用臂：`[edx+0xd4]` slot53；== evtchain
/// targets::SLOT53_SHOW_VT）。
pub const RENDER_SHOW_VT_OFF: usize = 0xd4;
/// 选圈/命令域 callee 锚（own-body＝R592 沿留⑤承原样·e0333/e0262 既档）。
pub const CALLEE_SELECT_ARM: u32 = 0x6f3c_3370;
pub const CALLEE_SELECT_CLEAR: u32 = 0x6f3c_36b0;
pub const CALLEE_HIDE_WALK: u32 = 0x6f36_8d60;
pub const CALLEE_DEACT_MARK: u32 = 0x6f36_d1a0;
pub const CALLEE_TAIL_97C0: u32 = 0x6f36_97c0;
pub const CALLEE_TAIL_9810: u32 = 0x6f36_9810;

/// wf 门族谓词（两件同谓词·PIN 0x6f367a1c..32／0x6f367ace..e0 逐句）：
/// `[wf+0x2f8]≠0 ∨ [wf+0x300]≠-1`＝门开。
pub fn wf_gate_open(f2f8: u32, f300: i32) -> bool {
    f2f8 != 0 || f300 != -1
}

/// wf 激活体输入（宿主读数显式承载——getter/查询结果不冒充）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WfActivateInput {
    /// getter 结果视图（None＝0）。f1ac==0 同早退。
    pub gameui: Option<WfGameUiView>,
    /// `[wf+0x250]` 门读数。
    pub wf_f250: u32,
    /// `[wf+0x2f8]`／`[wf+0x300]` 门族读数。
    pub wf_f2f8: u32,
    pub wf_f300: i32,
}

/// CGameUI 侧读数（ABILACT-EV WF34_SEQ 转录域）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WfGameUiView {
    /// `[+0x1ac]` 门读数。
    pub f1ac: u32,
    /// TRef 查询一（`0x6f350bb0(gameui,[+0x220])`→edi；None=0）。
    pub q220: Option<u32>,
    /// TRef 查询二（`0x6f350bb0(gameui,[+0x210])`→eax；None=0）。
    pub q210: Option<u32>,
}

/// wf 激活步（WF34_SEQ 分岔结构逐句——压缩摘要读不出的支臂结构以此为准）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WfActivateStep {
    /// `call 0x6f34f3a0(0,0)`。
    GetterCall,
    /// 早退支：gameui 缺席或 `[gameui+0x1ac]==0` → **仅 call 0x6f09b830 后
    /// ret**（不写 +0x1c4/不调 0x6f3697c0）。
    EarlyBubbleExit,
    /// q220 命中臂：`0x6f3c3370(this=[gameui+0x220],1)`；`[wf+0x250]`≠0 时
    /// `0x6f3c36b0(this=[wf+0x250],0)`；恒走渲染藏链。
    SelectArmHot { f250_gate_passed: bool },
    /// q220 空∧q210 命中臂：`0x6f368d60(wf)`；门开才 `[wf+0x2fc]=1`＋渲染藏
    /// 链（门闭跳尾）。
    SelectArmCold { gate_open: bool },
    /// 渲染藏链：`push 0; mov ecx,gameui; call 0x6f0ca020`→`call [edx+0xd0]`
    /// （slot52；两臂汇合站 0x6f367a45）。
    RenderSlot52Hide,
    /// 尾（站 0x6f367a58）：`[wf+0x1c4]=1`＋`call 0x6f09b830`＋
    /// `call 0x6f3697c0`。
    Tail,
}

/// wf 激活体纯核（WF34_SEQ 逐句转录；旗写读数在步内承载）。
pub fn wf_activate(input: &WfActivateInput) -> (Vec<WfActivateStep>, Option<u32>) {
    let mut steps = vec![WfActivateStep::GetterCall];
    let view = match &input.gameui {
        Some(v) if v.f1ac != 0 => v,
        _ => {
            steps.push(WfActivateStep::EarlyBubbleExit);
            return (steps, None);
        }
    };
    let mut flag: Option<u32> = None;
    match view.q220 {
        // 臂一（PIN 0x6f3679f4..0x6f367a0f）：3c3370(1) → [wf+0x250] 门 →
        // 3c36b0(0) → 恒走渲染藏链（旗不写）。
        Some(_) => {
            let f250_passed = input.wf_f250 != 0;
            steps.push(WfActivateStep::SelectArmHot {
                f250_gate_passed: f250_passed,
            });
            steps.push(WfActivateStep::RenderSlot52Hide);
        }
        // 臂二（PIN 0x6f367a11..0x6f367a3b）：q210 门 → 368d60 → 门族谓词 →
        // 旗写 1 → 渲染藏链；门闭跳尾。q210 也空＝直落尾（0x6f367a13）。
        None => match view.q210 {
            None => {}
            Some(_) => {
                let open = wf_gate_open(input.wf_f2f8, input.wf_f300);
                steps.push(WfActivateStep::SelectArmCold { gate_open: open });
                if open {
                    flag = Some(1);
                    steps.push(WfActivateStep::RenderSlot52Hide);
                }
            }
        },
    }
    steps.push(WfActivateStep::Tail);
    (steps, flag)
}

/// wf 停用体输入。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WfDeactivateInput {
    /// getter 结果视图（None＝0）。f1ac==0 同早退。
    pub gameui: Option<WfDeactivateGameUiView>,
    /// `[wf+0x2f8]`／`[wf+0x300]` 门族读数。
    pub wf_f2f8: u32,
    pub wf_f300: i32,
}

/// CGameUI 侧读数（WF35_SEQ 转录域）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WfDeactivateGameUiView {
    /// `[+0x1ac]` 门读数。
    pub f1ac: u32,
    /// 渲染状态机查询（`0x6f0ca020(0,gameui)`；None=0＝跳过显链+36d1a0）。
    pub render_q: Option<u32>,
    /// TRef 查询（`0x6f350bb0(gameui,[+0x220])`；None=0＝跳过 +0x248 清）。
    pub q220: Option<u32>,
}

/// wf 停用步。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WfDeactivateStep {
    /// `call 0x6f34f3a0(0,0)`。
    GetterCall,
    /// 早退支：**直接 ret（无 bubble——与激活早退不对称·PIN 0x6f367b2e）**。
    EarlyReturn,
    /// 渲染显链：`call [edx+0xd4]`（slot53）＋`0x6f36d1a0(wf)`。
    RenderSlot53Show,
    /// 门开（同谓词）→ `[wf+0x2fc]=0`（PIN 0x6f367ae0）。
    Flag2fcClear,
    /// q220 命中臂：`[wf+0x248]=0`＋`0x6f3c3370(this=[gameui+0x220],0)`。
    SelectClear,
    /// 尾：`0x6f36c240(wf)`（== world_pick 清旧 hover 纯核既有 join）＋
    /// `0x6f369810(wf,0,0,0)`＋**尾跳 0x6f09b860**（GLUEMGR 槽35 上冒）。
    Tail,
}

/// wf 停用体纯核（WF35_SEQ 逐句转录）。
pub fn wf_deactivate(input: &WfDeactivateInput) -> (Vec<WfDeactivateStep>, Option<u32>) {
    let mut steps = vec![WfDeactivateStep::GetterCall];
    let view = match &input.gameui {
        Some(v) if v.f1ac != 0 => v,
        _ => {
            steps.push(WfDeactivateStep::EarlyReturn);
            return (steps, None);
        }
    };
    let mut flag: Option<u32> = None;
    if view.render_q.is_some() {
        steps.push(WfDeactivateStep::RenderSlot53Show);
    }
    if wf_gate_open(input.wf_f2f8, input.wf_f300) {
        steps.push(WfDeactivateStep::Flag2fcClear);
        flag = Some(0);
    }
    if view.q220.is_some() {
        steps.push(WfDeactivateStep::SelectClear);
    }
    steps.push(WfDeactivateStep::Tail);
    (steps, flag)
}

// ─────────────────────────
// 七、slot33 arg0 源＝+0x2c 状态重装体（FUN_6f09cd13·R594 ABILACT-EV2 消费）
// ─────────────────────────

/// 状态重装体（arg0 源；[0x6f09cd13,0x6f09cd4c) 57B/22 尾 ret 4；零直调零
/// imm＝间接通道沿留声明〔R594 既档〕）。
pub const RELOAD_BODY: u32 = 0x6f09_cd13;
/// 重装状态槽 `[this+0x2c]`（== [`SLOT33_GUARD_FIELD`] 同域——slot33 arg0
/// 语义＝+0x2c 状态槽载荷〔R594·e0094「+0x2c 非零者」语义 join〕）。
pub const RELOAD_STATE_FIELD: usize = 0x2c;
/// 旧值清原语（`call 0x6f04f1a0`；0x6f04f 大域既档原语·own-body＝R594 沿留④
/// 承原样不建模）。
pub const RELOAD_CLEAR: u32 = 0x6f04_f1a0;
/// 新值装载原语（`call 0x6f04f200`→eax 写回 [+0x2c]；own-body 承原样）。
pub const RELOAD_LOAD: u32 = 0x6f04_f200;
/// 尾段下行虚调 vt 偏移（`call [eax+0x84]`＝slot33 广播·arg0 透传）。
pub const RELOAD_BROADCAST_VT_OFF: usize = 0x84;
/// 下行虚调站（`call dword ptr [eax+0x84]`＝0x6f09cd40；slot33 CFrame 系
/// 可证调用方第 2 站）。
pub const RELOAD_BROADCAST_CALL_SITE: u32 = 0x6f09_cd40;

/// 状态重装体输入（宿主读数与装载原语返回值显式承载——0x6f04f200 返回值
/// 不冒充；own-body 沿留承原样）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StateReloadInput {
    /// 重装前 `[this+0x2c]` 读数。
    pub old_state: u32,
    /// arg0＝`[ebp+8]` 读数。
    pub arg0: u32,
    /// `0x6f04f200` 返回值（arg0≠0 时被写回 `[+0x2c]`＝PIN `mov [esi+0x2c],eax`）。
    pub load_return: u32,
}

/// 状态重装步（CD13_SEQ 分岔结构逐句——PIN 全 22 条中的支臂压缩）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StateReloadStep {
    /// `[esi+0x2c]≠0` 臂：`call 0x6f04f1a0` 清＋**显式写 `[esi+0x2c],0`**
    /// （PIN 0x6f09cd1e/23——清支自带零写站）。
    OldValueClear,
    /// arg0≠0 臂：`mov ecx,arg0; call 0x6f04f200; [esi+0x2c]=eax`。
    NewValueLoad,
    /// 尾段：`mov eax,[esi]; mov ecx,esi; push arg0; call [eax+0x84]`
    /// （站 0x6f09cd40）＝slot33 下行透传。
    Broadcast,
}

/// 状态重装体纯核（CD13_SEQ 逐句转录）：旧值清门 → arg0 装载门 → 尾段
/// slot33 广播。返 `[this+0x2c]` 终态。
pub fn state_reload(input: &StateReloadInput) -> (Vec<StateReloadStep>, u32) {
    let mut steps = Vec::new();
    let mut state = input.old_state;
    if input.old_state != 0 {
        steps.push(StateReloadStep::OldValueClear);
        state = 0;
    }
    if input.arg0 != 0 {
        steps.push(StateReloadStep::NewValueLoad);
        state = input.load_return;
    }
    steps.push(StateReloadStep::Broadcast);
    (steps, state)
}

// ─────────────────────────
// 八、释放链终端（0x6f0c9830 own-body·R594 ABILACT-EV2 消费）
// ─────────────────────────

/// 渲染状态机 getter own-body（[`RELEASE_QUERY`] 体；[0x6f0ca010,0x6f0ca016)
/// 6B/2＝`mov eax,[0x6fbba11c]; ret`；e0094 三 helper 既档 join）。
pub const RELEASE_QUERY_EXT: (u32, u32) = (0x6f0c_a010, 0x6f0c_a016);
/// 渲染状态机全局槽（getter 读数；== e0094 渲染状态机域词）。
pub const RENDER_STATE_GLOBAL: u32 = 0x6fbb_a11c;
/// 释放终端体（== [`RELEASE_TAILJUMP`] 尾跳目标 own-body；
/// [0x6f0c9830,0x6f0c9843) 19B/8 尾 ret 4）。
pub const RELEASE_TERMINAL: u32 = 0x6f0c_9830;
/// 终端调用信封定参（C9830_SEQ 逐句：`push 0; push -1; push [ebp+8]`）。
pub const TERMINAL_ARG1: u32 = 0;
pub const TERMINAL_ARG2: i32 = -1;
/// 渲染域终端体（`call 0x6f0a3a10`；[0x6f0a3a10,0x6f0a3b35) 293B/97·
/// e0169/e0134/e0124 既档·own-body 逐句沿留承原样）。
pub const RENDER_TERMINAL: u32 = 0x6f0a_3a10;

/// 释放终端步（C9830_SEQ 全 8 条压缩——序言/收尾为模板形）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseTerminalStep {
    /// `push 0; push -1; push [ebp+8]; call 0x6f0a3a10`（站 0x6f0c983a·
    /// param 尾传＝cd50 尾跳链 arg0 终点）。
    RenderTerminalCall,
    /// `pop ebp; ret 4`。
    Return,
}

/// 释放终端体纯核（C9830_SEQ 逐句：固定信封 (0,−1,param) 调渲染域终端）。
pub fn release_terminal_steps() -> Vec<ReleaseTerminalStep> {
    vec![
        ReleaseTerminalStep::RenderTerminalCall,
        ReleaseTerminalStep::Return,
    ]
}

// ─────────────────────────
// 九、slot33 调用方谱（R594 普查复钉·常量面）
// ─────────────────────────

/// 原始 `[reg+0x84]` 字节命中（短形 ff 5r 84＋长形 ff 9r 84 00 00 00）。
pub const SLOT33_RAW84_HITS: usize = 76;
/// 宿主边界校验后真站数（非指令边界剔除后）。
pub const SLOT33_REAL_SITES: usize = 66;
/// 伪站数（非指令边界·0x6f812ac1 实证形）。
pub const SLOT33_PSEUDO_SITES: usize = 10;
/// CFrame 系可证调用方恰 2 站 {0x6f09b81b slot33 体自递归／0x6f09cd40∈cd13
/// 重装体}；余 64 真站＝跨类噪声域（+0x84 槽多族共用·receiver 静态不可辨＝
/// R589⑦ 先例形声明）。
pub const SLOT33_CFRAME_SITES: [u32; 2] = [0x6f09_b81b, 0x6f09_cd40];
