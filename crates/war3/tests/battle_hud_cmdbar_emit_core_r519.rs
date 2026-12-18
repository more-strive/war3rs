//! 发射核 FUN_6f3dc4d0 逐站转录＋发射链接线核验（E-0264 增补十五②消费＝
//! battle 台账 R519；CMDBAR-CORE-W 2026-12-18；tr-battle 可写刀④收尾闭＝
//! R518 沿留①消费）。
//!
//! 证据契约（在库，零新取证——纯消费零 REA job）：`docs/evidence/e0264.md`
//! 增补十五②（449B/159 条·ret 0x38·vt+0xdc 两阶段·接受支 vt+0x180 十参＋
//! bit23 环旗对）＋ `evidence/parsers/probe_render_tail_ev.py` ②段站钉
//! （b_* 34 断言·153/153 PASS 双跑同哈希）＋ `docs/evidence/e0333.md`
//! 消费注记二十四（R518 沿留①移交）。产品承载＝`game_hud/cmdbar_emit_core.rs`
//! （转录＋ArmEmitWire 接线）＋ `game_hud/cmdbar_emit_chain.rs`（R518 五体）。
//!
//! 口径（R517 先例）：S0 摘要锚走 **HEAD blob 权威面**（既有摘要双跑同哈希
//! 不可变）；S1 常量钉；S2 臂→wire→转录全链（A/B 臂信封语境）；S3 字节门＝
//! Game.dll 在场且哈希过基线时实跑（缺席 skip-with-reason；站钉值＝机器读数，
//! 本窗零桥细读补钉 4 站与 probe 既钉 34 站交叉）；行为向量在模块内建测
//! （本套件 S2 复核接线层）。`--nocapture` 输出 `CMDBAR-CORE` 行。

mod common;

use std::path::Path;
use std::path::PathBuf;
use war3::game_hud::cmdbar_emit_chain as ec;
use war3::game_hud::cmdbar_emit_core as core;
use war3::pe::PeImage;

/// `Game.dll` 基线（e0264/e0333 目标行）。
pub const GAME_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

const SUM_TAIL: &str = "evidence/summaries/render-tail-ev-20261216.txt";
const SUM_TAIL_SHA: &str = "ddf2c6f28e6096faef7568148f8d36f44f5b26813ba9170ceac4e4b4f074ef76";
const SUM_EV9: &str = "evidence/summaries/cmdbar-applier-r474.txt";
const SUM_EV9_SHA: &str = "f5d3a9401a2020d16cbc5c3acb75c186b38d8e88cabd1e2b66f93288898e6964";

pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// 摘要 sha256 锚（**HEAD blob 权威面读**——盘面 skip-worktree 盲区·R467 先例）。
fn sha256_head(rel: &str) -> String {
    let out = std::process::Command::new("git")
        .args(["show", &format!("HEAD:{rel}")])
        .current_dir(repo_root())
        .output()
        .expect("git show HEAD（隔离树须有基线提交）");
    assert!(
        out.status.success(),
        "git show HEAD:{rel} 失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    hex(&common::sha256(&out.stdout))
}

fn summary_head(rel: &str, pin: &str) -> String {
    let got = sha256_head(rel);
    assert_eq!(got, pin, "{rel} sha256 ≠ 登记值（HEAD blob）");
    String::from_utf8(
        std::process::Command::new("git")
            .args(["show", &format!("HEAD:{rel}")])
            .current_dir(repo_root())
            .output()
            .expect("git show HEAD")
            .stdout,
    )
    .expect("utf8")
}

fn pin_line(src: &str, needle: &str) -> String {
    let hits: Vec<&str> = src.lines().filter(|l| l.contains(needle)).collect();
    assert_eq!(
        hits.len(),
        1,
        "摘要行不唯一或缺失：{needle} → {} 行",
        hits.len()
    );
    hits[0].to_string()
}

/// `Game.dll` 装载（缺席＝None；在场即核基线哈希）。
fn game_dll() -> Option<Vec<u8>> {
    let p = repo_root().join("testdata/WarcraftIIIFrozenThrone/Game.dll");
    let data = std::fs::read(p).ok()?;
    assert_eq!(
        hex(&common::sha256(&data)),
        GAME_SHA256,
        "Game.dll sha256 ≠ 基线"
    );
    Some(data)
}

fn img_of(data: &Vec<u8>) -> PeImage<'_> {
    PeImage::parse(data).expect("Game.dll PE 解析")
}

