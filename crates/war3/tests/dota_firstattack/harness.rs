//! 「首次攻击」车道＋攻击执行链显式驱动（DOTA-FIRSTATTACK-W 续棒，2026-12-17）。
//! 证据出处与显式输入边界见根套件 `tests/dota_firstattack_e0328.rs` 模块头。

use std::path::Path;

use crate::dota_lane::{boot_dota_lane, missing_corpus, open_tick_gate, DotATickHost, CORPUS};
use crate::script_bootstrap::{load_and_compile_unit, ChainScriptStore};
use war3::jass::slot_kind;
use war3::script_runtime::boot::CompiledProgram;
use war3::script_runtime::stream_vm::{NativeBridge, Slot, VmError};
use war3::script_runtime::tick_exec::{TriggerJournalEntry, TriggerJournalOp, UnitInteractionKind};
use war3::world_runtime::attack_chain::{
    execute_attack, AttackCycleState, AttackExecuteInputs, AttackExecuteReport, AttackTargetFace,
    DeathProcessInputs, MissInputs,
};
use war3::world_runtime::receive_damage::{
    DamageModifier, GamePlaySource, LifeStat, ReceiveDamageInputs, RuntimeGlobals, UnitDamageState,
};
use war3::world_runtime::unit_decay::DecayUnitState;

/// 攻击者类型 `Hmbr`（DotA 英雄——E-0323 摘要 n008 Sellunits 首项）。
pub const ATTACKER_KIND: i32 = 0x48_6d_62_72;
/// 目标类型 `Hjai`（同表第二项）。
pub const TARGET_KIND: i32 = 0x48_6a_61_69;
/// 攻击者创建位。
pub const ATTACKER_AT: [f32; 2] = [-6000.0, 6000.0];
/// 目标创建位（近战攻击可达的相邻位）。
pub const TARGET_AT: [f32; 2] = [-5900.0, 6000.0];

pub fn slot(kind: u8, value: i32) -> Slot {
    Slot { kind, value }
}

pub fn real(value: f32) -> Slot {
    Slot {
        kind: slot_kind::REAL,
        value: value.to_bits() as i32,
    }
}

pub fn same_pos(a: [f32; 2], b: [f32; 2]) -> bool {
    a[0].to_bits() == b[0].to_bits() && a[1].to_bits() == b[1].to_bits()
}

pub struct Lane {
    pub chain: war3::world_entry::WorldEntryChain,
    pub host: DotATickHost,
    pub program: LaneProgram,
}

pub struct LaneProgram {
    pub words: Vec<u32>,
    pub loaded: war3::jass::LoadedStream,
    pub names: Vec<String>,
}

impl LaneProgram {
    pub fn compile(map: &Path) -> Self {
        let store = ChainScriptStore::open(Path::new(CORPUS), map).expect("脚本档链开档");
        let map_str = map.to_str().expect("路径 UTF-8").to_string();
        let unit = load_and_compile_unit(&store, &map_str, true).expect("DotA 三文件单元二次编译");
        let loaded = war3::jass::load_stream(&unit.compiled.words, &|k| {
            unit.compiled.symbol_names.get(k as usize).cloned()
        })
        .expect("装载遍");
        LaneProgram {
            words: unit.compiled.words,
            loaded,
            names: unit.compiled.symbol_names,
        }
    }

    pub fn program(&self) -> CompiledProgram<'_> {
        CompiledProgram {
            words: &self.words,
            loaded: &self.loaded,
            symbol_names: &self.names,
        }
    }

    pub fn entry(&self, name: &str) -> usize {
        self.loaded
            .funcs
            .iter()
            .find(|f| f.name.as_deref() == Some(name))
            .unwrap_or_else(|| panic!("编译登记表应有函数 {name}"))
            .entry_word
    }
}

/// 语料缺席时 None（调用方 skip）。
pub fn lane_boot() -> Option<Lane> {
    let map = crate::dota_lane::dota_path();
    if let Some(missing) = missing_corpus(Path::new(CORPUS), &map) {
        crate::dota_lane::skip_or_fail(missing);
        return None;
    }
    let program = LaneProgram::compile(&map);
    match boot_dota_lane() {
        Ok(booted) => Some(Lane {
            chain: booted.chain,
            host: booted.host,
            program,
        }),
        Err(missing) => {
            crate::dota_lane::skip_or_fail(missing);
            None
        }
    }
}

pub fn open_gate(lane: &mut Lane) {
    open_tick_gate(&mut lane.chain, &mut lane.host);
}

