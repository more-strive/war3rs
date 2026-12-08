//! E-0319 增补 Q8B-EV4 §④⑥＋Q8B-EV5 §①⑦⑧：回合同步存储 CTurnsSyncStore（泵链被调六件、
//! SaveComplete 双表聚合门＋两触发源、三级 RTTI 继承链与 11 槽虚表、内联缓存初始化与两段无重释
//! 析构）与提供者 0x1f 回灌域（契约 C28/C30＋C31/C37/C38；2026-12-08 Q8B-W3/Q8B-W4 纯消费写码窗）。
//!
//! 证据锚：
//! - `evidence/summaries/e0319q8d-ev4-static.txt`（B4/B6 段，58/58 PASS）；
//! - `evidence/summaries/e0319q8e-ev5-static.txt`（G1/G7/G8 段，52/52 PASS，sha256
//!   `722f9c9e2e8a06231ad667113b71470cab8021b849a5c9b8aca693ad9861b3e6`）；
//! - `E-0231` 事实F3/F4/H 对拍全符；`E-0219` 增补二在档命中即引。
//!
//! 勘误候选订正承载（旧证原文不动归归属窗，EV5 G1 定谳）：
//! - EV4 `host_of(0x6f30f109)` 命中 `img.anchor_vas` 伪锚 `0x6f30f0c8`（恰落于
//!   `0x6f30f0c5 mov ebx, dword ptr [edi + 0x2cc]` +3 字节）：真实 CC 边界起址为
//!   **`FUN_6f30f040`**（215B/72 条 `ret 4`，`fastcall ecx=member_id, edx=ok_flag,
//!   [ebp+8]=slot`）；
//! - EV4 B4「`mov [ebp-0x28], 0x6f986ac4` ＝事件名」订正为 `0x6f986ac4` ＝
//!   `.?AVCNetEventSaveComplete@@` vtable（`COL=0x6fa82e98`, slots `[0x6f031fb0, 0x6f3068e0]`），
//!   旧 [`SAVE_COMPLETE_EVENT_NAME_VA`] 保留兼容别名指向同址；
//! - SaveComplete 站 callers 订正为 `FUN_6f30f040`（`0x6f30f109`）＋`FUN_6f310c80`。

// ===== C28：泵链被调六件（EV4 §④＋EV5 G1 订正；E-0231 F3 对拍）=====

/// `CNetEventSaveComplete` vtable `0x6f986ac4`（EV5 G1 订正：非事件名字符串，
/// `COL=0x6fa82e98`, `slots=[0x6f031fb0, 0x6f3068e0]`）。
pub const SAVECOMPLETE_VTABLE_VA: u32 = 0x6f98_6ac4;
/// `CNetEventSaveComplete` COL 标签。
pub const SAVECOMPLETE_VTABLE_COL: u32 = 0x6fa8_2e98;
/// `CNetEventSaveComplete` RTTI 修饰名。
pub const SAVECOMPLETE_VTABLE_RTTI: &str = ".?AVCNetEventSaveComplete@@";
/// `CNetEventSaveComplete` vtable 两槽。
pub const SAVECOMPLETE_VTABLE_SLOTS: [u32; 2] = [0x6f03_1fb0, 0x6f30_68e0];
/// 兼容旧名别名（指向 [`SAVECOMPLETE_VTABLE_VA`]；EV5 G1 已订正其非事件名字符串）。
pub const SAVE_COMPLETE_EVENT_NAME_VA: u32 = SAVECOMPLETE_VTABLE_VA;
/// SaveComplete 站 VA（177B/49 条 ret 8；callers＝{FUN_6f30f040〔EV5 G1 订正〕, FUN_6f310c80}）。
pub const FN_SAVE_COMPLETE_STATION: u32 = 0x6f30_b460;
/// 事件派发 FUN_6f30ada0。
pub const FN_EVENT_DISPATCH: u32 = 0x6f30_ada0;

/// SaveComplete 事件域七字段（EV4 §④ 新录＋EV5 G1 订正：+0 为 `CNetEventSaveComplete`
/// vtable；键值与 `crate::netsession::va::KEY_SAVE_COMPLETE` 同源＝套件对拍锁）。
pub const SAVE_COMPLETE_EVENT_FIELDS: [(&str, u32); 7] = [
    (
        "CNetEventSaveComplete vtable（EV5 订正非事件名串）",
        0x6f98_6ac4,
    ),
    ("事件键（CNetEventSaveComplete）", 0x4009_0096),
    ("slot=[ebp+8]", 0x0000_0008),
    ("参数=[ebp+0xc]", 0x0000_000c),
    ("旧旗（[rec+0x2e4] 清前读）", 0x2e4),
    ("预算域清零（[rec+0x2e0]）", 0x2e0),
    ("恢复旗清零（[rec+0x2e4]）", 0x2e4),
];

/// CTurnsSyncStore 构造体 FUN_6f3023c0（145B/43 条；EV4 §④ 双 vt 值新录）。
pub const FN_TURNS_SYNC_STORE_CTOR: u32 = 0x6f30_23c0;
/// 构造中段换装 vt（slot0 三实参初始化经 `[0x6f973210]`）。
pub const TURNS_SYNC_STORE_VT_INIT: u32 = 0x6f97_3210;
/// 终 vt（构造完成；类身份沿留）。
pub const TURNS_SYNC_STORE_VT_FINAL: u32 = 0x6f98_6848;
/// 构造尾头占位 FUN_6f8409a0。
pub const FN_HEADER_PLACEHOLDER: u32 = 0x6f84_09a0;

/// 构造步序（EV4 §④；E-0231「换 vftable 直名」对拍）。
pub const CTOR_STEPS: [&str; 5] = [
    "零初 {+4,+8,+0xc,+0x10}",
    "[+0x14]=-1",
    "vt 换装 [this]=0x6f973210",
    "call [0x6f973210] slot0 三实参初始化",
    "终 vt [this]=0x6f986848＋FUN_6f8409a0 头占位",
];

/// 构造零初域与哨兵偏移（EV4 §④）。
pub mod ctor_layout {
    /// 零初字段集。
    pub const ZERO_FIELDS: [u32; 4] = [0x4, 0x8, 0xc, 0x10];
    /// `[+0x14]` 初值＝-1。
    pub const FIELD_14_INIT: i32 = -1;
}

