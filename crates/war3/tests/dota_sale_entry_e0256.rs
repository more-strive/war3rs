#![allow(dead_code)]

mod common;
#[path = "dota_lane/mod.rs"]
mod dota_lane;
#[path = "dota_purchase/mod.rs"]
mod purchase;
#[path = "../src/bin/game_client/script_bootstrap.rs"]
mod script_bootstrap;

use purchase::harness::*;
use war3::jass::slot_kind;
use war3::script_runtime::stream_vm::NativeBridge;
use war3::script_runtime::tick_exec::{
    PurchaseOutcome, PurchaseRejection, PurchaseRequest, SellStock, SellStockDefaults,
};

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

fn stock_defaults() -> SellStockDefaults {
    SellStockDefaults {
        stock_max: 1.0,
        stock_regen: 6.0,
        stock_start: 15.0,
    }
}

/// E-0309 `SellItem_PostSale@0x6f3e80e0`：完成购买后扣减显式单位库存槽，
/// 未计时则 arm 补货时长，库存落到 0 置售罄位。开局酒馆没有脚本库存覆盖，
/// 所以这里用 `add_sell_stock_unit` 显式建槽，不伪造地图初始库存。
#[test]
fn post_sale_decrements_explicit_unit_stock_and_arms_restock() {
    let mut lane = lane_or_skip();
    let tavern = lane.tavern;
    let hero = summary_sellunits()[0];
    register_sell_table(&mut lane, tavern, &[hero]);
    let slot = {
        let exec = lane.chain.script_exec_mut().expect("车道在场");
        let slot = exec
            .core
            .add_sell_stock_unit(tavern, hero as u32, 1, 1, stock_defaults())
            .expect("售表面在册才上架");
        let s = &exec.core.sell_stock(tavern).expect("库存已建").shop.slots[slot];
        assert_eq!(s.item_id, hero as u32);
        assert!(same_f32(s.stock, 1.0));
        assert!(same_f32(s.stock_max, 1.0));
        assert!(!s.is_sold_out());
        assert!(!s.restock_armed);
        slot
    };
    set_player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_GOLD, 5_000);
    set_player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_LUMBER, 500);
    let mut request = PurchaseRequest::new(tavern, hero, LOCAL_SLOT);
    request.prices.gold = PRICE_GOLD;
    request.prices.lumber = PRICE_LUMBER;
    request.buyer_resolved = Some(0);
    let (report, _journal) = run_purchase(&mut lane, &request);
    assert_eq!(report.outcome, PurchaseOutcome::Completed);
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    let stock = exec.core.sell_stock(tavern).expect("库存仍在");
    let s = &stock.shop.slots[slot];
    assert!(same_f32(s.stock, 0.0), "PostSale soft_sub 1.0");
    assert!(s.is_sold_out(), "|stock| < 0.001 置售罄位");
    assert!(s.restock_armed, "未 armed 且余时 0 → arm");
    assert!(same_f32(s.restock_remaining, 6.0), "arm(stockRegen=6)");
}

/// 自槽 11 向下找首个同 id 槽；已 armed 且余时非 0 不重臂也不改余时。
#[test]
fn post_sale_scans_slots_from_top_and_keeps_running_timer() {
    let mut lane = lane_or_skip();
    let tavern = lane.tavern;
    let hero = summary_sellunits()[0];
    register_sell_table(&mut lane, tavern, &[hero]);
    let mut stock = SellStock::new();
    stock.register_defaults(hero as u32, stock_defaults());
    for idx in [3usize, 8] {
        let s = &mut stock.shop.slots[idx];
        s.item_id = hero as u32;
        s.stock = 2.0;
        s.stock_max = 5.0;
    }
    stock.shop.slots[8].restock_armed = true;
    stock.shop.slots[8].restock_remaining = 5.0;
    lane.chain
        .script_exec_mut()
        .expect("车道在场")
        .core
        .register_sell_stock(tavern, stock);
    set_player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_GOLD, 5_000);
    set_player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_LUMBER, 500);
    let mut request = PurchaseRequest::new(tavern, hero, LOCAL_SLOT);
    request.prices.gold = PRICE_GOLD;
    request.prices.lumber = PRICE_LUMBER;
    request.buyer_resolved = Some(0);
    let (report, _journal) = run_purchase(&mut lane, &request);
    assert_eq!(report.outcome, PurchaseOutcome::Completed);
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    let stock = exec.core.sell_stock(tavern).expect("库存仍在");
    assert!(same_f32(stock.shop.slots[8].stock, 1.0), "自顶向下命中槽 8");
    assert!(same_f32(stock.shop.slots[3].stock, 2.0), "槽 3 同 id 不动");
    let s8 = &stock.shop.slots[8];
    assert!(s8.restock_armed && same_f32(s8.restock_remaining, 5.0));
    assert!(!s8.is_sold_out());
}

