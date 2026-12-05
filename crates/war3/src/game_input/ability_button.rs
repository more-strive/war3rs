//! 能力按钮事件臂与派发合同（E-0335 INPUT-EV2 增补 Q1 消费；纯核——基座
//! CAbilityButton 基类语义＋键表走查派发＋刷新侧链锚；92 派生类覆写体不
//! 在本刀，沿留）。
//!
//! # 证据链（INPUT-EV2 Q1；摘要 A/B 节 58 断言背书）
//!
//! - **基座=92 个能力派生类公共基**：vt=0x6f997a60（210 槽，slot3=
//!   0x6f4065e0）；`.text` 恰 92 个 `C7 06 [esi],vt` 基写站（派生 ctor 内联）。
//! - **事件臂合同（slot3=this=按钮；event）**：`ebx=[event+8]`→与
//!   **[vt+0x308]()（主键取值器）**对拍，命中→`call [vt+0x330]`；否则与
//!   **[vt+0x318]()（次键取值器）**对拍（哨兵 [0x6fa4a5d8]=0xd0142＝无次键），
//!   命中→`call [vt+0x334]`；他态返 0。基实现：+0x308/+0x318＝常量哨兵返回
//!   （真字节 A1 d8a5a46f C3，uc_emu32 G1/G2 过）；+0x330/+0x334＝转发
//!   [vt+0x338]=0x6f40a510（按下）／[vt+0x33c]=0x6f41d170（释放）。
//! - **按下/释放双态锁存**：`[this+0x20]&0x80`——按下臂置位→尾转 `[vt+0x340]`
//!   （基=thunk，派生覆写＝逐能力动作·沿留）；释放臂清位→`[vt+0x344]`；
//!   次键存在（+0x318≠哨兵）时 `[vt+0x1b8]()`→0x6f471d50(unit,obj)；尾
//!   `call 0x6f3e4860(this)` 刷新。宿主单位=[this+0x30]，空则 0x6f038ae0 补取。
//! - **禁用支直发链**（按下基体内；门＝[unit+0x5c]&0x100000 ∨ [unit+0x54]>0
//!   ∨ &0x200000）：`unit->vt+0xec(0,1,1)`（owner 槽）→**COrderImm_Ctor@
//!   0x6f673200(getter()，edx=owner)**→**0x6f674540(unit; order)** 提交
//!   （E-0310 事实五构造体同源）。
//! - **派发合同定谳**：键表走查体 0x6f056340（slot5 链 0x6f056300→0x6f056340）
//!   匹配节点（[node+4]==key）后**写 [事件+8]=节点+0xc（注册码）再
//!   `call [节点 vt+0xc]`＝slot3（ecx=事件）**——事件臂对拍对象＝注册码；
//!   主/次取值器区分按钮注册的双码；失效节点（[node+8]==0）摘链＋TRefCnt
//!   释放＋全局表 0x6fbb8784 移除。
//! - **刷新侧链**：`call [vt+0x308]` 结果→edx 站 0x6f3d7c10→0x6f358b10（壳：
//!   CGameUI_Accessor 门）→0x6f34ed40：本机槽 FUN_6f1c3330→可选门
//!   FUN_6f272c50＋可见门 0x6f66e710→FindButton@0x6f398950（bar=[game+0x3c8]；
//!   未命中则信息条侧 0x6f3989b0）→0x6f3afe40(rec,0)＝按钮重绘。
//! - **键事件布局**：CButtonFrame 槽3=0x6f0aac60——code=[e+8]∈{0x40060064,
//!   0x40090069}、键值=[e+0x10]（锚单一源=[`super::layout_anchors`]）。
//!
//! # 边界（未证不实现，沿留）
//!
//! - 92 派生类各自的 +0x340/+0x344 覆写体（逐能力动作语义）与「UI 点击命令
//!   按钮帧→构造触发码事件注入」的注入站——不建模，取值器读数=显式输入。
//! - 键表走查对失效节点后是否继续走查未逐句（摘链语义已证）——模型按「首个
//!   同键节点定谳」承载，域边界注记。
//! - 热键字符→按钮触发码换算站与聊天互斥门写方未定位（E-0335 沿留③）。

use super::layout_anchors::{
    ABILITY_SENTINEL, CABILITYBUTTON_VT, CABILITY_SLOT3_EVENT_ARM, FN_FIND_BUTTON,
    FN_FIND_BUTTON_INFOBAR,
};

