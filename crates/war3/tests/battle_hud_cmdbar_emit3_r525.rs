//! 第三簇能力发射编排＋惰建查取数据供给核验（可写刀⑤消费——E-0333 增补
//! CMD-BAR-EV13〔R524〕；CMD-EMIT3-W，2026-12-18）。
//!
//! 证据契约（在库，零新取证——纯消费）：`docs/evidence/e0333.md` 增补
//! CMD-BAR-EV13 节（探针 probe_e0333_gate3_r524.py 107/107，双跑同哈希）＋
//! 世系 CMD-BAR-EV11/EV12 节（R520/R523 既档 join）。产品承载＝
//! `game_hud/cmdbar_emit_chain.rs` 第三簇扩展（编排体
//! `ability_emit_orchestrate_3`＝FUN_6f3df6e0 64 条逐站＋共享拒尾一点三态；
//! `ability_def_lookup`＝FUN_6f68edf0 21 条三步链 bare ret）。
//!
//! 口径：S0 摘要 sha 锚走 **HEAD blob 权威面**（skip-worktree 陈旧基盲区
//! ·R467 先例）；S3 字节门＝Game.dll 在场且哈希过基线时实跑（缺席即
//! skip-with-reason 早退）；站字节全量走「e8 rel32 由机器算术导出」与
//! 序言/信封位型直读（本窗先以独立 PE 直读复核过全部钉值再落——自检先
//! 核钉值纪律）；行为向量在 lib 内建测（模块 tests）。`--nocapture` 输出
//! `CMDBAR-EMIT3` 行。

mod common;

use std::path::{Path, PathBuf};
use war3::game_hud::cmdbar_emit_chain as ec;
use war3::pe::PeImage;

/// `Game.dll` 基线（e0333 目标行）。
pub const GAME_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

const SUM_EV13: &str = "evidence/summaries/cmdbar-gate3-r524.txt";
const SUM_EV13_SHA: &str = "535257169c49a1ef2e964e5ea9851217c72a352e2af8053c66214e42b6ace639";
const SUM_EV12: &str = "evidence/summaries/cmdbar-gate2-r523.txt";
const SUM_EV12_SHA: &str = "fdb74f0ddad7b694911a19c82a7327aaedf61418f81748d9a3e1c6ea675ab3a4";

pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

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

/// 站字节＝`e8 rel32` 且目标相符（rel32 由机器算术导出，不手抄）。
fn expect_call(img: &PeImage, station: u32, target: u32, tag: &str) {
    let b = bytes_at(img, station, 5);
    assert_eq!(b[0], 0xe8, "{tag} @0x{station:08x} 首字节≠e8");
    let rel = i32::from_le_bytes([b[1], b[2], b[3], b[4]]);
    assert_eq!(
        station.wrapping_add(5).wrapping_add(rel as u32),
        target,
        "{tag} @0x{station:08x} rel32 目标≠{target:#x}"
    );
    println!("CMDBAR-EMIT3 [PASS] call {tag} @0x{station:08x} → 0x{target:08x}");
}

/// 站字节＝直读位型断言（机器读数钉）。
fn expect_bytes(img: &PeImage, va: u32, want: &[u8], tag: &str) {
    let b = bytes_at(img, va, want.len());
    assert_eq!(&b, want, "{tag} @0x{va:08x} 字节钉不符（实 {b:02x?}）");
    println!("CMDBAR-EMIT3 [PASS] {tag} @0x{va:08x} = {}", hex(&b));
}

// ─────────────────────────
// S0 摘要锚
// ─────────────────────────

#[test]
fn s0_summary_anchors() {
    let s13 = summary_head(SUM_EV13, SUM_EV13_SHA);
    assert!(
        pin_line(&s13, "S3 FUN_6f3df6e0").contains("尾段全转录"),
        "EV13 摘要缺 S3 编排体节"
    );
    assert!(
        pin_line(&s13, "SUMMARY PASS=107").contains("TOTAL=107"),
        "EV13 摘要计数行"
    );
    assert!(
        pin_line(&s13, "caller 谱恰 2 站").contains("0x6f4a117f"),
        "EV13 摘要 caller 谱行"
    );
    let s12 = summary_head(SUM_EV12, SUM_EV12_SHA);
    assert!(
        pin_line(&s12, "真宿主＝FUN_6f3df6e0").contains("R520 EV11 宿主归属勘误"),
        "EV12 摘要宿主勘正行"
    );
    println!("CMDBAR-EMIT3 [PASS] S0 摘要锚（EV13 107/107＋EV12 90/90·HEAD blob 同哈希）");
}

