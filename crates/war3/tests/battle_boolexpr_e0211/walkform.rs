//! C11 走查形（E-0211 增补Z-2 Z-2§4——2026-12-06 BOOLEXPR-4 消费）：
//! ForForce 活掩码位走查／组走查＝调用时快照＋逐项活门／力核＝活下标 0..11＋
//! cap 逐迭代活读＋逐迭代活读过滤指针／ForceEnumPlayers 门序。
//!
//! 预期值来源（机械解析，不手抄）：
//! - `evidence/summaries/e0211-boolexpr-ev2-emu.txt` §F5 行（force=0x2A·计数 3、
//!   cap=0x0A·计数 2·探到下标 3、livefilter=0x02、forforce=0x0A·{1,3}、snap 三项
//!   D 不访、livegate B 跳 A,C 走、fe1=掩码 0·过滤零调、fe2=0x2A、fe3=0x2A·pf×3）；
//! - `docs/evidence/e0328.md` Q2（核 `0x6f211290` 逐句 #1 入口三清＋filter 持久化
//!   [force+0x38]、勘注「`cmp edi,0xc; jb`＝严格 0..11 不含中立槽 12..15」）；
//! - `docs/evidence/e0269.md`（跳板 `FUN_6f2123d0` 恒返 1 不早退＝全成员必执行；
//!   非零错误走 `FUN_6f7e3900` 后仍恒返 1）。
//!
//! 标注纪律：臂内**增位**变体与「Err 结局续行」＝契约文本推导、非向量（Z-2§4
//! 只钉臂内清位；F5.break0 的走查核内部 0 断走门在原生路径不可达——原生回调
//! 恒为恒返 1 跳板，裁定见 `collections.rs` ForGroup 臂注释与消费注记Z-4）。

#![allow(dead_code)]

use war3::jass::slot_kind;
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::{TriggerJournalOp, PLAYER_HANDLE_BASE};

use super::jass;

const TYPES: &str = "type group extends handle
type unit extends handle
type player extends handle
type force extends handle
";

fn handle(h: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: h,
    }
}

fn force_mask(domain: &mut jass::Domain, f: i32) -> u32 {
    let mut mask = 0u32;
    for cand in 0..16 {
        let v = domain
            .core
            .try_call(
                "IsPlayerInForce",
                &[handle(PLAYER_HANDLE_BASE + cand), handle(f)],
            )
            .expect("IsPlayerInForce")
            .value;
        if v != 0 {
            mask |= 1 << cand;
        }
    }
    mask
}

fn force_count(domain: &mut jass::Domain, f: i32) -> u32 {
    domain
        .core
        .player_trig_geom()
        .players
        .force_counts
        .get(&f)
        .copied()
        .unwrap_or(0)
}

/// journal `ForGroupMemberRun` 的成员序（排空走查面）。
fn member_runs(domain: &jass::Domain) -> Vec<i32> {
    domain
        .core
        .trigger_journal()
        .iter()
        .filter_map(|e| match &e.op {
            TriggerJournalOp::ForGroupMemberRun { member, .. } => Some(*member),
            _ => None,
        })
        .collect()
}

/// journal `ForGroupMemberRun` 的 Err 结局序（真=该跳 Err）。
fn member_run_errs(domain: &jass::Domain) -> Vec<bool> {
    domain
        .core
        .trigger_journal()
        .iter()
        .filter_map(|e| match &e.op {
            TriggerJournalOp::ForGroupMemberRun { outcome, .. } => Some(outcome.is_err()),
            _ => None,
        })
        .collect()
}

fn planned_members(domain: &jass::Domain) -> Vec<i32> {
    domain
        .core
        .trigger_journal()
        .iter()
        .filter_map(|e| match &e.op {
            TriggerJournalOp::ForGroupPlanned { members, .. } => Some(*members),
            _ => None,
        })
        .collect()
}

fn set_slots(domain: &mut jass::Domain, slots: &[i32]) {
    for &s in slots {
        domain.core.map_host_mut().slot_states.insert(s, 1);
    }
}

// ===== (a) ForForce 活掩码位走查（F5.forforce） =====

const SRC_FORFORCE: &str = "
globals
    force ff = null
    force inner_force = null
    integer runs = 0
    integer at_return = 0
    integer inner_player = 0
    integer restored_player = 0
endglobals
function inner_cb takes nothing returns nothing
    set inner_player = GetHandleId(GetEnumPlayer())
