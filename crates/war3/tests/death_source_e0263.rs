//! 死亡事件源消费 e2e（E-0263 触发器事件源第二刀消费窗，2026-11-17 写码班
//! W2 线A，纯消费零新 job）：headless 单位死亡→死亡触发器注册→fire 核
//! （FUN_6f245080 转录）三键发射→分发站→动作执行全链钉值断言。
//!
//! 消费面：
//! - **发射链**（E-0247 发射链单一源 `death_emission_keys`）：0x80214
//!   （owner 玩家桶——E-0263 §5 asm 钉勘正 E-0247「全域带」）→0x80235
//!   （单位自桶 FUN_6f65d6e0）→0x80259（widget 面 dedw notify 转换→sub
//!   桶）；每键=在册门 FUN_6f0566d0 零注册短路→FUN_6f245080 激发核
//!   （CScriptEvent{+8=key,+0x10=source}+源句柄注册=GetTriggerUnit 底座
//!   +"dcsw" 源活性门）→分发站→动作环。
//! - **死亡跨越**（E-0247 单一源＋增补三 K-1）：世界域裁定面=entity_store::
//!   death_gate_e0247（带下沿 L=DAT_6fb593e0=0.4f 位型 0x3ECC_CCCD、半宽
//!   eps=[0x6fbc5fd8]=0.005f 位型 0x3BA3_D70A，十六向量见本档
//!   `k1_band_vectors_lock`）；receive_damage 管线
//!   journal 零死亡发射键=E-0240 消费注记「真实分发=trigger_events 域」
//!   ——本 e2e=发射面（零世界模拟），跨越读数显式承载。
//! - **区域 pending 链**（E-0263 §3/§8）：登记面键值钉定（0x80205/0x80206）
//!   +零点火面断言（死亡发射通路永不触碰区域键——禁伪造点火）。

#![allow(dead_code)]

use war3::script_runtime::compiler;

use war3::entity_store::{death_band_fire, death_gate_e0247, DeathGateOutcome};
use war3::jass::stream::load_stream;
use war3::script_runtime::boot::{self, CompiledProgram};
use war3::script_runtime::compiler::{compile_unit, CompileOptions, SourceFile};
use war3::script_runtime::tick_exec::{DeathBucket, TickExecDomain, TriggerJournalOp};
use war3::script_runtime::trigger_events::{
    DEATH_EARLY_WARN_LIMIT, KEY_ENTER_REGION, KEY_LEAVE_REGION, KEY_PLAYER_UNIT_DEATH,
    KEY_UNIT_DEATH, KEY_WIDGET_DEATH,
};
use war3::world_events::{trigger_sources, ConsumerStatus};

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

/// 装配件（所有权件——CompiledProgram 全借用形）。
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

