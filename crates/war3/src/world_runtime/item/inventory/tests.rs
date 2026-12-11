//! CAbilityInventory 六格槽与门控单测（2026-12-11 第三轮拆分班自根文件外移；
//! `use super::*` 语义不变）。

use super::*;

const ITEM_A: i32 = 0x100;
const ITEM_B: i32 = 0x101;
const UNIT: i32 = 0x8000_0001_u32 as i32;

#[derive(Default)]
struct Log(Vec<ItemEventRecord>);

impl ItemEventSink for Log {
    fn emit(&mut self, ev: ItemEventRecord) {
        self.0.push(ev);
    }
}

fn usable_item(id: u32, abil_list: &str) -> ItemState {
    let mut item = ItemState::new(id, 0.0, 0.0);
    item.flags_20 = crate::world_runtime::item::ITEM_FLAG_USABLE;
    item.abil_list = abil_list.to_string();
    item
}

#[test]
fn slots_get_size_has_item_and_first_empty() {
    let mut inv = AbilityInventory::new(6, 2.0);
    assert_eq!(inv.get_size(), 2, "min(2, 6)");
    assert!(inv.first_empty_slot() == Some(0));
    assert!(inv.put(0, ITEM_A));
    assert!(!inv.put(0, ITEM_B), "已占用槽拒写");
    assert!(!inv.put(2, ITEM_B), "越 size 槽拒写（AInv_GetSlot 越界=0）");
    assert_eq!(inv.get_slot(0), Some(ITEM_A));
    assert_eq!(inv.get_slot(1), None);
    assert_eq!(inv.get_slot(6), None, "越界返回 0");
    assert_eq!(inv.first_empty_slot(), Some(1));
    assert!(inv.has_item(ITEM_A));
    // AInv_HasItem 降序扫描：高位槽优先命中。
    inv.put(1, ITEM_B);
    assert_eq!(inv.hit_index(ITEM_B), Some(1));
    assert_eq!(inv.hit_index(ITEM_A), Some(0));
    assert!(!inv.has_item(0), "item==0→0");
    assert!(!inv.has_item(0x999));
    assert_eq!(inv.take(ITEM_A), Some(0));
    assert_eq!(inv.take(ITEM_A), None, "已移除");
    assert_eq!(inv.items().collect::<Vec<_>>(), vec![(1, ITEM_B)]);
    // level_slots 向零截断：2.9→2。
    assert_eq!(AbilityInventory::new(6, 2.9).get_size(), 2);
}

#[test]
fn activate_mounts_up_to_four_abilities_and_detach_reverses() {
    let mut sink = Log::default();
    let mut item = usable_item(0x6b_6e_67, "AIab,Aamk,Amov,Atak,AInv,AHer");
    assert_eq!(
        citem_activate(&mut item, 0x501, UNIT, false, false, &mut sink),
        ActivateOutcome::Stored
    );
    assert_eq!(item.owner_8c, Some(UNIT));
    assert!(item.ground_entity_hidden);
    assert_eq!(item.ability_count_98, 4, "cmp ecx, 4; jae 上限");
    assert_eq!(
        item.abilities_9c,
        [
            u32::from_be_bytes(*b"AIab"),
            u32::from_be_bytes(*b"Aamk"),
            u32::from_be_bytes(*b"Amov"),
            u32::from_be_bytes(*b"Atak")
        ]
    );
    assert!(
        sink.0.is_empty(),
        "CItem_Activate 非 powerup 自身不发 PICKUP（发射站＝AInv_AddToSlot）"
    );
    // GetOrder：usable 门→首个非空挂载能力命中 → slot + 0xd0028。
    let aiab = u32::from_be_bytes(*b"AIab");
    assert_eq!(
        citem_get_order(&item, Some(0), false, |id| id == aiab),
        0x00d0_028
    );
    assert_eq!(
        citem_get_order(&item, Some(1), false, |id| id == aiab),
        0x00d0_029,
        "订单号＝slot + 0xd0028"
    );
    assert_eq!(
        citem_get_order(&item, None, false, |id| id == aiab),
        0x00d0_027,
        "未命中槽 -1 + 0xd0028"
    );
    assert_eq!(
        citem_get_order(&item, Some(0), false, |id| id == 0xdead_beef),
        0x00d0_142,
        "无主动能力 → 默认订单"
    );
    item.flags_20 &= !crate::world_runtime::item::ITEM_FLAG_USABLE;
    assert_eq!(
        citem_get_order(&item, Some(0), false, |id| id == aiab),
        0x00d0_142,
        "不可用 → 默认订单"
    );
    assert_eq!(
        citem_get_order(&item, Some(0), true, |id| id == aiab),
        0x00d0_028,
        "ignore_usable 跳过 usable 门"
    );
    // Detach：先发 DROP，再倒序卸载，清持有者。
    let order = citem_detach(&mut item, 0x501, UNIT, &mut sink);
    assert_eq!(order.len(), 4);
    assert_eq!(order[0], u32::from_be_bytes(*b"Atak"), "倒序卸载");
    assert_eq!(order[3], u32::from_be_bytes(*b"AIab"));
    assert_eq!(item.ability_count_98, 0);
    assert_eq!(item.owner_8c, None, "[item+0x8c/+0x90] = -1");
    assert_eq!(sink.0.len(), 1);
    assert_eq!(sink.0[0].kind, ItemEventKind::Drop);
    assert_eq!(sink.0[0].keys, [0x80230, 0x80255], "玩家键先、单位键后");
    assert_eq!(sink.0[0].item, 0x501);
}

