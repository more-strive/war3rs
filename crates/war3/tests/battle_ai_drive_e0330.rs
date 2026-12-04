//! E-0330 增补二 §3.1–3.7 消费验收：AI 线程「首跑 → `Sleep` 挂起 → GameTick
//! 定时唤醒 → 自保存位置续跑」全链（2026-12-04 AIDRIVE-CONT-W 纯消费写码窗）。
//!
//! 证据锚（`evidence/summaries/e0330-drive-{static,emu}.txt`）：
//! - 返回码分叉 `D01–D10`／`S1.5–S1.7`：2→排 `1.0s`、3→按 `[thread+0x28]`、
//!   其余不重排；两通道**均不销毁线程**（槽恒占用）。
//! - 定时投递 `T01–T07`：`0xd01bf` 族 1 一次性、旧单作废 `|=0x10000`、
//!   非正时长步长 `0x38d1b717`、`>120` 分块＋软余量、世界活跃门、暂停门重排 `1.0s`
//!   （分段/到期形按 E-0330 增补三 §4：`int(dur) idiv 120`、软 fmod 余量、整倍数微段）。
//! - `Sleep` 与解释器 `P01–P06`：两段严格写序；`0x15` 后 `+0x34→3`／`+0x3c→4`；
//!   三者均留下一条指令的 pc 与帧栈。
//! - `run_init`／续跑优先 `R01–R05`；`code≠0` 五参 `F01–F05`；嵌套
//!   `StartThread` `S01–S04`；空上下文 `G10`／`N28–N35`。
//!
//! 编译器模块不入 lib（`script_bootstrap`／tests `#[path]` 同口径）：测试侧以
//! `#[path]` 接入并实现驱动的单元供给面。
#![allow(dead_code)]

mod common;

#[path = "../src/script_runtime/compiler.rs"]
mod compiler;

use std::collections::BTreeMap;

use compiler::{compile_unit, CompileOptions, SourceFile};
use war3::jass::stream::{load_stream, LoadedStream};
use war3::jass::{
    EXIT_COMPLETED, EXIT_ERROR, EXIT_FUNC_NOT_FOUND, EXIT_OP_LIMIT, EXIT_SUSPEND, EXIT_SYNC_WAIT,
};
use war3::script_runtime::ai_natives::entry::ThreadTimerAction;
use war3::script_runtime::boot::{self, CompiledProgram, BOOT_OP_LIMIT};
use war3::script_runtime::stream_vm::{NativeBridge, VmSession};
use war3::script_runtime::tick_exec::TickExecDomain;
use war3::world_runtime::ai::drive::{
    AiCompiledUnit, AiScriptUnitSource, AiUnitFailure, DriveNote, ReturnCodeDisposition,
    ThreadDisposition,
};
use war3::world_runtime::ai::timer::{TIMER_CHUNK_SECONDS, TIMER_MIN_SECONDS_BITS};
use war3::world_runtime::ai::{ThreadRunExit, AI_OP_LIMIT, PAUSE_RETRY_SECONDS};

// ===== 桩语料（单元机制面；真档见 battle_ai_drive_corpus_e0330） =====

/// 桩 `common.j`：仅本套件 AI 脚本与地图脚本用到的主表 native。
const STUB_COMMON_J: &str = "\
native Player takes integer number returns player
native CommandAI takes player whichPlayer, integer command, integer data returns nothing
";

/// 桩 `common.ai`：AI 专属 native（AI1/AI2 面）。
const STUB_COMMON_AI: &str = "\
native GetAiPlayer takes nothing returns integer
native CommandsWaiting takes nothing returns integer
native PopLastCommand takes nothing returns nothing
native Sleep takes real seconds returns nothing
native StartThread takes code func returns nothing
";

/// 地图脚本：`main` 内调 `StartMeleeAI(Player(2), "tiny.ai")`。
const MAP_START_MELEE: &str = "\
native StartMeleeAI takes player whichPlayer, string script returns nothing
native Player takes integer number returns player

