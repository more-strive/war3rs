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
use crate::netsession::DESCRIPTOR_DWORDS;
use crate::script_runtime::tick_exec::TickExecCore;
use crate::script_runtime::trigger_host::TrigObj;
use crate::tick_consumers::{
    FamilyCallback, TimerDomain, TimerFamilyState, TimerNode, TimerTierChain,
};
use crate::world_entities::EntityId;
use crate::world_entry::{ChainPhase, WorldEntryChain};
use crate::world_prelude::{DooOutcomeKind, WorldPrelude};
use crate::world_runtime::{WorldPhase, WorldRuntime};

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

/// 当前执行域已记录的单位状态。缺少的字段与真实零值分开承载。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct UnitVitals {
    pub life: Option<f32>,
    pub max_life: Option<f32>,
    pub mana: Option<f32>,
    pub max_mana: Option<f32>,
}

/// 单位运行期能力投影行（CMD-CARD-W 2026-12-22；`spell_abilities` 活记录
/// 单行——`CAbility` 面最小承载，命令卡计划消费）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UnitAbilityFace {
    /// 能力 id（fourCC 大端位型——spell 域 `fourcc()` 同形）。
    pub id: u32,
    /// 运行期等级（0-based+1＝`GetUnitAbilityLevel` 口径）。
    pub level: i32,
    /// 隐藏位（`flags_20` bit5 清零＝非隐藏；`ABIL_FLAG_HIDDEN_SRC`）。
    pub hidden: bool,
}

/// 投影单位运行期能力面（`TickExecCore` 活记录现算——链表序；先例=
/// `script_units_face` 同窗现算口径）。缺容器记录=空面；隐藏位=
/// `flags_20` bit5（E-0310 `ABIL_FLAG_HIDDEN_SRC`）；等级=`get_level`+1。
pub fn unit_abilities_face(core: &TickExecCore, handle: i32) -> Vec<UnitAbilityFace> {
    core.spell_abilities_of(handle)
        .map(|entry| {
            entry
                .list
                .iter()
                .map(|abil| UnitAbilityFace {
                    id: abil.id_34,
                    level: crate::world_runtime::spell::ability::get_level(Some(abil)),
                    hidden: abil.flags_20
                        & crate::world_runtime::spell::ability::ABIL_FLAG_HIDDEN_SRC
                        != 0,
                })
                .collect()
        })
        .unwrap_or_default()
}

impl UnitVitals {
    pub(crate) fn from_states(states: &BTreeMap<i32, f32>) -> Option<Self> {
        let get = |id| states.get(&id).copied().filter(|value| value.is_finite());
        let values = Self {
            life: get(0),
            max_life: get(1),
            mana: get(2),
            max_mana: get(3),
        };
        (values != Self::default()).then_some(values)
    }
}

/// 选中单位运行期属性面（SELINFO-PORTRAIT-W，2026-12-21；HUD 消费投影——
/// 先例=`selected_unit_vitals` 同窗供域）。
///
/// 值源＝脚本车道活记录：无敌/名字覆写＝`unit_attrs` 记录域（E-0318 U4
/// `SetUnitInvulnerable`→record.invulnerable／U6 名字覆写域）；英雄域＝
/// `UnitRecord::hero`（E-0308 H1）经 `hero::attrs::get_hero_{str,agi,int}`
/// 总值面（base+trunc(lv×plus)，E-0308 Q3 转录原样复用）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitRuntimeFace {
    /// 单位 +0x5c 原始标志，供 E-0333 单选详情分派读取。
    pub flags_5c: u32,
    /// `SetUnitInvulnerable` 运行期旗（E-0318 U4；缺记录=false＝缺省面）。
    pub invulnerable: bool,
    /// `SetUnitName` 覆写（E-0318 U6 记录域；None=无覆写）。
    pub name_override: Option<String>,
    /// 英雄域（E-0308；非英雄/缺记录=None）。
    pub hero: Option<UnitHeroFace>,
}

