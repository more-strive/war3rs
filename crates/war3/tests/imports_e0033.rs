//! E-0033 证据检查：PE 导入/导出目录 + 序号归属 + 注册表包装定位。
//!
//! 期望值取自 docs/EVIDENCE.md E-0033（新增条目）、E-0006（Storm 序号表 9 项）、
//! E-0010（Game.dll PE 面）：19 个导入描述符、序号导入 112/26/3、Storm 导出
//! Base=101/814 项/54 具名/460 非空、`GameMain` 单导出、Storm 直连 `Reg*` 的导出
//! 只有 304/429/430。语料缺失=红，不做跳过。

mod common;

use common::sha256;
use std::collections::BTreeSet;
use std::path::Path;
use war3::imports::{
    import_slot_owners, imported_names, imported_ordinals, resolve_ordinal_imports,
};
use war3::pe::{ImportName, PeImage};

fn corpus(name: &str) -> String {
    format!(
        "{}/../../testdata/WarcraftIIIFrozenThrone/{name}",
        env!("CARGO_MANIFEST_DIR")
    )
}

fn load(name: &str) -> Vec<u8> {
    let path = corpus(name);
    assert!(Path::new(&path).exists(), "缺基准语料 {name}");
    std::fs::read(&path).expect("语料读取失败")
}

/// 基准身份（docs/EVIDENCE.md 基准身份表）。
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const GAME_DLL_LEN: usize = 13_187_048;
const STORM_DLL_SHA256: &str = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb";
const STORM_DLL_LEN: usize = 334_312;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn corpus_identity() {
    let game = load("Game.dll");
    assert_eq!(hex(&sha256(&game)), GAME_DLL_SHA256, "Game.dll 身份不符");
    assert_eq!(game.len(), GAME_DLL_LEN);
    let storm = load("Storm.dll");
    assert_eq!(hex(&sha256(&storm)), STORM_DLL_SHA256, "Storm.dll 身份不符");
    assert_eq!(storm.len(), STORM_DLL_LEN);
}

/// 导入描述符 19 个（文件顺序），序号导入只出现在 Storm.dll(112)/WS2_32.dll(26)/ijl15.dll(3)。
#[test]
fn gamedll_import_descriptors() {
    let data = load("Game.dll");
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    let imports = image.import_directory().expect("导入目录解析失败");

    let order: Vec<&str> = imports.iter().map(|d| d.dll).collect();
    assert_eq!(
        order,
        [
            "COMCTL32.dll",
            "WINMM.dll",
            "KERNEL32.dll",
            "COMDLG32.dll",
            "ADVAPI32.dll",
            "Storm.dll",
            "WININET.dll",
            "MSVCR120.dll",
            "MSVCP120.dll",
            "WS2_32.dll",
            "SHLWAPI.dll",
            "mss32.dll",
            "OPENGL32.dll",
            "IMM32.dll",
            "USER32.dll",
            "GDI32.dll",
            "SHELL32.dll",
            "ole32.dll",
            "ijl15.dll",
        ],
        "导入描述符数量或顺序与 E-0033 不符"
    );

    let counts: Vec<(&str, usize, usize)> = imports
        .iter()
        .map(|d| {
            let ord = d
                .symbols
                .iter()
                .filter(|s| matches!(s.name, ImportName::Ordinal(_)))
                .count();
            (d.dll, ord, d.symbols.len() - ord)
        })
        .collect();
    // (DLL, 序号导入, 名称导入)
    let expect = [
        ("COMCTL32.dll", 0, 13),
        ("WINMM.dll", 0, 1),
        ("KERNEL32.dll", 0, 129),
        ("COMDLG32.dll", 0, 2),
        ("ADVAPI32.dll", 0, 7),
        ("Storm.dll", 112, 1),
        ("WININET.dll", 0, 1),
        ("MSVCR120.dll", 0, 94),
        ("MSVCP120.dll", 0, 7),
        ("WS2_32.dll", 26, 0),
        ("SHLWAPI.dll", 0, 2),
        ("mss32.dll", 0, 110),
        ("OPENGL32.dll", 0, 50),
        ("IMM32.dll", 0, 9),
        ("USER32.dll", 0, 104),
        ("GDI32.dll", 0, 25),
        ("SHELL32.dll", 0, 7),
        ("ole32.dll", 0, 3),
        ("ijl15.dll", 3, 0),
    ];
    assert_eq!(counts.len(), expect.len());
    for (got, want) in counts.iter().zip(expect) {
        assert_eq!(*got, want, "{} 的导入构成不符", want.0);
    }

    let total: usize = imports.iter().map(|d| d.symbols.len()).sum();
    assert_eq!(total, 706, "导入符号总数不符");

    // Game.dll 也直连 advapi32（5 个 Reg* + GetUserNameA + FreeSid）：注册表不止 Storm 一条路。
    let advapi = imported_names(&image, "ADVAPI32.dll").expect("ADVAPI32 导入名解析失败");
    assert_eq!(
        advapi,
        [
            "RegSetValueExA",
            "FreeSid",
            "GetUserNameA",
            "RegCloseKey",
            "RegCreateKeyExA",
            "RegOpenKeyExA",
            "RegQueryValueExA",
        ],
        "ADVAPI32 导入名集合不符"
    );
}

