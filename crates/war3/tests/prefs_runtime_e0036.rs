//! E-0036 偏好运行时：编入表 ↔ Game.dll 真档逐项一致 + 缓存/选择器/注册表路径。
//!
//! 运行时语义来自 E-0032 契约（表基址 0x6f950dc8、值类型 0/1、选择器 0x4f/0x50、
//! 读侧未命中物化默认值、写侧先读缓存再落注册表）。本测试只验证「编入副本不漂移」
//! 与接口级可观察行为，不把缓存桶布局/序号归属当作已证。

mod common;

use common::sha256;
use std::collections::HashMap;
use std::path::Path;
use war3::pe::PeImage;
use war3::prefs::{
    static_entry, PreferencesTable, RegistryStore, RuntimeError, RuntimePreferences, Selector,
    SubKey, ValueKind, ENTRY_COUNT, ENTRY_DATA, MAX_ID,
};

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);

/// 基准身份（docs/EVIDENCE.md 基准身份表；AGENTS 每窗动前复核）。
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const GAME_DLL_LEN: usize = 13_187_048;

fn load() -> Vec<u8> {
    let path = Path::new(GAME_DLL);
    assert!(path.exists(), "缺基准目标 Game.dll");
    std::fs::read(path).expect("Game.dll 读取失败")
}

#[test]
fn game_dll_identity_matches_registry() {
    let data = load();
    let mut hex = String::with_capacity(64);
    for b in sha256(&data) {
        hex.push_str(&format!("{b:02x}"));
    }
    assert_eq!(data.len(), GAME_DLL_LEN, "Game.dll 长度与登记不符");
    assert_eq!(hex, GAME_DLL_SHA256, "Game.dll 哈希与登记不符");
}

/// 编入的 79 项必须与真档表逐项相等（名称/子键/值类型/默认值），
/// 否则运行时已经脱离 E-0032 契约。
#[test]
fn entry_data_matches_game_dll_table() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    let table = PreferencesTable::parse(&image).expect("偏好表解析失败");

    assert_eq!(ENTRY_DATA.len(), ENTRY_COUNT);
    assert_eq!(ENTRY_COUNT, MAX_ID as usize + 1);

    for (i, entry) in ENTRY_DATA.iter().enumerate() {
        let parsed = table.by_id(i as u32).expect("id 域内必有一项");
        assert_eq!(entry.name, parsed.name, "第 {i} 项名称漂移");
        assert_eq!(Some(entry.subkey), parsed.subkey, "第 {i} 项子键漂移");
        assert_eq!(entry.kind, parsed.kind, "第 {i} 项值类型漂移");
        assert_eq!(entry.default, parsed.default_value, "第 {i} 项默认值漂移");
        assert_eq!(static_entry(i as u32).map(|e| e.name), Some(parsed.name));
    }
    assert!(static_entry(MAX_ID + 1).is_none());
}

/// E-0032 勘误后的子键直方图 23/15/26/2/7/6、值类型 67/12 与组边界。
#[test]
fn entry_data_histogram_matches_e0032() {
    let mut per_subkey = [0usize; 6];
    let mut ints = 0usize;
    let mut texts = 0usize;
    for entry in &ENTRY_DATA {
        per_subkey[entry.subkey as usize] += 1;
        match entry.kind {
            ValueKind::Int => ints += 1,
            ValueKind::Text => texts += 1,
        }
    }
    assert_eq!(per_subkey, [23, 15, 26, 2, 7, 6], "子键直方图漂移");
    assert_eq!((ints, texts), (67, 12), "值类型分布漂移");

    let bounds = [
        (0usize, SubKey::Video, "reswidth"),
        (23, SubKey::Sound, "provider"),
        (38, SubKey::Gameplay, "gamespeed"),
        (64, SubKey::String, "userbnet"),
        (66, SubKey::Map, "skirmish_V0"),
        (72, SubKey::Misc, "seenintromovie"),
    ];
    for (id, subkey, name) in bounds {
        assert_eq!(ENTRY_DATA[id].subkey, subkey, "id {id} 子键归属漂移");
        assert_eq!(ENTRY_DATA[id].name, name, "id {id} 组边界名称漂移");
    }
    assert_eq!(ENTRY_DATA[78].name, "chatsupport");
    assert_eq!(ENTRY_DATA[78].subkey, SubKey::Misc);

    let anchors = [
        ("reswidth", 800),
        ("gamma", 30),
        ("maxfps", 200),
        ("netgameport", 6112),
        ("ammrace", 32),
        ("chatsupport", 0),
    ];
    for (name, value) in anchors {
        let entry = ENTRY_DATA
            .iter()
            .find(|e| e.name == name)
            .expect("锚点项缺失");
        assert_eq!(entry.default_int(), value, "{name} 默认值漂移");
    }

    // 12 项字符串型（E-0032 值类型 = 1）。
    for id in [50u32, 51, 52, 64, 65, 66, 67, 68, 69, 70, 71, 73] {
        assert_eq!(
            ENTRY_DATA[id as usize].kind,
            ValueKind::Text,
            "id {id} 应为字符串型"
        );
    }
}

