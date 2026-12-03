//! E-0330 Q2.3 AI 线程驱动路径（直跑部分）验收套件（2026-12-03 AI-DRIVE-W 纯消费写码窗）。
//!
//! 边界（任务记录 `.zcode/plans/battle-ai-drive-20261203.md` 闭合核查）：
//! - **接的**：`StartMeleeAI／StartCampaignAI` 登记启动请求→驱动装三文件单元、建每玩家
//!   独立 VM→以 `AI_OP_LIMIT` 首跑 `"main"`→VM 返回码原样落线程；运行期切/恢复
//!   `cur_thread_idx`（`+0x29c`）与当前 AI 槽（读方 B10/C17/W01 有向量）。
//! - **Pending**：`CAiThread::Run@0x6f890960` 返回码分叉零向量——驱动对任何返回码都
//!   不重排、不收尾；`0xd01bf` 排程/重启、`code≠0` 执行、VM 挂起返 3 同为 Pending。
//! - **有向量接成入口**：natives-emu A12 暂停门（`pause_count != 0`→重排 1.0s 不执行；
//!   `== 0`→Run）。
//!
//! 编译器模块不入 lib（`script_bootstrap`／tests `#[path]` 同口径）：测试侧以 `#[path]`
//! 接入并实现驱动的单元供给面（生产路径由宿主供给——未装即显式 Pending）。
#![allow(dead_code)]

mod common;

#[path = "../src/script_runtime/compiler.rs"]
mod compiler;

use std::collections::BTreeMap;

use compiler::{compile_unit, CompileOptions, SourceFile};
use war3::jass::stream::{load_stream, LoadedStream};
use war3::jass::{EXIT_COMPLETED, EXIT_FUNC_NOT_FOUND, EXIT_OP_LIMIT};
use war3::script_runtime::ai_natives::entry::ThreadTimerAction;
use war3::script_runtime::boot::{self, CompiledProgram, BOOT_OP_LIMIT};
use war3::script_runtime::stream_vm::VmSession;
use war3::script_runtime::tick_exec::TickExecDomain;
use war3::world_runtime::ai::drive::{
    AiCompiledUnit, AiScriptUnitSource, AiUnitFailure, DriveNote, ReturnCodeDisposition,
};
use war3::world_runtime::ai::{ThreadRunExit, AI_OP_LIMIT, PAUSE_RETRY_SECONDS};

// ===== 桩语料（单元机制面；真档见 battle_ai_drive_corpus_e0330） =====

/// 桩 `common.j`：仅本套件 AI 脚本与地图脚本用到的主表 native（签名取
/// `jass::native_table.rs`：`Player (I)Hplayer;`、`CommandAI (Hplayer;II)V`）。
const STUB_COMMON_J: &str = "\
native Player takes integer number returns player
native CommandAI takes player whichPlayer, integer command, integer data returns nothing
";

/// 桩 `common.ai`：AI 专属 native（`GetAiPlayer ()I`、`CommandsWaiting ()I`、
/// `PopLastCommand ()V`、`Sleep (R)V`、`StartThread (C)V`）。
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

/// `main` 空转不退：首跑必耗尽 op 预算。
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

/// `main` 只调一次 `Sleep(2.5)`。
const DROWSE_AI: &str = "\
function main takes nothing returns nothing
    call Sleep(2.5)
endfunction
";

const MAP_START_DROWSE: &str = "\
native StartMeleeAI takes player whichPlayer, string script returns nothing
native Player takes integer number returns player

