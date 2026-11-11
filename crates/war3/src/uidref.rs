//! UI 资源引用闭包（E-0042）：把 FDF AST 里的静态引用抽成清单，并对**路径类**引用给出
//! 对归档的在档性判定。
//!
//! 适用范围与边界（E-0042）：
//! - 只做**引用抽取 + 在档性判定**，不解释引用语义。值形态（路径 / 名字）按语料实测判定：
//!   含反斜杠即路径，否则是名字；名字类**不当路径探档**（解析表不在 FDF 语料内，未决②）。
//! - `.mdl` 引用在基准档里以同名 `.mdx` 存在（11/11），本模块只把它记为候选名
//!   （[`model_extension_variant`]），**不断言原版会做扩展名替换**（未决①）。
//! - 引用键只取语料实测出现的 13 个（[`RefKey`]）；未列出的键一律不收，避免用经验扩充。

use crate::fdf::{Block, Document, Entry, Stmt, Value};
use crate::mpq::{crypt::CryptTable, Archive};

/// FDF 里携带资源引用的键（E-0042 §引用键直方图，13 键全部为语料实测）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RefKey {
    IncludeFile,
    BackgroundArt,
    BackdropBackground,
    BackdropBottomFile,
    BackdropCornerFile,
    BackdropEdgeFile,
    BackdropLeftFile,
    BackdropRightFile,
    BackdropTopFile,
    HighlightAlphaFile,
    /// `Texture` 模板体内的 `File`（值有两种形态：贴图名，或带路径的贴图）。
    TextureFile,
    FrameFont,
    Font,
}

impl RefKey {
    pub const ALL: [RefKey; 13] = [
        RefKey::IncludeFile,
        RefKey::BackgroundArt,
        RefKey::BackdropBackground,
        RefKey::BackdropBottomFile,
        RefKey::BackdropCornerFile,
        RefKey::BackdropEdgeFile,
        RefKey::BackdropLeftFile,
        RefKey::BackdropRightFile,
        RefKey::BackdropTopFile,
        RefKey::HighlightAlphaFile,
        RefKey::TextureFile,
        RefKey::FrameFont,
        RefKey::Font,
    ];

    /// FDF 键名（大小写敏感，与语料一致）。
    pub fn from_name(name: &str) -> Option<RefKey> {
        Some(match name {
            "IncludeFile" => RefKey::IncludeFile,
            "BackgroundArt" => RefKey::BackgroundArt,
            "BackdropBackground" => RefKey::BackdropBackground,
            "BackdropBottomFile" => RefKey::BackdropBottomFile,
            "BackdropCornerFile" => RefKey::BackdropCornerFile,
            "BackdropEdgeFile" => RefKey::BackdropEdgeFile,
            "BackdropLeftFile" => RefKey::BackdropLeftFile,
            "BackdropRightFile" => RefKey::BackdropRightFile,
            "BackdropTopFile" => RefKey::BackdropTopFile,
            "HighlightAlphaFile" => RefKey::HighlightAlphaFile,
            "File" => RefKey::TextureFile,
            "FrameFont" => RefKey::FrameFont,
            "Font" => RefKey::Font,
            _ => return None,
        })
    }

    pub fn as_str(self) -> &'static str {
        match self {
            RefKey::IncludeFile => "IncludeFile",
            RefKey::BackgroundArt => "BackgroundArt",
            RefKey::BackdropBackground => "BackdropBackground",
            RefKey::BackdropBottomFile => "BackdropBottomFile",
            RefKey::BackdropCornerFile => "BackdropCornerFile",
            RefKey::BackdropEdgeFile => "BackdropEdgeFile",
            RefKey::BackdropLeftFile => "BackdropLeftFile",
            RefKey::BackdropRightFile => "BackdropRightFile",
            RefKey::BackdropTopFile => "BackdropTopFile",
            RefKey::HighlightAlphaFile => "HighlightAlphaFile",
            RefKey::TextureFile => "File",
            RefKey::FrameFont => "FrameFont",
            RefKey::Font => "Font",
        }
    }
}