/// 英雄运行期读面（E-0308 Q3 总值；等级＝GetHeroLevel 语义 level_0based+1）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UnitHeroFace {
    /// 英雄等级（1 起）。
    pub level: i32,
    /// 力量总值（base+成长，`get_hero_str` 同核）。
    pub strength: i32,
    /// 敏捷总值。
    pub agility: i32,
    /// 智力总值。
    pub intellect: i32,
    /// 主属性（1=STR 2=INT 3=AGI 序数承载——HeroState +0xcc 域序）。
    pub primary: UnitPrimaryAttr,
}

/// 英雄主属性枚举（`PrimaryAttr` 的 Copy 投影；序=HeroState +0xcc 域）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum UnitPrimaryAttr {
    #[default]
    Str,
    Int,
    Agi,
}

impl From<crate::world_runtime::hero::PrimaryAttr> for UnitPrimaryAttr {
    fn from(v: crate::world_runtime::hero::PrimaryAttr) -> Self {
        match v {
            crate::world_runtime::hero::PrimaryAttr::Str => UnitPrimaryAttr::Str,
            crate::world_runtime::hero::PrimaryAttr::Int => UnitPrimaryAttr::Int,
            crate::world_runtime::hero::PrimaryAttr::Agi => UnitPrimaryAttr::Agi,
        }
    }
}

/// 投影单位运行期属性面（SELINFO-PORTRAIT-W；`TickExecCore` 活记录现算，
/// 先例=`script_units_face` 同窗现算口径）。缺单位记录=`None`；英雄域按
/// `UnitRecord::hero` 在场性；无敌/名字覆写按 `unit_attrs` 记录在场性
/// （缺记录=缺省面 false/None——`SetUnitInvulnerable` 未施加之缺省语义）。
pub fn unit_runtime_face(core: &TickExecCore, handle: i32) -> Option<UnitRuntimeFace> {
    use crate::world_runtime::hero::attrs as hero_attrs;
    let rec = core.units().get(&handle)?;
    let hero = rec.hero.as_ref().map(|h| UnitHeroFace {
        level: h.level_0based + 1,
        strength: hero_attrs::get_hero_str(h, true, hero_attrs::HeroAttrBonuses::default()),
        agility: hero_attrs::get_hero_agi(h, true, hero_attrs::HeroAttrBonuses::default()),
        intellect: hero_attrs::get_hero_int(h, true, hero_attrs::HeroAttrBonuses::default()),
        primary: UnitPrimaryAttr::from(h.primary_attr),
    });
    let attrs = core.unit_attrs().record(handle);
    Some(UnitRuntimeFace {
        flags_5c: rec.flags_5c,
        invulnerable: attrs.is_some_and(|r| r.invulnerable),
        name_override: attrs.and_then(|r| r.unit_name_override.clone()),
        hero,
    })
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

// ===== 脚本单位世界读面（E-0253 U-D3 接线，2026-11-17；纯消费零新 job） =====

/// 一行脚本单位世界读面（活性集成员）。
///
/// 四域值源=**单一数据源 [`TickExecCore::units`] 活记录**（非
/// `ScriptUnitFacts` 创建快照——读侧现算联锚，结构性免疫失同步）：
/// 身份 obj_id=fourCC be（=unit+0x30 类型 id 位型，E-0253 §3 GetUnitTypeId）
/// /owner（=玩家槽）/x/y（＝位置读穿函数 [`TickExecCore::unit_position`]：
/// 接过行走订单的单位由单位行走链 provider 现位实时算——E-0250 增补六 C20；
/// 其余回退记录的放置事实，逐位不变）/face（度）。
/// 生命/速度/模板域**不携带**（U-D1+states 键义未证——不补默认行为）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScriptUnitFace {
    /// 落世界实体锚（`TickExecCore::world_store` ScriptUnit 实例）。
    pub entity: EntityId,
    /// JASS unit 句柄（CreateUnit 产物，UNIT_HANDLE_BASE 域）。
    pub handle: i32,
    /// 对象 id（fourCC big-endian 字节）。
    pub obj_id: [u8; 4],
    /// owner 玩家槽。
    pub owner: i32,
    /// 显式 SetUnitColor 覆盖（E-0318 U6）。
    pub team_color: Option<i32>,
    /// 世界坐标 x。
    pub x: f32,
    /// 世界坐标 y。
    pub y: f32,
    /// 朝向（度）。
    pub face: f32,
}