// ─────────────────────────
// S0 摘要锚（既有摘要·零新探针）
// ─────────────────────────

#[test]
fn s0_summary_anchors() {
    for (path, want) in [(SUM_TAIL, SUM_TAIL_SHA), (SUM_EV9, SUM_EV9_SHA)] {
        assert_eq!(sha256_head(path), want, "{path} sha 锚");
        eprintln!("CMDBAR-CORE S0 {path} sha ok");
    }
    let tail = summary_head(SUM_TAIL, SUM_TAIL_SHA);
    assert_eq!(
        pin_line(&tail, "PASS 306 / FAIL 0"),
        "PASS 306 / FAIL 0",
        "render-tail 摘要读数行"
    );
    assert_eq!(
        pin_line(&tail, "ALL CHECKS PASS"),
        "ALL CHECKS PASS",
        "render-tail 全绿行"
    );
    let ev9 = summary_head(SUM_EV9, SUM_EV9_SHA);
    assert!(
        pin_line(&ev9, "发射核 FUN_6f3dc4d0").contains("e0264"),
        "EV9 转发目标句（e0264 十五②既档 join＝R518 沿留①移交面）"
    );
}

// ─────────────────────────
// S1 常量钉（e0264②＋probe 站钉机器读数）
// ─────────────────────────

#[test]
fn s1_core_constants() {
    assert_eq!(core::EMIT_CORE_VA, 0x6f3dc_4d0, "发射核（单源 join 臂件）");
    assert_eq!(
        core::EMIT_CORE_VA,
        ec::EMIT_CORE_VA,
        "EMIT_CORE_VA 单源 join（cmdbar_emit_chain）"
    );
    assert_eq!(
        core::EMIT_CB,
        0x6f41_bf00,
        "发射回调（站 push·b_cb_imm 既钉）"
    );
    assert_eq!(
        core::SEH_WRAPPER,
        0x6f40_e800,
        "SEH 包装体（b_fail_cb 既钉）"
    );
    assert_eq!(core::BIT23_SET, 0x0080_0000, "bit23 置位（b_or_bit23）");
    assert_eq!(core::BIT23_CLEAR, 0xff7f_ffff, "bit23 清位（b_and_bit23）");
    assert_eq!(core::CALLEE_SEH_ATTACH_VA, 0x6f46_f330, "b_call_6f46f330");
    assert_eq!(
        core::CALLEE_PRE_PROPAGATE_VA,
        0x6f67_15a0,
        "b_call_6f6715a0"
    );
    assert_eq!(core::CALLEE_FLAG_WRAP_VA, 0x6f63_38e0, "b_call_6f6338e0");
    assert_eq!(core::CALLEE_ARG7_BRANCH_VA, 0x6f66_2cc0, "b_call_6f662cc0");
    assert_eq!(core::CALLEE_TAIL_VA, 0x6f63_3980, "b_call_6f633980");
    assert_eq!(
        core::TAIL_FALLBACK_ALT,
        0x20,
        "arg14==−1 兜底形（站 mov 0x20）"
    );
    assert_eq!(core::ENV_ONE_LITERAL, 1, "信封 p5 字面");
    assert_eq!(core::ENV_ZERO_LITERAL, 0, "信封 p9 字面");
    eprintln!("CMDBAR-CORE S1 constants ok");
}

