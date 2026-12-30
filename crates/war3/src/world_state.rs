//! 世界状态快照（P2 本地世界模拟刀面；2026-11-16 纯消费零新取证）。
//!
//! 把真档装载产物（w3i 玩家/ w3e 地形/ war3map.doo 实体）与两条运行时域
//! （glue 相位机 [`crate::glue::ingame`] + 世界时钟 [`crate::world_runtime`]）
//! 汇成**一张可审计快照**：HUD 面 + 时钟面 + 地形面 + 玩家槽面 + 实体面 +
//! 选择模型。快照纯读——不推进任何域、不产生行为。
//!
//! 证据（全部在库）：
//! - E-0212（w3e 宽高/引擎存储口径 w−1/h−1——[`crate::mapload::w3e_engine`]）；
//! - E-0229 增补面3②（HM3W 名后 flags+玩家槽计数；FUN_6f6f0d20 对 w3i 玩家
//!   stride 0x84 逐槽计 `[+4]==1`——本快照的槽计数口径同源）；勘误三/消费
//!   注记六（doo 实体快照）；
//! - E-0231 事实D/F/G（GAME_STATE/[env+0x1c70] 游戏毫秒/暂停旗标层/消费者域）；
//! - E-0213 面二（暂停命令对=`HudSnapshot::paused` 镜像，与世界 GAME_STATE 两
//!   层并列不互写——E-0231 事实F）。
//!
//! 边界（勿越）：
//! 1. **玩家槽=原始记录透出**：w3i 玩家项字段语义 UNPROVEN，除引擎槽计数口径
//!    `[+4]==1`（E-0229 定谳）外一律 raw；不推断队伍/颜色/种族/控制权。
//! 2. **选择=本地模型**：引擎选择面=命令 0x16/0x17，其数组域（ArrayPrep）读法
//!    未逐句（E-0210 未决④）——[`SelectionModel`] 只记本进程选择集，不上线、
//!    不映射引擎选择状态。
//! 3. **实体=静态审计**：[`EntitySummary::operational_units`] 恒 false；行为
//!    四项（移动/寻路/战斗/AI）=Unsupported（world_events 在册），快照零行为。
//! 4. 地形只到摘要层；路径层（wpm）未接，不声称可寻路。
//! 5. **战斗面=模型层**（P2 战斗基础刀面 2026-11-16）：伤害/死亡/移除=显式
//!    输入驱动的模型状态机（`entity_store` 战斗子层；引擎机械零取证零断言
//!    ——E-0211 刀6/14 接口面+E-0231 未决①）；快照只透计数与 journal 长度。

use std::collections::{BTreeMap, BTreeSet};

use crate::entity_store::EntityAnomaly;
use crate::game_session::{GameSession, HudSnapshot};
use crate::mapload::w3i::W3iPlayer;
use crate::script_runtime::tick_exec::TickExecCore;
use crate::world_entities::EntityId;
use crate::world_entry::ChainPhase;
use crate::world_prelude::{DooOutcomeKind, WorldPrelude};
use crate::world_runtime::{WorldPhase, WorldRuntime};

mod savegame;
mod unit_views;

pub use savegame::{capture_savegame, restore_savegame, RestoreError, RestoreReport};
pub use unit_views::{
    script_units_face, unit_abilities_face, unit_runtime_face, ScriptUnitFace, ScriptUnitsFace,
    UnitAbilityFace, UnitHeroFace, UnitPrimaryAttr, UnitRuntimeFace, UnitVitals,
};

/// 玩家槽字段未决清单（快照只透 raw——不猜队伍/颜色/种族/控制权）。
pub const PLAYER_PENDING: &[&str] = &[
    "w3i 玩家项除 [+4]==1 槽计数口径（E-0229 FUN_6f6f0d20）外逐域语义 UNPROVEN\
     ——fields_a/fields_e/fields_g 原样透出",
    "队伍/颜色/种族/控制权/起始点：无已登记证据面（war3mapUnits.doo 'sloc' 读\
     路径未证）——不入快照",
];

