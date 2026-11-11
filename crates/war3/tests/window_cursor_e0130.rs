//! E-0130 面二产品锚：光标契约（window::cursor）摘要互证 + 真档回放。
//!
//! 证据：E-0130（摘要 `evidence/summaries/e0130-cursor-face.txt`）、
//! E-0040（war3skins 注册值 sha256）。真语料回放：War3Patch.mpq 抽取
//! `UI\war3skins.txt` → sha256 校验 → 五节光标键逐节断言（Default=Human
//! 回退对）；资产在档性：(listfile) 过滤 `UI\Cursor\*` → 9 名/5 blp/4 mdx。

use std::path::Path;

use war3::mpq::{Archive, CryptTable};
use war3::window::cursor::{
    BLIZZARD_CURSOR_REFS, BLIZZARD_CURSOR_STR_VA, CURSOR_ASSET_BLP_COUNT, CURSOR_ASSET_COUNT,
    CURSOR_ASSET_MDX_COUNT, CURSOR_FALLBACK_IDC_ARROW, EXE_CURSOR_RES_ID, LOAD_CURSOR_A_IAT,
    SET_CURSOR_CALLERS, SET_CURSOR_IAT, SKIN_KEY_CURSOR_CONSUMERS, SKIN_KEY_CURSOR_DATA_REF,
    SKIN_KEY_CURSOR_REF_SITES, SKIN_KEY_CURSOR_VA, SKIN_KEY_PLACEMENT_CONSUMER,
    SKIN_KEY_PLACEMENT_VA, SKIN_SECTIONS, WAR3SKINS_MPQ_PATH, WAR3SKINS_SHA256,
};

fn summary() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../evidence/summaries/e0130-cursor-face.txt");
    std::fs::read_to_string(&path).expect("读 E-0130 光标摘要（git 管理档）")
}

fn corpus(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone")
        .join(name)
}

/// 摘要 [A][B][D] 互证：IAT/串/引用/资源树证据。
#[test]
fn anchors_match_summary() {
    let text = summary();
    // [A] IAT 槽。
    assert!(text.contains(&format!("LoadCursorA@0x{:x}", LOAD_CURSOR_A_IAT)));
    assert!(text.contains(&format!("SetCursor@0x{:x}", SET_CURSOR_IAT)));
    // [B] 资源树：Game.dll 双零 / War3.exe id 型单资源。
    assert!(
        text.contains("RT_CURSOR=0 RT_GROUP_CURSOR=0"),
        "Game.dll 资源树双零"
    );
    assert!(
        text.contains("RT_CURSOR=1 RT_GROUP_CURSOR=0"),
        "War3.exe id 型单资源"
    );
    assert!(text.contains(&format!("CURSOR 名='{}'", EXE_CURSOR_RES_ID)));
    // [D] 串引用。
    assert!(text.contains(&format!(
        "0x{:x} \"BlizzardCursor.cur\"",
        BLIZZARD_CURSOR_STR_VA
    )));
    let refs_line = text
        .lines()
        .find(|l| l.contains("\"BlizzardCursor.cur\" 串 ->"))
        .expect("BlizzardCursor.cur xrefs 行");
    for r in BLIZZARD_CURSOR_REFS {
        assert!(refs_line.contains(&format!("0x{:x}", r)), "引用 {r:#x}");
    }
    let cursor_key_line = text
        .lines()
        .find(|l| l.contains("\"Cursor\"（skin 键名）串 ->"))
        .expect("Cursor 键 xrefs 行");
    // xrefs 行给的是引用点（指令地址），非含入函数头。
    for site in SKIN_KEY_CURSOR_REF_SITES {
        assert!(
            cursor_key_line.contains(&format!("0x{:x}", site)),
            "引用点 {site:#x}"
        );
    }
    // 引用点 → 含入函数映射（摘要「含入:」行；前四引用点对应四消费者）。
    for (site, consumer) in SKIN_KEY_CURSOR_REF_SITES[..4]
        .iter()
        .zip(SKIN_KEY_CURSOR_CONSUMERS.iter())
    {
        let map_line = text
            .lines()
            .find(|l| {
                l.trim_start()
                    .starts_with(&format!("含入: 0x{:x} -> 0x{:x}", site, consumer))
            })
            .unwrap_or_else(|| panic!("含入映射 {site:#x}->{consumer:#x} 缺"));
        assert!(map_line.contains(&format!("FUN_{:x}", consumer)));
    }
    let placement_line = text
        .lines()
        .find(|l| l.contains("\"PlacementCursor\" 串 ->"))
        .expect("PlacementCursor xrefs 行");
    // PlacementCursor 引用点（0x6f3f9556）与含入函数（FUN_6f3f9540）两层。
    assert!(
        placement_line.contains("0x6f3f9556"),
        "PlacementCursor 引用点"
    );
    assert!(
        text.lines()
            .any(|l| l.trim_start().starts_with("含入: 0x6f3f9556 -> 0x6f3f9540")),
        "PlacementCursor 含入映射"
    );
    assert!(text.contains(&format!("0x{:x} \"Cursor\"", SKIN_KEY_CURSOR_VA)));
    assert!(text.contains(&format!(
        "0x{:x} \"PlacementCursor\"",
        SKIN_KEY_PLACEMENT_VA
    )));
    // [D] SetCursor 两调用点。
    for caller in SET_CURSOR_CALLERS {
        assert!(
            text.contains(&format!("0x{:x}", caller)),
            "SetCursor 调用点"
        );
    }
    // 面结论①：回退支。
    assert!(text.contains("0x7f00"), "回退支 IDC_ARROW 在结论①");
    assert_eq!(CURSOR_FALLBACK_IDC_ARROW, 0x7f00);
}