fn kind(op: &TriggerJournalOp) -> &'static str {
    match op {
        TriggerJournalOp::Registered { .. } => "Registered",
        TriggerJournalOp::GameStateWritten { .. } => "GameStateWritten",
        TriggerJournalOp::PlayerStateWritten { .. } => "PlayerStateWritten",
        TriggerJournalOp::RegistrationRejected { .. } => "RegistrationRejected",
        TriggerJournalOp::Family1Armed { .. } => "Family1Armed",
        TriggerJournalOp::Tick { .. } => "Tick",
        TriggerJournalOp::TimerFire { .. } => "TimerFire",
        TriggerJournalOp::Dispatched { .. } => "Dispatched",
        TriggerJournalOp::ActionRun { .. } => "ActionRun",
        // E-0211 增补Z 消费（2026-12-05）：条件叶逐条调码行。
        TriggerJournalOp::ConditionRun { .. } => "ConditionRun",
        TriggerJournalOp::TimerHandlerRun { .. } => "TimerHandlerRun",
        TriggerJournalOp::ReentrantDrain { .. } => "ReentrantDrain",
        TriggerJournalOp::HostRun { .. } => "HostRun",
        TriggerJournalOp::DeathEmitted { .. } => "DeathEmitted",
        TriggerJournalOp::DeathFireCore { .. } => "DeathFireCore",
        TriggerJournalOp::RegionEmitted { .. } => "RegionEmitted",
        TriggerJournalOp::RegionFireCore { .. } => "RegionFireCore",
        TriggerJournalOp::PlayerResultEmitted { .. } => "PlayerResultEmitted",
        TriggerJournalOp::PlayerResultFireCore { .. } => "PlayerResultFireCore",
        TriggerJournalOp::PlayerResultCleared { .. } => "PlayerResultCleared",
        TriggerJournalOp::GroupEnumCollected { .. } => "GroupEnumCollected",
        TriggerJournalOp::ForGroupPlanned { .. } => "ForGroupPlanned",
        TriggerJournalOp::ForGroupMemberRun { .. } => "ForGroupMemberRun",
        // E-0309 I3 消费（2026-12-02 I2-W）：物品事件发射两边。
        TriggerJournalOp::ItemEmitted { .. } => "ItemEmitted",
        TriggerJournalOp::ItemFireCore { .. } => "ItemFireCore",
        // GAME-TICK-W（R226 266cebde）三边——该窗漏更本表＝HEAD 既有编译红；
        // DOTA-PURCHASE-W（2026-12-17）加边时机械补全（kind 名对齐
        // tests/trigger_journal.rs 同名表）。
        TriggerJournalOp::FamilyDispatch { .. } => "FamilyDispatch",
        TriggerJournalOp::Family4Patrol { .. } => "Family4Patrol",
        TriggerJournalOp::Family4PatrolRejected { .. } => "Family4PatrolRejected",
        // DOTA-PURCHASE-W（2026-12-17）售卖单位购买域三边。
        TriggerJournalOp::PurchaseRequested { .. } => "PurchaseRequested",
        TriggerJournalOp::SellUnitEmitted { .. } => "SellUnitEmitted",
        TriggerJournalOp::SellUnitFireCore { .. } => "SellUnitFireCore",
    }
}

/// 三个死亡面触发器全注册源（引擎发射序钉值载体：player 线动作累 3/
/// unit 线累 2/widget 线累 1——fire 序=E-0247 发射链序 0x80214→0x80235
/// →0x80259 ⇒ trace 终值 321）。
const THREE_FACE_SRC: &str = "\
type trigger extends handle
type unit extends handle
type player extends handle
globals
    integer trace = 0
    integer fired_unit = 0
endglobals
function ActPlayerLine takes nothing returns nothing
    set trace = trace * 10 + 3
    set fired_unit = GetTriggerUnit()
endfunction
function ActUnitLine takes nothing returns nothing
    set trace = trace * 10 + 2
    set fired_unit = GetTriggerUnit()
endfunction
function ActWidgetLine takes nothing returns nothing
    set trace = trace * 10 + 1
    set fired_unit = GetTriggerUnit()
endfunction
function main takes nothing returns nothing
    local trigger tP = CreateTrigger()
    local trigger tU = CreateTrigger()
    local trigger tW = CreateTrigger()
    local unit u = CreateUnit(Player(0), 'hpea', 0.0, 0.0, 270.0)
    call TriggerRegisterPlayerUnitEvent(tP, Player(0), 20, null)
    call TriggerAddAction(tP, function ActPlayerLine)
    call TriggerRegisterUnitEvent(tU, u, 53)
    call TriggerAddAction(tU, function ActUnitLine)
    call TriggerRegisterDeathEvent(tW, u)
    call TriggerAddAction(tW, function ActWidgetLine)
    call SetUnitState(u, 0, 0.0)
endfunction";

// ===== 1) 全链 e2e：单位死亡→三键注册→fire 核→分发站→动作执行 =====

