//! 世界实体模型（E-0229 增补十二 消费·世界实体刀：有效对象定义→可审计实体实例；
//! 2026-11-14 实体实例化窗扩刀：地图放置记录→实体实例快照；2026-11-16 实体
//! 状态层第一轮：[`EntityStateSnapshot`] 审计模型——GameTick 消费单元；第二轮：
//! [`EngineFlatId`] 引擎平铺 id 观察位——E-0231 z2 族4 通知域身份键）。
//!
//! 证据（全部在库，纯消费零新取证）：
//! - `docs/evidence/e0229.md` 增补十二——有效定义查询=读侧组合（标准 SLK 值+
//!   地图修改覆盖；在库门 FUN_6f6d5740/键控 last-wins FUN_6f6c5990/原版相位先于
//!   修改相位 FUN_6f6e5ca0）；产品面=[`crate::objdb::UnitObjDb::effective_field`]；
//! - 记录头语义（事实X-1）：原版表={目标id,空}、修改表={基id,新id}——地图来源
//!   引用=[`crate::objdb::UnitObjDb::map_record`]（实体刀增补）；
//! - 字段映射=UnitMetaData 档系（事实W-1，267 行语料钉值）；
//! - **doo 放置面（本窗）**：勘误三读体 FUN_6f7567e0/写体 FUN_6f75b530 记录序
//!   +六图语料步长算术（v7=42B/v8=50B、尾区恒 8B 零）——e0229 消费注记六；
//!   解析面=[`crate::mapload::parse_doo_file`]。
//!
//! 模型链（任务书最小结构）：
//! - **ObjectDefinition**=地图对象表中的解析位（[`crate::objdb::MapRecordRef`]，
//!   由 store 的来源门承载：无地图记录的对象拒绝实例化）；
//! - **EntityTemplate**=对象 id×请求字段集的有效定义快照
//!   （[`EntityTemplate`]：逐字段 [`crate::objdb::EffectiveField`]
//!   =最终值+标准值+末次覆盖来源；跨实例共享、按下标复用）；
//! - **EntityInstance**=物化实体（[`EntityInstance`]：实体 ID+对象 id+来源
//!   〔对象数据表 [`EntitySource::ObjectTable`]、放置记录
//!   [`EntitySource::Doo`] 或脚本工厂 [`EntitySource::ScriptUnit`]〕+模板
//!   引用+未决字段清单）。
//!
//! 第三源（脚本工厂路径，2026-11-17 W2 线D 世界成型消费刀=U-B6 ScriptCall
//! 源扩展）：JASS `CreateUnit`/`CreateUnitAtLoc` 工厂调用面（E-0253 §3——
//! 玩家解析→工厂 FUN_6f630f20→句柄注册）落世界=melee 图单位放置权威
//! （Booty Bay 59 单位=脚本序=units.doo 对拍同值）。放置事实（owner/x/y/
//! face）=[`ScriptUnitFacts`] 契约级直证（E-0250 C1 UnitState 快照域）；
//! 有效定义快照（objdb 五带）未集成=沿留（模板=零字段共享，doo 同形）。
//!
//! 边界（勿越，任务红线）：
//! 1. **放置快照=具名字段承载（审计面），非世界放置语义**。doo 记录字段
//!    已按 E-0229 增补十三 事实E-2 全部具名（变体/坐标/高度/旋转/缩放/旗标
//!    位构成/生命% /记录序号——2026-11-16 消费刀改形，锚表=
//!    [`PLACEMENT_FIELD_NAMING`]）；**剩余语义空洞**（v8 条目表落地形态/条目
//!    对内容/per-type 上限列映射/flags 高位/尾段条目业务）仍在
//!    [`PLACEMENT_PENDING_FIELDS`] 承载，不猜。
//! 2. **零行为**：无战斗、寻路、动画、AI、世界推进——实体只有可审计的静态
//!    字段快照与查询接口（[`crate::entity_store::EntityStore`]）。
//! 3. **未决字段显式化**：[`TemplateField::Unresolved`] 承载
//!    [`crate::objdb::QueryError`] 全族（Profile 虚带/type2 读体/辅对施加/未知
//!    fourCC/未装载带——e0229 增补十二沿留面逐位对位），实例级
//!    [`EntityInstance::unresolved`] 汇总 fourCC 清单。
//! 4. Unset（行/列在档但格缺）=已解析值 [`crate::objdb::FieldValue::Unset`]，
//!    非 unresolved（引擎缺失默认值块 DAT_6fbb81d4/d8 族=消费面不复制）。
//! 5. 放置路径不接入 TickRuntime（稳定只读 API；消费归后续运行时窗）。

