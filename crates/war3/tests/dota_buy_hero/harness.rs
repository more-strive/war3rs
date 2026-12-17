//! 「购买英雄」显式发射车道（DOTA-BUY-W，2026-12-17）：装载 DotA 车道→在酒馆位创建
//! 售出单位（引擎售卖产物的替身）→经域层 `fire_trigger` 显式发射出售事件，以及
//! journal 边与世界态的读面。证据出处与显式输入边界见根套件
//! `tests/dota_buy_hero_e0328.rs` 模块头。

use std::path::{Path, PathBuf};

use crate::dota_lane::{
    boot_dota_lane, missing_corpus, open_tick_gate, skip_or_fail, DotATickHost, CORPUS,
};
use crate::script_bootstrap::{load_and_compile_unit, ChainScriptStore};
use war3::jass::slot_kind;
use war3::script_runtime::boot::CompiledProgram;
use war3::script_runtime::stream_vm::{NativeBridge, Slot, VmError};
use war3::script_runtime::tick_exec::{TickExecDomain, TriggerJournalEntry, TriggerJournalOp};
use war3::script_runtime::trigger_events::{
    DispatchOutcome, FireReport, KEY_BASE, KEY_ENTER_REGION,
};
use war3::world_entities::{EntitySource, ScriptUnitFacts};
use war3::world_entry::WorldEntryChain;
use war3::world_runtime::misc_ui_flow::SelectionState;
use war3::world_runtime::region_detect::RegionEventKind;
use war3::world_runtime::unit_attrs::{unit_field_bits, UnitTypeDataFace};

/// 酒馆类型 `n008`（E-0323 事实 B 表首行，Intelligence (Sentinel - 1)）。
pub const TAVERN_N008: i32 = 0x6e_30_30_38;
/// `EVENT_PLAYER_UNIT_SELL = ConvertPlayerUnitEvent(269)`。
pub const EVENT_PLAYER_UNIT_SELL: u32 = 269;
/// 台架本地槽＝脚本的 `Player(1)`。
pub const LOCAL_SLOT: i32 = 1;
/// `ENO` 的点值阈（脚本 L16200 `GetUnitPointValue(GetSoldUnit())>=200`）。
pub const POINT_VALUE_THRESHOLD: i32 = 200;
/// 开门后的走时窗帧数（产品固定步 25ms）。
pub const WINDOW_FRAMES: usize = 8;
/// `IsUnitInRegion` native 地址（`0x6f1e8a30`——结构化拒锚）。
pub const IS_UNIT_IN_REGION_VA: u32 = 0x6f1e_8a30;
/// 限时生命 buff `BTLF`（脚本 L16194 `UnitApplyTimedLife(u,1112820806,2)`）。
pub const BUFF_BTLF: u32 = 0x4254_4c46;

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

pub fn cc(value: i32) -> String {
    String::from_utf8_lossy(&value.to_be_bytes()).into_owned()
}

pub fn same_f32(a: f32, b: f32) -> bool {
    a.to_bits() == b.to_bits()
}

/// 车道外独立编译的同源三文件单元（车道私有件不可借；编译确定性使进入字与车道
/// 一致——journal 进入字对拍即此一致性的断言面）。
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

    /// 函数入口字下标（`FuncDef::entry_word`）。
    pub fn entry(&self, name: &str) -> usize {
        self.loaded
            .funcs
            .iter()
            .find(|f| f.name.as_deref() == Some(name))
            .unwrap_or_else(|| panic!("编译登记表应有函数 {name}"))
            .entry_word
    }
}

/// 已创建售出单位、可显式发射出售事件的世界态车道。
pub struct SellLane {
    pub chain: WorldEntryChain,
    pub host: DotATickHost,
    pub program: LaneProgram,
    /// 售出单位句柄（引擎售卖产物的替身）。
    pub sold: i32,
    /// 售出单位创建位（＝酒馆 `n008` 现行位）。
    pub at: [f32; 2],
}

