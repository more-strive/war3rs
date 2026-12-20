//! JASS 通知链转发垫族转录模型验收向量（E-0291 取证注记四十九＋四十三/四十五/
//! 四十六；audio 台账轮 112·AUDIO-FWDPAD-W 2026-12-20·tr-audio 可写刀⑥消费落码）。
//!
//! 证据契约（在档，零新取证——消费窗零 REA job）：
//! - 权威面＝`docs/evidence/e0291.md` 取证注记四十九（五站宿主归容＋第五宿主
//!   own-body 22 条 SEQ＋装配形对拍＋caller 谱·轮 109）、注记四十六（转发垫
//!   own-body 新钉＋尾调靶 22 条 SEQ＋族形 census·轮 108）、注记四十三（通知链
//!   三体＋shell＋全链机械模型·轮 106）、注记四十五（孪生体＋跳表六路·轮 107）。
//! - 既档 join＝e0250 增补十八③（垫＝mgr+0x254 回调分发体）/e0278 C-B30/C-B34/
//!   G5/:299（双掩码对空哨兵）/e0231:1288（slot17=0x6f0f3350）/e0211:972
//!   （+0x254=0x6f0307e0 运行期直证）/e0269:65（RNG 单例=*0x6fbc5fb0）。
//! - 摘要检查计数：`evidence/summaries/e0291-fwdpad-ev.txt` 60/60（sha256
//!   `27705ee8ca483fc991edb9eef095286dd898e784d187a38508f5f2a0e2b062b6`）；
//!   `e0291-notifchain3-ev.txt` 52/52／`e0291-notifchain2-ev.txt` 113/113／
//!   `e0291-notifchain-ev.txt` 124/124。
//! - 模型来源＝在库探针 PIN 机械引用（`evidence/parsers/probe_audio_fwdpad_ev.py`
//!   SEQPIN/FAMSHAPES/FAMPUSHES/MASKED/CALLERHOSTS/PADPIN＋notifchain 系 PIN）：
//!   模型逐句转录、钉值机械引用，期望值绝不取自本实现输出（测试内期望表逐条自
//!   注记/探针/摘要原文转抄）。
//! - 下游派发行为 UNPROVEN＝事件承载（[`war3::audio::notif_fwdpad::FwdpadEvent`]）；
//!   族常量 {2,0,3,1} 与反转形业务语义不猜。
//!
//! 验收向量：V0 体锚钉表（五族体＋垫＋上游链五体）；V1 垫转发形（空槽直回/
//! 派发转发三参位）；V2 第五件 22 步模板（装配反转＋SEQPIN 全 22 条对拍）；V3
//! 四件常量矩阵＋push 序对拍；V4 哨兵/域装载矩阵＋零引用件；V5 站链复读；V6
//! 摘要哈希门＋计数行。`--nocapture` 输出 `FWD-PAD` 行。

use std::path::Path;

mod common;

use war3::audio::notif_fwdpad::{
    family_dispatch, fwd_pad, pair_or_sentinel, ChainSite, FamilyPin, FwdpadEvent, FwdpadHooks,
    PadOutcome, PairRef, SeqRow, CHAIN_PINS, CHAIN_SITES, FAMILY_PINS, FIFTH_BODY_SEQ,
    FN_CHAIN_INSTANCE_WALK, FN_CHAIN_SEG_DELETE, FN_CHAIN_TYPE_DATA, FN_FAM_CONST0, FN_FAM_CONST1,
    FN_FAM_CONST2, FN_FAM_CONST3, FN_FAM_INVERTED, FN_FWD_PAD, FN_HOST_23B0, FN_SHELL,
    FN_SLOT17_WRAPPER, FN_TWIN, IAT_MEMMOVE, MGR_DISPATCH_ARCHIVED, MGR_DISPATCH_OFF, MGR_PTR_SLOT,
    PAD_PIN, ST_C_TO_SHELL, ST_HOST23B0_TO_F4, ST_SHELL_E9, ST_SLOT17_TO_F1, ST_TWIN_TO_F3,
};

