//! 商店链：`CAbilitySellItem`（`'Asid'`，vt `0x6f9abb8c`，ctor `0x6f3cb100`）12 槽库存
//! 全链＋中立商店购买距离门＋顾客选择（E-0309 增补二 事实四／增补四 事实一/二/四/六，
//! 2026-12-03 HERO-ITEM-W 纯消费写码窗，零新取证）。
//!
//! 证据映射（逐函数锚）：
//! - 上架 [`ShopStock::add_item_to_stock`]＝`SellItem_AddItemToStock@0x6f3d85a0`；
//! - 数据初始化 [`ShopStock::init_from_data`]＝`0x6f3fe780`；
//! - 起计时到点 [`ShopStock::restock_arrival`]＝`vt+0x32c→0x6f41c9e0`；
//! - 售后 [`ShopStock::post_sale`]＝`SellItem_PostSale@0x6f3e80e0`；
//! - 补货/其它事件 [`ShopStock::on_event`]＝`SellItem_OnEvent@0x6f406410`；
//! - 售卖门 [`ShopStock::sell_gate`]＝`vt+0x320→SellItem_SellGate@0x6f3e0820`；
//! - 验价 [`can_afford_item`]＝`Player_CanAffordItem@0x6f3dc780`；
//! - 购买核 [`ShopStock::purchase_plan`]＝`vt+0x364→0x6f407cd0`；
//! - 槽位 [`ShopStock::set_item_type_slots`]＝`SetItemTypeSlots@0x6f414520`；
//! - 全店 [`ShopStock::remove_item_from_stock`]＝`0x6f40eaf0`（`AddItemToAllStock` 的
//!   逐店回调＝本文件上架体，壳 `0x6f3d8770`／`0x6f40eb50` 见
//!   [`crate::world_runtime::item::shop::AllStockOp`]）；
//! - 距离门 [`sale_range_gate`]＝`SaleRange_Gate@0x6f5e35e0`；
//! - 顾客选择 [`pick_buyer`]／[`service_mask`]／[`error_code`]＝`0x6f3d80b0`／
//!   `0x6f3fd450`／`0x6f3dcee0`；
//! - 买家查找 [`get_buyer`]＝`GetBuyer@0x6f3f9370`（`+0xc0` 槽表 stride `0xc`）。
//!
//! 数值语义：库存值 `f32` 的累加/递减走引擎软浮点（`0x6f0529d0` 软加／`0x6f0527e0`
//! 软乘，E-0309 增补二 事实一），写入走值对象 `vt[0]=0x6f412340` 的「按下限/上限
//! 夹取后写入」。
//!
//! 边界（未闭项不猜测填补）：计时器原语（`arm@0x6f0437e0`／`cancel@0x6f0434f0`／
//! 进度／余时）本体未逐（U-I15）——本模块以 `restock_armed/remaining/progress`
//! 三字段显式承载其可观察量，宿主推进；`0x6f65f2d0`、`0x6f4063c0` 与
//! `0x6f3d3590` 之外的取消路径沿 U-I15。

use crate::world_runtime::item::slk::ItemDb;
use crate::world_runtime::softfloat::{soft_add, soft_sub};

/// 槽数（12 槽固定；各数组 `cap` ctor 后恒 12）。
pub const SHOP_SLOT_COUNT: usize = 12;
/// `[abil+0x47c]` 计数（`SetItemTypeSlots` 写、`AddItemToStock` 的槽搜索上界）。
pub const SHOP_COUNT_OFF: u32 = 0x47c;
/// `[abil+0x468]`＝`[0x6fa4a5d8]` 播种（`0x6f3fd930`，E-0309 增补四 事实六）。
pub const SHOP_SEED_468_OFF: u32 = 0x468;
/// 槽标志位 0＝售罄位（位 1＝计时位，置位写方未定位＝U-I19）。
pub const SLOT_FLAG_SOLD_OUT: u8 = 0x01;
/// 槽标志位 1（保留；`AddItemToStock` 清之，置位写方未定位＝U-I19）。
pub const SLOT_FLAG_TIMER: u8 = 0x02;
/// `[0x6fb59468]`＝`0x3456bf95`（2.0e-07）：上架重臂与新上限的判据。
pub const RESTOCK_ARM_EPS: f32 = 2.0e-07;
/// `[0x6fb59398]`＝`0x3a83126f`（0.001）：售罄位判据＝`|值| < 0.001`。
pub const SOLD_OUT_EPS: f32 = 0.001;
/// 起计时事件键（`arm(E[i]; [&延迟, 0xd01c1, 0, abil, 0, 0])`）。
pub const RESTOCK_EVENT_KEY: i32 = 0x000d_01c1;
/// 距离门失败时对过远商店下发的默认订单（原版「商店太远」自动上前）。
pub const ORDER_APPROACH_SHOP: u32 = 0x000d_000f;

