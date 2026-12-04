//! `CAbilityInventory`（'AInv'，`[CUnit+0x1f8]`）六格槽与门控（E-0309 契约
//! I2/I3/I4；2026-12-02 I2-W 写码窗，纯消费零新取证）。
//!
//! 证据：`docs/evidence/e0309.md` Q2/Q3 与增补一 U-I1；`docs/evidence/e0253.md` §3
//! （`UnitAddItemById@0x6f1fa700` native 体）；E-0257 增补六（`FUN_6f52b590` 容器
//! 包含、`FindAbility` 快表槽 `[CUnit+0x1f8]`='AInv'）；E-0263 §5/§6（fire 核
//! `FUN_6f245080`、47 键 wrapper 族——物品三键 wrapper `0x6f243290/0x6f2437b0/
//! 0x6f244e90` 与单位自桶发射原语 `FUN_6f65d6e0` 的 callers 表在档）。
//!
//! 落码面（真字节对拍项以 ★ 标）：
//! - ★ `Unit_HasInventory@0x6f6518d0` 5 态、★ `AInv_GetSize@0x6f53b1e0`＝
//!   `min(level_slots, [+0x6c])`、★ `Unit_CanAddItem@0x6f651470` 六路返回码；
//! - 静态 asm 级（无真字节向量，按证据档描述转录）：`AInv_GetSlot@0x6f53bbf0`、
//!   `Unit_AddItem@0x6f64be90`（入槽 vs powerup 分流）、`CItem_Activate@0x6f6387f0`
//!   （4 槽 `abilList` 挂载）、`CItem_Detach@0x6f63d220`（倒序卸载）、
//!   `Unit_RemoveItem@0x6f6775b0`、`CItem_GetOrder@0x6f63ab40`、
//!   `UnitDropItemPoint/Slot@0x6f1fac20/0x6f1fac80`；
//! - `AInv_HasItem@0x6f52b590`：E-0257 asm 逐句（容量降序扫描，已在库落码
//!   [`crate::world_runtime::attack_find_ability::record_contains_6f52b590`]）——
//!   本模块以 6 格库存重写同一扫描序。
//!
//! 边界（不猜测填补；编号见 `docs/evidence/e0309.md` 消费注记一）：
//! - U-I6：`Unit_AddItem` 内层 `Unit_CanAddItem` 实参、`flag` 形参语义；
//!   `AInv_IsFull@0x6f540cc0`／`AInv_CanPowerup@0x6f5272e0`／`FUN_6f6528a0` 三谓词
//!   体未逐（显式注入）；`AInv_UsePowerup@0x6f54e550` 即用效果体未逐——powerup
//!   路径只落「写持有者→发 PICKUP→销毁」；
//! - U-I7：`FUN_6f639ed0` 冷却组键与 `AInv+0xc0/+0xbc` 分组同步——不落码；
//! - U-I11：非 powerup 入槽路径的 PICKUP 发射站未取——入槽不自动发 PICKUP；
//!   `abilList` 分隔符按证据档正文「逗号」（static check `sep_str_abillist`＝
//!   `" ,-_\t"`@0x6F9B7C08 的实参归属待核）；「挂到单位」对单位能力链的位写
//!   未证——只记录于 `[item+0x9c]` 产品面；
//! - `CItem_DropAt@0x6f63cc10` 的落地放置链（`vt+0x180`→`FUN_6f635de0` 邻位
//!   搜索）未证——物品位置取单位位置（`Unit_RemoveItem` 的「读单位位置」）；
//! - `CItem_GetOrder` 的「激活命令 ID」取数槽未证——返回首个非空挂载能力 fourCC。

use crate::world_runtime::item::{ItemEventKind, ItemState};

/// fourCC 'AInv'（物品栏能力 kind；`FUN_6f53b6f0`）。
pub const FOURCC_AINV: u32 = crate::world_runtime::attack_find_ability::FOURCC_AINV;
/// `CAbilityInventory` vtable（RTTI，E-0309 Q2）。
pub const AINV_VTABLE: u32 = 0x6f9f_ab6c;
/// `[CUnit + 0x1f8]`＝'AInv' 快表槽（`FindAbility@0x6f46f440`）。
pub const UNIT_OFF_AINV_1F8: u32 = 0x1f8;

