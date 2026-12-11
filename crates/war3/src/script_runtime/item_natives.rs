//! 物品域已证 native 的 JASS 分发桥（E-0309 契约 I1–I6＋增补一 U-I1/U-I2/U-I4 消费；
//! 2026-12-02 I2-W 写码窗，纯消费零新取证）。
//!
//! 入桥 15 名（逐名证据锚见各臂注记；「仅接证据闭合项」——native 入口体不在
//! 证据档内者不入桥，落 `tick_exec` catch-all 结构化拒）：
//! `CreateItem`、`RemoveItem`、`GetItemX`、`GetItemY`、`GetItemTypeId`、
//! `GetItemUserData`、`GetItemCharges`、`SetItemCharges`、`IsItemVisible`、
//! `IsItemInvulnerable`、`IsItemPowerup`、`IsItemOwned`、`IsItemPawnable`、
//! `SetItemDropOnDeath`、`SetItemDroppable`、`GetManipulatedItem`、
//! `UnitAddItemById`、`ItemPoolAddItemType`、`ItemPoolRemoveItemType`。
//!
//! 增补（2026-12-03 HERO-ITEM-W 消费窗，I7–I19 全链）入桥 9 名：
//! `PlaceRandomItem`（阈值生成体 `0x6f8806a0`＝E-0309 增补二 事实一）、
//! `ChooseRandomItem`／`ChooseRandomItemEx`（过滤核 `0x6f639b20`＝同 事实三）、
//! `AddItemToStock`／`SetItemTypeSlots`（`0x6f1d9fd0`／`0x6f1f5d30` → `'Asid'`
//! 售卖能力体，同 事实四）、`AddItemToAllStock`／`RemoveItemFromAllStock`
//! （`0x6f1d9fb0`／`0x6f1f2d30` → 逐店回调）、`CreateItemPool`／`DestroyItemPool`
//! （`0x6f1de230`／`0x6f1df680`＝增补三 U-I13）。
//!
//! 增补五（2026-12-04 ITEM2-W 消费窗，I20–I24 全链）入桥余留 33 名：
//! - I20 库存环 6：`UnitAddItem`（剥离原活持有者）／`UnitAddItemToSlotById`（先造物
//!   后门）／`UnitRemoveItem`／`UnitRemoveItemFromSlot`／`UnitHasItem`／`UnitItemInSlot`；
//! - I21 派发 6：`UnitDropItem{Point,Slot,Target}`／`UnitUseItem{,Point,Target}`
//!   （4 重前置门 → E-0310 S8 `issue_pt_core`／`issue_tgt_core`／immediate 核）；
//! - I22 读写 15＋事件 2：`GetItem{Level,Name,Player,Type}`／`IsItemId*` 三／
//!   `IsItemSellable`／`SetItem{DropID,Invulnerable,Pawnable,Player,Position,UserData,
//!   Visible}`／`GetOrderTargetItem`／`GetSoldItem`；
//! - I23 枚举 3：`EnumItemsInRect`／`GetEnumItem`／`GetFilterItem`；
//! - I24 商店 1：`RemoveItemFromStock`。
//!
//! 仍未入门（证据缺口）：`SetItemDropID` 之后族外其余 `SetItem*` 名；`UnitDropItem*`
//! 的 `0x6f1e9140` 派发体内体已按真字节路由（I21 表）。

// ── 子模块注记：物品域 native 桥按职责分文件承载（2026-12-11 第三轮拆分班）——
// core（`impl TickExecCore` 物品生命周期/库存/商店/池/属性方法族）、dispatch（`try_call_item` 巨型 native match，整段随迁）；
// 地址锚、参数槽 helper、事件收集器、订单门与枚举站留根；`try_call_item` 经再导出保原路径 ──
mod core;
mod dispatch;

pub use dispatch::try_call_item;
use std::collections::BTreeMap;

