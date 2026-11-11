//! E-0010 语料锚：FDF 结构解析器对 66 档（63 名单 + 3 模板档）全量验证。
//! 全部期望值来自 docs/EVIDENCE.md E-0010（probe_e0009_fdf_grammar.py v1 实测登记）；
//! 语料缺失=测试红（诚实失败），不做跳过。

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use war3::fdf::{self, Entry, Stmt};
use war3::mpq::{crypt::CryptTable, Archive};

const WAR3_MPQ: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/war3.mpq"
);

/// 语料外的 3 个模板档（IncludeFile 图指认，E-0010 §模板闭包）。
const TEMPLATE_DOCS: [&str; 3] = [
    "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
    "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
    "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
];

struct Stats {
    includes: usize,
    top_frames: usize,
    top_textures: usize,
    top_strings: usize,
    string_lists: usize,
    frame_types: BTreeMap<String, usize>,
    tpl_def: BTreeSet<String>,
    tpl_ref: BTreeSet<String>,
    stringlist_entries: usize,
}

fn collect_block(block: &fdf::Block, st: &mut Stats) {
    for e in &block.entries {
        match e {
            Entry::Layer { body, .. } => collect_block(body, st),
            Entry::Frame(f) => {
                st.frame_types
                    .entry(f.kind.clone())
                    .and_modify(|c| *c += 1)
                    .or_insert(1);
                if let Some(inh) = &f.inherits {
                    st.tpl_ref.insert(inh.template.clone());
                }
                collect_block(&f.body, st);
            }
            Entry::Element(el) => {
                if let Some(inh) = &el.inherits {
                    st.tpl_ref.insert(inh.template.clone());
                }
                collect_block(&el.body, st);
            }
            Entry::Property { .. } => {}
        }
    }
}

fn collect(doc: &fdf::Document, st: &mut Stats) {
    for s in &doc.stmts {
        match s {
            Stmt::IncludeFile { .. } => st.includes += 1,
            Stmt::Frame(f) => {
                st.top_frames += 1;
                st.frame_types
                    .entry(f.kind.clone())
                    .and_modify(|c| *c += 1)
                    .or_insert(1);
                st.tpl_def.insert(f.name.clone());
                if let Some(inh) = &f.inherits {
                    st.tpl_ref.insert(inh.template.clone());
                }
                collect_block(&f.body, st);
            }
            Stmt::Template(t) => {
                match t.kind {
                    fdf::ElementKind::Texture => st.top_textures += 1,
                    fdf::ElementKind::String => st.top_strings += 1,
                }
                if let Some(n) = &t.name {
                    st.tpl_def.insert(n.clone());
                }
                if let Some(inh) = &t.inherits {
                    st.tpl_ref.insert(inh.template.clone());
                }
                collect_block(&t.body, st);
            }
            Stmt::StringList(entries) => {
                st.string_lists += 1;
                st.stringlist_entries += entries.len();
            }
        }
    }
}