function main takes nothing returns nothing
    call StartMeleeAI(Player(2), \"tiny.ai\")
endfunction
";

const MAP_START_CAMPAIGN: &str = "\
native StartCampaignAI takes player whichPlayer, string script returns nothing
native Player takes integer number returns player

function main takes nothing returns nothing
    call StartCampaignAI(Player(5), \"tiny.ai\")
endfunction
";

/// `main` 立即返回，并经当前线程取所属玩家槽（B10 读方）。
const TINY_AI: &str = "\
globals
    integer g_p = -1
endglobals

function main takes nothing returns nothing
    set g_p = GetAiPlayer()
endfunction
";

/// `main` 空转不退：首跑必耗尽 op 预算（返回码 2）。
const SPIN_AI: &str = "\
function main takes nothing returns nothing
    loop
    endloop
endfunction
";

const MAP_START_SPIN: &str = "\
native StartMeleeAI takes player whichPlayer, string script returns nothing
native Player takes integer number returns player

function main takes nothing returns nothing
    call StartMeleeAI(Player(2), \"spin.ai\")
endfunction
";

/// `main` 调一次 `Sleep(2.5)` 后落 `g = 1`（挂起期**不得**执行该写）。
const DROWSE_AI: &str = "\
globals
    integer g = 0
endglobals

function main takes nothing returns nothing
    call Sleep(2.5)
    set g = 1
endfunction
";

const MAP_START_DROWSE: &str = "\
native StartMeleeAI takes player whichPlayer, string script returns nothing
native Player takes integer number returns player

function main takes nothing returns nothing
    call StartMeleeAI(Player(2), \"drowse.ai\")
endfunction
";

/// `main` 调一次 `Sleep(250.5)`（>120s 分块路径）。
const LONG_SLEEP_AI: &str = "\
globals
    integer g = 0
endglobals

function main takes nothing returns nothing
    call Sleep(250.5)
    set g = 1
endfunction
";

const MAP_START_LONG_SLEEP: &str = "\
native StartMeleeAI takes player whichPlayer, string script returns nothing
native Player takes integer number returns player

function main takes nothing returns nothing
    call StartMeleeAI(Player(2), \"longsleep.ai\")
endfunction
";

/// `main` 调一次 `Sleep(120.0)`（整倍数时长：tail=+0.0，E-0330 增补三 §4 第 5 条）。
const INTEGRAL_SLEEP_AI: &str = "\
globals
    integer g = 0
endglobals

function main takes nothing returns nothing
    call Sleep(120.0)
    set g = 1
endfunction
";

/// `main` 连调 7 次 `StartThread(function worker)`（6 槽：main 占 0，余 5 可建）。
const FORK_AI: &str = "\
function worker takes nothing returns nothing
endfunction

function main takes nothing returns nothing
    call StartThread(function worker)
    call StartThread(function worker)
    call StartThread(function worker)
    call StartThread(function worker)
    call StartThread(function worker)
    call StartThread(function worker)
    call StartThread(function worker)
endfunction
";

const MAP_START_FORK: &str = "\
native StartMeleeAI takes player whichPlayer, string script returns nothing
native Player takes integer number returns player

function main takes nothing returns nothing
    call StartMeleeAI(Player(2), \"fork.ai\")
endfunction
";

/// 全局初值只由 `<init>` 落——`g == 8` 即证明首跑先过了 `<init>`。
const INIT_AI: &str = "\
globals
    integer g = 7
endglobals

function main takes nothing returns nothing
    set g = g + 1
endfunction
";

const MAP_START_INIT: &str = "\
native StartMeleeAI takes player whichPlayer, string script returns nothing
native Player takes integer number returns player

function main takes nothing returns nothing
    call StartMeleeAI(Player(2), \"init.ai\")
endfunction
";

/// 无 `main`：按名查不中。
const NO_MAIN_AI: &str = "\
function helper takes nothing returns nothing
endfunction
";

const MAP_START_NO_MAIN_OK: &str = "\
native StartMeleeAI takes player whichPlayer, string script returns nothing
native Player takes integer number returns player

function main takes nothing returns nothing
    call StartMeleeAI(Player(2), \"nomain.ai\")
endfunction
";

// ===== 装配 =====

struct Prog {
    words: Vec<u32>,
    symbols: Vec<String>,
    loaded: LoadedStream,
}

impl Prog {
    fn program(&self) -> CompiledProgram<'_> {
        CompiledProgram {
            words: &self.words,
            loaded: &self.loaded,
            symbol_names: &self.symbols,
        }
    }
}

fn native_predicate(n: &str) -> bool {
    war3::jass::native(n).is_some()
}

fn compile_prog(sources: &[SourceFile<'_>]) -> Prog {
    let opts = CompileOptions {
        is_native: &native_predicate,
    };
    let out = compile_unit(sources, &opts).expect("编译");
    let loaded =
        load_stream(&out.words, &|k| out.symbol_names.get(k as usize).cloned()).expect("装载遍");
    Prog {
        words: out.words,
        symbols: out.symbol_names,
        loaded,
    }
}

/// 内存单元供给面：按引擎三文件拼接序 `common.j → common.ai → 脚本` 编译。
#[derive(Debug)]
struct MemSource {
    scripts: BTreeMap<&'static str, &'static str>,
}

impl MemSource {
    fn new(scripts: &[(&'static str, &'static str)]) -> Self {
        MemSource {
            scripts: scripts.iter().copied().collect(),
        }
    }
}

impl AiScriptUnitSource for MemSource {
    fn ai_script_unit(&self, script: &str) -> Result<AiCompiledUnit, AiUnitFailure> {
        let body = self
            .scripts
            .get(script)
            .ok_or_else(|| AiUnitFailure::Unavailable(format!("脚本不在档：{script}")))?;
        let opts = CompileOptions {
            is_native: &native_predicate,
        };
        let out = compile_unit(
            &[
                SourceFile {
                    name: "common.j",
                    text: STUB_COMMON_J,
                },
                SourceFile {
                    name: "common.ai",
                    text: STUB_COMMON_AI,
                },
                SourceFile {
                    name: script,
                    text: body,
                },
            ],
            &opts,
        )
        .map_err(|e| AiUnitFailure::Unavailable(format!("{e:?}")))?;
        Ok(AiCompiledUnit {
            words: out.words,
            symbol_names: out.symbol_names,
        })
    }
}

/// 恒失败供给面。
#[derive(Debug)]
struct FailSource;

impl AiScriptUnitSource for FailSource {
    fn ai_script_unit(&self, _script: &str) -> Result<AiCompiledUnit, AiUnitFailure> {
        Err(AiUnitFailure::Unavailable(
            "供给面失败样板（装载/编译）".into(),
        ))
    }
}

fn map_prog(text: &str) -> Prog {
    compile_prog(&[SourceFile {
        name: "war3map.j",
        text,
    }])
}

/// 宿主 run（驱动在 run 尾自动步进）；断言地图 `main` 自身至完成码 1。
fn host_run(domain: &mut TickExecDomain, map: &Prog) {
    match domain.run_named(&map.program(), "main") {
        boot::RunOutcome::Ran {
            result: Ok(exit), ..
        } => {
            assert_eq!(exit.code, EXIT_COMPLETED, "地图 main 至完成");
        }
        other => panic!("地图 main 未正常运行: {other:?}"),
    }
}

fn thread<'a>(
    domain: &'a TickExecDomain,
    slot: i32,
    idx: usize,
) -> &'a war3::world_runtime::ai::AiThread {
    domain
        .core
        .ai()
        .player_if(slot)
        .unwrap_or_else(|| panic!("AI 玩家 {slot} 未建"))
        .threads
        .thread(idx)
        .unwrap_or_else(|| panic!("玩家 {slot} 线程槽 {idx} 为空"))
}

fn assert_context_restored(domain: &TickExecDomain, slot: i32) {
    let p = domain.core.ai().player_if(slot).expect("AI 玩家");
    assert_eq!(p.cur_thread_idx, -1, "`[CAiPlayer+0x29c]` 恢复");
    assert_eq!(domain.core.ai().current_slot, None, "当前 AI 槽恢复");
}

/// 帧泵一步（族 1 步进＋fire 分派＋AI 线程驱动尾调）。
fn tick(domain: &mut TickExecDomain, map: &Prog, now: f32) {
    domain.on_game_tick(&map.program(), true, false, now);
}

fn step_notes(domain: &TickExecDomain) -> Vec<DriveNote> {
    domain
        .ai_drive
        .notes()
        .iter()
        .filter(|n| matches!(n, DriveNote::ThreadStep { .. }))
        .cloned()
        .collect()
}

/// E-0330 增补三摘要 `evidence/summaries/e0330-fmod-vectors.txt` 的 Sec V 真字节位型——
/// 机械读、不手抄（全谱机械解析见 `battle_fmod_e0330`）。
fn e0330_fmod_vector_bits(label: &str) -> u32 {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../evidence/summaries/e0330-fmod-vectors.txt");
    let text = std::fs::read_to_string(&path).expect("e0330-fmod-vectors.txt 在仓");
    let needle = format!(" {label} ");
    let line = text
        .lines()
        .find(|l| l.contains(" = 0x") && l.contains(&needle))
        .unwrap_or_else(|| panic!("向量 {label} 不在摘要"));
    let hex: String = line
        .split_once(" = 0x")
        .unwrap()
        .1
        .chars()
        .take_while(|c| c.is_ascii_hexdigit())
        .collect();
    u32::from_str_radix(&hex, 16).unwrap()
}

// ===== 1. 首跑与返回码落位（§3.1／D01–D10） =====

#[test]
fn first_run_observes_exit_and_restores_context() {
    let mut domain = TickExecDomain::new();
    domain
        .ai_drive
        .set_source(Box::new(MemSource::new(&[("tiny.ai", TINY_AI)])));
    let map = map_prog(MAP_START_MELEE);
    host_run(&mut domain, &map);

    let p = domain.core.ai().player_if(2).expect("StartMeleeAI 建 AI 玩家 2");
    assert_eq!(p.script_name.as_deref(), Some("tiny.ai"));
    assert!(p.script_compiled && p.vm_instance != 0);
    let t = thread(&domain, 2, 0);
    assert_eq!((t.code, t.runs), (0, 1), "main 占槽 0 且首跑一次");
    assert_eq!(t.last_exit.map(|e| e.code), Some(EXIT_COMPLETED));
    assert_eq!(
        t.return_code_disposition(),
        Some(ReturnCodeDisposition::Idle {
            code: EXIT_COMPLETED
        }),
        "返 1（完成）→不重排"
    );
    assert!(!t.waiting && t.resume.is_none(), "不重排的码无保存位置");
    assert_eq!(
        p.threads.active(),
        1,
        "Run 不销毁线程（S1.5–S1.7 两通道负证）：槽恒占用"
    );
    assert_eq!(
        domain.ai_drive.ai_global(2, "g_p").map(|c| c.value),
        Some(2),
        "GetAiPlayer 在运行窗内读到所属槽"
    );
    assert_context_restored(&domain, 2);
    assert_eq!(
        step_notes(&domain),
        vec![DriveNote::ThreadStep {
            slot: 2,
            thread: 0,
            code: EXIT_COMPLETED,
            disposition: ThreadDisposition::Idle {
                code: EXIT_COMPLETED
            },
        }]
    );
    assert!(
        !domain.ai_drive.timers.is_armed(2, 0),
        "返 1 不排定时"
    );
}

#[test]
fn first_run_is_deferred_until_host_run_returns() {
    let mut domain = TickExecDomain::new();
    domain
        .ai_drive
        .set_source(Box::new(MemSource::new(&[("tiny.ai", TINY_AI)])));
    let map = map_prog(MAP_START_MELEE);
    domain.core.set_literal_strings(&map.symbols);
    {
        let mut session = VmSession::with_bridge(&mut domain.core);
        let out = boot::run_named_in(&map.program(), "main", false, BOOT_OP_LIMIT, &mut session);
        assert!(matches!(out, boot::RunOutcome::Ran { result: Ok(_), .. }));
    }
    assert_eq!(
        thread(&domain, 2, 0).runs,
        0,
        "native 臂内不重入第二个 VM——首跑不在 StartMeleeAI 调用窗内"
    );
    let report = domain.drive_ai_threads();
    assert_eq!((report.units_attached, report.first_runs), (1, 1));
    assert_eq!(thread(&domain, 2, 0).runs, 1);
    let again = domain.drive_ai_threads();
    assert_eq!(
        (again.units_attached, again.first_runs),
        (0, 0),
        "已跑线程不重复首跑"
    );
}

#[test]
fn start_campaign_ai_takes_the_same_path() {
    let mut domain = TickExecDomain::new();
    domain
        .ai_drive
        .set_source(Box::new(MemSource::new(&[("tiny.ai", TINY_AI)])));
    let map = map_prog(MAP_START_CAMPAIGN);
    host_run(&mut domain, &map);
    let t = thread(&domain, 5, 0);
    assert_eq!(t.runs, 1, "StartCampaignAI ≡ StartMeleeAI（Q1.1）");
    assert_eq!(t.last_exit.map(|e| e.code), Some(EXIT_COMPLETED));
    assert_eq!(
        domain.ai_drive.ai_global(5, "g_p").map(|c| c.value),
        Some(5)
    );
    assert_context_restored(&domain, 5);
}

/// `R01/R02`：`run_init=1` 先逐 `<init>`（各 300,000）再跑目标；`<init>` 计数入线程。
#[test]
fn first_run_executes_init_then_main() {
    let mut domain = TickExecDomain::new();
    domain
        .ai_drive
        .set_source(Box::new(MemSource::new(&[("init.ai", INIT_AI)])));
    let map = map_prog(MAP_START_INIT);
    host_run(&mut domain, &map);
    let g = domain
        .ai_drive
        .ai_global(2, "g")
        .expect("AI 独立 VM 会话全局 g");
    assert!(g.initialized, "全局初值只由 <init> 落");
    assert_eq!(g.value, 8, "<init> 落 7 → main +1");
    let t = thread(&domain, 2, 0);
    assert_eq!(t.init_runs, 1, "`<init>` 链执行 1 次（R01）");
}

#[test]
fn missing_main_records_exit_5() {
    let mut domain = TickExecDomain::new();
    domain
        .ai_drive
        .set_source(Box::new(MemSource::new(&[("nomain.ai", NO_MAIN_AI)])));
    let map = map_prog(MAP_START_NO_MAIN_OK);
    host_run(&mut domain, &map);
    let t = thread(&domain, 2, 0);
    assert_eq!(t.runs, 1);
    assert_eq!(
        t.last_exit,
        Some(ThreadRunExit {
            code: EXIT_FUNC_NOT_FOUND,
            dispatched: 0,
        }),
        "名查不中→返回码 5（R03：零 `<init>`、零调用）"
    );
    assert_eq!(t.init_runs, 0, "名查不中时零 `<init>`（R03）");
    assert!(!t.waiting, "返 5 不重排");
}

// ===== 2. Sleep 挂起（§3.6／P01–P06） =====

#[test]
fn sleep_suspends_with_code_3_and_keeps_pc() {
    let mut domain = TickExecDomain::new();
    domain
        .ai_drive
        .set_source(Box::new(MemSource::new(&[("drowse.ai", DROWSE_AI)])));
    let map = map_prog(MAP_START_DROWSE);
    host_run(&mut domain, &map);

    let t = thread(&domain, 2, 0);
    assert_eq!(
        t.last_exit.map(|e| e.code),
        Some(EXIT_SUSPEND),
        "解释器 0x15 后 `+0x34≠0` → 返回码 3（P04/S7.4）"
    );
    assert!(t.waiting, "返回码 3 置等待态");
    assert_eq!(
        t.sleep_requested.map(f32::to_bits),
        Some(2.5f32.to_bits()),
        "Sleep 臂记请求时长"
    );
    assert_eq!(
        t.sleep_duration.to_bits(),
        2.5f32.to_bits(),
        "`[thread+0x28]` 睡眠时长（两段写序第二段）"
    );
    assert!(t.resume.is_some(), "保留下一条指令的 pc 与帧栈");
    assert_eq!(
        t.resume.as_ref().map(|s| s.frames.len()),
        Some(1),
        "帧栈保留（边界帧在册）"
    );
    assert_eq!(
        t.return_code_disposition(),
        Some(ReturnCodeDisposition::Suspended { secs: 2.5 })
    );
    // 挂起期不执行后续指令：`set g = 1` 未跑。
    assert_eq!(
        domain.ai_drive.ai_global(2, "g").map(|c| c.value),
        Some(0),
        "挂起期不执行 `Sleep` 之后的写"
    );
    // 已排 2.5s 一次性定时。
    let plan = domain.ai_drive.timers.plan(2, 0).expect("已挂单");
    assert_eq!(plan.segment.to_bits(), 2.5f32.to_bits());
    assert_eq!(plan.due.to_bits(), 2.5f32.to_bits(), "now=0 → due=2.5");
    assert_eq!(plan.remaining_chunks, 0, "短时长不分块");
    assert_context_restored(&domain, 2);
}

#[test]
fn timer_wakes_and_resumes_from_saved_pc() {
    let mut domain = TickExecDomain::new();
    domain
        .ai_drive
        .set_source(Box::new(MemSource::new(&[("drowse.ai", DROWSE_AI)])));
    domain.set_ai_world_active(true);
    let map = map_prog(MAP_START_DROWSE);
    host_run(&mut domain, &map);
    assert_eq!(thread(&domain, 2, 0).runs, 1);

    // 未到期：不执行。
    tick(&mut domain, &map, 1.0);
    assert_eq!(thread(&domain, 2, 0).runs, 1, "未到期不唤醒");

    // 到期：族 1 fire → `0xd01bf` → OnTimer → Run（续跑）。
    let report_domain = &mut domain;
    report_domain.ai_drive.take_notes();
    tick(report_domain, &map, 2.5);
    let t = thread(&domain, 2, 0);
    assert_eq!(t.runs, 2, "定时事件触发第二次运行");
    assert_eq!(t.resumes, 1, "自保存位置续跑（R04）");
    assert_eq!(
        t.last_exit.map(|e| e.code),
        Some(EXIT_COMPLETED),
        "续跑跑到函数返回"
    );
    assert_eq!(t.init_runs, 1, "续跑不重跑 `<init>`（R04）");
    assert!(!t.waiting && t.resume.is_none(), "收尾清等待态与保存位置");
    assert_eq!(
        domain.ai_drive.ai_global(2, "g").map(|c| c.value),
        Some(1),
        "自保存 pc 推进：`set g = 1` 已执行"
    );
    assert_eq!(
        step_notes(&domain),
        vec![DriveNote::ThreadStep {
            slot: 2,
            thread: 0,
            code: EXIT_COMPLETED,
            disposition: ThreadDisposition::Resumed {
                code: EXIT_COMPLETED
            },
        }],
        "唤醒落账标为续跑"
    );
    assert!(!domain.ai_drive.timers.is_armed(2, 0), "一次性节点已消费");
    assert_eq!(domain.ai_drive.timers.fires, 1);
}

// ===== 3. op 预算耗尽（§3.1／D01–D10） =====

#[test]
fn op_limit_arms_one_second_timer_and_resumes() {
    let mut domain = TickExecDomain::new();
    domain
        .ai_drive
        .set_source(Box::new(MemSource::new(&[("spin.ai", SPIN_AI)])));
    domain.set_ai_world_active(true);
    let map = map_prog(MAP_START_SPIN);
    host_run(&mut domain, &map);

    let t = thread(&domain, 2, 0);
    let exit = t.last_exit.expect("返回码落线程");
    assert_eq!(exit.code, EXIT_OP_LIMIT, "超 op 预算返 2");
    assert_eq!(exit.dispatched, AI_OP_LIMIT, "预算＝派发条数上限");
    assert_eq!(AI_OP_LIMIT, 300_000);
    assert_eq!(
        t.return_code_disposition(),
        Some(ReturnCodeDisposition::OpLimitYield {
            secs: PAUSE_RETRY_SECONDS
        }),
        "返 2→排 1.0s（0x6fbb81d8）"
    );
    assert!(t.waiting && t.resume.is_some());
    let plan = domain.ai_drive.timers.plan(2, 0).expect("1.0s 挂单");
    assert_eq!(plan.segment, PAUSE_RETRY_SECONDS);

    // 1.0s 到期 → 续跑（预算仍 300,000）。
    tick(&mut domain, &map, PAUSE_RETRY_SECONDS);
    let t = thread(&domain, 2, 0);
    assert_eq!(t.runs, 2);
    assert_eq!(t.resumes, 1);
    assert_eq!(
        t.last_exit.map(|e| (e.code, e.dispatched)),
        Some((EXIT_OP_LIMIT, AI_OP_LIMIT)),
        "续跑再耗尽预算"
    );
    assert!(
        domain.ai_drive.timers.is_armed(2, 0),
        "再返 2 → 再排 1.0s（链不断）"
    );
    assert_context_restored(&domain, 2);
}

// ===== 4. 长时长分块（§3.2／T03/T06） =====

#[test]
fn long_sleep_splits_into_chunks_then_remainder() {
    let mut domain = TickExecDomain::new();
    domain
        .ai_drive
        .set_source(Box::new(MemSource::new(&[("longsleep.ai", LONG_SLEEP_AI)])));
    domain.set_ai_world_active(true);
    let map = map_prog(MAP_START_LONG_SLEEP);
    host_run(&mut domain, &map);

    let plan = *domain.ai_drive.timers.plan(2, 0).expect("首段挂单");
    assert_eq!(
        plan.segment, TIMER_CHUNK_SECONDS,
        "首段=120.0s（T03）"
    );
    assert_eq!(plan.remaining_chunks, 2, "250.5/120 → 2 整段（T03）");
    // 余量＝软 fmod 核（E-0330 增补三 §1–§2；R96 换核）：位型机械读自增补三摘要
    // `e0330-fmod-vectors.txt` V1 核钉。旧 U-AIC1 偏差钉 `0x41280000`
    // （`soft_sub` 复算、差 12 ulp）依同摘要真字节撤销。
    assert_eq!(
        plan.remainder.to_bits(),
        e0330_fmod_vector_bits("250.5/120"),
        "余量＝soft_fmod(250.5,120.0f)"
    );

    // 第 1 段到期：零 fire、余 chunks=1、再排 120s（T06）。
    tick(&mut domain, &map, 120.0);
    assert_eq!(thread(&domain, 2, 0).runs, 1, "中间段不唤醒线程");
    let plan = *domain.ai_drive.timers.plan(2, 0).expect("第 2 段挂单");
    assert_eq!(plan.remaining_chunks, 1);
    assert_eq!(plan.segment, TIMER_CHUNK_SECONDS);

    // 第 2 段到期：零 fire、chunks=0、排余量（T06 第二次）。
    tick(&mut domain, &map, 240.0);
    assert_eq!(thread(&domain, 2, 0).runs, 1);
    let plan = *domain.ai_drive.timers.plan(2, 0).expect("余量段挂单");
    assert_eq!(plan.remaining_chunks, 0);
    // 余量段步长＝`max(tail,1e-4f)`＝tail（增补三 §4.4；drive-emu T06 同记 `0x4128000c`）。
    assert_eq!(
        plan.segment.to_bits(),
        e0330_fmod_vector_bits("250.5/120")
    );
    // deadline＝`soft_add(now, step)`（增补二 G2⑤）：截断式软加，240＋10.5000114→250.5。
    assert_eq!(plan.due, 250.5, "余量段到期时刻");

    // 余量段到期：真 fire → 唤醒（T05）。
    tick(&mut domain, &map, 250.5);
    let t = thread(&domain, 2, 0);
    assert_eq!(t.runs, 2, "末段到期才唤醒（T05/T06）");
    assert_eq!(
        domain.ai_drive.ai_global(2, "g").map(|c| c.value),
        Some(1)
    );
    assert_eq!(domain.ai_drive.timers.rearmed, 2, "两次中间段重排");
    assert_eq!(domain.ai_drive.timers.fires, 1);
}

/// E-0330 增补三 §4 第 5 条（T2 实测）：整倍数时长 `tail=+0.0`，整段走完不走 fire 而
/// 排 `0.0001f` 微段，微段到期才唤醒——比 IEEE 直觉多一段。
#[test]
fn integer_multiple_sleep_takes_micro_segment_before_wake() {
    let mut domain = TickExecDomain::new();
    domain
        .ai_drive
        .set_source(Box::new(MemSource::new(&[("longsleep.ai", INTEGRAL_SLEEP_AI)])));
    domain.set_ai_world_active(true);
    let map = map_prog(MAP_START_LONG_SLEEP);
    host_run(&mut domain, &map);

    let plan = *domain.ai_drive.timers.plan(2, 0).expect("首段挂单");
    assert_eq!(plan.remaining_chunks, 1, "int(120)/120 → 1 整段（§4.1）");
    assert_eq!(plan.segment, TIMER_CHUNK_SECONDS);
    assert_eq!(
        plan.remainder.to_bits(),
        e0330_fmod_vector_bits("1*120/120"),
        "tail=+0.0（V3 整倍数）"
    );

    // 整段到期（120.0s）：零 fire，排微段。
    tick(&mut domain, &map, 120.0);
    assert_eq!(thread(&domain, 2, 0).runs, 1, "整段到期不唤醒线程");
    let plan = *domain.ai_drive.timers.plan(2, 0).expect("微段挂单");
    assert_eq!(plan.remaining_chunks, 0);
    assert_eq!(
        plan.segment.to_bits(),
        TIMER_MIN_SECONDS_BITS,
        "tail=+0.0 → max(tail,0.0001f) 微段（T2）"
    );

    // 微段到期：真 fire → 唤醒。
    tick(&mut domain, &map, plan.due);
    let t = thread(&domain, 2, 0);
    assert_eq!(t.runs, 2, "微段到期才唤醒");
    assert_eq!(
        domain.ai_drive.ai_global(2, "g").map(|c| c.value),
        Some(1)
    );
    assert_eq!(domain.ai_drive.timers.rearmed, 1, "整段到期一次重排");
    assert_eq!(domain.ai_drive.timers.fires, 1);
}

// ===== 5. 唤醒门（§3.3／A12、T07） =====

#[test]
fn thread_timer_gates_match_evidence() {
    let mut domain = TickExecDomain::new();
    domain
        .ai_drive
        .set_source(Box::new(MemSource::new(&[("tiny.ai", TINY_AI)])));
    let map = map_prog(MAP_START_MELEE);
    host_run(&mut domain, &map);
    assert_eq!(thread(&domain, 2, 0).runs, 1);

    // T07：世界未活跃 → 零执行零重排。
    domain.core.ai_mut().player(2).pause_count = 0;
    assert_eq!(
        domain.ai_thread_timer(2, 0),
        ThreadTimerAction::NoThread,
        "世界活跃门（[0x6fbe4238]∧[+0x3e0]!=0）不过 → 零执行"
    );
    assert_eq!(thread(&domain, 2, 0).runs, 1);

    domain.set_ai_world_active(true);
    // A12：pause_count=-1 → 重排 1.0s，不执行。
    domain.core.ai_mut().player(2).pause_count = -1;
    domain.ai_drive.take_notes();
    assert_eq!(
        domain.ai_thread_timer(2, 0),
        ThreadTimerAction::Reschedule(PAUSE_RETRY_SECONDS)
    );
    assert_eq!(thread(&domain, 2, 0).runs, 1, "暂停门阻断：线程不执行");
    let plan = domain.ai_drive.timers.plan(2, 0).expect("暂停重排挂单");
    assert_eq!(
        plan.segment, PAUSE_RETRY_SECONDS,
        "重排 1.0s（0x6fbb81d8）"
    );

    // 正值同样阻断（`!= 0` 判定，含负值）。
    domain.core.ai_mut().player(2).pause_count = 2;
    assert_eq!(
        domain.ai_thread_timer(2, 0),
        ThreadTimerAction::Reschedule(PAUSE_RETRY_SECONDS)
    );
    assert!(
        domain.ai_drive.timers.cancelled >= 1,
        "重排作废旧单（T04：old_node+0x10 |= 0x10000）"
    );

    // A12：pause_count=0 → 放行 Run（自保存位置续跑）。
    domain.core.ai_mut().player(2).pause_count = 0;
    domain.ai_drive.take_notes();
    assert_eq!(domain.ai_thread_timer(2, 0), ThreadTimerAction::Run);
    assert_eq!(thread(&domain, 2, 0).runs, 2, "放行后重跑一次");
    assert_eq!(
        domain.ai_thread_timer(2, 3),
        ThreadTimerAction::NoThread,
        "空槽无线程"
    );
}

#[test]
fn world_inactive_discards_thread_timer_node() {
    let mut domain = TickExecDomain::new();
    domain
        .ai_drive
        .set_source(Box::new(MemSource::new(&[("drowse.ai", DROWSE_AI)])));
    let map = map_prog(MAP_START_DROWSE);
    host_run(&mut domain, &map);
    assert!(domain.ai_drive.timers.is_armed(2, 0));
    // 世界未活跃：到期事件被吞（零执行零重排），计划丢弃。
    tick(&mut domain, &map, 2.5);
    assert_eq!(thread(&domain, 2, 0).runs, 1, "世界未活跃：不唤醒");
    assert!(!domain.ai_drive.timers.is_armed(2, 0), "计划已丢弃（T07）");
}

// ===== 6. 零时长钳位（§3.2／T02） =====

#[test]
fn non_positive_duration_clamps_to_minimum() {
    let mut domain = TickExecDomain::new();
    domain
        .ai_drive
        .set_source(Box::new(MemSource::new(&[("drowse.ai", DROWSE_AI)])));
    domain.set_ai_world_active(true);
    let map = map_prog(MAP_START_DROWSE);
    host_run(&mut domain, &map);
    // 直接经排程原语验钳位（`ScheduleTimer(0.0/-5.0)` → `0x38d1b717`）。
    let core = &mut domain.core;
    for d in [0.0f32, -5.0] {
        let plan = domain.ai_drive.timers.schedule(core, 7, 0, 0.0, d);
        assert_eq!(
            plan.segment.to_bits(),
            TIMER_MIN_SECONDS_BITS,
            "dur={d} 钳 0.0001f（T02）"
        );
    }
}

// ===== 7. 嵌套 StartThread（§3.5／S01–S04） =====

#[test]
fn start_thread_fills_six_slots_and_children_run_synchronously() {
    let mut domain = TickExecDomain::new();
    domain
        .ai_drive
        .set_source(Box::new(MemSource::new(&[("fork.ai", FORK_AI)])));
    let map = map_prog(MAP_START_FORK);
    host_run(&mut domain, &map);

    let p = domain.core.ai().player_if(2).expect("AI 玩家 2");
    assert_eq!(
        p.threads.active(),
        6,
        "main 占槽 0＋5 个子线程；第 6/7 次 StartThread 满 6 槽零副作用（S01）"
    );
    for i in 1..6 {
        let t = p.threads.thread(i).expect("子线程占槽 1..5");
        assert_ne!(t.code, 0, "子线程带目标进入字");
        assert_eq!(t.runs, 1, "`Init` 同步直跑 `Run`（S03）：内层先跑完");
        assert_eq!(t.last_exit.map(|e| e.code), Some(EXIT_COMPLETED));
    }
    assert_eq!(thread(&domain, 2, 0).runs, 1, "外层 main 亦跑完");
    assert_eq!(p.cur_thread_idx, -1, "[+0x29c] 栈式复原（S04）");
    assert_context_restored(&domain, 2);
}

// ===== 8. 空上下文（G10／N28–N35） =====

#[test]
fn null_context_unguarded_native_fails_explicitly() {
    let mut domain = TickExecDomain::new();
    // 无运行窗（`[0x6fbf1854]==0`）：82 名无守卫 native 显式失败，禁回退槽 0。
    let err = domain
        .core
        .try_call("GetAiPlayer", &[])
        .expect_err("无守卫 native 在空上下文必须显式失败");
    assert_eq!(err.name, "GetAiPlayer");
    assert!(err.what.contains("空上下文"));
    for name in ["StartThread", "CommandsWaiting", "MeleeDifficulty"] {
        assert!(
            domain.core.try_call(name, &[]).is_err(),
            "{name} 属无守卫类（N28–N35 实测崩）"
        );
    }
    // 空守卫 void：零副作用 no-op。
    assert!(domain.core.try_call("Sleep", &[]).is_ok());
    assert!(domain.core.try_call("SetNewHeroes", &[]).is_ok());
    // 空守卫返 0（含 `TownWithMine` 返 0 而非 -1）。
    let slot = domain.core.try_call("TownWithMine", &[]).expect("空守卫返 0");
    assert_eq!(slot.value, 0);
    let slot = domain.core.try_call("GetGoldOwned", &[]).expect("空守卫返 0");
    assert_eq!(slot.value, 0);
}

// ===== 9. 供给面未装／失败 =====

#[test]
fn missing_unit_source_leaves_thread_unrun_and_notifies_once() {
    let mut domain = TickExecDomain::new();
    let map = map_prog(MAP_START_MELEE);
    host_run(&mut domain, &map);
    assert_eq!(thread(&domain, 2, 0).runs, 0, "无单元供给面：线程不执行");
    assert_eq!(
        domain.ai_drive.notes(),
        &[DriveNote::ScriptSourceUnavailable { slot: 2 }]
    );
    domain.drive_ai_threads();
    domain.drive_ai_threads();
    assert_eq!(domain.ai_drive.notes().len(), 1, "缺供给面注记只落一次");

    domain
        .ai_drive
        .set_source(Box::new(MemSource::new(&[("tiny.ai", TINY_AI)])));
    let report = domain.drive_ai_threads();
    assert_eq!((report.units_attached, report.first_runs), (1, 1));
    assert_eq!(thread(&domain, 2, 0).runs, 1);
}

#[test]
fn unit_failure_is_recorded_and_not_retried() {
    let mut domain = TickExecDomain::new();
    domain.ai_drive.set_source(Box::new(FailSource));
    let map = map_prog(MAP_START_MELEE);
    host_run(&mut domain, &map);
    assert_eq!(thread(&domain, 2, 0).runs, 0, "单元不可得：线程不执行");
    let failed = AiUnitFailure::Unavailable("供给面失败样板（装载/编译）".into());
    assert_eq!(
        domain.ai_drive.notes(),
        &[DriveNote::UnitFailed {
            slot: 2,
            failure: failed.clone()
        }]
    );
    domain.drive_ai_threads();
    assert_eq!(domain.ai_drive.notes().len(), 1, "已判失败的单元不重试");

    domain.core.ai_mut().start_ai_script(3, None);
    domain.drive_ai_threads();
    assert_eq!(domain.ai_drive.notes().len(), 2);
    assert_eq!(
        domain.ai_drive.notes()[1],
        DriveNote::UnitFailed {
            slot: 3,
            failure: AiUnitFailure::NameUnavailable
        }
    );
}

// ===== 10. 返回码域覆盖（`EXIT_*` 常量锚） =====

#[test]
fn return_code_domain_matches_evidence() {
    assert_eq!(EXIT_COMPLETED, 1);
    assert_eq!(EXIT_OP_LIMIT, 2);
    assert_eq!(EXIT_SUSPEND, 3);
    assert_eq!(EXIT_SYNC_WAIT, 4);
    assert_eq!(EXIT_FUNC_NOT_FOUND, 5);
    assert_eq!(EXIT_ERROR, 6);
    // 处置分叉（§3.1）：仅 2/3 重排；2/3/4 保保存位置。
    assert_eq!(
        ReturnCodeDisposition::of(EXIT_OP_LIMIT, 9.0).reschedule(),
        Some(PAUSE_RETRY_SECONDS)
    );
    assert_eq!(
        ReturnCodeDisposition::of(EXIT_SUSPEND, 2.5).reschedule(),
        Some(2.5)
    );
    assert_eq!(
        ReturnCodeDisposition::of(EXIT_SYNC_WAIT, 2.5).reschedule(),
        None
    );
    assert_eq!(
        ReturnCodeDisposition::of(EXIT_COMPLETED, 2.5).reschedule(),
        None
    );
    assert!(ReturnCodeDisposition::of(EXIT_SYNC_WAIT, 0.0).keeps_resume());
}

// ===== 6. EvalHeroSkill 临时子 VM（§3.5／H01–H04） =====

/// H04 的 AI 单元：`main` 空；`HeroLevels` 写全局 `hero_ran` 后返回 42。
/// `SetHeroLevels(function HeroLevels)` 由宿主写 `[+0x40]`；`EvalHeroSkill`
/// 派生**临时子 VM**自该入口跑 300000，不跑 `<init>`。
const HERO_AI: &str = "\
globals
    integer hero_ran = 0
endglobals

function main takes nothing returns nothing
endfunction

function HeroLevels takes nothing returns integer
    set hero_ran = 7
    return 42
endfunction
";

const MAP_START_HERO: &str = "\
native StartMeleeAI takes player whichPlayer, string script returns nothing
native Player takes integer number returns player

function main takes nothing returns nothing
    call StartMeleeAI(Player(2), \"hero.ai\")
endfunction
";

/// H01：`threads[0]` 空 → 返 0（零副作用）。
#[test]
fn eval_hero_skill_no_thread_returns_zero() {
    let mut domain = TickExecDomain::new();
    domain.ai_drive.set_source(Box::new(MemSource::new(&[(
        "hero.ai",
        HERO_AI,
    )])));
    // 未走 host_run → 玩家槽未建 → `player_if(2)` 为 None。
    assert_eq!(domain.ai_drive.eval_hero_skill(&mut domain.core, 2), None);
}

/// H02：`[+0x40]==0` → 返 0（线程在册但无 hero 回调）。
#[test]
fn eval_hero_skill_no_hero_code_returns_zero() {
    let mut domain = TickExecDomain::new();
    domain.ai_drive.set_source(Box::new(MemSource::new(&[(
        "hero.ai",
        HERO_AI,
    )])));
    let map = map_prog(MAP_START_HERO);
    host_run(&mut domain, &map);
    assert_eq!(
        domain.ai_drive.eval_hero_skill(&mut domain.core, 2),
        Some(0),
        "无 `[+0x40]` 回调返 0（H02）"
    );
    assert_eq!(
        domain.ai_drive.ai_global(2, "hero_ran").unwrap().value,
        0,
        "返 0 路径零副作用"
    );
}

/// H03/H04：`threads[0]`＋`[+0x40]` 齐备 → 切 `[0x6fbf1854]`、置
/// `cur_hero`、临时子 VM 跑 `HeroLevels`（300000，无 `<init>`）、销 VM、
/// 清 `cur_hero`、复原 `[0x6fbf1854]`、返 `42`。
#[test]
fn eval_hero_skill_runs_temporary_vm_and_restores_context() {
    let mut domain = TickExecDomain::new();
    domain.ai_drive.set_source(Box::new(MemSource::new(&[(
        "hero.ai",
        HERO_AI,
    )])));
    let map = map_prog(MAP_START_HERO);

    // 取 `HeroLevels` 的入口字（JASS 函数引用值＝entry_word）。
    let hero_code = {
        let compiled = compile_prog(&[
            SourceFile {
                name: "common.j",
                text: STUB_COMMON_J,
            },
            SourceFile {
                name: "common.ai",
                text: STUB_COMMON_AI,
            },
            SourceFile {
                name: "hero.ai",
                text: HERO_AI,
            },
        ]);
        compiled
            .loaded
            .funcs
            .iter()
            .find(|f| f.name.as_deref() == Some("HeroLevels"))
            .expect("HeroLevels 在装载表")
            .entry_word as u32
    };
    host_run(&mut domain, &map);
    domain.core.ai_mut().player(2).set_hero_levels(hero_code);

    // 外层上下文：当前槽 None、cur_hero None；调用后须复原（H04）。
    let ret = domain.ai_drive.eval_hero_skill(&mut domain.core, 2);
    assert_eq!(ret, Some(42), "临时子 VM 返回 HeroLevels 的返回值（H04）");
    assert_eq!(
        domain.ai_drive.ai_global(2, "hero_ran").unwrap().value,
        7,
        "临时子 VM 自 `[+0x40]` 入口跑过，写全局"
    );
    assert_context_restored(&domain, 2);
    assert_eq!(
        domain.core.ai().player_if(2).unwrap().cur_hero,
        None,
        "`SetCurrentHero(0)` 复原（H04）"
    );
    // 主 VM 仍在册（临时 VM 销毁不影响已装单元）。
    assert!(
        domain.ai_drive.ai_global(2, "hero_ran").is_some(),
        "销临时 VM 后主 VM 全局仍在"
    );
}
