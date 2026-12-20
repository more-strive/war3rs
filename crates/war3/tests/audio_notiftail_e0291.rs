//! JASS 通知链收尾族 own-body 转录验收向量（E-0291 取证注记六十三；audio 台账
//! 轮 119·AUDIO-NOTIFTAIL-W 2026-12-20·tr-audio 可写刀⑨消费落码）。
//!
//! 证据契约（在档，零新取证——消费窗零 REA job）：
//! - 权威面＝`docs/evidence/e0291.md` 取证注记六十三（c6e13253b·audio 台账轮
//!   115·AUDIO-NOTIF9-EV）：0x6f0f33c0 41 条／0x6f0f38f0 35 条／0x6f109f60 13 条
//!   ／0x6f0f3180 13 条／0x6f105f10 18 条 own-body 全 SEQ＋census 三通道＋
//!   CPrRelation vt 走链解码＋11 宿主谱＋薄壳 0x6f0f3420 9 条＋IAT memmove/
//!   Storm!#403 两机读＋孪生恒等对拍。
//! - 摘要检查计数：`evidence/summaries/e0291-notif9-ev.txt` 109/109（sha256
//!   `c079ac36e17d0d55f2c25d539eb0127e97f81ec792934a24fa6b92cd9687d49e`）。
//! - 模型来源＝在库探针 PIN 机械引用（`probe_audio_notif9_ev.py` SEQ 表·
//!   --check 109/109 复跑 PASS）：模型逐句转录、钉值机械引用，期望值绝不取
//!   自本实现输出（测试内期望表逐条自注记/摘要原文转抄）。
//! - 轮 113 收尾族四替身承载替换落点＝T10（remove_segdel 编排 call_38f0/
//!   seg_delete 两替身位真体直连）；轮 113 模型替身面零触碰（同域回归
//!   audio_notifup_e0291 守恒）。
//! - UNPROVEN＝[arg+0x24] 节流载体域语义／[0x6fbb81d4] 全域读值语义（注册域
//!   窗沿留）／体 D 元素类运行期归属（他机承原样）／{0x6f1a76f0/0x6f1205ce/
//!   0x6f1a72f0/0x6f0f3160/0x6f0f2b80} own-body 逐句（域窗沿留不自取·extent/
//!   机读锚承载引用级）——全部事件/替身承载不解释。
//!
//! 验收向量：T0 体锚钉表（五体＋薄壳＋callee 登记）；T1 体 C 段删除原语；
//! T2 薄壳清空包装；T3 体 D 广播遍历（重读形循环＋节流门）；T4 体 E 会话重置；
//! T5 体 F 双链头插；T6 体 G 元素删除；T7 vt 槽表＋宿主谱＋census；T8 孪生/垫/
//! 宿主/callee 钉；T9 摘要哈希门；T10 真体组装（收尾族替身承载替换落点）。
//! `--nocapture` 输出 `NOTIF-TAIL` 行。

use std::path::Path;

mod common;

use war3::audio::notif_fwdpad::IAT_MEMMOVE;
use war3::audio::notif_upstream::{
    broadcast_walk, clear_all_shim, dyn_table_delete, list_head_insert, seg_delete_range,
    session_reset, HeadCell, HostMirror, ListNode, ResetMirror, SegContainer, TailEvent, TailHooks,
    CALLEE_REG_PINS, CEN_C_SITES, CEN_D_SITES, CEN_E_SITES, CEN_F_SITES, DTOR_BASE_VT, DTOR_D2_VT,
    DW_SLOT_E, DW_SLOT_G, FN_CAL_05CE, FN_CAL_6FD0, FN_CAL_72F0, FN_CAL_76F0, FN_CLEAR_ALL_SHIM,
    FN_DYN_TABLE_DELETE, FN_INSERT_HOST_2B80, FN_INSERT_PAD_31A0, FN_PAD_TARGET_3160,
    FN_TWIN_105F40, GLOBAL_READ_SLOT, HOSTS_E11, IAT_STORM_403, INSERT_HOST_2B80_PIN,
    INSERT_PAD_31A0_PIN, SEG_DEL_IAT_MEMMOVE, SHIM_PIN, STR_DELETE, TAIL_PINS, TWIN_105F40_PIN,
    TWIN_PAIR_TYPES, VT_CPRRELATION,
};

/// 仓库根（读摘要钉值用）。
fn repo_root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// 收尾族替身记录面（T1–T6 共用装配）。
struct TailRig {
    memmoves: Vec<(u32, u32, u32)>,
    chain_reads: Vec<u32>,
    head_table: u32,
    throttle_reads: Vec<u32>,
    throttle_val: u32,
    node_vt_reads: Vec<u32>,
    slot4_calls: Vec<(u32, u32)>,
    slot4_count: u32,
    throttle_calls: Vec<u32>,
    global_reads: Vec<u32>,
    global_val: u32,
    calls_76f0: Vec<(u32, u32)>,
    dtor_stubs: Vec<u32>,
    delete_calls: Vec<(u32, u32, i32, u32)>,
    events: Vec<TailEvent>,
    /// 链头重读摘除旗（T3 场景：slot4 第 41 次后置位＝虚调摘除模拟）。
    cut_after: Option<u32>,
}

impl TailRig {
    fn new(head_table: u32) -> Self {
        Self {
            memmoves: Vec::new(),
            chain_reads: Vec::new(),
            head_table,
            throttle_reads: Vec::new(),
            throttle_val: 0,
            node_vt_reads: Vec::new(),
            slot4_calls: Vec::new(),
            slot4_count: 0,
            throttle_calls: Vec::new(),
            global_reads: Vec::new(),
            global_val: 0,
            calls_76f0: Vec::new(),
            dtor_stubs: Vec::new(),
            delete_calls: Vec::new(),
            events: Vec::new(),
            cut_after: None,
        }
    }
}

