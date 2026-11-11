//! E-0028 证据检查：CPreferencesWar3 静态偏好表产品化（Game.dll `.rdata`）。
//!
//! 期望值一律取自 docs/EVIDENCE.md E-0005（读者域/atol/六锚）与 E-0009
//! （表布局 79×16、子键数组、blob 形状、逐项名称链的"顺序假设+锚点验证"结果），
//! 不从本实现输出倒推。语料缺失=测试红（诚实失败），不做跳过。
//!
//! E-0032 订正：表基址实为 0x6f950dc8、名称直索引；子键分组 Video 23 项、
//! 末项 `chatsupport` 属 `\Misc`。本文件按订正后的口径断言（见 E-0032 勘误）。

mod common;

use common::sha256;
use std::path::Path;
use war3::pe::PeImage;
use war3::prefs::{PreferencesTable, SubKey, ValueKind, ENTRY_COUNT};

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);

/// 基准身份（docs/EVIDENCE.md 基准身份表）。
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const GAME_DLL_LEN: usize = 13_187_048;

/// 79 项名称链（E-0009 §正文逐项，index 0..78 物理顺序）。
const EXPECTED_NAMES: [&str; ENTRY_COUNT] = [
    "reswidth",
    "resheight",
    "colordepth",
    "adapter",
    "refreshrate",
    "gamma",
    "modeldetail",
    "animquality",
    "texquality",
    "miplevel",
    "texcolordepth",
    "particles",
    "lights",
    "lockfb",
    "unitshadows",
    "occlusion",
    "cinematicoverrides",
    "cinematicrefresh",
    "cinematicbpp",
    "cinematicwidth",
    "cinematicheight",
    "spellfilter",
    "maxfps",
    "provider",
    "positional",
    "environmental",
    "music",
    "musicvolume",
    "sfx",
    "sfxvolume",
    "ambient",
    "movement",
    "unit",
    "subtitles",
    "nomidi",
    "softwaremidi",
    "nosoundwarn",
    "donotusewaveout",
    "gamespeed",
    "mousescroll",
    "mousescrolldisable",
    "keyscroll",
    "tooltips",
    "healthbars",
    "formations",
    "formationtoggle",
    "herobar",
    "netgameport",
    "inputsprocket",
    "ammtype",
    "ammstyles",
    "ammmapprefs",
    "ammmaphashes",
    "ammrace",
    "customfilter",
    "custommask",
    "allyFilter",
    "creepFilter",
    "terrainFilter",
    "subgrouporder",
    "multiboardon",
    "customkeys",
    "schedrace",
    "autosaveReplay",
    "userbnet",
    "userlocal",
    "skirmish_V0",
    "skirmish_V1",
    "lan_V0",
    "lan_V1",
    "battlenet_V0",
    "battlenet_V1",
    "seenintromovie",
    "campaignprofile",
    "clickedtourn",
    "clickedclan",
    "clickedladder",
    "clickedad",
    "chatsupport",
];

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn load() -> Vec<u8> {
    let path = Path::new(GAME_DLL);
    assert!(path.exists(), "缺基准目标 Game.dll");
    std::fs::read(path).expect("Game.dll 读取失败")
}

/// 动前复核：目标身份与登记一致（AGENTS.md 每窗强制）。
#[test]
fn game_dll_identity_matches_registry() {
    let data = load();
    assert_eq!(data.len(), GAME_DLL_LEN, "Game.dll 长度与登记不符");
    assert_eq!(
        hex(&sha256(&data)),
        GAME_DLL_SHA256,
        "Game.dll 哈希与登记不符"
    );
}

