//! JASS 通知链上游宿主带五体转录模型验收向量（E-0291 取证注记五十一＋五十四；
//! audio 台账轮 113·AUDIO-FWDPAD-W 第 2 刀 2026-12-20·tr-audio 可写刀⑦消费落码）。
//!
//! 证据契约（在档，零新取证——消费窗零 REA job）：
//! - 权威面＝`docs/evidence/e0291.md` 取证注记五十一（0x6f0f23b0 own-body 30 条
//!   SEQ＋census 三通道＋三虚表槽＋四站窗＋链 join·轮 110）、注记五十四（体 A/B/
//!   ④/⑤ own-body 全 SEQ＋邻域带九体＋0x6f960f54 勘正候选·轮 111）。
//! - 既档 join＝轮 106 体 B 0x6f035cc0 段删除原语＋轮 108 mgr 单例＋e0231:397
//!   s17/s18＋blight-ev4:1079（slot3 0x6f0f2350）＋派发终端承⑥＝
//!   `audio::notif_fwdpad`（轮 112 消费注记九）族体四 const=1 单源。
//! - 摘要检查计数：`evidence/summaries/e0291-23b0-ev.txt` 64/64（sha256
//!   `10cee6caa41450ef00ca60cd8072c328229d76f5f23bb44e4c50f74739be2d8c`）／
//!   `e0291-2d30-ev.txt` 136/136（sha256
//!   `b2b5c0cc98e5a08d5a59e6e40ab70b847745ecfbf324a045d9c4bc4aa4100056`）。
//! - 模型来源＝在库探针 PIN 机械引用（`probe_audio_23b0_ev.py`/
//!   `probe_audio_2d30_ev.py` SEQ 表·--check 双跑同哈希复跑 PASS）：模型逐句
//!   转录、钉值机械引用，期望值绝不取自本实现输出（测试内期望表逐条自注记/
//!   摘要原文转抄）。
//! - UNPROVEN＝bit24 旗域语义／元素类运行期归属／运行期虚调通道／五 callee
//!   own-body——全部事件/替身承载不解释。
//!
//! 验收向量：U0 体锚钉表（五体＋邻域带九体）；U1 宿主编排站序（旗写→族体四派发
//! 〔承⑥ Dispatch ecx=1〕→四转发→遍历→摘除→清零→释放）；U2 四转发分发体；
//! U3 容器逆序遍历（逆序/空门/非零门/收尾批量）；U4 摘除＋段删除（有门/无门两
//! 形）；U5 会话注册；U6 虚表槽表＋承⑥单源 join；U7 摘要哈希门。`--nocapture`
//! 输出 `NOTIF-UP` 行。

use std::path::Path;

mod common;

use war3::audio::notif_fwdpad::{
    FwdpadEvent, PairRef, FAMILY_PINS, FN_FAM_CONST1, MGR_DISPATCH_ARCHIVED, MGR_PTR_SLOT,
};
use war3::audio::notif_upstream::{
    final_release, fwd_dispatch, host_23b0, remove_segdel, session_register, walk_reverse,
    FinalPin, HostMirror, UpstreamEvent, UpstreamHooks, VT_CRlAGENTDEF, VT_LINKEDLIST_CRlAGENTDEF,
    BAND_PINS, FINAL_BITGATE14, FINAL_BITGATE15, FINAL_BITGATE_PINS, FINAL_CAL_7790_PIN,
    FINAL_CAL_7790_SHA, FINAL_CEN_DW, FINAL_CEN_E8, FINAL_CEN_E9, FINAL_PIN, FINAL_STATION_WINDOWS,
    FINAL_VT_SLOT4, FLAG_BIT24, FN_FWD_DISPATCH, FN_RELEASE, FN_REMOVE_SEGDEL, FN_SESSION_REGISTER,
    FN_WALK_REVERSE, FWD_CALLEES, HOST_CALL_SITES, MGR_REG_CONTAINER_OFF, NODE_BIT16_MASK,
    NODE_BIT16_OFF, UPSTREAM_PINS, VT_23B0_SLOTS, VT_CPRRELATION,
};

/// 仓库根（读摘要钉值用）。
fn repo_root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// 注入替身记录面。
struct Rig {
    elem_reads: Vec<(u32, u32)>,
    elem_table: Vec<u32>,
    slot4_calls: Vec<u32>,
    fwd_calls: Vec<(u32, u32, u32)>,
    calls_38f0: Vec<(u32, u32)>,
    seg_dels: Vec<(u32, u32, u32)>,
    releases: Vec<(u32, u32)>,
    calls_109f60: Vec<(u32, u32)>,
    registers: Vec<(u32, u32)>,
    bitgate15_calls: Vec<u32>,
    bitgate14_calls: Vec<u32>,
    calls_7790: Vec<(u32, u32)>,
    events: Vec<UpstreamEvent>,
}

impl Rig {
    fn new(elem_table: Vec<u32>) -> Self {
        Self {
            elem_reads: Vec::new(),
            elem_table,
            slot4_calls: Vec::new(),
            fwd_calls: Vec::new(),
            calls_38f0: Vec::new(),
            seg_dels: Vec::new(),
            releases: Vec::new(),
            calls_109f60: Vec::new(),
            registers: Vec::new(),
            bitgate15_calls: Vec::new(),
            bitgate14_calls: Vec::new(),
            calls_7790: Vec::new(),
            events: Vec::new(),
        }
    }
}

