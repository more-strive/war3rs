//! 玩家结果裁决承载消费 e2e（E-0266 面①/④ 消费刀，2026-11-18 写码窗
//! ev-movexec-consume，纯消费零新 job）：RemovePlayer→FUN_6f24bee0 写链
//! （结果码/布尔格/fire 0x8020d·0x8020e/槽态=2）全链钉值——**裁决逻辑
//! 本体=Blizzard.j（E-0266 定谳引擎零条件评估）**，本面=引擎承载侧。
//!
//! 消费面（E-0266 §1/§2a/§3）：
//! - RemovePlayer(player,result)＝纯 JASS 通道唯一裁决入口（FUN_6f1f2db0
//!   唯一 caller=注册带；解析失败静默）；
//! - 6f24bee0 主支（容器+0x270==1 PLAYING）：结果码→PLAYER_STATE_GAME_
//!   RESULT=0 子格（容器+0x0 经 state 原语——E-0255 增补B）+**+0xf0 布尔格**
//!   FUN_6f24cf30(result!=0)（写值域 {0,1} 非结果赋值）+fire
//!   {DEFEAT=1→0x8020d，VICTORY=2→0x8020e}（NEUTRAL=3/TIE=0 零 fire——
//!   common.j 值钉）+出站命令广播（FUN_6f30f7f0——net 面 journal 承载）
//!   +容器+0x270=2；
//! - else 支：槽非 PLAYING→读格非零双检→FUN_6f24cf30(0) 清格；
//! - 源玩家绑定：TriggerRegisterPlayerEvent(t,whichPlayer,event) 的
//!   whichPlayer 落注册行——fire 桶按源玩家过滤（per-player 事件对象域）。

#![allow(dead_code)]

#[path = "../src/script_runtime/compiler.rs"]
mod compiler;

use compiler::{compile_unit, CompileOptions, SourceFile};
use war3::jass::stream::load_stream;
use war3::script_runtime::boot::{self, CompiledProgram};
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::{TickExecDomain, TriggerJournalOp, PLAYER_HANDLE_BASE};
use war3::script_runtime::trigger_events::{EventBinds, KEY_PLAYER_DEFEAT, KEY_PLAYER_VICTORY};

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

struct Assembled<'a> {
    loaded: war3::jass::stream::LoadedStream,
    words: &'a [u32],
    symbols: &'a [String],
}

impl Assembled<'_> {
    fn program(&self) -> CompiledProgram<'_> {
        CompiledProgram {
            words: self.words,
            loaded: &self.loaded,
            symbol_names: self.symbols,
        }
    }
}

fn assemble<'a>(out: &'a compiler::CompileOutput) -> Assembled<'a> {
    let loaded =
        load_stream(&out.words, &|k| out.symbol_names.get(k as usize).cloned()).expect("装载遍");
    Assembled {
        loaded,
        words: &out.words,
        symbols: &out.symbol_names,
    }
}

fn boot_domain(program: &CompiledProgram<'_>) -> TickExecDomain {
    let mut domain = TickExecDomain::new();
    let out = domain.run_named(program, "<init>");
    assert!(matches!(out, boot::RunOutcome::Ran { .. }), "{out:?}");
    domain
}

fn run_main(domain: &mut TickExecDomain, program: &CompiledProgram<'_>) {
    match domain.run_named(program, "main") {
        boot::RunOutcome::Ran { .. } => {}
        other => panic!("{other:?}"),
    }
}

/// 双玩家 DEFEAT 注册+本机 RemovePlayer(DEFEAT)（Blizzard.j MeleeDoDefeat
/// 同构的最小裁决通路）。
const SRC: &str = "\
type trigger extends handle
type player extends handle
globals
    integer trace = 0
endglobals
function ActDefeatP0 takes nothing returns nothing
    set trace = trace * 10 + 1
endfunction
function ActDefeatP1 takes nothing returns nothing
    set trace = trace * 10 + 2
endfunction
function Setup takes nothing returns nothing
    local trigger t0 = CreateTrigger()
    local trigger t1 = CreateTrigger()
    call TriggerRegisterPlayerEvent(t0, Player(0), 13)
    call TriggerAddAction(t0, function ActDefeatP0)
    call TriggerRegisterPlayerEvent(t1, Player(1), 13)
    call TriggerAddAction(t1, function ActDefeatP1)
