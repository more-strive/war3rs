//! 「购买英雄」产品购买路径车道（DOTA-PURCHASE-W，2026-12-17）：装载 DotA
//! 车道→登记售卖方售表面（显式输入承载）→经域层
//! `TickExecDomain::execute_purchase` 发起购买（产品路径：无测试创建售出
//! 单位、无手工发射出售事件），以及 journal 边与世界态的读面。证据出处与
//! 显式输入边界见根套件 `tests/dota_purchase_e0256_e0328.rs` 模块头。
//!
//! 台架自足：`LaneProgram`/journal 读面沿既有 DotA 套件逐套件自带的先例
//! （`dota_buy_hero`/`dota_castshop`/`dota_firstattack` 各持同名副本；
//! 收敛归公共台账欠账，不在本窗动他窗套件）。读面经
//! `script_exec_mut`（车道唯一执行域出口）＝`&mut` 签名。

use std::path::{Path, PathBuf};

use crate::dota_lane::{
    boot_dota_lane, missing_corpus, open_tick_gate, skip_or_fail, DotATickHost, CORPUS,
};
use crate::script_bootstrap::{load_and_compile_unit, ChainScriptStore};
use war3::jass::slot_kind;
use war3::script_runtime::boot::CompiledProgram;
use war3::script_runtime::stream_vm::{NativeBridge, Slot, VmError};
use war3::script_runtime::tick_exec::{
    PurchaseOutcome, PurchaseRejection, PurchaseReport, PurchaseRequest, SellUnitsAbility,
    TriggerJournalEntry, TriggerJournalOp,
};
use war3::script_runtime::trigger_events::{DispatchOutcome, FireReport, KEY_ENTER_REGION};
use war3::world_entry::WorldEntryChain;
use war3::world_runtime::misc_ui_flow::SelectionState;
use war3::world_runtime::region_detect::RegionEventKind;

/// 酒馆类型 `n008`（E-0323 事实 B 表首行，Intelligence (Sentinel - 1)）。
pub const TAVERN_N008: i32 = 0x6e_30_30_38;
/// 能量圈类型 `ncop`（非英雄替身宿主——非英雄项测试的售表登记面）。
pub const NCOP: i32 = 0x6e_63_6f_70;
/// 非英雄售表项 `n0EO`（占位单位类型——先例 `dota_buy_hero`）。
pub const NON_HERO_KIND: i32 = 0x6e_30_45_4f;
/// `EVENT_PLAYER_UNIT_SELL = ConvertPlayerUnitEvent(269)`，键＝`KEY_BASE`+269
/// ＝产品常量 `trigger_events::KEY_PLAYER_UNIT_SELL`。
pub const EVENT_PLAYER_UNIT_SELL: u32 = 269;
/// 台架本地槽＝脚本的 `Player(1)`（DotA 用户槽，非固定购买方断言——请求
/// 显式携带，钉值取本地槽只为与车道本地玩家读面对齐）。
pub const LOCAL_SLOT: i32 = 1;
/// 验收单价（显式输入——引擎取价体未转录、地图单位数据未装载）。
pub const PRICE_GOLD: i32 = 100;
pub const PRICE_LUMBER: i32 = 7;
/// `PLAYER_STATE_GOLD`（E-0245 §6 state=1；×10 存储约定）。
pub const PLAYER_STATE_GOLD: i32 = 1;
/// `PLAYER_STATE_LUMBER`（state=2）。
pub const PLAYER_STATE_LUMBER: i32 = 2;
/// `IsUnitInRegion` native 地址（`0x6f1e8a30`——结构化拒锚，E-0318 Q5）。
pub const IS_UNIT_IN_REGION_VA: u32 = 0x6f1e_8a30;

