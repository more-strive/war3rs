//! 地图对象数据独立合入模型（E-0229 消费：原版表+修改表 → 有效定义）。
//!
//! 证据（全部在库，纯消费零新取证；`docs/evidence/e0229.md` 增补十二）：
//! - **记录头语义（事实X-1）**：原版表记录={目标 id(+0), 空(+4)}；修改表记录=
//!   {基 id(+0), 新 id(+4)}（Human01 `nvlk→nC00`/`hfoo→hC01` 前缀族语料钉值；
//!   增补四「+4 level·variation」就 units/items 勘正）。
//! - **键控去重=整槽替换（事实U-1 + raw `ev_4fe7445f…` 本刀直读复核）**：
//!   FUN_6f6c5990 按 +0（相位 0）/+4（相位 1）键查槽——命中则 0x18 步长
//!   **整槽覆写**（+0/+4/mods 向量/+0x14 全写）、miss 尾插 ⇒ 同键后记录
//!   整体替换前记录（胜者=文件序末个；早记录不相交字段不存活）。
//! - **归一化序（事实T-1）**：FUN_6f6e5ca0 相位 1（原版表数组）→相位 3（修改
//!   表数组）；在库门 FUN_6f6d5740 未命中记录静默丢弃；施加产物仍是
//!   CCustom*Data 自身**双数组**（非写库）——两表归一化后彼此独立。
//! - **条目类型（增补五 事实I-1）**：type 0=int/1=real/2=Code2（读体
//!   FUN_6f0527b0 未开）/3=string；辅对门 vt+0x14（w3a/w3d 开——等级/变体
//!   施加语义未证）。
//!
//! 覆盖序证据边界（任务纪律：E-0229 未闭合的覆盖序不自行决定，四类来源
//! 一律不可进入 [`FieldBinding::Effective`]；缺口清单=[`MERGE_ORDER_GAPS`]）：
//! - **已闭合**：同表同键多记录=末记录整替（raw 伪码直证）；归一化产物
//!   双数组各自键控（FUN_6f6e5ca0/FUN_6f6c5990 体级）。
//! - **未闭合（增补十二适用范围：引擎侧逐单元格写方未逐体）**：①同一记录
//!   内同 fourCC 多条目的施加序 → [`FieldBinding::Conflict`]
//!   （`SameRecordEntryOrder`）；②跨来源组合序（基侧原版表/被遮蔽原版表/
//!   基侧修改表链 × 本记录）→ Conflict（`CrossSourceComposition`）；③基侧
//!   独占定义对修改表新对象的**适用性**（施加产物双数组独立，查询 getter
//!   未逐体）→ [`FieldBinding::Pending`]。
//!
//! 模型边界：
//! - **独立合入**：输入=war3map 对象档双表（[`crate::objdata::W3uFile`]），
//!   不触标准库/MetaData（含标准值的读侧组合=objdb `UnitObjDb` 域，本模块
//!   不重复）；输出保留原始字段（Int=u32 原值/Real=f32 位原值/Str 原串），
//!   零 MetaData 类型解释、零游戏数值换算。在库门（FUN_6f6d5740）不可评=
//!   不标注门通过性（引擎侧未过门记录静默丢弃，事实T-1——见缺口⑥）。
//! - **与 objdb 分歧注记**：objdb `UnitObjDb::effective_field` 对同键多记录
//!   取「施加集仍含全部同键记录」的全量贡献读法；本模型按 raw 槽位整替
//!   （胜者=末记录）。objdb.rs 不在本刀白名单，分歧归其归属窗裁决。
//! - **零行为红线**：不生成单位行为、技能公式、攻击属性或 AI；模板查询
//!   可用≠对象已实例化或具备战斗行为。
//! - **挂载注记**：本文件未入 lib 模块树（`game_session` 声明位不在本刀
//!   白名单），测试经 `#[path]` 双编译；晋升归后续窗（world_entities
//!   晋升先例同型）。

use crate::objdata::{W3uFile, W3uMod, W3uRecord, W3uValue};

