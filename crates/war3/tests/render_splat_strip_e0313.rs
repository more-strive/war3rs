//! E-0313 增补（FHRES-EV §B〔E13b〕×FHSTRIP-EV §B〔E13d〕）**条带提交侧消费**验收套件
//! （2026-12-10 SPLAT-STRIP-W 世界渲染线纯消费写码窗，台账 w44 第 58 轮；
//! 零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读）。
//!
//! 权威面：`docs/evidence/e0313.md` 增补（FHRES-EV）§B＋增补（FHSTRIP-EV）§B
//! ＋契约增量表 E13c/E13d 行＋E-0295 事实㉑（基 A/B wrapper 身份与四站恒等实参）。
//! 验收向量：`evidence/summaries/e0313n-fhstrip-ev-static.txt`（71/71，sha256
//! `8b13b2c8…79a4d`）＋`evidence/summaries/e0313m-fhres-ev-static.txt`（102/102，
//! sha256 `ff48de48…9480`）。模型来源＝探针 `evidence/parsers/probe_e0313n_fhstrip_ev_static.py`
//! ＋`probe_e0313m_fhres_ev_static.py`；钉值机械引用／站序谱表机械转录；
//! 产品边界与缺席登记面见 `render/lightning_strip.rs` 头契约与任务记录
//! `.zcode/plans/render-splat-strip-w-20261210.md`（迷宫/绘制语义/回调体业务缺席不猜测）。

#![allow(dead_code)]

mod common;

use std::path::Path;

use common::sha256;
use war3::render::lightning_strip::{
    submit_strips, IdentityArgForm, LightningStripEvent, StripCalleeKind, StripEndpointPair,
    ABSENT_FACES, ADDR_IDENT_SRC_END_BASE_A, ADDR_IDENT_SRC_END_BASE_B, ADDR_IDENT_SRC_START,
    ADDR_IDENT_SRC_THIRD, ADDR_STRIP_GATE, ASM_INDEXED_CALLER, FN_ASM_INDEXED_CALLER_HOST,
    FN_ASSEMBLE_INDEXED, FN_ASSEMBLE_PAIR, FN_BASE_B_WRAPPER, FN_SHELL_THIN_WRAPPER,
    FN_SQRT_IAT_THUNK, FN_STRIP_SHELL, FN_STRIP_SUBMIT_BODY, FN_THIRD_IDENTITY,
    GATE_READER_STATIONS, IDENTITY_BASIS_OPS, SHELL_CALL_STATION, SQRT_IMPORT_TARGET,
    STRIP_BODY_CALLEES, STRIP_BODY_END, STRIP_BODY_STATIONS, STRIP_SHELL_END, ST_ASM_INDEXED_CB,
    ST_ASM_INDEXED_CTX, ST_ASM_INDEXED_FETCH, ST_ASM_PAIR_CB, ST_ASM_PAIR_CTX, ST_CALLBACK_CALL,
    ST_CALLBACK_LOAD, ST_CALLBACK_NULL_SKIP, ST_CTX_LOAD, ST_DIRTY_SET, ST_GATE_READ,
    ST_WRITEBACK_END_XY, ST_WRITEBACK_START_XY, TAIL_JUMP_STATION, THIN_WRAPPER_HEAD_BYTES,
};
use war3::world_runtime::fx_env::lightning::LightningManager;

fn repo_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn load_summary_lf(path: &str) -> String {
    let bytes = std::fs::read(Path::new(&repo_root()).join(path)).expect("read summary");
    let lf: Vec<u8> = bytes.into_iter().filter(|&b| b != b'\r').collect();
    String::from_utf8(lf).expect("summary utf8")
}

fn summary_sha256_lf(path: &str) -> String {
    let bytes = std::fs::read(Path::new(&repo_root()).join(path)).expect("read summary");
    let lf: Vec<u8> = bytes.into_iter().filter(|&b| b != b'\r').collect();
    let h = sha256(&lf);
    h.iter().map(|b| format!("{b:02x}")).collect()
}

fn line_with<'a>(s: &'a str, needle: &str) -> &'a str {
    s.lines()
        .find(|l| l.contains(needle))
        .unwrap_or_else(|| panic!("summary line not found: {needle}"))
}

const SUM_N: &str = "evidence/summaries/e0313n-fhstrip-ev-static.txt";
const SUM_M: &str = "evidence/summaries/e0313m-fhres-ev-static.txt";