/// FUN_6f304920 写 dword 薄转发（14B/7 条）：`push esi; push [edx]; mov esi,ecx;
/// call FUN_6f04e1d0; mov eax,esi; pop esi; ret`——ecx=cache、edx=&value；
/// FUN_6f04e1d0＝写 dword 原语（E-0219 增补二对拍；`save::content::prim_va::
/// FN_WRITE_DWORD` 同体）。
pub const FN_WRITE_DWORD_THIN: u32 = 0x6f30_4920;
/// 写 dword 原语 VA（薄转发被调）。
pub const FN_WRITE_DWORD_PRIM: u32 = 0x6f04_e1d0;

/// FUN_6f840bd0 冲刷发送体（100B/41 条）。
pub const FN_FLUSH_SEND: u32 = 0x6f84_0bd0;
/// 读出槽（`[this] vt+0x24`——EV4 §④ 实测；E-0231「[this+0x2b4]→vt+0x44」读法
/// ＝勘误候选归归属窗，全形零 2b4 站）。
pub const FLUSH_READ_VT_SLOT: u32 = 0x24;
/// 头占位字节数（`[buf+5]`／`[len−5]`）。
pub const FLUSH_HEADER_PLACEHOLDER: u32 = 5;
/// 载荷上限（`载荷>0x60` 断言）。
pub const FLUSH_PAYLOAD_LIMIT: u32 = 0x60;
/// 断言码（FUN_6f120622(0x57)＝Ordinal_465——fail-fast 面）。
pub const FLUSH_ASSERT_CODE: u32 = 0x57;
/// 断言原语 FUN_6f120622。
pub const FN_ASSERT_ORDINAL: u32 = 0x6f12_0622;
/// 子系统选择码（FUN_6f04efb0(0xe)）。
pub const FLUSH_SUBSYSTEM: u32 = 0xe;
/// 子系统选择体 FUN_6f04efb0。
pub const FN_FLUSH_SUBSYSTEM: u32 = 0x6f04_efb0;
/// 发送体 FUN_6f851e20。
pub const FN_FLUSH_TRANSMIT: u32 = 0x6f85_1e20;

/// FUN_6f840bd0 冲刷发送决策结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlushSendOutcome {
    /// 零载荷早退（头占位后 `len−5==0`）。
    EmptyPayload,
    /// 载荷>0x60 断言（FUN_6f120622(0x57)=Ordinal_465）。
    PayloadAssert {
        /// 超限载荷字节数。
        payload: u32,
    },
    /// 发送（FUN_6f04efb0(0xe) 子系统 → FUN_6f851e20）。
    Sent {
        /// 载荷字节数。
        payload: u32,
    },
}

/// 冲刷发送决策转录（EV4 §④ 逐句）：`[this]` vt→`call [vt+0x24]` 读出 {len,buf} →
/// 头占位 +5 → 零载荷早退 → 载荷>0x60 断言 → FUN_6f04efb0(0xe) → FUN_6f851e20 发送。
/// `total_len`＝vt+0x24 读出的 len。
pub fn flush_send_walk(total_len: u32) -> FlushSendOutcome {
    let Some(payload) = total_len.checked_sub(FLUSH_HEADER_PLACEHOLDER) else {
        return FlushSendOutcome::EmptyPayload;
    };
    if payload == 0 {
        return FlushSendOutcome::EmptyPayload;
    }
    if payload > FLUSH_PAYLOAD_LIMIT {
        return FlushSendOutcome::PayloadAssert { payload };
    }
    FlushSendOutcome::Sent { payload }
}

/// FUN_6f3041c0 析构体（131B/46 条；EV4 §④ 两段 vt 值新录；E-0231「析构」对拍）。
pub const FN_DTOR_TWO_PHASE: u32 = 0x6f30_41c0;
/// 段1 vt（CTurnsSyncStore 构造中段同值）。
pub const DTOR_PHASE1_VT: u32 = 0x6f97_3210;
/// 段1 清理原语槽。
pub const DTOR_PHASE1_CLEANUP_SLOT: u32 = 0x6f97_3214;
/// 段2 vt（CDataStoreCache<1460> 基）。
pub const DTOR_PHASE2_VT: u32 = 0x6f95_211c;
/// 段2 清理原语槽。
pub const DTOR_PHASE2_CLEANUP_SLOT: u32 = 0x6f95_2120;
/// 两段门字段（`[+0xc]≠-1` 才调该段清理原语，三实参）。
pub const DTOR_CLEANUP_GATE_FIELD: u32 = 0xc;

/// 析构两段决策转录：`[this]=0x6f973210`→`[+0xc]≠-1` 时 `[0x6f973214]` 三实参清理 →
/// `[this]=0x6f95211c`→`[+0xc]≠-1` 时 `[0x6f952120]` 三实参清理。两段门各读 `[+0xc]`
/// （段1 清理与段2 门之间无证据交互面＝沿留；按同字段两次判机械转录），返
/// `(段1 清理执行, 段2 清理执行)`。
pub fn dtor_two_phase_walk(field_0xc: i32) -> (bool, bool) {
    let gate = field_0xc != -1;
    (gate, gate)
}

/// FUN_6f3130c0 回合哈希折叠体（179B/54 条；E-0219 增补二 asm 全解在档命中即引——
/// 本窗关键站钉全在体：0x17ab 常量/DAT_6fbe40a4 域/FUN_6f3131a0 RNG 项/FUN_6f025d00
/// 枚举折叠/FUN_6f3071d0 覆写门；产品哈希值承载＝replay::recorder 宿主供给面）。
pub const FN_TURN_HASH_FOLD: u32 = 0x6f31_30c0;

// ===== C30：FUN_6f310f50 提供者 0x1f 回灌（EV4 §⑥；E-0231 读法逐条对拍全符）=====

/// FUN_6f310f50 提供者回灌体（498B/110 条）。唯一入口＝E9 尾跳 `0x6f3124ba`∈
/// FUN_6f312490（三通道恰此一站；E-0231 F4 定谳：会话活→[env+0x1c78] vt+0x1c，
/// 否则 FUN_6f310f50）。
pub const FN_PROVIDER_REFILL: u32 = 0x6f31_0f50;
/// 唯一入口尾跳站。
pub const REFILL_UNIQUE_ENTRY_JMP: u32 = 0x6f31_24ba;
/// 入口宿主（提供者泵 FUN_6f312490）。
pub const FN_PROVIDER_PUMP_HOST: u32 = 0x6f31_2490;

