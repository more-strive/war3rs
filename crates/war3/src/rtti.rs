//! MSVC RTTI 与 vtable 静态读取（Game.dll `.rdata`）。
//!
//! 证据：E-0002（RTTI 类名全表 `.?AV…`）、E-0004b（CGlueMgr 真 vtable `0x6f97c3f8`、
//! 构造汇编 `MOV [ESI],0x6f97c3f8` / `MOV [ESI+0xb4],0x6f97c4e0`）、E-0031（本实现 +
//! 真档回归；COL 类名与 ctor 存储偏移不一致的勘定）。
//!
//! 只实现本档实证过的形态：
//! - vtable = `[槽…][RTTI Complete Object Locator 指针]`（槽全是 `.text` 内地址）；
//! - COL = `{u32 signature, u32 offset, u32 cdOffset, td*, chd*}`；
//! - TypeDescriptor = `{vfptr, spare, char name[]}`，name 为 `.?AV<类名>@@` / `.?AU<名字>@@`。
//!
//! **`COL.offset` 不是对象布局判据**：CGlueMgr 的 COL 写 `0xb4`，而构造函数把该 vtable 写在
//! `this+0`（见 E-0031）。类层次含 7 个基类（多继承），该字段只在某个最派生布局下成立，
//! 单独使用会得出错误偏移。布局以构造/使用点汇编为准。
//!
//! 未实现（未取证）：虚基类 `vtordisp` 调整、`pClassDescriptor` 的 BaseClassDescriptor 逐字段、
//! 完整 C++ 名字反修饰（模板/嵌套/限定名一律返回 `None`，不做近似）。

use crate::pe::PeImage;

/// vtable 最大扫描槽数（防跑飞；本档最长 57 槽）。
pub const MAX_SLOTS: usize = 256;
/// TypeDescriptor 名字读取上限。
const NAME_MAX: usize = 256;

/// 读取失败原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RttiError {
    /// 槽/结构不在文件映射内。
    Unreadable { va: u32 },
    /// 槽数超过 `MAX_SLOTS` 仍未见表尾。
    TooManySlots { base_va: u32 },
    /// 表尾指针指向不可读的 RTTI 结构（签名或类型描述符不合法）。
    BadLocator { va: u32 },
}

/// 类型描述符（只取名字）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeDescriptor<'a> {
    /// 描述符地址。
    pub va: u32,
    /// 原始修饰名（如 `.?AVCGlueMgr@@`）。
    pub raw_name: &'a str,
    /// 反修饰后的类/结构名；模板、嵌套、限定名等未覆盖形态为 `None`。
    pub class_name: Option<&'a str>,
}

/// RTTI Complete Object Locator。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompleteObjectLocator<'a> {
    /// 结构地址。
    pub va: u32,
    /// 签名（本档两处均为 0）。
    pub signature: u32,
    /// vtable 指针相对完整对象的偏移（**非布局判据**，见模块文档）。
    pub offset: u32,
    /// 构造位移（本档为 0）。
    pub cd_offset: u32,
    /// 类型描述符。
    pub type_descriptor: TypeDescriptor<'a>,
    /// Class Hierarchy Descriptor 地址（含基类数组，未展开）。
    pub class_hierarchy_va: u32,
}

/// 一张 vtable：槽序列 + 表尾指针（RTTI 定位器或其它）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VTable<'a> {
    /// 表基址。
    pub base_va: u32,
    /// 代码槽（依序）。
    pub slots: Vec<u32>,
    /// 表尾指针所在地址（`base_va + slots.len()*4`）。
    pub terminator_va: u32,
    /// 表尾指针原值。
    pub terminator: u32,
    /// 表尾指针解析出的 RTTI 定位器；不是合法定位器时为 `None`（表尾另有其物）。
    pub locator: Option<CompleteObjectLocator<'a>>,
}

