//! E-0309 增补五 I20–I24 余项验收（真实 native 分派路径）。
//!
//! 覆盖：跨单位转移（原持有者剥离→PICKUP/DROP 事件序）、无效槽位与地面残留、
//! 库存满门与激活失败回滚（U-I6 注入面）、掉落/使用六名的订单前置门与下发单号、
//! 事件读值（`GetOrderTargetItem`/`GetSoldItem`）、矩形枚举的过滤/跳过已持有/
//! 嵌套槽恢复（格网遍历序沿留 `U-I20`）、商店库存移除。
//!
//! 激活失败回滚面：native 桥的 `CanAddProbes` 固定注入 `powerup_vt98_error=false`
//! （U-I6 未证的 `vt+0x98` 体），失败分支经 [`unit_add_item`] 的原语级注入验证
//! （与桥同一函数体，仅探针位不同）。

use super::*;

use war3::jass::slot_kind;
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::TickExecCore;
use war3::world_runtime::item::inventory::{
    unit_add_item, AddItemOutcome, CanAddProbes, ItemEventRecord, ItemEventSink,
    CAN_ADD_POWERUP_DISABLED,
};
use war3::world_runtime::item::inventory::{ITEM_DEFAULT_ORDER_ID, ORDER_DROP_ITEM_POINT};
use war3::world_runtime::item::slk::ItemStats;
use war3::world_runtime::item::{
    ItemEventKind, ItemState, ITEM_FLAG_PICKED_UP_ONCE, ITEM_FLAG_POWERUP, SELL_EVENT_PLAYER_PAWN,
    SELL_EVENT_PLAYER_SELL, SELL_EVENT_UNIT_PAWN, SELL_EVENT_UNIT_SELL,
};
use war3::world_runtime::spell::command_bar::RegisterArgs;
use war3::world_runtime::spell::order_getters::OrderEventCtx;

// ===== 桥调用辅助 =====

fn int_s(v: i32) -> Slot {
    Slot {
        kind: slot_kind::INTEGER,
        value: v,
    }
}

fn real_s(v: f32) -> Slot {
    Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    }
}

fn h_s(h: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: h,
    }
}

fn call(core: &mut TickExecCore, name: &str, args: &[Slot]) -> i32 {
    core.try_call(name, args)
        .unwrap_or_else(|e| panic!("{name} 应有臂：{e:?}"))
        .value
}

/// 最小 `ItemData.slk`（物品类型 'aiab' 的 abilList='AIab'；与 integration 同源）。
fn mini_item_data() -> war3::world_runtime::item::slk::ItemDataSlk<'static> {
    const SLK: &[u8] = b"ID;PWXL;N;E\r\nB;X2;Y2;D0\r\nC;X1;Y1;K\"itemID\"\r\nC;X2;Y1;K\"abilList\"\r\nC;X1;Y2;K\"aiab\"\r\nC;X2;Y2;K\"AIab\"\r\nE\r\n";
    war3::world_runtime::item::slk::ItemDataSlk::parse(SLK).expect("parse mini ItemData.slk")
}

fn create_unit(core: &mut TickExecCore, player: i32, x: f32, y: f32) -> i32 {
    let p = call(core, "Player", &[int_s(player)]);
    call(
        core,
        "CreateUnit",
        &[
            h_s(p),
            int_s(fourcc(b"Hamg") as i32),
            real_s(x),
            real_s(y),
            real_s(0.0),
        ],
    )
}

/// 单位持有物品的槽位（`AInv_GetSlot` 顺序扫描）。
fn slot_holding(core: &TickExecCore, unit: i32, item: i32) -> Option<u32> {
    let inv = core.units()[&unit].inventory.as_ref().expect("库存");
    inv.hit_index(item)
}

fn orders_of(core: &TickExecCore, unit: i32) -> Vec<i32> {
    core.units()[&unit]
        .immediate_orders
        .iter()
        .map(|(id, _)| *id)
        .collect()
}

fn stats(id: &[u8; 4], level: i32) -> ItemStats {
    ItemStats {
        item_id: fourcc(id),
        level_key_a: level,
        level_key_b: level,
        stock_max: 3.0,
        stock_regen: 5.0,
        stock_start: 0.0,
        filter_a: 1,
        filter_b: 1,
        ..ItemStats::default()
    }
}

// ===== I20：跨单位转移（剥离原活持有者→DROP/PICKUP 事件对） =====

