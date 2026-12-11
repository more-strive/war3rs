//! 区域检测结果 → enter/leave 事件 → trigger 执行域接线 e2e（E-0267 消费；
//! 2026-12-11 REGION-EVENT-W 写码窗，纯消费零 REA job）。
//!
//! 头注契约：
//! - 权威面＝`docs/evidence/e0267.md` §4（检测站双道记录/逐记录虚调链）＋
//!   §6（注册面 `[reg+0x34]=region`）＋「消费注记三」同域 join；下游火面＝
//!   E-0263 §3；`GetTriggeringRegion` 读回门=E-0327 B9.1。
//! - 模型来源＝`crates/war3/src/world_runtime/region_detect.rs`（检测站转录）
//!   与 `crates/war3/src/script_runtime/tick_exec/region_wire.rs`（接线）；本
//!   套件只断言行为契约，不产生证据事实。
//! - 钉值＝引擎地址/键（0x80205/0x80206、0x63702665/0x6370266c、0x401900c8/c9）
//!   与道序（leave 先、enter 后）——消费窗零新取证。

#![allow(dead_code)]

#[path = "../src/script_runtime/compiler.rs"]
mod compiler;

use compiler::{compile_unit, CompileOptions, SourceFile};
use war3::jass::stream::load_stream;
use war3::script_runtime::boot::{self, CompiledProgram};
use war3::script_runtime::tick_exec::{
    RegionWireGates, RegionWireSkip, TickExecDomain, TriggerJournalOp,
};
use war3::script_runtime::trigger_events::{KEY_ENTER_REGION, KEY_LEAVE_REGION};
use war3::world_runtime::region_detect::{
    obj_flags, DetectRecord, DetectReport, PosCompDetect, ProximityMap, RegionEventKind,
    RECORD_ORP, RECORD_UCP, TAG_ENTER, TAG_LEAVE,
};

const REGION: i32 = 0x77;
const OTHER_REGION: i32 = 0x88;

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

/// 两触发器（te=enter 动作、tl=leave 动作）源；两行 timer 注册把句柄入册，
/// 测试侧再按注册序取 te/tl 句柄直挂区域事件。
const SRC: &str = "\
type trigger extends handle
type region extends handle
type unit extends handle
globals
    integer trace = 0
    integer entered = 0
    integer left = 0
    integer reg_seen = 0
endglobals
function ActEnter takes nothing returns nothing
    set trace = trace * 10 + 1
    set entered = GetTriggerUnit()
    set reg_seen = GetTriggeringRegion()
endfunction
function ActLeave takes nothing returns nothing
    set trace = trace * 10 + 2
    set left = GetTriggerUnit()
endfunction
function main takes nothing returns nothing
    local trigger te = CreateTrigger()
    local trigger tl = CreateTrigger()
    local unit u = CreateUnit(Player(0), 'hpea', 0.0, 0.0, 270.0)
    call TriggerRegisterTimerEvent(te, 5.0, false)
    call TriggerRegisterTimerEvent(tl, 5.0, false)
    call TriggerAddAction(te, function ActEnter)
    call TriggerAddAction(tl, function ActLeave)
endfunction";

/// 取 main 造出的两触发器句柄（注册序：te 先、tl 后）。
fn trigger_handles(domain: &TickExecDomain) -> (i32, i32) {
    let regs: Vec<i32> = domain
        .core
        .registry
        .registrations()
        .iter()
        .filter(|r| r.native.name == "TriggerRegisterTimerEvent")
        .map(|r| r.trigger)
        .collect();
    assert_eq!(regs.len(), 2, "两 timer 注册行");
    (regs[0], regs[1])
}

fn record(tag: u32, host: u32) -> DetectRecord {
    DetectRecord {
        head_orp: RECORD_ORP,
        head_ucp: RECORD_UCP,
        tag,
        comp: 9,
        host,
    }
}

// ===== 1) 检测站→接线→火面全链：道序（leave→enter）+动作读回 =====

