//! 对局 HUD 世界数据接线层（层 5，2026-11-16 P2 HUD 数据接线刀；纯消费
//! 零新取证）。
//!
//! 任务口径三件：
//! 1. **六面接线**——把真实 WorldState/EntityStore 数据接入单位面板/血条/
//!    选择框/资源栏/技能栏/提示。已证数据面=选择集（本地模型）+被选实体
//!    静态身份（对象 id/来源/放置位置/造物生命值百分比）+**脚本单位四域
//!    读面**（E-0253 U-D3：身份/owner/位置/朝向——快照 `script_units`
//!    活性集，单一源=TickExecCore 活记录现算投影）；六面↔帧域映射与数据源
//!    未证清单经 [`ELEMENT_CONTRACTS`] 显式登记（E-0209⑤ 帧名单一源）。
//! 2. **增量更新**——[`HudDelta`] 逐字段差分（相位/屏枚举/暂停两层/退出/
//!    时钟两读数/选择集进出），[`HudRuntime::apply_world`] 幂等落账（同数据
//!    重施加=空差分，帧态零扰动）。
//! 3. **单一数据源**——世界数据只在 [`HudRuntime`] 内落账（本层字段 +
//!    `apply_world` 单入口）；HUD 帧态与 RenderFrame HUD pass 的 DrawList
//!    均出自 [`HudRuntime::first_frame`](super::HudRuntime::first_frame)，
//!    世界数据不旁路进任何渲染消费方。会话域字段（相位/屏/暂停/退出）仍
//!    经 [`apply_snapshot`](super::HudRuntime::apply_snapshot) 单通道施加
//!    （`apply_world` 内部路由，不并轨）。
//!
//! 证据（全部在库）：
//! - **E-0209⑤**（39 名↔FDF 映射：`SimpleInfoPanel.fdf` 一名载 15 帧=12
//!   顶层 SIMPLEFRAME+3 深度1 SIMPLESTATUSBAR；`ResourceBarFrame.fdf`/
//!   `ConsoleUI.fdf` 零子帧=内容全代码域）+ **②**（ConsoleUI TD=
//!   CSimpleConsole；simple 族槽数分层）；
//! - **E-0229 勘误三/消费注记六**（doo 放置实体快照）+ **增补十三 事实E-2**
//!   （放置七浮点定名：坐标 x/y/高度 z/旋转角/缩放三轴）/**事实C-2**
//!   （行区首字节=生命值百分比 [0,100]；装饰 0xff=无生命域哨兵）；
//! - **world_state**（[`WorldStateSnapshot`]/[`SelectionModel`]——选择=本地
//!   模型边界 2：不上线、不映射引擎选择状态）；
//! - **game_session** `hud_snapshot` 契约（HUD 消费面单一源）；
//! - **E-0235②**（`CSelectionCircleTokenizer` 在档=选择圈分派器族存在；
//!   零体证据=渲染面 Pending）。
//!
//! Pending 纪律（任务口径「未证的运行期数值保持 Pending」；2026-11-17
//! E-0255 §3 消费刀改写）：资源栏**值源与读数站写方已证**（gold/lumber=
//! 玩家状态域 ×10 编码值表 /10 读侧——[`super::resources`] 模型面，cover=
//! 零 FDF 帧名全代码建帧故无帧写方）；技能栏/提示两面仍**无已证数据源域**
//! （命令卡=代码建帧域、控制台文本管线未实现）——只登记契约不产数值；
//! 单位面板/血条的**内容写方**
//! （帧槽↔字段映射、面板切换逻辑）未取证——已证数据透出到
//! [`HudWorldData::selection`]，不写帧属性不进 DrawList（0-quads 归因纪律
//! 同层 4 先例：未证写方不伪造）。

use crate::game_session::HudSnapshot;
use crate::glue::ingame::Phase;
use crate::world_entities::{DooFamily, EntityId, EntitySource};
use crate::world_prelude::EntitySnapshot;
use crate::world_state::{ScriptUnitFace, UnitVitals, WorldStateSnapshot};

// ─────────────────────────
// 元素契约（六面 ↔ 帧域 + Pending 清单）
// ─────────────────────────