// ─────────────────────────
// 派发与直发链锚
// ─────────────────────────

/// 键表走查体（0x6f056340；slot5 链 0x6f056300→本体）。
pub const FN_KEY_TABLE_WALK: u32 = 0x6f05_6340;
/// 走查匹配站（0x6f056446：`ecx=事件; eax=[node+0xc]; [事件+8]=eax`）。
pub const WALK_MATCH_SITE: u32 = 0x6f05_6446;
/// 走查尾 call 站（0x6f056454：`call [node_vt+0xc]`＝slot3）。
pub const WALK_CALL_SITE: u32 = 0x6f05_6454;
/// 失效节点移除的键表全局（0x6fbb8784）。
pub const KEY_TABLE_GLOBAL: u32 = 0x6fbb_8784;
/// COrderImm 构造体（0x6f673200；E-0310 事实五同源）。
pub const CORDER_IMM_CTOR: u32 = 0x6f67_3200;
/// 订单直发提交（0x6f674540(unit; order)）。
pub const FN_SUBMIT_ORDER: u32 = 0x6f67_4540;
/// 按下基体（0x6f40a510）与释放基体（0x6f41d170）。
pub const FN_PRESS_BODY: u32 = 0x6f40_a510;
pub const FN_RELEASE_BODY: u32 = 0x6f41_d170;
/// 次键存在时的单位调用（0x6f471d50(unit,obj)）。
pub const FN_SECONDARY_UNIT_CALL: u32 = 0x6f47_1d50;
/// 尾刷新（0x6f3e4860(this)）。
pub const FN_REFRESH_TAIL: u32 = 0x6f3e_4860;
/// 宿主单位空补取（0x6f038ae0）。
pub const FN_DEFAULT_UNIT_FETCH: u32 = 0x6f03_8ae0;

/// 按钮域偏移（raw 字面）。
pub mod button_layout {
    /// `[this+0x20]`＝双态锁存位域（0x80 位）。
    pub const STATE_OFF: u32 = 0x20;
    /// 锁存位掩码。
    pub const LATCH_BIT: u32 = 0x80;
    /// `[this+0x30]`＝宿主单位。
    pub const UNIT_OFF: u32 = 0x30;
    /// 单位域：`[unit+0x54]`（>0 直发门支二）。
    pub const UNIT_54_OFF: u32 = 0x54;
    /// 单位域：`[unit+0x5c]`（位 0x100000/0x200000 直发门支一/三）。
    pub const UNIT_5C_OFF: u32 = 0x5c;
    /// owner 虚槽（unit vt+0xec(0,1,1)）。
    pub const OWNER_SLOT_OFF: u32 = 0xec;
    /// 次键单位调用虚槽（[vt+0x1b8]()）。
    pub const SECONDARY_CALL_SLOT_OFF: u32 = 0x1b8;
    /// 按钮事件码域/键值域（[事件+8]/[事件+0x10]，layout_anchors 单一源）。
    pub const EVT_CODE_OFF: u32 = super::super::layout_anchors::KEY_EVT_CODE_OFF;
    pub const EVT_VALUE_OFF: u32 = super::super::layout_anchors::KEY_EVT_VALUE_OFF;
}

// ─────────────────────────
// 事件臂纯核
// ─────────────────────────

/// 事件臂输入（虚取值器读数＝调用方显式承载：派生类覆写为运行期值，基类=
/// 哨兵常量；布局锚引用 [`ABILITY_SENTINEL`] 单一源）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AbilityArmInputs {
    /// `[vt+0x308]()` 主键取值器读数（未注册=哨兵 0xd0142）。
    pub primary_key: u32,
    /// `[vt+0x318]()` 次键取值器读数（==哨兵＝无次键）。
    pub secondary_key: u32,
    /// `[this+0x20]` 状态位（0x80=按住锁存）。
    pub state: u32,
}

impl Default for AbilityArmInputs {
    fn default() -> Self {
        AbilityArmInputs {
            primary_key: ABILITY_SENTINEL,
            secondary_key: ABILITY_SENTINEL,
            state: 0,
        }
    }
}

