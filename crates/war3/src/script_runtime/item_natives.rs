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

impl TickExecCore {
    /// 显式挂接库存（`[CUnit+0x1f8]`＝'AInv' 快表槽的写方＝objdb 集成沿留 U-D1——
    /// 宿主/测试面；`Unit_HasInventory` 的 `inv` 非空门即由此满足）。
    pub fn unit_attach_inventory(&mut self, unit: i32, inv: AbilityInventory) -> bool {
        match self.units.get_mut(&unit) {
            Some(u) => {
                u.inventory = Some(inv);
                true
            }
            None => false,
        }
    }

    /// 物品表读面。
    pub fn items(&self) -> &BTreeMap<i32, ItemState> {
        &self.items
    }

    /// 物品池表读面。
    pub fn item_pools(&self) -> &BTreeMap<i32, crate::world_runtime::item::pool::ItemPool> {
        &self.item_pools
    }

    /// 物品事件发射序读面。
    pub fn item_events(&self) -> &[ItemEventRecord] {
        &self.item_event_log
    }

    /// 物品事件记录（[`ItemEventSink::emit`] 的落点；键序＝玩家键先、单位键后）。
    pub fn record_item_event(&mut self, ev: ItemEventRecord) {
        self.item_event_log.push(ev);
    }

    /// 装载 `Units\ItemData.slk`（覆盖序胜出档——由调用方经
    /// `objdb::EffectChain::read_effective` 取得后解析）。**只取 `abilList` 列**
    /// （`CItemDB` 条目 `+0x98`＝`abilList` 串指针，`CItem_Activate` 的解析源）；
    /// 其余行字段→实例的装载规则未证（U-I5），不装载。
    pub fn install_item_data(&mut self, doc: &ItemDataSlk<'_>) {
        for id in doc.row_ids() {
            if let Some(row) = doc.row(id) {
                if let Some(list) = row.cell_str("abilList") {
                    if list != "-" && !list.is_empty() {
                        let b = id.as_bytes();
                        if b.len() == 4 {
                            self.item_abil_lists.insert(
                                u32::from_be_bytes([b[0], b[1], b[2], b[3]]),
                                list.to_string(),
                            );
                        }
                    }
                }
            }
        }
    }

    /// 登记加成类能力数值（`Unit_CollectHeroBonuses` 遍历读数源；键＝能力 fourCC）。
    pub fn install_bonus_ability(&mut self, fourcc: u32, ability: BonusAbility) {
        self.item_bonus_abilities.insert(fourcc, ability);
    }

    /// 新建物品（`CreateItem_core@0x6f63a040` 的产品面：类型＋位置；`abilList` 取
    /// [`Self::install_item_data`] 登记串，未登记＝空）。
    pub fn create_item(&mut self, type_id: i32, x: f32, y: f32) -> i32 {
        // 句柄域自 [`ITEM_HANDLE_BASE`] 起（低于基址的游标先抬到基址——`TickExecCore`
        // 的 `Default` 派生把游标播为 0，0 是 native 的「失败/无效」返回值，宿主要
        // 求新建物品恒得可辨句柄）。试件取 `TickExecCore::new()` 时游标已在基址。
        if self.next_item_handle < ITEM_HANDLE_BASE {
            self.next_item_handle = ITEM_HANDLE_BASE;
        }
        let h = self.next_item_handle;
        self.next_item_handle = self.next_item_handle.wrapping_add(1);
        let mut item = ItemState::new(type_id as u32, x, y);
        if let Some(list) = self.item_abil_lists.get(&(type_id as u32)) {
            item.abil_list = list.clone();
        }
        self.items.insert(h, item);
        h
    }

    /// `UnitAddItemById@0x6f1fa700`（E-0253 §3 native 体＋E-0309 核）：unit 解析→null→0；
    /// 位置读→`FUN_6f63a040` 创建→`FUN_6f6518d0` 门→`FUN_6f651470(1, [item+0x20]>>0xb&1, 0)`
    /// 门（0＝可加）→`[item+0x20] |= 0x100`→`FUN_6f64be90(item, 1)`→句柄；任一门失败→0。
    ///
    /// `Unit_CanAddItem` 三谓词体未证（U-I6）：`skip_check=1` 使 `FUN_6f6528a0` 不调；
    /// 新建物品标志位未装载（U-I5）恒非 powerup 使 `AInv_CanPowerup` 不调；
    /// `AInv_IsFull` 读数以**不入门**处理——满库由 `Unit_AddItem` 的首空槽搜索
    /// 拒（可观察面同＝返 0）。入槽即挂载（`CItem_Activate`）；英雄持有者同步注入
    /// 物品挂载能力的三围绿字（E-0309 I5）。
    pub fn unit_add_item_by_id(&mut self, unit: i32, type_id: i32) -> i32 {
        let Some(pos) = self.unit_position(unit) else {
            return 0;
        };
        let item_handle = self.create_item(type_id, pos[0], pos[1]);
        self.unit_add_item_handle(unit, item_handle)
    }

