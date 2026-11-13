//! 帧类型注册表：Game.dll `.rdata` 静态面两张表。
//!
//! 证据：E-0016（主表 `0x6f956ee8` 逐行 33 项 `{char* 类型名, 工厂}`、终哨
//! `{NULL, 0x189}`@`0x6f956ff0`、默认槽 `{0x6f073bc0, 0}`@`0x6f956ff8`、类型串三池）、
//! E-0019（`FUN_6f07a930` 走表注册进哈希表 `DAT_6fbb9094`，`FUN_6f07ac70` 消费默认槽）、
//! E-0009（语料 23 帧型分布）、E-0030（本实现 + 真档回归）。
//!
//! 主表之外另有一张 **派生表**（`0x6f9517e8`，7 条 16B `{派生名, 基名, 工厂, 0}`）：
//! 语料里的 `GLUETEXTBUTTON`/`GLUECHECKBOX`/`GLUEBUTTON` 不在主表，只能由这张表解析；
//! 7 条的基名全部落在主表内、工厂位于另一代码区（`0x6f025xxx-0x6f026xxx`）——形态自洽。
//! 但其**消费路径未取证**（E-0016 未决「GLUE 变体注册路径」），故本模块只做数据读取 +
//! 基名落表自校，不宣称它就是注册入口。
//!
//! 未取证面不实现：类型名大小写折叠（`Ordinal_590` intern 侧行为）、哈希表
//! `DAT_6fbb9094` 的运行时构造、工厂被调语义、派生记录末字段语义（本档恒 0）。

use crate::pe::PeImage;

/// 主表基址（E-0016）。
pub const TABLE_VA: u32 = 0x6f95_6ee8;
/// 主表终哨槽（`{NULL, 0x189}`，E-0016）。
pub const TABLE_TERMINATOR_VA: u32 = 0x6f95_6ff0;
/// 默认/兜底工厂槽（`{0x6f073bc0, 0}`，E-0016/E-0019）。
pub const DEFAULT_SLOT_VA: u32 = 0x6f95_6ff8;
/// 派生表基址（7 条 × 16B，本档实测；形态自证见模块文档）。
pub const DERIVED_TABLE_VA: u32 = 0x6f95_17e8;

/// 主表项字节数（`{u32 名称串VA, u32 工厂VA}`）。
pub const ENTRY_SIZE: usize = 8;
/// 派生记录字节数（`{u32 名, u32 基名, u32 工厂, u32 末字段}`）。
pub const DERIVED_SIZE: usize = 16;

/// 主表最多扫描槽数（远大于 33，仅防跑飞）。
pub const MAX_TYPES: usize = 64;
/// 派生表最多扫描记录数（远大于 7，仅防跑飞）。
pub const MAX_DERIVED: usize = 32;

/// 类型串读取上限（最长 `SIMPLEMESSAGEFRAME` 18 字节）。
const CSTR_MAX: usize = 32;

/// 主表一项：类型名 → 工厂。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameType<'a> {
    /// 注册序号（表内物理序，BASE=0；E-0016「表序即注册序」）。
    pub index: usize,
    /// 类型名。
    pub name: &'a str,
    /// 本项所在槽地址（`TABLE_VA + index*ENTRY_SIZE`）。
    pub slot_va: u32,
    /// 名称串 VA（串池归属见 E-0030 测试）。
    pub name_va: u32,
    /// 工厂函数 VA。
    pub factory_va: u32,
}

/// 派生表一条：派生名 → 基类型名 + 工厂。
///
/// 末字段 `flags` 在冻结档内恒 0，语义未取证，如实保留不作解释。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DerivedType<'a> {
    /// 记录序号（0..7）。
    pub index: usize,
    /// 派生类型名（如 `GLUETEXTBUTTON`）。
    pub name: &'a str,
    /// 本记录所在地址（`DERIVED_TABLE_VA + index*DERIVED_SIZE`）。
    pub slot_va: u32,
    /// 派生名串 VA。
    pub name_va: u32,
    /// 基类型名（必落在主表内）。
    pub base: &'a str,
    /// 基名串 VA。
    pub base_va: u32,
    /// 派生工厂 VA。
    pub factory_va: u32,
    /// 末字段（本档恒 0，语义未证）。
    pub flags: u32,
}

/// 解析失败原因（越界/形态不符一律报错，不静默跳过）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrameTypeError {
    /// 主表槽不在文件映射内。
    TableUnreadable { va: u32 },
    /// 主表首槽即终哨（表空）。
    EmptyTable,
    /// 走完 `MAX_TYPES` 槽仍未遇终哨。
    TerminatorMissing,
    /// 第 `index` 项的类型串读不出或非「大写类型名」形态。
    NameBroken { index: usize, va: u32 },
    /// 第 `index` 项的工厂为 0。
    ZeroFactory { index: usize },
    /// 第 `index` 项与已有项重名。
    DuplicateName { index: usize },
    /// 派生记录字段读不出。
    DerivedBroken { va: u32 },
    /// 派生记录的基名不在主表内（形态自校失败）。
    DerivedBaseUnknown { base: String },
}

