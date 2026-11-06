//! 真语料锁：单位声音绑定（`Units\unitUI.slk`）+ 命中音表（`UnitCombatSounds.slk`）。
//!
//! A3b 的价值全在「这层绑定接得上 A3a 的表」——单测只证明解析器能读合成字节，
//! 下面把语料侧的五个断言钉住：
//!
//! 1. **表在哪几档**：war3 463 / War3x 812 / War3Patch 836 行，War3xLocal 无。
//!    ⚠ 别用 `mpq list | head` 判断有无：输出按名排序，`UI\SoundInfo\*` 一长串
//!    会把 `Units\unitUI.slk` 挤出截断视野——本刀第一版就是这么误判成
//!    「只有 War3Patch 有」的，被本测试抓住。存在性只认 `read`。
//! 2. **形态**：836 行 / rawcode 全 4 字符唯一 / 声音集 349 / 49 个单位无声音集 /
//!    材质 5 种无一未知 / 武器音 12 种、槽位 292（284 + 8 个砍木双武器）。
//! 3. **大小写**：19 个声音集与 ack 表行键只差大小写（`WolfRider` vs
//!    `Wolfrider` 之类），精确查会落空、不敏感查必须命中——**这是真坑**，
//!    丢的是狼骑/憎恶/树妖这类会说话的单位。
//! 4. **接不上的如实记账**：52 个声音集在 `UnitAckSounds` 无行（建筑/装饰/彩蛋）；
//!    反向 9 个 ack 基名没有单位引用（含 `HeroRanger` 战役游侠——A3a 里 22 条
//!    素材缺席的那位，它压根不在单位表里）。
//! 5. **命中音**：60 行 = 13 武器 × 5 材质缺 5；单位表上界口径缺 4（全是
//!    `AxeMediumChop*`）；60 行的 `.wav` 全部可读。
//!
//! 依据 `testdata/WarcraftIIIFrozenThrone`（不入库）；缺失即跳过。

use std::collections::BTreeMap;
use std::path::Path;

use w3audio::sound_table::{SoundEvent, SoundTable, SLK_PATH as ACK_SLK};
use w3audio::unit_sound::{
    combat_sound_name, ArmorMaterial, UnitSoundTable, WeaponSlot, COMBAT_SLK_PATH,
    SLK_PATH as UNIT_SLK,
};
use w3mpq::{Archive, MpqError};

const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";
/// 游戏加载序（后开者覆盖）
const ARCHIVES: [&str; 4] = ["war3.mpq", "war3x.mpq", "War3xLocal.mpq", "War3Patch.mpq"];

/// 命中音表的组合缺口（13 武器 × 5 材质 = 65，表里 60 行）
///
/// `AxeMediumChop` 只在砍树（Wood）时响，另外 4 个材质组合引擎不会要；
/// `MetalLightSliceStone` 是单点缺——语料就这 5 个，第 6 个出现即失败。
const COMBAT_TABLE_GAPS: [&str; 5] = [
    "AxeMediumChopEthereal",
    "AxeMediumChopFlesh",
    "AxeMediumChopMetal",
    "AxeMediumChopStone",
    "MetalLightSliceStone",
];

/// 单位表**会要求**但命中音表没有的组合（上界口径：本单位武器 × 全 5 材质）
const UNIT_COMBAT_GAPS: [&str; 4] = [
    "AxeMediumChopEthereal",
    "AxeMediumChopFlesh",
    "AxeMediumChopMetal",
    "AxeMediumChopStone",
];

/// 没有任何单位引用的 ack 基名（CI 口径）——建筑 + 战役专属英雄 + 绵羊环境音
const UNREFERENCED_ACK_BASES: [&str; 9] = [
    "BearDen",
    "GargoyleSpire",
    "HeroAvatarMountainKing",
    "HeroDreadLordMorphed",
    "HeroRanger",
    "MaievLater",
    "OrcLumberMill",
    "SheepRandomSounds",
    "TrollBurrowReinforced",
];

