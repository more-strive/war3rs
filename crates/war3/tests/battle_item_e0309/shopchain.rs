//! E-0309 增补二/三/四 消费验收（I7–I19）：阈值生成体与抽取核、过滤核、商店 12 槽
//! 全链、距离门、顾客选择、买家查找、`CItem_InitFromType` 七项位掩码、`AInv` 三谓词、
//! 物品池句柄桥。
//!
//! 证据锚：`docs/evidence/e0309.md` 增补二（事实一/二/三/四）、增补三（U-I5/U-I6/U-I7/
//! U-I13）、增补四（事实一/二/三/四/六）。向量处逐条注明来源（真字节例／静态 asm 级）。

use war3::jass::slot_kind;
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::TickExecCore;
use war3::world_runtime::item::init::{column_flags, init_from_type, InitPack};
use war3::world_runtime::item::inventory::{ainv_can_powerup, unit_can_use_inv, AbilityInventory};
use war3::world_runtime::item::pool::ItemPool;
use war3::world_runtime::item::random::{
    choose_candidates, choose_random_item, item_matches, place_random_item, rand_threshold,
    range_index, ChooseFilter,
};
use war3::world_runtime::item::shop::{
    can_afford_item, error_code, get_buyer, pick_buyer, purchase_plan, sale_range_gate, sell_gate,
    service_mask, AllStockOp, BuyerPick, BuyerSlot, ErrorCodeProbes, ItemDefaults, PickBuyerInput,
    PurchaseInput, SaleRangeInput, SellGateInput, ShopSlot, ShopStock, ORDER_APPROACH_SHOP,
    SELL_ERR_NOT_REGISTERED, SELL_ERR_NO_SUCH_ITEM, SELL_ERR_OUT_OF_STOCK, SELL_ERR_RESTOCKING,
    SLOT_FLAG_SOLD_OUT,
};
use war3::world_runtime::item::slk::{ItemDb, ItemStats, ITEM_TYPE_ANY};
use war3::world_runtime::item::{ITEM_FLAG_POWERUP, ITEM_FLAG_USABLE};

fn fourcc(s: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*s)
}

fn stats(id: &[u8; 4], class: u8, level: i32) -> ItemStats {
    ItemStats {
        item_id: fourcc(id),
        class,
        level_key_a: level,
        level_key_b: level,
        goldcost: 250,
        lumbercost: 40,
        stock_max: 3.0,
        stock_regen: 5.0,
        stock_start: 0.0,
        filter_a: 1,
        filter_b: 1,
        ..ItemStats::default()
    }
}

fn defs(max: f32, regen: f32) -> ItemDefaults {
    ItemDefaults {
        stock_max: max,
        stock_regen: regen,
        stock_start: 0.0,
    }
}

// ===== I7：阈值生成体 + 抽取核 =====

#[test]
fn i7_rand_threshold_gen_matches_byte_vectors() {
    // `RandThreshold_Gen@0x6f8806a0` 真字节例：base=10。
    assert_eq!(rand_threshold(10.0, 0x7f_ffff).to_bits(), 0x411f_fffe);
    assert_eq!(rand_threshold(10.0, 0x40_0000), 5.0);
    assert_eq!(rand_threshold(10.0, 1), 1.1920929e-06);
    // rand 高位被 0x7fffff 掩掉（只取低 23 位）。
    assert_eq!(
        rand_threshold(10.0, 0xffff_ffff),
        rand_threshold(10.0, 0x7f_ffff)
    );
}

#[test]
fn i7_place_random_item_strict_and_fallback() {
    // pool{I1:7, I3:3}：thr 6.999999 → I1；thr 7.0000004 → I3（严格 comiss; ja）。
    let mut pool = ItemPool::new();
    pool.add_item_type(1, 7.0);
    pool.add_item_type(3, 3.0);
    assert_eq!(place_random_item(&pool, 0x0059_9999), Some(1));
    assert_eq!(place_random_item(&pool, 0x0059_999a), Some(3));
    // 空池 → None（不抽随机数）。
    assert_eq!(place_random_item(&ItemPool::new(), 0), None);
    // 全零权重 → thr 0 且 cum 恒 0（严格 > 不成立）→ 兜底条目 0。
    let mut zero = ItemPool::new();
    zero.add_item_type(9, 0.0);
    zero.add_item_type(8, 0.0);
    assert_eq!(place_random_item(&zero, 0x40_0000), Some(9));
}