endfunction
function fcb takes nothing returns nothing
    set runs = runs + 1
    if GetEnumPlayer() == Player(1) then
        call ForceRemovePlayer(ff, Player(5))
        call ForForce(inner_force, function inner_cb)
        set restored_player = GetHandleId(GetEnumPlayer())
    endif
endfunction
function forcerun takes nothing returns nothing
    set ff = CreateForce()
    call ForceAddPlayer(ff, Player(1))
    call ForceAddPlayer(ff, Player(3))
    call ForceAddPlayer(ff, Player(5))
    set inner_force = CreateForce()
    call ForceAddPlayer(inner_force, Player(7))
    call ForForce(ff, function fcb)
    set at_return = runs
endfunction
function read_ff takes nothing returns integer
    return GetHandleId(ff)
endfunction
function read_runs takes nothing returns integer
    return runs
endfunction
";

/// F5.forforce：掩码逐位活读——玩家 1 的动作臂内清位 5 ⇒ 位 3 仍走、位 5 跳过；
/// 掩码终值 0x0A、槽 0xb 压弹 2 次；登记 journal=登记时点计数 3（外壳面沿留）。
#[test]
fn forforce_live_mask_bit_walk_clear_skips() {
    let out = jass::compile(&format!("{TYPES}{SRC_FORFORCE}"));
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    jass::run_fn(&mut domain, &program, "forcerun");
    // 登记时点掩码 {1,3,5}＝journal 计数 3（活读一次，外壳面）。
    assert_eq!(planned_members(&domain), vec![3, 1]);
    // 原调用返回前走查活掩码。位 1 的回调清掉位 5，位 3 仍执行。
    assert_eq!(domain.global("at_return").unwrap().value, 2);
    assert_eq!(domain.global("inner_player").unwrap().value, PLAYER_HANDLE_BASE + 7);
    assert_eq!(domain.global("restored_player").unwrap().value, PLAYER_HANDLE_BASE + 1);
    assert_eq!(
        member_runs(&domain),
        vec![
            PLAYER_HANDLE_BASE + 7,
            PLAYER_HANDLE_BASE + 1,
            PLAYER_HANDLE_BASE + 3,
        ],
        "内层回调先完成，外层走查跳过已清掉的位 5"
    );
    assert!(domain.drive_forforce(&program).is_empty());
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_runs"),
        2,
        "回调两跳"
    );
    let f = jass::read_int(&mut domain, &program, "read_ff");
    assert_eq!(
        force_mask(&mut domain, f),
        0x0A,
        "掩码终值=0x0A（F5.forforce）"
    );
    assert_eq!(domain.core.ctx_slot11(), None, "排空后槽 11 已弹");
}

const SRC_FORFORCE_ADD_ABOVE: &str = "
globals
    force ff2 = null
    integer runs_a = 0
endglobals
function fcb2 takes nothing returns nothing
    set runs_a = runs_a + 1
    if GetEnumPlayer() == Player(1) then
        call ForceAddPlayer(ff2, Player(4))
    endif
endfunction
function forcerun2 takes nothing returns nothing
    set ff2 = CreateForce()
    call ForceAddPlayer(ff2, Player(1))
    call ForceAddPlayer(ff2, Player(3))
    call ForForce(ff2, function fcb2)
endfunction
function read_ff2 takes nothing returns integer
    return GetHandleId(ff2)
endfunction
";

/// 臂内**增位**（当前位之上）即入走查（位 1 动作增位 4 ⇒ 位 3 后位 4 入走查）
/// ——契约文本推导、非向量（Z-2§4 只钉臂内清位；测试名标明）。
#[test]
fn forforce_arm_added_bit_above_current_joined_contract_derived_not_vector() {
    let out = jass::compile(&format!("{TYPES}{SRC_FORFORCE_ADD_ABOVE}"));
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    jass::run_fn(&mut domain, &program, "forcerun2");
    assert_eq!(
        member_runs(&domain),
        vec![
            PLAYER_HANDLE_BASE + 1,
            PLAYER_HANDLE_BASE + 3,
            PLAYER_HANDLE_BASE + 4
        ],
        "位 1 动作增位 4 ⇒ 位 3 后位 4 即入走查（逐位活读推导形）"
    );
    let f = jass::read_int(&mut domain, &program, "read_ff2");
    assert_eq!(
        force_mask(&mut domain, f),
        0x1A,
        "掩码终值 {{1,3,4}}=0x1A（1+3 初始＋4 臂内增位）"
    );
}