/// 事件臂裁决（slot3 合同三态＋锁存翻转＋尾转槽记录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbilityArmOutcome {
    /// 主键命中（[事件+8]==primary）→[vt+0x330]→按下/释放基体。
    Primary {
        /// 按下支（锁存位翻转为 1）。
        pressed: bool,
        /// 锁存翻转后的状态位。
        state_after: u32,
        /// 尾转槽偏移（按下=+0x340 / 释放=+0x344）。
        tail_slot: u32,
    },
    /// 次键命中（primary 未中 ∧ secondary≠哨兵 ∧ [事件+8]==secondary）→
    /// [vt+0x334]；次键存在时另有 [vt+0x1b8]() 单位调用边。
    Secondary {
        pressed: bool,
        state_after: u32,
        tail_slot: u32,
        /// [vt+0x1b8] 单位调用边（次键存在即真）。
        unit_call: bool,
    },
    /// 他态（双取值器皆未中）＝返 0。
    NoMatch,
}

/// 事件臂合同（slot3=0x6f4065e0 逐句转录；`evt_key`=[事件+8]）。
pub fn handle_event(evt_key: u32, inp: &mut AbilityArmInputs) -> AbilityArmOutcome {
    let (matched_secondary, key) = if inp.primary_key != ABILITY_SENTINEL
        && inp.primary_key != 0
        && evt_key == inp.primary_key
    {
        (false, inp.primary_key)
    } else if inp.secondary_key != ABILITY_SENTINEL && evt_key == inp.secondary_key {
        (true, inp.secondary_key)
    } else {
        return AbilityArmOutcome::NoMatch;
    };
    let _ = key;
    let pressed = inp.state & button_layout::LATCH_BIT == 0;
    inp.state = if pressed {
        inp.state | button_layout::LATCH_BIT
    } else {
        inp.state & !button_layout::LATCH_BIT
    };
    let tail_slot = if pressed { 0x340 } else { 0x344 };
    if matched_secondary {
        AbilityArmOutcome::Secondary {
            pressed,
            state_after: inp.state,
            tail_slot,
            unit_call: true,
        }
    } else {
        AbilityArmOutcome::Primary {
            pressed,
            state_after: inp.state,
            tail_slot,
        }
    }
}

/// 禁用支直发门读数（按下基体 0x6f40a510 内的门段）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DisabledDirectFireReadings {
    /// `[unit+0x5c]` 位域（0x100000/0x200000）。
    pub unit_flags_5c: u32,
    /// `[unit+0x54]`（>0 门支二）。
    pub unit_54: u32,
}

impl DisabledDirectFireReadings {
    /// 直发门：`[unit+0x5c]&0x100000 ∨ [unit+0x54]>0 ∨ [unit+0x5c]&0x200000`。
    pub fn gate_open(&self) -> bool {
        self.unit_flags_5c & 0x100_000 != 0
            || self.unit_54 > 0
            || self.unit_flags_5c & 0x200_000 != 0
    }
}

/// 直发链形状账（门过→owner 虚调→COrderImm 构造→提交；owner=调用方显式
/// 读数——`unit->vt+0xec(0,1,1)` 虚调用不冒充）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DirectFireRecord {
    pub owner: u32,
    /// 构造实参一＝取值器读数（[vt+0x308]/[vt+0x318] 命中臂值）。
    pub order_key: u32,
    pub ctor: u32,
    pub submit: u32,
}

impl DirectFireRecord {
    pub fn build(owner: u32, order_key: u32) -> Self {
        DirectFireRecord {
            owner,
            order_key,
            ctor: CORDER_IMM_CTOR,
            submit: FN_SUBMIT_ORDER,
        }
    }
}

// ─────────────────────────
// 键表走查派发核
// ─────────────────────────

/// 键表节点快照（走查域=调用方供给；raw 节点域偏移 +4/+8/+0xc）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyTableNode {
    /// `[node+4]`＝注册键。
    pub key: u32,
    /// `[node+8]` 活性（0=失效节点→摘链支）。
    pub alive: bool,
    /// `[node+0xc]`＝注册码（命中→写 [事件+8]）。
    pub reg_code: u32,
    /// 节点 vt（命中→call [vt+0xc]=slot3）。
    pub vt: Option<u32>,
}

/// 走查结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WalkStep {
    /// 命中活性节点：注册码写 [事件+8]、call slot3。
    Hit { reg_code: u32, slot3_called: bool },
    /// 命中失效节点：摘链＋TRefCnt 释放＋全局表 0x6fbb8784 移除。
    Unlinked,
    /// 无同键节点。
    Miss,
}

