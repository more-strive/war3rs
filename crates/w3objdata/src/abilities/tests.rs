//! 技能消费面合成锁：基值装配 + w3a 标准段覆盖/自定义继承 + 等级门控 +
//! 词表/buffList 解析 + 拒收路径。真语料锚在 tests/ability_data.rs。

use super::*;
use crate::{GameData, MetaData};
use w3formats::{
    slk::{Cell, Slk},
    w3o::{ChangedField, ObjKind, ObjectModification, ObjectTable},
};

type Row = BTreeMap<String, Cell>;

fn add_scalar(meta: &mut MetaData, row: &mut Row, fcc: &[u8; 4], col: &str, ty: &str, cell: Cell) {
    row.insert(col.into(), cell);
    meta.rows.insert(
        *fcc,
        crate::MetaRow {
            slk: "AbilityData".into(),
            field: col.into(),
            repeat: 0,
            ty: ty.into(),
        },
    );
}

fn add_level(
    meta: &mut MetaData,
    row: &mut Row,
    fcc: &[u8; 4],
    field: &str,
    ty: &str,
    vals: [&str; 4],
) {
    for (i, v) in vals.iter().enumerate() {
        let cell = if ty == "targetList" || ty == "buffList" {
            Cell::Str((*v).into())
        } else {
            Cell::Num((*v).into())
        };
        row.insert(format!("{field}{}", i + 1), cell);
    }
    meta.rows.insert(
        *fcc,
        crate::MetaRow {
            slk: "AbilityData".into(),
            field: field.into(),
            repeat: 4,
            ty: ty.into(),
        },
    );
}

/// 合成底表：一个三级英雄技能（AHtb 风暴之锤的形状——Dur5/HeroDur3 双轨）
fn fixture() -> GameData {
    let mut meta = MetaData::default();
    let mut row = Row::new();
    add_scalar(
        &mut meta,
        &mut row,
        b"alev",
        "levels",
        "int",
        Cell::Num("3".into()),
    );
    add_scalar(
        &mut meta,
        &mut row,
        b"aher",
        "hero",
        "bool",
        Cell::Num("1".into()),
    );
    add_scalar(
        &mut meta,
        &mut row,
        b"aite",
        "item",
        "bool",
        Cell::Num("0".into()),
    );
    add_scalar(
        &mut meta,
        &mut row,
        b"arlv",
        "reqLevel",
        "int",
        Cell::Num("1".into()),
    );
    add_level(
        &mut meta,
        &mut row,
        b"acdn",
        "Cool",
        "unreal",
        ["9", "9", "9", "9"],
    );
    add_level(
        &mut meta,
        &mut row,
        b"amcs",
        "Cost",
        "int",
        ["75", "75", "75", "75"],
    );
    add_level(
        &mut meta,
        &mut row,
        b"adur",
        "Dur",
        "unreal",
        ["5", "5", "5", "5"],
    );
    add_level(
        &mut meta,
        &mut row,
        b"ahdu",
        "HeroDur",
        "unreal",
        ["3", "3", "3", "3"],
    );
    add_level(
        &mut meta,
        &mut row,
        b"aare",
        "Area",
        "unreal",
        ["-", "-", "-", "-"],
    );
    add_level(
        &mut meta,
        &mut row,
        b"aran",
        "Rng",
        "unreal",
        ["600", "600", "600", "600"],
    );
    let targs = ["air,ground,enemy,organic"; 4];
    add_level(&mut meta, &mut row, b"atar", "targs", "targetList", targs);
    add_level(
        &mut meta,
        &mut row,
        b"abuf",
        "BuffID",
        "buffList",
        ["BPSE"; 4],
    );
    GameData {
        archives: vec![],
        names: vec![],
        slk_cache: BTreeMap::<&'static str, Slk>::new(),
        keyed_cache: BTreeMap::from([("AbilityData", BTreeMap::from([("AH00".into(), row)]))]),
        meta_cache: BTreeMap::from([(ObjKind::Abilities, meta)]),
        funcs_cache: None,
        base_fill_cache: std::collections::BTreeMap::new(),
    }
}

fn change(
    parent: [u8; 4],
    id: [u8; 4],
    field: [u8; 4],
    level: i32,
    value: FieldValue,
) -> ObjectModification {
    ObjectModification {
        original: parent,
        new: id,
        fields: vec![ChangedField {
            field,
            value,
            level,
            which: 0,
            trailing: id,
        }],
    }
}

