//! JASS 通知链上游排水循环族＋域门助体转录模型验收向量（E-0291 取证注记六十；
//! audio 台账轮 118·AUDIO-DRAINCIRC-W 2026-12-20·tr-audio 可写刀⑧消费落码）。
//!
//! 证据契约（在档，零新取证——消费窗零 REA job）：
//! - 权威面＝`docs/evidence/e0291.md` 取证注记六十（轮 114 AUDIO-NEIGH7-EV
//!   82993a2a7）：七体 extent PIN＋129 条 SEQ＋census 三通道×7＋jcc/rel 第二
//!   通道×8＋站窗×5＋twin/位门孪生/桩 extent＋带界链逐壁 cc 闭合。
//! - 既档 join＝`audio::notif_upstream`（轮 113 消费注记十）[`FWD_CALLEES`] 四
//!   callee 站序单源＋[`BAND_PINS`] 同带九体 extent 行；体 A→四排水族站窗＝
//!   注记五十四 OUT_A（四体 census E8 唯一站逐位 join）。
//! - 摘要检查计数：`evidence/summaries/e0291-neigh7-ev.txt` 9784B·sha256
//!   `bedd186ca8584fbc6a3ca2849b53741f9feb629c3d289c1c795e075d09de1c0c`·
//!   TOTAL 244 PASS；探针 `evidence/parsers/probe_audio_neigh7_ev.py`
//!   sha256 `dc06f185e98207963a44f258548180e4fdf424058d64623405122413ed244112`。
//! - 模型来源＝在库探针/摘要 PIN 机械引用：模型逐句转录、钉值机械引用，期望值
//!   绝不取自本实现输出（本文件期望表逐条自注记六十/摘要原文转抄）。
//! - UNPROVEN＝位门孪生 {0x6f10afe0/0x6f10af80} own-body（登记不展开＝替身）/
//!   四域 {+0x7c,+0x8c,+0x9c,+0xac} 域写方＝注册域窗／位门域词＝注册域窗／
//!   2d60/2e20 运行期引用通道＝他机——全部事件/替身承载不解释。
//! - 姊妹窗文件面互斥：本套件零触碰 `audio_notifup_e0291.rs`/
//!   `audio_notiftail_e0291.rs`/`notif_upstream.rs`/`notif_fwdpad.rs`。
//!
//! 验收向量：V0 钉表＋槽表＋OUT_A/带 join；V1 五 SEQ 权威表逐位对拍；V2 排水
//! 循环（域驱动 while·逐圈重读/disp8‖disp32 双形/空门直出）；V3 助体门矩阵
//! （arg2 零达第二对/双零才跳过/短路读序）；V4 界查元装载体双臂（越界/null/
//! 尾跳续走）；V5 vt[0] 释放清域（arg=1/清域写站/空槽门）；V6 转录替换载体
//! 端到端（站序契约恒等）；V7 census/位门孪生/孤儿；V8 摘要＋探针哈希门。
//! `--nocapture` 输出 `DRAIN-CIRC` 行。

use std::path::Path;

mod common;

use war3::audio::drain_circ::{
    drain_body, elem_load, free_slot, fwd_dispatch_transcribed, gate_helper, slot_for, DrainEvent,
    DrainHooks, ElemLoadOutcome, SeqRow, BITGATE_PINS, BODYA_CALL_SITES, CENSUS, DOM_2C70,
    DOM_2CA0, DOM_2CD0, DOM_2D00, DOM_ARR_BASE, DOM_COUNT, DOM_STEP, DRAIN_PINS, DRAIN_SEQ_2C70,
    DRAIN_SEQ_2CA0, DRAIN_SLOTS, ELEM_LOAD_SEQ_2D60, FN_BITGATE14, FN_BITGATE15, FN_DRAIN_2C70,
    FN_DRAIN_2CA0, FN_DRAIN_2CD0, FN_DRAIN_2D00, FN_ELEM_LOAD_2D60, FN_FREE_2E20, FN_GATE_2D90,
    FN_STUB_2E40, FN_TAIL_HOST_39440, FREE_SEQ_2E20, GATE_PAIR_A, GATE_PAIR_B, GATE_SEQ_2D90,
    JCC_REL_NOTE, NODE_BIT14_MASK, NODE_BIT15_MASK, NODE_WORKER_OFF, ST_2740_E9, ST_2C70_TO_GATE,
    ST_2CA0_TO_GATE, ST_2CD0_TO_GATE, ST_2D00_TO_GATE, ST_2D60_E9, ST_FREE_CLEAR, ST_FREE_VT0,
    ST_GATE_TO_14, ST_GATE_TO_15, TWIN_CALLER_2EA0, TWIN_ELEM_LOAD_2740, TWIN_PIN,
};
use war3::audio::notif_upstream::{UpstreamEvent, BAND_PINS, FWD_CALLEES};

/// 仓库根（读摘要/探针钉值用）。
fn repo_root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

// ---------------------------------------------------------------------------
// 期望表（注记六十 主面①③④⑤/S2/S3/S5 原文转抄——绝不取自实现输出）
// ---------------------------------------------------------------------------

/// V0 期望行（15 字段结构体承载·元组 trait 上限 12 不够）。
#[derive(Debug, PartialEq, Eq)]
struct ExpPin {
    name: &'static str,
    start: u32,
    size: u32,
    count: u32,
    kind: &'static str,
    pre_cc: u32,
    post_cc: u32,
    head8: &'static str,
    tail6: &'static str,
    domain_off: u32,
    disp_form: &'static str,
    call_site: u32,
    orphan: bool,
    sha256: &'static str,
    masked: &'static str,
}

