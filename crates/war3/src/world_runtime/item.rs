//! 物品与库存系统运行时域（E-0309 首批可落码契约 I1–I6＋增补一 U-I1/U-I2/U-I4
//! 消费；2026-12-02 I2-W 写码窗，纯消费零新取证）。
//!
//! 证据来源：`docs/evidence/e0309.md` Q1–Q5 与增补一；验收向量＝
//! `evidence/summaries/e0309-item-emu.txt`（62/62）与 `e0309-item-static.txt`
//! （65/65）。子模块：[`slk`]（I1 `ItemData.slk`／`CItemClass`）、[`inventory`]
//! （I2/I3/I4 `CAbilityInventory` 六格槽／门控／事件／`abilList`）、[`bonus`]
//! （I5＋U-I2 `vt+0x2d4` 写入槽）、[`pool`]（I6＋U-I4 `CItemPool`）。
//!
//! 边界声明（未闭项不猜测填补；编号顺延 E-0309 既有 U-I1..U-I4，全文见
//! `docs/evidence/e0309.md` 消费注记一）：
//! - U-I3：商店购买扣金／距离门／补货计时器（沿留，本域零落码）；
//! - U-I5：`CItem_InitFromType@0x6f63b4e0` 的 `ItemData` 行→实例装载规则
//!   （标志位／abilList／cooldownID／uses 的列映射与转换）未逐——
//!   [`ItemState::new`] **不装载标志位**，全部字段显式给定；
//! - U-I6：`Unit_AddItem@0x6f64be90` 内层 `Unit_CanAddItem` 实参、
//!   `AInv_UsePowerup@0x6f54e550`／`AInv_IsFull@0x6f540cc0`／
//!   `AInv_CanPowerup@0x6f5272e0`／`FUN_6f6528a0` 体未逐——三谓词显式注入；
//! - U-I7：`FUN_6f639ed0` 冷却组键读取体与 `AInv+0xc0` 分组同步（E-0309 Q3
//!   沿留）——不落码；
//! - U-I8：`0x6f8806a0` 阈值 r 生成体未取证——[`pool::ItemPool::place_random_pick`]
//!   以显式 r 落抽取核；
//! - U-I9：`ChooseRandomItem/Ex` 过滤核 `0x6f639b20` 未逐——零落码；
//! - U-I10：`'Aamk'`（`CAbilityAttributeModSkill`）装载字段未证——写入槽落码，
//!   数值显式给定；`'AIab'` 是 `AbilityData.slk` `code` 列值（类 fourCC）非行键，
//!   装载体按实例行键取 `Data{A,B,C}{level}`，行→类绑定由宿主显式登记；
//! - U-I11：物品事件发射包装体族填充体（`FUN_6f24d0b0/24d3c0/24ce50`）内部、
//!   `GetManipulatedItem` 两路解析体（`0x6f248040`/`0x6f6678d0`）内部与跳表
//!   default 臂未逐；非 powerup 入槽路径的 PICKUP 发射站
//!   （`Unit_EmitPickup@0x6f65d5c0` callers）未取——入槽不自动发 PICKUP；
//! - U-I12：物品挂载→绿字注入三槽的调用站实参（`AHer_ModifyStr/Agi/Int` 的
//!   `permanent` 取值）未证——见 [`crate::world_runtime::hero::attrs::apply_attr_bonus_delta`]；
//! - U-I13：`CreateItemPool@0x6f1de230`／`DestroyItemPool@0x6f1df680` 构造/析构体
//!   未取证——池由宿主显式建立。

pub mod bonus;
pub mod enumerate;
pub mod init;
pub mod inventory;
pub mod pool;
pub mod random;
pub mod restock_timer;
pub mod shop;
pub mod slk;

use crate::world_runtime::attack_find_ability::FOURCC_ITEM;

/// fourCC 'item'（物品类型常量，`FUN_6f63a8d0`；E-0257 增补六／E-0309 Q1）。
pub const ITEM_FOURCC: u32 = FOURCC_ITEM;