#[test]
fn i20_cross_unit_transfer_strips_owner_and_emits_event_pair() {
    let mut core = TickExecCore::new();
    core.install_item_data(&mini_item_data());
    let a = create_unit(&mut core, 0, 100.0, 200.0);
    let b = create_unit(&mut core, 1, 300.0, 400.0);
    assert!(core.unit_attach_inventory(a, AbilityInventory::new(6, 6.0)));
    assert!(core.unit_attach_inventory(b, AbilityInventory::new(6, 6.0)));
    assert!(!core.unit_attach_inventory(0x7fff_0000, AbilityInventory::new(6, 6.0)));

    let it = call(
        &mut core,
        "UnitAddItemById",
        &[h_s(a), int_s(fourcc(b"aiab") as i32)],
    );
    assert_ne!(it, 0, "A 拾取成功");
    assert_eq!(core.items()[&it].owner_8c, Some(a));
    assert_eq!(slot_holding(&core, a, it), Some(0));
    assert_eq!(call(&mut core, "UnitHasItem", &[h_s(a), h_s(it)]), 1);

    // 跨单位转移：门（HasInventory ∧ CanAddItem）→ 剥离 A → 入 B 首空槽。
    let events_before = core.item_events().len();
    assert_eq!(call(&mut core, "UnitAddItem", &[h_s(b), h_s(it)]), 1);
    assert_eq!(core.items()[&it].owner_8c, Some(b));
    assert_eq!(slot_holding(&core, a, it), None, "A 槽已空");
    assert_eq!(slot_holding(&core, b, it), Some(0), "B 首空槽");
    assert_eq!(call(&mut core, "UnitHasItem", &[h_s(a), h_s(it)]), 0);
    assert_eq!(call(&mut core, "UnitHasItem", &[h_s(b), h_s(it)]), 1);
    // 物品停留 A 的落地位置（剥离链=`Unit_RemoveItem` 落单位位置；转移不搬 B 坐标）。
    assert_eq!((core.items()[&it].x, core.items()[&it].y), (100.0, 200.0));

    let tail: Vec<(ItemEventKind, i32, i32)> = core.item_events()[events_before..]
        .iter()
        .map(|r| (r.kind, r.unit, r.item))
        .collect();
    assert_eq!(
        tail,
        vec![(ItemEventKind::Drop, a, it), (ItemEventKind::Pickup, b, it)],
        "剥离发 DROP(A) 后入槽发 PICKUP(B)"
    );
    assert_eq!(
        core.item_events()[events_before].keys,
        [0x80230, 0x80255],
        "DROP 键序＝玩家键先、单位键后"
    );

    // 无库存单位：门拒（0x12），物品不动。
    let c = create_unit(&mut core, 0, 0.0, 0.0);
    assert_eq!(call(&mut core, "UnitAddItem", &[h_s(c), h_s(it)]), 0);
    assert_eq!(core.items()[&it].owner_8c, Some(b));
    // 死亡位（+0x5c bit8）：门拒（0x98），物品不动。
    core.set_unit_flags_5c(a, 0x100);
    assert_eq!(call(&mut core, "UnitAddItem", &[h_s(a), h_s(it)]), 0);
    core.set_unit_flags_5c(a, 0);
    assert_eq!(core.items()[&it].owner_8c, Some(b));
    // 无效物品句柄：0。
    assert_eq!(call(&mut core, "UnitAddItem", &[h_s(a), h_s(0)]), 0);
}

// ===== I20：原持有者＝目标单位（外壳无异同比较——先剥离再入首空槽） =====

#[test]
fn i20_same_holder_readd_strips_first_then_restores() {
    let mut core = TickExecCore::new();
    core.install_item_data(&mini_item_data());
    let a = create_unit(&mut core, 0, 100.0, 200.0);
    assert!(core.unit_attach_inventory(a, AbilityInventory::new(6, 6.0)));
    // `UnitAddItemToSlotById` 返布尔面；句柄经 `UnitItemInSlot` 取。
    let mut add_at = |core: &mut TickExecCore, slot: i32| {
        assert_eq!(
            call(
                core,
                "UnitAddItemToSlotById",
                &[h_s(a), int_s(fourcc(b"aiab") as i32), int_s(slot)]
            ),
            1,
            "指定槽 {slot} 入包"
        );
        call(core, "UnitItemInSlot", &[h_s(a), int_s(slot)])
    };
    // 槽 1＝X、槽 3＝Y（槽 0／2 留空）。
    let (x, y) = (add_at(&mut core, 1), add_at(&mut core, 3));
    assert_ne!((x, y), (0, 0), "X/Y 指定槽入包");
    assert_eq!(
        (slot_holding(&core, a, x), slot_holding(&core, a, y)),
        (Some(1), Some(3))
    );

    // `UnitAddItem(a, X)`：X 的原活持有者就是 a——外壳条件只有 `ref != 0 ∧
    // IsLiveAgile(ref)`，仍先 `Unit_RemoveItem`（发 DROP）再 `Unit_AddItem` 入首空槽
    // （发 PICKUP）；原槽清空，不在第二个槽重复写同一物品。
    let events_before = core.item_events().len();
    assert_eq!(call(&mut core, "UnitAddItem", &[h_s(a), h_s(x)]), 1);
    assert_eq!(
        slot_holding(&core, a, x),
        Some(0),
        "X 落首空槽 0（非原槽 1）"
    );
    assert_eq!(
        call(&mut core, "UnitItemInSlot", &[h_s(a), int_s(1)]),
        0,
        "原槽 1 已空"
    );
    assert_eq!(
        call(&mut core, "UnitItemInSlot", &[h_s(a), int_s(2)]),
        0,
        "无第二个槽引用 X"
    );
    assert_eq!(slot_holding(&core, a, y), Some(3), "Y 不动");
    let tail: Vec<(ItemEventKind, i32, i32)> = core.item_events()[events_before..]
        .iter()
        .map(|r| (r.kind, r.unit, r.item))
        .collect();
    assert_eq!(
        tail,
        vec![(ItemEventKind::Drop, a, x), (ItemEventKind::Pickup, a, x)],
        "同持有者再入包＝DROP 后 PICKUP"
    );

    // 满包同持有者再入包：剥离腾出的槽即首空槽——仍成功（非满库拒），包仍满。
    for slot in [1, 2, 4, 5] {
        assert_ne!(add_at(&mut core, slot), 0, "槽 {slot} 填满");
    }
    let full = |core: &TickExecCore| {
        core.units()[&a]
            .inventory
            .as_ref()
            .is_some_and(|inv| inv.is_full())
    };
    assert!(full(&core), "六格已满");
    let events_before = core.item_events().len();
    assert_eq!(
        call(&mut core, "UnitAddItem", &[h_s(a), h_s(y)]),
        1,
        "满包同持有者再入包：先剥离腾槽"
    );
    assert_eq!(
        slot_holding(&core, a, y),
        Some(3),
        "剥离腾出的槽 3 即首空槽"
    );
    assert!(full(&core), "仍满包");
    let tail: Vec<(ItemEventKind, i32, i32)> = core.item_events()[events_before..]
        .iter()
        .map(|r| (r.kind, r.unit, r.item))
        .collect();
    assert_eq!(
        tail,
        vec![(ItemEventKind::Drop, a, y), (ItemEventKind::Pickup, a, y)],
        "满包再入包同序"
    );
}

