//! TOC（Table of Contents）解析与 TOC 驱动的全量资源图。
//!
//! TOC 语法以真档 `ui/framedef/framedef.toc`（1.27 语料提取，UI_PARITY_PLAN
//! §四）为准：每行一个 FDF 路径（反斜杠分隔）；`//` 注释与空行容忍；
//! CRLF/LF 皆可。路径统一归一成正斜杠，大小写不敏感去重、保留首现序。
//!
//! 资源图在其上累积：按有效 FDF 顺序收集 Texture/Font/Model 等资源声明
//! （模板名/属性键 + 路径或皮肤键 + 来源 FDF），形成可追溯的全量资源清单。
//! 这是清单层，不是布局引擎；`NormalTexture` 等模板引用不属于资源路径，
//! 由 Texture 模板声明本身承载。
use std::collections::HashSet;

use super::Entry;

/// 解析 TOC 文本为有序 FDF 路径列表。
///
/// 反斜杠归一成正斜杠；`//` 起的注释（整行或行尾）与空行跳过；
/// 大小写不敏感去重，保留首现序（与 MPQ 大小写不敏感查找一致）。
pub fn parse(source: &str) -> Vec<String> {
    let mut entries = Vec::new();
    let mut seen = HashSet::new();
    for line in source.trim_start_matches('\u{feff}').lines() {
        let line = line.split("//").next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let path = line.replace('\\', "/");
        if seen.insert(path.to_ascii_lowercase()) {
            entries.push(path);
        }
    }
    entries
}

/// 资源声明的种类。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ResourceKind {
    /// 顶层 `Texture "名" { File "…" }` 模板携带的文件路径或皮肤键
    Texture,
    /// 帧装饰属性（`File` / `HighlightAlphaFile`）携带的路径或皮肤键
    File,
    /// `Font` / `FrameFont` 属性引用的字体模板名
    Font,
    /// `Model` 属性携带的模型路径
    Model,
    /// `IncludeFile` 引用的其他 FDF（文件图，非素材）
    FdfInclude,
}

/// 一条资源声明：模板名/属性键 + 声明值 + 来源 FDF。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResourceDeclaration {
    pub kind: ResourceKind,
    /// Texture 的模板名；其余为属性键
    pub name: String,
    /// 素材路径、皮肤键或字体模板名（按 kind 而定）
    pub value: String,
    /// 声明所在 FDF 的来源标识（调用方传入，按收集顺序累积）
    pub source: String,
}

/// TOC 驱动的全量资源图：有效 FDF 集 + 逐条资源声明。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ResourceMap {
    /// 有效 FDF 集（收集顺序去重保留，即 TOC 顺序）
    pub fdf_files: Vec<String>,
    pub declarations: Vec<ResourceDeclaration>,
}

impl ResourceMap {
    /// 收集一份已解析 FDF（[`super::parse`] 产物）的资源声明并登记来源。
    pub fn collect(&mut self, source: &str, entries: &[Entry]) {
        if !self.fdf_files.iter().any(|f| f == source) {
            self.fdf_files.push(source.to_string());
        }
        collect_entries(source, entries, &mut self.declarations);
    }

    /// 按种类过滤的声明子序列。
    pub fn declarations_of(
        &self,
        kind: ResourceKind,
    ) -> impl Iterator<Item = &ResourceDeclaration> {
        self.declarations.iter().filter(move |d| d.kind == kind)
    }

    /// 去重后的素材值清单（kind + value；大小写不敏感去重、首现序）。
    /// `FdfInclude` 是 FDF 文件图而非素材，不进清单（用
    /// [`Self::declarations_of`] 单取）。
    pub fn unique_values(&self) -> Vec<(ResourceKind, &str)> {
        let mut values = Vec::new();
        let mut seen = HashSet::new();
        for d in &self.declarations {
            if d.kind == ResourceKind::FdfInclude {
                continue;
            }
            if seen.insert((d.kind, d.value.to_ascii_lowercase())) {
                values.push((d.kind, d.value.as_str()));
            }
        }
        values
    }
}

/// 递归收集：`Texture` 声明的 `File` 子属性归入 Texture（不再按通用
/// File 重复计）；其余条目收集资源属性并继续下钻。
fn collect_entries(source: &str, entries: &[Entry], out: &mut Vec<ResourceDeclaration>) {
    for e in entries {
        let key = e.values.first().map(String::as_str).unwrap_or("");
        if key == "Texture" && e.values.len() >= 2 {
            for child in e.children.as_deref().unwrap_or(&[]) {
                if child.values.first().map(String::as_str) == Some("File") {
                    if let Some(value) = child.values.get(1) {
                        push_decl(out, source, ResourceKind::Texture, &e.values[1], value);
                    }
                }
            }
            continue;
        }
        collect_property(source, key, e, out);
        if let Some(children) = &e.children {
            collect_entries(source, children, out);
        }
    }
}

/// 收集单条资源属性声明（`File`/`HighlightAlphaFile`/`Font`/`FrameFont`/
/// `Model`/`IncludeFile`，需带一个值参数）。
fn collect_property(source: &str, key: &str, e: &Entry, out: &mut Vec<ResourceDeclaration>) {
    let kind = match key {
        "File" | "HighlightAlphaFile" => ResourceKind::File,
        "Font" | "FrameFont" => ResourceKind::Font,
        "Model" => ResourceKind::Model,
        "IncludeFile" => ResourceKind::FdfInclude,
        _ => return,
    };
    if let Some(value) = e.values.get(1) {
        push_decl(out, source, kind, key, value);
    }
}

/// 追加声明，完全相同的（kind, name, value, source）去重、保留首现序。
/// value 的反斜杠归一为正斜杠（与 [`parse`] 同口径）。
fn push_decl(
    out: &mut Vec<ResourceDeclaration>,
    source: &str,
    kind: ResourceKind,
    name: &str,
    value: &str,
) {
    let decl = ResourceDeclaration {
        kind,
        name: name.to_string(),
        value: value.replace('\\', "/"),
        source: source.to_string(),
    };
    if !out.contains(&decl) {
        out.push(decl);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toc_normalizes_and_keeps_order() {
        let toc = parse("UI\\FrameDef\\A.fdf\r\nUI/FrameDef/B.fdf\n");
        assert_eq!(toc, ["UI/FrameDef/A.fdf", "UI/FrameDef/B.fdf"]);
    }

    #[test]
    fn toc_skips_comments_and_blank_lines() {
        let toc = parse("// lead\r\nA.fdf // trailing\r\n\r\n   \nB.fdf");
        assert_eq!(toc, ["A.fdf", "B.fdf"]);
    }

    #[test]
    fn toc_dedups_case_insensitive_keeping_first() {
        let toc = parse("UI\\A.fdf\nui/a.fdf\nUI\\B.fdf");
        assert_eq!(toc, ["UI/A.fdf", "UI/B.fdf"]);
    }
}