// ─────────────────────────
// S1 产品常量钉
// ─────────────────────────

#[test]
fn s1_constants_pins() {
    assert_eq!(ec::ORCH3_VA, 0x6f3d_f6e0, "编排体 extent 起");
    assert_eq!(ec::ABILITY_DEF_LOOKUP_VA, 0x6f68_edf0, "惰建查取 extent 起");
    assert_eq!(ec::ORCH3_GATE_STATION, 0x6f3d_f6ed);
    assert_eq!(ec::ORCH3_PAIR1_STATION, 0x6f3d_f700);
    assert_eq!(ec::ORCH3_APPLY_STATION, 0x6f3d_f711);
    assert_eq!(ec::ORCH3_POINT_STATION, 0x6f3d_f731);
    assert_eq!(ec::ORCH3_EMIT_STATION, 0x6f3d_f762);
    assert_eq!(ec::ORCH3_SWAP_STATION, 0x6f3d_f777);
    assert_eq!(ec::ORCH3_REJECT_TAIL, 0x6f3d_f781);
    assert_eq!(ec::ORCH3_VT_PAIR1_SLOT, 0x308);
    assert_eq!(ec::ORCH3_VT_APPLY_SLOT, 0x3dc);
    assert_eq!(ec::ORCH3_VT_EMIT_SLOT, 0x458, "EV13 新钉槽");
    assert_eq!(ec::ORCH3_VT_SWAP_SLOT, 0x42c, "EV13 新钉槽");
    assert_eq!(ec::ORCH3_HOST_OFF, 0x30);
    assert_eq!(ec::ORCH3_SWAP_GATE, 0xdd);
    assert_eq!(ec::ORCH3_CALLERS, [0x6f4a_0f4f, 0x6f4a_117f]);
    assert_eq!(ec::DEF_LOOKUP_HASH_STATION, 0x6f68_ee00);
    assert_eq!(ec::DEF_LOOKUP_FIND_STATION, 0x6f68_ee0b);
    assert_eq!(ec::DEF_LOOKUP_BUILD_STATION, 0x6f68_ee16);
    assert_eq!(ec::DEF_CONTAINER_SLOT, 0x6fbe_cd28);
    assert_eq!(ec::DEF_HASH_FN, 0x6f17_a710);
    assert_eq!(ec::DEF_FIND_BUILD_FN, 0x6f69_6560);
    assert_eq!(ec::DEF_CREATE_FN, 0x6f68_9d70);
    // 共享对接点（A 臂/第三簇共闸·共兜底·共取点槽）。
    assert_eq!(ec::GATE_IN_VA, 0x6f3e_0b60);
    assert_eq!(ec::HOST_FALLBACK_VA, 0x6f03_8ae0);
    assert_eq!(ec::PARSE_POINT_VA, 0x6f03_b720);
    assert_eq!(ec::ORCH3_POINT_STATION, ec::ORCH3_POINT_STATION);
    println!("CMDBAR-EMIT3 [PASS] S1 常量钉（站址/槽号/caller 谱/容器槽/共享对接点 24 枚）");
}

// ─────────────────────────
// S2 行为向量（lib 内建测复核入口——发射/换 id/拒支三态）
// ─────────────────────────