fn open_cascade() -> Vec<(String, Archive)> {
    let mut out = Vec::new();
    for arc_name in ARCHIVES {
        let path = format!("{GAME}/{arc_name}");
        if !Path::new(&path).is_file() {
            continue;
        }
        let arc = Archive::open(&path).unwrap_or_else(|e| panic!("{arc_name} 打不开: {e}"));
        out.push((arc_name.to_string(), arc));
    }
    out
}

/// 级联里最后一份成功读到的 SLK（= 游戏实际加载的那份）
fn load_effective(arcs: &[(String, Archive)], path: &str) -> Option<(String, Vec<u8>)> {
    let mut found: Option<(String, Vec<u8>)> = None;
    for (name, arc) in arcs {
        if let Ok(data) = arc.read(path) {
            found = Some((name.clone(), data));
        }
    }
    found
}

fn read_any(arcs: &[(String, Archive)], path: &str) -> Option<Vec<u8>> {
    arcs.iter().rev().find_map(|(_, arc)| arc.read(path).ok())
}

#[test]
fn unit_ui_lives_in_three_archives_but_not_war3xlocal() {
    if !Path::new(GAME).is_dir() {
        eprintln!("跳过：语料目录 {GAME} 不在场");
        return;
    }
    let arcs = open_cascade();
    let mut rows_per_archive: BTreeMap<&str, usize> = BTreeMap::new();
    for (name, arc) in &arcs {
        let hit = arc.read(UNIT_SLK);
        let listed = arc
            .listfile_names()
            .iter()
            .any(|n| n.eq_ignore_ascii_case(UNIT_SLK));
        eprintln!(
            "{name}: 按哈希读 {} / listfile 里有 {listed}",
            if hit.is_ok() { "到了" } else { "读不到" }
        );
        match hit {
            Ok(data) => {
                rows_per_archive.insert(name.as_str(), count_rows(&data));
                if name == "War3xLocal.mpq" {
                    panic!("War3xLocal 不该有 {UNIT_SLK}（语料事实）");
                }
            }
            Err(MpqError::NotFound(_)) => {
                assert_eq!(name, "War3xLocal.mpq", "{name} 本该有 {UNIT_SLK}");
            }
            Err(e) => panic!("{name} 读 {UNIT_SLK} 出错：{e}"),
        }
    }
    eprintln!("三档行数：{rows_per_archive:?}");
    assert_eq!(
        rows_per_archive
            .iter()
            .map(|(k, v)| (*k, *v))
            .collect::<Vec<_>>(),
        // BTreeMap 的 Ord：大写档名在前，"war3.mpq" 又排在 "war3x.mpq" 前
        vec![
            ("War3Patch.mpq", 836),
            ("war3.mpq", 463),
            ("war3x.mpq", 812),
        ],
        "三档单位表行数漂移（级联应取 War3Patch 836）"
    );
    // listfile 成员（2026-11-06 二换语料重锚）：war3/war3x 列出；
    // **War3Patch 不列但按哈希可读**——首锚「三档都列」不变式在纯净版二换后
    // 翻转（A3b「listfile 不可靠」警告的扩大化实例；存在性语义仍只认 read，
    // 行数 836 不变）；War3xLocal 两皆无
    for (name, arc) in &arcs {
        let listed = arc
            .listfile_names()
            .iter()
            .any(|n| n.eq_ignore_ascii_case(UNIT_SLK));
        assert_eq!(
            listed,
            matches!(name.as_str(), "war3.mpq" | "war3x.mpq"),
            "{name} 的 listfile 成员与二换语料锚不符（{UNIT_SLK}）"
        );
    }
}

/// 数一张 SLK 的数据行（`by_key` 已按首列去空/去注释行）
fn count_rows(data: &[u8]) -> usize {
    use w3formats::slk::Slk;
    Slk::parse(data).expect("单位表该能解析").by_key().len()
}