// ===== I20：槽位面（指定槽/无效槽/占用槽→地面残留）＋移除两路 =====

#[test]
fn i20_slot_natives_invalid_slot_leaves_item_on_ground() {
    let mut core = TickExecCore::new();
    core.install_item_data(&mini_item_data());
    let a = create_unit(&mut core, 0, 50.0, 60.0);
    assert!(core.unit_attach_inventory(a, AbilityInventory::new(6, 6.0)));

    // 指定槽 2 入槽。
    assert_eq!(
        call(
            &mut core,
            "UnitAddItemToSlotById",
            &[h_s(a), int_s(fourcc(b"aiab") as i32), int_s(2)]
        ),
        1
    );
    let it = call(&mut core, "UnitItemInSlot", &[h_s(a), int_s(2)]);
    assert_ne!(it, 0);
    assert_eq!(core.items()[&it].owner_8c, Some(a));
    assert_eq!(slot_holding(&core, a, it), Some(2));

    // slot == size（6）：内层 `AInv_AddToSlot` 有符号门拒 → false；物品先造后弃
    // 留地面（创建先于库存门，E-0253 字面）。
    let count_before = core.items().len();
    assert_eq!(
        call(
            &mut core,
            "UnitAddItemToSlotById",
            &[h_s(a), int_s(fourcc(b"aiab") as i32), int_s(6)]
        ),
        0
    );
    assert_eq!(core.items().len(), count_before + 1);
    let fresh = *core.items().keys().next_back().unwrap();
    assert_eq!(core.items()[&fresh].owner_8c, None, "门失败＝地面物品");
    assert_eq!(
        (core.items()[&fresh].x, core.items()[&fresh].y),
        (50.0, 60.0)
    );
    // slot == -1（负数槽怪癖）：同样拒、零槽写。
    assert_eq!(
        call(
            &mut core,
            "UnitAddItemToSlotById",
            &[h_s(a), int_s(fourcc(b"aiab") as i32), int_s(-1)]
        ),
        0
    );
    assert_eq!(core.items().len(), count_before + 2);
    // 占用槽：拒。
    assert_eq!(
        call(
            &mut core,
            "UnitAddItemToSlotById",
            &[h_s(a), int_s(fourcc(b"aiab") as i32), int_s(2)]
        ),
        0
    );
    // 越界读侧：无符号 → 0。
    assert_eq!(call(&mut core, "UnitItemInSlot", &[h_s(a), int_s(-1)]), 0);
    assert_eq!(call(&mut core, "UnitItemInSlot", &[h_s(a), int_s(6)]), 0);

    // 槽移除：返句柄→落地；再取同槽=0。
    assert_eq!(
        call(&mut core, "UnitRemoveItemFromSlot", &[h_s(a), int_s(2)]),
        it
    );
    assert_eq!(core.items()[&it].owner_8c, None);
    assert_eq!(call(&mut core, "UnitHasItem", &[h_s(a), h_s(it)]), 0);
    assert_eq!(
        call(&mut core, "UnitRemoveItemFromSlot", &[h_s(a), int_s(2)]),
        0
    );

    // UnitRemoveItem（void）：持有中→落地；不持有→静默零变更。
    let it2 = call(
        &mut core,
        "UnitAddItemById",
        &[h_s(a), int_s(fourcc(b"aiab") as i32)],
    );
    assert_ne!(it2, 0);
    call(&mut core, "UnitRemoveItem", &[h_s(a), h_s(it2)]);
    assert_eq!(core.items()[&it2].owner_8c, None);
    assert_eq!(call(&mut core, "UnitHasItem", &[h_s(a), h_s(it2)]), 0);
    call(&mut core, "UnitRemoveItem", &[h_s(a), h_s(it2)]);
    assert_eq!(core.items()[&it2].owner_8c, None);

    // SetItemPosition：活持有者先剥离再落点。
    let it3 = call(
        &mut core,
        "UnitAddItemById",
        &[h_s(a), int_s(fourcc(b"aiab") as i32)],
    );
    assert_ne!(it3, 0);
    call(
        &mut core,
        "SetItemPosition",
        &[h_s(it3), real_s(11.0), real_s(22.0)],
    );
    assert_eq!(core.items()[&it3].owner_8c, None);
    assert_eq!((core.items()[&it3].x, core.items()[&it3].y), (11.0, 22.0));
    assert_eq!(call(&mut core, "UnitHasItem", &[h_s(a), h_s(it3)]), 0);
}