/// 在调用方作用域展开 UpstreamHooks（edition 2021 逐字段精确捕获 disjoint 面·
/// 同 music_cascade make_hooks 形）。
macro_rules! make_up {
    ($rig:expr, $name:ident) => {
        let table = $rig.elem_table.clone();
        let mut elem_at = |base: u32, idx: u32| {
            $rig.elem_reads.push((base, idx));
            table.get(idx as usize).copied().unwrap_or(0)
        };
        let mut element_slot4 = |e: u32| $rig.slot4_calls.push(e);
        let mut fwd_callee = |c: u32, t: u32, a: u32| $rig.fwd_calls.push((c, t, a));
        let mut call_38f0 = |t: u32, a: u32| $rig.calls_38f0.push((t, a));
        let mut seg_delete = |b: u32, s: u32, n: u32| {
            $rig.seg_dels.push((b, s, n));
            1
        };
        let mut release = |t: u32, a: u32| $rig.releases.push((t, a));
        let mut call_109f60 = |t: u32, a: u32| $rig.calls_109f60.push((t, a));
        let mut register_3180 = |c: u32, t: u32| $rig.registers.push((c, t));
        let mut bit_gate_15 = |t: u32| $rig.bitgate15_calls.push(t);
        let mut bit_gate_14 = |t: u32| $rig.bitgate14_calls.push(t);
        let mut call_7790 = |t: u32, a: u32| $rig.calls_7790.push((t, a));
        let mut $name = UpstreamHooks {
            elem_at: &mut elem_at,
            element_slot4: &mut element_slot4,
            fwd_callee: &mut fwd_callee,
            call_38f0: &mut call_38f0,
            seg_delete: &mut seg_delete,
            release: &mut release,
            call_109f60: &mut call_109f60,
            register_3180: &mut register_3180,
            bit_gate_15: &mut bit_gate_15,
            bit_gate_14: &mut bit_gate_14,
            call_7790: &mut call_7790,
            events: &mut $rig.events,
        };
    };
}

/// 派发终端（承⑥）替身装配：mgr 单例＋[mgr+0x254] 槽值＋实例域读。
macro_rules! make_fwd {
    ($name:ident, $mgr:expr, $slot:expr, $fields:expr, $fwd_events:expr) => {
        let mgr_v: u32 = $mgr;
        let slot_v: u32 = $slot;
        let fields_v: Option<(u32, u32)> = $fields;
        let mut slot_reader = |m: u32| {
            let _ = m;
            slot_v
        };
        let mut inst_reader = |inst: u32, off: u32| {
            let _ = inst;
            fields_v
                .map(|f| if off == 0x14 { f.0 } else { f.1 })
                .unwrap_or(0)
        };
        let mut $name = war3::audio::notif_fwdpad::FwdpadHooks {
            mgr: mgr_v,
            slot_reader: &mut slot_reader,
            inst_reader: &mut inst_reader,
            events: &mut $fwd_events,
        };
    };
}

/// U0 期望表（注记五十一 S1/S5＋注记五十四 S1/S3/S8/S9 原文转抄）。
const EXP_PINS: [(&str, u32, u32, u32, &str, u32, &str); 5] = [
    (
        "host_23b0",
        0x6f0f23b0,
        99,
        30,
        "ret_cc13",
        11,
        "7fa9a39fcb8101cacd1e20f0d958122fd405b0d1d1766acc30d9c7e3fb5d8367",
    ),
    (
        "fwd_dispatch",
        0x6f0f2d30,
        46,
        21,
        "ret_cc2",
        1,
        "69c676e0755a856c4bc4df7d2402a4606f8b66b82319a825e828a539887f83f6",
    ),
    (
        "walk_reverse",
        0x6f0f2dd0,
        69,
        34,
        "ret_cc11",
        8,
        "5b4fec54f3a83ec063be26da1defb109445979114b69f189546a72aaff3b6cae",
    ),
    (
        "remove_segdel",
        0x6f0f2420,
        96,
        31,
        "ret_seamless_prologue",
        13,
        "341fba786dbbba3cb65d5cf6e2dabcc73c0c97bfb23eefa9fef37077e3eca85e",
    ),
    (
        "session_register",
        0x6f0f2380,
        37,
        13,
        "ret_cc11",
        5,
        "3eb54561ae11567734c6bd144093085c5df803a582bc6142acd144629e522807",
    ),
];

/// U0 邻域带期望表（注记五十四 S6 原文转抄）。
const EXP_BAND: [(u32, u32, u32, &str); 9] = [
    (0x6f0f2c70, 41, 20, "ret_cc7"),
    (0x6f0f2ca0, 47, 20, "ret_cc1"),
    (0x6f0f2cd0, 47, 20, "ret_cc1"),
    (0x6f0f2d00, 47, 20, "ret_cc1"),
    (0x6f0f2d30, 46, 21, "ret_cc2"),
    (0x6f0f2d60, 34, 14, "ret_cc14"),
    (0x6f0f2d90, 56, 21, "ret_cc8"),
    (0x6f0f2dd0, 69, 34, "ret_cc11"),
    (0x6f0f2e20, 30, 14, "ret_cc2"),
];

/// U0 五体钉表＋邻域带九体（逐行逐字段）。
#[test]
fn u0_body_pins_and_band() {
    assert_eq!(
        UPSTREAM_PINS.len(),
        EXP_PINS.len(),
        "NOTIF-UP U0 [pins]: row count"
    );
    for (exp, pin) in EXP_PINS.iter().zip(UPSTREAM_PINS.iter()) {
        let got = (
            pin.name, pin.start, pin.size, pin.count, pin.kind, pin.pre_cc, pin.sha256,
        );
        assert_eq!(&got, exp, "NOTIF-UP U0 [{}]: pin row", exp.0);
    }
    assert_eq!(
        BAND_PINS.len(),
        EXP_BAND.len(),
        "NOTIF-UP U0 [band]: row count"
    );
    for (i, (exp, band)) in EXP_BAND.iter().zip(BAND_PINS.iter()).enumerate() {
        let got = (band.start, band.size, band.count, band.kind);
        assert_eq!(got, *exp, "NOTIF-UP U0 [band#{}]: band row", i);
    }
    // 四转发 callee SEQ 站序（S2：2ca0→2cd0→2d00→2c70）
    assert_eq!(
        FWD_CALLEES,
        [0x6f0f2ca0, 0x6f0f2cd0, 0x6f0f2d00, 0x6f0f2c70],
        "NOTIF-UP U0 [0x6f0f2d30]: four callee station order"
    );
    println!("NOTIF-UP U0 ok: 5 pins + 9 band rows");
}

