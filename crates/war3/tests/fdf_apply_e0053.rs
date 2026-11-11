//! E-0053/E-0088 语料锚：fdf::apply 对 66 档 INHERITS 图的施加。
//! 期望值来自 docs/EVIDENCE.md：
//! - E-0024：INHERITS 引用 1278 处、WITHCHILDREN 388（仅 Frame 宿主）、
//!   宿主分布 Frame 1211 / String 55 / Texture 12、链深 1×40 + 2×1
//!   （最深 ResourceTextTemplate）、305 名零重名全可解析；
//! - E-0053：施加序 base-first、守卫语义；
//! - E-0041：registry 结构校验全绿（先决）。
//! 语料缺失=测试红。

use std::path::Path;
use war3::fdf::apply::Applier;
use war3::fdf::{self};
use war3::mpq::{crypt::CryptTable, Archive};

const WAR3_MPQ: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/war3.mpq"
);

const TEMPLATE_DOCS: [&str; 3] = [
    "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
    "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
    "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
];

fn load_docs() -> Vec<fdf::Document> {
    let path = Path::new(WAR3_MPQ);
    assert!(path.exists(), "缺基准语料 war3.mpq");
    let crypt = CryptTable::new();
    let mut arch = Archive::open(path).expect("归档打开失败");
    let toc = arch
        .read_file(&crypt, b"UI\\FrameDef\\FrameDef.toc")
        .expect("FrameDef.toc 抽取失败");
    let mut names: Vec<String> = std::str::from_utf8(&toc)
        .expect("toc 应为 ASCII")
        .split_whitespace()
        .map(str::to_string)
        .collect();
    names.extend(TEMPLATE_DOCS.iter().map(|s| s.to_string()));
    names
        .iter()
        .map(|name| {
            let data = arch
                .read_file(&crypt, name.as_bytes())
                .unwrap_or_else(|e| panic!("{} 抽取失败: {e}", name));
            fdf::parse(std::str::from_utf8(&data).unwrap())
                .unwrap_or_else(|e| panic!("{} 解析失败: {e:?}", name))
        })
        .collect()
}

/// 全文档 INHERITS 计数（顶层 + 嵌套；复算 E-0024 口径作基线断言）。
fn inherit_counts(docs: &[fdf::Document]) -> (usize, usize) {
    fn scan_block(b: &fdf::Block, refs: &mut usize, wc: &mut usize) {
        use war3::fdf::Entry;
        for e in &b.entries {
            match e {
                Entry::Frame(f) => {
                    if let Some(i) = &f.inherits {
                        *refs += 1;
                        if i.with_children {
                            *wc += 1;
                        }
                    }
                    scan_block(&f.body, refs, wc);
                }
                Entry::Element(el) => {
                    if let Some(i) = &el.inherits {
                        *refs += 1;
                        if i.with_children {
                            *wc += 1;
                        }
                    }
                    scan_block(&el.body, refs, wc);
                }
                Entry::Layer { body, .. } => scan_block(body, refs, wc),
                Entry::Property { .. } => {}
            }
        }
    }
    let (mut refs, mut wc) = (0, 0);
    for d in docs {
        for s in &d.stmts {
            match s {
                fdf::Stmt::Frame(f) => {
                    if let Some(i) = &f.inherits {
                        refs += 1;
                        if i.with_children {
                            wc += 1;
                        }
                    }
                    scan_block(&f.body, &mut refs, &mut wc);
                }
                fdf::Stmt::Template(t) => {
                    if let Some(i) = &t.inherits {
                        refs += 1;
                        if i.with_children {
                            wc += 1;
                        }
                    }
                    scan_block(&t.body, &mut refs, &mut wc);
                }
                _ => {}
            }
        }
    }
    (refs, wc)
}

#[test]
fn corpus_resolves_all_defs_deterministically() {
    let docs = load_docs();
    // 基线（E-0024 口径复算）：引用 1278 / WC 388
    let (refs, wc) = inherit_counts(&docs);
    assert_eq!(refs, 1278, "INHERITS 引用总数（E-0024）");
    assert_eq!(wc, 388, "WITHCHILDREN 总数（E-0024 ②）");

    let ap = Applier::new(&docs).expect("施加器构建（registry 校验先决）");
    assert_eq!(ap.registry().len(), 305, "定义名总数（E-0024/E-0041）");

    // 305 名全部施加成功 + 双跑确定性
    let mut first: Vec<(String, usize, usize)> = Vec::new();
    for name in ap.registry().defs().keys() {
        let r = ap
            .resolve(name)
            .unwrap_or_else(|e| panic!("{name} 施加失败: {e}"));
        first.push((name.clone(), r.entries.len(), r.child_count()));
    }
    let second: Vec<(String, usize, usize)> = ap
        .registry()
        .defs()
        .keys()
        .map(|name| {
            let r = ap.resolve(name).unwrap();
            (name.clone(), r.entries.len(), r.child_count())
        })
        .collect();
    assert_eq!(first, second, "施加确定性（双跑）");

    // 施加产出非退化：带模板声明（41，E-0041）的施加结果至少含模板首属性
    assert_eq!(
        ap.registry().with_template_count(),
        41,
        "顶层带模板数（E-0041）"
    );
    let wc_hosts_gained_children = first
        .iter()
        .filter(|(name, _, children)| {
            ap.registry()
                .get(name)
                .map(|d| d.with_children)
                .unwrap_or(false)
                && *children > 0
        })
        .count();
    assert!(
        wc_hosts_gained_children > 0,
        "WC 宿主应有克隆子元素（E-0053 事实⑥）"
    );
}

#[test]
fn corpus_deep_chain_resource_text_template() {
    // E-0041：最深链 ResourceTextTemplate 深度 2（root←mid←host 族）
    let docs = load_docs();
    let ap = Applier::new(&docs).expect("施加器构建");
    let name = "ResourceTextTemplate";
    let def = ap.registry().get(name).expect("ResourceTextTemplate 在册");
    assert!(def.template.is_some(), "链头（深 2 起点）");
    let chain = ap.registry().chain_depth(name).unwrap();
    assert_eq!(chain, 2, "链深 2（E-0041：1×40 + 2×1 的那 1 条）");
    let r = ap.resolve(name).expect("深链施加");
    assert!(!r.entries.is_empty(), "施加产出非空（模板属性折入）");
}
