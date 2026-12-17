//! 「施法与购物」车道＋物品事件/施法状态机显式驱动（DOTA-CASTSHOP-W 续棒 2，
//! 2026-12-17）。证据出处与显式输入边界见根套件 `tests/dota_castshop_e0328.rs`
//! 模块头。

use std::path::Path;

use crate::dota_lane::{boot_dota_lane, missing_corpus, open_tick_gate, DotATickHost, CORPUS};
use crate::script_bootstrap::{load_and_compile_unit, ChainScriptStore};
use war3::jass::slot_kind;
use war3::script_runtime::boot::CompiledProgram;
use war3::script_runtime::stream_vm::{NativeBridge, Slot, VmError};
use war3::script_runtime::tick_exec::{TriggerJournalEntry, TriggerJournalOp};
use war3::world_runtime::item::ItemEventKind;

/// 英雄类型 `Hmbr`（E-0323 摘要 n008 Sellunits 首项——施法者/携带者替身）。
pub const HERO_KIND: i32 = 0x48_6d_62_72;

pub fn slot(kind: u8, value: i32) -> Slot {
    Slot { kind, value }
}

pub fn real(value: f32) -> Slot {
    Slot {
        kind: slot_kind::REAL,
        value: value.to_bits() as i32,
    }
}

pub fn fourcc(text: &[u8; 4]) -> i32 {
    i32::from_be_bytes(*text)
}

pub fn fourcc_of(name: &str) -> i32 {
    fourcc(name.as_bytes().try_into().expect("fourCC 四字节"))
}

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

pub fn line_at<'a>(lines: &[&'a str], owners: &[Option<&'a str>], n: usize) -> (&'a str, &'a str) {
    (
        lines[n - 1],
        match owners[n - 1] {
            Some(owner) => owner,
            None => "<函数体外>",
        },
    )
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

/// 创建（英雄替身，物品）对——玩家桶事件的源与载体。
pub fn create_unit_with_item(lane: &mut Lane) -> (i32, i32) {
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    let p = exec
        .core
        .try_call("Player", &[slot(slot_kind::INTEGER, 1)])
        .expect("Player 过桥");
    let unit = exec
        .core
        .try_call(
            "CreateUnit",
            &[
                p,
                slot(slot_kind::INTEGER, HERO_KIND),
                real(-6000.0),
                real(6000.0),
                real(270.0),
            ],
        )
        .expect("CreateUnit 过桥")
        .value;
    let item = exec
        .core
        .try_call(
            "CreateItem",
            &[
                slot(slot_kind::INTEGER, fourcc_of("gold")),
                real(-6000.0),
                real(6000.0),
            ],
        )
        .expect("CreateItem 过桥")
        .value;
    (unit, item)
}

/// 在册（行数, 触发器数）读面。
pub fn reg_count(lane: &mut Lane, key: u32) -> (usize, usize) {
    let exec = lane.chain.script_exec_mut().expect("车道在场");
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
}

/// 登记面读数（施法五键双桶＋物品三键双桶＋PAWN）。
pub struct RegistrationReadings {
    pub spell_cast_p: (usize, usize),
    pub spell_effect_p: (usize, usize),
    pub spell_finish_p: (usize, usize),
    pub spell_channel_p: (usize, usize),
    pub spell_endcast_p: (usize, usize),
    pub spell_cast_u: (usize, usize),
    pub spell_effect_u: (usize, usize),
    pub spell_finish_u: (usize, usize),
    pub spell_channel_u: (usize, usize),
    pub spell_endcast_u: (usize, usize),
    pub item_drop_p: (usize, usize),
    pub item_pickup_p: (usize, usize),
    pub item_use_p: (usize, usize),
    pub item_drop_u: (usize, usize),
    pub item_pickup_u: (usize, usize),
    pub item_use_u: (usize, usize),
    pub pawn: (usize, usize),
}

pub fn registration_readings(lane: &mut Lane) -> RegistrationReadings {
    RegistrationReadings {
        spell_channel_p: reg_count(lane, 0x80310),
        spell_cast_p: reg_count(lane, 0x80311),
        spell_effect_p: reg_count(lane, 0x80312),
        spell_finish_p: reg_count(lane, 0x80313),
        spell_endcast_p: reg_count(lane, 0x80314),
        spell_channel_u: reg_count(lane, 0x80321),
        spell_cast_u: reg_count(lane, 0x80322),
        spell_effect_u: reg_count(lane, 0x80323),
        spell_finish_u: reg_count(lane, 0x80324),
        spell_endcast_u: reg_count(lane, 0x80325),
        item_drop_p: reg_count(lane, 0x80230),
        item_pickup_p: reg_count(lane, 0x80231),
        item_use_p: reg_count(lane, 0x80232),
        item_drop_u: reg_count(lane, 0x80255),
        item_pickup_u: reg_count(lane, 0x80256),
        item_use_u: reg_count(lane, 0x80257),
        pawn: reg_count(lane, 0x8030F),
    }
}

/// 物品事件发射（Pickup 两键；单位＝事件源、物品＝被操作物品槽）。
pub fn emit_pickup(
    lane: &mut Lane,
    unit: i32,
    item: i32,
) -> (
    war3::script_runtime::tick_exec::ItemEmissionReport,
    Vec<TriggerJournalEntry>,
) {
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    exec.core.clear_trigger_journal();
    let report = exec.emit_item_event(
        &lane.program.program(),
        ItemEventKind::Pickup,
        unit,
        item,
        true,
    );
    let journal: Vec<_> = exec.core.trigger_journal().iter().cloned().collect();
    for e in &journal {
        if matches!(
            &e.op,
            TriggerJournalOp::ConditionRun {
                outcome: Err(_),
                ..
            } | TriggerJournalOp::ActionRun {
                outcome: Err(_),
                ..
            }
        ) {
            eprintln!("ITEM-J {}", e.seq);
        }
    }
    (report, journal)
}

/// 施法 EFFECT 事件显式发射（验收位通道：fire 窗口置键与源＋能力 id 载荷域）。
pub fn emit_spell_effect(
    lane: &mut Lane,
    unit: i32,
    ability: u32,
) -> (
    Vec<(i32, war3::script_runtime::trigger_events::DispatchOutcome)>,
    Vec<TriggerJournalEntry>,
) {
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    let key = 0x80312;
    let mut order = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for trigger in exec.core.registry.registered_for(key) {
        if seen.insert(trigger) {
            order.push(trigger);
        }
    }
    exec.core.clear_trigger_journal();
    exec.core.set_event_ctx(key, unit);
    exec.core.set_event_ctx_field20(ability as i32);
    let mut fired = Vec::new();
    for trigger in &order {
        let (outcome, _) = exec.fire_trigger(&lane.program.program(), *trigger, key, true);
        fired.push((*trigger, outcome));
    }
    exec.core.clear_event_ctx();
    let journal: Vec<_> = exec.core.trigger_journal().iter().cloned().collect();
    for (trigger, outcome) in &fired {
        eprintln!("SPELL-FIRE trigger={trigger} {outcome:?}");
    }
    (fired, journal)
}

/// journal 内结构化失败的去重（native 名，what 前缀 24 字符）。
pub fn failure_reasons(journal: &[TriggerJournalEntry]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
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
            let item = (name.clone(), prefix);
            if !out.contains(&item) {
                out.push(item);
            }
        }
    }
    out
}

