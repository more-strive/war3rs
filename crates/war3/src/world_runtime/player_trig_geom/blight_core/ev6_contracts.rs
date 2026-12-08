//! E-0278 增补（BLIGHT-EV6，对局台账 R194，`bffc3558`）落码契约 **C-B30..C-B35** 消费子模块
//! （2026-12-08 BLIGHT-W6 纯消费写码窗）。
//!
//! **证据契约**：
//! ① 定位：承接 `blight_core` 上轮（BLIGHT-W5，R184）六项沿留的纯消费落码——
//!    - **C-B30（G1）**：`FUN_6f0f2e50` 六路事件遍历深体、六臂与下层 7 子体（list1/list2
//!      双链挂摘对称模型＋case5 写 `[sub+0x48]`）及版本过滤孪生体 `FUN_6f0f3220`；
//!    - **C-B31（G2）**：`FUN_6f02f0e0` kind1 九步拆除链、`CAgentDestroyEvent` 静态对象
//!      `0x6fb59734` 及 `CEffectBlight` 槽 4／槽 13（`+0x24` `.?AVCAgentTimer@@` 勘正注记）；
//!    - **C-B32（G3）**：T 原语常量 cell `0x6fbede8c = -98304.0f`（`0xC7C00000`）与
//!      `angle_to_world_6f7203e0(n)` 纯函数（复用 `crate::math::softfloat::soft_add` 单源）；
//!    - **C-B33（G4）**：`FUN_6f1c3330` 澄清注记锚点（零新行为代码；撤回 EV5 归并形误判、
//!      归位 `FUN_6f2bd430` `CLoading::slot55` 五种族串 switch 并记 `e0165 L41` 实勘误候选）；
//!    - **C-B34（G5）**：Ipse 16 代理类 MSVC RTTI 全表（与 `IPSE_BRANCH_TABLE` 1:1 对齐）、
//!      `FUN_6f0f3470` 22 条站表与共用句柄层引用（引 R191 TIMER-EV4 ④，不复制句柄层）；
//!    - **C-B35（G6）**：`'Ablr'`/`'Acrg'`/`'Babr'` 引擎侧 Agile 注册→工厂→实例 MSVC RTTI、
//!      `[unit+0x5c] bit4` 正名 `IS_IN_CARGO` 与 13 项宿主类虚槽锚、`Units\AbilityData.slk`
//!      Y181 `'Aabr'`→`'Babr'` 及 521/534 全 MPQ 负结论带界。
//! ② 证据锚：`docs/evidence/e0278.md`「增补（BLIGHT-EV6）」；三份确定性摘要（LF 归一 sha256）：
//!    - `evidence/summaries/blight-ev6-static.txt`（25/25 PASS，`b8bac9f3…36b6a`）
//!    - `evidence/summaries/blight-ev6-slk.txt`（7/7 PASS，`4622a269…2fb`）
//!    - `evidence/summaries/blight-ev6-emu.txt`（7/7 PASS，`82b281fb…4fc`）
//!    查库复用：`e0250.md` L660、`e0231.md` TIMER-EV2 ⑧＋TIMER-EV4 ①④⑥、`e0165.md` L41、
//!    `e0130` 四 MPQ 覆盖序。
//! ③ 机械/语义转录：`event_walk_6f0f2e50`／`event_dispatch_6f0f2f00` 逐指令对齐 G1 汇编与
//!    emu E3；`kind1_recycle_6f02f0e0` 逐站对齐 G2 九步链与 emu E2 三情景；
//!    `angle_to_world_6f7203e0` 复用 `crate::math::softfloat::soft_add` 对齐 emu E1 全域 512 点 0 ULP。
//! ④ 显式沿留（不属本域消费阻塞）：`FUN_6f107f80` CIpse 事件队列入队核、`FUN_6f10ad60`/
//!    `FUN_6f10ace0`/`FUN_6f10ade0` 延迟链表事件分发体、`FUN_6f0f3510` 增量尾处理体、
//!    Ipse 16 代理类内部成员方法（均归 Ipse/底层事件总线归属窗）；四 MPQ 跳过之 13 件
//!    `EXPLODE_DELEGATED` `.fdf`/`.ini` 仅作带界声明。

use crate::math::softfloat::soft_add;

use super::{
    ABILITY_KEY_ABLR, ABILITY_KEY_ACRG, ABILITY_KEY_BABR, ANGLE_WORLD_OR_IMM, ANGLE_WORLD_SHIFT,
    FN_LEND_EVENT_CORE_6F0F3470, FN_SLOT17_DISPATCH_6F0F2F00, FN_SLOT17_EVENT_WALK_6F0F2E50,
    KIND1_SENTINEL_VALUE, LEND_MANAGER_SLOT, LEND_WRAPPER_TAIL_SITE, UNIT_FLAG_GATE_0X10,
};

// ===== BLIGHT-EV6 摘要 LF SHA-256 锚 =====

/// `evidence/summaries/blight-ev6-static.txt` LF 归一 SHA-256（25,405 B，25/25 PASS）。
pub const EV6_STATIC_SUMMARY_SHA256: &str =
    "b8bac9f32a024856b669128513ef72daeb106c6cde65012b7c1c62b3d8536b6a";
/// `evidence/summaries/blight-ev6-slk.txt` LF 归一 SHA-256（3,741 B，7/7 PASS）。
pub const EV6_SLK_SUMMARY_SHA256: &str =
    "4622a2691ee6938d241e680ee83b3a28bbb9cabf41a89ae8307c9ef20027f2fb";
/// `evidence/summaries/blight-ev6-emu.txt` LF 归一 SHA-256（1,954 B，7/7 PASS）。
pub const EV6_EMU_SUMMARY_SHA256: &str =
    "82b281fb50346b91c31635c5755fef7ca977c4e636f394125f9dc33f3dca04fc";

// ===== C-B30（G1）：FUN_6f0f2e50 六路事件遍历深体＋下层 7 子体＋孪生体 FUN_6f0f3220 =====

/// `FUN_6f0f2e50` 事件表遍历主体界（60 条＝59 指令＋`0x6f0f2ee7` nop，`ret 8`）。
pub const EVENT_WALK_BODY: (u32, u32) = (FN_SLOT17_EVENT_WALK_6F0F2E50, 0x6f0f_2ee8);
/// `FUN_6f0f2e50` 体条数（含末 `0x6f0f2ee7` nop）。
pub const EVENT_WALK_INSNS: usize = 60;
/// `FUN_6f0f2e50` E8 调用者（全镜像 0 站，仅经 `FUN_6f0f2f00` 尾跳入）。
pub const EVENT_WALK_E8_CALLERS: [u32; 0] = [];
/// `FUN_6f0f2e50` E9 尾跳入站（全镜像唯一 `0x6f0f2f13` ∈ `FUN_6f0f2f00`）。
pub const EVENT_WALK_E9_JUMPERS: [u32; 1] = [0x6f0f_2f13];
/// 遍历输入数组指针槽 `[ebx+0xc]`、项数槽 `[ebx+0x1c]`、条目步距 `0x2c`、kind 槽 `[eax+8]`。
pub const EVENT_WALK_DATA_OFF: u32 = 0x0c;
pub const EVENT_WALK_COUNT_OFF: u32 = 0x1c;
pub const EVENT_WALK_ENTRY_STRIDE: u32 = 0x2c;
pub const EVENT_WALK_KIND_OFF: u32 = 0x08;
/// kind 上界门（`cmp ecx, 5; ja 0x6f0f2ed5` 越界跳过）。
pub const EVENT_WALK_KIND_MAX: u32 = 5;
/// `CRlAgent` 子对象动态表指针槽 `[this+0x64]`、数量槽 `[this+0x74]`、值槽 `[sub+0x48]`。
pub const EVENT_WALK_SUB_ARRAY_OFF: u32 = 0x64;
pub const EVENT_WALK_SUB_COUNT_OFF: u32 = 0x74;
pub const EVENT_WALK_SUB_VALUE_OFF: u32 = 0x48;
/// 六路跳表 `0x6f0f2ee8`（6 项入口 VA，对应 kind `0..=5`）。
pub const EVENT_WALK_JUMP_TABLE: [u32; 6] = [
    0x6f0f_2e7c,
    0x6f0f_2e89,
    0x6f0f_2e98,
    0x6f0f_2ea7,
    0x6f0f_2eb9,
    0x6f0f_2ec5,
];