// ===== I8：ChooseRandomItem/Ex 过滤核 =====

#[test]
fn i8_choose_core_five_predicates() {
    let mut db = ItemDb::new();
    db.insert(stats(b"i001", 0, 2)); // permanent
    db.insert(stats(b"i002", 1, 2)); // charged
    db.insert(stats(b"i003", 0, 9)); // permanent L9
    let any_l2 = ChooseFilter {
        item_type: ITEM_TYPE_ANY as i32,
        level: 2,
        ..ChooseFilter::default()
    };
    assert_eq!(choose_candidates(&db, &any_l2).len(), 2, "ANY 不比类");
    // 随机下标端点（Q2a-9：三候选 n=3）：(0,1,0x40000000)→[0]、
    // (0x7fffffff,0x80000000)→[1]、0xffffffff→[2]。
    for (rand, want) in [
        (0u32, 0usize),
        (1, 0),
        (0x4000_0000, 0),
        (0x7fff_ffff, 1),
        (0x8000_0000, 1),
        (0xffff_ffff, 2),
    ] {
        assert_eq!(range_index(rand, 3), want, "rand {rand:#x}");
    }
    // 两候选（n=2）：0x7fffffff 落 [0]（`(2^31-1)*2 >> 32 == 0`）。
    assert_eq!(range_index(0x7fff_ffff, 2), 0);
    assert_eq!(range_index(0x8000_0000, 2), 1);
    // 具体类门。
    let charged = ChooseFilter {
        item_type: 1,
        level: 2,
        ..ChooseFilter::default()
    };
    assert_eq!(choose_candidates(&db, &charged), vec![fourcc(b"i002")]);
    // 无此类 → 0。
    let none9 = ChooseFilter {
        item_type: 9,
        level: 2,
        ..ChooseFilter::default()
    };
    assert_eq!(choose_random_item(&db, &none9, 0), 0);
    // L9 空集 → 0。
    let l9 = ChooseFilter {
        item_type: 1,
        level: 9,
        ..ChooseFilter::default()
    };
    assert_eq!(choose_random_item(&db, &l9, 0xffff_ffff), 0);
}

#[test]
fn i8_choose_core_level_key_selection_and_filter_bits() {
    let mut a = stats(b"i001", 0, 3);
    a.level_key_b = 2;
    let mut db = ItemDb::new();
    db.insert(a);
    // itemType==7 → 等级键乙（2）。
    let f = ChooseFilter {
        level: 2,
        ..ChooseFilter::default()
    };
    assert_eq!(choose_candidates(&db, &f).len(), 1);
    // itemType==8 → 类门旁路、等级键甲（3）。
    let f = ChooseFilter {
        item_type: 8,
        level: 3,
        ..ChooseFilter::default()
    };
    assert_eq!(choose_candidates(&db, &f).len(), 1);
    let f = ChooseFilter {
        item_type: 8,
        level: 2,
        ..ChooseFilter::default()
    };
    assert!(choose_candidates(&db, &f).is_empty());
    // level == -1 → 不设等级门。
    let f = ChooseFilter {
        level: -1,
        ..ChooseFilter::default()
    };
    assert_eq!(choose_candidates(&db, &f).len(), 1);
    // 过滤位甲/乙（arg2==0 / arg3==0 时须非零）。
    let mut z = stats(b"i002", 0, 1);
    z.filter_a = 0;
    let mut db = ItemDb::new();
    db.insert(z);
    assert!(!item_matches(
        db.iter().next().unwrap(),
        &ChooseFilter {
            level: 1,
            arg2: 0,
            arg3: 1,
            ..ChooseFilter::default()
        }
    ));
    assert!(item_matches(
        db.iter().next().unwrap(),
        &ChooseFilter {
            level: 1,
            arg2: 1,
            arg3: 1,
            ..ChooseFilter::default()
        }
    ));
    // exclude。
    let mut db = ItemDb::new();
    db.insert(stats(b"i001", 0, 1));
    db.insert(stats(b"i002", 0, 1));
    let f = ChooseFilter {
        level: 1,
        exclude: fourcc(b"i001"),
        ..ChooseFilter::default()
    };
    assert_eq!(choose_candidates(&db, &f), vec![fourcc(b"i002")]);
}