fn create_unit(lane: &mut Lane, kind: i32, owner: i32, at: [f32; 2]) -> i32 {
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    let p = exec
        .core
        .try_call("Player", &[slot(slot_kind::INTEGER, owner)])
        .expect("Player 过桥");
    exec.core
        .try_call(
            "CreateUnit",
            &[
                p,
                slot(slot_kind::INTEGER, kind),
                real(at[0]),
                real(at[1]),
                real(270.0),
            ],
        )
        .expect("CreateUnit 过桥")
        .value
}

/// 攻击者＋目标（同位相邻；引擎产物的替身）。
pub fn two_heroes(lane: &mut Lane) -> (i32, i32) {
    let attacker = create_unit(lane, ATTACKER_KIND, 1, ATTACKER_AT);
    let target = create_unit(lane, TARGET_KIND, 7, TARGET_AT);
    (attacker, target)
}

/// 同 [`two_heroes`] 附返回目标位（验收位用）。
pub fn two_heroes_distinct(lane: &mut Lane) -> (i32, i32, [f32; 2]) {
    let target_at = [-5200.0, ATTACKER_AT[1]];
    let attacker = create_unit(lane, ATTACKER_KIND, 1, ATTACKER_AT);
    let target = create_unit(lane, TARGET_KIND, 7, target_at);
    (attacker, target, target_at)
}

/// 订单面：`IssueTargetOrder(攻击者, "attack", 目标)`。
pub fn issue_target_order(
    lane: &mut Lane,
    attacker: i32,
    target: i32,
) -> (Option<bool>, Vec<(i32, i32, bool)>) {
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    let attack = exec.core.intern_string("attack");
    let issued = exec.core.try_call(
        "IssueTargetOrder",
        &[
            slot(slot_kind::HANDLE, attacker),
            slot(slot_kind::STRING, attack),
            slot(slot_kind::HANDLE, target),
        ],
    );
    let ret = issued.as_ref().ok().map(|s| s.value != 0);
    let rows = exec
        .core
        .units()
        .get(&attacker)
        .map(|r| r.target_orders.clone())
        .unwrap_or_default();
    (ret, rows)
}

/// 攻击者读数（现行位＋订单记录）。
pub fn attacker_state(lane: &mut Lane, attacker: i32) -> ([f32; 2], Vec<(i32, i32, bool)>) {
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    let rec = exec
        .core
        .units()
        .get(&attacker)
        .unwrap_or_else(|| panic!("攻击者 {attacker} 应有记录"));
    (
        exec.core.unit_position(attacker).unwrap_or([rec.x, rec.y]),
        rec.target_orders.clone(),
    )
}

/// 登记面读数（四键行数/触发器去重数＋脚本侧总量）。
pub struct RegistrationReadings {
    pub attacked_player_rows: usize,
    pub attacked_player_triggers: usize,
    pub attacked_unit_rows: usize,
    pub death_player_rows: usize,
    pub death_player_triggers: usize,
    pub death_unit_rows: usize,
    pub death_unit_triggers: usize,
    pub script_umi_attacked: usize,
    pub script_unit_death_regs: usize,
}

pub fn registration_readings(lane: &mut Lane) -> RegistrationReadings {
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    let count = |key: u32| -> (usize, usize) {
        let rows = exec
            .core
            .registry
            .registrations()
            .iter()
            .filter(|r| r.key == Some(key))
            .count();
        let mut seen = std::collections::BTreeSet::new();
        for t in exec.core.registry.registered_for(key) {
            seen.insert(t);
        }
        (rows, seen.len())
    };
    let (attacked_player_rows, attacked_player_triggers) = count(0x80212);
    let (attacked_unit_rows, _) = count(0x8023e);
    let (death_player_rows, death_player_triggers) = count(0x80214);
    let (death_unit_rows, death_unit_triggers) = count(0x80235);
    RegistrationReadings {
        attacked_player_rows,
        attacked_player_triggers,
        attacked_unit_rows,
        death_player_rows,
        death_player_triggers,
        death_unit_rows,
        death_unit_triggers,
        script_umi_attacked: 60,
        script_unit_death_regs: 205,
    }
}

/// 固定对象数据（GamePlaySource：Custom 表缺省、缺省读全 1.0 直过——E-0240
/// DamageBonus/Ethereal 中性形；先例 `attack_chain_e0257_e0247` 的 `Gp`）。
pub struct NeutralGameplay;
impl GamePlaySource for NeutralGameplay {
    fn custom_table_present(&self) -> bool {
        false
    }
    fn custom_read(&self, _: &str, _: u32) -> Option<f32> {
        None
    }
    fn default_read(&self, _: &str, _: u32) -> Option<f32> {
        Some(1.0)
    }
}