/// C-B30：`FUN_6f0f2e50` 六路单臂规格（跳表目标、call 站、callee 体界、条数与 `ret N`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventWalkArmSpec {
    pub kind: u32,
    pub jump_target: u32,
    pub call_site: u32,
    pub callee: u32,
    pub body_end: u32,
    pub insns: usize,
    pub ret_bytes: u16,
}

/// `FUN_6f0f2e50` 六臂全表（G1.b/c/d 逐站直录）。
pub const EVENT_WALK_ARMS: [EventWalkArmSpec; 6] = [
    EventWalkArmSpec {
        kind: 0,
        jump_target: 0x6f0f_2e7c,
        call_site: 0x6f0f_2e82,
        callee: 0x6f0f_2630,
        body_end: 0x6f0f_26dc,
        insns: 53,
        ret_bytes: 8,
    },
    EventWalkArmSpec {
        kind: 1,
        jump_target: 0x6f0f_2e89,
        call_site: 0x6f0f_2e91,
        callee: 0x6f0f_2500,
        body_end: 0x6f0f_25b7,
        insns: 60,
        ret_bytes: 8,
    },
    EventWalkArmSpec {
        kind: 2,
        jump_target: 0x6f0f_2e98,
        call_site: 0x6f0f_2ea0,
        callee: 0x6f0f_2740,
        body_end: 0x6f0f_2762,
        insns: 14,
        ret_bytes: 8,
    },
    EventWalkArmSpec {
        kind: 3,
        jump_target: 0x6f0f_2ea7,
        call_site: 0x6f0f_2eb2,
        callee: 0x6f0f_27d0,
        body_end: 0x6f0f_280a,
        insns: 24,
        ret_bytes: 12,
    },
    EventWalkArmSpec {
        kind: 4,
        jump_target: 0x6f0f_2eb9,
        call_site: 0x6f0f_2ebe,
        callee: 0x6f0f_2900,
        body_end: 0x6f0f_2922,
        insns: 14,
        ret_bytes: 4,
    },
    EventWalkArmSpec {
        kind: 5,
        jump_target: 0x6f0f_2ec5,
        call_site: 0x6f0f_2ecd,
        callee: 0x6f0f_2880,
        body_end: 0x6f0f_289f,
        insns: 13,
        ret_bytes: 8,
    },
];

/// case 1 (`FUN_6f0f2500`) 四路跳表基址 `0x6f0f25b8`（subkind `0..=3`）。
pub const EVENT_CASE1_JUMP_BASE: u32 = 0x6f0f_25b8;
/// case 1 四路跳表目标。
pub const EVENT_CASE1_JUMP_TABLE: [u32; 4] = [0x6f0f_2516, 0x6f0f_2541, 0x6f0f_2567, 0x6f0f_258d];
/// case 1 四路对应的 `&this+offset` list1 链表头偏移（`subkind 0..=3`）。
pub const EVENT_CASE1_LIST_OFFSETS: [u32; 4] = [0x78, 0x88, 0x98, 0xa8];
/// case 3 (`FUN_6f0f27d0`) 支持的两 op 及其 `subB` list2 头偏移：`op==2 → +0x50`、`op==3 → +0x60`。
pub const EVENT_CASE3_OP_OFFSETS: [(u32, u32); 2] = [(2, 0x50), (3, 0x60)];

/// C-B30：下层七子体规格（G1.h 全钉）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventWalkSubBody {
    pub name: &'static str,
    pub body: (u32, u32),
    pub insns: usize,
    pub ret_bytes: u16,
}

/// G1 下层 7 子体全表（list1/list2 双链挂摘对称模型＋`CDynTable<T*>::push_back`）。
pub const EVENT_WALK_SUB_BODIES: [EventWalkSubBody; 7] = [
    EventWalkSubBody {
        name: "FUN_6f10a8d0",
        body: (0x6f10_a8d0, 0x6f10_a917),
        insns: 26,
        ret_bytes: 8,
    },
    EventWalkSubBody {
        name: "FUN_6f0f2d90",
        body: (0x6f0f_2d90, 0x6f0f_2dc8),
        insns: 21,
        ret_bytes: 8,
    },
    EventWalkSubBody {
        name: "FUN_6f0f31b0",
        body: (0x6f0f_31b0, 0x6f0f_31db),
        insns: 17,
        ret_bytes: 8,
    },
    EventWalkSubBody {
        name: "FUN_6f0f31e0",
        body: (0x6f0f_31e0, 0x6f0f_320b),
        insns: 17,
        ret_bytes: 8,
    },
    EventWalkSubBody {
        name: "FUN_6f10a920",
        body: (0x6f10_a920, 0x6f10_a967),
        insns: 26,
        ret_bytes: 8,
    },
    EventWalkSubBody {
        name: "FUN_6f0f3a50",
        body: (0x6f0f_3a50, 0x6f0f_3a6b),
        insns: 10,
        ret_bytes: 4,
    },
    EventWalkSubBody {
        name: "FUN_6f0f2f90",
        body: (0x6f0f_2f90, 0x6f0f_301a),
        insns: 64,
        ret_bytes: 8,
    },
];

/// 版本过滤增量遍历孪生体 `FUN_6f0f3220`（体 73 条 `ret 8`；唯一 E9 `0x6f0f3313` ∈ `FUN_6f0f3300`）。
pub const FN_EVENT_WALK_TWIN_6F0F3220: u32 = 0x6f0f_3220;
pub const EVENT_WALK_TWIN_BODY: (u32, u32) = (0x6f0f_3220, 0x6f0f_32e0);
pub const EVENT_WALK_TWIN_INSNS: usize = 73;
/// 孪生体跳表基址 `0x6f0f32e0`（`case 2` 直跳 `0x6f0f32c1` 跳过）。
pub const EVENT_WALK_TWIN_JUMP_BASE: u32 = 0x6f0f_32e0;
pub const EVENT_WALK_TWIN_JUMP_TABLE: [u32; 6] = [
    0x6f0f_3254,
    0x6f0f_3268,
    0x6f0f_32c1,
    0x6f0f_327e,
    0x6f0f_3297,
    0x6f0f_32aa,
];
pub const EVENT_WALK_TWIN_CASE2_SKIP: u32 = 0x6f0f_32c1;
/// 孪生体派发壳 `FUN_6f0f3300`、唯一 E9 站 `0x6f0f3313`、活实例链表推进 `FUN_6f0f3320` 与尾调 `FUN_6f0f3510`。
pub const FN_EVENT_WALK_TWIN_SHELL_6F0F3300: u32 = 0x6f0f_3300;
pub const EVENT_WALK_TWIN_E9_JUMPER: u32 = 0x6f0f_3313;
pub const FN_EVENT_WALK_TWIN_ITER_6F0F3320: u32 = 0x6f0f_3320;
pub const FN_EVENT_WALK_TWIN_TAIL_6F0F3510: u32 = 0x6f0f_3510;

/// C-B30：事件表 `0x2c`-byte 条目逻辑视图（对应 `[entry+0x08..+0x1c]`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventWalkEntry {
    /// `[entry+0x08]` 分派类别（`0..=5` 有效，`>5` 跳过）。
    pub kind: u32,
    /// `[entry+0x0c]` 首参（case1/2/4/5 为 `idx`，case3 为 `idxA`）。
    pub arg0: u32,
    /// `[entry+0x10]` 次参（case1 为 `subkind`，case2 为 `flag`，case3 为 `idxB`，case5 为 `val`）。
    pub arg1: u32,
    /// `[entry+0x14]` 三参（case3 为 `op ∈ {2, 3}`）。
    pub arg2: u32,
    /// `[entry+0x1c]` case0 标志字节（`test byte [ebp-0x14], 3` 门控）。
    pub flags: u32,
}