// ── §0 摘要身份与检查计数 ──

#[test]
fn summary_identity_and_pass_counts() {
    assert_eq!(
        summary_sha256_lf(SUM_N),
        "8b13b2c8bfe58b57d7100426e30b670686114b819221de13121be6e6ae779a4d",
        "e0313n 摘要 sha256（LF 归一）＝登记双跑同哈希"
    );
    let n = load_summary_lf(SUM_N);
    assert!(n.contains("PASS 71/71"), "e0313n 检查计数");
    assert!(
        n.contains(
            "Game.dll sha256 = e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a OK"
        ),
        "e0313n 目标身份"
    );
    let m = load_summary_lf(SUM_M);
    assert!(m.contains("PASS 102/102"), "e0313m 检查计数");
    assert_eq!(
        summary_sha256_lf(SUM_M).split_at(8).0,
        "ff48de48",
        "e0313m 摘要 sha256 前缀＝登记双跑同哈希（FFRES-EV §B 结构钉来源）"
    );
}

// ── §1.1/§1.3 驱动链钉（E9 尾跳勘正锚＋薄包装字节钉） ──

#[test]
fn driver_chain_pins() {
    let n = load_summary_lf(SUM_N);
    // E9 尾跳站（§1.1：0x6f87b100 条带壳: 0x6f766817/E9）
    let line = line_with(&n, "0x6f87b100 条带壳:");
    assert!(
        line.contains("0x6f766817/E9"),
        "E9 尾跳站＝E8-only 普查盲区勘正锚: {line}"
    );
    let line = line_with(&n, "0x6f87a9d0 条带体:");
    assert!(
        line.contains("0x6f87b120/E8"),
        "体 E8 caller 恰一站: {line}"
    );
    assert_eq!(TAIL_JUMP_STATION, 0x6f76_6817, "尾跳站常量");
    assert_eq!(FN_STRIP_SHELL, 0x6f87_b100, "壳常量");
    assert_eq!(FN_STRIP_SUBMIT_BODY, 0x6f87_a9d0, "体常量");
    assert_eq!(SHELL_CALL_STATION, 0x6f87_b120, "壳逐记录调用站");
    // 薄包装字节钉（§1.3a [pin]）
    let pin = line_with(&n, "[pin] 0x6f766810 = ");
    assert!(
        pin.contains("e84bffffff8bc8e9e4481100"),
        "薄包装头字节钉: {pin}"
    );
    assert_eq!(FN_SHELL_THIN_WRAPPER, 0x6f76_6810, "薄包装常量");
    assert_eq!(
        THIN_WRAPPER_HEAD_BYTES,
        [0xe8, 0x4b, 0xff, 0xff, 0xff, 0x8b, 0xc8, 0xe9, 0xe4, 0x48, 0x11, 0x00],
        "call FUN_6f766760; mov ecx,eax; jmp FUN_6f87b100（§1.3a 全体 12 B）"
    );
}

// ── §2.1 有序 25 站机械转录 ──

/// 从摘要 §2.1 机械解析有序站对（`    0x… call 0x…` 形）。
fn parse_ordered_stations(n: &str) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    let mut in_block = false;
    for l in n.lines() {
        if l.contains("2.1 有序直接 call 序列") {
            in_block = true;
            continue;
        }
        if in_block {
            let t = l.trim();
            if t.starts_with("0x") && t.contains(" call 0x") {
                let mut it = t.split_whitespace();
                let station = it.next().unwrap();
                let callee = it.last().unwrap();
                out.push((u32_from_hex(station), u32_from_hex(callee)));
            } else if !out.is_empty() && !t.is_empty() && !t.starts_with("0x") {
                break;
            }
        }
    }
    assert_eq!(out.len(), 25, "§2.1 有序站数机械解析: {out:?}");
    out
}

fn u32_from_hex(s: &str) -> u32 {
    u32::from_str_radix(s.trim_start_matches("0x"), 16).expect("hex va")
}

