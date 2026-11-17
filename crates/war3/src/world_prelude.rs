//! 对局前置快照（世界初始化前的静态审计面；2026-11-15 前置链刀，纯消费；
//! 2026-11-16 实体状态层第一轮：[`EntitySnapshot::state_layer`] 消费桥——
//! 实例接入+异常台账四类归一+[`EntityStateLayer`] 装配）。
//!
//! 任务口径：把既有地图数据（[`crate::mapload`]）、对象数据（[`crate::objdata`]/
//! [`crate::objdb`]/[`crate::game_session::GameSession::object_data`]）与世界入口
//! （[`crate::world_entry`]）接成**可审计的本地对局前置链**——装载产物 →
//! 地图快照+实体快照 → （镜头初值+地图尺寸来源）→ `begin_world` 前一并列档。
//!
//! 证据（全部在库，零新取证）：
//! - E-0212（装载序/war3map 格式面；w3e 宽高=引擎存 w−1/h−1 → ctx+0xb4/0xb8，
//!   [`crate::mapload::w3e_engine`] FN_TILE_READER）；
//! - E-0213（面① 默认镜头表 FUN_6f341350 常量 [`crate::camstate::default_camera`]；
//!   镜头管理器=CGameUI+0x254 域）；
//! - E-0229（勘误三/消费注记五·六/增补十三：doo 放置面=war3map.doo 造物/装饰
//!   族〔单位/物品放置面=war3mapUnits.doo，读路径未证=未决14/15 不入快照〕；
//!   对象数据七槽=描述符表扩展名单一源；实体两段门=[`crate::entity_store`]）；
//! - E-0231（事实A 段 12 镜头复位=[`crate::worldstart`] `camera_clear_pan`
//!   〔FUN_6f34da20，[mgr+0x2c]=0〕；刀5 world_entry 接缝面）。
//!
//! # 边界（勿越）
//!
//! 1. **零行为**：本快照是只读审计面——不实现任何单位行为（移动/寻路/战斗/
//!    AI=world_events Unsupported 在册），不入 TickRuntime，不推进相位机。
//! 2. **实体快照≠可操作单位**（任务红线）：[`EntitySnapshot`] 物化的是放置记录
//!    的静态实例（具名字段承载=E-0229 增补十三 事实E-2；剩余语义空洞=
//!    PLACEMENT_PENDING_FIELDS）；
//!    [`EntitySnapshot::is_operational_units`] **恒 false**，行为四项经
//!    [`BehaviorAudit`]（world_events 单一源切片）随快照透出。
//! 3. **镜头初值=来源审计**：只锚默认表常量与复位事实（pan 清零）；初值档位
//!    （*(mgr+0x20) 运行值）与起始位置源（'sloc' 起点位在 war3mapUnits.doo——
//!    读路径未证）=未决清单承载，不猜数值。
//! 4. **地图尺寸单一源=w3e**（w3i 无尺寸域证据；缺 w3e 策略面=快照 None）。

use crate::camstate;
use crate::entity_store::{
    DooFamilyBands, EntityAnomaly, EntityStateLayer, EntityStore, PlacementDomains,
};
use crate::game_session::{DooOutcome, GameSession, LoadOrigin};
use crate::mapload::DooHeader;
use crate::objdb::UnitObjDb;
use crate::world_entities::{EntityId, EntityInstance, PLACEMENT_PENDING_FIELDS};
use crate::world_events::{self, ConsumerStatus};

/// 对局前置快照（五面：地图/尺寸/镜头/实体/输入链在档审计）。
#[derive(Debug, Clone)]
pub struct WorldPrelude {
    /// 地图快照（w3i/HM3W/玩家/tileset 摘要）。
    pub map: MapSnapshot,
    /// 地图尺寸快照（w3e 单一源；w3e 缺档=None——策略面，见边界 4）。
    pub size: Option<MapSizeSnapshot>,
    /// 镜头初值审计（默认表常量+复位事实；来源注记见类型档）。
    pub camera: CameraInitialAudit,
    /// 实体快照（war3map.doo 放置记录→静态实例；非可操作单位）。
    pub entities: EntitySnapshot,
    /// 行为面登记（world_events 单一源切片；快照期间四项恒 Unsupported）。
    pub behavior: BehaviorAudit,
    /// 输入链在档审计（w3e/j/对象七槽/doo 盘点）。
    pub inputs: InputChainAudit,
}