/// V0 七邻体钉表期望（注记六十 主面①＋S2 机读转抄）。
const EXP_PINS: [ExpPin; 7] = [
    ExpPin {
        name: "drain_2c70",
        start: 0x6f0f2c70,
        size: 41,
        count: 20,
        kind: "ret_cc7",
        pre_cc: 15,
        post_cc: 7,
        head8: "558bec568bf18b46",
        tail6: "5f5e5dc20400",
        domain_off: 0x7c,
        disp_form: "disp8",
        call_site: 0x6f0f2c87,
        orphan: false,
        sha256: "c6ef3db5bdb8b8ddbd350143d7118b9f6eb35410d202e92b2fd7ae1c73ef9c14",
        masked: "452eefda2b2598c689b77fb223efcf36ca4e2710e9c8307d7c0dacd92f07ccf8",
    },
    ExpPin {
        name: "drain_2ca0",
        start: 0x6f0f2ca0,
        size: 47,
        count: 20,
        kind: "ret_cc1",
        pre_cc: 7,
        post_cc: 1,
        head8: "558bec568bf18b86",
        tail6: "5f5e5dc20400",
        domain_off: 0xac,
        disp_form: "disp32",
        call_site: 0x6f0f2cba,
        orphan: false,
        sha256: "640a7585b96f701497f919e66203ba49f134ac62b8ae75c111d83a3863766ad6",
        masked: "57e8c2abbd775b98fba0e169f2b4bff098f89612dc90dce921cce396b427b364",
    },
    ExpPin {
        name: "drain_2cd0",
        start: 0x6f0f2cd0,
        size: 47,
        count: 20,
        kind: "ret_cc1",
        pre_cc: 1,
        post_cc: 1,
        head8: "558bec568bf18b86",
        tail6: "5f5e5dc20400",
        domain_off: 0x9c,
        disp_form: "disp32",
        call_site: 0x6f0f2cea,
        orphan: false,
        sha256: "145527cfd5aa55b189e939997bbb29204ce2fdb3464f9e633728d99f1e1c2f0c",
        masked: "b8beaac9ebea8af50f1787957bc90fe510a78ac45a0e90fb39fcc5af3227c514",
    },
    ExpPin {
        name: "drain_2d00",
        start: 0x6f0f2d00,
        size: 47,
        count: 20,
        kind: "ret_cc1",
        pre_cc: 1,
        post_cc: 1,
        head8: "558bec568bf18b86",
        tail6: "5f5e5dc20400",
        domain_off: 0x8c,
        disp_form: "disp32",
        call_site: 0x6f0f2d1a,
        orphan: false,
        sha256: "67adda54ec45823c11d12b33ce660db118ddc82eb1ba81598074a98119fd5b28",
        masked: "8a8bd5868618c9f4c9fa68988025304aa5490ee2d9e6fc8a8f4dbeb890debb61",
    },
    ExpPin {
        name: "elem_load_2d60",
        start: 0x6f0f2d60,
        size: 34,
        count: 14,
        kind: "ret_cc14",
        pre_cc: 2,
        post_cc: 14,
        head8: "558bec8b55083b51",
        tail6: "00005dc20800",
        domain_off: 0,
        disp_form: "",
        call_site: 0,
        orphan: true,
        sha256: "2d7aafb3dbb0723e02e0092ece8554a2bca9c81c1d7ce2c6f210ee5ede8af18b",
        masked: "631b7e1fa6bc37afc6614a085d45d91e778243c87e8c44eb44caf733d8f32f25",
    },
    ExpPin {
        name: "gate_2d90",
        start: 0x6f0f2d90,
        size: 56,
        count: 21,
        kind: "ret_cc8",
        pre_cc: 14,
        post_cc: 8,
        head8: "558bec837d0c0056",
        tail6: "005e5dc20800",
        domain_off: 0,
        disp_form: "",
        call_site: 0,
        orphan: false,
        sha256: "b38243ee19c6e81d09102e729ba77865e8c09510a0af23287f015c1d1a776a25",
        masked: "4d128add93a30fa1b3b6ca0557ce9d16f36ce710a2a48c34aa88c93b6e724ccf",
    },
    ExpPin {
        name: "free_2e20",
        start: 0x6f0f2e20,
        size: 30,
        count: 14,
        kind: "ret_cc2",
        pre_cc: 11,
        post_cc: 2,
        head8: "558bec568b75088b",
        tail6: "005e5dc20400",
        domain_off: 0,
        disp_form: "",
        call_site: 0,
        orphan: true,
        sha256: "36d5c14c15032ef365a0657b742e64be9a7742abf030b6f0432e8c2e8a98d1d6",
        masked: "36d5c14c15032ef365a0657b742e64be9a7742abf030b6f0432e8c2e8a98d1d6",
    },
];

/// V0 twin 2740 extent 期望（注记六十 主面③/S5·登记不展开面＝extent 级）。
const EXP_TWIN: (&str, u32, u32, u32, &'static str, u32, bool, &'static str) = (
    "twin_2740",
    0x6f0f2740,
    34,
    14,
    "ret_cc14",
    15,
    false,
    "d387e023489c6298f9ad8a519db58dec9a9d253c188c4ff5314b06df85144947",
);

/// V0 census 期望（体, e8 站表, e9 站表, dw 表）（注记六十 S3/S5 转抄）。
const EXP_CENSUS: [(u32, &[u32], &[u32], &[u32]); 8] = [
    (0x6f0f2c70, &[0x6f0f2d53], &[], &[]),
    (0x6f0f2ca0, &[0x6f0f2d3b], &[], &[]),
    (0x6f0f2cd0, &[0x6f0f2d43], &[], &[]),
    (0x6f0f2d00, &[0x6f0f2d4b], &[], &[]),
    (0x6f0f2d60, &[], &[], &[]),
    (
        0x6f0f2d90,
        &[0x6f039498, 0x6f0f2c87, 0x6f0f2cba, 0x6f0f2cea, 0x6f0f2d1a],
        &[0x6f0f2759, 0x6f0f2d79],
        &[],
    ),
    (0x6f0f2e20, &[], &[], &[]),
    (0x6f0f2740, &[0x6f0f2ea0], &[], &[]),
];

/// V1 排水族体一 0x6f0f2c70 SEQ 期望（摘要 S2.6f0f2c70 原文转抄·20 条）。
const EXP_DRAIN_2C70: [SeqRow; 20] = [
    ("6f0f2c70", "55", "push", "ebp"),
    ("6f0f2c71", "8bec", "mov", "ebp, esp"),
    ("6f0f2c73", "56", "push", "esi"),
    ("6f0f2c74", "8bf1", "mov", "esi, ecx"),
    ("6f0f2c76", "8b467c", "mov", "eax, dword ptr [esi + 0x7c]"),
    ("6f0f2c79", "85c0", "test", "eax, eax"),
    ("6f0f2c7b", "7417", "je", "0x6f0f2c94"),
    ("6f0f2c7d", "57", "push", "edi"),
    ("6f0f2c7e", "8b7d08", "mov", "edi, dword ptr [ebp + 8]"),
    ("6f0f2c81", "57", "push", "edi"),
    ("6f0f2c82", "ff7008", "push", "dword ptr [eax + 8]"),
    ("6f0f2c85", "8bce", "mov", "ecx, esi"),
    ("6f0f2c87", "e804010000", "call", "0x6f0f2d90"),
    ("6f0f2c8c", "8b467c", "mov", "eax, dword ptr [esi + 0x7c]"),
    ("6f0f2c8f", "85c0", "test", "eax, eax"),
    ("6f0f2c91", "75ee", "jne", "0x6f0f2c81"),
    ("6f0f2c93", "5f", "pop", "edi"),
    ("6f0f2c94", "5e", "pop", "esi"),
    ("6f0f2c95", "5d", "pop", "ebp"),
    ("6f0f2c96", "c20400", "ret", "4"),
];

/// V1 排水族体二 0x6f0f2ca0 SEQ 期望（摘要 S2.6f0f2ca0 原文转抄·20 条）。
const EXP_DRAIN_2CA0: [SeqRow; 20] = [
    ("6f0f2ca0", "55", "push", "ebp"),
    ("6f0f2ca1", "8bec", "mov", "ebp, esp"),
    ("6f0f2ca3", "56", "push", "esi"),
    ("6f0f2ca4", "8bf1", "mov", "esi, ecx"),
    (
        "6f0f2ca6",
        "8b86ac000000",
        "mov",
        "eax, dword ptr [esi + 0xac]",
    ),
    ("6f0f2cac", "85c0", "test", "eax, eax"),
    ("6f0f2cae", "741a", "je", "0x6f0f2cca"),
    ("6f0f2cb0", "57", "push", "edi"),
    ("6f0f2cb1", "8b7d08", "mov", "edi, dword ptr [ebp + 8]"),
    ("6f0f2cb4", "57", "push", "edi"),
    ("6f0f2cb5", "ff7008", "push", "dword ptr [eax + 8]"),
    ("6f0f2cb8", "8bce", "mov", "ecx, esi"),
    ("6f0f2cba", "e8d1000000", "call", "0x6f0f2d90"),
    (
        "6f0f2cbf",
        "8b86ac000000",
        "mov",
        "eax, dword ptr [esi + 0xac]",
    ),
    ("6f0f2cc5", "85c0", "test", "eax, eax"),
    ("6f0f2cc7", "75eb", "jne", "0x6f0f2cb4"),
    ("6f0f2cc9", "5f", "pop", "edi"),
    ("6f0f2cca", "5e", "pop", "esi"),
    ("6f0f2ccb", "5d", "pop", "ebp"),
    ("6f0f2ccc", "c20400", "ret", "4"),
];