    /// `Unit_AddItem` 段（已创建物品经双门入槽；门失败物品保留于地面——E-0253
    /// 「创建先于门」字面）。
    pub fn unit_add_item_handle(&mut self, unit: i32, item_handle: i32) -> i32 {
        let Some(item) = self.items.get_mut(&item_handle) else {
            return 0;
        };
        item.flags_20 |= ITEM_FLAG_PICKED_UP_ONCE;
        match self.add_item_common(unit, item_handle) {
            Ok(AddItemOutcome::Stored { .. }) => item_handle,
            _ => 0,
        }
    }

    /// `Unit_AddItem@0x6f64be90(unit, item, flag=1)` 共用体：门 → 首空槽/powerup 分流
    /// （`unit_add_item`），事件并入发射序；入槽成功时英雄持有者增量三围绿字。
    fn add_item_common(&mut self, unit: i32, item_handle: i32) -> Result<AddItemOutcome, u8> {
        let Some(u) = self.units.get_mut(&unit) else {
            return Err(CAN_ADD_OK);
        };
        let Some(inv) = u.inventory.as_mut() else {
            return Err(CAN_ADD_NO_INVENTORY);
        };
        let flags_5c = u.flags_5c;
        let Some(item) = self.items.get_mut(&item_handle) else {
            return Err(CAN_ADD_FULL);
        };
        let mut sink = EventCollector::default();
        let outcome = unit_add_item(
            inv,
            flags_5c,
            unit,
            item_handle,
            item,
            1,
            0,
            &NATIVE_PROBES,
            &mut sink,
        );
        self.item_event_log.extend(sink.0);
        if let Ok(AddItemOutcome::Stored { .. }) = outcome {
            let delta = self.mounted_attr_delta(item_handle);
            if delta != HeroAttrBonuses::default() {
                if let Some(hero) = self.units.get_mut(&unit).and_then(|u| u.hero.as_mut()) {
                    // player_handicap=1.0（`[player+0x29c]` 读数面沿 H2-W 桥同口径）。
                    apply_attr_bonus_delta(hero, delta, &self.hero_constants, 1.0);
                }
            }
        }
        outcome
    }

    /// `Unit_AddItemToSlot@0x6f64bf00` 的桥用共用体（`skip_check=0`：内层门重过；
    /// `use_pwr` 由 `DataC!=0 && bit11` 决定）。返回值＝native 的布尔面
    /// （过门恒真——powerup 即用失败也返真）。
    fn add_item_to_slot_common(&mut self, unit: i32, item_handle: i32, slot: i32) -> bool {
        let Some(u) = self.units.get_mut(&unit) else {
            return false;
        };
        let Some(inv) = u.inventory.as_mut() else {
            return false;
        };
        let flags_5c = u.flags_5c;
        let Some(item) = self.items.get_mut(&item_handle) else {
            return false;
        };
        let mut sink = EventCollector::default();
        let outcome = unit_add_item_to_slot_core(
            inv,
            flags_5c,
            unit,
            item_handle,
            item,
            slot,
            0,
            &NATIVE_PROBES,
            &mut sink,
        );
        self.item_event_log.extend(sink.0);
        let stored = matches!(outcome, Ok(AddItemOutcome::Stored { .. }));
        if stored {
            let delta = self.mounted_attr_delta(item_handle);
            if delta != HeroAttrBonuses::default() {
                if let Some(hero) = self.units.get_mut(&unit).and_then(|u| u.hero.as_mut()) {
                    apply_attr_bonus_delta(hero, delta, &self.hero_constants, 1.0);
                }
            }
        }
        outcome.is_ok()
    }

