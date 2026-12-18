//! txt 定义档解析域套件（DOTA-CMDBAR2-W 2026-12-18；E-0323 OPENING-A 摘要
//! L130–L141 Sellunits 值形钉值×本窗真档读数；零 REA job、零 War3.exe
//! 启动/attach、零运行期探针、零视觉判读）。
//!
//! # 证据契约
//!
//! - **权威面**：`docs/evidence/e0323.md` OPENING-A 事实 B（12 酒馆类型/
//!   Sellunits 数表）＋`evidence/summaries/e0323-opening-camera-a.txt`
//!   L130/L131（n008/n0GJ Sellunits 清单逐字）＋MEMBERS L15（地图包内
//!   `Units\NeutralUnitFunc.txt` 40,471B/sha256 `4cee965a…`）。
//! - **解析器**＝`war3::objtxt::parse_txt_object_table`（模块头②③格式
//!   规则＝本窗真档读数机械转录）。
//! - **兜底键真值**＝`war3skins.txt [Default] DefaultButton=ReplaceableTextures\
//!   CommandButtons\BTNTemp.blp`（War3Patch.mpq 43,953B 覆盖序生效档；本窗
//!   读数——消费侧 cmdbar_icon::DEFAULT_BUTTON_KEY B4k 在档 join）。
//!
//! # 验收输入/预期
//!
//! DotA 真档（语料门）解析→n008 售表 12 项逐项＝摘要 L130 逐字、n0GJ 8 项
//! ＝L131、十二酒馆 Sellunits 计数＝事实 B 表；安装根基档（88,531B）n008
//! 缺席＝叠加覆盖序取证面（模块头④）；合成向量全环境跑。

#![allow(dead_code)]

mod common;

use war3::mapload::MapArchive;
use war3::objtxt::{parse_txt_object_table, TxtObjectTable};

/// 摘要 L130 逐字（n008 售表 12 项）。
const N008_SELL_EXPECTED: [&str; 12] = [
    "Hmbr", "Hjai", "H004", "Hblm", "N00B", "N0EG", "H00A", "Emoo", "Emns", "H00S", "N01A", "E02J",
];
/// 摘要 L131 逐字（n0GJ 售表 8 项）。
const N0GJ_SELL_EXPECTED: [&str; 8] = [
    "Ntin", "H00K", "Hmkg", "E00P", "Orkn", "E02X", "H0DO", "N0MD",
];
/// E-0323 事实 B 表：十二酒馆类型→Sellunits 数。
const TAVERN_SELL_COUNTS: [(&str, usize); 12] = [
    ("n008", 12),
    ("n0GJ", 8),
    ("n01D", 12),
    ("n0LH", 8),
    ("n01N", 12),
    ("n007", 6),
    ("n005", 12),
    ("n0LI", 5),
    ("n01B", 12),
    ("n01P", 9),
    ("n0GK", 12),
    ("n0LJ", 4),
];

fn repo_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn corpus_missing() -> Option<String> {
    let map = repo_root().join("testdata/DotA v6.83d.w3x");
    if !map.is_file() {
        return Some(map.display().to_string());
    }
    None
}

