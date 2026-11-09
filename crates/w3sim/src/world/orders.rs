//! 指令应用域：[`World::apply`] 的常规闸与逐令改写 + 旁路队列取走。
//!
//! 从 world.rs 拆出（§4.1 体量：一个命令域一个文件）。购买/用物品走
//! **旁路队列**——世界无物品/金币概念，语义闸在桥消费拍（VM 引擎面）；
//! 其余令直接改写实体意图态。

use super::World;
use crate::{ApplyError, EntityId, Order, QueuedIntent};

/// Shift 队列深度上限（ADR-0017 #1 候选语义「每单位 32 条」——原版
/// 真值待 REA 定点/真机核对，假设档记此）。满队丢**新令**（#7 候选：
/// 不挤最旧——先下的路点链不被后点冲掉，war3 手感惯例）
pub const ORDER_QUEUE_CAP: usize = 32;

impl World {
    /// 取走累积的购买请求（桥泵每步后调；取走即清——3.4 购买链）
    pub fn drain_buy_requests(&mut self) -> Vec<(EntityId, EntityId, i32)> {
        std::mem::take(&mut self.buy_requests)
    }

    /// 取走累积的用物品请求（真人操作链第一刀；取走即清，桥泵每步后调）
    pub fn drain_use_item_requests(&mut self) -> Vec<super::UseItemRequest> {
        std::mem::take(&mut self.use_item_requests)
    }

    /// 取走累积的吃树请求（真人操作链 G3 交互腿；取走即清，桥泵每步后
    /// 调）——`(单位, 槽位, 破坏物世界 id)`；树半边闸已在 apply 期过
    /// （id 界内 ∧ 存活），槽位/物品/充能闸在桥消费拍
    pub fn drain_use_item_destruct_requests(&mut self) -> Vec<(EntityId, u8, u32)> {
        std::mem::take(&mut self.use_item_destruct_requests)
    }

    /// 取走累积的拾取请求（真人操作链 G4 地面物品；取走即清，桥泵每步
    /// 后调）——`(单位, 物品 VM 句柄号)`；物品闸全在桥消费拍
    pub fn drain_pickup_requests(&mut self) -> Vec<(EntityId, u32)> {
        std::mem::take(&mut self.pickup_requests)
    }

    /// 取走累积的学技能请求（真人操作链第二刀；取走即清，桥泵每步后调）
    pub fn drain_learn_requests(&mut self) -> Vec<(EntityId, i32)> {
        std::mem::take(&mut self.learn_requests)
    }

    /// 取走累积的槽位交换请求（真人操作链 S6 物品拖拽；取走即清，桥泵
    /// 每步后调）——`(单位, 槽 a, 槽 b)`；槽位闸全在桥消费拍
    /// engine_swap_item_slots
    pub fn drain_swap_item_requests(&mut self) -> Vec<(EntityId, u8, u8)> {
        std::mem::take(&mut self.swap_item_requests)
    }

    /// 取走累积的丢弃请求（真人操作链 S6 物品拖拽；取走即清，桥泵每步
    /// 后调）——`(单位, 槽位)`；物品闸（有物/droppable）全在桥消费拍
    /// engine_drop_item
    pub fn drain_drop_item_requests(&mut self) -> Vec<(EntityId, u8)> {
        std::mem::take(&mut self.drop_item_requests)
    }