/// `Stock_IsFull@0x6f3d3590(stock, max)`：`|软减(stock, max)| < 0.001f`（严格 `seta`；
/// 1-ulp 边界 `0x3a83126e → 真` / `0x3a83126f → 假`）。
pub fn stock_is_full(stock: f32, max: f32) -> bool {
    soft_sub(stock, max).abs() < SOLD_OUT_EPS
}

/// `SellGate` 报错码（E-0309 增补二 事实四 第 1/3/4/5 条）。
pub const SELL_ERR_NO_SUCH_ITEM: u8 = 0xdd;
/// 起计时中（`|进度| ≥ 2.0e-07`）。
pub const SELL_ERR_RESTOCKING: u8 = 0x59;
/// 售罄（`|库存| < 0.001`）。
pub const SELL_ERR_OUT_OF_STOCK: u8 = 0x58;
/// 玩家未在该店登记（`Player_IsRegisteredAtShop == 0`）。
pub const SELL_ERR_NOT_REGISTERED: u8 = 0x40;
/// 金不足（`Player_CanAffordItem` 返 8）。
pub const ERR_NOT_ENOUGH_GOLD: u8 = 0x08;
/// 木不足（返 9）。
pub const ERR_NOT_ENOUGH_LUMBER: u8 = 0x09;

/// 一个库存槽（引擎侧为六条并列数组，此处按槽聚合；偏移见模块头注与证据档表）。
#[derive(Debug, Clone, PartialEq)]
pub struct ShopSlot {
    /// `+0x98+4i` 槽标志。
    pub flags: u8,
    /// `+0xcc+4i` 物品 id（0＝空槽）。
    pub item_id: u32,
    /// `+0x100+0x10i` 值对象 `+4` 当前库存。
    pub stock: f32,
    /// 值对象 `+8` 下限（初值 `−FLT_MAX`）。
    pub stock_min: f32,
    /// 值对象 `+0xc` 上限（初值 `+FLT_MAX`）。
    pub stock_max: f32,
    /// `+0x480+4i` 上架序龄（驱逐判据：年龄严格最大者先被覆写）。
    pub age: u32,
    /// `+0x1c4+0x1ci` 补货计时器是否 armed（`+0xc` 句柄非 0 的产品侧布尔）。
    pub restock_armed: bool,
    /// 计时器 `vt+0x14` 余时（秒）。
    pub restock_remaining: f32,
    /// 计时器 `vt+0x18` 进度。
    pub restock_progress: f32,
}

impl Default for ShopSlot {
    fn default() -> Self {
        ShopSlot {
            flags: 0,
            item_id: 0,
            stock: 0.0,
            stock_min: f32::NEG_INFINITY,
            stock_max: f32::INFINITY,
            age: 0,
            restock_armed: false,
            restock_remaining: 0.0,
            restock_progress: 0.0,
        }
    }
}

impl ShopSlot {
    /// 售罄位。
    pub fn is_sold_out(&self) -> bool {
        self.flags & SLOT_FLAG_SOLD_OUT != 0
    }

    fn cancel_timer(&mut self) {
        self.restock_armed = false;
        self.restock_remaining = 0.0;
        self.restock_progress = 0.0;
    }

    fn arm(&mut self, delay: f32) {
        self.restock_armed = true;
        self.restock_remaining = delay;
        self.restock_progress = 0.0;
    }

    /// 值对象 `vt[0]=0x6f412340(&值)`：按下限/上限夹取后写入。
    fn write_stock(&mut self, value: f32) {
        self.stock = clamp_value(value, self.stock_min, self.stock_max);
    }
}

/// 值对象夹取（`0x6f412340`）：`min`/`max` 双界（缺省 `∓FLT_MAX` 等价单界）。
fn clamp_value(v: f32, min: f32, max: f32) -> f32 {
    let lo = if v < min { min } else { v };
    if lo > max {
        max
    } else {
        lo
    }
}

/// 物品数据默认值三元组（`ItemDb` 条目 `+0x28/+0x2c/+0x30`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ItemDefaults {
    pub stock_max: f32,
    pub stock_regen: f32,
    pub stock_start: f32,
}

impl ItemDefaults {
    pub fn of(stats: &crate::world_runtime::item::slk::ItemStats) -> Self {
        ItemDefaults {
            stock_max: stats.stock_max,
            stock_regen: stats.stock_regen,
            stock_start: stats.stock_start,
        }
    }
}