/// HUD 六面元素（任务口径；元素分类=HUD 层模型面，帧域绑定=证据面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HudElement {
    /// 单位面板（SimpleInfoPanel 顶层 12 帧域——五 Detail+七 Icon）。
    UnitPanel,
    /// 血条（SimpleInfoPanel 内嵌 SIMPLESTATUSBAR 三帧域）。
    HealthBar,
    /// 选择框（引擎选择圈域——39 名注册表外，帧域空）。
    Selection,
    /// 资源栏（ResourceBarFrame）。
    ResourceBar,
    /// 技能栏（命令卡=代码建帧域——39 名注册表外，帧域空）。
    SkillBar,
    /// 提示（ConsoleUI 控制台域）。
    Hint,
}

/// 单位面板帧域（E-0209⑤：`SimpleInfoPanel.fdf` 12 顶层 SIMPLEFRAME——
/// 五 Detail+七 Icon；序=注册表序）。
pub const UNIT_PANEL_FRAMES: &[&str] = &[
    "SimpleInfoPanelUnitDetail",
    "SimpleInfoPanelBuildingDetail",
    "SimpleInfoPanelCargoDetail",
    "SimpleInfoPanelItemDetail",
    "SimpleInfoPanelDestructableDetail",
    "SimpleInfoPanelIconDamage",
    "SimpleInfoPanelIconArmor",
    "SimpleInfoPanelIconRank",
    "SimpleInfoPanelIconFood",
    "SimpleInfoPanelIconGold",
    "SimpleInfoPanelIconHero",
    "SimpleInfoPanelIconAlly",
];

/// 血条帧域（E-0209⑤：深度1 SIMPLESTATUSBAR 三名——嵌套声明，无独立树）。
pub const HEALTH_BAR_FRAMES: &[&str] = &[
    "SimpleHeroLevelBar",
    "SimpleProgressIndicator",
    "SimpleBuildTimeIndicator",
];

/// 资源栏帧域（E-0209⑤：`ResourceBar.fdf` 顶层 SIMPLEFRAME，零子帧）。
pub const RESOURCE_BAR_FRAMES: &[&str] = &["ResourceBarFrame"];

/// 提示帧域（E-0209②⑤：ConsoleUI=CSimpleConsole，FDF 零子帧=内容全代码域）。
pub const HINT_FRAMES: &[&str] = &["ConsoleUI"];

/// 选择框帧域（空——选择圈=引擎 tokenizer 域，39 名注册表外；E-0235②）。
pub const SELECTION_FRAMES: &[&str] = &[];

/// 技能栏帧域（空——命令卡=代码建帧域，39 名注册表外）。
pub const SKILL_BAR_FRAMES: &[&str] = &[];

/// 单位面板数据源未证清单。
pub const UNIT_PANEL_PENDING: &[&str] = &[
    "面板切换（单位/建筑/物品/造物→哪一 Detail 帧）=CGameUI 消费面未证（E-0209 未决① 域）",
    "面板内容写方（名称/属性文本→帧槽映射）未取证",
    "选择→面板显隐时机未证",
];

/// 血条数据源未证清单。
pub const HEALTH_BAR_PENDING: &[&str] = &[
    "三个 SIMPLESTATUSBAR（HeroLevel/Progress/BuildTime）的数值绑定未证（simple 族逐类字段绑定域）",
    "单位运行期生命值无数据源（实体=静态审计对象；行为四项 Unsupported 在册）",
    "造物 life_percent（E-0229 增补十三 事实C-2）=本层唯一已证生命域数据——消费帧未证不写",
];

/// 选择框数据源未证清单。
pub const SELECTION_PENDING: &[&str] = &[
    "选择圈渲染体（CSelectionCircleTokenizer）零体证据（E-0235②）",
    "引擎选择状态映射（0x16/0x17 数组域 ArrayPrep 未逐句——E-0210 未决④）",
    "选择集=本地模型（world_state 边界 2：不上线不映射）",
];

/// 资源栏数据源未证清单（2026-11-17 E-0255 §3 消费刀改写：gold/lumber 值源
/// 与读数站写方已证；2026-12-06 HUD-W3 依 E-0255 增补（HUD-EV3）Q1 改判
/// 第②条：写站 FUN_6f0c1020 体已提取并落码 [`super::simple_render`]）。
pub const RESOURCE_BAR_PENDING: &[&str] = &[
    "cover[2]/[3] 刷新体未投（FUN_6f3b4960/6f3b3960，E-0255 §3 沿留④）",
    "格式化文案面（调用方预格式化域，如 DAT_6f964e34）内容未取证——写站体已证（E-0255 增补 Q1：格式串不解释、原样存储）并落码 simple_render::write_text（HUD-W3 消费）；文案仍归调用方域不产",
    "0x8026b..0x80270 六观察者键族注册侧体与逐键键义（沿留⑦）",
    "gold/lumber 读数站 ECX 桥（Ghidra 吞；「各 cover 持状态域句柄」=结构性推断已标注，沿留③）",
];

