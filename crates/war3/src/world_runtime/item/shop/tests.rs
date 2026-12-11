//! CAbilitySellItem 库存/购买门/事件面单测（2026-12-11 第三轮拆分班自根文件外移；
//! `use super::*` 语义不变）。

use super::*;

fn defs(max: f32, regen: f32) -> ItemDefaults {
    ItemDefaults {
        stock_max: max,
        stock_regen: regen,
        stock_start: 0.0,
    }
}

#[test]
fn add_item_to_stock_count_zero_lands_slot_zero_and_ages() {
    let mut shop = ShopStock::new();
    assert_eq!(shop.count_47c, 0);
    // 计数 0 → 槽 0（不查同 id），再上架同 id 仍覆写槽 0。
    assert_eq!(shop.add_item_to_stock(0x7068_6561, 3, 5, defs(3.0, 2.0)), 0);
    assert_eq!(shop.slots[0].item_id, 0x7068_6561);
    assert_eq!(shop.slots[0].stock, 3.0);
    assert_eq!(shop.slots[0].stock_max, 5.0);
    assert_eq!(shop.count_47c, 0, "上架不写计数");
    assert_eq!(shop.slots[0].age, 0, "落槽年龄清 0");
    assert!(
        shop.slots.iter().skip(1).all(|s| s.age == 1),
        "其余槽年龄 +1"
    );

    let s2 = shop.add_item_to_stock(0x636b_6e67, 1, 4, defs(1.0, 2.0));
    assert_eq!(s2, 0, "计数为 0 时恒落槽 0（覆写）");
    assert_eq!(shop.slots[0].item_id, 0x636b_6e67);
}

#[test]
fn add_item_to_stock_clamps_by_old_then_new_max() {
    // N23：cur 9 / 旧上限 5 / 新上限 5 → 5。
    let mut shop = ShopStock::new();
    shop.add_item_to_stock(1, 0, 5, defs(5.0, 2.0));
    shop.slots[0].stock = 5.0;
    shop.add_item_to_stock(1, 9, 5, defs(5.0, 2.0));
    assert_eq!(shop.slots[0].stock, 5.0);

    // X3：cur 5 / 旧上限 FLT_MAX / 默认上限 3 → 3（max==0 取默认上限）。
    let mut shop = ShopStock::new();
    shop.slots[0].stock_max = f32::INFINITY;
    shop.add_item_to_stock(2, 5, 0, defs(3.0, 2.0));
    assert_eq!(shop.slots[0].stock_max, 3.0);
    assert_eq!(shop.slots[0].stock, 3.0);

    // max == -1 亦取默认上限。
    let mut shop = ShopStock::new();
    shop.add_item_to_stock(3, 1, -1, defs(7.0, 2.0));
    assert_eq!(shop.slots[0].stock_max, 7.0);

    // X5：负 cur 不夹（下限默认 −FLT_MAX）。
    let mut shop = ShopStock::new();
    shop.add_item_to_stock(4, -2, 3, defs(3.0, 2.0));
    assert_eq!(shop.slots[0].stock, -2.0);
}

#[test]
fn add_item_to_stock_sold_out_and_timer_arming() {
    let mut shop = ShopStock::new();
    shop.add_item_to_stock(1, 0, 5, defs(5.0, 2.0));
    assert!(shop.slots[0].is_sold_out(), "cur==0 置售罄位");
    assert!(shop.slots[0].restock_armed, "|上限−值| ≥ 2e-07 即 arm");
    assert_eq!(shop.slots[0].restock_remaining, 2.0);

    // 上架清售罄位；值满上限 → 不 arm。
    shop.add_item_to_stock(1, 5, 5, defs(5.0, 2.0));
    assert!(!shop.slots[0].is_sold_out());
    assert!(!shop.slots[0].restock_armed);
}

#[test]
fn add_item_to_stock_evicts_oldest_when_count_bounds() {
    let mut shop = ShopStock::new();
    shop.count_47c = 3;
    // 槽 0/1/2 各有主，年龄递减（最近落的年龄 0）。
    shop.add_item_to_stock(1, 1, 5, defs(5.0, 2.0));
    shop.add_item_to_stock(2, 1, 5, defs(5.0, 2.0));
    shop.add_item_to_stock(3, 1, 5, defs(5.0, 2.0));
    // 重复 id 在同一 [0,3) 内命中。
    let s = shop.add_item_to_stock(2, 4, 5, defs(5.0, 2.0));
    assert_eq!(s, 1);
    // 新 id：年龄严格最大者（最早落的＝槽 0，若年龄相同取首个）。
    let s = shop.add_item_to_stock(9, 1, 5, defs(5.0, 2.0));
    assert_eq!(shop.slots[s].item_id, 9);
    assert_eq!(s, 0, "槽 0 年龄最大（最先上架）被覆写");
}

