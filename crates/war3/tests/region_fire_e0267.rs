//! 区域 enter/leave 事件源消费 e2e（E-0267 消费刀，2026-11-17 写码窗
//! ev-movexec-consume，纯消费零新 job）：跨格检测站→白名单转发→region
//! 路由→静态单例派发→**火面**（region 绑定门/filter 门→分发站→动作环）
//! 全链钉值断言——E-0263 区域 Pending 零点火面收口。
//!
//! 消费面：
//! - **检测链**（E-0267 §4 单一源）：FUN_6f11c150 格坐标变更驱动（量化体
//!   未档=格坐标显式输入）→八层记录栈→新旧格条目（对象域双代标去重/
//!   三旗门）→leave/enter 双道 tag→FUN_6f03a3b0 4CC 白名单→FUN_6f042c20
//!   路由→FUN_6f0425e0/2630 派发（provider 链门+source）。
//! - **火面**（E-0263 §3 下游沿用+E-0267 §6 注册面）：键 0x80205/0x80206
//!   （drain 体栈构 `CScriptEvent{键=0x80206-(flag!=0)}`）→region 绑定门
//!   （[reg+0x34]）→filter 门（[reg+0x38]——评价结果显式输入）→分发站→
//!   动作环；ctx 事件源槽=进/出单位（GetTriggerUnit 族底座）。
//! - **注册面**（E-0267 §6）：FUN_6f25cbd0 [reg+0x34]=region 落记录；
//!   region=0 缺席即返拒（negative 链：JASS null region 原生路径）。

#![allow(dead_code)]

use war3::script_runtime::compiler;

use war3::jass::stream::load_stream;
use war3::script_runtime::boot::{self, CompiledProgram};
use war3::script_runtime::compiler::{compile_unit, CompileOptions, SourceFile};
use war3::script_runtime::tick_exec::{
    PurchaseOutcome, PurchaseRequest, SellUnitsAbility, TickExecDomain, TriggerJournalOp,
};
use war3::script_runtime::trigger_events::TriggerEventReject;
use war3::script_runtime::trigger_events::{KEY_ENTER_REGION, KEY_LEAVE_REGION};
use war3::world_events::{trigger_sources, ConsumerStatus};
use war3::world_runtime::region_detect::{
    detect_cell_change, obj_flags, region_dispatch, region_route, tag_filter_relay, PosCompDetect,
    ProximityMap, RegionEventKind, RelayOutcome, TAG_ENTER, TAG_LEAVE,
};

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

/// 触发器+区域注册源：t0 原生路径 null region（缺席即返 negative 面）+
/// t1 仅动作（timer 注册把句柄入册——测试侧直挂 region）。
const SRC: &str = "\
type trigger extends handle
type region extends handle
type unit extends handle
globals
    integer trace = 0
    integer entered = 0
endglobals
function ActEnter takes nothing returns nothing
    set trace = trace * 10 + 1
    set entered = GetTriggerUnit()
endfunction
function main takes nothing returns nothing
    local trigger t0 = CreateTrigger()
    local trigger t1 = CreateTrigger()
    local region rg = null
    local unit u = CreateUnit(Player(0), 'hpea', 0.0, 0.0, 270.0)
    call TriggerRegisterTimerEvent(t1, 5.0, false)
    call TriggerAddAction(t1, function ActEnter)
    call TriggerRegisterEnterRegion(t0, rg, null)
endfunction";

// ===== 1) 注册面：region=0 缺席即返（FUN_6f25cbd0） =====