/// 脚本单位世界读面（一次快照的投影集）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScriptUnitsFace {
    /// 活性集（removed 旗行口径=产品世界单位，E-0253 注记二；句柄升序=
    /// `units` BTreeMap 迭代序）。
    pub units: Box<[ScriptUnitFace]>,
    /// 落世界账本全量（含 removed——`world_store().len()`；活性差=移除面
    /// 在册审计，U-D2 移除写方沿留不猜语义）。
    pub ledger: usize,
}

impl ScriptUnitsFace {
    /// 空面（车道未安装/零单位）。
    pub fn empty() -> Self {
        Self::default()
    }
}

/// 投影脚本单位世界读面（活性集活记录联锚；纯读零克隆仓）。
///
/// 单一数据源=[`TickExecCore::units`] 活记录：每句柄（升序）取记录行
/// （removed 旗过滤=活性集）联 [`TickExecCore::world_entity_of`] 锚成行。
/// 每次调用现算——无帧间持久副本（「只复制启动快照后失同步」结构性免疫）。
/// 句柄缺锚（不可达：create_unit_world 两写同体）=防御跳过不 panic。
pub fn script_units_face(core: &TickExecCore) -> ScriptUnitsFace {
    let mut units = Vec::new();
    for (&h, rec) in core.units() {
        if rec.removed {
            continue;
        }
        let Some(entity) = core.world_entity_of(h) else {
            continue;
        };
        // 位置读穿（E-0250 增补六 C20）：HUD／世界场景经本面随动。
        let p = core.unit_position(h).unwrap_or([rec.x, rec.y]);
        units.push(ScriptUnitFace {
            entity,
            handle: h,
            obj_id: rec.unit_id.to_be_bytes(),
            owner: rec.owner,
            team_color: core
                .unit_attrs()
                .record(h)
                .and_then(|attrs| attrs.team_color),
            x: p[0],
            y: p[1],
            face: rec.face,
        });
    }
    ScriptUnitsFace {
        units: units.into_boxed_slice(),
        ledger: core.world_store().len(),
    }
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

// ===========================================================================
// 存档捕获/恢复（P2 存档恢复刀面 2026-11-16；wire 面=crate::save::content，
// 证据契约=.zcode/plans/plan-save-restore-20261116.md）
//
// 引擎态⇄wire 面映射单一源。捕获=纯读（`&mut` 仅为复用 `script_exec_mut`
// 访问器——无 world_entry 不可变访问器可用的既成事实）；恢复=对**已装载同图**
// 链应用存档面（原版恢复=重装载+状态应用两段，本模型同构：链 B 先按同源
// 装载/引导，再 [`restore_savegame`] 覆写运行域）。
//
// 不入档（显式）：worldstart 编排对象（boot 产物）、JASS 全局/串堆（Instance
// 逐名面=形状级 Pending）、脚本编译产物（重装载重产）、选择模型（本地
// UI 态）、tick journal（诊断面）。worldstart `GameObject`/`world_started`
// 位在恢复侧不写——链 B 自带其 boot 结果。
// ===========================================================================

/// 恢复拒绝（结构门；模型层门+引擎域宽门）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RestoreError {
    /// 地图不匹配（恢复门模型层：容器名/w3i 版本两键；引擎侧存档-地图匹配
    /// 门体未开档=Pending 注记）。
    MapMismatch {
        /// 档内容器名（lossy 投影）。
        saved_name: String,
        /// 档内 w3i 版本。
        saved_w3i_version: u32,
    },
    /// 槽位数不匹配（档内槽面头 vs 链会话记录表宽）。
    SlotCountMismatch {
        /// 档内槽计数。
        saved: usize,
        /// 链槽计数。
        chain: usize,
    },
    /// 加入描述符宽度不匹配（0x2e dword 定宽——E-0231 事实F）。
    DescriptorWidth {
        /// 档内宽。
        saved: usize,
        /// 引擎定宽。
        engine: usize,
    },
    /// Timer/触发器面非空但脚本车道未装（恢复目标缺位）。
    ScriptLaneMissing,
    /// wire Timer 回调形状值域外（透传 `save::content` 错）。
    TimerCallbackKind(u32),
}