use crate::jass::slot_kind;
use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::tick_exec::{EnumStation, Gate, TickExecCore, PLAYER_HANDLE_BASE};
use crate::world_runtime::hero::attrs::{apply_attr_bonus_delta, HeroAttrBonuses};
use crate::world_runtime::item::bonus::{collect_unit_bonuses, BonusAbility};
use crate::world_runtime::item::enumerate::{ground_items_in_rect, ItemEnumPlan};
use crate::world_runtime::item::inventory::{
    citem_get_order, unit_add_item, unit_add_item_to_slot_core, unit_can_add_item,
    unit_drop_item_slot_order, unit_has_inventory, unit_has_item_core, unit_item_in_slot_core,
    unit_remove_item, AbilityInventory, AddItemOutcome, CanAddItemInput, CanAddProbes,
    ItemEventRecord, ItemEventSink, CAN_ADD_FULL, CAN_ADD_NO_INVENTORY, CAN_ADD_OK,
    ITEM_DEFAULT_ORDER_ID, ORDER_DROP_ITEM_POINT,
};
use crate::world_runtime::item::random::{choose_random_item, place_random_item, ChooseFilter};
use crate::world_runtime::item::shop::ItemDefaults;
use crate::world_runtime::item::slk::{ItemDataSlk, ITEM_TYPE_ANY};
use crate::world_runtime::item::{
    manipulated_item_route, set_item_charges, ItemState, ITEM_FLAG_DROPPABLE,
    ITEM_FLAG_DROP_ON_DEATH, ITEM_FLAG_HIDDEN, ITEM_FLAG_INVULNERABLE, ITEM_FLAG_PAWNABLE,
    ITEM_FLAG_PICKED_UP_ONCE,
};
use crate::world_runtime::spell::issue_core::{
    ctor_and_submit, issue_pt_core, issue_tgt_core, order_error_ok, CtorArgs, IssueAction,
    OrderGates,
};
use crate::world_runtime::spell::order_getters::ORDER_TARGET_KEYS;
use crate::world_runtime::spell::orders;

/// item 句柄基（`CreateItem 0x6f1de200`→`FUN_6f63a040`→`FUN_6f2651d0(item,0)` 句柄
/// 注册——产品＝不透明唯一身份新分域，取 player 基 `0x3000_0000` 之下的空闲带）。
pub const ITEM_HANDLE_BASE: i32 = 0x2F00_0000;
/// itempool 句柄基（`CreateItemPool 0x6f1de230`→`CItemPool vt=0x6f970898`→句柄注册）。
pub const ITEMPOOL_HANDLE_BASE: i32 = 0x2F10_0000;

/// `CreateItem@0x6f1de200`（native 入口指纹：`call 0x6f63a040`）。
pub const FN_CREATE_ITEM: u32 = 0x6f1d_e200;
/// `CreateItem_core@0x6f63a040`（体未取证＝U-I5）。
pub const FN_CREATE_ITEM_CORE: u32 = 0x6f63_a040;
/// `RemoveItem@0x6f1f2d00`。
pub const FN_REMOVE_ITEM: u32 = 0x6f1f_2d00;
/// `GetItemX@0x6f1e2d00`／`GetItemY@0x6f1e2d40`。
pub const FN_GET_ITEM_X: u32 = 0x6f1e_2d00;
pub const FN_GET_ITEM_Y: u32 = 0x6f1e_2d40;
/// `GetItemTypeId@0x6f1e2cc0`（`[eax+0x30]`）。
pub const FN_GET_ITEM_TYPE_ID: u32 = 0x6f1e_2cc0;
/// `GetItemUserData@0x6f1e2ce0`（`[eax+0x80]`）。
pub const FN_GET_ITEM_USER_DATA: u32 = 0x6f1e_2ce0;
/// `GetItemCharges@0x6f1e2be0`（`[eax+0x84]`）。
pub const FN_GET_ITEM_CHARGES: u32 = 0x6f1e_2be0;
/// `SetItemCharges@0x6f1f5b50`（★ 真字节 6/6）。
pub const FN_SET_ITEM_CHARGES: u32 = 0x6f1f_5b50;
/// `IsItemVisible@0x6f1e7cd0`（`(~[+0x20]) & 1`）。
pub const FN_IS_ITEM_VISIBLE: u32 = 0x6f1e_7cd0;
/// `IsItemInvulnerable@0x6f1e7c10`（bit 3）。
pub const FN_IS_ITEM_INVULNERABLE: u32 = 0x6f1e_7c10;
/// `IsItemOwned@0x6f1e7c30`（`+0x8c..+0x90`）。
pub const FN_IS_ITEM_OWNED: u32 = 0x6f1e_7c30;
/// `IsItemPawnable@0x6f1e7c70`（bit 13）。
pub const FN_IS_ITEM_PAWNABLE: u32 = 0x6f1e_7c70;
/// `IsItemPowerup@0x6f1e7c90`（bit 11）。
pub const FN_IS_ITEM_POWERUP: u32 = 0x6f1e_7c90;
/// `SetItemDropOnDeath@0x6f1f5bd0`（bit 7）。
pub const FN_SET_ITEM_DROP_ON_DEATH: u32 = 0x6f1f_5bd0;
/// `SetItemDroppable@0x6f1f5c00`（bit 10）。
pub const FN_SET_ITEM_DROPPABLE: u32 = 0x6f1f_5c00;
/// `GetManipulatedItem@0x6f1e32e0`。
pub const FN_GET_MANIPULATED_ITEM: u32 = 0x6f1e_32e0;
/// `PlaceRandomItem@0x6f1f1cc0`（→`0x6f222820` 抽取核）。
pub const FN_PLACE_RANDOM_ITEM: u32 = 0x6f1f_1cc0;
/// `ItemPoolAddItemType@0x6f1e9980`（核 `ItemPool_Add@0x6f2098a0` ★）。
pub const FN_ITEM_POOL_ADD_ITEM_TYPE: u32 = 0x6f1e_9980;
/// `ItemPoolRemoveItemType@0x6f1e99a0`（→`0x6f226c60` ★）。
pub const FN_ITEM_POOL_REMOVE_ITEM_TYPE: u32 = 0x6f1e_99a0;