// ---------------------------------------------------------------------------
// ① 来源标识（原版/修改表 × 记录/条目位；E-0229 X-1/T-1/U-1）
// ---------------------------------------------------------------------------

/// 记录来源相位（双数组=原版表/修改表；E-0229 H-1 双数组形）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordTable {
    /// 原版表（修改既有对象；+0 键）。
    Original,
    /// 修改表（新建对象；+4 键、基=+0——事实X-1）。
    Custom,
}

/// 胜者记录与查询对象的关系（组合面分类；Pending/Conflict 态路由键）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordRelation {
    /// 本对象的定义记录（修改表 +4 键胜者优先；无则原版表 +0 键胜者）。
    Own,
    /// 修改表对象的基侧原版表记录（继承组合面——施加序/适用性未证）。
    BaseOriginal,
    /// 与修改表胜者同 id 的原版表记录（被遮蔽；身份组合面未证）。
    ShadowedOriginal,
    /// 修改表对象的基侧修改表记录（custom→custom 链——零证据）。
    BaseCustom,
}

/// 胜者记录引用（归一化产物位：每表每键恰一记录——FUN_6f6c5990 整槽替换）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WinnerRecord {
    /// 来源表。
    pub table: RecordTable,
    /// 命中键（原版表=+0 目标 id；修改表=+4 新 id）。
    pub key: [u8; 4],
    /// 记录在表内的下标（同键多记录末个胜出）。
    pub record_index: usize,
    /// 与查询对象的关系。
    pub relation: RecordRelation,
}

/// 条目来源标识（表 × 记录下标 × 条目下标 × 记录关系）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldSource {
    pub table: RecordTable,
    pub record_index: usize,
    pub entry_index: usize,
    pub relation: RecordRelation,
}

// ---------------------------------------------------------------------------
// ② 字段绑定（结构化状态：Effective/Missing/Unknown/Conflict/Pending）
// ---------------------------------------------------------------------------

/// 有效值（原始字段承载——raw 转录，零游戏数值换算；Code2 不可入此型）。
#[derive(Debug, Clone, PartialEq)]
pub enum EffectiveValue {
    /// type 0 条目 u32 原值（objdb 读侧另有 as i32 截断换算，本模型保留原值）。
    Int(u32),
    /// type 1 条目 f32 位原值。
    Real(f32),
    /// type 3 条目原串。
    Str(String),
}

/// 未知字段原因（值语义/施加语义未证两源）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnknownReason {
    /// type 2 读体未开（e0229 增补五沿留）——值语义未知。
    Code2,
    /// 条目携辅对（vt+0x14 门=w3a/w3d 开——等级/变体施加语义未证）。
    UnprovenAux,
}

/// 冲突原因（多条目且相互施加序未证）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictReason {
    /// 同一记录内同 fourCC 多条目（条目级施加序未证）。
    SameRecordEntryOrder,
    /// 跨来源记录竞逐（组合施加序未证；含基侧/遮蔽/基链各关系）。
    CrossSourceComposition,
}

/// Pending 原因（单来源但适用性/组合面未证——不可进入 Effective）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingReason {
    /// 仅基侧原版表定义、对象=修改表新建（继承施加面未证）。
    BaseSideApplication,
    /// 仅被遮蔽原版表记录定义（同 id 双表并存的身分组合面未证）。
    ShadowedOriginalRecord,
    /// 仅基侧修改表记录定义（custom→custom 链零证据）。
    CustomBaseChain,
}

/// 字段绑定（查询字段的解析结局五态）。
#[derive(Debug, Clone, PartialEq)]
pub enum FieldBinding {
    /// 有效定义（单一 Own 来源+值语义已证；原始值+来源标识）。
    Effective {
        value: EffectiveValue,
        source: FieldSource,
    },
    /// 缺失字段（对象全部来源记录中无该 fourCC 条目；标准库值不在本模型域）。
    Missing,
    /// 未知字段（值/施加语义未证；原始值与辅对原样保留）。
    Unknown {
        source: FieldSource,
        reason: UnknownReason,
        value: W3uValue,
        aux: Option<(u32, u32)>,
    },
    /// 冲突字段（多条目且相互施加序未证——不自行决定胜负）。
    Conflict {
        reason: ConflictReason,
        entries: Box<[FieldSource]>,
    },
    /// Pending（单来源非 Own：适用性/组合面未证——保留为待决）。
    Pending {
        reason: PendingReason,
        source: FieldSource,
    },
}

