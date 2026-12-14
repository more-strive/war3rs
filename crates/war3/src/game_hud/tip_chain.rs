//! tip 提示域链（HUD-TIP-W 消费写码窗，2026-12-14；E-0333 增补（HUD-TIP-EV63）
//! 契约 ⑩(a)(b)(c)(d) 消费；零 REA job、零 War3.exe）。
//!
//! R347 取证定谳面的产品承载（getter 孪生／普通惰取新体／命令按钮离开面／
//! getter 分支／偏好缓存槽／war3skins 语料表）：
//!
//! - **getter 孪生**（23B 全字节钉）：`FUN_6f399720`＝xor edx/ecx→
//!   `FUN_6f34f3a0` 单例→test/je→尾跳 **`FUN_6f34f820`**（普通路）；
//!   `FUN_6f3997c0`＝同形尾跳 **`FUN_6f34f8b0`**（uber 路）。分支不在孪生
//!   体内——在调用站 `FUN_6f3b5010`（见 getter_branch）。
//! - **普通惰取 `FUN_6f34f820`**（131B `[0x6f34f820,0x6f34f8a2)`）：SEH 序→
//!   `[esi+0x1c8]` 门→alloc **0x180B**（CGameUI.cpp:0x18ee）→基 ctor
//!   `FUN_6f384770(tip,0,1)` **parent=0**→存 `[CGameUI+0x1c8]`→返读。体 E8
//!   恰 {FUN_6f120628,FUN_6f384770}＝**零锚站**＝普通 tip 无父无锚结构化
//!   事实（其显示面未闭＝沿留①）。对象尺寸 0x180（vs uber 0x188）。
//! - **命令按钮离开面 `FUN_6f39a510`**（68B）：`[button+0x188]` 类别簿记
//!   0⇒跳／1⇒FUN_6f399720／2⇒FUN_6f3997c0／他值⇒仅清簿记；tip 槽非零⇒
//!   `[tip+0x90]=0`＋`call [vt+0x64]` 隐→`[button+0x188]=0` 清。
//! - **getter 分支**（`FUN_6f3b5010`，e0335:158 在档）：`[button+0x1b4]==0 ∧
//!   [game+0x1d0]≠0`→uber（FUN_6f3997c0 站 0x6f3b5047）；否则普通
//!   （FUN_6f399720 站 0x6f3b50fe）。
//! - **`[CGameUI+0x1d0]`＝偏好 0x2a 缓存**（CGameUI ctor 站 0x6f34b712；
//!   FUN_6f023ed0(表,0x2a) 写入＝tip 总开关；同 ctor 0x3f→+0x1d4）。
//! - **语料映射**（契约 (b)＋增补⑨）：`UI\war3skins.txt` [Default] 节 11 键
//!   全表（War3Patch.mpq 720 行覆盖序生效；war3.mpq 旧版 7 键子集被覆盖）＝
//!   名→纹理路径单源语料锚。
//!
//! **有意口径**：`lazy_get_normal` 返回的帧＝[`TipFrame`] 派生形状载体——
//! 基对象（0x180）无派生域（+0x180 渲染3/[+0x184] prep 旗），模型清空渲染3
//! 文本并滤除其 ctor 锚（union 载体注记，非基对象状态断言）；命令按钮链的
//! 运行期集成（slot23/24 上游派发＝E-0244 域）沿留——本件只承载链模型与
//! 偏好/槽面。RTTI 勘正（R117 Q3「CToolTipWar3 vt 0x6f98f364」标签翻＝
//! CUberToolTipWar3）随 [`UBER_VT`] 注记，原文档不回改。
//!
//! 验收＝`tests/battle_hud_tip_chain_e0333o.rs`（摘要行锚＋钉值＋模型向量）。

use crate::game_hud::resources::tooltip_frame::{self, CtorAnchor, RenderCell, TipFrame};

// ─────────────────────────
// 类锚（R347 摘要 S2–S8 钉值）
// ─────────────────────────