/// `CItem` vtable（RTTI `CItem`，E-0309 Q1）。
pub const CITEM_VTABLE: u32 = 0x6fa4_a2ec;
/// `vt+0x64` GetPlayer（owner player index）。
pub const CITEM_VT_GET_PLAYER: u32 = 0x6f63_ad70;
/// `vt+0x84` Hide（`RemoveItem@0x6f1f2d00` 先调此槽再调 `vt+0x124(&0.0f)`）。
pub const CITEM_VT_HIDE: u32 = 0x6f63_b200;
/// `vt+0xb8` 位置提供者（`GetItemX/Y@0x6f1e2d00/2d40` 经 `FUN_6f03b720` 读取）。
pub const CITEM_VT_POSITION: u32 = 0x6f63_ad90;
/// `vt+0x124` SetLife/Destroy（`RemoveItem` 的 `vt+0x124(&0.0f)`）。
pub const CITEM_VT_SET_LIFE: u32 = 0x6f63_d710;
/// `vt+0x16c` 碰撞半径 1.0（E-0250 增补八）。
pub const CITEM_VT_COLLISION_RADIUS: u32 = 0x6f63_d170;
/// `vt+0x180` 世界放置（对接 `FUN_6f635de0` 放置链）。
pub const CITEM_VT_PLACE: u32 = 0x6f63_7630;
/// `vt+0x1ac` `CItem_InitFromType`（装载规则未取证＝U-I5）。
pub const CITEM_VT_INIT_FROM_TYPE: u32 = 0x6f63_b4e0;

// ===== `[CItem + 0x20]` 十枚标志位（E-0309 Q1） =====

/// bit 0：`hidden`（`IsItemVisible@0x6f1e7cd0`＝`(~[+0x20]) & 1`）。
pub const ITEM_FLAG_HIDDEN: u32 = 0x0001;
/// bit 3：`invulnerable`（`IsItemInvulnerable@0x6f1e7c10`）。
pub const ITEM_FLAG_INVULNERABLE: u32 = 0x0008;
/// bit 6：`perishable`（来自 `ItemData.slk` `perishable` 列）。
pub const ITEM_FLAG_PERISHABLE: u32 = 0x0040;
/// bit 7：`dropOnDeath`（`SetItemDropOnDeath@0x6f1f5bd0`）。
pub const ITEM_FLAG_DROP_ON_DEATH: u32 = 0x0080;
/// bit 8：`pickedUpOnce`（防重复计入 `[player+0x254]` 拾取统计；`UnitAddItemById` 预先置位）。
pub const ITEM_FLAG_PICKED_UP_ONCE: u32 = 0x0100;
/// bit 9：`usable`（`CItem_GetOrder@0x6f63ab40` 门控）。
pub const ITEM_FLAG_USABLE: u32 = 0x0200;
/// bit 10：`droppable`（`SetItemDroppable@0x6f1f5c00`）。
pub const ITEM_FLAG_DROPPABLE: u32 = 0x0400;
/// bit 11：`powerup`（`IsItemPowerup@0x6f1e7c90`）。
pub const ITEM_FLAG_POWERUP: u32 = 0x0800;
/// bit 12：`zeroCharges` 哨兵（`CItem_Init` 当 `uses==0` 置位；无限次——`CItem_ConsumeCharge` 跳过递减）。
pub const ITEM_FLAG_ZERO_CHARGES: u32 = 0x1000;
/// bit 13：`pawnable`（`IsItemPawnable@0x6f1e7c70`）。
pub const ITEM_FLAG_PAWNABLE: u32 = 0x2000;

// ===== 六枚物品事件码（E-0309 Q2/Q3；common.j 常量 48/49/50 与 85/86/87，E-0263 语料对合） =====