/// 键表走查（0x6f056340 合同转录：首个 [node+4]==key 节点定谳；活性→Hit、
/// 失效→Unlinked、无→Miss。失效节点后是否继续走查未逐句——域边界见模块头）。
pub fn dispatch_walk(nodes: &[KeyTableNode], key: u32) -> WalkStep {
    for n in nodes {
        if n.key == key {
            return if n.alive {
                WalkStep::Hit {
                    reg_code: n.reg_code,
                    slot3_called: n.vt.is_some(),
                }
            } else {
                WalkStep::Unlinked
            };
        }
    }
    WalkStep::Miss
}

// ─────────────────────────
// 刷新侧链
// ─────────────────────────

/// 刷新链形状账（[vt+0x308] 结果→edx 站→壳→主链五站→FindButton→重绘）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefreshRecord {
    /// FindButton 命中的按钮记录（rec；未命中=None→信息条侧回落边）。
    pub found_rec: Option<u32>,
    /// 是否走了信息条回落（0x6f3989b0）。
    pub infobar_fallback: bool,
    pub find_button: u32,
    pub repaint: u32,
}

/// 刷新侧链（门读数=调用方显式承载：本机槽可选/可见门与 bar 域读数；
/// `bar`=[game+0x3c8] 读数（None=门关即整链不触发）。查找域=`candidates`
/// （按钮记录表 bar+0x160 域的显式投影）。
pub fn refresh_side(bar: Option<u32>, candidates: &[u32], wanted: u32) -> Option<RefreshRecord> {
    let bar = bar?;
    let _ = bar;
    // 可选门/可见门=宿主读数（ FUN_6f272c50/0x6f66e710 调用域未闭——调用方
    // 过门后才进本面，此处不复制门判定）。
    let found = candidates.iter().find(|&&r| r == wanted).copied();
    Some(RefreshRecord {
        found_rec: found,
        infobar_fallback: found.is_none(),
        find_button: FN_FIND_BUTTON,
        repaint: super::layout_anchors::FN_BUTTON_REPAINT,
    })
}

/// FindButton 信息条回落体锚（0x6f3989b0；layout_anchors 单一源再导出）。
pub const FN_INFOBAR_FALLBACK: u32 = FN_FIND_BUTTON_INFOBAR;
/// CAbilityButton vt 锚（layout_anchors 单一源再导出——行为模块零复制）。
pub const VT: u32 = CABILITYBUTTON_VT;
/// slot3 事件臂锚。
pub const SLOT3: u32 = CABILITY_SLOT3_EVENT_ARM;

#[cfg(test)]
mod tests {
    use super::*;

    /// 事件臂合同：主键命中→Primary；次键命中→Secondary+单位调用边；
    /// 双未中→NoMatch；锁存位两向翻转。
    #[test]
    fn event_arm_contract() {
        // 主键命中。
        let mut inp = AbilityArmInputs {
            primary_key: 0x11,
            secondary_key: 0x22,
            state: 0,
        };
        match handle_event(0x11, &mut inp) {
            AbilityArmOutcome::Primary {
                pressed,
                state_after,
                tail_slot,
            } => {
                assert!(pressed);
                assert_eq!(state_after, button_layout::LATCH_BIT);
                assert_eq!(tail_slot, 0x340);
            }
            other => panic!("意外 {other:?}"),
        }
        // 再喂同键=释放支（清位→尾转 +0x344）。
        match handle_event(0x11, &mut inp) {
            AbilityArmOutcome::Primary {
                pressed,
                state_after,
                tail_slot,
            } => {
                assert!(!pressed);
                assert_eq!(state_after, 0);
                assert_eq!(tail_slot, 0x344);
            }
            other => panic!("意外 {other:?}"),
        }
        // 主键未中+次键在册且命中→Secondary+单位调用。
        let mut inp2 = AbilityArmInputs {
            primary_key: 0x33,
            secondary_key: 0x44,
            state: 0,
        };
        match handle_event(0x44, &mut inp2) {
            AbilityArmOutcome::Secondary {
                pressed,
                unit_call,
                tail_slot,
                ..
            } => {
                assert!(pressed);
                assert!(unit_call);
                assert_eq!(tail_slot, 0x340);
            }
            other => panic!("意外 {other:?}"),
        }
        // 次键=哨兵（无次键）→NoMatch。
        let mut inp3 = AbilityArmInputs {
            primary_key: 0x33,
            secondary_key: ABILITY_SENTINEL,
            state: 0,
        };
        assert_eq!(handle_event(0x44, &mut inp3), AbilityArmOutcome::NoMatch);
        // 双未中。
        assert_eq!(handle_event(0x55, &mut inp3), AbilityArmOutcome::NoMatch);
        // 基类读数（双哨兵）恒 NoMatch。
        let mut base = AbilityArmInputs::default();
        assert_eq!(handle_event(0xd0142, &mut base), AbilityArmOutcome::NoMatch);
    }

