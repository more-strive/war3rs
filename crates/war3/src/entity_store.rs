//! 实体仓与查询接口（E-0229 增补十二 消费·世界实体刀；GameTick 前置稳定面；
//! 2026-11-14 实体实例化窗：增 doo 放置路径；2026-11-16 实体状态层第一轮：
//! [`EntityStateLayer`]——WorldPrelude→GameTick 消费桥；第二轮：
//! [`EntityStateLayer::observe_engine_flat_id`] 引擎平铺 id 观察位——
//! E-0231 z2 族4 通知域消费）。
//!
//! 消费链两路：
//! - **对象数据表路径**：`UnitObjDb::effective_field`（有效定义）×地图对象双表
//!   （来源门 [`crate::objdb::UnitObjDb::map_record`]）→
//!   [`EntityStore::instantiate`] 物化。两段门序：
//!   1. **来源门**：对象必须在地图 war3map.w3u 双表有记录（原版表 +0 键/修改表
//!      +4 键——事实X-1）→ 否则 [`InstantiateError::NoMapSource`]；
//!   2. **定义门**：对象/其基在标准五带可解析（在库门
//!      [`crate::objdb::UnitObjDb::library_gate`]）→ 否则
//!      [`InstantiateError::UnknownObject`]。
//! - **放置记录路径**：`war3map.doo`（读体 FUN_6f7567e0 定谳——e0229 勘误三+
//!   消费注记六）→ [`EntityStore::instantiate_placement`]。两段门序：
//!   1. **来源门**：放置记录存在（下标在记录区内）→ 否则
//!      [`PlacementError::NoPlacementRecord`]；
//!   2. **定义门**：type_id 在造物/装饰标准带（[`DooFamilyBands`]）或地图
//!      对象档（.w3b/.w3d 双表——事实X-1 描述符↔工厂映射）任一域可解析 →
//!      否则 [`PlacementError::UnknownObject`]。单位/物品族五带不在 doo 定义
//!      域（doo 放置面按证据=造物/装饰族；语料六图 doo 首记录 4CC 全为
//!      造物/装饰带行）。
//! - **脚本工厂路径**（2026-11-17 W2 线D=U-B6 ScriptCall 源扩展）：JASS
//!   `CreateUnit`/`CreateUnitAtLoc` 调用面（E-0253 §3——玩家解析→工厂
//!   FUN_6f630f20→句柄注册）→ [`EntityStore::instantiate_script_unit`]。
//!   零门（来源即调用事实——放置事实 raw=[`ScriptUnitFacts`] 契约级直证，
//!   E-0250 C1）；有效定义快照（objdb 五带）未集成=沿留面（模板=零字段
//!   共享，doo 同形）。melee 图单位放置权威=脚本序（Booty Bay 59 单位=
//!   units.doo 对拍同值）。
//!
//! 查询面（后续 GameTick 的稳定消费接口）：[`Self::entity`]（ID 直查）/
//! [`Self::entities`]（全量迭代）/ [`Self::by_object`]（对象 id 反查实例集）/
//! [`Self::field`]（实体×字段→绑定）/ [`Self::template`]（模板审计）。快照语义：
//! 字段在实例化时点解析入模板，仓内不再回查库/地图——装载期一致性单一时点。
//!
//! 边界：零行为（移动/寻路/动画/AI/世界推进不实现）；战斗面=**模型层**
//! （模块尾「战斗生命周期子层」节，P2 战斗基础刀面 2026-11-16——伤害/死亡/
//! 移除显式输入+journal，引擎机械本体零取证零断言）；doo 放置面=raw 快照
//! （`world_entities` 模块文档边界 1·5；不接入 TickRuntime）。

use std::collections::HashMap;
use std::io;

use crate::mapload::DooFile;
use crate::objdata::W3uFile;
use crate::objdb::{EffectChain, QueryError, StdBand, UnitObjDb};
use crate::world_entities::{
    DooDefinitionRef, DooFamily, EngineFlatId, EntityAuditState, EntityId, EntityInstance,
    EntityJournalEntry, EntityJournalOp, EntitySource, EntityStateSnapshot, EntityTemplate,
    InstantiateError, PlacementError, PlacementFields, ScriptUnitFacts, StateOrigin, TemplateField,
    TemplateId, ENTITY_SOURCE_EXT,
};

fn id4(b: &[u8]) -> [u8; 4] {
    let mut out = [0u8; 4];
    for (i, x) in b.iter().take(4).enumerate() {
        out[i] = *x;
    }
    out
}

/// doo 类型族标准带对（造物/装饰两 SLK 的行在档视图；带名/行键=事实X-1+
/// E-0229 七库标准带 ctor 表——CDestructableDB/CDoodadDB 装载带）。
#[derive(Debug, Clone)]
pub struct DooFamilyBands {
    destructable: StdBand,
    doodad: StdBand,
}

impl DooFamilyBands {
    /// 从生效链装载两族带（"基名.slk" 按名读取——与 `UnitObjDb::load` 同一
    /// 装载形；缺档/解析失败=结构化 io 错误）。
    pub fn load(chain: &mut EffectChain) -> io::Result<Self> {
        let load = |chain: &mut EffectChain, base: &str| -> io::Result<StdBand> {
            let mut name = String::from(base);
            name.push_str(".slk");
            let Some(hit) = chain.read_effective(name.as_bytes()) else {
                return Err(io::Error::other(format!("族带缺档: {name}")));
            };
            StdBand::load(base, hit.winner, &hit.bytes)
                .map_err(|e| io::Error::other(format!("{name} 解析失败: {e}")))
        };
        Ok(DooFamilyBands {
            destructable: load(chain, crate::world_entities::DESTRUCTABLE_DATA_BAND)?,
            doodad: load(chain, crate::world_entities::DOODAD_DATA_BAND)?,
        })
    }

    /// 族带行在档查询（两带互斥——语料钉值；同命中按造物优先=确定性承载，
    /// 语料零同命中例）。
    pub fn resolve(&self, id: &[u8]) -> Option<DooFamily> {
        if self.destructable.has_row(id) {
            Some(DooFamily::Destructable)
        } else if self.doodad.has_row(id) {
            Some(DooFamily::Doodad)
        } else {
            None
        }
    }

    /// 造物族标准带只读视图（`Units\DestructableData` 索引化单元格矩阵——
    /// E-0249 面① file 列消费入口；2026-11-18 场景实体驱动链刀）。
    pub fn destructable_band(&self) -> &StdBand {
        &self.destructable
    }

    /// 装饰族标准带只读视图（`Doodads\Doodads`——E-0281 file/numVar 列消费
    /// 入口；2026-11-18 世界场景渲染纵深窗刀2）。
    pub fn doodad_band(&self) -> &StdBand {
        &self.doodad
    }
}

/// doo 放置路径定义域（定义门查询面；装配单一入口）。
pub struct PlacementDomains<'a> {
    /// 对象库（地图对象档双表查询单一源=`map_record`）。
    pub db: &'a UnitObjDb,
    /// 造物/装饰族标准带。
    pub families: &'a DooFamilyBands,
    /// 地图 .w3b 对象档（无档 None）。
    pub w3b: Option<&'a W3uFile>,
    /// 地图 .w3d 对象档（无档 None）。
    pub w3d: Option<&'a W3uFile>,
}