use crate::mapload::DooRecord;
use crate::objdb::{EffectiveField, MapRecordRef, ModTable, QueryError};

/// 实体 ID（store 单调分配；审计与查询的稳定锚）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntityId(u32);

impl EntityId {
    /// 原始值构造（审计面：越界查询等测试形态；正常分配单一源=
    /// [`crate::entity_store::EntityStore`]）。
    pub fn new(v: u32) -> Self {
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
    /// 原始值构造（审计面，同 [`EntityId::new`] 口径）。
    pub fn new(v: u32) -> Self {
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

/// 脚本工厂来源名（CreateUnit/CreateUnitAtLoc 调用面宿主=地图脚本
/// war3map.j——E-0253 §13 StartingUnits 链；来源审计名，非文件读取面）。
pub const SCRIPT_UNIT_SOURCE_FILE: &str = "war3map.j";

/// 造物族标准带（CDestructableDB 0x6f6bf810 ctor 串；E-0229 七库标准带表）。
pub const DESTRUCTABLE_DATA_BAND: &str = "Units\\DestructableData";
/// 装饰族标准带（CDoodadDB 0x6f6bf8f0 ctor 串；E-0229 七库标准带表）。
pub const DOODAD_DATA_BAND: &str = "Doodads\\Doodads";

/// doo 放置面**剩余**语义空洞清单（2026-11-16 消费刀重整——E-0229 增补十三
/// 事实E-2 五项全部具名后，原 PLACEMENT_PENDING_FIELDS 的五个 raw 空洞迁入
/// [`PLACEMENT_FIELD_NAMING`]；本清单只承载仍 UNPROVEN 的面，消费方=审计与
/// 后续取证窗口，不猜语义）。
pub const PLACEMENT_PENDING_FIELDS: [&str; 5] = [
    "v8行区条目表落地形态=条目数>0语料零样本（沿留取证）",
    "行区条目对内容语义=n×(u32,u32)业务域未取",
    "per-type上限/缩放区间SLK列映射=vt+0xdc/0x110..0x118未逐体（增补十三未决16）",
    "flags高位语义=位3..7沿留（位0/1/2已具名=事实E-2）",
    "尾段条目业务语义=CImVector<NTempest>id键控附加段（增补十三未决20）",
];

/// doo 放置字段具名锚表（E-0229 增补十三 事实E-2 逐字段；机器可核对的审计
/// 面——与 [`PLACEMENT_PENDING_FIELDS`] 互补成「已名/未决」两清单；语料值域
/// 权威=`evidence/summaries/e0229-doo-corpus-vtdoo.txt`）。
pub const PLACEMENT_FIELD_NAMING: [&str; 10] = [
    "variant=变体选择（−1/越上限→随机；语料0..9）",
    "f0=放置坐标x（世界单位）",
    "f1=放置坐标y",
    "f2=高度z（地形采样重算门=flags&4）",
    "f3=旋转角（弧度/度双制：−1→128.0、整值×π/180）",
    "f4=缩放x（per-type随机区间钳制）",
    "f5=缩放y（−1→镜像x）",
    "f6=缩放z（−1→镜像x）",
    "行区首字节=生命值百分比[0,100]（装饰0xff=无生命哨兵）",
    "尾u32=记录序号（唯一id；语料uniq=count非连续）",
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

/// 放置字段快照（doo 记录具名改形——E-0229 增补十三 事实E-2 消费，
/// 2026-11-16；剩余未决面=[`PLACEMENT_PENDING_FIELDS`]，已名锚=
/// [`PLACEMENT_FIELD_NAMING`]）。
#[derive(Debug, Clone, PartialEq)]
pub struct PlacementFields {
    /// 变体选择 raw（==0xffffffff ∨ ≥per-type 上限→引擎随机；上限列未装载
    /// 沿留；语料值域 0..9）。
    pub variant: u32,
    /// 七浮点定名（坐标 x/y/高度 z/旋转角/缩放三轴——事实E-2 表；
    /// raw 面=[`crate::mapload::DooPlacement::as_raw`]）。
    pub placement: crate::mapload::DooPlacement,
    /// 旗标位构成 raw（读侧位2=跳过高度重算；写侧合成位0/1/2 已具名=
    /// 事实E-2；高位沿留）。
    pub flags: u8,
    /// vt+0x60 行区（首字节=生命值百分比 [0,100]；v>7 条目表——事实C-2/E-2）。
    pub row: crate::mapload::DooRowArea,
    /// 记录序号（唯一 id；引擎存 rec+0x158——语料 uniq=count 非连续）。
    pub tail_word: u32,
}

impl From<&DooRecord> for PlacementFields {
    fn from(r: &DooRecord) -> Self {
        PlacementFields {
            variant: r.variant,
            placement: r.placement,
            flags: r.flags,
            row: r.row.clone(),
            tail_word: r.tail_word,
        }
    }
}

/// 脚本工厂放置事实（JASS `CreateUnit`/`CreateUnitAtLoc` 调用形五域——
/// E-0253 §3 契约级直证+E-0250 C1 UnitState 快照域；契约级=引擎对象域语义，
/// 非产品实现指令）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScriptUnitFacts {
    /// JASS 单位句柄（`FUN_6f2651d0(unit,0)` 幂等注册——E-0211 增补Y；
    /// 产品=UNIT_HANDLE_BASE 分域，引擎句柄值基 0x100000 域不混同）。
    pub handle: i32,
    /// owner 玩家槽（CUnit+0x30 owner 对象——E-0250 事实C；GetOwningPlayer
    /// vt+0xec→`FUN_6f1c3330` 槽位句柄化——E-0253 §3；产品=槽 index）。
    pub owner: i32,
    /// 放置 x（位置提供者 +0x70——E-0250 事实B；f32 世界单位，1 格=128.0）。
    pub x: f32,
    /// 放置 y（位置提供者 +0x74——E-0250 事实B）。
    pub y: f32,
    /// 朝向（CreateUnit face 实参——`FUN_6f0527e0` real 装载，E-0211Y/
    /// E-0251 n 互证；产品=度域原值；doo rotation=弧度双表示对偶）。
    pub face: f32,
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
    /// [`crate::entity_store::EntityStore::field`]）。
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

/// 实体来源（三路径分流：对象数据表=w3u 族双表；放置记录=war3map.doo；
/// 脚本工厂=JASS CreateUnit 调用面——三源「另立面」不混同）。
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
    /// 脚本工厂来源（JASS CreateUnit/CreateUnitAtLoc——脚本造单位落世界，
    /// U-B6 ScriptCall 源扩展；放置事实=[`ScriptUnitFacts`] 契约级直证）。
    ScriptUnit {
        /// 调用形五域事实（handle/owner/x/y/face）。
        facts: ScriptUnitFacts,
    },
}

/// 实体实例（有效定义/放置记录的物化；静态审计对象，无行为面）。
#[derive(Debug, Clone, PartialEq)]
pub struct EntityInstance {
    /// 实体 ID（store 分配，稳定锚）。
    pub entity_id: EntityId,
    /// 对象 id（=模板 `obj_id`；doo 路径=记录 type_id）。
    pub obj_id: [u8; 4],
    /// 来源（三路径；见 [`EntitySource`]）。
    pub source: EntitySource,
    /// 模板引用（字段面单一源；doo 路径=零字段模板）。
    pub template_id: TemplateId,
    /// 未决字段 fourCC 清单（与模板 Unresolved 态同步；doo 路径恒空——
    /// 其未决面在 [`PLACEMENT_PENDING_FIELDS`]）。
    pub unresolved: Box<[u32]>,
}

impl EntityInstance {
    /// 来源文件投影（w3u 路径=扩展名；doo 路径=[`PLACEMENT_SOURCE_FILE`]；
    /// 脚本工厂路径=[`SCRIPT_UNIT_SOURCE_FILE`]）。
    pub fn source_file(&self) -> &'static str {
        match &self.source {
            EntitySource::ObjectTable { ext, .. } => ext,
            EntitySource::Doo { .. } => PLACEMENT_SOURCE_FILE,
            EntitySource::ScriptUnit { .. } => SCRIPT_UNIT_SOURCE_FILE,
        }
    }

    /// 对象表来源投影（w3u 路径 Some；doo/脚本工厂路径 None）。
    pub fn map_source(&self) -> Option<MapRecordRef> {
        match &self.source {
            EntitySource::ObjectTable { record, .. } => Some(*record),
            EntitySource::Doo { .. } => None,
            EntitySource::ScriptUnit { .. } => None,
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
            EntitySource::ScriptUnit { .. } => None,
        }
    }

    /// 脚本工厂放置事实投影（ScriptUnit 路径）。
    pub fn script_unit_facts(&self) -> Option<&ScriptUnitFacts> {
        match &self.source {
            EntitySource::ObjectTable { .. } | EntitySource::Doo { .. } => None,
            EntitySource::ScriptUnit { facts } => Some(facts),
        }
    }
}

// ===== 实体状态层模型（2026-11-16 第一轮：EntityStateSnapshot+审计面） =====
//
// 任务口径：把放置/定义物化产物变成 GameTick 可消费的实体状态层。证据约束：
// - 静态面=E-0229 增补十二（模板有效定义+Unresolved 保持）×勘误三/消费注记
//   五·六（doo raw 承载、语义未决清单）——快照只投影既有物化事实；
// - 审计面=**我方审计承载，非引擎语义断言**：E-0231 事实G 的 GAME_TICK 下游
//   链止于定时器管理器域四步（族对业务未开=新沿留 1），**实体不在这条链上**
//   ——`TickObserved` 是消费方打审计戳的形状，不是「引擎 tick 逐实体推进」
//   的复刻；时戳口径=world_runtime `ts_ms: i32` 显式输入零墙钟。

/// 引擎平铺 id（E-0231 z2 族4 通知域的实体身份键——模型输入承载）。
///
/// 证据锚（e0231.md 增补十七 z 轮定谳 2）：分发器 `FUN_6f0fa680` 平铺 id
/// 位集扇出（`[this+0x98]` dword 位掩码×`[this+0xa8]` 组数→逐置位位
/// `FUN_6f0fa7b0(组×32+位)`）；通知域 `[this+0x28]` per-id 槽头=24 位 next+
/// 8 位 tag、节点表 `[this+0x78]` stride 8（tag 0x01<<24=实体对象在场/
/// 0x02<<24=无实体，代数对 +0x38/+0x3c）、链终止 0xffffff、`[+0xB4]` 代计数
/// +LRU 对 `[+0xAC]/[+0xB0]`；族4=Behavior Dispatch (l)=逐实体通知/失效
/// 扇出（单位域更新面）。
///
/// **模型输入注记（不猜分配）**：我方 [`EntityId`]（仓单调分配）↔引擎平铺
/// id 的映射（引擎侧分配序）**未证**——本类型只承载宿主观察注入的值
/// （默认 None；观察面=[`crate::entity_store::EntityStateLayer::
/// observe_engine_flat_id`]），不对我方实体派生引擎 id。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EngineFlatId(u32);

impl EngineFlatId {
    /// 原始值构造（观察注入面；组数=运行期值，无静态上界——不加臆造钳制）。
    pub fn new(v: u32) -> Self {
        EngineFlatId(v)
    }

    /// 原始值（审计面）。
    pub fn get(self) -> u32 {
        self.0
    }
}

/// 实体状态变更来源（审计面；装配=快照建立，GameTick=tick 侧审计推进，
/// HostObservation=宿主观察注入——引擎身份位专用）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StateOrigin {
    /// 装配期物化（WorldPrelude→状态层桥建立快照）。
    Assembly,
    /// GameTick 审计戳（[`crate::entity_store::EntityStateLayer::on_game_tick`]）。
    GameTick,
    /// 宿主观察注入（第二轮：引擎平铺 id 观察位——他机探针/对照通道产物，
    /// 非引擎语义断言）。
    HostObservation,
}

/// 实体 journal 操作面（每条=一个可观察审计边；零行为语义）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityJournalOp {
    /// 装配期物化（快照建立；seq=层共享单调序）。
    Materialized,
    /// GameTick 观察审计戳（第一轮闭合的转移：只动审计四字段）。
    TickObserved { tick: u32, ts_ms: i32 },
    /// 引擎平铺 id 观察注入（第二轮闭合的转移：只动身份观察位+审计；
    /// last-wins，journal 逐次落档）。
    EngineIdObserved { flat_id: u32, tick: u32, ts_ms: i32 },
}