/// `Unit_HasInventory@0x6f6518d0`（★ 真字节 5/5）。
pub const FN_UNIT_HAS_INVENTORY: u32 = 0x6f65_18d0;
/// `AInv_GetSize@0x6f53b1e0`（★ 真字节 4/4）。
pub const FN_AINV_GET_SIZE: u32 = 0x6f53_b1e0;
/// `AInv_GetSlot@0x6f53bbf0`。
pub const FN_AINV_GET_SLOT: u32 = 0x6f53_bbf0;
/// `AInv_HasItem@0x6f52b590`（E-0257 asm 逐句）。
pub const FN_AINV_HAS_ITEM: u32 = 0x6f52_b590;
/// `Unit_CanAddItem@0x6f651470`（★ 真字节 6/6）。
pub const FN_UNIT_CAN_ADD_ITEM: u32 = 0x6f65_1470;
/// `Unit_AddItem@0x6f64be90`。
pub const FN_UNIT_ADD_ITEM: u32 = 0x6f64_be90;
/// `Unit_RemoveItem@0x6f6775b0`。
pub const FN_UNIT_REMOVE_ITEM: u32 = 0x6f67_75b0;
/// `AInv_AddItem@0x6f524800`（找首空槽调 `AInv_AddToSlot@0x6f524870`）。
pub const FN_AINV_ADD_ITEM: u32 = 0x6f52_4800;
/// `AInv_AddToSlot@0x6f524870`。
pub const FN_AINV_ADD_TO_SLOT: u32 = 0x6f52_4870;
/// `AInv_RemoveItem@0x6f549070`。
pub const FN_AINV_REMOVE_ITEM: u32 = 0x6f54_9070;
/// `AInv_UsePowerup@0x6f54e550`（体未逐＝U-I6）。
pub const FN_AINV_USE_POWERUP: u32 = 0x6f54_e550;
/// `AInv_CanPowerup@0x6f5272e0`（体未逐＝U-I6）。
pub const FN_AINV_CAN_POWERUP: u32 = 0x6f52_72e0;
/// `AInv_IsFull@0x6f540cc0`（体未逐＝U-I6）。
pub const FN_AINV_IS_FULL: u32 = 0x6f54_0cc0;
/// `FUN_6f6528a0`（`skip_check==0` 时的携带校验体；未逐＝U-I6）。
pub const FN_UNIT_CAN_CARRY: u32 = 0x6f65_28a0;
/// `CItem_Activate@0x6f6387f0`。
pub const FN_CITEM_ACTIVATE: u32 = 0x6f63_87f0;
/// `CItem_Detach@0x6f63d220`。
pub const FN_CITEM_DETACH: u32 = 0x6f63_d220;
/// `CItem_DropAt@0x6f63cc10`。
pub const FN_CITEM_DROP_AT: u32 = 0x6f63_cc10;
/// `CItem_GetOrder@0x6f63ab40`。
pub const FN_CITEM_GET_ORDER: u32 = 0x6f63_ab40;
/// `Unit_EmitDrop@0x6f65c8b0`。
pub const FN_UNIT_EMIT_DROP: u32 = 0x6f65_c8b0;
/// `Unit_EmitPickup@0x6f65d5c0`。
pub const FN_UNIT_EMIT_PICKUP: u32 = 0x6f65_d5c0;
/// `Unit_EmitUseItem@0x6f660470`。
pub const FN_UNIT_EMIT_USE_ITEM: u32 = 0x6f66_0470;
/// 单位自桶发射原语 `FUN_6f65d6e0`（E-0263：45 callers 连片）。
pub const FN_UNIT_BUCKET_EMIT: u32 = 0x6f65_d6e0;
/// 物品三键的玩家带 wrapper（丢弃／拾取／使用；E-0263 raw：gate→借出→
/// `FUN_6f24d0b0(owner)`/`FUN_6f24d3c0(unit)`/`FUN_6f24ce50(item)`→`FUN_6f245080`）。
pub const FN_ITEM_PLAYER_WRAPPER: [u32; 3] = [0x6f24_3290, 0x6f24_37b0, 0x6f24_4e90];
/// 默认物品订单 id（`DAT_0x6FA4A5D8`＝`0xd0142`）。
pub const ITEM_DEFAULT_ORDER_ID: u32 = 0x00d0_142;
/// `UnitDropItemPoint@0x6f1fac20` 派发的点命令。
pub const ORDER_DROP_ITEM_POINT: u32 = 0x00d0_021;
/// `UnitDropItemSlot@0x6f1fac80` 派发的目标命令基值（`0xd0022 + slot`）。
pub const ORDER_DROP_ITEM_SLOT_BASE: u32 = 0x00d0_022;
/// `UnitAddItemById@0x6f1fa700`（E-0253 §3）。
pub const FN_UNIT_ADD_ITEM_BY_ID: u32 = 0x6f1f_a700;