/// V1 界查元装载体 0x6f0f2d60 SEQ 期望（摘要 S2.6f0f2d60 原文转抄·14 条）。
const EXP_ELEM_LOAD_2D60: [SeqRow; 14] = [
    ("6f0f2d60", "55", "push", "ebp"),
    ("6f0f2d61", "8bec", "mov", "ebp, esp"),
    ("6f0f2d63", "8b5508", "mov", "edx, dword ptr [ebp + 8]"),
    ("6f0f2d66", "3b5174", "cmp", "edx, dword ptr [ecx + 0x74]"),
    ("6f0f2d69", "7313", "jae", "0x6f0f2d7e"),
    ("6f0f2d6b", "8b4164", "mov", "eax, dword ptr [ecx + 0x64]"),
    ("6f0f2d6e", "8b0490", "mov", "eax, dword ptr [eax + edx*4]"),
    ("6f0f2d71", "85c0", "test", "eax, eax"),
    ("6f0f2d73", "7409", "je", "0x6f0f2d7e"),
    ("6f0f2d75", "894508", "mov", "dword ptr [ebp + 8], eax"),
    ("6f0f2d78", "5d", "pop", "ebp"),
    ("6f0f2d79", "e912000000", "jmp", "0x6f0f2d90"),
    ("6f0f2d7e", "5d", "pop", "ebp"),
    ("6f0f2d7f", "c20800", "ret", "8"),
];

/// V1 双域对门助体 0x6f0f2d90 SEQ 期望（摘要 S2.6f0f2d90 原文转抄·21 条）。
const EXP_GATE_2D90: [SeqRow; 21] = [
    ("6f0f2d90", "55", "push", "ebp"),
    ("6f0f2d91", "8bec", "mov", "ebp, esp"),
    ("6f0f2d93", "837d0c00", "cmp", "dword ptr [ebp + 0xc], 0"),
    ("6f0f2d97", "56", "push", "esi"),
    ("6f0f2d98", "8b7508", "mov", "esi, dword ptr [ebp + 8]"),
    ("6f0f2d9b", "7413", "je", "0x6f0f2db0"),
    ("6f0f2d9d", "837e3400", "cmp", "dword ptr [esi + 0x34], 0"),
    ("6f0f2da1", "7506", "jne", "0x6f0f2da9"),
    ("6f0f2da3", "837e3800", "cmp", "dword ptr [esi + 0x38], 0"),
    ("6f0f2da7", "7407", "je", "0x6f0f2db0"),
    ("6f0f2da9", "8bce", "mov", "ecx, esi"),
    ("6f0f2dab", "e830820100", "call", "0x6f10afe0"),
    ("6f0f2db0", "837e2400", "cmp", "dword ptr [esi + 0x24], 0"),
    ("6f0f2db4", "7506", "jne", "0x6f0f2dbc"),
    ("6f0f2db6", "837e2800", "cmp", "dword ptr [esi + 0x28], 0"),
    ("6f0f2dba", "7407", "je", "0x6f0f2dc3"),
    ("6f0f2dbc", "8bce", "mov", "ecx, esi"),
    ("6f0f2dbe", "e8bd810100", "call", "0x6f10af80"),
    ("6f0f2dc3", "5e", "pop", "esi"),
    ("6f0f2dc4", "5d", "pop", "ebp"),
    ("6f0f2dc5", "c20800", "ret", "8"),
];

/// V1 vt[0] 释放清域体 0x6f0f2e20 SEQ 期望（摘要 S2.6f0f2e20 原文转抄·14 条）。
const EXP_FREE_2E20: [SeqRow; 14] = [
    ("6f0f2e20", "55", "push", "ebp"),
    ("6f0f2e21", "8bec", "mov", "ebp, esp"),
    ("6f0f2e23", "56", "push", "esi"),
    ("6f0f2e24", "8b7508", "mov", "esi, dword ptr [ebp + 8]"),
    ("6f0f2e27", "8b0e", "mov", "ecx, dword ptr [esi]"),
    ("6f0f2e29", "85c9", "test", "ecx, ecx"),
    ("6f0f2e2b", "740c", "je", "0x6f0f2e39"),
    ("6f0f2e2d", "8b01", "mov", "eax, dword ptr [ecx]"),
    ("6f0f2e2f", "6a01", "push", "1"),
    ("6f0f2e31", "ff10", "call", "dword ptr [eax]"),
    ("6f0f2e33", "c70600000000", "mov", "dword ptr [esi], 0"),
    ("6f0f2e39", "5e", "pop", "esi"),
    ("6f0f2e3a", "5d", "pop", "ebp"),
    ("6f0f2e3b", "c20400", "ret", "4"),
];

// ---------------------------------------------------------------------------
// 注入替身记录面（RefCell 假存＋读序日志；替身策略≠引擎语义·双零门/推进皆测策）
// ---------------------------------------------------------------------------

/// 平面假存 (对象,偏移)→值＋读序日志。
struct Mem {
    cells: std::collections::BTreeMap<(u32, u32), u32>,
    reads: Vec<(u32, u32)>,
}

impl Mem {
    fn new(pairs: &[(u32, u32, u32)]) -> Self {
        Self {
            cells: pairs.iter().map(|&(o, f, v)| ((o, f), v)).collect(),
            reads: Vec::new(),
        }
    }
    /// 机读读站（入日志）。
    fn get(&mut self, obj: u32, off: u32) -> u32 {
        self.reads.push((obj, off));
        self.cells.get(&(obj, off)).copied().unwrap_or(0)
    }
    /// 免日志读（替身策略内部用）。
    fn peek(&self, obj: u32, off: u32) -> u32 {
        self.cells.get(&(obj, off)).copied().unwrap_or(0)
    }
    fn set(&mut self, obj: u32, off: u32, val: u32) {
        self.cells.insert((obj, off), val);
    }
    /// RefCell 装配（替身闭包与读日志共享面）。
    fn cell(pairs: &[(u32, u32, u32)]) -> std::cell::RefCell<Mem> {
        std::cell::RefCell::new(Mem::new(pairs))
    }
}

/// 被动替身装配（位门不推进·逐测试作用域展开 disjoint 捕获）。
macro_rules! make_hooks {
    ($mem:expr, $events:expr, $b15:expr, $b14:expr, $vt:expr, $name:ident) => {
        let mut obj_reader = |o: u32, f: u32| $mem.borrow_mut().get(o, f);
        let mut elem_at =
            |b: u32, i: u32| $mem.borrow_mut().get(b.wrapping_add(i.wrapping_mul(4)), 0);
        let mut bitgate15 = |w: u32| $b15.push(w);
        let mut bitgate14 = |w: u32| $b14.push(w);
        let mut vt_slot0 = |o: u32, a: u32| $vt.push((o, a));
        let mut $name = DrainHooks {
            obj_reader: &mut obj_reader,
            elem_at: &mut elem_at,
            bitgate15: &mut bitgate15,
            bitgate14: &mut bitgate14,
            vt_slot0: &mut vt_slot0,
            events: &mut $events,
        };
    };
}

