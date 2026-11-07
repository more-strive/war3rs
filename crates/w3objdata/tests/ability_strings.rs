//! 真语料锁（轨道⑩ 长尾·技能字符串刀）：`Units\*AbilityStrings.txt` 级联。
//!
//! 数据面定案（2026-11-06 探针）：
//! 1. **基表四档级联**：war3.mpq 全族在档（Human/Neutral/Common/Item
//!    系列），War3Patch/War3xLocal 中文覆盖基表英文——基表文案随安装
//!    语言，断言只断非空（183 名字层同纪律）；
//! 2. **图内覆盖**：DotA 6.83d 图内隐藏段整表替换——`[AHbz]` 被影子行
//!    复用为 "Nether Blast"（166 刀 A0BF 同模式：码位 ≠ 原版技能）、
//!    `[Aamk]` "Attribute Bonus" + 完整英文 Ubertip。**图内值是优化器
//!    固定输出，稳定可钉**；
//! 3. 值形态：`Tip=`/`Ubertip=` 逗号逐级（引号形条目内英文逗号安全）。

use std::path::Path;

use w3mpq::Archive;
use w3objdata::GameData;

const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";
const MAP: &str = "../../testdata/DotA v6.83d.w3x";

fn fixtures() -> Option<(std::path::PathBuf, std::path::PathBuf)> {
    let game = Path::new(env!("CARGO_MANIFEST_DIR")).join(GAME);
    let map = Path::new(env!("CARGO_MANIFEST_DIR")).join(MAP);
    if game.join("war3.mpq").is_file() && map.is_file() {
        Some((game, map))
    } else {
        eprintln!("跳过：游戏资产或地图缺席");
        None
    }
}

/// 基表安装：标准技能的名称/提示/热键都解得出来（语言无关断言）
#[test]
fn base_install_yields_ability_texts() {
    let Some((game_dir, _)) = fixtures() else {
        return;
    };
    let mut game = GameData::open(&game_dir).unwrap();
    let t = game.ability_strings();
    eprintln!("base sections = {}", t.sections());
    assert!(t.sections() > 200, "技能字符串段应成规模：{}", t.sections());
    let name = t.name(*b"AHbz").expect("AHbz 应有名称");
    assert!(!name.is_empty());
    let tip = t.tip(*b"AHbz", 1).expect("AHbz 应有 1 级提示");
    assert!(
        tip.contains("|cffffcc00"),
        "Tip 含热键色码（如实透传）：{tip}"
    );
    let uber = t.ubertip(*b"AHbz", 1).expect("AHbz 应有 1 级说明");
    assert!(!uber.is_empty());
    assert_eq!(t.hotkey(*b"AHbz"), Some("B"), "暴风雪热键 B（国际锚）");
}

/// 图内覆盖：DotA 优化图整表替换——影子码位 + 自定义技能英文文案
#[test]
fn dota_overlay_replaces_ability_texts() {
    let Some((game_dir, map_path)) = fixtures() else {
        return;
    };
    let mut game = GameData::open(&game_dir).unwrap();
    game.overlay_map(Archive::open(&map_path).unwrap());
    let t = game.ability_strings();
    // 影子码位复用（探针实证，稳定英文输出）
    assert_eq!(
        t.name(*b"AHbz"),
        Some("Nether Blast"),
        "图内 [AHbz] 被影子行替换（SLK 码位复用，166 A0BF 同模式）"
    );
    // Aamk（属性加点）图内全量英文
    assert_eq!(t.name(*b"Aamk"), Some("Attribute Bonus"));
    let uber = t.ubertip(*b"Aamk", 1).expect("Aamk 应有 1 级说明");
    assert!(
        uber.contains("2 points"),
        "Aamk L1 Ubertip 语料锚（逐级 +2 累计）：{uber}"
    );
    let uber3 = t.ubertip(*b"Aamk", 3).expect("Aamk L3");
    assert!(
        uber3.contains("6 points"),
        "Aamk L3 Ubertip（2/4/6 阶梯旁证，与 236 加点刀阶梯互证）：{uber3}"
    );
    // A0BF（DotA 暴击被动）：段在但 Tip/Ubertip 空占位——归一 None
    assert_eq!(t.name(*b"A0BF"), Some("Web Bonus"));
    assert_eq!(t.tip(*b"A0BF", 1), None, "空 Tip 条目归一 None");
    // 逐级数：Aamk Ubertip 10 级阶梯（图内 levels=10，236 刀解钳面）
    let u10 = t.ubertip(*b"Aamk", 10).expect("Aamk L10 应在");
    assert!(
        u10.contains("20 points"),
        "Aamk L10 = 20 points 累计：{u10}"
    );
}

/// 热键定案锁（S6 依赖 #3 勘察半边，2026-11-07 探针实证）：
/// DotA 技能热键真身 = **图内导入 `*AbilityStrings.txt` 的 `Hotkey=`**
/// （1832 段带值、其中 A0* 自定义技 734 个）；w3a 零热键字段（DotA 的
/// w3a custom=0/热键族 0 次）、`*AbilityFunc.txt` 零 `Hotkey=`、
/// AbilityMetaData 的热键行（ahky/arhk/auhk）全是 Profile 层引用。
/// 锚点值 = 图内文件直读实证（优化器固定输出，稳定可钉）。下行接线
/// （AbilityTextEntry + hotkey 字段）归后续刀——proto/bridge/serve 面
/// 与在途刀错峰。
#[test]
fn dota_ability_hotkeys_live_in_strings_layer() {
    let Some((game_dir, map_path)) = fixtures() else {
        return;
    };
    let mut game = GameData::open(&game_dir).unwrap();
    game.overlay_map(Archive::open(&map_path).unwrap());
    let t = game.ability_strings();
    // 自定义技（A0XX）锚点：只有图内段定义——级联命中即证明图内源可达
    assert_eq!(t.hotkey(*b"A001"), Some("E"), "A001 锚（图内直读 E）");
    assert_eq!(t.hotkey(*b"A004"), Some("T"), "A004 锚（图内直读 T）");
    assert_eq!(t.hotkey(*b"A00S"), Some("F"), "A00S 锚（图内直读 F）");
    // 影子码位（AHbz→Nether Blast）：热键随图内段走（基表同为 B）
    assert_eq!(t.hotkey(*b"AHbz"), Some("B"), "影子码位热键 B");
    // 如实缺席锚：Aamk（属性加点）图内段无 Hotkey 键
    assert_eq!(t.hotkey(*b"Aamk"), None, "Aamk 无热键是事实不是解析缺陷");
}