/// 回灌装链参数：FUN_6f30ba60(session, `0x1f`, &record, push `2`)＝0x1f 记录 mode 2。
pub const REFILL_RECORD_KIND: u32 = 0x1f;
pub const REFILL_MODE: u32 = 2;
/// 装链体 FUN_6f30ba60。
pub const FN_LINK_RECORD: u32 = 0x6f30_ba60;

/// 回灌 record 构造/收口族（vt `0x6f95211c`）。
pub const REFILL_RECORD_VT: u32 = 0x6f95_211c;
/// record 构造体 A（FUN_6f83f8e0）。
pub const FN_REFILL_RECORD_CTOR_A: u32 = 0x6f83_f8e0;
/// record 构造体 B（FUN_6f83f2f0）。
pub const FN_REFILL_RECORD_CTOR_B: u32 = 0x6f83_f2f0;
/// record 收口体（FUN_6f83f660）。
pub const FN_REFILL_RECORD_CLOSE: u32 = 0x6f83_f660;
/// 回灌拷贝体（FUN_6f771a66）。
pub const FN_REFILL_COPY: u32 = 0x6f77_1a66;
/// 归一槽 FUN_6f30c560（`ecx=&rec+0x290`、arg=`[rec+0x2dc]` byte）。
pub const FN_NORMALIZE_SLOT: u32 = 0x6f30_c560;
/// 归一槽实参字段。
pub const NORMALIZE_SLOT_ARG_FIELD: u32 = 0x2dc;
/// 归一槽出参偏移。
pub const NORMALIZE_SLOT_OUT: u32 = 0x290;

/// env 相对偏移（EV4 §⑥；slotrec＝`[esi+0x610]*0x304` 记录带 stride＝E-0213 面三 canon）。
pub mod refill_offsets {
    /// 本机槽（`[esi+0x610]`）。
    pub const LOCAL_SLOT: u32 = 0x610;
    /// 记录带 stride。
    pub const SLOT_STRIDE: u32 = 0x304;
    /// 预算域（`[rec+0x2ec]>0` 早退门）。
    pub const BUDGET_2EC: u32 = 0x2ec;
    /// slot0 预算槽（＝0xfd4+0x3fc）。
    pub const SLOT0_BUDGET: u32 = 0x13d0;
    /// 他槽预算槽。
    pub const SLOT_BUDGET: u32 = 0xfd4;
    /// slot 差别乘数（sete→imul 0x3fc）。
    pub const SLOT_DIFF_IMUL: u32 = 0x3fc;
    /// 提供者槽（`[esi+0x1c78]`；`vt+0x24` 读出）。
    pub const PROVIDER_SLOT: u32 = 0x1c78;
    /// 游标基线（`[esi+0x2244]`）。
    pub const CURSOR_BASELINE: u32 = 0x2244;
}

/// FUN_6f310f50 回灌决策结果（体序＝EV4 §⑥ 逐句；门条件机械面照录，业务语义
/// 解释不发明）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderRefillOutcome {
    /// 预算门①：`[rec+0x2ec]>0` → 早退。
    BudgetRemainder,
    /// 预算门②：槽预算≠0 → 早退（slot0=`[esi+0x13d0]`／他槽=`[esi+0xfd4]`——
    /// sete→imul 0x3fc 差别门）。
    SlotBudgetSet {
        /// 差别门形（true＝slot0 形）。
        slot0: bool,
        /// 槽预算读数。
        value: u32,
    },
    /// 游标门：提供者游标（vt+0x24 读出 −0x41c）`<=` `[esi+0x2244]` → 早退。
    CursorNotAdvanced {
        /// 提供者游标读数。
        cursor: u32,
        /// 基线读数。
        baseline: u32,
    },
    /// 回灌执行：游标差量＝`[cursor]−[esi+0x2244]` 装记录 → FUN_6f771a66 拷贝 →
    /// FUN_6f83f660 收口 → 提供者 vt+0x1c 槽7 通知 → FUN_6f30ba60(session,0x1f,&record,2)；
    /// record 构造（FUN_6f83f8e0/6f83f2f0，vt 0x6f95211c）→ FUN_6f30c560 归一槽 →
    /// `[ebp-0x428]==-1` 哨兵免清理。
    Refilled {
        /// 游标差量。
        delta: u32,
    },
}

/// 回灌决策转录（EV4 §⑥；`local_slot`＝slot==0 差别门形选择——slot==0 读
/// `[esi+0x13d0]`、他槽读 `[esi+0xfd4]`；`slot_budget`＝选中形读数）。
pub fn provider_refill_walk(
    local_slot: bool,
    budget_2ec: u32,
    slot_budget: u32,
    provider_cursor: u32,
    baseline_2244: u32,
) -> ProviderRefillOutcome {
    if budget_2ec > 0 {
        return ProviderRefillOutcome::BudgetRemainder;
    }
    if slot_budget != 0 {
        return ProviderRefillOutcome::SlotBudgetSet {
            slot0: local_slot,
            value: slot_budget,
        };
    }
    if provider_cursor <= baseline_2244 {
        return ProviderRefillOutcome::CursorNotAdvanced {
            cursor: provider_cursor,
            baseline: baseline_2244,
        };
    }
    ProviderRefillOutcome::Refilled {
        delta: provider_cursor - baseline_2244,
    }
}

/// slot 差别门形选择（sete→imul 0x3fc 机械面）：slot==0 → 0x3fc 偏移（读
/// `[esi+0x13d0]`）；slot≠0 → 基偏移（读 `[esi+0xfd4]`）。返回选中槽预算偏移。
pub fn refill_slot_budget_offset(local_slot: bool) -> u32 {
    if local_slot {
        refill_offsets::SLOT0_BUDGET
    } else {
        refill_offsets::SLOT_BUDGET
    }
}

// ===== C31：SaveComplete 双表聚合门（EV5 G1：FUN_6f30f040 / FUN_6f30c230 / 两触发源）=====