#[test]
fn add_item_gates_then_splits_powerup() {
    let mut sink = Log::default();
    let probes = CanAddProbes {
        can_carry_6528a0: true,
        ainv_can_powerup: true,
        ainv_is_full: false,
        powerup_vt98_error: false,
    };
    let mut inv = AbilityInventory::new(6, 1.0);
    // 门拒：死亡位→0x98。
    let mut item = usable_item(1, "AIab");
    assert_eq!(
        unit_add_item(&mut inv, 0x100, UNIT, 0x501, &mut item, 1, 0, &probes, &mut sink),
        Err(CAN_ADD_FLAG_100)
    );
    assert!(inv.is_empty());
    // 满库：is_full 谓词为真→0x11。
    let full = CanAddProbes {
        ainv_is_full: true,
        ..probes
    };
    assert_eq!(
        unit_add_item(&mut inv, 0, UNIT, 0x501, &mut item, 1, 0, &full, &mut sink),
        Err(CAN_ADD_FULL)
    );
    // 入槽：首空槽 0，非幻象（flags 0）→ AInv_AddToSlot 发 PICKUP。
    assert_eq!(
        unit_add_item(&mut inv, 0, UNIT, 0x501, &mut item, 1, 0, &probes, &mut sink),
        Ok(AddItemOutcome::Stored { slot: 0 })
    );
    assert_eq!(inv.get_slot(0), Some(0x501));
    assert_eq!(item.ability_count_98, 1);
    assert_eq!(sink.0.len(), 1);
    assert_eq!(sink.0[0].kind, ItemEventKind::Pickup);
    assert_eq!(sink.0[0].keys, [0x80231, 0x80256]);
    assert_eq!(sink.0[0].item, 0x501);
    // 第二件：容量 1 已占→首空槽无→防御性 0x11（谓词未报满的不可达位形）。
    let mut item2 = usable_item(2, "AIab");
    assert_eq!(
        unit_add_item(&mut inv, 0, UNIT, 0x502, &mut item2, 1, 0, &probes, &mut sink),
        Err(CAN_ADD_FULL)
    );
    assert_eq!(sink.0.len(), 1, "满库拒绝无发射");
    // powerup 即用：不入槽，发 PICKUP，销毁。
    let mut power = ItemState::new(3, 0.0, 0.0);
    power.flags_20 = crate::world_runtime::item::ITEM_FLAG_POWERUP;
    assert_eq!(
        unit_add_item(&mut inv, 0, UNIT, 0x503, &mut power, 1, 0, &probes, &mut sink),
        Ok(AddItemOutcome::PowerupUsed)
    );
    assert!(power.destroyed);
    assert!(!inv.has_item(0x503));
    assert_eq!(sink.0.len(), 2);
    assert_eq!(sink.0[1].kind, ItemEventKind::Pickup);
    assert_eq!(sink.0[1].keys, [0x80231, 0x80256]);
    assert_eq!(sink.0[1].item, 0x503);
    // powerup 而 CanPowerup 假→0xd6（不销毁）。
    let mut power2 = ItemState::new(4, 0.0, 0.0);
    power2.flags_20 = crate::world_runtime::item::ITEM_FLAG_POWERUP;
    assert_eq!(
        unit_add_item(
            &mut inv,
            0,
            UNIT,
            0x504,
            &mut power2,
            1,
            0,
            &CanAddProbes {
                ainv_can_powerup: false,
                ..probes
            },
            &mut sink
        ),
        Err(CAN_ADD_POWERUP_DISABLED)
    );
    assert!(!power2.destroyed);
}