// ===== I9：商店链 =====

#[test]
fn i9_add_item_to_stock_clamp_and_slot_pick() {
    let mut shop = ShopStock::new();
    // 计数 0 → 槽 0，不查同 id（再上架即覆写槽 0）。
    assert_eq!(
        shop.add_item_to_stock(fourcc(b"i001"), 3, 5, defs(3.0, 2.0)),
        0
    );
    assert_eq!(shop.count_47c, 0, "上架不写计数");
    assert_eq!(shop.slots[0].stock, 3.0);
    assert_eq!(shop.slots[0].stock_max, 5.0);
    assert_eq!(shop.slots[0].age, 0);
    assert!(shop.slots[1..].iter().all(|s| s.age == 1));
    // N23：cur 9 / 旧上限 5 / 新上限 5 → 5。
    shop.add_item_to_stock(fourcc(b"i001"), 9, 5, defs(5.0, 2.0));
    assert_eq!(shop.slots[0].stock, 5.0);
    // X3：cur 5 / 旧上限 FLT_MAX / 默认上限 3 → 3（max==0 取默认上限）。
    let mut shop = ShopStock::new();
    shop.add_item_to_stock(fourcc(b"i002"), 5, 0, defs(3.0, 2.0));
    assert_eq!((shop.slots[0].stock, shop.slots[0].stock_max), (3.0, 3.0));
    // X5：负 cur 不夹。
    let mut shop = ShopStock::new();
    shop.add_item_to_stock(fourcc(b"i003"), -2, 3, defs(3.0, 2.0));
    assert_eq!(shop.slots[0].stock, -2.0);
    // cur==0 置售罄位 + 重臂（|上限−值| ≥ 2e-07）。
    let mut shop = ShopStock::new();
    shop.add_item_to_stock(fourcc(b"i004"), 0, 5, defs(5.0, 2.0));
    assert!(shop.slots[0].is_sold_out());
    assert!(shop.slots[0].restock_armed);
    assert_eq!(shop.slots[0].restock_remaining, 2.0);
}

#[test]
fn i9_init_from_data_and_post_sale_and_restock() {
    let mut shop = ShopStock::new();
    shop.init_from_data(&[
        (fourcc(b"i001"), Some(defs(3.0, 5.0))),
        (0, Some(defs(3.0, 5.0))),
        (
            fourcc(b"i002"),
            Some(ItemDefaults {
                stock_max: 2.0,
                stock_regen: 5.0,
                stock_start: 1.0,
            }),
        ),
        (fourcc(b"i003"), None),
    ]);
    assert_eq!(shop.slots[0].stock, 3.0, "延迟 0 → 值取上限");
    assert_eq!(shop.slots[1].item_id, 0, "id==0 跳过");
    assert_eq!(shop.slots[2].stock, 0.0, "非零延迟 → 值 0");
    assert!(shop.slots[2].is_sold_out());
    assert_eq!(shop.slots[2].restock_remaining, 1.0);
    assert_eq!(shop.slots[3].item_id, 0, "查无 → 跳过");
    assert_eq!(shop.count_47c, 0, "初始化不写计数（增补四 事实六 负结论）");

    // PostSale：值 −1、|值|<0.001 置售罄位、查无/未知无动作。
    let mut shop = ShopStock::new();
    shop.add_item_to_stock(fourcc(b"i001"), 3, 5, defs(5.0, 2.0));
    assert!(shop.post_sale(fourcc(b"i001"), true, defs(5.0, 2.0)));
    assert_eq!(shop.slots[0].stock, 2.0);
    assert!(!shop.post_sale(fourcc(b"nope"), true, defs(5.0, 2.0)));
    assert!(!shop.post_sale(fourcc(b"i001"), false, defs(5.0, 2.0)));

    // OnEvent：进度非 0 不补货；进度 0 则 +1；满上限则 cancel。
    let mut shop = ShopStock::new();
    shop.slots[0] = ShopSlot {
        item_id: fourcc(b"i001"),
        stock: 0.0,
        stock_max: 3.0,
        flags: SLOT_FLAG_SOLD_OUT,
        restock_armed: true,
        restock_remaining: 1.0,
        restock_progress: 0.5,
        ..ShopSlot::default()
    };
    assert!(shop.on_event(0, None, defs(3.0, 2.0)));
    assert_eq!(shop.slots[0].stock, 0.0, "进度 ≠ 0 不补货");
    shop.slots[0].restock_progress = 0.0;
    assert!(shop.on_event(0, None, defs(3.0, 2.0)));
    assert_eq!(shop.slots[0].stock, 1.0);
    assert!(!shop.slots[0].is_sold_out());
    // 起计时到点：token 缺 → 无动作；有 → 值 := 1.0。
    assert!(shop.on_event(0x000d_01c1, None, defs(3.0, 2.0)));
    assert_eq!(shop.slots[0].stock, 1.0);
    shop.slots[0].stock = 0.0;
    assert!(shop.on_event(0x000d_01c1, Some(0), defs(3.0, 2.0)));
    assert_eq!(shop.slots[0].stock, 1.0);
}