/// SaveComplete 聚合门真体 `FUN_6f30f040`（215B/72 条 `ret 4`；`fastcall ecx=member_id,
/// edx=ok_flag, [ebp+8]=slot`；EV5 G1 勘误订正 EV4 伪锚 `0x6f30f0c8`）。
pub const FN_SAVECOMPLETE_AGGREGATOR: u32 = 0x6f30_f040;
/// EV4 伪锚地址（恰落于 `0x6f30f0c5: mov ebx, dword ptr [edi + 0x2cc]` +3 字节）。
pub const EV4_FALSE_ANCHOR_6F30F0C8: u32 = 0x6f30_f0c8;
/// 伪锚宿主指令起址。
pub const EV4_FALSE_ANCHOR_BASE_VA: u32 = 0x6f30_f0c5;
/// `FUN_6f30f040` 调用 `FUN_6f30b460` 站。
pub const FN_SAVECOMPLETE_STATION_CALL_SITE: u32 = 0x6f30_f109;
/// 成员表 bit7 分表查项体 `FUN_6f30c230`（54B/23 条 `ret 4`）。
pub const FN_SAVECOMPLETE_LOOKUP: u32 = 0x6f30_c230;
/// 触发源① SaveComplete 响应包处理器 `FUN_6f251800`（20B/6 条，恒返 `1`）。
pub const FN_SAVECOMPLETE_PACKET_HANDLER: u32 = 0x6f25_1800;
/// 触发源② PlayerLeave 掉线体 `FUN_6f310380`（传 `edx = 0` 记失败）。
pub const FN_PLAYER_LEAVE_DISCONNECT: u32 = 0x6f31_0380;
/// `FUN_6f30f040` E8 调用者两站（E9/imm32 零）：`(宿主名, 宿主起址, call 站址)`。
pub const SAVECOMPLETE_TRIGGER_SITES: [(&str, u32, u32); 2] = [
    ("FUN_6f251800", 0x6f25_1800, 0x6f25_1809),
    ("FUN_6f310380", 0x6f31_0380, 0x6f31_0411),
];

/// `FUN_6f30f040` / `FUN_6f30c230` / `FUN_6f251800` 字段偏移表（EV5 G1）。
pub mod save_aggregate_offsets {
    /// `FUN_6f04efb0(0xd)` 子系统号。
    pub const SUBSYSTEM_ID: u32 = 0xd;
    /// `slotrec` 步长（同 `refill_offsets::SLOT_STRIDE`）。
    pub const SLOT_STRIDE: u32 = 0x304;
    /// 待完成门 `[slotrec + 0x2e0]`（==0 早退）。
    pub const PENDING_GATE_2E0: u32 = 0x2e0;
    /// 成员表起始 `&slotrec + 0x290`（`+0x2c/+0x30` → `+0x2bc/+0x2c0`，`+0x3c/+0x40` → `+0x2cc/+0x2d0`）。
    pub const MEMBER_TABLE_BASE: u32 = 0x290;
    pub const LOW_COUNT: u32 = 0x2bc;
    pub const LOW_PTR: u32 = 0x2c0;
    pub const HIGH_COUNT: u32 = 0x2cc;
    pub const HIGH_PTR: u32 = 0x2d0;
    pub const LOOKUP_LOW_COUNT: u32 = 0x2c;
    pub const LOOKUP_LOW_PTR: u32 = 0x30;
    pub const LOOKUP_HIGH_COUNT: u32 = 0x3c;
    pub const LOOKUP_HIGH_PTR: u32 = 0x40;
    /// 成员条目已回复标志 `[item + 0x40]`。
    pub const ITEM_REPLIED_40: u32 = 0x40;
    /// 成员条目结果标志 `[item + 0x44]`。
    pub const ITEM_OK_FLAG_44: u32 = 0x44;
    /// `FUN_6f251800` 响应包字段：`[ecx+0x10]=slot, [ecx+0x15]=member_id, [ecx+0x18]=ok_flag`。
    pub const PKT_SLOT_10: u32 = 0x10;
    pub const PKT_MEMBER_ID_15: u32 = 0x15;
    pub const PKT_OK_FLAG_18: u32 = 0x18;
}

/// 成员表条目（`[item+0x40]` 已回复位、`[item+0x44]` ok_flag）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SaveMemberEntry {
    pub replied_40: u32,
    pub ok_flag_44: u32,
}

/// `FUN_6f30c230`（54B/23 条 `ret 4`）bit7 分表定位结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bit7Slot {
    /// `bit7 == 0`：低表 `[+0x2c/+0x30]`（`slotrec + 0x2bc/+0x2c0`）。
    Low(usize),
    /// `bit7 == 1`：掩 `0x7f` 后查高表 `[+0x3c/+0x40]`（`slotrec + 0x2cc/+0x2d0`）。
    High(usize),
}

/// `FUN_6f30c230`（54B/23 条 `ret 4`）bit7 分表查项逐句转录：
/// `test al, al; jns low`——bit7==1 掩 `0x7f` 查高表（越界 `jae` 返 `None`），
/// bit7==0 查低表（越界 `jae` 返 `None`）。
pub fn savecomplete_bit7_lookup(
    member_id: u8,
    low_len: usize,
    high_len: usize,
) -> Option<Bit7Slot> {
    if member_id & 0x80 != 0 {
        let idx = usize::from(member_id & 0x7f);
        (idx < high_len).then_some(Bit7Slot::High(idx))
    } else {
        let idx = usize::from(member_id);
        (idx < low_len).then_some(Bit7Slot::Low(idx))
    }
}

/// `FUN_6f30f040` SaveComplete 双表全员聚合决策结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AggregateOutcome {
    /// `session == null`（`0x6f30f05f je 0x6f30f10f`）早退。
    SessionNull,
    /// `[slotrec+0x2e0] == 0`（待完成门 `0x6f30f076 je 0x6f30f10f`）早退。
    NotPending,
    /// 遍历低表∪高表时遇任一非空项 `[item+0x40] == 0`，早退不触发 `FUN_6f30b460`。
    WaitingMoreReplies,
    /// 双表全员非空项均已回复：调 `FUN_6f30b460(session, slot, all_ok)`。
    TriggeredSaveComplete { slot: u32, all_ok: u32 },
}