/// getter 孪生·普通路 `FUN_6f399720`（23B 全字节钉）。
pub const GETTER_NORMAL_VA: u32 = 0x6f39_9720;
/// getter 孪生·uber 路 `FUN_6f3997c0`（23B 全字节钉）。
pub const GETTER_UBER_VA: u32 = 0x6f39_97c0;
/// getter 孪生·普通路 23B 字节（xor edx/ecx→单例→尾跳 FUN_6f34f820）。
pub const GETTER_NORMAL_BYTES: &str = "33d233c9e8775cfbff85c074078bc8e9ec60fbff33c0c3";
/// getter 孪生·uber 路 23B 字节（尾跳 FUN_6f34f8b0）。
pub const GETTER_UBER_BYTES: &str = "33d233c9e8d75bfbff85c074078bc8e9dc60fbff33c0c3";

/// 普通惰取新体 `FUN_6f34f820`（131B；R347 ③）。
pub const LAZY_NORMAL_VA: u32 = 0x6f34_f820;
/// 普通惰取体界（131B：`[0x6f34f820,0x6f34f8a2)` 6 块）。
pub const LAZY_NORMAL_RANGE: (u32, u32) = (0x6f34_f820, 0x6f34_f8a2);
/// uber 惰取 `FUN_6f34f8b0`（tooltip_frame::LAZY_GET_VA 同值在档）。
pub const LAZY_UBER_VA: u32 = tooltip_frame::LAZY_GET_VA;

/// `[CGameUI+0x1c8]`＝CToolTipWar3 槽（普通 tip；对象 0x180B）。
pub const CGAMEUI_NORMAL_TIP_OFF: usize = 0x1c8;
/// `[CGameUI+0x1cc]`＝CUberToolTipWar3 槽（uber tip；对象 0x188B；
/// tooltip_frame::CGAMEUI_TIP_SLOT_OFF 同值在档）。
pub const CGAMEUI_UBER_TIP_OFF: usize = 0x1cc;
/// `[CGameUI+0x1d0]`＝偏好 0x2a 缓存值（tip 总开关；CGameUI ctor 写站
/// 0x6f34b712）。
pub const CGAMEUI_PREF_CACHE_OFF: usize = 0x1d0;
/// `[CGameUI+0x1d4]`＝偏好 0x3f 缓存值（同 ctor 续写站 0x6f34b72e——随注）。
pub const CGAMEUI_PREF_CACHE_3F_OFF: usize = 0x1d4;
/// 偏好域 id（tip 总开关）。
pub const PREFERENCE_ID: u32 = 0x2a;
/// CGameUI ctor 偏好缓存写站字节（`[edi+0x1d0]=eax`，站 0x6f34b712）。
pub const PREF_CACHE_STORE_BYTES: &str = "8987d0010000";
/// 偏好键 push 字节（`push 0x2a`，站 0x6f34b705）。
pub const PREF_KEY_PUSH_BYTES: &str = "6a2a";

/// 普通惰取门站字节（`cmp [esi+0x1c8],0`）。
pub const LAZY_NORMAL_GATE_BYTES: &str = "83bec801000000";
/// 普通惰取基 ctor 调站字节（`call FUN_6f384770`，站 0x6f34f87e）。
pub const LAZY_NORMAL_CTOR_CALL_BYTES: &str = "e8ed4e0300";
/// 普通惰取存站字节（`mov [esi+0x1c8],eax`，站 0x6f34f887）。
pub const LAZY_NORMAL_STORE_BYTES: &str = "8986c8010000";
/// 普通惰取分配块 0x180B（CGameUI.cpp:0x18ee）。
pub const LAZY_NORMAL_ALLOC: u32 = 0x180;
/// 普通惰取分配断言行。
pub const LAZY_NORMAL_ALLOC_LINE: u32 = 0x18ee;
/// 普通惰取体 E8 目标集（恰 {alloc, 基 ctor}＝零锚站结构化事实）。
pub const LAZY_NORMAL_BODY_E8: [u32; 2] = [0x6f12_0628, 0x6f38_4770];
/// 基 ctor `FUN_6f384770`（tooltip_frame::BASE_CTOR_VA 同值在档）。
pub const BASE_CTOR_VA: u32 = tooltip_frame::BASE_CTOR_VA;

/// uber 孪生锚站 y=0.1625f 立即数字节（站 0x6f34f92f）。
pub const UBER_ANCHOR_Y_BYTES: &str = "c74424046666263e";
/// uber 孪生锚站 rel=[esi+0x428] 字节（站 0x6f34f940）。
pub const UBER_ANCHOR_REL_BYTES: &str = "ffb628040000";
/// uber 孪生锚站 call FUN_6f0bd8a0 字节（站 0x6f34f948）。
pub const UBER_ANCHOR_CALL_BYTES: &str = "e853dfd6ff";