#[test]
fn unit_table_shape_matches_corpus() {
    if !Path::new(GAME).is_dir() {
        eprintln!("跳过：语料目录 {GAME} 不在场");
        return;
    }
    let arcs = open_cascade();
    let (from, data) = load_effective(&arcs, UNIT_SLK).expect("四档里都读不到单位表");
    let table = UnitSoundTable::from_slk(&data).expect("单位表解析失败");

    let mut armor: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut weapons: BTreeMap<&str, usize> = BTreeMap::new();
    let mut bad_rawcode: Vec<&str> = Vec::new();
    let mut unknown_armor: Vec<(&str, &str)> = Vec::new();
    for row in table.iter() {
        if row.rawcode.len() != 4 {
            bad_rawcode.push(&row.rawcode);
        }
        match row.armor {
            Some(m) => *armor.entry(m.as_str()).or_default() += 1,
            None => unknown_armor.push((row.rawcode.as_str(), row.armor_text.as_str())),
        }
        for weapon in row.weapons() {
            *weapons.entry(weapon).or_default() += 1;
        }
    }
    eprintln!(
        "单位表取自 {from}：{} 行 / {} 个声音集 / {} 个无声音集；材质 {armor:?}；武器 {:?}",
        table.len(),
        table.sound_sets().len(),
        table.units_without_sound().count(),
        weapons
    );

    assert_eq!(table.len(), 836, "单位表行数漂移");
    assert!(
        bad_rawcode.is_empty(),
        "rawcode 不是 4 字符：{bad_rawcode:?}"
    );
    assert_eq!(table.sound_sets().len(), 349, "声音集去重数漂移");
    assert_eq!(
        table.units_without_sound().count(),
        49,
        "无声音集单位数漂移"
    );
    assert!(
        unknown_armor.is_empty(),
        "出现未知受击材质（语料 836/836 可解释）：{unknown_armor:?}"
    );
    assert_eq!(
        armor,
        [
            ("Ethereal", 29),
            ("Flesh", 447),
            ("Metal", 43),
            ("Stone", 98),
            ("Wood", 219)
        ]
        .into_iter()
        .collect::<BTreeMap<_, _>>()
    );
    assert_eq!(weapons.len(), 12, "武器音取值数漂移");
    assert_eq!(
        weapons.get("AxeMediumChop"),
        Some(&8),
        "砍木音该只挂 8 个单位"
    );
    assert_eq!(
        weapons.values().sum::<usize>(),
        292,
        "武器槽总数漂移（284 个 weap1 + 8 个 weap2；552 个单位 weap1 是 `_`）"
    );
}

#[test]
fn case_differences_are_the_real_trap() {
    if !Path::new(GAME).is_dir() {
        eprintln!("跳过：语料目录 {GAME} 不在场");
        return;
    }
    let arcs = open_cascade();
    let (_, unit_data) = load_effective(&arcs, UNIT_SLK).expect("读不到单位表");
    let (_, ack_data) = load_effective(&arcs, ACK_SLK).expect("读不到声音表");
    let units = UnitSoundTable::from_slk(&unit_data).expect("单位表解析失败");
    let ack = SoundTable::from_slk(&ack_data).expect("声音表解析失败");

    // 精确查落空、不敏感查命中的声音集 —— 语料恰好 19 个
    let mut case_only: Vec<(&str, &str)> = Vec::new();
    for set in units.sound_sets() {
        if ack.events(set).is_empty() {
            if let Some((_, entry)) = ack.events_ci(set).first() {
                case_only.push((set, entry.base()));
            }
        }
    }
    case_only.sort_unstable();
    eprintln!(
        "只差大小写的 {} 个声音集：{:?}",
        case_only.len(),
        &case_only[..case_only.len().min(6)]
    );
    assert_eq!(
        case_only.len(),
        19,
        "「只差大小写」的声音集数漂移（精确查会白丢这些单位的语音）"
    );
    // 点名三个真会说话的单位：精确查空、不敏感查有
    for (set, canonical) in [("WolfRider", "Wolfrider"), ("Pitlord", "PitLord")] {
        assert!(ack.events(set).is_empty(), "`{set}` 精确查该落空");
        assert_eq!(
            ack.events_ci(set).first().map(|(_, e)| e.base()),
            Some(canonical),
            "`{set}` 不敏感查该命中 `{canonical}`"
        );
    }
    // 接线的正门（`UnitSoundTable::ack`）必须走不敏感查：狼骑选中音解析得出
    assert!(
        units
            .ack(&ack, "orai", SoundEvent::What)
            .map(|e| !e.files.is_empty())
            .unwrap_or(false),
        "狼骑的选中语音该解析出来（大小写不敏感）"
    );
}