/// `FUN_6f30f040`（215B/72 条 `ret 4`）逐句转录：
/// ①`session` null 早退；②`[slotrec+0x2e0]==0` 早退；③经 `FUN_6f30c230` 定位成员，
/// 若命中非空项则写 `[+0x40]=1, [+0x44]=ok_flag`（未命中仍进入聚合遍历 `0x6f30f09a`）；
/// ④`all_ok=1` 遍历低表 `[+0x2bc/+0x2c0]` ∪ 高表 `[+0x2cc/+0x2d0]`：任一非空项
/// `[+0x40]==0` 立即早退，任一非空项 `[+0x44]==0` 置 `all_ok=0` 并继续；
/// ⑤全员已回复则触发 `FUN_6f30b460(session, slot, all_ok)`。
pub fn savecomplete_aggregate_step(
    session_present: bool,
    slot: u32,
    pending_2e0: u32,
    member_id: u8,
    ok_flag: u32,
    low_table: &mut [Option<SaveMemberEntry>],
    high_table: &mut [Option<SaveMemberEntry>],
) -> AggregateOutcome {
    if !session_present {
        return AggregateOutcome::SessionNull;
    }
    if pending_2e0 == 0 {
        return AggregateOutcome::NotPending;
    }
    if let Some(target) = savecomplete_bit7_lookup(member_id, low_table.len(), high_table.len()) {
        let cell = match target {
            Bit7Slot::Low(i) => &mut low_table[i],
            Bit7Slot::High(i) => &mut high_table[i],
        };
        if let Some(item) = cell.as_mut() {
            item.replied_40 = 1;
            item.ok_flag_44 = ok_flag;
        }
    }
    let mut all_ok = 1u32;
    for cell in low_table.iter().chain(high_table.iter()) {
        let Some(item) = cell else {
            continue;
        };
        if item.replied_40 == 0 {
            return AggregateOutcome::WaitingMoreReplies;
        }
        if item.ok_flag_44 == 0 {
            all_ok = 0;
        }
    }
    AggregateOutcome::TriggeredSaveComplete { slot, all_ok }
}

/// `FUN_6f30f040` 两触发源（E8 恰 2 站）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveCompleteTriggerSource {
    /// `FUN_6f251800` 响应包处理器（`[ecx+0x10]=slot, [ecx+0x15]=member_id, [ecx+0x18]=ok_flag`，恒返 1）。
    PacketHandler {
        slot_10: u32,
        member_id_15: u8,
        ok_flag_18: u32,
    },
    /// `FUN_6f310380` PlayerLeave 掉线（固定传 `edx = 0` 记失败）。
    PlayerLeave { slot: u32, member_id: u8 },
}

/// 将两触发源解包为 `FUN_6f30f040` 的 `(member_id, ok_flag, slot)` 实参三元组。
pub fn savecomplete_trigger_args(source: SaveCompleteTriggerSource) -> (u8, u32, u32) {
    match source {
        SaveCompleteTriggerSource::PacketHandler {
            slot_10,
            member_id_15,
            ok_flag_18,
        } => (member_id_15, ok_flag_18, slot_10),
        SaveCompleteTriggerSource::PlayerLeave { slot, member_id } => (member_id, 0, slot),
    }
}

/// `FUN_6f251800`（20B/6 条）包处理器：解包调用 `FUN_6f30f040` 后恒返回 `1`。
pub fn savecomplete_packet_handle(
    session_present: bool,
    pending_2e0: u32,
    slot_10: u32,
    member_id_15: u8,
    ok_flag_18: u32,
    low_table: &mut [Option<SaveMemberEntry>],
    high_table: &mut [Option<SaveMemberEntry>],
) -> (u32, AggregateOutcome) {
    let outcome = savecomplete_aggregate_step(
        session_present,
        slot_10,
        pending_2e0,
        member_id_15,
        ok_flag_18,
        low_table,
        high_table,
    );
    (1, outcome)
}

// ===== C37：CTurnsSyncStore 三级 RTTI 继承链与 11 槽虚表（EV5 G7）=====

/// 三级单继承 RTTI 条目（均基偏移 `+0x0`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TurnsyncRttiRow {
    pub vt: u32,
    pub col: u32,
    pub td: u32,
    pub rtti: &'static str,
    pub bases: &'static [(&'static str, u32)],
}

/// `Net::CTurnsSyncStore` → `CDataStoreCache<1460>` → `CDataStore` 三级单继承链
/// （`$0FLE = 0x5b4 = 1460`；EV5 G7）。
pub const TURNSYNC_VT_CHAIN: [TurnsyncRttiRow; 3] = [
    TurnsyncRttiRow {
        vt: 0x6f98_6848,
        col: 0x6fa8_1e34,
        td: 0x6fb8_aa24,
        rtti: ".?AVCTurnsSyncStore@Net@@",
        bases: &[
            (".?AVCTurnsSyncStore@Net@@", 0),
            (".?AV?$CDataStoreCache@$0FLE@@@", 0),
            (".?AVCDataStore@@", 0),
        ],
    },
    TurnsyncRttiRow {
        vt: 0x6f97_3210,
        col: 0x6fa7_aebc,
        td: 0x6fb8_6c94,
        rtti: ".?AV?$CDataStoreCache@$0FLE@@@",
        bases: &[
            (".?AV?$CDataStoreCache@$0FLE@@@", 0),
            (".?AVCDataStore@@", 0),
        ],
    },
    TurnsyncRttiRow {
        vt: 0x6f95_211c,
        col: 0x6fa6_b4d8,
        td: 0x6fb7_a41c,
        rtti: ".?AVCDataStore@@",
        bases: &[(".?AVCDataStore@@", 0)],
    },
];

/// `Net::CTurnsSyncStore` 终虚表 11 槽（`0x6f986848`）。
pub const TURNSYNC_FINAL_VT_SLOTS: [u32; 11] = [
    0x6f25_22a0,
    0x6f25_21a0,
    0x6f04_dee0,
    0x6f25_21e0,
    0x6f30_6cd0,
    0x6f03_2c20,
    0x6f03_44b0,
    0x6f31_1ee0,
    0x6f03_2990,
    0x6f04_dc30,
    0x6f25_0f90,
];
/// `CDataStoreCache<1460>` 虚表 11 槽（`0x6f973210`）。
pub const CDATASTORE_CACHE_VT_SLOTS: [u32; 11] = [
    0x6f25_22a0,
    0x6f25_21a0,
    0x6f04_dee0,
    0x6f25_21e0,
    0x6f25_08c0,
    0x6f03_2c20,
    0x6f03_44b0,
    0x6f03_6280,
    0x6f03_2990,
    0x6f04_dc30,
    0x6f25_0f90,
];
/// `CDataStore` 基虚表 11 槽（`0x6f95211c`，与 E-0214 `e0214-rtti-vtables.txt` 逐槽对合）。
pub const CDATASTORE_VT_SLOTS: [u32; 11] = [
    0x6f04_df40,
    0x6f04_de90,
    0x6f04_dee0,
    0x6f04_def0,
    0x6f02_eda0,
    0x6f03_2c20,
    0x6f03_44b0,
    0x6f03_6280,
    0x6f03_2990,
    0x6f04_dc30,
    0x6f04_d2d0,
];
/// `CTurnsSyncStore` 相对 `CDataStoreCache<1460>` 仅覆写 2 槽：`(slot_idx, base_va, override_va)`。
pub const TURNSYNC_OVERRIDDEN_SLOTS: [(usize, u32, u32); 2] =
    [(4, 0x6f25_08c0, 0x6f30_6cd0), (7, 0x6f03_6280, 0x6f31_1ee0)];
