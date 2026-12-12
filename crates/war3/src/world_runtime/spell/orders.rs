//! S6：348 条静态订单表与 `Issue*Order*` 下发路由（E-0310 Q4；2026-12-02 S2-W）。
//!
//! 证据（`docs/evidence/e0310.md` Q4 + `evidence/summaries/e0310-spell-static.txt` §6）：
//! - `OrderId@0x6f1f18d0`/`OrderId2String@0x6f1f18a0`/`StrToOrderId@0x6f1f1900`：
//!   名↔ID 双向哈希表（`[host+0x20]+0x7c`/`+0x11c`），未命中回退对象名表 `+0x4`；
//!   静态注册体 `0x6f46a570` 注册 **348** 条（首 `'attack'→0xd000f`、末
//!   `'neutralspell'→0xd0296`）；
//! - `IssueImmediateOrder/ById@0x6f1e9080/90a0`→`0x6f1e90d0`：
//!   `Unit_CanIssueImm@0x6f680540`（`0xd0005` 恒返 0、`0xd0004` 验 `unit+0x5c&0x100`、
//!   遍历 `[unit+0x1dc]` 调 `abil->vt[0x264]` + 三重禁用门取全链最小错误码）→
//!   `OrderErrorOk@0x6f1f1930` 允许 `0`/`0xdc`（真字节 6/6）→构造→提交；
//! - `IssuePointOrder*`→`0x6f1e94b0`：`GetOrderFlags@0x6f399290` 查 `flags&0x3ff`
//!   （bit1 点目标/bit2 特殊点/bit3 建筑）→`Unit_CanIssuePt@0x6f680620`→构造点订单；
//! - `IssueTargetOrder*`→`0x6f1e9710`：`Unit_CanIssueTgt@0x6f680830`，失败且 `flags&2`
//!   则降级按目标位置走 `Unit_CanIssuePt` 转点订单；
//! - `Unit_SubmitOrder@0x6f662bf0`（死亡静默丢 / `vt+0x22c` 瞬发门）→ `OrderStart@0x6f65d4b0`
//!   （发订单事件 `0x80226..228`/`0x8024b..24d`，`GetIssuedOrderId@0x6f1e2b60` 真字节 11/11，
//!   空订单哨兵 `0xd0142`）→ `OrderDispatch@0x6f65c590`（`0x6f6680b0` 遍历全链按
//!   `vt+0x248` 最小优先级选技能，`abil->vt[0x0c](&ev)` 触发施法）；队列上限 500。
//!
//! **边界（U-S3）**：`GetOrderFlags@0x6f399290` 静态初始化表全表与
//! `IssueBuild/Neutral/Instant/Group*Order` 变体未证——本模块以 `OrderFlags` 显式输入
//! 承载，变体 native 在桥上具名显式拒。

use std::collections::BTreeMap;

/// `Unit_CanIssueImm`：停单 `0xd0004` / 内置 `0xd0005` 错误码语义。
/// 值单源＝E-0250 注册表钉 [`super::super::unit_orders`]（ORDER-CONST-W：
/// WSIM-W12 R257 移交欠账单源化——E-0310 同表互证在档〔stop=0xd0004
/// WSIM-EV13 R256 收口〕；E-0310 域名保留）。
pub const ORDER_STOP: u32 = super::super::unit_orders::ORDER_STOP;
/// `0xd0005`＝内置恒受理支（注册表未名；unit_orders 域命名
/// ORDER_BUILTIN_ACCEPT——spell 域视角沿旧名，值单源同上＝ORDER-CONST-W
/// const join 形）。
pub const ORDER_HOLD_ALIAS: u32 = super::super::unit_orders::ORDER_BUILTIN_ACCEPT;
/// `OrderErrorOk` 允许的第二码（`0xdc`＝目标位移但仍可发）。
pub const ORDER_OK_ALT: u32 = 0xDC;
/// `GetIssuedOrderId` 空订单哨兵 `0xd0142`。
pub const ORDER_ID_NULL_SENTINEL: u32 = 0xD01_42;
/// 订单队列上限 `[unit+0x1b4] <= 0x1f4`（500 条）。
pub const ORDER_QUEUE_LIMIT: i32 = 500;

/// 订单事件码（`GetIssuedOrderId` 跳表 6 码；真字节 38..40→`0xd0079`、75..77→`0xd007c`）。
pub const ORDER_EVENT_PLAYER: [i32; 3] = [38, 39, 40];
pub const ORDER_EVENT_UNIT: [i32; 3] = [75, 76, 77];
/// 两个跳表分别绑定的订单 ID（blizzard `0xd0079` / holybolt `0xd007c`——探针 rig 锚）。
pub const ORDER_EVENT_PLAYER_ID: u32 = 0xD00_79;
pub const ORDER_EVENT_UNIT_ID: u32 = 0xD00_7C;