/// `CAbilitySellItem`（`'Asid'`）实例状态。
#[derive(Debug, Clone, PartialEq)]
pub struct ShopStock {
    pub slots: [ShopSlot; SHOP_SLOT_COUNT],
    /// `+0x47c` 上架计数（`AddItemToStock` 的槽搜索上界与 `SetItemTypeSlots` 写点；
    /// **数据初始化不写**——E-0309 增补四 事实六 的负结论）。
    pub count_47c: u32,
    /// `+0x468`＝`[0x6fa4a5d8]` 播种字（`0x6f3fd930` 写；其余 `+0x46c..+0x478` 清零）。
    pub seed_468: u32,
}

impl Default for ShopStock {
    fn default() -> Self {
        ShopStock {
            slots: std::array::from_fn(|_| ShopSlot::default()),
            count_47c: 0,
            seed_468: 0,
        }
    }
}

impl ShopStock {
    pub fn new() -> Self {
        Self::default()
    }

    /// `0x6f3fd930(abil; [arg])` 基类初始化写域：置 `+0x468`、清 `+0x46c..+0x478`；
    /// **不写 `+0x47c`/`+0x480`**（真字节三组 `0xCCCCCCCC` 掩码证 untouched）。
    pub fn base_init(&mut self, seed: u32) {
        self.seed_468 = seed;
        // `+0x46c..+0x478` 在本模型内无对应可观察字段（证据档记为零写）；计数与
        // 槽年龄保持原值即「不写」。
    }

    /// 槽内首个同 id 槽：`from_top=true` 自槽 11 向下（`SellGate`/`PostSale`），
    /// 否则自槽 0 向上（购买核/移除）。
    fn find_slot(&self, item_id: u32, from_top: bool) -> Option<usize> {
        if item_id == 0 {
            return None;
        }
        let range: Vec<usize> = if from_top {
            (0..SHOP_SLOT_COUNT).rev().collect()
        } else {
            (0..SHOP_SLOT_COUNT).collect()
        };
        range
            .into_iter()
            .find(|&i| self.slots[i].item_id == item_id)
    }

    /// 年龄**严格最大**的首个槽（`bound`＝`min([+0x47c], 12)`——与同 id 搜索同域：
    /// 上架**不写计数**，故落槽必须留在 `[0, 计数)` 内，否则计数外的槽永不被枚举）。
    fn oldest_slot(&self, bound: usize) -> usize {
        let bound = bound.max(1).min(SHOP_SLOT_COUNT);
        let mut best = 0usize;
        for i in 1..bound {
            if self.slots[i].age > self.slots[best].age {
                best = i;
            }
        }
        best
    }

    /// `SellItem_AddItemToStock@0x6f3d85a0(abil; [itemId, cur, max])`：返回落槽下标。
    ///
    /// 判定序（证据档 1–5）：计数 `==0` → 槽 0（不查同 id）；否则 `[0, 计数)` 内首个
    /// 同 id 槽；无同 id → 年龄严格最大的首个槽。上限 `max∈{0,-1}` → 物品默认上限。
    /// 值先经**旧上限**夹取、写新上限、再经**新上限**夹取。清售罄位、cancel、重臂；
    /// **计数不写**；`cur==0` 置售罄位；全 12 槽年龄 `+1`、落槽清 0。
    pub fn add_item_to_stock(
        &mut self,
        item_id: u32,
        cur: i32,
        max: i32,
        defaults: ItemDefaults,
    ) -> usize {
        let slot = if self.count_47c == 0 {
            0
        } else {
            let bound = (self.count_47c as usize).min(SHOP_SLOT_COUNT);
            (0..bound)
                .find(|&i| self.slots[i].item_id == item_id)
                .unwrap_or_else(|| self.oldest_slot(bound))
        };
        self.slots[slot].item_id = item_id;

        let new_max = if max == 0 || max == -1 {
            defaults.stock_max
        } else {
            max as f32
        };
        let old_max = self.slots[slot].stock_max;
        let value = clamp_value(cur as f32, self.slots[slot].stock_min, old_max);
        self.slots[slot].stock_max = new_max;
        self.slots[slot].write_stock(value);

        self.slots[slot].flags &= !SLOT_FLAG_SOLD_OUT;
        self.slots[slot].cancel_timer();
        if (new_max - self.slots[slot].stock).abs() >= RESTOCK_ARM_EPS {
            self.slots[slot].arm(defaults.stock_regen);
        }
        if cur == 0 {
            self.slots[slot].flags |= SLOT_FLAG_SOLD_OUT;
        }
        for s in self.slots.iter_mut() {
            s.age += 1;
        }
        self.slots[slot].age = 0;
        slot
    }

