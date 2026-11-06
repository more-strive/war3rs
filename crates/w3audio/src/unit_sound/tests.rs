//! 单位声音绑定的合成单测（不依赖安装目录语料）
//!
//! SLK 侧只写最小可解析形：表头 + 若干行，`K"_"` 交给 `w3formats::slk` 当注释格
//! 丢掉——与真表口径一致。语料事实由 `tests/unit_sound_corpus.rs` 锁。

use super::*;

/// 拼一张最小 SLK：`header` 是列名，`rows` 每行按列序给值（`_` = 注释格）
fn slk(header: &[&str], rows: &[&[&str]]) -> String {
    let mut s = String::from("ID;PWXL;N;E\n");
    s.push_str(&format!("B;X{};Y{};D0\n", header.len(), rows.len() + 1));
    for (i, name) in header.iter().enumerate() {
        s.push_str(&format!("C;X{};Y1;K\"{name}\"\n", i + 1));
    }
    for (r, row) in rows.iter().enumerate() {
        for (c, value) in row.iter().enumerate() {
            s.push_str(&format!("C;X{};Y{};K\"{value}\"\n", c + 1, r + 2));
        }
    }
    s.push_str("E\n");
    s
}

/// 行字面量 → `&[&[&str]]`（手写嵌套数组会退化成定长数组类型，转不到切片）
macro_rules! rows {
    ($([$($v:expr),* $(,)?]),* $(,)?) => {
        &[$( &[$($v),*] as &[&str] ),*]
    };
}

const UNIT_HEADER: [&str; 5] = ["unitUIID", "unitSound", "weap1", "weap2", "armor"];

fn unit_table(rows: &[&[&str]]) -> UnitSoundTable {
    UnitSoundTable::from_slk(slk(&UNIT_HEADER, rows).as_bytes()).expect("合成单位表该能解析")
}

/// 声音表：`(行名, 文件名)`——只给最小三列
fn sound_table(rows: &[(&str, &str)]) -> SoundTable {
    let rows: Vec<[&str; 3]> = rows
        .iter()
        .map(|(name, file)| [*name, file, "Sound\\Units\\"])
        .collect();
    let rows: Vec<&[&str]> = rows.iter().map(|r| r.as_slice()).collect();
    SoundTable::from_slk(slk(&["SoundName", "FileNames", "DirectoryBase"], &rows).as_bytes())
        .expect("合成声音表该能解析")
}

#[test]
fn parses_rows_with_all_three_bindings() {
    let table = unit_table(rows![
        ["hfoo", "Footman", "MetalMediumSlice", "_", "Metal"],
        ["ogru", "Grunt", "MetalMediumChop", "_", "Flesh"],
        [
            "hrtt",
            "HumanLumber",
            "MetalLightChop",
            "AxeMediumChop",
            "Wood"
        ],
    ]);
    assert_eq!(table.len(), 3);

    let footman = table.get("hfoo").expect("hfoo 该在表里");
    assert_eq!(footman.rawcode, "hfoo");
    assert_eq!(footman.sound_set.as_deref(), Some("Footman"));
    assert_eq!(
        footman.weapons().collect::<Vec<_>>(),
        vec!["MetalMediumSlice"]
    );
    assert_eq!(footman.armor, Some(ArmorMaterial::Metal));
    assert_eq!(footman.armor_text, "Metal");
    assert_eq!(footman.weapon(WeaponSlot::Secondary), None);

    let lumber = table.get("hrtt").expect("hrtt 该在表里");
    assert_eq!(
        lumber.weapons().collect::<Vec<_>>(),
        vec!["MetalLightChop", "AxeMediumChop"],
        "两把武器按 weap1 → weap2 顺序"
    );
    assert_eq!(
        lumber.weapon(WeaponSlot::Secondary),
        Some("AxeMediumChop"),
        "weap2 是砍木专用音"
    );
    assert_eq!(lumber.armor, Some(ArmorMaterial::Wood));

    assert_eq!(table.get("nope"), None);
    assert_eq!(
        table.sound_sets().into_iter().collect::<Vec<_>>(),
        vec!["Footman", "Grunt", "HumanLumber"]
    );
}

#[test]
fn empty_and_underscore_bindings_become_none() {
    let table = unit_table(rows![
        ["osp1", "", "_", "_", "Flesh"],
        ["ewsp", "Wisp", "_", "_", "Ethereal"],
    ]);
    let deco = table.get("osp1").expect("空声音集的行也要在表里");
    assert_eq!(deco.sound_set, None, "空串按「没有声音集」处理");
    assert_eq!(deco.weapons().count(), 0, "`_` 注释格 = 空槽");
    assert_eq!(
        table.units_without_sound().count(),
        1,
        "只有 osp1 没有声音集"
    );

    let wisp = table.get("ewsp").expect("ewsp 该在表里");
    assert_eq!(wisp.sound_set.as_deref(), Some("Wisp"));
    assert_eq!(wisp.armor, Some(ArmorMaterial::Ethereal));
}