/// 模型声明清单（快照中非引擎观测面的项，逐条显式标注）。
pub const MODEL_DECLARATIONS: &[&str] = &[
    "选择集=本地模型（0x16/0x17 数组域 ArrayPrep 未逐句——不编码不上线）",
    "单位行为四项（移动/寻路/战斗伤害/AI）=Unsupported（world_events 登记单一源）",
    "实体快照=静态审计对象（非可操作单位；永不入 tick）",
    "地形路径层（wpm）未接——不声称可寻路",
    "玩家槽除 [+4]==1 计数外全 raw（语义 UNPROVEN）",
    "脚本单位读面=TickExecCore 活记录投影（身份/owner/位置/朝向=E-0253 §3+E-0250 C1 已证；移除=removed 旗口径〔U-D2 写方沿留〕；objdb 模板/生命/速度域不携带〔U-D1〕）",
];

/// 世界状态快照（一次装配的全部稳定字段；两域并列不互写）。
#[derive(Debug, Clone, PartialEq)]
pub struct WorldStateSnapshot {
    /// 会话域 HUD 快照（[`GameSession::hud_snapshot`] 单一源）。
    pub hud: HudSnapshot,
    /// 时钟/状态两域读数。
    pub clock: ClockSnapshot,
    /// 地形摘要（w3e 单一源；缺档=None）。
    pub terrain: Option<TerrainState>,
    /// 玩家槽审计（w3i 项 + HM3W 槽计数对拍）。
    pub players: PlayerRoster,
    /// Script player state sampled with this frame. `None` means no script lane.
    pub player_states: Option<PlayerStateSnapshot>,
    /// 实体静态审计摘要（doo 放置产物）。
    pub entities: EntitySummary,
    /// 脚本单位世界读面（E-0253 U-D3：TickExecCore 活记录投影——世界/HUD
    /// 单一数据源；车道未装=空面）。
    pub script_units: ScriptUnitsFace,
    /// 本地选择模型快照（模型层；见边界 2）。
    pub selection: Vec<EntityId>,
    /// 本次选集由脚本单位表提供，数值 ID 只在脚本实体仓内解释。
    pub selection_from_script: bool,
    /// 选中脚本单位的状态，按单位句柄索引。
    pub selected_unit_vitals: BTreeMap<i32, UnitVitals>,
    /// 选中脚本单位的运行期属性面，按单位句柄索引（[`UnitRuntimeFace`]；
    /// 缺记录成员缺席——车道缺席恒空面）。
    pub selected_unit_attrs: BTreeMap<i32, UnitRuntimeFace>,
    /// 选中实体的对象数据字段面，按对象 id（fourCC 大端位型 i32）索引
    /// （[`crate::objinfo::UnitObjFields`]；对象库/串表未供给＝恒空面——
    /// HUD 侧结构化缺席如实）。
    pub selected_obj_fields: BTreeMap<i32, crate::objinfo::UnitObjFields>,
    /// 选中脚本单位的运行期能力投影，按单位句柄索引（CMD-CARD-W
    /// 2026-12-22；[`UnitAbilityFace`] 列表——`spell_abilities` 活记录
    /// 投影，链表序；车道缺席恒空面）。
    pub selected_unit_abilities: BTreeMap<i32, Vec<UnitAbilityFace>>,
    /// 战斗面快照（模型层；P2 战斗基础刀面——HUD 消费面）。
    pub battle: BattleSummary,
    /// 模型声明清单（=[`MODEL_DECLARATIONS`]）。
    pub models: &'static [&'static str],
}

/// E-0245 and E-0255. Frame sample of encoded player cells and their slot context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerStateSnapshot {
    /// Local player from the JASS host.
    pub local_slot: Option<i32>,
    /// Raw, sparse cells keyed by `(slot, state)`.
    pub cells: BTreeMap<(i32, i32), i32>,
    /// Fallback observer states keyed by player slot.
    pub observers: BTreeMap<i32, bool>,
}

impl PlayerStateSnapshot {
    pub fn from_tick_core(core: &TickExecCore) -> Self {
        Self {
            local_slot: core.map_host().local_slot,
            cells: core.player_states().clone(),
            observers: core.player_observers().clone(),
        }
    }
}

