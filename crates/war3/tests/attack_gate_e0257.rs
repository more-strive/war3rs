//! 攻击允许门门尾两体+其余四调用站（E-0257 增补五消费 R30，2026-11-24；纯消费零新取证）。
//!
//! 预期值全部=微型 x86 解释器**直接执行 raw asm listing** 的输出（不手算、不抄摘要）。
//! raw=`evidence/raw/`：
//! - out-20261124042427-e0257k-atk-asm-8ypw.json（#1 FUN_6f479450、#9 FUN_6f690dd0 门④臂
//!   低段枚举体、#10 FUN_6f68a650 门⑦臂关系咨询体）；
//! - out-20261124043905-e0257m-atk-callsite-bodies-0x6z.json（#1 FUN_6f479620 第二选择体、
//!   #2 FUN_6f68abb0 复合查询体、#3 FUN_6f685560 快照体、#5 FUN_6f68aa30 门体）；
//! - out-20261124044140-e0257n-atk-gate6-yzow.json（#2 FUN_6f68acb0 薄壳）。
//!
//! 工具与输出=`.local/r30-attack-gate-rest-20261124/`（x86emu_r30.py〔R29 解释器
//! `../r29-attack-gate-consume-20261124/x86emu_r29.py` 的扩展〕/ oracle_r30.py /
//! oracle_out_r30.txt / expected_r30.json / gen_vectors_rust.txt）；契约与验收=任务档
//! `.zcode/plans/battle-r30-attack-gate-rest-20261124.md`。
//!
//! 字序列编码与 oracle `host_words` 同构（逐 u32 小端四字节 FNV-1a）：事件 tag——类型读 1、
//! 类型常量 2、unit 引用获取 3（R31：6f1b9690 中性命名）、记录构造 4、GetOrAdd 5、记录检查 6、低段枚举 7、咨询入口 8、
//! 效果面读 9、检查一/二 10/11、走查 12、位组装 13、is-derived 14、释放 15、位置提供者 16、
//! 位置展开 17、门调用站 18（随后 mask,flags,p1..p4,code）。假对象地址与 oracle 同值。

use std::collections::BTreeMap;
use war3::world_runtime::attack_exec::{
    attack_gate, weapon_slot_select, AttackBitsInputs, AttackGateInputs, AttackGateResult,
    GateConsultArgs, SelfFlagInputs, WeaponSlotFace, WeaponSlotOp, WeaponSlotSelectInputs,
    WeaponSlotSelectOutcome, WeaponSlotSelectReport, FN_GATE_CONSULT, FN_GATE_LOW_ENUM,
    UNIT_CLASS_TYPE_ID,
};
use war3::world_runtime::attack_gate_hosts::{
    attack_context_snapshot, attack_query, context_slot_select, context_slot_select_with,
    snapshot_gate, AttackContextSnapshot, AttackQueryInputs, AttackQueryOp, AttackQueryReport,
    ConsultChecks, ContextGateCall, ContextSlotOp, ContextSlotSelectInputs,
    ContextSlotSelectReport, HostGateCall, SnapshotGateInputs, SnapshotGateReport, SnapshotInputs,
    SnapshotOp, SnapshotReport, FN_AGILE_IS_DERIVED, FN_ATTACK_CONTEXT_SNAPSHOT, FN_ATTACK_QUERY,
    FN_CONTEXT_SLOT_SELECT, FN_POSITION_EXPAND, FN_QUERY_TYPE_CONST, FN_RECORD_CHECK,
    FN_RECORD_GET_OR_ADD, FN_RECORD_NEW, FN_SNAPSHOT_GATE, FN_UNIT_REF_ACQUIRE,
};
use war3::world_runtime::attack_gate_tail::{
    gate_consult, gate_low_enum, GateCheckCall, GateConsultCall, GateConsultResult,
    GateConsultSide, GateLowEnumArgs, FN_CONSULT_CHECK_A, FN_CONSULT_CHECK_B,
    GLOBAL_SINGLETON_6FBE4238,
};

// ── 假对象与脚本值（与 oracle 同值——出现在哈希字序列里）────────────────────

/// 自身对象句柄（查询体的 ECX；单位类时作门 param_2）。
const UNIT: u32 = 0x2000_0000;
/// param_1 假对象。
const P1: u32 = 0x2100_0000;
/// `[0x6fbe4238]` 全局单例（两检查的 ECX）。
const SINGLETON: u32 = 0x6000_0000;
/// `vt+0xb8()` 返值（位置提供者）。
const POS_PROVIDER: u32 = 0x5200_0000;
/// `FUN_6f53b6f0(0,0,1,1)` 返值。
const RECORD: u32 = 0x5000_0000;
/// `FUN_6f46f440` 非空返值。
const GET_OR_ADD: u32 = 0x5100_0000;
/// 六段全非空的基掩码（bits 1..11 + 16..31）。
const FULL: u32 = 0xfff0_0ffe;

/// FNV-1a 32 位，逐 u32 小端四字节喂入（与 oracle `fnv_words` 同构）。
struct Fnv(u32);

impl Fnv {
    fn new() -> Self {
        Fnv(0x811c_9dc5)
    }

    fn word(&mut self, w: u32) {
        for i in 0..4 {
            self.0 = (self.0 ^ ((w >> (8 * i)) & 0xff)).wrapping_mul(0x0100_0193);
        }
    }

    fn words(&mut self, ws: &[u32]) {
        for &w in ws {
            self.word(w);
        }
    }
}

/// LCG（与 oracle `Lcg` 同构：`x = x*1664525 + 1013904223 mod 2^32`；取模/布尔用高位，
/// 避开「乘数加数皆奇 ⇒ 相邻输出奇偶交替」的伪影）。
struct Lcg(u32);

impl Lcg {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.0
    }

    fn r(&mut self, k: u32) -> u32 {
        (self.next() >> 8) % k
    }

    fn rb(&mut self) -> u32 {
        (self.next() >> 16) & 1
    }
}

/// 假单位对象（oracle `default_unit` + `Script30` 缺省的镜像）。
#[derive(Clone)]
struct Unit {
    // 对象内存
    refcount: u32,
    f30: u32,
    unit_20: u8,
    byte_08: u8,
    f5c: u32,
    c248: u32,
    c24c: u32,
    type_id: u32,
    vt_114: u32,
    vt_13c: i32,
    u_vt_ec: u32,
    unit_60_bit0: u8,
    // 体不在库的被调返值
    is_derived: bool,
    pos: [u32; 2],
    pos_provider: u32,
    type_const: u32,
    record: u32,
    get_or_add: u32,
    rec_check: i32,
    unit_is_cunit: bool,
    unit_refcount: u32,
    unit_5c_bit4: bool,
    // 入参与门侧输入
    flags: u32,
    p1: u32,
    p1_20: u8,
    p1_vt_ec: u32,
    p2: u32,
    walk: i32,
    check_a: i32,
    check_b: i32,
}

impl Default for Unit {
    fn default() -> Self {
        Unit {
            refcount: 5,
            f30: 0x6100_0030,
            unit_20: 0,
            byte_08: 0,
            f5c: 0,
            c248: 0,
            c24c: 0,
            type_id: UNIT_CLASS_TYPE_ID,
            vt_114: 0,
            vt_13c: 0,
            u_vt_ec: 0xec0,
            unit_60_bit0: 0,
            is_derived: false,
            pos: [0; 2],
            pos_provider: POS_PROVIDER,
            type_const: 0x1111_1111,
            record: RECORD,
            get_or_add: GET_OR_ADD,
            rec_check: 0,
            unit_is_cunit: false,
            unit_refcount: 3,
            unit_5c_bit4: false,
            flags: 0,
            p1: 0,
            p1_20: 0,
            p1_vt_ec: 0,
            p2: 0,
            walk: 0,
            check_a: 0,
            check_b: 0,
        }
    }
}

impl Unit {
    /// 位串域读面（`[+0x33]` 即 `[+0x30]` 双字的最高字节——同一内存）。
    fn bits(&self) -> AttackBitsInputs {
        AttackBitsInputs {
            obj_type_id: self.type_id,
            byte_08: self.byte_08,
            class_bits_248: self.c248,
            word_24c: self.c24c,
            flags_5c: self.f5c,
            first_letter_33: (self.f30 >> 24) as u8,
            vt_114: self.vt_114,
            vt_13c: self.vt_13c,
        }
    }

    fn checks(&self) -> ConsultChecks {
        ConsultChecks {
            singleton: SINGLETON,
            check_a: self.check_a,
            check_b: self.check_b,
        }
    }

    fn query_inputs(&self) -> AttackQueryInputs {
        AttackQueryInputs {
            unit: UNIT,
            bits: self.bits(),
            unit_20_bit0: self.unit_20 & 1 != 0,
            effect_face: self.u_vt_ec,
            unit_60_bit0: self.unit_60_bit0 & 1 != 0,
            flags: self.flags,
            p1: self.p1,
            p1_20_bit0: self.p1_20 & 1 != 0,
            p1_effect_face: self.p1_vt_ec,
            p2: self.p2,
            type_const: self.type_const,
            record: self.record,
            get_or_add: self.get_or_add,
            rec_check: self.rec_check,
            unit_is_cunit: self.unit_is_cunit,
            unit_5c_bit4: self.unit_5c_bit4,
            unit_refcount: self.unit_refcount,
            walk: self.walk,
            checks: self.checks(),
        }
    }

    fn snapshot_inputs(&self) -> SnapshotInputs {
        SnapshotInputs {
            bits: self.bits(),
            unit_30: self.f30,
            effect_face: self.u_vt_ec,
            refcount: self.refcount,
            is_derived: self.is_derived,
            pos_provider: self.pos_provider,
            pos: self.pos,
        }
    }

    fn shell_inputs(&self, ctx_mask: u32, ctx_face: u32) -> SnapshotGateInputs {
        SnapshotGateInputs {
            ctx_mask,
            ctx_face,
            flags: self.flags,
            p1: self.p1,
            p2: self.p2,
            p1_effect_face: self.p1_vt_ec,
            checks: self.checks(),
        }
    }
}

// ── 规范字序列（与 oracle `host_words`/`event_words` 同构）─────────────────

/// 咨询体体内事件：效果面读 9、检查一 10、检查二 11。
fn consult_body_words(res: &GateConsultResult) -> Vec<u32> {
    let mut ws = Vec::new();
    if let Some((obj, v)) = res.vt_ec_read {
        ws.extend([9, obj, v]);
    }
    let check = |k: &war3::world_runtime::attack_gate_tail::GateCheckCall, tag: u32| {
        [tag, k.ecx, k.edi, k.edx as u32, k.result as u32]
    };
    if let Some(k) = res.check_a {
        ws.extend(check(&k, 10));
    }
    if let Some(k) = res.check_b {
        ws.extend(check(&k, 11));
    }
    ws
}

/// 门体体内事件（按发生序）：低段枚举 7、咨询入口 8（+咨询体体内事件）、走查 12。
fn gate_event_words(r: &AttackGateResult, walk_obj: u32, walk_hit: i32) -> Vec<u32> {
    let mut ws = Vec::new();
    if let Some(a) = r.low_enum {
        ws.extend([7, a.ecx, a.edx]);
    }
    if let Some(c) = &r.consult {
        ws.extend([
            8,
            c.args.ecx,
            c.args.edx as u32,
            c.args.stack[0],
            c.args.stack[1],
            c.args.stack[2],
        ]);
        ws.extend(consult_body_words(&c.result));
    }
    if r.consulted_470a60 {
        ws.extend([12, walk_obj, walk_hit as u32]);
    }
    ws
}

/// 宿主的一次门调用站：门内事件在前，调用站行 18 在后。
fn host_call_words(call: &HostGateCall, walk: i32, result: &AttackGateResult) -> Vec<u32> {
    let mut ws = gate_event_words(result, call.p2, walk);
    ws.extend([
        18,
        call.mask,
        call.flags,
        call.p1 as u32,
        call.p2,
        call.p3,
        call.p4,
        result.code as u32,
    ]);
    ws
}

