//! 实体仓与查询接口（E-0229 增补十二 消费·世界实体刀；GameTick 前置稳定面；
//! 2026-11-14 实体实例化窗：增 doo 放置路径）。
//!
//! 消费链两路：
//! - **对象数据表路径**：`UnitObjDb::effective_field`（有效定义）×地图对象双表
//!   （来源门 [`war3::objdb::UnitObjDb::map_record`]）→
//!   [`EntityStore::instantiate`] 物化。两段门序：
//!   1. **来源门**：对象必须在地图 war3map.w3u 双表有记录（原版表 +0 键/修改表
//!      +4 键——事实X-1）→ 否则 [`InstantiateError::NoMapSource`]；
//!   2. **定义门**：对象/其基在标准五带可解析（在库门
//!      [`war3::objdb::UnitObjDb::library_gate`]）→ 否则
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
//!
//! 查询面（后续 GameTick 的稳定消费接口）：[`Self::entity`]（ID 直查）/
//! [`Self::entities`]（全量迭代）/ [`Self::by_object`]（对象 id 反查实例集）/
//! [`Self::field`]（实体×字段→绑定）/ [`Self::template`]（模板审计）。快照语义：
//! 字段在实例化时点解析入模板，仓内不再回查库/地图——装载期一致性单一时点。
//!
//! 边界：零行为（战斗/寻路/动画/AI/世界推进不实现）；doo 放置面=raw 快照
//! （`world_entities` 模块文档边界 1·5；不接入 TickRuntime）。
//!
//! 装载承载：tests 域 `#[path]` 双编译（同 `world_entities`；晋升前缀改写
//! 规则在彼模块文档）。

// 双编译承载（tests #[path]）：同 world_entities——dead_code 跨目标误报豁免。
#![allow(dead_code)]

use std::collections::HashMap;
use std::io;

use crate::world_entities::{
    DooDefinitionRef, DooFamily, EntityId, EntityInstance, EntitySource, EntityTemplate,
    InstantiateError, PlacementError, PlacementFields, TemplateField, TemplateId,
    ENTITY_SOURCE_EXT,
};
use war3::mapload::DooFile;
use war3::objdata::W3uFile;
use war3::objdb::{EffectChain, QueryError, StdBand, UnitObjDb};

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
#[derive(Debug, Default)]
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

    /// 模板解析/复用+实例登记（两路径共享尾段；来源/绑定由路径闭包构造——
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
