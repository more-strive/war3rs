//! AI 线程驱动路径（E-0330 Q2.3 直跑部分；2026-12-03 AI-DRIVE-W 纯消费写码）。
//!
//! **接的（证据闭合＋向量覆盖）**
//! - `StartMeleeAI／StartCampaignAI`（`0x6f895040`→`CAiPlayer::StartScript`
//!   `0x6f8a0b00`）登记启动请求后，由本驱动在**宿主 run／帧泵返回后**取待首跑
//!   线程：装三文件单元 `{common.j, common.ai, script}`（装载序＝`FUN_6f8a0b00`：
//!   common.j→common.ai→脚本；单元由宿主供给面 [`AiScriptUnitSource`] 给出——
//!   编译器模块不入 lib）、建每玩家独立 VM（`[CAiPlayer+0x24c]` 实例的产品面：
//!   编译产物＋会话全局表/串堆）、跑 `"main"`（`CAiThread::Run@0x6f890960`：
//!   `code==0`→`"main"`、`op_limit=AI_OP_LIMIT(0x493e0)`——二者有静态锚
//!   `push 0x493e0`／`mov edx,0x6f96fbe0`，35/35；`run_init=true` 取自在档 `Run`
//!   伪码 `FUN_6f7e2f60(0,1,1,300000)` 与 E-0211 J3 §5 的形参对位——**伪码级**，
//!   任务记录 G8），VM 返回码**原样**落线程 [`AiThread::last_exit`]。op 预算＝
//!   派发条数（E-0211 J3 §4，`stream_vm::dispatch_loop`）。
//! - 运行窗内切/恢复 `[CAiPlayer+0x29c]`（在档 `Run` 伪码形）与当前 AI 槽
//!   （`[0x6fbf1854]` 读方 B10/C17/W01 有向量；写方未证——产品以
//!   `AiWorldState::current_slot` 承载读方语义）。
//! - natives-emu **A12** 暂停门：`CAiThread::OnTimer@0x6f8924a0` 的
//!   `[CAiPlayer+0x1d8] != 0`（含负值）→重排 `1.0s` 不执行；`== 0`→Run。
//!   经 [`AiThreadDrive::thread_timer`] 显式事件入口接出。
//!
//! **留显式 Pending 的（零向量或执行器未承载——不凭伪码落行为码）**
//! - `Run` 对返回码的处置（返 2→排 1.0s／返 3→按时长排／其他→线程结束）：
//!   `Run` 体在 emu 探针里是钩子替身，返回码分叉零向量 → 任何码都不重排、
//!   不收尾（[`ReturnCodeDisposition::EvidencePending`]）。
//! - `CAiThread::ScheduleTimer@0x6f892360` 体与 `0xd01bf` 投递链
//!   （`0x6f8a1ac0` 未取证）：产品定时器域与 `0xd01bf` 之间无在档连接 →
//!   驱动不排定时、不自动重启；Sleep／超限后的续跑体 `FUN_6f7f1970` 未承载。
//! - `code≠0` 线程的按码执行（`FUN_6f7e2fa0` 仅伪码）：只登记不执行。
//! - VM 挂起返 3（解释器 `0x15` 臂 `inst+0x34≠0`）：产品 VM 无挂起面，越过
//!   `Sleep` 继续执行；`Sleep` 臂只把请求时长记到线程。
//!
//! 空洞清单（地址＋所需输入/输出）见任务记录
//! `.zcode/plans/battle-ai-drive-20261203.md`「未决项」G1–G12。

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::jass::stream::{load_stream, LoadedStream, MAIN_FUNC_NAME};
use crate::jass::EXIT_FUNC_NOT_FOUND;
use crate::script_runtime::ai_natives::entry::{self, ThreadTimerAction};
use crate::script_runtime::boot::{self, CompiledProgram};
use crate::script_runtime::stream_vm::{StringHeap, VarCell, VmError, VmSession};
use crate::script_runtime::tick_exec::TickExecCore;