#[test]
fn i9_sell_gate_order_codes_and_afford() {
    let mut shop = ShopStock::new();
    shop.add_item_to_stock(fourcc(b"i001"), 2, 5, defs(5.0, 2.0));
    let base = SellGateInput {
        item_id: fourcc(b"i001"),
        item_known: true,
        player_idx: 0,
        enu_present: true,
        registered: true,
        afford: 0,
        can_add: 0,
    };
    assert_eq!(sell_gate(&shop, &base), 0);
    assert_eq!(
        sell_gate(&shop, &SellGateInput { item_id: 0, ..base }),
        SELL_ERR_NO_SUCH_ITEM
    );
    assert_eq!(
        sell_gate(
            &shop,
            &SellGateInput {
                item_known: false,
                ..base
            }
        ),
        SELL_ERR_NO_SUCH_ITEM
    );
    // 4）起计时中先于库存判定。
    shop.slots[0].restock_armed = true;
    shop.slots[0].restock_progress = 2.0e-07;
    shop.slots[0].stock = 0.0;
    assert_eq!(sell_gate(&shop, &base), SELL_ERR_RESTOCKING);
    // 5）售罄（阈下 1 ulp → 0x58；恰等通过）。
    shop.slots[0].restock_progress = 0.0;
    assert_eq!(sell_gate(&shop, &base), SELL_ERR_OUT_OF_STOCK);
    shop.slots[0].stock = 0.001;
    assert_ne!(sell_gate(&shop, &base), SELL_ERR_OUT_OF_STOCK);
    // 6）未登记先于验价（V4m「未登记 ∧ 买不起 → 0x40」）。
    assert_eq!(
        sell_gate(
            &shop,
            &SellGateInput {
                registered: false,
                afford: 0x08,
                ..base
            }
        ),
        SELL_ERR_NOT_REGISTERED
    );
    assert_eq!(
        sell_gate(
            &shop,
            &SellGateInput {
                afford: 0x09,
                ..base
            }
        ),
        0x09
    );
    // 7）可入包码直透（满包 0x11）。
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
    // 无 enu → 跳过登记门。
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

    // 验价：资源 ×10 存储、有符号除 10、金先判。
    assert_eq!(can_afford_item(250, 100, 20, 10), 0);
    assert_eq!(can_afford_item(190, 100, 20, 10), 0x08);
    assert_eq!(can_afford_item(50, 40, 5, 5), 0x09);
    assert_eq!(can_afford_item(50, 50, 5, 5), 0);
}