/// 在调用方作用域展开 TailHooks（edition 2021 逐字段精确捕获 disjoint 面·
/// 同 audio_notifup_e0291 make_up! 形；slot4 计数走 [`std::cell::Cell`]＝
/// chain_head 读／node_slot4 写共享可变）。
macro_rules! make_tail {
    ($rig:expr, $name:ident) => {
        let slot4_seen_cell = std::cell::Cell::new(0u32);
        let mut memmove = |src: u32, dst: u32, size: u32| {
            $rig.memmoves.push((src, dst, size));
        };
        let mut chain_head = |t: u32| {
            $rig.chain_reads.push(t);
            if let Some(cut) = $rig.cut_after {
                if slot4_seen_cell.get() >= cut {
                    0 // 虚调摘除模拟（重读形循环终止）
                } else {
                    $rig.head_table
                }
            } else {
                $rig.head_table
            }
        };
        let mut throttle_reader = |a: u32| {
            $rig.throttle_reads.push(a);
            $rig.throttle_val
        };
        let mut node_vt = |n: u32| {
            $rig.node_vt_reads.push(n);
            0x6f95_27c8
        };
        let mut node_slot4 = |n: u32, a: u32| {
            $rig.slot4_calls.push((n, a));
            slot4_seen_cell.set(slot4_seen_cell.get() + 1);
        };
        let mut throttle_call = |target: u32| {
            $rig.throttle_calls.push(target);
        };
        let mut global_read = |slot: u32| {
            $rig.global_reads.push(slot);
            $rig.global_val
        };
        let mut call_76f0 = |t: u32, a: u32| {
            $rig.calls_76f0.push((t, a));
        };
        let mut dtor_stub = |t: u32| {
            $rig.dtor_stubs.push(t);
        };
        let mut delete_call = |t: u32, name: u32, a3: i32, a4: u32| {
            $rig.delete_calls.push((t, name, a3, a4));
        };
        let mut $name = TailHooks {
            memmove: &mut memmove,
            chain_head: &mut chain_head,
            throttle_reader: &mut throttle_reader,
            node_vt: &mut node_vt,
            node_slot4: &mut node_slot4,
            throttle_call: &mut throttle_call,
            global_read: &mut global_read,
            call_76f0: &mut call_76f0,
            dtor_stub: &mut dtor_stub,
            delete_call: &mut delete_call,
            events: &mut $rig.events,
        };
    };
}

/// T0 期望表（注记六十三 S1/S4/S6/S9/S11 原文转抄：name/start/iend/size/count/
/// kind/pre_cc/sha/masked）。
const EXP_TAIL_PINS: [(&str, u32, u32, u32, u32, &str, u32, &str, &str); 5] = [
    (
        "seg_delete_range",
        0x6f0f33c0,
        0x6f0f341c,
        92,
        41,
        "ret_cc4",
        7,
        "0b71b0e70497be49705ed4e33b98efc6ae3a45cc22ca634e33b5fea65dabd196",
        "fc9801ac1b67a9ba1b249c0b12f367d70105a03cbdf63f5d7766bca931f427c3",
    ),
    (
        "broadcast_walk",
        0x6f0f38f0,
        0x6f0f3935,
        69,
        35,
        "ret_cc11",
        15,
        "1b409cf9f090977a5fda985760ff98c3d6b3babd0972379b07454bef784b2417",
        "1b409cf9f090977a5fda985760ff98c3d6b3babd0972379b07454bef784b2417",
    ),
    (
        "session_reset",
        0x6f109f60,
        0x6f109f89,
        41,
        13,
        "ret_cc7",
        6,
        "360d064f47ffd7e95980e0bf993b29012f8ebb52b6c99de425fc953bae0ee8b0",
        "8ced1eef002b8abd88e1ef9a8007e44d2823527a3b979330e21c510b6585f407",
    ),
    (
        "list_head_insert",
        0x6f0f3180,
        0x6f0f31a0,
        32,
        13,
        "ret_seamless_prologue",
        0,
        "d823eb8890a76309f574941f8feb8181b0762fe75c87191d10eab272cf259dc1",
        "d823eb8890a76309f574941f8feb8181b0762fe75c87191d10eab272cf259dc1",
    ),
    (
        "dyn_table_delete",
        0x6f105f10,
        0x6f105f3b,
        43,
        18,
        "ret_cc5",
        15,
        "9693bf1d9506932ed57f6899fb45f7d5023b94ba7d6e3ed88ade7f0941abcf04",
        "e03dd4e7469d70b439c4313991c66137b94364b33040c9c5812684d90e37f100",
    ),
];

