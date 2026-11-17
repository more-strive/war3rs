//! E-0231 tick_exec 接线泵刀 消费验收（lib 面）：world_entry `ScriptLane` 车道
//! × tick_runtime GameTick 子步钩 `script_game_tick` × `TickExecDomain` 真执行链
//! ——frame 驱动下 TimerStart/TriggerRegisterTimerEvent 注册→族1 fire→分发站
//! →点火→动作环→JASS 帧栈真实执行（全局副作用+ctx 槽 5 读回）；**单一定时器
//! 管理器域**（车道在场=形状域不双步，journal 零 `TimerFired` 形状边）；无车道
//! =回落既有形状面；Booty Bay 真档三文件编译+车道装载冒烟。
//!
//! 证据（在库，零新取证）：E-0231 事实D（时钟泵 turn/信用）/F（F3 站+走时门）/
//! G（GameTick→handler 链）/J（四族+fire 形状）/K（Timer native 执行链）；
//! E-0211 增补P M②（注册族/分发站）/M④（动作环走序）/M⑤（计数域）、增补Q
//! （P① walker）、P②/P③（评估边界=结构化停/显式输入）、J3（config/main 序）；
//! tick_exec 班 f65c3ce0 执行域。
//!
//! 语料门：war3.mpq（Booty Bay 真档链）缺失即 panic（基准必在）。

#![allow(dead_code)]

#[path = "../src/script_runtime/compiler.rs"]
mod compiler;