/// 实体 journal 行（层共享 seq 单调；与 tick_runtime journal 同形纪律）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntityJournalEntry {
    /// 层共享单调序号（装配物化序→逐 tick 戳序全局可比）。
    pub seq: u32,
    /// 操作面。
    pub op: EntityJournalOp,
}

/// 实体审计字段（GameTick 可更新面——**仅审计**：来源/tick/时戳/journal 四项；
/// 引擎运行期字段〔位置/生命/朝向/动画相位=族对业务未开〕零证据零字段）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntityAuditState {
    /// 末次变更来源（装配期=Assembly；tick 戳后=GameTick）。
    pub origin: StateOrigin,
    /// 末次 GameTick 序（层计数；装配期快照=None）。
    pub last_tick: Option<u32>,
    /// 末次时戳（ms；显式输入供给——装配期=None，零墙钟）。
    pub last_ts_ms: Option<i32>,
    /// journal（逐条单调；Materialized 起，TickObserved 续）。
    pub journal: Vec<EntityJournalEntry>,
}

impl EntityAuditState {
    /// 装配期初值（Materialized 一条；tick/时戳 None）。消费面=层装配
    /// （[`crate::entity_store::EntityStateLayer::from_parts`]）。
    pub(crate) fn assembled(seq: u32) -> Self {
        EntityAuditState {
            origin: StateOrigin::Assembly,
            last_tick: None,
            last_ts_ms: None,
            journal: vec![EntityJournalEntry {
                seq,
                op: EntityJournalOp::Materialized,
            }],
        }
    }
}