/// 装载 DotA 车道→开门→（可选）注入售出类型的点值→在酒馆位为 `owner_slot` 创建
/// 售出单位。语料缺席返回缺失路径。
pub fn sell_lane(
    sold_kind: i32,
    owner_slot: i32,
    point_value: Option<i32>,
) -> Result<SellLane, PathBuf> {
    let map = crate::dota_lane::dota_path();
    if let Some(missing) = missing_corpus(Path::new(CORPUS), &map) {
        return Err(missing);
    }
    let program = LaneProgram::compile(&map);
    let crate::dota_lane::Booted {
        mut chain,
        mut host,
        ..
    } = match boot_dota_lane() {
        Ok(booted) => booted,
        Err(missing) => return Err(missing),
    };
    open_tick_gate(&mut chain, &mut host);
    let at;
    let sold = {
        let exec = chain.script_exec_mut().expect("车道在场");
        if let Some(value) = point_value {
            exec.core.unit_attrs_mut().register_type_data(
                sold_kind,
                UnitTypeDataFace {
                    point_value: value,
                    ..UnitTypeDataFace::default()
                },
            );
        }
        let tavern = *exec
            .core
            .units()
            .iter()
            .find(|(_, r)| r.unit_id == TAVERN_N008 && !r.removed)
            .expect("酒馆 n008 活性实例")
            .0;
        at = exec.core.unit_position(tavern).unwrap_or([0.0, 0.0]);
        let owner = exec
            .core
            .try_call("Player", &[slot(slot_kind::INTEGER, owner_slot)])
            .expect("Player 过桥");
        exec.core
            .try_call(
                "CreateUnit",
                &[
                    owner,
                    slot(slot_kind::INTEGER, sold_kind),
                    real(at[0]),
                    real(at[1]),
                    real(270.0),
                ],
            )
            .expect("CreateUnit 过桥")
            .value
    };
    Ok(SellLane {
        chain,
        host,
        program,
        sold,
        at,
    })
}

/// 显式发射出售事件：fire 窗口置事件键 `0x8030D` 与事件源槽（售出单位）、事件泵
/// 置售卖方槽（酒馆 `n008`），对键在册的触发器按注册序各去重点火一次，窗口收口清。
/// 返回窗口内的 journal 边。
pub fn fire_sell(lane: &mut SellLane) -> Vec<TriggerJournalEntry> {
    let key = KEY_BASE + EVENT_PLAYER_UNIT_SELL;
    let mut seen = std::collections::BTreeSet::new();
    let mut order = Vec::new();
    let mut fired = Vec::new();
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    for trigger in exec.core.registry.registered_for(key) {
        if seen.insert(trigger) {
            order.push(trigger);
        }
    }
    let tavern = tavern_n008(exec);
    exec.core.clear_trigger_journal();
    exec.core.set_event_ctx(key, lane.sold);
    exec.core
        .unit_attrs_mut()
        .set_event_slot("GetSellingUnit", tavern);
    for trigger in &order {
        let (outcome, _) = exec.fire_trigger(&lane.program.program(), *trigger, key, true);
        fired.push((*trigger, outcome));
    }
    exec.core.clear_event_ctx();
    exec.core.unit_attrs_mut().clear_event_pump();
    let journal: Vec<_> = exec.core.trigger_journal().iter().cloned().collect();
    eprintln!("FIRE sold={} key={key:#x} targets={order:?}", lane.sold);
    for (trigger, outcome) in &fired {
        eprintln!("FIRE trigger={trigger} {outcome:?}");
    }
    journal
}

/// 酒馆 `n008` 的活性实例句柄（＝售卖方）。
pub fn tavern_n008(exec: &TickExecDomain) -> i32 {
    *exec
        .core
        .units()
        .iter()
        .find(|(_, r)| r.unit_id == TAVERN_N008 && !r.removed)
        .expect("酒馆 n008 活性实例")
        .0
}

/// 条件函数执行边：（触发器，进入字，返回值或失败）。
pub fn condition_runs(journal: &[TriggerJournalEntry]) -> Vec<(i32, usize, Result<i32, &VmError>)> {
    journal
        .iter()
        .filter_map(|e| match &e.op {
            TriggerJournalOp::ConditionRun {
                trigger,
                entry,
                outcome,
            } => Some((
                *trigger,
                *entry as usize,
                outcome.as_ref().map(|exit| exit.return_value.unwrap_or(0)),
            )),
            _ => None,
        })
        .collect()
}

