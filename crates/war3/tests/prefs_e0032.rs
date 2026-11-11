//! E-0032 证据检查：偏好读/写契约语义（Game.dll 静态面 + 代码面）。
//!
//! 期望值取自 docs/EVIDENCE.md E-0032（新增条目）与 E-0005/E-0009/E-0028：
//! 表基址 `0x6f950dc8` 的 `{name, subkey, kind, default}` 四字段直索引、
//! 值类型 0/1 的读/写/应用分发、写侧选择器哨兵 `0x4f/0x50`、注册表键构造。
//! 一律不复用本实现输出倒推；语料缺失=红。

mod common;

use common::sha256;
use std::path::Path;
use war3::pe::PeImage;
use war3::prefs::{
    PreferencesTable, Selector, SubKey, ValueKind, EMPTY_STRING_VA, ENTRY_COUNT, ENTRY_SIZE,
    KEY_ROOT, MAX_ID, OFF_DEFAULT, OFF_KIND, OFF_NAME, OFF_SUBKEY, SELECTOR_ALL, SELECTOR_NONE,
    TABLE_RVA,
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

/// 表中第 i 项第 off 字段的原始 u32（独立于解析器直读，用于交叉核对）。
fn raw_u32(image: &PeImage<'_>, i: usize, off: u32) -> u32 {
    image
        .read_u32(TABLE_RVA + (i * ENTRY_SIZE) as u32 + off)
        .expect("表项字段直读失败")
}

fn raw_str(image: &PeImage<'_>, i: usize, off: u32) -> String {
    let ptr = raw_u32(image, i, off);
    let rva = image.va_to_rva(ptr).expect("字段指针不在映像内");
    image.cstr(rva, 96).expect("字段串读不出").to_string()
}

/// 名称来源：读侧 `(&PTR_s_reswidth_6f950dc8)[id*4]` 直索引——
/// 第 i 项名称指针 == 表中第 i 项第 0 字段（不是「前项链」）。
#[test]
fn names_are_directly_indexed_by_id() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    let table = PreferencesTable::parse(&image).expect("偏好表解析失败");

    assert_eq!(table.entries().len(), ENTRY_COUNT);
    for i in 0..ENTRY_COUNT {
        let entry = table.by_id(i as u32).expect("id 域内必有一项");
        assert_eq!(entry.index, i);
        assert_eq!(
            entry.name,
            raw_str(&image, i, OFF_NAME),
            "第 {i} 项名称非直索引"
        );
        if raw_u32(&image, i, OFF_DEFAULT) == EMPTY_STRING_VA {
            assert_eq!(entry.default_value, "", "第 {i} 项默认值应为空串常量");
        } else {
            let default = raw_str(&image, i, OFF_DEFAULT);
            assert_eq!(entry.default_value, default.as_str(), "第 {i} 项默认值不符");
        }
    }

    // 越界域：`FUN_6f023ed0` 对 `0x4e < id` 直接返回 0。
    assert!(table.by_id(MAX_ID).is_some());
    assert!(table.by_id(MAX_ID + 1).is_none());
    assert!(table.by_id(0x50).is_none());
}

/// 值类型字段语义：0=整型 67 项 / 1=字符串型 12 项；
/// 字符串型无应用动作（`FUN_6f023300` 恒 0），且默认值为空串常量。
#[test]
fn value_kind_matches_field_dispatch() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    let table = PreferencesTable::parse(&image).expect("偏好表解析失败");

    let mut ints = 0;
    let mut texts = 0;
    for i in 0..ENTRY_COUNT {
        let flag = image
            .read_i32(TABLE_RVA + (i * ENTRY_SIZE) as u32 + OFF_KIND)
            .expect("kind 直读失败");
        let entry = table.by_id(i as u32).expect("表项缺失");
        assert_eq!(entry.kind.flag(), flag, "第 {i} 项 kind 与表原值不符");
        match entry.kind {
            ValueKind::Int => {
                ints += 1;
                assert!(entry.kind.has_apply_action(), "整型应有应用动作");
            }
            ValueKind::Text => {
                texts += 1;
                assert!(!entry.kind.has_apply_action(), "字符串型无应用动作");
                assert_eq!(entry.default_value, "", "字符串型默认值应为空串常量");
            }
        }
        // 子键索引同样直索引第 1 字段。
        assert_eq!(
            entry.subkey_index,
            image
                .read_i32(TABLE_RVA + (i * ENTRY_SIZE) as u32 + OFF_SUBKEY)
                .expect("subkey 直读失败"),
            "第 {i} 项子键索引不符"
        );
    }
    assert_eq!((ints, texts), (67, 12), "值类型分布与 E-0032 不符");
}