#[test]
fn ordered_25_stations_transcribed() {
    let n = load_summary_lf(SUM_N);
    let parsed = parse_ordered_stations(&n);
    assert_eq!(STRIP_BODY_STATIONS.len(), 25, "产品站表站数");
    for (i, (station, callee)) in parsed.iter().enumerate() {
        let row = &STRIP_BODY_STATIONS[i];
        assert_eq!(row.station, *station, "站序 {i} 站址");
        assert_eq!(
            row.callee, *callee,
            "站序 {i} callee（原版地址 {station:#x}）"
        );
    }
    // 去重＝18 unique 且与谱表对合
    let mut uniq: Vec<u32> = STRIP_BODY_STATIONS.iter().map(|s| s.callee).collect();
    uniq.sort();
    uniq.dedup();
    assert_eq!(uniq.len(), 18, "25 站去重＝18 unique（勘正+3 后谱）");
    assert_eq!(STRIP_BODY_CALLEES.len(), 18, "谱表行数＝18 unique");
    for va in &uniq {
        assert!(
            STRIP_BODY_CALLEES.iter().any(|c| c.va == *va),
            "谱表覆盖 callee {va:#x}"
        );
    }
}

// ── §2.1b 尾段三站字节钉（谱勘正+3 锚） ──

#[test]
fn tail_three_byte_pins() {
    let n = load_summary_lf(SUM_N);
    let pins = [
        (
            "[pin] 0x6f87b0c5 = ",
            "e8568486ff",
            0x6f87_b0c5,
            0x6f0e_3520,
        ),
        (
            "[pin] 0x6f87b0ca = ",
            "e8a18586ff",
            0x6f87_b0ca,
            0x6f0e_3670,
        ),
        (
            "[pin] 0x6f87b0cf = ",
            "e8ec8586ff",
            0x6f87_b0cf,
            0x6f0e_36c0,
        ),
    ];
    for (key, bytes, station, callee) in pins {
        let line = line_with(&n, key);
        assert!(line.contains(bytes), "尾段字节钉 {key}: {line}");
        // 三站必在产品站表（勘正+3 后补登面）
        assert!(
            STRIP_BODY_STATIONS
                .iter()
                .any(|s| s.station == station && s.callee == callee),
            "尾段三站 {station:#x}→{callee:#x} 在站表"
        );
    }
}

// ── §2.3 callee 谱一跳分类（18 unique 逐行机械对拍） ──

/// 解析摘要 §2.3 一跳分类行：`FUN_… [0x…end) NB <xform|drawband|[thunk…]> callees=… IAT=-`
/// （thunk 行无 callees 字段＝`FUN_6f771f7a [thunk 6B] → <导入目标>` 形）。
fn parse_callee_rows(n: &str) -> Vec<(u32, u32, u16, &'static str, Vec<u32>)> {
    let mut out = Vec::new();
    for l in n.lines() {
        let t = l.trim();
        if !(t.starts_with("FUN_") && (t.contains("callees=") || t.contains("[thunk"))) {
            continue;
        }
        if t.contains("[thunk") && !t.contains("callees=") {
            // thunk 行：`FUN_… [thunk NB] → <target>（path=…）`
            let size: u16 = t
                .split("[thunk ")
                .nth(1)
                .unwrap()
                .split('B')
                .next()
                .unwrap()
                .trim()
                .parse()
                .expect("thunk size B");
            out.push((u32_from_hex(&t[4..12]), 0, size, "[thunk", Vec::new()));
            continue;
        }
        let va = u32_from_hex(&t[4..12]);
        let end = u32_from_hex(t.split('[').nth(1).unwrap().split(')').next().unwrap());
        let after_end = t.split(')').nth(1).unwrap().trim();
        let size: u16 = after_end
            .split('B')
            .next()
            .unwrap()
            .trim()
            .parse()
            .expect("size B");
        let class: &'static str = if after_end.contains("[thunk") {
            "[thunk"
        } else if after_end.contains("drawband") {
            "drawband"
        } else {
            "xform"
        };
        let callees: Vec<u32> = t
            .split("callees=")
            .nth(1)
            .unwrap()
            .split("IAT=")
            .next()
            .unwrap()
            .trim()
            .split(',')
            .filter(|s| s.starts_with("FUN_"))
            .map(|s| u32_from_hex(&s[4..12]))
            .collect();
        out.push((va, end, size, class, callees));
    }
    assert_eq!(out.len(), 18, "§2.3 一跳分类行数机械解析: {out:?}");
    out
}