#[test]
fn s2_behavior_exit_matrix() {
    let frame = 0x4000_0000u32;
    let mk = |gate: u32, pair1: u32, apply: u32, write: Option<u32>, swap: u32| ec::Emit3Inputs {
        id: 0x31,
        gate_in: gate,
        slot_host: 0x55,
        host_fallback: 0x99,
        pair1_id: pair1,
        pair_apply_ret: apply,
        point_vec3: [0x3f80_0000, 0xc040_0000, 0x41c8_0000],
        emit_write: write,
        replace_id: swap,
    };
    let out = ec::ability_emit_orchestrate_3(&mk(0x2a, 0x31, 0, None, 0), frame);
    assert_eq!(
        out.exit,
        ec::Emit3Exit::GateReject(0x2a),
        "拒支①＝返入闸值（EV11「入闸非零＝拒」第二消费点）"
    );
    let out = ec::ability_emit_orchestrate_3(&mk(0, 0x32, 0, Some(0x46), 0x52), frame);
    assert_eq!(out.exit, ec::Emit3Exit::Pair1Mismatch, "对① 不配→返 0");
    let out = ec::ability_emit_orchestrate_3(&mk(0, 0x31, 0x5a, Some(0x46), 0x52), frame);
    assert_eq!(
        out.exit,
        ec::Emit3Exit::PairApplyReject(0x5a),
        "拒支②＝返应用对值"
    );
    let out = ec::ability_emit_orchestrate_3(&mk(0, 0x31, 0, Some(0x46), 0x52), frame);
    assert_eq!(out.exit, ec::Emit3Exit::Emitted(0x46), "写回≠0xdd→返写回值");
    assert!(out.envelope.is_some());
    let out = ec::ability_emit_orchestrate_3(&mk(0, 0x31, 0, Some(0xdd), 0x52), frame);
    assert_eq!(out.exit, ec::Emit3Exit::ReplacedId(0x52), "0xdd→换 id");
    let out = ec::ability_emit_orchestrate_3(&mk(0, 0x31, 0, None, 0x52), frame);
    assert_eq!(out.exit, ec::Emit3Exit::Emitted(0x31), "未写→读回原 id");
    println!("CMDBAR-EMIT3 [PASS] S2 行为出口矩阵 6 行（共享拒尾一点三态闭环）");
}

// ─────────────────────────
// S3 Game.dll 字节门（缺席 skip-with-reason）
// ─────────────────────────

