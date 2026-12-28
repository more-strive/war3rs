//! 停点选行（机械规则；每条规则有 ID，表内逐行回指）。
//!
//! 「停点」＝承载结构化失败／拒绝／未推进的观测条目，或由状态快照机械判出的
//! 「已登记、未推进」。增删规则只改本文件，不改落盘面。现行规则：
//!
//! | 源 | 规则 | 判据 |
//! |---|---|---|
//! | compiler | C-OUTER | `CompileOutput.unsupported`（编译期界外构造：整函数回滚不入流／全局初值界外／语句位界外——证据未闭合的结构化拒，不落 journal；`native 形参声明` 类＝声明式记录，只计数不入表） |
//! | boot | B-WORLD | `begin_world` 返 `Err(EntryStartError)`（世界启动编排短路；不落 journal） |
//! | boot | B-GATE | 记录流开跑站链（0x10／0x1b／0x1c）未全过（状态未达 PLAYING） |
//! | boot-init | T-INIT | config（`run_init=true`）先行重跑的〈init〉链逐函数结局：`Err(VmError)` 或出口码≠完成码（引擎形不设门、不落 journal——`RunOutcome::init_results`） |
//! | trigger-journal | T-ERR | `HostRun`/`ActionRun`/`ConditionRun`/`TimerHandlerRun`/`ForGroupMemberRun` 的 `outcome=Err(VmError)` |
//! | trigger-journal | T-EXIT | 同上五 kind 的 `outcome=Ok(exit)` 且出口码≠完成码 1（2 op 预算耗尽／5 名查不中／6 运行期错误／7 除零） |
//! | trigger-journal | T-NOTFOUND | `HostRun{ran:false}`（引擎返回码 5） |
//! | trigger-journal | T-REJ | `RegistrationRejected{native,va}` |
//! | trigger-journal | T-PATROL | `Family4PatrolRejected{family,error}`（族4 巡检转录核结构化拒） |
//! | trigger-journal | T-EVAL | `Dispatched{outcome:EvalBlocked{..}}` |
//! | tick-journal | K-DEPLETED | `BufferDepleted`（补给枯竭＝实际冻结通路） |
//! | tick-journal | K-GATE | `GateClosed{..}` |
//! | tick-journal | K-TIMERGATE | `TimerDomainTap{gate_open:false}`（定时器管理器域门关＝四族 fire 不发生） |
//! | tick-journal | K-CONFLICT | `StateMirrorConflict{..}` |
//! | tick-journal | K-OBSERVER | `ObserverDispatch`：`proceed==false` 或站体已调未受理 |
//! | tick-journal | K-SAVEARM | `ObserverSaveArm{proceed:false}` |
//! | ai-drive | D-NOTE | AI 线程驱动注记全部六变体：`ScriptSourceUnavailable`（宿主未装三文件单元供给面——线程不执行）／`UnitFailed`／`VmError`／`CodeRunPending`／`TimerReschedulePending`／`TimerRestartPending`（后三＝返回码处置、`ScheduleTimer@0x6f892360`、续跑体未取证的显式 Pending） |
//! | chain-pump | P-PUMPERR | `chain_pump_errors()>0`（补给钩内命令泵错误计数；不落 journal） |
//! | chain-routes | R-ROUTE | `Unsupported`／`ParseError`／`JoinParamsMissing`／`SlotError`／三站 `accepted==false` |
//! | chain-events | E-EVENT | 记录流分发事件 `ChainEventOutcome::Unsupported`／`ParseError`（`Station(_)`＝例程） |
//! | input-stamps | I-STAMP | 带戳输入 `OutboundRejected`／`SessionRejected`（其余处置＝例程） |
//! | unit-orders | U-INTAKE | `Intake{outcome:!Accepted}` |
//! | unit-orders | U-CANTPATH | `CantPath{..}` |
//! | unit-orders | U-ZEROSPEED | `ZeroSpeedHeld{..}` |
//! | unit-orders | U-GAVEUP | `TargetCorrected{gave_up:true}` |
//! | ai-state | A-UNDRIVEN | 状态快照：末态已置 script_compiled、逐帧采样全程全部线程 `ops_used==0` |
//! | corpus | C-NOLAUNCH | 语料闭包：生效三文件内 `MeleeStartingAI` 零调用位（AI 线未启动；melee 图不出行——调用位在地图脚本） |
//!
//! `family`＝任务书五类（native／命令／Pending／Unsupported／结构化拒），按规则与
//! `VmError` 变体机械给：
//! - native＝名不可调（`NativeUnknown`/`NativeBridgeMissing`/`UnknownFunction`/T-NOTFOUND/出口码 5）；
//! - Unsupported＝`UnsupportedOp`／C-OUTER／E-EVENT 的 `Unsupported`；
//! - 结构化拒＝`NativeUnsupported`／T-REJ／T-PATROL／T-EVAL／K-CONFLICT／K-OBSERVER／K-SAVEARM／
//!   R-ROUTE／E-EVENT 的 `ParseError`／I-STAMP／`OrderIntake::Rejected(码)`／出口码 6、7／B-*；
//! - Pending＝A-UNDRIVEN／C-NOLAUNCH／K-DEPLETED／K-GATE／K-TIMERGATE／U-ZEROSPEED／
//!   `OwnerSupportUnclosed`（未闭臂「登记不实现」）／出口码 2；
//! - 命令＝unit-orders 源的其余行（按订单号／单位计的命令面停点）。
//!
//! **闭环**：各 journal 的选行 match 对产品枚举逐变体穷尽、不用通配（`TriggerJournalOp`／
//! `DispatchOutcome`／`JournalOp`／`MotionChainRow`／`OrderIntake`／`ChainRouteOutcome`／
//! `ChainEventOutcome`／`StampDisposition`）——产品新增或改名变体时本文件编译红，必须先
//! 定性（加规则或列为例程），停点不会静默漏出表。例程＝引擎正常结局或纯读数（登记／
//! 计数／发事件／例程 tick），不是产品缺口。journal 之外的停点源（编译期界外清单／
//! 引导站／〈init〉链结局／命令泵错误计数）由 [`super::lane`]／[`super::run`] 显式送入。
//!
//! 另有「读数异常」面（[`anomaly`]；**非停点**，登记用）：journal 实数字段位型＝小整数。