/// `OrderErrorOk@0x6f1f1930`：错误码 0 或 `0xdc` 允许发单。
pub fn order_error_ok(err: u32) -> bool {
    err == 0 || err == ORDER_OK_ALT
}

/// 订单旗标（`GetOrderFlags@0x6f399290` 的返回值）。
///
/// **S7 结清**：旗标不再靠「显式输入」——真体已由 [`super::command_bar::CommandBar`]
/// 承载（`RegisterOrder` 首注册胜的运行期 TS 哈希表）。本类型只作**路由视图**，
/// 由 [`OrderFlags::from_bar`] 从运行期表取出，避免调用方各自硬编码。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OrderFlags(pub u32);

impl OrderFlags {
    /// 从运行期 `CCommandBar` 取某订单的旗标（未注册 → `0`）。
    pub fn from_bar(bar: &super::command_bar::CommandBar, order_id: u32) -> Self {
        OrderFlags(bar.get_order_flags(order_id))
    }
    /// 路由掩码（`&0x3ff`）后的值。
    pub fn routed(self) -> u32 {
        self.0 & super::command_bar::ORDER_FLAG_ROUTE_MASK
    }

    /// bit1=点目标。
    pub fn is_point(self) -> bool {
        self.0 & 0x2 != 0
    }
    /// bit2=特殊点。
    pub fn is_special_point(self) -> bool {
        self.0 & 0x4 != 0
    }
    /// bit3=建筑。
    pub fn is_building(self) -> bool {
        self.0 & 0x8 != 0
    }
}

/// 348 条静态订单名↔ID 表（`0x6f46a570` 真字节提取——见 `ORDER_TABLE` 生成文件）。
///
/// 除静态名字表外，本结构还是**订单域的运行期现场承载**（域内唯一可写聚合根：
/// `TickExecCore.spell_orders`）：
/// - [`CommandBar`]（S7）：`CCommandBar` 的订单类型哈希表与按钮记录表；
/// - [`OrderEventCtx`]（S14）：六名 `GetOrder*` 的当前订单事件现场；
/// - [`SkillEventCtx`]（S15）：`GetLearnedSkill(Level)` 的技能事件现场；
/// - 串驻留表（S13）：`OrderId2String`/`AbilityId2String` 的 JASS 串句柄源。
#[derive(Debug, Clone, Default)]
pub struct OrderTable {
    by_name: BTreeMap<String, u32>,
    by_id: BTreeMap<u32, String>,
    /// 对象名表回退（`StrToOrderId` 未命中时查 `+0x4` 单位/技能/物品对象名表）。
    object_names: BTreeMap<String, u32>,
    /// `CCommandBar` 运行期表（S7）。
    bar: super::command_bar::CommandBar,
    /// 订单事件现场（S14）。
    order_event: super::order_getters::OrderEventCtx,
    /// 技能事件现场（S15）。
    skill_event: super::skill::SkillEventCtx,
    /// JASS 串驻留表（1 基索引；`0` 恒表示空串/未命中）。
    strings: Vec<String>,
}

impl OrderTable {
    /// 运行期 `CCommandBar` 只读面。
    pub fn bar(&self) -> &super::command_bar::CommandBar {
        &self.bar
    }
    /// 运行期 `CCommandBar` 可写面。
    pub fn bar_mut(&mut self) -> &mut super::command_bar::CommandBar {
        &mut self.bar
    }
    /// 旗标表是否已装载（33 处已知站点）。
    pub fn bar_installed(&self) -> bool {
        self.bar.button_count() > 0
    }
    /// 装载已知旗标站点（幂等：已装则不重复）。
    pub fn ensure_bar(&mut self) {
        if !self.bar_installed() {
            super::command_bar::install_known_flags(&mut self.bar);
        }
    }
    /// 订单事件现场（S14）。
    pub fn order_event(&self) -> &super::order_getters::OrderEventCtx {
        &self.order_event
    }
    /// 置订单事件现场（宿主/测试注入）。
    pub fn set_order_event(&mut self, ctx: super::order_getters::OrderEventCtx) {
        self.order_event = ctx;
    }
    /// 技能事件现场（S15）。
    pub fn skill_event(&self) -> &super::skill::SkillEventCtx {
        &self.skill_event
    }
    /// 置技能事件现场。
    pub fn set_skill_event(&mut self, ctx: super::skill::SkillEventCtx) {
        self.skill_event = ctx;
    }
    /// 串驻留：非空串返 1 基 id（同一串恒同 id），空串返 0。
    pub fn intern(&mut self, s: &str) -> i32 {
        if s.is_empty() {
            return 0;
        }
        if let Some(idx) = self.strings.iter().position(|x| x == s) {
            return (idx + 1) as i32;
        }
        self.strings.push(s.to_string());
        self.strings.len() as i32
    }
    /// 取驻留串（未命中返 `None`）。
    pub fn string_at(&self, id: i32) -> Option<&str> {
        if id <= 0 {
            return None;
        }
        self.strings.get((id - 1) as usize).map(String::as_str)
    }
    /// 驻留串条数。
    pub fn string_count(&self) -> usize {
        self.strings.len()
    }