/// 时钟/状态面（会话镜像与世界时钟两层并列）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClockSnapshot {
    /// 入口链派生投影（两域）。
    pub chain_phase: ChainPhase,
    /// 世界相位投影（WorldRuntime）。
    pub world_phase: WorldPhase,
    /// slot 0 记录 GAME_STATE（=env+0x278；netsession 名表）。
    pub game_state: i32,
    /// [env+0x1c70] 游戏毫秒（5ms/子步累加）。
    pub game_ms: i32,
    /// 暂停旗标层 [env+0x22bc]（FUN_6f30eb20 翻转；与状态机并行）。
    pub paused_flag_22bc: i32,
    /// 会话暂停镜像（命令对发射面；judge 口径——与 `game_state` 分层）。
    pub session_paused: bool,
    /// 速度分子/分母 [env+0x22b4]/[0x22b8]（写方=装载期 ctor，见 world_entry）。
    pub speed_num: i32,
    pub speed_den: i32,
    /// 本机槽/在局模式 [env+0x610]（两读法张力=E-0231 未决⑧，raw）。
    pub local_slot_0610: i32,
}

/// 地形摘要（w3e 单一源；引擎存储口径=w−1/h−1）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerrainState {
    pub w3e_version: u32,
    /// w3e 头 raw 宽（tile 数）。
    pub width: u32,
    /// w3e 头 raw 高。
    pub height: u32,
    /// 引擎存储口径（ctx+0xb4/0xb8 = w−1/h−1）。
    pub engine_width: u32,
    pub engine_height: u32,
    /// tile 总数（w×h）。
    pub tiles: u64,
    pub tileset_letter: u8,
    pub tileset_flag: u32,
}

/// 玩家槽审计（w3i 项序 + HM3W 声明计数对拍）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerRoster {
    /// HM3W 名后玩家槽计数（装载核写入值；E-0229 增补面3②）。
    pub declared_slots: u32,
    /// w3i 玩家项中 `[+4]==1` 的计数（引擎同口径重算）。
    pub counted_slots: usize,
    /// 两计数一致（良构语料恒真；不一致=审计红面）。
    pub slots_consistent: bool,
    /// w3i 玩家项（raw 透出，序=段表序）。
    pub items: Box<[PlayerSlot]>,
    /// 未决清单（=[`PLAYER_PENDING`]）。
    pub pending: &'static [&'static str],
}

/// 一条 w3i 玩家槽（raw 记录；仅槽计数口径带语义）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerSlot {
    /// 段表序。
    pub index: usize,
    /// 名字 cstr raw（编码未证，lossy 文本另给）。
    pub name_raw: Vec<u8>,
    /// 名字 lossy 投影（仅供审计显示，非解码语义）。
    pub name: String,
    /// `fields_a[1]==Some(1)`——引擎槽计数口径（E-0229 FUN_6f6f0d20）。
    pub counted_slot: bool,
    /// +0x00/+0x04/+0x08/+0x0c raw。
    pub fields_a: [Option<u32>; 4],
    /// +0x6c/+0x70 raw。
    pub fields_e: [Option<u32>; 2],
    /// +0x74/+0x78 raw（ver>4）。
    pub fields_g: [Option<u32>; 2],
}

/// 实体静态审计摘要（[`EntityStateLayer`] 装配面的投影；零行为）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntitySummary {
    /// war3map.doo 结局（缺档/装载/损坏）。
    pub doo_outcome: DooOutcomeKind,
    /// doo 头在档。
    pub doo_header_present: bool,
    /// 成功实例化计数（两段门通过）。
    pub placed: usize,
    /// 定义门拒绝计数。
    pub rejected: usize,
    /// 异常台账（四类归一后的全量；良构语料应为空）。
    pub anomalies: Box<[EntityAnomaly]>,
    /// 放置面未决字段（[`crate::world_entities::PLACEMENT_PENDING_FIELDS`]）。
    pub pending_fields: &'static [&'static str; 5],
    /// 恒 false——实体不是可操作单位（任务红线）。
    pub operational_units: bool,
}

/// 本地选择模型（模型层；见模块边界 2）。
///
/// 只记录本进程选择集；不编码 0x16/0x17、不映射引擎选择状态、不产生命令。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SelectionModel {
    ids: BTreeSet<EntityId>,
    from_script: bool,
}

