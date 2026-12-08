//! E-0319 增补 Q8B-EV4 §④⑥：回合同步存储 CTurnsSyncStore（泵链被调六件）与提供者
//! 0x1f 回灌域（契约 C28/C30；2026-12-08 Q8B-W3 纯消费写码窗）。
//!
//! 证据锚：`docs/evidence/e0319.md` 增补（Q8B-EV4）＋
//! `evidence/summaries/e0319q8d-ev4-static.txt`（B4/B6 段，58/58 PASS）；E-0231
//! 事实F3/F4/H 对拍全符；E-0219 增补二（FUN_6f3130c0 asm 全解/FUN_6f304920 写 dword）
//! 在档命中即引。
//!
//! 既有承载引用（单一真相不复制）：SaveComplete 站行为面＝`crate::netsession`
//! （KEY_SAVE_COMPLETE/SessionRecord 0x2e0/0x2e4）；回合收尾带 VA 锚＝
//! `crate::netcmd::pump_statics`；提供者泵语境＝`crate::worldclock::ClockHost::
//! provider_pump`（E-0231 F4：会话活→[env+0x1c78] vt+0x1c，否则 FUN_6f310f50）。
//! 勘误候选（E-0231 事实H「FUN_6f840bd0=[this+0x2b4]→vt+0x44」→实测 [this] vt+0x24
//! 槽）旧证原文不动归归属窗复核；本模块按 EV4 定谳落。

// ===== C28：泵链被调六件（EV4 §④；E-0231 F3 对拍）=====

/// SaveComplete 事件名串 VA（FUN_6f30b460 事件域 +0；EV4 §④ 新录）。
pub const SAVE_COMPLETE_EVENT_NAME_VA: u32 = 0x6f98_6ac4;
/// SaveComplete 站 VA（177B/49 条 ret 8；callers={FUN_6f30f0c8,FUN_6f310c80}）。
pub const FN_SAVE_COMPLETE_STATION: u32 = 0x6f30_b460;
/// 事件派发 FUN_6f30ada0。
pub const FN_EVENT_DISPATCH: u32 = 0x6f30_ada0;

/// SaveComplete 事件域七字段（EV4 §④ 新录：事件名值/旧旗清前读入事件域；键值与
/// `crate::netsession::KEY_SAVE_COMPLETE` 同源＝套件对拍锁）。`(字段, VA/偏移)`。
pub const SAVE_COMPLETE_EVENT_FIELDS: [(&str, u32); 7] = [
    ("事件名串 VA", 0x6f98_6ac4),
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

#[cfg(test)]
mod tests {
    use super::*;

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
