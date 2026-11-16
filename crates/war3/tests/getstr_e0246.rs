//! E-0246 按名取串域消费验收（`glue::getstr`——FUN_6f090b00 双表模型）。
//!
//! 真档层（缺席=skip-with-reason）：war3.mpq `UI\FrameDef\GlobalStrings.fdf`
//! +`NetworkStrings.fdf` 装载→双表（归属序=调用方指派——E-0246 未决②
//! 注记：查找序只在键冲突时影响结果）→E-0246 §B 钉值键真实文案取串→
//! 站点桥接（LMJ c0）→strncpy 截断面。

mod common;

use std::path::Path;

use war3::fdf::tree::{Definitions, StringDomain};
use war3::glue::getstr::{fetch_text_for, GetStringTables};
use war3::mpq::{crypt::CryptTable, Archive};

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