/// 动作执行边：（进入字，退出码或失败）。
pub fn action_runs(journal: &[TriggerJournalEntry]) -> Vec<(usize, Result<u32, &VmError>)> {
    journal
        .iter()
        .filter_map(|e| match &e.op {
            TriggerJournalOp::ActionRun { entry, outcome } => {
                Some((*entry as usize, outcome.as_ref().map(|exit| exit.code)))
            }
            _ => None,
        })
        .collect()
}

/// 分发站边：（触发器，评估是否通过，入队动作数，点火求值计数）。
pub fn dispatched(journal: &[TriggerJournalEntry]) -> Vec<(i32, bool, usize, u32)> {
    journal
        .iter()
        .filter_map(|e| match &e.op {
            TriggerJournalOp::Dispatched {
                trigger,
                outcome:
                    DispatchOutcome::Fired(FireReport {
                        eval_passed,
                        actions_queued,
                        eval_count_058,
                        ..
                    }),
                ..
            } => Some((*trigger, *eval_passed, *actions_queued, *eval_count_058)),
            TriggerJournalOp::Dispatched {
                trigger, outcome, ..
            } => {
                panic!("触发器 {trigger} 分发站应点火，得 {outcome:?}")
            }
            _ => None,
        })
        .collect()
}

/// 窗口内是否有结构化失败（条件／动作执行边）。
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

/// 已初始化的整型／布尔型全局标量。
pub fn scalar(exec: &TickExecDomain, name: &str) -> i32 {
    exec.global(name)
        .filter(|c| c.initialized)
        .map(|c| c.value)
        .unwrap_or_else(|| panic!("全局 {name} 应已初始化"))
}

/// `EV0` 触发器句柄。
pub fn ev0(exec: &TickExecDomain) -> i32 {
    scalar(exec, "EV0")
}

/// 选表读数（同步表＋本地表全量，含修订号）。
pub fn selection_of(exec: &TickExecDomain) -> SelectionState {
    exec.core.misc_ui_flow().selection.clone()
}

/// `DC0[DE0..=DF0]`＋`DC0[DG0..=DH0]` 的英雄类型（运行期全局读面）。
pub fn hero_types(exec: &TickExecDomain) -> Vec<i32> {
    let (de0, df0, dg0, dh0) = (
        scalar(exec, "DE0"),
        scalar(exec, "DF0"),
        scalar(exec, "DG0"),
        scalar(exec, "DH0"),
    );
    assert_eq!((de0, df0, dg0, dh0), (1, 59, 60, 112), "科技表边界（ZE1）");
    let dc0 = exec
        .global("DC0")
        .and_then(|c| c.array.clone())
        .unwrap_or_else(|| panic!("全局 DC0 应有数组存储"));
    assert!(dc0.len() > dh0 as usize, "DC0 已填充到 DH0");
    dc0[de0 as usize..=df0 as usize]
        .iter()
        .chain(dc0[dg0 as usize..=dh0 as usize].iter())
        .copied()
        .collect()
}

/// `K1[玩家槽]`（各玩家英雄句柄表）。
pub fn hero_of(exec: &TickExecDomain, slot: i32) -> i32 {
    exec.global("K1")
        .and_then(|c| c.array.as_ref().and_then(|a| a.get(slot as usize).copied()))
        .unwrap_or(0)
}

/// 句柄的落世界五域事实（`CreateUnit` 调用形原值；非脚本工厂实体＝None）。
pub fn creation_facts(exec: &TickExecDomain, handle: i32) -> Option<ScriptUnitFacts> {
    let entity = exec.core.world_entity_of(handle)?;
    exec.core
        .world_store()
        .entities()
        .find(|e| e.entity_id == entity)
        .and_then(|e| match &e.source {
            EntitySource::ScriptUnit { facts } => Some(*facts),
            _ => None,
        })
}

/// `DN` 登记绑定的 region 句柄（区域族注册行 `[reg+0x34]`）。
pub fn region_of_dn(exec: &TickExecDomain) -> i32 {
    let dn = scalar(exec, "DN");
    let regs: Vec<_> = exec
        .core
        .registry
        .registrations()
        .iter()
        .filter(|r| r.key == Some(KEY_ENTER_REGION) && r.trigger == dn)
        .collect();
    assert_eq!(regs.len(), 1, "DN 恰一条区域进入登记");
    assert_eq!(regs[0].native.name, "TriggerRegisterEnterRegion");
    assert_eq!(regs[0].filter, Some(0), "DN 的登记不带 filter");
    regs[0].region.expect("DN 的登记绑定 region")
}