/// `[unit+0x5c]` bit30＝幻象（`Unit_HasInventory` 允许；`IsUnitIllusion@0x6f1e88c0`）。
pub const UNIT_FLAG_ILLUSION: u32 = 0x4000_0000;
/// `[unit+0x5c]` bit31（`Unit_HasInventory`：非幻象时须为 0；语义未命名）。
pub const UNIT_FLAG_31: u32 = 0x8000_0000;
/// `[unit+0x5c]` bit8（`Unit_CanAddItem` 的 `0x98` 拒码门；E-0308 Q5 记为死亡旗标位）。
pub const UNIT_FLAG_DEAD: u32 = 0x0000_0100;
/// `[unit+0x5c]` bit2（`Unit_CanAddItem`：置位且 `strict_full==0` 时满也不拒；语义未命名）。
pub const UNIT_FLAG_BIT2: u32 = 0x0000_0004;

/// `Unit_CanAddItem` 返回码：可加。
pub const CAN_ADD_OK: u8 = 0x00;
/// `0x12`：无库存（`Unit_HasInventory` 假）。
pub const CAN_ADD_NO_INVENTORY: u8 = 0x12;
/// `0x98`：`[unit+0x5c] & 0x100`。
pub const CAN_ADD_FLAG_100: u8 = 0x98;
/// `0xd4`：`skip_check==0 && !FUN_6f6528a0`。
pub const CAN_ADD_CARRY_CHECK: u8 = 0xd4;
/// `0xd6`：`is_powerup && !AInv_CanPowerup`。
pub const CAN_ADD_POWERUP_DISABLED: u8 = 0xd6;
/// `0x11`：非 powerup 且库存满（`strict_full!=0 || (flags & 4)==0`）。
pub const CAN_ADD_FULL: u8 = 0x11;

/// `CAbilityInventory`（'AInv'）状态（E-0309 Q2 布局）。
///
/// `+0x6c`＝能力实例槽容量上限、`+0x70`＝`CAgentPtr<CItem>` 槽数组（stride 0xc）、
/// `+0x50`＝level/能力数据（等级槽位数经 `vt+0x80` getter `0x6f3f7410`＋
/// `FUN_6f052f30` 取整）。`vt+0x268(0)`＝能力可用谓词（`CAbilityInventory` 的
/// 该槽体未证——显式字段 [`Self::vt268_available`]，缺省可用）。
#[derive(Debug, Clone, PartialEq)]
pub struct AbilityInventory {
    /// `+0x6c` 容量上限。
    pub capacity_6c: u32,
    /// 等级槽位数（`vt+0x80` getter 读数，f32；`AInv_GetSize` 向零截断后与容量取小）。
    pub level_slots: f32,
    /// `+0x70` 槽数组（物品句柄；`None`＝空槽，原版清槽位 `-1`）。
    pub slots: Vec<Option<i32>>,
    /// `vt+0x268(0)` 读数（`Unit_HasInventory` 门：须非 0）。
    pub vt268_available: bool,
    /// `[inv+0x50]` 层的 `DataC`（`0x6f3f74d0` 读数；`AInv_CanPowerup` 与
    /// `Unit_AddItemToSlot` 的合并 `use_pwr` 门源）。产品缺省 0（未装载）——
    /// 注入面见 [`Self::with_data_c`]；装载体未证＝U-I6。
    pub data_c_50: f32,
}

impl AbilityInventory {
    /// 新建库存（`capacity` 个空槽）。
    pub fn new(capacity_6c: u32, level_slots: f32) -> Self {
        AbilityInventory {
            capacity_6c,
            level_slots,
            slots: vec![None; capacity_6c as usize],
            vt268_available: true,
            data_c_50: 0.0,
        }
    }

    /// 覆写 `vt+0x268(0)` 读数（builder）。
    pub fn with_vt268(mut self, available: bool) -> Self {
        self.vt268_available = available;
        self
    }

    /// 覆写 `[inv+0x50]` 的 `DataC` 读数（builder；`AInv_CanPowerup`／`use_pwr` 门源）。
    pub fn with_data_c(mut self, data_c: f32) -> Self {
        self.data_c_50 = data_c;
        self
    }

    /// `AInv_GetSize@0x6f53b1e0`（★）：`min(trunc(level_slots), [+0x6c])`
    /// （`cmovb` 无符号取小）。
    pub fn get_size(&self) -> u32 {
        let lv = crate::world_runtime::motion_angle::fixed_trunc(self.level_slots) as u32;
        lv.min(self.capacity_6c)
    }

    /// `AInv_GetSlot@0x6f53bbf0`：`idx < size` 时解析 `[ainv + 0x70 + idx*0xc]`；
    /// 越界或空返回 0（`None`）。
    pub fn get_slot(&self, idx: u32) -> Option<i32> {
        if idx >= self.get_size() {
            return None;
        }
        self.slots.get(idx as usize).copied().flatten()
    }