use std::cell::RefCell;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use compiler::{compile_unit, CompileOptions, SourceFile};
use war3::game_session::{self, LoadPolicy, StartOutcome};
use war3::jass::EXIT_COMPLETED;
use war3::mapload::MapArchive;
use war3::mpq::{Archive, CryptTable};
use war3::netsession::DESCRIPTOR_DWORDS;
use war3::script_runtime::boot::{self, FileStore, RunOutcome};
use war3::script_runtime::tick_exec::{FireTarget, TIMER_HANDLE_BASE};
use war3::script_runtime::trigger_events::DispatchOutcome;
use war3::tick_runtime::{JournalEntry, JournalOp, ScriptTickSummary, WorldTickHost};
use war3::world_entry::WorldEntryChain;
use war3::worldstart::WorldStartHost;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// war3.mpq 档内 (2)BootyBay.w3m 提取到临时盘（entry_cmdqueue 同法；序号唯一
/// 路径防并行互踩）。
fn booty_path(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU32, Ordering};
    static SEQ: AtomicU32 = AtomicU32::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let src = Path::new(CORPUS).join("war3.mpq");
    assert!(src.exists(), "缺基准语料 war3.mpq");
    let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp = std::env::temp_dir().join(format!("entry_script_booty_{tag}_{seq}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

fn loaded_session(tag: &str) -> game_session::GameSession {
    let tmp = booty_path(tag);
    let out = game_session::LoadSession::new(&tmp, LoadPolicy::default()).run();
    let _ = std::fs::remove_file(&tmp);
    match out {
        StartOutcome::Started(s) => s,
        other => panic!("Booty Bay 应成功入会话，得 {other:?}"),
    }
}

fn mk_chain(tag: &str) -> WorldEntryChain {
    WorldEntryChain::new(loaded_session(tag), NonZeroUsize::new(2).unwrap(), 1)
}

fn compile(src: &str) -> compiler::CompileOutput {
    let opts = CompileOptions {
        is_native: &|n| war3::jass::native(n).is_some(),
    };
    let out = compile_unit(
        &[SourceFile {
            name: "t.j",
            text: src,
        }],
        &opts,
    )
    .unwrap();
    assert!(out.unsupported.is_empty(), "{:?}", out.unsupported);
    out
}

/// 合并 host：worldstart 全门放行（bin 同形）+ 执行车道读数
/// （gate=开/暂停位=可置/now=ts 算术秒——+0x48 值源写方未证=E-0231 未决⑧
/// 显式输入）+ 有限信用（PAUSED 形态纪律）。
struct ExecHost {
    credit: u32,
    paused_04c: bool,
    now_sec: f32,
    game_ticks: usize,
    hud_refreshes: usize,
}

impl WorldStartHost for ExecHost {
    fn world_init(&mut self) -> bool {
        true
    }
    fn gate_flag(&mut self) -> bool {
        true
    }
    fn session_switch_reset(&mut self) -> bool {
        true
    }
    fn gate_0x104(&mut self) -> bool {
        true
    }
    fn mapset_ready(&mut self) -> bool {
        true
    }
    fn jass_session(&mut self, _arg: u32, _extras_ok: bool) -> bool {
        true
    }
    fn rate_idx_param(&mut self) -> u32 {
        0
    }
    fn probe_0210a0(&mut self) -> bool {
        true
    }
    fn cgameui_present(&mut self) -> bool {
        true
    }
    fn in_game_mode(&mut self) -> bool {
        true
    }
    fn gfx_adapter_ok(&mut self) -> bool {
        true
    }
    fn has_pending_result(&mut self) -> bool {
        false
    }
}

impl WorldTickHost for ExecHost {
    fn command_chain_step(&mut self) -> Option<i32> {
        if self.credit == 0 {
            return None;
        }
        self.credit -= 1;
        Some(25)
    }
    fn timer_gate_38(&mut self) -> bool {
        true
    }
    fn timer_pause_bit_04c(&mut self) -> bool {
        self.paused_04c
    }
    fn timer_refresh_048(&mut self) -> f32 {
        self.now_sec
    }
    fn can_pause(&mut self, _who: u8) -> bool {
        true
    }
    fn command_pump(&mut self, _event: war3::worldclock::ClockEvent) {
        self.game_ticks += 1;
    }
    fn hud_refresh(&mut self, _cause: war3::tick_runtime::HudRefreshCause) {
        self.hud_refreshes += 1;
    }
}

/// F3 三站显式注入（bin --open-gate 同形；触发源未证=E-0231 沿留）。
fn open_gate(chain: &mut WorldEntryChain, host: &mut ExecHost) {
    let desc = [0u32; DESCRIPTOR_DWORDS];
    assert!(chain.net_join(host, 0, 1, true, &desc, 1, 7).is_ok());
    assert!(chain.net_event_state3(host, 0, 1).is_ok());
    assert!(chain.net_event_playing(host, 0, 1).is_ok());
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
}

/// e2e 装配：编译→车道安装→〈init〉→handler 注册→begin_world→F3。
fn boot_chain_e2e(tag: &str, src: &str) -> (WorldEntryChain, ExecHost) {
    let out = compile(src);
    let mut chain = mk_chain(tag);
    chain
        .install_script_lane(out.words, out.symbol_names)
        .expect("装载遍");
    assert!(chain.script_lane_installed());
    // 〈init〉引导（引擎形：Instance 建立场——E-0211 J3）。
    assert!(
        matches!(
            chain.script_run_named("<init>", false),
            Some(RunOutcome::Ran { .. })
        ),
        "<init> 应运行"
    );
    let mut host = ExecHost {
        credit: 1000,
        paused_04c: false,
        now_sec: 0.0,
        game_ticks: 0,
        hud_refreshes: 0,
    };
    chain.register_tick_handlers();
    chain
        .begin_world(&mut host, true, 0, 0)
        .expect("world start");
    open_gate(&mut chain, &mut host);
    (chain, host)
}

/// 帧驱动（now=ts 算术秒读数）。
fn frames(chain: &mut WorldEntryChain, host: &mut ExecHost, ts_ms_list: &[i32]) {
    for &ts in ts_ms_list {
        host.now_sec = ts as f32 / 1000.0;
        chain.frame(host, ts).expect("frame 驱动");
    }
}

fn script_tick_summaries(journal: &[JournalEntry]) -> Vec<ScriptTickSummary> {
    journal
        .iter()
        .filter_map(|e| match e.op {
            JournalOp::ScriptTick { summary } => Some(summary),
            _ => None,
        })
        .collect()
}

fn op_count(journal: &[JournalEntry], f: impl Fn(&JournalOp) -> bool) -> usize {
    journal.iter().filter(|e| f(&e.op)).count()
}

fn total(summary: &ScriptTickSummary) -> u32 {
    summary.family1_fires + summary.other_family_fires
}

// ===== 1) TimerStart 通路：frame 驱动→族1 fire→handler 帧栈执行+槽 5 读回 =====

#[test]
fn timer_start_fires_through_world_frame() {
    let src = "\
type timer extends handle
globals
    boolean acted = false
    timer expired = null
endglobals
function handler takes nothing returns nothing
    set acted = true
    set expired = GetExpiredTimer()
endfunction
function arm takes nothing returns nothing
    local timer t = CreateTimer()
    call TimerStart(t, 0.05, false, function handler)
endfunction
function read_acted takes nothing returns boolean
    return acted
endfunction
function read_expired takes nothing returns integer
    return GetHandleId(expired)
endfunction
";
    let (mut chain, mut host) = boot_chain_e2e("e2e_timer", src);
    // arming（main 形——宿主推进面）。
    assert!(matches!(
        chain.script_run_named("arm", false),
        Some(RunOutcome::Ran { .. })
    ));
    // 未到期帧。
    frames(&mut chain, &mut host, &[0, 25]);
    assert!(script_tick_summaries(chain.ticks().journal())
        .iter()
        .all(|s| total(s) == 0));
    // 到期帧（due=0.05≤now=0.05）。
    frames(&mut chain, &mut host, &[50]);
    let summaries = script_tick_summaries(chain.ticks().journal());
    assert!(
        summaries.iter().any(|s| s.family1_fires >= 1
            && s.timer_fires >= 1
            && s.actions_run >= 1
            && s.action_errors == 0),
        "到期子步应真执行：{summaries:?}"
    );
    // 单一定时器管理器域：形状域零步进（journal 零 TimerFired 形状边）。
    assert_eq!(
        op_count(chain.ticks().journal(), |op| {
            matches!(op, JournalOp::TimerFired { .. })
        }),
        0,
        "车道在场=形状域不双步"
    );
    // 车道侧明细（审计面）：Timer 通路+动作帧栈执行至完成。
    let ticks = chain.last_script_ticks();
    let fired = ticks
        .iter()
        .flat_map(|t| &t.fires)
        .find(|f| f.family == 0 && matches!(f.target, Some(FireTarget::Timer { .. })))
        .expect("Timer 通路 fire 明细");
    assert_eq!(fired.action_runs.len(), 1);
    assert_eq!(
        fired.action_runs[0].1.as_ref().expect("vm err").code,
        EXIT_COMPLETED
    );
    // 全局副作用+槽 5 读回（ctx 槽 5→GetExpiredTimer=timer 句柄恒等）。
    let acted = match chain.script_run_named("read_acted", false) {
        Some(RunOutcome::Ran { result, .. }) => result.expect("vm err").return_value,
        _ => panic!("read_acted 应运行"),
    };
    assert_eq!(acted, Some(1));
    let expired = match chain.script_run_named("read_expired", false) {
        Some(RunOutcome::Ran { result, .. }) => result.expect("vm err").return_value,
        _ => panic!("read_expired 应运行"),
    };
    assert_eq!(expired, Some(TIMER_HANDLE_BASE), "ctx 槽 5 读回");
    // 走时门与泵面：GameTick 派发+hud 刷新发生。
    assert!(host.game_ticks > 0);
    assert!(host.hud_refreshes > 0);
}

// ===== 2) 触发器通路：注册族→分发站→真评估（M①）→动作序=添加序 =====

#[test]
fn trigger_path_fires_with_real_evaluation() {
    let src = "\
type trigger extends handle
type boolexpr extends handle
globals
    integer hits = 0
    boolean s2 = false
endglobals
function A1 takes nothing returns nothing
    set hits = hits + 1
endfunction
function A2 takes nothing returns nothing
    set s2 = true
endfunction
function arm takes nothing returns nothing
    local trigger t = CreateTrigger()
    call TriggerAddAction(t, function A1)
    call TriggerAddAction(t, function A2)
    call TriggerRegisterTimerEvent(t, 0.03, false)
endfunction
function read_hits takes nothing returns integer
    return hits
endfunction
function read_s2 takes nothing returns boolean
    return s2
endfunction
";
    let (mut chain, mut host) = boot_chain_e2e("e2e_trig", src);
    assert!(matches!(
        chain.script_run_named("arm", false),
        Some(RunOutcome::Ran { .. })
    ));
    // P③ 边界：eval kind 双字段=显式输入（默认 0=引擎 kind==0 不评估）。
    let triggers: Vec<i32> = chain
        .script_exec_mut()
        .expect("车道")
        .core
        .registry
        .registrations()
        .iter()
        .map(|r| r.trigger)
        .collect();
    assert_eq!(triggers.len(), 1);
    chain
        .script_exec_mut()
        .unwrap()
        .core
        .host
        .set_eval_kinds(triggers[0], 2, 2);
    frames(&mut chain, &mut host, &[0, 25, 50]);
    let summaries = script_tick_summaries(chain.ticks().journal());
    assert!(
        summaries
            .iter()
            .any(|s| s.trigger_fires >= 1 && s.actions_run >= 2 && s.action_errors == 0),
        "触发器通路应真执行：{summaries:?}"
    );
    // 分发站结果=真评估通过（M①）；动作序=添加序（A1 先写 hits，A2 后）。
    let fired = chain
        .last_script_ticks()
        .iter()
        .flat_map(|t| &t.fires)
        .find(|f| f.family == 0 && f.dispatch.is_some())
        .expect("触发器通路 fire 明细");
    let Some(DispatchOutcome::Fired(report)) = &fired.dispatch else {
        panic!("分发站结果：{:?}", fired.dispatch)
    };
    assert!(report.kind_gate_open && report.evaluated && report.eval_passed);
    let hits = match chain.script_run_named("read_hits", false) {
        Some(RunOutcome::Ran { result, .. }) => result.expect("vm err").return_value,
        _ => panic!(),
    };
    assert_eq!(hits, Some(1));
    let s2 = match chain.script_run_named("read_s2", false) {
        Some(RunOutcome::Ran { result, .. }) => result.expect("vm err").return_value,
        _ => panic!(),
    };
    assert_eq!(s2, Some(1), "动作序=添加序");
}

// ===== 3) P②：条件在档=评估结构化停（链级红线不静默） =====

#[test]
fn p2_condition_blocks_at_chain_level() {
    let src = "\
type trigger extends handle
type boolexpr extends handle
type conditionfunc extends handle
globals
    integer hits = 0
endglobals
function A takes nothing returns nothing
    set hits = hits + 1
endfunction
function cond takes nothing returns boolean
    return true
endfunction
function arm takes nothing returns nothing
    local trigger t = CreateTrigger()
    call TriggerAddAction(t, function A)
    call TriggerAddCondition(t, Condition(function cond))
    call TriggerRegisterTimerEvent(t, 0.02, false)
endfunction
function read_hits takes nothing returns integer
    return hits
endfunction
";
    let (mut chain, mut host) = boot_chain_e2e("e2e_p2", src);
    assert!(matches!(
        chain.script_run_named("arm", false),
        Some(RunOutcome::Ran { .. })
    ));
    let triggers: Vec<i32> = chain
        .script_exec_mut()
        .expect("车道")
        .core
        .registry
        .registrations()
        .iter()
        .map(|r| r.trigger)
        .collect();
    let t = *triggers.last().unwrap();
    chain
        .script_exec_mut()
        .unwrap()
        .core
        .host
        .set_eval_kinds(t, 2, 2);
    // due=0.02：ts=25（now=0.025）到期=末帧（last_script_ticks=末帧语义）。
    frames(&mut chain, &mut host, &[0, 25]);
    // 分发站=EvalBlocked（P② 锚 0x6f278bb0）；零动作执行。
    let blocked = chain
        .last_script_ticks()
        .iter()
        .flat_map(|t| &t.fires)
        .find(|f| matches!(f.dispatch, Some(DispatchOutcome::EvalBlocked { .. })))
        .expect("P② 结构化停");
    assert!(matches!(
        &blocked.dispatch,
        Some(DispatchOutcome::EvalBlocked { anchor, .. }) if *anchor == 0x6f27_8bb0
    ));
    assert!(blocked.action_runs.is_empty());
    let hits = match chain.script_run_named("read_hits", false) {
        Some(RunOutcome::Ran { result, .. }) => result.expect("vm err").return_value,
        _ => panic!(),
    };
    assert_eq!(hits, Some(0), "条件在档=动作不执行（不静默放行）");
}

// ===== 4) 无车道=回落既有形状面（默认钩 None；零 ScriptTick 边） =====

#[test]
fn no_lane_falls_back_to_shape_lane() {
    let mut chain = mk_chain("e2e_nolane");
    let mut host = ExecHost {
        credit: 100,
        paused_04c: false,
        now_sec: 0.0,
        game_ticks: 0,
        hud_refreshes: 0,
    };
    chain.register_tick_handlers();
    chain
        .begin_world(&mut host, true, 0, 0)
        .expect("world start");
    open_gate(&mut chain, &mut host);
    assert!(!chain.script_lane_installed());
    frames(&mut chain, &mut host, &[0, 25, 50, 75]);
    let journal = chain.ticks().journal();
    // 门开+GameTick 派发（tap 边在档）——但执行车道缺席：零 ScriptTick 边、
    // 零 TimerFired 形状边（形状域零注册面）。
    assert!(journal
        .iter()
        .any(|e| matches!(e.op, JournalOp::TimerDomainTap { gate_open: true })));
    assert!(script_tick_summaries(journal).is_empty());
    assert_eq!(
        op_count(journal, |op| matches!(op, JournalOp::TimerFired { .. })),
        0
    );
    assert!(chain.last_script_ticks().is_empty());
    assert!(host.game_ticks > 0);
}

// ===== 5) 暂停位读数：四步步进体门拦截（零 fire） =====

#[test]
fn pause_bit_gates_exec_lane() {
    let src = "\
type timer extends handle
globals
    integer hits = 0
endglobals
function handler takes nothing returns nothing
    set hits = hits + 1
endfunction
function arm takes nothing returns nothing
    local timer t = CreateTimer()
    call TimerStart(t, 0.02, true, function handler)
endfunction
function read_hits takes nothing returns integer
    return hits
endfunction
";
    let (mut chain, mut host) = boot_chain_e2e("e2e_pause", src);
    assert!(matches!(
        chain.script_run_named("arm", false),
        Some(RunOutcome::Ran { .. })
    ));
    host.paused_04c = true;
    frames(&mut chain, &mut host, &[0, 25, 50, 75]);
    assert!(
        script_tick_summaries(chain.ticks().journal())
            .iter()
            .all(|s| total(s) == 0),
        "暂停位=四步门拦截零 fire"
    );
    let hits = match chain.script_run_named("read_hits", false) {
        Some(RunOutcome::Ran { result, .. }) => result.expect("vm err").return_value,
        _ => panic!(),
    };
    assert_eq!(hits, Some(0));
    // 解除暂停后同 due 立即到期（[0x40] 未推进，due 仍悬）。
    host.paused_04c = false;
    frames(&mut chain, &mut host, &[100]);
    assert!(script_tick_summaries(chain.ticks().journal())
        .iter()
        .any(|s| s.family1_fires >= 1));
}

// ===== 6) Booty Bay 真档冒烟：三文件编译→车道装载→〈init〉/config 引导 =====

/// 语料供给（jass_stream CorpusStore 同纪律：地图档优先，war3.mpq 兜底）。
struct LaneStore {
    war3: RefCell<Archive>,
    crypt: CryptTable,
    map: RefCell<MapArchive>,
}

impl FileStore for LaneStore {
    fn read(&self, name: &str) -> Option<Vec<u8>> {
        if let Ok(bytes) = self.map.borrow_mut().read(name.as_bytes()) {
            return Some(bytes);
        }
        self.war3
            .borrow_mut()
            .read_file(&self.crypt, name.as_bytes())
            .ok()
    }
}

#[test]
fn booty_bay_corpus_lane_smoke() {
    let corpus = Path::new(CORPUS);
    let mut arch = Archive::open(&corpus.join("war3.mpq")).expect("缺基准语料 war3.mpq");
    let crypt = CryptTable::new();
    let w3m = arch
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("war3.mpq 缺 (2)BootyBay.w3m");
    let tmp = std::env::temp_dir().join("entry_script_corpus_booty.w3m");
    std::fs::write(&tmp, &w3m).expect("临时盘写地图失败");
    let store = LaneStore {
        war3: RefCell::new(arch),
        crypt,
        map: RefCell::new(MapArchive::open(&tmp).expect("HM3W 开档失败")),
    };
    // 三文件单元（E-0211 J3：装载核 FUN_6f1ef8b0——common.j/blizzard.j 经
    // scripts\ 回落自 war3.mpq+第三名 war3map.j 自地图档）。
    let unit = boot::load_script_unit(&store, "war3map.j").expect("三文件单元");
    assert_eq!(unit.chain_hash, 0x7f53_602d, "哈希链锚（在档钉值）");
    let text = |b: &[u8]| {
        std::str::from_utf8(b)
            .expect("语料 UTF-8（E-0211 钉定）")
            .to_string()
    };
    let opts = CompileOptions {
        is_native: &|n| war3::jass::native(n).is_some(),
    };
    let out = compile_unit(
        &[
            SourceFile {
                name: "common.j",
                text: &text(&unit.common_j),
            },
            SourceFile {
                name: "blizzard.j",
                text: &text(&unit.blizzard_j),
            },
            SourceFile {
                name: "war3map.j",
                text: &text(&unit.third),
            },
        ],
        &opts,
    )
    .expect("Booty Bay 全量编译（增补O 终态）");
    // 语料编译面锚（jass_compiler corpus_compile_shape 同口径）：native 声明
    // 面 ≥780；`unsupported` 列表承载 native 形参声明等**记录性 note**（消费
    // 到 returns 尾——非失败面，勿按空断言）。
    assert!(out.native_decls >= 780, "{}", out.native_decls);
    // 车道装载（装载遍=真档字流；symtab 克隆留驻——增补V 串 id 消费侧
    // 解析面对账用）。
    let symbols = out.symbol_names.clone();
    let mut chain = mk_chain("corpus");
    chain
        .install_script_lane(out.words, out.symbol_names)
        .expect("真档装载遍");
    // 〈init〉引导（引擎形 Instance 建立场）：E-0211 增补T 恒等族落码后
    // 真档全局常量带（common.j 33 名 Convert 引用面+blizzard.j CreateTimer/
    // CreateGroup）全量执行至完成（码 1）。
    match chain.script_run_named("<init>", false) {
        Some(RunOutcome::Ran { result, .. }) => match result {
            Ok(exit) => {
                assert_eq!(exit.code, EXIT_COMPLETED, "〈init〉应至完成：{exit:?}");
            }
            Err(other) => panic!("〈init〉应完成（恒等族+CreateGroup 已落码），得 {other:?}"),
        },
        other => panic!("〈init〉应可运行：{other:?}"),
    }
    // 常量带对账（E-0211 增补T：句柄值=实参整值——common.j globals 原文
    // ConvertPlayerColor(0)/…(11) 与 ConvertRace(1)/…(7)）。
    let exec = chain.script_exec_mut().expect("车道在场");
    for (name, value) in [
        ("PLAYER_COLOR_RED", 0),
        ("PLAYER_COLOR_BROWN", 11),
        ("RACE_HUMAN", 1),
        ("RACE_OTHER", 7),
    ] {
        let cell = exec.global(name).expect("全局常量应已初始化");
        assert!(cell.initialized, "{name} 未初始化");
        assert_eq!(cell.value, value, "{name} 恒等族句柄值");
    }
    // blizzard.j 全局带（CreateTimer ×3+CreateGroup ×1 消费面）。
    let group = exec
        .global("bj_lastCreatedGroup")
        .expect("bj_lastCreatedGroup");
    assert!(group.initialized && group.value != 0, "CreateGroup 句柄");
    let timer = exec
        .global("bj_lastStartedTimer")
        .expect("bj_lastStartedTimer");
    assert!(timer.initialized && timer.value != 0, "CreateTimer 句柄");
    // config 引导（引擎形 run_init=true——E-0211 J3 FUN_6f1e99f0）：〈init〉
    // 完成后真档 config **全量执行至完成**（增补V 十一名+增补W config 路径
    // 十名落码——InitCustomPlayerSlots/SetPlayerSlotAvailable〔BJ 函数〕/
    // InitGenericPlayerSlots〔game_type=0 显式缺省→else 空分支〕/
    // InitAllyPriorities 全链）。
    match chain.script_boot_config() {
        Some(RunOutcome::Ran { result, .. }) => match result {
            Ok(exit) => assert_eq!(exit.code, 1, "config 完成码"),
            Err(other) => panic!("真档 config 预期完成（增补W 后无未支持 native），得 {other:?}"),
        },
        other => panic!("config 应可运行：{other:?}"),
    }
    // 宿主域钉值（真档 config 全链写域——增补V 五体共域+增补W 玩家域）。
    {
        let exec = chain.script_exec_mut().expect("车道在场");
        let host = exec.core.map_host();
        assert_eq!(host.players, Some(2));
        assert_eq!(host.teams, Some(2));
        assert_eq!(
            host.placement,
            Some(3),
            "MAP_PLACEMENT_TEAMS_TOGETHER=ConvertPlacement(3)（common.j 原文）"
        );
        let sl0 = host.start_locations.get(&0).expect("起始位置 0");
        assert_eq!(sl0.x, -8384.0f32);
        assert_eq!(sl0.y, 1792.0f32);
        assert!(sl0.defined);
        let sl1 = host.start_locations.get(&1).expect("起始位置 1");
        assert_eq!(sl1.x, 8448.0f32);
        assert_eq!(sl1.y, 2048.0f32);
        assert_eq!(host.start_locations.len(), 2);
        // InitAllyPriorities（增补W prio 存储面）：双记录各 1 条 {对方, HIGH=1}。
        assert_eq!(sl0.prio_count, Some(1));
        assert_eq!(sl0.prio, vec![(1, 1)], "SetStartLocPrio(0,0,1,HIGH)");
        assert_eq!(sl1.prio_count, Some(1));
        assert_eq!(sl1.prio, vec![(0, 1)], "SetStartLocPrio(1,0,0,HIGH)");
        // InitCustomPlayerSlots（增补W 玩家写域）：+0x274/+0x264/+0x25c
        // （位合并+bit6）/+0x268；SetPlayerTeam 未走（game_type 缺省 0=
        // InitGenericPlayerSlots else 空分支）。
        let p0 = host.players_state.get(&0).expect("玩家槽 0 写域");
        assert_eq!(p0.start_location, 0, "+0x274");
        assert_eq!(p0.color, 0, "+0x264（ConvertPlayerColor(0) 恒等）");
        assert_eq!(
            p0.race_flags, 0x41,
            "RACE_PREF_HUMAN=1|USER_SELECTABLE=0x40"
        );
        assert_eq!(p0.controller, 0, "MAP_CONTROL_USER=0");
        assert_eq!(p0.team, None, "未走 melee 分支");
        let p1 = host.players_state.get(&1).expect("玩家槽 1 写域");
        assert_eq!(p1.start_location, 1);
        assert_eq!(p1.color, 1);
        assert_eq!(p1.race_flags, 0x42, "RACE_PREF_ORC=2|0x40");
        assert_eq!(p1.controller, 0);
        assert_eq!(host.players_state.len(), 2);
        assert_eq!(host.game_type_selected, None, "值源未证=显式缺省（W-①）");
        // 串 id 记录面+文本（TRIGSTR_003=真档 SetMapName 实参——symtab=
        // 本测编译产物 symref 侧表）。
        let name_id = host.name_id.expect("SetMapName 已执行");
        assert_eq!(
            exec.string_text(&symbols, name_id).as_deref(),
            Some("TRIGSTR_003")
        );
    }
    // main 引导（2026-11-17 K⑥ null 域消费刀更新）：ConfigureNeutralVictim
    // 全链（SetPlayerAlliance×26+SetPlayerState）+InitBlizzardGlobals Filter
    // +CreateForce×16/ForceAddPlayer×16→**ForceEnumPlayers(ALL_PLAYERS, null)
    // null 实参过 0x13 压栈门**（null 字面量发射 b=2=null 基型 id——K⑥ §6
    // 唯一必改落码；'H' 编组原值透传 0→null filter 免疫重建路径，e0245 契约）
    // →**main 全带执行至完成码 1**（全程 native 臂无结构化停；melee 动作体
    // 传递面 272 调用/71 名在消费闭包扫描在档）。
    // E-0269 §4 消费桥激活：melee 武装真执行——main 嵌套动作环停首个
    // Unsupported native（本车道=Preload@0x6f1f2020——E-0221 preload 族；
    // 旧「完成码 1」=kind-0 武装休眠 U-B1 缺陷态，勘正）。
    match chain.script_run_named("main", false) {
        Some(RunOutcome::Ran {
            result:
                Err(war3::script_runtime::stream_vm::VmError::NativeUnsupported {
                    name, anchor, ..
                }),
            ..
        }) => {
            assert_eq!(name, "Preload");
            assert_eq!(anchor, 0x6f1f_2020);
        }
        other => panic!("main 应深入 melee 动作环停 Preload（武装态）：{other:?}"),
    }
    // 四族容器钉值（真档 main 全带写域——E-0245 §2-§7 验收输入/预期；
    // 2026-11-17 K⑥ 消费刀按 main 完成后实测更新停点后沿）。
    {
        use war3::script_runtime::tick_exec::{ForceRecord, FORCE_HANDLE_BASE, RECT_HANDLE_BASE};
        let exec = chain.script_exec_mut().expect("车道在场");
        let core = &exec.core;
        // ConfigureNeutralVictim：NV→0..12 type0 置位=0x1FFF；0..11→NV 清位
        //（惰建 0）；12→NV 置位=bit13（受害/敌对中立互不攻击对）。
        assert_eq!(core.alliance_mask(13, 0), 0x1FFF, "NV→0..12 PASSIVE 置位");
        for i in 0..12 {
            assert_eq!(core.alliance_mask(i, 0), 0, "玩家 {i}→NV 清位");
        }
        assert_eq!(core.alliance_mask(12, 0), 0x2000, "12→NV 置位");
        assert_eq!(core.alliances_len(), 14, "13 源×type0（12 清位惰建+NV+12）");
        // SetPlayerState(NV, GIVES_BOUNTY=7, 0)=原值（非 {0xf,0x10}/{1,2} 族）。
        assert_eq!(core.player_state(13, 7), Some(0));
        // Filter ×6/源 7——第七目标 LivingPlayerUnitsOfTypeIdFilter 在编译期
        // 未入单元（预存编译器静默丢弃面：640/951 函数缺席，消费发现登记
        // 归编译器窗；六 code-id 各一节点一句柄）——K⑥ 消费不触碰该面。
        assert_eq!(core.filterfuncs().len(), 6);
        // Force ×17（16 槽环+ALL_PLAYERS 第 17）：槽 i 单成员位 i；ALL_PLAYERS
        // 掩码=0（**实测钉值**：null filter 免疫重建=槽状态门非零置位——引导
        // 带内会话槽状态全空〔slot_states 实测 {}〕⇒ 枚举无成员置位，掩码保持
        // 缺省 0——引擎形如实，非未及）。
        assert_eq!(core.forces().len(), 17);
        for i in 0..16 {
            assert_eq!(
                core.forces().get(&(FORCE_HANDLE_BASE + i)).map(|r| r.mask),
                Some(1 << i),
                "bj_FORCE_PLAYER[{i}]"
            );
        }
        assert_eq!(
            core.forces().get(&(FORCE_HANDLE_BASE + 16)).map(|r| r.mask),
            Some(0),
            "ALL_PLAYERS 重建=槽状态门空（实测）"
        );
        // main 完成带实测（停点废除后新推进面）：InitMapRects 已执行
        // （两 rect——旧「门后未达」面随 K⑥ 消费废除）；科技/槽位/速度/版本
        // 读侧缺省 None（main 执行带内无写方=沿留域如实——禁凑码硬跳）。
        assert_eq!(core.rects().len(), 2, "InitMapRects 已执行（实测）");
        assert_eq!(
            core.tech_max_allowed(0, 0x5268_7274),
            None,
            "科技域 main 带内无写方（沿留）"
        );
        let host = core.map_host();
        assert_eq!(host.item_type_slots, None, "槽位域 main 带内无写方（沿留）");
        assert_eq!(host.game_speed, None);
        assert_eq!(host.version, None);
        assert_eq!(
            host.slot_states.len(),
            0,
            "会话槽状态全空（ALL_PLAYERS 掩码 0 的重建缘由实测锚）"
        );
        let _ = (ForceRecord::default(), RECT_HANDLE_BASE);
    }
    let _ = std::fs::remove_file(&tmp);
}

// ===== 7) bin 级真档 e2e：war3_game --script 车道双跑同输出（钉值） =====

/// 正式 headless 入口实跑：Booty Bay 真档 → 车道编译安装（三文件单元）→
/// begin_world → 〈init〉/config/main 引导（结构化停如实报告——禁静默红线）
/// → --open-gate 三站 → 6 帧 --timer-clock ts → exit 0；同输入双跑 stdout
/// 逐字节相等（确定性）。钉值=语料确定性（words/symbols/notes+三引导出口；
/// E-0211 增补T/V/W/X/Y+E-0245 四族容器落码后）：〈init〉+config 至完成
/// （码 1）；**main 亦至完成码 1**（2026-11-17 K⑥ null 域消费刀：null 字面量
/// 发射 b=2=null 基型 id 落库——ForceEnumPlayers(ALL_PLAYERS, null) 实参经
/// 0x13 压栈门 kind 2≠0 过→'H' 编组原值透传 0→ForceEnumPlayers null filter
/// 免疫路径（e0245 契约）→全程 native 臂无结构化停；旧「码 6 停点」随 K⑥
/// 消费废除，e0211k6 §6 验证口径=本刀承接）；fires=0 沿守（DetectGameStarted
/// 未及——触发源域沿留不变）。
#[test]
fn bin_script_lane_double_run() {
    let map = booty_path("binscript");
    let exe = env!("CARGO_BIN_EXE_war3_game");
    let corpus = Path::new(CORPUS);
    assert!(corpus.join("war3.mpq").exists(), "缺基准语料 war3.mpq");
    let run = || {
        let out = std::process::Command::new(exe)
            .arg("--map")
            .arg(&map)
            .arg("--frames")
            .arg("6")
            .arg("--open-gate")
            .arg("--credit")
            .arg("100")
            .arg("--script")
            .arg("--corpus")
            .arg(corpus)
            .arg("--timer-clock")
            .arg("ts")
            .output()
            .expect("bin 启动");
        assert!(out.status.success(), "bin 应 exit 0：{:?}", out.status);
        String::from_utf8(out.stdout).expect("stdout UTF-8")
    };
    let first = run();
    let second = run();
    let _ = std::fs::remove_file(&map);
    assert_eq!(first, second, "双跑 stdout 逐字节相等（无墙钟确定性）");
    for needle in [
        "script: lane=installed words=45226 symbols=2241 notes=670",
        "script <init>: ok code=1 ret=0",
        "script config: ok code=1 ret=0",
        "script main: stop Preload @ 0x6f1f2020",
        "script_ticks fires=0 actions=0 errors=0",
        "game_ticks_pumped=15",
    ] {
        assert!(
            first.lines().any(|l| l.contains(needle)),
            "缺行「{needle}」：\n{first}"
        );
    }
    // Live 纪律+不可玩红线沿守（bin 报告面）。
    assert!(first.contains("sess=WaitWorld"));
    assert!(first.contains("playable=false"));
}

// ===== 8) 真实语料 × 注册族 21 全桥（2026-11-16 刀：语料引用面回归） =====

/// 三文件文本（Booty Bay 真档链：common.j/blizzard.j 自 war3.mpq `scripts\`
/// 回落，第三名自地图档——与 §6 冒烟同一装载链）。
fn booty_three_file_texts() -> [String; 3] {
    let corpus = Path::new(CORPUS);
    let mut arch = Archive::open(&corpus.join("war3.mpq")).expect("缺基准语料 war3.mpq");
    let crypt = CryptTable::new();
    let w3m = arch
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("war3.mpq 缺 (2)BootyBay.w3m");
    let tmp = std::env::temp_dir().join("entry_script_corpus_inventory.w3m");
    std::fs::write(&tmp, &w3m).expect("临时盘写地图失败");
    let store = LaneStore {
        war3: RefCell::new(arch),
        crypt,
        map: RefCell::new(MapArchive::open(&tmp).expect("HM3W 开档失败")),
    };
    let unit = boot::load_script_unit(&store, "war3map.j").expect("三文件单元");
    drop(store);
    let _ = std::fs::remove_file(&tmp);
    let text = |b: &[u8]| std::str::from_utf8(b).expect("语料 UTF-8").to_string();
    [
        text(&unit.common_j),
        text(&unit.blizzard_j),
        text(&unit.third),
    ]
}

/// 语料引用面回归：三文件内全部 `TriggerRegister*` 引用落在
/// `REGISTRATION_FAMILY` 21 表（无未建模注册名）；枚举域族与对象参数族均有
/// 真实引用；全部引用过桥一律 Ok 或结构化 Err（锚≠0——禁静默槽/禁零锚）。
#[test]
fn corpus_native_bridge_structured_inventory() {
    use war3::script_runtime::scan_source;
    use war3::script_runtime::stream_vm::{NativeBridge, Slot};
    use war3::script_runtime::tick_exec::{sig_argc, TickExecCore};
    use war3::script_runtime::trigger_events::{registration_native, EventDomain};

    let texts = booty_three_file_texts();
    let mut reg_refs: Vec<&'static str> = Vec::new();
    let mut all_refs: Vec<&'static str> = Vec::new();
    for text in &texts {
        for r in scan_source(text).native_refs {
            let name = r.entry.name;
            if !all_refs.contains(&name) {
                all_refs.push(name);
            }
            if name.starts_with("TriggerRegister") {
                assert!(
                    registration_native(name).is_some(),
                    "注册名不在 21 族表：{name}"
                );
                if !reg_refs.contains(&name) {
                    reg_refs.push(name);
                }
            }
        }
    }
    assert!(!all_refs.is_empty(), "语料 native 引用面非空");
    assert!(
        !reg_refs.is_empty(),
        "语料应引用注册族（blizzard.j 包装体）"
    );
    // 两族形态皆有真实引用（枚举域族+对象参数族）。
    use war3::script_runtime::trigger_events::REGISTRATION_FAMILY;
    for gated in [true, false] {
        assert!(
            REGISTRATION_FAMILY
                .iter()
                .any(|n| (n.domain != EventDomain::ObjectParam) == gated
                    && reg_refs.contains(&n.name)),
            "注册族引用缺形态（gated={gated}）：{reg_refs:?}"
        );
    }
    // 桥面：全引用零参过桥——Ok 或结构化 Err（锚≠0）。
    let mut core = TickExecCore::new();
    let mut ok = 0usize;
    for name in &all_refs {
        let entry = war3::jass::native(name).expect("引用名必在表");
        let args = vec![Slot { kind: 0, value: 0 }; sig_argc(entry.sig)];
        match core.try_call(name, &args) {
            Ok(_) => ok += 1,
            Err(e) => {
                assert_eq!(e.name, *name);
                assert_ne!(e.anchor, 0, "{name} 结构化拒缺锚：{e:?}");
            }
        }
    }
    assert!(ok >= 5, "实现面引用应非空（桥在档族）：Ok={ok}");
}
