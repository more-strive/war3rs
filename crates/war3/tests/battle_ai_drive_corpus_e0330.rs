//! E-0330 Q2.3 AI 线程驱动路径——摘要锚与真语料套件（2026-12-03 AI-DRIVE-W）。
//!
//! - A12 向量锚：`evidence/summaries/e0330-ai-natives-emu.txt` LF SHA-256 钉值＋A12 行
//!   原文 token；并机械钉住「`CAiThread::Run@0x6f890960` 在 emu 探针里是钩子替身、
//!   返回码分叉零向量」——这是驱动把返回码处置留 Pending 的前提。
//! - 语料同源机械对账：从 E-0130 生效文件表 `evidence/summaries/e0130-mpq-effective.txt`
//!   取 `Scripts\common.j`／`common.ai`／`human.ai` 行（源 MPQ／字节数／sha256），核对按
//!   覆盖序读到的字节（GREEN-W `991deb55`：车道读到被覆盖份的教训）。
//! - 真三文件单元首跑：`{common.j, common.ai, human.ai}` 编译→独立 VM→`main` 以
//!   `AI_OP_LIMIT` 首跑；只断言结构不变量（恰跑一次、返回码落位或结构化失败注记二居
//!   其一、上下文恢复），具体停点不入钉（无证据契约量）。
#![allow(dead_code)]

mod common;

#[path = "../src/script_runtime/compiler.rs"]
mod compiler;

use compiler::{compile_unit, CompileOptions, SourceFile};
use war3::jass::stream::load_stream;
use war3::script_runtime::boot::{self, CompiledProgram};
use war3::script_runtime::tick_exec::TickExecDomain;
use war3::world_runtime::ai::drive::{
    AiCompiledUnit, AiScriptUnitSource, AiUnitFailure, DriveNote,
};
use war3::world_runtime::ai::{
    COMMON_AI_SHA256, COMMON_AI_SIZE, E0330_NATIVES_EMU_SHA256, E0330_NATIVES_STATIC_SHA256,
};

fn repo_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256_lf(bytes: &[u8]) -> String {
    let lf: Vec<u8> = bytes.iter().copied().filter(|&b| b != b'\r').collect();
    hex(&common::sha256(&lf))
}

// ===== A12 向量锚与「Run 体零向量」前提 =====

#[test]
fn a12_vector_anchors_and_run_body_has_no_vector() {
    let summary = std::fs::read(repo_root().join("evidence/summaries/e0330-ai-natives-emu.txt"))
        .expect("emu 摘要");
    assert_eq!(
        sha256_lf(&summary),
        E0330_NATIVES_EMU_SHA256,
        "摘要 LF SHA-256 钉值"
    );
    let text = String::from_utf8_lossy(&summary);
    let a12 = text
        .lines()
        .find(|l| l.starts_with("[PASS] A12:"))
        .expect("A12 行");
    assert!(a12.contains("pause_count=-1 reschedules 1.0s"), "{a12}");
    assert!(a12.contains("pause_count=0 runs thread"), "{a12}");

    // 摘要内执行到线程路径的向量只有 A12——Run 返回码分叉（2/3/其他）零向量。
    let thread_vecs: Vec<&str> = text
        .lines()
        .filter(|l| l.starts_with("[PASS] ") && (l.contains("CAiThread") || l.contains("OnTimer")))
        .collect();
    assert_eq!(thread_vecs, vec![a12], "线程路径向量仅 A12");

    // 探针里 ScheduleTimer 与 Run 整体是钩子替身：两体的真实字节从未被执行。
    let probe =
        std::fs::read_to_string(repo_root().join("evidence/parsers/probe_e0330_ai_natives_emu.py"))
            .expect("emu 探针");
    assert!(
        probe.contains("m.add_func_hook(0x6F892360, h_sched)"),
        "ScheduleTimer 钩子"
    );
    assert!(
        probe.contains("m.add_func_hook(0x6F890960, h_run)"),
        "Run 钩子"
    );

    // 静态锚（35/35）：Run 的「main／0x493e0／call ScheduleTimer」三条结构锚。
    let stat = std::fs::read(repo_root().join("evidence/summaries/e0330-ai-natives-static.txt"))
        .expect("静态摘要");
    assert_eq!(
        sha256_lf(&stat),
        E0330_NATIVES_STATIC_SHA256,
        "静态摘要 LF SHA-256 钉值"
    );
    let stext = String::from_utf8_lossy(&stat);
    assert!(
        stext.lines().any(|l| l.starts_with(
            "[PASS] CAiThread_Run (0x6f890960) runs 'main'/code with op_limit=300000 (0x493e0)"
        )),
        "Run 结构锚行"
    );
}