    /// 应用一条玩家指令（存在性/存活/越界校验；**所有权校验在 w3server**）。
    ///
    /// Shift 语义（ADR-0017 分刀 1）：`Queued` 包裹先剥壳（嵌套防御性
    /// 展平）——可排五族（Move/AttackMove/Attack/Cast/UseItem）入单位
    /// 队尾（容量 [`ORDER_QUEUE_CAP`]）；其余族落穿为立即执行（Stop 的
    /// 打断语义随之清队，学技/购物旁路不动意图态）。非 queued 令保持
    /// 现行覆盖语义且清空整队（war3：非 shift 令取代整队）。
    /// 发令事件在**入队拍**镜像（假设档：原版 GetIssuedOrderId 族对
    /// shift 令的触发拍未逆向——按 141「受理即镜像」同径）；弹栈执行
    /// 不重发（那是执行不是新发令）
    pub fn apply(&mut self, o: Order) -> Result<(), ApplyError> {
        let Some((id, o, queued)) = self.prepare(o)? else {
            return Ok(());
        };
        if queued {
            // 可排族入队尾；其余族落穿为立即执行（下方 execute 路径，
            // Stop 的打断清队随之成立）
            if let Some(intent) = QueuedIntent::from_order(o) {
                let e = self.entity_mut(id).unwrap();
                if e.order_queue.len() >= ORDER_QUEUE_CAP {
                    return Ok(()); // 满队丢新令（#7 候选语义，假设档）
                }
                e.order_queue.push(intent);
                // 发令镜像在入队拍（QueuedIssue——触发不翻 current_order，
                // 队令尚未执行；分刀 2 相位语义）
                super::orderev::push(self, &o, super::orderev::OrderEventPhase::QueuedIssue);
                return Ok(());
            }
        } else {
            // 显式令：清空整队（war3：非 shift 令取代整队）
            self.entity_mut(id).unwrap().order_queue.clear();
        }
        self.execute(o)?;
        // 发令事件入队（141：受理成功的命令镜像——脚本/网络/回放同径；
        // Cast 不入队见 orderev 模块注释）
        super::orderev::push(self, &o, super::orderev::OrderEventPhase::Issue);
        Ok(())
    }

    /// 即时令分岔（ADR-0017 分刀 2，#6 候选语义——**即发即忘不清队**，
    /// 假设档：原版 IssueInstant*/Immediate 对 shift 队列的作用未逆向，
    /// REA 定案归后续）：常规闸与 [`Self::apply`] 同面（prepare 共用），
    /// 执行 + 发令事件（Issue 相位——即时令就是当前令）但**队列原样**
    /// ——脚本即时令不打断玩家 shift 路点链，当前令完成拍弹栈自然续队。
    /// 仅 VM 脚本面可达（Instant* 家族无 stop 臂——打断清队语义不受影响；
    /// 网络协议零触碰）
    pub fn apply_instant(&mut self, o: Order) -> Result<(), ApplyError> {
        let Some((_id, o, _queued)) = self.prepare(o)? else {
            return Ok(());
        };
        self.execute(o)?;
        super::orderev::push(self, &o, super::orderev::OrderEventPhase::Issue);
        Ok(())
    }