use war3::game_input::queue::{StampDisposition, StampedAuditRow};
use war3::jass::{
    EXIT_COMPLETED, EXIT_DIV_BY_ZERO, EXIT_ERROR, EXIT_FUNC_NOT_FOUND, EXIT_OP_LIMIT,
};
use war3::netcmd::chain::{ChainEvent, ChainEventOutcome};
use war3::script_runtime::stream_vm::{VmError, VmExit};
use war3::script_runtime::tick_exec::TriggerJournalOp;
use war3::script_runtime::trigger_events::DispatchOutcome;
use war3::tick_runtime::JournalOp;
use war3::world_entry::ChainRouteOutcome;
use war3::world_runtime::ai::drive::{DriveNote, ThreadDisposition};
use war3::world_runtime::ai::{AiPlayerState, AI_THREAD_SLOTS};
use war3::world_runtime::motion_chain::MotionChainRow;
use war3::world_runtime::unit_orders::OrderIntake;

use super::dump::{hex_opt, F_COMPILE, F_CONFIG, F_GATE, F_WORLD};

/// 编译期界外构造清单（`CompileOutput.unsupported`）。
pub const COMPILE: &'static str = "compiler";
/// 引导站（世界启动编排／开跑站链）。
pub const BOOT: &'static str = "boot";
/// config 先行重跑的〈init〉链逐函数结局。
pub const BOOT_INIT: &'static str = "boot-init";
pub const TRIGGER: &'static str = "trigger-journal";
pub const TICK: &'static str = "tick-journal";
pub const ROUTES: &'static str = "chain-routes";
/// 记录流分发事件 journal（`CommandRecordChain::event_journal`）。
pub const EVENTS: &'static str = "chain-events";
/// 带戳输入 journal（`InputCommandBus::stamp_journal`）。
pub const STAMPS: &'static str = "input-stamps";
pub const UNIT_ORDERS: &'static str = "unit-orders";
/// 补给钩内命令泵错误计数。
pub const PUMP: &'static str = "chain-pump";
pub const AI_STATE: &'static str = "ai-state";
/// AI 线程驱动注记（`AiThreadDrive::notes`——结构化 Pending／失败面的审计读数，不入
/// 触发器 journal；`cd3edf96` AI-DRIVE-W 起）。每条都是停点。
pub const AI_DRIVE: &'static str = "ai-drive";
/// 语料闭包事实（`stopmap::corpus` 机械计数；非 journal）。
pub const CORPUS: &'static str = "corpus";

/// VM 出口码＝解释器返回码域（`war3::jass` 重导出 `jass::stream`：FUN_6f7f1a20 实测）：
/// 1 完成／2 op 预算耗尽／5 名查不中／6 运行期错误（符号解析失败／exitwhen 检查失败／
/// 未初始化变量读等）／7 除零。

/// 一条读数异常（源条目 1:1；非停点）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Anomaly {
    pub seq: u64,
    pub frame: i32,
    /// 字段名（如 `GroupEnumCollected.radius`）。
    pub field: &'static str,
    /// 被按位型当实数读的整数。
    pub int_bits: u32,
    pub detail: String,
}

/// 一条停点出现（源条目 1:1；汇总见 [`aggregate`]）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StopRow {
    pub source: &'static str,
    pub rule: &'static str,
    /// 源内序号（journal＝seq；unit-orders／routes／events／stamps／boot-init／
    /// compiler＝下标；ai-state＝玩家槽；boot／chain-pump／corpus＝0）。
    pub seq: u64,
    pub frame: i32,
    pub ts_ms: i32,
    pub family: &'static str,
    pub name: String,
    pub anchor: String,
    pub reason: String,
    /// 玩家槽（journal 载有单位句柄／玩家槽处才填；否则空＝不可得）。
    pub player: String,
    /// journal 包裹层＋进入字函数名（VM 无调用栈设施——`VmError` 不带实参／pc／
    /// 调用者帧，`stream_vm.rs` `VmError` 各变体）。
    pub context: String,
    /// 源条目 `Debug` 原文。
    pub detail: String,
}

/// 源条目序（帧号→源→seq）；引导阶段负帧号自然排前。
pub fn order_key(r: &StopRow) -> (i32, u8, u64) {
    let rank = match r.source {
        COMPILE => 0,
        BOOT => 1,
        BOOT_INIT => 2,
        CORPUS => 3,
        TRIGGER => 4,
        PUMP => 5,
        UNIT_ORDERS => 6,
        ROUTES => 7,
        EVENTS => 8,
        STAMPS => 9,
        TICK => 10,
        AI_DRIVE => 11,
        AI_STATE => 12,
        _ => 13,
    };
    (r.frame, rank, r.seq)
}

/// 入口名解析（编译产物 symref 侧表）与单位句柄→玩家槽。
pub struct Names<'a> {
    pub entry_name: &'a dyn Fn(u32) -> Option<String>,
    pub unit_owner: &'a dyn Fn(i32) -> Option<i32>,
}

fn entry(ctx: &Names<'_>, e: u32) -> String {
    (ctx.entry_name)(e).unwrap_or_else(|| format!("?{e}"))
}