/// 地图快照（装载段产物摘要；全部字段=已锚定解析面）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapSnapshot {
    /// HM3W 容器名（lossy 文本；六图锚）。
    pub map_name: String,
    /// w3i 版本（版本门 ≤25 已过）。
    pub w3i_version: u32,
    /// w3i 段玩家项数。
    pub player_count: usize,
    /// w3i 段声明计数（EOF 软缺省截断时与 items 数可能不一致，如实双透出）。
    pub player_count_declared: Option<u32>,
    /// tileset 字母（w3e @8 1B；w3e 缺档=None）。
    pub tileset_letter: Option<u8>,
    /// 显式 tileset 装载旗（w3e @9 u32；0=字母路径）。
    pub tileset_flag: Option<u32>,
    /// war3map.j 在档（产品必需门；DotA 重保护图缺档形态在档 E-0228 事实⑤）。
    pub has_script: bool,
    /// 装载来源（-loadfile / 菜单 Play）。
    pub origin: LoadOrigin,
}

/// 地图尺寸快照（**w3e 单一源**；引擎存储口径=ctx+0xb4/0xb8 存 w−1/h−1——
/// [`crate::mapload::w3e_engine`] FN_TILE_READER，tile 读体宽高消费）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapSizeSnapshot {
    /// w3e 版本（引擎门 [3,11]；六图恒 11）。
    pub w3e_version: u32,
    /// 宽（w3e 头 raw=w×h tile 数的 w；非引擎存储口径）。
    pub width: u32,
    /// 高（同上）。
    pub height: u32,
}

impl MapSizeSnapshot {
    /// 引擎存储口径（ctx+0xb4/0xb8=w−1/h−1；下溢钳 0=头部 raw 0 值的防御面，
    /// 良构语料不触发）。
    pub fn engine_dims(&self) -> (u32, u32) {
        (self.width.saturating_sub(1), self.height.saturating_sub(1))
    }

    /// tile 数（w×h；v≥11 尺寸等式 tiles_offset+7×w×h==consumed 的同式口径）。
    pub fn tile_count(&self) -> u64 {
        self.width as u64 * self.height as u64
    }
}

/// 镜头初值未决清单（来源审计面；不猜数值）。
pub const CAMERA_PENDING: &[&str] = &[
    "初值档位：默认目标距离档选择=*(mgr+0x20) 档位+*(mgr+0x24)*6 选档（E-0213 \
     FUN_6f341350）——运行值未证，快照只锚四档表不锚单值",
    "起始位置源：war3mapUnits.doo 'sloc' 起点位记录（E-0229 增补十三 G-2）——\
     kind2 读路径未证（未决14/15），起始镜头位置不入快照",
    "SetCameraBounds 边界施加=地图脚本侧（JASS native FUN_6f1f4090；wts/j \
     消费未接），四角域=引擎运行期值不在静态面",
];

/// 镜头初值审计（默认表常量 [`camstate::default_camera`] 单一源引用——零复制；
/// 世界启动编排段 12 镜头复位=[`crate::worldstart`] `camera_clear_pan`，
/// FUN_6f34da20 [mgr+0x2c]=0，E-0231 事实A）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraInitialAudit {
    /// 默认目标距离四档表（camstate 单一源引用）。
    pub target_distance_steps: &'static [f32; 4],
    /// 默认 AoA（恒 90.0）。
    pub aoa: f32,
    /// 默认 FOV（5000.0f）。
    pub fov: f32,
    /// FOV 位形（IEEE754 单精度 0x459c4000）。
    pub fov_bits: u32,
    /// 世界启动编排（FUN_6f1c5bb0 段 12 终段编排）含镜头平移清零——恒真
    /// （编排体静态序，[`crate::worldstart::finalize_start`] 单一源）。
    pub pan_cleared_at_world_start: bool,
    /// 未决清单（=[`CAMERA_PENDING`]）。
    pub pending: &'static [&'static str],
}

/// 实体快照（war3map.doo 放置记录→静态实例；**非可操作单位**，见边界 2）。
#[derive(Debug, Clone)]
pub struct EntitySnapshot {
    /// 实体仓（静态审计对象；查询面=[`EntityStore`] 既有接口）。
    pub store: EntityStore,
    /// doo 头快照（缺档/解析失败=None）。
    pub doo_header: Option<DooHeader>,
    /// 两段门通过（成功实例化）计数。
    pub placed: usize,
    /// 定义门拒绝清单（来源门〔下标越界〕在装配迭代下不触发，防御性保留枚举）。
    pub rejected: Box<[PlacementReject]>,
    /// 放置面未决字段清单（=[`PLACEMENT_PENDING_FIELDS`] 单一源引用）。
    pub placement_pending_fields: &'static [&'static str; 5],
    /// doo 档结局（缺档/损坏/装载三态；结构化保留）。
    pub doo_outcome_kind: DooOutcomeKind,
}