#[test]
fn remove_item_detaches_and_drops_at_unit_position() {
    let mut sink = Log::default();
    let probes = CanAddProbes {
        can_carry_6528a0: true,
        ainv_can_powerup: true,
        ainv_is_full: false,
        powerup_vt98_error: false,
    };
    let mut inv = AbilityInventory::new(6, 6.0);
    let mut item = usable_item(1, "AIab");
    unit_add_item(
        &mut inv, 0, UNIT, 0x501, &mut item, 1, 0, &probes, &mut sink,
    )
    .unwrap();
    assert_eq!(sink.0.len(), 1, "入槽发 PICKUP");
    assert_eq!(
        unit_remove_item(&mut inv, UNIT, [128.0, -256.0], 0x501, &mut item, &mut sink),
        Some([128.0, -256.0])
    );
    assert!(inv.is_empty(), "清槽位");
    assert_eq!(item.ability_count_98, 0);
    assert_eq!((item.x, item.y), (128.0, -256.0));
    assert_eq!(sink.0.len(), 2);
    assert_eq!(sink.0[1].kind, ItemEventKind::Drop);
    // 不在库：零变更。
    assert_eq!(
        unit_remove_item(&mut inv, UNIT, [0.0, 0.0], 0x501, &mut item, &mut sink),
        None
    );
    assert_eq!(sink.0.len(), 2);
}

#[test]
fn abil_list_parsing_and_drop_orders() {
    assert_eq!(parse_abil_list("AIh1"), vec![u32::from_be_bytes(*b"AIh1")]);
    assert_eq!(
        parse_abil_list(" AIx5 , AIh1,"),
        vec![u32::from_be_bytes(*b"AIx5"), u32::from_be_bytes(*b"AIh1")]
    );
    assert!(parse_abil_list("").is_empty());
    assert!(parse_abil_list("abc,12345").is_empty(), "长度≠4 的段丢弃");
    // 分词语料 `" ,-_\t"`：横线、下划线、制表符同为分隔。
    assert_eq!(
        parse_abil_list("AIh1-AIx5_AIab\tAInv"),
        vec![
            u32::from_be_bytes(*b"AIh1"),
            u32::from_be_bytes(*b"AIx5"),
            u32::from_be_bytes(*b"AIab"),
            u32::from_be_bytes(*b"AInv")
        ]
    );
    assert_eq!(
        parse_abil_list("AIh1-AIx5_AIab\tAInv,AHer").len(),
        4,
        "上限 4 截断"
    );
    assert_eq!(unit_drop_item_slot_order(3), 0x00d0_025);
    assert_eq!(ORDER_DROP_ITEM_POINT, 0x00d0_021);
    assert_eq!(ITEM_DEFAULT_ORDER_ID, 0x00d0_142);
}