/// `VmError` → (family, name, anchor, reason)。`reason`＝产品 `what` 原文；无
/// `what` 的变体记变体名。
pub fn vm_error_parts(e: &VmError) -> (&'static str, String, String, String) {
    match e {
        VmError::UnsupportedOp { op, anchor, what } => (
            "Unsupported",
            format!("op:0x{op:02x}"),
            hex_opt(*anchor),
            what.to_string(),
        ),
        VmError::UnresolvedSymbol { op, symref } => (
            "native",
            format!("symref:{symref}"),
            String::new(),
            format!("UnresolvedSymbol(op:0x{op:02x})"),
        ),
        VmError::NativeUnknown { name } => (
            "native",
            name.clone(),
            String::new(),
            "NativeUnknown".into(),
        ),
        VmError::NativeUnsupported { name, what, anchor } => {
            ("结构化拒", name.clone(), hex_opt(*anchor), what.to_string())
        }
        VmError::NativeBridgeMissing { name } => (
            "native",
            name.clone(),
            String::new(),
            "NativeBridgeMissing".into(),
        ),
        VmError::UnknownFunction { name } => (
            "native",
            name.clone(),
            String::new(),
            "UnknownFunction".into(),
        ),
        VmError::JumpTargetMissing { slot } => (
            "Unsupported",
            format!("slot:{slot}"),
            String::new(),
            "JumpTargetMissing".into(),
        ),
        VmError::EndInStream { word } => (
            "Unsupported",
            format!("word:{word}"),
            String::new(),
            "EndInStream".into(),
        ),
        VmError::Truncated { word } => (
            "Unsupported",
            format!("word:{word}"),
            String::new(),
            "Truncated".into(),
        ),
    }
}

/// VM 运行结局 → 停点的 (规则, family, name, anchor, reason)。`Err`＝产品结构化失败
/// （[`vm_error_parts`]，规则＝`rule_err`）；`Ok(exit)` 且出口码≠完成码＝运行期停（规则＝
/// `rule_exit`）：2 op 预算耗尽（Pending——产品侧执行上限，引擎无此限）／5 名查不中
/// （native）／6 运行期错误、7 除零（结构化拒）／其余码（Unsupported）。完成码 1＝`None`。
pub fn vm_outcome_parts(
    outcome: &Result<VmExit, VmError>,
    rule_err: &'static str,
    rule_exit: &'static str,
) -> Option<(&'static str, &'static str, String, String, String)> {
    match outcome {
        Err(e) => {
            let (family, name, anchor, reason) = vm_error_parts(e);
            Some((rule_err, family, name, anchor, reason))
        }
        Ok(exit) if exit.code != EXIT_COMPLETED => {
            let code = exit.code;
            let (family, what) = match code {
                EXIT_OP_LIMIT => ("Pending", "op 预算耗尽"),
                EXIT_FUNC_NOT_FOUND => ("native", "名查不中"),
                EXIT_ERROR => (
                    "结构化拒",
                    "运行期错误（符号解析失败／exitwhen 检查失败／未初始化变量读等）",
                ),
                EXIT_DIV_BY_ZERO => ("结构化拒", "除零"),
                _ => ("Unsupported", "未登记出口码"),
            };
            Some((
                rule_exit,
                family,
                format!("exit:{code}"),
                String::new(),
                format!(
                    "{what}（出口码 {code}≠完成码 1；已派发 {} 条）",
                    exit.dispatched
                ),
            ))
        }
        Ok(_) => None,
    }
}

fn outcome_row(
    source: &'static str,
    outcome: &Result<VmExit, VmError>,
    rule_err: &'static str,
    rule_exit: &'static str,
    seq: u64,
    frame: i32,
    ts_ms: i32,
    player: &str,
    context: String,
    detail: String,
) -> Option<StopRow> {
    let (rule, family, name, anchor, reason) = vm_outcome_parts(outcome, rule_err, rule_exit)?;
    Some(StopRow {
        source,
        rule,
        seq,
        frame,
        ts_ms: ts_ms,
        family,
        name,
        anchor,
        reason,
        player: player.to_string(),
        context,
        detail,
    })
}