    /// `AInv_HasItem@0x6f52b590`：`item==0`→false；`idx = cap−1 … 0` 降序逐槽
    /// `AInv_GetSlot(idx)==item`，任一命中→true（E-0257 asm 逐句）。
    pub fn has_item(&self, item: i32) -> bool {
        self.hit_index(item).is_some()
    }

    /// `AInv_HasItem` 的降序扫描首个命中下标。
    pub fn hit_index(&self, item: i32) -> Option<u32> {
        if item == 0 {
            return None;
        }
        (0..self.capacity_6c)
            .rev()
            .find(|&idx| self.get_slot(idx) == Some(item))
    }

    /// `AInv_AddItem@0x6f524800`：在 `0..size` 内找首空槽。
    pub fn first_empty_slot(&self) -> Option<u32> {
        (0..self.get_size()).find(|&idx| self.get_slot(idx).is_none())
    }

    /// `AInv_AddToSlot@0x6f524870`（槽写；越界或已占用＝false）。
    pub fn put(&mut self, idx: u32, item: i32) -> bool {
        if idx >= self.get_size() || item == 0 {
            return false;
        }
        let slot = self.slots.get_mut(idx as usize).expect("size ≤ capacity");
        if slot.is_some() {
            return false;
        }
        *slot = Some(item);
        true
    }

    /// `AInv_RemoveItem@0x6f549070` 的清槽位面：移除并返回原槽下标（不在库＝None）。
    pub fn take(&mut self, item: i32) -> Option<u32> {
        let idx = self.hit_index(item)?;
        self.slots[idx as usize] = None;
        Some(idx)
    }

    /// 占用槽（升序）。
    pub fn items(&self) -> impl Iterator<Item = (u32, i32)> + '_ {
        (0..self.get_size()).filter_map(move |idx| self.get_slot(idx).map(|it| (idx, it)))
    }

    /// 无占用槽。
    pub fn is_empty(&self) -> bool {
        self.items().next().is_none()
    }

    /// 已占槽数（`0x6f543830(this)`）。
    pub fn occupied_count(&self) -> u32 {
        self.items().count() as u32
    }

    /// `AInv_IsFull@0x6f540cc0`（★ E-0309 增补三 U-I6，`I6-FULL-*` 6 组全过）：
    /// `0x6f543830(this) == 0x6f53b1e0(this)`——**已占槽数 == 总槽容量**。
    pub fn is_full(&self) -> bool {
        self.occupied_count() == self.get_size()
    }
}

/// `AInv_CanPowerup@0x6f5272e0`（★ U-I6，`I6-PWR-*` 4 组全过）：
/// `float(0x6f3f74d0([this+0x50])) != 0.0f`——`[this+0x50]` 层的 `DataC` 非零。
pub fn ainv_can_powerup(data_c_at_level: f32) -> bool {
    data_c_at_level != 0.0
}

/// `FUN_6f6528a0`（★ U-I6，`I6-6528A0-*` 4 组全过）：要求 `[unit+0x1f8]`（`'AInv'`）
/// 非空、`[inv+0x3c] <= 0`（未被禁用）且 `float(0x6f3f7530([inv+0x50])) != 0.0f`。
pub fn unit_can_use_inv(
    inv: Option<&AbilityInventory>,
    disabled_count_3c: i32,
    data_c_at_level: f32,
) -> bool {
    inv.is_some() && disabled_count_3c <= 0 && data_c_at_level != 0.0
}

/// `Unit_HasInventory@0x6f6518d0`（★ 真字节 5/5）：`[unit+0x5c]` 幻象
/// （bit30）允许，否则 bit31 须为 0；且 `[unit+0x1f8]` 非空且 `inv->vt[0x268](0) != 0`。
pub fn unit_has_inventory(flags_5c: u32, inv: Option<&AbilityInventory>) -> bool {
    let flags_ok = flags_5c & UNIT_FLAG_ILLUSION != 0 || flags_5c & UNIT_FLAG_31 == 0;
    flags_ok && inv.is_some_and(|i| i.vt268_available)
}

/// `Unit_CanAddItem` 三谓词读数（体未逐＝U-I6，显式注入）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CanAddProbes {
    /// `FUN_6f6528a0(unit)` 返回值（`skip_check==0` 时校验）。
    pub can_carry_6528a0: bool,
    /// `AInv_CanPowerup@0x6f5272e0` 返回值。
    pub ainv_can_powerup: bool,
    /// `AInv_IsFull@0x6f540cc0` 返回值。
    pub ainv_is_full: bool,
    /// powerup 即用失败注入（`CItem_Activate` 的 `vt+0x98 != 0` 分支；体未证＝U-I6）。
    pub powerup_vt98_error: bool,
}

