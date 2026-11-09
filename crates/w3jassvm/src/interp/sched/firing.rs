//! 触发/枚举上下文栈域——「当前回调看见谁」的运行时状态（sched 子模块，
//! §4.1 按职责拆出）。
//!
//! 两栈同族：Firing 栈顶 = 正在触发的回调上下文（计时器/触发器/单位/施法/
//! 聊天等事件分发改写栈顶，动作内 GetTrigger* 族读它）；EnumCtx 栈顶 =
//! 正在枚举的上下文（ForGroup/ForForce 迭代与过滤器改写，GetEnum* 读它）。
//! SpellCtx/ChatCtx 是 Firing 的两个复合槽载荷——定义随存储侧在本域，
//! 门面经 events/chat 域 re-export（crate 根路径稳定）。
//!
//! 栈方法的 impl 块补在本文件（§4.1：后代模块可访问父模块私有字段，
//! 跨文件 impl 不需要放开字段可见性）。

use std::rc::Rc;

use super::Scheduler;
use crate::value::Handle;

/// 施法上下文（GetSpell* 族的读取面）。ability 是 4CC 整数（非句柄）；
/// 目标四选一（单位/物品/可破坏物/点坐标）由施法管线给出，缺者 None/0
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpellCtx {
    pub ability: i32,
    pub target_unit: Option<Handle>,
    pub target_item: Option<Handle>,
    pub target_destructable: Option<Handle>,
    pub x: f32,
    pub y: f32,
}

/// 聊天上下文（GetEventPlayerChatString/Matched 的读取面）：
/// msg = 玩家实敲全串；matched = 注册串（官方注释语义，恒等注册串）
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChatCtx {
    pub msg: Rc<str>,
    pub matched: Rc<str>,
}

/// 发令上下文（GetIssuedOrderId/GetOrderPointX·Y/GetOrderTarget 族 的
/// 读取面，发令事件 2.3 余量）：id 是引擎 order id 整数（基础命令 =
/// 851968+w3g 动作码——真图比较值与 83/105 刀真语料表互证；技能串
/// ≤4 可打印字符按 4CC，长串 v1 答 0 记假设档）；点形才有坐标
/// （目标/无目标形 (0,0)——真图 POINT handler 读 X/Y、TARGET 读单位，
/// 各取所需）；target 是受令目标单位句柄（widget 基型的单位臂）；目标是
/// 破坏物时走 destructible（AttackTree——两臂互斥，304 破坏物不在实体
/// id 空间）
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OrderCtx {
    pub id: i32,
    pub x: f32,
    pub y: f32,
    pub target: Option<Handle>,
    /// 目标形且目标是破坏物时的句柄（`GetOrderTargetDestructable`
    /// 的应答；其余事件 None → 答 null）
    pub destructible: Option<Handle>,
}

/// 商店购物事件（SELL_ITEM=271）的上下文（GetBuyingUnit/GetSellingUnit/
/// GetSoldItem 的应答；其余事件 None → 三 native 各答 null）
#[derive(Clone, Copy)]
pub struct SellCtx {
    pub buying: Handle,
    pub selling: Handle,
    pub sold_item: Handle,
}

/// 卖单位事件（SELL=269）的上下文（GetBuyingUnit/GetSellingUnit/
/// GetSoldUnit 的应答；175 刀——DotA 选人 = 酒馆卖单位，考古定案）
#[derive(Clone, Copy)]
pub struct SoldUnitCtx {
    pub buying: Handle,
    pub selling: Handle,
    pub sold_unit: Handle,
}

/// 正在触发的回调上下文（GetExpiredTimer / GetTriggeringTrigger /
/// GetTriggerUnit / GetTriggerPlayer / GetTriggerEventId / GetTriggeringRegion /
/// GetEventDamage / GetEventDamageSource 读栈顶）。
/// 可整体 Default：字面量站点一律 `..Default::default()`，
/// 后续加上下文槽不再逐站补字段
#[derive(Default)]
pub(crate) struct Firing {
    pub(crate) timer: Option<Handle>,
    pub(crate) trigger: Option<Handle>,
    /// 单位事件的当事单位（计时器/触发器事件为 None）
    pub(crate) unit: Option<Handle>,
    /// 玩家单位事件的注册玩家（单位级/计时器事件为 None）
    pub(crate) player: Option<Handle>,
    /// 本次事件注册所用的常量句柄（GetTriggerEventId 的应答；计时器族为 None）
    pub(crate) event: Option<Handle>,
    /// enter/leave region 事件的当事 region（其余事件为 None）
    pub(crate) region: Option<Handle>,
    /// 受击事件的伤害量（GetEventDamage 的应答；其余事件为 None → 读 0.0）
    pub(crate) damage: Option<f32>,
    /// 受击事件的伤害来源单位（GetEventDamageSource 的应答）
    pub(crate) damage_source: Option<Handle>,
    /// 施法五相位事件的上下文（GetSpell* 的应答；其余事件为 None）
    pub(crate) spell: Option<SpellCtx>,
    /// 玩家聊天事件的上下文（GetEventPlayerChatString 的应答）
    pub(crate) chat: Option<ChatCtx>,
    /// 发令事件的上下文（GetIssuedOrderId/GetOrder* 的应答；其余事件 None）
    pub(crate) order: Option<OrderCtx>,
    /// 商店购物事件的上下文（GetBuyingUnit/GetSellingUnit/GetSoldItem 的
    /// 应答；其余事件 None）
    pub(crate) sell: Option<SellCtx>,
    /// 卖单位事件的上下文（GetBuyingUnit/GetSellingUnit/GetSoldUnit 的
    /// 应答；其余事件 None）
    pub(crate) sold_unit: Option<SoldUnitCtx>,
    /// 死亡事件的击杀者（GetKillingUnit 的应答；五十五刀——世界击杀经
    /// handle_of 映射、伤害链带 source、KillUnit/状态写入等自杀路径 None）
    pub(crate) killer: Option<Handle>,
    /// 死亡事件的临终单位（GetDyingUnit 的应答；= 死亡通道的当事单位——
    /// 升级/复活等其余双通道事件 None）
    pub(crate) dying: Option<Handle>,
    /// 学技事件的技能码（GetLearnedSkill 的应答；第二百零六刀——
    /// EVENT_UNIT_HERO_SKILL=79 / EVENT_PLAYER_HERO_SKILL=42 双通道，
    /// 真图 GetLearnedSkill ×111 消费；其余事件 None → 读 0）
    pub(crate) learned: Option<i32>,
}