// ─────────────────────────
// S2 臂→wire→转录全链（接线层）
// ─────────────────────────

#[test]
fn s2_wire_full_chain_arm_a_and_b() {
    use war3::game_hud::cmdbar_emit_chain::{
        ability_update_arm_a, ability_update_arm_b, ArmAInputs, ArmBInputs, ArmExit,
    };
    // 录谱环境（与模块内建测同形——独立构造复核接线层映射）。
    thread_local! {
        static DC: std::cell::RefCell<Vec<(u32, core::DcEnvelope)>> =
            const { std::cell::RefCell::new(Vec::new()) };
        static C180: std::cell::RefCell<Vec<(u32, core::Emit180)>> =
            const { std::cell::RefCell::new(Vec::new()) };
    }
    let vt = core::EmitVt {
        slot_ec: &|_| 0x5a5a,
        // 计数式：第一次发射返 0（拒→走比较/改写路）·之后返 1（过）——
        // A 臂 z 恒等＝安静返 0 形／B 臂 z 不等＝改写后第二信封过形。
        slot_dc: &|u, e| {
            let n = DC.with(|c| {
                c.borrow_mut().push((u, *e));
                c.borrow().len()
            });
            if n == 1 {
                0
            } else {
                1
            }
        },
        slot_180: &|u, e| {
            C180.with(|c| c.borrow_mut().push((u, *e)));
            0
        },
    };
    let callees = core::EmitCallees {
        seh_attach: &|_, _, _| {},
        pre_propagate: &|_: u32| {},
        flag_wrap: &|_: u32, _: i32, _: i32| {},
        arg7_branch: &|_: u32, _: u32| {},
        tail_call: &|_: u32| {},
        bit23_set: &|_: u32| {},
        bit23_clear: &|_: u32| {},
    };
    let wire = core::ArmEmitWire {
        pt_ptr: 0x30,
        pt_mem: (5.0, -7.5),
        vt: &vt,
        callees: &callees,
    };
    let call = |h: u32, d: u32, p: &[u32; 2], a: &[u32; 13]| wire.call(h, d, p, a);
    let pt_bits = [5.0f32.to_bits(), (-7.5f32).to_bits()];

    // A 臂：arg8=0（信封 arg7..8=0×2）→接受支主体跳（读法精化）仍返 1。
    let ia = ArmAInputs {
        candidate: 0x44,
        slot_host: 0x55,
        host_fallback: 0x99,
        gate_in: 0,
        host_pos: (5.0, -7.5),
        getter1: 0x44,
        getter2: 0x22,
        pred_of: &|v| if v == 0x22 { 2 } else { 7 },
        host_type: 2,
        terrain_height: 48.0,
        read_gate_ok: true,
        dirty: 0,
        area: 4.0,
    };
    let out_a = ability_update_arm_a(&ia, 0x30, &pt_bits, &ec::EmitCore { call: &call });
    // A 臂 arg5==arg6（高度同槽×2）→z 恒等→dc 返 0 即安静返 0（两阶段
    // 第二阶段 A 臂语境不可达·读法精化推论）＝AppliedZero 出口。
    assert_eq!(
        out_a.exit,
        ArmExit::AppliedZero,
        "A 臂 z 恒等＋dc 返零→安静返 0（0x4c 形）"
    );
    DC.with(|c| {
        let v = c.borrow();
        assert_eq!(v.len(), 1, "A 臂 vt+0xdc 恰 1 次（无第二阶段）");
        let e = &v[0].1;
        assert_eq!(e.pt_obj, 0x30, "arg1=wire.pt_ptr");
        assert_eq!(e.arg9_rewritten, 0x34, "arg9 改写=pt_ptr+4（精化）");
        assert_eq!(e.z, 48.0f32.to_bits(), "p4=arg5 高度位型");
        assert_eq!(e.locals.edx_in, 0x44, "A 臂 edx=candidate");
        assert_eq!(e.locals.vt_ec_ret, 0x5a5a, "locals+0x04=vt+0xec 返回");
        assert_eq!(e.locals.pz, 48.0f32.to_bits(), "locals.pz=arg5");
        assert_eq!(e.locals.flag, 1, "旗=arg7∨arg9=1（arg9=1）");
        assert_eq!(e.tail, 4, "A 臂 arg14=4 字面→兜底 4");
    });
    C180.with(|c| assert!(c.borrow().is_empty(), "安静返 0 无 vt+0x180"));

    // B 臂：arg8=1（信封 arg8=1）→接受支全形（vt+0x180 十参）。
    let ib = ArmBInputs {
        candidate: 0x2a,
        slot_host: 0x55,
        host_fallback: 0x99,
        gate_in: 0,
        id_slot_value: 0x2a,
        host_occupy: -1,
        terrain_height: 96.5,
        read_gate_ok: true,
        gate_b_ok: true,
        dirty: 0,
        area: 10.0,
        sel_slot_host: 0x55,
        sel_slot_fallback: 0x88,
        sel_host_type: 7,
        sel_cur: 3,
        sel_prev: 4,
        tail_residue: 0xbeef_cafe,
    };
    DC.with(|c| c.borrow_mut().clear());
    let out_b = ability_update_arm_b(&ib, 0x30, &pt_bits, &ec::EmitCore { call: &call });
    assert_eq!(out_b.exit, ArmExit::AppliedAccepted, "B 臂全链接受");
    DC.with(|c| {
        let v = c.borrow();
        // B 臂信封 arg5=高度/arg6=0→z 不等→改写→第二信封（两阶段）。
        assert_eq!(v.len(), 2, "B 臂 z 不等→vt+0xdc 两阶段（第二信封过）");
        let e1 = &v[0].1;
        assert_eq!(e1.z, 96.5f32.to_bits(), "第一信封 p4=arg5=高度");
        let e2 = &v[1].1;
        assert_eq!(e2.z, 0, "第二信封 p4=arg6=0（edx 覆写精化）");
        assert_eq!(e2.locals.pz, 0, "改写后 pz=arg6");
    });
    C180.with(|c| {
        let v = c.borrow();
        assert_eq!(v.len(), 1, "B 臂 arg8=1→vt+0x180 十参");
        let e = &v[0].1;
        assert_eq!(e.pt_obj, 0x30, "p1=arg1");
        assert_eq!(e.pt_obj_plus4, 0x34, "p2=arg1+4");
        assert_eq!(e.pz, 0, "p5=改写后 pz=arg6");
        assert_eq!(e.cb, core::EMIT_CB, "p6=cb");
        assert_eq!(e.arg13, ec::ARM_B_AREA_EXTRA, "p10=B 臂 arg13=−1 余量形");
    });
    eprintln!("CMDBAR-CORE S2 wire full chain ok");
}