impl FieldBinding {
    /// Effective 判定（Missing/Unknown/Conflict/Pending 四态统一否定面——
    /// 任务纪律「不可进入 Effective」的机器可核对锚）。
    pub fn is_effective(&self) -> bool {
        matches!(self, FieldBinding::Effective { .. })
    }
}

// ---------------------------------------------------------------------------
// ③ 产物：EntityTemplate / UnresolvedDefinition
// ---------------------------------------------------------------------------

/// 合入模板（对象 id×请求字段集的有效定义快照；独立合入模型产物）。
///
/// 注：与 `world_entities::EntityTemplate`（objdb 读侧组合模板，含标准值）
/// 同名不同面——本模板只承载地图双表合入结果，标准值/在库门归 objdb 域。
#[derive(Debug, Clone, PartialEq)]
pub struct EntityTemplate {
    /// 对象 id（查询键）。
    pub obj_id: [u8; 4],
    /// 基 id（修改表对象=+0 基；原版表对象=自身——事实X-1）。
    pub base_id: [u8; 4],
    /// 请求字段集（输入序）。
    pub fields: Box<[u32]>,
    /// 逐字段绑定（与 `fields` 同序）。
    pub bindings: Box<[FieldBinding]>,
    /// 本模板采信的胜者记录清单（来源标识；固定序 Own→BaseOriginal→
    /// ShadowedOriginal→BaseCustom，确定性面）。
    pub winners: Box<[WinnerRecord]>,
}

impl EntityTemplate {
    /// 按字段查绑定（字段集小，线性）。
    pub fn binding(&self, fourcc: u32) -> Option<&FieldBinding> {
        self.fields
            .iter()
            .position(|&f| f == fourcc)
            .map(|i| &self.bindings[i])
    }
}

/// 定义不可解析（拒绝实例化面）。
#[derive(Debug, Clone, PartialEq)]
pub struct UnresolvedDefinition {
    pub obj_id: [u8; 4],
    pub reason: UnresolvedReason,
}

/// 不可解析原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnresolvedReason {
    /// 原版表 +0 键与修改表 +4 键均无记录（纯标准库对象/未知 id）——本模型
    /// 拒绝实例化（对位 world_entities 来源门 NoMapSource 口径）。
    NoRecordInTables,
}

// ---------------------------------------------------------------------------
// ④ 合入引擎（覆盖序按证据闭合面实现；未闭合面结构化分流）
// ---------------------------------------------------------------------------

/// 合入覆盖序证据缺口登记（任务纪律：未闭合面显式化，不猜；逐条对位
/// e0229.md）。前四条=四类不可进入 Effective 的根因；后两条=模型边界注记。
pub const MERGE_ORDER_GAPS: &[(&str, &str)] = &[
    (
        "条目级施加序",
        "同一记录内同 fourCC 多条目：引擎 cell 写侧（FUN_6f6e2cb0 下游 MetaData→\
         DB cell 写体）未逐体（e0229 增补十二适用范围）→ Conflict(同记录条目序) 承载",
    ),
    (
        "跨表组合施加序",
        "基侧原版表/被遮蔽原版表/基侧修改表记录与本记录竞逐：施加产物双数组独立+\
         查询 getter 未逐体；FUN_6f6e5ca0 仅 item 支直证且直证面=归一化非组合\
         （事实T-1/U-1）→ Conflict(跨源组合) 承载",
    ),
    (
        "基侧适用性",
        "仅基侧定义的字段对修改表新对象是否适用：组合面未证 → \
         Pending(基侧适用) 承载",
    ),
    (
        "同 id 双表并存",
        "原版表 +0 键与修改表 +4 新 id 同值：归一化两数组各自键控不消解 → \
         Pending(遮蔽原版表) 承载",
    ),
    (
        "custom 基链",
        "基 id 亦有修改表记录（custom→custom 继承链）：引擎面零证据 → \
         Pending(custom 基链) 承载",
    ),
    (
        "在库门与 objdb 分歧",
        "在库门 FUN_6f6d5740 未过门记录引擎侧静默丢弃（事实T-1）——独立模型不评\
         标准库在档性（objdb 域）；objdb effective_field 同键多记录全量贡献读法 vs \
         本模型 raw 整替（ev_4fe7445f），分歧归 objdb 归属窗裁决",
    ),
];

