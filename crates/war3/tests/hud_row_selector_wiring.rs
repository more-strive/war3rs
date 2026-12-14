//! 行选择子输入面套件（R355；E-0333 增补 Q-C 契约直转录——安装档
//! 探测＋回放支纯函数；窗口化站面 Env 与 tip 构建输入消费＝接线见
//! `bin/game_client/{world_build,windowed}.rs`）。

use std::path::Path;
use war3::game_hud::resources::row_selector::{
    detect_source_index, row_selector_for, REPLAY_MAGIC_WAR3,
};

/// Q-C 直转录四支：非回放 ⇒ 源序号直通；回放 ∧ 魔法 None/0/WAR3 ⇒ 0
/// （RoC 行）；回放其它魔法 ⇒ 源序号。
#[test]
fn t1_row_selector_for_contract_branches() {
    // 非回放（正常启动）⇒ 源序号直通（War3X 序号 1＝TFT 行）。
    assert_eq!(row_selector_for(false, None, 1), 1);
    assert_eq!(row_selector_for(false, None, 0), 0);
    // 回放 ∧ WAR3 魔法 ⇒ 0（RoC 行——魔法 0x57415233＝"3RAW" LE）。
    assert_eq!(row_selector_for(true, Some(REPLAY_MAGIC_WAR3), 1), 0);
    // 回放 ∧ 魔法 0（头部未读出）⇒ 0。
    assert_eq!(row_selector_for(true, Some(0), 1), 0);
    // 回放 ∧ 魔法 None ⇒ 0。
    assert_eq!(row_selector_for(true, None, 1), 0);
    // 回放 ∧ 其它魔法 ⇒ 源序号（非 RoC 回放＝TFT 行）。
    assert_eq!(row_selector_for(true, Some(0x1234_5678), 1), 1);
    assert_eq!(row_selector_for(true, Some(0x1234_5678), 0), 0);
}

/// 安装档探测器：真语料 root（`War3x.mpq` 在 ⇒ 1＝TFT 行）＋空临时
/// 目录（⇒ 0＋noted 行）＋大小写不敏感（语料实名 `War3x.mpq`×`war3.mpq`
/// 大小写混形——Q-C `_strnicmp` 大小写不敏感直转录）。
#[test]
fn t2_detect_source_index_corpus_and_empty() {
    // 语料安装目录（crate manifest＝crates/war3 → 上两级＝仓库根）。
    let corpus =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    let probe = detect_source_index(corpus.as_path());
    assert_eq!(probe.selector, 1, "corpus has War3x.mpq => TFT row 1");
    assert!(probe.line.contains("war3x=true"), "line={}", probe.line);

    // 空目录 ⇒ 0＋缺省 noted。
    let empty = std::env::temp_dir().join("hud_row_selector_wiring_empty");
    let _ = std::fs::remove_dir_all(&empty);
    std::fs::create_dir_all(&empty).expect("create temp dir");
    let probe = detect_source_index(&empty);
    assert_eq!(probe.selector, 0);
    assert!(probe.line.contains("neither"), "line={}", probe.line);
    let _ = std::fs::remove_dir_all(&empty);
}

/// 探测器大小写不敏感（Q-C `_strnicmp`）：混形档名目录（`WAR3X.MPQ`
/// 大写假名＋`WAR3.MPQ`）⇒ 1。
#[test]
fn t3_detect_source_index_case_insensitive() {
    let dir = std::env::temp_dir().join("hud_row_selector_wiring_case");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp dir");
    std::fs::write(dir.join("WAR3X.MPQ"), b"x").expect("write fake mpq");
    std::fs::write(dir.join("WAR3.MPQ"), b"x").expect("write fake mpq");
    let probe = detect_source_index(&dir);
    assert_eq!(probe.selector, 1, "case-insensitive War3x.mpq => TFT row 1");
    let _ = std::fs::remove_dir_all(&dir);
}