    /// `UnitAddItem@0x6f1fa610(hunit, hitem) -> bool`（E-0309 增补五 I20）：
    /// `HasInventory` ∧ `CanAddItem(skip=1, is_powerup, 0)==0`（任一失败返 0）→
    /// **先剥离原活持有者**（`[item+0x8c/+0x90]` → `IsLiveAgile` → `Unit_RemoveItem`）→
    /// `Unit_AddItem(unit, item, 1)` 并透传布尔面。
    ///
    /// 外壳对原持有者与目标单位**不做异同比较**（`ref != 0 && IsLiveAgile(ref)` 即
    /// 卸下）：同一单位对已在包内的物品再调本 native＝先卸（发 `DROP`）再入首空槽
    /// （发 `PICKUP`），不会在第二个槽重复写入同一物品。
    pub fn unit_add_item_native(&mut self, unit: i32, item_handle: i32) -> bool {
        if unit == 0 || item_handle == 0 {
            return false;
        }
        let gate_ok = {
            let Some(u) = self.units.get(&unit) else {
                return false;
            };
            let Some(item) = self.items.get(&item_handle) else {
                return false;
            };
            unit_can_add_item(&CanAddItemInput {
                flags_5c: u.flags_5c,
                inventory: u.inventory.as_ref(),
                skip_check: 1,
                is_powerup: u32::from(item.is_powerup()),
                strict_full: 0,
                probes: NATIVE_PROBES,
            }) == CAN_ADD_OK
        };
        if !gate_ok {
            return false;
        }
        let prev = self.items.get(&item_handle).and_then(|i| i.owner_8c);
        if let Some(prev) = prev {
            if self.units.get(&prev).is_some_and(|u| !u.removed) {
                self.unit_remove_item(prev, item_handle);
            }
        }
        self.add_item_common(unit, item_handle).is_ok()
    }

    /// `UnitAddItemToSlotById@0x6f1fa7b0(hunit, itemId, slot) -> bool`（I20）：
    /// **先于库存门在单位位置造物**（门失败物品留在地面不销毁）→ 外层门
    /// `CanAddItem(1, is_powerup, 0)` → 置 `0x100`（pickedUpOnce）→
    /// `Unit_AddItemToSlot(skip_check=0)` 透传。
    pub fn unit_add_item_to_slot_by_id(&mut self, unit: i32, item_id: i32, slot: i32) -> bool {
        if unit == 0 {
            return false;
        }
        let Some(pos) = self.unit_position(unit) else {
            return false;
        };
        let h = self.create_item(item_id, pos[0], pos[1]);
        let gate_ok = {
            let Some(u) = self.units.get(&unit) else {
                return false;
            };
            let Some(item) = self.items.get(&h) else {
                return false;
            };
            unit_can_add_item(&CanAddItemInput {
                flags_5c: u.flags_5c,
                inventory: u.inventory.as_ref(),
                skip_check: 1,
                is_powerup: u32::from(item.is_powerup()),
                strict_full: 0,
                probes: NATIVE_PROBES,
            }) == CAN_ADD_OK
        };
        if !gate_ok {
            return false;
        }
        if let Some(item) = self.items.get_mut(&h) {
            item.flags_20 |= ITEM_FLAG_PICKED_UP_ONCE;
        }
        self.add_item_to_slot_common(unit, h, slot)
    }

    /// `UnitRemoveItem@0x6f1fb170(hunit, hitem)`（void）：`unit!=0 ∧ HasInventory ∧
    /// item!=0` → `Unit_RemoveItem`，否则静默。
    pub fn unit_remove_item_native(&mut self, unit: i32, item_handle: i32) -> bool {
        if unit == 0 || item_handle == 0 {
            return false;
        }
        let Some(u) = self.units.get(&unit) else {
            return false;
        };
        if !unit_has_inventory(u.flags_5c, u.inventory.as_ref()) {
            return false;
        }
        self.unit_remove_item(unit, item_handle)
    }

    /// `UnitRemoveItemFromSlot@0x6f1fb1b0(hunit, slot) -> Hitem`：门 → 槽物品 →
    /// `Unit_RemoveItemFromSlot_core`（`unit_remove_item` 产品面）→ 返物品句柄。
    pub fn unit_remove_item_from_slot_native(&mut self, unit: i32, slot: i32) -> i32 {
        if unit == 0 {
            return 0;
        }
        let item = {
            let Some(u) = self.units.get(&unit) else {
                return 0;
            };
            if !unit_has_inventory(u.flags_5c, u.inventory.as_ref()) {
                return 0;
            }
            u.inventory
                .as_ref()
                .and_then(|inv| unit_item_in_slot_core(inv, slot))
                .unwrap_or(0)
        };
        if item == 0 {
            return 0;
        }
        if self.unit_remove_item(unit, item) {
            item
        } else {
            0
        }
    }