/// U1 宿主编排站序：旗 bit24 写→族体四派发（承⑥＝Dispatch ecx=1）→四转发→
/// 容器遍历→双链摘除有门形→四域清零站序→收尾释放。
#[test]
fn u1_host_23b0_station_order() {
    let mut st = HostMirror {
        link_prev: 0xAA00,
        link_next: 0xBB00,
        flags_4c: 0,
        clear_50: 0x55,
        clear_54: 0x66,
        arr_base: 0,
        count_74: 0,
        subtree_108: 0,
        pend_124: 0,
        node_1c: 0,
        node_20: 0,
    };
    let mut rig = Rig::new(vec![]);
    make_up!(rig, up);
    let mut fwd_events: Vec<FwdpadEvent> = Vec::new();
    make_fwd!(
        fwd,
        MGR_PTR_SLOT,
        MGR_DISPATCH_ARCHIVED,
        Some((0x14, 0x18)),
        fwd_events
    );
    host_23b0(0x1234, &mut st, 0x77, &mut up, &mut fwd);

    // 镜像写面（机读站序承载）
    assert_eq!(
        st.flags_4c, FLAG_BIT24,
        "NOTIF-UP U1 [+0x4c]: bit24 written"
    );
    assert_eq!(
        (st.link_prev, st.link_next, st.clear_50, st.clear_54),
        (0, 0, 0, 0),
        "NOTIF-UP U1 [i21-i25]: four-domain cleared"
    );
    // 承⑥派发终端：族体四 const=1 → Dispatch (ecx=1, pair=(0x14,0x18), stack=0)
    assert_eq!(
        fwd_events,
        vec![FwdpadEvent::Dispatch {
            target: MGR_DISPATCH_ARCHIVED,
            ecx: 1,
            pair: PairRef(0x14, 0x18),
            stack_arg: 0,
        }],
        "NOTIF-UP U1 [0x6f0f23bf→0x6f0f3560]: fam const1 dispatch (承⑥)"
    );
    assert_eq!(
        fam_start(),
        FN_FAM_CONST1,
        "NOTIF-UP U1 [join]: fam const1 single source"
    );
    // 四转发（arg=0 形）
    assert_eq!(
        rig.fwd_calls,
        vec![
            (0x6f0f2ca0, 0x1234, 0),
            (0x6f0f2cd0, 0x1234, 0),
            (0x6f0f2d00, 0x1234, 0),
            (0x6f0f2c70, 0x1234, 0),
        ],
        "NOTIF-UP U1 [i9]: four forwards (esi,0)"
    );
    // 容器遍历：count=0 空门＝零元素零批量
    assert!(
        rig.slot4_calls.is_empty(),
        "NOTIF-UP U1 [walk]: empty count gate"
    );
    // 摘除有门形：双邻非零＝两 LinkRewrite（前置＝四转发 FwdCall 事件·站序）
    assert_eq!(
        rig.events,
        vec![
            UpstreamEvent::FwdCall(0x6f0f2ca0),
            UpstreamEvent::FwdCall(0x6f0f2cd0),
            UpstreamEvent::FwdCall(0x6f0f2d00),
            UpstreamEvent::FwdCall(0x6f0f2c70),
            UpstreamEvent::LinkRewrite {
                obj: 0xAA00,
                off: 8,
                val: 0xBB00
            },
            UpstreamEvent::LinkRewrite {
                obj: 0xBB00,
                off: 4,
                val: 0xAA00
            },
            UpstreamEvent::Release {
                this: 0x1234,
                arg: 0x77
            },
        ],
        "NOTIF-UP U1 [i9-i26]: fwd events + gated unlink + release (arg passed)"
    );
    assert_eq!(
        rig.releases,
        vec![(0x1234, 0x77)],
        "NOTIF-UP U1 [i26]: 0x6f109f90(this,arg)"
    );
    println!("NOTIF-UP U1 ok: host station order + chain-terminal via knife-6");
}

fn fam_start() -> u32 {
    FAMILY_PINS
        .iter()
        .find(|p| p.name == "fam_const1")
        .map(|p| p.start)
        .unwrap_or(0)
}

/// U2 四转发分发体：SEQ 站序 {2ca0→2cd0→2d00→2c70}×(this,arg) 双参形。
#[test]
fn u2_fwd_dispatch_shape() {
    let mut rig = Rig::new(vec![]);
    make_up!(rig, up);
    fwd_dispatch(0x5000, 0x99, &mut up);
    assert_eq!(
        rig.fwd_calls,
        vec![
            (0x6f0f2ca0, 0x5000, 0x99),
            (0x6f0f2cd0, 0x5000, 0x99),
            (0x6f0f2d00, 0x5000, 0x99),
            (0x6f0f2c70, 0x5000, 0x99),
        ],
        "NOTIF-UP U2 [0x6f0f2d30]: four same-form forwards (edi,esi)"
    );
    let seq: Vec<u32> = rig
        .events
        .iter()
        .filter_map(|e| match e {
            UpstreamEvent::FwdCall(c) => Some(*c),
            _ => None,
        })
        .collect();
    assert_eq!(
        seq, FWD_CALLEES,
        "NOTIF-UP U2 [SEQ i7/i10/i13/i16]: station order"
    );
    println!("NOTIF-UP U2 ok: fwd dispatch order");
}