/// 仓库根（测试读摘要钉值用；同 `audio_silence_band_e0279_r82` 形）。
fn repo_root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// 装配 hooks（mgr/槽读/实例域读注入＋事件记录）。
struct Rig {
    mgr: u32,
    slot: u32,
    fields: Option<(u32, u32)>,
    slot_reads: Vec<u32>,
    inst_reads: Vec<(u32, u32)>,
    events: Vec<FwdpadEvent>,
}

impl Rig {
    fn new(mgr: u32, slot: u32, fields: Option<(u32, u32)>) -> Self {
        Self {
            mgr,
            slot,
            fields,
            slot_reads: Vec::new(),
            inst_reads: Vec::new(),
            events: Vec::new(),
        }
    }
}

/// 在调用方作用域展开 FwdpadHooks（闭包局部活期＝调用方作用域；edition 2021
/// 逐字段精确捕获 disjoint 面·同 `audio_music_cascade_e0291` make_hooks 形）。
macro_rules! make_hooks {
    ($rig:expr, $name:ident) => {
        let slot = $rig.slot;
        let fields = $rig.fields;
        let mut slot_reader = |mgr: u32| {
            $rig.slot_reads.push(mgr);
            slot
        };
        let mut inst_reader = |inst: u32, off: u32| {
            $rig.inst_reads.push((inst, off));
            fields
                .map(|f| if off == 0x14 { f.0 } else { f.1 })
                .unwrap_or(0)
        };
        let mut $name = FwdpadHooks {
            mgr: $rig.mgr,
            slot_reader: &mut slot_reader,
            inst_reader: &mut inst_reader,
            events: &mut $rig.events,
        };
    };
}

/// V0 期望表（注记四十九 S1/S2/S4＋注记四十六 S4＋轮 106/107 PIN 原文转抄）。
const EXP_FAMILY: [(
    &str,
    u32,
    u32,
    u32,
    &str,
    u32,
    u32,
    bool,
    u32,
    bool,
    &str,
    &str,
); 5] = [
    (
        "fam_const2",
        0x6f0f3470,
        71,
        22,
        "ret_cc9",
        9,
        2,
        false,
        0x6f0f34ac,
        false,
        "d20ead29625d4109c2742f8f1d0b10b0b8cb34f593482185d332906cf8cbb588",
        "8b3593ce15ea8014ef4d40cf1624f4ef3df997fa6684921819b1c8e43a41b967",
    ),
    (
        "fam_const0",
        0x6f0f34c0,
        71,
        22,
        "ret_cc9",
        9,
        0,
        false,
        0x6f0f34fc,
        true,
        "121bc6b11f30c81bd121cab5281bfedfcc1452cc2f0ba357e983936c8364b923",
        "39a2c70e7668c6055394d710f5d52d551ecf70c14c0c639942ba0dde0506dd2c",
    ),
    (
        "fam_const3",
        0x6f0f3510,
        71,
        22,
        "ret_cc9",
        9,
        3,
        false,
        0x6f0f354c,
        false,
        "7e3124b64801d949da66423f644e91a5dc44510754224bb0e752eb1e99e1e75c",
        "9f4b288d7ec0bd46942e924f004c99318f4dea114a9aa98b3da7ddcf33a7cbaa",
    ),
    (
        "fam_const1",
        0x6f0f3560,
        71,
        22,
        "ret_cc9",
        9,
        1,
        false,
        0x6f0f359c,
        false,
        "d05bb2fd2bbfffda75a0426d94c1556fecd88abb989f97f50b985218a016dc88",
        "d685616e80b3943b371eb156008e94c0a2373d68505058ba46ede13308a96a37",
    ),
    (
        "fam_inverted",
        0x6f10ab20,
        71,
        22,
        "ret_cc9",
        12,
        0,
        true,
        0x6f10ab5c,
        true,
        "b007ddf7469cb201dc997e36197a8134ba35191462038a7f70626bb7d0b8e68f",
        "b7eed30445cb7308a6a0a1342f9d134ccdc62945241c985c90eaa2c348269039",
    ),
];