/// T0 五体＋薄壳＋地址锚逐字段。
#[test]
fn t0_body_pins_and_anchors() {
    assert_eq!(
        TAIL_PINS.len(),
        EXP_TAIL_PINS.len(),
        "NOTIF-TAIL T0 [pins]: row count"
    );
    for (exp, pin) in EXP_TAIL_PINS.iter().zip(TAIL_PINS.iter()) {
        let got = (
            pin.name, pin.start, pin.iend, pin.size, pin.count, pin.kind, pin.pre_cc, pin.sha256,
            pin.masked,
        );
        assert_eq!(&got, exp, "NOTIF-TAIL T0 [{}]: pin row", exp.0);
    }
    // 薄壳（注记六十三 主面② HOST_C2 机读：22B/9 ret_cc10·无 pre_cc 字段）
    assert_eq!(
        (
            SHIM_PIN.start,
            SHIM_PIN.iend,
            SHIM_PIN.size,
            SHIM_PIN.count,
            SHIM_PIN.kind
        ),
        (0x6f0f3420, 0x6f0f3436, 22, 9, "ret_cc10"),
        "NOTIF-TAIL T0 [shim]: HOST_C2 extent"
    );
    assert_eq!(
        SHIM_PIN.sha256, "9bc82938307b4bc4e44797bdec11c7be59647d9ad28bdaf94aa1f4d0efd5b477",
        "NOTIF-TAIL T0 [shim]: sha256"
    );
    // 地址锚族（机读）
    assert_eq!(FN_DYN_TABLE_DELETE, 0x6f105f10, "NOTIF-TAIL T0 [G]: anchor");
    assert_eq!(
        FN_CLEAR_ALL_SHIM, 0x6f0f3420,
        "NOTIF-TAIL T0 [shim]: anchor"
    );
    assert_eq!(FN_TWIN_105F40, 0x6f105f40, "NOTIF-TAIL T0 [twin]: anchor");
    assert_eq!(
        FN_INSERT_PAD_31A0, 0x6f0f31a0,
        "NOTIF-TAIL T0 [pad]: anchor"
    );
    assert_eq!(
        FN_PAD_TARGET_3160, 0x6f0f3160,
        "NOTIF-TAIL T0 [pad target]: anchor"
    );
    assert_eq!(
        FN_INSERT_HOST_2B80, 0x6f0f2b80,
        "NOTIF-TAIL T0 [F host]: anchor"
    );
    assert_eq!(FN_CAL_76F0, 0x6f1a76f0, "NOTIF-TAIL T0 [E callee]: anchor");
    assert_eq!(FN_CAL_6FD0, 0x6f1a6fd0, "NOTIF-TAIL T0 [G stub]: anchor");
    assert_eq!(
        FN_CAL_72F0, 0x6f1a72f0,
        "NOTIF-TAIL T0 [stub callee]: anchor"
    );
    assert_eq!(FN_CAL_05CE, 0x6f1205ce, "NOTIF-TAIL T0 [G delete]: anchor");
    assert_eq!(
        IAT_STORM_403, 0x6f94e5c8,
        "NOTIF-TAIL T0 [Storm!#403]: walk chain slot"
    );
    assert_eq!(STR_DELETE, 0x6f950b70, "NOTIF-TAIL T0 ['delete']: cstr");
    assert_eq!(
        GLOBAL_READ_SLOT, 0x6fbb81d4,
        "NOTIF-TAIL T0 [E]: global read slot"
    );
    assert_eq!(
        DTOR_D2_VT, 0x6f964df8,
        "NOTIF-TAIL T0 [stub]: D2 vt overwrite"
    );
    assert_eq!(
        DTOR_BASE_VT, 0x6f952158,
        "NOTIF-TAIL T0 [stub]: base vt overwrite"
    );
    // 承⑥单源：体 C memmove 槽＝轮 106 体 B 同槽（IAT_MEMMOVE 0x6f94e46c）
    assert_eq!(
        SEG_DEL_IAT_MEMMOVE, IAT_MEMMOVE,
        "NOTIF-TAIL T0 [join]: IAT single source"
    );
    assert_eq!(
        SEG_DEL_IAT_MEMMOVE, 0x6f94e46c,
        "NOTIF-TAIL T0 [i32]: memmove slot"
    );
    // 与轮 113 五体同址单源（TAIL_PINS start 恒等轮 113 callee 锚）
    assert_eq!(
        TAIL_PINS[0].start,
        war3::audio::notif_upstream::FN_TAIL_BATCH,
        "NOTIF-TAIL T0 [C]: round-113 FN_TAIL_BATCH same address"
    );
    assert_eq!(
        TAIL_PINS[1].start,
        war3::audio::notif_upstream::FN_CALL_38F0,
        "NOTIF-TAIL T0 [D]: round-113 FN_CALL_38F0 same address"
    );
    assert_eq!(
        TAIL_PINS[2].start,
        war3::audio::notif_upstream::FN_CALL_109F60,
        "NOTIF-TAIL T0 [E]: round-113 FN_CALL_109F60 same address"
    );
    assert_eq!(
        TAIL_PINS[3].start,
        war3::audio::notif_upstream::FN_REGISTER_3180,
        "NOTIF-TAIL T0 [F]: round-113 FN_REGISTER_3180 same address"
    );
    println!("NOTIF-TAIL T0 ok: 5 tail pins + shim + anchors + IAT join");
}

/// T1 体 C [`seg_delete_range`]：早退返 0／清空形零搬移／clamp 形／搬移＋扣减
/// 返 1（镜像状态＋[`TailEvent::MemMove`] 站序·注记六十三 主面①机械解）。
#[test]
fn t1_seg_delete_range_forms() {
    // 形①：start≥容量 jb 早退臂（返 0·零事件·容量不变）
    let mut cont = SegContainer {
        base_0c: 0x1000,
        cap_1c: 16,
    };
    let mut rig = TailRig::new(0);
    make_tail!(rig, tail);
    assert_eq!(
        seg_delete_range(&mut cont, 16, 4, &mut tail),
        0,
        "NOTIF-TAIL T1 [i7/i8]: start>=cap early return 0"
    );
    assert!(rig.events.is_empty(), "NOTIF-TAIL T1 [early]: zero events");
    assert_eq!(cont.cap_1c, 16, "NOTIF-TAIL T1 [early]: cap unchanged");
    // 形②：(0, cap) 清空形＝轮 111 体 B 出口 join——尾部剩余 0 跳过搬移·扣减返 1
    let mut cont2 = SegContainer {
        base_0c: 0x1000,
        cap_1c: 16,
    };
    let mut rig2 = TailRig::new(0);
    make_tail!(rig2, tail);
    assert_eq!(
        seg_delete_range(&mut cont2, 0, 16, &mut tail),
        1,
        "NOTIF-TAIL T1 [i35]: clear form returns 1"
    );
    assert!(
        rig2.memmoves.is_empty(),
        "NOTIF-TAIL T1 [i23 je]: tail=0 skips memmove"
    );
    assert_eq!(cont2.cap_1c, 0, "NOTIF-TAIL T1 [i34]: cap decremented to 0");
    // 形③：count 越界 clamp（start=2·count=100·cap=16→clamped=14·尾部 0）
    let mut cont3 = SegContainer {
        base_0c: 0x1000,
        cap_1c: 16,
    };
    let mut rig3 = TailRig::new(0);
    make_tail!(rig3, tail);
    assert_eq!(
        seg_delete_range(&mut cont3, 2, 100, &mut tail),
        1,
        "NOTIF-TAIL T1 [i19/i20]: clamped form returns 1"
    );
    assert!(
        rig3.memmoves.is_empty(),
        "NOTIF-TAIL T1 [clamp]: tail=0 skips memmove"
    );
    assert_eq!(cont3.cap_1c, 2, "NOTIF-TAIL T1 [i34]: cap -= clamped(14)");
    // 形④：尾部搬移（start=2·count=4·cap=16→clamped=4·尾部 10·memmove 事件）
    let mut cont4 = SegContainer {
        base_0c: 0x1000,
        cap_1c: 16,
    };
    let mut rig4 = TailRig::new(0);
    make_tail!(rig4, tail);
    assert_eq!(
        seg_delete_range(&mut cont4, 2, 4, &mut tail),
        1,
        "NOTIF-TAIL T1 [shift]: shift form returns 1"
    );
    // i25/i26 size=尾部×4＝40；i27-i29 dst=base+(start+clamped)*4；i30/i31 src=base+start*4
    assert_eq!(
        rig4.memmoves,
        vec![(0x1000 + 2 * 4, 0x1000 + 6 * 4, 10 * 4)],
        "NOTIF-TAIL T1 [i32]: memmove(src=base+8, dst=base+24, size=40) cdecl"
    );
    assert_eq!(
        rig4.events,
        vec![TailEvent::MemMove {
            base: 0x1000,
            src: 0x1000 + 2 * 4,
            dst: 0x1000 + 6 * 4,
            size: 10 * 4,
        }],
        "NOTIF-TAIL T1 [event]: MemMove station"
    );
    assert_eq!(cont4.cap_1c, 12, "NOTIF-TAIL T1 [i34]: cap -= clamped(4)");
    println!("NOTIF-TAIL T1 ok: early return / clear / clamp / shift forms");
}