// ===== I20：满库存门（创建先于门→地面残物）＋激活失败回滚（U-I6 注入） =====

#[test]
fn i20_full_inventory_gate_and_powerup_rollback() {
    let mut core = TickExecCore::new();
    core.install_item_data(&mini_item_data());
    let a = create_unit(&mut core, 0, 0.0, 0.0);
    assert!(core.unit_attach_inventory(a, AbilityInventory::new(6, 6.0)));
    for slot in 0..6 {
        assert_eq!(
            call(
                &mut core,
                "UnitAddItemToSlotById",
                &[h_s(a), int_s(fourcc(b"aiab") as i32), int_s(slot)]
            ),
            1,
            "槽 {slot} 填满"
        );
    }
    let count_before = core.items().len();
    // Unit_AddItem 的 `AInv_AddItem` 找不到空槽 → 0x11；物品留地面且带 pickedUpOnce。
    assert_eq!(
        call(
            &mut core,
            "UnitAddItemById",
            &[h_s(a), int_s(fourcc(b"aiab") as i32)]
        ),
        0
    );
    assert_eq!(core.items().len(), count_before + 1);
    let fresh = *core.items().keys().next_back().unwrap();
    assert_eq!(core.items()[&fresh].owner_8c, None);
    assert_ne!(
        core.items()[&fresh].flags_20 & ITEM_FLAG_PICKED_UP_ONCE,
        0,
        "Unit_AddItem 前 |=0x100"
    );

    // 激活失败回滚：powerup 即用 `vt+0x98 != 0` → 倒序卸载、清持有者、不销毁、
    // 不发 PICKUP（[`unit_add_item`] 与桥同一函数体，仅探针位注入）。
    let mut item = ItemState::new(fourcc(b"aiab"), 0.0, 0.0);
    item.flags_20 |= ITEM_FLAG_POWERUP;
    item.abil_list = "AIab".to_string();
    let mut inv = AbilityInventory::new(6, 6.0).with_data_c(1.0);
    let mut sink = Log::default();
    let fail = CanAddProbes {
        can_carry_6528a0: true,
        ainv_can_powerup: true,
        ainv_is_full: false,
        powerup_vt98_error: true,
    };
    let out = unit_add_item(
        &mut inv, 0, 0x7000, 0x9000, &mut item, 1, 0, &fail, &mut sink,
    );
    assert_eq!(out, Ok(AddItemOutcome::PowerupFailed));
    assert_eq!(item.owner_8c, None, "失败清 [item+0x8c]");
    assert_eq!(item.ability_count_98, 0, "倒序卸载全部能力");
    assert!(!item.destroyed, "失败不销毁");
    assert!(inv.is_empty(), "不入槽");
    assert!(sink.0.is_empty(), "失败不发 PICKUP");

    // 成功面：即用→发 PICKUP→销毁。
    let mut item = item;
    let okp = CanAddProbes {
        powerup_vt98_error: false,
        ..fail
    };
    let mut sink = Log::default();
    let out = unit_add_item(
        &mut inv, 0, 0x7000, 0x9000, &mut item, 1, 0, &okp, &mut sink,
    );
    assert_eq!(out, Ok(AddItemOutcome::PowerupUsed));
    assert!(item.destroyed);
    assert_eq!(sink.0.len(), 1);
    assert_eq!(sink.0[0].kind, ItemEventKind::Pickup);

    // AInv DataC==0：powerup 前置门拒（0xd6），零激活零事件。
    let mut item = ItemState::new(fourcc(b"aiab"), 0.0, 0.0);
    item.flags_20 |= ITEM_FLAG_POWERUP;
    let disabled = CanAddProbes {
        ainv_can_powerup: false,
        ..okp
    };
    let mut sink = Log::default();
    let out = unit_add_item(
        &mut AbilityInventory::new(6, 6.0),
        0,
        0x7000,
        0x9000,
        &mut item,
        1,
        0,
        &disabled,
        &mut sink,
    );
    assert_eq!(out, Err(CAN_ADD_POWERUP_DISABLED));
    assert_eq!(item.owner_8c, None);
    assert!(sink.0.is_empty());
}

#[derive(Default)]
struct Log(Vec<ItemEventRecord>);

impl ItemEventSink for Log {
    fn emit(&mut self, ev: ItemEventRecord) {
        self.0.push(ev);
    }
}

// ===== I21：掉落/使用六名的 4 重前置门与下发单号 =====