/// V0 上游链期望表（轮 106/107 摘要 PIN 原文转抄）。
const EXP_CHAIN: [(&str, u32, u32, u32, &str, u32); 5] = [
    ("chain_type_data", 0x6f038a60, 109, 47, "ret_cc3", 1),
    ("chain_seg_delete", 0x6f035cc0, 91, 42, "ret_cc5", 4),
    ("chain_instance_walk", 0x6f0f3320, 41, 22, "ret_cc7", 4),
    ("shell_subtree_bias", 0x6f0f3300, 28, 11, "ret_cc4", 8),
    ("twin_version_walk", 0x6f0f3220, 192, 73, "ret_true_pad", 12),
];

/// V3 五体 push 序期望表（probe FAMPUSHES 原文转抄·[(站,操作数);4] 含 prologue）。
const EXP_PUSHES: [(&str, [(u32, &str); 4]); 5] = [
    (
        "fam_const2",
        [
            (0x6f0f3470, "ebp"),
            (0x6f0f3496, "dword ptr [ebp + 8]"),
            (0x6f0f34a2, "eax"),
            (0x6f0f34a3, "2"),
        ],
    ),
    (
        "fam_const0",
        [
            (0x6f0f34c0, "ebp"),
            (0x6f0f34e6, "dword ptr [ebp + 8]"),
            (0x6f0f34f2, "eax"),
            (0x6f0f34f3, "0"),
        ],
    ),
    (
        "fam_const3",
        [
            (0x6f0f3510, "ebp"),
            (0x6f0f3536, "dword ptr [ebp + 8]"),
            (0x6f0f3542, "eax"),
            (0x6f0f3543, "3"),
        ],
    ),
    (
        "fam_const1",
        [
            (0x6f0f3560, "ebp"),
            (0x6f0f3586, "dword ptr [ebp + 8]"),
            (0x6f0f3592, "eax"),
            (0x6f0f3593, "1"),
        ],
    ),
    (
        "fam_inverted",
        [
            (0x6f10ab20, "ebp"),
            (0x6f10ab4f, "0"),
            (0x6f10ab51, "eax"),
            (0x6f10ab52, "dword ptr [ebp + 8]"),
        ],
    ),
];

/// V2 第五体 SEQ 期望表（probe SEQPIN/摘要 S3 原文转抄）。
const EXP_FIFTH_SEQ: [SeqRow; 22] = [
    ("6f10ab20", "55", "push", "ebp"),
    ("6f10ab21", "8bec", "mov", "ebp, esp"),
    ("6f10ab23", "83ec0c", "sub", "esp, 0xc"),
    ("6f10ab26", "85c9", "test", "ecx, ecx"),
    ("6f10ab28", "740e", "je", "0x6f10ab38"),
    ("6f10ab2a", "8b4114", "mov", "eax, dword ptr [ecx + 0x14]"),
    ("6f10ab2d", "8945f4", "mov", "dword ptr [ebp - 0xc], eax"),
    ("6f10ab30", "8b4118", "mov", "eax, dword ptr [ecx + 0x18]"),
    ("6f10ab33", "8945f8", "mov", "dword ptr [ebp - 8], eax"),
    ("6f10ab36", "eb0e", "jmp", "0x6f10ab46"),
    (
        "6f10ab38",
        "c745f8ffffffff",
        "mov",
        "dword ptr [ebp - 8], 0xffffffff",
    ),
    (
        "6f10ab3f",
        "c745f4ffffffff",
        "mov",
        "dword ptr [ebp - 0xc], 0xffffffff",
    ),
    (
        "6f10ab46",
        "8b0db05fbc6f",
        "mov",
        "ecx, dword ptr [0x6fbc5fb0]",
    ),
    ("6f10ab4c", "8d45f4", "lea", "eax, [ebp - 0xc]"),
    ("6f10ab4f", "6a00", "push", "0"),
    ("6f10ab51", "50", "push", "eax"),
    ("6f10ab52", "ff7508", "push", "dword ptr [ebp + 8]"),
    (
        "6f10ab55",
        "c745fc00000000",
        "mov",
        "dword ptr [ebp - 4], 0",
    ),
    ("6f10ab5c", "e81fd4ffff", "call", "0x6f107f80"),
    ("6f10ab61", "8be5", "mov", "esp, ebp"),
    ("6f10ab63", "5d", "pop", "ebp"),
    ("6f10ab64", "c20400", "ret", "4"),
];