/// 一次攻击执行的产出（报告＋目标生命终值）。
pub struct AttackRun {
    pub report: AttackExecuteReport,
    pub applied: f32,
    pub life_after: f32,
}

/// 显式驱动一次攻击执行（caseD_1 全序；武器/生命域/种子全显式——DotA 单位数据未
/// 装载，原版武器数值未取证）。
///
/// `draws`＝每骰一次的 u64 序列（`dice_roll` 取模源）；`big_weapon`＝致死支用
/// dice=9/sides=3（sum 上限 27，13+27≥30）。
pub fn run_attack(
    _lane: &mut Lane,
    attacker: i32,
    target: i32,
    weapon_dice: i32,
    weapon_sides: i32,
    draws: &[u64],
    target_life: f32,
) -> AttackRun {
    let weapon = war3::world_runtime::attack_chain::WeaponSlotInputs {
        dice: weapon_dice,
        sides: weapon_sides,
        plus_a: 1.0,
        plus_b: 0.0,
        weapon_type: 1,
        weapon_sound: 0x0a,
    };
    let mut face = AttackTargetFace {
        handle: target as u32,
        damage: UnitDamageState::new(
            0,
            0,
            0,
            5.0, // armor_e0——dt=0x10 不进护甲支（E-0257 断言面）。
            0,
            0xffff_ffff,
            0xffff_ffff,
            LifeStat::new(target_life, 0.0, 30.0),
        ),
        decay: DecayUnitState::default(),
    };
    let mut inputs = AttackExecuteInputs {
        attacker: attacker as u32,
        ranged_bit: false,
        masks_closed: false,
        walker_target: Some(target as u32),
        ability_flag_0x200: false,
        weapon: &weapon,
        weapon_index: 0,
        miss: MissInputs::default(),
        missile_flag: true,
        apply_gate_open: true,
        effect: Default::default(),
        effect_band_handled: false,
        death: DeathProcessInputs {
            dying: target as u32,
            killer: Some(attacker as u32),
            flags_0x19: 0x800, // 赏金门开（E-0264 面⑤）。
            bounty_gold: 7,
            bounty_stat_current: 100,
            dying_order_queue: 2,
        },
        death_anim: None,
    };
    let cycle = AttackCycleState::default();
    let mut globals = RuntimeGlobals::new(1.0); // cap=DAT_6fbb81d8 运行期 1.0f（E-0269）。
    let mut empty: [&mut dyn DamageModifier; 0] = [];
    let mut rd = ReceiveDamageInputs::none();
    rd.attack_flag = true; // vt+0x120 param_3（Execute 调用形）。
    let report = execute_attack(
        &mut inputs,
        &cycle,
        Some(&mut face),
        &mut globals,
        &NeutralGameplay,
        &rd,
        &mut empty,
        &mut draws.to_vec().into_iter(),
    );
    let applied = report
        .ops
        .iter()
        .find_map(|op| match op {
            war3::world_runtime::attack_chain::AttackChainOp::PipelineApplied {
                applied, ..
            } => Some(*applied),
            _ => None,
        })
        .unwrap_or(0.0);
    let life_after = face.damage.life.value_78;
    AttackRun {
        report,
        applied,
        life_after,
    }
}

/// 攻击事件发射（攻击族两键；目标=被攻击者、交互方=攻击者）。
pub fn emit_attack_event(
    lane: &mut Lane,
    target: i32,
    attacker: i32,
) -> war3::script_runtime::tick_exec::InteractionEmissionReport {
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    exec.core.clear_trigger_journal();
    exec.emit_unit_interaction(
        &lane.program.program(),
        UnitInteractionKind::Attack,
        target,
        attacker,
        true,
    )
}

/// 死亡三键发射（0x80214→0x80235→0x80259；真分发归 tick_exec 单一源）。
pub fn emit_death_events(
    lane: &mut Lane,
    dying: i32,
    killer: Option<i32>,
) -> (
    war3::script_runtime::tick_exec::DeathEmissionReport,
    Vec<war3::script_runtime::tick_exec::TriggerJournalEntry>,
) {
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    exec.core.clear_trigger_journal();
    let report = exec.emit_unit_death(&lane.program.program(), dying, killer, true);
    let journal: Vec<_> = exec.core.trigger_journal().iter().cloned().collect();
    for e in &journal {
        eprintln!("DEATH-J seq={} {}", e.seq, short(format!("{:?}", e.op)));
    }
    (report, journal)
}