/// doo 档结局种类（[`DooOutcome`] 的审计投影）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DooOutcomeKind {
    Absent,
    Loaded,
    ParseFailed,
}

/// 放置拒绝种类（两段门分流的结构化承载——异常台账分类单一源；
/// 2026-11-16 实体状态层第一轮）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlacementRejectKind {
    /// 缺失定义（定义门：族带∪对象档全缺）。
    MissingDefinition,
    /// 缺失放置（来源门：下标越界——装配迭代下不触发，防御面；
    /// `count`=记录区计数，[`crate::world_entities::PlacementError::
    /// NoPlacementRecord`] 原值透传）。
    MissingPlacement { count: usize },
}

/// 放置实例化拒绝（定义门结构化失败面；审计记录）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacementReject {
    /// doo 记录序下标。
    pub index: usize,
    /// 记录 type_id。
    pub type_id: [u8; 4],
    /// 两段门分流（结构化；[`EntityAnomaly`] 分类单一源）。
    pub kind: PlacementRejectKind,
    /// 失败原因短述（[`crate::world_entities::PlacementError::reason`] 单一源）。
    pub reason: &'static str,
}

impl PlacementReject {
    /// 按 [`crate::world_entities::PlacementError`] 分流（装配面单一源；
    /// `NoPlacementRecord`=缺失放置、`UnknownObject`=缺失定义——结构化
    /// 原值透传，零字符串分类）。
    fn from_error(
        index: usize,
        type_id: [u8; 4],
        e: &crate::world_entities::PlacementError,
    ) -> Self {
        let kind = match e {
            crate::world_entities::PlacementError::NoPlacementRecord { count, .. } => {
                PlacementRejectKind::MissingPlacement { count: *count }
            }
            crate::world_entities::PlacementError::UnknownObject { .. } => {
                PlacementRejectKind::MissingDefinition
            }
        };
        PlacementReject {
            index,
            type_id,
            kind,
            reason: e.reason(),
        }
    }
}

impl EntitySnapshot {
    /// 实体快照是否为可操作单位——**恒 false**（任务红线：放置快照=静态审计
    /// 对象；单位移动/寻路/战斗伤害/AI=[`BehaviorAudit`] Unsupported 在册，
    /// 实体永不入 tick——[`crate::world_entry`] 边界 2 同源）。
    pub fn is_operational_units(&self) -> bool {
        false
    }

    /// 实例接入面：ID 直查（透传 [`EntityStore::entity`]；快照→实例单一通道）。
    pub fn instance(&self, id: EntityId) -> Option<&EntityInstance> {
        self.store.entity(id)
    }

    /// 实例接入面：全量迭代（透传 [`EntityStore::entities`]，登记序）。
    pub fn instances(&self) -> impl Iterator<Item = &EntityInstance> {
        self.store.entities()
    }

    /// 实体状态层装配（WorldPrelude→GameTick 消费桥；2026-11-16 第一轮）。
    ///
    /// 逐实例预铺 [`EntityStateSnapshot`]（审计=Materialized 戳）+异常台账
    /// 四类归一：
    /// - [`PlacementReject::kind`]=缺失定义/缺失放置逐条映射；
    /// - `doo_outcome_kind==ParseFailed`→[`EntityAnomaly::IllegalRecord`]
    ///   （档级；记录级粒度沿留）；
    /// - 重复 ID 扫描：doo 来源实例按记录位分组，同位多次物化（仓侧既有
    ///   合法面=模板共享复用）→[`EntityAnomaly::DuplicateId`] 只记不拒。
    ///
    /// 静态仓在装配后不可变——克隆零漂移；状态层 tick 侧只动审计四字段
    /// （见 [`EntityStateLayer`] 边界）。
    pub fn state_layer(&self) -> EntityStateLayer {
        let mut anomalies: Vec<EntityAnomaly> = self
            .rejected
            .iter()
            .map(|r| match r.kind {
                PlacementRejectKind::MissingDefinition => EntityAnomaly::MissingDefinition {
                    index: r.index,
                    id: r.type_id,
                },
                PlacementRejectKind::MissingPlacement { count } => {
                    EntityAnomaly::MissingPlacement {
                        index: r.index,
                        count,
                    }
                }
            })
            .collect();
        if matches!(self.doo_outcome_kind, DooOutcomeKind::ParseFailed) {
            anomalies.push(EntityAnomaly::IllegalRecord {
                detail: "war3map.doo 解析失败（档级）",
            });
        }
        // 重复 ID 扫描：doo 来源实例按记录位分组（登记序稳定——HashMap 仅
        // 分组载体，输出按首现序）。
        let mut seen_order: Vec<usize> = Vec::new();
        let mut groups: std::collections::HashMap<usize, Vec<EntityId>> =
            std::collections::HashMap::new();
        for inst in self.store.entities() {
            if let crate::world_entities::EntitySource::Doo { record_index, .. } = &inst.source {
                let g = groups.entry(*record_index).or_insert_with(|| {
                    seen_order.push(*record_index);
                    Vec::new()
                });
                g.push(inst.entity_id);
            }
        }
        for index in seen_order {
            let ids = &groups[&index];
            if ids.len() > 1 {
                anomalies.push(EntityAnomaly::DuplicateId {
                    record_index: index,
                    instances: ids.clone().into_boxed_slice(),
                });
            }
        }
        EntityStateLayer::from_parts(self.store.clone(), anomalies)
    }
}