#[test]
fn init_from_data_places_by_index_and_delay() {
    let mut shop = ShopStock::new();
    let entries = vec![
        (0x61u32, Some(defs(3.0, 5.0))),
        (0, Some(defs(3.0, 5.0))),
        (
            0x62,
            Some(ItemDefaults {
                stock_max: 2.0,
                stock_regen: 5.0,
                stock_start: 1.0,
            }),
        ),
        (0x63, None),
    ];
    shop.init_from_data(&entries);
    assert_eq!(shop.slots[0].item_id, 0x61);
    assert_eq!(shop.slots[0].stock, 3.0, "延迟 0 → 值取上限");
    assert_eq!(shop.slots[1].item_id, 0, "id==0 跳过");
    assert_eq!(shop.slots[2].item_id, 0x62);
    assert_eq!(shop.slots[2].stock, 0.0, "非零延迟 → 值 0");
    assert!(shop.slots[2].is_sold_out());
    assert_eq!(shop.slots[2].restock_remaining, 1.0);
    assert_eq!(shop.count_47c, 0, "初始化不写计数");
}

#[test]
fn post_sale_decrements_and_marks_sold_out() {
    let mut shop = ShopStock::new();
    shop.add_item_to_stock(1, 3, 5, defs(5.0, 2.0));
    assert!(shop.post_sale(1, true, defs(5.0, 2.0)));
    assert_eq!(shop.slots[0].stock, 2.0);
    assert!(!shop.slots[0].is_sold_out());
    // 0 库存再售 → −1.0，不置位（V1d）。
    shop.slots[0].stock = 0.0;
    assert!(shop.post_sale(1, true, defs(5.0, 2.0)));
    assert_eq!(shop.slots[0].stock, -1.0);
    assert!(!shop.slots[0].is_sold_out());
    // 售后软减 1.0 后落在阈值内 → 置位（`|值| < 0.001f`，故减前须≈1）。
    shop.slots[0].stock = 1.0005;
    assert!(shop.post_sale(1, true, defs(5.0, 2.0)));
    assert!(shop.slots[0].is_sold_out());
    // 查无 / 未知 id → 无动作。
    assert!(!shop.post_sale(0xdead, true, defs(5.0, 2.0)));
    assert!(!shop.post_sale(1, false, defs(5.0, 2.0)));
    assert!(!shop.post_sale(0, true, defs(5.0, 2.0)));
}

#[test]
fn post_sale_scans_from_top_and_rearms_only_when_idle() {
    let mut shop = ShopStock::new();
    shop.count_47c = 5;
    shop.slots[0] = ShopSlot {
        item_id: 7,
        stock: 3.0,
        stock_max: 5.0,
        ..ShopSlot::default()
    };
    shop.slots[4] = ShopSlot {
        item_id: 7,
        stock: 1.0,
        stock_max: 5.0,
        restock_armed: true,
        restock_remaining: 1.5,
        ..ShopSlot::default()
    };
    assert!(shop.post_sale(7, true, defs(5.0, 2.0)));
    assert_eq!(shop.slots[4].stock, 0.0, "自槽 11 向下取最上的同 id 槽");
    assert_eq!(shop.slots[0].stock, 3.0);
    assert_eq!(shop.slots[4].restock_remaining, 1.5, "已 armed 不重 arm");
}