/// 库存为 0 再售 → 软减得 −1.0；`|-1| >= 0.001` 不置售罄位（V1d 语义）。
#[test]
fn post_sale_below_zero_does_not_set_sold_out() {
    let mut lane = lane_or_skip();
    let tavern = lane.tavern;
    let hero = summary_sellunits()[0];
    register_sell_table(&mut lane, tavern, &[hero]);
    let mut stock = SellStock::new();
    stock.register_defaults(hero as u32, stock_defaults());
    stock.shop.slots[0].item_id = hero as u32;
    stock.shop.slots[0].stock = 0.0;
    stock.shop.slots[0].stock_max = 5.0;
    lane.chain
        .script_exec_mut()
        .expect("车道在场")
        .core
        .register_sell_stock(tavern, stock);
    set_player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_GOLD, 5_000);
    set_player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_LUMBER, 500);
    let mut request = PurchaseRequest::new(tavern, hero, LOCAL_SLOT);
    request.prices.gold = PRICE_GOLD;
    request.prices.lumber = PRICE_LUMBER;
    request.buyer_resolved = Some(0);
    let (report, _journal) = run_purchase(&mut lane, &request);
    assert_eq!(report.outcome, PurchaseOutcome::Completed);
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    let s = &exec.core.sell_stock(tavern).unwrap().shop.slots[0];
    assert!(same_f32(s.stock, -1.0));
    assert!(!s.is_sold_out());
    assert!(s.restock_armed);
}

/// 拒绝购买（vt+0x300 门非 0）早于产出/PostSale：库存槽原样不动。
#[test]
fn rejected_purchase_leaves_unit_stock_untouched() {
    let mut lane = lane_or_skip();
    let tavern = lane.tavern;
    let hero = summary_sellunits()[0];
    register_sell_table(&mut lane, tavern, &[hero]);
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    exec.core
        .add_sell_stock_unit(tavern, hero as u32, 1, 1, stock_defaults())
        .expect("售表面在册");
    let before = exec.core.sell_stock(tavern).unwrap().clone();
    let mut request = PurchaseRequest::new(tavern, hero, LOCAL_SLOT);
    request.prices.gold = PRICE_GOLD;
    request.sell_gate_code = war3::script_runtime::tick_exec::SELL_GATE_GOLD_INSUFFICIENT;
    let (report, _journal) = run_purchase(&mut lane, &request);
    assert_eq!(
        report.outcome,
        PurchaseOutcome::Rejected(PurchaseRejection::SellGate)
    );
    let after = lane
        .chain
        .script_exec_mut()
        .unwrap()
        .core
        .sell_stock(tavern)
        .unwrap()
        .clone();
    assert_eq!(after, before);
}

