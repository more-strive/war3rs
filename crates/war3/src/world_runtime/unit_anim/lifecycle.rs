//! 生命周期四站的消息驱动与出生→站立两路（E-0336 事实⑤⑥；UANIM-3 消费——2026-12-06，对局线）。
//!
//! 证据契约（摘要 E1–E5／F1–F2／I3–I5；附录 U2／U2B／U6／U6B／U7 执行读数）：
//! - **消息分派体 `FUN_6f672d60`＝CUnit 槽 +0xc**：`[msg+8]` 消息 id → 直接比较链 7 个 id（0xD0145／0xD0005／
//!   0xD0006／0xD000E／0x80264／0x80265／0xD0004）各有处理器；`id−0xD0146 ≤ 0x8e` ⇒ 选择子表 `0x6f67304c`（0x8f 项）×
//!   跳转表 `0x6f672fe8`（25 桩）——其中 24 个 id 有 case；其余走默认桩 `0x6f672fe1`（`xor eax,eax; ret 4`）。
//!   每个 case＝`mov ecx,esi; call 处理器; mov eax,1; ret 4`——**有 case 即返 1**（与处理器返回值无关）。
//! - **死亡＝消息 0xD0155→`FUN_6f67e7b0`**：入口无状态守卫；`+0x8c(1,0,1)` 后清 `[unit+0x5c]` bit0（站 0x6f67e80d）。
//! - **腐朽＝消息 0xD0158→`FUN_6f67e8c0`**：守卫 `[unit+0x5c]&0x200`——清 bit0、加 'flesh'(0x1b)、`+0x8c(2,0,0)`、
//!   置 `[unit+0x5c]|=0x400`。无 flesh 位 ⇒ 整体跳过。
//! - **flesh 撤＝消息 0xD0159→`FUN_6f67e9d0`**：同守卫——清 bit0、撤 'flesh'、`+0x8c(2,0,0)`、清 0x400 置 0x800。
//! - **消散＝消息 0xD015B→`FUN_6f67eb90`**：入口清 bit0、`+0x8c(3,0,1)`。
//! - **发送方 `FUN_6f65ab50`＝死亡转移体**：守卫 `[unit+0x5c]&0xc00`（已衰／已散）即跳过；其后为条件树（本面只落守卫读数）。
//! - **出生→站立 `FUN_6f66b7b0(单位, arg0, arg1, arg2)`**：arg1≠0 ⇒ `+0x8c(0,0x200,1)` 取返回时长；
//!   **时长 ≠0.0f（含 NaN）⇒ `+0x90(4,0,1)`；==0.0f ⇒ `+0x8c(4,0x200,1)`**（`ucomiss 0.0f` 的 lahf 习语＝
//!   「不等」→跳 +0x90）。
//!
//! 边界（如实，未证处不外推）：处理器站内的非动画旁效（死亡站的 vt[+0xe0] 快照／vt[+0x1b8] 态拷入、腐朽站的计时域
//! 与 `FUN_6f186fc0`／`FUN_6f186fa0`、消散站的召唤计时簿记）、出生体的 `FUN_6f64be00` 标签预处理／arg2≠0 的
//! `FUN_6f65a0f0`／尾段 `FUN_6f32ff90`·`FUN_6f650b10`、有 case 而处理器体未入产品的消息、发送方的条件树——均不建模。

use super::engine::{
    tag_add, tag_remove, FLAG_5C_READY_0X200, TAG_BIRTH, TAG_DEATH, TAG_DECAY, TAG_DISSIPATE,
    TAG_FLESH, TAG_STAND,
};
use super::media::UnitMedia;
use super::ring::FLAG_RESTORE_0X200;
use super::switch::ordered_equal;
use super::UnitAnim;

/// 消息：死亡。
pub const MSG_DEATH: u32 = 0xd0155;
/// 消息：腐朽（加 flesh）。
pub const MSG_DECAY_FLESH: u32 = 0xd0158;
/// 消息：腐朽（撤 flesh）。
pub const MSG_DECAY_BONE: u32 = 0xd0159;
/// 消息：消散。
pub const MSG_DISSIPATE: u32 = 0xd015b;

/// 消息分派体（CUnit 槽 +0xc）。
pub const FN_MESSAGE_DISPATCH: u32 = 0x6f672_d60;
/// 选择子表。
pub const SELECTOR_TABLE_VA: u32 = 0x6f673_04c;
/// 跳转表。
pub const JUMP_TABLE_VA: u32 = 0x6f672_fe8;
/// 跳转表桩数。
pub const JUMP_TABLE_LEN: u32 = 25;
/// 默认桩（`xor eax,eax; pop esi; pop ebp; ret 4`）。
pub const DISPATCH_DEFAULT: u32 = 0x6f672_fe1;
/// 范围支入口（`sub eax, 0xd0146`）。
pub const RANGE_BRANCH_VA: u32 = 0x6f672_e23;
/// 范围首 id。
pub const RANGE_FIRST_ID: u32 = 0xd0146;
/// 范围长（`idx ≤ 0x8e`）。
pub const RANGE_LEN: u32 = 0x8f;

