//! 宿主读面：VM 句柄 ↔ 世界 id / 技能册等级 / 世界法力与眩晕回灌——
//! 全部只查 [`super::SimBridge`] 表，不新增 VM 状态。

/// 桥域公开 API（3.3 施法管线的宿主面）：id 映射 / 技能册等级 /
/// 世界法力同步——全部经 [`SimBridge`] 只查表，不新增 VM 状态。
use super::WorldOrderEvent;
use crate::value::{Handle, Value};
use crate::ExecError;

impl<'a> crate::Interp<'a> {
    /// VM 句柄 → 世界实体 id（未桥接单位/摆件 = None）
    pub fn world_id_of(&self, unit: crate::value::Handle) -> Option<u32> {
        self.sim.world_of.get(&unit.0).copied()
    }

    /// 世界实体 id → VM 句柄（回灌事件时反向映射）
    pub fn handle_of_world(&self, world: u32) -> Option<crate::value::Handle> {
        self.sim
            .handle_of
            .get(&world)
            .map(|h| crate::value::Handle(*h))
    }

    /// 技能册整册枚举（添加序 = 遍历序，确定性）：`(4CC, level)`。
    /// 面板/观测面消费（3.14 第二件）——与 [`Self::ability_level`] 同源
    /// （units 记账面），无新状态
    pub fn ability_book(&self, unit: crate::value::Handle) -> Vec<(i32, u8)> {
        self.units
            .get(unit)
            .map(|u| {
                u.abilities
                    .iter()
                    .map(|a| (a.code, a.level.clamp(0, 255) as u8))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// 背包非空槽枚举（槽序）：`(slot 0..=5, 4CC, charges)`——item 域
    /// holder+slot 记账面的读回（面板/观测面消费）。充能钳 u8
    /// （充能概念上不会超；坏值不炸线）
    pub fn inventory_of(&self, unit: crate::value::Handle) -> Vec<(u8, i32, u8)> {
        self.item.inventory_of(unit)
    }

    /// 技能册等级查询（abilities 域记账面）：未学 = 0。宿主施法前的
    /// 「已学」闸——DotA 语境不施放未学技能
    pub fn ability_level(&self, unit: crate::value::Handle, ability: i32) -> i32 {
        let Some(u) = self.units.get(unit) else {
            return 0;
        };
        u.abilities
            .iter()
            .find(|a| a.code == ability)
            .map(|a| a.level)
            .unwrap_or(0)
    }

    /// 玩家入口读取已学且未被 SetPlayerAbilityAvailable 禁用的真实等级。
    pub fn player_ability_level(&self, unit: Handle, ability: i32) -> Option<u8> {
        let u = self.units.get(unit).filter(|u| u.alive)?;
        if !self.players.ability_available(u.owner, ability)
            || !self.sim.ability_orders.contains_key(&ability)
        {
            return None;
        }
        u8::try_from(self.ability_level(unit, ability))
            .ok()
            .filter(|level| *level > 0)
    }

    /// 世界侧法力同步（持续状态同步首笔）：按世界 id 找句柄写 states
    /// 记账面——GetUnitState(MANA) 自此与世界一致。无映射/无单位空转
    pub fn set_world_mana(&mut self, world: u32, mana: f32) {
        if let Some(h) = self.sim.handle_of.get(&world).copied() {
            if let Some(u) = self.units.get_mut(crate::value::Handle(h)) {
                u.set_state(super::super::states::MANA, mana);
            }
        }
    }

    /// 世界侧眩晕同步（3.11c）：buff 生命周期事件回灌——`IsUnitType(
    /// STUNNED)` 的真值源（classify 谓词读单位记录此位）。无映射/无
    /// 单位空转。世界侧门控在 w3sim（buff 域），本面只管脚本可见性
    pub fn set_world_stunned(&mut self, world: u32, stunned: bool) {
        if let Some(h) = self.sim.handle_of.get(&world).copied() {
            if let Some(u) = self.units.get_mut(crate::value::Handle(h)) {
                u.stunned = stunned;
            }
        }
    }

    /// 世界昼夜钟回灌（昼夜时钟刀）：桥每泵把世界钟位写进 TIME_OF_DAY
    /// 槽——`GetFloatGameState(TIME_OF_DAY)`/`GetTimeOfDay` 读到推进中
    /// 的真值（92 刀「静止于最近 Set」假设档就此活体化）
    pub fn set_world_time_of_day(&mut self, hours: f32) {
        self.cosmetic.set_clock(hours);
    }

    /// 世界发令事件回灌（141，桥泵 step 调）：把 apply 受理的命令镜像
    /// 点火成 VM 发令三形事件（脚本 Issue 与网络玩家令在此合流——单源），
    /// 并同步受令者 `current_order` 记账。kind：0=Move/1=AttackMove/
    /// 2=Attack/3=Stop/4=Hold/5=Patrol/6=AttackTree（目标形破坏物臂——
    /// target 空、destructible 带世界 id）。AttackMove 的 id 按 attack
    /// 姿态、AttackTree 同（假设档）。
    /// 未映射/未知 kind 空转（事件丢弃不报错——世界侧 dummy 与 VM 未桥
    /// 单位是常态流量）
    pub fn fire_world_order(&mut self, ev: WorldOrderEvent) -> Result<(), crate::ExecError> {
        use crate::interp::orderev as oe;
        let Some(&h) = self.sim.handle_of.get(&ev.unit) else {
            return Ok(());
        };
        let h = crate::value::Handle(h);
        let (uc, pc, id) = match ev.kind {
            0 => (
                oe::UNIT_ISSUED_POINT_ORDER,
                oe::PLAYER_ISSUED_POINT_ORDER,
                851968 + 0x12,
            ),
            1 => (
                oe::UNIT_ISSUED_POINT_ORDER,
                oe::PLAYER_ISSUED_POINT_ORDER,
                851968 + 0x0F,
            ),
            2 => (
                oe::UNIT_ISSUED_TARGET_ORDER,
                oe::PLAYER_ISSUED_TARGET_ORDER,
                851968 + 0x0F,
            ),
            3 => (
                oe::UNIT_ISSUED_ORDER,
                oe::PLAYER_ISSUED_ORDER,
                851968 + 0x04,
            ),
            // 保持姿态（H 键）：holdposition=851993（orderev orders 表
            // 互证——851990 patrol/851993 holdposition）
            4 => (oe::UNIT_ISSUED_ORDER, oe::PLAYER_ISSUED_ORDER, 851993),
            // 巡逻（P 键）：patrol=851990（orderev orders 表互证）
            5 => (
                oe::UNIT_ISSUED_POINT_ORDER,
                oe::PLAYER_ISSUED_POINT_ORDER,
                851990,
            ),
            // 攻击破坏物（348 客户端点树 / 脚本杀树同径）：TARGET 形，
            // id 按 attack 姿态 851983——**假设档**：引擎对杀树发 attack
            // 还是独立 order id 未逆向，REA/真机定案归后续
            6 => (
                oe::UNIT_ISSUED_TARGET_ORDER,
                oe::PLAYER_ISSUED_TARGET_ORDER,
                851968 + 0x0F,
            ),
            _ => return Ok(()),
        };
        let ctx = crate::interp::sched::OrderCtx {
            id,
            x: ev.x,
            y: ev.y,
            target: ev
                .target
                .and_then(|t| self.sim.handle_of.get(&t).copied())
                .map(crate::value::Handle),
            // 破坏物目标：世界 id → VM 句柄（反向表，注入/Create 单点建档）。
            // 未注入的树（合成局无句柄）答 null——诚实缺位优于伪柄
            destructible: ev
                .destructible
                .and_then(|d| self.sim.destruct_handle_of.get(&d).copied())
                .map(crate::value::Handle),
        };
        // 相位语义（ADR-0017 分刀 2）：触发器点火与 current_order 状态
        // 同步解耦——QueuedIssue 只发受理通知（队令尚未执行，翻了就是
        // 289 的「current_order 指向未执行令」疣）；PopExec 只同步
        // （弹栈执行开始才是真当前令，不点火——「弹栈不重发」维持）
        if ev.phase == 1 {
            oe::fire(self, h, uc, pc, ctx)?;
            return Ok(());
        }
        if let Some(u) = self.units.get_mut(h) {
            u.current_order = ctx.id;
        }
        if ev.phase != 2 {
            oe::fire(self, h, uc, pc, ctx)?;
        }
        Ok(())
    }

    /// 注入技能 order 串表（3.11b）：技能 4CC → 施法命令串（aord=Order，
    /// 桥从 AbilityCatalog 拷贝）。Issue*Order 字符串路由的技能匹配源——
    /// 与视点槽同纪律：初始化参数，不进逐 tick 世界哈希。空串/空表不注入
    pub fn set_ability_orders(&mut self, orders: impl IntoIterator<Item = (i32, String)>) {
        self.sim.ability_orders.clear();
        for (ability, order) in orders {
            if !order.is_empty() {
                self.sim.ability_orders.insert(ability, order);
            }
        }
    }

    /// 注入 Aspb 容器表（279 刀）：容器 4CC → 内含技能 4CC 表（桥从
    /// AbilityCatalog.spellbooks 拷贝）。UnitAdd/RemoveAbility 展开源——
    /// 同 set_ability_orders 纪律：初始化参数不进 tick 哈希；空表不注入
    pub fn set_spellbook_contents(&mut self, books: impl IntoIterator<Item = (i32, Vec<i32>)>) {
        self.sim.spellbooks.clear();
        for (book, contents) in books {
            if !contents.is_empty() {
                self.sim.spellbooks.insert(book, contents);
            }
        }
    }
    /// 引擎购买（3.4 购买链刀，桥泵入口——客户端 BuyItem 命令的 VM 落点）：
    /// 金查扣（买家主的 GOLD 槽[码 1，common.j 实证]；价 = VM 名册 igol，
    /// 名册缺席拒绝）→ 商店卖品条目校验（缺席或 cur ≤ 0 拒）→
    /// 世界侧存活/距离/阵营访问校验 →
    /// UnitAddItemById 同径入包（满包拒、建即拆不留尸）→ SELL_ITEM(271)
    /// 事件点火（GetBuyingUnit/GetSellingUnit/GetSoldItem 三上下文）。
    /// 返回 false = 拒（金不足/无库存/满包/单位不在表）
    pub fn engine_buy_item(
        &mut self,
        buyer: Handle,
        shop: Handle,
        item_code: i32,
    ) -> Result<bool, ExecError> {
        let Some(owner) = self.units.get(buyer).map(|u| u.owner) else {
            return Ok(false);
        };
        if self.players.slot_of(owner).is_none() {
            return Ok(false);
        }
        if !self.can_buy_item(buyer, shop, item_code) {
            return Ok(false);
        }
        let cost = self
            .item
            .info_of(item_code)
            .expect("已验证物品")
            .gold_cost
            .max(0);
        if self.players.gold_of(owner) < Some(cost) {
            return Ok(false);
        }
        if let Some(entry) = self
            .cosmetic
            .stock_items
            .get(&shop)
            .and_then(|m| m.get(&item_code))
        {
            if entry.cur <= 0 {
                return Ok(false);
            }
        }
        if self.item.first_free(buyer).is_none() {
            return Ok(false); // 满包：预检拒（建即拆不留尸）
        }
        self.players.adjust_gold(owner, -cost);
        if let Some(entry) = self
            .cosmetic
            .stock_items
            .get_mut(&shop)
            .and_then(|m| m.get_mut(&item_code))
        {
            entry.cur -= 1;
        }
        let h = self.alloc_handle();
        let ok = self.item.create_in_inventory(h, buyer, item_code);
        debug_assert!(ok, "满包已预检");
        // 装备授予的技能码入世界（第一百八十六刀）——购买与
        // UnitAddItemById 同径，鞋子的移速加成必须在这里也过一次
        crate::interp::item::sync_item_abilities(self, buyer);
        crate::interp::events::fire_unit_sell_item(
            self,
            shop,
            crate::interp::sched::SellCtx {
                buying: buyer,
                selling: shop,
                sold_item: h,
            },
        )?;
        Ok(true)
    }

    /// 引擎卖单位（175 刀选人链，桥 buy 泵入口——BuyItem 命令命中
    /// units 库存表的 VM 落点）：金查扣（`cost` = ugol，桥经目录换算
    /// 传入）→ stock_units 扣减 → **CreateUnit(买主@商店位)**（与脚本
    /// CreateUnit 同径：on_unit_created/region enter/in-range 入圈全走）
    /// → `EVENT_PLAYER_UNIT_SELL`=269 点火带 Buying/Selling/SoldUnit
    /// 三上下文。DotA 选人 handler 即买即删引擎单位、自建真英雄——
    /// 引擎路径到 269 为止（engine_buy_item 姊妹件）。
    /// 返回 false = 拒（can_buy_unit 不过：存活/金/无货/距离）
    pub fn engine_buy_unit(
        &mut self,
        buyer: Handle,
        shop: Handle,
        unit_code: i32,
        cost: i32,
    ) -> Result<bool, ExecError> {
        let Some(owner) = self.units.get(buyer).map(|u| u.owner) else {
            return Ok(false);
        };
        if self.players.slot_of(owner).is_none() {
            return Ok(false);
        }
        if !self.can_buy_unit(buyer, shop, unit_code, cost) {
            return Ok(false);
        }
        let (sx, sy) = self
            .units
            .get(shop)
            .map(|s| (s.x, s.y))
            .unwrap_or((0.0, 0.0));
        self.players.adjust_gold(owner, -cost.max(0));
        if let Some(entry) = self
            .cosmetic
            .stock_units
            .get_mut(&shop)
            .and_then(|m| m.get_mut(&unit_code))
        {
            entry.cur -= 1;
        }
        // 售出单位：买主玩家所有，落商店位（原生 CreateUnit 同径——
        // 出生状态/region enter/入圈三钩全走，脚本侧 RemoveUnit 接力）
        let h = self.alloc_handle();
        self.units.create(h, owner, unit_code, sx, sy, 0.0);
        super::super::sim::on_unit_created(self, h, true);
        super::super::regions::on_unit_created(self, h, sx, sy)?;
        super::super::inrange::on_unit_created(self, h, sx, sy)?;
        crate::interp::events::fire_unit_sell(
            self,
            shop,
            crate::interp::sched::SoldUnitCtx {
                buying: buyer,
                selling: shop,
                sold_unit: h,
            },
        )?;
        Ok(true)
    }

    /// 用物品预检（真人操作链，桥 authority 消费）：槽位有物 ∧ 物品带
    /// 主动技 ∧ 单位有世界映射。空槽/越界槽/被动物品/无映射同码 false
    /// （类内不细分——分类即给改包客户端递探针）
    pub fn can_use_item(&self, unit: Handle, slot: u8) -> bool {
        self.item_slot_ability(unit, slot).is_some()
    }

    /// 引擎用物品（真人操作链第一刀，桥泵入口——客户端 UseItem 命令的
    /// VM 落点）：槽位 → 物品 4CC → 首技能 → `cast_ability`。与
    /// UnitUseItem native **同径**：多技能取首个、等级恒 1（DotA 物品
    /// 主动皆 1 级）、充能不消费、不经技能册等级闸（物品授予不走
    /// UnitAddAbility，技能册查不到是常态——v1 假设档与 native 同档）。
    /// 目标/点双 None 的无目标形式由 order_cast 落到施法者位置。
    /// 返回 false = 拒（can_use_item 不过）
    pub fn engine_use_item(
        &mut self,
        unit: Handle,
        slot: u8,
        target: Option<Handle>,
        point: Option<(f32, f32)>,
    ) -> Result<bool, ExecError> {
        let Some((world_unit, ability)) = self.item_slot_ability(unit, slot) else {
            return Ok(false);
        };
        let target_world = target.and_then(|t| self.sim.world_of.get(&t.0).copied());
        if let Some(mut backend) = self.sim.backend.take() {
            backend.cast_ability(world_unit, ability, 1, target_world, point);
            self.sim.backend = Some(backend);
        }
        Ok(true)
    }

    /// 引擎用物品吃树（真人操作链 G3 交互腿，桥泵入口——客户端
    /// UseItemOnDestructable 命令的 VM 落点）：主动闸（同
    /// [`Self::can_use_item`]——空槽/越界槽/被动物品/无映射同码拒）→
    /// 杀树（destructables 域 backend 单源，KillDestructable native 同径
    /// ——308 死亡增量随流）→ 扣充能 → 回血。
    ///
    /// 语义 v1（假设档记档）：回血 175 **即时**（DotA 6.83 公开值
    /// 175/16s 渐回——over-time buff 化与真值定案〔真机/REA〕归数据源
    /// 刀）；充能 1→0 保留 0 充能条目（原版耗尽移除归 G4 物品世界化）；
    /// 不走 cast_ability 五相位（破坏物目标不在实体 id 空间，令族与
    /// 实体目标不同径——真图脚本侧钩子面归语料定案后接）。返回 false =
    /// 拒（无主动/树已不在——树半边闸在世界侧已过，此处防御重复吃）
    pub fn engine_use_item_on_destructable(
        &mut self,
        unit: Handle,
        slot: u8,
        destructible: u32,
    ) -> Result<bool, ExecError> {
        if !self.can_use_item(unit, slot) {
            return Ok(false);
        }
        // 杀树先行：backend 单源——树不在（重复吃/并发死亡）如实拒，
        // 不消费充能不回血
        // backend 缺席（无桥接宿主）如实视作未杀——Option 语义，
        // 不 panic 是世界契约
        let killed = self
            .with_sim_backend(|b| b.kill_destructible(destructible))
            .unwrap_or(false);
        if !killed {
            return Ok(false);
        }
        // 扣充能（记账面直改——SetItemCharges 同径；无充能条目如实不动）
        let _charges = self.item.consume_charge_at(unit, slot);
        // 回血 v1：即时 +175，钳 max（LIFE 读写走 vitals 单源——
        // SetWidgetLife/GetWidgetLife native 同径；max 缺席/零值不钳）
        // 回血真值（渐回真值窗——DotA 6.83d war3map.j XEO 语料锁，ADR-0015
        // 语料通道免 REA）：`SetUnitState(LIFE,+115/16)`×1s×16 tick——
        // **115 血/16 秒渐回**（旧假设档「即时 175」系治疗药膏〔10s/175〕
        // 混淆源，翻案）。脚本拍粒度 1s×16；本侧细化到 sim tick（50ms）：
        // 320 tick × 115/320（23/64 二进制精确——总量/时限不变）。打断/
        // 重刷语义在世界侧（死亡摘除+重吃计数重置，XEO 同径）
        const EAT_TREE_HEAL_TOTAL: f32 = 115.0;
        const EAT_TREE_HEAL_SECONDS: u32 = 16;
        const SIM_TICKS_PER_SECOND: u32 = 20; // 50ms/tick——cast point 同口径
        let ticks = EAT_TREE_HEAL_SECONDS * SIM_TICKS_PER_SECOND;
        let per_tick = EAT_TREE_HEAL_TOTAL / ticks as f32; // 0.359375 精确
        let world_id = self.world_id_of(unit);
        // 令受理语义：树死+扣充能已成立即 Ok(true)——治疗是世界侧效应
        // （后端钩缺席〔独立 VM〕=无世界不治疗，不谎报令拒绝；桥/真后端
        // 全额受理）
        let _ = self.with_sim_backend(|b| {
            world_id.is_some_and(|w| b.apply_heal_over_time(w, ticks, per_tick))
        });
        Ok(true)
    }

    /// 槽位 → (单位世界 id, 物品首技能)：VM 背包（holder+slot 记账）是
    /// 背包槽→物品首技能映射表（G5 物品 CD join 面）：`(槽位 0..=5,
    /// 首技能 4CC)` 按槽序——空槽/无首技能的槽缺席。cooldowns 下行的
    /// 物品格 join：服务端拿它连 ability_cds（剩余）与画像（总时长）
    pub fn item_slots_abilities(&self, unit: Handle) -> Vec<(u8, i32)> {
        self.item
            .inventory_of(unit)
            .into_iter()
            .filter_map(|(slot, code, _)| {
                self.item
                    .info_of(code)
                    .and_then(|i| i.ability_ids.first().copied())
                    .map(|a| (slot, a))
            })
            .collect()
    }

    /// 权威，客户端只报槽位——解析全在这。can_use_item/engine_use_item 共用
    fn item_slot_ability(&self, unit: Handle, slot: u8) -> Option<(u32, i32)> {
        let world_unit = self.sim.world_of.get(&unit.0).copied()?;
        let item_code = self
            .item
            .inventory_of(unit)
            .into_iter()
            .find(|(s, _, _)| *s == slot)
            .map(|(_, code, _)| code)?;
        let ability = self
            .item
            .info_of(item_code)
            .and_then(|i| i.ability_ids.first().copied())?;
        Some((world_unit, ability))
    }

    /// 地面物品提取（G4 地面物品下行数据源，宿主泵消费）：alive ∧ 无主
    /// 条目全表——`(句柄号, 4CC 位型, x, y)`。物品是 VM 域对象（建档序
    /// 句柄，会话内稳定不复用——客户端拾取令的 id 空间即此）；全可见
    /// 假设档（GAMEPLAY §三：物品隐身/逐玩家可见性真机定案归后续）。
    /// 建档序扫描（§5.5）
    pub fn ground_items(&self) -> Vec<(u32, i32, f32, f32)> {
        self.item.ground_items()
    }

    /// 拾取预检（G4 地面物品，桥 authority 消费）：物品在册 ∧ 在地面
    /// （无主）∧ 单位有世界映射。射程闸不在此（授权面无世界坐标语义
    /// ——engine_pickup_item 消费拍裁决）
    pub fn can_pickup_item(&self, unit: Handle, item: u32) -> bool {
        let on_ground = self.item.ground_pos_of(item).is_some();
        on_ground && self.sim.world_of.get(&unit.0).copied().is_some()
    }

    /// 引擎拾取地面物品（真人操作链 G4 交互腿，桥泵入口——客户端
    /// PickupItem 命令的 VM 落点）：物品在地面闸 → 射程闸（100 假设档
    /// ——走触拾取 UX〔移动到位再拾〕归交互腿刀，v1 超距如实拒）→
    /// 入包（attach_to_unit——UnitAddItem 同径：空槽分配 + 技能码表
    /// 重算）。返回 false = 拒（物品不在/超距/满包）
    pub fn engine_pickup_item(&mut self, unit: Handle, item: u32) -> Result<bool, ExecError> {
        // 物品在地面闸 + 世界坐标（物品 x/y 记账面）
        let Some(entry_pos) = self.item.ground_pos_of(item) else {
            return Ok(false);
        };
        // 射程闸：单位世界坐标经 backend 读面（SIM_LIFE 同径——世界锁
        // 在桥侧，VM 只走 backend）
        const PICKUP_RANGE: f32 = 100.0;
        let world_unit = self.sim.world_of.get(&unit.0).copied();
        let in_range = world_unit
            .and_then(|w| self.with_sim_backend(move |b| b.unit_position(w)).flatten())
            .is_some_and(|(ux, uy)| {
                let dx = ux - entry_pos.0;
                let dy = uy - entry_pos.1;
                dx * dx + dy * dy <= PICKUP_RANGE * PICKUP_RANGE
            });
        if !in_range {
            return Ok(false);
        }
        Ok(crate::interp::item::attach_to_unit(
            self,
            crate::value::Handle(item),
            unit,
        ))
    }

    /// 引擎槽位交换（真人操作链 S6 物品拖拽，桥泵入口——客户端
    /// SwapItemSlots 命令的 VM 落点）：槽界内 + 至少一槽有物 → 记账
    /// 交换（一空 = 移动，a==b 幂等成功）。同单位内槽位变化不动背包
    /// 集合——技能码/三围零重算（码表按 holder 过滤与槽位无关）。
    /// 返回 false = 拒（界外/双空——客户端可分辨的拒绝类）
    pub fn engine_swap_item_slots(
        &mut self,
        unit: Handle,
        a: u8,
        b: u8,
    ) -> Result<bool, ExecError> {
        Ok(self.item.swap_slots(unit, a, b))
    }

    /// 引擎丢弃物品落地（真人操作链 S6 物品拖拽，桥泵入口——客户端
    /// DropItem 命令的 VM 落点）：槽有物 + droppable 闸
    /// （SetItemDroppable 真值——锁定物不可手动丢）→ detach_at_unit
    /// 同径离包：落地坐标 = 单位 VM 记账位 + 技能码/三围整表重算
    /// （装备加成即时回收，UnitRemoveItem native 同径）。返回 false =
    /// 拒（空槽/不可丢/界外同码）
    pub fn engine_drop_item(&mut self, unit: Handle, slot: u8) -> Result<bool, ExecError> {
        let Some(h) = self.item.droppable_at(unit, slot) else {
            return Ok(false);
        };
        Ok(crate::interp::item::detach_at_unit(self, h))
    }

    /// 英雄三围只读面（S4 数值面，面板消费）：合成值（基值 + 装备层，
    /// 与 97/202 派生链同源 [`crate::interp::hero::stats`]）。**不建档**——
    /// 未播种/非英雄答 None（不把非英雄卷进英雄册）
    pub fn hero_stats(&self, unit: Handle) -> Option<(i32, i32, i32)> {
        crate::interp::hero::stats(self, unit)
    }

    /// 玩家资源四元读（W5 资源下行数据链）：槽 → (金, 木, 用粮, 粮仓)。
    /// VM 记账面的单源观测——引擎购买（gold_of 同表）、脚本赏金与
    /// `SetPlayerState` 的合成结果；越界槽如实 None（宿主按
    /// [`crate::PLAYER_SLOTS`] 枚举，不必特判）
    pub fn player_resources(&self, slot: u8) -> Option<(i32, i32, i32, i32)> {
        self.players.resources_of_slot(usize::from(slot))
    }

    /// 幻象复制宿主面（幻象复制核刀）：SimBackend 钩直通——AOmi 类
    /// 镜像触发面的入口（寿命 tick 换算在调用方；脚本消费刀再封 native）
    pub fn world_create_illusion_via_backend(
        &mut self,
        source: u32,
        lifetime_ticks: u32,
        dmg_mult: f32,
    ) -> Option<u32> {
        let world = self.world_id_of(crate::value::Handle(source))?;
        self.with_sim_backend(|b| b.world_create_illusion(world, lifetime_ticks, dmg_mult))?
    }

    /// 英雄三围**纯基值**读回（属性加点刀 e2e 面）：`GetHeroStr(false)`
    /// 臂同语义（升级/直写层，不含装备/技能层）——与 [`Self::hero_stats`]
    /// （合成值）对拍即「分臂不动」断言。未播种/非英雄答 None
    pub fn hero_base_stats(&self, unit: Handle) -> Option<(i32, i32, i32)> {
        crate::interp::hero::base_stats(self, unit)
    }

    /// 英雄技能点读回（学技能链，面板/观测面消费）：经 `GetHeroSkillPoints`
    /// native 臂**单源分发**——语义与脚本侧逐字相同（hero 域记账面，含
    /// native 首触建档语义；真英雄出生即播种建档，实况不新建）。未在表/
    /// null 答 0
    pub fn hero_skill_points(&mut self, unit: Handle) -> i32 {
        match crate::interp::hero::native(self, "GetHeroSkillPoints", &[Value::Handle(unit)], 0) {
            Some(Ok(Value::Int(v))) => v,
            _ => 0,
        }
    }

    /// 技能点增减（宿主面，第二百零六刀）：`UnitModifySkillPoints` native
    /// 臂单源分发——编排层（e2e/平台）补点的正门，与脚本侧同记账。
    /// 返回修改后的余量（未在表答 0 不改）
    pub fn grant_skill_points(&mut self, unit: Handle, delta: i32) -> i32 {
        match crate::interp::hero::native(
            self,
            "UnitModifySkillPoints",
            &[Value::Handle(unit), Value::Int(delta)],
            0,
        ) {
            Some(Ok(Value::Bool(true))) => self.hero_skill_points(unit),
            _ => 0,
        }
    }

    /// 英雄等级读回（学技能链习得门槛闸；333 余量·属性页数据半边起
    /// 桥 hero_panels 同源消费——未在表/null 答 0，面板侧按「英雄恒
    /// ≥1」抬位）：`GetHeroLevel` native 臂单源分发（同
    /// [`Self::hero_skill_points`] 纪律）
    pub fn hero_level(&mut self, unit: Handle) -> i32 {
        match crate::interp::hero::native(self, "GetHeroLevel", &[Value::Handle(unit)], 0) {
            Some(Ok(Value::Int(v))) => v,
            _ => 0,
        }
    }

    /// 引擎学技能（真人操作链第二刀，桥泵入口——客户端 LearnSkill 命令的
    /// VM 落点）。与脚本侧 native **同径**：`UnitModifySkillPoints(-1)` +
    /// `IncUnitAbilityLevel`（含 ability_learned 世界同步——学习型被动
    /// 逐级画像按新级重取）。**首学分叉**（第二百零六刀）：cur=0 不再拒
    /// ——原版「学习」语义本就是入册（DotA 英雄出生册恒 {AInv}，Q/W/E/R
    /// 靠学技流入册——realpush 链级事实二的引擎侧根因即旧闸 `cur<1` 把
    /// 首学一并拒掉）。首学走 UnitAddAbility 同径（入册 1 级 + 世界同步），
    /// 闸序不变（满级/技能点/等级门槛同用）；两径学成均点火
    /// HERO_SKILL 双通道（79/42）。四闸任一不过答 false（类内不细分
    /// ——与 can_use_item 同纪律）：
    /// 单位不在表 / 已到上限（cur==max）/ 技能点≤0 / 英雄级 < 习得门槛
    pub fn engine_learn_skill(
        &mut self,
        unit: Handle,
        ability: i32,
        max_level: u8,
        req_level: i32,
    ) -> Result<bool, ExecError> {
        if self.units.get(unit).is_none() {
            return Ok(false);
        }
        let cur = self.ability_level(unit, ability);
        if cur >= i32::from(max_level) {
            return Ok(false); // 已满级（cur==max；首学 cur=0 只要 max≥1 放行）
        }
        if self.hero_skill_points(unit) <= 0 {
            return Ok(false);
        }
        if self.hero_level(unit) < req_level {
            return Ok(false);
        }
        // 消点（两径同用；纯记账无触发点火，不产 Err——防御性传播）
        if let Some(Err(e)) = crate::interp::hero::native(
            self,
            "UnitModifySkillPoints",
            &[Value::Handle(unit), Value::Int(-1)],
            0,
        ) {
            return Err(e);
        }
        if cur < 1 {
            // 首学：入册 1 级（UnitAddAbility 同径——世界 ability_learned
            // 同步在 abilities::native 臂内）
            if let Some(Err(e)) = crate::interp::abilities::native(
                self,
                "UnitAddAbility",
                &[Value::Handle(unit), Value::Int(ability)],
                0,
            ) {
                return Err(e);
            }
        } else {
            // 升级（原径）
            if let Some(Err(e)) = crate::interp::abilities::native(
                self,
                "IncUnitAbilityLevel",
                &[Value::Handle(unit), Value::Int(ability)],
                0,
            ) {
                return Err(e);
            }
        }
        // 学技事件双通道（学成即发——SelectHeroSkill 同规）
        crate::interp::events::fire_unit_event_pair(
            self,
            unit,
            crate::interp::events::HERO_EVENT_SKILL,
            crate::interp::events::PLAYER_HERO_EVENT_SKILL,
            None,
            None,
            Some(ability),
        )?;
        Ok(true)
    }
}