/// PE 段表换算：E-0009 登记 `.rdata` VA 0x94e000 / raw 0x94d400 / delta 0xc00；
/// 表→文件偏移 0x9501c8（E-0032 订正基址 0x950dc8）、blob→0x9506c0
/// （VA−image base 直读在本区不成立）。
#[test]
fn pe_section_mapping_matches_e0009() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    assert_eq!(image.image_base(), 0x6f00_0000, "image base 与 E-0005 不符");

    let rdata = image.section(".rdata").expect("缺 .rdata 段");
    assert_eq!(rdata.virtual_address, 0x94e000);
    assert_eq!(rdata.raw_pointer, 0x94d400);
    assert_eq!(rdata.virtual_address - rdata.raw_pointer, 0xc00);

    assert_eq!(
        image.rva_to_offset(0x950dc8),
        Some(0x9501c8),
        "表区换算不符"
    );
    assert_eq!(
        image.rva_to_offset(0x9512c0),
        Some(0x9506c0),
        "blob 换算不符"
    );
}

/// 79 项名称/默认值/子键逐项比对（E-0009 §正文）。
#[test]
fn prefs_table_names_and_defaults_match_e0009() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    let table = PreferencesTable::parse(&image).expect("偏好表解析失败");

    assert_eq!(table.entries().len(), ENTRY_COUNT);
    for (i, entry) in table.entries().iter().enumerate() {
        assert_eq!(entry.name, EXPECTED_NAMES[i], "第 {i} 项名称不符");
    }

    // 六锚（E-0005 已证默认对）。
    assert_eq!(table.default_of("reswidth"), Some(800));
    assert_eq!(table.default_of("resheight"), Some(600));
    assert_eq!(table.default_of("colordepth"), Some(16));
    assert_eq!(table.default_of("adapter"), Some(0));
    assert_eq!(table.default_of("refreshrate"), Some(75));
    assert_eq!(table.default_of("gamma"), Some(30));

    // 逐项默认值串（E-0009 §正文，抽样覆盖四组子键与字符串型空默认）。
    let pairs = [
        ("maxfps", "200"),
        ("provider", "2"),
        ("gamespeed", "3"),
        ("netgameport", "6112"),
        ("ammrace", "32"),
        ("schedrace", "32"),
        ("autosaveReplay", "0"),
        ("userbnet", ""),
        ("chatsupport", "0"),
    ];
    for (name, expect) in pairs {
        let entry = table.get(name).unwrap_or_else(|| panic!("缺偏好项 {name}"));
        assert_eq!(entry.default_value, expect, "偏好项 {name} 默认值不符");
    }
}

