//! E-0308 Q1/Q3/Q4/Q5 英雄初始状态装配验收（真实语料机械读值；零新 REA）。
//!
//! 覆盖：
//! 1. 对象库 `UnitBalance`/`UnitAbilities`/`AbilityData` 真实档 → `HeroSetupTable`
//!    全英雄行覆盖、字段取用对照；
//! 2. DotA 酒馆购买英雄经产品 `execute_purchase` 后落世界 `HeroState` 为对象
//!    数据真值，且 `world_state().selected_unit_attrs` 投影同步反映。

#![allow(dead_code)]

mod common;
#[path = "dota_lane/mod.rs"]
mod dota_lane;
#[path = "dota_purchase/mod.rs"]
mod purchase;
#[path = "../src/bin/game_client/script_bootstrap.rs"]
mod script_bootstrap;

use std::path::Path;

use dota_lane::{skip_or_fail, CORPUS};
use purchase::harness::{
    lane_or_skip, register_sell_table, run_purchase, set_player_state, summary_sellunits,
    LOCAL_SLOT, PLAYER_STATE_GOLD, PLAYER_STATE_LUMBER, PRICE_GOLD, PRICE_LUMBER,
};
use war3::objability::{load_ability_profile, AbilityObjDb};
use war3::objdb::{EffectChain, FieldValue, UnitObjDb};
use war3::objtxt::TxtObjectTable;
use war3::script_runtime::tick_exec::{PurchaseOutcome, PurchaseRequest};
use war3::world_runtime::hero::setup::{
    build_hero_setup_table, split_hero_abil_list, HeroSetupTable,
};
use war3::world_runtime::hero::PrimaryAttr;

const fn cc(s: &[u8; 4]) -> u32 {
    u32::from_le_bytes(*s)
}

fn load_real_sources(map: &Path) -> (UnitObjDb, AbilityObjDb, TxtObjectTable) {
    let mut chain = EffectChain::open(Path::new(CORPUS)).expect("打开安装生效链");
    let unit_db = UnitObjDb::load_effective(&mut chain, Some(map)).expect("装载单位对象库");
    let ability_db = AbilityObjDb::load_effective(&mut chain, Some(map)).expect("装载能力对象库");
    let (profile, _) = load_ability_profile(Path::new(CORPUS), map.to_str().expect("路径 UTF-8"));
    (unit_db, ability_db, profile)
}

fn build_real_table(map: &Path) -> (HeroSetupTable, UnitObjDb, AbilityObjDb) {
    let (unit_db, ability_db, profile) = load_real_sources(map);
    let table = build_hero_setup_table(&unit_db, &ability_db, &profile);
    (table, unit_db, ability_db)
}

fn str_value(v: &FieldValue) -> String {
    match v {
        FieldValue::Str(b) => String::from_utf8_lossy(b).into_owned(),
        FieldValue::Int(i) => i.to_string(),
        FieldValue::Real(r) => r.to_string(),
        FieldValue::Unset => String::new(),
    }
}

fn int_value(v: &FieldValue) -> i32 {
    match v {
        FieldValue::Int(i) => *i,
        FieldValue::Real(r) => *r as i32,
        FieldValue::Str(b) => std::str::from_utf8(b)
            .ok()
            .and_then(|s| s.trim().parse().ok())
            .unwrap_or(0),
        FieldValue::Unset => 0,
    }
}

fn f32_value(v: &FieldValue) -> f32 {
    match v {
        FieldValue::Int(i) => *i as f32,
        FieldValue::Real(r) => *r,
        FieldValue::Str(b) => std::str::from_utf8(b)
            .ok()
            .and_then(|s| s.trim().parse().ok())
            .unwrap_or(0.0),
        FieldValue::Unset => 0.0,
    }
}