const SRC_FORFORCE_ADD_BELOW: &str = "
globals
    force ff3 = null
    integer runs_b = 0
endglobals
function fcb3 takes nothing returns nothing
    set runs_b = runs_b + 1
    if GetEnumPlayer() == Player(2) then
        call ForceAddPlayer(ff3, Player(0))
    endif
endfunction
function forcerun3 takes nothing returns nothing
    set ff3 = CreateForce()
    call ForceAddPlayer(ff3, Player(2))
    call ForForce(ff3, function fcb3)
endfunction
function read_ff3 takes nothing returns integer
    return GetHandleId(ff3)
endfunction
";

/// 臂内**增位**（当前位之下）不复访——契约文本推导、非向量。
#[test]
fn forforce_arm_added_bit_below_current_not_revisited_contract_derived_not_vector() {
    let out = jass::compile(&format!("{TYPES}{SRC_FORFORCE_ADD_BELOW}"));
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    jass::run_fn(&mut domain, &program, "forcerun3");
    assert_eq!(
        member_runs(&domain),
        vec![PLAYER_HANDLE_BASE + 2],
        "位 2 动作增位 0（当前位之下）⇒ 不复访——「大于当前位」门推导形"
    );
    let f = jass::read_int(&mut domain, &program, "read_ff3");
    assert_eq!(
        force_mask(&mut domain, f),
        0x05,
        "掩码终值含增位 0（置位生效）但位 0 不走查"
    );
}

// ===== (b) 组走查＝调用时快照＋逐项活门（F5.snap／F5.livegate／F5.break0） =====

const SRC_GROUP_WALK: &str = "
globals
    group gg = null
    unit ua = null
    unit ub = null
    unit uc = null
    unit ud = null
    integer acts = 0
endglobals
function gcb takes nothing returns nothing
    set acts = acts + 1
    if acts == 1 then
        call GroupAddUnit(gg, ud)
    endif
endfunction
function setup takes nothing returns nothing
    set ua = CreateUnit(Player(0), 'hfoo', 1.0, 1.0, 0.0)
    set ub = CreateUnit(Player(0), 'hfoo', 2.0, 2.0, 0.0)
    set uc = CreateUnit(Player(0), 'hfoo', 3.0, 3.0, 0.0)
    set ud = CreateUnit(Player(0), 'hfoo', 4.0, 4.0, 0.0)
    set gg = CreateGroup()
    call GroupAddUnit(gg, ua)
    call GroupAddUnit(gg, ub)
    call GroupAddUnit(gg, uc)
endfunction
function forgroup takes nothing returns nothing
    call ForGroup(gg, function gcb)
endfunction
function read_ua takes nothing returns integer
    return GetHandleId(ua)
endfunction
function read_ub takes nothing returns integer
    return GetHandleId(ub)
endfunction
function read_uc takes nothing returns integer
    return GetHandleId(uc)
endfunction
function read_ud takes nothing returns integer
    return GetHandleId(ud)
endfunction
function read_acts takes nothing returns integer
    return acts
endfunction
";

/// F5.snap：调用时快照——首项臂内 GroupAddUnit 追加 D ⇒ D 不访（快照 A,B,C 三项）。
#[test]
fn forgroup_snapshot_call_time_added_member_not_visited() {
    let out = jass::compile(&format!("{TYPES}{SRC_GROUP_WALK}"));
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    domain.core.typed_unit_name_register("hfoo", 0x6866_6f6f);
    jass::run_fn(&mut domain, &program, "setup");
    jass::run_fn(&mut domain, &program, "forgroup");
    // 登记时点快照=3（F5.snap cap=-1 ⇒ min(-1,计数)=计数）。
    assert_eq!(planned_members(&domain), vec![3], "快照三项");
    domain.drive_forgroup(&program);
    let (ua, ub, uc, ud) = (
        jass::read_int(&mut domain, &program, "read_ua"),
        jass::read_int(&mut domain, &program, "read_ub"),
        jass::read_int(&mut domain, &program, "read_uc"),
        jass::read_int(&mut domain, &program, "read_ud"),
    );
    assert_eq!(
        member_runs(&domain),
        vec![ua, ub, uc],
        "走查按快照 A,B,C——臂内追加的 D 不访（F5.snap）"
    );
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_acts"),
        3,
        "回调三跳"
    );
    // 组记录现含 D（GroupAddUnit 即时生效）——快照不保护新增、走查不回看。
    let g = domain.core.groups().keys().copied().next().unwrap();
    let members = domain.core.groups()[&g].members.clone();
    assert_eq!(members.len(), 4, "组记录=快照三项+追加 D");
    assert!(members.contains(&ud), "D 已入组记录");
}