/// U3 容器逆序遍历：逆序 slot4 逐元素虚调＋非零门跳空槽＋出口批量
/// (this+0x58,0,count)＋count=0 空门零批量。
#[test]
fn u3_walk_reverse_loop() {
    // 逆序：元素表 [null, 0xBEEF, 0xF00D] → 下标 2→1→0，空槽跳过
    let mut st = HostMirror {
        link_prev: 0,
        link_next: 0,
        flags_4c: 0,
        clear_50: 0,
        clear_54: 0,
        arr_base: 0x70_0000,
        count_74: 3,
        subtree_108: 0,
        pend_124: 0,
        node_1c: 0,
        node_20: 0,
    };
    let mut rig = Rig::new(vec![0, 0xBEEF, 0xF00D]);
    make_up!(rig, up);
    walk_reverse(0x6000, &mut st, &mut up);
    assert_eq!(
        rig.slot4_calls,
        vec![0xF00D, 0xBEEF],
        "NOTIF-UP U3 [0x6f0f2dd0]: reverse slot4 calls, null skipped"
    );
    assert_eq!(
        rig.elem_reads,
        vec![(0x70_0000, 2), (0x70_0000, 1), (0x70_0000, 0)],
        "NOTIF-UP U3 [i13]: element reads idx 2→1→0"
    );
    assert_eq!(
        rig.events,
        vec![
            UpstreamEvent::ElementSlot4(0xF00D),
            UpstreamEvent::ElementSlot4(0xBEEF),
            UpstreamEvent::TailBatch {
                container: 0x6000 + 0x58,
                stack0: 0,
                count: 3
            },
        ],
        "NOTIF-UP U3 [i24-i29]: tail batch (this+0x58, 0, count)"
    );
    // count=0 空门：直跳出口＝零遍历零批量
    let mut st0 = HostMirror {
        count_74: 0,
        ..HostMirror::default()
    };
    let mut rig0 = Rig::new(vec![]);
    make_up!(rig0, up);
    walk_reverse(0x6000, &mut st0, &mut up);
    assert!(
        rig0.events.is_empty() && rig0.slot4_calls.is_empty(),
        "NOTIF-UP U3 [i5 je]: empty count skips loop and batch"
    );
    println!("NOTIF-UP U3 ok: reverse walk + empty gate");
}

/// U4 摘除＋段删除体：无门直挂形（对照 23b0 有门形）＋pend 门两支。
#[test]
fn u4_remove_segdel_forms() {
    // pend≠0 支：段删除 (this+0x108, 0, pend) 承轮 106 B 原语
    let mut st = HostMirror {
        link_prev: 0x1100,
        link_next: 0x2200,
        flags_4c: 0,
        clear_50: 0,
        clear_54: 0,
        arr_base: 0,
        count_74: 0,
        subtree_108: 0x31_0000,
        pend_124: 5,
        node_1c: 0,
        node_20: 0,
    };
    let mut rig = Rig::new(vec![]);
    make_up!(rig, up);
    remove_segdel(0x7000, &mut st, 0x42, &mut up);
    assert_eq!(
        st.flags_4c, FLAG_BIT24,
        "NOTIF-UP U4 [i4]: bit24 (23b0 i5 同形)"
    );
    assert_eq!(
        rig.events
            .iter()
            .filter(|e| matches!(e, UpstreamEvent::LinkRewrite { .. }))
            .count(),
        2,
        "NOTIF-UP U4 [i5-i12]: unguarded unlink two writes"
    );
    assert_eq!(
        rig.events,
        vec![
            UpstreamEvent::LinkRewrite {
                obj: 0x1100,
                off: 8,
                val: 0x2200
            },
            UpstreamEvent::LinkRewrite {
                obj: 0x2200,
                off: 4,
                val: 0x1100
            },
            UpstreamEvent::Call38F0 {
                this: 0x7000,
                arg: 0x42
            },
            UpstreamEvent::SegDelete {
                base: 0x7000 + 0x108,
                start: 0,
                count: 5
            },
            UpstreamEvent::Release {
                this: 0x7000,
                arg: 0x42
            },
        ],
        "NOTIF-UP U4 [SEQ]: station order 38f0→segdel→release"
    );
    assert_eq!(
        rig.seg_dels,
        vec![(0x7000 + 0x108, 0, 5)],
        "NOTIF-UP U4 [i24 0x6f035cc0]: (td+0x108, 0, [td+0x124]) 轮 106 B join"
    );
    assert_eq!(
        (st.link_prev, st.link_next),
        (0, 0),
        "NOTIF-UP U4 [i15/i16]: +4/+8 cleared"
    );
    // pend=0 支：段删除跳过
    let mut st0 = HostMirror {
        pend_124: 0,
        node_1c: 0,
        node_20: 0,
        link_prev: 0,
        link_next: 0,
        ..HostMirror::default()
    };
    let mut rig0 = Rig::new(vec![]);
    make_up!(rig0, up);
    remove_segdel(0x7000, &mut st0, 0x42, &mut up);
    assert!(
        rig0.seg_dels.is_empty(),
        "NOTIF-UP U4 [i20/i21 je]: zero pend skips seg delete"
    );
    assert_eq!(
        rig0.calls_38f0,
        vec![(0x7000, 0x42)],
        "NOTIF-UP U4 [i17]: 38f0 unconditional"
    );
    println!("NOTIF-UP U4 ok: unguarded unlink + gated seg delete");
}

