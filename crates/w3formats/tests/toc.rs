//! TOC 解析与全量资源图语义锁（内联 fixture，无头可复现）。
//!
//! 语义底本：真档 `ui/framedef/framedef.toc`（1.27 语料提取，见
//! UI_PARITY_PLAN §四）——每行一个反斜杠 FDF 路径、无注释、CRLF。
//! 本文件锁定：注释/空行容错、去重保序、Texture/File/Font/IncludeFile
//! 收集规则与去重、TOC 驱动端到端；末尾一条「语料存在才跑」守卫测试
//! 用本地 `.w3cli-out` 提取产物回锁真档语义（缺席即 eprintln 跳过）。
use std::path::Path;

use w3formats::fdf::{
    self,
    toc::{self, ResourceKind},
};

fn sample_fdf() -> Vec<fdf::Entry> {
    fdf::parse(
        r#"// fixture
Texture "UpperMenuButtonBackground" {
    File "UpperMenuButtonTexture",
    TexCoord 0.0, 0.6640625, 0.0, 0.171875,
}
IncludeFile "UI\FrameDef\Glue\BattleNetTemplates.fdf",
Frame "SIMPLEFRAME" "Root" {
    Frame "BACKDROP" "Panel" {
        File "ConsoleTexture01",
    }
    HighlightAlphaFile "UI\Widgets\Glues\highlight.blp",
}
String "TextTemplate" {
    Font "MasterFont",0.01,
}
String "DisabledTemplate" INHERITS "TextTemplate" {
    FontColor 0.4 0.4 0.4,
}"#,
    )
    .unwrap()
}

#[test]
fn collect_gathers_texture_file_font_and_include() {
    let tree = sample_fdf();
    let mut map = toc::ResourceMap::default();
    map.collect("UI/FrameDef/Fixture.fdf", &tree);
    let find = |kind, name: &str, value: &str| {
        map.declarations_of(kind)
            .any(|d| d.name == name && d.value == value && d.source == "UI/FrameDef/Fixture.fdf")
    };
    // Texture 模板的 File 子属性按 Texture 计，且不再按通用 File 重复
    assert!(find(
        ResourceKind::Texture,
        "UpperMenuButtonBackground",
        "UpperMenuButtonTexture"
    ));
    assert!(!find(ResourceKind::File, "File", "UpperMenuButtonTexture"));
    assert!(find(ResourceKind::File, "File", "ConsoleTexture01"));
    assert!(find(
        ResourceKind::File,
        "HighlightAlphaFile",
        "UI/Widgets/Glues/highlight.blp"
    ));
    assert!(find(ResourceKind::Font, "Font", "MasterFont"));
    assert!(find(
        ResourceKind::FdfInclude,
        "IncludeFile",
        "UI/FrameDef/Glue/BattleNetTemplates.fdf"
    ));
    // INHERITS 未解析的属性不误收（FontColor 不是资源键）
    assert!(!map
        .declarations
        .iter()
        .any(|d| d.name == "FontColor" || d.value == "0.4 0.4 0.4"));
}

#[test]
fn collect_walks_nested_frames_and_dedups_identical() {
    let tree = fdf::parse(
        r#"Frame "SIMPLEFRAME" "A" {
            Frame "SIMPLEFRAME" "B" { File "Shared.blp", }
            File "Shared.blp",
        }"#,
    )
    .unwrap();
    let mut map = toc::ResourceMap::default();
    map.collect("a.fdf", &tree);
    let files: Vec<_> = map.declarations_of(ResourceKind::File).collect();
    assert_eq!(files.len(), 1, "同源同值声明去重：{files:?}");
    assert_eq!(files[0].value, "Shared.blp");
}

#[test]
fn toc_drives_full_resource_map() {
    let toc_entries = toc::parse("UI\\FrameDef\\A.fdf\r\nUI\\FrameDef\\B.fdf\nUI\\FrameDef\\A.fdf");
    assert_eq!(toc_entries.len(), 2, "重复条目去重");
    let sources = [
        ("UI/FrameDef/A.fdf", "Texture \"A\" { File \"tex/a.blp\", }"),
        (
            "UI/FrameDef/B.fdf",
            "String \"T\" { Font \"MasterFont\",0.01, }",
        ),
    ];
    let mut map = toc::ResourceMap::default();
    for (source, body) in sources {
        map.collect(source, &fdf::parse(body).unwrap());
    }
    assert_eq!(map.fdf_files, ["UI/FrameDef/A.fdf", "UI/FrameDef/B.fdf"]);
    assert_eq!(
        map.unique_values(),
        [
            (ResourceKind::Texture, "tex/a.blp"),
            (ResourceKind::Font, "MasterFont")
        ]
    );
}