/// 命令按钮离开面 `FUN_6f39a510`（68B；R347 ④）。
pub const BUTTON_LEAVE_VA: u32 = 0x6f39_a510;
/// 离开体界（68B：`[0x6f39a510,0x6f39a553)` 9 块）。
pub const BUTTON_LEAVE_RANGE: (u32, u32) = (0x6f39_a510, 0x6f39_a553);
/// `[button+0x188]`＝tip 类别簿记（0 无/1 普通/2 uber）。
pub const BUTTON_BOOKKEEPING_OFF: usize = 0x188;
/// `[button+0x1b4]`＝uber 门第二支（e0335 域沿留——语义名未转录）。
pub const BUTTON_UBER_GATE_OFF: usize = 0x1b4;
/// 离开体簿记读站字节（`mov esi,[esi+0x188]`）。
pub const BUTTON_LEAVE_BOOKKEEPING_BYTES: &str = "8b8688010000";
/// 离开体隐站字节（`[tip+0x90]=0`）。
pub const BUTTON_LEAVE_HIDE_BYTES: &str = "c7819000000000";
/// 离开体 vt 隐调字节（`call [vt+0x64]`）。
pub const BUTTON_LEAVE_VT_CALL_BYTES: &str = "ff5064";
/// 离开体簿记清站字节（`[esi+0x188]=0`）。
pub const BUTTON_LEAVE_CLEAR_BYTES: &str = "c7868801000000000000";

/// 命令按钮触发体·slot23 覆写 `0x6f3a2270`（26B，jmp 尾站 0x6f3a2284→
/// FUN_6f3b5010 唯一）。
pub const SLOT23_BODY_VA: u32 = 0x6f3a_2270;
/// 命令按钮离开体·slot24 覆写 `0x6f3a2900`（15B，尾站 0x6f3a290b→
/// FUN_6f39a510 唯一）。
pub const SLOT24_BODY_VA: u32 = 0x6f3a_2900;
/// getter 分支/触发体 `FUN_6f3b5010`（e0335:158 在档）。
pub const BUTTON_TRIGGER_VA: u32 = 0x6f3b_5010;
/// 资源盖 0x10B 处理器分发体 `FUN_6f3a07d0`（131B `[0x6f3a07d0,0x6f3a0852)`；
/// callers=[]＋E8=0 双通道负＝指针/虚表派发）。
pub const DISPATCH_BODY_VA: u32 = 0x6f3a_07d0;
/// 处理器 `FUN_6f3a7400`（tooltip_frame::HANDLER_VA 同值在档）。
pub const HANDLER_VA: u32 = tooltip_frame::HANDLER_VA;

/// CUberToolTipWar3 vtable（R117 Q3「CToolTipWar3」标签勘正＝本址实为派生类）。
pub const UBER_VT: u32 = tooltip_frame::VT;
/// CToolTipWar3 基 vtable。
pub const BASE_VT: u32 = tooltip_frame::BASE_VT;
/// COL/TD 链（RTTI 勘正在档）：uber COL。
pub const UBER_COL: u32 = 0x6fa8_7a24;
/// uber TD（`.?AVCUberToolTipWar3@@`）。
pub const UBER_TD: u32 = 0x6fb8_e288;
/// 普通 tip COL。
pub const TIP_COL: u32 = 0x6fa8_79d4;
/// 普通 tip TD（`.?AVCToolTipWar3@@`）。
pub const TIP_TD: u32 = 0x6fb8_e26c;
/// CUnitTip TD 面（0x6f9949a0）。
pub const UNIT_TIP_TD_NAME: &str = ".?AVCUnitTip@@";
/// TD 名串（RTTI 勘正登记）。
pub const UBER_TD_NAME: &str = ".?AVCUberToolTipWar3@@";
/// TD 名串（基类）。
pub const TIP_TD_NAME: &str = ".?AVCToolTipWar3@@";