/// 正在枚举的上下文（ForGroup 的 GetEnumUnit / ForForce 与 ForceEnumPlayers
/// 过滤器的 GetEnumPlayer / EnumItemsInRect 的 GetFilterItem·GetEnumItem
/// 读栈顶）——与 Firing 同族的"当前回调看见谁"状态。可整体 Default
/// （Firing 同规）：字面量站点一律 `..Default::default()`，后续加上下文
/// 槽不再逐站补字段
#[derive(Default)]
pub(crate) struct EnumCtx {
    pub(crate) unit: Option<Handle>,
    pub(crate) player: Option<Handle>,
    pub(crate) item: Option<Handle>,
    pub(crate) destructable: Option<Handle>,
}

impl Scheduler {
    // ———— 触发上下文栈 ————

    pub(crate) fn push_firing(&mut self, f: Firing) {
        self.firing.push(f);
    }

    pub(crate) fn pop_firing(&mut self) {
        self.firing.pop();
    }

    pub(crate) fn expired_timer(&self) -> Option<Handle> {
        self.firing.last().and_then(|f| f.timer)
    }

    pub(crate) fn triggering_trigger(&self) -> Option<Handle> {
        self.firing.last().and_then(|f| f.trigger)
    }

    pub(crate) fn trigger_unit(&self) -> Option<Handle> {
        self.firing.last().and_then(|f| f.unit)
    }

    pub(crate) fn killing_unit(&self) -> Option<Handle> {
        self.firing.last().and_then(|f| f.killer)
    }

    pub(crate) fn dying_unit(&self) -> Option<Handle> {
        self.firing.last().and_then(|f| f.dying)
    }

    pub(crate) fn sold_unit_ctx(&self) -> Option<&SoldUnitCtx> {
        self.firing.last().and_then(|f| f.sold_unit.as_ref())
    }

    pub(crate) fn sell_ctx(&self) -> Option<&SellCtx> {
        self.firing.last().and_then(|f| f.sell.as_ref())
    }

    pub(crate) fn trigger_player(&self) -> Option<Handle> {
        self.firing.last().and_then(|f| f.player)
    }

    pub(crate) fn trigger_event(&self) -> Option<Handle> {
        self.firing.last().and_then(|f| f.event)
    }

    pub(crate) fn triggering_region(&self) -> Option<Handle> {
        self.firing.last().and_then(|f| f.region)
    }

    /// 受击事件的伤害量（非受击上下文读 0.0——constant native 的零值语义）
    pub(crate) fn event_damage(&self) -> f32 {
        self.firing.last().and_then(|f| f.damage).unwrap_or(0.0)
    }

    pub(crate) fn event_damage_source(&self) -> Option<Handle> {
        self.firing.last().and_then(|f| f.damage_source)
    }

    /// 施法上下文（施法五相位事件内可见；其余事件/裸调用 None）
    pub(crate) fn spell_ctx(&self) -> Option<SpellCtx> {
        self.firing.last().and_then(|f| f.spell)
    }

    /// 学技上下文（HERO_SKILL 事件内可见；其余事件/裸调用 None →
    /// GetLearnedSkill 答 0）。Copy 值直接取
    pub(crate) fn learned_skill(&self) -> Option<i32> {
        self.firing.last().and_then(|f| f.learned)
    }

    /// 聊天上下文（玩家聊天事件内可见；其余事件/裸调用 None）
    pub(crate) fn chat_ctx(&self) -> Option<ChatCtx> {
        self.firing.last().and_then(|f| f.chat.clone())
    }

    /// 发令上下文（发令三形事件内可见；其余事件/裸调用 None）
    pub(crate) fn order_ctx(&self) -> Option<OrderCtx> {
        self.firing.last().and_then(|f| f.order)
    }

    // ———— 枚举上下文栈（组/力迭代与过滤器） ————

    pub(crate) fn push_enum(&mut self, e: EnumCtx) {
        self.enum_ctx.push(e);
    }

    pub(crate) fn pop_enum(&mut self) {
        self.enum_ctx.pop();
    }

    pub(crate) fn enum_item(&self) -> Option<Handle> {
        self.enum_ctx.last().and_then(|e| e.item)
    }

    pub(crate) fn enum_destructable(&self) -> Option<Handle> {
        self.enum_ctx.last().and_then(|e| e.destructable)
    }
    pub(crate) fn enum_unit(&self) -> Option<Handle> {
        self.enum_ctx.last().and_then(|e| e.unit)
    }

    pub(crate) fn enum_player(&self) -> Option<Handle> {
        self.enum_ctx.last().and_then(|e| e.player)
    }
}