#[test]
fn fdf_corpus_66_docs_parse_with_e0010_anchors() {
    let path = Path::new(WAR3_MPQ);
    assert!(path.exists(), "缺基准语料 war3.mpq");
    let crypt = CryptTable::new();
    let mut arch = Archive::open(path).expect("归档打开失败");

    let toc = arch
        .read_file(&crypt, b"UI\\FrameDef\\FrameDef.toc")
        .expect("FrameDef.toc 抽取失败");
    let names: Vec<String> = std::str::from_utf8(&toc)
        .expect("toc 应为 ASCII")
        .split_whitespace()
        .map(str::to_string)
        .collect();
    assert_eq!(names.len(), 63);

    let mut all: Vec<String> = names.clone();
    all.extend(TEMPLATE_DOCS.iter().map(|s| s.to_string()));

    let mut st = Stats {
        includes: 0,
        top_frames: 0,
        top_textures: 0,
        top_strings: 0,
        string_lists: 0,
        frame_types: BTreeMap::new(),
        tpl_def: BTreeSet::new(),
        tpl_ref: BTreeSet::new(),
        stringlist_entries: 0,
    };
    for name in &all {
        let data = arch
            .read_file(&crypt, name.as_bytes())
            .unwrap_or_else(|e| panic!("{} 抽取失败: {e}", name));
        let text = std::str::from_utf8(&data)
            .unwrap_or_else(|e| panic!("{} 应为 UTF-8（BOM 可选）: {e}", name));
        let doc = fdf::parse(text).unwrap_or_else(|e| panic!("{} 解析失败: {e:?}", name));
        collect(&doc, &mut st);
    }

    // 顶层语句形态（E-0010：63 语料文件的统计口径——模板档 stats=False。
    // 此处为 66 档合计，需扣除模板档贡献后对锚：模板档无 IncludeFile/StringList/
    // 顶层 Texture/String（E-0010 模板闭包节：顶层定义皆为 Frame），
    // Frame 顶层 = 128 + 153（三模板档定义数 83+23+47）= 281。
    assert_eq!(st.includes, 57, "IncludeFile 总数");
    assert_eq!(st.string_lists, 3, "StringList 总数");
    assert_eq!(st.top_textures, 7, "顶层 Texture");
    assert_eq!(st.top_strings, 17, "顶层 String");
    assert_eq!(st.top_frames, 281, "顶层 Frame（63 档 128 + 3 模板档 153）");

    // 帧型直方图（E-0010 §Frame/嵌套元素类型名，63 语料档 23 型；总 1530）
    // + 模板档自身嵌套帧（stats 口径差异：模板档帧型未入 E-0010 直方图，
    // 故此处校验语料 23 型全部在场且语料合计 1530 —— 通过总帧数扣除法不可行，
    // 直接断言 23 型逐型计数）。
    let expect: &[(&str, usize)] = &[
        ("TEXT", 616),
        ("BACKDROP", 233),
        ("FRAME", 183),
        ("GLUETEXTBUTTON", 156),
        ("GLUECHECKBOX", 56),
        ("POPUPMENU", 35),
        ("TEXTBUTTON", 33),
        ("MENU", 27),
        ("EDITBOX", 24),
        ("BUTTON", 23),
        ("SCROLLBAR", 20),
        ("SPRITE", 19),
        ("SIMPLEFRAME", 18),
        ("HIGHLIGHT", 17),
        ("DIALOG", 15),
        ("SLIDER", 13),
        ("TEXTAREA", 11),
        ("GLUEBUTTON", 9),
        ("CONTROL", 8),
        ("SIMPLEBUTTON", 5),
        ("MODEL", 4),
        ("SIMPLESTATUSBAR", 4),
        ("SIMPLECHECKBOX", 1),
    ];
    for (kind, count) in expect {
        let got = st.frame_types.get(*kind).copied().unwrap_or(0);
        // 模板档含同名嵌套帧会使计数 ≥ 语料值；语料值必须被覆盖到。
        assert!(got >= *count, "帧型 {} 计数 {got} 低于语料锚 {count}", kind);
    }

    // 模板闭包（E-0010：定义 305 名 / 引用 164 名 / 未闭合 0）
    assert_eq!(st.tpl_def.len(), 305, "模板/帧名定义数");
    assert_eq!(st.tpl_ref.len(), 164, "INHERITS 引用名数");
    let unclosed: Vec<_> = st.tpl_ref.difference(&st.tpl_def).collect();
    assert!(unclosed.is_empty(), "模板未闭合: {:?}", unclosed);

    // StringList 条目（E-0010：861）
    assert_eq!(st.stringlist_entries, 861, "StringList 条目数");
}

/// 语料实文抽样：DialogWar3.fdf 语句形状（IncludeFile/Frame/属性/嵌套）。
#[test]
fn fdf_dialogwar3_spot_anchors() {
    let crypt = CryptTable::new();
    let mut arch = Archive::open(Path::new(WAR3_MPQ)).expect("归档打开失败");
    let data = arch
        .read_file(&crypt, b"UI\\FrameDef\\Glue\\DialogWar3.fdf")
        .expect("DialogWar3.fdf 抽取失败");
    let doc = fdf::parse(std::str::from_utf8(&data).unwrap()).expect("解析失败");
    assert!(matches!(
        &doc.stmts[0],
        Stmt::IncludeFile { path } if path == "UI\\FrameDef\\Glue\\StandardTemplates.fdf"
    ));
    let f = match &doc.stmts[1] {
        Stmt::Frame(f) => f,
        other => panic!("形态不符 {other:?}"),
    };
    assert_eq!((f.kind.as_str(), f.name.as_str()), ("DIALOG", "DialogWar3"));
    // Height 0.2 / Width 0.35 / DialogBackdrop（E-0007 §二实文）
    let names: Vec<&str> = f
        .body
        .entries
        .iter()
        .filter_map(|e| match e {
            Entry::Property { name, .. } => Some(name.as_str()),
            _ => None,
        })
        .collect();
    assert!(names.contains(&"Height") && names.contains(&"Width"));
    assert!(names.contains(&"DialogBackdrop"));
}
