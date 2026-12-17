//! DotA v6.83d「击杀与死亡结算」子模块（DOTA-KILLSETTLE-W，2026-12-17）：
//! 台架助手（建位/发射窗包装/拒因归并）。台架复用 `tests/dota_lane/mod.rs`
//! （本地槽 1）；证据契约见根套件 `tests/dota_killsettle_e0318.rs` 模块头。

pub mod pins;

use std::path::Path;

use crate::dota_lane::{boot_dota_lane, missing_corpus, DotATickHost, CORPUS};
use crate::script_bootstrap::{load_and_compile_unit, ChainScriptStore};
use war3::jass::slot_kind;
use war3::script_runtime::boot::CompiledProgram;
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::{TriggerJournalEntry, TriggerJournalOp};

/// 攻击者类型 `Hmbr`（DotA 英雄——E-0323 摘要 n008 Sellunits 首项；先例
/// `dota_firstattack/harness` 同值）。
pub const ATTACKER_KIND: i32 = 0x48_6d_62_72;
/// 目标类型 `Hjai`（同表第二项）。
pub const TARGET_KIND: i32 = 0x48_6a_61_69;
/// 中立敌对英雄替身（UP1 死亡处理器 `DO=Player(12)` 分支的测试输入）。
pub const CREEP_OWNER: i32 = 12;

pub fn slot(kind: u8, value: i32) -> Slot {
    Slot { kind, value }
}

pub fn real(value: f32) -> Slot {
    Slot {
        kind: slot_kind::REAL,
        value: value.to_bits() as i32,
    }
}

/// 编译面（先例 `dota_firstattack/harness::LaneProgram` 同形——三文件单元
/// 二次编译＋装载遍＋符号名表）。
pub struct KillsettleProgram {
    pub words: Vec<u32>,
    pub loaded: war3::jass::LoadedStream,
    pub names: Vec<String>,
}

impl KillsettleProgram {
    pub fn compile(map: &Path) -> Self {
        let store = ChainScriptStore::open(Path::new(CORPUS), map).expect("脚本档链开档");
        let map_str = map.to_str().expect("路径 UTF-8").to_string();
        let unit = load_and_compile_unit(&store, &map_str, true).expect("DotA 三文件单元二次编译");
        let loaded = war3::jass::load_stream(&unit.compiled.words, &|k| {
            unit.compiled.symbol_names.get(k as usize).cloned()
        })
        .expect("装载遍");
        KillsettleProgram {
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
}

/// 语料缺席时 None（调用方 skip）。先例 `dota_firstattack/harness::lane_boot`
/// 同形（台架＋编译面一起带）。
pub struct KillsettleLane {
    pub chain: war3::world_entry::WorldEntryChain,
    pub host: DotATickHost,
    pub program: KillsettleProgram,
}

pub fn killsettle_boot() -> Option<KillsettleLane> {
    let map = crate::dota_lane::dota_path();
    if let Some(missing) = missing_corpus(Path::new(CORPUS), &map) {
        crate::dota_lane::skip_or_fail(missing);
        return None;
    }
    let program = KillsettleProgram::compile(&map);
    match boot_dota_lane() {
        Ok(booted) => Some(KillsettleLane {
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

pub fn open_gate(lane: &mut KillsettleLane) {
    crate::dota_lane::open_tick_gate(&mut lane.chain, &mut lane.host);
}

/// 脚本建位（`CreateUnit(owner, kind, x, y, 270.0)`——引擎产物的替身）。
pub fn create_unit(lane: &mut KillsettleLane, kind: i32, owner: i32, at: [f32; 2]) -> i32 {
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

/// 死亡三键发射（0x80214→0x80235→0x80259；真分发归 tick_exec 单一源）。
/// 返回（报告，发射窗 journal 快照）。
pub fn emit_death_events(
    lane: &mut KillsettleLane,
    dying: i32,
    killer: Option<i32>,
) -> (
    war3::script_runtime::tick_exec::DeathEmissionReport,
    Vec<TriggerJournalEntry>,
) {
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    exec.core.clear_trigger_journal();
    let report = exec.emit_unit_death(&lane.program.program(), dying, killer, true);
    let journal: Vec<_> = exec.core.trigger_journal().iter().cloned().collect();
    (report, journal)
}

/// journal 内结构化失败去重（native 名，what 前缀 24 字符）——先例
/// `dota_firstattack/harness::failure_reasons` 同形（零条目=发射窗零结构化拒）。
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
            let item: (&'static str, String) = match name.as_str() {
                "GetKillingUnit" => ("GetKillingUnit", prefix),
                "IsUnitType" => ("IsUnitType", prefix),
                _ => ("OTHER", prefix),
            };
            if !out.contains(&item) {
                out.push(item);
            }
        }
    }
    out
}

/// journal 拒因全量展开（带 OTHER 前缀；诊断输出用）。
pub fn failure_reasons_verbose(journal: &[TriggerJournalEntry]) -> Vec<(String, String)> {
    use war3::script_runtime::stream_vm::VmError;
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
            let item = (name.clone(), what.chars().take(60).collect());
            if !out.contains(&item) {
                out.push(item);
            }
        }
    }
    out
}
