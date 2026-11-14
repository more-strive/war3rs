//! 世界实体模型（E-0229 增补十二 消费·世界实体刀：有效对象定义→可审计实体实例）。
//!
//! 证据（全部在库，纯消费零新取证）：
//! - `docs/evidence/e0229.md` 增补十二——有效定义查询=读侧组合（标准 SLK 值+
//!   地图修改覆盖；在库门 FUN_6f6d5740/键控 last-wins FUN_6f6c5990/原版相位先于
//!   修改相位 FUN_6f6e5ca0）；产品面=[`war3::objdb::UnitObjDb::effective_field`]；
//! - 记录头语义（事实X-1）：原版表={目标id,空}、修改表={基id,新id}——地图来源
//!   引用=[`war3::objdb::UnitObjDb::map_record`]（本刀增补）；
//! - 字段映射=UnitMetaData 档系（事实W-1，267 行语料钉值）。
//!
//! 模型链（任务书最小结构）：
//! - **ObjectDefinition**=地图对象表中的解析位（[`war3::objdb::MapRecordRef`]，
//!   由 store 的来源门承载：无地图记录的对象拒绝实例化）；
//! - **EntityTemplate**=对象 id×请求字段集的有效定义快照
//!   （[`EntityTemplate`]：逐字段 [`war3::objdb::EffectiveField`]
//!   =最终值+标准值+末次覆盖来源；跨实例共享、按下标复用）；
//! - **EntityInstance**=物化实体（[`EntityInstance`]：实体 ID+对象 id+地图来源
//!   引用+模板引用+未决字段清单）。
//!
//! 边界（勿越，任务红线）：
//! 1. **实例化=有效定义的物化（审计面），非世界放置**。真实放置来源
//!    war3map.doo（E-0229 增补十二勘误三：读体 FUN_6f7567e0/写体 FUN_6f75b530）
//!    的记录推进被 **vt+0x60 行读体（未逐体）阻塞**——本模型不消费 doo 字节，
//!    放置来源面沿留（本刀未决项在册）；亦不承载位置/朝向等放置语义。
//! 2. **零行为**：无战斗、寻路、动画、AI、世界推进——实体只有可审计的静态
//!    字段快照与查询接口（[`war3::entity_store::EntityStore`]）。
//! 3. **未决字段显式化**：[`TemplateField::Unresolved`] 承载
//!    [`war3::objdb::QueryError`] 全族（Profile 虚带/type2 读体/辅对施加/未知
//!    fourCC/未装载带——e0229 增补十二沿留面逐位对位），实例级
//!    [`EntityInstance::unresolved`] 汇总 fourCC 清单。
//! 4. Unset（行/列在档但格缺）=已解析值 [`war3::objdb::FieldValue::Unset`]，
//!    非 unresolved（引擎缺失默认值块 DAT_6fbb81d4/d8 族=消费面不复制）。
//!
//! 装载承载：本模块以 `war3::` 前缀书写、由 tests 域 `#[path]` 双编译承载
//! （未入 lib.rs——晋升归 GameTick 集成窗，届时须 `war3::`→`crate::` 前缀
//! 改写+lib.rs 注册，d27a5aed 教训在册）。

use war3::objdb::{EffectiveField, MapRecordRef, ModTable, QueryError};

/// 实体 ID（store 单调分配；审计与查询的稳定锚）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntityId(u32);

impl EntityId {
    /// 内部构造（分配单一源=[`war3::entity_store::EntityStore`]）。
    pub(crate) fn new(v: u32) -> Self {
        EntityId(v)
    }

    /// 原始值（审计面）。
    pub fn get(self) -> u32 {
        self.0
    }
}

/// 模板 ID（同对象 id×同字段集的模板共享复用）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TemplateId(u32);

impl TemplateId {
    pub(crate) fn new(v: u32) -> Self {
        TemplateId(v)
    }

    /// 原始值（审计面）。
    pub fn get(self) -> u32 {
        self.0
    }
}

/// 实体来源扩展名（单位族=war3map.w3u；描述符表 rec0，事实E-0229 增补2-A）。
pub const ENTITY_SOURCE_EXT: &str = ".w3u";