fn query_words(i: &AttackQueryInputs, r: &AttackQueryReport) -> Vec<u32> {
    let mut ws = vec![r.code as u32, r.unit_refcount];
    for op in &r.ops {
        match *op {
            AttackQueryOp::TypeRead => ws.extend([1, i.unit]),
            AttackQueryOp::TypeConst { value } => ws.extend([2, value]),
            AttackQueryOp::UnitRefAcquire { obj } => ws.extend([3, obj]),
            AttackQueryOp::UnitRefDec => {}
            AttackQueryOp::UnitRefRelease => ws.extend([15, i.unit]),
            AttackQueryOp::RecordNew { record } => ws.extend([4, record, 0, 0, 1, 1]),
            AttackQueryOp::GetOrAdd { value } => ws.extend([5, value]),
            AttackQueryOp::RecCheck { value } => ws.extend([6, value as u32]),
            AttackQueryOp::BitsAssembled { mask } => ws.extend([1, i.unit, 13, mask]),
            AttackQueryOp::EffectFace => ws.extend([9, i.unit, i.effect_face]),
            AttackQueryOp::Gate { call, ref result } => {
                ws.extend(host_call_words(&call, i.walk, result))
            }
        }
    }
    ws
}

fn snapshot_words(i: &SnapshotInputs, r: &SnapshotReport) -> Vec<u32> {
    let o = r.out;
    let mut ws = vec![
        o.unit_30,
        o.mask,
        o.bits_248,
        o.effect_face,
        o.pos[0],
        o.pos[1],
        r.refcount,
    ];
    for op in &r.ops {
        match *op {
            SnapshotOp::PosProvider => ws.extend([16, UNIT, i.pos_provider]),
            SnapshotOp::PosExpand => ws.extend([17, i.pos_provider, i.pos[0], i.pos[1]]),
            SnapshotOp::EffectFace => ws.extend([9, UNIT, i.effect_face]),
            SnapshotOp::BitsAssembled { mask } => ws.extend([1, UNIT, 13, mask]),
            SnapshotOp::TypeRead => ws.extend([1, UNIT]),
            SnapshotOp::IsDerived => ws.extend([
                14,
                i.bits.obj_type_id,
                UNIT_CLASS_TYPE_ID,
                i.is_derived as u32,
            ]),
            SnapshotOp::RefInc | SnapshotOp::RefDec => {}
            SnapshotOp::Release => ws.extend([15, UNIT]),
        }
    }
    ws
}

fn shell_words(r: &SnapshotGateReport) -> Vec<u32> {
    let mut ws = vec![r.code as u32];
    // 薄壳的门 param_2 恒 0 ⇒ 走查体不被咨询。
    ws.extend(host_call_words(&r.call, 0, &r.result));
    ws
}

// ── 锚 ─────────────────────────────────────────────────────────────────────

#[test]
fn r30_anchors() {
    // 门尾两体。
    assert_eq!(FN_GATE_LOW_ENUM, 0x6f69_0dd0);
    assert_eq!(FN_GATE_CONSULT, 0x6f68_a650);
    assert_eq!(GLOBAL_SINGLETON_6FBE4238, 0x6f_be_4238);
    assert_eq!(FN_CONSULT_CHECK_A, 0x6f1c_4fe0);
    assert_eq!(FN_CONSULT_CHECK_B, 0x6f1c_cfd0);
    // 四调用站与体不在库的被调。
    assert_eq!(FN_CONTEXT_SLOT_SELECT, 0x6f47_9620);
    assert_eq!(FN_ATTACK_CONTEXT_SNAPSHOT, 0x6f68_5560);
    assert_eq!(FN_ATTACK_QUERY, 0x6f68_abb0);
    assert_eq!(FN_SNAPSHOT_GATE, 0x6f68_acb0);
    assert_eq!(FN_AGILE_IS_DERIVED, 0x6f02_fbf0);
    assert_eq!(FN_POSITION_EXPAND, 0x6f03_b720);
    assert_eq!(FN_QUERY_TYPE_CONST, 0x6f63_a8d0);
    assert_eq!(FN_RECORD_NEW, 0x6f53_b6f0);
    assert_eq!(FN_RECORD_GET_OR_ADD, 0x6f46_f440);
    assert_eq!(FN_RECORD_CHECK, 0x6f52_b590);
    assert_eq!(FN_UNIT_REF_ACQUIRE, 0x6f1b_9690);
}

// ── A. 低段枚举体 FUN_6f690dd0 ── raw …e0257k… #9（oracle A 段）──────────

const LOW_ENUM_EDX_SET: [u32; 25] = [
    0xe, 2, 4, 8, 0x10, 0x20, 0x40, 0x80, 0x100, 0x200, 0x400, 0x48, 0xc8, 6, 0xa, 0xc, 0x12,
    0x102, 0x204, 0x402, 0x7fe, 0x1fe, 0x3fe, 0x7fc, 0x7fa,
];

#[test]
fn r30_a_low_enum_exhaustive() {
    // ECX bits 0..10 全型（2048）× EDX 低段 25 型，行主序（ecx 外层/edx 内层）。
    let mut hist = BTreeMap::new();
    let mut h = Fnv::new();
    let mut words = 0usize;
    for ecx in 0..2048u32 {
        for edx in LOW_ENUM_EDX_SET {
            let code = gate_low_enum(ecx, edx);
            *hist.entry(code).or_insert(0u32) += 1;
            h.word(code);
            words += 1;
        }
    }
    assert_eq!(words, 51200);
    assert_eq!(
        hist.into_iter().collect::<Vec<_>>(),
        LOW_ENUM_HIST.to_vec(),
        "oracle A 段直方图"
    );
    assert_eq!(h.0, 0x351b_ea55);
}

/// oracle A 段直方图（码, 次数）。
const LOW_ENUM_HIST: [(u32, u32); 22] = [
    (0x00, 26),
    (0x5e, 512),
    (0x5f, 2048),
    (0x60, 2048),
    (0x61, 2048),
    (0x62, 2048),
    (0x63, 2048),
    (0x64, 2048),
    (0x65, 2048),
    (0x66, 2048),
    (0x67, 2048),
    (0x78, 4096),
    (0x8a, 13312),
    (0x8b, 6656),
    (0x8c, 4352),
    (0x8d, 2176),
    (0x8e, 832),
    (0x8f, 416),
    (0x90, 208),
    (0x91, 104),
    (0x92, 52),
    (0x93, 26),
];

#[test]
fn r30_a_low_enum_directed() {
    // oracle A 段「ECX=0 单例码表」。
    let table = [
        (0xe, 0),
        (2, 0x5e),
        (4, 0x5f),
        (8, 0x60),
        (0x10, 0x61),
        (0x20, 0x62),
        (0x40, 0x63),
        (0x80, 0x64),
        (0x100, 0x65),
        (0x200, 0x66),
        (0x400, 0x67),
        (0x48, 0x78),
        (0xc8, 0x78),
    ];
    for (edx, want) in table {
        assert_eq!(gate_low_enum(0, edx), want, "edx={edx:#x}");
    }
    // oracle A 段「掩码侧枚举（EDX=0x7fe 无单例、ECX 单位）」。
    let units = [
        (0x2, 0x8a),
        (0x4, 0x8b),
        (0x8, 0x8c),
        (0x10, 0x8d),
        (0x20, 0x8e),
        (0x40, 0x8f),
        (0x80, 0x90),
        (0x100, 0x91),
        (0x200, 0x92),
        (0x400, 0x93),
    ];
    for (ecx, want) in units {
        assert_eq!(gate_low_enum(ecx, 0x7fe), want, "ecx={ecx:#x}");
    }
    // oracle A 段「掩码侧 bit1/bit2 × (EDX&6)」：0x2/0x4 为单例位型不看掩码；掩码
    // bit1..10 全无 → 0。
    assert_eq!(gate_low_enum(2, 4), 0x5f);
    assert_eq!(gate_low_enum(2, 6), 0x8a);
    assert_eq!(gate_low_enum(4, 2), 0x5e);
    assert_eq!(gate_low_enum(4, 6), 0x8b);
    assert_eq!(gate_low_enum(0, 0x7fe), 0);
    assert_eq!(gate_low_enum(0, 0x66), 0);
    // oracle A 段「定向位型」：位型 0x2 看掩码 bit3/bit4；多位型走掩码侧枚举。
    assert_eq!(gate_low_enum(0x00000010, 0x00000002), 0x8d);
    assert_eq!(gate_low_enum(0x00000008, 0x00000002), 0x8c);
    assert_eq!(gate_low_enum(0x00000018, 0x00000002), 0x8c);
    assert_eq!(gate_low_enum(0x00000002, 0x00000012), 0x8a);
    assert_eq!(gate_low_enum(0x00000010, 0x00000012), 0x8d);
    assert_eq!(gate_low_enum(0x00000030, 0x00000012), 0x8d);
    assert_eq!(gate_low_enum(0x00000000, 0x000001fe), 0x00);
    assert_eq!(gate_low_enum(0x00000400, 0x000001fe), 0x93);
    assert_eq!(gate_low_enum(0x000007ff, 0x000007fc), 0x8a);
    assert_eq!(gate_low_enum(0xfff00c00, 0xfdd1f00e), 0x93);
    assert_eq!(gate_low_enum(0xfff00c00, 0xfdd1f200), 0x66);
}

// ── B. 关系咨询体 FUN_6f68a650 ── raw …e0257k… #10（oracle B 段）──────────

/// oracle B 段 12 臂 `(EDX, p1, p2, p3, p2 的 vt+0xec(), 检查一, 检查二)`——门的调用形为
/// `FUN_6f68a650(门 p2, 门 p3, 门 p4)`。臂序（asm 0x6f68a65a..0x6f68a767）：
/// 段满→0；p2==0→EDI=p3（==-1→0），否则 EDI=p2->vt+0xec()；p1≠0∧p1==p2→bit12；
/// EDX==EDI→bit13；检查一==0→bit16；检查二==0→bit15；否则 bit14。
const CONSULT_CASES: [(u32, u32, u32, u32, u32, i32, i32); 12] = [
    (7, 0, 0, u32::MAX, 0, 0, 0),          // 0  p2==0 ∧ p3==-1 → 0
    (7, P1, P1, 0, 0xec1, 0, 0),           // 1  p1≠0 ∧ p1==p2 → bit12
    (0xec1, 0, P1, 0, 0xec1, 0, 0),        // 2  p1==0 跳过自比较；EDX==vt+0xec(p2) → bit13
    (0xec2, 7, P1, 0, 0xec1, 0, 0),        // 3  检查一==0 → bit16
    (0xec2, 7, P1, 0, 0xec1, 1, 0),        // 4  检查一≠0 ∧ 检查二==0 → bit15
    (0xec2, 7, P1, 0, 0xec1, 1, 1),        // 5  两检查皆≠0 → bit14
    (0xec3, 7, 0, 0xec3, 0, 0, 0),         // 6  p2==0 → EDI=p3；EDX==EDI → bit13
    (0xec4, 7, 0, 0xec3, 0, 0, 0),         // 7  p2==0 → EDI=p3；检查一==0 → bit16
    (0, 7, P1, 0, 0xec1, 0, 0),            // 8  EDX=0≠EDI；检查一==0 → bit16
    (0xec5, 0, 0, u32::MAX, 0, 1, 1),      // 9  p2==0 ∧ p3==-1 → 0（检查不被读）
    (0xec2, 7, P1, u32::MAX, 0xec1, 1, 1), // 10 p3==-1（p2≠0 时不读）→ bit14
    (0xec1, P1, P1, 0, 0xec1, 0, 0),       // 11 自比较臂先于同效果面臂 → bit12
];

