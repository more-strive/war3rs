//! 实体仓与查询接口（E-0229 增补十二 消费·世界实体刀；GameTick 前置稳定面）。
//!
//! 消费链：`UnitObjDb::effective_field`（有效定义）×地图对象双表（来源门
//! [`war3::objdb::UnitObjDb::map_record`]）→ [`EntityStore::instantiate`]
//! 物化 [`crate::world_entities::EntityInstance`]。两段门序：
//! 1. **来源门**：对象必须在地图 war3map.w3u 双表有记录（原版表 +0 键/修改表
//!    +4 键——事实X-1）→ 否则 [`InstantiateError::NoMapSource`]；
//! 2. **定义门**：对象/其基在标准五带可解析（在库门
//!    [`war3::objdb::UnitObjDb::library_gate`]）→ 否则
//!    [`InstantiateError::UnknownObject`]。
//!
//! 查询面（后续 GameTick 的稳定消费接口）：[`Self::entity`]（ID 直查）/
//! [`Self::entities`]（全量迭代）/ [`Self::by_object`]（对象 id 反查实例集）/
//! [`Self::field`]（实体×字段→绑定）/ [`Self::template`]（模板审计）。快照语义：
//! 字段在实例化时点解析入模板，仓内不再回查库/地图——装载期一致性单一时点。
//!
//! 边界：零行为（战斗/寻路/动画/AI/世界推进不实现）；doo 放置面沿留
//! （vt+0x60 行读体未逐体——见 `world_entities` 模块文档第 1 条）。
//!
//! 装载承载：tests 域 `#[path]` 双编译（同 `world_entities`；晋升前缀改写
//! 规则在彼模块文档）。

use std::collections::HashMap;

use crate::world_entities::{
    EntityId, EntityInstance, EntityTemplate, InstantiateError, TemplateField, TemplateId,
    ENTITY_SOURCE_EXT,
};
use war3::objdata::W3uFile;
use war3::objdb::{QueryError, UnitObjDb};

fn id4(b: &[u8]) -> [u8; 4] {
    let mut out = [0u8; 4];
    for (i, x) in b.iter().take(4).enumerate() {
        out[i] = *x;
    }
    out
}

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

    /// 物化一个实体（两段门→模板解析/复用→实例登记）。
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

        // 模板解析/复用（同对象 id×同字段签名共享；值确定故键即内容）。
        let obj = id4(obj_id);
        let sig: Box<[u32]> = Box::from(fields);
        let template_id = match self.template_index.get(&(obj, sig.clone())) {
            Some(&tid) => tid,
            None => {
                let bindings = fields
                    .iter()
                    .map(|&f| match db.effective_field(obj_id, f, map) {
                        Ok(eff) => TemplateField::Effective(eff),
                        Err(e) => TemplateField::Unresolved(e),
                    })
                    .collect::<Box<_>>();
                let tpl = EntityTemplate {
                    obj_id: obj,
                    base_id: source.base_id,
                    fields: sig.clone(),
                    bindings,
                };
                let tid = TemplateId::new(self.templates.len() as u32);
                self.templates.push(tpl);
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
            source,
            source_ext: ENTITY_SOURCE_EXT,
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