/// `Unit_CanAddItem@0x6f651470(unit, skip_check, is_powerup, strict_full)` 输入。
pub struct CanAddItemInput<'a> {
    pub flags_5c: u32,
    pub inventory: Option<&'a AbilityInventory>,
    pub skip_check: u32,
    pub is_powerup: u32,
    pub strict_full: u32,
    pub probes: CanAddProbes,
}

/// `Unit_CanAddItem@0x6f651470`（★ 真字节 6/6；门序＝证据档列序）：
/// `0x12` 无库存 → `0x98` `[unit+0x5c]&0x100` → `0xd4`
/// `skip_check==0 && !FUN_6f6528a0` → `0xd6` `is_powerup && !AInv_CanPowerup` →
/// `0x11` `!is_powerup && AInv_IsFull && (strict_full!=0 || (flags&4)==0)` → `0x00`。
pub fn unit_can_add_item(i: &CanAddItemInput) -> u8 {
    if !unit_has_inventory(i.flags_5c, i.inventory) {
        return CAN_ADD_NO_INVENTORY;
    }
    if i.flags_5c & UNIT_FLAG_DEAD != 0 {
        return CAN_ADD_FLAG_100;
    }
    if i.skip_check == 0 && !i.probes.can_carry_6528a0 {
        return CAN_ADD_CARRY_CHECK;
    }
    if i.is_powerup != 0 && !i.probes.ainv_can_powerup {
        return CAN_ADD_POWERUP_DISABLED;
    }
    if i.is_powerup == 0
        && i.probes.ainv_is_full
        && (i.strict_full != 0 || i.flags_5c & UNIT_FLAG_BIT2 == 0)
    {
        return CAN_ADD_FULL;
    }
    CAN_ADD_OK
}

// ===== 事件发射面 =====

/// 一次物品事件发射（玩家键＋单位键；键序＝[`ItemEventKind::emission_keys`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemEventRecord {
    pub kind: ItemEventKind,
    pub unit: i32,
    pub item: i32,
    pub keys: [u32; 2],
}

/// 物品事件汇（执行域实现＝记录序＋fire 窗口）。
pub trait ItemEventSink {
    fn emit(&mut self, ev: ItemEventRecord);
}

/// `Unit_Emit{Drop,Pickup,UseItem}`：玩家带 wrapper（thiscall ECX＝owner 玩家）
/// ＋单位自桶原语 `FUN_6f65d6e0(单位键)`——玩家键先、单位键后。
pub fn unit_emit(sink: &mut dyn ItemEventSink, kind: ItemEventKind, unit: i32, item: i32) {
    sink.emit(ItemEventRecord {
        kind,
        unit,
        item,
        keys: kind.emission_keys(),
    });
}

/// `abilList` 分词语料 `" ,-_\t"`（`0x6f9b7c08`；E-0309 增补五 事实一真字节）→
/// 能力 fourCC 列表（`CItem_Activate`：上限 4 槽 `cmp ecx, 4; jae`；每段取 4 字节
/// ASCII，长度≠4 的段丢弃；第 5 段告警并截断——告警面不建模）。
pub fn parse_abil_list(abil_list: &str) -> Vec<u32> {
    abil_list
        .split(|c: char| matches!(c, ' ' | ',' | '-' | '_' | '\t'))
        .filter(|s| !s.is_empty())
        .filter_map(|s| {
            let b = s.as_bytes();
            (b.len() == 4).then(|| u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
        })
        .take(crate::world_runtime::item::ITEM_ABILITY_SLOTS)
        .collect()
}

/// `CItem_Activate` 结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivateOutcome {
    /// 非 powerup：已挂载能力（隐藏地面实体）。
    Stored,
    /// powerup：即用→发 PICKUP→销毁。
    PowerupUsed,
    /// powerup 失败（`vt+0x98 != 0`）：倒序卸载回滚、清持有者，不销毁。
    PowerupFailed,
}