/// 触发器事件 journal 单条→停点行（非停点＝`None`）。
pub fn trigger(
    seq: u32,
    frame: i32,
    ts_ms: i32,
    op: &TriggerJournalOp,
    names: &Names<'_>,
) -> Option<StopRow> {
    let detail = format!("{op:?}");
    let (seq, ts) = (u64::from(seq), ts_ms);
    match op {
        TriggerJournalOp::HostRun { name, ran, outcome } => {
            if !*ran {
                return Some(StopRow {
                    source: TRIGGER,
                    rule: "T-NOTFOUND",
                    seq,
                    frame,
                    ts_ms: ts,
                    family: "native",
                    name: name.clone(),
                    anchor: String::new(),
                    reason: "ran=false（引擎返回码 5：名不在编译登记表）".into(),
                    player: String::new(),
                    context: format!("HostRun:{name}"),
                    detail,
                });
            }
            outcome.as_ref().and_then(|o| {
                outcome_row(
                    TRIGGER,
                    o,
                    "T-ERR",
                    "T-EXIT",
                    seq,
                    frame,
                    ts,
                    "",
                    format!("HostRun:{name}"),
                    detail.clone(),
                )
            })
        }
        TriggerJournalOp::ActionRun { entry: e, outcome } => outcome_row(
            TRIGGER,
            outcome,
            "T-ERR",
            "T-EXIT",
            seq,
            frame,
            ts,
            "",
            format!("ActionRun:entry={}:{}", e, entry(names, *e)),
            detail,
        ),
        // 条件叶逐条调码行（E-0211 增补Z：域层 fire 路径）——条件函数自身失败／未完成
        // 即停点（叶按「状态码≠1」计 0 后动作不放行，停点不抹）。
        TriggerJournalOp::ConditionRun {
            trigger,
            entry: e,
            outcome,
        } => outcome_row(
            TRIGGER,
            outcome,
            "T-ERR",
            "T-EXIT",
            seq,
            frame,
            ts,
            "",
            format!(
                "ConditionRun:trigger={trigger}:entry={}:{}",
                e,
                entry(names, *e)
            ),
            detail,
        ),
        TriggerJournalOp::TimerHandlerRun {
            handle,
            entry: e,
            outcome,
        } => outcome_row(
            TRIGGER,
            outcome,
            "T-ERR",
            "T-EXIT",
            seq,
            frame,
            ts,
            "",
            format!(
                "TimerHandlerRun:timer={handle}:entry={}:{}",
                e,
                entry(names, *e)
            ),
            detail,
        ),
        TriggerJournalOp::ForGroupMemberRun {
            group,
            entry: e,
            member,
            outcome,
        } => outcome_row(
            TRIGGER,
            outcome,
            "T-ERR",
            "T-EXIT",
            seq,
            frame,
            ts,
            &(names.unit_owner)(*member)
                .map(|p| p.to_string())
                .unwrap_or_default(),
            format!(
                "ForGroupMemberRun:group={group}:member={member}:entry={}:{}",
                e,
                entry(names, *e)
            ),
            detail,
        ),
        TriggerJournalOp::Family4PatrolRejected { family, error } => Some(StopRow {
            source: TRIGGER,
            rule: "T-PATROL",
            seq,
            frame,
            ts_ms: ts,
            family: "结构化拒",
            name: "族4巡检".into(),
            anchor: String::new(),
            reason: format!("族4巡检转录核结构化拒（family={family}）：{error:?}"),
            player: String::new(),
            context: "Family4PatrolRejected".into(),
            detail,
        }),
        TriggerJournalOp::RegistrationRejected { native, va } => Some(StopRow {
            source: TRIGGER,
            rule: "T-REJ",
            seq,
            frame,
            ts_ms: ts,
            family: "结构化拒",
            name: (*native).to_string(),
            anchor: hex_opt(*va),
            reason: "注册族结构化拒（①型门／③值域门）".into(),
            player: String::new(),
            context: "RegistrationRejected".into(),
            detail,
        }),
        TriggerJournalOp::Dispatched {
            trigger,
            key,
            outcome,
        } => match outcome {
            // 真评估结构化停（P② boolexpr 求值体未取）。
            DispatchOutcome::EvalBlocked { what, anchor } => Some(StopRow {
                source: TRIGGER,
                rule: "T-EVAL",
                seq,
                frame,
                ts_ms: ts,
                family: "结构化拒",
                name: format!("trigger:{trigger}"),
                anchor: hex_opt(*anchor),
                reason: what.to_string(),
                player: String::new(),
                context: format!("Dispatched:key=0x{key:x}"),
                detail,
            }),
            // 分发站其余结局＝引擎门，非产品缺口：解析不到／未使能／待决计数递减／
            // 源有效性门挡／点火完成。
            DispatchOutcome::TriggerNotResolved
            | DispatchOutcome::Disabled
            | DispatchOutcome::PendingDecrement { .. }
            | DispatchOutcome::SourceInvalid
            | DispatchOutcome::Fired(_) => None,
        },
        // ── 例程（登记／计数／发事件／枚举读数：引擎正常结局或纯读数，非停点）。
        // 逐变体列全、不用通配：产品新增变体即编译红，停点不会静默漏出表。
        TriggerJournalOp::Registered { .. }
        | TriggerJournalOp::PlayerStateWritten { .. }
        | TriggerJournalOp::GameStateWritten { .. }
        | TriggerJournalOp::FamilyDispatch { .. }
        | TriggerJournalOp::Family4Patrol { .. }
        | TriggerJournalOp::PurchaseRequested { .. }
        | TriggerJournalOp::SellUnitEmitted { .. }
        | TriggerJournalOp::SellUnitFireCore { .. }
        | TriggerJournalOp::Family1Armed { .. }
        | TriggerJournalOp::Tick { .. }
        | TriggerJournalOp::TimerFire { .. }
        | TriggerJournalOp::ReentrantDrain { .. }
        | TriggerJournalOp::GroupEnumCollected { .. }
        | TriggerJournalOp::ForGroupPlanned { .. }
        | TriggerJournalOp::DeathEmitted { .. }
        | TriggerJournalOp::DeathFireCore { .. }
        | TriggerJournalOp::RegionEmitted { .. }
        | TriggerJournalOp::RegionFireCore { .. }
        | TriggerJournalOp::PlayerResultEmitted { .. }
        | TriggerJournalOp::PlayerResultFireCore { .. }
        | TriggerJournalOp::PlayerResultCleared { .. }
        | TriggerJournalOp::ItemEmitted { .. }
        | TriggerJournalOp::ItemFireCore { .. } => None,
    }
}

