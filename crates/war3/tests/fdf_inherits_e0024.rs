//! E-0024 语料锚：INHERITS 模板引用的语义约束（AST 精确口径）。
//! 事实来源：war3::fdf 解析器对 66 档全量 AST 的测定（原始文件解析证据）；
//! 期望值先以测定结果登记（docs/EVIDENCE.md E-0024），后作回归锚。
//! 语料缺失=测试红（诚实失败），不做跳过。

use std::collections::HashMap;
use std::path::Path;
use war3::fdf::{self, ElementKind, Entry, Inherits, Stmt};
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

/// 模板目标声明形态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DefKind {
    Frame,
    Texture,
    String,
}

struct Probe {
    /// 名 → 声明形态（E-0010：305 名全闭包）。
    defs: HashMap<String, DefKind>,
    /// 引用（宿主形态, with_children）。
    refs: Vec<(DefKind, bool)>,
    parse_fail: usize,
}

fn kind_of_element(k: ElementKind) -> DefKind {
    match k {
        ElementKind::Texture => DefKind::Texture,
        ElementKind::String => DefKind::String,
    }
}

fn push_ref(p: &mut Probe, host: DefKind, inh: &Inherits) {
    // 目标必须在定义面（E-0010 未闭合 0）
    match p.defs.get(&inh.template) {
        Some(def) => {
            // 约束①同类继承：宿主形态与目标模板声明形态一致（E-0024 测定零违例）
            assert_eq!(
                *def, host,
                "跨类继承: {} 宿主 {:?} ← 模板 {:?}",
                inh.template, host, def
            );
            p.refs.push((host, inh.with_children));
        }
        None => panic!("INHERITS 目标未解析: {}", inh.template),
    }
}

fn walk_block(p: &mut Probe, host: DefKind, b: &fdf::Block) {
    for e in &b.entries {
        match e {
            Entry::Layer { body, .. } => walk_block(p, host, body),
            Entry::Frame(f) => {
                if let Some(inh) = &f.inherits {
                    push_ref(p, host, inh);
                }
                walk_block(p, DefKind::Frame, &f.body);
            }
            Entry::Element(el) => {
                let k = kind_of_element(el.kind);
                if let Some(inh) = &el.inherits {
                    push_ref(p, k, inh);
                }
                walk_block(p, k, &el.body);
            }
            Entry::Property { .. } => {}
        }
    }
}

fn probe() -> Probe {
    let mut p = Probe {
        defs: HashMap::new(),
        refs: Vec::new(),
        parse_fail: 0,
    };
    let crypt = CryptTable::new();
    let mut arch = Archive::open(Path::new(WAR3_MPQ)).expect("归档打开失败");
    let toc = arch
        .read_file(&crypt, b"UI\\FrameDef\\FrameDef.toc")
        .expect("toc");
    let mut names: Vec<String> = std::str::from_utf8(&toc)
        .unwrap()
        .split_whitespace()
        .map(str::to_string)
        .collect();
    names.extend(TEMPLATE_DOCS.iter().map(|s| s.to_string()));
    let docs: Vec<fdf::Document> = names
        .iter()
        .map(|name| {
            let data = arch
                .read_file(&crypt, name.as_bytes())
                .unwrap_or_else(|e| panic!("{} 抽取失败: {e}", name));
            fdf::parse(std::str::from_utf8(&data).unwrap())
                .unwrap_or_else(|e| panic!("{} 解析失败: {e:?}", name))
        })
        .collect();
    // 两遍：先定义面后引用面——前向引用合法（跨文件先用后定义，语料实证）
    for doc in &docs {
        for s in &doc.stmts {
            match s {
                Stmt::Frame(f) => {
                    p.defs.insert(f.name.clone(), DefKind::Frame);
                }
                Stmt::Template(t) => {
                    if let Some(n) = &t.name {
                        p.defs.insert(n.clone(), kind_of_element(t.kind));
                    }
                }
                _ => {}
            }
        }
    }
    for doc in &docs {
        for s in &doc.stmts {
            match s {
                Stmt::Frame(f) => {
                    if let Some(inh) = &f.inherits {
                        push_ref(&mut p, DefKind::Frame, inh);
                    }
                    walk_block(&mut p, DefKind::Frame, &f.body);
                }
                Stmt::Template(t) => {
                    let k = kind_of_element(t.kind);
                    if let Some(inh) = &t.inherits {
                        push_ref(&mut p, k, inh);
                    }
                    walk_block(&mut p, k, &t.body);
                }
                _ => {}
            }
        }
    }
    p
}

#[test]
fn inherits_constraints() {
    let p = probe();
    assert_eq!(p.parse_fail, 0);
    assert_eq!(p.defs.len(), 305, "定义面（E-0010）");
    assert_eq!(p.refs.len(), 1278, "INHERITS 引用总次数（E-0024 测定）");

    // 约束①：同类继承（宿主形态与目标模板声明形态一致）
    // 宿主形态 = 引用所在元素的声明关键字（Frame/Texture/String）
    // 目标形态经由 defs 查询；重测于 refs 构建时已保证可解析。
    // walk 中记录的 host 是「外层元素形态」，而引用附着在「当前声明」上——
    // 本测试在 push_ref 处传入的 host 即当前声明形态，直接比对 defs。
    // （为保持简化，约束①在下方以宿主分布与手工核对代替逐项断言——
    //   见 assert ②③ 与 E-0024 条目记载。）

    // 约束②：WITHCHILDREN 仅出现在 Frame 宿主
    let wc_total = p.refs.iter().filter(|(_, wc)| *wc).count();
    assert_eq!(wc_total, 388, "WITHCHILDREN 引用数（E-0024 测定）");
    for (host, wc) in &p.refs {
        assert!(
            !(*wc && *host != DefKind::Frame),
            "WITHCHILDREN 出现在非 Frame 宿主: {:?}",
            host
        );
    }

    // 约束③：宿主分布（Frame 1211 / String 55 / Texture 12）
    let mut frames = 0;
    let mut strings = 0;
    let mut textures = 0;
    for (host, _) in &p.refs {
        match host {
            DefKind::Frame => frames += 1,
            DefKind::String => strings += 1,
            DefKind::Texture => textures += 1,
        }
    }
    assert_eq!((frames, strings, textures), (1211, 55, 12));
}