/// oracle B 段：行=ECX 段 12..16 全型 32（`seg<<12`）+全 1，列=[`CONSULT_CASES`] 12 臂。
const CONSULT_TABLE: [[i32; 12]; 33] = [
    [
        0x00, 0x85, 0x84, 0x88, 0x87, 0x86, 0x84, 0x88, 0x88, 0x00, 0x86, 0x85,
    ],
    [
        0x00, 0x00, 0x84, 0x88, 0x87, 0x86, 0x84, 0x88, 0x88, 0x00, 0x86, 0x00,
    ],
    [
        0x00, 0x85, 0x00, 0x88, 0x87, 0x86, 0x00, 0x88, 0x88, 0x00, 0x86, 0x85,
    ],
    [
        0x00, 0x00, 0x00, 0x88, 0x87, 0x86, 0x00, 0x88, 0x88, 0x00, 0x86, 0x00,
    ],
    [
        0x00, 0x85, 0x84, 0x88, 0x87, 0x00, 0x84, 0x88, 0x88, 0x00, 0x00, 0x85,
    ],
    [
        0x00, 0x00, 0x84, 0x88, 0x87, 0x00, 0x84, 0x88, 0x88, 0x00, 0x00, 0x00,
    ],
    [
        0x00, 0x85, 0x00, 0x88, 0x87, 0x00, 0x00, 0x88, 0x88, 0x00, 0x00, 0x85,
    ],
    [
        0x00, 0x00, 0x00, 0x88, 0x87, 0x00, 0x00, 0x88, 0x88, 0x00, 0x00, 0x00,
    ],
    [
        0x00, 0x85, 0x84, 0x88, 0x00, 0x86, 0x84, 0x88, 0x88, 0x00, 0x86, 0x85,
    ],
    [
        0x00, 0x00, 0x84, 0x88, 0x00, 0x86, 0x84, 0x88, 0x88, 0x00, 0x86, 0x00,
    ],
    [
        0x00, 0x85, 0x00, 0x88, 0x00, 0x86, 0x00, 0x88, 0x88, 0x00, 0x86, 0x85,
    ],
    [
        0x00, 0x00, 0x00, 0x88, 0x00, 0x86, 0x00, 0x88, 0x88, 0x00, 0x86, 0x00,
    ],
    [
        0x00, 0x85, 0x84, 0x88, 0x00, 0x00, 0x84, 0x88, 0x88, 0x00, 0x00, 0x85,
    ],
    [
        0x00, 0x00, 0x84, 0x88, 0x00, 0x00, 0x84, 0x88, 0x88, 0x00, 0x00, 0x00,
    ],
    [
        0x00, 0x85, 0x00, 0x88, 0x00, 0x00, 0x00, 0x88, 0x88, 0x00, 0x00, 0x85,
    ],
    [
        0x00, 0x00, 0x00, 0x88, 0x00, 0x00, 0x00, 0x88, 0x88, 0x00, 0x00, 0x00,
    ],
    [
        0x00, 0x85, 0x84, 0x00, 0x87, 0x86, 0x84, 0x00, 0x00, 0x00, 0x86, 0x85,
    ],
    [
        0x00, 0x00, 0x84, 0x00, 0x87, 0x86, 0x84, 0x00, 0x00, 0x00, 0x86, 0x00,
    ],
    [
        0x00, 0x85, 0x00, 0x00, 0x87, 0x86, 0x00, 0x00, 0x00, 0x00, 0x86, 0x85,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x87, 0x86, 0x00, 0x00, 0x00, 0x00, 0x86, 0x00,
    ],
    [
        0x00, 0x85, 0x84, 0x00, 0x87, 0x00, 0x84, 0x00, 0x00, 0x00, 0x00, 0x85,
    ],
    [
        0x00, 0x00, 0x84, 0x00, 0x87, 0x00, 0x84, 0x00, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x00, 0x85, 0x00, 0x00, 0x87, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x85,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x87, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x00, 0x85, 0x84, 0x00, 0x00, 0x86, 0x84, 0x00, 0x00, 0x00, 0x86, 0x85,
    ],
    [
        0x00, 0x00, 0x84, 0x00, 0x00, 0x86, 0x84, 0x00, 0x00, 0x00, 0x86, 0x00,
    ],
    [
        0x00, 0x85, 0x00, 0x00, 0x00, 0x86, 0x00, 0x00, 0x00, 0x00, 0x86, 0x85,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x86, 0x00, 0x00, 0x00, 0x00, 0x86, 0x00,
    ],
    [
        0x00, 0x85, 0x84, 0x00, 0x00, 0x00, 0x84, 0x00, 0x00, 0x00, 0x00, 0x85,
    ],
    [
        0x00, 0x00, 0x84, 0x00, 0x00, 0x00, 0x84, 0x00, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x00, 0x85, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x85,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ],
];

fn consult_call(ecx: u32, case: (u32, u32, u32, u32, u32, i32, i32)) -> GateConsultCall {
    let (edx, p1, p2, p3, vt, ca, cb) = case;
    gate_consult(
        &GateConsultArgs {
            ecx,
            edx: edx as i32,
            stack: [p1, p2, p3],
        },
        &GateConsultSide {
            p3_vt_ec: vt,
            singleton: SINGLETON,
            check_a: ca,
            check_b: cb,
        },
    )
}

/// 咨询体独立调用的规范字序列：[code]、入口事件 8（ECX, EDX, 三栈参）、体内事件。
fn consult_words(call: &GateConsultCall) -> Vec<u32> {
    let mut ws = vec![
        call.result.code as u32,
        8,
        call.args.ecx,
        call.args.edx as u32,
        call.args.stack[0],
        call.args.stack[1],
        call.args.stack[2],
    ];
    ws.extend(consult_body_words(&call.result));
    ws
}

#[test]
fn r30_b_consult_matrix() {
    // ECX 段 12..16 全型 32（`seg<<12`）+ 全 1，×12 臂。
    let mut h = Fnv::new();
    let mut hist = BTreeMap::new();
    let mut words = 0usize;
    let ecx_set: Vec<u32> = (0..32u32).map(|s| s << 12).chain([u32::MAX]).collect();
    for (row, &ecx) in ecx_set.iter().enumerate() {
        for (col, &case) in CONSULT_CASES.iter().enumerate() {
            let call = consult_call(ecx, case);
            assert_eq!(
                call.result.code, CONSULT_TABLE[row][col],
                "ecx={ecx:#x} 臂{col}"
            );
            *hist.entry(call.result.code as u32).or_insert(0u32) += 1;
            let ws = consult_words(&call);
            words += ws.len();
            h.words(&ws);
        }
    }
    assert_eq!(words, 4911);
    // 码直方图——**无 0x100**（R28 摘要「或 0x100」笔误：对应位置位时选择式项消失 → 0）。
    let want: Vec<(u32, u32)> = vec![
        (0, 236),
        (0x84, 32),
        (0x85, 32),
        (0x86, 32),
        (0x87, 16),
        (0x88, 48),
    ];
    assert_eq!(hist.into_iter().collect::<Vec<_>>(), want);
    assert_eq!(h.0, 0xa2e3_45af);
}

#[test]
fn r30_b_consult_directed() {
    // 段满（`ECX&0x1f000==0x1f000`，0x6f68a65a..0x6f68a66e）首句放行：全臂 0、零体内事件。
    for &case in CONSULT_CASES.iter() {
        let c = consult_call(0x1f_000, case);
        assert_eq!(
            (
                c.result.code,
                c.result.vt_ec_read,
                c.result.check_a,
                c.result.check_b
            ),
            (0, None, None, None)
        );
    }
    // 臂1（p1==p2）：仍先读 p2->vt+0xec()（0x6f68a691 在 0x6f68a6a3 之前），再按 bit12 出码。
    let c = consult_call(0x1000, CONSULT_CASES[1]);
    assert_eq!((c.result.code, c.result.vt_ec_read), (0, Some((P1, 0xec1))));
    let c = consult_call(0, CONSULT_CASES[1]);
    assert_eq!(
        (c.result.code, c.result.vt_ec_read),
        (0x85, Some((P1, 0xec1)))
    );
    // 臂3：两实参不等、效果面不等 → 检查一 (ECX=单例, EDI=vt+0xec(p2), EDX)=0 → bit16 清 →
    // 0x88，检查二不被调。
    let c = consult_call(0, CONSULT_CASES[3]);
    assert_eq!(
        (c.result.code, c.result.check_a, c.result.check_b),
        (
            0x88,
            Some(GateCheckCall {
                ecx: SINGLETON,
                edi: 0xec1,
                edx: 0xec2,
                result: 0
            }),
            None
        )
    );
    // 臂4/臂5：检查一≠0 → 检查二。
    let check = |result: i32| GateCheckCall {
        ecx: SINGLETON,
        edi: 0xec1,
        edx: 0xec2,
        result,
    };
    let c = consult_call(0, CONSULT_CASES[4]);
    assert_eq!(
        (c.result.code, c.result.check_a, c.result.check_b),
        (0x87, Some(check(1)), Some(check(0)))
    );
    let c = consult_call(0, CONSULT_CASES[5]);
    assert_eq!(
        (c.result.code, c.result.check_a, c.result.check_b),
        (0x86, Some(check(1)), Some(check(1)))
    );
    // 臂6：p2==0 → EDI=p3，不读 vt+0xec。
    let c = consult_call(0, CONSULT_CASES[6]);
    assert_eq!((c.result.code, c.result.vt_ec_read), (0x84, None));
}

// ── C. 门体 FUN_6f68aa30 向量（门尾真解释）── raw …e0257m… #5（oracle C 段）──

/// 门体向量一行（oracle `GATE_ROWS`+`GATE_BASE`：缺省 p1=-1、p2=0、p3=p4=0、走查=0）。
#[derive(Clone, Copy)]
struct GateVec {
    mask: u32,
    flags: u32,
    p1: i32,
    p2: u32,
    p2_bit: bool,
    p3: u32,
    p4: u32,
    walk: i32,
    /// 咨询侧：门 param_3 对象的 `vt+0xec()`（咨询体经其 param_2 读）、两检查返值。
    p3_vt_ec: u32,
    check_a: i32,
    check_b: i32,
    want: i32,
}

impl GateVec {
    fn inputs(&self) -> AttackGateInputs {
        AttackGateInputs {
            mask: self.mask,
            flags: self.flags,
            p1: self.p1,
            p2: self.p2,
            p3: self.p3,
            p4: self.p4,
            p2_byte_60_bit0: self.p2_bit,
            r_470a60: self.walk,
            consult: GateConsultSide {
                p3_vt_ec: self.p3_vt_ec,
                singleton: SINGLETON,
                check_a: self.check_a,
                check_b: self.check_b,
            },
        }
    }
}

fn row(
    name: &'static str,
    mask: u32,
    flags: u32,
    want: i32,
    f: impl FnOnce(&mut GateVec),
) -> (&'static str, GateVec) {
    let mut v = GateVec {
        mask,
        flags,
        p1: -1,
        p2: 0,
        p2_bit: false,
        p3: 0,
        p4: 0,
        walk: 0,
        p3_vt_ec: 0,
        check_a: 0,
        check_b: 0,
        want,
    };
    f(&mut v);
    (name, v)
}