#[inline]
fn int_arg(args: &[Slot], idx: usize) -> i32 {
    args.get(idx).map(|s| s.value).unwrap_or(0)
}

#[inline]
fn real_arg(args: &[Slot], idx: usize) -> f32 {
    args.get(idx)
        .map(|s| f32::from_bits(s.value as u32))
        .unwrap_or(0.0)
}

#[inline]
fn handle_slot(h: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: h,
    }
}

#[inline]
fn int_slot(v: i32) -> Slot {
    Slot {
        kind: slot_kind::INTEGER,
        value: v,
    }
}

#[inline]
fn bool_slot(b: bool) -> Slot {
    Slot {
        kind: slot_kind::BOOLEAN,
        value: i32::from(b),
    }
}

#[inline]
fn real_slot(v: f32) -> Slot {
    Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    }
}

#[inline]
fn null_slot() -> Slot {
    Slot { kind: 0, value: 0 }
}

/// 串槽（`value`＝1 基驻留 id；0＝空串/未命中）。
#[inline]
fn string_slot(id: i32) -> Slot {
    Slot {
        kind: slot_kind::STRING,
        value: id,
    }
}

#[inline]
fn unsupported(name: &str, what: &'static str, anchor: u32) -> NativeUnsupported {
    NativeUnsupported {
        name: name.to_string(),
        what,
        anchor,
    }
}

/// 模型层事件汇（本地收集，调用结束后并入执行域发射序——避开对执行域自身的
/// 可变借用与库存/物品字段借用的冲突）。
#[derive(Default)]
struct EventCollector(Vec<ItemEventRecord>);

impl ItemEventSink for EventCollector {
    fn emit(&mut self, ev: ItemEventRecord) {
        self.0.push(ev);
    }
}

/// `Unit_CanAddItem` 三谓词读数（体未证＝U-I6）——native 桥的固定注入：`skip_check=1`
/// 使 `FUN_6f6528a0` 不参与；`AInv_CanPowerup` 取「放行」；`AInv_IsFull` 取「未满」
/// （满库由 `AInv_AddItem`/`AInv_AddToSlot` 的落槽拒承载——可观察返回值同）。
const NATIVE_PROBES: CanAddProbes = CanAddProbes {
    can_carry_6528a0: true,
    ainv_can_powerup: true,
    ainv_is_full: false,
    powerup_vt98_error: false,
};

/// 物品订单派发的门值供给（`Unit_CanIssue*` 三重禁用门归并；单单位口径，
/// 与 `spell_natives::RuntimeGates` 同式——该结构体私有，故本地复刻）。
struct ItemOrderGates<'a> {
    core: &'a mut TickExecCore,
    unit: i32,
}

impl<'a> ItemOrderGates<'a> {
    fn new(core: &'a mut TickExecCore, unit: i32) -> Self {
        ItemOrderGates { core, unit }
    }

    fn alive(&self) -> bool {
        self.core.units.get(&self.unit).is_some_and(|u| !u.removed)
    }