#[test]
fn unique_values_dedups_case_insensitive_across_sources() {
    let mut map = toc::ResourceMap::default();
    map.collect("a.fdf", &fdf::parse(r#"File "UI\X.blp","#).unwrap());
    map.collect("b.fdf", &fdf::parse(r#"File "ui\x.blp","#).unwrap());
    assert_eq!(map.unique_values(), [(ResourceKind::File, "UI/X.blp")]);
    // 来源不同的同值声明保留两条（清单层去重只在 unique_values）
    assert_eq!(map.declarations.len(), 2);
}

/// 语料守卫：`.w3cli-out/fdf/ui/framedef`（本地忽略目录）在席才跑，
/// 回锁真档 TOC 语法与全量资源图规模；缺席即跳过。
#[test]
fn real_corpus_toc_and_resource_walk() {
    let corpus = Path::new("../../.w3cli-out/fdf/ui/framedef");
    let toc_path = corpus.join("framedef.toc");
    if !toc_path.is_file() {
        eprintln!("跳过：语料 {} 不在场", toc_path.display());
        return;
    }
    let toc_text = std::fs::read_to_string(&toc_path).unwrap();
    let entries = toc::parse(&toc_text);
    assert!(entries.len() >= 73, "TOC 条目缩水：{}", entries.len());
    assert_eq!(entries[0], "UI/FrameDef/GlobalStrings.fdf");
    assert!(
        entries
            .iter()
            .all(|e| e.to_ascii_lowercase().ends_with(".fdf")),
        "TOC 条目应全为 .fdf 路径"
    );

    // 语料树走读：全部 FDF 可解析，TOC 条目全部能在语料树里按大小写
    // 不敏感解析到（语料树是归档布局的小写镜像）
    let mut fdf_paths = Vec::new();
    walk_fdfs(corpus, &mut fdf_paths);
    // 磁盘路径归一成正斜杠再比对（Windows PathBuf 拼接产生反斜杠）
    let lowered: std::collections::HashSet<String> = fdf_paths
        .iter()
        .map(|p| p.to_string_lossy().replace('\\', "/").to_ascii_lowercase())
        .collect();
    let unresolved: Vec<_> = entries
        .iter()
        .filter(|e| !lowered.contains(&e.to_ascii_lowercase()))
        .collect();
    assert!(
        unresolved.is_empty(),
        "TOC 条目在语料树解析不到 {} 条：{unresolved:?}",
        unresolved.len()
    );

    let mut map = toc::ResourceMap::default();
    for path in &entries {
        let lowered = path.to_ascii_lowercase();
        let disk = fdf_paths
            .iter()
            .find(|p| p.to_string_lossy().replace('\\', "/").to_ascii_lowercase() == lowered)
            .unwrap();
        let bytes = std::fs::read(disk).unwrap();
        let text = String::from_utf8_lossy(&bytes);
        let tree = fdf::parse(&text).unwrap_or_else(|e| panic!("{path}: {e}"));
        map.collect(path, &tree);
    }
    assert_eq!(map.fdf_files.len(), entries.len());
    assert!(
        map.declarations_of(ResourceKind::Texture)
            .any(|d| d.name == "UpperMenuButtonBackground" && d.value == "UpperMenuButtonTexture"),
        "上按钮贴图模板声明应在图内"
    );
    assert!(
        map.declarations_of(ResourceKind::Font)
            .any(|d| d.value == "MasterFont"),
        "MasterFont 字体模板引用应在图内"
    );
    let unique = map.unique_values();
    eprintln!(
        "语料资源图：FDF {} 份，声明 {} 条，去重素材 {} 项",
        map.fdf_files.len(),
        map.declarations.len(),
        unique.len()
    );
    assert!(unique.len() >= 30, "去重素材清单缩水：{}", unique.len());
}

fn walk_fdfs(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            walk_fdfs(&path, out);
        } else if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("fdf"))
        {
            out.push(path);
        }
    }
}