/// doo 定义域全表（定义门失败清单单一源）。
const PLACEMENT_DOMAIN_NAMES: [&str; 4] = [
    "Units\\DestructableData",
    "Doodads\\Doodads",
    "war3map.w3b",
    "war3map.w3d",
];

/// 实体仓（模板池+实例表+对象索引）。
#[derive(Debug, Default, Clone)]
pub struct EntityStore {
    templates: Vec<EntityTemplate>,
    /// 模板去重键（对象 id×字段签名）。
    template_index: HashMap<([u8; 4], Box<[u32]>), TemplateId>,
    instances: Vec<EntityInstance>,
    by_object: HashMap<[u8; 4], Vec<EntityId>>,
}

impl EntityStore {
    /// 空仓。
    pub fn new() -> Self {
        Self::default()
    }

    /// 物化一个实体（两段门→模板解析/复用→实例登记；w3u 路径）。
    ///
    /// 字段解析失败**不阻断**实例化：逐字段入 [`TemplateField::Unresolved`]
    /// （未决面显式记录）；仅对象级失败（来源/定义门）拒绝。
    pub fn instantiate(
        &mut self,
        db: &UnitObjDb,
        map: &W3uFile,
        obj_id: &[u8],
        fields: &[u32],
    ) -> Result<EntityId, InstantiateError> {
        // 来源门：地图双表解析位（事实X-1）。
        let source = db
            .map_record(obj_id, map)
            .ok_or_else(|| InstantiateError::NoMapSource(id4(obj_id)))?;
        // 定义门：在库门（五带全缺=不可解析；门序=effective_field 同源）。
        if let Err(e) = db.library_gate(obj_id, map) {
            return Err(match e {
                QueryError::UnknownObject { id, missing_bands } => {
                    InstantiateError::UnknownObject { id, missing_bands }
                }
                // library_gate 门序单一只产 UnknownObject；异构值防御性收敛。
                _ => InstantiateError::UnknownObject {
                    id: id4(obj_id),
                    missing_bands: Vec::new(),
                },
            });
        }
        let obj = id4(obj_id);
        let fields_owned: &[u32] = fields;
        self.materialize(
            obj,
            fields,
            source.base_id,
            || EntitySource::ObjectTable {
                record: source,
                ext: ENTITY_SOURCE_EXT,
            },
            || Self::object_bindings(db, map, &obj, fields_owned),
        )
    }

    /// w3u 路径字段绑定构造（解析失败=Unresolved 不阻断——未决面显式记录）。
    fn object_bindings(
        db: &UnitObjDb,
        map: &W3uFile,
        obj_id: &[u8],
        fields: &[u32],
    ) -> Box<[TemplateField]> {
        fields
            .iter()
            .map(|&f| match db.effective_field(obj_id, f, map) {
                Ok(eff) => TemplateField::Effective(eff),
                Err(e) => TemplateField::Unresolved(e),
            })
            .collect::<Box<_>>()
    }

    /// 物化一个放置实体（两段门→零字段模板→实例登记；doo 路径）。
    ///
    /// 位置原始字段以 raw 快照入 [`EntitySource::Doo`]（语义未决面=
    /// [`crate::world_entities::PLACEMENT_PENDING_FIELDS`]）；模板=同对象零字段
    /// 模板共享（doo 放置面无字段解析——族 MetaData 映射未装载）。
    pub fn instantiate_placement(
        &mut self,
        domains: &PlacementDomains<'_>,
        doo: &DooFile,
        index: usize,
    ) -> Result<EntityId, PlacementError> {
        // 来源门：doo 记录区（读体计数循环同形——记录数=header.count）。
        let rec = doo
            .records
            .get(index)
            .ok_or(PlacementError::NoPlacementRecord {
                index,
                count: doo.records.len(),
            })?;
        // 定义门：族带行（CDestructableDB/CDoodadDB 装载带）∪ 地图对象档
        // （.w3b/.w3d 双表——CCustomDestructableData/CCustomDoodadData）。
        let obj_id = rec.type_id;
        let definition = match domains.families.resolve(&obj_id) {
            Some(family) => DooDefinitionRef::FamilyBand(family),
            None => {
                let map_hit = domains
                    .w3b
                    .and_then(|m| domains.db.map_record(&obj_id, m))
                    .map(|record| DooDefinitionRef::MapObject {
                        ext: ".w3b",
                        record,
                    })
                    .or_else(|| {
                        domains
                            .w3d
                            .and_then(|m| domains.db.map_record(&obj_id, m))
                            .map(|record| DooDefinitionRef::MapObject {
                                ext: ".w3d",
                                record,
                            })
                    });
                map_hit.ok_or(PlacementError::UnknownObject {
                    id: obj_id,
                    missing: PLACEMENT_DOMAIN_NAMES.to_vec(),
                })?
            }
        };
        // 模板基：族带行=自身；地图对象档=双表基（事实X-1 继承位）。
        let base_id = match definition {
            DooDefinitionRef::MapObject { record, .. } => record.base_id,
            _ => obj_id,
        };
        let fields_snapshot: Box<PlacementFields> = Box::new(rec.into());
        let record_index = index;
        self.materialize(
            obj_id,
            &[],
            base_id,
            move || EntitySource::Doo {
                definition,
                record_index,
                fields: fields_snapshot,
            },
            || Box::from([]),
        )
        .map_err(|e| match e {
            // materialize 两门后段无失败面；防御性收敛（门序不变式）。
            InstantiateError::NoMapSource(id) => PlacementError::UnknownObject {
                id,
                missing: Vec::new(),
            },
            InstantiateError::UnknownObject { id, missing_bands } => {
                PlacementError::UnknownObject {
                    id,
                    missing: missing_bands,
                }
            }
        })
    }

    /// 物化一个脚本工厂单位实体（第三源：JASS CreateUnit/CreateUnitAtLoc
    /// ——脚本造单位落世界；2026-11-17 W2 线D=U-B6 ScriptCall 源扩展）。
    ///
    /// 零门路径（来源即调用事实——E-0253 §3 工厂调用面；`E-0251 M1` null
    /// 短路在调用方桥臂承载，到本方法的实参=过门后事实）。放置事实 raw 在
    /// [`ScriptUnitFacts`]（契约级直证）；模板=同对象零字段共享（doo 同形
    /// ——objdb 有效定义快照未集成=沿留面）。每调用每实例（引擎 CreateUnit
    /// 每调产新 CUnit——无复用面）。
    pub fn instantiate_script_unit(&mut self, unit_id: i32, facts: ScriptUnitFacts) -> EntityId {
        let obj = id4(&unit_id.to_be_bytes());
        // materialize 尾段零失败面（两段门只属 w3u/doo 路径；本路径无门——
        // 门序不变式同 instantiate_placement 防御收敛注记）。
        self.materialize(
            obj,
            &[],
            obj,
            move || EntitySource::ScriptUnit { facts },
            || Box::from([]),
        )
        .expect("ScriptUnit 路径零失败面（materialize 无门不变式）")
    }