#[test]
fn wire_leave_then_enter_fires_actions_and_reads_region() {
    let out = compile(SRC);
    let assembled = assemble(&out);
    let program = assembled.program();
    let mut domain = boot_domain(&program);
    run_main(&mut domain, &program);
    let (te, tl) = trigger_handles(&domain);
    let unit = *domain.core.units().keys().next().expect("main 造一单位");

    domain
        .core
        .registry
        .register(
            &domain.core.host,
            "TriggerRegisterEnterRegion",
            te,
            None,
            Some(REGION),
            None,
        )
        .expect("enter 注册");
    domain
        .core
        .registry
        .register(
            &domain.core.host,
            "TriggerRegisterLeaveRegion",
            tl,
            None,
            Some(REGION),
            None,
        )
        .expect("leave 注册");

    // 空间侧：旧格 (0,0) 挂 region 条目（host 0xA1）、新格 (1,0) 挂另一条
    // （host 0xA2），两 host 均绑定同一 region——一次跨格＝leave+enter 各一道。
    let mut mgr = ProximityMap::new();
    mgr.attach((0, 0), 0xA1, obj_flags::NOTIFIABLE);
    mgr.attach((1, 0), 0xA2, obj_flags::NOTIFIABLE);
    mgr.bind_region(0xA1, REGION);
    mgr.bind_region(0xA2, REGION);
    let mut comp = PosCompDetect {
        gate_a8: 1,
        cell: Some((0, 0)),
        owner_unit: unit,
    };
    let gates = RegionWireGates {
        provider_chain_bound: true,
        source_valid: true,
        filter_eval: &|_| true,
    };
    let step = domain.region_detect_step(&program, &mut mgr, &mut comp, 9, (1, 0), gates);

    assert_eq!(step.detect.leave.len(), 1, "旧格剩项 leave 一道");
    assert_eq!(step.detect.enter.len(), 1, "新格剩项 enter 一道");
    assert_eq!(step.detect.new_cell, Some((1, 0)), "格更新（pop 后）");
    assert_eq!(step.detect.leave[0].host, 0xA1, "leave 记录接收方");
    assert_eq!(step.detect.enter[0].host, 0xA2, "enter 记录接收方");

    // 道序＝引擎序：leave 道在前、enter 道在后。
    assert_eq!(step.wire.deliveries.len(), 2);
    assert_eq!(step.wire.deliveries[0].record.tag, TAG_LEAVE);
    assert_eq!(step.wire.deliveries[1].record.tag, TAG_ENTER);
    assert_eq!(step.wire.fire_count(), 2);
    let leave_fire = step.wire.deliveries[0].fire.as_ref().expect("leave 火面");
    let enter_fire = step.wire.deliveries[1].fire.as_ref().expect("enter 火面");
    assert_eq!(leave_fire.key, KEY_LEAVE_REGION, "leave 键 0x80206");
    assert_eq!(enter_fire.key, KEY_ENTER_REGION, "enter 键 0x80205");
    assert_eq!(leave_fire.region, REGION);
    assert_eq!(enter_fire.region, REGION);
    assert_eq!(leave_fire.report.dispatched.len(), 1);
    assert_eq!(enter_fire.report.dispatched.len(), 1);

    // 动作环：leave 动作先跑（trace=2）、enter 后跑（trace=21）。
    assert_eq!(
        step.wire.deliveries[0]
            .fire
            .as_ref()
            .unwrap()
            .report
            .action_runs
            .len(),
        1
    );
    assert_eq!(
        step.wire.deliveries[1]
            .fire
            .as_ref()
            .unwrap()
            .report
            .action_runs
            .len(),
        1
    );
    assert_eq!(
        domain.global("trace").expect("trace").value,
        21,
        "leave→enter 道序"
    );
    assert_eq!(
        domain.global("left").expect("left").value,
        unit,
        "GetTriggerUnit=出单位"
    );
    assert_eq!(
        domain.global("entered").expect("entered").value,
        unit,
        "GetTriggerUnit=进单位"
    );
    // 槽 4 窗：`GetTriggeringRegion` 读 [evtReg+0x34]=region（E-0327 B9.1）。
    assert_eq!(domain.global("reg_seen").expect("reg_seen").value, REGION);

    // journal 序：RegionEmitted(leave)→FireCore→Dispatched→RegionEmitted(enter)…
    let seq: Vec<(u32, &str)> = domain
        .core
        .trigger_journal()
        .iter()
        .filter_map(|e| match &e.op {
            TriggerJournalOp::RegionEmitted { key, .. } => Some((*key, "RegionEmitted")),
            TriggerJournalOp::RegionFireCore { key, .. } => Some((*key, "RegionFireCore")),
            _ => None,
        })
        .collect();
    assert_eq!(
        seq,
        vec![
            (KEY_LEAVE_REGION, "RegionEmitted"),
            (KEY_LEAVE_REGION, "RegionFireCore"),
            (KEY_ENTER_REGION, "RegionEmitted"),
            (KEY_ENTER_REGION, "RegionFireCore"),
        ],
        "逐边走 journal"
    );
    // 窗收口：槽 4 还原（事件外读=0）。
    assert!(
        !domain
            .core
            .player_trig_geom()
            .triggers
            .event_ctx
            .event_reg_present
    );
}

