//! 世界实体模型（E-0229 增补十二 消费·世界实体刀：有效对象定义→可审计实体实例；
//! 2026-11-14 实体实例化窗扩刀：地图放置记录→实体实例快照）。
//!
//! 证据（全部在库，纯消费零新取证）：
//! - `docs/evidence/e0229.md` 增补十二——有效定义查询=读侧组合（标准 SLK 值+
//!   地图修改覆盖；在库门 FUN_6f6d5740/键控 last-wins FUN_6f6c5990/原版相位先于
//!   修改相位 FUN_6f6e5ca0）；产品面=[`war3::objdb::UnitObjDb::effective_field`]；
//! - 记录头语义（事实X-1）：原版表={目标id,空}、修改表={基id,新id}——地图来源
//!   引用=[`war3::objdb::UnitObjDb::map_record`]（实体刀增补）；
//! - 字段映射=UnitMetaData 档系（事实W-1，267 行语料钉值）；
//! - **doo 放置面（本窗）**：勘误三读体 FUN_6f7567e0/写体 FUN_6f75b530 记录序
//!   +六图语料步长算术（v7=42B/v8=50B、尾区恒 8B 零）——e0229 消费注记六；
//!   解析面=[`war3::mapload::parse_doo_file`]。
//!
//! 模型链（任务书最小结构）：
//! - **ObjectDefinition**=地图对象表中的解析位（[`war3::objdb::MapRecordRef`]，
//!   由 store 的来源门承载：无地图记录的对象拒绝实例化）；
//! - **EntityTemplate**=对象 id×请求字段集的有效定义快照
//!   （[`EntityTemplate`]：逐字段 [`war3::objdb::EffectiveField`]
//!   =最终值+标准值+末次覆盖来源；跨实例共享、按下标复用）；
//! - **EntityInstance**=物化实体（[`EntityInstance`]：实体 ID+对象 id+来源
//!   〔对象数据表 [`EntitySource::ObjectTable`] 或放置记录
//!   [`EntitySource::Doo`]〕+模板引用+未决字段清单）。
//!
//! 边界（勿越，任务红线）：
//! 1. **放置快照=raw 字段承载（审计面），非世界放置语义**。doo 记录字段除
//!    type_id（读体插入键）外语义全部 UNPROVEN（见 [`PLACEMENT_PENDING_FIELDS`]），
//!    以 raw 透出不猜 x/y/z/角度/生命命名；vt+0x60 行读体内容语义与尾区
//!    （FUN_6f73a1d0/FUN_6f72f000 两体未逐体）沿留不解析。
//! 2. **零行为**：无战斗、寻路、动画、AI、世界推进——实体只有可审计的静态
//!    字段快照与查询接口（[`war3::entity_store::EntityStore`]）。
//! 3. **未决字段显式化**：[`TemplateField::Unresolved`] 承载
//!    [`war3::objdb::QueryError`] 全族（Profile 虚带/type2 读体/辅对施加/未知
//!    fourCC/未装载带——e0229 增补十二沿留面逐位对位），实例级
//!    [`EntityInstance::unresolved`] 汇总 fourCC 清单。
//! 4. Unset（行/列在档但格缺）=已解析值 [`war3::objdb::FieldValue::Unset`]，
//!    非 unresolved（引擎缺失默认值块 DAT_6fbb81d4/d8 族=消费面不复制）。
//! 5. 放置路径不接入 TickRuntime（稳定只读 API；消费归后续运行时窗）。
//!
//! 装载承载：本模块以 `war3::` 前缀书写、由 tests 域 `#[path]` 双编译承载
//! （未入 lib.rs——晋升归 GameTick 集成窗，届时须 `war3::`→`crate::` 前缀
//! 改写+lib.rs 注册，d27a5aed 教训在册）。

// 双编译承载（tests #[path]）：模块在测试 crate 内为私有 mod，跨测试目标的
// 部分使用面会触发 dead_code 误报——worldstart 先例整文件豁免（晋升 lib 后
// 本属性随之失效于公开面）。
#![allow(dead_code)]

use war3::mapload::DooRecord;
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

/// 放置来源文件名（读体 FUN_6f7567e0 的 war3map.doo 装载面——E-0229 勘误三）。
pub const PLACEMENT_SOURCE_FILE: &str = "war3map.doo";

/// 造物族标准带（CDestructableDB 0x6f6bf810 ctor 串；E-0229 七库标准带表）。
pub const DESTRUCTABLE_DATA_BAND: &str = "Units\\DestructableData";
/// 装饰族标准带（CDoodadDB 0x6f6bf8f0 ctor 串；E-0229 七库标准带表）。
pub const DOODAD_DATA_BAND: &str = "Doodads\\Doodads";

/// doo 放置面未决字段清单（raw 承载的语义空洞——逐位对位 e0229 勘误三/
/// 消费注记五·六；消费方=审计与后续取证窗口，不猜语义）。
pub const PLACEMENT_PENDING_FIELDS: [&str; 5] = [
    "variant=第二 u32（变体 id 语义 UNPROVEN）",
    "floats=七浮点逐字段语义（写体存记录 +0xc..+0x24）",
    "flags=1B 逐位语义（写体合成位 1|2|4）",
    "row_area=vt+0x60 行读体区内容（体未逐体）",
    "tail_word=尾 u32 语义（引擎存记录 +0x158）",
];