    /// 注册一条名↔ID 映射（静态注册体逐条调用）。
    pub fn register(&mut self, name: &str, id: u32) {
        self.by_name.insert(name.to_string(), id);
        self.by_id.entry(id).or_insert_with(|| name.to_string());
    }
    /// 登记对象名回退项（训练/建造/研究 fourCC 订单）。
    pub fn register_object(&mut self, name: &str, id: u32) {
        self.object_names.insert(name.to_string(), id);
    }
    /// `OrderId@0x6f1f18d0`：名→ID（未命中返 0）。
    pub fn order_id(&self, name: &str) -> u32 {
        self.by_name.get(name).copied().unwrap_or(0)
    }
    /// `OrderId2String@0x6f1f18a0`：ID→名（未命中空串）。
    pub fn order_id2string(&self, id: u32) -> &str {
        self.by_id.get(&id).map(String::as_str).unwrap_or("")
    }
    /// `StrToOrderId@0x6f1f1900`：名→ID，未命中回退对象名表。
    pub fn str_to_order_id(&self, name: &str) -> u32 {
        self.by_name
            .get(name)
            .copied()
            .or_else(|| self.object_names.get(name).copied())
            .unwrap_or(0)
    }
    /// 装载 348 条静态表（`0x6f46a570` 真字节提取——见 `order_table::ORDER_TABLE`）。
    pub fn install_static_table(&mut self) {
        for (name, id) in super::order_table::ORDER_TABLE {
            self.register(name, *id);
        }
    }
    /// 注册条数。
    pub fn len(&self) -> usize {
        self.by_name.len()
    }
    pub fn is_empty(&self) -> bool {
        self.by_name.is_empty()
    }
}

/// `GetIssuedOrderId@0x6f1e2b60`：6 事件码→绑定订单 ID；其余→0；空订单→哨兵。
pub fn get_issued_order_id(event: i32, order_null: bool) -> u32 {
    if order_null {
        return ORDER_ID_NULL_SENTINEL;
    }
    if ORDER_EVENT_PLAYER.contains(&event) {
        ORDER_EVENT_PLAYER_ID
    } else if ORDER_EVENT_UNIT.contains(&event) {
        ORDER_EVENT_UNIT_ID
    } else {
        0
    }
}

/// `GetUnitCurrentOrder@0x6f1e5f80`：读队头 `[order+0x24]`（空队列 0）。
pub fn get_unit_current_order(queue: &[u32]) -> u32 {
    queue.first().copied().unwrap_or(0)
}

/// 下发目标（点/目标/立即三类；统一订单 ID）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum IssueTarget {
    /// 立即订单（`IssueImmediateOrder*`）。
    Immediate,
    /// 点订单（`IssuePointOrder*`）。
    Point { x: f32, y: f32 },
    /// 目标订单（`IssueTargetOrder*`）——失败可降级为点订单。
    Widget { x: f32, y: f32 },
}

/// 下发结果（含是否触发目标降级点订单）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IssueOutcome {
    /// `Unit_CanIssue*` 返回的错误码（经 `OrderErrorOk` 判定允许）。
    pub err: u32,
    /// 是否实际投递（`err` ∈ {0, 0xdc}）。
    pub submitted: bool,
    /// 目标订单是否降级为点订单（`flags&2` 且 CanIssueTgt 失败）。
    pub downgraded_to_point: bool,
}

/// `Unit_CanIssueImm@0x6f680540` 门（三重禁用＋内置码）。
///
/// `unit_flags_5c`：单位 `+0x5c`（`0x100`＝死亡/`0xd0004` 门）；`abil_errors`＝遍历
/// 全链 `abil->vt[0x264]`＋禁用门的返回码（取最小非零者由调用方归并）。
pub fn can_issue_immediate(order_id: u32, unit_flags_5c: u32, abil_error: u32) -> u32 {
    if order_id == ORDER_HOLD_ALIAS {
        return 0;
    }
    if order_id == ORDER_STOP {
        return if unit_flags_5c & 0x100 != 0 { 0xDD } else { 0 };
    }
    abil_error
}

/// 单枚技能的 `CanIssue` 三重禁用门归并（真字节 4/4）：`+0x40`>0→`0xdd`、
/// `+0x3c`>0→`0xb9`、`+0x44`>0→`0xb9`、全 0→`0`。
pub fn ability_order_error(disable_3c: i32, disable_40: i32, disable_44: i32) -> u32 {
    if disable_40 > 0 {
        0xDD
    } else if disable_3c > 0 || disable_44 > 0 {
        0xB9
    } else {
        0
    }
}