#[test]
fn i21_drop_and_use_dispatch_orders() {
    let mut core = TickExecCore::new();
    core.install_item_data(&mini_item_data());
    let a = create_unit(&mut core, 0, 0.0, 0.0);
    let tgt = create_unit(&mut core, 1, 30.0, 40.0);
    assert!(core.unit_attach_inventory(a, AbilityInventory::new(6, 6.0)));
    let it = call(
        &mut core,
        "UnitAddItemById",
        &[h_s(a), int_s(fourcc(b"aiab") as i32)],
    );
    assert_ne!(it, 0);

    // 未持有的物品：4 重门（HasItem_core）拒，零下发。
    let loose = call(
        &mut core,
        "CreateItem",
        &[int_s(fourcc(b"aiab") as i32), real_s(0.0), real_s(0.0)],
    );
    assert_ne!(loose, 0);
    assert_eq!(
        call(
            &mut core,
            "UnitDropItemPoint",
            &[h_s(a), h_s(loose), real_s(1.0), real_s(2.0)]
        ),
        0
    );
    assert!(orders_of(&core, a).is_empty());

    // 掉落点单 0xd0021。
    assert_eq!(
        call(
            &mut core,
            "UnitDropItemPoint",
            &[h_s(a), h_s(it), real_s(10.0), real_s(20.0)]
        ),
        1
    );
    assert_eq!(
        orders_of(&core, a).last(),
        Some(&(ORDER_DROP_ITEM_POINT as i32))
    );

    // 掉落槽单 0xd0022+slot；槽越界（有符号门）拒且零下发。
    assert_eq!(
        call(&mut core, "UnitDropItemSlot", &[h_s(a), h_s(it), int_s(0)]),
        1
    );
    assert_eq!(orders_of(&core, a).last(), Some(&0xd0022));
    let n = orders_of(&core, a).len();
    assert_eq!(
        call(&mut core, "UnitDropItemSlot", &[h_s(a), h_s(it), int_s(6)]),
        0
    );
    assert_eq!(
        call(&mut core, "UnitDropItemSlot", &[h_s(a), h_s(it), int_s(-1)]),
        0
    );
    assert_eq!(orders_of(&core, a).len(), n, "越界槽零下发");

    // 掉落目标单：widget 解析非空→目标门→0xd0021；目标无效→0。
    assert_eq!(
        call(
            &mut core,
            "UnitDropItemTarget",
            &[h_s(a), h_s(it), h_s(tgt)]
        ),
        1
    );
    assert_eq!(
        orders_of(&core, a).last(),
        Some(&(ORDER_DROP_ITEM_POINT as i32))
    );
    let n = orders_of(&core, a).len();
    assert_eq!(
        call(
            &mut core,
            "UnitDropItemTarget",
            &[h_s(a), h_s(it), h_s(0x7fff_0000)]
        ),
        0
    );
    assert_eq!(orders_of(&core, a).len(), n);

    // 使用：立即单 0xd0142（未注册 id 的立即核仍返 1）。
    assert_eq!(call(&mut core, "UnitUseItem", &[h_s(a), h_s(it)]), 1);
    assert_eq!(
        orders_of(&core, a).last(),
        Some(&(ITEM_DEFAULT_ORDER_ID as i32))
    );

    // 使用点单：`GetOrderFlags(0xd0142)==0` → 点核「已下发但返 false」（S8 证据）。
    let n = orders_of(&core, a).len();
    assert_eq!(
        call(
            &mut core,
            "UnitUseItemPoint",
            &[h_s(a), h_s(it), real_s(5.0), real_s(6.0)]
        ),
        0
    );
    assert_eq!(orders_of(&core, a).len(), n + 1, "F==0 仍提交");
    assert_eq!(
        orders_of(&core, a).last(),
        Some(&(ITEM_DEFAULT_ORDER_ID as i32))
    );
    // 注册 F=2（点路由）后同调用返 1。
    core.spell_command_bar_mut().register_order(RegisterArgs {
        order_id: ITEM_DEFAULT_ORDER_ID,
        flags: 2,
        ..Default::default()
    });
    assert_eq!(
        call(
            &mut core,
            "UnitUseItemPoint",
            &[h_s(a), h_s(it), real_s(5.0), real_s(6.0)]
        ),
        1
    );

    // 使用目标单：widget 有效→目标核尾段提交返 1；无效→0。
    assert_eq!(
        call(&mut core, "UnitUseItemTarget", &[h_s(a), h_s(it), h_s(tgt)]),
        1
    );
    assert_eq!(
        orders_of(&core, a).last(),
        Some(&(ITEM_DEFAULT_ORDER_ID as i32))
    );
    let n = orders_of(&core, a).len();
    assert_eq!(
        call(
            &mut core,
            "UnitUseItemTarget",
            &[h_s(a), h_s(it), h_s(0x7fff_0000)]
        ),
        0
    );
    assert_eq!(orders_of(&core, a).len(), n);

    // 订单前置门拒：单位技能链 `+0x40 > 0` → 归并 0xdd（OrderErrorOk 拒），零下发。
    call(
        &mut core,
        "UnitAddAbility",
        &[h_s(a), int_s(fourcc(b"Aatk") as i32)],
    );
    core.spell_ensure_ability(a, fourcc(b"Aatk") as i32);
    core.spell_ability_mut(a, fourcc(b"Aatk"))
        .unwrap()
        .disable_40 = 1;
    let n = orders_of(&core, a).len();
    assert_eq!(
        call(
            &mut core,
            "UnitDropItemPoint",
            &[h_s(a), h_s(it), real_s(1.0), real_s(2.0)]
        ),
        0
    );
    assert_eq!(orders_of(&core, a).len(), n, "门拒不落 Submit");
}

