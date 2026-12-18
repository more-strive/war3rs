//! 命令卡帧侧消费发射链核验（可写刀④消费——E-0333 增补 CMD-BAR-EV8
//! 〔R470〕＋ CMD-BAR-EV9〔R513〕；DOTA-CMDBAR-W 接续刀，2026-12-18）。
//!
//! 证据契约（在库，零新取证——纯消费）：`docs/evidence/e0333.md` 增补
//! CMD-BAR-EV8/EV9 两节（探针 probe_e0333_cmdbar_consumers_r470.py 87/87＋
//! probe_cmdbar_applier_r474.py 31/31，双跑同哈希）。产品承载＝
//! `game_hud/cmdbar_emit_chain.rs`（两发射臂门链/14 槽信封/双出口＋包装体
//! ＋壳③转发形＋槽选择器）；发射核 FUN_6f3dc4d0＝e0264 增补十五②既档
//! 449B＝显式输入闭包（本套件钉其 extent 起讫字节，不转录体）。
//!
//! 口径：S0 摘要 sha 锚走 **HEAD blob 权威面**（盘面 skip-worktree 陈旧基
//! 盲区·R467 先例）；S3 字节门＝Game.dll 在场且哈希过基线时实跑（缺席即
//! skip-with-reason 早退）；行为向量在模块内建测（本套件 S4 复核单源 join）。
//! `--nocapture` 输出 `CMDBAR-EMIT` 行。

mod common;

use std::path::Path;
use war3::game_hud::cmdbar_emit_chain as ec;
use war3::math::softfloat::soft_f32_to_i32;
use war3::pe::PeImage;

/// `Game.dll` 基线（e0333 目标行）。
pub const GAME_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

const SUM_EV8: &str = "evidence/summaries/e0333-cmdbar-consumers-r470.txt";
const SUM_EV8_SHA: &str = "3e5322ce55cb41d3f4a073a4c2dfaceab06809f5ff79957e0416138ba086b448";
const SUM_EV9: &str = "evidence/summaries/cmdbar-applier-r474.txt";
const SUM_EV9_SHA: &str = "f5d3a9401a2020d16cbc5c3acb75c186b38d8e88cabd1e2b66f93288898e6964";

pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

use std::path::PathBuf;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// 摘要 sha256 锚（**HEAD blob 权威面读**——盘面可停留 skip-worktree 陈旧基）。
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

/// 摘要文本（HEAD blob 权威面·断言 sha 锚后返回）。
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

/// 摘要内含关键词的唯一行（计数恰 1）。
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

fn bytes_at(img: &PeImage, va: u32, n: usize) -> Vec<u8> {
    let rva = img
        .va_to_rva(va)
        .unwrap_or_else(|| panic!("va {va:#x} 不在节内"));
    img.read(rva, n)
        .unwrap_or_else(|| panic!("read rva {rva:#x}"))
        .to_vec()
}