/// `CTurnsSyncStore::slot4` scalar deleting dtor（156B/54 条 `ret 4`）。
pub const FN_TURNSYNC_SCALAR_DTOR: u32 = 0x6f30_6cd0;
/// `CTurnsSyncStore::slot7` Reset（77B/26 条）。
pub const FN_TURNSYNC_RESET: u32 = 0x6f31_1ee0;
/// `slot9 (vt+0x24) = FUN_6f04dc30` 继承自 `CDataStore`（与 EV4 `FUN_6f840bd0` 实测槽对合）。
pub const SLOT9_INHERITED_FROM_CDATASTORE: u32 = 0x6f04_dc30;

/// `FUN_6f311ee0`（`CTurnsSyncStore::slot7` Reset，77B/26 条）执行记录。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TurnsSyncResetOutcome {
    /// `[+0xc] == -1` 时清零 `+4/+0xc`。
    pub cleared_minus1_cap: bool,
    /// `[+8] > 0`（无符号）时调用了 `vt+0xc`（`slot3 = FUN_6f2521e0`）。
    pub called_slot3_vt_0c: bool,
    /// 尾跳目标（固定 `FUN_6f8409a0` 写 5B 头占位）。
    pub tail_jmp_va: u32,
}

/// `FUN_6f311ee0`（77B/26 条）逐句转录：
/// ①`[+0xc] == -1` → 清 `[+4]=0, [+0xc]=0`；
/// ②`[+8] > 0`（`jbe` 跳过）→ 调 `vt+0xc`（7 参）；
/// ③`[+0x10]=0, [+0x14]=-1` → 尾跳 `FUN_6f8409a0`。
pub fn turns_sync_store_reset(
    buf_04: &mut u32,
    pos_08: u32,
    cap_0c: &mut i32,
    size_10: &mut u32,
    read_pos_14: &mut i32,
) -> TurnsSyncResetOutcome {
    let cleared_minus1_cap = if *cap_0c == -1 {
        *buf_04 = 0;
        *cap_0c = 0;
        true
    } else {
        false
    };
    let called_slot3_vt_0c = pos_08 > 0;
    *size_10 = 0;
    *read_pos_14 = -1;
    TurnsSyncResetOutcome {
        cleared_minus1_cap,
        called_slot3_vt_0c,
        tail_jmp_va: FN_HEADER_PLACEHOLDER,
    }
}

// ===== C38：内联缓存初始化与两段无重释析构模型（EV5 G8 三体）=====

/// `[0x6f973210] slot0 = FUN_6f2522a0`（24B/9 条 `ret 0xc`，`CDataStoreCache<1460>::InternalInitialize`）。
pub const FN_INTERNAL_INITIALIZE: u32 = 0x6f25_22a0;
/// `[0x6f973214] slot1 = FUN_6f2521a0`（58B/21 条 `ret 0xc`，`CDataStoreCache<1460>::InternalDestroy`）。
pub const FN_INTERNAL_DESTROY_CACHE: u32 = 0x6f25_21a0;
/// `[0x6f952120] slot1 = FUN_6f04de90`（67B/24 条 `ret 0xc`，`CDataStore::InternalDestroy`）。
pub const FN_INTERNAL_DESTROY_BASE: u32 = 0x6f04_de90;
/// 内联缓存首址相对 `this` 偏移（`add ecx, 0x18`）。
pub const INLINE_BUFFER_BASE_OFFSET: u32 = 0x18;
/// 内联缓存容量（`$0FLE = 0x5b4 = 1460`B）。
pub const INLINE_BUFFER_CAP_5B4: u32 = 0x5b4;
/// `CDataStore.h` 源码路径串 VA（`0x6f952c38`）。
pub const CDATASTORE_H_STR_VA: u32 = 0x6f95_2c38;
/// `Storm!#403` 行号常量 `0x10a`（266）。
pub const CDATASTORE_H_ASSERT_LINE: u32 = 0x10a;

/// `CDataStore` / `CDataStoreCache<1460>` 缓冲区三字段状态（`+4 buf, +8 pos, +0xc cap`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DataStoreBufferState {
    /// 对象首址 `this`（内联缓存位于 `this + 0x18`）。
    pub this_addr: u32,
    /// `[this + 4]` 缓冲指针。
    pub buf_04: u32,
    /// `[this + 8]` 位置/偏移字段。
    pub pos_08: u32,
    /// `[this + 0xc]` 容量（`-1` 为析构跳过哨兵）。
    pub cap_0c: i32,
}

/// `FUN_6f2522a0`（24B/9 条 `ret 0xc`）逐句转录：
/// `*out_buf = this + 0x18`（内联缓存首址），`*out_cap = 0x5b4`（1460）。
pub fn internal_initialize(state: &mut DataStoreBufferState) {
    state.buf_04 = state.this_addr.wrapping_add(INLINE_BUFFER_BASE_OFFSET);
    state.cap_0c = INLINE_BUFFER_CAP_5B4 as i32;
}

/// `FUN_6f2521a0`（58B/21 条 `ret 0xc`）逐句转录：
/// `*p_buf != this + 0x18 && *p_buf != 0`（非内联堆扩容态）→ `Storm!#403(*p_buf, CDataStore.h, 0x10a, 0)`；
/// 随后置 `*p_buf = 0, *p_cap = 0`（**不写 `*p_pos`**）。返回被释放指针（若有）。
pub fn internal_destroy_cache(state: &mut DataStoreBufferState) -> Option<u32> {
    let inline_addr = state.this_addr.wrapping_add(INLINE_BUFFER_BASE_OFFSET);
    let freed = if state.buf_04 != inline_addr && state.buf_04 != 0 {
        Some(state.buf_04)
    } else {
        None
    };
    state.buf_04 = 0;
    state.cap_0c = 0;
    freed
}

/// `FUN_6f04de90`（67B/24 条 `ret 0xc`）逐句转录：
/// `*p_cap != 0 && *p_buf != 0` → `Storm!#403(*p_buf, CDataStore.h, 0x10a, 0)`；
/// 随后全清 `*p_buf = 0, *p_pos = 0, *p_cap = 0`。返回被释放指针（若有）。
pub fn internal_destroy_base(state: &mut DataStoreBufferState) -> Option<u32> {
    let freed = if state.cap_0c != 0 && state.buf_04 != 0 {
        Some(state.buf_04)
    } else {
        None
    };
    state.buf_04 = 0;
    state.pos_08 = 0;
    state.cap_0c = 0;
    freed
}

