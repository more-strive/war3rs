//! 物品名册合成锁：基值装配 + w3t 覆盖/继承 + class/uses 解析 + 拒收路径。
//! 真语料锚在 tests/item_data.rs。

use super::*;
use crate::MetaData;
use w3formats::{
    slk::{Cell, Slk},
    w3o::ChangedField,
};

type Row = BTreeMap<String, Cell>;

/// 合成底表：一件 Permanent 爪类物品（rat9 形状）+ 一件 Charged
fn fixture() -> GameData {
    let mut meta = MetaData::default();
    let add = |meta: &mut MetaData, fcc: [u8; 4], col: &str, ty: &str| {
        meta.rows.insert(
            fcc,
            crate::MetaRow {
                slk: "ItemData".into(),
                field: col.into(),
                repeat: 0,
                ty: ty.into(),
            },
        );
    };
    for (fcc, col, ty) in [
        (*b"ilev", "Level", "int"),
        (*b"igol", "goldcost", "int"),
        (*b"ilum", "lumbercost", "int"),
        (*b"iuse", "uses", "int"),
        (*b"isst", "stockStart", "int"),
        (*b"isto", "stockMax", "int"),
        (*b"istr", "stockRegen", "int"),
    ] {
        add(&mut meta, fcc, col, ty);
    }
    // 字符串/布尔族走 Str 路径（元数据 type 非数值）
    for (fcc, col, ty) in [
        (*b"icla", "class", "itemClass"),
        (*b"iabi", "abilList", "abilityList"),
        (*b"iusa", "usable", "bool"),
        (*b"iper", "perishable", "bool"),
        (*b"idro", "droppable", "bool"),
        (*b"isel", "sellable", "bool"),
        (*b"ipaw", "pawnable", "bool"),
        (*b"ipow", "powerup", "bool"),
        (*b"iprn", "pickRandom", "bool"),
    ] {
        add(&mut meta, fcc, col, ty);
    }
    let mut rat = Row::new();
    for (col, cell) in [
        ("Level", Cell::Num("3".into())),
        ("class", Cell::Str("Permanent".into())),
        ("goldcost", Cell::Num("300".into())),
        ("lumbercost", Cell::Num("0".into())),
        ("uses", Cell::Str("-".into())),
        ("abilList", Cell::Str("AIat".into())),
        ("stockStart", Cell::Num("0".into())),
        ("stockMax", Cell::Num("1".into())),
        ("stockRegen", Cell::Num("120".into())),
        ("usable", Cell::Num("0".into())),
        ("perishable", Cell::Num("0".into())),
        ("droppable", Cell::Num("1".into())),
        ("sellable", Cell::Num("1".into())),
        ("pawnable", Cell::Num("1".into())),
        ("powerup", Cell::Num("0".into())),
        ("pickRandom", Cell::Num("1".into())),
    ] {
        rat.insert(col.into(), cell);
    }
    let mut stn = Row::new();
    for (col, cell) in [
        ("Level", Cell::Num("4".into())),
        ("class", Cell::Str("Charged".into())),
        ("goldcost", Cell::Num("450".into())),
        ("lumbercost", Cell::Num("0".into())),
        ("uses", Cell::Num("1".into())),
        ("abilList", Cell::Str("AIm2,AIrn".into())),
        ("stockStart", Cell::Num("440".into())),
        ("stockMax", Cell::Num("1".into())),
        ("stockRegen", Cell::Num("120".into())),
        ("perishable", Cell::Num("1".into())),
        ("usable", Cell::Num("1".into())),
    ] {
        stn.insert(col.into(), cell);
    }
    GameData {
        archives: vec![],
        names: vec![],
        slk_cache: BTreeMap::<&'static str, Slk>::new(),
        keyed_cache: BTreeMap::from([(
            "ItemData",
            BTreeMap::from([("ratT".into(), rat), ("mnst".into(), stn)]),
        )]),
        meta_cache: BTreeMap::from([(ObjKind::Items, meta)]),
        funcs_cache: None,
        base_fill_cache: std::collections::BTreeMap::new(),
    }
}

