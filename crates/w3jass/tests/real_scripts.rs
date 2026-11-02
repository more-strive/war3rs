//! 官方脚本语料验收：TFT 安装 war3.mpq 的 Scripts\* 必须零诊断全量解析，
//! 且统计数锁定 1.26 英文正典的精确值（数字一变 = 语法层退化或方言理解有误）。
//!
//! types/natives/functions/globals 都用 grep 独立复核过（注意 common.j 有
//! 141 条双空格对齐的 native 声明，`native [A-Za-z_]` 匹配不到——791 是对的）。
//!
//! 语料缺失时整组跳过（CI 无游戏安装；本机 testdata 不入库）。

use std::path::Path;
use std::sync::LazyLock;

use w3jass::Stats;

static MPQ_ROOT: LazyLock<Option<std::path::PathBuf>> = LazyLock::new(|| {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    p.is_dir().then_some(p)
});

#[test]
fn official_scripts_parse_clean() {
    let Some(root) = &*MPQ_ROOT else {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    };
    let a = w3mpq::Archive::open(root.join("war3.mpq")).expect("打开 war3.mpq");

    // 1.26 英文正典的锁定值（types/natives/functions/globals 均已 grep 独立复核；
    // locals/stmts 是解析器自身口径，锁的是回归基线）
    let expect: &[(&str, Stats)] = &[
        (
            "Scripts\\common.j",
            Stats {
                types: 71,
                natives: 791,
                functions: 0,
                globals: 279,
                locals: 0,
                stmts: 0,
            },
        ),
        (
            "Scripts\\Blizzard.j",
            Stats {
                types: 0,
                natives: 0,
                functions: 611,
                globals: 301,
                locals: 235,
                stmts: 1932,
            },
        ),
        (
            "Scripts\\common.ai",
            Stats {
                types: 0,
                natives: 109,
                functions: 92,
                globals: 357,
                locals: 67,
                stmts: 608,
            },
        ),
        (
            "Scripts\\demo.ai",
            Stats {
                types: 0,
                natives: 0,
                functions: 16,
                globals: 61,
                locals: 21,
                stmts: 246,
            },
        ),
    ];
    for (name, want) in expect {
        let src = a.read(name).unwrap_or_else(|e| panic!("读取 {name}: {e}"));
        let src = String::from_utf8(src).unwrap_or_else(|e| panic!("{name} 非 UTF-8: {e}"));
        match w3jass::parse(&src) {
            Ok(prog) => {
                let got = prog.stats();
                assert_eq!(&got, want, "{name} 统计退化（语法层丢了/多了东西）");
            }
            Err(diags) => {
                for d in diags.iter().take(10) {
                    eprintln!("{name}: {d}");
                }
                panic!("{name} 解析失败：{} 条诊断", diags.len());
            }
        }
    }
}

/// 类型检查（pjass 对齐）过官方语料。编译单元按引擎装载顺序拼：
/// common.j 是 prelude（71 类型 + 791 native），主脚本接在后面。
/// 每个单元必须零语义诊断——pjass 全过、war3 能装的东西我们不过 = 检查器退化
#[test]
fn official_scripts_typecheck_clean() {
    let Some(root) = &*MPQ_ROOT else {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    };
    let a = w3mpq::Archive::open(root.join("war3.mpq")).expect("打开 war3.mpq");
    let parse_it = |name: &str| {
        let src = a.read(name).unwrap_or_else(|e| panic!("读取 {name}: {e}"));
        w3jass::parse(&String::from_utf8(src).expect("UTF-8"))
            .unwrap_or_else(|d| panic!("{name} 语法诊断: {d:?}"))
    };

    let common = parse_it("Scripts\\common.j");
    let units: &[(&str, Vec<w3jass::Program>)] = &[
        // 引擎装载 war3map.j 的顺序：common.j + Blizzard.j + 地图脚本
        (
            "Blizzard.j 单元",
            vec![common.clone(), parse_it("Scripts\\Blizzard.j")],
        ),
        // AI 语境：common.j + common.ai 是 AI 脚本的 prelude
        (
            "common.ai 单元",
            vec![common.clone(), parse_it("Scripts\\common.ai")],
        ),
        // demo.ai 不进类型检查语料：它是另一年代的演示（调 GetAiMineBusy/
        // *StoneCost 等 1.26 任何 prelude 都没声明的 native，SetProduce 给 2 参
        // 而 1.26 common.ai 要 3 参）——语法层照收，语义层无从对表
    ];
    for (name, unit) in units {
        let diags = w3jass::check(unit);
        for d in diags.iter().take(10) {
            eprintln!("{name}: {d}");
        }
        assert!(
            diags.is_empty(),
            "{name} 应零语义诊断（共 {} 条）",
            diags.len()
        );
    }
}

/// 损坏输入必须有诊断，不能 panic（解析器吃不可信地图脚本的底线）
#[test]
fn malformed_sources_report_not_crash() {
    for src in [
        "function F takes nothing returns nothing\n    set = \nendfunction",
        "globals integer x",
        "native n takes",
        "function F takes nothing returns nothing\n    if x then\nendfunction",
        "endfunction",
    ] {
        assert!(w3jass::parse(src).is_err(), "此输入应有诊断：{src:?}");
    }
}