/// 两段析构（`FUN_6f3041c0` / `FUN_6f306cd0`）组合观测结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TwoPhaseDtorOutcome {
    pub phase1_entered: bool,
    pub phase1_freed: Option<u32>,
    pub phase2_entered: bool,
    pub phase2_freed: Option<u32>,
    /// 仅 `FUN_6f306cd0` scalar deleting dtor 在 `(flags & 1) != 0` 时对 `this` 调 `Storm!#403`。
    pub self_deleted: bool,
}

/// 两段无重释析构组合（`FUN_6f3041c0` 131B）：
/// 段1 `vt=0x6f973210`：`[+0xc] != -1` → `FUN_6f2521a0`（非内联堆释放＋清 buf/cap，留 pos）；
/// 段2 `vt=0x6f95211c`：`[+0xc] != -1` → `FUN_6f04de90`（见 `cap == 0` 免二次释放，补清 pos）。
pub fn turns_sync_store_two_phase_dtor(state: &mut DataStoreBufferState) -> TwoPhaseDtorOutcome {
    let (phase1_entered, phase1_freed) = if state.cap_0c != -1 {
        (true, internal_destroy_cache(state))
    } else {
        (false, None)
    };
    let (phase2_entered, phase2_freed) = if state.cap_0c != -1 {
        (true, internal_destroy_base(state))
    } else {
        (false, None)
    };
    TwoPhaseDtorOutcome {
        phase1_entered,
        phase1_freed,
        phase2_entered,
        phase2_freed,
        self_deleted: false,
    }
}