/// 布局不变量：f0=1 共 12 项且默认空串；子键索引直方图 23/15/26/2/7/6；末项
/// `chatsupport` 属 `\Misc`（E-0032 订正：Video 组 23 项、无「\Video 常量占用」槽）。
#[test]
fn prefs_layout_invariants() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    let table = PreferencesTable::parse(&image).expect("偏好表解析失败");
    let entries = table.entries();

    let flagged: Vec<&str> = entries
        .iter()
        .filter(|e| e.kind == ValueKind::Text)
        .map(|e| e.name)
        .collect();
    assert_eq!(flagged.len(), 12, "字符串型项数与 E-0009/E-0032 不符");
    assert_eq!(
        flagged,
        [
            "ammstyles",
            "ammmapprefs",
            "ammmaphashes",
            "userbnet",
            "userlocal",
            "skirmish_V0",
            "skirmish_V1",
            "lan_V0",
            "lan_V1",
            "battlenet_V0",
            "battlenet_V1",
            "campaignprofile",
        ]
    );
    for e in entries.iter().filter(|e| e.kind == ValueKind::Text) {
        assert_eq!(e.default_value, "", "{} 为字符串型但默认值非空", e.name);
    }
    for e in entries.iter().filter(|e| e.kind == ValueKind::Int) {
        assert_eq!(e.kind.flag(), 0, "{} 的整型标记不符", e.name);
    }

    let mut hist = std::collections::BTreeMap::<i32, usize>::new();
    for e in entries {
        *hist.entry(e.subkey_index).or_default() += 1;
    }
    let expect = [(0, 23), (1, 15), (2, 26), (3, 2), (5, 6), (4, 7)];
    assert_eq!(hist.len(), expect.len(), "子键索引取值域与 E-0032 不符");
    for (k, n) in expect {
        assert_eq!(hist.get(&k), Some(&n), "子键索引 {k} 项数不符");
    }

    let last = &entries[ENTRY_COUNT - 1];
    assert_eq!(last.name, "chatsupport");
    assert_eq!(
        last.subkey_index, 4,
        "末项子键索引应为 \\Misc（E-0032 订正）"
    );
    assert_eq!(last.subkey, Some(SubKey::Misc));

    // 子键分组边界（E-0032 直索引实测）：Video #0–#22、Sound #23–#37、
    // Gameplay #38–#63、String #64–#65、Map #66–#71、Misc #72–#78。
    assert_eq!(entries[0].subkey, Some(SubKey::Video));
    assert_eq!(entries[22].subkey, Some(SubKey::Video));
    assert_eq!(entries[23].subkey, Some(SubKey::Sound));
    assert_eq!(entries[37].subkey, Some(SubKey::Sound));
    assert_eq!(entries[38].subkey, Some(SubKey::Gameplay));
    assert_eq!(entries[63].subkey, Some(SubKey::Gameplay));
    assert_eq!(entries[64].subkey, Some(SubKey::String));
    assert_eq!(entries[65].subkey, Some(SubKey::String));
    assert_eq!(entries[66].subkey, Some(SubKey::Map));
    assert_eq!(entries[71].subkey, Some(SubKey::Map));
    assert_eq!(entries[72].subkey, Some(SubKey::Misc));
    assert_eq!(entries[78].subkey, Some(SubKey::Misc));
}

/// blob 形状：99 串 = 5 子键 + 79 名称 + 15 值串；区间 0x44c 字节；全 4 对齐，
/// 其中 52 串恰 8 对齐（E-0009 对 E-0005"八对齐"的修正）。
#[test]
fn prefs_blob_shape_matches_e0009() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    let table = PreferencesTable::parse(&image).expect("偏好表解析失败");
    let shape = table.shape();

    assert_eq!(shape.blob_start_rva, 0x9512c0);
    assert_eq!(shape.blob_end_rva, 0x95170c);
    assert_eq!(shape.blob_end_rva - shape.blob_start_rva, 0x44c);
    assert_eq!(shape.blob_string_count, 99);
    assert_eq!(shape.blob_eight_aligned, 52, "8 对齐串数不符");

    // 79 项默认值只有 15 个不同串（另 12 项指向空串常量）。
    let distinct: std::collections::BTreeSet<&str> = table
        .entries()
        .iter()
        .map(|e| e.default_value)
        .filter(|v| !v.is_empty())
        .collect();
    assert_eq!(distinct.len(), 15, "去重默认值串数不符");
}

/// atol 读取路径（E-0005：读者 `FUN_6f023ed0` 以 atol 取默认值）。
#[test]
fn prefs_default_int_follows_c_atol() {
    assert_eq!(war3::prefs::atol("800"), 800);
    assert_eq!(war3::prefs::atol("6112"), 6112);
    assert_eq!(war3::prefs::atol("+42"), 42);
    assert_eq!(war3::prefs::atol("-9"), -9);
    assert_eq!(war3::prefs::atol(""), 0, "空串 atol 应为 0");
    assert_eq!(war3::prefs::atol("  75abc"), 75, "atol 首位非数字即停");
    assert_eq!(war3::prefs::atol("abc"), 0);

    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    let table = PreferencesTable::parse(&image).expect("偏好表解析失败");
    for name in [
        "reswidth",
        "resheight",
        "colordepth",
        "refreshrate",
        "gamma",
    ] {
        let entry = table.get(name).expect("缺锚点项");
        assert_eq!(
            table.default_of(name),
            Some(war3::prefs::atol(entry.default_value)),
            "{name} 的数值读取路径与 atol 不一致"
        );
    }
}