/// T2 薄壳 [`clear_all_shim`]：零容量返 1 臂／非零臂 (this,0,cap) 真体直连
/// （注记六十三 主面② SEQ 9 条）。
#[test]
fn t2_clear_all_shim() {
    // 零臂：cap=0→test/jne 不跳→mov eax,1/ret＝返 1 零事件
    let mut cont0 = SegContainer {
        base_0c: 0x1000,
        cap_1c: 0,
    };
    let mut rig0 = TailRig::new(0);
    make_tail!(rig0, tail);
    assert_eq!(
        clear_all_shim(0x2000, &mut cont0, &mut tail),
        1,
        "NOTIF-TAIL T2 [i3/i4]: zero cap returns 1"
    );
    assert!(rig0.events.is_empty(), "NOTIF-TAIL T2 [zero arm]: no call");
    // 非零臂：push cap/push 0/call 0x6f0f33c0＝(this,0,cap) 全段清空（真体直连）
    let mut cont = SegContainer {
        base_0c: 0x1000,
        cap_1c: 16,
    };
    let mut rig = TailRig::new(0);
    make_tail!(rig, tail);
    assert_eq!(
        clear_all_shim(0x2000, &mut cont, &mut tail),
        1,
        "NOTIF-TAIL T2 [i8]: non-zero arm returns callee eax"
    );
    assert_eq!(
        rig.events,
        vec![TailEvent::SegDeleteCall {
            container: 0x2000,
            start: 0,
            count: 16,
        }],
        "NOTIF-TAIL T2 [i5-i7]: (this,0,cap) station"
    );
    assert_eq!(
        cont.cap_1c, 0,
        "NOTIF-TAIL T2 [i34]: callee decremented cap"
    );
    assert!(
        rig.memmoves.is_empty(),
        "NOTIF-TAIL T2 [tail=0]: no memmove"
    );
    println!("NOTIF-TAIL T2 ok: shim zero arm + real-body direct call");
}

/// T3 体 D [`broadcast_walk`]：arg 零门／链头空门／重读形循环（虚调摘除终止）
/// ／节流门第 0x41 次触发（注记六十三 主面③机械解）。
#[test]
fn t3_broadcast_walk_forms() {
    // 形①：arg=0 门（i9/i10 je 0x6f0f3906＝零载体读；遍历仍走链头——链头空门
    // 承载＝零虚调）
    let mut rig0 = TailRig::new(0);
    rig0.throttle_val = 0x777;
    make_tail!(rig0, tail);
    broadcast_walk(0x6000, 0, &mut tail);
    assert!(
        rig0.throttle_reads.is_empty(),
        "NOTIF-TAIL T3 [i9/i10]: arg=0 gate skips throttle read"
    );
    assert!(
        rig0.slot4_calls.is_empty(),
        "NOTIF-TAIL T3 [arg=0]: zero walk"
    );
    // 形②：链头空门（i15/i16 je 出口＝零虚调）
    let mut rig1 = TailRig::new(0);
    rig1.throttle_val = 0x777;
    make_tail!(rig1, tail);
    broadcast_walk(0x6000, 0x42, &mut tail);
    assert_eq!(
        rig1.throttle_reads,
        vec![0x42],
        "NOTIF-TAIL T3 [i11]: edi=[arg+0x24] read once"
    );
    assert!(
        rig1.slot4_calls.is_empty(),
        "NOTIF-TAIL T3 [i15/i16]: empty head exits"
    );
    assert!(
        rig1.throttle_calls.is_empty(),
        "NOTIF-TAIL T3 [empty]: no throttle"
    );
    // 形③：重读形循环（虚调摘除模拟：slot4 第 1 次后链头重读＝0）
    let mut rig2 = TailRig::new(0x5000);
    rig2.throttle_val = 0;
    rig2.cut_after = Some(1);
    make_tail!(rig2, tail);
    broadcast_walk(0x6000, 0x42, &mut tail);
    assert_eq!(
        rig2.slot4_calls,
        vec![(0x5000, 0x42)],
        "NOTIF-TAIL T3 [i18-i20]: one node slot4 (vt read, arg re-push)"
    );
    assert_eq!(
        rig2.chain_reads,
        vec![0x6000, 0x6000],
        "NOTIF-TAIL T3 [i14/i28]: head read + re-read (reread-form loop)"
    );
    assert!(
        rig2.throttle_calls.is_empty(),
        "NOTIF-TAIL T3 [throttle=0]: edi zero gate skips call"
    );
    // 形④：节流门（第 0x41〔十六进制〕次触发＝cmp esi,0x40 jbe 越过·call edi
    // 后 esi 清零）
    let mut rig3 = TailRig::new(0x5000);
    rig3.throttle_val = 0x777;
    rig3.cut_after = Some(0x41); // slot4 第 0x41 次后摘除＝循环终止
    make_tail!(rig3, tail);
    broadcast_walk(0x6000, 0x42, &mut tail);
    assert_eq!(
        rig3.slot4_calls.len(),
        0x41,
        "NOTIF-TAIL T3 [i23 inc]: 0x41 slot4 calls"
    );
    assert_eq!(
        rig3.throttle_calls,
        vec![0x777],
        "NOTIF-TAIL T3 [i26]: throttle fires once at 0x41st"
    );
    assert_eq!(
        rig3.node_vt_reads,
        vec![0x5000; 0x41],
        "NOTIF-TAIL T3 [i18]: node vt read per loop"
    );
    println!("NOTIF-TAIL T3 ok: arg gate / empty gate / reread loop / throttle");
}

