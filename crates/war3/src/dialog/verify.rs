//! 活档验证器族（DialogVerifyError+mismatch/unreadable/td_name+verify_table/row/generator/registry/generators+all_rows/find）。
/// TypeDescriptor 名字读取上限。
const NAME_MAX: usize = 96;
use super::registry::{
    ClassRow, GeneratorPair, GENERATOR_PAIRS, IN_GAME, SCRIPT_DOMAIN, SHARED_BASES,
};
use crate::pe::PeImage;
use crate::rtti::{read_locator, read_vtable, CompleteObjectLocator};

/// 活档校验失败原因。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DialogVerifyError {
    /// 期望值与活档字节不符（`class`/`field` 定位，值为十六进制或原串）。
    Mismatch {
        class: &'static str,
        field: &'static str,
        expected: String,
        found: String,
    },
    /// 结构不可读（TD/COL/vtable 越界或非法）。
    Unreadable {
        class: &'static str,
        field: &'static str,
        va: u32,
    },
}

pub(crate) fn mismatch(
    class: &'static str,
    field: &'static str,
    expected: impl Into<String>,
    found: impl Into<String>,
) -> DialogVerifyError {
    DialogVerifyError::Mismatch {
        class,
        field,
        expected: expected.into(),
        found: found.into(),
    }
}

pub(crate) fn unreadable(class: &'static str, field: &'static str, va: u32) -> DialogVerifyError {
    DialogVerifyError::Unreadable { class, field, va }
}

pub(crate) fn read_u32_va(pe: &PeImage<'_>, va: u32) -> Option<u32> {
    pe.read_u32(pe.va_to_rva(va)?)
}

/// 读 vtable 前 4 字节处的 RTTI 定位器（E-0084 vt-4 约定）。
pub fn locator_before<'a>(pe: &PeImage<'a>, vt_va: u32) -> Option<CompleteObjectLocator<'a>> {
    if vt_va < 4 {
        return None;
    }
    read_locator(pe, read_u32_va(pe, vt_va - 4)?)
}

/// TD 名（TypeDescriptor +8 处 C 串）。
fn td_name<'a>(pe: &PeImage<'a>, td_va: u32) -> Option<&'a str> {
    pe.cstr(pe.va_to_rva(td_va.checked_add(8)?)?, NAME_MAX)
}

/// 校验一行主表（或次表）的 (COL, vtable) 配对四件套：
/// vt-4 回指、COL→TD 名链、`COL.offset`、槽计数。
fn verify_table(
    pe: &PeImage<'_>,
    class: &'static str,
    field: &'static str,
    td_va: u32,
    raw_name: &str,
    col_va: u32,
    col_offset: u32,
    vt_va: u32,
    slots: usize,
) -> Result<(), DialogVerifyError> {
    let back = read_u32_va(pe, vt_va.wrapping_sub(4))
        .ok_or_else(|| unreadable(class, field, vt_va - 4))?;
    if back != col_va {
        return Err(mismatch(
            class,
            field,
            format!("{col_va:#x}"),
            format!("{back:#x}"),
        ));
    }
    let col = read_locator(pe, col_va).ok_or_else(|| unreadable(class, field, col_va))?;
    if col.type_descriptor.va != td_va {
        return Err(mismatch(
            class,
            field,
            format!("COL.td={td_va:#x}"),
            format!("COL.td={:#x}", col.type_descriptor.va),
        ));
    }
    if col.type_descriptor.raw_name != raw_name {
        return Err(mismatch(
            class,
            field,
            raw_name,
            col.type_descriptor.raw_name,
        ));
    }
    if col.offset != col_offset {
        return Err(mismatch(
            class,
            field,
            format!("{col_offset:#x}"),
            format!("{:#x}", col.offset),
        ));
    }
    let vt = read_vtable(pe, vt_va).map_err(|_| unreadable(class, field, vt_va))?;
    if vt.len() != slots {
        return Err(mismatch(
            class,
            field,
            format!("{slots} 槽"),
            format!("{} 槽", vt.len()),
        ));
    }
    Ok(())
}

/// 活档校验一行类登记：TD 名 → （多态时）主表四件套 → 次表四件套。
///
/// 非多态行（`col_va == 0`，如 CQuestNode）只验 TD 名。
pub fn verify_row(pe: &PeImage<'_>, row: &ClassRow) -> Result<(), DialogVerifyError> {
    let name = td_name(pe, row.td_va).ok_or_else(|| unreadable(row.name, "td_name", row.td_va))?;
    if name != row.raw_name {
        return Err(mismatch(row.name, "td_name", row.raw_name, name));
    }
    if row.col_va == 0 {
        // 非多态：登记行不允许再挂 vtable。
        debug_assert!(row.vt_va == 0 && row.secondary.is_none());
        return Ok(());
    }
    verify_table(
        pe,
        row.name,
        "vtable",
        row.td_va,
        row.raw_name,
        row.col_va,
        row.col_offset,
        row.vt_va,
        row.slots,
    )?;
    if let Some(sec) = row.secondary {
        verify_table(
            pe,
            row.name,
            "secondary",
            row.td_va,
            row.raw_name,
            sec.col_va,
            sec.col_offset,
            sec.vt_va,
            sec.slots,
        )?;
    }
    Ok(())
}