    fn chain_error(&self, order_id: u32, slot: u32) -> u32 {
        let _ = slot;
        let unit_flags = self
            .core
            .units
            .get(&self.unit)
            .map(|u| u.flags_5c)
            .unwrap_or(0);
        let abil_err =
            self.core
                .spell_abilities
                .get(&self.unit)
                .map(|e| {
                    orders::chain_order_error(e.list.iter().map(|a| {
                        orders::ability_order_error(a.disable_3c, a.disable_40, a.disable_44)
                    }))
                })
                .unwrap_or(0);
        orders::can_issue_immediate(order_id, unit_flags, abil_err)
    }

    fn gate(&self, order_id: u32, slot: u32) -> u32 {
        if !self.alive() {
            return orders::ORDER_OK_ALT;
        }
        self.chain_error(order_id, slot)
    }
}

impl OrderGates for ItemOrderGates<'_> {
    fn can_issue_pt(&mut self, order_id: u32, slot: u32, _x: f32, _y: f32) -> u32 {
        self.gate(order_id, slot)
    }
    fn can_issue_tgt(&mut self, order_id: u32, slot: u32, _widget: i32) -> u32 {
        self.gate(order_id, slot)
    }
    fn can_issue_imm(&mut self, order_id: u32, slot: u32) -> u32 {
        self.gate(order_id, slot)
    }
    fn can_issue_widget_pt(&mut self, order_id: u32, slot: u32, _x: f32, _y: f32, _i: bool) -> u32 {
        self.gate(order_id, slot)
    }
    fn can_issue_widget_tgt(&mut self, order_id: u32, slot: u32, _w: i32, _i: bool) -> u32 {
        self.gate(order_id, slot)
    }
    fn build_core(&mut self, _order_id: u32) -> u32 {
        0
    }
}

/// `bar->GetOrderFlags(orderId)`（首次调用装载 33 处已知站点）。
fn order_flags_local(core: &mut TickExecCore, order_id: u32) -> u32 {
    core.spell_orders.ensure_bar();
    core.spell_orders.bar().get_order_flags(order_id)
}

/// 把下发日志的每次 `Submit` 记到单位（订单队列＋记录面；单目标口径）。
fn apply_item_issue_log(core: &mut TickExecCore, unit: i32, actions: &[IssueAction]) {
    for a in actions {
        let IssueAction::Submit { order_id } = a else {
            continue;
        };
        if let Some(rec) = core.units.get_mut(&unit) {
            rec.immediate_orders.push((*order_id as i32, true));
        }
        core.spell_order_queues
            .entry(unit)
            .or_default()
            .submit(*order_id, false);
    }
}

/// 物品域 Rust 面（native 桥与宿主共用）。
/// `EnumItemsInRect@0x6f1e0230` 逐件站（VM 在场的回调同步执行——E-0309 增补五
/// 事实四：压过滤槽 0xe→过滤→过且有动作压枚举槽 0xd→执行动作→弹 0xd→弹 0xe）。
#[derive(Debug)]
struct ItemEnumStation {
    action_entry: u32,
}

impl EnumStation for ItemEnumStation {
    fn name(&self) -> &str {
        "EnumItemsInRect"
    }

    fn anchor(&self) -> u32 {
        0x6f1e_0230
    }

    fn before(&mut self, _core: &mut TickExecCore, _candidate: i32) -> Gate {
        Gate::Next
    }

    fn enter(&mut self, core: &mut TickExecCore, candidate: i32) {
        core.hero_constants.tables.item_enum.push_filter(candidate);
    }

    fn leave(&mut self, core: &mut TickExecCore) {
        core.hero_constants.tables.item_enum.pop_filter();
    }

    fn act(
        &mut self,
        core: &mut TickExecCore,
        candidate: i32,
    ) -> Result<Option<u32>, NativeUnsupported> {
        // 步 4：`code_ref != 0` 时压 Enum 槽 0xd→执行→弹 0xd。
        if self.action_entry == 0 {
            return Ok(None);
        }
        core.hero_constants.tables.item_enum.push_enum(candidate);
        Ok(Some(self.action_entry))
    }

    fn act_done(&mut self, core: &mut TickExecCore) {
        core.hero_constants.tables.item_enum.pop_enum();
    }

    fn finish(
        self: Box<Self>,
        _core: &mut TickExecCore,
        _kept: Vec<i32>,
    ) -> Result<Slot, NativeUnsupported> {
        Ok(null_slot())
    }
}
