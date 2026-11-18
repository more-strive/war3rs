//! E-0130 面二「skin 消费面半条」消费刀·证据检查：生效档 war3skins.txt
//! 光标键 → [`SkinSet`] 产品解析 → 档内资产名（.mdl→.mdx 替换）→
//! war3.mpq 在档性——键读点到资产名的解析链产品化。
//!
//! 消费面：
//! - E-0130（面② 五节 Cursor/PlacementCursor 键值+面③ 扩展名替换与
//!   资产 9 名+面⑤ 键读点分层）；
//! - E-0040（胜出档 sha256 注册值锚）；
//! - E-0157 绑定声明④/⑤ 边界（域映射粒度未字节证实不建模——只按节名）。
//!
//! 边界：对局内光标渲染消费（E-0130 未决⑥ CCursorFrame/CCursorTokenizer/
//! CursorMode 族=P2 面）与 SetCursor 切换运行期（未决⑤ 余七体）沿留。

use war3::mpq::{Archive, CryptTable};
use war3::window::cursor::{mdx_asset_for_mdl, SkinSet, WAR3SKINS_MPQ_PATH, WAR3SKINS_SHA256};

mod common;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

fn sha256_hex(bytes: &[u8]) -> String {
    let d = common::sha256(bytes);
    let mut s = String::with_capacity(64);
    for b in d {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

#[test]
fn parse_grammar_layer() {
    // INI 文法层：注释/无关键忽略；首键先于节头忽略；后写覆写。
    let text = "; 注释行\r\nCursor=UI\\Cursor\\Orphan.mdl\r\n[Human]\r\nCursor=UI\\Cursor\\HumanCursor.mdl\r\nMisc=1\r\nPlacementCursor=R\\S\\A.blp\r\n[Orc]\r\nCursor=UI\\Cursor\\OrcCursor.mdl\r\nCursor=UI\\Cursor\\OrcCursor2.mdl\r\n";
    let set = SkinSet::parse(text);
    assert!(!set.section_names().contains(&"OrphanSection"));
    let human = set.section("Human").expect("Human 节");
    assert_eq!(human.cursor, "UI\\Cursor\\HumanCursor.mdl");
    assert_eq!(human.placement, "R\\S\\A.blp");
    assert_eq!(
        set.section("Orc").expect("Orc 节").cursor,
        "UI\\Cursor\\OrcCursor2.mdl",
        "同名键后写覆写"
    );
    assert!(set.section("NightElf").is_none(), "未知节 None（回退不猜）");
    assert_eq!(
        mdx_asset_for_mdl("UI\\Cursor\\HumanCursor.mdl"),
        "UI\\Cursor\\HumanCursor.mdx"
    );
    assert_eq!(
        mdx_asset_for_mdl("ReplaceableTextures\\Selection\\A.blp"),
        "ReplaceableTextures\\Selection\\A.blp",
        "非 .mdl 原样"
    );
}

/// 真档回放：胜出档五节经产品解析器全量对表 [`SKIN_SECTIONS`]；
/// 解析出的 .mdx 资产名在 war3.mpq 全命中。
#[test]
fn effective_file_replay_and_asset_resolution() {
    let mut patch =
        Archive::open(&std::path::Path::new(CORPUS).join("War3Patch.mpq")).expect("开 War3Patch");
    let crypt = CryptTable::new();
    let bytes = patch
        .read_file(&crypt, WAR3SKINS_MPQ_PATH.as_bytes())
        .unwrap_or_else(|e| panic!("抽取 {WAR3SKINS_MPQ_PATH} 失败：{e}"));
    assert_eq!(sha256_hex(&bytes), WAR3SKINS_SHA256, "胜出档哈希门");
    let set = SkinSet::parse(&String::from_utf8_lossy(&bytes));
    // 五节键值逐节对表（SKIN_SECTIONS = E-0130 登记表单一源）。
    for (sec, cursor, placement) in war3::window::cursor::SKIN_SECTIONS {
        let entry = set.section(sec).unwrap_or_else(|| panic!("缺节 [{sec}]"));
        assert_eq!(&entry.cursor, cursor, "[{sec}] Cursor（产品解析）");
        assert_eq!(&entry.placement, placement, "[{sec}] PlacementCursor");
        assert_eq!(
            &entry.cursor,
            &mdx_asset_for_mdl(cursor).replace(".mdx", ".mdl")
        );
    }
    // Default 节=档面回退承载（值同 Human——档内自带，非解析器注入）。
    assert_eq!(
        set.section("Default").expect("Default 节").cursor,
        set.section("Human").expect("Human 节").cursor
    );
    // .mdx 资产名在 war3.mpq 逐名命中（四种族）+PlacementCursor .blp 命中。
    let war3 = Archive::open(&std::path::Path::new(CORPUS).join("war3.mpq")).expect("开 war3.mpq");
    for race in ["Human", "Orc", "NightElf", "Undead"] {
        let mdx = set
            .cursor_asset(race)
            .unwrap_or_else(|| panic!("{race} 资产名"));
        assert!(mdx.ends_with(".mdx"), "{race} 扩展名替换");
        assert!(
            war3.find(&crypt, mdx.as_bytes()).is_some(),
            "{mdx} 在 war3.mpq"
        );
        let blp = set.section(race).expect("{race} 节").placement.clone();
        assert!(
            war3.find(&crypt, blp.as_bytes()).is_some(),
            "{blp} 在 war3.mpq"
        );
    }
}