// ===== 2) 四门跳过面：白名单/目标空/无路由臂/provider 链断 =====

#[test]
fn wire_gates_skip_explicitly() {
    let out = compile(SRC);
    let assembled = assemble(&out);
    let program = assembled.program();
    let mut domain = boot_domain(&program);
    run_main(&mut domain, &program);
    let (te, _tl) = trigger_handles(&domain);
    domain
        .core
        .registry
        .register(
            &domain.core.host,
            "TriggerRegisterEnterRegion",
            te,
            None,
            Some(REGION),
            None,
        )
        .expect("enter 注册");
    let unit = *domain.core.units().keys().next().expect("单位");

    let mut mgr = ProximityMap::new();
    mgr.attach((0, 0), 0xA1, obj_flags::NOTIFIABLE);
    mgr.attach((1, 0), 0xA2, obj_flags::NOTIFIABLE);
    mgr.bind_region(0xA2, REGION);
    let comp = PosCompDetect {
        gate_a8: 1,
        cell: Some((0, 0)),
        owner_unit: unit,
    };
    // 检测站报告：合成四道（各门一条）——标签均在册 4CC 域。
    let report = DetectReport {
        record_pushed: true,
        // 白名单成员但路由体无臂（0x63702661——路由两臂仅 65/6c）。
        leave: vec![record(0x6370_2661, 0xA2)],
        enter: vec![
            record(TAG_ENTER, 0xA1),   // 宿主无 region 绑定→目标面空
            record(0xdead_beef, 0xA2), // 白名单未命中
            record(TAG_ENTER, 0xA2),   // provider 链断→派发门败
        ],
        ..Default::default()
    };

    // ① provider 链断臂：前三条按序跳过，第四条亦拒（门在派发体）。
    let gates = RegionWireGates {
        provider_chain_bound: false,
        source_valid: true,
        filter_eval: &|_| true,
    };
    let wire = domain.wire_region_detect(&program, &mgr, &comp, &report, gates);
    assert_eq!(wire.deliveries.len(), 4);
    assert_eq!(wire.skip_count(RegionWireSkip::Routeless), 1);
    assert_eq!(wire.skip_count(RegionWireSkip::TargetUnbound), 1);
    assert_eq!(wire.skip_count(RegionWireSkip::NotWhitelisted), 1);
    assert_eq!(wire.skip_count(RegionWireSkip::ProviderChainDown), 1);
    assert_eq!(wire.fire_count(), 0, "全拒＝零火面零伪造事件");
    assert!(wire.deliveries.iter().all(|d| d.fire.is_none()));

    // ② provider 链在场：仅剩第四条走到火面（region 绑定门过→分发站→动作环）。
    let gates = RegionWireGates {
        provider_chain_bound: true,
        source_valid: true,
        filter_eval: &|_| true,
    };
    let wire = domain.wire_region_detect(&program, &mgr, &comp, &report, gates);
    assert_eq!(wire.fire_count(), 1);
    let fired = wire
        .deliveries
        .iter()
        .find(|d| d.fire.is_some())
        .expect("火面条");
    assert_eq!(fired.record.host, 0xA2);
    assert_eq!(fired.route.expect("enter 路由臂"), RegionEventKind::Enter);
    let ev = fired.dispatch.expect("派发体产出");
    assert_eq!(ev.attach_key, 0x4019_00c8, "enter 静态单例键");
    assert_eq!(ev.source_unit, unit, "source=provider 链解析单位");
    assert_eq!(ev.region, REGION as u32);
    assert_eq!(
        domain.global("trace").expect("trace").value,
        1,
        "enter 动作单次"
    );
}