#[test]
fn callee_spectrum_one_hop_classification() {
    let n = load_summary_lf(SUM_N);
    let doc = load_summary_lf("docs/evidence/e0313.md");
    let rows = parse_callee_rows(&n);
    for (va, end, size, class, callees) in rows {
        let row = STRIP_BODY_CALLEES
            .iter()
            .find(|c| c.va == va)
            .unwrap_or_else(|| panic!("谱表缺 callee {va:#x}"));
        assert_eq!(row.body_end, end, "callee {va:#x} 体界右端");
        assert_eq!(row.size, size, "callee {va:#x} 体字节数");
        match (class, &row.kind) {
            ("xform", StripCalleeKind::Xform { one_hop }) => {
                let expect: Vec<u32> = callees.clone();
                assert_eq!(*one_hop, expect.as_slice(), "callee {va:#x} 一跳状态核");
            }
            ("drawband", StripCalleeKind::DrawBandLeaf) => {
                assert!(callees.is_empty(), "drawband 叶体 callees=0: {va:#x}");
            }
            ("[thunk", StripCalleeKind::SqrtImportThunk) => {
                assert_eq!(va, FN_SQRT_IAT_THUNK, "thunk＝sqrt IAT 转发");
            }
            (c, k) => panic!("callee {va:#x} 分类错：摘要 {c:?} vs 产品 {k:?}"),
        }
    }
    // sqrt 导入触点（§2.3 IAT/thunk pin；path=FUN_6f87a9d0）
    let pin = line_with(&n, "FUN_6f87a9d0->FUN_6f771f7a");
    assert!(pin.contains(SQRT_IMPORT_TARGET), "sqrt 导入目标: {pin}");
    let thunk = STRIP_BODY_CALLEES
        .iter()
        .find(|c| c.va == FN_SQRT_IAT_THUNK)
        .unwrap();
    assert_eq!(thunk.size, 6, "thunk 6B");
    // GL 负结论带界（详情档 FHSTRIP §B：绘制带纵深 GL IAT 名零命中＝直呼闭包内无 GL 提交面）
    let neg = line_with(&doc, "GL IAT 名零命中");
    assert!(
        neg.contains("条带体直呼闭包内无 GL 提交面"),
        "GL 负结论: {neg}"
    );
    assert!(
        ABSENT_FACES.iter().any(|f| f.contains("GL 提交面汇合点")),
        "缺席面声明含 GL 汇合点沿留"
    );
}

// ── §2.6 门读站独占性（7 站全在条带体内） ──

#[test]
fn gate_reader_stations_exclusive_to_body() {
    let m = load_summary_lf(SUM_M);
    let line = line_with(&m, "GATE_6FBF16E8 0x6fbf16e8");
    assert!(line.contains(".text imm32 7 站"), "门读站计数: {line}");
    for st in GATE_READER_STATIONS {
        assert!(
            line.contains(&format!("{st:x}")),
            "门读站 {st:#x} 在 §2.6 行: {line}"
        );
        assert!(
            st >= FN_STRIP_SUBMIT_BODY && st < STRIP_BODY_END,
            "门读站 {st:#x} 在条带体 [0x6f87a9d0, 0x6f87b0f9)＝独占门"
        );
    }
    assert_eq!(
        GATE_READER_STATIONS[0], 0x6f87_aa4a,
        "首读站＝分派段后第一站"
    );
    assert_eq!(ADDR_STRIP_GATE, 0x6fbf_16e8, "门旗地址");
}

// ── e0313m §2.4 回调分派段结构站钉 ──

#[test]
fn callback_dispatch_structural_pins() {
    let m = load_summary_lf(SUM_M);
    let pins = [
        ("[pin] 0x6f87a9e1 = ", "8bb784000000", ST_CALLBACK_LOAD),
        ("[pin] 0x6f87a9e9 = ", "745e", ST_CALLBACK_NULL_SKIP),
        ("[pin] 0x6f87a9f6 = ", "8b8f88000000", ST_CTX_LOAD),
        ("[pin] 0x6f87aa1d = ", "ffd6", ST_CALLBACK_CALL),
        ("[pin] 0x6f87aa29 = ", "660fd607", ST_WRITEBACK_START_XY),
        ("[pin] 0x6f87aa3a = ", "660fd6470c", ST_WRITEBACK_END_XY),
        ("[pin] 0x6f87aa42 = ", "c7474801000000", ST_DIRTY_SET),
        ("[pin] 0x6f87aa49 = ", "a1e816bf6f", ST_GATE_READ),
    ];
    for (key, bytes, st) in pins {
        let line = line_with(&m, key);
        assert!(line.contains(bytes), "结构站 {key} 字节钉: {line}");
        assert_eq!(
            st,
            u32_from_hex(key.trim_start_matches("[pin] ").trim_end_matches(" = ")),
            "结构站常量 {key}"
        );
    }
}