/// Game.dll 只导出 `GameMain`（RVA 0x297d0 = VA 0x6f0297d0）——启动链接口。
#[test]
fn gamedll_exports_gamemain() {
    let data = load("Game.dll");
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    let exports = image
        .export_directory()
        .expect("导出目录解析失败")
        .expect("Game.dll 应有导出目录");

    assert_eq!(exports.base, 1);
    assert_eq!(exports.function_count, 1);
    assert_eq!(exports.name_count, 1);
    assert_eq!(exports.exported_count(), 1);
    let only = &exports.symbols[0];
    assert_eq!(only.ordinal, 1);
    assert_eq!(only.rva, 0x297d0, "GameMain 入口 RVA 不符");
    assert_eq!(only.name, Some("GameMain"));
    assert_eq!(image.image_base() + only.rva, 0x6f0297d0);
    assert!(image.section(".text").is_some_and(|s| {
        only.rva >= s.virtual_address && only.rva < s.virtual_address + s.raw_size
    }));
}

/// Storm.dll 导出表形状：Base=101、函数表 814、具名 54、非空 460、序号区间 101..914。
#[test]
fn storm_export_table_shape() {
    let data = load("Storm.dll");
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    let exports = image
        .export_directory()
        .expect("导出目录解析失败")
        .expect("Storm.dll 应有导出目录");

    assert_eq!(image.image_base(), 0x1500_0000);
    assert_eq!(exports.base, 101);
    assert_eq!(exports.function_count, 814);
    assert_eq!(exports.name_count, 54);
    assert_eq!(
        exports.exported_count(),
        460,
        "非空导出数不符（E-0006 记 460）"
    );
    let named = exports.symbols.iter().filter(|s| s.name.is_some()).count();
    assert_eq!(named, 54, "具名导出数不符");
    assert_eq!(exports.symbols.first().unwrap().ordinal, 101);
    assert_eq!(exports.symbols.last().unwrap().ordinal, 914);

    // 具名导出抽样：SFile 族的静态方法（C++ 修饰名原样保留）。
    let open = exports.by_ordinal(172).expect("序号 172 缺失");
    assert_eq!(open.rva, 0x25170);
    assert_eq!(open.name, Some("?Open@SFile@@SGKPBDPAPAV1@@Z"));
    let ctor = exports.by_ordinal(132).expect("序号 132 缺失");
    assert_eq!(ctor.name, Some("??0CDebugSCritSect@@QAE@XZ"));
    assert_eq!(
        exports
            .by_name("?Close@SFile@@SGKPAV1@@Z")
            .map(|s| s.ordinal),
        Some(153)
    );
}