/// E8 普查钉：getter 孪生·普通路恰 3 站。
pub const GETTER_NORMAL_E8_SITES: [u32; 3] = [0x6f39_a522, 0x6f3a_c7b4, 0x6f3b_50fe];
/// E8 普查钉：getter 孪生·uber 路恰 3 站。
pub const GETTER_UBER_E8_SITES: [u32; 3] = [0x6f39_a52e, 0x6f3a_c824, 0x6f3b_5047];
/// E8 普查钉：离开体唯一直连站（slot24 体尾跳）。
pub const BUTTON_LEAVE_E8_SITE: u32 = 0x6f3a_290b;
/// E8 普查钉：触发体唯一直连站（slot23 体尾跳）。
pub const BUTTON_TRIGGER_E8_SITE: u32 = 0x6f3a_2284;
/// E8 普查钉：处理器唯一直连站（分发体内）。
pub const HANDLER_E8_SITE: u32 = 0x6f3a_083d;

// ─────────────────────────
// 槽面（CGameUI 三槽）
// ─────────────────────────

/// CGameUI tip 槽面（`+0x1c8` 普通／`+0x1cc` uber／`+0x1d0` 偏好缓存——
/// R347 ①⑥；槽值面不建模，在场旗承载〔tooltip_frame::CGameUIFace 同口径〕）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CGameUITipFace {
    /// `[CGameUI+0x1c8]`（None＝空槽——分配零化承载）。
    pub normal_slot: Option<u32>,
    /// `[CGameUI+0x1cc]`（None＝空槽）。
    pub uber_slot: Option<u32>,
    /// `[CGameUI+0x1d0]`＝偏好 0x2a 缓存（运行期注册表源未接线＝显式输入）。
    pub pref_cache: u32,
}

/// getter 分派结果（FUN_6f3b5010 分支两路）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipKind {
    /// 普通路（FUN_6f399720→FUN_6f34f820→`+0x1c8`）。
    Normal,
    /// uber 路（FUN_6f3997c0→FUN_6f34f8b0→`+0x1cc`）。
    Uber,
}

/// getter 分支（`FUN_6f3b5010` 转录；e0335:158 在档）：`[button+0x1b4]==0 ∧
/// [game+0x1d0]≠0` ⇒ uber；否则普通。`uber_gate`＝按钮 `+0x1b4` 读数、
/// `pref_cache`＝`+0x1d0` 读数。
pub fn getter_branch(uber_gate: u32, pref_cache: u32) -> TipKind {
    if uber_gate == 0 && pref_cache != 0 {
        TipKind::Uber
    } else {
        TipKind::Normal
    }
}

// ─────────────────────────
// 普通惰取（FUN_6f34f820 转录）
// ─────────────────────────

/// 普通惰取 `FUN_6f34f820` 缺席路：`[CGameUI+0x1c8]` 空 ⇒ alloc 0x180B（行
/// 0x18ee）→基 ctor `FUN_6f384770(tip,0,1)` **parent=0**→存槽→返。槽非零
/// （命中路）⇒ `None`——引擎即返既存帧。
///
/// 模型载体注记：返回帧＝[`TipFrame`] 派生形状（union 载体）——基对象无
/// 派生域，渲染3 文本清空、`render3` ctor 锚滤除、utip_flag 恒 0；普通路
/// **零锚站**（无惰取锚），显示门/锚未闭＝沿留①（gaps 登记）。
pub fn lazy_get_normal(face: &mut CGameUITipFace) -> Option<(TipFrame, Vec<&'static str>)> {
    if face.normal_slot.is_some() {
        return None; // 命中路：零 ctor（引擎返既存帧）
    }
    // 基 ctor 面：parent=0（站 0x6f34f87e `FUN_6f384770(tip,0,1)`）、flag=1
    // （子对象 0x160B 在场＝基 ctor 旗参语义在档）。
    let (mut frame, mut ops) = TipFrame::construct(0, 1);
    ops.insert(0, "alloc_0x180B_line_0x18ee");
    ops.insert(1, "base_ctor_FUN_6f384770(tip,0,1)_parent0");
    // 派生域清承载（基对象 0x180 无 +0x180 渲染3／+0x184 prep 旗——union
    // 载体注记；渲染3 文本清空＝空文本不发射）。
    frame.render3 = RenderCell {
        render: crate::game_hud::simple_render::SimpleRender::new(),
        height: 0.0,
        width_measure: 0.0,
        width: 0.0,
    };
    frame.utip_flag = 0;
    frame
        .ctor_anchors
        .retain(|a: &CtorAnchor| a.target != "render3");
    face.normal_slot = Some(1); // [CGameUI+0x1c8]=tip（值面不建模）
    ops.push("store_0x1c8");
    Some((frame, ops))
}

