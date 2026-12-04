//! AI 线程驱动路径（E-0330 增补二 §3.1–3.7 消费；2026-12-04 AIDRIVE-CONT-W）。
//!
//! **本窗前态**：R82 只接通「装单元→独立 VM→`main` 首跑→返回码落线程」，返回码
//! 处置/排程/续跑/`code≠0` 线程/子线程全部留 Pending。本窗按 `docs/evidence/
//! e0330.md` 增补二 §3.1–3.7 与 `e0330-drive-{static,emu}.txt`（39/39＋79/79）
//! 把后段接上：
//!
//! **接的（证据闭合＋真字节向量覆盖）**
//! - **返回码分叉（§3.1／D01–D10）**：`CAiThread::Run@0x6f890960` 尾——`eax==2`
//!   →`ScheduleTimer(&1.0f@0x6fbb81d8)`；`eax==3`→`ScheduleTimer(&[thread+0x28])`；
//!   其余码（1/4/5/7）不重排。**两通道均不销毁线程、不清
//!   `[CAiPlayer+0x254+slot*0xc]`**（S1.5–S1.7 负证）。
//! - **定时投递（§3.2／T01–T07）**：`ScheduleTimer@0x6f892360`→`CAgentTimer`
//!   （`[CAiThread+0x44]`）→E-0231 族 1 一次性 `0xd01bf`；旧单作废
//!   `|=0x10000`；`dur<=0` 钳 `0x38d1b717`；`dur>120` 分块＋软余量。见
//!   [`super::timer`]。
//! - **唤醒门（§3.3／T05/T07）**：`OnTimer@0x6f8924a0` 世界活跃门
//!   （`[0x6fbe4238]∧[+0x3e0]!=0`）→事件号→暂停门 `[CAiPlayer+0x1d8]!=0`
//!   （**含负值**）→重排 `1.0s`；否则 `Run`。
//! - **`code==0` 线程（§3.4／R01–R05）**：`FUN_6f7e2f60(p2=run_init,
//!   p3=resume_if_pc, p4=op_limit)`——`p3!=0 && pc!=0` **续跑优先**（跳
//!   `<init>`、预算硬编码 300,000）；否则逐 `<init>`（各 300,000）后跑目标。
//! - **`code≠0` 线程（§3.4／F01–F05）**：`FUN_6f7e2fa0` 五参——
//!   **永不跑 `<init>`**；`p5==0 && pc!=0` 续跑；首跑压双帧。
//! - **嵌套 `StartThread`（§3.5／S01–S04）**：满 6 槽零副作用；首空槽派生
//!   独立子实例；`Init@0x6f891030` 同步直跑 `Run`；`[0x6fbf1854]`／`[+0x29c]`
//!   栈式保存/复原。
//! - **`EvalHeroSkill`（§3.5／H01–H04）**：见 [`AiThreadDrive::eval_hero_skill`]。
//!
//! **仍不接的（本窗范围外，逐项登记）**
//! - `0x6f8a1ac0→0x6f8953d0`（玩家延迟单位订单定时器）与线程定时器**解耦**
//!   （G3 负证／Q01–Q03）：不并入本路由，也不因线程定时做任何触碰。
//! - `EvalHeroSkill` 的上游英雄未用技能点循环（`0x6f88e230`）属英雄系统事件
//!   回调，世界层调用点沿留（U-AIC3）。
//! - 存档面（`[+0x254]` 六槽与 `CAgentTimer+0x14/+0x18`）无 save 载面（U-AIC2）。

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::jass::stream::{load_stream, LoadedStream, MAIN_FUNC_NAME};
use crate::jass::{
    EXIT_COMPLETED, EXIT_FUNC_NOT_FOUND, EXIT_OP_LIMIT, EXIT_SUSPEND, EXIT_SYNC_WAIT,
};
use crate::script_runtime::ai_natives::entry::{self, ThreadTimerAction};
use crate::script_runtime::boot::{self, CompiledProgram};
use crate::script_runtime::stream_vm::{
    SpawnedThreadExit, StringHeap, VarCell, VmError, VmResumeState, VmSession,
};
use crate::script_runtime::tick_exec::TickExecCore;