    /// `0x6f3fe780(abil; [data])`：取列表前 `min(计数, 12)` 项，**第 i 项落槽 i**
    /// （重复 id 分占槽）；`id==0` 或查无 → 跳过。上限＝默认上限；起始延迟 `==0.0`
    /// → 值取上限，非 0（含负数）→ 值 0、置售罄位、arm。**计数不写**。
    pub fn init_from_data(&mut self, entries: &[(u32, Option<ItemDefaults>)]) {
        for (i, (item_id, defaults)) in entries.iter().take(SHOP_SLOT_COUNT).enumerate() {
            let Some(defaults) = defaults else {
                continue;
            };
            if *item_id == 0 {
                continue;
            }
            let slot = &mut self.slots[i];
            slot.item_id = *item_id;
            slot.stock_max = defaults.stock_max;
            if defaults.stock_start == 0.0 {
                slot.write_stock(defaults.stock_max);
                slot.flags &= !SLOT_FLAG_SOLD_OUT;
                slot.cancel_timer();
            } else {
                slot.write_stock(0.0);
                slot.flags |= SLOT_FLAG_SOLD_OUT;
                slot.arm(defaults.stock_start);
            }
        }
    }

    /// `vt+0x32c→0x6f41c9e0(abil; [evt])`：起计时到点——cancel、值 `:=1.0`、
    /// `|上限−值| ≥ 0.001` 再 arm、清售罄位（token 匹配与否由 [`Self::on_event`] 判定）。
    pub fn restock_arrival(&mut self, slot: usize, defaults: ItemDefaults) {
        let s = &mut self.slots[slot.min(SHOP_SLOT_COUNT - 1)];
        s.cancel_timer();
        s.write_stock(1.0);
        s.flags &= !SLOT_FLAG_SOLD_OUT;
        if (s.stock_max - s.stock).abs() >= SOLD_OUT_EPS {
            s.arm(defaults.stock_regen);
        }
    }

    /// `SellItem_PostSale@0x6f3e80e0(abil; [itemId])`：自槽 11 向下首个同 id 槽；
    /// 值 `:= 软减(值,1.0)`（结果夹取；原值超上限不先夹回）；余时 `==0.0` 才重 arm；
    /// `|值| < 0.001` → 置售罄位。查无/未知＝无动作（返 false）。
    pub fn post_sale(&mut self, item_id: u32, known: bool, defaults: ItemDefaults) -> bool {
        if item_id == 0 || !known {
            return false;
        }
        let Some(slot) = self.find_slot(item_id, true) else {
            return false;
        };
        let s = &mut self.slots[slot];
        let value = soft_sub(s.stock, 1.0);
        s.write_stock(value);
        if !s.restock_armed && s.restock_remaining == 0.0 {
            s.arm(defaults.stock_regen);
        }
        if s.stock.abs() < SOLD_OUT_EPS {
            s.flags |= SLOT_FLAG_SOLD_OUT;
        }
        true
    }

    /// `SellItem_OnEvent@0x6f406410(abil; [evt])`：`key` 分发。
    ///
    /// - `key == 0xd01c1` → 起计时到点（`token_slot` 为 `None` 即 `[evt+0x10]==0`
    ///   无动作）；
    /// - `key == -1` 或 `key ≥ 12` → 其它事件体（`0x6f4063c0`，本模型无动作）；
    /// - 否则 `key` 为槽下标：进度 `≠0` → 不补货；`==0` → 值 `:=软加(值,1.0)`
    ///   （夹到上限）、清售罄位、`|上限−值| < 0.001` → cancel。恒返 true。
    pub fn on_event(
        &mut self,
        key: i32,
        token_slot: Option<usize>,
        defaults: ItemDefaults,
    ) -> bool {
        if key == RESTOCK_EVENT_KEY {
            if let Some(slot) = token_slot {
                self.restock_arrival(slot, defaults);
            }
            return true;
        }
        if key == -1 || key >= SHOP_SLOT_COUNT as i32 {
            return true;
        }
        let slot = key as usize;
        let s = &mut self.slots[slot];
        if s.restock_progress != 0.0 {
            return true;
        }
        let value = soft_add(s.stock, 1.0);
        s.write_stock(value);
        s.flags &= !SLOT_FLAG_SOLD_OUT;
        if stock_is_full(s.stock, s.stock_max) {
            s.cancel_timer();
        }
        true
    }

    /// `SetItemTypeSlots@0x6f414520(abil; [n])`：`n' = min(n, 11)`（无符号比较），
    /// 槽 `n'..11` 清售罄位/清 id/cancel/年龄 `:= 全槽最大年龄+1`，计数 `:= n'`；
    /// 不 refresh、值与上限不动。
    pub fn set_item_type_slots(&mut self, n: i32) {
        let n2 = (n as u32).min((SHOP_SLOT_COUNT - 1) as u32) as usize;
        let max_age = self.slots.iter().map(|s| s.age).max().unwrap_or(0) + 1;
        for i in n2..SHOP_SLOT_COUNT {
            let s = &mut self.slots[i];
            s.flags = 0;
            s.cancel_timer();
            s.item_id = 0;
            s.age = max_age;
        }
        self.count_47c = n2 as u32;
    }