    /// `UnitHasItem@0x6f1fad90(hunit, hitem) -> bool`：
    /// `unit!=0 ∧ HasInventory ∧ item!=0` → `Unit_HasItem_core`。
    pub fn unit_has_item_native(&self, unit: i32, item_handle: i32) -> bool {
        if unit == 0 || item_handle == 0 {
            return false;
        }
        let Some(u) = self.units.get(&unit) else {
            return false;
        };
        unit_has_inventory(u.flags_5c, u.inventory.as_ref())
            && u.inventory
                .as_ref()
                .is_some_and(|inv| unit_has_item_core(inv, item_handle))
    }

    /// `UnitItemInSlot@0x6f1faf50(hunit, slot) -> Hitem`：
    /// `unit!=0 ∧ HasInventory` → `Unit_ItemInSlot_core`（无符号越界/空 → 0）。
    pub fn unit_item_in_slot_native(&self, unit: i32, slot: i32) -> i32 {
        if unit == 0 {
            return 0;
        }
        let Some(u) = self.units.get(&unit) else {
            return 0;
        };
        if !unit_has_inventory(u.flags_5c, u.inventory.as_ref()) {
            return 0;
        }
        u.inventory
            .as_ref()
            .and_then(|inv| unit_item_in_slot_core(inv, slot))
            .unwrap_or(0)
    }

    /// 六个派发 native 的共同 4 重前置门：`unit!=0 ∧ HasInventory ∧ item!=0 ∧
    /// HasItem_core`（`Q2-NOT-OWNED-ALL6`）。
    fn item_dispatch_gate(&self, unit: i32, item_handle: i32) -> bool {
        if unit == 0 || item_handle == 0 {
            return false;
        }
        let Some(u) = self.units.get(&unit) else {
            return false;
        };
        unit_has_inventory(u.flags_5c, u.inventory.as_ref())
            && u.inventory
                .as_ref()
                .is_some_and(|inv| unit_has_item_core(inv, item_handle))
    }

    /// 单位归属玩家槽（`owner`）——`Issue*_Core` 的第 2 参。
    fn unit_owner_slot_value(&self, unit: i32) -> Option<u32> {
        self.units.get(&unit).map(|u| u.owner as u32)
    }

    /// `CItem_GetSlot` 产品面（`AInv_FindItemSlot` 倒序；未持有 `-1`）。
    fn item_slot_of(&self, unit: i32, item_handle: i32) -> i32 {
        self.units
            .get(&unit)
            .and_then(|u| u.inventory.as_ref())
            .and_then(|inv| inv.hit_index(item_handle))
            .map(|s| s as i32)
            .unwrap_or(-1)
    }

    /// `CItem_GetOrder(item, 0)`：`usable(0x200)` 门 → 首个 `'AAsp'` 派生激活能力返
    /// `slot + 0xd0028`，否则 `0xd0142`。
    fn item_get_order(&self, unit: i32, item_handle: i32) -> u32 {
        let Some(item) = self.items.get(&item_handle) else {
            return ITEM_DEFAULT_ORDER_ID;
        };
        let slot = self.item_slot_of(unit, item_handle);
        let slot = (slot >= 0).then_some(slot);
        citem_get_order(item, slot, false, |id| {
            self.hero_constants.tables.is_item_active_ability(id)
        })
    }

    /// widget 位置（单位/物品；未命中 `None`）。
    fn widget_position(&self, widget: i32) -> Option<(f32, f32)> {
        if let Some(u) = self.units.get(&widget) {
            return Some((u.x, u.y));
        }
        self.items.get(&widget).map(|i| (i.x, i.y))
    }