/// 活档校验一行生成器对：3 槽表四件套 + 两个模板修饰名。
///
/// 模板名 = E-0084 摘要名 `InstanceGenerator@V<T>`/`TInstanceAllocator@V<T>` 的
/// 标准 MSVC 修饰：`.?AV?$InstanceGenerator@V<T>@@@@` / `.?AV?$TInstanceAllocator@V<T>@@@@`。
pub fn verify_generator(pe: &PeImage<'_>, pair: &GeneratorPair) -> Result<(), DialogVerifyError> {
    let gen_raw = format!(".?AV?$InstanceGenerator@V{}@@@@", pair.class);
    let alloc_raw = format!(".?AV?$TInstanceAllocator@V{}@@@@", pair.class);
    // 分配器 TD 名（无 COL，非多态）。
    let name = td_name(pe, pair.alloc_td_va)
        .ok_or_else(|| unreadable(pair.class, "alloc_td_name", pair.alloc_td_va))?;
    if name != alloc_raw {
        return Err(mismatch(pair.class, "alloc_td_name", alloc_raw, name));
    }
    // 生成器表：vt-4 回指 + COL→TD 名链（TD VA 由链路取得，不单独登记）。
    let back = read_u32_va(pe, pair.gen_vt_va - 4)
        .ok_or_else(|| unreadable(pair.class, "generator", pair.gen_vt_va - 4))?;
    if back != pair.gen_col_va {
        return Err(mismatch(
            pair.class,
            "generator",
            format!("{:#x}", pair.gen_col_va),
            format!("{back:#x}"),
        ));
    }
    let col = read_locator(pe, pair.gen_col_va)
        .ok_or_else(|| unreadable(pair.class, "generator", pair.gen_col_va))?;
    if col.type_descriptor.raw_name != gen_raw {
        return Err(mismatch(
            pair.class,
            "generator",
            gen_raw,
            col.type_descriptor.raw_name,
        ));
    }
    let vt = read_vtable(pe, pair.gen_vt_va)
        .map_err(|_| unreadable(pair.class, "generator", pair.gen_vt_va))?;
    if vt.len() != 3 {
        return Err(mismatch(
            pair.class,
            "generator",
            "3 槽",
            format!("{} 槽", vt.len()),
        ));
    }
    Ok(())
}

/// 全注册表活档校验；返回通过的行数（34）。
pub fn verify_registry(pe: &PeImage<'_>) -> Result<usize, DialogVerifyError> {
    let mut n = 0;
    for row in all_rows() {
        verify_row(pe, row)?;
        n += 1;
    }
    Ok(n)
}

/// 全生成器对活档校验；返回通过对数（10）。
pub fn verify_generators(pe: &PeImage<'_>) -> Result<usize, DialogVerifyError> {
    let mut n = 0;
    for pair in GENERATOR_PAIRS.iter() {
        verify_generator(pe, pair)?;
        n += 1;
    }
    Ok(n)
}

/// 全部登记行（脚本域 17 + 对局内 12 + 共享基族 5）。
pub fn all_rows() -> impl Iterator<Item = &'static ClassRow> {
    SCRIPT_DOMAIN
        .iter()
        .chain(IN_GAME.iter())
        .chain(SHARED_BASES.iter())
}

/// 按类名查登记行。
pub fn find(name: &str) -> Option<&'static ClassRow> {
    all_rows().find(|row| row.name == name)
}

// ---------------------------------------------------------------------------
// 第十四面：JASS 类型 ID 码域→语料对合（E-0178 H2/E-0197 事实③ 消费 +
// E-0191 签名串族 + 语料侧 common.j（E-0130 生效档清单登记
// `Scripts\common.j`，War3Patch.mpq 166690B sha256 9cb04da1…），
// 2026-11-12 消费窗线三④）。
//
// 码域事实（E-0178 H2）：CAgent vt 0x6f950bd0 槽 7=类型 ID getter（return
// 0x2b616761）、槽 6=JASS 方法分发器（0x2b61676c 门 + param_1 四字符码
// switch）；E-0197 事实③：码域=JASS 类型 ID 命名空间（域级定案）。
// **解码规则未证**：码→语料类型名的映射规则不在库（'aga+'/'lga+' 与
// common.j 类型名的逐码对合=登记未决，不猜）；本面只承载码域常量 +
// **可证的签名串侧对合**（E-0191 句柄记号 ↔ 语料 type 声明，互证测试在
// tests/dialog_jass_corpus_e0197.rs 活档三向）。
// ---------------------------------------------------------------------------