impl RestoreError {
    /// 错误原因（审计面）。
    pub fn reason(&self) -> &'static str {
        match self {
            Self::MapMismatch { .. } => "存档与装载地图不匹配（容器名/w3i 版本门）",
            Self::SlotCountMismatch { .. } => "存档槽位数与链会话记录表宽不符",
            Self::DescriptorWidth { .. } => "加入描述符宽度与引擎定宽不符",
            Self::ScriptLaneMissing => "Timer/触发器面非空但脚本车道未安装",
            Self::TimerCallbackKind(_) => "Timer 回调形状 wire 值域外",
        }
    }
}

/// 恢复报告（应用面审计；非错误面的如实计数）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RestoreReport {
    /// 六字段已应用的触发器数。
    pub triggers_applied: usize,
    /// 句柄在链上缺位（未建/非 Trigger 变体）的触发器数。
    pub triggers_missing: usize,
    /// +0x78 raw 字段承载未应用计数（语义未证——TRIGGER_FIELD_NOTES[5]）。
    pub flag_078_carried: usize,
    /// 实体面=审计摘要，恒不回写（引擎实体序列化面未证）。
    pub entity_face_audit_only: bool,
    /// 会话相位暂停镜像已对齐（true=应用了 pause()/resume()）。
    pub pause_mirror_applied: bool,
}