/// 技能栏数据源未证清单。
pub const SKILL_BAR_PENDING: &[&str] = &[
    "命令卡帧=代码建帧域（39 名注册表外，E-0193 增补事实A/D）",
    "命令/技能数据域未建模（world_events 命令面 Unsupported 在册）",
];

/// 提示数据源未证清单。
pub const HINT_PENDING: &[&str] = &[
    "控制台文本管线未实现（JASS 显示类 native 未支持；ConsoleUI FDF 零子帧）",
    "错误→提示映射（拒绝命令→文本）未证",
];

/// 元素契约（帧域+数据源未证清单；任务六面全量，序=任务口径序）。
pub const ELEMENT_CONTRACTS: &[ElementContract] = &[
    ElementContract {
        element: HudElement::UnitPanel,
        frames: UNIT_PANEL_FRAMES,
        pending: UNIT_PANEL_PENDING,
    },
    ElementContract {
        element: HudElement::HealthBar,
        frames: HEALTH_BAR_FRAMES,
        pending: HEALTH_BAR_PENDING,
    },
    ElementContract {
        element: HudElement::Selection,
        frames: SELECTION_FRAMES,
        pending: SELECTION_PENDING,
    },
    ElementContract {
        element: HudElement::ResourceBar,
        frames: RESOURCE_BAR_FRAMES,
        pending: RESOURCE_BAR_PENDING,
    },
    ElementContract {
        element: HudElement::SkillBar,
        frames: SKILL_BAR_FRAMES,
        pending: SKILL_BAR_PENDING,
    },
    ElementContract {
        element: HudElement::Hint,
        frames: HINT_FRAMES,
        pending: HINT_PENDING,
    },
];

/// 一条元素契约（[`ELEMENT_CONTRACTS`] 行形）。
#[derive(Debug, Clone, Copy)]
pub struct ElementContract {
    /// 元素。
    pub element: HudElement,
    /// 39 名域内帧名（空=代码建帧/引擎域无 FDF 帧；E-0209⑤）。
    pub frames: &'static [&'static str],
    /// 数据源未证清单（逐条注明证据洞——未证数值不产不进 DrawList）。
    pub pending: &'static [&'static str],
}

// ─────────────────────────
// 世界数据态（真实数据面）
// ─────────────────────────

/// 被选实体数据面（静态身份投影；零行为——doo 实体=审计对象非可操作单位，
/// 脚本单位=已证身份/owner/位置/朝向四域读面）。
#[derive(Debug, Clone, PartialEq)]
pub struct SelectedEntityFace {
    /// 实体 ID（与快照 selection 元素一一对应）。
    pub entity: EntityId,
    /// 对象 id（fourCC；doo 路径=记录 type_id，脚本路径=UnitRecord 类型 id）。
    pub obj_id: [u8; 4],
    /// doo 来源放置面（非 doo 来源〔对象表/脚本路径〕=None）。
    pub placement: Option<PlacementFace>,
    /// 脚本单位面（E-0253 U-D3：被选成员命中快照 `script_units` 活性集时
    /// 的四域读面〔身份/owner/位置/朝向+句柄〕；doo/对象表来源=None）。
    pub unit: Option<ScriptUnitFace>,
    /// 同一帧已记录的生命和法力。
    pub vitals: Option<UnitVitals>,
    /// 对象数据字段面（SELINFO-PORTRAIT-W：快照 `selected_obj_fields` 按
    /// obj_id 命中；库/串表未供给或对象不可解析=None 如实）。
    pub obj: Option<crate::objinfo::UnitObjFields>,
    /// 运行期属性面（SELINFO-PORTRAIT-W：快照 `selected_unit_attrs` 按
    /// 单位句柄命中；车道/记录缺席=None）。
    pub attrs: Option<crate::world_state::UnitRuntimeFace>,
}