    /// `SellItem_RemoveItemFromStock@0x6f40eaf0(abil; [itemId])`：**全 12 槽**自槽 0
    /// 取首个同 id 槽 → id 清 0、cancel、清售罄位（值不动）；查无无动作。
    pub fn remove_item_from_stock(&mut self, item_id: u32) -> bool {
        if item_id == 0 {
            return false;
        }
        let Some(slot) = self.find_slot(item_id, false) else {
            return false;
        };
        let s = &mut self.slots[slot];
        s.item_id = 0;
        s.cancel_timer();
        s.flags &= !SLOT_FLAG_SOLD_OUT;
        true
    }

    /// 槽活跃（供售卖门/购买核的槽扫描判定）。
    pub fn active_slot_of(&self, item_id: u32) -> Option<usize> {
        self.find_slot(item_id, true)
    }
}

// ===== 售卖门／验价／购买核 =====

/// 售卖门输入（外部判定以显式字段注入；引擎侧由 `GetBuyer`／`Player_IsRegisteredAtShop`／
/// `Player_CanAffordItem`／`Unit_CanAddItem` 现场取值）。
/// 除 `can_add` 外各字段均可为「现场注入」。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SellGateInput {
    pub item_id: u32,
    /// 物品在 `CItemDB` 内。
    pub item_known: bool,
    pub player_idx: i32,
    /// 本店 `'Aenu'` 演示能力存在（`Unit_FindAbility(owner;['Aenu',0,0,1,1])`）。
    pub enu_present: bool,
    /// 该玩家在本店已登记（`Player_IsRegisteredAtShop != 0`）。
    pub registered: bool,
    /// `Player_CanAffordItem` 返回码（0＝买得起）。
    pub afford: u8,
    /// `Unit_CanAddItem` 返回码（0＝可入包）。
    pub can_add: u8,
}

/// `vt+0x320→SellItem_SellGate@0x6f3e0820`：判定**先后**严格按证据档七步。
pub fn sell_gate(shop: &ShopStock, i: &SellGateInput) -> u8 {
    // 1. itemId==0 或查无 → 0xdd。
    if i.item_id == 0 || !i.item_known {
        return SELL_ERR_NO_SUCH_ITEM;
    }
    // 3. 自槽 11 向下首个同 id；查无 → 0xdd。
    let Some(slot) = shop.active_slot_of(i.item_id) else {
        return SELL_ERR_NO_SUCH_ITEM;
    };
    let s = &shop.slots[slot];
    // 4. 起计时中（先于库存判定）。
    if s.restock_armed && s.restock_progress.abs() >= RESTOCK_ARM_EPS {
        return SELL_ERR_RESTOCKING;
    }
    // 5. 售罄（|库存| < 0.001）。
    if s.stock.abs() < SOLD_OUT_EPS {
        return SELL_ERR_OUT_OF_STOCK;
    }
    // 6. 玩家门：未登记 → 0x40（先于验价）。
    if i.enu_present && i.player_idx < SHOP_SLOT_COUNT as i32 && !i.registered {
        return SELL_ERR_NOT_REGISTERED;
    }
    if i.afford != 0 {
        return i.afford;
    }
    // 7. 买家缺席 → 0；否则可入包码。
    i.can_add
}

/// `Player_CanAffordItem@0x6f3dc780(player, itemId)`：资源 ×10 存储（E-0256 口径），
/// 有符号除 10 后比较；**金先判**（8），木次（9）；正常 0。
pub fn can_afford_item(gold_stored: i32, lumber_stored: i32, goldcost: i32, lumbercost: i32) -> u8 {
    if gold_stored / 10 < goldcost {
        return ERR_NOT_ENOUGH_GOLD;
    }
    if lumber_stored / 10 < lumbercost {
        return ERR_NOT_ENOUGH_LUMBER;
    }
    0
}

/// 购买核输入（`0x6f407cd0(abil; [evt])`；`key = [evt+8]`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PurchaseInput {
    /// `[evt+8]`：`< 12` 或 `== 0xd01c1` → 转 `OnEvent`（事件键）；否则为物品 id。
    pub key: i32,
    pub item_known: bool,
    pub buyer_present: bool,
    /// `Player_CanAffordItem` 码（非 0 → 不扣资源、返 0）。
    pub afford: u8,
    pub goldcost: i32,
    pub lumbercost: i32,
    /// `target = vt+0x340→0x6f3f6840(abil;[player])` 是否解析出买家单位。
    pub target_present: bool,
    /// `Unit_CanAddItem(target;[0, powerup, 1])` 码（0＝入包）。
    pub can_add: u8,
    /// 距离门（`0x6f5e35e0(ecx=0, edx=店主, [target, player])`）。
    pub gate: SaleRangeInput,
}

