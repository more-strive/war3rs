//! 非攻击技能/施法与订单域已证 native 的 JASS 分发桥（E-0310 全档 S1–S16）。
//!
//! 入桥（逐名证据锚见各臂注记；「仅接证据闭合项」）：
//! - S2：`UnitRemoveAbility`／`Get/Set/Inc/DecUnitAbilityLevel`／`SetPlayerAbilityAvailable`；
//! - S3：`UnitResetCooldown`；
//! - S5：`GetSpellAbility`／`Id`／`Unit`／`TargetUnit`／`TargetItem`／
//!   `TargetDestructable`／`TargetLoc`／`TargetX`／`TargetY`；
//! - S6：`OrderId`／`OrderId2String`／`IssueImmediateOrderById`／
//!   `IssuePointOrder*`／`IssueTargetOrderById`／`GetIssuedOrderId`／`GetUnitCurrentOrder`。
//!   `StrToOrderId@0x6f1f1900` 为引擎内部解析器（不在 native 表），产品面留在
//!   [`crate::world_runtime::spell::orders::OrderTable::str_to_order_id`]；
//! - **S9**：20 名 `IssueBuild*`／`IssueInstant*`／`IssueNeutral*`／`Group*Order*`
//!   变体（真链：门 → 构造 → 提交；原 U-S3 具名拒臂已全部移除）；
//! - **S14**：六名 `GetOrderPointLoc/X/Y`／`GetOrderTarget(Unit)`／`GetOrderedUnit`；
//! - **S15**：`AbilityId`／`AbilityId2String`／`GetLearnedSkill`／`GetLearnedSkillLevel`／
//!   `UnitModifySkillPoints`。
//!
//! **保留 tick_exec 既有臂**（返回 `None` 交外层；E-0253/E-0278 记录面，单一源不重复）：
//! `UnitAddAbility`／`UnitMakeAbilityPermanent`／`IssueImmediateOrder`／`IssueTargetOrder`。
//! 这些臂经 [`TickExecCore::spell_ensure_ability`] 在 S2 读侧惰性同步 spell 域容器。
//!
//! **运行期现场**：订单类型旗标表（`CCommandBar`）、订单/技能事件现场与 JASS 串驻留表
//! 全部落在 [`OrderTable`]（`TickExecCore.spell_orders`）内——本窗零触碰 `tick_exec.rs`。
//!
//! **产品近似（`U-S19`）**：`Unit_CanIssuePt/Tgt/Imm` 的逐能力订单匹配谓词与全链最小
//! 错误码归并次序以「单位标志 ＋ 能力链最小错误码」近似；`BuildOrder_Core` 无建造队列，
//! 恒放行；群组核逐成员求值以首成员代表（提交次数与返回值仍逐成员）。

use crate::jass::slot_kind;
use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::tick_exec::{TickExecCore, PLAYER_HANDLE_BASE};
use crate::world_runtime::spell::ability::{
    dec_level, get_level, inc_level, make_permanent, set_level, CAbility,
};
use crate::world_runtime::spell::data::AbilityDefData;
use crate::world_runtime::spell::events::{self, SpellEventContext};
use crate::world_runtime::spell::issue_core::{IssueAction, OrderGates};
use crate::world_runtime::spell::order_getters;
use crate::world_runtime::spell::order_variants;
use crate::world_runtime::spell::orders::{self, OrderTable};
use crate::world_runtime::spell::precast;
use crate::world_runtime::spell::skill;

// ── 子模块注记：实参解析助手与真链门值供给各自成文件 ──
mod gates;
mod resolve;

