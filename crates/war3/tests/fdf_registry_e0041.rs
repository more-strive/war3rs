//! E-0041 语料锚：fdf::registry 对 66 档继承图的结构校验。
//! 期望值来自 docs/EVIDENCE.md E-0041（语料测定登记：305 名零重名、
//! 顶层带模板 41、深度 1×40 + 2×1、零环、零跨类）；语料缺失=测试红。

use std::path::Path;
use war3::fdf::registry::DeclKind;
use war3::fdf::registry::Registry;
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

#[test]
fn registry_builds_and_validates_corpus() {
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

    // E-0027 硬拒 + E-0024 语料事实：整库校验必须通过（零跨类/零未解析/零环/零重名）
    let reg = Registry::build(&docs).expect("语料继承图校验失败");

    assert_eq!(reg.len(), 305, "定义名总数（E-0010/E-0024）");
    assert_eq!(
        reg.with_template_count(),
        41,
        "顶层带模板声明数（E-0041 测定）"
    );

    // 深度分布：40 条深 1、1 条深 2（ResourceTextTemplate），无更深
    let mut d1 = 0;
    let mut d2 = 0;
    let mut deeper: Vec<&str> = Vec::new();
    for (name, def) in reg.defs() {
        if def.template.is_none() {
            continue;
        }
        match reg.chain_depth(name) {
            Some(1) => d1 += 1,
            Some(2) => d2 += 1,
            _ => deeper.push(name),
        }
    }
    assert_eq!((d1, d2), (40, 1), "继承链深度分布");
    assert!(deeper.is_empty(), "超深链: {deeper:?}");

    // WITHCHILDREN 仅 Frame 宿主（E-0024 约束②，注册表层复核）
    for (name, def) in reg.defs() {
        assert!(
            !(def.with_children && def.kind != DeclKind::Frame),
            "非 Frame 宿主带 WITHCHILDREN: {name}"
        );
    }
}