/// 购买核决策结果（`None`＝返 0 无动作）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PurchasePlan {
    /// 先金后木的扣减额度（正值表示扣减量）。
    pub deduct_gold: i32,
    pub deduct_lumber: i32,
    /// 在 `target` 或店主位置建物。
    pub create_item: bool,
    /// 是否落入买家背包（`can_add == 0 && target_present`）。
    pub add_to_inventory: bool,
    /// 无论入包与否都走售后。
    pub post_sale: bool,
    /// 距离门结果（`Some(0xd000f)`＝对过远商店下发默认订单）。
    pub order: Option<u32>,
}

/// 事件键判定（`key<12 || key==0xd01c1`）。
pub fn is_shop_event_key(key: i32) -> bool {
    key < SHOP_SLOT_COUNT as i32 || key == RESTOCK_EVENT_KEY
}

/// `vt+0xc／vt+0x364→Shop_PurchaseCore@0x6f407cd0` 的决策面。
pub fn purchase_plan(shop: &ShopStock, i: &PurchaseInput) -> Option<PurchasePlan> {
    if is_shop_event_key(i.key) {
        return None;
    }
    let item_id = i.key as u32;
    if !i.item_known {
        return None;
    }
    // 自槽 0 向上首个同 id（查无 → 0）。
    shop.find_slot(item_id, false)?;
    if !i.buyer_present {
        return None;
    }
    // 买不起 → 返 0（**不扣资源**）。
    if i.afford != 0 {
        return None;
    }
    Some(PurchasePlan {
        deduct_gold: i.goldcost,
        deduct_lumber: i.lumbercost,
        create_item: true,
        add_to_inventory: i.target_present && i.can_add == 0,
        post_sale: true,
        order: sale_range_gate(&i.gate),
    })
}

// ===== 距离门 `SaleRange_Gate@0x6f5e35e0` =====

/// 选择子 0＝`Misc::ItemSaleAggroRange`（购买核与两类订单处理器之零）。
pub const SALE_RANGE_SELECTOR_ITEM: i32 = 0;
/// 选择子 1＝`Misc::UnitSaleAggroRange`（原版 600，唯一非零默认）。
pub const SALE_RANGE_SELECTOR_UNIT: i32 = 1;
/// 选择子 2＝`Misc::AbilSaleAggroRange`（能力购买链 `0x6f3db5a1: mov ecx,2`）。
pub const SALE_RANGE_SELECTOR_ABIL: i32 = 2;
/// `Unit_FindClosestInRange` 的 filter 位（`0x0e`）与 flags（`0x1f`）。
pub const SEARCH_FILTER: u32 = 0x0e;
pub const SEARCH_FLAGS: u32 = 0x1f;

/// 距离门输入。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SaleRangeInput {
    pub selector: i32,
    /// target 的 `vt+0xec` owner 槽（只有 `≥ 12`＝中立商店/中立被动所有才进门）。
    pub target_owner_slot: i32,
    /// 选择子对应的 aggro range 读数（`0x6f02a4b0`；默认 `0/600/0`）。
    pub range: f32,
    /// `[searcher] != 0`（调用方已给搜索者，免 `Unit_FindClosestInRange`）。
    pub searcher_present: bool,
    /// `Unit_FindClosestInRange(filter=0x0e, flags=0x1f)` 是否命中。
    pub search_hit: bool,
    /// `0x6f3ffab0(target, searcher, &range)` 过滤是否通过。
    pub filter_ok: bool,
}

/// `SaleRange_Gate@0x6f5e35e0`：通过即返 `Some(0xd000f)`（默认上前订单），否则 `None`。
pub fn sale_range_gate(i: &SaleRangeInput) -> Option<u32> {
    if i.target_owner_slot < SHOP_SLOT_COUNT as i32 {
        return None;
    }
    if !matches!(
        i.selector,
        SALE_RANGE_SELECTOR_ITEM | SALE_RANGE_SELECTOR_UNIT | SALE_RANGE_SELECTOR_ABIL
    ) {
        return None;
    }
    if i.range <= 0.0 {
        return None;
    }
    if !i.searcher_present && !i.search_hit {
        return None;
    }
    if !i.filter_ok {
        return None;
    }
    Some(ORDER_APPROACH_SHOP)
}

// ===== 顾客选择（`0x6f3d80b0`）与买家查找（`GetBuyer@0x6f3f9370`） =====