/// 推进替身装配（bit15 站策略＝按结点 +0 链推进排水域头：非零头→头[+0]；测试
/// 策略承载排水终止·引擎推进机制＝位门孪生 own-body UNPROVEN）。
macro_rules! make_hooks_pop {
    ($mem:expr, $events:expr, $this:expr, $b15:expr, $b14:expr, $vt:expr, $name:ident) => {
        let this_v: u32 = $this;
        let mut obj_reader = |o: u32, f: u32| $mem.borrow_mut().get(o, f);
        let mut elem_at =
            |b: u32, i: u32| $mem.borrow_mut().get(b.wrapping_add(i.wrapping_mul(4)), 0);
        let mut bitgate15 = |w: u32| {
            $b15.push(w);
            let mut m = $mem.borrow_mut();
            for &d in &[0x7cu32, 0x8c, 0x9c, 0xac] {
                let h = m.peek(this_v, d);
                if h != 0 && m.peek(h, NODE_WORKER_OFF) == w {
                    let next = m.peek(h, 0);
                    m.set(this_v, d, next);
                    break;
                }
            }
        };
        let mut bitgate14 = |w: u32| $b14.push(w);
        let mut vt_slot0 = |o: u32, a: u32| $vt.push((o, a));
        let mut $name = DrainHooks {
            obj_reader: &mut obj_reader,
            elem_at: &mut elem_at,
            bitgate15: &mut bitgate15,
            bitgate14: &mut bitgate14,
            vt_slot0: &mut vt_slot0,
            events: &mut $events,
        };
    };
}

/// V0 钉表＋槽表＋OUT_A/带 join＋域谱（注记六十 主面①②⑥＋注记五十四 OUT_A）。
#[test]
fn v0_pins_slots_and_joins() {
    assert_eq!(
        DRAIN_PINS.len(),
        EXP_PINS.len(),
        "DRAIN-CIRC V0 [pins]: row count"
    );
    for (exp, p) in EXP_PINS.iter().zip(DRAIN_PINS.iter()) {
        let got = ExpPin {
            name: p.name,
            start: p.start,
            size: p.size,
            count: p.count,
            kind: p.kind,
            pre_cc: p.pre_cc,
            post_cc: p.post_cc,
            head8: p.head8,
            tail6: p.tail6,
            domain_off: p.domain_off,
            disp_form: p.disp_form,
            call_site: p.call_site,
            orphan: p.orphan,
            sha256: p.sha256,
            masked: p.masked_sha256,
        };
        assert_eq!(&got, exp, "DRAIN-CIRC V0 [{}]: pin row", exp.name);
    }
    // twin 2740 extent（登记不展开＝extent 级承载）
    let t = &TWIN_PIN;
    let got_twin = (
        t.name, t.start, t.size, t.count, t.kind, t.pre_cc, t.orphan, t.sha256,
    );
    assert_eq!(got_twin, EXP_TWIN, "DRAIN-CIRC V0 [twin_2740]: extent row");
    // 带界链 pre/post cc 闭合谱（主面① 2c70–cc7–2ca0–cc1–2cd0–cc1–2d00–cc1–体 A–
    // cc2–2d60–cc14–2d90–cc8–体 B–cc11–2e20–cc2–0x6f0f2e40）
    let cc: Vec<(u32, u32, u32)> = DRAIN_PINS
        .iter()
        .map(|p| (p.start, p.pre_cc, p.post_cc))
        .collect();
    assert_eq!(
        cc,
        vec![
            (0x6f0f2c70, 15, 7),
            (0x6f0f2ca0, 7, 1),
            (0x6f0f2cd0, 1, 1),
            (0x6f0f2d00, 1, 1),
            (0x6f0f2d60, 2, 14),
            (0x6f0f2d90, 14, 8),
            (0x6f0f2e20, 11, 2),
        ],
        "DRAIN-CIRC V0 [band cc]: wall chain"
    );
    // 域谱：步距 0x10 四槽 {+0x7c,+0x8c,+0x9c,+0xac}（主面② 机读）
    let mut doms: Vec<u32> = DRAIN_PINS
        .iter()
        .filter(|p| p.disp_form != "")
        .map(|p| p.domain_off)
        .collect();
    doms.sort_unstable();
    assert_eq!(
        doms,
        vec![0x7c, 0x8c, 0x9c, 0xac],
        "DRAIN-CIRC V0 [domain]: 0x10-step four slots"
    );
    assert_eq!(
        doms[3] - doms[0],
        3 * DOM_STEP,
        "DRAIN-CIRC V0 [domain]: step span"
    );
    assert_eq!(
        DOM_2CA0 - DOM_2CD0,
        DOM_STEP,
        "DRAIN-CIRC V0 [dom 2ca0-2cd0]"
    );
    assert_eq!(
        DOM_2CD0 - DOM_2D00,
        DOM_STEP,
        "DRAIN-CIRC V0 [dom 2cd0-2d00]"
    );
    assert_eq!(
        DOM_2D00 - DOM_2C70,
        DOM_STEP,
        "DRAIN-CIRC V0 [dom 2d00-2c70]"
    );
    assert_eq!(DOM_2C70, 0x7c, "DRAIN-CIRC V0 [dom 2c70 disp8]");
    // 槽表＝族钉行投影（前四行域/站列逐字段一致）＋站序＝FWD_CALLEES
    assert_eq!(DRAIN_SLOTS.len(), 4, "DRAIN-CIRC V0 [slots]: row count");
    for s in DRAIN_SLOTS.iter() {
        let p = DRAIN_PINS
            .iter()
            .find(|p| p.start == s.start)
            .expect("DRAIN-CIRC V0: slot has pin row");
        assert_eq!(
            (s.name, s.domain_off, s.disp_form, s.call_site),
            (p.name, p.domain_off, p.disp_form, p.call_site),
            "DRAIN-CIRC V0 [{}]: slot == pin projection",
            s.name
        );
    }
    let slot_starts: Vec<u32> = FWD_CALLEES
        .iter()
        .map(|&c| slot_for(c).expect("DRAIN-CIRC V0: callee has slot").start)
        .collect();
    assert_eq!(
        slot_starts, FWD_CALLEES,
        "DRAIN-CIRC V0 [slots]: station order == FWD_CALLEES"
    );
    // OUT_A join：体 A→四排水族站窗（站,target）与 census E8 唯一站逐位配对
    for (i, &(site, target)) in BODYA_CALL_SITES.iter().enumerate() {
        assert_eq!(
            target, FWD_CALLEES[i],
            "DRAIN-CIRC V0 [out_a#{}]: target order",
            i
        );
        let row = CENSUS
            .iter()
            .find(|r| r.body == target)
            .expect("DRAIN-CIRC V0: census row");
        assert_eq!(
            row.e8_sites,
            &[site],
            "DRAIN-CIRC V0 [out_a#{:x}]: census e8 unique station",
            target
        );
    }
    // 同带 live join：notif_upstream BAND_PINS 同址行 extent 恒等（轮 113 单源）
    for p in DRAIN_PINS.iter() {
        let b = BAND_PINS
            .iter()
            .find(|b| b.start == p.start)
            .unwrap_or_else(|| panic!("DRAIN-CIRC V0 [{}]: band row missing", p.name));
        assert_eq!(
            (b.size, b.count, b.kind),
            (p.size, p.count, p.kind),
            "DRAIN-CIRC V0 [{}]: band extent live join",
            p.name
        );
    }
    // 位门孪生域对常量（主面⑦ 机械形差互证）
    assert_eq!(GATE_PAIR_A, (0x34, 0x38), "DRAIN-CIRC V0 [gate pair A]");
    assert_eq!(GATE_PAIR_B, (0x24, 0x28), "DRAIN-CIRC V0 [gate pair B]");
    // 地址锚族（机读·模块常量与注记六十 逐位恒等）
    assert_eq!(FN_DRAIN_2C70, 0x6f0f2c70, "DRAIN-CIRC V0 [anchor 2c70]");
    assert_eq!(FN_DRAIN_2CA0, 0x6f0f2ca0, "DRAIN-CIRC V0 [anchor 2ca0]");
    assert_eq!(FN_DRAIN_2CD0, 0x6f0f2cd0, "DRAIN-CIRC V0 [anchor 2cd0]");
    assert_eq!(FN_DRAIN_2D00, 0x6f0f2d00, "DRAIN-CIRC V0 [anchor 2d00]");
    assert_eq!(FN_ELEM_LOAD_2D60, 0x6f0f2d60, "DRAIN-CIRC V0 [anchor 2d60]");
    assert_eq!(
        TWIN_ELEM_LOAD_2740, 0x6f0f2740,
        "DRAIN-CIRC V0 [anchor 2740]"
    );
    assert_eq!(FN_GATE_2D90, 0x6f0f2d90, "DRAIN-CIRC V0 [anchor 2d90]");
    assert_eq!(FN_FREE_2E20, 0x6f0f2e20, "DRAIN-CIRC V0 [anchor 2e20]");
    println!("DRAIN-CIRC V0 ok: 7 pins + twin + slots + OUT_A/band joins");
}