/// 范围内有 case 的消息 id（选择子表×跳转表机械导出；升序）。
pub const RANGE_HANDLED_MESSAGE_IDS: [u32; 24] = [
    0xd0146, 0xd0147, 0xd0148, 0xd014c, 0xd0153, 0xd0154, 0xd0155, 0xd0156, 0xd0157, 0xd0158,
    0xd0159, 0xd015a, 0xd015b, 0xd015c, 0xd015d, 0xd015e, 0xd0162, 0xd0164, 0xd019d, 0xd019f,
    0xd01a1, 0xd01a4, 0xd01b3, 0xd01d4,
];

/// 直接比较链的消息 id（升序）。
pub const DIRECT_MESSAGE_IDS: [u32; 7] = [
    0x80264, 0x80265, 0xd0004, 0xd0005, 0xd0006, 0xd000e, 0xd0145,
];

/// 死亡处理器。
pub const FN_HANDLER_DEATH: u32 = 0x6f67e7b0;
/// 腐朽（加 flesh）处理器。
pub const FN_HANDLER_DECAY_FLESH: u32 = 0x6f67e8c0;
/// 腐朽（撤 flesh）处理器。
pub const FN_HANDLER_DECAY_BONE: u32 = 0x6f67e9d0;
/// 消散处理器。
pub const FN_HANDLER_DISSIPATE: u32 = 0x6f67eb90;
/// 出生→站立切换体。
pub const FN_BIRTH_STAND: u32 = 0x6f66b7b0;
/// 死亡转移体（发送方）。
pub const FN_DEATH_TRANSITION: u32 = 0x6f65a_b50;
/// 单位旗置位体 `FUN_6f6a1250`（经 CUnit vt+0x80 置精灵旗 0x4000000；④）——只锚地址。
pub const FN_UNIT_FLAG_SET_BODY: u32 = 0x6f6a_1250;

/// `[unit+0x5c]` bit0：活体位（四站处理器皆清）。
pub const FLAG_5C_LIVE_BIT0: u32 = 0x1;
/// `[unit+0x5c]` bit10：衰朽中（腐朽站置、骨站清）。
pub const FLAG_5C_DECAYING_0X400: u32 = 0x400;
/// `[unit+0x5c]` bit11：已腐朽（骨站置）。
pub const FLAG_5C_DECAYED_0X800: u32 = 0x800;
/// 死亡转移体守卫掩码：已衰／已散即跳过。
pub const DEATH_TRANSITION_SKIP_MASK_0XC00: u32 = 0xc00;

/// 生命周期四站。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LifecycleStation {
    Death,
    DecayFlesh,
    DecayBone,
    Dissipate,
}

impl LifecycleStation {
    pub const ALL: [LifecycleStation; 4] = [
        LifecycleStation::Death,
        LifecycleStation::DecayFlesh,
        LifecycleStation::DecayBone,
        LifecycleStation::Dissipate,
    ];

    /// 触发消息 id。
    pub const fn message_id(self) -> u32 {
        match self {
            LifecycleStation::Death => MSG_DEATH,
            LifecycleStation::DecayFlesh => MSG_DECAY_FLESH,
            LifecycleStation::DecayBone => MSG_DECAY_BONE,
            LifecycleStation::Dissipate => MSG_DISSIPATE,
        }
    }

    /// 处理器入口。
    pub const fn handler(self) -> u32 {
        match self {
            LifecycleStation::Death => FN_HANDLER_DEATH,
            LifecycleStation::DecayFlesh => FN_HANDLER_DECAY_FLESH,
            LifecycleStation::DecayBone => FN_HANDLER_DECAY_BONE,
            LifecycleStation::Dissipate => FN_HANDLER_DISSIPATE,
        }
    }
}

/// 一次消息投递的分派结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageOutcome {
    /// 落到本面建模的生命周期站。
    Station(LifecycleStation),
    /// 有 case／在直接比较链上（分派体返 1），但处理器体未入产品——只回报。
    NotModelled { id: u32 },
    /// 无 case：分派体走默认桩（返 0）。
    Unhandled(u32),
}

impl MessageOutcome {
    /// 分派体返回值：有 case／直接链 ⇒ 1、默认桩 ⇒ 0。
    pub fn handled(self) -> bool {
        !matches!(self, MessageOutcome::Unhandled(_))
    }
}