#[test]
fn region_registration_absent_reject_and_positive_attach() {
    let out = compile(SRC);
    let assembled = assemble(&out);
    let program = assembled.program();
    let mut domain = boot_domain(&program);
    run_main(&mut domain, &program);

    // negative：JASS 原生路径 null region（handle_arg=0）→缺席即返
    // （journal RegistrationRejected；引擎侧失败返面未取证=结构化拒沿守）。
    assert!(
        domain
            .core
            .trigger_journal()
            .iter()
            .any(|e| matches!(&e.op, TriggerJournalOp::RegistrationRejected { native, .. } if native.contains("EnterRegion"))),
        "region=0 缺席即返拒面"
    );

    // positive：测试侧直挂（timer 注册行取得 t1 句柄→EnterRegion 落
    // [reg+0x34]=0x77）。
    let t1 = domain
        .core
        .registry
        .registrations()
        .iter()
        .find(|r| r.native.name == "TriggerRegisterTimerEvent")
        .expect("timer 注册行")
        .trigger;
    let rec = domain
        .core
        .registry
        .register(
            &domain.core.host,
            "TriggerRegisterEnterRegion",
            t1,
            None,
            Some(0x77),
            None,
        )
        .expect("直挂注册");
    assert_eq!(rec.region, Some(0x77));
    assert_eq!(rec.key, Some(KEY_ENTER_REGION));
    // region=0 直挂同样拒。
    let e = domain.core.registry.register(
        &domain.core.host,
        "TriggerRegisterLeaveRegion",
        t1,
        None,
        Some(0),
        None,
    );
    assert_eq!(e.unwrap_err(), TriggerEventReject::RegionAbsent);
}

// ===== 2) 检测链→火面全链 e2e：单位跨格入区域→enter 触发器点火 =====

#[test]
fn region_enter_full_chain_fires_registered_trigger() {
    let out = compile(SRC);
    let assembled = assemble(&out);
    let program = assembled.program();
    let mut domain = boot_domain(&program);
    run_main(&mut domain, &program);

    let t1 = domain
        .core
        .registry
        .registrations()
        .iter()
        .find(|r| r.native.name == "TriggerRegisterTimerEvent")
        .expect("timer 注册行")
        .trigger;
    // 双 region 注册：region 0x77（本链）+region 0x88（绑定门负面）。
    domain
        .core
        .registry
        .register(
            &domain.core.host,
            "TriggerRegisterEnterRegion",
            t1,
            None,
            Some(0x77),
            None,
        )
        .expect("region 0x77 注册");
    let t2;
    {
        // 第二触发器挂 region 0x88（CreateTrigger via 脚本无第二对象——测试
        // 侧以同触发器挂他 region：绑定门计数面由 0x88 行承担）。
        t2 = t1;
        domain
            .core
            .registry
            .register(
                &domain.core.host,
                "TriggerRegisterEnterRegion",
                t2,
                None,
                Some(0x88),
                None,
            )
            .expect("region 0x88 注册");
    }

    // 检测链：区域 0x21（=host id）覆盖格 (1,0)；单位 comp 从 (0,0)→(1,0)。
    let mut mgr = ProximityMap::new();
    mgr.attach((1, 0), 0x21, obj_flags::NOTIFIABLE);
    let mut comp = PosCompDetect {
        gate_a8: 1,
        cell: Some((0, 0)),
        owner_unit: 0, // 主单位句柄由下步换真实值。
    };
    let unit = *domain.core.units().keys().next().expect("main 造一单位");
    comp.owner_unit = unit;
    let report = detect_cell_change(&mut mgr, &mut comp, 9, (1, 0));
    assert_eq!(report.enter.len(), 1, "跨格 enter 一道");
    let rec = report.enter[0];
    assert_eq!(rec.tag, TAG_ENTER);
    assert!(report.leave.is_empty());

    // 白名单转发→路由→派发（provider 链门=在场）。
    assert_eq!(
        tag_filter_relay(&rec, true),
        RelayOutcome::Forwarded {
            tag: TAG_ENTER,
            target_bound: true
        }
    );
    let kind_ev = region_route(rec.tag).expect("enter 臂");
    let ev = region_dispatch(kind_ev, 0x77, &comp, true).expect("派发门过");
    assert_eq!(ev.attach_key, 0x401900c8);

    // 火面：region 0x77 行入桶（0x88 行绑定门拒）；filter 无（免检）。
    let fire = domain.emit_region_event(
        &program,
        RegionEventKind::Enter,
        0x77,
        ev.source_unit,
        &|_fh| true,
        true,
    );
    assert_eq!(fire.key, KEY_ENTER_REGION);
    assert!(!fire.report.gate_short_circuit, "0x77 行在桶");
    assert_eq!(fire.report.region_gate_rejected, 1, "0x88 行绑定门拒");
    assert_eq!(fire.report.dispatched.len(), 1);
    match &fire.report.dispatched[0].1 {
        war3::script_runtime::trigger_events::DispatchOutcome::Fired(r) => {
            assert!(r.eval_passed, "零条件 AND 评估过");
        }
        other => panic!("分发应 Fired：{other:?}"),
    }
    // 动作执行：trace=1（ActEnter 单次）+GetTriggerUnit 读回=进单位。
    assert_eq!(fire.report.action_runs.len(), 1, "动作环执行");
    let trace = domain.global("trace").expect("trace 全局").value;
    assert_eq!(trace, 1, "ActEnter 单次");
    let entered = domain.global("entered").expect("entered").value;
    assert_eq!(entered, unit, "GetTriggerUnit=进单位（ctx 事件源槽）");

    // journal：RegionEmitted→RegionFireCore→Dispatched→ActionRun 序。
    let kinds: Vec<&str> = domain
        .core
        .trigger_journal()
        .iter()
        .map(|e| &e.op)
        .filter(|op| {
            matches!(
                op,
                TriggerJournalOp::RegionEmitted { .. } | TriggerJournalOp::RegionFireCore { .. }
            ) || matches!(op, TriggerJournalOp::Dispatched { key, .. } if *key == KEY_ENTER_REGION)
        })
        .map(|op| match op {
            TriggerJournalOp::RegionEmitted { .. } => "RegionEmitted",
            TriggerJournalOp::RegionFireCore { .. } => "RegionFireCore",
            TriggerJournalOp::PlayerResultEmitted { .. } => "PlayerResultEmitted",
            TriggerJournalOp::PlayerResultFireCore { .. } => "PlayerResultFireCore",
            TriggerJournalOp::PlayerResultCleared { .. } => "PlayerResultCleared",
            _ => "Dispatched",
        })
        .collect();
    assert_eq!(kinds, vec!["RegionEmitted", "RegionFireCore", "Dispatched"]);
}