#[test]
fn restock_arrival_and_on_event_slot_restock() {
    let mut shop = ShopStock::new();
    shop.slots[0] = ShopSlot {
        item_id: 1,
        stock: 0.0,
        stock_max: 3.0,
        flags: SLOT_FLAG_SOLD_OUT,
        restock_armed: true,
        restock_remaining: 1.0,
        restock_progress: 0.5,
        ..ShopSlot::default()
    };
    // 进度非 0 → 不补货（V2a）。
    assert!(shop.on_event(0, None, defs(3.0, 2.0)));
    assert_eq!(shop.slots[0].stock, 0.0);
    // 进度归 0 → 软加 1。
    shop.slots[0].restock_progress = 0.0;
    assert!(shop.on_event(0, None, defs(3.0, 2.0)));
    assert_eq!(shop.slots[0].stock, 1.0);
    assert!(!shop.slots[0].is_sold_out(), "补货清售罄位");
    assert!(shop.slots[0].restock_armed, "未满上限不 cancel");
    // 补到上限 → |上限−值| < 0.001 → cancel。
    shop.slots[0].stock = 3.0;
    shop.on_event(0, None, defs(3.0, 2.0));
    assert_eq!(shop.slots[0].stock, 3.0, "满库存夹为上限");
    assert!(!shop.slots[0].restock_armed);

    // 起计时到点 token=None → 无动作；Some → 值 := 1.0。
    shop.slots[0].restock_armed = true;
    shop.slots[0].restock_remaining = 1.0;
    assert!(shop.on_event(RESTOCK_EVENT_KEY, None, defs(3.0, 2.0)));
    assert_eq!(shop.slots[0].restock_remaining, 1.0);
    assert!(shop.on_event(RESTOCK_EVENT_KEY, Some(0), defs(3.0, 2.0)));
    assert_eq!(shop.slots[0].stock, 1.0);
    assert!(shop.slots[0].restock_armed, "|上限−值| ≥ 0.001 → 重臂");

    // key -1 / key >= 12 → 其它事件体，无动作。
    assert!(shop.on_event(-1, None, defs(3.0, 2.0)));
    assert!(shop.on_event(12, None, defs(3.0, 2.0)));
}

#[test]
fn sell_gate_order_and_codes() {
    let mut shop = ShopStock::new();
    shop.add_item_to_stock(0x61, 2, 5, defs(5.0, 2.0));
    let base = SellGateInput {
        item_id: 0x61,
        item_known: true,
        player_idx: 0,
        enu_present: true,
        registered: true,
        afford: 0,
        can_add: 0,
    };
    assert_eq!(sell_gate(&shop, &base), 0, "全通过 → 0");
    // 1. 查无 / itemId==0 → 0xdd。
    assert_eq!(
        sell_gate(
            &shop,
            &SellGateInput {
                item_id: 0x62,
                ..base
            }
        ),
        SELL_ERR_NO_SUCH_ITEM
    );
    assert_eq!(
        sell_gate(&shop, &SellGateInput { item_id: 0, ..base }),
        SELL_ERR_NO_SUCH_ITEM
    );
    // 4. 起计时中 → 0x59（先于库存判定）。
    shop.slots[0].restock_armed = true;
    shop.slots[0].restock_progress = 2.0e-07;
    shop.slots[0].stock = 0.0;
    assert_eq!(sell_gate(&shop, &base), SELL_ERR_RESTOCKING);
    // 5. 售罄 → 0x58（阈下 1 ulp 亦 0x58）。
    shop.slots[0].restock_progress = 0.0;
    assert_eq!(sell_gate(&shop, &base), SELL_ERR_OUT_OF_STOCK);
    shop.slots[0].stock = 0.001;
    assert_ne!(sell_gate(&shop, &base), SELL_ERR_OUT_OF_STOCK, "恰等通过");
    // 6. 未登记 → 0x40（先于验价）。
    assert_eq!(
        sell_gate(
            &shop,
            &SellGateInput {
                registered: false,
                afford: ERR_NOT_ENOUGH_GOLD,
                ..base
            }
        ),
        SELL_ERR_NOT_REGISTERED,
        "未登记 ∧ 买不起 → 0x40"
    );
    // 验价码直透。
    assert_eq!(
        sell_gate(
            &shop,
            &SellGateInput {
                afford: ERR_NOT_ENOUGH_GOLD,
                ..base
            }
        ),
        ERR_NOT_ENOUGH_GOLD
    );
    // 7. 可入包码（0x11 满包）。
    assert_eq!(
        sell_gate(
            &shop,
            &SellGateInput {
                can_add: 0x11,
                ..base
            }
        ),
        0x11
    );
    // 无 enu（无演示能力）→ 跳过登记门。
    assert_eq!(
        sell_gate(
            &shop,
            &SellGateInput {
                enu_present: false,
                registered: false,
                ..base
            }
        ),
        0
    );
}