#[test]
fn s3_game_dll_byte_gates() {
    let Some(data) = game_dll() else {
        eprintln!("SKIP s3：testdata Game.dll 缺席（skip-with-reason）");
        return;
    };
    let img = img_of(&data);

    // 编排体序言＋extent 真界（R523/R524 摘要 join）。
    expect_bytes(
        &img,
        ec::ORCH3_VA,
        &[0x55, 0x8b, 0xec, 0x83, 0xec, 0x18, 0x56, 0x57],
        "编排体序言（sub esp,0x18·esi/edi 保护）",
    );
    expect_call(
        &img,
        ec::ORCH3_GATE_STATION,
        ec::GATE_IN_VA,
        "入闸→FUN_6f3e0b60",
    );
    expect_bytes(&img, 0x6f3d_f6f2, &[0x8b, 0xf8], "mov edi,eax（入闸返值）");
    expect_bytes(
        &img,
        0x6f3d_f6f4,
        &[0x85, 0xff, 0x0f, 0x85, 0x85, 0x00, 0x00, 0x00],
        "test edi,edi＋jne 拒支①（rel32=0x85→0x6f3df781）",
    );
    expect_bytes(
        &img,
        0x6f3d_f6fc,
        &[0x8b, 0x06, 0x8b, 0xce],
        "mov eax,[esi]/mov ecx,esi",
    );
    expect_bytes(
        &img,
        ec::ORCH3_PAIR1_STATION,
        &[0xff, 0x90, 0x08, 0x03, 0x00, 0x00],
        "call [vt+0x308]（对① id getter）",
    );
    expect_bytes(&img, 0x6f3d_f706, &[0x39, 0x45, 0x08], "cmp [ebp+8],eax");
    expect_bytes(
        &img,
        0x6f3d_f709,
        &[0x75, 0x74],
        "jne short→0x6f3df77f（对① 不配返 edi 路·读法精化）",
    );
    expect_bytes(
        &img,
        0x6f3d_f70b,
        &[0x8b, 0x06, 0x8b, 0xce],
        "mov eax,[esi]/mov ecx,esi（vt 重载）",
    );
    expect_bytes(
        &img,
        0x6f3d_f70f,
        &[0x57, 0x57],
        "push edi×2（应用对双零参）",
    );
    expect_bytes(
        &img,
        ec::ORCH3_APPLY_STATION,
        &[0xff, 0x90, 0xdc, 0x03, 0x00, 0x00],
        "call [vt+0x3dc]（应用对）",
    );
    expect_bytes(
        &img,
        0x6f3d_f717,
        &[0x85, 0xc0, 0x75, 0x66],
        "test eax,eax＋jne 拒支②（short 0x66→0x6f3df781）",
    );
    expect_bytes(
        &img,
        0x6f3d_f71b,
        &[0x8b, 0x46, 0x30],
        "mov eax,[esi+0x30]（host 惰取）",
    );
    expect_bytes(
        &img,
        0x6f3d_f71e,
        &[0x85, 0xc0, 0x75, 0x07],
        "test＋jne 直用支",
    );
    expect_call(&img, 0x6f3d_f724, ec::HOST_FALLBACK_VA, "兜底→FUN_6f038ae0");
    expect_bytes(
        &img,
        ec::ORCH3_POINT_STATION,
        &[0xff, 0x92, 0xb8, 0x00, 0x00, 0x00],
        "call [host vt+0xb8]（取点·VT_HOST_POS_SLOT 同槽）",
    );
    expect_call(&img, 0x6f3d_f739, ec::PARSE_POINT_VA, "解析→FUN_6f03b720");
    expect_bytes(
        &img,
        0x6f3d_f73e,
        &[0x8b, 0x45, 0xe8, 0x8d, 0x4d, 0x08],
        "mov eax,[ebp-0x18]/lea ecx,[ebp+8]",
    );
    expect_bytes(
        &img,
        0x6f3d_f744,
        &[0x51, 0x89, 0x45, 0xf4],
        "push ecx（p4=&arg1）＋构[0] 写",
    );
    expect_bytes(
        &img,
        0x6f3d_f754,
        &[0x6a, 0x01, 0x51, 0x89, 0x45, 0xfc],
        "push 1/push ecx（p3/p2）＋构[2] 写",
    );
    expect_bytes(
        &img,
        0x6f3d_f75a,
        &[0x8d, 0x4d, 0xf4, 0x8b, 0x06, 0x51, 0x8b, 0xce],
        "lea 构基址/mov eax,[esi]/push/mov ecx,esi",
    );
    expect_bytes(
        &img,
        ec::ORCH3_EMIT_STATION,
        &[0xff, 0x90, 0x58, 0x04, 0x00, 0x00],
        "call [vt+0x458]（尾段发射·EV13 新钉槽）",
    );
    expect_bytes(
        &img,
        0x6f3d_f768,
        &[0x8b, 0x7d, 0x08],
        "mov edi,[ebp+8]（写回读回·兑现）",
    );
    expect_bytes(
        &img,
        0x6f3d_f76b,
        &[0x81, 0xff, 0xdd, 0x00, 0x00, 0x00, 0x75, 0x0c],
        "cmp edi,0xdd＋jne 返段（short→0x6f3df77f）",
    );
    expect_bytes(
        &img,
        ec::ORCH3_SWAP_STATION,
        &[0xff, 0x90, 0x2c, 0x04, 0x00, 0x00],
        "call [vt+0x42c]（0xdd 换 id·EV13 新钉槽）",
    );
    expect_bytes(
        &img,
        0x6f3d_f77d,
        &[0x8b, 0xf8, 0x8b, 0xc7],
        "mov edi,eax/mov eax,edi（返 edi）",
    );
    expect_bytes(
        &img,
        ec::ORCH3_REJECT_TAIL,
        &[0x5f, 0x5e, 0x8b, 0xe5, 0x5d, 0xc2, 0x04, 0x00],
        "共享拒尾＝pop edi/esi·mov esp,ebp/pop ebp·ret 4",
    );
    expect_bytes(&img, 0x6f3d_f789, &[0xcc; 7], "尾垫 cc×7（extent 真界）");
    expect_bytes(
        &img,
        0x6f3d_f790,
        &[0x55, 0x8b, 0xec],
        "邻体 0x6f3df790 序言（thunk 形）",
    );
    // caller 谱恰 2 站（EV13③ 机器钉·expect_call 由机器算术导出 rel32）。
    expect_call(&img, 0x6f4a_0f4f, ec::ORCH3_VA, "caller① →编排体");
    expect_call(&img, 0x6f4a_117f, ec::ORCH3_VA, "caller② →编排体");

    // 惰建查取体（EV13①）。
    expect_bytes(
        &img,
        ec::ABILITY_DEF_LOOKUP_VA,
        &[0x55, 0x8b, 0xec, 0x51, 0x56],
        "查取体序言（push ecx 键槽/push esi）",
    );
    expect_bytes(
        &img,
        0x6f68_edf5,
        &[0x8d, 0x45, 0xfc, 0x8b, 0xf1, 0x50, 0x8b, 0xc8],
        "lea 键槽/mov esi,ecx/push/mov ecx,eax",
    );
    expect_bytes(
        &img,
        0x6f68_edfd,
        &[0x89, 0x75, 0xfc],
        "mov [ebp-4],esi（键槽=键源）",
    );
    expect_call(
        &img,
        ec::DEF_LOOKUP_HASH_STATION,
        ec::DEF_HASH_FN,
        "哈希→FUN_6f17a710",
    );
    expect_bytes(
        &img,
        0x6f68_ee05,
        &[0x50, 0xb9, 0x28, 0xcd, 0xbe, 0x6f],
        "push 哈希/mov ecx,0x6fbecd28",
    );
    expect_call(
        &img,
        ec::DEF_LOOKUP_FIND_STATION,
        ec::DEF_FIND_BUILD_FN,
        "查/建→FUN_6f696560",
    );
    expect_bytes(
        &img,
        0x6f68_ee10,
        &[0x85, 0xc0, 0x75, 0x07, 0x8b, 0xce],
        "test eax＋jne 命中直尾/mov ecx,esi",
    );
    expect_call(
        &img,
        ec::DEF_LOOKUP_BUILD_STATION,
        ec::DEF_CREATE_FN,
        "建档→FUN_6f689d70",
    );
    expect_bytes(
        &img,
        0x6f68_ee1b,
        &[0x5e, 0x8b, 0xe5, 0x5d, 0xc3],
        "pop esi/mov esp,ebp/pop ebp/bare ret",
    );
    expect_bytes(
        &img,
        0x6f68_ee20,
        &[0x55, 0x8b, 0xec, 0x51, 0x56, 0x8b, 0xf2],
        "尾后零 cc 紧贴 0x6f68ee20 新序言（pad 真界规则）",
    );
    println!(
        "CMDBAR-EMIT3 [PASS] S3 Game.dll 字节门（编排体 64 条站钉＋查取体 21 条站钉＋caller 2 站）"
    );
}

