//! item 记账域——物品实体 + 背包槽（3.4a，第三十二刀）。
//!
//! 选型（数据驱动）：UnitInventorySize ×4840 为剩余最大单点桩（真图物品/
//! 背包逻辑查询面）；3.4 全域（拾取掉落特效/合成/信使）是 M5 主体工程，
//! 本刀先落**记账面**——item 实体真读回 + 背包槽操作。
//!
//! 签名以 1.26 生效版为准（patch_common.j，40 native 本刀 + 4 留桩）。
//! 留桩（记档，属 3.3/3.4 本体）：UnitUseItem/Point/Target（施法管线）、
//! EnumItemsInRect（EnumCtx 过滤枚举，groups 同机制）。
//!
//! 模型：ItemTable 建 Vec 按创建序——背包槽查询线性扫（真图物品量级小、
//! 建档序扫描确定性同 UnitTable）；**背包状态挂在 item 条目上**
//! （holder+slot），无独立背包表。
//!
//! **假设而非实证**（记此处待定案，待探针地图定案）：
//! - **UnitInventorySize 恒 6**（DotA 语境英雄/信使皆 6 格；标准单位的
//!   真槽位数待 objdata ItemData/UnitFunc 接线——换答案只动 INVENTORY_SLOTS）；
//! - 槽位 0 基（0..5），越界槽读 null/写 false；
//! - UnitAddItem 找首个空槽，满则 false；UnitAddItemToSlotById 只进指定
//!   空槽（被占 false）；UnitDropItemSlot 移到指定空槽（被占 false，
//!   无交换——引擎交换语义未证）；
//! - UnitRemoveItem/FromSlot 卸下即落地到单位当前位置（社区惯用法）；
//!   UnitDropItemPoint 落指定点；UnitDropItemTarget 落目标单位位（目标
//!   句柄不在单位表 → 原位不动仍答 true——widget 含 item/destructable，
//!   本刀只解单位）；
//! - 物品默认：可见 true/不可无敌/可典当 true/掉落 true/死亡掉 false/
//!   充能 0/UserData 0；GetItemPlayer 未设 null；
//! - 名册三件（GetItemName/Level/Type）与 IsItemPowerup/Sellable 及
//!   IsItemId 族真值走宿主注入的 item 名册（`Interp::set_item_catalog`，
//!   ItemData 消费面）：未知 4CC → 空名/0/**ITEM_TYPE_UNKNOWN(7)**
//!   （1.27 生效版 common.j 实证码序——旧 0 值桩在真码表里其实是
//!   PERMANENT，已对齐）；
//! - IsItemOwned = 在某单位背包（holder 位，与 SetItemPlayer 的玩家
//!   归属正交）；
//! - RemoveItem 置 dead：读回空转（默认值），再 AddItem 拒绝；句柄
//!   不复用（alloc 单调）。

use std::collections::HashMap;
use std::rc::Rc;

use crate::value::{Handle, Value};
use crate::ExecError;

/// 背包槽位数（假设档：恒 6——见模块注释）
const INVENTORY_SLOTS: usize = 6;

/// ITEM_TYPE_UNKNOWN 码（1.27 生效版 common.j 实证：PERMANENT=0/CHARGED=1/
/// POWERUP=2/ARTIFACT=3/PURCHASABLE=4/CAMPAIGN=5/MISCELLANEOUS=6/UNKNOWN=7/ANY=8）
const ITEM_TYPE_UNKNOWN: i32 = 7;