/// F5.livegate：逐项活门——首项臂内 RemoveUnit 掉后面成员 ⇒ 该成员跳过、其后
/// 成员照走（引擎句柄表项 −2 已销门的产品承载＝removed 旗活性复检）。
#[test]
fn forgroup_live_gate_removed_member_skipped_walk_continues() {
    let src = "
globals
    group gg2 = null
    unit ua2 = null
    unit ub2 = null
    unit uc2 = null
    integer acts2 = 0
endglobals
function gcb2 takes nothing returns nothing
    set acts2 = acts2 + 1
    if GetEnumUnit() == ua2 then
        call RemoveUnit(ub2)
    endif
endfunction
function setup2 takes nothing returns nothing
    set ua2 = CreateUnit(Player(0), 'hfoo', 1.0, 1.0, 0.0)
    set ub2 = CreateUnit(Player(0), 'hfoo', 2.0, 2.0, 0.0)
    set uc2 = CreateUnit(Player(0), 'hfoo', 3.0, 3.0, 0.0)
    set gg2 = CreateGroup()
    call GroupAddUnit(gg2, ua2)
    call GroupAddUnit(gg2, ub2)
    call GroupAddUnit(gg2, uc2)
endfunction
function forgroup2 takes nothing returns nothing
    call ForGroup(gg2, function gcb2)
endfunction
function read_acts2 takes nothing returns integer
    return acts2
endfunction
";
    let out = jass::compile(&format!("{TYPES}{src}"));
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    domain.core.typed_unit_name_register("hfoo", 0x6866_6f6f);
    jass::run_fn(&mut domain, &program, "setup2");
    jass::run_fn(&mut domain, &program, "forgroup2");
    domain.drive_forgroup(&program);
    // 走查 A（臂内移除 B）、B 活门拒、C 照走——快照不保护已销句柄（F5.livegate
    // 走查 A,C）。
    assert_eq!(member_runs(&domain).len(), 2, "走查 A,C（B 活门拒）");
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_acts2"),
        2,
        "回调两跳"
    );
}

/// F5.break0 双层裁定行为面（契约文本推导、非向量）：走查核内部的「回调返 0
/// 断走」门在原生路径不可达——原生回调恒为跳板 FUN_6f2123d0（恒返 1；非零错误
/// 走 FUN_6f7e3900 后仍恒返 1，E-0269）⇒ 全成员必执行。产品承载＝首跳 Err 结局
/// （结构化拒＝引擎跳板错误形）不影响走查续行、后继照走。拒面发生器＝
/// `GetTriggerUnit()`（零参：fire 事件源槽缺席＝E-0263 §5 结构化拒——走查
/// 回调无 fire 窗恒拒；旧发生器 `GetTournamentScore(null)` 已落真臂
/// 〔E-0278 面③未决②定谳消费＝JGAP-Q7-W〕不再拒；更旧发生器
/// `DestroyForce` 已落延迟关系解除请求登记静默形〔E-0292 消费 R137〕）。
#[test]
fn forgroup_member_run_error_walk_continues_trampoline_always_one() {
    let src = "
globals
    group gg3 = null
    unit ua3 = null
    unit ub3 = null
    unit uc3 = null
    integer acts3 = 0
endglobals
function gcb3 takes nothing returns nothing
    set acts3 = acts3 + 1
    if GetEnumUnit() == ua3 then
        call GetTriggerUnit()
    endif
endfunction
function setup3 takes nothing returns nothing
    set ua3 = CreateUnit(Player(0), 'hfoo', 1.0, 1.0, 0.0)
    set ub3 = CreateUnit(Player(0), 'hfoo', 2.0, 2.0, 0.0)
    set uc3 = CreateUnit(Player(0), 'hfoo', 3.0, 3.0, 0.0)
    set gg3 = CreateGroup()
    call GroupAddUnit(gg3, ua3)
    call GroupAddUnit(gg3, ub3)
    call GroupAddUnit(gg3, uc3)
endfunction
function forgroup3 takes nothing returns nothing
    call ForGroup(gg3, function gcb3)
endfunction
function read_acts3 takes nothing returns integer
    return acts3
endfunction
";
    let out = jass::compile(&format!("{TYPES}{src}"));
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    domain.core.typed_unit_name_register("hfoo", 0x6866_6f6f);
    jass::run_fn(&mut domain, &program, "setup3");
    jass::run_fn(&mut domain, &program, "forgroup3");
    domain.drive_forgroup(&program);
    // 全成员必执行（E-0269 跳板恒返 1）：首跳 Err（GetTriggerUnit 结构化拒——
    // 走查回调无 fire 事件源窗；旧发生器 GetTournamentScore 已落 E-0278 真
    // 臂、DestroyForce 已落 E-0292 请求登记静默形）后走查续行、B/C 照走
    // ——F5.break0 的走查核 0 断走门无产品对应层（裁定＝消费注记Z-4，不改
    // 行为）。
    assert_eq!(member_runs(&domain).len(), 3, "三跳全走（无断走形）");
    assert_eq!(
        member_run_errs(&domain),
        vec![true, false, false],
        "首跳 Err、后继 Ok——结局不门走查"
    );
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_acts3"),
        3,
        "回调三跳"
    );
}