#[test]
fn unknown_armor_keeps_text_but_has_no_material() {
    let table = unit_table(rows![["zzzz", "Ghost", "_", "_", "Bone"]]);
    let row = table.get("zzzz").expect("未知材质不该丢行");
    assert_eq!(row.armor, None);
    assert_eq!(row.armor_text, "Bone", "原文留着，别把未知值吞掉");
}

#[test]
fn missing_column_is_rejected() {
    let header = ["unitUIID", "unitSound", "weap1", "weap2"];
    let err =
        UnitSoundTable::from_slk(slk(&header, rows![["hfoo", "Footman", "A", "B"]]).as_bytes())
            .expect_err("缺 armor 列必须报错");
    match err {
        Error::MissingColumn(column) => assert_eq!(column, "armor"),
        other => panic!("应为 MissingColumn，实得 {other:?}"),
    }
}

#[test]
fn combat_sound_name_is_weapon_plus_material() {
    assert_eq!(
        combat_sound_name("MetalMediumSlice", ArmorMaterial::Metal),
        "MetalMediumSliceMetal"
    );
    assert_eq!(
        combat_sound_name("MetalHeavyBash", ArmorMaterial::Ethereal),
        "MetalHeavyBashEthereal"
    );
    // 材质名首字母大写、无分隔符——表里的行名就是这么拼的
    assert_eq!(
        combat_sound_name("WoodLightBash", ArmorMaterial::Wood),
        "WoodLightBashWood"
    );
}

#[test]
fn ack_resolves_through_sound_set_and_reports_all_three_nones() {
    let units = unit_table(rows![
        ["hfoo", "Footman", "MetalMediumSlice", "_", "Metal"],
        ["osp1", "", "_", "_", "Flesh"],
        ["zfrm", "NoSuchSet", "_", "_", "Flesh"],
    ]);
    let ack = sound_table(&[
        ("FootmanWhat", "Footman\\FootmanWhat1.wav"),
        ("FootmanYes", "Footman\\FootmanYes1.wav"),
    ]);

    let what = units
        .ack(&ack, "hfoo", SoundEvent::What)
        .expect("步兵的选中语音该解析出来");
    assert_eq!(what.name, "FootmanWhat");
    assert_eq!(
        what.file_path(&what.files[0]),
        "Sound\\Units\\Footman\\FootmanWhat1.wav"
    );
    assert!(
        units.ack(&ack, "hfoo", SoundEvent::Pissed).is_none(),
        "表里没有的事件"
    );
    assert!(
        units.ack(&ack, "osp1", SoundEvent::What).is_none(),
        "没有声音集"
    );
    assert!(
        units.ack(&ack, "zfrm", SoundEvent::What).is_none(),
        "声音集在 ack 表里没有行（语料里的建筑/装饰物）"
    );
    assert!(
        units.ack(&ack, "nope", SoundEvent::What).is_none(),
        "单位不在表里"
    );
}

#[test]
fn attack_resolves_weapon_against_target_armor() {
    let units = unit_table(rows![["hfoo", "Footman", "MetalMediumSlice", "_", "Metal"]]);
    let combat = sound_table(&[
        (
            "MetalMediumSliceMetal",
            "Combat\\MetalMediumSliceMetal1.wav",
        ),
        (
            "MetalMediumSliceFlesh",
            "Combat\\MetalMediumSliceFlesh1.wav",
        ),
    ]);

    let vs_metal = units
        .attack(&combat, "hfoo", WeaponSlot::Primary, ArmorMaterial::Metal)
        .expect("金属打金属该有音");
    assert_eq!(vs_metal.name, "MetalMediumSliceMetal");
    assert!(
        units
            .attack(&combat, "hfoo", WeaponSlot::Primary, ArmorMaterial::Stone)
            .is_none(),
        "表里没有的组合返回 None，不猜兜底"
    );
    assert!(
        units
            .attack(&combat, "hfoo", WeaponSlot::Secondary, ArmorMaterial::Metal)
            .is_none(),
        "weap2 是空槽"
    );
    assert_eq!(
        units.combat_gaps(&combat),
        vec![
            "MetalMediumSliceEthereal".to_string(),
            "MetalMediumSliceStone".to_string(),
            "MetalMediumSliceWood".to_string(),
        ],
        "缺口按名升序列出（诊断用，上界口径）"
    );
}