fn modify(parent: [u8; 4], id: [u8; 4], field: [u8; 4], value: FieldValue) -> ObjectModification {
    ObjectModification {
        original: parent,
        new: id,
        fields: vec![ChangedField {
            field,
            value,
            level: 0,
            which: 0,
            trailing: id,
        }],
    }
}

#[test]
fn base_values_charged_vs_permanent() {
    let mut game = fixture();
    let catalog = game.item_catalog(None).unwrap();
    assert!(catalog.items.len() >= 2);
    let claw = &catalog.items[b"ratT"];
    assert_eq!((claw.level, claw.gold_cost, claw.lumber_cost), (3, 300, 0));
    assert_eq!(claw.class, ItemClass::Permanent);
    assert_eq!(claw.uses, None, "uses='-' 记 None");
    assert_eq!(claw.ability_ids, [*b"AIat"]);
    assert_eq!(
        (claw.stock_start, claw.stock_max, claw.stock_regen),
        (Some(0), Some(1), Some(120)),
        "isst/isto/istr 三件"
    );
    assert!(!claw.usable && !claw.perishable && claw.droppable && claw.sellable);
    assert!(claw.pick_random && !claw.powerup);
    assert_eq!(claw.name, None, "合成夹具无 ItemStrings——名字层缺席如实记");

    let stone = &catalog.items[b"mnst"];
    assert_eq!((stone.level, stone.class), (4, ItemClass::Charged));
    assert_eq!(stone.uses, Some(1));
    assert_eq!(stone.ability_ids, [*b"AIm2", *b"AIrn"], "逗号技能表");
    assert_eq!(
        (stone.stock_start, stone.stock_max, stone.stock_regen),
        (Some(440), Some(1), Some(120))
    );
    assert!(stone.perishable);
}

/// 库存三件的覆盖/继承 + w3t `unam` 名字覆盖（ItemStrings 只做底）
#[test]
fn stock_and_unam_override() {
    let mut game = fixture();
    let table = ObjectTable {
        format_version: 2,
        kind: ObjKind::Items,
        original: vec![modify(
            *b"ratT",
            [0; 4],
            *b"unam",
            FieldValue::Str("Custom Claw".into()),
        )],
        custom: vec![ObjectModification {
            original: *b"ratT",
            new: *b"I001",
            fields: vec![
                ChangedField {
                    field: *b"isto",
                    value: FieldValue::Int(5),
                    level: 0,
                    which: 0,
                    trailing: *b"I001",
                },
                ChangedField {
                    field: *b"isst",
                    value: FieldValue::Str("10".into()),
                    level: 0,
                    which: 0,
                    trailing: *b"I001",
                },
                ChangedField {
                    field: *b"unam",
                    value: FieldValue::Str("Even Better Claw".into()),
                    level: 0,
                    which: 0,
                    trailing: *b"I001",
                },
            ],
        }],
    };
    let catalog = game.item_catalog(Some(&table)).unwrap();
    assert_eq!(
        catalog.items[b"ratT"].name.as_deref(),
        Some("Custom Claw"),
        "标准段 unam 覆盖名字"
    );
    let custom = &catalog.items[b"I001"];
    assert_eq!(custom.stock_max, Some(5), "自定义段覆盖库存上限");
    assert_eq!(custom.stock_start, Some(10), "字符串数值同径");
    assert_eq!(custom.stock_regen, Some(120), "未覆盖字段继承父本");
    assert_eq!(custom.name.as_deref(), Some("Even Better Claw"));
}