pub fn slot(kind: u8, value: i32) -> Slot {
    Slot { kind, value }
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

/// 车道外独立编译的同源三文件单元（车道私有件不可借；编译确定性使进入字
/// 与车道一致——journal 进入字对拍即此一致性的断言面）。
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

/// 已可发起产品购买的世界态车道（售表面由测试显式登记）。
pub struct PurchaseLane {
    pub chain: WorldEntryChain,
    pub host: DotATickHost,
    pub program: LaneProgram,
    /// 酒馆 `n008` 活性实例句柄（售卖方）。
    pub tavern: i32,
    /// 酒馆现行位（车道装载策略下与落世界事实同一读源）。
    pub at: [f32; 2],
}

/// 装载 DotA 车道→开门→定位酒馆 `n008`。语料缺席返回缺失路径。
pub fn purchase_lane() -> Result<PurchaseLane, PathBuf> {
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
    let tavern = tavern_n008(&mut chain);
    let at = {
        let exec = chain.script_exec_mut().expect("车道在场");
        exec.core.unit_position(tavern).expect("酒馆应有位置")
    };
    Ok(PurchaseLane {
        chain,
        host,
        program,
        tavern,
        at,
    })
}

/// 酒馆 `n008` 的活性实例句柄（＝售卖方）。
pub fn tavern_n008(chain: &mut WorldEntryChain) -> i32 {
    let exec = chain.script_exec_mut().expect("车道在场");
    *exec
        .core
        .units()
        .iter()
        .find(|(_, r)| r.unit_id == TAVERN_N008 && !r.removed)
        .expect("酒馆 n008 活性实例")
        .0
}

/// E-0323 摘要路径（`evidence/summaries/e0323-opening-camera-a.txt`）。
pub const OPENING_A_SUMMARY: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0323-opening-camera-a.txt"
);

/// 摘要 `NEUTRAL n008` 行的 Sellunits 清单（证据表→机械读出，先例
/// `dota_buy_hero` pins）。
pub fn summary_sellunits() -> Vec<i32> {
    let text = std::fs::read_to_string(OPENING_A_SUMMARY).expect("读 E-0323 OPENING-A 摘要");
    let line = text
        .lines()
        .find(|l| l.starts_with("NEUTRAL n008 "))
        .expect("摘要应有 NEUTRAL n008 行");
    let items: Vec<i32> = line
        .split("sellunits=Sellunits=")
        .nth(1)
        .expect("n008 行应有 Sellunits 清单")
        .trim_end()
        .split(',')
        .map(|name| fourcc(name.as_bytes().try_into().expect("fourCC 四字节")))
        .collect();
    eprintln!("SUMMARY n008 sellunits={:?}", cc_list(&items));
    items
}

pub fn cc_list(ids: &[i32]) -> Vec<String> {
    ids.iter().map(|id| cc(*id)).collect()
}

/// 给售卖方登记售表面（显式输入承载——profile 带未装载）。
pub fn register_sell_table(lane: &mut PurchaseLane, owner: i32, table: &[i32]) {
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    exec.core.register_sell_ability(SellUnitsAbility {
        owner,
        sell_table: table.to_vec(),
    });
}

/// 读玩家资源可观察量（GetPlayerState 桥读——÷10 折算后的显示值）。
pub fn player_state(lane: &mut PurchaseLane, slot_idx: i32, state: i32) -> i32 {
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    let player = exec
        .core
        .try_call("Player", &[slot(slot_kind::INTEGER, slot_idx)])
        .expect("Player 过桥");
    exec.core
        .try_call("GetPlayerState", &[player, slot(slot_kind::INTEGER, state)])
        .expect("GetPlayerState 过桥")
        .value
}

/// 写玩家资源（SetPlayerState 桥；产品面=值表 ×10 存储）。
pub fn set_player_state(lane: &mut PurchaseLane, slot_idx: i32, state: i32, value: i32) {
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    let player = exec
        .core
        .try_call("Player", &[slot(slot_kind::INTEGER, slot_idx)])
        .expect("Player 过桥");
    exec.core
        .try_call(
            "SetPlayerState",
            &[
                player,
                slot(slot_kind::INTEGER, state),
                slot(slot_kind::INTEGER, value),
            ],
        )
        .expect("SetPlayerState 过桥");
}