// ===== (c) 力核＝活下标 0..11＋cap 活读＋逐迭代活读过滤指针 =====

const SRC_FORCE_DOMAIN: &str = "
globals
    force ff5 = null
    integer hits = 0
    integer hits2 = 0
    integer h1 = 0
    integer h2 = 0
endglobals
function keep_all takes nothing returns boolean
    set hits = hits + 1
    return true
endfunction
function keep_all2 takes nothing returns boolean
    set hits2 = hits2 + 1
    return true
endfunction
function reject_all takes nothing returns boolean
    set h2 = h2 + 1
    return false
endfunction
function keep_first takes nothing returns boolean
    set h1 = h1 + 1
    if GetFilterPlayer() == Player(1) then
        call ForceEnumPlayers(ff5, Filter(function reject_all))
    endif
    return true
endfunction
function setup5 takes nothing returns nothing
    set ff5 = CreateForce()
endfunction
function fe_null takes nothing returns nothing
    call ForceEnumPlayers(ff5, null)
endfunction
function fe_leaf takes nothing returns nothing
    call ForceEnumPlayers(ff5, Filter(function keep_all))
endfunction
function fe_cap takes nothing returns nothing
    call ForceEnumPlayersCounted(ff5, Filter(function keep_all2), 2)
endfunction
function fe_live takes nothing returns nothing
    call ForceEnumPlayers(ff5, Filter(function keep_first))
endfunction
function read_ff5 takes nothing returns integer
    return GetHandleId(ff5)
endfunction
function read_hits takes nothing returns integer
    return hits
endfunction
function read_hits2 takes nothing returns integer
    return hits2
endfunction
function read_h1 takes nothing returns integer
    return h1
endfunction
function read_h2 takes nothing returns integer
    return h2
endfunction
";

/// F5.force ＋ E-0328 勘注（`cmp edi,0xc; jb`＝严格 0..11）：中立槽 12..15 不探
/// ——槽 12 有状态也不入掩码；{1,3,5} 全入＝掩码 0x2A、计数=3；含叶过滤逐候选
/// 恰 3 调（非空槽才调，F5.fe3 同面）。
#[test]
fn force_enum_players_twelve_slot_domain_neutral_slots_unprobed() {
    let out = jass::compile(&format!("{TYPES}{SRC_FORCE_DOMAIN}"));
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    jass::run_fn(&mut domain, &program, "setup5");
    set_slots(&mut domain, &[1, 3, 5, 12]);
    let f = jass::read_int(&mut domain, &program, "read_ff5");

    // null 过滤＝Once 路：掩码 0x2A（位 12 不置——0..11 严格）、计数 3
    // （F5.force：掩码=0x2A、计数 IntMini=3）。
    jass::run_fn(&mut domain, &program, "fe_null");
    assert_eq!(
        force_mask(&mut domain, f),
        0x2A,
        "{{1,3,5}} 全入＝0x2A；中立槽 12 不探（0..11 严格）"
    );
    assert_eq!(force_count(&mut domain, f), 3, "计数 cell=3（F5.force）");

    // 含叶＝PerCandidate 路：过滤逐候选恰 3 调（{{1,3,5}}），掩码 0x2A。
    jass::run_fn(&mut domain, &program, "fe_leaf");
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_hits"),
        3,
        "过滤逐候选恰 3 调（非空槽才调）"
    );
    assert_eq!(force_mask(&mut domain, f), 0x2A, "PerCandidate 路掩码=0x2A");
    assert_eq!(force_count(&mut domain, f), 3);
}