/// `AddUnitToStock` 原生桥：有 `'Aneu'` 售表面的酒馆同步上架 12 槽库存，
/// 默认值来自显式安装的 `UnitBalance.slk` 列（未装则退 0）。
#[test]
fn add_unit_to_stock_native_bridges_into_sell_stock() {
    let mut lane = lane_or_skip();
    let tavern = lane.tavern;
    let hero = summary_sellunits()[0];
    register_sell_table(&mut lane, tavern, &[hero]);
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    exec.core
        .set_unit_stock_default(hero as u32, stock_defaults());
    exec.core
        .try_call(
            "AddUnitToStock",
            &[
                slot(slot_kind::HANDLE, tavern),
                slot(slot_kind::INTEGER, hero),
                slot(slot_kind::INTEGER, 1),
                slot(slot_kind::INTEGER, 1),
            ],
        )
        .expect("AddUnitToStock 过桥");
    let stock = exec.core.sell_stock(tavern).expect("酒馆库存已建");
    let s = &stock.shop.slots[0];
    assert_eq!(s.item_id, hero as u32);
    assert!(same_f32(s.stock, 1.0));
    assert!(same_f32(s.stock_max, 1.0));
    assert_eq!(s.age, 0);
    assert!(stock.shop.slots[1..].iter().all(|s| s.age == 1));
    assert!(!s.is_sold_out());
    assert!(!s.restock_armed);
    // 既有外观记录面保持兼容（UnitAttrState 同步记录）。
    let attrs = exec.core.unit_attrs();
    let rec = attrs.record(tavern).expect("酒馆外观记录");
    assert_eq!(rec.stock_units.get(&hero), Some(&(1, 1)));
}

/// 重复购买（E-0256 dump `0x6f407f90.c` 站序转录面）：购买核无去重、无库存
/// 预检门（体级无库存站——库存门在按钮使能域，证据未登记不建模），足价
/// 重复提交两次各走完整站序：两次产出/扣款/发射，库存 1→0→−1，第二次
/// PostSale 不置售罄（V1d）也不重臂（已 armed）。
#[test]
fn repeat_purchase_has_no_dedup_or_stock_gate_in_purchase_core() {
    let mut lane = lane_or_skip();
    let tavern = lane.tavern;
    let hero = summary_sellunits()[0];
    register_sell_table(&mut lane, tavern, &[hero]);
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    exec.core
        .add_sell_stock_unit(tavern, hero as u32, 1, 1, stock_defaults())
        .expect("售表面在册才上架");
    let units_before = alive_unit_count(&mut lane);
    set_player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_GOLD, 2 * PRICE_GOLD);
    set_player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_LUMBER, 2 * PRICE_LUMBER);
    let mut request = PurchaseRequest::new(tavern, hero, LOCAL_SLOT);
    request.prices.gold = PRICE_GOLD;
    request.prices.lumber = PRICE_LUMBER;
    request.buyer_resolved = Some(0);
    let (first, _j1) = run_purchase(&mut lane, &request);
    assert_eq!(first.outcome, PurchaseOutcome::Completed);
    let sold1 = first.sold;
    let slot = first.slot.expect("首次命中槽");
    // 第二次同请求（无去重）：再产出再扣款再发射。
    let (second, _j2) = run_purchase(&mut lane, &request);
    assert_eq!(second.outcome, PurchaseOutcome::Completed, "重复提交仍完成");
    let sold2 = second.sold;
    assert_ne!(sold1, sold2, "两次产出不同句柄");
    assert_eq!(second.slot, Some(slot), "同 id 同槽命中");
    assert!(
        first.emission.is_some() && second.emission.is_some(),
        "两次各发射一次 SELL"
    );
    assert_eq!(
        alive_unit_count(&mut lane),
        units_before + 2,
        "两次各产出一体"
    );
    assert_eq!(
        player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_GOLD),
        0,
        "两次扣款＝2×单价"
    );
    assert_eq!(
        player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_LUMBER),
        0,
        "两次扣木＝2×木价"
    );
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    let s = &exec.core.sell_stock(tavern).expect("库存仍在").shop.slots[slot];
    assert!(same_f32(s.stock, -1.0), "PostSale 二连：1→0→−1");
    // 售罄旗保持自首次售罄：0x6f3e80e0 只置位不清除（清旗在上架
    // 0x6f3d92f0／到点回填 0x6f41c9e0）；V1d 的「−1 不置位」语义由
    // `post_sale_below_zero_does_not_set_sold_out` 从未置位槽单独钉。
    assert!(s.is_sold_out(), "旗保持（PostSale 只置不清——转录面）");
    assert!(s.restock_armed, "已 armed 不重臂不改余时");
    assert!(same_f32(s.restock_remaining, stock_defaults().stock_regen));
    assert_eq!(unit_view(&mut lane, sold2).owner, LOCAL_SLOT);
}