/// V1 五 SEQ 权威表逐位对拍（摘要 S2 原文转抄×89 行）。
#[test]
fn v1_seq_tables() {
    assert_eq!(
        DRAIN_SEQ_2C70, EXP_DRAIN_2C70,
        "DRAIN-CIRC V1 [S2.6f0f2c70]: 20 rows equality"
    );
    assert_eq!(
        DRAIN_SEQ_2CA0, EXP_DRAIN_2CA0,
        "DRAIN-CIRC V1 [S2.6f0f2ca0]: 20 rows equality"
    );
    assert_eq!(
        ELEM_LOAD_SEQ_2D60, EXP_ELEM_LOAD_2D60,
        "DRAIN-CIRC V1 [S2.6f0f2d60]: 14 rows equality"
    );
    assert_eq!(
        GATE_SEQ_2D90, EXP_GATE_2D90,
        "DRAIN-CIRC V1 [S2.6f0f2d90]: 21 rows equality"
    );
    assert_eq!(
        FREE_SEQ_2E20, EXP_FREE_2E20,
        "DRAIN-CIRC V1 [S2.6f0f2e20]: 14 rows equality"
    );
    // 模板形差：2c70 域行 8b467c（disp8）vs 2ca0 域行 8b86ac000000（disp32）
    assert_eq!(
        (DRAIN_SEQ_2C70[4].2, DRAIN_SEQ_2C70[4].3),
        ("mov", "eax, dword ptr [esi + 0x7c]"),
        "DRAIN-CIRC V1 [2c70 i5]: disp8 domain row"
    );
    assert_eq!(
        (DRAIN_SEQ_2CA0[4].2, DRAIN_SEQ_2CA0[4].3),
        ("mov", "eax, dword ptr [esi + 0xac]"),
        "DRAIN-CIRC V1 [2ca0 i5]: disp32 domain row"
    );
    println!("DRAIN-CIRC V1 ok: five SEQ tables (89 rows) bitwise");
}

/// V2 排水循环：域驱动 while（两结点链推进）＋逐圈域重读＋disp8‖disp32 双形
/// ＋空门直出。
#[test]
fn v2_drain_loop() {
    let this = 0x1234;
    // 2ca0（disp32）域 +0xac 链：A1→w1/f34=1→A2→w2/f34=1→空；结点 +0=链推进（测策）
    let mem = Mem::cell(&[
        (this, 0xac, 0xA100),
        (0xA100, 0, 0xA200),
        (0xA100, NODE_WORKER_OFF, 0xB100),
        (0xB100, GATE_PAIR_A.0, 1),
        (0xA200, 0, 0),
        (0xA200, NODE_WORKER_OFF, 0xB200),
        (0xB200, GATE_PAIR_A.0, 1),
    ]);
    let mut events: Vec<DrainEvent> = Vec::new();
    let mut b15: Vec<u32> = Vec::new();
    let mut b14: Vec<u32> = Vec::new();
    let mut vt: Vec<(u32, u32)> = Vec::new();
    {
        make_hooks_pop!(mem, events, this, b15, b14, vt, h);
        drain_body(this, 0x77, &DRAIN_SLOTS[0], &mut h); // drain_2ca0
    }
    // 逐圈域重读机读：域读×3（初读＋每圈重读）＋工作体读×2＋助体门域读×6
    //（每圈 pair A 首域读后短路＋pair B 双读＝arg2≠0·f34=1 形）
    assert_eq!(
        mem.borrow().reads,
        vec![
            (this, 0xac),
            (0xA100, NODE_WORKER_OFF),
            (0xB100, GATE_PAIR_A.0),
            (0xB100, GATE_PAIR_B.0),
            (0xB100, GATE_PAIR_B.1),
            (this, 0xac),
            (0xA200, NODE_WORKER_OFF),
            (0xB200, GATE_PAIR_A.0),
            (0xB200, GATE_PAIR_B.0),
            (0xB200, GATE_PAIR_B.1),
            (this, 0xac),
        ],
        "DRAIN-CIRC V2 [i5/i14]: per-iteration domain re-read + worker/gate reads"
    );
    assert_eq!(
        events,
        vec![
            DrainEvent::GateCall {
                site: ST_2CA0_TO_GATE,
                worker: 0xB100,
                arg2: 0x77
            },
            DrainEvent::BitGate15 {
                site: ST_GATE_TO_15,
                worker: 0xB100
            },
            DrainEvent::GateCall {
                site: ST_2CA0_TO_GATE,
                worker: 0xB200,
                arg2: 0x77
            },
            DrainEvent::BitGate15 {
                site: ST_GATE_TO_15,
                worker: 0xB200
            },
        ],
        "DRAIN-CIRC V2 [i10-i13]: gate calls (arg1=worker, arg2=edi 转发参)＋助体位门交错"
    );
    assert_eq!(
        b15,
        vec![0xB100, 0xB200],
        "DRAIN-CIRC V2 [bit15]: twin calls"
    );
    assert!(b14.is_empty(), "DRAIN-CIRC V2 [pair B]: zero fields skip");
    // disp8 短形同模板（2c70·域 +0x7c·站 0x6f0f2c87）
    let mem8 = Mem::cell(&[
        (this, 0x7c, 0xC100),
        (0xC100, NODE_WORKER_OFF, 0xD100),
        (0xD100, GATE_PAIR_A.0, 1),
    ]);
    let mut events8: Vec<DrainEvent> = Vec::new();
    let mut b15x: Vec<u32> = Vec::new();
    let mut b14x: Vec<u32> = Vec::new();
    let mut vtx: Vec<(u32, u32)> = Vec::new();
    {
        make_hooks_pop!(mem8, events8, this, b15x, b14x, vtx, h);
        drain_body(this, 0x88, &DRAIN_SLOTS[3], &mut h); // drain_2c70
    }
    assert_eq!(
        events8,
        vec![
            DrainEvent::GateCall {
                site: ST_2C70_TO_GATE,
                worker: 0xD100,
                arg2: 0x88
            },
            DrainEvent::BitGate15 {
                site: ST_GATE_TO_15,
                worker: 0xD100
            },
        ],
        "DRAIN-CIRC V2 [2c70]: disp8 short form same template"
    );
    // 空门直出（i6/i7 je＝零事件·仅一次域读·工作体零读）
    let mem0 = Mem::cell(&[(this, 0xac, 0)]);
    let mut events0: Vec<DrainEvent> = Vec::new();
    let mut b15z: Vec<u32> = Vec::new();
    let mut b14z: Vec<u32> = Vec::new();
    let mut vtz: Vec<(u32, u32)> = Vec::new();
    {
        make_hooks!(mem0, events0, b15z, b14z, vtz, h);
        drain_body(this, 0x77, &DRAIN_SLOTS[0], &mut h);
    }
    assert!(
        events0.is_empty() && b15z.is_empty(),
        "DRAIN-CIRC V2 [i6/i7 je]: empty gate zero events"
    );
    assert_eq!(
        mem0.borrow().reads,
        vec![(this, 0xac)],
        "DRAIN-CIRC V2 [empty]: single domain read only"
    );
    println!("DRAIN-CIRC V2 ok: drain while-loop + re-read + dual forms");
}