/// `CItem_Activate@0x6f6387f0`：写持有者 `[item+0x8c/+0x90]`，按 `" ,-_\t"`
/// 分词上限 4 槽逐一挂载于 `[item+0x9c]`（计数 `[item+0x98]`）。
///
/// - 非 powerup：调 `item->vt[0x84]()` 隐藏地面实体（产品＝独立旗；首拾统计
///   `[player+0x254]` 的 `0x100` 防重＋幻象跳过不建模）；**不发 PICKUP**（发射站＝
///   `AInv_AddToSlot@0x6f524a92`，见 [`ainv_add_to_slot`]）。
/// - powerup 成功：发 `PICKUP`（`0x6f65d5c0`）后 `[+0x54]->vt[0](&0.0f, 1)`＋
///   `0x6f63a1f0` 销毁；失败（`fail_vt98`，体未证＝U-I6 注入）：倒序卸载回滚、
///   清 `[+0x8c/+0x90]=-1`、不销毁。
pub fn citem_activate(
    item: &mut ItemState,
    item_handle: i32,
    unit: i32,
    is_powerup: bool,
    fail_vt98: bool,
    sink: &mut dyn ItemEventSink,
) -> ActivateOutcome {
    item.owner_8c = Some(unit);
    let ids = parse_abil_list(&item.abil_list);
    let n = ids.len();
    item.abilities_9c = [0; crate::world_runtime::item::ITEM_ABILITY_SLOTS];
    item.abilities_9c[..n].copy_from_slice(&ids);
    item.ability_count_98 = n as u32;
    if !is_powerup {
        item.ground_entity_hidden = true;
        return ActivateOutcome::Stored;
    }
    if fail_vt98 {
        item.abilities_9c = [0; crate::world_runtime::item::ITEM_ABILITY_SLOTS];
        item.ability_count_98 = 0;
        item.owner_8c = None;
        return ActivateOutcome::PowerupFailed;
    }
    unit_emit(sink, ItemEventKind::Pickup, unit, item_handle);
    item.destroyed = true;
    ActivateOutcome::PowerupUsed
}

/// `CItem_Detach@0x6f63d220`：未持有（`[+0x8c/+0x90]` 空）静默；持有时先发
/// `DROP`（`0x6f65c8b0`）→倒序卸载 `[item+0x9c]` 全部能力（`0x6f471160`）→
/// 清 `[item+0x8c/+0x90] = -1`。返回值＝卸载序（挂载序的倒序）。
pub fn citem_detach(
    item: &mut ItemState,
    item_handle: i32,
    unit: i32,
    sink: &mut dyn ItemEventSink,
) -> Vec<u32> {
    if item.owner_8c.is_none() {
        return Vec::new();
    }
    unit_emit(sink, ItemEventKind::Drop, unit, item_handle);
    let count =
        (item.ability_count_98 as usize).min(crate::world_runtime::item::ITEM_ABILITY_SLOTS);
    let order: Vec<u32> = item.abilities_9c[..count].iter().rev().copied().collect();
    item.abilities_9c = [0; crate::world_runtime::item::ITEM_ABILITY_SLOTS];
    item.ability_count_98 = 0;
    item.owner_8c = None;
    order
}

/// `Unit_AddItem`／`Unit_AddItemToSlot` 结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddItemOutcome {
    /// 入槽（`AInv_AddItem` 找到的首空槽／`AInv_AddToSlot` 指定槽）。
    Stored { slot: u32 },
    /// powerup 即用（不入槽）。
    PowerupUsed,
    /// powerup 即用失败（回滚，不入槽、不销毁）。
    PowerupFailed,
}

/// `AInv_AddToSlot@0x6f524870` 的可观察结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddToSlotOutcome {
    /// 写槽成功（含非幻象 `PICKUP` 发射）。
    Stored,
    /// 槽已占用／有符号越界（`slot >= size`）／`item==0`。
    Rejected,
    /// 原版 `slot=-1` 怪癖（有符号 `jl` 过门、无符号取槽空→写 `inv+0x64/+0x68`）：
    /// 产品按安全门拒绝并显式记录，不改六格槽数组（`U-I20` 注）。
    NegativeSlotQuirk,
}

/// `AInv_AddToSlot@0x6f524870(inv, item, slot, play_sound)`：
///
/// - 有符号 `jl`：`slot >= size` → `Rejected`；`slot < 0` 走原版怪癖分支，
///   产品安全门返 [`AddToSlotOutcome::NegativeSlotQuirk`]（零写）；
/// - 槽占用 → `Rejected`；否则 `CItem_Activate(item, owner, 0, slot, 1, [inv+0xb8])`
///   → 写 `'+agl'` 句柄对到 `inv+0x70+slot*0xc` → **非幻象**
///   （`([owner+0x5c] & 0x40000000) == 0`）发 `Unit_EmitPickup`；
/// - `play_sound`／本地玩家比较与冷却组同步（U-I7）不建模。
pub fn ainv_add_to_slot(
    inv: &mut AbilityInventory,
    owner_flags_5c: u32,
    owner: i32,
    item_handle: i32,
    item: &mut ItemState,
    slot: i32,
    sink: &mut dyn ItemEventSink,
) -> AddToSlotOutcome {
    let size = inv.get_size() as i32;
    if slot >= size {
        return AddToSlotOutcome::Rejected;
    }
    if slot < 0 {
        return AddToSlotOutcome::NegativeSlotQuirk;
    }
    if inv.get_slot(slot as u32).is_some() || item_handle == 0 {
        return AddToSlotOutcome::Rejected;
    }
    citem_activate(item, item_handle, owner, false, false, sink);
    if !inv.put(slot as u32, item_handle) {
        return AddToSlotOutcome::Rejected;
    }
    if owner_flags_5c & UNIT_FLAG_ILLUSION == 0 {
        unit_emit(sink, ItemEventKind::Pickup, owner, item_handle);
    }
    AddToSlotOutcome::Stored
}