#[test]
fn add_to_slot_negative_quirk_and_rejections() {
    let mut sink = Log::default();
    let mut inv = AbilityInventory::new(6, 6.0);
    let mut item = usable_item(0x6b_6e_67, "AIab");
    // 负槽：原版怪癖分支 → 安全门拒绝、零写。
    assert_eq!(
        ainv_add_to_slot(&mut inv, 0, UNIT, 0x501, &mut item, -1, &mut sink),
        AddToSlotOutcome::NegativeSlotQuirk
    );
    assert!(inv.is_empty());
    assert_eq!(item.owner_8c, None, "怪癖分支不激活");
    // 有符号越界：slot >= size → Rejected。
    assert_eq!(
        ainv_add_to_slot(&mut inv, 0, UNIT, 0x501, &mut item, 6, &mut sink),
        AddToSlotOutcome::Rejected
    );
    // item_handle==0 → Rejected。
    assert_eq!(
        ainv_add_to_slot(&mut inv, 0, UNIT, 0, &mut item, 0, &mut sink),
        AddToSlotOutcome::Rejected
    );
    // 正常入槽：非幻象发 PICKUP。
    assert_eq!(
        ainv_add_to_slot(&mut inv, 0, UNIT, 0x501, &mut item, 2, &mut sink),
        AddToSlotOutcome::Stored
    );
    assert_eq!(inv.get_slot(2), Some(0x501));
    assert_eq!(sink.0.len(), 1);
    assert_eq!(sink.0[0].kind, ItemEventKind::Pickup);
    // 占用槽 → Rejected（无第二发射）。
    let mut other = usable_item(0x6b_6e_67, "AIab");
    assert_eq!(
        ainv_add_to_slot(&mut inv, 0, UNIT, 0x502, &mut other, 2, &mut sink),
        AddToSlotOutcome::Rejected
    );
    assert_eq!(sink.0.len(), 1);
    // 幻象（bit30）入槽：成功但跳过 PICKUP。
    assert_eq!(
        ainv_add_to_slot(
            &mut inv,
            UNIT_FLAG_ILLUSION,
            UNIT,
            0x502,
            &mut other,
            0,
            &mut sink
        ),
        AddToSlotOutcome::Stored
    );
    assert_eq!(inv.get_slot(0), Some(0x502));
    assert_eq!(sink.0.len(), 1, "幻象不发射");
}

#[test]
fn powerup_failure_rolls_back_without_destroy() {
    let mut sink = Log::default();
    let mut item = usable_item(0x6b_6e_67, "AIab,Aamk");
    assert_eq!(
        citem_activate(&mut item, 0x501, UNIT, true, true, &mut sink),
        ActivateOutcome::PowerupFailed
    );
    assert_eq!(item.ability_count_98, 0, "失败回滚卸载");
    assert_eq!(item.owner_8c, None, "失败清持有者");
    assert!(!item.destroyed, "失败不销毁");
    assert!(sink.0.is_empty(), "失败不发 PICKUP");
    // 成功 powerup：发 PICKUP 后销毁。
    let mut ok = usable_item(0x6b_6e_67, "AIab");
    assert_eq!(
        citem_activate(&mut ok, 0x502, UNIT, true, false, &mut sink),
        ActivateOutcome::PowerupUsed
    );
    assert!(ok.destroyed);
    assert_eq!(sink.0.len(), 1);
    assert_eq!(sink.0[0].keys, [0x80231, 0x80256]);
    assert_eq!(sink.0[0].item, 0x502);
}

#[test]
fn add_item_to_slot_core_data_c_gates_powerup() {
    let probes = CanAddProbes {
        can_carry_6528a0: true,
        ainv_can_powerup: true,
        ainv_is_full: false,
        powerup_vt98_error: false,
    };
    // DataC==0：AInv_CanPowerup 假 → 即使 powerup 也回落入槽。
    let mut sink = Log::default();
    let mut inv = AbilityInventory::new(6, 6.0);
    let mut power = ItemState::new(3, 0.0, 0.0);
    power.flags_20 = crate::world_runtime::item::ITEM_FLAG_POWERUP;
    assert_eq!(
        unit_add_item_to_slot_core(&mut inv, 0, UNIT, 0x503, &mut power, 1, 0, &probes, &mut sink),
        Ok(AddItemOutcome::Stored { slot: 1 })
    );
    assert_eq!(inv.get_slot(1), Some(0x503));
    assert!(!power.destroyed, "回落入槽不销毁");
    // DataC!=0：use_pwr 门成立 → 即用不占槽。
    let mut inv2 = AbilityInventory::new(6, 6.0).with_data_c(1.0);
    let mut power2 = ItemState::new(4, 0.0, 0.0);
    power2.flags_20 = crate::world_runtime::item::ITEM_FLAG_POWERUP;
    assert_eq!(
        unit_add_item_to_slot_core(
            &mut inv2,
            0,
            UNIT,
            0x504,
            &mut power2,
            1,
            0,
            &probes,
            &mut sink
        ),
        Ok(AddItemOutcome::PowerupUsed)
    );
    assert!(power2.destroyed);
    assert!(inv2.is_empty(), "即用不入槽");
    // 指定槽越界：落槽失败 → 0x11。
    let mut item = usable_item(0x6b_6e_67, "AIab");
    assert_eq!(
        unit_add_item_to_slot_core(&mut inv, 0, UNIT, 0x505, &mut item, 6, 0, &probes, &mut sink),
        Err(CAN_ADD_FULL)
    );
}