/// F5.cap：cap=2 ⇒ 逐迭代活读计数、收满 2 即断——下标只探到 3（槽 5 零触：
/// 过滤恰 2 调）；掩码=0x0A、计数=2。
#[test]
fn force_enum_counted_cap_live_stop_probes_to_index_three() {
    let out = jass::compile(&format!("{TYPES}{SRC_FORCE_DOMAIN}"));
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    jass::run_fn(&mut domain, &program, "setup5");
    set_slots(&mut domain, &[1, 3, 5]);
    let f = jass::read_int(&mut domain, &program, "read_ff5");
    jass::run_fn(&mut domain, &program, "fe_cap");
    assert_eq!(
        force_mask(&mut domain, f),
        0x0A,
        "cap=2 ⇒ 掩码=0x0A {{1,3}}（F5.cap）"
    );
    assert_eq!(force_count(&mut domain, f), 2, "计数=2（F5.cap）");
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_hits2"),
        2,
        "过滤恰 2 调（槽 5 在收满后零触——探到下标 3 即断）"
    );
}

/// F5.livefilter：过滤指针逐迭代活读（写方＝核入口自身持久化 [force+0x38]，
/// E-0328 核逐句 #1；JASS 可见改写触发面＝同 force 嵌套枚举的入口持久化）。
/// 首评（玩家 1）臂内嵌套 ForceEnumPlayers 换挂过滤 ⇒ 玩家 3/5 用新过滤（恒 0
/// 拒）——掩码终值 0x02（F5.livefilter）；过滤调用序 keep_first×1、reject_all
/// ×5（嵌套枚举 3＋外层后继 2）。
#[test]
fn force_enum_live_filter_pointer_reread_per_iteration() {
    let out = jass::compile(&format!("{TYPES}{SRC_FORCE_DOMAIN}"));
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    jass::run_fn(&mut domain, &program, "setup5");
    set_slots(&mut domain, &[1, 3, 5]);
    let f = jass::read_int(&mut domain, &program, "read_ff5");
    jass::run_fn(&mut domain, &program, "fe_live");
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_h1"),
        1,
        "外层过滤首评恰 1 次（玩家 1）"
    );
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_h2"),
        5,
        "嵌套换挂过滤＝嵌套枚举 3 调（{{1,3,5}}）＋外层玩家 3/5 活读新过滤 2 调"
    );
    assert_eq!(
        force_mask(&mut domain, f),
        0x02,
        "掩码终值=0x02（F5.livefilter：换挂后玩家 3/5 用新指针=0 拒）"
    );
    assert_eq!(force_count(&mut domain, f), 1, "计数=1");
    // 记录格承载：核入口持久化的过滤句柄＝嵌套枚举实参（[force+0x38] 语义）。
    let flt = domain
        .core
        .forces()
        .get(&f)
        .and_then(|r| r.filter)
        .expect("核入口持久化 filter 至记录格");
    let node = domain.core.host.boolexpr_node(flt);
    assert!(
        matches!(
            node,
            Some(war3::world_runtime::boolexpr::ExprNode::Filter { .. })
        ),
        "持久化格＝嵌套枚举的过滤式（bExp 校验后持久化）"
    );
}