/// C-B30：`[this+0x64][idx]` 子对象槽状态（list1/list2 双链对称模型＋`[sub+0x48]` 值槽）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EventWalkSubSlot {
    /// 槽指针非空（`test edx, edx; je skip`）。
    pub present: bool,
    /// `[sub+0x48]`（case5 `FUN_6f0f2880` 写入目标）。
    pub value_0x48: u32,
    /// list1 挂链状态（case1 置 `&this+{0x78,0x88,0x98,0xa8}`；case2 摘除）。
    pub list1_slot: Option<u32>,
    /// list2 挂链状态（case3 置 `(subB_idx, 0x50|0x60)`；case2 `flag!=0` 或 case4 摘除）。
    pub list2_link: Option<(u32, u32)>,
}

/// C-B30：门控跳过原因（显式区分四类合法早退，不猜测回退）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventWalkSkipReason {
    /// `case 1` `subkind > 3`（`cmp eax, 3; ja 0x6f0f25b3`）。
    SubkindOutOfRange,
    /// `idx >= [this+0x74]`（无符号 `cmp edx, [ecx+0x74]; jae skip`）。
    IndexOutOfRange,
    /// `[this+0x64][idx] == 0`（`test edx, edx; je skip`）。
    NullSubSlot,
    /// `case 3` `op ∉ {2, 3}`（`sub eax, 2; je / dec eax; jne`）。
    UnsupportedOp,
}

/// C-B30：单条目遍历记录。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventWalkStep {
    /// `case 0` (`FUN_6f0f2630`)：子借出事件记录（外部 `FUN_6f1012b0`/`FUN_6f0f2f90` 边界）。
    Case0Borrow {
        entry_idx: usize,
        fallback_sentinel_neg2: bool,
        arg2_present: bool,
        sub_count_before: u32,
    },
    /// `case 1` (`FUN_6f0f2500` → `FUN_6f10a8d0`)：挂 list1 槽位。
    Case1AttachList1 {
        idx: u32,
        subkind: u32,
        list_offset: u32,
    },
    /// `case 2` (`FUN_6f0f2740` → `FUN_6f0f2d90`)：双链摘除。
    Case2DetachBoth {
        idx: u32,
        flag: u32,
        detached_list2: bool,
        detached_list1: bool,
    },
    /// `case 3` (`FUN_6f0f27d0` → `FUN_6f0f31e0`/`FUN_6f0f31b0` → `FUN_6f10a920`)：挂 list2。
    Case3AttachList2 {
        idx_a: u32,
        idx_b: u32,
        op: u32,
        head_offset: u32,
    },
    /// `case 4` (`FUN_6f0f2900` → `FUN_6f0f3a50`)：摘 list2。
    Case4DetachList2 { idx: u32, detached_list2: bool },
    /// `case 5` (`FUN_6f0f2880`)：直写 `[sub+0x48] = value`。
    Case5WriteValue { idx: u32, value: u32 },
    /// `kind > 5`（`cmp ecx, 5; ja 0x6f0f2ed5`）跳过。
    SkippedOutOfRangeKind { kind: u32 },
    /// 合法 `kind` 但被臂内边界/空指针/op 门拦截。
    SkippedGate {
        kind: u32,
        reason: EventWalkSkipReason,
    },
}

/// C-B30：`FUN_6f0f2e50` 六路事件遍历纯函数转录（G1 汇编与 emu E3 逐句对齐）。
pub fn event_walk_6f0f2e50(
    agent_flags_0x14: u32,
    arg2_present: bool,
    subs: &mut [EventWalkSubSlot],
    entries: &[EventWalkEntry],
) -> Vec<EventWalkStep> {
    if entries.is_empty() {
        return Vec::new();
    }
    let mut steps = Vec::with_capacity(entries.len());
    for (entry_idx, entry) in entries.iter().enumerate() {
        if entry.kind > EVENT_WALK_KIND_MAX {
            steps.push(EventWalkStep::SkippedOutOfRangeKind { kind: entry.kind });
            continue;
        }
        match entry.kind {
            0 => {
                // 0x6f0f264a / 0x6f0f2672: [this+0x14] bit31 或 [entry+0x1c] bits0..1 置位→-2。
                let fallback_sentinel_neg2 =
                    (agent_flags_0x14 & 0x8000_0000 != 0) || (entry.flags & 3 != 0);
                steps.push(EventWalkStep::Case0Borrow {
                    entry_idx,
                    fallback_sentinel_neg2,
                    arg2_present,
                    sub_count_before: subs.len() as u32,
                });
            }
            1 => {
                let subkind = entry.arg1;
                if subkind > 3 {
                    steps.push(EventWalkStep::SkippedGate {
                        kind: 1,
                        reason: EventWalkSkipReason::SubkindOutOfRange,
                    });
                    continue;
                }
                let idx = entry.arg0;
                let Some(slot) = subs.get_mut(idx as usize) else {
                    steps.push(EventWalkStep::SkippedGate {
                        kind: 1,
                        reason: EventWalkSkipReason::IndexOutOfRange,
                    });
                    continue;
                };
                if !slot.present {
                    steps.push(EventWalkStep::SkippedGate {
                        kind: 1,
                        reason: EventWalkSkipReason::NullSubSlot,
                    });
                    continue;
                }
                let list_offset = EVENT_CASE1_LIST_OFFSETS[subkind as usize];
                slot.list1_slot = Some(list_offset);
                steps.push(EventWalkStep::Case1AttachList1 {
                    idx,
                    subkind,
                    list_offset,
                });
            }
            2 => {
                let idx = entry.arg0;
                let flag = entry.arg1;
                let Some(slot) = subs.get_mut(idx as usize) else {
                    steps.push(EventWalkStep::SkippedGate {
                        kind: 2,
                        reason: EventWalkSkipReason::IndexOutOfRange,
                    });
                    continue;
                };
                if !slot.present {
                    steps.push(EventWalkStep::SkippedGate {
                        kind: 2,
                        reason: EventWalkSkipReason::NullSubSlot,
                    });
                    continue;
                }
                let detached_list2 = if flag != 0 {
                    slot.list2_link.take().is_some()
                } else {
                    false
                };
                let detached_list1 = slot.list1_slot.take().is_some();
                steps.push(EventWalkStep::Case2DetachBoth {
                    idx,
                    flag,
                    detached_list2,
                    detached_list1,
                });
            }
            3 => {
                // 0x6f0f27d3..0x6f0f27e3 先检 idxB ([entry+0x10])，再判 op∈{2,3}，再由 31e0/31b0 检 idxA。
                let idx_a = entry.arg0;
                let idx_b = entry.arg1;
                let op = entry.arg2;
                let Some(sub_b) = subs.get(idx_b as usize) else {
                    steps.push(EventWalkStep::SkippedGate {
                        kind: 3,
                        reason: EventWalkSkipReason::IndexOutOfRange,
                    });
                    continue;
                };
                if !sub_b.present {
                    steps.push(EventWalkStep::SkippedGate {
                        kind: 3,
                        reason: EventWalkSkipReason::NullSubSlot,
                    });
                    continue;
                }
                let head_offset = match op {
                    2 => EVENT_CASE3_OP_OFFSETS[0].1,
                    3 => EVENT_CASE3_OP_OFFSETS[1].1,
                    _ => {
                        steps.push(EventWalkStep::SkippedGate {
                            kind: 3,
                            reason: EventWalkSkipReason::UnsupportedOp,
                        });
                        continue;
                    }
                };
                let Some(sub_a) = subs.get_mut(idx_a as usize) else {
                    steps.push(EventWalkStep::SkippedGate {
                        kind: 3,
                        reason: EventWalkSkipReason::IndexOutOfRange,
                    });
                    continue;
                };
                if !sub_a.present {
                    steps.push(EventWalkStep::SkippedGate {
                        kind: 3,
                        reason: EventWalkSkipReason::NullSubSlot,
                    });
                    continue;
                }
                sub_a.list2_link = Some((idx_b, head_offset));
                steps.push(EventWalkStep::Case3AttachList2 {
                    idx_a,
                    idx_b,
                    op,
                    head_offset,
                });
            }
            4 => {
                let idx = entry.arg0;
                let Some(slot) = subs.get_mut(idx as usize) else {
                    steps.push(EventWalkStep::SkippedGate {
                        kind: 4,
                        reason: EventWalkSkipReason::IndexOutOfRange,
                    });
                    continue;
                };
                if !slot.present {
                    steps.push(EventWalkStep::SkippedGate {
                        kind: 4,
                        reason: EventWalkSkipReason::NullSubSlot,
                    });
                    continue;
                }
                let detached_list2 = slot.list2_link.take().is_some();
                steps.push(EventWalkStep::Case4DetachList2 {
                    idx,
                    detached_list2,
                });
            }
            5 => {
                let idx = entry.arg0;
                let value = entry.arg1;
                let Some(slot) = subs.get_mut(idx as usize) else {
                    steps.push(EventWalkStep::SkippedGate {
                        kind: 5,
                        reason: EventWalkSkipReason::IndexOutOfRange,
                    });
                    continue;
                };
                if !slot.present {
                    steps.push(EventWalkStep::SkippedGate {
                        kind: 5,
                        reason: EventWalkSkipReason::NullSubSlot,
                    });
                    continue;
                }
                slot.value_0x48 = value;
                steps.push(EventWalkStep::Case5WriteValue { idx, value });
            }
            _ => unreachable!("kind > 5 已在循环前跳过"),
        }
    }
    steps
}