/// item 名册条目（宿主拷贝注入——构建图隔离不许依赖 w3objdata，桥从
/// ItemCatalog 拷贝，classify 分类位同款先例）。未知 4CC 不入册，
/// natives 按档回默认（空名/0/UNKNOWN 码/false）
#[derive(Debug, Clone, Default)]
pub struct ItemInfo {
    pub name: Option<String>,
    /// ilev → Level（DropTable 档位，rat9 爪 +9 = 3）
    pub level: i32,
    /// ITEM_TYPE_* 码（码序见 [`ITEM_TYPE_UNKNOWN`] 注释）
    pub item_type: i32,
    pub powerup: bool,
    pub sellable: bool,
    pub pawnable: bool,
    /// 携带技能（iabi → abilList 逗号 4CC 表——3.4 UnitUseItem 的施法路由源；
    /// 物品授予不走 UnitAddAbility，技能册里查不到）
    pub ability_ids: Vec<i32>,
    /// 金价（igol → goldcost——引擎购买[3.4 购买链]的扣费真值；0 = 免费/
    /// 名册未带，与引擎「无数据不拦」同语义）
    pub gold_cost: i32,
    /// 三围加成和（第二百零二刀）：`AIab` 族逐码求和（宿主联查能力表
    /// 填入——objdata `ItemCatalog::apply_attribute_bonuses`）。装备层
    /// 消费见 [`sync_item_abilities`]；未联查面恒 0（无三围效果）
    pub attr_str: i32,
    /// 同上（敏捷）
    pub attr_agi: i32,
    /// 同上（智力）
    pub attr_int: i32,
}

/// 一个物品的记账条目
#[derive(Debug, Clone)]
struct ItemEntry {
    handle: Handle,
    typeid: i32,
    x: f32,
    y: f32,
    alive: bool,
    /// SetItemPlayer 的玩家归属（GetItemPlayer 读回；None = null）
    owner: Option<Handle>,
    /// 在哪个单位背包（IsItemOwned/UnitHasItem 的真值源）
    holder: Option<Handle>,
    /// 背包槽位（0 基；holder 为 None 时无意义）
    slot: usize,
    invulnerable: bool,
    visible: bool,
    droppable: bool,
    drop_on_death: bool,
    pawnable: bool,
    charges: i32,
    userdata: i32,
    drop_id: i32,
}

impl ItemEntry {
    fn new(handle: Handle, typeid: i32, x: f32, y: f32) -> Self {
        Self {
            handle,
            typeid,
            x,
            y,
            alive: true,
            owner: None,
            holder: None,
            slot: 0,
            invulnerable: false,
            visible: true,
            droppable: true,
            drop_on_death: false,
            pawnable: true,
            charges: 0,
            userdata: 0,
            drop_id: 0,
        }
    }
}

/// item 记账表：建档序 Vec（扫描序 = 创建序，确定性纪律同 UnitTable）
pub(crate) struct ItemTable {
    items: Vec<ItemEntry>,
    /// 4CC → 名册（宿主注入；单键读写永不迭代——确定性纪律）
    catalog: HashMap<i32, ItemInfo>,
    /// ITEM_TYPE 码 → 句柄 memo（同码同柄——`GetItemType(i) ==
    /// ITEM_TYPE_PERMANENT` 惯用法的成立条件，players Convert 族同款）
    type_h: HashMap<i32, u32>,
}

impl ItemTable {
    pub(crate) fn new() -> Self {
        Self {
            items: Vec::new(),
            catalog: HashMap::new(),
            type_h: HashMap::new(),
        }
    }

    pub(crate) fn type_of_code(&self, code: i32) -> Option<Handle> {
        self.type_h.get(&code).map(|&h| Handle(h))
    }

    pub(crate) fn type_put(&mut self, code: i32, h: Handle) {
        self.type_h.insert(code, h.0);
    }

    /// 宿主注入名册（整批替换——初始化参数，同 RNG 种子/视点槽纪律）
    pub(crate) fn set_catalog(&mut self, entries: impl IntoIterator<Item = (i32, ItemInfo)>) {
        self.catalog = entries.into_iter().collect();
    }

    /// 物品句柄 → 4CC（sim 域 UnitUseItem 路由用；坏柄 None）
    pub(crate) fn type_id_of(&self, h: Handle) -> Option<i32> {
        self.get(h).map(|e| e.typeid)
    }

    pub(crate) fn info_of(&self, typeid: i32) -> Option<&ItemInfo> {
        self.catalog.get(&typeid)
    }

    fn get(&self, h: Handle) -> Option<&ItemEntry> {
        self.items.iter().find(|e| e.handle == h && e.alive)
    }