use super::player::{ThreadRunExit, PAUSE_RETRY_SECONDS};
use super::timer::{ThreadTimers, TimerExpiry};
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
    /// 目标函数（`"main"` 或 `code≠0` 线程的进入字）。
    Main,
}

/// 一次线程步进后的处置（`Run` 返回码分叉的落账面）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ThreadDisposition {
    /// 返 2：op 预算耗尽→排 `1.0s`（`0x6fbb81d8`）。
    OpLimitYield { secs: f32 },
    /// 返 3：`Sleep` 挂起→按 `[thread+0x28]` 排。
    Suspended { secs: f32 },
    /// 返 4：同步等待（保 pc 与帧、槽占用、不排程）。
    SyncWait,
    /// 其余码：线程空闲收尾（槽仍占用、不排程、保存位置清）。
    Idle { code: u32 },
    /// 本次为续跑（自保存位置起算）。
    Resumed { code: u32 },
}

/// `CAiThread::Run` 对 VM 返回码的处置（§3.1）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ReturnCodeDisposition {
    /// 返 2：op 预算耗尽→排 `1.0s`。
    OpLimitYield { secs: f32 },
    /// 返 3：`Sleep` 挂起→按 `[thread+0x28]` 排。
    Suspended { secs: f32 },
    /// 返 4：同步等待（槽保留、不排程）。
    SyncWait,
    /// 其余（1/5/6/7）：空闲收尾（槽保留、不排程）。
    Idle { code: u32 },
}

impl ReturnCodeDisposition {
    /// 返回码→处置（`code`＋线程 `[+0x28]` 睡眠时长）。
    pub fn of(code: u32, sleep_seconds: f32) -> Self {
        match code {
            EXIT_OP_LIMIT => ReturnCodeDisposition::OpLimitYield {
                secs: PAUSE_RETRY_SECONDS,
            },
            EXIT_SUSPEND => ReturnCodeDisposition::Suspended {
                secs: sleep_seconds,
            },
            EXIT_SYNC_WAIT => ReturnCodeDisposition::SyncWait,
            other => ReturnCodeDisposition::Idle { code: other },
        }
    }

    /// 需要重排的秒数（`None`＝不重排）。
    pub fn reschedule(&self) -> Option<f32> {
        match self {
            ReturnCodeDisposition::OpLimitYield { secs }
            | ReturnCodeDisposition::Suspended { secs } => Some(*secs),
            _ => None,
        }
    }

    /// 是否保留保存位置（`ret∈{2,3,4}`——`FUN_6f7e2fa0` 实测）。
    pub fn keeps_resume(&self) -> bool {
        matches!(
            self,
            ReturnCodeDisposition::OpLimitYield { .. }
                | ReturnCodeDisposition::Suspended { .. }
                | ReturnCodeDisposition::SyncWait
        )
    }
}

impl From<ReturnCodeDisposition> for ThreadDisposition {
    fn from(d: ReturnCodeDisposition) -> Self {
        match d {
            ReturnCodeDisposition::OpLimitYield { secs } => {
                ThreadDisposition::OpLimitYield { secs }
            }
            ReturnCodeDisposition::Suspended { secs } => ThreadDisposition::Suspended { secs },
            ReturnCodeDisposition::SyncWait => ThreadDisposition::SyncWait,
            ReturnCodeDisposition::Idle { code } => ThreadDisposition::Idle { code },
        }
    }
}

/// 驱动注记（结构化失败面／步进落账；审计读数，不入触发器 journal）。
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
    /// 线程执行一次后的处置落账（返回码→排程；**线程槽恒保留**）。
    ThreadStep {
        slot: i32,
        thread: usize,
        code: u32,
        disposition: ThreadDisposition,
    },
}

/// 驱动一步的读数。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DriveReport {
    /// 本次新装的三文件单元数。
    pub units_attached: u32,
    /// 本次执行的首跑数（`runs 0→1`）。
    pub first_runs: u32,
    /// 本次总运行次数（首跑＋续跑）。
    pub thread_runs: u32,
    /// 本次续跑数（自保存位置起算）。
    pub resumes: u32,
    /// 本次挂起数（返回码 3）。
    pub suspends: u32,
    /// 本次唤醒数（定时事件放行后真跑）。
    pub wakes: u32,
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