#[test]
fn hero_setup_table_covers_effective_hero_rows_and_fields() {
    let map = dota_lane::dota_path();
    if let Some(missing) = dota_lane::missing_corpus(Path::new(CORPUS), &map) {
        skip_or_fail(missing);
        return;
    }
    let (table, unit_db, ability_db) = build_real_table(&map);
    let expected: Vec<[u8; 4]> = unit_db
        .band("UnitBalance")
        .expect("UnitBalance 带在档")
        .row_keys()
        .filter(|k| k.len() == 4)
        .map(|k| [k[0], k[1], k[2], k[3]])
        .filter(|k| war3::world_runtime::hero::is_hero_unit_id(u32::from_be_bytes(*k)))
        .collect();
    assert_eq!(
        table.len(),
        expected.len(),
        "英雄行与 UnitBalance A-Z 行全覆"
    );
    assert!(table.len() >= 89, "安装档 89 英雄行下界（E-0308 Q1）");
    let empty = TxtObjectTable::new();
    let mut with_slots = 0usize;
    for key in &expected {
        let id = u32::from_be_bytes(*key);
        let p = table.get(id).expect("每个英雄行都有档案");
        let raw_primary = unit_db
            .field_with_profile(key, cc(b"upra"), &empty)
            .ok()
            .map(|v| PrimaryAttr::from_slk_str(&str_value(&v)))
            .unwrap_or(PrimaryAttr::Str);
        assert_eq!(p.primary_attr, raw_primary, "upra id={id:08x}");
        assert_eq!(
            p.strength,
            int_value(
                &unit_db
                    .field_with_profile(key, cc(b"ustr"), &empty)
                    .unwrap()
            ),
            "ustr id={id:08x}"
        );
        assert_eq!(
            p.agility,
            int_value(
                &unit_db
                    .field_with_profile(key, cc(b"uagi"), &empty)
                    .unwrap()
            ),
            "uagi id={id:08x}"
        );
        assert_eq!(
            p.intellect,
            int_value(
                &unit_db
                    .field_with_profile(key, cc(b"uint"), &empty)
                    .unwrap()
            ),
            "uint id={id:08x}"
        );
        let raw_uhab = match unit_db.field_with_profile(key, cc(b"uhab"), &empty) {
            Ok(v) => str_value(&v),
            Err(_) => String::new(),
        };
        assert_eq!(
            split_hero_abil_list(&raw_uhab),
            p.ability_slots.map(|s| s.ability_id),
            "uhab 5 槽 id id={id:08x}"
        );
        for slot in p.ability_slots.iter().filter(|s| s.ability_id != 0) {
            with_slots += 1;
            let aid = slot.ability_id.to_be_bytes();
            let lv = int_value(
                &ability_db
                    .standard_field(&aid, cc(b"alev"))
                    .unwrap_or(FieldValue::Unset),
            );
            let req = int_value(
                &ability_db
                    .standard_field(&aid, cc(b"arlv"))
                    .unwrap_or(FieldValue::Unset),
            );
            let skip = int_value(
                &ability_db
                    .standard_field(&aid, cc(b"alsk"))
                    .unwrap_or(FieldValue::Unset),
            );
            assert_eq!(slot.max_level, lv.max(0) as u32, "levels id={id:08x}");
            assert_eq!(slot.req_level, req.max(0) as u32, "reqLevel id={id:08x}");
            assert_eq!(slot.level_skip, skip.max(0) as u32, "levelSkip id={id:08x}");
        }
    }
    assert!(with_slots > 0, "真实语料应解析出英雄技能槽");
}