/// T4 体 E [`session_reset`]：76F0 前置＋全域读＋三域重置（注记六十三 主面④
/// 机械解·全域读值语义 UNPROVEN＝事件/替身承载）。
#[test]
fn t4_session_reset() {
    let mut rm = ResetMirror {
        d44: 0x11,
        d48: 0x22,
        flags_4c: 0x33,
    };
    let mut rig = TailRig::new(0);
    rig.global_val = 0xABCD;
    make_tail!(rig, tail);
    session_reset(0x8000, 0x33, &mut rm, &mut tail);
    assert_eq!(
        rig.calls_76f0,
        vec![(0x8000, 0x33)],
        "NOTIF-TAIL T4 [i4/i5]: call 0x6f1a76f0(this,arg) ecx direct form"
    );
    assert_eq!(
        rig.global_reads,
        vec![GLOBAL_READ_SLOT],
        "NOTIF-TAIL T4 [i6]: mov eax,[0x6fbb81d4]"
    );
    assert_eq!(
        (rm.d44, rm.d48, rm.flags_4c),
        (0xABCD, 0xffff_ffff, 0),
        "NOTIF-TAIL T4 [i7-i9]: three-domain reset [+0x44,+0x48,+0x4c]"
    );
    assert_eq!(
        rig.events,
        vec![TailEvent::Call76F0 {
            this: 0x8000,
            arg: 0x33,
        }],
        "NOTIF-TAIL T4 [event]: Call76F0 station"
    );
    println!("NOTIF-TAIL T4 ok: 76f0 prelude + global read + three-domain reset");
}

/// T5 体 F [`list_head_insert`]：四站头插·空旧首门／非零门两支（注记六十三
/// 主面⑥机械解·旧首写站＝邻对象事件承载）。
#[test]
fn t5_list_head_insert() {
    // 形①：空旧首（i6-i8 je→跳过旧首写站·链头.next=node）
    let mut head0 = HeadCell { next_08: 0 };
    let mut node0 = ListNode::default();
    let mut rig0 = TailRig::new(0);
    make_tail!(rig0, tail);
    list_head_insert(0x6fbc620c, 0x9000, &mut head0, &mut node0, &mut tail);
    assert_eq!(
        (node0.prev_04, node0.next_08),
        (0x6fbc620c, 0),
        "NOTIF-TAIL T5 [i3/i5]: node.prev=&head, node.next=old(0)"
    );
    assert_eq!(head0.next_08, 0x9000, "NOTIF-TAIL T5 [i10]: head.next=node");
    assert!(
        rig0.events.is_empty(),
        "NOTIF-TAIL T5 [i6-i8]: empty old skips neighbor write"
    );
    // 形②：非零旧首（i9 旧首.prev 写站＝LinkRewrite 事件承载）
    let mut head = HeadCell { next_08: 0xB000 };
    let mut node = ListNode::default();
    let mut rig = TailRig::new(0);
    make_tail!(rig, tail);
    list_head_insert(0x6fbc620c, 0x9000, &mut head, &mut node, &mut tail);
    assert_eq!(
        node.next_08, 0xB000,
        "NOTIF-TAIL T5 [i5]: node.next=old first"
    );
    assert_eq!(
        rig.events,
        vec![TailEvent::LinkRewrite {
            obj: 0xB000,
            off: 4,
            val: 0x9000,
        }],
        "NOTIF-TAIL T5 [i9]: old.prev=node neighbor write station"
    );
    assert_eq!(head.next_08, 0x9000, "NOTIF-TAIL T5 [i10]: head.next=node");
    println!("NOTIF-TAIL T5 ok: four-station head insert, two old-first arms");
}

/// T6 体 G [`dyn_table_delete`]：flags bit0 门／this 门／四参删除（注记六十三
/// 主面⑦机械解·析构链桩/删除原语＝替身承载 own-body 沿留）。
#[test]
fn t6_dyn_table_delete() {
    // 形①：flags bit0=0（i5/i6 je→跳过删除·返 this）
    let mut rig0 = TailRig::new(0);
    make_tail!(rig0, tail);
    assert_eq!(
        dyn_table_delete(0x4000, 0, &mut tail),
        0x4000,
        "NOTIF-TAIL T6 [i5/i6]: flags bit0=0 returns this"
    );
    assert_eq!(
        rig0.dtor_stubs,
        vec![0x4000],
        "NOTIF-TAIL T6 [i4]: dtor stub unconditional"
    );
    assert!(
        rig0.delete_calls.is_empty(),
        "NOTIF-TAIL T6 [gate]: flags gate skips delete"
    );
    // 形②：flags bit0=1 且 this=0（i7/i8 je→跳过删除）
    let mut rig1 = TailRig::new(0);
    make_tail!(rig1, tail);
    assert_eq!(
        dyn_table_delete(0, 1, &mut tail),
        0,
        "NOTIF-TAIL T6 [i7/i8]: this=0 returns 0"
    );
    assert!(
        rig1.delete_calls.is_empty(),
        "NOTIF-TAIL T6 [gate]: this gate skips"
    );
    // 形③：flags bit0=1 且 this≠0（i9-i13 四参删除·返 this）
    let mut rig = TailRig::new(0);
    make_tail!(rig, tail);
    assert_eq!(
        dyn_table_delete(0x4000, 3, &mut tail),
        0x4000,
        "NOTIF-TAIL T6 [i14]: mov eax,esi returns this"
    );
    assert_eq!(
        rig.delete_calls,
        vec![(0x4000, STR_DELETE, -1, 0)],
        "NOTIF-TAIL T6 [i9-i13]: delete(this, 'delete', -1, 0) Storm!#403 walk"
    );
    assert_eq!(
        rig.events,
        vec![
            TailEvent::DtorStub { this: 0x4000 },
            TailEvent::DeleteCall {
                this: 0x4000,
                name: STR_DELETE,
                arg3: -1,
                arg4: 0,
            },
        ],
        "NOTIF-TAIL T6 [SEQ]: stub→gate→delete station order"
    );
    println!("NOTIF-TAIL T6 ok: flags gate + this gate + four-arg delete");
}