/// Game.dll 的 112 个序号导入全部落到 Storm.dll 导出，目标 RVA 逐项命中。
#[test]
fn game_ordinals_resolve_to_storm() {
    let game_data = load("Game.dll");
    let storm_data = load("Storm.dll");
    let game = PeImage::parse(&game_data).expect("PE 头解析失败");
    let storm = PeImage::parse(&storm_data).expect("PE 头解析失败");

    let resolved = resolve_ordinal_imports(&game, "Storm.dll", &storm).expect("序号归属解析失败");
    assert_eq!(resolved.len(), 112, "Storm 序号导入数不符");
    assert!(resolved.iter().all(|r| r.provider == "Storm.dll"));
    assert!(
        resolved.iter().all(|r| r.export_name.is_none()),
        "115 号段起应全为仅序号导出"
    );

    let ordinals = imported_ordinals(&game, "Storm.dll").expect("序号集合解析失败");
    assert_eq!(ordinals.len(), 112, "序号应去重后 112 个");
    assert!(ordinals.windows(2).all(|w| w[0] < w[1]), "序号集合应升序");
    assert_eq!(ordinals[0], 151);
    assert!(ordinals.contains(&421) && ordinals.contains(&575));

    // 目标序号族的入口 RVA（E-0006 已证 423=0x15036570；其余本条现场解析）。
    let want = [
        (421u16, 0x36480u32),
        (422, 0x364d0),
        (423, 0x36570),
        (424, 0x36640),
        (425, 0x366a0),
        (426, 0x36700),
        (501, 0x3a6c0),
        (502, 0x3a9e0),
        (503, 0x3ac60),
        (575, 0x3b620),
    ];
    for (ordinal, rva) in want {
        let hit = resolved
            .iter()
            .find(|r| r.ordinal == ordinal)
            .unwrap_or_else(|| panic!("序号 {ordinal} 未解析"));
        assert_eq!(hit.rva, rva, "序号 {ordinal} 的 Storm 入口 RVA 不符");
        // 入口必须落在 .text 内，且 VA 可复算。
        let s = storm.section(".text").expect("缺 .text");
        assert!(hit.rva >= s.virtual_address && hit.rva < s.virtual_address + s.raw_size);
        assert_eq!(0x1500_0000 + hit.rva, 0x1500_0000 + rva);
    }
}

/// Storm.dll 直连 `Reg*` 的导出只有 304/429/430；421–426 全族不直接碰 advapi32。
#[test]
fn storm_registry_wrappers() {
    let data = load("Storm.dll");
    let image = PeImage::parse(&data).expect("PE 头解析失败");

    let names = imported_names(&image, "ADVAPI32.dll").expect("ADVAPI32 导入名解析失败");
    assert_eq!(names.len(), 11, "Storm 的 ADVAPI32 导入数不符");
    for want in [
        "RegCloseKey",
        "RegCreateKeyExA",
        "RegDeleteKeyA",
        "RegDeleteValueA",
        "RegEnumKeyExA",
        "RegFlushKey",
        "RegOpenKeyExA",
        "RegQueryInfoKeyA",
        "RegQueryValueExA",
        "RegSetValueExA",
        "GetUserNameA",
    ] {
        assert!(names.iter().any(|n| n == want), "缺导入 {want}");
    }

    let owners = import_slot_owners(&image, "ADVAPI32.dll", "Reg").expect("槽引用归属失败");
    let keys: Vec<u32> = owners.keys().copied().collect();
    assert_eq!(keys, [304, 429, 430], "直连 Reg* 的导出集合不符");

    let expect: [(u32, &[&str]); 3] = [
        (
            304,
            &[
                "RegCloseKey",
                "RegCreateKeyExA",
                "RegDeleteKeyA",
                "RegDeleteValueA",
                "RegFlushKey",
                "RegQueryValueExA",
                "RegSetValueExA",
            ],
        ),
        (429, &["RegCloseKey", "RegEnumKeyExA", "RegOpenKeyExA"]),
        (430, &["RegCloseKey", "RegOpenKeyExA", "RegQueryInfoKeyA"]),
    ];
    for (ordinal, apis) in expect {
        let got = owners
            .get(&ordinal)
            .unwrap_or_else(|| panic!("缺 {ordinal}"));
        let want: BTreeSet<String> = apis.iter().map(|s| s.to_string()).collect();
        assert_eq!(*got, want, "序号 {ordinal} 的 Reg* 引用集合不符");
    }

    // 421–426 是 304 之上的高层包装：本身不直接引用 Reg* 槽（本条只断言「不直接」，
    // 内部调用边属字节启发式，不作为测试判据）。
    for ordinal in 421..=426u32 {
        assert!(
            !owners.contains_key(&ordinal),
            "序号 {ordinal} 不应直接引用 Reg* 槽"
        );
    }

    // 10 个 Reg* 槽在 .text 内共 21 处 `call [slot]`，无尾跳形态。
    let mut slot_vas = Vec::new();
    for desc in image.import_directory().expect("导入目录解析失败") {
        if !desc.dll.eq_ignore_ascii_case("ADVAPI32.dll") {
            continue;
        }
        for symbol in desc.symbols {
            if let ImportName::Name(name) = symbol.name {
                if name.starts_with("Reg") {
                    slot_vas.push(image.image_base() + symbol.iat_rva);
                }
            }
        }
    }
    assert_eq!(slot_vas.len(), 10, "Reg* IAT 槽数不符");
    let hits = image.scan_iat_refs(&slot_vas);
    assert_eq!(hits.len(), 21, "Reg* 槽引用命中数不符");
    assert!(
        hits.iter().all(|h| !h.tail_jump),
        "本档 Reg* 引用应全为 call 型"
    );
}