    /// `Unit_RemoveItem@0x6f6775b0`（native 体未取证——Rust 面）：脱槽→`CItem_Detach`
    /// →落地于单位位置；英雄持有者扣回物品挂载能力的三围绿字。
    pub fn unit_remove_item(&mut self, unit: i32, item_handle: i32) -> bool {
        let Some(pos) = self.unit_position(unit) else {
            return false;
        };
        let delta = self.mounted_attr_delta(item_handle);
        let Some(u) = self.units.get_mut(&unit) else {
            return false;
        };
        let Some(inv) = u.inventory.as_mut() else {
            return false;
        };
        let Some(item) = self.items.get_mut(&item_handle) else {
            return false;
        };
        let mut sink = EventCollector::default();
        let dropped = unit_remove_item(inv, unit, pos, item_handle, item, &mut sink).is_some();
        self.item_event_log.extend(sink.0);
        if dropped && delta != HeroAttrBonuses::default() {
            if let Some(hero) = self.units.get_mut(&unit).and_then(|u| u.hero.as_mut()) {
                apply_attr_bonus_delta(
                    hero,
                    HeroAttrBonuses {
                        str_bonus: -delta.str_bonus,
                        agi_bonus: -delta.agi_bonus,
                        int_bonus: -delta.int_bonus,
                    },
                    &self.hero_constants,
                    1.0,
                );
            }
        }
        dropped
    }

    /// 新建物品池（`CreateItemPool@0x6f1de230`：工厂 `0x6f1012b0` 建 `CItemPool`
    /// 并注册为 JASS 句柄；本面零条目初值）。
    ///
    /// 句柄域自 [`ITEMPOOL_HANDLE_BASE`] 起（低于基址的游标先抬到基址——宿主未播种时
    /// 也不会把首个池的句柄给成 0＝null）。
    pub fn item_pool_create(&mut self) -> i32 {
        if self.next_item_pool_handle < ITEMPOOL_HANDLE_BASE {
            self.next_item_pool_handle = ITEMPOOL_HANDLE_BASE;
        }
        let h = self.next_item_pool_handle;
        self.next_item_pool_handle = self.next_item_pool_handle.wrapping_add(1);
        self.item_pools
            .insert(h, crate::world_runtime::item::pool::ItemPool::new());
        h
    }

    /// `PlaceRandomItem@0x6f222820` 的显式阈值入口（`r` 由调用方给定——生成体
    /// `0x6f8806a0` 未取证＝U-I8）：抽取→`CreateItem_core` 在 (x, y) 创建。
    pub fn place_random_item_with(&mut self, pool: i32, x: f32, y: f32, r: f32) -> i32 {
        let Some(pick) = self
            .item_pools
            .get(&pool)
            .and_then(|p| p.place_random_pick(r))
        else {
            return 0;
        };
        self.create_item(pick as i32, x, y)
    }

    /// 销毁物品池（`DestroyItemPool@0x6f1df680`：`0x6f1cfd90` 解句柄→非空尾跳
    /// `vt+0x5c`；null 静默）。
    pub fn item_pool_destroy(&mut self, pool: i32) -> bool {
        self.item_pools.remove(&pool).is_some()
    }

    /// `PlaceRandomItem@0x6f1f1cc0`：阈值生成体 `0x6f8806a0` + 抽取核 `0x6f222820`
    /// 全链（`rand` 取自 [`TickExecCore`] 域表 RNG 字队列）；空池/句柄无效 → 0 且
    /// **不消费随机数**。
    pub fn place_random_item_native(&mut self, pool: i32, x: f32, y: f32) -> i32 {
        match self.item_pools.get(&pool) {
            Some(p) if !p.entries().is_empty() => {}
            _ => return 0,
        }
        let rand = self.hero_constants.tables.next_rand();
        let Some(pick) = self
            .item_pools
            .get(&pool)
            .and_then(|p| place_random_item(p, rand))
        else {
            return 0;
        };
        self.create_item(pick as i32, x, y)
    }

    /// `ChooseRandomItem/Ex` 过滤核（`Item_ChooseRandomItemCore@0x6f639b20`）：
    /// 候选空 → 0（无抽取）；否则 `候选[(rand×n)>>32]`。
    pub fn choose_random_item_native(&mut self, item_type: i32, level: i32) -> u32 {
        let rand = self.hero_constants.tables.next_rand();
        let filter = ChooseFilter {
            item_type,
            level,
            exclude: 0,
            arg2: 1,
            arg3: 0,
        };
        choose_random_item(&self.hero_constants.tables.item_db, &filter, rand)
    }