// ===== 3) filter 门与 leave 键 =====

#[test]
fn region_filter_gate_and_leave_key() {
    let out = compile(SRC);
    let assembled = assemble(&out);
    let program = assembled.program();
    let mut domain = boot_domain(&program);
    run_main(&mut domain, &program);
    let t1 = domain
        .core
        .registry
        .registrations()
        .iter()
        .find(|r| r.native.name == "TriggerRegisterTimerEvent")
        .expect("timer 注册行")
        .trigger;
    // filter=0x1234 句柄（评价面=调用方供给——VM filterfunc 接线=下一刀）。
    domain
        .core
        .registry
        .register(
            &domain.core.host,
            "TriggerRegisterEnterRegion",
            t1,
            None,
            Some(0x77),
            Some(0x1234),
        )
        .expect("带 filter 注册");
    let unit = *domain.core.units().keys().next().expect("单位");

    // filter 评价 false →全行 filter 门拒→短路。
    let fire = domain.emit_region_event(
        &program,
        RegionEventKind::Enter,
        0x77,
        unit,
        &|_| false,
        true,
    );
    assert!(fire.report.gate_short_circuit);
    assert_eq!(fire.report.filter_gate_rejected, 1);
    assert!(fire.report.action_runs.is_empty());

    // leave 键发射（0x80206）+同 region 行复用。
    domain
        .core
        .registry
        .register(
            &domain.core.host,
            "TriggerRegisterLeaveRegion",
            t1,
            None,
            Some(0x77),
            None,
        )
        .expect("leave 注册");
    let fire = domain.emit_region_event(
        &program,
        RegionEventKind::Leave,
        0x77,
        unit,
        &|_| true,
        true,
    );
    assert_eq!(fire.key, KEY_LEAVE_REGION);
    assert!(!fire.report.gate_short_circuit);
    assert_eq!(fire.report.dispatched.len(), 1);
}