/// 捕获存档内容（纯读映射；触发器枚举源=事件注册表——**未注册触发器不入
/// 档**，枚举完备性 Pending 见 `save::content::SAVEGAME_PENDING`）。
pub fn capture_savegame(chain: &mut WorldEntryChain) -> crate::save::SavegameContent {
    use crate::save as s;
    let world = chain.world();
    let clock = &world.clock;
    let map_face = s::MapSessionFace {
        map_name: chain.session().metadata().container_name.clone(),
        w3i_version: chain.session().metadata().w3i_version,
        declared_player_slots: chain.session().metadata().hm3w_player_slots,
        session_paused: chain.session().lifecycle().paused(),
    };
    let clock_face = s::ClockFace {
        state_0278: clock.state_0278,
        sub_state_0614: clock.sub_state_0614,
        paused_22bc: clock.paused_22bc,
        first_frame_2248: clock.first_frame_2248,
        prev_ts_224c: clock.prev_ts_224c,
        budget_2250: clock.budget_2250,
        speed_22b0: clock.speed_22b0,
        speed_num_22b4: clock.speed_num_22b4,
        speed_den_22b8: clock.speed_den_22b8,
        adaptive_2258: clock.adaptive_2258,
        adapt_a_225c: clock.adapt_a_225c,
        cmd_buffer_0284: clock.cmd_buffer_0284,
        rate_idx_22a8: clock.rate_idx_22a8,
        rate_scale_22ac: clock.rate_scale_22ac,
        game_ms_1c70: clock.game_ms_1c70,
        sub_counter_22c0: clock.sub_counter_22c0,
        dispatch_mode_1c6c: clock.dispatch_mode_1c6c,
        busy_a_02ec: clock.busy_a_02ec,
        busy_b_02f4: clock.busy_b_02f4,
        busy_counters: clock.busy_counters,
    };
    let slots = world
        .session
        .records
        .iter()
        .map(|rec| s::SlotRecordFace {
            state_0278: rec.state_0278,
            prev_state_027c: rec.prev_state_027c,
            cmd_buffer_0284: rec.cmd_buffer_0284,
            joined_0288: rec.joined_0288,
            flag_028c: rec.flag_028c,
            net_slot_02dc: rec.net_slot_02dc,
            pauser_02dd: rec.pauser_02dd,
            save_budget_02e0: rec.save_budget_02e0,
            resume_after_save_02e4: rec.resume_after_save_02e4,
            descriptor_013c: rec.descriptor_013c.to_vec(),
        })
        .collect::<Vec<_>>();
    let local_slot_0610 = world.session.local_slot_0610;
    let entities = match chain.prelude() {
        Some(p) => {
            let s = entity_summary(p);
            s::EntityAuditFace {
                doo_present: s.doo_header_present,
                placed: s.placed as u32,
                rejected: s.rejected as u32,
                anomalies: s.anomalies.len() as u32,
            }
        }
        None => s::EntityAuditFace::default(),
    };
    // Timer/触发器面（脚本车道缺位=空面——如实承载）。
    let mut timers = s::TimerDomainFace::default();
    let mut triggers = Vec::new();
    if let Some(domain) = chain.script_exec_mut() {
        timers = timer_face_of(&domain.core.timer_domain);
        let mut handles: Vec<i32> = domain
            .core
            .registry
            .registrations()
            .iter()
            .map(|r| r.trigger)
            .collect();
        handles.sort_unstable();
        handles.dedup();
        for h in handles {
            if let Some(TrigObj::Trigger {
                flag_020,
                eval_count_058,
                exec_count_05c,
                pending_060,
                last_result_074,
                ..
            }) = domain.core.host.object(h)
            {
                triggers.push(s::TriggerSaveFace {
                    handle: h,
                    fields: [
                        *flag_020 as u32,
                        *eval_count_058,
                        *exec_count_05c,
                        *pending_060 as u32,
                        *last_result_074 as u32,
                        0, // +0x78 raw：引擎侧未建模——承载 0，恢复侧不应用。
                    ],
                });
            }
        }
    }
    s::SavegameContent {
        map: map_face,
        clock: clock_face,
        slots,
        local_slot_0610,
        entities,
        timers,
        triggers,
    }
}

/// Timer 域→wire 面（堆序原样；族身份→wire 0/1/2；差分供给暂态+分层链态
/// 承载——TIMER-EV2 ①⑥）。
fn timer_face_of(domain: &TimerDomain) -> crate::save::TimerDomainFace {
    let families = domain
        .families
        .iter()
        .enumerate()
        .map(|(idx, f)| crate::save::TimerFamilyFace {
            now_040: f.now_040,
            tick_count_044: f.tick_count_044,
            last_refresh_048: domain.last_refresh_048[idx],
            nodes: f
                .heap
                .iter()
                .map(|n| crate::save::TimerNodeFace {
                    due_04: n.due_04,
                    flags_010: n.flags_010,
                    enabled_012: n.enabled_012,
                    seq_014: n.seq_014,
                    callback_kind: match n.callback {
                        FamilyCallback::DispatchStation => 0,
                        FamilyCallback::VtSlot18 => 1,
                        FamilyCallback::Direct => 2,
                    },
                    period: n.period,
                    tier: n.tier.map(|t| crate::save::TimerTierFace {
                        base_014: t.base_014,
                        remaining_016: t.remaining_016,
                        mod_018: t.mod_018,
                        armed_bit4: t.armed_bit4,
                    }),
                })
                .collect(),
        })
        .collect();
    crate::save::TimerDomainFace {
        families,
        free_list_count: domain.free_list_count,
        fires: domain.fires,
    }
}