    /// `AddItemToStock@0x6f1d9fd0` 的产品面（店主句柄 → `'Asid'` 实例；物品默认值
    /// 取 `CItemDB` 条目 `+0x28/+0x2c`）。查无该物品 → 不落槽。
    pub fn shop_add_item_to_stock(&mut self, unit: i32, item_id: i32, cur: i32, max: i32) -> bool {
        let id = item_id as u32;
        if id == 0 {
            return false;
        }
        let Some(defaults) = self
            .hero_constants
            .tables
            .item_db
            .get(id)
            .map(ItemDefaults::of)
        else {
            return false;
        };
        self.hero_constants
            .tables
            .shop_mut(unit)
            .add_item_to_stock(id, cur, max, defaults);
        true
    }

    /// `SetItemTypeSlots@0x6f1f5d30` → `0x6f414520`。
    pub fn shop_set_item_type_slots(&mut self, unit: i32, n: i32) {
        self.hero_constants
            .tables
            .shop_mut(unit)
            .set_item_type_slots(n);
    }

    /// `RemoveItemFromStock@0x6f1f2d40(Hunit;I)V`：`Unit_FindAbility('Asid')` 缺席 → 静默；
    /// 否则 `SellItem_RemoveItemFromStock@0x6f40eaf0`（本产品面店实例＝Asid 存在性）。
    pub fn shop_remove_item_from_stock_native(&mut self, unit: i32, item_id: i32) -> bool {
        if unit == 0 {
            return false;
        }
        let Some(shop) = self.hero_constants.tables.shops.get_mut(&unit) else {
            return false;
        };
        shop.remove_item_from_stock(item_id as u32)
    }

    /// `GetItemName` 的名字表注入（UI 缓存 `"name"` 列产品面；缺省 `"Default string"`）。
    pub fn install_item_name(&mut self, type_id: u32, name: &str) {
        self.hero_constants.tables.set_item_name(type_id, name);
    }

    /// `CItem_GetOrder` 的 `'AAsp'` 派生激活能力登记（`IsDerivedFrom(vt[0x1c](), 'AAsp')`
    /// 的注入面——能力 RTTI 未入档＝U-I6）。
    pub fn register_item_active_ability(&mut self, fourcc: u32) {
        self.hero_constants
            .tables
            .register_item_active_ability(fourcc);
    }

    /// `EnumItemsInRect@0x6f1e0230(Hrect;Hboolexpr;C)V`：nil rect → 无动作；否则按矩形快照
    /// 地面物品（跳过已持有/矩形外）并登记待执行计划（回调与动作经槽 0xe/0xd 压弹栈执行）。
    ///
    /// 含叶过滤式（E-0211 增补Z C7／Z6——R99 未接项 U5）：引擎于首个地面物品处即调
    /// `filter->vt[0x78]`（回调 `0x6f1e98b0`）。**VM 在场**＝回调同步执行（逐件站
    /// [`ItemEnumStation`]：过滤叶与动作经续体通道调码——E-0211 增补Z U1 闭合；
    /// 不登记计划）；**VM 不在场**（直调桥）＝含叶结构化拒、零副作用（不登记计划）。
    /// nil rect／空快照＝引擎零 filter 调用。null／不可达／非 `bExp` 族＝置空全过。
    pub fn enum_items_in_rect_native(
        &mut self,
        rect: i32,
        filter: i32,
        action_entry: u32,
    ) -> Result<(), NativeUnsupported> {
        let Some(r) = self.rect_of(rect) else {
            return Ok(());
        };
        let snapshot = ground_items_in_rect(
            self.items.iter().map(|(h, i)| (*h, i)),
            r.min_x,
            r.min_y,
            r.max_x,
            r.max_y,
        );
        if self.vm_attended() {
            // 回调同步执行（E-0309 增补五 事实四：压 0xe→过滤→过且有动作压 0xd→
            // 执行→弹 0xd→弹 0xe，恒返 1）——挂起载体＝本站拒因。
            return self
                .enum_start_in_arm(Box::new(ItemEnumStation { action_entry }), filter, snapshot)
                .map(|_| ());
        }
        if !snapshot.is_empty() {
            if let Some(Err(e)) = self.filter_verdict_in_arm(filter) {
                return Err(unsupported("EnumItemsInRect", e.what, 0x6f1e_0230));
            }
        }
        self.hero_constants
            .tables
            .item_enum
            .enum_plans
            .push(ItemEnumPlan {
                rect,
                filter,
                action_entry,
                snapshot,
            });
        Ok(())
    }