fn pin_by_name(name: &str) -> &'static FamilyPin {
    FAMILY_PINS
        .iter()
        .find(|p| p.name == name)
        .unwrap_or_else(|| panic!("FWD-PAD V0 [pin lookup]: missing {}", name))
}

/// V0 体锚钉表（五族体＋垫＋上游链五体·逐行逐字段）。
#[test]
fn v0_body_pins() {
    assert_eq!(
        FAMILY_PINS.len(),
        EXP_FAMILY.len(),
        "FWD-PAD V0 [0x6f0f3470 带]: family row count"
    );
    for (exp, pin) in EXP_FAMILY.iter().zip(FAMILY_PINS.iter()) {
        let got = (
            pin.name,
            pin.start,
            pin.size,
            pin.count,
            pin.kind,
            pin.pre_cc,
            pin.const_val,
            pin.inverted,
            pin.call_site,
            pin.static_zero_ref,
            pin.sha256,
            pin.masked_sha256,
        );
        assert_eq!(&got, exp, "FWD-PAD V0 [{}]: family pin row", exp.0);
    }
    // 垫钉（注记四十六 S4 新钉·注记四十九 S5 live join·probe PADPIN 转抄）
    assert_eq!(
        (
            PAD_PIN.start,
            PAD_PIN.iend,
            PAD_PIN.size,
            PAD_PIN.count,
            PAD_PIN.kind,
            PAD_PIN.pre_cc
        ),
        (0x6f107f80, 0x6f107f9c, 28, 11, "ret_cc4", 8),
        "FWD-PAD V0 [0x6f107f80]: pad extent pin"
    );
    assert_eq!(
        PAD_PIN.sha256, "cf22871e256317d255ed9b8ba7f5ee34c54860f5f16a436580390ecee7d45478",
        "FWD-PAD V0 [0x6f107f80]: pad sha256"
    );
    assert_eq!(FN_FWD_PAD, PAD_PIN.start, "FWD-PAD V0 [pad]: FN const join");
    // 上游链五体（轮 106/107 PIN 复读）
    assert_eq!(
        CHAIN_PINS.len(),
        EXP_CHAIN.len(),
        "FWD-PAD V0 [chain]: chain row count"
    );
    for (exp, pin) in EXP_CHAIN.iter().zip(CHAIN_PINS.iter()) {
        let got = (
            pin.name, pin.start, pin.size, pin.count, pin.kind, pin.pre_cc,
        );
        assert_eq!(&got, exp, "FWD-PAD V0 [{}]: chain pin row", exp.0);
    }
    // masked 五 distinct（注记四十九 S4 机读＝装配形差异）
    let mut masked: Vec<&str> = FAMILY_PINS.iter().map(|p| p.masked_sha256).collect();
    masked.sort_unstable();
    let n = masked.len();
    masked.dedup();
    assert_eq!(masked.len(), n, "FWD-PAD V0 [masked]: five distinct forms");
    println!("FWD-PAD V0 ok: 5 family + pad + 5 chain pins");
}