#[test]
fn base_values_and_level_gating() {
    let mut game = fixture();
    let catalog = game.ability_catalog(None).unwrap();
    let a = &catalog.abilities[b"AH00"];
    assert_eq!(
        (a.levels, a.is_hero, a.is_item, a.req_level),
        (3, true, false, 1)
    );
    assert_eq!(a.cooldown(1), Some(9.0));
    assert_eq!(a.cooldown(3), Some(9.0));
    assert_eq!(
        a.cooldown(4),
        None,
        "levels=3 外的门控——即使 SLK 模板带 Cool4"
    );
    assert_eq!(a.mana_cost(2), Some(75.0));
    // Dur/HeroDur 双轨（风暴之锤 5s/3s 形状）
    assert_eq!(a.buff_duration(1, false), Some(5.0));
    assert_eq!(a.buff_duration(1, true), Some(3.0));
    // Area 全线 "-" → None（非 0 伪装）
    assert_eq!(a.area(1), None);
    assert_eq!(a.cast_range(1), Some(600.0));
    // 目标语表与 buff 表
    let t = a.targets(2);
    assert!(
        t.has(TARGET_AIR) && t.has(TARGET_GROUND) && t.has(TARGET_ENEMY) && t.has(TARGET_ORGANIC)
    );
    assert!(!t.has(TARGET_HERO) && !t.has(TARGET_STRUCTURE));
    assert_eq!(a.buff_ids(1).len(), 1);
    assert_eq!(a.buff_ids(1)[0], *b"BPSE");
    assert!(a.buff_ids(4).is_empty(), "levels 外 buff 表空");
}

#[test]
fn override_custom_inheritance_and_orphan() {
    let mut game = fixture();
    let table = ObjectTable {
        format_version: 2,
        kind: ObjKind::Abilities,
        // 标准段：2 级冷却改 12（分级覆盖走 w3a level 字段）
        original: vec![change(
            *b"AH00",
            [0; 4],
            *b"acdn",
            2,
            FieldValue::Unreal(12.0),
        )],
        // 自定义段：新技能继承父本全部 + 降为 1 级（单对象多字段——
        // 真实 w3a 形状；两个同 id 修改表项会整体互覆）
        custom: vec![ObjectModification {
            original: *b"AH00",
            new: *b"A001",
            fields: vec![
                ChangedField {
                    field: *b"alev",
                    value: FieldValue::Int(1),
                    level: 0,
                    which: 0,
                    trailing: *b"A001",
                },
                ChangedField {
                    field: *b"amcs",
                    value: FieldValue::Int(90),
                    level: 1,
                    which: 0,
                    trailing: *b"A001",
                },
            ],
        }],
    };
    let catalog = game.ability_catalog(Some(&table)).unwrap();
    let base = &catalog.abilities[b"AH00"];
    assert_eq!(base.cooldown(2), Some(12.0));
    assert_eq!(base.cooldown(1), Some(9.0), "未覆盖级不动");
    let custom = &catalog.abilities[b"A001"];
    assert_eq!(custom.levels, 1);
    assert_eq!(custom.cooldown(1), Some(9.0), "继承父本基值");
    assert_eq!(custom.mana_cost(1), Some(90.0));
    assert_eq!(custom.cooldown(2), None, "levels=1 门控立即生效");
    assert_eq!(
        game.ability_catalog(None).unwrap().abilities[b"AH00"].cooldown(2),
        Some(9.0),
        "缓存基值不得被地图修改污染"
    );
    // 孤儿：底表无行 → 记录且字段照写（保护图自定义技能）
    let orphan_table = ObjectTable {
        format_version: 2,
        kind: ObjKind::Abilities,
        original: vec![change(
            *b"zzzz",
            [0; 4],
            *b"acdn",
            1,
            FieldValue::Unreal(1.0),
        )],
        custom: vec![],
    };
    let cat = game.ability_catalog(Some(&orphan_table)).unwrap();
    assert_eq!(cat.orphans, [*b"zzzz"]);
    assert_eq!(cat.abilities[b"zzzz"].cooldowns[0], Some(1.0));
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
        game.ability_catalog(Some(&table)),
        Err(crate::ObjDataError::NotAbilities(ObjKind::Units))
    ));
    table.kind = ObjKind::Abilities;
    assert!(game.ability_catalog(Some(&table)).is_ok());
}

#[test]
fn targets_and_buff_list_parsing() {
    let t = Targets::from_slk("Air, ground ,enemy,organic");
    assert!(t.has(TARGET_AIR) && t.has(TARGET_GROUND));
    assert!(Targets::from_slk("-").is_empty());
    assert!(
        Targets::from_slk("unknowntoken").is_empty(),
        "未知 token 忽略"
    );
    // buffList：逗号表/空标记/非 4 字节 token
    assert_eq!(parse_buff_list("BHbd,BHbz"), [*b"BHbd", *b"BHbz"]);
    assert!(parse_buff_list("-").is_empty());
    assert!(parse_buff_list("_, ").is_empty());
    assert!(parse_buff_list("ABCDE").is_empty(), "非 4CC 忽略");
    // set 路径的字符串容错（地图修改表可能存成 unreal/str）
    let mut a = AbilityData {
        levels: 4,
        ..Default::default()
    };
    a.set(*b"acdn", 3, &FieldValue::Str("7.5".into()));
    assert_eq!(a.cooldown(3), Some(7.5));
    a.set(*b"alev", 0, &FieldValue::Int(9));
    assert_eq!(a.levels, 9, "levels 原值保真，分级槽仍按 4 级存储");
    a.set(*b"acdn", 9, &FieldValue::Unreal(1.0));
    assert_eq!(a.cooldown(4), None, "级 9 越界忽略");
    // aord（施法命令串，3.11b）：字符串覆盖入 order；空标记清空
    a.set(*b"aord", 0, &FieldValue::Str("thunderbolt".into()));
    assert_eq!(a.order.as_deref(), Some("thunderbolt"));
    a.set(*b"aord", 0, &FieldValue::Str("-".into()));
    assert_eq!(a.order, None, "空标记清空（None 非空串）");
}