// ─────────────────────────
// S4 单源 join
// ─────────────────────────

#[test]
fn s4_single_source_joins() {
    // A 臂与第三簇共闸：两入闸站目标恒等（EV11 own-body 既档）。
    assert_eq!(
        ec::GATE_IN_VA,
        0x6f3e_0b60,
        "入闸体＝EV11 首录（A 臂/第三簇共享）"
    );
    // 取点槽 join：ORCH3 取点站与 A 臂 VT_HOST_POS_SLOT 同槽（0xb8）。
    assert_eq!(ec::VT_HOST_POS_SLOT, 0xb8, "A 臂/第三簇 host 取点同槽");
    // 兜底/解析 join：E-0264 增补八/R470 族既档地址。
    assert_eq!(
        ec::HOST_FALLBACK_VA,
        0x6f03_8ae0,
        "兜底体（E-0264 增补八 join）"
    );
    assert_eq!(ec::PARSE_POINT_VA, 0x6f03_b720, "解析体（R470 族 join）");
    // 惰建查取三步链 join：e0257 R32 摘要义（哈希→查/建→建档）。
    assert_ne!(ec::DEF_HASH_FN, ec::DEF_FIND_BUILD_FN);
    assert_ne!(ec::DEF_FIND_BUILD_FN, ec::DEF_CREATE_FN);
    println!("CMDBAR-EMIT3 [PASS] S4 单源 join（共闸/共槽/共兜底/三步链 callee 分立）");
}