/// 摘要 L130 逐字钉值：地图包内 NeutralUnitFunc.txt 解析→n008 售表 12 项
/// 逐项一致＋n0GJ 8 项＋n008 Art＝BTNTavern。
#[test]
fn dota_map_sell_table_matches_summary_word_for_word() {
    if let Some(missing) = corpus_missing() {
        assert_ne!(
            std::env::var("WAR3_REQUIRE_DOTA_CORPUS").as_deref(),
            Ok("1"),
            "missing DotA corpus: {missing}"
        );
        println!("skip-with-reason: missing {missing}");
        return;
    }
    let map = repo_root().join("testdata/DotA v6.83d.w3x");
    let mut arc = MapArchive::open(&map).expect("地图容器");
    let bytes = arc
        .read(b"Units\\NeutralUnitFunc.txt")
        .expect("地图包内 NeutralUnitFunc.txt");
    assert_eq!(bytes.len(), 40_471, "MEMBERS L15 size 钉值");
    let table = parse_txt_object_table(&bytes).expect("ini 解析");
    let sell = table.sell_table("n008").expect("n008 售表");
    assert_eq!(sell.len(), 12);
    for (i, want) in N008_SELL_EXPECTED.iter().enumerate() {
        let got = sell[i];
        assert_eq!(
            got,
            i32::from_be_bytes(want.as_bytes().try_into().expect("4CC")),
            "n008 slot {i}: want {want}"
        );
    }
    let gj = table.sell_table("n0GJ").expect("n0GJ 售表");
    assert_eq!(gj.len(), 8);
    for (i, want) in N0GJ_SELL_EXPECTED.iter().enumerate() {
        assert_eq!(
            gj[i],
            i32::from_be_bytes(want.as_bytes().try_into().expect("4CC")),
            "n0GJ slot {i}: want {want}"
        );
    }
    assert_eq!(
        table.art("n008"),
        Some("ReplaceableTextures\\CommandButtons\\BTNTavern.blp"),
        "n008 Art（E-0323 L482 酒馆自身图标键）"
    );
}

/// E-0323 事实 B 表：十二酒馆 Sellunits 计数逐行一致。
#[test]
fn twelve_tavern_sell_counts_match_fact_b_table() {
    if let Some(missing) = corpus_missing() {
        assert_ne!(
            std::env::var("WAR3_REQUIRE_DOTA_CORPUS").as_deref(),
            Ok("1"),
            "missing DotA corpus: {missing}"
        );
        println!("skip-with-reason: missing {missing}");
        return;
    }
    let map = repo_root().join("testdata/DotA v6.83d.w3x");
    let mut arc = MapArchive::open(&map).expect("地图容器");
    let bytes = arc.read(b"Units\\NeutralUnitFunc.txt").expect("售表档");
    let table = parse_txt_object_table(&bytes).expect("ini 解析");
    for (id, count) in TAVERN_SELL_COUNTS {
        let sell = table
            .sell_table(id)
            .unwrap_or_else(|| panic!("{id} 售表缺席"));
        assert_eq!(sell.len(), count, "{id} Sellunits 计数");
        assert!(sell.iter().all(|&v| v != 0), "{id} 零槽混入");
    }
}

/// 安装根基档（88,531B）n008 缺席＝叠加覆盖序取证面（模块头④：地图包
/// 覆盖档供给被地图修改对象字段）。
#[test]
fn install_root_base_band_lacks_map_modified_sections() {
    let patch = repo_root().join("testdata/WarcraftIIIFrozenThrone/War3Patch.mpq");
    if !patch.is_file() {
        println!("skip-with-reason: missing War3Patch.mpq");
        return;
    }
    let mut arc = MapArchive::open(&repo_root().join("testdata/DotA v6.83d.w3x"))
        .expect("地图容器（对照安装档 open 面——本测直读安装根）");
    let _ = &mut arc;
    let mut mpq = war3::mpq::Archive::open(&patch).expect("War3Patch 容器");
    let crypt = war3::mpq::CryptTable::new();
    let bytes = mpq
        .read_file(&crypt, b"Units\\NeutralUnitFunc.txt")
        .expect("安装根基档");
    assert_eq!(bytes.len(), 88_531, "本窗真档读数（War3Patch 基档 size）");
    let table = parse_txt_object_table(&bytes).expect("ini 解析");
    assert!(
        table.sell_table("n008").is_none(),
        "基档无 n008（DotA 地图修改对象）＝覆盖序语义面"
    );
}

