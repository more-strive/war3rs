//! 真链门值供给：`RuntimeGates` 及其 `OrderGates` 实现（U-S19 产品近似见类型注记）。

use super::*;

/// 真链门值供给（`Unit_CanIssue*` 三重禁用门归并；群组按组内首成员求值）。
///
/// **产品近似（U-S19）**：真字节的 `Unit_CanIssuePt/Tgt` 逐能力 `vt+0x25c/0x260`
/// 订单匹配谓词未建模，此处以「单位标志 ＋ 能力链最小错误码」归并近似；
/// 群组核的真字节逐成员求值在模型层以首成员代表（提交次数/返回值仍逐成员）。
pub(super) struct RuntimeGates<'a> {
    core: &'a mut TickExecCore,
    unit: i32,
    /// 群组立即族：`slot` 实参即成员单位句柄。
    slot_is_unit: bool,
}

impl<'a> RuntimeGates<'a> {
    pub(super) fn single(core: &'a mut TickExecCore, unit: i32) -> Self {
        RuntimeGates {
            core,
            unit,
            slot_is_unit: false,
        }
    }
    pub(super) fn group(core: &'a mut TickExecCore, first_unit: i32) -> Self {
        RuntimeGates {
            core,
            unit: first_unit,
            slot_is_unit: false,
        }
    }
    /// 群组立即族：以 `slot` 作单位句柄。
    #[allow(dead_code)]
    fn group_by_slot(core: &'a mut TickExecCore) -> Self {
        RuntimeGates {
            core,
            unit: 0,
            slot_is_unit: true,
        }
    }
    fn unit_of(&self, slot: u32) -> i32 {
        if self.slot_is_unit && slot != 0 {
            slot as i32
        } else {
            self.unit
        }
    }
    /// `Unit_CanIssue*` 的归并门值（0／非零错误码）。
    fn chain_error(&self, order_id: u32, slot: u32) -> u32 {
        let unit = self.unit_of(slot);
        let unit_flags = self.core.units.get(&unit).map(|u| u.flags_5c).unwrap_or(0);
        let abil_err =
            self.core
                .spell_abilities
                .get(&unit)
                .map(|e| {
                    orders::chain_order_error(e.list.iter().map(|a| {
                        orders::ability_order_error(a.disable_3c, a.disable_40, a.disable_44)
                    }))
                })
                .unwrap_or(0);
        orders::can_issue_immediate(order_id, unit_flags, abil_err)
    }
    fn alive(&self, unit: i32) -> bool {
        self.core
            .units
            .get(&unit)
            .map(|u| !u.removed)
            .unwrap_or(false)
    }
}

impl OrderGates for RuntimeGates<'_> {
    fn can_issue_pt(&mut self, order_id: u32, slot: u32, _x: f32, _y: f32) -> u32 {
        if !self.alive(self.unit_of(slot)) {
            return orders::ORDER_OK_ALT;
        }
        self.chain_error(order_id, slot)
    }
    fn can_issue_tgt(&mut self, order_id: u32, slot: u32, _widget: i32) -> u32 {
        if !self.alive(self.unit_of(slot)) {
            return orders::ORDER_OK_ALT;
        }
        self.chain_error(order_id, slot)
    }
    fn can_issue_imm(&mut self, order_id: u32, slot: u32) -> u32 {
        if !self.alive(self.unit_of(slot)) {
            return orders::ORDER_OK_ALT;
        }
        self.chain_error(order_id, slot)
    }
    fn can_issue_widget_pt(&mut self, order_id: u32, slot: u32, _x: f32, _y: f32, _i: bool) -> u32 {
        if !self.alive(self.unit_of(slot)) {
            return orders::ORDER_OK_ALT;
        }
        self.chain_error(order_id, slot)
    }
    fn can_issue_widget_tgt(&mut self, order_id: u32, slot: u32, _w: i32, _i: bool) -> u32 {
        if !self.alive(self.unit_of(slot)) {
            return orders::ORDER_OK_ALT;
        }
        self.chain_error(order_id, slot)
    }
    fn build_core(&mut self, _order_id: u32) -> u32 {
        // `BuildOrder_Core@0x6f651920`：真体查建造队列与族门；模型层无建造队列，
        // 以 0（放行）代表「族门通过」，`U-S19` 记差异。
        0
    }
}