/// U5 会话注册体：0x6f109f60(this,arg)→mgr+0x25c 注册(this)。
#[test]
fn u5_session_register() {
    let mut rig = Rig::new(vec![]);
    make_up!(rig, up);
    session_register(0x8000, 0x33, 0x6fbc5fb0, &mut up);
    assert_eq!(
        rig.calls_109f60,
        vec![(0x8000, 0x33)],
        "NOTIF-UP U5 [i5]: 0x6f109f60(this,arg)"
    );
    assert_eq!(
        rig.events,
        vec![
            UpstreamEvent::Call109F60 {
                this: 0x8000,
                arg: 0x33
            },
            UpstreamEvent::SessionRegister {
                container: 0x6fbc5fb0 + MGR_REG_CONTAINER_OFF,
                this: 0x8000,
            },
        ],
        "NOTIF-UP U5 [i6-i9]: mgr singleton + lea [ecx+0x25c] + register"
    );
    assert_eq!(
        rig.registers,
        vec![(0x6fbc5fb0 + 0x25c, 0x8000)],
        "NOTIF-UP U5 [i9 0x6f0f3180]: (mgr+0x25c, this) form"
    );
    println!("NOTIF-UP U5 ok: session register shape");
}

/// U6 虚表槽表＋出站四站＋承⑥单源 join（23b0→fam_const1 站恒等）。
#[test]
fn u6_vt_slots_and_chain_join() {
    assert_eq!(
        VT_23B0_SLOTS.len(),
        3,
        "NOTIF-UP U6 [census dw=3]: three slots"
    );
    assert_eq!(
        VT_23B0_SLOTS[0].0, 0x6f952844,
        "NOTIF-UP U6 [CRlAgent]: slot4 value"
    );
    assert_eq!(
        VT_23B0_SLOTS[1].0, 0x6f95289c,
        "NOTIF-UP U6 [CAgentBaseAbs]: slot4 value"
    );
    assert_eq!(
        VT_23B0_SLOTS[2].0, 0x6f960de4,
        "NOTIF-UP U6 [CLinkedList]: slot4 value"
    );
    assert_eq!(
        VT_CRlAGENTDEF,
        (0x6f960e34, 0x6f960e7c, 0x6f0f2380, 0x6f0f2420),
        "NOTIF-UP U6 [勘正候选]: CRlAgentDef vt slot3/4 pair"
    );
    assert_eq!(
        VT_LINKEDLIST_CRlAGENTDEF,
        (0x6f960f8c, 0x6f960fd4, 0x6f0f2380, 0x6f0f2420),
        "NOTIF-UP U6 [勘正候选]: CLinkedList slot3/4 same values"
    );
    assert_eq!(
        HOST_CALL_SITES.len(),
        4,
        "NOTIF-UP U6 [S3]: four station windows"
    );
    assert_eq!(
        HOST_CALL_SITES[0],
        (0x6f0f23bf, FN_FAM_CONST1),
        "NOTIF-UP U6 [0x6f0f23bf]: fam const1 unique e8 station (承⑥)"
    );
    assert_eq!(
        HOST_CALL_SITES[1],
        (0x6f0f23c8, FN_FWD_DISPATCH),
        "NOTIF-UP U6 [i9]: body A"
    );
    assert_eq!(
        HOST_CALL_SITES[2],
        (0x6f0f23cf, FN_WALK_REVERSE),
        "NOTIF-UP U6 [i11]: body B"
    );
    assert_eq!(
        HOST_CALL_SITES[3],
        (0x6f0f2409, FN_RELEASE),
        "NOTIF-UP U6 [i26]: release"
    );
    assert_eq!(FN_REMOVE_SEGDEL, 0x6f0f2420, "NOTIF-UP U6 [④体]: anchor");
    assert_eq!(FN_SESSION_REGISTER, 0x6f0f2380, "NOTIF-UP U6 [⑤体]: anchor");
    // 承⑥单源：fam_const1 行 start 恒等（跨模块 join）
    assert_eq!(
        fam_start(),
        0x6f0f3560,
        "NOTIF-UP U6 [fam_const1]: single source start"
    );
    println!("NOTIF-UP U6 ok: vt slots + chain join");
}

/// U7 摘要哈希门：两摘要 sha256 钉＋计数行（64/64·136/136）。
#[test]
fn u7_summary_hash_gate() {
    let cases = [
        (
            "e0291-23b0-ev.txt",
            "10cee6caa41450ef00ca60cd8072c328229d76f5f23bb44e4c50f74739be2d8c",
            "TOTAL 64  PASS 64  FAIL 0",
            "[S2] 0x6f0f23b0 全 30 条逐句",
        ),
        (
            "e0291-2d30-ev.txt",
            "b2b5c0cc98e5a08d5a59e6e40ab70b847745ecfbf324a045d9c4bc4aa4100056",
            "TOTAL 136  PASS 136  FAIL 0",
            "[S2] 体 A 0x6f0f2d30 全 21 条逐句",
        ),
    ];
    for (name, want_sha, total_line, marker) in cases.iter() {
        let path = repo_root().join("evidence").join("summaries").join(name);
        let data = std::fs::read(&path)
            .unwrap_or_else(|e| panic!("NOTIF-UP U7 [{}]: read {:?}: {}", name, path, e));
        let got = common::sha256(&data);
        assert_eq!(
            got.iter().map(|b| format!("{:02x}", b)).collect::<String>(),
            *want_sha,
            "NOTIF-UP U7 [{}]: sha256 pin",
            name
        );
        let text = String::from_utf8(data).expect("NOTIF-UP U7: utf-8");
        assert!(
            text.contains(total_line),
            "NOTIF-UP U7 [{}]: total line",
            name
        );
        assert!(text.contains(marker), "NOTIF-UP U7 [{}]: SEQ header", name);
    }
    println!("NOTIF-UP U7 ok: both summary hash gates");
}