    /// 禁用支直发门真值表（三支或）。
    #[test]
    fn disabled_direct_fire_gate_truth_table() {
        let r = DisabledDirectFireReadings::default();
        assert!(!r.gate_open());
        assert!(DisabledDirectFireReadings {
            unit_flags_5c: 0x100_000,
            unit_54: 0
        }
        .gate_open());
        assert!(DisabledDirectFireReadings {
            unit_flags_5c: 0,
            unit_54: 1
        }
        .gate_open());
        assert!(DisabledDirectFireReadings {
            unit_flags_5c: 0x200_000,
            unit_54: 0
        }
        .gate_open());
        // 位不在门集内不开。
        assert!(!DisabledDirectFireReadings {
            unit_flags_5c: 0x1,
            unit_54: 0
        }
        .gate_open());
        // 直发链形状账。
        let rec = DirectFireRecord::build(7, 0x11);
        assert_eq!(rec.ctor, CORDER_IMM_CTOR);
        assert_eq!(rec.submit, FN_SUBMIT_ORDER);
    }

    /// 键表走查：命中写注册码/失效摘链/无键 Miss。
    #[test]
    fn dispatch_walk_contract() {
        let nodes = [
            KeyTableNode {
                key: 0x10,
                alive: true,
                reg_code: 0xa0010,
                vt: Some(0xf00),
            },
            KeyTableNode {
                key: 0x12,
                alive: false,
                reg_code: 0xa0012,
                vt: None,
            },
        ];
        match dispatch_walk(&nodes, 0x10) {
            WalkStep::Hit {
                reg_code,
                slot3_called,
            } => {
                assert_eq!(reg_code, 0xa0010);
                assert!(slot3_called);
            }
            other => panic!("意外 {other:?}"),
        }
        assert_eq!(dispatch_walk(&nodes, 0x12), WalkStep::Unlinked);
        assert_eq!(dispatch_walk(&nodes, 0x11), WalkStep::Miss);
    }

    /// 刷新侧链：命中重绘/未命中信息条回落/bar 空整链不触发。
    #[test]
    fn refresh_side_chain() {
        let rec = refresh_side(Some(0x3c80), &[1, 2], 2).expect("bar 在");
        assert_eq!(rec.found_rec, Some(2));
        assert!(!rec.infobar_fallback);
        assert_eq!(
            rec.repaint,
            crate::game_input::layout_anchors::FN_BUTTON_REPAINT
        );
        let miss = refresh_side(Some(0x3c80), &[1], 9).expect("bar 在");
        assert!(miss.infobar_fallback);
        assert_eq!(miss.find_button, FN_FIND_BUTTON);
        assert!(refresh_side(None, &[1], 1).is_none());
    }

    /// 锚单一源交叉（本模块零复制 VA 常量——全部引 layout_anchors 或本地
    /// 新锚；本地新锚与他类不混淆）。
    #[test]
    fn anchors_single_source() {
        assert_eq!(VT, CABILITYBUTTON_VT);
        assert_eq!(SLOT3, CABILITY_SLOT3_EVENT_ARM);
        assert_eq!(FN_INFOBAR_FALLBACK, FN_FIND_BUTTON_INFOBAR);
        assert_ne!(FN_KEY_TABLE_WALK, super::super::modes::FN_MODE_BASE_CTOR);
        // 布局域偏移自洽。
        assert_eq!(button_layout::STATE_OFF, 0x20);
        assert_eq!(button_layout::LATCH_BIT, 0x80);
        assert_eq!(button_layout::EVT_CODE_OFF, 0x8);
        assert_eq!(button_layout::EVT_VALUE_OFF, 0x10);
    }
}