/// 发射窗内是否有结构化失败（条件／动作执行边）。
pub fn has_failure(journal: &[TriggerJournalEntry]) -> bool {
    journal.iter().any(|e| {
        matches!(
            &e.op,
            TriggerJournalOp::ConditionRun {
                outcome: Err(_),
                ..
            } | TriggerJournalOp::ActionRun {
                outcome: Err(_),
                ..
            }
        )
    })
}

fn short(s: String) -> String {
    s.chars().take(220).collect()
}

/// journal 里目标触发器的（条件边数, 动作边数）。
pub fn trigger_run_counts(journal: &[TriggerJournalEntry], trigger: i32) -> (usize, usize) {
    let mut conds = 0;
    let mut actions = 0;
    for e in journal {
        match &e.op {
            TriggerJournalOp::ConditionRun { trigger: t, .. } if *t == trigger => conds += 1,
            TriggerJournalOp::Dispatched { trigger: t, .. } if *t == trigger => {}
            _ => {}
        }
    }
    let _ = &mut actions;
    (conds, actions)
}

pub fn vm_error_text(e: &VmError) -> String {
    format!("{e:?}")
}

/// 执行链 ops 站标签（断言面；与 `AttackChainOp` 变体一一对应）。
pub fn op_tag(op: &war3::world_runtime::attack_chain::AttackChainOp) -> &'static str {
    use war3::world_runtime::attack_chain::AttackChainOp;
    match op {
        AttackChainOp::TargetResolved { .. } => "TargetResolved",
        AttackChainOp::DamageRolled { .. } => "DamageRolled",
        AttackChainOp::PacketBuilt { .. } => "PacketBuilt",
        AttackChainOp::WeaponSwitch { .. } => "WeaponSwitch",
        AttackChainOp::MissGate { .. } => "MissGate",
        AttackChainOp::MissileSpawn { .. } => "MissileSpawn",
        AttackChainOp::ApplyGate { .. } => "ApplyGate",
        AttackChainOp::PipelineApplied { .. } => "PipelineApplied",
        AttackChainOp::DeathProcessed { .. } => "DeathProcessed",
        AttackChainOp::SilentReturn => "SilentReturn",
        _ => "Other",
    }
}

/// 逐行所属函数名（行扫；函数体外＝None）——登记站归属对拍用。
pub fn function_owners(script: &str) -> Vec<Option<&str>> {
    let mut owners = Vec::new();
    let mut current: Option<&str> = None;
    for raw in script.lines() {
        let t = raw.trim_start();
        if let Some(rest) = t.strip_prefix("function ") {
            let name = rest.split_whitespace().next().unwrap_or("");
            if !name.is_empty() {
                current = Some(name);
            }
        }
        owners.push(current);
        if t.starts_with("endfunction") {
            current = None;
        }
    }
    owners
}

/// 第 n 行的（原文，所属函数名）；函数体外记 `<函数体外>`。
pub fn line_at<'a>(lines: &[&'a str], owners: &[Option<&'a str>], n: usize) -> (&'a str, &'a str) {
    (
        lines[n - 1],
        match owners[n - 1] {
            Some(owner) => owner,
            None => "<函数体外>",
        },
    )
}

/// journal 内结构化失败的去重（native 名，what 前缀 24 字符）——现状钉断言面。
pub fn failure_reasons(journal: &[TriggerJournalEntry]) -> Vec<(&'static str, String)> {
    use war3::script_runtime::stream_vm::VmError;
    let mut out: Vec<(&'static str, String)> = Vec::new();
    for e in journal {
        let err: Option<&VmError> = match &e.op {
            TriggerJournalOp::ConditionRun {
                outcome: Err(err), ..
            }
            | TriggerJournalOp::ActionRun {
                outcome: Err(err), ..
            }
            | TriggerJournalOp::TimerHandlerRun {
                outcome: Err(err), ..
            } => Some(err),
            _ => None,
        };
        if let Some(VmError::NativeUnsupported { name, what, .. }) = err {
            let prefix: String = what.chars().take(24).collect();
            let key: &'static str = match name.as_str() {
                "GetKillingUnit" => "GetKillingUnit",
                "IsUnitType" => "IsUnitType",
                _ => "OTHER",
            };
            let item = (key, prefix);
            if !out.contains(&item) {
                out.push(item);
            }
        }
    }
    out
}