/// C-B30：`FUN_6f0f2f00` 派发壳→`FUN_6f0f2e50` 端到端纯函数转录（对拍 emu E3）。
/// `def_ptr == 0` 立即早退零副作用（返 `None`）；非零则走 `+0x108` 尾跳 `event_walk_6f0f2e50`。
pub fn event_dispatch_6f0f2f00(
    def_ptr: u32,
    agent_flags_0x14: u32,
    arg2_present: bool,
    subs: &mut [EventWalkSubSlot],
    entries: &[EventWalkEntry],
) -> Option<Vec<EventWalkStep>> {
    let _ = FN_SLOT17_DISPATCH_6F0F2F00;
    if def_ptr == 0 {
        return None;
    }
    Some(event_walk_6f0f2e50(
        agent_flags_0x14,
        arg2_present,
        subs,
        entries,
    ))
}

// ===== C-B31（G2）：FUN_6f02f0e0 kind1 九步拆除链＋CAgentDestroyEvent＋CEffectBlight 槽13 =====

/// `FUN_6f02f0e0` kind1 实例回收臂体界（38 条 `ret`；唯一 E8 `0x6f030836` ∈ `FUN_6f0307e0`）。
pub const KIND1_RECYCLE_BODY: (u32, u32) = (0x6f02_f0e0, 0x6f02_f14a);
pub const KIND1_RECYCLE_INSNS: usize = 38;
pub const KIND1_RECYCLE_E8_CALLERS: [u32; 1] = [0x6f03_0836];
pub const KIND1_RECYCLE_E9_JUMPERS: [u32; 0] = [];

/// 静态销毁事件对象 `0x6fb59734`（vt `0x6f952270`，RTTI `.?AVCAgentDestroyEvent@@`）。
pub const AGENT_DESTROY_EVENT_STATIC: u32 = 0x6fb5_9734;
pub const AGENT_DESTROY_EVENT_VT: u32 = 0x6f95_2270;
pub const AGENT_DESTROY_EVENT_RTTI: &str = ".?AVCAgentDestroyEvent@@";
/// 静态事件对象两写槽偏移（`+8`＝`0x6fb5973c` 写 `0x40190064`／`+0x10`＝`0x6fb59744` 写 `esi`）。
pub const AGENT_DESTROY_EVENT_ID_OFF: u32 = 0x08;
pub const AGENT_DESTROY_EVENT_INST_OFF: u32 = 0x10;
/// `0x6fb5973c` 与 `0x6fb59744` 全镜像唯一 imm32 写站（均属 `FUN_6f02f0e0` 本体）。
pub const AGENT_DESTROY_EVENT_WRITE_IMM_SITES: [u32; 2] = [0x6f02_f0fb, 0x6f02_f107];

/// 九步拆除链下游 callee 体界与条数（G2.d 全钉）。
pub const FN_CLEAR_SEC_OBSERVERS_6F038510: u32 = 0x6f03_8510;
pub const CLEAR_SEC_OBSERVERS_BODY: (u32, u32) = (0x6f03_8510, 0x6f03_8518);
pub const CLEAR_SEC_OBSERVERS_INSNS: usize = 2;
pub const FN_CLEAR_MAIN_OBSERVERS_6F056240: u32 = 0x6f05_6240;
pub const CLEAR_MAIN_OBSERVERS_BODY: (u32, u32) = (0x6f05_6240, 0x6f05_6277);
pub const CLEAR_MAIN_OBSERVERS_INSNS: usize = 21;
pub const OBSERVER_POOL_SINGLETON_6FBB8770: u32 = 0x6fbb_8770;
pub const FN_OBSERVER_POOL_FREE_6F04D1F0: u32 = 0x6f04_d1f0;
pub const MOUNT_CORE_BODY: (u32, u32) = (0x6f03_8110, 0x6f03_814f);
pub const MOUNT_CORE_INSNS: usize = 23;
pub const Q_INSTANCE_WRITE_BODY: (u32, u32) = (0x6f03_aa50, 0x6f03_aa6b);
pub const Q_INSTANCE_WRITE_INSNS: usize = 12;

/// `CEffectBlight::slot4` (`vt+0x10`) 与 `slot13` (`vt+0x34`) 实装体与 `+0x24` `CAgentTimer` 勘正锚。
pub const FN_EFFECT_BLIGHT_SLOT4_6F0562E0: u32 = 0x6f05_62e0;
pub const EFFECT_BLIGHT_SLOT4_BODY: (u32, u32) = (0x6f05_62e0, 0x6f05_62f3);
pub const EFFECT_BLIGHT_SLOT4_INSNS: usize = 9;
pub const FN_EFFECT_BLIGHT_SLOT13_6F472BB0: u32 = 0x6f47_2bb0;
pub const EFFECT_BLIGHT_SLOT13_BODY: (u32, u32) = (0x6f47_2bb0, 0x6f47_2bc1);
pub const EFFECT_BLIGHT_SLOT13_INSNS: usize = 6;
pub const FN_EFFECT_BLIGHT_SLOT13_STUB_6F038610: u32 = 0x6f03_8610;
pub const FN_AGENT_TIMER_CANCEL_6F0434F0: u32 = 0x6f04_34f0;
/// `CEffectBlight+0x24` 内嵌对象 vt `0x6f95254c` 实为 `.?AVCAgentTimer@@`（勘正 BLIGHT-EV2 L491）。
pub const EFFECT_BLIGHT_TIMER_OFF: u32 = 0x24;
pub const EFFECT_BLIGHT_TIMER_VT: u32 = 0x6f95_254c;
pub const EFFECT_BLIGHT_TIMER_RTTI: &str = ".?AVCAgentTimer@@";

/// C-B31：`FUN_6f02f0e0` 九步拆除链单步规格。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kind1RecycleStepSpec {
    pub step: u8,
    pub site: u32,
    pub target_or_vtoff: u32,
    pub is_virtual: bool,
    pub label: &'static str,
}

/// `FUN_6f02f0e0` 九步拆除链顺序表（G2.c 逐站钉齐）。
pub const KIND1_RECYCLE_STEPS: [Kind1RecycleStepSpec; 9] = [
    Kind1RecycleStepSpec {
        step: 1,
        site: 0x6f02_f0e6,
        target_or_vtoff: 0x6f03_7350,
        is_virtual: false,
        label: "resolve_q_6f037350",
    },
    Kind1RecycleStepSpec {
        step: 2,
        site: 0x6f02_f0f2,
        target_or_vtoff: 0x54,
        is_virtual: false,
        label: "load_instance_q_0x54",
    },
    Kind1RecycleStepSpec {
        step: 3,
        site: 0x6f02_f112,
        target_or_vtoff: 0x10,
        is_virtual: true,
        label: "broadcast_destroy_vt_slot4",
    },
    Kind1RecycleStepSpec {
        step: 4,
        site: 0x6f02_f119,
        target_or_vtoff: 0x34,
        is_virtual: true,
        label: "on_destroy_vt_slot13",
    },
    Kind1RecycleStepSpec {
        step: 5,
        site: 0x6f02_f11e,
        target_or_vtoff: 0x6f03_8510,
        is_virtual: false,
        label: "clear_secondary_observers_6f038510",
    },
    Kind1RecycleStepSpec {
        step: 6,
        site: 0x6f02_f125,
        target_or_vtoff: 0x6f05_6240,
        is_virtual: false,
        label: "clear_main_observers_6f056240",
    },
    Kind1RecycleStepSpec {
        step: 7,
        site: 0x6f02_f12e,
        target_or_vtoff: 0x6f03_8110,
        is_virtual: false,
        label: "unmount_6f038110_null",
    },
    Kind1RecycleStepSpec {
        step: 8,
        site: 0x6f02_f13c,
        target_or_vtoff: 0x00,
        is_virtual: true,
        label: "dec_refs_then_vt_slot0_dtor",
    },
    Kind1RecycleStepSpec {
        step: 9,
        site: 0x6f02_f142,
        target_or_vtoff: 0x6f03_aa50,
        is_virtual: false,
        label: "clear_q_0x54_6f03aa50_null",
    },
];