#[test]
fn purchased_hero_state_and_hud_projection_carry_object_data() {
    let map = dota_lane::dota_path();
    let (table, unit_db, ability_db) = build_real_table(&map);
    assert!(!table.is_empty(), "真实英雄初始状态表非空");
    let mut lane = lane_or_skip();
    let seller = lane.tavern;
    let kind = summary_sellunits()[0];
    let expected = table
        .get(kind as u32)
        .cloned()
        .expect("售出英雄在初始状态表");
    lane.chain.install_hero_setup_table(table);
    register_sell_table(&mut lane, seller, &[kind]);
    set_player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_GOLD, 5_000);
    set_player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_LUMBER, 500);
    let mut request = PurchaseRequest::new(seller, kind, LOCAL_SLOT);
    request.prices.gold = PRICE_GOLD;
    request.prices.lumber = PRICE_LUMBER;
    request.buyer_resolved = Some(0);
    let (report, _) = run_purchase(&mut lane, &request);
    assert_eq!(report.outcome, PurchaseOutcome::Completed);

    let sold = report.sold;
    let entity = lane
        .chain
        .script_exec_mut()
        .expect("车道在场")
        .core
        .world_entity_of(sold)
        .expect("售出英雄落世界实体");
    let hero_state = {
        let core = &lane.chain.script_exec_mut().expect("车道在场").core;
        let rec = core.units().get(&sold).expect("售出英雄在单位表");
        rec.hero.clone().expect("售出英雄携带 HeroState")
    };
    // 对象数据真值对照（独立查询同份生效对象库）。
    let key = kind.to_be_bytes();
    let empty = TxtObjectTable::new();
    let raw = |fourcc: [u8; 4]| -> FieldValue {
        unit_db
            .field_with_profile(&key, cc(&fourcc), &empty)
            .unwrap_or(FieldValue::Unset)
    };
    assert_eq!(hero_state.primary_attr, expected.primary_attr);
    assert_eq!(hero_state.str_base_plus_bonus, expected.strength);
    assert_eq!(hero_state.agi_base_plus_bonus, expected.agility);
    assert_eq!(hero_state.int_base_plus_bonus, expected.intellect);
    assert_eq!(hero_state.str_base_plus_bonus, int_value(&raw(*b"ustr")));
    assert_eq!(hero_state.agi_base_plus_bonus, int_value(&raw(*b"uagi")));
    assert_eq!(hero_state.int_base_plus_bonus, int_value(&raw(*b"uint")));
    assert_eq!(hero_state.str_plus, f32_value(&raw(*b"ustp")));
    assert_eq!(hero_state.agi_plus, f32_value(&raw(*b"uagp")));
    assert_eq!(hero_state.int_plus, f32_value(&raw(*b"uinp")));
    assert_eq!(hero_state.ability_slots, expected.ability_slots);
    let max_sum: u64 = expected
        .ability_slots
        .iter()
        .map(|s| u64::from(s.max_level))
        .sum();
    assert_eq!(hero_state.skill_points, i32::from(max_sum > 0));
    assert_eq!(hero_state.abil_flags & 0x80, 0x80, "Setup 置 bit7");
    assert_eq!(hero_state.mana0, expected.mana0);
    assert_eq!(hero_state.food_used, expected.food_used);
    let first = expected
        .ability_slots
        .iter()
        .find(|s| s.ability_id != 0)
        .expect("DotA 售出英雄有技能定义");
    let aid = first.ability_id.to_be_bytes();
    assert_eq!(
        first.max_level,
        int_value(
            &ability_db
                .standard_field(&aid, cc(b"alev"))
                .unwrap_or(FieldValue::Unset)
        )
        .max(0) as u32
    );

    assert!(lane.chain.select_entity(entity), "选中售出英雄");
    let snapshot = lane.chain.world_state();
    let face = snapshot
        .selected_unit_attrs
        .get(&sold)
        .expect("选中态运行时投影在档")
        .hero
        .expect("选中英雄携带 hero 投影");
    assert_eq!(face.level, 1);
    assert_eq!(face.strength, hero_state.str_base_plus_bonus);
    assert_eq!(face.agility, hero_state.agi_base_plus_bonus);
    assert_eq!(face.intellect, hero_state.int_base_plus_bonus);
    assert_eq!(
        face.primary,
        war3::world_state::UnitPrimaryAttr::from(hero_state.primary_attr)
    );
}