/// V3 助体门矩阵：arg2 零达第二对（i6 je 靶 0x6f0f2db0 机读）＋双零才跳过＋
/// 短路读序（首非零 f38 不读）＋ret 8。
#[test]
fn v3_gate_matrix() {
    let w = 0xBEEF;
    // a. arg2=0·全零：第一对整体不读（arg2 门跳跃）·第二对双零跳过＝零调用
    let mem = Mem::cell(&[]);
    let mut ev: Vec<DrainEvent> = Vec::new();
    let (mut b15, mut b14, mut vt) = (Vec::new(), Vec::new(), Vec::new());
    {
        make_hooks!(mem, ev, b15, b14, vt, h);
        gate_helper(w, 0, &mut h);
    }
    assert!(
        ev.is_empty() && b15.is_empty() && b14.is_empty(),
        "DRAIN-CIRC V3 [a]: arg2=0 all-zero zero calls"
    );
    assert_eq!(
        mem.borrow().reads,
        vec![(w, 0x24), (w, 0x28)],
        "DRAIN-CIRC V3 [a i6 je→0x6f0f2db0]: pair A skipped, pair B read (双零跳过)"
    );
    // b. arg2=0·f24=1：BitGate14 直发（f28 短路不读）
    let mem = Mem::cell(&[(w, 0x24, 1)]);
    let mut ev: Vec<DrainEvent> = Vec::new();
    let (mut b15, mut b14, mut vt) = (Vec::new(), Vec::new(), Vec::new());
    {
        make_hooks!(mem, ev, b15, b14, vt, h);
        gate_helper(w, 0, &mut h);
    }
    assert_eq!(
        ev,
        vec![DrainEvent::BitGate14 {
            site: ST_GATE_TO_14,
            worker: w
        }],
        "DRAIN-CIRC V3 [b]: pair B fires with arg2=0"
    );
    assert_eq!(
        mem.borrow().reads,
        vec![(w, 0x24)],
        "DRAIN-CIRC V3 [b i13/i14 jne]: f28 short-circuit not read"
    );
    // c. arg2≠0·第一对双零：无 BitGate15·第二对续走（读序 34→38→24→28）
    let mem = Mem::cell(&[]);
    let mut ev: Vec<DrainEvent> = Vec::new();
    let (mut b15, mut b14, mut vt) = (Vec::new(), Vec::new(), Vec::new());
    {
        make_hooks!(mem, ev, b15, b14, vt, h);
        gate_helper(w, 0x99, &mut h);
    }
    assert!(
        b15.is_empty() && b14.is_empty(),
        "DRAIN-CIRC V3 [c]: both pairs zero zero calls"
    );
    assert_eq!(
        mem.borrow().reads,
        vec![(w, 0x34), (w, 0x38), (w, 0x24), (w, 0x28)],
        "DRAIN-CIRC V3 [c i7-i16]: pair read order"
    );
    // d. arg2≠0·f34=1：BitGate15 直发（f38 不读）＋第二对双零不读后续
    let mem = Mem::cell(&[(w, 0x34, 1)]);
    let mut ev: Vec<DrainEvent> = Vec::new();
    let (mut b15, mut b14, mut vt) = (Vec::new(), Vec::new(), Vec::new());
    {
        make_hooks!(mem, ev, b15, b14, vt, h);
        gate_helper(w, 0x99, &mut h);
    }
    assert_eq!(
        ev,
        vec![DrainEvent::BitGate15 {
            site: ST_GATE_TO_15,
            worker: w
        }],
        "DRAIN-CIRC V3 [d]: pair A fires"
    );
    assert_eq!(
        mem.borrow().reads,
        vec![(w, 0x34), (w, 0x24), (w, 0x28)],
        "DRAIN-CIRC V3 [d i8 jne]: f38 short-circuit not read"
    );
    // e. 两对全非零：BitGate15→BitGate14 站序
    let mem = Mem::cell(&[(w, 0x34, 1), (w, 0x24, 2)]);
    let mut ev: Vec<DrainEvent> = Vec::new();
    let (mut b15, mut b14, mut vt) = (Vec::new(), Vec::new(), Vec::new());
    {
        make_hooks!(mem, ev, b15, b14, vt, h);
        gate_helper(w, 0x99, &mut h);
    }
    assert_eq!(
        ev,
        vec![
            DrainEvent::BitGate15 {
                site: ST_GATE_TO_15,
                worker: w
            },
            DrainEvent::BitGate14 {
                site: ST_GATE_TO_14,
                worker: w
            },
        ],
        "DRAIN-CIRC V3 [e]: 15→14 station order"
    );
    // f. 第二对 f28=1（f24=0 走完两读）：BitGate14 发（双零才跳过反面）
    let mem = Mem::cell(&[(w, 0x28, 1)]);
    let mut ev: Vec<DrainEvent> = Vec::new();
    let (mut b15, mut b14, mut vt) = (Vec::new(), Vec::new(), Vec::new());
    {
        make_hooks!(mem, ev, b15, b14, vt, h);
        gate_helper(w, 0x99, &mut h);
    }
    assert_eq!(
        ev,
        vec![DrainEvent::BitGate14 {
            site: ST_GATE_TO_14,
            worker: w
        }],
        "DRAIN-CIRC V3 [f i15/i16]: f28 nonzero fires"
    );
    println!("DRAIN-CIRC V3 ok: gate matrix + short-circuit read order");
}

/// V4 界查元装载体双臂：越界/null 退路（ret 8 零事件）＋在界尾跳续走
/// （arg 槽改写＋助体直调）。
#[test]
fn v4_elem_load_arms() {
    let this = 0x6000;
    // a. 在界非零元：尾跳臂（ElemTailJump 事件＋助体续走·arg2 透传）
    let mem = Mem::cell(&[
        (this, DOM_COUNT, 3),
        (this, DOM_ARR_BASE, 0x70_0000),
        (0x70_0000 + 1 * 4, 0, 0xF00D),
        (0xF00D, GATE_PAIR_A.0, 1),
    ]);
    let mut ev: Vec<DrainEvent> = Vec::new();
    let (mut b15, mut b14, mut vt) = (Vec::new(), Vec::new(), Vec::new());
    {
        make_hooks!(mem, ev, b15, b14, vt, h);
        let out = elem_load(this, 1, 0x55, &mut h);
        assert_eq!(
            out,
            ElemLoadOutcome::TailJumped(0xF00D),
            "DRAIN-CIRC V4 [a]: tail-jumped element"
        );
    }
    assert_eq!(
        ev,
        vec![
            DrainEvent::ElemTailJump {
                site: ST_2D60_E9,
                element: 0xF00D,
                arg2: 0x55
            },
            DrainEvent::BitGate15 {
                site: ST_GATE_TO_15,
                worker: 0xF00D
            },
        ],
        "DRAIN-CIRC V4 [a i10-i12]: arg rewrite + E9 tail-jump continuation"
    );
    assert_eq!(
        b15,
        vec![0xF00D],
        "DRAIN-CIRC V4 [a]: gate helper ran on element"
    );
    // 读序：count→base→元素→（尾跳续走助体）工作体门域
    assert_eq!(
        mem.borrow().reads,
        vec![
            (this, DOM_COUNT),
            (this, DOM_ARR_BASE),
            (0x70_0000 + 4, 0),
            (0xF00D, GATE_PAIR_A.0),
            (0xF00D, GATE_PAIR_B.0),
            (0xF00D, GATE_PAIR_B.1),
        ],
        "DRAIN-CIRC V4 [a i3-i9]: read order count→base→elem→gate pairs"
    );
    // b. 越界退路（jae→ret 8）：仅 count 一读·零事件
    let mem = Mem::cell(&[(this, DOM_COUNT, 3)]);
    let mut ev: Vec<DrainEvent> = Vec::new();
    let (mut b15, mut b14, mut vt) = (Vec::new(), Vec::new(), Vec::new());
    {
        make_hooks!(mem, ev, b15, b14, vt, h);
        let out = elem_load(this, 3, 0x55, &mut h);
        assert_eq!(
            out,
            ElemLoadOutcome::Rejected("bounds"),
            "DRAIN-CIRC V4 [b i5 jae]: bounds reject"
        );
        assert!(ev.is_empty(), "DRAIN-CIRC V4 [b]: zero events");
    }
    assert_eq!(
        mem.borrow().reads,
        vec![(this, DOM_COUNT)],
        "DRAIN-CIRC V4 [b]: count read only"
    );
    // c. null 元退路（je→ret 8）：count→base→元素三读·零事件
    let mem = Mem::cell(&[
        (this, DOM_COUNT, 3),
        (this, DOM_ARR_BASE, 0x70_0000),
        (0x70_0000 + 0, 0, 0),
    ]);
    let mut ev: Vec<DrainEvent> = Vec::new();
    let (mut b15, mut b14, mut vt) = (Vec::new(), Vec::new(), Vec::new());
    {
        make_hooks!(mem, ev, b15, b14, vt, h);
        let out = elem_load(this, 0, 0x55, &mut h);
        assert_eq!(
            out,
            ElemLoadOutcome::Rejected("null"),
            "DRAIN-CIRC V4 [c i9 je]: null element reject"
        );
        assert!(ev.is_empty(), "DRAIN-CIRC V4 [c]: zero events");
    }
    println!("DRAIN-CIRC V4 ok: bounds/null rejects + tail-jump continuation");
}

