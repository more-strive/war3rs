//! E-0328 SELL to manual selection. This is an isolated, ungated order,
//! not a claim about starting gold, automatic selection or menu input.
#![cfg(feature = "render")]
#![allow(dead_code)]
mod common;
mod dota_lane;
#[path = "dota_purchase/mod.rs"]
mod purchase;
#[path = "../src/bin/game_client/script_bootstrap.rs"]
mod script_bootstrap;

use dota_lane::{boot_dota_lane_with, skip_or_fail, TERRAIN_BASE_FILES};
use purchase::harness::{summary_sellunits, tavern_n008};
use war3::game_hud::{data::world_data, selection::classify, selection_info::project_info};
use war3::game_session::LoadPolicy;
use war3::script_runtime::tick_exec::{PurchaseOutcome, SellUnitsAbility};
use war3::world_entry::PICK_RADIUS_PX;

#[test]
fn sold_hero_cursor_and_hud() {
    let mut lane = match boot_dota_lane_with(LoadPolicy {
        base_files: TERRAIN_BASE_FILES,
    }) {
        Ok(b) => b,
        Err(path) => return skip_or_fail(path),
    };
    let chain = &mut lane.chain;
    let seller = tavern_n008(chain);
    let table = summary_sellunits();
    let kind = table[0];
    let core = &mut chain.script_exec_mut().unwrap().core;
    let slot = core.map_host().local_slot.unwrap();
    let tavern = core.world_entity_of(seller).unwrap();
    core.register_sell_ability(SellUnitsAbility {
        owner: seller,
        sell_table: table,
    });
    let camera = chain.camera_state().unwrap().target_position();
    let report = chain.purchase_for_entity(tavern, kind).unwrap();
    assert_eq!(report.outcome, PurchaseOutcome::Completed);
    let state = chain.world_state();
    let hero = state
        .script_units
        .units
        .iter()
        .find(|u| u.handle == report.sold)
        .unwrap();
    let mut m = [0.; 16];
    m[0] = 1. / 256.;
    m[5] = 1. / 256.;
    m[12] = -hero.x / 256.;
    m[13] = -hero.y / 256.;
    m[15] = 1.;
    let pick = |chain: &war3::world_entry::WorldEntryChain| {
        chain.pick_script_unit_at([400., 300.], &m, [800., 600.], PICK_RADIUS_PX)
    };
    eprintln!("seller={tavern:?} hero={hero:?} initial={:?}", pick(chain));
    // Isolate the overlapping candidate using the existing selectable bit.
    chain
        .script_exec_mut()
        .unwrap()
        .core
        .set_unit_selectable(seller, false);
    let hit = pick(chain).unwrap();
    assert_eq!(hit, hero.entity);
    assert!(chain.select_entity(hit));
    let selected = chain.world_state();
    let data = world_data(&selected, chain.prelude().map(|p| &p.entities));
    assert_eq!(data.selection_ids(), [hero.entity]);
    let face = &data.selection[0];
    assert_eq!(face.unit.as_ref().unwrap().handle, report.sold);
    assert_eq!(face.obj_id, kind.to_be_bytes());
    let info = project_info(classify(&data), Some(face), Some(slot));
    eprintln!("info={info:?}");
    assert!(info.hero_class);
    assert_eq!(info.owner, Some(slot));
    assert_eq!(info.controlled, Some(true));
    let attrs = face.attrs.as_ref().unwrap().hero.expect("runtime hero");
    assert_eq!(info.hero, Some(attrs));
    assert_eq!(info.level, Some(attrs.level));
    assert_eq!(info.strength, Some(attrs.strength));
    assert_eq!(info.agility, Some(attrs.agility));
    assert_eq!(info.intellect, Some(attrs.intellect));
    assert_eq!(info.primary, Some(attrs.primary));
    chain.clear_selection();
    let cleared = chain.world_state();
    assert!(!cleared.selected_unit_attrs.contains_key(&report.sold));
    assert!(world_data(&cleared, None).selection.is_empty());
    assert_eq!(chain.camera_state().unwrap().target_position(), camera);
}