/// `FUN_6f306cd0`（`CTurnsSyncStore::slot4` scalar deleting dtor，156B）：
/// 两段析构 `0x6f973210 → 0x6f95211c` ＋ `(deleting_flags & 1) != 0` 调 `Storm!#403(this, "delete", -1, 0)`。
pub fn turns_sync_store_scalar_dtor(
    state: &mut DataStoreBufferState,
    deleting_flags: u32,
) -> TwoPhaseDtorOutcome {
    let mut out = turns_sync_store_two_phase_dtor(state);
    out.self_deleted = (deleting_flags & 1) != 0;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c31_savecomplete_bit7_and_aggregate() {
        assert_eq!(savecomplete_bit7_lookup(0, 2, 2), Some(Bit7Slot::Low(0)));
        assert_eq!(savecomplete_bit7_lookup(1, 2, 2), Some(Bit7Slot::Low(1)));
        assert_eq!(savecomplete_bit7_lookup(2, 2, 2), None);
        assert_eq!(
            savecomplete_bit7_lookup(0x80, 2, 2),
            Some(Bit7Slot::High(0))
        );
        assert_eq!(
            savecomplete_bit7_lookup(0x81, 2, 2),
            Some(Bit7Slot::High(1))
        );
        assert_eq!(savecomplete_bit7_lookup(0x82, 2, 2), None);

        let mut low = [Some(SaveMemberEntry::default()), None];
        let mut high = [Some(SaveMemberEntry::default())];
        // session null / pending==0 早退。
        assert_eq!(
            savecomplete_aggregate_step(false, 2, 1, 0, 1, &mut low, &mut high),
            AggregateOutcome::SessionNull
        );
        assert_eq!(
            savecomplete_aggregate_step(true, 2, 0, 0, 1, &mut low, &mut high),
            AggregateOutcome::NotPending
        );
        // 成员 0 回复 ok=1：高表成员 0x80 未回复 → WaitingMoreReplies。
        let (ret, out1) = savecomplete_packet_handle(true, 1, 2, 0, 1, &mut low, &mut high);
        assert_eq!(ret, 1);
        assert_eq!(out1, AggregateOutcome::WaitingMoreReplies);
        assert_eq!(low[0].unwrap().replied_40, 1);
        assert_eq!(low[0].unwrap().ok_flag_44, 1);

        // 成员 0x80 掉线（FUN_6f310380 传 ok=0）→ 全员已回复，all_ok=0 触发 SaveComplete。
        let (mid, ok, sl) = savecomplete_trigger_args(SaveCompleteTriggerSource::PlayerLeave {
            slot: 2,
            member_id: 0x80,
        });
        assert_eq!((mid, ok, sl), (0x80, 0, 2));
        assert_eq!(
            savecomplete_aggregate_step(true, sl, 1, mid, ok, &mut low, &mut high),
            AggregateOutcome::TriggeredSaveComplete { slot: 2, all_ok: 0 }
        );
    }

    #[test]
    fn c37_c38_inheritance_reset_and_no_double_free_dtor() {
        // C37：仅覆写 slot4 与 slot7，slot9 继承自 CDataStore。
        let mut diffs = Vec::new();
        for i in 0..11 {
            if TURNSYNC_FINAL_VT_SLOTS[i] != CDATASTORE_CACHE_VT_SLOTS[i] {
                diffs.push((i, CDATASTORE_CACHE_VT_SLOTS[i], TURNSYNC_FINAL_VT_SLOTS[i]));
            }
        }
        assert_eq!(diffs, TURNSYNC_OVERRIDDEN_SLOTS);
        assert_eq!(TURNSYNC_FINAL_VT_SLOTS[9], CDATASTORE_VT_SLOTS[9]);
        assert_eq!(TURNSYNC_FINAL_VT_SLOTS[9], SLOT9_INHERITED_FROM_CDATASTORE);

        // C37 slot7 Reset。
        let (mut buf, mut cap, mut sz, mut rpos) = (0xdead, -1i32, 99u32, 5i32);
        let rst = turns_sync_store_reset(&mut buf, 12, &mut cap, &mut sz, &mut rpos);
        assert_eq!((buf, cap, sz, rpos), (0, 0, 0, -1));
        assert!(rst.cleared_minus1_cap && rst.called_slot3_vt_0c);
        assert_eq!(rst.tail_jmp_va, FN_HEADER_PLACEHOLDER);

        // C38 内联初始化 + 两段无重释析构（内联态 0 释放、堆扩容态恰释放 1 次、-1 哨兵跳过）。
        let mut inline_st = DataStoreBufferState {
            this_addr: 0x2000_0000,
            buf_04: 0,
            pos_08: 16,
            cap_0c: 0,
        };
        internal_initialize(&mut inline_st);
        assert_eq!(inline_st.buf_04, 0x2000_0018);
        assert_eq!(inline_st.cap_0c, 0x5b4);
        let d_inline = turns_sync_store_two_phase_dtor(&mut inline_st);
        assert_eq!((d_inline.phase1_freed, d_inline.phase2_freed), (None, None));
        assert_eq!(
            (inline_st.buf_04, inline_st.pos_08, inline_st.cap_0c),
            (0, 0, 0)
        );

        let mut heap_st = DataStoreBufferState {
            this_addr: 0x2000_0000,
            buf_04: 0x3000_1000,
            pos_08: 40,
            cap_0c: 0x1000,
        };
        // 单测段1不写 pos_08。
        assert_eq!(internal_destroy_cache(&mut heap_st), Some(0x3000_1000));
        assert_eq!((heap_st.buf_04, heap_st.pos_08, heap_st.cap_0c), (0, 40, 0));
        // 段2见 cap==0 不二次释放，仅补清 pos_08。
        assert_eq!(internal_destroy_base(&mut heap_st), None);
        assert_eq!((heap_st.buf_04, heap_st.pos_08, heap_st.cap_0c), (0, 0, 0));

        // 组合 scalar deleting dtor（bit0=1 释放 this，堆指针恰释一次）。
        let mut heap_st2 = DataStoreBufferState {
            this_addr: 0x2000_0000,
            buf_04: 0x3000_2000,
            pos_08: 8,
            cap_0c: 0x2000,
        };
        let d_heap = turns_sync_store_scalar_dtor(&mut heap_st2, 1);
        assert_eq!(d_heap.phase1_freed, Some(0x3000_2000));
        assert_eq!(d_heap.phase2_freed, None, "两段析构无二次释放闭环");
        assert!(d_heap.self_deleted);

        let mut sentinel_st = DataStoreBufferState {
            this_addr: 0x2000_0000,
            buf_04: 0x3000_3000,
            pos_08: 8,
            cap_0c: -1,
        };
        let d_sent = turns_sync_store_two_phase_dtor(&mut sentinel_st);
        assert!(!d_sent.phase1_entered && !d_sent.phase2_entered);
    }

    /// C28：事件域七字段表与键值同源锁（netsession 单一真相）。
    #[test]
    fn save_complete_event_fields_match_netsession() {
        assert_eq!(SAVE_COMPLETE_EVENT_FIELDS.len(), 7);
        assert_eq!(SAVE_COMPLETE_EVENT_FIELDS[0].1, SAVE_COMPLETE_EVENT_NAME_VA);
        assert_eq!(
            SAVE_COMPLETE_EVENT_FIELDS[1].1,
            crate::netsession::va::KEY_SAVE_COMPLETE,
            "事件键与 netsession::va::KEY_SAVE_COMPLETE 同源"
        );
        assert_eq!(SAVE_COMPLETE_EVENT_FIELDS[1].1, 0x4009_0096);
        // 站行为面单一真相：键常量在 netsession（0x6f30b460 站续载）。
        assert_eq!(
            crate::netsession::va::FN_SAVE_COMPLETE,
            FN_SAVE_COMPLETE_STATION
        );
    }

    /// C28：构造步序/双 vt、薄转发、冲刷发送门序、析构两段门。
    #[test]
    fn ctor_flush_and_dtor_walks() {
        assert_eq!(TURNS_SYNC_STORE_VT_INIT, 0x6f97_3210);
        assert_eq!(TURNS_SYNC_STORE_VT_FINAL, 0x6f98_6848);
        assert_eq!(ctor_layout::ZERO_FIELDS, [0x4, 0x8, 0xc, 0x10]);
        assert_eq!(ctor_layout::FIELD_14_INIT, -1);
        assert_eq!(DTOR_PHASE2_VT, 0x6f95_211c);
        assert_eq!(
            REFILL_RECORD_VT, DTOR_PHASE2_VT,
            "回灌 record 构造与析构段2 同 vt"
        );
        // 冲刷发送门序：零载荷早退 / 断言 / 发送。
        assert_eq!(flush_send_walk(5), FlushSendOutcome::EmptyPayload);
        assert_eq!(
            flush_send_walk(0x66),
            FlushSendOutcome::PayloadAssert { payload: 0x61 },
            "载荷>0x60 断言"
        );
        assert_eq!(
            flush_send_walk(0x65),
            FlushSendOutcome::Sent { payload: 0x60 }
        );
        assert_eq!(FLUSH_READ_VT_SLOT, 0x24);
        // 析构两段：[+0xc]≠-1 双段清理、==-1 双段跳。
        assert_eq!(dtor_two_phase_walk(0), (true, true));
        assert_eq!(dtor_two_phase_walk(-1), (false, false));
    }

    /// C30：回灌门序四向量＋slot 差别门偏移。
    #[test]
    fn provider_refill_walk_gates() {
        // 门①预算剩余早退。
        assert_eq!(
            provider_refill_walk(false, 1, 0, 9, 4),
            ProviderRefillOutcome::BudgetRemainder
        );
        // 门②槽预算非零早退（slot0 形 0x13d0 读数）。
        assert_eq!(
            provider_refill_walk(true, 0, 7, 9, 4),
            ProviderRefillOutcome::SlotBudgetSet {
                slot0: true,
                value: 7
            }
        );
        // 门③游标未前进早退（cursor<=baseline）。
        assert_eq!(
            provider_refill_walk(false, 0, 0, 4, 4),
            ProviderRefillOutcome::CursorNotAdvanced {
                cursor: 4,
                baseline: 4
            }
        );
        // 全过：差量回灌。
        assert_eq!(
            provider_refill_walk(false, 0, 0, 0x1c, 0x10),
            ProviderRefillOutcome::Refilled { delta: 0xc }
        );
        // slot 差别门偏移（sete→imul 0x3fc）。
        assert_eq!(refill_slot_budget_offset(true), 0x13d0);
        assert_eq!(refill_slot_budget_offset(false), 0xfd4);
        assert_eq!(
            refill_offsets::SLOT0_BUDGET,
            refill_offsets::SLOT_BUDGET + refill_offsets::SLOT_DIFF_IMUL
        );
        // 装链参数与唯一入口钉。
        assert_eq!(REFILL_RECORD_KIND, 0x1f);
        assert_eq!(REFILL_MODE, 2);
        assert_eq!(REFILL_UNIQUE_ENTRY_JMP, 0x6f31_24ba);
        assert_eq!(FN_PROVIDER_PUMP_HOST, 0x6f31_2490);
    }
}
