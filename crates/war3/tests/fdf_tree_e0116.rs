//! E-0116: original MPQ -> definitions -> inherited tree -> explicit layout inputs.
//! Assertions cover data loss, nested inheritance, identity, and error propagation;
//! no pixel/layout-coordinate expectations are inferred from screenshots.
mod common;

use std::io;
use std::path::Path;
use war3::fdf::dfa::Dfa;
use war3::fdf::tree::{
    Definitions, FrameTree, LoadError, NodeKind, StringDomain, TreeCompiler, TreeError,
};
use war3::fdf::value::ValueFaces;
use war3::fdf::{self, Entry, Stmt};
use war3::mpq::{crypt::CryptTable, Archive};
use war3::pe::PeImage;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const EXTRA: [&str; 3] = [
    "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
    "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
    "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
];

fn grammar() -> (Dfa, ValueFaces) {
    let bytes = std::fs::read(Path::new(INSTALL).join("Game.dll")).unwrap();
    let sha = common::sha256(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    assert_eq!(
        sha,
        "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
    );
    let pe = PeImage::parse(&bytes).unwrap();
    (
        Dfa::from_pe(&pe).unwrap(),
        ValueFaces::from_pe(&pe).unwrap(),
    )
}

fn assert_links(tree: &FrameTree) {
    assert_eq!(tree.node(tree.root()).unwrap().parent, None);
    for node in tree.nodes() {
        assert_eq!(tree.node(node.id), Some(node));
        for &child in &node.children {
            assert_eq!(tree.node(child).unwrap().parent, Some(node.id));
            assert!(child.index() > node.id.index());
        }
        if let Some(parent) = node.parent {
            assert!(tree.node(parent).unwrap().children.contains(&node.id));
        }
    }
}

#[test]
fn archive_corpus_builds_each_frame_and_preserves_explicit_points() {
    let (dfa, faces) = grammar();
    let crypt = CryptTable::new();
    let mut archive = Archive::open(&Path::new(INSTALL).join("war3.mpq")).unwrap();
    let toc = archive
        .read_file(&crypt, b"UI\\FrameDef\\FrameDef.toc")
        .unwrap();
    let mut paths: Vec<String> = std::str::from_utf8(&toc)
        .unwrap()
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    assert_eq!(paths.len(), 63, "E-0010 TOC identity");
    paths.extend(EXTRA.map(str::to_owned));
    let defs = Definitions::from_archive(&mut archive, &crypt, &paths).unwrap();
    assert_eq!(defs.sources().len(), 66);
    let compiler = defs.compiler().unwrap();
    let strings = compiler.strings().unwrap();
    assert_eq!(strings.entries().len(), 860, "E-0111 single-string census");
    assert_eq!(
        strings
            .unresolved()
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["WEB_WARNING_LADDER_MAC"]
    );
    assert!(strings.overrides().is_empty());
    assert_eq!(strings.resolve("OPTIONS").unwrap(), "选项");
    assert_eq!(strings.resolve("CANCEL").unwrap(), "取消");
    assert_eq!(
        strings.resolve("RESTART_MISSION").unwrap(),
        "RESTART_MISSION"
    );
    let mut roots = 0;
    let mut checked_multi = 0;
    let mut checked_text = 0;
    let mut translated = 0;
    let mut dangling = 0;
    for name in compiler.root_names() {
        let tree = compiler
            .build(name, &dfa, &faces)
            .unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert_links(&tree);
        for node in tree.nodes() {
            let declared_text = node.properties.iter().find(|p| p.name == "Text");
            assert_eq!(node.text.is_some(), declared_text.is_some());
            if let Some(text) = &node.text {
                assert_eq!(
                    declared_text.unwrap().values,
                    [fdf::Value::Str(text.source.clone())]
                );
                assert_eq!(text.value, strings.resolve(&text.source).unwrap());
                checked_text += 1;
                translated += usize::from(text.source != text.value);
                dangling += usize::from(text.source == "RESTART_MISSION");
            }
            let declared = node
                .properties
                .iter()
                .filter(|p| p.name == "SetPoint")
                .count();
            assert_eq!(node.layout.points.len(), declared);
            checked_multi += usize::from(declared > 1);
        }
        roots += 1;
    }
    assert!(checked_text > 400 && translated > 400);
    assert!(dangling > 0, "E-0111 dangling key must survive consumption");
    for root in ["MainMenuFrame", "OptionsMenu"] {
        let tree = compiler.build(root, &dfa, &faces).unwrap();
        assert!(tree
            .nodes()
            .iter()
            .filter_map(|n| n.text.as_ref())
            .any(|t| t.source != t.value));
    }
    assert!(roots > 0 && checked_multi > 0);
    // Each *un-inherited* direct block's point declarations must survive Applier,
    // independently counted from the source AST (regression: old code kept one).
    fn compare(block: &fdf::Block, tree: &FrameTree) {
        for entry in &block.entries {
            if let Entry::Frame(frame) = entry {
                let points = frame
                    .body
                    .entries
                    .iter()
                    .filter(|e| matches!(e, Entry::Property { name, .. } if name == "SetPoint"))
                    .count();
                if points > 1 {
                    let candidates: Vec<_> = tree.named(&frame.name).collect();
                    assert!(!candidates.is_empty(), "{} missing", frame.name);
                    assert!(
                        candidates.iter().any(|n| n.layout.points.len() >= points),
                        "{} lost points",
                        frame.name
                    );
                }
                compare(&frame.body, tree);
            }
        }
    }
    for root in ["MainMenuFrame", "OptionsMenu"] {
        let tree = compiler.build(root, &dfa, &faces).unwrap();
        assert!(tree.nodes().len() > 1);
        for source in defs.sources() {
            for stmt in &source.document.stmts {
                if let Stmt::Frame(frame) = stmt {
                    if frame.name == root {
                        compare(&frame.body, &tree);
                    }
                }
            }
        }
    }
}

#[test]
fn inheritance_preserves_point_sequence_and_descendants_below_plain_container() {
    let (dfa, faces) = grammar();
    let doc = fdf::parse(concat!(
        "Frame \"FRAME\" \"Base\" {\nWidth 0.1\nHeight 0.2\n",
        "SetPoint TOPLEFT, \"\", TOPLEFT, 0, 0\n",
        "SetPoint BOTTOMRIGHT, \"\", BOTTOMRIGHT, 0, 0\n}\n",
        "Frame \"FRAME\" \"Root\" {\nFrame \"FRAME\" \"Container\" {\n",
        "Frame \"FRAME\" \"Child\" INHERITS \"Base\" {\nWidth 0.3\n",
        "SetPoint CENTER, \"External\", CENTER, 0.01, -0.02\n}\n}\n}\n",
    ))
    .unwrap();
    let compiler = TreeCompiler::new(vec![doc]).unwrap();
    let tree = compiler.build("Root", &dfa, &faces).unwrap();
    assert_links(&tree);
    assert_eq!(
        tree.nodes().len(),
        3,
        "Base remains a definition, not an extra displayed node"
    );
    let child = tree.named("Child").next().unwrap();
    assert_eq!(child.layout.width, Some(0.3));
    assert_eq!(child.layout.height, Some(0.2));
    assert_eq!(child.layout.points.len(), 3);
    assert_eq!(
        child
            .layout
            .points
            .iter()
            .map(|p| p.anchor_from)
            .collect::<Vec<_>>(),
        [0, 8, 4]
    );
    assert_eq!(
        child.layout.points[0].name, "",
        "empty target must not be guessed as parent"
    );
    assert_eq!(child.layout.points[2].name, "External");
    assert_eq!(tree.node(tree.root()).unwrap().layout.width, None);
    assert!(matches!(child.kind, NodeKind::Frame { .. }));
}

#[test]
fn with_children_clones_tree_and_keeps_anonymous_elements() {
    let (dfa, faces) = grammar();
    let doc = fdf::parse(concat!(
        "Frame \"FRAME\" \"Base\" {\nFrame \"FRAME\" \"Nested\" {\nWidth 0.2\n}\n}\n",
        "Frame \"FRAME\" \"Root\" INHERITS WITHCHILDREN \"Base\" {\n",
        "SetAllPoints,\nLayer \"BACKGROUND\" {\nTexture {\nFile \"x\"\n}\n}\n}\n",
    ))
    .unwrap();
    let tree = TreeCompiler::new(vec![doc])
        .unwrap()
        .build("Root", &dfa, &faces)
        .unwrap();
    assert_links(&tree);
    assert_eq!(tree.nodes().len(), 4);
    let root = tree.node(tree.root()).unwrap();
    assert!(root.layout.set_all_points);
    assert_eq!(root.children.len(), 2);
    assert_eq!(
        tree.node(root.children[0]).unwrap().name.as_deref(),
        Some("Nested")
    );
    let layer = tree.node(root.children[1]).unwrap();
    assert_eq!(layer.kind, NodeKind::Layer);
    let texture = tree.node(layer.children[0]).unwrap();
    assert_eq!(texture.name, None);
    assert_eq!(texture.properties[0].name, "File");
}

#[test]
fn loading_and_compilation_report_missing_or_invalid_inputs() {
    let defs = Definitions::load(["A", "B"], |p| {
        Ok(format!("Frame \"FRAME\" \"{p}\" {{}}\n").into_bytes())
    })
    .unwrap();
    assert_eq!(
        defs.sources()
            .iter()
            .map(|s| s.path.as_str())
            .collect::<Vec<_>>(),
        ["A", "B"]
    );
    assert!(matches!(
        Definitions::load(["missing"], |_| Err(io::ErrorKind::NotFound.into())),
        Err(LoadError::Read { .. })
    ));
    assert!(matches!(
        Definitions::load(["bad"], |_| Ok(vec![0xff])),
        Err(LoadError::Encoding { .. })
    ));
    assert!(matches!(
        Definitions::load(["bad"], |_| Ok(b"Frame".to_vec())),
        Err(LoadError::Parse { .. })
    ));
    let (dfa, faces) = grammar();
    let compiler = defs.compiler().unwrap();
    assert!(matches!(
        compiler.build("missing", &dfa, &faces),
        Err(TreeError::RootFrameNotFound(_))
    ));
    let bad =
        fdf::parse("Frame \"FRAME\" \"Bad\" {\nSetPoint CENTER, 42, CENTER, 0, 0\n}\n").unwrap();
    assert!(matches!(
        TreeCompiler::new(vec![bad])
            .unwrap()
            .build("Bad", &dfa, &faces),
        Err(TreeError::InvalidLayout { .. })
    ));
}

#[test]
fn text_consumption_preserves_lookup_boundaries_and_inheritance() {
    let docs = [
        r#"StringList {
KEY "old",
EMPTY "",
CHAIN "KEY",
MARKUP "|cffffffff%s|r|n",
}
Frame "TEXT" "Template" {
Text "KEY",
}
"#,
        r#"StringList {
KEY "new",
KEY "",
}
Frame "FRAME" "Root" {
ButtonText "KEY",
NormalText "KEY",
Frame "TEXT" "Inherited" INHERITS "Template" {}
Frame "TEXT" "Literal" {
Text "key",
}
Frame "TEXT" "Empty" {
Text "",
}
Frame "TEXT" "Markup" {
Text "MARKUP",
}
Frame "TEXT" "Chain" {
Text "CHAIN",
}
}
"#,
    ]
    .map(|s| fdf::parse(s).unwrap());
    let compiler = TreeCompiler::new(docs.to_vec()).unwrap();
    let domain = compiler.strings().unwrap();
    assert!(!domain.entries().contains_key("EMPTY"));
    assert_eq!(domain.resolve("KEY").unwrap(), "new");
    assert_eq!(domain.resolve("CHAIN").unwrap(), "KEY");
    let warnings = domain.overrides();
    assert_eq!(warnings.len(), 1);
    assert_eq!(warnings[0].document, 1);
    assert_eq!(warnings[0].name, "KEY");
    assert_eq!(warnings[0].previous, "old");
    assert_eq!(warnings[0].replacement, "new");
    let (dfa, faces) = grammar();
    let tree = compiler.build("Root", &dfa, &faces).unwrap();
    assert_eq!(tree.node(tree.root()).unwrap().text, None);
    for (name, source, value) in [
        ("Inherited", "KEY", "new"),
        ("Literal", "key", "key"),
        ("Empty", "", ""),
        ("Markup", "MARKUP", "|cffffffff%s|r|n"),
        ("Chain", "CHAIN", "KEY"),
    ] {
        let text = tree.named(name).next().unwrap().text.as_ref().unwrap();
        assert_eq!(text.source, source);
        assert_eq!(text.value, value);
    }
    let bad = fdf::parse("StringList {\nBAD 42,\n}\nFrame \"TEXT\" \"Root\" {\nText \"BAD\",\n}\n")
        .unwrap();
    assert!(StringDomain::from_documents([&bad])
        .unwrap()
        .resolve("BAD")
        .is_err());
    assert!(matches!(
        TreeCompiler::new(vec![bad])
            .unwrap()
            .build("Root", &dfa, &faces),
        Err(TreeError::StringDomain(_))
    ));
    let bad = fdf::parse("Frame \"TEXT\" \"Bad\" {\nText 42,\n}\n").unwrap();
    assert!(matches!(
        TreeCompiler::new(vec![bad])
            .unwrap()
            .build("Bad", &dfa, &faces),
        Err(TreeError::InvalidText { .. })
    ));
}