/// 显式 `ItemState`（gold 替身）。
pub fn new_item(type_id: i32) -> war3::world_runtime::item::ItemState {
    war3::world_runtime::item::ItemState::new(type_id as u32, -6000.0, 6000.0)
}

pub fn set_charges(item: &mut war3::world_runtime::item::ItemState, charges: i32) {
    war3::world_runtime::item::set_item_charges(item, charges);
}

pub fn consume(
    item: &mut war3::world_runtime::item::ItemState,
    emit_use: impl FnMut(Option<i32>),
) -> war3::world_runtime::item::ConsumeOutcome {
    war3::world_runtime::item::consume_charge(item, emit_use)
}

/// 显式 `CAbility`（fourCC 替身，无 def 行视图）。
pub fn new_ability(id: u32) -> war3::world_runtime::spell::ability::CAbility {
    war3::world_runtime::spell::ability::CAbility::new(id, None)
}

/// 施法状态机玩家桶驱动（cast=0 一口气形）：begin_channel 后的 emitted 事件码序
/// 列与能力 `+0x20` 旗终值。
pub fn run_cast_player() -> (Vec<u32>, u32) {
    use war3::world_runtime::spell::cast::{CastMachine, CastTimings};
    let mut abil = new_ability(0x4141_4242);
    let timings = CastTimings {
        cast: 0.0,
        castpt: 0.0,
        castbsw: 0.0,
    };
    let mut machine = CastMachine::new(war3::world_runtime::spell::cast::CastEvents::player());
    machine.begin_channel(&mut abil, timings);
    eprintln!(
        "CAST after-begin emitted={:?} flags={:#x}",
        machine.emitted, abil.flags_20
    );
    (machine.emitted.clone(), abil.flags_20)
}
