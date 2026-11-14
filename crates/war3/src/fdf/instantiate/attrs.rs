//! 属性环（E-0062 `FUN_6f07c2b0` 序的属性阶段消费面）：
//! 名→token→谱系门→重复守卫→setter 字段写入。
//!
//! 证据链：
//! - E-0027/E-0062：INHERITS 施加先于宿主块属性（施加后条目序=模板先宿主后，
//!   [`super::super::apply`] 已消解）→ 属性环按声明序逐条走；
//! - E-0073（`ATTR_ENTRIES` 170 条：bit/token/handler/valB/valC）+
//!   E-0066 建表器：每型行只收录过谱系门的条目
//!   （`mask & 1<<(bit&31)`——`attr_entries_for_mask` 同式）；
//! - E-0225 事实⑥：`FUN_6f078700` 重复守卫（this=帧块 0x101 dword 行栈副本）：
//!   valB=块内可重复旗标（19 条允重复如 SetPoint/Backdrop 族）、数组4=已出现
//!   位图、违例→`FUN_6f07fa10` duplicate 错误面；
//! - E-0079（`ATTR_TOKEN_NAMES` 154 名）：名↔token；
//! - E-0085 事实④/E-0100（`MASK_FACES`/`MASK_SETTERS` 58 setter）：字段写面
//!   （旗标 dword `|=` + 值槽直存；`Intern` 串句柄槽）。
//!
//! **未证沿留（不实现，不猜回退）**：
//! - Width/Height 双 setter（bit1→+0x84/bit2→+0x88）与两属性名的逐名归属
//!   未逐体——按 [`WritePrecision::Ambiguous`] 只记契约不写值；
//! - MASK_SET4 四值槽的值编码（4 dword=处理器四实参直存，语义未逐体——沿
//!   `fdf::fields` 既有注记，按值直存）；
//! - 重复违例后原版是否终止解析该文件未证——模型记事件后继续；
//! - 属性值 dword/float 域的逐属性区分未证——Num 值统一按 f32 位承载；
//! - RCString 句柄机制（E-0085 §四 `FUN_6f051310`）以 [`FieldValue::Str`]
//!   值承载，句柄池消费归后续刀；
//! - 枚举实参（Ident 值）的值域映射归值层（E-0085② 各枚举面），本层不写值。

use crate::fdf::fields::{mask_face, MaskSetter, SetterKind};
use crate::fdf::registry::AttrRowCopy;
use crate::fdf::{fields, Value};
use crate::framedef::attr_dispatch::{attr_entries_for_mask, ATTR_ENTRIES};
use crate::framedef::attr_names::ATTR_TOKEN_NAMES;
use std::collections::BTreeMap;

/// duplicate 错误面体 VA（`FUN_6f07fa10`，E-0085/E-0225 事实⑥）。
pub const DUPLICATE_ERROR_VA: u32 = 0x6f07_fa10;
/// 属性环宿主语句体 VA（`FUN_6f07c2b0` Frame 语句链；属性阶段段）。
pub const ATTR_LOOP_VA: u32 = 0x6f07_c2b0;

/// 一个字段值（承载侧模型；串句柄语义以 Str 值承载，见档头沿留）。
#[derive(Debug, Clone, PartialEq)]
pub enum FieldValue {
    U32(u32),
    F32(f32),
    Str(String),
}

impl FieldValue {
    pub fn as_f32(&self) -> Option<f32> {
        match self {
            FieldValue::F32(v) => Some(*v),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            FieldValue::Str(s) => Some(s),
            _ => None,
        }
    }
}

/// 一帧的字段存储（setter 写入面：旗标 dword + 值槽）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ObjectFields {
    flags: BTreeMap<u32, u32>,
    values: BTreeMap<u32, FieldValue>,
}

impl ObjectFields {
    pub fn new() -> Self {
        Self::default()
    }

    /// 旗标 dword 读（未写=0）。
    pub fn flag(&self, off: u32) -> u32 {
        self.flags.get(&off).copied().unwrap_or(0)
    }

    /// 值槽读。
    pub fn value(&self, off: u32) -> Option<&FieldValue> {
        self.values.get(&off)
    }