/// 核入口持久化（E-0328 核逐句 #1）：null 过滤＝置空（None）；不可达句柄＝置空；
/// 可解析过滤式＝句柄持久化。Once/PerCandidate 两路同形。
#[test]
fn force_enum_persists_filter_cell_at_entry() {
    let out = jass::compile(&format!("{TYPES}{SRC_FORCE_DOMAIN}"));
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    jass::run_fn(&mut domain, &program, "setup5");
    set_slots(&mut domain, &[1, 3, 5]);
    let f = jass::read_int(&mut domain, &program, "read_ff5");

    // ① null 过滤（Once 路）→ 置空。
    jass::run_fn(&mut domain, &program, "fe_null");
    assert_eq!(
        domain.core.forces().get(&f).and_then(|r| r.filter),
        None,
        "null 过滤持久化=置空（'bExp' 校验不过→0）"
    );
    // ② 不可达句柄（bridge，Once 路）→ 置空。
    domain
        .core
        .try_call("ForceEnumPlayers", &[handle(f), handle(0x1234)])
        .expect("不可达句柄＝置空全过");
    assert_eq!(
        domain.core.forces().get(&f).and_then(|r| r.filter),
        None,
        "不可达句柄持久化=置空"
    );
    // ③ 可解析过滤式（含叶、VM 在场＝PerCandidate 路）→ 句柄持久化。
    jass::run_fn(&mut domain, &program, "fe_leaf");
    let persisted = domain
        .core
        .forces()
        .get(&f)
        .and_then(|r| r.filter)
        .expect("核入口持久化 filter");
    assert_ne!(persisted, 0, "持久化格=过滤式句柄");
    // ④ 桥级同形（无 VM、无叶复合式＝Once 路）：And(null,null) 持久化。
    let and0 = domain
        .core
        .try_call("And", &[handle(0), handle(0)])
        .expect("And")
        .value;
    domain
        .core
        .try_call("ForceEnumPlayers", &[handle(f), handle(and0)])
        .expect("无叶复合式一次性判定");
    assert_eq!(
        domain.core.forces().get(&f).and_then(|r| r.filter),
        Some(and0),
        "Once 路持久化＝本次过滤式句柄"
    );
}

// ===== (d) ForceEnumPlayers 门序（F5.fe1..3） =====

/// F5.fe1：力句柄不解析（null）⇒ 整体不枚举——过滤函数零调、掩码无从写、
/// 静默返回（力借用先于过滤借用的可观测面；产品＝分类〔只读树形、不调过滤
/// 函数〕先于力门，无可观测差异——消费注记Z-4 写明不改）。
#[test]
fn force_enum_fe1_force_unresolvable_filter_zero_calls() {
    let src = "
globals
    integer hits3 = 0
endglobals
function keep_all3 takes nothing returns boolean
    set hits3 = hits3 + 1
    return true
endfunction
function fe1 takes nothing returns nothing
    call ForceEnumPlayers(null, Filter(function keep_all3))
endfunction
function read_hits3 takes nothing returns integer
    return hits3
endfunction
";
    let out = jass::compile(&format!("{TYPES}{src}"));
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    jass::run_fn(&mut domain, &program, "fe1");
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_hits3"),
        0,
        "力句柄不解析 ⇒ 过滤函数零调（F5.fe1 借用恰 1 次＝力借用）"
    );
}

/// F5.fe2：力解析过、过滤借用返 0（不可达句柄＝置空）⇒ {1,3,5} 全入＝0x2A。
#[test]
fn force_enum_fe2_filter_unresolvable_all_admitted() {
    let out = jass::compile(&format!("{TYPES}{SRC_FORCE_DOMAIN}"));
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    jass::run_fn(&mut domain, &program, "setup5");
    set_slots(&mut domain, &[1, 3, 5]);
    let f = jass::read_int(&mut domain, &program, "read_ff5");
    domain
        .core
        .try_call("ForceEnumPlayers", &[handle(f), handle(0x1234)])
        .expect("过滤置空全过（F5.fe2）");
    assert_eq!(
        force_mask(&mut domain, f),
        0x2A,
        "{{1,3,5}} 全入＝0x2A（F5.fe2）"
    );
    assert_eq!(force_count(&mut domain, f), 3, "计数=3");
}

/// F5.fe3：两借用均过 ⇒ 走查同力核——含叶过滤逐玩家三评全收＝掩码 0x2A
/// （过滤调用迹 pf×3 的产品对应＝逐候选恰 3 调）。
#[test]
fn force_enum_fe3_both_gates_pass_same_as_core() {
    let out = jass::compile(&format!("{TYPES}{SRC_FORCE_DOMAIN}"));
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    jass::run_fn(&mut domain, &program, "setup5");
    set_slots(&mut domain, &[1, 3, 5]);
    let f = jass::read_int(&mut domain, &program, "read_ff5");
    jass::run_fn(&mut domain, &program, "fe_leaf");
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_hits"),
        3,
        "过滤逐玩家三评（F5.fe3 trace pf×3）"
    );
    assert_eq!(force_mask(&mut domain, f), 0x2A, "掩码=0x2A（F5.fe3）");
    assert_eq!(force_count(&mut domain, f), 3, "计数=3");
}