/// 名称解析结果（主表直注册 / 派生表）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resolved<'a> {
    /// 主表直注册项。
    Direct(FrameType<'a>),
    /// 派生表记录。
    Derived(DerivedType<'a>),
}

impl<'a> Resolved<'a> {
    /// 该名称对应的工厂 VA。
    pub fn factory_va(&self) -> u32 {
        match self {
            Resolved::Direct(t) => t.factory_va,
            Resolved::Derived(d) => d.factory_va,
        }
    }

    /// 是否来自派生表。
    pub fn is_derived(&self) -> bool {
        matches!(self, Resolved::Derived(_))
    }
}

/// 帧类型注册面（主表 + 派生表）。
#[derive(Debug)]
pub struct FrameTypes<'a> {
    types: Vec<FrameType<'a>>,
    derived: Vec<DerivedType<'a>>,
    terminator_value: u32,
    default_factory_va: u32,
}

impl<'a> FrameTypes<'a> {
    /// 读取主表（走到 NULL 名称终哨为止）与派生表（走到首字段不再是类型名串为止）。
    pub fn parse(pe: &PeImage<'a>) -> Result<Self, FrameTypeError> {
        let types = Self::parse_main(pe)?;
        let (terminator_value, default_factory_va) = Self::parse_tail(pe)?;
        let derived = Self::parse_derived(pe, &types)?;
        Ok(Self {
            types,
            derived,
            terminator_value,
            default_factory_va,
        })
    }

    fn parse_main(pe: &PeImage<'a>) -> Result<Vec<FrameType<'a>>, FrameTypeError> {
        let mut types: Vec<FrameType<'a>> = Vec::new();
        let mut va = TABLE_VA;
        loop {
            if types.len() >= MAX_TYPES {
                return Err(FrameTypeError::TerminatorMissing);
            }
            let name_va = read_u32_va(pe, va).ok_or(FrameTypeError::TableUnreadable { va })?;
            let factory_va =
                read_u32_va(pe, va + 4).ok_or(FrameTypeError::TableUnreadable { va })?;
            if name_va == 0 {
                break;
            }
            let index = types.len();
            let name = type_name_at(pe, name_va)
                .ok_or(FrameTypeError::NameBroken { index, va: name_va })?;
            if factory_va == 0 {
                return Err(FrameTypeError::ZeroFactory { index });
            }
            if types.iter().any(|t| t.name == name) {
                return Err(FrameTypeError::DuplicateName { index });
            }
            types.push(FrameType {
                index,
                name,
                slot_va: va,
                name_va,
                factory_va,
            });
            va += ENTRY_SIZE as u32;
        }
        if types.is_empty() {
            return Err(FrameTypeError::EmptyTable);
        }
        Ok(types)
    }

    /// 终哨第二字段 + 默认槽首字段（两者语义分属未证/已证，分别保留）。
    fn parse_tail(pe: &PeImage<'a>) -> Result<(u32, u32), FrameTypeError> {
        let terminator_value =
            read_u32_va(pe, TABLE_TERMINATOR_VA + 4).ok_or(FrameTypeError::TableUnreadable {
                va: TABLE_TERMINATOR_VA,
            })?;
        let default_factory_va =
            read_u32_va(pe, DEFAULT_SLOT_VA).ok_or(FrameTypeError::TableUnreadable {
                va: DEFAULT_SLOT_VA,
            })?;
        Ok((terminator_value, default_factory_va))
    }

    fn parse_derived(
        pe: &PeImage<'a>,
        types: &[FrameType<'a>],
    ) -> Result<Vec<DerivedType<'a>>, FrameTypeError> {
        let mut out: Vec<DerivedType<'a>> = Vec::new();
        let mut va = DERIVED_TABLE_VA;
        while out.len() < MAX_DERIVED {
            // 记录首字段是名称串指针；一旦不是可读类型名串即视为表尾
            // （本档表尾 0x6f951858 起为浮点常量 π，其值小于 image base，天然判为表尾）。
            let Some(name_va) = read_u32_va(pe, va) else {
                break;
            };
            let Some(name) = type_name_at(pe, name_va) else {
                break;
            };
            let base_va = read_u32_va(pe, va + 4).ok_or(FrameTypeError::DerivedBroken { va })?;
            let base =
                type_name_at(pe, base_va).ok_or(FrameTypeError::DerivedBroken { va: base_va })?;
            let factory_va = read_u32_va(pe, va + 8).ok_or(FrameTypeError::DerivedBroken { va })?;
            let flags = read_u32_va(pe, va + 12).ok_or(FrameTypeError::DerivedBroken { va })?;
            out.push(DerivedType {
                index: out.len(),
                name,
                slot_va: va,
                name_va,
                base,
                base_va,
                factory_va,
                flags,
            });
            va += DERIVED_SIZE as u32;
        }
        // 形态自校：基名必须落在主表内。这一条同时是「字段 1 = 基类型名」这一读法的
        // 判据——读错字段顺序时 7 条必然全部落空，不会静默通过。
        for d in &out {
            if !types.iter().any(|t| t.name == d.base) {
                return Err(FrameTypeError::DerivedBaseUnknown {
                    base: d.base.to_string(),
                });
            }
        }
        Ok(out)
    }

    /// 主表全部项（注册序）。
    pub fn types(&self) -> &[FrameType<'a>] {
        &self.types
    }

    /// 派生表全部记录。
    pub fn derived(&self) -> &[DerivedType<'a>] {
        &self.derived
    }

    /// 派生记录数。
    pub fn derived_count(&self) -> usize {
        self.derived.len()
    }

    /// 终哨第二字段（本档 `0x189`，语义未证，仅暴露原值）。
    pub fn terminator_value(&self) -> u32 {
        self.terminator_value
    }

    /// 默认/兜底工厂 VA（`0x6f073bc0`）。
    pub fn default_factory_va(&self) -> u32 {
        self.default_factory_va
    }

    /// 主表精确查名（不做大小写折叠）。
    pub fn get(&self, name: &str) -> Option<FrameType<'a>> {
        self.types.iter().find(|t| t.name == name).copied()
    }