// ===== I22：事件读值（目标物品双键／售卖四键跳表） =====

#[test]
fn i22_event_getters_target_item_and_sold_item() {
    let mut core = TickExecCore::new();
    core.install_item_data(&mini_item_data());
    let a = create_unit(&mut core, 0, 0.0, 0.0);
    let it = call(
        &mut core,
        "CreateItem",
        &[int_s(fourcc(b"aiab") as i32), real_s(0.0), real_s(0.0)],
    );
    assert_ne!(it, 0);

    // GetOrderTargetItem：双键 0x80228/0x8024d + 活物品解引用。
    for key in [0x80228u32, 0x8024d] {
        core.set_order_event_ctx(OrderEventCtx {
            event: key,
            target_widget: it,
            ordered_unit: a,
            ..Default::default()
        });
        assert_eq!(
            call(&mut core, "GetOrderTargetItem", &[]),
            it,
            "键 {key:#x}"
        );
    }
    // 键外 → 0；目标为活单位（非物品）→ 0。
    core.set_order_event_ctx(OrderEventCtx {
        event: 0x80256,
        target_widget: it,
        ordered_unit: a,
        ..Default::default()
    });
    assert_eq!(call(&mut core, "GetOrderTargetItem", &[]), 0);
    core.set_order_event_ctx(OrderEventCtx {
        event: 0x80228,
        target_widget: a,
        ordered_unit: a,
        ..Default::default()
    });
    assert_eq!(call(&mut core, "GetOrderTargetItem", &[]), 0);

    // GetSoldItem：玩家级键读 target_widget（+0x44/+0x48），单位级键读 ordered_unit
    // （+0x38/+0x3c）；四键外 → 0。
    for (key, want) in [
        (SELL_EVENT_PLAYER_SELL, it),
        (SELL_EVENT_PLAYER_PAWN, it),
        (SELL_EVENT_UNIT_SELL, a),
        (SELL_EVENT_UNIT_PAWN, a),
    ] {
        core.set_order_event_ctx(OrderEventCtx {
            event: key,
            target_widget: it,
            ordered_unit: a,
            ..Default::default()
        });
        assert_eq!(call(&mut core, "GetSoldItem", &[]), want, "键 {key:#x}");
    }
    core.set_order_event_ctx(OrderEventCtx {
        event: 0x80256,
        target_widget: it,
        ordered_unit: a,
        ..Default::default()
    });
    assert_eq!(call(&mut core, "GetSoldItem", &[]), 0);
}

// ===== I22：读写族（等级/类型/名称/玩家/卖家 + 四个 Set* 位写） =====