endfunction
function main takes nothing returns nothing
    call RemovePlayer(Player(0), 1)
endfunction";

fn set_slot_playing(domain: &mut TickExecDomain, slot: i32) {
    domain.core.map_host_mut().slot_states.insert(slot, 1);
}

fn run_setup(domain: &mut TickExecDomain, program: &CompiledProgram<'_>) {
    match domain.run_named(program, "Setup") {
        boot::RunOutcome::Ran { .. } => {}
        other => panic!("{other:?}"),
    }
}

// ===== 1) 全链：RemovePlayer(DEFEAT)→玩家绑定 fire→动作重入执行 =====

#[test]
fn remove_player_defeat_fires_player_bound_trigger() {
    let out = compile(SRC);
    let assembled = assemble(&out);
    let program = assembled.program();
    let mut domain = boot_domain(&program);
    set_slot_playing(&mut domain, 0);
    set_slot_playing(&mut domain, 1);
    // P③/P④ kind 门=显式输入（Setup 后、fire 前置——main 内 RemovePlayer
    // 同步 fire 消费在册 kind）。
    run_setup(&mut domain, &program);
    for r in domain.core.registry.registrations() {
        domain.core.host.set_eval_kinds(r.trigger, 2, 2);
    }
    run_main(&mut domain, &program);

    // 承载面：结果码落 GAME_RESULT 子格+布尔格置位+槽态=2。
    assert_eq!(domain.core.player_state(0, 0), Some(1), "结果码=DEFEAT");
    assert!(domain.core.verdict_cell(0), "+0xf0 布尔格置位");
    assert!(!domain.core.verdict_cell(1), "他槽零波及");
    assert_eq!(
        domain.core.map_host().slot_states.get(&0).copied(),
        Some(2),
        "容器+0x270=2"
    );
    // fire 面：仅 Player(0) 绑定行（P³/P④ kind 门=显式输入沿守）。
    let p0_trigger = domain
        .core
        .registry
        .registrations()
        .iter()
        .find(|r| r.key == Some(KEY_PLAYER_DEFEAT) && r.player == Some(0))
        .expect("P0 绑定行")
        .trigger;
    domain.core.host.set_eval_kinds(p0_trigger, 2, 2);
    // fire 已在 main 内发生（RemovePlayer 同步 fire+ring 重入）——重跑一次
    // RemovePlayer 验证 else 支不重 fire：
    let js_before: Vec<&str> = domain
        .core
        .trigger_journal()
        .iter()
        .map(|e| match &e.op {
            TriggerJournalOp::PlayerResultEmitted { .. } => "E",
            TriggerJournalOp::PlayerResultFireCore { .. } => "F",
            TriggerJournalOp::PlayerResultCleared { .. } => "C",
            TriggerJournalOp::Dispatched { key, .. } if *key == KEY_PLAYER_DEFEAT => "D",
            _ => "-",
        })
        .collect();
    let seq: String = js_before.iter().filter(|k| **k != "-").copied().collect();
    assert_eq!(
        seq, "EFD",
        "发射序 Emitted→FireCore→Dispatched：{js_before:?}"
    );
    // P0 行动作已重入执行（trace 含 1）；P1 行零 fire（玩家绑定门）。
    let trace = domain.global("trace").unwrap().value;
    assert_eq!(trace % 10, 1, "P0 动作执行（ring 0x15 尾排空）");
    assert!(trace < 10, "P1 行零 fire：trace={trace}");
}

// ===== 2) VICTORY 键/NEUTRAL 零 fire/未注册短路 =====