use gates::RuntimeGates;
use resolve::*;
/// `UnitRemoveAbility@0x6f1fb0b0`。
pub const FN_UNIT_REMOVE_ABILITY: u32 = 0x6F1F_B0B0;
/// `GetUnitAbilityLevel@0x6f1e5ef0`。
pub const FN_GET_UNIT_ABILITY_LEVEL: u32 = 0x6F1E_5EF0;
/// `SetUnitAbilityLevel@0x6f1f7140`。
pub const FN_SET_UNIT_ABILITY_LEVEL: u32 = 0x6F1F_7140;
/// `IncUnitAbilityLevel@0x6f1e7340`。
pub const FN_INC_UNIT_ABILITY_LEVEL: u32 = 0x6F1E_7340;
/// `DecUnitAbilityLevel@0x6f1df1b0`。
pub const FN_DEC_UNIT_ABILITY_LEVEL: u32 = 0x6F1D_F1B0;
/// `SetPlayerAbilityAvailable@0x6f1f6000`。
pub const FN_SET_PLAYER_ABILITY_AVAILABLE: u32 = 0x6F1F_6000;
/// `UnitResetCooldown@0x6f1fb270`。
pub const FN_UNIT_RESET_COOLDOWN: u32 = 0x6F1F_B270;
/// `GetSpellAbilityId@0x6f1e4dd0`。
pub const FN_GET_SPELL_ABILITY_ID: u32 = 0x6F1E_4DD0;
/// `OrderId@0x6f1f18d0`。
pub const FN_ORDER_ID: u32 = 0x6F1F_18D0;
/// `IssueImmediateOrderById@0x6f1e90a0`。
pub const FN_ISSUE_IMMEDIATE_BY_ID: u32 = 0x6F1E_90A0;
/// `GetIssuedOrderId@0x6f1e2b60`。
pub const FN_GET_ISSUED_ORDER_ID: u32 = 0x6F1E_2B60;
/// `GetOrderFlags@0x6f399290`（S7 已实装：运行期订单类型表读面，见
/// [`crate::world_runtime::spell::command_bar`]）。
pub const FN_GET_ORDER_FLAGS: u32 = 0x6F39_9290;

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
fn handle_slot(h: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: h,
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

/// 模型层事件汇（施法事件发射记录，本地收集后并入执行域）。
#[derive(Debug, Clone, Default)]
pub struct SpellEventRecord {
    pub event: u32,
    pub ability_id: u32,
    pub caster: i32,
}

impl TickExecCore {
    /// 置订单事件现场（S14 六名 `GetOrder*` 的读源）。
    pub fn set_order_event_ctx(
        &mut self,
        ctx: crate::world_runtime::spell::order_getters::OrderEventCtx,
    ) {
        self.spell_orders.set_order_event(ctx);
    }

    /// 置技能事件现场（S15 `GetLearnedSkill(Level)` 的读源）。
    pub fn set_skill_event_ctx(&mut self, ctx: crate::world_runtime::spell::skill::SkillEventCtx) {
        self.spell_orders.set_skill_event(ctx);
    }

    /// 运行期 `CCommandBar` 只读面（测试/诊断用）。
    pub fn spell_command_bar(&self) -> &crate::world_runtime::spell::command_bar::CommandBar {
        self.spell_orders.bar()
    }

    /// 运行期 `CCommandBar` 可写面（注册订单/装载旗标站点）。
    pub fn spell_command_bar_mut(
        &mut self,
    ) -> &mut crate::world_runtime::spell::command_bar::CommandBar {
        self.spell_orders.bar_mut()
    }

    /// 装载 33 处已知订单旗标站点（幂等）。
    pub fn spell_ensure_command_bar(&mut self) {
        self.spell_orders.ensure_bar();
    }

    /// JASS 串驻留（非空 → 1 基 id；空 → 0）。
    pub fn spell_intern(&mut self, s: &str) -> i32 {
        self.spell_orders.intern(s)
    }

    /// 装载 S1 SLK 构建出的 def 表（键＝实例 alias fourCC）。
    pub fn install_ability_defs(&mut self, defs: std::collections::BTreeMap<u32, AbilityDefData>) {
        self.spell_defs = defs;
    }
    /// 装载 348 条静态订单表（真字节 `0x6f46a570` 提取）。
    pub fn install_order_table(&mut self) {
        self.spell_orders.install_static_table();
    }
    /// spell 域读面。
    pub fn spell_defs(&self) -> &std::collections::BTreeMap<u32, AbilityDefData> {
        &self.spell_defs
    }
    pub fn spell_orders(&self) -> &OrderTable {
        &self.spell_orders
    }
    pub fn spell_event_log(&self) -> &[SpellEventRecord] {
        &self.spell_event_log
    }
    pub fn spell_event_ctx(&self) -> Option<&SpellEventContext> {
        self.spell_event_ctx.as_ref()
    }
    /// 单位技能链读面（测试/宿主观察；引擎＝`[unit+0x1dc]`）。
    pub fn spell_abilities_of(
        &self,
        unit: i32,
    ) -> Option<&crate::world_runtime::spell::ability::UnitAbilities> {
        self.spell_abilities.get(&unit)
    }
    /// 单枚技能读面（`FindAbility` 语义：7 硬编码槽＋链表）。
    pub fn spell_ability(&self, unit: i32, id: u32) -> Option<&CAbility> {
        let entry = self.spell_abilities.get(&unit)?;
        entry.find(id).and_then(|i| entry.list.get(i))
    }
    /// 单枚技能写面（宿主／测试驱动施法时序与状态下发）。
    pub fn spell_ability_mut(&mut self, unit: i32, id: u32) -> Option<&mut CAbility> {
        let entry = self.spell_abilities.get_mut(&unit)?;
        let idx = entry.find(id)?;
        entry.list.get_mut(idx)
    }

    /// 显式注入当前施法事件现场（fire 窗口；宿主/测试供给）。
    pub fn set_spell_event_ctx(&mut self, ctx: Option<SpellEventContext>) {
        self.spell_event_ctx = ctx;
    }

    /// 显式注入订单事件码（`GetIssuedOrderId` 的 fire 窗口）。
    pub fn set_order_event(&mut self, event: Option<i32>) {
        self.ctx_order_event = event;
    }

    /// 显式注入技能剩余冷却（`UnitResetCooldown` 的 `>0.01f` 重排输入；
    /// 真计时器未建模，宿主/测试供给）。
    pub fn set_spell_reset_remaining(&mut self, remaining: f32) {
        self.spell_reset_remaining = remaining;
    }

    /// 由 tick_exec 既有 `UnitAddAbility` 臂的 `rec.abilities` 惰性同步 spell 域容器
    /// （E-0253 记录面 ↔ E-0310 CAbility 模型单一源）。
    pub fn spell_ensure_ability(&mut self, unit: i32, id: i32) {
        let def = self.spell_defs.get(&(id as u32)).cloned();
        let entry = self.spell_abilities.entry(unit).or_default();
        if entry.find(id as u32).is_none() {
            entry.insert_head(CAbility::new(id as u32, def));
        }
    }

    /// E-0310 S2：`UnitMakeAbilityPermanent` 引用计数（`perm_38` 加减，返回
    /// 累计值域由 `make_permanent` 核；spell 域为单源，tick_exec 记录面同步）。
    pub fn spell_make_permanent(&mut self, unit: i32, id: i32, perm: bool) {
        self.spell_ensure_ability(unit, id);
        if let Some(entry) = self.spell_abilities.get_mut(&unit) {
            if let Some(idx) = entry.find(id as u32) {
                make_permanent(Some(&mut entry.list[idx]), perm);
            }
        }
    }

    /// 发射一枚施法事件（模型层记录；双码由调用方给定）。
    pub fn emit_spell_event(&mut self, event: u32, ability_id: u32, caster: i32) {
        self.spell_event_log.push(SpellEventRecord {
            event,
            ability_id,
            caster,
        });
    }
}

/// 分发技能域 native；非本域返回 `None` 交外层继续分派。
pub fn try_call_spell(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    match name {
        // ===== 保留 tick_exec 既有臂（单一源，不重复） =====
        "UnitAddAbility"
        | "UnitMakeAbilityPermanent"
        | "IssueImmediateOrder"
        | "IssueTargetOrder" => None,

        // ===== S2 增删/等级/永久/玩家禁用 =====
        "UnitRemoveAbility" => {
            let unit = int_arg(args, 0);
            let id = int_arg(args, 1) as u32;
            let removed = if let Some(entry) = core.spell_abilities.get_mut(&unit) {
                entry.remove(id)
            } else {
                false
            };
            if let Some(rec) = core.units.get_mut(&unit) {
                rec.abilities.remove(&(id as i32));
            }
            Some(Ok(bool_slot(removed)))
        }
        "GetUnitAbilityLevel" => {
            let unit = int_arg(args, 0);
            let id = int_arg(args, 1) as u32;
            // 惰性同步：既有 UnitAddAbility 臂记录面 → spell 容器。
            if core
                .units
                .get(&unit)
                .is_some_and(|r| r.abilities.contains_key(&(id as i32)))
            {
                core.spell_ensure_ability(unit, id as i32);
            }
            let level = core
                .spell_abilities
                .get(&unit)
                .and_then(|e| e.find(id).and_then(|i| e.list.get(i)))
                .map(|a| get_level(Some(a)))
                .unwrap_or(0);
            Some(Ok(int_slot(level)))
        }
        "SetUnitAbilityLevel" | "IncUnitAbilityLevel" | "DecUnitAbilityLevel" => {
            let unit = int_arg(args, 0);
            let id = int_arg(args, 1) as u32;
            if core
                .units
                .get(&unit)
                .is_some_and(|r| r.abilities.contains_key(&(id as i32)))
            {
                core.spell_ensure_ability(unit, id as i32);
            }
            let Some(entry) = core.spell_abilities.get_mut(&unit) else {
                return Some(Ok(int_slot(0)));
            };
            let Some(idx) = entry.find(id) else {
                return Some(Ok(int_slot(0)));
            };
            let level = match name {
                "SetUnitAbilityLevel" => set_level(&mut entry.list[idx], int_arg(args, 2)),
                "IncUnitAbilityLevel" => inc_level(&mut entry.list[idx]),
                _ => dec_level(&mut entry.list[idx]),
            };
            Some(Ok(int_slot(level)))
        }
        "SetPlayerAbilityAvailable" => {
            core.player_ability_avail.set_available(
                int_arg(args, 0),
                int_arg(args, 1) as u32,
                args.get(2).is_some_and(|s| s.value != 0),
            );
            Some(Ok(null_slot()))
        }

        // ===== S3 冷却 =====
        "UnitResetCooldown" => {
            let unit = int_arg(args, 0);
            // 遍历全链派生自 'AAsp' 的技能；剩余时间由宿主显式供给，本产品面
            // 以 `precast::reset_cooldown` 的 0.01f 重排核判定（剩余时间缺省 0→
            // 跳过；宿主可经 `spell_apply_reset` 注入剩余值）。此处清除冷却位是
            // 重排到期后的可观察结果（真字节 OnCooldownDone 同形）。
            let remaining: f32 = core.spell_reset_remaining;
            let defs_snapshot: Vec<u32> = core.spell_defs.keys().copied().collect();
            if let Some(entry) = core.spell_abilities.get_mut(&unit) {
                for a in &mut entry.list {
                    if defs_snapshot.contains(&a.id_34)
                        && precast::reset_cooldown(a, remaining).is_some()
                    {
                        a.flags_20 &= !crate::world_runtime::spell::ability::ABIL_FLAG_ON_COOLDOWN;
                    }
                }
            }
            Some(Ok(null_slot()))
        }

        // ===== S5 GetSpell*（10 事件码门 + 'AAsm' 门） =====
        "GetSpellAbilityId" => {
            let Some(ctx) = core.spell_event_ctx.as_ref() else {
                return Some(Err(unsupported(
                    name,
                    "fire 窗口缺席（施法事件上下文未置）",
                    FN_GET_SPELL_ABILITY_ID,
                )));
            };
            let ev = core.ctx_event_key.unwrap_or(0) as u32;
            Some(Ok(int_slot(events::get_spell_ability_id(ctx, ev) as i32)))
        }
        "GetSpellAbility" => {
            let Some(ctx) = core.spell_event_ctx.as_ref() else {
                return Some(Err(unsupported(
                    name,
                    "fire 窗口缺席（施法事件上下文未置）",
                    FN_GET_SPELL_ABILITY_ID,
                )));
            };
            let ev = core.ctx_event_key.unwrap_or(0) as u32;
            Some(Ok(handle_slot(events::get_spell_ability(ctx, ev))))
        }
        "GetSpellAbilityUnit" => {
            let Some(ctx) = core.spell_event_ctx.as_ref() else {
                return Some(Err(unsupported(
                    name,
                    "fire 窗口缺席（施法事件上下文未置）",
                    FN_GET_SPELL_ABILITY_ID,
                )));
            };
            let ev = core.ctx_event_key.unwrap_or(0) as u32;
            Some(Ok(handle_slot(events::get_spell_ability_unit(ctx, ev))))
        }
        "GetSpellTargetUnit" | "GetSpellTargetItem" | "GetSpellTargetDestructable" => {
            let Some(ctx) = core.spell_event_ctx.as_ref() else {
                return Some(Err(unsupported(
                    name,
                    "fire 窗口缺席（施法事件上下文未置）",
                    FN_GET_SPELL_ABILITY_ID,
                )));
            };
            let ev = core.ctx_event_key.unwrap_or(0) as u32;
            let v = match name {
                "GetSpellTargetUnit" => events::get_spell_target_unit(ctx, ev),
                "GetSpellTargetItem" => events::get_spell_target_item(ctx, ev),
                _ => events::get_spell_target_destructable(ctx, ev),
            };
            Some(Ok(handle_slot(v)))
        }
        "GetSpellTargetX" | "GetSpellTargetY" => {
            let Some(ctx) = core.spell_event_ctx.as_ref() else {
                return Some(Err(unsupported(
                    name,
                    "fire 窗口缺席（施法事件上下文未置）",
                    FN_GET_SPELL_ABILITY_ID,
                )));
            };
            let ev = core.ctx_event_key.unwrap_or(0) as u32;
            let v = if name == "GetSpellTargetX" {
                events::get_spell_target_x(ctx, ev)
            } else {
                events::get_spell_target_y(ctx, ev)
            };
            Some(Ok(real_slot(v)))
        }
        "GetSpellTargetLoc" => {
            let Some(ctx) = core.spell_event_ctx.as_ref() else {
                return Some(Err(unsupported(
                    name,
                    "fire 窗口缺席（施法事件上下文未置）",
                    FN_GET_SPELL_ABILITY_ID,
                )));
            };
            let ev = core.ctx_event_key.unwrap_or(0) as u32;
            match events::get_spell_target_loc(ctx, ev) {
                Some((x, y)) => {
                    let h = core.create_location(x, y);
                    Some(Ok(handle_slot(h)))
                }
                None => Some(Ok(null_slot())),
            }
        }

        // ===== S6 订单表/查名/Issue*/GetIssuedOrder* =====
        "OrderId" => {
            // S 实参为字面量串 id（桥内解析面）；按 literal_text 取串。
            let name = core
                .literal_text(int_arg(args, 0))
                .unwrap_or("")
                .to_string();
            Some(Ok(int_slot(core.spell_orders.order_id(&name) as i32)))
        }
        "OrderId2String" => {
            let s = core
                .spell_orders
                .order_id2string(int_arg(args, 0) as u32)
                .to_string();
            Some(Ok(intern_string(core, &s)))
        }
        // 注：`StrToOrderId@0x6f1f1900` 是引擎内部解析器（名→ID，未命中回退对象名表
        // `+0x4`），**不在** JASS native 表内（`native_table.rs` 无实名）——故不入桥分派；
        // 产品面经 [`OrderTable::str_to_order_id`] 供 `IssuePointOrder` 名形与测试消费。
        "IssueImmediateOrderById" => {
            let unit = int_arg(args, 0);
            let order_id = int_arg(args, 1) as u32;
            let unit_flags = core.units.get(&unit).map(|u| u.flags_5c).unwrap_or(0);
            // 全链三重禁用门归并（`0x6f680540` 遍历 `[unit+0x1dc]`；最小非零码）。
            let abil_err = core
                .spell_abilities
                .get(&unit)
                .map(|e| {
                    orders::chain_order_error(e.list.iter().map(|a| {
                        orders::ability_order_error(a.disable_3c, a.disable_40, a.disable_44)
                    }))
                })
                .unwrap_or(0);
            let outcome =
                orders::issue_gate(orders::can_issue_immediate(order_id, unit_flags, abil_err));
            if let Some(rec) = core.units.get_mut(&unit) {
                rec.immediate_orders
                    .push((order_id as i32, outcome.submitted));
            }
            if outcome.submitted {
                core.spell_order_queues
                    .entry(unit)
                    .or_default()
                    .submit(order_id, false);
            }
            Some(Ok(bool_slot(outcome.submitted)))
        }
        "IssuePointOrderById" | "IssuePointOrderByIdLoc" => {
            let order_id = int_arg(args, 1) as u32;
            let outcome = orders::issue_gate(0);
            if let Some(rec) = core.units.get_mut(&int_arg(args, 0)) {
                rec.immediate_orders
                    .push((order_id as i32, outcome.submitted));
            }
            if outcome.submitted {
                core.spell_order_queues
                    .entry(int_arg(args, 0))
                    .or_default()
                    .submit(order_id, false);
            }
            Some(Ok(bool_slot(outcome.submitted)))
        }
        "IssuePointOrder" | "IssuePointOrderLoc" => {
            let name = core
                .literal_text(int_arg(args, 1))
                .unwrap_or("")
                .to_string();
            let order_id = core.spell_orders.str_to_order_id(&name);
            let outcome = orders::issue_gate(0);
            if let Some(rec) = core.units.get_mut(&int_arg(args, 0)) {
                rec.immediate_orders
                    .push((order_id as i32, outcome.submitted));
            }
            if outcome.submitted {
                core.spell_order_queues
                    .entry(int_arg(args, 0))
                    .or_default()
                    .submit(order_id, false);
            }
            Some(Ok(bool_slot(outcome.submitted)))
        }
        "IssueTargetOrderById" => {
            let order_id = int_arg(args, 1) as u32;
            let outcome = orders::issue_gate(0);
            if let Some(rec) = core.units.get_mut(&int_arg(args, 0)) {
                rec.target_orders
                    .push((order_id as i32, int_arg(args, 2), outcome.submitted));
            }
            if outcome.submitted {
                core.spell_order_queues
                    .entry(int_arg(args, 0))
                    .or_default()
                    .submit(order_id, false);
            }
            Some(Ok(bool_slot(outcome.submitted)))
        }
        "GetIssuedOrderId" => match core.ctx_order_event {
            None => Some(Err(unsupported(
                name,
                "fire 窗口缺席（订单事件码未置）",
                FN_GET_ISSUED_ORDER_ID,
            ))),
            Some(ev) => Some(Ok(int_slot(orders::get_issued_order_id(ev, false) as i32))),
        },
        "GetUnitCurrentOrder" => {
            let q = core
                .spell_order_queues
                .get(&int_arg(args, 0))
                .cloned()
                .unwrap_or_default();
            Some(Ok(int_slot(q.current() as i32)))
        }

        // ===== S9：20 名 Issue*/Group* 变体（真链：门 → 构造 → 提交） =====
        "IssueBuildOrder" | "IssueBuildOrderById" => {
            let unit = int_arg(args, 0);
            let Some(order_id) = variant_order_id(core, args, 1, name.ends_with("ById")) else {
                return Some(Ok(bool_slot(false)));
            };
            let (x, y) = (real_arg(args, 2), real_arg(args, 3));
            let Some(owner) = unit_owner(core, unit) else {
                return Some(Ok(bool_slot(false)));
            };
            let mut log = Vec::new();
            let ret = {
                let mut g = RuntimeGates::single(core, unit);
                order_variants::issue_build_order_by_id(
                    &mut g,
                    &mut log,
                    true,
                    order_id,
                    owner as u32,
                    x,
                    y,
                )
            };
            apply_issue_log(core, &[unit], &log);
            Some(Ok(bool_slot(ret != 0)))
        }
        "IssueInstantPointOrder" | "IssueInstantPointOrderById" => {
            let unit = int_arg(args, 0);
            let Some(order_id) = variant_order_id(core, args, 1, name.ends_with("ById")) else {
                return Some(Ok(bool_slot(false)));
            };
            let (x, y) = (real_arg(args, 2), real_arg(args, 3));
            let Some(owner) = unit_owner(core, unit) else {
                return Some(Ok(bool_slot(false)));
            };
            let mut log = Vec::new();
            let ret = {
                let mut g = RuntimeGates::single(core, unit);
                order_variants::issue_instant_point_order_by_id(
                    &mut g,
                    &mut log,
                    true,
                    order_id,
                    owner as u32,
                    x,
                    y,
                )
            };
            apply_issue_log(core, &[unit], &log);
            Some(Ok(bool_slot(ret != 0)))
        }
        "IssueInstantTargetOrder" | "IssueInstantTargetOrderById" => {
            let unit = int_arg(args, 0);
            let Some(order_id) = variant_order_id(core, args, 1, name.ends_with("ById")) else {
                return Some(Ok(bool_slot(false)));
            };
            let widget = int_arg(args, 2);
            let (wx, wy) = widget_pos(core, widget, unit);
            let Some(owner) = unit_owner(core, unit) else {
                return Some(Ok(bool_slot(false)));
            };
            let mut log = Vec::new();
            let ret = {
                let mut g = RuntimeGates::single(core, unit);
                order_variants::issue_instant_target_order_by_id(
                    &mut g,
                    &mut log,
                    true,
                    order_id,
                    owner as u32,
                    Some(widget),
                    wx,
                    wy,
                )
            };
            apply_issue_log(core, &[unit], &log);
            Some(Ok(bool_slot(ret != 0)))
        }
        "IssueNeutralImmediateOrder" | "IssueNeutralImmediateOrderById" => {
            let player = int_arg(args, 0);
            let unit = int_arg(args, 1);
            let Some(order_id) = variant_order_id(core, args, 2, name.ends_with("ById")) else {
                return Some(Ok(bool_slot(false)));
            };
            // `[player+0x30]` 发令槽；玩家存在则取其槽位，否则 0（不校验，真字节 N4）。
            let slot = player_slot(core, player) as u32;
            let player_ok = player_exists(core, player);
            let mut log = Vec::new();
            let ret = {
                let mut g = RuntimeGates::single(core, unit);
                order_variants::issue_neutral_immediate_order_by_id(
                    &mut g, &mut log, player_ok, true, order_id, slot,
                )
            };
            apply_issue_log(core, &[unit], &log);
            Some(Ok(bool_slot(ret != 0)))
        }
        "IssueNeutralPointOrder" | "IssueNeutralPointOrderById" => {
            let player = int_arg(args, 0);
            let unit = int_arg(args, 1);
            let Some(order_id) = variant_order_id(core, args, 2, name.ends_with("ById")) else {
                return Some(Ok(bool_slot(false)));
            };
            let (x, y) = (real_arg(args, 3), real_arg(args, 4));
            let slot = player_slot(core, player) as u32;
            let Some(owner) = unit_owner(core, unit) else {
                return Some(Ok(bool_slot(false)));
            };
            let flags = order_flags(core, order_id);
            let ui = ui_present(core);
            let mut log = Vec::new();
            let ret = {
                let mut g = RuntimeGates::single(core, unit);
                order_variants::issue_neutral_point_order_by_id(
                    &mut g,
                    &mut log,
                    ui,
                    true,
                    flags,
                    order_id,
                    slot,
                    owner as u32,
                    x,
                    y,
                )
            };
            apply_issue_log(core, &[unit], &log);
            Some(Ok(bool_slot(ret != 0)))
        }
        "IssueNeutralTargetOrder" | "IssueNeutralTargetOrderById" => {
            let player = int_arg(args, 0);
            let unit = int_arg(args, 1);
            let Some(order_id) = variant_order_id(core, args, 2, name.ends_with("ById")) else {
                return Some(Ok(bool_slot(false)));
            };
            let widget = int_arg(args, 3);
            let (wx, wy) = widget_pos(core, widget, unit);
            let slot = player_slot(core, player) as u32;
            let flags = order_flags(core, order_id);
            let ui = ui_present(core);
            let mut log = Vec::new();
            let ret = {
                let mut g = RuntimeGates::single(core, unit);
                order_variants::issue_neutral_target_order_by_id(
                    &mut g, &mut log, ui, true, flags, order_id, slot, widget, wx, wy,
                )
            };
            apply_issue_log(core, &[unit], &log);
            Some(Ok(bool_slot(ret != 0)))
        }
        "GroupImmediateOrder" | "GroupImmediateOrderById" => {
            let group = int_arg(args, 0);
            let Some(order_id) = variant_order_id(core, args, 1, name.ends_with("ById")) else {
                return Some(Ok(bool_slot(false)));
            };
            let members = group_members(core, group);
            let slots: Vec<u32> = members.iter().map(|u| *u as u32).collect();
            let first = members.first().copied().unwrap_or(0);
            let mut log = Vec::new();
            let ret = {
                let mut g = RuntimeGates::group(core, first);
                order_variants::group_immediate_order_by_id(
                    &mut g, &mut log, true, &slots, order_id,
                )
            };
            apply_issue_log(core, &members, &log);
            Some(Ok(bool_slot(ret != 0)))
        }
        "GroupPointOrder"
        | "GroupPointOrderById"
        | "GroupPointOrderLoc"
        | "GroupPointOrderByIdLoc" => {
            let group = int_arg(args, 0);
            let by_id = name.ends_with("ById") || name.ends_with("ByIdLoc");
            let Some(order_id) = variant_order_id(core, args, 1, by_id) else {
                return Some(Ok(bool_slot(false)));
            };
            // Loc 形：第 3 实参是定位器句柄，坐标取 `[loc+0x24]/[loc+0x28]`。
            let (x, y) = if name.ends_with("Loc") {
                match loc_xy(core, int_arg(args, 2)) {
                    Some((x, y)) => (x, y),
                    None => return Some(Ok(bool_slot(false))),
                }
            } else {
                (real_arg(args, 2), real_arg(args, 3))
            };
            let members = group_members(core, group);
            let first = members.first().copied().unwrap_or(0);
            let owner = unit_owner(core, first).unwrap_or(0) as u32;
            let flags = order_flags(core, order_id);
            let mut log = Vec::new();
            let ret = {
                let mut g = RuntimeGates::group(core, first);
                order_variants::group_point_order_by_id(
                    &mut g,
                    &mut log,
                    true,
                    members.len() as u32,
                    flags,
                    order_id,
                    owner,
                    x,
                    y,
                )
            };
            apply_issue_log(core, &members, &log);
            Some(Ok(bool_slot(ret != 0)))
        }
        "GroupTargetOrder" | "GroupTargetOrderById" => {
            let group = int_arg(args, 0);
            let Some(order_id) = variant_order_id(core, args, 1, name.ends_with("ById")) else {
                return Some(Ok(bool_slot(false)));
            };
            let widget = int_arg(args, 2);
            let members = group_members(core, group);
            let first = members.first().copied().unwrap_or(0);
            let owner = unit_owner(core, first).unwrap_or(0) as u32;
            let flags = order_flags(core, order_id);
            let (wx, wy) = widget_pos(core, widget, first);
            // 类型预检：模型层以「widget 存在且为已注册单位」代表 'lgal' 命中。
            let kind = if widget == 0 {
                order_variants::GroupTargetKind::NoTypeRecord
            } else if core.units.contains_key(&widget) {
                order_variants::GroupTargetKind::Targetable
            } else {
                order_variants::GroupTargetKind::WrongTag
            };
            let mut log = Vec::new();
            let ret = {
                let mut g = RuntimeGates::group(core, first);
                order_variants::group_target_order_by_id(
                    &mut g,
                    &mut log,
                    true,
                    members.len() as u32,
                    if widget == 0 { None } else { Some(widget) },
                    kind,
                    flags,
                    order_id,
                    owner,
                    wx,
                    wy,
                )
            };
            apply_issue_log(core, &members, &log);
            Some(Ok(bool_slot(ret != 0)))
        }

        // ===== S14：六名订单事件取值器（双键门） =====
        "GetOrderPointX" => {
            let ev = core.spell_orders.order_event();
            Some(Ok(real_slot(order_getters::get_order_point_x(ev))))
        }
        "GetOrderPointY" => {
            let ev = core.spell_orders.order_event();
            Some(Ok(real_slot(order_getters::get_order_point_y(ev))))
        }
        "GetOrderPointLoc" => {
            let ev = core.spell_orders.order_event();
            match order_getters::get_order_point_loc(ev) {
                Some((x, y)) => {
                    let h = core.create_location(x, y);
                    Some(Ok(handle_slot(h)))
                }
                None => Some(Ok(null_slot())),
            }
        }
        "GetOrderTarget" | "GetOrderTargetUnit" => {
            let ev = core.spell_orders.order_event();
            let h = if name == "GetOrderTarget" {
                order_getters::get_order_target(ev)
            } else {
                order_getters::get_order_target_unit(ev)
            };
            Some(Ok(if h == 0 { null_slot() } else { handle_slot(h) }))
        }
        "GetOrderedUnit" => {
            let ev = core.spell_orders.order_event();
            let h = order_getters::get_ordered_unit(ev);
            Some(Ok(if h == 0 { null_slot() } else { handle_slot(h) }))
        }

        // ===== S15：技能残余 5 名 =====
        "AbilityId" => {
            let text = core
                .literal_text(int_arg(args, 0))
                .unwrap_or("")
                .to_string();
            Some(Ok(int_slot(ability_id_lookup(core, &text))))
        }
        "AbilityId2String" => {
            let raw = int_arg(args, 0);
            let name = four_cc_text(raw as u32)
                .unwrap_or_else(|| core.literal_text(raw).unwrap_or("").to_string());
            // 仅当该技能已在 def 表中登记才返串（空串门 → 0）。
            let sid = if !name.is_empty() && ability_id_lookup(core, &name) != 0 {
                core.spell_orders.intern(&name)
            } else {
                0
            };
            Some(Ok(int_slot(sid)))
        }
        "GetLearnedSkill" => {
            let ev = core.spell_orders.skill_event();
            Some(Ok(int_slot(skill::get_learned_skill(ev) as i32)))
        }
        "GetLearnedSkillLevel" => {
            let ev = core.spell_orders.skill_event();
            Some(Ok(int_slot(skill::get_learned_skill_level(ev))))
        }
        "UnitModifySkillPoints" => {
            let unit = int_arg(args, 0);
            let delta = int_arg(args, 1);
            let flags_5c = core
                .units
                .get(&unit)
                .map(|u| u.flags_5c)
                .unwrap_or(0x4000_0000);
            // 六门中「类型标签/忙碌位/字母域」三项在模型层无对应字段（U-S21）：
            // 句柄门与冻结门可观测，其余按通过处理（不猜）。
            let gate = skill::SkillPointGate {
                handle_ok: core.units.contains_key(&unit),
                type_tag: skill::UNIT_TYPE_TAG_ABIL,
                busy_20: 0,
                letter: b'A',
                flags_5c,
            };
            let applied = skill::unit_modify_skill_points(&gate, delta);
            if applied.is_some() {
                if let Some(rec) = core.units.get_mut(&unit) {
                    if let Some(hero) = rec.hero.as_mut() {
                        hero.skill_points += delta;
                    }
                }
            }
            Some(Ok(int_slot(i32::from(applied.is_some()))))
        }
        _ => None,
    }
}

/// 串常量的产品承载（复用 tick_exec 的字面量串表；`OrderId2String` 返回串 id）。
fn intern_string(core: &mut TickExecCore, s: &str) -> Slot {
    // S13 真驻留表：非空串返 1 基 id（同一串恒同 id），空串/未命中返 0。
    Slot {
        kind: slot_kind::STRING,
        value: core.spell_orders.intern(s),
    }
}