// ---------------------------------------------------------------------------
// 终收体扩展（audio 台账轮 120 AUDIO-NOTIFTAIL-W 续棒第 2 刀·可写刀⑩消费落
// 码＝0x6f109f90 24 条 SEQ 逐句＋双宿主接线；证据＝注记六十四＋摘要
// e0291-notifmgr-ev.txt 83/83·sha256 a6252b9578f12ed69b4bbe8886af1b2953a669a
// 310f55ab127919239fd7d4662＋探针 probe_audio_notifmgr_ev.py 83/83）
// ---------------------------------------------------------------------------

/// U8 终收体钉表＋census＋vt slot4 join＋双宿主站窗（注记六十四 S1/S3/S3b/S4
/// 机读原文转抄）。
#[test]
fn u8_final_pin_census_vt() {
    // extent PIN（S1：82B/24 ret_cc14 pre_cc7 post_cc14·head8 序言族 join）
    let got = (
        FINAL_PIN.start,
        FINAL_PIN.iend,
        FINAL_PIN.size,
        FINAL_PIN.count,
        FINAL_PIN.kind,
        FINAL_PIN.pre_cc,
        FINAL_PIN.post_cc,
        FINAL_PIN.head8,
        FINAL_PIN.sha256,
        FINAL_PIN.masked,
    );
    let exp = (
        0x6f109f90u32,
        0x6f109fe2u32,
        82u32,
        24u32,
        "ret_cc14",
        7u32,
        14u32,
        "558bec568bf1814e",
        "b148e34716eb3a5bf76e1dcee7c68abfc73fb0b6817ee66e8b4bfbe504878eac",
        "1a2023b4c346343404c7f1407cfa3c186bd387a1534ce6643b035272ec5a5184",
    );
    assert_eq!(got, exp, "NOTIF-UP U8 [S1]: final body extent pin");
    assert_eq!(
        FinalPin { ..FINAL_PIN }.start,
        FN_RELEASE,
        "NOTIF-UP U8 [join]: round-113 FN_RELEASE same address"
    );
    // head8＝0x6f0f2420 同 8B 序言族（轮 110 NEXT_PIN first8 live join·S1）
    assert_eq!(FINAL_PIN.start, 0x6f109f90, "NOTIF-UP U8 [S1]: body start");
    // census E8 四站（S3：前两站双宿主 join）
    assert_eq!(
        FINAL_CEN_E8,
        [0x6f0f2409, 0x6f0f2476, 0x6f10b594, 0x6f10d6d7],
        "NOTIF-UP U8 [S3]: four E8 stations"
    );
    assert_eq!(
        FINAL_CEN_E8[0], HOST_CALL_SITES[3].0,
        "NOTIF-UP U8 [join]: 23b0 i26 station"
    );
    // census E9 七站＋dw 槽
    assert_eq!(
        FINAL_CEN_E9,
        [0x6f10b5a4, 0x6f10d154, 0x6f10d164, 0x6f10dab4, 0x6f10dac4, 0x6f10dad4, 0x6f11dcd4,],
        "NOTIF-UP U8 [S3]: seven E9 tail-jump stations"
    );
    assert_eq!(FINAL_CEN_DW, 0x6f9527d8, "NOTIF-UP U8 [S3]: single dw slot");
    // vt slot4 挂载 join（S4/S4b：0x6f9527d8→0x6f109f90＝VT_CPRRELATION slot4）
    assert_eq!(
        FINAL_VT_SLOT4,
        (0x6f9527d8, 0x6f109f90),
        "NOTIF-UP U8 [S4b]: slot4 readback"
    );
    assert_eq!(
        VT_CPRRELATION.3[4], FINAL_VT_SLOT4.1,
        "NOTIF-UP U8 [join]: VT_CPRRELATION slot4 identity"
    );
    assert_eq!(
        FINAL_CEN_DW,
        VT_CPRRELATION.0 + 0x10,
        "NOTIF-UP U8 [S4]: dw = vt base + slot4 offset (+0x10)"
    );
    // 双宿主站窗机读（S3b：四站窗 after 尾同族 5e5dc20400＝共享终收定谳）
    assert_eq!(
        FINAL_STATION_WINDOWS.len(),
        4,
        "NOTIF-UP U8 [S3b]: four windows"
    );
    for (name, site, e8, before, after) in FINAL_STATION_WINDOWS.iter() {
        assert!(
            FINAL_CEN_E8.contains(site),
            "NOTIF-UP U8 [S3b {}]: site in E8 census",
            name
        );
        assert!(
            after.starts_with("5e5dc20400"),
            "NOTIF-UP U8 [S3b {}]: after tail family",
            name
        );
        let _ = (e8, before);
    }
    assert_eq!(
        FINAL_STATION_WINDOWS[0].0, "6f0f2409",
        "NOTIF-UP U8 [S3b]: host 23b0 station window"
    );
    assert_eq!(
        FINAL_STATION_WINDOWS[1].0, "6f0f2476",
        "NOTIF-UP U8 [S3b]: host 2420 station window"
    );
    // 终收 callee extent（S6 登记机读）
    assert_eq!(
        FINAL_CAL_7790_PIN,
        (0x6f1a7790, 0x6f1a77c1, 49, 16, 7, "ret_cc15"),
        "NOTIF-UP U8 [S6]: final callee extent"
    );
    assert_eq!(
        FINAL_CAL_7790_SHA, "4a242f22bed5ce24521b53f2c8606f3c268b1e08dfad0d0646042002c0cc5aae",
        "NOTIF-UP U8 [S6]: final callee sha"
    );
    // 位门 extent 承⑧单源 join（BITGATE_PINS drain_circ 单源·终收体 i5/i7 同体）
    assert_eq!(
        (FINAL_BITGATE15, FINAL_BITGATE14),
        (0x6f10afe0, 0x6f10af80),
        "NOTIF-UP U8 [S6]: bitgate twin anchors"
    );
    assert_eq!(
        FINAL_BITGATE_PINS.len(),
        2,
        "NOTIF-UP U8 [join]: BITGATE_PINS single source rows"
    );
    assert_eq!(
        FINAL_BITGATE_PINS[0].0, 0x6f10afe0,
        "NOTIF-UP U8 [join]: bitgate15 row start"
    );
    assert_eq!(
        FINAL_BITGATE_PINS[1].0, 0x6f10af80,
        "NOTIF-UP U8 [join]: bitgate14 row start"
    );
    println!("NOTIF-UP U8 ok: final pin + census + vt slot4 + twin windows");
}