#[test]
fn fifty_two_sound_sets_have_no_ack_rows() {
    if !Path::new(GAME).is_dir() {
        eprintln!("跳过：语料目录 {GAME} 不在场");
        return;
    }
    let arcs = open_cascade();
    let (_, unit_data) = load_effective(&arcs, UNIT_SLK).expect("读不到单位表");
    let (_, ack_data) = load_effective(&arcs, ACK_SLK).expect("读不到声音表");
    let units = UnitSoundTable::from_slk(&unit_data).expect("单位表解析失败");
    let ack = SoundTable::from_slk(&ack_data).expect("声音表解析失败");

    let orphans = units.sets_without_ack(&ack);
    eprintln!(
        "声音集 {} 个，其中 {} 个在 UnitAckSounds 无行（例：{:?}）",
        units.sound_sets().len(),
        orphans.len(),
        orphans.iter().take(6).collect::<Vec<_>>()
    );
    assert_eq!(
        orphans.len(),
        52,
        "接不上 ack 表的声音集数量漂移（建筑/装饰/彩蛋 52 个）"
    );
    // 注意 `BoneYard` 不在名单里：它只是与 `Boneyard` 差大小写（见上一条测试）
    for name in ["CityBuilding0", "Zergling", "TerranMarine"] {
        assert!(orphans.contains(name), "`{name}` 该在无语音名单里");
    }
    // 反向：9 个 ack 基名没有任何单位引用
    let mut unused: Vec<&str> = ack
        .bases()
        .keys()
        .copied()
        .filter(|base| {
            !units
                .sound_sets()
                .iter()
                .any(|s| s.eq_ignore_ascii_case(base))
        })
        .collect();
    unused.sort_unstable();
    assert_eq!(unused, UNREFERENCED_ACK_BASES, "未被引用的 ack 基名漂移");
}

#[test]
fn combat_table_shape_and_gaps() {
    if !Path::new(GAME).is_dir() {
        eprintln!("跳过：语料目录 {GAME} 不在场");
        return;
    }
    let arcs = open_cascade();
    let (_, combat_data) = load_effective(&arcs, COMBAT_SLK_PATH).expect("读不到命中音表");
    // 与 UnitAckSounds 同 schema → 走同一条解析管线，错误信息带战斗表自己的路径
    let combat = SoundTable::from_slk_at(COMBAT_SLK_PATH, &combat_data).expect("命中音表解析失败");

    let mut weapons: Vec<&str> = Vec::new();
    let mut materials: Vec<&str> = Vec::new();
    for entry in combat.iter() {
        let (weapon, material) = ArmorMaterial::ALL
            .iter()
            .find_map(|m| entry.name.strip_suffix(m.as_str()).map(|w| (w, *m)))
            .unwrap_or_else(|| panic!("命中音行名不合「武器+材质」：{}", entry.name));
        if !weapons.contains(&weapon) {
            weapons.push(weapon);
        }
        if !materials.contains(&material.as_str()) {
            materials.push(material.as_str());
        }
    }
    weapons.sort_unstable();
    materials.sort_unstable();
    eprintln!(
        "命中音表 {} 行 / {} 武器 / 材质 {:?}",
        combat.len(),
        weapons.len(),
        materials
    );

    assert_eq!(combat.len(), 60, "命中音表行数漂移");
    assert_eq!(weapons.len(), 13, "武器音种数漂移（13 种）");
    assert_eq!(materials.len(), 5, "材质种数漂移（5 种）");
    let mut gaps: Vec<String> = Vec::new();
    for weapon in &weapons {
        for material in ArmorMaterial::ALL {
            let name = combat_sound_name(weapon, material);
            if combat.get(&name).is_none() {
                gaps.push(name);
            }
        }
    }
    assert_eq!(gaps, COMBAT_TABLE_GAPS, "命中音表组合缺口漂移");

    // 60 行的 wav 全部可读
    let mut absent: Vec<String> = Vec::new();
    for entry in combat.iter() {
        for token in &entry.files {
            let path = entry.file_path(token);
            if read_any(&arcs, &path).is_none() {
                absent.push(path);
            }
        }
    }
    assert!(absent.is_empty(), "命中音表引用了读不出的文件：{absent:?}");

    // 单位表上界口径：缺 4 个，全是 AxeMediumChop*
    let (_, unit_data) = load_effective(&arcs, UNIT_SLK).expect("读不到单位表");
    let units = UnitSoundTable::from_slk(&unit_data).expect("单位表解析失败");
    assert_eq!(
        units.combat_gaps(&combat),
        UNIT_COMBAT_GAPS,
        "单位表会要求但表里没有的组合漂移"
    );
}