// ─────────────────────────
// 命令按钮离开面（FUN_6f39a510 转录）
// ─────────────────────────

/// 离开面产物（op 序；隐调＝`[tip+0x90]=0`＋vt+0x64 一次——记录面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeaveOp {
    /// 普通槽 getter 取用（簿记 1）。
    GetNormal,
    /// uber 槽 getter 取用（簿记 2）。
    GetUber,
    /// `[tip+0x90]=0`＋`call [vt+0x64]` 隐（tip 槽非零支）。
    HideTip,
    /// `[button+0x188]=0` 簿记清（恒发）。
    ClearBookkeeping,
}

/// 命令按钮离开面 `FUN_6f39a510` 转录：`[button+0x188]` 簿记 0⇒跳／1⇒普通
/// getter／2⇒uber getter／他值⇒仅清簿记；tip 槽非零⇒隐（帧在场时置
/// `show_flag=0`）→簿记清零。返回（op 序，新簿记值）。
pub fn button_tip_leave(
    bookkeeping: u32,
    face: &CGameUITipFace,
    frame: Option<&mut TipFrame>,
) -> (Vec<LeaveOp>, u32) {
    let mut ops = Vec::new();
    let slot = match bookkeeping {
        1 => {
            ops.push(LeaveOp::GetNormal);
            face.normal_slot
        }
        2 => {
            ops.push(LeaveOp::GetUber);
            face.uber_slot
        }
        _ => None, // 他值⇒仅清簿记
    };
    if slot.is_some() {
        ops.push(LeaveOp::HideTip);
        if let Some(tip) = frame {
            tip.show_flag = 0; // [tip+0x90]=0
        }
    }
    ops.push(LeaveOp::ClearBookkeeping);
    (ops, 0)
}

// ─────────────────────────
// war3skins 语料表（R347 ⑨；契约 (b)）
// ─────────────────────────

/// `UI\war3skins.txt` [Default] 节 ToolTip 键全表（11 键；War3Patch.mpq 720
/// 行 43,953B 覆盖序生效档直转录——探针 EXPECTED_DEFAULT 同源）。
pub const WAR3SKINS_DEFAULT: [(&str, &str); 11] = [
    (
        "OccupBackdrop",
        "UI\\Widgets\\Console\\Human\\infocard-heroattributes-int.blp",
    ),
    (
        "OccupBackground",
        "UI\\Widgets\\ToolTips\\Human\\human-tooltip-background.blp",
    ),
    (
        "OccupBorder",
        "UI\\Widgets\\ToolTips\\Human\\human-tooltip-border.blp",
    ),
    (
        "ToolTipBackground",
        "UI\\Widgets\\ToolTips\\Human\\human-tooltip-background.blp",
    ),
    (
        "ToolTipBorder",
        "UI\\Widgets\\ToolTips\\Human\\human-tooltip-border.blp",
    ),
    (
        "ToolTipGoldIcon",
        "UI\\Widgets\\ToolTips\\Human\\ToolTipGoldIcon.blp",
    ),
    (
        "ToolTipLumberIcon",
        "UI\\Widgets\\ToolTips\\Human\\ToolTipLumberIcon.blp",
    ),
    (
        "ToolTipStonesIcon",
        "UI\\Widgets\\ToolTips\\Human\\ToolTipStonesIcon.blp",
    ),
    (
        "ToolTipManaIcon",
        "UI\\Widgets\\ToolTips\\Human\\ToolTipManaIcon.blp",
    ),
    (
        "ToolTipSupplyIcon",
        "UI\\Widgets\\ToolTips\\Human\\ToolTipSupplyIcon.blp",
    ),
    (
        "UnitTipBackground",
        "UI\\Widgets\\ToolTips\\Human\\human-tooltip-background2.blp",
    ),
];

/// 语料键名（覆盖序生效集＝War3Patch 11 键；war3.mpq 旧版 7 键子集缺
/// OccupBackdrop/OccupBackground/OccupBorder/UnitTipBackground——被覆盖）。
pub const WAR3SKINS_COVERING_MPQ: &str = "War3Patch.mpq";
/// 旧版档（覆盖序低位）。
pub const WAR3SKINS_LEGACY_MPQ: &str = "war3.mpq";