/// 一次运行窗的保存件（`[0x6fbf1854]`／`[CAiPlayer+0x29c]`／宿主席表）。
struct RunWindow {
    slot: i32,
    saved_slot: Option<i32>,
    saved_idx: i32,
    saved_literals: Vec<String>,
}

/// AI 线程驱动：宿主 run／帧泵返回后步进（调用点在
/// `script_runtime::tick_exec::TickExecDomain`）。
#[derive(Debug, Default)]
pub struct AiThreadDrive {
    source: Option<Box<dyn AiScriptUnitSource + Send + Sync>>,
    /// 玩家槽→已装单元（或已判失败）。
    vms: BTreeMap<i32, Attachment>,
    source_unavailable_noted: BTreeSet<i32>,
    notes: Vec<DriveNote>,
    /// 线程定时队列（`CAgentTimer` 的产品面）。
    pub timers: ThreadTimers,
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

    /// 驱动一步：为已启动脚本的玩家装单元，并把**未跑过**的线程（`runs==0`，
    /// 含 `main` 与 `StartThread` 登记但未被同步直跑的残留）各跑一次。
    ///
    /// 已挂起/已空闲的线程只等定时事件（[`Self::on_thread_timer`]）——本步不
    /// 主动续跑（引擎侧续跑只由 `0xd01bf` 触发）。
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
                let runs = core
                    .ai()
                    .player_if(slot)
                    .and_then(|p| p.threads.thread(idx))
                    .map(|t| t.runs);
                if runs == Some(0) {
                    self.run_thread(core, slot, idx, &mut report);
                }
            }
        }
        report
    }

    /// 线程跑一次（`CAiThread::Run@0x6f890960` 全链）。
    ///
    /// 两路入口：
    /// - `code==0` → `FUN_6f7e2f60`：`run_init`＝首跑且无保存位置；有保存位置
    ///   时续跑优先（跳 `<init>`、预算 300,000）。
    /// - `code!=0` → `FUN_6f7e2fa0`：**永不跑 `<init>`**；首跑压双帧；续跑用
    ///   保存位置。
    fn run_thread(
        &mut self,
        core: &mut TickExecCore,
        slot: i32,
        idx: usize,
        report: &mut DriveReport,
    ) {
        let Some((code, resume, runs)) = core
            .ai()
            .player_if(slot)
            .and_then(|p| p.threads.thread(idx))
            .map(|t| (t.code, t.resume.clone(), t.runs))
        else {
            return;
        };
        if !self.vms.contains_key(&slot) && !self.attach(core, slot) {
            return;
        }
        let vm = match self.vms.remove(&slot) {
            Some(Attachment::Vm(vm)) => *vm,
            other => {
                if let Some(a) = other {
                    self.vms.insert(slot, a);
                }
                return;
            }
        };
        let AiScriptVm {
            unit,
            loaded,
            mut globals,
            mut strings,
        } = vm;
        let window = Self::enter_window(core, slot, idx, &unit.symbol_names);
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
        // 首跑＝无保存位置；`run_init` 只对 `main` 首跑置真（R01/R02）。
        let resumed = resume.is_some();
        let run_init = code == 0 && !resumed && runs == 0;
        let (outcome, saved, inits) = if code == 0 {
            let (outcome, saved) = boot::run_named_with_state(
                &program,
                MAIN_FUNC_NAME,
                run_init,
                AI_OP_LIMIT,
                &mut session,
                resume.as_ref(),
            );
            let inits = match &outcome {
                boot::RunOutcome::Ran { init_results, .. } => init_results.len() as u32,
                _ => 0,
            };
            (outcome, saved, inits)
        } else {
            // `code≠0`：进入字直跑（`FUN_6f7e2fa0`；不跑 `<init>`）。
            let mut vm = crate::script_runtime::stream_vm::StreamVm::new(
                program.words,
                program.loaded,
                code as usize,
            )
            .with_symbols(&program.symbol_names)
            .with_session(&mut session);
            if let Some(state) = resume.as_ref() {
                vm.restore_state(state);
            } else {
                // 首跑压双帧（F01：边界帧＋调用帧）。
                vm.push_call_frame();
            }
            let result = vm.run(AI_OP_LIMIT);
            let saved = match &result {
                Ok(e) if ReturnCodeDisposition::of(e.code, 0.0).keeps_resume() => {
                    Some(vm.save_state())
                }
                _ => None,
            };
            (
                boot::RunOutcome::Ran {
                    init_results: Vec::new(),
                    result,
                },
                saved,
                0,
            )
        };
        let VmSession {
            globals, strings, ..
        } = session;
        Self::leave_window(core, window);
        self.vms.insert(
            slot,
            Attachment::Vm(Box::new(AiScriptVm {
                unit,
                loaded,
                globals,
                strings,
            })),
        );
        // 落账：返回码＋保存位置＋计数。
        let code_exit = self.record_exit(core, slot, idx, &outcome, saved, inits, resumed);
        report.thread_runs += 1;
        if resumed {
            report.resumes += 1;
        }
        if runs == 0 {
            report.first_runs += 1;
        }
        if code_exit == EXIT_SUSPEND {
            report.suspends += 1;
        }
        // 子线程（`StartThread`→`Init` 同步直跑）的返回码在运行窗外补处置。
        self.settle_child_exits(core, slot);
    }

    /// 运行窗入口：切 `[0x6fbf1854]`（当前 AI 槽）、`[CAiPlayer+0x29c]`（当前
    /// 线程槽）、桥内字面量串表。
    fn enter_window(
        core: &mut TickExecCore,
        slot: i32,
        idx: usize,
        literals: &[String],
    ) -> RunWindow {
        let saved_slot = core.ai().current_slot;
        let saved_idx = core.ai_mut().player(slot).cur_thread_idx;
        core.ai_mut().current_slot = Some(slot);
        core.ai_mut().player(slot).cur_thread_idx = idx as i32;
        let saved_literals = core.take_literal_strings();
        core.set_literal_strings(literals);
        RunWindow {
            slot,
            saved_slot,
            saved_idx,
            saved_literals,
        }
    }

    /// 运行窗出口：复原三者（引擎 `Run` 尾切回原值——含嵌套时的外层值）。
    fn leave_window(core: &mut TickExecCore, window: RunWindow) {
        let RunWindow {
            slot,
            saved_slot,
            saved_idx,
            saved_literals,
        } = window;
        core.set_literal_strings(&saved_literals);
        // `[+0x29c]` 恒复原到**本玩家**运行前的值（无外层窗时为 `-1`）。
        core.ai_mut().player(slot).cur_thread_idx = saved_idx;
        // `[0x6fbf1854]` 复原到外层值（无外层窗时为 `None`）。
        core.ai_mut().current_slot = saved_slot;
    }

    /// 把运行结果落线程：返回码／保存位置／计数／处置与排程。返回返回码。
    fn record_exit(
        &mut self,
        core: &mut TickExecCore,
        slot: i32,
        idx: usize,
        outcome: &boot::RunOutcome,
        saved: Option<VmResumeState>,
        inits: u32,
        resumed: bool,
    ) -> u32 {
        let code: u32;
        let mut dispatched = 0;
        match outcome {
            boot::RunOutcome::FuncNotFound { .. } => {
                // R03：名查不中返 5、零 `<init>`、零调用。
                code = EXIT_FUNC_NOT_FOUND;
                self.notes.push(DriveNote::VmError {
                    slot,
                    thread: idx,
                    phase: DrivePhase::Main,
                    error: VmError::UnknownFunction {
                        name: MAIN_FUNC_NAME.to_string(),
                    },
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
                        code = exit.code;
                        dispatched = exit.dispatched;
                    }
                    Err(e) => {
                        code = crate::jass::EXIT_ERROR;
                        self.notes.push(DriveNote::VmError {
                            slot,
                            thread: idx,
                            phase: DrivePhase::Main,
                            error: e.clone(),
                        });
                    }
                }
            }
        }
        self.settle(core, slot, idx, code, dispatched, saved, inits, resumed)
    }

    /// 落线程状态并按返回码排程（`Run` 尾：返 2 排 `1.0s`、返 3 按
    /// `[thread+0x28]`、其余不排；**槽恒占用**）。
    #[allow(clippy::too_many_arguments)]
    fn settle(
        &mut self,
        core: &mut TickExecCore,
        slot: i32,
        idx: usize,
        code: u32,
        dispatched: u32,
        saved: Option<VmResumeState>,
        inits: u32,
        resumed: bool,
    ) -> u32 {
        let disposition = {
            let Some(thread) = core
                .ai_mut()
                .player(slot)
                .threads
                .thread_mut(idx)
            else {
                return code;
            };
            thread.last_exit = Some(ThreadRunExit { code, dispatched });
            thread.runs += 1;
            thread.init_runs += inits;
            if resumed {
                thread.resumes += 1;
            }
            let disposition = ReturnCodeDisposition::of(code, thread.sleep_duration);
            thread.waiting = disposition.reschedule().is_some()
                || matches!(disposition, ReturnCodeDisposition::SyncWait);
            thread.sleep_remaining = disposition.reschedule().unwrap_or(0.0);
            thread.resume = if disposition.keeps_resume() {
                saved
            } else {
                None
            };
            disposition
        };
        // 排程（重排＝旧单作废后新排；不重排的码清掉残留挂单）。
        match disposition.reschedule() {
            Some(secs) => self.arm(core, slot, idx, secs),
            None => {
                self.timers.cancel(core, slot, idx);
            }
        }
        self.notes.push(DriveNote::ThreadStep {
            slot,
            thread: idx,
            code,
            disposition: if resumed {
                ThreadDisposition::Resumed { code }
            } else {
                disposition.into()
            },
        });
        code
    }

    /// 子线程（`StartThread`→`Init@0x6f891030` 同步直跑 `Run`）的返回码补处置：
    /// 引擎在 `Run` 内即排程，产品的子线程跑在 VM 嵌套里，故在运行窗外补齐
    /// （排程落当前时刻——嵌套期族时刻未推进，二者同值）。
    fn settle_child_exits(&mut self, core: &mut TickExecCore, slot: i32) {
        let exits = std::mem::take(&mut core.ai_spawn_exits);
        for (idx, exit) in exits {
            let SpawnedThreadExit {
                code: child_code,
                exit,
                resume,
            } = exit;
            let matches_slot = core
                .ai()
                .player_if(slot)
                .and_then(|p| p.threads.thread(idx))
                .is_some_and(|t| t.code == child_code);
            if !matches_slot {
                continue;
            }
            self.settle(core, slot, idx, exit, 0, resume, 0, false);
        }
    }

    /// 装单元；返回是否已装（未装时已落注记：供给面缺席一次／单元失败）。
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
}


