//! 物品域 native 桥·`impl TickExecCore` 物品生命周期/库存/商店/池/属性方法族
//! （2026-12-11 自 `item_natives.rs` 外移；私有方法统一升 `pub(super)`＝原 item_natives 内私有等价可见域）。

use super::*;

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
    pub(super) fn add_item_common(
        &mut self,
        unit: i32,
        item_handle: i32,
    ) -> Result<AddItemOutcome, u8> {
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
    pub(super) fn add_item_to_slot_common(
        &mut self,
        unit: i32,
        item_handle: i32,
        slot: i32,
    ) -> bool {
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
    pub(super) fn item_dispatch_gate(&self, unit: i32, item_handle: i32) -> bool {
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
    pub(super) fn unit_owner_slot_value(&self, unit: i32) -> Option<u32> {
        self.units.get(&unit).map(|u| u.owner as u32)
    }

    /// `CItem_GetSlot` 产品面（`AInv_FindItemSlot` 倒序；未持有 `-1`）。
    pub(super) fn item_slot_of(&self, unit: i32, item_handle: i32) -> i32 {
        self.units
            .get(&unit)
            .and_then(|u| u.inventory.as_ref())
            .and_then(|inv| inv.hit_index(item_handle))
            .map(|s| s as i32)
            .unwrap_or(-1)
    }

    /// `CItem_GetOrder(item, 0)`：`usable(0x200)` 门 → 首个 `'AAsp'` 派生激活能力返
    /// `slot + 0xd0028`，否则 `0xd0142`。
    pub(super) fn item_get_order(&self, unit: i32, item_handle: i32) -> u32 {
        let Some(item) = self.items.get(&item_handle) else {
            return ITEM_DEFAULT_ORDER_ID;
        };
        let slot = self.item_slot_of(unit, item_handle);
        let slot = (slot >= 0).then_some(slot);
        citem_get_order(item, slot, false, |id| {
            self.hero_constants.tables.is_item_active_ability(id)
        })
    }

    /// widget 现行位置（单位/物品/可破坏物；未命中 `None`）。
    pub(crate) fn widget_position(&self, widget: i32) -> Option<(f32, f32)> {
        if let Some(u) = self.units.get(&widget) {
            return self.unit_position(widget).filter(|_| !u.removed).map(|[x, y]| (x, y));
        }
        self.items.get(&widget).map(|i| (i.x, i.y)).or_else(|| {
            self.doodad_audio.destructables.get(widget).filter(|d| !d.removed).map(|d| (d.x, d.y))
        })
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
    pub(super) fn mounted_attr_delta(&self, item_handle: i32) -> HeroAttrBonuses {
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