// ── §2.2 恒等基装卸五站带钉实参（E-0295 事实㉑ 四站恒等实参） ──

#[test]
fn identity_basis_ops_pinned() {
    let n = load_summary_lf(SUM_N);
    let line = line_with(&n, "恒等基装卸五站");
    assert!(
        line.contains("0x6f87abb7/0x6f87b0d9→FUN_6f0e39e0")
            && line.contains("0x6f87abc1/0x6f87b0e3→FUN_6f0e3970")
            && line.contains("0x6f87b0ef→FUN_6f0e3950"),
        "五站对合: {line}"
    );
    let m = load_summary_lf(SUM_M);
    // E-0295 事实㉑ 四站实参（起始 0x6fbf16b8×2，收尾 0x6fbf16ec/0x6fbf171c）＝详情档原文
    let e295 = load_summary_lf("docs/evidence/e0295.md");
    let line = line_with(&e295, "四站实参均为静态恒等常量");
    assert!(
        line.contains("起始 0x6fbf16b8×2，收尾 0x6fbf16ec/0x6fbf171c"),
        "四站恒等实参（E-0295 事实㉑）: {line}"
    );
    // 起始两站共用源（§2.6 imm32 站含 abb3/abbd 两站）；收尾源 imm32 站对合。
    // 注意：§2.6 行的 IDENT_B/IDENT_A/IDENT_2 前缀＝探针按地址枚举的恒等对象标号，
    // 非基 A/B 槽位名；本断言只取站址（b0d5→39e0 基 B wrapper／b0df→3970 基 A
    // wrapper），wrapper 身份＝E-0295 事实㉑（39e0 全库 17 站／3970 全库 16 站）。
    let l_start = line_with(&m, "IDENT_B_6FBF16B8 0x6fbf16b8");
    assert!(
        l_start.contains("6f87abb3") && l_start.contains("6f87abbd"),
        "起始两站实参 imm32 站: {l_start}"
    );
    assert!(
        line_with(&m, "IDENT_A_6FBF16EC").contains("6f87b0d5"),
        "收尾基 B wrapper 源 imm32 站（b0d5）"
    );
    assert!(
        line_with(&m, "IDENT_2_6FBF171C").contains("6f87b0df"),
        "收尾基 A wrapper 源 imm32 站（b0df）"
    );
    // 第三恒等站 edx/ecx 钉（§2.3 转录行＋e0313n §2.2）
    let line = line_with(&m, "0x6f87b0e8");
    assert!(
        line.contains("mov edx, 0x6fbf177c"),
        "第三站 edx 源钉（§2.3 尾段转录）: {line}"
    );
    let line = line_with(&m, "0x6f87b0ed");
    assert!(line.contains("xor ecx, ecx"), "第三站 ecx=0 钉: {line}");
    assert!(
        line_with(&n, "恒等基装卸五站").contains("edx=0x6fbf177c, ecx=0"),
        "第三站实参（e0313n §2.2）"
    );
    assert_eq!(ADDR_IDENT_SRC_START, 0x6fbf_16b8);
    assert_eq!(ADDR_IDENT_SRC_END_BASE_B, 0x6fbf_16ec);
    assert_eq!(ADDR_IDENT_SRC_END_BASE_A, 0x6fbf_171c);
    assert_eq!(ADDR_IDENT_SRC_THIRD, 0x6fbf_177c);
    assert_eq!(IDENTITY_BASIS_OPS.len(), 5, "恒等装卸五站");
    assert_eq!(IDENTITY_BASIS_OPS[0].seq, 3);
    assert_eq!(IDENTITY_BASIS_OPS[0].callee, FN_BASE_B_WRAPPER);
    assert_eq!(IDENTITY_BASIS_OPS[0].src, ADDR_IDENT_SRC_START);
    assert_eq!(IDENTITY_BASIS_OPS[1].arg_form, IdentityArgForm::MovEcxSrc);
    assert_eq!(IDENTITY_BASIS_OPS[2].src, ADDR_IDENT_SRC_END_BASE_B);
    assert_eq!(IDENTITY_BASIS_OPS[3].src, ADDR_IDENT_SRC_END_BASE_A);
    assert_eq!(IDENTITY_BASIS_OPS[4].callee, FN_THIRD_IDENTITY);
    assert_eq!(
        IDENTITY_BASIS_OPS[4].arg_form,
        IdentityArgForm::MovEdxXorEcx
    );
    // 五站全在有序 25 站表内同址同目标
    for op in IDENTITY_BASIS_OPS {
        let row = STRIP_BODY_STATIONS
            .iter()
            .find(|s| s.station == op.station)
            .unwrap_or_else(|| panic!("恒等站 {:#x} 不在站表", op.station));
        assert_eq!(
            row.callee, op.callee,
            "恒等站 {:#x} callee 对合",
            op.station
        );
    }
}