    fn get_mut(&mut self, h: Handle) -> Option<&mut ItemEntry> {
        self.items.iter_mut().find(|e| e.handle == h && e.alive)
    }

    /// unit 的槽 s 是否空闲（只看活物品）
    fn slot_free(&self, unit: Handle, s: usize) -> bool {
        !self
            .items
            .iter()
            .any(|e| e.alive && e.holder == Some(unit) && e.slot == s)
    }

    /// unit 首个空槽
    /// 建档并尝试入包（UnitAddItemById 同径——引擎购买[3.4 购买链]复用）：
    /// 句柄由调用方先分配；满包建即拆返 false（不留尸体）。成功 = 在包
    pub(crate) fn create_in_inventory(&mut self, h: Handle, unit: Handle, typeid: i32) -> bool {
        self.items.push(ItemEntry::new(h, typeid, 0.0, 0.0));
        match self.first_free(unit) {
            Some(s) => {
                let e = self.get_mut(h).expect("刚入列");
                e.holder = Some(unit);
                e.slot = s;
                true
            }
            None => {
                if let Some(e) = self.get_mut(h) {
                    e.alive = false;
                }
                false
            }
        }
    }

    /// 某单位背包的非空槽枚举（槽序；观测/面板读面，3.14 第二件）：
    /// `(slot, 4CC, charges)`——与 UnitItemInSlot 同源（holder+slot 记账）
    /// 槽位物品扣 1 充能（吃树令族）：charges>0 减 1；减到 0 = **耗尽
    /// 移除**（引擎同构充能物品 0 充能即毁——311「1→0 保留」假设档
    /// 随刀翻案；alive=false 离包走死语义，get/槽位/背包全过滤族如实
    /// 消失）。无充能概念（0）不动。返回扣后充能（None = 空/非此
    /// holder 的槽）
    pub(crate) fn consume_charge_at(&mut self, holder: Handle, slot: u8) -> Option<u8> {
        let e = self
            .items
            .iter_mut()
            .find(|e| e.alive && e.holder == Some(holder) && e.slot == slot as usize)?;
        if e.charges > 0 {
            e.charges -= 1;
            if e.charges == 0 {
                e.alive = false;
                e.holder = None;
            }
        }
        Some(e.charges.clamp(0, 255) as u8)
    }

    /// 地面物品扫描（G4 提取数据源）：alive ∧ 无主条目的
    /// `(句柄号, 4CC, x, y)` 建档序投影（api.rs ground_items 的表半边）
    pub(crate) fn ground_items(&self) -> Vec<(u32, i32, f32, f32)> {
        self.items
            .iter()
            .filter(|e| e.alive && e.holder.is_none())
            .map(|e| (e.handle.0, e.typeid, e.x, e.y))
            .collect()
    }

    /// 某句柄物品的在地面位置（G4 射程闸数据源）：alive ∧ 无主时答
    /// `(x, y)`，否则 None（不在册/已入包/已移除同答——同码不区分）
    pub(crate) fn ground_pos_of(&self, item: u32) -> Option<(f32, f32)> {
        self.items
            .iter()
            .find(|e| e.alive && e.holder.is_none() && e.handle.0 == item)
            .map(|e| (e.x, e.y))
    }

    pub(crate) fn inventory_of(&self, unit: Handle) -> Vec<(u8, i32, u8)> {
        self.items
            .iter()
            .filter(|e| e.alive && e.holder == Some(unit))
            .map(|e| (e.slot as u8, e.typeid, e.charges.clamp(0, 255) as u8))
            .collect()
    }

    pub(crate) fn first_free(&self, unit: Handle) -> Option<usize> {
        (0..INVENTORY_SLOTS).find(|&s| self.slot_free(unit, s))
    }
}

impl Default for ItemTable {
    fn default() -> Self {
        Self::new()
    }
}

