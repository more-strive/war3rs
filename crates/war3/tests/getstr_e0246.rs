//! E-0246 按名取串域消费验收（`glue::getstr`——FUN_6f090b00 双表模型）+
//! E-0294 事实④ 三档语料锚（DateStrings 补装）。
//!
//! 真档层（缺席=skip-with-reason）：war3.mpq `UI\FrameDef\GlobalStrings.fdf`
//! +`NetworkStrings.fdf` 装载→双表（归属序=调用方指派——E-0246 未决②
//! 注记：查找序只在键冲突时影响结果）→E-0246 §B 钉值键真实文案取串→
//! 站点桥接（LMJ c0）→strncpy 截断面。
//! e0294 层：三档生效档（War3Patch 胜出——E-0130 8>3>1>0）字节/sha256/BOM/
//! 键数/CJK 逐值锚+DateStrings 第三档装载+zh-CN 值面样例。

mod common;

use std::path::Path;

use war3::fdf::tree::{Definitions, StringDomain};
use war3::glue::getstr::{fetch_text_for, GetStringTables};
use war3::mpq::{crypt::CryptTable, Archive};

fn sha_hex(bytes: &[u8]) -> String {
    common::sha256(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 双语料档装载（缺席=skip-with-reason）。
fn string_tables() -> Option<GetStringTables> {
    let mpq = Path::new(INSTALL).join("war3.mpq");
    if !mpq.exists() {
        eprintln!("skip-with-reason: 语料缺失");
        return None;
    }
    let crypt = CryptTable::new();
    let mut archive = Archive::open(&mpq).ok()?;
    let mut load = |path: &str| -> Option<StringDomain> {
        let defs = Definitions::from_archive(&mut archive, &crypt, [path]).ok()?;
        let docs: Vec<_> = defs.sources().iter().map(|s| &s.document).collect();
        Some(StringDomain::from_documents(docs).ok()?)
    };
    // 归属序=调用方指派（未决②——查找序只在键冲突时影响结果）。
    let network = load("UI\\FrameDef\\NetworkStrings.fdf")?;
    let global = load("UI\\FrameDef\\GlobalStrings.fdf")?;
    Some(GetStringTables::from_domains(&network, &global))
}

/// E-0246 §B 钉值键真实文案+站点桥接+strncpy 截断（真档）。
#[test]
fn real_string_domain_fetch() {
    let Some(tables) = string_tables() else {
        return;
    };
    assert!(tables.len_main() > 100, "NetworkStrings 域非平凡");
    assert!(tables.len_fallback() > 100, "GlobalStrings 域非平凡");
    // E-0246 §B 键（0x200=LMJ c0 站点容量档）——除 RESTART_MISSION 外
    // 均在 Global/Network 两 StringList 档有裸键命中。
    for key in [
        "NETERROR_NOPLAYERNAMESPECIFIED",
        "NETERROR_JOINGAMEFAILED",
        "NETERROR_DEFAULTERROR",
        "ERROR_ID_INVALIDPARAMS",
        "ERROR_ID_GAMENOTFOUND",
        "SLOW",
        "BNET_NEWS_NEW_ITEM_COUNT",
        "BNET_CHAT_INVITE_MESSAGE",
        "OK",
        "CANCEL",
        "GAMEOVER_NEUTRAL",
        "CONTINUE_PLAYING",
        "UPDATE_FAILED",
        "LOCAL_PLAYER",
        "ERROR_ID_DISCONNECT",
    ] {
        let hit = tables.get(key, 0x200);
        assert!(
            hit.as_deref().is_some_and(|v| !v.is_empty()),
            "键 {key} 命中（双表回退）"
        );
    }
    // **语料观察（E-0246 未决② 候选证据）**：GOM 站点键 "RESTART_MISSION"
    // （Game.dll .rdata 0x6f990dc0 裸串直证）在两 StringList 档均无裸键
    // （GlobalStrings 仅 KEY_RESTART_MISSION）——裸键的命中域不在两档
    // StringList ⇒ 回退表 0x6fbb9cac=scope 域候选的语料侧支撑。
    assert_eq!(tables.get("RESTART_MISSION", 0x200), None, "裸键两档 miss");
    assert!(
        tables.get("KEY_RESTART_MISSION", 0x200).is_some(),
        "KEY_ 前缀形命中"
    );
    // 站点桥接：LMJ c0 行键首命中（0x200 容量）——真实文案可直接进
    // dialog::face 显示面（fetch→show 纵向的取串半边）。
    let text = fetch_text_for(&tables, 8, Some(0x00), 0x200).expect("LMJ c0 取串");
    assert!(!text.is_empty());
    // strncpy 截断：小容量面（buf_size-1 字符）。
    let short = tables.get("OK", 2).expect("OK 命中");
    assert!(short.chars().count() <= 1, "2 字节容量→至多 1 字符");
    // 无钉键行（MM c5——键未 dump 面）→None；无站点行→None。
    assert_eq!(fetch_text_for(&tables, 2, Some(0x05), 0x200), None);
    assert_eq!(fetch_text_for(&tables, 2, Some(0x00), 0x200), None);
}

/// e0294 事实④：三档语料锚（War3Patch 胜出档）——字节/sha256/BOM/CJK 逐值
/// +键数下界+装载器口径（network=200/global=929，E-0246 追记四）+DateStrings
/// 第三档补装+zh-CN 值面样例（ACCEPT/|C 色标）。
#[test]
fn real_string_corpus_three_tiers_e0294() {
    use war3::glue::getstr::{
        GetStringTables, STRLIST_CORPUS, STRLIST_CORPUS_BOM, STRLIST_CORPUS_CJK_TOTAL,
    };

    let patch = Path::new(INSTALL).join("War3Patch.mpq");
    if !patch.exists() {
        eprintln!("skip-with-reason: 语料缺失");
        return;
    }
    let crypt = CryptTable::new();
    let mut archive = Archive::open(&patch).expect("War3Patch.mpq 打开失败");

    let mut total_cjk = 0usize;
    let mut network_domain: Option<StringDomain> = None;
    let mut global_domain: Option<StringDomain> = None;
    let mut date_keys = 0usize;
    for anchor in STRLIST_CORPUS {
        let data = archive
            .read_file(&crypt, anchor.path.as_bytes())
            .unwrap_or_else(|e| panic!("{} 抽取失败: {e:?}", anchor.path));
        assert_eq!(
            data.len() as u64,
            anchor.bytes,
            "{} 字节长（e0294 事实④ 表）",
            anchor.path
        );
        assert_eq!(sha_hex(&data), anchor.sha256, "{} sha256 锚", anchor.path);
        assert_eq!(
            &data[..3],
            &STRLIST_CORPUS_BOM[..],
            "{} UTF-8 BOM（zh-CN 本地化档）",
            anchor.path
        );
        // CJK 计数（probe 口径：utf-8-sig 解码后全文件 0x4E00..0x9FFF）。
        let txt = String::from_utf8(data[3..].to_vec()).expect("utf-8-sig 解码");
        let cjk = txt
            .chars()
            .filter(|c| ('\u{4E00}'..='\u{9FFF}').contains(c))
            .count();
        assert_eq!(
            cjk, anchor.cjk_chars,
            "{} CJK 字数（probe 口径）",
            anchor.path
        );
        total_cjk += cjk;

        // 域装载（DateStrings＝第三档补装——归属未证〔E-0246 未决②〕，域独立
        // 构建不入双表指派）。
        let defs = Definitions::from_archive(&mut archive, &crypt, [anchor.path])
            .unwrap_or_else(|e| panic!("{} FDF 装载失败: {e:?}", anchor.path));
        let docs: Vec<_> = defs.sources().iter().map(|s| &s.document).collect();
        let domain = StringDomain::from_documents(docs.iter().copied())
            .unwrap_or_else(|e| panic!("{} 域构建失败: {e:?}", anchor.path));
        assert!(
            domain.entries().len() >= anchor.keys_probe_lower_bound,
            "{} 装载器键数 {} ≥ probe 下界 {}（e0294/E-0246 追记四口径分立）",
            anchor.path,
            domain.entries().len(),
            anchor.keys_probe_lower_bound
        );
        match anchor.path {
            "UI\\FrameDef\\NetworkStrings.fdf" => network_domain = Some(domain),
            "UI\\FrameDef\\GlobalStrings.fdf" => global_domain = Some(domain),
            _ => date_keys = domain.entries().len(),
        }
    }
    assert_eq!(
        total_cjk, STRLIST_CORPUS_CJK_TOTAL,
        "三档 CJK 总数（probe 口径）"
    );

    // 装载器口径（E-0246 追记四 menu_preview 实跑：network=200/global=929——
    // 同一生效档、同一 StringDomain 路径）。
    let network = network_domain.expect("NetworkStrings 域");
    let global = global_domain.expect("GlobalStrings 域");
    assert_eq!(network.entries().len(), 200, "network 装载器口径（追记四）");
    assert_eq!(global.entries().len(), 929, "global 装载器口径（追记四）");
    assert!(date_keys >= 19, "DateStrings 第三档非平凡（probe 下界 19）");

    // zh-CN 值面样例（probe 同锚）：ACCEPT="接受"；KEY_BATTLE_NET 带 |C 色标
    // （E-0111 修饰文法域语料实证）。
    assert_eq!(
        global.entries().get("ACCEPT").map(String::as_str),
        Some("接受")
    );
    let bnet = global
        .entries()
        .get("KEY_BATTLE_NET")
        .expect("KEY_BATTLE_NET 命中");
    assert!(
        bnet.to_ascii_uppercase().contains("|CFFFFFFFF"),
        "|C 色标：{bnet:?}"
    );

    // 双表消费面在三档生效档上闭合（归属序=调用方指派，未决②）。
    let tables = GetStringTables::from_domains(&network, &global);
    let hit = tables.get("NETERROR_NOPLAYERNAMESPECIFIED", 0x200);
    assert!(
        hit.as_deref().is_some_and(|v| !v.is_empty()),
        "LMJ c0 站点键在生效档命中"
    );
}