impl VTable<'_> {
    /// 槽数。
    pub fn len(&self) -> usize {
        self.slots.len()
    }

    /// 是否空表。
    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }

    /// 第 `index` 槽（0 起）。
    pub fn slot(&self, index: usize) -> Option<u32> {
        self.slots.get(index).copied()
    }
}

/// 该地址是否落在 `.text`（代码段）内。
///
/// 入参是**绝对 VA**（vtable 槽里存的是重定位后的 VA），段表里存的是 RVA，须先换算。
pub fn is_code(pe: &PeImage<'_>, va: u32) -> bool {
    let Some(rva) = pe.va_to_rva(va) else {
        return false;
    };
    let Some(text) = pe.section(".text") else {
        return false;
    };
    let span = text.virtual_size.max(text.raw_size);
    rva >= text.virtual_address && rva < text.virtual_address.saturating_add(span)
}

/// 反修饰本档使用的两种 RTTI 名形态：`.?AV<类名>@@`、`.?AU<结构名>@@`。
///
/// 只接受纯标识符内部名（字母/数字/下划线）；模板（含 `$`）、嵌套（含 `@`）、
/// 限定名一律返回 `None`——不做近似，避免把不认识的修饰名当类名。
pub fn demangle_class_name(raw: &str) -> Option<&str> {
    let rest = raw.strip_prefix(".?A")?;
    let (kind, rest) = rest.split_at_checked(1)?;
    if kind != "V" && kind != "U" {
        return None;
    }
    let inner = rest.strip_suffix("@@")?;
    if inner.is_empty()
        || !inner
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return None;
    }
    Some(inner)
}

/// 读 RTTI 定位器（签名须为 0/1，且类型描述符名须为 `. ?A` 形态）。
pub fn read_locator<'a>(pe: &PeImage<'a>, va: u32) -> Option<CompleteObjectLocator<'a>> {
    let signature = read_u32_va(pe, va)?;
    if signature > 1 {
        return None;
    }
    let offset = read_u32_va(pe, va + 4)?;
    let cd_offset = read_u32_va(pe, va + 8)?;
    let td_va = read_u32_va(pe, va + 12)?;
    let chd_va = read_u32_va(pe, va + 16)?;
    // TypeDescriptor: {vfptr, spare, name[]} → 名字在 +8。
    let raw_name = pe.cstr(pe.va_to_rva(td_va.checked_add(8)?)?, NAME_MAX)?;
    if !raw_name.starts_with(".?A") {
        return None;
    }
    Some(CompleteObjectLocator {
        va,
        signature,
        offset,
        cd_offset,
        type_descriptor: TypeDescriptor {
            va: td_va,
            raw_name,
            class_name: demangle_class_name(raw_name),
        },
        class_hierarchy_va: chd_va,
    })
}

/// 读一张 vtable：从 `base_va` 依次读槽，遇到非 `.text` 地址即视为表尾。
///
/// 表尾指针若解析为 RTTI 定位器则填入 `locator`，否则保留原值且 `locator = None`
/// （本档 `0x6f97c508` 起 6 槽表即此形态：表尾是 `__FILE__` 串，不是定位器）。
pub fn read_vtable<'a>(pe: &PeImage<'a>, base_va: u32) -> Result<VTable<'a>, RttiError> {
    let mut slots: Vec<u32> = Vec::new();
    let mut va = base_va;
    loop {
        if slots.len() >= MAX_SLOTS {
            return Err(RttiError::TooManySlots { base_va });
        }
        let word = read_u32_va(pe, va).ok_or(RttiError::Unreadable { va })?;
        if !is_code(pe, word) {
            return Ok(VTable {
                base_va,
                slots,
                terminator_va: va,
                terminator: word,
                locator: read_locator(pe, word),
            });
        }
        slots.push(word);
        va += 4;
    }
}

fn read_u32_va(pe: &PeImage<'_>, va: u32) -> Option<u32> {
    pe.read_u32(pe.va_to_rva(va)?)
}