/// wire 面→Timer 域（整堆回填不重排；值域门）。
fn timer_domain_from(face: &crate::save::TimerDomainFace) -> Result<TimerDomain, RestoreError> {
    let mut families = Vec::with_capacity(4);
    let mut last_refresh = [None; 4];
    for (idx, f) in face.families.iter().enumerate() {
        let mut heap = Vec::with_capacity(f.nodes.len());
        for n in &f.nodes {
            let callback = match n.callback_kind {
                0 => FamilyCallback::DispatchStation,
                1 => FamilyCallback::VtSlot18,
                2 => FamilyCallback::Direct,
                got => return Err(RestoreError::TimerCallbackKind(got)),
            };
            heap.push(TimerNode {
                due_04: n.due_04,
                flags_010: n.flags_010,
                enabled_012: n.enabled_012,
                seq_014: n.seq_014,
                callback,
                period: n.period,
                tier: n.tier.map(|t| TimerTierChain {
                    base_014: t.base_014,
                    remaining_016: t.remaining_016,
                    mod_018: t.mod_018,
                    armed_bit4: t.armed_bit4,
                }),
            });
        }
        if idx < 4 {
            last_refresh[idx] = f.last_refresh_048;
        }
        families.push(TimerFamilyState {
            heap,
            now_040: f.now_040,
            tick_count_044: f.tick_count_044,
        });
    }
    let arr: [TimerFamilyState; 4] = match families.try_into() {
        Ok(a) => a,
        Err(_) => return Err(RestoreError::TimerCallbackKind(u32::MAX)), // 不可达：decode 族计数门=4
    };
    Ok(TimerDomain {
        families: arr,
        free_list_count: face.free_list_count,
        fires: face.fires,
        // 差分供给暂态随存档承载（TIMER-EV2 ⑨定谳沿注：产品自建观测面非引擎
        // 字段——弹出基=cand 语义下锁步精确续跑的承载，TIMER-W2 登记面升级）。
        last_refresh_048: last_refresh,
    })
}