/// C-B31：`FUN_6f02f0e0` 输入/输出对象状态快照（对应 `q` 与 `inst` 内存槽）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kind1RecycleState {
    /// `FUN_6f037350` 是否解析到有效 `q`（`false` 时步骤 ① 早退）。
    pub q_resolved: bool,
    /// `[q+0x54]` 实例指针（`0` 时步骤 ② 早退）。
    pub q_instance_0x54: u32,
    /// `[inst+0x04]` TRefCnt 引用计数。
    pub inst_refs_0x04: u32,
    /// `[inst+0x0c]` 挂接句柄高/低槽 1（卸挂接置 `0xffffffff`）。
    pub inst_mount_0x0c: u32,
    /// `[inst+0x10]` 挂接句柄高/低槽 2（卸挂接置 `0xffffffff`）。
    pub inst_mount_0x10: u32,
    /// `[inst+0x08]` 主观察表指针（步骤 ⑥ 清 0）。
    pub inst_main_obs_0x08: u32,
    /// `[inst+0x1c]` 次级观察表指针（步骤 ⑤ 经 `ecx+0x14`→`[+8]` 清 0）。
    pub inst_sec_obs_0x1c: u32,
}

/// C-B31：九步拆除链执行追踪事件（严格按原版执行序产出）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind1RecycleEvent {
    Resolve {
        handle: u32,
        tag: u32,
    },
    BroadcastDestroySlot4 {
        inst: u32,
        event_addr: u32,
        event_id: u32,
        payload_inst: u32,
    },
    OnDestroySlot13 {
        inst: u32,
    },
    ClearSecondaryObservers {
        inst: u32,
    },
    ClearMainObservers {
        inst: u32,
    },
    Unmount {
        inst: u32,
    },
    VirtualDtorSlot0 {
        inst: u32,
    },
    ClearQInstanceSlot,
}

/// C-B31：`FUN_6f02f0e0` 执行结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kind1RecycleOutcome {
    pub trace: Vec<Kind1RecycleEvent>,
    pub state: Kind1RecycleState,
    pub destroyed: bool,
}

/// C-B31：`FUN_6f02f0e0` kind1 九步拆除链纯函数转录（对拍 emu E2 三情景）。
pub fn kind1_recycle_6f02f0e0(
    handle: u32,
    tag: u32,
    mut state: Kind1RecycleState,
) -> Kind1RecycleOutcome {
    let mut trace = Vec::with_capacity(8);
    // ① call FUN_6f037350([ecx], [ecx+4])
    trace.push(Kind1RecycleEvent::Resolve { handle, tag });
    if !state.q_resolved {
        return Kind1RecycleOutcome {
            trace,
            state,
            destroyed: false,
        };
    }
    // ② mov esi, [edi+0x54]; test esi, esi; je exit
    let inst = state.q_instance_0x54;
    if inst == 0 {
        return Kind1RecycleOutcome {
            trace,
            state,
            destroyed: false,
        };
    }
    // ③ 填静态 CAgentDestroyEvent (0x6fb59734) 并 call [vt+0x10] (slot4)
    trace.push(Kind1RecycleEvent::BroadcastDestroySlot4 {
        inst,
        event_addr: AGENT_DESTROY_EVENT_STATIC,
        event_id: KIND1_SENTINEL_VALUE,
        payload_inst: inst,
    });
    // ④ call [vt+0x34] (slot13)
    trace.push(Kind1RecycleEvent::OnDestroySlot13 { inst });
    // ⑤ call FUN_6f038510 (清次级观察表 [esi+0x1c])
    state.inst_sec_obs_0x1c = 0;
    trace.push(Kind1RecycleEvent::ClearSecondaryObservers { inst });
    // ⑥ call FUN_6f056240 (清主观察表 [esi+0x08])
    state.inst_main_obs_0x08 = 0;
    trace.push(Kind1RecycleEvent::ClearMainObservers { inst });
    // ⑦ call FUN_6f038110(esi, 0) (置 [+0xc]=[+0x10]=0xffffffff，arg==0 跳过 vt+0x24)
    state.inst_mount_0x0c = 0xffff_ffff;
    state.inst_mount_0x10 = 0xffff_ffff;
    trace.push(Kind1RecycleEvent::Unmount { inst });
    // ⑧ dec [esi+4]; jne skip; call [vt+0x00] (slot0 dtor)
    state.inst_refs_0x04 = state.inst_refs_0x04.wrapping_sub(1);
    let destroyed = if state.inst_refs_0x04 == 0 {
        trace.push(Kind1RecycleEvent::VirtualDtorSlot0 { inst });
        true
    } else {
        false
    };
    // ⑨ call FUN_6f03aa50(q, 0) (清 [q+0x54]=0，不增 refs)
    state.q_instance_0x54 = 0;
    trace.push(Kind1RecycleEvent::ClearQInstanceSlot);
    Kind1RecycleOutcome {
        trace,
        state,
        destroyed,
    }
}

// ===== C-B32（G3）：T 原语常量 cell 0x6fbede8c 闭合＋angle_to_world_6f7203e0 =====

/// `0x6fbede8c` 静态初始化写站 thunk `FUN_6f017d60`（3 条：`mov edx, 0xfffe8000; mov ecx, 0x6fbede8c; jmp 0x6f053b90`）。
pub const FN_ANGLE_WORLD_CONST_INIT_6F017D60: u32 = 0x6f01_7d60;
pub const ANGLE_WORLD_CONST_INIT_BODY: (u32, u32) = (0x6f01_7d60, 0x6f01_7d6f);
pub const ANGLE_WORLD_CONST_INIT_INSNS: usize = 3;
/// `0x6f017d60` 立即数 `-98304`（`0xfffe8000`）。
pub const ANGLE_WORLD_CONST_INIT_IMM_I32: i32 = -98_304;
/// `_initterm` 表槽 `[0x6f95086c] = 0x6f017d60`（库引 `e0250.md` L660）。
pub const ANGLE_WORLD_CONST_INITTERM_SLOT: u32 = 0x6f95_086c;
/// `0x6fbede8c` 全镜像 imm32 恰 2 站（写站 `0x6f017d66`／读站 `0x6f7203f4`）。
pub const ANGLE_WORLD_CONST_IMM_SITES: [u32; 2] = [0x6f01_7d66, 0x6f72_03f4];
/// `[0x6fbede8c]` 运行期位型 `0xC7C00000`（IEEE f32 `-98304.0f`；emu E1.a 实测）。
pub const ANGLE_WORLD_CONST_BITS: u32 = 0xc7c0_0000;
/// `[0x6fbede8c]` 定谳值 `-98304.0f`（清零 C-B28 cell 值沿留注记）。
pub const ANGLE_WORLD_CONST_VALUE: f32 = -98_304.0;
/// 软加核 `FUN_6f0529d0` 体界（108 条，库引 `e0231` TIMER-EV2 ⑧＋TIMER-EV4 ⑥；产品单源 `crate::math::softfloat::soft_add`）。
pub const SOFT_ADD_CORE_BODY: (u32, u32) = (0x6f05_29d0, 0x6f05_2ae2);
pub const SOFT_ADD_CORE_INSNS: usize = 108;