/// 活性单位总数（拒绝面断言用）。
pub fn alive_unit_count(lane: &mut PurchaseLane) -> usize {
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    exec.core.units().values().filter(|r| !r.removed).count()
}

/// 产品购买路径（清 journal→`execute_purchase`→收 journal 边）。
pub fn run_purchase(
    lane: &mut PurchaseLane,
    request: &PurchaseRequest,
) -> (PurchaseReport, Vec<TriggerJournalEntry>) {
    let program = lane.program.program();
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    exec.core.clear_trigger_journal();
    let report = exec.execute_purchase(&program, request);
    let journal: Vec<_> = exec.core.trigger_journal().iter().cloned().collect();
    eprintln!(
        "PURCHASE outcome={:?} sold={} slot={:?} charged={:?}",
        report.outcome, report.sold, report.slot, report.charged
    );
    for station in &report.stations {
        eprintln!("PURCHASE station={station:?}");
    }
    if let Some(emission) = &report.emission {
        eprintln!(
            "PURCHASE fire key={:#x} short={} dispatched={:?}",
            emission.key.key, emission.key.gate_short_circuit, emission.key.dispatched
        );
    }
    (report, journal)
}

/// 活性单位读数（购买产物核验面）。
#[derive(Debug, Clone)]
pub struct UnitView {
    pub owner: i32,
    pub unit_id: i32,
    pub removed: bool,
    pub is_hero: bool,
    pub at: Option<[f32; 2]>,
}