/// `AInv_AddItem@0x6f524800(inv, item, play_sound)`：扫 `0..size` 取首个空槽调
/// `AInv_AddToSlot`；6 格全满或 `size==0` 返 `None`。
pub fn ainv_add_item(
    inv: &mut AbilityInventory,
    owner_flags_5c: u32,
    owner: i32,
    item_handle: i32,
    item: &mut ItemState,
    sink: &mut dyn ItemEventSink,
) -> Option<u32> {
    for slot in 0..inv.get_size() as i32 {
        if inv.get_slot(slot as u32).is_none() {
            return match ainv_add_to_slot(inv, owner_flags_5c, owner, item_handle, item, slot, sink)
            {
                AddToSlotOutcome::Stored => Some(slot as u32),
                _ => None,
            };
        }
    }
    None
}

/// `AInv_UsePowerup@0x6f54e550(inv, item, play_sound)`：`CItem_Activate(item, owner,
/// 1, slot=-1, 1, [inv+0xb8])`（即用效果体未证＝U-I6，失败注入）。
pub fn ainv_use_powerup(
    owner: i32,
    item_handle: i32,
    item: &mut ItemState,
    fail_vt98: bool,
    sink: &mut dyn ItemEventSink,
) -> ActivateOutcome {
    citem_activate(item, item_handle, owner, true, fail_vt98, sink)
}

/// `Unit_AddItem@0x6f64be90(unit, item, skip_check)`：`CanAddItem(skip_check,
/// is_powerup, 0) != 0` → `Err(码)`；非 powerup → `AInv_AddItem(play_sound=0)`
/// （首空槽）；powerup → `AInv_UsePowerup`（调用方恒返 1）。
pub fn unit_add_item(
    inv: &mut AbilityInventory,
    unit_flags_5c: u32,
    unit: i32,
    item_handle: i32,
    item: &mut ItemState,
    skip_check: u32,
    strict_full_inner: u32,
    probes: &CanAddProbes,
    sink: &mut dyn ItemEventSink,
) -> Result<AddItemOutcome, u8> {
    let is_powerup = u32::from(item.is_powerup());
    let rc = unit_can_add_item(&CanAddItemInput {
        flags_5c: unit_flags_5c,
        inventory: Some(inv),
        skip_check,
        is_powerup,
        strict_full: strict_full_inner,
        probes: *probes,
    });
    if rc != CAN_ADD_OK {
        return Err(rc);
    }
    if is_powerup == 0 {
        let Some(slot) = ainv_add_item(inv, unit_flags_5c, unit, item_handle, item, sink) else {
            return Err(CAN_ADD_FULL);
        };
        return Ok(AddItemOutcome::Stored { slot });
    }
    Ok(
        match ainv_use_powerup(unit, item_handle, item, probes.powerup_vt98_error, sink) {
            ActivateOutcome::PowerupFailed => AddItemOutcome::PowerupFailed,
            _ => AddItemOutcome::PowerupUsed,
        },
    )
}

/// `Unit_AddItemToSlot@0x6f64bf00(unit, item, slot, play_sound, skip_check)`：
/// 合并判定 `use_pwr = (float(0x6f3f74d0(inv,[inv+0x50])) != 0.0f) &&
/// (([item+0x20] & 0x800) != 0)`（`DataC==0` 时即便 powerup 也回落入槽）；
/// 过 `CanAddItem(skip_check, is_powerup, 0)` 后 `use_pwr` → `AInv_UsePowerup`
/// （恒成功面返 `PowerupUsed`/`PowerupFailed`），否则 `AInv_AddToSlot(slot,
/// play_sound)`。
#[allow(clippy::too_many_arguments)]
pub fn unit_add_item_to_slot_core(
    inv: &mut AbilityInventory,
    unit_flags_5c: u32,
    unit: i32,
    item_handle: i32,
    item: &mut ItemState,
    slot: i32,
    skip_check: u32,
    probes: &CanAddProbes,
    sink: &mut dyn ItemEventSink,
) -> Result<AddItemOutcome, u8> {
    let is_powerup = item.is_powerup();
    let rc = unit_can_add_item(&CanAddItemInput {
        flags_5c: unit_flags_5c,
        inventory: Some(inv),
        skip_check,
        is_powerup: u32::from(is_powerup),
        strict_full: 0,
        probes: *probes,
    });
    if rc != CAN_ADD_OK {
        return Err(rc);
    }
    let use_pwr = ainv_can_powerup(inv.data_c_50) && is_powerup;
    if use_pwr {
        return Ok(
            match ainv_use_powerup(unit, item_handle, item, probes.powerup_vt98_error, sink) {
                ActivateOutcome::PowerupFailed => AddItemOutcome::PowerupFailed,
                _ => AddItemOutcome::PowerupUsed,
            },
        );
    }
    match ainv_add_to_slot(inv, unit_flags_5c, unit, item_handle, item, slot, sink) {
        AddToSlotOutcome::Stored => Ok(AddItemOutcome::Stored { slot: slot as u32 }),
        _ => Err(CAN_ADD_FULL),
    }
}