/// doo 放置面（E-0229 增补十三 事实E-2 七浮点定名+事实C-2 行区生命值）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlacementFace {
    /// 族带命中（`Destructable`/`Doodad`；地图对象档自定义类型=None）。
    pub family: Option<DooFamily>,
    /// doo 记录序下标。
    pub record_index: usize,
    /// 放置坐标 x（世界单位）。
    pub x: f32,
    /// 放置坐标 y。
    pub y: f32,
    /// 高度 z。
    pub z: f32,
    /// 旋转角。
    pub rotation: f32,
    /// 缩放三轴。
    pub scale: [f32; 3],
    /// 生命值百分比 [0,100]（造物域）；0xff=无生命域哨兵（装饰）→None。
    pub life_percent: Option<u8>,
}

/// 世界数据态（一次 `apply_world` 的落账面；=HUD 世界域单一数据源）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HudWorldData {
    /// 被选实体面（序=快照 selection 序；单位面板/血条/选择框共用数据面）。
    pub selection: Box<[SelectedEntityFace]>,
    /// 快照选择集中不可解析的实体 id（实体仓缺席/未装配——结构化承载不
    /// panic；快照来源=SelectionModel 时恒空〔存在性门〕，防御面）。
    pub unresolved_selection: Box<[EntityId]>,
    /// 时钟/状态面读数（[`WorldStateSnapshot::clock`] 直投影）。
    pub clock: WorldClockFace,
}

/// 时钟/状态面读数（world_state `ClockSnapshot` 的 HUD 消费投影；两域并列
/// 不互写口径同源）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WorldClockFace {
    /// slot 0 记录 GAME_STATE（=env+0x278）。
    pub game_state: i32,
    /// [env+0x1c70] 游戏毫秒。
    pub game_ms: i32,
    /// 暂停旗标层 [env+0x22bc]。
    pub paused_flag_22bc: i32,
    /// 会话暂停镜像（命令对发射面）。
    pub session_paused: bool,
    /// 速度分子/分母 [env+0x22b4]/[0x22b8]。
    pub speed_num: i32,
    pub speed_den: i32,
    /// 本机槽/在局模式 [env+0x610]。
    pub local_slot_0610: i32,
}

impl HudWorldData {
    /// 血条数据入口：选择集内造物生命域（唯一已证生命域数据——
    /// [`HEALTH_BAR_PENDING`] ③：消费帧未证不写，本入口只透出）。
    pub fn health_bar_faces(&self) -> impl Iterator<Item = (&SelectedEntityFace, u8)> {
        self.selection.iter().filter_map(|f| {
            f.placement
                .as_ref()
                .and_then(|p| p.life_percent)
                .map(|life| (f, life))
        })
    }

    /// 选择集 id 面（选择框数据入口；圈渲染 Pending=帧域空）。含不可解析
    /// 员（选择集成员资格=快照 selection 全集——差分与数据面同口径）。
    pub fn selection_ids(&self) -> Vec<EntityId> {
        self.selection
            .iter()
            .map(|f| f.entity)
            .chain(self.unresolved_selection.iter().copied())
            .collect()
    }

    fn selection_keys(&self) -> Vec<(EntityId, Option<i32>, bool)> {
        self.selection
            .iter()
            .map(|face| (face.entity, face.unit.map(|unit| unit.handle), true))
            .chain(
                self.unresolved_selection
                    .iter()
                    .map(|&id| (id, None, false)),
            )
            .collect()
    }

    /// 被选脚本单位面（E-0253 U-D3：单位面板/血条消费入口——内容写方未证
    /// 不写帧，本入口只透出四域读面）。
    pub fn selected_unit_faces(&self) -> impl Iterator<Item = &ScriptUnitFace> {
        self.selection.iter().filter_map(|f| f.unit.as_ref())
    }
}

// ─────────────────────────
// 增量差分
// ─────────────────────────