/// headless 单位死亡全链钉值：①死亡跨越=death_gate_e0247 世界域读数
/// （早警下界 0.1f——E-0247 单一源）；②发射序=三键引擎序（journal
/// DeathFireCore 键序+动作 trace=321 钉值——非 JASS API 名序）；③
/// GetTriggerUnit 读回=fire 核源句柄注册底座（E-0263 §5）；④逐键桶身份
/// 三桶钉值（OwnerPlayer/UnitSelf/WidgetDedwSub——E-0263 §5 asm 钉）。
/// E-0247 增补三 K-1 十六向量锁（`FloatListener_EntersBand@0x6f10e8c0`
/// dir=0；L=0.4f/eps=0.005f；真字节向量直取 e0247.md 事实二 L183）。
#[test]
fn k1_band_vectors_lock() {
    let l = f32::from_bits(0x3ECC_CCCD);
    let eps = f32::from_bits(0x3BA3_D70A);
    let upper = f32::from_bits(0x3ECF_5C29);
    assert_eq!(DEATH_EARLY_WARN_LIMIT, l);
    assert_eq!(
        war3::script_runtime::trigger_events::DEATH_EARLY_WARN_EPS,
        eps
    );
    assert_eq!(upper, 0.405_f32);
    // |0x3ecf5c2a−L| ≥ eps、|0x3ecf5c29−L| < eps（位型边界）。
    assert!((f32::from_bits(0x3ECF_5C2A) - l).abs() >= eps);
    assert!((upper - l).abs() < eps);

    // old=10（带外 >L）：new 落带内或带下触发，其余不触发。
    for new in [0.5_f32, f32::from_bits(0x3ECF_5C2A), 0.4051, 0.406] {
        assert!(
            !death_band_fire(10.0, new, false),
            "old=10 new={new} 不触发"
        );
    }
    for new in [upper, 0.4049_f32, 0.401, 0.4, 0.399, 0.2, 0.1, 0.0] {
        assert!(death_band_fire(10.0, new, false), "old=10 new={new} 触发");
    }
    // old 带内（0.405）→ 须 armed。
    assert!(!death_band_fire(upper, 0.2, false), "带内未 armed 不触发");
    assert!(death_band_fire(upper, 0.2, true), "带内 armed 触发");
    // old=0.3 未过 L 不触发。
    assert!(!death_band_fire(0.3, 0.0, false));
    // old=0x3ecf5c2a（带上界外）→ new=0.405 触发。
    assert!(death_band_fire(f32::from_bits(0x3ECF_5C2A), upper, false));
}