/// 库存字段容错：'-' / 非数值 → None，负值钳 0
#[test]
fn stock_field_tolerance() {
    let mut d = ItemData::default();
    assert_eq!(
        (d.stock_start, d.stock_max, d.stock_regen),
        (None, None, None)
    );
    d.set(*b"isto", &FieldValue::Str("-".into()));
    assert_eq!(d.stock_max, None);
    d.set(*b"istr", &FieldValue::Str("60".into()));
    assert_eq!(d.stock_regen, Some(60));
    d.set(*b"isst", &FieldValue::Int(-3));
    assert_eq!(d.stock_start, Some(0), "负值钳 0");
    d.set(*b"isto", &FieldValue::Str("x".into()));
    assert_eq!(d.stock_max, None, "非数值归 None");
}

#[test]
fn override_custom_inheritance_and_orphan() {
    let mut game = fixture();
    let table = ObjectTable {
        format_version: 2,
        kind: ObjKind::Items,
        original: vec![modify(*b"ratT", [0; 4], *b"ilev", FieldValue::Int(5))],
        custom: vec![modify(
            *b"ratT",
            *b"I001",
            *b"icla",
            FieldValue::Str("Charged".into()),
        )],
    };
    let catalog = game.item_catalog(Some(&table)).unwrap();
    assert_eq!(catalog.items[b"ratT"].level, 5, "标准段覆盖");
    let custom = &catalog.items[b"I001"];
    assert_eq!(custom.level, 3, "继承父本基值");
    assert_eq!(custom.class, ItemClass::Charged, "自定义段改分类");
    assert_eq!(
        game.item_catalog(None).unwrap().items[b"ratT"].level,
        3,
        "缓存基值不得被地图修改污染"
    );
    let orphan_table = ObjectTable {
        format_version: 2,
        kind: ObjKind::Items,
        original: vec![modify(*b"zzzz", [0; 4], *b"igol", FieldValue::Int(1))],
        custom: vec![],
    };
    let cat = game.item_catalog(Some(&orphan_table)).unwrap();
    assert_eq!(cat.orphans, [*b"zzzz"]);
    assert_eq!(cat.items[b"zzzz"].gold_cost, 1, "孤儿字段照写");
}

#[test]
fn wrong_table_kind_rejected() {
    let mut game = fixture();
    let mut table = ObjectTable {
        format_version: 2,
        kind: ObjKind::Units,
        original: vec![],
        custom: vec![],
    };
    assert!(matches!(
        game.item_catalog(Some(&table)),
        Err(crate::ObjDataError::NotItems(ObjKind::Units))
    ));
    table.kind = ObjKind::Items;
    assert!(game.item_catalog(Some(&table)).is_ok());
}

#[test]
fn class_domain_and_ability_list_parsing() {
    // 7 值域全表实证 + 未知 token 归 Miscellaneous
    let all = [
        ("Permanent", ItemClass::Permanent),
        ("Charged", ItemClass::Charged),
        ("PowerUp", ItemClass::PowerUp),
        ("Artifact", ItemClass::Artifact),
        ("Purchasable", ItemClass::Purchasable),
        ("Campaign", ItemClass::Campaign),
        ("Miscellaneous", ItemClass::Miscellaneous),
    ];
    for (token, want) in all {
        assert_eq!(ItemClass::from_slk(token), want);
    }
    assert_eq!(ItemClass::from_slk("FutureClass"), ItemClass::Miscellaneous);
    assert_eq!(parse_ability_list("AIm2, AIrn"), [*b"AIm2", *b"AIrn"]);
    assert!(parse_ability_list("-").is_empty());
    assert!(parse_ability_list("ABCDE").is_empty(), "非 4CC 忽略");
    // uses 的字符串容错（地图修改表可能存成 str）
    let mut d = ItemData::default();
    d.set(*b"iuse", &FieldValue::Str("3".into()));
    assert_eq!(d.uses, Some(3));
    d.set(*b"iuse", &FieldValue::Str("x".into()));
    assert_eq!(d.uses, None, "非数值串归 None");
    d.set(*b"iuse", &FieldValue::Int(-1));
    assert_eq!(d.uses, Some(0), "负充能钳 0");
}