/// 世界钟 journal 单条→停点行（非停点＝`None`）。
pub fn tick(seq: u32, frame: i32, ts_ms: i32, op: &JournalOp) -> Option<StopRow> {
    let detail = format!("{op:?}");
    let (seq, ts) = (u64::from(seq), ts_ms);
    let stop = |rule, family, name: &'static str, reason: String| StopRow {
        source: TICK,
        rule,
        seq,
        frame,
        ts_ms: ts,
        family,
        name: name.to_string(),
        anchor: String::new(),
        reason,
        player: String::new(),
        context: "tick-journal".into(),
        detail: detail.clone(),
    };
    match op {
        JournalOp::BufferDepleted => Some(stop(
            "K-DEPLETED",
            "Pending",
            "命令缓冲补给",
            "记录链无记录可补＝实际冻结通路".into(),
        )),
        JournalOp::GateClosed { state } => Some(stop(
            "K-GATE",
            "Pending",
            "走时门",
            format!("state<{state} 本帧时钟早退"),
        )),
        JournalOp::TimerDomainTap { gate_open: false } => Some(stop(
            "K-TIMERGATE",
            "Pending",
            "定时器管理器域门",
            "GameTick 下游定时器域门关——四族 fire 体不发生".into(),
        )),
        JournalOp::TimerDomainTap { gate_open: true } => None,
        JournalOp::StateMirrorConflict { clock, record } => Some(stop(
            "K-CONFLICT",
            "结构化拒",
            "回落状态机",
            format!("clock:{clock} record:{record}"),
        )),
        JournalOp::ObserverDispatch {
            subcode,
            sender,
            proceed,
            station_called,
            station_accepted,
            judgment,
            ..
        } => {
            if !*proceed || (*station_called && !*station_accepted) {
                Some(stop(
                    "K-OBSERVER",
                    "结构化拒",
                    "观察者分发体",
                    format!(
                        "subcode:{subcode} sender:{sender} judgment:{judgment} proceed:{proceed} station_called:{station_called} station_accepted:{station_accepted}"
                    ),
                ))
            } else {
                None
            }
        }
        JournalOp::ObserverSaveArm {
            sender,
            proceed: false,
            save_pause_ret,
            ..
        } => Some(stop(
            "K-SAVEARM",
            "结构化拒",
            "Save 观察者臂",
            format!("sender:{sender} save_pause_ret:{save_pause_ret}"),
        )),
        JournalOp::ObserverSaveArm { proceed: true, .. } => None,
        // ── 例程（走时驱动／登记／例程 tick／纯读数，非停点）。逐变体列全、不用通配：
        // 产品新增变体即编译红，停点不会静默漏出表。
        JournalOp::DriveIn { .. }
        | JournalOp::Station { .. }
        | JournalOp::PauseFlagFlip { .. }
        | JournalOp::BufferTopUp { .. }
        | JournalOp::EventDispatched { .. }
        | JournalOp::CommandPumpFrame { .. }
        | JournalOp::StateWriteTurnTail { .. }
        | JournalOp::HudRefresh { .. }
        | JournalOp::ScriptHookRegistered { .. }
        | JournalOp::HandlersRegistered { .. }
        | JournalOp::HandlersUnregistered { .. }
        | JournalOp::HandlerChain { .. }
        | JournalOp::IdleDownstream { .. }
        | JournalOp::AsyncDownstream { .. }
        | JournalOp::ScriptTick { .. }
        | JournalOp::TimerFired { .. }
        | JournalOp::SaveCompleteStation { .. } => None,
    }
}

/// 记录流站路由单条→停点行（非停点＝`None`）。
pub fn route(
    idx: usize,
    frame: i32,
    ts_ms: i32,
    r: &war3::world_entry::ChainRoute,
) -> Option<StopRow> {
    // 结局逐变体列全、不用通配：产品新增结局即编译红。
    let reason = match r.outcome {
        ChainRouteOutcome::Unsupported => "站体未建模（结构化 Unsupported）".to_string(),
        ChainRouteOutcome::ParseError { len } => format!("载荷 {len} 字节（kind 缺席）"),
        ChainRouteOutcome::JoinParamsMissing => "join 参数接缝缺席".to_string(),
        ChainRouteOutcome::Join {
            full,
            accepted: false,
        } => {
            format!("join 站未受理（full:{full}）")
        }
        ChainRouteOutcome::State3 {
            accepted: false, ..
        } => "状态 3 站未受理".to_string(),
        ChainRouteOutcome::Playing {
            accepted: false, ..
        } => "开跑站未受理".to_string(),
        ChainRouteOutcome::SlotError => "槽位不在表内（站体选址失败）".to_string(),
        // 三站受理＝例程。
        ChainRouteOutcome::Join { accepted: true, .. }
        | ChainRouteOutcome::State3 { accepted: true, .. }
        | ChainRouteOutcome::Playing { accepted: true, .. } => return None,
    };
    Some(StopRow {
        source: ROUTES,
        rule: "R-ROUTE",
        seq: idx as u64,
        frame,
        ts_ms,
        family: "命令",
        name: format!(
            "frame:0x{:02x} class:{} kind:{}",
            r.frame,
            r.class.unwrap_or("-"),
            r.kind
                .map(|k| format!("0x{k:x}"))
                .unwrap_or_else(|| "-".into())
        ),
        anchor: String::new(),
        reason,
        player: String::new(),
        context: format!(
            "slot:{} state:{}->{}",
            r.slot, r.state_before, r.state_after
        ),
        detail: format!("{r:?}"),
    })
}

/// 记录流分发事件 journal 单条→停点行（非停点＝`None`）。`Station(_)`＝例程（站请求，
/// 帧尾路由另落 `chain_routes`，其拒面由 [`route`] 收）。
pub fn event(idx: usize, frame: i32, ts_ms: i32, ev: &ChainEvent) -> Option<StopRow> {
    let hex = |k: Option<u32>| k.map(|k| format!("0x{k:x}")).unwrap_or_else(|| "-".into());
    // 结局逐变体列全、不用通配：产品新增结局即编译红。
    let (family, reason) = match ev.outcome {
        ChainEventOutcome::Station(_) => return None,
        ChainEventOutcome::Unsupported => (
            "Unsupported",
            "站体未建模（在库仅跳表地址）——结构化 Unsupported".to_string(),
        ),
        ChainEventOutcome::ParseError { len } => (
            "结构化拒",
            format!("载荷不足 4 字节（{len}）＝kind 缺席（解析失败站 FUN_6f310e40，不回调）"),
        ),
    };
    Some(StopRow {
        source: EVENTS,
        rule: "E-EVENT",
        seq: idx as u64,
        frame,
        ts_ms,
        family,
        name: format!(
            "frame:0x{:02x} class:{} key:{}",
            ev.frame,
            ev.class.unwrap_or("-"),
            hex(ev.event_key)
        ),
        anchor: String::new(),
        reason,
        player: String::new(),
        context: format!(
            "chain-events slot:{} pump_slot:{} kind:{}",
            ev.record_slot,
            ev.pump_slot,
            hex(ev.kind)
        ),
        detail: format!("{ev:?}"),
    })
}