/// doo 类型族（放置记录 type_id 的定义域；语料钉值：造物带行
/// {ATtr,LTlt,WTtw,WTst,NTtw…}/装饰带行 {AOob…} 两带互斥）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DooFamily {
    /// 造物（destructable；Units\DestructableData 行）。
    Destructable,
    /// 装饰（doodad；Doodads\Doodads 行）。
    Doodad,
}

impl DooFamily {
    /// 标准带基名。
    pub fn band(self) -> &'static str {
        match self {
            DooFamily::Destructable => DESTRUCTABLE_DATA_BAND,
            DooFamily::Doodad => DOODAD_DATA_BAND,
        }
    }
}

/// doo 放置路径的定义命中（定义门通过证据；审计面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DooDefinitionRef {
    /// 标准族带行在档（事实X-1 描述符↔工厂映射的库侧对应物）。
    FamilyBand(DooFamily),
    /// 地图对象档记录（.w3b/.w3d 双表解析位——自定义类型；事实X-1）。
    MapObject {
        ext: &'static str,
        record: MapRecordRef,
    },
}

/// 放置原始字段快照（doo 记录 raw——见 [`PLACEMENT_PENDING_FIELDS`]，
/// 除记录位外零语义断言）。
#[derive(Debug, Clone, PartialEq)]
pub struct PlacementFields {
    /// 第二 u32 raw。
    pub variant: u32,
    /// 七浮点 raw（写体序）。
    pub floats: [f32; 7],
    /// 1B 旗标 raw（v>5）。
    pub flags: u8,
    /// vt 行区 raw（v>6：v7=1B/v8=9B）。
    pub row_area: Box<[u8]>,
    /// 尾 u32 raw（v>3）。
    pub tail_word: u32,
}

impl From<&DooRecord> for PlacementFields {
    fn from(r: &DooRecord) -> Self {
        PlacementFields {
            variant: r.variant,
            floats: r.floats,
            flags: r.flags,
            row_area: r.row_area.clone(),
            tail_word: r.tail_word,
        }
    }
}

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

/// 实体来源（两路径分流：对象数据表=w3u 族双表；放置记录=war3map.doo）。
#[derive(Debug, Clone, PartialEq)]
pub enum EntitySource {
    /// 对象数据表来源（w3u 族文件双表解析位+扩展名）。
    ObjectTable {
        record: MapRecordRef,
        ext: &'static str,
    },
    /// 放置记录来源（war3map.doo 记录位；位置原始字段快照+定义命中）。
    Doo {
        /// 定义门通过证据（族带行/地图对象档记录）。
        definition: DooDefinitionRef,
        /// doo 记录序下标。
        record_index: usize,
        /// 原始字段快照（raw 承载）。
        fields: Box<PlacementFields>,
    },
}

/// 实体实例（有效定义/放置记录的物化；静态审计对象，无行为面）。
#[derive(Debug, Clone, PartialEq)]
pub struct EntityInstance {
    /// 实体 ID（store 分配，稳定锚）。
    pub entity_id: EntityId,
    /// 对象 id（=模板 `obj_id`；doo 路径=记录 type_id）。
    pub obj_id: [u8; 4],
    /// 来源（两路径；见 [`EntitySource`]）。
    pub source: EntitySource,
    /// 模板引用（字段面单一源；doo 路径=零字段模板）。
    pub template_id: TemplateId,
    /// 未决字段 fourCC 清单（与模板 Unresolved 态同步；doo 路径恒空——
    /// 其未决面在 [`PLACEMENT_PENDING_FIELDS`]）。
    pub unresolved: Box<[u32]>,
}

impl EntityInstance {
    /// 来源文件投影（w3u 路径=扩展名；doo 路径=[`PLACEMENT_SOURCE_FILE`]）。
    pub fn source_file(&self) -> &'static str {
        match &self.source {
            EntitySource::ObjectTable { ext, .. } => ext,
            EntitySource::Doo { .. } => PLACEMENT_SOURCE_FILE,
        }
    }

    /// 对象表来源投影（w3u 路径 Some；doo 路径 None）。
    pub fn map_source(&self) -> Option<MapRecordRef> {
        match &self.source {
            EntitySource::ObjectTable { record, .. } => Some(*record),
            EntitySource::Doo { .. } => None,
        }
    }

    /// 来源相位投影（原版表/修改表；w3u 路径）。
    pub fn source_table(&self) -> Option<ModTable> {
        self.map_source().map(|r| r.table)
    }

    /// 放置原始字段投影（doo 路径）。
    pub fn placement_fields(&self) -> Option<&PlacementFields> {
        match &self.source {
            EntitySource::ObjectTable { .. } => None,
            EntitySource::Doo { fields, .. } => Some(fields),
        }
    }
}

/// 实例化失败（w3u 路径：来源门与定义门两段分流）。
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

/// 放置路径实例化失败（doo 两段门）。
#[derive(Debug, Clone, PartialEq)]
pub enum PlacementError {
    /// 来源门：放置记录下标越界（doo 记录区外）。
    NoPlacementRecord { index: usize, count: usize },
    /// 定义门：类型在造物/装饰标准带与地图对象档（.w3b/.w3d）均不可解析。
    UnknownObject {
        id: [u8; 4],
        /// 全部已查询未命中的定义域清单。
        missing: Vec<&'static str>,
    },
}

impl PlacementError {
    /// 失败原因短述（审计面）。
    pub fn reason(&self) -> &'static str {
        match self {
            PlacementError::NoPlacementRecord { .. } => "放置记录不存在（来源门）",
            PlacementError::UnknownObject { .. } => "类型定义域全缺（定义门）",
        }
    }
}