/// 应用存档内容到**已装载同图**链（结构门→时钟/槽记录回写→Timer 域回填→
/// 触发器六字段覆写→暂停镜像对齐）。
///
/// 门（拒即零变更）：同图匹配（容器名+w3i 版本）/槽位宽/描述符宽；Timer·
/// 触发器面非空时要求脚本车道在场。恢复后 [`WorldEntryChain::frame`] 照常
/// 驱动（走时门读 slot0 GAME_STATE=已恢复值——「继续 GameTick」面）。
pub fn restore_savegame(
    chain: &mut WorldEntryChain,
    content: &crate::save::SavegameContent,
) -> Result<RestoreReport, RestoreError> {
    // 门 1：同图匹配。
    let meta = chain.session().metadata();
    if content.map.map_name != meta.container_name || content.map.w3i_version != meta.w3i_version {
        return Err(RestoreError::MapMismatch {
            saved_name: String::from_utf8_lossy(&content.map.map_name).into_owned(),
            saved_w3i_version: content.map.w3i_version,
        });
    }
    // 门 2：槽位宽。
    let chain_slots = chain.world().session.records.len();
    if content.slots.len() != chain_slots {
        return Err(RestoreError::SlotCountMismatch {
            saved: content.slots.len(),
            chain: chain_slots,
        });
    }
    // 门 3：描述符宽（先验全槽，零变更纪律）。
    for s_face in &content.slots {
        if s_face.descriptor_013c.len() != DESCRIPTOR_DWORDS {
            return Err(RestoreError::DescriptorWidth {
                saved: s_face.descriptor_013c.len(),
                engine: DESCRIPTOR_DWORDS,
            });
        }
    }
    // 门 4：脚本车道在场性（Timer/触发器面有任何实质状态才要求）。
    let timers_carry_state = content.timers.fires != 0
        || content.timers.free_list_count != 0
        || content
            .timers
            .families
            .iter()
            .any(|f| !f.nodes.is_empty() || f.now_040 != 0.0 || f.tick_count_044 != 0);
    let lane_needed = timers_carry_state || !content.triggers.is_empty();
    if lane_needed && chain.script_exec_mut().is_none() {
        return Err(RestoreError::ScriptLaneMissing);
    }
    // Timer 域先转换（值域错误在零变更段抛出——decode 已门，此处双保险）。
    let timer_domain = timer_domain_from(&content.timers)?;
    let mut report = RestoreReport {
        entity_face_audit_only: true,
        ..RestoreReport::default()
    };
    // 时钟面回写（别名域 local_slot 以槽面头为单一源）。
    {
        let world = chain.world_mut();
        let k = &content.clock;
        let clock = &mut world.clock;
        clock.state_0278 = k.state_0278;
        clock.sub_state_0614 = k.sub_state_0614;
        clock.paused_22bc = k.paused_22bc;
        clock.first_frame_2248 = k.first_frame_2248;
        clock.prev_ts_224c = k.prev_ts_224c;
        clock.budget_2250 = k.budget_2250;
        clock.speed_22b0 = k.speed_22b0;
        clock.speed_num_22b4 = k.speed_num_22b4;
        clock.speed_den_22b8 = k.speed_den_22b8;
        clock.adaptive_2258 = k.adaptive_2258;
        clock.adapt_a_225c = k.adapt_a_225c;
        clock.cmd_buffer_0284 = k.cmd_buffer_0284;
        clock.rate_idx_22a8 = k.rate_idx_22a8;
        clock.rate_scale_22ac = k.rate_scale_22ac;
        clock.game_ms_1c70 = k.game_ms_1c70;
        clock.sub_counter_22c0 = k.sub_counter_22c0;
        clock.dispatch_mode_1c6c = k.dispatch_mode_1c6c;
        clock.busy_a_02ec = k.busy_a_02ec;
        clock.busy_b_02f4 = k.busy_b_02f4;
        clock.busy_counters = k.busy_counters;
        // 槽记录回写（九域 raw；GAME_STATE 别名同步=回写同一 dword 语义）。
        for (rec, face) in world.session.records.iter_mut().zip(&content.slots) {
            rec.state_0278 = face.state_0278;
            rec.prev_state_027c = face.prev_state_027c;
            rec.cmd_buffer_0284 = face.cmd_buffer_0284;
            rec.joined_0288 = face.joined_0288;
            rec.flag_028c = face.flag_028c;
            rec.net_slot_02dc = face.net_slot_02dc;
            rec.pauser_02dd = face.pauser_02dd;
            rec.save_budget_02e0 = face.save_budget_02e0;
            rec.resume_after_save_02e4 = face.resume_after_save_02e4;
            for (d, v) in rec
                .descriptor_013c
                .iter_mut()
                .zip(face.descriptor_013c.iter())
            {
                *d = *v;
            }
        }
        world.session.local_slot_0610 = content.local_slot_0610;
        clock.local_slot_0610 = content.local_slot_0610;
    }
    // Timer 域+触发器六字段（车道面）。
    if let Some(domain) = chain.script_exec_mut() {
        domain.core.timer_domain = timer_domain;
        for t in &content.triggers {
            let fields = t.fields;
            match domain.core.host.trigger_mut(t.handle) {
                Some(TrigObj::Trigger {
                    flag_020,
                    eval_count_058,
                    exec_count_05c,
                    pending_060,
                    last_result_074,
                    ..
                }) => {
                    *flag_020 = fields[0] as i32;
                    *eval_count_058 = fields[1];
                    *exec_count_05c = fields[2];
                    *pending_060 = fields[3] as i32;
                    *last_result_074 = fields[4] as i32;
                    report.triggers_applied += 1;
                    if fields[5] != 0 {
                        report.flag_078_carried += 1;
                    }
                }
                _ => report.triggers_missing += 1,
            }
        }
    }
    // 暂停镜像对齐（glue judge 口径；违反前置=如实计数不升级为错误）。
    let want_paused = content.map.session_paused;
    let session = chain.session_mut();
    let aligned_by_pause =
        want_paused && !session.lifecycle.paused() && session.lifecycle.pause().is_ok();
    let aligned_by_resume =
        !want_paused && session.lifecycle.paused() && session.lifecycle.resume().is_ok();
    if aligned_by_pause || aligned_by_resume {
        report.pause_mirror_applied = true;
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_model_is_local_only() {
        let mut sel = SelectionModel::default();
        assert!(sel.is_empty());
        sel.select_only(EntityId::new(3));
        assert!(sel.contains(EntityId::new(3)));
        assert!(sel.add(EntityId::new(5)));
        assert!(!sel.add(EntityId::new(5)));
        assert_eq!(sel.ids(), vec![EntityId::new(3), EntityId::new(5)]);
        assert!(sel.remove(EntityId::new(3)));
        assert!(!sel.remove(EntityId::new(3)));
        sel.select_only(EntityId::new(9));
        assert_eq!(sel.len(), 1);
        sel.clear();
        assert!(sel.is_empty());
    }

    #[test]
    fn unit_vitals_keep_missing_and_non_finite_absent() {
        let states = BTreeMap::new();
        assert_eq!(UnitVitals::from_states(&states), None);
        let partial = BTreeMap::from([(0, 42.0f32)]);
        assert_eq!(
            UnitVitals::from_states(&partial),
            Some(UnitVitals {
                life: Some(42.0),
                ..Default::default()
            })
        );
        let pinned_zero = BTreeMap::from([(0, 0.0f32), (1, 0.0), (2, 0.0), (3, 0.0)]);
        assert_eq!(
            UnitVitals::from_states(&pinned_zero),
            Some(UnitVitals {
                life: Some(0.0),
                max_life: Some(0.0),
                mana: Some(0.0),
                max_mana: Some(0.0),
            })
        );
        let invalid = BTreeMap::from([
            (0, f32::NAN),
            (1, f32::INFINITY),
            (2, 12.0f32),
            (3, f32::NEG_INFINITY),
        ]);
        assert_eq!(
            UnitVitals::from_states(&invalid),
            Some(UnitVitals {
                mana: Some(12.0),
                ..Default::default()
            })
        );
        let all_invalid = BTreeMap::from([(0, f32::NAN), (1, f32::INFINITY)]);
        assert_eq!(UnitVitals::from_states(&all_invalid), None);
    }

    #[test]
    fn model_declarations_cover_four_unsupported_areas() {
        let joined = MODEL_DECLARATIONS.join("\n");
        for k in [
            "选择集",
            "移动/寻路/战斗伤害/AI",
            "非可操作单位",
            "wpm",
            "[+4]==1",
        ] {
            assert!(joined.contains(k), "缺声明：{k}");
        }
    }

    #[test]
    fn battle_summary_face_is_model_layer() {
        let empty = BattleSummary::empty();
        assert_eq!(
            (
                empty.alive,
                empty.dead,
                empty.removed,
                empty.journal_entries,
                empty.pending_events
            ),
            (0, 0, 0, 0, 0)
        );
        let with_pending = empty.with_battle_pending(4);
        assert_eq!(with_pending.pending_events, 4);
        // 声明单一源=entity_store::BATTLE_MODEL_DECLARATIONS（无公式红线在册）。
        let joined = with_pending.declarations.join("\n");
        for k in ["攻击间隔", "死亡判定=E-0247 证据驱动", "Pending"] {
            assert!(joined.contains(k), "缺声明：{k}");
        }
    }
}