/// 内部：来源记录（胜者）+其命中关系。
struct SourceRec<'a> {
    table: RecordTable,
    key: [u8; 4],
    record_index: usize,
    relation: RecordRelation,
    rec: &'a W3uRecord,
}

/// 独立合入模型（一个已解析对象档的只读视图；确定性：全部扫描按文件序）。
pub struct MergeModel<'a> {
    file: &'a W3uFile,
}

fn le4(v: u32) -> [u8; 4] {
    v.to_le_bytes()
}

impl<'a> MergeModel<'a> {
    pub fn new(file: &'a W3uFile) -> Self {
        MergeModel { file }
    }

    /// 修改表胜者（+4 新 id 键；同键多记录末个胜出——FUN_6f6c5990 相位 1
    /// 命中覆写=后写覆盖）。
    fn custom_winner(&self, key: &[u8; 4]) -> Option<(usize, &W3uRecord)> {
        self.file
            .custom
            .iter()
            .enumerate()
            .rev()
            .find(|(_, r)| r.level.to_le_bytes() == *key)
    }

    /// 原版表胜者（+0 目标 id 键；同键多记录末个胜出——同上，相位 0）。
    fn original_winner(&self, key: &[u8; 4]) -> Option<(usize, &W3uRecord)> {
        self.file
            .original
            .iter()
            .enumerate()
            .rev()
            .find(|(_, r)| r.obj_id.to_le_bytes() == *key)
    }