/// 写侧选择器：`0x4f` 无操作、`0x50` 全量 79 项、其余按单 id；越界显式留开。
#[test]
fn selector_honours_write_side_sentinels() {
    assert_eq!(Selector::from_param(SELECTOR_NONE), Selector::None);
    assert!(Selector::from_param(SELECTOR_NONE).ids().is_empty());

    let all = Selector::from_param(SELECTOR_ALL);
    assert_eq!(all, Selector::All);
    let ids = all.ids();
    assert_eq!(ids.len(), ENTRY_COUNT);
    assert_eq!(ids.first().copied(), Some(0));
    assert_eq!(ids.last().copied(), Some(MAX_ID));

    assert_eq!(Selector::from_param(0), Selector::One(0));
    assert_eq!(Selector::from_param(MAX_ID), Selector::One(MAX_ID));
    assert_eq!(Selector::from_param(MAX_ID).ids(), vec![MAX_ID]);

    // 写侧未见上界校验 → 不得按「全部」或「单 id」猜测。
    assert_eq!(Selector::from_param(0x51), Selector::OutOfRange(0x51));
    assert!(Selector::from_param(0x51).ids().is_empty());
}

/// 注册表路径构造：键 = `"Warcraft III"` + 子键；值名 = 表项名称（E-0032 直索引）。
#[test]
fn registry_paths_follow_subkey_and_name() {
    assert_eq!(SubKey::Video.registry_key(), format!("{KEY_ROOT}\\Video"));
    assert_eq!(SubKey::Sound.registry_key(), format!("{KEY_ROOT}\\Sound"));
    assert_eq!(
        SubKey::Gameplay.registry_key(),
        format!("{KEY_ROOT}\\Gameplay")
    );
    assert_eq!(SubKey::String.registry_key(), format!("{KEY_ROOT}\\String"));
    assert_eq!(SubKey::Misc.registry_key(), format!("{KEY_ROOT}\\Misc"));
    assert_eq!(SubKey::Map.registry_key(), format!("{KEY_ROOT}\\Map"));

    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    let table = PreferencesTable::parse(&image).expect("偏好表解析失败");

    let reswidth = table.get("reswidth").expect("缺 reswidth");
    assert_eq!(reswidth.registry_value_name(), "reswidth");
    assert_eq!(
        reswidth.registry_key().as_deref(),
        Some("Warcraft III\\Video")
    );

    let maxfps = table.get("maxfps").expect("缺 maxfps");
    assert_eq!(
        maxfps.registry_key().as_deref(),
        Some("Warcraft III\\Video")
    );

    let chatsupport = table.get("chatsupport").expect("缺 chatsupport");
    assert_eq!(
        chatsupport.registry_key().as_deref(),
        Some("Warcraft III\\Misc")
    );

    let userbnet = table.get("userbnet").expect("缺 userbnet");
    assert_eq!(userbnet.kind, ValueKind::Text);
    assert_eq!(
        userbnet.registry_key().as_deref(),
        Some("Warcraft III\\String")
    );
}

/// 默认值两条读取路径：整型走 `atol`，字符串型取整串（不经 atol）。
#[test]
fn default_value_paths_split_by_kind() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    let table = PreferencesTable::parse(&image).expect("偏好表解析失败");

    for entry in table.entries() {
        match entry.kind {
            ValueKind::Int => {
                assert_eq!(entry.default_int(), war3::prefs::atol(entry.default_value));
                assert_eq!(table.default_of(entry.name), Some(entry.default_int()));
            }
            ValueKind::Text => {
                // 字符串型：读侧直接把默认值串拷给调用方（`Ordinal_501`），不经 atol。
                assert_eq!(entry.default_text(), entry.default_value);
                assert_eq!(entry.default_text(), "");
            }
        }
    }

    // 数值锚点（E-0005 六锚 + E-0009 抽样）。
    for (name, want) in [
        ("reswidth", 800),
        ("resheight", 600),
        ("colordepth", 16),
        ("refreshrate", 75),
        ("gamma", 30),
        ("maxfps", 200),
        ("netgameport", 6112),
    ] {
        assert_eq!(table.default_of(name), Some(want), "{name} 默认值不符");
    }
}