#[test]
fn death_chain_e2e_unit_death_fires_registered_triggers() {
    let out = compile(THREE_FACE_SRC);
    let assembled = assemble(&out);
    let program = assembled.program();
    let mut domain = boot_domain(&program);
    run_main(&mut domain, &program);

    // P③/P④ 边界：双 kind=显式输入（2=AND 族——空条件表折算=1 过 TEST；
    // timer 面 e2e 同形——kind↔ctor 写值映射未证，不推导）。
    let triggers: Vec<i32> = domain
        .core
        .registry
        .registrations()
        .iter()
        .map(|r| r.trigger)
        .collect();
    assert_eq!(triggers.len(), 3, "死亡面三触发器注册");

    let unit = *domain.core.units().keys().next().expect("main 造一单位");
    // 死亡跨越（世界域裁定面读数——E-0247 单一源；SetUnitState(u,0,0.0)
    // 已把生命写零）：K-1 带下沿 0.4f（位型 0x3ECC_CCCD）对合；旧值取带外
    // 高位 10.0（消费侧前提：上一生命 > 上沿 0x3ECF_5C29）。
    let life = domain.core.units()[&unit]
        .states
        .get(&0)
        .copied()
        .expect("UNIT_STATE_LIFE=0 写入记录面");
    assert_eq!(DEATH_EARLY_WARN_LIMIT, f32::from_bits(0x3ECC_CCCD));
    assert_eq!(
        death_gate_e0247(10.0, life, false, false),
        DeathGateOutcome::Died
    );

    // 发射（世界域调用面——跨域接缝显式：管线 journal 零死亡发射键，
    // 真实分发=trigger_events 域〔E-0240 消费注记〕）。
    let report = domain.emit_unit_death(&program, unit, None, true);

    // 报告面：三键序+三桶身份+逐键分发/动作。
    assert_eq!(report.unit, unit);
    assert_eq!(report.keys.len(), 3, "单位面三键并发（E-0247 发射链）");
    let want_keys = [KEY_PLAYER_UNIT_DEATH, KEY_UNIT_DEATH, KEY_WIDGET_DEATH];
    let want_buckets = [
        DeathBucket::OwnerPlayer,
        DeathBucket::UnitSelf,
        DeathBucket::WidgetDedwSub,
    ];
    for (i, kr) in report.keys.iter().enumerate() {
        assert_eq!(kr.key, want_keys[i], "键序=E-0247 发射链引擎序");
        assert_eq!(kr.bucket, want_buckets[i], "桶身份=E-0263 §5 asm 钉");
        assert!(!kr.gate_short_circuit, "键 0x{:x} 在册门应过", kr.key);
        assert_eq!(kr.dispatched.len(), 1, "每键一面触发器");
        match &kr.dispatched[0].1 {
            war3::script_runtime::trigger_events::DispatchOutcome::Fired(r) => {
                assert!(r.eval_passed, "键 0x{:x} 动作应过执行门", kr.key);
                assert_eq!(r.actions_queued, 1);
            }
            other => panic!("键 0x{:x} 分发应 Fired：{other:?}", kr.key),
        }
        assert_eq!(kr.action_runs.len(), 1, "动作环单条弹取");
        assert!(kr.action_runs[0].1.is_ok(), "动作 VM 应正常退出");
    }

    // journal 面：发射序逐边（DeathEmitted→（DeathFireCore→Dispatched
    // →ActionRun）×3 键序）。
    let js: Vec<&str> = domain
        .core
        .trigger_journal()
        .iter()
        .map(|e| kind(&e.op))
        .collect();
    let death_part: Vec<&&str> = js
        .iter()
        .skip(
            js.iter()
                .position(|k| *k == "DeathEmitted")
                .expect("发射边在档"),
        )
        .collect();
    assert_eq!(
        death_part,
        [
            &"DeathEmitted",
            &"DeathFireCore",
            &"Dispatched",
            &"ActionRun",
            &"DeathFireCore",
            &"Dispatched",
            &"ActionRun",
            &"DeathFireCore",
            &"Dispatched",
            &"ActionRun",
        ],
        "死亡链逐边落档（键序=引擎序）"
    );
    // DeathFireCore 键序+源读数。
    let fire_keys: Vec<u32> = domain
        .core
        .trigger_journal()
        .iter()
        .filter_map(|e| match &e.op {
            TriggerJournalOp::DeathFireCore { key, source, .. } => {
                assert_eq!(*source, unit, "CScriptEvent 源=垂死单位");
                Some(*key)
            }
            _ => None,
        })
        .collect();
    assert_eq!(fire_keys, want_keys);

    // 动作执行钉值：trace=321（发射序 3→2→1——非 JASS API 名序=证据序）；
    // GetTriggerUnit 读回=fire 核源句柄注册底座（E-0263 §5——三键同源）。
    let trace = domain.global("trace").expect("trace 全局").value;
    assert_eq!(trace, 321, "动作执行序钉值：0x80214→0x80235→0x80259");
    let fired_unit = domain.global("fired_unit").expect("fired_unit 全局").value;
    assert_eq!(fired_unit, unit, "GetTriggerUnit=CScriptEvent 源读回");
}

// ===== 2) 零注册短路：在册门 FUN_6f0566d0（gate 先于 AGILE 借出） =====