impl AiThreadDrive {
    /// `0xd01bf` 定时事件到期处置（族 1 fire 分派面）：分块推进 → 末段 →
    /// 真 fire 才投线程。返回是否真的投递了一次线程事件。
    pub fn on_thread_timer_expiry(
        &mut self,
        core: &mut TickExecCore,
        seq: u32,
        due: f32,
    ) -> bool {
        let now = core.family_now_crate().max(due);
        match self.timers.on_expire(core, seq, now) {
            Some(TimerExpiry::Fire) => true,
            Some(TimerExpiry::Rearm { .. }) => false,
            None => false,
        }
    }

    /// `CAiThread::OnTimer@0x6f8924a0`（A12／§3.3）：世界活跃门 → 暂停门
    /// （`[CAiPlayer+0x1d8]!=0`，**含负值**）→重排 `1.0s`；否则 Run。
    ///
    /// 世界未活跃（`[0x6fbe4238]∧[+0x3e0]==0`）时零执行零重排（T07）。
    pub fn thread_timer(
        &mut self,
        core: &mut TickExecCore,
        slot: i32,
        thread_idx: usize,
    ) -> ThreadTimerAction {
        if !core.ai_world_active() {
            return ThreadTimerAction::NoThread;
        }
        let action = entry::on_thread_timer(core, slot, thread_idx);
        match action {
            ThreadTimerAction::NoThread => ThreadTimerAction::NoThread,
            ThreadTimerAction::Reschedule(secs) => {
                self.arm(core, slot, thread_idx, secs);
                ThreadTimerAction::Reschedule(secs)
            }
            ThreadTimerAction::Run => {
                let mut report = DriveReport::default();
                self.run_thread(core, slot, thread_idx, &mut report);
                ThreadTimerAction::Run
            }
        }
    }