    /// 模板解析/复用+实例登记（三路径共享尾段；来源/绑定由路径闭包构造——
    /// 绑定仅在模板新建时求值，复用路径零重解析）。
    fn materialize(
        &mut self,
        obj: [u8; 4],
        fields: &[u32],
        base_id: [u8; 4],
        source: impl FnOnce() -> EntitySource,
        bindings: impl FnOnce() -> Box<[TemplateField]>,
    ) -> Result<EntityId, InstantiateError> {
        // 模板解析/复用（同对象 id×同字段签名共享；值确定故键即内容）。
        // 零字段签名（doo 路径）与任意字段签名同一键序。
        let sig: Box<[u32]> = Box::from(fields);
        let template_id = match self.template_index.get(&(obj, sig.clone())) {
            Some(&tid) => tid,
            None => {
                let tid = TemplateId::new(self.templates.len() as u32);
                self.templates.push(EntityTemplate {
                    obj_id: obj,
                    base_id,
                    fields: sig.clone(),
                    bindings: bindings(),
                });
                self.template_index.insert((obj, sig), tid);
                tid
            }
        };
        let unresolved = self.templates[template_id.get() as usize]
            .unresolved_fields()
            .into_boxed_slice();

        // 实例登记（ID 单调分配；对象索引同步）。
        let entity_id = EntityId::new(self.instances.len() as u32);
        self.instances.push(EntityInstance {
            entity_id,
            obj_id: obj,
            source: source(),
            template_id,
            unresolved,
        });
        self.by_object.entry(obj).or_default().push(entity_id);
        Ok(entity_id)
    }

    /// ID 直查（稳定锚；未分配/越界 None）。
    pub fn entity(&self, id: EntityId) -> Option<&EntityInstance> {
        self.instances.get(id.get() as usize)
    }

    /// 全量迭代（登记序）。
    pub fn entities(&self) -> impl Iterator<Item = &EntityInstance> {
        self.instances.iter()
    }

    /// 实例数。
    pub fn len(&self) -> usize {
        self.instances.len()
    }

    /// 空仓判定。
    pub fn is_empty(&self) -> bool {
        self.instances.is_empty()
    }

    /// 对象 id 反查实例集（同对象多实例；无记录空片）。
    pub fn by_object(&self, obj_id: &[u8]) -> &[EntityId] {
        self.by_object
            .get(&id4(obj_id))
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }

    /// 模板审计访问。
    pub fn template(&self, id: TemplateId) -> Option<&EntityTemplate> {
        self.templates.get(id.get() as usize)
    }

    /// 模板池尺寸（审计面）。
    pub fn template_count(&self) -> usize {
        self.templates.len()
    }

    /// 实体×字段查询（GameTick 稳定面：经模板；未请求字段 None）。
    pub fn field(&self, id: EntityId, fourcc: u32) -> Option<&TemplateField> {
        let inst = self.entity(id)?;
        self.template(inst.template_id)?.binding(fourcc)
    }
}

// ===== 实体状态层（2026-11-16 第一轮：GameTick 可消费桥） =====

/// 实体异常台账种类（四类；审计记录非拒绝——仓侧既有两段门语义不变）。
///
/// 「记录」口径：来源门/定义门拒绝在装配面已是 [`PlacementReject`]（拒绝对象
/// 不进仓）；本台账把四类异常**归一成结构化清单**随状态层透出，供 GameTick
/// 消费方审计。重复 ID=放置身份重复（同一 doo 记录位多次物化）——仓侧
/// 同记录多次实例化是既有合法面（模板共享复用），不拒只记。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntityAnomaly {
    /// 缺失定义：定义门拒绝（族带∪对象档全缺）。
    MissingDefinition {
        /// doo 记录序下标（来源门后段失败，index 恒在记录区内）。
        index: usize,
        /// 记录 type_id。
        id: [u8; 4],
    },
    /// 缺失放置：来源门拒绝（下标在记录区外——装配迭代下不触发，防御面）。
    MissingPlacement {
        /// 越界下标。
        index: usize,
        /// 记录区计数。
        count: usize,
    },
    /// 非法记录：解析面异常（档级=doo 解析失败；记录级逐条面=解析器已全量
    /// 校验，无记录级失败形态，粒度沿留）。
    IllegalRecord {
        /// 短述（档级=doo 档解析失败；静态文案）。
        detail: &'static str,
    },
    /// 重复 ID：同一 doo 记录位多次物化（放置身份重复；实例 ID 本体单调
    /// 分配不可能重复）。
    DuplicateId {
        /// 重复的 doo 记录序下标。
        record_index: usize,
        /// 该记录位物化出的全部实例（登记序）。
        instances: Box<[EntityId]>,
    },
}

/// 引擎平铺 id 观察注入报告（第二轮闭合的转移可观察面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlatIdObservation {
    /// 被观察实体。
    pub entity: EntityId,
    /// 注入的平铺 id（回显）。
    pub flat_id: EngineFlatId,
    /// 观察时层 tick 计数（观察**不推进** tick——非 GameTick 事件）。
    pub tick: u32,
    /// 观察时戳（显式输入回显）。
    pub ts_ms: i32,
}

/// GameTick 审计戳报告（一次 [`EntityStateLayer::on_game_tick`] 的可观察面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TickAuditReport {
    /// 本 tick 的层序号（调用后已推进的值；首 tick=1）。
    pub tick: u32,
    /// 本 tick 时戳（显式输入回显）。
    pub ts_ms: i32,
    /// 打戳实体数（=层内快照数；空层=0）。
    pub stamped: usize,
}

/// 实体状态层（WorldPrelude→GameTick 消费桥；装配期建立、tick 侧只动审计）。
///
/// 构成：静态仓投影（`store` 装配时点克隆——仓在装配后不可变，无双源漂移）
/// +逐实体快照（`states` 与仓实例同序，[`EntityId`] 索引直查）+层审计
/// （tick 计数/时戳/journal/共享 seq）+异常台账四类。
///
/// **已闭合的状态转移（逐轮登记）**：第一轮=[`Self::on_game_tick`]（tick++/
/// 时戳/来源→GameTick/层+逐实体 journal 追加 `TickObserved`）；第二轮=
/// [`Self::observe_engine_flat_id`]（引擎平铺 id 观察位——E-0231 z2 消费，
/// 宿主注入不推进 tick）。静态面（对象 id/模板/未决清单/字段绑定）两侧
/// 零改动——零行为红线（E-0231 事实G 的 GAME_TICK 链止于定时器域，实体
/// 不在链上；本层=我方审计承载非引擎复刻）。
///
/// 零行为边界（2026-11-16 战斗基础刀面后）：移动/寻路/AI/动画仍零实现
/// （movement/pathing/ai=world_events Unsupported 在册）；**战斗面=模型层**
/// 承载（模块尾「战斗生命周期子层」节）——伤害量/目标/初值显式输入、
/// 引擎语义零断言（combat-damage 的 Unsupported 登记不变，模型层非复刻）。
#[derive(Debug, Clone)]
pub struct EntityStateLayer {
    store: EntityStore,
    states: Vec<EntityStateSnapshot>,
    tick: u32,
    last_ts_ms: Option<i32>,
    journal: Vec<EntityJournalEntry>,
    seq: u32,
    anomalies: Vec<EntityAnomaly>,
    /// 战斗子层槽位（与 `states` 同序；模型层——见模块尾「战斗生命周期子层」节）。
    battle: Vec<BattleUnitState>,
    /// 战斗 journal（每条战斗状态变化一行；seq 与审计 journal 同一空间）。
    battle_journal: Vec<BattleJournalEntry>,
}

