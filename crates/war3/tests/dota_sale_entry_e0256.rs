#![allow(dead_code)]

mod common;
#[path = "dota_lane/mod.rs"]
mod dota_lane;
#[path = "dota_purchase/mod.rs"]
mod purchase;
#[path = "../src/bin/game_client/script_bootstrap.rs"]
mod script_bootstrap;

use purchase::harness::*;
use war3::script_runtime::tick_exec::{PurchaseRejection, PurchaseRequest};

/// E-0256 FUN_6f407f90。显式污染售表，确保拒绝不能被售表 miss 掩盖。
#[test]
fn reserved_orders_never_reach_the_sell_table() {
    let mut lane = lane_or_skip();
    let seller = lane.tavern;
    register_sell_table(&mut lane, seller, &[0, 1, 11, 0xd01c1]);
    let units = alive_unit_count(&mut lane);
    let gold = player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_GOLD);
    for (id, family, reason) in [
        (0, true, PurchaseRejection::FamilyGate),
        (1, true, PurchaseRejection::FamilyGate),
        (11, true, PurchaseRejection::FamilyGate),
        (0xd01c1, true, PurchaseRejection::FamilyGate),
        (12, false, PurchaseRejection::FamilyGate),
        (12, true, PurchaseRejection::SellTableMiss),
        (0xd01c0, true, PurchaseRejection::SellTableMiss),
        (0xd01c2, true, PurchaseRejection::SellTableMiss),
        (i32::MIN, true, PurchaseRejection::SellTableMiss),
    ] {
        let mut request = PurchaseRequest::new(seller, id, LOCAL_SLOT);
        request.family_gate_ok = family;
        request.prices.gold = PRICE_GOLD;
        for _ in 0..2 {
            let (report, journal) = run_purchase(&mut lane, &request);
            assert_eq!(report.slot, None);
            assert_rejected(&mut lane, &report, &journal, rejected(reason), units, gold);
        }
    }
}

/// E-0318 单位库存路径与物品路径区分。只看脚本调用站，不推断运行期可达性。
#[test]
fn dota_unit_stock_call_sites() {
    let script = match dota_lane::read_dota_script() {
        Ok(s) => s,
        Err(path) => return dota_lane::skip_or_fail(path),
    };
    let names = [
        "AddUnitToStock",
        "AddUnitToAllStock",
        "RemoveUnitFromStock",
        "RemoveUnitFromAllStock",
    ];
    let mut has_sale_handler = false;
    let mut counts = [0usize; 4];
    for (function, lines) in common::jass_corpus::jass_functions(&script) {
        for line in lines {
            for call in common::jass_corpus::call_site_names(&line) {
                has_sale_handler |= call == "GetSoldUnit";
                if let Some(index) = names.iter().position(|&name| call == name) {
                    counts[index] += 1;
                    eprintln!("STOCK {function} {line}");
                }
            }
        }
    }
    assert!(has_sale_handler, "expected the map sale handler");
    assert_eq!(counts, [16, 0, 7, 0]);
}

/// 只验开门当刻 n008，其他商店的动态库存不可当作该酒馆的初始库存。
#[test]
fn opening_tavern_has_no_script_stock_override() {
    let mut lane = lane_or_skip();
    let attrs = lane.chain.script_exec_mut().unwrap().core.unit_attrs();
    assert!(attrs.all_stock.is_empty());
    if let Some(tavern) = attrs.record(lane.tavern) {
        assert!(tavern.stock_units.is_empty());
    }
}