/// 暴击族指纹门（数据半边）：纯被动面板 × DataA 概率域 × DataB 乘数域；
/// 任一「主动面」字段在场即否（order/cast_point/mana/Dur/buff）
#[test]
fn crit_family_fingerprint_gate() {
    let crit = AbilityData {
        levels: 4,
        move_factors: [Some(0.2), Some(0.25), Some(0.3), Some(0.35)],
        attack_factors: [Some(2.0), Some(4.0), Some(6.0), Some(8.0)],
        ..Default::default()
    };
    assert!(crit.is_crit_family());
    assert_eq!(crit.crit(1), Some((0.2, 2.0)));
    assert_eq!(crit.crit(4), Some((0.35, 8.0)));
    assert_eq!(crit.crit(5), None, "级越界");
    // 概率域外（DataA≥1 = 非概率语义，如 AHbz 冰雹伤害）
    let not_prob = AbilityData {
        levels: 1,
        move_factors: [Some(50.0), None, None, None],
        attack_factors: [Some(2.0), None, None, None],
        ..Default::default()
    };
    assert!(!not_prob.is_crit_family());
    // 乘数域外（DataB≤1 = 减速族保留系数语义）
    let slow_like = AbilityData {
        levels: 1,
        move_factors: [Some(0.6), None, None, None],
        attack_factors: [Some(0.25), None, None, None],
        ..Default::default()
    };
    assert!(!slow_like.is_crit_family());
    // 主动面任一在场即否：order（可施放）/ 耗魔 / 前摇 / buff / 时长
    let castable = AbilityData {
        order: Some("crit".into()),
        ..crit.clone()
    };
    assert!(!castable.is_crit_family());
    let costly = AbilityData {
        mana_costs: [Some(5.0), None, None, None],
        ..crit.clone()
    };
    assert!(!costly.is_crit_family());
    // 带 buff 不否决（语料锚：A0BF 挂 B01C 标记 buff——飘字/脚本钩子）
    let with_buff = AbilityData {
        buff_ids: [vec![*b"B01C"], vec![], vec![], vec![]],
        ..crit.clone()
    };
    assert!(with_buff.is_crit_family());
    let with_dur = AbilityData {
        durations: [Some(12.0), None, None, None],
        ..crit.clone()
    };
    assert!(!with_dur.is_crit_family());
}

/// Aspb 容器面提取（279 刀）：code==Aspb 族的 DataA1 **字符串**逗号列表
/// 入 catalog.spellbooks；Aasl 壳的数值 DataA1（-0.15 保留系数——同列
/// 不同域）与 Aspb 族的数值 DataA1（坏数据防御）不入
#[test]
fn spellbook_collect_gates_on_code_family() {
    let mut gd = fixture();
    let rows = gd.keyed_cache.get_mut("AbilityData").expect("fixture 表");
    rows.insert(
        "Aspb".into(),
        BTreeMap::from([
            ("code".to_string(), Cell::Str("Aspb".into())),
            ("DataA1".to_string(), Cell::Str("AEer,Adis,Aroa".into())),
        ]),
    );
    rows.insert(
        "A2SJ".into(),
        BTreeMap::from([
            ("code".to_string(), Cell::Str("Aasl".into())),
            ("DataA1".to_string(), Cell::Num("-0.15".into())),
        ]),
    );
    rows.insert(
        "Bnum".into(),
        BTreeMap::from([
            ("code".to_string(), Cell::Str("Aspb".into())),
            ("DataA1".to_string(), Cell::Num("1".into())),
        ]),
    );
    let cat = gd.ability_catalog(None).expect("catalog");
    let sb = &cat.spellbooks;
    assert_eq!(sb.len(), 1, "恰一行入表");
    assert_eq!(
        sb.get(b"Aspb").expect("基表容器行"),
        &vec![*b"AEer", *b"Adis", *b"Aroa"],
        "基表实证列表（逗号拆分）"
    );
    assert!(!sb.contains_key(b"A2SJ"), "Aasl 壳数值 DataA1 不入（族门）");
    assert!(!sb.contains_key(b"Bnum"), "Aspb 族数值 DataA1 防御跳过");
}