    /// f32 值槽读（便捷面）。
    pub fn f32_at(&self, off: u32) -> Option<f32> {
        self.value(off).and_then(FieldValue::as_f32)
    }

    fn or_flag(&mut self, off: u32, bit: u32) {
        *self.flags.entry(off).or_insert(0) |= bit;
    }

    fn put(&mut self, off: u32, v: FieldValue) {
        self.values.insert(off, v);
    }
}

/// setter 写入精度（值归属是否闭合）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WritePrecision {
    /// 单名归属闭合：旗标+值槽写入。
    Direct,
    /// 多名共体（如 Width/Height 两 setter 共一对属性名）：只记契约不写值。
    Ambiguous,
}

/// 属性环一步的观察事件（全序 journal 的成员）。
#[derive(Debug, Clone, PartialEq)]
pub enum AttrEvent {
    /// 谱系门放行 + setter 契约写入（E-0073 过滤+E-0085 写面）。
    Applied {
        attr: String,
        token: u32,
        handler_va: u32,
        setter_va: Option<u32>,
        face: Option<&'static str>,
    },
    /// 谱系门未放行：该型行不收录此属性（建表器面；原版后续为
    /// 「Warning, unknown keyword in context」警告面——未逐体，只记门事实）。
    FilteredBySpectrum { attr: String, token: u32 },
    /// 重复守卫拒（valB=0 且已出现）→ [`DUPLICATE_ERROR_VA`] 错误面。
    DuplicateRejected { attr: String, token: u32 },
    /// 名不在 154 属性字典（语料面零现；原版=关键字哈希 miss 面）。
    UnknownName { attr: String },
    /// 多名共体 setter：契约在档、值归属未证（不写值）。
    AmbiguousSlot {
        attr: String,
        setter_va: u32,
        value_offs: &'static [u32],
    },
    /// 过门但无位掩码 setter 面（值语义归值层/布局层，如 SetPoint/旗标类）。
    NoSetterFace { attr: String, handler_va: u32 },
}

/// 名 → token（`ATTR_TOKEN_NAMES` 反查；token 域=词法关键字同域）。
pub fn token_of_name(name: &str) -> Option<u32> {
    ATTR_TOKEN_NAMES
        .iter()
        .find(|(_, n)| *n == name)
        .map(|(t, _)| *t)
}

/// 建每型行的守卫副本（建表器面：过谱系门条目的 token/valB 两列；
/// valC 恒 0 死列照录 [`AttrRowCopy`] 布局）。
pub fn row_copy_for(type_bits: u32) -> AttrRowCopy {
    let mut tokens = Vec::new();
    let mut valb = Vec::new();
    for e in attr_entries_for_mask(type_bits) {
        tokens.push(e.token);
        valb.push(e.val_b);
    }
    let valc = vec![0u32; tokens.len()];
    AttrRowCopy::new(tokens, valc, valb)
}

/// setter 的属性名前缀（`attr` 字段=「名（tN 0xVA…）」格式，取「（」前）。
fn setter_attr_names(setter: &MaskSetter) -> Vec<&'static str> {
    setter
        .attr
        .split('（')
        .next()
        .unwrap_or(setter.attr)
        .split('/')
        .collect()
}

/// 属性名 → 匹配 setter（前缀等名比对；多名共体由 [`WritePrecision`] 分流）。
fn setters_for(name: &str) -> Vec<&'static MaskSetter> {
    fields::MASK_SETTERS
        .iter()
        .filter(|s| setter_attr_names(s).iter().any(|n| *n == name))
        .collect()
}

/// 值 → 字段值（Num→f32 位；Str/Ident 不落数值域——串走句柄面、枚举归值层）。
fn field_value(v: &Value) -> Option<FieldValue> {
    match v {
        Value::Num(n) => n.parse::<f32>().ok().map(FieldValue::F32),
        _ => None,
    }
}

/// 属性环执行器：逐属性（声明序）走 门→守卫→setter 写。
pub struct AttrRing<'a> {
    /// 帧类型谱系掩码（E-0225 事实③ `row_mask`）。
    pub type_bits: u32,
    /// Text 属性的解析文案（StringDomain 已解——E-0111；intern 写入用）。
    pub resolved_text: Option<&'a str>,
    guard: AttrRowCopy,
}