/// oracle `GATE_ROWS` 34 行（a1..a5/b1..b6/c1..c4/d1..d5/e1..e14）。
fn gate_vectors() -> Vec<(&'static str, GateVec)> {
    vec![
        row("a1 旗=0 全过", FULL, 0, 0, |_| {}),
        row("a2 旗=0 24-25 空→0x98", FULL & !0x300_0000, 0, 0x98, |_| {}),
        row(
            "a3 旗=0 掩码仅 bit25→0x98",
            (FULL & !0x300_0000) | 0x200_0000,
            0,
            0x98,
            |_| {},
        ),
        row("a4 旗=0 ④臂→0x93", (FULL & !0x7fe) | 0x400, 0, 0x93, |_| {}),
        row(
            "a5 旗=0 n(0) 含 0x400000→不触 0xcd",
            FULL & !0x400_000,
            0,
            0,
            |v| {
                v.p2 = 0x3000;
                v.walk = 1;
            },
        ),
        row(
            "b1 24-25 变体 0x74",
            FULL & !0x200_0000,
            0x200_0000,
            0x74,
            |_| {},
        ),
        row(
            "b2 20-21 变体 0x96",
            FULL & !0x100_000,
            0x100_000,
            0x96,
            |_| {},
        ),
        row(
            "b3 26-27 变体 0x9b",
            FULL & !0x400_0000,
            0x400_0000,
            0x9b,
            |_| {},
        ),
        row(
            "b4 22-23 变体 0x97",
            FULL & !0x800_000,
            0x800_000,
            0x97,
            |_| {},
        ),
        row(
            "b5 28-29 变体 0x9d",
            FULL & !0x1000_0000,
            0x1000_0000,
            0x9d,
            |_| {},
        ),
        row(
            "b6 30-31 变体 0x9e",
            FULL & !0x4000_0000,
            0x4000_0000,
            0x9e,
            |_| {},
        ),
        row(
            "c1 旗∩掩码低位→过④",
            (FULL & !0x7fe) | 0x200 | 0x400,
            0x200,
            0,
            |_| {},
        ),
        row(
            "c2 旗∩掩码无 0x7fe→④臂 0x66",
            (FULL & !0x7fe) | 0x400,
            0x200,
            0x66,
            |_| {},
        ),
        row("c3 段内两位齐→旗缺位不空", FULL, 0x200_0000, 0, |_| {}),
        row("c4 旗 bit0→0xdd", FULL, 1, 0xdd, |_| {}),
        row(
            "d1 0xcd：旗只带 bit23",
            FULL & !0x400_000,
            0x800_000,
            0xcd,
            |v| {
                v.p2 = 0x3000;
                v.walk = 1;
            },
        ),
        row(
            "d2 旗含 0x400000→不触 0xcd",
            FULL,
            0x400_000,
            0,
            |v| {
                v.p2 = 0x3000;
                v.walk = 1;
            },
        ),
        row(
            "d3 旗含 0x400000∧掩码缺 bit22→段空 0x72",
            FULL & !0x400_000,
            0x400_000,
            0x72,
            |v| {
                v.p2 = 0x3000;
                v.walk = 1;
            },
        ),
        row(
            "d4 走查=0→不触 0xcd",
            FULL & !0x400_000,
            0x800_000,
            0,
            |v| v.p2 = 0x3000,
        ),
        row(
            "d5 p2=0→不触 0xcd",
            FULL & !0x400_000,
            0x800_000,
            0,
            |v| v.walk = 1,
        ),
        row(
            "e1 检查一败∧bit16 清→0x88",
            FULL,
            0x5a5a,
            0x88,
            |v| {
                v.p1 = 0;
                v.p2 = 0x3000;
                v.p3 = 0x1111;
                v.p4 = 0x2222;
                v.p3_vt_ec = 0xec2;
            },
        ),
        row("e2 改写位→咨询 EDX=0xf", FULL, 0x5a5a, 0x88, |v| {
            v.p2 = 0x2000;
            v.p2_bit = true;
            v.p3 = 0x1111;
            v.p4 = 0x2222;
            v.p3_vt_ec = 0xec2;
        }),
        row("e3 p1=-1→不咨询", FULL, 0x5a5a, 0, |v| {
            v.p2 = 0x3000;
            v.p3 = 0x1111;
            v.p4 = 0x2222;
            v.walk = 1;
        }),
        row(
            "e4 26-27 段空先于咨询",
            FULL & !0xc000_000,
            0x5a5a,
            0x9c,
            |v| v.p1 = 0,
        ),
        row(
            "e5 自比较臂（p1==p2）∧bit12 清→0x85",
            FULL,
            0x2000,
            0x85,
            |v| {
                v.p1 = 0x3000;
                v.p2 = 0x3000;
                v.p3 = 0x3000;
                v.p4 = 0x2222;
                v.p3_vt_ec = 0xec1;
            },
        ),
        row("e6 自比较臂∧bit12 在→0", FULL, 0x1000, 0, |v| {
            v.p1 = 0x3000;
            v.p2 = 0x3000;
            v.p3 = 0x3000;
            v.p4 = 0x2222;
            v.p3_vt_ec = 0xec1;
        }),
        row(
            "e7 同效果面臂（EDX==vt+0xec(p3)）∧bit13 在→0",
            FULL,
            0x2000,
            0,
            |v| {
                v.p1 = 0xec2;
                v.p3 = 0x1111;
                v.p4 = 0x2222;
                v.p3_vt_ec = 0xec2;
            },
        ),
        row(
            "e8 同效果面臂∧bit13 清→0x84",
            FULL,
            0x4000,
            0x84,
            |v| {
                v.p1 = 0xec2;
                v.p3 = 0x1111;
                v.p4 = 0x2222;
                v.p3_vt_ec = 0xec2;
            },
        ),
        row(
            "e9 检查一败∧bit16 清→0x88",
            FULL,
            0x1000,
            0x88,
            |v| {
                v.p1 = 7;
                v.p2 = 0x3000;
                v.p3 = 0x1111;
                v.p4 = 0x2222;
                v.p3_vt_ec = 0xec2;
            },
        ),
        row("e10 检查一败∧bit16 在→0", FULL, 0x10000, 0, |v| {
            v.p1 = 7;
            v.p2 = 0x3000;
            v.p3 = 0x1111;
            v.p4 = 0x2222;
            v.p3_vt_ec = 0xec2;
            v.check_b = 1;
        }),
        row(
            "e11 检查二败∧bit15 清→0x87",
            FULL,
            0x1000,
            0x87,
            |v| {
                v.p1 = 7;
                v.p2 = 0x3000;
                v.p3 = 0x1111;
                v.p4 = 0x2222;
                v.p3_vt_ec = 0xec2;
                v.check_a = 1;
            },
        ),
        row("e12 检查二败∧bit15 在→0", FULL, 0x8000, 0, |v| {
            v.p1 = 7;
            v.p2 = 0x3000;
            v.p3 = 0x1111;
            v.p4 = 0x2222;
            v.p3_vt_ec = 0xec2;
            v.check_a = 1;
        }),
        row(
            "e13 两检查过∧bit14 清→0x86",
            FULL,
            0x1000,
            0x86,
            |v| {
                v.p1 = 7;
                v.p2 = 0x3000;
                v.p3 = 0x1111;
                v.p4 = 0x2222;
                v.p3_vt_ec = 0xec2;
                v.check_a = 1;
                v.check_b = 1;
            },
        ),
        row("e14 两检查过∧bit14 在→0", FULL, 0x4000, 0, |v| {
            v.p1 = 7;
            v.p2 = 0x3000;
            v.p3 = 0x1111;
            v.p4 = 0x2222;
            v.p3_vt_ec = 0xec2;
            v.check_a = 1;
            v.check_b = 1;
        }),
    ]
}

#[test]
fn r30_c_gate_vectors() {
    let mut h = Fnv::new();
    let mut words = 0usize;
    let vectors = gate_vectors();
    assert_eq!(vectors.len(), 34);
    for (name, v) in &vectors {
        let r = attack_gate(&v.inputs());
        assert_eq!(r.code, v.want, "{name}");
        let mut ws = vec![r.code as u32];
        ws.extend(gate_event_words(&r, v.p2, v.walk));
        words += ws.len();
        h.words(&ws);
    }
    assert_eq!(words, 235);
    assert_eq!(h.0, 0x982a_4bba);

    let by = |key: &str| -> GateVec { vectors.iter().find(|(n, _)| n.starts_with(key)).unwrap().1 };
    // a4/c2：④臂真调 FUN_6f690dd0(ECX=原始掩码, EDX=n(旗))，返值即门码。
    for (key, edx, want) in [("a4", 0xfdd1_f00e, 0x93), ("c2", 0xfdd1_f200, 0x66)] {
        let r = attack_gate(&by(key).inputs());
        assert_eq!(
            (r.code, r.low_enum, r.consult.is_none(), r.consulted_470a60),
            (
                want,
                Some(GateLowEnumArgs {
                    ecx: 0xfff0_0c00,
                    edx
                }),
                true,
                false
            ),
            "{key}"
        );
    }
    // e1：咨询 (n(旗), EDX=p1, 栈=门 p2,p3,p4) → vt+0xec(0x1111)=0xec2 → 检查一=0 → 0x88。
    let r = attack_gate(&by("e1").inputs());
    let c = r.consult.as_ref().unwrap();
    assert_eq!(
        (
            r.code,
            c.args,
            c.result.vt_ec_read,
            c.result.check_a,
            c.result.check_b
        ),
        (
            0x88,
            GateConsultArgs {
                ecx: 0xfdd0_5a5a,
                edx: 0,
                stack: [0x3000, 0x1111, 0x2222]
            },
            Some((0x1111, 0xec2)),
            Some(GateCheckCall {
                ecx: SINGLETON,
                edi: 0xec2,
                edx: 0,
                result: 0
            }),
            None
        )
    );
    // e2：`[p2+0x60]&1` 把 p1 改写为 0xf ⇒ p1=-1 亦咨询，EDX=0xf。
    let r = attack_gate(&by("e2").inputs());
    assert_eq!(
        (r.code, r.consult.as_ref().unwrap().args),
        (
            0x88,
            GateConsultArgs {
                ecx: 0xfdd0_5a5a,
                edx: 0xf,
                stack: [0x2000, 0x1111, 0x2222]
            }
        )
    );
    // e3：p1=-1 不咨询；走查体照常。
    let r = attack_gate(&by("e3").inputs());
    assert_eq!(
        (r.code, r.consult.is_none(), r.consulted_470a60),
        (0, true, true)
    );
    // e11：检查一≠0 → 检查二=0 → bit15 清 → 0x87。
    let r = attack_gate(&by("e11").inputs());
    let c = r.consult.as_ref().unwrap();
    let check = |result: i32| GateCheckCall {
        ecx: SINGLETON,
        edi: 0xec2,
        edx: 7,
        result,
    };
    assert_eq!(
        (r.code, c.result.check_a, c.result.check_b),
        (0x87, Some(check(1)), Some(check(0)))
    );
    // d1：0xcd 臂——走查体 (ECX=门 param_2)=1 ∧ n(旗)&0x400000==0。
    let r = attack_gate(&by("d1").inputs());
    assert_eq!((r.code, r.consulted_470a60), (0xcd, true));
}

// ── J. 槽选择体 FUN_6f479450 四处接线向量（oracle_r29 C 段 W1..W4；oracle_r30 J 段重导）──

fn plain_bits(obj_type_id: u32) -> AttackBitsInputs {
    AttackBitsInputs {
        obj_type_id,
        byte_08: 0,
        class_bits_248: 0,
        word_24c: 0,
        flags_5c: 0,
        first_letter_33: b'a',
        vt_114: 0,
        vt_13c: 0,
    }
}

#[allow(clippy::too_many_arguments)]
fn w_inputs(
    target: AttackBitsInputs,
    cards: [u32; 2],
    tft: bool,
    target_15c: i32,
    target_158: i32,
    f4: [u32; 2],
    setting_a: bool,
    setting_b: bool,
) -> WeaponSlotSelectInputs {
    WeaponSlotSelectInputs {
        ability_flags_20: 0x18_0000,
        count_224: 0,
        count_228: 0,
        count_22c: 0,
        slots: [
            WeaponSlotFace {
                card: cards[0],
                weapon_type: 2,
                field_f4: f4[0],
                inhibit_47bfc0: 0,
                inhibit_39c990: 0,
            },
            WeaponSlotFace {
                card: cards[1],
                weapon_type: 2,
                field_f4: f4[1],
                inhibit_47bfc0: 0,
                inhibit_39c990: 0,
            },
        ],
        walker_first_nonnull: false,
        tft_version_gate: tft,
        target,
        target_15c,
        target_158,
        flag_a: SelfFlagInputs {
            setting_nonzero: setting_a,
        },
        flag_b: SelfFlagInputs {
            setting_nonzero: setting_b,
        },
    }
}

/// 与 oracle `select_words` 同构（R29 编码）：[ret, out] 逐 journal 事件——位组装 0、槽有效 1、
/// 归一化 2、门 3、旗 A 4、旗 B 5。
fn select_words(report: &WeaponSlotSelectReport) -> Vec<u32> {
    let (ret, out) = match report.outcome {
        WeaponSlotSelectOutcome::Selected { slot } => (0u32, slot),
        WeaponSlotSelectOutcome::Failed { code, .. } => (code as u32, u32::MAX),
    };
    let mut ws = vec![ret, out];
    for op in &report.ops {
        match *op {
            WeaponSlotOp::BitsAssembled { mask } => ws.extend([0, mask]),
            WeaponSlotOp::SlotValid { slot, valid } => ws.extend([1, slot, valid as u32]),
            WeaponSlotOp::Normalize { card, value } => ws.extend([2, card, value]),
            WeaponSlotOp::Gate { call, code } => ws.extend([3, call.mask, call.flags, code as u32]),
            WeaponSlotOp::SelfFlagA { slot, ecx, tripped } => {
                ws.extend([4, slot, ecx, tripped as u32])
            }
            WeaponSlotOp::SelfFlagB { slot, ecx, tripped } => {
                ws.extend([5, slot, ecx, tripped as u32])
            }
        }
    }
    ws
}