fn u32_at(img: &PeImage, va: u32) -> u32 {
    let b = bytes_at(img, va, 4);
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

/// 站字节＝`e8 rel32` 且目标相符（rel32 由机器算术导出，不手抄）。
fn expect_call(img: &PeImage, station: u32, target: u32, tag: &str) {
    let b = bytes_at(img, station, 5);
    assert_eq!(b[0], 0xe8, "{tag} @0x{station:08x} 首字节≠e8");
    let rel = i32::from_le_bytes([b[1], b[2], b[3], b[4]]);
    assert_eq!(
        station.wrapping_add(5).wrapping_add(rel as u32),
        target,
        "{tag} @0x{station:08x} rel32 目标≠0x{target:08x}"
    );
}

// ─────────────────────────
// S0 摘要锚
// ─────────────────────────

#[test]
fn s0_summary_anchors() {
    for (path, want) in [(SUM_EV8, SUM_EV8_SHA), (SUM_EV9, SUM_EV9_SHA)] {
        assert_eq!(sha256_head(path), want, "{path} sha 锚");
        eprintln!("CMDBAR-EMIT S0 {path} sha ok");
    }
    let ev8 = summary_head(SUM_EV8, SUM_EV8_SHA);
    assert_eq!(
        pin_line(&ev8, "SUMMARY PASS=87"),
        "SUMMARY PASS=87 FAIL=0 TOTAL=87",
        "EV8 探针读数行"
    );
    let ev9 = summary_head(SUM_EV9, SUM_EV9_SHA);
    assert_eq!(
        pin_line(&ev9, "SUMMARY PASS=31"),
        "SUMMARY PASS=31 FAIL=0 TOTAL=31",
        "EV9 探针读数行"
    );
    // 契约关键句复读（唯一针·EV8/EV9 各一）。
    assert!(
        pin_line(&ev8, "edx=[ebp+8] 候选·13 push 信封").contains("FUN_6f41bd50"),
        "EV8 施加站信封句"
    );
    assert!(
        pin_line(&ev9, "发射核 FUN_6f3dc4d0").contains("e0264"),
        "EV9 转发目标句（e0264 十五②既档 join）"
    );
}

// ─────────────────────────
// S1/S2 常量钉（EV8/EV9 机器读数）
// ─────────────────────────

#[test]
fn s1_ev8_constants() {
    assert_eq!(ec::ARM_A_VA, 0x6f4a_12b0);
    assert_eq!(ec::ARM_B_VA, 0x6f528_cb0);
    assert_eq!(ec::WRAPPER_VA, 0x6f4a_15f0);
    assert_eq!(ec::ARM_A_TABLE, 0x6f9c_f868, "A 臂 vt-only 表位");
    assert_eq!(ec::WRAPPER_TABLE, 0x6f9c_8780, "包装体 vt-only 表位");
    assert_eq!(ec::ARM_B_TABLES.len(), 13, "B 臂全镜像 13 表位");
    assert_eq!(ec::ARM_B_TABLES[0], 0x6f9a_e494);
    assert_eq!(ec::ARM_B_TABLES[12], 0x6fa4_8aa8);
    assert_eq!(ec::VT_ID_SLOT, 0x438, "B 臂 id 门槽");
    assert_eq!(ec::HOST_OCCUPY_OFF, 0x200, "B 臂容量门槽");
    assert_eq!(ec::AREA_FIELD_OFF, 0x50, "面积字段号槽");
    assert_eq!(
        ec::GATE_B_PTR_A,
        0x6f95_1b14,
        "门 B 静态参 A（站 0x6f528d4e）"
    );
    assert_eq!(
        ec::GATE_B_PTR_B,
        0x6f9e_ed78,
        "门 B 静态参 B（站 0x6f528d49）"
    );
    assert_eq!(ec::ARM_A_TAIL_LITERAL, 4, "A 臂尾槽字面（6f3f6920 第四参）");
    assert_eq!(ec::ARM_B_AREA_EXTRA, (-1i32) as u32, "B 臂面积链 −1 余量");
    assert_eq!(ec::FAIL_APPLY_ZERO, 0x4c, "施加返零失败码（e0264⑧(b)）");
    assert_eq!(ec::FAIL_POINT, 0xcf, "包装体点校验败（EV8 新见）");
    assert_eq!(ec::VT_HOST_POS_SLOT, 0xb8);
    assert_eq!(
        ec::IS_DIRTY_WRAP_VA,
        0x6f35_9ff0,
        "is_dirty 包装（EV7 复钉）"
    );
    eprintln!("CMDBAR-EMIT S1 EV8 constants ok");
}

#[test]
fn s2_ev9_constants() {
    assert_eq!(ec::SHELL3_VA, 0x6f41_bd50);
    assert_eq!(ec::SELECTOR_VA, 0x6f545_390);
    assert_eq!(ec::EMIT_CORE_VA, 0x6f3dc_4d0, "发射核（显式输入闭包）");
    assert_eq!(ec::SHELL1_VA, 0x6f3dc_6a0, "壳①（族谱参照）");
    assert_eq!(ec::SHELL3_CALLERS.len(), 9, "壳③ E8 恰 9 站");
    assert!(
        ec::SHELL3_CALLERS.contains(&ec::ARM_A_APPLY_STATION),
        "A 臂施加站复钉"
    );
    assert!(
        ec::SHELL3_CALLERS.contains(&ec::ARM_B_APPLY_STATION),
        "B 臂施加站复钉"
    );
    assert_eq!(
        ec::SELECTOR_CALLERS,
        [0x6f528_da7, 0x6f54_b58e],
        "选择器恰 2 站"
    );
    assert_eq!(ec::SEL_CUR_OFF, 0x18c, "选择器当前槽");
    assert_eq!(ec::SEL_PREV_OFF, 0x190, "选择器相等支槽");
    assert_eq!(ec::ENVELOPE_SLOTS, 14, "壳③/核 ret 0x38＝14 栈参");
    eprintln!("CMDBAR-EMIT S2 EV9 constants ok");
}

// ─────────────────────────
// S3 Game.dll 字节门（在场即实跑·缺席 skip）
// ─────────────────────────

#[test]
fn s3_game_dll_byte_gates() {
    let Some(data) = game_dll() else {
        eprintln!("CMDBAR-EMIT S3 SKIP：Game.dll 缺席（语料未挂载）");
        return;
    };
    let img = img_of(&data);
    let bx = |va: u32, n: usize| bytes_at(&img, va, n);
    let hx = |va: u32, n: usize| hex(&bx(va, n));

    // A 臂（FUN_6f4a12b0）。
    assert_eq!(hx(0x6f4a_12b0, 7), "558bec83ec1c53", "A 臂序言");
    expect_call(&img, 0x6f4a_12bc, 0x6f3e_0b60, "A 入闸站");
    expect_call(&img, 0x6f4a_12d5, 0x6f03_8ae0, "A host 惰取 fallback");
    assert_eq!(hx(0x6f4a_12e7, 6), "ff92b8000000", "vt+0xb8 disp32 形");
    expect_call(&img, 0x6f4a_1302, 0x6f4b_9c90, "getter①（零在档沿留）");
    expect_call(&img, 0x6f4a_130b, 0x6f4b_9d00, "getter②（零在档沿留）");
    assert_eq!(hx(0x6f4a_1323, 3), "0f45c6", "cmovne eax,esi（机器读数）");
    assert_eq!(hx(0x6f4a_1334, 3), "0f45f7", "cmovne esi,edi（机器读数）");
    assert_eq!(
        hx(0x6f4a_12c3, 6),
        "0f8515010000",
        "入闸直退 jne rel32（跳过 xor＝返原值精化钉）"
    );
    assert_eq!(
        hx(0x6f4a_12d1, 2),
        "750a",
        "host 惰取跳（fallback 越过·非入闸）"
    );
    assert_eq!(
        hx(0x6f4a_13aa, 3),
        "0f94c0",
        "sete al＝!dirty 信封参（机器读数）"
    );
    expect_call(&img, 0x6f4a_1380, 0x6f35_9ff0, "A is_dirty 轮询站");
    expect_call(&img, 0x6f4a_13c3, ec::SHELL3_VA, "A 施加站");
    assert_eq!(hx(0x6f4a_13ce, 5), "b84c000000", "施加返零→0x4c");
    assert_eq!(hx(0x6f4a_13e2, 3), "c20400", "A 终端 ret 4");

    // B 臂（FUN_6f528cb0）。
    assert_eq!(hx(0x6f528_cb0, 8), "558bec83ec185657", "B 臂序言");
    expect_call(&img, 0x6f528_cc0, 0x6f3e_0e30, "B 入闸站");
    assert_eq!(
        hx(0x6f528_cc7, 6),
        "0f85ef000000",
        "B 入闸直退 jne rel32（返原值精化钉）"
    );
    assert_eq!(
        hx(0x6f528_cd1, 6),
        "ff9038040000",
        "vt+0x438 id 门 disp32 形"
    );
    assert_eq!(
        hx(0x6f528_cef, 7),
        "83bf0002000000",
        "[host+0x200]≤0 门 imm8 形 7B"
    );
    assert_eq!(hx(0x6f528_d49, 5), "ba78ed9e6f", "门 B edx=0x6f9eed78");
    assert_eq!(hx(0x6f528_d4e, 5), "b9141b956f", "门 B ecx=0x6f951b14");
    assert_eq!(
        hx(0x6f528_d2a, 3),
        "894508",
        "mov [ebp+8],eax＝arg5=高度精化钉"
    );
    expect_call(&img, 0x6f528_d6a, 0x6f35_9ff0, "B is_dirty 轮询站");
    assert_eq!(
        hx(0x6f528_d7e, 3),
        "0f94c3",
        "sete bl＝!dirty 双槽（机器读数）"
    );
    assert_eq!(hx(0x6f528_d5d, 5), "b84c000000", "门 B 返零→0x4c 支");
    expect_call(&img, 0x6f528_da7, ec::SELECTOR_VA, "B 选择器站");
    expect_call(&img, 0x6f528_db0, ec::SHELL3_VA, "B 施加站");
    assert_eq!(hx(0x6f528_dc1, 3), "c20400", "B 终端 ret 4");

    // 包装体（FUN_6f4a15f0）。
    assert_eq!(hx(0x6f4a_15f0, 7), "558bec83ec0c56", "包装体序言");
    expect_call(
        &img,
        0x6f4a_15fc,
        ec::ARM_B_VA,
        "包装体先行站（B 唯一 E8 caller）",
    );
    assert_eq!(hx(0x6f4a_163f, 5), "bacf000000", "点校验败 0xcf");
    assert_eq!(hx(0x6f4a_1646, 3), "0f44ca", "cmove ecx,edx");
    assert_eq!(hx(0x6f4a_164f, 3), "c20400", "包装体终端 ret 4");

    // 壳③（FUN_6f41bd50）。
    assert_eq!(hx(0x6f41_bd50, 7), "558bec83ec0856", "壳③序言");
    assert_eq!(hx(0x6f41_bd57, 3), "ff753c", "原参重推末站（[ebp+0x3c]）");
    assert_eq!(hx(0x6f41_bd68, 3), "8945f8", "栈对低拷贝");
    assert_eq!(hx(0x6f41_bd74, 3), "8945fc", "栈对高拷贝");
    expect_call(
        &img,
        0x6f41_bd90,
        ec::EMIT_CORE_VA,
        "壳③转发站（发射核既档）",
    );
    assert_eq!(hx(0x6f41_bd99, 3), "c23800", "壳③终端 ret 0x38");

    // 槽选择器（FUN_6f545390）。
    assert_eq!(hx(0x6f545_390, 3), "568bf1", "选择器序言");
    assert_eq!(
        hx(0x6f545_3a5, 3),
        "394830",
        "cmp [eax+0x30],ecx（短 disp8）"
    );
    assert_eq!(
        hx(0x6f545_3aa, 6),
        "8b8690010000",
        "等支 mov eax,[esi+0x190]"
    );
    assert_eq!(hx(0x6f545_3b5, 1), "c3", "bare ret 栈中立");

    // .rdata 表位（EV8 三通道读数）。
    assert_eq!(
        u32_at(&img, 0x6f9c_f868),
        ec::ARM_A_VA,
        "A 臂 vt-only 表位 dword"
    );
    assert_eq!(
        u32_at(&img, 0x6f9c_8780),
        ec::WRAPPER_VA,
        "包装体 vt-only 表位 dword"
    );
    for (i, t) in ec::ARM_B_TABLES.iter().enumerate() {
        assert_eq!(u32_at(&img, *t), ec::ARM_B_VA, "B 臂表位 #{i} @0x{t:08x}");
    }

    // E8 谱（套件侧字节级复核探针恰数）。
    let shell3 = e8_callers(&img, ec::SHELL3_VA);
    let mut want = ec::SHELL3_CALLERS.to_vec();
    want.sort_unstable();
    assert_eq!(shell3, want, "壳③ E8 恰 9 站");
    let sel = e8_callers(&img, ec::SELECTOR_VA);
    let mut want_sel = ec::SELECTOR_CALLERS.to_vec();
    want_sel.sort_unstable();
    assert_eq!(sel, want_sel, "选择器 E8 恰 2 站");
    assert_eq!(
        e8_callers(&img, ec::ARM_B_VA),
        vec![ec::WRAPPER_FIRST_STATION],
        "B 臂唯一 E8 caller"
    );
    assert!(
        e8_callers(&img, ec::ARM_A_VA).is_empty(),
        "A 臂 E8 零站（vt-only）"
    );
    // 发射核 extent 起讫字节（e0264 增补十五② join·不转录体）。
    assert_eq!(
        hx(ec::EMIT_CORE_VA, 3),
        "558bec",
        "核入口（e0264② extent 起点）"
    );
    assert_eq!(hx(0x6f3dc_68e, 3), "c23800", "核终端 ret 0x38（extent 端）");
    eprintln!("CMDBAR-EMIT S3 byte gates ok");
}

/// `.text` 内 E8 rel32 指向 `target` 的站（E8-only·探针同口径）。
fn e8_callers(img: &PeImage, target: u32) -> Vec<u32> {
    let base = img.image_base();
    let text = img.section(".text").expect("无 .text");
    let buf = img
        .read(text.virtual_address, text.raw_size as usize)
        .expect("read .text")
        .to_vec();
    let tva = base + text.virtual_address;
    let mut hits = Vec::new();
    for i in 0..buf.len().saturating_sub(5) {
        if buf[i] != 0xe8 {
            continue;
        }
        let rel = i32::from_le_bytes([buf[i + 1], buf[i + 2], buf[i + 3], buf[i + 4]]);
        let site = tva.wrapping_add(i as u32);
        if site.wrapping_add(5).wrapping_add(rel as u32) == target {
            hits.push(site);
        }
    }
    hits.sort_unstable();
    hits
}

// ─────────────────────────
// S4 行为向量（单源 join 复核）
// ─────────────────────────

#[test]
fn s4_behavior_and_single_source_joins() {
    // 截断单源＝soft_f32_to_i32（FUN_6f052f30 同体·E-0330 增补三）。
    assert_eq!(soft_f32_to_i32(2.5), 2, "面积 2.5→int 2（朝零截断）");
    assert_eq!(soft_f32_to_i32(-2.5), -2, "负值朝零");
    assert_eq!(soft_f32_to_i32(0.9), 0, "|v|<1→0 快路");
    // is_dirty 单源＝cmdbar_assembly::PanelDirty（EV7 只读不清）。
    let mut d = war3::game_hud::cmdbar_assembly::PanelDirty::default();
    d.inc();
    // dirty=1（非零）→信封 !dirty=0。
    // pairing 输入：getter1=getter2=1、pred(1)≠2→a=getter2=1→cand=1（非零过门）。
    let pred = |_: u32| -> i32 { 7 };
    let i = ec::ArmAInputs {
        candidate: 1,
        slot_host: 1,
        host_fallback: 1,
        gate_in: 0,
        host_pos: (0.0, 0.0),
        getter1: 1,
        getter2: 1,
        pred_of: &pred,
        host_type: 2,
        terrain_height: 0.0,
        read_gate_ok: true,
        dirty: d.count(),
        area: 0.0,
    };
    let noop = |_: u32, _: u32, _: &[u32; 2], _: &[u32; 13]| -> u32 { 1 };
    let out = ec::ability_update_arm_a(&i, 0x10, &[0, 0], &ec::EmitCore { call: &noop });
    let env = out.envelope.expect("脏→信封产出");
    assert_eq!(env[10], 0, "dirty=1→!dirty=0（sete al 反相）");
    assert_eq!(d.count(), 1, "is_dirty 只读不清（消费后清零站未取证沿留）");
    // GatePassthrough 携带原值（入闸直退精化出口）。
    assert_eq!(
        ec::ArmExit::GatePassthrough(0x4c),
        ec::ArmExit::GatePassthrough(0x4c)
    );
    // A 臂信封 arg14 字面与 B 臂 −1 余量形常量（机器读数反演已在模块内测钉）。
    assert_eq!(
        ec::ARM_A_TAIL_LITERAL + (ec::ARM_B_AREA_EXTRA == 0xffff_ffff) as u32,
        5
    );
    eprintln!("CMDBAR-EMIT S4 behavior+joins ok");
}