/// `0x6f3fd450(ecx=ability; [idx])`：`((0x80 << idx) & [ability+0x20]) == 0`
/// 即该玩家的服务位**未置**（12 名玩家占标志字 bit7..bit18）。
pub fn service_mask(flags_20: u32, idx: i32) -> bool {
    if !(0..SHOP_SLOT_COUNT as i32).contains(&idx) {
        return false;
    }
    let bit = 0x80u32 << (idx as u32);
    (bit & flags_20) == 0
}

/// `0x6f3dcee0(ecx=ability; [unit])` 报错码体的探针面。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ErrorCodeProbes {
    /// 目标 `vt+0xec` owner 槽。
    pub owner_slot: i32,
    /// `0x6f3fd4e0(ability)` 非零（`==0` → `0x52`）。
    pub fd4e0: bool,
    /// `[unit+0x248] & 0x200`。
    pub flag_248_200: bool,
    /// `[unit+0x5c] & 0x40000000`（商店类目标位）。
    pub flag_5c_31: bool,
    /// `[unit+0x20] & 1`。
    pub flag_20_1: bool,
    /// `0x6f1e7af0(unit)` 非零（`==0` → `0x72`）。
    pub f1e7af0: bool,
    /// `0x6f6518d0(unit)` 非零（`==0` → `0x13`，即 `Unit_HasInventory`）。
    pub f6518d0: bool,
    /// `[unit+0x1f8]` 库存能力 `+0x3c`（`> 0 → 0xd9`）。
    pub inv_3c: i32,
    /// `0x6f66ea60(unit, 1)` 非零（→ `0x8c`）。
    pub f66ea60: bool,
}

/// 报错码（0＝无错）。
pub fn error_code(p: &ErrorCodeProbes) -> u8 {
    if p.owner_slot >= SHOP_SLOT_COUNT as i32 {
        return 0xdd;
    }
    if !p.fd4e0 {
        return 0x52;
    }
    if p.flag_248_200 {
        return 0x8d;
    }
    if p.flag_5c_31 {
        return 0xa2;
    }
    if p.flag_20_1 {
        return 0xaa;
    }
    if !p.f1e7af0 {
        return 0x72;
    }
    if !p.f6518d0 {
        return 0x13;
    }
    if p.inv_3c > 0 {
        return 0xd9;
    }
    if p.f66ea60 {
        return 0x8c;
    }
    0
}

/// `0x6f3d80b0(ecx=ability; [unit])` 决策树落点。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuyerPick {
    /// `0x6f3fd450 == 0`：该玩家服务位已置（已被本店服务）——无动作。
    AlreadyServed,
    /// 目标非 rawcode 对象或非商店类（`[+0x5c]` bit30 为 0）——无动作。
    NotShopTarget,
    /// 走兜底：报错码非 0，中止且不提交。
    Error(u8),
    /// 走兜底：提交购买/售卖（`0x6f3da8d0`）。
    Submit,
}

/// `pick_buyer` 输入。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PickBuyerInput {
    /// `GetBuyer(ability; player, 0, 0, 0)` 是否非 0。
    pub buyer_present: bool,
    /// 买家对象首字节（`[buyer+0x33]`；`'A'..='Z'` 为 rawcode 对象）。
    pub buyer_rawcode_first: u8,
    /// `[buyer+0x5c] & 0x40000000`。
    pub buyer_flag_5c_31: bool,
    /// `[ability+0x20]` 服务位字。
    pub ability_flags_20: u32,
    /// 目标 `vt+0xec` owner 槽（服务位下标）。
    pub player_idx: i32,
    /// 兜底报错码体读数。
    pub error: ErrorCodeProbes,
}

/// `pick_buyer`：决策树按证据档 `F-PICK-*` 五组。
pub fn pick_buyer(i: &PickBuyerInput) -> BuyerPick {
    if !i.buyer_present {
        return fallback(i);
    }
    if !service_mask(i.ability_flags_20, i.player_idx) {
        return BuyerPick::AlreadyServed;
    }
    if i.buyer_rawcode_first.wrapping_sub(b'A') > 0x19 {
        return fallback(i);
    }
    if !i.buyer_flag_5c_31 {
        return BuyerPick::NotShopTarget;
    }
    fallback(i)
}

fn fallback(i: &PickBuyerInput) -> BuyerPick {
    let code = error_code(&i.error);
    if code != 0 {
        BuyerPick::Error(code)
    } else {
        BuyerPick::Submit
    }
}