#[test]
fn i22_item_property_read_write() {
    use war3::world_runtime::item::slk::ITEM_CLASS_ARTIFACT;

    let mut core = TickExecCore::new();
    core.install_item_data(&mini_item_data());
    // 'aiab' 类型条目：Level 4、artifact、三级开关全真。
    let mut s = stats(b"aiab", 4);
    s.class = ITEM_CLASS_ARTIFACT;
    s.sellable = true;
    s.pawnable = true;
    s.powerup = true;
    core.domain_tables().item_db.insert(s);

    let it = call(
        &mut core,
        "CreateItem",
        &[int_s(fourcc(b"aiab") as i32), real_s(0.0), real_s(0.0)],
    );
    let unknown = call(
        &mut core,
        "CreateItem",
        &[int_s(fourcc(b"zzzz") as i32), real_s(0.0), real_s(0.0)],
    );
    assert_ne!(it, 0);
    assert_ne!(unknown, 0);

    // 读侧：等级/类型皆查类型表；nil/未知 → 0 / 7（ITEM_TYPE_ANY）。
    assert_eq!(call(&mut core, "GetItemLevel", &[h_s(it)]), 4);
    assert_eq!(call(&mut core, "GetItemLevel", &[h_s(unknown)]), 0);
    assert_eq!(call(&mut core, "GetItemLevel", &[h_s(0)]), 0);
    assert_eq!(
        call(&mut core, "GetItemType", &[h_s(it)]),
        ITEM_CLASS_ARTIFACT as i32
    );
    assert_eq!(call(&mut core, "GetItemType", &[h_s(unknown)]), 7);
    assert_eq!(call(&mut core, "GetItemType", &[h_s(0)]), 7);
    let aiab = fourcc(b"aiab") as i32;
    assert_eq!(call(&mut core, "IsItemIdPawnable", &[int_s(aiab)]), 1);
    assert_eq!(call(&mut core, "IsItemIdPowerup", &[int_s(aiab)]), 1);
    assert_eq!(call(&mut core, "IsItemIdSellable", &[int_s(aiab)]), 1);
    assert_eq!(
        call(
            &mut core,
            "IsItemIdSellable",
            &[int_s(fourcc(b"zzzz") as i32)]
        ),
        0
    );
    // IsItemSellable 读**类型级** +0x50（非实例位）。
    assert_eq!(call(&mut core, "IsItemSellable", &[h_s(it)]), 1);
    assert_eq!(call(&mut core, "IsItemSellable", &[h_s(unknown)]), 0);
    assert_eq!(call(&mut core, "IsItemSellable", &[h_s(0)]), 0);

    // GetItemName：nil → 0（不 intern）；同类同名 intern 稳定；缺省 "Default string"。
    core.domain_tables()
        .set_item_name(fourcc(b"aiab"), "Slippers of Agility");
    let n1 = call(&mut core, "GetItemName", &[h_s(it)]);
    let n2 = call(&mut core, "GetItemName", &[h_s(it)]);
    assert_ne!(n1, 0);
    assert_eq!(n1, n2, "同名 intern 稳定");
    assert_eq!(call(&mut core, "GetItemName", &[h_s(0)]), 0);
    let d1 = call(&mut core, "GetItemName", &[h_s(unknown)]);
    assert_ne!(d1, 0, "缺省串照样 intern");
    assert_ne!(d1, n1, "缺省串与注入名不同");

    // GetItemPlayer 读 +0x74（缺省 -1 → 0）；SetItemPlayer 写槽，nil 玩家静默。
    assert_eq!(call(&mut core, "GetItemPlayer", &[h_s(it)]), 0);
    let p3 = call(&mut core, "Player", &[int_s(3)]);
    call(&mut core, "SetItemPlayer", &[h_s(it), h_s(p3)]);
    assert_eq!(call(&mut core, "GetItemPlayer", &[h_s(it)]), p3);
    call(&mut core, "SetItemPlayer", &[h_s(it), h_s(0)]);
    assert_eq!(
        call(&mut core, "GetItemPlayer", &[h_s(it)]),
        p3,
        "nil 玩家静默"
    );

    // 写侧：drop id / 无敌 bit3 / 可典当 bit13 / user data。
    call(&mut core, "SetItemDropID", &[h_s(it), int_s(777)]);
    assert_eq!(core.items()[&it].drop_id_cc, 777);
    call(&mut core, "SetItemInvulnerable", &[h_s(it), int_s(1)]);
    assert_eq!(call(&mut core, "IsItemInvulnerable", &[h_s(it)]), 1);
    call(&mut core, "SetItemPawnable", &[h_s(it), int_s(1)]);
    assert_eq!(call(&mut core, "IsItemPawnable", &[h_s(it)]), 1);
    call(&mut core, "SetItemPawnable", &[h_s(it), int_s(0)]);
    assert_eq!(call(&mut core, "IsItemPawnable", &[h_s(it)]), 0);
    call(&mut core, "SetItemUserData", &[h_s(it), int_s(42)]);
    assert_eq!(call(&mut core, "GetItemUserData", &[h_s(it)]), 42);

    // SetItemVisible：地面 show 位翻转；持有中静默 no-op。
    assert_eq!(call(&mut core, "IsItemVisible", &[h_s(it)]), 1);
    call(&mut core, "SetItemVisible", &[h_s(it), int_s(0)]);
    assert_eq!(call(&mut core, "IsItemVisible", &[h_s(it)]), 0);
    call(&mut core, "SetItemVisible", &[h_s(it), int_s(1)]);
    assert_eq!(call(&mut core, "IsItemVisible", &[h_s(it)]), 1);
    let hero = create_unit(&mut core, 0, 0.0, 0.0);
    assert!(core.unit_attach_inventory(hero, AbilityInventory::new(6, 6.0)));
    assert_eq!(call(&mut core, "UnitAddItem", &[h_s(hero), h_s(it)]), 1);
    call(&mut core, "SetItemVisible", &[h_s(it), int_s(0)]);
    assert_eq!(
        call(&mut core, "IsItemVisible", &[h_s(it)]),
        1,
        "持有中 no-op"
    );
}

// ===== I23：矩形枚举（跳过已持有／矩形外；nil rect 无动作；槽 0xe/0xd 嵌套恢复） =====