/// 库存恢复＝`AddUnitToStock` 上架恢复面（E-0309 增补二
/// `SellItem_AddItemToStock2@0x6f3d92f0` 全文转录：清售罄位、cancel、
/// `|new_max−stock| ≥ 2.0e-7` 才重臂、`cur==0` 才置售罄）。售罄槽经原生桥
/// 再上架后可再次购买；补货计时器到点自动回填的事件循环未建模（计时器
/// 原语本体未转录＝U-I15 沿留），不在本测断言。
#[test]
fn add_unit_to_stock_restores_sold_out_slot_for_next_sale() {
    let mut lane = lane_or_skip();
    let tavern = lane.tavern;
    let hero = summary_sellunits()[0];
    register_sell_table(&mut lane, tavern, &[hero]);
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    exec.core
        .set_unit_stock_default(hero as u32, stock_defaults());
    let add = |lane: &mut PurchaseLane| {
        let exec = lane.chain.script_exec_mut().expect("车道在场");
        exec.core
            .try_call(
                "AddUnitToStock",
                &[
                    slot(slot_kind::HANDLE, tavern),
                    slot(slot_kind::INTEGER, hero),
                    slot(slot_kind::INTEGER, 1),
                    slot(slot_kind::INTEGER, 1),
                ],
            )
            .expect("AddUnitToStock 过桥");
    };
    add(&mut lane);
    set_player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_GOLD, 2 * PRICE_GOLD);
    set_player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_LUMBER, PRICE_LUMBER);
    let mut request = PurchaseRequest::new(tavern, hero, LOCAL_SLOT);
    request.prices.gold = PRICE_GOLD;
    request.prices.lumber = PRICE_LUMBER;
    request.buyer_resolved = Some(0);
    let (report, _j) = run_purchase(&mut lane, &request);
    assert_eq!(report.outcome, PurchaseOutcome::Completed);
    let slot = report.slot.expect("命中槽");
    {
        let exec = lane.chain.script_exec_mut().expect("车道在场");
        let s = &exec.core.sell_stock(tavern).unwrap().shop.slots[slot];
        assert!(same_f32(s.stock, 0.0) && s.is_sold_out() && s.restock_armed);
    }
    // 上架恢复：清售罄位、cancel、|1−1|<2e-7 不重臂。
    add(&mut lane);
    {
        let exec = lane.chain.script_exec_mut().expect("车道在场");
        let s = &exec.core.sell_stock(tavern).unwrap().shop.slots[slot];
        assert!(same_f32(s.stock, 1.0), "上架写回 cur");
        assert!(!s.is_sold_out(), "上架清售罄位");
        assert!(!s.restock_armed, "上架 cancel 且 |max−stock|<2e-7 不重臂");
        assert!(same_f32(s.restock_remaining, 0.0));
        assert_eq!(s.age, 0, "落槽年龄清零");
    }
    // 恢复后再次购买照常完成并重新进入售罄态。
    let (report2, _j2) = run_purchase(&mut lane, &request);
    assert_eq!(report2.outcome, PurchaseOutcome::Completed);
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    let s = &exec.core.sell_stock(tavern).unwrap().shop.slots[slot];
    assert!(same_f32(s.stock, 0.0) && s.is_sold_out() && s.restock_armed);
    assert!(same_f32(s.restock_remaining, stock_defaults().stock_regen));
    assert_eq!(player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_GOLD), 0);
}