/// oracle J 段：W1..W4 各自的 select_words 字序列（R29 编码）。
const SELECT450_W_WORDS: [&[u32]; 4] = [
    &[
        0x00000000, 0x00000001, 0x00000000, 0x55d00106, 0x00000001, 0x00000000, 0x00000001,
        0x00000002, 0x00000200, 0xfdd1f200, 0x00000003, 0x55d00106, 0x00000200, 0x00000066,
        0x00000001, 0x00000001, 0x00000001, 0x00000002, 0x00000002, 0xfdd1f002, 0x00000003,
        0x55d00106, 0x00000002, 0x00000000,
    ],
    &[
        0x00000036, 0xffffffff, 0x00000000, 0x55900006, 0x00000001, 0x00000000, 0x00000001,
        0x00000002, 0x00000002, 0xfdd1f002, 0x00000003, 0x55900006, 0x00000002, 0x00000000,
        0x00000004, 0x00000000, 0x00000004, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        0x00000002, 0x02000000, 0xfed1f00e, 0x00000003, 0x55900006, 0x02000000, 0x00000074,
    ],
    &[
        0x00000072, 0xffffffff, 0x00000000, 0x55300006, 0x00000001, 0x00000000, 0x00000001,
        0x00000002, 0x02000000, 0xfed1f00e, 0x00000003, 0x55300006, 0x02000000, 0x00000074,
        0x00000001, 0x00000001, 0x00000001, 0x00000002, 0x08000000, 0xf9d1f00e, 0x00000003,
        0x55300006, 0x08000000, 0x0000009c, 0x00000003, 0x55300006, 0xffd1f00e, 0x00000072,
    ],
    &[
        0x000000bc, 0xffffffff, 0x00000000, 0x55900006, 0x00000001, 0x00000000, 0x00000001,
        0x00000002, 0x00000006, 0xfdd1f006, 0x00000003, 0x55900006, 0x00000006, 0x00000000,
        0x00000004, 0x00000000, 0x00000004, 0x00000001, 0x00000001, 0x00000001, 0x00000001,
        0x00000002, 0x00000006, 0xfdd1f006, 0x00000003, 0x55900006, 0x00000006, 0x00000000,
        0x00000004, 0x00000001, 0x00000006, 0x00000000, 0x00000005, 0x00000001, 0x00000006,
        0x00000001,
    ],
];

#[test]
fn r30_j_selector_wiring_vectors() {
    // W1 位组装掩码（非单位目标小位串）；W2 门 EDX=武器卡；W3 归一化 OR 累积+复查门；
    // W4 双旗 ECX=[this+0xf4+slot*4]。
    let mut w1 = plain_bits(0x1111_1111);
    w1.vt_114 = 0x55d0_0106;
    let mut w3 = plain_bits(0x1111_1111);
    w3.vt_114 = 0x5530_0006;
    let mut unit = plain_bits(UNIT_CLASS_TYPE_ID);
    unit.word_24c = 6;
    let inputs = vec![
        w_inputs(w1, [0x200, 2], false, 0, 0, [0, 0], false, false),
        w_inputs(unit, [2, 0x200_0000], true, 1, 0, [4, 0], true, false),
        w_inputs(
            w3,
            [0x200_0000, 0x800_0000],
            false,
            0,
            0,
            [0, 0],
            false,
            false,
        ),
        w_inputs(unit, [6, 6], true, 1, 1, [4, 6], true, true),
    ];
    for (i, x) in inputs.into_iter().enumerate() {
        let report = weapon_slot_select(x);
        assert_eq!(select_words(&report), SELECT450_W_WORDS[i], "W{}", i + 1);
    }
}

// ── 四宿主定向向量字序列（oracle F/G/H/I 段）+ 随机流直方图 ─────────────────

// 以下四表=oracle K 段导出的定向向量逐字序列（gen_vectors_rust.txt 原文）。
const CTX_V_WORDS: [&[u32]; 7] = [
    &[
        0x00000000, 0x00000000, 0x00000001, 0x00000000, 0x00000001, 0x00000002, 0x00000006,
        0xfdd1f006, 0x00000003, 0x55900006, 0x00000006, 0x00000000,
    ],
    &[
        0x00000000, 0x00000001, 0x00000001, 0x00000000, 0x00000001, 0x00000002, 0x00000200,
        0xfdd1f200, 0x00000003, 0x55900006, 0x00000200, 0x00000066, 0x00000001, 0x00000001,
        0x00000001, 0x00000002, 0x00000002, 0xfdd1f002, 0x00000003, 0x55900006, 0x00000002,
        0x00000000,
    ],
    &[
        0x00000072, 0xffffffff, 0x00000001, 0x00000000, 0x00000001, 0x00000002, 0x02000000,
        0xfed1f00e, 0x00000003, 0x55300006, 0x02000000, 0x00000074, 0x00000001, 0x00000001,
        0x00000001, 0x00000002, 0x08000000, 0xf9d1f00e, 0x00000003, 0x55300006, 0x08000000,
        0x0000009c, 0x00000003, 0x55300006, 0xffd1f00e, 0x00000072,
    ],
    &[
        0x000000dd, 0xffffffff, 0x00000001, 0x00000000, 0x00000000, 0x00000001, 0x00000001,
        0x00000001, 0x00000002, 0x00000002, 0xfdd1f002, 0x00000003, 0x55900000, 0x00000002,
        0x000000dd,
    ],
    &[
        0x000000dd, 0xffffffff, 0x00000001, 0x00000000, 0x00000000, 0x00000001, 0x00000001,
        0x00000000,
    ],
    &[
        0x00000089, 0xffffffff, 0x00000001, 0x00000000, 0x00000001, 0x00000002, 0x00000200,
        0xfdd1f200, 0x00000003, 0x55900006, 0x00000200, 0x00000066, 0x00000001, 0x00000001,
        0x00000001, 0x00000002, 0x00000400, 0xfdd1f400, 0x00000003, 0x55900006, 0x00000400,
        0x00000067, 0x00000003, 0x55900006, 0xfdd1f600, 0x00000089,
    ],
    &[
        0x000000dd, 0xffffffff, 0x00000001, 0x00000000, 0x00000001, 0x00000001, 0x00000001,
        0x00000001,
    ],
];

const SNAP_S_WORDS: [&[u32]; 5] = [
    &[
        0x61000030, 0x55900006, 0x00000055, 0x00000ec0, 0x3f800000, 0x40000000, 0x00000005,
        0x00000010, 0x20000000, 0x52000000, 0x00000011, 0x52000000, 0x3f800000, 0x40000000,
        0x00000009, 0x20000000, 0x00000ec0, 0x00000001, 0x20000000, 0x0000000d, 0x55900006,
        0x00000001, 0x20000000, 0x0000000e, 0x2b773375, 0x2b773375, 0x00000001,
    ],
    &[
        0x61000030, 0x55900006, 0x00000000, 0x00000ec0, 0x00000000, 0x00000000, 0x00000005,
        0x00000010, 0x20000000, 0x52000000, 0x00000011, 0x52000000, 0x00000000, 0x00000000,
        0x00000009, 0x20000000, 0x00000ec0, 0x00000001, 0x20000000, 0x0000000d, 0x55900006,
        0x00000001, 0x20000000, 0x0000000e, 0x2b773375, 0x2b773375, 0x00000000,
    ],
    &[
        0x61000030, 0x55900006, 0x00000000, 0x00000ec0, 0x00000000, 0x00000000, 0x00000000,
        0x00000010, 0x20000000, 0x52000000, 0x00000011, 0x52000000, 0x00000000, 0x00000000,
        0x00000009, 0x20000000, 0x00000ec0, 0x00000001, 0x20000000, 0x0000000d, 0x55900006,
        0x00000001, 0x20000000, 0x0000000e, 0x2b773375, 0x2b773375, 0x00000001, 0x0000000f,
        0x20000000,
    ],
    &[
        0x61000030, 0x55900006, 0x00000000, 0x00000ec0, 0x00000000, 0x00000000, 0xffffffff,
        0x00000010, 0x20000000, 0x52000000, 0x00000011, 0x52000000, 0x00000000, 0x00000000,
        0x00000009, 0x20000000, 0x00000ec0, 0x00000001, 0x20000000, 0x0000000d, 0x55900006,
        0x00000001, 0x20000000, 0x0000000e, 0x2b773375, 0x2b773375, 0x00000001,
    ],
    &[
        0x5a000001, 0x01101234, 0x00000077, 0x00000ec7, 0x00000000, 0x00000000, 0x00000005,
        0x00000010, 0x20000000, 0x52000000, 0x00000011, 0x52000000, 0x00000000, 0x00000000,
        0x00000009, 0x20000000, 0x00000ec7, 0x00000001, 0x20000000, 0x0000000d, 0x01101234,
        0x00000001, 0x20000000, 0x0000000e, 0x11111111, 0x2b773375, 0x00000001,
    ],
];