/// 行为面四项登记（world_events 单一源切片——GAME_TICK 消费方登记档中单位
/// 行为四项的当前状态；快照期间恒 Unsupported）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BehaviorAudit {
    pub movement: ConsumerStatus,
    pub pathing: ConsumerStatus,
    pub combat: ConsumerStatus,
    pub ai: ConsumerStatus,
}

impl BehaviorAudit {
    /// 四项全 Unsupported（快照纪律成立面；任一翻态即回归红）。
    pub fn all_unsupported(&self) -> bool {
        matches!(
            (self.movement, self.pathing, self.combat, self.ai),
            (
                ConsumerStatus::Unsupported,
                ConsumerStatus::Unsupported,
                ConsumerStatus::Unsupported,
                ConsumerStatus::Unsupported
            )
        )
    }
}

/// 输入链在档审计（装载段产物盘点；w3u/w3t/w3b/w3h/w3q/w3d/w3a 七槽+doo）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputChainAudit {
    /// war3map.w3e 在档（引擎读体 FUN_6f72ee70；策略缺档时地图尺寸快照随之为
    /// None——本位如实记 false）。
    pub w3e: bool,
    /// war3map.j 在档（产品必需门）。
    pub script: bool,
    /// 对象数据七槽（表序=[`crate::objdata::DESCRIPTOR_RECORDS`]）。
    pub object_slots: Box<[ObjectSlotAudit]>,
    /// war3map.doo 放置记录档。
    pub doo: DooOutcomeKind,
}

/// 对象档槽位审计。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectSlotAudit {
    /// 扩展名（含点；描述符表单一源）。
    pub ext: &'static str,
    /// 槽位结局。
    pub state: ObjectSlotState,
}

/// 对象档槽位结局（原版/修改双表计数=装载产物钉值审计面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectSlotState {
    /// 缺档（静默跳过=事实A12）。
    Absent,
    /// 已装载（双表记录数）。
    Loaded { original: usize, custom: usize },
    /// 在档损坏（结构化错误保留）。
    ParseFailed,
}

/// 装配对局前置快照（世界初始化前的静态审计面；纯读——不触碰会话状态、
/// 不推进任何相位机）。库侧输入（`db`/`families`）由调用方供给：标准带与
/// 生效链依赖安装根语料（[`crate::objdb::EffectChain`]），链本体不持有环境。
pub fn assemble(session: &GameSession, db: &UnitObjDb, families: &DooFamilyBands) -> WorldPrelude {
    let map = MapSnapshot {
        map_name: String::from_utf8_lossy(&session.metadata().container_name).into_owned(),
        w3i_version: session.metadata().w3i_version,
        player_count: session.players().len(),
        player_count_declared: session.player_count_declared(),
        tileset_letter: session.terrain().map(|t| t.tileset_letter),
        tileset_flag: session.terrain().map(|t| t.tileset_flag),
        has_script: session.script().is_some(),
        origin: session.origin(),
    };
    let size = session.terrain().map(|t| MapSizeSnapshot {
        w3e_version: t.version,
        width: t.width,
        height: t.height,
    });
    let camera = CameraInitialAudit {
        target_distance_steps: &camstate::default_camera::TARGET_DISTANCE_STEPS,
        aoa: camstate::default_camera::AOA,
        fov: camstate::default_camera::FOV,
        fov_bits: camstate::default_camera::FOV_BITS,
        pan_cleared_at_world_start: true,
        pending: CAMERA_PENDING,
    };
    let entities = assemble_entities(session, db, families);
    let inputs = InputChainAudit {
        w3e: session.terrain().is_some(),
        script: session.script().is_some(),
        object_slots: session
            .object_data()
            .slots
            .iter()
            .map(|slot| ObjectSlotAudit {
                ext: slot.ext,
                state: match &slot.outcome {
                    crate::game_session::ObjectDataOutcome::Absent => ObjectSlotState::Absent,
                    crate::game_session::ObjectDataOutcome::Loaded { file, .. } => {
                        ObjectSlotState::Loaded {
                            original: file.original.len(),
                            custom: file.custom.len(),
                        }
                    }
                    crate::game_session::ObjectDataOutcome::ParseFailed(_) => {
                        ObjectSlotState::ParseFailed
                    }
                },
            })
            .collect(),
        doo: match session.doo() {
            DooOutcome::Absent => DooOutcomeKind::Absent,
            DooOutcome::Loaded(_) => DooOutcomeKind::Loaded,
            DooOutcome::ParseFailed(_) => DooOutcomeKind::ParseFailed,
        },
    };
    WorldPrelude {
        map,
        size,
        camera,
        entities,
        behavior: behavior_audit(),
        inputs,
    }
}