// ── e0313m §2.5/§2.5b 记录槽位零初始化与装配体机制 ──

fn bare_record() -> war3::world_runtime::fx_env::lightning::LightningRecord {
    war3::world_runtime::fx_env::lightning::LightningRecord {
        start: [0.0, 0.0, 0.0],
        end: [100.0, 0.0, 0.0],
        avg_seg_len: 20.0,
        width: 10.0,
        color: 0xFF80_4020,
        noise_scale: 0.5,
        tex_coord_scale: 2.0,
        duration: 3.0,
        dirty: false,
        points: Vec::new(),
        verts_b: Vec::new(),
        uv: Vec::new(),
        index_words: Vec::new(),
        uv_phase: 0.0,
        texture_path: None,
        active: true,
        // E13b：ctor FUN_6f879ed0 站 0x6f879f7d/0x6f879f87 零初始化
        strip_slot80: 0,
        strip_callback: 0,
        strip_callback_ctx: 0,
    }
}

#[test]
fn assembler_mechanism_and_ctor_zero_init() {
    let m = load_summary_lf(SUM_M);
    // ctor 零初始化站（§2.5）
    let line = line_with(&m, "0x6f879f7d");
    assert!(
        line.contains("mov dword ptr [esi + 0x80], 0"),
        "ctor +0x80 零初始化站: {line}"
    );
    let line = line_with(&m, "0x6f879f87");
    assert!(
        line.contains("mov dword ptr [esi + 0x84], 0"),
        "ctor +0x84 零初始化站: {line}"
    );
    // 装配体头钉与写面（§2.5b）
    assert!(
        m.contains("[pin] 0x6f87b200 = 558bec8b4908"),
        "索引式装配体头钉"
    );
    assert!(m.contains("[pin] 0x6f87b210 = 8b0481"), "取记录站钉");
    assert!(m.contains("[pin] 0x6f87b213 = 89b088000000"), "写 ctx 站钉");
    assert!(
        m.contains("[pin] 0x6f87b219 = 899084000000"),
        "写 callback 站钉"
    );
    assert!(
        m.contains("[pin] 0x6f87b230 = 558bec8b5508"),
        "记录级装配体头钉"
    );
    assert_eq!(FN_ASSEMBLE_INDEXED, 0x6f87_b200);
    assert_eq!(FN_ASSEMBLE_PAIR, 0x6f87_b230);
    assert_eq!(ST_ASM_INDEXED_FETCH, 0x6f87_b210);
    assert_eq!(ST_ASM_INDEXED_CTX, 0x6f87_b213);
    assert_eq!(ST_ASM_INDEXED_CB, 0x6f87_b219);
    assert_eq!(ST_ASM_PAIR_CB, 0x6f87_b238);
    assert_eq!(ST_ASM_PAIR_CTX, 0x6f87_b241);
    let line = line_with(&m, "callers(FUN_6f87b200) = ['0x6f76f5af']");
    assert!(!line.is_empty(), "索引式装配体 E8 恰一站");
    assert_eq!(ASM_INDEXED_CALLER, 0x6f76_f5af);
    assert_eq!(FN_ASM_INDEXED_CALLER_HOST, 0x6f76_f5a0);

    // 产品装配机制：索引式（先写 ctx 后写 callback＝站序）
    let mut mgr = LightningManager::new();
    mgr.records.push(bare_record());
    assert!(mgr.install_strip_callback_indexed(0, 0xdead_beef, 0x1234_5678));
    let rec = &mgr.records[0];
    assert_eq!(rec.strip_callback_ctx, 0x1234_5678, "+0x88 ctx");
    assert_eq!(rec.strip_callback, 0xdead_beef, "+0x84 callback");
    assert_eq!(rec.strip_slot80, 0, "+0x80 保留槽＝零值承载（角色未定谳）");
    assert!(!mgr.install_strip_callback_indexed(9, 1, 1), "越界拒绝");
    // 记录级（{callback,ctx} 对拷）
    let mut rec = bare_record();
    rec.install_strip_callback_pair(0x1111_2222, 0x3333_4444);
    assert_eq!(
        (rec.strip_callback, rec.strip_callback_ctx),
        (0x1111_2222, 0x3333_4444)
    );
}