/// 端到端：步兵（`hfoo`）从 rawcode 走到一个真能读出来的 wav。
#[test]
fn footman_binding_resolves_to_real_files() {
    if !Path::new(GAME).is_dir() {
        eprintln!("跳过：语料目录 {GAME} 不在场");
        return;
    }
    let arcs = open_cascade();
    let (_, unit_data) = load_effective(&arcs, UNIT_SLK).expect("读不到单位表");
    let (_, ack_data) = load_effective(&arcs, ACK_SLK).expect("读不到声音表");
    let (_, combat_data) = load_effective(&arcs, COMBAT_SLK_PATH).expect("读不到命中音表");
    let units = UnitSoundTable::from_slk(&unit_data).expect("单位表解析失败");
    let ack = SoundTable::from_slk(&ack_data).expect("声音表解析失败");
    let combat = SoundTable::from_slk_at(COMBAT_SLK_PATH, &combat_data).expect("命中音表解析失败");

    let footman = units.get("hfoo").expect("步兵该在单位表里");
    eprintln!(
        "hfoo：声音集 {:?} / 武器 {:?} / 材质 {:?}({})",
        footman.sound_set,
        footman.weapons().collect::<Vec<_>>(),
        footman.armor,
        footman.armor_text
    );
    assert_eq!(footman.sound_set.as_deref(), Some("Footman"));
    assert_eq!(footman.armor, Some(ArmorMaterial::Metal));
    assert_eq!(
        footman.weapon(WeaponSlot::Primary),
        Some("MetalMediumSlice")
    );

    // 六事件全部解析到条目，且首选文件真能读出来
    let mut resolved = 0;
    for (event, entry) in ack.events("Footman") {
        assert_eq!(
            units.ack(&ack, "hfoo", event).map(|e| e.name.as_str()),
            Some(entry.name.as_str()),
            "步兵 {} 事件没走通绑定",
            event.suffix()
        );
        let first = entry.file_path(&entry.files[0]);
        assert!(
            read_any(&arcs, &first).is_some(),
            "步兵 {} 的首选文件读不出：{first}",
            event.suffix()
        );
        resolved += 1;
    }
    assert_eq!(resolved, 6, "步兵六个事件该齐（A3a 已锁，这里验绑定）");

    // 命中音：金属打金属有音
    let hit = units
        .attack(&combat, "hfoo", WeaponSlot::Primary, ArmorMaterial::Metal)
        .expect("金属打金属该有命中音");
    assert_eq!(hit.name, "MetalMediumSliceMetal");
    let path = hit.file_path(&hit.files[0]);
    assert!(
        read_any(&arcs, &path).is_some(),
        "命中音首选文件读不出：{path}"
    );
    assert!(
        units
            .attack(&combat, "hfoo", WeaponSlot::Primary, ArmorMaterial::Stone)
            .is_some(),
        "MetalMediumSliceStone 在表里（缺的是 MetalLightSliceStone）"
    );
    // 缺行是语料事实，别偷偷兜底：表里没有就得返回 None
    assert!(
        combat
            .get(&combat_sound_name("MetalLightSlice", ArmorMaterial::Stone))
            .is_none(),
        "MetalLightSliceStone 的缺失是已记档事实"
    );
    // 施法/死亡不在这两张表里——A3a 已记档，这里只防「有人往 ack 里塞 Death」
    assert!(SoundEvent::from_suffix("Death").is_none());
}