// ===== 真语料：E-0130 生效表对账 =====

/// E-0130 覆盖序（先生效者优先）：War3Patch → War3xLocal → War3x → war3。
const MPQ_ORDER: [&str; 4] = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"];

fn read_script(name: &str) -> Option<Vec<u8>> {
    use war3::mpq::{Archive, CryptTable};
    let corpus = repo_root().join("testdata/WarcraftIIIFrozenThrone");
    if !corpus.join(MPQ_ORDER[0]).is_file() && !corpus.join(MPQ_ORDER[3]).is_file() {
        return None;
    }
    let crypt = CryptTable::new();
    for label in MPQ_ORDER {
        let p = corpus.join(label);
        if !p.is_file() {
            continue;
        }
        let Ok(mut arch) = Archive::open(&p) else {
            continue;
        };
        let key = format!("Scripts\\{name}");
        if let Ok(data) = arch.read_file(&crypt, key.as_bytes()) {
            return Some(data);
        }
    }
    None
}

struct EffectiveRow {
    source: String,
    size: usize,
    sha256: String,
}

/// E-0130 生效表行（`Scripts\<名>|<源 MPQ>|exact|<偏移>|<字节数>|<sha256>`）。
fn effective_row(name: &str) -> EffectiveRow {
    let text =
        std::fs::read_to_string(repo_root().join("evidence/summaries/e0130-mpq-effective.txt"))
            .expect("E-0130 生效表");
    let prefix = format!("Scripts\\{name}|");
    let line = text
        .lines()
        .find(|l| l.trim_end_matches('\r').starts_with(&prefix))
        .unwrap_or_else(|| panic!("生效表无 {prefix}"))
        .trim_end_matches('\r');
    let mut parts = line.split('|');
    let _path = parts.next().unwrap();
    let source = parts.next().unwrap().to_string();
    let _mode = parts.next().unwrap();
    let _offset = parts.next().unwrap();
    let size: usize = parts.next().unwrap().parse().expect("字节数");
    let sha256 = parts.next().unwrap().to_string();
    EffectiveRow {
        source,
        size,
        sha256,
    }
}

/// 按覆盖序读 `Scripts\<名>` 并对账 E-0130 生效表；缺席（他机无语料）返回 `None`。
fn read_effective(name: &str) -> Option<Vec<u8>> {
    let bytes = read_script(name)?;
    let row = effective_row(name);
    assert_eq!(
        bytes.len(),
        row.size,
        "Scripts\\{name} 字节数≠生效表（{}）",
        row.source
    );
    assert_eq!(
        hex(&common::sha256(&bytes)),
        row.sha256,
        "Scripts\\{name} sha256≠生效表"
    );
    Some(bytes)
}

#[test]
fn corpus_effective_rows_match_lib_constants() {
    let Some(common_ai) = read_effective("common.ai") else {
        eprintln!("SKIP: 本机无 war3 语料（testdata/WarcraftIIIFrozenThrone）");
        return;
    };
    assert_eq!(
        common_ai.len(),
        COMMON_AI_SIZE,
        "生效 common.ai 字节数＝库常量"
    );
    assert_eq!(
        hex(&common::sha256(&common_ai)),
        COMMON_AI_SHA256,
        "生效 common.ai sha256＝库常量"
    );
}

// ===== 真三文件单元首跑 =====

/// 真档供给面：`common.j`／`common.ai`／脚本均按 E-0130 覆盖序读并对账生效表。
#[derive(Debug)]
struct CorpusSource;