impl EntityStateLayer {
    /// 装配（预铺快照逐实例物化+异常台账合入；调用方=world_prelude 桥——
    /// 异常分类单一源在桥侧，本构造不重算）。
    pub fn from_parts(store: EntityStore, anomalies: Vec<EntityAnomaly>) -> Self {
        let mut seq = 0u32;
        let states: Vec<EntityStateSnapshot> = store
            .entities()
            .map(|inst| {
                seq += 1;
                EntityStateSnapshot {
                    entity_id: inst.entity_id,
                    obj_id: inst.obj_id,
                    template_id: inst.template_id,
                    source_file: inst.source_file(),
                    unresolved: inst.unresolved.clone(),
                    engine_flat_id: None,
                    audit: EntityAuditState::assembled(seq),
                }
            })
            .collect();
        seq += 1;
        let layer_states_len = states.len();
        let mut layer = EntityStateLayer {
            store,
            states,
            tick: 0,
            last_ts_ms: None,
            journal: Vec::new(),
            seq,
            anomalies,
            battle: (0..layer_states_len)
                .map(|_| BattleUnitState::fresh())
                .collect(),
            battle_journal: Vec::new(),
        };
        layer.journal.push(EntityJournalEntry {
            seq: layer.seq,
            op: EntityJournalOp::Materialized,
        });
        layer
    }

    /// GameTick 审计戳（第一轮唯一状态转移）。
    ///
    /// 时戳=显式输入（world_runtime `ts_ms` 同口径，零墙钟）；对层内全部
    /// 快照打戳：`origin→GameTick`、`last_tick`/`last_ts_ms` 更新、journal
    /// 追加 `TickObserved`（层共享 seq 单调）。**静态面零改动**——本调用
    /// 不触碰仓/模板/未决清单（零行为红线）。
    pub fn on_game_tick(&mut self, ts_ms: i32) -> TickAuditReport {
        self.tick += 1;
        self.last_ts_ms = Some(ts_ms);
        // 共享 seq 本地推进（逐实体打戳段不可再借 self）。
        let mut seq = self.seq.wrapping_add(1);
        self.journal.push(EntityJournalEntry {
            seq,
            op: EntityJournalOp::TickObserved {
                tick: self.tick,
                ts_ms,
            },
        });
        for st in &mut self.states {
            seq = seq.wrapping_add(1);
            st.audit.origin = StateOrigin::GameTick;
            st.audit.last_tick = Some(self.tick);
            st.audit.last_ts_ms = Some(ts_ms);
            st.audit.journal.push(EntityJournalEntry {
                seq,
                op: EntityJournalOp::TickObserved {
                    tick: self.tick,
                    ts_ms,
                },
            });
        }
        self.seq = seq;
        TickAuditReport {
            tick: self.tick,
            ts_ms,
            stamped: self.states.len(),
        }
    }

    /// 引擎平铺 id 观察注入（第二轮唯一闭合的转移；E-0231 z2 消费）。
    ///
    /// 只动两处：`engine_flat_id` 观察位（last-wins，重复注入逐次落 journal）
    /// 与审计字段（origin→HostObservation/last_tick=层当前值**不推进**/
    /// last_ts_ms=显式输入/journal 追加 `EngineIdObserved`）。静态面与层
    /// journal 零改动；未知实体 id=None 无副作用。**不对我方实体派生引擎
    /// id**——值=宿主观察通道（他机探针/对照）产物，分配序未证不猜
    /// （[`EngineFlatId`] 档）。
    pub fn observe_engine_flat_id(
        &mut self,
        id: EntityId,
        flat_id: EngineFlatId,
        ts_ms: i32,
    ) -> Option<FlatIdObservation> {
        let seq_next = self.seq.wrapping_add(1);
        let st = self.states.get_mut(id.get() as usize)?;
        self.seq = seq_next;
        st.engine_flat_id = Some(flat_id);
        st.audit.origin = StateOrigin::HostObservation;
        st.audit.last_tick = Some(self.tick);
        st.audit.last_ts_ms = Some(ts_ms);
        st.audit.journal.push(EntityJournalEntry {
            seq: seq_next,
            op: EntityJournalOp::EngineIdObserved {
                flat_id: flat_id.get(),
                tick: self.tick,
                ts_ms,
            },
        });
        Some(FlatIdObservation {
            entity: id,
            flat_id,
            tick: self.tick,
            ts_ms,
        })
    }

    /// 静态仓投影（只读；字段查询单一源=[`EntityStore::field`]）。
    pub fn store(&self) -> &EntityStore {
        &self.store
    }

    /// 逐实体快照（登记序；与仓实例同序）。
    pub fn states(&self) -> &[EntityStateSnapshot] {
        &self.states
    }

    /// ID 直查快照（未分配/越界 None）。
    pub fn state(&self, id: EntityId) -> Option<&EntityStateSnapshot> {
        self.states.get(id.get() as usize)
    }

    /// 层 tick 计数（装配期=0；每 [`Self::on_game_tick`] +1）。
    pub fn tick(&self) -> u32 {
        self.tick
    }

    /// 层末次时戳（ms；未驱动=None）。
    pub fn last_ts_ms(&self) -> Option<i32> {
        self.last_ts_ms
    }

    /// 层 journal（装配行+逐 tick 行；seq 单调）。
    pub fn journal(&self) -> &[EntityJournalEntry] {
        &self.journal
    }

    /// 异常台账（四类；装配期合入后只读）。
    pub fn anomalies(&self) -> &[EntityAnomaly] {
        &self.anomalies
    }
}

// ===== 战斗生命周期子层（P2 战斗基础刀面 2026-11-16；模型层零引擎断言） =====
//
// 查库定谳（docs/evidence/ 全文 grep 2026-11-16）：攻击/伤害/生命/死亡/移除的
// **引擎机械本体零取证**——world_events `combat-damage`=Unsupported 在册
// （E-0231 未决①：世界模拟本体未开），KillUnit/RemoveUnit/SetUnitState/
// UnitDamageTarget 等函数体未逐。**接口面证据在库**（本层锚与边界的单一源）：
// - E-0211 刀6/14：native 注册面（名/签名/VA，[`battle_va`] 表）；
// - E-0211 增补T：Convert 恒等族块 0x6f1db6d0..0x6f1db9f0（44 体全域
//   `return param_1`）——ConvertUnitState/ConvertDamageType ∈ 块
//   （`script_runtime::tick_exec::is_convert_identity` 机械判定）⇒
//   unitstate/damagetype 枚举句柄=整值恒等，状态面无需再解码；
// - E-0211 增补P M①②：触发器注册族 21 表+分发站可执行模型
//   （`script_runtime::trigger_events`）——死亡/伤害**事件激发**=源侧
//   walker 未取证 ⇒ 本层只产 Pending 事件（经 [`crate::tick_consumers`]），
//   不自动点火；
// - E-0210 表1/表3：攻击命令=UnitOrderBasic 0xa0010 族、三 dword 语义
//   UNPROVEN ⇒ 攻击目标绑定=显式输入，无获取规则。
//
// 红线（task 约束）：不填攻击间隔/伤害/护甲/技能公式——伤害量、初值、目标
// 全部显式输入；引擎语义逐条见 [`BATTLE_MODEL_DECLARATIONS`]。