/// `Unit_HasItem_core@0x6f66a800`：`[unit+0x1f8]` 非空尾跳 `AInv_HasItem`。
pub fn unit_has_item_core(inv: &AbilityInventory, item_handle: i32) -> bool {
    inv.has_item(item_handle)
}

/// `Unit_ItemInSlot_core@0x6f6678b0`：`[unit+0x1f8]` 非空尾跳 `AInv_GetSlot`
/// （无符号越界，含 `-1`/`6` → `None`）。
pub fn unit_item_in_slot_core(inv: &AbilityInventory, slot: i32) -> Option<i32> {
    inv.get_slot(slot as u32)
}

/// `Unit_RemoveItem@0x6f6775b0`：读单位位置 → `AInv_RemoveItem@0x549070`（调
/// `CItem_Detach` 清能力并清槽位）→ `CItem_DropAt@0x6f63cc10`（调 `vt+0x180`
/// 落地放置——放置链未证：物品位置取单位位置）。物品不在库＝`None`（零变更）。
pub fn unit_remove_item(
    inv: &mut AbilityInventory,
    unit: i32,
    unit_pos: [f32; 2],
    item_handle: i32,
    item: &mut ItemState,
    sink: &mut dyn ItemEventSink,
) -> Option<[f32; 2]> {
    inv.take(item_handle)?;
    citem_detach(item, item_handle, unit, sink);
    item.x = unit_pos[0];
    item.y = unit_pos[1];
    Some([item.x, item.y])
}

/// `CItem_GetOrder@0x6f63ab40(item, ignore_usable)`：`ignore_usable==0 &&
/// ([item+0x20]&0x200)==0` → `0xd0142`；否则扫 `[item+0x9c]` 首个
/// `IsDerivedFrom(vt[0x1c](), 'AAsp')` 命中返 `slot + 0xd0028`，无主动能力返
/// `0xd0142`。`slot`＝`CItem_GetSlot@0x6f63ada0`（倒序查找，未命中 `-1`）。
pub const ORDER_ACTIVE_ITEM_BASE: u32 = 0x00d0_028;

pub fn citem_get_order<F>(
    item: &ItemState,
    slot: Option<i32>,
    ignore_usable: bool,
    is_active: F,
) -> u32
where
    F: Fn(u32) -> bool,
{
    if !ignore_usable && item.flags_20 & crate::world_runtime::item::ITEM_FLAG_USABLE == 0 {
        return ITEM_DEFAULT_ORDER_ID;
    }
    let count =
        (item.ability_count_98 as usize).min(crate::world_runtime::item::ITEM_ABILITY_SLOTS);
    let hit = item.abilities_9c[..count]
        .iter()
        .copied()
        .any(|id| id != 0 && is_active(id));
    if hit {
        slot.unwrap_or(-1)
            .wrapping_add(ORDER_ACTIVE_ITEM_BASE as i32) as u32
    } else {
        ITEM_DEFAULT_ORDER_ID
    }
}

/// `UnitDropItemSlot@0x6f1fac80` 派发的目标命令＝`0xd0022 + slot`。
pub const fn unit_drop_item_slot_order(slot: u32) -> u32 {
    ORDER_DROP_ITEM_SLOT_BASE.wrapping_add(slot)
}

#[cfg(test)]
mod tests {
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
            unit_add_item_to_slot_core(
                &mut inv, 0, UNIT, 0x503, &mut power, 1, 0, &probes, &mut sink
            ),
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
            unit_add_item_to_slot_core(
                &mut inv, 0, UNIT, 0x505, &mut item, 6, 0, &probes, &mut sink
            ),
            Err(CAN_ADD_FULL)
        );
    }
}