/// 带戳输入 journal 单条→停点行（非停点＝`None`）。`PanFrozen`（平移冻结三门链）等
/// 其余处置＝引擎正常结局，非产品缺口。
pub fn stamp(idx: usize, frame: i32, ts_ms: i32, row: &StampedAuditRow) -> Option<StopRow> {
    // 处置逐变体列全、不用通配：产品新增处置即编译红。
    let reason = match row.disposition {
        StampDisposition::CommandOutbound { .. }
        | StampDisposition::PanQueued
        | StampDisposition::PanFrozen
        | StampDisposition::Noted
        | StampDisposition::FocusEffects { .. } => return None,
        StampDisposition::OutboundRejected => "出站发送门拒".to_string(),
        StampDisposition::SessionRejected => "会话 submit 拒".to_string(),
    };
    Some(StopRow {
        source: STAMPS,
        rule: "I-STAMP",
        seq: idx as u64,
        frame,
        ts_ms,
        family: "结构化拒",
        name: format!("stamp:{}", row.seq),
        anchor: String::new(),
        reason,
        player: String::new(),
        context: format!(
            "input-stamps ts_ms:{} origin:{:?} class:{:?}",
            row.ts_ms, row.origin, row.class
        ),
        detail: format!("{row:?}"),
    })
}

/// 单位命令 journal 单条→停点行（非停点＝`None`）。`owner_of_entity`＝unit 实体号→
/// 玩家槽（journal 只载实体号；玩家列由此回填，查无＝留空并在 `context` 记实体号）。
pub fn unit_order(
    idx: usize,
    frame: i32,
    ts_ms: i32,
    row: &MotionChainRow,
    owner_of_entity: &dyn Fn(u32) -> Option<i32>,
) -> Option<StopRow> {
    let detail = format!("{row:?}");
    let (rule, family, name, reason, unit) = match row {
        MotionChainRow::Intake {
            unit,
            order_id,
            outcome,
            ..
        } => match outcome {
            // 接单结局逐变体列全、不用通配：产品新增结局即编译红。
            OrderIntake::Rejected(code) => (
                "U-INTAKE",
                "结构化拒",
                format!("order:0x{order_id:x}"),
                format!("OrderIntake::Rejected(0x{code:x})"),
                *unit,
            ),
            OrderIntake::OwnerSupportUnclosed => (
                "U-INTAKE",
                "Pending",
                format!("order:0x{order_id:x}"),
                "OrderIntake::OwnerSupportUnclosed（owner 支校验体未逐句，登记不实现）".into(),
                *unit,
            ),
            OrderIntake::Accepted => return None,
        },
        MotionChainRow::CantPath { unit, .. } => (
            "U-CANTPATH",
            "命令",
            "CantPath".into(),
            "不可达放弃".into(),
            *unit,
        ),
        MotionChainRow::ZeroSpeedHeld { unit, order_id, .. } => (
            "U-ZEROSPEED",
            "Pending",
            format!("order:0x{order_id:x}"),
            "零/负速保持（不施加不位移）".into(),
            *unit,
        ),
        MotionChainRow::TargetCorrected {
            unit,
            gave_up: true,
            ..
        } => (
            "U-GAVEUP",
            "命令",
            "TargetCorrected".into(),
            "目标修正放弃".into(),
            *unit,
        ),
        // 目标修正成功＋其余例程（装载施加／到期批处理／运动事件／到站／复位／移除／
        // 泵读数，非停点）。逐变体列全、不用通配：产品新增变体即编译红。
        MotionChainRow::TargetCorrected { gave_up: false, .. }
        | MotionChainRow::LoaderApplied { .. }
        | MotionChainRow::DueFired { .. }
        | MotionChainRow::DueTargetPrestep { .. }
        | MotionChainRow::DueSchedDetachNotify { .. }
        | MotionChainRow::SuppressedOld { .. }
        | MotionChainRow::MotionEventEmitted { .. }
        | MotionChainRow::ArrivalDetached { .. }
        | MotionChainRow::ResetStation { .. }
        | MotionChainRow::UnitRemoved { .. }
        | MotionChainRow::PauseGateSet { .. }
        | MotionChainRow::Pump(..) => return None,
    };
    Some(StopRow {
        source: UNIT_ORDERS,
        rule,
        seq: idx as u64,
        frame,
        ts_ms,
        family,
        name,
        anchor: String::new(),
        reason,
        player: owner_of_entity(unit)
            .map(|p| p.to_string())
            .unwrap_or_default(),
        context: format!("unit-orders unit:entity={unit}"),
        detail,
    })
}