/// 战斗面 native 注册锚（E-0211 刀6/14 NATIVE_TABLE；**体级行为全部未取证**——
/// 本表只锚注册面，不承载任何行为断言）。
#[allow(dead_code)] // 锚表=文档面
pub mod battle_va {
    /// `KillUnit(Hunit)V`。
    pub const KILL_UNIT: u32 = 0x6f1e_fcd0;
    /// `RemoveUnit(Hunit)V`。
    pub const REMOVE_UNIT: u32 = 0x6f1f_2f80;
    /// `SetUnitState(Hunit,Hunitstate,R)V`。
    pub const SET_UNIT_STATE: u32 = 0x6f1f_7a80;
    /// `GetUnitState(Hunit,Hunitstate)R`。
    pub const GET_UNIT_STATE: u32 = 0x6f1e_6600;
    /// `SetWidgetLife(Hwidget,R)V`。
    pub const SET_WIDGET_LIFE: u32 = 0x6f1f_7db0;
    /// `GetWidgetLife(Hwidget)R`。
    pub const GET_WIDGET_LIFE: u32 = 0x6f1e_6730;
    /// `UnitDamageTarget(Hunit,Hwidget,R,B,B,Hattacktype,Hdamagetype,Hweapontype)B`。
    pub const UNIT_DAMAGE_TARGET: u32 = 0x6f1f_ab70;
    /// `UnitDamagePoint(Hunit,RRRRR,B,B,Hattacktype,Hdamagetype,Hweapontype)B`。
    pub const UNIT_DAMAGE_POINT: u32 = 0x6f1f_aa80;
    /// `GetEventDamage()R`（事件数据面 native——激发源未证）。
    pub const GET_EVENT_DAMAGE: u32 = 0x6f1e_21d0;
    /// `GetEventDamageSource()Hunit`。
    pub const GET_EVENT_DAMAGE_SOURCE: u32 = 0x6f1e_21f0;
    /// `GetDyingUnit()Hunit`。
    pub const GET_DYING_UNIT: u32 = 0x6f1e_2110;
    /// `GetKillingUnit()Hunit`。
    pub const GET_KILLING_UNIT: u32 = 0x6f1e_2dc0;
    /// `ConvertUnitState(I)Hunitstate`——恒等族成员（E-0211 增补T 块界）。
    pub const CONVERT_UNIT_STATE: u32 = 0x6f1d_b990;
    /// `ConvertDamageType(I)Hdamagetype`——同恒等族。
    pub const CONVERT_DAMAGE_TYPE: u32 = 0x6f1d_b720;
}

/// 死亡判定门结果（E-0247 增补三 K-1：单位自挂 `0xd019f` 臂 `L=0.4f`＋容差带
/// `eps=0.005f`＋阻死观察者门——与 `crate::script_runtime::trigger_events::DeathGate`
/// 同证据、测试互证）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeathGateOutcome {
    /// 未触发带进入判据（old 带外且 new > 0.405f，或带内滞回未 armed）。
    AboveEarlyWarn,
    /// 触发判据但阻死观察者命中（守卫再检体 FUN_6f470310 ≥1 支）。
    BlockedByWatcher,
    /// 触发判据且零阻死→死亡全序（[+0x5c]|=0x100∪|=0x20）。
    Died,
}

/// 带下沿 `L`（`0.4f` 位型 `0x3ECC_CCCD`；DAT_6fb593e0 单位自挂臂）。
pub const DEATH_GATE_LIFE: f32 = f32::from_bits(0x3ECC_CCCD);
/// 容差带半宽 `eps`（`0.005f` 位型 `0x3BA3_D70A`；`[0x6fbc5fd8]` 监听者类统一半宽）。
pub const DEATH_GATE_EPS: f32 = f32::from_bits(0x3BA3_D70A);
/// 带上沿（`0.405f` 位型 `0x3ECF_5C29`；`|上沿−L|<eps` 严格小于的边界内）。
pub const DEATH_GATE_BAND_UPPER: f32 = f32::from_bits(0x3ECF_5C29);

/// 带进入判据 `FloatListener_EntersBand@0x6f10e8c0`（`dir=0` 支）：
/// `fire = (near(old) ? armed : old > L) && (near(new) || new < L)`，
/// `near(x) = |x − L| < eps`（软减＋绝对值＋单精度严格比较；真字节 16 组向量）。
pub fn death_band_fire(life_before: f32, life_after: f32, armed: bool) -> bool {
    let near = |x: f32| (x - DEATH_GATE_LIFE).abs() < DEATH_GATE_EPS;
    let upper_ok = if near(life_before) {
        armed
    } else {
        life_before > DEATH_GATE_LIFE
    };
    upper_ok && (near(life_after) || life_after < DEATH_GATE_LIFE)
}

/// 死亡判定门（E-0247 crossnotify＋增补三 K-1 勘误：FloatListener
/// key=0xd019f dir=0 带下沿 **DAT_6fb593e0=0.4f**、半宽 0.005f；守卫再检体
/// FUN_6f470310 观察 1..4 轮 vt+0x274/0x278 匹配=阻死效应——0 支才入
/// FUN_6f671540 置位→死亡处理器 FUN_6f656da0 全序）。
///
/// `armed`＝带内滞回位；消费侧前提＝「上一生命值 > 上沿 `0x3ECF_5C29`」
/// （`armed` 置位/清位写方未证——E-0247 未决⑦，该滞回状态机未实现）。
pub fn death_gate_e0247(
    life_before: f32,
    life_after: f32,
    armed: bool,
    resist_watcher: bool,
) -> DeathGateOutcome {
    if !death_band_fire(life_before, life_after, armed) {
        DeathGateOutcome::AboveEarlyWarn
    } else if resist_watcher {
        DeathGateOutcome::BlockedByWatcher
    } else {
        DeathGateOutcome::Died
    }
}