/// U9 终收体逐句行为（SEQ 24 条·注记六十四 S2/S2b）：bit24 旗写→位门孪生双调
/// （无门直呼形）→双域 {+0x1c,+0x20} 非零门→节点 bit16 读改写站＋域清零（门
/// 内）→终收转发；零门两支。
#[test]
fn u9_final_release_body() {
    // 形①：双域非零（NodeBitOr×2＋双清零＋终收转发）
    let mut st = HostMirror {
        link_prev: 0,
        link_next: 0,
        flags_4c: 0,
        clear_50: 0,
        clear_54: 0,
        arr_base: 0,
        count_74: 0,
        subtree_108: 0,
        pend_124: 0,
        node_1c: 0x6100,
        node_20: 0x6200,
    };
    let mut rig = Rig::new(vec![]);
    make_up!(rig, up);
    final_release(0x1234, &mut st, 0x77, &mut up);
    assert_eq!(st.flags_4c, FLAG_BIT24, "NOTIF-UP U9 [i4]: bit24 written");
    assert_eq!(
        rig.bitgate15_calls,
        vec![0x1234],
        "NOTIF-UP U9 [i5]: bitgate15 ecx=esi direct"
    );
    assert_eq!(
        rig.bitgate14_calls,
        vec![0x1234],
        "NOTIF-UP U9 [i6/i7]: bitgate14"
    );
    assert_eq!(
        (st.node_1c, st.node_20),
        (0, 0),
        "NOTIF-UP U9 [i12/i17]: both domains cleared (in-gate)"
    );
    let ors: Vec<(u32, u32, u32)> = rig
        .events
        .iter()
        .filter_map(|e| match e {
            UpstreamEvent::NodeBitOr { obj, off, mask } => Some((*obj, *off, *mask)),
            _ => None,
        })
        .collect();
    assert_eq!(
        ors,
        vec![
            (0x6100, NODE_BIT16_OFF, NODE_BIT16_MASK),
            (0x6200, NODE_BIT16_OFF, NODE_BIT16_MASK)
        ],
        "NOTIF-UP U9 [i11/i16]: node bit16 or-stations"
    );
    assert_eq!(NODE_BIT16_MASK, 0x10000, "NOTIF-UP U9 [i11]: bit16 mask");
    assert_eq!(
        NODE_BIT16_OFF, 0x10,
        "NOTIF-UP U9 [i11]: node +0x10 offset (wsim_ev13 S8 join)"
    );
    assert_eq!(
        rig.calls_7790,
        vec![(0x1234, 0x77)],
        "NOTIF-UP U9 [i18-i20]: final forward (this,arg)"
    );
    assert_eq!(
        rig.events,
        vec![
            UpstreamEvent::BitGate15(0x1234),
            UpstreamEvent::BitGate14(0x1234),
            UpstreamEvent::NodeBitOr {
                obj: 0x6100,
                off: 0x10,
                mask: 0x10000
            },
            UpstreamEvent::NodeBitOr {
                obj: 0x6200,
                off: 0x10,
                mask: 0x10000
            },
            UpstreamEvent::FinalCall7790 {
                this: 0x1234,
                arg: 0x77
            },
        ],
        "NOTIF-UP U9 [SEQ]: station order"
    );
    // 形②：双域零门（零 NodeBitOr 零清零·位门与终收照发）
    let mut st0 = HostMirror {
        link_prev: 0,
        link_next: 0,
        flags_4c: 0,
        clear_50: 0,
        clear_54: 0,
        arr_base: 0,
        count_74: 0,
        subtree_108: 0,
        pend_124: 0,
        node_1c: 0,
        node_20: 0,
    };
    let mut rig0 = Rig::new(vec![]);
    make_up!(rig0, up);
    final_release(0x1234, &mut st0, 0x77, &mut up);
    assert!(
        !rig0
            .events
            .iter()
            .any(|e| matches!(e, UpstreamEvent::NodeBitOr { .. })),
        "NOTIF-UP U9 [i10/i15 je]: zero gates skip or+clear"
    );
    assert_eq!(
        rig0.calls_7790,
        vec![(0x1234, 0x77)],
        "NOTIF-UP U9 [zero gates]: forward still fires"
    );
    assert_eq!(
        (st0.flags_4c, st0.node_1c, st0.node_20),
        (FLAG_BIT24, 0, 0),
        "NOTIF-UP U9 [zero gates]: bit24 set, domains stay zero"
    );
    println!("NOTIF-UP U9 ok: bit24 + twin bitgates + node or/clear + forward");
}