/// 玩家 `EVENT_PLAYER_UNIT_DROP_ITEM`（48）：`Unit_EmitDrop@0x6f65c8b0` 经 `0x6f243290`。
pub const ITEM_EVENT_PLAYER_DROP: u32 = 0x80230;
/// 玩家 `EVENT_PLAYER_UNIT_PICKUP_ITEM`（49）：`Unit_EmitPickup@0x6f65d5c0` 经 `0x6f2437b0`。
pub const ITEM_EVENT_PLAYER_PICKUP: u32 = 0x80231;
/// 玩家 `EVENT_PLAYER_UNIT_USE_ITEM`（50）：`Unit_EmitUseItem@0x6f660470` 经 `0x6f244e90`。
pub const ITEM_EVENT_PLAYER_USE: u32 = 0x80232;
/// 单位 `EVENT_UNIT_DROP_ITEM`（85）。
pub const ITEM_EVENT_UNIT_DROP: u32 = 0x80255;
/// 单位 `EVENT_UNIT_PICKUP_ITEM`（86）。
pub const ITEM_EVENT_UNIT_PICKUP: u32 = 0x80256;
/// 单位 `EVENT_UNIT_USE_ITEM`（87）。
pub const ITEM_EVENT_UNIT_USE: u32 = 0x80257;

// ===== 售卖/典当事件四键（`GetSoldItem@0x6f1e4ad0` 跳表 0x6f1e4b34/2f1e4b40；E-0309 增补五 事实三/五） =====

/// 玩家 `EVENT_PLAYER_UNIT_SELL_ITEM`（271）。
pub const SELL_EVENT_PLAYER_SELL: u32 = 0x8030F;
/// 玩家 `EVENT_PLAYER_UNIT_PAWN_ITEM`（277）。
pub const SELL_EVENT_PLAYER_PAWN: u32 = 0x80315;
/// 单位 `EVENT_UNIT_SELL_ITEM`（288）。
pub const SELL_EVENT_UNIT_SELL: u32 = 0x80320;
/// 单位 `EVENT_UNIT_PAWN_ITEM`（294）。
pub const SELL_EVENT_UNIT_PAWN: u32 = 0x80326;

/// `GetSoldItem` 精确匹配的四键。
pub const SELL_EVENT_KEYS: [u32; 4] = [
    SELL_EVENT_PLAYER_SELL,
    SELL_EVENT_PLAYER_PAWN,
    SELL_EVENT_UNIT_SELL,
    SELL_EVENT_UNIT_PAWN,
];

/// 物品事件种类（丢弃／拾取／使用）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemEventKind {
    Drop,
    Pickup,
    Use,
}

impl ItemEventKind {
    pub const ALL: [ItemEventKind; 3] = [
        ItemEventKind::Drop,
        ItemEventKind::Pickup,
        ItemEventKind::Use,
    ];

    /// 玩家桶键（`0x80230..232`）。
    pub const fn player_key(self) -> u32 {
        match self {
            ItemEventKind::Drop => ITEM_EVENT_PLAYER_DROP,
            ItemEventKind::Pickup => ITEM_EVENT_PLAYER_PICKUP,
            ItemEventKind::Use => ITEM_EVENT_PLAYER_USE,
        }
    }

    /// 单位自桶键（`0x80255..257`）。
    pub const fn unit_key(self) -> u32 {
        match self {
            ItemEventKind::Drop => ITEM_EVENT_UNIT_DROP,
            ItemEventKind::Pickup => ITEM_EVENT_UNIT_PICKUP,
            ItemEventKind::Use => ITEM_EVENT_UNIT_USE,
        }
    }

    /// 一次发射的键序＝玩家键先、单位键后（证据档三发射体列序：
    /// 「玩家 `0x80230` (`0x6f243290`) + 单位 `0x80255`」）。
    pub const fn emission_keys(self) -> [u32; 2] {
        [self.player_key(), self.unit_key()]
    }

    /// 键→(种类, 是否玩家桶键)；六枚之外＝None。
    pub const fn from_key(key: u32) -> Option<(ItemEventKind, bool)> {
        match key {
            ITEM_EVENT_PLAYER_DROP => Some((ItemEventKind::Drop, true)),
            ITEM_EVENT_PLAYER_PICKUP => Some((ItemEventKind::Pickup, true)),
            ITEM_EVENT_PLAYER_USE => Some((ItemEventKind::Use, true)),
            ITEM_EVENT_UNIT_DROP => Some((ItemEventKind::Drop, false)),
            ITEM_EVENT_UNIT_PICKUP => Some((ItemEventKind::Pickup, false)),
            ITEM_EVENT_UNIT_USE => Some((ItemEventKind::Use, false)),
            _ => None,
        }
    }
}