/// 实体快照装配：doo 全量记录过两段门（来源门=记录区下标；定义门=族带∪
/// .w3b/.w3d 地图对象档——[`crate::entity_store::EntityStore::instantiate_placement`]
/// 单一源）；拒绝面逐条落档（语料锚：BootyBay 六图族带普查 2011 条全过、
/// DotA 266 条 D 族经 w3d 修改表命中——E-0229 消费注记六）。
fn assemble_entities(
    session: &GameSession,
    db: &UnitObjDb,
    families: &DooFamilyBands,
) -> EntitySnapshot {
    let obj = session.object_data();
    let domains = PlacementDomains {
        db,
        families,
        w3b: obj.loaded(".w3b"),
        w3d: obj.loaded(".w3d"),
    };
    let (doo_header, kind) = match session.doo() {
        DooOutcome::Loaded(f) => (Some(f.header), DooOutcomeKind::Loaded),
        DooOutcome::ParseFailed(_) => (None, DooOutcomeKind::ParseFailed),
        DooOutcome::Absent => (None, DooOutcomeKind::Absent),
    };
    let mut store = EntityStore::new();
    let mut rejected = Vec::new();
    if let Some(f) = session.doo().loaded() {
        for index in 0..f.records.len() {
            let type_id = f.records[index].type_id;
            match store.instantiate_placement(&domains, f, index) {
                Ok(_) => {}
                Err(e) => rejected.push(PlacementReject::from_error(index, type_id, &e)),
            }
        }
    }
    let placed = store.len();
    EntitySnapshot {
        store,
        doo_header,
        placed,
        rejected: rejected.into_boxed_slice(),
        placement_pending_fields: &PLACEMENT_PENDING_FIELDS,
        doo_outcome_kind: kind,
    }
}

/// 行为面登记切片（world_events 单一源；装配方与审计测试共用）。
pub fn behavior_audit() -> BehaviorAudit {
    let status = |name: &str| {
        world_events::consumers_for(crate::worldclock::key::GAME_TICK)
            .iter()
            .find(|e| e.name == name)
            .map(|e| e.status)
            .unwrap_or(ConsumerStatus::Unsupported)
    };
    BehaviorAudit {
        movement: status("unit-movement"),
        pathing: status("pathing"),
        combat: status("combat-damage"),
        ai: status("ai"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_pending_covers_position_and_tier_sources() {
        let joined = CAMERA_PENDING.join("\n");
        assert!(joined.contains("档位"), "初值档位（*(mgr+0x20) 运行值）");
        assert!(joined.contains("sloc"), "起始位置源（units.doo 未证）");
        assert!(joined.contains("SetCameraBounds"), "边界施加=脚本侧");
    }

    #[test]
    fn behavior_audit_reflects_registry_statuses() {
        let b = behavior_audit();
        // E-0250 消费刀（2026-11-17）：unit-movement/pathing 升 Pending（证据面
        // 在档+执行模型在册〔world_runtime::unit_orders/pathing 查询面〕，终边
        // 未全闭）；combat/ai 仍 Unsupported。
        assert_eq!(b.movement, ConsumerStatus::Pending);
        assert_eq!(b.pathing, ConsumerStatus::Pending);
        assert_eq!(b.combat, ConsumerStatus::Unsupported);
        assert_eq!(b.ai, ConsumerStatus::Unsupported);
        assert!(!b.all_unsupported(), "升级后四项全集不再恒 Unsupported");
    }
}