/// U10 双宿主接线：两宿主编排（host_23b0／remove_segdel）替身收尾位后＝终收
/// 体真体直连（注记六十四 S6 双宿主共享终收体定谳；真体接线归宿主编排窗沿
/// 留＝本测顺序演示同一对象镜像上的替身位＋真体逐句合成终态·两宿主同形）。
#[test]
fn u10_dual_host_wiring() {
    // ——宿主 0x6f0f23b0 编排＋真体直连（同一 this 同一镜像）——
    let mut st1 = HostMirror {
        link_prev: 0xAA00,
        link_next: 0xBB00,
        flags_4c: 0,
        clear_50: 0x55,
        clear_54: 0x66,
        arr_base: 0,
        count_74: 0,
        subtree_108: 0,
        pend_124: 0,
        node_1c: 0x6100,
        node_20: 0,
    };
    let mut rig1 = Rig::new(vec![]);
    make_up!(rig1, up);
    let mut fwd_events1: Vec<FwdpadEvent> = Vec::new();
    make_fwd!(
        fwd1,
        MGR_PTR_SLOT,
        MGR_DISPATCH_ARCHIVED,
        Some((0x14, 0x18)),
        fwd_events1
    );
    host_23b0(0x1234, &mut st1, 0x77, &mut up, &mut fwd1);
    // 真体直连（同一 this·共享终收体＝S6 定谳·替身位→真体逐句合成）
    final_release(0x1234, &mut st1, 0x77, &mut up);
    assert_eq!(
        rig1.releases,
        vec![(0x1234, 0x77)],
        "NOTIF-UP U10 [23b0 i26]: orchestrator release stub preserved"
    );
    assert_eq!(
        (st1.link_prev, st1.link_next, st1.clear_50, st1.clear_54),
        (0, 0, 0, 0),
        "NOTIF-UP U10 [i21-i25]: four-domain cleared"
    );
    assert_eq!(
        st1.node_1c, 0,
        "NOTIF-UP U10 [final i12]: node A cleared via real body"
    );
    assert_eq!(
        rig1.bitgate15_calls,
        vec![0x1234],
        "NOTIF-UP U10 [final i5]: bitgate15 via real body"
    );
    assert_eq!(
        rig1.bitgate14_calls,
        vec![0x1234],
        "NOTIF-UP U10 [final i6/i7]: bitgate14"
    );
    assert_eq!(
        rig1.calls_7790,
        vec![(0x1234, 0x77)],
        "NOTIF-UP U10 [final i18-i20]: final forward"
    );
    assert!(
        rig1.events.iter().any(|e| matches!(
            e,
            UpstreamEvent::NodeBitOr {
                obj: 0x6100,
                off: 0x10,
                mask: 0x10000
            }
        )),
        "NOTIF-UP U10 [final i11]: node bit16 or-station"
    );
    assert_eq!(
        rig1.events
            .iter()
            .filter(|e| matches!(e, UpstreamEvent::LinkRewrite { .. }))
            .count(),
        2,
        "NOTIF-UP U10 [23b0 i12-i19]: gated unlink two writes"
    );
    assert_eq!(
        rig1.calls_7790.len(),
        1,
        "NOTIF-UP U10 [final i20]: single forward (ret 4·caller-cleared stack)"
    );
    // ——宿主 0x6f0f2420 编排＋真体直连（同形·节点 B 支）——
    let mut st2 = HostMirror {
        link_prev: 0x1100,
        link_next: 0x2200,
        flags_4c: 0,
        clear_50: 0,
        clear_54: 0,
        arr_base: 0,
        count_74: 0,
        subtree_108: 0x31_0000,
        pend_124: 0,
        node_1c: 0,
        node_20: 0x6200,
    };
    let mut rig2 = Rig::new(vec![]);
    make_up!(rig2, up);
    remove_segdel(0x7000, &mut st2, 0x42, &mut up);
    final_release(0x7000, &mut st2, 0x42, &mut up);
    assert_eq!(
        rig2.releases,
        vec![(0x7000, 0x42)],
        "NOTIF-UP U10 [2420 i27]: orchestrator release stub preserved"
    );
    assert_eq!(
        rig2.calls_7790,
        vec![(0x7000, 0x42)],
        "NOTIF-UP U10 [2420]: final forward via real body"
    );
    assert!(
        rig2.events
            .iter()
            .any(|e| matches!(e, UpstreamEvent::NodeBitOr { obj: 0x6200, .. })),
        "NOTIF-UP U10 [2420]: node B or-station"
    );
    assert_eq!(st2.node_20, 0, "NOTIF-UP U10 [2420]: node B cleared");
    assert!(
        rig2.events
            .iter()
            .any(|e| matches!(e, UpstreamEvent::SegDelete { .. }))
            == false,
        "NOTIF-UP U10 [2420]: pend=0 keeps seg delete gated off"
    );
    println!("NOTIF-UP U10 ok: dual-host wiring via real final body");
}

/// U11 摘要哈希门：e0291-notifmgr-ev.txt sha256 钉＋计数行（83/83）＋SEQ 标记。
#[test]
fn u11_notifmgr_summary_hash_gate() {
    let name = "e0291-notifmgr-ev.txt";
    let want_sha = "a6252b9578f12ed69b4bbe8886af1b2953a669a310f55ab127919239fd7d4662";
    let path = repo_root().join("evidence").join("summaries").join(name);
    let data = std::fs::read(&path)
        .unwrap_or_else(|e| panic!("NOTIF-UP U11 [{}]: read {:?}: {}", name, path, e));
    let got = common::sha256(&data);
    assert_eq!(
        got.iter().map(|b| format!("{:02x}", b)).collect::<String>(),
        want_sha,
        "NOTIF-UP U11 [{}]: sha256 pin",
        name
    );
    let text = String::from_utf8(data).expect("NOTIF-UP U11: utf-8");
    assert!(
        text.contains("TOTAL 83  PASS 83  FAIL 0"),
        "NOTIF-UP U11 [{}]: total line",
        name
    );
    assert!(
        text.contains("[S2] 0x6f109f90 全 24 条逐句"),
        "NOTIF-UP U11 [{}]: SEQ header",
        name
    );
    assert!(
        text.contains("[S4] vt 槽归容"),
        "NOTIF-UP U11 [{}]: vt slot section",
        name
    );
    println!("NOTIF-UP U11 ok: notifmgr summary hash gate");
}