/// `GetManipulatedItem@0x6f1e32e0` 跳表（`0x6f1e3344`/`0x6f1e3350`）的两路。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManipulatedItemRoute {
    /// case 0：`0x80230/0x80231/0x80232` → 臂 `0x6f1e3303` → 解析体 `0x6f248040`。
    Player,
    /// case 1：`0x80255/0x80256/0x80257` → 臂 `0x6f1e332c` → 解析体 `0x6f6678d0`。
    Unit,
}

impl ManipulatedItemRoute {
    /// 跳表 case 下标。
    pub const fn case_index(self) -> u8 {
        match self {
            ManipulatedItemRoute::Player => 0,
            ManipulatedItemRoute::Unit => 1,
        }
    }

    /// case 臂地址（static 摘要 §3）。
    pub const fn arm_va(self) -> u32 {
        match self {
            ManipulatedItemRoute::Player => 0x6f1e_3303,
            ManipulatedItemRoute::Unit => 0x6f1e_332c,
        }
    }

    /// 被操作物品解析体地址（体内部未取证＝U-I11）。
    pub const fn resolver_va(self) -> u32 {
        match self {
            ManipulatedItemRoute::Player => 0x6f24_8040,
            ManipulatedItemRoute::Unit => 0x6f66_78d0,
        }
    }
}

/// 跳表精确覆盖的六枚事件键（static 摘要 §3 顺序）。
pub const MANIPULATED_ITEM_KEYS: [u32; 6] = [
    ITEM_EVENT_PLAYER_DROP,
    ITEM_EVENT_PLAYER_PICKUP,
    ITEM_EVENT_PLAYER_USE,
    ITEM_EVENT_UNIT_DROP,
    ITEM_EVENT_UNIT_PICKUP,
    ITEM_EVENT_UNIT_USE,
];

/// `GetManipulatedItem` 跳表：六枚物品事件键→两路；其余键＝None（default 臂
/// 行为未取证，不猜）。
pub const fn manipulated_item_route(event_key: u32) -> Option<ManipulatedItemRoute> {
    match ItemEventKind::from_key(event_key) {
        Some((_, true)) => Some(ManipulatedItemRoute::Player),
        Some((_, false)) => Some(ManipulatedItemRoute::Unit),
        None => None,
    }
}

/// 物品最大挂载能力槽数（`CItem_Activate@0x6f6387f0`：`cmp ecx, 4; jae`）。
pub const ITEM_ABILITY_SLOTS: usize = 4;