/// V1 垫转发形：空槽直回（零事件）／非空派发（ecx=a1·edx=&pair·栈参=a3 三参位
/// 机读序；靶＝注入槽值）。
#[test]
fn v1_pad_forward_form() {
    // 空槽：test/je→ret 0xc 直回（零派发零事件）
    let mut rig = Rig::new(MGR_PTR_SLOT, 0, Some((0x11, 0x22)));
    make_hooks!(rig, h);
    let out = fwd_pad(2, PairRef(0x11, 0x22), 0x33, &mut h);
    assert_eq!(
        out,
        PadOutcome::EmptySlot,
        "FWD-PAD V1 [empty slot]: outcome"
    );
    assert!(
        rig.events.is_empty(),
        "FWD-PAD V1 [empty slot]: zero events"
    );
    assert_eq!(
        rig.slot_reads,
        vec![MGR_PTR_SLOT],
        "FWD-PAD V1 [empty]: slot read once"
    );
    // 非空：call eax 转发（既档直证值注入＝e0211:972）
    let mut rig = Rig::new(MGR_PTR_SLOT, MGR_DISPATCH_ARCHIVED, Some((0x11, 0x22)));
    make_hooks!(rig, h);
    let out = fwd_pad(2, PairRef(0x11, 0x22), 0x33, &mut h);
    assert_eq!(
        out,
        PadOutcome::Dispatched,
        "FWD-PAD V1 [dispatch]: outcome"
    );
    assert_eq!(
        rig.events,
        vec![FwdpadEvent::Dispatch {
            target: MGR_DISPATCH_ARCHIVED,
            ecx: 2,
            pair: PairRef(0x11, 0x22),
            stack_arg: 0x33,
        }],
        "FWD-PAD V1 [0x6f0307e0]: dispatch event fields (ecx/edx/栈参 位形)"
    );
    assert_eq!(
        MGR_DISPATCH_OFF, 0x254,
        "FWD-PAD V1 [mgr+0x254]: slot offset pin"
    );
    println!("FWD-PAD V1 ok: empty→ret0xc / dispatch(ecx,edx=pair,stack)");
}

/// V2 第五件 22 步模板（装配反转）：域装载→(ecx=尾调实参·edx=&对·栈参=0)；
/// 哨兵实例→(−1,−1) 对仍转发；模块 SEQ 表与摘要 S3 全 22 条逐位恒等。
#[test]
fn v2_fifth_inverted_template() {
    // 模块 SEQ 表＝摘要 S3 原文转抄（22 行逐位）
    assert_eq!(
        FIFTH_BODY_SEQ, EXP_FIFTH_SEQ,
        "FWD-PAD V2 [SEQPIN]: 22 rows equality"
    );
    assert_eq!(
        FIFTH_BODY_SEQ.len(),
        22,
        "FWD-PAD V2 [0x6f10ab20]: count 22"
    );
    // 域装载支：instance=0x8123 → (+0x14,+0x18)=(0x111,0x222)
    let pin = pin_by_name("fam_inverted");
    let mut rig = Rig::new(MGR_PTR_SLOT, MGR_DISPATCH_ARCHIVED, Some((0x111, 0x222)));
    make_hooks!(rig, h);
    let out = family_dispatch(0x8123, 0x44, pin, &mut h);
    assert_eq!(
        out,
        PadOutcome::Dispatched,
        "FWD-PAD V2 [5th loaded]: outcome"
    );
    assert_eq!(
        rig.events,
        vec![FwdpadEvent::Dispatch {
            target: MGR_DISPATCH_ARCHIVED,
            ecx: 0x44, // 尾调实参落转发 ecx 位（装配反转）
            pair: PairRef(0x111, 0x222),
            stack_arg: 0, // 常量 0 落转发 stack 位
        }],
        "FWD-PAD V2 [5th loaded]: inverted dispatch (ecx=arg, stack=0)"
    );
    assert_eq!(
        rig.inst_reads,
        vec![(0x8123, 0x14), (0x8123, 0x18)],
        "FWD-PAD V2 [5th loaded]: field loads (+0x14,+0x18) in SEQ order"
    );
    // 哨兵支：instance=0 → 双 −1 对仍转发（SEQ i10/i11→jmp 合流→call 垫）
    let mut rig = Rig::new(MGR_PTR_SLOT, MGR_DISPATCH_ARCHIVED, None);
    make_hooks!(rig, h);
    let out = family_dispatch(0, 0x44, pin, &mut h);
    assert_eq!(
        out,
        PadOutcome::Dispatched,
        "FWD-PAD V2 [5th sentinel]: outcome"
    );
    assert_eq!(
        rig.events,
        vec![FwdpadEvent::Dispatch {
            target: MGR_DISPATCH_ARCHIVED,
            ecx: 0x44,
            pair: PairRef(-1, -1),
            stack_arg: 0,
        }],
        "FWD-PAD V2 [5th sentinel]: (-1,-1) pair forwarded (e0278:299 join)"
    );
    assert!(
        rig.inst_reads.is_empty(),
        "FWD-PAD V2 [sentinel]: zero field loads"
    );
    println!("FWD-PAD V2 ok: 22-row SEQ + inverted dispatch matrix");
}