    /// 常规闸共用面（apply/apply_instant）：剥壳（Queued 包裹嵌套防御性
    /// 展平到最内层；坏载荷未知 tag 如实拒绝）→ 界内/存在/存活校验。
    /// `None` = 无世界语义的令（聊天；剥壳后仍为 Queued 的防御臂）——
    /// 调用方如实 Ok 跳过。先无借用校验再改写（避免跨调用持有实体引用）
    fn prepare(&mut self, o: Order) -> Result<Option<(EntityId, Order, bool)>, ApplyError> {
        let mut o = o;
        let mut queued = false;
        while let Order::Queued(intent) = o {
            queued = true;
            o = intent.into_order().ok_or(ApplyError::NoSuchUnit)?;
        }
        let id = match o {
            Order::Move { unit, x, y } | Order::AttackMove { unit, x, y } => {
                if !self.arena.contains(x, y) {
                    return Err(ApplyError::OutOfBounds);
                }
                unit
            }
            // 点施法同样不许把落点甩到界外（目标施法的坐标由目标位置定，不查）
            Order::Cast {
                unit,
                x,
                y,
                target: None,
                ..
            } => {
                if !self.arena.contains(x, y) {
                    return Err(ApplyError::OutOfBounds);
                }
                unit
            }
            // 点/无目标用物品同口径查界内（目标形式坐标由目标位置定，不查）
            Order::UseItem {
                unit,
                x,
                y,
                target: None,
                ..
            } => {
                if !self.arena.contains(x, y) {
                    return Err(ApplyError::OutOfBounds);
                }
                unit
            }
            Order::Attack { unit, .. }
            | Order::AttackTree { unit, .. }
            | Order::Stop { unit }
            | Order::Cast { unit, .. }
            | Order::BuyItem { unit, .. }
            | Order::UseItem { unit, .. }
            | Order::UseItemOnDestructable { unit, .. }
            | Order::Hold { unit }
            | Order::Patrol { unit, .. }
            | Order::PickupItem { unit, .. }
            | Order::SwapItemSlots { unit, .. }
            | Order::DropItem { unit, .. }
            | Order::LearnSkill { unit, .. } => unit,
            // 排队包裹已在剥壳循环展开（into_order 不产 Queued）——逻辑
            // 不可达；防御臂保持 no-panic 契约（None 跳过，不炸世界）
            Order::Queued(_) => return Ok(None),
            // 聊天＝宿主侧事件（真人聊天链）：世界零语义（正常路径下
            // Match 在生效拍已拦截；臂的存在是穷举性要求）
            Order::Chat { .. } => return Ok(None),
        };
        if self.entity(id).is_none() {
            return Err(ApplyError::NoSuchUnit);
        }
        if !self.entity(id).unwrap().is_alive() {
            return Err(ApplyError::UnitDead);
        }
        Ok(Some((id, o, queued)))
    }