const QUERY_Q_WORDS: [&[u32]; 15] = [
    &[
        0x00000000, 0x00000000, 0x00000001, 0x20000000, 0x00000001, 0x20000000, 0x0000000d,
        0x55900006, 0x00000009, 0x20000000, 0x00000ec0, 0x00000008, 0xfdd1f80e, 0x00000ec0,
        0x20000000, 0x00000000, 0x00000000, 0x0000000c, 0x20000000, 0x00000000, 0x00000012,
        0x55900006, 0x00000800, 0x00000ec0, 0x20000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    &[
        0x00000000, 0x00000000, 0x00000001, 0x20000000, 0x00000001, 0x20000000, 0x0000000d,
        0x55900006, 0x00000009, 0x20000000, 0x00000ec0, 0x00000008, 0xfdd1f00e, 0x00000ec0,
        0x20000000, 0x00000000, 0x00000000, 0x0000000c, 0x20000000, 0x00000000, 0x00000012,
        0x55900006, 0x00000000, 0x00000ec0, 0x20000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    &[
        0x000000aa, 0x00000003, 0x00000001, 0x20000000, 0x00000002, 0x33333333, 0x00000003,
        0x20000000,
    ],
    &[
        0x000000a9, 0x00000000, 0x00000001, 0x20000000, 0x00000002, 0x2b773375, 0x00000003,
        0x20000000, 0x0000000f, 0x20000000,
    ],
    &[
        0x000000aa, 0x00000000, 0x00000001, 0x20000000, 0x00000002, 0x2b773375, 0x00000003,
        0x00000000,
    ],
    &[
        0x000000aa, 0x00000000, 0x00000001, 0x20000000, 0x00000002, 0x2b773375, 0x00000004,
        0x50000000, 0x00000000, 0x00000000, 0x00000001, 0x00000001, 0x00000005, 0x00000000,
    ],
    &[
        0x000000aa, 0x00000000, 0x00000001, 0x20000000, 0x00000002, 0x2b773375, 0x00000004,
        0x50000000, 0x00000000, 0x00000000, 0x00000001, 0x00000001, 0x00000005, 0x51000000,
        0x00000006, 0x00000000,
    ],
    &[
        0x00000000, 0x00000000, 0x00000001, 0x20000000, 0x00000002, 0x2b773375, 0x00000004,
        0x50000000, 0x00000000, 0x00000000, 0x00000001, 0x00000001, 0x00000005, 0x51000000,
        0x00000006, 0x00000001, 0x00000001, 0x20000000, 0x0000000d, 0x55900006, 0x00000009,
        0x20000000, 0x00000ec1, 0x00000008, 0xfdd1f00e, 0x00000ec1, 0x20000000, 0x21000000,
        0x00000000, 0x0000000c, 0x20000000, 0x00000000, 0x00000012, 0x55900006, 0x00000000,
        0x00000ec1, 0x20000000, 0x21000000, 0x00000000, 0x00000000,
    ],
    &[
        0x0000009c, 0x00000000, 0x00000001, 0x20000000, 0x00000001, 0x20000000, 0x0000000d,
        0x01101234, 0x00000012, 0x01101234, 0x00000800, 0xffffffff, 0x00000000, 0x21000000,
        0x00004444, 0x0000009c,
    ],
    &[
        0x00000088, 0x00000000, 0x00000001, 0x20000000, 0x00000001, 0x20000000, 0x0000000d,
        0x55900006, 0x00000009, 0x20000000, 0x00000ec1, 0x00000008, 0xfdd0180e, 0x00000ec1,
        0x20000000, 0x21000000, 0x00002222, 0x00000009, 0x21000000, 0x00000000, 0x0000000a,
        0x60000000, 0x00000000, 0x00000ec1, 0x00000000, 0x00000012, 0x55900006, 0x00001800,
        0x00000ec1, 0x20000000, 0x21000000, 0x00002222, 0x00000088,
    ],
    &[
        0x00000088, 0x00000000, 0x00000001, 0x20000000, 0x00000001, 0x20000000, 0x0000000d,
        0x55900006, 0x00000009, 0x20000000, 0xffffffff, 0x00000008, 0xfdd0180e, 0x0000000f,
        0x20000000, 0x21000000, 0x00002222, 0x00000009, 0x21000000, 0x00000000, 0x0000000a,
        0x60000000, 0x00000000, 0x0000000f, 0x00000000, 0x00000012, 0x55900006, 0x00001800,
        0xffffffff, 0x20000000, 0x21000000, 0x00002222, 0x00000088,
    ],
    &[
        0x000000cd, 0x00000000, 0x00000001, 0x20000000, 0x00000001, 0x20000000, 0x0000000d,
        0x559007fe, 0x00000009, 0x20000000, 0x00000ec0, 0x00000008, 0xfd91f80e, 0x00000ec0,
        0x20000000, 0x21000000, 0x00002222, 0x0000000c, 0x20000000, 0x00000001, 0x00000012,
        0x559007fe, 0x00800800, 0x00000ec0, 0x20000000, 0x21000000, 0x00002222, 0x000000cd,
    ],
    &[
        0x00000000, 0x00000000, 0x00000001, 0x20000000, 0x00000001, 0x20000000, 0x0000000d,
        0x559007fe, 0x00000009, 0x20000000, 0x00000ec0, 0x00000008, 0xfd91f80e, 0x00000ec0,
        0x20000000, 0x21000000, 0x00002222, 0x0000000c, 0x20000000, 0x00000000, 0x00000012,
        0x559007fe, 0x00800800, 0x00000ec0, 0x20000000, 0x21000000, 0x00002222, 0x00000000,
    ],
    &[
        0x00000000, 0x00000000, 0x00000001, 0x20000000, 0x00000001, 0x20000000, 0x0000000d,
        0x55900006, 0x00000009, 0x20000000, 0x00000ec0, 0x00000008, 0xfdd1f80e, 0x00000ec0,
        0x20000000, 0x00000000, 0x00000000, 0x0000000c, 0x20000000, 0x00000000, 0x00000012,
        0x55900006, 0x00000800, 0x00000ec0, 0x20000000, 0x00000000, 0x00000000, 0x00000000,
    ],
    &[
        0x00000000, 0x00000000, 0x00000001, 0x20000000, 0x00000002, 0x2b773375, 0x00000004,
        0x50000000, 0x00000000, 0x00000000, 0x00000001, 0x00000001, 0x00000005, 0x51000000,
        0x00000006, 0x00000001, 0x00000001, 0x20000000, 0x0000000d, 0x55900006, 0x00000009,
        0x20000000, 0x00000ec1, 0x00000008, 0xfdd1f00e, 0x00000ec1, 0x20000000, 0x21000000,
        0x00000000, 0x0000000c, 0x20000000, 0x00000000, 0x00000012, 0x55900006, 0x00000000,
        0x00000ec1, 0x20000000, 0x21000000, 0x00000000, 0x00000000,
    ],
];

const SHELL_H_WORDS: [&[u32]; 3] = [
    &[
        0x00000000, 0x00000008, 0xfdd1f006, 0x00000ec9, 0x00000000, 0x21000000, 0x00002222,
        0x00000012, 0x55900006, 0x00000006, 0x00000ec9, 0x00000000, 0x21000000, 0x00002222,
        0x00000000,
    ],
    &[
        0x00000091, 0x00000007, 0x55900100, 0xfdd1f80e, 0x00000012, 0x55900100, 0x00000800,
        0xffffffff, 0x00000000, 0x21000000, 0x00002222, 0x00000091,
    ],
    &[
        0x00000000, 0x00000008, 0xfdd1f006, 0x00000ec9, 0x00000000, 0x00000000, 0x00002222,
        0x00000012, 0x55900006, 0x00000006, 0x00000ec9, 0x00000000, 0x00000000, 0x00002222,
        0x00000000,
    ],
];

/// oracle F 段真门流直方图 (返回码, 出参)→场景数。
const SELECT620_HIST: [((u32, u32), u32); 18] = [
    ((0x00, 0), 340),
    ((0x00, 1), 305),
    ((0x5e, u32::MAX), 12),
    ((0x62, u32::MAX), 48),
    ((0x63, u32::MAX), 28),
    ((0x64, u32::MAX), 41),
    ((0x65, u32::MAX), 33),
    ((0x72, u32::MAX), 42),
    ((0x74, u32::MAX), 112),
    ((0x89, u32::MAX), 3),
    ((0x8b, u32::MAX), 1),
    ((0x8c, u32::MAX), 43),
    ((0x8d, u32::MAX), 47),
    ((0x8e, u32::MAX), 22),
    ((0x8f, u32::MAX), 7),
    ((0x90, u32::MAX), 5),
    ((0x91, u32::MAX), 9),
    ((0xdd, u32::MAX), 2998),
];

/// oracle H 段随机流返回码直方图。
const QUERY_HIST: [(u32, u32); 29] = [
    (0x00, 230),
    (0x5c, 199),
    (0x5f, 4),
    (0x63, 1),
    (0x64, 1),
    (0x67, 3),
    (0x72, 15),
    (0x74, 190),
    (0x86, 59),
    (0x87, 57),
    (0x88, 121),
    (0x89, 5),
    (0x8c, 12),
    (0x8d, 27),
    (0x8e, 23),
    (0x90, 8),
    (0x92, 2),
    (0x93, 3),
    (0x96, 300),
    (0x97, 21),
    (0x98, 354),
    (0x9b, 31),
    (0x9c, 1268),
    (0x9d, 27),
    (0x9e, 20),
    (0xa9, 278),
    (0xaa, 795),
    (0xcd, 39),
    (0xdd, 3),
];

/// oracle I 段随机流返回码直方图。
const SHELL_HIST: [(u32, u32); 15] = [
    (0x00, 461),
    (0x5c, 296),
    (0x72, 36),
    (0x74, 423),
    (0x86, 70),
    (0x87, 92),
    (0x88, 149),
    (0x8c, 104),
    (0x8d, 128),
    (0x8f, 8),
    (0x90, 24),
    (0x91, 24),
    (0x93, 8),
    (0x9c, 217),
    (0xdd, 8),
];

// ── F. 第二选择体 FUN_6f479620 ── raw …e0257m… #1（oracle F 段）──────────

/// oracle `default_select_ctx` 的镜像（两槽启用、卡 0x20、类型 2）。
#[derive(Clone)]
struct CtxSpec {
    flags_20: u32,
    c224: i32,
    c228: i32,
    c22c: i32,
    cards: [u32; 2],
    wtypes: [i32; 2],
    r47bfc0: [i32; 2],
    r39c990: [i32; 2],
    walker: bool,
    ctx_mask: u32,
}

impl Default for CtxSpec {
    fn default() -> Self {
        CtxSpec {
            flags_20: 0x18_0000,
            c224: 0,
            c228: 0,
            c22c: 0,
            cards: [0x20, 0x20],
            wtypes: [2, 2],
            r47bfc0: [0, 0],
            r39c990: [0, 0],
            walker: false,
            ctx_mask: 0x5590_0000,
        }
    }
}

impl CtxSpec {
    fn inputs(&self) -> ContextSlotSelectInputs {
        let face = |i: usize| WeaponSlotFace {
            card: self.cards[i],
            weapon_type: self.wtypes[i],
            field_f4: 0,
            inhibit_47bfc0: self.r47bfc0[i],
            inhibit_39c990: self.r39c990[i],
        };
        ContextSlotSelectInputs {
            ability_flags_20: self.flags_20,
            count_224: self.c224,
            count_228: self.c228,
            count_22c: self.c22c,
            slots: [face(0), face(1)],
            walker_first_nonnull: self.walker,
            ctx_mask: self.ctx_mask,
        }
    }
}

/// 与 oracle `sel620_words` 同构：[ret, out] 逐事件——槽有效 1、归一化 2、门 3。
fn ctx_select_words(report: &ContextSlotSelectReport) -> Vec<u32> {
    let (ret, out) = match report.outcome {
        WeaponSlotSelectOutcome::Selected { slot } => (0u32, slot),
        WeaponSlotSelectOutcome::Failed { code, .. } => (code as u32, u32::MAX),
    };
    let mut ws = vec![ret, out];
    for op in &report.ops {
        match *op {
            ContextSlotOp::SlotValid { slot, valid } => ws.extend([1, slot, valid as u32]),
            ContextSlotOp::Normalize { card, value } => ws.extend([2, card, value]),
            ContextSlotOp::Gate { call, code } => {
                ws.extend([3, call.mask, call.flags, code as u32])
            }
        }
    }
    ws
}

/// oracle F 段七条定向向量（V1..V7）。
fn ctx_vectors() -> Vec<(&'static str, ContextSlotSelectInputs)> {
    let v = |f: fn(&mut CtxSpec)| -> ContextSlotSelectInputs {
        let mut s = CtxSpec::default();
        f(&mut s);
        s.inputs()
    };
    vec![
        (
            "V1 两槽门过→选中槽0",
            v(|s| {
                s.ctx_mask = 0x5590_0006;
                s.cards = [6, 6];
            }),
        ),
        (
            "V2 槽0 ④臂 0x66、槽1 过→选中槽1",
            v(|s| {
                s.ctx_mask = 0x5590_0006;
                s.cards = [0x200, 2];
            }),
        ),
        (
            "V3 两槽败+复查门吃 OR 累积",
            v(|s| {
                s.ctx_mask = 0x5530_0006;
                s.cards = [0x200_0000, 0x800_0000];
            }),
        ),
        (
            "V4 仅槽1 评估→携码即返",
            v(|s| {
                s.flags_20 = 0x10_0000;
                s.cards = [0x200_0000, 2];
            }),
        ),
        ("V5 零评估→0xdd", v(|s| s.flags_20 = 0)),
        (
            "V6 两槽败、复查门 0x89→覆写",
            v(|s| {
                s.ctx_mask = 0x5590_0006;
                s.cards = [0x200, 0x400];
            }),
        ),
        (
            "V7 走查非空∧卡∈跳过集",
            v(|s| {
                s.walker = true;
                s.cards = [0x40, 0x100];
                s.wtypes = [3, 3];
            }),
        ),
    ]
}

#[test]
fn r30_f_context_slot_select_vectors() {
    for (i, (name, inputs)) in ctx_vectors().into_iter().enumerate() {
        let report = context_slot_select(inputs);
        assert_eq!(ctx_select_words(&report), CTX_V_WORDS[i], "{name}");
    }
    // 两站门栈参恒 (-1,0,0,-1)（0x6f4796d6..0x6f4796dc、0x6f479731..0x6f479737）。
    assert_eq!(ContextGateCall::STACK, (-1, 0, 0, 0xffff_ffff));
    // 脚本门码流（可注入形）：逐槽 (0x74, 0x9c)、复查 0x72 ⇒ 与真门 V3 逐字同。
    let mut s = CtxSpec::default();
    s.ctx_mask = 0x5530_0006;
    s.cards = [0x200_0000, 0x800_0000];
    let mut queue = vec![0x74, 0x9c, 0x72];
    let report = context_slot_select_with(s.inputs(), |_: ContextGateCall| queue.remove(0));
    assert!(queue.is_empty(), "三站各吃一码");
    assert_eq!(ctx_select_words(&report), CTX_V_WORDS[2]);
}

/// oracle `sel620_scripted_specs`/`sel620_real_specs` 镜像（逐字段同抽取序）。
fn ctx_random_specs(n: usize, seed: u32, real: bool) -> Vec<(CtxSpec, Vec<i32>)> {
    const CARD_POOL_S: [u32; 7] = [1, 5, 0x40, 0x80, 0x100, 0x20, 0x81];
    const CODE_POOL: [i32; 9] = [0, 0, 0, 0x98, 0x5c, 0x9c, 0x72, 0xcd, 0xdd];
    const CARD_POOL_R: [u32; 14] = [
        1, 5, 0x40, 0x80, 0x100, 0x20, 0x2, 0x6, 0x100_000, 0x200_0000, 0x400_000, 0x800_000, 0x81,
        0x3,
    ];
    let mut rng = Lcg(seed);
    (0..n)
        .map(|_| {
            let b19 = rng.r(2);
            let b20 = rng.r(2);
            let c224 = rng.r(3) as i32 - 1;
            let c228 = rng.r(2) as i32;
            let c22c = rng.r(2) as i32;
            let draw = |rng: &mut Lcg| {
                if real {
                    CARD_POOL_R[rng.r(14) as usize]
                } else {
                    CARD_POOL_S[rng.r(7) as usize]
                }
            };
            let cards = [draw(&mut rng), draw(&mut rng)];
            let wtypes = [rng.r(10) as i32, rng.r(10) as i32];
            let r47bfc0 = [rng.r(2) as i32, rng.r(2) as i32];
            let r39c990 = [rng.r(2) as i32, rng.r(2) as i32];
            let walker = rng.rb() == 1;
            let ctx_mask = (rng.next() & 0x00ff_fffe) | 0x5590_0000;
            let codes: Vec<i32> = if real {
                Vec::new()
            } else {
                (0..3).map(|_| CODE_POOL[rng.r(9) as usize]).collect()
            };
            (
                CtxSpec {
                    flags_20: b19 << 19 | b20 << 20,
                    c224,
                    c228,
                    c22c,
                    cards,
                    wtypes,
                    r47bfc0,
                    r39c990,
                    walker,
                    ctx_mask,
                },
                codes,
            )
        })
        .collect()
}

#[test]
fn r30_f_context_slot_scripted_cross_check() {
    // 脚本门码流 256（LCG 种子 20261126）。
    let mut h = Fnv::new();
    let mut words = 0usize;
    for (s, codes) in ctx_random_specs(256, 20_261_126, false) {
        let mut queue = codes;
        let report = context_slot_select_with(s.inputs(), |_: ContextGateCall| queue.remove(0));
        let ws = ctx_select_words(&report);
        words += ws.len();
        h.words(&ws);
    }
    assert_eq!(words, 2614);
    assert_eq!(h.0, 0xb226_237f);
}

#[test]
fn r30_f_context_slot_real_cross_check() {
    // 真门 4096（LCG 种子 20261127）。
    let mut h = Fnv::new();
    let mut hist = BTreeMap::new();
    let mut words = 0usize;
    for (s, _) in ctx_random_specs(4096, 20_261_127, true) {
        let report = context_slot_select(s.inputs());
        let key = match report.outcome {
            WeaponSlotSelectOutcome::Selected { slot } => (0u32, slot),
            WeaponSlotSelectOutcome::Failed { code, .. } => (code as u32, u32::MAX),
        };
        *hist.entry(key).or_insert(0u32) += 1;
        let ws = ctx_select_words(&report);
        words += ws.len();
        h.words(&ws);
    }
    assert_eq!(words, 42893);
    assert_eq!(
        hist.into_iter().collect::<Vec<_>>(),
        SELECT620_HIST.to_vec()
    );
    assert_eq!(h.0, 0xaf2b_a0fb);
}

// ── G. 快照体 FUN_6f685560 ── raw …e0257m… #3（oracle G 段）──────────────

/// oracle G 段五条定向向量（S1..S5）。
fn snapshot_vectors() -> Vec<(&'static str, Unit)> {
    vec![
        (
            "S1 单位类∧is-derived→+8=[unit+0x248]",
            Unit {
                c24c: 6,
                c248: 0x55,
                pos: [0x3f80_0000, 0x4000_0000],
                is_derived: true,
                ..Unit::default()
            },
        ),
        (
            "S2 非 is-derived→+8=0、不增引用",
            Unit {
                c24c: 6,
                c248: 0x55,
                is_derived: false,
                ..Unit::default()
            },
        ),
        (
            "S3 引用计数 0→INC 1→DEC 0→释放",
            Unit {
                c24c: 6,
                is_derived: true,
                refcount: 0,
                ..Unit::default()
            },
        ),
        (
            "S4 引用计数 0xFFFFFFFF→回绕不释放",
            Unit {
                c24c: 6,
                is_derived: true,
                refcount: u32::MAX,
                ..Unit::default()
            },
        ),
        (
            "S5 类型非单位（is-derived 独立输入）",
            Unit {
                type_id: 0x1111_1111,
                vt_114: 0x1234,
                is_derived: true,
                c248: 0x77,
                f30: 0x5a00_0001,
                u_vt_ec: 0xec7,
                ..Unit::default()
            },
        ),
    ]
}

#[test]
fn r30_g_snapshot_vectors() {
    for (i, (name, u)) in snapshot_vectors().into_iter().enumerate() {
        let inputs = u.snapshot_inputs();
        let report = attack_context_snapshot(&inputs);
        assert_eq!(snapshot_words(&inputs, &report), SNAP_S_WORDS[i], "{name}");
    }
    // S1 结构：五域（`+0..+0x14`）+引用计数净零（INC 后 DEC）。
    let u = Unit {
        c24c: 6,
        c248: 0x55,
        pos: [0x3f80_0000, 0x4000_0000],
        is_derived: true,
        ..Unit::default()
    };
    let r = attack_context_snapshot(&u.snapshot_inputs());
    assert_eq!(
        r.out,
        AttackContextSnapshot {
            unit_30: 0x6100_0030,
            mask: 0x5590_0006,
            bits_248: 0x55,
            effect_face: 0xec0,
            pos: [0x3f80_0000, 0x4000_0000]
        }
    );
    assert_eq!(
        (r.refcount, r.ops.contains(&SnapshotOp::Release)),
        (5, false)
    );
    // S3：归零释放；S4：回绕后非零 ⇒ 不释放。
    let u = Unit {
        c24c: 6,
        is_derived: true,
        refcount: 0,
        ..Unit::default()
    };
    let r = attack_context_snapshot(&u.snapshot_inputs());
    assert_eq!((r.refcount, r.ops.last()), (0, Some(&SnapshotOp::Release)));
    let u = Unit {
        c24c: 6,
        is_derived: true,
        refcount: u32::MAX,
        ..Unit::default()
    };
    let r = attack_context_snapshot(&u.snapshot_inputs());
    assert_eq!(
        (r.refcount, r.ops.contains(&SnapshotOp::Release)),
        (u32::MAX, false)
    );
}

const UNIT_TYPE_POOL: [u32; 3] = [UNIT_CLASS_TYPE_ID, 0x1111_1111, 0x2222_2222];

/// oracle `snap_specs` 镜像（逐字段同抽取序）。
fn snapshot_specs(n: usize, seed: u32) -> Vec<Unit> {
    const LETTER_POOL: [u32; 4] = [b'A' as u32, b'Z' as u32, b'[' as u32, b'0' as u32];
    let mut rng = Lcg(seed);
    (0..n)
        .map(|_| {
            let f30 = (LETTER_POOL[rng.r(4) as usize] << 24) | (rng.next() & 0x00ff_ffff);
            let type_id = UNIT_TYPE_POOL[rng.r(3) as usize];
            let is_derived = rng.rb() == 1;
            let refcount = rng.r(4);
            let pos = [rng.next(), rng.next()];
            let u_vt_ec = rng.next() & 0xffff;
            let c248 = rng.next();
            let c24c = rng.next() & 0x07ff_ffff;
            let byte_08 = (rng.rb() * 8) as u8;
            let f5c = rng.rb() * 0x100;
            let vt_114 = rng.next() & 0x03ff_ffff;
            let vt_13c = (rng.rb() * 7) as i32;
            Unit {
                f30,
                type_id,
                is_derived,
                refcount,
                pos,
                u_vt_ec,
                c248,
                c24c,
                byte_08,
                f5c,
                vt_114,
                vt_13c,
                ..Unit::default()
            }
        })
        .collect()
}

#[test]
fn r30_g_snapshot_cross_check() {
    // 随机 2048（LCG 种子 20261128）。
    let mut h = Fnv::new();
    let mut words = 0usize;
    let mut releases = 0u32;
    for u in snapshot_specs(2048, 20_261_128) {
        let inputs = u.snapshot_inputs();
        let report = attack_context_snapshot(&inputs);
        releases += report.ops.contains(&SnapshotOp::Release) as u32;
        let ws = snapshot_words(&inputs, &report);
        words += ws.len();
        h.words(&ws);
    }
    assert_eq!((words, releases), (55790, 247));
    assert_eq!(h.0, 0x7a46_d1b2);
}

// ── H. 复合查询体 FUN_6f68abb0 ── raw …e0257m… #2（oracle H 段）──────────

/// oracle H 段十五条定向向量（Q1..Q14，含 Q12b）。
fn query_vectors() -> Vec<(&'static str, Unit)> {
    vec![
        (
            "Q1 主路（旗 bit11）",
            Unit {
                c24c: 6,
                flags: 0x800,
                ..Unit::default()
            },
        ),
        (
            "Q2 主路（[unit+0x20]&1==0）",
            Unit {
                c24c: 6,
                flags: 0,
                unit_20: 0,
                ..Unit::default()
            },
        ),
        (
            "Q3 早退域：类型≠常量→unit 引用获取/减一（3→3 不释放）",
            Unit {
                c24c: 6,
                flags: 0,
                unit_20: 1,
                type_const: 0x3333_3333,
                p1: P1,
                unit_is_cunit: true,
                unit_refcount: 3,
                unit_5c_bit4: false,
                ..Unit::default()
            },
        ),
        (
            "Q4 早退域：param_1==0（引用归零释放+0xa9）",
            Unit {
                c24c: 6,
                flags: 0,
                unit_20: 1,
                type_const: UNIT_CLASS_TYPE_ID,
                p1: 0,
                unit_is_cunit: true,
                unit_refcount: 0,
                unit_5c_bit4: true,
                ..Unit::default()
            },
        ),
        (
            "Q5 早退域：(param_1+0x20)&1",
            Unit {
                c24c: 6,
                flags: 0,
                unit_20: 1,
                type_const: UNIT_CLASS_TYPE_ID,
                p1: P1,
                p1_20: 1,
                ..Unit::default()
            },
        ),
        (
            "Q6 记录检查前置：GetOrAdd 空→0xaa",
            Unit {
                c24c: 6,
                flags: 0,
                unit_20: 1,
                type_const: UNIT_CLASS_TYPE_ID,
                p1: P1,
                get_or_add: 0,
                ..Unit::default()
            },
        ),
        (
            "Q7 FUN_6f52b590==0→0xaa",
            Unit {
                c24c: 6,
                flags: 0,
                unit_20: 1,
                type_const: UNIT_CLASS_TYPE_ID,
                p1: P1,
                get_or_add: GET_OR_ADD,
                rec_check: 0,
                ..Unit::default()
            },
        ),
        (
            "Q8 FUN_6f52b590≠0→主路",
            Unit {
                c24c: 6,
                flags: 0,
                unit_20: 1,
                type_const: UNIT_CLASS_TYPE_ID,
                p1: P1,
                get_or_add: GET_OR_ADD,
                rec_check: 1,
                u_vt_ec: 0xec1,
                ..Unit::default()
            },
        ),
        (
            "Q9 主路∧类型非单位→p1=-1、p2=0",
            Unit {
                type_id: 0x1111_1111,
                vt_114: 0x1234,
                flags: 0x800,
                p1: P1,
                p2: 0x4444,
                check_a: 1,
                check_b: 1,
                ..Unit::default()
            },
        ),
        (
            "Q10 主路∧param_1 在位∧检查一败→0x88",
            Unit {
                c24c: 6,
                flags: 0x1000 | 0x800,
                p1: P1,
                u_vt_ec: 0xec1,
                p2: 0x2222,
                ..Unit::default()
            },
        ),
        (
            "Q11 改写位经宿主：效果面=-1 ∧ [unit+0x60]&1→咨询 EDX=0xf",
            Unit {
                c24c: 6,
                flags: 0x1000 | 0x800,
                u_vt_ec: u32::MAX,
                unit_60_bit0: 1,
                p1: P1,
                p2: 0x2222,
                ..Unit::default()
            },
        ),
        (
            "Q12 0xcd 经宿主：门 param_2=unit≠0 ∧ 走查=1",
            Unit {
                c24c: 0x7fe,
                flags: 0x800_000 | 0x800,
                walk: 1,
                p1: P1,
                p2: 0x2222,
                check_a: 1,
                check_b: 1,
                ..Unit::default()
            },
        ),
        (
            "Q12b 同形走查=0→不触 0xcd",
            Unit {
                c24c: 0x7fe,
                flags: 0x800_000 | 0x800,
                p1: P1,
                p2: 0x2222,
                check_a: 1,
                check_b: 1,
                ..Unit::default()
            },
        ),
        (
            "Q13 unit 是 CUnit 但未走早退域→不动其引用计数",
            Unit {
                c24c: 6,
                flags: 0x800,
                unit_is_cunit: true,
                unit_refcount: 3,
                unit_5c_bit4: true,
                ..Unit::default()
            },
        ),
        (
            "Q14 记录检查过→主路（旗无 bit11）",
            Unit {
                c24c: 6,
                flags: 0,
                unit_20: 1,
                type_const: UNIT_CLASS_TYPE_ID,
                p1: P1,
                get_or_add: GET_OR_ADD,
                rec_check: 1,
                u_vt_ec: 0xec1,
                p1_vt_ec: 0xec1,
                ..Unit::default()
            },
        ),
    ]
}

#[test]
fn r30_h_query_vectors() {
    for (i, (name, u)) in query_vectors().into_iter().enumerate() {
        let inputs = u.query_inputs();
        let report = attack_query(&inputs);
        assert_eq!(query_words(&inputs, &report), QUERY_Q_WORDS[i], "{name}");
    }
    // 结构（Q10/Q11/Q12）：主路门调用实参与咨询体侧输入经宿主接线。
    let vectors = query_vectors();
    let gate_of = |u: &Unit| -> (HostGateCall, AttackGateResult) {
        let report = attack_query(&u.query_inputs());
        match report.ops.last() {
            Some(AttackQueryOp::Gate { call, result }) => (*call, *result),
            other => panic!("末事件应为门：{other:?}"),
        }
    };
    // Q10：门 (mask, 旗, p1=vt+0xec()=0xec1, p2=unit, p3=param_1, p4=param_2)；咨询体
    // 读 param_1->vt+0xec()=0 → 检查一 (ECX=单例, EDI=0, EDX=0xec1)=0 → 0x88。
    let (call, r) = gate_of(&vectors[9].1);
    assert_eq!(
        (
            call,
            r.code,
            r.consulted_470a60,
            r.consult.as_ref().unwrap().result.check_a
        ),
        (
            HostGateCall {
                mask: 0x5590_0006,
                flags: 0x1800,
                p1: 0xec1,
                p2: UNIT,
                p3: P1,
                p4: 0x2222,
                p2_byte_60_bit0: false
            },
            0x88,
            false,
            Some(GateCheckCall {
                ecx: SINGLETON,
                edi: 0,
                edx: 0xec1,
                result: 0
            })
        )
    );
    // Q11：门 param_1（效果面）=-1 ∧ `[unit+0x60]&1` ⇒ 门内改写 0xf ⇒ 咨询 EDX=0xf。
    let (call, r) = gate_of(&vectors[10].1);
    assert_eq!(
        (
            call.p1,
            call.p2_byte_60_bit0,
            r.code,
            r.consult.as_ref().unwrap().args.edx
        ),
        (-1, true, 0x88, 0xf)
    );
    // Q12：门 param_2=unit≠0 ⇒ 走查体被咨询（ECX=unit）=1 ∧ n(旗)&0x400000==0 → 0xcd。
    let (call, r) = gate_of(&vectors[11].1);
    assert_eq!(
        (call.p2, call.p3, call.p4, r.code, r.consulted_470a60),
        (UNIT, P1, 0x2222, 0xcd, true)
    );
    // Q9：类型非单位 → 门 p1=-1、p2=0。
    let (call, r) = gate_of(&vectors[8].1);
    assert_eq!(
        (call.p1, call.p2, r.consult.is_none(), r.consulted_470a60),
        (-1, 0, true, false)
    );
    // unit 引用获取路径的返回码与引用计数终值（Q3 3→INC→DEC=3 不释放；
    // Q4 0→INC→DEC=0 归零释放——6f1b9690 转录形）。
    let q3 = attack_query(&vectors[2].1.query_inputs());
    let q4 = attack_query(&vectors[3].1.query_inputs());
    assert_eq!(
        (
            q3.code,
            q3.unit_refcount,
            q3.ops.contains(&AttackQueryOp::UnitRefRelease)
        ),
        (0xaa, 3, false)
    );
    assert_eq!(
        (
            q4.code,
            q4.unit_refcount,
            q4.ops.contains(&AttackQueryOp::UnitRefRelease)
        ),
        (0xa9, 0, true)
    );
}

/// oracle `query_specs` 镜像（逐字段同抽取序）。
fn query_specs(n: usize, seed: u32) -> Vec<Unit> {
    const LETTER_POOL: [u32; 4] = [b'A' as u32, b'Z' as u32, b'[' as u32, b'0' as u32];
    let mut rng = Lcg(seed);
    (0..n)
        .map(|_| {
            let flags = rng.next() & 0xffff_fffe;
            let unit_20 = rng.rb();
            let type_id = UNIT_TYPE_POOL[rng.r(3) as usize];
            let type_const = if rng.rb() != 0 {
                UNIT_CLASS_TYPE_ID
            } else {
                0x3333_3333
            };
            let p1 = if rng.rb() != 0 { P1 } else { 0 };
            let p1_20 = rng.rb();
            let unit_60_bit0 = rng.rb();
            let walk = rng.rb() as i32;
            let get_or_add = if rng.rb() != 0 { GET_OR_ADD } else { 0 };
            let rec_check = rng.rb() as i32;
            let unit_is_cunit = rng.rb() != 0;
            let unit_refcount = 1 + rng.rb();
            let unit_5c_bit4 = rng.rb() == 1;
            let f30 = (LETTER_POOL[rng.r(4) as usize] << 24) | (rng.next() & 0x00ff_ffff);
            let c248 = rng.r(256);
            let c24c = rng.next() & 0x07ff_fffe;
            let byte_08 = (rng.rb() * 8) as u8;
            let f5c = rng.rb() * 0x100;
            let u_vt_ec = rng.next() & 0xffff;
            let vt_114 = rng.next() & 0x03ff_fffe;
            let vt_13c = (rng.rb() * 7) as i32;
            let p2 = rng.next() & 0xffff;
            let p1_vt_ec = rng.next() & 0xffff;
            let check_a = rng.rb() as i32;
            let check_b = rng.rb() as i32;
            Unit {
                flags,
                unit_20: unit_20 as u8,
                type_id,
                type_const,
                p1,
                p1_20: p1_20 as u8,
                unit_60_bit0: unit_60_bit0 as u8,
                walk,
                get_or_add,
                rec_check,
                unit_is_cunit,
                unit_refcount,
                unit_5c_bit4,
                f30,
                c248,
                c24c,
                byte_08,
                f5c,
                u_vt_ec,
                vt_114,
                vt_13c,
                p2,
                p1_vt_ec,
                check_a,
                check_b,
                ..Unit::default()
            }
        })
        .collect()
}

#[test]
fn r30_h_query_cross_check() {
    // 随机 4096（LCG 种子 20261129）。
    let mut h = Fnv::new();
    let mut hist = BTreeMap::new();
    let mut words = 0usize;
    for u in query_specs(4096, 20_261_129) {
        let inputs = u.query_inputs();
        let report = attack_query(&inputs);
        *hist.entry(report.code as u32).or_insert(0u32) += 1;
        let ws = query_words(&inputs, &report);
        words += ws.len();
        h.words(&ws);
    }
    assert_eq!(words, 69484);
    assert_eq!(hist.into_iter().collect::<Vec<_>>(), QUERY_HIST.to_vec());
    assert_eq!(h.0, 0x3ec9_b03b);
}

// ── I. 薄壳 FUN_6f68acb0 ── raw …e0257n… #2（oracle I 段）────────────────

/// oracle I 段三条定向向量（H1..H3）：(名称, `[ctx+4]`, `[ctx+0xc]`, Unit)。
fn shell_vectors() -> Vec<(&'static str, u32, u32, Unit)> {
    vec![
        (
            "H1 [ctx+4] 低字节 &0x1e≠0→p1=效果面",
            0x5590_0006,
            0xec9,
            Unit {
                flags: 6,
                p1: P1,
                p1_vt_ec: 0xec1,
                p2: 0x2222,
                ..Unit::default()
            },
        ),
        (
            "H2 低字节 &0x1e==0→p1=-1（咨询不调）",
            0x5590_0100,
            0xec9,
            Unit {
                flags: 0x800,
                p1: P1,
                p1_vt_ec: 0xec1,
                p2: 0x2222,
                ..Unit::default()
            },
        ),
        (
            "H3 param_1=0",
            0x5590_0006,
            0xec9,
            Unit {
                flags: 6,
                p1: 0,
                p2: 0x2222,
                ..Unit::default()
            },
        ),
    ]
}

#[test]
fn r30_i_shell_vectors() {
    for (i, (name, ctx_mask, ctx_face, u)) in shell_vectors().into_iter().enumerate() {
        let r = snapshot_gate(&u.shell_inputs(ctx_mask, ctx_face));
        assert_eq!(shell_words(&r), SHELL_H_WORDS[i], "{name}");
    }
    // 结构：门 (ECX=[ctx+4], EDX=透传, p1, p2=0, p3=param_1, p4=param_2)。
    let vectors = shell_vectors();
    let r = snapshot_gate(&vectors[0].3.shell_inputs(vectors[0].1, vectors[0].2));
    assert_eq!(
        (r.code, r.p1_is_face, r.call),
        (
            0,
            true,
            HostGateCall {
                mask: 0x5590_0006,
                flags: 6,
                p1: 0xec9,
                p2: 0,
                p3: P1,
                p4: 0x2222,
                p2_byte_60_bit0: false
            }
        )
    );
    let r = snapshot_gate(&vectors[1].3.shell_inputs(vectors[1].1, vectors[1].2));
    assert_eq!(
        (
            r.code,
            r.p1_is_face,
            r.call.p1,
            r.result.low_enum,
            r.result.consult.is_none()
        ),
        (
            0x91,
            false,
            -1,
            Some(GateLowEnumArgs {
                ecx: 0x5590_0100,
                edx: 0xfdd1_f80e
            }),
            true
        )
    );
}

/// oracle `shell_specs` 镜像：(Unit, `[ctx+4]`, `[ctx+0xc]`)。
fn shell_specs(n: usize, seed: u32) -> Vec<(Unit, u32, u32)> {
    let mut rng = Lcg(seed);
    (0..n)
        .map(|_| {
            let ctx_mask = (rng.next() & 0x00ff_fffe) | 0x5590_0000;
            let ctx_face = rng.next() & 0xffff;
            let flags = rng.next() & 0xffff_fffe;
            let p1 = if rng.rb() != 0 { P1 } else { 0 };
            let p2 = rng.next() & 0xffff;
            let p1_vt_ec = rng.next() & 0xffff;
            let check_a = rng.rb() as i32;
            let check_b = rng.rb() as i32;
            (
                Unit {
                    flags,
                    p1,
                    p2,
                    p1_vt_ec,
                    check_a,
                    check_b,
                    ..Unit::default()
                },
                ctx_mask,
                ctx_face,
            )
        })
        .collect()
}

#[test]
fn r30_i_shell_cross_check() {
    // 随机 2048（LCG 种子 20261130）。
    let mut h = Fnv::new();
    let mut hist = BTreeMap::new();
    let mut words = 0usize;
    for (u, ctx_mask, ctx_face) in shell_specs(2048, 20_261_130) {
        let r = snapshot_gate(&u.shell_inputs(ctx_mask, ctx_face));
        *hist.entry(r.code as u32).or_insert(0u32) += 1;
        let ws = shell_words(&r);
        words += ws.len();
        h.words(&ws);
    }
    assert_eq!(words, 28600);
    assert_eq!(hist.into_iter().collect::<Vec<_>>(), SHELL_HIST.to_vec());
    assert_eq!(h.0, 0x98da_0c51);
}
