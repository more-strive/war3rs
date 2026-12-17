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
    id_base: u32,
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

    /// 脚本单位与地图预放置实例共用场景和选集，须使用不相交的产品 ID。
    pub(crate) fn for_script_units() -> Self {
        Self {
            id_base: 1 << 31,
            ..Self::default()
        }
    }

    fn index_of(&self, id: EntityId) -> Option<usize> {
        let index = id.get().checked_sub(self.id_base)? as usize;
        (index < self.instances.len()).then_some(index)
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
        assert!(
            self.instances.len() < (1 << 31),
            "entity ID range exhausted"
        );
        let entity_id = EntityId::new(self.id_base + self.instances.len() as u32);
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
        self.instances.get(self.index_of(id)?)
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
        let st = self.states.get_mut(self.store.index_of(id)?)?;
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
        self.states.get(self.store.index_of(id)?)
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

// ── 子模块注记：战斗生命周期子层（native 锚、死亡判定门、战斗类型与层方法）成文件；实体仓、放置域与状态层核心留根 ──
mod battle;

pub use battle::*;