/// 真档回放：War3Patch.mpq 抽取 war3skins.txt → sha256 校验 → 五节键值断言。
#[test]
fn war3skins_cursor_keys_replay() {
    let Ok(mut archive) = Archive::open(&corpus("War3Patch.mpq")) else {
        panic!("打开 War3Patch.mpq 失败（testdata 基准语料缺失）");
    };
    let crypt = CryptTable::new();
    let bytes = archive
        .read_file(&crypt, WAR3SKINS_MPQ_PATH.as_bytes())
        .unwrap_or_else(|e| panic!("抽取 {WAR3SKINS_MPQ_PATH} 失败：{e}"));
    // sha256 校验（=E-0040 注册值锚）。
    let digest = sha256_hex(&bytes);
    assert_eq!(
        digest, WAR3SKINS_SHA256,
        "war3skins.txt sha256 与 E-0040/E-0130 登记值不符"
    );
    // 简单 INI 解析：[节] / 键=值（war3skins 文法层属 profile 域，此处仅回放断言）。
    let text = String::from_utf8_lossy(&bytes);
    let mut section = String::new();
    let mut got: Vec<(String, String, String)> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].to_string();
        } else if let Some((k, v)) = line.split_once('=') {
            if k.trim() == "Cursor" || k.trim() == "PlacementCursor" {
                if let Some(entry) = got.iter_mut().find(|(s, _, _)| *s == section) {
                    if k.trim() == "Cursor" {
                        entry.1 = v.trim().to_string();
                    } else {
                        entry.2 = v.trim().to_string();
                    }
                } else {
                    let entry = (
                        section.clone(),
                        if k.trim() == "Cursor" {
                            v.trim().to_string()
                        } else {
                            String::new()
                        },
                        if k.trim() == "PlacementCursor" {
                            v.trim().to_string()
                        } else {
                            String::new()
                        },
                    );
                    got.push(entry);
                }
            }
        }
    }
    assert_eq!(got.len(), 5, "五节均有光标键");
    for (sec, cursor, placement) in &SKIN_SECTIONS {
        let entry = got
            .iter()
            .find(|(s, _, _)| s == sec)
            .unwrap_or_else(|| panic!("缺节 [{sec}]"));
        assert_eq!(&entry.1, cursor, "[{sec}] Cursor 键值（真档回放）");
        assert_eq!(
            &entry.2, placement,
            "[{sec}] PlacementCursor 键值（真档回放）"
        );
    }
}

/// 资产在档性：胜出档 war3.mpq 的 (listfile) 过滤 UI\Cursor\* → 9 名分布。
#[test]
fn cursor_assets_in_war3_mpq() {
    let Ok(mut archive) = Archive::open(&corpus("war3.mpq")) else {
        panic!("打开 war3.mpq 失败（testdata 基准语料缺失）");
    };
    let crypt = CryptTable::new();
    let listfile = archive
        .read_file(&crypt, b"(listfile)")
        .expect("读 (listfile)");
    let binding = String::from_utf8_lossy(&listfile);
    let assets: Vec<&str> = binding
        .lines()
        .filter(|l| {
            l.to_ascii_lowercase().starts_with("ui\\cursor\\")
                && (l.to_ascii_lowercase().ends_with(".blp")
                    || l.to_ascii_lowercase().ends_with(".mdx"))
        })
        .collect();
    assert_eq!(
        assets.len(),
        CURSOR_ASSET_COUNT,
        "UI\\Cursor\\* 资产 {assets:?} 应 {CURSOR_ASSET_COUNT} 名"
    );
    let blp = assets
        .iter()
        .filter(|l| l.to_ascii_lowercase().ends_with(".blp"))
        .count();
    let mdx = assets
        .iter()
        .filter(|l| l.to_ascii_lowercase().ends_with(".mdx"))
        .count();
    assert_eq!(blp, CURSOR_ASSET_BLP_COUNT, "5 blp");
    assert_eq!(mdx, CURSOR_ASSET_MDX_COUNT, "4 mdx（键值 .mdl 的同名实体）");
    // 四族 Cursor 名在档（Human/Orc/NightElf/Undead .mdx）。
    for race in ["Human", "Orc", "NightElf", "Undead"] {
        assert!(
            assets.iter().any(|l| {
                let needle = format!("{}cursor.md", race.to_ascii_lowercase());
                l.to_ascii_lowercase().contains(&needle)
            }),
            "{race} 光标资产在档"
        );
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    // 与 harness/记录器同款算法口径的独立实现（测试面不引依赖）。
    // SHA-256 纯 Rust 直写（FIPS 180-4）。
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bit_len = (bytes.len() as u64).wrapping_mul(8);
    let mut data = bytes.to_vec();
    data.push(0x80);
    while data.len() % 64 != 56 {
        data.push(0);
    }
    data.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in data.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}