#[test]
fn purchase_enter_evaluates_jass_region_filters() {
    let out = compile(
        r#"
type trigger extends handle
type region extends handle
type rect extends handle
type unit extends handle
globals
    unit shop = null
    unit filterUnit = null
    unit enteredUnit = null
    integer accepted = 0
    integer rejected = 0
endglobals
function AcceptSoldUnit takes nothing returns boolean
    set filterUnit = GetFilterUnit()
    return GetUnitTypeId(filterUnit) == 'hfoo'
endfunction
function RejectSoldUnit takes nothing returns boolean
    return GetFilterUnit() == shop
endfunction
function OnAccept takes nothing returns nothing
    set enteredUnit = GetTriggerUnit()
    set accepted = accepted + 1
endfunction
function OnReject takes nothing returns nothing
    set rejected = rejected + 1
endfunction
function main takes nothing returns nothing
    local region rg = CreateRegion()
    local trigger yes = CreateTrigger()
    local trigger no = CreateTrigger()
    set shop = CreateUnit(Player(0), 'hpea', 16.0, 16.0, 270.0)
    call RegionAddRect(rg, Rect(0.0, 0.0, 32.0, 32.0))
    call TriggerRegisterEnterRegion(yes, rg, Filter(function AcceptSoldUnit))
    call TriggerRegisterEnterRegion(no, rg, Filter(function RejectSoldUnit))
    call TriggerAddAction(yes, function OnAccept)
    call TriggerAddAction(no, function OnReject)
endfunction
"#,
    );
    let assembled = assemble(&out);
    let program = assembled.program();
    let mut domain = boot_domain(&program);
    run_main(&mut domain, &program);
    let shop = domain.global("shop").unwrap().value;
    let unit_id = i32::from_be_bytes(*b"hfoo");
    domain.core.register_sell_ability(SellUnitsAbility {
        owner: shop,
        sell_table: vec![unit_id],
    });

    let purchase = domain.execute_purchase(&program, &PurchaseRequest::new(shop, unit_id, 0));
    assert_eq!(purchase.outcome, PurchaseOutcome::Completed);
    assert_eq!(domain.global("filterUnit").unwrap().value, purchase.sold);
    assert_eq!(domain.global("enteredUnit").unwrap().value, purchase.sold);
    assert_eq!(domain.global("accepted").unwrap().value, 1);
    assert_eq!(domain.global("rejected").unwrap().value, 0);
}

// ===== 4) 源侧三态行收口断言（区域两行 Pending→Closed） =====

#[test]
fn region_source_rows_promoted_to_closed() {
    for name in ["TriggerRegisterEnterRegion", "TriggerRegisterLeaveRegion"] {
        let row = trigger_sources()
            .iter()
            .find(|r| r.name == name)
            .unwrap_or_else(|| panic!("{name} 行在册"));
        assert_eq!(row.status, ConsumerStatus::Closed, "{name} 升 Closed");
        assert!(row.chain.contains("E-0267"), "{name} 链文引用 E-0267");
    }
}

// ===== 5) 检测链边界：初始无旧格零双道+路由两臂 =====

#[test]
fn detect_first_cell_change_enter_only() {
    // 初始（无旧格）：首格变更仅 enter 道；leave 键路由臂在册。
    let mut mgr = ProximityMap::new();
    mgr.attach((2, 2), 0x21, obj_flags::NOTIFIABLE);
    let mut comp = PosCompDetect {
        gate_a8: 1,
        cell: None,
        owner_unit: 1,
    };
    // 初始入空格：旧格缺席→零 leave；新格空→零 enter。
    let r = detect_cell_change(&mut mgr, &mut comp, 9, (0, 0));
    assert!(r.enter.is_empty() && r.leave.is_empty(), "初始空格零双道");
    // 空格→区域格：enter 单道。
    let r = detect_cell_change(&mut mgr, &mut comp, 9, (2, 2));
    assert_eq!(r.enter.len(), 1);
    assert_eq!(r.leave.len(), 0);
    assert_eq!(region_route(TAG_LEAVE), Some(RegionEventKind::Leave));
}