#[test]
fn i23_enum_items_in_rect_filter_and_nested_slots() {
    let mut core = TickExecCore::new();
    core.install_item_data(&mini_item_data());
    let hero = create_unit(&mut core, 0, 0.0, 0.0);
    assert!(core.unit_attach_inventory(hero, AbilityInventory::new(6, 6.0)));

    let inside1 = call(
        &mut core,
        "CreateItem",
        &[int_s(fourcc(b"aiab") as i32), real_s(1.0), real_s(1.0)],
    );
    let outside = call(
        &mut core,
        "CreateItem",
        &[int_s(fourcc(b"aiab") as i32), real_s(20.0), real_s(20.0)],
    );
    let edge = call(
        &mut core,
        "CreateItem",
        &[int_s(fourcc(b"aiab") as i32), real_s(10.0), real_s(10.0)],
    );
    // 已持有物品（英雄 (0,0) 在矩形内）——枚举须跳过。
    let held = call(
        &mut core,
        "UnitAddItemById",
        &[h_s(hero), int_s(fourcc(b"aiab") as i32)],
    );
    assert_ne!(held, 0);

    let rect = call(
        &mut core,
        "Rect",
        &[real_s(0.0), real_s(0.0), real_s(10.0), real_s(10.0)],
    );
    let plans_before = core.domain_tables_ref().item_enum.enum_plans.len();
    // nil rect：无动作。
    call(&mut core, "EnumItemsInRect", &[h_s(0), h_s(0), h_s(1)]);
    assert_eq!(
        core.domain_tables_ref().item_enum.enum_plans.len(),
        plans_before
    );

    call(&mut core, "EnumItemsInRect", &[h_s(rect), h_s(0), h_s(1)]);
    let plan = core
        .domain_tables_ref()
        .item_enum
        .enum_plans
        .last()
        .expect("登记枚举计划")
        .clone();
    assert_eq!(plan.rect, rect);
    assert_eq!(plan.filter, 0);
    assert_eq!(plan.action_entry, 1);
    let mut want = vec![inside1, edge];
    want.sort();
    assert_eq!(plan.snapshot, want, "含端点、跳过已持有与矩形外");
    assert!(!plan.snapshot.contains(&outside));
    assert!(!plan.snapshot.contains(&held));

    // 空上下文读侧：槽 0xe/0xd 皆 0。
    assert_eq!(call(&mut core, "GetFilterItem", &[]), 0);
    assert_eq!(call(&mut core, "GetEnumItem", &[]), 0);
    // 宿主压槽后读回；弹空归 0。
    core.domain_tables().item_enum.push_filter(inside1);
    assert_eq!(call(&mut core, "GetFilterItem", &[]), inside1);
    core.domain_tables().item_enum.pop_filter();
    assert_eq!(call(&mut core, "GetFilterItem", &[]), 0);

    // 嵌套（槽 14 过滤 + 槽 13 枚举，任意深度）：filter 否决第 2 件、动作读槽内件。
    let snapshot = plan.snapshot.clone();
    let mut ctx = std::mem::take(&mut core.domain_tables().item_enum);
    let mut seen = Vec::new();
    ctx.run_enum_in_rect(
        snapshot.clone(),
        true,
        true,
        |c| c.filter_item() != snapshot[1],
        |c| {
            seen.push(c.enum_item());
            let outer = c.enum_item();
            let outer_filter = c.filter_item();
            c.run_enum_in_rect(
                [outer],
                true,
                true,
                |_| outer_filter != 0,
                |ic| {
                    seen.push(ic.enum_item());
                },
            );
            assert_eq!(c.enum_item(), outer, "内层弹后恢复外层槽 0xd");
        },
    );
    assert_eq!(seen, vec![snapshot[0], snapshot[0]]);
    assert!(ctx.filter_stack.is_empty() && ctx.enum_stack.is_empty());
    core.domain_tables().item_enum = ctx;
}

// ===== I24：商店库存移除（Asid 实例面：全槽自 0 取首个同 id） =====

#[test]
fn i24_remove_item_from_stock_native() {
    let mut core = TickExecCore::new();
    core.domain_tables().item_db.insert(stats(b"i001", 2));
    core.domain_tables().item_db.insert(stats(b"i002", 3));
    let shop = 0x0BAD_0100;
    let i1 = fourcc(b"i001") as i32;
    let i2 = fourcc(b"i002") as i32;

    // 未建店（'Asid' 缺席）：静默零变更。
    call(&mut core, "RemoveItemFromStock", &[h_s(shop), int_s(i1)]);
    assert!(core.domain_tables_ref().shop(shop).is_none());

    call(&mut core, "SetItemTypeSlots", &[h_s(shop), int_s(6)]);
    call(
        &mut core,
        "AddItemToStock",
        &[h_s(shop), int_s(i1), int_s(2), int_s(3)],
    );
    call(
        &mut core,
        "AddItemToStock",
        &[h_s(shop), int_s(i2), int_s(1), int_s(3)],
    );
    let has = |core: &TickExecCore, id: i32| {
        core.domain_tables_ref()
            .shop(shop)
            .unwrap()
            .slots
            .iter()
            .any(|s| s.item_id == id as u32)
    };
    assert!(has(&core, i1) && has(&core, i2));

    // 移除 i001：只清该 id 首槽，i002 保留。
    call(&mut core, "RemoveItemFromStock", &[h_s(shop), int_s(i1)]);
    assert!(!has(&core, i1));
    assert!(has(&core, i2));
    // 再移除同 id（已空）/id=0/未知店：静默。
    call(&mut core, "RemoveItemFromStock", &[h_s(shop), int_s(i1)]);
    call(&mut core, "RemoveItemFromStock", &[h_s(shop), int_s(0)]);
    call(
        &mut core,
        "RemoveItemFromStock",
        &[h_s(0x0BAD_0200), int_s(i2)],
    );
    assert!(!has(&core, i1) && has(&core, i2));
    assert_eq!(core.domain_tables_ref().shops.len(), 1, "未知店不建实例");

    // 售卖事件载荷（玩家级键）：GetSoldItem 读被售物品。
    core.set_order_event_ctx(OrderEventCtx {
        event: SELL_EVENT_PLAYER_SELL,
        target_widget: i2,
        ordered_unit: shop,
        ..Default::default()
    });
    assert_eq!(call(&mut core, "GetSoldItem", &[]), i2);
}