#[test]
fn can_afford_item_gold_before_lumber() {
    // 25g/10l 买 20g/(×10=250 存储) → 0；19g → 8；5g/4l 买 5g/5l → 9；恰等 → 0。
    assert_eq!(can_afford_item(250, 100, 20, 10), 0);
    assert_eq!(can_afford_item(190, 100, 20, 10), ERR_NOT_ENOUGH_GOLD);
    assert_eq!(can_afford_item(50, 40, 5, 5), ERR_NOT_ENOUGH_LUMBER);
    assert_eq!(can_afford_item(50, 50, 5, 5), 0);
    // 金先判：金木皆不足 → 8。
    assert_eq!(can_afford_item(0, 0, 1, 1), ERR_NOT_ENOUGH_GOLD);
}

#[test]
fn purchase_plan_deducts_gold_then_lumber_and_posts_sale() {
    let mut shop = ShopStock::new();
    shop.add_item_to_stock(0x61, 2, 5, defs(5.0, 2.0));
    let gate = SaleRangeInput {
        selector: SALE_RANGE_SELECTOR_ITEM,
        target_owner_slot: 0,
        range: 0.0,
        searcher_present: true,
        search_hit: true,
        filter_ok: true,
    };
    let input = PurchaseInput {
        key: 0x61,
        item_known: true,
        buyer_present: true,
        afford: 0,
        goldcost: 250,
        lumbercost: 40,
        target_present: true,
        can_add: 0,
        gate,
    };
    let plan = purchase_plan(&shop, &input).expect("plan");
    assert_eq!((plan.deduct_gold, plan.deduct_lumber), (250, 40));
    assert!(plan.create_item && plan.add_to_inventory && plan.post_sale);
    assert_eq!(plan.order, None, "ItemSaleAggroRange=0 → 门恒开");

    // 事件键 → 无购买计划。
    assert!(purchase_plan(&shop, &PurchaseInput { key: 3, ..input }).is_none());
    assert!(purchase_plan(
        &shop,
        &PurchaseInput {
            key: RESTOCK_EVENT_KEY,
            ..input
        }
    )
    .is_none());
    // 查无 → 0。
    assert!(purchase_plan(
        &shop,
        &PurchaseInput {
            item_known: false,
            ..input
        }
    )
    .is_none());
    assert!(purchase_plan(&shop, &PurchaseInput { key: 0x62, ..input }).is_none());
    // 买家缺席 → 0。
    assert!(purchase_plan(
        &shop,
        &PurchaseInput {
            buyer_present: false,
            ..input
        }
    )
    .is_none());
    // 买不起 → 0（无扣减）。
    assert!(purchase_plan(
        &shop,
        &PurchaseInput {
            afford: ERR_NOT_ENOUGH_GOLD,
            ..input
        }
    )
    .is_none());
    // Y8：满包 0x11 → 不入包但建物/扣资源/售后照做。
    let plan = purchase_plan(
        &shop,
        &PurchaseInput {
            can_add: 0x11,
            ..input
        },
    )
    .expect("plan");
    assert!(!plan.add_to_inventory);
    assert!(plan.create_item && plan.post_sale);
}

#[test]
fn sale_range_gate_neutral_only_and_selector_rules() {
    let ok = SaleRangeInput {
        selector: SALE_RANGE_SELECTOR_UNIT,
        target_owner_slot: 12,
        range: 600.0,
        searcher_present: false,
        search_hit: true,
        filter_ok: true,
    };
    assert_eq!(sale_range_gate(&ok), Some(ORDER_APPROACH_SHOP));
    // 槽位 3（玩家所有）→ 直接返回 0。
    assert_eq!(
        sale_range_gate(&SaleRangeInput {
            target_owner_slot: 3,
            ..ok
        }),
        None
    );
    // 未知选择子 → 0。
    assert_eq!(sale_range_gate(&SaleRangeInput { selector: 3, ..ok }), None);
    assert_eq!(
        sale_range_gate(&SaleRangeInput { selector: -1, ..ok }),
        None
    );
    // range <= 0 → 0。
    assert_eq!(sale_range_gate(&SaleRangeInput { range: 0.0, ..ok }), None);
    // 无搜索者且未命中 → 0；过滤不过 → 0。
    assert_eq!(
        sale_range_gate(&SaleRangeInput {
            search_hit: false,
            ..ok
        }),
        None
    );
    assert_eq!(
        sale_range_gate(&SaleRangeInput {
            filter_ok: false,
            ..ok
        }),
        None
    );
    // 有搜索者时免搜索命中判定。
    assert_eq!(
        sale_range_gate(&SaleRangeInput {
            searcher_present: true,
            search_hit: false,
            ..ok
        }),
        Some(ORDER_APPROACH_SHOP)
    );
}