/// V5 vt[0] 释放清域：非零门→vt 基读→push 1 间接虚调→清域写站事件；空槽门直出。
#[test]
fn v5_free_slot() {
    let slot = 0x9000;
    // a. 非零：VtSlot0Release(arg=1)→SlotClear 事件序＋vt 替身 (obj,1)
    let mem = Mem::cell(&[(slot, 0, 0xDEAD), (0xDEAD, 0, 0x6f95_0000)]);
    let mut ev: Vec<DrainEvent> = Vec::new();
    let (mut b15, mut b14, mut vt) = (Vec::new(), Vec::new(), Vec::new());
    {
        make_hooks!(mem, ev, b15, b14, vt, h);
        free_slot(slot, &mut h);
    }
    assert_eq!(
        ev,
        vec![
            DrainEvent::VtSlot0Release {
                site: ST_FREE_VT0,
                obj: 0xDEAD,
                arg: 1
            },
            DrainEvent::SlotClear {
                site: ST_FREE_CLEAR,
                slot
            },
        ],
        "DRAIN-CIRC V5 [a i9-i11]: slot0 virtual (arg=1) + clear write station"
    );
    assert_eq!(
        vt,
        vec![(0xDEAD, 1)],
        "DRAIN-CIRC V5 [a]: vt[0] stub (obj,1)"
    );
    assert_eq!(
        mem.borrow().reads,
        vec![(slot, 0), (0xDEAD, 0)],
        "DRAIN-CIRC V5 [a i5/i8]: slot object + vt base reads"
    );
    // b. 空槽门（je 出口）：零事件·单读
    let mem = Mem::cell(&[(slot, 0, 0)]);
    let mut ev: Vec<DrainEvent> = Vec::new();
    let (mut b15, mut b14, mut vt) = (Vec::new(), Vec::new(), Vec::new());
    {
        make_hooks!(mem, ev, b15, b14, vt, h);
        free_slot(slot, &mut h);
    }
    assert!(
        ev.is_empty() && vt.is_empty(),
        "DRAIN-CIRC V5 [b]: empty gate"
    );
    assert_eq!(
        mem.borrow().reads,
        vec![(slot, 0)],
        "DRAIN-CIRC V5 [b i6/i7]: single slot read"
    );
    println!("DRAIN-CIRC V5 ok: vt[0] release + clear + empty gate");
}

/// V6 转录替换载体端到端：站序/事件/替身缝契约恒等＋四站 own-body 逐站执行。
#[test]
fn v6_transcribed_dispatch() {
    let this = 0x1234;
    // 四域各一结点（worker f34=1＝每圈 BitGate15 触发·替身推进域头→单圈终止）
    let mem = Mem::cell(&[
        (this, 0xac, 0xA100),
        (0xA100, 0, 0),
        (0xA100, NODE_WORKER_OFF, 0xB100),
        (0xB100, GATE_PAIR_A.0, 1),
        (this, 0x9c, 0xA200),
        (0xA200, 0, 0),
        (0xA200, NODE_WORKER_OFF, 0xB200),
        (0xB200, GATE_PAIR_A.0, 1),
        (this, 0x8c, 0xA300),
        (0xA300, 0, 0),
        (0xA300, NODE_WORKER_OFF, 0xB300),
        (0xB300, GATE_PAIR_A.0, 1),
        (this, 0x7c, 0xA400),
        (0xA400, 0, 0),
        (0xA400, NODE_WORKER_OFF, 0xB400),
        (0xB400, GATE_PAIR_A.0, 1),
    ]);
    let mut dev: Vec<DrainEvent> = Vec::new();
    let mut fwd_ev: Vec<UpstreamEvent> = Vec::new();
    let mut seam: Vec<(u32, u32, u32)> = Vec::new();
    let (mut b15, mut b14, mut vt) = (Vec::new(), Vec::new(), Vec::new());
    {
        // 推进替身（四域各一结点·每站 bit15 后域清零）
        let this_v = this;
        let mut obj_reader = |o: u32, f: u32| mem.borrow_mut().get(o, f);
        let mut elem_at =
            |b: u32, i: u32| mem.borrow_mut().get(b.wrapping_add(i.wrapping_mul(4)), 0);
        let mut bitgate15 = |w: u32| {
            b15.push(w);
            let mut m = mem.borrow_mut();
            for &d in &[0x7cu32, 0x8c, 0x9c, 0xac] {
                let h = m.peek(this_v, d);
                if h != 0 && m.peek(h, NODE_WORKER_OFF) == w {
                    let next = m.peek(h, 0);
                    m.set(this_v, d, next);
                    break;
                }
            }
        };
        let mut bitgate14 = |w: u32| b14.push(w);
        let mut vt_slot0 = |o: u32, a: u32| vt.push((o, a));
        let mut seam_rec = |c: u32, t: u32, a: u32| seam.push((c, t, a));
        let mut h = DrainHooks {
            obj_reader: &mut obj_reader,
            elem_at: &mut elem_at,
            bitgate15: &mut bitgate15,
            bitgate14: &mut bitgate14,
            vt_slot0: &mut vt_slot0,
            events: &mut dev,
        };
        fwd_dispatch_transcribed(this, 0x99, &mut seam_rec, &mut fwd_ev, &mut h);
    }
    // 站序契约：FwdCall 事件序＝替身缝调用序＝FWD_CALLEES（恒等三联）
    let ev_seq: Vec<u32> = fwd_ev
        .iter()
        .filter_map(|e| match e {
            UpstreamEvent::FwdCall(c) => Some(*c),
            _ => None,
        })
        .collect();
    let seam_seq: Vec<u32> = seam.iter().map(|&(c, _, _)| c).collect();
    assert_eq!(
        (ev_seq, seam_seq),
        (FWD_CALLEES.to_vec(), FWD_CALLEES.to_vec()),
        "DRAIN-CIRC V6 [0x6f0f2d30]: station order triple identity"
    );
    assert_eq!(
        seam,
        FWD_CALLEES
            .iter()
            .map(|&c| (c, this, 0x99))
            .collect::<Vec<_>>(),
        "DRAIN-CIRC V6 [seam]: (callee,this,arg) contract preserved"
    );
    // own-body 逐站执行：每站 GateCall→BitGate15（站序＝槽站序
    // {2cba→2cea→2d1a→2c87}）
    assert_eq!(
        dev,
        vec![
            DrainEvent::GateCall {
                site: ST_2CA0_TO_GATE,
                worker: 0xB100,
                arg2: 0x99
            },
            DrainEvent::BitGate15 {
                site: ST_GATE_TO_15,
                worker: 0xB100
            },
            DrainEvent::GateCall {
                site: ST_2CD0_TO_GATE,
                worker: 0xB200,
                arg2: 0x99
            },
            DrainEvent::BitGate15 {
                site: ST_GATE_TO_15,
                worker: 0xB200
            },
            DrainEvent::GateCall {
                site: ST_2D00_TO_GATE,
                worker: 0xB300,
                arg2: 0x99
            },
            DrainEvent::BitGate15 {
                site: ST_GATE_TO_15,
                worker: 0xB300
            },
            DrainEvent::GateCall {
                site: ST_2C70_TO_GATE,
                worker: 0xB400,
                arg2: 0x99
            },
            DrainEvent::BitGate15 {
                site: ST_GATE_TO_15,
                worker: 0xB400
            },
        ],
        "DRAIN-CIRC V6 [drain bodies]: per-station own-body transcription"
    );
    assert_eq!(
        b15,
        vec![0xB100, 0xB200, 0xB300, 0xB400],
        "DRAIN-CIRC V6 [bit15]: per-station twin calls"
    );
    assert!(
        b14.is_empty() && vt.is_empty(),
        "DRAIN-CIRC V6 [rest]: untouched"
    );
    println!("DRAIN-CIRC V6 ok: transcribed dispatch end-to-end");
}