/// 战斗模型层声明（非引擎断言；逐条可追溯「未取证」或「恒等证据」）。
pub const BATTLE_MODEL_DECLARATIONS: &[&str] = &[
    "伤害量/生命初值/攻击目标=显式输入（攻击间隔·伤害·护甲·技能公式零取证，不实现）",
    "死亡判定=E-0247 证据驱动：生命进入 0.4f+0.005f 容差带（DAT_6fb593e0，判据体 FloatListener_EntersBand@0x6f10e8c0）∧零阻死观察者（守卫再检体 FUN_6f470310）⇒ Dead（[+0x5c]|=0x100∪|=0x20）；带内滞回 armed 写方未证（未决⑦）；KillUnit 面=轻路径显式致死（FUN_6f652940：SetLife(0.0)+素事件族无全处理器七步）",
    "set_life 原值承载不钳制（SetWidgetLife/SetUnitState 体未取证；死亡规则只作用于伤害面）",
    "单位移除=显式输入（RemoveUnit 体未取证；移除时序/尸骸衰减零取证）",
    "unitstate/damagetype 枚举句柄=整值恒等（E-0211 增补T Convert 族）——状态面不解码",
    "死亡/伤害/移除的触发器事件激发=Pending（源侧 walker 未取证——不自动点火）；死亡发射键集=trigger_events::death_emission_keys（0x80214/0x80235/0x80259 三键族在档）",
];

/// 战斗生命周期（模型层三态；转移全部显式输入+journal）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CombatLifecycle {
    /// 在世（默认；生命未初始化=仅审计在册）。
    Alive,
    /// 已死亡（伤害归零〔模型规则〕或 KillUnit 面；引擎死亡判定体未取证）。
    Dead,
    /// 已移除（RemoveUnit 面；不再参与任何战斗面）。
    Removed,
}

/// 战斗状态拒绝原因（结构化；状态零变化、journal 记 [`BattleOp::Rejected`]）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BattleReject {
    /// 实体未分配（仓外 id）。
    UnknownEntity { id: EntityId },
    /// 目标不在 Alive 态（伤害/设值/绑定要求在世）。
    NotAlive {
        id: EntityId,
        lifecycle: CombatLifecycle,
    },
    /// 已移除再移除。
    AlreadyRemoved { id: EntityId },
    /// 伤害面生命未初始化（初值源未证——须先显式 init_life）。
    LifeNotInitialized { id: EntityId },
    /// 重复初始化（初值单次性=审计面约定；再设值走 set_life）。
    LifeAlreadyInitialized { id: EntityId },
    /// 伤害量为负/非有限值（模型门；引擎伤害结算未取证）。
    InvalidAmount { amount: f32 },
    /// 攻击目标不在 Alive 态（绑定拒绝）。
    TargetNotAlive {
        target: EntityId,
        lifecycle: CombatLifecycle,
    },
}

impl BattleReject {
    /// 稳定名（journal/报告面）。
    pub fn name(self) -> &'static str {
        match self {
            BattleReject::UnknownEntity { .. } => "UnknownEntity",
            BattleReject::NotAlive { .. } => "NotAlive",
            BattleReject::AlreadyRemoved { .. } => "AlreadyRemoved",
            BattleReject::LifeNotInitialized { .. } => "LifeNotInitialized",
            BattleReject::LifeAlreadyInitialized { .. } => "LifeAlreadyInitialized",
            BattleReject::InvalidAmount { .. } => "InvalidAmount",
            BattleReject::TargetNotAlive { .. } => "TargetNotAlive",
        }
    }
}

/// 一次伤害的可观察面（UnitDamageTarget 数据面；结算公式未证——amount=输入）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DamageFace {
    pub entity: EntityId,
    /// 攻击者（=GetKillingUnit 数据面承载；None=无攻击者输入）。
    pub source: Option<EntityId>,
    pub amount: f32,
    pub life_before: f32,
    /// 下探钳制后生命（钳制=模型规则，见声明）。
    pub life_after: f32,
    /// 本次伤害致死（模型死亡规则触发）。
    pub killed: bool,
}

/// 生命设置面（SetWidgetLife/SetUnitState 数据面；原值承载）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LifeSetFace {
    pub entity: EntityId,
    pub old: Option<f32>,
    pub new: f32,
}

/// 战斗 journal 操作（每条状态变化一记录；与层审计 journal 共享 seq 空间）。
#[derive(Debug, Clone, PartialEq)]
pub enum BattleOp {
    /// init_life（显式初值；life_max=审计面输入）。
    LifeInitialized {
        entity: EntityId,
        life: f32,
        life_max: Option<f32>,
    },
    /// set_life（原值→新值）。
    LifeSet {
        entity: EntityId,
        old: Option<f32>,
        new: f32,
    },
    /// apply_damage（含 killed 位；死亡转移另有 Killed 行）。
    Damaged {
        entity: EntityId,
        source: Option<EntityId>,
        amount: f32,
        life_before: f32,
        life_after: f32,
        killed: bool,
    },
    /// 死亡转移（伤害归零或 KillUnit 面）。
    Killed {
        entity: EntityId,
        source: Option<EntityId>,
    },
    /// 移除转移（RemoveUnit 面）。
    Removed { entity: EntityId },
    /// 攻击目标绑定（显式输入；覆盖旧绑定）。
    TargetBound {
        attacker: EntityId,
        target: EntityId,
    },
    /// 攻击目标解绑。
    TargetCleared { attacker: EntityId },
    /// 结构化拒绝（状态零变化；审计行）。
    Rejected {
        entity: Option<EntityId>,
        reason: BattleReject,
    },
}

/// 战斗 journal 行。
#[derive(Debug, Clone, PartialEq)]
pub struct BattleJournalEntry {
    /// 单调序号（与层审计 journal 同一 seq 空间——全序可对账）。
    pub seq: u32,
    pub op: BattleOp,
}

/// 逐实体战斗状态（模型层；挂 [`EntityStateLayer`]——与审计快照并列）。
#[derive(Debug, Clone, PartialEq)]
pub struct BattleUnitState {
    pub lifecycle: CombatLifecycle,
    /// 当前生命（None=未初始化——引擎初值源未证）。
    pub life: Option<f32>,
    /// 生命上限（审计面=显式输入；uhpm 数据链接入归后续窗）。
    pub life_max: Option<f32>,
    /// 攻击目标绑定（获取规则零取证——显式输入）。
    pub attack_target: Option<EntityId>,
    /// 本实体末次战斗 journal seq（0=无战斗记录）。
    pub last_battle_seq: u32,
}

impl BattleUnitState {
    fn fresh() -> Self {
        BattleUnitState {
            lifecycle: CombatLifecycle::Alive,
            life: None,
            life_max: None,
            attack_target: None,
            last_battle_seq: 0,
        }
    }
}

/// 战斗计数（快照/HUD 消费面）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BattleCounts {
    pub alive: usize,
    pub dead: usize,
    pub removed: usize,
    /// 生命已初始化的在世实体数。
    pub life_tracked: usize,
}

impl EntityStateLayer {
    // ── 战斗子层（模型层；全部转移显式输入+journal） ─────────────────

    /// 推进共享 seq 并落战斗 journal 行（返回行 seq；同步实体末次 seq）。
    fn battle_journal_push(&mut self, entity: Option<EntityId>, op: BattleOp) -> u32 {
        let seq = self.seq.wrapping_add(1);
        self.seq = seq;
        if let Some(id) = entity {
            if let Some(st) = self.battle.get_mut(id.get() as usize) {
                st.last_battle_seq = seq;
            }
        }
        self.battle_journal.push(BattleJournalEntry { seq, op });
        seq
    }

    /// 战斗槽位借用（id 越界=None）。
    fn battle_slot(&self, id: EntityId) -> Option<&BattleUnitState> {
        self.battle.get(id.get() as usize)
    }