/// C-B32：`FUN_6f7203e0` 角→世界换算原语纯函数转录（复用 `crate::math::softfloat::soft_add` 单源）。
///
/// 逐指令对应 `[0x6f7203e4..0x6f7203fb]`：
/// `or edx, 0x11e00` → `shl edx, 0xe` → `soft_add(term, -98304.0f)`。
/// 对全域 `n ∈ 0..=511` 与 `128.0 * (n - 256)` 0 ULP 逐位相等（emu E1.b 512/512）。
#[inline]
pub fn angle_to_world_6f7203e0(n: u32) -> f32 {
    let bits = (n | ANGLE_WORLD_OR_IMM).wrapping_shl(ANGLE_WORLD_SHIFT);
    soft_add(f32::from_bits(bits), ANGLE_WORLD_CONST_VALUE)
}

// ===== C-B33（G4）：FUN_6f1c3330 澄清注记锚点（零新行为代码） =====

/// `FUN_6f1c3330` 后继独立体 `FUN_6f1c3340` 体界（7 条，`[ecx+8]+idx*4` 访问器）。
pub const SLOT_RECORD_SUCCESSOR_BODY: (u32, u32) = (0x6f1c_3340, 0x6f1c_3350);
pub const SLOT_RECORD_SUCCESSOR_INSNS: usize = 7;
/// `FUN_6f1c3340` 全镜像 E8 调用者恰 5 站（G4.a）。
pub const SLOT_RECORD_SUCCESSOR_E8_CALLERS: [u32; 5] = [
    0x6f1c_2265,
    0x6f1c_76ab,
    0x6f1c_7d65,
    0x6f1c_cc13,
    0x6f1c_e073,
];
/// `switch(*(槽+0x25c)&0xffffffbf)` 真正宿主＝`FUN_6f2bd430`（`CLoading::slot55`；澄清撤回 EV5 归并形误判）。
pub const FN_LOADING_SLOT55_6F2BD430: u32 = 0x6f2b_d430;
/// `FUN_6f2bd430` 内 switch 观测窗 `[0x6f2bd898, 0x6f2bd8fe)`（28 条；`call 0x6f1c3330` @ `0x6f2bd89f` → `call 0x6f324ad0` @ `0x6f2bd8ec`）。
pub const LOADING_RACE_SWITCH_WINDOW: (u32, u32) = (0x6f2b_d898, 0x6f2b_d8fe);
pub const LOADING_RACE_SWITCH_WINDOW_INSNS: usize = 28;
pub const LOADING_RACE_SWITCH_CALL_SITES: [u32; 2] = [0x6f2b_d89f, 0x6f2b_d8ec];
/// `FUN_6f2bd430` 8 项种族跳表基址 `0x6f2bd9d8`（索引 `(race & 0xffffffbf) - 1` ∈ `0..=7`）。
pub const LOADING_RACE_SWITCH_JUMP_BASE: u32 = 0x6f2b_d9d8;
pub const LOADING_RACE_SWITCH_JUMP_TABLE: [u32; 8] = [
    0x6f2b_d8ba,
    0x6f2b_d8c1,
    0x6f2b_d8d6,
    0x6f2b_d8cf,
    0x6f2b_d8d6,
    0x6f2b_d8d6,
    0x6f2b_d8d6,
    0x6f2b_d8c8,
];
/// 皮肤串查表体 `FUN_6f324ad0`（`ecx="LoadingMeleeBackground"`, `edx=race`）。
pub const FN_SKIN_STRING_LOOKUP_6F324AD0: u32 = 0x6f32_4ad0;
/// `FUN_6f2bd430` 五种族串与皮肤键（实勘误候选：`e0165 L41` `case{1,2,4,8}` 并非全空块，实为 fastcall `edx` 装串）。
pub const LOADING_RACE_SKIN_STRINGS: [(u32, &str); 6] = [
    (0x6f96_5e98, "Human"),
    (0x6f96_5ea0, "Orc"),
    (0x6f96_5ea4, "NightElf"),
    (0x6f96_5eb0, "Undead"),
    (0x6f95_1c84, "Default"),
    (0x6f98_4e98, "LoadingMeleeBackground"),
];

// ===== C-B34（G5）：Ipse 16 代理类 RTTI＋FUN_6f0f3470 22 条站表＋共用句柄层引用 =====

/// Ipse 16 分支目标体统一模板条数（16/16 全为 22 条 `ret 4` 同构模板：`call sget→call pop(0,0)→可选 vt+0xc`）。
pub const IPSE_PROXY_WRAP_INSNS: usize = 22;

/// C-B34：Ipse 16 代理类单条规格（与 `super::IPSE_BRANCH_TABLE` 1:1 对齐）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IpseProxyClassSpec {
    pub key0: u32,
    pub key1: u32,
    pub wrap_va: u32,
    pub sget_va: u32,
    pub pop_va: u32,
    pub vt_va: u32,
    pub rtti: &'static str,
}

/// C-B34：Ipse 16 代理类 MSVC RTTI 全表（G5.a 16/16 全闭合，序同 `IPSE_BRANCH_TABLE`）。
pub const IPSE_PROXY_CLASSES: [IpseProxyClassSpec; 16] = [
    IpseProxyClassSpec {
        key0: 0x5e61_6466,
        key1: 0x5e61_6466,
        wrap_va: 0x6f0f_b7a0,
        sget_va: 0x6f0f_24e0,
        pop_va: 0x6f0f_de10,
        vt_va: 0x6f96_0e34,
        rtti: ".?AVCRlAgentDef@NIpse@@",
    },
    IpseProxyClassSpec {
        key0: 0x5e61_676e,
        key1: 0x5e61_676e,
        wrap_va: 0x6f0f_b770,
        sget_va: 0x6f0f_24d0,
        pop_va: 0x6f0f_dd70,
        vt_va: 0x6f95_2834,
        rtti: ".?AVCRlAgent@NIpse@@",
    },
    IpseProxyClassSpec {
        key0: 0x5e70_726f,
        key1: 0x6072_656c,
        wrap_va: 0x6f0f_b6b0,
        sget_va: 0x6f10_db10,
        pop_va: 0x6f0f_dba0,
        vt_va: 0x6f96_0580,
        rtti: ".?AVCPoReal@NIpse@@",
    },
    IpseProxyClassSpec {
        key0: 0x5e6d_6f64,
        key1: 0x6072_636d,
        wrap_va: 0x6f0f_b620,
        sget_va: 0x6f10_dae0,
        pop_va: 0x6f0f_da70,
        vt_va: 0x6f96_0608,
        rtti: ".?AVCPoReContinuousMod@NIpse@@",
    },
    IpseProxyClassSpec {
        key0: 0x5e6d_6f64,
        key1: 0x6072_706d,
        wrap_va: 0x6f0f_b650,
        sget_va: 0x6f10_daf0,
        pop_va: 0x6f0f_daf0,
        vt_va: 0x6f96_068c,
        rtti: ".?AVCPoRePulseMod@NIpse@@",
    },
    IpseProxyClassSpec {
        key0: 0x5e6c_6973,
        key1: 0x6072_746c,
        wrap_va: 0x6f0f_b680,
        sget_va: 0x6f10_db00,
        pop_va: 0x6f0f_db20,
        vt_va: 0x6f96_0724,
        rtti: ".?AVCPoReThresholdLis@NIpse@@",
    },
    IpseProxyClassSpec {
        key0: 0x5e70_726f,
        key1: 0x6070_6f73,
        wrap_va: 0x6f0f_b590,
        sget_va: 0x6f10_b620,
        pop_va: 0x6f0f_d910,
        vt_va: 0x6f96_07a8,
        rtti: ".?AVCPoPos@NIpse@@",
    },
    IpseProxyClassSpec {
        key0: 0x5e6d_6f64,
        key1: 0x6070_766d,
        wrap_va: 0x6f0f_b560,
        sget_va: 0x6f10_b610,
        pop_va: 0x6f0f_d8e0,
        vt_va: 0x6f96_0858,
        rtti: ".?AVCPoPoVelocityMod@NIpse@@",
    },
    IpseProxyClassSpec {
        key0: 0x5e6c_6973,
        key1: 0x6070_696c,
        wrap_va: 0x6f0f_b530,
        sget_va: 0x6f10_b600,
        pop_va: 0x6f0f_d840,
        vt_va: 0x6f96_08e0,
        rtti: ".?AVCPoPoInterfLis@NIpse@@",
    },
    IpseProxyClassSpec {
        key0: 0x5e70_726f,
        key1: 0x6070_6268,
        wrap_va: 0x6f0f_b5c0,
        sget_va: 0x6f11_ea90,
        pop_va: 0x6f0f_d970,
        vt_va: 0x6f96_09d4,
        rtti: ".?AVCPoPosBh@NIpse@@",
    },
    IpseProxyClassSpec {
        key0: 0x5e70_726f,
        key1: 0x6070_6375,
        wrap_va: 0x6f0f_b5f0,
        sget_va: 0x6f11_b330,
        pop_va: 0x6f0f_da10,
        vt_va: 0x6f96_095c,
        rtti: ".?AVCPoPosCl@NIpse@@",
    },
    IpseProxyClassSpec {
        key0: 0x5e70_726f,
        key1: 0x6066_6c67,
        wrap_va: 0x6f0f_b4a0,
        sget_va: 0x6f10_d190,
        pop_va: 0x6f0f_d730,
        vt_va: 0x6f96_0bac,
        rtti: ".?AVCPoFlag@NIpse@@",
    },
    IpseProxyClassSpec {
        key0: 0x5e6d_6f64,
        key1: 0x6066_706d,
        wrap_va: 0x6f0f_b470,
        sget_va: 0x6f10_d180,
        pop_va: 0x6f0f_d700,
        vt_va: 0x6f96_0c18,
        rtti: ".?AVCPoFgPulseMod@NIpse@@",
    },
    IpseProxyClassSpec {
        key0: 0x5e6c_6973,
        key1: 0x6066_636c,
        wrap_va: 0x6f0f_b440,
        sget_va: 0x6f10_d170,
        pop_va: 0x6f0f_d690,
        vt_va: 0x6f96_0cbc,
        rtti: ".?AVCPoFgLis@NIpse@@",
    },
    IpseProxyClassSpec {
        key0: 0x5e70_726f,
        key1: 0x606c_6e6b,
        wrap_va: 0x6f0f_b4d0,
        sget_va: 0x6f11_dce0,
        pop_va: 0x6f0f_d7a0,
        vt_va: 0x6f96_0d1c,
        rtti: ".?AVCPoLink@NIpse@@",
    },
    IpseProxyClassSpec {
        key0: 0x5e6c_6973,
        key1: 0x606c_6b6c,
        wrap_va: 0x6f0f_b500,
        sget_va: 0x6f11_dcf0,
        pop_va: 0x6f0f_d7d0,
        vt_va: 0x6f96_0d7c,
        rtti: ".?AVCPoLkLis@NIpse@@",
    },
];