/// 对售出单位显式发射区域进入事件（`DN` 的 region），返回窗口内 journal 边。
pub fn emit_enter(lane: &mut SellLane) -> (i32, Vec<TriggerJournalEntry>) {
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    let region = region_of_dn(exec);
    exec.core.clear_trigger_journal();
    exec.emit_region_event(
        &lane.program.program(),
        RegionEventKind::Enter,
        region,
        lane.sold,
        &|_| true,
        true,
    );
    let journal: Vec<_> = exec.core.trigger_journal().iter().cloned().collect();
    for e in &journal {
        eprintln!("ENTER seq={} {:?}", e.seq, e.op);
    }
    (region, journal)
}

/// 售出单位的世界态读数。
#[derive(Debug, Clone)]
pub struct SoldView {
    pub owner: i32,
    pub unit_id: i32,
    pub removed: bool,
    pub hidden: bool,
    pub is_hero: bool,
    pub abilities: Vec<i32>,
    pub class_bits_248: u32,
    pub at: Option<[f32; 2]>,
    pub timed_life: Option<(u32, bool)>,
}

pub fn sold_view(exec: &TickExecDomain, sold: i32) -> SoldView {
    let rec = exec
        .core
        .units()
        .get(&sold)
        .unwrap_or_else(|| panic!("售出单位 {sold} 应有记录"));
    SoldView {
        owner: rec.owner,
        unit_id: rec.unit_id,
        removed: rec.removed,
        hidden: exec
            .core
            .unit_attrs()
            .record(sold)
            .is_some_and(|a| a.flags_20 & unit_field_bits::FLAGS_20_HIDDEN != 0),
        is_hero: rec.hero.is_some(),
        abilities: rec.abilities.keys().copied().collect(),
        class_bits_248: rec.class_bits_248,
        at: exec.core.unit_position(sold),
        timed_life: exec
            .core
            .player_trig_geom()
            .timers_units
            .timed_lives
            .get(&sold)
            .map(|t| (t.requested_buff_id, t.timer_armed)),
    }
}

pub fn assert_sold_common(view: &SoldView, kind: i32, owner: i32, at: [f32; 2], phase: &str) {
    assert_eq!(view.unit_id, kind, "{phase} 售出单位类型");
    assert_eq!(view.owner, owner, "{phase} 售出单位归属＝购买者");
    let got = view
        .at
        .unwrap_or_else(|| panic!("{phase} 售出单位应有位置"));
    assert!(
        same_f32(got[0], at[0]) && same_f32(got[1], at[1]),
        "{phase} 售出单位位置 {got:?}＝创建位 {at:?}"
    );
}

/// 断言「处理不动售出单位」：未移除、未隐藏、无能力、无限时生命、分类位未变，且
/// 归属与位置不变。
pub fn assert_sold_untouched(view: &SoldView, kind: i32, owner: i32, at: [f32; 2], phase: &str) {
    assert!(!view.removed, "{phase} 售出单位未被移除");
    assert!(!view.hidden, "{phase} 售出单位未被隐藏");
    assert!(view.abilities.is_empty(), "{phase} 售出单位未加能力");
    assert!(view.timed_life.is_none(), "{phase} 售出单位无限时生命");
    assert_eq!(view.class_bits_248, 0, "{phase} 分类位未变");
    assert_sold_common(view, kind, owner, at, phase);
}

/// 语料缺席时 skip（严格模式失败）。
pub fn lane_or_skip(sold_kind: i32, owner_slot: i32, point_value: Option<i32>) -> SellLane {
    match sell_lane(sold_kind, owner_slot, point_value) {
        Ok(lane) => lane,
        Err(missing) => {
            skip_or_fail(missing);
            unreachable!("严格模式缺语料应已失败")
        }
    }
}

pub fn tech_caps(exec: &TickExecDomain, hero_types: &[i32], slots: &[i32]) -> Vec<(i32, i32, i32)> {
    let mut out = Vec::new();
    for slot in slots {
        for id in hero_types {
            if let Some(cap) = exec.core.tech_max_allowed(*slot, *id) {
                out.push((*slot, *id, cap));
            }
        }
    }
    out
}