// ── §2.3 壳逆序遍历＋旗表跳过（骨架行为向量） ──

#[test]
fn shell_reverse_order_and_flag_skip() {
    // 壳全式（e0313m §2.3 转录）：[mgr+4] 计数逆序 dec、[mgr+0x28] 旗表 0 跳过、
    // [mgr+8] 数组逐条 call（站 0x6f87b120）
    let m = load_summary_lf(SUM_M);
    let line = line_with(&m, "0x6f87b113");
    assert!(line.contains("dec esi"), "逆序 dec: {line}");
    let line = line_with(&m, "0x6f87b114");
    assert!(
        line.contains("cmp dword ptr [eax + esi*4], 0"),
        "旗表读站: {line}"
    );
    let line = line_with(&m, "0x6f87b118");
    assert!(line.contains("je 0x6f87b125"), "0 跳过: {line}");
    let line = line_with(&m, "call 0x6f87a9d0");
    assert!(
        line.contains("0x6f87b120"),
        "逐记录调用站（§2.3 壳转录）: {line}"
    );
    assert_eq!(STRIP_SHELL_END, 0x6f87_b12b, "壳体界右端");
    assert_eq!(
        STRIP_BODY_END, 0x6f87_b0f9,
        "体界右端（b0f9 ret＋int3 padding）"
    );

    let mut recs = vec![bare_record(), bare_record(), bare_record()];
    recs[1].active = false; // 旗表 0 跳过
    let report = submit_strips(&mut recs, 0, None);
    // 逆序 dec：i=2→1→0；旗 0 跳过 i=1
    assert_eq!(
        report.visited,
        vec![2, 0],
        "逆序访问（emu M.order 同族遍历）"
    );
    assert_eq!(report.skipped, vec![1], "旗表 0 跳过");
    assert_eq!(report.gate_value, 0, "门值显式输入承载");
    // 每记录骨架 journal 形：Begin→(回调段)→GateRead→25 站→End
    let count = |pred: &dyn Fn(&LightningStripEvent) -> bool| {
        report.journal.iter().filter(|e| pred(e)).count()
    };
    let is_record_begin =
        |e: &LightningStripEvent| matches!(e, LightningStripEvent::RecordBegin { .. });
    let is_gate = |e: &LightningStripEvent| matches!(e, LightningStripEvent::GateRead { .. });
    assert_eq!(count(&is_record_begin), 2, "每访问记录一次 Begin");
    assert_eq!(count(&is_gate), 2, "每记录一次门读站观测量");
}

// ── §2.4 回调分派段骨架行为（写回面＋脏位回置／跳过／缺席三支） ──

#[test]
fn callback_dispatch_write_back_dirty_and_absent() {
    // 分派＋resolver 命中：x,y 写回两 movq 面＋[rec+0x48]=1；z 不动
    let mut recs = vec![bare_record()];
    recs[0].install_strip_callback_pair(0xabcd_1234, 0x77);
    recs[0].start[2] = 11.0;
    recs[0].end[2] = 22.0;
    let mut called: Vec<(u32, u32)> = Vec::new();
    let mut resolver = |token: u32, ctx: u32, out: &mut StripEndpointPair| {
        called.push((token, ctx));
        out.start_xy = [1.0, 2.0];
        out.end_xy = [3.0, 4.0];
    };
    let report = submit_strips(&mut recs, 0x1, Some(&mut resolver));
    assert_eq!(called, vec![(0xabcd_1234, 0x77)], "分派站 ecx=ctx 形");
    assert_eq!(recs[0].start[0..2], [1.0, 2.0], "写回 [rec..+8)＝start.x,y");
    assert_eq!(
        recs[0].end[0..2],
        [3.0, 4.0],
        "写回 [rec+0xc..+0x14)＝end.x,y"
    );
    assert_eq!(recs[0].start[2], 11.0, "z 写回站未转录＝缺席不动 z");
    assert_eq!(recs[0].end[2], 22.0, "z 写回站未转录＝缺席不动 z");
    assert!(recs[0].dirty, "0x6f87aa42 mov dword [rec+0x48],1");
    assert!(report.journal.iter().any(|e| matches!(
        e,
        LightningStripEvent::CallbackDispatch {
            token: 0xabcd_1234,
            ctx: 0x77,
            ..
        }
    )));

    // 回调空→跳过分派直达门（je 0x6f87aa49）：端点/脏位零触碰
    let mut recs = vec![bare_record()];
    recs[0].start[0] = 9.0;
    recs[0].end[1] = 8.0;
    let report = submit_strips(&mut recs, 0, None);
    assert_eq!(recs[0].start[0], 9.0, "跳过支端点不变");
    assert_eq!(recs[0].end[1], 8.0, "跳过支端点不变");
    assert!(!recs[0].dirty, "跳过支不置脏");
    assert!(
        report
            .journal
            .iter()
            .any(|e| matches!(e, LightningStripEvent::CallbackSkip { .. })),
        "CallbackSkip 事件"
    );

    // token 置位而产品无变换体＝缺席登记（不写回、不清脏、不猜变换）
    let mut recs = vec![bare_record()];
    recs[0].install_strip_callback_pair(0xfeed_face, 0x99);
    recs[0].dirty = false;
    recs[0].start[0] = 7.0;
    let report = submit_strips(&mut recs, 0, None);
    assert_eq!(recs[0].start[0], 7.0, "缺席支端点不变");
    assert!(!recs[0].dirty, "缺席支不置脏（非引擎复刻面）");
    assert!(report.journal.iter().any(|e| matches!(
        e,
        LightningStripEvent::CallbackDispatchAbsentBody {
            token: 0xfeed_face,
            ctx: 0x99,
            ..
        }
    )));
}