/// 证据约束的实体状态快照（静态投影+审计面；GameTick 消费单元）。
///
/// 红线：**零行为字段**——不设位置/生命/朝向/动画/Owner 等任何引擎运行期域
/// （四族族对业务语义未开=E-0231 新沿留 1；movement/pathing/combat/ai=
/// [`crate::world_events`] Unsupported 在册）。静态面=物化时点事实的只读投影：
/// [`Self::unresolved`] 原样保持（Unresolved 不因 tick 消解），字段值单一源
/// 仍在模板（查询走 [`crate::entity_store::EntityStore::field`]）。唯一例外=
/// [`Self::engine_flat_id`] **身份观察位**（非行为域：默认 None+宿主注入，
/// 引擎侧分配序未证不猜——见其档）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntityStateSnapshot {
    /// 实体 ID（与仓实例同锚）。
    pub entity_id: EntityId,
    /// 对象 id（静态投影）。
    pub obj_id: [u8; 4],
    /// 模板引用（静态投影；字段面单一源=模板）。
    pub template_id: TemplateId,
    /// 来源文件投影（w3u/doo 分流）。
    pub source_file: &'static str,
    /// 未决字段 fourCC 清单（原样保持；tick 侧不消解不猜测）。
    pub unresolved: Box<[u32]>,
    /// 引擎平铺 id 观察位（第二轮；[`EngineFlatId`] 档——默认 None=映射未证
    /// 不猜，宿主观察注入 last-wins；tick 戳不清除）。
    pub engine_flat_id: Option<EngineFlatId>,
    /// 审计字段（唯一可变域——经层 [`crate::entity_store::EntityStateLayer`]）。
    pub audit: EntityAuditState,
}

/// 实例化失败（w3u 路径：来源门与定义门两段分流）。
#[derive(Debug, Clone, PartialEq)]
pub enum InstantiateError {
    /// 对象无地图记录（纯标准库对象——任务红线：只实例化有明确地图来源的
    /// 实体；如 Booty Bay 零 w3u 会话中的任何对象）。
    NoMapSource([u8; 4]),
    /// 对象/其基五带全缺（在库门 [`crate::objdb::UnitObjDb::library_gate`]；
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
