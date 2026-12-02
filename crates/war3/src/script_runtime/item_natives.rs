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
//! 显式拒（具名臂，锚＝未取证体）：`PlaceRandomItem`（阈值 r 生成体
//! `0x6f8806a0`＝U-I8；抽取核已落 [`crate::world_runtime::item::pool`]，显式 r 入口
//! 见 [`TickExecCore::place_random_item_with`]）、`ChooseRandomItem`／
//! `ChooseRandomItemEx`（过滤核 `0x6f639b20`＝U-I9）。
//!
//! 不入桥（native 体未取证）：`CreateItemPool`／`DestroyItemPool`（U-I13——池由
//! [`TickExecCore::item_pool_create`] 建立）、`UnitHasItem`／`UnitItemInSlot`／
//! `UnitRemoveItem`／`UnitAddItem`／`UnitUseItem*`／`UnitDropItem*`（Rust 面：
//! [`TickExecCore::unit_remove_item`]）、`SetItem*` 其余名、商店四名（U-I3）、
//! 枚举三名。

use std::collections::BTreeMap;

use crate::jass::slot_kind;
use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::tick_exec::TickExecCore;
use crate::world_runtime::hero::attrs::{apply_attr_bonus_delta, HeroAttrBonuses};
use crate::world_runtime::item::bonus::{collect_unit_bonuses, BonusAbility};
use crate::world_runtime::item::inventory::{
    unit_add_item, unit_remove_item, AbilityInventory, AddItemOutcome, CanAddProbes,
    ItemEventRecord, ItemEventSink,
};
use crate::world_runtime::item::slk::ItemDataSlk;
use crate::world_runtime::item::{
    manipulated_item_route, set_item_charges, ItemState, ITEM_FLAG_DROPPABLE,
    ITEM_FLAG_DROP_ON_DEATH, ITEM_FLAG_PICKED_UP_ONCE,
};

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

/// 物品域 Rust 面（native 桥与宿主共用）。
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
        let Some(u) = self.units.get_mut(&unit) else {
            return 0;
        };
        let Some(inv) = u.inventory.as_mut() else {
            return 0;
        };
        let flags_5c = u.flags_5c;
        let Some(item) = self.items.get_mut(&item_handle) else {
            return 0;
        };
        item.flags_20 |= ITEM_FLAG_PICKED_UP_ONCE;
        // Unit_AddItem(item, flag=1)；内层 strict_full 取外层实参形 0（内层实参未证＝U-I6）。
        let probes = CanAddProbes {
            can_carry_6528a0: true,
            ainv_can_powerup: true,
            ainv_is_full: false,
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
            &probes,
            &mut sink,
        );
        self.item_event_log.extend(sink.0);
        match outcome {
            Ok(AddItemOutcome::Stored { .. }) => {
                let delta = self.mounted_attr_delta(item_handle);
                if delta != HeroAttrBonuses::default() {
                    if let Some(hero) = self.units.get_mut(&unit).and_then(|u| u.hero.as_mut()) {
                        // player_handicap=1.0（`[player+0x29c]` 读数面沿 H2-W 桥同口径）。
                        apply_attr_bonus_delta(hero, delta, &self.hero_constants, 1.0);
                    }
                }
                item_handle
            }
            _ => 0,
        }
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

    /// 新建物品池（`CreateItemPool@0x6f1de230` 体未取证＝U-I13；零条目初值）。
    pub fn item_pool_create(&mut self) -> i32 {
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
            core.items.get(&int_arg(args, 0)).map(|i| i.x).unwrap_or(0.0),
        ))),
        "GetItemY" => Some(Ok(real_slot(
            core.items.get(&int_arg(args, 0)).map(|i| i.y).unwrap_or(0.0),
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
        // 显式拒（未取证体，禁猜）。
        "PlaceRandomItem" => Some(Err(unsupported(
            name,
            "阈值 r 生成体 0x6f8806a0 未取证（抽取核已落码——显式 r 入口 place_random_item_with；E-0309 U-I8）",
            crate::world_runtime::item::pool::FN_PLACE_RANDOM_THRESHOLD,
        ))),
        "ChooseRandomItem" | "ChooseRandomItemEx" => Some(Err(unsupported(
            name,
            "CItemDB 过滤核 0x6f639b20 体未取证（E-0309 U-I9）",
            crate::world_runtime::item::pool::FN_CHOOSE_RANDOM_ITEM_CORE,
        ))),
        _ => None,
    }
}