    /// 令效果单源（apply 与弹栈共用；调用方已过常规闸——单位存在且
    /// 存活）。返回 Err = 执行期拒绝（弹栈侧忽略并弃该条）
    fn execute(&mut self, o: Order) -> Result<(), ApplyError> {
        match o {
            Order::Move { unit, x, y } => {
                let e = self.entity_mut(unit).unwrap();
                e.backswing = 0; // 移动令取消后摇（war3 手感）
                e.goal = Some((x, y));
                e.path.clear(); // 缓存失效，移动拍按新 goal 重算
                e.attack = None;
                e.attack_destructible = None;
                e.hold = None;
                e.patrol = None; // 新显式指令清保持位（H 窗）
                e.auto_acquire = false; // 新显式指令取消姿态（attack-move 由桥随后单独开启）
            }
            // 攻击移动 = Move 的全部效果 + 姿态开启（原子——录像回放与桥侧
            // order_attack_move 两步法语义等价，命令流形态自此对齐）
            Order::AttackMove { unit, x, y } => {
                let e = self.entity_mut(unit).unwrap();
                e.backswing = 0; // 同上：新姿态令取消后摇
                e.goal = Some((x, y));
                e.path.clear();
                e.attack = None;
                e.attack_destructible = None;
                e.hold = None; // 新显式指令清保持位（H 窗）
                e.auto_acquire = true;
            }
            Order::Attack { unit, target } => {
                if self.entity(target).is_some_and(|t| t.invulnerable) {
                    return Err(ApplyError::NoSuchUnit);
                }
                // 目标须存在且存活；已死者视同无目标（对局中目标可能刚死）
                let ok = self.entity(target).map(|t| t.is_alive()).unwrap_or(false);
                let e = self.entity_mut(unit).unwrap();
                e.attack = ok.then_some(target);
                e.attack_destructible = None;
                e.hold = None; // 新显式指令清保持位（H 窗）
                e.auto_acquire = false;
                if ok {
                    e.goal = None;
                    e.path.clear();
                }
            }
            // 普攻杀树（G2 攻击目标臂第二段）：效果单源复用
            // `order_attack_destructible`（342 首段——kind 限/树界内∧存活
            // 闸与互斥令断清全在那）。拒绝统一 NoSuchUnit：prepare 已保
            // 下令单位存在且存活，false 只剩「树不可攻」（kind 限/死树/
            // 界外），与上方 Attack 无敌目标先例同码（不可攻目标不分类
            // 纪律）
            Order::AttackTree { unit, destructible } => {
                if !self.order_attack_destructible(unit, destructible) {
                    return Err(ApplyError::NoSuchUnit);
                }
            }
            Order::Stop { unit } => {
                let e = self.entity_mut(unit).unwrap();
                e.backswing = 0; // 停止同样打断后摇
                e.goal = None;
                e.path.clear();
                e.attack = None;
                e.attack_destructible = None;
                e.hold = None;
                e.patrol = None; // 停止清保持位（H 窗——H 的反义令）
                e.auto_acquire = false;
            }
            // 保持姿态（H 键，SOLO 行 118）：Stop 的全部清场 + 锚位当前
            // 位 + 保留自动采集——决策臂（world.rs）按锚位语义给「仅射程
            // 内采集、永不 Follow」。可排队族：shift+H 弹栈执行亦走本臂
            Order::Hold { unit } => {
                let e = self.entity_mut(unit).unwrap();
                e.backswing = 0; // 打断后摇（war3 手感，Stop 同法）
                e.goal = None;
                e.path.clear();
                e.attack = None;
                e.attack_destructible = None;
                e.auto_acquire = true;
                e.hold = Some((e.x, e.y));
                e.patrol = None; // H 清巡逻（互斥姿态）
            }
            // 巡逻（P 键，SOLO 行 118）：目标点 + 锚位当前位 + 自动采集。
            // 决策臂（world.rs）：goal 交替折返 + auto_acquire 路上采集。
            // 任意新显式令清位（Move/Stop 同法）
            Order::Patrol { unit, x, y } => {
                let e = self.entity_mut(unit).unwrap();
                e.backswing = 0;
                e.goal = Some((x, y)); // 第一段：走向目标点
                e.path.clear();
                e.attack = None;
                e.attack_destructible = None;
                e.auto_acquire = true; // 路上自动采集（attack-move 同法）
                e.patrol = Some((e.x, e.y));
                e.hold = None;
            }
            // 购物＝旁路入队（世界无物品/金币概念——语义闸在 VM；商店
            // 须存在且存活，买家常规闸已在上方共用路径过）。不镜像发令
            // 事件（141 的 order-id 面——购物的 order id 挂在物品上，
            // v1 记余量）
            Order::BuyItem { unit, shop, item } => {
                let ok = self.entity(shop).is_some_and(|s| s.is_alive());
                if !ok {
                    return Err(ApplyError::NoSuchUnit);
                }
                self.buy_requests.push((unit, shop, item));
            }
            // 用物品＝旁路入队（BuyItem 同构：世界无物品概念，语义闸在桥
            // 消费拍 engine_use_item——槽位有物/物品首技能/施法五闸都在那）。
            // 不镜像发令事件（order id 挂在物品上，v1 记余量——同 BuyItem）
            Order::UseItem {
                unit,
                slot,
                target,
                x,
                y,
            } => {
                self.use_item_requests.push((unit, slot, target, (x, y)));
            }
            // 学技能＝旁路入队（UseItem 同构：世界无技能概念，语义闸在桥
            // 消费拍 engine_learn_skill——技能点/技能册/上限/习得等级四闸
            // 都在那。无坐标形式——越界闸不适用）。不镜像发令事件（学习
            // 令 id 未证，v1 记余量——同 BuyItem/UseItem）
            Order::LearnSkill { unit, ability } => {
                self.learn_requests.push((unit, ability));
            }
            // 吃树＝旁路入队（UseItem 同构）+ **树半边闸在世界侧**（世界
            // 拥有破坏物表——304 起）：id 界内 ∧ 存活，死树/无树如实拒
            // UseItemRejected，不给桥递脏请求。槽位/物品/充能闸在桥消费
            // 拍 engine_use_item_on_destructable。不镜像发令事件（同
            // UseItem 记余量——施法若成立，五相位事件已是脚本可见面）
            Order::UseItemOnDestructable {
                unit,
                slot,
                destructible,
            } => {
                let ok = self.destructible(destructible).is_some_and(|d| d.alive);
                if !ok {
                    return Err(ApplyError::UseItemRejected);
                }
                self.use_item_destruct_requests
                    .push((unit, slot, destructible));
            }
            // 拾取＝旁路入队（UseItem 同构）：物品是 VM 域对象——sim 无
            // 物品概念纪律不动，物品在册/在地面/射程闸全在桥消费拍
            // engine_pickup_item。无坐标形式（物品 id 即定位）。不镜像
            // 发令事件（令 id 挂在物品句柄上，v1 记余量——同 BuyItem/UseItem）
            Order::PickupItem { unit, item } => {
                self.pickup_requests.push((unit, item));
            }
            // 槽位交换＝旁路入队（PickupItem 同构）：sim 无物品概念纪律
            // 不动，槽界内/双空 no-op 闸在桥消费拍
            // engine_swap_item_slots。不镜像发令事件（令 id 挂在物品上，
            // v1 记余量——同 BuyItem/UseItem/PickupItem）
            Order::SwapItemSlots { unit, a, b } => {
                self.swap_item_requests.push((unit, a, b));
            }
            // 丢弃落地＝旁路入队（同构）：槽有物/droppable 闸在桥消费拍
            // engine_drop_item（落地坐标=单位 VM 记账位）
            Order::DropItem { unit, slot } => {
                self.drop_item_requests.push((unit, slot));
            }
            // 聊天＝宿主侧事件：世界零语义（正常路径 Match 生效拍已拦截，
            // 此臂为直连 apply 调用方的穷举护栏）
            Order::Chat { .. } => {}
            // 施法＝进入 3.3 状态机（五闸都在 order_cast 里）。被拒即执行期
            // 拒绝：客户端拿**同一个原因码**（不分类，见 ApplyError 注）
            Order::Cast {
                unit,
                ability,
                level,
                target,
                x,
                y,
            } => {
                let point = target.is_none().then_some((x, y));
                if !self.order_cast(unit, ability, level, target, point) {
                    return Err(ApplyError::CastRejected);
                }
            }
            // 排队包裹已在 apply 剥壳，execute 不见它（穷举护栏）
            Order::Queued(_) => {}
        }
        Ok(())
    }

    /// 弹栈执行（ADR-0017 分刀 1）：当前令完成拍调——弹队首一条立即
    /// 执行。执行失败（目标死/越界/施法五闸）弃该条**不链式弹栈**
    /// （失败续弹语义未证，假设档；也避免单 tick 无界循环）。不镜像
    /// 发令事件（入队拍已镜像——那是发令，这是执行）
    pub(crate) fn advance_queue(&mut self, id: EntityId) {
        let Some(front) = self.entity(id).and_then(|e| e.order_queue.first().copied()) else {
            return;
        };
        if let Some(pos) = self.entities.iter().position(|e| e.id == id) {
            self.entities[pos].order_queue.remove(0);
        }
        if let Some(o) = front.into_order() {
            let _ = self.execute(o);
            // PopExec（分刀 2）：只同步 current_order 不点火——弹栈执行
            // 开始才是真「当前令」（Cast 不入事件线，orderev 模块注释）
            super::orderev::push(self, &o, super::orderev::OrderEventPhase::PopExec);
        }
    }

    /// 队列深度（诊断/测试面；`order_queue` 字段直读的语义封装）
    pub fn queue_len(&self, id: EntityId) -> usize {
        self.entity(id).map_or(0, |e| e.order_queue.len())
    }
}
