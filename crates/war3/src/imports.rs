//! 跨映像导入归属：把「序号导入」落到提供方 DLL 的导出条目，并反查提供方函数
//! 对宿主导入槽（`FF 15/FF 25`）的引用归属。
//!
//! 证据：E-0033（Game.dll 19 个导入描述符；Storm.dll 导出 Base=101 / 814 项 / 54 具名；
//! Game.dll 序号导入 112 项全归 Storm.dll；Storm.dll 直连 `Reg*` 的导出只有 304/429/430）。
//!
//! 边界：只做**静态结构**归属，不判断函数语义，也不推断运行期绑定（转发/延迟导入未取证）。
//! 插入归属依赖字节模式扫描，是区间近似（E-0033 已记录该口径）。

use crate::pe::{ExportDirectory, ImportName, PeError, PeImage};
use std::collections::{BTreeMap, BTreeSet};

/// 一个已解析的序号导入。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedImport {
    /// 提供方 DLL 名（原样取自导入描述符）。
    pub provider: String,
    /// 导入序号（IAT thunk 低 16 位）。
    pub ordinal: u16,
    /// 提供方导出入口 RVA。
    pub rva: u32,
    /// 提供方导出的修饰名（仅 54 项具名导出才有）。
    pub export_name: Option<String>,
}

/// 把一个映像的**序号导入**逐个解析到 `provider` 的导出表。
///
/// 只处理 `dll` 与 `provider_name` 大小写不敏感相等的描述符；序号在提供方导出表中
/// 找不到（空槽/越界）时跳过——不臆造条目。
pub fn resolve_ordinal_imports(
    importer: &PeImage<'_>,
    provider_name: &str,
    provider: &PeImage<'_>,
) -> Result<Vec<ResolvedImport>, PeError> {
    let Some(exports) = provider.export_directory()? else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for desc in importer.import_directory()? {
        if !desc.dll.eq_ignore_ascii_case(provider_name) {
            continue;
        }
        for symbol in desc.symbols {
            let ImportName::Ordinal(ordinal) = symbol.name else {
                continue;
            };
            let Some(entry) = exports.by_ordinal(ordinal as u32) else {
                continue;
            };
            out.push(ResolvedImport {
                provider: desc.dll.to_string(),
                ordinal,
                rva: entry.rva,
                export_name: entry.name.map(str::to_string),
            });
        }
    }
    Ok(out)
}

/// 取某提供方 DLL 在导入表中的符号名（按名导入的部分），去重保序。
pub fn imported_names(image: &PeImage<'_>, dll: &str) -> Result<Vec<String>, PeError> {
    let mut out: Vec<String> = Vec::new();
    for desc in image.import_directory()? {
        if !desc.dll.eq_ignore_ascii_case(dll) {
            continue;
        }
        for symbol in desc.symbols {
            if let ImportName::Name(name) = symbol.name {
                if !out.iter().any(|n| n == name) {
                    out.push(name.to_string());
                }
            }
        }
    }
    Ok(out)
}

/// 取某提供方 DLL 的**按序号**导入集合（升序去重）。
pub fn imported_ordinals(image: &PeImage<'_>, dll: &str) -> Result<Vec<u16>, PeError> {
    let mut out: BTreeSet<u16> = BTreeSet::new();
    for desc in image.import_directory()? {
        if !desc.dll.eq_ignore_ascii_case(dll) {
            continue;
        }
        for symbol in desc.symbols {
            if let ImportName::Ordinal(ordinal) = symbol.name {
                out.insert(ordinal);
            }
        }
    }
    Ok(out.into_iter().collect())
}

/// 反查：`image` 自身从 `dll` 按名导入的、名字以 `prefix` 开头的那些槽，被本映像
/// 哪些导出函数引用（`FF 15/FF 25` 命中点 → 导出序号区间归属）。
///
/// 返回 `序号 → {被引用的导入名}`。命中点落在首个导出起点之前时无法归属，丢弃。
pub fn import_slot_owners(
    image: &PeImage<'_>,
    dll: &str,
    prefix: &str,
) -> Result<BTreeMap<u32, BTreeSet<String>>, PeError> {
    let Some(exports) = image.export_directory()? else {
        return Ok(BTreeMap::new());
    };
    let mut slot_names: BTreeMap<u32, String> = BTreeMap::new();
    for desc in image.import_directory()? {
        if !desc.dll.eq_ignore_ascii_case(dll) {
            continue;
        }
        for symbol in desc.symbols {
            let ImportName::Name(name) = symbol.name else {
                continue;
            };
            if name.starts_with(prefix) {
                slot_names.insert(image.image_base() + symbol.iat_rva, name.to_string());
            }
        }
    }
    let refs = image.scan_iat_refs(&slot_names.keys().copied().collect::<Vec<_>>());
    Ok(attribute_refs(&exports, &slot_names, &refs))
}

/// 把命中点按导出区间归档（拆出来供测试单独覆盖）。
fn attribute_refs(
    exports: &ExportDirectory<'_>,
    slot_names: &BTreeMap<u32, String>,
    refs: &[crate::pe::SlotRef],
) -> BTreeMap<u32, BTreeSet<String>> {
    let mut out: BTreeMap<u32, BTreeSet<String>> = BTreeMap::new();
    for hit in refs {
        let Some(ordinal) = exports.owner_of_rva(hit.rva) else {
            continue;
        };
        if let Some(name) = slot_names.get(&hit.slot_va) {
            out.entry(ordinal).or_default().insert(name.clone());
        }
    }
    out
}
