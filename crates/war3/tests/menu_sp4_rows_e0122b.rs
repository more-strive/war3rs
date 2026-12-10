//! E-0122 增补（SP4ROWS-EV）验收套件——屏 4 档案板真实列表与新增落盘
//! （SP4ROWS-W 消费窗，2026-12-10；纯消费零新 REA job）。
//!
//! 权威面＝`docs/evidence/e0122.md` 增补节（SP4ROWS-EV 事实⑧–⑬＋契约
//! C-SP4ROW-1/2/3）；验收向量＝`evidence/summaries/e0122b-sp4rows-ev.txt`
//! （**115/115 PASS**，双跑同哈希 bdeb9c86…115f246）＋raw 体级复读
//! （`evidence/raw/out-20261111084415-e121a-spcases-376d.json` 的
//! `FUN_6f2c7060`/`FUN_6f229930`/`FUN_6f20b170`/`FUN_6f21f0e0`/`FUN_6f20db00`
//! /`FUN_6f2199e0`/`FUN_6f211aa0`）。模型来源＝探针源
//! `evidence/parsers/probe_e0122b_sp4rows_ev.py`（sha256 19892ed8…c905771e1）。
//! 钉值机械引用／模型逐句转录；**期望值全取自证据档与契约文本，非实现输出**。
//!
//! 测试仅写 `std::env::temp_dir()` 子目录；安装源与 testdata 只读（档案基
//! `install_root` 显式入参——`FUN_6f153f60` 推导链沿留）。合成 INI 语料经
//! `CampaignProfileIni` 单源写出（E-0329 C1 形）。

#![allow(dead_code)]

mod common;

use std::path::{Path, PathBuf};

use war3::glue::campaign::{profile_campaign_section, CampaignCatalog};
use war3::glue::campaign_profile::CampaignProfileIni;
use war3::glue::profile_store::{
    eq_ignore_case_ascii, scan_save_dir, AddDiskJournal, CreateProfileParams, ProfileRow,
    ProfileStore, DIFFICULTY_MAX, KEY_DIFFICULTY, KEY_PLAYER_NAME, KEY_SHOW_SCREEN,
    KEY_TUTORIAL_CLEARED, TUTORIAL_CLEARED_MAX,
};

/// 摘要钉值（e0122b-sp4rows-ev.txt；LF 归一 sha256＝e0122.md 登记值）。
const SUMMARY: &str = "evidence/summaries/e0122b-sp4rows-ev.txt";
const SUMMARY_SHA256: &str = "bdeb9c8633aa92ca1c88ae042ee3a09957b7fd431b2e616ee8e37f228115f246";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn sha_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn load_pinned(rel: &str, pin: &str) -> String {
    let bytes = std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"));
    let lf: Vec<u8> = bytes.iter().copied().filter(|&b| b != b'\r').collect();
    assert_eq!(
        sha_hex(&common::sha256(&lf)),
        pin,
        "{rel} sha256(LF) ≠ 登记值"
    );
    String::from_utf8(lf).unwrap_or_else(|e| panic!("utf8 {rel}: {e}"))
}

// ---------------------------------------------------------------------------
// 合成语料（只写临时目录；INI 经 CampaignProfileIni 单源＝E-0329 C1 形）
// ---------------------------------------------------------------------------