/// T7 vt 槽表＋11 宿主谱＋census 站谱（注记六十三 主面②③⑤⑥⑦机读）。
#[test]
fn t7_vt_hosts_census() {
    // CPrRelation@NIpse vt（探针 VT_PIN slots 0..9 机读十槽＋base/COL/TD）
    let (base, col, td, slots) = VT_CPRRELATION;
    assert_eq!(
        (base, col, td),
        (0x6f9527c8, 0x6fa6c42c, 0x6fb7ad88),
        "NOTIF-TAIL T7 [vt]: base/COL/TD walk decode"
    );
    let exp_slots: [u32; 10] = [
        0x6f03a930, 0x6f03a510, 0x6f03a060, 0x6f109f60, 0x6f109f90, 0x6f03a750, 0x6f03a830,
        0x6f03a970, 0x6f03a450, 0x6f10a610,
    ];
    assert_eq!(
        slots, exp_slots,
        "NOTIF-TAIL T7 [vt slots 0..9]: machine read"
    );
    assert_eq!(
        slots[3], 0x6f109f60,
        "NOTIF-TAIL T7 [slot3]: body E (vt walk)"
    );
    assert_eq!(
        slots[4], 0x6f109f90,
        "NOTIF-TAIL T7 [slot4]: round-117 domain window"
    );
    // census dw 槽（体 E 0x6f9527d4＝vt+0xc slot3 挂载·体 G 0x6f960f54 交错对）
    assert_eq!(
        DW_SLOT_E,
        base + 0xc,
        "NOTIF-TAIL T7 [dw E]: slot3 mount slot"
    );
    assert_eq!(
        DW_SLOT_G, 0x6f960f54,
        "NOTIF-TAIL T7 [dw G]: twin-pair element"
    );
    assert_eq!(
        TWIN_PAIR_TYPES,
        (0x6fa7229c, 0x6fb7f378),
        "NOTIF-TAIL T7 [twin pair]: COL/TD CDynTable<CSiRequest>"
    );
    // 11 宿主谱（extent 全钉·head8 全 558bec 帧序族形）
    assert_eq!(HOSTS_E11.len(), 11, "NOTIF-TAIL T7 [hosts]: row count");
    for (i, h) in HOSTS_E11.iter().enumerate() {
        assert!(
            h.head8.starts_with("558bec"),
            "NOTIF-TAIL T7 [host#{}]: frame prologue family",
            i
        );
    }
    assert_eq!(
        (HOSTS_E11[0].start, HOSTS_E11[0].size, HOSTS_E11[0].count),
        (0x6f0f2350, 43, 17),
        "NOTIF-TAIL T7 [host#0]: slot3 body (round-110 pinned)"
    );
    assert_eq!(
        (HOSTS_E11[1].start, HOSTS_E11[1].size, HOSTS_E11[1].count),
        (0x6f0f2380, 37, 13),
        "NOTIF-TAIL T7 [host#1]: round-111 body E host"
    );
    assert_eq!(
        (HOSTS_E11[10].start, HOSTS_E11[10].size, HOSTS_E11[10].count),
        (0x6f11dcb0, 26, 10),
        "NOTIF-TAIL T7 [host#10]: 0x6f11d segment host"
    );
    // 体 E census E8 站谱与宿主谱同宿主逐行 join（站∈宿主界内）
    for (i, (&site, host)) in CEN_E_SITES.iter().zip(HOSTS_E11.iter()).enumerate() {
        assert!(
            site >= host.start && site < host.iend,
            "NOTIF-TAIL T7 [cen#{}]: site in host extent",
            i
        );
    }
    // census 站谱（体 C 恰 2／体 D 恰 1／体 F 恰 2）
    assert_eq!(
        CEN_C_SITES,
        [0x6f0f2e0c, 0x6f0f3430],
        "NOTIF-TAIL T7 [cen C]: two stations (body-B tail + shim)"
    );
    assert_eq!(
        CEN_D_SITES,
        [0x6f0f2454],
        "NOTIF-TAIL T7 [cen D]: unique static caller"
    );
    assert_eq!(
        CEN_F_SITES,
        [0x6f0f239b, 0x6f0f2ba9],
        "NOTIF-TAIL T7 [cen F]: two stations (body-5 + 0x6f0f2b80)"
    );
    println!("NOTIF-TAIL T7 ok: vt slots + 11 hosts + census station maps");
}

