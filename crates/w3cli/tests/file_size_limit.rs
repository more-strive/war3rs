//! 文件体量守门（ARCHITECTURE §4.1）：
//!
//! - 软目标 ≤500 行，硬上限 800 行（含注释与测试，按 `wc -l` 口径）。
//! - 超限的修法是**按职责拆模块**（一个命令域/一个关注点一个文件），
//!   不是按行数机械切割；测试随模块走（`foo.rs` + `foo/tests.rs`）。
//! - 存量超标文件列在 [`GRANDFATHERED`] 豁免表里，**只减不增**：
//!   新文件一律不许进表（表长钉 [`GRANDFATHERED_CAP`] 机器锁死）；表内文件
//!   被拆分或瘦身到 800 行以内后必须移除条目（失效条目同样测试报错）。
//!
//! CI 目前未启用，这条测试就是机器执法点：`cargo test --workspace` 会跑到它。

use std::path::{Path, PathBuf};

/// 硬上限（行）。新增/改写文件超过即失败。
const HARD: usize = 800;
/// 软目标（行）。超出但不违规，拆模块时优先处理这些。
const SOFT: usize = 500;

/// 存量超标豁免（工作区相对路径，正斜杠）。只减不增：
/// 文件瘦身后从这里删掉条目；新文件永远不进这张表。
const GRANDFATHERED: &[&str] = &[
    "crates/w3jass/src/tycheck.rs",
    "crates/w3proto/src/lib.rs",
    "crates/w3replay/src/lib.rs",
    "crates/w3render/src/app.rs",
    "crates/w3render/src/scene.rs",
    "crates/w3render/src/terrain.rs",
    "crates/w3jass/src/parser.rs",
];

/// 表长钉：「不增」方向的机器执法——豁免表只减不增，但塞进第 8 个条目
/// 两个既有测试都会静默通过（文件存在且 >800），规范全靠自觉。
/// 合法移除条目后随刀拧低这颗钉，永不拧高。
const GRANDFATHERED_CAP: usize = 7;

#[test]
fn source_files_stay_under_hard_cap() {
    let (root, files) = all_sources();
    let mut over = Vec::new();
    for (rel, lines) in &files {
        if *lines > HARD && !GRANDFATHERED.contains(&rel.as_str()) {
            over.push(format!("  {rel}：{lines} 行 > 硬上限 {HARD}"));
        }
        if *lines > SOFT && *lines <= HARD {
            eprintln!("提示: {rel} {lines} 行（软目标 {SOFT}，拆模块时优先处理）");
        }
    }
    assert!(
        over.is_empty(),
        "以下源文件超过 {HARD} 行硬上限——按职责拆模块（ARCHITECTURE §4.1），\
         新文件不进豁免表：\n{}",
        over.join("\n")
    );
    // 扫描健全性：目录结构大改（比如 crates 改名）时别静默变成空转
    assert!(files.len() > 50, "只扫到 {} 个源文件？", files.len());
    let _ = root;
}

#[test]
fn grandfather_list_only_shrinks() {
    assert!(
        GRANDFATHERED.len() <= GRANDFATHERED_CAP,
        "豁免表只减不增：{} 条 > 表长钉 {GRANDFATHERED_CAP}——新超标文件按职责拆模块，不进表",
        GRANDFATHERED.len()
    );
    let (_root, files) = all_sources();
    let by_rel: std::collections::BTreeMap<String, usize> = files.into_iter().collect();
    let mut stale = Vec::new();
    for g in GRANDFATHERED {
        match by_rel.get(*g) {
            None => stale.push(format!("  {g}：文件已不存在，删掉条目")),
            Some(n) if *n <= HARD => stale.push(format!("  {g}：已瘦到 {n} 行 ≤ {HARD}，删掉条目")),
            Some(_) => {}
        }
    }
    assert!(
        stale.is_empty(),
        "豁免表有失效条目——表只减不增，拆分/瘦身完成后同步清理：\n{}",
        stale.join("\n")
    );
}

/// 收集工作区所有 `crates/*/src/**/*.rs`，返回（工作区根, [(相对路径, 行数)]）。
/// 相对路径统一正斜杠，豁免表与平台无关。
fn all_sources() -> (PathBuf, Vec<(String, usize)>) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("crates/w3cli 向上两级应是工作区根")
        .to_path_buf();
    let mut rs = Vec::new();
    let crates = std::fs::read_dir(root.join("crates")).expect("工作区根下应有 crates/ 目录");
    for c in crates.flatten() {
        let src = c.path().join("src");
        if src.is_dir() {
            collect(&src, &mut rs);
        }
    }
    assert!(!rs.is_empty(), "没扫到任何源文件——目录结构变了？");
    let mut out: Vec<(String, usize)> = rs
        .iter()
        .map(|p| {
            let rel = p
                .strip_prefix(&root)
                .expect("收集时以工作区根为前缀")
                .to_string_lossy()
                .replace('\\', "/");
            let lines = std::fs::read_to_string(p)
                .unwrap_or_else(|e| panic!("读 {rel}: {e}"))
                .lines()
                .count();
            (rel, lines)
        })
        .collect();
    out.sort();
    (root, out)
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            collect(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}