/// Storm 序号语义表与二进制一致，且形状分类与 E-0032 的实参形状对齐。
#[test]
fn storm_ordinal_table_matches_binary() {
    let storm_data = load("Storm.dll");
    let storm = PeImage::parse(&storm_data).expect("PE 头解析失败");
    assert!(
        war3::storm::verify_against(&storm)
            .expect("导出表解析失败")
            .is_empty(),
        "序号表的 RVA 与 Storm.dll 导出表不符"
    );

    assert_eq!(war3::storm::PROVIDER, "Storm.dll");
    assert_eq!(
        war3::storm::lookup(421).map(|e| e.role),
        Some(war3::storm::StormRole::RegEnumerate)
    );
    assert_eq!(
        war3::storm::lookup(422).map(|e| e.role),
        Some(war3::storm::StormRole::RegReadString { cap: 0x1000 })
    );
    assert_eq!(
        war3::storm::lookup(423).map(|e| e.role),
        Some(war3::storm::StormRole::RegReadInt)
    );
    assert_eq!(
        war3::storm::lookup(424).map(|e| e.role),
        Some(war3::storm::StormRole::Unknown),
        "424 无形状证据，必须留 Unknown 而不是猜"
    );
    assert_eq!(
        war3::storm::lookup(425).map(|e| e.role),
        Some(war3::storm::StormRole::RegWriteString)
    );
    assert_eq!(
        war3::storm::lookup(426).map(|e| e.role),
        Some(war3::storm::StormRole::RegWriteInt)
    );
    assert_eq!(
        war3::storm::lookup(503).map(|e| e.role),
        Some(war3::storm::StormRole::StrConcat)
    );
    assert_eq!(
        war3::storm::lookup(507).map(|e| e.role),
        Some(war3::storm::StormRole::StrDup)
    );
    assert_eq!(
        war3::storm::lookup(578).map(|e| e.role),
        Some(war3::storm::StormRole::StrFormat)
    );

    // 注册表族 5 项（421/422/423/425/426），且 424 不在其中。
    let reg: Vec<u32> = war3::storm::registry_entries().map(|e| e.ordinal).collect();
    assert_eq!(reg, [421, 422, 423, 425, 426]);

    // 表内每个序号都必须是 Game.dll 真实用到的序号导入（否则表是凭空写的）。
    let game_data = load("Game.dll");
    let game = PeImage::parse(&game_data).expect("PE 头解析失败");
    let imported = imported_ordinals(&game, "Storm.dll").expect("序号集合解析失败");
    for entry in war3::storm::PREFERENCES_ORDINALS {
        assert!(
            imported.contains(&(entry.ordinal as u16)),
            "序号 {} 未被 Game.dll 导入",
            entry.ordinal
        );
    }
}