/// 无注册死亡发射：全键在册门短路（零 DeathFireCore 边=引擎 gate 先于
/// AGILE 借出/FUN_6f245080），零分发零动作，trace 不动。
#[test]
fn death_emission_without_registration_short_circuits() {
    let src = "\
type trigger extends handle
type unit extends handle
type player extends handle
globals
    integer trace = 0
endglobals
function main takes nothing returns nothing
    local unit u = CreateUnit(Player(0), 'hpea', 0.0, 0.0, 270.0)
    call SetUnitState(u, 0, 0.0)
endfunction";
    let out = compile(src);
    let assembled = assemble(&out);
    let program = assembled.program();
    let mut domain = boot_domain(&program);
    run_main(&mut domain, &program);
    let unit = *domain.core.units().keys().next().unwrap();

    let report = domain.emit_unit_death(&program, unit, Some(0), true);
    assert_eq!(report.keys.len(), 3);
    for kr in &report.keys {
        assert!(kr.gate_short_circuit, "键 0x{:x} 应在册门短路", kr.key);
        assert!(kr.dispatched.is_empty() && kr.action_runs.is_empty());
    }
    let js: Vec<&str> = domain
        .core
        .trigger_journal()
        .iter()
        .map(|e| kind(&e.op))
        .collect();
    assert!(js.contains(&"DeathEmitted"), "发射边在档");
    assert!(!js.contains(&"DeathFireCore"), "短路=零激发核边");
    assert!(!js.contains(&"Dispatched"), "短路=零分发边");
    assert_eq!(domain.global("trace").unwrap().value, 0, "零动作");
}

// ===== 3) 源活性门读数（"dcsw"）显式输入 =====

/// source_valid=false：分发站源有效性门挡（DispatchOutcome::SourceInvalid
/// ——E-0263 §5 fire 核内 tag "dcsw" vt+0x1c 门→分发站同门读数）。
#[test]
fn death_emission_source_liveness_gate_blocks() {
    let out = compile(THREE_FACE_SRC);
    let assembled = assemble(&out);
    let program = assembled.program();
    let mut domain = boot_domain(&program);
    run_main(&mut domain, &program);
    let unit = *domain.core.units().keys().next().unwrap();

    let report = domain.emit_unit_death(&program, unit, None, false);
    for kr in &report.keys {
        assert!(!kr.gate_short_circuit);
        match &kr.dispatched[0].1 {
            war3::script_runtime::trigger_events::DispatchOutcome::SourceInvalid => {}
            other => panic!("键 0x{:x} 源活性门应挡（SourceInvalid）：{other:?}", kr.key),
        }
        assert!(kr.action_runs.is_empty(), "源门挡=零动作");
    }
    assert_eq!(domain.global("trace").unwrap().value, 0);
}

// ===== 4) 区域 pending 链：登记面键值钉定+零点火面 =====