// ─────────────────────────
// S3 Game.dll 字节门（在场即实跑·缺席 skip）
// ─────────────────────────

#[test]
fn s3_game_dll_byte_gates() {
    let Some(data) = game_dll() else {
        eprintln!("CMDBAR-CORE S3 SKIP：Game.dll 缺席（语料未挂载）");
        return;
    };
    let img = img_of(&data);
    let hx = |va: u32, n: usize| {
        let rva = img.va_to_rva(va).unwrap_or_else(|| panic!("va {va:#x}"));
        hex(img
            .read(rva, n)
            .unwrap_or_else(|| panic!("read rva {rva:#x}")))
    };

    // extent/终端（probe b_extent/b_ret38 既钉 join）。
    assert_eq!(hx(0x6f3dc_4d0, 3), "558bec", "核入口");
    assert_eq!(hx(0x6f3dc_68e, 3), "c23800", "核终端 ret 0x38");
    // 序言（probe b_prologue 既钉 16B）。
    assert_eq!(
        hx(0x6f3dc_4d0, 16),
        "558bec83ec2053568bf1c745ec000000",
        "核序言（push ebp..[ebp-0x14]=0）"
    );
    // 局部初始化/edx/虚通道（probe b_edx_local/b_vt_ec 既钉 join）。
    assert_eq!(hx(0x6f3dc_4f3, 3), "8955e0", "[ebp-0x20]=edx");
    assert_eq!(hx(0x6f3dc_4f6, 6), "ff90ec000000", "vt+0xEC");
    // 本窗补钉站（机器读数·零桥细读——首跑即验）：
    assert_eq!(
        hx(0x6f3dc_503, 3),
        "8b5518",
        "edx=arg5 载入（第一信封 p4 源）"
    );
    assert_eq!(hx(0x6f3dc_509, 3), "8955f0", "locals.pz 初始=arg5");
    assert_eq!(hx(0x6f3dc_571, 3), "894528", "arg9 栈参改写=arg1+4（精化）");
    assert_eq!(
        hx(0x6f3dc_592, 3),
        "8b551c",
        "edx=arg6 载入（第二信封 p4 源）"
    );
    assert_eq!(hx(0x6f3dc_614, 4), "837d2400", "arg8 接受支门（精化）");
    // 比较路由（probe b_cmp_block/b_cmp2_block/b_z_tail 既钉 join）。
    assert_eq!(
        hx(0x6f3dc_595, 13),
        "f30f10000f2e019ff6c4447a17",
        "x ucomiss+jp"
    );
    assert_eq!(
        hx(0x6f3dc_5a5, 15),
        "f30f1040040f2e41049ff6c4447a05",
        "y ucomiss+jp"
    );
    assert_eq!(
        hx(0x6f3dc_5b4, 5),
        "395518744d",
        "z＝arg5 vs arg6·je 安静返 0"
    );
    // 改写站（probe b_retry_rewrite 既钉）。
    assert_eq!(
        hx(0x6f3dc_5b9, 14),
        "8b018945e88b41048945ec8955f0",
        "改写 px/py/pz=调点/arg6"
    );
    // 两信封 vt+0xdc＋cb（probe b_cb_imm/b_cb_imm2/b_vt_dc1/b_vt_dc2 join）。
    assert_eq!(hx(0x6f3dc_566, 5), "6800bf416f", "cb push（第一信封）");
    assert_eq!(hx(0x6f3dc_5eb, 5), "6800bf416f", "cb push（第二信封）");
    assert_eq!(hx(0x6f3dc_57e, 6), "ff90dc000000", "vt+0xDC 第一次");
    assert_eq!(hx(0x6f3dc_5fc, 6), "ff90dc000000", "vt+0xDC 重发");
    // 接受支（probe b_fail_cb/b_vt_180/b_or_bit23/b_push_ff_ff/b_and_bit23 join）。
    assert_eq!(
        hx(0x6f3dc_61a, 7),
        "6a006800e8406f",
        "SEH(0x6f40e800,0) 推参"
    );
    assert_eq!(hx(0x6f3dc_64e, 6), "ff9080010000", "vt+0x180");
    assert_eq!(hx(0x6f3dc_654, 7), "814e2000008000", "or bit23");
    assert_eq!(hx(0x6f3dc_65d, 4), "6aff6aff", "push -1,-1");
    assert_eq!(hx(0x6f3dc_666, 7), "816620ffff7fff", "and bit23");
    // 出口（probe b_quiet_ret0/b_ret1_tail join）。
    assert_eq!(hx(0x6f3dc_606, 11), "5f5e33c05b8be55dc23800", "安静返 0 尾");
    assert_eq!(hx(0x6f3dc_685, 12), "b8010000005b8be55dc23800", "返 1 尾");
    eprintln!("CMDBAR-CORE S3 byte gates ok");
}