/// `CItem` 核心状态（E-0309 Q1 布局；挂于执行域物品表，键＝物品句柄）。
///
/// 字段名后缀＝原版对象偏移。`CItem_InitFromType`（slk 行→实例）装载规则
/// 未取证（U-I5）：[`ItemState::new`] 只置类型与位置，其余取零初值。
#[derive(Debug, Clone, PartialEq)]
pub struct ItemState {
    /// `+0x20` 标志位（[`ITEM_FLAG_HIDDEN`] 等十枚）。
    pub flags_20: u32,
    /// `+0x30` 类型 fourCC（`GetItemTypeId@0x6f1e2cc0`）。
    pub type_id_30: u32,
    /// `+0x74` 玩家索引（`GetItemPlayer` 的 `vt+0x64` 读面；`SetItemPlayer` 写面）。
    /// 装载规则未证（U-I5）：产品初值 `-1`＝地面未持有。
    pub player_74: i32,
    /// `+0xcc` 丢弃句柄（`SetItemDropID@0x6f1f5bb0` 直写 `unitId`）。
    pub drop_id_cc: i32,
    /// `+0x80` user data（`GetItemUserData@0x6f1e2ce0`）。
    pub user_data_80: i32,
    /// `+0x84` 当前充能（`GetItemCharges@0x6f1e2be0`）。
    pub charges_84: i32,
    /// `+0x8c..+0x90` `CAgentPtr<CUnit>` 持有者（`IsItemOwned@0x6f1e7c30`；产品＝单位句柄）。
    pub owner_8c: Option<i32>,
    /// `+0x98` 已挂载能力计数。
    pub ability_count_98: u32,
    /// `+0x9c` 起 4 槽 `CAgentPtr<CAbility>`（stride 0xc；产品＝能力 fourCC，0＝空）。
    pub abilities_9c: [u32; ITEM_ABILITY_SLOTS],
    /// `abilList` 逗号分隔串（`CItemDB` 条目 `+0x98`；实例装载带未证＝U-I5，显式给定）。
    pub abil_list: String,
    /// 世界坐标（`vt+0xb8` 位置提供者读面）。
    pub x: f32,
    pub y: f32,
    /// 地面实体已隐藏（`CItem_Activate` 非 powerup 调 `vt+0x84()`；产品以独立旗承载，
    /// 不推定 `Hide` 对 `+0x20` bit0 的位写）。
    pub ground_entity_hidden: bool,
    /// 已销毁（`vt+0x124(&0.0f)`／`[item+0x54]->vt[0](&0.0f, 1)`＋`0x6f63a1f0`）。
    pub destroyed: bool,
}

impl ItemState {
    /// 新建物品（`CreateItem_core@0x6f63a040` 的产品面：类型＋位置；装载规则未证）。
    pub fn new(type_id: u32, x: f32, y: f32) -> Self {
        ItemState {
            flags_20: 0,
            type_id_30: type_id,
            user_data_80: 0,
            charges_84: 0,
            player_74: -1,
            drop_id_cc: 0,
            owner_8c: None,
            ability_count_98: 0,
            abilities_9c: [0; ITEM_ABILITY_SLOTS],
            abil_list: String::new(),
            x,
            y,
            ground_entity_hidden: false,
            destroyed: false,
        }
    }

    /// `IsItemVisible@0x6f1e7cd0`＝`(~[+0x20]) & 1`。
    pub fn is_visible(&self) -> bool {
        self.flags_20 & ITEM_FLAG_HIDDEN == 0
    }

    /// `IsItemInvulnerable@0x6f1e7c10`（bit 3）。
    pub fn is_invulnerable(&self) -> bool {
        self.flags_20 & ITEM_FLAG_INVULNERABLE != 0
    }

    /// `IsItemPowerup@0x6f1e7c90`（bit 11）。
    pub fn is_powerup(&self) -> bool {
        self.flags_20 & ITEM_FLAG_POWERUP != 0
    }

    /// `IsItemPawnable@0x6f1e7c70`（bit 13）。
    pub fn is_pawnable(&self) -> bool {
        self.flags_20 & ITEM_FLAG_PAWNABLE != 0
    }

    /// `IsItemOwned@0x6f1e7c30`（`+0x8c..+0x90` 持有者非空）。
    pub fn is_owned(&self) -> bool {
        self.owner_8c.is_some()
    }

    /// 位写原语（`SetItem*` 族的置位／清位；`SetItemDropOnDeath`／`SetItemDroppable` 用）。
    pub fn set_flag(&mut self, flag: u32, on: bool) {
        if on {
            self.flags_20 |= flag;
        } else {
            self.flags_20 &= !flag;
        }
    }
}

/// `SetItemCharges@0x6f1f5b50`（E-0309 Q1；真字节 6/6）：`charges<=0` 夹紧为 0 并置
/// `0x1000` 哨兵，`charges>0` 写入并清 `0x1000`。
pub fn set_item_charges(item: &mut ItemState, charges: i32) {
    if charges <= 0 {
        item.charges_84 = 0;
        item.flags_20 |= ITEM_FLAG_ZERO_CHARGES;
    } else {
        item.charges_84 = charges;
        item.flags_20 &= !ITEM_FLAG_ZERO_CHARGES;
    }
}