/// T8 孪生/垫/宿主/callee 登记钉（注记六十三 主面⑤⑥⑦沿留锚·引用级承载）。
#[test]
fn t8_twin_pad_callee_pins() {
    // 孪生体（43B/18 ret_cc5·体 G 同形·唯 call 站偏移差 1 字节）
    assert_eq!(
        TWIN_105F40_PIN,
        (0x6f105f40, 0x6f105f6b, 43, 18, "ret_cc5"),
        "NOTIF-TAIL T8 [twin]: twin extent"
    );
    // 体 F 次体 +0x50 转发垫（12B/5 jmp_tail_cc4·轮 112 同族）
    assert_eq!(
        INSERT_PAD_31A0_PIN,
        (0x6f0f31a0, 0x6f0f31ac, 12, 5, "jmp_tail_cc4"),
        "NOTIF-TAIL T8 [pad]: +0x50 forward pad"
    );
    // 体 F 第二站宿主 0x6f0f2b80（51B/16 ret_cc13·own-body 沿留）
    assert_eq!(
        INSERT_HOST_2B80_PIN,
        (0x6f0f2b80, 0x6f0f2bb3, 51, 16, "ret_cc13"),
        "NOTIF-TAIL T8 [F host]: second station host extent"
    );
    // callee 登记表五行逐字段
    assert_eq!(
        CALLEE_REG_PINS.len(),
        5,
        "NOTIF-TAIL T8 [callee reg]: row count"
    );
    let exp_callees: [(&str, u32, u32, u32, &str, &str); 5] = [
        (
            "cal_76f0",
            0x6f1a76f0,
            153,
            63,
            "558bec56578b7d08",
            "01b79beeae2f46a1cb5e3493c593724080d6be836bf47a5131d6488284cc5be4",
        ),
        (
            "cal_05ce",
            0x6f1205ce,
            408,
            70,
            "ff25c8e5946fff25",
            "3f3ffcd44c9bfceab9ba83616531838562425f243bf107d3a841ab5dc338be0f",
        ),
        (
            "cal_6fd0",
            0x6f1a6fd0,
            22,
            7,
            "",
            "c6aab43a4af8175e33841aa1b257af3e8c1d8f7eea94d5568662ad68d8cc8e11",
        ),
        ("cal_72f0", 0x6f1a72f0, 0, 0, "", ""),
        ("pad_target_3160", 0x6f0f3160, 0, 0, "", ""),
    ];
    for (exp, (name, pin)) in exp_callees.iter().zip(CALLEE_REG_PINS.iter()) {
        let got = (pin.start, pin.size, pin.count, pin.head8, pin.sha256);
        let exp_t = (exp.1, exp.2, exp.3, exp.4, exp.5);
        assert_eq!(&got, &exp_t, "NOTIF-TAIL T8 [{}]: callee reg row", name);
    }
    // cal_05ce head8 走链＝ff25 [IAT_STORM_403]（Storm!#403 机读 join）
    assert_eq!(
        (FN_CAL_05CE, IAT_STORM_403),
        (0x6f1205ce, 0x6f94e5c8),
        "NOTIF-TAIL T8 [05ce]: head8 ff25 walk = IAT slot"
    );
    println!("NOTIF-TAIL T8 ok: twin/pad/host/callee registration pins");
}

/// T9 摘要哈希门：e0291-notif9-ev.txt sha256 钉＋计数行（109/109）＋SEQ 标记。
#[test]
fn t9_summary_hash_gate() {
    let name = "e0291-notif9-ev.txt";
    let want_sha = "c079ac36e17d0d55f2c25d539eb0127e97f81ec792934a24fa6b92cd9687d49e";
    let path = repo_root().join("evidence").join("summaries").join(name);
    let data = std::fs::read(&path)
        .unwrap_or_else(|e| panic!("NOTIF-TAIL T9 [{}]: read {:?}: {}", name, path, e));
    let got = common::sha256(&data);
    assert_eq!(
        got.iter().map(|b| format!("{:02x}", b)).collect::<String>(),
        want_sha,
        "NOTIF-TAIL T9 [{}]: sha256 pin",
        name
    );
    let text = String::from_utf8(data).expect("NOTIF-TAIL T9: utf-8");
    assert!(
        text.contains("TOTAL 109  PASS 109  FAIL 0"),
        "NOTIF-TAIL T9 [{}]: total line",
        name
    );
    assert!(
        text.contains("[S2] 体 C 0x6f0f33c0 全 41 条逐句"),
        "NOTIF-TAIL T9 [{}]: body C SEQ header",
        name
    );
    assert!(
        text.contains("[S5] 体 D 0x6f0f38f0 全 35 条逐句＋机械解"),
        "NOTIF-TAIL T9 [{}]: body D SEQ header",
        name
    );
    assert!(
        text.contains("[S11] 体 G 0x6f105f10 own-body extent PIN"),
        "NOTIF-TAIL T9 [{}]: body G header",
        name
    );
    println!("NOTIF-TAIL T9 ok: summary hash gate");
}