/// 合成向量（全环境）：节头/键值/注释/值含等号/兜底键真值形态。
#[test]
fn synthetic_vectors_parse_and_merge() {
    let bytes = b"// header\n\
                  [HERO]\n\
                  DependencyOr=Hamg,Hblm=1,2\n\
                  \n\
                  [n008]\n\
                  Art=ReplaceableTextures\\CommandButtons\\BTNTavern.blp\n\
                  Sellunits=Hmbr,Hjai,H004\n";
    let t = parse_txt_object_table(bytes).expect("合成档");
    assert_eq!(
        t.art("n008"),
        Some("ReplaceableTextures\\CommandButtons\\BTNTavern.blp")
    );
    assert_eq!(t.sell_table("n008").expect("售表").len(), 3);
    assert_eq!(t.get("HERO", "DependencyOr"), Some("Hamg,Hblm=1,2"));

    // 兜底键真值形态（war3skins [Default] DefaultButton 值＝BTNTemp.blp）：
    // 纯解析承载（真档覆盖序读面归 HUD 链既有 read 面零重复取证）。
    let skins = b"[Default]\n\
                 DefaultButton=ReplaceableTextures\\CommandButtons\\BTNTemp.blp\n";
    let st = parse_txt_object_table(skins).expect("skins 解析");
    assert_eq!(
        st.get("Default", "DefaultButton"),
        Some("ReplaceableTextures\\CommandButtons\\BTNTemp.blp"),
        "B4k DefaultButton 键串 join 真值"
    );
    let _table_empty = TxtObjectTable::new();
}

/// 种族分档 txt 标准英雄 Art 键真值（DOTA-CMDBAR3-W 本窗读数：Hblm/Oshd/
/// Ulic〔War3Patch 覆盖序生效〕/Ntin 四键）＋merge 覆盖序（后表覆写＝
/// per-cell 图标查取数据源）。
#[test]
fn race_band_hero_art_matches_probe_reading() {
    let root = repo_root().join("testdata/WarcraftIIIFrozenThrone");
    if !root.join("War3Patch.mpq").is_file() {
        println!("skip-with-reason: missing War3Patch.mpq");
        return;
    }
    let mut chain = war3::objdb::EffectChain::open(&root).expect("生效链");
    // (档名, 对象 id, Art 钉值)——本窗真档读数。
    let pins: [(&str, &str, &str); 4] = [
        (
            "Units\\HumanUnitFunc.txt",
            "Hblm",
            "ReplaceableTextures\\CommandButtons\\BTNHeroBloodElfPrince.blp",
        ),
        (
            "Units\\OrcUnitFunc.txt",
            "Oshd",
            "ReplaceableTextures\\CommandButtons\\BTNShadowHunter.blp",
        ),
        (
            "Units\\UndeadUnitFunc.txt",
            "Ulic",
            "ReplaceableTextures\\CommandButtons\\BTNLichVersion2.blp",
        ),
        (
            "Units\\NeutralUnitFunc.txt",
            "Ntin",
            "ReplaceableTextures\\CommandButtons\\BTNHeroTinker.blp",
        ),
    ];
    let mut merged = TxtObjectTable::new();
    for (name, id, want_art) in pins {
        let hit = chain
            .read_effective(name.as_bytes())
            .unwrap_or_else(|| panic!("{name} 缺档"));
        assert!(
            hit.bytes.len() > 4_000,
            "{name} size 钉值下界（War3Patch 覆盖序生效档）"
        );
        let band = parse_txt_object_table(&hit.bytes)
            .unwrap_or_else(|e| panic!("{name} 解析失败: line={} what={}", e.line, e.what));
        assert_eq!(
            band.art(id),
            Some(want_art),
            "{name} [{id}] Art（本窗真档读数）"
        );
        merged.merge(band);
    }
    // merge 后表查取（per-cell 图标通道＝`world_entry::sell_icon_art_for_
    // entity` 的数据源单源）。
    for (_name, id, want_art) in pins {
        assert_eq!(
            merged.art(id),
            Some(want_art),
            "merge 后表 {id} Art 保持（后表覆写序）"
        );
    }
}