/// V3 四件常量矩阵：const {2,0,3,1}→(ecx=const·edx=&对·栈参=尾调实参)；push 序
/// 期望表（probe FAMPUSHES 转抄）与族钉 const/inverted/call_site 机读互证。
#[test]
fn v3_four_member_const_matrix() {
    for (name, pushes) in EXP_PUSHES.iter() {
        let pin = pin_by_name(name);
        // push 序与族钉装配形互证（四件尾 push＝常量／第五件尾 push=实参）
        let last = pushes[3].1;
        let first_arg = pushes[1].1;
        if pin.inverted {
            assert_eq!(
                last, "dword ptr [ebp + 8]",
                "FWD-PAD V3 [{}]: inverted last push=arg",
                name
            );
            assert_eq!(
                first_arg, "0",
                "FWD-PAD V3 [{}]: inverted first push=0",
                name
            );
        } else {
            assert_eq!(
                last,
                format!("{}", pin.const_val),
                "FWD-PAD V3 [{}]: const push literal",
                name
            );
            assert_eq!(
                first_arg, "dword ptr [ebp + 8]",
                "FWD-PAD V3 [{}]: arg push first",
                name
            );
            assert_eq!(
                pushes[2].1, "eax",
                "FWD-PAD V3 [{}]: &pair push middle",
                name
            );
        }
        // 行为矩阵：域装载支
        let mut rig = Rig::new(MGR_PTR_SLOT, MGR_DISPATCH_ARCHIVED, Some((0xaaa, 0xbbb)));
        make_hooks!(rig, h);
        let out = family_dispatch(0x9001, 0x77, pin, &mut h);
        assert_eq!(
            out,
            PadOutcome::Dispatched,
            "FWD-PAD V3 [{}]: outcome",
            name
        );
        let (ecx, stack) = if pin.inverted {
            (0x77, 0)
        } else {
            (pin.const_val, 0x77)
        };
        assert_eq!(
            rig.events,
            vec![FwdpadEvent::Dispatch {
                target: MGR_DISPATCH_ARCHIVED,
                ecx,
                pair: PairRef(0xaaa, 0xbbb),
                stack_arg: stack,
            }],
            "FWD-PAD V3 [{}]: dispatch (ecx=const, stack=arg)",
            name
        );
        // 哨兵支
        let mut rig = Rig::new(MGR_PTR_SLOT, MGR_DISPATCH_ARCHIVED, None);
        make_hooks!(rig, h);
        family_dispatch(0, 0x77, pin, &mut h);
        assert_eq!(
            rig.events,
            vec![FwdpadEvent::Dispatch {
                target: MGR_DISPATCH_ARCHIVED,
                ecx,
                pair: PairRef(-1, -1),
                stack_arg: stack,
            }],
            "FWD-PAD V3 [{}]: sentinel dispatch",
            name
        );
    }
    println!("FWD-PAD V3 ok: 4-member const matrix + push-order cross-check");
}