/// 出生→站立第二站的两路。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BirthSecondRoute {
    /// 时长 ≠0.0f（含 NaN）⇒ 槽 `+0x90`：`(4,0,1)`。
    ViaSlot90,
    /// 时长 ==0.0f ⇒ 槽 `+0x8c`：`(4,0x200,1)`。
    ViaSlot8c,
}

/// 出生→站立第二站的选路（`FUN_6f66b7b0`：返回时长与 0.0f 的 lahf 习语——有序相等走 +0x8c，否则 +0x90）。
pub fn birth_second_route(duration: f32) -> BirthSecondRoute {
    if ordered_equal(duration, 0.0) {
        BirthSecondRoute::ViaSlot8c
    } else {
        BirthSecondRoute::ViaSlot90
    }
}

/// 死亡转移体 `FUN_6f65ab50` 的守卫：`[unit+0x5c]&0xc00` 已衰／已散 ⇒ 跳过（其后条件树不在本面）。
pub const fn death_transition_skipped(flags_5c: u32) -> bool {
    flags_5c & DEATH_TRANSITION_SKIP_MASK_0XC00 != 0
}

impl UnitAnim {
    /// 消息分派体 `FUN_6f672d60(单位, 消息)`：`id`＝`[msg+8]`；`flags_5c`＝`[unit+0x5c]`（调用方持有，处理器内写回）。
    pub fn post_message(
        &mut self,
        media: &UnitMedia,
        id: u32,
        flags_5c: &mut u32,
    ) -> MessageOutcome {
        if DIRECT_MESSAGE_IDS.contains(&id) {
            return MessageOutcome::NotModelled { id };
        }
        // 范围支的选择子表只有 24 个 id 有 case（其余落缺省桩、不进处理器）；四站之外的已路由 id 的处理器不在本面。
        if !RANGE_HANDLED_MESSAGE_IDS.contains(&id) {
            return MessageOutcome::Unhandled(id);
        }
        match id {
            MSG_DEATH => {
                // 死亡站：+0x8c(1,0,1) 后清 bit0（无守卫）。
                self.slot_8c(media, TAG_DEATH, 0, 1);
                *flags_5c &= !FLAG_5C_LIVE_BIT0;
                MessageOutcome::Station(LifecycleStation::Death)
            }
            MSG_DECAY_FLESH => {
                if *flags_5c & FLAG_5C_READY_0X200 == 0 {
                    return MessageOutcome::Station(LifecycleStation::DecayFlesh);
                }
                *flags_5c &= !FLAG_5C_LIVE_BIT0;
                tag_add(&mut self.tags, TAG_FLESH);
                self.slot_8c(media, TAG_DECAY, 0, 0);
                *flags_5c |= FLAG_5C_DECAYING_0X400;
                MessageOutcome::Station(LifecycleStation::DecayFlesh)
            }
            MSG_DECAY_BONE => {
                if *flags_5c & FLAG_5C_READY_0X200 == 0 {
                    return MessageOutcome::Station(LifecycleStation::DecayBone);
                }
                *flags_5c &= !FLAG_5C_LIVE_BIT0;
                tag_remove(&mut self.tags, TAG_FLESH);
                self.slot_8c(media, TAG_DECAY, 0, 0);
                *flags_5c &= !FLAG_5C_DECAYING_0X400;
                *flags_5c |= FLAG_5C_DECAYED_0X800;
                MessageOutcome::Station(LifecycleStation::DecayBone)
            }
            MSG_DISSIPATE => {
                *flags_5c &= !FLAG_5C_LIVE_BIT0;
                self.slot_8c(media, TAG_DISSIPATE, 0, 1);
                MessageOutcome::Station(LifecycleStation::Dissipate)
            }
            _ => MessageOutcome::NotModelled { id },
        }
    }

    /// 出生→站立切换体 `FUN_6f66b7b0(单位, arg0, arg1, arg2)`：arg1≠0 ⇒ `+0x8c(0,0x200,1)` 取返回时长，
    /// 第二站按时长选路（[`birth_second_route`]）。返回首站时长（秒）；arg1==0 ⇒ 无请求（`None`）。
    pub fn request_birth_stand(&mut self, media: &UnitMedia, arg1_nonzero: bool) -> Option<f32> {
        if !arg1_nonzero {
            return None;
        }
        let duration = self.slot_8c(media, TAG_BIRTH, FLAG_RESTORE_0X200, 1);
        match birth_second_route(duration) {
            BirthSecondRoute::ViaSlot90 => {
                self.slot_90(media, TAG_STAND, 0, 1);
            }
            BirthSecondRoute::ViaSlot8c => {
                self.slot_8c(media, TAG_STAND, FLAG_RESTORE_0X200, 1);
            }
        }
        Some(duration)
    }
}
