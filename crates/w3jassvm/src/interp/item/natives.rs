//! item 域 native 分发——自 item.rs 拆出（§4.1 职责拆模块：801 行超
//! 800 硬上限收口刀）。记账域（ItemInfo/ItemEntry/ItemTable + 背包
//! 自由函数）留 item.rs 壳，本文件只装 native 命中分发；子模块可访
//! 父模块私有项——ItemEntry/slot 族零接口改动，interp.rs 壳经
//! `pub(crate) use` 消费原路径。

use std::rc::Rc;

use super::super::sched::EnumCtx;
use super::super::Interp;
use super::{
    attach_to_unit, detach_at_unit, sync_item_abilities, ItemEntry, INVENTORY_SLOTS,
    ITEM_TYPE_UNKNOWN,
};
use crate::value::{Handle, Value};
use crate::ExecError;

/// 命中 item 域 native → Some；None = 不是本域的，交给下一层分发
#[allow(clippy::too_many_lines)]
pub(crate) fn native(
    it: &mut Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    let handle = |i: usize| args.get(i).and_then(Value::as_handle);
    // 整参直取 Value::Int——**不可走 as_num() as i32**（f32 换算吞大整数
    // 低位：'gold'=0x676F6C64 会变 0x676F6C00；4CC/大 XP 皆中招）
    let int = |i: usize| match args.get(i) {
        Some(Value::Int(v)) => *v,
        _ => 0,
    };
    let num = |i: usize| args.get(i).map_or(0.0, Value::as_num);
    let flag = |i: usize| args.get(i).is_some_and(Value::as_bool);
    let r = |v: Value| Some(Ok(v));
    match name {
        // ———— 枚举（3.4 留桩·EnumCtx 面收口）：矩形内地面物品逐个过
        // filter → 动作回调；上下文同栈共槽（GetFilterItem 过滤态 /
        // GetEnumItem 动作态——与 GetEnumUnit|GetFilterUnit 同规假设档）
        // ————
        "EnumItemsInRect" => {
            let Some(rect) = handle(0).and_then(|rh| it.geom.rect_get(rh)) else {
                return r(Value::Null);
            };
            let filter = handle(1).and_then(|b| it.sched.boolexpr(b));
            // null 回调：引擎语义只过滤不动作（与 ForGroup 空转不同——枚举
            // 族惯例）；候选 = 活的**地面**物品（holder None——在包物品不
            // 参与，引擎口径假设档）按创建序
            let Some(code) = args.get(2).and_then(Value::as_code) else {
                return r(Value::Null);
            };
            let cands: Vec<Handle> = it
                .item
                .items
                .iter()
                .filter(|e| e.alive && e.holder.is_none())
                .filter(|e| {
                    e.x >= rect.minx && e.x <= rect.maxx && e.y >= rect.miny && e.y <= rect.maxy
                })
                .map(|e| e.handle)
                .collect();
            for h in cands {
                it.sched.push_enum(EnumCtx {
                    item: Some(h),
                    ..Default::default()
                });
                let pass = match &filter {
                    Some(f) => it.call_code(f, 0),
                    None => Ok(Value::Bool(true)),
                };
                if matches!(pass, Ok(Value::Bool(true))) {
                    let act = it.call_code(&code, 0);
                    it.sched.pop_enum();
                    if let Err(e) = act {
                        return Some(Err(e));
                    }
                } else {
                    it.sched.pop_enum();
                    if let Err(e) = pass {
                        return Some(Err(e));
                    }
                }
            }
            r(Value::Null)
        }
        "GetFilterItem" | "GetEnumItem" => {
            r(it.sched.enum_item().map_or(Value::Null, Value::Handle))
        }
        // ———— 实体：建档 / 移除 / 位置 ————
        "CreateItem" => {
            let h = it.alloc_handle();
            it.item
                .items
                .push(ItemEntry::new(h, int(0), num(1), num(2)));
            r(Value::Handle(h))
        }
        "RemoveItem" => {
            let was_held = handle(0)
                .and_then(|h| it.item.get(h))
                .and_then(|e| e.holder);
            if let Some(e) = handle(0).and_then(|h| it.item.get_mut(h)) {
                e.alive = false;
                e.holder = None;
            }
            // 销毁在身物品 = 卸下（第一百八十六刀）
            if let Some(u) = was_held {
                sync_item_abilities(it, u);
            }
            r(Value::Null)
        }
        "SetItemPosition" => {
            if let Some(e) = handle(0).and_then(|h| it.item.get_mut(h)) {
                e.x = num(1);
                e.y = num(2);
            }
            r(Value::Null)
        }
        // ———— 类型/归属/名册读回（无 ItemData 档）————
        "GetItemTypeId" => r(Value::Int(
            handle(0)
                .and_then(|h| it.item.get(h))
                .map_or(0, |e| e.typeid),
        )),
        "GetItemX" | "GetItemY" => {
            r(Value::Real(handle(0).and_then(|h| it.item.get(h)).map_or(
                0.0,
                |e| if name == "GetItemX" { e.x } else { e.y },
            )))
        }
        "GetItemPlayer" => r(handle(0)
            .and_then(|h| it.item.get(h))
            .and_then(|e| e.owner)
            .map_or(Value::Null, Value::Handle)),
        "SetItemPlayer" => {
            if let Some(e) = handle(0).and_then(|h| it.item.get_mut(h)) {
                e.owner = handle(1); // changeColor 纯 UI，记账不消费
            }
            r(Value::Null)
        }
        "GetItemName" => {
            let n = handle(0)
                .and_then(|h| it.item.get(h))
                .and_then(|e| it.item.info_of(e.typeid))
                .and_then(|i| i.name.clone());
            let s: Rc<str> = match n {
                Some(n) => Rc::from(n.as_str()),
                None => Rc::from(""),
            };
            r(Value::Str(s))
        }
        "GetItemLevel" => r(Value::Int(
            handle(0)
                .and_then(|h| it.item.get(h))
                .and_then(|e| it.item.info_of(e.typeid))
                .map_or(0, |i| i.level),
        )),
        "ConvertItemType" => {
            let code = int(0);
            let h = match it.item.type_of_code(code) {
                Some(h) => h,
                None => {
                    let h = it.alloc_handle();
                    it.item.type_put(code, h);
                    h
                }
            };
            r(Value::Handle(h))
        }
        "GetItemType" => {
            let code = handle(0)
                .and_then(|h| it.item.get(h))
                .and_then(|e| it.item.info_of(e.typeid))
                .map_or(ITEM_TYPE_UNKNOWN, |i| i.item_type);
            let h = match it.item.type_of_code(code) {
                Some(h) => h,
                None => {
                    let h = it.alloc_handle();
                    it.item.type_put(code, h);
                    h
                }
            };
            r(Value::Handle(h))
        }
        "GetItemCharges" => r(Value::Int(
            handle(0)
                .and_then(|h| it.item.get(h))
                .map_or(0, |e| e.charges),
        )),
        "SetItemCharges" => {
            if let Some(e) = handle(0).and_then(|h| it.item.get_mut(h)) {
                e.charges = int(1);
            }
            r(Value::Null)
        }
        "GetItemUserData" => r(Value::Int(
            handle(0)
                .and_then(|h| it.item.get(h))
                .map_or(0, |e| e.userdata),
        )),
        "SetItemUserData" => {
            if let Some(e) = handle(0).and_then(|h| it.item.get_mut(h)) {
                e.userdata = int(1);
            }
            r(Value::Null)
        }
        // ———— 旗标对（写侧记账 + 读侧真读回）————
        "SetItemInvulnerable" => {
            if let Some(e) = handle(0).and_then(|h| it.item.get_mut(h)) {
                e.invulnerable = flag(1);
            }
            r(Value::Null)
        }
        "IsItemInvulnerable" => r(Value::Bool(
            handle(0)
                .and_then(|h| it.item.get(h))
                .is_some_and(|e| e.invulnerable),
        )),
        "SetItemVisible" => {
            if let Some(e) = handle(0).and_then(|h| it.item.get_mut(h)) {
                e.visible = flag(1);
            }
            r(Value::Null)
        }
        "IsItemVisible" => r(Value::Bool(
            handle(0)
                .and_then(|h| it.item.get(h))
                .is_some_and(|e| e.visible),
        )),
        "SetItemDroppable" => {
            if let Some(e) = handle(0).and_then(|h| it.item.get_mut(h)) {
                e.droppable = flag(1);
            }
            r(Value::Null)
        }
        "SetItemDropOnDeath" => {
            if let Some(e) = handle(0).and_then(|h| it.item.get_mut(h)) {
                e.drop_on_death = flag(1);
            }
            r(Value::Null)
        }
        "SetItemPawnable" => {
            if let Some(e) = handle(0).and_then(|h| it.item.get_mut(h)) {
                e.pawnable = flag(1);
            }
            r(Value::Null)
        }
        "IsItemPawnable" => r(Value::Bool(
            handle(0)
                .and_then(|h| it.item.get(h))
                .is_some_and(|e| e.pawnable),
        )),
        "SetItemDropID" => {
            if let Some(e) = handle(0).and_then(|h| it.item.get_mut(h)) {
                e.drop_id = int(1);
            }
            r(Value::Null)
        }
        // ———— 归属/类型判定 ————
        "IsItemOwned" => r(Value::Bool(
            handle(0)
                .and_then(|h| it.item.get(h))
                .is_some_and(|e| e.holder.is_some()),
        )),
        // 名册旗标：IsItem* 走实体 4CC，IsItemId* 直接收 4CC（未入册如实 false）
        "IsItemPowerup" => r(Value::Bool(
            handle(0)
                .and_then(|h| it.item.get(h))
                .and_then(|e| it.item.info_of(e.typeid))
                .is_some_and(|i| i.powerup),
        )),
        "IsItemSellable" => r(Value::Bool(
            handle(0)
                .and_then(|h| it.item.get(h))
                .and_then(|e| it.item.info_of(e.typeid))
                .is_some_and(|i| i.sellable),
        )),
        "IsItemIdPowerup" => r(Value::Bool(
            it.item.info_of(int(0)).is_some_and(|i| i.powerup),
        )),
        "IsItemIdSellable" => r(Value::Bool(
            it.item.info_of(int(0)).is_some_and(|i| i.sellable),
        )),
        "IsItemIdPawnable" => r(Value::Bool(
            it.item.info_of(int(0)).is_some_and(|i| i.pawnable),
        )),
        // ———— 背包：进/出/查 ————
        "UnitInventorySize" => r(Value::Int(INVENTORY_SLOTS as i32)),
        "UnitHasItem" => {
            let v = match (handle(0), handle(1)) {
                (Some(u), Some(i)) => it.item.get(i).is_some_and(|e| e.holder == Some(u)),
                _ => false,
            };
            r(Value::Bool(v))
        }
        "UnitItemInSlot" => {
            let v = match handle(0) {
                Some(u) => {
                    let s = int(1);
                    if s < 0 || s as usize >= INVENTORY_SLOTS {
                        Value::Null
                    } else {
                        it.item
                            .items
                            .iter()
                            .find(|e| e.alive && e.holder == Some(u) && e.slot == s as usize)
                            .map_or(Value::Null, |e| Value::Handle(e.handle))
                    }
                }
                None => Value::Null,
            };
            r(v)
        }
        "UnitAddItem" => {
            let v = match (handle(0), handle(1)) {
                (Some(u), Some(i)) => attach_to_unit(it, i, u),
                _ => false,
            };
            r(Value::Bool(v))
        }
        "UnitAddItemById" => {
            let v = match handle(0) {
                Some(u) => {
                    let h = it.alloc_handle();
                    it.item.items.push(ItemEntry::new(h, int(1), 0.0, 0.0));
                    let free = it.item.first_free(u);
                    match free {
                        Some(s) => {
                            let e = it.item.get_mut(h).unwrap();
                            e.holder = Some(u);
                            e.slot = s;
                            // 新装备（第一百八十六刀）：技能码表重算
                            sync_item_abilities(it, u);
                            Value::Handle(h)
                        }
                        None => {
                            // 满包：建即拆（原版答 null）
                            if let Some(e) = it.item.get_mut(h) {
                                e.alive = false;
                            }
                            Value::Null
                        }
                    }
                }
                None => Value::Null,
            };
            r(v)
        }
        "UnitAddItemToSlotById" => {
            let v = match handle(0) {
                Some(u) => {
                    let s = int(2);
                    if s < 0 || s as usize >= INVENTORY_SLOTS {
                        false
                    } else {
                        let h = it.alloc_handle();
                        it.item.items.push(ItemEntry::new(h, int(1), 0.0, 0.0));
                        if it.item.slot_free(u, s as usize) {
                            let e = it.item.get_mut(h).unwrap();
                            e.holder = Some(u);
                            e.slot = s as usize;
                            sync_item_abilities(it, u); // 第一百八十六刀
                            true
                        } else {
                            if let Some(e) = it.item.get_mut(h) {
                                e.alive = false;
                            }
                            false
                        }
                    }
                }
                None => false,
            };
            r(Value::Bool(v))
        }
        "UnitRemoveItem" => {
            if let (Some(_u), Some(i)) = (handle(0), handle(1)) {
                detach_at_unit(it, i);
            }
            r(Value::Null)
        }
        "UnitRemoveItemFromSlot" => {
            let v = match handle(0) {
                Some(u) => {
                    let s = int(1);
                    if s < 0 || s as usize >= INVENTORY_SLOTS {
                        Value::Null
                    } else {
                        match it
                            .item
                            .items
                            .iter()
                            .find(|e| e.alive && e.holder == Some(u) && e.slot == s as usize)
                        {
                            Some(found) => {
                                let h = found.handle;
                                detach_at_unit(it, h);
                                Value::Handle(h)
                            }
                            None => Value::Null,
                        }
                    }
                }
                None => Value::Null,
            };
            r(v)
        }
        // ———— 掉落：点 / 槽 / 目标 ————
        "UnitDropItemPoint" => {
            let v = match (handle(0), handle(1)) {
                (Some(u), Some(i)) => {
                    let held = it.item.get(i).is_some_and(|e| e.holder == Some(u));
                    if held && detach_at_unit(it, i) {
                        let (x, y) = (num(2), num(3));
                        if let Some(e) = it.item.get_mut(i) {
                            e.x = x;
                            e.y = y;
                        }
                        true
                    } else {
                        false
                    }
                }
                _ => false,
            };
            r(Value::Bool(v))
        }
        "UnitDropItemSlot" => {
            let v = match (handle(0), handle(1)) {
                (Some(u), Some(i)) => {
                    let s = int(2);
                    let held = it.item.get(i).is_some_and(|e| e.holder == Some(u));
                    if held
                        && s >= 0
                        && (s as usize) < INVENTORY_SLOTS
                        && it.item.slot_free(u, s as usize)
                    {
                        if let Some(e) = it.item.get_mut(i) {
                            e.slot = s as usize;
                        }
                        true
                    } else {
                        false
                    }
                }
                _ => false,
            };
            r(Value::Bool(v))
        }
        "UnitDropItemTarget" => {
            let v = match (handle(0), handle(1)) {
                (Some(u), Some(i)) => {
                    let held = it.item.get(i).is_some_and(|e| e.holder == Some(u));
                    let target_pos = handle(2).and_then(|t| it.units.get(t)).map(|w| (w.x, w.y));
                    if held && detach_at_unit(it, i) {
                        if let (Some(e), Some((x, y))) = (it.item.get_mut(i), target_pos) {
                            e.x = x;
                            e.y = y;
                        }
                        true
                    } else {
                        false
                    }
                }
                _ => false,
            };
            r(Value::Bool(v))
        }
        _ => None,
    }
}