// ===== 3) 一次跨格多区域 leave：逐记录 region 身份不串 =====

#[test]
fn wire_multiregion_leave_keeps_per_record_region() {
    let out = compile(SRC);
    let assembled = assemble(&out);
    let program = assembled.program();
    let mut domain = boot_domain(&program);
    run_main(&mut domain, &program);
    let (_te, tl) = trigger_handles(&domain);
    let unit = *domain.core.units().keys().next().expect("单位");
    for region in [REGION, OTHER_REGION] {
        domain
            .core
            .registry
            .register(
                &domain.core.host,
                "TriggerRegisterLeaveRegion",
                tl,
                None,
                Some(region),
                None,
            )
            .expect("leave 注册");
    }

    // 旧格两条目分属两 region（host 0xA1→0x77、0xA2→0x88），新格空。
    let mut mgr = ProximityMap::new();
    mgr.attach((0, 0), 0xA1, obj_flags::NOTIFIABLE);
    mgr.attach((0, 0), 0xA2, obj_flags::NOTIFIABLE);
    mgr.bind_region(0xA1, REGION);
    mgr.bind_region(0xA2, OTHER_REGION);
    let mut comp = PosCompDetect {
        gate_a8: 1,
        cell: Some((0, 0)),
        owner_unit: unit,
    };
    let gates = RegionWireGates {
        provider_chain_bound: true,
        source_valid: true,
        filter_eval: &|_| true,
    };
    let step = domain.region_detect_step(&program, &mut mgr, &mut comp, 9, (3, 3), gates);

    assert_eq!(step.detect.leave.len(), 2, "旧格两条目两道");
    assert!(step.detect.enter.is_empty(), "新格空");
    assert_eq!(step.wire.fire_count(), 2);
    // 记录序＝条目链序；region 取各自宿主绑定，互不串。
    assert_eq!(step.wire.deliveries[0].region, Some(REGION));
    assert_eq!(step.wire.deliveries[1].region, Some(OTHER_REGION));
    assert_eq!(step.wire.deliveries[0].record.host, 0xA1);
    assert_eq!(step.wire.deliveries[1].record.host, 0xA2);
    // 每次发射的 region 绑定门：只放行本 region 行，另一行计拒。
    for d in &step.wire.deliveries {
        let fire = d.fire.as_ref().expect("火面");
        assert_eq!(fire.key, KEY_LEAVE_REGION);
        assert_eq!(fire.report.region_gate_rejected, 1, "他 region 行拒");
        assert_eq!(fire.report.dispatched.len(), 1, "本 region 行命中");
    }
    assert_eq!(
        domain.global("trace").expect("trace").value,
        22,
        "leave 动作两次"
    );
}

// ===== 4) 初始格（无旧格）与多格去重：零双道 =====

