use super::*;
use crate::MetaData;
use w3formats::{
    slk::{Cell, Slk},
    w3o::ChangedField,
};

fn fixture() -> GameData {
    let mut meta = MetaData::default();
    let mut row = BTreeMap::new();
    // 数值字段：4CC 即列名（自证回路），ty 按真实元数据口径
    for (field, value, ty) in [
        (*b"uhpm", 420.0, "real"),
        (*b"umvs", 270.0, "real"),
        (*b"udef", 2.0, "real"),
        (*b"ua1b", 12.0, "int"),
        (*b"ua1d", 1.0, "int"),
        (*b"ua1s", 2.0, "int"),
        (*b"ua2b", 66.0, "int"),
        (*b"ua2d", 1.0, "int"),
        (*b"ua2s", 17.0, "int"),
        (*b"ua2r", 450.0, "int"),
        (*b"ua2c", 2.5, "unreal"),
        (*b"udp2", 0.5, "unreal"),
        (*b"ubs2", 0.5, "unreal"),
        (*b"ucol", 31.0, "unreal"),
    ] {
        let name = String::from_utf8(field.to_vec()).unwrap();
        row.insert(name.clone(), Cell::Num(value.to_string()));
        meta.rows.insert(
            field,
            crate::MetaRow {
                slk: "UnitData".into(),
                field: name,
                repeat: 0,
                ty: ty.into(),
            },
        );
    }
    // 字符串/位字段：元数据 type 非数值 → resolve_base 走 Str 路径
    for (field, value, ty) in [
        (*b"uaen", Cell::Num("2".to_string()), "attackBits"),
        (*b"ua2w", Cell::Str("msplash".into()), "weaponType"),
        (*b"ua2t", Cell::Str("magic".into()), "attackType"),
    ] {
        let name = String::from_utf8(field.to_vec()).unwrap();
        row.insert(name.clone(), value);
        meta.rows.insert(
            field,
            crate::MetaRow {
                slk: "UnitData".into(),
                field: name,
                repeat: 0,
                ty: ty.into(),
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

/// attack-2 档 + 启用位 + 碰撞尺寸：SLK 基值回路、ua2z 弹道速度同键别名、
/// w3u 对攻击二字段的覆盖
#[test]
fn attack2_profile_collision_and_projectile_alias() {
    let mut game = fixture();
    let catalog = game.unit_catalog(None).unwrap();
    let hfoo = catalog.units[b"hfoo"];
    assert_eq!(hfoo.attacks_enabled, 2, "uaen（attackBits→Str 路径）");
    assert_eq!(hfoo.collision_size, 31.0);
    let a2 = hfoo.attack2;
    assert_eq!(a2.damage_range(), (67.0, 83.0));
    assert_eq!(
        (a2.damage_base, a2.damage_dice, a2.damage_sides),
        (66.0, 1.0, 17.0)
    );
    assert_eq!(
        (a2.range, a2.interval, a2.attack_point, a2.backswing),
        (450.0, 2.5, 0.5, 0.5)
    );
    assert!(a2.is_ranged, "weapTp2=msplash → 远程");
    assert_eq!(a2.attack_type, AttackKind::Magic);
    assert_eq!(hfoo.projectile_speed, None, "段表缺席 → 未设");

    // ua2z 与 ua1z 同键别名：两 4CC 写的都是单位级单值。
    // 同一对象的多字段在同一条修改里（w3o 真实形态——两条同 id 修改会
    // 因 apply 从 base 重取而后插覆盖前插，本测试不构造该非法形态）
    let alias = ObjectTable {
        format_version: 2,
        kind: ObjKind::Units,
        original: vec![ObjectModification {
            original: *b"hfoo",
            new: [0; 4],
            fields: vec![
                ChangedField {
                    field: *b"ua2z",
                    value: FieldValue::Int(1100),
                    level: 0,
                    which: 0,
                    trailing: [0; 4],
                },
                ChangedField {
                    field: *b"udp2",
                    value: FieldValue::Unreal(0.4),
                    level: 0,
                    which: 0,
                    trailing: [0; 4],
                },
            ],
        }],
        custom: vec![],
    };
    let catalog = game.unit_catalog(Some(&alias)).unwrap();
    let hfoo = catalog.units[b"hfoo"];
    assert_eq!(hfoo.projectile_speed, Some(1100.0), "ua2z → 单位级弹道速度");
    assert_eq!(hfoo.attack2.attack_point, 0.4, "w3u 覆盖攻击二出手前置");
    assert_eq!(hfoo.attack2.interval, 2.5, "未覆盖字段保基值");
}

/// 骰子退化（sides<1 → 定点）与近战 token 判定
#[test]
fn dice_range_degenerate_and_melee_tokens() {
    assert_eq!(super::dice_range(5.0, 0.0, 0.0), (5.0, 5.0));
    assert_eq!(super::dice_range(5.0, 2.0, 0.5), (5.0, 5.0));
    assert_eq!(super::dice_range(5.0, 2.0, 4.0), (7.0, 13.0));
    for melee in ["normal", "_", "-", ""] {
        assert!(super::is_melee_token(melee));
    }
    assert!(!super::is_melee_token("msplash"));
    assert!(!super::is_melee_token("missile"));
}

/// 英雄位双档判据：`sort2` 缺席时降级到 `Primary`（SLK 优化图）；
/// 主档在场时**绝不被 Primary 干扰**（原版口径零变化，Nman 是反例）；
/// 护甲 `defType=="hero"` 不是英雄位判据（语义是护甲类型）
#[test]
fn hero_flag_uses_primary_fallback_only_when_sort2_is_absent() {
    fn with_balance(pairs: &[(&str, &str)]) -> GameData {
        let mut g = fixture();
        let row = pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), Cell::Str((*v).to_string())))
            .collect();
        g.keyed_cache
            .insert("UnitBalance", BTreeMap::from([("hfoo".to_string(), row)]));
        g
    }

    // 降级档：无 sort2、Primary 有值 → 英雄（DotA 6.83d 图内口径）
    let mut g = with_balance(&[("Primary", "AGI"), ("defType", "hero")]);
    assert!(g.unit_catalog(None).unwrap().units[b"hfoo"].is_hero);

    // 降级档：无 sort2、Primary 空、护甲是 hero → **不是**英雄
    // （护甲类型与单位类别是两回事：图内 356 行 hero 护甲里混着非英雄）
    let mut g = with_balance(&[("Primary", ""), ("defType", "hero")]);
    assert!(!g.unit_catalog(None).unwrap().units[b"hfoo"].is_hero);

    // 主档：sort2=uher 命中，无需 Primary
    let mut g = with_balance(&[("sort2", "uher")]);
    assert!(g.unit_catalog(None).unwrap().units[b"hfoo"].is_hero);

    // 主档在场时 Primary 不得翻盘（原版 Nman：Primary 有值、sort2 非 uher/vher）
    let mut g = with_balance(&[("sort2", "u"), ("Primary", "STR")]);
    assert!(!g.unit_catalog(None).unwrap().units[b"hfoo"].is_hero);

    // 表缺席（合成夹具）容错：无数据即无英雄位
    assert!(!fixture().unit_catalog(None).unwrap().units[b"hfoo"].is_hero);
}

/// 回复三键（uhpr/umpr/uhrt，3.5 余量刀）：数值钳非负、token 值域、
/// 未知 token 归 Always（与缺列缺行同语义）；night/blight 门系数恒开
#[test]
fn regen_trio_parse() {
    let mut d = UnitData::default();
    d.set(*b"uhpr", &FieldValue::Real(0.25));
    d.set(*b"umpr", &FieldValue::Unreal(0.01));
    assert_eq!((d.hp_regen, d.mana_regen), (0.25, 0.01));
    d.set(*b"uhpr", &FieldValue::Real(-1.0));
    assert_eq!(d.hp_regen, 0.0, "负值钳 0");

    for (token, want) in [
        ("always", RegenType::Always),
        ("none", RegenType::None),
        ("night", RegenType::Night),
        ("blight", RegenType::Blight),
        ("unknown", RegenType::Always),
    ] {
        d.set(*b"uhrt", &FieldValue::Str(token.into()));
        assert_eq!(d.regen_type, want, "token {token}");
    }
    assert_eq!(RegenType::None.hp_factor(), 0.0);
    assert_eq!(
        RegenType::Night.hp_factor(),
        1.0,
        "night/blight 时段门未接线——恒开（假设档）"
    );
}