/// V4 哨兵/域装载原语＋零引用件＋装配常量语义不猜面（族常量与反转形由机读行
/// 承载·模型不引入业务解释）。
#[test]
fn v4_sentinel_primitive_and_zero_ref() {
    assert_eq!(
        pair_or_sentinel(None),
        PairRef(-1, -1),
        "FWD-PAD V4 [sentinel]: (-1,-1)"
    );
    assert_eq!(
        pair_or_sentinel(Some((u32::MAX, u32::MAX))),
        PairRef(-1, -1),
        "FWD-PAD V4 [sentinel]: u32 0xffffffff == -1 form"
    );
    assert_eq!(
        pair_or_sentinel(Some((7, 9))),
        PairRef(7, 9),
        "FWD-PAD V4 [loaded]: value order (first,second)"
    );
    // 零引用件（注记四十九 S4b：0x6f0f34c0/0x6f10ab20 三通道全零）
    assert_eq!(
        FN_FAM_CONST0, 0x6f0f34c0,
        "FWD-PAD V4 [0x6f0f34c0]: zero-ref anchor"
    );
    assert_eq!(
        FN_FAM_INVERTED, 0x6f10ab20,
        "FWD-PAD V4 [0x6f10ab20]: inverted anchor"
    );
    let zero: Vec<&str> = FAMILY_PINS
        .iter()
        .filter(|p| p.static_zero_ref)
        .map(|p| p.name)
        .collect();
    assert_eq!(
        zero,
        vec!["fam_const0", "fam_inverted"],
        "FWD-PAD V4 [zero-ref]: two members"
    );
    // 零引用件运行期注册通道未证＝事件承载照常（模型不区分引用通道·不猜）
    let pin = pin_by_name("fam_const0");
    let mut rig = Rig::new(MGR_PTR_SLOT, MGR_DISPATCH_ARCHIVED, None);
    make_hooks!(rig, h);
    assert_eq!(
        family_dispatch(0, 0, pin, &mut h),
        PadOutcome::Dispatched,
        "FWD-PAD V4 [zero-ref member]: dispatch still modeled"
    );
    println!("FWD-PAD V4 ok: sentinel primitive + zero-ref registration");
}

