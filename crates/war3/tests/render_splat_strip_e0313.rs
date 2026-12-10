//! E-0313 增补（FHRES-EV §B〔E13b〕×FHSTRIP-EV §B〔E13d〕×SPLAT-STRIP-EV2
//! §A–§H〔E13e/E13f/E13g〕）**条带提交侧消费**验收套件（2026-12-10 SPLAT-STRIP-W
//! 世界渲染线纯消费写码窗台账 w44 第 58 轮＋SPLAT-STRIP-W2 第 60 轮增补；
//! 零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读）。
//!
//! 权威面：`docs/evidence/e0313.md` 增补（FHRES-EV）§B＋增补（FHSTRIP-EV）§B
//! ＋增补（SPLAT-STRIP-EV2）§A–§H＋契约增量表 E13c/E13d/E13e/E13f/E13g 行
//! ＋E-0295 事实⑭/㉑（恒等行常量＋基 A/B wrapper 身份与四站恒等实参）。
//! 验收向量：`evidence/summaries/e0313n-fhstrip-ev-static.txt`（71/71，sha256
//! `8b13b2c8…79a4d`）＋`evidence/summaries/e0313m-fhres-ev-static.txt`（102/102，
//! sha256 `ff48de48…9480`）＋`evidence/summaries/e0313o-splatstrip-ev2-static.txt`
//! （52/52，sha256 `40a0126a…54ace`）。模型来源＝探针
//! `evidence/parsers/probe_e0313n_fhstrip_ev_static.py`＋`probe_e0313m_fhres_ev_static.py`
//! ＋`probe_e0313o_splatstrip_ev2_static.py`；钉值机械引用／站序谱表机械转录；
//! E13f 数学向量＝e0313o §4 体转录逐指令序独立推演（python f32 每步舍入预推，
//! 期望值不取自本实现输出）；产品边界与缺席登记面见 `render/lightning_strip.rs`
//! 头契约与任务记录 `.zcode/plans/render-splat-strip-w2-20261210.md`
//! （sqrt 精度/站间 mov/回调实现体/状态带 op/槽消费序沿留不猜测）。

#![allow(dead_code)]

mod common;

use std::path::Path;