    /// 逐实体战斗状态（登记序；与仓实例同序）。
    pub fn battle_states(&self) -> &[BattleUnitState] {
        &self.battle
    }

    /// ID 直查战斗状态（未分配/越界 None）。
    pub fn battle_state(&self, id: EntityId) -> Option<&BattleUnitState> {
        self.battle_slot(id)
    }

    /// 战斗 journal（装配后为空；每条状态变化一行；seq 与审计 journal 全序）。
    pub fn battle_journal(&self) -> &[BattleJournalEntry] {
        &self.battle_journal
    }

    /// 战斗计数（HUD/快照面）。
    pub fn battle_counts(&self) -> BattleCounts {
        let mut c = BattleCounts::default();
        for st in &self.battle {
            match st.lifecycle {
                CombatLifecycle::Alive => {
                    c.alive += 1;
                    if st.life.is_some() {
                        c.life_tracked += 1;
                    }
                }
                CombatLifecycle::Dead => c.dead += 1,
                CombatLifecycle::Removed => c.removed += 1,
            }
        }
        c
    }

    /// 实体渲染消费面：Removed 态不再呈现在世（模型层——引擎移除语义未证，
    /// 渲染侧消费=读面；render 域接线归其单写者窗）。
    pub fn battle_present_in_world(&self, id: EntityId) -> Option<bool> {
        self.battle_slot(id)
            .map(|st| st.lifecycle != CombatLifecycle::Removed)
    }

    /// 初始化生命（显式输入；仅 Alive 态且未初始化——初值单次性=审计约定；
    /// 重复 init=拒绝，再设值走 [`Self::battle_set_life`]）。
    pub fn battle_init_life(
        &mut self,
        id: EntityId,
        life: f32,
        life_max: Option<f32>,
    ) -> Result<(), BattleReject> {
        let Some(st) = self.battle.get_mut(id.get() as usize) else {
            let r = BattleReject::UnknownEntity { id };
            self.battle_journal_push(
                None,
                BattleOp::Rejected {
                    entity: Some(id),
                    reason: r,
                },
            );
            return Err(r);
        };
        if st.lifecycle != CombatLifecycle::Alive {
            let r = BattleReject::NotAlive {
                id,
                lifecycle: st.lifecycle,
            };
            self.battle_journal_push(
                Some(id),
                BattleOp::Rejected {
                    entity: Some(id),
                    reason: r,
                },
            );
            return Err(r);
        }
        if st.life.is_some() {
            let r = BattleReject::LifeAlreadyInitialized { id };
            self.battle_journal_push(
                Some(id),
                BattleOp::Rejected {
                    entity: Some(id),
                    reason: r,
                },
            );
            return Err(r);
        }
        st.life = Some(life);
        st.life_max = life_max;
        self.battle_journal_push(
            Some(id),
            BattleOp::LifeInitialized {
                entity: id,
                life,
                life_max,
            },
        );
        Ok(())
    }

    /// 设置生命（SetWidgetLife/SetUnitState 数据面：原值承载不钳制；仅 Alive）。
    pub fn battle_set_life(
        &mut self,
        id: EntityId,
        value: f32,
    ) -> Result<LifeSetFace, BattleReject> {
        let Some(st) = self.battle.get_mut(id.get() as usize) else {
            let r = BattleReject::UnknownEntity { id };
            self.battle_journal_push(
                None,
                BattleOp::Rejected {
                    entity: Some(id),
                    reason: r,
                },
            );
            return Err(r);
        };
        if st.lifecycle != CombatLifecycle::Alive {
            let r = BattleReject::NotAlive {
                id,
                lifecycle: st.lifecycle,
            };
            self.battle_journal_push(
                Some(id),
                BattleOp::Rejected {
                    entity: Some(id),
                    reason: r,
                },
            );
            return Err(r);
        }
        let old = st.life;
        st.life = Some(value);
        self.battle_journal_push(
            Some(id),
            BattleOp::LifeSet {
                entity: id,
                old,
                new: value,
            },
        );
        Ok(LifeSetFace {
            entity: id,
            old,
            new: value,
        })
    }

    /// 施加伤害（UnitDamageTarget 数据面；amount=显式输入——结算公式未证；
    /// 生命下探钳制 0；**死亡判定=E-0247/crossnotify 证据驱动**：跌破
    /// 0.4f+0.005f 容差带进入〔DAT_6fb593e0〕∧零阻死观察者 ⇒ Dead+Killed 行
    /// ——见 [`death_gate_e0247`]；本口阻死输入缺省 false=产品缺省零阻）。
    pub fn battle_apply_damage(
        &mut self,
        source: Option<EntityId>,
        target: EntityId,
        amount: f32,
    ) -> Result<DamageFace, BattleReject> {
        self.battle_apply_damage_with_resist(source, target, amount, false)
    }

    /// 施加伤害（阻死观察者显式输入版——守卫再检体 FUN_6f470310 观察者链
    /// 命中=true 阻断死亡转移，生命保持；E-0247 crossnotify 未决① 收口面）。
    pub fn battle_apply_damage_with_resist(
        &mut self,
        source: Option<EntityId>,
        target: EntityId,
        amount: f32,
        resist_watcher: bool,
    ) -> Result<DamageFace, BattleReject> {
        if !amount.is_finite() || amount < 0.0 {
            let r = BattleReject::InvalidAmount { amount };
            self.battle_journal_push(
                Some(target),
                BattleOp::Rejected {
                    entity: Some(target),
                    reason: r,
                },
            );
            return Err(r);
        }
        let Some(st) = self.battle.get_mut(target.get() as usize) else {
            let r = BattleReject::UnknownEntity { id: target };
            self.battle_journal_push(
                None,
                BattleOp::Rejected {
                    entity: Some(target),
                    reason: r,
                },
            );
            return Err(r);
        };
        if st.lifecycle != CombatLifecycle::Alive {
            let r = BattleReject::NotAlive {
                id: target,
                lifecycle: st.lifecycle,
            };
            self.battle_journal_push(
                Some(target),
                BattleOp::Rejected {
                    entity: Some(target),
                    reason: r,
                },
            );
            return Err(r);
        }
        let Some(life_before) = st.life else {
            let r = BattleReject::LifeNotInitialized { id: target };
            self.battle_journal_push(
                Some(target),
                BattleOp::Rejected {
                    entity: Some(target),
                    reason: r,
                },
            );
            return Err(r);
        };
        let life_after = (life_before - amount).max(0.0);
        // E-0247 crossnotify+增补三 K-1：0.4f+0.005f 容差带进入判据
        // （DAT_6fb593e0）+阻死观察者门（守卫再检体 FUN_6f470310——≥1 支
        // 阻死即阻断）；armed 前提=旧值在上沿外（未决⑦ 滞回写方未证）；
        // [+0x5c]&0x100 已死防线=Alive 前置门（上方 lifecycle 检查同位承载）。
        let armed = life_before > DEATH_GATE_BAND_UPPER;
        let killed = death_gate_e0247(life_before, life_after, armed, resist_watcher)
            == DeathGateOutcome::Died;
        st.life = Some(life_after);
        if killed {
            st.lifecycle = CombatLifecycle::Dead;
        }
        self.battle_journal_push(
            Some(target),
            BattleOp::Damaged {
                entity: target,
                source,
                amount,
                life_before,
                life_after,
                killed,
            },
        );
        if killed {
            self.battle_journal_push(
                Some(target),
                BattleOp::Killed {
                    entity: target,
                    source,
                },
            );
        }
        Ok(DamageFace {
            entity: target,
            source,
            amount,
            life_before,
            life_after,
            killed,
        })
    }