pub fn unit_view(lane: &mut PurchaseLane, handle: i32) -> UnitView {
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    let rec = exec
        .core
        .units()
        .get(&handle)
        .unwrap_or_else(|| panic!("单位 {handle} 应有记录"));
    let view = UnitView {
        owner: rec.owner,
        unit_id: rec.unit_id,
        removed: rec.removed,
        is_hero: rec.hero.is_some(),
        at: exec.core.unit_position(handle),
    };
    eprintln!("VIEW unit={handle} {view:?}");
    view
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

/// 分发站边：（触发器，评估是否通过，入队动作数）。
pub fn dispatched(journal: &[TriggerJournalEntry]) -> Vec<(i32, bool, usize)> {
    journal
        .iter()
        .filter_map(|e| match &e.op {
            TriggerJournalOp::Dispatched {
                trigger,
                outcome:
                    DispatchOutcome::Fired(FireReport {
                        eval_passed,
                        actions_queued,
                        ..
                    }),
                ..
            } => Some((*trigger, *eval_passed, *actions_queued)),
            TriggerJournalOp::Dispatched {
                trigger, outcome, ..
            } => {
                panic!("触发器 {trigger} 分发站应点火，得 {outcome:?}")
            }
            _ => None,
        })
        .collect()
}

/// journal 内售卖事件激发核边数（拒绝面=0、完成面=恰 1）。
pub fn sell_fire_core_count(journal: &[TriggerJournalEntry]) -> usize {
    journal
        .iter()
        .filter(|e| matches!(&e.op, TriggerJournalOp::SellUnitFireCore { .. }))
        .count()
}

/// journal 内购买请求入边读数（seller, buyer_slot, unit_id）。
pub fn purchase_requested(journal: &[TriggerJournalEntry]) -> Vec<(i32, Option<i32>, i32)> {
    journal
        .iter()
        .filter_map(|e| match &e.op {
            TriggerJournalOp::PurchaseRequested {
                seller,
                buyer_slot,
                unit_id,
            } => Some((*seller, *buyer_slot, *unit_id)),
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
pub fn scalar(lane: &mut PurchaseLane, name: &str) -> i32 {
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    exec.global(name)
        .filter(|c| c.initialized)
        .map(|c| c.value)
        .unwrap_or_else(|| panic!("全局 {name} 应已初始化"))
}

/// `EV0` 触发器句柄。
pub fn ev0(lane: &mut PurchaseLane) -> i32 {
    scalar(lane, "EV0")
}

/// 选表读数（同步表＋本地表全量，含修订号）。
pub fn selection_of(lane: &mut PurchaseLane) -> SelectionState {
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    exec.core.misc_ui_flow().selection.clone()
}

/// `K1[玩家槽]`（各玩家英雄句柄表）。
pub fn hero_of(lane: &mut PurchaseLane, slot_idx: i32) -> i32 {
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    exec.global("K1")
        .and_then(|c| {
            c.array
                .as_ref()
                .and_then(|a| a.get(slot_idx as usize).copied())
        })
        .unwrap_or(0)
}

/// `DC0[DE0..=DF0]`＋`DC0[DG0..=DH0]` 的英雄类型（运行期全局读面）。
pub fn hero_types(lane: &mut PurchaseLane) -> Vec<i32> {
    let (de0, df0, dg0, dh0) = (
        scalar(lane, "DE0"),
        scalar(lane, "DF0"),
        scalar(lane, "DG0"),
        scalar(lane, "DH0"),
    );
    assert_eq!((de0, df0, dg0, dh0), (1, 59, 60, 112), "科技表边界（ZE1）");
    let exec = lane.chain.script_exec_mut().expect("车道在场");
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

/// 科技上限登记读数（(槽, 类型, 上限)——TFI 动作产物核验面）。
pub fn tech_caps(
    lane: &mut PurchaseLane,
    hero_types: &[i32],
    slots: &[i32],
) -> Vec<(i32, i32, i32)> {
    let mut out = Vec::new();
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    for slot_idx in slots {
        for id in hero_types {
            if let Some(cap) = exec.core.tech_max_allowed(*slot_idx, *id) {
                out.push((*slot_idx, *id, cap));
            }
        }
    }
    out
}

/// `DN` 登记绑定的 region 句柄（区域族注册行 `[reg+0x34]`）。
pub fn region_of_dn(lane: &mut PurchaseLane) -> i32 {
    let dn = scalar(lane, "DN");
    let exec = lane.chain.script_exec_mut().expect("车道在场");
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

/// 对单位显式发射区域进入事件（`DN` 的 region），返回窗口内 journal 边
/// （英雄登记断点读数用——显式输入，非引擎语义断言）。
pub fn emit_enter(lane: &mut PurchaseLane, unit: i32) -> Vec<TriggerJournalEntry> {
    let region = region_of_dn(lane);
    let program = lane.program.program();
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    exec.core.clear_trigger_journal();
    exec.emit_region_event(
        &program,
        RegionEventKind::Enter,
        region,
        unit,
        &|_| true,
        true,
    );
    let journal: Vec<_> = exec.core.trigger_journal().iter().cloned().collect();
    for e in &journal {
        eprintln!("ENTER seq={} {:?}", e.seq, e.op);
    }
    journal
}

/// 语料缺席时 skip（严格模式失败）。
pub fn lane_or_skip() -> PurchaseLane {
    match purchase_lane() {
        Ok(lane) => lane,
        Err(missing) => {
            skip_or_fail(missing);
            unreachable!("严格模式缺语料应已失败")
        }
    }
}

/// 断言一次拒绝：零产出、零激发核、零扣款、零新增单位。
pub fn assert_rejected(
    lane: &mut PurchaseLane,
    report: &PurchaseReport,
    journal: &[TriggerJournalEntry],
    want: PurchaseOutcome,
    before_count: usize,
    gold_before: i32,
) {
    assert_eq!(report.outcome, want, "拒绝结果");
    assert_eq!(report.sold, 0, "拒绝面零产出");
    assert!(report.charged.is_none(), "拒绝面零扣款");
    assert!(report.emission.is_none(), "拒绝面零发射");
    assert_eq!(sell_fire_core_count(journal), 0, "拒绝面零售卖事件激发核边");
    assert_eq!(alive_unit_count(lane), before_count, "拒绝面零新增单位");
    assert_eq!(
        player_state(lane, LOCAL_SLOT, PLAYER_STATE_GOLD),
        gold_before,
        "拒绝面购买方金不变"
    );
}

/// 拒绝结果构造糖（测试内可读性）。
pub fn rejected(kind: PurchaseRejection) -> PurchaseOutcome {
    PurchaseOutcome::Rejected(kind)
}