impl AiScriptUnitSource for CorpusSource {
    fn ai_script_unit(&self, script: &str) -> Result<AiCompiledUnit, AiUnitFailure> {
        let miss = |what: String| AiUnitFailure::Unavailable(what);
        let utf8 = |bytes: Vec<u8>, what: &str| {
            String::from_utf8(bytes).map_err(|e| miss(format!("{what} 非 UTF-8: {e}")))
        };
        let common_j = utf8(
            read_effective("common.j").ok_or_else(|| miss("common.j 不可得".into()))?,
            "common.j",
        )?;
        let common_ai = utf8(
            read_effective("common.ai").ok_or_else(|| miss("common.ai 不可得".into()))?,
            "common.ai",
        )?;
        let body = utf8(
            read_effective(script).ok_or_else(|| miss(format!("Scripts\\{script} 不可得")))?,
            script,
        )?;
        let opts = CompileOptions {
            is_native: &|n| war3::jass::native(n).is_some(),
        };
        let out = compile_unit(
            &[
                SourceFile {
                    name: "common.j",
                    text: &common_j,
                },
                SourceFile {
                    name: "common.ai",
                    text: &common_ai,
                },
                SourceFile {
                    name: script,
                    text: &body,
                },
            ],
            &opts,
        )
        .map_err(|e| miss(format!("三文件单元编译失败: {e:?}")))?;
        eprintln!(
            "human.ai unit: words={} symbols={} unsupported={}",
            out.words.len(),
            out.symbol_names.len(),
            out.unsupported.len()
        );
        Ok(AiCompiledUnit {
            words: out.words,
            symbol_names: out.symbol_names,
        })
    }
}

const MAP_START_HUMAN: &str = "\
native StartMeleeAI takes player whichPlayer, string script returns nothing
native Player takes integer number returns player

function main takes nothing returns nothing
    call StartMeleeAI(Player(1), \"human.ai\")
endfunction
";

#[test]
fn corpus_three_file_unit_first_run_structural_invariants() {
    if read_script("common.ai").is_none() {
        eprintln!("SKIP: 本机无 war3 语料（testdata/WarcraftIIIFrozenThrone）");
        return;
    }
    let opts = CompileOptions {
        is_native: &|n| war3::jass::native(n).is_some(),
    };
    let map_out = compile_unit(
        &[SourceFile {
            name: "war3map.j",
            text: MAP_START_HUMAN,
        }],
        &opts,
    )
    .expect("地图脚本编译");
    let loaded = load_stream(&map_out.words, &|k| {
        map_out.symbol_names.get(k as usize).cloned()
    })
    .expect("装载遍");
    let map = CompiledProgram {
        words: &map_out.words,
        loaded: &loaded,
        symbol_names: &map_out.symbol_names,
    };

    let mut domain = TickExecDomain::new();
    domain.ai_drive.set_source(Box::new(CorpusSource));
    match domain.run_named(&map, "main") {
        boot::RunOutcome::Ran { result: Ok(_), .. } => {}
        other => panic!("地图 main 未正常运行: {other:?}"),
    }

    let p = domain.core.ai().player_if(1).expect("AI 玩家 1");
    assert_eq!(p.script_name.as_deref(), Some("human.ai"));
    let t = p.threads.thread(0).expect("main 线程");
    assert_eq!(t.runs, 1, "恰首跑一次");
    let main_error = domain
        .ai_drive
        .notes()
        .iter()
        .filter(|n| {
            matches!(
                n,
                DriveNote::VmError {
                    slot: 1,
                    thread: 0,
                    ..
                }
            )
        })
        .count();
    assert_eq!(
        usize::from(t.last_exit.is_some()) + main_error,
        1,
        "返回码落位或结构化失败注记二居其一（停点不入钉）"
    );
    assert!(
        domain.ai_drive.notes().iter().all(|n| !matches!(
            n,
            DriveNote::TimerReschedulePending { .. } | DriveNote::TimerRestartPending { .. }
        )),
        "驱动不自发定时请求"
    );
    assert_eq!(
        (p.cur_thread_idx, domain.core.ai().current_slot),
        (-1, None),
        "上下文恢复"
    );
    // 观测面（任务记录抄录，不入锚）：真档 main 在产品 VM 下的停点。
    eprintln!(
        "human.ai first run: last_exit={:?} notes={:?}",
        t.last_exit,
        domain.ai_drive.notes()
    );
}