/// `CItem_ConsumeCharge@0x6f63df90` 的可观察结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ConsumeOutcome {
    /// 是否执行了 `dec [item+0x84]`。
    pub decremented: bool,
    /// 是否到达发射步（`Unit_EmitUseItem@0x6f660470`：玩家 `0x80232`＋单位 `0x80257`）。
    pub use_event_emitted: bool,
    /// 是否进入销毁（`[item+0x54]->vt[0](&0.0f, 1)`＋`0x6f63a1f0`）。
    pub destroyed: bool,
}

/// `CItem_ConsumeCharge@0x6f63df90`（E-0309 增补一 U-I1；真字节四态 12/12）：
///
/// 1. `[+0x20] & 0x1000`（无限次哨兵）为 0 时：`[+0x84] <= 0` 直接返回，否则 `dec`；
/// 2. 解析持有者 `[item+0x8c..+0x90]` 调 `Unit_EmitUseItem`（`emit_use(持有者)`）；
/// 3. 非无限次且 `perishable`（`& 0x40`）且 `[+0x84] == 0` → 销毁。
///
/// 尾跳 `0x6f359900` 刷新 UI＝呈现域，不入本模型。
pub fn consume_charge<F>(item: &mut ItemState, mut emit_use: F) -> ConsumeOutcome
where
    F: FnMut(Option<i32>),
{
    let infinite = item.flags_20 & ITEM_FLAG_ZERO_CHARGES != 0;
    let mut out = ConsumeOutcome::default();
    if !infinite {
        if item.charges_84 <= 0 {
            return out;
        }
        item.charges_84 -= 1;
        out.decremented = true;
    }
    emit_use(item.owner_8c);
    out.use_event_emitted = true;
    out.destroyed = !infinite && item.flags_20 & ITEM_FLAG_PERISHABLE != 0 && item.charges_84 == 0;
    if out.destroyed {
        item.destroyed = true;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_keys_and_routes_pinned() {
        assert_eq!(
            MANIPULATED_ITEM_KEYS,
            [0x80230, 0x80231, 0x80232, 0x80255, 0x80256, 0x80257]
        );
        for kind in ItemEventKind::ALL {
            let [p, u] = kind.emission_keys();
            assert_eq!(
                manipulated_item_route(p),
                Some(ManipulatedItemRoute::Player)
            );
            assert_eq!(manipulated_item_route(u), Some(ManipulatedItemRoute::Unit));
            assert_eq!(ItemEventKind::from_key(p), Some((kind, true)));
            assert_eq!(ItemEventKind::from_key(u), Some((kind, false)));
        }
        // 六枚之外（含相邻键与 widget 死亡键 0x80259）不落跳表。
        for key in [
            0x8022f, 0x80233, 0x80254, 0x80258, 0x80259, 0x80214, 0x80235, 0,
        ] {
            assert_eq!(manipulated_item_route(key), None, "key={key:#x}");
        }
        assert_eq!(ManipulatedItemRoute::Player.case_index(), 0);
        assert_eq!(ManipulatedItemRoute::Unit.case_index(), 1);
    }

    #[test]
    fn ten_flags_are_distinct_bits() {
        let all = [
            ITEM_FLAG_HIDDEN,
            ITEM_FLAG_INVULNERABLE,
            ITEM_FLAG_PERISHABLE,
            ITEM_FLAG_DROP_ON_DEATH,
            ITEM_FLAG_PICKED_UP_ONCE,
            ITEM_FLAG_USABLE,
            ITEM_FLAG_DROPPABLE,
            ITEM_FLAG_POWERUP,
            ITEM_FLAG_ZERO_CHARGES,
            ITEM_FLAG_PAWNABLE,
        ];
        let mut or = 0u32;
        for f in all {
            assert_eq!(f.count_ones(), 1);
            assert_eq!(or & f, 0);
            or |= f;
        }
        assert_eq!(or, 0x3fc9);
    }
}