/// `GetBuyer@0x6f3f9370` 的槽表单元（`enu+0xc0`，stride `0xc`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BuyerSlot {
    /// 句柄对 `(pair_b & pair_a) == -1` 的取反（非空句柄）。
    pub handle_present: bool,
    /// `0x6f044150` 解析结果（`None`＝空）。
    pub unit: Option<i32>,
    /// `0x6f1ccf30(mgr, 0, playerIdx) != 0`（本店只服务该玩家）。
    pub registered_here: bool,
    /// `0x6f651470(buyer, 0, powerup) == 0`（该买家**不能**收该物时采用）。
    pub cannot_take: bool,
}

/// `GetBuyer(enu; [playerIdx, a1, a2, powerup])`。
///
/// 1. `playerIdx >= 12` → 0；
/// 2. 直取 `enu+0xc0 + playerIdx*0xc`（空句柄 → 解析为空）；
/// 3. 解析为空且 `a1 != 0` → 回退臂：扫 12 槽（`registered_here` 为假则跳过、
///    句柄须非空且解析非空；`a2 == 0` 直接采用，否则须 `cannot_take`）；
/// 4. 12 槽全不满足 → 返首个（槽 0）解析结果（可能为 0）。
pub fn get_buyer(
    slots: &[BuyerSlot; SHOP_SLOT_COUNT],
    player_idx: i32,
    a1: bool,
    a2: bool,
    _powerup: bool,
) -> i32 {
    if !(0..SHOP_SLOT_COUNT as i32).contains(&player_idx) {
        return 0;
    }
    let direct = slots[player_idx as usize];
    if direct.handle_present {
        if let Some(u) = direct.unit {
            return u;
        }
    }
    if !a1 {
        return 0;
    }
    for slot in slots.iter() {
        if !slot.registered_here || !slot.handle_present {
            continue;
        }
        let Some(u) = slot.unit else { continue };
        if a2 && !slot.cannot_take {
            continue;
        }
        return u;
    }
    slots[0].unit.unwrap_or(0)
}

/// 全店操作（`AddItemToAllStock@0x6f1d9fb0` → 枚举器 `0x6f02f230(ecx='Asid',
/// edx=0x6f4122a0)` 逐店回调；`RemoveItemFromAllStock@0x6f1f2d30` → `0x6f40eb50`）。
///
/// `itemId == 0` 或查无 → 不枚举；否则对每店施加 [`AllStockOp::apply`]。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AllStockOp {
    /// `{+0 itemId, +4 max, +8 cur, +0xc 1}` → `AddItemToStock(abil;[itemId,cur,max])`。
    Add { item_id: u32, cur: i32, max: i32 },
    /// `{itemId,0,0,0}` → `RemoveItemFromStock(abil;[itemId])`。
    Remove { item_id: u32 },
}

impl AllStockOp {
    /// 对单店施加（`Add` 需物品默认值；`Remove` 不需）。
    pub fn apply(self, shop: &mut ShopStock, db: &ItemDb) {
        match self {
            AllStockOp::Add { item_id, cur, max } => {
                if item_id == 0 {
                    return;
                }
                let Some(stats) = db.get(item_id) else { return };
                shop.add_item_to_stock(item_id, cur, max, ItemDefaults::of(stats));
            }
            AllStockOp::Remove { item_id } => {
                if item_id == 0 || !db.contains(item_id) {
                    return;
                }
                shop.remove_item_from_stock(item_id);
            }
        }
    }
}

// ===== 售卖事件（`Unit_EmitSellItem@0x6f65f2d0`；E-0309 增补五 事实五／I24） =====

/// `Unit_EmitSellItem(shop, buyer, item)` 的事件载荷。
///
/// 玩家级 `0x6f243fd0` 写四槽：`+0x20/+0x24`＝店主玩家、`+0x2c/+0x30`＝商店、
/// `+0x38/+0x3c`＝买家、`+0x44/+0x48`＝物品；单位级 `0x80320` 写三槽：
/// `+0x20/+0x24`＝商店、`+0x2c/+0x30`＝买家、`+0x38/+0x3c`＝物品。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SellItemEvent {
    pub shop_player: i32,
    pub shop: i32,
    pub buyer: i32,
    pub item: i32,
}

impl SellItemEvent {
    /// 先发玩家级 `0x8030f`、再发单位级 `0x80320`。
    pub const KEYS: [u32; 2] = [
        crate::world_runtime::item::SELL_EVENT_PLAYER_SELL,
        crate::world_runtime::item::SELL_EVENT_UNIT_SELL,
    ];

    /// `GetSoldItem@0x6f1e4ad0`：四键（`0x8030f/0x80315/0x80320/0x80326`）精确匹配；
    /// 错键或空现场返 `0`。
    pub fn item_for_key(&self, key: u32, context_present: bool) -> i32 {
        if !context_present || !crate::world_runtime::item::SELL_EVENT_KEYS.contains(&key) {
            return 0;
        }
        self.item
    }
}

#[cfg(test)]
mod tests {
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
}