// ── §2.1 站序 trace journal（恒等装卸站取代普通站事件） ──

#[test]
fn station_trace_journal_order() {
    let mut recs = vec![bare_record()];
    let report = submit_strips(&mut recs, 0, None);
    let mut station_events: Vec<(u8, u32, u32)> = Vec::new();
    for e in &report.journal {
        match e {
            LightningStripEvent::StationCall {
                seq,
                station,
                callee,
            } => {
                station_events.push((*seq, *station, *callee));
            }
            LightningStripEvent::IdentityBasis {
                seq,
                station,
                callee,
                ..
            } => {
                station_events.push((*seq, *station, *callee));
            }
            _ => {}
        }
    }
    assert_eq!(station_events.len(), 25, "每记录 25 站 trace");
    for (i, (seq, station, callee)) in station_events.iter().enumerate() {
        let row = &STRIP_BODY_STATIONS[i];
        assert_eq!(*seq as usize, i, "trace 序号连续");
        assert_eq!(*station, row.station, "trace 站址 {i}");
        assert_eq!(*callee, row.callee, "trace callee {i}");
    }
    // 恒等装卸五站以 IdentityBasis 事件承载（带钉源地址）
    let identity_seqs: Vec<u8> = report
        .journal
        .iter()
        .filter_map(|e| match e {
            LightningStripEvent::IdentityBasis { seq, src, .. } => Some((*seq, *src)),
            _ => None,
        })
        .map(|(seq, _)| seq)
        .collect();
    assert_eq!(identity_seqs, vec![3, 4, 22, 23, 24], "恒等五站 seq");
    assert!(
        report.journal.iter().any(|e| matches!(
            e,
            LightningStripEvent::IdentityBasis { src, arg_form: IdentityArgForm::MovEdxXorEcx, .. }
                if *src == ADDR_IDENT_SRC_THIRD
        )),
        "第三恒等站 edx/ecx 形"
    );
}

// ── 显式缺席登记面（E13c/E13d 档面沿留不越证） ──

#[test]
fn absent_faces_declared() {
    // 详情档产品边界原句（e0313.md FHSTRIP §B「产品边界」）
    let doc = load_summary_lf("docs/evidence/e0313.md");
    let line = line_with(&doc, "绘制序列业务命名");
    assert!(
        line.contains("沿留不越证") || line.contains("＝沿留不越证"),
        "详情档「业务命名沿留不越证」: {line}"
    );
    // 缺席面七项关键 token 在产品声明中逐项可查
    let keys = [
        "分支迷宫",
        "顶点数学叶体",
        "回调体变换业务",
        "z 分量写回站",
        "恒等矩阵 48B",
        "GL 提交面汇合点",
        "驱动宿主运行期接线",
    ];
    for k in keys {
        assert!(
            ABSENT_FACES.iter().any(|f| f.contains(k)),
            "缺席面声明缺「{k}」"
        );
    }
}