use super::player::{AiThread, ThreadRunExit};
use super::{AI_OP_LIMIT, AI_THREAD_SLOTS};

/// 已编译的三文件 AI 脚本单元（`FUN_6f8a0b00` 的三缓冲编译产物；编译器模块
/// 不入 lib——沿 `script_bootstrap`／tests `#[path]` 口径由宿主供给已编译单元）。
#[derive(Debug, Clone)]
pub struct AiCompiledUnit {
    /// 指令字流。
    pub words: Vec<u32>,
    /// symref 侧表（字面量串表＝VM 运行期名解析供给面）。
    pub symbol_names: Vec<String>,
}

/// 单元不可得的结构化原因（引擎侧＝`FUN_6f89d6f0` 取文件返空；失败面细节
/// 未取证——产品面结构化记录，线程不执行、不重试）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AiUnitFailure {
    /// 脚本名是运行期串（不达桥）——`StartScript(param_1)` 无名可装。
    NameUnavailable,
    /// 装载/编译/装载遍失败（宿主供给面给出的结构化描述）。
    Unavailable(String),
}

/// 三文件单元供给面（宿主实现；未装＝生产路径当前态，驱动记 Pending）。
///
/// 实现须按 E-0130 生效序取 `{common.j, common.ai, 脚本}`（引擎 `FUN_6f89d6f0`
/// 按名读档链），不得沿用被覆盖份。脚本名由驱动给出——名字不达桥（运行期串）
/// 时驱动不问供给面，直接判 [`AiUnitFailure::NameUnavailable`]。
pub trait AiScriptUnitSource: fmt::Debug {
    fn ai_script_unit(&self, script: &str) -> Result<AiCompiledUnit, AiUnitFailure>;
}

/// VM 运行的阶段（`run-by-name`：先逐 `<init>`，后目标函数）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrivePhase {
    /// `<init>` 链之一（结果不设门——引擎形，如实收集）。
    Init,
    /// 目标函数（`"main"`）。
    Main,
}

/// 驱动注记（结构化 Pending／失败面；审计读数，不入触发器 journal）。
#[derive(Debug, Clone, PartialEq)]
pub enum DriveNote {
    /// 启动请求在册但宿主未装单元供给面——线程不执行；每玩家一次（装上后可再记）。
    ScriptSourceUnavailable { slot: i32 },
    /// 单元不可得（已判失败、不重试）。
    UnitFailed { slot: i32, failure: AiUnitFailure },
    /// VM 结构化失败（引擎对应失败面未取证——产品不吞错）。
    VmError {
        slot: i32,
        thread: usize,
        phase: DrivePhase,
        error: VmError,
    },
    /// `code≠0` 线程的按码执行 Pending（`FUN_6f7e2fa0` 仅伪码）；每线程一次。
    CodeRunPending { slot: i32, thread: usize, code: u32 },
    /// A12 暂停门要求重排 `secs` 秒——`ScheduleTimer@0x6f892360` 未取证，不排
    /// 定时；每次事件一条。
    TimerReschedulePending { slot: i32, thread: usize, secs: f32 },
    /// 暂停门放行但线程已跑过——重启（续跑体 `FUN_6f7f1970`）未承载；每次事件
    /// 一条。
    TimerRestartPending { slot: i32, thread: usize },
}

/// `CAiThread::Run` 对 VM 返回码的处置。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReturnCodeDisposition {
    /// 该返回码下 `Run@0x6f890960` 的重排/收尾行为未取证（零向量）——驱动不
    /// 重排、不收尾。
    EvidencePending { code: u32 },
}

/// 驱动一步的读数。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DriveReport {
    /// 本次新装的三文件单元数。
    pub units_attached: u32,
    /// 本次执行的首跑数。
    pub first_runs: u32,
}

/// 每玩家独立 VM（`[CAiPlayer+0x24c]` 实例的产品面：编译产物＋会话全局表/串堆）。
struct AiScriptVm {
    unit: AiCompiledUnit,
    loaded: LoadedStream,
    globals: BTreeMap<String, VarCell>,
    strings: StringHeap,
}