/// 卸下物品：脱离背包并落到单位当前位置（假设档见模块注释）
fn detach_at_unit(it: &mut super::Interp<'_>, h: Handle) -> bool {
    let Some(e) = it.item.get_mut(h) else {
        return false;
    };
    let Some(unit) = e.holder.take() else {
        return true; // 已是地面物品：视作成功
    };
    let (x, y) = it.units.get(unit).map_or((e.x, e.y), |u| (u.x, u.y));
    let e = it.item.get_mut(h).unwrap();
    e.slot = 0;
    e.x = x;
    e.y = y;
    // 卸下即失效：物品授予的技能码随背包重算（第一百八十六刀）
    sync_item_abilities(it, unit);
    true
}

/// 物品授予技能码同步（第一百八十六刀）：背包归属变化后按**当前背包**
/// 重算技能码表（去重、首次出现序）推给后端。
///
/// 原版语义：物品能力在装备期间对单位生效、卸下即失效——所以用
/// 「整表替换」而不是学/忘事件表达（同一技能码可能既在技能册里又
/// 由物品授予，两者生命周期不同）。单位不在世界映射（纯 VM 单测）
/// 时静默跳过：无世界面的记账不产生消费。
///
/// 三围装备层（第二百零二刀）：同一背包扫过里把 `AIab` 族三围和
/// （ItemInfo.attr_*，宿主联查能力表填入）整表重算进英雄记账户装备
/// 层——**先于世界映射门**（纯 VM 局 GetHeroStr 分臂仍见效），差量
/// 变化才点火 on_hero_stats（97 刀派生链：HP/MP/护甲/回复/攻速/移速
/// 全出口单点重算——w3sim 零新机制）。通道与 186/189/201 的桥求和
/// 不同：三围是 VM 记账户一等公民（GetHeroStr 读数/成长/复活合成）
/// 物品入包（[`UnitAddItem`] native 与引擎拾取面 [`super::sim::api`] 共用
/// 体——原臂逐字搬运，native 语义零漂移）：空槽分配 + 换手装备重算。
/// 已在该单位包内幂等成功；无空槽/不在册如实 false（不留尸体）。在册/
/// 存活/持有状态闸归调用方（引擎拾取另有在地面+射程闸）
pub(crate) fn attach_to_unit(it: &mut super::Interp<'_>, i: Handle, u: Handle) -> bool {
    let free = it.item.first_free(u);
    let prev = it.item.get(i).and_then(|e| e.holder);
    match (free, it.item.get_mut(i)) {
        (Some(s), Some(e)) if e.holder.is_none() || e.holder != Some(u) => {
            e.holder = Some(u);
            e.slot = s;
            // 换手：前主卸下 + 新主装备（第一百八十六刀）
            if let Some(p) = prev.filter(|p| *p != u) {
                sync_item_abilities(it, p);
            }
            sync_item_abilities(it, u);
            true
        }
        (Some(_), Some(_)) => true, // 已在该单位包内：幂等成功
        _ => false,
    }
}

pub(crate) fn sync_item_abilities(it: &mut super::Interp<'_>, unit: Handle) {
    let mut codes: Vec<i32> = Vec::new();
    let mut attr = (0, 0, 0); // (str, agi, int)
    for e in &it.item.items {
        if !e.alive || e.holder != Some(unit) {
            continue;
        }
        let Some(info) = it.item.info_of(e.typeid) else {
            continue;
        };
        attr.0 += info.attr_str;
        attr.1 += info.attr_agi;
        attr.2 += info.attr_int;
        for c in &info.ability_ids {
            if !codes.contains(c) {
                codes.push(*c);
            }
        }
    }
    super::hero::set_equip_stats(it, unit, attr);
    let Some(&world) = it.sim.world_of.get(&unit.0) else {
        return;
    };
    it.with_sim_backend(|b| b.unit_item_abilities(world, &codes));
}

/// 命中 item 域 native → Some；None = 不是本域的，交给下一层分发
#[allow(clippy::too_many_lines)]
pub(crate) fn native(
    it: &mut super::Interp<'_>,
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
                it.sched.push_enum(super::sched::EnumCtx {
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

#[cfg(test)]
mod tests;