/// 战斗面快照（P2 战斗基础刀面 2026-11-16；模型层——HUD 消费面）。
///
/// 计数单一源=[`crate::entity_store::EntityStateLayer::battle_counts`]；
/// 引擎战斗机械零取证（见 [`crate::entity_store::BATTLE_MODEL_DECLARATIONS`]）
/// ——本快照只透模型层读数，不承载任何引擎断言。HUD 帧族显示面（如
/// SimpleInfoPanelIconDamage=E-0209）的数值绑定=后续消费窗。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BattleSummary {
    /// 在世数（含生命未初始化的审计在册实体）。
    pub alive: usize,
    /// 已死亡数（模型死亡规则/KillUnit 面）。
    pub dead: usize,
    /// 已移除数（RemoveUnit 面）。
    pub removed: usize,
    /// 生命已初始化的在世实体数。
    pub life_tracked: usize,
    /// 战斗 journal 行数（装配后累计）。
    pub journal_entries: usize,
    /// 未消费战斗 Pending 事件数（默认 0——经 [`Self::with_battle_pending`]
    /// 由持有 tick 域的调用方补投）。
    pub pending_events: usize,
    /// 模型层声明清单（=[`crate::entity_store::BATTLE_MODEL_DECLARATIONS`]）。
    pub declarations: &'static [&'static str],
}

impl BattleSummary {
    /// 空面（无战斗域输入）。
    pub fn empty() -> Self {
        BattleSummary {
            alive: 0,
            dead: 0,
            removed: 0,
            life_tracked: 0,
            journal_entries: 0,
            pending_events: 0,
            declarations: crate::entity_store::BATTLE_MODEL_DECLARATIONS,
        }
    }

    /// 从实体状态层战斗子层装配（计数+journal 长度）。
    pub fn from_layer(layer: &crate::entity_store::EntityStateLayer) -> Self {
        let c = layer.battle_counts();
        BattleSummary {
            alive: c.alive,
            dead: c.dead,
            removed: c.removed,
            life_tracked: c.life_tracked,
            journal_entries: layer.battle_journal().len(),
            pending_events: 0,
            declarations: crate::entity_store::BATTLE_MODEL_DECLARATIONS,
        }
    }

    /// 补投 Pending 事件计数（builder；调用方=持有
    /// `tick_consumers::BattleTickDomain` 的宿主——`pending_events().len()`）。
    pub fn with_battle_pending(mut self, pending: usize) -> Self {
        self.pending_events = pending;
        self
    }
}

impl SelectionModel {
    /// 单选替换（清空后插入）。
    pub fn select_only(&mut self, id: EntityId) {
        self.clear();
        self.ids.insert(id);
    }

    /// 追加（返回值=是否新增）。
    pub fn add(&mut self, id: EntityId) -> bool {
        self.ids.insert(id)
    }

    /// 移除（返回值=是否命中）。
    pub fn remove(&mut self, id: EntityId) -> bool {
        self.ids.remove(&id)
    }

    /// 清空。
    pub fn clear(&mut self) {
        self.ids.clear();
        self.from_script = false;
    }

    pub(crate) fn replace_from_script(&mut self, ids: impl Iterator<Item = EntityId>) {
        self.ids = ids.collect();
        self.from_script = true;
    }

    pub(crate) fn is_from_script(&self) -> bool {
        self.from_script
    }

    pub fn contains(&self, id: EntityId) -> bool {
        self.ids.contains(&id)
    }