/// slot17 尾委托核 `FUN_6f0f3470` 22 条站表（G5.b）。
pub const LEND_EVENT_CORE_BODY: (u32, u32) = (FN_LEND_EVENT_CORE_6F0F3470, 0x6f0f_34b7);
pub const LEND_EVENT_CORE_INSNS: usize = 22;
pub const LEND_EVENT_CORE_E8_CALLERS: [u32; 1] = [LEND_WRAPPER_TAIL_SITE];
pub const LEND_EVENT_CORE_Q_SLOTS: [u32; 2] = [0x14, 0x18];
pub const LEND_EVENT_CORE_KIND_IMM: u32 = 2;
pub const FN_IPSE_EVENT_ENQUEUE_6F107F80: u32 = 0x6f10_7f80;
/// `FUN_6f0f3470` 站三件：`mov ecx,[0x6fbc5fb0]` (`0x6f0f3499`)／`push 2` (`0x6f0f34a3`)／`call 0x6f107f80` (`0x6f0f34ac`)。
pub const LEND_EVENT_CORE_SITES: [u32; 3] = [0x6f0f_3499, 0x6f0f_34a3, 0x6f0f_34ac];
/// 复用 `LEND_MANAGER_SLOT` (`0x6fbc5fb0`) 单源校验锚。
pub const LEND_EVENT_CORE_MGR_SLOT: u32 = LEND_MANAGER_SLOT;

/// 共用句柄层引用锚（`e0231.md` R191 TIMER-EV4 ④：195R＋1W `0x6f02d620`∈`FUN_6f02d4d0` 0xdcB ctor；
/// 拥有者槽 `0x6fbe40a4` 4 写站＋析构 `FUN_6f02e3c0`）。**产品句柄解析单源保持
/// `game_hud::portrait::handle_pool`，本模块不复制句柄层。**
pub const HANDLE_TABLE_CTOR_6F02D4D0: u32 = 0x6f02_d4d0;
pub const HANDLE_TABLE_WRITE_SITE_6F02D620: u32 = 0x6f02_d620;
pub const HANDLE_TABLE_OWNER_SLOT_6FBE40A4: u32 = 0x6fbe_40a4;
pub const HANDLE_TABLE_DTOR_6F02E3C0: u32 = 0x6f02_e3c0;

/// C-B34：`FUN_6f0f3470` 栈三元组 `{[q+0x14], [q+0x18], 0}`（`q==0` 填 `{-1, -1, 0}`）纯函数转录。
#[inline]
pub fn lend_event_triple_6f0f3470(q_pair: Option<[u32; 2]>) -> [u32; 3] {
    match q_pair {
        Some([a, b]) => [a, b, 0],
        None => [0xffff_ffff, 0xffff_ffff, 0],
    }
}

// ===== C-B35（G6）：'Ablr'/'Acrg'/'Babr' 引擎语义名闭合＋IS_IN_CARGO＋全 MPQ 带界 =====

/// `[unit+0x5c] bit4 (0x10)` 业务名最终定谳：**`IS_IN_CARGO`**（在载具/装载内标志；与
/// `UNIT_FLAG_GATE_0X10` 同源，清零 C-B16/C-B29 语义名沿留注记）。
pub const UNIT_FLAG_IS_IN_CARGO: u32 = UNIT_FLAG_GATE_0X10;
/// 能力父 tag `'abil'` (`0x6162696c`) 与光环 buff 父 tag `'BAUR'` (`0x42415552`)。
pub const ABILITY_PARENT_TAG_ABIL: u32 = 0x6162_696c;
pub const BUFF_PARENT_TAG_BAUR: u32 = 0x4241_5552;

/// C-B35：Agile 注册桩→工厂单例→实例 vt→MSVC RTTI 完整身份记录。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AbilityEngineIdentity {
    pub key: u32,
    pub key_str: &'static str,
    pub reg_stub_va: u32,
    pub singleton_va: u32,
    pub parent_tag: u32,
    pub parent_tag_str: &'static str,
    pub init_site_va: u32,
    pub generator_vt_va: u32,
    pub generator_rtti: &'static str,
    pub instance_vt_va: u32,
    pub instance_slot7_va: u32,
    pub instance_rtti: &'static str,
}

/// C-B35：`'Ablr'`/`'Acrg'`/`'Babr'` 三件引擎侧 MSVC RTTI 定谳表（G6 全钉）。
pub const BLIGHT_ABILITY_ENGINE_IDENTITIES: [AbilityEngineIdentity; 3] = [
    AbilityEngineIdentity {
        key: ABILITY_KEY_ABLR,
        key_str: "Ablr",
        reg_stub_va: 0x6f40_d560,
        singleton_va: 0x6fbe_705c,
        parent_tag: ABILITY_PARENT_TAG_ABIL,
        parent_tag_str: "abil",
        init_site_va: 0x6f00_9cb6,
        generator_vt_va: 0x6f99_bc40,
        generator_rtti: ".?AV?$InstanceGenerator@VCAbilityBlightRegen@@@@",
        instance_vt_va: 0x6f99_bc50,
        instance_slot7_va: 0x6f3f_cdb0,
        instance_rtti: ".?AVCAbilityBlightRegen@@",
    },
    AbilityEngineIdentity {
        key: ABILITY_KEY_ACRG,
        key_str: "Acrg",
        reg_stub_va: 0x6f58_bd10,
        singleton_va: 0x6fbe_a814,
        parent_tag: ABILITY_PARENT_TAG_ABIL,
        parent_tag_str: "abil",
        init_site_va: 0x6f01_0256,
        generator_vt_va: 0x6fa1_3324,
        generator_rtti: ".?AV?$InstanceGenerator@VCAbilityCargo@@@@",
        instance_vt_va: 0x6fa1_3334,
        instance_slot7_va: 0x6f57_e570,
        instance_rtti: ".?AVCAbilityCargo@@",
    },
    AbilityEngineIdentity {
        key: ABILITY_KEY_BABR,
        key_str: "Babr",
        reg_stub_va: 0x6f40_dcc0,
        singleton_va: 0x6fbe_6f50,
        parent_tag: BUFF_PARENT_TAG_BAUR,
        parent_tag_str: "BAUR",
        init_site_va: 0x6f00_a7f6,
        generator_vt_va: 0x6f99_9d8c,
        generator_rtti: ".?AV?$InstanceGenerator@VCBuffAuraBlightRegen@@@@",
        instance_vt_va: 0x6f99_9d9c,
        instance_slot7_va: 0x6f3f_d160,
        instance_rtti: ".?AVCBuffAuraBlightRegen@@",
    },
];

