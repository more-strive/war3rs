//! 物品域 native 桥·`try_call_item` 巨型 native 分派 match（E-0309 契约 I1–I24；
//! 2026-12-11 自 `item_natives.rs` 外移，单 match 整段随迁、函数体零改动）。

use super::*;

/// 分发物品域 native；非本域返回 `None` 交外层继续分派。
pub fn try_call_item(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    match name {
        // CreateItem@0x6f1de200 (IRR)Hitem;：→FUN_6f63a040 创建→句柄。
        "CreateItem" => {
            let h = core.create_item(int_arg(args, 0), real_arg(args, 1), real_arg(args, 2));
            Some(Ok(handle_slot(h)))
        }
        // RemoveItem@0x6f1f2d00 (Hitem;)V：先调 vt+0x84()（Hide）再调
        // vt+0x124(&0.0f)（SetLife/Destroy）。产品＝销毁旗（移除后读侧语义未逐＝
        // 沿留注记：读侧照旧）；vt+0x84 对 +0x20 bit0 的位写未证——不置位。
        "RemoveItem" => {
            if let Some(item) = core.items.get_mut(&int_arg(args, 0)) {
                item.destroyed = true;
            }
            Some(Ok(null_slot()))
        }
        // GetItemX/Y@0x6f1e2d00/2d40：vt+0xb8 位置提供者读面。
        "GetItemX" => Some(Ok(real_slot(
            core.items
                .get(&int_arg(args, 0))
                .map(|i| i.x)
                .unwrap_or(0.0),
        ))),
        "GetItemY" => Some(Ok(real_slot(
            core.items
                .get(&int_arg(args, 0))
                .map(|i| i.y)
                .unwrap_or(0.0),
        ))),
        // GetItemTypeId@0x6f1e2cc0：[item+0x30]；GetItemUserData@0x6f1e2ce0：[item+0x80]；
        // GetItemCharges@0x6f1e2be0：[item+0x84]（static 指纹 `mov [eax+0xNN]`）。
        "GetItemTypeId" => Some(Ok(int_slot(
            core.items
                .get(&int_arg(args, 0))
                .map(|i| i.type_id_30 as i32)
                .unwrap_or(0),
        ))),
        "GetItemUserData" => Some(Ok(int_slot(
            core.items
                .get(&int_arg(args, 0))
                .map(|i| i.user_data_80)
                .unwrap_or(0),
        ))),
        "GetItemCharges" => Some(Ok(int_slot(
            core.items
                .get(&int_arg(args, 0))
                .map(|i| i.charges_84)
                .unwrap_or(0),
        ))),
        // SetItemCharges@0x6f1f5b50 (Hitem;I)V：★ 夹紧＋0x1000 哨兵。
        "SetItemCharges" => {
            if let Some(item) = core.items.get_mut(&int_arg(args, 0)) {
                set_item_charges(item, int_arg(args, 1));
            }
            Some(Ok(null_slot()))
        }
        "IsItemVisible" => Some(Ok(bool_slot(
            core.items
                .get(&int_arg(args, 0))
                .is_some_and(|i| i.is_visible()),
        ))),
        "IsItemInvulnerable" => Some(Ok(bool_slot(
            core.items
                .get(&int_arg(args, 0))
                .is_some_and(|i| i.is_invulnerable()),
        ))),
        "IsItemPowerup" => Some(Ok(bool_slot(
            core.items
                .get(&int_arg(args, 0))
                .is_some_and(|i| i.is_powerup()),
        ))),
        "IsItemOwned" => Some(Ok(bool_slot(
            core.items
                .get(&int_arg(args, 0))
                .is_some_and(|i| i.is_owned()),
        ))),
        "IsItemPawnable" => Some(Ok(bool_slot(
            core.items
                .get(&int_arg(args, 0))
                .is_some_and(|i| i.is_pawnable()),
        ))),
        // SetItemDropOnDeath@0x6f1f5bd0（bit 7）／SetItemDroppable@0x6f1f5c00（bit 10）：
        // Set(bool) 的置位／清位。
        "SetItemDropOnDeath" => {
            if let Some(item) = core.items.get_mut(&int_arg(args, 0)) {
                item.set_flag(ITEM_FLAG_DROP_ON_DEATH, int_arg(args, 1) != 0);
            }
            Some(Ok(null_slot()))
        }
        "SetItemDroppable" => {
            if let Some(item) = core.items.get_mut(&int_arg(args, 0)) {
                item.set_flag(ITEM_FLAG_DROPPABLE, int_arg(args, 1) != 0);
            }
            Some(Ok(null_slot()))
        }
        // GetManipulatedItem@0x6f1e32e0：跳表六键→两路解析；无 fire 上下文＝结构化拒
        // （GetTriggerUnit 同策）；键在六键外＝default 臂行为未取证（拒）。
        "GetManipulatedItem" => {
            let out = match core.event_ctx_key() {
                None => Err(unsupported(
                    name,
                    "fire 窗口缺席（当前事件键未置——物品事件发射窗口外）",
                    FN_GET_MANIPULATED_ITEM,
                )),
                Some(key) if manipulated_item_route(key).is_none() => Err(unsupported(
                    name,
                    "当前事件键不在 GetManipulatedItem 跳表六键内（default 臂行为未取证——E-0309 U-I11）",
                    FN_GET_MANIPULATED_ITEM,
                )),
                Some(_) => match core.ctx_event_item {
                    Some(item) => Ok(handle_slot(item)),
                    None => Err(unsupported(
                        name,
                        "fire 窗口被操作物品槽缺席（解析体 0x6f248040/0x6f6678d0 内部未取证——E-0309 U-I11）",
                        FN_GET_MANIPULATED_ITEM,
                    )),
                },
            };
            Some(out)
        }
        // UnitAddItemById@0x6f1fa700 (Hunit;I)Hitem;（E-0253 §3 体）。
        "UnitAddItemById" => {
            let h = core.unit_add_item_by_id(int_arg(args, 0), int_arg(args, 1));
            Some(Ok(handle_slot(h)))
        }
        // ItemPoolAddItemType@0x6f1e9980 (Hitempool;IR)V：核 ItemPool_Add@0x6f2098a0 ★。
        "ItemPoolAddItemType" => {
            if let Some(pool) = core.item_pools.get_mut(&int_arg(args, 0)) {
                pool.add_item_type(int_arg(args, 1) as u32, real_arg(args, 2));
            }
            Some(Ok(null_slot()))
        }
        // ItemPoolRemoveItemType@0x6f1e99a0 (Hitempool;I)V：→0x6f226c60 ★。
        "ItemPoolRemoveItemType" => {
            if let Some(pool) = core.item_pools.get_mut(&int_arg(args, 0)) {
                pool.remove_item_type(int_arg(args, 1) as u32);
            }
            Some(Ok(null_slot()))
        }
        // PlaceRandomItem@0x6f1f1cc0 (Hitempool;RR)Hitem;：句柄 0 或空池 → 0（**不抽
        // 随机数**、不登记）；否则阈值生成体 0x6f8806a0 → 抽取核 → Item_Create@0x6f63a040
        // → 0x6f1c3200/0x6f2651d0 登记 → 返句柄。
        "PlaceRandomItem" => {
            let h = core.place_random_item_native(
                int_arg(args, 0),
                real_arg(args, 1),
                real_arg(args, 2),
            );
            Some(Ok(handle_slot(h)))
        }
        // ChooseRandomItem@0x6f1db0c0 (I)I：→ 核 (ecx=7, edx=level; [0,1,0])。
        "ChooseRandomItem" => {
            let id = core.choose_random_item_native(ITEM_TYPE_ANY as i32, int_arg(args, 0));
            Some(Ok(int_slot(id as i32)))
        }
        // ChooseRandomItemEx@0x6f1db0e0 (Hitemtype;I)I：实参**原样透传不夹取**
        // （`(-1,-1)` 亦透传）；返回值透传。
        "ChooseRandomItemEx" => {
            let id = core.choose_random_item_native(int_arg(args, 0), int_arg(args, 1));
            Some(Ok(int_slot(id as i32)))
        }
        // AddItemToStock@0x6f1d9fd0 (Hunit;III)V：解析器 0x6f1d1550 → Unit_FindAbility
        // (unit;['Asid',0,0,1,1]) → SellItem_AddItemToStock@0x6f3d85a0。
        "AddItemToStock" => {
            core.shop_add_item_to_stock(
                int_arg(args, 0),
                int_arg(args, 1),
                int_arg(args, 2),
                int_arg(args, 3),
            );
            Some(Ok(null_slot()))
        }
        // SetItemTypeSlots@0x6f1f5d30 (Hunit;I)V：→ 0x6f414520。
        "SetItemTypeSlots" => {
            core.shop_set_item_type_slots(int_arg(args, 0), int_arg(args, 1));
            Some(Ok(null_slot()))
        }
        // AddItemToAllStock@0x6f1d9fb0 (III)V：itemId==0 或查无 → 不枚举；否则枚举器
        // 0x6f02f230(ecx='Asid', edx=0x6f4122a0) 逐店 AddItemToStock。
        "AddItemToAllStock" => {
            core.shop_add_item_to_all_stock(int_arg(args, 0), int_arg(args, 1), int_arg(args, 2));
            Some(Ok(null_slot()))
        }
        // RemoveItemFromAllStock@0x6f1f2d30 (I)V：逐店 RemoveItemFromStock@0x6f40eaf0。
        "RemoveItemFromAllStock" => {
            core.shop_remove_item_from_all_stock(int_arg(args, 0));
            Some(Ok(null_slot()))
        }
        // CreateItemPool@0x6f1de230 ()Hitempool;：工厂 0x6f1012b0 建 CItemPool 并注册句柄。
        "CreateItemPool" => {
            let h = core.item_pool_create();
            Some(Ok(handle_slot(h)))
        }
        // DestroyItemPool@0x6f1df680 (Hitempool;)V：0x6f1cfd90 解句柄，非空尾跳 vt+0x5c
        // 销毁，null 静默。
        "DestroyItemPool" => {
            core.item_pool_destroy(int_arg(args, 0));
            Some(Ok(null_slot()))
        }
        // ===== E-0309 增补五 I20：库存环 6 名 =====
        // UnitAddItem@0x6f1fa610 (Hunit;Hitem;)B：HasInv/CanAdd(1,pwr,0)→剥离原活持有者
        // →Unit_AddItem(1) 透传。
        "UnitAddItem" => Some(Ok(bool_slot(
            core.unit_add_item_native(int_arg(args, 0), int_arg(args, 1)),
        ))),
        // UnitAddItemToSlotById@0x6f1fa7b0 (Hunit;II)B：先造物→外层门→置 0x100→
        // Unit_AddItemToSlot(skip=0) 透传（门失败物品留地面）。
        "UnitAddItemToSlotById" => Some(Ok(bool_slot(core.unit_add_item_to_slot_by_id(
            int_arg(args, 0),
            int_arg(args, 1),
            int_arg(args, 2),
        )))),
        // UnitRemoveItem@0x6f1fb170 (Hunit;Hitem;)V：门→Unit_RemoveItem，否则静默。
        "UnitRemoveItem" => {
            core.unit_remove_item_native(int_arg(args, 0), int_arg(args, 1));
            Some(Ok(null_slot()))
        }
        // UnitRemoveItemFromSlot@0x6f1fb1b0 (Hunit;I)Hitem;：槽物品→移除→返句柄。
        "UnitRemoveItemFromSlot" => Some(Ok(handle_slot(
            core.unit_remove_item_from_slot_native(int_arg(args, 0), int_arg(args, 1)),
        ))),
        // UnitHasItem@0x6f1fad90 (Hunit;Hitem;)B：门→Unit_HasItem_core。
        "UnitHasItem" => Some(Ok(bool_slot(
            core.unit_has_item_native(int_arg(args, 0), int_arg(args, 1)),
        ))),
        // UnitItemInSlot@0x6f1faf50 (Hunit;I)Hitem;：门→Unit_ItemInSlot_core。
        "UnitItemInSlot" => Some(Ok(handle_slot(
            core.unit_item_in_slot_native(int_arg(args, 0), int_arg(args, 1)),
        ))),
        // ===== I21：使用与掉落 6 名（4 重前置门＋派发 E-0310 S8 三核） =====
        // UnitDropItemPoint@0x6f1fac20：点门 0x6f6806d0(0/0xdc)→COrderWidget(
        // target=0,item,x*,y*) 下发返 1。
        "UnitDropItemPoint" => {
            let unit = int_arg(args, 0);
            let item = int_arg(args, 1);
            let (x, y) = (real_arg(args, 2), real_arg(args, 3));
            let ok = if core.item_dispatch_gate(unit, item) {
                if let Some(owner) = core.unit_owner_slot_value(unit) {
                    let order = ORDER_DROP_ITEM_POINT;
                    let mut log = Vec::new();
                    let submitted = {
                        let mut g = ItemOrderGates::new(core, unit);
                        log.push(IssueAction::GateWidgetPt {
                            order_id: order,
                            slot: owner,
                        });
                        if order_error_ok(g.can_issue_widget_pt(order, owner, x, y, false)) {
                            ctor_and_submit(
                                &mut log,
                                CtorArgs::widget(order, owner, Some(item), false, x, y),
                            );
                            true
                        } else {
                            false
                        }
                    };
                    apply_item_issue_log(core, unit, &log);
                    submitted
                } else {
                    false
                }
            } else {
                false
            };
            Some(Ok(bool_slot(ok)))
        }
        // UnitDropItemSlot@0x6f1fac80：有符号 0<=slot<InvSize → IssueTgt_Core(order=
        // 0xd0022+slot, target=item)。
        "UnitDropItemSlot" => {
            let unit = int_arg(args, 0);
            let item = int_arg(args, 1);
            let slot = int_arg(args, 2);
            let size = core
                .units
                .get(&unit)
                .and_then(|u| u.inventory.as_ref())
                .map(|i| i.get_size() as i32)
                .unwrap_or(0);
            let ok = if slot < 0 || slot >= size || !core.item_dispatch_gate(unit, item) {
                false
            } else if let Some(owner) = core.unit_owner_slot_value(unit) {
                let order = unit_drop_item_slot_order(slot as u32);
                let (x, y) = core
                    .items
                    .get(&item)
                    .map(|i| (i.x, i.y))
                    .unwrap_or((0.0, 0.0));
                let flags = order_flags_local(core, order);
                let mut log = Vec::new();
                let ret = {
                    let mut g = ItemOrderGates::new(core, unit);
                    issue_tgt_core(
                        &mut g, &mut log, true, true, flags, order, owner, item, x, y,
                    )
                };
                apply_item_issue_log(core, unit, &log);
                ret != 0
            } else {
                false
            };
            Some(Ok(bool_slot(ok)))
        }
        // UnitDropItemTarget@0x6f1facf0：widget 解析非空 → 目标门 0x6f680780(0/0xdc)→
        // COrderWidget(target=widget,item,pos)；失败降级点门 0x6f6806d0→target=0；双败返 0。
        "UnitDropItemTarget" => {
            let unit = int_arg(args, 0);
            let item = int_arg(args, 1);
            let target = int_arg(args, 2);
            let ok = if !core.item_dispatch_gate(unit, item) {
                false
            } else if let Some((wx, wy)) = core.widget_position(target) {
                if let Some(owner) = core.unit_owner_slot_value(unit) {
                    let order = ORDER_DROP_ITEM_POINT;
                    let mut log = Vec::new();
                    let submitted = {
                        let mut g = ItemOrderGates::new(core, unit);
                        log.push(IssueAction::GateWidgetTgt {
                            order_id: order,
                            slot: owner,
                        });
                        if order_error_ok(g.can_issue_widget_tgt(order, owner, target, false)) {
                            ctor_and_submit(
                                &mut log,
                                CtorArgs::widget(order, owner, Some(target), false, wx, wy),
                            );
                            true
                        } else {
                            log.push(IssueAction::GateWidgetPt {
                                order_id: order,
                                slot: owner,
                            });
                            if order_error_ok(g.can_issue_widget_pt(order, owner, wx, wy, false)) {
                                ctor_and_submit(
                                    &mut log,
                                    CtorArgs::widget(order, owner, None, false, wx, wy),
                                );
                                true
                            } else {
                                false
                            }
                        }
                    };
                    apply_item_issue_log(core, unit, &log);
                    submitted
                } else {
                    false
                }
            } else {
                false
            };
            Some(Ok(bool_slot(ok)))
        }
        // UnitUseItem@0x6f1fb430：CItem_GetOrder(0)→IssueImm_Core(unit, owner, order)。
        "UnitUseItem" => {
            let unit = int_arg(args, 0);
            let item = int_arg(args, 1);
            let ok = if core.item_dispatch_gate(unit, item) {
                if let Some(owner) = core.unit_owner_slot_value(unit) {
                    let order = core.item_get_order(unit, item);
                    let mut log = Vec::new();
                    let ret = {
                        let mut g = ItemOrderGates::new(core, unit);
                        crate::world_runtime::spell::order_variants::
                            issue_neutral_immediate_order_by_id(
                                &mut g, &mut log, true, true, order, owner,
                            )
                    };
                    apply_item_issue_log(core, unit, &log);
                    ret != 0
                } else {
                    false
                }
            } else {
                false
            };
            Some(Ok(bool_slot(ok)))
        }
        // UnitUseItemPoint@0x6f1fb4a0：CItem_GetOrder(0)→IssuePt_Core。
        "UnitUseItemPoint" => {
            let unit = int_arg(args, 0);
            let item = int_arg(args, 1);
            let (x, y) = (real_arg(args, 2), real_arg(args, 3));
            let ok = if core.item_dispatch_gate(unit, item) {
                if let Some(owner) = core.unit_owner_slot_value(unit) {
                    let order = core.item_get_order(unit, item);
                    let flags = order_flags_local(core, order);
                    let mut log = Vec::new();
                    let ret = {
                        let mut g = ItemOrderGates::new(core, unit);
                        issue_pt_core(
                            &mut g, &mut log, true, true, flags, order, owner, owner, x, y,
                        )
                    };
                    apply_item_issue_log(core, unit, &log);
                    ret != 0
                } else {
                    false
                }
            } else {
                false
            };
            Some(Ok(bool_slot(ok)))
        }
        // UnitUseItemTarget@0x6f1fb510：widget 解析非空→CItem_GetOrder(0)→IssueTgt_Core。
        "UnitUseItemTarget" => {
            let unit = int_arg(args, 0);
            let item = int_arg(args, 1);
            let target = int_arg(args, 2);
            let ok = if !core.item_dispatch_gate(unit, item) {
                false
            } else if let Some((wx, wy)) = core.widget_position(target) {
                if let Some(owner) = core.unit_owner_slot_value(unit) {
                    let order = core.item_get_order(unit, item);
                    let flags = order_flags_local(core, order);
                    let mut log = Vec::new();
                    let ret = {
                        let mut g = ItemOrderGates::new(core, unit);
                        issue_tgt_core(
                            &mut g, &mut log, true, true, flags, order, owner, target, wx, wy,
                        )
                    };
                    apply_item_issue_log(core, unit, &log);
                    ret != 0
                } else {
                    false
                }
            } else {
                false
            };
            Some(Ok(bool_slot(ok)))
        }
        // ===== I22：读写族 15 名＋事件取值 2 名 =====
        // GetItemLevel@0x6f1e2c00：[+0x30]→CItemDB[+0x38]，nil/查无 → 0。
        "GetItemLevel" => {
            let level = core
                .items
                .get(&int_arg(args, 0))
                .and_then(|i| core.hero_constants.tables.item_db.get(i.type_id_30))
                .map(|s| s.level_key_a)
                .unwrap_or(0);
            Some(Ok(int_slot(level)))
        }
        // GetItemName@0x6f1e2c20：nil → 0（不 intern）；否则 UI 缓存名（缺省
        // "Default string"）→ intern 返 1 基串 id。
        "GetItemName" => {
            let Some(type_id) = core.items.get(&int_arg(args, 0)).map(|i| i.type_id_30) else {
                return Some(Ok(string_slot(0)));
            };
            let name = core.hero_constants.tables.item_name(type_id).to_string();
            let id = core.spell_orders.intern(&name);
            Some(Ok(string_slot(id)))
        }
        // GetItemPlayer@0x6f1e2c50：[+0x74]→玩家句柄（0..16 槽域），nil/越界 → 0。
        "GetItemPlayer" => {
            let h = core
                .items
                .get(&int_arg(args, 0))
                .map(|i| i.player_74)
                .filter(|idx| (0..16).contains(idx))
                .map(|idx| PLAYER_HANDLE_BASE.wrapping_add(idx))
                .unwrap_or(0);
            Some(Ok(handle_slot(h)))
        }
        // GetItemType@0x6f1e2ca0：[+0x30]→CItemDB[+0x3c]；nil/查无 → 7（ITEM_TYPE_ANY）。
        "GetItemType" => {
            let t = core
                .items
                .get(&int_arg(args, 0))
                .and_then(|i| core.hero_constants.tables.item_db.get(i.type_id_30))
                .map(|s| s.class as i32)
                .unwrap_or(ITEM_TYPE_ANY as i32);
            Some(Ok(int_slot(t)))
        }
        // IsItemId{Pawnable,Powerup,Sellable}：CItemDB 查表 +0x54/+0x4c/+0x50；未知 → 0。
        "IsItemIdPawnable" => Some(Ok(bool_slot(
            core.hero_constants
                .tables
                .item_db
                .get(int_arg(args, 0) as u32)
                .is_some_and(|s| s.pawnable),
        ))),
        "IsItemIdPowerup" => Some(Ok(bool_slot(
            core.hero_constants
                .tables
                .item_db
                .get(int_arg(args, 0) as u32)
                .is_some_and(|s| s.powerup),
        ))),
        "IsItemIdSellable" => Some(Ok(bool_slot(
            core.hero_constants
                .tables
                .item_db
                .get(int_arg(args, 0) as u32)
                .is_some_and(|s| s.sellable),
        ))),
        // IsItemSellable@0x6f1e7cb0：类型级 CItemDB[+0x50]（非实例 +0x20）。
        "IsItemSellable" => Some(Ok(bool_slot(
            core.items
                .get(&int_arg(args, 0))
                .and_then(|i| core.hero_constants.tables.item_db.get(i.type_id_30))
                .is_some_and(|s| s.sellable),
        ))),
        // SetItemDropID@0x6f1f5bb0：直写 [+0xcc]。
        "SetItemDropID" => {
            if let Some(item) = core.items.get_mut(&int_arg(args, 0)) {
                item.drop_id_cc = int_arg(args, 1);
            }
            Some(Ok(null_slot()))
        }
        // SetItemInvulnerable@0x6f1f5c30：bit3。
        "SetItemInvulnerable" => {
            if let Some(item) = core.items.get_mut(&int_arg(args, 0)) {
                item.set_flag(ITEM_FLAG_INVULNERABLE, int_arg(args, 1) != 0);
            }
            Some(Ok(null_slot()))
        }
        // SetItemPawnable@0x6f1f5c50：bit13。
        "SetItemPawnable" => {
            if let Some(item) = core.items.get_mut(&int_arg(args, 0)) {
                item.set_flag(ITEM_FLAG_PAWNABLE, int_arg(args, 1) != 0);
            }
            Some(Ok(null_slot()))
        }
        // SetItemPlayer@0x6f1f5c80：玩家句柄→[+0x30] 槽→写 [+0x74]；任一 nil 静默。
        "SetItemPlayer" => {
            let item = int_arg(args, 0);
            let player = int_arg(args, 1);
            if let Some(slot) = player
                .checked_sub(PLAYER_HANDLE_BASE)
                .filter(|s| (0..16).contains(s))
            {
                if let Some(rec) = core.items.get_mut(&item) {
                    rec.player_74 = slot;
                }
            }
            Some(Ok(null_slot()))
        }
        // SetItemPosition@0x6f1f5cb0：活 '+agl' 持有者先 Unit_RemoveItem 再落地到 (x,y)。
        "SetItemPosition" => {
            let item = int_arg(args, 0);
            if core.items.contains_key(&item) {
                let prev = core.items.get(&item).and_then(|i| i.owner_8c);
                if let Some(prev) = prev {
                    if core.units.get(&prev).is_some_and(|u| !u.removed) {
                        core.unit_remove_item(prev, item);
                    }
                }
                if let Some(rec) = core.items.get_mut(&item) {
                    rec.x = real_arg(args, 1);
                    rec.y = real_arg(args, 2);
                }
            }
            Some(Ok(null_slot()))
        }
        // SetItemUserData@0x6f1f5d70：直写 [+0x80]。
        "SetItemUserData" => {
            if let Some(item) = core.items.get_mut(&int_arg(args, 0)) {
                item.user_data_80 = int_arg(args, 1);
            }
            Some(Ok(null_slot()))
        }
        // SetItemVisible@0x6f1f5d90：持有中 no-op；地面 show!=0 清 bit0 / show==0 置 bit0。
        "SetItemVisible" => {
            let item = int_arg(args, 0);
            let show = int_arg(args, 1);
            if let Some(rec) = core.items.get_mut(&item) {
                if rec.owner_8c.is_none() {
                    rec.set_flag(ITEM_FLAG_HIDDEN, show == 0);
                }
            }
            Some(Ok(null_slot()))
        }
        // GetOrderTargetItem@0x6f1e38e0：双键 0x80228/0x8024d；目标须活物品。
        "GetOrderTargetItem" => {
            let ctx = *core.spell_orders.order_event();
            let h = if ORDER_TARGET_KEYS.contains(&ctx.event) {
                core.items
                    .get(&ctx.target_widget)
                    .filter(|i| !i.destroyed)
                    .map(|_| ctx.target_widget)
                    .unwrap_or(0)
            } else {
                0
            };
            Some(Ok(handle_slot(h)))
        }
        // GetSoldItem@0x6f1e4ad0：玩家级 0x8030f/0x80315 读 [+0x44/+0x48]（target_widget）；
        // 单位级 0x80320/0x80326 读 [+0x38/+0x3c]（ordered_unit）；错键 → 0。
        "GetSoldItem" => {
            let ctx = *core.spell_orders.order_event();
            let h = if ctx.event == crate::world_runtime::item::SELL_EVENT_PLAYER_SELL
                || ctx.event == crate::world_runtime::item::SELL_EVENT_PLAYER_PAWN
            {
                ctx.target_widget
            } else if ctx.event == crate::world_runtime::item::SELL_EVENT_UNIT_SELL
                || ctx.event == crate::world_runtime::item::SELL_EVENT_UNIT_PAWN
            {
                ctx.ordered_unit
            } else {
                0
            };
            Some(Ok(handle_slot(h)))
        }
        // ===== I23：矩形枚举 3 名 =====
        // EnumItemsInRect@0x6f1e0230：nil rect 无动作；VM 在场＝回调同步执行
        // （逐件站——不登记计划）；无 VM 在场（直调桥）＝登记地面物品快照计划，
        // 含叶结构化拒、零副作用（E-0211 增补Z C7／Z6、U1 闭合）。
        "EnumItemsInRect" => {
            if let Err(e) = core.enum_items_in_rect_native(
                int_arg(args, 0),
                int_arg(args, 1),
                int_arg(args, 2) as u32,
            ) {
                return Some(Err(e));
            }
            Some(Ok(null_slot()))
        }
        // GetEnumItem@0x6f1e2170：槽 13（0xd）栈顶。
        "GetEnumItem" => Some(Ok(handle_slot(
            core.hero_constants.tables.item_enum.enum_item(),
        ))),
        // GetFilterItem@0x6f1e2490：槽 14（0xe）栈顶。
        "GetFilterItem" => Some(Ok(handle_slot(
            core.hero_constants.tables.item_enum.filter_item(),
        ))),
        // ===== I24：商店移除 1 名 =====
        // RemoveItemFromStock@0x6f1f2d40：'Asid' 缺席静默；否则全槽自 0 取首个同 id。
        "RemoveItemFromStock" => {
            core.shop_remove_item_from_stock_native(int_arg(args, 0), int_arg(args, 1));
            Some(Ok(null_slot()))
        }
        _ => None,
    }
}