/// 运行期串堆无 `Debug`（`stream_vm.rs` 不在本窗文件面）——审计面只透出其余三件。
impl fmt::Debug for AiScriptVm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AiScriptVm")
            .field("unit", &self.unit)
            .field("loaded", &self.loaded)
            .field("globals", &self.globals)
            .finish_non_exhaustive()
    }
}

#[derive(Debug)]
enum Attachment {
    Vm(Box<AiScriptVm>),
    /// 已判失败（原因在 [`DriveNote::UnitFailed`] 注记；不重试）。
    Failed,
}

/// AI 线程驱动：宿主 run／帧泵返回后步进（调用点在
/// `script_runtime::tick_exec::TickExecDomain`）。
#[derive(Debug, Default)]
pub struct AiThreadDrive {
    source: Option<Box<dyn AiScriptUnitSource + Send + Sync>>,
    /// 玩家槽→已装单元（或已判失败）。
    vms: BTreeMap<i32, Attachment>,
    source_unavailable_noted: BTreeSet<i32>,
    code_pending_noted: BTreeSet<(i32, usize)>,
    notes: Vec<DriveNote>,
}

impl AiThreadDrive {
    pub fn new() -> Self {
        Self::default()
    }

    /// 装单元供给面（迟装不丢在册启动请求）。
    pub fn set_source(&mut self, source: Box<dyn AiScriptUnitSource + Send + Sync>) {
        self.source = Some(source);
        self.source_unavailable_noted.clear();
    }

    /// 驱动注记只读视图。
    pub fn notes(&self) -> &[DriveNote] {
        &self.notes
    }

    /// 取走驱动注记。
    pub fn take_notes(&mut self) -> Vec<DriveNote> {
        std::mem::take(&mut self.notes)
    }

    /// 该玩家的单元是否已装且可用。
    pub fn has_vm(&self, slot: i32) -> bool {
        matches!(self.vms.get(&slot), Some(Attachment::Vm(_)))
    }

    /// AI 独立 VM 会话全局读面（未装单元为 `None`）。
    pub fn ai_global(&self, slot: i32, name: &str) -> Option<&VarCell> {
        match self.vms.get(&slot) {
            Some(Attachment::Vm(vm)) => vm.globals.get(name),
            _ => None,
        }
    }

    /// 已启动脚本（`+0x248` 已编译）的玩家槽升序列。
    fn started_slots(core: &TickExecCore) -> Vec<i32> {
        core.ai()
            .players
            .values()
            .filter(|p| p.script_compiled)
            .map(|p| p.slot)
            .collect()
    }

    /// 驱动一步：为已启动脚本的玩家装单元，并对待首跑的 `"main"` 线程
    /// （`code==0`、未跑过）各首跑一次。**不做**返回码处置/排程/重启（Pending）。
    pub fn drive(&mut self, core: &mut TickExecCore) -> DriveReport {
        let mut report = DriveReport::default();
        for slot in Self::started_slots(core) {
            if !self.vms.contains_key(&slot) && self.attach(core, slot) {
                report.units_attached += 1;
            }
            if !self.has_vm(slot) {
                continue;
            }
            for idx in 0..AI_THREAD_SLOTS {
                let thread = core
                    .ai()
                    .player_if(slot)
                    .and_then(|p| p.threads.thread(idx));
                let Some((code, runs)) = thread.map(|t| (t.code, t.runs)) else {
                    continue;
                };
                if code != 0 {
                    // code≠0 的按码执行 Pending：单元已装、线程在册，只登记一次。
                    if runs == 0 && self.code_pending_noted.insert((slot, idx)) {
                        self.notes.push(DriveNote::CodeRunPending {
                            slot,
                            thread: idx,
                            code,
                        });
                    }
                    continue;
                }
                if runs == 0 && self.first_run(core, slot, idx) {
                    report.first_runs += 1;
                }
            }
        }
        report
    }