    /// 主表优先、派生表兜底的精确查名（覆盖 FDF 语料 23 型全集）。
    pub fn resolve(&self, name: &str) -> Option<Resolved<'a>> {
        if let Some(t) = self.get(name) {
            return Some(Resolved::Direct(t));
        }
        self.derived
            .iter()
            .find(|d| d.name == name)
            .copied()
            .map(Resolved::Derived)
    }
}

fn read_u32_va(pe: &PeImage<'_>, va: u32) -> Option<u32> {
    pe.read_u32(pe.va_to_rva(va)?)
}

/// 按 VA 读「大写类型名」串：空串、非 ASCII 大写/数字/下划线、或不可读一律 `None`。
fn type_name_at<'a>(pe: &PeImage<'a>, va: u32) -> Option<&'a str> {
    let s = pe.cstr(pe.va_to_rva(va)?, CSTR_MAX)?;
    if s.is_empty() {
        return None;
    }
    if !s
        .bytes()
        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
    {
        return None;
    }
    Some(s)
}

// ─────────────────────────
// E-0225 工厂被调通道追加段（唯一通道=按槽间接读；E-0225 事实①）
// ─────────────────────────
//
// 证据：docs/evidence/e0225.md 事实①——33 注册工厂（0x6f076820..0x6f0775a0，
// 即本表逐行工厂字段）+ 默认厂 0x6f073bc0 经全 .text E8 rel32 扫描**零直调**；
// 每厂全库恰 1 处 dword 数据引用=主表 0x6f956ee8 本身槽位（探针 D 节+本段
// tests/fdf_factory_e0225.rs 活档复扫钉死）。因此工厂的唯一被调通道 =
// FUN_6f078a00 按槽 idx 读 `PTR_FUN_6f956eec[idx*2]` 后间接调用
// （读式=本表工厂字段寻址：槽址 +4，步长 ENTRY_SIZE，E-0173 事实③在档）。
// 工厂体形态（Ordinal_401(尺寸,"IFDFile.cpp",行)→构造体，字面实参=注册槽位
// id）引 E-0050/E-0052 在档，本模块不重复展开。

/// 按槽工厂调用体 `FUN_6f078a00`（33 注册工厂+默认厂唯一被调通道，事实①）。
pub const SLOT_FACTORY_CALLER: u32 = 0x6f07_8a00;

/// 条目内工厂 dword 偏移：槽址 + 4（`PTR_FUN_6f956eec` 的每槽步进单元）。
pub const FACTORY_FIELD_OFF: u32 = 4;

/// 槽 0 工厂字段 VA = `PTR_FUN_6f956eec`（E-0173 事实③槽读式的表基锚）。
pub const FACTORY_FIELD_TABLE_VA: u32 = TABLE_VA + FACTORY_FIELD_OFF;

impl<'a> FrameType<'a> {
    /// 本项工厂字段 VA（`FACTORY_FIELD_TABLE_VA + index*ENTRY_SIZE`；
    /// FUN_6f078a00 槽读的间接调用目标字段）。
    pub fn factory_field_va(&self) -> u32 {
        self.slot_va + FACTORY_FIELD_OFF
    }
}

impl<'a> FrameTypes<'a> {
    /// FUN_6f078a00 按槽读模型：槽位 → 表项（工厂间接调用的唯一目标面）。
    /// 越界（含 ≥33）返 `None`——槽读通道只覆盖主表 33 槽（派生名不走本通道，
    /// E-0173 派生兜底在 `fdf::registry` 面建模）。
    pub fn slot_factory(&self, index: usize) -> Option<FrameType<'a>> {
        self.types.get(index).copied()
    }
}