#[test]
fn service_mask_is_negated_bit_test() {
    assert!(!service_mask(0x80, 0), "0x80/idx0 → 位已置 → 假");
    assert!(!service_mask(0x180, 1));
    assert!(service_mask(0x8000_0000, 0), "其它位不影响 idx0");
    assert!(service_mask(0, 11));
    assert!(service_mask(0x80, 1));
    // 越界 idx → 假（服务位域外）。
    assert!(!service_mask(0xffff_ffff, 12));
    assert!(!service_mask(0xffff_ffff, -1));
}

#[test]
fn pick_buyer_decision_tree() {
    let base = PickBuyerInput {
        buyer_present: true,
        buyer_rawcode_first: b'A',
        buyer_flag_5c_31: true,
        ability_flags_20: 0,
        player_idx: 0,
        error: ErrorCodeProbes {
            owner_slot: 0,
            fd4e0: true,
            flag_248_200: false,
            flag_5c_31: false,
            flag_20_1: false,
            f1e7af0: true,
            f6518d0: true,
            inv_3c: 0,
            f66ea60: false,
        },
    };
    assert_eq!(pick_buyer(&base), BuyerPick::Submit);
    // 服务位已置 → 已服务。
    assert_eq!(
        pick_buyer(&PickBuyerInput {
            ability_flags_20: 0x80,
            ..base
        }),
        BuyerPick::AlreadyServed
    );
    // 非 rawcode 首字节 → 兜底。
    assert_eq!(
        pick_buyer(&PickBuyerInput {
            buyer_rawcode_first: b'@',
            ..base
        }),
        BuyerPick::Submit
    );
    // 非商店类目标 → 无动作。
    assert_eq!(
        pick_buyer(&PickBuyerInput {
            buyer_flag_5c_31: false,
            ..base
        }),
        BuyerPick::NotShopTarget
    );
    // 买家缺席 → 兜底；报错码非 0 → Error。
    assert_eq!(
        pick_buyer(&PickBuyerInput {
            buyer_present: false,
            ..base
        }),
        BuyerPick::Submit
    );
    let mut err = base;
    err.error.fd4e0 = false;
    assert_eq!(
        pick_buyer(&PickBuyerInput {
            buyer_present: false,
            error: err.error,
            ..base
        }),
        BuyerPick::Error(0x52)
    );
}

#[test]
fn error_code_full_order() {
    let mut p = ErrorCodeProbes {
        owner_slot: 0,
        fd4e0: true,
        flag_248_200: false,
        flag_5c_31: false,
        flag_20_1: false,
        f1e7af0: true,
        f6518d0: true,
        inv_3c: 0,
        f66ea60: false,
    };
    assert_eq!(error_code(&p), 0);
    p.owner_slot = 12;
    assert_eq!(error_code(&p), 0xdd);
    p.owner_slot = 0;
    p.fd4e0 = false;
    assert_eq!(error_code(&p), 0x52);
    p.fd4e0 = true;
    p.flag_248_200 = true;
    assert_eq!(error_code(&p), 0x8d);
    p.flag_248_200 = false;
    p.flag_5c_31 = true;
    assert_eq!(error_code(&p), 0xa2);
    p.flag_5c_31 = false;
    p.flag_20_1 = true;
    assert_eq!(error_code(&p), 0xaa);
    p.flag_20_1 = false;
    p.f1e7af0 = false;
    assert_eq!(error_code(&p), 0x72);
    p.f1e7af0 = true;
    p.f6518d0 = false;
    assert_eq!(error_code(&p), 0x13);
    p.f6518d0 = true;
    p.inv_3c = 1;
    assert_eq!(error_code(&p), 0xd9);
    p.inv_3c = 0;
    p.f66ea60 = true;
    assert_eq!(error_code(&p), 0x8c);
}