    /// 为玩家装单元；返回是否已装（未装时已落注记：供给面缺席一次／单元失败）。
    fn attach(&mut self, core: &mut TickExecCore, slot: i32) -> bool {
        if self.source.is_none() {
            if self.source_unavailable_noted.insert(slot) {
                self.notes.push(DriveNote::ScriptSourceUnavailable { slot });
            }
            return false;
        }
        let script = core
            .ai()
            .player_if(slot)
            .and_then(|p| p.script_name.clone());
        let Some(script) = script else {
            self.fail(slot, AiUnitFailure::NameUnavailable);
            return false;
        };
        let source = self.source.as_ref().expect("供给面在册");
        let unit = match source.ai_script_unit(&script) {
            Ok(unit) => unit,
            Err(failure) => {
                self.fail(slot, failure);
                return false;
            }
        };
        match load_stream(&unit.words, &|k| unit.symbol_names.get(k as usize).cloned()) {
            Ok(loaded) => {
                let vm = AiScriptVm {
                    unit,
                    loaded,
                    globals: BTreeMap::new(),
                    strings: StringHeap::new(),
                };
                self.vms.insert(slot, Attachment::Vm(Box::new(vm)));
                true
            }
            Err(e) => {
                self.fail(
                    slot,
                    AiUnitFailure::Unavailable(format!("装载遍失败: {e:?}")),
                );
                false
            }
        }
    }

    /// 单元判失败（不重试；注记一次）。
    fn fail(&mut self, slot: i32, failure: AiUnitFailure) {
        self.vms.insert(slot, Attachment::Failed);
        self.notes.push(DriveNote::UnitFailed { slot, failure });
    }

    /// 首跑线程的 `"main"`（仅 `code==0` 且未跑过的线程）；返回是否执行。
    fn first_run(&mut self, core: &mut TickExecCore, slot: i32, idx: usize) -> bool {
        let unrun = core
            .ai()
            .player_if(slot)
            .and_then(|p| p.threads.thread(idx))
            .is_some_and(|t| t.code == 0 && t.runs == 0);
        if !unrun {
            return false;
        }
        // 取出独占（会话借用桥＝core；全局表/串堆随单元往返）。
        let vm = match self.vms.remove(&slot) {
            Some(Attachment::Vm(vm)) => *vm,
            other => {
                if let Some(a) = other {
                    self.vms.insert(slot, a);
                }
                return false;
            }
        };
        let AiScriptVm {
            unit,
            loaded,
            mut globals,
            mut strings,
        } = vm;
        // 运行窗：切 [CAiPlayer+0x29c]（在档 Run 伪码形）与当前 AI 槽（读方语义）。
        let saved_slot = core.ai().current_slot;
        let saved_idx = core.ai_mut().player(slot).cur_thread_idx;
        core.ai_mut().current_slot = Some(slot);
        core.ai_mut().player(slot).cur_thread_idx = idx as i32;
        // 桥内串 id 解析面切到本单元的字面量串表（宿主表由调用点恢复）。
        core.set_literal_strings(&unit.symbol_names);
        let program = CompiledProgram {
            words: &unit.words,
            loaded: &loaded,
            symbol_names: &unit.symbol_names,
        };
        let mut session = VmSession {
            globals: std::mem::take(&mut globals),
            strings: std::mem::take(&mut strings),
            bridge: Some(&mut *core),
        };
        // CAiThread::Run：code==0 → run-by-name "main"，op_limit=0x493e0。
        let out = boot::run_named_in(&program, MAIN_FUNC_NAME, true, AI_OP_LIMIT, &mut session);
        let VmSession {
            globals, strings, ..
        } = session;
        // 恢复运行窗上下文。
        core.ai_mut().player(slot).cur_thread_idx = saved_idx;
        core.ai_mut().current_slot = saved_slot;
        self.vms.insert(
            slot,
            Attachment::Vm(Box::new(AiScriptVm {
                unit,
                loaded,
                globals,
                strings,
            })),
        );
        // 返回码原样落线程（处置 Pending）；结构化失败注记、不吞错。
        let thread = core
            .ai_mut()
            .player(slot)
            .threads
            .thread_mut(idx)
            .filter(|t| t.code == 0);
        if let Some(thread) = thread {
            self.record_exit(slot, idx, thread, &out);
        }
        true
    }

