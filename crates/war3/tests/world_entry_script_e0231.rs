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

mod common;
#[path = "../src/script_runtime/compiler.rs"]
mod compiler;

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use common::jass_corpus::{
    branch_depth_before, call_args_on_line, call_site_names, closure_natives, corpus_constant_rhs,
    corpus_convert, corpus_int, corpus_real, function_refs, if_depth_before, jass_functions,
    jass_native_decls, walk_calls,
};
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

/// F3 三站显式注入（bin --open-gate 同形；触发源已闭合=记录流 0x1c GameReady 类键 0x4009007f〔E-0231 沿留闭环〕）。
fn open_gate(chain: &mut WorldEntryChain, host: &mut ExecHost) {
    let desc = [0u32; DESCRIPTOR_DWORDS];
    assert!(chain.net_join(host, 0, 1, true, &desc, 1, 7).is_ok());
    assert!(chain.net_event_state3(host, 0, 1).is_ok());
    assert!(chain.net_event_playing(host, 0, 1).is_ok());
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
}

/// e2e 装配：编译→车道安装→〈init〉→handler 注册→begin_world→F3。
fn boot_chain_e2e(tag: &str, src: &str) -> (WorldEntryChain, ExecHost) {
    let (mut chain, mut host) = boot_chain_before_playing(tag, src);
    open_gate(&mut chain, &mut host);
    (chain, host)
}

fn boot_chain_before_playing(tag: &str, src: &str) -> (WorldEntryChain, ExecHost) {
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
    integer hits = 0
    timer expired = null
endglobals
function handler takes nothing returns nothing
    set hits = hits + 1
    set expired = GetExpiredTimer()
endfunction
function arm takes nothing returns nothing
    local timer t = CreateTimer()
    call TimerStart(t, 0.075, false, function handler)
endfunction
function read_hits takes nothing returns integer
    return hits
endfunction
function read_expired takes nothing returns integer
    return GetHandleId(expired)
endfunction
";
    let (mut chain, mut host) = boot_chain_before_playing("e2e_timer", src);
    // arming（main 形——宿主推进面）。
    assert!(matches!(
        chain.script_run_named("arm", false),
        Some(RunOutcome::Ran { .. })
    ));
    frames(&mut chain, &mut host, &[0, 25]);
    assert_eq!(host.game_ticks, 0, "开跑前不推进 GameTick");
    open_gate(&mut chain, &mut host);
    // 未到期帧。
    frames(&mut chain, &mut host, &[50]);
    assert!(script_tick_summaries(chain.ticks().journal())
        .iter()
        .all(|s| total(s) == 0));
    // 到期帧（due=0.075≤now=0.075）。
    frames(&mut chain, &mut host, &[75]);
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
    let hits = match chain.script_run_named("read_hits", false) {
        Some(RunOutcome::Ran { result, .. }) => result.expect("vm err").return_value,
        _ => panic!("read_hits 应运行"),
    };
    assert_eq!(hits, Some(1));
    let expired = match chain.script_run_named("read_expired", false) {
        Some(RunOutcome::Ran { result, .. }) => result.expect("vm err").return_value,
        _ => panic!("read_expired 应运行"),
    };
    assert_eq!(expired, Some(TIMER_HANDLE_BASE), "ctx 槽 5 读回");
    // 走时门与泵面：GameTick 派发+hud 刷新发生。
    assert!(host.game_ticks > 0);
    assert!(host.hud_refreshes > 0);

    frames(&mut chain, &mut host, &[100, 125, 150]);
    let Some(RunOutcome::Ran { result, .. }) = chain.script_run_named("read_hits", false) else {
        panic!("read_hits 应运行");
    };
    assert_eq!(result.expect("vm err").return_value, Some(1));
}

#[test]
fn camera_uses_only_the_local_players_assigned_start() {
    let src = "\
type player extends handle
function config takes nothing returns nothing
    call DefineStartLocation(0, 140.0, -30.0)
    call DefineStartLocation(1, -24.0, 92.0)
    call SetPlayerStartLocation(Player(0), 0)
    call SetPlayerTeam(Player(1), 1)
endfunction
function assign_local takes nothing returns nothing
    call ForcePlayerStartLocation(Player(1), 1)
endfunction
function assign_missing takes nothing returns nothing
    call SetPlayerStartLocation(Player(1), 2)
endfunction
function assign_zero takes nothing returns nothing
    call SetPlayerStartLocation(Player(1), 0)
endfunction
";
    let mut chain = mk_chain("camera_start");
    assert!(!chain.initialize_camera_from_player_start());
    let out = compile(src);
    chain
        .install_script_lane(out.words, out.symbol_names)
        .expect("装载遍");
    let run = |chain: &mut WorldEntryChain, name| {
        let Some(RunOutcome::Ran { result, .. }) = chain.script_run_named(name, false) else {
            panic!("{name} 应运行");
        };
        assert_eq!(result.expect("vm err").code, EXIT_COMPLETED);
    };

    let Some(RunOutcome::Ran { result, .. }) = chain.script_boot_config() else {
        panic!("config 应运行");
    };
    assert_eq!(result.expect("vm err").code, EXIT_COMPLETED);
    assert!(!chain.initialize_camera_from_player_start());
    assert_eq!(chain.camera_state().unwrap().target_pos, [0.0; 3]);

    run(&mut chain, "assign_local");
    assert!(chain.initialize_camera_from_player_start());
    assert_eq!(chain.camera_state().unwrap().target_pos, [-24.0, 92.0, 0.0]);

    run(&mut chain, "assign_missing");
    assert!(!chain.initialize_camera_from_player_start());
    assert_eq!(chain.camera_state().unwrap().target_pos, [-24.0, 92.0, 0.0]);

    run(&mut chain, "assign_zero");
    assert!(chain.initialize_camera_from_player_start());
    let camera = chain.camera_state().unwrap();
    assert_eq!(camera.target_pos, [140.0, -30.0, 0.0]);
    assert!(camera.pan_events.is_empty());
}