impl<'a> AttrRing<'a> {
    pub fn new(type_bits: u32, resolved_text: Option<&'a str>) -> Self {
        Self {
            type_bits,
            resolved_text,
            guard: row_copy_for(type_bits),
        }
    }

    /// 执行一条属性（返回 0..n 事件；重复违例不中断——终止面未证沿留）。
    pub fn apply(
        &mut self,
        name: &str,
        values: &[Value],
        fields: &mut ObjectFields,
    ) -> Vec<AttrEvent> {
        let mut events = Vec::new();
        let Some(token) = token_of_name(name) else {
            events.push(AttrEvent::UnknownName {
                attr: name.to_owned(),
            });
            return events;
        };
        // 谱系门：该型行是否收录此 token（建表器同式过滤）。
        let Some(entry) = ATTR_ENTRIES
            .iter()
            .find(|e| e.token == token && self.type_bits & (1u32 << (e.bit & 31)) != 0)
        else {
            events.push(AttrEvent::FilteredBySpectrum {
                attr: name.to_owned(),
                token,
            });
            return events;
        };
        // 重复守卫（FUN_6f078700 体）：违例→fa10 错误面事件，不写。
        if !self.guard.duplicate_guard(token) {
            events.push(AttrEvent::DuplicateRejected {
                attr: name.to_owned(),
                token,
            });
            return events;
        }
        // setter 面：多名共体=Ambiguous 只记；单名=旗标+值槽写。
        let matched = setters_for(name);
        if matched.is_empty() {
            events.push(AttrEvent::NoSetterFace {
                attr: name.to_owned(),
                handler_va: entry.handler_va,
            });
            return events;
        }
        let mut any_direct = false;
        let mut setter_va = None;
        let mut face = None;
        for s in &matched {
            let names = setter_attr_names(s);
            let precision = if names.len() > 1 {
                WritePrecision::Ambiguous
            } else {
                WritePrecision::Direct
            };
            if precision == WritePrecision::Ambiguous {
                events.push(AttrEvent::AmbiguousSlot {
                    attr: name.to_owned(),
                    setter_va: s.va,
                    value_offs: s.value_offs,
                });
                continue;
            }
            self.write_setter(s, values, fields);
            any_direct = true;
            setter_va = Some(s.va);
            face = Some(s.face);
        }
        if any_direct {
            events.push(AttrEvent::Applied {
                attr: name.to_owned(),
                token,
                handler_va: entry.handler_va,
                setter_va,
                face,
            });
        }
        events
    }

    /// 单 setter 写入（E-0085 §四语义：旗标 `|=`〔条件位=值非零才置〕+
    /// 值槽直存；Intern/StrSetFlag 串值落首值槽）。
    fn write_setter(&self, s: &MaskSetter, values: &[Value], fields: &mut ObjectFields) {
        let Some(f) = mask_face(s.face) else {
            return;
        };
        // 串句柄面：Intern（无位/条件位 0x10）与 StrSetFlag——值=解析文案
        // （Text）或原串（其余串属性）。
        if matches!(s.kind, SetterKind::Intern | SetterKind::StrSetFlag) {
            if let Some(Value::Str(src)) = values.first() {
                let text = self.resolved_text.unwrap_or(src);
                if let Some(off) = s.value_offs.first() {
                    fields.put(*off, FieldValue::Str(text.to_owned()));
                }
            }
        }
        // 旗标位（条件位=param!=0 才置——E-0085 §四 0x6f085430 形）。
        if s.bit != 0 {
            let nonzero = values.iter().any(|v| match v {
                Value::Num(n) => n.parse::<f64>().is_ok_and(|x| x != 0.0),
                Value::Str(_) | Value::Ident(_) => true,
            });
            if !s.bit_conditional || nonzero {
                fields.or_flag(f.flag_off, s.bit);
            }
        }
        // 数值槽直存（MASK_SET4 四连槽=四实参直存；槽多数少时首值垫）。
        for (i, off) in s.value_offs.iter().enumerate() {
            let Some(v) = values.get(i).or_else(|| values.first()) else {
                break;
            };
            if let Some(fv) = field_value(v) {
                fields.put(*off, fv);
            }
        }
    }
}