    /// 排一次线程定时（`ScheduleTimer@0x6f892360`）。`secs` 的分块/钳位在
    /// [`ThreadTimers::schedule`] 内。
    fn arm(&mut self, core: &mut TickExecCore, slot: i32, idx: usize, secs: f32) {
        let now = core.family_now_crate();
        self.timers.schedule(core, slot, idx, now, secs);
    }

    /// `CAiPlayer::EvalHeroSkill@0x6f89db40 → CAiThread::EvalHeroSkill@0x6f892030`
    /// （§3.5／H01–H04 真字节）。
    ///
    /// 严格序：`threads[0]`（`+0x254`）空 → 返 `0`；`[+0x40]`
    /// `hero_levels_code` 空 → 返 `0`；否则切 `[0x6fbf1854]`（**不改
    /// `[+0x29c]`**）→`SetCurrentHero(hero)`→派生**临时子 VM**（
    /// `0x6f7e2f40`：独立 pc/槽/帧栈、共享父代码与全局）→`FUN_6f7e2fa0(&ret,
    /// 300000)`→销临时 VM（`0x6f7e3900`）→`SetCurrentHero(0)`→复原
    /// `[0x6fbf1854]`→返 `ret`。
    ///
    /// 上游（英雄未用技能点循环 `0x6f88e230`）属英雄系统事件回调——本窗只交付
    /// 产品入口与向量，世界层调用点沿留（U-AIC3）。
    pub fn eval_hero_skill(&mut self, core: &mut TickExecCore, slot: i32) -> Option<i32> {
        // H01/H02：两道空门返 0。
        let thread0 = core
            .ai()
            .player_if(slot)
            .and_then(|p| p.threads.thread(0))?;
        let _ = thread0;
        let hero_code = core.ai().player_if(slot)?.hero_levels_code;
        if hero_code == 0 {
            return Some(0);
        }
        // 临时子 VM 需已装单元。
        if !self.vms.contains_key(&slot) && !self.attach(core, slot) {
            return None;
        }
        let vm = match self.vms.remove(&slot) {
            Some(Attachment::Vm(vm)) => *vm,
            other => {
                if let Some(a) = other {
                    self.vms.insert(slot, a);
                }
                return None;
            }
        };
        let AiScriptVm {
            unit,
            loaded,
            mut globals,
            mut strings,
        } = vm;
        let saved_slot = core.ai().current_slot;
        let saved_hero = core.ai().player_if(slot).and_then(|p| p.cur_hero);
        core.ai_mut().current_slot = Some(slot);
        core.ai_mut().player(slot).cur_hero = Some(hero_code as i32);
        let saved_literals = core.take_literal_strings();
        core.set_literal_strings(&unit.symbol_names);
        let program = CompiledProgram {
            words: &unit.words,
            loaded: &loaded,
            symbol_names: &unit.symbol_names,
        };
        let ret = {
            let mut session = VmSession {
                globals: std::mem::take(&mut globals),
                strings: std::mem::take(&mut strings),
                bridge: Some(&mut *core),
            };
            let mut vm =
                crate::script_runtime::stream_vm::StreamVm::new(
                    program.words,
                    program.loaded,
                    hero_code as usize,
                )
                .with_symbols(&program.symbol_names)
                .with_session(&mut session);
            // `FUN_6f7e2fa0(&ret, 300000)`：永不 `<init>`、首跑双帧。
            vm.push_call_frame();
            let out = vm.run(AI_OP_LIMIT);
            let VmSession {
                globals: g,
                strings: s,
                ..
            } = session;
            globals = g;
            strings = s;
            out.ok().and_then(|e| e.return_value)
        };
        // 销临时 VM→`SetCurrentHero(0)`→复原 `[0x6fbf1854]`。
        core.ai_mut().player(slot).cur_hero = saved_hero;
        core.ai_mut().current_slot = saved_slot;
        core.set_literal_strings(&saved_literals);
        self.vms.insert(
            slot,
            Attachment::Vm(Box::new(AiScriptVm {
                unit,
                loaded,
                globals,
                strings,
            })),
        );
        ret
    }
}