    /// 合入解析（对象 id×请求字段集 → 模板或拒实例化）。
    ///
    /// 覆盖序实现（仅证据闭合面）：本对象定义记录=修改表 +4 键胜者优先，
    /// 无则原版表 +0 键胜者；两表均无 → [`UnresolvedDefinition`]（拒绝实例化）。
    /// 修改表对象追加三类组合面来源（基侧原版表/遮蔽原版表/基侧修改表链），
    /// 其条目只产生 Pending/Conflict 态（适用性/组合序未证，不自行决定）。
    pub fn resolve(
        &self,
        obj_id: &[u8; 4],
        fields: &[u32],
    ) -> Result<EntityTemplate, UnresolvedDefinition> {
        // ── 胜者收集（每表每键恰一记录：FUN_6f6c5990 整槽替换） ──
        let mut sources: Vec<SourceRec<'_>> = Vec::new();
        let base_id;
        if let Some((idx, rec)) = self.custom_winner(obj_id) {
            base_id = le4(rec.obj_id);
            sources.push(SourceRec {
                table: RecordTable::Custom,
                key: *obj_id,
                record_index: idx,
                relation: RecordRelation::Own,
                rec,
            });
            // 组合面来源（固定收集序——确定性）：基侧原版表/遮蔽原版表/基链。
            if let Some((idx, rec)) = self.original_winner(&base_id) {
                sources.push(SourceRec {
                    table: RecordTable::Original,
                    key: base_id,
                    record_index: idx,
                    relation: RecordRelation::BaseOriginal,
                    rec,
                });
            }
            if let Some((idx, rec)) = self.original_winner(obj_id) {
                sources.push(SourceRec {
                    table: RecordTable::Original,
                    key: *obj_id,
                    record_index: idx,
                    relation: RecordRelation::ShadowedOriginal,
                    rec,
                });
            }
            if let Some((idx, rec)) = self.custom_winner(&base_id) {
                // 自基（base_id==obj_id）防重：本记录已是 Own 来源，不重复计入。
                let is_own = idx == sources[0].record_index;
                if !is_own {
                    sources.push(SourceRec {
                        table: RecordTable::Custom,
                        key: base_id,
                        record_index: idx,
                        relation: RecordRelation::BaseCustom,
                        rec,
                    });
                }
            }
        } else if let Some((idx, rec)) = self.original_winner(obj_id) {
            base_id = *obj_id;
            sources.push(SourceRec {
                table: RecordTable::Original,
                key: *obj_id,
                record_index: idx,
                relation: RecordRelation::Own,
                rec,
            });
        } else {
            return Err(UnresolvedDefinition {
                obj_id: *obj_id,
                reason: UnresolvedReason::NoRecordInTables,
            });
        }

        // ── 逐字段绑定 ──
        let mut bindings = Vec::with_capacity(fields.len());
        for &fourcc in fields {
            let mut hits: Vec<(usize, usize, &W3uMod)> = Vec::new();
            for (si, s) in sources.iter().enumerate() {
                for (ei, m) in s.rec.mods.iter().enumerate() {
                    if m.id == fourcc {
                        hits.push((si, ei, m));
                    }
                }
            }
            let binding = match hits.as_slice() {
                [] => FieldBinding::Missing,
                [(si, ei, m)] => {
                    let source = FieldSource {
                        table: sources[*si].table,
                        record_index: sources[*si].record_index,
                        entry_index: *ei,
                        relation: sources[*si].relation,
                    };
                    match non_own_pending(sources[*si].relation) {
                        // 非 Own 单来源：适用性/组合面未证 → Pending（不自行决定）。
                        Some(reason) => FieldBinding::Pending { reason, source },
                        // Own 单来源：值语义门（Code2/辅对）后 Effective。
                        None => match &m.value {
                            W3uValue::Code2(_) => FieldBinding::Unknown {
                                source,
                                reason: UnknownReason::Code2,
                                value: m.value.clone(),
                                aux: m.aux,
                            },
                            _ if m.aux.is_some() => FieldBinding::Unknown {
                                source,
                                reason: UnknownReason::UnprovenAux,
                                value: m.value.clone(),
                                aux: m.aux,
                            },
                            W3uValue::Int(v) => FieldBinding::Effective {
                                value: EffectiveValue::Int(*v),
                                source,
                            },
                            W3uValue::Real(v) => FieldBinding::Effective {
                                value: EffectiveValue::Real(*v),
                                source,
                            },
                            W3uValue::Str(s) => FieldBinding::Effective {
                                value: EffectiveValue::Str(s.clone()),
                                source,
                            },
                        },
                    }
                }
                many => {
                    // 多条目：同记录→条目序未证；跨来源→组合序未证（均不裁胜负）。
                    let same_record = many.windows(2).all(|w| w[0].0 == w[1].0);
                    FieldBinding::Conflict {
                        reason: if same_record {
                            ConflictReason::SameRecordEntryOrder
                        } else {
                            ConflictReason::CrossSourceComposition
                        },
                        entries: many
                            .iter()
                            .map(|(si, ei, _)| FieldSource {
                                table: sources[*si].table,
                                record_index: sources[*si].record_index,
                                entry_index: *ei,
                                relation: sources[*si].relation,
                            })
                            .collect(),
                    }
                }
            };
            bindings.push(binding);
        }

        Ok(EntityTemplate {
            obj_id: *obj_id,
            base_id,
            fields: fields.into(),
            bindings: bindings.into(),
            winners: sources
                .iter()
                .map(|s| WinnerRecord {
                    table: s.table,
                    key: s.key,
                    record_index: s.record_index,
                    relation: s.relation,
                })
                .collect(),
        })
    }
}

/// 非 Own 关系 → Pending 原因（Own → None=按值语义门走 Effective/Unknown）。
fn non_own_pending(relation: RecordRelation) -> Option<PendingReason> {
    match relation {
        RecordRelation::BaseOriginal => Some(PendingReason::BaseSideApplication),
        RecordRelation::ShadowedOriginal => Some(PendingReason::ShadowedOriginalRecord),
        RecordRelation::BaseCustom => Some(PendingReason::CustomBaseChain),
        RecordRelation::Own => None,
    }
}