/// HUD 增量更新差分（`apply_world` 的可观察面；逐字段记录旧→新）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HudDelta {
    /// 相位转移（旧,新）。
    pub phase: Option<(Phase, Phase)>,
    /// 屏枚举投影转移。
    pub screen_enum: Option<(u32, u32)>,
    /// 会话暂停镜像翻转。
    pub paused: Option<(bool, bool)>,
    /// 暂停旗标层 [env+0x22bc] 翻转（与命令对镜像两层并列不互写口径同源）。
    pub paused_flag_22bc: Option<(i32, i32)>,
    /// 退出态置位（false→true；离场链每会话一次）。
    pub exited: Option<bool>,
    /// 游戏毫秒推进（旧,新）。
    pub game_ms: Option<(i32, i32)>,
    /// GAME_STATE 转移。
    pub game_state: Option<(i32, i32)>,
    /// 新入选择集的实体。
    pub selection_added: Box<[EntityId]>,
    /// 离开选择集的实体。
    pub selection_removed: Box<[EntityId]>,
    /// 选择未变但生命或法力发生变化的单位。
    pub selected_vitals_changed: Box<[EntityId]>,
    /// 选择集清空（旧非空→新空）。
    pub selection_cleared: bool,
    /// 首次施加（bind 后第一次 `apply_world`——全量首账标记）。
    pub first_apply: bool,
}

impl HudDelta {
    /// 空差分（同数据重施加——幂等性的可观察面）。
    pub fn is_empty(&self) -> bool {
        self.phase.is_none()
            && self.screen_enum.is_none()
            && self.paused.is_none()
            && self.paused_flag_22bc.is_none()
            && self.exited.is_none()
            && self.game_ms.is_none()
            && self.game_state.is_none()
            && self.selection_added.is_empty()
            && self.selection_removed.is_empty()
            && self.selected_vitals_changed.is_empty()
            && !self.selection_cleared
            && !self.first_apply
    }
}

/// 世界数据投影（纯函数）：快照选择集 → 实体面。解析序（确定性单一通道，
/// 跨仓 EntityId 数值撞号〔两仓各自从 0 分配=另立面并立事实〕的消解序）：
/// 1. [`EntitySnapshot`] doo 前置仓（`entities=None` 未装配=跳过）；
/// 2. miss 后查快照 `script_units` 活性集（脚本单位四域读面——
///    [`ScriptUnitFace`]，单一源=快照内投影〔`TickExecCore` 活记录现算〕）；
/// 3. 双缺=入 `unresolved_selection`（结构化缺席，不猜）。
///
/// 明确来自脚本选表时只查脚本单位。宿主的旧数值 ID 入口沿用以上解析顺序。
/// 单位面板和血条内容仍由后续界面层消费，本函数只投影数据。
pub fn world_data(
    snapshot: &WorldStateSnapshot,
    entities: Option<&EntitySnapshot>,
) -> HudWorldData {
    let mut selection = Vec::with_capacity(snapshot.selection.len());
    let mut unresolved = Vec::new();
    // 对象字段面查取缓存（同 id 只取一次；BTreeMap 查找幂等）。
    let mut obj_cache: std::collections::BTreeMap<i32, Option<crate::objinfo::UnitObjFields>> =
        std::collections::BTreeMap::new();
    for &id in &snapshot.selection {
        let placed = if snapshot.selection_from_script {
            None
        } else {
            entities.and_then(|e| e.instance(id))
        };
        if let Some(inst) = placed {
            let obj_id = inst.obj_id;
            selection.push(SelectedEntityFace {
                entity: id,
                obj_id,
                placement: placement_face(&inst.source),
                unit: None,
                vitals: None,
                obj: obj_fields_for(&mut obj_cache, snapshot, obj_id),
                attrs: None,
            });
            continue;
        }
        if let Some(face) = snapshot.script_units.units.iter().find(|u| u.entity == id) {
            selection.push(SelectedEntityFace {
                entity: id,
                obj_id: face.obj_id,
                placement: None,
                unit: Some(*face),
                vitals: snapshot.selected_unit_vitals.get(&face.handle).copied(),
                obj: obj_fields_for(&mut obj_cache, snapshot, face.obj_id),
                attrs: snapshot.selected_unit_attrs.get(&face.handle).cloned(),
            });
            continue;
        }
        unresolved.push(id);
    }
    HudWorldData {
        selection: selection.into_boxed_slice(),
        unresolved_selection: unresolved.into_boxed_slice(),
        clock: WorldClockFace {
            game_state: snapshot.clock.game_state,
            game_ms: snapshot.clock.game_ms,
            paused_flag_22bc: snapshot.clock.paused_flag_22bc,
            session_paused: snapshot.clock.session_paused,
            speed_num: snapshot.clock.speed_num,
            speed_den: snapshot.clock.speed_den,
            local_slot_0610: snapshot.clock.local_slot_0610,
        },
    }
}