#[test]
fn i9_purchase_core_plan() {
    let mut shop = ShopStock::new();
    shop.add_item_to_stock(fourcc(b"i001"), 2, 5, defs(5.0, 2.0));
    let gate = SaleRangeInput {
        selector: 0,
        target_owner_slot: 0,
        range: 0.0,
        searcher_present: true,
        search_hit: true,
        filter_ok: true,
    };
    let input = PurchaseInput {
        key: fourcc(b"i001") as i32,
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
    assert_eq!(
        (plan.deduct_gold, plan.deduct_lumber),
        (250, 40),
        "先金后木"
    );
    assert!(plan.create_item && plan.add_to_inventory && plan.post_sale);
    assert_eq!(plan.order, None, "ItemSaleAggroRange=0 → 门恒开");
    // 事件键 → 转 OnEvent（本面 None）。
    assert!(purchase_plan(&shop, &PurchaseInput { key: 3, ..input }).is_none());
    assert!(purchase_plan(
        &shop,
        &PurchaseInput {
            key: 0x000d_01c1,
            ..input
        }
    )
    .is_none());
    // 查无 / 买家缺席 / 买不起 → 返 0。
    assert!(purchase_plan(
        &shop,
        &PurchaseInput {
            key: 0x7fff,
            ..input
        }
    )
    .is_none());
    assert!(purchase_plan(
        &shop,
        &PurchaseInput {
            buyer_present: false,
            ..input
        }
    )
    .is_none());
    assert!(purchase_plan(
        &shop,
        &PurchaseInput {
            afford: 0x08,
            ..input
        }
    )
    .is_none());
    // Y8：满包 0x11 → 不入包但扣资源/建物/售后照做。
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
fn i9_slot_and_all_stock_ops() {
    let mut shop = ShopStock::new();
    for i in 0..12 {
        shop.slots[i].item_id = i as u32 + 1;
        shop.slots[i].age = i as u32;
        shop.slots[i].stock = 3.0;
        shop.slots[i].stock_max = 5.0;
        shop.slots[i].flags = SLOT_FLAG_SOLD_OUT;
        shop.slots[i].restock_armed = true;
    }
    shop.set_item_type_slots(5);
    assert_eq!(shop.count_47c, 5);
    assert_eq!(shop.slots[4].item_id, 5, "存活槽不动");
    for i in 5..12 {
        assert_eq!(shop.slots[i].item_id, 0);
        assert_eq!(shop.slots[i].flags, 0);
        assert!(!shop.slots[i].restock_armed);
        assert_eq!(shop.slots[i].age, 12, "最大年龄 + 1");
    }
    // -1 / 0x7fffffff → 夹到 11（无符号比较）。
    shop.set_item_type_slots(-1);
    assert_eq!(shop.count_47c, 11);

    // RemoveItemFromStock：自槽 0 首个同 id，值不动。
    let mut shop = ShopStock::new();
    shop.slots[0].item_id = 7;
    shop.slots[1].item_id = 7;
    shop.slots[1].stock = 4.0;
    assert!(shop.remove_item_from_stock(7));
    assert_eq!((shop.slots[0].item_id, shop.slots[1].item_id), (0, 7));
    assert_eq!(shop.slots[1].stock, 4.0);
    assert!(!shop.remove_item_from_stock(0));

    // 全店操作（枚举器逐店回调）：itemId==0 或查无不枚举。
    let mut db = ItemDb::new();
    db.insert(stats(b"i001", 0, 1));
    let mut shops = vec![ShopStock::new(), ShopStock::new()];
    AllStockOp::Add {
        item_id: fourcc(b"i001"),
        cur: 2,
        max: 5,
    }
    .apply(&mut shops[0], &db);
    assert_eq!(shops[0].slots[0].item_id, fourcc(b"i001"));
    AllStockOp::Add {
        item_id: 0,
        cur: 2,
        max: 5,
    }
    .apply(&mut shops[1], &db);
    assert_eq!(shops[1].slots[0].item_id, 0, "itemId==0 不枚举");
    AllStockOp::Remove {
        item_id: fourcc(b"i001"),
    }
    .apply(&mut shops[0], &db);
    assert_eq!(shops[0].slots[0].item_id, 0);
}

// ===== I13/I14/I15：距离门、顾客选择、买家查找 =====

#[test]
fn i13_sale_range_gate_rules() {
    let ok = SaleRangeInput {
        selector: 1,
        target_owner_slot: 12,
        range: 600.0,
        searcher_present: false,
        search_hit: true,
        filter_ok: true,
    };
    assert_eq!(sale_range_gate(&ok), Some(ORDER_APPROACH_SHOP));
    assert_eq!(
        sale_range_gate(&SaleRangeInput {
            target_owner_slot: 3,
            ..ok
        }),
        None,
        "1–11 号玩家所属直接返回 0"
    );
    for sel in [3, -1, 10] {
        assert_eq!(
            sale_range_gate(&SaleRangeInput {
                selector: sel,
                ..ok
            }),
            None
        );
    }
    assert_eq!(sale_range_gate(&SaleRangeInput { range: 0.0, ..ok }), None);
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
}

#[test]
fn i14_service_mask_and_pick_buyer() {
    assert!(!service_mask(0x80, 0));
    assert!(!service_mask(0x180, 1));
    assert!(service_mask(0x8000_0000, 0));
    assert!(service_mask(0, 11));
    let probes = ErrorCodeProbes {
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
    let base = PickBuyerInput {
        buyer_present: true,
        buyer_rawcode_first: b'A',
        buyer_flag_5c_31: true,
        ability_flags_20: 0,
        player_idx: 0,
        error: probes,
    };
    assert_eq!(pick_buyer(&base), BuyerPick::Submit);
    assert_eq!(
        pick_buyer(&PickBuyerInput {
            ability_flags_20: 0x80,
            ..base
        }),
        BuyerPick::AlreadyServed
    );
    assert_eq!(
        pick_buyer(&PickBuyerInput {
            buyer_flag_5c_31: false,
            ..base
        }),
        BuyerPick::NotShopTarget
    );
    assert_eq!(
        pick_buyer(&PickBuyerInput {
            buyer_rawcode_first: b'[',
            ..base
        }),
        BuyerPick::Submit,
        "非 'A'..='Z' → 兜底"
    );
    // 报错码：0x52 中止。
    let err = ErrorCodeProbes {
        fd4e0: false,
        ..probes
    };
    assert_eq!(
        pick_buyer(&PickBuyerInput {
            buyer_present: false,
            error: err,
            ..base
        }),
        BuyerPick::Error(0x52)
    );
    // 报错码表全序。
    assert_eq!(error_code(&probes), 0);
    let cases: [(ErrorCodeProbes, u8); 8] = [
        (
            ErrorCodeProbes {
                owner_slot: 12,
                ..probes
            },
            0xdd,
        ),
        (
            ErrorCodeProbes {
                fd4e0: false,
                ..probes
            },
            0x52,
        ),
        (
            ErrorCodeProbes {
                flag_248_200: true,
                ..probes
            },
            0x8d,
        ),
        (
            ErrorCodeProbes {
                flag_5c_31: true,
                ..probes
            },
            0xa2,
        ),
        (
            ErrorCodeProbes {
                flag_20_1: true,
                ..probes
            },
            0xaa,
        ),
        (
            ErrorCodeProbes {
                f1e7af0: false,
                ..probes
            },
            0x72,
        ),
        (
            ErrorCodeProbes {
                f6518d0: false,
                ..probes
            },
            0x13,
        ),
        (
            ErrorCodeProbes {
                inv_3c: 1,
                ..probes
            },
            0xd9,
        ),
    ];
    for (p, want) in cases {
        assert_eq!(error_code(&p), want);
    }
}

#[test]
fn i15_get_buyer_direct_fallback_scope() {
    let mut slots = [BuyerSlot::default(); 12];
    slots[2] = BuyerSlot {
        handle_present: true,
        unit: Some(0x100),
        registered_here: true,
        cannot_take: false,
    };
    assert_eq!(
        get_buyer(&slots, 2, true, false, false),
        0x100,
        "直取 +0xc0 槽表"
    );
    assert_eq!(
        get_buyer(&slots, 12, true, false, false),
        0,
        "playerIdx>=12 → 0"
    );
    assert_eq!(get_buyer(&slots, 5, true, false, false), 0x100, "回退臂");
    assert_eq!(get_buyer(&slots, 5, false, false, false), 0, "a1==0 不回退");
    assert_eq!(
        get_buyer(&slots, 5, true, true, true),
        0,
        "a2 且买家能收 → 跳过"
    );
    slots[2].cannot_take = true;
    assert_eq!(get_buyer(&slots, 5, true, true, true), 0x100);
    slots[2].registered_here = false;
    assert_eq!(get_buyer(&slots, 5, true, false, false), 0, "未登记跳过");
}

// ===== I10/I11/I17：实例装载、三谓词、初始化写域 =====

#[test]
fn i10_init_from_type_seven_bit_mask_and_cooldown() {
    let pack = InitPack {
        uses_5c: 3,
        life_58: 12.5,
        f60: 1,
        f64: 0,
        f68: 1,
        f6c: 0,
        f70: 1,
        f74: 1,
        abil_list_78: vec![0x4131_6e75],
    };
    let stats = ItemStats {
        cooldown_id: fourcc(b"Adef"),
        ..ItemStats::default()
    };
    let out = init_from_type(&pack, Some(&stats));
    assert_eq!(
        out.flags_20,
        0x2000 | 0x0800 | 0x0400 | 0x0200,
        "0x0040/0x0080 因 f64/f6c==0 不置"
    );
    assert_eq!(out.charges_84, 3, "charges = [+0x5c]");
    assert_eq!(out.life_74, 12.5, "life = [+0x58]");
    assert_eq!(out.abil_list_88.len(), 1);
    assert_eq!(out.cooldown_id, fourcc(b"Adef"), "[node+0x70]");
    // uses == 0 → 0x1000。
    let out = init_from_type(
        &InitPack {
            uses_5c: 0,
            ..InitPack::default()
        },
        None,
    );
    assert_eq!(out.flags_20, 0x1000);
    assert_eq!(out.cooldown_id, 0, "查无 → 0");
}

#[test]
fn i11_ainv_three_predicates() {
    let mut inv = AbilityInventory::new(6, 6.0);
    assert!(!inv.is_full());
    for i in 0..6 {
        inv.put(i, 0x1000 + i as i32);
    }
    assert!(inv.is_full(), "已占槽 == 总容量");
    // CanPowerup：`[+0x50]` 层 DataC 非零。
    assert!(!ainv_can_powerup(0.0));
    assert!(ainv_can_powerup(1.0));
    // FUN_6f6528a0：库存存在 ∧ 未禁用 ∧ DataC 非零。
    assert!(unit_can_use_inv(Some(&inv), 0, 1.0));
    assert!(!unit_can_use_inv(Some(&inv), 1, 1.0));
    assert!(!unit_can_use_inv(Some(&inv), 0, 0.0));
    assert!(!unit_can_use_inv(None, 0, 1.0));
}

#[test]
fn i11_column_flags_only_powerup() {
    let mut s = ItemStats::default();
    assert_eq!(column_flags(&s), 0);
    s.powerup = true;
    assert_eq!(column_flags(&s), ITEM_FLAG_POWERUP);
    assert_ne!(ITEM_FLAG_POWERUP, ITEM_FLAG_USABLE);
    // `usable` 列未进 ItemStats（U-I16 残余）——`ITEM_FLAG_USABLE` 不被本出口并位。
    assert_eq!(column_flags(&s) & ITEM_FLAG_USABLE, 0);
}

// ===== JASS 桥 e2e（9 名新 native） =====

#[test]
fn jass_bridge_shop_and_pool_natives_e2e() {
    let int_s = |v: i32| Slot {
        kind: slot_kind::INTEGER,
        value: v,
    };
    let real_s = |f: f32| Slot {
        kind: slot_kind::REAL,
        value: f.to_bits() as i32,
    };
    let h_s = |h: i32| Slot {
        kind: slot_kind::HANDLE,
        value: h,
    };
    let mut core = TickExecCore::default();
    let _ = core.domain_tables().item_db.insert(stats(b"i001", 0, 2));
    let _ = core.domain_tables().item_db.insert(stats(b"i002", 1, 2));

    // CreateItemPool / DestroyItemPool（U-I13）。
    let pool = core.try_call("CreateItemPool", &[]).unwrap().value;
    assert_ne!(pool, 0);
    core.try_call(
        "ItemPoolAddItemType",
        &[h_s(pool), int_s(fourcc(b"i001") as i32), real_s(7.0)],
    )
    .unwrap();
    core.try_call(
        "ItemPoolAddItemType",
        &[h_s(pool), int_s(fourcc(b"i002") as i32), real_s(3.0)],
    )
    .unwrap();
    assert_eq!(core.item_pools().len(), 1);

    // PlaceRandomItem：空池/坏句柄 → 0 且不抽随机数。
    assert_eq!(
        core.try_call("PlaceRandomItem", &[h_s(0), real_s(0.0), real_s(0.0)])
            .unwrap()
            .value,
        0
    );
    // 有池：域表 RNG 字驱动阈值 → 建物 → 返句柄。
    core.domain_tables().push_rand(0x0059_9999);
    let item = core
        .try_call("PlaceRandomItem", &[h_s(pool), real_s(10.0), real_s(20.0)])
        .unwrap()
        .value;
    assert_ne!(item, 0);
    assert_eq!(
        core.try_call("GetItemTypeId", &[h_s(item)]).unwrap().value,
        fourcc(b"i001") as i32
    );
    assert_eq!(
        core.try_call("GetItemX", &[h_s(item)]).unwrap().value,
        10.0f32.to_bits() as i32
    );

    // ChooseRandomItem (I)I：ANY + L2 → 两候选；rand 端点定序。
    core.domain_tables().push_rand(0);
    assert_eq!(
        core.try_call("ChooseRandomItem", &[int_s(2)])
            .unwrap()
            .value,
        fourcc(b"i001") as i32
    );
    core.domain_tables().push_rand(0xffff_ffff);
    assert_eq!(
        core.try_call("ChooseRandomItem", &[int_s(2)])
            .unwrap()
            .value,
        fourcc(b"i002") as i32
    );
    // 空集 → 0（且照常消费随机字）。
    assert_eq!(
        core.try_call("ChooseRandomItem", &[int_s(9)])
            .unwrap()
            .value,
        0
    );
    // ChooseRandomItemEx：实参原样透传（具体类 1 → i002）。
    assert_eq!(
        core.try_call("ChooseRandomItemEx", &[int_s(1), int_s(2)])
            .unwrap()
            .value,
        fourcc(b"i002") as i32
    );

    // 商店四名（店主句柄 → 'Asid' 实例；本面按句柄惰性建店）。
    let shop_unit = 0x0BAD_0001;
    core.try_call("SetItemTypeSlots", &[h_s(shop_unit), int_s(11)])
        .unwrap();
    assert_eq!(
        core.domain_tables_ref().shop(shop_unit).unwrap().count_47c,
        11
    );
    core.try_call(
        "AddItemToStock",
        &[
            h_s(shop_unit),
            int_s(fourcc(b"i001") as i32),
            int_s(5),
            int_s(0),
        ],
    )
    .unwrap();
    let shop = core.domain_tables_ref().shop(shop_unit).unwrap();
    // 落槽由计数 11 + 年龄最大者决定（本面为槽 11），断言「某槽即该物且值被夹」。
    assert!(
        shop.slots
            .iter()
            .any(|s| s.item_id == fourcc(b"i001") && s.stock == 3.0),
        "max==0 → 默认上限 3 并夹取"
    );
    // 查无物品 → 不落槽。
    core.try_call(
        "AddItemToStock",
        &[h_s(0x0BAD_0002), int_s(0x7fff_ffff), int_s(1), int_s(1)],
    )
    .unwrap();
    assert_eq!(core.domain_tables_ref().shops.len(), 1, "查无不建店");
    // 全店补齐 / 移除。
    assert_eq!(
        core.shop_add_item_to_all_stock(fourcc(b"i001") as i32, 1, 5),
        1
    );
    assert_eq!(
        core.shop_remove_item_from_all_stock(fourcc(b"i001") as i32),
        1
    );
    // DestroyItemPool 幂等。
    core.try_call("DestroyItemPool", &[h_s(pool)]).unwrap();
    assert!(core.item_pools().is_empty());
    core.try_call("DestroyItemPool", &[h_s(pool)]).unwrap();
}