// ===== journal 之外的停点源（入口显式送入；均无 journal 条目承载） =====
/// AI 线程驱动注记单条→停点行（`idx`＝`AiThreadDrive::notes` 下标；每条都是停点）。
pub fn drive_note(idx: usize, frame: i32, ts_ms: i32, note: &DriveNote) -> StopRow {
    // 变体逐个列全、不用通配：产品新增注记变体即编译红。
    let (family, name, anchor, reason, slot) = match note {
        DriveNote::ScriptSourceUnavailable { slot } => (
            "Pending",
            "AiScriptUnitSource".into(),
            String::new(),
            "启动请求在册但宿主未装三文件单元供给面——线程不执行（每玩家一次；装上后可再记）".into(),
            *slot,
        ),
        DriveNote::UnitFailed { slot, failure } => (
            "结构化拒",
            "AI 脚本单元不可得".into(),
            String::new(),
            format!("{failure:?}（已判失败、不重试）"),
            *slot,
        ),
        DriveNote::VmError {
            slot,
            thread,
            phase,
            error,
        } => {
            let (family, name, anchor, reason) = vm_error_parts(error);
            (
                family,
                name,
                anchor,
                format!("{reason}（{phase:?} 阶段，线程 {thread}）"),
                *slot,
            )
        }
        DriveNote::ThreadStep {
            slot,
            thread,
            code: _,
            disposition,
        } => {
            // 返回码处置（§3.1）：2/3 已排定时、4 保位不排、其余空闲收尾。
            let (family, name, anchor, reason) = match disposition {
                ThreadDisposition::OpLimitYield { secs } => (
                    "已实现",
                    "Run@0x6f890960→ScheduleTimer".into(),
                    "0x6f890960".into(),
                    format!("返回码 2（op 超限）→排 {secs} 秒（0x6fbb81d8）；线程 {thread}"),
                ),
                ThreadDisposition::Suspended { secs } => (
                    "已实现",
                    "Run@0x6f890960→ScheduleTimer(&[thread+0x28])".into(),
                    "0x6f890960".into(),
                    format!("返回码 3（Sleep 挂起）→按 [thread+0x28]={secs} 秒排；线程 {thread}"),
                ),
                ThreadDisposition::SyncWait => (
                    "已实现",
                    "Run@0x6f890960（返回码 4）".into(),
                    "0x6f890960".into(),
                    format!("返回码 4（同步等待）：保 pc 与帧、槽占用、不排程；线程 {thread}"),
                ),
                ThreadDisposition::Idle { code } => (
                    "已实现",
                    format!("Run@0x6f890960（返回码 {code}）"),
                    "0x6f890960".into(),
                    format!("非重排返回码：线程空闲、槽保留、不排程；线程 {thread}"),
                ),
                ThreadDisposition::Resumed { code } => (
                    "已实现",
                    "续跑 FUN_6f7f1970".into(),
                    "0x6f7f1970".into(),
                    format!("自保存 pc 续跑，返回码 {code}；线程 {thread}"),
                ),
            };
            (family, name, anchor, reason, *slot)
        }
    };
    StopRow {
        source: AI_DRIVE,
        rule: "D-NOTE",
        seq: idx as u64,
        frame,
        ts_ms,
        family,
        name,
        anchor,
        reason,
        player: slot.to_string(),
        context: "AiThreadDrive::notes".into(),
        detail: format!("{note:?}"),
    }
}

/// 编译期界外清单里「声明式记录」的类别名：`native X takes …` 的形参表——编译器只记
/// 一条结构化记录、不发射（调用点按名走 NATIVE_TABLE），不构成脚本停点。清单里其余类别
/// （函数体含界外构造→整函数回滚不入流／全局初值界外／语句位界外）都是停点；未登记的
/// 类别名默认按停点收（安全方向），出现即进表待归类。
pub const COMPILE_DECL_NOTE: &str = "native 形参声明";

/// 编译期界外构造清单一条→停点行（`idx`＝`CompileOutput.unsupported` 下标；帧＝编译站；
/// 声明式记录＝`None`）。
pub fn compile_outer(
    idx: usize,
    u: &war3::script_runtime::compiler::CompileUnsupported,
) -> Option<StopRow> {
    if u.what == COMPILE_DECL_NOTE {
        return None;
    }
    Some(StopRow {
        source: COMPILE,
        rule: "C-OUTER",
        seq: idx as u64,
        frame: F_COMPILE,
        ts_ms: 0,
        family: "Unsupported",
        name: u.detail.clone(),
        anchor: hex_opt(u.anchor),
        reason: format!(
            "{}（源行 {}；证据未闭合＝结构化拒绝，不静默忽略）",
            u.what, u.line
        ),
        player: String::new(),
        context: "CompileOutput.unsupported".into(),
        detail: format!("{u:?}"),
    })
}

/// 引导站停点：`B-WORLD`（世界启动编排短路，帧＝世界启动站）／`B-GATE`（开跑站链
/// 未全过，帧＝开跑站）。
pub fn boot(rule: &'static str, reason: String) -> StopRow {
    let (frame, name) = match rule {
        "B-WORLD" => (F_WORLD, "begin_world"),
        "B-GATE" => (F_GATE, "开跑站链"),
        other => panic!("未知引导站规则 {other}"),
    };
    StopRow {
        source: BOOT,
        rule,
        seq: 0,
        frame,
        ts_ms: 0,
        family: "结构化拒",
        name: name.into(),
        anchor: String::new(),
        reason: reason.clone(),
        player: String::new(),
        context: "引导站（B8 b8_open 同序；不假开局——未完成不开跑站、不进帧循环）".into(),
        detail: reason,
    }
}

/// config（`run_init=true`）先行重跑的〈init〉链第 `idx` 个函数的结局（帧＝config 站；
/// 完成码 1＝`None`）。引擎形「结果收集不设门」——失败的 init 不拦后续，故必须入表。
pub fn init_chain(idx: usize, outcome: &Result<VmExit, VmError>) -> Option<StopRow> {
    outcome_row(
        BOOT_INIT,
        outcome,
        "T-INIT",
        "T-INIT",
        idx as u64,
        F_CONFIG,
        0,
        "",
        format!("init-chain[{idx}]（config run_init=true 先行重跑〈init〉；引擎形不设门）"),
        format!("{outcome:?}"),
    )
}

/// 补给钩内命令泵错误计数行（`n==0`＝`None`；`frame`＝首次观察到非零的帧）。
pub fn pump_error(frame: i32, n: u32) -> Option<StopRow> {
    (n > 0).then(|| StopRow {
        source: PUMP,
        rule: "P-PUMPERR",
        seq: 0,
        frame,
        ts_ms: if frame >= 0 {
            (frame + 1) * super::lane::FRAME_MS
        } else {
            0
        },
        family: "结构化拒",
        name: "命令泵错误计数".into(),
        anchor: String::new(),
        reason: format!("chain_pump_errors={n}（补给钩内泵错误——装配面畸形；正常环回路径不可达）"),
        player: String::new(),
        context: "WorldEntryChain::chain_pump_errors".into(),
        detail: format!("chain_pump_errors={n} first_frame={frame}"),
    })
}