#[test]
fn wire_first_cell_enter_only_and_multicell_dedup() {
    let out = compile(SRC);
    let assembled = assemble(&out);
    let program = assembled.program();
    let mut domain = boot_domain(&program);
    run_main(&mut domain, &program);
    let (te, _tl) = trigger_handles(&domain);
    let unit = *domain.core.units().keys().next().expect("单位");
    domain
        .core
        .registry
        .register(
            &domain.core.host,
            "TriggerRegisterEnterRegion",
            te,
            None,
            Some(REGION),
            None,
        )
        .expect("enter 注册");
    let gates = RegionWireGates {
        provider_chain_bound: true,
        source_valid: true,
        filter_eval: &|_| true,
    };

    // 初始（无旧格）→首格变更仅 enter 道。
    let mut mgr = ProximityMap::new();
    mgr.attach((2, 2), 0xA1, obj_flags::NOTIFIABLE);
    mgr.bind_region(0xA1, REGION);
    let mut comp = PosCompDetect {
        gate_a8: 1,
        cell: None,
        owner_unit: unit,
    };
    let step = domain.region_detect_step(&program, &mut mgr, &mut comp, 9, (2, 2), gates);
    assert!(step.detect.leave.is_empty(), "无旧格零 leave");
    assert_eq!(step.detect.enter.len(), 1);
    assert_eq!(step.wire.fire_count(), 1);
    assert_eq!(domain.global("trace").expect("trace").value, 1);

    // 同宿主跨两格（多格区域）→双代标两清：零 leave/enter、零接线条。
    let mut mgr2 = ProximityMap::new();
    mgr2.attach((0, 0), 0xB1, obj_flags::NOTIFIABLE);
    mgr2.attach((1, 0), 0xB1, obj_flags::NOTIFIABLE);
    mgr2.bind_region(0xB1, REGION);
    let mut comp2 = PosCompDetect {
        gate_a8: 1,
        cell: Some((0, 0)),
        owner_unit: unit,
    };
    let step2 = domain.region_detect_step(&program, &mut mgr2, &mut comp2, 9, (1, 0), gates);
    assert_eq!(step2.detect.deduped, 1, "同对象两清");
    assert!(step2.wire.deliveries.is_empty(), "区域内移动零事件");
    assert_eq!(
        domain.global("trace").expect("trace").value,
        1,
        "动作不追加"
    );
}

// ===== 5) 检测中止（记录栈八层满拒）＝零双道 ⇒ 零事件 =====
//
// 栈满拒的检测侧断言在 `region_detect` 单测（`detect_record_stack_cap_aborts`：
// `record_pushed=false`、双道空、格不更新）；本套件锁消费侧不变式——中止报告
// （`record_pushed=false` ＋两道空）经接线层必须零交付零事件，接线层不得自行
// 补发或按格差重算。

#[test]
fn wire_aborted_detection_emits_nothing() {
    let out = compile(SRC);
    let assembled = assemble(&out);
    let program = assembled.program();
    let mut domain = boot_domain(&program);
    run_main(&mut domain, &program);
    let (te, _tl) = trigger_handles(&domain);
    let unit = *domain.core.units().keys().next().expect("单位");
    domain
        .core
        .registry
        .register(
            &domain.core.host,
            "TriggerRegisterEnterRegion",
            te,
            None,
            Some(REGION),
            None,
        )
        .expect("enter 注册");

    let mut mgr = ProximityMap::new();
    mgr.attach((1, 0), 0xA1, obj_flags::NOTIFIABLE);
    mgr.bind_region(0xA1, REGION);
    let comp = PosCompDetect {
        gate_a8: 1,
        cell: Some((0, 0)),
        owner_unit: unit,
    };
    let aborted = DetectReport {
        record_pushed: false,
        new_cell: Some((0, 0)),
        ..Default::default()
    };
    let gates = RegionWireGates {
        provider_chain_bound: true,
        source_valid: true,
        filter_eval: &|_| true,
    };
    let wire = domain.wire_region_detect(&program, &mgr, &comp, &aborted, gates);
    assert!(wire.deliveries.is_empty(), "中止报告零交付");
    assert_eq!(wire.fire_count(), 0);
    assert!(
        domain
            .core
            .trigger_journal()
            .iter()
            .all(|e| !matches!(&e.op, TriggerJournalOp::RegionEmitted { .. })),
        "零 RegionEmitted 边"
    );
    assert_eq!(domain.global("trace").expect("trace").value, 0);
    assert_eq!(comp.cell, Some((0, 0)), "中止=格不更新（检测侧契约回显）");
}