use common::sha256;
use war3::render::lightning_strip::{
    matrix_point_xform, submit_strips, translate_column_accum, GateFillBlock, IdentityArgForm,
    LightningStripEvent, StripCalleeKind, StripEndpointPair, StripIdentityBasis, ABSENT_FACES,
    ADDR_IDENT_ROW_CONST, ADDR_IDENT_SRC_END_BASE_A, ADDR_IDENT_SRC_END_BASE_B,
    ADDR_IDENT_SRC_START, ADDR_IDENT_SRC_THIRD, ADDR_STRIP_GATE, ASM_INDEXED_CALLER,
    DATA_RAW_TAIL_VA, DEVICE_VT_SLOTS, FN_ASM_INDEXED_CALLER_HOST, FN_ASSEMBLE_INDEXED,
    FN_ASSEMBLE_PAIR, FN_BASE_A_WRAPPER, FN_BASE_B_WRAPPER, FN_RESOLVER_SHELL,
    FN_SETTER_38_INDEXED, FN_SETTER_38_REC, FN_SETTER_ASL_18, FN_SHELL_THIN_WRAPPER,
    FN_SISTER_SHELL, FN_SQRT_IAT_THUNK, FN_STRIP_SHELL, FN_STRIP_SUBMIT_BODY, FN_THIRD_IDENTITY,
    GATE_FILL_BLOCKS, GATE_READ_STATION, GATE_VALUE_STATIONS, IDENTITY_BASIS_OPS, IDENT_ROW_CONST,
    OUT_BUF_OFFSETS, RECORD_WRITEBACK_OFFSETS, SHELL_CALL_STATION, SQRT_IMPORT_TARGET,
    STRIP_BODY_CALLEES, STRIP_BODY_END, STRIP_BODY_STATIONS, STRIP_SHELL_END, ST_ASM_INDEXED_CB,
    ST_ASM_INDEXED_CTX, ST_ASM_INDEXED_FETCH, ST_ASM_PAIR_CB, ST_ASM_PAIR_CTX, ST_CALLBACK_CALL,
    ST_CALLBACK_LOAD, ST_CALLBACK_NULL_SKIP, ST_CTX_LOAD, ST_DIRTY_SET, ST_GATE_READ,
    ST_MAZE_TAIL_BASE_A_LOAD, ST_WRITEBACK_END_XY, ST_WRITEBACK_END_Z, ST_WRITEBACK_START_XY,
    ST_WRITEBACK_START_Z, ST_Z_BUFFER_LOAD_END, ST_Z_BUFFER_LOAD_START, TAIL_JUMP_STATION,
    THIN_WRAPPER_HEAD_BYTES,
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
const SUM_O: &str = "evidence/summaries/e0313o-splatstrip-ev2-static.txt";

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
    // E13e/E13f/E13g 权威摘要（SPLAT-STRIP-EV2）
    assert_eq!(
        summary_sha256_lf(SUM_O),
        "40a0126a86abfb61291136930ed396154d1751ec7648253543d784d4fff54ace",
        "e0313o 摘要 sha256（LF 归一）＝登记双跑同哈希"
    );
    let o = load_summary_lf(SUM_O);
    assert!(o.contains("PASS 52/52"), "e0313o 检查计数");
    assert!(
        o.contains(
            "Game.dll sha256 = e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a OK"
        ),
        "e0313o 目标身份"
    );
    // REA job 原始输出登记（EV2 首部行）
    let head = line_with(
        &o,
        "REA job 读数 spool/out-20261210123147-vtxleaf-pvpk.json",
    );
    assert!(
        head.contains("ev_3a23c002"),
        "叶体 asm 通道 evidence_id: {head}"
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

// ── E13e §A 门值站分类＋六槽惰性填充门序（EV2 §1.2/§1.4/§1.5/§1.6 机械对拍） ──

/// 解析 e0313o §1.2 门迷宫段逐指令行（`    0x…  mnemonic` 形）→ (地址, 指令文本)。
fn parse_maze_block(o: &str) -> Vec<(u32, String)> {
    let mut out = Vec::new();
    let mut in_block = false;
    for l in o.lines() {
        if l.contains("1.2 门迷宫段") {
            in_block = true;
            continue;
        }
        if in_block && l.contains("1.3 记录基") {
            break;
        }
        if in_block {
            let t = l.trim();
            if let Some(rest) = t.strip_prefix("0x") {
                if let Some(sp) = rest.find(char::is_whitespace) {
                    if let Ok(a) = u32::from_str_radix(&rest[..sp], 16) {
                        out.push((a, rest[sp..].trim().to_string()));
                    }
                }
            }
        }
    }
    assert!(!out.is_empty(), "§1.2 门迷宫段机械解析空");
    out
}

#[test]
fn gate_value_stations_and_fill_blocks_e13e() {
    // e0313m 值站表 7 站全在体内（总计数勘正前原行维持）
    let m = load_summary_lf(SUM_M);
    let line = line_with(&m, "GATE_6FBF16E8 0x6fbf16e8");
    assert!(line.contains(".text imm32 7 站"), "门值站计数: {line}");
    for st in GATE_VALUE_STATIONS {
        assert!(
            line.contains(&format!("{st:x}")),
            "门值站 {st:#x} 在 §2.6 行: {line}"
        );
        assert!(
            st >= FN_STRIP_SUBMIT_BODY && st < STRIP_BODY_END,
            "门值站 {st:#x} 在条带体 [0x6f87a9d0, 0x6f87b0f9)＝独占门"
        );
    }
    assert_eq!(ADDR_STRIP_GATE, 0x6fbf_16e8, "门旗地址");
    // EV2 §1.4 分类勘正：读站恰 1＋回写站 6
    let o = load_summary_lf(SUM_O);
    let l_head = line_with(&o, "1.4 门旗值站分类");
    assert!(
        l_head.contains("读站恰 1") && l_head.contains("回写站 6"),
        "读站恰 1 分类: {l_head}"
    );
    let l_read = line_with(&o, "读站（mov eax,[gate]）＝0x6f87aa49");
    assert_eq!(GATE_READ_STATION, 0x6f87_aa49);
    assert_eq!(ST_GATE_READ, GATE_READ_STATION);
    let l_wb = line_with(&o, "回写站（mov [gate],eax＝a3 形）＝");
    for st in [
        0x6f87_aa63u32,
        0x6f87_aa99,
        0x6f87_aacf,
        0x6f87_ab05,
        0x6f87_ab3b,
        0x6f87_ab71,
    ] {
        assert!(
            l_wb.contains(&format!("{st:x}")),
            "回写站 {st:#x} 在 §1.4 行: {l_wb}"
        );
    }
    // 常量源字节钉（§1.6）→ IDENT_ROW_CONST
    let pin = line_with(&o, "[pin] 0x6f95ac20 = ");
    assert!(
        pin.contains("0000803f000000000000000000000000"),
        "常量源字节钉: {pin}"
    );
    assert_eq!(ADDR_IDENT_ROW_CONST, 0x6f95_ac20);
    assert_eq!(
        IDENT_ROW_CONST,
        [f32::from_bits(0x3f80_0000), 0.0, 0.0, 0.0],
        "常量源 f32 判读＝{{1.0, 0, 0, 0}}"
    );
    // 迷宫尾站
    let l_tail = line_with(&o, "0x6f87ab92  mov ecx, 0x6fbf16ec");
    assert!(!l_tail.is_empty(), "迷宫尾站转录行");
    assert_eq!(ST_MAZE_TAIL_BASE_A_LOAD, 0x6f87_ab92);
    // §1.2 逐指令机械分组 → 六填充块全字段对拍
    let toks = parse_maze_block(&o);
    let mut blocks: Vec<(u32, u32, u32, Vec<u32>, bool)> = Vec::new(); // (bit, test, or, movups 目标, 回写)
    for (a, ins) in &toks {
        if ins.starts_with("test al,") {
            let bit = u32::from_str_radix(
                ins.trim_start_matches("test al,")
                    .trim()
                    .trim_start_matches("0x"),
                16,
            )
            .expect("test bit");
            blocks.push((bit, *a, 0, Vec::new(), false));
        } else if ins.starts_with("or eax,") {
            let last = blocks.last_mut().expect("or 前必有 test");
            last.2 = *a;
        } else if ins.starts_with("movups xmmword ptr [") {
            let tgt = u32::from_str_radix(
                ins.trim_start_matches("movups xmmword ptr [0x")
                    .split(']')
                    .next()
                    .unwrap(),
                16,
            )
            .expect("movups 目标");
            blocks.last_mut().expect("movups 前必有 test").3.push(tgt);
        } else if ins.starts_with("mov dword ptr [0x6fbf16e8], eax") {
            blocks.last_mut().expect("回写前必有 test").4 = true;
        }
    }
    assert_eq!(blocks.len(), 6, "§1.2 机械分组＝六填充块: {blocks:?}");
    assert_eq!(GATE_FILL_BLOCKS.len(), 6);
    let mut or_bits_seen = 0u32;
    for (i, (bit, test, or, movups, wb)) in blocks.iter().enumerate() {
        let blk = &GATE_FILL_BLOCKS[i];
        assert_eq!(blk.slot, i, "块序＝槽序");
        assert_eq!(blk.bit, *bit, "块 {i} 门位");
        assert_eq!(blk.test_station, *test, "块 {i} test 站");
        assert_eq!(blk.or_station, *or, "块 {i} or 站");
        assert!(wb, "块 {i} 回写站在 §1.2 在档");
        assert_eq!(
            blk.writeback_station,
            or + 0xa,
            "块 {i} 回写站＝or+0xa（站距机械核）"
        );
        assert_eq!(movups.len(), 3, "块 {i} movups×3");
        assert_eq!(blk.movups_stations.len(), 3);
        assert_eq!(
            blk.slot_addr, movups[0],
            "块 {i} 槽首行写址＝首个 movups 目标"
        );
        assert_eq!(
            blk.movups_stations[1],
            blk.movups_stations[0] + 0x13,
            "块 {i} row1 movups 站距"
        );
        assert_eq!(
            blk.movups_stations[2],
            blk.movups_stations[1] + 0xe,
            "块 {i} row2 movups 站距"
        );
        for (k, tgt) in movups.iter().enumerate() {
            assert_eq!(
                blk.slot_addr + 0x10 * k as u32,
                *tgt,
                "块 {i} row{k} 目标＝槽首+0x10·{k}"
            );
        }
        or_bits_seen |= blk.bit;
    }
    assert_eq!(or_bits_seen, 0x3f, "六门位并集＝bit0..bit5 全位图");
    // 六槽首行写址谱（§A：16b8/16ec/171c/174c/177c/17ac）
    assert_eq!(
        GATE_FILL_BLOCKS.map(|b| b.slot_addr),
        [
            0x6fbf_16b8,
            0x6fbf_16ec,
            0x6fbf_171c,
            0x6fbf_174c,
            0x6fbf_177c,
            0x6fbf_17ac
        ],
        "六槽首行写址"
    );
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

// ── E13e §B z 写回站＋E13g 注记升级锚（EV2 §1.1/§1.3/§2.1/§2.4/§3 机械对拍） ──

#[test]
fn z_writeback_and_e13g_anchors() {
    let o = load_summary_lf(SUM_O);
    // z 写回站恰两条（§1.1 全转录＋§1.3 普查双域）
    let l1 = line_with(&o, "0x6f87aa33  mov dword ptr [edi + 8], eax");
    assert!(!l1.is_empty(), "start.z 写回站转录行");
    let l2 = line_with(&o, "0x6f87aa3f  mov dword ptr [edi + 0x14], eax");
    assert!(!l2.is_empty(), "end.z 写回站转录行");
    let census = line_with(&o, "1.3 记录基 [edi+X] 写站普查");
    assert!(census.contains("z 写回定谳"), "普查节题: {census}");
    assert!(o.contains("0x6f87aa33 mov dword ptr [edi + 8], eax"));
    assert!(o.contains("0x6f87aa3f mov dword ptr [edi + 0x14], eax"));
    assert_eq!(ST_WRITEBACK_START_Z, 0x6f87_aa33);
    assert_eq!(ST_WRITEBACK_END_Z, 0x6f87_aa3f);
    // 出参预置装填站（z 槽位）
    assert!(o.contains("0x6f87a9fc  mov dword ptr [esp + 0x44], eax"));
    assert!(o.contains("0x6f87aa03  mov dword ptr [esp + 0x38], eax"));
    assert_eq!(ST_Z_BUFFER_LOAD_START, 0x6f87_a9fc);
    assert_eq!(ST_Z_BUFFER_LOAD_END, 0x6f87_aa03);
    // 分派协议（详情档 §B：edx=&[esp+0x3c]／栈=&[esp+0x30]）
    let doc = load_summary_lf("docs/evidence/e0313.md");
    let l_buf = line_with(&doc, "edx=&[esp+0x3c]＝start 出参缓冲");
    assert!(
        l_buf.contains("z @0x44") && l_buf.contains("0x38"),
        "分派协议: {l_buf}"
    );
    assert_eq!(OUT_BUF_OFFSETS, (0x3c, 0x44, 0x30, 0x38));
    // 记录基写站普查恰五站 {0x0,0x8,0xc,0x14,0x48}（详情档 §B 原句）
    let l_c = line_with(&doc, "写站普查＝恰 {0x0,0x8,0xC,0x14,0x48} 五站完备");
    assert!(!l_c.is_empty(), "五站完备枚举行: {l_c}");
    assert_eq!(RECORD_WRITEBACK_OFFSETS, [0x0, 0x8, 0xc, 0x14, 0x48]);
    // E13g setter 域谱（§3.2b 全转录行）
    assert!(o.contains("0x6f87b1b8  movss dword ptr [ecx + 0x18], xmm0"));
    assert!(o.contains("0x6f87b1bd  mov dword ptr [ecx + 0x48], 1"));
    assert!(o.contains("0x6f87b1d6  mov dword ptr [ecx + 0x38], eax"));
    assert!(o.contains("0x6f87b1ef  mov dword ptr [ecx + 0x38], eax"));
    assert_eq!(
        FN_SETTER_ASL_18, 0x6f87_b1b0,
        "+0x18 setter（AvgSegLen＋自带置脏）"
    );
    assert_eq!(FN_SETTER_38_REC, 0x6f87_b1d0);
    assert_eq!(FN_SETTER_38_INDEXED, 0x6f87_b1e0);
    // resolver/sister 柄壳（§3.1/§3.2 全转录）
    assert!(
        o.contains("0x6f76f5af  call 0x6f87b200"),
        "resolver→索引式装配"
    );
    assert!(
        o.contains("0x6f76f593  call 0x6f87b1e0"),
        "sister→索引级 setter"
    );
    assert!(o.contains("0x6f76f5b5  ret 4"), "resolver ret 4");
    assert_eq!(FN_RESOLVER_SHELL, 0x6f76_f5a0);
    assert_eq!(FN_SISTER_SHELL, 0x6f76_f580);
    assert_eq!(ASM_INDEXED_CALLER, 0x6f76_f5af);
    // wrapper vt 谱（§2.4：call [eax+0x5c]/[eax+0x50]/[eax+0x54]）
    assert!(o.contains("call dword ptr [eax + 0x5c]"));
    assert!(o.contains("call dword ptr [eax + 0x50]"));
    assert!(o.contains("call dword ptr [eax + 0x54]"));
    assert_eq!(DEVICE_VT_SLOTS, (0x50, 0x54, 0x58, 0x5c));
    assert_eq!(FN_BASE_A_WRAPPER, 0x6f0e_3970);
    assert_eq!(FN_BASE_B_WRAPPER, 0x6f0e_39e0);
    assert_eq!(FN_THIRD_IDENTITY, 0x6f0e_3950);
    // 基区物理形态（§2.1 文件映射尾 0x6fbb8000；详情档 §D「BSS 型零页」原句）
    let l_phys = line_with(&o, "文件映射尾=0x6fbb8000");
    assert!(l_phys.contains("rawsz=0x5f000"), "物理形态: {l_phys}");
    let l_bss = line_with(&doc, "全在未初始化尾＝BSS 型零页");
    assert!(l_bss.contains("0x6fbb8000"), "BSS 零页原句: {l_bss}");
    assert_eq!(DATA_RAW_TAIL_VA, 0x6fbb_8000);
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
    let mut basis = StripIdentityBasis::default();
    let report = submit_strips(&mut recs, &mut basis, None);
    // 逆序 dec：i=2→1→0；旗 0 跳过 i=1
    assert_eq!(
        report.visited,
        vec![2, 0],
        "逆序访问（emu M.order 同族遍历）"
    );
    assert_eq!(report.skipped, vec![1], "旗表 0 跳过");
    assert_eq!(
        report.gate_value, 0x3f,
        "门旗末值＝六位全置（首记录体惰性填充后）"
    );
    // 每记录骨架 journal 形：Begin→(回调段)→GateRead→(GateFill×k)→25 站→End
    let count = |pred: &dyn Fn(&LightningStripEvent) -> bool| {
        report.journal.iter().filter(|e| pred(e)).count()
    };
    let is_record_begin =
        |e: &LightningStripEvent| matches!(e, LightningStripEvent::RecordBegin { .. });
    let is_gate = |e: &LightningStripEvent| matches!(e, LightningStripEvent::GateRead { .. });
    assert_eq!(count(&is_record_begin), 2, "每访问记录一次 Begin");
    assert_eq!(count(&is_gate), 2, "每记录体各读门旗一次（EV2 §1.4）");
}

// ── §2.4 回调分派段骨架行为（写回面＋脏位回置／跳过／缺席三支） ──

#[test]
fn callback_dispatch_write_back_dirty_and_absent() {
    // 分派＋resolver 命中：出参预置→全 6 浮点写回（两 movq＋两 mov z）＋[rec+0x48]=1
    let mut recs = vec![bare_record()];
    recs[0].install_strip_callback_pair(0xabcd_1234, 0x77);
    recs[0].start = [10.0, 20.0, 11.0];
    recs[0].end = [30.0, 40.0, 22.0];
    let mut called: Vec<(u32, u32)> = Vec::new();
    let mut resolver = |token: u32, ctx: u32, out: &mut StripEndpointPair| {
        called.push((token, ctx));
        // 出参预置断言（装填站 0x6f87a9f2/a9fc/aa11/aa03 面：两端点全值先入缓冲）
        assert_eq!(out.start, [10.0, 20.0, 11.0], "start 出参预置＝记录现值");
        assert_eq!(out.end, [30.0, 40.0, 22.0], "end 出参预置＝记录现值");
        out.start = [1.0, 2.0, 30.0];
        out.end = [3.0, 4.0, 60.0];
    };
    let mut basis = StripIdentityBasis::default();
    let report = submit_strips(&mut recs, &mut basis, Some(&mut resolver));
    assert_eq!(called, vec![(0xabcd_1234, 0x77)], "分派站 ecx=ctx 形");
    // 写回面＝记录基五站 {0x0,0x8,0xc,0x14,0x48}
    assert_eq!(
        recs[0].start[0..2],
        [1.0, 2.0],
        "0x6f87aa29 movq [rec..+8)＝start.x,y"
    );
    assert_eq!(
        recs[0].start[2], 30.0,
        "0x6f87aa33 mov [rec+8]＝start.z（E13e 勘正消费）"
    );
    assert_eq!(
        recs[0].end[0..2],
        [3.0, 4.0],
        "0x6f87aa3a movq [rec+0xc..+0x14)＝end.x,y"
    );
    assert_eq!(
        recs[0].end[2], 60.0,
        "0x6f87aa3f mov [rec+0x14]＝end.z（E13e 勘正消费）"
    );
    assert!(recs[0].dirty, "0x6f87aa42 mov dword [rec+0x48],1");
    assert!(report.journal.iter().any(|e| matches!(
        e,
        LightningStripEvent::CallbackDispatch {
            token: 0xabcd_1234,
            ctx: 0x77,
            ..
        }
    )));

    // 回调空→跳过分派直达门（je 0x6f87aa49）：端点（含 z）/脏位零触碰
    let mut recs = vec![bare_record()];
    recs[0].start = [9.0, 0.0, 5.0];
    recs[0].end = [0.0, 8.0, 6.0];
    let mut basis = StripIdentityBasis::default();
    let report = submit_strips(&mut recs, &mut basis, None);
    assert_eq!(recs[0].start, [9.0, 0.0, 5.0], "跳过支端点不变（含 z）");
    assert_eq!(recs[0].end, [0.0, 8.0, 6.0], "跳过支端点不变（含 z）");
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
    recs[0].start = [7.0, 0.0, 3.0];
    let mut basis = StripIdentityBasis::default();
    let report = submit_strips(&mut recs, &mut basis, None);
    assert_eq!(recs[0].start, [7.0, 0.0, 3.0], "缺席支端点不变（含 z）");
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
    let mut basis = StripIdentityBasis::default();
    let report = submit_strips(&mut recs, &mut basis, None);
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

// ── 显式缺席登记面（E13e/E13f/E13g 消费后余额＝EV2 §G 沿留不越证） ──

#[test]
fn absent_faces_declared() {
    // 详情档产品边界原句（e0313.md FHSTRIP §B「产品边界」）
    let doc = load_summary_lf("docs/evidence/e0313.md");
    let line = line_with(&doc, "绘制序列业务命名");
    assert!(
        line.contains("沿留不越证") || line.contains("＝沿留不越证"),
        "详情档「业务命名沿留不越证」: {line}"
    );
    // EV2 六项定谳面已销案：不得再以缺席面出现（resolver 实现体「体未 dump」为 §G4 合法沿留，不在此列）
    for resolved in ["分支迷宫", "z 分量写回站未转录", "48B 值未字节 dump"] {
        assert!(
            ABSENT_FACES.iter().all(|f| !f.contains(resolved)),
            "已定谳面「{resolved}」仍在缺席声明中"
        );
    }
    // EV2 §G 余额七项关键 token 在产品声明中逐项可查
    let keys = [
        "sqrt 精度路径",
        "站间 mov 级状态装载角色",
        "恒等基槽消费序映射",
        "状态带 callee op 语义",
        "回调 esi 目标实现体",
        "[rec+0x38] 域业务名",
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

// ── E13e §A 门序行为（六槽惰性恒等填充＝填一次永跳） ──

#[test]
fn gate_fill_sequence_and_identity_basis() {
    // 基区缺省＝BSS 零页形态（E13g §D：.data 未初始化尾＝PE 文件零初始字节）
    let mut basis = StripIdentityBasis::default();
    assert_eq!(basis.gate, 0);
    assert!(basis.slots.iter().all(|s| s.iter().all(|&v| v == 0.0)));
    // 两记录：首记录体填六槽（门位 0→逐块填充），次记录读 0x3f 零填充
    let mut recs = vec![bare_record(), bare_record()];
    let report = submit_strips(&mut recs, &mut basis, None);
    let gate_fills: Vec<(usize, u32, u32)> = report
        .journal
        .iter()
        .filter_map(|e| match e {
            LightningStripEvent::GateFill {
                slot,
                bit,
                slot_addr,
            } => Some((*slot, *bit, *slot_addr)),
            _ => None,
        })
        .collect();
    assert_eq!(
        gate_fills,
        vec![
            (0, 1, 0x6fbf_16b8),
            (1, 2, 0x6fbf_16ec),
            (2, 4, 0x6fbf_171c),
            (3, 8, 0x6fbf_174c),
            (4, 0x10, 0x6fbf_177c),
            (5, 0x20, 0x6fbf_17ac),
        ],
        "门序＝bit0..bit5 逐块填充（GATE_FILL_BLOCKS 序）"
    );
    assert_eq!(report.gate_value, 0x3f, "填充后门旗＝六位全置");
    // journal 形：壳逆序处理（i=1 先行＝其体惰性填充全部六槽）；i=0 体读 0x3f 零填充
    let second_body = report
        .journal
        .iter()
        .position(|e| matches!(e, LightningStripEvent::RecordBegin { index: 0 }))
        .expect("第二处理记录（index 0）Begin");
    let reads: Vec<u32> = report
        .journal
        .iter()
        .filter_map(|e| match e {
            LightningStripEvent::GateRead { value } => Some(*value),
            _ => None,
        })
        .collect();
    assert_eq!(
        reads,
        vec![0, 0x3f],
        "读序＝先处理体 0／后处理体 0x3f（惰性可见）"
    );
    let fills_before_second: usize = report.journal[..second_body]
        .iter()
        .filter(|e| matches!(e, LightningStripEvent::GateFill { .. }))
        .count();
    assert_eq!(
        fills_before_second, 6,
        "全部填充发生在先处理记录体（逆序首体＝index 1）"
    );
    // 恒等基区值（E13g §D：movups×3 同常量三写＝平铺 [1,0,0,0]×3
    // ＝3×4 列主序恒等，物理序列字节级钉）
    let ident: [f32; 12] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0];
    for s in &basis.slots {
        assert_eq!(*s, ident, "槽＝恒等阵平铺（列主序 col0..col3）");
    }
    assert_eq!(&ident[0..3], &[1.0, 0.0, 0.0], "col0");
    assert_eq!(&ident[3..6], &[0.0, 1.0, 0.0], "col1");
    assert_eq!(&ident[6..9], &[0.0, 0.0, 1.0], "col2");
    assert_eq!(&ident[9..12], &[0.0, 0.0, 0.0], "平移列");
    // 填一次永跳：第二次 submit 零 GateFill
    let report2 = submit_strips(&mut recs, &mut basis, None);
    assert!(
        report2
            .journal
            .iter()
            .all(|e| !matches!(e, LightningStripEvent::GateFill { .. })),
        "第二次提交零填充（位 1 已填全跳）"
    );
    assert_eq!(report2.gate_value, 0x3f);
    // 部分预置门旗：位 0/5 已置→只填槽 1..4
    let mut basis = StripIdentityBasis::default();
    basis.gate = 0x21;
    let mut recs = vec![bare_record()];
    let report = submit_strips(&mut recs, &mut basis, None);
    let filled: Vec<usize> = report
        .journal
        .iter()
        .filter_map(|e| match e {
            LightningStripEvent::GateFill { slot, .. } => Some(*slot),
            _ => None,
        })
        .collect();
    assert_eq!(
        filled,
        vec![1, 2, 3, 4],
        "位 1 已填跳过槽 0／位 0x20 已填跳过槽 5"
    );
    assert!(
        basis.slots[0].iter().all(|&v| v == 0.0),
        "槽 0 未填充保持 BSS 零"
    );
    assert!(
        basis.slots[5].iter().all(|&v| v == 0.0),
        "槽 5 未填充保持 BSS 零"
    );
    assert_eq!(report.gate_value, 0x3f);
}

// ── E13f 顶点数学叶体双体转录向量（逐指令序独立预推；期望值不取自实现输出） ──

#[test]
fn math_primitives_e13f() {
    // 站谱对合：条带体绘制中段 4×FUN_6f1aa530（seq 5/6/8/9）＋尾段 1×FUN_6f1ab2d0（seq 10）
    let xform_seqs: Vec<u8> = STRIP_BODY_STATIONS
        .iter()
        .enumerate()
        .filter(|(_, s)| s.callee == 0x6f1a_a530)
        .map(|(i, _)| i as u8)
        .collect();
    assert_eq!(xform_seqs, vec![5, 6, 8, 9], "4×矩阵×点站");
    let accum_seqs: Vec<u8> = STRIP_BODY_STATIONS
        .iter()
        .enumerate()
        .filter(|(_, s)| s.callee == 0x6f1a_b2d0)
        .map(|(i, _)| i as u8)
        .collect();
    assert_eq!(accum_seqs, vec![10], "1×平移列累加站");
    // A1 恒等基区阵（门序填充值）×任意点＝点本身（平移列零）
    let ident: [f32; 12] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0];
    assert_eq!(
        matrix_point_xform(&[3.0, -5.0, 0.25], &ident),
        [3.0, -5.0, 0.25],
        "恒等阵×点"
    );
    // A2 整数精确向量（m=[1..12] 列主序，v=(3,5,7)→(82,98,114)）
    let m2: [f32; 12] = [
        1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0,
    ];
    assert_eq!(
        matrix_point_xform(&[3.0, 5.0, 7.0], &m2),
        [82.0, 98.0, 114.0],
        "A2 整数精确"
    );
    // A3 顺序敏感向量（体转录 j1 先序独立预推；朴素 j0 先序位型不同）
    let m3: [f32; 12] = [0.5, 1.5, 2.5, 3.5, 4.5, 5.5, 6.5, 7.5, 8.5, 9.5, 10.5, 11.5];
    let a3 = matrix_point_xform(&[0.1, 0.2, 0.3], &m3);
    assert_eq!(
        [a3[0].to_bits(), a3[1].to_bits(), a3[2].to_bits()],
        [0x4143_3333, 0x415c_cccd, 0x4176_6666],
        "A3 位型＝asm 序 python 独立预推（12.1999998/13.8/15.4）"
    );
    // B1 恒等基区阵平移列累加＝translation←v（T(v)·I 增量式）
    let mut m = ident;
    translate_column_accum(&mut m, &[3.0, 5.0, 7.0]);
    assert_eq!(
        m,
        [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 3.0, 5.0, 7.0]
    );
    // B2 整数精确（平移列 10/11/12 += Σ→82/98/114；基九元零触碰）
    let mut m = m2;
    translate_column_accum(&mut m, &[3.0, 5.0, 7.0]);
    assert_eq!(&m[..9], &m2[..9], "基九元零触碰");
    assert_eq!(&m[9..], &[82.0, 98.0, 114.0], "B2 平移列累加");
    // B3 顺序敏感位型（与 A3 同和式累加到旧平移列上）
    let mut m = m3;
    translate_column_accum(&mut m, &[0.1, 0.2, 0.3]);
    assert_eq!(
        [m[9].to_bits(), m[10].to_bits(), m[11].to_bits()],
        [0x4143_3333, 0x415c_cccd, 0x4176_6666],
        "B3 位型＝asm 序 python 独立预推"
    );
    assert_eq!(&m[..9], &m3[..9], "B3 基九元零触碰");
    // E13f 签名钉：RET 4／返回 EAX=out（产品以返回值承载 out）；两体 callees 空
    for va in [0x6f1a_a530u32, 0x6f1a_b2d0] {
        let row = STRIP_BODY_CALLEES.iter().find(|c| c.va == va).unwrap();
        assert!(
            matches!(row.kind, StripCalleeKind::DrawBandLeaf),
            "callee {va:#x}＝绘制带叶体（callees=0 双证）"
        );
    }
}