    /// 把 run-by-name 结果落线程：名查不中→返回码 5（派发 0）；VM 退出→
    /// `{code, dispatched}` 原样；结构化失败→注记、返回码不变。
    fn record_exit(
        &mut self,
        slot: i32,
        idx: usize,
        thread: &mut AiThread,
        out: &boot::RunOutcome,
    ) {
        match out {
            boot::RunOutcome::FuncNotFound { .. } => {
                thread.last_exit = Some(ThreadRunExit {
                    code: EXIT_FUNC_NOT_FOUND,
                    dispatched: 0,
                });
            }
            boot::RunOutcome::Ran {
                init_results,
                result,
            } => {
                for r in init_results {
                    if let Err(e) = r {
                        self.notes.push(DriveNote::VmError {
                            slot,
                            thread: idx,
                            phase: DrivePhase::Init,
                            error: e.clone(),
                        });
                    }
                }
                match result {
                    Ok(exit) => {
                        thread.last_exit = Some(ThreadRunExit {
                            code: exit.code,
                            dispatched: exit.dispatched,
                        });
                    }
                    Err(e) => self.notes.push(DriveNote::VmError {
                        slot,
                        thread: idx,
                        phase: DrivePhase::Main,
                        error: e.clone(),
                    }),
                }
            }
        }
        thread.runs += 1;
    }

    /// `0xd01bf` 线程定时事件的显式入口（`CAiThread::OnTimer@0x6f8924a0`；A12）：
    /// `[CAiPlayer+0x1d8] != 0`（含负值）→重排 `1.0s` 不执行；`== 0`→Run。
    ///
    /// **排程 Pending**：`ScheduleTimer@0x6f892360` 体未取证——重排只记注记，
    /// 不排定时；到点事件由宿主显式投递到本入口。放行时：未跑过的 `"main"` 线程
    /// 走首跑（同 [`Self::drive`]）；已跑过的线程重启（续跑体 `FUN_6f7f1970`）
    /// 未承载——记注记，不从函数头重跑。
    pub fn thread_timer(
        &mut self,
        core: &mut TickExecCore,
        slot: i32,
        thread_idx: usize,
    ) -> ThreadTimerAction {
        let action = entry::on_thread_timer(core, slot, thread_idx);
        match action {
            ThreadTimerAction::NoThread => ThreadTimerAction::NoThread,
            ThreadTimerAction::Reschedule(secs) => {
                self.notes.push(DriveNote::TimerReschedulePending {
                    slot,
                    thread: thread_idx,
                    secs,
                });
                ThreadTimerAction::Reschedule(secs)
            }
            ThreadTimerAction::Run => {
                let thread = core
                    .ai()
                    .player_if(slot)
                    .and_then(|p| p.threads.thread(thread_idx))
                    .map(|t| (t.code, t.runs));
                let mut ran = false;
                match thread {
                    Some((0, 0)) => {
                        if !self.vms.contains_key(&slot) {
                            self.attach(core, slot);
                        }
                        ran = self.first_run(core, slot, thread_idx);
                    }
                    Some((code, 0)) if code != 0 => {
                        if self.code_pending_noted.insert((slot, thread_idx)) {
                            self.notes.push(DriveNote::CodeRunPending {
                                slot,
                                thread: thread_idx,
                                code,
                            });
                        }
                    }
                    _ => {}
                }
                if !ran && matches!(thread, Some((0, n)) if n > 0) {
                    self.notes.push(DriveNote::TimerRestartPending {
                        slot,
                        thread: thread_idx,
                    });
                }
                ThreadTimerAction::Run
            }
        }
    }
}