/// 引用值形态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RefKind {
    /// `IncludeFile` 指向的 FDF 档（路径）。
    Include,
    /// `.mdl`/`.mdx` 路径（`BackgroundArt`）。
    ModelPath,
    /// `.blp`/`.tga` 路径（Backdrop 族 / HighlightAlphaFile）。
    TexturePath,
    /// 裸贴图名（无扩展名），需另一张名→档表才能落盘（未决②）。
    TextureName,
    /// 字体名（`FrameFont`/`Font`），同样需字体表（E-0040 线）。
    FontName,
    /// 键命中但形态既非已知路径也非贴图名——出现即须登记，不许静默归类。
    Unclassified,
}

/// 一条静态引用。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ref {
    /// 来源 FDF 档名（MPQ 内路径）。
    pub source: String,
    pub key: RefKey,
    pub value: String,
    pub kind: RefKind,
}

/// 值是否为路径形态（语料口径：含反斜杠）。
pub fn is_path(value: &str) -> bool {
    value.contains('\\')
}

fn extension(value: &str) -> Option<String> {
    let dot = value.rfind('.')?;
    let ext = value[dot + 1..].to_ascii_lowercase();
    if ext.is_empty() || ext.contains('\\') {
        return None;
    }
    Some(ext)
}

impl RefKey {
    fn kind(self, value: &str) -> RefKind {
        match self {
            RefKey::IncludeFile => RefKind::Include,
            RefKey::FrameFont | RefKey::Font => RefKind::FontName,
            _ if is_path(value) => match extension(value).as_deref() {
                Some("mdl") | Some("mdx") => RefKind::ModelPath,
                Some("blp") | Some("tga") => RefKind::TexturePath,
                _ => RefKind::Unclassified,
            },
            RefKey::TextureFile
            | RefKey::BackdropBackground
            | RefKey::BackdropBottomFile
            | RefKey::BackdropCornerFile
            | RefKey::BackdropEdgeFile
            | RefKey::BackdropLeftFile
            | RefKey::BackdropRightFile
            | RefKey::BackdropTopFile
            | RefKey::HighlightAlphaFile => RefKind::TextureName,
            RefKey::BackgroundArt => RefKind::Unclassified,
        }
    }
}

fn value_text(v: &Value) -> &str {
    match v {
        Value::Str(s) | Value::Num(s) | Value::Ident(s) => s,
    }
}

fn walk_block(block: &Block, source: &str, out: &mut Vec<Ref>) {
    for entry in &block.entries {
        match entry {
            Entry::Layer { body, .. } => walk_block(body, source, out),
            Entry::Frame(f) => walk_block(&f.body, source, out),
            Entry::Element(el) => walk_block(&el.body, source, out),
            Entry::Property { name, values } => {
                let Some(key) = RefKey::from_name(name) else {
                    continue;
                };
                let Some(first) = values.first() else {
                    continue;
                };
                let value = value_text(first).to_string();
                let kind = key.kind(&value);
                out.push(Ref {
                    source: source.to_string(),
                    key,
                    value,
                    kind,
                });
            }
        }
    }
}

/// 抽取一档 FDF 的静态引用（按源文件出现序；`StringList` 不入引用）。
pub fn collect(source: &str, doc: &Document) -> Vec<Ref> {
    let mut out = Vec::new();
    for stmt in &doc.stmts {
        match stmt {
            Stmt::IncludeFile { path } => out.push(Ref {
                source: source.to_string(),
                key: RefKey::IncludeFile,
                value: path.clone(),
                kind: RefKind::Include,
            }),
            Stmt::Frame(f) => walk_block(&f.body, source, &mut out),
            Stmt::Template(t) => walk_block(&t.body, source, &mut out),
            Stmt::StringList(_) => {}
        }
    }
    out
}