function main takes nothing returns nothing
    call StartMeleeAI(Player(2), \"drowse.ai\")
endfunction
";

/// `main` 连调 7 次 `StartThread(function worker)`。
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

const MAP_START_NO_MAIN: &str = "\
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

// ===== 首跑直跑部分 =====

#[test]
fn first_run_after_host_run_observes_exit_and_restores_context() {
    let mut domain = TickExecDomain::new();
    domain
        .ai_drive
        .set_source(Box::new(MemSource::new(&[("tiny.ai", TINY_AI)])));
    let map = map_prog(MAP_START_MELEE);
    host_run(&mut domain, &map);

    let p = domain
        .core
        .ai()
        .player_if(2)
        .expect("StartMeleeAI(Player(2)) 建 AI 玩家 2");
    assert_eq!(
        p.script_name.as_deref(),
        Some("tiny.ai"),
        "脚本名经桥内字面量串表解析后登记"
    );
    assert!(p.script_compiled && p.vm_instance != 0, "启动落位沿 R79");
    let t = thread(&domain, 2, 0);
    assert_eq!((t.code, t.runs), (0, 1), "main 线程占槽 0 且首跑一次");
    assert_eq!(
        p.threads.active(),
        1,
        "「其他返回码→线程结束」属 Run 分叉（零向量）：驱动不收尾、不释放槽"
    );
    let exit = t.last_exit.expect("VM 返回码原样落线程");
    assert_eq!(exit.code, EXIT_COMPLETED);
    assert_eq!(
        t.return_code_disposition(),
        Some(ReturnCodeDisposition::EvidencePending {
            code: EXIT_COMPLETED
        }),
        "Run 返回码分叉零向量——处置 Pending"
    );
    assert!(!t.waiting, "处置 Pending：不置等待态");
    assert_eq!(
        domain.ai_drive.ai_global(2, "g_p").map(|c| c.value),
        Some(2)
    );
    assert_context_restored(&domain, 2);
    assert_eq!(domain.ai_drive.notes(), &[], "首跑无异常注记");
}

#[test]
fn first_run_is_deferred_until_host_run_returns() {
    let mut domain = TickExecDomain::new();
    domain
        .ai_drive
        .set_source(Box::new(MemSource::new(&[("tiny.ai", TINY_AI)])));
    let map = map_prog(MAP_START_MELEE);
    // 宿主直接经会话跑（不经域的 run 尾调用点）。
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

#[test]
fn first_run_executes_init_before_main() {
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
    assert!(
        g.initialized,
        "全局初值只由 <init> 落（Run 的 run-by-name 带 run_init，E-0211 J3 §5 形参对位）"
    );
    assert_eq!(g.value, 8);
}

#[test]
fn missing_main_records_exit_5() {
    let mut domain = TickExecDomain::new();
    domain
        .ai_drive
        .set_source(Box::new(MemSource::new(&[("nomain.ai", NO_MAIN_AI)])));
    let map = map_prog(MAP_START_NO_MAIN);
    host_run(&mut domain, &map);
    let t = thread(&domain, 2, 0);
    assert_eq!(t.runs, 1);
    assert_eq!(
        t.last_exit,
        Some(ThreadRunExit {
            code: EXIT_FUNC_NOT_FOUND,
            dispatched: 0,
        }),
        "名查不中→引擎返回码 5（E-0211 J3 §5）"
    );
}

// ===== 返回码处置 Pending =====

#[test]
fn op_limit_yields_exit_2_and_is_not_restarted() {
    let mut domain = TickExecDomain::new();
    domain
        .ai_drive
        .set_source(Box::new(MemSource::new(&[("spin.ai", SPIN_AI)])));
    let map = map_prog(MAP_START_SPIN);
    host_run(&mut domain, &map);

    let t = thread(&domain, 2, 0);
    let exit = t.last_exit.expect("返回码落线程");
    assert_eq!(exit.code, EXIT_OP_LIMIT, "超 op 预算返 2（E-0211 J3 §4）");
    assert_eq!(
        exit.dispatched, AI_OP_LIMIT,
        "op 预算＝派发条数上限（0x493e0）"
    );
    assert_eq!(AI_OP_LIMIT, 300_000);
    assert_eq!(
        t.return_code_disposition(),
        Some(ReturnCodeDisposition::EvidencePending {
            code: EXIT_OP_LIMIT
        })
    );
    assert!(
        !t.waiting,
        "返 2→排 1.0s 属 Run 分叉（零向量）：驱动不置等待态"
    );

    // 帧泵尾调用点在场，但重启 Pending：线程不重跑、无定时请求。
    for i in 0..4 {
        domain.on_game_tick(&map.program(), true, false, 0.25 * (i as f32 + 1.0));
    }
    assert_eq!(
        thread(&domain, 2, 0).runs,
        1,
        "超限重启 Pending：帧泵不重跑"
    );
    assert!(
        domain.ai_drive.notes().iter().all(|n| !matches!(
            n,
            DriveNote::TimerReschedulePending { .. } | DriveNote::TimerRestartPending { .. }
        )),
        "驱动不自发定时请求"
    );
    assert_context_restored(&domain, 2);
}

#[test]
fn sleep_native_records_request_without_placing_wait_state() {
    let mut domain = TickExecDomain::new();
    domain
        .ai_drive
        .set_source(Box::new(MemSource::new(&[("drowse.ai", DROWSE_AI)])));
    let map = map_prog(MAP_START_DROWSE);
    host_run(&mut domain, &map);

    let t = thread(&domain, 2, 0);
    assert_eq!(
        t.sleep_requested.map(f32::to_bits),
        Some(2.5f32.to_bits()),
        "Sleep 臂只把请求时长记到当前线程"
    );
    assert!(!t.waiting, "Sleep 臂不置等待态（Run 返 3 分支零向量）");
    assert_eq!(t.sleep_remaining, 0.0);
    // 产品 VM 未承载挂起返 3（登记 G7）：执行越过 Sleep 直至函数返回。
    assert_eq!(t.last_exit.map(|e| e.code), Some(EXIT_COMPLETED));
    assert_eq!(t.runs, 1);
    assert_context_restored(&domain, 2);
}

// ===== A12 暂停门（显式 0xd01bf 事件入口） =====

#[test]
fn thread_timer_gate_matches_a12() {
    let mut domain = TickExecDomain::new();
    domain
        .ai_drive
        .set_source(Box::new(MemSource::new(&[("tiny.ai", TINY_AI)])));
    let map = map_prog(MAP_START_MELEE);
    host_run(&mut domain, &map);
    assert_eq!(thread(&domain, 2, 0).runs, 1);

    // A12：pause_count=-1 → 重排 1.0s（0x6fbb81d8），不执行。
    domain.core.ai_mut().player(2).pause_count = -1;
    domain.ai_drive.take_notes();
    assert_eq!(
        domain.ai_thread_timer(2, 0),
        ThreadTimerAction::Reschedule(PAUSE_RETRY_SECONDS)
    );
    // 正值同样阻断（`!= 0` 判定）。
    domain.core.ai_mut().player(2).pause_count = 2;
    assert_eq!(
        domain.ai_thread_timer(2, 0),
        ThreadTimerAction::Reschedule(PAUSE_RETRY_SECONDS)
    );
    assert_eq!(thread(&domain, 2, 0).runs, 1, "阻断：线程不执行");
    let blocked = vec![
        DriveNote::TimerReschedulePending {
            slot: 2,
            thread: 0,
            secs: PAUSE_RETRY_SECONDS,
        };
        2
    ];
    assert_eq!(
        domain.ai_drive.notes(),
        &blocked,
        "重排只记 Pending（排程原语未证）"
    );
    assert_context_restored(&domain, 2);

    // A12：pause_count=0 → 放行 Run。
    domain.core.ai_mut().player(2).pause_count = 0;
    domain.ai_drive.take_notes();
    assert_eq!(domain.ai_thread_timer(2, 0), ThreadTimerAction::Run);
    assert_eq!(
        thread(&domain, 2, 0).runs,
        1,
        "已跑线程的重启 Pending：续跑体 FUN_6f7f1970 未承载，不从函数头重跑"
    );
    assert_eq!(
        domain.ai_drive.notes(),
        &[DriveNote::TimerRestartPending { slot: 2, thread: 0 }]
    );
    assert_eq!(
        domain.ai_thread_timer(2, 3),
        ThreadTimerAction::NoThread,
        "空槽无线程"
    );
}

// ===== 线程槽与 code 线程 =====

#[test]
fn start_thread_fills_six_slots_and_code_threads_stay_pending() {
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
        "main 占槽 0＋5 个 code 线程；第 6/7 次 StartThread 满 6 槽丢弃"
    );
    for i in 1..6 {
        let t = p.threads.thread(i).expect("code 线程占槽 1..5");
        assert_ne!(t.code, 0, "code 线程带目标进入字");
        assert_eq!(
            t.runs, 0,
            "code≠0 的按码执行 Pending（FUN_6f7e2fa0 仅伪码）"
        );
    }
    let code_pending = |d: &TickExecDomain| {
        d.ai_drive
            .notes()
            .iter()
            .filter(|n| matches!(n, DriveNote::CodeRunPending { .. }))
            .count()
    };
    assert_eq!(code_pending(&domain), 5);
    domain.drive_ai_threads();
    domain.drive_ai_threads();
    assert_eq!(code_pending(&domain), 5, "Pending 注记不重复");
    assert_eq!(thread(&domain, 2, 0).runs, 1);
}

// ===== 供给面未装／失败 =====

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

    // 装上供给面后补跑（迟装不丢请求）。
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

    // 脚本名是运行期串（不达桥）→ NameUnavailable。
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