/// C-B35：`IS_IN_CARGO` (`bit4`) 与 `'Ablr'` 消费宿主类虚槽锚。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostVtableSlotAnchor {
    pub label: &'static str,
    pub vt_va: u32,
    pub slot_idx: u32,
    pub method_va: u32,
    pub rtti: &'static str,
}

/// C-B35：13 项宿主类虚槽 RTTI 锚全表（G6.consumers 13/13 全钉）。
pub const CARGO_AND_BLIGHT_REGEN_HOST_SLOTS: [HostVtableSlotAnchor; 13] = [
    HostVtableSlotAnchor {
        label: "CAbilitySoulTrapped::slot189 (set bit4)",
        vt_va: 0x6f9d_f0f0,
        slot_idx: 189,
        method_va: 0x6f4f_a550,
        rtti: ".?AVCAbilitySoulTrapped@@",
    },
    HostVtableSlotAnchor {
        label: "CAbilitySoulTrapped::slot41 (clear bit4)",
        vt_va: 0x6f9d_f0f0,
        slot_idx: 41,
        method_va: 0x6f4e_2900,
        rtti: ".?AVCAbilitySoulTrapped@@",
    },
    HostVtableSlotAnchor {
        label: "CAbilityCargoHold::slot195 (clear bit4)",
        vt_va: 0x6f9b_5580,
        slot_idx: 195,
        method_va: 0x6f57_dac0,
        rtti: ".?AVCAbilityCargoHold@@",
    },
    HostVtableSlotAnchor {
        label: "CAbilityBunker::slot195 (clear bit4)",
        vt_va: 0x6f9c_74ac,
        slot_idx: 195,
        method_va: 0x6f57_dac0,
        rtti: ".?AVCAbilityBunker@@",
    },
    HostVtableSlotAnchor {
        label: "CAbilityEntangleCargo::slot195 (clear bit4)",
        vt_va: 0x6f9f_7ea0,
        slot_idx: 195,
        method_va: 0x6f57_dac0,
        rtti: ".?AVCAbilityEntangleCargo@@",
    },
    HostVtableSlotAnchor {
        label: "CAbilityDevourCargo::slot195 (clear bit4)",
        vt_va: 0x6fa1_bac4,
        slot_idx: 195,
        method_va: 0x6f57_dac0,
        rtti: ".?AVCAbilityDevourCargo@@",
    },
    HostVtableSlotAnchor {
        label: "CAbilityMeatCargo::slot195 (clear bit4)",
        vt_va: 0x6fa4_0e70,
        slot_idx: 195,
        method_va: 0x6f57_dac0,
        rtti: ".?AVCAbilityMeatCargo@@",
    },
    HostVtableSlotAnchor {
        label: "CAbilityCargoLoad::slot265 (->0x6f582330->set)",
        vt_va: 0x6fa1_3a9c,
        slot_idx: 265,
        method_va: 0x6f56_d8d0,
        rtti: ".?AVCAbilityCargoLoad@@",
    },
    HostVtableSlotAnchor {
        label: "CAbilityExhume::slot266 (->0x6f582330->set)",
        vt_va: 0x6fa2_7f28,
        slot_idx: 266,
        method_va: 0x6f5b_94b0,
        rtti: ".?AVCAbilityExhume@@",
    },
    HostVtableSlotAnchor {
        label: "CAbilityMeatLoad::slot265 (->0x6f582330->set)",
        vt_va: 0x6fa4_15b8,
        slot_idx: 265,
        method_va: 0x6f61_29e0,
        rtti: ".?AVCAbilityMeatLoad@@",
    },
    HostVtableSlotAnchor {
        label: "CAbilityAuraBlightRegen::slot208 (Ablr)",
        vt_va: 0x6f99_a7f4,
        slot_idx: 208,
        method_va: 0x6f3e_1690,
        rtti: ".?AVCAbilityAuraBlightRegen@@",
    },
    HostVtableSlotAnchor {
        label: "CBuffUnsummon::slot207 (Ablr imm)",
        vt_va: 0x6fa0_c470,
        slot_idx: 207,
        method_va: 0x6f57_08f0,
        rtti: ".?AVCBuffUnsummon@@",
    },
    HostVtableSlotAnchor {
        label: "CBuffUnsummon::slot213 (Ablr imm)",
        vt_va: 0x6fa0_c470,
        slot_idx: 213,
        method_va: 0x6f58_0260,
        rtti: ".?AVCBuffUnsummon@@",
    },
];

/// C-B35：四 MPQ 全文本/表格语料扩扫带界（E-0130 覆盖序；突破 EV5 23 件名面界，全部 `.slk`/`.txt`/`.j`/`.ai` 100% 解码）。
pub const FULL_MPQ_TEXT_SCAN_TOTAL: usize = 534;
pub const FULL_MPQ_TEXT_SCAN_DECODED: usize = 521;
pub const FULL_MPQ_TEXT_SCAN_SKIPPED: usize = 13;
/// 按扩展名分布 `(ext, total, decoded)`（跳过 13 件均为 `EXPLODE_DELEGATED` 之 `.fdf` 12＋`.ini` 1）。
pub const FULL_MPQ_TEXT_SCAN_EXT_COUNTS: [(&str, usize, usize); 6] = [
    (".slk", 63, 63),
    (".txt", 160, 160),
    (".ini", 1, 0),
    (".j", 5, 5),
    (".ai", 219, 219),
    (".fdf", 86, 74),
];
/// `'Babr'` 全 MPQ 精确命中 4 档（EV5 三档＋新增 `Units\AbilityData.slk` Y181）。
pub const BABR_FULL_MPQ_HIT_FILES: [&str; 4] = [
    "Units\\AbilityBuffData.slk",
    "Units\\AbilityData.slk",
    "Units\\UndeadAbilityFunc.txt",
    "Units\\UndeadAbilityStrings.txt",
];
/// `Units\AbilityData.slk` row Y181：雕像荒芜光环 `'Aabr'` 引用 `BuffID1='Babr'`（S4 钉齐）。
pub const BABR_ABILITY_DATA_ROW: u32 = 181;
pub const BABR_ABILITY_DATA_ALIAS: &str = "Aabr";
pub const BABR_ABILITY_DATA_CODE: &str = "Aabr";
pub const BABR_ABILITY_DATA_COMMENTS: &str = "Aura - Regeneration (Statue)";
pub const BABR_ABILITY_DATA_SORT: &str = "unit";
pub const BABR_ABILITY_DATA_BUFF_ID1: &str = "Babr";
/// `'Ablr'`/`'Acrg'` 全 521 档精确 0 命中定谳（`'Acrg'` 不区分大小写异形仅 3 档 `'ACrg'` 火焰雨）。
pub const ABLR_FULL_MPQ_EXACT_HITS: usize = 0;
pub const ABLR_FULL_MPQ_CI_OTHER_HITS: usize = 0;
pub const ACRG_FULL_MPQ_EXACT_HITS: usize = 0;
pub const ACRG_FULL_MPQ_CI_OTHER_HITS: usize = 3;