/// 临时存档根（`%sSave\` 的 `%s` 字面基，尾带分隔符；Save\ 预建＝引擎环境
/// 不变量〔存档目录恒在〕——`FUN_6f20a6b0` 体沿留＝单层建目录）。
fn temp_install_root(tag: &str) -> String {
    let dir = std::env::temp_dir().join(format!("war3-e0122b-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("Save")).expect("temp root");
    format!("{}\\", dir.display())
}

fn temp_path_of(root: &str) -> PathBuf {
    PathBuf::from(root.trim_end_matches('\\'))
}

/// 战役目录合成（`n` 役、第 0 役 DefaultOpen 受控；掩码键＝清单条目原串，
/// `section_name: entry.clone()`——campaign.rs 单源）。
fn catalog_with(n: usize, first_open: bool) -> CampaignCatalog {
    let names: Vec<String> = (0..n).map(|i| format!("Camp{i}")).collect();
    let mut text = format!("[index]\nCampaignList={}\n", names.join(","));
    for (i, name) in names.iter().enumerate() {
        let open = if i == 0 && first_open { 1 } else { 0 };
        text += &format!("[{name}]\nDefaultOpen={open}\n");
    }
    CampaignCatalog::parse(&text)
}

/// 写一份合成 `Campaigns.w3p`（只写给定键；返回文件路径）。
fn write_w3p(
    install_root: &str,
    dir_name: &str,
    section: &str,
    player_name: Option<&str>,
    show_screen: Option<&str>,
    tutorial: Option<&str>,
    difficulty: Option<&str>,
) -> PathBuf {
    let dir = temp_path_of(install_root).join(format!("Save\\{dir_name}"));
    std::fs::create_dir_all(&dir).expect("profile dir");
    let mut ini = CampaignProfileIni::new();
    if let Some(v) = player_name {
        ini.set_string(section, KEY_PLAYER_NAME, v);
    }
    if let Some(v) = show_screen {
        ini.set_string(section, KEY_SHOW_SCREEN, v);
    }
    if let Some(v) = tutorial {
        ini.set_string(section, KEY_TUTORIAL_CLEARED, v);
    }
    if let Some(v) = difficulty {
        ini.set_string(section, KEY_DIFFICULTY, v);
    }
    let path = dir.join("Campaigns.w3p");
    std::fs::write(&path, ini.serialize_text()).expect("write w3p");
    path
}

fn row_names(rows: &[ProfileRow]) -> Vec<&str> {
    rows.iter().map(|r| r.name.as_str()).collect()
}

// ---------------------------------------------------------------------------
// T0 摘要钉值
// ---------------------------------------------------------------------------

#[test]
fn t0_summary_digest_pin() {
    load_pinned(SUMMARY, SUMMARY_SHA256);
}

// ---------------------------------------------------------------------------
// T1 扫描门与枚举序（C-SP4ROW-1；事实⑧ 回调门链）
// ---------------------------------------------------------------------------

#[test]
fn t1_scan_gates_and_enumeration_order() {
    let root = temp_install_root("t1");
    // 合法：ProfileN 名与非 ProfileN 名（「档案＝Save\ 下含 Campaigns.w3p 的目录，
    // 不限 ProfileN 名」事实⑧）；无效：无 w3p／w3p 无 PlayerName／普通文件。
    write_w3p(
        &root,
        "DirA",
        "Campaign1",
        Some("Alice"),
        Some("0"),
        Some("0"),
        Some("1"),
    );
    write_w3p(
        &root,
        "MyHero",
        "Campaign1",
        Some("Hector"),
        Some("0"),
        Some("0"),
        Some("1"),
    );
    let _skipped_no_w3p = write_w3p(
        &root,
        "NoW3pDir",
        "Campaign1",
        Some("X"),
        Some("0"),
        Some("0"),
        Some("1"),
    );
    std::fs::remove_file(temp_path_of(&root).join("Save\\NoW3pDir\\Campaigns.w3p")).unwrap();
    write_w3p(&root, "NoNameDir", "Campaign1", None, None, None, None);
    std::fs::write(temp_path_of(&root).join("Save\\PlainFile"), b"x").unwrap();

    let section = profile_campaign_section(1);
    let rows = scan_save_dir(&root, &section, 6);
    // 枚举序＝read_dir 读数序（C-SP4ROW-1「扫描序＝FindFirstFile 序，产品以
    // 读数序承载」；期望由独立原语 read_dir 复算，非产品逻辑）。
    let read_order: Vec<String> = std::fs::read_dir(temp_path_of(&root).join("Save"))
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    let expected: Vec<String> = read_order
        .iter()
        .filter(|d| d == &&"DirA".to_string() || d == &&"MyHero".to_string())
        .map(|d| {
            if d == "DirA" {
                "Alice".to_string()
            } else {
                "Hector".to_string()
            }
        })
        .collect();
    assert_eq!(
        row_names(&rows),
        expected.iter().map(|s| s.as_str()).collect::<Vec<_>>(),
        "扫描门＝目录位+Campaigns.w3p 存在+PlayerName 键（事实⑧⑨）；序＝读数序"
    );
    // 槽路径面：full_path/dir_path＝{+0x64/+0x168} 承载（事实⑨）。
    let r = rows.iter().find(|r| r.name == "Alice").unwrap();
    assert!(r.full_path.ends_with("DirA\\Campaigns.w3p"));
    assert!(r.dir_path.ends_with("DirA"), "目录路径＝剥尾 '\\' 形");
    let _ = std::fs::remove_dir_all(temp_path_of(&root));
}

// ---------------------------------------------------------------------------
// T2 校验界与节门（事实⑨ FUN_6f20a790 链）
// ---------------------------------------------------------------------------

#[test]
fn t2_validation_bounds_and_section_gate() {
    let section = profile_campaign_section(1); // "Campaign1"
    let cases: [(&str, Option<&str>, Option<&str>, Option<&str>, bool); 6] = [
        // (目录名, ShowScreen, TutorialCleared, Difficulty, 应过)
        ("OkScreen5", Some("5"), Some("0"), Some("1"), true),
        ("HiScreen6", Some("6"), Some("0"), Some("1"), false),
        ("GarbageScreen", Some("garbage"), Some("0"), Some("1"), true), // atoi=0
        ("HiTutorial", Some("0"), Some("2"), Some("1"), false),
        ("HiDifficulty", Some("0"), Some("0"), Some("4"), false),
        ("MissingKeys", None, None, None, false), // 「任一缺＝0〔槽丢弃〕」
    ];
    for (idx, (dir, show, tut, diff, should_pass)) in cases.iter().enumerate() {
        let root = temp_install_root(&format!("t2-{idx}"));
        write_w3p(&root, dir, &section, Some("P"), *show, *tut, *diff);
        let rows = scan_save_dir(&root, &section, 6);
        assert_eq!(
            rows.len(),
            usize::from(*should_pass),
            "目录 {dir}: ShowScreen∈[0,count−1]/Tutorial∈[0,{TUTORIAL_CLEARED_MAX}]/
Difficulty∈[0,{DIFFICULTY_MAX}] 校验界（事实⑨）；rows={:?}",
            row_names(&rows)
        );
        let _ = std::fs::remove_dir_all(temp_path_of(&root));
    }
    // 节门（FUN_6f18b240；version 1 段写 `[Campaign]`＝节名不匹配→丢；
    // 缺节自愈 FUN_6f214a20 未转录→产品丢弃，未决③）。
    let root = temp_install_root("t2-section");
    write_w3p(
        &root,
        "WrongSection",
        "Campaign",
        Some("P"),
        None,
        None,
        None,
    );
    assert!(
        scan_save_dir(&root, &section, 6).is_empty(),
        "节名不匹配＝槽丢弃（自愈面沿留）"
    );
    let _ = std::fs::remove_dir_all(temp_path_of(&root));
}

// ---------------------------------------------------------------------------
// T3 行生成 C-SP4ROW-2 向量（事实⑪；期望自契约文本）
// ---------------------------------------------------------------------------

#[test]
fn t3_rebuild_rows_contract_vector_abc_current_b() {
    use war3::glue::profile_store::FN_SELECT_BY_NAME;
    assert_eq!(FN_SELECT_BY_NAME, 0x6f22_9930, "按名选当前档（勘误②）");
    let mut store = ProfileStore::default();
    for n in ["A", "B", "C"] {
        store.append_row(ProfileRow {
            name: n.to_string(),
            full_path: String::new(),
            dir_path: String::new(),
        });
    }
    store.select_by_name(Some("B"));
    // C-SP4ROW-2：清列表→清标题→追加行→选择；预期＝三行全插、标题终值 B、
    // 选中行＝B 下标（i==0 先选 A 再被 B 覆盖）。
    let mut pb = war3::menuflow::sp_profile::ProfileBoardState::default();
    pb.store = store;
    pb.rebuild_rows();
    assert_eq!(
        pb.rows,
        ["A", "B", "C"],
        "三行全插（vt+0x164(item,−1) 尾追加）"
    );
    assert_eq!(pb.profile_name_text, "B", "标题终值＝当前档名");
    assert_eq!(pb.selected, Some(1), "选中行＝B（i==0 先选 A 被覆盖）");
}

// ---------------------------------------------------------------------------
// T4/T5 落盘链 C-SP4ROW-3（事实⑧＋E-0329①：空位/建目录/缺省键/掩码/写）
// ---------------------------------------------------------------------------

#[test]
fn t4_create_profile_defaults_masks_and_content() {
    let root = temp_install_root("t4");
    let catalog = catalog_with(2, true);
    // Profile1 合法在场 → 新档落 Profile2（首个空位）。
    write_w3p(
        &root,
        "Profile1",
        "Campaign1",
        Some("Alice"),
        Some("0"),
        Some("0"),
        Some("1"),
    );
    let mut store = ProfileStore::default();
    store.rows = scan_save_dir(&root, "Campaign1", 2);
    assert_eq!(row_names(&store.rows), ["Alice"], "预扫一行");
    let journal = store.create_and_append(CreateProfileParams {
        install_root: &root,
        name: "Hero",
        version: 1,
        catalog: &catalog,
        available_bytes: Some(u64::MAX), // 空间门过（E-0329① 相等即写形）
    });
    match &journal {
        AddDiskJournal::Created { dir_name, write_ok } => {
            assert_eq!(dir_name, "Profile2", "空位探测 1..=99999 首空位");
            assert!(write_ok, "写 sink 成功形（FUN_6f18c230）");
        }
        other => panic!("unexpected journal {other:?}"),
    }
    // 行追加（FUN_6f209830 尾插承载）。
    assert_eq!(row_names(&store.rows), ["Alice", "Hero"]);
    // 磁盘面内容（FUN_6f2199e0 缺省键＝摘要 F2 汇编：PlayerName/0/0/1＋掩码；
    // 期望值＝E-0329① 钉值非实现输出）。
    let w3p = temp_path_of(&root).join("Save\\Profile2\\Campaigns.w3p");
    assert!(w3p.is_file());
    let text = std::fs::read_to_string(&w3p).unwrap();
    let ini = CampaignProfileIni::parse_text(&text);
    assert_eq!(ini.get_string("Campaign1", "PlayerName"), Some("Hero"));
    assert_eq!(ini.get_string("Campaign1", "ShowScreen"), Some("0"));
    assert_eq!(ini.get_string("Campaign1", "TutorialCleared"), Some("0"));
    assert_eq!(ini.get_string("Campaign1", "Difficulty"), Some("1"));
    assert_eq!(
        ini.get_string("Campaign1", "Camp0"),
        Some("-4035225266123964415"),
        "DefaultOpen=1 → 0xC8000000_00000001 %I64d（E-0329①）"
    );
    assert_eq!(
        ini.get_string("Campaign1", "Camp1"),
        Some("576460752303423488"),
        "DefaultOpen=0 → 0x08000000_00000000 %I64d（E-0329①）"
    );
    let _ = std::fs::remove_dir_all(temp_path_of(&root));
}

#[test]
fn t5_first_free_slot_skips_existing_high_index() {
    let root = temp_install_root("t5");
    let catalog = catalog_with(2, false);
    // 仅 Profile3 在场（1/2 空缺）→ 新档落 Profile1。
    write_w3p(
        &root,
        "Profile3",
        "Campaign1",
        Some("Cee"),
        Some("0"),
        Some("0"),
        Some("1"),
    );
    let mut store = ProfileStore::default();
    store.rows = scan_save_dir(&root, "Campaign1", 2);
    let journal = store.create_and_append(CreateProfileParams {
        install_root: &root,
        name: "New",
        version: 1,
        catalog: &catalog,
        available_bytes: Some(u64::MAX),
    });
    match journal {
        AddDiskJournal::Created { dir_name, write_ok } => {
            assert_eq!(dir_name, "Profile1", "空位序＝1..=99999 顺序首探");
            assert!(write_ok);
        }
        other => panic!("unexpected journal {other:?}"),
    }
    assert!(temp_path_of(&root)
        .join("Save\\Profile1\\Campaigns.w3p")
        .is_file());
    let _ = std::fs::remove_dir_all(temp_path_of(&root));
}

// ---------------------------------------------------------------------------
// T6 重复名（Storm!509 ASCII 大小写不敏感；零落盘零追加）
// ---------------------------------------------------------------------------

#[test]
fn t6_duplicate_name_is_silent_case_insensitive() {
    assert!(
        eq_ignore_case_ascii("Hero", "hErO"),
        "Storm!509 _strnicmp 语义（事实⑧ IAT 0x6f94e6b4）"
    );
    let catalog = catalog_with(2, false);
    let mut store = ProfileStore::default();
    store.append_row(ProfileRow {
        name: "Hero".to_string(),
        full_path: String::new(),
        dir_path: String::new(),
    });
    let before = store.clone();
    let mut pb = war3::menuflow::sp_profile::ProfileBoardState::default();
    pb.store = store;
    pb.edit.set_text("HERO");
    let out = pb.add_from_edit(war3::menuflow::sp_profile::AddContext {
        install_root: "Z:\\war3-e0122b-t6-nonexistent",
        version: 1,
        catalog: &catalog,
        available_bytes: Some(u64::MAX),
    });
    assert_eq!(
        out,
        war3::menuflow::sp_profile::ProfileBoardOutcome::AddNameExists {
            name: "HERO".to_string()
        },
        "FUN_6f222d20!=0 → 体全落空"
    );
    assert!(pb.last_add_disk.is_none(), "已存在支不落盘");
    assert_eq!(pb.store, before, "已存在支不追加");
}

// ---------------------------------------------------------------------------
// T7 空间不足（FUN_6f211aa0：弹窗不写；目录已建、槽仍追加＝转录形）
// ---------------------------------------------------------------------------

#[test]
fn t7_disk_gate_blocked_no_write_but_slot_appended() {
    let root = temp_install_root("t7");
    let catalog = catalog_with(2, true);
    let mut store = ProfileStore::default();
    let journal = store.create_and_append(CreateProfileParams {
        install_root: &root,
        name: "Blocked",
        version: 1,
        catalog: &catalog,
        available_bytes: Some(0), // est ≥ avail → PROFILE_NEEDDISKSPACE 不写
    });
    match &journal {
        AddDiskJournal::DiskGateBlocked { dir_name, key } => {
            assert_eq!(dir_name, "Profile1");
            assert_eq!(*key, "PROFILE_NEEDDISKSPACE", "0x6f9701bc");
        }
        other => panic!("unexpected journal {other:?}"),
    }
    // 转录序：目录已建（FUN_6f20db00 先建目录后门）＋ w3p 不写＋槽仍追加
    // （FUN_6f20db00 尾 mov eax,edi → FUN_6f209e60 追加支）。
    assert!(temp_path_of(&root).join("Save\\Profile1").is_dir());
    assert!(!temp_path_of(&root)
        .join("Save\\Profile1\\Campaigns.w3p")
        .exists());
    assert_eq!(row_names(&store.rows), ["Blocked"]);
    let _ = std::fs::remove_dir_all(temp_path_of(&root));
}

// ---------------------------------------------------------------------------
// T8 成功后重读（扫描↔落盘闭合）
// ---------------------------------------------------------------------------

#[test]
fn t8_rescan_after_create() {
    let root = temp_install_root("t8");
    let catalog = catalog_with(2, true);
    let mut store = ProfileStore::default();
    store.create_and_append(CreateProfileParams {
        install_root: &root,
        name: "Reread",
        version: 1,
        catalog: &catalog,
        available_bytes: Some(u64::MAX),
    });
    // 新 store 重扫（FUN_6f226820 形）：新档在场（PlayerName=档名键值）。
    let fresh = scan_save_dir(&root, "Campaign1", 2);
    assert_eq!(row_names(&fresh), ["Reread"]);
    let row = &fresh[0];
    assert!(row.full_path.ends_with("Profile1\\Campaigns.w3p"));
    // 缺省名 None → miss 支 current_index=0（FUN_6f229930 miss 形；id 0x49 沿留）。
    let mut s2 = ProfileStore::default();
    s2.rows = fresh;
    assert_eq!(s2.select_by_name(None), 0);
    let _ = std::fs::remove_dir_all(temp_path_of(&root));
}

// ---------------------------------------------------------------------------
// T9 空存档目录与选当前域
// ---------------------------------------------------------------------------

#[test]
fn t9_empty_scan_and_select_domain() {
    let root = temp_install_root("t9");
    std::fs::create_dir_all(temp_path_of(&root).join("Save")).unwrap();
    assert!(
        scan_save_dir(&root, "Campaign1", 6).is_empty(),
        "空 Save＝零行"
    );
    // Save 缺席＝零行（扫描原语缺席行为未转录→空承载）。
    let missing = temp_install_root("t9-missing");
    assert!(scan_save_dir(&missing, "Campaign1", 6).is_empty());
    // 按名查/选当前域：命中/大小写不敏感/miss→0（FUN_6f222d20/80/6f229930）。
    let mut store = ProfileStore::default();
    for n in ["A", "B"] {
        store.append_row(ProfileRow {
            name: n.to_string(),
            full_path: String::new(),
            dir_path: String::new(),
        });
    }
    assert_eq!(store.find_row("b").map(|r| r.name.as_str()), Some("B"));
    assert_eq!(store.index_of("b"), Some(1));
    assert_eq!(store.select_by_name(Some("b")), 1);
    assert_eq!(store.current_row().map(|r| r.name.as_str()), Some("B"));
    assert_eq!(store.select_by_name(Some("Nope")), 0, "miss→[+0x10]=0");
    assert_eq!(
        store.current_row().map(|r| r.name.as_str()),
        Some("A"),
        "miss 支回首行（取串 0x49 写空串站＝存储域沿留，未决②）"
    );
    // 空单例当前档＝None（FUN_6f209810 计数 0 jae 形）。
    assert_eq!(ProfileStore::default().current_row(), None);
    let _ = std::fs::remove_dir_all(temp_path_of(&root));
    let _ = std::fs::remove_dir_all(temp_path_of(&missing));
}