/// V5 站链复读：C→shell→孪生→族体三→垫／slot17 包装→族体一／宿主 23b0→族体四；
/// 上游链 PIN 行＋IAT/站常量。
#[test]
fn v5_chain_sites_restated() {
    let exp_sites: [(&str, u32, u32); 5] = [
        ("C 环站 E8", ST_C_TO_SHELL, FN_SHELL),
        ("shell E9 尾跳缝", ST_SHELL_E9, FN_TWIN),
        ("孪生尾调 E8", ST_TWIN_TO_F3, FN_FAM_CONST3),
        ("slot17 包装 E8", ST_SLOT17_TO_F1, FN_FAM_CONST2),
        ("宿主 23b0 E8", ST_HOST23B0_TO_F4, FN_FAM_CONST1),
    ];
    assert_eq!(
        CHAIN_SITES.len(),
        exp_sites.len(),
        "FWD-PAD V5 [sites]: row count"
    );
    for (i, (channel, site, target)) in exp_sites.iter().enumerate() {
        let got: &ChainSite = &CHAIN_SITES[i];
        assert_eq!(
            (got.channel, got.site, got.target),
            (*channel, *site, *target),
            "FWD-PAD V5 [sites#{}]: site row",
            i
        );
    }
    // 站址机读值（轮 106/107/108/注记四十九 站窗转抄）
    assert_eq!(
        ST_C_TO_SHELL, 0x6f0f3336,
        "FWD-PAD V5 [0x6f0f3336]: C→shell site"
    );
    assert_eq!(
        ST_SHELL_E9, 0x6f0f3313,
        "FWD-PAD V5 [0x6f0f3313]: shell E9 seam"
    );
    assert_eq!(
        ST_TWIN_TO_F3, 0x6f0f32d3,
        "FWD-PAD V5 [0x6f0f32d3]: twin tail-call site"
    );
    assert_eq!(
        ST_SLOT17_TO_F1, 0x6f0f337a,
        "FWD-PAD V5 [0x6f0f337a]: slot17 site"
    );
    assert_eq!(
        ST_HOST23B0_TO_F4, 0x6f0f23bf,
        "FWD-PAD V5 [0x6f0f23bf]: host site"
    );
    // 垫五站（注记四十九 S1 census·probe STATIONS 转抄）
    let exp_calls: [(u32, u32); 5] = [
        (0x6f0f34ac, 0x6f0f3470),
        (0x6f0f34fc, 0x6f0f34c0),
        (0x6f0f354c, 0x6f0f3510),
        (0x6f0f359c, 0x6f0f3560),
        (0x6f10ab5c, 0x6f10ab20),
    ];
    for (site, host) in exp_calls.iter() {
        let pin = FAMILY_PINS
            .iter()
            .find(|p| p.start == *host)
            .unwrap_or_else(|| panic!("FWD-PAD V5 [0x{:08x}]: host pin missing", host));
        assert_eq!(
            pin.call_site, *site,
            "FWD-PAD V5 [0x{:08x}]: call site",
            host
        );
    }
    // 上游链常量（轮 106/107 机锚）
    assert_eq!(
        FN_CHAIN_TYPE_DATA, 0x6f038a60,
        "FWD-PAD V5 [0x6f038a60]: chain A"
    );
    assert_eq!(
        FN_CHAIN_SEG_DELETE, 0x6f035cc0,
        "FWD-PAD V5 [0x6f035cc0]: chain B"
    );
    assert_eq!(
        FN_CHAIN_INSTANCE_WALK, 0x6f0f3320,
        "FWD-PAD V5 [0x6f0f3320]: chain C"
    );
    assert_eq!(
        IAT_MEMMOVE, 0x6f94e46c,
        "FWD-PAD V5 [0x6f94e46c]: memmove IAT"
    );
    assert_eq!(
        FN_SLOT17_WRAPPER, 0x6f0f3350,
        "FWD-PAD V5 [0x6f0f3350]: slot17 wrapper"
    );
    assert_eq!(
        FN_HOST_23B0, 0x6f0f23b0,
        "FWD-PAD V5 [0x6f0f23b0]: host (注记五十一承原样)"
    );
    assert_eq!(
        MGR_PTR_SLOT, 0x6fbc5fb0,
        "FWD-PAD V5 [0x6fbc5fb0]: mgr slot"
    );
    assert_eq!(
        MGR_DISPATCH_ARCHIVED, 0x6f0307e0,
        "FWD-PAD V5 [0x6f0307e0]: archived slot value"
    );
    println!("FWD-PAD V5 ok: chain restated (sites+pins+anchors)");
}

/// V6 摘要哈希门：`e0291-fwdpad-ev.txt` sha256 钉＋计数行（60/60）＋S3 标题行。
#[test]
fn v6_summary_hash_gate() {
    let path = repo_root()
        .join("evidence")
        .join("summaries")
        .join("e0291-fwdpad-ev.txt");
    let data = std::fs::read(&path)
        .unwrap_or_else(|e| panic!("FWD-PAD V6 [summary]: read {:?}: {}", path, e));
    let got = crate::common::sha256(&data);
    let want = "27705ee8ca483fc991edb9eef095286dd898e784d187a38508f5f2a0e2b062b6";
    assert_eq!(
        got.iter().map(|b| format!("{:02x}", b)).collect::<String>(),
        want,
        "FWD-PAD V6 [summary]: sha256 pin"
    );
    let text = String::from_utf8(data).expect("FWD-PAD V6 [summary]: utf-8");
    assert!(
        text.contains("TOTAL 60  PASS 60  FAIL 0"),
        "FWD-PAD V6 [summary]: total line 60/60"
    );
    assert!(
        text.contains("[S3] 第五宿主 0x6f10ab20 全 22 条逐句"),
        "FWD-PAD V6 [summary]: S3 header"
    );
    println!("FWD-PAD V6 ok: summary hash + count gate");
}