#[test]
fn script_selection_reaches_hud_from_the_correct_store_and_player() {
    use war3::entity_store::EntityStore;
    use war3::game_hud::{diff_world, world_data};
    use war3::world_entities::{ScriptUnitFacts, PLACEMENT_PENDING_FIELDS};
    use war3::world_prelude::{DooOutcomeKind, EntitySnapshot};

    let src = "\
type player extends handle
type unit extends handle
type timer extends handle
type unitstate extends handle
globals
    unit first = null
    unit second = null
endglobals
function create_units takes nothing returns nothing
    set first = CreateUnit(GetLocalPlayer(), 'u001', 0.0, 0.0, 0.0)
    set second = CreateUnit(GetLocalPlayer(), 'u002', 8.0, 0.0, 0.0)
    call SetUnitState(first, ConvertUnitState(0), 80.0)
    call SetUnitState(first, ConvertUnitState(1), 100.0)
    call SetUnitState(first, ConvertUnitState(2), 0.0)
    call SetUnitState(first, ConvertUnitState(3), 50.0)
endfunction
function change_life takes nothing returns nothing
    call SetUnitState(first, ConvertUnitState(0), 25.0)
endfunction
function choose_first takes nothing returns nothing
    call SelectUnit(first, true)
endfunction
function choose_second takes nothing returns nothing
    call SelectUnit(second, true)
endfunction
function switch_to_first takes nothing returns nothing
    call ClearSelection()
    call SelectUnit(first, true)
endfunction
function arm takes nothing returns nothing
    call TimerStart(CreateTimer(), 0.05, false, function switch_to_first)
endfunction
function remove_first takes nothing returns nothing
    call RemoveUnit(first)
endfunction
function clear_local takes nothing returns nothing
    call ClearSelection()
endfunction
";
    let (mut chain, mut host) = boot_chain_e2e("script_selection", src);
    let run = |chain: &mut WorldEntryChain, name| {
        let Some(RunOutcome::Ran { result, .. }) = chain.script_run_named(name, false) else {
            panic!("{name} 应运行");
        };
        assert_eq!(result.expect("vm err").code, EXIT_COMPLETED);
    };
    run(&mut chain, "create_units");
    let spawned = chain.world_state().script_units;
    let [first, second] = spawned.units.as_ref() else {
        panic!("应生成两个自编单位");
    };
    assert_eq!((first.owner, second.owner), (1, 1));

    let mut store = EntityStore::new();
    let other = store.instantiate_script_unit(
        i32::from_be_bytes(*b"u901"),
        ScriptUnitFacts {
            handle: 101,
            owner: 0,
            x: 0.0,
            y: 0.0,
            face: 0.0,
        },
    );
    // ID 域分离钉值（26a5e633b for_script_units）：脚本仓高位基 1<<31、普通仓
    // 0 基——同一局部序号 0 在两域指向**不同实体**。旧「跨仓同号」构造随
    // 产品 ID 域分离作废（脚本单位与地图预放置实例共用场景选集而不相交
    // 产品 ID＝正确产品面，不可为造同号恢复冲突）。decoy u901（owner 0/
    // handle 101/无 vitals 面）仍是跨仓误取检测器：误把脚本实体按局部序号
    // 投影进普通仓必命中它，正确解析必落脚本活性集（u001/owner 1）。
    assert_eq!(
        first.entity.get(),
        1 << 31,
        "脚本仓基=for_script_units id_base（首实体=基+局部序号 0）"
    );
    assert_eq!(second.entity.get(), (1 << 31) + 1, "脚本仓局部序号 1");
    assert_eq!(other.get(), 0, "普通仓 0 基（地图预放置实例域）");
    assert_ne!(first.entity, other, "同局部序号异实体（域分离）");
    let placed = EntitySnapshot {
        store,
        doo_header: None,
        placed: 1,
        rejected: Box::new([]),
        placement_pending_fields: &PLACEMENT_PENDING_FIELDS,
        doo_outcome_kind: DooOutcomeKind::Absent,
    };

    assert!(chain.select_entity(first.entity));
    let before = chain.world_state();
    // HUD 查找次序双向钉值（world_data 解析序：宿主数值 ID 入口先查前置
    // doo 仓→miss 落脚本活性集；selection_from_script 只查脚本单位）。
    // ①placed 域 id 0：克隆快照改选（world_data 纯函数投影）→前置仓路径
    //   命中（placed 面 unit=None/vitals=None，obj_id=u901）。
    let mut placed_view = before.clone();
    placed_view.selection = vec![other];
    placed_view.selection_from_script = false;
    let placed_data = world_data(&placed_view, Some(&placed));
    assert_eq!(placed_data.selection.len(), 1);
    assert!(placed_data.unresolved_selection.is_empty());
    assert_eq!(placed_data.selection[0].entity, other);
    assert_eq!(placed_data.selection[0].obj_id, *b"u901");
    assert_eq!(placed_data.selection[0].unit, None);
    assert!(placed_data.selection[0].vitals.is_none());
    // ②脚本域 id（带同一 decoy 在手）：前置仓必 miss（域不相交）→落脚本
    //   活性集——跨仓误取（按局部序号读 decoy）会得 u901，此处锚 u001。
    let previous = world_data(&before, Some(&placed));
    assert_eq!(previous.selection[0].obj_id, *b"u001");
    assert_eq!(previous.selection[0].unit, Some(*first));
    assert!(previous.selection[0].vitals.is_some());

    // 加选拒负例（可选旗门 byte[unit+0x20]&2——E-0328 §2.1）：R525 创建期
    // 供给后缺省可选（引擎创建链尾站 FUN_6f6608c0=R529 定谳④零写站 no-op，
    // 产品显式缺省承载），拒面改经 SetSelectable 产品面显式置 false 承载。
    {
        let core = &mut chain.script_exec_mut().unwrap().core;
        core.set_unit_selectable(second.handle, false);
    }
    run(&mut chain, "choose_second");
    assert!(
        !chain.world_state().selection_from_script,
        "拒绝加选保留宿主选集"
    );
    let core = &mut chain.script_exec_mut().unwrap().core;
    // 可选旗供给＝SetSelectable 产品面（拒面负例后恢复 second；first 沿
    // 创建期缺省，显式置 true 同面覆盖供给写方）。
    core.set_unit_selectable(first.handle, true);
    core.set_unit_selectable(second.handle, true);
    core.misc_ui_flow_mut()
        .selection
        .select_unit(0, second.handle, true, true, true);
    run(&mut chain, "choose_first");

    let current = chain.world_state();
    assert!(current.selection_from_script);
    assert_eq!(current.selection, [first.entity]);
    let selected = world_data(&current, Some(&placed));
    assert_eq!(selected.selection[0].unit, Some(*first));
    let vitals = selected.selection[0].vitals.expect("选中单位的生命和法力");
    assert_eq!((vitals.life, vitals.max_life), (Some(80.0), Some(100.0)));
    assert_eq!((vitals.mana, vitals.max_mana), (Some(0.0), Some(50.0)));
    // 换选差分＝placed 域实体 0 → 脚本域实体 1<<31（真实两域换选；旧
    // 「同号换解析域」差分随 ID 域分离作废）。
    let delta = diff_world(
        Some(&before.hud),
        Some(&placed_data),
        &current.hud,
        &selected,
    );
    assert_eq!(&*delta.selection_removed, &[other]);
    assert_eq!(&*delta.selection_added, &[first.entity]);
    assert!(!delta.selection_cleared);

    run(&mut chain, "change_life");
    let changed = chain.world_state();
    let updated = world_data(&changed, Some(&placed));
    assert_eq!(updated.selection[0].vitals.unwrap().life, Some(25.0));
    let delta = diff_world(Some(&current.hud), Some(&selected), &changed.hud, &updated);
    assert_eq!(&*delta.selected_vitals_changed, &[first.entity]);
    assert!(delta.selection_added.is_empty() && delta.selection_removed.is_empty());

    assert!(chain.select_entity(second.entity));
    let switched = world_data(&chain.world_state(), Some(&placed));
    assert_eq!(switched.selection[0].unit, Some(*second));
    assert!(switched.selection[0].vitals.is_none());
    run(&mut chain, "arm");
    frames(&mut chain, &mut host, &[0, 25]);
    assert_eq!(chain.selection().ids(), [second.entity]);
    frames(&mut chain, &mut host, &[50]);
    assert_eq!(chain.selection().ids(), [first.entity]);
    assert!(chain.world_state().selection_from_script);

    run(&mut chain, "remove_first");
    assert!(chain.selection().is_empty());
    run(&mut chain, "choose_second");
    assert_eq!(chain.selection().ids(), [second.entity]);
    run(&mut chain, "clear_local");
    assert!(chain.selection().is_empty());
    assert!(chain.world_state().selected_unit_vitals.is_empty());
    let core = &chain.script_exec_mut().unwrap().core;
    assert_eq!(
        core.misc_ui_flow().selection.selected_units(0),
        [second.handle]
    );
    assert!(core.misc_ui_flow().selection.selected_units(1).is_empty());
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
    // 触发器两枚 kind＝类型级来源（E-0211 增补Z C8：域对象 q 表项 0／1，非逐触发
    // 量）——旧锚「eval kind 双字段=显式输入（默认 0）」作废，本测试不再注入。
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

// ===== 3) P②（旧锚改注）：条件函数＝链级真求值并放行动作 =====
//
// **旧锚改注（E-0211 增补Z C2／C6，2026-12-05）**：原断言「条件在档＝分发站
// EvalBlocked@0x6f278bb0、零动作执行」是 P② 时代「条件在档＝结构化停」的产品
// 面形状，被增补Z 闭合的 CFilterFunc 叶求值体（`FUN_6f1e04c0`：门序→调 VM→
// `EAX=(状态码==1)?出参:0`）推翻——折算环只读叶值、不自带停点。产品自本刀起
// fire 路径（VM 外）以域层 realm 同步调码求条件叶（`tick_exec::boolexpr_eval`）；
// 「链级红线不静默」改由条件函数自身失败＝journal `ConditionRun` 行承载（见
// `battle_boolexpr_e0211::domain_fire_evaluates_conditions_for_real`）。

#[test]
fn condition_evaluates_for_real_at_chain_level() {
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
    let _t = *triggers.last().unwrap();
    // due=0.02：ts=25（now=0.025）到期=末帧（last_script_ticks=末帧语义）。
    frames(&mut chain, &mut host, &[0, 25]);
    // 分发站＝Fired 且评估通过（条件函数 cond 同步调码返 true→叶 1→AND 折算 1）。
    let fired = chain
        .last_script_ticks()
        .iter()
        .flat_map(|t| &t.fires)
        .find(|f| matches!(f.dispatch, Some(DispatchOutcome::Fired(_))))
        .expect("条件真→点火");
    let Some(DispatchOutcome::Fired(report)) = &fired.dispatch else {
        panic!("分发站结果：{:?}", fired.dispatch)
    };
    assert!(
        report.kind_gate_open && report.evaluated && report.eval_passed,
        "{report:?}"
    );
    assert_eq!(fired.action_runs.len(), 1, "动作环真跑（条件不再结构化停）");
    let hits = match chain.script_run_named("read_hits", false) {
        Some(RunOutcome::Ran { result, .. }) => result.expect("vm err").return_value,
        _ => panic!(),
    };
    assert_eq!(hits, Some(1), "条件真＝动作执行");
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
    // scripts\ 回落自 war3.mpq+第三名 war3map.j 自地图档）。语料身份＝war3.mpq
    // **被覆盖份**（RoC 时代 common.j/blizzard.j，非 E-0130 生效覆盖序
    // War3Patch 份；`game_client_script.rs` 记生效链哈希 0x8dca_80b4 必异）——
    // 下文 main 出口的推导一律按本车道语料机械展开（GREEN-W 2026-12-03）。
    let unit = boot::load_script_unit(&store, "war3map.j").expect("三文件单元");
    assert_eq!(unit.chain_hash, 0x7f53_602d, "哈希链锚（在档钉值）");
    let text = |b: &[u8]| {
        std::str::from_utf8(b)
            .expect("语料 UTF-8（E-0211 钉定）")
            .to_string()
    };
    let (common_j_text, blizzard_text, map_text) = (
        text(&unit.common_j),
        text(&unit.blizzard_j),
        text(&unit.third),
    );
    let opts = CompileOptions {
        is_native: &|n| war3::jass::native(n).is_some(),
    };
    let out = compile_unit(
        &[
            SourceFile {
                name: "common.j",
                text: &common_j_text,
            },
            SourceFile {
                name: "blizzard.j",
                text: &blizzard_text,
            },
            SourceFile {
                name: "war3map.j",
                text: &map_text,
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
    // ── main 出口重锚（GREEN-W 2026-12-03）────────────────────────────────────
    // 被作废读法：`NativeUnsupported { name: "Preload", anchor: 0x6f1f_2020 }`（941bb0f0
    // 引入）——R80（22f6196b，E-0328 M5）Preload 族入桥后不再停。该停点只有本车道
    // 语料可达：上记 war3.mpq 被覆盖份 blizzard.j 的 MeleeStartingUnits 有
    // Preload(…)×11＋PreloadEnd(0.5)；生效档（War3Patch）无 `Preload` native 调用。
    // 下列期望全部由「证据契约×本车道语料机械展开」推出，不抄实跑读数。
    //
    // 出口码 1（EXIT_COMPLETED）：
    //   ① E-0269 §1 点火链——melee 武装 main 内同步完成：main 尾二
    //      InitCustomTriggers→RunInitializationTriggers→ConditionalTriggerExecute
    //      →TriggerEvaluate→TriggerExecute→动作环八链；
    //   ② E-0269 §4 消费桥——新触发器根 kind∈{2,6}＝AND 折算，零条件快路径＝true
    //      ⇒ConditionalTriggerExecute 的 `if` 放行（55bbab79 旧「完成码 1」是
    //      kind=0 武装休眠态下的读数，不可复用）；
    //   ③ E-0269 §9①——Booty main 全程码 1 的**条件**＝八链 native 全臂；条件以
    //      「main 同步路径闭包 ∪ 八链闭包」×「桥级当下 TableUnsupported 名集」
    //      零交集现场机械核（取证缺口非空即此处红——出口断言不至盲红）；
    //   ④ 取径——本车道零会话域注入：E-0245 §3 槽状态缺省 EMPTY、E-0269 增补段
    //      IsPlayerObserver 缺省 false ⇒StartingResources／ClearExcessUnits／
    //      StartingAI 与 InitVictoryDefeat 的 PLAYING 支全不走，StartingUnits 只走
    //      Preload 段（后置断言逐项承此）。
    // 派发数（`dispatched`）：op 预算对账面——main 调用局部的取指计数，含全部嵌套
    // JASS 帧的动态路径、不含 0x15 尾重入环（stream_vm.rs）；无证据契约可机械推出
    // 精确值，**不设锚**，读数入任务记录。`return_value` 同理不入锚。
    let natives = jass_native_decls(&common_j_text);
    let mut funcs: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for t in [&common_j_text, &blizzard_text, &map_text] {
        for (name, body) in jass_functions(t) {
            funcs.entry(name).or_insert(body);
        }
    }
    let max_players = corpus_int(&blizzard_text, "bj_MAX_PLAYERS");
    // 动作环根名自语料接线机械取：E-0269 §1——InitTrig_Melee_Initialization＝
    // CreateTrigger()＋TriggerAddAction(gg_trg_Melee_Initialization, function X)。
    let action_roots: Vec<String> = funcs["InitTrig_Melee_Initialization"]
        .iter()
        .flat_map(|l| function_refs(l))
        .map(str::to_string)
        .collect();
    assert_eq!(
        action_roots,
        ["Trig_Melee_Initialization_Actions"],
        "E-0269 §1 接线（语料 function 引用边）"
    );
    let sync_path = closure_natives("main", &funcs, &natives);
    let eight_chains = closure_natives(&action_roots[0], &funcs, &natives);
    let unsupported: BTreeSet<&str> = common::native_ledger::table_unsupported()
        .iter()
        .map(|s| s.name)
        .collect();
    let gap: Vec<String> = sync_path
        .union(&eight_chains)
        .filter(|n| unsupported.contains(n.as_str()))
        .cloned()
        .collect();
    eprintln!(
        "main 出口前提：同步路径闭包 {} native／八链闭包 {} native／桥级 TableUnsupported {} 名／交集 {} 名",
        sync_path.len(),
        eight_chains.len(),
        unsupported.len(),
        gap.len()
    );
    assert!(
        gap.is_empty(),
        "取证缺口——闭包×台账非零交集，E-0269 §9①「八链 native 全臂」不成立：{gap:?}"
    );
    // 世界单位集基数：main 前记数（〈init〉/config 带不建单位），后置断言⑥比
    // 「基数＋CreateAllUnits 建单位调用处数」。
    let units_before_main = chain
        .script_exec_mut()
        .expect("车道在场")
        .core
        .world_unit_count();
    let main_exit = match chain.script_run_named("main", false) {
        Some(RunOutcome::Ran {
            result: Ok(exit), ..
        }) => exit,
        other => panic!("main 应至完成码 1（八链武装态零结构化停）：{other:?}"),
    };
    assert_eq!(main_exit.code, EXIT_COMPLETED, "E-0269 §1/§4/§9①");
    eprintln!(
        "main 出口读数（不入锚）：dispatched={} return_value={:?}",
        main_exit.dispatched, main_exit.return_value
    );
    // 「非条件路径」＝只沿 `if` 块之外的调用边走（JASS `loop` 体至少执行一轮，不计
    // 条件）；`fn_sites`／`path_sites`＝顶层语句里的 native 调用处数（语料机械数）。
    let top_level = |body: &[String], line: &str| if_depth_before(body, line) == 0;
    let unconditional_fns = |root: &str| walk_calls(root, &funcs, &natives, &top_level).0;
    let main_fns = unconditional_fns("main");
    let chain_fns = unconditional_fns(&action_roots[0]);
    let fn_sites = |fname: &str, native: &str| -> usize {
        funcs[fname]
            .iter()
            .filter(|l| top_level(&funcs[fname], l))
            .flat_map(|l| call_site_names(l))
            .filter(|n| *n == native)
            .count()
    };
    let path_sites = |fns: &BTreeSet<String>, is: &dyn Fn(&str) -> bool| -> usize {
        fns.iter()
            .filter_map(|f| funcs.get(f))
            .flat_map(|body| {
                body.iter()
                    .filter(move |l| top_level(body, l))
                    .flat_map(|l| call_site_names(l))
            })
            .filter(|n| is(n))
            .count()
    };
    // ── 四族容器钉值逐项判依据（E-0245 §2–§7 验收输入/预期）──────────────────
    // 旧钉量于「停 Preload」之后（941bb0f0）；停点之后新执行的段＝MeleeStartingUnits
    // 余部〔Preload×10＋PreloadEnd＋全 EMPTY 环〕→MeleeStartingAI〔全 EMPTY 不走〕
    // →MeleeInitVictoryDefeat〔全 EMPTY 走 else：bj_ 全局写＋IsPlayerObserver×12
    // 缺省 false＋TimerStart×1〕——不触联盟/玩家状态/Filter/Force/Rect/槽位/速度/
    // 版本域，故各项**值不变**；依据由「实测」改注为证据+语料机械推出（GREEN-W
    // 2026-12-03 复核）。例外两项重钉：Filter（旧注「源 7」属生效档，本车道源 6）、
    // 科技域（停点后 MeleeStartingHeroLimit 已写域，旧注「无写方」不再成立）。
    {
        use war3::script_runtime::tick_exec::FORCE_HANDLE_BASE;
        let exec = chain.script_exec_mut().expect("车道在场");
        let core = &mut exec.core;
        let (nv, na) = (
            corpus_int(&blizzard_text, "bj_PLAYER_NEUTRAL_VICTIM"),
            corpus_int(&common_j_text, "PLAYER_NEUTRAL_AGGRESSIVE"),
        );
        let passive = corpus_convert(&common_j_text, "ALLIANCE_PASSIVE");
        // ── 联盟族（E-0245 §2 契约＋验收输入/预期；ConfigureNeutralVictim 语料与
        // 生效档逐字同）：i∈0..bj_MAX_PLAYERS 各 SetPlayerAlliance(NV, i, PASSIVE,
        // true)＋(i, NV, PASSIVE, false)；尾 (NV, 中立敌对, PASSIVE, true)＋(中立
        // 敌对, NV, PASSIVE, true)⇒源玩家域根 type0 单元掩码按调用序置/清（清位支
        // 惰建）。八链不触联盟域（ShareEverythingWithTeamAI 在 COMPUTER＋PLAYING
        // 门内）。
        let expect_nv_mask = (1u32 << na) | ((1u32 << max_players) - 1);
        assert_eq!(
            core.alliance_mask(nv, passive),
            expect_nv_mask,
            "NV→0..11 环置位＋→中立敌对尾置位：E-0245 §2"
        );
        for i in 0..max_players {
            assert_eq!(
                core.alliance_mask(i, passive),
                0,
                "玩家 {i}→NV 清位（清位支惰建后掩码 0）：E-0245 §2"
            );
        }
        assert_eq!(
            core.alliance_mask(na, passive),
            1 << nv,
            "中立敌对→NV 置位：E-0245 §2"
        );
        assert_eq!(
            core.alliances_len() as i32,
            max_players + 2,
            "清位惰建源＋NV＋中立敌对＝type0 单元数：E-0245 §2 惰建"
        );
        // ── 玩家状态（E-0245 §6）：SetPlayerState(NV, GIVES_BOUNTY, 0)——param<0x1a
        // 门、7∉{0xf,0x10} 不×10、∉{1,2} 不钳⇒原值 0。MeleeStartingResources 仅
        // PLAYING 槽写 GOLD/LUMBER（本车道全 EMPTY＝不走，E-0245 §3）。
        assert_eq!(
            core.player_state(
                nv,
                corpus_convert(&common_j_text, "PLAYER_STATE_GIVES_BOUNTY")
            ),
            Some(0),
            "SetPlayerState(NV,7,0) 原值：E-0245 §6"
        );
        // ── Filter（E-0245 §7：每调经 code-id 缓存节点＋新借出实例＋句柄注册＝每调
        // 一句柄）：处数由语料机械数出。旧注「×6／源 7——第七 LivingPlayerUnitsOfTypeId
        // -Filter 被编译器丢弃」是生效档车道（War3Patch blizzard.j 7 处）的缘由，本
        // 车道 war3.mpq 被覆盖份 InitBlizzardGlobals 恰 6 处——值同而依据改注。
        let filter_calls = fn_sites("InitBlizzardGlobals", "Filter");
        assert!(
            filter_calls > 0 && !eight_chains.contains("Filter"),
            "八链闭包不含 Filter"
        );
        assert_eq!(
            core.filterfuncs().len(),
            filter_calls,
            "InitBlizzardGlobals 各处 Filter 各一句柄：E-0245 §7"
        );
        // ── Force（E-0245 §5）：InitBlizzardGlobals i∈0..bj_MAX_PLAYER_SLOTS(16)
        // CreateForce＋ForceAddPlayer(force_i, Player(i))⇒掩码 bit i（FUN_6f209e10：
        // mask|1<<(玩家槽&31)）；末只 bj_FORCE_ALL_PLAYERS 经 ForceEnumPlayers(…, null)
        // 清零重建——枚举核 i∈0..15 过 [player+0x270]≠0 槽状态门才置位，本车道零
        // 注入＝全 EMPTY（E-0245 §3）⇒掩码 0（旧注「实测钉值」改由 §3/§5 推出）。
        // 八链不触 Force 域。
        let max_slots = corpus_int(&blizzard_text, "bj_MAX_PLAYER_SLOTS");
        assert_eq!(
            core.forces().len() as i32,
            max_slots + 1,
            "槽环＋ALL_PLAYERS：E-0245 §5"
        );
        for i in 0..max_slots {
            assert_eq!(
                core.forces().get(&(FORCE_HANDLE_BASE + i)).map(|r| r.mask),
                Some(1 << i),
                "bj_FORCE_PLAYER[{i}] 单成员位：E-0245 §5"
            );
        }
        assert_eq!(
            core.forces()
                .get(&(FORCE_HANDLE_BASE + max_slots))
                .map(|r| r.mask),
            Some(0),
            "ALL_PLAYERS 槽状态门空重建＝0：E-0245 §3/§5"
        );
        // ── 八链非条件路径不触四族/读侧写域（语料机械核）：下列写 native 在八链非
        // 条件路径函数的顶层语句里零调用处——条件支（PLAYING/COMPUTER 门内）由
        // E-0245 §3 缺省 EMPTY 判不走。本节各项「值不变」据此成立。
        let domain_writes = [
            "SetPlayerAlliance",
            "SetPlayerState",
            "Filter",
            "CreateForce",
            "ForceAddPlayer",
            "ForceRemovePlayer",
            "ForceEnumPlayers",
            "Rect",
            "SetAllItemTypeSlots",
            "SetAllUnitTypeSlots",
            "SetGameSpeed",
        ]
        .into_iter()
        .filter(|n| path_sites(&chain_fns, &|x| x == *n) > 0)
        .collect::<Vec<_>>();
        assert!(
            domain_writes.is_empty(),
            "八链非条件路径触四族/读侧写域：{domain_writes:?}"
        );
        // ── Rect（E-0245 §4 验收输入/预期）：main 非条件路径上各处 Rect 调用各建一
        // 句柄（InitMapRects 的 bj_mapInitialPlayableArea＋
        // GetCurrentCameraBoundsMapRectBJ 的纯四界直取）。
        let rect_sites = path_sites(&main_fns, &|n| n == "Rect");
        assert!(rect_sites > 0, "main 非条件路径应有 Rect 调用（语料）");
        assert_eq!(
            core.rects().len(),
            rect_sites,
            "各处 Rect 各一句柄：E-0245 §4"
        );
        // ── 科技域（重钉；E-0245 §6：SetPlayerTechMaxAllowed＝per-tech 记录 GetOrAdd
        // ＋[记录+0x18]=max）：InitSummonableCaps 与 MeleeStartingHeroLimit（停点之后
        // 才执行）两环的 SetPlayerTechMaxAllowed 实参（tech、上限常量）自语料抽取；
        // 环界＝bj_MAX_PLAYERS。旧钉「'Rhrt' 无写方」依赖旧停点叙述（停点后本域已
        // 写），撤。
        let tech_cap = |fname: &str| -> (i32, i32) {
            let body = &funcs[fname];
            let line = body
                .iter()
                .find(|l| call_site_names(l).contains(&"SetPlayerTechMaxAllowed"))
                .unwrap_or_else(|| panic!("{fname} 无 SetPlayerTechMaxAllowed"));
            let args = call_args_on_line(line, "SetPlayerTechMaxAllowed");
            let tech: [u8; 4] = args[1]
                .trim_matches('\'')
                .as_bytes()
                .try_into()
                .expect("fourcc 字面量");
            let limit = args[2]
                .parse::<i32>()
                .unwrap_or_else(|_| corpus_int(&blizzard_text, args[2]));
            (i32::from_be_bytes(tech), limit)
        };
        let (summon_tech, summon_cap) = tech_cap("InitSummonableCaps");
        let (hero_tech, hero_cap) = tech_cap("MeleeStartingHeroLimit");
        for slot in 0..max_players {
            assert_eq!(
                core.tech_max_allowed(slot, summon_tech),
                Some(summon_cap),
                "InitSummonableCaps：E-0245 §6"
            );
            assert_eq!(
                core.tech_max_allowed(slot, hero_tech),
                Some(hero_cap),
                "MeleeStartingHeroLimit：E-0245 §6"
            );
        }
        // 同环 12×ReducePlayerTechMaxAllowed(英雄类型 tech, 1) 的落点**不入锚**：其分支
        // 读 GetPlayerTechMaxAllowed（0x6f1e41c0）——缺记录时的返回值证据未闭
        // （E-0253 §9 #4「核未逐沿留」：min(FUN_6f6ad2e0 全局上限, FUN_6f2486e0 记录
        // 值)）＝未决，登记任务记录。
        //
        // ── 槽位/速度/版本读侧（E-0245 §8）：main 同步路径与八链闭包均不含
        // SetAllItemTypeSlots/SetAllUnitTypeSlots/SetGameSpeed（war3.mpq 被覆盖份
        // InitBlizzard 无 InitNeutralBuildings；语料机械核）⇒三域保持缺省——
        // GetGameSpeed＝byte(host+0x47)、VersionGet＝[0x6fb592f0] 均只读，写方＝
        // 装载/大厅域沿留；槽状态＝显式输入面零注入（E-0245 §3）——ALL_PLAYERS 掩码 0
        // 与八链 PLAYING 支不走的共同缘由。
        for name in ["SetAllItemTypeSlots", "SetAllUnitTypeSlots", "SetGameSpeed"] {
            assert!(
                !sync_path.contains(name) && !eight_chains.contains(name),
                "{name} 不在 main 路径闭包"
            );
        }
        let host = core.map_host();
        assert_eq!(
            host.item_type_slots, None,
            "槽位布局域：E-0245 §8 记录形、本路径无调用"
        );
        assert_eq!(host.game_speed, None, "GetGameSpeed 只读无写方：E-0245 §8");
        assert_eq!(host.version, None, "VersionGet 只读无写方：E-0245 §8");
        assert_eq!(host.slot_states.len(), 0, "槽状态零注入：E-0245 §3");
    }
    // ── Post-Preload 段后置（旧停点之后首次可达的面；逐项「证据×语料」推出）────
    {
        use war3::script_runtime::stream_vm::{NativeBridge, Slot};
        use war3::script_runtime::tick_exec::TriggerJournalOp;
        use war3::script_runtime::trigger_host::TrigObj;
        let exec = chain.script_exec_mut().expect("车道在场");
        let melee_trig = exec
            .global("gg_trg_Melee_Initialization")
            .expect("Melee 触发器全局应已初始化")
            .value;
        let is_single_player = exec
            .global("bj_isSinglePlayer")
            .expect("全局应已初始化")
            .value;
        let core = &mut exec.core;
        let i = |v: i32| Slot {
            kind: war3::jass::slot_kind::INTEGER,
            value: v,
        };
        // ① Preload 族（E-0328 §5.3／M5／消费注记一增补一第 2·3 条）：MeleeStartingUnits
        //    的 Preload(…) 各实参全 .mdx 过后缀门入内存队列（requests＝实参原样、
        //    序＝调用序、rejected=0）；PreloadEnd(t)＝mulss 1000.0f→CRT 转整 __ftoui3
        //    ⇒t×1000 向零截断，写同一槽 [mgr+0x10]（timeout_ms）。期望队列与 t 均
        //    自语料 MeleeStartingUnits 体机械抽取；语料路径零 PreloadStart/EndEx/
        //    Refresh/Gen* 调用⇒对应域保持缺省。
        let starting_units = &funcs["MeleeStartingUnits"];
        let preload_args: Vec<String> = starting_units
            .iter()
            .filter(|l| call_site_names(l).contains(&"Preload"))
            .map(|l| {
                assert_eq!(
                    branch_depth_before(starting_units, l),
                    0,
                    "Preload 调用在 MeleeStartingUnits 顶层（取径上）"
                );
                call_args_on_line(l, "Preload")[0]
                    .trim_matches('"')
                    .replace("\\\\", "\\")
            })
            .collect();
        let preload_end_t: f32 = starting_units
            .iter()
            .find(|l| call_site_names(l).contains(&"PreloadEnd"))
            .map(|l| call_args_on_line(l, "PreloadEnd")[0])
            .expect("MeleeStartingUnits 内 PreloadEnd 调用")
            .parse()
            .expect("PreloadEnd 实参 real 字面量");
        for name in [
            "PreloadStart",
            "PreloadEndEx",
            "PreloadRefresh",
            "PreloadGenClear",
            "PreloadGenEnd",
            "PreloadGenStart",
        ] {
            assert!(
                !sync_path.contains(name) && !eight_chains.contains(name),
                "{name} 不在 main 路径闭包"
            );
        }
        let preload = &core.misc_ui_flow().preload;
        assert!(
            !preload_args.is_empty(),
            "语料 MeleeStartingUnits 应有 Preload 调用"
        );
        assert_eq!(
            preload.requests, preload_args,
            "Preload 内存队列＝语料实参序：E-0328 M5"
        );
        assert_eq!(preload.rejected, 0, "实参全过后缀门：E-0328 §5.3");
        assert_eq!(
            preload.timeout_ms,
            Some((preload_end_t * 1000.0) as i32),
            "PreloadEnd(t)：E-0328 消费注记一增补一第 2 条"
        );
        assert_eq!(
            (
                preload.refresh_passed,
                preload.gen_filename.as_deref(),
                preload.generated_script.as_deref()
            ),
            (None, None, None),
            "语料零 PreloadRefresh/PreloadGen* 调用"
        );
        // ② MeleeStartingVisibility：SetFloatGameState(GAME_STATE_TIME_OF_DAY,
        //    bj_MELEE_STARTING_TOD)——E-0253 §9 #1（格选址＋float setter，库 E-0248）；
        //    读回 GetFloatGameState(2)＝格面（E-0211 X 臂 ==2 特例）。
        let tod_state = corpus_convert(&common_j_text, "GAME_STATE_TIME_OF_DAY");
        let tod = core
            .try_call("GetFloatGameState", &[i(tod_state)])
            .expect("GetFloatGameState 在档");
        assert_eq!(
            f32::from_bits(tod.value as u32),
            corpus_real(&blizzard_text, "bj_MELEE_STARTING_TOD"),
            "MeleeStartingVisibility 写昼夜格：E-0253 §9 #1"
        );
        // ③ MeleeGrantHeroItems：i∈0..bj_MAX_PLAYERS 各 CreateTrigger＋
        //    TriggerRegisterPlayerUnitEvent(trig, Player(i), EVENT_PLAYER_UNIT_TRAIN_
        //    FINISH, filter)＋TriggerAddAction——注册键＝事件值＋0x80200（E-0269 §8
        //    「Trained 键＝0x80222」；E-0211 Y 键式）⇒互异触发器数＝bj_MAX_PLAYERS；
        //    InitVictoryDefeat 的注册支全在 PLAYING 门内（不走）。
        let trained_key =
            0x80200 + corpus_convert(&common_j_text, "EVENT_PLAYER_UNIT_TRAIN_FINISH");
        let trained: BTreeSet<i32> = core
            .registry
            .registered_for(trained_key as u32)
            .into_iter()
            .collect();
        assert_eq!(
            trained.len() as i32,
            max_players,
            "MeleeGrantHeroItems 每玩家一只 TRAIN_FINISH 触发器：E-0269 §8"
        );
        // ④ Melee 触发器（E-0269 §1 接线／§3 评估链）：零条件、单动作；聚合器七槽表
        //    全支写 [trig+0x74]＝折算值（零条件 AND 折算＝true⇒1）；TriggerEvaluate
        //    本 native 无点火头 ++（[+0x58] 不动）；**TriggerExecute 两计数各 ++**
        //    （E-0211 增补Z Z7／E9：压槽 2→evalCount++→execCount++→动作环，不评
        //    条件——**旧锚改注 2026-12-05**：原断言「TriggerExecute 不经 fire 站⇒
        //    两计数保持 0」出自 E-0269 §3，被增补Z 真字节 E9 推翻）；journal 恰一条
        //    ReentrantDrain 携 1 进入字＝动作环经 VM 0x15 尾重入排空真跑。
        match core.host.object(melee_trig) {
            Some(TrigObj::Trigger {
                conditions,
                actions,
                eval_count_058,
                exec_count_05c,
                last_result_074,
                ..
            }) => {
                assert!(conditions.is_empty(), "零条件（E-0269 §1）");
                assert_eq!(actions.len(), 1, "单动作（E-0269 §1）");
                assert_eq!(*eval_count_058, 1, "TriggerExecute evalCount++（增补Z C6）");
                assert_eq!(*exec_count_05c, 1, "TriggerExecute execCount++（增补Z C6）");
                assert_eq!(*last_result_074, 1, "零条件 AND 折算＝true（E-0269 §3/§4）");
            }
            other => panic!("Melee 触发器对象应 在场：{other:?}"),
        }
        let drains: Vec<usize> = core
            .trigger_journal()
            .iter()
            .filter_map(|e| match &e.op {
                TriggerJournalOp::ReentrantDrain { entries } => Some(entries.len()),
                _ => None,
            })
            .collect();
        assert_eq!(drains, vec![1], "动作环单条重入排空（E-0269 §1）");
        // ⑤ 族1 挂载（语料机械数＋机械判「在取径顶层」）：main 途经函数体内
        //    TimerStart/TriggerRegisterTimerEvent 调用处——DetectGameStarted 的
        //    TimerStart(bj_gameStartedTimer, bj_GAME_STARTED_THRESHOLD, false, …)
        //    （InitBlizzard 带内）与 MeleeInitVictoryDefeat 环后的
        //    TimerStart(CreateTimer(), t, false, function MeleeTriggerActionAllianceChange)
        //    ——各处实参自语料抽取；族1 到期＝族当前时刻(0.0，未驱动帧)＋timeout、
        //    周期位＝第三实参（E-0231 事实J/K；journal Family1Armed 边）。比较按
        //    多重集（静态闭包不携带调用序）。
        let reachable: BTreeSet<String> = walk_calls("main", &funcs, &natives, &|_, _| true)
            .0
            .union(&walk_calls(&action_roots[0], &funcs, &natives, &|_, _| true).0)
            .cloned()
            .collect();
        let mut expected_armed: BTreeSet<(u32, bool)> = BTreeSet::new();
        for f in &reachable {
            let Some(body) = funcs.get(f) else {
                continue;
            };
            for line in body {
                let names = call_site_names(line);
                if !names
                    .iter()
                    .any(|n| matches!(*n, "TimerStart" | "TriggerRegisterTimerEvent"))
                {
                    continue;
                }
                assert_eq!(
                    names.first().copied(),
                    Some("TimerStart"),
                    "{f}：族1 挂载形态＝语句级 TimerStart 调用"
                );
                assert_eq!(
                    branch_depth_before(body, line),
                    0,
                    "{f}：TimerStart 在取径顶层（不在 if/loop 内）"
                );
                let args = call_args_on_line(line, "TimerStart");
                // timeout 实参＝real 字面量或语料 real 常量名（`bj_GAME_STARTED_THRESHOLD`）。
                let t: f32 = args[1].parse::<f32>().unwrap_or_else(|_| {
                    corpus_constant_rhs(&blizzard_text, args[1])
                        .parse()
                        .expect("timeout 常量 real 字面量")
                });
                expected_armed.insert((t.to_bits(), args[2] == "true"));
            }
        }
        let armed: BTreeSet<(u32, bool)> = core
            .trigger_journal()
            .iter()
            .filter_map(|e| match &e.op {
                TriggerJournalOp::Family1Armed { due, periodic, .. } => {
                    Some((due.to_bits(), *periodic))
                }
                _ => None,
            })
            .collect();
        assert!(
            !expected_armed.is_empty(),
            "语料 main 途经函数应有顶层 TimerStart 调用"
        );
        assert_eq!(
            armed, expected_armed,
            "族1 挂载集合＝语料取径上的 TimerStart 实参：E-0231 事实J/K"
        );
        // ⑥ 世界单位集（E-0211 Y／E-0253 §3：CreateUnit＝玩家解析门过即建一条单位
        //    记录）：CreateAllUnits 在 main 非条件路径上，其非条件路径（`if` 块之外）
        //    的建单位调用处全部执行；八链非条件路径零建/删单位调用（建/删全在
        //    PLAYING 门等条件支内——E-0245 §3 缺省 EMPTY 判不走）⇒main 后单位数＝
        //    main 前基数＋机械数出的建单位调用处数（Booty Bay＝59，与 E-0253 doo
        //    对拍 59/75 同源）。
        let is_unit_write = |n: &str| {
            matches!(
                n,
                "CreateUnit"
                    | "CreateUnitAtLoc"
                    | "CreateBlightedGoldmine"
                    | "CreateCorpse"
                    | "RemoveUnit"
            )
        };
        assert!(
            main_fns.contains("CreateAllUnits"),
            "CreateAllUnits 在 main 非条件路径（语料）"
        );
        let created = path_sites(&unconditional_fns("CreateAllUnits"), &is_unit_write);
        assert!(
            created > 0,
            "CreateAllUnits 非条件路径应有建单位调用（语料）"
        );
        let unit_writes = path_sites(&chain_fns, &is_unit_write);
        assert_eq!(
            unit_writes, 0,
            "八链非条件路径零建/删单位调用（语料机械核）"
        );
        assert_eq!(
            core.world_unit_count(),
            units_before_main + created,
            "main 后世界单位数＝基数＋CreateAllUnits 建单位调用处数：E-0253 §3"
        );
        // ⑦ bj_isSinglePlayer：InitBlizzardGlobals 计 userControlledPlayers
        //    （controller==USER ∧ slotState==PLAYING）——config 后 0/1 槽 controller=0
        //    （上钉）而槽状态全 EMPTY⇒计数 0⇒(0==1)=false。
        assert_eq!(is_single_player, 0, "非单机判定（E-0245 §3 缺省 EMPTY）");
    }
    let _ = std::fs::remove_file(&tmp);
}

// ===== 7) bin 级真档 e2e：war3_game --script 车道双跑同输出（钉值） =====

/// 正式 headless 入口实跑：Booty Bay 真档 → 车道编译安装（三文件单元）→
/// begin_world → 〈init〉/config/main 引导（结构化停如实报告——禁静默红线）
/// → --open-gate 三站 → 6 帧 --timer-clock ts → exit 0；同输入双跑 stdout
/// 逐字节相等（确定性）。钉值=语料确定性（words/symbols/notes+三引导出口；
/// E-0211 增补T/V/W/X/Y+E-0245 四族容器落码后）：〈init〉+config 至完成
/// （码 1）；main 同至完成码 1（GREEN-W 2026-12-03 重锚：R80 Preload 族入桥后
/// 八链全臂——出口码的推导、机械前提与后置逐项见 §6 冒烟测「main 出口重锚」注，
/// bin 面只钉报告行；旧针 `stop Preload @ 0x6f1f2020` 作废，`ret=` 与派发数
/// 非证据契约量不入针）；fires=0 沿守（DetectGameStarted 未及——触发源域
/// 沿留不变）。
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
        // words 45222→46870＝2026-12-17 252e43467 K⑥ 实参位扩面：callee real
        // 形参×非折叠实参发射原位 0x17（NodeCast FUN_6f7e9510）每条 2 字
        // ＝+826×2；另两处负整字面量 real 实参走 K⑥ parse_rhs_expr 折叠
        // （0x0c(b=4)+0x25 两条→单条 0x0c(b=5)）＝−4。基 45222（2026-12-04
        // K⑥ 字面量刀钉）经 b93351948 编译器在本语料现编译直证相等；全账
        // 46870=45222+1652−4，直方图差仅 0x17(+826)/0x25(−2) 两族，
        // symbols=2241/notes=670 不变＝函数/记录面零变化（双编译器探针
        // 机械对拍 2026-12-23，读数见 .zcode/plans/p2-script-w.md）。
        "script: lane=installed words=46870 symbols=2241 notes=670",
        "script <init>: ok code=1 ret=0",
        "script config: ok code=1 ret=0",
        "script main: ok code=1",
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

/// E-0342 槽记录带链级供给面（`install_slot_record_band` × `install_script_lane`）：
/// 未供给＝槽状态缺省 EMPTY（禁用本地玩家句柄/地图玩家数/会话状态模拟）；
/// 先供给后装车道与先装车道后供给两条路径都投影到脚本执行域，重装车道自动重放。
/// 语料：Booty Bay 真档会话（`mk_chain`；会话本身不带 9B 槽记录带，供给带＝
/// 调用方显式提供的原版字段向量）。
#[test]
fn slot_record_band_supply_replays_with_script_lane() {
    use war3::glue::teamsetup::SlotRecord9B;
    use war3::script_runtime::stream_vm::{NativeBridge, Slot};
    use war3::script_runtime::tick_exec::{SlotRecordBand, PLAYER_HANDLE_BASE};

    let out = compile("function noop takes nothing returns nothing\nendfunction\n");
    let band = SlotRecordBand {
        records: vec![
            SlotRecord9B::decode([1, 0xff, 2, 0, 1, 5, 1, 0, 85]), // slot0 人 PLAYING
            SlotRecord9B::decode([2, 0xff, 2, 1, 0x0c, 2, 1, 1, 100]), // slot1 观察者
        ],
        slots: vec![0, 1],
        active_count: 2,
        capacity: 2,
        band_count: 2,
        player_lookup: [(1, 0)].into_iter().collect(),
    };
    let handle = |slot: i32| Slot {
        kind: 0,
        value: PLAYER_HANDLE_BASE + slot,
    };
    let read_core = |chain: &mut WorldEntryChain, name: &str, slot: i32| {
        chain
            .script_exec_mut()
            .expect("车道在场")
            .core
            .try_call(name, &[handle(slot)])
            .expect("native")
            .value
    };

    // A：未供给车道保持缺省 EMPTY（无隐式模拟）。
    let mut plain = mk_chain("band_plain");
    plain
        .install_script_lane(out.words.clone(), out.symbol_names.clone())
        .expect("装载遍");
    assert!(plain.slot_record_band().is_none());
    assert_eq!(read_core(&mut plain, "GetPlayerSlotState", 0), 0);
    assert_eq!(read_core(&mut plain, "GetPlayerController", 0), 5);

    // B：先供给（车道未装→存链级）→装车道自动投影。
    let mut chain = mk_chain("band_before_lane");
    chain.install_slot_record_band(band.clone());
    assert!(chain.slot_record_band().is_some());
    chain
        .install_script_lane(out.words.clone(), out.symbol_names.clone())
        .expect("装载遍");
    assert_eq!(read_core(&mut chain, "GetPlayerSlotState", 0), 1);
    assert_eq!(read_core(&mut chain, "GetPlayerController", 0), 0);
    assert_eq!(read_core(&mut chain, "GetPlayerSlotState", 1), 2);
    assert_eq!(read_core(&mut chain, "IsPlayerObserver", 1), 1);

    // 重装车道（执行域重置）→ 链级槽记录带自动重放。
    chain
        .install_script_lane(out.words.clone(), out.symbol_names.clone())
        .expect("重装遍");
    assert_eq!(read_core(&mut chain, "GetPlayerSlotState", 0), 1);
    assert_eq!(read_core(&mut chain, "GetPlayerSlotState", 1), 2);

    // C：车道已在场时供给 → 即刻投影当前执行域。
    let mut late = mk_chain("band_after_lane");
    late.install_script_lane(out.words, out.symbol_names)
        .expect("装载遍");
    assert_eq!(read_core(&mut late, "GetPlayerSlotState", 0), 0);
    late.install_slot_record_band(band);
    assert_eq!(read_core(&mut late, "GetPlayerSlotState", 0), 1);
    assert_eq!(read_core(&mut late, "GetPlayerSlotState", 1), 2);
    assert_eq!(read_core(&mut late, "GetPlayerController", 0), 0);
}

// ===== E-0342 / #15：重装与无效槽记录带边界 =====
//
// 已确立合同：①`FUN_6f282510` gate 拒（`applied=false`）对当前执行域零写；
// ②`install_slot_record_band` 幂等覆盖/`install_script_lane` 用链级供给在新建
// 执行域上重放；③各 `WorldEntryChain` 的供给与执行域互不共享。
// 未确立合同：无效带是否应覆盖链级 `slot_record_band_supply`（即 A→无效 B→
// 重装是否保留 A）——本文件不固化该策略，仅由临时诊断观察并在任务记录移交。

/// 有效供给 A：slot0 人 PLAYING（controller=0/color=5/team=1/race=1/
/// ai=0/handicap=85），slot1 观察者（LEFT(2)/observer=true/controller=1/
/// color=2/ai=1）；slot2..11 未覆盖，无写入合同。
fn slot_band_a() -> war3::script_runtime::tick_exec::SlotRecordBand {
    use war3::glue::teamsetup::SlotRecord9B;
    use war3::script_runtime::tick_exec::SlotRecordBand;
    SlotRecordBand {
        records: vec![
            SlotRecord9B::decode([1, 0xff, 2, 0, 1, 5, 1, 0, 85]),
            SlotRecord9B::decode([2, 0xff, 2, 1, 0x0c, 2, 1, 1, 100]),
        ],
        slots: vec![0, 1],
        active_count: 2,
        capacity: 2,
        band_count: 2,
        player_lookup: [(1, 0)].into_iter().collect(),
    }
}

/// 有效供给 C（A 的合法新值，仅改变已覆盖槽中有写入合同的字段）：
/// slot0 team=2/color=9/race=2/ai=1/handicap=70；slot1 color=6/ai=2。
fn slot_band_c() -> war3::script_runtime::tick_exec::SlotRecordBand {
    use war3::glue::teamsetup::SlotRecord9B;
    use war3::script_runtime::tick_exec::SlotRecordBand;
    SlotRecordBand {
        records: vec![
            SlotRecord9B::decode([1, 0xff, 2, 0, 2, 9, 2, 1, 70]),
            SlotRecord9B::decode([2, 0xff, 2, 1, 0x0c, 6, 1, 2, 100]),
        ],
        ..slot_band_a()
    }
}

/// 仅改变带记录计数（`band_count: 2→3`）的 gate 拒输入，失败原因唯一。
fn slot_band_invalid_count() -> war3::script_runtime::tick_exec::SlotRecordBand {
    use war3::script_runtime::tick_exec::SlotRecordBand;
    SlotRecordBand {
        band_count: 3,
        ..slot_band_a()
    }
}

/// 仅改变槽下标（`slots[1]: 1→12`，越出 0..12）的 gate 拒输入，失败原因唯一。
fn slot_band_invalid_slot() -> war3::script_runtime::tick_exec::SlotRecordBand {
    use war3::script_runtime::tick_exec::SlotRecordBand;
    SlotRecordBand {
        slots: vec![0, 12],
        ..slot_band_a()
    }
}

fn read_slot_native(chain: &mut WorldEntryChain, name: &str, slot: i32) -> i32 {
    use war3::script_runtime::stream_vm::{NativeBridge, Slot};
    use war3::script_runtime::tick_exec::PLAYER_HANDLE_BASE;
    chain
        .script_exec_mut()
        .expect("车道在场")
        .core
        .try_call(
            name,
            &[Slot {
                kind: 0,
                value: PLAYER_HANDLE_BASE + slot,
            }],
        )
        .unwrap_or_else(|e| panic!("{name}: {e:?}"))
        .value
}

/// 断言已覆盖槽在读域的投影值（slot2..11 未覆盖，不推定清空）。
fn assert_slot_band_reads(
    chain: &mut WorldEntryChain,
    slot0_team: i32,
    slot0_color: i32,
    slot0_handicap: u32,
    slot1_color: i32,
    slot1_ai: i32,
) {
    assert_eq!(read_slot_native(chain, "GetPlayerSlotState", 0), 1);
    assert_eq!(read_slot_native(chain, "GetPlayerController", 0), 0);
    assert_eq!(read_slot_native(chain, "GetPlayerTeam", 0), slot0_team);
    assert_eq!(read_slot_native(chain, "GetPlayerColor", 0), slot0_color);
    assert_eq!(
        read_slot_native(chain, "GetPlayerHandicap", 0) as u32,
        slot0_handicap
    );
    assert_eq!(read_slot_native(chain, "GetPlayerSlotState", 1), 2);
    assert_eq!(read_slot_native(chain, "IsPlayerObserver", 1), 1);
    assert_eq!(read_slot_native(chain, "GetPlayerController", 1), 1);
    assert_eq!(read_slot_native(chain, "GetPlayerColor", 1), slot1_color);
    assert_eq!(read_slot_native(chain, "GetAIDifficulty", 1), slot1_ai);
    // 观察者尾段不归桶。
    assert_eq!(read_slot_native(chain, "GetPlayerTeam", 1), 0);
}

fn assert_a_reads(chain: &mut WorldEntryChain) {
    assert_slot_band_reads(
        chain,
        1,
        5,
        war3::world_runtime::player_trig_geom::clamp_handicap(85.0_f32 * 0.01_f32).to_bits(),
        2,
        1,
    );
}

fn assert_c_reads(chain: &mut WorldEntryChain) {
    assert_slot_band_reads(
        chain,
        2,
        9,
        war3::world_runtime::player_trig_geom::clamp_handicap(70.0_f32 * 0.01_f32).to_bits(),
        6,
        2,
    );
}

#[test]
fn slot_record_band_reinstall_replays_latest_valid_supply() {
    let out = compile("function noop takes nothing returns nothing\nendfunction\n");
    let a = slot_band_a();
    let c = slot_band_c();
    let mut chain = mk_chain("band_reinstall_valid");

    chain
        .install_script_lane(out.words.clone(), out.symbol_names.clone())
        .expect("装载遍");
    // 未覆盖槽在新建执行域为缺省（不得由玩家数/会话状态补默认）。
    assert_eq!(read_slot_native(&mut chain, "GetPlayerSlotState", 2), 0);
    assert_eq!(read_slot_native(&mut chain, "GetPlayerController", 2), 5);

    // A→A：幂等覆盖 + 同输入重装。
    chain.install_slot_record_band(a.clone());
    assert_eq!(chain.slot_record_band(), Some(&a));
    assert_a_reads(&mut chain);
    chain.install_slot_record_band(a.clone());
    assert_eq!(chain.slot_record_band(), Some(&a));
    assert_a_reads(&mut chain);
    chain
        .install_script_lane(out.words.clone(), out.symbol_names.clone())
        .expect("重装 A");
    assert_eq!(chain.slot_record_band(), Some(&a));
    assert_a_reads(&mut chain);
    assert_eq!(read_slot_native(&mut chain, "GetPlayerSlotState", 2), 0);

    // A→有效新值 C：当前执行域与重装后都读 C（不残留 A）。
    chain.install_slot_record_band(c.clone());
    assert_eq!(chain.slot_record_band(), Some(&c));
    assert_c_reads(&mut chain);
    chain
        .install_script_lane(out.words, out.symbol_names)
        .expect("重装 C");
    assert_eq!(chain.slot_record_band(), Some(&c));
    assert_c_reads(&mut chain);
}

#[test]
fn slot_record_band_gate_rejection_preserves_current_domain() {
    let out = compile("function noop takes nothing returns nothing\nendfunction\n");
    let a = slot_band_a();
    let mut chain = mk_chain("band_gate_current_domain");

    chain
        .install_script_lane(out.words, out.symbol_names)
        .expect("装载遍");
    chain.install_slot_record_band(a.clone());
    assert_a_reads(&mut chain);

    // A→B_count / A→B_slot：各自仅一处 gate 字段错，核心零写 ⇒ 当前执行域仍读 A。
    // 链级缓存值在无效带下无确立合同，故此处不对其内容下断言。
    chain.install_slot_record_band(slot_band_invalid_count());
    assert!(chain.slot_record_band().is_some());
    assert_a_reads(&mut chain);
    chain.install_slot_record_band(slot_band_invalid_slot());
    assert!(chain.slot_record_band().is_some());
    assert_a_reads(&mut chain);
}

#[test]
fn slot_record_band_interleaved_sessions_stay_isolated() {
    let out = compile("function noop takes nothing returns nothing\nendfunction\n");
    let a = slot_band_a();
    let c = slot_band_c();
    let mut x = mk_chain("band_interleave_x");
    let mut y = mk_chain("band_interleave_y");

    x.install_script_lane(out.words.clone(), out.symbol_names.clone())
        .expect("x 装载");
    y.install_script_lane(out.words.clone(), out.symbol_names.clone())
        .expect("y 装载");
    x.install_slot_record_band(a.clone());
    y.install_slot_record_band(c.clone());
    assert_eq!(x.slot_record_band(), Some(&a));
    assert_eq!(y.slot_record_band(), Some(&c));
    assert_a_reads(&mut x);
    assert_c_reads(&mut y);

    // 交错重装：每链只重放各自链级供给，不串扰。
    x.install_script_lane(out.words.clone(), out.symbol_names.clone())
        .expect("x 重装");
    assert_eq!(x.slot_record_band(), Some(&a));
    assert_a_reads(&mut x);
    assert_c_reads(&mut y);
    y.install_script_lane(out.words.clone(), out.symbol_names.clone())
        .expect("y 重装");
    assert_eq!(y.slot_record_band(), Some(&c));
    assert_c_reads(&mut y);
    assert_a_reads(&mut x);

    // 交错重供给：x 切到 C 不影响 y 的 C；y 切到 A 不影响 x 的 C。
    x.install_slot_record_band(c.clone());
    assert_eq!(x.slot_record_band(), Some(&c));
    assert_c_reads(&mut x);
    assert_c_reads(&mut y);
    y.install_slot_record_band(a.clone());
    assert_eq!(y.slot_record_band(), Some(&a));
    assert_a_reads(&mut y);
    assert_c_reads(&mut x);
}