#[test]
fn jass_creation_delivers_region_before_return_and_restores_nested_event() {
    let out = compile(
        r#"
type trigger extends handle
type region extends handle
type rect extends handle
type unit extends handle
type location extends handle
globals
    region outerRegion = null
    region innerRegion = null
    trigger outerTrigger = null
    unit outerUnit = null
    unit conditionUnit = null
    unit innerUnit = null
    unit innerReturned = null
    unit outerAfterNested = null
    unit outside = null
    integer actionCount = 0
    integer countAtReturn = 0
    integer rejectedCount = 0
    boolean outerContext = false
    boolean innerContext = false
endglobals
function OnlyFootmen takes nothing returns boolean
    return GetUnitTypeId(GetFilterUnit()) == 'hfoo'
endfunction
function Reject takes nothing returns boolean
    return false
endfunction
function OnOuterCondition takes nothing returns boolean
    set conditionUnit = GetTriggerUnit()
    return GetTriggeringRegion() == outerRegion and GetTriggeringTrigger() == outerTrigger
endfunction
function OnOuter takes nothing returns nothing
    set actionCount = actionCount + 1
    set outerUnit = GetTriggerUnit()
    set outerContext = GetTriggeringRegion() == outerRegion and GetTriggeringTrigger() == outerTrigger
    set innerReturned = CreateUnitAtLoc(Player(0), 'hfoo', Location(272.0, 272.0), 0.0)
    set outerAfterNested = GetTriggerUnit()
endfunction
function OnInner takes nothing returns nothing
    set actionCount = actionCount + 1
    set innerUnit = GetTriggerUnit()
    set innerContext = GetTriggeringRegion() == innerRegion
endfunction
function OnReject takes nothing returns nothing
    set rejectedCount = rejectedCount + 1
endfunction
function main takes nothing returns nothing
    local trigger inner = CreateTrigger()
    local trigger rejected = CreateTrigger()
    local unit returned = null
    set outerTrigger = CreateTrigger()
    set outerRegion = CreateRegion()
    set innerRegion = CreateRegion()
    call RegionAddRect(outerRegion, Rect(0.0, 0.0, 32.0, 32.0))
    call RegionAddRect(innerRegion, Rect(256.0, 256.0, 288.0, 288.0))
    call TriggerRegisterEnterRegion(outerTrigger, outerRegion, Filter(function OnlyFootmen))
    call TriggerRegisterEnterRegion(inner, innerRegion, null)
    call TriggerRegisterEnterRegion(rejected, outerRegion, Filter(function Reject))
    call TriggerAddCondition(outerTrigger, Condition(function OnOuterCondition))
    call TriggerAddAction(outerTrigger, function OnOuter)
    call TriggerAddAction(inner, function OnInner)
    call TriggerAddAction(rejected, function OnReject)
    set outside = CreateUnit(Player(0), 'hfoo', 144.0, 144.0, 0.0)
    set returned = CreateUnit(Player(0), 'hfoo', 16.0, 16.0, 0.0)
    if GetTriggeringRegion() == null and returned == outerUnit then
        set countAtReturn = actionCount
    endif
endfunction
"#,
    );
    let assembled = assemble(&out);
    let program = assembled.program();
    let mut domain = boot_domain(&program);
    run_main(&mut domain, &program);
    let value = |name| domain.global(name).unwrap().value;
    assert_ne!(value("outerUnit"), 0);
    assert_ne!(value("innerUnit"), 0);
    assert_ne!(value("outside"), value("outerUnit"));
    assert_eq!(value("conditionUnit"), value("outerUnit"));
    assert_eq!(value("outerAfterNested"), value("outerUnit"));
    assert_eq!(value("innerReturned"), value("innerUnit"));
    assert_eq!(value("outerContext"), 1);
    assert_eq!(value("innerContext"), 1);
    assert_eq!(value("countAtReturn"), 2);
    assert_eq!(value("rejectedCount"), 0);
}
