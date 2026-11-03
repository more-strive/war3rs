use super::*;
use crate::MetaData;
use w3formats::{
    slk::{Cell, Slk},
    w3o::ChangedField,
};

fn fixture() -> GameData {
    let mut meta = MetaData::default();
    let mut row = BTreeMap::new();
    for (field, value) in [
        (*b"uhpm", 420.0),
        (*b"umvs", 270.0),
        (*b"udef", 2.0),
        (*b"ua1b", 12.0),
        (*b"ua1d", 1.0),
        (*b"ua1s", 2.0),
    ] {
        let name = String::from_utf8(field.to_vec()).unwrap();
        row.insert(name.clone(), Cell::Num(value.to_string()));
        meta.rows.insert(
            field,
            crate::MetaRow {
                slk: "UnitData".into(),
                field: name,
                repeat: 0,
                ty: "real".into(),
            },
        );
    }
    GameData {
        archives: vec![],
        names: vec![],
        slk_cache: BTreeMap::<&'static str, Slk>::new(),
        keyed_cache: BTreeMap::from([("UnitData", BTreeMap::from([("hfoo".into(), row)]))]),
        meta_cache: BTreeMap::from([(ObjKind::Units, meta)]),
        funcs_cache: None,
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
fn base_original_override_and_custom_inheritance_are_separate() {
    let mut game = fixture();
    assert_eq!(
        game.unit_catalog(None).unwrap().units[b"hfoo"].max_life,
        420.0
    );
    let table = ObjectTable {
        format_version: 2,
        kind: ObjKind::Units,
        original: vec![modify(*b"hfoo", [0; 4], *b"uhpm", FieldValue::Int(750))],
        custom: vec![modify(
            *b"hfoo",
            *b"H001",
            *b"umvs",
            FieldValue::Real(310.0),
        )],
    };
    let catalog = game.unit_catalog(Some(&table)).unwrap();
    assert!(catalog.orphans.is_empty());
    assert_eq!(catalog.units[b"hfoo"].max_life, 750.0);
    let custom = catalog.units[b"H001"];
    assert_eq!(
        (custom.max_life, custom.move_speed, custom.armor),
        (420.0, 310.0, 2.0)
    );
    assert_eq!(custom.damage_range(), (13.0, 14.0));
    assert_eq!(
        game.unit_catalog(None).unwrap().units[b"hfoo"].max_life,
        420.0,
        "缓存基值不得被地图修改污染"
    );
}

#[test]
fn orphan_fields_survive_and_wrong_table_is_rejected() {
    let mut game = fixture();
    let mut table = ObjectTable {
        format_version: 2,
        kind: ObjKind::Units,
        original: vec![modify(*b"xxxx", [0; 4], *b"uhpm", FieldValue::Int(100))],
        custom: vec![],
    };
    let catalog = game.unit_catalog(Some(&table)).unwrap();
    assert_eq!(catalog.orphans, [*b"xxxx"]);
    assert_eq!(catalog.units[b"xxxx"].max_life, 100.0);
    assert_eq!(catalog.units[b"xxxx"].move_speed, 0.0);
    table.kind = ObjKind::Abilities;
    assert!(matches!(
        game.unit_catalog(Some(&table)),
        Err(ObjDataError::NotUnits(ObjKind::Abilities))
    ));
}

#[test]
fn invalid_numeric_values_do_not_poison_runtime_definitions() {
    let mut game = fixture();
    let table = ObjectTable {
        format_version: 2,
        kind: ObjKind::Units,
        original: vec![
            modify(*b"hfoo", [0; 4], *b"uhpm", FieldValue::Real(f32::NAN)),
            modify(*b"xxxx", [0; 4], *b"umvs", FieldValue::Int(-10)),
            modify(*b"yyyy", [0; 4], *b"udef", FieldValue::Real(-5.0)),
        ],
        custom: vec![],
    };
    let catalog = game.unit_catalog(Some(&table)).unwrap();
    assert_eq!(catalog.units[b"hfoo"].max_life, 420.0);
    assert_eq!(catalog.units[b"xxxx"].move_speed, 0.0);
    assert_eq!(catalog.units[b"yyyy"].armor, -5.0, "负护甲是合法数值");
}