    pub fn len(&self) -> usize {
        self.ids.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    /// 选择集（升序；快照直用）。
    pub fn ids(&self) -> Vec<EntityId> {
        self.ids.iter().copied().collect()
    }
}

impl WorldStateSnapshot {
    /// 补投战斗面（builder；调用方=持有被驱动 `EntityStateLayer` 与
    /// `tick_consumers::BattleTickDomain` 的宿主——快照装配单一入口不重建层，
    /// 战斗读数唯一来源=被驱动层）。
    pub fn with_battle(mut self, battle: BattleSummary) -> Self {
        self.battle = battle;
        self
    }
}

/// 装配世界状态快照（纯读；`prelude`=None 时实体面空档、选择必须为空；
/// `script_units`=脚本单位投影面〔车道未装=空面，调用方=
/// `WorldEntryChain::world_state`〕）。
pub fn assemble(
    session: &GameSession,
    world: &WorldRuntime,
    chain_phase: ChainPhase,
    prelude: Option<&WorldPrelude>,
    selection: &SelectionModel,
    script_units: ScriptUnitsFace,
) -> WorldStateSnapshot {
    let clock = ClockSnapshot {
        chain_phase,
        world_phase: world.phase(),
        game_state: world.session_gate_state(),
        game_ms: world.clock.game_ms_1c70,
        paused_flag_22bc: world.clock.paused_22bc,
        session_paused: session.lifecycle().paused(),
        speed_num: world.clock.speed_num_22b4,
        speed_den: world.clock.speed_den_22b8,
        local_slot_0610: world.session.local_slot_0610,
    };
    let terrain = session.terrain().map(|t| TerrainState {
        w3e_version: t.version,
        width: t.width,
        height: t.height,
        engine_width: t.width.saturating_sub(1),
        engine_height: t.height.saturating_sub(1),
        tiles: t.width as u64 * t.height as u64,
        tileset_letter: t.tileset_letter,
        tileset_flag: t.tileset_flag,
    });
    let players = player_roster(session);
    // 战斗面默认空：`EntitySnapshot::state_layer()` 每次重建全新层（静态投影
    // ——无运行期战斗状态），真实读数唯一来源=宿主持有的被驱动层，经
    // [`WorldStateSnapshot::with_battle`] 显式补投（单一源，防双源漂移）。
    let battle = BattleSummary::empty();
    let entities = match prelude {
        Some(p) => entity_summary(p),
        None => EntitySummary {
            doo_outcome: DooOutcomeKind::Absent,
            doo_header_present: false,
            placed: 0,
            rejected: 0,
            anomalies: Box::new([]),
            pending_fields: &crate::world_entities::PLACEMENT_PENDING_FIELDS,
            operational_units: false,
        },
    };
    WorldStateSnapshot {
        hud: session.hud_snapshot(),
        clock,
        terrain,
        players,
        player_states: None,
        entities,
        script_units,
        selection: selection.ids(),
        selection_from_script: selection.is_from_script(),
        selected_unit_vitals: BTreeMap::new(),
        selected_unit_attrs: BTreeMap::new(),
        selected_obj_fields: BTreeMap::new(),
        selected_unit_abilities: BTreeMap::new(),
        battle,
        models: MODEL_DECLARATIONS,
    }
}

/// 玩家槽装配（HM3W 声明计数 vs w3i `[+4]==1` 重算；E-0229 增补面3② 对拍）。
fn player_roster(session: &GameSession) -> PlayerRoster {
    let items: Vec<PlayerSlot> = session
        .players()
        .iter()
        .enumerate()
        .map(|(index, p)| player_slot(index, p))
        .collect();
    let counted = items.iter().filter(|s| s.counted_slot).count();
    let declared = session.metadata().hm3w_player_slots;
    PlayerRoster {
        declared_slots: declared,
        counted_slots: counted,
        slots_consistent: declared as usize == counted,
        items: items.into_boxed_slice(),
        pending: PLAYER_PENDING,
    }
}

fn player_slot(index: usize, p: &W3iPlayer) -> PlayerSlot {
    PlayerSlot {
        index,
        name_raw: p.name.clone(),
        name: String::from_utf8_lossy(&p.name).into_owned(),
        counted_slot: p.fields_a[1] == Some(1),
        fields_a: p.fields_a,
        fields_e: p.fields_e,
        fields_g: p.fields_g,
    }
}

/// 实体摘要（异常台账经 [WorldPrelude::state_layer] 单一源归一）。
fn entity_summary(prelude: &WorldPrelude) -> EntitySummary {
    let snap = &prelude.entities;
    let layer = snap.state_layer();
    EntitySummary {
        doo_outcome: snap.doo_outcome_kind,
        doo_header_present: snap.doo_header.is_some(),
        placed: snap.placed,
        rejected: snap.rejected.len(),
        anomalies: layer.anomalies().to_vec().into_boxed_slice(),
        pending_fields: snap.placement_pending_fields,
        operational_units: snap.is_operational_units(),
    }
}

#[cfg(test)]
mod tests;