/// T10 真体组装：轮 113 `remove_segdel` 编排 call_38f0／seg_delete 两替身位
/// ＝收尾族真体直连（audio_notifup_e0291 收尾族四替身承载替换落点·轮 113
/// 模型替身面零触碰）。两真体位分两段独立装配（TailHooks 整体借用互斥＝
/// &mut dyn 字段结构性一次借用·机读承载不改）。
#[test]
fn t10_real_body_composition() {
    use war3::audio::notif_upstream::{remove_segdel, UpstreamEvent, UpstreamHooks};

    // ——段一：call_38f0 替身位＝broadcast_walk 真体（seg_delete 位普通替身）——
    let mut st1 = HostMirror {
        link_prev: 0x1100,
        link_next: 0x2200,
        flags_4c: 0,
        clear_50: 0,
        clear_54: 0,
        arr_base: 0,
        count_74: 0,
        subtree_108: 0x31_0000,
        pend_124: 16,
        node_1c: 0,
        node_20: 0,
    };
    let mut rig1 = TailRig::new(0);
    rig1.throttle_val = 0x777;
    make_tail!(rig1, tail);
    let mut seg_dels1: Vec<(u32, u32, u32)> = Vec::new();
    let mut seg_del_stub = |b: u32, s: u32, n: u32| {
        seg_dels1.push((b, s, n));
        1
    };
    let mut releases1: Vec<(u32, u32)> = Vec::new();
    let mut release1 = |t: u32, a: u32| releases1.push((t, a));
    let mut events1: Vec<UpstreamEvent> = Vec::new();
    let mut elem_at1 = |_b: u32, _i: u32| 0u32;
    let mut element_slot4_1 = |_e: u32| {};
    let mut fwd_callee1 = |_c: u32, _t: u32, _a: u32| {};
    let mut call38f0_real = |t: u32, a: u32| broadcast_walk(t, a, &mut tail);
    let mut call_109f60_1 = |_t: u32, _a: u32| {};
    let mut register_3180_1 = |_c: u32, _t: u32| {};
    let mut bit_gate_15_1 = |_t: u32| {};
    let mut bit_gate_14_1 = |_t: u32| {};
    let mut call_7790_1 = |_t: u32, _a: u32| {};
    let mut up1 = UpstreamHooks {
        elem_at: &mut elem_at1,
        element_slot4: &mut element_slot4_1,
        fwd_callee: &mut fwd_callee1,
        call_38f0: &mut call38f0_real,
        seg_delete: &mut seg_del_stub,
        release: &mut release1,
        call_109f60: &mut call_109f60_1,
        register_3180: &mut register_3180_1,
        bit_gate_15: &mut bit_gate_15_1,
        bit_gate_14: &mut bit_gate_14_1,
        call_7790: &mut call_7790_1,
        events: &mut events1,
    };
    remove_segdel(0x7000, &mut st1, 0x42, &mut up1);
    // 轮 113 编排站序守恒（摘除两写＋38f0 位＋段删除位＋释放位）
    assert_eq!(
        events1,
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
                count: 16
            },
            UpstreamEvent::Release {
                this: 0x7000,
                arg: 0x42
            },
        ],
        "NOTIF-TAIL T10 [SEQ]: round-113 station order preserved"
    );
    // 真体面：38f0 位＝broadcast_walk（arg=0x42 非零→载体读 1 次·链头空门零遍历）
    assert_eq!(
        rig1.throttle_reads,
        vec![0x42],
        "NOTIF-TAIL T10 [38f0 slot]: real body throttle read (arg gate)"
    );
    assert!(
        rig1.slot4_calls.is_empty(),
        "NOTIF-TAIL T10 [38f0 slot]: empty head zero walk"
    );
    // 普通替身位守恒
    assert_eq!(
        seg_dels1,
        vec![(0x7000 + 0x108, 0, 16)],
        "NOTIF-TAIL T10 [segdel stub]: stub slot preserved"
    );
    assert_eq!(
        releases1,
        vec![(0x7000, 0x42)],
        "NOTIF-TAIL T10 [release]: preserved"
    );

    // ——段二：seg_delete 替身位＝seg_delete_range 真体（call_38f0 位普通替身）——
    let mut st2 = HostMirror {
        link_prev: 0,
        link_next: 0,
        flags_4c: 0,
        clear_50: 0,
        clear_54: 0,
        arr_base: 0,
        count_74: 0,
        subtree_108: 0x31_0000,
        pend_124: 16,
        node_1c: 0,
        node_20: 0,
    };
    let mut cont2 = SegContainer {
        base_0c: 0x40_0000,
        cap_1c: 16,
    };
    let mut rig2 = TailRig::new(0);
    make_tail!(rig2, tail);
    let mut stub_38f0_calls: Vec<(u32, u32)> = Vec::new();
    let mut call38f0_stub = |t: u32, a: u32| stub_38f0_calls.push((t, a));
    let mut seg_del_real = |_b: u32, s: u32, n: u32| {
        // 真体直连：容器域映射 {+0xc,+0x1c} 承轮 106 B 原语槽位（b=this+0x108
        // 槽位形机读＝段容器镜像本刀承载·演示位面不改动轮 113 模型）
        seg_delete_range(&mut cont2, s, n, &mut tail)
    };
    let mut releases2: Vec<(u32, u32)> = Vec::new();
    let mut release2 = |t: u32, a: u32| releases2.push((t, a));
    let mut events2: Vec<UpstreamEvent> = Vec::new();
    let mut elem_at2 = |_b: u32, _i: u32| 0u32;
    let mut element_slot4_2 = |_e: u32| {};
    let mut fwd_callee2 = |_c: u32, _t: u32, _a: u32| {};
    let mut call_109f60_2 = |_t: u32, _a: u32| {};
    let mut register_3180_2 = |_c: u32, _t: u32| {};
    let mut bit_gate_15_2 = |_t: u32| {};
    let mut bit_gate_14_2 = |_t: u32| {};
    let mut call_7790_2 = |_t: u32, _a: u32| {};
    let mut up2 = UpstreamHooks {
        elem_at: &mut elem_at2,
        element_slot4: &mut element_slot4_2,
        fwd_callee: &mut fwd_callee2,
        call_38f0: &mut call38f0_stub,
        seg_delete: &mut seg_del_real,
        release: &mut release2,
        call_109f60: &mut call_109f60_2,
        register_3180: &mut register_3180_2,
        bit_gate_15: &mut bit_gate_15_2,
        bit_gate_14: &mut bit_gate_14_2,
        call_7790: &mut call_7790_2,
        events: &mut events2,
    };
    remove_segdel(0x7000, &mut st2, 0x42, &mut up2);
    // 普通替身位守恒（38f0 位）
    assert_eq!(
        stub_38f0_calls,
        vec![(0x7000, 0x42)],
        "NOTIF-TAIL T10 [38f0 stub]: stub slot preserved"
    );
    // 真体面：seg_delete 位＝seg_delete_range（(0,16) 清空形＝零搬移·容量扣减）
    assert_eq!(
        cont2.cap_1c, 0,
        "NOTIF-TAIL T10 [segdel slot]: real body cap decrement"
    );
    assert!(
        rig2.memmoves.is_empty(),
        "NOTIF-TAIL T10 [segdel slot]: tail=0 no memmove"
    );
    // 收尾族事件面（真体直连产出·清空形 tail=0＝零搬移零 MemMove；SegDeleteCall
    // 事件只归薄壳 clear_all_shim——段删除位＝轮 106 B 原语直连形机读如实）
    assert!(
        rig2.events.is_empty(),
        "NOTIF-TAIL T10 [tail events]: clear form = zero move/zero event"
    );
    assert_eq!(
        releases2,
        vec![(0x7000, 0x42)],
        "NOTIF-TAIL T10 [release 2]: preserved"
    );
    println!("NOTIF-TAIL T10 ok: real-body composition at two stand-in slots (two stages)");
}