/// `.mdl` → `.mdx` 候选名（E-0042 现象：11/11 个 `.mdl` 引用在档内以 `.mdx` 存在）。
///
/// **这不是已证的替代规则**：原版是否在装载时换扩展名，须由模型装载路径的 REA 证据定案
/// （E-0042 未决①）。仅供在档性报告生成候选名，不得据此认定「资源不缺」。
pub fn model_extension_variant(path: &str) -> Option<String> {
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".mdl") {
        Some(format!("{}.mdx", &path[..path.len() - 4]))
    } else {
        None
    }
}

/// 一个路径引用在给定归档集合（须按覆盖序传入）里的落地情况。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Presence {
    /// 原名命中。
    Exact { archive: usize },
    /// 原名未命中，[`model_extension_variant`] 的候选名命中（现象，不是已证规则）。
    Variant { archive: usize, name: String },
    /// 原名与候选名都未命中（须给全名单）。
    Missing,
}

/// 按覆盖序对归档集合做在档性判定（只用哈希表查找，不解压）。
pub fn presence(archives: &[Archive], crypt: &CryptTable, path: &str) -> Presence {
    if let Some(i) = archives
        .iter()
        .position(|a| a.find(crypt, path.as_bytes()).is_some())
    {
        return Presence::Exact { archive: i };
    }
    if let Some(alt) = model_extension_variant(path) {
        if let Some(i) = archives
            .iter()
            .position(|a| a.find(crypt, alt.as_bytes()).is_some())
        {
            return Presence::Variant {
                archive: i,
                name: alt,
            };
        }
    }
    Presence::Missing
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fdf;

    #[test]
    fn kind_resolution_is_form_driven() {
        assert_eq!(
            RefKey::BackdropBackground.kind("UI\\x.blp"),
            RefKind::TexturePath
        );
        assert_eq!(
            RefKey::BackdropBackground.kind("EscMenuBorder"),
            RefKind::TextureName
        );
        assert_eq!(RefKey::BackgroundArt.kind("UI\\a.MDL"), RefKind::ModelPath);
        assert_eq!(RefKey::BackgroundArt.kind("Logo"), RefKind::Unclassified);
        assert_eq!(RefKey::FrameFont.kind("MasterFont"), RefKind::FontName);
        assert_eq!(RefKey::IncludeFile.kind("UI\\x.fdf"), RefKind::Include);
        // 未知扩展名的路径不得被猜成贴图。
        assert_eq!(
            RefKey::HighlightAlphaFile.kind("UI\\x.xyz"),
            RefKind::Unclassified
        );
    }

    #[test]
    fn include_statement_is_collected_first() {
        let doc = fdf::parse("IncludeFile \"UI\\FrameDef\\A.fdf\"\n").unwrap();
        let refs = collect("t.fdf", &doc);
        assert_eq!(refs.len(), 1);
        assert_eq!(refs[0].key, RefKey::IncludeFile);
        assert_eq!(refs[0].kind, RefKind::Include);
        assert_eq!(refs[0].value, "UI\\FrameDef\\A.fdf");
    }

    #[test]
    fn nested_and_layer_bodies_are_walked() {
        let text = "Frame \"FRAME\" \"F\" {\n  Layer \"L\" {\n    BackdropBackground \"UI\\a.blp\",\n  }\n  \
                    Texture \"T\" {\n    File \"ConsoleTexture01\",\n  }\n}\n";
        let doc = fdf::parse(text).unwrap();
        let refs = collect("t.fdf", &doc);
        let got: Vec<(RefKey, RefKind)> = refs.iter().map(|r| (r.key, r.kind)).collect();
        assert_eq!(
            got,
            vec![
                (RefKey::BackdropBackground, RefKind::TexturePath),
                (RefKey::TextureFile, RefKind::TextureName),
            ]
        );
    }

    #[test]
    fn mdl_variant_only_for_mdl() {
        assert_eq!(
            model_extension_variant("UI\\Glues\\A\\A.mdl").as_deref(),
            Some("UI\\Glues\\A\\A.mdx")
        );
        assert_eq!(
            model_extension_variant("UI\\A.MDL").as_deref(),
            Some("UI\\A.mdx")
        );
        assert_eq!(model_extension_variant("UI\\A.blp"), None);
    }
}