    /// `AddItemToAllStock@0x6f1d9fb0`（逐店回调）；返回受影响店数。
    pub fn shop_add_item_to_all_stock(&mut self, item_id: i32, cur: i32, max: i32) -> usize {
        let id = item_id as u32;
        if id == 0 {
            return 0;
        }
        let Some(defaults) = self
            .hero_constants
            .tables
            .item_db
            .get(id)
            .map(ItemDefaults::of)
        else {
            return 0;
        };
        let mut n = 0;
        for shop in self.hero_constants.tables.shops.values_mut() {
            shop.add_item_to_stock(id, cur, max, defaults);
            n += 1;
        }
        n
    }

    /// `RemoveItemFromAllStock@0x6f1f2d30`（逐店 `0x6f40eaf0`）；返回受影响店数。
    pub fn shop_remove_item_from_all_stock(&mut self, item_id: i32) -> usize {
        let id = item_id as u32;
        if id == 0 || !self.hero_constants.tables.item_db.contains(id) {
            return 0;
        }
        let mut n = 0;
        for shop in self.hero_constants.tables.shops.values_mut() {
            if shop.remove_item_from_stock(id) {
                n += 1;
            }
        }
        n
    }

    /// 域表容器读面（E-0308 H12 Profile 缓存 / E-0309 `CItemDB`·商店实例）。
    ///
    /// `TickExecCore.hero_constants` 为 `pub(crate)` 字段（窗口约束：`tick_exec.rs`
    /// 零触碰，不可加 `pub` 字段），故经本对访问器供宿主与集成测试读写。
    pub fn domain_tables(&mut self) -> &mut crate::world_runtime::hero::tables::DomainTables {
        &mut self.hero_constants.tables
    }

    /// 域表容器只读面（见 [`TickExecCore::domain_tables`]）。
    pub fn domain_tables_ref(&self) -> &crate::world_runtime::hero::tables::DomainTables {
        &self.hero_constants.tables
    }

    /// 物品挂载能力的三围绿字（数值表登记者）。
    fn mounted_attr_delta(&self, item_handle: i32) -> HeroAttrBonuses {
        let Some(item) = self.items.get(&item_handle) else {
            return HeroAttrBonuses::default();
        };
        let count =
            (item.ability_count_98 as usize).min(crate::world_runtime::item::ITEM_ABILITY_SLOTS);
        let abilities: Vec<BonusAbility> = item.abilities_9c[..count]
            .iter()
            .filter_map(|id| self.item_bonus_abilities.get(id).copied())
            .collect();
        collect_unit_bonuses(&abilities).attr_bonuses()
    }

    /// `GetHeroStr/Agi/Int(includeBonuses)` 的扣回量＝`Unit_CollectHeroBonuses@0x6f46f570`
    /// （E-0308 Q3）：遍历单位能力面——库存物品已挂载能力（`[item+0x9c]`）＋
    /// `UnitAddAbility` 记录键＋英雄已学技能键——取数值表登记者的 `vt+0x2d4` 汇总。
    pub fn hero_attr_bonuses(&self, unit: i32) -> HeroAttrBonuses {
        let Some(u) = self.units.get(&unit) else {
            return HeroAttrBonuses::default();
        };
        let mut ids: Vec<u32> = Vec::new();
        if let Some(inv) = u.inventory.as_ref() {
            for (_, item_handle) in inv.items() {
                if let Some(item) = self.items.get(&item_handle) {
                    let count = (item.ability_count_98 as usize)
                        .min(crate::world_runtime::item::ITEM_ABILITY_SLOTS);
                    ids.extend(item.abilities_9c[..count].iter().copied());
                }
            }
        }
        ids.extend(u.abilities.keys().map(|k| *k as u32));
        ids.extend(u.hero_learned_abilities.keys().copied());
        let abilities: Vec<BonusAbility> = ids
            .iter()
            .filter_map(|id| self.item_bonus_abilities.get(id).copied())
            .collect();
        collect_unit_bonuses(&abilities).attr_bonuses()
    }

    /// fire 窗口被操作物品槽注入（`GetManipulatedItem` 读回面；宿主/测试显式注入，
    /// 物品事件发射自动置位）。
    pub fn set_event_ctx_item(&mut self, item: Option<i32>) {
        self.ctx_event_item = item;
    }
}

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