/// 对象字段面查取（快照 `selected_obj_fields` 按 fourCC 大端键命中；
/// cache 只去重查表调用）。缺席=None 如实。
fn obj_fields_for(
    cache: &mut std::collections::BTreeMap<i32, Option<crate::objinfo::UnitObjFields>>,
    snapshot: &WorldStateSnapshot,
    obj_id: [u8; 4],
) -> Option<crate::objinfo::UnitObjFields> {
    let key = i32::from_be_bytes(obj_id);
    let slot = cache
        .entry(key)
        .or_insert_with(|| snapshot.selected_obj_fields.get(&key).cloned());
    slot.clone()
}

/// doo 来源放置面提取（非 doo 来源=None）。
fn placement_face(source: &EntitySource) -> Option<PlacementFace> {
    let EntitySource::Doo {
        definition,
        record_index,
        fields,
    } = source
    else {
        return None;
    };
    let family = match definition {
        crate::world_entities::DooDefinitionRef::FamilyBand(f) => Some(*f),
        crate::world_entities::DooDefinitionRef::MapObject { .. } => None,
    };
    Some(PlacementFace {
        family,
        record_index: *record_index,
        x: fields.placement.x,
        y: fields.placement.y,
        z: fields.placement.z,
        rotation: fields.placement.rotation,
        scale: [
            fields.placement.scale_x,
            fields.placement.scale_y,
            fields.placement.scale_z,
        ],
        // 0xff=无生命域哨兵（装饰）→None；造物域 [0,100] 原值透出
        // （E-0229 增补十三 事实C-2）。
        life_percent: match fields.row.life_percent {
            0xff => None,
            v => Some(v),
        },
    })
}

/// 增量差分（纯函数）。
///
/// 两基线分立：`prev_snapshot`（会话域字段基线——HudRuntime bind 期即在
/// 身，恒 Some）与 `prev_world`（世界域字段基线——首次施加前 None）。
/// `prev_world=None` ⇒ `first_apply` 置位且时钟/选择集字段免差分（无前账
/// 可比，全量首账）；会话域字段仍按快照基线差分（bind→首施加间相位已变
/// 即如实报）。
pub fn diff_world(
    prev_snapshot: Option<&HudSnapshot>,
    prev_world: Option<&HudWorldData>,
    new_snapshot: &HudSnapshot,
    new: &HudWorldData,
) -> HudDelta {
    let mut d = HudDelta::default();
    if let Some(old_snap) = prev_snapshot {
        if old_snap.phase != new_snapshot.phase {
            d.phase = Some((old_snap.phase, new_snapshot.phase));
        }
        if old_snap.screen_enum != new_snapshot.screen_enum {
            d.screen_enum = Some((old_snap.screen_enum, new_snapshot.screen_enum));
        }
        if old_snap.paused != new_snapshot.paused {
            d.paused = Some((old_snap.paused, new_snapshot.paused));
        }
        if !old_snap.exited && new_snapshot.exited {
            d.exited = Some(true);
        }
    }
    match prev_world {
        None => d.first_apply = true,
        Some(old) => {
            if old.clock.paused_flag_22bc != new.clock.paused_flag_22bc {
                d.paused_flag_22bc = Some((old.clock.paused_flag_22bc, new.clock.paused_flag_22bc));
            }
            if old.clock.game_ms != new.clock.game_ms {
                d.game_ms = Some((old.clock.game_ms, new.clock.game_ms));
            }
            if old.clock.game_state != new.clock.game_state {
                d.game_state = Some((old.clock.game_state, new.clock.game_state));
            }
            let old_ids = old.selection_keys();
            let new_ids = new.selection_keys();
            d.selected_vitals_changed = new
                .selection
                .iter()
                .filter_map(|face| {
                    let unit = face.unit?;
                    let prior = old.selection.iter().find(|prior| {
                        prior.entity == face.entity
                            && prior
                                .unit
                                .is_some_and(|previous| previous.handle == unit.handle)
                    })?;
                    (prior.vitals != face.vitals).then_some(face.entity)
                })
                .collect();
            if old_ids != new_ids {
                d.selection_added = new_ids
                    .iter()
                    .filter(|id| !old_ids.contains(id))
                    .map(|entry| entry.0)
                    .collect();
                d.selection_removed = old_ids
                    .iter()
                    .filter(|id| !new_ids.contains(id))
                    .map(|entry| entry.0)
                    .collect();
                d.selection_cleared = !old_ids.is_empty() && new_ids.is_empty();
            }
        }
    }
    d
}