/// V7 census/位门孪生/孤儿/jcc-rel 第二通道（主面⑥⑦＋S5 机读）。
#[test]
fn v7_census_and_bitgate() {
    assert_eq!(
        CENSUS.len(),
        EXP_CENSUS.len(),
        "DRAIN-CIRC V7 [census]: row count"
    );
    for (i, (exp, row)) in EXP_CENSUS.iter().zip(CENSUS.iter()).enumerate() {
        let got = (row.body, row.e8_sites, row.e9_sites, row.dw_sites);
        assert_eq!(&got, exp, "DRAIN-CIRC V7 [census#{}]: row", i);
    }
    // 七邻体（＋twin）dw 全零＝非虚方法（census dw 反证）
    for row in CENSUS.iter() {
        assert!(
            row.dw_sites.is_empty(),
            "DRAIN-CIRC V7 [{}]: dw zero (non-virtual)",
            row.name
        );
    }
    // 2d60/2e20 静态孤儿（E8/E9/dw 全零·主面⑥）
    for name in ["elem_load_2d60", "free_2e20"] {
        let p = DRAIN_PINS
            .iter()
            .find(|p| p.name == name)
            .expect("DRAIN-CIRC V7: orphan pin");
        assert!(p.orphan, "DRAIN-CIRC V7 [{}]: orphan flag", name);
    }
    // jcc/rel 第二通道注记（八靶全零负结论）
    assert!(
        JCC_REL_NOTE.contains("jcc/rel 第二通道零"),
        "DRAIN-CIRC V7 [jcc/rel]: second-channel note"
    );
    // 位门孪生对（登记不展开＝extent 级钉·同序言模板 imm32 差）
    assert_eq!(BITGATE_PINS.len(), 2, "DRAIN-CIRC V7 [bitgate]: twin pair");
    assert_eq!(
        BITGATE_PINS[0],
        (
            FN_BITGATE15,
            93,
            30,
            3,
            NODE_BIT15_MASK,
            "568bf1f7464c0080",
            "37ec7b47a45029f2375c8e6ce89485df91c8125751381e9be8b10b52bb0bacaf"
        ),
        "DRAIN-CIRC V7 [0x6f10afe0]: bit15 twin extent (test [esi+0x4c],0x8000)"
    );
    assert_eq!(
        BITGATE_PINS[1],
        (
            FN_BITGATE14,
            93,
            30,
            12,
            NODE_BIT14_MASK,
            "568bf1f7464c0040",
            "0acecc9af5b7ee59c3738eba0780e99a4d0d677590e8312aa412eded9b264a9d"
        ),
        "DRAIN-CIRC V7 [0x6f10af80]: bit14 twin extent (test 0x4000)"
    );
    // 助体 census E9 站 join：e9[0]＝twin 尾跳站·e9[1]＝2d60 尾跳站（机读恒等）
    let gate = CENSUS
        .iter()
        .find(|r| r.body == FN_GATE_2D90)
        .expect("DRAIN-CIRC V7: gate census");
    assert_eq!(
        gate.e9_sites[0], ST_2740_E9,
        "DRAIN-CIRC V7 [2d90 e9[0]]: twin tail-jump station join"
    );
    assert_eq!(
        gate.e9_sites[1], ST_2D60_E9,
        "DRAIN-CIRC V7 [2d90 e9[1]]: elem-load tail-jump station join"
    );
    // 登记不展开面锚（尾臂宿主/双 caller/桩·extent 级常量在位）
    assert_eq!(FN_TAIL_HOST_39440, 0x6f039440, "DRAIN-CIRC V7 [tail host]");
    assert_eq!(TWIN_CALLER_2EA0, 0x6f0f2ea0, "DRAIN-CIRC V7 [twin caller]");
    assert_eq!(FN_STUB_2E40, 0x6f0f2e40, "DRAIN-CIRC V7 [band stub]");
    println!("DRAIN-CIRC V7 ok: census + bitgate twins + orphans + anchors");
}

/// V8 摘要＋探针哈希门（sha256 钉＋TOTAL 行＋内容标记）。
#[test]
fn v8_summary_probe_hash_gate() {
    let cases: [(&str, &str, &str, &str, &str); 2] = [
        (
            "summaries/e0291-neigh7-ev.txt",
            "bedd186ca8584fbc6a3ca2849b53741f9feb629c3d289c1c795e075d09de1c0c",
            "TOTAL 244  PASS 244  FAIL 0",
            "[S2.6f0f2c70] 6f0f2c70 41B/20",
            "",
        ),
        (
            "parsers/probe_audio_neigh7_ev.py",
            "dc06f185e98207963a44f258548180e4fdf424058d64623405122413ed244112",
            "probe_audio_neigh7_ev.py",
            "e0291-neigh7-ev.txt",
            "",
        ),
    ];
    for (rel, want_sha, marker_a, marker_b, _) in cases.iter() {
        let path = repo_root().join("evidence").join(rel);
        let data = std::fs::read(&path)
            .unwrap_or_else(|e| panic!("DRAIN-CIRC V8 [{}]: read {:?}: {}", rel, path, e));
        let got = common::sha256(&data);
        assert_eq!(
            got.iter().map(|b| format!("{:02x}", b)).collect::<String>(),
            *want_sha,
            "DRAIN-CIRC V8 [{}]: sha256 pin",
            rel
        );
        let text = String::from_utf8(data).expect("DRAIN-CIRC V8: utf-8");
        assert!(
            text.contains(marker_a) && text.contains(marker_b),
            "DRAIN-CIRC V8 [{}]: markers {:?} / {:?}",
            rel,
            marker_a,
            marker_b
        );
    }
    println!("DRAIN-CIRC V8 ok: summary + probe hash gates");
}
