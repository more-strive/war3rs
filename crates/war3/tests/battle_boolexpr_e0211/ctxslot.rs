//! 臂内 fire 槽面（E-0211 增补Z-2 C12／Z-2§5 消费，2026-12-06）：
//! - 分发站四压 {2=触发器, 4=源格, 5=源借出, 6=id−0x80200}，**槽 3 全程零压**
//!   （F6.disp）；压槽 3 的只有激发核 0x6f245080（压 this）与 PEVT 通知
//!   0x6f25ef50（压播放器）；
//! - `GetTriggerPlayer`＝槽 3 读顶：**空槽返 0**（F6.gettp2）、已压读该值
//!   （F6.gettp）；臂内 fire 窗不压不清——空槽仍空、外层已压沿读；
//! - 槽 6 分量＝臂内 fire 目标窗内 `ctx_event_key` 置本 fire 键
//!   （`GetTriggerEventId 0x6f1e5d90`＝槽 6 读；GetTrainedUnit/GetDyingUnit 等
//!   键门＝0x6f1e5d90+0x80200 段比——E-0231/E-0269 在档）；
//! - fire 核/区域/物品/交互/建造/timer 各域层 fire 窗＝槽 3 **Undetermined**
//!   （压槽 3 形状在档〔E-0263〕而值面未钉——读方结构化拒，禁静默 0）。
//!
//! 槽 4（源格）：产品无读方原生在档——登记不接（消费注记Z-3）。槽 5（源借
//! 出）：读方 GetExpiredTimer（FUN_6f26b670(ctx,5)，E-0231 事实K）＋源值
//! （timer fire 窗源句柄）两要素在档且产品已接（`ctx_slot5` 窗）——已接线
//! 面不在本窗改，只登记对拍。

use super::jass;

const SRC_CTX: &str = "type trigger extends handle
type player extends handle
type eventid extends handle
globals
    trigger gt = null
    player saw_player = null
    eventid saw_eid = null
    integer seq = 0
endglobals
function cond_ctx takes nothing returns boolean
    set saw_player = GetTriggerPlayer()
    set saw_eid = GetTriggerEventId()
    set seq = seq * 10 + 1
    return true
endfunction
function act takes nothing returns nothing
    set seq = seq * 10 + 2
endfunction
function setup takes nothing returns nothing
    set gt = CreateTrigger()
    call TriggerRegisterPlayerEvent(gt, Player(1), 13)
    call TriggerAddCondition(gt, Condition(function cond_ctx))
    call TriggerAddAction(gt, function act)
endfunction
function fire_defeat takes nothing returns nothing
    call RemovePlayer(Player(1), 1)
    set seq = seq * 10 + 5
endfunction
function read_player takes nothing returns integer
    return GetHandleId(saw_player)
endfunction
function read_eid takes nothing returns integer
    return GetHandleId(saw_eid)
endfunction
function read_seq takes nothing returns integer
    return seq
endfunction
";

/// 臂内 fire（RemovePlayer）目标条件内的 GetTriggerPlayer＝空槽 0、
/// GetTriggerEventId＝槽 6（id−0x80200＝0x8020d−0x80200=13）——分发站不压
/// 槽 3（F6.disp）、槽 6 压 id−0x80200（F6.disp）；GetTriggerPlayer 空槽返 0
/// （F6.gettp2）。
#[test]
fn in_arm_fire_empty_slot_player_zero_and_slot6_event_id() {
    let out = jass::compile(SRC_CTX);
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    jass::run_fn(&mut domain, &program, "setup");
    domain.core.map_host_mut().slot_states.insert(1, 1);

    jass::run_fn(&mut domain, &program, "fire_defeat");
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_player"),
        0,
        "臂内 fire 不压槽 3：外层无事件窗＝空槽读顶返 0（F6.gettp2）"
    );
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_eid"),
        0x8020d - 0x80200,
        "槽 6 分量＝本 fire 键−0x80200（分发站四压之 {{6,键−0x80200}}）"
    );
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_seq"),
        125,
        "条件(1)→动作(2)→native 后续(5)——臂内 fire 照常"
    );
}

/// 外层已压（激发核/PEVT 通知窗语义的显式供给形）：臂内 fire 不压不清——
/// 目标条件沿读外层槽 3 值（非 0、非拒）。
#[test]
fn in_arm_fire_pushed_outer_reads_through() {
    let out = jass::compile(SRC_CTX);
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    jass::run_fn(&mut domain, &program, "setup");
    domain.core.map_host_mut().slot_states.insert(1, 1);
    // 外层窗已压（宿主/测试显式供给面——引擎语义＝激发核/PEVT 通知窗压栈值）。
    let outer = 0x5001;
    domain.core.set_ctx_slot3(outer);

    jass::run_fn(&mut domain, &program, "fire_defeat");
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_player"),
        outer,
        "臂内 fire 不压不清：外层已压沿读（非 0 非拒）"
    );
}