    /// KillUnit 面（显式致死；仅 Alive；生命保持原值/None——引擎致死后的
    /// 生命域写法未取证）。
    pub fn battle_kill(
        &mut self,
        id: EntityId,
        source: Option<EntityId>,
    ) -> Result<EntityId, BattleReject> {
        let Some(st) = self.battle.get_mut(id.get() as usize) else {
            let r = BattleReject::UnknownEntity { id };
            self.battle_journal_push(
                None,
                BattleOp::Rejected {
                    entity: Some(id),
                    reason: r,
                },
            );
            return Err(r);
        };
        if st.lifecycle != CombatLifecycle::Alive {
            let r = BattleReject::NotAlive {
                id,
                lifecycle: st.lifecycle,
            };
            self.battle_journal_push(
                Some(id),
                BattleOp::Rejected {
                    entity: Some(id),
                    reason: r,
                },
            );
            return Err(r);
        }
        st.lifecycle = CombatLifecycle::Dead;
        self.battle_journal_push(Some(id), BattleOp::Killed { entity: id, source });
        Ok(id)
    }

    /// RemoveUnit 面（显式移除；Alive/Dead 均可入 Removed；Removed 再移除=拒绝）。
    pub fn battle_remove(&mut self, id: EntityId) -> Result<EntityId, BattleReject> {
        let Some(st) = self.battle.get_mut(id.get() as usize) else {
            let r = BattleReject::UnknownEntity { id };
            self.battle_journal_push(
                None,
                BattleOp::Rejected {
                    entity: Some(id),
                    reason: r,
                },
            );
            return Err(r);
        };
        if st.lifecycle == CombatLifecycle::Removed {
            let r = BattleReject::AlreadyRemoved { id };
            self.battle_journal_push(
                Some(id),
                BattleOp::Rejected {
                    entity: Some(id),
                    reason: r,
                },
            );
            return Err(r);
        }
        st.lifecycle = CombatLifecycle::Removed;
        // 移除即失去攻击目标面（目标侧绑定不回收——持有方显式重绑/清）。
        st.attack_target = None;
        self.battle_journal_push(Some(id), BattleOp::Removed { entity: id });
        Ok(id)
    }

    /// 绑定攻击目标（显式输入；攻击者与目标均须 Alive；覆盖旧绑定）。
    pub fn battle_bind_target(
        &mut self,
        attacker: EntityId,
        target: EntityId,
    ) -> Result<(), BattleReject> {
        // 两槽先只读校验（借用分阶段——写面最后一次性落地）。
        let attacker_lifecycle = match self.battle_slot(attacker) {
            None => {
                let r = BattleReject::UnknownEntity { id: attacker };
                self.battle_journal_push(
                    None,
                    BattleOp::Rejected {
                        entity: Some(attacker),
                        reason: r,
                    },
                );
                return Err(r);
            }
            Some(st) => st.lifecycle,
        };
        if attacker_lifecycle != CombatLifecycle::Alive {
            let r = BattleReject::NotAlive {
                id: attacker,
                lifecycle: attacker_lifecycle,
            };
            self.battle_journal_push(
                Some(attacker),
                BattleOp::Rejected {
                    entity: Some(attacker),
                    reason: r,
                },
            );
            return Err(r);
        }
        match self.battle_slot(target) {
            None => {
                let r = BattleReject::UnknownEntity { id: target };
                self.battle_journal_push(
                    None,
                    BattleOp::Rejected {
                        entity: Some(target),
                        reason: r,
                    },
                );
                return Err(r);
            }
            Some(st) if st.lifecycle != CombatLifecycle::Alive => {
                let r = BattleReject::TargetNotAlive {
                    target,
                    lifecycle: st.lifecycle,
                };
                self.battle_journal_push(
                    Some(attacker),
                    BattleOp::Rejected {
                        entity: Some(attacker),
                        reason: r,
                    },
                );
                return Err(r);
            }
            _ => {}
        }
        if let Some(a) = self.battle.get_mut(attacker.get() as usize) {
            a.attack_target = Some(target);
        }
        self.battle_journal_push(Some(attacker), BattleOp::TargetBound { attacker, target });
        Ok(())
    }

    /// 解绑攻击目标（无绑定=无操作行——清面幂等，零状态变化不落 journal）。
    pub fn battle_clear_target(&mut self, attacker: EntityId) {
        if let Some(st) = self.battle.get_mut(attacker.get() as usize) {
            if st.attack_target.take().is_some() {
                self.battle_journal_push(Some(attacker), BattleOp::TargetCleared { attacker });
            }
        }
    }
}

/// GameTick 战斗驱动窄接口实现（trait=crate::tick_consumers::BattleLayer；
/// u32 实体值 ↔ [`EntityId`] 换算在此收敛——tick 侧零依赖单向桥）。
impl crate::tick_consumers::BattleLayer for EntityStateLayer {
    fn battle_layer_init_life(
        &mut self,
        entity: u32,
        life: f32,
        life_max: Option<f32>,
    ) -> Result<(), &'static str> {
        self.battle_init_life(EntityId::new(entity), life, life_max)
            .map_err(|r| r.name())
    }

    fn battle_layer_set_life(&mut self, entity: u32, value: f32) -> Result<(), &'static str> {
        self.battle_set_life(EntityId::new(entity), value)
            .map(|_| ())
            .map_err(|r| r.name())
    }

    fn battle_layer_damage(
        &mut self,
        source: Option<u32>,
        target: u32,
        amount: f32,
    ) -> Result<bool, &'static str> {
        self.battle_apply_damage(source.map(EntityId::new), EntityId::new(target), amount)
            .map(|face| face.killed)
            .map_err(|r| r.name())
    }

    fn battle_layer_kill(&mut self, unit: u32, source: Option<u32>) -> Result<(), &'static str> {
        self.battle_kill(EntityId::new(unit), source.map(EntityId::new))
            .map(|_| ())
            .map_err(|r| r.name())
    }

    fn battle_layer_remove(&mut self, unit: u32) -> Result<(), &'static str> {
        self.battle_remove(EntityId::new(unit))
            .map(|_| ())
            .map_err(|r| r.name())
    }

    fn battle_layer_bind(&mut self, attacker: u32, target: u32) -> Result<(), &'static str> {
        self.battle_bind_target(EntityId::new(attacker), EntityId::new(target))
            .map_err(|r| r.name())
    }

    fn battle_layer_clear(&mut self, attacker: u32) {
        self.battle_clear_target(EntityId::new(attacker));
    }

    fn battle_layer_last_seq(&self) -> u32 {
        self.battle_journal.last().map_or(0, |e| e.seq)
    }
}