/// 全部线程 `ops_used == 0`（无线程曾被驱动）。
pub fn all_ops_zero(p: &AiPlayerState) -> bool {
    (0..AI_THREAD_SLOTS)
        .filter_map(|i| p.threads.thread(i))
        .all(|t| t.ops_used == 0)
}

/// AI 状态快照签名（每玩家，人读用；「状态未变」的判据是 `AiPlayerState` 全字段
/// `PartialEq`，不靠本签名）。
pub fn ai_signature(p: &AiPlayerState) -> String {
    let threads: Vec<String> = (0..AI_THREAD_SLOTS)
        .filter_map(|i| p.threads.thread(i))
        .map(|t| {
            format!(
                "{}:{}:{}:{}:{}:{}:{}",
                t.slot,
                t.code,
                t.waiting,
                t.sleep_remaining,
                t.ops_used,
                t.runs,
                t.last_exit.map_or("-".to_string(), |e| e.code.to_string())
            )
        })
        .collect();
    format!(
        "sc={}/flags={:#x}/vm={}/threads={}[{}]/cmds={}/cur_thread={}/pause_count={}/towns={}/harvest={}/script={}",
        p.script_compiled,
        p.flags,
        p.vm_instance,
        threads.len(),
        threads.join(","),
        p.cmds.len(),
        p.cur_thread_idx,
        p.pause_count,
        p.towns.len(),
        p.harvest_flags.len(),
        p.script_name.as_deref().unwrap_or("-")
    )
}

/// 触发器事件 journal 单条→读数异常（无＝`None`）：实数字段位型＝小整数——整数字面量
/// 被按位型当实数读的机械特征（判据见 [`super::dump::int_bits_misread`]）。现行覆盖面
/// （该枚举全部实数字段）：`GroupEnumCollected.radius`／`Family1Armed.due`／`TimerFire.due`
/// （后者＝被错读的到期值真的触发了 fire——如 `bj_STOCK_RESTOCK_INITIAL_DELAY=120` 的定时器
/// 在 frame 0 即 fire）／`GameStateWritten.old|new`（`Tick.now`＝宿主供给的秒值，不检）。
pub fn anomaly(seq: u32, frame: i32, op: &TriggerJournalOp) -> Option<Anomaly> {
    use super::dump::int_bits_misread;
    let field = match op {
        TriggerJournalOp::GroupEnumCollected { radius, .. } => {
            int_bits_misread(*radius).map(|b| ("GroupEnumCollected.radius", b))
        }
        TriggerJournalOp::Family1Armed { due, .. } => {
            int_bits_misread(*due).map(|b| ("Family1Armed.due", b))
        }
        TriggerJournalOp::TimerFire { due, .. } => {
            int_bits_misread(*due).map(|b| ("TimerFire.due", b))
        }
        TriggerJournalOp::GameStateWritten { old, new, .. } => int_bits_misread(*new)
            .map(|b| ("GameStateWritten.new", b))
            .or_else(|| int_bits_misread(*old).map(|b| ("GameStateWritten.old", b))),
        _ => None,
    }?;
    Some(Anomaly {
        seq: u64::from(seq),
        frame,
        field: field.0,
        int_bits: field.1,
        detail: format!("{op:?}"),
    })
}

/// 「AI 线未启动」行：语料闭包给出 `MeleeStartingAI` 零调用位时，由主文件按语料事实
/// 造一行（源＝`corpus`；帧＝main 站——JASS 侧若有启动点只会在 main 内的八链）。
pub fn corpus_no_launch(frame: i32, detail: String) -> StopRow {
    StopRow {
        source: CORPUS,
        rule: "C-NOLAUNCH",
        seq: 0,
        frame,
        ts_ms: 0,
        family: "Pending",
        name: "MeleeStartingAI/StartMeleeAI".into(),
        anchor: String::new(),
        reason: "AI 线未启动：生效三文件内 MeleeStartingAI 零调用位（main 同步路径闭包不经过 StartMeleeAI）".into(),
        player: String::new(),
        context: "语料闭包（三文件逐行调用位计数）".into(),
        detail,
    }
}

/// 汇总键（同键＝同一停点的多次出现）。
pub type AggKey = (
    &'static str,
    &'static str,
    &'static str,
    String,
    String,
    String,
    String,
);

/// 同键聚合：首现行＋出现次数＋末次帧。返回保持首次出现序。
pub fn aggregate(rows: &[StopRow]) -> Vec<Aggregated> {
    let mut order: Vec<AggKey> = Vec::new();
    let mut map: std::collections::BTreeMap<AggKey, Aggregated> = Default::default();
    let mut sorted: Vec<&StopRow> = rows.iter().collect();
    sorted.sort_by_key(|r| order_key(r));
    for r in sorted {
        let key: AggKey = (
            r.source,
            r.rule,
            r.family,
            r.name.clone(),
            r.anchor.clone(),
            r.reason.clone(),
            r.context.clone(),
        );
        match map.get_mut(&key) {
            Some(a) => {
                a.count += 1;
                a.last_frame = r.frame;
                a.last_seq = r.seq;
            }
            None => {
                order.push(key.clone());
                map.insert(
                    key,
                    Aggregated {
                        first: r.clone(),
                        count: 1,
                        last_frame: r.frame,
                        last_seq: r.seq,
                    },
                );
            }
        }
    }
    order
        .into_iter()
        .map(|k| map.remove(&k).expect("聚合键已登记"))
        .collect()
}

/// 同一停点的出现汇总。
#[derive(Clone, Debug)]
pub struct Aggregated {
    pub first: StopRow,
    pub count: u64,
    pub last_frame: i32,
    pub last_seq: u64,
}