/// 全链归并：遍历 `[unit+0x1dc]` 各技能取**最小非零**错误码（`0`＝全链可发）。
pub fn chain_order_error(errors: impl IntoIterator<Item = u32>) -> u32 {
    errors.into_iter().filter(|e| *e != 0).min().unwrap_or(0)
}

/// 三组 `Issue*Order*` 的共同门控（`OrderErrorOk` 允许 `0`/`0xdc`）。
pub fn issue_gate(err: u32) -> IssueOutcome {
    IssueOutcome {
        err,
        submitted: order_error_ok(err),
        downgraded_to_point: false,
    }
}

/// 目标订单门（失败且 `flags&2` 降级点订单，走 `Unit_CanIssuePt`）。
pub fn issue_target_gate(tgt_err: u32, pt_err: u32, flags: OrderFlags) -> IssueOutcome {
    if order_error_ok(tgt_err) {
        return IssueOutcome {
            err: tgt_err,
            submitted: true,
            downgraded_to_point: false,
        };
    }
    if flags.is_point() {
        return IssueOutcome {
            err: pt_err,
            submitted: order_error_ok(pt_err),
            downgraded_to_point: true,
        };
    }
    IssueOutcome {
        err: tgt_err,
        submitted: false,
        downgraded_to_point: false,
    }
}

/// 订单队列（`Unit_SubmitOrder@0x6f662bf0`；上限 500，队头 `[+0x19c]`/队尾 `[+0x1a8]`）。
#[derive(Debug, Clone, Default)]
pub struct OrderQueue {
    pub orders: Vec<u32>,
}

impl OrderQueue {
    /// 提交（死亡静默丢弃；满 500 丢弃）；返回是否入队。
    pub fn submit(&mut self, order_id: u32, dead: bool) -> bool {
        if dead || self.orders.len() >= ORDER_QUEUE_LIMIT as usize {
            return false;
        }
        self.orders.push(order_id);
        true
    }
    /// `GetUnitCurrentOrder` 读队头。
    pub fn current(&self) -> u32 {
        get_unit_current_order(&self.orders)
    }
}

/// `0x6f6680b0` 路由：按 `vt+0x248` 最小优先级选技能下标（`None`＝无可用技能）。
pub fn select_min_priority(priorities: &[u32]) -> Option<usize> {
    priorities
        .iter()
        .enumerate()
        .min_by_key(|(_, p)| **p)
        .map(|(i, _)| i)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order_table_roundtrip() {
        let mut t = OrderTable::default();
        t.register("attack", 0xD000F);
        t.register("blizzard", 0xD0079);
        t.register_object("hpea", 0xD0123);
        assert_eq!(t.len(), 2);
        assert_eq!(t.order_id("attack"), 0xD000F);
        assert_eq!(t.order_id("nope"), 0);
        assert_eq!(t.order_id2string(0xD0079), "blizzard");
        assert_eq!(t.order_id2string(0), "");
        assert_eq!(t.str_to_order_id("hpea"), 0xD0123);
        assert_eq!(t.str_to_order_id("nope"), 0);
    }

    #[test]
    fn gates_and_queue() {
        assert!(order_error_ok(0));
        assert!(order_error_ok(0xDC));
        assert!(!order_error_ok(0xDD));
        assert_eq!(can_issue_immediate(ORDER_HOLD_ALIAS, 0, 0xDD), 0);
        assert_eq!(can_issue_immediate(ORDER_STOP, 0, 0), 0);
        assert_eq!(can_issue_immediate(ORDER_STOP, 0x100, 0), 0xDD);
        assert_eq!(can_issue_immediate(0xD0079, 0, 0xDD), 0xDD);
        assert_eq!(get_issued_order_id(38, false), ORDER_EVENT_PLAYER_ID);
        assert_eq!(get_issued_order_id(76, false), ORDER_EVENT_UNIT_ID);
        assert_eq!(get_issued_order_id(41, false), 0);
        assert_eq!(get_issued_order_id(75, true), ORDER_ID_NULL_SENTINEL);
        let mut q = OrderQueue::default();
        assert!(q.submit(0xD0079, false));
        assert_eq!(q.current(), 0xD0079);
        assert!(!q.submit(0xD007C, true), "死亡静默丢");
        let outcome = issue_target_gate(0xDD, 0, OrderFlags(0x2));
        assert!(outcome.downgraded_to_point && outcome.submitted);
        let outcome = issue_target_gate(0xDD, 0, OrderFlags(0));
        assert!(!outcome.downgraded_to_point && !outcome.submitted);
        assert_eq!(select_min_priority(&[9, 2, 7]), Some(1));
        assert_eq!(select_min_priority(&[]), None);
    }
}