/// 语料钉值字段样例集（验收面；每项对位 e0229 增补十二语料锚）：
/// - `uhpm`→HP/UnitBalance/int（W-1 语料样例；Human01 hC01 420→1000）；
/// - `umvs`→spd/UnitBalance/int（Human01 nC00=200）；
/// - `ua1b`→dmgplus1/UnitWeapons/int（Human01 hC01 11→1）；
/// - `uabi`→abilList/UnitAbilities/string（Human01 hfoo 原版表=空串）；
/// - `uhab`→heroAbilList/UnitAbilities（hfoo 单位带唯一未写格=Unset 钉值）；
/// - `unam`→Name/Profile（虚带样例=未决字段面）。
pub const UNIT_PINNED_FIELDS: [u32; 6] = [
    u32::from_le_bytes(*b"uhpm"),
    u32::from_le_bytes(*b"umvs"),
    u32::from_le_bytes(*b"ua1b"),
    u32::from_le_bytes(*b"uabi"),
    u32::from_le_bytes(*b"uhab"),
    u32::from_le_bytes(*b"unam"),
];

/// 模板字段绑定（请求字段的解析结局两态）。
#[derive(Debug, Clone, PartialEq)]
pub enum TemplateField {
    /// 有效定义（最终值+标准值+末次覆盖来源；Unset 亦在此态）。
    Effective(EffectiveField),
    /// 未决/失败面（QueryError 全族——e0229 沿留面逐位对位）。
    Unresolved(QueryError),
}

/// 实体模板（对象 id×字段集的有效定义快照；跨实例共享）。
#[derive(Debug, Clone, PartialEq)]
pub struct EntityTemplate {
    /// 对象 id（查询键）。
    pub obj_id: [u8; 4],
    /// 基 id（修改表对象=+0 基；标准/原版表对象=自身——事实X-1）。
    pub base_id: [u8; 4],
    /// 请求字段集（模板签名=签名序即字段序）。
    pub fields: Box<[u32]>,
    /// 逐字段绑定（与 `fields` 同序）。
    pub bindings: Box<[TemplateField]>,
}

impl EntityTemplate {
    /// 按字段查绑定（模板内二分不引入——字段集小，线性；查询稳定面归
    /// [`war3::entity_store::EntityStore::field`]）。
    pub fn binding(&self, fourcc: u32) -> Option<&TemplateField> {
        self.fields
            .iter()
            .position(|&f| f == fourcc)
            .map(|i| &self.bindings[i])
    }

    /// 未决字段 fourCC 清单（Unresolved 态汇总）。
    pub fn unresolved_fields(&self) -> Vec<u32> {
        self.fields
            .iter()
            .zip(self.bindings.iter())
            .filter_map(|(&f, b)| matches!(b, TemplateField::Unresolved(_)).then_some(f))
            .collect()
    }
}

/// 实体实例（有效定义的物化；静态审计对象，无行为面）。
#[derive(Debug, Clone, PartialEq)]
pub struct EntityInstance {
    /// 实体 ID（store 分配，稳定锚）。
    pub entity_id: EntityId,
    /// 对象 id（=模板 `obj_id`）。
    pub obj_id: [u8; 4],
    /// 地图来源引用（ObjectDefinition 位相：双表解析位+基 id）。
    pub source: MapRecordRef,
    /// 来源扩展名（[`ENTITY_SOURCE_EXT`] 单一源）。
    pub source_ext: &'static str,
    /// 模板引用（字段面单一源）。
    pub template_id: TemplateId,
    /// 未决字段 fourCC 清单（与模板 Unresolved 态同步）。
    pub unresolved: Box<[u32]>,
}

impl EntityInstance {
    /// 来源相位便捷投影（原版表/修改表）。
    pub fn source_table(&self) -> ModTable {
        self.source.table
    }
}

/// 实例化失败（来源门与定义门两段分流）。
#[derive(Debug, Clone, PartialEq)]
pub enum InstantiateError {
    /// 对象无地图记录（纯标准库对象——任务红线：只实例化有明确地图来源的
    /// 实体；如 Booty Bay 零 w3u 会话中的任何对象）。
    NoMapSource([u8; 4]),
    /// 对象/其基五带全缺（在库门 [`war3::objdb::UnitObjDb::library_gate`]；
    /// 引擎口径=FUN_6f64e810 UnitUI 缺致命 miss 的带级镜像）。
    UnknownObject {
        id: [u8; 4],
        missing_bands: Vec<&'static str>,
    },
}

impl InstantiateError {
    /// 失败原因短述（审计面）。
    pub fn reason(&self) -> &'static str {
        match self {
            InstantiateError::NoMapSource(_) => "对象无地图记录（来源门）",
            InstantiateError::UnknownObject { .. } => "对象五带全缺（定义门）",
        }
    }
}