/// 纯 JASS 执行（无事件窗）：GetTriggerPlayer＝空槽 0（F6.gettp2——旧注
/// 「缺席＝结构化拒」作废；Z-2§5 定谳面）。
#[test]
fn plain_context_gettriggerplayer_returns_zero() {
    let src = "type player extends handle
globals
    player saw = null
endglobals
function probe takes nothing returns nothing
    set saw = GetTriggerPlayer()
endfunction
function read_saw takes nothing returns integer
    return GetHandleId(saw)
endfunction
";
    let out = jass::compile(src);
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    jass::run_fn(&mut domain, &program, "probe");
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_saw"),
        0,
        "无事件窗＝空槽读顶返 0（F6.gettp2）"
    );
}

/// 域层死亡 fire 窗＝槽 3 Undetermined（fire 核压槽 3 形状在档〔E-0263
/// FUN_6f26b980；Z-2§5 压 this〕、值面未钉）：窗内条件读 GetTriggerPlayer
/// ＝结构化拒——条件函数中止（叶状态≠1 计假）、**不得静默得 0**（红线）。
#[test]
fn death_window_gettriggerplayer_undetermined_rejects() {
    let src = "type trigger extends handle
type unit extends handle
type player extends handle
globals
    trigger gt = null
    unit u = null
    player saw = null
    integer cond_hits = 0
endglobals
function cond_ctx takes nothing returns boolean
    set cond_hits = cond_hits + 1
    set saw = GetTriggerPlayer()
    return true
endfunction
function setup takes nothing returns nothing
    set u = CreateUnit(Player(0), 'hpea', 0.0, 0.0, 270.0)
    set gt = CreateTrigger()
    call TriggerRegisterDeathEvent(gt, u)
    call TriggerAddCondition(gt, Condition(function cond_ctx))
endfunction
function read_u takes nothing returns integer
    return GetHandleId(u)
endfunction
function read_saw takes nothing returns integer
    return GetHandleId(saw)
endfunction
function read_hits takes nothing returns integer
    return cond_hits
endfunction
";
    let out = jass::compile(src);
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    jass::run_fn(&mut domain, &program, "setup");
    let unit = jass::read_int(&mut domain, &program, "read_u");

    let report = domain.emit_unit_death(&program, unit, None, true);
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_hits"),
        1,
        "条件函数进入一次（读前自增）"
    );
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_saw"),
        0,
        "set saw 未执行（读方在中止点之前）——槽 3 未静默落值"
    );
    for kr in &report.keys {
        if kr.gate_short_circuit {
            continue;
        }
        let fired = kr.dispatched.iter().any(|(_, outcome)| {
            matches!(
                outcome,
                war3::script_runtime::trigger_events::DispatchOutcome::Fired(r) if r.eval_passed
            )
        });
        assert!(
            !fired,
            "Undetermined 窗内 GetTriggerPlayer 拒 ⇒ 叶计假、不点火（禁静默 0）"
        );
    }
}

/// GetWinningPlayer（槽 3 第二读方）三态同步：空槽＝0（门 0x80200 过取槽 3，
/// 与 GetTriggerPlayer 同面）；已压＝该值。Undetermined 臂与 GetTriggerPlayer
/// 同策（同一三态模型、同站点位拒）——窗内可达面由死亡窗 pin
/// （`death_window_gettriggerplayer_undetermined_rejects`）承载。
#[test]
fn get_winning_player_three_state_sync() {
    let src = "type player extends handle
globals
    player saw = null
endglobals
function probe takes nothing returns nothing
    set saw = GetWinningPlayer()
endfunction
function read_saw takes nothing returns integer
    return GetHandleId(saw)
endfunction
";
    let out = jass::compile(src);
    let asm = jass::assemble(&out);
    let program = asm.program();

    // 空槽（Empty）：门过取槽 3＝0。
    let mut domain = jass::boot_domain(&program);
    domain.core.set_event_ctx(0x80200, 0);
    jass::run_fn(&mut domain, &program, "probe");
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_saw"),
        0,
        "空槽（Empty）＝0"
    );

    // 已压（Pushed）：沿读该值。
    let mut domain = jass::boot_domain(&program);
    domain.core.set_event_ctx(0x80200, 0);
    domain.core.set_ctx_slot3(0x5002);
    jass::run_fn(&mut domain, &program, "probe");
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_saw"),
        0x5002,
        "已压（Pushed）沿读该值"
    );
}