#[test]
fn get_buyer_direct_fallback_and_scope() {
    let unit = |u: i32, reg: bool, cannot: bool| BuyerSlot {
        handle_present: true,
        unit: Some(u),
        registered_here: reg,
        cannot_take: cannot,
    };
    let mut slots = [BuyerSlot::default(); SHOP_SLOT_COUNT];
    slots[2] = unit(0x100, true, false);
    // 直取。
    assert_eq!(get_buyer(&slots, 2, true, false, false), 0x100);
    // 越界 → 0。
    assert_eq!(get_buyer(&slots, 12, true, false, false), 0);
    assert_eq!(get_buyer(&slots, -1, true, false, false), 0);
    // 目标槽空 + a1 → 回退臂扫到槽 2。
    assert_eq!(get_buyer(&slots, 5, true, false, false), 0x100);
    // a1 == 0 → 不回退。
    assert_eq!(get_buyer(&slots, 5, false, false, false), 0);
    // a2 != 0 且买家能收（cannot_take=false）→ 跳过；全不满足 → 槽 0（0）。
    assert_eq!(get_buyer(&slots, 5, true, true, true), 0);
    // cannot_take=true → 采用。
    slots[2].cannot_take = true;
    assert_eq!(get_buyer(&slots, 5, true, true, true), 0x100);
    // 未在本店登记 → 跳过。
    slots[2].registered_here = false;
    assert_eq!(get_buyer(&slots, 5, true, false, false), 0);
}

#[test]
fn set_item_type_slots_clears_tail_and_writes_count() {
    let mut shop = ShopStock::new();
    for i in 0..SHOP_SLOT_COUNT {
        shop.slots[i].item_id = (i as u32) + 1;
        shop.slots[i].flags = SLOT_FLAG_SOLD_OUT;
        shop.slots[i].age = i as u32;
        shop.slots[i].stock = 3.0;
        shop.slots[i].stock_max = 5.0;
        shop.slots[i].restock_armed = true;
    }
    shop.set_item_type_slots(5);
    assert_eq!(shop.count_47c, 5);
    for i in 0..5 {
        assert_eq!(shop.slots[i].item_id, (i as u32) + 1, "存活槽不动");
        assert_eq!(shop.slots[i].stock, 3.0);
    }
    for i in 5..SHOP_SLOT_COUNT {
        assert_eq!(shop.slots[i].item_id, 0);
        assert_eq!(shop.slots[i].flags, 0);
        assert!(!shop.slots[i].restock_armed);
        assert_eq!(shop.slots[i].age, 12, "最大年龄 11 + 1");
    }
    // n 超大 / 负数 → 夹到 11。
    shop.set_item_type_slots(-1);
    assert_eq!(shop.count_47c, 11);
    shop.set_item_type_slots(0x7fff_ffff);
    assert_eq!(shop.count_47c, 11);
}

#[test]
fn remove_item_from_stock_takes_first_and_keeps_value() {
    let mut shop = ShopStock::new();
    shop.slots[0].item_id = 7;
    shop.slots[1].item_id = 7;
    shop.slots[1].stock = 4.0;
    shop.slots[1].flags = SLOT_FLAG_SOLD_OUT;
    shop.slots[1].restock_armed = true;
    assert!(shop.remove_item_from_stock(7));
    assert_eq!(shop.slots[0].item_id, 0, "自槽 0 取首个");
    assert_eq!(shop.slots[1].item_id, 7, "只清一个");
    assert_eq!(shop.slots[1].stock, 4.0, "值不动");
    assert!(!shop.remove_item_from_stock(7) || shop.slots[1].item_id == 0);
    assert!(!shop.remove_item_from_stock(0xdead));
    assert!(!shop.remove_item_from_stock(0));
}

#[test]
fn stock_is_full_strict_ulp_boundary() {
    // |v| < 0.001f：0x3a83126e（1 ulp 下）→ 真；0x3a83126f（恰等）→ 假。
    assert!(stock_is_full(f32::from_bits(0x3a83_126e), 0.0));
    assert!(!stock_is_full(f32::from_bits(0x3a83_126f), 0.0));
    assert!(stock_is_full(5.0, 5.0));
    assert!(!stock_is_full(4.9, 5.0));
    // 上偏差不计（abs）。
    assert!(stock_is_full(5.0, 5.0 + f32::from_bits(0x3a83_126e)));
}

#[test]
fn sell_item_event_keys_and_get_sold_item() {
    let ev = SellItemEvent {
        shop_player: 0,
        shop: 0x9000,
        buyer: 0x8001,
        item: 0x1234,
    };
    assert_eq!(
        SellItemEvent::KEYS,
        [0x8030f, 0x80320],
        "玩家级先、单位级后"
    );
    for k in crate::world_runtime::item::SELL_EVENT_KEYS {
        assert_eq!(ev.item_for_key(k, true), 0x1234);
    }
    assert_eq!(ev.item_for_key(0x80230, true), 0, "非售卖键 → 0");
    assert_eq!(ev.item_for_key(0x8030f, false), 0, "空现场 → 0");
}