/// 注册表键构造：`"Warcraft III" + 子键名`，值名为表项名称（E-0032）。
#[test]
fn registry_paths_match_e0032_construction() {
    assert_eq!(SubKey::Video.registry_key(), "Warcraft III\\Video");
    assert_eq!(SubKey::Sound.registry_key(), "Warcraft III\\Sound");
    assert_eq!(SubKey::Gameplay.registry_key(), "Warcraft III\\Gameplay");
    assert_eq!(SubKey::String.registry_key(), "Warcraft III\\String");
    assert_eq!(SubKey::Map.registry_key(), "Warcraft III\\Map");
    assert_eq!(SubKey::Misc.registry_key(), "Warcraft III\\Misc");
    assert_eq!(ENTRY_DATA[0].registry_key(), "Warcraft III\\Video");
    assert_eq!(ENTRY_DATA[47].name, "netgameport");
    assert_eq!(ENTRY_DATA[47].registry_key(), "Warcraft III\\Gameplay");
    assert_eq!(ENTRY_DATA[78].registry_key(), "Warcraft III\\Misc");
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Write {
    Int(String, String, i32),
    Text(String, String, String),
}

#[derive(Default)]
struct MockRegistry {
    ints: HashMap<(String, String), i32>,
    texts: HashMap<(String, String), String>,
    writes: Vec<Write>,
}

impl MockRegistry {
    fn put_int(&mut self, key: &str, value: &str, data: i32) {
        self.ints
            .insert((key.to_string(), value.to_string()), data);
    }

    fn put_text(&mut self, key: &str, value: &str, data: &str) {
        self.texts
            .insert((key.to_string(), value.to_string()), data.to_string());
    }
}

impl RegistryStore for MockRegistry {
    fn read_int(&mut self, key: &str, value: &str) -> Option<i32> {
        self.ints
            .get(&(key.to_string(), value.to_string()))
            .copied()
    }

    fn read_text(&mut self, key: &str, value: &str) -> Option<String> {
        self.texts
            .get(&(key.to_string(), value.to_string()))
            .cloned()
    }

    fn write_int(&mut self, key: &str, value: &str, data: i32) -> bool {
        self.writes
            .push(Write::Int(key.to_string(), value.to_string(), data));
        true
    }

    fn write_text(&mut self, key: &str, value: &str, data: &str) -> bool {
        self.writes.push(Write::Text(
            key.to_string(),
            value.to_string(),
            data.to_string(),
        ));
        true
    }
}

#[test]
fn reads_materialize_defaults_and_cache() {
    let mut prefs = RuntimePreferences::new();
    assert_eq!(prefs.cached_int(0), None);
    assert_eq!(prefs.read_int(0), 800);
    assert_eq!(prefs.cached_int(0), Some(800));
    assert_eq!(prefs.read_int(0), 800);

    assert_eq!(prefs.read_text(64).as_deref(), Some(""));
    assert_eq!(prefs.cached_text(64), Some(""));
    assert_eq!(prefs.cached_int(64), None, "两套缓存不得互相物化");

    assert_eq!(prefs.read_int(MAX_ID + 1), 0);
    assert_eq!(prefs.read_text(MAX_ID + 1), None);
    assert_eq!(prefs.cached_int(MAX_ID + 1), None);
    assert_eq!(prefs.cached_text(MAX_ID + 1), None);
}

/// 缓存写入只按 id 域校验、不看值类型（E-0032 `FUN_6f025a70`/`FUN_6f025930`）；
/// 两套缓存因此保持独立。
#[test]
fn int_and_text_caches_are_separate_and_writes_ignore_kind() {
    let mut prefs = RuntimePreferences::new();
    assert!(prefs.write_int(64, 7));
    assert_eq!(prefs.cached_int(64), Some(7));
    assert_eq!(prefs.cached_text(64), None);
    assert_eq!(prefs.read_text(64).as_deref(), Some(""));

    assert!(prefs.write_text(0, Some("shadow")));
    assert_eq!(prefs.cached_text(0), Some("shadow"));
    assert_eq!(prefs.read_int(0), 800);

    assert!(!prefs.write_text(0, None));
    assert!(!prefs.write_int(MAX_ID + 1, 1));
    assert!(!prefs.write_text(MAX_ID + 1, Some("x")));
}

#[test]
fn selectors_follow_e0032_sentinels() {
    assert_eq!(Selector::from_param(0x4f), Selector::None);
    assert_eq!(Selector::from_param(0x50), Selector::All);
    assert_eq!(Selector::from_param(0x00), Selector::One(0));
    assert_eq!(Selector::from_param(MAX_ID), Selector::One(MAX_ID));
    assert_eq!(Selector::from_param(0x51), Selector::OutOfRange(0x51));

    assert!(Selector::None.ids().is_empty());
    assert_eq!(Selector::All.ids().len(), ENTRY_COUNT);
    assert_eq!(Selector::One(7).ids(), vec![7]);
    assert!(Selector::OutOfRange(0x51).ids().is_empty());

    let mut prefs = RuntimePreferences::new();
    let mut store = MockRegistry::default();
    assert_eq!(prefs.load_from_registry(&mut store, Selector::None), Ok(()));
    assert_eq!(
        prefs.load_from_registry(&mut store, Selector::OutOfRange(0x51)),
        Err(RuntimeError::UnsupportedSelector(0x51))
    );
    assert_eq!(
        prefs.save_to_registry(&mut store, Selector::OutOfRange(0x51)),
        Err(RuntimeError::UnsupportedSelector(0x51))
    );
    assert_eq!(prefs.save_to_registry(&mut store, Selector::None), Ok(()));
    assert!(store.writes.is_empty());
}

/// 装载只回存读到的值；未提供的项保持未物化，首次读缓存才取默认值。
#[test]
fn load_reads_registry_by_kind_and_keeps_misses_unmaterialized() {
    let mut store = MockRegistry::default();
    store.put_int("Warcraft III\\Video", "reswidth", 1024);
    store.put_text("Warcraft III\\String", "userbnet", "soldier");
    store.put_int("Warcraft III\\Gameplay", "netgameport", 6113);

    let mut prefs = RuntimePreferences::new();
    prefs
        .load_from_registry(&mut store, Selector::All)
        .expect("全量装载");

    assert_eq!(prefs.cached_int(0), Some(1024));
    assert_eq!(prefs.read_int(0), 1024);
    assert_eq!(prefs.read_int(47), 6113);
    assert_eq!(prefs.read_text(64).as_deref(), Some("soldier"));

    assert_eq!(prefs.cached_int(1), None);
    assert_eq!(prefs.read_int(1), 600);
    assert_eq!(prefs.cached_text(65), None);
    assert_eq!(prefs.read_text(65).as_deref(), Some(""));

    let mut single = RuntimePreferences::new();
    let mut store = MockRegistry::default();
    store.put_int("Warcraft III\\Video", "gamma", 42);
    single
        .load_from_registry(&mut store, Selector::One(5))
        .expect("单 id 装载");
    assert_eq!(single.cached_int(5), Some(42));
    assert_eq!(single.cached_int(0), None);
}

/// 写侧先读缓存（未命中即物化默认值）再落注册表（E-0032 `FUN_6f025550`）。
#[test]
fn save_materializes_defaults_then_writes() {
    let mut store = MockRegistry::default();
    let mut prefs = RuntimePreferences::new();

    prefs
        .save_to_registry(&mut store, Selector::One(0))
        .expect("单 id 保存");
    assert_eq!(prefs.cached_int(0), Some(800));
    assert_eq!(
        store.writes,
        vec![Write::Int(
            "Warcraft III\\Video".into(),
            "reswidth".into(),
            800
        )]
    );

    prefs
        .save_to_registry(&mut store, Selector::One(64))
        .expect("字符串单 id 保存");
    assert_eq!(prefs.cached_text(64), Some(""));
    assert_eq!(
        store.writes[1],
        Write::Text(
            "Warcraft III\\String".into(),
            "userbnet".into(),
            String::new()
        )
    );
}

#[test]
fn save_all_writes_each_entry_once() {
    let mut store = MockRegistry::default();
    let mut prefs = RuntimePreferences::new();
    prefs.write_int(0, 1280);
    prefs.write_text(64, Some("soldier"));

    prefs
        .save_to_registry(&mut store, Selector::All)
        .expect("全量保存");
    assert_eq!(store.writes.len(), ENTRY_COUNT);

    let ints = store
        .writes
        .iter()
        .filter(|w| matches!(w, Write::Int(..)))
        .count();
    let texts = store
        .writes
        .iter()
        .filter(|w| matches!(w, Write::Text(..)))
        .count();
    assert_eq!((ints, texts), (67, 12));
    assert!(store.writes.contains(&Write::Int(
        "Warcraft III\\Video".into(),
        "reswidth".into(),
        1280
    )));
    assert!(store.writes.contains(&Write::Text(
        "Warcraft III\\String".into(),
        "userbnet".into(),
        "soldier".into()
    )));

    assert_eq!(prefs.cached_int(1), Some(600));
    assert_eq!(prefs.cached_text(73), Some(""));
}