/// 名→纹理路径（[Default] 11 键全表直查；miss⇒None＝quad 抑制如实）。
pub fn skin_texture_path(name: &str) -> Option<&'static str> {
    WAR3SKINS_DEFAULT
        .iter()
        .find(|(k, _)| *k == name)
        .map(|(_, v)| *v)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// getter 分支四向量（S7 站序：cmp [esi+0x1b4]/cmp [eax+0x1d0]）。
    #[test]
    fn getter_branch_vectors() {
        assert_eq!(getter_branch(0, 1), TipKind::Uber);
        assert_eq!(getter_branch(0, 0), TipKind::Normal);
        assert_eq!(getter_branch(1, 1), TipKind::Normal);
        assert_eq!(getter_branch(1, 0), TipKind::Normal);
    }

    /// 普通惰取：槽空建帧＋槽置位＋零锚＋派生域清承载；槽非零 None。
    #[test]
    fn lazy_get_normal_creates_and_stores() {
        let mut face = CGameUITipFace::default();
        assert!(face.normal_slot.is_none());
        let (frame, ops) = lazy_get_normal(&mut face).expect("缺席路建帧");
        assert_eq!(face.normal_slot, Some(1));
        assert_eq!(ops[0], "alloc_0x180B_line_0x18ee");
        assert_eq!(ops[1], "base_ctor_FUN_6f384770(tip,0,1)_parent0");
        assert_eq!(*ops.last().expect("存站在尾"), "store_0x1c8");
        // 零锚站：无惰取锚（LAZY_ANCHOR 对应站不存在＝体 E8 恰二）。
        assert!(
            !frame
                .ctor_anchors
                .iter()
                .any(|a| a.target == "tip" && a.rel == "cgameui_0x428"),
            "普通路零锚站"
        );
        // 命中路：再取 None。
        assert!(lazy_get_normal(&mut face).is_none());
    }

    /// 离开面：簿记 1/2 分派 getter 槽；tip 槽非零＋帧在场⇒show_flag=0；
    /// 簿记恒清零。
    #[test]
    fn button_tip_leave_vectors() {
        let face = CGameUITipFace {
            normal_slot: Some(1),
            uber_slot: Some(1),
            pref_cache: 1,
        };
        // 帧在场支：独立 face 建（惰取门＝槽空）。
        let mut fresh = CGameUITipFace::default();
        let (mut frame, _) = lazy_get_normal(&mut fresh).expect("帧在场");
        frame.show_flag = 1;
        let (ops, bk) = button_tip_leave(1, &face, Some(&mut frame));
        assert!(ops.contains(&LeaveOp::GetNormal));
        assert!(ops.contains(&LeaveOp::HideTip));
        assert!(ops.contains(&LeaveOp::ClearBookkeeping));
        assert_eq!(bk, 0);
        // 簿记 2→uber 槽（槽非零 ⇒ 隐 op；帧 None＝记录面 only）。
        let (ops2, _) = button_tip_leave(2, &face, None);
        assert!(ops2.contains(&LeaveOp::GetUber));
        assert!(ops2.contains(&LeaveOp::HideTip));
        // 他值：仅清簿记，无 getter 无隐。
        let (ops3, _) = button_tip_leave(7, &face, None);
        assert!(!ops3
            .iter()
            .any(|o| matches!(o, LeaveOp::GetNormal | LeaveOp::GetUber | LeaveOp::HideTip)));
        assert!(ops3.contains(&LeaveOp::ClearBookkeeping));
    }

    /// 语料表：11 键逐一命中＋路径钉值抽查。
    #[test]
    fn war3skins_table_lookup() {
        assert_eq!(WAR3SKINS_DEFAULT.len(), 11);
        for (key, path) in WAR3SKINS_DEFAULT {
            assert_eq!(skin_texture_path(key), Some(path), "键 {key} 自查");
        }
        assert_eq!(
            skin_texture_path("ToolTipBackground"),
            Some("UI\\Widgets\\ToolTips\\Human\\human-tooltip-background.blp")
        );
        assert_eq!(
            skin_texture_path("UnitTipBackground"),
            Some("UI\\Widgets\\ToolTips\\Human\\human-tooltip-background2.blp")
        );
        assert_eq!(skin_texture_path("NoSuchKey"), None);
    }
}