/// 区域注册面（E-0263 §5/§8 固定键 0x80205/0x80206）+缺席即返面
/// （E-0267 §6：null region 不注册——main 继续）+死亡发射键集钉值：
/// 死亡三键（区域键零触碰——区域键唯一入边=region_fire_e0267 emit 面）。
#[test]
fn region_keys_registered_but_never_fired_by_death_emission() {
    let src = "\
type trigger extends handle
type unit extends handle
type player extends handle
type region extends handle
type boolexpr extends handle
globals
    integer trace = 0
endglobals
function Act takes nothing returns nothing
    set trace = trace + 1
endfunction
function main takes nothing returns nothing
    local trigger tE = CreateTrigger()
    local trigger tL = CreateTrigger()
    local trigger tD = CreateTrigger()
    local unit u = CreateUnit(Player(0), 'hpea', 0.0, 0.0, 270.0)
    call TriggerRegisterEnterRegion(tE, null, null)
    call TriggerAddAction(tE, function Act)
    call TriggerRegisterLeaveRegion(tL, null, null)
    call TriggerAddAction(tL, function Act)
    call TriggerRegisterDeathEvent(tD, u)
    call TriggerAddAction(tD, function Act)
    call SetUnitState(u, 0, 0.0)
endfunction";
    let out = compile(src);
    let assembled = assemble(&out);
    let program = assembled.program();
    let mut domain = boot_domain(&program);
    run_main(&mut domain, &program);

    // P③/P④ 显式输入（死亡面分发过 kind 门；区域面永不分发——kinds 不涉）。

    // 登记面键值钉定（E-0267 收口后：null region=缺席即返——区域键**不入册**，
    // main 照常继续；键值面=键算术 0x80205/0x80206 经 region_fire_e0267 正路钉定）。
    let reg_keys: Vec<Option<u32>> = domain
        .core
        .registry
        .registrations()
        .iter()
        .map(|r| r.key)
        .collect();
    assert!(
        !reg_keys.contains(&Some(KEY_ENTER_REGION)) && !reg_keys.contains(&Some(KEY_LEAVE_REGION)),
        "null region 缺席即返——区域键不入册：{reg_keys:?}"
    );

    let unit = *domain.core.units().keys().next().unwrap();
    let report = domain.emit_unit_death(&program, unit, None, true);
    let fired_keys: Vec<u32> = report.keys.iter().map(|k| k.key).collect();
    assert_eq!(
        fired_keys,
        [KEY_PLAYER_UNIT_DEATH, KEY_UNIT_DEATH, KEY_WIDGET_DEATH],
        "死亡发射通路键集=死亡三键（区域键零触碰）"
    );
    assert!(!fired_keys.contains(&KEY_ENTER_REGION));
    assert!(!fired_keys.contains(&KEY_LEAVE_REGION));
    // 区域触发器零动作（零点火面——上游检测站未闭）。
    assert_eq!(
        domain.global("trace").unwrap().value,
        1,
        "仅 widget 死亡面动作"
    );

    // 源侧三态表：区域两行=E-0267 收口 Closed（emit_region_event 可执行
    // 通路；检测链=region_detect）。
    let rows = trigger_sources();
    let status = |name: &str| {
        rows.iter()
            .find(|e| e.name == name)
            .unwrap_or_else(|| panic!("{name} 缺行"))
            .status
    };
    assert_eq!(status("TriggerRegisterEnterRegion"), ConsumerStatus::Closed);
    assert_eq!(status("TriggerRegisterLeaveRegion"), ConsumerStatus::Closed);
    for e in rows.iter().filter(|e| e.name.contains("Region")) {
        assert!(
            e.chain.contains("E-0267") && e.chain.contains("emit_region_event"),
            "{} chain 应载明 E-0267 收口与可执行通路",
            e.name
        );
    }
}

// ===== 5) 分母对账（trigger_sources 三态扩张） =====

/// Closed 11/21 分母（E-0263 §6 定谳——与 trigger_journal::trigger_sources_
/// pinned 双侧对账）；死亡族三面行=Closed（emit_unit_death 可执行通路
/// e2e 本文件钉值）。
#[test]
fn trigger_sources_denominator_e0263() {
    let rows = trigger_sources();
    assert_eq!(rows.len(), 21, "分母=注册族 21 行");
    let closed = rows
        .iter()
        .filter(|e| e.status == ConsumerStatus::Closed)
        .count();
    let pending = rows
        .iter()
        .filter(|e| e.status == ConsumerStatus::Pending)
        .count();
    let unsupported = rows
        .iter()
        .filter(|e| e.status == ConsumerStatus::Unsupported)
        .count();
    assert_eq!(closed, 13, "E-0263 §6 11 行+E-0267 区域收口 2 行");
    assert_eq!(pending, 5, "E-0267 区域 2 行移出后的近闭/域在档面");
    assert_eq!(unsupported, 3, "无证据域红线 3 行");
    assert_eq!(closed + pending + unsupported, 21, "三态完备");
    // 死亡族三面（发射通路=本文件 e2e 钉值）。
    for name in [
        "TriggerRegisterDeathEvent",
        "TriggerRegisterUnitEvent",
        "TriggerRegisterPlayerUnitEvent",
    ] {
        let e = rows.iter().find(|r| r.name == name).unwrap();
        assert_eq!(e.status, ConsumerStatus::Closed, "{name}");
        assert!(
            e.chain.contains("emit_unit_death"),
            "{name} 应载明可执行通路"
        );
    }
}