#[test]
fn remove_player_victory_neutral_and_unregistered() {
    let src = SRC.replace("call RemovePlayer(Player(0), 1)", "");
    let out = compile(&src);
    let assembled = assemble(&out);
    let program = assembled.program();
    let mut domain = boot_domain(&program);
    set_slot_playing(&mut domain, 0);
    run_setup(&mut domain, &program);
    let t0 = domain
        .core
        .registry
        .registrations()
        .iter()
        .find(|r| r.key == Some(KEY_PLAYER_DEFEAT))
        .expect("P0 行")
        .trigger;
    domain.core.host.set_eval_kinds(t0, 2, 2);

    // 未注册键（VICTORY 0x8020e 零行）→短路+承载照写。
    let _ = domain
        .core
        .try_call(
            "RemovePlayer",
            &[
                Slot {
                    kind: 0,
                    value: PLAYER_HANDLE_BASE,
                },
                Slot { kind: 0, value: 2 },
            ],
        )
        .expect("native 面");
    assert_eq!(domain.core.player_state(0, 0), Some(2), "VICTORY 结果码");
    assert!(domain.core.verdict_cell(0));
    // NEUTRAL=3：结果码落格、零 fire（fire 键集 {0x8020d,0x8020e}）——
    // 断言窗=NEUTRAL 调用后的 journal 尾段（此前 VICTORY 调用合法落边）。
    let mark = domain.core.trigger_journal().len();
    domain.core.map_host_mut().slot_states.insert(0, 1);
    let _ = domain.core.try_call(
        "RemovePlayer",
        &[
            Slot {
                kind: 0,
                value: PLAYER_HANDLE_BASE,
            },
            Slot { kind: 0, value: 3 },
        ],
    );
    assert_eq!(domain.core.player_state(0, 0), Some(3), "NEUTRAL 结果码");
    assert!(domain.core.verdict_cell(0), "布尔格=result!=0");
    assert!(
        !domain.core.trigger_journal()[mark..]
            .iter()
            .any(|e| matches!(&e.op, TriggerJournalOp::PlayerResultFireCore { .. })),
        "NEUTRAL 零 fire"
    );
    // 解析失败静默（无效句柄）。
    let _ = domain.core.try_call(
        "RemovePlayer",
        &[
            Slot {
                kind: 0,
                value: 0xdead,
            },
            Slot { kind: 0, value: 1 },
        ],
    );
    assert_eq!(domain.core.player_state(1, 0), None, "无效槽零写");
}

// ===== 3) else 支清格（槽非 PLAYING） =====

#[test]
fn remove_player_else_branch_clears_verdict() {
    let src = SRC.replace("call RemovePlayer(Player(0), 1)", "");
    let out = compile(&src);
    let assembled = assemble(&out);
    let program = assembled.program();
    let mut domain = boot_domain(&program);
    run_setup(&mut domain, &program);
    // 槽态缺省（非 1）+预置布尔格→else 支双检清格。
    // （先经 PLAYING 态置格，再置槽态 2 复演 else 支。）
    domain.core.map_host_mut().slot_states.insert(0, 1);
    let _ = domain.core.try_call(
        "RemovePlayer",
        &[
            Slot {
                kind: 0,
                value: PLAYER_HANDLE_BASE,
            },
            Slot { kind: 0, value: 1 },
        ],
    );
    assert!(domain.core.verdict_cell(0));
    let _ = domain.core.try_call(
        "RemovePlayer",
        &[
            Slot {
                kind: 0,
                value: PLAYER_HANDLE_BASE,
            },
            Slot { kind: 0, value: 1 },
        ],
    );
    assert!(!domain.core.verdict_cell(0), "else 支清格");
    assert!(domain
        .core
        .trigger_journal()
        .iter()
        .any(|e| matches!(&e.op, TriggerJournalOp::PlayerResultCleared { slot: 0 })));
    assert_eq!(
        domain.core.player_state(0, 0),
        Some(1),
        "结果码格保留（清格仅 +0xf0）"
    );
}

// ===== 4) 注册面绑定落位（EventBinds.player） =====

#[test]
fn player_event_registration_binds_player() {
    let out = compile(SRC);
    let assembled = assemble(&out);
    let program = assembled.program();
    let mut domain = boot_domain(&program);
    run_setup(&mut domain, &program);
    let rows: Vec<_> = domain
        .core
        .registry
        .registrations()
        .iter()
        .filter(|r| r.key == Some(KEY_PLAYER_DEFEAT))
        .collect();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].player, Some(0), "whichPlayer 落位");
    assert_eq!(rows[1].player, Some(1));
    assert_eq!(rows[0].region, None, "非区域族零 region");
    // registered_for_player 桶过滤。
    assert_eq!(
        domain
            .core
            .registry
            .registered_for_player(KEY_PLAYER_DEFEAT, 1)
            .len(),
        1
    );
    assert_eq!(
        domain
            .core
            .registry
            .registered_for_player(KEY_PLAYER_DEFEAT, 5)
            .len(),
        0,
        "无绑定槽零行"
    );
    assert_eq!(
        EventBinds::default(),
        EventBinds {
            region: None,
            filter: None,
            player: None
        }
    );
    let _ = KEY_PLAYER_VICTORY;
}
